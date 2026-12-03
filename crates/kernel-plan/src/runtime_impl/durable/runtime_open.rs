fn rebuild_historical_native_cohorts1161(
    effects: &[RuntimeHistoryEffect],
    material: &kernel_durability::HistoricalEpochMaterial,
) -> Result<RebuiltRelationalCapsules, RuntimeRecoveryError> {
    let mut groups = BTreeMap::<RevisionId, Vec<(RevisionId,u128,Vec<kernel_durability::DurableRelationalCausalObservation>)>>::new();
    for effect in effects {
        let mut by_seal = BTreeMap::<[u8;32],Vec<_>>::new();
        for item in &effect.relational_causal_observations {
            let Some(receipt) = item.forest_cohort_receipt732.filter(|receipt| receipt.native_source1160.is_some()) else { continue; };
            if item.observed_revision > effect.source_revision { return Err(RuntimeRecoveryError::BaseRevisionMismatch); }
            by_seal.entry(receipt.group_commitment).or_default().push(item.clone());
        }
        for (_,mut group) in by_seal {
            group.sort_by_key(|item| item.forest_cohort_receipt732.unwrap().root_index);
            groups.entry(group[0].observed_revision).or_default().push((effect.target_revision,effect.effect_id,group));
        }
    }
    let Some(&terminal) = groups.last_key_value().map(|(revision,_)| revision) else { return Ok(Vec::new()); };
    let full_images = material.recovery_scan().committed().iter()
        .filter(|committed| committed.descriptor.target_revision <= terminal && committed.descriptor.physical_transition.as_ref().is_some_and(|image| !image.incremental))
        .map(|committed| committed.descriptor.target_revision).collect::<BTreeSet<_>>();
    let mut logical = BTreeMap::new();
    crate::recovery::replay_archived_revisions1109(material,terminal,|revision| {
        if groups.contains_key(&revision.id()) || full_images.contains(&revision.id()) { logical.insert(revision.id(),revision.clone()); }
        Ok(())
    })?;
    if groups.keys().chain(full_images.iter()).any(|revision| !logical.contains_key(revision)) { return Err(RuntimeRecoveryError::BaseRevisionMismatch); }
    let mut result = Vec::new();
    crate::recovery::recover_historical_physical_observed727(material,terminal,&logical,|physical| {
        let Some(groups) = groups.remove(&physical.revision()) else { return Ok(()) };
        let source = logical.get(&physical.revision()).ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
        for (target,effect,group) in groups {
            let seal = group[0].forest_cohort_receipt732.and_then(|receipt| receipt.native_source1160).ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
            for (observation,capsule) in reconstruct_native_cohort_group1161(physical,source.schema_binding(),&group,material.semantic_registry(),seal)? {
                result.push((target,effect,observation,capsule));
            }
        }
        Ok(())
    })?;
    if !groups.is_empty() { return Err(RuntimeRecoveryError::BaseRevisionMismatch); }
    Ok(result)
}

