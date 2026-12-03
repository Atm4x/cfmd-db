/// Immutable handles to the original admitted causal records. The projection
/// shares one owner across clones; public DTOs are produced on demand.
#[derive(Debug, Clone)]
pub struct RuntimeHistoricalHistory1043 {
    records: Arc<Vec<Arc<DurableRevisionEffectRecord>, cfmd_allocator::HistoryAllocation>>,
}

impl RuntimeHistoricalHistory1043 {
    pub fn effects(&self) -> Vec<RuntimeHistoryEffect> {
        self.records.iter().map(|record| RuntimeHistoryEffect::from_durable(record)).collect()
    }
}

/// Read authority only. Historical overlays never expose HEAD as an
/// independently usable current snapshot, even to internal plan formation.
#[derive(Debug, Clone)]
pub enum RuntimeReadSource1054 {
    Checkpoint(RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>),
    Historical(Arc<HistoricalSource1054>),
}

#[derive(Debug)]
struct HistoricalRelation1054 {
    relation: SemanticId,
    admitted: crate::direct_relation_root::HistoricalAdmittedLeaf1055,
    count: usize,
    edits: Vec<(kernel_types::StableRowHandle, Option<Arc<kernel_query::Row>>), cfmd_allocator::HistoryAllocation>,
    order: Option<kernel_query::SourceHistoricalOrder1110>,
}

/// Only the original immutable HEAD and references to Carrier preimages are
/// retained. No reconstructed physical/B1 writer, directory or postings tree.
#[derive(Debug)]
pub struct HistoricalSource1054 {
    target: RevisionId,
    head: RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
    relations: Vec<HistoricalRelation1054, cfmd_allocator::HistoryAllocation>,
}

impl RuntimeReadSource1054 {
    pub fn checkpoint(&self) -> Option<&RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>> {
        match self { Self::Checkpoint(snapshot) => Some(snapshot), Self::Historical(_) => None }
    }

    pub fn revision_id(&self) -> RevisionId {
        match self { Self::Checkpoint(snapshot) => snapshot.revision_id(), Self::Historical(source) => source.target }
    }

    pub fn source_revision_id460(&self) -> RevisionId { self.revision_id() }

    pub fn source_semantic_context460(&self) -> &kernel_schema::SemanticContext {
        self.source_schema_binding462().context()
    }

    pub fn source_schema_binding462(&self) -> &kernel_semantics::SchemaBinding {
        match self {
            Self::Checkpoint(snapshot) => snapshot.source_schema_binding462(),
            Self::Historical(source) => source.head.source_schema_binding462(),
        }
    }

    pub fn source_relation_b1_witness475(&self, relation: SemanticId) -> Option<&RelationBaseWitness> {
        self.checkpoint()?.source_relation_b1_witness475(relation)
    }

    pub fn source_non_relation_view462(&self) -> Option<kernel_model::ModelNonRelationView<'_>> {
        self.checkpoint()?.source_non_relation_view462()
    }

    pub fn source_row_by_b1_rank459(&self, relation: SemanticId, rank: usize) -> Option<kernel_query::Row> {
        self.checkpoint()?.source_row_by_b1_rank459(relation, rank)
    }

    pub fn bind_source_epoch(&self, relations: impl IntoIterator<Item = SemanticId>) -> Result<SourceEpochBinding<'_>, PhysicalExecutionError> {
        self.checkpoint().ok_or(PhysicalExecutionError::InvalidRevisionTransition)?.bind_source_epoch(relations)
    }

    pub fn pinned_relation_reader(&self) -> Result<PinnedDirectRelationRead<'_>, kernel_query::RelQueryError> {
        self.checkpoint().ok_or(kernel_query::RelQueryError::InvalidRevisionTransition)?.pinned_relation_reader()
    }
}

impl HistoricalSource1054 {
    fn relation(&self, relation: SemanticId) -> Result<(&crate::DirectRelationRoot, &HistoricalRelation1054), kernel_query::RelQueryError> {
        let index = self.relations.binary_search_by_key(&relation, |entry| entry.relation)
            .map_err(|_| kernel_query::RelQueryError::UnknownRelation(relation))?;
        let overlay = &self.relations[index];
        Ok((overlay.admitted.leaf(), overlay))
    }

