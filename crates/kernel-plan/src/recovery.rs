use super::{
    Arc, BTreeMap, DurabilityError, DurableArtifactCore, DurablePhysicalArtifactSpec,
    DurableRelationLayoutKind, DurableRelationMutation, DurableRevisionChange,
    DurableSemanticKeyPart, LayoutBinding, LayoutFamily, LayoutId, NativeColumn, NativeRelation,
    PhysicalExecutionError, PhysicalRecoveryPolicy, PhysicalRecoveryReport, PhysicalStore,
    RecoveryScan, RelExpr, RelQueryError, RelationBaseWitness, RelationDelta, RevisionId,
    RuntimeMaterializationSpec, RuntimeRecoveryError, RuntimeRevisionBundle, SemanticId,
    SemanticIndexBinding, SemanticIndexKeyPart, Value, VecDeque,
};
use crate::semantic_key::{
    ResolvedSemanticIndexKeyPart, resolve_semantic_key_binding, resolved_semantic_index_row_key,
};
use crate::semantic_rows::{canonical_semantic_row_key, semantic_rows_equal};
use crate::storage_impl::PhysicalRecoveryInputs;

/// Versioned semantic compiler selection for runtime recovery.
///
/// The durable source of the compiler inputs is the canonical materialization
/// specification set plus the recovered semantic context. This option controls
/// recompilation only; it is never a persisted physical authority or a trusted
/// assertion that a query is eligible. Every reopened candidate is typechecked
/// and admitted against the *replayed* revision, otherwise generic compilation
/// is used. Legacy recovery remains the default for existing stores.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecoveryGammaCompiler {
    Persisted,
    Legacy,
    ExactI64V1,
}