fn reconstruct_retained_relation_supports682(
    index: &mut RuntimeRetainedEpochIndex,
    material: &kernel_durability::HistoricalEpochMaterial,
) -> Result<(), RuntimeRecoveryError> {
    let revisions = index.relation_supports.iter()
        .flat_map(|(_,timeline)|timeline.iter1568(index.lineage_floor).map(|(r,_)|r))
        .collect::<BTreeSet<_>>();
    let mut sources = BTreeMap::new();
    if let Some(&terminal) = revisions.last() {
        crate::recovery::replay_archived_revisions1109(
            material, terminal, |source| {
                if revisions.contains(&source.id()) {
                    let previous = sources.insert(
                        source.id(), RuntimeRevisionBundle::relation_base_witnesses(
                            source, material.semantic_registry(),
                        )?,
                    );
                    if previous.is_some() {
                        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
                    }
                }
                Ok(())
            },
        )?;
    }
    if sources.len() != revisions.len() {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    let mut replacements = kernel_persistent::PersistentOrdMap::default();
    for (&relation, timeline) in &index.relation_supports {
        let mut issued = kernel_persistent::PersistentOrdMap::default();
        for (revision,_) in timeline.iter1568(index.lineage_floor){
            let witness = sources.get(&revision)
                .and_then(|source| source.get(&relation))
                .ok_or(PhysicalExecutionError::MissingRuntimeRelationBinding(relation))?;
            issued.insert(revision, witness.support_witness());
        }
        replacements.insert(relation, issued);
    }

    // Source-native migration provenance has an independently authenticated
    // Physical/B1 issuer. Other historical programs retain their existing
    // compact Γ projection: they do not claim a source-issued exact B1 frontier.
    let mut exact_cuts = BTreeMap::<RevisionId, BTreeSet<SemanticId>>::new();
    for committed in material.recovery_scan().committed() {
        let descriptor = &committed.descriptor;
        let Some(image) = &descriptor.physical_transition else { continue };
        if image.incremental || !revisions.contains(&descriptor.source_revision) {
            continue;
        }
        if image.source_issued_query722 {
            // Query publication verifies the complete source relation root,
            // including relations that are read but not rewritten.
            let source = sources.get(&descriptor.source_revision)
                .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
            exact_cuts.entry(descriptor.source_revision).or_default()
                .extend(source.keys().copied());
        }
        for witness in &image.row_local_preimages718 {
            if witness.source_revision != descriptor.source_revision
                || witness.source_next_occurrence_slot719.is_none()
            {
                return Err(RuntimeRecoveryError::BaseRevisionMismatch);
            }
            exact_cuts.entry(witness.source_revision).or_default()
                .insert(witness.source_relation);
        }
    }
    exact_cuts.retain(|revision, relations| {
        relations.retain(|relation| index.relation_supports.get(relation)
            .is_some_and(|timeline|timeline.get1568(*revision,index.lineage_floor).is_some()));
        !relations.is_empty()
    });
    if let Some((&terminal, _)) = exact_cuts.last_key_value() {
        let full_images = material.recovery_scan().committed().iter()
            .filter(|committed| committed.descriptor.target_revision <= terminal
                && committed.descriptor.physical_transition.as_ref()
                    .is_some_and(|image| !image.incremental))
            .map(|committed| committed.descriptor.target_revision)
            .collect::<BTreeSet<_>>();
        let mut logical = BTreeMap::new();
        crate::recovery::replay_archived_revisions1109(
            material, terminal, |revision| {
                if exact_cuts.contains_key(&revision.id()) || full_images.contains(&revision.id()) {
                    logical.insert(revision.id(), revision.clone());
                }
                Ok(())
            },
        )?;
        if exact_cuts.keys().any(|revision| !logical.contains_key(revision))
            || full_images.iter().any(|revision| !logical.contains_key(revision))
        {
            return Err(RuntimeRecoveryError::BaseRevisionMismatch);
        }
        let mut observed = BTreeSet::new();
        crate::recovery::recover_historical_physical_observed727(
            material, terminal, &logical, |physical| {
                let Some(relations) = exact_cuts.get(&physical.revision()) else { return Ok(()) };
                for &relation in relations {
                    let physical_base = physical.relation(relation)
                        .ok_or(PhysicalExecutionError::MissingRuntimeRelationBinding(relation))?;
                    let recovered = physical_base.occurrence().support_witness();
                    let semantic = replacements.get(&relation)
                        .and_then(|timeline| timeline.get(&physical.revision()))
                        .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
                    let old = kernel_query::SourceGammaSupportImage662::issue(semantic)
                        .map_err(PhysicalExecutionError::from)?;
                    let exact = kernel_query::SourceGammaSupportImage662::issue(&recovered)
                        .map_err(PhysicalExecutionError::from)?;
                    if old.revision != exact.revision
                        || old.relation != exact.relation
                        || old.schema_revision != exact.schema_revision
                        || old.environment_revision != exact.environment_revision
                    {
                        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
                    }
                    match (&old.support, &exact.support) {
                        (kernel_query::SourceGammaSupportKind662::Current { classes: a, .. },
                         kernel_query::SourceGammaSupportKind662::Current { classes: b, .. })
                            if a.len() == b.len() && a.iter().zip(b).all(
                                |((key_a, handles_a), (key_b, handles_b))|
                                    key_a == key_b && handles_a.len() == handles_b.len()
                            ) => {},
                        _ => return Err(RuntimeRecoveryError::BaseRevisionMismatch),
                    }
                    let timeline = replacements.get(&relation)
                        .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
                    let mut issued = timeline.clone();
                    issued.insert(physical.revision(), recovered);
                    replacements.insert(relation, issued);
                    observed.insert((physical.revision(), relation));
                }
                Ok(())
            },
        )?;
        if exact_cuts.iter().any(|(&revision, relations)| relations.iter()
            .any(|&relation| !observed.contains(&(revision, relation))))
        {
            return Err(RuntimeRecoveryError::BaseRevisionMismatch);
        }
    }
    index.relation_supports=replacements.iter().map(|(&relation,view)|(relation,RuntimeSupportTimeline1568::from_explicit1568(view.clone(),index.lineage_floor))).collect();
    Ok(())
}

fn source_authenticated_graph_complement696(
    forward: &kernel_durability::DurableModelDelta,
    complement: &kernel_durability::DurableModelDelta,
    source: kernel_model::ModelNonRelationView<'_>,
) -> bool {
    forward.complement_from_nonrelation(source) == *complement
}

/// Independently certifies both endpoints of one historical non-relation graph
/// transition. A source-derived inverse alone does not prove that the WAL
/// forward delta describes the actual replayed target, and an absent inverse
/// is admissible only for a genuinely empty graph transition.
fn certify_historical_graph_transition728(
    source: kernel_model::ModelNonRelationView<'_>,
    target: kernel_model::ModelNonRelationView<'_>,
    forward: &kernel_durability::DurableModelDelta,
    complement: Option<&kernel_durability::DurableModelDelta>,
) -> bool {
    let canonical_forward = kernel_durability::DurableModelDelta::between_nonrelation(source, target);
    if canonical_forward != *forward {
        return false;
    }
    match complement {
        Some(complement) => {
            source_authenticated_graph_complement696(forward, complement, source)
                && kernel_durability::DurableModelDelta::between_nonrelation(target, source)
                    == *complement
        }
        None => forward.is_empty(),
    }
}

#[cfg(test)]
#[test]
fn cont728_exact_historical_graph_transition_requires_both_endpoints_and_full_inverse() {
    let kind = kernel_types::SemanticId::new(72801);
    let field = kernel_types::SemanticId::new(72802);
    let parent = kernel_types::EntityId::new(72803);
    let previous = kernel_types::EntityId::new(72804);
    let replacement = kernel_types::EntityId::new(72805);
    let mut source = kernel_model::DatabaseState::default();
    source.model.carriers.entry(kind).or_default().insert(previous);
    source.model.fields.insert((field, previous), Value::I64(9));
    source.lifecycle.entities.insert(parent);
    source.lifecycle.entities.insert(previous);
    source.lifecycle.roots.insert(parent);
    source.lifecycle.insert_keeps_alive(parent, previous);
    let mut target = source.clone();
    target.model.carriers.get_mut(&kind).unwrap().remove(&previous);
    target.model.carriers.get_mut(&kind).unwrap().insert(replacement);
    target.model.fields.remove(&(field, previous));
    target.model.fields.insert((field, replacement), Value::I64(12));
    target.lifecycle.entities.remove(&previous);
    target.lifecycle.entities.insert(replacement);
    target.lifecycle.remove_keeps_alive(parent, previous);
    target.lifecycle.insert_keeps_alive(parent, replacement);
    let forward = kernel_durability::DurableModelDelta::between_nonrelation(
        source.non_relation_view(), target.non_relation_view(),
    );
    let inverse = forward.complement_from_nonrelation(source.non_relation_view());
    assert!(!forward.carriers.is_empty());
    assert!(!forward.fields.is_empty());
    assert!(!forward.lifecycle_keeps_alive.is_empty());
    assert!(!forward.lifecycle_entities_removed.is_empty());
    assert!(certify_historical_graph_transition728(
        source.non_relation_view(), target.non_relation_view(), &forward, Some(&inverse),
    ));
    assert!(!certify_historical_graph_transition728(
        source.non_relation_view(), target.non_relation_view(), &forward, None,
    ));
    let mut forged_forward = forward.clone();
    forged_forward.fields[0].value = Some(Value::I64(999));
    assert!(!certify_historical_graph_transition728(
        source.non_relation_view(), target.non_relation_view(), &forged_forward, Some(&inverse),
    ));
    let mut forged_inverse = inverse.clone();
    forged_inverse.fields[0].value = Some(Value::I64(999));
    assert!(!certify_historical_graph_transition728(
        source.non_relation_view(), target.non_relation_view(), &forward, Some(&forged_inverse),
    ));
    let no_change = kernel_durability::DurableModelDelta::default();
    assert!(certify_historical_graph_transition728(
        source.non_relation_view(), source.non_relation_view(), &no_change, None,
    ));
    assert!(!certify_historical_graph_transition728(
        source.non_relation_view(), target.non_relation_view(), &no_change, None,
    ));
}

#[cfg(test)]
#[test]
fn cont696_rejects_structurally_symmetric_but_unissued_model_complement() {
    let entity = kernel_types::EntityId::new(696);
    let field = kernel_types::SemanticId::new(696);
    let mut source = kernel_model::DatabaseState::default();
    source.model.fields.insert((field, entity), Value::I64(1));
    let mut target = source.clone();
    target.model.fields.insert((field, entity), Value::I64(2));
    let forward = kernel_durability::DurableModelDelta::between_nonrelation(
        source.non_relation_view(), target.non_relation_view(),
    );
    let reverse = forward.complement_from_nonrelation(source.non_relation_view());
    assert!(source_authenticated_graph_complement696(
        &forward, &reverse, source.non_relation_view(),
    ));
    let mut forged = reverse;
    forged.fields[0].value = Some(Value::I64(3));
    assert_ne!(forged.fields[0].value, forward.fields[0].value);
    assert!(!source_authenticated_graph_complement696(
        &forward, &forged, source.non_relation_view(),
    ));
}

/// Rebuilds each retained schema epoch using the exact cold-open causal
/// chronology, then proves that the archived CPH1 source covers every B1
/// support demanded by that reconstruction. The live pinned index alone is
/// insufficient: its temporal keys can differ from the rebuilt cold index.
pub(crate) fn recover_cold_historical_physical_source721(
    material: &kernel_durability::HistoricalEpochMaterial,
    source: &kernel_revision::Revision,
) -> Result<Arc<crate::DirectRelationSetRoot>, DurabilityError> {
    let baseline = material.exact_physical_checkpoint721().ok_or(DurabilityError::Protocol {
        offset: 0, reason: "historical physical source has no exact archived checkpoint image",
    })?;
    if baseline.revision != material.checkpoint().id()
        || baseline.schema_revision != material.checkpoint().semantic_context().schema.revision
    {
        return Err(DurabilityError::Protocol {
            offset: 0, reason: "historical physical baseline differs from archived checkpoint",
        });
    }
    let prefix = material.recovery_scan()
        .committed_prefix_through721(source.id())
        .ok_or(DurabilityError::Protocol {
            offset: 0, reason: "historical physical source has no complete WAL prefix",
        })?;
    let physical = crate::recovery::recover_committed_physical195(
        material.checkpoint(), &prefix, material.physical_artifact_specs721(),
        baseline, material.semantic_registry(), None,
    ).map_err(|_| DurabilityError::Protocol {
        offset: 0, reason: "historical physical source cannot replay archived native transitions",
    })?;
    if physical.revision() != source.id()
        || physical.semantic_context() != source.semantic_context()
        || physical.certify_revision(source, material.semantic_registry()).is_err()
    {
        return Err(DurabilityError::Protocol {
            offset: 0, reason: "historical physical source disagrees with cold semantic replay",
        });
    }
    Ok(physical)
}

/// Resolve a schema epoch's source through its contiguous archived generations.
/// The earliest checkpoint and canonical descriptors are the only replay basis;
/// every seam is independently checked against the later Physical/B1 checkpoint.
fn retained_epoch_source1109(
    store:&mut DurableRevisionStore,effect:kernel_change::RevisionEffectId,floor:RevisionId,
)->Result<kernel_durability::HistoricalEpochMaterial,DurabilityError>{
    let anchors=store.historical_epoch_anchors().clone();
    retained_epoch_source_from_pin1435(&anchors,&mut |id|store.historical_epoch_material(id),effect,floor)
}

fn retained_epoch_source_from_pin1435(
    anchors:&kernel_persistent::PersistentOrdMap<kernel_change::RevisionEffectId,kernel_durability::HistoricalEpochAnchor>,
    read:&mut impl FnMut(kernel_change::RevisionEffectId)->Result<Option<kernel_durability::HistoricalEpochMaterial>,DurabilityError>,
    effect: kernel_change::RevisionEffectId,
    floor: RevisionId,
) -> Result<kernel_durability::HistoricalEpochMaterial, DurabilityError> {
    let invalid = || DurabilityError::Protocol { offset: 0,
        reason: "retained schema epoch lacks a contiguous certified archival source" };
    let mut material = read(effect)?.ok_or_else(invalid)?;
    while material.checkpoint().id() > floor {
        let seam = material.checkpoint().id();
        let generation = material.generation();
        let mut candidates = anchors.values().filter(|anchor|
            anchor.generation < generation && anchor.source_revision < seam)
            .map(|anchor| (anchor.generation, anchor.effect_id)).collect::<Vec<_>>();
        candidates.sort_unstable_by(|a,b| b.0.cmp(&a.0));
        let mut predecessor = None;
        for (_, id) in candidates {
            let Some(candidate) = read(id)? else { continue; };
            if candidate.checkpoint().id() < seam && candidate.recovery_scan().durable_revision() == seam {
                predecessor = Some(candidate); break;
            }
        }
        let prior = predecessor.ok_or_else(invalid)?;
        let replayed = crate::recovery::replay_archived_revisions1109(&prior, seam, |_| Ok(())).map_err(|_| invalid())?;
        if replayed.semantic_context() != material.checkpoint().semantic_context()
            || replayed.state().clone_non_relation_state() != material.checkpoint().state().clone_non_relation_state() {
            return Err(invalid());
        }
        let physical = recover_cold_historical_physical_source721(&prior, &replayed)?;
        physical.certify_revision(material.checkpoint(), material.semantic_registry()).map_err(|_| invalid())?;
        let baseline = material.exact_physical_checkpoint721().ok_or_else(invalid)?;
        let successor = crate::DirectRelationSetRoot::recover_durable_images190(
            material.checkpoint(), material.physical_artifact_specs721(), &baseline.relations,
            material.semantic_registry(),
        ).map_err(|_| invalid())?;
        for (&relation, leaf) in physical.relation_roots() {
            let next = successor.relation(relation).ok_or_else(invalid)?;
            if leaf.occurrence().next_occurrence_slot() != next.occurrence().next_occurrence_slot()
                || !leaf.occurrence().iter_occurrence_handles_in_logical_order()
                    .eq(next.occurrence().iter_occurrence_handles_in_logical_order()) {
                return Err(invalid());
            }
        }
        material = prior.append_contiguous1109(material)?;
    }
    Ok(material)
}

/// A complete lockstep comparison, including the three end markers. No
/// trusted result count, collection, or temporary owned value is needed.
fn exact_archived_query_fifo1696<'a>(
    mut rows: impl Iterator<Item = &'a kernel_query::Row>,
    mut expected: impl Iterator<Item = kernel_types::StableRowHandle>,
    mut actual: impl Iterator<Item = kernel_types::StableRowHandle>,
    mut raw: impl FnMut(kernel_types::StableRowHandle, &[kernel_model::Value]) -> bool,
) -> bool {
    loop {
        match (rows.next(), expected.next(), actual.next()) {
            (None, None, None) => return true,
            (Some(row), Some(h), Some(physical)) if h == physical && raw(physical, row) => {}
            _ => return false,
        }
    }
}