    fn visit_ordered(
        overlay: &HistoricalRelation1054,
        visitor: &mut dyn FnMut(&[Value]) -> Result<(), kernel_query::RelQueryError>,
    ) -> Result<(), kernel_query::RelQueryError> {
        let mut count = 0usize;
        let mut emit = |row: &[Value]| {
            count = count.checked_add(1).ok_or(kernel_query::RelQueryError::InconsistentIncrementalDelta)?;
            visitor(row)
        };
        if let Some(order) = &overlay.order {
            let invalid = || kernel_query::RelQueryError::InconsistentIncrementalDelta;
            let restored = |anchor, emit: &mut dyn FnMut(&[Value]) -> Result<(), kernel_query::RelQueryError>| {
                for handle in order.after1110(anchor) {
                    let index = overlay.edits.binary_search_by_key(&handle, |(h, _)| *h).map_err(|_| invalid())?;
                    emit(overlay.edits[index].1.as_deref().ok_or_else(invalid)?)?;
                }
                Ok(())
            };
            restored(None, &mut emit)?;
            overlay.admitted.visit(|handle, row| {
                match overlay.edits.binary_search_by_key(&handle, |(h, _)| *h) {
                    Ok(index) => if let Some(value) = &overlay.edits[index].1 { emit(value)?; },
                    Err(_) => emit(row)?,
                }
                restored(Some(handle), &mut emit)
            })?;
            if count != overlay.count { return Err(invalid()); }
            return Ok(());
        }
        let mut edits = overlay.edits.iter().peekable();
        overlay.admitted.visit(|handle, row| {
            while edits.peek().is_some_and(|(key, _)| *key < handle) {
                let (_, value) = edits.next().expect("peeked historical edit");
                if let Some(value) = value { emit(value)?; }
            }
            if edits.peek().is_some_and(|(key, _)| *key == handle) {
                let (_, value) = edits.next().expect("peeked historical edit");
                if let Some(value) = value { emit(value)?; }
            } else { emit(row)?; }
            Ok(())
        })?;
        for (_, value) in edits {
            if let Some(value) = value { emit(value)?; }
        }
        if count != overlay.count { return Err(kernel_query::RelQueryError::InconsistentIncrementalDelta); }
        Ok(())
    }