/// Replays the committed logical WAL tail over one exact durable base
/// revision. Incremental relation-data records preserve one pinned semantic
/// context; full-revision records atomically replace `(S, Γ, M)` and are the
/// correctness-first durable path for schema/semantic/lifecycle migrations.
pub fn replay_durable_revisions(
    base_revision: &kernel_revision::Revision,
    scan: &RecoveryScan,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<kernel_revision::Revision, RuntimeRecoveryError> {
    replay_durable_revisions_to(base_revision, scan, registry, None, None, &mut |_| Ok(()))
}

pub fn replay_durable_revisions_until(
    base_revision: &kernel_revision::Revision,
    scan: &RecoveryScan,
    registry: &kernel_semantics::SemanticRegistry,
    target_revision: RevisionId,
) -> Result<kernel_revision::Revision, RuntimeRecoveryError> {
    replay_durable_revisions_to(
        base_revision,
        scan,
        registry,
        Some(target_revision),
        None,
        &mut |_| Ok(()),
    )
}

/// Replays one authenticated source chain and returns its terminal revision,
/// exposing each intermediate source to a read-only proof in the same pass.
pub(crate) fn replay_durable_revisions_until_observed696(
    base_revision: &kernel_revision::Revision,
    scan: &RecoveryScan,
    registry: &kernel_semantics::SemanticRegistry,
    terminal_revision: RevisionId,
    mut observe: impl FnMut(&kernel_revision::Revision) -> Result<(), RuntimeRecoveryError>,
) -> Result<kernel_revision::Revision, RuntimeRecoveryError> {
    replay_durable_revisions_to(
        base_revision,
        scan,
        registry,
        Some(terminal_revision),
        None,
        &mut observe,
    )
}

/// Replays one causal WAL stream and exposes only source-authenticated revisions.
/// The callback does not acquire publication authority and cannot skip commits.
pub(crate) fn replay_durable_revisions_observed683(
    base_revision: &kernel_revision::Revision,
    scan: &RecoveryScan,
    registry: &kernel_semantics::SemanticRegistry,
    terminal_revision: RevisionId,
    mut observe: impl FnMut(&kernel_revision::Revision) -> Result<(), RuntimeRecoveryError>,
) -> Result<(), RuntimeRecoveryError> {
    replay_durable_revisions_to(
        base_revision,
        scan,
        registry,
        Some(terminal_revision),
        None,
        &mut observe,
    )
    .map(|_| ())
}

/// Archive replay carries the admitted B1 allocation frontier from its exact
/// checkpoint, including a retired or filtered highest occurrence slot.
pub(crate) fn replay_archived_revisions1109(
    material: &kernel_durability::HistoricalEpochMaterial,
    terminal: RevisionId,
    mut observe: impl FnMut(&kernel_revision::Revision) -> Result<(), RuntimeRecoveryError>,
) -> Result<kernel_revision::Revision, RuntimeRecoveryError> {
    let baseline = material.exact_physical_checkpoint721();
    replay_durable_revisions_to(
        material.checkpoint(),
        material.recovery_scan(),
        material.semantic_registry(),
        Some(terminal),
        baseline.as_ref().map(|image| image.relations.as_slice()),
        &mut observe,
    )
}

fn seed_replay_witnesses1109(
    revision: &mut kernel_revision::Revision,
    images: &[kernel_durability::DurablePhysicalRelationImage],
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<
    kernel_persistent::PersistentOrdMap<SemanticId, RelationBaseWitness>,
    RuntimeRecoveryError,
> {
    let mut witnesses = RuntimeRevisionBundle::relation_base_witnesses(revision, registry)?;
    for relation in images {
        let witness = witnesses
            .get(&relation.relation)
            .cloned()
            .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
        let frontier = usize::try_from(relation.next_occurrence_slot)
            .map_err(|_| RuntimeRecoveryError::BaseRevisionMismatch)?;
        witnesses.insert(
            relation.relation,
            witness
                .restore_checkpoint_frontier1048(frontier)
                .map_err(PhysicalExecutionError::from)?,
        );
    }
    for (_, witness) in &witnesses {
        revision.bind_relation_carrier_authority(witness)?;
    }
    Ok(witnesses)
}

#[cfg(test)]
thread_local! {
    pub(crate) static J1_FORCE_LEGACY_REPLAY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(test)]
thread_local! {
    pub(crate) static R4_CARRIER_APPEND_HITS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
pub(crate) static J1_INCREMENTAL_RECOVERY_HITS: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(0);

#[cfg(test)]
pub(crate) static J1_DIRECT_ROOT_BORROW_HITS: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(0);

#[cfg(test)]
thread_local! {
    pub(crate) static J1_DIRECT_RELATION_VISITS: std::cell::Cell<usize> =
        const { std::cell::Cell::new(0) };
}

/// Exactly one source of certified B1 witnesses is admitted per replay fold.
/// The direct path borrows from the physical root; logical-only WAL replay
/// retains its independent revision witness chain until full root cut-over.
enum CarrierReplaySource<'a> {
    Retained(&'a mut Option<kernel_persistent::PersistentOrdMap<SemanticId, RelationBaseWitness>>),
    Direct(&'a crate::DirectRelationSetRoot),
}

/// Exact original Carrier update semantics: a replaced occurrence retains its
/// Bag rank and handle. B1 issues and certifies the complete edit as one fold.
fn replay_native_carrier_mixed841(
    source: &kernel_revision::Revision,
    target: RevisionId,
    effect: &kernel_semantics::CarrierCommitEffect,
    model_delta: Option<&kernel_durability::DurableModelDelta>,
    registry: &kernel_semantics::SemanticRegistry,
    physical: Option<&crate::DirectRelationSetRoot>,
    mut retained: Option<
        &mut Option<kernel_persistent::PersistentOrdMap<SemanticId, RelationBaseWitness>>,
    >,
) -> Result<kernel_revision::Revision, RuntimeRecoveryError> {
    if source.id() != effect.source_revision()
        || target != effect.target_revision()
        || physical.is_some_and(|root| root.revision() != source.id())
    {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    type Patch = (
        Vec<(kernel_types::StableRowHandle, kernel_query::Row)>,
        Vec<(
            kernel_types::StableRowHandle,
            kernel_query::Row,
            kernel_query::Row,
            Arc<kernel_model::Carrier>,
        )>,
        Vec<Arc<kernel_model::Carrier>>,
    );
    let mut patches = BTreeMap::<SemanticId, Patch>::new();
    for mutation in effect.mutations() {
        match mutation {
            kernel_semantics::CarrierMutation::Create { new } => {
                if let kernel_model::CarrierOwner::Relation(relation) = new.owner() {
                    if new.source_revision() != target || new.relation_row().is_none() {
                        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
                    }
                    patches.entry(relation).or_default().2.push(Arc::clone(new));
                }
            }
            kernel_semantics::CarrierMutation::Delete {
                source: handle,
                old,
            } => {
                if let kernel_model::CarrierOwner::Relation(relation) = handle.owner {
                    if handle.revision != source.id()
                        || old.owner() != handle.owner
                        || old.occurrence() != handle.occurrence
                    {
                        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
                    }
                    patches.entry(relation).or_default().0.push((
                        handle.occurrence,
                        old.relation_row()
                            .cloned()
                            .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?,
                    ));
                }
            }
            kernel_semantics::CarrierMutation::Update {
                source: handle,
                old,
                new,
            } => {
                if let kernel_model::CarrierOwner::Relation(relation) = handle.owner {
                    if handle.revision != source.id()
                        || old.owner() != handle.owner
                        || new.owner() != handle.owner
                        || new.source_revision() != target
                        || old.occurrence() != handle.occurrence
                        || new.occurrence() != handle.occurrence
                    {
                        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
                    }
                    patches.entry(relation).or_default().1.push((
                        handle.occurrence,
                        old.relation_row()
                            .cloned()
                            .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?,
                        new.relation_row()
                            .cloned()
                            .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?,
                        Arc::clone(new),
                    ));
                }
            }
        }
    }
    let mut state = source.state().clone();
    let source_witnesses = if physical.is_none() {
        Some(match retained.as_ref().and_then(|slot| slot.as_ref()) {
            Some(witnesses) => witnesses.clone(),
            None => RuntimeRevisionBundle::relation_base_witnesses(source, registry)?,
        })
    } else {
        None
    };
    let mut next_witnesses = source_witnesses.clone();
    for (relation, (mut removed, mut updated, created)) in patches {
        let witness = if let Some(physical) = physical {
            physical
                .pin_relation_epoch307(relation)?
                .admitted_b1_source330()?
        } else {
            source_witnesses
                .as_ref()
                .and_then(|w| w.get(&relation))
                .cloned()
                .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?
        };
        let source_rows = state
            .model
            .relations
            .get_shared(&relation)
            .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
        if !source_rows.is_carrier_owned() || source_rows.len() != witness.occurrence_count() {
            return Err(RuntimeRecoveryError::BaseRevisionMismatch);
        }
        removed.sort_unstable_by_key(|(handle, _)| *handle);
        updated.sort_unstable_by_key(|(handle, _, _, _)| *handle);
        let updated_edits = updated
            .iter()
            .map(|(handle, old, new, _)| (*handle, old.clone(), new.clone()))
            .collect::<Vec<_>>();
        let created_rows = created
            .iter()
            .map(|new| {
                new.relation_row()
                    .cloned()
                    .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)
            })
            .collect::<Result<Vec<_>, _>>()?;
        let issued = witness
            .advance_exact_source_mixed652(
                target,
                &removed,
                &updated_edits,
                &created_rows,
                registry,
            )
            .map_err(PhysicalExecutionError::from)?;
        if issued.created_handles()
            != created
                .iter()
                .map(|new| new.occurrence())
                .collect::<Vec<_>>()
        {
            return Err(RuntimeRecoveryError::BaseRevisionMismatch);
        }
        if let Some(next) = next_witnesses.as_mut() {
            next.insert(relation, issued.successor().clone());
        }
        let mut removed_positions = Vec::with_capacity(removed.len());
        let mut updated_positions = Vec::with_capacity(updated.len());
        for (handle, expected) in &removed {
            let position = source_rows
                .carrier_rank_in_order(*handle)
                .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
            if source_rows
                .carrier_at(position)
                .and_then(|carrier| carrier.relation_row())
                != Some(expected)
            {
                return Err(RuntimeRecoveryError::BaseRevisionMismatch);
            }
            removed_positions.push(position);
        }
        for (handle, expected, _, new) in &updated {
            let position = source_rows
                .carrier_rank_in_order(*handle)
                .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
            if source_rows
                .carrier_at(position)
                .and_then(|carrier| carrier.relation_row())
                != Some(expected)
            {
                return Err(RuntimeRecoveryError::BaseRevisionMismatch);
            }
            updated_positions.push((position, Arc::clone(new)));
        }
        removed_positions.sort_unstable();
        updated_positions.sort_unstable_by_key(|(position, _)| *position);
        if removed_positions.windows(2).any(|pair| pair[0] == pair[1])
            || updated_positions
                .windows(2)
                .any(|pair| pair[0].0 == pair[1].0)
            || !state.model.relations.patch_carriers_native(
                relation,
                &removed_positions,
                &updated_positions,
                created,
            )
        {
            return Err(RuntimeRecoveryError::BaseRevisionMismatch);
        }
    }
    if let Some(delta) = model_delta {
        delta.apply_to_nonrelation(state.non_relation_mut());
    }
    let revision =
        kernel_revision::Revision::build(target, source.semantic_context(), registry, state)?
            .canonicalize_nonreferencing_recovery_frames();
    if let (Some(slot), Some(next)) = (retained.take(), next_witnesses) {
        let mut admitted = kernel_persistent::PersistentOrdMap::default();
        for (relation, witness) in &next {
            admitted.insert(
                *relation,
                witness
                    .admitted_source_epoch(target, revision.semantic_context())
                    .map_err(PhysicalExecutionError::from)?,
            );
        }
        *slot = Some(admitted);
    }
    Ok(revision)
}

/// Carries an exact source-bound B1 witness chain across carrier-framed WAL
/// transitions. Unsupported identities and semantic changes return to the
/// independent, fully validating recovery path.
fn replay_carrier_delta_incremental(
    source: &kernel_revision::Revision,
    target_revision: RevisionId,
    carrier_effect: &kernel_semantics::CarrierCommitEffect,
    model_delta: Option<&kernel_durability::DurableModelDelta>,
    registry: &kernel_semantics::SemanticRegistry,
    source_authority: CarrierReplaySource<'_>,
    mut projection: Option<&mut Vec<(SemanticId, kernel_query::RelationBaseDeltaAdvance)>>,
) -> Option<kernel_revision::Revision> {
    #[cfg(test)]
    if J1_FORCE_LEGACY_REPLAY.with(std::cell::Cell::get) {
        return None;
    }
    if carrier_effect.source_revision() != source.id()
        || carrier_effect.target_revision() != target_revision
    {
        return None;
    }
    if carrier_effect.mutations().iter().any(|mutation| {
        matches!(
            mutation,
            kernel_semantics::CarrierMutation::Update { source, new, .. }
                if new.occurrence() == source.occurrence
        )
    }) {
        let physical = match &source_authority {
            CarrierReplaySource::Direct(root) => Some(*root),
            CarrierReplaySource::Retained(_) => None,
        };
        let issued = replay_native_carrier_mixed841(
            source,
            target_revision,
            carrier_effect,
            model_delta,
            registry,
            physical,
            None,
        )
        .ok()?;
        if let CarrierReplaySource::Retained(retained) = source_authority {
            *retained = None;
        }
        return Some(issued);
    }
    let mut patches = BTreeMap::<
        SemanticId,
        (
            Vec<(kernel_types::StableRowHandle, Arc<kernel_model::Carrier>)>,
            Vec<Arc<kernel_model::Carrier>>,
        ),
    >::new();
    for mutation in carrier_effect.mutations() {
        match mutation {
            kernel_semantics::CarrierMutation::Create { new } => {
                if let kernel_model::CarrierOwner::Relation(relation) = new.owner() {
                    new.relation_row()?;
                    if new.source_revision() != target_revision {
                        return None;
                    }
                    patches.entry(relation).or_default().1.push(Arc::clone(new));
                }
            }
            kernel_semantics::CarrierMutation::Update {
                source: handle,
                old,
                new,
            } => {
                let kernel_model::CarrierOwner::Relation(relation) = handle.owner else {
                    continue;
                };
                if handle.revision != source.id()
                    || old.owner() != handle.owner
                    || new.owner() != handle.owner
                    || new.source_revision() != target_revision
                    || old.occurrence() != handle.occurrence
                    || old.relation_row().is_none()
                    || new.relation_row().is_none()
                {
                    return None;
                }
                let patch = patches.entry(relation).or_default();
                patch.0.push((handle.occurrence, Arc::clone(old)));
                patch.1.push(Arc::clone(new));
            }
            kernel_semantics::CarrierMutation::Delete {
                source: handle,
                old,
            } => {
                let kernel_model::CarrierOwner::Relation(relation) = handle.owner else {
                    continue;
                };
                if handle.revision != source.id()
                    || old.owner() != handle.owner
                    || old.occurrence() != handle.occurrence
                    || old.relation_row().is_none()
                {
                    return None;
                }
                patches
                    .entry(relation)
                    .or_default()
                    .0
                    .push((handle.occurrence, Arc::clone(old)));
            }
        }
    }
    if patches.is_empty() {
        return None;
    }

    let mut candidate = source.clone();
    let physical_source = match &source_authority {
        CarrierReplaySource::Direct(physical) => Some(*physical),
        CarrierReplaySource::Retained(_) => None,
    };
    if let Some(physical) = physical_source
        && (physical.revision() != source.id()
            || physical.relation_count() != source.semantic_context().schema.relations().count())
    {
        return None;
    }
    let owned_witnesses = match &source_authority {
        CarrierReplaySource::Retained(retained) => {
            Some(if let Some(previous) = retained.as_ref() {
                previous.clone()
            } else {
                let witnesses =
                    RuntimeRevisionBundle::relation_base_witnesses(&candidate, registry).ok()?;
                for (_, witness) in &witnesses {
                    candidate.bind_relation_carrier_authority(witness).ok()?;
                }
                witnesses
            })
        }
        CarrierReplaySource::Direct(_) => None,
    };
    // A relation-only change cannot modify another relation's Γ/FIFO
    // observation while the schema/Γ contract remains pinned. The direct
    // root owns every untouched occurrence, so only touched receipts need
    // to be advanced. Mixed model changes retain the complete witness
    // frontier for their lifecycle and global-rule validation.
    let relation_only_direct = physical_source.is_some()
        && model_delta.is_none_or(kernel_durability::DurableModelDelta::is_empty);
    let selected_relations = if relation_only_direct {
        patches.keys().copied().collect::<Vec<_>>()
    } else {
        source
            .semantic_context()
            .schema
            .relations()
            .map(|definition| definition.id)
            .collect::<Vec<_>>()
    };
    let source_witnesses = selected_relations
        .into_iter()
        .map(|relation| {
            source.semantic_context().schema.relation(relation)?;
            let witness = if let Some(physical) = physical_source {
                physical
                    .pin_relation_epoch307(relation)
                    .ok()?
                    .admitted_b1_source330()
                    .ok()?
            } else {
                owned_witnesses.as_ref()?.get(&relation)?.clone()
            };
            Some((relation, witness))
        })
        .collect::<Option<BTreeMap<_, _>>>()?;
    let mut next_witnesses = kernel_persistent::PersistentOrdMap::default();
    let mut certified_deltas = BTreeMap::new();
    let mut certified_advances = BTreeMap::new();
    let deletion_candidate = model_delta.is_some_and(|delta| {
        !delta.lifecycle_entities_removed.is_empty()
            && delta.lifecycle_entities_inserted.is_empty()
            && delta.lifecycle_roots_inserted.is_empty()
            && delta.carriers.iter().all(|patch| patch.inserted.is_empty())
            && delta.fields.iter().all(|patch| patch.value.is_none())
            && delta
                .lifecycle_keeps_alive
                .iter()
                .all(|patch| patch.inserted.is_empty())
    });
    let mut deletion_deltas = BTreeMap::new();
    let mut deletion_positions = BTreeMap::new();
    let mut state = candidate.state().clone();
    let mut append_only = model_delta.is_none_or(kernel_durability::DurableModelDelta::is_empty);
    for (relation, witness) in &source_witnesses {
        #[cfg(test)]
        if physical_source.is_some() {
            J1_DIRECT_RELATION_VISITS.with(|counter| counter.set(counter.get() + 1));
        }
        if witness.revision() != source.id()
            || witness.semantic_context() != source.semantic_context()
        {
            return None;
        }
        let rows = state.model.relations.get_shared(&relation)?;
        if !rows.is_carrier_owned() || rows.len() != witness.occurrence_count() {
            return None;
        }
        let (removed, inserted) = patches.remove(&relation).unwrap_or_default();
        if !removed.is_empty() {
            append_only = false;
        }
        let delta = RelationDelta {
            removed: removed
                .iter()
                .map(|(_, carrier)| carrier.relation_row().cloned())
                .collect::<Option<Vec<_>>>()?,
            inserted: inserted
                .iter()
                .map(|carrier| carrier.relation_row().cloned())
                .collect::<Option<Vec<_>>>()?,
            result_type: witness.result_type().clone(),
        };
        let advance = witness
            .advance_with_source_positions_owned(target_revision, delta, registry)
            .ok()?;
        if !removed
            .iter()
            .map(|(handle, _)| *handle)
            .eq(advance.removed_handles().iter().copied())
            || !inserted
                .iter()
                .map(|carrier| carrier.occurrence())
                .eq(advance.inserted_handles().iter().copied())
        {
            return None;
        }
        let definition = source.semantic_context().schema.relation(*relation)?;
        let equivalences = match &definition.semantics {
            kernel_schema::RelationSemantics::Set {
                column_equivalences,
            }
            | kernel_schema::RelationSemantics::Bag {
                column_equivalences,
            } => column_equivalences,
        };
        for (handle, expected) in &removed {
            let position = rows.carrier_rank_in_order(*handle)?;
            if advance
                .removed_positions()
                .binary_search(&position)
                .is_err()
            {
                return None;
            }
            let actual = rows.carrier_at(position)?;
            if actual.owner() != expected.owner()
                || actual.occurrence() != expected.occurrence()
                || !semantic_rows_equal(
                    actual.relation_row()?,
                    expected.relation_row()?,
                    equivalences,
                    source.semantic_context(),
                    registry,
                )
                .ok()?
            {
                return None;
            }
        }
        if deletion_candidate && !advance.exact_delta().is_empty() {
            deletion_positions.insert(*relation, advance.removed_positions().to_vec());
            deletion_deltas.insert(*relation, advance.exact_delta().clone());
        }
        if (!removed.is_empty() || !inserted.is_empty())
            && !state.model.relations.patch_carriers_persistent(
                *relation,
                advance.removed_positions(),
                inserted,
            )
        {
            return None;
        }
        if physical_source.is_none() {
            next_witnesses.insert(*relation, advance.successor().clone());
        }
        if let Some(output) = projection.as_deref_mut() {
            output.push((*relation, advance));
        } else if !advance.exact_delta().is_empty() {
            certified_advances.insert(*relation, advance);
        }
    }
    if !append_only {
        if let Some(projected) = projection.as_deref() {
            for (relation, advance) in projected {
                if !advance.exact_delta().is_empty() {
                    certified_deltas.insert(*relation, advance.exact_delta().clone());
                    certified_advances.insert(*relation, advance.clone());
                }
            }
        } else {
            for (relation, receipt) in &certified_advances {
                certified_deltas.insert(*relation, receipt.exact_delta().clone());
            }
        }
    }
    if !patches.is_empty() {
        return None;
    }
    if let Some(delta) = model_delta {
        delta.apply_to(&mut state);
    }
    let certified_witnesses = source_witnesses
        .iter()
        .map(|(relation, witness)| (*relation, witness))
        .collect::<BTreeMap<_, _>>();
    let append_candidates = if append_only {
        match projection.as_deref() {
            Some(projected) => projected
                .iter()
                .filter(|(_, receipt)| !receipt.exact_delta().inserted.is_empty())
                .map(|(relation, receipt)| (*relation, receipt.exact_delta().inserted.as_slice()))
                .collect::<Vec<_>>(),
            None => certified_advances
                .iter()
                .filter(|(_, receipt)| !receipt.exact_delta().inserted.is_empty())
                .map(|(relation, receipt)| (*relation, receipt.exact_delta().inserted.as_slice()))
                .collect::<Vec<_>>(),
        }
    } else {
        Vec::new()
    };
    let scalar = if append_only && !append_candidates.is_empty() {
        None
    } else {
        kernel_revision::Revision::build_certified_scalar_mixed_successor(
            target_revision,
            &candidate,
            registry,
            &state,
            &certified_deltas,
            &certified_witnesses,
            &certified_advances,
        )
        .ok()
        .flatten()
    };
    let revision = if let Some(revision) = scalar {
        Ok(revision)
    } else if append_only && !append_candidates.is_empty() {
        let direct = kernel_revision::Revision::build_append_only_bag_carrier_successor(
            target_revision,
            &candidate,
            registry,
            state.clone(),
            &append_candidates,
        );
        #[cfg(test)]
        if direct.is_ok() {
            R4_CARRIER_APPEND_HITS.with(|hits| hits.set(hits.get() + 1));
        }
        direct.or_else(|_| {
            kernel_revision::Revision::build(
                target_revision,
                candidate.semantic_context(),
                registry,
                state.clone(),
            )
        })
    } else if deletion_candidate {
        let delta = model_delta?;
        let removed_memberships = delta
            .carriers
            .iter()
            .flat_map(|patch| {
                patch
                    .removed
                    .iter()
                    .map(move |entity| (patch.carrier, *entity))
            })
            .collect::<Vec<_>>();
        let removed_entities = removed_memberships
            .iter()
            .map(|(_, entity)| *entity)
            .collect::<std::collections::BTreeSet<_>>();
        let declared_removals = delta
            .lifecycle_entities_removed
            .iter()
            .copied()
            .collect::<std::collections::BTreeSet<_>>();
        let exact = if removed_entities == declared_removals && !removed_memberships.is_empty() {
            kernel_revision::Revision::build_exact_object_delete_successor(
                target_revision,
                &candidate,
                registry,
                state.clone(),
                &removed_memberships,
                &deletion_deltas,
                &deletion_positions,
                carrier_effect.clone(),
            )
            .map(|(revision, _)| revision)
        } else {
            Err(kernel_revision::RevisionError::InvalidRelationOnlyTransition)
        };
        exact.or_else(|_| {
            kernel_revision::Revision::build_monotone_object_successor(
                target_revision,
                &candidate,
                registry,
                state.clone(),
            )
        })
    } else if model_delta.is_some_and(|delta| !delta.is_empty()) {
        let source_bases = source_witnesses
            .iter()
            .map(|(relation, witness)| (*relation, witness))
            .collect::<BTreeMap<_, _>>();
        let monotone =
            kernel_revision::Revision::build_monotone_object_successor_with_source_witnesses(
                target_revision,
                &candidate,
                registry,
                state.clone(),
                &source_bases,
            );
        monotone.or_else(|_| {
            kernel_revision::Revision::build(
                target_revision,
                candidate.semantic_context(),
                registry,
                state.clone(),
            )
        })
    } else {
        kernel_revision::Revision::build(
            target_revision,
            candidate.semantic_context(),
            registry,
            state.clone(),
        )
    }
    .ok()?
    .canonicalize_nonreferencing_recovery_frames();
    for (relation, _) in &next_witnesses {
        let expected = state.model.relations.get_shared(&relation)?;
        let actual = revision.state().model.relations.get_shared(&relation)?;
        if !actual.shares_storage_with(expected) {
            return None;
        }
    }
    if let CarrierReplaySource::Retained(retained) = source_authority {
        *retained = Some(next_witnesses);
    }
    #[cfg(test)]
    if physical_source.is_some() {
        J1_DIRECT_ROOT_BORROW_HITS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
    #[cfg(test)]
    J1_INCREMENTAL_RECOVERY_HITS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    Some(revision)
}

#[allow(
    clippy::too_many_lines,
    reason = "Carrier replay validates exact source identity and applies one atomic relation-patch protocol."
)]
fn replay_carrier_framed_change(
    source: &kernel_revision::Revision,
    target_revision: RevisionId,
    carrier_effect: &kernel_semantics::CarrierCommitEffect,
    model_delta: Option<&kernel_durability::DurableModelDelta>,
    registry: &kernel_semantics::SemanticRegistry,
    retained: &mut Option<kernel_persistent::PersistentOrdMap<SemanticId, RelationBaseWitness>>,
) -> Result<kernel_revision::Revision, RuntimeRecoveryError> {
    // An explicitly ordered or sparse-frontier epoch must replay exact source
    // identities. Value FIFO is not an identity proof for arbitrary deletes.
    if retained.as_ref().is_some_and(|witnesses| {
        witnesses.values().any(|witness| {
            witness.has_explicit_occurrence_order1106()
                || witness
                    .next_occurrence_slot()
                    .checked_sub(1)
                    .is_some_and(|slot| {
                        !witness.contains_occurrence_handle1056(kernel_types::StableRowHandle {
                            slot,
                            generation: 0,
                        })
                    })
        })
    }) || carrier_effect.mutations().iter().any(|mutation| {
        matches!(mutation,
            kernel_semantics::CarrierMutation::Update { source, new, .. }
                if new.occurrence() == source.occurrence)
    }) {
        return replay_native_carrier_mixed841(
            source,
            target_revision,
            carrier_effect,
            model_delta,
            registry,
            None,
            Some(retained),
        );
    }
    if let Some(revision) = replay_carrier_delta_incremental(
        source,
        target_revision,
        carrier_effect,
        model_delta,
        registry,
        CarrierReplaySource::Retained(retained),
        None,
    ) {
        return Ok(revision);
    }
    *retained = None;
    if carrier_effect.mutations().iter().any(|mutation| {
        matches!(
            mutation,
            kernel_semantics::CarrierMutation::Update { source, new, .. }
                if new.occurrence() == source.occurrence
        )
    }) {
        return replay_native_carrier_mixed841(
            source,
            target_revision,
            carrier_effect,
            model_delta,
            registry,
            None,
            Some(retained),
        );
    }
    if carrier_effect.source_revision() != source.id()
        || carrier_effect.target_revision() != target_revision
    {
        return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
    }

    let mut source = source.clone();
    let witnesses = RuntimeRevisionBundle::relation_base_witnesses(&source, registry)?;
    for (_, witness) in &witnesses {
        source.bind_relation_carrier_authority(witness)?;
    }

    let mut state = source.state().clone();
    let mut patches = BTreeMap::<
        SemanticId,
        (
            Vec<(kernel_types::StableRowHandle, Arc<kernel_model::Carrier>)>,
            Vec<Arc<kernel_model::Carrier>>,
        ),
    >::new();
    for mutation in carrier_effect.mutations() {
        match mutation {
            kernel_semantics::CarrierMutation::Create { new } => {
                let kernel_model::CarrierOwner::Relation(relation) = new.owner() else {
                    continue;
                };
                if new.relation_row().is_none() || new.source_revision() != target_revision {
                    return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
                }
                patches.entry(relation).or_default().1.push(Arc::clone(new));
            }
            kernel_semantics::CarrierMutation::Update { source, old, new } => {
                let kernel_model::CarrierOwner::Relation(relation) = source.owner else {
                    continue;
                };
                if source.revision != carrier_effect.source_revision()
                    || old.owner() != source.owner
                    || new.owner() != source.owner
                    || new.source_revision() != target_revision
                    || old.occurrence() != source.occurrence
                    || old.relation_row().is_none()
                    || new.relation_row().is_none()
                {
                    return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
                }
                let patch = patches.entry(relation).or_default();
                patch.0.push((source.occurrence, Arc::clone(old)));
                patch.1.push(Arc::clone(new));
            }
            kernel_semantics::CarrierMutation::Delete { source, old } => {
                let kernel_model::CarrierOwner::Relation(relation) = source.owner else {
                    continue;
                };
                if source.revision != carrier_effect.source_revision()
                    || old.owner() != source.owner
                    || old.occurrence() != source.occurrence
                    || old.relation_row().is_none()
                {
                    return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
                }
                patches
                    .entry(relation)
                    .or_default()
                    .0
                    .push((source.occurrence, Arc::clone(old)));
            }
        }
    }

    for (relation, (removed, inserted)) in patches {
        let rows = state
            .model
            .relations
            .get_shared(&relation)
            .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
        if !rows.is_carrier_owned() {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
        // The fallback is still a source-validated WAL replay, not a full
        // relation rebuild. Resolve only the removed occurrence coordinates:
        // for an insert-only record the source may contain millions of rows
        // but no existing occurrence needs to be visited. The carrier root
        // itself owns the order/rank authority, including FIFO identity.
        let mut positions = Vec::with_capacity(removed.len());
        for (occurrence, expected) in removed {
            let Some(position) = rows.carrier_rank_in_order(occurrence) else {
                return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
            };
            let Some(actual) = rows.carrier_at(position) else {
                return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
            };
            let actual_row = actual
                .relation_row()
                .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
            let expected_row = expected
                .relation_row()
                .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
            let definition = source
                .semantic_context()
                .schema
                .relation(relation)
                .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
            let equivalences = match &definition.semantics {
                kernel_schema::RelationSemantics::Set {
                    column_equivalences,
                }
                | kernel_schema::RelationSemantics::Bag {
                    column_equivalences,
                } => column_equivalences,
            };
            if actual.owner() != expected.owner()
                || actual.occurrence() != expected.occurrence()
                || !semantic_rows_equal(
                    actual_row,
                    expected_row,
                    equivalences,
                    source.semantic_context(),
                    registry,
                )?
            {
                return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
            }
            positions.push(position);
        }
        positions.sort_unstable();
        // A repeated removal is not an idempotent occurrence mutation:
        // silently deduplicating it would accept a malformed WAL effect whose
        // realized transition differs from its certified source intent.
        if positions.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
        if !state
            .model
            .relations
            .patch_carriers_persistent(relation, &positions, inserted)
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
    }
    if let Some(model_delta) = model_delta {
        model_delta.apply_to_nonrelation(state.non_relation_mut());
    }
    kernel_revision::Revision::build(target_revision, source.semantic_context(), registry, state)
        .map_err(RuntimeRecoveryError::from)
}

#[allow(
    clippy::too_many_lines,
    reason = "Keep the complete operator or protocol case analysis together."
)]
fn replay_durable_revisions_to(
    base_revision: &kernel_revision::Revision,
    scan: &RecoveryScan,
    registry: &kernel_semantics::SemanticRegistry,
    target_revision: Option<RevisionId>,
    checkpoint_images: Option<&[kernel_durability::DurablePhysicalRelationImage]>,
    observe: &mut impl FnMut(&kernel_revision::Revision) -> Result<(), RuntimeRecoveryError>,
) -> Result<kernel_revision::Revision, RuntimeRecoveryError> {
    if scan.base_revision() != base_revision.id() {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    let mut current = base_revision.clone();
    let mut retained_carrier_witnesses = checkpoint_images
        .map(|images| seed_replay_witnesses1109(&mut current, images, registry))
        .transpose()?;
    observe(&current)?;
    if target_revision == Some(current.id()) {
        return Ok(current);
    }
    for committed in scan.committed() {
        let descriptor = &committed.descriptor;
        if descriptor.source_revision != current.id() {
            return Err(RuntimeRecoveryError::BaseRevisionMismatch);
        }
        if !matches!(
            &descriptor.change,
            DurableRevisionChange::RelationData {
                carrier_effect: Some(_),
                ..
            } | DurableRevisionChange::MixedRevision {
                carrier_effect: Some(_),
                ..
            }
        ) {
            retained_carrier_witnesses = None;
        }
        match &descriptor.change {
            DurableRevisionChange::RelationData {
                semantic_revision,
                relation_mutations,
                carrier_effect,
            } => {
                if *semantic_revision != current.semantic_revision() {
                    return Err(RuntimeRecoveryError::SemanticRevisionMismatch);
                }

                if let Some(carrier_effect) = carrier_effect {
                    current = replay_carrier_framed_change(
                        &current,
                        descriptor.target_revision,
                        carrier_effect,
                        None,
                        registry,
                        &mut retained_carrier_witnesses,
                    )?;
                    observe(&current)?;
                    if target_revision == Some(current.id()) {
                        return Ok(current);
                    }
                    continue;
                }

                let mut candidate = current.relation_update_candidate();
                for mutation in relation_mutations {
                    let relation = RelExpr::Scan(mutation.relation);
                    let result_type = relation
                        .typecheck(current.semantic_context(), registry)
                        .map_err(PhysicalExecutionError::from)?;
                    let old = relation
                        .evaluate(
                            &candidate.state().model,
                            current.semantic_context(),
                            registry,
                        )
                        .map_err(PhysicalExecutionError::from)?;
                    let delta = RelationDelta {
                        inserted: mutation.inserted.clone(),
                        removed: mutation.removed.clone(),
                        result_type,
                    };
                    let next = delta
                        .apply_to_value(old, current.semantic_context(), registry)
                        .map_err(PhysicalExecutionError::from)?;
                    candidate.replace_relation_rows(mutation.relation, next.into_rows());
                }
                current = candidate.build(descriptor.target_revision, registry)?;
            }
            DurableRevisionChange::MixedRevision {
                semantic_revision,
                relation_mutations,
                model_delta,
                carrier_effect,
                ..
            } => {
                if *semantic_revision != current.semantic_revision() {
                    return Err(RuntimeRecoveryError::SemanticRevisionMismatch);
                }
                if let Some(carrier_effect) = carrier_effect {
                    current = replay_carrier_framed_change(
                        &current,
                        descriptor.target_revision,
                        carrier_effect,
                        Some(model_delta),
                        registry,
                        &mut retained_carrier_witnesses,
                    )?;
                    observe(&current)?;
                    if target_revision == Some(current.id()) {
                        return Ok(current);
                    }
                    continue;
                }
                let mut state = current.state().clone();
                for mutation in relation_mutations {
                    let relation = RelExpr::Scan(mutation.relation);
                    let result_type = relation
                        .typecheck(current.semantic_context(), registry)
                        .map_err(PhysicalExecutionError::from)?;
                    let old = relation
                        .evaluate(&state.model, current.semantic_context(), registry)
                        .map_err(PhysicalExecutionError::from)?;
                    let delta = RelationDelta {
                        inserted: mutation.inserted.clone(),
                        removed: mutation.removed.clone(),
                        result_type,
                    };
                    let next = delta
                        .apply_to_value(old, current.semantic_context(), registry)
                        .map_err(PhysicalExecutionError::from)?;
                    state
                        .model
                        .relations
                        .insert(mutation.relation, next.into_rows());
                }
                model_delta.apply_to_nonrelation(state.non_relation_mut());
                current = kernel_revision::Revision::build(
                    descriptor.target_revision,
                    current.semantic_context(),
                    registry,
                    state,
                )?;
            }
            DurableRevisionChange::SchemaMigration => {
                let kernel_durability::DurableTransactionIntent::SchemaMigration {
                    program, ..
                } = &descriptor.intent
                else {
                    return Err(RuntimeRecoveryError::BaseRevisionMismatch);
                };
                let transport = program
                    .verify(current.semantic_context(), registry)
                    .map_err(RuntimeRecoveryError::MigrationTransport)?;
                current = descriptor
                    .replay_schema_migration1106(&current, &transport, registry)
                    .map_err(RuntimeRecoveryError::MigrationTransport)?;
                if let Some(image) = descriptor.physical_transition.as_ref().filter(|image| {
                    !image.incremental
                        && (image.source_issued_query722
                            || !image.row_local_preimages718.is_empty())
                }) {
                    retained_carrier_witnesses = Some(seed_replay_witnesses1109(
                        &mut current,
                        &image.relations,
                        registry,
                    )?);
                }
            }
            DurableRevisionChange::FullRevision
            | DurableRevisionChange::FullRevisionAndMaterializations => {
                current = descriptor.decode_full_revision(registry)?.ok_or(
                    RuntimeRecoveryError::Durability(DurabilityError::Protocol {
                        offset: 0,
                        reason: "full revision record missing full revision payload",
                    }),
                )?;
            }
        }
        observe(&current)?;
        if target_revision == Some(current.id()) {
            return Ok(current);
        }
    }
    if target_revision.is_some() {
        Err(RuntimeRecoveryError::DurableHeadMismatch)
    } else {
        Ok(current)
    }
}

/// Reconstructs a reader-visible runtime root from an exact base revision and
/// the committed logical WAL tail. Physical row handles, indexes and maintained
/// state are regenerated rather than recovered as authority.
// HOSTILE[P161][RECOVERY][KEEP]: full reconstruction boundary; not a normal hot-path fallback.
pub fn recover_runtime_bundle(
    base_revision: &kernel_revision::Revision,
    scan: &RecoveryScan,
    materialization_specs: &[RuntimeMaterializationSpec],
    physical_artifact_specs: &[DurablePhysicalArtifactSpec],
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<RuntimeRevisionBundle, RuntimeRecoveryError> {
    recover_runtime_bundle_with_policy(
        base_revision,
        scan,
        materialization_specs,
        physical_artifact_specs,
        PhysicalRecoveryPolicy::default(),
        registry,
    )
    .map(|(bundle, _)| bundle)
}

pub fn recover_runtime_bundle_with_policy(
    base_revision: &kernel_revision::Revision,
    scan: &RecoveryScan,
    materialization_specs: &[RuntimeMaterializationSpec],
    physical_artifact_specs: &[DurablePhysicalArtifactSpec],
    physical_recovery_policy: PhysicalRecoveryPolicy,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<(RuntimeRevisionBundle, PhysicalRecoveryReport), RuntimeRecoveryError> {
    recover_runtime_bundle_with_policy_and_cores(
        base_revision,
        scan,
        materialization_specs,
        physical_artifact_specs,
        &[],
        physical_recovery_policy,
        registry,
    )
}

pub(super) fn recover_runtime_bundle_with_policy_and_cores(
    base_revision: &kernel_revision::Revision,
    scan: &RecoveryScan,
    materialization_specs: &[RuntimeMaterializationSpec],
    physical_artifact_specs: &[DurablePhysicalArtifactSpec],
    artifact_cores: &[DurableArtifactCore],
    physical_recovery_policy: PhysicalRecoveryPolicy,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<(RuntimeRevisionBundle, PhysicalRecoveryReport), RuntimeRecoveryError> {
    recover_runtime_bundle_with_policy_cores_and_gamma_compiler(
        base_revision,
        scan,
        materialization_specs,
        physical_artifact_specs,
        artifact_cores,
        physical_recovery_policy,
        RecoveryGammaCompiler::Legacy,
        registry,
    )
}

pub(super) fn recover_runtime_bundle_with_policy_cores_and_gamma_compiler(
    base_revision: &kernel_revision::Revision,
    scan: &RecoveryScan,
    materialization_specs: &[RuntimeMaterializationSpec],
    physical_artifact_specs: &[DurablePhysicalArtifactSpec],
    artifact_cores: &[DurableArtifactCore],
    physical_recovery_policy: PhysicalRecoveryPolicy,
    gamma_compiler: RecoveryGammaCompiler,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<(RuntimeRevisionBundle, PhysicalRecoveryReport), RuntimeRecoveryError> {
    let revision = replay_durable_revisions(base_revision, scan, registry)?;
    let mut effective_materializations = materialization_specs.to_vec();
    for committed in scan.committed() {
        if let DurableRevisionChange::FullRevisionAndMaterializations = &committed.descriptor.change
        {
            let kernel_durability::DurableTransactionIntent::FullRevision {
                materializations: Some(materializations),
                ..
            } = &committed.descriptor.intent
            else {
                return Err(RuntimeRecoveryError::BaseRevisionMismatch);
            };
            effective_materializations = materializations
                .iter()
                .map(|spec| RuntimeMaterializationSpec {
                    id: spec.id,
                    query: spec.query.clone(),
                })
                .collect();
        }
    }
    // Generic recovery has no mandatory physical baseline in its API.
    // A committed direct image is authoritative whenever the WAL carries one.
    // Legacy logical-only streams instead receive a fresh direct root; unlike
    // the public durable reopen contract, such streams cannot retain recycled
    // physical generations across cold recovery.
    let physical = if let Some((descriptor, image)) = scan.committed().last().and_then(|last| {
        last.descriptor
            .physical_transition
            .as_ref()
            .filter(|image| !image.incremental)
            .map(|image| (&last.descriptor, image))
    }) {
        if image.source_revision != descriptor.source_revision
            || image.target_revision != revision.id()
            || image.target_schema_revision != revision.semantic_context().schema.revision
        {
            return Err(RuntimeRecoveryError::BaseRevisionMismatch);
        }
        crate::DirectRelationSetRoot::recover_durable_images190(
            &revision,
            physical_artifact_specs,
            &image.relations,
            registry,
        )?
    } else {
        let seed = crate::DirectRelationSetRoot::install_from_revision(&revision, registry)?;
        let mut relations = Vec::new();
        for definition in revision.semantic_context().schema.relations() {
            let relation = definition.id;
            let source = seed.relation(relation).ok_or(
                PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
            )?;
            // Logical-only legacy recovery may discard an incompatible optional
            // layout recipe. The public exact-image route never uses this
            // fallback and remains strictly bound to its durable physical image.
            let recipe = recovered_relation_layout_recipe(relation, physical_artifact_specs)
                .unwrap_or((
                    LayoutBinding::RECOVERY_ROW_STORE,
                    DurableRelationLayoutKind::RowStore,
                ));
            let recovered = source
                .with_fresh_layout191(recipe.0, recipe.1)
                .or_else(|_| {
                    source.with_fresh_layout191(
                        LayoutBinding::RECOVERY_ROW_STORE,
                        DurableRelationLayoutKind::RowStore,
                    )
                })?;
            relations.push(recovered);
        }
        let physical = if relations.is_empty() {
            crate::DirectRelationSetRoot::empty_runtime_catalog182(
                revision.id(),
                revision.semantic_context(),
            )
        } else {
            crate::DirectRelationSetRoot::assemble(relations)?
        };
        physical.certify_revision(&revision, registry)?;
        physical
    };
    let effective_cores =
        replay_durable_artifact_cores(base_revision, scan, &revision, artifact_cores, registry);
    let (physical, recovery_report) = recover_direct_artifacts190(
        physical,
        physical_artifact_specs,
        &effective_cores,
        physical_recovery_policy,
        registry,
    )?;
    let bundle = RuntimeRevisionBundle::build_from_direct_recovery190(
        revision,
        physical,
        &effective_materializations,
        registry,
        // The previous generic builder admitted exact I64 pairs for all
        // compiler selections; preserve that production policy here.
        true,
    )?;
    Ok((bundle, recovery_report))
}

/// Public cold recovery consumes the committed direct image as the physical
/// authority. The logical WAL supplies independently certified B1 witnesses;
/// no native allocator may participate in this route.
/// A carrier-framed commit may intentionally omit redundant relation mutations.
/// Its source-bound occurrence handles are the authoritative sparse WAL effect.
/// Verify those handles against the one direct B1 root before physical replay.
fn recover_direct_carrier_transition195(
    source: &Arc<crate::DirectRelationSetRoot>,
    effect: &kernel_semantics::CarrierCommitEffect,
    target: RevisionId,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<Arc<crate::DirectRelationSetRoot>, RuntimeRecoveryError> {
    if effect.source_revision() != source.revision() || effect.target_revision() != target {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    type Patch = (
        Vec<(kernel_types::StableRowHandle, kernel_query::Row)>,
        Vec<(
            kernel_types::StableRowHandle,
            kernel_query::Row,
            kernel_query::Row,
        )>,
        Vec<(kernel_types::StableRowHandle, kernel_query::Row)>,
    );
    let mut patches = BTreeMap::<SemanticId, Patch>::new();
    for mutation in effect.mutations() {
        match mutation {
            kernel_semantics::CarrierMutation::Create { new } => {
                if let kernel_model::CarrierOwner::Relation(relation) = new.owner() {
                    if new.source_revision() != target {
                        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
                    }
                    patches.entry(relation).or_default().2.push((
                        new.occurrence(),
                        new.relation_row()
                            .cloned()
                            .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?,
                    ));
                }
            }
            kernel_semantics::CarrierMutation::Delete {
                source: handle,
                old,
            } => {
                if let kernel_model::CarrierOwner::Relation(relation) = handle.owner {
                    if handle.revision != source.revision()
                        || old.owner() != handle.owner
                        || old.occurrence() != handle.occurrence
                    {
                        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
                    }
                    patches.entry(relation).or_default().0.push((
                        handle.occurrence,
                        old.relation_row()
                            .cloned()
                            .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?,
                    ));
                }
            }
            kernel_semantics::CarrierMutation::Update {
                source: handle,
                old,
                new,
            } => {
                if let kernel_model::CarrierOwner::Relation(relation) = handle.owner {
                    if handle.revision != source.revision()
                        || old.owner() != handle.owner
                        || new.owner() != handle.owner
                        || old.occurrence() != handle.occurrence
                        || new.source_revision() != target
                        || new.occurrence() != handle.occurrence
                    {
                        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
                    }
                    patches.entry(relation).or_default().1.push((
                        handle.occurrence,
                        old.relation_row()
                            .cloned()
                            .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?,
                        new.relation_row()
                            .cloned()
                            .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?,
                    ));
                }
            }
        }
    }
    let mut prepared = Vec::with_capacity(patches.len());
    for (relation, (mut removed, mut updated, created)) in patches {
        removed.sort_unstable_by_key(|(handle, _)| *handle);
        updated.sort_unstable_by_key(|(handle, _, _)| *handle);
        let created_rows = created
            .iter()
            .map(|(_, row)| row.clone())
            .collect::<Vec<_>>();
        let pinned = source.pin_relation_epoch307(relation)?;
        let b1 = pinned.admitted_b1_source330()?;
        let issued = b1
            .advance_exact_source_mixed652(target, &removed, &updated, &created_rows, registry)
            .map_err(PhysicalExecutionError::from)?;
        if issued.created_handles()
            != created
                .iter()
                .map(|(handle, _)| *handle)
                .collect::<Vec<_>>()
        {
            return Err(RuntimeRecoveryError::BaseRevisionMismatch);
        }
        for (handle, row) in &removed {
            if pinned.source().row(*handle).as_ref() != Some(row) {
                return Err(RuntimeRecoveryError::BaseRevisionMismatch);
            }
        }
        for (handle, old, _) in &updated {
            if pinned.source().row(*handle).as_ref() != Some(old) {
                return Err(RuntimeRecoveryError::BaseRevisionMismatch);
            }
        }
        prepared.push((relation, removed, updated, created_rows));
    }
    let borrowed = prepared
        .iter()
        .map(|(relation, removed, updated, created)| {
            (
                *relation,
                crate::direct_relation_root::SourceIssuedRelationEdits647::MixedExact {
                    removed,
                    updated,
                    created,
                },
            )
        })
        .collect::<Vec<_>>();
    Ok(Arc::clone(
        source
            .prepare_source_issued_edits647(target, &borrowed, registry)?
            .successor(),
    ))
}

/// Reconstruct the *physical* mixed effect, not its potentially wider model
/// CarrierCommitEffect. The receipt was emitted by the active direct producer;
/// compare its exact source and target occurrence/slot generations before use.
fn recover_direct_mixed_transition196(
    source: &Arc<crate::DirectRelationSetRoot>,
    mutations: &[DurableRelationMutation],
    images: &[kernel_durability::DurablePhysicalRelationImage],
    target: RevisionId,
    registry: &kernel_semantics::SemanticRegistry,
    source_bound: Option<&[(SemanticId, kernel_query::RelationBaseDeltaAdvance)]>,
) -> Result<Arc<crate::DirectRelationSetRoot>, RuntimeRecoveryError> {
    if images.len() < mutations.len() {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    let mut deltas = Vec::with_capacity(images.len());
    let mut receipts = Vec::with_capacity(images.len());
    let mut advances = Vec::with_capacity(images.len());
    let mut mutation_index = 0;
    for image in images {
        let receipt = crate::runtime_impl::PhysicalTransitionReceipt196::decode(
            image.relation,
            &image
                .bytes
                .contiguous()
                .map_err(|_| RuntimeRecoveryError::BaseRevisionMismatch)?,
        )
        .map_err(|_| RuntimeRecoveryError::BaseRevisionMismatch)?;
        let pinned = source.pin_relation_epoch307(image.relation)?;
        let root = pinned.source();
        let delta = RelationDelta {
            removed: receipt.removed_rows.clone(),
            inserted: receipt.inserted_rows.clone(),
            result_type: root.occurrence().result_type().clone(),
        };
        if let Some(mutation) = mutations.get(mutation_index) {
            if mutation.relation < image.relation {
                return Err(RuntimeRecoveryError::BaseRevisionMismatch);
            }
            if mutation.relation == image.relation {
                if mutation.removed != delta.removed || mutation.inserted != delta.inserted {
                    return Err(RuntimeRecoveryError::BaseRevisionMismatch);
                }
                mutation_index += 1;
            }
        }
        if receipt
            .removed
            .iter()
            .zip(&receipt.removed_rows)
            .any(|((handle, id), row)| {
                root.physical_id(*handle) != Some(*id) || root.row(*handle).as_ref() != Some(row)
            })
        {
            return Err(RuntimeRecoveryError::BaseRevisionMismatch);
        }
        let advance = if let Some(bound) = source_bound {
            let index = bound
                .binary_search_by_key(&image.relation, |(relation, _)| *relation)
                .map_err(|_| RuntimeRecoveryError::BaseRevisionMismatch)?;
            let (_, certified) = &bound[index];
            pinned.certify_receipt(target, &delta, certified)?;
            std::borrow::Cow::Borrowed(certified)
        } else {
            std::borrow::Cow::Owned(pinned.derive_receipt320(target, &delta, registry)?)
        };
        if u64::try_from(advance.successor().next_occurrence_slot()).ok()
            != Some(image.next_occurrence_slot)
            || advance
                .removed_handles()
                .iter()
                .copied()
                .ne(receipt.removed.iter().map(|(handle, _)| *handle))
            || advance
                .inserted_handles()
                .iter()
                .copied()
                .ne(receipt.inserted.iter().map(|(handle, _)| *handle))
        {
            return Err(RuntimeRecoveryError::BaseRevisionMismatch);
        }
        deltas.push((image.relation, delta));
        advances.push(advance);
        receipts.push(receipt);
    }
    if mutation_index != mutations.len() {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    // The exact source-bound B1 advance has already certified the on-disk
    // occurrence identities. Reuse it for physical preparation rather than
    // recomputing the same occurrence transition for every mixed WAL record.
    let borrowed = if let Some(bound) = source_bound {
        let present = images
            .iter()
            .map(|image| image.relation)
            .collect::<std::collections::BTreeSet<_>>();
        if bound.iter().any(|(relation, receipt)| {
            !receipt.exact_delta().is_empty() && !present.contains(relation)
        }) {
            return Err(RuntimeRecoveryError::BaseRevisionMismatch);
        }
        bound
            .iter()
            .map(|(relation, advance)| (*relation, advance.exact_delta(), advance))
            .collect::<Vec<_>>()
    } else {
        deltas
            .iter()
            .zip(&advances)
            .map(|((relation, delta), advance)| (*relation, delta, advance.as_ref()))
            .collect::<Vec<_>>()
    };
    let candidate = source.prepare_from_receipts(target, &borrowed, registry)?;
    for receipt in &receipts {
        let successor = candidate.successor().relation(receipt.relation).ok_or(
            PhysicalExecutionError::MissingRuntimeRelationBinding(receipt.relation),
        )?;
        if receipt
            .inserted
            .iter()
            .any(|(handle, id)| successor.physical_id(*handle) != Some(*id))
            || receipt
                .removed
                .iter()
                .any(|(handle, _)| successor.physical_id(*handle).is_some())
        {
            return Err(RuntimeRecoveryError::BaseRevisionMismatch);
        }
    }
    Ok(Arc::clone(candidate.successor()))
}

/// Reconstruct exact physical slots by advancing one source-bound direct root
/// over committed logical mutations. A full image is only an anchor for schema
/// replacement; normal data/mixed PREPARE records contain no O(N) physical image.
pub(super) fn recover_committed_physical195(
    base_revision: &kernel_revision::Revision,
    scan: &RecoveryScan,
    physical_artifact_specs: &[DurablePhysicalArtifactSpec],
    baseline: &kernel_durability::DurablePhysicalCheckpointImage,
    registry: &kernel_semantics::SemanticRegistry,
    checkpoint_anchor: Option<&crate::direct_relation_root::VerifiedRecoveryRoot327>,
) -> Result<Arc<crate::DirectRelationSetRoot>, RuntimeRecoveryError> {
    let committed = scan.committed();
    let last_image = committed.iter().rposition(|entry| {
        entry
            .descriptor
            .physical_transition
            .as_ref()
            .is_some_and(|image| !image.incremental)
    });
    let (anchor_revision, anchor_images, start) = if let Some(index) = last_image {
        let descriptor = &committed[index].descriptor;
        let image = descriptor
            .physical_transition
            .as_ref()
            .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
        if image.target_revision != descriptor.target_revision {
            return Err(RuntimeRecoveryError::BaseRevisionMismatch);
        }
        (
            replay_durable_revisions_to(
                base_revision,
                scan,
                registry,
                Some(image.target_revision),
                Some(&baseline.relations),
                &mut |_| Ok(()),
            )?,
            image.relations.as_slice(),
            index + 1,
        )
    } else {
        (base_revision.clone(), baseline.relations.as_slice(), 0)
    };
    let expected_schema = if let Some(index) = last_image {
        committed[index]
            .descriptor
            .physical_transition
            .as_ref()
            .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?
            .target_schema_revision
    } else {
        baseline.schema_revision
    };
    if anchor_revision.semantic_context().schema.revision != expected_schema {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    let mut physical = if last_image.is_none() {
        if let Some(verified) = checkpoint_anchor {
            if verified.root().revision() != anchor_revision.id()
                || verified.root().semantic_context() != anchor_revision.semantic_context()
            {
                return Err(RuntimeRecoveryError::BaseRevisionMismatch);
            }
            Arc::clone(verified.root())
        } else {
            crate::DirectRelationSetRoot::recover_durable_images190(
                &anchor_revision,
                physical_artifact_specs,
                anchor_images,
                registry,
            )?
        }
    } else {
        crate::DirectRelationSetRoot::recover_durable_images190(
            &anchor_revision,
            physical_artifact_specs,
            anchor_images,
            registry,
        )?
    };
    for entry in &committed[start..] {
        physical = advance_committed_physical727(&physical, &entry.descriptor, registry)?;
    }
    Ok(physical)
}

/// One shared physical WAL transition interpreter for normal cold recovery
/// and historical source-support reconstruction. Full images are distinct
/// schema boundaries and must be issued against the replayed target revision.
fn advance_committed_physical727(
    physical: &Arc<crate::DirectRelationSetRoot>,
    descriptor: &kernel_durability::DurableRevisionDescriptor,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<Arc<crate::DirectRelationSetRoot>, RuntimeRecoveryError> {
    let image = descriptor
        .physical_transition
        .as_ref()
        .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
    if !image.incremental
        || image.source_revision != physical.revision()
        || image.target_revision != descriptor.target_revision
        || image.source_revision != descriptor.source_revision
        || image.target_schema_revision != physical.semantic_context().schema.revision
    {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    if let DurableRevisionChange::RelationData {
        carrier_effect: Some(effect),
        ..
    }
    | DurableRevisionChange::MixedRevision {
        carrier_effect: Some(effect),
        ..
    } = &descriptor.change
    {
        crate::runtime_impl::certify_delete_order1110(physical, effect)?;
    }
    let mutations = match &descriptor.change {
        DurableRevisionChange::RelationData {
            relation_mutations, ..
        }
        | DurableRevisionChange::MixedRevision {
            relation_mutations, ..
        } => relation_mutations,
        _ => return Err(RuntimeRecoveryError::BaseRevisionMismatch),
    };
    if let DurableRevisionChange::MixedRevision {
        carrier_effect: Some(effect),
        ..
    } = &descriptor.change
    {
        if image.relations.is_empty() && mutations.is_empty() {
            // The source-issued Carrier effect is the physical occurrence
            // mutation when a mixed model+relation commit has no standalone
            // relation receipt. Replaying an empty receipt would silently
            // preserve the old B1 root while the logical revision advances.
            return recover_direct_carrier_transition195(
                physical,
                effect,
                descriptor.target_revision,
                registry,
            );
        }
    }
    if matches!(
        &descriptor.change,
        DurableRevisionChange::MixedRevision { .. }
    ) {
        return recover_direct_mixed_transition196(
            physical,
            mutations,
            &image.relations,
            descriptor.target_revision,
            registry,
            None,
        );
    }
    if !image.relations.is_empty() {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    if let Some(carrier) = match &descriptor.change {
        DurableRevisionChange::RelationData { carrier_effect, .. }
        | DurableRevisionChange::MixedRevision { carrier_effect, .. } => carrier_effect.as_ref(),
        _ => None,
    } {
        return recover_direct_carrier_transition195(
            physical,
            carrier,
            descriptor.target_revision,
            registry,
        );
    }
    let mut deltas = Vec::with_capacity(mutations.len());
    for mutation in mutations {
        let result_type = RelExpr::Scan(mutation.relation)
            .typecheck(physical.semantic_context(), registry)
            .map_err(PhysicalExecutionError::from)?;
        deltas.push((
            mutation.relation,
            RelationDelta {
                inserted: mutation.inserted.clone(),
                removed: mutation.removed.clone(),
                result_type,
            },
        ));
    }
    Ok(Arc::clone(
        physical
            .prepare(descriptor.target_revision, &deltas, registry)?
            .successor(),
    ))
}

/// Replays one archived physical stream from its exact CPH1 baseline, emitting
/// every committed B1 state once. In particular, deleted maximal handles do
/// not cause allocator frontiers to be synthesized from semantic rows.
/// The caller supplies only the authenticated logical revisions needed for
/// full-image anchor checks; it cannot inject physical authority.
pub(crate) fn recover_historical_physical_observed727(
    material: &kernel_durability::HistoricalEpochMaterial,
    terminal: RevisionId,
    logical_anchors: &BTreeMap<RevisionId, kernel_revision::Revision>,
    mut observe: impl FnMut(&Arc<crate::DirectRelationSetRoot>) -> Result<(), RuntimeRecoveryError>,
) -> Result<(), RuntimeRecoveryError> {
    let base = material.checkpoint();
    let scan = material.recovery_scan();
    let registry = material.semantic_registry();
    let image = material
        .exact_physical_checkpoint721()
        .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
    if scan.base_revision() != base.id()
        || image.revision != base.id()
        || image.schema_revision != base.semantic_context().schema.revision
        || terminal < base.id()
    {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    let mut physical = crate::DirectRelationSetRoot::recover_durable_images190(
        base,
        material.physical_artifact_specs721(),
        &image.relations,
        registry,
    )?;
    physical.certify_revision(base, registry)?;
    observe(&physical)?;
    if terminal == base.id() {
        return Ok(());
    }
    for committed in scan.committed() {
        let descriptor = &committed.descriptor;
        if descriptor.source_revision != physical.revision()
            || descriptor.target_revision > terminal
        {
            return Err(RuntimeRecoveryError::BaseRevisionMismatch);
        }
        let transition = descriptor
            .physical_transition
            .as_ref()
            .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
        physical = if transition.incremental {
            advance_committed_physical727(&physical, descriptor, registry)?
        } else {
            if transition.source_revision != physical.revision()
                || transition.target_revision != descriptor.target_revision
            {
                return Err(RuntimeRecoveryError::BaseRevisionMismatch);
            }
            let target = logical_anchors
                .get(&descriptor.target_revision)
                .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
            if target.id() != descriptor.target_revision
                || target.semantic_context().schema.revision != transition.target_schema_revision
            {
                return Err(RuntimeRecoveryError::BaseRevisionMismatch);
            }
            crate::DirectRelationSetRoot::recover_durable_images190(
                target,
                material.physical_artifact_specs721(),
                &transition.relations,
                registry,
            )?
        };
        if let Some(target) = logical_anchors.get(&physical.revision()) {
            physical.certify_revision(target, registry)?;
        }
        observe(&physical)?;
        if physical.revision() == terminal {
            return Ok(());
        }
    }
    Err(RuntimeRecoveryError::DurableHeadMismatch)
}

/// A transient lineage capability derived from the already-certified physical
/// checkpoint. It carries only the pinned root Arc, never a second row world.
/// Rebinding happens after an exact source-relative transition has succeeded;
/// an unrelated catalog with the same epoch/context is not an admissible source.
pub(crate) struct RecoveryRootLineage326 {
    source: Arc<crate::DirectRelationSetRoot>,
}

impl RecoveryRootLineage326 {
    pub(crate) fn from_certified_anchor(
        logical: &kernel_revision::Revision,
        verified: crate::direct_relation_root::VerifiedRecoveryRoot327,
    ) -> Result<Self, RuntimeRecoveryError> {
        let physical = verified.into_root();
        if physical.revision() != logical.id()
            || physical.semantic_context() != logical.semantic_context()
            || physical.relation_count() != logical.semantic_context().schema.relations().count()
        {
            return Err(RuntimeRecoveryError::BaseRevisionMismatch);
        }
        Ok(Self { source: physical })
    }

    fn admit_source(&self, physical: &crate::DirectRelationSetRoot) -> bool {
        std::ptr::eq(self.source.as_ref(), physical)
    }

    fn advance_after_verified_transition(
        &mut self,
        old: &Arc<crate::DirectRelationSetRoot>,
        next: &kernel_revision::Revision,
        successor: &Arc<crate::DirectRelationSetRoot>,
    ) -> Result<(), RuntimeRecoveryError> {
        if !Arc::ptr_eq(&self.source, old)
            || successor.revision() <= self.source.revision()
            || successor.revision() != next.id()
            || successor.semantic_context() != next.semantic_context()
            || successor.relation_count() != next.semantic_context().schema.relations().count()
        {
            return Err(RuntimeRecoveryError::BaseRevisionMismatch);
        }
        self.source = Arc::clone(successor);
        Ok(())
    }
}

/// One ephemeral source-issued admission for an already verified durable
/// transition. It is reconstructed from the WAL descriptor at OPEN and does
/// not persist a second receipt, root, or physical row payload.
///
/// The exact source revision and semantic context are checked before either
/// logical Carrier replay or physical P09 apply. The latter consumes the B1
/// advances produced by the former, not an independently derived transition.
pub(crate) struct SourceSealedReplayEpoch325<'a> {
    source: &'a crate::DirectRelationSetRoot,
    effect: &'a kernel_semantics::CarrierCommitEffect,
    target: RevisionId,
}

impl<'a> SourceSealedReplayEpoch325<'a> {
    pub(crate) fn admit(
        lineage: &RecoveryRootLineage326,
        logical: &kernel_revision::Revision,
        physical: &'a crate::DirectRelationSetRoot,
        descriptor_source: RevisionId,
        descriptor_target: RevisionId,
        image: &kernel_durability::DurablePhysicalTransitionImage,
        effect: &'a kernel_semantics::CarrierCommitEffect,
    ) -> Result<Self, RuntimeRecoveryError> {
        if !lineage.admit_source(physical)
            || logical.id() != descriptor_source
            || physical.revision() != descriptor_source
            || physical.semantic_context() != logical.semantic_context()
            || physical.relation_count() != logical.semantic_context().schema.relations().count()
            || descriptor_target <= descriptor_source
            || image.source_revision != descriptor_source
            || image.target_revision != descriptor_target
            || image.target_schema_revision != logical.semantic_context().schema.revision
            || !image.incremental
            || image.validate().is_err()
            || effect.source_revision() != descriptor_source
            || effect.target_revision() != descriptor_target
        {
            return Err(RuntimeRecoveryError::BaseRevisionMismatch);
        }
        Ok(Self {
            source: physical,
            effect,
            target: descriptor_target,
        })
    }

    fn replay(
        &self,
        logical: &kernel_revision::Revision,
        model_delta: Option<&kernel_durability::DurableModelDelta>,
        registry: &kernel_semantics::SemanticRegistry,
        projected: &mut Vec<(SemanticId, kernel_query::RelationBaseDeltaAdvance)>,
    ) -> Option<kernel_revision::Revision> {
        replay_carrier_delta_incremental(
            logical,
            self.target,
            self.effect,
            model_delta,
            registry,
            CarrierReplaySource::Direct(self.source),
            Some(projected),
        )
    }

    fn certify_exact_old_physical_rows(&self) -> Result<(), RuntimeRecoveryError> {
        for mutation in self.effect.mutations() {
            let (handle, old) = match mutation {
                kernel_semantics::CarrierMutation::Delete { source, old }
                | kernel_semantics::CarrierMutation::Update { source, old, .. } => (source, old),
                kernel_semantics::CarrierMutation::Create { .. } => continue,
            };
            if let kernel_model::CarrierOwner::Relation(relation) = handle.owner {
                let source = self.source.pin_relation_epoch307(relation)?;
                if source.source().row(handle.occurrence).as_ref() != old.relation_row() {
                    return Err(RuntimeRecoveryError::BaseRevisionMismatch);
                }
            }
        }
        Ok(())
    }
}

/// A single immutable B1 source and one carrier-derived receipt per WAL transition.
/// Logical revision and direct physical projection consume the same source identity.
/// Unsupported record kinds retain the independently validating recovery route.
pub(super) fn recover_source_bound_projections(
    base_revision: &kernel_revision::Revision,
    scan: &RecoveryScan,
    recipes: &[DurablePhysicalArtifactSpec],
    baseline: &kernel_durability::DurablePhysicalCheckpointImage,
    registry: &kernel_semantics::SemanticRegistry,
    checkpoint_anchor: Option<&crate::direct_relation_root::VerifiedRecoveryRoot327>,
) -> Result<
    Option<(kernel_revision::Revision, Arc<crate::DirectRelationSetRoot>)>,
    RuntimeRecoveryError,
> {
    if scan.base_revision() != base_revision.id() {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    let committed = scan.committed();
    let last_image = committed.iter().rposition(|entry| {
        entry
            .descriptor
            .physical_transition
            .as_ref()
            .is_some_and(|image| !image.incremental)
    });
    let (anchor, images, start) = if let Some(index) = last_image {
        let descriptor = &committed[index].descriptor;
        let image = descriptor
            .physical_transition
            .as_ref()
            .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
        if image.target_revision != descriptor.target_revision {
            return Err(RuntimeRecoveryError::BaseRevisionMismatch);
        }
        (
            replay_durable_revisions_to(
                base_revision,
                scan,
                registry,
                Some(image.target_revision),
                Some(&baseline.relations),
                &mut |_| Ok(()),
            )?,
            image.relations.as_slice(),
            index + 1,
        )
    } else {
        (base_revision.clone(), baseline.relations.as_slice(), 0)
    };
    // Do not allocate a second physical root just to discover an unsupported tail.
    for entry in &committed[start..] {
        let descriptor = &entry.descriptor;
        let supported = match &descriptor.change {
            DurableRevisionChange::RelationData {
                carrier_effect: Some(effect),
                ..
            }
            | DurableRevisionChange::MixedRevision {
                carrier_effect: Some(effect),
                ..
            } => effect.mutations().iter().any(|mutation| match mutation {
                kernel_semantics::CarrierMutation::Create { new } => {
                    matches!(new.owner(), kernel_model::CarrierOwner::Relation(_))
                }
                kernel_semantics::CarrierMutation::Delete { source, .. }
                | kernel_semantics::CarrierMutation::Update { source, .. } => {
                    matches!(source.owner, kernel_model::CarrierOwner::Relation(_))
                }
            }),
            _ => false,
        };
        if !supported {
            return Ok(None);
        }
    }
    let rnd100_start = std::time::Instant::now();
    let verified_anchor = if last_image.is_none() {
        if let Some(verified) = checkpoint_anchor {
            if verified.root().revision() != anchor.id()
                || verified.root().semantic_context() != anchor.semantic_context()
            {
                return Err(RuntimeRecoveryError::BaseRevisionMismatch);
            }
            verified.clone()
        } else {
            crate::DirectRelationSetRoot::recover_verified_anchor327(
                &anchor, recipes, images, registry,
            )?
        }
    } else {
        crate::DirectRelationSetRoot::recover_verified_anchor327(
            &anchor, recipes, images, registry,
        )?
    };
    let mut physical = Arc::clone(verified_anchor.root());
    if std::env::var_os("CFMD_RND100_STAGE").is_some() {
        eprintln!(
            "RND100|physical_anchor_ms={:.3}",
            rnd100_start.elapsed().as_secs_f64() * 1000.0
        );
    }
    let rnd100_after_anchor = std::time::Instant::now();
    for definition in anchor.semantic_context().schema.relations() {
        let relation = definition.id;
        let pinned = physical.pin_relation_epoch307(relation)?;
        if physical.revision() != anchor.id()
            || pinned.occurrence().semantic_context() != anchor.semantic_context()
        {
            return Err(RuntimeRecoveryError::BaseRevisionMismatch);
        }
    }
    // No second retained Γ witness catalog: each fold borrows from the
    // authoritative physical source and advances it in the same iteration.
    let mut logical = anchor;
    // The anchor has already passed recover_durable_images190, which checks
    // the checkpoint against the independent logical Revision. Pin that exact
    // physical root for the entire replay chain rather than trusting epochs.
    let mut lineage = RecoveryRootLineage326::from_certified_anchor(&logical, verified_anchor)?;
    let mut rnd100_carrier_ns = 0_u128;
    let mut rnd100_physical_ns = 0_u128;
    for entry in &committed[start..] {
        let descriptor = &entry.descriptor;
        if descriptor.source_revision != logical.id() || physical.revision() != logical.id() {
            return Err(RuntimeRecoveryError::BaseRevisionMismatch);
        }
        let image = descriptor
            .physical_transition
            .as_ref()
            .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
        if !image.incremental {
            return Err(RuntimeRecoveryError::BaseRevisionMismatch);
        }
        let (effect, model_delta) = match &descriptor.change {
            DurableRevisionChange::RelationData {
                semantic_revision,
                carrier_effect: Some(effect),
                ..
            } => {
                if *semantic_revision != logical.semantic_revision() {
                    return Err(RuntimeRecoveryError::SemanticRevisionMismatch);
                }
                (effect, None)
            }
            DurableRevisionChange::MixedRevision {
                semantic_revision,
                carrier_effect: Some(effect),
                model_delta,
                ..
            } => {
                if *semantic_revision != logical.semantic_revision() {
                    return Err(RuntimeRecoveryError::SemanticRevisionMismatch);
                }
                (effect, Some(model_delta))
            }
            _ => return Ok(None),
        };
        let sealed = SourceSealedReplayEpoch325::admit(
            &lineage,
            &logical,
            physical.as_ref(),
            descriptor.source_revision,
            descriptor.target_revision,
            image,
            effect,
        )?;
        let mut projected = Vec::new();
        let rnd100_carrier = std::time::Instant::now();
        let Some(next) = sealed.replay(&logical, model_delta, registry, &mut projected) else {
            return Ok(None);
        };
        rnd100_carrier_ns += rnd100_carrier.elapsed().as_nanos();
        let rnd100_physical = std::time::Instant::now();
        let prior_physical = Arc::clone(&physical);
        if let DurableRevisionChange::MixedRevision {
            relation_mutations, ..
        } = &descriptor.change
        {
            physical = recover_direct_mixed_transition196(
                &physical,
                relation_mutations,
                &image.relations,
                descriptor.target_revision,
                registry,
                Some(&projected),
            )?;
        } else {
            if !image.relations.is_empty() {
                return Err(RuntimeRecoveryError::BaseRevisionMismatch);
            }
            sealed.certify_exact_old_physical_rows()?;
            let borrowed = projected
                .iter()
                .map(|(id, receipt)| (*id, receipt.exact_delta(), receipt))
                .collect::<Vec<_>>();
            physical = Arc::clone(
                physical
                    .prepare_from_receipts(descriptor.target_revision, &borrowed, registry)?
                    .successor(),
            );
        }
        lineage.advance_after_verified_transition(&prior_physical, &next, &physical)?;
        rnd100_physical_ns += rnd100_physical.elapsed().as_nanos();
        logical = next;
    }
    if std::env::var_os("CFMD_RND100_STAGE").is_some() {
        eprintln!(
            "RND100|source_carrier_ms={:.3}|source_physical_ms={:.3}|commits={}",
            rnd100_carrier_ns as f64 / 1e6,
            rnd100_physical_ns as f64 / 1e6,
            committed.len() - start
        );
    }
    if logical.id()
        != scan
            .committed()
            .last()
            .map_or(base_revision.id(), |entry| entry.descriptor.target_revision)
        || logical.id() != physical.revision()
    {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    if std::env::var_os("CFMD_RND100_STAGE").is_some() {
        eprintln!(
            "RND100|source_bound_replay_ms={:.3}",
            rnd100_after_anchor.elapsed().as_secs_f64() * 1000.0
        );
    }
    // The recovered revision and its physical root are an uncommitted pair here.
    // This function has exactly one consumer: recover_opened_durability, which
    // passes the pair into build_from_direct_recovery190. The latter certifies
    // the final physical root before publishing any RuntimeRevisionBundle.
    // Performing the same O(N) global certification here would certify an
    // intermediate root and then repeat it at the publication boundary.
    Ok(Some((logical, physical)))
}

pub(super) fn recover_runtime_bundle_direct190(
    base_revision: &kernel_revision::Revision,
    scan: &RecoveryScan,
    materialization_specs: &[RuntimeMaterializationSpec],
    physical_artifact_specs: &[DurablePhysicalArtifactSpec],
    physical: Arc<crate::DirectRelationSetRoot>,
    replayed_revision: Option<kernel_revision::Revision>,
    physical_recovery_policy: PhysicalRecoveryPolicy,
    artifact_cores: &[DurableArtifactCore],
    _gamma_compiler: RecoveryGammaCompiler,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<(RuntimeRevisionBundle, PhysicalRecoveryReport), RuntimeRecoveryError> {
    let revision = match replayed_revision {
        Some(revision) => revision,
        None => replay_durable_revisions(base_revision, scan, registry)?,
    };
    let mut effective_materializations = materialization_specs.to_vec();
    for committed in scan.committed() {
        if let DurableRevisionChange::FullRevisionAndMaterializations = &committed.descriptor.change
        {
            let kernel_durability::DurableTransactionIntent::FullRevision {
                materializations: Some(materializations),
                ..
            } = &committed.descriptor.intent
            else {
                return Err(RuntimeRecoveryError::BaseRevisionMismatch);
            };
            effective_materializations = materializations
                .iter()
                .map(|spec| RuntimeMaterializationSpec {
                    id: spec.id,
                    query: spec.query.clone(),
                })
                .collect();
        }
    }
    let effective_cores =
        replay_durable_artifact_cores(base_revision, scan, &revision, artifact_cores, registry);
    let (physical, report) = recover_direct_artifacts190(
        physical,
        physical_artifact_specs,
        &effective_cores,
        physical_recovery_policy,
        registry,
    )?;
    // P17's last fallible boundary: the expected layout comes from the
    // durability artifact manifest, not from the physical root itself.
    // Root-relative Γ/content certification remains in the bundle constructor.
    physical
        .certify_durable_layout_recipes344(revision.semantic_context(), physical_artifact_specs)?;
    let bundle = RuntimeRevisionBundle::build_from_direct_recovery190(
        revision,
        physical,
        &effective_materializations,
        registry,
        true,
    )?;
    Ok((bundle, report))
}

fn recover_direct_artifacts190(
    mut physical: Arc<crate::DirectRelationSetRoot>,
    specs: &[DurablePhysicalArtifactSpec],
    cores: &[DurableArtifactCore],
    policy: PhysicalRecoveryPolicy,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<(Arc<crate::DirectRelationSetRoot>, PhysicalRecoveryReport), PhysicalExecutionError> {
    let mut report = PhysicalRecoveryReport::default();
    let mut unique = specs
        .iter()
        .filter(|spec| !matches!(spec, DurablePhysicalArtifactSpec::RelationLayout { .. }))
        .cloned()
        .collect::<Vec<_>>();
    unique.sort();
    unique.dedup();
    for spec in unique {
        let advisor = durable_physical_artifact_is_advisor_managed(&spec);
        let (relation, parts) = match &spec {
            DurablePhysicalArtifactSpec::RelationLayout { .. } => continue,
            DurablePhysicalArtifactSpec::I64Index {
                relation,
                key_column,
                equivalence,
                ..
            } => (
                *relation,
                vec![DurableSemanticKeyPart {
                    column: *key_column,
                    equivalence: *equivalence,
                }],
            ),
            DurablePhysicalArtifactSpec::SemanticQuotientFactor {
                relation,
                key_parts,
                ..
            }
            | DurablePhysicalArtifactSpec::SemanticStatistics {
                relation,
                key_parts,
                ..
            }
            | DurablePhysicalArtifactSpec::ObservableAtom {
                relation,
                key_parts,
                ..
            } => (*relation, key_parts.clone()),
        };
        let Some(root) = physical.relation(relation) else {
            report.dropped_incompatible.push(spec);
            continue;
        };
        let Ok(binding) = recovered_semantic_index_binding(relation, root.layout(), &parts) else {
            report.dropped_incompatible.push(spec);
            continue;
        };
        let rows = root.ordered()?;
        let work = rows.len().saturating_mul(parts.len());
        let mut semantic_work = 0usize;
        let mut compatible = true;
        for part in &parts {
            for (_, row) in &rows {
                let Some(value) = row.get(part.column) else {
                    compatible = false;
                    break;
                };
                semantic_work = semantic_work.saturating_add(
                    kernel_semantics::semantic_value_work_estimate(value).total_units(),
                );
            }
            if !compatible {
                break;
            }
        }
        if !compatible {
            report.dropped_incompatible.push(spec);
            continue;
        }
        let durable_candidate = matching_durable_artifact_core(&spec, cores, physical.revision())
            .and_then(|core| match core {
                DurableArtifactCore::ObservableAtom {
                    encoded_keys_by_ordinal,
                    ..
                } => physical
                    .with_durable_observable193(binding.clone(), encoded_keys_by_ordinal, registry)
                    .ok(),
                DurableArtifactCore::I64Index { .. }
                | DurableArtifactCore::SemanticStatistics { .. }
                | DurableArtifactCore::SemanticQuotientFactor { .. } => None,
            });
        let rehydrated = durable_candidate.is_some();
        let next_keys = report.advisor_rebuild_key_evaluations.saturating_add(work);
        if advisor && !rehydrated && next_keys > policy.max_advisor_rebuild_key_evaluations {
            report.skipped_key_evaluation_budget.push(spec);
            continue;
        }
        let next_semantic = report
            .advisor_rebuild_semantic_work_units
            .saturating_add(semantic_work);
        if advisor && !rehydrated && next_semantic > policy.max_advisor_rebuild_semantic_work_units
        {
            report.skipped_semantic_work_budget.push(spec);
            continue;
        }
        if !rehydrated {
            report.attempted_rebuild_key_evaluations = report
                .attempted_rebuild_key_evaluations
                .saturating_add(work);
            report.attempted_rebuild_semantic_work_units = report
                .attempted_rebuild_semantic_work_units
                .saturating_add(semantic_work);
            if advisor {
                report.advisor_rebuild_key_evaluations = next_keys;
                report.advisor_rebuild_semantic_work_units = next_semantic;
            }
        }
        let before = physical.estimated_physical_artifact_bytes184()?;
        let identity = match &spec {
            DurablePhysicalArtifactSpec::I64Index {
                key_column,
                equivalence,
                ..
            } => crate::UnifiedArtifactId::I64Index(crate::I64IndexBinding {
                relation,
                layout: root.layout(),
                key_column: *key_column,
                equivalence: *equivalence,
            }),
            DurablePhysicalArtifactSpec::SemanticQuotientFactor { .. } => {
                crate::UnifiedArtifactId::semantic_quotient(binding.clone())
            }
            DurablePhysicalArtifactSpec::SemanticStatistics { .. } => {
                crate::UnifiedArtifactId::semantic_cardinality(binding.clone())
            }
            DurablePhysicalArtifactSpec::ObservableAtom { .. } => {
                crate::UnifiedArtifactId::semantic_observable(binding.clone())
            }
            DurablePhysicalArtifactSpec::RelationLayout { .. } => unreachable!(),
        };
        let candidate = if let Some(ready) = durable_candidate {
            Ok(ready)
        } else {
            match &spec {
                DurablePhysicalArtifactSpec::I64Index {
                    key_column,
                    equivalence,
                    ..
                } => {
                    let binding = crate::I64IndexBinding {
                        relation,
                        layout: root.layout(),
                        key_column: *key_column,
                        equivalence: *equivalence,
                    };
                    (
                        physical.with_i64_index(binding, registry),
                        crate::UnifiedArtifactId::I64Index(binding),
                    )
                }
                DurablePhysicalArtifactSpec::SemanticQuotientFactor { .. } => (
                    physical.with_quotient_factor(binding.clone(), registry),
                    crate::UnifiedArtifactId::semantic_quotient(binding),
                ),
                DurablePhysicalArtifactSpec::SemanticStatistics { .. } => (
                    physical.with_semantic_statistics167(binding.clone(), registry),
                    crate::UnifiedArtifactId::semantic_cardinality(binding),
                ),
                DurablePhysicalArtifactSpec::ObservableAtom { .. } => (
                    physical.with_observable170(binding.clone(), registry),
                    crate::UnifiedArtifactId::semantic_observable(binding),
                ),
                DurablePhysicalArtifactSpec::RelationLayout { .. } => unreachable!(),
            }
            .0
        };
        let Ok(mut candidate) = candidate else {
            report.dropped_incompatible.push(spec);
            continue;
        };
        let after = candidate.estimated_physical_artifact_bytes184()?;
        let next_advisor_bytes = report.advisor_estimated_bytes.saturating_add(if advisor {
            after.saturating_sub(before)
        } else {
            0
        });
        if advisor
            && (after > policy.max_total_estimated_bytes
                || next_advisor_bytes > policy.max_advisor_estimated_bytes)
        {
            report.skipped_estimated_byte_budget.push(spec);
            continue;
        }
        if advisor {
            let mut provenance = candidate.advisor_provenance168().clone();
            provenance.insert(identity);
            candidate = candidate.with_advisor_provenance168(provenance)?;
            report.advisor_estimated_bytes = next_advisor_bytes;
        }
        physical = candidate;
        if rehydrated {
            report.rehydrated.push(spec);
        } else {
            report.rebuilt.push(spec);
        }
    }
    report.total_estimated_bytes_after = physical.estimated_physical_artifact_bytes184()?;
    Ok((physical, report))
}

fn replay_durable_artifact_cores(
    base_revision: &kernel_revision::Revision,
    scan: &RecoveryScan,
    replayed_revision: &kernel_revision::Revision,
    cores: &[DurableArtifactCore],
    registry: &kernel_semantics::SemanticRegistry,
) -> Vec<DurableArtifactCore> {
    let has_carrier_framed_tail = scan.committed().iter().any(|committed| {
        matches!(
            &committed.descriptor.change,
            DurableRevisionChange::RelationData {
                carrier_effect: Some(_),
                ..
            } | DurableRevisionChange::MixedRevision {
                carrier_effect: Some(_),
                ..
            }
        )
    });
    let mut relation_rows = BTreeMap::new();
    cores
        .iter()
        .filter_map(|core| {
            let DurableArtifactCore::ObservableAtom { relation, .. } = core else {
                return None;
            };
            let rows = relation_rows.entry(*relation).or_insert_with(|| {
                let revision = if has_carrier_framed_tail {
                    replayed_revision
                } else {
                    base_revision
                };
                revision
                    .state()
                    .model
                    .relations
                    .materialize_owned(relation)
                    .unwrap_or_default()
            });
            replay_durable_artifact_core(
                base_revision,
                scan,
                replayed_revision,
                core,
                registry,
                has_carrier_framed_tail,
                rows,
            )
            .ok()
        })
        .collect()
}

#[derive(Debug, Clone)]
struct ObservableCoreReplayState {
    rows: Vec<Option<Vec<Value>>>,
    encoded_keys_by_ordinal: Vec<Option<Vec<u8>>>,
    row_class_positions: BTreeMap<Vec<kernel_semantics::CanonicalEqKey>, VecDeque<usize>>,
    binding: SemanticIndexBinding,
    resolved: Vec<ResolvedSemanticIndexKeyPart>,
    column_equivalences: Vec<SemanticId>,
    is_set: bool,
}

fn apply_relation_mutation_to_observable_core(
    state: &mut ObservableCoreReplayState,
    mutation: &DurableRelationMutation,
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<(), PhysicalExecutionError> {
    for removed in &mutation.removed {
        let class =
            canonical_semantic_row_key(removed, &state.column_equivalences, context, registry)?;
        let positions = state
            .row_class_positions
            .get_mut(&class)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        let index = positions
            .pop_front()
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        if positions.is_empty() {
            state.row_class_positions.remove(&class);
        }
        let existing = state
            .rows
            .get_mut(index)
            .and_then(Option::take)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        if !semantic_rows_equal(
            &existing,
            removed,
            &state.column_equivalences,
            context,
            registry,
        )? {
            return Err(RelQueryError::InconsistentIncrementalDelta.into());
        }
        state
            .encoded_keys_by_ordinal
            .get_mut(index)
            .and_then(Option::take)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
    }
    for inserted in &mutation.inserted {
        let class =
            canonical_semantic_row_key(inserted, &state.column_equivalences, context, registry)?;
        if state.is_set
            && state
                .row_class_positions
                .get(&class)
                .is_some_and(|positions| !positions.is_empty())
        {
            return Err(RelQueryError::InconsistentIncrementalDelta.into());
        }
        let keys = resolved_semantic_index_row_key(&state.binding, &state.resolved, inserted)?;
        let index = state.rows.len();
        state.rows.push(Some(inserted.clone()));
        state
            .encoded_keys_by_ordinal
            .push(Some(kernel_semantics::encode_canonical_eq_key_tuple(&keys)));
        state
            .row_class_positions
            .entry(class)
            .or_default()
            .push_back(index);
    }
    Ok(())
}

#[allow(
    clippy::too_many_lines,
    reason = "Durable artifact replay keeps Carrier-framed rebuild and legacy incremental compatibility branches explicit."
)]
fn replay_durable_artifact_core(
    base_revision: &kernel_revision::Revision,
    scan: &RecoveryScan,
    replayed_revision: &kernel_revision::Revision,
    core: &DurableArtifactCore,
    registry: &kernel_semantics::SemanticRegistry,
    has_carrier_framed_tail: bool,
    rows: &[kernel_query::Row],
) -> Result<DurableArtifactCore, PhysicalExecutionError> {
    let DurableArtifactCore::ObservableAtom {
        source_revision,
        relation,
        key_parts,
        encoded_keys_by_ordinal,
    } = core
    else {
        return Err(PhysicalExecutionError::PhysicalTypeMismatch);
    };
    if *source_revision != base_revision.id() {
        return Err(PhysicalExecutionError::RevisionBindingMismatch);
    }
    if has_carrier_framed_tail {
        if replayed_revision.semantic_revision() != base_revision.semantic_revision() {
            return Err(PhysicalExecutionError::SemanticContextTransitionRequiresRebuild);
        }
        let context = replayed_revision.semantic_context();
        let binding = recovered_semantic_index_binding(
            *relation,
            LayoutBinding::RECOVERY_ROW_STORE,
            key_parts,
        )?;
        let (resolved, _) = resolve_semantic_key_binding(&binding, context, registry)?;
        let encoded_keys_by_ordinal = rows
            .iter()
            .map(|row| {
                let keys = resolved_semantic_index_row_key(&binding, &resolved, row)?;
                Ok(kernel_semantics::encode_canonical_eq_key_tuple(&keys))
            })
            .collect::<Result<Vec<_>, PhysicalExecutionError>>()?;
        return Ok(DurableArtifactCore::ObservableAtom {
            source_revision: replayed_revision.id(),
            relation: *relation,
            key_parts: key_parts.clone(),
            encoded_keys_by_ordinal,
        });
    }

    let context = base_revision.semantic_context();
    let definition = context
        .schema
        .relation(*relation)
        .ok_or(RelQueryError::UnknownRelation(*relation))?;
    let (column_equivalences, is_set) = match &definition.semantics {
        kernel_schema::RelationSemantics::Bag {
            column_equivalences,
        } => (column_equivalences.clone(), false),
        kernel_schema::RelationSemantics::Set {
            column_equivalences,
        } => (column_equivalences.clone(), true),
    };
    let binding =
        recovered_semantic_index_binding(*relation, LayoutBinding::RECOVERY_ROW_STORE, key_parts)?;
    let (resolved, _) = resolve_semantic_key_binding(&binding, context, registry)?;
    if rows.len() != encoded_keys_by_ordinal.len() {
        return Err(PhysicalExecutionError::PhysicalTypeMismatch);
    }
    for tuple in encoded_keys_by_ordinal {
        let keys = kernel_semantics::decode_canonical_eq_key_tuple(tuple)
            .map_err(|_| PhysicalExecutionError::PhysicalTypeMismatch)?;
        if keys.len() != key_parts.len() {
            return Err(PhysicalExecutionError::PhysicalTypeMismatch);
        }
    }
    let mut row_class_positions =
        BTreeMap::<Vec<kernel_semantics::CanonicalEqKey>, VecDeque<usize>>::new();
    for (index, row) in rows.iter().enumerate() {
        let class = canonical_semantic_row_key(row, &column_equivalences, context, registry)?;
        row_class_positions
            .entry(class)
            .or_default()
            .push_back(index);
    }
    let mut state = ObservableCoreReplayState {
        rows: rows.iter().cloned().map(Some).collect(),
        encoded_keys_by_ordinal: encoded_keys_by_ordinal.iter().cloned().map(Some).collect(),
        row_class_positions,
        binding,
        resolved,
        column_equivalences,
        is_set,
    };
    let mut current_revision = base_revision.id();
    for committed in scan.committed() {
        if committed.descriptor.source_revision != current_revision {
            return Err(PhysicalExecutionError::RevisionBindingMismatch);
        }
        let DurableRevisionChange::RelationData {
            semantic_revision,
            relation_mutations,
            carrier_effect,
        } = &committed.descriptor.change
        else {
            return Err(PhysicalExecutionError::SemanticContextTransitionRequiresRebuild);
        };
        if *semantic_revision != base_revision.semantic_revision() {
            return Err(PhysicalExecutionError::SemanticContextTransitionRequiresRebuild);
        }
        if carrier_effect.is_some() {
            return Err(PhysicalExecutionError::SemanticContextTransitionRequiresRebuild);
        }
        let relation_mutations = relation_mutations.as_slice();
        for mutation in relation_mutations
            .iter()
            .filter(|mutation| mutation.relation == *relation)
        {
            apply_relation_mutation_to_observable_core(&mut state, mutation, context, registry)?;
        }
        current_revision = committed.descriptor.target_revision;
    }
    Ok(DurableArtifactCore::ObservableAtom {
        source_revision: current_revision,
        relation: *relation,
        key_parts: key_parts.clone(),
        encoded_keys_by_ordinal: state
            .encoded_keys_by_ordinal
            .into_iter()
            .flatten()
            .collect(),
    })
}

pub(super) fn matching_durable_artifact_core<'a>(
    spec: &DurablePhysicalArtifactSpec,
    cores: &'a [DurableArtifactCore],
    target_revision: RevisionId,
) -> Option<&'a DurableArtifactCore> {
    cores.iter().find(|core| match (spec, core) {
        (
            DurablePhysicalArtifactSpec::SemanticQuotientFactor {
                relation,
                key_parts,
                ..
            },
            DurableArtifactCore::SemanticQuotientFactor {
                source_revision,
                relation: core_relation,
                key_parts: core_key_parts,
                ..
            },
        ) => {
            *source_revision == target_revision
                && relation == core_relation
                && key_parts == core_key_parts
        }
        (
            DurablePhysicalArtifactSpec::I64Index {
                relation,
                key_column,
                equivalence,
                ..
            },
            DurableArtifactCore::I64Index {
                source_revision,
                relation: core_relation,
                key_column: core_column,
                equivalence: core_equivalence,
                ..
            },
        ) => {
            *source_revision == target_revision
                && relation == core_relation
                && key_column == core_column
                && equivalence == core_equivalence
        }
        (
            DurablePhysicalArtifactSpec::SemanticStatistics {
                relation,
                key_parts,
                ..
            },
            DurableArtifactCore::SemanticStatistics {
                source_revision,
                relation: core_relation,
                key_parts: core_key_parts,
                ..
            },
        ) => {
            *source_revision == target_revision
                && relation == core_relation
                && key_parts == core_key_parts
        }
        (
            DurablePhysicalArtifactSpec::ObservableAtom {
                relation,
                key_parts,
                ..
            },
            DurableArtifactCore::ObservableAtom {
                source_revision,
                relation: core_relation,
                key_parts: core_key_parts,
                ..
            },
        ) => {
            *source_revision == target_revision
                && relation == core_relation
                && key_parts == core_key_parts
        }
        _ => false,
    })
}

pub(super) fn durable_semantic_key_parts(
    binding: &SemanticIndexBinding,
) -> Vec<DurableSemanticKeyPart> {
    binding
        .key_parts
        .iter()
        .map(|part| DurableSemanticKeyPart {
            column: part.column,
            equivalence: part.equivalence,
        })
        .collect()
}

pub(super) fn durable_physical_artifact_is_advisor_managed(
    spec: &DurablePhysicalArtifactSpec,
) -> bool {
    match spec {
        DurablePhysicalArtifactSpec::RelationLayout { .. } => false,
        DurablePhysicalArtifactSpec::I64Index {
            advisor_managed, ..
        }
        | DurablePhysicalArtifactSpec::SemanticQuotientFactor {
            advisor_managed, ..
        }
        | DurablePhysicalArtifactSpec::SemanticStatistics {
            advisor_managed, ..
        }
        | DurablePhysicalArtifactSpec::ObservableAtom {
            advisor_managed, ..
        } => *advisor_managed,
    }
}

pub(super) fn recovered_semantic_index_binding(
    relation: SemanticId,
    layout: LayoutBinding,
    key_parts: &[DurableSemanticKeyPart],
) -> Result<SemanticIndexBinding, PhysicalExecutionError> {
    if key_parts.is_empty() {
        return Err(PhysicalExecutionError::PhysicalTypeMismatch);
    }
    Ok(SemanticIndexBinding {
        relation,
        layout,
        key_parts: key_parts
            .iter()
            .map(|part| SemanticIndexKeyPart {
                column: part.column,
                equivalence: part.equivalence,
            })
            .collect(),
    })
}

fn recovered_relation_layout_recipe(
    relation: SemanticId,
    specs: &[DurablePhysicalArtifactSpec],
) -> Option<(LayoutBinding, DurableRelationLayoutKind)> {
    let mut recovered = None;
    for spec in specs {
        let DurablePhysicalArtifactSpec::RelationLayout {
            relation: candidate,
            layout_id,
            kind,
        } = spec
        else {
            continue;
        };
        if *candidate != relation {
            continue;
        }
        let family = match kind {
            DurableRelationLayoutKind::RowStore => LayoutFamily::RowStore,
            DurableRelationLayoutKind::ValueColumnar
            | DurableRelationLayoutKind::I64Columnar
            | DurableRelationLayoutKind::TypedColumnar => LayoutFamily::Columnar,
        };
        let candidate = (
            LayoutBinding {
                id: LayoutId(*layout_id),
                family,
            },
            *kind,
        );
        if recovered.is_some_and(|prior| prior != candidate) {
            return None;
        }
        recovered = Some(candidate);
    }
    recovered
}

fn transpose_value_rows(
    rows: &[kernel_query::Row],
    column_count: usize,
) -> Result<Vec<Vec<Value>>, PhysicalExecutionError> {
    let mut columns = (0..column_count)
        .map(|_| Vec::with_capacity(rows.len()))
        .collect::<Vec<_>>();
    for row in rows {
        if row.len() != column_count {
            return Err(PhysicalExecutionError::ColumnShapeMismatch);
        }
        for (column, value) in columns.iter_mut().zip(row) {
            column.push(value.clone());
        }
    }
    Ok(columns)
}

fn recovered_native_relation(
    revision: &kernel_revision::Revision,
    relation: &kernel_schema::RelationDef,
    rows: &[kernel_query::Row],
    kind: DurableRelationLayoutKind,
) -> Result<NativeRelation, PhysicalExecutionError> {
    match kind {
        DurableRelationLayoutKind::RowStore => {
            NativeRelation::row_store_with_arity(rows.to_vec(), relation.columns.len())
        }
        DurableRelationLayoutKind::ValueColumnar => {
            NativeRelation::columnar(transpose_value_rows(rows, relation.columns.len())?)
        }
        DurableRelationLayoutKind::I64Columnar => {
            let values = transpose_value_rows(rows, relation.columns.len())?;
            let columns = values
                .into_iter()
                .map(|column| {
                    column
                        .into_iter()
                        .map(|value| match value {
                            Value::I64(value) => Ok(value),
                            _ => Err(PhysicalExecutionError::PhysicalTypeMismatch),
                        })
                        .collect::<Result<Vec<_>, _>>()
                })
                .collect::<Result<Vec<_>, _>>()?;
            NativeRelation::i64_columnar(columns)
        }
        DurableRelationLayoutKind::TypedColumnar => {
            use kernel_schema::{ScalarType, TypeExpr};
            if rows.iter().any(|row| row.len() != relation.columns.len()) {
                return Err(PhysicalExecutionError::ColumnShapeMismatch);
            }
            let dense = revision.dense_entity_ids();
            let mut columns = Vec::with_capacity(relation.columns.len());
            for (column_index, ty) in relation.columns.iter().enumerate() {
                let values = rows
                    .iter()
                    .map(|row| row[column_index].clone())
                    .collect::<Vec<_>>();
                let column = match ty {
                    TypeExpr::Scalar(ScalarType::LiveEntityRef(entity_type)) => {
                        let external = values
                            .into_iter()
                            .map(|value| match value {
                                Value::LiveEntityRef {
                                    entity_type: value_type,
                                    id,
                                } if value_type == *entity_type => Ok(id),
                                _ => Err(PhysicalExecutionError::PhysicalTypeMismatch),
                            })
                            .collect::<Result<Vec<_>, _>>()?;
                        NativeColumn::dense_live_entity_ids(
                            *entity_type,
                            Arc::clone(&dense),
                            external,
                        )?
                    }
                    _ => NativeColumn::from_typed_values(&values, ty)?,
                };
                columns.push(column);
            }
            NativeRelation::typed_columnar(columns)
        }
    }
}

// A hostile test hook into the same validator used by WAL replay. It does not
// manufacture a decoded RecoveryScan or bypass any production source checks.
#[cfg(test)]
pub(crate) fn cont156_validate_untrusted_carrier_effect(
    source: &kernel_revision::Revision,
    target_revision: RevisionId,
    effect: &kernel_semantics::CarrierCommitEffect,
    registry: &kernel_semantics::SemanticRegistry,
    force_legacy: bool,
) -> Result<kernel_revision::Revision, RuntimeRecoveryError> {
    let mut retained = None;
    if force_legacy {
        J1_FORCE_LEGACY_REPLAY.with(|flag| flag.set(true));
    }
    let result = replay_carrier_framed_change(
        source,
        target_revision,
        effect,
        None,
        registry,
        &mut retained,
    );
    if force_legacy {
        J1_FORCE_LEGACY_REPLAY.with(|flag| flag.set(false));
    }
    result
}

/// A lossless, source-issued *candidate* for historical native observations.
/// Every original committed revision has its own canonical semantic and B1 image;
/// no historical state is inferred from the latest head or a revision number.
/// This candidate is not installed, persisted or authorized for source erasure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NativeHistoricalPreimageFrame839 {
    pub revision: RevisionId,
    pub canonical_semantic: Vec<u8>,
    pub physical: kernel_durability::DurablePhysicalCheckpointImage,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NativeHistoricalPreimageChain839 {
    pub(crate) frames: Vec<NativeHistoricalPreimageFrame839>,
    pub(crate) transitions: Vec<(RevisionId, RevisionId)>,
    pub(crate) original_descriptors: Vec<kernel_durability::DurableRevisionDescriptor>,
    physical_artifact_specs: Vec<DurablePhysicalArtifactSpec>,
    semantic_registry: kernel_semantics::SemanticRegistry,
}

impl NativeHistoricalPreimageChain839 {
    #[must_use]
    pub fn frames839(&self) -> &[NativeHistoricalPreimageFrame839] {
        &self.frames
    }

    #[must_use]
    pub fn original_descriptors839(&self) -> &[kernel_durability::DurableRevisionDescriptor] {
        &self.original_descriptors
    }

    /// Independent canonical admission of every retained preimage. The caller
    /// must separately authenticate this candidate against the original WAL.
    pub fn verify_native_frames839(&self) -> Result<(), RuntimeRecoveryError> {
        if self.frames.len() != self.transitions.len() + 1
            || self.original_descriptors.len() != self.transitions.len()
            || self.frames.is_empty()
        {
            return Err(RuntimeRecoveryError::BaseRevisionMismatch);
        }
        for (index, frame) in self.frames.iter().enumerate() {
            let revision = kernel_durability::decode_revision_checkpoint_candidate740(
                &frame.canonical_semantic,
                &self.semantic_registry,
            )?;
            if revision.id() != frame.revision
                || kernel_durability::encode_revision_checkpoint_candidate740(&revision)
                    .map_err(|_| RuntimeRecoveryError::BaseRevisionMismatch)?
                    != frame.canonical_semantic
                || frame.physical.revision != frame.revision
                || frame.physical.schema_revision != revision.semantic_context().schema.revision
                || frame.physical.validate().is_err()
            {
                return Err(RuntimeRecoveryError::BaseRevisionMismatch);
            }
            let native = crate::DirectRelationSetRoot::recover_durable_images190(
                &revision,
                &self.physical_artifact_specs,
                &frame.physical.relations,
                &self.semantic_registry,
            )?;
            native.certify_revision(&revision, &self.semantic_registry)?;
            if native.durable_physical_images324()? != frame.physical.relations {
                return Err(RuntimeRecoveryError::BaseRevisionMismatch);
            }
            if index > 0
                && self.transitions[index - 1] != (self.frames[index - 1].revision, frame.revision)
            {
                return Err(RuntimeRecoveryError::BaseRevisionMismatch);
            }
        }
        for (index, descriptor) in self.original_descriptors.iter().enumerate() {
            let (from, to) = self.transitions[index];
            if descriptor.source_revision != from || descriptor.target_revision != to || from >= to
            {
                return Err(RuntimeRecoveryError::BaseRevisionMismatch);
            }
            let source = kernel_durability::decode_revision_checkpoint_candidate740(
                &self.frames[index].canonical_semantic,
                &self.semantic_registry,
            )?;
            let target = kernel_durability::decode_revision_checkpoint_candidate740(
                &self.frames[index + 1].canonical_semantic,
                &self.semantic_registry,
            )?;
            let before = source.state().non_relation_view();
            let after = target.state().non_relation_view();
            match &descriptor.change {
                DurableRevisionChange::RelationData {
                    semantic_revision, ..
                } if *semantic_revision == source.semantic_revision()
                    && kernel_durability::DurableModelDelta::between_nonrelation(before, after)
                        .is_empty() => {}
                DurableRevisionChange::MixedRevision {
                    semantic_revision,
                    model_delta,
                    model_complement,
                    ..
                } if *semantic_revision == source.semantic_revision()
                    && kernel_durability::DurableModelDelta::between_nonrelation(before, after)
                        == *model_delta
                    && match model_complement.as_deref() {
                        Some(inverse) => {
                            model_delta.complement_from_nonrelation(before) == *inverse
                                && kernel_durability::DurableModelDelta::between_nonrelation(
                                    after, before,
                                ) == *inverse
                        }
                        None => model_delta.is_empty(),
                    } => {}
                _ => return Err(RuntimeRecoveryError::BaseRevisionMismatch),
            }
        }
        Ok(())
    }

    /// Native historical read, including a predecessor state needed for an
    /// exact state-level inverse. Missing intermediate revisions fail closed.
    pub fn read_preimage839(
        &self,
        revision: RevisionId,
    ) -> Result<
        (
            kernel_revision::Revision,
            std::sync::Arc<crate::DirectRelationSetRoot>,
        ),
        RuntimeRecoveryError,
    > {
        let frame = self
            .frames
            .iter()
            .find(|frame| frame.revision == revision)
            .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
        let semantic = kernel_durability::decode_revision_checkpoint_candidate740(
            &frame.canonical_semantic,
            &self.semantic_registry,
        )?;
        let native = crate::DirectRelationSetRoot::recover_durable_images190(
            &semantic,
            &self.physical_artifact_specs,
            &frame.physical.relations,
            &self.semantic_registry,
        )?;
        native.certify_revision(&semantic, &self.semantic_registry)?;
        if native.durable_physical_images324()? != frame.physical.relations {
            return Err(RuntimeRecoveryError::BaseRevisionMismatch);
        }
        Ok((semantic, native))
    }

    /// Compare the entire candidate against the one original publisher's
    /// authenticated replay, rather than accepting self-consistent bytes.
    pub fn verify_original_source839(
        &self,
        store: &mut kernel_durability::DurableRevisionStore,
    ) -> Result<(), RuntimeRecoveryError> {
        if *self != stage_original_native_historical_preimages839(store)? {
            return Err(RuntimeRecoveryError::BaseRevisionMismatch);
        }
        Ok(())
    }
}

/// Stages canonical, *unpublished* historical preimages for all original
/// committed boundaries, including mixed relation/model transitions. Replays
/// the one original WAL and independently reconstructs each native Physical
/// owner; any unsupported migration/epoch/fork fails closed. This is a finite
/// lossless replacement candidate, not a retention-release certificate.
pub fn stage_original_native_historical_preimages839(
    store: &mut kernel_durability::DurableRevisionStore,
) -> Result<NativeHistoricalPreimageChain839, RuntimeRecoveryError> {
    let source = store.current_persisted_material1047()?;
    let scan = source.recovery_scan();
    if scan.durable_revision() != store.durable_head() {
        return Err(RuntimeRecoveryError::DurableHeadMismatch);
    }
    let mut frames = Vec::with_capacity(scan.committed().len() + 1);
    replay_archived_revisions1109(&source, scan.durable_revision(), |revision| {
        let original =
            crate::runtime_impl::recover_cold_historical_physical_source721(&source, revision)?;
        let physical = kernel_durability::DurablePhysicalCheckpointImage {
            revision: revision.id(),
            schema_revision: revision.semantic_context().schema.revision,
            relations: original.durable_physical_images324()?,
        };
        frames.push(NativeHistoricalPreimageFrame839 {
            revision: revision.id(),
            canonical_semantic: kernel_durability::encode_revision_checkpoint_candidate740(
                revision,
            )
            .map_err(|_| RuntimeRecoveryError::BaseRevisionMismatch)?,
            physical,
        });
        Ok(())
    })?;
    if frames.len() != scan.committed().len() + 1 {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    let chain = NativeHistoricalPreimageChain839 {
        transitions: scan
            .committed()
            .iter()
            .map(|commit| {
                (
                    commit.descriptor.source_revision,
                    commit.descriptor.target_revision,
                )
            })
            .collect(),
        original_descriptors: scan
            .committed()
            .iter()
            .map(|commit| commit.descriptor.as_ref().clone())
            .collect(),
        frames,
        physical_artifact_specs: source.physical_artifact_specs721().to_vec(),
        semantic_registry: source.semantic_registry().clone(),
    };
    chain.verify_native_frames839()?;
    Ok(chain)
}

/// Original-source-issued semantic B and an actually written canonical WAL
/// candidate. Neither this artifact nor its replay permits physical erasure:
/// native Physical/B1/Γ issuance and redacted CPH1 remain independent gates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OriginalRelationBoundaryCandidate813 {
    pub boundary: kernel_revision::Revision,
    pub retained: RecoveryScan,
    pub original_wal_sha256: [u8; 32],
}

fn issue_original_relation_boundary1047(
    source: &kernel_durability::OriginalRelationBoundarySource813,
    registry: &kernel_semantics::SemanticRegistry,
    head: RevisionId,
) -> Result<OriginalRelationBoundaryCandidate813, RuntimeRecoveryError> {
    let original_head =
        replay_durable_revisions(source.checkpoint(), source.original_scan(), registry)?;
    let boundary = replay_durable_revisions_until(
        source.checkpoint(),
        source.original_scan(),
        registry,
        source.retained().dependencies.partition.boundary_revision,
    )?;
    let replayed = replay_durable_revisions(&boundary, &source.retained().retained_scan, registry)?;
    if original_head.id() != head
        || replayed != original_head
        || boundary.id() != source.retained().dependencies.partition.boundary_revision
    {
        return Err(RuntimeRecoveryError::DurableHeadMismatch);
    }
    Ok(OriginalRelationBoundaryCandidate813 {
        boundary,
        retained: source.retained().retained_scan.clone(),
        original_wal_sha256: source.retained().dependencies.partition.original_wal_sha256,
    })
}

pub fn stage_original_relation_boundary_and_wal813(
    store: &mut kernel_durability::DurableRevisionStore,
    head: RevisionId,
    retention_epoch: u64,
    wal_path: &std::path::Path,
) -> Result<OriginalRelationBoundaryCandidate813, RuntimeRecoveryError> {
    let source = store.issue_original_relation_boundary_source813(head, retention_epoch)?;
    let result = issue_original_relation_boundary1047(&source, store.semantic_registry(), head)?;
    store.stage_original_relation_native_causal_candidate963(head, retention_epoch, wal_path)?;
    if store.issue_original_relation_boundary_source813(head, retention_epoch)? != source {
        return Err(RuntimeRecoveryError::DurableHeadMismatch);
    }
    Ok(result)
}

/// One source-bound write-side candidate: semantic B and native Physical/B1/Γ
/// are independently recovered from the same original committed WAL. The
/// normalized retained WAL is written only after their agreement is proven.
/// No sanitized CPH1/metadata or manifest switch is performed here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OriginalRelationNativeBoundary814 {
    pub semantic: OriginalRelationBoundaryCandidate813,
    pub physical: kernel_durability::DurablePhysicalCheckpointImage,
}

fn issue_original_relation_native_boundary1047(
    store: &mut kernel_durability::DurableRevisionStore,
    head: RevisionId,
    retention_epoch: u64,
    anti_id: kernel_types::MaterializationId,
    group_id: kernel_types::MaterializationId,
) -> Result<
    (
        OriginalRelationNativeBoundary814,
        crate::runtime_impl::OriginalGammaNativeReplay1048,
    ),
    RuntimeRecoveryError,
> {
    let source = store.issue_original_relation_boundary_source813(head, retention_epoch)?;
    let boundary = source.retained().dependencies.partition.boundary_revision;
    let native = crate::runtime_impl::issue_original_gamma_native_boundary814(
        source.material1048(),
        anti_id,
        group_id,
        boundary,
        head,
    )?;
    let physical = &native.boundary;
    let semantic = issue_original_relation_boundary1047(&source, store.semantic_registry(), head)?;
    if physical.revision != semantic.boundary.id()
        || physical.schema_revision != semantic.boundary.semantic_context().schema.revision
        || physical.relations.is_empty()
        || store.issue_original_relation_boundary_source813(head, retention_epoch)? != source
    {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    Ok((
        OriginalRelationNativeBoundary814 {
            semantic,
            physical: physical.clone(),
        },
        native,
    ))
}

pub fn stage_original_relation_native_boundary_and_wal814(
    store: &mut kernel_durability::DurableRevisionStore,
    head: RevisionId,
    retention_epoch: u64,
    anti_id: kernel_types::MaterializationId,
    group_id: kernel_types::MaterializationId,
    wal_path: &std::path::Path,
) -> Result<OriginalRelationNativeBoundary814, RuntimeRecoveryError> {
    let (result, _) = issue_original_relation_native_boundary1047(
        store,
        head,
        retention_epoch,
        anti_id,
        group_id,
    )?;
    store.stage_original_relation_native_causal_candidate963(head, retention_epoch, wal_path)?;
    Ok(result)
}

/// A native-boundary CPH1 candidate issued after the complete source Γ/Anti
/// replay and the canonical WAL normalizer agree. The bytes are staged only:
/// publication still requires a causal/retry metadata cut and manifest switch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OriginalRelationCph1Cut815 {
    pub boundary: OriginalRelationNativeBoundary814,
    pub cph1: Vec<u8>,
}

/// Issues the normalized retained closure directly from the pinned native source.
/// No scratch WAL is needed, including under Single-file encryption.
pub fn issue_original_relation_native_cph1_cut1047(
    store: &mut kernel_durability::DurableRevisionStore,
    head: RevisionId,
    retention_epoch: u64,
    anti_id: kernel_types::MaterializationId,
    group_id: kernel_types::MaterializationId,
) -> Result<OriginalRelationCph1Cut815, RuntimeRecoveryError> {
    issue_original_relation_native_cph1_with_head1048(
        store,
        head,
        retention_epoch,
        anti_id,
        group_id,
    )
    .map(|(cut, _)| cut)
}

fn issue_original_relation_native_cph1_with_head1048(
    store: &mut kernel_durability::DurableRevisionStore,
    head: RevisionId,
    retention_epoch: u64,
    anti_id: kernel_types::MaterializationId,
    group_id: kernel_types::MaterializationId,
) -> Result<
    (
        OriginalRelationCph1Cut815,
        crate::runtime_impl::OriginalGammaNativeReplay1048,
    ),
    RuntimeRecoveryError,
> {
    let (boundary, native) = issue_original_relation_native_boundary1047(
        store,
        head,
        retention_epoch,
        anti_id,
        group_id,
    )?;
    let cph1 = store.stage_original_relation_cph1_candidate815(
        head,
        retention_epoch,
        &boundary.semantic.boundary,
        &boundary.physical,
    )?;
    let decoded = kernel_durability::decode_portable_checkpoint_candidate796(&cph1)?;
    let material = decoded.material();
    if material.checkpoint() != &boundary.semantic.boundary
        || material.recovery_scan() != &boundary.semantic.retained
        || material.exact_physical_checkpoint721() != Some(&boundary.physical)
    {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    Ok((OriginalRelationCph1Cut815 { boundary, cph1 }, native))
}

pub fn stage_original_relation_native_cph1_and_wal815(
    store: &mut kernel_durability::DurableRevisionStore,
    head: RevisionId,
    retention_epoch: u64,
    anti_id: kernel_types::MaterializationId,
    group_id: kernel_types::MaterializationId,
    wal_path: &std::path::Path,
) -> Result<OriginalRelationCph1Cut815, RuntimeRecoveryError> {
    let result = issue_original_relation_native_cph1_cut1047(
        store,
        head,
        retention_epoch,
        anti_id,
        group_id,
    )?;
    store.stage_original_relation_native_causal_candidate963(head, retention_epoch, wal_path)?;
    Ok(result)
}

pub fn publish_original_relation_native_retained_cut1048(
    store: &mut kernel_durability::DurableRevisionStore,
    head: RevisionId,
    retention_epoch: u64,
    anti_id: kernel_types::MaterializationId,
    group_id: kernel_types::MaterializationId,
    proposed: &OriginalRelationCph1Cut815,
) -> Result<kernel_durability::DurableGenerationReceipt, RuntimeRecoveryError> {
    let original = store.issue_original_relation_boundary_source813(head, retention_epoch)?;
    let (reissued, native) = issue_original_relation_native_cph1_with_head1048(
        store,
        head,
        retention_epoch,
        anti_id,
        group_id,
    )?;
    if reissued != *proposed
        || store.issue_original_relation_boundary_source813(head, retention_epoch)? != original
    {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    let boundary = &reissued.boundary;
    if !store.is_single_file() {
        return store
            .publish_original_relation_retained_generation816(
                head,
                retention_epoch,
                &boundary.semantic.boundary,
                &boundary.physical,
                &reissued.cph1,
            )
            .map_err(Into::into);
    }
    store
        .publish_original_relation_retained_head1048(
            &native.head,
            native.source,
            &native.head_physical,
            native.head_causal.as_ref(),
            retention_epoch,
            &boundary.semantic.boundary,
            &boundary.physical,
            &reissued.cph1,
        )
        .map_err(Into::into)
}

#[cfg(feature = "test-crash697")]
pub(crate) fn test_publish_original_relation_native_retained_cut_crash1048(
    store: &mut kernel_durability::DurableRevisionStore,
    head: RevisionId,
    retention_epoch: u64,
    anti_id: kernel_types::MaterializationId,
    group_id: kernel_types::MaterializationId,
    proposed: &OriginalRelationCph1Cut815,
    point: u8,
    marker: &std::path::Path,
) -> Result<kernel_durability::DurableGenerationReceipt, RuntimeRecoveryError> {
    let (reissued, native) = issue_original_relation_native_cph1_with_head1048(
        store,
        head,
        retention_epoch,
        anti_id,
        group_id,
    )?;
    if reissued != *proposed {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    let boundary = &reissued.boundary;
    store
        .test_publish_original_relation_retained_head_crash1048(
            &native.head,
            native.source,
            &native.head_physical,
            native.head_causal.as_ref(),
            retention_epoch,
            &boundary.semantic.boundary,
            &boundary.physical,
            &reissued.cph1,
            point,
            marker,
        )
        .map_err(Into::into)
}

/// Reissues a proposed native selective cut from the original published WAL
/// before invoking the existing durability publisher. A detached CPH1 or
/// proposed physical image cannot certify itself. The low-level durability
/// writer remains a separate trust boundary until its public API is sealed.
pub fn publish_original_relation_native_retained_generation818(
    store: &mut kernel_durability::DurableRevisionStore,
    head: RevisionId,
    retention_epoch: u64,
    anti_id: kernel_types::MaterializationId,
    group_id: kernel_types::MaterializationId,
    normalized_wal_path: &std::path::Path,
    proposed: &OriginalRelationCph1Cut815,
) -> Result<kernel_durability::DurableGenerationReceipt, RuntimeRecoveryError> {
    static NEXT_VERIFICATION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    struct VerificationWal(std::path::PathBuf);
    impl Drop for VerificationWal {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }
    let attempt = NEXT_VERIFICATION.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let scratch = VerificationWal(
        normalized_wal_path
            .with_extension(format!("verify818-{}-{attempt}.cfna", std::process::id(),)),
    );
    let original = store.issue_original_relation_boundary_source813(head, retention_epoch)?;
    let reissued = stage_original_relation_native_cph1_and_wal815(
        store,
        head,
        retention_epoch,
        anti_id,
        group_id,
        &scratch.0,
    )?;
    if reissued != *proposed
        || store.issue_original_relation_boundary_source813(head, retention_epoch)? != original
    {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    store
        .publish_original_relation_retained_generation816(
            head,
            retention_epoch,
            &reissued.boundary.semantic.boundary,
            &reissued.boundary.physical,
            &reissued.cph1,
        )
        .map_err(Into::into)
}

/// A transient semantic replay candidate for a selective-retention boundary.
/// The archived CPH1 prefix is used only during certification and is not
/// included in the result. Neither this certificate nor the suffix scan
/// authorizes redaction, WAL replacement, checkpoint admission, or Physical/B1
/// publication. A separate physical-source and causal-receipt proof is needed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RetainedSuffixSemanticReplay737 {
    pub boundary: kernel_revision::Revision,
    pub suffix: RecoveryScan,
    pub original_archive_sha256: [u8; 32],
    pub expired_effects: Vec<kernel_change::RevisionEffectId>,
    pub retained_effects: Vec<kernel_change::RevisionEffectId>,
}

pub fn certify_selective_retained_semantic_replay737(
    store: &mut kernel_durability::DurableRevisionStore,
    target: &kernel_revision::Revision,
    retention_epoch: u64,
) -> Result<RetainedSuffixSemanticReplay737, RuntimeRecoveryError> {
    let (partition, historical, suffix) =
        store.issue_retained_suffix_replay_inputs737(target, retention_epoch)?;
    let full = replay_durable_revisions(
        historical.checkpoint(),
        historical.recovery_scan(),
        historical.semantic_registry(),
    )?;
    if full != *target {
        return Err(RuntimeRecoveryError::DurableHeadMismatch);
    }
    let boundary = replay_durable_revisions_until(
        historical.checkpoint(),
        historical.recovery_scan(),
        historical.semantic_registry(),
        partition.boundary_revision,
    )?;
    let recovered = replay_durable_revisions(&boundary, &suffix, historical.semantic_registry())?;
    if recovered != full || suffix.durable_revision() != target.id() {
        return Err(RuntimeRecoveryError::DurableHeadMismatch);
    }
    Ok(RetainedSuffixSemanticReplay737 {
        boundary,
        suffix,
        original_archive_sha256: partition.historical_source_sha256,
        expired_effects: partition.expired_prefix,
        retained_effects: partition.retained_suffix,
    })
}

/// Read-only exact Physical/B1 continuation over a selective-retention cut.
/// Both sources are reconstructed from the original authenticated CPH1/WAL.
/// The boundary image is transient and may contain expired raw values; it is
/// never an admissible sanitized checkpoint or a retention-release token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RetainedSuffixPhysicalReplay738 {
    pub boundary_revision: RevisionId,
    pub head_revision: RevisionId,
    pub boundary_b1_frontiers: BTreeMap<SemanticId, usize>,
    pub head_b1_frontiers: BTreeMap<SemanticId, usize>,
}

pub fn certify_selective_retained_physical_replay738(
    store: &mut kernel_durability::DurableRevisionStore,
    target: &kernel_revision::Revision,
    retention_epoch: u64,
) -> Result<RetainedSuffixPhysicalReplay738, RuntimeRecoveryError> {
    let (partition, material, suffix) =
        store.issue_retained_suffix_replay_inputs737(target, retention_epoch)?;
    let registry = material.semantic_registry();
    let boundary = replay_durable_revisions_until(
        material.checkpoint(),
        material.recovery_scan(),
        registry,
        partition.boundary_revision,
    )?;
    let full = replay_durable_revisions(material.checkpoint(), material.recovery_scan(), registry)?;
    if full != *target
        || replay_durable_revisions(&boundary, &suffix, registry)? != full
        || suffix.committed().is_empty()
        || suffix
            .committed()
            .iter()
            .any(|entry| entry.descriptor.physical_transition.is_none())
    {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    let original_boundary =
        crate::runtime_impl::recover_cold_historical_physical_source721(&material, &boundary)?;
    let original_head =
        crate::runtime_impl::recover_cold_historical_physical_source721(&material, target)?;
    let boundary_image = kernel_durability::DurablePhysicalCheckpointImage {
        revision: boundary.id(),
        schema_revision: boundary.semantic_context().schema.revision,
        relations: original_boundary.durable_physical_images324()?,
    };
    boundary_image
        .validate()
        .map_err(|_| RuntimeRecoveryError::BaseRevisionMismatch)?;
    let suffix_head = recover_committed_physical195(
        &boundary,
        &suffix,
        material.physical_artifact_specs721(),
        &boundary_image,
        registry,
        None,
    )?;
    suffix_head.certify_revision(target, registry)?;
    if suffix_head.revision() != original_head.revision()
        || suffix_head.durable_physical_images324()?
            != original_head.durable_physical_images324()?
    {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    let b1_frontiers = |root: &crate::DirectRelationSetRoot| {
        root.semantic_context()
            .schema
            .relations()
            .map(|definition| {
                let relation = definition.id;
                root.relation(relation)
                    .map(|physical| (relation, physical.occurrence().next_occurrence_slot()))
                    .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)
            })
            .collect::<Result<BTreeMap<_, _>, _>>()
    };
    let boundary_b1_frontiers = b1_frontiers(&original_boundary)?;
    let head_b1_frontiers = b1_frontiers(&original_head)?;
    if b1_frontiers(&suffix_head)? != head_b1_frontiers {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    Ok(RetainedSuffixPhysicalReplay738 {
        boundary_revision: boundary.id(),
        head_revision: target.id(),
        boundary_b1_frontiers,
        head_b1_frontiers,
    })
}

/// A transient, source-certified selective-cut checkpoint proposal. The
/// canonical checkpoint is decoded again before replaying the *retained* WAL
/// tail against the physical B1 image. No early CPH1 or expired causal intent
/// is stored here. The retry/causal/archive publication rewrite, universal
/// absence of expired values, and independent durable trust root are NOT proven
/// by this proposal; it never authorizes selective erasure or checkpointing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectiveBoundaryCheckpointCandidate740 {
    pub predecessor: kernel_durability::SelectivePredecessorReceipt739,
    pub canonical_checkpoint: Vec<u8>,
    pub physical_checkpoint: kernel_durability::DurablePhysicalCheckpointImage,
    pub retained_suffix: RecoveryScan,
    pub retained_effects: Vec<kernel_durability::DurableRevisionEffectRecord>,
    pub physical_artifact_specs: Vec<DurablePhysicalArtifactSpec>,
    pub semantic_registry: kernel_semantics::SemanticRegistry,
    pub boundary_b1_frontiers: BTreeMap<SemanticId, usize>,
    pub head_b1_frontiers: BTreeMap<SemanticId, usize>,
    pub head_physical_commitment: [u8; 32],
}

pub(crate) fn physical_image_commitment740(
    images: &[kernel_durability::DurablePhysicalRelationImage],
) -> [u8; 32] {
    use sha2::{Digest, Sha256};
    let mut hash = Sha256::new();
    hash.update(b"CFMD-SELECTIVE-HEAD-PHYSICAL-740-v3");
    hash.update((images.len() as u64).to_le_bytes());
    for image in images {
        image.update_commitment1048(&mut hash);
    }
    hash.finalize().into()
}

fn b1_frontiers740(
    root: &crate::DirectRelationSetRoot,
) -> Result<BTreeMap<SemanticId, usize>, RuntimeRecoveryError> {
    root.semantic_context()
        .schema
        .relations()
        .map(|definition| {
            let relation = definition.id;
            root.relation(relation)
                .map(|physical| (relation, physical.occurrence().next_occurrence_slot()))
                .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)
        })
        .collect()
}

impl SelectiveBoundaryCheckpointCandidate740 {
    /// Replays solely from this proposal plus the independently supplied head.
    /// This does not read the original store and does not grant publication
    /// authority to a decoded (and potentially forged) in-memory candidate.
    pub fn verify_independent_replay740(
        &self,
        head: &kernel_revision::Revision,
    ) -> Result<(), RuntimeRecoveryError> {
        let invalid = || RuntimeRecoveryError::BaseRevisionMismatch;
        if self.predecessor.head_revision != head.id()
            || self.predecessor.boundary_revision != self.physical_checkpoint.revision
            || self.predecessor.boundary_schema != self.physical_checkpoint.schema_revision
            || self.retained_suffix.base_revision() != self.predecessor.boundary_revision
            || self.retained_suffix.durable_revision() != head.id()
            || self.retained_suffix.committed().is_empty()
            || self.physical_checkpoint.validate().is_err()
        {
            return Err(invalid());
        }
        self.retained_suffix
            .audit_selective_retained_lineage741(&self.predecessor, &self.retained_effects)
            .map_err(|_| invalid())?;
        let first = &self.retained_suffix.committed()[0].descriptor;
        if first.revision_effect_id != Some(self.predecessor.first_retained_effect)
            || first.idempotency_epoch != self.predecessor.first_retained_epoch
            || first.transaction_id != self.predecessor.first_retained_transaction
            || first.source_revision != self.predecessor.boundary_revision
            || self.retained_suffix.committed().iter().any(|entry| {
                entry.descriptor.revision_effect_id == Some(self.predecessor.predecessor_effect)
                    || entry.descriptor.physical_transition.is_none()
            })
        {
            return Err(invalid());
        }
        let mut cursor = self.predecessor.boundary_revision;
        for entry in self.retained_suffix.committed() {
            if entry.descriptor.source_revision != cursor
                || entry.descriptor.target_revision <= cursor
            {
                return Err(invalid());
            }
            cursor = entry.descriptor.target_revision;
        }
        if cursor != head.id() {
            return Err(invalid());
        }
        let boundary = kernel_durability::decode_revision_checkpoint_candidate740(
            &self.canonical_checkpoint,
            &self.semantic_registry,
        )
        .map_err(|_| invalid())?;
        let recoded = kernel_durability::encode_revision_checkpoint_candidate740(&boundary)
            .map_err(|_| invalid())?;
        if recoded != self.canonical_checkpoint
            || boundary.id() != self.predecessor.boundary_revision
            || boundary.semantic_context().schema.revision != self.predecessor.boundary_schema
            || replay_durable_revisions(&boundary, &self.retained_suffix, &self.semantic_registry)?
                != *head
        {
            return Err(invalid());
        }
        // A later full-replacement PREPARE can otherwise bypass the baseline
        // entirely. Admit the boundary Physical/B1 image on its own before
        // accepting the suffix replay, even if the suffix replaces all rows.
        let admitted_boundary = crate::DirectRelationSetRoot::recover_durable_images190(
            &boundary,
            &self.physical_artifact_specs,
            &self.physical_checkpoint.relations,
            &self.semantic_registry,
        )?;
        if b1_frontiers740(&admitted_boundary)? != self.boundary_b1_frontiers
            || admitted_boundary.durable_physical_images324()? != self.physical_checkpoint.relations
        {
            return Err(invalid());
        }
        let replayed = recover_committed_physical195(
            &boundary,
            &self.retained_suffix,
            &self.physical_artifact_specs,
            &self.physical_checkpoint,
            &self.semantic_registry,
            None,
        )?;
        replayed.certify_revision(head, &self.semantic_registry)?;
        if b1_frontiers740(&replayed)? != self.head_b1_frontiers
            || physical_image_commitment740(&replayed.durable_physical_images324()?)
                != self.head_physical_commitment
        {
            return Err(invalid());
        }
        Ok(())
    }
}

/// Builds the normal canonical checkpoint image at the mixed-retention cut
/// from the original authenticated historical source, and independently
/// decodes and replays that image without reading the original expired prefix.
/// Only the exact source-native Physical/B1 case is admitted. The proposal is
/// transient and cannot be substituted for an atomic sanitized publication.
pub fn certify_selective_boundary_checkpoint_candidate740(
    store: &mut kernel_durability::DurableRevisionStore,
    head: &kernel_revision::Revision,
    retention_epoch: u64,
) -> Result<SelectiveBoundaryCheckpointCandidate740, RuntimeRecoveryError> {
    let invalid = || RuntimeRecoveryError::BaseRevisionMismatch;
    let (partition, material, suffix) =
        store.issue_retained_suffix_replay_inputs737(head, retention_epoch)?;
    let predecessor = store.issue_selective_predecessor_receipt739(head, retention_epoch)?;
    store.certify_selective_predecessor_receipt739(head, retention_epoch, &predecessor)?;
    if predecessor.boundary_revision != partition.boundary_revision
        || predecessor.predecessor_effect != partition.predecessor_effect
        || predecessor.first_retained_effect != partition.first_retained_effect
        || suffix
            .committed()
            .iter()
            .any(|commit| commit.descriptor.physical_transition.is_none())
    {
        return Err(invalid());
    }
    let registry = material.semantic_registry();
    let boundary = replay_durable_revisions_until(
        material.checkpoint(),
        material.recovery_scan(),
        registry,
        partition.boundary_revision,
    )?;
    if replay_durable_revisions(material.checkpoint(), material.recovery_scan(), registry)? != *head
    {
        return Err(invalid());
    }
    let original_boundary =
        crate::runtime_impl::recover_cold_historical_physical_source721(&material, &boundary)?;
    let original_head =
        crate::runtime_impl::recover_cold_historical_physical_source721(&material, head)?;
    let physical_checkpoint = kernel_durability::DurablePhysicalCheckpointImage {
        revision: boundary.id(),
        schema_revision: boundary.semantic_context().schema.revision,
        relations: original_boundary.durable_physical_images324()?,
    };
    physical_checkpoint.validate().map_err(|_| invalid())?;
    let candidate = SelectiveBoundaryCheckpointCandidate740 {
        predecessor,
        canonical_checkpoint: kernel_durability::encode_revision_checkpoint_candidate740(&boundary)
            .map_err(|_| invalid())?,
        physical_checkpoint,
        retained_suffix: suffix,
        retained_effects: partition
            .retained_suffix
            .iter()
            .map(|id| {
                store
                    .revision_effect_record(*id)
                    .cloned()
                    .ok_or_else(invalid)
            })
            .collect::<Result<Vec<_>, _>>()?,
        physical_artifact_specs: material.physical_artifact_specs721().to_vec(),
        semantic_registry: registry.clone(),
        boundary_b1_frontiers: b1_frontiers740(&original_boundary)?,
        head_b1_frontiers: b1_frontiers740(&original_head)?,
        head_physical_commitment: physical_image_commitment740(
            &original_head.durable_physical_images324()?,
        ),
    };
    candidate.verify_independent_replay740(head)?;
    Ok(candidate)
}

/// Source-issues CPH1 historical sources normalized to the first retained
/// causal boundary. Reuses the exact native checkpoint/Physical/B1 740 proof,
/// then independently replays each resulting CPH1 without consulting expired
/// WAL generations. Not a published retention cut or an erasure certificate.
pub fn certify_boundary_normalized_retained_sources746(
    store: &mut kernel_durability::DurableRevisionStore,
    head: &kernel_revision::Revision,
    retention_epoch: u64,
) -> Result<
    std::collections::BTreeMap<kernel_change::RevisionEffectId, Vec<u8>>,
    RuntimeRecoveryError,
> {
    let invalid = || RuntimeRecoveryError::BaseRevisionMismatch;
    let certified =
        certify_selective_boundary_checkpoint_candidate740(store, head, retention_epoch)?;
    certified.verify_independent_replay740(head)?;
    let boundary = kernel_durability::decode_revision_checkpoint_candidate740(
        &certified.canonical_checkpoint,
        &certified.semantic_registry,
    )
    .map_err(|_| invalid())?;
    let candidates = store.issue_boundary_normalized_historical_sources746(
        head,
        retention_epoch,
        &boundary,
        &certified.physical_checkpoint,
    )?;
    if candidates.len() != certified.retained_effects.len() {
        return Err(invalid());
    }
    for (id, bytes) in &candidates {
        let material = store.certify_boundary_normalized_historical_material746(
            head,
            retention_epoch,
            &boundary,
            &certified.physical_checkpoint,
            *id,
            bytes,
        )?;
        if material.checkpoint() != &boundary
            || material.recovery_scan() != &certified.retained_suffix
            || material.exact_physical_checkpoint721() != Some(&certified.physical_checkpoint)
            || replay_durable_revisions(
                material.checkpoint(),
                material.recovery_scan(),
                material.semantic_registry(),
            )? != *head
        {
            return Err(invalid());
        }
        let physical =
            crate::runtime_impl::recover_cold_historical_physical_source721(&material, head)?;
        physical.certify_revision(head, material.semantic_registry())?;
        if b1_frontiers740(&physical)? != certified.head_b1_frontiers
            || physical_image_commitment740(&physical.durable_physical_images324()?)
                != certified.head_physical_commitment
        {
            return Err(invalid());
        }
    }
    Ok(candidates)
}

/// Read-only, source-issued nonidentity Bag Union 415/416 transport candidate.
/// This is deliberately NOT a selective-retention admission or publication:
/// the general R01/R04 ownership/Γ and historical output-sanitization gates
/// remain closed until this proof can be carried into the atomic writer.
pub fn certify_historical_bag_union_causal_candidate765(
    store: &mut kernel_durability::DurableRevisionStore,
    head: &kernel_revision::Revision,
    source_effect: kernel_change::RevisionEffectId,
) -> Result<kernel_durability::DurableCausalCheckpoint416, RuntimeRecoveryError> {
    let invalid = || RuntimeRecoveryError::BaseRevisionMismatch;
    let material = store
        .historical_epoch_material(source_effect)?
        .ok_or_else(invalid)?;
    if material.recovery_scan().durable_revision() != head.id()
        || material.checkpoint().id() != store.checkpoint_revision()?.id()
        || head.id() != store.durable_head()
        || material.semantic_registry() != store.semantic_registry()
    {
        return Err(invalid());
    }
    let archived = material
        .exact_physical_checkpoint721()
        .ok_or_else(invalid)?;
    if store.exact_physical_checkpoint188() != Some(archived) {
        return Err(invalid());
    }
    let old = store.causal_output_checkpoint416().ok_or_else(invalid)?;
    let source_root = crate::runtime_impl::recover_cold_historical_physical_source721(
        &material,
        material.checkpoint(),
    )?;
    let head_root =
        crate::runtime_impl::recover_cold_historical_physical_source721(&material, head)?;
    source_root.certify_revision(material.checkpoint(), material.semantic_registry())?;
    head_root.certify_revision(head, material.semantic_registry())?;
    let head_physical = kernel_durability::DurablePhysicalCheckpointImage {
        revision: head.id(),
        schema_revision: head.semantic_revision().schema,
        relations: head_root.durable_physical_images324()?,
    };
    let last = material
        .recovery_scan()
        .committed()
        .last()
        .ok_or_else(invalid)?;
    let terminal = last
        .descriptor
        .physical_transition
        .as_ref()
        .ok_or_else(invalid)?;
    if terminal.target_revision != head.id()
        || terminal.target_schema_revision != head.semantic_revision().schema
        || terminal.incremental
        || terminal.relations.as_slice() != head_physical.relations.as_slice()
    {
        return Err(invalid());
    }
    let source_reader = crate::runtime_impl::IssuedPhysicalCheckpoint372 {
        root: source_root,
        semantic_context: material.checkpoint().semantic_context().clone(),
    };
    let head_reader = crate::runtime_impl::IssuedPhysicalCheckpoint372 {
        root: head_root,
        semantic_context: head.semantic_context().clone(),
    };
    old.certify_native_rowfree_bag_union765(
        archived,
        &head_physical,
        store.materialization_specs(),
        material.checkpoint(),
        head,
        material.semantic_registry(),
        &source_reader,
        &head_reader,
    )
    .map_err(|_| invalid())
}

/// First published vertical slice of selective migration retention. All
/// boundary/head semantic, native Physical/B1 and retained WAL witnesses are
/// reissued from the original cold-restorable store before a single existing
/// generation publisher is invoked. Narrow pinned-Γ head-owned Set plans and
/// source-certified identity Bag Scan are supported, not historical stateful
/// output plans, foreign owners or arbitrary rewrites.
pub fn publish_selective_migration_retention748(
    store: &mut kernel_durability::DurableRevisionStore,
    head: &kernel_revision::Revision,
    retention_epoch: u64,
) -> Result<kernel_durability::DurableGenerationReceipt, RuntimeRecoveryError> {
    publish_selective_migration_retention_inner762(
        store,
        head,
        retention_epoch,
        #[cfg(feature = "test-crash697")]
        None,
    )
}

#[cfg(feature = "test-crash697")]
#[doc(hidden)]
pub fn test_publish_selective_migration_retention_crash762(
    store: &mut kernel_durability::DurableRevisionStore,
    head: &kernel_revision::Revision,
    retention_epoch: u64,
    point: u8,
    marker: &std::path::Path,
) -> Result<kernel_durability::DurableGenerationReceipt, RuntimeRecoveryError> {
    publish_selective_migration_retention_inner762(
        store,
        head,
        retention_epoch,
        Some((point, marker)),
    )
}

fn publish_selective_migration_retention_inner762(
    store: &mut kernel_durability::DurableRevisionStore,
    head: &kernel_revision::Revision,
    retention_epoch: u64,
    #[cfg(feature = "test-crash697")] crash: Option<(u8, &std::path::Path)>,
) -> Result<kernel_durability::DurableGenerationReceipt, RuntimeRecoveryError> {
    let invalid = || RuntimeRecoveryError::BaseRevisionMismatch;
    let candidate =
        certify_selective_boundary_checkpoint_candidate740(store, head, retention_epoch)?;
    candidate.verify_independent_replay740(head)?;
    let boundary = kernel_durability::decode_revision_checkpoint_candidate740(
        &candidate.canonical_checkpoint,
        &candidate.semantic_registry,
    )
    .map_err(|_| invalid())?;
    let normalized = certify_boundary_normalized_retained_sources746(store, head, retention_epoch)?;
    if normalized.len() != candidate.retained_effects.len() {
        return Err(invalid());
    }
    let capsule = store.issue_boundary_normalized_generation_capsule747(
        head,
        retention_epoch,
        &boundary,
        &candidate.physical_checkpoint,
    )?;
    store.certify_boundary_normalized_generation_capsule747(
        head,
        retention_epoch,
        &boundary,
        &candidate.physical_checkpoint,
        &capsule,
    )?;
    let (_, original, suffix) =
        store.issue_retained_suffix_replay_inputs737(head, retention_epoch)?;
    if suffix != candidate.retained_suffix {
        return Err(invalid());
    }
    let original_head =
        crate::runtime_impl::recover_cold_historical_physical_source721(&original, head)?;
    original_head.certify_revision(head, &candidate.semantic_registry)?;
    let identity_scans = store.materialization_specs().iter().any(|spec| {
        kernel_durability::DurableCausalCheckpoint416::b1_identity_scan_source761(
            &spec.query,
            original.checkpoint().semantic_context(),
        )
        .is_some()
            || kernel_durability::DurableCausalCheckpoint416::rowfree_bag_union_sources765(
                &spec.query,
                original.checkpoint().semantic_context(),
            )
            .is_some()
    });
    if b1_frontiers740(&original_head)? != candidate.head_b1_frontiers {
        return Err(invalid());
    }
    let head_relations = original_head.durable_physical_images324()?;
    if physical_image_commitment740(&head_relations) != candidate.head_physical_commitment {
        return Err(invalid());
    }
    let head_physical = kernel_durability::DurablePhysicalCheckpointImage {
        revision: head.id(),
        schema_revision: head.semantic_revision().schema,
        relations: head_relations,
    };
    if identity_scans {
        let original_source = crate::runtime_impl::recover_cold_historical_physical_source721(
            &original,
            original.checkpoint(),
        )?;
        let source_b1 = crate::runtime_impl::IssuedPhysicalCheckpoint372 {
            root: original_source,
            semantic_context: original.checkpoint().semantic_context().clone(),
        };
        let target_b1 = crate::runtime_impl::IssuedPhysicalCheckpoint372 {
            root: original_head,
            semantic_context: head.semantic_context().clone(),
        };
        #[cfg(feature = "test-crash697")]
        if let Some((point, marker)) = crash {
            return Ok(store.test_publish_verified_mixed_b1_source_crash762(
                head,
                retention_epoch,
                &boundary,
                &candidate.physical_checkpoint,
                &head_physical,
                &capsule,
                &source_b1,
                &target_b1,
                point,
                marker,
            )?);
        }
        Ok(store.publish_verified_mixed_retention_b1_source762(
            head,
            retention_epoch,
            &boundary,
            &candidate.physical_checkpoint,
            &head_physical,
            &capsule,
            &source_b1,
            &target_b1,
        )?)
    } else {
        #[cfg(feature = "test-crash697")]
        if let Some((point, marker)) = crash {
            return Ok(store.test_publish_verified_mixed_retention_crash749(
                head,
                retention_epoch,
                &boundary,
                &candidate.physical_checkpoint,
                &head_physical,
                &capsule,
                point,
                marker,
            )?);
        }
        Ok(store.publish_verified_mixed_retention748(
            head,
            retention_epoch,
            &boundary,
            &candidate.physical_checkpoint,
            &head_physical,
            &capsule,
        )?)
    }
}