#[test]
fn cont1696_archived_query_uses_exact_borrowed_fifo() {
    use kernel_model::Value;
    let rows = [vec![Value::I64(4)], vec![Value::I64(9)]];
    let ids = [kernel_types::StableRowHandle { slot: 2, generation: 1 },
        kernel_types::StableRowHandle { slot: 1, generation: 0 }];
    let raw = |h, row: &[Value]| {
        ids.iter().position(|&id| id == h).is_some_and(|i| rows[i].as_slice() == row)
    };
    assert!(exact_archived_query_fifo1696(rows.iter(), ids.into_iter(), ids.into_iter(), raw));
    assert!(!exact_archived_query_fifo1696(rows.iter(), ids.into_iter(), ids.into_iter().rev(), raw));
    assert!(!exact_archived_query_fifo1696(rows.iter().rev(), ids.into_iter(), ids.into_iter(), raw));
    assert!(!exact_archived_query_fifo1696(rows.iter().take(1), ids.into_iter(), ids.into_iter(), raw));
    assert!(!exact_archived_query_fifo1696(rows.iter(), ids.into_iter().take(1), ids.into_iter(), raw));
    assert!(!exact_archived_query_fifo1696(rows.iter(), ids.into_iter(), ids.into_iter().take(1), raw));
    // Detection must not read the raw callback on a forged handle.
    assert!(!exact_archived_query_fifo1696(rows.iter(), ids.into_iter(), ids.into_iter().rev(), |_,_|panic!("raw called before B1 equality")));
}

#[cfg(test)]
fn certify_cold_retained_relation_sources686(
    store: &mut DurableRevisionStore,
    registry: &kernel_semantics::SemanticRegistry,
    expected_observations: Option<&RuntimeHistoricalDerivedIndex>,
) -> Result<(), DurabilityError> {
    let records = store
        .revision_transition_records_back_to(store.causal_coverage_root(), store.durable_head())?
        .ok_or(DurabilityError::Protocol {
            offset: 0,
            reason: "historical CPH1 proof has no complete causal chronology",
        })?;
    let anchors=store.historical_epoch_anchors().clone();
    certify_cold_retained_relation_from_pin1435(records,&anchors,registry,expected_observations,|id|store.historical_epoch_material(id))
}

fn certify_cold_retained_relation_from_pin1435(
    records:Vec<Arc<kernel_durability::DurableRevisionEffectRecord>>,
    anchors:&kernel_persistent::PersistentOrdMap<kernel_change::RevisionEffectId,kernel_durability::HistoricalEpochAnchor>,
    registry:&kernel_semantics::SemanticRegistry,
    expected_observations:Option<&RuntimeHistoricalDerivedIndex>,
    mut read:impl FnMut(kernel_change::RevisionEffectId)->Result<Option<kernel_durability::HistoricalEpochMaterial>,DurabilityError>,
)->Result<(),DurabilityError>{
    let effects = records
        .iter()
        .map(|record| RuntimeHistoryEffect::from_durable(record))
        .collect::<Vec<_>>();
    let mut segment_end = effects.len();
    let mut checked = 0usize;
    for (position, record) in records.iter().enumerate().rev() {
        if !matches!(&record.intent, DurableTransactionIntent::SchemaMigration { .. }) {
            continue;
        }
        let floor = records[position + 1..segment_end].last()
            .map_or(record.source_revision, |edge| edge.source_revision);
        let material = retained_epoch_source_from_pin1435(anchors,&mut read,record.id,floor)?;
        let mut graph_transitions = BTreeMap::new();
        for transition in &records[position + 1..segment_end] {
            if let DurableRevisionChange::MixedRevision {
                model_delta,
                model_complement,
                ..
            } = &transition.change
            {
                if graph_transitions
                    .insert(transition.source_revision,
                        (transition.target_revision, model_delta, model_complement.as_deref()))
                    .is_some()
                {
                    return Err(DurabilityError::Protocol {
                        offset: 0,
                        reason: "historical graph replay has duplicate source model revisions",
                    });
                }
            }
        }
        let mut validated = BTreeSet::new();
        let mut prior: Option<(RevisionId, kernel_model::ModelNonRelationState)> = None;
        let source = crate::recovery::replay_archived_revisions1109(
            &material, record.source_revision,
            |revision| {
                if let Some((prior_revision, prior_model)) = prior.take() {
                    if let Some((target_revision, forward, complement)) =
                        graph_transitions.get(&prior_revision)
                    {
                        if *target_revision != revision.id()
                            || !certify_historical_graph_transition728(
                                prior_model.view(), revision.non_relation_view(),
                                forward, *complement,
                            )
                        {
                            return Err(RuntimeRecoveryError::BaseRevisionMismatch);
                        }
                        validated.insert(prior_revision);
                    }
                }
                prior = Some((revision.id(), revision.state().clone_non_relation_state()));
                Ok(())
            },
        )
        .map_err(|_| DurabilityError::Protocol {
            offset: 0,
            reason: "historical CPH1 graph transition or complement disagrees with both endpoints",
        })?;
        if validated.len() != graph_transitions.len() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "historical graph replay omitted a model source revision",
            });
        }
        if records[position + 1..segment_end].iter().any(|edge| {
            edge.atomic_group1213.is_some()
                && edge.intent.client_guard_digest().is_some_and(
                    kernel_durability::ClientIntentGuardDigest::is_atomic_group_guarded1219)
        }) {
            // Replay the original native WAL rather than just the logical
            // relation effects: this reissues the exact private prefixes,
            // typed live-reference checks and causal capsules of the group.
            let invalid = || DurabilityError::Protocol { offset: 0,
                reason: "historical guarded group lacks exact native prefix replay" };
            let replayed = replay_archived_native_head789(&material, record.source_revision)
                .map_err(|_| invalid())?;
            if replayed.rowless_revision().semantic_context() != source.semantic_context()
                || replayed.rowless_revision().clone_non_relation_state() != source.state().clone_non_relation_state()
                || replayed.physical.certify_revision(&source, registry).is_err() {
                return Err(invalid());
            }
            // Bind the independently replayed occurrence identities/frontier
            // to the archived Physical source, not merely its visible rows.
            let archived = recover_cold_historical_physical_source721(&material, &source)?;
            if replayed.physical.relation_count() != archived.relation_count()
                || archived.relation_roots().iter().any(|(&id, leaf)| {
                    replayed.physical.relation(id).is_none_or(|next|
                        leaf.occurrence().next_occurrence_slot() != next.occurrence().next_occurrence_slot()
                        || !leaf.occurrence().iter_occurrence_handles_in_logical_order()
                            .eq(next.occurrence().iter_occurrence_handles_in_logical_order()))
                }) { return Err(invalid()); }
        }
        // Use the very same single-cut archive as the durable gate. A merged
        // earlier history used for graph observations cannot change admission.
        if matches!(&record.intent, DurableTransactionIntent::SchemaMigration { program, .. }
            if !program.field_rewrites().is_empty() && program.relation_rewrites().is_empty()) {
            let field_material = read(record.id)?.ok_or(
                DurabilityError::Protocol { offset: 0, reason: "field cut lacks retained archive" })?;
            if let Some(transport) = field_material.archived_field_permutation1225(record) {
            let invalid = || DurabilityError::Protocol { offset: 0,
                reason: "historical field permutation disagrees with exact archived endpoints" };
            let target = crate::recovery::replay_archived_revisions1109(
                &field_material, record.target_revision, |_| Ok(())).map_err(|_| invalid())?;
            if source.semantic_context() != transport.source()
                || target.semantic_context() != transport.target()
                || transport.transport_non_relation_state(&source.state().clone_non_relation_state())
                    .map_err(|_| invalid())? != target.state().clone_non_relation_state()
            { return Err(invalid()); }
            let old = recover_cold_historical_physical_source721(&field_material, &source)?;
            let new = recover_cold_historical_physical_source721(&field_material, &target)?;
            if old.relation_count() != new.relation_count()
                || old.relation_roots().iter().any(|(&id, leaf)| {
                    new.relation(id).is_none_or(|next|
                        leaf.occurrence().next_occurrence_slot() != next.occurrence().next_occurrence_slot()
                        || !leaf.occurrence().iter_occurrence_handles_in_logical_order()
                            .eq(next.occurrence().iter_occurrence_handles_in_logical_order())
                        || leaf.occurrence().iter_occurrence_handles_in_logical_order()
                            .any(|handle| leaf.row(handle) != next.row(handle)))
                }) { return Err(invalid()); }
        }
        }
        let bases = RuntimeRevisionBundle::relation_base_witnesses(&source, registry)
            .map_err(|_| DurabilityError::Protocol {
                offset: 0,
                reason: "historical CPH1 cannot issue exact relation bases",
            })?;
        for committed in material.recovery_scan().committed().iter().filter(|committed|
            committed.descriptor.revision_effect_id == Some(record.id)
                && committed.descriptor.target_revision == record.target_revision
        ) {
            let Some(image) = &committed.descriptor.physical_transition else {
                continue;
            };
            let query_source722 = image.source_issued_query722 && matches!(&record.intent,
                DurableTransactionIntent::SchemaMigration {
                    program, migration_complement, ..
                } if migration_complement.allows_native_forward_archive1042()
                    && program.relation_rewrites().iter().any(|rewrite| matches!(rewrite,
                        kernel_transport::MigrationRelationRewrite::Query(_)))
            );
            let historical_physical721 = if image.row_local_preimages718.is_empty()
                && !query_source722
            {
                None
            } else {
                Some(recover_cold_historical_physical_source721(&material, &source)?)
            };
            if query_source722 {
                let physical = historical_physical721.as_ref().ok_or(
                    DurabilityError::Protocol { offset: 0,
                        reason: "Query historical source lacks archived Physical/B1" })?;
                for (&relation, old_base) in &bases {
                    let recovered = physical.relation(relation).ok_or(
                        DurabilityError::Protocol { offset: 0,
                            reason: "Query historical Physical omits a source relation" })?;
                    // Cold replay independently owns semantic source rows and
                    // the Physical/B1 root. Compare the three already-issued
                    // streams in lockstep. Neither a whole row clone nor a
                    // FIFO handle roster is scratch or part of the proof.
                    let source_rows = source.state().model.relations
                        .get_shared(&relation).into_iter().flat_map(|rows| rows.iter());
                    let issued_handles = old_base.iter_occurrence_handles_in_logical_order();
                    let physical_handles = recovered.occurrence().iter_occurrence_handles_in_logical_order();
                    if !exact_archived_query_fifo1696(source_rows, issued_handles, physical_handles,
                        |handle, row| recovered.matches_raw_row1060(handle, row))
                    {
                        return Err(DurabilityError::Protocol { offset: 0,
                            reason: "Query historical source occurrences differ from archived Physical" });
                    }
                }
                let DurableTransactionIntent::SchemaMigration { program, .. } = &record.intent
                else { unreachable!() };
                let transport = program.verify(source.semantic_context(), registry)
                    .map_err(|_| DurabilityError::Protocol { offset: 0,
                        reason: "Query historical program cannot verify against archived source" })?;
                crate::DirectRelationSetRoot::recover_source_native_migration393(
                    physical, record.target_revision, program.target(), &[],
                    &image.relations, registry, &transport,
                ).map_err(|_| DurabilityError::Protocol { offset: 0,
                    reason: "Query historical physical target differs from source query replay" })?;
            }
            for witness in &image.row_local_preimages718 {
                let frontier = usize::try_from(witness.source_next_occurrence_slot719
                    .ok_or(DurabilityError::Protocol { offset: 0,
                        reason: "historical RowLocal lacks source B1 frontier",
                    })?).map_err(|_| DurabilityError::Protocol { offset: 0,
                        reason: "historical RowLocal frontier cannot address a B1 slot",
                    })?;
                let old_base = bases.get(&witness.source_relation).ok_or(
                    DurabilityError::Protocol { offset: 0,
                        reason: "historical RowLocal source relation is missing",
                    },
                )?;
                let handles = old_base.occurrence_handles_in_logical_order();
                let old_rows = source.state().model.relations
                    .get_shared(&witness.source_relation)
                    .into_iter().flat_map(|rows| rows.iter()).cloned().collect::<Vec<_>>();
                if witness.source_revision != source.id()
                    || handles.len() != old_rows.len()
                    || witness.old_occurrences.len() != old_rows.len()
                    || handles.iter().zip(&old_rows).any(|(handle, row)|
                        witness.old_occurrences.get(*handle) != Some(row))
                {
                    return Err(DurabilityError::Protocol { offset: 0,
                        reason: "historical RowLocal raw/handle lineage differs from cold source replay",
                    });
                }
                let verify_b1 = |raw: &[Vec<Value>], issued_handles: &[kernel_types::StableRowHandle]| {
                    kernel_query::RelationBaseWitness::build_with_occurrence_frontier719(
                        source.id(), witness.source_relation, raw, issued_handles,
                        frontier, old_base.result_type().clone(), source.semantic_context(),
                        registry, Some(old_base.schema_binding()),
                    )
                };
                let witnessed_rows = handles.iter().map(|handle| witness.old_occurrences.get(*handle)
                    .expect("verified source preimage").clone()).collect::<Vec<_>>();
                let witnessed_handles = handles.clone();
                let issued_b1 = verify_b1(&witnessed_rows, &witnessed_handles)
                    .map_err(|_| DurabilityError::Protocol { offset: 0,
                        reason: "historical RowLocal WAL preimage cannot reconstruct B1",
                    })?;
                let replayed_b1 = verify_b1(&old_rows, &handles)
                    .map_err(|_| DurabilityError::Protocol { offset: 0,
                        reason: "historical RowLocal cold source cannot reconstruct B1",
                    })?;
                if issued_b1 != replayed_b1 {
                    return Err(DurabilityError::Protocol { offset: 0,
                        reason: "historical RowLocal B1 differs from cold source replay",
                    });
                }
                let root = historical_physical721.as_ref().ok_or(DurabilityError::Protocol {
                    offset: 0, reason: "historical RowLocal lacks original Physical source root",
                })?;
                let recovered = root.relation(witness.source_relation).ok_or(DurabilityError::Protocol {
                    offset: 0, reason: "historical RowLocal lacks original Physical source relation",
                })?;
                let admitted = root.pin_relation_epoch307(witness.source_relation)
                    .and_then(|pin| pin.admitted_b1_source330())
                    .map_err(|_| DurabilityError::Protocol {
                        offset: 0, reason: "historical RowLocal has no root-admitted B1 epoch",
                    })?;
                if admitted != issued_b1
                    || witness.old_occurrences.iter().any(|(handle, raw)|
                        recovered.physical_id(*handle).is_none()
                            || recovered.row(*handle).as_ref() != Some(raw))
                {
                    return Err(DurabilityError::Protocol { offset: 0,
                        reason: "historical RowLocal Physical/B1 disagrees with archived WAL preimage",
                    });
                }
            }
        }
        let mut epoch = RuntimeRetainedEpochIndex::rebuild_from_boundary(
            record.source_revision, &source.state().model, &bases,
            &effects[position + 1..segment_end], &records[position + 1..segment_end],
            source.semantic_context(), registry,
            rebuild_historical_native_cohorts1161(&effects[position + 1..segment_end], &material).map_err(|_| DurabilityError::Protocol { offset: 0, reason: "historical CPH1 cannot certify native cohort B1" })?,
        ).map_err(|_| DurabilityError::Protocol {
            offset: 0,
            reason: "historical CPH1 cannot rebuild the cold causal index",
        })?;
        let floor = material.checkpoint().id();
        if epoch.relation_supports.iter().any(|(_, timeline)|
            timeline.iter1568(epoch.lineage_floor).any(|(revision,_)|revision<floor))
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "historical CPH1 starts after a required cold B1 support revision",
            });
        }
        reconstruct_retained_relation_supports682(&mut epoch, &material).map_err(|_| DurabilityError::Protocol {
            offset: 0,
            reason: "historical CPH1 cannot reproduce the cold B1 support identity",
        })?;
        if let Some(pinned) = expected_observations {
            let pinned_epoch = pinned.retained_schema_epochs.get(&record.source_revision)
                .ok_or(DurabilityError::Protocol {
                    offset: 0,
                    reason: "cold observation proof misses the source migration epoch",
                })?;
            if pinned_epoch.source_nonrelation != source.state().clone_non_relation_state() {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "cold historical source model fields differ from the pinned epoch",
                });
            }
            if !pinned_epoch.index.certifies_rebuilt_observations691(&epoch, registry) {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "cold reconstruction differs in typed observational continuation",
                });
            }
        }
        segment_end = position;
        checked += 1;
    }
    if checked != anchors.len() {
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: "historical CPH1 source proof omitted a retained migration",
        });
    }
    Ok(())
}