    /// Validate a read-only endpoint relative to a zero-measure admitted HEAD.
    /// No temporary revision or reverse-reference index is retained or built.
    fn validate_semantics1055(
        &self,
        registry: &kernel_semantics::SemanticRegistry,
        state: &kernel_model::ModelNonRelationState,
    ) -> Result<(), RuntimeHistoricalSnapshotError> {
        use kernel_validation::{CompiledRulePlan, DynamicViolationLocation, ModelRuleWitnessState, ValidationError};
        let root = self.head.root();
        let head = &root.revision;
        let context = head.semantic_context();
        let invalid = || RuntimeHistoricalSnapshotError::Unavailable { revision: self.target };
        root.violation_state.require_zero()?;
        if root.violation_state.revision != head.id()
            || root.violation_state.semantic_revision != head.schema_binding().semantic_revision()
            || root.violation_state.model_rule_witnesses != *head.model_rule_witnesses()
            || head.live_ref_sensitivity().has_unresolved_targets()
        { return Err(invalid()); }
        head.schema_binding().project(registry).map_err(PhysicalExecutionError::from)?;
        let previous = head.non_relation_view();
        let view = state.view();
        use crate::allocation_phase1037::Phase;
        let basis_phase = Phase::start("history1055_extent_basis");
        let rebuilt;
        let derived;
        let mut exact_losses = None;
        let same_memberships;
        let same_lifecycle;
        let mut fully_validated = false;
        // Storage identity is an exact immutable proof. For nonshared flat
        // endpoints classify and derive in one ordered diff instead of first
        // comparing the complete carrier/entity sets for equality.
        let extents = if view.carriers.shares_storage_with(previous.carriers)
            && view.lifecycle.shares_storage_with(previous.lifecycle) {
            same_memberships = true;
            same_lifecycle = true;
            head.dense_type_extents()
        } else if let Some(basis) = head.derive_flat_membership_basis1057(view, cfmd_allocator::HistoryScratchAllocation)? {
            same_memberships = !basis.memberships_changed();
            same_lifecycle = same_memberships;
            derived = basis.extents;
            exact_losses = Some(basis.losses);
            if std::env::var_os("CFMD_HISTORY1055_AUDIT").is_some() {
                let full = kernel_revision::RowlessRevisionCandidate::validate_checkpoint_nonrelation_basis1055(context, registry, view)?;
                if !derived.equivalent_memberships1052(&full.1)
                    || same_memberships != (view.carriers == previous.carriers && view.lifecycle.entities == previous.lifecycle.entities) {
                    eprintln!("CONT1078_HISTORY_EXTENT_ORACLE_MISMATCH");
                    return Err(invalid());
                }
            }
            &derived
        } else {
            same_memberships = view.carriers == previous.carriers && view.lifecycle.entities == previous.lifecycle.entities;
            same_lifecycle = view.lifecycle == previous.lifecycle;
            if same_memberships && same_lifecycle {
                head.dense_type_extents()
            } else {
                rebuilt = kernel_revision::RowlessRevisionCandidate::validate_checkpoint_nonrelation_basis1055(context, registry, view)?;
                fully_validated = true;
                &rebuilt.1
            }
        };
        drop(basis_phase);
        let field_phase = Phase::start("history1055_field_refs");
        let rules = CompiledRulePlan::compile(context);
        if (same_memberships && same_lifecycle || exact_losses.is_some())
            && context.schema.capabilities().next().is_none()
            && context.schema.all_entity_rules().next().is_none() {
            // Source zero-measure and immutable schema/registry authority are
            // established above. Exact changed values, surviving owners and
            // surviving HEAD consumers of lost memberships exhaust affected
            // field coordinates. Newly restored consumers are changed values.
            let mut coordinates = Vec::new_in(cfmd_allocator::HistoryScratchAllocation);
            view.fields.visit_exact_changes(previous.fields, |coordinate, current, _| {
                if current.is_some() { coordinates.push(*coordinate); }
            });
            if let Some(losses) = &exact_losses {
                for &entity in losses {
                    let local = head.dense_entity_ids().local(entity).ok_or_else(invalid)?;
                    coordinates.extend(view.fields.owner_field_ids1062(entity).map(|&field| (field, entity)));
                    coordinates.extend(head.live_ref_sensitivity().field_consumer_coordinates1062(local).copied());
                }
            }
            coordinates.sort_unstable();
            coordinates.dedup();
            for (field, entity) in coordinates {
                let Some(value) = view.fields.get(&(field, entity)) else { continue; };
                kernel_validation::validate_checkpoint_field_with_extents1062(
                    context, registry, extents, &rules, field, entity, value,
                ).map_err(PhysicalExecutionError::from)?;
                registry.validate_values(context, std::iter::once(value)).map_err(PhysicalExecutionError::from)?;
                if !kernel_validation::checkpoint_value_has_zero_live_ref_measure1055(value,
                    &DynamicViolationLocation::Field { field, entity }, extents).map_err(PhysicalExecutionError::from)? {
                    return Err(invalid());
                }
            }
        } else if !(same_memberships && same_lifecycle && view.fields == previous.fields) {
            if !fully_validated {
                kernel_validation::validate_checkpoint_non_relation_with_extents(context, registry, view, extents)
                    .map_err(PhysicalExecutionError::from)?;
            }
            for (&(field, entity), value) in view.fields {
                if !kernel_validation::checkpoint_value_has_zero_live_ref_measure1055(value,
                    &DynamicViolationLocation::Field { field, entity }, extents).map_err(PhysicalExecutionError::from)? {
                    return Err(invalid());
                }
            }
        }
        drop(field_phase);
        let rows_phase = Phase::start("history1055_restored_rows");
        let validate = |relation, ordinal, row: &[Value]| -> Result<(), ValidationError> {
            kernel_validation::validate_checkpoint_relation_row_with_extents(context, registry, extents, relation, ordinal, row, &rules)?;
            for (column, value) in row.iter().enumerate() {
                if !kernel_validation::checkpoint_value_has_zero_live_ref_measure1055(value,
                    &DynamicViolationLocation::RelationCell { relation, row: ordinal, column }, extents)? {
                    return Err(ValidationError::TypeMismatch);
                }
            }
            Ok(())
        };
        for overlay in &self.relations {
            for (handle, row) in &overlay.edits {
                if let Some(row) = row {
                    validate(overlay.relation, handle.slot, row).map_err(PhysicalExecutionError::from)?;
                }
            }
        }
        drop(rows_phase);
        let consumers_phase = Phase::start("history1055_live_consumers");
        if !same_memberships {
            // The schema is fixed. Only removal of a source carrier or live
            // identity can invalidate a surviving reference, whether declared
            // supertype or actual tag. Visit the exact source index for those
            // entities; additions cannot invalidate an unchanged row.
            let losses = if let Some(losses) = exact_losses { losses } else {
                let mut losses = Vec::new_in(cfmd_allocator::HistoryScratchAllocation);
                for (kind, before) in previous.carriers {
                    if let Some(after) = view.carriers.get(kind) {
                        before.visit_exact_changes(after, |entity, old, new| {
                            if old && !new { losses.push(*entity); }
                        });
                    } else { losses.extend(before.iter().copied()); }
                }
                previous.lifecycle.entities.visit_exact_changes(&view.lifecycle.entities, |entity, old, new| {
                    if old && !new { losses.push(*entity); }
                });
                losses.sort_unstable();
                losses.dedup();
                losses
            };
            let mut affected = Vec::new_in(cfmd_allocator::HistoryScratchAllocation);
            let ids = head.dense_entity_ids();
            for entity in losses {
                let local = ids.local(entity).ok_or_else(invalid)?;
                head.live_ref_sensitivity().visit_relation_consumer_handles1117(local, |relation, handle| {
                    affected.push((relation, handle));
                }).ok_or_else(invalid)?;
            }
            affected.sort_unstable();
            affected.dedup();
            let mut scratch = Vec::new_in(cfmd_allocator::NativeAllocation);
            for (relation, handle) in affected {
                let (leaf, overlay) = self.relation(relation).map_err(PhysicalExecutionError::from)?;
                let rank = leaf.occurrence().logical_position_of_handle(handle).ok_or_else(invalid)?;
                if overlay.edits.binary_search_by_key(&handle, |(h,_)| *h).is_ok() { continue; }
                overlay.admitted.visit_handle(handle, &mut scratch, |row| {
                    validate(relation, rank, row).map_err(PhysicalExecutionError::from)
                })?;
            }
        }
        drop(consumers_phase);
        let rules_phase = Phase::start("history1055_model_rules");
        let witnesses = ModelRuleWitnessState::build_from_source(context, registry, self)
            .map_err(|_| PhysicalExecutionError::from(ValidationError::ModelRuleEvaluation))?;
        for index in 0..witnesses.len() {
            if !witnesses.is_satisfied(context, index).map_err(|_| PhysicalExecutionError::from(ValidationError::ModelRuleEvaluation))? {
                return Err(invalid());
            }
        }
        drop(rules_phase);
        Ok(())
    }

}

impl kernel_query::RelationReadSource for HistoricalSource1054 {
    fn visit_rows(&self, relation: SemanticId, visitor: &mut dyn FnMut(&[Value]) -> Result<(), kernel_query::RelQueryError>) -> Result<(), kernel_query::RelQueryError> {
        let (_, overlay) = self.relation(relation)?;
        Self::visit_ordered(overlay, visitor)
    }

    fn row_count(&self, relation: SemanticId) -> Result<usize, kernel_query::RelQueryError> {
        Ok(self.relation(relation)?.1.count)
    }

    fn filter_equal(&self, relation: SemanticId, column: usize, value: &Value, equivalence: SemanticId,
        context: &kernel_schema::SemanticContext, registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Vec<kernel_query::Row>, kernel_query::RelQueryError> {
        use kernel_query::RelQueryError;
        use kernel_schema::{ScalarType, TypeExpr};
        use kernel_semantics::EquivalenceModule;
        let (leaf, overlay) = self.relation(relation)?;
        let witness = leaf.occurrence();
        if context != self.head.source_semantic_context460() { return Err(RelQueryError::InvalidRevisionTransition); }
        // Exact typed posting contract. Remove edited HEAD handles, then
        // merge matching preimages in B1 logical order.
        if let Value::HistoricalEntityId { entity_type, id } = value
            && witness.result_type().columns.get(column) == Some(&TypeExpr::Scalar(ScalarType::HistoricalEntityId(*entity_type)))
            && registry.resolve_primitive_equivalence(context, equivalence)?
                .is_some_and(|resolved| resolved.contract() == EquivalenceModule::HistoricalEntityIdExact(*entity_type))
        {
            let invalid = || RelQueryError::InvalidRevisionTransition;
            let mut handles = Vec::new_in(cfmd_allocator::HistoryScratchAllocation);
            let mut head_count = 0usize;
            for handle in witness.iter_typed_entity_handles1054(column, *entity_type, *id) {
                head_count = head_count.checked_add(1).ok_or_else(invalid)?;
                if witness.logical_position_of_handle(handle).is_none() { return Err(invalid()); }
                if overlay.edits.binary_search_by_key(&handle, |(h, _)| *h).is_err() {
                    handles.push((handle, None));
                }
            }
            if head_count != witness.typed_entity_occurrence_count(column, *entity_type, *id) { return Err(invalid()); }
            for (handle, row) in &overlay.edits {
                if let Some(row) = row && row.get(column) == Some(value) {
                    handles.push((*handle, Some(row)));
                }
            }
            if let Some(order) = &overlay.order {
                let _phase = cfmd_allocator::AllocationPhase::start("cont1110_sparse_posting_order");
                let allocator = cfmd_allocator::HistoryScratchAllocation;
                let mut restored = Vec::new_in(allocator);
                for (anchor, child, offset) in order.placements1110() {
                    let rank = match anchor {
                        Some(handle) => Some(witness.logical_position_of_handle(handle).ok_or_else(invalid)?),
                        None => None,
                    };
                    restored.push((child, (rank, offset)));
                }
                restored.sort_unstable_by_key(|entry| entry.0);
                let mut ranked = Vec::with_capacity_in(handles.len(), allocator);
                for (handle, row) in handles.iter().copied() {
                    let key = if let Some(rank) = witness.logical_position_of_handle(handle) { (Some(rank), 0) }
                        else { restored[restored.binary_search_by_key(&handle, |entry| entry.0).map_err(|_| invalid())?].1 };
                    ranked.push((key, handle, row));
                }
                ranked.sort_unstable_by_key(|entry| entry.0);
                if ranked.windows(2).any(|pair| pair[0].0 == pair[1].0) { return Err(invalid()); }
                handles.clear();
                handles.extend(ranked.into_iter().map(|(_, handle, row)| (handle, row)));
            } else {
                handles.sort_unstable_by_key(|(handle, _)| *handle);
                if handles.windows(2).any(|pair| pair[0].0 == pair[1].0) { return Err(invalid()); }
            }
            let mut result = Vec::with_capacity(handles.len());
            for (handle, row) in handles {
                let row = match row {
                    Some(row) => row.as_ref().clone(),
                    None => {
                        let row = leaf.row(handle).ok_or_else(invalid)?;
                        if row.get(column) != Some(value) || !witness.certifies_physical_row_for_handle(handle, &row)? { return Err(invalid()); }
                        row
                    }
                };
                result.push(row);
            }
            return Ok(result);
        }
        let mut result = Vec::new();
        Self::visit_ordered(overlay, &mut |row| {
            let candidate = row.get(column).ok_or(RelQueryError::ColumnOutOfBounds)?;
            if registry.equivalent(context, equivalence, candidate, value)? { result.push(row.to_vec()); }
            Ok(())
        })?;
        Ok(result)
    }
}

impl kernel_validation::RelationRuleSource for HistoricalSource1054 {
    fn visit_rule_rows(&self, relation: SemanticId, visitor: &mut dyn FnMut(&[Value]) -> Result<(), kernel_validation::RuleEvaluationError>) -> Result<(), kernel_validation::RuleEvaluationError> {
        use kernel_query::RelationReadSource;
        let mut failure = None;
        let result = self.visit_rows(relation, &mut |row| match visitor(row) {
            Ok(()) => Ok(()),
            Err(error) => { failure = Some(error); Err(kernel_query::RelQueryError::TypeMismatch) }
        });
        if let Some(error) = failure { return Err(error); }
        result.map_err(|_| kernel_validation::RuleEvaluationError::Semantic)
    }
}

impl kernel_query::RelationReadSource for RuntimeReadSource1054 {
    fn visit_rows(&self, relation: SemanticId, visitor: &mut dyn FnMut(&[Value]) -> Result<(), kernel_query::RelQueryError>) -> Result<(), kernel_query::RelQueryError> {
        match self { Self::Checkpoint(snapshot) => snapshot.visit_rows(relation, visitor), Self::Historical(source) => source.visit_rows(relation, visitor) }
    }
    fn row_count(&self, relation: SemanticId) -> Result<usize, kernel_query::RelQueryError> {
        match self { Self::Checkpoint(snapshot) => snapshot.row_count(relation), Self::Historical(source) => source.row_count(relation) }
    }
    fn filter_equal(&self, relation: SemanticId, column: usize, value: &Value, equivalence: SemanticId,
        context: &kernel_schema::SemanticContext, registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Vec<kernel_query::Row>, kernel_query::RelQueryError> {
        match self { Self::Checkpoint(snapshot) => snapshot.filter_equal(relation, column, value, equivalence, context, registry),
            Self::Historical(source) => source.filter_equal(relation, column, value, equivalence, context, registry) }
    }
}

impl DurableRuntime<kernel_revision::RowlessRevisionCandidate> {
    fn historical_query_chain1043(
        &self,
        store: &DurableRevisionStore,
        pinned: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
        target: RevisionId,
    ) -> Result<Vec<Arc<DurableRevisionEffectRecord>, cfmd_allocator::HistoryScratchAllocation>, RuntimeHistoricalSnapshotError> {
        let live = self.cell.snapshot().map_err(PhysicalExecutionError::from)?;
        if store.requires_recovery() || !Arc::ptr_eq(&live.root, &pinned.root)
            || store.durable_head() != pinned.revision_id()
            || target < store.causal_coverage_root() || target > pinned.revision_id()
        { return Err(RuntimeHistoricalSnapshotError::Unavailable { revision: target }); }
        store.revision_transition_records_back_to_in1053(target, pinned.revision_id(), cfmd_allocator::HistoryScratchAllocation)?
            .ok_or(RuntimeHistoricalSnapshotError::Unavailable { revision: target })
    }