fn restore_retained_gamma_from_durable661<R>(
    root: &mut RuntimeRevisionBundle<R>,
    durability: &mut DurableRevisionStore,
    registry: &kernel_semantics::SemanticRegistry,
    preserve_replayed: bool,
    rebuild_current: impl FnOnce(&mut RuntimeRevisionBundle<R>, &[RuntimeHistoryEffect], &[Arc<DurableRevisionEffectRecord>], &kernel_semantics::SemanticRegistry) -> Result<(), PhysicalExecutionError>,
) -> Result<(), RuntimeRecoveryError> {
        if preserve_replayed && root.historical.retained_schema_epochs.len()
        == durability.historical_epoch_anchors().len()
        && root.historical.retained_schema_epochs.iter().all(|(&source_revision, epoch)| {
            durability.historical_epoch_anchors().get(&kernel_change::RevisionEffectId(epoch.effect_id))
                .is_some_and(|anchor| anchor.source_revision == source_revision)
        })
    {
        return Ok(());
    }
    let causal_floor = durability.causal_coverage_root();
        let durable_head = durability.durable_head();
        let lineage = durability.revision_transition_records_back_to(causal_floor, durable_head)?;
        if !durability.historical_epoch_anchors().is_empty() && lineage.is_none() {
            return Err(RuntimeRecoveryError::BaseRevisionMismatch);
        }
        if let Some(records) = lineage {
            let effects = records
                .iter()
                .map(|record| RuntimeHistoryEffect::from_durable(record))
                .collect::<Vec<_>>();
            rebuild_current(root, &effects, &records, registry)?;

            // `effects` is newest-first. The retained epoch between two schema
            // boundaries is already an exact contiguous slice of that chain.
            // Reuse it rather than materializing each effect a second time.
            let mut segment_end = effects.len();
            for (index, record) in records.iter().enumerate().rev() {
                let DurableTransactionIntent::SchemaMigration { program, .. } = &record.intent
                else {
                    continue;
                };
                let floor = records[index + 1..segment_end].last()
                    .map_or(record.source_revision, |edge| edge.source_revision);
                let material = retained_epoch_source1109(durability, record.id, floor)?;
                let source = if let Some(source) =
                    durability.historical_revision_from_realization(record.id)?
                {
                    source
                } else {
                    crate::recovery::replay_archived_revisions1109(&material, record.source_revision, |_| Ok(()))?
                };
                if source.id() != record.source_revision {
                    return Err(RuntimeRecoveryError::BaseRevisionMismatch);
                }
                let relation_bases =
                    RuntimeRevisionBundle::relation_base_witnesses(&source, registry)?;
                let mut epoch_index = RuntimeRetainedEpochIndex::rebuild_from_boundary(
                    record.source_revision,
                    &source.state().model,
                    &relation_bases,
                    &effects[index + 1..segment_end],
                    &records[index + 1..segment_end],
                    source.semantic_context(),
                    registry,
                    rebuild_historical_native_cohorts1161(&effects[index + 1..segment_end], &material)?,
                )?;
                reconstruct_retained_relation_supports682(&mut epoch_index, &material)?;
                root.historical.retained_schema_epochs.insert(
                    record.source_revision,
                    Arc::new(RuntimeRetainedSchemaEpoch {
                        effect_id: record.id.0,
                        source_revision: record.source_revision,
                        target_revision: record.target_revision,
                        source_context: source.schema_binding().pinned_context(),
                        source_nonrelation: source.state().clone_non_relation_state(),
                        program: program.clone(),
                        index: epoch_index,
                    }),
                );
                segment_end = index;
            }
        }
    if root.historical.retained_schema_epochs.len() != durability.historical_epoch_anchors().len() {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    Ok(())
}

#[cfg(test)]
impl DurableRuntime<kernel_revision::RowlessRevisionCandidate> {
    pub(crate) fn cont682_certify_replayed_historical_supports(&self) -> Result<bool, RuntimeRecoveryError> {
        let mut store = self.durability.lock().map_err(|_| RuntimeRecoveryError::BaseRevisionMismatch)?;
        let snapshot = self.cell.snapshot().map_err(|_| RuntimeRecoveryError::BaseRevisionMismatch)?;
        for (_, epoch) in &snapshot.root().historical.retained_schema_epochs {
            let material = retained_epoch_source1109(&mut store, kernel_change::RevisionEffectId(epoch.effect_id),
                epoch.index.lineage_floor.unwrap_or(epoch.source_revision))?;
            let mut reconstructed = epoch.index.clone();
            reconstruct_retained_relation_supports682(&mut reconstructed, &material)?;
            if reconstructed.relation_supports != epoch.index.relation_supports {
                return Ok(false);
            }
            for (&relation, timeline) in &epoch.index.relation_supports {
                for (revision,witness) in timeline.iter1568(epoch.index.lineage_floor){
                    let prefix = crate::recovery::replay_archived_revisions1109(&material, revision, |_| Ok(()))?;
                    let exact = RuntimeRevisionBundle::relation_base_witnesses(
                        &prefix, material.semantic_registry(),
                    )?.get(&relation).ok_or(
                        PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
                    )?.support_witness();
                    if exact != *witness {
                        return Ok(false);
                    }
                }
            }
        }
        Ok(true)
    }
}

/// One shared durable genesis checkpoint issuer. Both the full and the rowless
/// runtime constructors use this store protocol; neither routes into the other
/// runtime owner. The returned store is not a published runtime authority.
fn create_genesis_store401(
    root: &mut RuntimeRevisionBundle,
    path: impl AsRef<std::path::Path>,
    registry: &kernel_semantics::SemanticRegistry,
    storage: &RuntimeStorageOptions,
) -> Result<DurableRevisionStore, DurabilityError> {
    root.historical =
        RuntimeHistoricalDerivedIndex::from_current(root.revision.id(), &root.physical.relation_roots());
    let materialization_specs = root.durable_materialization_specs();
    let physical_artifact_specs = root.durable_physical_artifact_specs();
    let artifact_cores =
        root.durable_artifact_cores()
            .map_err(|_| DurabilityError::Protocol {
                offset: 0,
                reason: "failed to derive durable artifact core",
            })?;
    let durability = match storage.backend {
        RuntimeDurabilityBackend::SingleFile =>
            DurableRevisionStore::create_single_file_with_encryption_and_materializations_physical_artifacts_and_cores(
                path,
                &storage.encryption,
                root.revision(),
                &materialization_specs,
                &physical_artifact_specs,
                &artifact_cores,
                registry,
            )?,
        RuntimeDurabilityBackend::Directory => {
            if storage.encryption.algorithm().is_some() {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "directory storage encryption is not implemented",
                });
            }
            DurableRevisionStore::create_with_materializations_physical_artifacts_and_cores(
                path,
                root.revision(),
                &materialization_specs,
                &physical_artifact_specs,
                &artifact_cores,
                registry,
            )?
        }
    };
    let mut durability = durability;
    let initial_physical = root.durable_physical_checkpoint188().map_err(|_| {
        DurabilityError::Protocol {
            offset: 0,
            reason: "initial direct physical checkpoint cannot be encoded",
        }
    })?;
    durability.rotate_checkpoint_with_exact_physical188(
        root.revision(), &materialization_specs, &physical_artifact_specs,
        &artifact_cores, &initial_physical,
    )?;
    Ok(durability)
}