    fn historical_query_epoch1043<'a>(
        store: &DurableRevisionStore,
        pinned: &'a RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
        target: RevisionId,
        records: &[Arc<DurableRevisionEffectRecord>],
    ) -> Result<(&'a kernel_schema::SemanticContext, Option<kernel_change::RevisionEffectId>), RuntimeHistoricalSnapshotError> {
        let unavailable = || RuntimeHistoricalSnapshotError::Unavailable { revision: target };
        // The first migration *after* the requested revision seals its epoch.
        // Forward-only Forget archives never grant a historical read authority.
        if let Some(record) = records.iter().rev().find(|record|
            matches!(&record.intent, DurableTransactionIntent::SchemaMigration { .. })) {
            let DurableTransactionIntent::SchemaMigration { program, migration_complement, .. } = &record.intent else { unreachable!() };
            let epoch = pinned.root().historical.retained_schema_epochs
                .get(&record.source_revision).ok_or_else(unavailable)?;
            if !migration_complement.retains_permanent_source_preimage718()
                || !store.historical_epoch_anchors().contains_key(&record.id)
                || epoch.effect_id != record.id.0 || epoch.source_revision != record.source_revision
                || epoch.target_revision != record.target_revision || epoch.program != *program
                || record.validate_identity().is_err()
            { return Err(unavailable()); }
            Ok((epoch.source_context.as_ref(), Some(record.id)))
        } else {
            Ok((pinned.source_semantic_context460(), None))
        }
    }

    /// Admit one read-only historical source under the original committed
    /// causal chain. Same-epoch reads retain only sparse Carrier preimages.
    pub fn historical_read1043(
        &self,
        pinned: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
        target: RevisionId,
    ) -> Result<(RuntimeReadSource1054, kernel_semantics::SemanticRegistry,
        Option<RuntimeHistoricalHistory1043>), RuntimeHistoricalSnapshotError> {
        use crate::allocation_phase1037::Phase;
        let _total = Phase::start("history1055_total");
        let unavailable = || RuntimeHistoricalSnapshotError::Unavailable { revision: target };
        let mut store = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        let profile = pass653_profile_derive_enabled();
        let started = std::time::Instant::now();
        let probe = Phase::start("history1055_chain");
        let records = self.historical_query_chain1043(&store, pinned, target)?;
        let (context, archive) = Self::historical_query_epoch1043(&store, pinned, target, &records)?;
        let chain_ns = started.elapsed().as_nanos();
        drop(probe);
        let phase = std::time::Instant::now();
        let probe = Phase::start("history1055_ideal");
        let history = store.pin_revision_effect_ideal1043(target)?
            .map(|records| RuntimeHistoricalHistory1043 { records: Arc::new(records) });
        let ideal_ns = phase.elapsed().as_nanos();
        drop(probe);
        if target == pinned.revision_id() {
            return Ok((RuntimeReadSource1054::Checkpoint(pinned.clone()), store.semantic_registry().clone(), history));
        }
        if let Some(effect) = archive {
            let material = retained_epoch_source1109(&mut store, effect, target)?;
            let semantic = crate::recovery::replay_archived_revisions1109(&material, target, |_| Ok(()))?;
            if semantic.id() != target || semantic.semantic_context() != context { return Err(unavailable()); }
            let physical = recover_cold_historical_physical_source721(&material, &semantic)?;
            let registry = material.semantic_registry().clone();
            let root = RuntimeRevisionBundle::build_native_checkpoint380(semantic.into_rowless_candidate(), physical, &[], &registry)?;
            return Ok((RuntimeReadSource1054::Checkpoint(RuntimeRevisionSnapshot { root: Arc::new(root) }), registry, history));
        }
        let registry = store.semantic_registry().clone();
        let phase = std::time::Instant::now();
        let probe = Phase::start("history1055_binding");
        pinned.bind_source_epoch(context.schema.relations().map(|r| r.id))?;
        let binding_ns = phase.elapsed().as_nanos();
        drop(probe);
        let mut gamma_ns = 0u128;
        let mut overlay_ns = 0u128;
        let mut relations = Vec::with_capacity_in(context.schema.relations().count(), cfmd_allocator::HistoryAllocation);
        for relation in context.schema.relations().map(|r| r.id) {
            let phase = std::time::Instant::now();
            let probe = Phase::start("history1055_leaf_audit");
            let epoch = pinned.root().physical.pin_relation_epoch307(relation)?;
            let leaf = epoch.source();
            let certified = epoch.certify_historical_leaf1055()?;
            let admitted = epoch.admitted_b1_source330()?;
            gamma_ns += phase.elapsed().as_nanos();
            drop(probe);
            let phase = std::time::Instant::now();
            let probe = Phase::start("history1055_carrier_overlay");
            let effects = Self::source_retained_carrier_effects1053(store.semantic_registry(), pinned, relation, &records, false)?;
            let explicit = kernel_query::SourceHistoricalOrder1110::required1110(&admitted, &effects).ok_or_else(unavailable)?;
            let read_head = |handle| {
                let present = admitted.contains_occurrence_handle1056(handle);
                let row = leaf.row(handle);
                if present != row.is_some() { return None; }
                if let Some(row) = &row && !admitted.certifies_physical_row_for_handle(handle, row).ok()? { return None; }
                Some(row.map(std::borrow::Cow::Owned))
            };
            let endpoint = kernel_query::SourceCarrierOverlay1053::reverse_from_admitted_chain1056(
                &admitted, read_head, target, &effects,
            );
            if std::env::var_os("CFMD_HISTORY1055_AUDIT").is_some() {
                let oracle = kernel_query::SourceCarrierOverlay1053::reverse_from_committed_chain(
                    relation, pinned.revision_id(), admitted.occurrence_count(),
                    admitted.iter_occurrence_handles_by_identity1109(), read_head, target, &effects,
                );
                match (&endpoint, &oracle) {
                    (Some(a), Some(b)) if a.len() == b.len() && a.changes().eq(b.changes()) => {},
                    (None, None) => {},
                    _ => { eprintln!("CONT1056_HISTORICAL_SUFFIX_ORACLE_MISMATCH"); return Err(unavailable()); }
                }
            }
            let endpoint = endpoint.ok_or_else(unavailable)?;
            if endpoint.changes().any(|(handle, row)| row.is_some() && handle.slot == usize::MAX) { return Err(unavailable()); }
            if !admitted.certify_historical_set_edits1055(endpoint.changes().map(|(h,r)| (h,r.map(Vec::as_slice))))
                .map_err(PhysicalExecutionError::from)? { return Err(unavailable()); }
            let order = if explicit {
                Some(kernel_query::SourceHistoricalOrder1110::certify1110(&admitted, &endpoint, &effects).ok_or_else(unavailable)?)
            } else { None };
            relations.push(HistoricalRelation1054 { relation, admitted: certified, count: endpoint.len(), edits: endpoint.into_shared1054(), order });
            overlay_ns += phase.elapsed().as_nanos();
            drop(probe);
        }
        relations.sort_unstable_by_key(|entry| entry.relation);
        let source = HistoricalSource1054 { target, head: pinned.clone(), relations };
        let phase = std::time::Instant::now();
        let probe = Phase::start("history1055_nonrelation_replay");
        let mut state = pinned.root().revision.clone_non_relation_state();
        let mut roundtrip_scratch = kernel_durability::HistoricalModelRoundtripScratch1056::default();
        let audit = std::env::var_os("CFMD_HISTORY1055_AUDIT").is_some();
        for record in records.iter() {
            match &record.change {
                DurableRevisionChange::RelationData { .. } => {},
                DurableRevisionChange::MixedRevision { model_delta, model_complement: Some(reverse), .. } => {
                    let phase = Phase::start("history1056_nonrelation_roundtrip");
                    let accepted = model_delta.certifies_reverse_roundtrip1056(reverse, state.view(), &mut roundtrip_scratch);
                    drop(phase);
                    if audit {
                        let mut check = state.clone();
                        reverse.apply_to_nonrelation_in1063(check.non_relation_mut(), cfmd_allocator::HistoryScratchAllocation);
                        model_delta.apply_to_nonrelation_in1063(check.non_relation_mut(), cfmd_allocator::HistoryScratchAllocation);
                        if accepted != (check == state) {
                            eprintln!("CONT1056_NONRELATION_ROUNDTRIP_ORACLE_MISMATCH");
                            return Err(unavailable());
                        }
                    }
                    if !accepted { return Err(unavailable()); }
                    let _phase = Phase::start("history1056_nonrelation_apply");
                    reverse.apply_to_nonrelation_in1063(state.non_relation_mut(), cfmd_allocator::HistoryScratchAllocation);
                },
                _ => return Err(unavailable()),
            }
        }
        drop(roundtrip_scratch);
        let nonrelation_ns = phase.elapsed().as_nanos();
        drop(probe);
        let phase = std::time::Instant::now();
        let probe = Phase::start("history1055_semantic_derivative");
        let derivative = source.validate_semantics1055(&registry, &state);
        let semantic_ns = phase.elapsed().as_nanos();
        drop(probe);
        if std::env::var_os("CFMD_HISTORY1055_AUDIT").is_some() {
            let oracle = (|| -> Result<(), RuntimeHistoricalSnapshotError> {
                let semantic = kernel_revision::RowlessRevisionCandidate::build_checkpoint_from_admitted_source(
                    target, context, &registry, state, &source,
                )?;
                let measure = kernel_validation::dynamic_violation_measure_from_source(
                    context, &registry, semantic.non_relation_view().fields, semantic.dense_type_extents(),
                    &source, semantic.model_rule_witnesses(),
                ).map_err(PhysicalExecutionError::from)?;
                if !measure.is_zero() { return Err(PhysicalExecutionError::CandidateViolationStateNonZero.into()); }
                Ok(())
            })();
            if derivative.is_ok() != oracle.is_ok() {
                eprintln!("CONT1055_HISTORY_ORACLE_MISMATCH,derivative={derivative:?},oracle={oracle:?}");
                return Err(unavailable());
            }
        }
        derivative?;
        if profile { eprintln!("CONT1055_HISTORY_PROFILE,chain_ns={chain_ns},ideal_ns={ideal_ns},binding_ns={binding_ns},gamma_ns={gamma_ns},overlay_ns={overlay_ns},nonrelation_ns={nonrelation_ns},semantic_ns={semantic_ns}"); }
        Ok((RuntimeReadSource1054::Historical(Arc::new(source)), registry, history))
    }
}