impl DurableRuntime {
    fn canonical_durable_relation_mutations(
        mutations: &[RevisionRelationMutation<'_>],
    ) -> Result<Vec<DurableRelationMutation>, PhysicalExecutionError> {
        let mut seen = BTreeSet::new();
        let mut durable = Vec::with_capacity(mutations.len());
        for mutation in mutations {
            if !seen.insert(mutation.relation) {
                return Err(PhysicalExecutionError::DuplicateRelationMutation(
                    mutation.relation,
                ));
            }
            durable.push(DurableRelationMutation {
                relation: mutation.relation,
                inserted: mutation.delta.inserted.clone(),
                removed: mutation.delta.removed.clone(),
                object_field_writes: mutation.object_field_writes.to_vec(),
                authorization: mutation.authorization,
            });
        }
        durable.sort_by_key(|mutation| mutation.relation);
        Ok(durable)
    }

    fn canonical_durable_relation_rewrites<I>(
        rewrites: &[RevisionRelationRewrite<'_, I>],
    ) -> Result<
        (
            Vec<DurableRelationMutation>,
            Vec<DurableRelationRewriteIntent>,
        ),
        PhysicalExecutionError,
    > {
        let mut seen = BTreeSet::new();
        let mut mutations = Vec::with_capacity(rewrites.len());
        let mut intents = Vec::with_capacity(rewrites.len());
        for rewrite in rewrites {
            if !seen.insert(rewrite.relation) {
                return Err(PhysicalExecutionError::DuplicateRelationMutation(
                    rewrite.relation,
                ));
            }
            mutations.push(DurableRelationMutation {
                relation: rewrite.relation,
                inserted: rewrite.rewrite.delta().inserted.clone(),
                removed: rewrite.rewrite.delta().removed.clone(),
                object_field_writes: Vec::new(),
                authorization: kernel_durability::DurableRelationAuthorization::default(),
            });
            intents.push(DurableRelationRewriteIntent {
                relation: rewrite.relation,
                rewrite_spec: rewrite.rewrite.rewrite().spec().0,
                law_set: rewrite.rewrite.rewrite().law_set().0,
            });
        }
        mutations.sort_by_key(|mutation| mutation.relation);
        intents.sort_by_key(|intent| intent.relation);
        Ok((mutations, intents))
    }

    fn derive_relation_target(
        &self,
        source: &kernel_revision::Revision,
        target_revision: RevisionId,
        mutations: &[RevisionRelationMutation<'_>],
    ) -> Result<DerivedRelationEndpoint, DurableRuntimeCommitError> {
        let snapshot = self.cell.snapshot()?;
        if snapshot.revision() != source {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
        let artifact = snapshot
            .derive_relation_transition_artifact(target_revision, mutations, &self.registry)
            .map_err(|error| match error {
                RuntimeRevisionDerivationError::Runtime(error) => {
                    DurableRuntimeCommitError::from(error)
                }
                RuntimeRevisionDerivationError::Revision(error) => {
                    DurableRuntimeCommitError::Recovery(RuntimeRecoveryError::Revision(error))
                }
            })?;
        Ok(artifact)
    }

    pub fn create_volatile(
        root: RuntimeRevisionBundle,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, DurabilityError> {
        Self::create_volatile_with_revision_publication_notifier(
            root,
            registry,
            Arc::new(InProcessRevisionPublicationNotifier::default()),
        )
    }

    pub fn create_volatile_with_revision_publication_notifier(
        mut root: RuntimeRevisionBundle,
        registry: &kernel_semantics::SemanticRegistry,
        revision_publication: Arc<dyn RuntimeRevisionPublicationNotifier>,
    ) -> Result<Self, DurabilityError> {
        root.historical =
            RuntimeHistoricalDerivedIndex::from_current(root.revision.id(), &root.physical.relation_roots());
        let materialization_specs = root.durable_materialization_specs();
        let physical_artifact_specs = root.durable_physical_artifact_specs();
        let artifact_cores =
            root.durable_artifact_cores()
                .map_err(|_| DurabilityError::Protocol {
                    offset: 0,
                    reason: "failed to derive volatile artifact core",
                })?;
        let authority = DurableRevisionStore::create_volatile_with_materializations_physical_artifacts_and_cores(
            root.revision(),
            &materialization_specs,
            &physical_artifact_specs,
            &artifact_cores,
            registry,
        )?;
        Ok(Self {
            cell: RuntimeRevisionCell::new(root),
            durability: Arc::new(DurableAdmission1090::new(authority)),
            registry: registry.clone(),
            revision_publication,
            schema_bridge_cache: Mutex::new(CurrentSchemaBridgeCache::default()),
            rowless_births: Mutex::new(None),
            rowless_deferred_authority589: None,
            strict_serving_authority1023: None,
        })
    }

    /// Promotes the process-local authority into a verified single-file store.
    /// All I/O and reopen verification complete before the owner swap; once
    /// `staged` exists, replacing the single persistence owner is infallible
    /// and performs no I/O or semantic publication.
    pub fn promote_volatile_to_single_file(
        &self,
        path: impl AsRef<std::path::Path>,
        encryption: &kernel_durability::StorageEncryption,
    ) -> Result<(), DurabilityError> {
        let mut authority = self
            .durability
            .lock()
            .map_err(|_| DurabilityError::Poisoned)?;
        if !authority.is_volatile() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "runtime persistence authority is already durable",
            });
        }
        let snapshot = self
            .cell
            .snapshot()
            .map_err(|_| DurabilityError::Protocol {
                offset: 0,
                reason: "runtime snapshot unavailable during persistence promotion",
            })?;
        if authority.durable_head() != snapshot.revision().id() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "volatile persistence authority is not aligned with runtime head",
            });
        }
        let mut staged =
            authority.repersist_volatile_to_single_file(snapshot.revision(), path, encryption)?;
        let physical = snapshot.durable_physical_checkpoint188().map_err(|_| {
            DurabilityError::Protocol { offset: 0, reason: "promoted direct physical baseline unavailable" }
        })?;
        staged.rotate_checkpoint_with_exact_physical188(
            snapshot.revision(), &snapshot.durable_materialization_specs(),
            &snapshot.durable_physical_artifact_specs(), &snapshot.durable_artifact_cores()
                .map_err(|_| DurabilityError::Protocol { offset: 0, reason: "promoted artifact cores unavailable" })?,
            &physical,
        )?;
        if staged.durable_head() != snapshot.revision().id() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "promoted persistence authority changed runtime revision",
            });
        }
        *authority = staged;
        Ok(())
    }

    /// Retires the current recoverable physical owner while retaining the same
    /// live semantic/runtime lineage in volatile form.
    pub fn demote_durable_to_volatile(&self) -> Result<(), DurabilityError> {
        let snapshot = self
            .cell
            .snapshot()
            .map_err(|_| DurabilityError::Protocol {
                offset: 0,
                reason: "runtime snapshot unavailable during persistence demotion",
            })?;
        let mut authority = self
            .durability
            .lock()
            .map_err(|_| DurabilityError::Poisoned)?;
        if authority.is_volatile() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "runtime persistence authority is already volatile",
            });
        }
        if authority.durable_head() != snapshot.revision().id() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "durable persistence authority is not aligned with runtime head",
            });
        }
        authority.demote_to_volatile()
    }

    /// Writes a quiescent, self-contained single-file backup from the exact
    /// runtime authority cut. This is representation-only: no semantic
    /// revision is published and the live owner is not replaced.
    ///
    /// External freshness is intentionally fail-closed here: duplicating a
    /// live freshness authority would create two stores claiming the same
    /// monotonic trust cut. Disaster-recovery rebind requires a separate
    /// authority-transfer operation.
    pub fn backup_to_single_file(
        &self,
        path: impl AsRef<std::path::Path>,
        encryption: &kernel_durability::StorageEncryption,
    ) -> Result<RevisionId, DurabilityError> {
        let snapshot = self
            .cell
            .snapshot()
            .map_err(|_| DurabilityError::Protocol {
                offset: 0,
                reason: "runtime snapshot unavailable during backup",
            })?;
        let mut authority = self
            .durability
            .lock()
            .map_err(|_| DurabilityError::Poisoned)?;
        if authority.durable_head() != snapshot.revision().id() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "persistence authority is not aligned with runtime head",
            });
        }
        let physical = snapshot.durable_physical_checkpoint188().map_err(|_| {
            DurabilityError::Protocol {
                offset: 0,
                reason: "backup source has no exact direct physical image",
            }
        })?;
        let image = authority.canonical_persistence_image(snapshot.revision())?
            .with_exact_physical_checkpoint189(&physical)?;
        let staged = DurableRevisionStore::stage_single_file_from_persistence_image(
            path, encryption, &image,
        )?;
        Ok(staged.durable_head())
    }

    /// Creates a second independently live single-file database from the current semantic/history
    /// cut. Retry/prepared/replication/freshness authority is not copied; the target store bootstraps
    /// fresh operational roots before the file is reopened through the ordinary recovery path.
    pub fn fork_to_single_file(
        &self,
        path: impl AsRef<std::path::Path>,
        encryption: &kernel_durability::StorageEncryption,
    ) -> Result<Self, RuntimeRecoveryError> {
        let snapshot = self
            .cell
            .snapshot()
            .map_err(|_| DurabilityError::Protocol {
                offset: 0,
                reason: "runtime snapshot unavailable during live fork",
            })?;
        let mut authority = self
            .durability
            .lock()
            .map_err(|_| DurabilityError::Poisoned)?;
        if authority.durable_head() != snapshot.revision().id() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "persistence authority is not aligned with runtime head",
            }
            .into());
        }
        snapshot.physical_direct_root().certify_revision(
            snapshot.revision(), authority.semantic_registry(),
        )?;
        let physical = snapshot.durable_physical_checkpoint188()?;
        let image = authority.fork_persistence_image(snapshot.revision())?
            .with_exact_fork_birth_physical843(&physical)?;
        let staged = DurableRevisionStore::stage_single_file_from_fork_image(
            path.as_ref(),
            encryption,
            &image,
        )?;
        if staged.durable_head() != snapshot.revision().id() {
            return Err(RuntimeRecoveryError::DurableHeadMismatch);
        }
        drop(staged);
        drop(authority);

        let storage = RuntimeStorageOptions::new(RuntimeDurabilityBackend::SingleFile)
            .with_encryption(encryption.clone());
        let fork = Self::open_with_storage_options(path, &storage)?;
        if fork.snapshot()?.revision().id() != snapshot.revision().id() {
            return Err(RuntimeRecoveryError::DurableHeadMismatch);
        }
        Ok(fork)
    }

    /// Publishes a fork only when the original directory publisher and the
    /// original authenticated replication journal jointly issue its parent.
    /// The caller supplies trust roots and a pinned Physical issuer, never a
    /// claimed root, revision or signature. A missing first-issued source fails
    /// closed; the ordinary unbound fork API remains separately available.
    pub fn fork_to_single_file_with_authenticated_parent846(
        &self,
        path: impl AsRef<std::path::Path>,
        encryption: &kernel_durability::StorageEncryption,
        issuer: &dyn kernel_durability::SourceIssuedCheckpointLineage457,
        trust: &kernel_auth::TrustRootSet,
        origin: kernel_durability::ReplicaId,
        branch: kernel_durability::ReplicationBranchId,
    ) -> Result<Self, RuntimeRecoveryError> {
        let snapshot = self.cell.snapshot().map_err(|_| DurabilityError::Protocol {
            offset: 0,
            reason: "authenticated fork cannot pin the current runtime root",
        })?;
        let mut source = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        if source.requires_recovery() || source.durable_head() != snapshot.revision().id() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "authenticated fork source is not the durable runtime head",
            }.into());
        }
        snapshot.physical_direct_root().certify_revision(
            snapshot.revision(), source.semantic_registry(),
        )?;
        let physical = snapshot.durable_physical_checkpoint188()?;
        let image = source.fork_persistence_image_with_parent845(
            snapshot.revision(), issuer, trust, origin, branch,
        )?.ok_or(DurabilityError::Protocol {
            offset: 0,
            reason: "authenticated fork requires original signed and published source generation",
        })?.with_exact_fork_birth_physical843(&physical)?;
        let expected = image.authenticated_parent845().cloned().ok_or(
            DurabilityError::Protocol {
                offset: 0,
                reason: "authenticated fork image has no source-born parent",
            },
        )?;
        let path = path.as_ref();
        let staged = DurableRevisionStore::stage_single_file_from_fork_image(
            path, encryption, &image,
        )?;
        if staged.published_fork_parent845() != Some(&expected)
            || staged.exact_physical_checkpoint188() != Some(&physical)
            || !source.verify_fork_child_parent845(&staged, issuer, trust)?
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "authenticated fork lost original parent or Physical birth proof",
            }.into());
        }
        drop(staged);
        // The target was published by the original atomic first-visibility
        // protocol. Check actual bytes in two independent cold opens, not just
        // the in-memory staged image. The parent remains pinned until both end.
        for _ in 0..2 {
            let (child, scan) = DurableRevisionStore::open_single_file_with_encryption(
                path, encryption,
            )?;
            if scan.durable_revision() != snapshot.revision().id()
                || child.published_fork_parent845() != Some(&expected)
                || child.exact_physical_checkpoint188() != Some(&physical)
                || !source.verify_fork_child_parent845(&child, issuer, trust)?
            {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "authenticated fork cold replay lacks exact parent or Physical proof",
                }.into());
            }
        }
        drop(source);
        let storage = RuntimeStorageOptions::new(RuntimeDurabilityBackend::SingleFile)
            .with_encryption(encryption.clone());
        let fork = Self::open_with_storage_options(path, &storage)?;
        if fork.snapshot()?.revision().id() != snapshot.revision().id() {
            return Err(RuntimeRecoveryError::DurableHeadMismatch);
        }
        Ok(fork)
    }

    /// Creates a second independently live single-file database whose first recoverable target
    /// generation is already bound to a newly bootstrapped external-freshness root. The source
    /// freshness authority, when present, is neither copied nor rebound.
    pub fn fork_to_single_file_with_external_freshness(
        &self,
        path: impl AsRef<std::path::Path>,
        encryption: &kernel_durability::StorageEncryption,
        target_config: kernel_durability::ExternalFreshnessConfig,
        authority: Box<dyn kernel_durability::ExternalFreshnessAuthority>,
    ) -> Result<Self, RuntimeRecoveryError> {
        let snapshot = self
            .cell
            .snapshot()
            .map_err(|_| DurabilityError::Protocol {
                offset: 0,
                reason: "runtime snapshot unavailable during live fork",
            })?;
        let mut source = self
            .durability
            .lock()
            .map_err(|_| DurabilityError::Poisoned)?;
        if source.durable_head() != snapshot.revision().id() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "persistence authority is not aligned with runtime head",
            }
            .into());
        }
        snapshot.physical_direct_root().certify_revision(
            snapshot.revision(), source.semantic_registry(),
        )?;
        let physical = snapshot.durable_physical_checkpoint188()?;
        let image = source.fork_persistence_image(snapshot.revision())?
            .with_exact_fork_birth_physical843(&physical)?;
        let (staged, scan) =
            DurableRevisionStore::stage_single_file_from_fork_image_with_external_freshness_bootstrap(
                path.as_ref(),
                encryption,
                &image,
                target_config,
                authority,
            )?;
        if staged.durable_head() != snapshot.revision().id() {
            return Err(RuntimeRecoveryError::DurableHeadMismatch);
        }
        drop(source);

        Self::recover_opened_durability(
            staged,
            &scan,
            PhysicalRecoveryPolicy::default(),
            Arc::new(InProcessRevisionPublicationNotifier::default()),
            RecoveryGammaCompiler::Persisted,
        )
        .map(|(runtime, _)| runtime)
    }

    pub fn verify_single_file_backup(
        path: impl AsRef<std::path::Path>,
        encryption: &kernel_durability::StorageEncryption,
    ) -> Result<RevisionId, DurabilityError> {
        DurableRevisionStore::verify_exact_physical_backup189(path, encryption)
    }

    pub fn restore_single_file_backup(
        backup_path: impl AsRef<std::path::Path>,
        backup_encryption: &kernel_durability::StorageEncryption,
        target_path: impl AsRef<std::path::Path>,
        target_encryption: &kernel_durability::StorageEncryption,
    ) -> Result<RevisionId, DurabilityError> {
        DurableRevisionStore::verify_exact_physical_backup189(
            backup_path.as_ref(), backup_encryption,
        )?;
        let restored = DurableRevisionStore::restore_single_file_backup(
            backup_path,
            backup_encryption,
            target_path,
            target_encryption,
        )?;
        Ok(restored.durable_head())
    }

    #[must_use]
    pub fn is_volatile_persistence(&self) -> bool {
        self.durability
            .lock()
            .is_ok_and(|authority| authority.is_volatile())
    }

    pub fn create(
        root: RuntimeRevisionBundle,
        path: impl AsRef<std::path::Path>,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, DurabilityError> {
        Self::create_with_backend(root, path, registry, RuntimeDurabilityBackend::Directory)
    }

    pub fn create_with_backend(
        root: RuntimeRevisionBundle,
        path: impl AsRef<std::path::Path>,
        registry: &kernel_semantics::SemanticRegistry,
        backend: RuntimeDurabilityBackend,
    ) -> Result<Self, DurabilityError> {
        Self::create_with_backend_and_revision_publication_notifier(
            root,
            path,
            registry,
            backend,
            Arc::new(InProcessRevisionPublicationNotifier::default()),
        )
    }

    pub fn create_with_storage_options(
        root: RuntimeRevisionBundle,
        path: impl AsRef<std::path::Path>,
        registry: &kernel_semantics::SemanticRegistry,
        storage: &RuntimeStorageOptions,
    ) -> Result<Self, DurabilityError> {
        Self::create_with_storage_options_and_revision_publication_notifier(
            root,
            path,
            registry,
            storage,
            Arc::new(InProcessRevisionPublicationNotifier::default()),
        )
    }

    pub fn create_with_revision_publication_notifier(
        root: RuntimeRevisionBundle,
        path: impl AsRef<std::path::Path>,
        registry: &kernel_semantics::SemanticRegistry,
        revision_publication: Arc<dyn RuntimeRevisionPublicationNotifier>,
    ) -> Result<Self, DurabilityError> {
        Self::create_with_backend_and_revision_publication_notifier(
            root,
            path,
            registry,
            RuntimeDurabilityBackend::Directory,
            revision_publication,
        )
    }

    pub fn create_with_backend_and_revision_publication_notifier(
        root: RuntimeRevisionBundle,
        path: impl AsRef<std::path::Path>,
        registry: &kernel_semantics::SemanticRegistry,
        backend: RuntimeDurabilityBackend,
        revision_publication: Arc<dyn RuntimeRevisionPublicationNotifier>,
    ) -> Result<Self, DurabilityError> {
        Self::create_with_storage_options_and_revision_publication_notifier(
            root,
            path,
            registry,
            &RuntimeStorageOptions::new(backend),
            revision_publication,
        )
    }

    /// Issues a single independently bound durable genesis/checkpoint from a
    /// mutable full bootstrap. The caller retains exclusive ownership and
    /// chooses whether the published runtime will be full or rowless.
    pub fn create_with_storage_options_and_revision_publication_notifier(
        mut root: RuntimeRevisionBundle,
        path: impl AsRef<std::path::Path>,
        registry: &kernel_semantics::SemanticRegistry,
        storage: &RuntimeStorageOptions,
        revision_publication: Arc<dyn RuntimeRevisionPublicationNotifier>,
    ) -> Result<Self, DurabilityError> {
        let durability = create_genesis_store401(&mut root, path, registry, storage)?;
        Ok(Self {
            cell: RuntimeRevisionCell::new(root),
            durability: Arc::new(DurableAdmission1090::new(durability)),
            registry: registry.clone(),
            revision_publication,
            schema_bridge_cache: Mutex::new(CurrentSchemaBridgeCache::default()),
            rowless_births: Mutex::new(None),
            rowless_deferred_authority589: None,
            strict_serving_authority1023: None,
        })
    }

    pub fn open(path: impl AsRef<std::path::Path>) -> Result<Self, RuntimeRecoveryError> {
        Self::open_with_backend(path, RuntimeDurabilityBackend::Directory)
    }

    /// Recovers the exact canonical materialization specs from durable storage,
    /// then recompiles the supported I64 Γ/AntiJoin pair against the recovered
    /// semantic context. No runtime pointer, physical row ID, or compiled plan
    /// is deserialized. All unsupported materializations use normal compilation.
    /// This is an explicit R&D opt-in; default reopen semantics are unchanged.
    pub fn open_with_exact_i64_gamma_compiler_v1(
        path: impl AsRef<std::path::Path>,
    ) -> Result<Self, RuntimeRecoveryError> {
        Self::open_with_backend_and_gamma_compiler(
            path, RuntimeDurabilityBackend::Directory, RecoveryGammaCompiler::ExactI64V1,
        )
    }

    pub fn open_with_backend_and_gamma_compiler(
        path: impl AsRef<std::path::Path>,
        backend: RuntimeDurabilityBackend,
        gamma_compiler: RecoveryGammaCompiler,
    ) -> Result<Self, RuntimeRecoveryError> {
        Self::open_with_storage_options_and_gamma_compiler(
            path, &RuntimeStorageOptions::new(backend), gamma_compiler,
        )
    }

    /// Source-bound recovery with an explicitly versioned semantic compiler.
    /// The same I/O and encryption policy used by ordinary recovery applies.
    pub fn open_with_storage_options_and_gamma_compiler(
        path: impl AsRef<std::path::Path>,
        storage: &RuntimeStorageOptions,
        gamma_compiler: RecoveryGammaCompiler,
    ) -> Result<Self, RuntimeRecoveryError> {
        Self::recover_with_storage_options_and_gamma_compiler(
            path, storage, PhysicalRecoveryPolicy::default(),
            Arc::new(InProcessRevisionPublicationNotifier::default()), gamma_compiler,
        )
        .map(|(runtime, _)| runtime)
    }

    pub fn open_with_backend(
        path: impl AsRef<std::path::Path>,
        backend: RuntimeDurabilityBackend,
    ) -> Result<Self, RuntimeRecoveryError> {
        Self::open_with_storage_options_recovery_policy_and_revision_publication_notifier(
            path,
            &RuntimeStorageOptions::new(backend),
            PhysicalRecoveryPolicy::default(),
            Arc::new(InProcessRevisionPublicationNotifier::default()),
        )
        .map(|(runtime, _)| runtime)
    }

    pub fn open_with_storage_options(
        path: impl AsRef<std::path::Path>,
        storage: &RuntimeStorageOptions,
    ) -> Result<Self, RuntimeRecoveryError> {
        Self::open_with_storage_options_recovery_policy_and_revision_publication_notifier(
            path,
            storage,
            PhysicalRecoveryPolicy::default(),
            Arc::new(InProcessRevisionPublicationNotifier::default()),
        )
        .map(|(runtime, _)| runtime)
    }

    pub fn open_with_revision_publication_notifier(
        directory: impl AsRef<std::path::Path>,
        revision_publication: Arc<dyn RuntimeRevisionPublicationNotifier>,
    ) -> Result<Self, RuntimeRecoveryError> {
        Self::open_with_recovery_policy_and_revision_publication_notifier(
            directory,
            PhysicalRecoveryPolicy::default(),
            revision_publication,
        )
        .map(|(runtime, _)| runtime)
    }

    pub fn open_with_recovery_policy(
        directory: impl AsRef<std::path::Path>,
        physical_recovery_policy: PhysicalRecoveryPolicy,
    ) -> Result<(Self, PhysicalRecoveryReport), RuntimeRecoveryError> {
        Self::open_with_recovery_policy_and_revision_publication_notifier(
            directory,
            physical_recovery_policy,
            Arc::new(InProcessRevisionPublicationNotifier::default()),
        )
    }

    pub fn open_with_recovery_policy_and_revision_publication_notifier(
        path: impl AsRef<std::path::Path>,
        physical_recovery_policy: PhysicalRecoveryPolicy,
        revision_publication: Arc<dyn RuntimeRevisionPublicationNotifier>,
    ) -> Result<(Self, PhysicalRecoveryReport), RuntimeRecoveryError> {
        Self::open_with_backend_recovery_policy_and_revision_publication_notifier(
            path,
            RuntimeDurabilityBackend::Directory,
            physical_recovery_policy,
            revision_publication,
        )
    }

    pub fn open_with_backend_recovery_policy_and_revision_publication_notifier(
        path: impl AsRef<std::path::Path>,
        backend: RuntimeDurabilityBackend,
        physical_recovery_policy: PhysicalRecoveryPolicy,
        revision_publication: Arc<dyn RuntimeRevisionPublicationNotifier>,
    ) -> Result<(Self, PhysicalRecoveryReport), RuntimeRecoveryError> {
        Self::open_with_storage_options_recovery_policy_and_revision_publication_notifier(
            path,
            &RuntimeStorageOptions::new(backend),
            physical_recovery_policy,
            revision_publication,
        )
    }

    pub fn open_with_storage_options_recovery_policy_and_revision_publication_notifier(
        path: impl AsRef<std::path::Path>,
        storage: &RuntimeStorageOptions,
        physical_recovery_policy: PhysicalRecoveryPolicy,
        revision_publication: Arc<dyn RuntimeRevisionPublicationNotifier>,
    ) -> Result<(Self, PhysicalRecoveryReport), RuntimeRecoveryError> {
        Self::recover_with_storage_options_and_gamma_compiler(
            path, storage, physical_recovery_policy, revision_publication,
            RecoveryGammaCompiler::Persisted,
        )
    }

    #[allow(
        clippy::too_many_lines,
        reason = "Keep the complete operator or protocol case analysis together."
    )]
    fn recover_with_storage_options_and_gamma_compiler(
        path: impl AsRef<std::path::Path>,
        storage: &RuntimeStorageOptions,
        physical_recovery_policy: PhysicalRecoveryPolicy,
        revision_publication: Arc<dyn RuntimeRevisionPublicationNotifier>,
        gamma_compiler: RecoveryGammaCompiler,
    ) -> Result<(Self, PhysicalRecoveryReport), RuntimeRecoveryError> {
        let rnd82_t0 = std::time::Instant::now();
        let (durability, scan) = match storage.backend {
            RuntimeDurabilityBackend::SingleFile => {
                DurableRevisionStore::open_single_file_with_encryption(path, &storage.encryption)?
            }
            RuntimeDurabilityBackend::Directory => {
                if storage.encryption.algorithm().is_some() {
                    return Err(RuntimeRecoveryError::Durability(
                        DurabilityError::Protocol {
                            offset: 0,
                            reason: "directory storage encryption is not implemented",
                        },
                    ));
                }
                DurableRevisionStore::require_unmanaged_plan_open1022(path.as_ref())?;
                DurableRevisionStore::open(path)?
            }
        };
        if std::env::var_os("CFMD_RND82_STAGE").is_some() {
            eprintln!("RND82_STAGE|durability_open_ms={:.3}", rnd82_t0.elapsed().as_secs_f64()*1000.0);
        }
        Self::recover_opened_durability(
            durability,
            &scan,
            physical_recovery_policy,
            revision_publication,
            gamma_compiler,
        )
    }

    pub fn open_single_file_with_external_freshness_and_encryption(
        path: impl AsRef<std::path::Path>,
        config: kernel_durability::ExternalFreshnessConfig,
        authority: Box<dyn kernel_durability::ExternalFreshnessAuthority>,
        encryption: &kernel_durability::StorageEncryption,
    ) -> Result<Self, RuntimeRecoveryError> {
        Self::open_single_file_with_external_freshness_and_encryption_and_revision_publication_notifier(
            path,
            config,
            authority,
            encryption,
            Arc::new(InProcessRevisionPublicationNotifier::default()),
        )
    }

    pub fn open_single_file_with_external_freshness_and_encryption_and_revision_publication_notifier(
        path: impl AsRef<std::path::Path>,
        config: kernel_durability::ExternalFreshnessConfig,
        authority: Box<dyn kernel_durability::ExternalFreshnessAuthority>,
        encryption: &kernel_durability::StorageEncryption,
        revision_publication: Arc<dyn RuntimeRevisionPublicationNotifier>,
    ) -> Result<Self, RuntimeRecoveryError> {
        let (durability, scan) =
            DurableRevisionStore::open_single_file_with_external_freshness_and_encryption(
                path, config, authority, encryption,
            )?;
        Self::recover_opened_durability(
            durability,
            &scan,
            PhysicalRecoveryPolicy::default(),
            revision_publication,
            RecoveryGammaCompiler::Persisted,
        )
        .map(|(runtime, _)| runtime)
    }

    fn recover_opened_durability(
        durability: DurableRevisionStore,
        scan: &kernel_durability::RecoveryScan,
        physical_recovery_policy: PhysicalRecoveryPolicy,
        revision_publication: Arc<dyn RuntimeRevisionPublicationNotifier>,
        gamma_compiler: RecoveryGammaCompiler,
    ) -> Result<(Self, PhysicalRecoveryReport), RuntimeRecoveryError> {
        Self::recover_opened_with_checkpoint_anchor374(
            durability, scan, physical_recovery_policy, revision_publication,
            gamma_compiler, None,
        )
    }

    fn recover_opened_with_checkpoint_anchor374(
        mut durability: DurableRevisionStore,
        scan: &kernel_durability::RecoveryScan,
        physical_recovery_policy: PhysicalRecoveryPolicy,
        revision_publication: Arc<dyn RuntimeRevisionPublicationNotifier>,
        gamma_compiler: RecoveryGammaCompiler,
        checkpoint_anchor: Option<&crate::direct_relation_root::VerifiedRecoveryRoot327>,
    ) -> Result<(Self, PhysicalRecoveryReport), RuntimeRecoveryError> {
        if !durability.is_single_file() {
            if let Some(directory) = durability.directory() {
                DurableRevisionStore::require_unmanaged_plan_open1022(directory)?;
            }
        }
        let gamma_compiler = match gamma_compiler {
            RecoveryGammaCompiler::Persisted => match durability.semantic_compiler_policy() {
                kernel_durability::DurableSemanticCompilerPolicy::Legacy => RecoveryGammaCompiler::Legacy,
                kernel_durability::DurableSemanticCompilerPolicy::ExactI64V1 => RecoveryGammaCompiler::ExactI64V1,
            },
            explicit => explicit,
        };
        let rnd82_t0 = std::time::Instant::now();
        let registry = durability.semantic_registry().clone();
        let materialization_specs = durability
            .materialization_specs()
            .iter()
            .map(|spec| RuntimeMaterializationSpec {
                id: spec.id,
                query: spec.query.clone(),
            })
            .collect::<Vec<_>>();
        // Rebuilding materializations from the present rows cannot reconstruct
        // chronological Bag events that were sealed before a checkpoint.
        // Full and rowless open obey the same fail-closed causal contract.
        certify_causal_checkpoint_recovery416(
            &materialization_specs, durability.checkpoint_revision()?.id(),
            durability.checkpoint_revision()?.semantic_context(), &registry,
            durability.causal_output_checkpoint416(),
        )?;
        if durability.causal_output_checkpoint416().is_some_and(|causal| !causal.images.is_empty())
            && !scan.committed().is_empty()
        {
            return Err(RuntimeRecoveryError::Runtime(
                PhysicalExecutionError::UnsupportedPhysicalPlan,
            ));
        }
        let physical_artifact_specs = durability.physical_artifact_specs().to_vec();
        let exact_baseline = durability.exact_physical_checkpoint188()
            .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
        if exact_baseline.revision != durability.checkpoint_revision()?.id()
            || exact_baseline.schema_revision
                != durability.checkpoint_revision()?.semantic_context().schema.revision
        {
            return Err(RuntimeRecoveryError::BaseRevisionMismatch);
        }
        let checkpoint_revision = durability.checkpoint_revision()?;
        let source_bound = crate::recovery::recover_source_bound_projections(
            checkpoint_revision, scan, &physical_artifact_specs,
            exact_baseline, &registry, checkpoint_anchor,
        )?;
        if std::env::var_os("CFMD_RND82_STAGE").is_some() {
            eprintln!("RND82_STAGE|physical_and_logical_source_bound_ms={:.3}", rnd82_t0.elapsed().as_secs_f64()*1000.0);
        }
        let (replayed, physical) = match source_bound {
            Some((revision, physical)) => (Some(revision), physical),
            None => (None, crate::recovery::recover_committed_physical195(
                durability.checkpoint_revision()?, scan, &physical_artifact_specs,
                exact_baseline, &registry, checkpoint_anchor,
            )?),
        };
        let (mut root, recovery_report) = crate::recovery::recover_runtime_bundle_direct190(
            durability.checkpoint_revision()?, scan, &materialization_specs,
            &physical_artifact_specs, physical, replayed,
            physical_recovery_policy, durability.artifact_cores(), gamma_compiler, &registry,
        )?;
        if let Some(causal) = durability.causal_output_checkpoint416() {
            root.import_causal_checkpoint416(causal, exact_baseline, &registry)?;
        }
        if std::env::var_os("CFMD_RND82_STAGE").is_some() {
            eprintln!("RND82_STAGE|bundle_build_inclusive_ms={:.3}", rnd82_t0.elapsed().as_secs_f64()*1000.0);
        }
        let durable_head = durability.durable_head();
        restore_retained_gamma_from_durable661(&mut root, &mut durability, &registry, false,
            |root, effects, records, registry| root.rebuild_historical_derived_index(effects, records, registry),
        )?;
        if std::env::var_os("CFMD_RND82_STAGE").is_some() {
            eprintln!("RND82_STAGE|history_rebuild_inclusive_ms={:.3}", rnd82_t0.elapsed().as_secs_f64()*1000.0);
        }
        if root.revision().id() != durable_head {
            return Err(RuntimeRecoveryError::DurableHeadMismatch);
        }
        Ok((
            Self {
                cell: RuntimeRevisionCell::new(root),
                durability: Arc::new(DurableAdmission1090::new(durability)),
                registry,
                revision_publication,
                schema_bridge_cache: Mutex::new(CurrentSchemaBridgeCache::default()),
            rowless_births: Mutex::new(None),
            rowless_deferred_authority589: None,
            strict_serving_authority1023: None,
            },
            recovery_report,
        ))
    }

    pub fn transfer_external_freshness_to_single_file(
        &mut self,
        path: impl AsRef<std::path::Path>,
        encryption: &kernel_durability::StorageEncryption,
        target_config: kernel_durability::ExternalFreshnessConfig,
        authority: Box<dyn kernel_durability::ExternalFreshnessAuthority>,
    ) -> Result<(), DurabilityError> {
        let snapshot = self
            .cell
            .snapshot()
            .map_err(|_| DurabilityError::Protocol {
                offset: 0,
                reason: "runtime snapshot unavailable during authority transfer",
            })?;
        let mut persistence = self
            .durability
            .lock()
            .map_err(|_| DurabilityError::Poisoned)?;
        if persistence.is_volatile() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "authority transfer requires durable source persistence",
            });
        }
        if persistence.durable_head() != snapshot.revision().id() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "persistence authority is not aligned with runtime head",
            });
        }
        let target = persistence.transfer_external_freshness_to_single_file(
            snapshot.revision(),
            path,
            encryption,
            target_config,
            authority,
        )?;
        *persistence = target;
        Ok(())
    }

    pub fn snapshot(&self) -> Result<RuntimeRevisionSnapshot, PhysicalExecutionError> {
        self.cell.snapshot()
    }

    /// Retries advisor-owned physical recipes that a prior bounded reopen left
    /// deferred. Logical Revision and durable authority remain unchanged; any
    /// accepted artifacts are published as a new immutable runtime root.
    pub fn resume_deferred_physical_recovery(
        &self,
        prior_report: &PhysicalRecoveryReport,
        policy: PhysicalRecoveryPolicy,
    ) -> Result<PhysicalRecoveryReport, PhysicalExecutionError> {
        let _publication = self.admit_reconstructible_root1090()?;
        let deferred = prior_report.deferred_advisor_artifacts();
        self.cell
            .resume_deferred_physical_recovery(&deferred, None, policy, None, &self.registry)
    }

    pub(super) fn resume_deferred_physical_recovery_with_telemetry(
        &self,
        prior_report: &PhysicalRecoveryReport,
        policy: PhysicalRecoveryPolicy,
        telemetry: &UnifiedAdvisorTelemetry,
    ) -> Result<PhysicalRecoveryReport, PhysicalExecutionError> {
        let _publication = self.admit_reconstructible_root1090()?;
        let deferred = prior_report.deferred_advisor_artifacts();
        self.cell.resume_deferred_physical_recovery(
            &deferred,
            None,
            policy,
            Some(telemetry),
            &self.registry,
        )
    }
}
