enum NativePinCheckpoint1161<'a> {
    Manual(&'a [kernel_durability::NativeCarrierPinEdit1156], &'a mut Vec<kernel_durability::HistoricalCarrierPinH0018>),
    RetireProduct(&'a mut Vec<kernel_durability::HistoricalCarrierPinH0018>),
    ReplaceBoundary(u64, &'a mut Vec<kernel_durability::HistoricalCarrierPinH0018>),
}

/// Budget for the captured causal suffix, not a bound on full target validation
/// or WAL fsync latency. Work units conservatively count each changed coordinate
/// against every target relation/materialization; arbitrary query output size
/// and whole-model validation are not bounded by these units.
pub(crate) const MIGRATION_SUFFIX_RECORDS1090: usize = 256;
pub(crate) const MIGRATION_GRAPH_WORK1090: usize = 65_536;
const MIGRATION_SUFFIX_MUTATIONS1090: usize = 4096;
const MIGRATION_SUFFIX_BYTES1090: u64 = 8 * 1024 * 1024;
const MIGRATION_SUFFIX_FANOUT_UNITS1090: usize = 1_048_576;

fn migration_model_coordinates1090(delta: &kernel_durability::DurableModelDelta) -> usize {
    let mut n = delta.fields.len().saturating_add(delta.lifecycle_entities_inserted.len())
        .saturating_add(delta.lifecycle_entities_removed.len())
        .saturating_add(delta.lifecycle_roots_inserted.len())
        .saturating_add(delta.lifecycle_roots_removed.len());
    for p in &delta.carriers {
        n = n.saturating_add(1).saturating_add(p.inserted.len()).saturating_add(p.removed.len());
    }
    for p in &delta.lifecycle_keeps_alive {
        n = n.saturating_add(1).saturating_add(p.inserted.len()).saturating_add(p.removed.len());
    }
    n
}

fn migration_record_cost1098(record: &DurableRevisionEffectRecord, fanout: usize) -> Result<Option<AdmissionCost1098>,DurabilityError> {
    use kernel_durability::DurableRevisionChange;
    let mut coordinates = 0usize;
    let (relations, carrier) = match &record.change {
        DurableRevisionChange::RelationData { relation_mutations, carrier_effect, .. } => (relation_mutations,carrier_effect),
        DurableRevisionChange::MixedRevision { relation_mutations, carrier_effect, model_delta, model_complement, .. } => {
            coordinates = coordinates.saturating_add(migration_model_coordinates1090(model_delta));
            if let Some(reverse) = model_complement { coordinates = coordinates.saturating_add(migration_model_coordinates1090(reverse)); }
            (relation_mutations,carrier_effect)
        }
        _ => return Ok(None),
    };
    if let Some(effect) = carrier { coordinates = coordinates.saturating_add(effect.mutations().len()); }
    for m in relations {
        coordinates = coordinates.saturating_add(m.inserted.len()).saturating_add(m.removed.len()).saturating_add(m.object_field_writes.len());
    }
    let guard_coordinates = migration_guard_coordinates_i0012(&record.intent);
    let bytes = record.canonical_wire_len1090().map_err(DurabilityError::Encode)?;
    coordinates = coordinates.saturating_add(guard_coordinates);
    // Retained scalar payloads and predicate trees also incur history/index
    // work. Reserve a conservative wire-byte traversal envelope when present.
    // This is logical accounting, not a CPU or historical I/O bound.
    let guard_work = if guard_coordinates == 0 { 0 } else {
        usize::try_from(bytes).unwrap_or(usize::MAX)
    };
    Ok(Some(AdmissionCost1098 { records: 1, coordinates, bytes,
        work: coordinates.saturating_mul(fanout.max(1)).saturating_add(guard_work) }))
}
fn migration_suffix_budget1090(records: &[Arc<DurableRevisionEffectRecord>], fanout: usize) -> Result<bool, DurabilityError> {
    let mut remaining = AdmissionCost1098 { records: MIGRATION_SUFFIX_RECORDS1090, coordinates: MIGRATION_SUFFIX_MUTATIONS1090,
        bytes: MIGRATION_SUFFIX_BYTES1090, work: MIGRATION_SUFFIX_FANOUT_UNITS1090 };
    for record in records {
        let Some(cost) = migration_record_cost1098(record,fanout)? else { return Ok(false); };
        if !cost.fits(remaining) { return Ok(false); }
        remaining.consume(cost);
    }
    Ok(true)
}

/// A non-persistent, source-pinned inventory of exactly retained schema epochs.
/// The pinned root owns the full ordered Γ index; this certificate copies only
/// durable anchors and cannot authorize WAL compaction or checkpoint publication.
#[derive(Debug, Clone)]
pub(crate) struct SourceHistoricalEpochBinding625 {
    pinned: RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
    pub(crate) anchors: Vec<kernel_durability::HistoricalEpochAnchor>,
}

enum HistoricalProofRecords1437<'a>{
    Live(&'a DurableRevisionStore),
    Detached(kernel_durability::CausalHistoryRead1237<'a>),
}
struct HistoricalProofAuthority1437<'a>{
    records:HistoricalProofRecords1437<'a>,
    anchors:&'a kernel_persistent::PersistentOrdMap<kernel_change::RevisionEffectId,kernel_durability::HistoricalEpochAnchor>,
    registry:&'a kernel_semantics::SemanticRegistry,
    head:RevisionId,
    generation:u64,
    poisoned:bool,
}
impl<'a> HistoricalProofAuthority1437<'a>{
    fn live(store:&'a DurableRevisionStore)->Self{
        Self{records:HistoricalProofRecords1437::Live(store),anchors:store.historical_epoch_anchors(),
            registry:store.semantic_registry(),head:store.durable_head(),generation:store.generation(),poisoned:store.requires_recovery()}
    }
    fn revision_effect_record(&self,id:kernel_change::RevisionEffectId)->Option<&'a kernel_durability::DurableRevisionEffectRecord>{
        match &self.records{
            HistoricalProofRecords1437::Live(store)=>store.revision_effect_record(id),
            HistoricalProofRecords1437::Detached(cut)=>cut.revision_effect_record(id),
        }
    }
}

impl SourceHistoricalEpochBinding625 {
    fn certify_against625(&self,store:&DurableRevisionStore)->Result<(),DurabilityError>{
        self.certify_authority1437(&HistoricalProofAuthority1437::live(store))
    }

    fn certify_authority1437(&self,authority:&HistoricalProofAuthority1437<'_>)->Result<(),DurabilityError>{
        let source = self.pinned.root();
        if authority.poisoned
            || authority.head != source.revision.id()
            || source.physical.revision() != source.revision.id()
            || source.physical.semantic_context() != source.revision.semantic_context()
            || self.anchors.len() != authority.anchors.len()
            || self.anchors.len() != source.historical.retained_schema_epochs.len()
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "historical epoch binding does not cover exact durable and physical head",
            });
        }
        let by_effect = self.anchors.iter()
            .map(|anchor| (anchor.effect_id, anchor))
            .collect::<BTreeMap<_, _>>();
        if by_effect.len() != self.anchors.len() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "historical epoch binding repeats a causal anchor",
            });
        }
        let mut previous_target = None;
        for (&source_revision, retained) in
            source.historical.retained_schema_epochs.iter()
        {
            let anchor = by_effect.get(&kernel_change::RevisionEffectId(retained.effect_id))
                .copied().ok_or(DurabilityError::Protocol {
                    offset: 0,
                    reason: "historical epoch binding omitted a retained causal anchor",
                })?;
            let effect = authority.revision_effect_record(anchor.effect_id).ok_or(
                DurabilityError::Protocol {
                    offset: 0,
                    reason: "historical epoch binding missing committed causal effect",
                },
            )?;
            let migration = match &effect.intent {
                DurableTransactionIntent::SchemaMigration { program, migration_complement, .. } => {
                    (program, migration_complement)
                }
                _ => {
                    return Err(DurabilityError::Protocol {
                        offset: 0,
                        reason: "historical epoch binding references a non-migration effect",
                    });
                }
            };
            if anchor.effect_id.0 != retained.effect_id
                || authority.anchors.get(&anchor.effect_id) != Some(anchor)
                || anchor.generation > authority.generation
                || anchor.source_revision != source_revision
                || retained.source_revision != source_revision
                || retained.source_context.schema.revision != anchor.source_schema
                || retained.target_revision > source.revision.id()
                || retained.target_revision <= retained.source_revision
                || effect.id != anchor.effect_id
                || effect.source_revision != anchor.source_revision
                || effect.target_revision != retained.target_revision
                || effect.validate_identity().is_err()
                || migration.0 != &retained.program
                || migration.1.source_schema != anchor.source_schema
                || migration.1.target_schema != retained.program.target().schema.revision
                || previous_target.is_some_and(|previous| previous > source_revision)
            {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "historical epoch binding conflicts with source-issued WAL lineage",
                });
            }
            previous_target = Some(retained.target_revision);
        }
        Ok(())
    }

    #[cfg(test)]
    pub(crate) fn anchor_count625(&self) -> usize {
        self.anchors.len()
    }
}

/// The Bag identity homomorphism preserves one occurrence per scan branch,
/// including repeated branches of the same physical relation.
fn bag_identity_cover879(
    sources: &[(kernel_types::SemanticId, Vec<kernel_types::StableRowHandle>)],
    output: &[(kernel_types::SemanticId, kernel_types::StableRowHandle)],
    scan_order: bool,
) -> bool {
    let mut expected = BTreeMap::new();
    let mut ordered = Vec::new();
    for (relation, handles) in sources {
        for handle in handles {
            *expected.entry((*relation, *handle)).or_insert(0_usize) += 1;
            if scan_order { ordered.push((*relation, *handle)); }
        }
    }
    if output.len() != expected.values().sum::<usize>() { return false; }
    for (index, pair) in output.iter().enumerate() {
        let Some(remaining) = expected.get_mut(pair) else { return false; };
        if *remaining == 0 || (scan_order && ordered.get(index) != Some(pair)) {
            return false;
        }
        *remaining -= 1;
    }
    expected.values().all(|remaining| *remaining == 0)
}

#[cfg(test)]
#[test]
fn cont879_bag_union_requires_exact_handle_multiplicity_not_value_equality() {
    let relation = kernel_types::SemanticId::new(879_u128);
    let a = kernel_types::StableRowHandle { slot: 0, generation: 0 };
    let b = kernel_types::StableRowHandle { slot: 1, generation: 0 };
    let aba = kernel_types::StableRowHandle { slot: 0, generation: 1 };
    let two_branches = vec![(relation, vec![a, b]), (relation, vec![a, b])];
    assert!(bag_identity_cover879(&two_branches,
        &[(relation, a), (relation, b), (relation, a), (relation, b)], false));
    assert!(!bag_identity_cover879(&two_branches,
        &[(relation, a), (relation, a), (relation, a), (relation, b)], false));
    assert!(!bag_identity_cover879(&two_branches,
        &[(relation, a), (relation, b), (relation, aba), (relation, b)], false));
    assert!(!bag_identity_cover879(&two_branches,
        &[(relation, a), (relation, b), (relation, a)], false));
    assert!(bag_identity_cover879(&two_branches[..1],
        &[(relation, a), (relation, b)], true));
    assert!(!bag_identity_cover879(&two_branches[..1],
        &[(relation, b), (relation, a)], true));
}

impl DurableRuntime<kernel_revision::RowlessRevisionCandidate> {
    /// Wake-only native publication notification; causal journal remains authority.
    pub fn native_watch_wait_handle529(
        &self,
        dependencies: impl IntoIterator<Item = SemanticId>,
    ) -> RuntimeRevisionPublicationWaitHandle {
        let mut dependencies = dependencies.into_iter().collect::<Vec<_>>();
        dependencies.sort_unstable();
        dependencies.dedup();
        RuntimeRevisionPublicationWaitHandle::new(
            Arc::clone(&self.revision_publication),
            dependencies.into_boxed_slice(),
        )
    }
}

impl DurableRuntime<kernel_revision::RowlessRevisionCandidate> {
    /// Read-only exact HEAD inverse obligations from canonical WAL authority.
    /// Non-head receipts, opaque transitions, and nonrelation writes fail
    /// closed. The return value cannot itself publish a revision.
    pub fn source_head_inverse_requirements640(
        &self,
        pinned: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
    ) -> Result<Option<RuntimeSourceHeadInverse640>, DurabilityError> {
        let store = self.durability.lock_supported1098().map_err(|_| DurabilityError::Poisoned)?;
        let live = self.cell.snapshot().map_err(|_| DurabilityError::Protocol {
            offset: 0,
            reason: "inverse witness cannot pin the live Physical/B1 root",
        })?;
        let root = pinned.root();
        if store.requires_recovery()
            || !Arc::ptr_eq(&live.root, &pinned.root)
            || store.durable_head() != root.revision.id()
            || root.physical.revision() != root.revision.id()
            || root.physical.semantic_context() != root.revision.semantic_context()
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "inverse witness requires the exact live durable source root",
            });
        }
        let frontier = store.revision_effect_frontier(root.revision.id()).ok_or(
            DurabilityError::Protocol {
                offset: 0,
                reason: "inverse witness has no certified causal frontier",
            },
        )?;
        if frontier.is_empty() {
            return Ok(None);
        }
        if frontier.len() != 1 {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "inverse witness requires one exact committed head effect",
            });
        }
        let effect_id = *frontier.first().expect("single certified head effect");
        let record = store.revision_effect_record(effect_id).ok_or(DurabilityError::Protocol {
            offset: 0,
            reason: "inverse witness missing canonical head effect",
        })?;
        record.validate_identity().map_err(|_| DurabilityError::Protocol {
            offset: 0,
            reason: "inverse witness has invalid committed causal identity",
        })?;
        if record.target_revision != root.revision.id() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "inverse witness references a non-head causal effect",
            });
        }
        let carrier = match &record.change {
            kernel_durability::DurableRevisionChange::RelationData {
                carrier_effect: Some(effect), ..
            } => effect,
            kernel_durability::DurableRevisionChange::MixedRevision {
                carrier_effect: Some(effect), model_delta, model_complement, ..
            } if durable_model_delta_is_empty(model_delta)
                && model_complement.as_deref().is_none_or(durable_model_delta_is_empty) => effect,
            _ => return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "inverse witness cannot cover opaque or nonrelation head effect",
            }),
        };
        if carrier.source_revision() != record.source_revision
            || carrier.target_revision() != record.target_revision
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "inverse witness has inconsistent Carrier causal edge",
            });
        }
        let requirements = carrier.inverse_requirements640().map_err(|_| DurabilityError::Protocol {
            offset: 0,
            reason: "inverse witness has malformed Carrier occurrence authority",
        })?;
        for step in &requirements {
            use kernel_semantics::CarrierInverseRequirement640 as Inverse;
            let (current, previous) = match step {
                Inverse::Retire { current } => (Some(current.as_ref()), None),
                Inverse::Reinstate { previous } => (None, Some(previous.as_ref())),
                Inverse::Replace { current, previous } =>
                    (Some(current.as_ref()), Some(previous.as_ref())),
            };
            for selected in [current, previous].into_iter().flatten() {
                if !matches!(selected.owner(), kernel_model::CarrierOwner::Relation(_)) {
                    return Err(DurabilityError::Protocol {
                        offset: 0,
                        reason: "inverse witness does not certify nonrelation occurrence identities",
                    });
                }
            }
            if let (Some(current), Some(previous)) = (current, previous) {
                let kernel_model::CarrierOwner::Relation(relation) = current.owner() else {
                    return Err(DurabilityError::Protocol {
                        offset: 0,
                        reason: "HEAD Update inverse requires a relation occurrence",
                    });
                };
                let births = self.rowless_births.lock().map_err(|_| DurabilityError::Poisoned)?;
                if current.owner() != previous.owner()
                    || current.occurrence() != previous.occurrence()
                    || births.as_ref().and_then(|lineage| {
                        lineage.origin(relation, current.occurrence())
                    }) != Some(previous.source_revision())
                    || births.as_ref().and_then(|lineage| {
                        lineage.coordinates458(relation, current.occurrence())
                    }) != Some(current.semantic_coordinates())
                {
                    return Err(DurabilityError::Protocol {
                        offset: 0,
                        reason: "HEAD Update inverse conflicts with canonical B1 birth provenance",
                    });
                }
            }
            if let Some(current) = current {
                let kernel_model::CarrierOwner::Relation(relation) = current.owner() else {
                    unreachable!("checked relation owner");
                };
                let physical = root.physical.relation(relation).ok_or(DurabilityError::Protocol {
                    offset: 0,
                    reason: "inverse witness missing current B1 relation",
                })?;
                if physical.row(current.occurrence()).as_deref()
                    != current.relation_row().map(Vec::as_slice)
                {
                    return Err(DurabilityError::Protocol {
                        offset: 0,
                        reason: "inverse witness does not match current physical occurrence",
                    });
                }
            }
            if let Some(previous) = previous {
                let kernel_model::CarrierOwner::Relation(relation) = previous.owner() else {
                    unreachable!("checked relation owner");
                };
                let physical = root.physical.relation(relation).ok_or(DurabilityError::Protocol {
                    offset: 0,
                    reason: "inverse witness missing previous B1 relation",
                })?;
                if physical.row(previous.occurrence()).is_some()
                    && current.is_none_or(|new| new.occurrence() != previous.occurrence())
                {
                    return Err(DurabilityError::Protocol {
                        offset: 0,
                        reason: "inverse witness previous occurrence is still present at head",
                    });
                }
            }
        }
        Ok(Some(RuntimeSourceHeadInverse640 {
            effect_id: effect_id.0,
            source_revision: record.source_revision,
            target_revision: record.target_revision,
            requirements,
        }))
    }
}

/// Idempotency is certified from the two durable causal edges, not from
/// value-equal relation deltas. A same-value transaction with a different
/// source occurrence cannot impersonate a retry of this inverse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SourceHeadInverseMode643 {
    Retire,
    Reinstate,
    Mixed,
}

fn certified_head_inverse_retry643(
    store: &DurableRevisionStore,
    transaction: ClientTransactionId,
    original_id: u128,
    original_target: RevisionId,
    original_count: usize,
    inverse_target: RevisionId,
    mode: SourceHeadInverseMode643,
) -> bool {
    use kernel_semantics::CarrierMutation;
    let Some(committed) = store.transaction_intent(transaction) else { return false };
    if committed.target_revision() != inverse_target { return false; }
    let Some(original) = store.revision_effect_record(kernel_change::RevisionEffectId(original_id)) else {
        return false;
    };
    if original.target_revision != original_target || original.validate_identity().is_err() {
        return false;
    }
    let original_effect = match &original.change {
        kernel_durability::DurableRevisionChange::RelationData { carrier_effect: Some(effect), .. } => effect,
        kernel_durability::DurableRevisionChange::MixedRevision {
            carrier_effect: Some(effect), model_delta, model_complement, ..
        } if durable_model_delta_is_empty(model_delta)
            && model_complement.as_deref().is_none_or(durable_model_delta_is_empty) => effect,
        _ => return false,
    };
    if original_effect.mutations().len() != original_count || original_count == 0 {
        return false;
    }
    let Some(frontier) = store.revision_effect_frontier(inverse_target) else { return false };
    if frontier.len() != 1 { return false; }
    let Some(inverse) = frontier.iter().next().and_then(|id| store.revision_effect_record(*id)) else {
        return false;
    };
    if inverse.transaction_id != transaction
        || inverse.source_revision != original_target
        || inverse.target_revision != inverse_target
        || inverse.validate_identity().is_err()
    { return false; }
    let reverse_effect = match &inverse.change {
        kernel_durability::DurableRevisionChange::RelationData { carrier_effect: Some(effect), .. } => effect,
        _ => return false,
    };
    match mode {
        SourceHeadInverseMode643::Retire => {
            let mut created = BTreeMap::new();
            for mutation in original_effect.mutations() {
                let CarrierMutation::Create { new } = mutation else { return false };
                if !matches!(new.owner(), kernel_model::CarrierOwner::Relation(_))
                    || created.insert((new.owner(), new.occurrence()), new.as_ref()).is_some()
                { return false; }
            }
            if reverse_effect.mutations().len() != created.len() { return false; }
            for mutation in reverse_effect.mutations() {
                let CarrierMutation::Delete { source, old } = mutation else { return false };
                if source.revision != original_target
                    || old.owner() != source.owner
                    || old.occurrence() != source.occurrence
                { return false; }
                let Some(new) = created.remove(&(source.owner, source.occurrence)) else { return false };
                if new.owner() != old.owner()
                    || new.occurrence() != old.occurrence()
                    || new.relation_row() != old.relation_row()
                { return false; }
            }
            created.is_empty()
        }
        SourceHeadInverseMode643::Reinstate => {
            let mut deleted = std::collections::HashMap::<
                (kernel_model::CarrierOwner, &[Value]), usize,
            >::new();
            let mut retired = BTreeSet::new();
            let mut max_previous = BTreeMap::new();
            for mutation in original_effect.mutations() {
                let CarrierMutation::Delete { source, old } = mutation else { return false };
                if source.revision != original.source_revision
                    || source.owner != old.owner()
                    || source.occurrence != old.occurrence()
                    || !matches!(old.owner(), kernel_model::CarrierOwner::Relation(_))
                    || !retired.insert((old.owner(), old.occurrence()))
                { return false; }
                let Some(row) = old.relation_row() else { return false };
                *deleted.entry((old.owner(), row.as_slice())).or_default() += 1;
                max_previous.entry(old.owner()).and_modify(|max: &mut usize| {
                    *max = (*max).max(old.occurrence().slot);
                }).or_insert(old.occurrence().slot);
            }
            if reverse_effect.mutations().len() != original_count { return false; }
            let mut born = BTreeSet::new();
            for mutation in reverse_effect.mutations() {
                let CarrierMutation::Create { new } = mutation else { return false };
                let Some(row) = new.relation_row() else { return false };
                if !matches!(new.owner(), kernel_model::CarrierOwner::Relation(_))
                    || !born.insert((new.owner(), new.occurrence()))
                    || retired.contains(&(new.owner(), new.occurrence()))
                    || !max_previous.get(&new.owner())
                        .is_some_and(|max| new.occurrence().slot > *max)
                { return false; }
                let Some(remaining) = deleted.get_mut(&(new.owner(), row.as_slice())) else {
                    return false;
                };
                if *remaining == 0 { return false; }
                *remaining -= 1;
            }
            deleted.values().all(|remaining| *remaining == 0)
        }
        SourceHeadInverseMode643::Mixed => {
            let mut created = BTreeMap::new();
            let mut deleted = std::collections::HashMap::<
                (kernel_model::CarrierOwner, &[Value]), usize,
            >::new();
            let mut retired = BTreeSet::new();
            let mut max_previous = BTreeMap::new();
            for mutation in original_effect.mutations() {
                match mutation {
                    CarrierMutation::Create { new } => {
                        if !matches!(new.owner(), kernel_model::CarrierOwner::Relation(_))
                            || created.insert((new.owner(), new.occurrence()), new.as_ref()).is_some()
                        { return false; }
                    }
                    CarrierMutation::Delete { source, old } => {
                        if source.revision != original.source_revision
                            || source.owner != old.owner()
                            || source.occurrence != old.occurrence()
                            || !matches!(old.owner(), kernel_model::CarrierOwner::Relation(_))
                            || !retired.insert((old.owner(), old.occurrence()))
                        { return false; }
                        let Some(row) = old.relation_row() else { return false };
                        *deleted.entry((old.owner(), row.as_slice())).or_default() += 1;
                        max_previous.entry(old.owner()).and_modify(|max: &mut usize| {
                            *max = (*max).max(old.occurrence().slot);
                        }).or_insert(old.occurrence().slot);
                    }
                    _ => return false,
                }
            }
            if created.is_empty() || deleted.is_empty()
                || reverse_effect.mutations().len() != original_count
            { return false; }
            let mut born = BTreeSet::new();
            for mutation in reverse_effect.mutations() {
                match mutation {
                    CarrierMutation::Delete { source, old } => {
                        if source.revision != original_target
                            || old.owner() != source.owner
                            || old.occurrence() != source.occurrence
                        { return false; }
                        let Some(new) = created.remove(&(source.owner, source.occurrence)) else {
                            return false;
                        };
                        if new.relation_row() != old.relation_row() { return false; }
                    }
                    CarrierMutation::Create { new } => {
                        let Some(row) = new.relation_row() else { return false };
                        if !matches!(new.owner(), kernel_model::CarrierOwner::Relation(_))
                            || !born.insert((new.owner(), new.occurrence()))
                            || retired.contains(&(new.owner(), new.occurrence()))
                            || !max_previous.get(&new.owner())
                                .is_some_and(|max| new.occurrence().slot > *max)
                        { return false; }
                        let Some(remaining) = deleted.get_mut(&(new.owner(), row.as_slice())) else {
                            return false;
                        };
                        if *remaining == 0 { return false; }
                        *remaining -= 1;
                    }
                    _ => return false,
                }
            }
            created.is_empty() && deleted.values().all(|remaining| *remaining == 0)
        }
    }
}

impl DurableRuntime<kernel_revision::RowlessRevisionCandidate> {
    /// Persist one exact source-issued pure Update through the same native
    /// WAL barrier as ordinary relation commits. Retry identity comes from
    /// the canonical ledger, not from comparing current Bag values.
    pub fn commit_source_issued_update650(
        &self,
        transaction_id: ClientTransactionId,
        effect: &kernel_semantics::CarrierCommitEffect,
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        if effect.is_empty() || effect.mutations().iter().any(|mutation| {
            !matches!(mutation, kernel_semantics::CarrierMutation::Update { .. })
        }) {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
        self.commit_source_issued_finite655(transaction_id, effect)
    }

    pub fn commit_source_issued_mixed654(
        &self,
        transaction_id: ClientTransactionId,
        effect: &kernel_semantics::CarrierCommitEffect,
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        let has_update = effect.mutations().iter().any(|mutation| {
            matches!(mutation, kernel_semantics::CarrierMutation::Update { .. })
        });
        let has_other = effect.mutations().iter().any(|mutation| {
            !matches!(mutation, kernel_semantics::CarrierMutation::Update { .. })
        });
        if !has_update || !has_other {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
        self.commit_source_issued_finite655(transaction_id, effect)
    }

    /// Derive a canonical finite Carrier effect from the exact durable HEAD,
    /// its B1 handles and checkpoint/WAL-origin provenance. No WAL or root is
    /// published here; commit_source_issued_finite655 independently reissues
    /// and validates the returned effect under its own durability barrier.
    pub fn issue_source_issued_finite_effect657(
        &self,
        source_revision: RevisionId,
        target_revision: RevisionId,
        edits: &[crate::SourceIssuedFiniteRelationEdit657],
    ) -> Result<kernel_semantics::CarrierCommitEffect, DurableRuntimeCommitError> {
        self.issue_source_issued_finite_effect_with_model675(
            source_revision, target_revision, edits, None,
        )
    }

    /// Issue a finite Carrier effect against a coherent relation + nonrelation
    /// successor. Neither the source HEAD nor the durability store is published.
    pub(crate) fn issue_source_issued_finite_effect_with_model675(
        &self,
        source_revision: RevisionId,
        target_revision: RevisionId,
        edits: &[crate::SourceIssuedFiniteRelationEdit657],
        model_transition: Option<(&DurableModelDelta, &DurableModelDelta)>,
    ) -> Result<kernel_semantics::CarrierCommitEffect, DurableRuntimeCommitError> {
        self.issue_source_issued_finite_effect_observed1101(
            source_revision, target_revision, edits, model_transition, || {},
        )
    }

    pub(crate) fn issue_source_issued_finite_effect_observed1101(
        &self,
        source_revision: RevisionId,
        target_revision: RevisionId,
        edits: &[crate::SourceIssuedFiniteRelationEdit657],
        model_transition: Option<(&DurableModelDelta, &DurableModelDelta)>,
        after_capture: impl FnOnce(),
    ) -> Result<kernel_semantics::CarrierCommitEffect, DurableRuntimeCommitError> {
        if target_revision <= source_revision || edits.is_empty() {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
        let (source, lineage) = {
            let store = self.durability.lock_supported1098().map_err(|_| {
                DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
            })?;
            if store.requires_recovery() || store.durable_head() != source_revision {
                return Err(PhysicalExecutionError::StalePreparedTransition.into());
            }
            let births = self.rowless_births.lock().map_err(|_| {
                DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
            })?;
            let lineage = births.as_ref().ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
            let source = self.cell.snapshot()?.root;
            if source.revision.id() != source_revision
                || !Arc::ptr_eq(&source.physical, &lineage.head) {
                return Err(PhysicalExecutionError::StalePreparedTransition.into());
            }
            (source, lineage.clone())
        };
        after_capture();
        let mut unique = BTreeSet::new();
        let mut borrowed = Vec::with_capacity(edits.len());
        for edit in edits {
            if !unique.insert(edit.relation)
                || edit.removed.is_empty() && edit.updated.is_empty() && edit.created.is_empty()
            {
                return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
            }
            borrowed.push((edit.relation,
                crate::direct_relation_root::SourceIssuedRelationEdits647::MixedExact {
                    removed: &edit.removed,
                    updated: &edit.updated,
                    created: &edit.created,
                }));
        }
        let prepared = RuntimeRevisionCell::prepare_source_issued_mixed_from_root1101(
            source, &lineage, target_revision, &borrowed, &self.registry, model_transition,
        )?;
        if prepared.source.revision.id() != source_revision {
            return Err(PhysicalExecutionError::StalePreparedTransition.into());
        }
        let effect = prepared.candidate.historical.carrier_effect_at(target_revision)
            .cloned().ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
        source_issued_finite_rows655(&effect)?;
        {
            let store = self.durability.lock_supported1098().map_err(|_| {
                DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
            })?;
            let births = self.rowless_births.lock().map_err(|_| {
                DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
            })?;
            let current = self.cell.snapshot()?.root;
            if store.requires_recovery() || store.durable_head() != source_revision
                || !Arc::ptr_eq(&current, &prepared.source)
                || !births.as_ref().is_some_and(|b| b.same_authority1086(&lineage)) {
                return Err(PhysicalExecutionError::StalePreparedTransition.into());
            }
        }
        Ok(effect)
    }

    pub fn commit_source_issued_finite655(
        &self,
        transaction_id: ClientTransactionId,
        effect: &kernel_semantics::CarrierCommitEffect,
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        self.commit_source_issued_finite_with_guard851(transaction_id, effect, None)
    }

    fn commit_source_issued_finite_with_guard851(
        &self,
        transaction_id: ClientTransactionId,
        effect: &kernel_semantics::CarrierCommitEffect,
        inverse_of: Option<kernel_durability::ClientIntentGuardDigest>,
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        self.commit_source_issued_finite_with_source_fence858(
            transaction_id, effect, inverse_of, None, None,
        )
    }

    #[cfg(test)]
    pub(crate) fn test_fenced_source_commit_after_policy_change858(
        &self,
        transaction_id: ClientTransactionId,
        effect: &kernel_semantics::CarrierCommitEffect,
        trust: &kernel_auth::TrustRootSet,
        source: kernel_durability::ReplicationSourceIssue834,
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        self.commit_source_issued_finite_with_source_fence858(
            transaction_id, effect, None, Some((trust, source)), None,
        )
    }

    /// Use the original WAL publisher, but revalidate the imported installation
    /// and current membership under its durability lock at PREPARE admission.
    /// A signed installation alone never authorizes WAL/source retirement.
    fn commit_source_issued_finite_with_received_fence921(
        &self,
        transaction_id: ClientTransactionId,
        effect: &kernel_semantics::CarrierCommitEffect,
        trust: &kernel_auth::TrustRootSet,
        installed: kernel_durability::ReplicationInstalledSource835,
        inverse_of: Option<kernel_durability::ClientIntentGuardDigest>,
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        self.commit_source_issued_finite_with_source_fence858(
            transaction_id, effect, inverse_of, None, Some((trust, installed)),
        )
    }

    #[cfg(test)]
    pub(crate) fn test_received_fenced_source_commit921(
        &self,
        transaction_id: ClientTransactionId,
        effect: &kernel_semantics::CarrierCommitEffect,
        trust: &kernel_auth::TrustRootSet,
        installed: kernel_durability::ReplicationInstalledSource835,
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        self.commit_source_issued_finite_with_received_fence921(
            transaction_id, effect, trust, installed, None,
        )
    }

    fn source_fence_matches858(
        store: &kernel_durability::DurableRevisionStore,
        trust: &kernel_auth::TrustRootSet,
        source: &kernel_durability::ReplicationSourceIssue834,
        expected_revision: RevisionId,
    ) -> bool {
        source.checkpoint_revision == expected_revision
            && store.current_replication_membership().is_some_and(|membership| {
                membership.epoch == source.membership_epoch
                    && membership.members.contains(&source.origin)
            })
            && store.published_fork_parent845().is_some()
            && store.replication_verified_source_issue834(trust, source)
    }

    /// The signed preinverse source is reauthenticated under the very same
    /// durability mutex that publishes its Carrier into the original WAL.
    /// Any concurrent local policy/epoch update must linearize before or after
    /// the write; the former fails closed. This does not fence a remote parent.
    fn commit_source_issued_finite_with_source_fence858(
        &self,
        transaction_id: ClientTransactionId,
        effect: &kernel_semantics::CarrierCommitEffect,
        inverse_of: Option<kernel_durability::ClientIntentGuardDigest>,
        source_fence: Option<(
            &kernel_auth::TrustRootSet,
            kernel_durability::ReplicationSourceIssue834,
        )>,
        received_fence: Option<(
            &kernel_auth::TrustRootSet,
            kernel_durability::ReplicationInstalledSource835,
        )>,
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        if effect.is_empty() {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
        if source_fence.is_none() && received_fence.is_none() {
            return self.commit_finite_prepared_guarded_i0005(transaction_id, effect, inverse_of, || {});
        }
        let mut store = self.durability.lock_mode1098(false).map_err(|_| {
            DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
        })?;
        let expected_guard851 = inverse_of.unwrap_or_else(|| kernel_durability::native_finite_ordinary_guard851(
            effect.source_revision(), effect.target_revision(),
        ));
        if let Some((trust, source)) = source_fence
            && !Self::source_fence_matches858(
                &store, trust, &source, effect.source_revision(),
            )
        {
            return Err(PhysicalExecutionError::StalePreparedTransition.into());
        }
        if let Some((trust, installed)) = received_fence {
            let source = &installed.source;
            let current_membership = store.current_replication_membership();
            let current_policy = store.replication_peer_auth_policy();
            if store.requires_recovery()
                || installed.installer == source.origin
                || installed.retention_floor != source.checkpoint_revision
                || source.checkpoint_revision != effect.source_revision()
                || !current_membership.is_some_and(|membership| {
                    membership.epoch == source.membership_epoch
                        && membership.members.contains(&source.origin)
                        && membership.members.contains(&installed.installer)
                })
                || !current_policy.is_some_and(|policy| {
                    policy.trust_epoch != 0
                        && policy.peer_keys.contains_key(&source.origin)
                        && policy.peer_keys.contains_key(&installed.installer)
                })
                || !store.replication_verified_installed_source835(trust, &installed)
                || store.replication_native_source_birth_issue859(source)
            {
                return Err(PhysicalExecutionError::StalePreparedTransition.into());
            }
        }
        if let Some(outcome) = Self::check_finite_head1102(&store, transaction_id, effect, expected_guard851)? {
            return Ok(outcome);
        }
        let mut births = self.rowless_births.lock().map_err(|_| {
            DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
        })?;
        let lineage = births.as_mut().ok_or(
            PhysicalExecutionError::InvalidRevisionTransition,
        )?;
        let result = self.cell.commit_source_issued_finite_with_guard851(
            transaction_id, effect, &self.registry, &mut store, lineage, inverse_of,
        );
        drop(births);
        if result.as_ref().is_err_and(admission_exhausted1098) {
            store.park1098();
            return Err(PhysicalExecutionError::StalePreparedTransition.into());
        }
        let receipt = result?;
        self.notify_finite_commit1102(effect);
        Ok(DurableRuntimeCommitOutcome::Committed(receipt))
    }

    fn check_finite_head1102(
        store: &kernel_durability::DurableRevisionStore, transaction_id: ClientTransactionId,
        effect: &kernel_semantics::CarrierCommitEffect, expected_guard851: kernel_durability::ClientIntentGuardDigest,
    ) -> Result<Option<DurableRuntimeCommitOutcome>, DurableRuntimeCommitError> {
        if let Some(committed) = store.transaction_intent(transaction_id) {
            let same = store.revision_effect_frontier(committed.target_revision())
                .is_some_and(|frontier| frontier.iter().any(|id| {
                    store.revision_effect_record(*id).is_some_and(|record| {
                        record.transaction_id == transaction_id
                            && record.intent.client_guard_digest()
                                .is_none_or(|digest| digest == expected_guard851)
                            && record.source_revision == effect.source_revision()
                            && record.target_revision == effect.target_revision()
                            && record.validate_identity().is_ok()
                            && matches!(&record.change,
                                kernel_durability::DurableRevisionChange::RelationData {
                                    carrier_effect: Some(saved), ..
                                } if saved.matches_submitted_intent1110(effect))
                    })
                })) || (store.revision_effect_frontier(committed.target_revision()).is_none_or(|f| f.is_empty())
                    && committed.matches_retired_carrier_h0002(effect, expected_guard851));
            return if same {
                Ok(Some(DurableRuntimeCommitOutcome::AlreadyCommitted {
                    target_revision: committed.target_revision(),
                }))
            } else {
                Err(DurableRuntimeCommitError::TransactionIdConflict {
                    transaction_id,
                    committed_target: committed.target_revision(),
                    requested_target: effect.target_revision(),
                })
            };
        }
        if store.requires_recovery() || store.durable_head() != effect.source_revision() {
            return Err(PhysicalExecutionError::StalePreparedTransition.into());
        }
        Ok(None)
    }

    pub(crate) fn commit_finite_prepared_observed1102(
        &self, transaction_id: ClientTransactionId, effect: &kernel_semantics::CarrierCommitEffect,
        after_candidate: impl FnOnce(),
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        self.commit_finite_prepared_guarded_i0005(transaction_id, effect, None, after_candidate)
    }

    fn commit_finite_prepared_guarded_i0005(
        &self, transaction_id: ClientTransactionId, effect: &kernel_semantics::CarrierCommitEffect,
        inverse_of: Option<kernel_durability::ClientIntentGuardDigest>,
        after_candidate: impl FnOnce(),
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        if effect.is_empty() { return Err(PhysicalExecutionError::InvalidRevisionTransition.into()); }
        let guard = inverse_of.unwrap_or_else(|| kernel_durability::native_finite_ordinary_guard851(effect.source_revision(), effect.target_revision()));
        let lock_error = |_| DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned);
        let (source, lineage, query_pin) = {
            let mut store = self.durability.lock_supported1098().map_err(lock_error)?;
            if let Some(outcome) = Self::check_finite_head1102(&store, transaction_id, effect, guard)? {
                return Ok(outcome);
            }
            if !store.preflight_finite_effect1101(effect.mutations().len()) {
                store.park1098();
                return Err(PhysicalExecutionError::StalePreparedTransition.into());
            }
            let births = self.rowless_births.lock().map_err(|_| {
                DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
            })?;
            let lineage = births.as_ref().ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
            let source = self.cell.snapshot()?.root;
            if source.revision.id() != effect.source_revision() || !Arc::ptr_eq(&source.physical, &lineage.head) {
                return Err(PhysicalExecutionError::StalePreparedTransition.into());
            }
            (source, lineage.clone(), store.pin_exact_query1107())
        };
        let candidate = RuntimeRevisionCell::prepare_finite_commit1102(
            Arc::clone(&source), &lineage, transaction_id, effect, &self.registry, inverse_of,
        );
        let query_preview = match (&candidate, query_pin) {
            (Ok(candidate), Some(pin)) => match &candidate.publication.descriptor.change {
                DurableRevisionChange::RelationData { carrier_effect: Some(effect), .. } => Some(pin.compute(effect)),
                _ => None,
            },
            _ => None,
        };
        after_candidate();
        // Candidate and source pins outlive this guard, including stale/park exits.
        let mut store = self.durability.lock_supported1098().map_err(lock_error)?;
        if let Some(outcome) = Self::check_finite_head1102(&store, transaction_id, effect, guard)? {
            return Ok(outcome);
        }
        if !store.preflight_finite_effect1101(effect.mutations().len()) {
            store.park1098();
            return Err(PhysicalExecutionError::StalePreparedTransition.into());
        }
        if candidate.is_ok() && !store.install_finite_query_preview1107(query_preview) {
            return Err(PhysicalExecutionError::StalePreparedTransition.into());
        }
        let mut births = self.rowless_births.lock().map_err(|_| {
            DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
        })?;
        let live = births.as_mut().ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
        if !Arc::ptr_eq(&self.cell.snapshot()?.root, &source) || !live.same_authority1086(&lineage) {
            return Err(PhysicalExecutionError::StalePreparedTransition.into());
        }
        let result = self.cell.publish_finite_commit1102(candidate?, &self.registry, &mut store, live);
        drop(births);
        if result.as_ref().is_err_and(admission_exhausted1098) {
            store.park1098();
            return Err(PhysicalExecutionError::StalePreparedTransition.into());
        }
        let receipt = result?;
        self.notify_finite_commit1102(effect);
        Ok(DurableRuntimeCommitOutcome::Committed(receipt))
    }

    fn notify_finite_commit1102(&self, effect: &kernel_semantics::CarrierCommitEffect) {
        let relations = effect.mutations().iter().filter_map(|mutation| {
            match mutation.owner() {
                kernel_model::CarrierOwner::Relation(relation) => Some(relation),
                _ => None,
            }
        }).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();
        self.revision_publication.notify_relations_published(&relations);
    }
}

impl DurableRuntime<kernel_revision::RowlessRevisionCandidate> {
    /// Publish a new causal effect which retires exactly the occurrences
    /// created by the current relation-only HEAD. This intentionally refuses
    /// reinstatement, replacement, object/mixed state and historical rebase.
    pub fn commit_source_head_create_inverse642(
        &self,
        transaction_id: ClientTransactionId,
        original_effect_id: u128,
        original_target: RevisionId,
        original_count: usize,
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        self.commit_source_head_relation_inverse643(
            transaction_id, original_effect_id, original_target, original_count,
            SourceHeadInverseMode643::Retire,
        )
    }

    pub fn commit_source_head_delete_inverse643(
        &self,
        transaction_id: ClientTransactionId,
        original_effect_id: u128,
        original_target: RevisionId,
        original_count: usize,
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        self.commit_source_head_relation_inverse643(
            transaction_id, original_effect_id, original_target, original_count,
            SourceHeadInverseMode643::Reinstate,
        )
    }

    /// Inverts one native HEAD whose source-issued Carrier contains both
    /// Create and Delete, binding the retry to their exact original causal
    /// occurrences rather than merely to an equal-value Bag delta.
    pub fn commit_source_head_mixed_inverse965(
        &self,
        transaction_id: ClientTransactionId,
        original_effect_id: u128,
        original_target: RevisionId,
        original_count: usize,
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        self.commit_source_head_relation_inverse643(
            transaction_id, original_effect_id, original_target, original_count,
            SourceHeadInverseMode643::Mixed,
        )
    }


}

impl DurableRuntime<kernel_revision::RowlessRevisionCandidate> {
    /// Compile a retained migration chain against the single pinned native authority.
    /// No full Revision or independent migration catalogue is constructed.
    pub fn current_schema_bridge_native530(
        &self,
        requested: kernel_types::SchemaRevisionId,
    ) -> Result<Option<CurrentSchemaBridge>, DurableRuntimeCommitError> {
        let pinned = self.snapshot()?;
        let target = pinned.source_semantic_context460().clone();
        let authority = Arc::clone(&pinned.root().historical.retained_epoch_authority);
        let epochs = pinned.root().historical.retained_schema_epochs.values()
            .cloned().collect::<Vec<_>>();
        if !unique_numeric_schema_source(requested, &target,
            epochs.iter().map(|epoch| epoch.source_context.as_ref())) {
            return Ok(None);
        }
        if target.schema.revision == requested {
            return Ok(CurrentSchemaBridge::new(target.clone(), target, Vec::new()));
        }
        let Some(start) = epochs.iter().position(|epoch| epoch.source_context.schema.revision == requested) else {
            return Ok(None);
        };
        let source = epochs[start].source_context.as_ref().clone();
        let mut context = source.clone();
        let mut steps = Vec::new();
        for epoch in epochs.into_iter().skip(start) {
            if epoch.source_context.as_ref() != &context { return Ok(None); }
            let verified = epoch.program.verify(&context, &self.registry)
                .map_err(DurableRuntimeCommitError::MigrationTransport)?;
            let bridge = kernel_transport::SchemaBridge::from_shared_verified_transport(Arc::new(verified));
            context = bridge.target().clone();
            steps.push(bridge);
            if context == target {
                let live = self.snapshot()?;
                if !Arc::ptr_eq(&live.root().historical.retained_epoch_authority, &authority)
                    || live.source_semantic_context460() != &target
                { return Ok(None); }
                return Ok(CurrentSchemaBridge::new(source, target, steps));
            }
        }
        Ok(None)
    }
}

/// An ephemeral cursor certified once against the original authoritative
/// durable frontier. Its state cannot publish or certify WAL retirement.
#[derive(Debug, Clone)]
pub struct NativeSourceWatchCursor934 {
    target: kernel_types::RevisionId,
    next: kernel_types::RevisionId,
    observed_head: kernel_types::RevisionId,
    remaining: usize,
}

impl NativeSourceWatchCursor934 {
    #[must_use]
    pub const fn target(&self) -> kernel_types::RevisionId { self.target }
    #[must_use]
    pub const fn remaining(&self) -> usize { self.remaining }
    #[must_use]
    pub const fn complete(&self) -> bool { self.remaining == 0 }
}

impl DurableRuntime<kernel_revision::RowlessRevisionCandidate> {
    fn validate_live_watch_root934(
        &self,
        pinned: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
        store: &DurableRevisionStore,
    ) -> Result<(), DurabilityError> {
        let live = self.cell.snapshot().map_err(|_| DurabilityError::Protocol {
            offset: 0,
            reason: "native watch cannot pin live source root",
        })?;
        if store.requires_recovery()
            || !Arc::ptr_eq(&live.root, &pinned.root)
            || store.durable_head() != pinned.root().revision.id()
            || pinned.root().physical.revision() != pinned.root().revision.id()
            || pinned.root().physical.semantic_context() != pinned.root().revision.semantic_context()
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "native watch cursor requires exact live durable Physical/B1 root",
            });
        }
        Ok(())
    }

    /// Linearize the read at the exact live root, then release the mutex before
    /// traversal. Later pages acquire a fresh cut and check its coverage floor.
    fn pin_live_watch_history1239(
        &self, pinned: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
    ) -> Result<kernel_durability::PinnedCausalLedgerH0007, DurabilityError> {
        let store = self.durability.lock_supported1098().map_err(|_| DurabilityError::Poisoned)?;
        self.validate_live_watch_root934(pinned, &store)?;
        Ok(store.pin_causal_history1239())
    }

    /// Certifies an entire primary ordered lineage once, retaining only an
    /// endpoint and count. The original durable BTreeMap is the read index.
    pub fn begin_source_watch_cursor934(
        &self,
        pinned: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
        source: kernel_types::RevisionId,
    ) -> Result<NativeSourceWatchCursor934, DurabilityError> {
        let history = self.pin_live_watch_history1239(pinned)?;
        let target = pinned.root().revision.id();
        let count = history.read1239().certify_watch_forward_lineage934(source, target)?
            .ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "native watch cannot certify ordered, unambiguous retained lineage",
            })?;
        Ok(NativeSourceWatchCursor934 { target, next: source, observed_head: target, remaining: count })
    }

    pub fn source_watch_causal_floor935(
        &self,
        pinned: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
    ) -> Result<kernel_types::RevisionId, DurabilityError> {
        let store = self.durability.lock_supported1098().map_err(|_| DurabilityError::Poisoned)?;
        self.validate_live_watch_root934(pinned, &store)?;
        Ok(store.causal_coverage_root())
    }

    /// A bounded forward page from a previously certified original-source
    /// lineage. No historical DTOs beyond this page are retained or decoded.
    pub fn source_watch_page934(
        &self,
        pinned: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
        cursor: &mut NativeSourceWatchCursor934,
        page_size: usize,
    ) -> Result<Vec<RuntimeHistoryEffect>, DurabilityError> {
        self.source_watch_page_checked1086(pinned, cursor, page_size, None)
    }

    /// Only a definitionally equivalent schema step with exact passthrough
    /// of every observed relation can be consumed as a zero-row Watch event.
    /// The proof is issued from the original WAL record and retained epoch.
    pub fn source_migratable_watch_page1086(
        &self,
        pinned: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
        cursor: &mut NativeSourceWatchCursor934,
        page_size: usize,
        original: &kernel_schema::SemanticContext,
        relations: &BTreeSet<SemanticId>,
    ) -> Result<Vec<RuntimeHistoryEffect>, DurabilityError> {
        self.source_watch_page_checked1086(pinned, cursor, page_size, Some((original, relations)))
    }

    fn source_watch_page_checked1086(
        &self,
        pinned: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
        cursor: &mut NativeSourceWatchCursor934,
        page_size: usize,
        migration: Option<(&kernel_schema::SemanticContext, &BTreeSet<SemanticId>)>,
    ) -> Result<Vec<RuntimeHistoryEffect>, DurabilityError> {
        let history = self.pin_live_watch_history1239(pinned)?;
        let read = history.read1239();
        if cursor.next < read.coverage_root()
            || cursor.target < read.coverage_root()
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "native watch buffered page cursor precedes retained causal coverage",
            });
        }
        if cursor.complete() { return Ok(Vec::new()); }
        let head = pinned.root().revision.id();
        if cursor.observed_head != head {
            if read.certify_watch_forward_lineage934(cursor.observed_head, head)?.is_none() {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "native watch live head diverged from last certified lineage",
                });
            }
        }
        let limit = page_size.clamp(1, 64);
        let records = read.watch_forward_page934(cursor.next, cursor.target, limit)?
            .ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "native watch page lost ordered original causal lineage",
            })?;
        if records.is_empty() || records.len() > cursor.remaining {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "native watch page violates certified remaining transition count",
            });
        }
        let next = records.last().expect("nonempty page").target_revision;
        if records.len() == cursor.remaining && next != cursor.target {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "native watch certified endpoint has no retained terminal record",
            });
        }
        if let Some((original, relations)) = migration {
            let invalid = || DurabilityError::Protocol { offset: 0,
                reason: "migratable watch has no exact schema-neutral passthrough proof" };
            for record in &records {
                let DurableTransactionIntent::SchemaMigration { program, .. } = &record.intent else { continue; };
                let epoch = pinned.root().historical.retained_schema_epochs.get(&record.source_revision)
                    .ok_or_else(invalid)?;
                if epoch.effect_id != record.id.0 || epoch.target_revision != record.target_revision
                    || &epoch.program != program || !epoch.source_context.definitionally_equivalent(original)
                    || !program.target().definitionally_equivalent(original) {
                    return Err(invalid());
                }
                let transport = program.verify(&epoch.source_context, &self.registry).map_err(|_| invalid())?;
                if !relations.iter().all(|relation| matches!(transport.relation_slice(*relation),
                    Some(kernel_transport::MigrationRelationSlice::Passthrough { relation: source }) if source == *relation)) {
                    return Err(invalid());
                }
            }
        }
        let effects = records.iter().map(|record| RuntimeHistoryEffect::from_durable(record)).collect();
        cursor.next = next;
        cursor.observed_head = head;
        cursor.remaining -= records.len();
        Ok(effects)
    }

    pub fn source_causal_history639(
        &self,
        pinned: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
    ) -> Result<Vec<RuntimeSourceCausalReceipt639>, DurabilityError> {
        let store = self.durability.lock_supported1098().map_err(|_| DurabilityError::Poisoned)?;
        let live = self.cell.snapshot().map_err(|_| DurabilityError::Protocol {
            offset: 0,
            reason: "source causal history cannot pin the live Physical/B1 root",
        })?;
        if store.requires_recovery()
            || !Arc::ptr_eq(&live.root, &pinned.root)
            || store.durable_head() != pinned.root().revision.id()
            || pinned.root().physical.revision() != pinned.root().revision.id()
            || pinned.root().physical.semantic_context() != pinned.root().revision.semantic_context()
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "causal history receipt requires the current exact source-native root",
            });
        }
        let history = store.pin_causal_history1239();
        drop(store);
        let receipts = history.read1239().project_revision_effect_ideal639(
            pinned.root().revision.id(),
            |record| {
                let kind = match record.kind() {
                    DurableEffectKind::RelationData => RuntimeHistoryEffectKind::RelationData,
                    DurableEffectKind::RelationRewrite => RuntimeHistoryEffectKind::RelationRewrite,
                    DurableEffectKind::RelationResolution => RuntimeHistoryEffectKind::RelationResolution,
                    DurableEffectKind::MixedRevision => RuntimeHistoryEffectKind::MixedRevision,
                    DurableEffectKind::FullRevision => RuntimeHistoryEffectKind::FullRevision,
                    DurableEffectKind::SchemaMigration => RuntimeHistoryEffectKind::SchemaMigration,
                };
                RuntimeSourceCausalReceipt639 {
                    effect_id: record.id.0,
                    prerequisites: record.prerequisites.iter().map(|id| id.0).collect(),
                    transaction_id: record.transaction_id,
                    source_revision: record.source_revision,
                    target_revision: record.target_revision,
                    kind,
                }
            },
        )?.ok_or(DurabilityError::Protocol {
            offset: 0,
            reason: "source-native revision is outside the exact retained causal ideal",
        })?;
        if receipts.iter().any(|receipt| receipt.target_revision > pinned.root().revision.id()) {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "causal history contains a future revision relative to its pinned source",
            });
        }
        Ok(receipts)
    }
}

impl DurableRuntime<kernel_revision::RowlessRevisionCandidate> {
    /// Rechecks the same immutable source and durable history under the
    /// durability lock. This is an observation, not a publication capability.
    pub(crate) fn certify_issued_historical_epoch_binding625(
        &self,
        binding: &SourceHistoricalEpochBinding625,
    ) -> Result<(), DurabilityError> {
        let store = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        let live = self.cell.snapshot().map_err(|_| DurabilityError::Protocol {
            offset: 0,
            reason: "cannot repin historical Γ source root",
        })?;
        if !Arc::ptr_eq(&live.root, &binding.pinned.root) {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "historical Γ binding refers to a different published root",
            });
        }
        binding.certify_against625(&store)
    }

    /// Certifies the correspondence of the immutable live Γ roots, durable
    /// schema anchors, and canonical committed WAL effect identities.
    /// Does not claim a serializable or restorable HistoricalEpochCut.
    pub(crate) fn issue_source_historical_epoch_binding625(
        &self,
    ) -> Result<SourceHistoricalEpochBinding625, DurabilityError> {
        let store = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        let pinned = self.cell.snapshot().map_err(|_| DurabilityError::Protocol {
            offset: 0,
            reason: "cannot pin source root for retained historical Γ",
        })?;
        let anchors = store.historical_epoch_anchors().values().copied().collect();
        let binding = SourceHistoricalEpochBinding625 { pinned, anchors };
        binding.certify_against625(&store)?;
        Ok(binding)
    }
}



/// Immutable, structurally shared *content* cut of all retained Γ families.
/// Every map remains owned by the pinned root; this read-only candidate neither
/// serializes those maps nor authorizes WAL compaction.
#[derive(Debug, Clone)]
pub(crate) struct SourceHistoricalEpochContent626 {
    binding: SourceHistoricalEpochBinding625,
    indices: BTreeMap<RevisionId, RuntimeRetainedEpochIndex>,
}

impl RuntimeRetainedEpochIndex {
    fn certifies_rebuilt_observations691(
        &self,
        rebuilt: &Self,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> bool {
        if self.observations != rebuilt.observations
            || self.joint_observation_groups != rebuilt.joint_observation_groups
            || self.relational_observations.len() != rebuilt.relational_observations.len()
            || self.relational_capsule_keys.len() != rebuilt.relational_capsule_keys.len()
            || self.relational_routes != rebuilt.relational_routes
            || self.relational_capsules.len() != rebuilt.relational_capsules.len()
        {
            return false;
        }
        let mut correspondence = BTreeMap::<u32, u32>::new();
        let mut claimed = BTreeSet::new();
        for (key, issued_refs) in self.relational_capsule_keys.iter() {
            let Some(rebuilt_refs) = rebuilt.relational_capsule_keys.get(key) else {
                return false;
            };
            if issued_refs.is_empty() || issued_refs.len() != rebuilt_refs.len() {
                return false;
            }
            for &issued_ref in issued_refs {
                let Some(issued) = self.relational_capsules.get(&issued_ref) else {
                    return false;
                };
                let mut matching = rebuilt_refs.iter().copied().filter(|rebuilt_ref| {
                    rebuilt.relational_capsules.get(rebuilt_ref)
                        .is_some_and(|candidate| {
                            issued.certifies_exact_shared_continuation691(candidate, registry)
                        })
                });
                let Some(rebuilt_ref) = matching.next() else {
                    return false;
                };
                if matching.next().is_some()
                    || correspondence.insert(issued_ref, rebuilt_ref).is_some()
                    || !claimed.insert(rebuilt_ref)
                {
                    return false;
                }
            }
        }
        if correspondence.len() != self.relational_capsules.len()
            || claimed.len() != rebuilt.relational_capsules.len()
        {
            return false;
        }
        self.relational_observations.iter().all(|(reference, issued)| {
            rebuilt.relational_observations.get(reference).is_some_and(|recovered| {
                correspondence.get(&issued.capsule_ref) == Some(&recovered.capsule_ref)
            })
        })
    }
}

impl SourceHistoricalEpochContent626 {
    fn certify_against626(&self, store: &DurableRevisionStore) -> Result<(), DurabilityError> {
        self.certify_authority1437(&HistoricalProofAuthority1437::live(store))
    }

    fn certify_authority1437(&self,authority:&HistoricalProofAuthority1437<'_>)->Result<(),DurabilityError>{
        self.binding.certify_authority1437(authority)?;
        let retained = &self.binding.pinned.root().historical.retained_schema_epochs;
        if self.indices.len() != retained.len() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "historical Γ content cut omits a retained epoch",
            });
        }
        for (&source_revision, epoch) in retained.iter() {
            let index = self.indices.get(&source_revision).ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "historical Γ content cut missing source epoch",
            })?;
            if index != &epoch.index {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "historical Γ content cut differs from pinned source",
                });
            }
            certify_retained_epoch_members626(index, source_revision, authority)?;
            certify_retained_relation_supports628(index, source_revision, &epoch.source_context)?;
            certify_retained_formation_observations627(index, source_revision, authority)?;
        }
        Ok(())
    }

    fn source_support_images662(
        &self,
    ) -> Result<BTreeMap<(RevisionId, SemanticId, RevisionId), Vec<u8>>, DurabilityError> {
        let mut images = BTreeMap::new();
        for (&epoch_revision, epoch) in &self.indices {
            for (&relation, timeline) in &epoch.relation_supports {
                for (support_revision,support) in timeline.iter1568(epoch.lineage_floor){
                    let source = kernel_query::SourceGammaSupportImage662::issue(support)
                        .map_err(|_| DurabilityError::Protocol {
                            offset: 0, reason: "historical Γ support cannot be certified from source",
                        })?;
                    let encoded = source.encode().map_err(|_| DurabilityError::Protocol {
                        offset: 0, reason: "historical Γ support has noncanonical identity",
                    })?;
                    let decoded = kernel_query::SourceGammaSupportImage662::decode(&encoded)
                        .map_err(|_| DurabilityError::Protocol {
                            offset: 0, reason: "historical Γ support image is not independently decodable",
                        })?;
                    if !decoded.certify_source(support).map_err(|_| DurabilityError::Protocol {
                        offset: 0, reason: "historical Γ support source reissue failed",
                    })? {
                        return Err(DurabilityError::Protocol {
                            offset: 0, reason: "historical Γ source identity mismatch",
                        });
                    }
                    images.insert((epoch_revision, relation, support_revision), encoded);
                }
            }
        }
        Ok(images)
    }

    #[cfg(test)]
    pub(crate) fn same_historical_content659(&self, other: &Self) -> bool {
        self.indices == other.indices
            && self.binding.anchors == other.binding.anchors
            && self.binding.pinned.root().revision.id()
                == other.binding.pinned.root().revision.id()
    }

    #[cfg(test)]
    pub(crate) fn epoch_count626(&self) -> usize {
        self.indices.len()
    }

    #[cfg(test)]
    pub(crate) fn corrupt_exact_effect626(&mut self) {
        if let Some((&source, index)) = self.indices.iter_mut().next() {
            index.exact_effects.insert(source, u128::MAX);
        }
    }

    #[cfg(test)]
    pub(crate) fn corrupt_guard_value627(&mut self) {
        for index in self.indices.values_mut() {
            for (coordinate, timeline) in index.observations.iter() {
                if let Some((&revision, original)) = timeline.iter().find(|(_, entry)| entry.exact_value.is_some()) {
                    let mut changed = timeline.clone();
                    let mut substituted = original.clone();
                    substituted.exact_value = Some(Value::Unit);
                    changed.insert(revision, substituted);
                    index.observations.insert(coordinate.clone(), changed);
                    return;
                }
            }
        }
        panic!("expected a retained exact field guard");
    }

    #[cfg(test)]
    pub(crate) fn omit_group_backref627(&mut self) {
        for index in self.indices.values_mut() {
            for (coordinate, timeline) in index.observations.iter() {
                if let Some((&revision, original)) = timeline.iter()
                    .find(|(_, observation)| !observation.joint_group_ids.is_empty())
                {
                    let mut replacement = original.clone();
                    replacement.joint_group_ids.clear();
                    let mut changed = timeline.clone();
                    changed.insert(revision, replacement);
                    index.observations.insert(coordinate.clone(), changed);
                    return;
                }
            }
        }
        panic!("expected a joint observation group");
    }

    #[cfg(test)]
    pub(crate) fn alias_relation_support628(&mut self) {
        for index in self.indices.values_mut() {
            if let Some((&relation, timeline)) = index.relation_supports.iter().next() {
                let alias = SemanticId::new(relation.raw().checked_add(1).unwrap());
                index.relation_supports.insert(alias, timeline.clone());
                return;
            }
        }
        panic!("expected a retained relation support");
    }

    #[cfg(test)]
    pub(crate) fn omit_relation_support628(&mut self) {
        for index in self.indices.values_mut() {
            if let Some((&relation, _)) = index.relation_deltas.iter().next() {
                index.relation_supports.remove(&relation);
                return;
            }
        }
        panic!("expected an exact retained relation delta");
    }

    #[cfg(test)]
    pub(crate) fn corrupt_relation_receipt626(&mut self) {
        let index = self.indices.values_mut().next().expect("retained epoch");
        let (&relation, timeline) = index.relation_deltas.iter().next().expect("relation history");
        let (&revision, transition) = timeline.iter().next().expect("relation effect");
        let RuntimeIndexedRelationTransition::Pinned {
            receipt, relation: pinned_relation, source_revision, target_revision, result_type,
        } = transition;
        let mut fake = (**receipt).clone();
        fake.transaction_id = kernel_types::ClientTransactionId::new(u128::MAX);
        let mut changed = timeline.clone();
        changed.insert(revision, RuntimeIndexedRelationTransition::Pinned {
            receipt: Arc::new(fake), relation: *pinned_relation,
            source_revision: *source_revision, target_revision: *target_revision,
            result_type: result_type.clone(),
        });
        index.relation_deltas.insert(relation, changed);
    }
}

fn certify_retained_epoch_members626(
    index: &RuntimeRetainedEpochIndex,
    boundary: RevisionId,
    authority:&HistoricalProofAuthority1437<'_>,
) -> Result<(), DurabilityError> {
    let invalid = || DurabilityError::Protocol {
        offset: 0,
        reason: "historical Γ member lacks exact causal receipt or internal reference",
    };
    if index.lineage_floor.is_some_and(|floor| floor > boundary) {
        return Err(invalid());
    }
    let exact_effect = |revision: RevisionId, id: u128| {
        let effect = authority.revision_effect_record(kernel_change::RevisionEffectId(id))
            .ok_or_else(invalid)?;
        if effect.validate_identity().is_err()
            || effect.target_revision != revision
            || revision > boundary
        {
            return Err(invalid());
        }
        Ok::<_, DurabilityError>(effect)
    };
    for (&revision, &id) in index.exact_effects.iter() {
        exact_effect(revision, id)?;
    }
    for (_, timeline) in index.relation_supports.iter() {
        for (revision,_) in timeline.iter1568(index.lineage_floor) {
            if revision > boundary {
                return Err(invalid());
            }
        }
    }
    for (&relation, timeline) in index.relation_deltas.iter() {
        for (&revision, transition) in timeline.iter() {
            let RuntimeIndexedRelationTransition::Pinned {
                receipt, relation: pinned_relation, source_revision,
                target_revision, ..
            } = transition;
            let canonical = exact_effect(revision, receipt.id.0)?;
            if *pinned_relation != relation
                || *target_revision != revision
                || *source_revision != canonical.source_revision
                || receipt.as_ref() != canonical
            {
                return Err(invalid());
            }
        }
    }
    // Every directory member was certified against the durable receipt above.
    // Timelines carry only revision foreign keys, never independent effect IDs.
    for timeline in index.writes.timelines1703() {
        if !timeline.all_revisions_admitted(&index.exact_effects) {
            return Err(invalid());
        }
    }
    for (_, timeline) in index.observations.iter() {
        for (&revision, observation) in timeline.iter() {
            exact_effect(revision, observation.effect_id)?;
            for &group_id in &observation.joint_group_ids {
                if !index.joint_observation_groups.contains_key(&(observation.effect_id, group_id)) {
                    return Err(invalid());
                }
            }
        }
    }
    for (&(effect_id, group_id), group) in index.joint_observation_groups.iter() {
        if group.group_id != group_id {
            return Err(invalid());
        }
        let effect = authority.revision_effect_record(kernel_change::RevisionEffectId(effect_id))
            .ok_or_else(invalid)?;
        exact_effect(effect.target_revision, effect_id)?;
    }
    let mut referenced_capsules = BTreeSet::new();
    for ((revision, query_identity), capsule_refs) in index.relational_capsule_keys.iter() {
        if capsule_refs.is_empty() {
            return Err(invalid());
        }
        for &capsule_ref in capsule_refs {
            if !referenced_capsules.insert(capsule_ref) {
                return Err(invalid());
            }
            let capsule = index.relational_capsules.get(&capsule_ref).ok_or_else(invalid)?;
            let canonical = kernel_durability::canonical_rel_expr_identity(capsule.query())
                .map_err(|_| invalid())?;
            if capsule.revision() != *revision || canonical != *query_identity {
                return Err(invalid());
            }
        }
    }
    if referenced_capsules.len() != index.relational_capsules.len() {
        return Err(invalid());
    }
    for (&capsule_ref, capsule) in index.relational_capsules.iter() {
        let identity = kernel_durability::canonical_rel_expr_identity(capsule.query())
            .map_err(|_| invalid())?;
        if !index.relational_capsule_keys.get(&(capsule.revision(), identity))
            .is_some_and(|references| references.contains(&capsule_ref))
        {
            return Err(invalid());
        }
    }
    let mut verified_multi_root_effects704 = BTreeSet::new();
    let mut verified_mixed_effects707 = BTreeSet::new();
    for (&reference, observation) in index.relational_observations.iter() {
        let effect = authority.revision_effect_record(kernel_change::RevisionEffectId(reference.effect_id))
            .ok_or_else(invalid)?;
        exact_effect(effect.target_revision, reference.effect_id)?;
        if !index.relational_capsules.contains_key(&observation.capsule_ref) {
            return Err(invalid());
        }
        if effect.intent.relational_causal_observations().iter()
                .any(|persisted| persisted.multi_root_count_receipt703.is_some())
            && verified_multi_root_effects704.insert(reference.effect_id)
        {
            verify_multi_root_source_receipts703(
                effect.intent.relational_causal_observations(), |revision, relations| {
                    relations.iter().map(|relation| {
                        let support = index.support_at(revision, *relation)
                            .ok_or_else(invalid)?;
                        Ok((*relation, kernel_query::SourceGammaSupportImage662::issue(
                            support,
                        ).map_err(|_| invalid())?))
                    }).collect()
                },
            )?;
            let first_source = effect.intent.relational_causal_observations().iter()
                .find(|observation| observation.multi_root_count_receipt703
                    .is_some_and(|receipt| receipt.root_index == 0))
                .ok_or_else(invalid)?;
            let first_relation = *first_source.query.scan_relations().iter()
                .next().ok_or_else(invalid)?;
            let initial = first_source.multi_root_count_receipt703
                .ok_or_else(invalid)?.initial_revision;
            let context = index.support_at(initial, first_relation)
                .ok_or_else(invalid)?.semantic_context();
            verify_multi_root_source_replay704(
                effect.intent.relational_causal_observations(),
                |revision, relations| {
                    relations.iter().map(|relation| {
                        let support = index.support_at(revision, *relation)
                            .ok_or_else(invalid)?;
                        kernel_query::SourceGammaSupportImage662::issue(support)
                            .map_err(|_| invalid())
                    }).collect()
                },
                |initial, end, relations| index.relation_deltas_between(
                    initial, end, relations,
                ).ok_or_else(invalid),
                context, authority.registry,
            )?;
        }
        if effect.intent.relational_causal_observations().iter()
                .any(|persisted| persisted.mixed_count_sum_receipt707.is_some())
            && verified_mixed_effects707.insert(reference.effect_id)
        {
            let observations = effect.intent.relational_causal_observations();
            verify_mixed_count_sum_receipts707(observations, |revision, relations| {
                relations.iter().map(|relation| {
                    let support = index.support_at(revision, *relation).ok_or_else(invalid)?;
                    Ok((*relation, kernel_query::SourceGammaSupportImage662::issue(support)
                        .map_err(|_| invalid())?))
                }).collect()
            })?;
            let first = observations.iter().find(|item| item.mixed_count_sum_receipt707
                .is_some_and(|proof| proof.root_index == 0)).ok_or_else(invalid)?;
            let initial = first.mixed_count_sum_receipt707.ok_or_else(invalid)?.initial_revision;
            let relation = *first.query.scan_relations().iter().next().ok_or_else(invalid)?;
            let context = index.support_at(initial, relation).ok_or_else(invalid)?
                .semantic_context();
            verify_mixed_count_sum_replay707(
                observations,
                |revision, relations| relations.iter().map(|relation| {
                    let support = index.support_at(revision, *relation).ok_or_else(invalid)?;
                    kernel_query::SourceGammaSupportImage662::issue(support)
                        .map_err(|_| invalid())
                }).collect(),
                |initial, end, relations| index.relation_deltas_between(initial, end, relations)
                    .ok_or_else(invalid),
                context, authority.registry,
            )?;
        }
        for persisted in effect.intent.relational_causal_observations().iter()
            .filter(|persisted| persisted.observation_id == reference.observation_id)
        {
            if (persisted.multi_root_count_receipt703.is_some()
                || persisted.mixed_count_sum_receipt707.is_some())
                && !index.relational_capsules.get(&observation.capsule_ref)
                    .is_some_and(|capsule| capsule.revision() == persisted.observed_revision
                        && capsule.query() == &persisted.query
                        && capsule.source_transition_epoch692()
                            == persisted.source_transition_epoch.unwrap_or(0))
            { return Err(invalid()); }
            if let Some(expected) = persisted.plan_factor_count_commitment700 {
                if persisted.source_transition_epoch != Some(1)
                    || !persisted.intent_prefix.is_empty()
                    || !index.relational_capsules.get(&observation.capsule_ref)
                        .is_some_and(|capsule| capsule.revision() == persisted.observed_revision
                            && capsule.query() == &persisted.query)
                {
                    return Err(invalid());
                }
                let mut images = Vec::new();
                for relation in persisted.query.scan_relations() {
                    let support = index.support_at(persisted.observed_revision, relation)
                        .ok_or_else(invalid)?;
                    images.push((relation, kernel_query::SourceGammaSupportImage662::issue(support)
                        .map_err(|_| invalid())?));
                }
                if source_plan_factor_count_digest700(
                    &persisted.query, persisted.observed_revision, 1, &images,
                ).map_err(|_| invalid())? != expected {
                    return Err(invalid());
                }
            }
        }
    }
    for (&relation, timeline) in index.relational_routes.iter() {
        for (&revision, refs) in timeline.iter() {
            for reference in refs {
                let indexed = index.relational_observations.get(reference).ok_or_else(invalid)?;
                let capsule = index.relational_capsules.get(&indexed.capsule_ref).ok_or_else(invalid)?;
                let effect = exact_effect(revision, reference.effect_id)?;
                if effect.target_revision != revision || !capsule.source_relations().contains(&relation) {
                    return Err(invalid());
                }
            }
        }
    }
    Ok(())
}

fn certify_retained_relation_supports628(
    index: &RuntimeRetainedEpochIndex,
    boundary: RevisionId,
    context: &kernel_schema::SemanticContext,
) -> Result<(), DurabilityError> {
    let invalid = || DurabilityError::Protocol {
        offset: 0,
        reason: "historical Γ relation support does not match its source schema or transition",
    };
    let support_at=|relation,revision|index.support_at(revision,relation);
    for (&relation, timeline) in index.relation_supports.iter() {
        let definition = context.schema.relation(relation).ok_or_else(invalid)?;
        let expected = kernel_query::RelType {
            columns: definition.columns.clone(),
            semantics: definition.semantics.clone(),
        };
        if timeline.len1568()==0 {
            return Err(invalid());
        }
        for (revision,witness) in timeline.iter1568(index.lineage_floor) {
            if revision > boundary
                || index.lineage_floor.is_some_and(|floor| revision < floor)
                || witness.relation() != relation
                || witness.result_type() != &expected
                || witness.semantic_context() != context
            {
                return Err(invalid());
            }
        }
    }
    for (&relation, timeline) in index.relation_deltas.iter() {
        for (&revision, transition) in timeline.iter() {
            let RuntimeIndexedRelationTransition::Pinned {
                receipt, source_revision, target_revision, result_type, ..
            } = transition;
            if *target_revision != revision
                || !index.exact_effects.get(&revision).is_some_and(|id| *id == receipt.id.0)
                || !support_at(relation, *source_revision)
                    .is_some_and(|witness| witness.result_type() == result_type.as_ref())
                || !support_at(relation, revision)
                    .is_some_and(|witness| witness.result_type() == result_type.as_ref())
            {
                return Err(invalid());
            }
        }
    }
    Ok(())
}

fn certify_retained_formation_observations627(
    index: &RuntimeRetainedEpochIndex,
    boundary: RevisionId,
    authority:&HistoricalProofAuthority1437<'_>,
) -> Result<(), DurabilityError> {
    let invalid = || DurabilityError::Protocol {
        offset: 0,
        reason: "historical Γ observation disagrees with committed formation-world receipt",
    };
    for (coordinate, timeline) in index.observations.iter() {
        for (&revision, observation) in timeline.iter() {
            if revision > boundary {
                return Err(invalid());
            }
            let record = authority
                .revision_effect_record(kernel_change::RevisionEffectId(observation.effect_id))
                .ok_or_else(invalid)?;
            if record.target_revision != revision || record.validate_identity().is_err() {
                return Err(invalid());
            }
            let effect = RuntimeHistoryEffect::from_durable(record);
            let base_observation = effect.causal_observations.contains(coordinate);
            if !base_observation && observation.joint_group_ids.is_empty() {
                return Err(invalid());
            }
            if observation.exact_value != effect.causal_observation_values.get(coordinate).cloned()
                || observation.preservation_rule
                    != effect.causal_observation_predicates.get(coordinate).cloned()
            {
                return Err(invalid());
            }
            let mut unique_groups = BTreeSet::new();
            for &group_id in &observation.joint_group_ids {
                if !unique_groups.insert(group_id) {
                    return Err(invalid());
                }
                let group = index.joint_observation_groups
                    .get(&(observation.effect_id, group_id)).ok_or_else(invalid)?;
                let member = match coordinate {
                    RuntimeHistoryCoordinate::Field { owner, field } => {
                        *owner == group.owner && group.observed_fields.contains_key(field)
                    }
                    RuntimeHistoryCoordinate::ObjectField { relation, owner, field } => {
                        *relation == group.relation && *owner == group.owner
                            && group.observed_fields.contains_key(field)
                    }
                    _ => false,
                };
                if !member {
                    return Err(invalid());
                }
            }
        }
    }
    for (&(effect_id, group_id), group) in index.joint_observation_groups.iter() {
        let record = authority.revision_effect_record(kernel_change::RevisionEffectId(effect_id))
            .ok_or_else(invalid)?;
        if record.target_revision > boundary || record.validate_identity().is_err() {
            return Err(invalid());
        }
        let effect = RuntimeHistoryEffect::from_durable(record);
        if !effect.causal_observation_groups.iter().any(|original| original == group) {
            return Err(invalid());
        }
        for &field in group.observed_fields.keys() {
            for coordinate in [
                RuntimeHistoryCoordinate::Field { owner: group.owner, field },
                RuntimeHistoryCoordinate::ObjectField {
                    relation: group.relation, owner: group.owner, field,
                },
            ] {
                let observation = index.observations.get(&coordinate)
                    .and_then(|timeline| timeline.get(&record.target_revision))
                    .ok_or_else(invalid)?;
                if observation.effect_id != effect_id
                    || !observation.joint_group_ids.contains(&group_id)
                {
                    return Err(invalid());
                }
            }
        }
    }
    let mut routed_capsules = BTreeSet::new();
    for (&reference, observation) in index.relational_observations.iter() {
        let record = authority.revision_effect_record(kernel_change::RevisionEffectId(reference.effect_id))
            .ok_or_else(invalid)?;
        if record.target_revision > boundary || record.validate_identity().is_err() {
            return Err(invalid());
        }
        let capsule = index.relational_capsules.get(&observation.capsule_ref)
            .ok_or_else(invalid)?;
        let mut originals = record.intent.relational_causal_observations().iter()
            .filter(|original| original.observation_id == reference.observation_id);
        let original = originals.next().ok_or_else(invalid)?;
        // A prefix advances virtual Candidate time independently of committed
        // WAL time. Bind the original committed formation, not virtual time,
        // to the retained epoch; exact continuation is checked by cold replay.
        let relations = capsule.source_relations();
        let mut virtual_revision = original.observed_revision.raw();
        let mut prefix = original.intent_prefix.tail().map(Arc::as_ref);
        let mut trailing_unaffected = 0u64;
        let mut root_affected = false;
        while let Some(node) = prefix {
            virtual_revision = virtual_revision.checked_add(1).ok_or_else(invalid)?;
            if !root_affected {
                root_affected = node.relation_mutations.iter().any(|mutation| relations.contains(&mutation.relation));
                if !root_affected {
                    trailing_unaffected = trailing_unaffected.checked_add(1).ok_or_else(invalid)?;
                }
            }
            prefix = node.parent.as_deref();
        }
        // Forest root anchors remain at the last dependency frontier when
        // later prefix segments only advance unrelated virtual worlds.
        let root_revision = virtual_revision.checked_sub(trailing_unaffected).ok_or_else(invalid)?;
        if originals.next().is_some()
            || original.observed_revision > record.source_revision
            || (index.lineage_floor != Some(original.observed_revision)
                && !index.exact_effects.contains_key(&original.observed_revision))
            || original.query != *capsule.query()
            || RevisionId::new(root_revision) != capsule.revision()
            || original.source_transition_epoch.is_some_and(|epoch| epoch != capsule.source_transition_epoch692())
        {
            return Err(invalid());
        }
        routed_capsules.insert(observation.capsule_ref);
        for relation in relations {
            if !index.relational_routes.get(&relation)
                .and_then(|timeline| timeline.get(&record.target_revision))
                .is_some_and(|routes| routes.contains(&reference))
            {
                return Err(invalid());
            }
        }
    }
    if routed_capsules.len() != index.relational_capsules.len() {
        return Err(invalid());
    }
    for (&revision, &effect_id) in index.exact_effects.iter() {
        let record = authority.revision_effect_record(kernel_change::RevisionEffectId(effect_id))
            .ok_or_else(invalid)?;
        if record.target_revision != revision || record.validate_identity().is_err() {
            return Err(invalid());
        }
        let effect = RuntimeHistoryEffect::from_durable(record);
        for coordinate in &effect.causal_observations {
            let indexed = index.observations.get(coordinate)
                .and_then(|timeline| timeline.get(&revision))
                .ok_or_else(invalid)?;
            if indexed.effect_id != effect_id {
                return Err(invalid());
            }
        }
        for group in &effect.causal_observation_groups {
            if index.joint_observation_groups.get(&(effect_id, group.group_id)) != Some(group) {
                return Err(invalid());
            }
        }
        for observation in record.intent.relational_causal_observations() {
            if !index.relational_observations.contains_key(&RuntimeRelationalObservationRef {
                effect_id, observation_id: observation.observation_id,
            }) {
                return Err(invalid());
            }
        }
    }
    Ok(())
}

impl DurableRuntime<kernel_revision::RowlessRevisionCandidate> {
    pub(crate) fn issue_source_historical_epoch_content626(
        &self,
    ) -> Result<SourceHistoricalEpochContent626, DurabilityError> {
        let binding = self.issue_source_historical_epoch_binding625()?;
        let indices = binding.pinned.root().historical.retained_schema_epochs.iter()
            .map(|(&revision, epoch)| (revision, epoch.index.clone()))
            .collect();
        let cut = SourceHistoricalEpochContent626 { binding, indices };
        self.certify_issued_historical_epoch_content626(&cut)?;
        Ok(cut)
    }

    /// Pairs the exact live Γ content proof with independently restorable
    /// historical durability closures. This is a source-pinned preflight cut,
    /// not a checkpoint publisher or permission to discard any WAL generation.
    pub(crate) fn issue_source_historical_epoch_closures659(
        &self,
    ) -> Result<BTreeMap<kernel_change::RevisionEffectId, Vec<u8>>, DurabilityError> {
        let cut = self.issue_source_historical_epoch_content626()?;
        let mut store = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        let live = self.cell.snapshot().map_err(|_| DurabilityError::Protocol {
            offset: 0,
            reason: "cannot repin source for historical checkpoint closure",
        })?;
        if !Arc::ptr_eq(&live.root, &cut.binding.pinned.root) {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "historical closure cut belongs to a stale Γ root",
            });
        }
        cut.certify_against626(&store)?;
        let archived = store.issue_durable_historical_epoch_closures659()?;
        if archived.len() != cut.binding.anchors.len()
            || cut.binding.anchors.iter().any(|anchor| !archived.contains_key(&anchor.effect_id))
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "historical durability closure does not cover every certified Γ epoch",
            });
        }
        Ok(archived)
    }

    /// Source-pinned durability metadata preflight. The returned bytes can
    /// reconstruct the certified historical source material, but publication
    /// remains prohibited until the new generation independently restores Γ.
    pub(crate) fn issue_source_historical_generation_metadata660(
        &self,
    ) -> Result<Vec<u8>, DurabilityError> {
        let cut = self.issue_source_historical_epoch_content626()?;
        let mut store = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        let live = self.cell.snapshot().map_err(|_| DurabilityError::Protocol {
            offset: 0,
            reason: "cannot repin source for historical generation metadata",
        })?;
        if !Arc::ptr_eq(&live.root, &cut.binding.pinned.root) {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "historical generation metadata belongs to a stale Γ root",
            });
        }
        cut.certify_against626(&store)?;
        let closures = store.issue_durable_historical_epoch_closures659()?;
        if closures.len() != cut.binding.anchors.len()
            || cut.binding.anchors.iter().any(|anchor| !closures.contains_key(&anchor.effect_id))
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "historical metadata does not cover all certified Γ epochs",
            });
        }
        let bytes = store.issue_historical_generation_metadata660()?;
        store.certify_historical_generation_metadata660(&bytes)?;
        Ok(bytes)
    }

    pub(crate) fn certify_source_historical_generation_metadata660(
        &self,
        candidate: &[u8],
    ) -> Result<(), DurabilityError> {
        if self.issue_source_historical_generation_metadata660()? != candidate {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "historical generation metadata differs from source-certified Γ",
            });
        }
        Ok(())
    }

    pub(crate) fn certify_source_historical_epoch_closures659(
        &self,
        candidate: &BTreeMap<kernel_change::RevisionEffectId, Vec<u8>>,
    ) -> Result<(), DurabilityError> {
        let issued = self.issue_source_historical_epoch_closures659()?;
        if &issued != candidate {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "historical closure bytes differ from reissued source Γ and WAL cut",
            });
        }
        Ok(())
    }

    /// Exact tagged Γ-support images, pinned to the same source-certified
    /// historical epoch content. This is not a checkpoint publication token:
    /// nonrelation Γ coordinates still require their own archival contract.
    pub(crate) fn issue_source_historical_support_images662(
        &self,
    ) -> Result<BTreeMap<(RevisionId, SemanticId, RevisionId), Vec<u8>>, DurabilityError> {
        self.issue_source_historical_epoch_content626()?.source_support_images662()
    }

    pub(crate) fn certify_source_historical_support_images662(
        &self,
        candidate: &BTreeMap<(RevisionId, SemanticId, RevisionId), Vec<u8>>,
    ) -> Result<(), DurabilityError> {
        let issued = self.issue_source_historical_support_images662()?;
        if &issued != candidate {
            return Err(DurabilityError::Protocol {
                offset: 0, reason: "historical Γ support archive differs from exact pinned source",
            });
        }
        Ok(())
    }

    pub(crate) fn certify_issued_historical_epoch_content626(
        &self,
        cut: &SourceHistoricalEpochContent626,
    ) -> Result<(), DurabilityError> {
        let store = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        let live = self.cell.snapshot().map_err(|_| DurabilityError::Protocol {
            offset: 0,
            reason: "cannot repin source for historical Γ content cut",
        })?;
        if !Arc::ptr_eq(&live.root, &cut.binding.pinned.root) {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "historical Γ content cut belongs to a stale physical root",
            });
        }
        cut.certify_against626(&store)
    }
}


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ObjectFieldOccurrence436 {
    Existing(kernel_types::StableRowHandle),
    Born(kernel_types::StableRowHandle),
}

#[derive(Debug)]
struct ObjectFieldTransitionWitness435 {
    source_revision: RevisionId,
    object_relation: SemanticId,
    owner: kernel_types::EntityId,
    historical_id: kernel_types::EntityId,
    field: SemanticId,
    occurrence: ObjectFieldOccurrence436,
    physical_column: Option<usize>,
}

/// The Physical row carries a historical (typed) object identity, while the
/// nonrelation field holds the lifecycle identity. Compare those two worlds
/// through the *same canonical embedding*, including nested option values.
/// Historical-to-historical values are compared without conversion.
/// One provenance relation admits a semantic identity already in its
/// historical coordinate or the canonical typed lifecycle embedding. Both
/// cases remain certified by the same B1 occurrence and P08 delta receipt.
fn certified_object_identity_matches482(
    entity_type: SemanticId,
    historical: kernel_types::EntityId,
    lifecycle: kernel_types::EntityId,
) -> bool {
    historical == lifecycle
        || kernel_types::canonical_object_lifecycle_id(entity_type, historical) == lifecycle
}

fn certified_object_field_matches482(physical: &Value, semantic: &Value) -> bool {
    match (physical, semantic) {
        (Value::HistoricalEntityId { entity_type: physical_type, id: historical },
         Value::LiveEntityRef { entity_type: semantic_type, id: lifecycle }) => {
            physical_type == semantic_type && certified_object_identity_matches482(
                *physical_type, *historical, *lifecycle,
            )
        }
        (Value::Option(a), Value::Option(b)) => match (a.as_deref(), b.as_deref()) {
            (None, None) => true,
            (Some(a), Some(b)) => certified_object_field_matches482(a, b),
            _ => false,
        },
        _ => physical == semantic,
    }
}

fn physical_object_field_coordinate435(value: &Value) -> Value {
    match value {
        Value::LiveEntityRef { entity_type, id } => Value::HistoricalEntityId {
            entity_type: *entity_type,
            id: *id,
        },
        Value::Option(inner) => Value::Option(inner.as_ref().map(|value| {
            kernel_model::PayloadBox::new(physical_object_field_coordinate435(value))
        })),
        other => other.clone(),
    }
}

#[derive(Debug)]
pub(crate) struct IssuedPhysicalCheckpoint372 {
    pub(crate) root: Arc<crate::DirectRelationSetRoot>,
    pub(crate) semantic_context: kernel_schema::SemanticContext,
}

impl kernel_durability::SourceIssuedCheckpointRows for IssuedPhysicalCheckpoint372 {
    fn source_revision(&self) -> RevisionId {
        self.root.revision()
    }

    fn semantic_context(&self) -> &kernel_schema::SemanticContext {
        &self.semantic_context
    }

    fn visit_occurrences(
        &self,
        relation: SemanticId,
        visitor: &mut dyn FnMut(
            kernel_types::StableRowHandle,
            &[kernel_model::Value],
        ) -> Result<(), DurabilityError>,
    ) -> Result<(), DurabilityError> {
        let leaf = self
            .root
            .relation(relation)
            .ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "checkpoint relation missing from pinned physical root",
            })?;
        let reader = self
            .root
            .read_relation_epoch320(relation, leaf.layout())
            .map_err(|_| DurabilityError::Protocol {
                offset: 0,
                reason: "checkpoint relation failed physical source admission",
            })?;
        let mut handles = leaf.occurrence().iter_occurrence_handles_in_logical_order();
        let mut issued_error = None;
        let result = reader.visit_logical_rows(&mut |row| {
            let Some(handle) = handles.next() else {
                return Err(kernel_query::RelQueryError::InvalidRevisionTransition);
            };
            if let Err(error) = visitor(handle, row) {
                issued_error = Some(error);
                return Err(kernel_query::RelQueryError::InvalidRevisionTransition);
            }
            Ok(())
        });
        if let Some(error) = issued_error {
            return Err(error);
        }
        if result.is_err() || handles.next().is_some() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "checkpoint physical cursor and occurrence handle cardinalities differ",
            });
        }
        Ok(())
    }

    fn visit_handles(
        &self,
        relation: SemanticId,
        visitor: &mut dyn FnMut(kernel_types::StableRowHandle) -> Result<(), DurabilityError>,
    ) -> Result<(), DurabilityError> {
        let leaf = self
            .root
            .relation(relation)
            .ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "checkpoint relation missing from pinned physical root",
            })?;
        for handle in leaf.occurrence().iter_occurrence_handles_in_logical_order() {
            visitor(handle)?;
        }
        Ok(())
    }

    fn certify_physical_image762(
        &self, image: &kernel_durability::DurablePhysicalCheckpointImage,
    ) -> Result<(), DurabilityError> {
        let actual = self.root.durable_physical_images324()
            .map_err(|_| DurabilityError::Protocol { offset: 0,
                reason: "native B1 issuer could not reconstruct Physical image" })?;
        if image.revision != self.root.revision()
            || image.schema_revision != self.semantic_context.schema.revision
            || self.root.semantic_context() != &self.semantic_context
            || image.relations != actual
        {
            return Err(DurabilityError::Protocol { offset: 0,
                reason: "native B1 issuer Physical image mismatch" });
        }
        Ok(())
    }

}


/// Audit-only account of checkpoint admission and subsequent WAL continuation.
/// The persisted cores belong to `checkpoint_revision`, not to `head_revision`.
/// This receipt does not grant authority to resume: only the runtime's private
/// weak-root/generation permit can authorize publishing rebuilt derivatives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowlessRecoveryScope591 {
    pub checkpoint_revision: RevisionId,
    pub head_revision: RevisionId,
    pub checkpoint_artifacts: PhysicalRecoveryReport,
    pub head_bound_deferred_intent: Vec<kernel_durability::DurablePhysicalArtifactSpec>,
}

impl RowlessRecoveryScope591 {
    #[must_use]
    pub fn has_wal_continuation(&self) -> bool {
        self.head_revision != self.checkpoint_revision
    }
}

#[derive(Debug)]
struct RowlessDeferredAuthority589 {
    source: std::sync::Weak<RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>>,
    generation: u64,
    recipes: Vec<kernel_durability::DurablePhysicalArtifactSpec>,
}

impl RowlessDeferredAuthority589 {
    fn issue(
        cell: &RuntimeRevisionCell<kernel_revision::RowlessRevisionCandidate>,
        report: &PhysicalRecoveryReport,
        generation: u64,
    ) -> Result<Option<Self>, PhysicalExecutionError> {
        let recipes = report.deferred_advisor_artifacts();
        if recipes.is_empty() { return Ok(None); }
        let snapshot = cell.snapshot()?;
        Ok(Some(Self {
            source: Arc::downgrade(&snapshot.root), generation, recipes,
        }))
    }
}

/// Rebind only the *intent* to rebuild an advisor derivative, never its
/// checkpoint keys or physical handles. The checkpoint cores were independently
/// admitted before replay; every intervening WAL transition must be a native
/// Carrier transition, and the target root is the sole authority for rebuild.
/// An actual schema/full replacement is an opaque boundary and cannot inherit
/// the checkpoint's advisor intent, even if a later schema looks identical.
fn certify_deferred_head_rebind590(
    checkpoint_context: &kernel_schema::SemanticContext,
    head: &RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,
    scan: &kernel_durability::RecoveryScan,
    deferred: &[kernel_durability::DurablePhysicalArtifactSpec],
    registry: &kernel_semantics::SemanticRegistry,
) -> bool {
    use kernel_durability::DurableRevisionChange as Change;
    use kernel_durability::DurablePhysicalArtifactSpec as Spec;
    if deferred.is_empty()
        || scan.committed().is_empty()
        || head.revision.semantic_context() != checkpoint_context
        || head.physical.semantic_context() != checkpoint_context
        || head.physical.revision() != head.revision.id()
        || !head.source_epoch_token403.certifies(&head.physical)
        || !scan.committed().iter().all(|item| matches!(
            item.descriptor.change,
            Change::RelationData { carrier_effect: Some(_), .. }
                | Change::MixedRevision { carrier_effect: Some(_), .. }
        ))
    {
        return false;
    }
    let mut checked = std::collections::BTreeSet::new();
    for recipe in deferred {
        if !crate::recovery::durable_physical_artifact_is_advisor_managed(recipe) {
            return false;
        }
        let (relation, key_parts) = match recipe {
            Spec::I64Index { relation, key_column, equivalence, .. } => (
                *relation,
                vec![kernel_durability::DurableSemanticKeyPart {
                    column: *key_column, equivalence: *equivalence,
                }],
            ),
            Spec::SemanticQuotientFactor { relation, key_parts, .. }
            | Spec::SemanticStatistics { relation, key_parts, .. }
            | Spec::ObservableAtom { relation, key_parts, .. } => (*relation, key_parts.clone()),
            Spec::RelationLayout { .. } => return false,
        };
        let Some(leaf) = head.physical.relation(relation) else { return false; };
        let Ok(binding) = crate::recovery::recovered_semantic_index_binding(
            relation, leaf.layout(), &key_parts,
        ) else { return false; };
        let type_ok = match recipe {
            Spec::I64Index { key_column, equivalence, .. } => {
                let column_ok = checkpoint_context.schema.relation(relation)
                    .and_then(|definition| definition.columns.get(*key_column))
                    .is_some_and(|t| matches!(t, kernel_schema::TypeExpr::Scalar(kernel_schema::ScalarType::I64)));
                column_ok && registry.resolve_primitive_equivalence(checkpoint_context, *equivalence)
                    .ok().flatten().is_some_and(|eq| matches!(
                        eq.bind_right(&kernel_model::Value::I64(0)),
                        Ok(kernel_semantics::BoundPrimitivePredicate::I64(_))
                    ))
            }
            Spec::SemanticStatistics { .. } => {
                crate::semantic_key::resolve_primitive_semantic_index_binding(
                    &binding, checkpoint_context, registry,
                ).is_ok()
            }
            _ => {
                crate::semantic_key::resolve_semantic_key_binding(
                    &binding, checkpoint_context, registry,
                ).is_ok()
                    && crate::semantic_key::semantic_key_structural_definitions_for_equivalences(
                        binding.key_parts.iter().map(|part| part.equivalence),
                        checkpoint_context, registry,
                    ).is_ok()
            }
        };
        if !type_ok { return false; }
        if checked.insert(relation) {
            let Ok(reader) = head.physical.read_relation_epoch320(relation, leaf.layout()) else {
                return false;
            };
            let mut handles = leaf.occurrence().iter_occurrence_handles_in_logical_order();
            if reader.visit_logical_rows(&mut |_| {
                handles.next().ok_or(kernel_query::RelQueryError::InvalidRevisionTransition)?;
                Ok(())
            }).is_err() || handles.next().is_some() {
                return false;
            }
        }
    }
    true
}

/// One checkpoint-local, source-verified exact artifact cut. The two digests
/// bind the authenticated persisted metadata and the admitted Physical
/// projection without retaining a second indexed root or copying core keys.
#[derive(Debug)]
struct VerifiedCoreCutWitness587 {
    revision: RevisionId,
    persisted_digest: [u8; 32],
    projected_digest: [u8; 32],
}

struct CoreCutDigestWriter587(sha2::Sha256);

impl std::hash::Hasher for CoreCutDigestWriter587 {
    fn finish(&self) -> u64 {
        use sha2::Digest;
        let bytes = self.0.clone().finalize();
        u64::from_le_bytes(bytes[..8].try_into().expect("SHA256 digest length"))
    }

    fn write(&mut self, bytes: &[u8]) {
        use sha2::Digest;
        self.0.update(bytes);
    }
}

fn core_cut_digest587(
    revision: RevisionId,
    recipes: &[kernel_durability::DurablePhysicalArtifactSpec],
    cores: &[kernel_durability::DurableArtifactCore],
) -> [u8; 32] {
    use sha2::Digest;
    use std::hash::{Hash, Hasher};
    let mut writer = CoreCutDigestWriter587(sha2::Sha256::new());
    writer.write(b"cfmd.rowless.verified-core-cut.587\0");
    revision.hash(&mut writer);
    recipes.hash(&mut writer);
    cores.hash(&mut writer);
    writer.0.finalize().into()
}

impl VerifiedCoreCutWitness587 {
    fn issue(
        root: &crate::DirectRelationSetRoot,
        original_recipes: &[kernel_durability::DurablePhysicalArtifactSpec],
        original_cores: &[kernel_durability::DurableArtifactCore],
    ) -> Result<Self, RuntimeRecoveryError> {
        let selected_recipes = root.durable_physical_artifact_specs176();
        let selected_cores = root.durable_artifact_cores176()?;
        // Projection may omit only advisor-owned derivations, never manual pins.
        if selected_recipes.iter().any(|recipe| !original_recipes.contains(recipe))
            || selected_cores.iter().any(|core| !original_cores.contains(core))
            || original_recipes.iter().any(|recipe| {
                !selected_recipes.contains(recipe)
                    && !crate::recovery::durable_physical_artifact_is_advisor_managed(recipe)
            })
        {
            return Err(PhysicalExecutionError::PhysicalTypeMismatch.into());
        }
        Ok(Self {
            revision: root.revision(),
            persisted_digest: core_cut_digest587(root.revision(), original_recipes, original_cores),
            projected_digest: core_cut_digest587(root.revision(), &selected_recipes, &selected_cores),
        })
    }

    fn certifies(
        &self,
        root: &crate::DirectRelationSetRoot,
        installed: &[kernel_durability::DurableArtifactCore],
        recipes: &[kernel_durability::DurablePhysicalArtifactSpec],
        cores: &[kernel_durability::DurableArtifactCore],
    ) -> bool {
        self.revision == root.revision()
            && core_cut_digest587(self.revision, recipes, cores) == self.persisted_digest
            && root.durable_artifact_cores176().is_ok_and(|actual| {
                actual == installed
                    && core_cut_digest587(
                        self.revision,
                        &root.durable_physical_artifact_specs176(),
                        &actual,
                    ) == self.projected_digest
            })
    }
}

/// The current immutable head itself issues its checkpoint lineage. B1 is the
/// sole handle/row owner; the sparse coordinate index is a verified projection
/// of old checkpoint Carriers and subsequent WAL Carrier effects.
#[derive(Debug)]
pub(crate) struct IssuedHeadLineage458 {
    rows: IssuedPhysicalCheckpoint372,
    births: CheckpointCarrierOrigins382,
    artifact_cores: Vec<kernel_durability::DurableArtifactCore>,
    original_verified_cut587: Option<VerifiedCoreCutWitness587>,
}

impl IssuedHeadLineage458 {
    pub(crate) fn physical_source1084(&self) -> &Arc<crate::DirectRelationSetRoot> {
        &self.rows.root
    }
}

impl kernel_durability::SourceIssuedCheckpointRows for IssuedHeadLineage458 {
    fn source_revision(&self) -> RevisionId { self.rows.root.revision() }
    fn semantic_context(&self) -> &kernel_schema::SemanticContext { &self.rows.semantic_context }
    fn visit_occurrences(&self, relation: SemanticId,
        visitor: &mut dyn FnMut(kernel_types::StableRowHandle, &[Value]) -> Result<(), DurabilityError>
    ) -> Result<(), DurabilityError> {
        kernel_durability::SourceIssuedCheckpointRows::visit_occurrences(&self.rows, relation, visitor)
    }
    fn visit_handles(&self, relation: SemanticId,
        visitor: &mut dyn FnMut(kernel_types::StableRowHandle) -> Result<(), DurabilityError>
    ) -> Result<(), DurabilityError> {
        kernel_durability::SourceIssuedCheckpointRows::visit_handles(&self.rows, relation, visitor)
    }
}

impl kernel_durability::SourceIssuedCheckpointLineage457 for IssuedHeadLineage458 {
    fn certify_physical_image457(
        &self, image: &kernel_durability::DurablePhysicalCheckpointImage,
    ) -> Result<(), DurabilityError> {
        let actual = self.rows.root.durable_physical_images324()
            .map_err(|_| DurabilityError::Protocol {offset: 0,
                reason: "live Physical root cannot issue checkpoint image"})?;
        if image.revision != self.rows.root.revision()
            || image.schema_revision != self.rows.semantic_context.schema.revision
            || image.relations != actual {
            return Err(DurabilityError::Protocol {offset: 0,
                reason: "checkpoint image differs from pinned DirectRelationSetRoot"});
        }
        Ok(())
    }
    fn certify_artifact_cut458(
        &self, recipes: &[kernel_durability::DurablePhysicalArtifactSpec],
        cores: &[kernel_durability::DurableArtifactCore],
    ) -> Result<(), DurabilityError> {
        let installed = self.rows.root.durable_physical_artifact_specs176();
        if recipes != installed.as_slice() || cores != self.artifact_cores.as_slice() {
            if !self.original_verified_cut587.as_ref().is_some_and(|witness| {
                witness.certifies(&self.rows.root, &self.artifact_cores, recipes, cores)
            }) {
                return Err(DurabilityError::Protocol { offset: 0,
                    reason: "derived artifact cut differs from pinned Physical authority" });
            }
        }
        Ok(())
    }
    fn certify_lineage457(&self) -> Result<(), DurabilityError> {
        if !Arc::ptr_eq(&self.rows.root, &self.births.head) {
            return Err(DurabilityError::Protocol { offset: 0, reason: "head B1 differs from certified Carrier lineage" });
        }
        for definition in self.rows.semantic_context.schema.relations() {
            self.visit_carrier_lineage457(definition.id, &mut |_, _, _| Ok(()))?;
        }
        Ok(())
    }
    fn visit_carrier_lineage457(&self, relation: SemanticId,
        visitor: &mut dyn FnMut(kernel_types::StableRowHandle, RevisionId,
            &[kernel_model::CarrierSemanticCoordinate]) -> Result<(), DurabilityError>,
    ) -> Result<(), DurabilityError> {
        let owner = self.births.relations.get(&relation).ok_or(DurabilityError::Protocol { offset: 0, reason: "missing relation lineage" })?;
        if !Arc::ptr_eq(&self.rows.root, &self.births.head) {
            return Err(DurabilityError::Protocol { offset: 0, reason: "foreign B1 lineage" });
        }
        kernel_durability::SourceIssuedCheckpointRows::visit_handles(self, relation, &mut |handle| {
            let birth = owner.births.get(handle);
            let coordinates = owner.coordinates.get(&handle).map_or(&[][..], |keys| keys.as_ref());
            if birth > self.rows.root.revision() {
                return Err(DurabilityError::Protocol {offset: 0,
                    reason: "Carrier birth after pinned checkpoint head"});
            }
            visitor(handle, birth, coordinates)
        })
    }
}

/// The current head already has independently admitted physical B1 handles.
/// Match every full-model occurrence against that pinned physical cursor and
/// retain *only* birth metadata at logical rank, never duplicate row values.
/// This is a consuming cut-over certificate, not a disk bootstrap fallback.
fn certify_live_head_origins384(
    source: &RuntimeRevisionSnapshot,
    physical: Arc<crate::DirectRelationSetRoot>,
    store: &DurableRevisionStore,
) -> Result<CheckpointCarrierOrigins382, RuntimeRecoveryError> {
    let revision = source.revision();
    let issued = IssuedPhysicalCheckpoint372 {
        root: Arc::clone(&physical),
        semantic_context: revision.semantic_context().clone(),
    };
    let checkpoint_id = store.checkpoint_revision()?.id();
    let mut origins = BTreeMap::new();
    // Existing Arc payloads only for births after the persisted checkpoint.
    // They are transient validation operands; none are retained by rowless owner.
    let mut later_rows = BTreeMap::new();
    for definition in revision.semantic_context().schema.relations() {
        let relation = definition.id;
        let relation_rows = revision.state().model.relations.get_shared(&relation);
        let mut expected = relation_rows.into_iter().flat_map(|rows| rows.iter());
        let mut rank = 0usize;
        let mut lineage = Vec::new();
        kernel_durability::SourceIssuedCheckpointRows::visit_occurrences(
            &issued,
            relation,
            &mut |handle, physical_row| {
                let row = expected.next().ok_or(DurabilityError::Protocol {
                    offset: 0,
                    reason: "head physical cursor has extra occurrence",
                })?;
                if row.as_slice() != physical_row {
                    return Err(DurabilityError::Protocol {
                        offset: 0,
                        reason: "head physical and semantic occurrence values differ",
                    });
                }
                if let Some(rows) = relation_rows.filter(|rows| rows.is_carrier_owned()) {
                    let carrier = rows.carrier_at(rank).ok_or(DurabilityError::Protocol {
                        offset: 0,
                        reason: "head Carrier missing at physical logical rank",
                    })?;
                    if carrier.occurrence() != handle
                        || carrier.owner() != kernel_model::CarrierOwner::Relation(relation)
                    {
                        return Err(DurabilityError::Protocol {
                            offset: 0,
                            reason: "head Carrier handle/owner differs from physical B1",
                        });
                    }
                    if carrier.source_revision() > checkpoint_id {
                        let owned =
                            carrier
                                .relation_row_arc()
                                .ok_or(DurabilityError::Protocol {
                                    offset: 0,
                                    reason: "later-born Carrier has no relation row payload",
                                })?;
                        if later_rows.insert((relation, handle), owned).is_some() {
                            return Err(DurabilityError::Protocol {
                                offset: 0,
                                reason: "duplicate later-born head Carrier handle",
                            });
                        }
                    }
                    lineage.push(kernel_durability::SourceNativeOccurrence {
                        source_revision: carrier.source_revision(),
                        handle,
                        coordinates: Arc::from(carrier.semantic_coordinates()),
                    });
                } else if revision.id() != checkpoint_id
                    || handle.slot != rank
                    || handle.generation != 0
                {
                    return Err(DurabilityError::Protocol {
                        offset: 0,
                        reason: "non-Carrier source lacks canonical head occurrence identity",
                    });
                }
                rank += 1;
                Ok(())
            },
        )?;
        if expected.next().is_some() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "head physical cursor is missing semantic occurrences",
            }
            .into());
        }
        if !lineage.is_empty() {
            origins.insert(relation, lineage);
        }
    }
    store.certify_live_carrier_origins384(&origins, &later_rows)?;
    CheckpointCarrierOrigins382::new(physical, origins)
}

/// Source-relative retirement of a persisted checkpoint older than the live
/// durable head. Read the *checkpoint epoch* physical image from the locked
/// generation, not the head physical root. Independently admit the logical
/// checkpoint stream before giving this source to the existing retirement
/// verifier. The recovered root is owned only by the rowless checkpoint.
fn issue_persisted_checkpoint_source385(
    store: &DurableRevisionStore,
) -> Result<Arc<IssuedPhysicalCheckpoint372>, RuntimeRecoveryError> {
    let directory = store.directory().ok_or(DurabilityError::Protocol {
        offset: 0,
        reason: "historical checkpoint retirement requires an independently persisted source",
    })?;
    let envelope = DurableRevisionStore::read_published_checkpoint_bootstrap378(directory)?;
    let expected = store
        .exact_physical_checkpoint188()
        .ok_or(DurabilityError::Protocol {
            offset: 0,
            reason: "historical checkpoint has no independently persisted physical image",
        })?;
    if envelope.proposal().revision() != store.checkpoint_revision()?.id()
        || envelope.physical() != expected
        || envelope.proposal().semantic_context() != store.checkpoint_revision()?.semantic_context()
    {
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: "persisted historical checkpoint differs from the locked durable owner",
        }
        .into());
    }
    let provisional = crate::DirectRelationSetRoot::recover_provisional_checkpoint378(
        envelope.proposal(),
        envelope.recipes(),
        &envelope.physical().relations,
        envelope.registry(),
    )?;
    let pinned = IssuedPhysicalCheckpoint372 {
        root: Arc::clone(provisional.candidate()),
        semantic_context: envelope.proposal().semantic_context().clone(),
    };
    let image = envelope.verify_source_native_admission390(directory, &pinned)?;
    let admitted = provisional.admit_native_scan_admission390(image)?;
    Ok(Arc::new(IssuedPhysicalCheckpoint372 {
        root: admitted.into_root(),
        semantic_context: pinned.semantic_context,
    }))
}

impl DurableRuntime {
    /// Consumes the legacy durable runtime after an independently verified
    /// source/physical binding. No second persistence backend is opened and no
    /// semantic relation payload is reconstructed for the successor cell.
    ///
    /// The durability store's checkpoint representation remains a separate
    /// migration obligation; this operation does not certify G07 or G08.
    pub fn into_rowless_authority(
        mut self,
    ) -> Result<DurableRuntime<kernel_revision::RowlessRevisionCandidate>, RuntimeRecoveryError>
    {
        if Arc::strong_count(&self.durability) != 1 {
            return Err(RuntimeRecoveryError::DurableHeadMismatch);
        }
        let (issued_checkpoint, certified_births) = {
            let source = self.cell.snapshot()?;
            let physical = source.physical_direct_root_arc_for_checkpoint372();
            let issued = Arc::new(IssuedPhysicalCheckpoint372 {
                root: physical,
                semantic_context: source.revision().semantic_context().clone(),
            });
            let store = self
                .durability
                .lock()
                .map_err(|_| DurabilityError::Poisoned)?;
            if store.requires_recovery() || source.revision_id() != store.durable_head() {
                return Err(RuntimeRecoveryError::DurableHeadMismatch);
            }
            let births = certify_live_head_origins384(&source, Arc::clone(&issued.root), &store)?;
            (issued, births)
        };
        let cell = std::mem::replace(
            &mut self.cell,
            RuntimeRevisionCell {
                root: RwLock::new(RuntimeRevisionCellState::RecoveryRequired),
            },
        );
        let rowless = cell.into_rowless_source_certified(&self.registry)?;
        {
            let mut store = self
                .durability
                .lock()
                .map_err(|_| DurabilityError::Poisoned)?;
            // A WAL-tail generation is not the persisted checkpoint epoch.
            // The historical checkpoint must retire against its own independently
            // admitted physical root, never against the current Serving B1.
            let checkpoint_source =
                if store.checkpoint_revision()?.id() == issued_checkpoint.root.revision() {
                    issued_checkpoint
                } else {
                    issue_persisted_checkpoint_source385(&store)?
                };
            store.retire_checkpoint_rows_from_source(checkpoint_source)?;
        }
        Ok(DurableRuntime {
            cell: rowless,
            durability: Arc::clone(&self.durability),
            registry: self.registry.clone(),
            revision_publication: Arc::clone(&self.revision_publication),
            schema_bridge_cache: Mutex::new(CurrentSchemaBridgeCache::default()),
            rowless_births: Mutex::new(Some(certified_births)),
            rowless_deferred_authority589: None,
            strict_serving_authority1023: None,
        })
    }
}

/// Extend the durable client-intent identity with an exact Γ transport guard.
/// Equal effects with different historical handle requirements are NOT the
/// same idempotent transaction, including after WAL recovery.
fn guard_digest_with_source_handles508(
    previous: Option<kernel_durability::ClientIntentGuardDigest>,
    transport: Option<SourceHandleTransport508<'_>>,
) -> Result<Option<kernel_durability::ClientIntentGuardDigest>, PhysicalExecutionError> {
    let Some(transport) = transport else { return Ok(previous) };
    if previous.is_none() && transport.coordinates.is_empty() {
        return Ok(Some(kernel_durability::native_unguarded_plan_guard1050(
            transport.formation.source_revision_id460(),
        )));
    }
    let mut canonical = b"cfmd.source-handle-transport.v1\0".to_vec();
    match previous {
        Some(digest) => { canonical.push(1); canonical.extend_from_slice(&digest.0); }
        None => canonical.push(0),
    }
    canonical.extend_from_slice(&transport.formation.source_revision_id460().raw().to_le_bytes());
    let mut coordinates = transport.coordinates.to_vec();
    coordinates.sort_unstable();
    canonical.extend_from_slice(&u64::try_from(coordinates.len())
        .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?.to_le_bytes());
    for (relation, handle) in coordinates {
        canonical.extend_from_slice(&relation.raw().to_le_bytes());
        canonical.extend_from_slice(&u64::try_from(handle.slot)
            .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?.to_le_bytes());
        canonical.extend_from_slice(&handle.generation.to_le_bytes());
    }
    Ok(Some(kernel_durability::ClientIntentGuardDigest::canonical(&canonical)))
}

/// The exact removed occurrences of one object Carrier effect, issued from
/// the SAME P08 receipts that the rowless publisher subsequently consumes.
/// No semantic relation catalogue or full Revision is staged or retained.
#[derive(Debug)]
struct SourceIssuedObjectCarrierEffect541 {
    removed: Vec<(SemanticId, kernel_types::StableRowHandle)>,
    born: Vec<(SemanticId, kernel_types::StableRowHandle)>,
}

impl SourceIssuedObjectCarrierEffect541 {
    fn from_p08_receipts(
        source: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
        issued: &SourceIssuedSchemaReceipts410,
    ) -> Result<Self, PhysicalExecutionError> {
        if !Arc::ptr_eq(&source.root().physical, &issued.source_root)
            || source.root().root_identity != issued.source_identity
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let mut removed = Vec::new();
        let mut born = Vec::new();
        let mut removed_seen = BTreeSet::new();
        let mut born_seen = BTreeSet::new();
        for (relation, receipt) in &issued.transitions {
            if receipt.removed_physical.len() != receipt.advance.removed_handles().len() {
                return Err(PhysicalExecutionError::InvalidRevisionTransition);
            }
            for &handle in receipt.advance.removed_handles() {
                if !removed_seen.insert((*relation, handle)) {
                    return Err(PhysicalExecutionError::InvalidRevisionTransition);
                }
                removed.push((*relation, handle));
            }
            for &handle in receipt.advance.inserted_handles() {
                if !born_seen.insert((*relation, handle)) {
                    return Err(PhysicalExecutionError::InvalidRevisionTransition);
                }
                born.push((*relation, handle));
            }
        }
        let effect = Self { removed, born };
        if !effect.certifies_born_against_source(source) {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        Ok(effect)
    }

    fn certifies_born_against_source(
        &self,
        source: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
    ) -> bool {
        self.certifies_born_handles(|relation, handle| {
            source.root().physical.relation(relation)
                .and_then(|root| root.row(handle)).is_some()
        })
    }

    fn certifies_born_handles(
        &self,
        mut exists: impl FnMut(SemanticId, kernel_types::StableRowHandle) -> bool,
    ) -> bool {
        let removed = self.removed.iter().copied().collect::<BTreeSet<_>>();
        self.born.iter().all(|&(relation, handle)| {
            !exists(relation, handle) || removed.contains(&(relation, handle))
        })
    }
}

#[cfg(test)]
mod cont544_object_birth_certificate_tests {
    use super::*;

    #[test]
    fn born_occurrence_cannot_alias_untouched_source_handle() {
        let relation = SemanticId::new(544);
        let existing = kernel_types::StableRowHandle { slot: 7, generation: 1 };
        let newborn = kernel_types::StableRowHandle { slot: 8, generation: 1 };
        let certificate = SourceIssuedObjectCarrierEffect541 {
            removed: Vec::new(), born: vec![(relation, existing)],
        };
        assert!(!certificate.certifies_born_handles(|relation_id, handle| {
            relation_id == relation && handle == existing
        }));
        let certificate = SourceIssuedObjectCarrierEffect541 {
            removed: vec![(relation, existing)], born: vec![(relation, existing), (relation, newborn)],
        };
        assert!(certificate.certifies_born_handles(|relation_id, handle| {
            relation_id == relation && handle == existing
        }));
        let certificate = SourceIssuedObjectCarrierEffect541 {
            removed: Vec::new(), born: vec![(relation, newborn)],
        };
        assert!(certificate.certifies_born_handles(|relation_id, handle| {
            relation_id == relation && handle == existing
        }));
    }
}

/// One Γ/Physical certificate used both by read-only diagnostics and by the
/// writer-locked WAL admission. Never interpret equal values as handle survival.
fn certify_source_handles_against_head508(
    formation: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
    coordinates: &[(SemanticId, kernel_types::StableRowHandle)],
    history: &CheckpointCarrierOrigins382,
    head: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
) -> Result<Option<RevisionId>, DurableRuntimeCommitError> {
    if formation.root().root_identity.root_id != head.root().root_identity.root_id
        || formation.source_revision_id460() > head.source_revision_id460()
        || formation.source_semantic_context460() != head.source_semantic_context460()
    {
        return Ok(None);
    }
    let mut seen = BTreeSet::new();
    for &(relation, handle) in coordinates {
        if !seen.insert((relation, handle)) {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
        let source_b1 = formation.source_relation_b1_witness475(relation).ok_or(
            PhysicalExecutionError::InvalidRevisionTransition,
        )?;
        let source_row = formation.root().physical.relation(relation)
            .and_then(|root| root.row(handle))
            .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
        if !source_b1.certifies_physical_row_for_handle(handle, &source_row)
            .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
        let Some(head_b1) = head.source_relation_b1_witness475(relation) else {
            return Ok(None);
        };
        let Some(head_row) = head.root().physical.relation(relation)
            .and_then(|root| root.row(handle)) else {
            return Ok(None);
        };
        if !head_b1.certifies_physical_row_for_handle(handle, &head_row)
            .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
        if head_row != source_row
            || !history.origin(relation, handle)
                .is_some_and(|birth| birth <= formation.source_revision_id460())
        {
            return Ok(None);
        }
    }
    Ok(Some(head.source_revision_id460()))
}

/// Certify an exact Γ frame for every canonical class touched by an original
/// relation effect. Equal FIFO handles and pinned Physical values are required
/// on both source and HEAD; equal Bag multisets alone cannot certify ABA.
/// This is the read-only predicate for future source→HEAD issuance, not yet
/// permission to publish a stale transaction.
fn certify_relation_frame_against_head509(
    formation: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
    mutations: &[RevisionRelationMutation<'_>],
    lineage: &CheckpointCarrierOrigins382,
    head: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
) -> Result<Option<RevisionId>, DurableRuntimeCommitError> {
    if formation.root().root_identity.root_id != head.root().root_identity.root_id
        || formation.source_revision_id460() > head.source_revision_id460()
        || formation.source_semantic_context460() != head.source_semantic_context460()
    {
        return Ok(None);
    }
    for mutation in mutations {
        let relation = mutation.relation;
        let source_b1 = formation.source_relation_b1_witness475(relation).ok_or(
            PhysicalExecutionError::InvalidRevisionTransition,
        )?;
        let Some(head_b1) = head.source_relation_b1_witness475(relation) else {
            return Ok(None);
        };
        let source_root = formation.root().physical.relation(relation).ok_or(
            PhysicalExecutionError::InvalidRevisionTransition,
        )?;
        let Some(head_root) = head.root().physical.relation(relation) else {
            return Ok(None);
        };
        for row in mutation.delta.removed.iter().chain(mutation.delta.inserted.iter()) {
            if !certify_relation_class_support_i0018(
                relation, row, source_b1, head_b1, source_root, head_root,
                lineage, formation.source_revision_id460(), None,
            )? { return Ok(None); }
        }
    }
    Ok(Some(head.source_revision_id460()))
}

/// The write-side counterpart of causal read observations. Every exact
/// nonrelation coordinate carried by a source-issued delta is an anti-
/// dependency during stale reissue; equality of two endpoints cannot
/// certify a coordinate whose history contains ABA.
fn source_nonrelation_write_coordinates516(
    delta: &DurableModelDelta,
    formation: kernel_model::ModelNonRelationView<'_>,
) -> BTreeSet<RuntimeHistoryCoordinate> {
    let mut coordinates = BTreeSet::new();
    for patch in &delta.fields {
        coordinates.insert(RuntimeHistoryCoordinate::Field {
            field: patch.field, owner: patch.owner,
        });
    }
    for patch in &delta.carriers {
        if formation.carriers.contains_key(&patch.carrier) != patch.target_present {
            coordinates.insert(RuntimeHistoryCoordinate::CarrierPresence {
                carrier: patch.carrier,
            });
        }
        for &entity in patch.inserted.iter().chain(&patch.removed) {
            coordinates.insert(RuntimeHistoryCoordinate::CarrierMember {
                carrier: patch.carrier, entity,
            });
        }
    }
    for &entity in delta.lifecycle_entities_inserted.iter()
        .chain(&delta.lifecycle_entities_removed)
    {
        coordinates.insert(RuntimeHistoryCoordinate::LifecycleEntity { entity });
    }
    for &entity in delta.lifecycle_roots_inserted.iter()
        .chain(&delta.lifecycle_roots_removed)
    {
        coordinates.insert(RuntimeHistoryCoordinate::LifecycleRoot { entity });
    }
    for patch in &delta.lifecycle_keeps_alive {
        if formation.lifecycle.keeps_alive.contains_key(&patch.parent) != patch.target_present {
            coordinates.insert(RuntimeHistoryCoordinate::KeepsAlivePresence {
                parent: patch.parent,
            });
        }
        for &child in patch.inserted.iter().chain(&patch.removed) {
            coordinates.insert(RuntimeHistoryCoordinate::KeepsAliveEdge {
                parent: patch.parent, child,
            });
        }
    }
    coordinates
}

fn nonrelation_graph_participants515(delta: &DurableModelDelta) -> BTreeSet<kernel_types::EntityId> {
    let mut participants = BTreeSet::new();
    for patch in &delta.carriers {
        participants.extend(patch.inserted.iter().chain(&patch.removed).copied());
    }
    participants.extend(delta.lifecycle_entities_inserted.iter().copied());
    participants.extend(delta.lifecycle_entities_removed.iter().copied());
    participants.extend(delta.lifecycle_roots_inserted.iter().copied());
    participants.extend(delta.lifecycle_roots_removed.iter().copied());
    for patch in &delta.lifecycle_keeps_alive {
        participants.insert(patch.parent);
        participants.extend(patch.inserted.iter().chain(&patch.removed).copied());
    }
    participants
}

/// Graph operations depend on the continued historical identity of their
/// endpoints. A delete/rebirth of an endpoint must conflict even if the
/// source and HEAD graph happen to compare equal again.
fn source_graph_dependency_coordinates515(
    requested: &DurableModelDelta,
    formation: kernel_model::ModelNonRelationView<'_>,
) -> BTreeSet<RuntimeHistoryCoordinate> {
    let mut coordinates = source_nonrelation_write_coordinates516(requested, formation);
    for entity in nonrelation_graph_participants515(requested) {
        coordinates.insert(RuntimeHistoryCoordinate::LifecycleEntity { entity });
        coordinates.insert(RuntimeHistoryCoordinate::LifecycleRoot { entity });
        for (&carrier, members) in formation.carriers.iter() {
            if members.contains(&entity) {
                coordinates.insert(RuntimeHistoryCoordinate::CarrierMember { carrier, entity });
            }
        }
    }
    coordinates
}

/// A shared parent is a commutative support only for insert-only additions
/// of distinct children. A lifecycle, carrier or child edit of that same
/// entity changes the closure dependency and must remain conflicting.
fn exclusive_graph_participants516(delta: &DurableModelDelta) -> BTreeSet<kernel_types::EntityId> {
    let mut exclusive = BTreeSet::new();
    for patch in &delta.carriers {
        exclusive.extend(patch.inserted.iter().chain(&patch.removed).copied());
    }
    exclusive.extend(delta.lifecycle_entities_inserted.iter().copied());
    exclusive.extend(delta.lifecycle_entities_removed.iter().copied());
    exclusive.extend(delta.lifecycle_roots_inserted.iter().copied());
    exclusive.extend(delta.lifecycle_roots_removed.iter().copied());
    for patch in &delta.lifecycle_keeps_alive {
        exclusive.extend(patch.inserted.iter().chain(&patch.removed).copied());
        if !patch.target_present || !patch.removed.is_empty() || patch.inserted.is_empty() {
            exclusive.insert(patch.parent);
        }
    }
    exclusive
}

/// Source→HEAD frame for exact coordinates and source-stable graph endpoints.
/// Container presence is written only when its actual presence changes.
/// Independent, insert-only edges at the same live parent commute, while
/// child identities and structural parent transitions remain exclusive.
fn certify_nonrelation_graph_frame516(
    formation: kernel_model::ModelNonRelationView<'_>,
    head: kernel_model::ModelNonRelationView<'_>,
    requested: &DurableModelDelta,
) -> bool {
    let intervening = DurableModelDelta::between_nonrelation(formation, head);
    if !source_nonrelation_write_coordinates516(requested, formation)
        .is_disjoint(&source_nonrelation_write_coordinates516(&intervening, formation))
    {
        return false;
    }
    let shared = nonrelation_graph_participants515(requested)
        .intersection(&nonrelation_graph_participants515(&intervening))
        .copied().collect::<BTreeSet<_>>();
    let requested_exclusive = exclusive_graph_participants516(requested);
    let intervening_exclusive = exclusive_graph_participants516(&intervening);
    shared.is_disjoint(&requested_exclusive) && shared.is_disjoint(&intervening_exclusive)
}

/// A single pinned source and independently admitted target semantic/Physical
/// candidate. This is not a durability, retained-history, or publication token.
/// Neither the target relation images nor the target root may be used for WAL
/// COMMIT until Γ lineage and canonical txid/root admission are certified.
pub(crate) struct SourceNativeMigrationTarget618 {
    nonrelation_mode1414:MigrationNonRelationMode1414,
    transport1086: Arc<kernel_transport::SchemaMigrationTransport>,
    reuse1086: crate::direct_relation_root::CertifiedMigrationReuse1086,
    pub(crate) source: RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
    pub(crate) images: Arc<Vec<kernel_durability::DurablePhysicalRelationImage>>,
    pub(crate) target: RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,
}

/// Exact private target semantic/Physical certificate retained between retries.
struct CertifiedMigrationRetry1089 {
    previous_source_births1546:CheckpointCarrierOrigins382,
    previous_target_births1546:CheckpointCarrierOrigins382,
    nonrelation_mode1414:MigrationNonRelationMode1414,
    preimages: kernel_durability::DurableRowLocalRoster1601,
    physical: crate::direct_relation_root::CertifiedMigrationReuse1086,
    target: RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,
    transport1112: Arc<kernel_transport::SchemaMigrationTransport>,
    source_nonrelation_i0002: kernel_model::ModelNonRelationState,
}

/// One source-pinned row-local migration candidate and its exact rank bridge.
/// This is read-only issuance, not a retained history or WAL commit token.
pub(crate) struct SourceNativeRowLocalBridge717 {
    pub(crate) prepared: SourceNativeMigrationTarget618,
    pub(crate) bridge: crate::direct_relation_root::SourceRowLocalBridge717,
}

/// Read-only issuer-certified occurrence lineage for one pinned migration
/// candidate. This is not historical-epoch transfer or WAL publication authority.
/// RowLocal/Query rows are explicitly new births at the target epoch; only
/// Passthrough retains independently certified source birth identities.
pub(crate) struct SourceNativeMigrationLineage619 {
    pub(crate) prepared: SourceNativeMigrationTarget618,
    births: CheckpointCarrierOrigins382,
    source_births1086: CheckpointCarrierOrigins382,
}

impl SourceNativeMigrationLineage619 {
    #[cfg(test)]
    pub(crate) fn shares_relation_lineage1098(&self, relation: SemanticId) -> bool {
        match (self.source_births1086.relations.get(&relation),self.births.relations.get(&relation)) {
            (Some(source),Some(target)) => Arc::ptr_eq(source,target), _ => false,
        }
    }

    pub(crate) fn birth619(
        &self,
        relation: SemanticId,
        handle: kernel_types::StableRowHandle,
    ) -> Option<RevisionId> {
        self.births.origin(relation, handle)
    }

    pub(crate) fn coordinates619(
        &self,
        relation: SemanticId,
        handle: kernel_types::StableRowHandle,
    ) -> Option<&[kernel_model::CarrierSemanticCoordinate]> {
        self.births.coordinates458(relation, handle)
    }
}

impl DurableRuntime<kernel_revision::RowlessRevisionCandidate> {
    /// Readmit the exact CONT618 successor against the live source-issued birth
    /// index. A head rotation or concurrent commit invalidates the issuer even
    /// if rows/revision happen to compare equal. This never changes the WAL.
    pub(crate) fn prepare_source_native_migration_lineage619(
        &self,
        program: &kernel_transport::SchemaMigrationProgram,
        target_revision: RevisionId,
    ) -> Result<SourceNativeMigrationLineage619, DurableRuntimeCommitError> {
        let (source, source_births) = self.pin_native_migration_source1086()?;
        let issued = self.prepare_source_native_migration_lineage_at1086(source, source_births,
            program, target_revision, None, None, false, false, false, None, None)?;
        let (live, lineage) = self.pin_native_migration_source1086()?;
        if !Arc::ptr_eq(&live.root, &issued.prepared.source.root)
            || !lineage.same_authority1086(&issued.source_births1086) {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
        Ok(issued)
    }

    fn pin_native_migration_source1086(&self) -> Result<(
        RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
        CheckpointCarrierOrigins382,
    ), DurableRuntimeCommitError> {
        let births = self.rowless_births.lock().map_err(|_| {
            DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
        })?;
        let source = self.cell.snapshot()?;
        Ok((source, births.as_ref().ok_or(
            PhysicalExecutionError::InvalidRevisionTransition)?.clone()))
    }

    fn prepare_source_native_migration_lineage_at1086(
        &self,
        source: RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
        source_births: CheckpointCarrierOrigins382,
        program: &kernel_transport::SchemaMigrationProgram,
        target_revision: RevisionId,
        previous: Option<&CertifiedMigrationRetry1089>,
        suffix: Option<&[Arc<DurableRevisionEffectRecord>]>,
        sparse_required: bool,
        fenced: bool,
        require_ordered_graph: bool,
        query_replay: Option<&crate::direct_relation_root::OrderedQueryLeaseReplay1107>,
        activation_lease1250: Option<&MigrationAdmissionLease1098<'_, DurableRevisionStore>>,
    ) -> Result<SourceNativeMigrationLineage619, DurableRuntimeCommitError> {
        let (prepared, target) = self.prepare_source_native_migration_target_at1086(
            source, program, target_revision, previous, suffix, Some(&source_births), sparse_required, fenced, require_ordered_graph, query_replay, activation_lease1250)?;
        Ok(SourceNativeMigrationLineage619 { prepared,
            births: target.ok_or(PhysicalExecutionError::InvalidRevisionTransition)?,
            source_births1086: source_births })
    }

    /// Production does not contain this hook. The subprocess test records the
    /// reached WAL boundary, then waits for its parent to terminate the process.
    #[cfg(test)]
    fn native_migration_crash_boundary630(point: &str, attempt: usize) {
        if let Ok(target) = std::env::var("CFMD_NATIVE_MIGRATION_FAULT_ATTEMPT1107") {
            if target.parse::<usize>().expect("native migration fault attempt") != attempt { return; }
        }
        let Ok(target) = std::env::var("CFMD_NATIVE_MIGRATION_FAULT630") else {
            return;
        };
        if target != point { return; }
        let path = std::env::var("CFMD_NATIVE_MIGRATION_MARKER630")
            .expect("native migration fault subprocess requires a marker");
        let file = std::fs::File::create(path).expect("create native migration killpoint marker");
        file.sync_all().expect("persist native migration killpoint marker");
        loop { std::thread::sleep(std::time::Duration::from_secs(60)); }
    }

    /// Publish a source-certified schema successor through the one native WAL.
    /// The immutable root is sealed under the same durability lock as its
    /// PREPARE/COMMIT, with the historical epoch bound to the real WAL effect.
    pub fn migrate_schema_source_native621(
        &self,
        transaction_id: ClientTransactionId,
        target_revision: RevisionId,
        program: &kernel_transport::SchemaMigrationProgram,
        migration_complement: &DurableMigrationComplement,
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        self.migrate_schema_native1086(transaction_id, Some(target_revision), None,
            program, migration_complement, 1, false, || {}, |_, _| {}, |_, _| {}, false, |_, _| {})
    }

    pub fn migrate_schema_strict_prepared1086(
        &self,
        transaction_id: ClientTransactionId,
        target_revision: RevisionId,
        expected_source: &kernel_schema::SemanticContext,
        program: &kernel_transport::SchemaMigrationProgram,
        migration_complement: &DurableMigrationComplement,
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        self.migrate_schema_native1086(transaction_id, Some(target_revision), Some(expected_source),
            program, migration_complement, 1, false, || {}, |_, _| {}, |_, _| {}, false, |_, _| {})
    }

    pub fn observe_migration_native1086(
        &self,
        formation: RevisionId,
        expected_source: &kernel_schema::SemanticContext,
        program: &kernel_transport::SchemaMigrationProgram,
        complement: &DurableMigrationComplement,
    ) -> Result<(RevisionId, u64, Option<(u128, RevisionId)>), DurabilityError> {
        self.observe_migration_with_cut1508(formation,expected_source,program,complement,||{})
    }

    fn observe_migration_with_cut1508(
        &self,formation:RevisionId,expected_source:&kernel_schema::SemanticContext,
        program:&kernel_transport::SchemaMigrationProgram,complement:&DurableMigrationComplement,
        after_pin:impl FnOnce(),
    )->Result<(RevisionId,u64,Option<(u128,RevisionId)>),DurabilityError>{
        let invalid = || DurabilityError::Protocol { offset: 0,
            reason: "native migration observation requires exact retained causal authority" };
        // Linearize on the original supported store/root cut, as before,
        // but retain only COW roots while comparing independent history.
        let (pinned,history,floor) = {
            let store = self.durability.lock_supported1098().map_err(|_| DurabilityError::Poisoned)?;
            let pinned = self.cell.snapshot().map_err(|_| invalid())?;
            self.validate_live_watch_root934(&pinned, &store)?;
            (pinned,store.pin_causal_history1239(),store.causal_coverage_root())
        };
        after_pin();
        let history=history.read1239();
        let mut found = None;
        for epoch in pinned.root().historical.retained_schema_epochs.values() {
            if epoch.source_revision < formation || epoch.source_context.as_ref() != expected_source
                || &epoch.program != program { continue; }
            let record = history.revision_effect_record(kernel_change::RevisionEffectId(epoch.effect_id))
                .ok_or_else(invalid)?;
            if record.source_revision != epoch.source_revision || record.target_revision != epoch.target_revision
                || record.validate_identity().is_err() { return Err(invalid()); }
            if matches!(&record.intent, DurableTransactionIntent::SchemaMigration {
                program: p, migration_complement: c, ..
            } if p == program && c == complement) {
                if found.replace((epoch.effect_id, epoch.target_revision)).is_some() { return Err(invalid()); }
            }
        }
        if found.is_none() && formation < floor { return Err(invalid()); }
        Ok((pinned.revision_id(), pinned.source_semantic_context460().schema.revision.raw(), found))
    }

    #[cfg(test)]
    pub(crate) fn test_observe_migration_after_pin1508(
        &self,formation:RevisionId,expected_source:&kernel_schema::SemanticContext,
        program:&kernel_transport::SchemaMigrationProgram,complement:&DurableMigrationComplement,
        after_pin:impl FnOnce(),
    )->Result<(RevisionId,u64,Option<(u128,RevisionId)>),DurabilityError>{
        self.observe_migration_with_cut1508(formation,expected_source,program,complement,after_pin)
    }

    /// Supported migrations open a finite positive causal-credit lease at
    /// first capture. Before the first synchronized prefix, exhausted or
    /// unsupported source ingress can revoke the private owner. A new attempt
    /// consumes the existing retry budget; a competing online owner is not
    /// displaced. After staging, the same FIFO owner fences residual work.
    pub fn migrate_schema_online1086(
        &self,
        transaction_id: ClientTransactionId,
        expected_source: &kernel_schema::SemanticContext,
        program: &kernel_transport::SchemaMigrationProgram,
        migration_complement: &DurableMigrationComplement,
        max_attempts: usize,
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        let mut remaining = max_attempts.max(1);
        loop {
            match self.migrate_schema_native1086(transaction_id, None, Some(expected_source),
                program, migration_complement, remaining, true, || {}, |_, _| {}, |_, _| {}, false, |_, _| {}) {
                Err(DurableRuntimeCommitError::PrepareDurability(DurabilityError::Protocol { reason: MIGRATION_REVOKED1115, .. })) => {
                    // Building can only be revoked in attempt zero. Spend that
                    // attempt; the remaining retry/fence budget stays global.
                    remaining -= 1;
                    let store = self.durability.lock_supported1098().map_err(|_| DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned))?;
                    if store.requires_recovery() { return Err(PhysicalExecutionError::RuntimeRecoveryRequired.into()); }
                    if let Some(committed) = store.transaction_intent(transaction_id).cloned() {
                        let requested_target=RevisionId::new(store.durable_head().raw().saturating_add(1));
                        drop(store);
                        let requested = kernel_durability::DurableClientIntentView::SchemaMigration { program, migration_complement: Some(migration_complement) };
                        if committed.borrowed_client_intent() == requested {
                            return Ok(DurableRuntimeCommitOutcome::AlreadyCommitted { target_revision: committed.target_revision() });
                        }
                        return Err(DurableRuntimeCommitError::TransactionIdConflict { transaction_id,
                            committed_target: committed.target_revision(), requested_target });
                    }
                    if remaining == 0 || self.durability.lane1098().lease.is_some() {
                        return Err(DurableRuntimeCommitError::SchemaAwareTransitionUnavailable { revision: store.durable_head() });
                    }
                    drop(store);
                    if std::env::var_os("CFMD_MIGRATION_TIMING1112").is_some() {
                        eprintln!("CONT1115_BOOTSTRAP_RETRY remaining_attempts={remaining}");
                    }
                }
                result => return result,
            }
        }
    }

    #[cfg(test)]
    pub(crate) fn test_migrate_schema_online1087(
        &self,
        transaction_id: ClientTransactionId,
        expected_source: &kernel_schema::SemanticContext,
        program: &kernel_transport::SchemaMigrationProgram,
        migration_complement: &DurableMigrationComplement,
        max_attempts: usize,
        after_capture: impl FnMut(usize, &SourceNativeMigrationTarget618),
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        self.migrate_schema_native1086(transaction_id, None, Some(expected_source),
            program, migration_complement, max_attempts, false, || {}, after_capture, |_, _| {}, false, |_, _| {})
    }

    #[cfg(test)]
    pub(crate) fn test_migrate_schema_publication1090(
        &self, transaction_id: ClientTransactionId,
        expected_source: &kernel_schema::SemanticContext,
        program: &kernel_transport::SchemaMigrationProgram,
        complement: &DurableMigrationComplement,
        observer: impl FnMut(bool, &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>),
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        self.migrate_schema_native1086(transaction_id, None, Some(expected_source),
            program, complement, 3, false, || {}, |_, _| {}, observer, false, |_, _| {})
    }

    fn migration_turn1115<'a>(&'a self, lease: Option<&MigrationAdmissionLease1098<'a, DurableRevisionStore>>)
        -> Result<DurableAdmissionTurn1090<'a, DurableRevisionStore>, DurabilityError> {
        match lease { Some(lease) => lease.enter1098(), None => Ok(self.durability.enter1091()) }
    }

    fn with_migration_store1092<T>(&self, held: Option<&DurableAdmissionTurn1090<'_, DurableRevisionStore>>,
        lease: Option<&MigrationAdmissionLease1098<'_,DurableRevisionStore>>,
        _phase1651:&'static str,
        f: impl FnOnce(&mut DurableRevisionStore) -> Result<T, DurabilityError>) -> Result<T, DurabilityError> {
        #[allow(unused_mut)] let mut temporary;
        let ticket = if let Some(ticket) = held { ticket }
            else {
                temporary=self.migration_turn1115(lease)?;
                #[cfg(test)] {temporary.migration_phase1651=Some(_phase1651);}
                &temporary
            };
        let mut store = ticket.lock_store1091().map_err(|_| DurabilityError::Poisoned)?;
        f(&mut store)
    }

    fn migration_work_fanout1099(
        source: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
        program: &kernel_transport::SchemaMigrationProgram,
    ) -> usize {
        // An exact rule contains at most two aggregate measure operands.
        // Both source admission and target catch-up spend a rule-work unit;
        // this is a logical-work budget, not a wall-clock guarantee.
        fn query_work(expr: &RelExpr) -> usize {
            match expr {
                RelExpr::Scan(_) => 1,
                RelExpr::Project { input, columns } => query_work(input).saturating_add(columns.len()),
                RelExpr::FilterEqConst { input, .. } | RelExpr::FilterEqColumns { input, .. }
                | RelExpr::FilterOrderConst { input, .. } | RelExpr::PromoteToBag(input) => query_work(input).saturating_add(1),
                _ => 0, // Nonlinear Query graph work is charged separately.
            }
        }
        let query_work = program.relation_rewrites().iter().fold(0usize, |sum, rewrite| match rewrite {
            kernel_transport::MigrationRelationRewrite::Query(q) => sum.saturating_add(query_work(&q.transform).saturating_mul(2)),
            _ => sum,
        });
        program.target().schema.relations().count().saturating_add(query_work)
            .saturating_add(source.root().materializations().len())
            .saturating_add(source.source_semantic_context460().schema.model_rules().len().saturating_mul(2))
            .saturating_add(program.target().schema.model_rules().len().saturating_mul(2))
    }

    fn migration_progress_class1091(
        source: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
        program: &kernel_transport::SchemaMigrationProgram,
        registry: &kernel_semantics::SemanticRegistry,
        preview_budget1252:Arc<kernel_query::CoveredPreviewBudget1252>,
        bootstrap_pool1332:Arc<kernel_query::CoveredPreviewBudget1252>,
    ) -> Option<Option<NonlinearAdmission1107>> {
        let relation_only = |schema: &kernel_schema::Schema| {
            schema.relations().all(|relation|relation.columns.iter().all(|ty|ty.validate().is_ok()))
        };
        if !(source.root().physical.has_only_relation_layout_artifacts1444()
            && relation_only(&source.source_semantic_context460().schema)
            && relation_only(&program.target().schema)) { return None; }
        let Ok(transport) = program.verify(source.source_semantic_context460(), registry) else { return None; };
        let mode=MigrationNonRelationMode1414::form(&transport);
        let transformed_fields_i0002=mode==MigrationNonRelationMode1414::FieldDerivative;
        let identity_lifecycle_i0004=mode==MigrationNonRelationMode1414::Identity;
        if [transport.source(), transport.target()].into_iter().any(|context|
            context.schema.fields().next().is_some() || context.schema.capabilities().next().is_some()
            || context.schema.all_entity_rules().next().is_some() || context.schema.objects().next().is_some()
            || context.schema.owned_relationships().next().is_some())
            && !identity_lifecycle_i0004 && !transformed_fields_i0002 { return None; }
        let membership_lifecycle_i0004 = identity_lifecycle_i0004
            && !source.root().revision.non_relation_view().carriers.is_empty();
        let variable_columns=|relation:&kernel_schema::RelationDef|relation.columns.iter().filter(|ty|!matches!(ty,kernel_schema::TypeExpr::Scalar(
            kernel_schema::ScalarType::Unit|kernel_schema::ScalarType::Bool|kernel_schema::ScalarType::I64|kernel_schema::ScalarType::F64))).count();
        let variable=transport.source().schema.relations().any(|r|variable_columns(r)!=0)||transport.target().schema.relations().any(|r|variable_columns(r)!=0);
        // Graph operators copy source cells or produce fixed-size numeric
        // aggregates. Historical IDs and finite compound source values
        // carry their complete canonical codec length. Pointwise transforms
        // use their own exact source-bound output preview, not this bound.
        let expanded_query1116 = variable || transformed_fields_i0002 || membership_lifecycle_i0004 || program.relation_rewrites().iter().any(|rewrite|
            matches!(rewrite, kernel_transport::MigrationRelationRewrite::Query(_)));
        // Retained producers may cross a migration only under an exact
        // dependency transport. Eager and causal-order outputs stay excluded.
        if !source.root().materializations().is_empty() {
            for (&id, state) in source.root().materializations() {
                if let RuntimeMaterializationState::DeferredPhysicalObservation(view) = state {
                    let causal_transport = view.observation_plan.certifies_lazy_bag1123(&view.static_owner.query, transport.target())
                        && view.static_owner.query.scan_relations().into_iter().any(|relation| !matches!(transport.relation_slice(relation), Some(kernel_transport::MigrationRelationSlice::Passthrough { relation: original }) if original == relation));
                    let causal_passthrough = view.preserves_causal_passthrough1124(&transport)
                        && transport.source().schema.migration_base_equivalent(&transport.target().schema)
                        && transport.source().environment.definitionally_equivalent(&transport.target().environment)
                        && view.static_owner.query.scan_relations().into_iter().all(|id| transport.source().schema.relation(id) == transport.target().schema.relation(id));
                    if (view.output_owner.causal().is_some() && !causal_transport && !causal_passthrough) || view.static_owner.semantic_context.context() != transport.source()
                        || !matches!(view.observation_plan.certifies_migration_derivative1119(&view.static_owner.query,
                            transport.target(), registry), Ok(true)) {
                        return None;
                    }
                    continue;
                }
                if source.root().gamma_build_policy != GammaBuildPolicy::CompiledExactI64 { return None; }
                let RuntimeMaterializationState::GammaPrimary(view) = state else { return None; };
                let Some(RuntimeMaterializationState::GammaPrimary(peer)) = source.root().materialization(view.peer) else { return None; };
                if peer.peer != id || peer.kind == view.kind || !Arc::ptr_eq(&view.frame, &peer.frame)
                    || !view.frame.authoritative_views().is_some_and(|views| views.iter().all(|v| v.physical_backed404())) {
                    return None;
                }
                // Exact target stable-handle changes feed the existing native Γ support
                // derivative. The relation classifier below guards every target slice.
                if view.kind == GammaPrimaryViewKind::AntiJoin {
                    let anti = &view.static_owner.query;
                    let gamma = &peer.static_owner.query;
                    let RelExpr::AntiJoin { equivalence, .. } = anti else { return None; };
                    if transport.target().environment.module(*equivalence) != Some(kernel_semantics::EquivalenceModule::I64Exact.digest())
                        || !matches!(kernel_query::gamma_primary_cfmd::GammaPrimaryCarrierFrame::compile_pair(
                            source.revision_id(), anti, gamma, transport.target(), registry), Ok(Some(_))) {
                        return None;
                    }
                }
            }
        }

        // A changed Passthrough canonicalizer requires an initial B1 scan even
        // on retry. Do not admit that class to the residual fence.
        let materialization_work1119 = source.root().materializations().values().filter(|state| {
            state.query().scan_relations().into_iter().any(|relation|
                !matches!(transport.relation_slice(relation), Some(kernel_transport::MigrationRelationSlice::Passthrough { relation: original }) if original == relation))
        }).count().checked_mul(8)?;
        let charged_pointwise1119 = variable || materialization_work1119 != 0
            || transport.source().schema.fields().next().is_some() || transformed_fields_i0002 || membership_lifecycle_i0004;
        let mut plans = Vec::new();
        let mut counts = SourceCountBootstrap1259::new(transport.source().schema.relations().count())?;
        let mut pointwise_targets = BTreeMap::<SemanticId, Vec<SemanticId>>::new();
        let mut pointwise_query_plans = BTreeMap::new();
        for definition in transport.target().schema.relations() {
            match transport.relation_slice(definition.id)? {
                kernel_transport::MigrationRelationSlice::Passthrough { relation } => {
                    let old = transport.source().schema.relation(relation)?;
                    if old.columns != definition.columns || old.semantics != definition.semantics { return None; }
                    let eqs = match &definition.semantics {
                        kernel_schema::RelationSemantics::Set { column_equivalences }
                        | kernel_schema::RelationSemantics::Bag { column_equivalences } => column_equivalences,
                    };
                    if !eqs.iter().all(|id| registry.compile_equivalence(transport.source(), *id).ok()
                        .zip(registry.compile_equivalence(transport.target(), *id).ok()).is_some_and(|(a,b)| a == b)) { return None; }
                    if charged_pointwise1119 { pointwise_targets.entry(relation).or_default().push(definition.id); }
                }
                kernel_transport::MigrationRelationSlice::RowLocal { source_relation, .. } => {
                    if charged_pointwise1119 { pointwise_targets.entry(source_relation).or_default().push(definition.id); }
                },
                kernel_transport::MigrationRelationSlice::Query { source_relations, .. } => {
                    if let Some(plan) = transport.bag_occurrence_query1104(definition.id) {
                        // B1 supplies the order of reappearing private handles.
                        if charged_pointwise1119 { pointwise_targets.entry(plan.source_relation()).or_default().push(definition.id); pointwise_query_plans.insert(definition.id, plan); }
                        continue;
                    }
                    // The frozen nonrelation contract above and exact B1 handle
                    // edits certify the source-derived live-reference coordinates.
                    if !definition.columns.iter().all(crate::direct_relation_root::source_derived_type1112)
                        || !source_relations.iter().all(|dep| transport.source().schema.relation(*dep)
                            .is_some_and(|def| def.columns.iter().all(crate::direct_relation_root::source_derived_type1112))) { return None; }
                    let expr = transport.query_expression1105(definition.id)?;
                    let compiled = kernel_query::RelDifferentialProgram::compile(expr, transport.source(), registry).ok()?;
                    let mut source_rows = 0usize;
                    for dep in source_relations {
                        let n=counts.observe_source(dep,||Some(source.root().physical.relation(dep)?.occurrence().occurrence_count()))?;
                        source_rows=source_rows.checked_add(n)?;
                    }
                    // Explicit output is charged before expansion by the graph
                    // itself. Do not reject a sparse join solely on its product
                    // of input cardinalities. Bootstrap scans are still capped.
                    if source_rows > 1_048_576 { return None; }
                    let bound = kernel_query::OccurrenceAdmissionPlan1107::compile(&compiled).ok()??;
                    plans.push(NonlinearTargetPlan1111{relation:definition.id,plan:bound,width:definition.columns.len(),variable_columns:variable_columns(definition)});
                }
            }
        }
        let mut join_inputs1126 = Vec::new();
        for state in source.root().materializations().values() {
            let RuntimeMaterializationState::DeferredPhysicalObservation(view) = state else { continue; };
            if !view.observation_plan.certifies_key_product1127(&view.static_owner.query, transport.target())
                || view.preserves_causal_passthrough1124(&transport) { continue; }
            for (relation, _) in kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(&view.static_owner.query, transport.target())?.aliases {
                let input = match transport.relation_slice(relation)? {
                    kernel_transport::MigrationRelationSlice::Passthrough { relation: original } => JoinInputAdmission1126::Pointwise(original),
                    kernel_transport::MigrationRelationSlice::RowLocal { source_relation, .. } => JoinInputAdmission1126::Pointwise(source_relation),
                    kernel_transport::MigrationRelationSlice::Query { .. } => {
                        if let Some(plan) = transport.bag_occurrence_query1104(relation) {
                            JoinInputAdmission1126::Pointwise(plan.source_relation())
                        } else {
                            JoinInputAdmission1126::Graph(plans.iter().find(|plan| plan.relation == relation)?.plan.clone())
                        }
                    }
                };
                if let JoinInputAdmission1126::Pointwise(original) = input {
                    counts.observe_source(original,||Some(source.root().physical.relation(original)?.occurrence().occurrence_count()))?;
                    join_inputs1126.push(JoinInputAdmission1126::Pointwise(original));
                } else { join_inputs1126.push(input); }
            }
        }
        let lifecycle_work1119 = (expanded_query1116 && (identity_lifecycle_i0004 || transformed_fields_i0002))
            .then(|| {
                let kinds = source.root().revision.non_relation_view().carriers.len().saturating_add(1);
                let types = transport.target().schema.type_definitions().count().saturating_add(1);
                kinds.saturating_mul(types).saturating_add(kinds)
                    .saturating_add(transport.target().schema.fields().count())
            });
        let transport = Arc::new(transport);
        let field_transport_i0002 = transformed_fields_i0002.then(|| Arc::clone(&transport));
        let pointwise1116 = (!pointwise_targets.is_empty()).then(|| Arc::new(PointwiseAdmission1116 {
            transport:Arc::clone(&transport), targets: pointwise_targets, query_plans: pointwise_query_plans, materialization_work1119,
        }));
        Some(if plans.is_empty() && pointwise1116.is_none() && field_transport_i0002.is_none() && lifecycle_work1119.is_none() { None } else { Some(NonlinearAdmission1107 {
            revision: source.revision_id(), counts: counts.finish(), plans: Arc::new(plans), pointwise1116, graph_work_left: MIGRATION_GRAPH_WORK1090, lifecycle_work1119, field_transport_i0002, materialization_work1119, join_inputs1126:Arc::new(join_inputs1126),
            bootstrap1251:Some(Arc::new(MigrationGraphBootstrap1251{nonrelation_mode1414:mode,source:Arc::clone(&source.root().physical),
                target:RevisionId::new(source.revision_id().raw().checked_add(1)?),transport,registry:registry.clone(),
                pool1332:bootstrap_pool1332,ready:std::sync::OnceLock::new(),#[cfg(test)] builds:std::sync::atomic::AtomicUsize::new(0)})),
            registry: registry.clone(), exact: None, preview_budget1252,
            #[cfg(test)]
            physical_rejected1114: std::cell::Cell::new(false),
        }) })
    }

    /// Transfer the single initial image's replay seed, unless an acknowledged
    /// writer has already advanced it. No deferred source record replay and
    /// no history traversal occur during activation.
    fn activate_nonlinear_lease1107(&self,
        lease: &MigrationAdmissionLease1098<'_, DurableRevisionStore>,
        bootstrap:&Arc<MigrationGraphBootstrap1251>,
    )->Result<(),DurableRuntimeCommitError>{
        let seed=bootstrap.initialize()?;
        let invalid=||PhysicalExecutionError::InvalidRevisionTransition;
        let turn=lease.enter1098().map_err(DurableRuntimeCommitError::PrepareDurability)?;
        let store=turn.lock_store1091().map_err(|_|DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned))?;
        let retired={
            let mut lane=lease.owner.lane1098();
            let state=lane.lease.as_mut().ok_or_else(invalid)?;
            if !state.building1115(){return Err(invalid().into());}
            let owner=state.nonlinear.as_mut().ok_or_else(invalid)?;
            let head=store.durable_head();
            if owner.revision!=head || !owner.bootstrap1251.as_ref().is_some_and(|b|Arc::ptr_eq(b,bootstrap)){
                return Err(invalid().into());
            }
            if let Some(replay)=&owner.exact {
                if replay.cursor()!=head{return Err(invalid().into());}
            }else{
                if seed.replay.cursor()!=head || !state.charges1112.is_empty(){return Err(invalid().into());}
                owner.exact=Some(seed.replay.clone());
            }
            owner.bootstrap1251.take()
        };
        drop(store);drop(turn);drop(retired);
        Ok(())
    }

    #[cfg(test)]
    pub(crate) fn test_lease_building_i0005(&self) -> Option<bool> {
        self.durability.lane1098().lease.as_ref().map(|lease| lease.building1115())
    }
    #[cfg(test)]
    pub(crate) fn test_lease_closed1668(&self)->bool{
        self.durability.lane1098().lease.as_ref().is_some_and(AdmissionLeaseState1098::closed1115)
    }
    #[cfg(test)]
    pub(crate) fn test_lease_remaining1098(&self) -> Option<(usize,usize,u64,usize)> {
        self.durability.lane1098().lease.as_ref().map(|l| {
            let c = l.remaining; (c.records,c.coordinates,c.bytes,c.work)
        })
    }
    #[cfg(test)]
    pub(crate) fn test_source_wire1111(&self,source:RevisionId,target:RevisionId)->u64{
        let store=self.durability.lock_supported1098().unwrap();
        let records=store.watch_forward_page934(source,target,1).unwrap().unwrap();
        assert_eq!(records.len(),1);assert_eq!(records[0].target_revision,target);
        records[0].canonical_wire_len1090().unwrap()
    }
    #[cfg(test)]
    pub(crate) fn test_physical_rejected1114(&self)->bool{
        let lane = self.durability.lane1098();
        lane.revoked_physical1115 || lane.lease.as_ref().and_then(|l|l.nonlinear.as_ref()).is_some_and(|o|o.physical_rejected1114.get())
    }
    #[cfg(test)]
    pub(crate) fn test_physical_debt1114(&self)->Option<(usize,usize,usize)>{
        self.durability.lane1098().lease.as_ref()?.nonlinear.as_ref()?.exact.as_ref().map(|r|r.physical_debt_totals1114())
    }
    #[cfg(test)]
    pub(crate) fn test_nonlinear_lease1107(&self) -> Option<(RevisionId, usize, bool)> {
        self.durability.lane1098().lease.as_ref()?.nonlinear.as_ref().map(|l| (l.revision,l.graph_work_left,l.exact.is_some()))
    }
    #[cfg(test)]
    pub(crate) fn test_covered_lease1250(&self)->Option<(bool,usize,usize)> {
        let lane=self.durability.lane1098();
        let owner=lane.lease.as_ref()?.nonlinear.as_ref()?;
        Some((owner.exact.is_some(),owner.exact.as_ref().map_or(0,|r|r.covered_used1250()),
            owner.exact.as_ref().map_or(0,|r|r.capture_used1251())))
    }
    #[cfg(test)]
    pub(crate) fn test_shared_preview_reserved1252(&self)->usize{
        self.durability.preview_budget1252.reserved()
    }
    #[cfg(test)]
    pub(crate) fn test_shared_preview_pressure1252(&self)->Arc<kernel_query::CoveredPreviewBudget1252>{
        Arc::clone(&self.durability.preview_budget1252)
    }
    #[cfg(test)]
    pub(crate) fn test_bootstrap_query_budget1332(&self)->Arc<kernel_query::CoveredPreviewBudget1252>{
        Arc::clone(&self.durability.bootstrap_query_budget1332)
    }
    #[cfg(test)]
    pub(crate) fn test_initial_graph_builds1251(&self)->Option<usize>{
        let lane=self.durability.lane1098();
        let b=lane.lease.as_ref()?.nonlinear.as_ref()?.bootstrap1251.as_ref()?;
        Some(b.builds.load(std::sync::atomic::Ordering::Relaxed))
    }
    #[cfg(test)]
    pub(crate) fn test_lease_parked1098(&self) -> bool {
        let lane = self.durability.lane1098();
        !lane.active && lane.lease.as_ref().is_some_and(|l| l.closed1115())
    }

    #[cfg(test)]
    pub(crate) fn test_fifo_tickets_i0008(&self) -> (u64, u64) {
        use std::sync::atomic::Ordering::SeqCst;
        (self.durability.serving.load(SeqCst), self.durability.next.load(SeqCst))
    }

    #[cfg(test)]
    pub(crate) fn test_durable_queue_depth1091(&self) -> u64 {
        use std::sync::atomic::Ordering::SeqCst;
        self.durability.next.load(SeqCst).wrapping_sub(self.durability.serving.load(SeqCst))
            + u64::from(self.durability.lane1098().holder)
    }

    #[cfg(test)]
    pub(crate) fn test_migrate_schema_progress1091(
        &self, transaction_id: ClientTransactionId,
        expected_source: &kernel_schema::SemanticContext,
        program: &kernel_transport::SchemaMigrationProgram,
        complement: &DurableMigrationComplement,
        max_attempts: usize,
        after_capture: impl FnMut(usize, &SourceNativeMigrationTarget618),
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        self.migrate_schema_native1086(transaction_id, None, Some(expected_source),
            program, complement, max_attempts, true, || {}, after_capture, |_, _| {}, false, |_, _| {})
    }

    #[cfg(test)]
    pub(crate) fn test_migrate_schema_progress1107(
        &self, transaction_id: ClientTransactionId,
        expected_source: &kernel_schema::SemanticContext,
        program: &kernel_transport::SchemaMigrationProgram,
        complement: &DurableMigrationComplement,
        before_initial_build: impl FnMut(),
        after_capture: impl FnMut(usize, &SourceNativeMigrationTarget618),
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        self.migrate_schema_native1086(transaction_id, None, Some(expected_source),
            program, complement, 2, true, before_initial_build, after_capture, |_, _| {}, false, |_, _| {})
    }

    #[cfg(test)]
    pub(crate) fn test_migrate_schema_staged1115(
        &self, transaction_id: ClientTransactionId,
        expected_source: &kernel_schema::SemanticContext,
        program: &kernel_transport::SchemaMigrationProgram,
        complement: &DurableMigrationComplement,
        max_attempts: usize,
        after_capture: impl FnMut(usize, &SourceNativeMigrationTarget618),
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        self.migrate_schema_native1086(transaction_id, None, Some(expected_source),
            program, complement, max_attempts, true, || {}, after_capture, |_, _| {}, true, |_, _| {})
    }

    #[cfg(test)]
    pub(crate) fn test_migrate_schema_progress_mode1115(
        &self, transaction_id: ClientTransactionId,
        expected_source: &kernel_schema::SemanticContext,
        program: &kernel_transport::SchemaMigrationProgram,
        complement: &DurableMigrationComplement,
        max_attempts: usize, staged: bool,
        after_capture: impl FnMut(usize, &SourceNativeMigrationTarget618),
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        self.migrate_schema_native1086(transaction_id, None, Some(expected_source),
            program, complement, max_attempts, true, || {}, after_capture, |_, _| {}, staged, |_, _| {})
    }

    #[cfg(test)]
    pub(crate) fn test_migrate_schema_stage_boundaries1115(
        &self, transaction_id: ClientTransactionId,
        expected_source: &kernel_schema::SemanticContext,
        program: &kernel_transport::SchemaMigrationProgram,
        complement: &DurableMigrationComplement,
        before_initial_build: impl FnMut(),
        staging_observer: impl FnMut(usize, &'static str),
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        self.migrate_schema_native1086(transaction_id, None, Some(expected_source),
            program, complement, 2, true, before_initial_build, |_, _| {}, |_, _| {}, false, staging_observer)
    }

    #[cfg(test)]
    pub(crate) fn test_migrate_schema_retry_cut1267(
        &self,
        transaction_id: ClientTransactionId,
        expected_source: &kernel_schema::SemanticContext,
        program: &kernel_transport::SchemaMigrationProgram,
        complement: &DurableMigrationComplement,
        before_initial_build: impl FnMut(),
        staging_observer: impl FnMut(usize, &'static str),
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        self.migrate_schema_native1086(transaction_id, None, Some(expected_source),
            program, complement, 5, true, before_initial_build, |_, _| {}, |_, _| {}, false, staging_observer)
    }

    fn migrate_schema_native1086(
        &self,
        transaction_id: ClientTransactionId,
        fixed_target: Option<RevisionId>,
        expected_source: Option<&kernel_schema::SemanticContext>,
        program: &kernel_transport::SchemaMigrationProgram,
        migration_complement: &DurableMigrationComplement,
        max_attempts: usize,
        positive_progress: bool,
        mut before_initial_build: impl FnMut(),
        mut after_capture: impl FnMut(usize, &SourceNativeMigrationTarget618),
        mut publication_observer: impl FnMut(bool, &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>),
        capture_after_stage1115: bool,
        mut staging_observer1115: impl FnMut(usize, &'static str),
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        let requested = kernel_durability::DurableClientIntentView::SchemaMigration {
            program,
            migration_complement: Some(migration_complement),
        };
        let finish_existing1286=|committed:kernel_durability::DurableCommittedTransaction,requested_target|{
            if committed.borrowed_client_intent()==requested{
                Ok(DurableRuntimeCommitOutcome::AlreadyCommitted{target_revision:committed.target_revision()})
            }else{
                Err(DurableRuntimeCommitError::TransactionIdConflict{
                    transaction_id,committed_target:committed.target_revision(),requested_target,
                })
            }
        };
        let mut previous: Option<CertifiedMigrationRetry1089> = None;
        let mut stage_reuse1093 = None;
        let mut stage_semantics1366=None;
        let mut descriptor_seed1367=None;
        // At most one residual fenced attempt: retain retired graph until the lane is released.
        let mut retired_stage1101 = None;
        let mut reservation = None;
        // Exact SemanticContext checked off-turn when possible, then
        // attached to the original immutable verified SchemaBinding.
        let mut expected_context_pin=None;
        let mut lease: Option<MigrationAdmissionLease1098<'_,DurableRevisionStore>> = None;
        for attempt in 0..max_attempts.max(1) {
        // Declared before the authority so all unused private retirement
        // backing is dropped only after its turn on every error path.
        let mut prebound_epoch1283=None;
        let mut prepared_refund1256=None;
        let retired_causal_roots1306;
        let retired_native_descriptor1373;
        // A fenced attempt may return before the publication guard is formed.
        // Declare these heavy owners before the initial authority too, so any
        // still-private target, complement or epoch retires only after turn.
        let mut issued;
        let pending_epoch;
        let row_local_preimages718:kernel_durability::DurableRowLocalRoster1601;
        let recovered1356;
        let recovered_error1357;
        let online_start = attempt == 0 && positive_progress && fixed_target.is_none();
        // Source-only plan verification, source count/catalog arrays and
        // typed Query admission are all prepared before taking a FIFO ticket.
        // Keep this value declared before the turn: an unused/stale plan
        // drops its Arc-backed metadata only after releasing authority.
        let (mut initial_preflight1263,mut turn)=if online_start{
            let mut retries=0;
            loop {
                let preflight=self.cell.snapshot().map(|anchor|{
                    let _phase=cfmd_allocator::AllocationPhase::start("migration1263_off_turn_initial_admission");
                    let classification=Self::migration_progress_class1091(&anchor,program,&self.registry,Arc::clone(&self.durability.preview_budget1252),Arc::clone(&self.durability.bootstrap_query_budget1332))
                        .map(|nonlinear|(Self::migration_work_fanout1099(&anchor,program),nonlinear));
                    let identity=anchor.rowless_revision().schema_binding().pinned_context();
                    let expected_matches=expected_source.is_none_or(|expected|expected==identity.as_ref());
                    (anchor,classification,identity,expected_matches)
                });
                #[cfg(test)]
                staging_observer1115(attempt,"initial_admission_preformed");
                // Do not revoke an active owner or hold the FIFO head while
                // waiting for its retirement. Check the immutable input
                // pointer before the staged admission gets legal authority.
                let mut authority=self.durability.enter_mode1098(true);
                #[cfg(test)]{authority.migration_phase1651=Some("initial_lease_pin");}
                let stale=preflight.as_ref().is_ok_and(|(anchor,_,_,_)| self.cell.snapshot()
                    .is_ok_and(|live| !std::ptr::eq(anchor.root(),live.root())));
                if !stale || retries+1>=max_attempts.max(2) {
                    break (Some(preflight),Some(authority));
                }
                // Failed private owners never enter lease/staging/credit.
                // Discard them outside the writer turn before reformation.
                drop(authority);
                drop(preflight);
                retries+=1;
            }
        }else{
            (None,Some(self.migration_turn1115(lease.as_ref()).map_err(DurableRuntimeCommitError::PrepareDurability)?))
        };
        // The uncommon unresolved-recovery path takes a second short turn.
        // On the normal path there is only one lookup under the original turn.
        // Keep the original Arc before both authorities: last payload drop
        // belongs after the next turn, successful or not.
        let verification1357=if attempt==0{
            let pin=turn.as_ref().unwrap().lock_store1091().map_err(|_|DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned))?
                .pin_recovered_migration1356(transaction_id);
            match pin{
                Ok(Some(pin))=>{
                    drop(turn.take());
                    #[cfg(test)]
                    staging_observer1115(attempt,"recovered_prepare_pinned_off_turn");
                    let verified=pin.certify(program,migration_complement);
                    turn=Some(if online_start{self.durability.enter_mode1098(true)}else{
                        self.migration_turn1115(lease.as_ref()).map_err(DurableRuntimeCommitError::PrepareDurability)?
                    });
                    verified.map(Some)
                }
                Ok(None)=>Ok(None),
                Err(error)=>Err(error),
            }
        }else{Ok(None)};
        (recovered1356,recovered_error1357)=match verification1357{Ok(proof)=>(proof,None),Err(error)=>(None,Some(error))};
        #[cfg(test)]{
            turn.as_mut().expect("migration pin authority").migration_phase1651=
                Some(if attempt==0{"initial_lease_pin"}else{"native_retry_pin"});
        }
        let (source, source_births, target_revision, suffix_pin, mut binding, fenced, query_replay) = {
            let mut durable = turn.as_ref().unwrap().lock_store1091().map_err(|_| {
                DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
            })?;
            if let Some(committed)=durable.transaction_intent(transaction_id).cloned(){
                let requested_target=fixed_target.unwrap_or(durable.durable_head());
                drop(durable);
                drop(turn.take());
                drop(lease.take());
                // The pinned retry outcome is read-only and linearizes at the
                // exact lookup; deep program/complement comparison is detached.
                return finish_existing1286(committed,requested_target);
            }
            if online_start && self.durability.lane1098().lease.is_some() {
                return Err(DurableRuntimeCommitError::SchemaAwareTransitionUnavailable { revision: durable.durable_head() });
            }
            let (source, source_births) = self.pin_native_migration_source1086()?;
            let target_revision = source.source_revision_id460().raw().checked_add(1)
                .map(RevisionId::new).ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
            if durable.requires_recovery() {
                return Err(PhysicalExecutionError::RuntimeRecoveryRequired.into());
            }
            if durable.is_volatile() && durable.has_rowless_checkpoint_authority() {
                return Err(DurableRuntimeCommitError::PrepareDurability(DurabilityError::Protocol {
                    offset: 0, reason: "volatile rowless migration has no native historical closure issuer" }));
            }
            let context=source.source_semantic_context460();
            let expected_matches=if let Some(preflight)=&initial_preflight1263{
                let (anchor,_,identity,verified)=preflight.as_ref().map_err(Clone::clone)?;
                if !std::ptr::eq(anchor.root(),source.root())||
                    !Arc::ptr_eq(&anchor.root().physical,&source.root().physical)||
                    !std::ptr::eq(identity.as_ref(),context){
                    return Err(DurableRuntimeCommitError::SchemaAwareTransitionUnavailable{revision:source.source_revision_id460()});
                }
                *verified
            }else if let Some(expected)=expected_source{
                expected_context_pin.as_ref().is_some_and(|pin:&Arc<kernel_schema::SemanticContext>|std::ptr::eq(pin.as_ref(),context))
                    ||expected==context
            }else{true};
            if durable.durable_head()!=source.source_revision_id460()
                ||fixed_target.is_some_and(|target|target!=target_revision)||!expected_matches
                ||migration_complement.source_schema!=context.schema.revision
                ||migration_complement.target_schema!=program.target().schema.revision{
                return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
            }
            if expected_source.is_some() && expected_context_pin.is_none(){
                expected_context_pin=Some(source.rowless_revision().schema_binding().pinned_context());
            }
            if attempt == 0 {
                if let Some(error)=recovered_error1357{return Err(DurableRuntimeCommitError::PrepareDurability(error));}
                durable.retire_certified_recovered_migration1356(transaction_id,source.source_revision_id460(),
                    target_revision,recovered1356.as_ref()).map_err(DurableRuntimeCommitError::PrepareDurability)?;
            }
            if fixed_target.is_none() && reservation.is_none() {
                reservation = Some(durable.reserve_causal_history1089(source.source_revision_id460())
                    .map_err(DurableRuntimeCommitError::PrepareDurability)?);
            }
            // Pin the immutable causal roots and exact charge coordinates at
            // the same authority cut. A moving source cannot change this page;
            // current source and WAL authority are still checked at publication.
            let suffix_pin = if let Some(prior) = &previous {
                let head = source.source_revision_id460();
                let start = prior.physical.source_revision1087();
                let witness = lease.as_ref().map(|lease| lease.pin_suffix1267(start, head)
                    .ok_or(DurableRuntimeCommitError::SchemaAwareTransitionUnavailable { revision: head }))
                    .transpose()?;
                Some((start, head, durable.pin_causal_history1239(), witness))
            } else { None };
            let binding = durable.pin_migration_prepare1090().map_err(DurableRuntimeCommitError::PrepareDurability)?;
            if let Some(Ok((_,classification,_,_)))=initial_preflight1263.as_mut(){
                if let Some((fanout,nonlinear))=classification.take(){
                    lease=Some(self.durability.begin_lease1107(turn.as_ref().unwrap(),fanout,nonlinear,source.source_revision_id460()));
                }
            }
            let leased_retry = attempt > 0 && lease.is_some();
            let fenced = leased_retry && lease.as_ref().is_some_and(|lease| lease.is_closed1108());
            let query_replay = if leased_retry && lease.as_ref().is_some_and(|lease| lease.has_nonlinear1107()) {
                Some(lease.as_ref().and_then(|lease| lease.query_replay1107())
                    .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?)
            } else { None };
            (source, source_births, target_revision, suffix_pin, binding, fenced, query_replay)
        };
        if !fenced { drop(turn.take()); }
        #[cfg(test)]
        let fence_io1694=(fenced&&std::env::var_os("CFMD_MIGRATION_TIMING1112").is_some())
            .then(kernel_durability::NativeMigrationIoScope1694::start);
        let _reservation_phase = fenced.then(|| cfmd_allocator::AllocationPhase::start("migration1098_residual_fence"));
        let suffix = if let Some((start, head, history, witness)) = suffix_pin {
            #[cfg(test)]
            if !fenced { staging_observer1115(attempt, "retry_suffix_pinned_off_turn"); }
            let read=history.read1239();
            let records=if let Some(witness)=witness{
                read.watch_exact_migration_suffix1403(start,head,MIGRATION_SUFFIX_RECORDS1090,witness.coordinates1403())
                    .map_err(DurableRuntimeCommitError::PrepareDurability)?
                    .ok_or(DurableRuntimeCommitError::SchemaAwareTransitionUnavailable{revision:head})?
            }else{
                read.watch_forward_page934(start,head,MIGRATION_SUFFIX_RECORDS1090)
                    .map_err(DurableRuntimeCommitError::PrepareDurability)?
                    .filter(|records|records.last().map_or(start,|r|r.target_revision)==head)
                    .ok_or(DurableRuntimeCommitError::SchemaAwareTransitionUnavailable{revision:start})?
            };
            Some(records)
        } else { None };
        if attempt == 0 { before_initial_build(); }
        if let Some(lease) = &lease { lease.check_live1115().map_err(DurableRuntimeCommitError::PrepareDurability)?; }
        // Nonlinear Query retries use admitted ordered occurrence state or
        // an exact unchanged dependency certificate. No full residual rebuild.
        if positive_progress && attempt > 0 && lease.is_none() {
            if !previous.as_ref().is_some_and(|prior| prior.physical.supports_nonlinear_retry1105(source.root().physical.as_ref())) {
                return Err(DurableRuntimeCommitError::SchemaAwareTransitionUnavailable { revision: source.source_revision_id460() });
            }
        }

        if let Some(records) = suffix.as_ref().filter(|_| lease.is_none()) {
            let _phase = cfmd_allocator::AllocationPhase::start("migration1090_suffix_budget");
            let fanout = Self::migration_work_fanout1099(&source, program);
            if !migration_suffix_budget1090(records, fanout).map_err(DurableRuntimeCommitError::PrepareDurability)? {
                return Err(DurableRuntimeCommitError::SchemaAwareTransitionUnavailable { revision: source.source_revision_id460() });
            }
        }
        // A fenced residual cannot encode below the identical lower codec
        // floor. Reject an impossible roster before allocating or walking
        // target authority here. This changes neither cap nor admissible input.
        let impossible_roster=(fenced || (attempt>0 && lease.is_some())) &&
            kernel_durability::physical_migration_roster_floor1580(program.target().schema.relations().len())
                .is_none_or(|bytes|bytes>kernel_durability::MIGRATION_RESIDUAL_INSPECTED_BYTES1114);
        let require_ordered_graph = lease.as_ref().is_some_and(|l| l.has_nonlinear1107());
        let sparse_required = attempt > 0 && lease.is_some();
        // Route rejection through the same authoritative txid adjudication
        // below; a concurrent winner is still entitled to its exact result.
        let prepared=if impossible_roster{
            Err(DurableRuntimeCommitError::PrepareDurability(DurabilityError::PayloadTooLarge))
        }else{self.prepare_source_native_migration_lineage_at1086(
            source, source_births, program, target_revision,
            previous.as_ref(), suffix.as_deref(), sparse_required, fenced, require_ordered_graph, query_replay.as_ref(),
            if attempt==0 {lease.as_ref()}else{None})};
        issued = match prepared {
            Ok(issued) => issued,
            Err(preflight_error) => {
                if turn.is_none() {
                    // This rejected source may no longer be HEAD. Do not
                    // retire its last pinned causal frontier leaf under a
                    // newly acquired authority just to check idempotency.
                    drop(binding);
                    turn=Some(self.migration_turn1115(lease.as_ref()).map_err(DurableRuntimeCommitError::PrepareDurability)?);
                }
                let durable = turn.as_ref().unwrap().lock_store1091().map_err(|_| {
                    DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
                })?;
                if let Some(committed)=durable.transaction_intent(transaction_id).cloned(){
                    let requested_target=target_revision;
                    drop(durable);
                    drop(turn.take());
                    drop(lease.take());
                    // The pinned retry outcome is read-only and linearizes at the
                    // exact lookup; deep program/complement comparison is detached.
                    return finish_existing1286(committed,requested_target);
                }
                if matches!(&preflight_error, DurableRuntimeCommitError::Runtime(PhysicalExecutionError::Query(
                    kernel_query::RelQueryError::UnsupportedOccurrenceOrder1105 | kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105))) {
                    return Err(DurableRuntimeCommitError::SchemaAwareTransitionUnavailable { revision: target_revision });
                }
                return Err(preflight_error);
            }
        };
        if !capture_after_stage1115 { after_capture(attempt, &issued.prepared); }
        if let Some(lease) = &lease { lease.check_live1115().map_err(DurableRuntimeCommitError::PrepareDurability)?; }
        let transport = Arc::clone(&issued.prepared.transport1086);
        row_local_preimages718=if migration_complement.allows_native_forward_archive1042() {
            issued.prepared.reuse1086.issue_row_local_preimages1095(
                previous.as_ref().map(|p| (&p.physical, p.preimages.as_slice())), suffix.as_deref(),
            )?
        } else {
            Vec::new()
        }.into();
        // Keep the old immutable candidate alive until after the admission lane
        // is released. On error, the outer lease is declared after previous.
        pending_epoch = {
            let _phase = cfmd_allocator::AllocationPhase::start("migration1090_stage_epoch");
            let current = issued.prepared.source.root();
            current.historical.prepare_schema_epoch1090(
                current.revision.id(), target_revision, current.revision.schema_binding().pinned_context(),
                current.revision.clone_non_relation_state(), program.clone(),
            )
        };
        let source_issued_query722 = migration_complement.allows_native_forward_archive1042()
            && program.field_rewrites().is_empty()
            && program.relation_rewrites().iter().any(|rewrite| matches!(rewrite,
                kernel_transport::MigrationRelationRewrite::Query(_)));
        let descriptor=(||->Result<DurableRevisionDescriptor,DurableRuntimeCommitError>{
            if descriptor_seed1367.is_none(){
                descriptor_seed1367=Some(kernel_durability::NativeMigrationDescriptorSeed1367::new(
                    program.clone(),migration_complement.clone(),&self.registry,
                ).map_err(DurabilityError::Encode).map_err(DurableRuntimeCommitError::PrepareDurability)?);
            }
            Ok(descriptor_seed1367.as_ref().expect("exact seed formed").bind(
                transaction_id,issued.prepared.source.source_revision_id460(),target_revision,
            ))
        })().map(|mut descriptor:DurableRevisionDescriptor| {
        descriptor.physical_transition = Some(kernel_durability::DurablePhysicalTransitionImage {
            incremental: false,
            source_revision: issued.prepared.source.source_revision_id460(),
            target_revision,
            target_schema_revision: program.target().schema.revision,
            relations: std::mem::take(&mut issued.prepared.images),
            transition_receipt438: None,
            row_local_preimages718: row_local_preimages718.clone(),
            source_issued_finite656: false,
            source_issued_query722,
            original_target_physical_digest819: None,
        });
        descriptor
        });
        let staged: Result<_, DurableRuntimeCommitError> = (|| {
            let _phase = cfmd_allocator::AllocationPhase::start("migration1090_stage_prepare");
            #[cfg(test)]
            if attempt == 1 && std::env::var_os("CFMD_QUERY_STAGE_FAILURE1113").is_some() {
                return Err(DurableRuntimeCommitError::PrepareDurability(DurabilityError::PayloadTooLarge));
            }
            let descriptor=descriptor?;
            let encoded=if fenced{
                binding.stage_graph_closed_with_pin1691(descriptor,stage_reuse1093.as_ref(),stage_semantics1366.as_ref())
            }else{
                binding.stage_graph_with_semantic_pin1366(descriptor,stage_reuse1093.as_ref(),
                    fixed_target.is_none(),attempt>0&&lease.is_some(),stage_semantics1366.as_ref())
            }.map_err(DurableRuntimeCommitError::PrepareDurability)?;
            // Strict one-attempt migrations retain one staging/publication turn.
            // Concurrent identical txids observe the winner's committed outcome,
            // rather than racing its intermediate unreferenced reservation.
            if fixed_target.is_some() && turn.is_none() {
                turn = Some(self.durability.enter1091());
            }
            // Optimistic online staging uses a separate turn per bounded write.
            let mut reserved = self.with_migration_store1092(turn.as_ref(), lease.as_ref(), "reserve_staged_extent", |store|
                store.reserve_migration_extent1092(&mut binding, encoded))
                .map_err(DurableRuntimeCommitError::PrepareDurability)?;
            staging_observer1115(attempt, "extent_reserved");
            #[cfg(test)]
            Self::native_migration_crash_boundary630("extent_reserved", attempt);
            #[cfg(test)]
            let mut first_chunk = true;
            loop {
                let finished = if turn.is_none(){
                    let permit=self.with_migration_store1092(None,lease.as_ref(),"write_extent_chunk",|store|
                        store.write_migration_extent_detached1583(&mut reserved))
                        .map_err(DurableRuntimeCommitError::PrepareDurability)?;
                    if let Some(permit)=permit{
                        // The file identity is pinned, but no writer turn is
                        // held during fd synchronization. Exact rejoin is
                        // still required before PREPARE can refer to it.
                        staging_observer1115(attempt,"extent_before_detached_sync1583");
                        let receipt=permit.synchronize();
                        self.with_migration_store1092(None,lease.as_ref(),"exact_extent_sync_rejoin",|store|{
                            store.finish_migration_extent_detached1583(&mut reserved,receipt)?;
                            if let Some(lease)=&lease{lease.mark_staged1115();}
                            Ok(())
                        }).map_err(DurableRuntimeCommitError::PrepareDurability)?;
                        true
                    }else{false}
                }else{self.with_migration_store1092(turn.as_ref(), lease.as_ref(), "fenced_extent", |store| {
                    let finished = store.write_migration_extent_chunk1092(&mut reserved)?;
                    if finished { if let Some(lease) = &lease { lease.mark_staged1115(); } }
                    Ok(finished)
                }).map_err(DurableRuntimeCommitError::PrepareDurability)?};
                #[cfg(test)]
                if first_chunk {
                    first_chunk = false;
                    if !finished { staging_observer1115(attempt, "extent_partial"); Self::native_migration_crash_boundary630("extent_partial", attempt); }
                }
                if finished { break; }
            }
            let mut synced = reserved.finish().map_err(DurableRuntimeCommitError::PrepareDurability)?;
            #[cfg(test)]
            Self::native_migration_crash_boundary630("extent_staged", attempt);
            if stage_semantics1366.is_none(){stage_semantics1366=Some(synced.pin_target_semantics1366());}
            let next_reuse = synced.take_reuse1093();
            if fenced {
                debug_assert!(retired_stage1101.is_none());
                retired_stage1101 = std::mem::replace(&mut stage_reuse1093, next_reuse);
            } else {
                stage_reuse1093 = next_reuse;
            }
            let projection=synced.pin_staged_causal_projection1281();
            if projection.transaction_id!=transaction_id
                || projection.source_revision!=issued.prepared.source.source_revision_id460()
                || projection.target_revision!=target_revision || projection.validate_identity().is_err()
                || !matches!(&projection.intent,DurableTransactionIntent::SchemaMigration{
                    program:p,migration_complement:c,..
                } if p==program && c==migration_complement){
                return Err(DurableRuntimeCommitError::PrepareDurability(DurabilityError::Protocol{
                    offset:0,reason:"native migration staged projection differs from requested exact intent",
                }));
            }
            prebound_epoch1283=Some(pending_epoch.prebind1283(projection.id.0));
            Ok((synced,projection))
        })();
        if capture_after_stage1115 && staged.is_ok() { after_capture(attempt, &issued.prepared); }
        // The public Arc storage belongs to this single private candidate.
        // On the optimistic path it is allocated before reacquiring FIFO,
        // never after the COMMIT has acknowledged durable publication.
        let mut target_owner=Arc::new(issued.prepared.target);
        #[cfg(test)]
        if turn.is_none(){staging_observer1115(attempt,"publication_owner_preformed_off_turn");}
        let _publication_phase = cfmd_allocator::AllocationPhase::start("migration1090_publication_ticket");
        if turn.is_none() {
            if let Some(lease)=lease.as_ref().filter(|_|staged.is_ok() && attempt+2<max_attempts){
                let (authority,prepared)=lease.enter_with_refund1256(issued.prepared.source.source_revision_id460())?;
                prepared_refund1256=prepared;turn=Some(authority);
            }else{turn=Some(self.migration_turn1115(lease.as_ref()).map_err(DurableRuntimeCommitError::PrepareDurability)?);}
        }
        // These private publication owners may have the last large native
        // backing. Declare their storage outside the publication turn's drop
        // order even on stale, poisoned or uncertain-COMMIT exits.
        let (ready_stage,projection);
        let rebound;
        let mut publication_turn=turn.take();
        #[cfg(test)]{
            publication_turn.as_mut().expect("publication authority").migration_phase1651=
                Some(if fenced || fixed_target.is_some(){"fenced_stage_and_publish"}else{"native_prepare_commit_publish"});
        }
        let mut durable = publication_turn.as_ref().unwrap().lock_store1091().map_err(|_| {
            DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
        })?;
        if let Some(committed)=durable.transaction_intent(transaction_id).cloned(){
            let requested_target=target_revision;
            drop(durable);
            drop(publication_turn.take());
            drop(lease.take());
            // The pinned retry outcome is read-only and linearizes at the
            // exact lookup; deep program/complement comparison is detached.
            return finish_existing1286(committed,requested_target);
        }
        if durable.requires_recovery() {
            let _ = self.cell.force_recovery_required();
            return Err(PhysicalExecutionError::RuntimeRecoveryRequired.into());
        }
        // Keep idempotent winner/recovery checks, but never advance a private
        // candidate after an unsuccessful synchronization of its physical prefix.
        (ready_stage,projection) = staged?;
        retired_causal_roots1306=ready_stage.pin_retired_causal_roots1306();
        retired_native_descriptor1373=ready_stage.pin_native_descriptor_for_retirement1373();
        let mut births = self.rowless_births.lock().map_err(|_| {
            DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
        })?;
        let live = self.cell.root.read().map_err(|_| {
            PhysicalExecutionError::RuntimePublicationPoisoned
        })?;
        let RuntimeRevisionCellState::Serving(current) = &*live else {
            return Err(PhysicalExecutionError::RuntimeRecoveryRequired.into());
        };
        let history = births.as_ref().ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
        if durable.durable_head() != issued.prepared.source.source_revision_id460()
            || !std::ptr::eq(current.as_ref(), issued.prepared.source.root())
            || current.root_identity != issued.prepared.source.root().root_identity
            || !Arc::ptr_eq(&current.physical, &issued.prepared.source.root().physical)
            || !history.same_authority1086(&issued.source_births1086)
            || !durable.migration_prepare_matches1090(&binding)
        {
            if !fenced && fixed_target.is_none() && attempt + 1 < max_attempts
                && (!positive_progress || lease.is_some() || issued.prepared.reuse1086.has_nonlinear_query1104()) {
                let advanced = durable.durable_head() > issued.prepared.source.source_revision_id460();
                if advanced && max_attempts.saturating_sub(attempt) <= 2 {
                    if let Some(lease) = &lease { lease.close1098(); }
                }
                #[cfg(test)]
                if advanced && lease.as_ref().is_some_and(|lease| !lease.is_closed1108()) {
                    Self::native_migration_crash_boundary630("before_credit_refund", attempt);
                }
                let retired_steps1112 = if advanced {
                    lease.as_ref().and_then(|lease| lease.retire_staged_prefix1112(issued.prepared.source.source_revision_id460(),&mut prepared_refund1256))
                } else { None };
                #[cfg(test)]
                if retired_steps1112.is_some() {
                    Self::native_migration_crash_boundary630("after_credit_refund", attempt);
                }
                drop(live);
                drop(births);
                drop(durable);
                drop(publication_turn.take());
                drop(retired_steps1112);
                if !advanced && (lease.is_some() || positive_progress) {
                    return Err(DurableRuntimeCommitError::SchemaAwareTransitionUnavailable { revision: issued.prepared.source.source_revision_id460() });
                }
                if advanced {
                    previous = Some(CertifiedMigrationRetry1089 {
                        previous_source_births1546:issued.source_births1086,
                        previous_target_births1546:issued.births,
                        nonrelation_mode1414:issued.prepared.nonrelation_mode1414,
                        preimages: row_local_preimages718,
                        physical:issued.prepared.reuse1086,
                        target:Arc::try_unwrap(target_owner).unwrap_or_else(|_|unreachable!("candidate Arc never escaped")),
                        transport1112: Arc::clone(&issued.prepared.transport1086),
                        source_nonrelation_i0002: issued.prepared.source.root().revision.clone_non_relation_state(),
                    });
                }
                continue;
            }
            return Err(DurableRuntimeCommitError::SchemaAwareTransitionUnavailable {
                revision: issued.prepared.source.source_revision_id460(),
            });
        }
        // Same-head staged candidate is ready. Close only now (or when the
        // final permitted retry / an exhausted writer has already fenced).
        if let Some(lease) = &lease { lease.close1098(); }
        drop(live);
        rebound = issued.births;
        let unwind = PublicationUnwind1090(&self.cell);
        publication_observer(false, &issued.prepared.source);
        #[cfg(test)]
        Self::native_migration_crash_boundary630("before_prepare", attempt);
        let prepared = match durable.prepare_staged_migration1090(ready_stage) {
            Ok(prepared) => prepared,
            Err(error) => {
                if durable.requires_recovery() { let _ = self.cell.force_recovery_required(); }
                return Err(DurableRuntimeCommitError::PrepareDurability(error));
            }
        };
        #[cfg(test)]
        Self::native_migration_crash_boundary630("after_prepare", attempt);
        let receipt = match durable.prepared_causal_receipt(prepared) {
            Ok(Some(receipt)) => receipt,
            result => {
                let _ = self.cell.force_recovery_required();
                return Err(DurableRuntimeCommitError::PrepareDurability(result.err().unwrap_or(
                    DurabilityError::Protocol { offset: 0,
                        reason: "native migration PREPARE must carry source-owned causal receipt" })));
            }
        };
        if receipt.id != prepared.revision_effect_id() || !Arc::ptr_eq(&receipt,&projection)
        {
            let _ = self.cell.force_recovery_required();
            return Err(DurableRuntimeCommitError::PrepareDurability(DurabilityError::Protocol {
                offset: 0,
                reason: "native migration causal receipt differs from WAL PREPARE",
            }));
        }
        {
            let _phase = cfmd_allocator::AllocationPhase::start("migration1090_bind_epoch");
            let target=Arc::get_mut(&mut target_owner).expect("candidate Arc never escaped");
            prebound_epoch1283.take().expect("stage prepared exact epoch owner").publish(&mut target.historical,receipt.id.0);
        }
        let committed = match durable.durably_commit(prepared) {
            Ok(committed) => committed,
            Err(error) => {
                let _ = self.cell.force_recovery_required();
                return Err(DurableRuntimeCommitError::CommitDurabilityUncertain(error));
            }
        };
        if let Err(error) = admit_committed_root_receipt400(
            prepared, committed, target_owner.revision.id(), target_owner.physical.revision(),
        ) {
            let _ = self.cell.force_recovery_required();
            return Err(DurableRuntimeCommitError::CommitDurabilityUncertain(error));
        }
        #[cfg(test)]
        Self::native_migration_crash_boundary630("after_commit", attempt);
        publication_observer(true, &issued.prepared.source);
        let mut live = self.cell.root.write().map_err(|_| {
            DurableRuntimeCommitError::CommitDurabilityUncertain(DurabilityError::Poisoned)
        })?;
        if !matches!(&*live, RuntimeRevisionCellState::Serving(root)
            if Arc::ptr_eq(root, &issued.prepared.source.root)) {
            *live = RuntimeRevisionCellState::RecoveryRequired;
            return Err(DurableRuntimeCommitError::CommitDurabilityUncertain(DurabilityError::Protocol {
                offset: 0, reason: "migration publication root changed after durable COMMIT" }));
        }
        *live = RuntimeRevisionCellState::Serving(target_owner);
        let prior_births = births.replace(rebound);
        drop(live);
        drop(unwind);
        drop(births);
        drop(durable);
        drop(publication_turn.take());
        drop(lease.take());
        #[cfg(test)]
        if let Some(io)=fence_io1694{
            let io=io.finish();
            // The one reservation, PREPARE reference and COMMIT contain
            // length/body/root writes. Each extent chunk contributes one
            // write_all API call. Reservation geometry is separately synced.
            let chunks=io.write_calls.checked_sub(9).expect("three native control records");
            assert!((1..=256).contains(&chunks));
            assert_eq!(io.write_calls,io.write_successes);
            assert_eq!(io.sync_data_calls,4);
            assert_eq!(io.sync_data_successes,4);
            assert_eq!(io.sync_all_calls,1);
            assert_eq!(io.sync_all_successes,1);
            assert_eq!(io.set_len_calls1290,1);
            assert_eq!(io.set_len_successes1290,1);
            eprintln!("CONT1694_FENCE_IO chunk_writes={chunks} control_writes=9 issued_total={} bytes={} sync_data=4 sync_all=1 extend=1 api_only=true PASS",
                io.write_calls,io.write_completed_bytes);
        }
        drop(_reservation_phase);
        {
            let _phase = cfmd_allocator::AllocationPhase::start("migration1101_retired_owners");
            drop(retired_causal_roots1306);
            drop(retired_native_descriptor1373);
            drop(prior_births);
            drop(previous.take());
            drop(retired_stage1101.take());
            drop(stage_reuse1093.take());
        }
        // Cache construction remains strictly off the released authority.
        self.publish_verified_schema_epoch_transport(issued.prepared.source.source_semantic_context460().clone(),program.clone(),transport);
        self.revision_publication.notify_revision_published();
        return Ok(DurableRuntimeCommitOutcome::Committed(DurableRuntimeCommitReceipt {
            durable: committed,
            publication: RuntimePublicationEffect::Rebuilt,
        }));
        }
        unreachable!("bounded migration attempt always returns or advances")
    }

    /// Bind transformed non-relation state and verified physical target slices
    /// to the SAME immutable Physical/B1 formation. Run checkpoint-wide typed
    /// and dynamic constraint validation without constructing a full Revision.
    /// This intentionally grants no Γ history, WAL seal or COMMIT capability.
    pub(crate) fn prepare_source_native_migration_target618(
        &self,
        program: &kernel_transport::SchemaMigrationProgram,
        target_revision: RevisionId,
    ) -> Result<SourceNativeMigrationTarget618, DurableRuntimeCommitError> {
        let source = self.cell.snapshot()?;
        self.prepare_source_native_migration_target_at1086(source, program, target_revision, None, None, None, false, false, false, None, None)
            .map(|(prepared, _)| prepared)
    }

    fn prepare_source_native_migration_target_at1086(
        &self,
        source: RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
        program: &kernel_transport::SchemaMigrationProgram,
        target_revision: RevisionId,
        previous: Option<&CertifiedMigrationRetry1089>,
        suffix: Option<&[Arc<DurableRevisionEffectRecord>]>,
        source_births: Option<&CheckpointCarrierOrigins382>,
        sparse_required: bool,
        fenced: bool,
        require_ordered_graph: bool,
        query_replay: Option<&crate::direct_relation_root::OrderedQueryLeaseReplay1107>,
        activation_lease1250: Option<&MigrationAdmissionLease1098<'_, DurableRevisionStore>>,
    ) -> Result<(SourceNativeMigrationTarget618, Option<CheckpointCarrierOrigins382>), DurableRuntimeCommitError> {
        let source_revision = source.source_revision_id460();
        if source_revision.raw().checked_add(1).map(RevisionId::new)
            != Some(target_revision)
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
        // `previous` is private to this invocation of the same immutable
        // program. A changed source semantic context invalidates its proof.
        let bootstrap=match activation_lease1250 {
            Some(lease)=>lease.initial_bootstrap1251().map_err(DurableRuntimeCommitError::PrepareDurability)?,
            None=>None,
        };
        let transport = if let Some(seed)=&bootstrap {
            if previous.is_some() || !Arc::ptr_eq(&seed.source,&source.root().physical) || seed.target!=target_revision
                || seed.transport.source()!=source.source_semantic_context460() || seed.transport.target()!=program.target(){
                return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
            }
            Arc::clone(&seed.transport)
        }else if let Some(prior) = previous {
            if prior.transport1112.source() != source.source_semantic_context460()
                || prior.transport1112.target() != program.target() {
                return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
            }
            Arc::clone(&prior.transport1112)
        } else {
            Arc::new(program.verify(source.source_semantic_context460(), &self.registry)
                .map_err(DurableRuntimeCommitError::MigrationTransport)?)
        };
        if sparse_required && (previous.is_none() || suffix.is_none_or(|records| records.is_empty())) {
            return Err(DurableRuntimeCommitError::SchemaAwareTransitionUnavailable { revision: source_revision });
        }
        // Classification belongs to the exact immutable verified transport,
        // never the moving HEAD. The transport Arc and endpoints were just
        // certified; a fenced retry consumes the same proof without scanning
        // the complete schema and relation slices again.
        let nonrelation_mode1414=bootstrap.as_ref().map(|seed|seed.nonrelation_mode1414)
            .or_else(||previous.map(|prior|prior.nonrelation_mode1414))
            .unwrap_or_else(||MigrationNonRelationMode1414::form(&transport));
        let source_non_relation = source.source_non_relation_state462()
            .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
        let field_successor_i0002 = prepare_migration_fields_i0002(&transport, &self.registry,
            previous, suffix, &source_non_relation, source.root().revision.dense_type_extents(),nonrelation_mode1414)?;
        let transformed_sparse_i0002 = field_successor_i0002.is_some();
        let non_relation = if let Some(state) = field_successor_i0002 {
            state
        } else if transport.preserves_field_coordinates1119() {
            source_non_relation
        } else {
            if sparse_required { return Err(DurableRuntimeCommitError::SchemaAwareTransitionUnavailable { revision: source_revision }); }
            transport.transport_non_relation_state(&source_non_relation)
                .map_err(DurableRuntimeCommitError::MigrationTransport)?
        };
        let (images,physical,reuse1086)=if let Some(seed)=&bootstrap {
            let image=seed.take_image()?;
            self.activate_nonlinear_lease1107(activation_lease1250.expect("initial lease"),seed)?;
            image
        }else{
            crate::DirectRelationSetRoot::issue_verified_migration_images1086(
                &source.root().physical,target_revision,&transport,None,&self.registry,
                previous.map(|prior|&prior.physical),suffix,require_ordered_graph,query_replay,Some(&self.durability.bootstrap_query_budget1332))?
        };
        drop(bootstrap);
        let reader = PinnedDirectRelationRead::bind(physical.as_ref(), target_revision)
            .map_err(PhysicalExecutionError::from)?;
        let semantic_phase = cfmd_allocator::AllocationPhase::start("migration1089_semantic_checkpoint");
        // An already closed turn may prove sameness only by exact immutable
        // owners. If a mixed suffix changed an owner, use the same verified
        // forward/reverse guards and source-native derivative as before. A
        // newly allocated extensional equal state is not an issuer proof.
        let same_owner1697=|a:kernel_model::ModelNonRelationView<'_>,b:kernel_model::ModelNonRelationView<'_>|
            a.carriers.shares_storage_with(b.carriers)
                && a.fields.shares_storage_with(b.fields)
                && a.lifecycle.shares_storage_with(b.lifecycle);
        let same_nonrelation1697=previous.is_some_and(|prior| {
            if fenced {
                same_owner1697(prior.target.revision.non_relation_view(),non_relation.view())
            }else{
                prior.target.revision.clone_non_relation_state()==non_relation
            }
        });
        let admitted_mixed1119 = !same_nonrelation1697 && previous.is_some_and(|prior| {
            transformed_sparse_i0002 || (nonrelation_mode1414==MigrationNonRelationMode1414::Identity
                && (!fenced || same_owner1697(prior.target.revision.non_relation_view(),prior.source_nonrelation_i0002.view()))
                && suffix.is_some_and(|records| records.iter().all(|record| match &record.change {
                    DurableRevisionChange::RelationData { carrier_effect: Some(_), .. } => true,
                    DurableRevisionChange::MixedRevision { carrier_effect: Some(_), model_delta, model_complement: Some(reverse), .. } =>
                        migration_lifecycle_delta1119(model_delta) && migration_lifecycle_delta1119(reverse),
                    _ => false,
                })))
        });
        #[cfg(test)]
        if fenced&&std::env::var_os("CFMD_MIGRATION_TIMING1112").is_some(){
            eprintln!("CONT1697_NONRELATION_PIN exact_same_owner={same_nonrelation1697} admitted_mixed={admitted_mixed1119} full_state_comparison=false");
        }
        let delta = match (previous, suffix) {
            (Some(prior), Some(records)) if prior.target.revision.semantic_context() == transport.target()
                && (same_nonrelation1697 || admitted_mixed1119) => {
                reuse1086.semantic_delta_from_prior1089(&prior.physical, records)?
            }
            _ => None,
        };
        if sparse_required && delta.is_none() {
            return Err(DurableRuntimeCommitError::SchemaAwareTransitionUnavailable { revision: source_revision });
        }
        let (semantic, admitted_vmf) = if let Some(ref delta) = delta {
            let _phase = cfmd_allocator::AllocationPhase::start("migration1089_semantic_sparse");
            let prior = previous.ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
            if !delta.binds(&prior.target.physical,&physical){return Err(PhysicalExecutionError::InvalidRevisionTransition.into());}
            let mut changes = Vec::new_in(cfmd_allocator::NativeAllocation);
            changes.extend(delta.edits().iter().map(|edit| kernel_revision::RowlessRelationChange1052 {
                relation: edit.relation, removed_positions: &edit.removed,
                inserted: &edit.inserted, inserted_handles: &edit.inserted_handles, replacements: &edit.replacements,
                footprint: kernel_validation::RelationMutationFootprint::full(),
            }));
            let prior_reader = PinnedDirectRelationRead::bind(prior.target.physical.as_ref(), prior.target.revision.id())
                .map_err(PhysicalExecutionError::from)?;
            let semantic = if admitted_mixed1119 {
                source.root().violation_state().require_zero()?;
                let incidence = transport.certify_migration_incidence_i0013().ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
                let candidate = if transformed_sparse_i0002 {
                    prior.target.revision.derive_migration_field_successor_i0002(
                        target_revision, &self.registry, &source.root().revision, &incidence, &non_relation, &changes, &prior_reader, &reader,
                    )
                } else {
                    prior.target.revision.derive_admitted_migration_mixed_successor1119(
                        target_revision, &self.registry, &source.root().revision, &incidence, &changes, &prior_reader, &reader,
                    )
                };
                candidate.map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?
                    .ok_or(DurableRuntimeCommitError::SchemaAwareTransitionUnavailable { revision: source_revision })?
            } else {
                prior.target.revision.derive_source_issued_relation_successor(
                    target_revision, &self.registry, &changes, &prior_reader, &reader,
                ).map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?
            };
            if semantic.live_ref_sensitivity().has_unresolved_targets() {
                return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
            }
            let measure = prior.target.rowless_successor_measure1051(
                &semantic, &changes, &reader, &self.registry, admitted_mixed1119, admitted_mixed1119,
            )?;
            let vmf = RuntimeViolationState {
                revision: target_revision,
                semantic_revision: semantic.semantic_context().revision(),
                measure,
                model_rule_witnesses: semantic.model_rule_witnesses().clone(),
            };
            vmf.require_zero()?;
            (semantic, Some(vmf))
        } else {
            let _phase = cfmd_allocator::AllocationPhase::start("migration1089_semantic_full");
            (kernel_revision::RowlessRevisionCandidate::build_checkpoint_from_admitted_source(
                target_revision, transport.target(), &self.registry, non_relation, &reader,
            ).map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?, None)
        };
        drop(semantic_phase);
        let births = if let Some(source_births) = source_births {
            let _phase = cfmd_allocator::AllocationPhase::start("migration1088_lineage");
            let target = if let Some(prior)=previous.filter(|_|delta.is_some()) {
                source_births.rebind_residual_lineage1546(
                    Arc::clone(&physical),source.root().physical.as_ref(),&transport,
                    &prior.previous_source_births1546,&prior.previous_target_births1546,&prior.target.physical,
                )
            }else{
                source_births.rebind_migration393(Arc::clone(&physical),source.root().physical.as_ref(),&transport)
            }.map_err(|_|PhysicalExecutionError::InvalidRevisionTransition)?;
            target.certify_checkpoint_root1072(&physical)?;
            Some(target)
        } else { None };
        let desired=NativeMaterializationInputs1440::Source(source.root());
        let _phase = cfmd_allocator::AllocationPhase::start("migration1089_bundle");
        // Admit Γ against the verified origins BEFORE compiling remaining
        // materializations. No provisional generic pair is constructed.
        let lineage = births.as_ref().filter(|_| source.root().gamma_build_policy == GammaBuildPolicy::CompiledExactI64)
            .map(GammaBirthAdmission407::CertifiedOrigins);
        let target = RuntimeRevisionBundle::<kernel_revision::RowlessRevisionCandidate>::build_native_checkpoint_impl407(
            semantic,physical,desired,&self.registry,lineage,admitted_vmf,
            previous.map(|prior| (&prior.target, transport.as_ref(), delta.as_ref(), sparse_required)),
            Some((source.root(), transport.as_ref())),
        )?;
        Ok((SourceNativeMigrationTarget618 { nonrelation_mode1414, source, images, target, transport1086: transport, reuse1086 }, births))
    }

    /// Issue an exact old-rank → newly born target-handle witness from the
    /// existing verified migration candidate and pinned Physical/B1 source.
    /// No historical raw inverse is inferred from transformed target values.
    pub(crate) fn prepare_source_native_row_local_bridge717(
        &self,
        program: &kernel_transport::SchemaMigrationProgram,
        target_revision: RevisionId,
        target_relation: SemanticId,
    ) -> Result<SourceNativeRowLocalBridge717, DurableRuntimeCommitError> {
        let prepared = self.prepare_source_native_migration_target618(program, target_revision)?;
        let live = self.cell.snapshot()?;
        if !std::ptr::eq(live.root(), prepared.source.root()) {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
        let transport = Arc::clone(&prepared.transport1086);
        let bridge = crate::DirectRelationSetRoot::certify_row_local_bridge717(
            &prepared.source.root().physical,
            &prepared.target.physical,
            &transport,
            target_relation,
        )?;
        Ok(SourceNativeRowLocalBridge717 { prepared, bridge })
    }

    /// Certify transport of exact source occurrences to the currently pinned
    /// Physical/B1 head. This checks existing Γ lineage, never reconstructs
    /// it from row equality. A missing, rewritten, or re-born handle rejects
    /// transport even when its value equals a new occurrence.
    ///
    /// This is a read-only certificate for stale-plan analysis, NOT a commit
    /// admission token: durable publication must recheck its source under the
    /// writer's publication locks before changing the WAL.
    pub fn certify_source_handle_transport507(
        &self,
        formation: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
        coordinates: &[(SemanticId, kernel_types::StableRowHandle)],
    ) -> Result<Option<RevisionId>, DurableRuntimeCommitError> {
        let lineage = self.rowless_births.lock().map_err(|_| {
            DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
        })?;
        let head = self.snapshot()?;
        let lineage = lineage.as_ref().ok_or(
            PhysicalExecutionError::InvalidRevisionTransition,
        )?;
        certify_source_handles_against_head508(formation, coordinates, lineage, &head)
    }

    /// Read-only source→HEAD Γ frame certificate for all relation classes
    /// touched by an original delta. Unrelated classes may evolve; touched
    /// FIFO provenance and canonical equivalence must remain identical.
    /// The admission kernel must recheck this predicate under its WAL lock
    /// before an actual stale reissue, including all nonrelation/causal guards.
    pub fn certify_source_relation_frame509(
        &self,
        formation: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
        mutations: &[RevisionRelationMutation<'_>],
    ) -> Result<Option<RevisionId>, DurableRuntimeCommitError> {
        let lineage = self.rowless_births.lock().map_err(|_| {
            DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
        })?;
        let head = self.snapshot()?;
        let lineage = lineage.as_ref().ok_or(
            PhysicalExecutionError::InvalidRevisionTransition,
        )?;
        certify_relation_frame_against_head509(formation, mutations, lineage, &head)
    }


    /// Read-only exact typed DAG reconstruction from retained WAL/B1 authority.
    /// The result is a derived proof candidate, never a publisher or fallback.
    pub fn source_replay_typed_graph710(
        &self,
        queries: &[kernel_query::RelExpr],
        initial: RevisionId,
        boundary: RevisionId,
        anchored_epoch: Option<RevisionId>,
    ) -> Result<kernel_query::SourceTypedGraphReplay710, DurabilityError> {
        let invalid = || DurabilityError::Protocol {
            offset: 0, reason: "typed graph replay requires pinned durable historical authority",
        };
        let store = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        let pinned = self.cell.snapshot().map_err(|_| DurabilityError::Poisoned)?;
        if store.requires_recovery() || store.durable_head() != pinned.revision_id()
            || initial > boundary || boundary > pinned.revision_id()
        { return Err(invalid()); }
        if let Some(epoch) = anchored_epoch {
            let retained = pinned.root().historical.retained_schema_epochs.get(&epoch)
                .ok_or_else(invalid)?;
            if retained.source_revision != boundary { return Err(invalid()); }
            retained.index.replay_typed_graph_history710(
                queries, initial, boundary, store.semantic_registry(),
            )
        } else {
            pinned.root().historical.replay_typed_graph_history710(
                queries, initial, boundary, store.semantic_registry(),
            )
        }
    }

    /// Exact class-mass B1/WAL replay without selecting quotient representatives.
    /// This proves source chronology only, not occurrence or Plan/Forest recovery.
    pub fn source_replay_quotient_masses711(
        &self,
        relations: &std::collections::BTreeSet<kernel_types::SemanticId>,
        initial: RevisionId,
        boundary: RevisionId,
        anchored_epoch: Option<RevisionId>,
    ) -> Result<kernel_query::SourceQuotientMassReplay711, DurabilityError> {
        let invalid = || DurabilityError::Protocol {
            offset: 0, reason: "source quotient replay requires pinned durable historical authority",
        };
        let store = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        let pinned = self.cell.snapshot().map_err(|_| DurabilityError::Poisoned)?;
        if store.requires_recovery() || store.durable_head() != pinned.revision_id()
            || initial > boundary || boundary > pinned.revision_id() || relations.is_empty()
        { return Err(invalid()); }
        if let Some(epoch) = anchored_epoch {
            let retained = pinned.root().historical.retained_schema_epochs.get(&epoch)
                .ok_or_else(invalid)?;
            if retained.source_revision != boundary { return Err(invalid()); }
            retained.index.replay_quotient_history711(relations, initial, boundary, store.semantic_registry())
        } else {
            pinned.root().historical.replay_quotient_history711(relations, initial, boundary, store.semantic_registry())
        }
    }

    /// Canonical operator-node support replay from retained B1/WAL history.
    /// Does not claim raw row/occurrence identity or exact physical Plan/Forest state.
    pub fn source_replay_quotient_operators712(
        &self,
        roots: &[kernel_query::RelExpr],
        initial: RevisionId,
        boundary: RevisionId,
        anchored_epoch: Option<RevisionId>,
    ) -> Result<kernel_query::SourceQuotientOperatorReplay712, DurabilityError> {
        let invalid = || DurabilityError::Protocol {
            offset: 0, reason: "source quotient operators require pinned durable historical authority",
        };
        let store = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        let pinned = self.cell.snapshot().map_err(|_| DurabilityError::Poisoned)?;
        if store.requires_recovery() || store.durable_head() != pinned.revision_id()
            || initial > boundary || boundary > pinned.revision_id() || roots.is_empty()
        { return Err(invalid()); }
        if let Some(epoch) = anchored_epoch {
            let retained = pinned.root().historical.retained_schema_epochs.get(&epoch)
                .ok_or_else(invalid)?;
            if retained.source_revision != boundary { return Err(invalid()); }
            retained.index.replay_quotient_operator_history712(roots, initial, boundary, store.semantic_registry())
        } else {
            pinned.root().historical.replay_quotient_operator_history712(roots, initial, boundary, store.semantic_registry())
        }
    }

    /// Source-issued exact raw value/occurrence binding at the pinned physical
    /// HEAD. This borrows the *existing* B1 and physical row authority; it
    /// neither reconstructs historical identities nor stores a second catalog.
    pub fn source_head_occurrence_values713(
        &self,
        relations: &std::collections::BTreeSet<kernel_types::SemanticId>,
    ) -> Result<std::collections::BTreeMap<kernel_types::SemanticId, kernel_query::SourceOccurrenceValueWitness713>, DurabilityError> {
        let store = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        let pinned = self.cell.snapshot().map_err(|_| DurabilityError::Poisoned)?;
        Self::bind_source_occurrence_values1043(&store, &pinned, relations)
    }

    fn bind_source_occurrence_values1043(
        store: &DurableRevisionStore,
        pinned: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
        relations: &BTreeSet<SemanticId>,
    ) -> Result<BTreeMap<SemanticId, kernel_query::SourceOccurrenceValueWitness713>, DurabilityError> {
        let invalid = || DurabilityError::Protocol {
            offset: 0, reason: "exact raw occurrences require pinned physical B1 source",
        };
        if store.requires_recovery() || store.durable_head() != pinned.revision_id()
            || pinned.root().physical.revision() != pinned.revision_id()
            || pinned.root().physical.semantic_context() != pinned.source_semantic_context460()
            || relations.is_empty()
        { return Err(invalid()); }
        let mut issued = BTreeMap::new();
        for &relation in relations {
            let leaf = pinned.root().physical.relation(relation).ok_or_else(invalid)?;
            if leaf.occurrence().relation() != relation { return Err(invalid()); }
            let admitted = leaf.occurrence().admitted_source_epoch(
                pinned.revision_id(), pinned.source_semantic_context460(),
            ).map_err(|_| invalid())?;
            let image = kernel_query::SourceGammaSupportImage662::issue(
                &admitted.support_witness(),
            ).map_err(|_| invalid())?;
            let order = admitted.occurrence_handles_in_logical_order();
            let bound = kernel_query::SourceOccurrenceValueWitness713::bind_source(
                &image, &order, pinned.source_semantic_context460(), store.semantic_registry(),
                |handle| leaf.row(handle),
            ).map_err(|_| invalid())?;
            issued.insert(relation, bound);
        }
        Ok(issued)
    }

    /// Lossless historical bag occurrence reconstruction from the existing
    /// committed causal chain. Every edge must supply exact Carrier authority;
    /// migration or legacy edges are rejected rather than guessed from B1 masses.
    /// This does not recover historical occurrence ordering.
    pub fn source_retained_carrier_lineage714(
        &self,
        relation: kernel_types::SemanticId,
        oldest: RevisionId,
    ) -> Result<kernel_query::SourceCarrierLineage714, DurabilityError> {
        self.source_retained_carrier_lineage_impl716(relation, oldest, false)
    }

    /// Exact raw history across source-certified identity-preserving migrations.
    /// Only a retained committed, independently verified Passthrough migration
    /// program may bridge an epoch. RowLocal, Query and missing epoch authority
    /// are rejected; the older 714 contract stays strictly single-epoch.
    pub fn source_retained_carrier_lineage716(
        &self,
        relation: kernel_types::SemanticId,
        oldest: RevisionId,
    ) -> Result<kernel_query::SourceCarrierLineage714, DurabilityError> {
        self.source_retained_carrier_lineage_impl716(relation, oldest, true)
    }

    fn source_retained_carrier_lineage_impl716(
        &self,
        relation: kernel_types::SemanticId,
        oldest: RevisionId,
        allow_passthrough: bool,
    ) -> Result<kernel_query::SourceCarrierLineage714, DurabilityError> {
        let store = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        let pinned = self.cell.snapshot().map_err(|_| DurabilityError::Poisoned)?;
        let current = Self::bind_source_occurrence_values1043(&store, &pinned, &BTreeSet::from([relation]))?;
        let head = &current[&relation];
        let records = store.revision_transition_records_back_to(oldest, head.revision())?
            .ok_or(DurabilityError::Protocol {
                offset: 0, reason: "historical raw occurrence lineage lacks retained transitions",
            })?;
        Self::source_retained_carrier_lineage_from_records1043(
            &store, &pinned, head, oldest, &records, allow_passthrough,
        )
    }

    fn source_retained_carrier_lineage_from_records1043(
        store: &DurableRevisionStore,
        pinned: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
        head: &kernel_query::SourceOccurrenceValueWitness713,
        oldest: RevisionId,
        records: &[Arc<DurableRevisionEffectRecord>],
        allow_passthrough: bool,
    ) -> Result<kernel_query::SourceCarrierLineage714, DurabilityError> {
        let effects = Self::source_retained_carrier_effects1053(store.semantic_registry(), pinned, head.relation(), records, allow_passthrough)?;
        kernel_query::SourceCarrierLineage714::reverse_from_committed_chain(
            head, oldest, &effects,
        ).ok_or(DurabilityError::Protocol {
            offset: 0, reason: "historical raw occurrence lineage requires complete committed Carrier authority",
        })
    }

    fn source_retained_carrier_effects1053(
        registry: &kernel_semantics::SemanticRegistry,
        pinned: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
        relation: SemanticId,
        records: &[Arc<DurableRevisionEffectRecord>],
        allow_passthrough: bool,
    ) -> Result<Vec<kernel_semantics::CarrierCommitEffect, cfmd_allocator::HistoryScratchAllocation>, DurabilityError> {
        let mut effects = Vec::with_capacity_in(records.len(), cfmd_allocator::HistoryScratchAllocation);
        Self::visit_retained_carrier_effects1154(registry, pinned, relation, records, allow_passthrough, |record, effect| {
            effects.push(effect.cloned().unwrap_or_else(|| kernel_semantics::CarrierCommitEffect::new(
                record.source_revision, record.target_revision, Vec::<kernel_semantics::CarrierMutation>::new(),
            )));
            Ok(())
        })?;
        Ok(effects)
    }

    fn visit_retained_carrier_effects1154(
        registry: &kernel_semantics::SemanticRegistry,
        pinned: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
        relation: SemanticId,
        records: &[Arc<DurableRevisionEffectRecord>],
        allow_passthrough: bool,
        mut visit: impl FnMut(&DurableRevisionEffectRecord, Option<&kernel_semantics::CarrierCommitEffect>) -> Result<(), DurabilityError>,
    ) -> Result<(), DurabilityError> {
        let invalid = || DurabilityError::Protocol {
            offset: 0, reason: "historical raw occurrence lineage requires complete committed Carrier authority",
        };
        let mut context = pinned.root().revision.semantic_context();
        let mut observed_removed = Vec::new_in(cfmd_allocator::HistoryScratchAllocation);
        let mut observed_inserted = Vec::new_in(cfmd_allocator::HistoryScratchAllocation);
        for record in records {
            if record.validate_identity().is_err() {
                return Err(invalid());
            }
            if let kernel_durability::DurableTransactionIntent::SchemaMigration { program, .. } = &record.intent {
                if !allow_passthrough
                    || !matches!(record.change, kernel_durability::DurableRevisionChange::SchemaMigration)
                    || program.target() != context
                { return Err(invalid()); }
                let epoch = pinned.root().historical.retained_schema_epochs
                    .get(&record.source_revision).ok_or_else(invalid)?;
                if epoch.source_revision != record.source_revision
                    || epoch.target_revision != record.target_revision
                    || epoch.effect_id != record.id.0
                    || epoch.program != *program
                { return Err(invalid()); }
                let transport = program.verify(&epoch.source_context, registry)
                    .map_err(|_| invalid())?;
                if !matches!(transport.relation_slice(relation),
                    Some(kernel_transport::MigrationRelationSlice::Passthrough { relation: same })
                        if same == relation)
                { return Err(invalid()); }
                visit(record, None)?;
                context = epoch.source_context.as_ref();
                continue;
            }
            let effect = match &record.change {
                kernel_durability::DurableRevisionChange::RelationData {
                    semantic_revision, carrier_effect: Some(effect), ..
                } | kernel_durability::DurableRevisionChange::MixedRevision {
                    semantic_revision, carrier_effect: Some(effect), ..
                } if *semantic_revision == context.revision() => Some(effect),
                kernel_durability::DurableRevisionChange::MixedRevision {
                    semantic_revision, relation_mutations, carrier_effect: None, ..
                } if *semantic_revision == context.revision()
                    && relation_mutations.is_empty()
                    && matches!(&record.intent,
                        kernel_durability::DurableTransactionIntent::MixedRevision {
                            relation_mutations, ..
                        } if relation_mutations.is_empty()) => {
                    None
                }
                _ => return Err(invalid()),
            };
            if effect.is_some_and(|effect| effect.source_revision() != record.source_revision
                || effect.target_revision() != record.target_revision)
            {
                return Err(invalid());
            }
            let authorized = match &record.intent {
                kernel_durability::DurableTransactionIntent::RelationData {
                    relation_mutations, ..
                } | kernel_durability::DurableTransactionIntent::MixedRevision {
                    relation_mutations, ..
                } => relation_mutations,
                _ => return Err(invalid()),
            };
            let mut matching = authorized.iter().filter(|mutation| mutation.relation == relation);
            let expected = matching.next();
            if matching.next().is_some() { return Err(invalid()); }
            let expected_removed = expected.map_or(&[][..], |mutation| mutation.removed.as_slice());
            let expected_inserted = expected.map_or(&[][..], |mutation| mutation.inserted.as_slice());
            observed_removed.clear();
            observed_inserted.clear();
            for mutation in effect.map_or(&[][..], |effect| effect.mutations()) {
                if mutation.owner() != kernel_model::CarrierOwner::Relation(relation) {
                    continue;
                }
                match mutation {
                    kernel_semantics::CarrierMutation::Create { new } => {
                        observed_inserted.push(new.relation_row().ok_or_else(invalid)?);
                    }
                    kernel_semantics::CarrierMutation::Delete { old, .. } => {
                        observed_removed.push(old.relation_row().ok_or_else(invalid)?);
                    }
                    kernel_semantics::CarrierMutation::Update { old, new, .. } => {
                        observed_removed.push(old.relation_row().ok_or_else(invalid)?);
                        observed_inserted.push(new.relation_row().ok_or_else(invalid)?);
                    }
                }
            }
            fn raw_mass_eq1076(expected: &[Vec<kernel_model::Value>], observed: &[&Vec<kernel_model::Value>]) -> bool {
                if expected.len() != observed.len() { return false; }
                if expected.iter().eq(observed.iter().copied()) { return true; }
                if expected.len() <= 4 {
                    let mut consumed = 0_u8;
                    for row in observed {
                        let Some(index) = expected.iter().enumerate().position(|(i, candidate)|
                            consumed & (1 << i) == 0 && candidate == *row) else { return false; };
                        consumed |= 1 << index;
                    }
                    return true;
                }
                let mut counts = std::collections::HashMap::with_capacity(expected.len());
                for row in expected { *counts.entry(row).or_insert(0_usize) += 1; }
                for row in observed {
                    let Some(count) = counts.get_mut(row) else { return false; };
                    if *count == 0 { return false; }
                    *count -= 1;
                }
                true
            }
            // The canonical client intent may name a Γ-equivalent alias of
            // the stored representative. Carrier owns the actual raw preimage.
            let definition = context.schema.relation(relation).ok_or_else(invalid)?;
            let equivalences = match &definition.semantics {
                kernel_schema::RelationSemantics::Set { column_equivalences }
                | kernel_schema::RelationSemantics::Bag { column_equivalences } => column_equivalences,
            };
            if !kernel_query::canonical_row_mass_eq1076(expected_removed, &observed_removed,
                equivalences, context, registry).map_err(|_| invalid())?
                || !raw_mass_eq1076(expected_inserted, &observed_inserted)
            {
                return Err(invalid());
            }
            visit(record, effect)?;
        }
        Ok(())
    }

    fn certify_recovered_relation_frame1154(
        formation: RevisionId,
        head: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
        lineage: &CheckpointCarrierOrigins382,
        mutations: &[RevisionRelationMutation<'_>],
        history: &[Arc<DurableRevisionEffectRecord>],
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<AdmissionCost1098, DurableRuntimeCommitError> {
        let _phase = cfmd_allocator::AllocationPhase::start("cont1154_recovered_relation_frame");
        let unavailable = || DurableRuntimeCommitError::SchemaAwareTransitionUnavailable { revision: formation };
        let context = head.source_semantic_context460();
        if formation >= head.revision_id() || history.is_empty()
            || !head.root().historical.contains_revision(formation)
            || !migration_suffix_budget1090(history, mutations.len()).map_err(DurableRuntimeCommitError::PrepareDurability)?
        { return Err(unavailable()); }
        let mut cursor = head.revision_id();
        let mut cost = AdmissionCost1098::default();
        for record in history {
            if record.target_revision != cursor || record.source_revision.raw().checked_add(1) != Some(cursor.raw())
                || !matches!(&record.change, kernel_durability::DurableRevisionChange::RelationData {
                    semantic_revision, carrier_effect: Some(effect), relation_mutations, .. }
                    if *semantic_revision == context.revision()
                        && relation_mutations.iter().all(|m| m.object_field_writes.is_empty())
                        && effect.mutations().iter().all(|m| matches!(m.owner(), kernel_model::CarrierOwner::Relation(_))))
                || !matches!(&record.intent, kernel_durability::DurableTransactionIntent::RelationData { relation_mutations, .. }
                    if relation_mutations.iter().all(|m| m.object_field_writes.is_empty()))
            { return Err(unavailable()); }
            let charge = migration_record_cost1098(record, mutations.len())
                .map_err(DurableRuntimeCommitError::PrepareDurability)?.ok_or_else(unavailable)?;
            cost.coordinates = cost.coordinates.saturating_add(charge.coordinates);
            cost.bytes = cost.bytes.saturating_add(charge.bytes.saturating_mul(mutations.len() as u64));
            cost.work = cost.work.saturating_add(charge.work.saturating_add(usize::try_from(charge.bytes).unwrap_or(usize::MAX).saturating_mul(mutations.len())));
            cursor = record.source_revision;
        }
        if cursor != formation { return Err(unavailable()); }
        for mutation in mutations {
            let relation = mutation.relation;
            let def = context.schema.relation(relation).ok_or_else(unavailable)?;
            let kernel_schema::RelationSemantics::Bag { column_equivalences } = &def.semantics else { return Err(unavailable()); };
            if context.schema.object(relation).is_some() || context.schema.owned_relationship(relation).is_some()
                || !def.columns.iter().all(|ty| matches!(ty, kernel_schema::TypeExpr::Scalar(
                    kernel_schema::ScalarType::I64 | kernel_schema::ScalarType::Bool | kernel_schema::ScalarType::Unit
                    | kernel_schema::ScalarType::F64 | kernel_schema::ScalarType::Text)))
            { return Err(unavailable()); }
            let historical = head.root().historical.support_at(formation, relation).ok_or_else(unavailable)?;
            if historical.semantic_context() != context { return Err(unavailable()); }
            historical.validate_exact_delta(mutation.delta, registry).map_err(|_| unavailable())?;
            let mut touched = Vec::new_in(cfmd_allocator::HistoryScratchAllocation);
            for row in mutation.delta.removed.iter().chain(mutation.delta.inserted.iter()) {
                for value in row {
                    let bytes = kernel_durability::checkpoint_value_encoded_len(value)
                        .map_err(DurabilityError::Encode).map_err(DurableRuntimeCommitError::PrepareDurability)?;
                    cost.bytes = cost.bytes.saturating_add(bytes as u64);
                    cost.work = cost.work.saturating_add(bytes).saturating_add(
                        kernel_semantics::semantic_value_work_estimate(value).total_units().saturating_mul(3));
                    cost.coordinates = cost.coordinates.saturating_add(1);
                }
                let key = kernel_query::canonical_row_key(row, column_equivalences, context, registry).map_err(|_| unavailable())?;
                touched.push((key, row));
            }
            touched.sort_unstable_by(|a, b| a.0.cmp(&b.0));
            touched.dedup_by(|a, b| a.0 == b.0);
            let b1 = head.source_relation_b1_witness475(relation).ok_or_else(unavailable)?;
            let root = head.root().physical.relation(relation).ok_or_else(unavailable)?;
            for (_, row) in &touched {
                let historical_mass = historical.gamma_class_mass1154(row).map_err(|_| unavailable())?;
                let mut current_mass = 0usize;
                for handle in b1.live_gamma_class_handles(row).map_err(|_| unavailable())? {
                    current_mass = current_mass.checked_add(1).ok_or_else(unavailable)?;
                    let raw = root.row(handle).ok_or_else(unavailable)?;
                    if !lineage.origin(relation, handle).is_some_and(|birth| birth <= formation)
                        || !b1.certifies_physical_row_for_handle(handle, &raw).map_err(|_| unavailable())?
                    { return Err(unavailable()); }
                    cost.coordinates = cost.coordinates.saturating_add(1);
                    for value in &raw {
                        let bytes = kernel_durability::checkpoint_value_encoded_len(value)
                            .map_err(DurabilityError::Encode).map_err(DurableRuntimeCommitError::PrepareDurability)?;
                        cost.bytes = cost.bytes.saturating_add(bytes as u64);
                        cost.work = cost.work.saturating_add(bytes).saturating_add(kernel_semantics::semantic_value_work_estimate(value).total_units());
                    }
                }
                if current_mass != historical_mass { return Err(unavailable()); }
            }
            let invalid = || DurabilityError::Protocol { offset: 0, reason: "recovered formation touched class changed in retained history" };
            Self::visit_retained_carrier_effects1154(registry, head, relation, history, false, |_, effect| {
                for change in effect.ok_or_else(invalid)?.mutations() {
                    if change.owner() != kernel_model::CarrierOwner::Relation(relation) { continue; }
                    let (old, new) = match change {
                        kernel_semantics::CarrierMutation::Create { new } => (None, Some(new)),
                        kernel_semantics::CarrierMutation::Delete { old, .. } => (Some(old), None),
                        kernel_semantics::CarrierMutation::Update { old, new, .. } => (Some(old), Some(new)),
                    };
                    for atom in old.into_iter().chain(new) {
                        let row = atom.relation_row().ok_or_else(invalid)?;
                        let key = kernel_query::canonical_row_key(row, column_equivalences, context, registry).map_err(|_| invalid())?;
                        if touched.binary_search_by(|(candidate, _)| candidate.cmp(&key)).is_ok() { return Err(invalid()); }
                    }
                }
                Ok(())
            }).map_err(|_| unavailable())?;
        }
        Ok(cost)
    }

    /// Certifies retained B1 logical order using its source-issued monotone
    /// creation slots and the existing exact Carrier revision chain.
    /// Physical rebinds and missing transitions remain fail-closed.
    pub fn source_retained_carrier_order715(
        &self,
        relation: kernel_types::SemanticId,
        oldest: RevisionId,
    ) -> Result<kernel_query::SourceCarrierOrder715, DurabilityError> {
        let invalid = || DurabilityError::Protocol {
            offset: 0,
            reason: "historical B1 order requires monotone retained occurrence authority",
        };
        let lineage = self.source_retained_carrier_lineage714(relation, oldest)?;
        let head = self.source_head_occurrence_values713(
            &std::collections::BTreeSet::from([relation]),
        )?;
        kernel_query::SourceCarrierOrder715::certify(
            head.get(&relation).ok_or_else(invalid)?, lineage,
        ).ok_or_else(invalid)
    }

    /// Exact B1 order across preserved-handle Passthrough schema transitions.
    /// The existing migration commit/cold-admission contract enforces physical
    /// identity; the historical issuer checks its causal receipt and transport.
    pub fn source_retained_carrier_order716(
        &self,
        relation: kernel_types::SemanticId,
        oldest: RevisionId,
    ) -> Result<kernel_query::SourceCarrierOrder715, DurabilityError> {
        let invalid = || DurabilityError::Protocol {
            offset: 0, reason: "schema-aware historical B1 order lacks verified passthrough authority",
        };
        let lineage = self.source_retained_carrier_lineage716(relation, oldest)?;
        let head = self.source_head_occurrence_values713(
            &std::collections::BTreeSet::from([relation]),
        )?;
        kernel_query::SourceCarrierOrder715::certify(
            head.get(&relation).ok_or_else(invalid)?, lineage,
        ).ok_or_else(invalid)
    }

    #[cfg(test)]
    pub(crate) fn cont706_replay_mixed_operator_history(
        &self,
        queries: &[kernel_query::RelExpr],
        initial: RevisionId,
        boundary: RevisionId,
        anchored_epoch: Option<RevisionId>,
    ) -> Result<(RevisionId, [u8; 32], u64), DurabilityError> {
        let store = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        let pinned = self.cell.snapshot().map_err(|_| DurabilityError::Poisoned)?;
        if store.requires_recovery() || store.durable_head() != pinned.revision_id() {
            return Err(DurabilityError::Poisoned);
        }
        if let Some(epoch) = anchored_epoch {
            let retained = pinned.root().historical.retained_schema_epochs.get(&epoch)
                .ok_or(DurabilityError::Poisoned)?;
            if retained.source_revision != boundary {
                return Err(DurabilityError::Poisoned);
            }
            retained.index.replay_count_exact_sum_history706(
                queries, initial, boundary, store.semantic_registry(),
            )
        } else {
            pinned.root().historical.replay_count_exact_sum_history706(
                queries, initial, boundary, store.semantic_registry(),
            )
        }
    }

    #[cfg(test)]
    pub(crate) fn cont691_certify_cold_observations(&self) -> Result<(), DurabilityError> {
        let mut store = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        let pinned = self.cell.snapshot().map_err(|_| DurabilityError::Poisoned)?;
        let registry = store.semantic_registry().clone();
        certify_cold_retained_relation_sources686(
            &mut store, &registry, Some(&pinned.root().historical),
        )
    }

    #[cfg(test)]
    pub(crate) fn cont686_certify_cold_retained_sources(&self) -> Result<(), DurabilityError> {
        let mut store = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        let registry = store.semantic_registry().clone();
        certify_cold_retained_relation_sources686(&mut store, &registry, None)
    }

    /// Pin one native root and expose the same original Plan/Γ/B1 issuer to
    /// both published-material and first-publication-manifest verification.
    fn with_native_published_issuer833<T>(
        &self,
        inspect: impl FnOnce(
            &mut kernel_durability::DurableRevisionStore,
            &IssuedHeadLineage458,
        ) -> Result<Option<T>, DurabilityError>,
    ) -> Result<Option<T>, DurabilityError> {
        let mut store = self
            .durability
            .lock()
            .map_err(|_| DurabilityError::Poisoned)?;
        let births = self
            .rowless_births
            .lock()
            .map_err(|_| DurabilityError::Poisoned)?;
        let snapshot = self
            .cell
            .snapshot()
            .map_err(|_| DurabilityError::Protocol {
                offset: 0,
                reason: "native source projection cannot pin current Physical authority",
            })?;
        if store.requires_recovery()
            || store.durable_head() != snapshot.revision_id()
            || store.checkpoint_revision().is_ok()
        {
            return Ok(None);
        }
        let head = snapshot.rowless_revision();
        let root = Arc::clone(&snapshot.physical);
        let Some(origins) = births.as_ref() else {
            return Ok(None);
        };
        let certified =
            origins
                .rebase_head458(Arc::clone(&root))
                .map_err(|_| DurabilityError::Protocol {
                    offset: 0,
                    reason: "native source projection cannot reissue Carrier birth lineage",
                })?;
        let cores = root
            .durable_artifact_cores176()
            .map_err(|_| DurabilityError::Protocol {
                offset: 0,
                reason: "native source projection cannot issue Physical artifact owners",
            })?;
        let issuer = IssuedHeadLineage458 {
            rows: IssuedPhysicalCheckpoint372 {
                root,
                semantic_context: head.semantic_context().clone(),
            },
            births: certified,
            artifact_cores: cores,
            original_verified_cut587: None,
        };
        inspect(&mut store, &issuer)
    }

    /// Re-issues the exact current native root's published checkpoint material.
    pub fn replication_native_published_source_material832(
        &self,
    ) -> Result<Option<kernel_durability::ReplicationPublishedSourceMaterial830>, DurabilityError>
    {
        self.with_native_published_issuer833(|store, issuer| {
            store.replication_native_published_source_material832(issuer)
        })
    }

    /// Verifies the manifest-born immutable root using the very same pinned
    /// original Plan/Γ/Physical issuer. This is a local first-publication root,
    /// not a foreign-source signature or a remote-fsync installation proof.
    pub fn replication_native_generation_issue833(
        &self,
    ) -> Result<Option<kernel_durability::ReplicationOriginalGenerationIssue833>, DurabilityError>
    {
        self.with_native_published_issuer833(|store, issuer| {
            store.replication_native_generation_issue833(issuer)
        })
    }

    /// Builds the original native generation's typed origin-issuance message,
    /// to be signed by the authorized origin before authenticated admission.
    /// Never fabricates a source for an uncheckpointed or unissued generation.
    pub fn replication_native_source_issue834(
        &self,
        origin: kernel_durability::ReplicaId,
        branch: kernel_durability::ReplicationBranchId,
    ) -> Result<Option<kernel_durability::ReplicationSourceIssue834>, DurabilityError> {
        self.with_native_published_issuer833(|store, issuer| {
            store.replication_native_source_issue834(issuer, origin, branch)
        })
    }

    /// Signs the original native generation outside every Plan/Γ/Physical and
    /// durability lock. The journal admission reissues its complete immutable
    /// source commitment and peer-auth policy under the original authority.
    /// A concurrent checkpoint or membership/key rotation fails closed.
    pub fn replication_issue_and_admit_native_source847(
        &self,
        trust: &kernel_auth::TrustRootSet,
        origin: kernel_durability::ReplicaId,
        branch: kernel_durability::ReplicationBranchId,
        sign: impl FnOnce(&[u8]) -> [u8; 64],
    ) -> Result<Option<kernel_durability::ReplicationSourceIssue834>, DurabilityError> {
        let prepared = self.with_native_published_issuer833(|store, issuer| {
            let Some(issue) = store.replication_native_source_issue834(issuer, origin, branch)?
            else { return Ok(None) };
            let Some(policy) = store.replication_peer_auth_policy().cloned()
            else { return Ok(None) };
            if policy.trust_epoch != trust.epoch() { return Ok(None); }
            let Some(&signer) = policy.peer_keys.get(&origin)
            else { return Ok(None) };
            let evidence = kernel_durability::ReplicationPeerEvidence::SourceIssue(issue);
            let message = kernel_durability::replication_peer_evidence_signing_message(
                policy.cluster, policy.trust_epoch, signer, &evidence,
            )?;
            Ok(Some((issue, policy, signer, message)))
        })?;
        let Some((issue, policy, signer, message)) = prepared else {
            return Ok(None);
        };

        let signature = sign(&message);
        if trust.verify_message(signer, &message, &signature).is_err() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "native first-issue signer does not match original trust policy",
            });
        }

        self.with_native_published_issuer833(|store, issuer| {
            if store.replication_peer_auth_policy() != Some(&policy)
                || store.replication_native_source_issue834(issuer, origin, branch)? != Some(issue)
            {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "native first-issue generation or trust policy changed while signing",
                });
            }
            let signed = kernel_durability::SignedReplicationPeerEvidence {
                trust_epoch: policy.trust_epoch,
                signer,
                evidence: kernel_durability::ReplicationPeerEvidence::SourceIssue(issue),
                signature,
            };
            store.durably_issue_native_source_birth859(issuer, trust, signed)?;
            if !store.replication_verified_source_issue834(trust, &issue)
                || store.replication_peer_auth_policy() != Some(&policy)
                || store.replication_native_source_issue834(issuer, origin, branch)? != Some(issue)
            {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "native first-issue changed during original journal admission",
                });
            }
            Ok(Some(issue))
        })
    }

    /// Bind an original journal-born signed source to the very same pinned
    /// native issuer and immutable lease, retaining every inverse/WAL owner.
    pub fn replication_original_source_owner_closure917(
        &self,
        trust: &kernel_auth::TrustRootSet,
        issue: &kernel_durability::ReplicationSourceIssue834,
    ) -> Result<Option<kernel_durability::OriginalSourceOwnerClosure916>, DurabilityError> {
        self.with_native_published_issuer833(|store, issuer| {
            store.original_source_owner_closure_signed_native917(issuer, trust, issue)
        })
    }

    /// Durably prepare an original source-qualified retirement without releasing
    /// any historical, remote, physical, inverse or anti-rejoin owner.
    pub fn replication_prepare_original_source_retirement968(
        &self,
        trust: &kernel_auth::TrustRootSet,
        issue: &kernel_durability::ReplicationSourceIssue834,
    ) -> Result<Option<bool>, DurabilityError> {
        self.with_native_published_issuer833(|store, issuer| {
            store.durably_prepare_original_source_retirement968(issuer, trust, issue).map(Some)
        })
    }

    pub fn replication_original_source_retirement_prepared968(
        &self,
        issue: &kernel_durability::ReplicationSourceIssue834,
    ) -> Result<Option<bool>, DurabilityError> {
        self.with_native_published_issuer833(|store, _| {
            Ok(Some(store.original_source_retirement_prepared968(issue)))
        })
    }

    pub fn replication_capture_original_source_owner_roster969(
        &self,
        trust: &kernel_auth::TrustRootSet,
        issue: &kernel_durability::ReplicationSourceIssue834,
    ) -> Result<Option<bool>, DurabilityError> {
        self.with_native_published_issuer833(|store, issuer| {
            store.durably_capture_original_source_owner_roster969(issuer, trust, issue).map(Some)
        })
    }

    pub fn replication_original_source_owner_roster969(
        &self,
        issue: &kernel_durability::ReplicationSourceIssue834,
    ) -> Result<Option<(kernel_durability::OriginalSourceOwnerRoster969, bool)>, DurabilityError> {
        self.with_native_published_issuer833(|store, _| {
            Ok(store.original_source_owner_roster969(issue))
        })
    }

    /// Relocate source-issued historical inverse owners into a separately
    /// installed, signed and cold-opened native receiver without a second WAL.
    /// An exact map is not an erasure or rejoin permit.
    pub fn replication_original_historical_inverse_replacement918(
        &self,
        trust: &kernel_auth::TrustRootSet,
        issue: &kernel_durability::ReplicationSourceIssue834,
        receiver: &mut kernel_durability::DurableRevisionStore,
        installer: kernel_durability::ReplicaId,
        retention_floor: kernel_types::RevisionId,
    ) -> Result<Option<kernel_durability::OriginalHistoricalInverseReplacement918>, DurabilityError> {
        self.with_native_published_issuer833(|store, issuer| {
            store.original_historical_inverse_replacement918(
                issuer, trust, issue, receiver, installer, retention_floor,
            )
        })
    }

    /// The source original native-birth witness and full historical material
    /// must match this receiver immediately before the receiver writes durable
    /// material-transfer edges into its existing replication journal. This is
    /// not a WAL unlink permit or an off-host monotone rejoin certificate.
    pub fn replication_record_native_historical_replacements922(
        &self,
        trust: &kernel_auth::TrustRootSet,
        issue: &kernel_durability::ReplicationSourceIssue834,
        receiver: &mut kernel_durability::DurableRevisionStore,
        installer: kernel_durability::ReplicaId,
        retention_floor: kernel_types::RevisionId,
    ) -> Result<Option<usize>, DurabilityError> {
        self.with_native_published_issuer833(|store, issuer| {
            let Some(matched) = store.original_historical_inverse_replacement918(
                issuer, trust, issue, receiver, installer, retention_floor,
            )? else { return Ok(None); };
            receiver.durably_record_historical_owner_replacements922(trust, &matched)
                .map(Some)
        })
    }

    /// Admit a receiver-signed historical transfer ACK only while this source's
    /// exact original native Plan/Γ/Physical cut is pinned. The source authority
    /// records a *retained owner*; no physical WAL retirement follows.
    #[cfg(test)]
    pub fn replication_accept_native_historical_ack923(
        &self,
        trust: &kernel_auth::TrustRootSet,
        signed: kernel_durability::SignedReplicationPeerEvidence,
    ) -> Result<Option<()>, DurabilityError> {
        let kernel_durability::ReplicationPeerEvidence::HistoricalOwnerAck923(ack) = signed.evidence else {
            return Err(DurabilityError::Protocol {
                offset: 0, reason: "signed native historical ACK evidence type mismatch",
            });
        };
        self.with_native_published_issuer833(|store, issuer| {
            if store.original_source_owner_closure_signed_native917(
                issuer, trust, &ack.source,
            )?.is_none() {
                return Ok(None);
            }
            store.durably_accept_source_historical_ack923(trust, signed)?;
            Ok(Some(()))
        })
    }

    /// Strict Historical ACK retains the exact original native source and
    /// Carrier projection in the independent lane and atomic local effect.
    pub(crate) fn replication_commit_native_historical_ack1025(&self,trust:&kernel_auth::TrustRootSet,
        signed:&kernel_durability::SignedReplicationTransportFrame,client:&kernel_durability::TcpTransportSequenceClient1014,
        receiver:&ed25519_dalek::SigningKey)->Result<(),DurabilityError>{
        self.with_native_published_issuer833(|store,issuer|{
            store.durably_commit_native_historical_ack1025(issuer,trust,signed,client,receiver)?;
            Ok(Some(()))
        })?.ok_or(DurabilityError::Protocol {offset:0,reason:"historical ACK requires pinned original native issuer"})
    }

    pub(crate) fn replication_recover_native_historical_ack1025(&self,trust:&kernel_auth::TrustRootSet,
        signed:&kernel_durability::SignedReplicationTransportFrame,client:&kernel_durability::TcpTransportSequenceClient1014,
        receiver:&ed25519_dalek::SigningKey)->Result<(),DurabilityError>{
        self.with_native_published_issuer833(|store,issuer|{
            store.recover_native_historical_ack1025(issuer,trust,signed,client,receiver)?;
            Ok(Some(()))
        })?.ok_or(DurabilityError::Protocol {offset:0,reason:"historical ACK requires pinned original native issuer"})
    }

    /// Export the original signed generation while its native Rowless issuer
    /// remains pinned. The store's exclusive owner is never opened again.
    #[cfg(test)]
    pub fn replication_write_native_generation_wire914<W: std::io::Write>(
        &self,
        source: &kernel_durability::ReplicationSourceIssue834,
        reader: &kernel_durability::SignedReplicationPeerEvidence,
        wsfr: kernel_durability::WsfrSourceExportSession985,
        writer: &mut W,
    ) -> Result<(), DurabilityError> {
        wsfr.verify_original_issue(source)?;
        self.with_native_published_issuer833(|store, issuer| {
            store.write_foreign_checkpoint_wire_native_lease914(issuer, source, reader, wsfr, writer)?;
            Ok(Some(()))
        })?.ok_or(DurabilityError::Protocol {
            offset: 0,
            reason: "no current source generation may be exported without native issuer",
        })
    }

    pub(crate) fn replication_write_native_generation_wire_held1026<W: std::io::Write>(
        &self, source: &kernel_durability::ReplicationSourceIssue834,
        reader: &kernel_durability::SignedReplicationPeerEvidence,
        wsfr: kernel_durability::WsfrSourceExportSession985,
        custody: &kernel_durability::SourceCustody1011,
        writer: &mut W,
    ) -> Result<(), DurabilityError> {
        self.with_native_published_issuer833(|store, issuer| {
            store.write_foreign_checkpoint_wire_held1026(issuer, source, reader, wsfr, custody, writer)?;
            Ok(Some(()))
        })?.ok_or(DurabilityError::Protocol { offset: 0, reason: "source custody requires current native issuer" })
    }

    /// Original authority's historical first-party issuance witness for a signed source.
    /// A peer-imported SourceIssue cannot by itself satisfy this predicate.
    pub fn replication_native_source_birth_witness859(
        &self,
        signed: &kernel_durability::SignedReplicationPeerEvidence,
    ) -> Result<bool, DurabilityError> {
        let store = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        Ok(!store.requires_recovery() && store.replication_native_source_birth_witness859(signed))
    }

    /// Verifies an already admitted original signed source in this runtime's
    /// replayed replication journal. This does not reissue a historical root
    /// after the original checkpoint has been superseded, or permit remote cut.
    pub fn replication_signed_source_issue_admitted856(
        &self,
        trust: &kernel_auth::TrustRootSet,
        issue: &kernel_durability::ReplicationSourceIssue834,
    ) -> Result<bool, DurabilityError> {
        let store = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        Ok(!store.requires_recovery()
            && store.replication_verified_source_issue834(trust, issue))
    }

    /// Uses the installer's pinned native Physical source and original durable
    /// store to derive an installation transition, never a caller-provided root.
    pub fn replication_native_installed_source835(
        &self,
        trust: &kernel_auth::TrustRootSet,
        source: &kernel_durability::ReplicationSourceIssue834,
        installer: kernel_durability::ReplicaId,
        retention_floor: kernel_types::RevisionId,
    ) -> Result<Option<kernel_durability::ReplicationInstalledSource835>, DurabilityError> {
        self.with_native_published_issuer833(|store, issuer| {
            store.replication_native_installed_source835(
                issuer, trust, source, installer, retention_floor
            )
        })
    }

    /// Bind the source-owned Carrier history to the exact B1 occurrence
    /// multiplicities of identity-preserving Bag Scan and direct Bag Union.
    /// Carrier mutation ordinals and 415 materialization ordinals stay distinct.
    fn require_archived_rowlocal_bag_identity_history879(
        read_archive: impl FnOnce()->Result<kernel_durability::HistoricalEpochMaterial,DurabilityError>,
        snapshot: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
        physical: &kernel_durability::DurablePhysicalCheckpointImage,
        causal: Option<&kernel_durability::DurableCausalCheckpoint416>,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(), DurabilityError> {
        let invalid = || DurabilityError::Protocol {
            offset: 0,
            reason: "row-local Bag checkpoint lacks exact original Carrier occurrence history",
        };
        let mut bag_views = Vec::new();
        for spec in snapshot.root().durable_materialization_specs() {
            let sources = row_preserving_source881(&spec.query)
                .map(|relation| vec![relation]).or_else(|| match &spec.query {
                    RelExpr::Union { left, right } => match (left.as_ref(), right.as_ref()) {
                        (RelExpr::Scan(left), RelExpr::Scan(right)) => Some(vec![*left, *right]),
                        _ => None,
                    },
                    _ => None,
                });
            if let Some(sources) = sources {
                let ty = spec.query.typecheck(
                    snapshot.root().revision.semantic_context(), registry,
                ).map_err(|_| invalid())?;
                if matches!(ty.semantics, kernel_schema::RelationSemantics::Bag { .. }) {
                    bag_views.push((spec.id, spec.query, ty, sources));
                }
            }
        }
        if bag_views.is_empty() { return Ok(()); }
        let archive=read_archive()?;
        if archive.recovery_scan().durable_revision() < physical.revision {
            return Err(invalid());
        }
        let prefix = archive.recovery_scan()
            .committed_prefix_through721(physical.revision).ok_or_else(invalid)?;
        let last = prefix.committed().last().ok_or_else(invalid)?;
        let affected = last.descriptor.physical_transition.as_ref()
            .ok_or_else(invalid)?.row_local_preimages718.iter()
            .map(|w| w.target_relation).collect::<BTreeSet<_>>();
        let relevant = bag_views.iter().filter(|(_, _, _, sources)|
            sources.iter().any(|relation| affected.contains(relation))
        ).collect::<Vec<_>>();
        if relevant.is_empty() { return Ok(()); }
        let history = crate::runtime_impl::transport_bag_from_original_recovery877(
            &archive, physical.revision,
        ).map_err(|_| invalid())?;
        let issued = causal.ok_or_else(invalid)?;
        let domain = kernel_durability::DurableCausalCheckpoint416::domain416(physical);
        for (id, query, ty, sources) in relevant {
            let encoded = issued.images.iter().find(|entry| entry.materialization == *id)
                .ok_or_else(invalid)?;
            let decoded = CausalOrderCheckpointImage415::decode415(
                &encoded.bytes, query, ty,
            ).map_err(|_| invalid())?;
            if decoded.materialization_id != *id
                || decoded.checkpoint_revision != physical.revision
                || decoded.domain_token != domain
            { return Err(invalid()); }
            let mut physical_sources = Vec::new();
            for relation in sources {
                let live = snapshot.root().physical.relation(*relation)
                    .ok_or_else(invalid)?;
                let mut handles = Vec::new();
                for handle in live.occurrence().occurrence_handles_in_logical_order() {
                    let row = live.row(handle).ok_or_else(invalid)?;
                    let keep = if row_preserving_source881(query).is_some() {
                        row_preserving_matches881(query, &row,
                            snapshot.root().revision.semantic_context(), registry,
                        ).map_err(|_| invalid())?
                    } else { true };
                    if keep { handles.push(handle); }
                }
                physical_sources.push((*relation, handles));
            }
            if decoded.events.iter().any(|event|
                event.source_revision != physical.revision || event.historical_row.is_some()
            ) { return Err(invalid()); }
            let output = decoded.events.iter().map(|event|
                (event.relation, event.handle)
            ).collect::<Vec<_>>();
            if !bag_identity_cover879(
                &physical_sources, &output, matches!(query, RelExpr::Scan(_)),
            ) { return Err(invalid()); }
            for event in history.iter().filter(|event|
                sources.contains(&event.target_relation)
            ) {
                if let Some(handle) = event.target_handle {
                    if snapshot.root().physical.relation(event.target_relation)
                        .and_then(|live| live.row(handle)).is_none()
                    { return Err(invalid()); }
                }
            }
        }
        Ok(())
    }

    /// Current-head checkpoint with an exact sparse Carrier metadata issuer.
    /// Publication uses the existing WAL/metadata/manifest protocol; no full
    /// semantic Revision is materialized or retained at this boundary.
    pub fn checkpoint_rowless458(
        &self,
    ) -> Result<kernel_durability::DurableGenerationReceipt, DurableRuntimeCheckpointError> {
        self.checkpoint_rowless_inner697(false, None, #[cfg(test)] None, #[cfg(test)] false, #[cfg(test)] None, #[cfg(test)] false).map(|result| result.expect("ordinary checkpoint always rotates"))
    }

    #[cfg(test)]
    pub(crate) fn test_checkpoint_rowless_crash697(
        &self,
        point: u8,
        marker: &std::path::Path,
    ) -> Result<kernel_durability::DurableGenerationReceipt, DurableRuntimeCheckpointError> {
        self.checkpoint_rowless_inner697(false, None, Some((point, marker)), false, None, false)
            .map(|result| result.expect("ordinary crash checkpoint rotates on success"))
    }

    #[cfg(test)]
    pub(crate) fn test_release_causal_history_rowless_crash_h0002(
        &self, point: u8, marker: &std::path::Path,
    ) -> Result<Option<kernel_durability::DurableGenerationReceipt>, DurableRuntimeCheckpointError> {
        self.checkpoint_rowless_inner697(true, None, Some((point, marker)), false, None, false)
    }

    #[cfg(test)]
    pub(crate) fn test_checkpoint_rowlocal_archive_interleaved1417(&self,during:&mut dyn FnMut())
        ->Result<kernel_durability::DurableGenerationReceipt,DurableRuntimeCheckpointError>{
        self.checkpoint_rowless_inner697(false,None,None,false,Some(during),false)
            .map(|r|r.expect("ordinary checkpoint rotates on success"))
    }

    #[cfg(test)]
    pub(crate) fn test_checkpoint_full_archive_interleaved1435(&self,during:&mut dyn FnMut())
        ->Result<kernel_durability::DurableGenerationReceipt,DurableRuntimeCheckpointError>{
        self.checkpoint_rowless_inner697(false,None,None,false,Some(during),true)
            .map(|r|r.expect("ordinary checkpoint rotates on success"))
    }

    #[cfg(test)]
    pub(crate) fn test_checkpoint_after_detached_head_image1446(&self,during:&mut dyn FnMut())
        ->Result<kernel_durability::DurableGenerationReceipt,DurableRuntimeCheckpointError>{
        self.checkpoint_rowless_inner697(false,None,None,true,Some(during),true)
            .map(|r|r.expect("ordinary checkpoint rotates on success"))
    }

    pub fn release_causal_history_rowless938(
        &self,
    ) -> Result<Option<kernel_durability::DurableGenerationReceipt>, DurableRuntimeCheckpointError> {
        self.checkpoint_rowless_inner697(true, None, #[cfg(test)] None, #[cfg(test)] false, #[cfg(test)] None, #[cfg(test)] false)
    }

    #[cfg(test)]
    pub(crate) fn test_release_causal_history_replayed_h0004(
        &self,
    ) -> Result<Option<kernel_durability::DurableGenerationReceipt>, DurableRuntimeCheckpointError> {
        self.checkpoint_rowless_inner697(true, None, None, true, None, false)
    }

    #[cfg(test)]
    pub(crate) fn test_release_causal_history_interleaved_h0005(&self, during_replay: &mut dyn FnMut())
        -> Result<Option<kernel_durability::DurableGenerationReceipt>, DurableRuntimeCheckpointError> {
        self.checkpoint_rowless_inner697(true, None, None, true, Some(during_replay), false)
    }

    #[cfg(test)]
    pub(crate) fn test_release_causal_history_after_stage_h0010(&self, after_stage: &mut dyn FnMut())
        -> Result<Option<kernel_durability::DurableGenerationReceipt>, DurableRuntimeCheckpointError> {
        self.checkpoint_rowless_inner697(true, None, None, true, Some(after_stage), true)
    }

    #[cfg(test)]
    pub(crate) fn test_seal_retry_h0008(&self, tx: ClientTransactionId)
        -> kernel_durability::DurableSatisfiedIntentSealOutcome {
        let mut store = self.durability.lock().unwrap();
        let semantic_revision = self.snapshot().unwrap().rowless_revision().semantic_context().revision();
        store.durably_seal_satisfied_client_intent(tx, kernel_durability::DurableClientIntent::RelationData {
            semantic_revision, relation_mutations: Vec::new().into(), guard_digest: None, retention805: None,
        }).unwrap()
    }

    /// Begin a proof-bearing streaming checkpoint directly at a newer native
    /// Physical head. The historical proof remains at its original revision.
    pub fn begin_replay_successor_stream_h0013(&self, chunk_size: usize)
        -> Result<kernel_durability::StreamingCheckpointProgress, DurabilityError> {
        let invalid = || DurabilityError::Protocol { offset: 0, reason: "cannot pin native replay successor stream" };
        let mut store = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        if self.strict_serving_authority1023.is_some() || store.requires_recovery() { return Err(invalid()); }
        let births = self.rowless_births.lock().map_err(|_| DurabilityError::Poisoned)?;
        let snapshot = self.cell.snapshot().map_err(|_| invalid())?;
        let head = snapshot.rowless_revision().clone();
        let root = Arc::clone(&snapshot.physical);
        let physical = kernel_durability::DurablePhysicalCheckpointImage {
            revision: head.id(), schema_revision: head.semantic_context().schema.revision,
            relations: root.durable_physical_images324().map_err(|_| invalid())?,
        };
        let issued_births = births.as_ref().ok_or_else(invalid)?.rebase_head458(Arc::clone(&root)).map_err(|_| invalid())?;
        let cores = root.durable_artifact_cores176().map_err(|_| invalid())?;
        let recipes = root.durable_physical_artifact_specs176();
        let source = Arc::new(IssuedHeadLineage458 {
            rows: IssuedPhysicalCheckpoint372 { root, semantic_context: head.semantic_context().clone() },
            births: issued_births, artifact_cores: cores.clone(), original_verified_cut587: None,
        });
        let causal = snapshot.durable_causal_checkpoint_source_issued461(&physical, &self.registry)
            .map_err(|_| invalid())?.ok_or_else(invalid)?;
        let result = store.begin_replay_successor_stream_h0013(head, source, physical, causal,
            recipes, cores, chunk_size, |archive, revision| {
                let replayed = replay_archived_native_head789(archive, revision).map_err(|_| invalid())?;
                replay_cut_result_h0005(&replayed, archive.semantic_registry()).map_err(|_| invalid())
            });
        if store.requires_recovery() { let _ = self.cell.force_recovery_required(); }
        result
    }

    pub fn write_replay_successor_stream_h0013(&self, max_chunks: usize)
        -> Result<kernel_durability::StreamingCheckpointProgress, DurabilityError> {
        self.durability.lock().map_err(|_| DurabilityError::Poisoned)?
            .write_streaming_checkpoint_chunks(max_chunks)
    }

    pub fn finalize_replay_successor_stream_h0013(&self)
        -> Result<kernel_durability::DurableGenerationReceipt, DurabilityError> {
        let mut store = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        let result = store.finalize_streaming_checkpoint();
        if store.requires_recovery() { let _ = self.cell.force_recovery_required(); }
        result
    }

    #[cfg(test)]
    pub(crate) fn test_advance_stream_epoch_h0013(&self) {
        self.durability.lock().unwrap().advance_idempotency_epoch(kernel_durability::IdempotencyEpoch::new(1)).unwrap();
    }

    #[cfg(test)]
    pub(crate) fn test_begin_replay_stream_h0005(&self) {
        let mut store = self.durability.lock().unwrap();
        let revision = store.current_persisted_material1047().unwrap().checkpoint().clone();
        store.begin_streaming_checkpoint_with_chunk_size(&revision, 256).unwrap();
    }

    #[cfg(test)]
    pub(crate) fn test_finish_replay_stream_h0005(&self, base: RevisionId) {
        let mut store = self.durability.lock().unwrap();
        assert!(store.write_streaming_checkpoint_chunks(usize::MAX).unwrap().ready_to_publish);
        assert_eq!(store.finalize_streaming_checkpoint().unwrap().base_revision, base);
    }

    fn checkpoint_rowless_inner697(
        &self,
        release_causal: bool,
        pin_edits1156: Option<NativePinCheckpoint1161<'_>>,
        #[cfg(test)] crash: Option<(u8, &std::path::Path)>,
        #[cfg(test)] force_independent_replay: bool,
        #[cfg(test)] mut during_replay: Option<&mut dyn FnMut()>,
        #[cfg(test)] after_stage_h0010: bool,
    ) -> Result<Option<kernel_durability::DurableGenerationReceipt>, DurableRuntimeCheckpointError> {
        // Declared before guards so every early error also releases both
        // guards before the last pinned history owners may be destroyed.
        let mut deferred_replay_cut_h0008 = None;
        let pinned_births1417;
        let pinned_births1435;
        let replay_cut1435;
        let anchors1435;
        let prepared_head1446;
        let mut historical_capsule661;
        let staged_historical_physical1466;
        let snapshot;
        let (image,successor_births,issued,causal,current_recipes);
        let issued_retirement1475;
        let mut retired_origins1475=None;
        let mut store = self.durability.lock().map_err(|_| {
            let _ = self.cell.force_recovery_required();
            DurableRuntimeCheckpointError::DurabilityUncertain(DurabilityError::Poisoned)
        })?;
        if release_causal {
            store.require_unreserved_causal_cut1089()
                .map_err(DurableRuntimeCheckpointError::Durability)?;
            if self.strict_serving_authority1023.is_some() {
                return Err(DurableRuntimeCheckpointError::Durability(DurabilityError::Protocol{
                    offset: 0, reason: "strict serving requires independent retention floor before causal release",
                }));
            }
            if let Some(directory) = store.directory().filter(|_| !store.is_single_file()) {
                // Until M5 supplies an independent retention floor, keep the
                // original committed transfer's native causal lineage intact.
                DurableRevisionStore::require_unmanaged_plan_open1022(directory)
                    .map_err(DurableRuntimeCheckpointError::Durability)?;
            }
        }
        let mut births = self.rowless_births.lock().map_err(|_| {
            DurableRuntimeCheckpointError::DurabilityUncertain(DurabilityError::Poisoned)
        })?;
        snapshot=self.cell.snapshot().map_err(DurableRuntimeCheckpointError::Runtime)?;
        let head=snapshot.rowless_revision().clone();
        let form_current_head1446=|issued_origins:&CheckpointCarrierOrigins382|->Result<_,DurableRuntimeCheckpointError>{
            let root = Arc::clone(&snapshot.physical);
            let image = kernel_durability::DurablePhysicalCheckpointImage {
                revision: head.id(),
                schema_revision: head.semantic_context().schema.revision,
                relations: root.durable_physical_images324()?,
            };
            let successor_births = issued_origins.rebase_head458(Arc::clone(&root))
                .map_err(|_| DurableRuntimeCheckpointError::Durability(
                    DurabilityError::Protocol {offset: 0,
                        reason: "current Physical/B1 head is not covered by Carrier lineage"}))?;
            let cores = root.durable_artifact_cores176()?;
            let issued = Arc::new(IssuedHeadLineage458 {
                rows: IssuedPhysicalCheckpoint372 { root, semantic_context: head.semantic_context().clone() },
                births: successor_births.clone(),
                artifact_cores: cores,
                original_verified_cut587: None,
            });
            // Issue *current* chronological output provenance from the pinned
            // materialization owner. If absent, the existing complete-coverage
            // admission rejects this cut rather than inventing Bag history.
            let causal = snapshot.durable_causal_checkpoint_source_issued461(&image, &self.registry)
                .map_err(DurableRuntimeCheckpointError::Runtime)?;
            let recipes=snapshot.physical.durable_physical_artifact_specs176();
            Ok((Arc::new(image),successor_births,issued,causal,recipes))
        };
        historical_capsule661 = if store.historical_epoch_anchors().is_empty() {
            prepared_head1446=None;
            staged_historical_physical1466=None;
            store.certify_native_historical_checkpoint_cut624()
                .map_err(DurableRuntimeCheckpointError::Durability)?;
            None
        } else {
            let source_registry686=store.semantic_registry().clone();
            replay_cut1435=store.pin_causal_history1239();
            anchors1435=store.historical_epoch_anchors().clone();
            pinned_births1435=births.as_ref().ok_or(DurableRuntimeCheckpointError::Runtime(
                PhysicalExecutionError::InvalidRevisionTransition))?.clone();
            let floor=store.causal_coverage_root();
            let head=store.durable_head();
            let stamp=|store:&DurableRevisionStore|(store.generation(),store.current_idempotency_epoch(),store.durable_head(),store.historical_proof_next_lsn1443());
            let exact_stamp=stamp(&store);
            let capsule_read1448=store.pin_native_historical_checkpoint1453()
                .map_err(DurableRuntimeCheckpointError::Durability)?;
            let reserve_physical1466=if !release_causal&&pin_edits1156.is_none(){
                store.reserve_historical_directory_checkpoint1466().map_err(DurableRuntimeCheckpointError::Durability)?
            }else{None};
            let stale=||DurabilityError::Protocol{offset:0,reason:"detached CPH1 source proof no longer matches live authority"};
            let exact=|store:&DurableRevisionStore|!store.requires_recovery()&&stamp(store)==exact_stamp
                &&store.historical_epoch_anchors().shares_root_with(&anchors1435)
                &&store.certify_pinned_causal_history1435(&replay_cut1435).is_ok();
            drop(births);drop(store);
            #[cfg(test)]
            if !release_causal&&after_stage_h0010&&!force_independent_replay{if let Some(hook)=during_replay.take(){hook();}}
            {
                let binding=SourceHistoricalEpochBinding625{pinned:snapshot.clone(),anchors:anchors1435.values().copied().collect()};
                let indices=snapshot.root().historical.retained_schema_epochs.iter()
                    .map(|(&revision,epoch)|(revision,epoch.index.clone())).collect();
                SourceHistoricalEpochContent626{binding,indices}.certify_authority1437(&HistoricalProofAuthority1437{
                    records:HistoricalProofRecords1437::Detached(replay_cut1435.read1239()),
                    anchors:&anchors1435,registry:&source_registry686,head,generation:exact_stamp.0,poisoned:false,
                }).map_err(DurableRuntimeCheckpointError::Durability)?;
            }
            let records=replay_cut1435.read1239().revision_transition_records_back_to_in1053(floor,head,std::alloc::Global)
                .map_err(DurableRuntimeCheckpointError::Durability)?
                .ok_or(DurableRuntimeCheckpointError::Durability(DurabilityError::Protocol{
                    offset:0,reason:"historical CPH1 proof has no complete causal chronology",
                }))?;
            certify_cold_retained_relation_from_pin1435(
                records,&anchors1435,&source_registry686,Some(&snapshot.root().historical),|id|{
                    // Reacquire only to bind an original generation and WAL
                    // end; independent heavy CPH1/Γ/Carrier replay never runs
                    // with either argument borrowed from authority.
                    let reader={
                        let mut store=self.durability.lock().map_err(|_|DurabilityError::Poisoned)?;
                        if !exact(&store){return Err(stale());}
                        store.pin_historical_epoch_material1280(id)?
                    };
                    reader.map(|read|read()).transpose()
                },
            ).map_err(DurableRuntimeCheckpointError::Durability)?;
            // The archive cut and independently encoded physical HEAD use
            // exactly the same pinned runtime root and original B1 lineage.
            // Neither handle walking, query materialization, artifact encoding
            // nor allocation of the durable payload holds writer authority.
            let formed=form_current_head1446(&pinned_births1435)?;
            let capsule=capsule_read1448().map_err(DurableRuntimeCheckpointError::Durability)?;
            staged_historical_physical1466=reserve_physical1466
                .map(|r|r.stage1466(snapshot.rowless_revision(),formed.2.clone(),Arc::clone(&formed.0)))
                .transpose().map_err(DurableRuntimeCheckpointError::Durability)?;
            prepared_head1446=Some(formed);
            #[cfg(test)]
            if !release_causal&&after_stage_h0010&&force_independent_replay{if let Some(hook)=during_replay.take(){hook();}}
            store=self.durability.lock().map_err(|_|{
                let _=self.cell.force_recovery_required();
                DurableRuntimeCheckpointError::DurabilityUncertain(DurabilityError::Poisoned)
            })?;
            births=match self.rowless_births.lock(){
                Ok(guard)=>guard,
                Err(_)=>{drop(store);return Err(DurableRuntimeCheckpointError::DurabilityUncertain(DurabilityError::Poisoned));}
            };
            let current=match self.cell.snapshot(){
                Ok(current)=>current,
                Err(error)=>{drop(births);drop(store);return Err(DurableRuntimeCheckpointError::Runtime(error));}
            };
            if !exact(&store)||!Arc::ptr_eq(&current.root,&snapshot.root)
                ||!births.as_ref().is_some_and(|live|live.same_authority1086(&pinned_births1435)){
                drop(births);drop(store);
                return Err(DurableRuntimeCheckpointError::Durability(stale()));
            }
            if release_causal{
                if let Err(error)=store.require_unreserved_causal_cut1089(){
                    drop(births);drop(store);return Err(DurableRuntimeCheckpointError::Durability(error));
                }
            }
            store.certify_prepared_historical_checkpoint1453(&capsule)
                .map_err(DurableRuntimeCheckpointError::Durability)?;
            Some(capsule)
        };
        (image,successor_births,issued,causal,current_recipes)=match prepared_head1446 {
            Some(prepared)=>prepared,
            None=>{
                let issued_origins=births.as_ref().ok_or(
                    DurableRuntimeCheckpointError::Durability(DurabilityError::Protocol{offset:0,
                        reason:"rowless checkpoint missing source-issued Carrier lineage"}),
                )?;
                form_current_head1446(issued_origins)?
            }
        };
        // A failed lower publisher may consume its source Arc. Keep the
        // actual Physical/lineage/cores owner alive past either guard.
        issued_retirement1475=Arc::clone(&issued);
        if !store.is_single_file() && !snapshot.root().materializations().is_empty(){
            let mut matching=store.historical_epoch_anchors().iter().filter(|(effect_id,_)|
                store.revision_effect_record(**effect_id).is_some_and(|record|record.target_revision==image.revision));
            let exact=matching.next().map(|(effect,anchor)|(*effect,*anchor));
            let ambiguous=matching.next().is_some();
            drop(matching);
            if let Some((effect,anchor))=exact{
                let invalid=||DurabilityError::Protocol{offset:0,reason:"row-local Bag checkpoint lacks exact original Carrier occurrence history"};
                let exact_stamp=(store.generation(),store.current_idempotency_epoch(),store.causal_coverage_root(),store.historical_proof_next_lsn1443());
                pinned_births1417=births.as_ref().ok_or_else(||DurableRuntimeCheckpointError::Durability(invalid()))?.clone();
                let archive=if ambiguous{None}else{store.pin_historical_epoch_material1280(effect)
                    .map_err(DurableRuntimeCheckpointError::Durability)?};
                // Pin original generations under the existing store guard,
                // never transport/replay RowLocal or prove output FIFO under it.
                drop(births);
                drop(store);
                #[cfg(test)]
                if !release_causal{if let Some(hook)=during_replay.take(){hook();}}
                Self::require_archived_rowlocal_bag_identity_history879(
                    ||archive.ok_or_else(invalid)?(),&snapshot,&image,causal.as_ref(),&self.registry,
                ).map_err(DurableRuntimeCheckpointError::Durability)?;
                store=self.durability.lock().map_err(|_|{
                    let _=self.cell.force_recovery_required();
                    DurableRuntimeCheckpointError::DurabilityUncertain(DurabilityError::Poisoned)
                })?;
                births=match self.rowless_births.lock(){
                    Ok(guard)=>guard,
                    Err(_)=>{
                        drop(store);
                        return Err(DurableRuntimeCheckpointError::DurabilityUncertain(DurabilityError::Poisoned));
                    }
                };
                let current=match self.cell.snapshot(){
                    Ok(current)=>current,
                    Err(error)=>{
                        drop(births);drop(store);
                        return Err(DurableRuntimeCheckpointError::Runtime(error));
                    }
                };
                if store.requires_recovery() || store.durable_head()!=image.revision
                    || !Arc::ptr_eq(&current.root,&snapshot.root)
                    || exact_stamp!=(store.generation(),store.current_idempotency_epoch(),store.causal_coverage_root(),store.historical_proof_next_lsn1443())
                    || store.historical_epoch_anchors().get(&effect)!=Some(&anchor)
                    || !births.as_ref().is_some_and(|live|live.same_authority1086(&pinned_births1417)){
                    drop(births);drop(store);
                    return Err(DurableRuntimeCheckpointError::Durability(DurabilityError::Protocol{
                        offset:0,reason:"detached RowLocal Bag checkpoint no longer matches live authority",
                    }));
                }
                if release_causal{
                    if let Err(error)=store.require_unreserved_causal_cut1089(){
                        drop(births);drop(store);
                        return Err(DurableRuntimeCheckpointError::Durability(error));
                    }
                }
            }
        }
        let replay_cut = release_causal && causal.as_ref().is_some_and(|candidate| {
            #[cfg(test)]
            if force_independent_replay { return true; }
            candidate.images.iter().any(|image| image.is_key_product1136())
        });
        let result = if replay_cut {
            let captured = store.capture_replay_cut_h0005(head, issued.clone(), Arc::unwrap_or_clone(image),
                causal.expect("independent replay requires a causal image"), current_recipes,
                issued.artifact_cores.clone()).map_err(DurableRuntimeCheckpointError::Durability)?;
            if let Some(captured) = captured {
                // All replay inputs are immutable admitted material and the pinned
                // candidate. Writers may proceed; a stale proof never publishes.
                drop(births);
                drop(store);
                #[cfg(test)]
                if !after_stage_h0010 { if let Some(interleave) = during_replay.take() { interleave(); } }
                #[cfg(test)]
                let mut verified = if let Some((point, marker)) = crash {
                    captured.test_certify_crash_h0010(replay_certified_cut_h0001, point, marker)
                } else { captured.certify(replay_certified_cut_h0001) }
                    .map_err(DurableRuntimeCheckpointError::Durability)?;
                #[cfg(not(test))]
                let mut verified = captured.certify(replay_certified_cut_h0001)
                    .map_err(DurableRuntimeCheckpointError::Durability)?;
                #[cfg(test)]
                verified.test_verify_payload_binding1167();
                if verified.requires_single_file_stage_h0011() {
                    {
                        let mut reservation_store = self.durability.lock().map_err(|_| {
                            let _ = self.cell.force_recovery_required();
                            DurableRuntimeCheckpointError::DurabilityUncertain(DurabilityError::Poisoned)
                        })?;
                        let current = self.cell.snapshot().map_err(DurableRuntimeCheckpointError::Runtime)?;
                        if !Arc::ptr_eq(&current.root, &snapshot.root) {
                            return Err(DurableRuntimeCheckpointError::Durability(DurabilityError::Protocol {
                                offset: 0, reason: "verified replay cut no longer matches the live runtime root",
                            }));
                        }
                        if let Err(error) = reservation_store.reserve_verified_replay_stage_h0011(&mut verified) {
                            if reservation_store.requires_recovery() {
                                let _ = self.cell.force_recovery_required();
                                return Err(DurableRuntimeCheckpointError::DurabilityUncertain(error));
                            }
                            return Err(DurableRuntimeCheckpointError::Durability(error));
                        }
                    }
                    #[cfg(test)]
                    if let Some((point, marker)) = crash { verified.test_stage_single_file_crash_h0011(point, marker) }
                    else { verified.stage_single_file_h0011() }.map_err(DurableRuntimeCheckpointError::Durability)?;
                    #[cfg(not(test))]
                    verified.stage_single_file_h0011().map_err(DurableRuntimeCheckpointError::Durability)?;
                }
                #[cfg(test)]
                eprintln!("H0005_REPLAY_WORK {:?}", verified.work());
                #[cfg(test)]
                if after_stage_h0010 { if let Some(interleave) = during_replay.take() { interleave(); } }
                deferred_replay_cut_h0008 = Some(verified);
                let verified = deferred_replay_cut_h0008.as_mut().expect("verified replay owner");
                store = self.durability.lock().map_err(|_| {
                    let _ = self.cell.force_recovery_required();
                    DurableRuntimeCheckpointError::DurabilityUncertain(DurabilityError::Poisoned)
                })?;
                births = self.rowless_births.lock().map_err(|_| {
                    DurableRuntimeCheckpointError::DurabilityUncertain(DurabilityError::Poisoned)
                })?;
                let current = self.cell.snapshot().map_err(DurableRuntimeCheckpointError::Runtime)?;
                if !Arc::ptr_eq(&current.root, &snapshot.root) {
                    return Err(DurableRuntimeCheckpointError::Durability(DurabilityError::Protocol {
                        offset: 0, reason: "verified replay cut no longer matches the live runtime root",
                    }));
                }
                #[cfg(test)]
                {
                    let published = if let Some((point, marker)) = crash {
                        store.test_publish_verified_replay_cut_crash_h0005(verified, point, marker)
                    } else {
                        store.publish_verified_replay_cut_h0005(verified)
                    };
                    if matches!(published, Ok(Some(_))) {
                        let io = verified.publication_io_h0009().unwrap();
                        eprintln!("CONT1167_PUBLISH {io:?}");
                        assert_eq!(io.verified_payload_checks1167, 1);
                        assert_eq!(io.replay_image_commitment_passes1167, 0);
                        assert_eq!(io.replay_image_payload_bytes1167, 0);
                        assert_eq!(io.causal_validation_passes1167, 0);
                        assert_eq!(io.physical_digest_passes1167, 0);
                    }
                    published
                }
                #[cfg(not(test))]
                store.publish_verified_replay_cut_h0005(verified)
            } else { Ok(None) }
        } else {
            if let Some(stage)=staged_historical_physical1466.as_ref(){
                let proof:Arc<dyn kernel_durability::SourceIssuedCheckpointLineage457>=issued.clone();
                store.issue_staged_current_rowless_artifact_cut1479(
                    &proof,&image,&current_recipes,&issued.artifact_cores,stage,
                )
            }else{
                store.issue_current_rowless_artifact_cut585(issued.as_ref(),&image,&current_recipes,&issued.artifact_cores)
            }.map_err(DurableRuntimeCheckpointError::Durability)?;
            if let Some(NativePinCheckpoint1161::Manual(edits, pins)) = pin_edits1156 {
                debug_assert!(!release_causal);
                #[cfg(test)]
                let edited = if let Some((point, marker)) = crash {
                    store.test_publish_native_carrier_pin_edits_crash1156(&head, issued, &image, causal.as_ref(), edits, point, marker)
                } else {
                    store.publish_native_carrier_pin_edits1156(&head, issued, &image, causal.as_ref(), edits)
                };
                #[cfg(not(test))]
                let edited = store.publish_native_carrier_pin_edits1156(&head, issued, &image, causal.as_ref(), edits);
                edited.map(|(receipt, new)| { *pins = new; Some(receipt) })
            } else if let Some(NativePinCheckpoint1161::RetireProduct(pins)) = pin_edits1156 {
                #[cfg(test)]
                let retired=if let Some((point,marker))=crash {
                    store.test_retire_dead_query_pins_crash1161(&head,issued,&image,causal.as_ref(),replay_product_query_roster1165,point,marker)
                } else {store.retire_dead_query_pins1161(&head,issued,&image,causal.as_ref(),replay_product_query_roster1165)};
                #[cfg(not(test))]
                let retired=store.retire_dead_query_pins1161(&head,issued,&image,causal.as_ref(),replay_product_query_roster1165);
                retired.map(|result|result.map(|(receipt,retired)|{*pins=retired;receipt}))
            } else if let Some(NativePinCheckpoint1161::ReplaceBoundary(generation,pins)) = pin_edits1156 {
                #[cfg(test)]
                let replaced=if let Some((point,marker))=crash {
                    store.test_replace_query_boundary_pins_crash1164(&head,issued,&image,causal.as_ref(),generation,point,marker)
                } else {store.replace_query_boundary_pins1164(&head,issued,&image,causal.as_ref(),generation)};
                #[cfg(not(test))]
                let replaced=store.replace_query_boundary_pins1164(&head,issued,&image,causal.as_ref(),generation);
                replaced.map(|result|result.map(|(receipt,replaced)|{*pins=replaced;receipt}))
            } else if release_causal {
                store.release_causal_history_source_native938(&head, issued, &image, causal.as_ref())
            } else if store.is_single_file() {
                store.rotate_single_file_source_native_with_causal572(
                    &head, issued, &image, causal.as_ref(),
                ).map(Some)
            } else if let Some(capsule) = &mut historical_capsule661 {
                #[cfg(test)]
                {
                    if let Some((point, marker)) = crash {
                        store.test_rotate_checkpoint_prepared_native_historical_crash1454(
                            &head, issued, &image, causal.as_ref(), capsule, staged_historical_physical1466.as_ref(),point, marker,
                        )
                    } else {
                        store.rotate_checkpoint_prepared_native_historical1454(
                            &head, issued, &image, causal.as_ref(), capsule, staged_historical_physical1466.as_ref(),
                        )
                    }.map(Some)
                }
                #[cfg(not(test))]
                store.rotate_checkpoint_prepared_native_historical1454(
                    &head, issued, &image, causal.as_ref(), capsule, staged_historical_physical1466.as_ref(),
                ).map(Some)
            } else {
                store.rotate_checkpoint_source_native_with_causal460(
                    &head, issued, &image, causal.as_ref(),
                ).map(Some)
            }
        };
        let outcome = match result {
            Ok(Some(receipt)) => {
                retired_origins1475=births.replace(successor_births);
                if release_causal {
                    self.cell.reset_historical_derived_to_current().map_err(|error| {
                        let _ = self.cell.force_recovery_required();
                        DurableRuntimeCheckpointError::Runtime(error)
                    })?;
                }
                Ok(Some(receipt))
            }
            Ok(None) => Ok(None),
            Err(error) if store.requires_recovery() => {
                let _ = self.cell.force_recovery_required();
                Err(DurableRuntimeCheckpointError::DurabilityUncertain(error))
            }
            Err(error) => Err(DurableRuntimeCheckpointError::Durability(error)),
        };
        drop(births);
        drop(store);
        drop(retired_origins1475);
        drop(issued_retirement1475);
        if let Some(owner) = deferred_replay_cut_h0008 {
            let _phase = cfmd_allocator::AllocationPhase::start("h0008_replay_deferred_drop");
            drop(owner);
        }
        outcome
    }

    /// Creates an independent quiescent backup from the current Physical/B1
    /// and canonical durable ledger. Unsupported nonportable authority rejects
    /// at the single store boundary, never via a full Revision fallback.
    pub fn backup_source_native_to_single_file613(
        &self,
        path: impl AsRef<std::path::Path>,
        encryption: &kernel_durability::StorageEncryption,
    ) -> Result<RevisionId, DurabilityError> {
        let store = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        let births = self.rowless_births.lock().map_err(|_| DurabilityError::Poisoned)?;
        let snapshot = self.cell.snapshot().map_err(|_| DurabilityError::Protocol {
            offset: 0,
            reason: "source-native backup cannot pin live Physical root",
        })?;
        if store.requires_recovery() || store.durable_head() != snapshot.revision_id() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "source-native backup durable head differs from pinned Physical root",
            });
        }
        let head = snapshot.rowless_revision().clone();
        let root = Arc::clone(&snapshot.physical);
        let issued_births = births.as_ref().ok_or(DurabilityError::Protocol {
            offset: 0,
            reason: "source-native backup has no canonical Carrier lineage",
        })?.rebase_head458(Arc::clone(&root)).map_err(|_| DurabilityError::Protocol {
            offset: 0,
            reason: "source-native backup cannot certify current Carrier births",
        })?;
        let image = kernel_durability::DurablePhysicalCheckpointImage {
            revision: head.id(),
            schema_revision: head.semantic_context().schema.revision,
            relations: root.durable_physical_images324().map_err(|_| DurabilityError::Protocol {
                offset: 0,
                reason: "source-native backup cannot issue exact Physical checkpoint",
            })?,
        };
        let cores = root.durable_artifact_cores176().map_err(|_| DurabilityError::Protocol {
            offset: 0,
            reason: "source-native backup cannot certify physical artifact owners",
        })?;
        let issued = Arc::new(IssuedHeadLineage458 {
            rows: IssuedPhysicalCheckpoint372 {
                root,
                semantic_context: head.semantic_context().clone(),
            },
            births: issued_births,
            artifact_cores: cores,
            original_verified_cut587: None,
        });
        let causal = snapshot.durable_causal_checkpoint_source_issued461(&image, &self.registry)
            .map_err(|_| DurabilityError::Protocol {
                offset: 0,
                reason: "source-native backup cannot issue exact current causal checkpoint",
            })?;
        store.stage_quiescent_source_native_backup613(
            path, encryption, &head, issued, &image, causal.as_ref(),
        )
    }

    /// Native authenticated fork: independent operational roots, exact Plan/Γ/B1
    /// snapshot, original signed parent and atomic first-visible single-file birth.
    pub fn fork_authenticated_rowless_to_single_file849(
        &self,
        path: impl AsRef<std::path::Path>,
        encryption: &kernel_durability::StorageEncryption,
        trust: &kernel_auth::TrustRootSet,
        origin: kernel_durability::ReplicaId,
        branch: kernel_durability::ReplicationBranchId,
    ) -> Result<Self, RuntimeRecoveryError> {
        let store = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        let births = self.rowless_births.lock().map_err(|_| DurabilityError::Poisoned)?;
        let snapshot = self.cell.snapshot().map_err(|_| DurabilityError::Protocol {
            offset: 0, reason: "authenticated fork cannot pin original Physical root",
        })?;
        if store.requires_recovery() || store.durable_head() != snapshot.revision_id() {
            return Err(DurabilityError::Protocol {
                offset: 0, reason: "authenticated fork head differs from durable source",
            }.into());
        }
        let head = snapshot.rowless_revision().clone();
        let root = Arc::clone(&snapshot.physical);
        let certified_births = births.as_ref().ok_or(DurabilityError::Protocol {
            offset: 0, reason: "authenticated fork lacks original Carrier births",
        })?.rebase_head458(Arc::clone(&root)).map_err(|_| DurabilityError::Protocol {
            offset: 0, reason: "authenticated fork cannot certify current Carrier births",
        })?;
        let physical = kernel_durability::DurablePhysicalCheckpointImage {
            revision: head.id(), schema_revision: head.semantic_context().schema.revision,
            relations: root.durable_physical_images324().map_err(|_| DurabilityError::Protocol {
                offset: 0, reason: "authenticated fork cannot issue Physical checkpoint",
            })?,
        };
        let cores = root.durable_artifact_cores176().map_err(|_| DurabilityError::Protocol {
            offset: 0, reason: "authenticated fork cannot certify Physical artifact owners",
        })?;
        let issued = Arc::new(IssuedHeadLineage458 {
            rows: IssuedPhysicalCheckpoint372 {
                root, semantic_context: head.semantic_context().clone(),
            },
            births: certified_births,
            artifact_cores: cores,
            original_verified_cut587: None,
        });
        let causal = snapshot.durable_causal_checkpoint_source_issued461(&physical, &self.registry)
            .map_err(|_| DurabilityError::Protocol {
                offset: 0, reason: "authenticated fork cannot issue causal checkpoint",
            })?;
        let path = path.as_ref();
        let staged = store.stage_authenticated_rowless_fork849(
            path, encryption, &head, issued, &physical, causal.as_ref(),
            trust, origin, branch,
        )?;
        if staged.published_fork_parent845().is_none()
            || staged.exact_physical_checkpoint188() != Some(&physical)
        { return Err(RuntimeRecoveryError::DurableHeadMismatch); }
        drop(staged);
        drop(snapshot);
        drop(births);
        drop(store);
        let child = Self::open_single_file_rowless_authority558(path, encryption)?;
        if child.snapshot().map_err(|_| DurabilityError::Poisoned)?.revision_id() != head.id()
            || child.authenticated_fork_parent849()?.is_none()
        { return Err(RuntimeRecoveryError::DurableHeadMismatch); }
        Ok(child)
    }

    /// Reads only the original committed causal records. Unlike full-revision
    /// history, rowless history never reconstructs a synthetic semantic root;
    /// missing or compacted source history remains explicitly unavailable.
    pub fn revision_history(
        &self,
        revision: RevisionId,
    ) -> Result<Option<Vec<RuntimeHistoryEffect>>, DurabilityError> {
        let history = {
            let durability = self.durability.lock_supported1098().map_err(|_| DurabilityError::Poisoned)?;
            durability.pin_causal_history1239()
        };
        Ok(history.read1239().revision_effect_records_for_revision(revision)?
            .map(|records| records.iter().map(|record|
                RuntimeHistoryEffect::from_durable(record)).collect()))
    }

    pub fn authenticated_fork_parent849(
        &self,
    ) -> Result<Option<kernel_durability::ForkBirthParent845>, DurabilityError> {
        let store = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        Ok(store.published_fork_parent845().cloned())
    }

    /// Compacts obsolete physical generations under the existing durability
    /// authority without constructing a full semantic Revision. This does not
    /// rotate the checkpoint or retire the active WAL generation.
    pub fn compact_obsolete_generations_rowless456(
        &self,
    ) -> Result<(), DurableRuntimeCheckpointError> {
        let mut durability = self.durability.lock().map_err(|_| {
            let _ = self.cell.force_recovery_required();
            DurableRuntimeCheckpointError::DurabilityUncertain(DurabilityError::Poisoned)
        })?;
        durability.compact_obsolete_generations().map_err(|error| {
            if durability.requires_recovery() {
                let _ = self.cell.force_recovery_required();
            }
            DurableRuntimeCheckpointError::DurabilityUncertain(error)
        })
    }

    /// Creates a directory-backed database whose first published runtime root
    /// is physically backed. Only the initial checkpoint encoder borrows the
    /// full semantic rows; no full DurableRuntime is constructed or published.
    /// The source-issued birth certificate is validated against that exact
    /// physical checkpoint, then all full semantic rows are consumed.
    ///
    /// This is a directory-only writable Carrier genesis. It does not infer
    /// birth epochs or imply support for unimplemented rowless full writers.
    pub fn create_rowless_authority(
        root: RuntimeRevisionBundle,
        path: impl AsRef<std::path::Path>,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, RuntimeRecoveryError> {
        Self::create_rowless_authority_with_notifier526(
            root, path, registry,
            Arc::new(InProcessRevisionPublicationNotifier::default()),
        )
    }

    /// Same single Physical/B1 genesis with an external wake-only notifier.
    /// No second authority and no supplementary publication protocol.
    pub fn create_rowless_authority_with_notifier526(
        root: RuntimeRevisionBundle,
        path: impl AsRef<std::path::Path>,
        registry: &kernel_semantics::SemanticRegistry,
        notifier: Arc<dyn RuntimeRevisionPublicationNotifier>,
    ) -> Result<Self, RuntimeRecoveryError> {
        Self::create_rowless_authority_with_storage611(
            root, path, registry,
            RuntimeStorageOptions::new(RuntimeDurabilityBackend::Directory), notifier,
        )
    }

    /// Single-file native genesis with the exact same physical source retirement
    /// as directory genesis, including the canonical encryption envelope.
    pub fn create_single_file_rowless_authority_with_notifier611(
        root: RuntimeRevisionBundle,
        path: impl AsRef<std::path::Path>,
        registry: &kernel_semantics::SemanticRegistry,
        encryption: &kernel_durability::StorageEncryption,
        notifier: Arc<dyn RuntimeRevisionPublicationNotifier>,
    ) -> Result<Self, RuntimeRecoveryError> {
        Self::create_rowless_authority_with_storage611(
            root, path, registry,
            RuntimeStorageOptions::new(RuntimeDurabilityBackend::SingleFile)
                .with_encryption(encryption.clone()), notifier,
        )
    }

    fn prepare_native_genesis1027(
        mut root: RuntimeRevisionBundle,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(
        RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,
        Arc<IssuedHeadLineage458>, CheckpointCarrierOrigins382,
        kernel_durability::DurablePhysicalCheckpointImage,
        Vec<kernel_durability::DurableMaterializationSpec>,
        Vec<kernel_durability::DurablePhysicalArtifactSpec>,
        Vec<kernel_durability::DurableArtifactCore>,
    ), RuntimeRecoveryError> {
    #[cfg(all(test, feature = "allocation-probe"))]
    let phase1037 = crate::allocation_phase1037::Phase::start("genesis_history");
        root.historical = RuntimeHistoricalDerivedIndex::from_current(
            root.revision.id(), &root.physical.relation_roots(),
        );
    #[cfg(all(test, feature = "allocation-probe"))]
    drop(phase1037);
    #[cfg(all(test, feature = "allocation-probe"))]
    let phase1037 = crate::allocation_phase1037::Phase::start("genesis_artifact_specs");
        let materializations = root.durable_materialization_specs();
        let recipes = root.durable_physical_artifact_specs();
        let cores = root.durable_artifact_cores()?;
    #[cfg(all(test, feature = "allocation-probe"))]
    drop(phase1037);
    #[cfg(all(test, feature = "allocation-probe"))]
    let phase1037 = crate::allocation_phase1037::Phase::start("genesis_physical_image");
        let physical = root.durable_physical_checkpoint188()?;
    #[cfg(all(test, feature = "allocation-probe"))]
    drop(phase1037);
    #[cfg(all(test, feature = "allocation-probe"))]
    let phase1037 = crate::allocation_phase1037::Phase::start("genesis_births");
        let births = CheckpointCarrierOrigins382::from_full_target392(
            Arc::clone(&root.physical), &root.revision,
        )?;
        let source = Arc::new(IssuedHeadLineage458 {
            rows: IssuedPhysicalCheckpoint372 {
                root: Arc::clone(&root.physical),
                semantic_context: root.revision.semantic_context().clone(),
            },
            births: births.clone(),
            artifact_cores: cores.clone(),
            original_verified_cut587: None,
        });
    #[cfg(all(test, feature = "allocation-probe"))]
    drop(phase1037);
    #[cfg(all(test, feature = "allocation-probe"))]
    let phase1037 = crate::allocation_phase1037::Phase::start("genesis_rowless_certification");
        let root = root.into_source_certified_rowless_root(registry)?;
    #[cfg(all(test, feature = "allocation-probe"))]
    drop(phase1037);
        Ok((root, source, births, physical, materializations, recipes, cores))
    }

    fn create_rowless_authority_with_storage611(
        root: RuntimeRevisionBundle,
        path: impl AsRef<std::path::Path>,
        registry: &kernel_semantics::SemanticRegistry,
        storage: RuntimeStorageOptions,
        notifier: Arc<dyn RuntimeRevisionPublicationNotifier>,
    ) -> Result<Self, RuntimeRecoveryError> {
    #[cfg(all(test, feature = "allocation-probe"))]
    let phase1037 = crate::allocation_phase1037::Phase::start("genesis_prepare_total");
        let (root, source, births, physical, materializations, recipes, cores) =
            Self::prepare_native_genesis1027(root, registry)?;
    #[cfg(all(test, feature = "allocation-probe"))]
    drop(phase1037);
    #[cfg(all(test, feature = "allocation-probe"))]
    let phase1037 = crate::allocation_phase1037::Phase::start("genesis_durable_create");
        let store = match storage.backend {
            RuntimeDurabilityBackend::Directory => {
                if storage.encryption.algorithm().is_some() {
                    return Err(DurabilityError::Protocol { offset: 0,
                        reason: "directory storage encryption is not implemented" }.into());
                }
                DurableRevisionStore::create_directory_source_native1027(
                    path, &root.revision, source, &physical, registry, &materializations, &recipes, &cores,
                )?
            }
            RuntimeDurabilityBackend::SingleFile => {
                DurableRevisionStore::create_single_file_source_native_with_artifact_cut613(
                    path, &storage.encryption, &root.revision, source, &physical, registry,
                    &materializations, &recipes, &cores,
                )?
            }
        };
    #[cfg(all(test, feature = "allocation-probe"))]
    drop(phase1037);
        if store.requires_recovery() || store.durable_head() != root.revision.id() {
            return Err(RuntimeRecoveryError::DurableHeadMismatch);
        }
        let rowless_cell = RuntimeRevisionCell::new(root);
        Ok(Self {
            cell: rowless_cell,
            durability: Arc::new(DurableAdmission1090::new(store)),
            registry: registry.clone(),
            revision_publication: notifier,
            schema_bridge_cache: Mutex::new(CurrentSchemaBridgeCache::default()),
            rowless_births: Mutex::new(Some(births)),
            rowless_deferred_authority589: None,
            strict_serving_authority1023: None,
        })
    }

    #[cfg(test)]
    pub(crate) fn checkpoint_payload_is_retired_for_test372(&self) -> bool {
        self.durability
            .lock()
            .unwrap()
            .has_rowless_checkpoint_authority()
    }

    /// Create the standard volatile durability owner with an exact Physical/B1
    /// checkpoint. Genesis alone may consume initial semantic rows; the
    /// returned runtime retains only the rowless root and one volatile WAL.
    pub fn create_volatile_rowless_authority548(
        root: RuntimeRevisionBundle,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, RuntimeRecoveryError> {
        let (root, source, births, physical, materializations, recipes, cores) =
            Self::prepare_native_genesis1027(root, registry)?;
        let store = DurableRevisionStore::create_volatile_source_native1027(
            &root.revision, source, &physical, registry, &materializations, &recipes, &cores,
        )?;
        if store.requires_recovery() || store.durable_head() != root.revision.id() {
            return Err(RuntimeRecoveryError::DurableHeadMismatch);
        }
        Ok(Self {
            cell: RuntimeRevisionCell::new(root),
            durability: Arc::new(DurableAdmission1090::new(store)),
            registry: registry.clone(),
            revision_publication: Arc::new(InProcessRevisionPublicationNotifier::default()),
            schema_bridge_cache: Mutex::new(CurrentSchemaBridgeCache::default()),
            rowless_births: Mutex::new(Some(births)),
            rowless_deferred_authority589: None,
            strict_serving_authority1023: None,
        })
    }

    #[must_use]
    pub fn is_volatile_rowless_persistence548(&self) -> bool {
        self.durability.lock().is_ok_and(|authority| authority.is_volatile())
    }

    /// Original signed receiver transfer with source-native Plan/Γ/Bag admission.
    /// The durability installer verifies the signed checkpoint and WAL bytes;
    /// the original rowless opener additionally authenticates the physical
    /// codec, Γ occurrence identity and replay against the semantic checkpoint.
    /// Failed pre-publication native admission withdraws unpublished staging.
    /// Post-publication failure returns without destructive namespace rollback.
    /// Importing the source issue does not mint a receiver-native source birth.
    #[cfg(test)]
    pub(crate) fn receive_foreign_native_checkpoint901(
        source_directory: &std::path::Path,
        receiver_directory: &std::path::Path,
        trust: &kernel_auth::TrustRootSet,
        policy: &kernel_durability::ReplicationPeerAuthPolicy,
        original_issue: &kernel_durability::SignedReplicationPeerEvidence,
        read_authority: kernel_durability::ForeignCheckpointRead972<'_>,
    ) -> Result<Self, RuntimeRecoveryError> {
        let (installed_bytes, scan) = kernel_durability::DurableRevisionStore
            ::receive_foreign_checkpoint_with_staged_validator902(
            source_directory, receiver_directory, trust, policy, original_issue, read_authority,
            Self::validate_foreign_native_stage1021,
        )?;
        drop(installed_bytes);
        let admission = (|| {
            let receiver = Self::open_rowless_authority(receiver_directory)?;
            let pinned = receiver.snapshot()?;
            if pinned.revision_id() != scan.durable_revision() {
                return Err(RuntimeRecoveryError::DurableHeadMismatch);
            }
            drop(pinned);
            Ok(receiver)
        })();
        admission
    }

    fn validate_foreign_native_stage1021(staging:&std::path::Path,staged_scan:&kernel_durability::RecoveryScan)->Result<(),DurabilityError>{
        let native=Self::open_rowless_authority_inner1022(staging,PhysicalRecoveryPolicy::default(),Arc::new(InProcessRevisionPublicationNotifier::default()),true).map(|(runtime,_)|runtime).map_err(|_|DurabilityError::Protocol{offset:0,reason:"foreign native staging Plan/Γ/Bag recovery rejected"})?;
        let head=native.snapshot().map_err(|_|DurabilityError::Protocol{offset:0,reason:"foreign native staging snapshot rejected"})?;
        if head.revision_id()!=staged_scan.durable_revision(){return Err(DurabilityError::Protocol{offset:0,reason:"foreign native staging durable head mismatch"});}
        Ok(())
    }

    /// Trusted deployment provisioning for one exact independent target lane.
    #[cfg(target_os="linux")]
    pub(crate) fn provision_strict_native_target1021(&self,custodian:&kernel_durability::StrictTargetCustodian1020)->Result<(),RuntimeRecoveryError>{
        let mut authority=self.durability.lock().map_err(|_|DurabilityError::Poisoned)?;
        Ok(custodian.provision_receiver1021(&mut authority)?)
    }

    /// Strict native receiver: the custodian owns admission and publication;
    /// the same Plan/Γ/Bag validator is mandatory before the actual rename.
    #[cfg(target_os="linux")]
    pub(crate) fn receive_strict_native_checkpoint_wire1021<R:std::io::Read>(
        &self,custodian:&kernel_durability::StrictTargetCustodian1020,
        grant:[u8;32],journal_directory:&std::path::Path,generation:&kernel_durability::TcpWsfrGenerationAuthorityClient999,
        reader:&mut R,receiver_directory:&std::path::Path,trust:&kernel_auth::TrustRootSet,
        policy:&kernel_durability::ReplicationPeerAuthPolicy,signed:&kernel_durability::SignedReplicationTransportFrame,
        ingress:&mut kernel_durability::ReplicationTransportIngress,witnesses:&mut [kernel_durability::IndependentSourceWitness979<'_>],
    )->Result<Self,RuntimeRecoveryError>{
        let mut authority=self.durability.lock().map_err(|_|DurabilityError::Poisoned)?;
        let (installed,scan)=kernel_durability::DurableRevisionStore::receive_strict_foreign_checkpoint_wire1020(
            &mut authority,witnesses,custodian,grant,journal_directory,generation,reader,receiver_directory,trust,policy,signed,ingress,Self::validate_foreign_native_stage1021)?;
        drop(installed);
        let (mut receiver,_)=Self::open_rowless_authority_inner1022(receiver_directory,PhysicalRecoveryPolicy::default(),Arc::new(InProcessRevisionPublicationNotifier::default()),true)?;
        if receiver.snapshot()?.revision_id()!=scan.durable_revision(){return Err(RuntimeRecoveryError::DurableHeadMismatch);}
        receiver.strict_serving_authority1023 = Some(Arc::clone(&self.durability));
        Ok(receiver)
    }

    /// Cold serving of an already committed target is not initial transfer
    /// repair. It requires the retained independent publication and Release,
    /// then normal native recovery of the current descendant head.
    #[cfg(target_os="linux")]
    pub(crate) fn resume_strict_native_serving1023(
        &self, custodian: &kernel_durability::StrictTargetCustodian1020,
        witnesses: &[kernel_durability::WsfrWitness982<'_>], enrollment: &kernel_durability::ReceiverWitnessEnrollment980,
        grant: [u8;32], journal_directory: &std::path::Path,
        generation: &kernel_durability::TcpWsfrGenerationAuthorityClient999, target: &std::path::Path,
        trust: &kernel_auth::TrustRootSet, policy: &kernel_durability::ReplicationPeerAuthPolicy,
        signed: &kernel_durability::SignedReplicationTransportFrame,
    ) -> Result<Self, RuntimeRecoveryError> {
        let authority = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        let verify = || custodian.verify_committed_serving1023(&authority, witnesses, enrollment,
            grant, journal_directory, generation, target, trust, policy, signed);
        let anchor = verify()?;
        let (mut runtime, _) = Self::open_rowless_authority_inner1022(target, PhysicalRecoveryPolicy::default(),
            Arc::new(InProcessRevisionPublicationNotifier::default()), true)?;
        runtime.require_strict_serving_lineage1023(anchor)?;
        if verify()? != anchor { return Err(RuntimeRecoveryError::DurableHeadMismatch); }
        runtime.strict_serving_authority1023 = Some(Arc::clone(&self.durability));
        Ok(runtime)
    }

    #[cfg(target_os="linux")]
    fn require_strict_serving_lineage1023(&self, anchor: RevisionId) -> Result<(), RuntimeRecoveryError> {
        let snapshot = self.snapshot()?;
        let store = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        if store.requires_recovery() || store.durable_head() != snapshot.revision_id()
            || store.revision_transition_records_back_to(anchor, snapshot.revision_id())?.is_none() {
            return Err(DurabilityError::Protocol{offset:0, reason:"strict serving head lacks retained native publication lineage"}.into());
        }
        Ok(())
    }

    /// Recovery never re-admits another owner or reconstructs a staging image.
    #[cfg(target_os="linux")]
    pub(crate) fn recover_strict_native_checkpoint1021(
        &self,custodian:&kernel_durability::StrictTargetCustodian1020,
        witnesses:&[kernel_durability::WsfrWitness982<'_>],enrollment:&kernel_durability::ReceiverWitnessEnrollment980,
        grant:[u8;32],journal_directory:&std::path::Path,generation:&kernel_durability::TcpWsfrGenerationAuthorityClient999,
        target:&std::path::Path,trust:&kernel_auth::TrustRootSet,policy:&kernel_durability::ReplicationPeerAuthPolicy,
        signed:&kernel_durability::SignedReplicationTransportFrame,staging_candidate:Option<&std::path::Path>,
    )->Result<Self,RuntimeRecoveryError>{
        let mut authority=self.durability.lock().map_err(|_|DurabilityError::Poisoned)?;
        kernel_durability::DurableRevisionStore::recover_strict_target_checkpoint1020(
            &mut authority,witnesses,enrollment,custodian,grant,journal_directory,generation,target,trust,policy,signed,staging_candidate,Self::validate_foreign_native_stage1021)?;
        let (mut runtime, _) = Self::open_rowless_authority_inner1022(target,PhysicalRecoveryPolicy::default(),Arc::new(InProcessRevisionPublicationNotifier::default()),true)?;
        runtime.strict_serving_authority1023 = Some(Arc::clone(&self.durability));
        Ok(runtime)
    }

    /// A one-shot byte stream from an independent origin. Wire material is
    /// receiver-local, bounded, and never trusted as a second publisher;
    /// the original signed Plan/Γ/Bag installer performs final admission.
    #[cfg(test)]
    fn receive_foreign_native_checkpoint_wire_unchecked910<R: std::io::Read>(
        authority: &mut kernel_durability::DurableRevisionStore,
        witnesses: &mut [kernel_durability::IndependentSourceWitness979<'_>],
        wsfr: kernel_durability::WsfrReadSession983,
        reader: &mut R,
        receiver_directory: &std::path::Path,
        trust: &kernel_auth::TrustRootSet,
        policy: &kernel_durability::ReplicationPeerAuthPolicy,
        original_issue: &kernel_durability::SignedReplicationPeerEvidence,
        transport: Option<(&mut kernel_durability::ReplicationTransportIngress, &kernel_durability::SignedReplicationTransportFrame)>,
    ) -> Result<Self, RuntimeRecoveryError> {
        kernel_durability::DurableRevisionStore::with_received_foreign_checkpoint_wire910(
            authority, witnesses, wsfr, reader, receiver_directory, trust, policy, original_issue,
            |local_source, verified| Self::receive_foreign_native_checkpoint901(
                local_source, receiver_directory, trust, policy, original_issue, verified,
            ),
            transport,
        )
    }

    /// Replayed high-water of successfully committed replication source sessions.
    #[must_use]
    pub fn replication_transport_committed_sequence913(
        &self, epoch: u64, sender: kernel_durability::ReplicaId,
    ) -> Option<u64> {
        self.durability.lock().ok()
            .and_then(|store| store.replication_transport_committed_sequence913(epoch, sender))
    }

    pub fn durably_pin_receiver_witness_enrollment980(
        &self,
        witnesses: &[kernel_durability::IndependentSourceWitness979<'_>],
        cluster: kernel_durability::ReplicationClusterId,
    ) -> Result<bool, RuntimeRecoveryError> {
        let mut authority = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        Ok(authority.durably_pin_receiver_witness_enrollment980(witnesses, cluster)?)
    }

    /// WSFR registration must have completed across every immutable receiver
    /// witness before the first source byte is read, even on rejected frames.
    /// The permit is consumed and only released after native publication.
    #[cfg(test)]
    pub fn receive_foreign_native_checkpoint_wire_fenced980<R: std::io::Read>(
        &self,
        wsfr: kernel_durability::WsfrReadSession983,
        reader: &mut R,
        receiver_directory: &std::path::Path,
        trust: &kernel_auth::TrustRootSet,
        policy: &kernel_durability::ReplicationPeerAuthPolicy,
        original_issue: &kernel_durability::SignedReplicationPeerEvidence,
        witnesses: &mut [kernel_durability::IndependentSourceWitness979<'_>],
    ) -> Result<Self, RuntimeRecoveryError> {
        let mut authority = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        authority.durably_observe_source_witness_intersection980(
            witnesses, trust, policy, original_issue,
        )?;
        Self::receive_foreign_native_checkpoint_wire_unchecked910(
            &mut authority, witnesses, wsfr, reader, receiver_directory, trust, policy, original_issue,
            None,
        )
    }

    /// In the signed session path, release follows both receiver publication
    /// and the durable transport high-water commit. Failed session validation,
    /// network truncation and transport-commit errors retain reader intents.
    #[cfg(test)]
    pub fn receive_foreign_native_checkpoint_wire_session980<R: std::io::Read>(
        &self,
        ingress: &mut kernel_durability::ReplicationTransportIngress,
        signed_frame: &kernel_durability::SignedReplicationTransportFrame,
        wsfr: kernel_durability::WsfrReadSession983,
        reader: &mut R,
        receiver_directory: &std::path::Path,
        trust: &kernel_auth::TrustRootSet,
        policy: &kernel_durability::ReplicationPeerAuthPolicy,
        original_issue: &kernel_durability::SignedReplicationPeerEvidence,
        witnesses: &mut [kernel_durability::IndependentSourceWitness979<'_>],
    ) -> Result<Self, RuntimeRecoveryError> {
        let mut authority = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        authority.durably_observe_source_witness_intersection980(
            witnesses, trust, policy, original_issue,
        )?;
        Self::receive_foreign_native_checkpoint_wire_unchecked910(
            &mut authority, witnesses, wsfr, reader, receiver_directory, trust, policy, original_issue,
            Some((ingress, signed_frame)),
        )
    }

    /// Native writable directory recovery: checkpoint physical and semantic
    /// authorities, Carrier WAL, and causal receipts are independently admitted
    /// before the very same locked generation becomes the writable store. The
    /// legacy full Revision decoder is not involved and is never a fallback.
    pub fn open_rowless_authority(
        path: impl AsRef<std::path::Path>,
    ) -> Result<Self, RuntimeRecoveryError> {
        Self::open_rowless_authority_with_notifier526(
            path, Arc::new(InProcessRevisionPublicationNotifier::default()),
        )
    }

    /// Recover the unique Physical/B1 authority using an external wake-only notifier.
    pub fn open_rowless_authority_with_notifier526(
        path: impl AsRef<std::path::Path>,
        notifier: Arc<dyn RuntimeRevisionPublicationNotifier>,
    ) -> Result<Self, RuntimeRecoveryError> {
        Self::open_rowless_authority_with_recovery_policy_and_notifier580(
            path, PhysicalRecoveryPolicy::default(), notifier,
        ).map(|(runtime, _)| runtime)
    }

    /// Returns an audited checkpoint-epoch physical recovery receipt from the
    /// same B1 source subsequently used for WAL replay. All four persisted
    /// core families are source-verified; this path never invokes advisor rebuild.
    pub fn open_rowless_authority_with_recovery_policy580(
        path: impl AsRef<std::path::Path>,
        policy: PhysicalRecoveryPolicy,
    ) -> Result<(Self, PhysicalRecoveryReport), RuntimeRecoveryError> {
        Self::open_rowless_authority_with_recovery_policy_and_notifier580(
            path, policy, Arc::new(InProcessRevisionPublicationNotifier::default()),
        )
    }

    pub fn open_rowless_authority_with_recovery_scope591(
        path: impl AsRef<std::path::Path>,
        policy: PhysicalRecoveryPolicy,
    ) -> Result<(Self, RowlessRecoveryScope591), RuntimeRecoveryError> {
        Self::open_rowless_authority_with_recovery_scope_and_notifier591(
            path, policy, Arc::new(InProcessRevisionPublicationNotifier::default()),
        )
    }

    pub fn open_rowless_authority_with_recovery_policy_and_notifier580(
        path: impl AsRef<std::path::Path>,
        policy: PhysicalRecoveryPolicy,
        notifier: Arc<dyn RuntimeRevisionPublicationNotifier>,
    ) -> Result<(Self, PhysicalRecoveryReport), RuntimeRecoveryError> {
        Self::open_rowless_authority_with_recovery_scope_and_notifier591(path, policy, notifier)
            .map(|(runtime, scope)| (runtime, scope.checkpoint_artifacts))
    }

    pub fn open_rowless_authority_with_recovery_scope_and_notifier591(
        path: impl AsRef<std::path::Path>,
        policy: PhysicalRecoveryPolicy,
        notifier: Arc<dyn RuntimeRevisionPublicationNotifier>,
    ) -> Result<(Self, RowlessRecoveryScope591), RuntimeRecoveryError> {
        Self::open_rowless_authority_inner1022(path.as_ref(),policy,notifier,false)
    }

    fn open_rowless_authority_inner1022(
        directory:&std::path::Path,
        policy:PhysicalRecoveryPolicy,
        notifier:Arc<dyn RuntimeRevisionPublicationNotifier>,
        custodian:bool,
    )->Result<(Self,RowlessRecoveryScope591),RuntimeRecoveryError>{
        if !custodian {DurableRevisionStore::require_unmanaged_plan_open1022(directory)?;}
    #[cfg(all(test, feature = "allocation-probe"))]
    let phase1037 = crate::allocation_phase1037::Phase::start("cold_published_tail");
        let authority = if custodian {
            DurableRevisionStore::read_published_native_tail381(directory)?
        } else {
            DurableRevisionStore::read_published_native_tail_for_local_open1041(directory)?
        };
        if !custodian {DurableRevisionStore::require_unmanaged_plan_open1022(directory)?;}
    #[cfg(all(test, feature = "allocation-probe"))]
    drop(phase1037);
    #[cfg(all(test, feature = "allocation-probe"))]
    let phase1037 = crate::allocation_phase1037::Phase::start("cold_specs");
        let registry = authority.registry().clone();
        let specs = authority
            .materializations()
            .iter()
            .map(|spec| RuntimeMaterializationSpec {
                id: spec.id,
                query: spec.query.clone(),
            })
            .collect::<Vec<_>>();
    #[cfg(all(test, feature = "allocation-probe"))]
    drop(phase1037);
    #[cfg(all(test, feature = "allocation-probe"))]
    let phase1037 = crate::allocation_phase1037::Phase::start("cold_checkpoint_bundle_total");
        let (checkpoint, origins) =
            recover_checkpoint_bundle_with_origins382(directory, &specs, &registry, authority.causal_output_checkpoint416(), Some((authority.physical_artifact_specs(), authority.artifact_cores())), Some(policy))?;
    #[cfg(all(test, feature = "allocation-probe"))]
    drop(phase1037);
    #[cfg(all(test, feature = "allocation-probe"))]
    let phase1037 = crate::allocation_phase1037::Phase::start("cold_report_origins");
        let report = certified_rowless_recovery_report580(
            &checkpoint.physical, authority.physical_artifact_specs(), authority.artifact_cores(),
        )?;
        let checkpoint_semantic = checkpoint.revision.clone();
        let checkpoint_source = Arc::new(IssuedPhysicalCheckpoint372 {
            root: Arc::clone(&checkpoint.physical),
            semantic_context: checkpoint.revision.semantic_context().clone(),
        });
        let mut births = CheckpointCarrierOrigins382::from_admitted389(
            Arc::clone(&checkpoint.physical),
            origins,
        )?;
        let checkpoint_births = births.clone();
        let projected_checkpoint_root = Arc::clone(&checkpoint.physical);
    #[cfg(all(test, feature = "allocation-probe"))]
    drop(phase1037);
    #[cfg(all(test, feature = "allocation-probe"))]
    let phase1037 = crate::allocation_phase1037::Phase::start("cold_replay");
        let root = replay_native_relation_wal_inner381(
            checkpoint,
            authority.scan(),
            &registry,
            Some(&authority),
            Some(&mut births),
        )?;
        let matching_checkpoint_head = root.revision_id() == checkpoint_semantic.id()
            && Arc::ptr_eq(&root.physical, &projected_checkpoint_root);
        let directory_rebind590 = !matching_checkpoint_head
            && certify_deferred_head_rebind590(
                checkpoint_semantic.semantic_context(), &root, authority.scan(),
                &report.deferred_advisor_artifacts(), &registry,
            );
    #[cfg(all(test, feature = "allocation-probe"))]
    drop(phase1037);
    #[cfg(all(test, feature = "allocation-probe"))]
    let phase1037 = crate::allocation_phase1037::Phase::start("cold_writable_store");
        let mut store = authority.into_writable_store382(checkpoint_semantic.clone(), checkpoint_source)?;
        certify_replay_archive_import_h0003(&store)?;
        if !report.skipped_estimated_byte_budget.is_empty() {
            let projected_source = Arc::new(IssuedHeadLineage458 {
                rows: IssuedPhysicalCheckpoint372 {
                    root: Arc::clone(&projected_checkpoint_root),
                    semantic_context: checkpoint_semantic.semantic_context().clone(),
                },
                births: checkpoint_births,
                artifact_cores: projected_checkpoint_root.durable_artifact_cores176()?,
                original_verified_cut587: None,
            });
            store.adopt_verified_advisor_projection585(
                projected_source,
                projected_checkpoint_root.durable_physical_artifact_specs176(),
                projected_checkpoint_root.durable_artifact_cores176()?,
            )?;
        }
        if store.requires_recovery() || store.durable_head() != root.revision_id() {
            return Err(RuntimeRecoveryError::DurableHeadMismatch);
        }
    #[cfg(all(test, feature = "allocation-probe"))]
    drop(phase1037);
    #[cfg(all(test, feature = "allocation-probe"))]
    let phase1037 = crate::allocation_phase1037::Phase::start("cold_retained_gamma");
        let mut root = root;
        restore_retained_gamma_from_durable661(&mut root, &mut store, &registry, true,
            |_, _, _, _| Ok(()),
        )?;
    #[cfg(all(test, feature = "allocation-probe"))]
    drop(phase1037);
    #[cfg(all(test, feature = "allocation-probe"))]
    let phase1037 = crate::allocation_phase1037::Phase::start("cold_finalize");
        let verified_head_rebind590 = matching_checkpoint_head || directory_rebind590;
        let generation = store.generation();
        let head_revision591 = root.revision_id();
        let cell = RuntimeRevisionCell::new(root);
        let rowless_deferred_authority589 = if verified_head_rebind590 {
            RowlessDeferredAuthority589::issue(&cell, &report, generation)?
        } else { None };
        let head_bound_deferred_intent = rowless_deferred_authority589.as_ref()
            .map_or_else(Vec::new, |permit| permit.recipes.clone());
    #[cfg(all(test, feature = "allocation-probe"))]
    drop(phase1037);
        Ok((Self {
            cell,
            durability: Arc::new(DurableAdmission1090::new(store)),
            registry,
            revision_publication: notifier,
            schema_bridge_cache: Mutex::new(CurrentSchemaBridgeCache::default()),
            rowless_births: Mutex::new(Some(births)),
            rowless_deferred_authority589,
            strict_serving_authority1023: None,
        }, RowlessRecoveryScope591 {
            checkpoint_revision: checkpoint_semantic.id(),
            head_revision: head_revision591,
            checkpoint_artifacts: report,
            head_bound_deferred_intent,
        }))
    }

    pub fn open_single_file_rowless_authority558(
        path: impl AsRef<std::path::Path>,
        encryption: &kernel_durability::StorageEncryption,
    ) -> Result<Self, RuntimeRecoveryError> {
        Self::open_single_file_rowless_authority_with_notifier558(
            path, encryption, Arc::new(InProcessRevisionPublicationNotifier::default()),
        )
    }

    pub fn open_single_file_rowless_authority_with_notifier558(
        path: impl AsRef<std::path::Path>,
        encryption: &kernel_durability::StorageEncryption,
        notifier: Arc<dyn RuntimeRevisionPublicationNotifier>,
    ) -> Result<Self, RuntimeRecoveryError> {
        Self::open_single_file_rowless_authority_with_recovery_policy_and_notifier580(
            path, encryption, PhysicalRecoveryPolicy::default(), notifier,
        ).map(|(runtime, _)| runtime)
    }

    /// Native single-file recovery with a source-issued certificate of all
    /// persisted derivative cores and zero advisor reconstruction work.
    pub fn open_single_file_rowless_authority_with_recovery_policy580(
        path: impl AsRef<std::path::Path>,
        encryption: &kernel_durability::StorageEncryption,
        policy: PhysicalRecoveryPolicy,
    ) -> Result<(Self, PhysicalRecoveryReport), RuntimeRecoveryError> {
        Self::open_single_file_rowless_authority_with_recovery_policy_and_notifier580(
            path, encryption, policy, Arc::new(InProcessRevisionPublicationNotifier::default()),
        )
    }

    pub fn open_single_file_rowless_authority_with_recovery_scope591(
        path: impl AsRef<std::path::Path>,
        encryption: &kernel_durability::StorageEncryption,
        policy: PhysicalRecoveryPolicy,
    ) -> Result<(Self, RowlessRecoveryScope591), RuntimeRecoveryError> {
        Self::open_single_file_rowless_authority_with_recovery_scope_and_notifier591(
            path, encryption, policy, Arc::new(InProcessRevisionPublicationNotifier::default()),
        )
    }

    pub fn open_single_file_rowless_authority_with_recovery_policy_and_notifier580(
        path: impl AsRef<std::path::Path>,
        encryption: &kernel_durability::StorageEncryption,
        policy: PhysicalRecoveryPolicy,
        notifier: Arc<dyn RuntimeRevisionPublicationNotifier>,
    ) -> Result<(Self, PhysicalRecoveryReport), RuntimeRecoveryError> {
        Self::open_single_file_rowless_authority_with_recovery_scope_and_notifier591(
            path, encryption, policy, notifier,
        ).map(|(runtime, scope)| (runtime, scope.checkpoint_artifacts))
    }

    pub fn open_single_file_rowless_authority_with_recovery_scope_and_notifier591(
        path: impl AsRef<std::path::Path>,
        encryption: &kernel_durability::StorageEncryption,
        policy: PhysicalRecoveryPolicy,
        notifier: Arc<dyn RuntimeRevisionPublicationNotifier>,
    ) -> Result<(Self, RowlessRecoveryScope591), RuntimeRecoveryError> {
        Self::open_single_file_rowless_inner1027(path.as_ref(), encryption, policy, notifier, false)
    }

    pub fn open_quiescent_native_backup1027(
        path: impl AsRef<std::path::Path>,
        encryption: &kernel_durability::StorageEncryption,
    ) -> Result<Self, RuntimeRecoveryError> {
        let (runtime, scope) = Self::open_single_file_rowless_inner1027(
            path.as_ref(), encryption, PhysicalRecoveryPolicy::default(),
            Arc::new(InProcessRevisionPublicationNotifier::default()), true,
        )?;
        if scope.checkpoint_revision != scope.head_revision {
            return Err(RuntimeRecoveryError::DurableHeadMismatch);
        }
        Ok(runtime)
    }

    fn open_single_file_rowless_inner1027(
        path: &std::path::Path,
        encryption: &kernel_durability::StorageEncryption,
        policy: PhysicalRecoveryPolicy,
        notifier: Arc<dyn RuntimeRevisionPublicationNotifier>,
        quiescent_backup: bool,
    ) -> Result<(Self, RowlessRecoveryScope591), RuntimeRecoveryError> {
        let phase = crate::allocation_phase1037::Phase::start("cold1059_single_admission");
        let admission = DurableRevisionStore::begin_single_file_native_admission1029(
            path, encryption,
        )?;
        drop(phase);
        let phase = crate::allocation_phase1037::Phase::start("cold1059_single_checkpoint_semantic");
        let provisional = recover_provisional_single_file1084(&admission)?;
        drop(phase);
        let phase = crate::allocation_phase1037::Phase::start("cold1059_single_checkpoint_bind");
        let envelope = &admission;
        let registry = envelope.registry().clone();
        let specs = envelope.materializations().iter().map(|spec| RuntimeMaterializationSpec {
            id: spec.id,
            query: spec.query.clone(),
        }).collect::<Vec<_>>();
        let checkpoint_source = Arc::clone(provisional.candidate());
        let physical = admit_verified_advisor_prefix588(
            Arc::clone(&checkpoint_source), envelope.recipes(), envelope.artifact_cores(),
            &registry, policy,
        )?;
        let original_verified_cut587 = Some(VerifiedCoreCutWitness587::issue(
            &physical, envelope.recipes(), envelope.artifact_cores(),
        )?);
        let report = certified_rowless_recovery_report580(
            &physical, envelope.recipes(), envelope.artifact_cores(),
        )?;
        let mut births = CheckpointCarrierOrigins382::from_provisional_bootstrap1084(
            Arc::clone(&physical), envelope.proposal(),
        )?;
        let source = Arc::new(IssuedHeadLineage458 {
            rows: IssuedPhysicalCheckpoint372 {
                root: Arc::clone(&physical),
                semantic_context: physical.semantic_context().clone(),
            },
            births: births.clone(),
            artifact_cores: physical.durable_artifact_cores176()?,
            original_verified_cut587,
        });
        let generation_view = envelope.checkpoint_generation558().clone();
        let certified = admission.certify1072(source.clone())?;
        let verified = provisional.admit_certified_final_source1084(&source, &certified)?;
        let physical = verified.into_root();
        certify_causal_checkpoint_recovery416(
            &specs, physical.revision(), physical.semantic_context(), &registry,
            certified.causal_checkpoint416(),
        )?;
        let mut checkpoint = RuntimeRevisionBundle::<kernel_revision::RowlessRevisionCandidate>::build_native_checkpoint_from_origins1072(
            certified.semantic().clone(),
            Arc::clone(&physical),
            &specs,
            &registry,
            &births,
        )?;
        if let Some(causal) = certified.causal_checkpoint416() {
            let image = kernel_durability::DurablePhysicalCheckpointImage {
                revision: checkpoint.revision.id(),
                schema_revision: checkpoint.revision.semantic_context().schema.revision,
                relations: checkpoint.physical.durable_physical_images324()?,
            };
            checkpoint.import_causal_checkpoint416(causal, &image, &registry)?;
        }
        drop(phase);
        let phase = crate::allocation_phase1037::Phase::start("cold1059_single_durability_recover");
        let (mut store, scan, evidence) = certified.recover_serving(quiescent_backup)?;
        certify_replay_archive_import_h0003(&store)?;
        drop(phase);
        let phase = crate::allocation_phase1037::Phase::start("cold1059_single_runtime_replay");
        if !report.skipped_estimated_byte_budget.is_empty() {
            let projected_source = Arc::new(IssuedHeadLineage458 {
                rows: IssuedPhysicalCheckpoint372 {
                    root: Arc::clone(&physical),
                    semantic_context: checkpoint.revision.semantic_context().clone(),
                },
                births: births.clone(),
                artifact_cores: physical.durable_artifact_cores176()?,
                original_verified_cut587: None,
            });
            store.adopt_verified_advisor_projection585(
                projected_source,
                physical.durable_physical_artifact_specs176(),
                physical.durable_artifact_cores176()?,
            )?;
        }
        let checkpoint_revision589 = checkpoint.revision_id();
        let root = replay_native_relation_wal_inner381(
            checkpoint, &scan, &registry, Some(&evidence), Some(&mut births),
        )?;
        if store.requires_recovery() || store.durable_head() != root.revision_id() {
            return Err(RuntimeRecoveryError::DurableHeadMismatch);
        }
        store.certify_single_file_checkpoint_generation558(&generation_view)?;
        let matching_checkpoint_head = root.revision_id() == checkpoint_revision589
            && Arc::ptr_eq(&root.physical, &physical);
        let verified_head_rebind590 = matching_checkpoint_head
            || certify_deferred_head_rebind590(
                physical.semantic_context(), &root, &scan,
                &report.deferred_advisor_artifacts(), &registry,
            );
        drop(phase);
        let phase = crate::allocation_phase1037::Phase::start("cold1059_single_retained_gamma");
        let mut root = root;
        restore_retained_gamma_from_durable661(&mut root, &mut store, &registry, true,
            |_, _, _, _| Ok(()),
        )?;
        drop(phase);
        let _phase = crate::allocation_phase1037::Phase::start("cold1059_single_finalize");
        let generation = store.generation();
        let head_revision591 = root.revision_id();
        let cell = RuntimeRevisionCell::new(root);
        let rowless_deferred_authority589 = if verified_head_rebind590 {
            RowlessDeferredAuthority589::issue(&cell, &report, generation)?
        } else { None };
        let head_bound_deferred_intent = rowless_deferred_authority589.as_ref()
            .map_or_else(Vec::new, |permit| permit.recipes.clone());
        Ok((Self {
            cell,
            durability: Arc::new(DurableAdmission1090::new(store)),
            registry,
            revision_publication: notifier,
            schema_bridge_cache: Mutex::new(CurrentSchemaBridgeCache::default()),
            rowless_births: Mutex::new(Some(births)),
            rowless_deferred_authority589,
            strict_serving_authority1023: None,
        }, RowlessRecoveryScope591 {
            checkpoint_revision: checkpoint_revision589,
            head_revision: head_revision591,
            checkpoint_artifacts: report,
            head_bound_deferred_intent,
        }))
    }

    /// Reads the same durable replication membership owned by the WAL-backed
    /// store. No runtime-side replica state or independent checkpoint is kept.
    pub fn replication_membership562(
        &self,
    ) -> Result<Option<kernel_durability::ReplicationMembership>, DurabilityError> {
        let store = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        Ok(store.current_replication_membership().cloned())
    }

    /// Retire exactly one recovered (non-commit-capable) PREPARE through the
    /// canonical WAL. This does not advance the Serving root or compact Γ.
    pub fn retire_recovered_prepare633(
        &self,
        transaction_id: ClientTransactionId,
    ) -> Result<(), DurabilityError> {
        let mut store = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        let key = kernel_durability::DurableTransactionKey::new(
            store.current_idempotency_epoch(), transaction_id,
        );
        store.retire_recovered_prepare633(key)
    }

    /// Changes the replication control-plane authority through the one
    /// canonical durable journal; this does not advance the relation revision.
    pub fn install_replication_membership562(
        &self,
        change: kernel_durability::ReplicationMembershipChange,
    ) -> Result<(), DurabilityError> {
        let mut store = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        store.durably_install_replication_membership(change)
    }

    /// Binds peer identities to externally supplied trust roots inside the
    /// single WAL-backed replication authority; no runtime trust cache exists.
    pub fn install_replication_peer_auth_policy563(
        &self,
        policy: kernel_durability::ReplicationPeerAuthPolicy,
        trust: &kernel_auth::TrustRootSet,
    ) -> Result<(), DurabilityError> {
        let mut store = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        store.durably_install_replication_peer_auth_policy(policy, trust)
    }

    /// Cryptographically verifies and persists peer evidence before any
    /// membership transition may consume its durable quorum vote.
    #[cfg(test)]
    pub fn record_authenticated_replication_peer_evidence563(
        &self,
        trust: &kernel_auth::TrustRootSet,
        signed: kernel_durability::SignedReplicationPeerEvidence,
    ) -> Result<kernel_durability::ReplicationAuthenticationReceipt, DurabilityError> {
        let mut store = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        store.durably_record_authenticated_replication_peer_evidence(trust, signed)
    }

    /// Trusted provisioning of the exact independently configured ordinary lane.
    /// A nonempty or divergent remote lane is not an implicit migration.
    pub fn provision_independent_replication_lane1023(&self,
        client: &kernel_durability::TcpTransportSequenceClient1014,
        receiver: &ed25519_dalek::SigningKey,
    ) -> Result<(), DurabilityError> {
        let mut store = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        store.durably_provision_transport_lane1015(client, receiver)
    }

    /// The ordinary replication ingress uses one independent commit and one
    /// atomic local effect. SourceIssue and historical ACK require their own
    /// exact resource custody; this method cannot accept either as ordinary.
    pub fn commit_independent_replication_transport1023(&self,
        trust: &kernel_auth::TrustRootSet,
        signed: &kernel_durability::SignedReplicationTransportFrame,
        client: &kernel_durability::TcpTransportSequenceClient1014,
        receiver: &ed25519_dalek::SigningKey,
    ) -> Result<(), DurabilityError> {
        let mut store = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        store.durably_commit_replication_transport1015(trust, signed, client, receiver)
    }

    /// Branch publication is durable replication metadata, not a publication of
    /// the unique local Serving revision head.
    pub fn replication_published_branch_head564(
        &self,
        branch: kernel_durability::ReplicationBranchId,
    ) -> Result<Option<kernel_durability::ReplicationBranchHead>, DurabilityError> {
        let store = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        Ok(store.replication_published_branch_head(branch))
    }

    pub fn replication_effect_stage564(
        &self,
        effect: kernel_change::RevisionEffectId,
    ) -> Result<Option<kernel_durability::ReplicationEffectStage>, DurabilityError> {
        let store = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        Ok(store.replication_effect_stage(effect))
    }

    pub fn replicated_effect_digest1044(&self, effect: kernel_change::RevisionEffectId) -> Result<kernel_auth::Sha256Digest, DurabilityError> {
        let store = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        store.replicated_effect_envelope1044(effect).ok_or(DurabilityError::Protocol { offset: 0, reason: "replicated effect not found" })?.vote_digest1044()
    }

    pub fn ingest_replicated_effect564(
        &self,
        envelope: kernel_durability::ReplicatedEffectEnvelope,
    ) -> Result<kernel_durability::ReplicationIngestOutcome, DurabilityError> {
        let mut store = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        store.durably_ingest_replicated_effect(envelope)
    }

    pub fn certify_replicated_effect_quorum564(
        &self,
        certificate: kernel_durability::ReplicationQuorumCertificate,
    ) -> Result<(), DurabilityError> {
        let mut store = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        store.durably_certify_replicated_effect_quorum(certificate)
    }

    pub fn publish_replicated_effect564(
        &self,
        effect: kernel_change::RevisionEffectId,
    ) -> Result<(), DurabilityError> {
        let mut store = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        store.durably_publish_replicated_effect(effect)
    }

    pub fn retire_replication_branch564(
        &self,
        branch: kernel_durability::ReplicationBranchId,
        expected_head: kernel_change::RevisionEffectId,
    ) -> Result<(), DurabilityError> {
        let mut store = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        store.durably_retire_replication_branch(branch, expected_head)
    }

    pub fn snapshot(
        &self,
    ) -> Result<
        RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
        PhysicalExecutionError,
    > {
        self.cell.snapshot()
    }

    /// Only the checkpoint-admitted advisor set for this unchanged head may
    /// resume. A commit, root swap, or durable-generation rotation expires it.
    pub fn resume_verified_deferred_advisor589(
        &self,
        policy: PhysicalRecoveryPolicy,
    ) -> Result<PhysicalRecoveryReport, PhysicalExecutionError> {
        let permit = self.rowless_deferred_authority589.as_ref()
            .ok_or(PhysicalExecutionError::StalePreparedTransition)?;
        let store = self.durability.lock()
            .map_err(|_| PhysicalExecutionError::RuntimeRecoveryRequired)?;
        if store.requires_recovery() || store.generation() != permit.generation {
            return Err(PhysicalExecutionError::StalePreparedTransition);
        }
        self.cell.resume_deferred_physical_recovery(
            &permit.recipes, Some(&permit.source), policy, None, &self.registry,
        )
    }

    pub fn commit_relation_data(
        &self,
        transaction_id: ClientTransactionId,
        mutations: &[RevisionRelationMutation<'_>],
        target_revision: RevisionId,
    ) -> Result<DurableRuntimeCommitReceipt, DurableRuntimeCommitError> {
        self.commit_relation_data_with_policy807(transaction_id, mutations, target_revision, None)
    }

    pub fn commit_relation_data_with_retention807(
        &self,
        transaction_id: ClientTransactionId,
        mutations: &[RevisionRelationMutation<'_>],
        target_revision: RevisionId,
        retention: kernel_durability::RelationDataRetention805,
    ) -> Result<DurableRuntimeCommitReceipt, DurableRuntimeCommitError> {
        self.commit_relation_data_with_policy807(
            transaction_id, mutations, target_revision, Some(retention),
        )
    }

    fn commit_relation_data_with_policy807(
        &self,
        transaction_id: ClientTransactionId,
        mutations: &[RevisionRelationMutation<'_>],
        target_revision: RevisionId,
        retention: Option<kernel_durability::RelationDataRetention805>,
    ) -> Result<DurableRuntimeCommitReceipt, DurableRuntimeCommitError> {
        if mutations.iter().any(|mutation| !mutation.object_field_writes.is_empty()) {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
        let mut store = self.durability.lock().map_err(|_| {
            if let Ok(mut state) = self.cell.root.write() {
                *state = RuntimeRevisionCellState::RecoveryRequired;
            }
            DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
        })?;
        let mut births = self
            .rowless_births
            .lock()
            .map_err(|_| DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned))?;
        let committed = match retention {
            Some(retention) => self.cell.commit_relation_data_retained807(
                transaction_id, mutations, target_revision, &self.registry,
                retention, &mut *store, births.as_mut(),
            ),
            None => self.cell.commit_relation_data_rowless370(
                transaction_id, mutations, target_revision, &self.registry,
                &mut *store, births.as_mut(),
            ),
        };
        committed.map(|receipt| {
            let relations = mutations.iter().map(|m| m.relation).collect::<Vec<_>>();
            self.revision_publication.notify_relations_published(&relations);
            receipt
        })
    }

    pub fn publish_partial_replay_cut_h0016(&self, retention_epoch: u64)
        -> Result<kernel_durability::DurableGenerationReceipt, RuntimeRecoveryError> {
        let mut store = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        let head = self.cell.snapshot()?;
        let candidate = replay_cut_result_h0005(head.root(), &self.registry)?;
        let result = store.publish_partial_replay_cut_h0016(&candidate, retention_epoch,
            replay_partial_retention_h0016);
        if store.requires_recovery() { let _ = self.cell.force_recovery_required(); }
        result.map_err(Into::into)
    }

    /// Acquire durable B1 references in the same native publication as the
    /// independently replayed policy boundary.
    pub fn publish_partial_replay_cut_with_pins1156(&self, retention_epoch: u64,
        requests: &[kernel_durability::NativeBoundaryPinRequest1156],
    ) -> Result<(kernel_durability::DurableGenerationReceipt, Vec<kernel_durability::HistoricalCarrierPinH0018>), RuntimeRecoveryError> {
        let mut store = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        let head = self.cell.snapshot()?;
        let candidate = replay_cut_result_h0005(head.root(), &self.registry)?;
        let result = store.publish_partial_replay_cut_with_pins1156(&candidate, retention_epoch, requests, replay_partial_retention_h0016);
        if store.requires_recovery() { let _ = self.cell.force_recovery_required(); }
        result.map_err(Into::into)
    }

    pub fn publish_partial_replay_cut_with_product_query_pins1165(&self, retention_epoch: u64,
        consumers: &[kernel_types::MaterializationId],
    ) -> Result<(kernel_durability::DurableGenerationReceipt, Vec<kernel_durability::HistoricalCarrierPinH0018>), RuntimeRecoveryError> {
        self.publish_partial_replay_cut_with_product_and_manual_pins1165(retention_epoch,consumers,&[])
    }

    pub fn publish_partial_replay_cut_with_product_and_manual_pins1165(&self,retention_epoch:u64,
        consumers:&[kernel_types::MaterializationId],requests:&[kernel_durability::NativeBoundaryPinRequest1156],
    ) -> Result<(kernel_durability::DurableGenerationReceipt, Vec<kernel_durability::HistoricalCarrierPinH0018>), RuntimeRecoveryError> {
        let invalid=||DurabilityError::Protocol{offset:0,reason:"product query lacks exact boundary coordinate roster"};
        if consumers.is_empty() || consumers.iter().copied().collect::<BTreeSet<_>>().len()!=consumers.len(){return Err(invalid().into());}
        let mut store=self.durability.lock().map_err(|_|DurabilityError::Poisoned)?;
        let head=self.cell.snapshot()?;
        let candidate=replay_cut_result_h0005(head.root(),&self.registry)?;
        let result=store.publish_partial_replay_cut_with_query_roster1160(&candidate,retention_epoch,requests,consumers,
            |archive,receipts,boundary,seam|replay_partial_product1166(archive,receipts,boundary,seam,consumers));
        if store.requires_recovery(){let _=self.cell.force_recovery_required();}
        result.map_err(Into::into)
    }

    #[cfg(test)]
    pub(crate) fn test_publish_partial_product_recut_crash1166(&self,retention_epoch:u64,consumers:&[kernel_types::MaterializationId],point:u8,marker:&std::path::Path)->Result<(),RuntimeRecoveryError>{
        let mut store=self.durability.lock().map_err(|_|DurabilityError::Poisoned)?;
        let head=self.cell.snapshot()?;
        let candidate=replay_cut_result_h0005(head.root(),&self.registry)?;
        let result=store.test_publish_partial_product_recut_crash1166(&candidate,retention_epoch,consumers,
            |archive,receipts,boundary,seam|replay_partial_product1166(archive,receipts,boundary,seam,consumers),point,marker);
        if store.requires_recovery(){let _=self.cell.force_recovery_required();}
        result.map(|_|()).map_err(Into::into)
    }

    pub fn retire_dead_product_query_pins1165(&self)
        -> Result<(Option<kernel_durability::DurableGenerationReceipt>,Vec<kernel_durability::HistoricalCarrierPinH0018>),DurableRuntimeCheckpointError> {
        let mut pins=Vec::new();
        let receipt=self.checkpoint_rowless_inner697(false,Some(NativePinCheckpoint1161::RetireProduct(&mut pins)),#[cfg(test)] None,#[cfg(test)] false,#[cfg(test)] None,#[cfg(test)] false)?;
        Ok((receipt,pins))
    }

    #[cfg(test)]
    pub(crate) fn test_retire_dead_product_query_pins_crash1165(&self,point:u8,marker:&std::path::Path) -> Result<(),DurableRuntimeCheckpointError> {
        let mut pins=Vec::new();
        self.checkpoint_rowless_inner697(false,Some(NativePinCheckpoint1161::RetireProduct(&mut pins)),Some((point,marker)),false,None,false).map(|_|())
    }

    pub fn replace_product_query_boundary_pins1165(&self,generation:u64)
        -> Result<(Option<kernel_durability::DurableGenerationReceipt>,Vec<kernel_durability::HistoricalCarrierPinH0018>),DurableRuntimeCheckpointError> {
        let mut pins=Vec::new();
        let receipt=self.checkpoint_rowless_inner697(false,Some(NativePinCheckpoint1161::ReplaceBoundary(generation,&mut pins)),#[cfg(test)] None,#[cfg(test)] false,#[cfg(test)] None,#[cfg(test)] false)?;
        Ok((receipt,pins))
    }

    #[cfg(test)]
    pub(crate) fn test_replace_product_query_boundary_pins_crash1165(&self,generation:u64,point:u8,marker:&std::path::Path) -> Result<(),DurableRuntimeCheckpointError> {
        let mut pins=Vec::new();
        self.checkpoint_rowless_inner697(false,Some(NativePinCheckpoint1161::ReplaceBoundary(generation,&mut pins)),Some((point,marker)),false,None,false).map(|_|())
    }

    pub fn historical_carrier_pins1156(&self) -> Result<Vec<kernel_durability::HistoricalCarrierPinH0018>, DurabilityError> {
        let store = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        if store.requires_recovery() { return Err(DurabilityError::Poisoned); }
        Ok(store.historical_carrier_pins_h0018().copied().collect())
    }

    pub fn edit_historical_carrier_pins1156(&self, edits: &[kernel_durability::NativeCarrierPinEdit1156])
        -> Result<(kernel_durability::DurableGenerationReceipt, Vec<kernel_durability::HistoricalCarrierPinH0018>), DurableRuntimeCheckpointError> {
        let mut pins = Vec::new();
        let receipt = self.checkpoint_rowless_inner697(false, Some(NativePinCheckpoint1161::Manual(edits, &mut pins)), #[cfg(test)] None,
            #[cfg(test)] false, #[cfg(test)] None, #[cfg(test)] false)?.expect("native reference update rotates");
        Ok((receipt, pins))
    }

    #[cfg(test)]
    pub(crate) fn test_publish_partial_replay_cut_with_pins_crash1156(&self, retention_epoch: u64,
        requests: &[kernel_durability::NativeBoundaryPinRequest1156], point: u8, marker: &std::path::Path,
    ) -> Result<(kernel_durability::DurableGenerationReceipt, Vec<kernel_durability::HistoricalCarrierPinH0018>), RuntimeRecoveryError> {
        let mut store = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        let head = self.cell.snapshot()?;
        let candidate = replay_cut_result_h0005(head.root(), &self.registry)?;
        let result = store.test_publish_partial_replay_cut_with_pins_crash1156(&candidate, retention_epoch,
            requests, replay_partial_retention_h0016, point, marker);
        if store.requires_recovery() { let _ = self.cell.force_recovery_required(); }
        result.map_err(Into::into)
    }

    #[cfg(test)]
    pub(crate) fn test_edit_historical_carrier_pins_crash1156(&self, edits: &[kernel_durability::NativeCarrierPinEdit1156],
        point: u8, marker: &std::path::Path,
    ) -> Result<(kernel_durability::DurableGenerationReceipt, Vec<kernel_durability::HistoricalCarrierPinH0018>), DurableRuntimeCheckpointError> {
        let mut pins = Vec::new();
        let receipt = self.checkpoint_rowless_inner697(false, Some(NativePinCheckpoint1161::Manual(edits, &mut pins)), Some((point, marker)), false, None, false)?.expect("native reference update rotates");
        Ok((receipt, pins))
    }

    #[cfg(test)]
    pub(crate) fn test_publish_partial_replay_cut_crash_h0017(&self, retention_epoch: u64,
        point: u8, marker: &std::path::Path)
        -> Result<kernel_durability::DurableGenerationReceipt, RuntimeRecoveryError> {
        let mut store = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        let head = self.cell.snapshot()?;
        let candidate = replay_cut_result_h0005(head.root(), &self.registry)?;
        let result = store.test_publish_partial_replay_cut_crash_h0017(&candidate, retention_epoch,
            replay_partial_retention_h0016, point, marker);
        if store.requires_recovery() { let _ = self.cell.force_recovery_required(); }
        result.map_err(Into::into)
    }

    /// Original WAL-only retention and inverse Carrier evidence for the
    /// pinned rowless head, without fabricating a full semantic Revision.
    pub fn audit_original_relation_carrier_dependencies807(
        &self,
        retention_epoch: u64,
    ) -> Result<kernel_durability::OriginalRelationCarrierDependencies806, DurabilityError> {
        let snapshot = self.cell.snapshot().map_err(|_| DurabilityError::Protocol {
            offset: 0,
            reason: "retention read requires a pinned rowless head",
        })?;
        let mut store = self.durability.lock().map_err(|_| DurabilityError::Poisoned)?;
        if store.requires_recovery() || snapshot.root().revision.id() != store.durable_head() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "retention rowless head is not the original durable head",
            });
        }
        store.audit_original_relation_carrier_dependencies_by_id807(
            snapshot.root().revision.id(), retention_epoch,
        )
    }

    #[cfg(test)]
    pub(crate) fn cont569_preview_descriptor_for_test(
        &self,
        transaction_id: ClientTransactionId,
        mutations: &[RevisionRelationMutation<'_>],
        target_revision: RevisionId,
    ) -> Result<kernel_durability::DurableRevisionDescriptor, DurableRuntimeCommitError> {
        Ok(self.cell.prepare_relation_volatile369(mutations, target_revision, &self.registry)?
            .durable_descriptor370(transaction_id, mutations, &self.registry, None)?)
    }

    /// Applies a quorum-published remote RelationData effect to the same
    /// source-issued B1 and linear WAL authority as local writes.
    /// Retry identity includes the committed remote effect and branch.
    pub fn adopt_published_remote_relation_data569(
        &self,
        transaction_id: ClientTransactionId,
        formation_revision: RevisionId,
        formation_semantic_revision: kernel_types::SemanticRevision,
        adoption: kernel_durability::DurableRemoteAdoption566,
        mutations: &[RevisionRelationMutation<'_>],
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        if mutations.iter().any(|mutation| !mutation.object_field_writes.is_empty()) {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
        self.commit_current_schema_intent_with_adoption569(
            transaction_id, formation_revision, formation_semantic_revision,
            mutations, &DurableModelDelta::default(), None, None, &[],
            false, None, false, Some(adoption), None, || {},
        )
    }

    /// Publishes a current-head schema-aware relation/non-relation intent from
    /// the admitted physical authority. There is no full target Revision,
    /// retained row catalog, or independently recomputed B1 transition.
    /// Historical schema transport must be certified before this boundary;
    /// a stale formation epoch is rejected rather than silently rebased.
    #[allow(clippy::too_many_arguments)]
    pub fn commit_current_schema_intent411(
        &self,
        transaction_id: ClientTransactionId,
        formation_revision: RevisionId,
        formation_semantic_revision: kernel_types::SemanticRevision,
        mutations: &[RevisionRelationMutation<'_>],
        model_delta: &DurableModelDelta,
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        self.commit_current_schema_intent_guarded432(
            transaction_id, formation_revision, formation_semantic_revision,
            mutations, model_delta, None, None, &[],
        )
    }

    #[cfg(test)]
    pub(crate) fn test_recovered_relation_frame1154(&self, formation: RevisionId,
        mutations: &[RevisionRelationMutation<'_>]) -> Result<(), DurableRuntimeCommitError> {
        let (source, lineage, history) = {
            let store = self.durability.lock_supported1098().map_err(|_| DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned))?;
            let source = self.cell.snapshot()?;
            let births = self.rowless_births.lock().map_err(|_| DurabilityError::Poisoned)
                .map_err(DurableRuntimeCommitError::PrepareDurability)?;
            let lineage = births.as_ref().ok_or(PhysicalExecutionError::InvalidRevisionTransition)?.clone();
            let history = store.revision_transition_records_back_to_bounded1154(formation, source.revision_id(),
                cfmd_allocator::HistoryScratchAllocation, MIGRATION_SUFFIX_RECORDS1090)
                .map_err(DurableRuntimeCommitError::PrepareDurability)?.ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
            (source, lineage, history)
        };
        Self::certify_recovered_relation_frame1154(formation, &source, &lineage, mutations, &history, &self.registry).map(|_| ())
    }

    /// Retry the exact unguarded relation-only intent formed before the
    /// recovered PREPARE's publication source. No live formation is fabricated.
    pub fn retry_original_stale_relation_intent1154(
        &self, transaction_id: ClientTransactionId, formation_revision: RevisionId,
        formation_semantic_revision: kernel_types::SemanticRevision,
        mutations: &[RevisionRelationMutation<'_>],
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        if self.snapshot()?.revision_id() <= formation_revision {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
        self.commit_current_schema_intent_guarded432(
            transaction_id, formation_revision, formation_semantic_revision, mutations,
            &DurableModelDelta::default(),
            Some(kernel_durability::native_unguarded_plan_guard1050(formation_revision)), None, &[],
        )
    }

    /// Reconstruct the original native cohort from the persisted Physical/B1
    /// prefix of an exact recovered PREPARE. Client receipts name the request,
    /// never the source authority. No fresh stale issuance is granted here.
    pub fn retry_original_stale_cohort1163(
        &self, transaction_id: ClientTransactionId, formation_revision: RevisionId,
        formation_semantic_revision: kernel_types::SemanticRevision,
        mutations: &[RevisionRelationMutation<'_>],
        observations: &[kernel_durability::DurableRelationalCausalObservation],
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        let unavailable = || DurableRuntimeCommitError::SchemaAwareTransitionUnavailable { revision: formation_revision };
        if mutations.is_empty() || mutations.iter().any(|mutation| !mutation.object_field_writes.is_empty())
            || observations.is_empty() || observations.windows(2).any(|pair| pair[0].observation_id >= pair[1].observation_id)
            || observations.iter().any(|item| item.observed_revision != formation_revision
                || item.source_transition_epoch != Some(1) || !item.intent_prefix.is_empty()
                || item.forest_cohort_receipt732.is_none_or(|receipt|
                    receipt.native_source1160.is_none() || receipt.semantic_revision != formation_semantic_revision)
                || item.plan_factor_count_commitment700.is_some() || item.multi_root_count_receipt703.is_some()
                || item.mixed_count_sum_receipt707.is_some())
        { return Err(unavailable()); }
        let guard = Some(kernel_durability::native_unguarded_plan_guard1050(formation_revision));
        let client_mutations = canonical_client_relation_mutations1163(mutations)?;
        let (token, read) = {
            let store = self.durability.lock_supported1098().map_err(|_| DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned))?;
            if let Some(committed) = store.transaction_intent(transaction_id) {
                if matches!(committed.borrowed_client_intent(), kernel_durability::DurableClientIntentView::RelationData {
                    semantic_revision, mutations, guard: saved, retention805,
                } if retention805.is_none() && semantic_revision == formation_semantic_revision
                    && mutations == client_mutations.as_slice() && saved == guard)
                    && committed.matches_native_cohort_retry1162(observations)
                { return Ok(DurableRuntimeCommitOutcome::AlreadyCommitted { target_revision: committed.target_revision() }); }
                return Err(DurableRuntimeCommitError::TransactionIdConflict { transaction_id,
                    committed_target: committed.target_revision(), requested_target: formation_revision });
            }
            let (token, descriptor) = store.recovered_native_prepare1154(transaction_id)
                .map_err(DurableRuntimeCommitError::PrepareDurability)?.ok_or_else(unavailable)?;
            if !matches!(&descriptor.intent, kernel_durability::DurableTransactionIntent::RelationData {
                semantic_revision, relation_mutations, client_guard_digest, retention805, ..
            } if retention805.is_none() && *semantic_revision == formation_semantic_revision
                && relation_mutations.as_slice() == client_mutations.as_slice() && *client_guard_digest == guard)
                || !descriptor.intent.causal_observations().is_empty()
                || !descriptor.intent.causal_observation_groups().is_empty()
                || descriptor.intent.relational_causal_observations() != observations
                || !matches!(descriptor.change, kernel_durability::DurableRevisionChange::RelationData { .. })
            { return Err(unavailable()); }
            let read = store.pin_recovered_native_formation1163(token, formation_revision, MIGRATION_SUFFIX_RECORDS1090 as u64)
                .map_err(DurableRuntimeCommitError::PrepareDurability)?;
            (token, read)
        };
        let _phase = cfmd_allocator::AllocationPhase::start("cont1163_recovered_native_formation");
        let material = read().map_err(DurableRuntimeCommitError::PrepareDurability)?;
        let formation = replay_recovered_native_formation1163(&material, formation_revision)
            .map_err(|_| unavailable())?;
        drop(material);
        if formation.source_semantic_context460().revision() != formation_semantic_revision { return Err(unavailable()); }
        let capsules = reconstruct_certified_relational_capsules(formation.root(), observations, &self.registry, None)
            .map_err(|_| unavailable())?;
        if capsules.len() != observations.len() { return Err(unavailable()); }
        let proof = RecoveredNativeCohort1163 { formation: &formation, token, observations, capsules: &capsules };
        let issued = observations.iter().zip(&capsules).map(|(item, (id, capsule))| {
            if item.observation_id != *id { return Err(unavailable()); }
            let capsule = capsule.clone();
            Ok(RuntimeRelationalCausalObservation { observation_id: item.observation_id,
                observed_revision: item.observed_revision, intent_prefix: item.intent_prefix.clone(), capsule,
                plan_factor_count_proof700: None, multi_root_count_proof703: None,
                mixed_count_sum_proof707: None, forest_cohort_receipt732: item.forest_cohort_receipt732 })
        }).collect::<Result<Vec<_>,DurableRuntimeCommitError>>()?;
        self.commit_current_schema_intent_with_adoption569(transaction_id, formation_revision, formation_semantic_revision,
            mutations, &DurableModelDelta::default(), guard, None, &issued, false, None, false, None,
            Some(&proof), || {})
    }

    /// The rowless mixed-data counterpart of `MixedRevisionTransitionRequest`.
    /// The target is not a full semantic Revision: it is the unique successor
    /// of the source-issued Physical/B1 delta and nonrelation model delta.
    /// This method uses the SAME guarded source-intent/WAL admission and does
    /// not offer a full-state retry or a second persistent row owner.
    pub fn commit_mixed_revision_source_issued465(
        &self,
        transaction_id: ClientTransactionId,
        request: &RowlessMixedRevisionTransitionRequest465<'_>,
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        if request.source_revision.raw().checked_add(1).map(RevisionId::new)
            != Some(request.target_revision)
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
        self.commit_current_schema_intent_issued455(
            transaction_id,
            request.source_revision,
            request.source_semantic_revision,
            request.mutations,
            request.model_delta,
            request.client_guard_digest,
            request.guard_observation,
            request.relational_observations,
            false,
            request.source_handle_transport,
            false,
        )
    }

    /// Publishes a certified object Carrier effect against its exact Physical/B1
    /// formation. The effect is normalized and P08-issued by the existing rowless
    /// writer; no semantic Revision target is ever constructed.
    pub fn commit_source_issued_object540(
        &self,
        transaction_id: ClientTransactionId,
        request: &RowlessMixedRevisionTransitionRequest465<'_>,
        formation: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        if request.source_handle_transport.is_some()
            || request.source_revision != formation.source_revision_id460()
            || request.source_semantic_revision != formation.source_semantic_context460().revision()
            || request.source_revision.raw().checked_add(1).map(RevisionId::new)
                != Some(request.target_revision)
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
        self.commit_current_schema_intent_issued455(
            transaction_id,
            request.source_revision,
            request.source_semantic_revision,
            request.mutations,
            request.model_delta,
            request.client_guard_digest,
            request.guard_observation,
            request.relational_observations,
            false,
            Some(SourceHandleTransport508 { formation, coordinates: &[] }),
            true,
        )
    }

    /// Atomically normalizes a schema-authorized DeleteIfUnowned cascade from
    /// the pinned Physical source while preserving the original client intent
    /// as the durable txid identity and the single Carrier as realized effect.
    pub fn commit_current_schema_cascade_intent455(
        &self,
        transaction_id: ClientTransactionId,
        formation_revision: RevisionId,
        formation_semantic_revision: kernel_types::SemanticRevision,
        mutations: &[RevisionRelationMutation<'_>],
        model_delta: &DurableModelDelta,
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        self.commit_current_schema_intent_issued455(
            transaction_id, formation_revision, formation_semantic_revision,
            mutations, model_delta, None, None, &[], true, None, false,
        )
    }

    /// Source-pinned removal-only cascade intent through the shared publisher.
    pub fn commit_source_issued_cascade_i0016(
        &self,
        transaction_id: ClientTransactionId,
        formation: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
        mutations: &[RevisionRelationMutation<'_>],
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        if mutations.is_empty() || mutations.iter().any(|mutation| {
            mutation.delta.removed.is_empty() || !mutation.delta.inserted.is_empty()
                || !mutation.authorization.relation_write || !mutation.object_field_writes.is_empty()
        }) {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
        self.commit_current_schema_intent_issued455(
            transaction_id, formation.revision_id(), formation.source_semantic_context460().revision(),
            mutations, &DurableModelDelta::default(),
            Some(kernel_durability::ClientIntentGuardDigest::canonical(b"cfmd.source-pinned-cascade.i0016")),
            None, &[], true, Some(SourceHandleTransport508 { formation, coordinates: &[] }), false,
        )
    }

    /// Source-pinned mixed cascade with a certified closure at both endpoints.
    pub fn commit_source_issued_mixed_cascade_i0018(
        &self,
        transaction_id: ClientTransactionId,
        formation: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
        mutations: &[RevisionRelationMutation<'_>],
        model_delta: &DurableModelDelta,
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        if !mutations.iter().any(|mutation| !mutation.delta.removed.is_empty())
            || mutations.iter().any(|mutation| !mutation.authorization.relation_write
                || !mutation.object_field_writes.is_empty())
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
        self.commit_current_schema_intent_issued455(
            transaction_id, formation.revision_id(), formation.source_semantic_context460().revision(),
            mutations, model_delta,
            Some(kernel_durability::ClientIntentGuardDigest::canonical(b"cfmd.source-pinned-mixed-cascade.i0018")),
            None, &[], true, Some(SourceHandleTransport508 { formation, coordinates: &[] }), false,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn commit_current_schema_intent_guarded432(
        &self,
        transaction_id: ClientTransactionId,
        formation_revision: RevisionId,
        formation_semantic_revision: kernel_types::SemanticRevision,
        mutations: &[RevisionRelationMutation<'_>],
        model_delta: &DurableModelDelta,
        guard_digest: Option<kernel_durability::ClientIntentGuardDigest>,
        guard: Option<&RuntimeGuardObservationFootprint>,
        relational: &[RuntimeRelationalCausalObservation],
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        self.commit_current_schema_intent_issued455(
            transaction_id, formation_revision, formation_semantic_revision,
            mutations, model_delta, guard_digest, guard, relational, false, None, false,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn commit_current_schema_intent_issued455(
        &self,
        transaction_id: ClientTransactionId,
        formation_revision: RevisionId,
        formation_semantic_revision: kernel_types::SemanticRevision,
        mutations: &[RevisionRelationMutation<'_>],
        model_delta: &DurableModelDelta,
        guard_digest: Option<kernel_durability::ClientIntentGuardDigest>,
        guard: Option<&RuntimeGuardObservationFootprint>,
        relational: &[RuntimeRelationalCausalObservation],
        cascade_issuer: bool,
        source_handle_transport: Option<SourceHandleTransport508<'_>>,
        exact_object_source540: bool,
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        self.commit_current_schema_intent_with_adoption569(
            transaction_id, formation_revision, formation_semantic_revision,
            mutations, model_delta, guard_digest, guard, relational, cascade_issuer,
            source_handle_transport, exact_object_source540, None, None, || {},
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn commit_current_schema_intent_with_adoption569(
        &self,
        transaction_id: ClientTransactionId,
        formation_revision: RevisionId,
        formation_semantic_revision: kernel_types::SemanticRevision,
        mutations: &[RevisionRelationMutation<'_>],
        model_delta: &DurableModelDelta,
        guard_digest: Option<kernel_durability::ClientIntentGuardDigest>,
        guard: Option<&RuntimeGuardObservationFootprint>,
        relational: &[RuntimeRelationalCausalObservation],
        cascade_issuer: bool,
        source_handle_transport: Option<SourceHandleTransport508<'_>>,
        exact_object_source540: bool,
        remote_adoption569: Option<kernel_durability::DurableRemoteAdoption566>,
        recovered_cohort1163: Option<&RecoveredNativeCohort1163<'_>>,
        after_candidate: impl FnOnce(),
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        let guard_digest = guard_digest_with_source_handles508(
            guard_digest, source_handle_transport,
        )?;
        if guard_digest.is_some_and(kernel_durability::ClientIntentGuardDigest::is_atomic_group_guarded1219) { return Err(PhysicalExecutionError::InvalidRevisionTransition.into()); }
        if guard_digest.and_then(kernel_durability::native_unguarded_plan_formation1154)
            .is_some_and(|encoded| encoded != formation_revision)
        { return Err(PhysicalExecutionError::InvalidRevisionTransition.into()); }
        if cascade_issuer && mutations.iter().any(|mutation| {
            !mutation.authorization.relation_write || !mutation.object_field_writes.is_empty()
        }) {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
        if guard.is_some_and(|observation| observation.source_revision() != formation_revision)
            || relational.iter().any(|observation| {
                observation.observed_revision != formation_revision
                    || observation.capsule.revision() != formation_revision
            })
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
        let client_mutations = canonical_client_relation_mutations1163(mutations)?;
        let lock_error = |_| {
            if let Ok(mut state) = self.cell.root.write() {
                *state = RuntimeRevisionCellState::RecoveryRequired;
            }
            DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
        };
        let native_cohort1162 = relational.iter().any(|item| item.forest_cohort_receipt732.is_some_and(|receipt| receipt.native_source1160.is_some()));
        let check_retry = |durability: &kernel_durability::DurableRevisionStore| -> Result<Option<DurableRuntimeCommitOutcome>, DurableRuntimeCommitError> {
            if let Some(committed) = durability.transaction_intent(transaction_id) {
                let match_intent = match committed.borrowed_client_intent() {
                    kernel_durability::DurableClientIntentView::RelationData {
                        semantic_revision, mutations, guard, retention805,
                    } => retention805.is_none() && model_delta.is_empty()
                        && semantic_revision == formation_semantic_revision
                        && mutations == client_mutations.as_slice()
                        && guard == guard_digest,
                    kernel_durability::DurableClientIntentView::MixedRevision {
                        semantic_revision, mutations, delta, guard,
                    } => (cascade_issuer || !model_delta.is_empty())
                        && semantic_revision == formation_semantic_revision
                        && mutations == client_mutations.as_slice()
                        && delta == model_delta && guard == guard_digest,
                    _ => false,
                };
                let match_intent = match_intent && committed.matches_native_cohort_retry1162(
                    &relational.iter().map(durable_relational_causal_observation).collect::<Vec<_>>());
                if match_intent && remote_adoption569.is_some_and(|remote| {
                    !durability.certify_committed_remote_adoption569(
                        transaction_id, committed.target_revision(), remote,
                    )
                }) {
                    return Err(DurableRuntimeCommitError::TransactionIdConflict {
                        transaction_id,
                        committed_target: committed.target_revision(),
                        requested_target: formation_revision,
                    });
                }
                if match_intent {
                    return Ok(Some(DurableRuntimeCommitOutcome::AlreadyCommitted {
                        target_revision: committed.target_revision(),
                    }));
                }
                return Err(DurableRuntimeCommitError::TransactionIdConflict {
                    transaction_id,
                    committed_target: committed.target_revision(),
                    requested_target: formation_revision,
                });
            }
            Ok(None)
        };
        // Classification only depends on the pinned formation schema and
        // intent shape. Do not traverse the prefix while holding the store.
        let prefix_needs_history = source_handle_transport.is_some_and(|transport| {
            migration_reference_prefix_required_i0017(relational, &transport.formation.source_semantic_context460().schema)
        });
        if recovered_cohort1163.is_some_and(|proof| !native_cohort1162
            || proof.formation.revision_id() != formation_revision
            || proof.formation.source_semantic_context460().revision() != formation_semantic_revision
            || source_handle_transport.is_some() || guard.is_some() || !model_delta.is_empty()
            || cascade_issuer || exact_object_source540 || remote_adoption569.is_some()
            || guard_digest != Some(kernel_durability::native_unguarded_plan_guard1050(formation_revision)))
        { return Err(PhysicalExecutionError::InvalidRevisionTransition.into()); }
        let recovered_stale_request1154 = source_handle_transport.is_none()
            && guard_digest == Some(kernel_durability::native_unguarded_plan_guard1050(formation_revision))
            && guard.is_none() && relational.is_empty() && model_delta.is_empty()
            && !cascade_issuer && !exact_object_source540 && remote_adoption569.is_none()
            && !mutations.is_empty() && mutations.iter().all(|m| m.object_field_writes.is_empty());
        // Capture one coherent immutable source and lease identity. Formation
        // has no ticket and unsupported publishers do not close the lease yet.
        let (source, lineage, query_pin, history, lifecycle_history_required, prefix_history_required, recovered_token1154) = {
            let store = self.durability.lock_supported1098().map_err(lock_error)?;
            if let Some(outcome) = check_retry(&store)? { return Ok(outcome); }
            let births = self.rowless_births.lock().map_err(|_| {
                DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
            })?;
            let lineage = births.as_ref().ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
            let source = self.cell.snapshot()?;
            if store.requires_recovery() || store.durable_head() != source.revision_id()
                || !Arc::ptr_eq(&lineage.head, &source.root.physical) {
                return Err(PhysicalExecutionError::StalePreparedTransition.into());
            }
            if native_cohort1162 && source.revision_id() > formation_revision && (
                store.rowless_checkpoint_source_revision().is_none_or(|floor| formation_revision < floor)
                || formation_revision < store.causal_coverage_root()
                || source.revision_id().raw().saturating_sub(formation_revision.raw()) > MIGRATION_SUFFIX_RECORDS1090 as u64
            ) { return Err(DurableRuntimeCommitError::SchemaAwareTransitionUnavailable { revision: formation_revision }); }
            let lifecycle_history_required = source.revision_id() != formation_revision && source_handle_transport.is_some()
                && (cascade_issuer || exact_object_source540);
            let prefix_history_required = source.revision_id() != formation_revision && prefix_needs_history;
            let recovered_token1154 = if (recovered_stale_request1154 || recovered_cohort1163.is_some()) && source.revision_id() > formation_revision {
                let unavailable = || DurableRuntimeCommitError::SchemaAwareTransitionUnavailable { revision: formation_revision };
                let (token, descriptor) = store.recovered_native_prepare1154(transaction_id)
                    .map_err(DurableRuntimeCommitError::PrepareDurability)?.ok_or_else(unavailable)?;
                if !matches!(&descriptor.intent,
                    kernel_durability::DurableTransactionIntent::RelationData {
                        semantic_revision, relation_mutations, client_guard_digest, retention805, ..
                    } if retention805.is_none() && *semantic_revision == formation_semantic_revision
                        && relation_mutations.as_slice() == client_mutations.as_slice() && *client_guard_digest == guard_digest)
                    || !descriptor.intent.causal_observations().is_empty()
                    || !descriptor.intent.causal_observation_groups().is_empty()
                    || if let Some(proof) = recovered_cohort1163 {
                        let expected = relational.iter().map(durable_relational_causal_observation).collect::<Vec<_>>();
                        token != proof.token || proof.observations != expected.as_slice() || descriptor.intent.relational_causal_observations() != expected.as_slice()
                    } else { !descriptor.intent.relational_causal_observations().is_empty() }
                    || !matches!(descriptor.change, kernel_durability::DurableRevisionChange::RelationData { .. })
                { return Err(unavailable()); }
                Some(token)
            } else { None };
            let history = if lifecycle_history_required || prefix_history_required || recovered_token1154.is_some() {
                let records = if recovered_token1154.is_some() {
                    store.revision_transition_records_back_to_bounded1154(formation_revision, source.revision_id(),
                        cfmd_allocator::HistoryScratchAllocation, MIGRATION_SUFFIX_RECORDS1090)
                } else {
                    store.revision_transition_records_back_to_in1053(formation_revision, source.revision_id(), cfmd_allocator::HistoryScratchAllocation)
                };
                Some(records.map_err(DurableRuntimeCommitError::PrepareDurability)?.ok_or(
                    DurableRuntimeCommitError::SchemaAwareTransitionUnavailable { revision: formation_revision },
                )?)
            } else { None };
            (source, lineage.clone(), store.pin_query_preview1118(!model_delta.is_empty() || cascade_issuer || exact_object_source540), history, lifecycle_history_required, prefix_history_required, recovered_token1154)
        };
        if recovered_cohort1163.is_some() && recovered_token1154.is_none() {
            return Err(PhysicalExecutionError::StalePreparedTransition.into());
        }
        let lifecycle_history_i0016 = history.as_ref().filter(|_| lifecycle_history_required);
        let prefix_history_i0017 = history.as_ref().filter(|_| prefix_history_required);
        let source_revision = source.revision_id();
        if exact_object_source540 && !source_handle_transport.is_some_and(|transport| {
            source.source_semantic_context460() == transport.formation.source_semantic_context460()
                && if source_revision == formation_revision {
                    source.same_pinned_physical486(transport.formation)
                        && source.root_version() == transport.formation.root_version()
                } else { lifecycle_history_i0016.is_some() }
        }) {
            return Err(DurableRuntimeCommitError::SchemaAwareTransitionUnavailable {
                revision: formation_revision,
            });
        }
        if source_handle_transport.is_some_and(|transport| {
            transport.formation.source_revision_id460() != formation_revision
        }) {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
        // A source-epoch mutation is reissued only after the complete
        // Γ/nonrelation causal frame is certified against HEAD and again
        // under the WAL writer lock. The original intent stays source-bound.
        let stale_reissue509 = source_revision != formation_revision;
        let recovered_stale_cost1154 = if recovered_token1154.is_some() {
            Some(Self::certify_recovered_relation_frame1154(
                formation_revision, &source, &lineage, mutations,
                history.as_ref().ok_or(PhysicalExecutionError::InvalidRevisionTransition)?, &self.registry,
            )?)
        } else { None };
        if stale_reissue509 && source_handle_transport.is_none() && recovered_stale_cost1154.is_none() {
            return Err(DurableRuntimeCommitError::SchemaAwareTransitionUnavailable {
                revision: formation_revision,
            });
        }
        // Shared full/rowless historical anti-dependency algebra: a stale
        // guard is eligible only when every observed coordinate has no
        // intervening effect. Equal HEAD values do not excuse ABA writes.
        let stale_object_frame_i0014 = stale_reissue509.then(|| source_handle_transport.and_then(|transport|
            stale_object_field_frame_i0014(transport.formation, mutations, model_delta))).flatten();
        let stale_nonrelation_reissue514 = (!cascade_issuer || lifecycle_history_i0016.is_some())
            && (mutations.iter().all(|mutation| mutation.object_field_writes.is_empty())
                || stale_object_frame_i0014.is_some()
                || (exact_object_source540 && lifecycle_history_i0016.is_some()));
        let stale_model_write_guard514 = (stale_reissue509 && stale_nonrelation_reissue514)
            .then(|| source_handle_transport.and_then(|transport| {
                let mut coordinates = source_graph_dependency_coordinates515(
                    model_delta, transport.formation.rowless_revision().non_relation_view());
                if let Some(frame) = &stale_object_frame_i0014 {
                    coordinates.extend(frame.coordinates.iter().cloned());
                }
                RuntimeGuardObservationFootprint::new(formation_revision, coordinates)
            }))
            .flatten();
        if stale_reissue509 {
            for observation in [guard, stale_model_write_guard514.as_ref()].into_iter().flatten() {
                match source.certify_read_dependencies_stable(observation) {
                    Ok(RuntimeTransitionRebaseOutcome::Certified(_)) => {}
                    Ok(RuntimeTransitionRebaseOutcome::Conflict(conflict)) => {
                        return Err(DurableRuntimeCommitError::GuardDependencyConflict(conflict));
                    }
                    Err(_) => {
                        return Err(DurableRuntimeCommitError::SchemaAwareTransitionUnavailable {
                            revision: formation_revision,
                        });
                    }
                }
            }
        }
        let prefix_charge_i0017 = if let Some(history) = prefix_history_i0017 {
            let formation = source_handle_transport.ok_or(PhysicalExecutionError::InvalidRevisionTransition)?.formation;
            let charge = certify_reference_prefix_history_i0017(formation, &source, relational, history)?;
            certify_relational_capsules_against_history_with_charge_i0015(
                relational, source_revision, source.source_semantic_context460(), &self.registry,
                |start, end, relations| source.root().historical.relation_deltas_between511(start, end, relations),
                |revision| source.root().historical.exact_effects.get(&revision).copied(), true,
            )?;
            Some(charge)
        } else {
            if stale_reissue509 && !native_cohort1162 { source.certify_relational_observations_stable511(relational, &self.registry)?; }
            None
        };
        if source.rowless_revision().semantic_context().revision() != formation_semantic_revision
            || (stale_reissue509 && recovered_stale_cost1154.is_none() && !source_handle_transport.is_some_and(|transport| {
                transport.formation.source_revision_id460() == formation_revision
                    && transport.formation.source_semantic_context460()
                        == source.rowless_revision().semantic_context()
                    && stale_nonrelation_reissue514
                    && certify_nonrelation_graph_frame516(
                        transport.formation.rowless_revision().non_relation_view(),
                        source.rowless_revision().non_relation_view(), model_delta,
                    )
            }))
        {
            return Err(DurableRuntimeCommitError::SchemaAwareTransitionUnavailable {
                revision: formation_revision,
            });
        }
        let source_issued_cascade = if cascade_issuer {
            let requested = mutations.iter().map(|mutation| (mutation.relation, mutation.delta))
                .collect::<Vec<_>>();
            Some(source_issued_cascade_transition450(
                source.rowless_revision().semantic_context(),
                source.root().physical.as_ref(),
                &source.rowless_revision().clone_non_relation_state(),
                &requested, model_delta, &self.registry,
            )?)
        } else {
            None
        };
        let stale_lifecycle_charge_i0016 = if let Some(history) = lifecycle_history_i0016 {
            let formation = source_handle_transport.ok_or(PhysicalExecutionError::InvalidRevisionTransition)?.formation;
            if let Some(cascade) = source_issued_cascade.as_ref() {
                let requested = mutations.iter().map(|mutation| (mutation.relation, mutation.delta)).collect::<Vec<_>>();
                Some(certify_stale_cascade_i0016(formation, &source, &lineage, &requested, cascade, model_delta, history, &self.registry)?)
            } else if exact_object_source540 {
                Some(certify_stale_explicit_object_i0016(formation, &source, &lineage, mutations, model_delta, history, &self.registry)?)
            } else { return Err(PhysicalExecutionError::InvalidRevisionTransition.into()); }
        } else { None };
        let issued_cascade_mutations = source_issued_cascade.as_ref().map(|issued| {
            issued.relations.mutations.iter().map(|(relation, delta)| {
                let original = mutations.iter().find(|mutation| mutation.relation == *relation);
                RevisionRelationMutation {
                    relation: *relation,
                    delta,
                    object_field_writes: &[],
                    authorization: original.map_or_else(
                        kernel_durability::DurableRelationAuthorization::default,
                        |mutation| mutation.authorization,
                    ),
                }
            }).collect::<Vec<_>>()
        });
        let original_mutations = mutations;
        let original_model_delta = model_delta;
        let mutations = issued_cascade_mutations.as_deref().unwrap_or(mutations);
        let model_delta = source_issued_cascade.as_ref()
            .map_or(model_delta, |issued| &issued.model_delta);
        let target = source_revision.raw().checked_add(1)
            .map(RevisionId::new)
            .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
        certify_object_annotations1215(&source, mutations, model_delta)?;
        let mut seen = BTreeSet::new();
        let mut residuals = Vec::new();
        for mutation in mutations {
            if !seen.insert(mutation.relation) {
                return Err(PhysicalExecutionError::DuplicateRelationMutation(
                    mutation.relation,
                ).into());
            }
            let relation = mutation.relation;
            let pinned = source.root().physical.pin_relation_epoch307(relation)?;
            let witness = pinned.admitted_b1_source330()?;
            let layout = source.relation_layout(relation).ok_or(
                PhysicalExecutionError::MissingRuntimeRelationBinding(relation),
            )?;
            let reader = source.root().physical.read_relation_epoch320(relation, layout)?;
            let delta = witness.residualize_delta_against_support(
                mutation.delta,
                |position| witness.occurrence_handle_at_position(position)
                    .and_then(|handle| reader.source_row_for_handle356(handle)),
            ).map_err(PhysicalExecutionError::from)?;
            if delta.is_empty() && !mutation.object_field_writes.is_empty() {
                return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
            }
            if !delta.is_empty() {
                residuals.push((
                    relation, delta, mutation.authorization, mutation.object_field_writes,
                ));
            }
        }
        let inverse = if model_delta.is_empty() {
            DurableModelDelta::default()
        } else {
            let non_relation = source.rowless_revision().non_relation_view();
            let inverse = model_delta.complement_from_nonrelation(non_relation);
            if !model_delta.certifies_canonical_pair1063(&inverse, non_relation) {
                return Err(PhysicalExecutionError::LogicalRevisionMutationMismatch.into());
            }
            if std::env::var_os("CFMD_B1051_AUDIT_VMF").is_some() {
                let mut target_non_relation = source.rowless_revision().clone_non_relation_state();
                model_delta.apply_to_nonrelation(target_non_relation.non_relation_mut());
                if DurableModelDelta::between_nonrelation(non_relation, target_non_relation.view()) != *model_delta {
                    return Err(PhysicalExecutionError::LogicalRevisionMutationMismatch.into());
                }
            }
            inverse
        };
        if residuals.is_empty() && model_delta.is_empty() {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
        let mut issued = SourceIssuedSchemaReceipts410 {
            source_root: Arc::clone(&source.root().physical),
            source_identity: source.root().root_identity,
            transitions: BTreeMap::new(),
        };
        for (relation, delta, _, _) in &residuals {
            let pinned = source.root().physical.pin_relation_epoch307(*relation)?;
            let advance = pinned.derive_receipt320(target, delta, &self.registry)?;
            pinned.certify_receipt(target, delta, &advance)?;
            let removed_physical = advance.removed_handles().iter().map(|handle| {
                pinned.source().locations_map().get(handle).copied().ok_or(
                    PhysicalExecutionError::LogicalPhysicalStateMismatch(*relation),
                )
            }).collect::<Result<Vec<_>, _>>()?;
            issued.transitions.insert(*relation, SourceBoundOccurrenceIntent {
                advance,
                removed_physical,
            });
        }
        // The object effect is the actual once-issued P08 Carrier receipt set,
        // not a second reconstruction of the full semantic successor. Retain
        // exact source handles for the final writer-locked authority check.
        let object_carrier_effect541 = if exact_object_source540 {
            Some(SourceIssuedObjectCarrierEffect541::from_p08_receipts(&source, &issued)?)
        } else {
            None
        };
        let realized = residuals.iter().map(|(relation, delta, authorization, field_writes)| {
            RevisionRelationMutation {
                relation: *relation,
                delta,
                object_field_writes: field_writes,
                authorization: *authorization,
            }
        }).collect::<Vec<_>>();
        certify_object_field_receipts1215(&source, mutations, &realized, model_delta, &issued)?;
        let schema = &source.rowless_revision().semantic_context().schema;
        // The existing P08 issuer and canonical realized descriptor certify
        // object field writes and automatically expanded cascade effects.
        // Exact remote RelationData adoption uses the same receipt: the store
        // validates its published envelope, branch, exact projection and sole
        // frontier before invoking admission or appending PREPARE.
        // The immutable source certifies stale anti-dependencies and the
        // descriptor retains and charges nonrelational guard observations.
        // Only admitted row-local relational capsules have a pinned
        // source/history work envelope in this ingress contract.
        let admitted = migration_relational_observations_supported_i0012(relational, schema, source_revision, prefix_charge_i0017.is_some())
            && guard.is_none_or(|guard| guard.joint_groups().iter().all(|group|
                durable_causal_observation_group(group).is_some()))
            && (!stale_reissue509 || (stale_nonrelation_reissue514
                && (!exact_object_source540 || stale_lifecycle_charge_i0016.is_some())))
            && remote_adoption569.is_none_or(|_| {
                !stale_reissue509 && model_delta.is_empty() && !cascade_issuer
                    && !exact_object_source540 && source_handle_transport.is_none()
                    && guard_digest.is_none()
                    && mutations.iter().all(|mutation| mutation.object_field_writes.is_empty())
            });
        // Extended prefixes must also pass canonical capsule reconstruction
        // and the source-bound charge; never open them through another lane.
        if native_cohort1162 && (!admitted || (stale_reissue509 && (guard.is_some() || cascade_issuer
            || exact_object_source540 || !model_delta.is_empty() || remote_adoption569.is_some()
            || source_handle_transport.map_or(recovered_cohort1163.is_none(), |transport| !transport.coordinates.is_empty())
            || mutations.iter().any(|mutation| !mutation.object_field_writes.is_empty())))) {
            // Malformed or unsupported native cohorts are never a reason to
            // revoke a legal migration lease and enter the unrestricted lane.
            return Err(DurableRuntimeCommitError::SchemaAwareTransitionUnavailable { revision: formation_revision });
        }
        if prefix_charge_i0017.is_some() && !admitted {
            return Err(DurableRuntimeCommitError::SchemaAwareTransitionUnavailable { revision: formation_revision });
        }
        if let Some(transport) = source_handle_transport {
            let head = &source;
            let lineage = &lineage;
            // Certify transport against the pinned root and lineage. The
            // publisher rechecks both immutable authorities before PREPARE.
            let object_handles_valid541 = match object_carrier_effect541.as_ref() {
                Some(effect) => effect.certifies_born_against_source(transport.formation)
                    && effect.certifies_born_against_source(head)
                    && certify_source_handles_against_head508(
                        transport.formation, &effect.removed, lineage, head,
                    )? == Some(head.source_revision_id460()),
                None => true,
            };
            if !object_handles_valid541
                || certify_source_handles_against_head508(
                    transport.formation, transport.coordinates, lineage, head,
                )? != Some(head.source_revision_id460())
                // A successful stale lifecycle certificate has already checked
                // every realized class, including all original intent prefixes.
                || (stale_lifecycle_charge_i0016.is_none() && certify_relation_frame_against_head509(
                    transport.formation, original_mutations, lineage, head,
                )? != Some(head.source_revision_id460()))
            {
                return Err(DurableRuntimeCommitError::SchemaAwareTransitionUnavailable {
                    revision: formation_revision,
                });
            }
        }
        let relational_formation = recovered_cohort1163.map(|proof| proof.formation)
            .or_else(|| source_handle_transport.map(|transport| transport.formation));
        let model_transition = (!model_delta.is_empty()).then_some((model_delta, &inverse));
        let mut realized = realized;
        realized.sort_by_key(|mutation| mutation.relation);
        let candidate = (|| {
            let _phase = cfmd_allocator::AllocationPhase::start("exact1108_durable_candidate");
            let prepared = RuntimeRevisionCell::prepare_combined_from_root1108(
                Arc::clone(&source.root), &realized, target, &self.registry, model_transition, Some(&issued),
            )?;
            RuntimeRevisionCell::prepare_native_durable_publication1102(
                prepared, transaction_id, &realized, target, &self.registry, model_transition,
                Some(&lineage), Some(&issued), Some(original_mutations),
                Some(SourceIssuedCausalAuthority432 {
                    guard_digest, guard, relational,
                    formation: relational_formation,
                    recovered_cohort1163,
                }),
                source_issued_cascade.as_ref().map(|issued| (&issued.provenance.0, original_model_delta)),
                remote_adoption569, false, None,
            )
        })();
        let query_preview = match (&candidate, query_pin.filter(|_| admitted)) {
            (Ok(candidate), Some(pin)) => pin.compute_change_i0002(&candidate.expected_change, &source.root().revision, &candidate.prepared.candidate.revision, source_issued_cascade.as_ref().map(|issued| &issued.relations.deleted_objects)),
            _ => None,
        };
        let relational_charge = if admitted && (!relational.is_empty() || stale_object_frame_i0014.is_some() || stale_lifecycle_charge_i0016.is_some() || recovered_stale_cost1154.is_some()) {
            candidate.as_ref().ok().map(|candidate| PreparedRelationalObservationChargeI0012::compute(
                &source, relational_formation, relational, candidate, &self.registry,
                {
                    let mut cost = stale_lifecycle_charge_i0016.unwrap_or_else(|| stale_object_frame_i0014.as_ref().map_or(AdmissionCost1098::default(), |frame| frame.cost));
                    if let Some(recovered) = recovered_stale_cost1154 {
                        cost.coordinates = cost.coordinates.saturating_add(recovered.coordinates);
                        cost.bytes = cost.bytes.saturating_add(recovered.bytes);
                        cost.work = cost.work.saturating_add(recovered.work);
                    }
                    if let Some(prefix) = prefix_charge_i0017 {
                        cost.coordinates = cost.coordinates.saturating_add(prefix.coordinates);
                        cost.bytes = cost.bytes.saturating_add(prefix.bytes);
                        cost.work = cost.work.saturating_add(prefix.work);
                    }
                    cost
                }, prefix_charge_i0017.is_some(),
            )).transpose()?
        } else { None };
        after_candidate();
        let mut store = self.durability.lock_mode1098(admitted).map_err(lock_error)?;
        if let Some(outcome) = check_retry(&store)? { return Ok(outcome); }
        if store.requires_recovery() || store.durable_head() != source_revision {
            return Err(PhysicalExecutionError::StalePreparedTransition.into());
        }
        if let Some(token) = recovered_token1154 {
            if store.recovered_native_prepare1154(transaction_id)
                .map_err(DurableRuntimeCommitError::PrepareDurability)?.map(|(live, _)| live) != Some(token)
            { return Err(PhysicalExecutionError::StalePreparedTransition.into()); }
        }
        if native_cohort1162 && stale_reissue509 && (
            store.rowless_checkpoint_source_revision().is_none_or(|floor| formation_revision < floor)
            || formation_revision < store.causal_coverage_root()
        ) { return Err(PhysicalExecutionError::StalePreparedTransition.into()); }
        if candidate.is_ok() && admitted && !store.install_query_preview1118(query_preview, model_transition.is_some()) {
            return Err(PhysicalExecutionError::StalePreparedTransition.into());
        }
        let mut births = self.rowless_births.lock()
            .map_err(|_| DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned))?;
        let live = births.as_mut().ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
        if !Arc::ptr_eq(&self.cell.snapshot()?.root, &source.root) || !live.same_authority1086(&lineage) {
            return Err(PhysicalExecutionError::StalePreparedTransition.into());
        }
        store.relational_observation_charge_i0012 = relational_charge;
        let result = self.cell.publish_native_durable1102(
            candidate?, &realized, &self.registry, model_transition, &mut store, Some(live),
        );
        drop(births);
        if result.as_ref().is_err_and(admission_exhausted1098) {
            store.park1098();
            return Err(PhysicalExecutionError::StalePreparedTransition.into());
        }
        result.map(|receipt| {
            // Publish a wake ONLY after the single WAL + Physical/B1 head has
            // committed. Retried or conflicting txids returned earlier do not wake.
            let relations = realized.iter().map(|m| m.relation).collect::<Vec<_>>();
            self.revision_publication.notify_relations_published(&relations);
            DurableRuntimeCommitOutcome::Committed(receipt)
        })
    }

    #[cfg(test)]
    pub(crate) fn test_commit_exact_prepared1108(
        &self,
        transaction_id: ClientTransactionId,
        formation_revision: RevisionId,
        formation_semantic_revision: kernel_types::SemanticRevision,
        mutations: &[RevisionRelationMutation<'_>],
        model_delta: &DurableModelDelta,
        after_candidate: impl FnOnce(),
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        self.commit_current_schema_intent_with_adoption569(
            transaction_id, formation_revision, formation_semantic_revision,
            mutations, model_delta, None, None, &[], false, None, false, None, None, after_candidate,
        )
    }

    #[cfg(test)]
    pub(crate) fn cont408_live_birth_for_test(
        &self,
        relation: SemanticId,
        handle: kernel_types::StableRowHandle,
    ) -> Option<RevisionId> {
        self.rowless_births.lock().ok()?.as_ref()?.origin(relation, handle)
    }

    /// Publish a mixed relation/non-relation epoch without constructing a
    /// full FiniteModel or retaining another relation-row owner. Both the
    /// forward model delta and its exact source-issued inverse are required.
    pub fn commit_mixed_data408(
        &self,
        transaction_id: ClientTransactionId,
        mutations: &[RevisionRelationMutation<'_>],
        target_revision: RevisionId,
        model_delta: &DurableModelDelta,
        model_complement: &DurableModelDelta,
    ) -> Result<DurableRuntimeCommitReceipt, DurableRuntimeCommitError> {
        if mutations.iter().any(|mutation| !mutation.object_field_writes.is_empty()) {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
        let mut store = self.durability.lock().map_err(|_| {
            if let Ok(mut state) = self.cell.root.write() {
                *state = RuntimeRevisionCellState::RecoveryRequired;
            }
            DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
        })?;
        let mut births = self.rowless_births.lock()
            .map_err(|_| DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned))?;
        self.cell.commit_combined_data_rowless408(
            transaction_id, mutations, target_revision, &self.registry,
            Some((model_delta, model_complement)), &mut *store, births.as_mut(),
        ).map(|receipt| {
            let relations = mutations.iter().map(|m| m.relation).collect::<Vec<_>>();
            self.revision_publication.notify_relations_published(&relations);
            receipt
        })
    }

}

/// CONT378: a complete checkpoint-epoch physical/B1 bootstrap directly from
/// checksum-verified durable metadata and logical checkpoint bytes. It does
/// not call DurableRevisionStore::open or materialize a semantic Revision.
/// This certifies only the checkpoint epoch, not replay of the WAL tail,
/// non-relation Γ/M successor, or a durable Serving publication.
pub(crate) fn recover_verified_checkpoint_native378(
    directory: impl AsRef<std::path::Path>,
) -> Result<crate::direct_relation_root::VerifiedRecoveryRoot327, RuntimeRecoveryError> {
    let directory = directory.as_ref();
    let envelope = DurableRevisionStore::read_published_checkpoint_bootstrap378(directory)?;
    let provisional = crate::DirectRelationSetRoot::recover_provisional_checkpoint378(
        envelope.proposal(),
        envelope.recipes(),
        &envelope.physical().relations,
        envelope.registry(),
    )?;
    let issued = IssuedPhysicalCheckpoint372 {
        root: Arc::clone(provisional.candidate()),
        semantic_context: envelope.proposal().semantic_context().clone(),
    };
    let image = envelope.verify_source_native_admission390(directory, &issued)?;
    Ok(provisional.admit_native_scan_admission390(image)?)
}

/// Native checkpoint-epoch semantic/physical pair (not a durable Serving seal).
/// The semantic owner contains Γ/M, dense lifecycle and live-reference witnesses
/// but no FiniteModel relation rows. WAL-tail/history/ACK are separate obligations.
pub(crate) struct NativeCheckpointSemanticRecovery379 {
    pub(crate) physical: crate::direct_relation_root::VerifiedRecoveryRoot327,
    pub(crate) semantic: kernel_revision::RowlessRevisionCandidate,
    pub(crate) provenance: crate::direct_relation_root::AdmittedCheckpointLineage389,
}

/// Build *both* checkpoint authorities from one independently verified physical
/// image and its CRC-framed logical checkpoint, without DurableRevisionStore::open.
pub(crate) fn recover_checkpoint_semantic_native379(
    directory: impl AsRef<std::path::Path>,
) -> Result<NativeCheckpointSemanticRecovery379, RuntimeRecoveryError> {
    let directory = directory.as_ref();
    #[cfg(all(test, feature = "allocation-probe"))]
    let phase1037 = crate::allocation_phase1037::Phase::start("cold_bootstrap_envelope");
    let envelope = DurableRevisionStore::read_published_checkpoint_bootstrap378(directory)?;
    let registry = envelope.registry().clone();
    #[cfg(all(test, feature = "allocation-probe"))]
    drop(phase1037);
    #[cfg(all(test, feature = "allocation-probe"))]
    let phase1037 = crate::allocation_phase1037::Phase::start("cold_provisional_physical");
    let provisional = crate::DirectRelationSetRoot::recover_provisional_checkpoint378(
        envelope.proposal(),
        envelope.recipes(),
        &envelope.physical().relations,
        &registry,
    )?;
    let issued = IssuedPhysicalCheckpoint372 {
        root: Arc::clone(provisional.candidate()),
        semantic_context: envelope.proposal().semantic_context().clone(),
    };
    #[cfg(all(test, feature = "allocation-probe"))]
    drop(phase1037);
    #[cfg(all(test, feature = "allocation-probe"))]
    let phase1037 = crate::allocation_phase1037::Phase::start("cold_verify_births");
    let image = envelope.verify_source_native_births390(directory, &issued)?;
    #[cfg(all(test, feature = "allocation-probe"))]
    drop(phase1037);
    #[cfg(all(test, feature = "allocation-probe"))]
    let phase1037 = crate::allocation_phase1037::Phase::start("cold_admit_births");
    let (physical, provenance, non_relation_state) =
        provisional.admit_native_scan_births390(image)?;
    let reader =
        crate::PinnedDirectRelationRead::bind(physical.root().as_ref(), physical.root().revision())
            .map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
    #[cfg(all(test, feature = "allocation-probe"))]
    drop(phase1037);
    #[cfg(all(test, feature = "allocation-probe"))]
    let phase1037 = crate::allocation_phase1037::Phase::start("cold_semantic_build");
    let semantic =
        kernel_revision::RowlessRevisionCandidate::build_checkpoint_from_admitted_source(
            physical.root().revision(),
            physical.root().semantic_context(),
            &registry,
            non_relation_state,
            &reader,
        )?;
    #[cfg(all(test, feature = "allocation-probe"))]
    drop(phase1037);
    if semantic.id() != physical.root().revision()
        || semantic.semantic_context() != physical.root().semantic_context()
    {
        return Err(RuntimeRecoveryError::DurableHeadMismatch);
    }
    Ok(NativeCheckpointSemanticRecovery379 {
        physical,
        semantic,
        provenance,
    })
}

/// Independently recover the single-file checkpoint epoch without an external
/// B1 issuer or a full semantic Revision. The source is provisionally rebuilt
/// from authenticated Physical bytes, then a second authenticated checkpoint
/// traversal certifies exact rows, handles and Carrier birth coordinates.
/// This is a checkpoint-only certificate; it does not admit the WAL tail.
pub(crate) fn recover_checkpoint_semantic_single_file555(
    path: impl AsRef<std::path::Path>,
    encryption: &kernel_durability::StorageEncryption,
) -> Result<NativeCheckpointSemanticRecovery379, RuntimeRecoveryError> {
    let mut admission = DurableRevisionStore::begin_single_file_native_admission1029(path, encryption)?;
    recover_checkpoint_semantic_single_file_pinned1029(&mut admission)
}

fn recover_checkpoint_semantic_single_file_pinned1029(
    admission: &mut kernel_durability::SingleFileNativeAdmission1029,
) -> Result<NativeCheckpointSemanticRecovery379, RuntimeRecoveryError> {
    let registry = admission.registry().clone();
    let (physical, provenance, non_relation_state) = recover_checkpoint_physical_single_file1072(admission)?;
    let reader = crate::PinnedDirectRelationRead::bind(
        physical.root().as_ref(), physical.root().revision(),
    ).map_err(|_| PhysicalExecutionError::InvalidRevisionTransition)?;
    let semantic = kernel_revision::RowlessRevisionCandidate::build_checkpoint_from_admitted_source(
        physical.root().revision(), physical.root().semantic_context(),
        &registry, non_relation_state, &reader,
    )?;
    if semantic.id() != physical.root().revision()
        || semantic.semantic_context() != physical.root().semantic_context()
    {
        return Err(RuntimeRecoveryError::DurableHeadMismatch);
    }
    Ok(NativeCheckpointSemanticRecovery379 {
        physical,
        semantic,
        provenance,
    })
}


fn recover_checkpoint_physical_single_file1072(
    admission: &mut kernel_durability::SingleFileNativeAdmission1029,
) -> Result<(
    crate::direct_relation_root::VerifiedRecoveryRoot327,
    crate::direct_relation_root::AdmittedCheckpointLineage389,
    kernel_model::ModelNonRelationState,
), RuntimeRecoveryError> {
    let provisional = recover_provisional_single_file1084(admission)?;
    let issued = IssuedPhysicalCheckpoint372 {
        root: Arc::clone(provisional.candidate()),
        semantic_context: admission.proposal().semantic_context().clone(),
    };
    let phase = cfmd_allocator::AllocationPhase::start("cold1072_birth_scan");
    let image = admission.verify_births(&issued)?;
    let (physical, provenance, non_relation_state) =
        provisional.admit_native_scan_births390(image)?;
    drop(phase);
    Ok((physical, provenance, non_relation_state))
}


fn recover_provisional_single_file1084(
    admission: &kernel_durability::SingleFileNativeAdmission1029,
) -> Result<crate::direct_relation_root::ProvisionalRecoveryRoot378, RuntimeRecoveryError> {
    let _phase = cfmd_allocator::AllocationPhase::start("cold1072_provisional_physical");
    Ok(crate::DirectRelationSetRoot::recover_provisional_checkpoint378(
        admission.proposal(), admission.recipes(),
        &admission.physical().relations, admission.registry(),
    )?)
}

/// Independently issued cold Physical/B1 plus the *same* writable single-file
/// durability owner. A recovered WAL tail is returned for separate Serving
/// replay; this boundary never publishes a runtime revision cell.
pub(crate) struct ColdWritableSingleFileCheckpoint556 {
    pub(crate) physical: crate::direct_relation_root::VerifiedRecoveryRoot327,
    pub(crate) semantic: kernel_revision::RowlessRevisionCandidate,
    pub(crate) births: CheckpointCarrierOrigins382,
    pub(crate) store: DurableRevisionStore,
    pub(crate) scan: kernel_durability::RecoveryScan,
}

pub(crate) fn recover_writable_single_file_checkpoint556(
    path: impl AsRef<std::path::Path>,
    encryption: &kernel_durability::StorageEncryption,
) -> Result<ColdWritableSingleFileCheckpoint556, RuntimeRecoveryError> {
    let admission = DurableRevisionStore::begin_single_file_native_admission1029(path, encryption)?;
    let provisional = recover_provisional_single_file1084(&admission)?;
    let envelope = &admission;
    let original = Arc::clone(provisional.candidate());
    let root = recover_checkpoint_artifact_cores578(
        Arc::clone(&original), envelope.recipes(), envelope.artifact_cores(),
        envelope.registry(),
        false,
    )?;
    let births = CheckpointCarrierOrigins382::from_provisional_bootstrap1084(
        Arc::clone(&root), envelope.proposal(),
    )?;
    let source = Arc::new(IssuedHeadLineage458 {
        rows: IssuedPhysicalCheckpoint372 {
            root: Arc::clone(&root),
            semantic_context: root.semantic_context().clone(),
        },
        births: births.clone(),
        artifact_cores: root.durable_artifact_cores176()?,
        original_verified_cut587: None,
    });
    let generation_view = envelope.checkpoint_generation558().clone();
    let certified = admission.certify1072(source.clone())?;
    let physical = provisional.admit_certified_final_source1084(&source, &certified)?;
    let semantic = certified.semantic().clone();
    let (mut store, scan) = certified.recover(false)?;
    store.certify_single_file_checkpoint_generation558(&generation_view)?;
    if !store.has_rowless_checkpoint_authority()
        || store.durable_head() != scan.durable_revision()
        || semantic.id() != scan.base_revision()
        || root.revision() != semantic.id()
    {
        return Err(RuntimeRecoveryError::DurableHeadMismatch);
    }
    Ok(ColdWritableSingleFileCheckpoint556 {
        physical, semantic, births, store, scan,
    })
}

#[cfg(test)]
impl RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate> {
    pub(crate) fn cont381_exact_effect_count(&self, source: RevisionId) -> usize {
        self.historical.exact_effect_count_after(source)
    }
    pub(crate) fn cont394_rejects_historical_source(
        &self,
        observation: kernel_durability::DurableRelationalCausalObservation,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> bool {
        matches!(
            reconstruct_certified_relational_capsules(self, &[observation], registry, None),
            Err(RuntimeRecoveryError::Durability(
                DurabilityError::Protocol { .. }
            ))
        )
    }

    pub(crate) fn cont395_rejects_unadmitted_epoch(
        &self,
        observation: kernel_durability::DurableRelationalCausalObservation,
        registry: &kernel_semantics::SemanticRegistry,
        tail: &kernel_durability::PublishedNativeTail381,
    ) -> bool {
        matches!(
            reconstruct_certified_relational_capsules(self, &[observation], registry, Some(tail)),
            Err(RuntimeRecoveryError::BaseRevisionMismatch)
                | Err(RuntimeRecoveryError::Durability(
                    DurabilityError::Protocol { .. }
                ))
        )
    }

    pub(crate) fn cont664_relational_capsule_at(
        &self,
        target_revision: RevisionId,
        observation_id: u32,
    ) -> Option<RelCausalCapsule> {
        let effect_id = *self.historical.exact_effects.get(&target_revision)?;
        self.cont394_relational_capsule(effect_id, observation_id)
    }

    pub(crate) fn cont394_relational_capsule(
        &self,
        effect_id: u128,
        observation_id: u32,
    ) -> Option<RelCausalCapsule> {
        let key = RuntimeRelationalObservationRef {
            effect_id,
            observation_id,
        };
        let indexed = self.historical.relational_observations.get(&key)?;
        self.historical
            .relational_capsules
            .get(&indexed.capsule_ref)
            .cloned()
    }

    pub(crate) fn test_retained_relational_capsule_i0014(
        &self, epoch: RevisionId, effect_id: u128, observation_id: u32,
    ) -> Option<RelCausalCapsule> {
        let index = &self.historical.retained_schema_epochs.get(&epoch)?.index;
        let reference = RuntimeRelationalObservationRef { effect_id, observation_id };
        let indexed = index.relational_observations.get(&reference)?;
        index.relational_capsules.get(&indexed.capsule_ref).cloned()
    }

    pub(crate) fn cont386_causal_observation(
        &self,
        coordinate: &RuntimeHistoryCoordinate,
        epoch: RevisionId,
    ) -> Option<(u128, Option<Value>, usize)> {
        self.historical
            .observations
            .get(coordinate)?
            .get(&epoch)
            .map(|entry| {
                (
                    entry.effect_id,
                    entry.exact_value.clone(),
                    entry.joint_group_ids.len(),
                )
            })
    }
}

/// Converts the native checkpoint's independently admitted pair to a complete
/// process-local Serving candidate, including materialized observations and
/// support history. WAL continuation is NOT implicitly certified here.
pub(crate) fn recover_checkpoint_bundle_native380(
    directory: impl AsRef<std::path::Path>,
    specs: &[RuntimeMaterializationSpec],
) -> Result<RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>, RuntimeRecoveryError>
{
    let directory = directory.as_ref();
    let envelope = DurableRevisionStore::read_published_checkpoint_bootstrap378(directory)?;
    let registry = envelope.registry().clone();
    recover_checkpoint_bundle_with_origins382(directory, specs, &registry, envelope.causal_output_checkpoint416(), None, None).map(|(root, _)| root)
}


pub(crate) fn certify_causal_checkpoint_recovery415(
    specs: &[RuntimeMaterializationSpec],
    checkpoint_revision: RevisionId,
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<(), RuntimeRecoveryError> {
    certify_causal_checkpoint_recovery416(specs, checkpoint_revision, context, registry, None)
}

pub(crate) fn certify_causal_checkpoint_recovery416(
    specs: &[RuntimeMaterializationSpec],
    checkpoint_revision: RevisionId,
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
    causal: Option<&kernel_durability::DurableCausalCheckpoint416>,
) -> Result<(), RuntimeRecoveryError> {
    for spec in specs {
        if (spec.query.causal_identity_sources414().is_none()
            && kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(&spec.query,context).is_none())
            || (matches!(&spec.query, kernel_query::RelExpr::Difference { .. }) && !kernel_query::WorkloadSelectedObservationPlan::certifies_lazy_bag_shape1123(&spec.query, context)) {
            continue;
        }
        let result_type = spec.query.typecheck(context, registry)
            .map_err(|_| RuntimeRecoveryError::Runtime(PhysicalExecutionError::UnsupportedPhysicalPlan))?;
        // A certified paired exact-I64 Γ producer reconstructs its output
        // from the physical source and birth authority, not from the generic
        // chronological materializer. Do not reject that unrelated path.
        let separately_certified_pair = matches!(spec.query, kernel_query::RelExpr::AntiJoin { .. })
            && specs.iter().any(|candidate| {
                candidate.id != spec.id
                    && kernel_query::gamma_primary_cfmd::GammaPrimaryCarrierFrame::compile_pair(
                        checkpoint_revision, &spec.query, &candidate.query, context, registry,
                    ).is_ok_and(|pair| pair.is_some())
            });
        if matches!(result_type.semantics, kernel_schema::RelationSemantics::Bag { .. })
            && !separately_certified_pair
            && !causal.is_some_and(|bundle| bundle.revision == checkpoint_revision
                && bundle.images.iter().any(|image| image.materialization == spec.id)) {
            return Err(RuntimeRecoveryError::Runtime(
                PhysicalExecutionError::UnsupportedPhysicalPlan,
            ));
        }
    }
    Ok(())
}

/// All persisted advisor cores are checked against B1 before selection. The
/// reverse-eviction policy retains the lowest-identity prefix. Candidate
/// materialization is incremental; the first exceeding candidate is discarded
/// and every later, already verified, advisor core remains unmaterialized.
fn admit_verified_advisor_prefix588(
    source: Arc<crate::DirectRelationSetRoot>,
    recipes: &[kernel_durability::DurablePhysicalArtifactSpec],
    cores: &[kernel_durability::DurableArtifactCore],
    registry: &kernel_semantics::SemanticRegistry,
    policy: PhysicalRecoveryPolicy,
) -> Result<Arc<crate::DirectRelationSetRoot>, RuntimeRecoveryError> {
    use kernel_durability::DurablePhysicalArtifactSpec as Spec;
    let mut physical = source;
    let mut advisor = Vec::new();
    let mut used = 0_usize;
    for recipe in recipes {
        if matches!(recipe, Spec::RelationLayout { .. }) {
            continue;
        }
        let core = crate::recovery::matching_durable_artifact_core(
            recipe, cores, physical.revision(),
        ).ok_or(PhysicalExecutionError::PhysicalTypeMismatch)?;
        used += 1;
        if !crate::recovery::durable_physical_artifact_is_advisor_managed(recipe) {
            physical = recover_checkpoint_artifact_cores578(
                physical, std::slice::from_ref(recipe),
                std::slice::from_ref(core), registry, false,
            )?;
            continue;
        }
        let identity = match recipe {
            Spec::I64Index { relation, key_column, equivalence, .. } => {
                let leaf = physical.relation(*relation).ok_or(
                    PhysicalExecutionError::MissingRuntimeRelationBinding(*relation),
                )?;
                crate::UnifiedArtifactId::I64Index(crate::I64IndexBinding {
                    relation: *relation, layout: leaf.layout(),
                    key_column: *key_column, equivalence: *equivalence,
                })
            }
            Spec::SemanticQuotientFactor { relation, key_parts, .. }
            | Spec::SemanticStatistics { relation, key_parts, .. }
            | Spec::ObservableAtom { relation, key_parts, .. } => {
                let leaf = physical.relation(*relation).ok_or(
                    PhysicalExecutionError::MissingRuntimeRelationBinding(*relation),
                )?;
                let binding = crate::recovery::recovered_semantic_index_binding(
                    *relation, leaf.layout(), key_parts,
                )?;
                match recipe {
                    Spec::SemanticQuotientFactor { .. } =>
                        crate::UnifiedArtifactId::semantic_quotient(binding),
                    Spec::SemanticStatistics { .. } =>
                        crate::UnifiedArtifactId::semantic_cardinality(binding),
                    _ => crate::UnifiedArtifactId::semantic_observable(binding),
                }
            }
            _ => return Err(PhysicalExecutionError::UnsupportedPhysicalPlan.into()),
        };
        advisor.push((identity, recipe, core));
    }
    if used != cores.len() {
        return Err(PhysicalExecutionError::PhysicalTypeMismatch.into());
    }
    advisor.sort_unstable_by(|left, right| left.0.cmp(&right.0));
    let mut last = None;
    let baseline_bytes = physical.estimated_physical_artifact_bytes184()?;
    let mut budget_exhausted = policy.max_advisor_estimated_bytes == 0
        || baseline_bytes > policy.max_total_estimated_bytes
        || (baseline_bytes == policy.max_total_estimated_bytes
            && baseline_bytes != usize::MAX);
    for (identity, recipe, core) in advisor {
        if last.as_ref() == Some(&identity) {
            return Err(PhysicalExecutionError::PhysicalTypeMismatch.into());
        }
        last = Some(identity);
        if budget_exhausted {
            physical.verify_unmaterialized_core586(recipe, core, registry)?;
            continue;
        }
        if physical.advisor_estimated_retained_bytes584()?
            > policy.max_advisor_estimated_bytes
            || physical.estimated_physical_artifact_bytes184()?
                > policy.max_total_estimated_bytes
        {
            budget_exhausted = true;
            physical.verify_unmaterialized_core586(recipe, core, registry)?;
            continue;
        }
        let candidate = recover_checkpoint_artifact_cores578(
            Arc::clone(&physical), std::slice::from_ref(recipe),
            std::slice::from_ref(core), registry, false,
        )?;
        if candidate.advisor_estimated_retained_bytes584()?
            <= policy.max_advisor_estimated_bytes
            && candidate.estimated_physical_artifact_bytes184()?
                <= policy.max_total_estimated_bytes
        {
            physical = candidate;
        } else {
            budget_exhausted = true;
        }
    }
    Ok(physical)
}

/// Reports only persisted derivative cores actually admitted into pinned B1.
/// Native recovery never invokes the advisor; unsupported, missing or forged
/// cores fail closed rather than count as rehydrated.
fn certified_rowless_recovery_report580(
    physical: &Arc<crate::DirectRelationSetRoot>,
    recipes: &[kernel_durability::DurablePhysicalArtifactSpec],
    cores: &[kernel_durability::DurableArtifactCore],
) -> Result<PhysicalRecoveryReport, RuntimeRecoveryError> {
    let mut report = PhysicalRecoveryReport::default();
    let installed = physical.durable_physical_artifact_specs176();
    for recipe in recipes {
        match recipe {
            kernel_durability::DurablePhysicalArtifactSpec::RelationLayout { .. } => {}
            kernel_durability::DurablePhysicalArtifactSpec::I64Index { .. }
            | kernel_durability::DurablePhysicalArtifactSpec::SemanticQuotientFactor { .. }
            | kernel_durability::DurablePhysicalArtifactSpec::SemanticStatistics { .. }
            | kernel_durability::DurablePhysicalArtifactSpec::ObservableAtom { .. } => {
                if crate::recovery::matching_durable_artifact_core(
                    recipe, cores, physical.revision(),
                ).is_none() {
                    return Err(PhysicalExecutionError::PhysicalTypeMismatch.into());
                }
                if installed.contains(recipe) {
                    report.rehydrated.push(recipe.clone());
                } else if crate::recovery::durable_physical_artifact_is_advisor_managed(recipe) {
                    report.skipped_estimated_byte_budget.push(recipe.clone());
                } else {
                    return Err(PhysicalExecutionError::PhysicalTypeMismatch.into());
                }
            }
            _ => return Err(PhysicalExecutionError::UnsupportedPhysicalPlan.into()),
        }
    }
    report.rehydrated.sort();
    report.rehydrated.dedup();
    if report.rehydrated.len() + report.skipped_estimated_byte_budget.len() != cores.len() {
        return Err(PhysicalExecutionError::PhysicalTypeMismatch.into());
    }
    report.total_estimated_bytes_after = physical.estimated_physical_artifact_bytes184()?;
    report.advisor_estimated_bytes = physical.advisor_estimated_retained_bytes584()?;
    Ok(report)
}

/// Checkpoint-only artifact admission into authenticated Physical/B1.
/// All four derivative payload families must match exact source ordinals;
/// no full-state catalog or advisor reconstruction is permitted.
fn recover_checkpoint_artifact_cores578(
    mut physical: Arc<crate::DirectRelationSetRoot>,
    recipes: &[kernel_durability::DurablePhysicalArtifactSpec],
    cores: &[kernel_durability::DurableArtifactCore],
    registry: &kernel_semantics::SemanticRegistry,
    nonmaterializing_advisor586: bool,
) -> Result<Arc<crate::DirectRelationSetRoot>, RuntimeRecoveryError> {
    let mut used = 0_usize;
    for recipe in recipes {
        if nonmaterializing_advisor586
            && crate::recovery::durable_physical_artifact_is_advisor_managed(recipe)
        {
            let core = crate::recovery::matching_durable_artifact_core(
                recipe, cores, physical.revision(),
            ).ok_or(PhysicalExecutionError::PhysicalTypeMismatch)?;
            physical.verify_unmaterialized_core586(recipe, core, registry)?;
            used += 1;
            continue;
        }
        if let kernel_durability::DurablePhysicalArtifactSpec::I64Index {
            relation, key_column, equivalence, ..
        } = recipe {
            let leaf = physical.relation(*relation).ok_or(
                PhysicalExecutionError::MissingRuntimeRelationBinding(*relation),
            )?;
            let binding = crate::I64IndexBinding {
                relation: *relation, layout: leaf.layout(),
                key_column: *key_column, equivalence: *equivalence,
            };
            let core = crate::recovery::matching_durable_artifact_core(
                recipe, cores, physical.revision(),
            ).ok_or(PhysicalExecutionError::PhysicalTypeMismatch)?;
            let kernel_durability::DurableArtifactCore::I64Index {
                keys_by_ordinal, ..
            } = core else { return Err(PhysicalExecutionError::PhysicalTypeMismatch.into()); };
            physical = physical.with_durable_i64_index581(binding, keys_by_ordinal, registry)?;
            used += 1;
            continue;
        }
        if let kernel_durability::DurablePhysicalArtifactSpec::SemanticQuotientFactor {
            relation, key_parts, ..
        } = recipe {
            let leaf = physical.relation(*relation).ok_or(
                PhysicalExecutionError::MissingRuntimeRelationBinding(*relation),
            )?;
            let binding = crate::recovery::recovered_semantic_index_binding(
                *relation, leaf.layout(), key_parts,
            )?;
            let core = crate::recovery::matching_durable_artifact_core(
                recipe, cores, physical.revision(),
            ).ok_or(PhysicalExecutionError::PhysicalTypeMismatch)?;
            let kernel_durability::DurableArtifactCore::SemanticQuotientFactor {
                encoded_keys_by_ordinal, ..
            } = core else { return Err(PhysicalExecutionError::PhysicalTypeMismatch.into()); };
            physical = physical.with_durable_semantic_quotient583(
                binding, encoded_keys_by_ordinal, registry,
            )?;
            used += 1;
            continue;
        }
        if let kernel_durability::DurablePhysicalArtifactSpec::SemanticStatistics {
            relation, key_parts, ..
        } = recipe {
            let leaf = physical.relation(*relation).ok_or(
                PhysicalExecutionError::MissingRuntimeRelationBinding(*relation),
            )?;
            let binding = crate::recovery::recovered_semantic_index_binding(
                *relation, leaf.layout(), key_parts,
            )?;
            let core = crate::recovery::matching_durable_artifact_core(
                recipe, cores, physical.revision(),
            ).ok_or(PhysicalExecutionError::PhysicalTypeMismatch)?;
            let kernel_durability::DurableArtifactCore::SemanticStatistics {
                encoded_keys_by_ordinal, ..
            } = core else { return Err(PhysicalExecutionError::PhysicalTypeMismatch.into()); };
            physical = physical.with_durable_semantic_statistics582(binding, encoded_keys_by_ordinal, registry)?;
            used += 1;
            continue;
        }
        let kernel_durability::DurablePhysicalArtifactSpec::ObservableAtom {
            relation, key_parts, ..
        } = recipe else { continue };
        let leaf = physical.relation(*relation).ok_or(
            PhysicalExecutionError::MissingRuntimeRelationBinding(*relation),
        )?;
        let binding = SemanticIndexBinding {
            relation: *relation,
            layout: leaf.layout(),
            key_parts: key_parts.iter().map(|part| SemanticIndexKeyPart {
                column: part.column,
                equivalence: part.equivalence,
            }).collect(),
        };
        let core = crate::recovery::matching_durable_artifact_core(
            recipe, cores, physical.revision(),
        ).ok_or(PhysicalExecutionError::PhysicalTypeMismatch)?;
        let kernel_durability::DurableArtifactCore::ObservableAtom {
            encoded_keys_by_ordinal, ..
        } = core else { return Err(PhysicalExecutionError::PhysicalTypeMismatch.into()); };
        physical = physical.with_durable_observable193(
            binding, encoded_keys_by_ordinal, registry,
        )?;
        used += 1;
    }
    if used != cores.len() {
        return Err(PhysicalExecutionError::PhysicalTypeMismatch.into());
    }
    // The durable recipe is also the ownership certificate. A core contains
    // the indexed data but intentionally does not encode whether it is an
    // advisor-managed derivative or a fixed manual pin. Reattach that
    // provenance only after every durable core passed source-native admission.
    let mut advisor = physical.advisor_provenance168().clone();
    for recipe in recipes {
        if nonmaterializing_advisor586
            && crate::recovery::durable_physical_artifact_is_advisor_managed(recipe)
        {
            continue;
        }
        let identity = match recipe {
            kernel_durability::DurablePhysicalArtifactSpec::RelationLayout { .. } => continue,
            kernel_durability::DurablePhysicalArtifactSpec::I64Index {
                relation, key_column, equivalence, advisor_managed,
            } => {
                if !advisor_managed { continue; }
                let leaf = physical.relation(*relation).ok_or(
                    PhysicalExecutionError::MissingRuntimeRelationBinding(*relation),
                )?;
                crate::UnifiedArtifactId::I64Index(crate::I64IndexBinding {
                    relation: *relation,
                    layout: leaf.layout(),
                    key_column: *key_column,
                    equivalence: *equivalence,
                })
            }
            kernel_durability::DurablePhysicalArtifactSpec::SemanticQuotientFactor {
                relation, key_parts, advisor_managed,
            }
            | kernel_durability::DurablePhysicalArtifactSpec::SemanticStatistics {
                relation, key_parts, advisor_managed,
            }
            | kernel_durability::DurablePhysicalArtifactSpec::ObservableAtom {
                relation, key_parts, advisor_managed,
            } => {
                if !advisor_managed { continue; }
                let leaf = physical.relation(*relation).ok_or(
                    PhysicalExecutionError::MissingRuntimeRelationBinding(*relation),
                )?;
                let binding = crate::recovery::recovered_semantic_index_binding(
                    *relation, leaf.layout(), key_parts,
                )?;
                match recipe {
                    kernel_durability::DurablePhysicalArtifactSpec::SemanticQuotientFactor { .. } =>
                        crate::UnifiedArtifactId::semantic_quotient(binding),
                    kernel_durability::DurablePhysicalArtifactSpec::SemanticStatistics { .. } =>
                        crate::UnifiedArtifactId::semantic_cardinality(binding),
                    _ => crate::UnifiedArtifactId::semantic_observable(binding),
                }
            }
        };
        if !advisor.insert(identity) {
            return Err(PhysicalExecutionError::PhysicalTypeMismatch.into());
        }
    }
    if advisor != *physical.advisor_provenance168() {
        physical = physical.with_advisor_provenance168(advisor)?;
    }
    Ok(physical)
}

/// Retains only the independently admitted occurrence origins needed to
/// verify WAL old-Carrier epochs, not a copy of checkpoint row payloads.
fn recover_checkpoint_bundle_with_origins382(
    directory: &std::path::Path,
    specs: &[RuntimeMaterializationSpec],
    registry: &kernel_semantics::SemanticRegistry,
    causal: Option<&kernel_durability::DurableCausalCheckpoint416>,
    artifact_source: Option<(&[kernel_durability::DurablePhysicalArtifactSpec], &[kernel_durability::DurableArtifactCore])>,
    policy: Option<PhysicalRecoveryPolicy>,
) -> Result<
    (
        RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,
        crate::direct_relation_root::AdmittedCheckpointLineage389,
    ),
    RuntimeRecoveryError,
> {
    // The physical checkpoint certifies relation rows, not chronological
    // materialization events. Rebuilding a source-identity Bag expression here
    // would fabricate its event order after a compacted WAL history.
    #[cfg(all(test, feature = "allocation-probe"))]
    let phase1037 = crate::allocation_phase1037::Phase::start("cold_checkpoint_semantic_total");
    let recovered = recover_checkpoint_semantic_native379(directory)?;
    #[cfg(all(test, feature = "allocation-probe"))]
    drop(phase1037);
    #[cfg(all(test, feature = "allocation-probe"))]
    let phase1037 = crate::allocation_phase1037::Phase::start("cold_artifacts");
    certify_causal_checkpoint_recovery416(
        specs, recovered.semantic.id(), recovered.semantic.semantic_context(), registry, causal,
    )?;
    let original = Arc::clone(recovered.physical.root());
    let physical = match artifact_source {
        Some((recipes, cores)) => {
            match policy {
                Some(policy) => admit_verified_advisor_prefix588(
                    Arc::clone(&original), recipes, cores, registry, policy,
                )?,
                None => recover_checkpoint_artifact_cores578(
                    Arc::clone(&original), recipes, cores, registry, false,
                )?,
            }
        },
        None => Arc::clone(&original),
    };
    let provenance = recovered.provenance.rebind_artifact_only578(&original, &physical)?;
    #[cfg(all(test, feature = "allocation-probe"))]
    drop(phase1037);
    #[cfg(all(test, feature = "allocation-probe"))]
    let phase1037 = crate::allocation_phase1037::Phase::start("cold_materializations");
    let mut bundle = RuntimeRevisionBundle::<kernel_revision::RowlessRevisionCandidate>::build_native_checkpoint_from_lineage407(
        recovered.semantic,
        physical,
        specs,
        registry,
        &provenance,
    )?;
    #[cfg(all(test, feature = "allocation-probe"))]
    drop(phase1037);
    #[cfg(all(test, feature = "allocation-probe"))]
    let phase1037 = crate::allocation_phase1037::Phase::start("cold_causal_import");
    if let Some(causal) = causal {
        let physical = kernel_durability::DurablePhysicalCheckpointImage {
            revision: bundle.revision.id(),
            schema_revision: bundle.revision.semantic_context().schema.revision,
            relations: bundle.physical.durable_physical_images324()?,
        };
        bundle.import_causal_checkpoint416(causal, &physical, registry)?;
    }
    #[cfg(all(test, feature = "allocation-probe"))]
    drop(phase1037);
    Ok((bundle, provenance))
}

/// Exact in-memory native relation WAL replay over a verified checkpoint
/// bundle. This is a replay *candidate*, not a durable Serving ACK: the caller
/// must independently admit history/materialization specifications and the
/// persisted head before publishing it in the durable runtime.
///
/// Every step consumes the identical B1/physical/Carrier producer used by a
/// normal rowless COMMIT. Equality to the independently persisted Carrier
/// effect is required, so replay cannot silently allocate new occurrence IDs.
pub(crate) fn replay_native_relation_wal380(
    checkpoint: RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,
    scan: &kernel_durability::RecoveryScan,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>, RuntimeRecoveryError>
{
    replay_native_relation_wal_inner381(checkpoint, scan, registry, None, None)
}

/// Native recovery with independently certified WAL and durable causal receipts.
/// This returns a candidate, never an acknowledged or directory-owning root.
pub(crate) fn recover_native_relation_bundle381(
    directory: impl AsRef<std::path::Path>,
) -> Result<RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>, RuntimeRecoveryError>
{
    recover_native_relation_bundle_with_head_check787(directory.as_ref(), None)
        .map(|(root, _)| root)
}

/// A cold, read-only equality oracle for the complete causal head image.
/// Source 416, exact Physical/B1, committed WAL receipts, and Γ are all
/// independently read under the same published-directory exclusion lock.
/// This never authorizes a new issuer or a selective 748 publication.
pub(crate) fn certify_cold_replayed_causal_head787(
    directory: impl AsRef<std::path::Path>,
    candidate: &kernel_durability::DurableCausalCheckpoint416,
) -> Result<usize, RuntimeRecoveryError> {
    recover_native_relation_bundle_with_head_check787(directory.as_ref(), Some(candidate))
        .map(|(_, images)| images)
}

/// A transient, original-receipt-bound observation of one typed Γ pair
/// transition. It owns neither materialization rows nor a WAL copy on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct GammaPairChronologyStep794 {
    pub(crate) receipt: kernel_durability::DurableRevisionEffectRecord,
    pub(crate) anti_before: usize,
    pub(crate) anti_after: usize,
    pub(crate) gamma_before: u128,
    pub(crate) gamma_after: u128,
    pub(crate) physical_before: [u8; 32],
    pub(crate) physical_after: [u8; 32],
    pub(crate) original_rows_before802: Vec<GammaNativeOwner802>,
    pub(crate) original_rows_after802: Vec<GammaNativeOwner802>,
    pub(crate) inverse_obligations802: usize,
}


/// Transient, source-issued inverse preimage: exact B1 handle, original birth,
/// semantic coordinates and raw row, reconstructed from the certified native
/// Physical root rather than a caller-provided inverse or aggregate output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct GammaNativeOwner802 {
    pub(crate) relation: SemanticId,
    pub(crate) handle: kernel_types::StableRowHandle,
    pub(crate) birth: RevisionId,
    pub(crate) coordinates: Vec<kernel_model::CarrierSemanticCoordinate>,
    pub(crate) row: Vec<kernel_model::Value>,
}

fn gamma_pair_native_owners802(
    bundle: &RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,
    lineage: &CheckpointCarrierOrigins382,
) -> Result<Vec<GammaNativeOwner802>, RuntimeRecoveryError> {
    let mut owners = Vec::new();
    for definition in bundle.rowless_revision().semantic_context().schema.relations() {
        let relation = definition.id;
        let leaf = bundle.physical.relation(relation)
            .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
        for handle in leaf.occurrence().iter_occurrence_handles_in_logical_order() {
            let row = leaf.row(handle).ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
            let birth = lineage.origin(relation, handle)
                .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
            let coordinates = lineage.coordinates458(relation, handle)
                .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
            if birth > bundle.revision_id() {
                return Err(RuntimeRecoveryError::BaseRevisionMismatch);
            }
            owners.push(GammaNativeOwner802 {
                relation, handle, birth, coordinates: coordinates.to_vec(), row,
            });
        }
    }
    Ok(owners)
}

/// A source-relative proof of an exact per-epoch inverse, including removed
/// raw payloads and reused physical handles. This is read-only, with no
/// selective-retirement authority: the old preimages must remain available.
fn gamma_pair_inverse_step802(
    before: &[GammaNativeOwner802],
    after: &[GammaNativeOwner802],
) -> Result<(), RuntimeRecoveryError> {
    let invalid = || RuntimeRecoveryError::BaseRevisionMismatch;
    let mut old = BTreeMap::new();
    let mut current = BTreeMap::new();
    for owner in before {
        if old.insert((owner.relation, owner.handle), owner).is_some() {
            return Err(invalid());
        }
    }
    for owner in after {
        if current.insert((owner.relation, owner.handle), owner).is_some() {
            return Err(invalid());
        }
    }
    for (key, source) in &old {
        if let Some(target) = current.get(key) {
            if target.birth != source.birth {
                return Err(invalid());
            }
        }
    }
    // Reverse the inserted owner identities and reinstate *exact* original
    // payloads, births and semantic coordinates for deletions/replacements.
    let mut inverse = current;
    inverse.retain(|key, _| old.contains_key(key));
    for (key, source) in &old {
        inverse.insert(*key, source);
    }
    if inverse != old { return Err(invalid()); }
    Ok(())
}

fn gamma_pair_original_carrier_inverse802(
    descriptor: &kernel_durability::DurableRevisionDescriptor,
    before: &[GammaNativeOwner802],
    after: &[GammaNativeOwner802],
) -> Result<usize, RuntimeRecoveryError> {
    use kernel_durability::DurableRevisionChange as Change;
    use kernel_semantics::CarrierInverseRequirement640 as Requirement;
    let invalid = || RuntimeRecoveryError::BaseRevisionMismatch;
    let carrier = match &descriptor.change {
        Change::RelationData { carrier_effect: Some(effect), .. }
        | Change::MixedRevision { carrier_effect: Some(effect), .. } => effect,
        _ => return Err(invalid()),
    };
    let requirements = carrier.inverse_requirements640().map_err(|_| invalid())?;
    let old = before.iter().map(|row| ((row.relation, row.handle), row))
        .collect::<BTreeMap<_, _>>();
    let new = after.iter().map(|row| ((row.relation, row.handle), row))
        .collect::<BTreeMap<_, _>>();
    if old.len() != before.len() || new.len() != after.len() {
        return Err(invalid());
    }
    let mut retired = BTreeSet::new();
    let mut issued = BTreeSet::new();
    let compare = |carrier: &kernel_model::Carrier,
                   originals: &BTreeMap<_, &GammaNativeOwner802>,
                   birth: RevisionId|
        -> Result<(SemanticId, kernel_types::StableRowHandle), RuntimeRecoveryError> {
        let kernel_model::CarrierOwner::Relation(relation) = carrier.owner()
            else { return Err(invalid()); };
        let key = (relation, carrier.occurrence());
        let exact = originals.get(&key).ok_or_else(invalid)?;
        if exact.birth != birth
            || exact.row.as_slice() != carrier.relation_row().ok_or_else(invalid)?.as_slice()
            || exact.coordinates.as_slice() != carrier.semantic_coordinates()
        {
            return Err(invalid());
        }
        Ok(key)
    };
    for requirement in &requirements {
        match requirement {
            Requirement::Retire { current } => {
                let key = compare(current, &new, current.source_revision())?;
                if !issued.insert(key) || old.contains_key(&key) { return Err(invalid()); }
            }
            Requirement::Reinstate { previous } => {
                let key = compare(previous, &old, previous.source_revision())?;
                if !retired.insert(key) || new.contains_key(&key) { return Err(invalid()); }
            }
            Requirement::Replace { current, previous } => {
                let source = compare(previous, &old, previous.source_revision())?;
                let target = compare(current, &new, previous.source_revision())?;
                if !retired.insert(source) || !issued.insert(target) {
                    return Err(invalid());
                }
            }
        }
    }
    let actually_retired = old.iter().filter(|(key, previous)|
        new.get(key).is_none_or(|next| *next != **previous)
    ).map(|(key, _)| *key).collect::<BTreeSet<_>>();
    let actually_issued = new.iter().filter(|(key, next)|
        old.get(key).is_none_or(|previous| *previous != **next)
    ).map(|(key, _)| *key).collect::<BTreeSet<_>>();
    if retired != actually_retired || issued != actually_issued {
        return Err(invalid());
    }
    Ok(requirements.len())
}

/// Only a structural inverse check on an already original-source-verified
/// chronology. An arbitrary candidate can never certify its own issuer.
pub(crate) fn check_gamma_pair_inverse_shape802(
    steps: &[GammaPairChronologyStep794],
) -> Result<usize, RuntimeRecoveryError> {
    if steps.is_empty() { return Err(RuntimeRecoveryError::BaseRevisionMismatch); }
    for (index, step) in steps.iter().enumerate() {
        if step.receipt.source_revision >= step.receipt.target_revision
            || index > 0 && (step.original_rows_before802 != steps[index - 1].original_rows_after802
                || step.physical_before != steps[index - 1].physical_after
                || step.receipt.source_revision != steps[index - 1].receipt.target_revision)
        {
            return Err(RuntimeRecoveryError::BaseRevisionMismatch);
        }
        gamma_pair_inverse_step802(
            &step.original_rows_before802, &step.original_rows_after802,
        )?;
    }
    Ok(steps.len())
}

/// Read-only, source-relative obligations at one prospective Γ retention cut.
/// It does not issue a retained preimage, authorize raw erasure, or change 748.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct GammaRetainedInverseCut803 {
    pub(crate) boundary_revision: RevisionId,
    pub(crate) expired_created_owners: Vec<GammaNativeOwner802>,
    pub(crate) retained_inverse_needs_expired: Vec<GammaNativeOwner802>,
    pub(crate) expired_owners_still_live: Vec<GammaNativeOwner802>,
}

/// Identify raw owner preimages whose issuer is in a proposed expired prefix,
/// but which must remain available for a later committed inverse. The input
/// must first be reissued from original published/portable native replay;
/// this structural projection alone is never a retention certificate.
fn audit_gamma_retained_inverse_cut_shape803(
    steps: &[GammaPairChronologyStep794],
    expired_steps: usize,
) -> Result<GammaRetainedInverseCut803, RuntimeRecoveryError> {
    let invalid = || RuntimeRecoveryError::BaseRevisionMismatch;
    check_gamma_pair_inverse_shape802(steps)?;
    if expired_steps == 0 || expired_steps >= steps.len() {
        return Err(invalid());
    }
    let source = &steps[0].original_rows_before802;
    let boundary = &steps[expired_steps - 1].original_rows_after802;
    let head = &steps.last().ok_or_else(invalid)?.original_rows_after802;
    let index = |rows: &[GammaNativeOwner802]| -> Result<BTreeMap<_, _>, RuntimeRecoveryError> {
        let mut mapped = BTreeMap::new();
        for row in rows {
            if mapped.insert((row.relation, row.handle), row.clone()).is_some() {
                return Err(invalid());
            }
        }
        Ok(mapped)
    };
    let original = index(source)?;
    let cut = index(boundary)?;
    let final_owners = index(head)?;
    let expired_created = cut.into_iter().filter(|(key, row)|
        original.get(key).is_none_or(|previous| previous != row)
    ).collect::<BTreeMap<_, _>>();
    let mut needs_inverse = BTreeMap::new();
    for step in &steps[expired_steps..] {
        let before = index(&step.original_rows_before802)?;
        let after = index(&step.original_rows_after802)?;
        for (key, source_owner) in &expired_created {
            if before.get(key) == Some(source_owner)
                && after.get(key).is_none_or(|target| *target != *source_owner)
            {
                needs_inverse.insert(*key, source_owner.clone());
            }
        }
    }
    let still_live = expired_created.iter().filter(|(key, row)|
        final_owners.get(key) == Some(row)
    ).map(|(_, row)| row.clone()).collect();
    Ok(GammaRetainedInverseCut803 {
        boundary_revision: steps[expired_steps - 1].receipt.target_revision,
        expired_created_owners: expired_created.into_values().collect(),
        retained_inverse_needs_expired: needs_inverse.into_values().collect(),
        expired_owners_still_live: still_live,
    })
}

fn gamma_pair_physical_commitment801(
    bundle: &RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,
) -> Result<[u8; 32], RuntimeRecoveryError> {
    let images = bundle.physical.durable_physical_images324()
        .map_err(|_| RuntimeRecoveryError::BaseRevisionMismatch)?;
    Ok(crate::recovery::physical_image_commitment740(&images))
}

fn gamma_pair_counts794(
    bundle: &RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,
    anti_id: kernel_types::MaterializationId,
    group_id: kernel_types::MaterializationId,
) -> Result<(usize, u128), RuntimeRecoveryError> {
    if anti_id == group_id || bundle.revision_id() != bundle.physical.revision() {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    let (Some(RuntimeMaterializationState::GammaPrimary(anti)),
         Some(RuntimeMaterializationState::GammaPrimary(group))) =
        (bundle.materialization(anti_id), bundle.materialization(group_id))
    else { return Err(RuntimeRecoveryError::BaseRevisionMismatch); };
    if !Arc::ptr_eq(&anti.frame, &group.frame)
        || anti.frame.revision() != bundle.revision_id()
        || anti.frame.authoritative_views().is_none_or(|views|
            !views.iter().all(|view| view.physical_backed404()))
        || anti.frame.gamma_carrier_reference_count() != 0
    {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    Ok((anti.frame.anti_count(), anti.frame.gamma_count()))
}

/// Pure read-only audit of a published directory: recover exactly the admitted
/// checkpoint B1 + birth lineage, replay the canonical WAL once, and capture
/// both intermediate Γ/Anti values and the original receipt of every step.
/// This is not an issuer, checkpoint, detached archive, or Serving ACK.
pub(crate) fn replay_published_gamma_pair_chronology794(
    directory: impl AsRef<std::path::Path>,
    anti_id: kernel_types::MaterializationId,
    group_id: kernel_types::MaterializationId,
) -> Result<Vec<GammaPairChronologyStep794>, RuntimeRecoveryError> {
    let directory = directory.as_ref();
    let authority = kernel_durability::DurableRevisionStore::read_published_native_tail381(directory)?;
    replay_published_gamma_pair_locked797(directory, &authority, anti_id, group_id)
}

fn replay_published_gamma_pair_locked797(
    directory: &std::path::Path,
    authority: &kernel_durability::PublishedNativeTail381,
    anti_id: kernel_types::MaterializationId,
    group_id: kernel_types::MaterializationId,
) -> Result<Vec<GammaPairChronologyStep794>, RuntimeRecoveryError> {
    let specs = authority.materializations().iter().map(|spec| RuntimeMaterializationSpec {
        id: spec.id, query: spec.query.clone(),
    }).collect::<Vec<_>>();
    let anti = specs.iter().find(|spec| spec.id == anti_id)
        .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
    let group = specs.iter().find(|spec| spec.id == group_id)
        .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
    let (checkpoint, admitted) = recover_checkpoint_bundle_with_origins382(
        directory, &specs, authority.registry(), authority.causal_output_checkpoint416(),
        Some((authority.physical_artifact_specs(), authority.artifact_cores())), None,
    )?;
    if !kernel_query::gamma_primary_cfmd::GammaPrimaryCarrierFrame::compile_pair(
        authority.scan().base_revision(), &anti.query, &group.query,
        checkpoint.rowless_revision().semantic_context(), authority.registry(),
    ).map_err(|_| RuntimeRecoveryError::BaseRevisionMismatch)?.is_some() {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    let mut origins = CheckpointCarrierOrigins382::from_admitted389(
        Arc::clone(&checkpoint.physical), admitted,
    )?;
    let mut previous = gamma_pair_counts794(&checkpoint, anti_id, group_id)?;
    let mut previous_physical = gamma_pair_physical_commitment801(&checkpoint)?;
    let mut previous_owners = gamma_pair_native_owners802(&checkpoint, &origins)?;
    let mut steps = Vec::with_capacity(authority.scan().committed().len());
    let mut observe = |descriptor: &kernel_durability::DurableRevisionDescriptor,
                       bundle: &RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,
                       lineage: &CheckpointCarrierOrigins382|
        -> Result<(), RuntimeRecoveryError> {
        let receipt = authority.receipt(descriptor.target_revision)
            .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
        if !receipt_matches_native_descriptor598(receipt, descriptor)
            || receipt.source_revision != descriptor.source_revision
            || receipt.target_revision != descriptor.target_revision
        {
            return Err(RuntimeRecoveryError::BaseRevisionMismatch);
        }
        let current = gamma_pair_counts794(bundle, anti_id, group_id)?;
        let current_physical = gamma_pair_physical_commitment801(bundle)?;
        let current_owners = gamma_pair_native_owners802(bundle, lineage)?;
        gamma_pair_inverse_step802(&previous_owners, &current_owners)?;
        let inverse_obligations = gamma_pair_original_carrier_inverse802(
            descriptor, &previous_owners, &current_owners,
        )?;
        steps.push(GammaPairChronologyStep794 {
            receipt: receipt.as_ref().clone(),
            anti_before: previous.0, anti_after: current.0,
            gamma_before: previous.1, gamma_after: current.1,
            physical_before: previous_physical,
            physical_after: current_physical,
            original_rows_before802: previous_owners.clone(),
            original_rows_after802: current_owners.clone(),
            inverse_obligations802: inverse_obligations,
        });
        previous = current;
        previous_physical = current_physical;
        previous_owners = current_owners;
        Ok(())
    };
    let head = replay_native_relation_wal_observed794(
        checkpoint, authority.scan(), authority.registry(),
        Some(authority), Some(&mut origins), Some(&mut observe),
    )?;
    if head.revision_id() != authority.scan().durable_revision()
        || steps.len() != authority.scan().committed().len()
    {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    Ok(steps)
}

/// Reissues an exact intermediate native Physical/B1 image from the original
/// published WAL, including original carrier births and the shared Γ/Anti
/// frame. No detached candidate or terminal-state inverse is trusted.
/// This is not an erasure credential or a CPH1 publication.
pub(crate) struct OriginalGammaNativeReplay1048 {
    pub(crate) boundary: kernel_durability::DurablePhysicalCheckpointImage,
    pub(crate) head: kernel_revision::RowlessRevisionCandidate,
    pub(crate) head_physical: kernel_durability::DurablePhysicalCheckpointImage,
    pub(crate) head_causal: Option<kernel_durability::DurableCausalCheckpoint416>,
    pub(crate) source: Arc<dyn kernel_durability::SourceIssuedCheckpointLineage457>,
}

pub(crate) fn issue_original_gamma_native_boundary814(
    archive: &kernel_durability::HistoricalEpochMaterial,
    anti_id: kernel_types::MaterializationId,
    group_id: kernel_types::MaterializationId,
    boundary: RevisionId,
    head: RevisionId,
) -> Result<OriginalGammaNativeReplay1048, RuntimeRecoveryError> {
    let invalid = || RuntimeRecoveryError::BaseRevisionMismatch;
    if archive.recovery_scan().durable_revision() != head
        || archive.recovery_scan().base_revision() >= boundary
        || boundary >= head
    { return Err(invalid()); }
    let chronology = replay_archived_gamma_pair_chronology795(
        archive, anti_id, group_id, head,
    )?;
    let boundary_step = chronology.iter().find(|step|
        step.receipt.target_revision == boundary
    ).ok_or_else(invalid)?;
    if chronology.last().is_none_or(|last| last.receipt.target_revision != head)
        || boundary_step.original_rows_after802.is_empty()
    { return Err(invalid()); }
    let (checkpoint, admitted) = archived_gamma_source_with_lineage795(archive)?;
    let mut origins = CheckpointCarrierOrigins382::from_admitted389(
        Arc::clone(&checkpoint.physical), admitted,
    )?;
    let evidence = archive.certified_native_replay_evidence789(head)?;
    let mut issued = None;
    let mut observe = |descriptor: &kernel_durability::DurableRevisionDescriptor,
                       bundle: &RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,
                       lineage: &CheckpointCarrierOrigins382|
        -> Result<(), RuntimeRecoveryError> {
        if descriptor.target_revision == boundary {
            let counts = gamma_pair_counts794(bundle, anti_id, group_id)?;
            let owners = gamma_pair_native_owners802(bundle, lineage)?;
            let image = kernel_durability::DurablePhysicalCheckpointImage {
                revision: bundle.revision_id(),
                schema_revision: bundle.rowless_revision().semantic_context().schema.revision,
                relations: bundle.physical.durable_physical_images324()?,
            };
            image.validate().map_err(|_| invalid())?;
            if counts != (boundary_step.anti_after, boundary_step.gamma_after)
                || owners != boundary_step.original_rows_after802
                || crate::recovery::physical_image_commitment740(&image.relations)
                    != boundary_step.physical_after
                || issued.replace(image).is_some()
            { return Err(invalid()); }
        }
        Ok(())
    };
    let restored = replay_native_relation_wal_observed794(
        checkpoint, archive.recovery_scan(), archive.semantic_registry(), Some(&evidence),
        Some(&mut origins), Some(&mut observe),
    )?;
    if restored.revision_id() != head
        || gamma_pair_physical_commitment801(&restored)?
            != chronology.last().ok_or_else(invalid)?.physical_after
    { return Err(invalid()); }
    let head_physical = kernel_durability::DurablePhysicalCheckpointImage {
        revision: restored.revision_id(), schema_revision: restored.rowless_revision().semantic_context().schema.revision,
        relations: restored.physical.durable_physical_images324()?,
    };
    let head_causal = restored.durable_causal_checkpoint_source_issued461(&head_physical, archive.semantic_registry())?;
    let root = Arc::clone(&restored.physical);
    let births = origins.rebase_head458(Arc::clone(&root))?;
    let cores = root.durable_artifact_cores176()?;
    let head = restored.rowless_revision().clone();
    let source = Arc::new(IssuedHeadLineage458 {
        rows: IssuedPhysicalCheckpoint372 { root, semantic_context: head.semantic_context().clone() },
        births, artifact_cores: cores, original_verified_cut587: None,
    });
    Ok(OriginalGammaNativeReplay1048 { boundary: issued.ok_or_else(invalid)?, head,
        head_physical, head_causal, source })
}

/// Compare an untrusted proposed Γ chronology to the independently replayed,
/// original receipt-bound native record; never grants publisher authority.
pub(crate) fn certify_published_gamma_pair_chronology794(
    directory: impl AsRef<std::path::Path>,
    anti_id: kernel_types::MaterializationId,
    group_id: kernel_types::MaterializationId,
    candidate: &[GammaPairChronologyStep794],
) -> Result<usize, RuntimeRecoveryError> {
    let actual = replay_published_gamma_pair_chronology794(directory, anti_id, group_id)?;
    if actual.is_empty() || actual != candidate {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    Ok(actual.len())
}

/// Detached, read-only original checkpoint rescan for a typed Gamma pair. The
/// archived *checkpoint* is the source: the end-of-WAL Physical head is never
/// consulted to infer old B1 handles, births or Gamma coordinates. Re-encoding
/// its independently retained logical image does not attest first issuance.
fn archived_gamma_source_with_lineage795(
    archive: &kernel_durability::HistoricalEpochMaterial,
) -> Result<(
    RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,
    crate::direct_relation_root::AdmittedCheckpointLineage389,
), RuntimeRecoveryError> {
    let original_bytes = kernel_durability::encode_revision_checkpoint_candidate740(
        archive.checkpoint(),
    ).map_err(|_| RuntimeRecoveryError::BaseRevisionMismatch)?;
    archived_gamma_framed_source_with_lineage796(archive, &original_bytes)
}

fn archived_gamma_framed_source_with_lineage796(
    archive: &kernel_durability::HistoricalEpochMaterial,
    original_bytes: &[u8],
) -> Result<(
    RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,
    crate::direct_relation_root::AdmittedCheckpointLineage389,
), RuntimeRecoveryError> {
    let physical_source = archive.exact_physical_checkpoint721()
        .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
    if physical_source.revision != archive.checkpoint().id()
        || physical_source.schema_revision != archive.checkpoint().semantic_context().schema.revision
        || archive.recovery_scan().base_revision() != archive.checkpoint().id()
    {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    if kernel_durability::decode_revision_checkpoint_candidate740(
        original_bytes, archive.semantic_registry(),
    ).map_err(|_| RuntimeRecoveryError::BaseRevisionMismatch)? != *archive.checkpoint() {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    let mut reader = original_bytes;
    let proposal = kernel_durability::parse_unadmitted_checkpoint_bootstrap(
        &mut reader, original_bytes.len() as u64,
    )?;
    let provisional = crate::DirectRelationSetRoot::recover_provisional_checkpoint378(
        &proposal, archive.physical_artifact_specs721(), &physical_source.relations,
        archive.semantic_registry(),
    )?;
    let issued = IssuedPhysicalCheckpoint372 {
        root: Arc::clone(provisional.candidate()),
        semantic_context: proposal.semantic_context().clone(),
    };
    let mut reader = original_bytes;
    let scanned = kernel_durability::decode_source_native_checkpoint(
        &mut reader, original_bytes.len() as u64, &issued,
    )?;
    let (original, lineage) = provisional.admit_native_scan_with_provenance382(
        scanned, proposal.into_provenance389(),
    )?;
    let original = Arc::clone(original.root());
    let physical = recover_checkpoint_artifact_cores578(
        Arc::clone(&original), archive.physical_artifact_specs721(),
        archive.artifact_cores721(), archive.semantic_registry(), false,
    )?;
    let lineage = lineage.rebind_artifact_only578(&original, &physical)?;
    let specs = archive.materializations721().iter().map(|spec| RuntimeMaterializationSpec {
        id: spec.id, query: spec.query.clone(),
    }).collect::<Vec<_>>();
    let bundle = RuntimeRevisionBundle::<kernel_revision::RowlessRevisionCandidate>
        ::build_native_checkpoint_from_lineage407(
            archive.checkpoint().clone().into_rowless_candidate(),
            physical, &specs, archive.semantic_registry(), &lineage,
        )?;
    Ok((bundle, lineage))
}

/// Original-receipt-bound detached Γ/Anti chronology. A historical closure
/// contains an independently retained checkpoint, native B1 image and WAL;
/// this rescans the checkpoint relative to B1, never trusts the final rows or
/// manufactures a Bag 415. The result has no issuer or publication authority.
pub(crate) fn replay_archived_gamma_pair_chronology795(
    archive: &kernel_durability::HistoricalEpochMaterial,
    anti_id: kernel_types::MaterializationId,
    group_id: kernel_types::MaterializationId,
    target: RevisionId,
) -> Result<Vec<GammaPairChronologyStep794>, RuntimeRecoveryError> {
    replay_archived_gamma_pair_with_frame796(archive, None, anti_id, group_id, target)
}

fn replay_archived_gamma_pair_with_frame796(
    archive: &kernel_durability::HistoricalEpochMaterial,
    checkpoint_frame: Option<&[u8]>,
    anti_id: kernel_types::MaterializationId,
    group_id: kernel_types::MaterializationId,
    target: RevisionId,
) -> Result<Vec<GammaPairChronologyStep794>, RuntimeRecoveryError> {
    use kernel_durability::PublishedNativeReplayEvidence557 as _;
    let prefix = archive.recovery_scan().committed_prefix_through721(target)
        .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
    if prefix.committed().is_empty() {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    let (checkpoint, admitted) = match checkpoint_frame {
        Some(bytes) => archived_gamma_framed_source_with_lineage796(archive, bytes)?,
        None => archived_gamma_source_with_lineage795(archive)?,
    };
    let anti = archive.materializations721().iter().find(|s| s.id == anti_id)
        .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
    let group = archive.materializations721().iter().find(|s| s.id == group_id)
        .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
    if kernel_query::gamma_primary_cfmd::GammaPrimaryCarrierFrame::compile_pair(
        archive.checkpoint().id(), &anti.query, &group.query,
        checkpoint.rowless_revision().semantic_context(), archive.semantic_registry(),
    ).map_err(|_| RuntimeRecoveryError::BaseRevisionMismatch)?.is_none() {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    let mut origins = CheckpointCarrierOrigins382::from_admitted389(
        Arc::clone(&checkpoint.physical), admitted,
    )?;
    let evidence = archive.certified_native_replay_evidence789(target)?;
    let mut previous = gamma_pair_counts794(&checkpoint, anti_id, group_id)?;
    let mut previous_physical = gamma_pair_physical_commitment801(&checkpoint)?;
    let mut previous_owners = gamma_pair_native_owners802(&checkpoint, &origins)?;
    let mut steps = Vec::with_capacity(prefix.committed().len());
    let mut observe = |descriptor: &kernel_durability::DurableRevisionDescriptor,
                       bundle: &RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,
                       lineage: &CheckpointCarrierOrigins382|
        -> Result<(), RuntimeRecoveryError> {
        let receipt = evidence.receipt(descriptor.target_revision)
            .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
        if !receipt_matches_native_descriptor598(receipt, descriptor)
            || receipt.source_revision != descriptor.source_revision
            || receipt.target_revision != descriptor.target_revision
        {
            return Err(RuntimeRecoveryError::BaseRevisionMismatch);
        }
        let current = gamma_pair_counts794(bundle, anti_id, group_id)?;
        let current_physical = gamma_pair_physical_commitment801(bundle)?;
        let current_owners = gamma_pair_native_owners802(bundle, lineage)?;
        gamma_pair_inverse_step802(&previous_owners, &current_owners)?;
        let inverse_obligations = gamma_pair_original_carrier_inverse802(
            descriptor, &previous_owners, &current_owners,
        )?;
        steps.push(GammaPairChronologyStep794 {
            receipt: receipt.as_ref().clone(),
            anti_before: previous.0, anti_after: current.0,
            gamma_before: previous.1, gamma_after: current.1,
            physical_before: previous_physical,
            physical_after: current_physical,
            original_rows_before802: previous_owners.clone(),
            original_rows_after802: current_owners.clone(),
            inverse_obligations802: inverse_obligations,
        });
        previous = current;
        previous_physical = current_physical;
        previous_owners = current_owners;
        Ok(())
    };
    let head = replay_native_relation_wal_observed794(
        checkpoint, &prefix, archive.semantic_registry(),
        Some(&evidence), Some(&mut origins), Some(&mut observe),
    )?;
    if head.revision_id() != target || steps.len() != prefix.committed().len() {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    Ok(steps)
}

/// Independent CPH1 byte candidate import; retains and scans the original
/// checkpoint frame rather than re-encoding an admitted in-memory Revision.
/// No detached candidate can authenticate its own first issuer.
pub(crate) fn replay_portable_gamma_pair_chronology796(
    cph1: &[u8],
    anti_id: kernel_types::MaterializationId,
    group_id: kernel_types::MaterializationId,
    target: RevisionId,
) -> Result<Vec<GammaPairChronologyStep794>, RuntimeRecoveryError> {
    let source = kernel_durability::decode_portable_checkpoint_candidate796(cph1)
        .map_err(|_| RuntimeRecoveryError::BaseRevisionMismatch)?;
    replay_archived_gamma_pair_with_frame796(
        source.material(), Some(source.checkpoint_frame()), anti_id, group_id, target,
    )
}

/// Source-reissued read-only Γ cut obligations. A raw candidate cannot
/// produce this witness without the original native checkpoint and WAL replay.
pub(crate) fn audit_archived_gamma_retained_inverse_cut803(
    archive: &kernel_durability::HistoricalEpochMaterial,
    anti_id: kernel_types::MaterializationId,
    group_id: kernel_types::MaterializationId,
    target: RevisionId,
    expired_steps: usize,
) -> Result<GammaRetainedInverseCut803, RuntimeRecoveryError> {
    let source = replay_archived_gamma_pair_chronology795(archive, anti_id, group_id, target)?;
    audit_gamma_retained_inverse_cut_shape803(&source, expired_steps)
}

/// Original CPH1 checkpoint-frame and committed-WAL replay before checking
/// any proposed cut; this remains read-only and grants no erasure rights.
pub(crate) fn audit_portable_gamma_retained_inverse_cut803(
    cph1: &[u8],
    anti_id: kernel_types::MaterializationId,
    group_id: kernel_types::MaterializationId,
    target: RevisionId,
    expired_steps: usize,
) -> Result<GammaRetainedInverseCut803, RuntimeRecoveryError> {
    let source = replay_portable_gamma_pair_chronology796(cph1, anti_id, group_id, target)?;
    audit_gamma_retained_inverse_cut_shape803(&source, expired_steps)
}

/// An ephemeral audit of exact, original committed `RelationData` descriptors
/// that must survive a proposed cut. It is NOT a persisted retention policy,
/// trusted capability, or authorization to erase the original generation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct GammaRetainedRelationDataPreflight804 {
    pub(crate) boundary_revision: RevisionId,
    pub(crate) original_retained_descriptors: Vec<kernel_durability::DurableRevisionDescriptor>,
    pub(crate) crossing_inverse_preimages: Vec<GammaNativeOwner802>,
}

fn gamma_retained_relation_data_source804(
    committed: &[kernel_durability::CommittedRevision],
    steps: &[GammaPairChronologyStep794],
    expired_steps: usize,
) -> Result<GammaRetainedRelationDataPreflight804, RuntimeRecoveryError> {
    use kernel_durability::{DurableRevisionChange, DurableTransactionIntent};
    use kernel_semantics::CarrierInverseRequirement640;
    let invalid = || RuntimeRecoveryError::BaseRevisionMismatch;
    let cut = audit_gamma_retained_inverse_cut_shape803(steps, expired_steps)?;
    if !cut.expired_owners_still_live.is_empty() {
        return Err(invalid());
    }
    if committed.len() != steps.len() || committed.len() <= expired_steps {
        return Err(invalid());
    }
    let mut descriptors = Vec::with_capacity(committed.len() - expired_steps);
    let mut preserved = BTreeMap::new();
    for (step, committed) in steps[expired_steps..].iter()
        .zip(&committed[expired_steps..]) {
        let descriptor = &committed.descriptor;
        if !receipt_matches_native_descriptor598(&step.receipt, descriptor)
            || descriptor.source_revision != step.receipt.source_revision
            || descriptor.target_revision != step.receipt.target_revision
            || !matches!(&descriptor.intent, DurableTransactionIntent::RelationData { .. })
        {
            return Err(invalid());
        }
        let DurableRevisionChange::RelationData { carrier_effect: Some(effect), .. } =
            &descriptor.change else { return Err(invalid()); };
        let requirements = effect.inverse_requirements640().map_err(|_| invalid())?;
        if requirements.len() != step.inverse_obligations802 {
            return Err(invalid());
        }
        for requirement in requirements {
            let previous = match requirement {
                CarrierInverseRequirement640::Reinstate { previous }
                | CarrierInverseRequirement640::Replace { previous, .. } => previous,
                CarrierInverseRequirement640::Retire { .. } => continue,
            };
            let kernel_model::CarrierOwner::Relation(relation) = previous.owner() else {
                return Err(invalid());
            };
            let key = (relation, previous.occurrence());
            for needed in &cut.retained_inverse_needs_expired {
                if key == (needed.relation, needed.handle) {
                    if previous.source_revision() != needed.birth
                        || previous.relation_row().ok_or_else(invalid)?.as_slice() != needed.row
                        || previous.semantic_coordinates() != needed.coordinates.as_slice()
                        || preserved.insert(key, needed.clone()).is_some()
                    {
                        return Err(invalid());
                    }
                }
            }
        }
        descriptors.push(descriptor.as_ref().clone());
    }
    if preserved.len() != cut.retained_inverse_needs_expired.len()
        || preserved.into_values().collect::<Vec<_>>() != cut.retained_inverse_needs_expired
    {
        return Err(invalid());
    }
    Ok(GammaRetainedRelationDataPreflight804 {
        boundary_revision: cut.boundary_revision,
        original_retained_descriptors: descriptors,
        crossing_inverse_preimages: cut.retained_inverse_needs_expired,
    })
}

/// Reissue the retained original WAL descriptor and its cross-cut inverse
/// preimage from the original archived checkpoint and independently replayed
/// native Γ/Anti source. Caller-provided expiry is a hypothetical boundary,
/// not a durable RelationData retention designation.
pub(crate) fn audit_archived_gamma_relation_data_preflight804(
    archive: &kernel_durability::HistoricalEpochMaterial,
    anti_id: kernel_types::MaterializationId,
    group_id: kernel_types::MaterializationId,
    target: RevisionId,
    expired_steps: usize,
) -> Result<GammaRetainedRelationDataPreflight804, RuntimeRecoveryError> {
    let steps = replay_archived_gamma_pair_chronology795(archive, anti_id, group_id, target)?;
    gamma_retained_relation_data_source804(archive.recovery_scan().committed(), &steps, expired_steps)
}

/// Reissue the same exact retained descriptor from a standalone original CPH1
/// byte stream; the CPH1 candidate cannot attest its own first issuer.
pub(crate) fn audit_portable_gamma_relation_data_preflight804(
    cph1: &[u8],
    anti_id: kernel_types::MaterializationId,
    group_id: kernel_types::MaterializationId,
    target: RevisionId,
    expired_steps: usize,
) -> Result<GammaRetainedRelationDataPreflight804, RuntimeRecoveryError> {
    let source = kernel_durability::decode_portable_checkpoint_candidate796(cph1)
        .map_err(|_| RuntimeRecoveryError::BaseRevisionMismatch)?;
    let steps = replay_archived_gamma_pair_with_frame796(
        source.material(), Some(source.checkpoint_frame()), anti_id, group_id, target,
    )?;
    gamma_retained_relation_data_source804(source.material().recovery_scan().committed(), &steps, expired_steps)
}

/// Cross-certifies a policy-issued original WAL suffix with native published
/// Γ/Anti replay and exact inverse Carrier owner bytes. The caller's evidence
/// must already be issued by the original 806 WAL audit; this read-only check
/// cannot independently attest a forged first issuer or authorize erasure.
pub(crate) fn audit_published_gamma_policy_carriers807(
    directory: impl AsRef<std::path::Path>,
    original: &kernel_durability::OriginalRelationCarrierDependencies806,
    anti_id: kernel_types::MaterializationId,
    group_id: kernel_types::MaterializationId,
    target: RevisionId,
    retention_epoch: u64,
) -> Result<GammaRetainedRelationDataPreflight804, RuntimeRecoveryError> {
    let invalid = || RuntimeRecoveryError::BaseRevisionMismatch;
    let directory = directory.as_ref();
    let published = kernel_durability::DurableRevisionStore::read_published_native_tail381(directory)?;
    let committed = published.scan().committed();
    let expired = original.partition.expired_prefix.len();
    if target != published.scan().durable_revision()
        || committed.len() != expired + original.partition.retained_suffix.len()
        || original.partition.retained_suffix.is_empty()
        || expired == 0
    {
        return Err(invalid());
    }
    for (index, entry) in committed.iter().enumerate() {
        let expected_id = if index < expired {
            original.partition.expired_prefix[index]
        } else {
            original.partition.retained_suffix[index - expired]
        };
        if entry.descriptor.revision_effect_id != Some(expected_id)
            || entry.descriptor.intent.relation_retention805()
                .is_none_or(|policy| policy.release_is_due(target, retention_epoch) != (index < expired))
        {
            return Err(invalid());
        }
    }
    let chronology = replay_published_gamma_pair_locked797(
        directory, &published, anti_id, group_id,
    )?;
    let native = gamma_retained_relation_data_source804(
        committed, &chronology, expired,
    )?;
    if native.boundary_revision != original.partition.boundary_revision
        || native.original_retained_descriptors != original.retained_descriptors
        || native.original_retained_descriptors.first().and_then(|descriptor|
            descriptor.revision_effect_id) != Some(original.partition.first_retained_effect)
        || committed[expired - 1].descriptor.revision_effect_id != Some(original.partition.predecessor_effect)
    {
        return Err(invalid());
    }
    let mut original_crossing = BTreeMap::new();
    for carrier in &original.crossing_inverse_preimages {
        let kernel_model::CarrierOwner::Relation(relation) = carrier.owner() else {
            return Err(invalid());
        };
        let owner = GammaNativeOwner802 {
            relation,
            handle: carrier.occurrence(),
            birth: carrier.source_revision(),
            coordinates: carrier.semantic_coordinates().to_vec(),
            row: carrier.relation_row().ok_or_else(invalid)?.to_vec(),
        };
        if original_crossing.insert((owner.relation, owner.handle), owner).is_some() {
            return Err(invalid());
        }
    }
    let native_crossing = native.crossing_inverse_preimages.iter()
        .map(|owner| ((owner.relation, owner.handle), owner.clone()))
        .collect::<BTreeMap<_, _>>();
    if original_crossing != native_crossing { return Err(invalid()); }
    Ok(native)
}

/// Re-execute the original retained-only WAL against the exact boundary
/// runtime root and Carrier lineage issued by the original native prefix.
/// The second replay reads no expired descriptor. Both legs use the single
/// existing native replay engine and original receipts. This is an in-memory
/// cut rehearsal, NOT a redacted CPH1 or cold recovery after actual erasure.
pub(crate) fn replay_archived_gamma_retained_only808(
    archive: &kernel_durability::HistoricalEpochMaterial,
    projected: &kernel_durability::OriginalRelationRetainedScan808,
    anti_id: kernel_types::MaterializationId,
    group_id: kernel_types::MaterializationId,
    target: RevisionId,
) -> Result<usize, RuntimeRecoveryError> {
    use kernel_durability::PublishedNativeReplayEvidence557 as _;
    let invalid = || RuntimeRecoveryError::BaseRevisionMismatch;
    let partition = &projected.dependencies.partition;
    let expired = partition.expired_prefix.len();
    let original = archive.recovery_scan();
    if expired == 0
        || partition.retained_suffix.is_empty()
        || original.durable_revision() != target
        || original.committed().len() != expired + partition.retained_suffix.len()
        || original.retained_suffix_from737(
            partition.boundary_revision, &partition.retained_suffix,
        ).as_ref() != Some(&projected.retained_scan)
        || original.committed()[expired..].iter()
            .map(|committed| committed.descriptor.as_ref())
            .ne(projected.dependencies.retained_descriptors.iter())
    {
        return Err(invalid());
    }
    let chronological = replay_archived_gamma_pair_chronology795(
        archive, anti_id, group_id, target,
    )?;
    if chronological.len() != original.committed().len() {
        return Err(invalid());
    }
    let prefix = original.committed_prefix_through721(partition.boundary_revision)
        .ok_or_else(invalid)?;
    if prefix.committed().len() != expired {
        return Err(invalid());
    }
    let (checkpoint, admitted) = archived_gamma_source_with_lineage795(archive)?;
    let mut origins = CheckpointCarrierOrigins382::from_admitted389(
        Arc::clone(&checkpoint.physical), admitted,
    )?;
    let source = archive.certified_native_replay_evidence789(target)?;
    let boundary = replay_native_relation_wal_observed794(
        checkpoint, &prefix, archive.semantic_registry(), Some(&source),
        Some(&mut origins), None,
    )?;
    let cut = &chronological[expired - 1];
    if boundary.revision_id() != partition.boundary_revision
        || gamma_pair_counts794(&boundary, anti_id, group_id)?
            != (cut.anti_after, cut.gamma_after)
        || gamma_pair_physical_commitment801(&boundary)? != cut.physical_after
        || gamma_pair_native_owners802(&boundary, &origins)? != cut.original_rows_after802
    {
        return Err(invalid());
    }
    let mut prior_rows = cut.original_rows_after802.clone();
    let mut prior_physical = cut.physical_after;
    let mut prior_counts = (cut.anti_after, cut.gamma_after);
    let mut observed = 0usize;
    let mut check = |descriptor: &kernel_durability::DurableRevisionDescriptor,
                     bundle: &RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,
                     lineage: &CheckpointCarrierOrigins382|
        -> Result<(), RuntimeRecoveryError> {
        let step = chronological.get(expired + observed).ok_or_else(invalid)?;
        let receipt = source.receipt(descriptor.target_revision).ok_or_else(invalid)?;
        let counts = gamma_pair_counts794(bundle, anti_id, group_id)?;
        let physical = gamma_pair_physical_commitment801(bundle)?;
        let rows = gamma_pair_native_owners802(bundle, lineage)?;
        if !receipt_matches_native_descriptor598(receipt, descriptor)
            || descriptor.source_revision != step.receipt.source_revision
            || descriptor.target_revision != step.receipt.target_revision
            || &step.receipt != receipt.as_ref()
            || prior_counts != (step.anti_before, step.gamma_before)
            || counts != (step.anti_after, step.gamma_after)
            || prior_physical != step.physical_before
            || physical != step.physical_after
            || prior_rows != step.original_rows_before802
            || rows != step.original_rows_after802
            || gamma_pair_original_carrier_inverse802(descriptor, &prior_rows, &rows)?
                != step.inverse_obligations802
        {
            return Err(invalid());
        }
        prior_rows = rows;
        prior_physical = physical;
        prior_counts = counts;
        observed += 1;
        Ok(())
    };
    let terminal = replay_native_relation_wal_observed794(
        boundary, &projected.retained_scan, archive.semantic_registry(),
        Some(&source), Some(&mut origins), Some(&mut check),
    )?;
    if terminal.revision_id() != target || observed != partition.retained_suffix.len() {
        return Err(invalid());
    }
    Ok(observed)
}

/// Reconstruct the boundary owner set from ONLY original retained WAL
/// descriptors plus the native terminal owners. This is an inverse exercise,
/// not an independent authorization to accept an arbitrary detached witness.
pub(crate) fn invert_retained_relation_data_rows804(
    original: &GammaRetainedRelationDataPreflight804,
    terminal: &[GammaNativeOwner802],
) -> Result<Vec<GammaNativeOwner802>, RuntimeRecoveryError> {
    use kernel_durability::DurableRevisionChange;
    use kernel_semantics::CarrierInverseRequirement640;
    let invalid = || RuntimeRecoveryError::BaseRevisionMismatch;
    let mut rows = BTreeMap::new();
    for owner in terminal {
        if rows.insert((owner.relation, owner.handle), owner.clone()).is_some() {
            return Err(invalid());
        }
    }
    let from_carrier = |carrier: &kernel_model::Carrier|
        -> Result<GammaNativeOwner802, RuntimeRecoveryError> {
        let kernel_model::CarrierOwner::Relation(relation) = carrier.owner() else {
            return Err(invalid());
        };
        Ok(GammaNativeOwner802 {
            relation,
            handle: carrier.occurrence(),
            birth: carrier.source_revision(),
            coordinates: carrier.semantic_coordinates().to_vec(),
            row: carrier.relation_row().ok_or_else(invalid)?.to_vec(),
        })
    };
    let mut expected_target = original.original_retained_descriptors
        .last().ok_or_else(invalid)?.target_revision;
    for descriptor in original.original_retained_descriptors.iter().rev() {
        if descriptor.target_revision != expected_target
            || descriptor.source_revision >= descriptor.target_revision
            || !matches!(descriptor.intent,
                kernel_durability::DurableTransactionIntent::RelationData { .. })
        {
            return Err(invalid());
        }
        let DurableRevisionChange::RelationData { carrier_effect: Some(carrier), .. } =
            &descriptor.change else { return Err(invalid()); };
        let mut remove = BTreeMap::new();
        let mut restore = BTreeMap::new();
        for requirement in carrier.inverse_requirements640().map_err(|_| invalid())? {
            let mut removed = None;
            let mut restored = None;
            match requirement {
                CarrierInverseRequirement640::Retire { current } => {
                    removed = Some(from_carrier(&current)?);
                }
                CarrierInverseRequirement640::Reinstate { previous } => {
                    restored = Some(from_carrier(&previous)?);
                }
                CarrierInverseRequirement640::Replace { current, previous } => {
                    removed = Some(from_carrier(&current)?);
                    restored = Some(from_carrier(&previous)?);
                }
            }
            if let Some(row) = removed {
                let key = (row.relation, row.handle);
                if row.birth > descriptor.target_revision || remove.insert(key, row).is_some() {
                    return Err(invalid());
                }
            }
            if let Some(row) = restored {
                let key = (row.relation, row.handle);
                if row.birth > descriptor.source_revision || restore.insert(key, row).is_some() {
                    return Err(invalid());
                }
            }
        }
        for (key, previous) in remove {
            if rows.remove(&key) != Some(previous) { return Err(invalid()); }
        }
        for (key, previous) in restore {
            if rows.insert(key, previous).is_some() { return Err(invalid()); }
        }
        expected_target = descriptor.source_revision;
    }
    if expected_target != original.boundary_revision { return Err(invalid()); }
    Ok(rows.into_values().collect())
}

/// The purported retained source is not trusted: reissue it from original
/// archived WAL/CPH1 before comparing any externally preserved candidate.
pub(crate) fn certify_original_gamma_relation_data_preflight804(
    archive: &kernel_durability::HistoricalEpochMaterial,
    anti_id: kernel_types::MaterializationId,
    group_id: kernel_types::MaterializationId,
    target: RevisionId,
    expired_steps: usize,
    candidate: &GammaRetainedRelationDataPreflight804,
) -> Result<(), RuntimeRecoveryError> {
    let original = audit_archived_gamma_relation_data_preflight804(
        archive, anti_id, group_id, target, expired_steps,
    )?;
    if &original != candidate { return Err(RuntimeRecoveryError::BaseRevisionMismatch); }
    Ok(())
}

/// Checks a detached CPH1 candidate against a *real, currently published*
/// checkpoint byte stream under the canonical manifest lock. The target
/// chronology is independently verified against the published WAL receipts.
/// This authenticates neither detached first issuance nor a later rotation.
pub(crate) fn certify_published_gamma_candidate_origin797(
    directory: impl AsRef<std::path::Path>,
    candidate_cph1: &[u8],
    anti_id: kernel_types::MaterializationId,
    group_id: kernel_types::MaterializationId,
    target: RevisionId,
) -> Result<usize, RuntimeRecoveryError> {
    let authority = kernel_durability::DurableRevisionStore::read_published_native_tail381(
        directory.as_ref(),
    )?;
    let original = authority.original_checkpoint_frame797()?;
    let candidate = kernel_durability::decode_portable_checkpoint_candidate796(candidate_cph1)
        .map_err(|_| RuntimeRecoveryError::BaseRevisionMismatch)?;
    if candidate.checkpoint_frame() != original.as_slice()
        || candidate.material().recovery_scan().base_revision() != authority.scan().base_revision()
        || candidate.material().recovery_scan().committed() != authority.scan().committed()
        || candidate.material().recovery_scan().durable_revision() != authority.scan().durable_revision()
        || candidate.material().materializations721() != authority.materializations()
        || candidate.material().exact_physical_checkpoint721().is_none()
    {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    let physical = candidate.material().exact_physical_checkpoint721()
        .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
    if physical.revision != authority.scan().base_revision()
        || target != authority.scan().durable_revision()
    {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    let from_candidate = replay_archived_gamma_pair_with_frame796(
        candidate.material(), Some(candidate.checkpoint_frame()), anti_id, group_id, target,
    )?;
    let from_publisher = replay_published_gamma_pair_locked797(
        directory.as_ref(), &authority, anti_id, group_id,
    )?;
    if from_candidate != from_publisher || from_candidate.is_empty() {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    Ok(from_candidate.len())
}

pub(crate) fn certify_portable_gamma_pair_chronology796(
    cph1: &[u8],
    anti_id: kernel_types::MaterializationId,
    group_id: kernel_types::MaterializationId,
    target: RevisionId,
    candidate: &[GammaPairChronologyStep794],
) -> Result<usize, RuntimeRecoveryError> {
    let actual = replay_portable_gamma_pair_chronology796(cph1, anti_id, group_id, target)?;
    if actual.is_empty() || actual != candidate {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    Ok(actual.len())
}

pub(crate) fn certify_archived_gamma_pair_chronology795(
    archive: &kernel_durability::HistoricalEpochMaterial,
    anti_id: kernel_types::MaterializationId,
    group_id: kernel_types::MaterializationId,
    target: RevisionId,
    candidate: &[GammaPairChronologyStep794],
) -> Result<usize, RuntimeRecoveryError> {
    let actual = replay_archived_gamma_pair_chronology795(
        archive, anti_id, group_id, target,
    )?;
    if actual.is_empty() || actual != candidate {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    Ok(actual.len())
}

/// Independently rebuild the checkpoint's native seed from its published
/// Physical/B1 and semantic source. No stored 415 bytes are imported here.
fn cold_archived_source_bundle791(
    archive: &kernel_durability::HistoricalEpochMaterial,
) -> Result<(
    RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,
    CheckpointCarrierOrigins382,
), RuntimeRecoveryError> {
    let physical_source = archive.exact_physical_checkpoint721()
        .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
    if physical_source.revision != archive.checkpoint().id()
        || physical_source.schema_revision != archive.checkpoint().semantic_context().schema.revision
        || archive.recovery_scan().base_revision() != archive.checkpoint().id()
    {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    let registry = archive.semantic_registry();
    let verified = crate::DirectRelationSetRoot::recover_verified_anchor327(
        archive.checkpoint(), archive.physical_artifact_specs721(),
        &physical_source.relations, registry,
    )?;
    let physical = recover_checkpoint_artifact_cores578(
        Arc::clone(verified.root()), archive.physical_artifact_specs721(),
        archive.artifact_cores721(), registry, false,
    )?;
    let births = CheckpointCarrierOrigins382::from_full_target392(
        Arc::clone(&physical), archive.checkpoint(),
    )?;
    let specs = archive.materializations721().iter().map(|spec| RuntimeMaterializationSpec {
        id: spec.id, query: spec.query.clone(),
    }).collect::<Vec<_>>();
    let source = RuntimeRevisionBundle::<kernel_revision::RowlessRevisionCandidate>
        ::build_native_checkpoint380(
            archive.checkpoint().clone().into_rowless_candidate(),
            physical, &specs, registry,
        )?;
    Ok((source, births))
}

/// Recover the original formation using the admitted native checkpoint and
/// only its committed prefix. A new cell is a temporary replay owner, not a
/// live formation token or a second persistent relation authority.
fn replay_recovered_native_formation1163(
    material: &kernel_durability::HistoricalEpochMaterial, formation: RevisionId,
) -> Result<RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>, RuntimeRecoveryError> {
    let root = replay_archived_native_head789(material, formation)?;
    Ok(RuntimeRevisionSnapshot { root: Arc::new(root) })
}

/// Check deterministic genesis equivalence only; this does not prove that a
/// later historical checkpoint was an original genesis or grant publisher rights.
pub(crate) fn certify_cold_native_genesis_checkpoint791(
    archive: &kernel_durability::HistoricalEpochMaterial,
    candidate: &kernel_durability::DurableCausalCheckpoint416,
) -> Result<usize, RuntimeRecoveryError> {
    archive.certify_cold_causal_checkpoint_prefix786(candidate)
        .map_err(|_| RuntimeRecoveryError::BaseRevisionMismatch)?;
    let (genesis, _) = cold_archived_source_bundle791(archive)?;
    let physical_source = archive.exact_physical_checkpoint721()
        .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
    let independently_seeded = genesis.durable_causal_checkpoint416(
        physical_source, archive.semantic_registry(),
    )?.ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
    if independently_seeded.images.is_empty() || independently_seeded != *candidate {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    Ok(independently_seeded.images.len())
}

/// Recover a candidate from an already admitted historical source and its exact
/// committed WAL prefix. The read-only result is not publisher authority.
pub(crate) fn replay_archived_native_head789(
    archive: &kernel_durability::HistoricalEpochMaterial,
    target: RevisionId,
) -> Result<RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>, RuntimeRecoveryError> {
    let invalid = || RuntimeRecoveryError::BaseRevisionMismatch;
    let prefix = archive.recovery_scan().committed_prefix_through721(target).ok_or_else(invalid)?;
    let (mut checkpoint, mut births) = cold_archived_source_bundle791(archive)?;
    let physical = archive.exact_physical_checkpoint721().ok_or_else(invalid)?;
    let specs = archive.materializations721();
    let context = archive.checkpoint().semantic_context();
    if let Some(causal) = archive.causal_output_checkpoint416() {
        if archive.replay_cut_authority_h0001().is_some() {
            archive.certify_replay_cut_h0001(causal).map_err(|_| invalid())?;
        } else {
            archive.certify_cold_causal_checkpoint_prefix786(causal).map_err(|_| invalid())?;
        }
        causal.certify_required_coverage416(physical, specs, context).map_err(|_| invalid())?;
        checkpoint.import_causal_checkpoint416(causal, physical, archive.semantic_registry())?;
    } else if archive.replay_cut_authority_h0001().is_some() || specs.iter().any(|spec|
        kernel_durability::DurableCausalCheckpoint416::requires_output_image_for_query416(&spec.query, context)) {
        return Err(invalid());
    }
    let receipts = archive.certified_native_replay_evidence789(target)?;
    let root = replay_native_relation_wal_inner381(checkpoint, &prefix, archive.semantic_registry(),
        Some(&receipts), Some(&mut births))?;
    if root.revision_id() != target { return Err(invalid()); }
    Ok(root)
}

/// Equality-only certificate; even a complete image match does not authorize
/// new first issuance, writable recovery or selective checkpoint publishing.
pub(crate) fn certify_archived_replayed_causal_head788(
    archive: &kernel_durability::HistoricalEpochMaterial,
    candidate: &kernel_durability::DurableCausalCheckpoint416,
) -> Result<usize, RuntimeRecoveryError> {
    let head = replay_archived_native_head789(archive, candidate.revision)?;
    let registry = archive.semantic_registry();
    let physical_head = kernel_durability::DurablePhysicalCheckpointImage {
        revision: head.revision_id(),
        schema_revision: head.rowless_revision().semantic_context().schema.revision,
        relations: head.physical.durable_physical_images324()?,
    };
    candidate.validate416(&physical_head, archive.materializations721())
        .map_err(|_| RuntimeRecoveryError::BaseRevisionMismatch)?;
    let issued = head.durable_causal_checkpoint416(&physical_head, registry)?
        .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
    if issued.images.is_empty() || issued != *candidate {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    Ok(issued.images.len())
}

fn certify_replay_archive_import_h0003(store: &DurableRevisionStore) -> Result<(), RuntimeRecoveryError> {
    if let Some((origin, candidate)) = store.replay_archive_import_h0003()? {
        certify_archived_replayed_causal_head788(&origin, candidate)?;
    }
    Ok(())
}

fn replay_cut_result_h0005(
    replayed: &RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<kernel_durability::ReplayCutResultH0001, RuntimeRecoveryError> {
    let physical = kernel_durability::DurablePhysicalCheckpointImage {
        revision: replayed.revision_id(),
        schema_revision: replayed.rowless_revision().semantic_context().schema.revision,
        relations: replayed.physical.durable_physical_images324()?,
    };
    let causal = replayed.durable_causal_checkpoint416(&physical, registry)?
        .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
    Ok(kernel_durability::ReplayCutResultH0001 {
        head: replayed.rowless_revision().clone(), physical, causal,
    })
}

fn product_query_roster1166(root: &RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,consumers:&[kernel_types::MaterializationId]) -> Result<Vec<(RevisionId,kernel_durability::NativeBoundaryPinRequest1156)>,DurabilityError> {
    let invalid=||DurabilityError::Protocol{offset:0,reason:"product query lacks exact live coordinate roster"};
    let mut live=BTreeSet::new();
    for &consumer in consumers {
        let Some(RuntimeMaterializationState::DeferredPhysicalObservation(owner))=root.materializations.get(&consumer) else {return Err(invalid());};
        if owner.revision!=root.revision_id(){return Err(invalid());}
        let plan=kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(&owner.static_owner.query,root.rowless_revision().semantic_context()).ok_or_else(invalid)?;
        if plan.role_sources.len()!=plan.aliases.len() || plan.role_sources.iter().any(|branches|branches.len()!=1){return Err(invalid());}
        match owner.output_owner.causal().and_then(|order|order.key_product1127.as_ref()){
            Some(KeyProductChronology1127::Uniform(product)) if plan.payload_projection.is_none()=>product.boundary_roster1160(None,&plan.aliases,consumer,&mut live),
            Some(KeyProductChronology1127::Payload(product)) if product.epochs.values().next_back().is_some_and(|e|Some(&e.projection)==plan.payload_projection.as_ref())=>product.boundary_roster1165(None,&plan.aliases,consumer,&mut live),
            _=>return Err(invalid()),
        }.map_err(|_|invalid())?;
    }
    Ok(live.into_iter().map(|(origin,consumer,role,relation,handle)|(origin,kernel_durability::NativeBoundaryPinRequest1156{consumer,role,relation,handle})).collect())
}

fn replay_product_query_roster1165(archive:&kernel_durability::HistoricalEpochMaterial,receipts:&dyn kernel_durability::PublishedNativeReplayEvidence557,seam:Option<RevisionId>,observe:&mut dyn FnMut(kernel_durability::ReplayCutResultH0001)->Result<(),DurabilityError>,consumers:&[kernel_types::MaterializationId]) -> Result<(kernel_durability::ReplayCutResultH0001,Vec<(RevisionId,kernel_durability::NativeBoundaryPinRequest1156)>),DurabilityError> {
    let root=replay_certified_root1161(archive,receipts,seam,observe)?;
    let roster=product_query_roster1166(&root,consumers)?;
    let result=replay_cut_result_h0005(&root,archive.semantic_registry()).map_err(|_|DurabilityError::Protocol{offset:0,reason:"query pin retirement replay result invalid"})?;
    Ok((result,roster))
}

fn replay_certified_cut_h0001(
    archive: &kernel_durability::HistoricalEpochMaterial,
    receipts: &dyn kernel_durability::PublishedNativeReplayEvidence557,
    seam: Option<RevisionId>,
    observe_seam: &mut dyn FnMut(kernel_durability::ReplayCutResultH0001) -> Result<(), DurabilityError>,
) -> Result<kernel_durability::ReplayCutResultH0001, DurabilityError> {
    let root=replay_certified_root1161(archive,receipts,seam,observe_seam)?;
    replay_cut_result_h0005(&root,archive.semantic_registry()).map_err(|_|DurabilityError::Protocol{offset:0,reason:"native replay result invalid"})
}

fn replay_certified_root1161(
    archive: &kernel_durability::HistoricalEpochMaterial,
    receipts: &dyn kernel_durability::PublishedNativeReplayEvidence557,
    seam: Option<RevisionId>,
    observe_seam: &mut dyn FnMut(kernel_durability::ReplayCutResultH0001) -> Result<(), DurabilityError>,
) -> Result<RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>, DurabilityError> {
    let invalid = || DurabilityError::Protocol { offset: 0,
        reason: "native query replay did not certify the history cut" };
    let original = archive.causal_output_checkpoint416().ok_or_else(invalid)?;
    let physical = archive.exact_physical_checkpoint721().ok_or_else(invalid)?;
    let registry = archive.semantic_registry();
    let (mut checkpoint, mut births) = cold_archived_source_bundle791(archive).map_err(|_| invalid())?;
    if archive.replay_cut_authority_h0001().is_some() {
        archive.certify_replay_cut_h0001(original).map_err(|_| invalid())?;
    } else {
        archive.certify_cold_causal_checkpoint_prefix786(original).map_err(|_| invalid())?;
        let independently_seeded = checkpoint.durable_causal_checkpoint416(physical, registry)
            .map_err(|_| invalid())?.ok_or_else(invalid)?;
        if independently_seeded.images.is_empty() || independently_seeded != *original { return Err(invalid()); }
    }
    checkpoint.import_causal_checkpoint416(original, physical, registry).map_err(|_| invalid())?;
    let replayed = replay_native_relation_wal_observed794(
        checkpoint, archive.recovery_scan(), registry, Some(receipts), Some(&mut births),
        Some(&mut |descriptor, root, _| {
            if seam == Some(descriptor.target_revision) {
                observe_seam(replay_cut_result_h0005(root, registry)?)
                    .map_err(RuntimeRecoveryError::Durability)?;
            }
            Ok(())
        }),
    ).map_err(|error| match error {
        RuntimeRecoveryError::Durability(error) => error,
        _ => invalid(),
    })?;
    Ok(replayed)
}

fn replay_partial_retention_h0016(
    archive: &kernel_durability::HistoricalEpochMaterial,
    receipts: &dyn kernel_durability::PublishedNativeReplayEvidence557,
    boundary: RevisionId, active_seam: Option<RevisionId>,
) -> Result<(kernel_durability::PartialReplayBoundaryH0016, kernel_durability::ReplayCutResultH0001,
    Option<kernel_durability::ReplayCutResultH0001>), DurabilityError> {
    replay_partial_product1166(archive,receipts,boundary,active_seam,&[]).map(|(a,b,c,_)|(a,b,c))
}

fn replay_partial_product1166(archive:&kernel_durability::HistoricalEpochMaterial,
    receipts:&dyn kernel_durability::PublishedNativeReplayEvidence557,boundary:RevisionId,active_seam:Option<RevisionId>,
    consumers:&[kernel_types::MaterializationId])->Result<kernel_durability::PartialProductReplay1166,DurabilityError>{
    let invalid = || DurabilityError::Protocol { offset: 0,
        reason: "native replay did not certify the policy retention seam" };
    let original = archive.causal_output_checkpoint416().ok_or_else(invalid)?;
    let physical = archive.exact_physical_checkpoint721().ok_or_else(invalid)?;
    let registry = archive.semantic_registry();
    let (mut checkpoint, mut births) = cold_archived_source_bundle791(archive).map_err(|_| invalid())?;
    if archive.replay_cut_authority_h0001().is_some() {
        archive.certify_replay_cut_h0001(original).map_err(|_| invalid())?;
    } else {
        archive.certify_cold_causal_checkpoint_prefix786(original).map_err(|_| invalid())?;
        let seeded = checkpoint.durable_causal_checkpoint416(physical, registry)
            .map_err(|_| invalid())?.ok_or_else(invalid)?;
        if seeded != *original { return Err(invalid()); }
    }
    checkpoint.import_causal_checkpoint416(original, physical, registry).map_err(|_| invalid())?;
    let mut seam = None;
    let mut observed_active = None;
    let replayed = replay_native_relation_wal_observed794(checkpoint, archive.recovery_scan(),
        registry, Some(receipts), Some(&mut births), Some(&mut |descriptor, root, origins| {
            if Some(descriptor.target_revision) == active_seam {
                if observed_active.is_some() { return Err(RuntimeRecoveryError::BaseRevisionMismatch); }
                observed_active = Some(replay_cut_result_h0005(root, registry)?);
            }
            if descriptor.target_revision == boundary {
                if seam.is_some() { return Err(RuntimeRecoveryError::BaseRevisionMismatch); }
                let result = replay_cut_result_h0005(root, registry)?;
                let physical = Arc::clone(&root.physical);
                let source = Arc::new(IssuedHeadLineage458 {
                    rows: IssuedPhysicalCheckpoint372 { root: physical.clone(),
                        semantic_context: result.head.semantic_context().clone() },
                    births: origins.rebase_head458(physical.clone())?,
                    artifact_cores: physical.durable_artifact_cores176()?, original_verified_cut587: None,
                });
                seam = Some(kernel_durability::PartialReplayBoundaryH0016 { result, source });
            }
            Ok(())
        })).map_err(|error| match error {
            RuntimeRecoveryError::Durability(error) => error, _ => invalid(),
        })?;
    let roster=product_query_roster1166(&replayed,consumers)?;
    Ok((seam.ok_or_else(invalid)?, replay_cut_result_h0005(&replayed, registry).map_err(|_| invalid())?, observed_active,roster))
}

fn recover_native_relation_bundle_with_head_check787(
    directory: &std::path::Path,
    candidate: Option<&kernel_durability::DurableCausalCheckpoint416>,
) -> Result<(RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>, usize), RuntimeRecoveryError>
{
    let authority =
        kernel_durability::DurableRevisionStore::read_published_native_tail381(directory)?;
    let specs = authority
        .materializations()
        .iter()
        .map(|spec| RuntimeMaterializationSpec {
            id: spec.id,
            query: spec.query.clone(),
        })
        .collect::<Vec<_>>();
    if candidate.is_some() && authority.causal_output_checkpoint416().is_none() {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    let (checkpoint, origins) =
        recover_checkpoint_bundle_with_origins382(directory, &specs,
            authority.registry(), authority.causal_output_checkpoint416(),
            Some((authority.physical_artifact_specs(), authority.artifact_cores())), None)?;
    let mut births =
        CheckpointCarrierOrigins382::from_admitted389(Arc::clone(&checkpoint.physical), origins)?;
    let root = replay_native_relation_wal_inner381(
        checkpoint, authority.scan(), authority.registry(),
        Some(&authority), Some(&mut births),
    )?;
    let mut checked = 0;
    if let Some(candidate) = candidate {
        if candidate.revision != authority.scan().durable_revision() {
            return Err(RuntimeRecoveryError::BaseRevisionMismatch);
        }
        let physical = kernel_durability::DurablePhysicalCheckpointImage {
            revision: root.revision_id(),
            schema_revision: root.rowless_revision().semantic_context().schema.revision,
            relations: root.physical.durable_physical_images324()?,
        };
        candidate.validate416(&physical, authority.materializations())
            .map_err(|_| RuntimeRecoveryError::BaseRevisionMismatch)?;
        let issued = root.durable_causal_checkpoint416(&physical, authority.registry())?
            .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
        if issued.images.is_empty() || &issued != candidate {
            return Err(RuntimeRecoveryError::BaseRevisionMismatch);
        }
        checked = issued.images.len();
    }
    Ok((root, checked))
}

type CarrierOriginKeys1084 = Arc<[kernel_model::CarrierSemanticCoordinate]>;
#[derive(Debug, Clone)]
struct RelationLineage1098 {
    births: GammaBirthColumn404,
    coordinates: PersistentOrdMap<kernel_types::StableRowHandle, CarrierOriginKeys1084>,
}
impl RelationLineage1098 {
    fn uniform(epoch: RevisionId) -> Self {
        Self { births: GammaBirthColumn404::Uniform(epoch), coordinates: PersistentOrdMap::default() }
    }

    fn from_exact(
        leaf: &crate::DirectRelationRoot,
        epoch: RevisionId,
        entries: impl IntoIterator<Item = Result<(kernel_types::StableRowHandle, RevisionId, Option<CarrierOriginKeys1084>), RuntimeRecoveryError>>,
    ) -> Result<Self, RuntimeRecoveryError> {
        let mut handles = leaf.occurrence().iter_occurrence_handles_in_logical_order();
        let mut default = None;
        let mut overrides = Vec::new_in(cfmd_allocator::MetadataAllocation);
        let mut coordinates = Vec::new_in(cfmd_allocator::MetadataAllocation);
        for entry in entries {
            let (handle, birth, keys) = entry?;
            if handles.next() != Some(handle) || birth > epoch {
                return Err(RuntimeRecoveryError::BaseRevisionMismatch);
            }
            if birth != *default.get_or_insert(birth) { overrides.push((handle, birth)); }
            if let Some(keys)=keys.filter(|keys| !keys.is_empty()) { coordinates.push((handle, keys)); }
        }
        if handles.next().is_some() { return Err(RuntimeRecoveryError::BaseRevisionMismatch); }
        let default = default.unwrap_or(epoch);
        let births = if overrides.is_empty() { GammaBirthColumn404::Uniform(default) } else {
            overrides.sort_unstable_by_key(|(handle, _)| *handle);
            GammaBirthColumn404::Sparse { default, overrides: PersistentOrdMap::from_sorted_unique_in1059(overrides)
                .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)? }
        };
        coordinates.sort_unstable_by_key(|(handle, _)| *handle);
        Ok(Self { births, coordinates: PersistentOrdMap::from_sorted_unique_in1059(coordinates)
            .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)? })
    }
}

/// The only live membership authority is the current B1 root. Birth and
/// coordinate pages are immutable sparse metadata keyed by full stable handle.
#[derive(Debug, Clone)]
pub(crate) struct CheckpointCarrierOrigins382 {
    head: Arc<crate::DirectRelationSetRoot>,
    relations: PersistentOrdMap<SemanticId, Arc<RelationLineage1098>>,
}

/// One authenticated finite-handle Update, bound to a serving root.
/// This is a transient handoff to the common runtime materialization/WAL path,
/// not a second publisher and not a durable acknowledgement.
#[derive(Debug)]
pub(crate) struct SourceIssuedRuntimeUpdateReceipt649 {
    pub(crate) candidate: crate::DirectRelationSetCandidate,
    pub(crate) resolved: BTreeMap<SemanticId, kernel_query::StorageResolvedRelationDelta>,
    pub(crate) admission: crate::direct_relation_root::RootIssuedP16Admission338,
    pub(crate) effect: kernel_semantics::CarrierCommitEffect,
}

impl CheckpointCarrierOrigins382 {
    fn same_authority1086(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.head, &other.head) && self.relations.shares_root_with(&other.relations)
    }

    fn from_provisional_bootstrap1084(
        root: Arc<crate::DirectRelationSetRoot>,
        proposal: &kernel_durability::CheckpointBootstrapProposal,
    ) -> Result<Self, RuntimeRecoveryError> {
        if root.revision() != proposal.revision() || root.semantic_context() != proposal.semantic_context() {
            return Err(RuntimeRecoveryError::BaseRevisionMismatch);
        }
        let mut relations = PersistentOrdMap::default();
        for definition in root.semantic_context().schema.relations() {
            let relation = definition.id;
            let leaf = root.relation(relation).ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
            if proposal.cardinality(relation).unwrap_or(0) != leaf.occurrence().occurrence_count() {
                return Err(RuntimeRecoveryError::BaseRevisionMismatch);
            }
            let owner = match proposal.provenance().get(&relation) {
                Some(entries) => RelationLineage1098::from_exact(leaf, root.revision(), entries.iter().map(|e|
                    Ok((e.handle, e.source_revision, Some(Arc::clone(&e.coordinates))))))?,
                None => RelationLineage1098::uniform(root.revision()),
            };
            relations.insert(relation, Arc::new(owner));
        }
        if proposal.provenance().keys().any(|id| !relations.contains_key(id)) {
            return Err(RuntimeRecoveryError::BaseRevisionMismatch);
        }
        Ok(Self { head: root, relations })
    }

    fn from_admitted389(
        root: Arc<crate::DirectRelationSetRoot>,
        admitted: crate::direct_relation_root::AdmittedCheckpointLineage389,
    ) -> Result<Self, RuntimeRecoveryError> {
        let (mut births, mut coordinates) = admitted.into_lineage_for_root458(&root)?;
        let mut relations = PersistentOrdMap::default();
        for definition in root.semantic_context().schema.relations() {
            let relation = definition.id;
            let leaf = root.relation(relation).ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
            let ranks = births.remove(&relation).ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
            if ranks.len() != leaf.occurrence().occurrence_count() { return Err(RuntimeRecoveryError::BaseRevisionMismatch); }
            let owner = RelationLineage1098::from_exact(leaf, root.revision(),
                leaf.occurrence().iter_occurrence_handles_in_logical_order().zip(ranks).map(|(handle,birth)|
                    Ok((handle,birth,coordinates.remove(&(relation,handle))))))?;
            relations.insert(relation, Arc::new(owner));
        }
        if !births.is_empty() || !coordinates.is_empty() { return Err(RuntimeRecoveryError::BaseRevisionMismatch); }
        Ok(Self { head: root, relations })
    }

    pub(crate) fn new(
        root: Arc<crate::DirectRelationSetRoot>,
        mut provenance: BTreeMap<SemanticId, Vec<kernel_durability::SourceNativeOccurrence>>,
    ) -> Result<Self, RuntimeRecoveryError> {
        let mut relations = PersistentOrdMap::default();
        for definition in root.semantic_context().schema.relations() {
            let relation = definition.id;
            let leaf = root.relation(relation).ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
            let owner = match provenance.remove(&relation) {
                Some(entries) => RelationLineage1098::from_exact(leaf, root.revision(), entries.into_iter().map(|e|
                    Ok((e.handle, e.source_revision, Some(e.coordinates)))))?,
                None => RelationLineage1098::uniform(root.revision()),
            };
            relations.insert(relation, Arc::new(owner));
        }
        if !provenance.is_empty() { return Err(RuntimeRecoveryError::BaseRevisionMismatch); }
        Ok(Self { head: root, relations })
    }

    #[cfg(test)]
    pub(crate) fn retained_birth_bytes388(&self) -> usize {
        self.relations.values().map(|owner| match &owner.births {
            GammaBirthColumn404::Uniform(_) => std::mem::size_of::<RevisionId>(),
            GammaBirthColumn404::Sparse { overrides, .. } => std::mem::size_of::<RevisionId>()
                + overrides.len() * std::mem::size_of::<(kernel_types::StableRowHandle, RevisionId)>(),
        }).sum()
    }

    fn from_full_target392(
        physical: Arc<crate::DirectRelationSetRoot>,
        target: &kernel_revision::Revision,
    ) -> Result<Self, RuntimeRecoveryError> {
        if target.id() != physical.revision() || target.semantic_context() != physical.semantic_context() {
            return Err(RuntimeRecoveryError::BaseRevisionMismatch);
        }
        let mut relations = PersistentOrdMap::default();
        for definition in target.semantic_context().schema.relations() {
            let relation = definition.id;
            let leaf = physical.relation(relation).ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
            let rows = target.state().model.relations.get_shared(&relation);
            let len = rows.map_or(0, kernel_model::SharedRelationRows::len);
            let owner = RelationLineage1098::from_exact(leaf, target.id(), (0..len).map(|rank| {
                match rows {
                    Some(rows) if rows.is_carrier_owned() => {
                        let carrier = rows.carrier_at(rank).ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
                        if carrier.owner() != kernel_model::CarrierOwner::Relation(relation) {
                            return Err(RuntimeRecoveryError::BaseRevisionMismatch);
                        }
                        Ok((carrier.occurrence(), carrier.source_revision(), Some(carrier.semantic_coordinates_arc1084())))
                    }
                    _ => Ok((kernel_types::StableRowHandle { slot: rank, generation: 0 }, target.id(), None)),
                }
            }))?;
            relations.insert(relation, Arc::new(owner));
        }
        Ok(Self { head: physical, relations })
    }

    /// Live migration is bound by shared physical/locator authority or exact
    /// B1 order root. Independent disk recovery explicitly uses its own order audit.
    fn rebind_migration393(
        &self,
        new_root: Arc<crate::DirectRelationSetRoot>,
        source: &crate::DirectRelationSetRoot,
        transport: &kernel_transport::SchemaMigrationTransport,
    ) -> Result<Self, RuntimeRecoveryError> {
        self.rebind_lineage1098(new_root, source, transport,
            |old,new| new.shares_lineage_order1098(old))
    }

    /// Reuse previously proved passthrough lineage precisely if all of
    /// its three original inputs survived: source physical leaf, source
    /// birth owner and target physical leaf. Diffs use native Arc identity,
    /// not hashed/extensional equality. A rewritten relation is a fresh
    /// target birth even when it yielded identical rows.
    fn rebind_residual_lineage1546(&self,new_root:Arc<crate::DirectRelationSetRoot>,
        source:&crate::DirectRelationSetRoot,transport:&kernel_transport::SchemaMigrationTransport,
        prior_source:&Self,prior_target:&Self,prior_target_root:&Arc<crate::DirectRelationSetRoot>,
    )->Result<Self,RuntimeRecoveryError>{
        use std::ops::ControlFlow;
        use kernel_transport::MigrationRelationSliceRef1462 as Slice;
        let invalid=||RuntimeRecoveryError::BaseRevisionMismatch;
        if !std::ptr::eq(self.head.as_ref(),source)||!Arc::ptr_eq(&prior_target.head,prior_target_root)
            ||new_root.revision()<=source.revision()||prior_source.head.revision()>=source.revision()
            ||source.semantic_context()!=transport.source()||new_root.semantic_context()!=transport.target()
            ||prior_source.head.semantic_context()!=transport.source()||prior_target.head.semantic_context()!=transport.target(){
            return Err(invalid());
        }
        let mut relations=prior_target.relations.clone();
        let mut checked=0usize;
        let mut rewritten=0usize;
        let mut recheck=|relation|{
            let Some(Slice::Passthrough{relation:original})=transport.relation_slice_ref1462(relation)else{
                return ControlFlow::Continue(());
            };
            let Some(old)=source.relation(original)else{return ControlFlow::Break(invalid())};
            let Some(new)=new_root.relation(relation)else{return ControlFlow::Break(invalid())};
            let Some(owner)=self.relations.get(&original)else{return ControlFlow::Break(invalid())};
            if relation!=original||!new.shares_lineage_order1098(old){return ControlFlow::Break(invalid());}
            checked+=1;
            if !relations.get(&relation).is_some_and(|prior|Arc::ptr_eq(prior,owner)){
                relations=std::mem::take(&mut relations).into_insert1085(relation,Arc::clone(owner)).0;
            }
            ControlFlow::Continue(())
        };
        if let ControlFlow::Break(e)=prior_source.head.try_compare_relation_owners1546(source,&mut recheck){return Err(e);}
        if let ControlFlow::Break(e)=prior_target.head.try_compare_relation_owners1546(new_root.as_ref(),&mut recheck){return Err(e);}
        if let ControlFlow::Break(e)=prior_source.relations.try_compare_storage_changes1546(&self.relations,Arc::ptr_eq,
            |relation,_,_|recheck(*relation)){return Err(e);}
        let mut uniform=None;
        for relation in transport.rewritten_relation_targets1546(){
            if new_root.relation(relation).is_none(){return Err(invalid());}
            let owner=uniform.get_or_insert_with(||Arc::new(RelationLineage1098::uniform(new_root.revision())));
            relations=relations.into_insert1085(relation,Arc::clone(owner)).0;
            rewritten+=1;
        }
        if relations.len()!=new_root.relation_count(){return Err(invalid());}
        #[cfg(test)]
        if std::env::var_os("CFMD_MIGRATION_TIMING1112").is_some(){
            eprintln!("CONT1546_SPARSE_LINEAGE checked={checked} rewritten={rewritten} roster={}",relations.len());
        }
        let _=(checked,rewritten);
        Ok(Self{head:new_root,relations})
    }

    fn rebind_recovered_migration1098(
        &self,
        new_root: Arc<crate::DirectRelationSetRoot>,
        source: &crate::DirectRelationSetRoot,
        transport: &kernel_transport::SchemaMigrationTransport,
    ) -> Result<Self, RuntimeRecoveryError> {
        self.rebind_lineage1098(new_root, source, transport, |old,new|
            old.occurrence().next_occurrence_slot() == new.occurrence().next_occurrence_slot()
            && old.occurrence().iter_occurrence_handles_in_logical_order().eq(new.occurrence().iter_occurrence_handles_in_logical_order()))
    }

    fn rebind_lineage1098(
        &self,
        new_root: Arc<crate::DirectRelationSetRoot>,
        source: &crate::DirectRelationSetRoot,
        transport: &kernel_transport::SchemaMigrationTransport,
        certify_passthrough: impl Fn(&crate::DirectRelationRoot, &crate::DirectRelationRoot) -> bool,
    ) -> Result<Self, RuntimeRecoveryError> {
        use kernel_transport::MigrationRelationSliceRef1462 as Slice;
        let invalid=||RuntimeRecoveryError::BaseRevisionMismatch;
        if !std::ptr::eq(self.head.as_ref(),source)||new_root.revision()<=source.revision()
            ||source.semantic_context()!=transport.source()||new_root.semantic_context()!=transport.target(){
            return Err(invalid());
        }
        // Every unchanged relation already has exact immutable lineage under
        // the pinned source. Only removed or rewritten keys incur COW.
        let mut relations=self.relations.clone();
        let mut uniform1476=None;
        for (&relation,_) in &self.relations{
            if new_root.semantic_context().schema.relation(relation).is_none(){
                relations=relations.into_remove1085(&relation).0;
            }
        }
        for definition in new_root.semantic_context().schema.relations(){
            let relation=definition.id;
            let new_leaf=new_root.relation(relation).ok_or_else(invalid)?;
            match transport.relation_slice_ref1462(relation).ok_or_else(invalid)?{
                Slice::Passthrough{relation:original}=>{
                    let old=source.relation(original).ok_or_else(invalid)?;
                    if relation!=original||!certify_passthrough(old,new_leaf)||!relations.contains_key(&original){
                        return Err(invalid());
                    }
                }
                Slice::RowLocal{..}|Slice::Query{..}=>{
                    let owner=uniform1476.get_or_insert_with(||Arc::new(RelationLineage1098::uniform(new_root.revision())));
                    relations=relations.into_insert1085(relation,Arc::clone(owner)).0;
                }
            }
        }
        if relations.len()!=new_root.relation_count(){return Err(invalid());}
        Ok(Self{head:new_root,relations})
    }

    /// Canonically bind B1-issued mixed edits to the original retained Carrier
    /// birth lineage. A sparse B1 leaf can predate the current HEAD; its
    /// revision is not the creation epoch of a surviving occurrence.
    pub(crate) fn issue_canonical_mixed_effect823(
        &self,
        physical_effect: &kernel_semantics::CarrierCommitEffect,
    ) -> Result<kernel_semantics::CarrierCommitEffect, PhysicalExecutionError> {
        use kernel_semantics::CarrierMutation;
        let mut mutations = Vec::with_capacity(physical_effect.mutations().len());
        for mutation in physical_effect.mutations() {
            let reissued = match mutation {
                CarrierMutation::Create { new } => CarrierMutation::Create {
                    new: Arc::clone(new),
                },
                CarrierMutation::Delete { source, old } => {
                    let kernel_model::CarrierOwner::Relation(relation) = source.owner else {
                        return Err(PhysicalExecutionError::InvalidRevisionTransition);
                    };
                    let birth = self.origin(relation, source.occurrence).ok_or(
                        PhysicalExecutionError::LogicalPhysicalStateMismatch(relation),
                    )?;
                    let coordinates = self.coordinates458(relation, source.occurrence).ok_or(
                        PhysicalExecutionError::LogicalPhysicalStateMismatch(relation),
                    )?;
                    let row = old.relation_row_arc().ok_or(
                        PhysicalExecutionError::InvalidRevisionTransition,
                    )?;
                    CarrierMutation::Delete {
                        source: *source,
                        old: Arc::new(kernel_model::Carrier::new_relation_occurrence(
                            relation, row, birth,
                            source.occurrence, Arc::from(coordinates),
                        )),
                    }
                }
                CarrierMutation::Update { source, old, new } => {
                    let kernel_model::CarrierOwner::Relation(relation) = source.owner else {
                        return Err(PhysicalExecutionError::InvalidRevisionTransition);
                    };
                    let birth = self.origin(relation, source.occurrence).ok_or(
                        PhysicalExecutionError::LogicalPhysicalStateMismatch(relation),
                    )?;
                    let coordinates = self.coordinates458(relation, source.occurrence).ok_or(
                        PhysicalExecutionError::LogicalPhysicalStateMismatch(relation),
                    )?;
                    let before = old.relation_row_arc().ok_or(
                        PhysicalExecutionError::InvalidRevisionTransition,
                    )?;
                    let after = new.relation_row_arc().ok_or(
                        PhysicalExecutionError::InvalidRevisionTransition,
                    )?;
                    CarrierMutation::Update {
                        source: *source,
                        old: Arc::new(kernel_model::Carrier::new_relation_occurrence(
                            relation, before, birth,
                            source.occurrence, Arc::from(coordinates),
                        )),
                        new: Arc::new(kernel_model::Carrier::new_relation_occurrence(
                            relation, after, physical_effect.target_revision(),
                            source.occurrence, Arc::from(coordinates),
                        )),
                    }
                }
            };
            mutations.push(reissued);
        }
        let effect = kernel_semantics::CarrierCommitEffect::new(
            physical_effect.source_revision(), physical_effect.target_revision(), mutations,
        );
        self.validate_transition1084(&effect).map_err(|_| {
            PhysicalExecutionError::InvalidRevisionTransition
        })?;
        Ok(effect)
    }

    fn lookup_origin1084(&self, relation: SemanticId, handle: kernel_types::StableRowHandle) -> Option<(RevisionId, &[kernel_model::CarrierSemanticCoordinate])> {
        if !self.head.relation(relation)?.occurrence().contains_occurrence_handle1056(handle) { return None; }
        let owner = self.relations.get(&relation)?;
        Some((owner.births.get(handle), owner.coordinates.get(&handle).map_or(&[], |keys| keys.as_ref())))
    }
    pub(crate) fn origin(&self, relation: SemanticId, handle: kernel_types::StableRowHandle) -> Option<RevisionId> {
        self.lookup_origin1084(relation, handle).map(|(birth, _)| birth)
    }
    pub(crate) fn coordinates458(&self, relation: SemanticId, handle: kernel_types::StableRowHandle) -> Option<&[kernel_model::CarrierSemanticCoordinate]> {
        self.lookup_origin1084(relation, handle).map(|(_, keys)| keys)
    }
    pub(crate) fn certify_checkpoint_root1072(
        &self, root: &crate::DirectRelationSetRoot,
    ) -> Result<(), PhysicalExecutionError> {
        if !std::ptr::eq(self.head.as_ref(), root) { return Err(PhysicalExecutionError::InvalidRevisionTransition); }
        Ok(())
    }

    fn certified_birth_column1098(&self, root: &crate::DirectRelationSetRoot, relation: SemanticId)
        -> Result<GammaBirthColumn404, PhysicalExecutionError> {
        self.certify_checkpoint_root1072(root)?;
        Ok(self.relations.get(&relation).ok_or(PhysicalExecutionError::InvalidRevisionTransition)?.births.clone())
    }

    /// Artifact-only rebinding and data-free advancement share the exact
    /// immutable order authority; no live rank materialization is permitted.
    pub(crate) fn rebase_head458(&self, head: Arc<crate::DirectRelationSetRoot>) -> Result<Self, RuntimeRecoveryError> {
        if Arc::ptr_eq(&self.head, &head) { return Ok(self.clone()); }
        if head.revision() < self.head.revision() || head.semantic_context() != self.head.semantic_context()
            || head.semantic_context().schema.relations().count() != self.relations.len() {
            return Err(RuntimeRecoveryError::BaseRevisionMismatch);
        }
        for (relation, _) in self.relations.iter() {
            let old = self.head.relation(*relation).ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
            let new = head.relation(*relation).ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
            if !new.shares_lineage_order1098(old) { return Err(RuntimeRecoveryError::BaseRevisionMismatch); }
        }
        Ok(Self { head, relations: self.relations.clone() })
    }

    /// A short-lived issuer receipt for the *existing* runtime P09/P16 edge.
    /// Carrier birth, exact B1 authority and maintained signed deltas are
    /// checked together; the receipt does not own a second durable root.
    pub(crate) fn issue_runtime_update_receipt649(
        &self,
        source: &RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,
        effect: &kernel_semantics::CarrierCommitEffect,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<SourceIssuedRuntimeUpdateReceipt649, PhysicalExecutionError> {
        if !source.source_epoch_token403.certifies(&source.physical)
            || source.revision.id() != source.physical.revision()
            || self.head.revision() != source.revision.id()
            || effect.source_revision() != source.revision.id()
        {
            return Err(PhysicalExecutionError::StalePreparedTransition);
        }
        let candidate = self.prepare_source_issued_root_updates646(
            &source.physical, effect, registry,
        )?;
        let resolved = candidate.source_issued_storage_updates648(
            registry, Some(source.revision.schema_binding()),
        )?;
        let admission = candidate.issue_p16_admission338(
            &source.physical, effect.target_revision(), &source.relation_layouts,
            source.revision.schema_binding(),
        )?;
        let mut expected = BTreeMap::<SemanticId, BTreeMap<kernel_types::StableRowHandle,
            (kernel_query::Row, kernel_query::Row)>>::new();
        for mutation in effect.mutations() {
            let kernel_semantics::CarrierMutation::Update { source: handle, old, new } = mutation else {
                return Err(PhysicalExecutionError::InvalidRevisionTransition);
            };
            let kernel_model::CarrierOwner::Relation(relation) = handle.owner else {
                return Err(PhysicalExecutionError::InvalidRevisionTransition);
            };
            let before = old.relation_row().ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
            let after = new.relation_row().ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
            if expected.entry(relation).or_default().insert(handle.occurrence,
                (before.clone(), after.clone())).is_some() {
                return Err(PhysicalExecutionError::InvalidRevisionTransition);
            }
        }
        if expected.len() != resolved.len() {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        for (relation, edits) in &expected {
            let delta = resolved.get(relation).ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
            if delta.removed_handles().len() != edits.len()
                || delta.inserted_handles() != delta.removed_handles()
            {
                return Err(PhysicalExecutionError::InvalidRevisionTransition);
            }
            for (i, handle) in delta.removed_handles().iter().enumerate() {
                let (before, after) = edits.get(handle)
                    .ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
                if delta.delta().removed.get(i) != Some(before)
                    || delta.delta().inserted.get(i) != Some(after)
                {
                    return Err(PhysicalExecutionError::InvalidRevisionTransition);
                }
            }
        }
        Ok(SourceIssuedRuntimeUpdateReceipt649 {
            candidate, resolved, admission, effect: effect.clone(),
        })
    }

    /// Bind an exact same-handle Update to the one source-issued birth map and
    /// live Physical/B1 authority. The resulting immutable leaf candidates do
    /// not publish a root or WAL; their caller must still certify all derived
    /// artifacts and commit the single durable successor.
    pub(crate) fn prepare_source_issued_updates645(
        &self,
        source: &Arc<crate::DirectRelationSetRoot>,
        effect: &kernel_semantics::CarrierCommitEffect,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<BTreeMap<SemanticId, crate::direct_relation_root::DirectRelationUpdateCandidate644>,
        PhysicalExecutionError>
    {
        let edits = self.source_issued_update_edits646(source, effect)?;
        edits.into_iter().map(|(relation, updates)| {
            let pinned = source.pin_relation_epoch307(relation)?;
            let candidate = pinned.source().prepare_same_handle_updates644(
                effect.target_revision(), &updates, registry,
            )?;
            Ok((relation, candidate))
        }).collect()
    }

    /// Bind the same authenticated edit algebra to the shared root-level P09
    /// producer. Index and quotient successors are derived from its one
    /// Physical/B1 root, never from a separate candidate mirror.
    pub(crate) fn prepare_source_issued_root_updates646(
        &self,
        source: &Arc<crate::DirectRelationSetRoot>,
        effect: &kernel_semantics::CarrierCommitEffect,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<crate::DirectRelationSetCandidate, PhysicalExecutionError> {
        let edits = self.source_issued_update_edits646(source, effect)?;
        source.prepare_source_issued_updates646(
            effect.target_revision(), &edits.into_iter().collect::<Vec<_>>(), registry,
        )
    }

    fn source_issued_update_edits646(
        &self,
        source: &Arc<crate::DirectRelationSetRoot>,
        effect: &kernel_semantics::CarrierCommitEffect,
    ) -> Result<BTreeMap<SemanticId, Vec<(
        kernel_types::StableRowHandle, kernel_query::Row, kernel_query::Row,
    )>>, PhysicalExecutionError> {

        use kernel_semantics::CarrierMutation;
        if effect.source_revision() != source.revision()
            || effect.target_revision() <= source.revision()
            || effect.mutations().is_empty()
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        let mut by_relation = BTreeMap::<SemanticId, Vec<(
            kernel_types::StableRowHandle, kernel_query::Row, kernel_query::Row,
        )>>::new();
        let mut seen = BTreeSet::new();
        for mutation in effect.mutations() {
            let CarrierMutation::Update { source: handle, old, new } = mutation else {
                return Err(PhysicalExecutionError::InvalidRevisionTransition);
            };
            let kernel_model::CarrierOwner::Relation(relation) = handle.owner else {
                return Err(PhysicalExecutionError::InvalidRevisionTransition);
            };
            if handle.revision != effect.source_revision()
                || old.owner() != handle.owner
                || new.owner() != handle.owner
                || old.occurrence() != handle.occurrence
                || new.occurrence() != handle.occurrence
                || new.source_revision() != effect.target_revision()
                || !seen.insert((relation, handle.occurrence))
                || self.lookup_origin1084(relation, handle.occurrence)
                    != Some((old.source_revision(), old.semantic_coordinates()))
            {
                return Err(PhysicalExecutionError::InvalidRevisionTransition);
            }
            let old_row = old.relation_row().ok_or(
                PhysicalExecutionError::InvalidRevisionTransition,
            )?;
            let new_row = new.relation_row().ok_or(
                PhysicalExecutionError::InvalidRevisionTransition,
            )?;
            let pinned = source.pin_relation_epoch307(relation)?;
            if pinned.source().row(handle.occurrence).as_deref()
                != Some(old_row.as_slice())
            {
                return Err(PhysicalExecutionError::LogicalPhysicalStateMismatch(relation));
            }
            by_relation.entry(relation).or_default()
                .push((handle.occurrence, old_row.clone(), new_row.clone()));
        }
        Ok(by_relation)
    }

    pub(crate) fn validate_transition1084(
        &self,
        effect: &kernel_semantics::CarrierCommitEffect,
    ) -> Result<(), RuntimeRecoveryError> {
        use kernel_semantics::CarrierMutation;
        if effect.source_revision() != self.head.revision() || effect.source_revision() >= effect.target_revision() {
            return Err(RuntimeRecoveryError::BaseRevisionMismatch);
        }
        let mut touched = BTreeSet::new();
        for mutation in effect.mutations() {
            let owner = mutation.owner();
            let kernel_model::CarrierOwner::Relation(relation) = owner else {
                return Err(RuntimeRecoveryError::BaseRevisionMismatch);
            };
            let handle = mutation.source().map_or_else(
                || mutation.replacement().map(|new| new.occurrence()),
                |source| Some(source.occurrence),
            ).ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
            if !touched.insert((relation, handle)) {
                return Err(RuntimeRecoveryError::BaseRevisionMismatch);
            }
            if let Some(source) = mutation.source() {
                let old = mutation.previous().ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
                if source.revision != effect.source_revision()
                    || source.owner != old.owner()
                    || source.occurrence != old.occurrence()
                    || self.lookup_origin1084(relation, source.occurrence)
                        != Some((old.source_revision(), old.semantic_coordinates()))
                {
                    return Err(RuntimeRecoveryError::Durability(DurabilityError::Protocol {
                        offset: 0,
                        reason: "WAL old Carrier creation epoch is not certified by checkpoint/B1 lineage",
                    }));
                }
            }
            if let Some(new) = mutation.replacement() {
                if new.owner() != owner
                    || new.source_revision() != effect.target_revision()
                    || (matches!(mutation, CarrierMutation::Update { .. })
                        && new.occurrence() != handle)
                    || (matches!(mutation, CarrierMutation::Create { .. })
                        && self.origin(relation, new.occurrence()).is_some())
                {
                    return Err(RuntimeRecoveryError::Durability(DurabilityError::Protocol {
                        offset: 0,
                        reason: "WAL replacement Carrier lacks exact source-issued occurrence authority",
                    }));
                }
            }
        }
        Ok(())
    }

    pub(crate) fn verify_and_advance(
        &mut self,
        effect: &kernel_semantics::CarrierCommitEffect,
        target: Arc<crate::DirectRelationSetRoot>,
    ) -> Result<(), RuntimeRecoveryError> {
        use kernel_semantics::CarrierMutation;
        self.validate_transition1084(effect)?;
        if target.revision() != effect.target_revision() || target.semantic_context() != self.head.semantic_context() {
            return Err(RuntimeRecoveryError::BaseRevisionMismatch);
        }
        let _phase = cfmd_allocator::AllocationPhase::start("lineage1098_sparse_advance");
        let mut changes = BTreeMap::<SemanticId, Vec<_, cfmd_allocator::MetadataAllocation>>::new();
        for mutation in effect.mutations() {
            let kernel_model::CarrierOwner::Relation(relation) = mutation.owner() else { unreachable!() };
            let leaf = target.relation(relation).ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
            let (handle, birth, keys) = match mutation {
                CarrierMutation::Create { new } => (new.occurrence(), Some(new.source_revision()), Some(new.semantic_coordinates_arc1084())),
                CarrierMutation::Delete { source, .. } => (source.occurrence, None, None),
                CarrierMutation::Update { source, old, new } => (source.occurrence, Some(old.source_revision()), Some(new.semantic_coordinates_arc1084())),
            };
            if leaf.occurrence().contains_occurrence_handle1056(handle) != birth.is_some() {
                return Err(RuntimeRecoveryError::BaseRevisionMismatch);
            }
            changes.entry(relation).or_insert_with(|| Vec::new_in(cfmd_allocator::MetadataAllocation))
                .push((handle, birth, keys, matches!(mutation, CarrierMutation::Update { .. })));
        }
        // The caller supplies a P16-admitted successor. Check relation geometry
        // here as well; unchanged relations cannot silently acquire a new order.
        for (relation, _) in self.relations.iter() {
            let source_leaf = self.head.relation(*relation).ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
            let target_leaf = target.relation(*relation).ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
            if let Some(edits) = changes.get(relation) {
                let creates = edits.iter().filter(|(_, birth, _, update)| birth.is_some() && !update).count();
                let deletes = edits.iter().filter(|(_, birth, _, _)| birth.is_none()).count();
                if source_leaf.occurrence().occurrence_count().checked_sub(deletes).and_then(|n| n.checked_add(creates))
                    != Some(target_leaf.occurrence().occurrence_count())
                    || target_leaf.occurrence().next_occurrence_slot() < source_leaf.occurrence().next_occurrence_slot() {
                    return Err(RuntimeRecoveryError::BaseRevisionMismatch);
                }
            } else if !target_leaf.shares_lineage_order1098(source_leaf) {
                return Err(RuntimeRecoveryError::BaseRevisionMismatch);
            }
        }
        let mut relations = self.relations.clone();
        for (relation, edits) in &mut changes {
            edits.sort_unstable_by_key(|(handle,_,_,_)| *handle);
            let old = relations.get(relation).ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
            let mut owner = old.as_ref().clone();
            let mut birth_edits = Vec::new_in(cfmd_allocator::MetadataAllocation);
            let mut coordinates_changed = false;
            for (handle,birth,keys,update) in edits {
                if !*update { birth_edits.push((*handle,*birth)); }
                let keys = keys.as_ref().filter(|keys| !keys.is_empty());
                if owner.coordinates.get(handle).map(|keys| keys.as_ref()) != keys.map(|keys| keys.as_ref()) {
                    coordinates_changed = true;
                    match keys { Some(keys) => { owner.coordinates.insert(*handle, Arc::clone(keys)); },
                        None => { owner.coordinates.remove(handle); } }
                }
            }
            if !owner.births.patch(&birth_edits) { return Err(RuntimeRecoveryError::BaseRevisionMismatch); }
            if coordinates_changed || !birth_edits.is_empty() { relations.insert(*relation, Arc::new(owner)); }
        }
        self.relations = relations;
        self.head = target;
        Ok(())
    }

}

/// Rebuilds one shared relational observation forest from the independently
/// admitted source-epoch physical authority. Older source epochs require their
/// own certified physical root: the current head is never substituted.
fn rewind_certified_non_relation396(
    state: &mut kernel_model::ModelNonRelationState,
    forward: &kernel_durability::DurableModelDelta,
    inverse: &kernel_durability::DurableModelDelta,
) -> Result<(), RuntimeRecoveryError> {
    let current = state.clone();
    let mut predecessor = current.clone();
    inverse.apply_to_nonrelation(predecessor.non_relation_mut());
    if kernel_durability::DurableModelDelta::between_nonrelation(predecessor.view(), current.view())
        != *forward
        || kernel_durability::DurableModelDelta::between_nonrelation(current.view(), predecessor.view())
            != *inverse
        || forward.complement_from_nonrelation(predecessor.view()) != *inverse
    {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    *state = predecessor;
    Ok(())
}

#[cfg(test)]
mod cont396_inverse_tests {
    use super::*;

    #[test]
    fn non_relation_inverse_checks_algebra_without_claiming_unique_history() {
        let field = SemanticId::new(396_001);
        let entity = kernel_types::EntityId::new(396_002);
        let mut old = kernel_model::ModelNonRelationState::default();
        old.non_relation_mut()
            .fields
            .insert((field, entity), Value::I64(1));
        let mut next = old.clone();
        next.non_relation_mut()
            .fields
            .insert((field, entity), Value::I64(2));
        let forward =
            kernel_durability::DurableModelDelta::between_nonrelation(old.view(), next.view());
        let inverse = forward.complement_from_nonrelation(old.view());
        let mut recovered = next.clone();
        rewind_certified_non_relation396(&mut recovered, &forward, &inverse).unwrap();
        assert_eq!(recovered, old);

        let mut inconsistent_inverse = inverse.clone();
        inconsistent_inverse.fields.clear();
        let mut corrupt = next.clone();
        assert!(
            rewind_certified_non_relation396(&mut corrupt, &forward, &inconsistent_inverse)
                .is_err()
        );
        assert_eq!(corrupt, next, "rejected inverse must not publish a partial predecessor");

        // A field assignment discards its former value. Its inverse cannot
        // be uniquely inferred from the target and forward delta alone.
        // Only a source-epoch receipt/commitment authenticates that value.
        let mut alternative_inverse = inverse.clone();
        alternative_inverse.fields[0].value = Some(Value::I64(99));
        let mut alternative = next.clone();
        rewind_certified_non_relation396(&mut alternative, &forward, &alternative_inverse).unwrap();
        assert_ne!(alternative, old);

        let mut forged_forward = forward.clone();
        forged_forward.fields[0].value = Some(Value::I64(99));
        let mut corrupt = next;
        assert!(rewind_certified_non_relation396(&mut corrupt, &forged_forward, &inverse).is_err());
    }
}

/// Require the exact WAL-issued effect identity, not merely equivalent
/// transition payloads. Plaintext CRC is an error detector, not a MAC.
pub(crate) fn receipt_matches_native_descriptor598(
    receipt: &kernel_durability::DurableRevisionEffectRecord,
    descriptor: &kernel_durability::DurableRevisionDescriptor,
) -> bool {
    receipt.validate_identity().is_ok()
        && receipt.id == descriptor.revision_effect_id.unwrap_or(
            kernel_change::RevisionEffectId(descriptor.transaction_id.raw()),
        )
        && receipt.source_revision == descriptor.source_revision
        && receipt.target_revision == descriptor.target_revision
        && receipt.transaction_id == descriptor.transaction_id
        && receipt.transaction_epoch == descriptor.idempotency_epoch
        && receipt.atomic_group1213 == descriptor.atomic_group1213()
        && receipt.intent == descriptor.intent
        && receipt.change == descriptor.change.canonical_causal_projection()
}

/// Validate the exact annotation/model pair against its pinned predecessor.
fn certify_object_annotations1215(
    source: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
    mutations: &[RevisionRelationMutation<'_>],
    model_delta: &DurableModelDelta,
) -> Result<(), DurableRuntimeCommitError> {
    // A field annotation can describe only a source-relative field change,
    // not authorize selective validation of arbitrary relation columns.
    // The canonical delta is sorted, so validating K annotations requires
    // O(D + K log D) for D changed field coordinates, never O(D * K).
    if mutations.iter().any(|mutation| !mutation.object_field_writes.is_empty()) {
        if model_delta.fields.windows(2).any(|pair| {
            (pair[0].field, pair[0].owner) >= (pair[1].field, pair[1].owner)
        }) {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
        let source_non_relation = source.rowless_revision().non_relation_view();
        let mut annotated_fields = BTreeSet::new();
        for mutation in mutations {
            for write in mutation.object_field_writes {
                let coordinate = (write.field, write.owner);
                let issued_patch = model_delta.fields.binary_search_by_key(
                    &coordinate, |patch| (patch.field, patch.owner),
                ).ok().and_then(|index| model_delta.fields.get(index));
                if !annotated_fields.insert(coordinate)
                    || source.rowless_revision().semantic_context().schema.field(write.field).is_none()
                    || source_non_relation.fields.get(&coordinate) == Some(&write.value)
                    || !issued_patch.is_some_and(|patch| {
                        patch.value.as_ref() == Some(&write.value)
                    })
                {
                    return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
                }
            }
        }
    }
    Ok(())
}

/// The same source-issued field occurrence proof is consumed by ordinary
/// publication and by each private atomic group predecessor.
fn certify_object_field_receipts1215(
    source: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
    mutations: &[RevisionRelationMutation<'_>],
    realized: &[RevisionRelationMutation<'_>],
    model_delta: &DurableModelDelta,
    issued: &SourceIssuedSchemaReceipts410,
) -> Result<(), DurableRuntimeCommitError> {
    let source_revision = source.revision_id();
    // CONT437: one field proof algebra derives from the *actual* model
    // delta, not optional client object_field_writes metadata. A physical
    // column binding consumes one exact source B1 / P08 occurrence; an
    // independent semantic coordinate never fabricates a relation edit.
    let schema = &source.rowless_revision().semantic_context().schema;
    let mut field_witnesses435 = Vec::<ObjectFieldTransitionWitness435>::new();
    for patch in &model_delta.fields {
        let definition = schema.field(patch.field).ok_or(
            PhysicalExecutionError::InvalidRevisionTransition,
        )?;
        let Some(object) = schema.objects().find(|object| {
            object.entity_type == definition.owner
        }) else {
            continue;
        };
        // An annotation describing an object must attach to its actual
        // relation, not an arbitrary unrelated relation mutation.
        if mutations.iter().any(|mutation| {
            mutation.relation != object.relation
                && mutation.object_field_writes.iter().any(|write| {
                    write.owner == patch.owner && write.field == patch.field
                })
        }) {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
        let Some(column) = schema.relation_column_ordinal(
            object.relation, patch.field,
        ) else {
            // No schema column: correctly handled by the exact
            // non-relation delta and its validation/causal footprint.
            continue;
        };
        let identity_column = schema.relation_column_ordinal(
            object.relation, object.identity_column,
        ).ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
        let Some(delta) = realized.iter().find(|mutation| mutation.relation == object.relation).map(|mutation| mutation.delta) else {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        };
        let receipt = issued.transitions.get(&object.relation).ok_or(
            PhysicalExecutionError::InvalidRevisionTransition,
        )?;
        let pinned = source.root().physical.pin_relation_epoch307(object.relation)?;
        let b1 = pinned.admitted_b1_source330()?;
        // A nonrelation lifecycle identity is not the raw Physical
        // historical identity. Derive the raw typed ID only from this
        // exact source delta, never by scanning the object relation.
        let historical_ids = delta.removed.iter().chain(delta.inserted.iter())
            .filter_map(|row| match row.get(identity_column) {
                Some(Value::HistoricalEntityId { entity_type, id })
                    if *entity_type == object.entity_type
                        && certified_object_identity_matches482(*entity_type, *id, patch.owner) => Some(*id),
                _ => None,
            }).collect::<BTreeSet<_>>();
        if historical_ids.len() != 1 {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
        let identity = Value::HistoricalEntityId {
            entity_type: object.entity_type,
            id: *historical_ids.first().ok_or(PhysicalExecutionError::InvalidRevisionTransition)?,
        };
        let source_count = b1.typed_entity_occurrence_count(
            identity_column, object.entity_type,
            *historical_ids.first().ok_or(PhysicalExecutionError::InvalidRevisionTransition)?,
        );
        let occurrence = if source_count == 1 {
            let rank = b1.unique_typed_entity_position(
                identity_column, object.entity_type,
                *historical_ids.first().ok_or(PhysicalExecutionError::InvalidRevisionTransition)?,
            ).ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
            let handle = b1.occurrence_handle_at_position(rank).ok_or(
                PhysicalExecutionError::InvalidRevisionTransition,
            )?;
            let layout = source.relation_layout(object.relation).ok_or(
                PhysicalExecutionError::MissingRuntimeRelationBinding(object.relation),
            )?;
            let reader = source.root().physical.read_relation_epoch320(
                object.relation, layout,
            )?;
            let old_row = reader.source_row_for_handle356(handle).ok_or(
                PhysicalExecutionError::InvalidRevisionTransition,
            )?;
            let old_field = source.rowless_revision().non_relation_view()
                .fields.get(&(patch.field, patch.owner)).ok_or(
                    PhysicalExecutionError::InvalidRevisionTransition,
                )?;
            if old_row.get(identity_column) != Some(&identity)
                || !old_row.get(column).is_some_and(|value|
                    certified_object_field_matches482(value, old_field))
                || !receipt.advance.removed_handles().contains(&handle)
            {
                return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
            }
            ObjectFieldOccurrence436::Existing(handle)
        } else if source_count == 0 {
            let non_relation = source.rowless_revision().non_relation_view();
            if non_relation.lifecycle.entities.contains(&patch.owner)
                || !model_delta.lifecycle_entities_inserted.contains(&patch.owner)
                || !model_delta.carriers.iter().any(|carrier| {
                    carrier.carrier == object.entity_type
                        && carrier.target_present
                        && carrier.inserted.contains(&patch.owner)
                }) || receipt.advance.inserted_handles().len() != delta.inserted.len()
            {
                return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
            }
            let mut born = None;
            for (row, &handle) in delta.inserted.iter()
                .zip(receipt.advance.inserted_handles())
            {
                if row.get(identity_column) == Some(&identity) {
                    if born.is_some() {
                        return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
                    }
                    born = Some(handle);
                }
            }
            ObjectFieldOccurrence436::Born(born.ok_or(
                PhysicalExecutionError::InvalidRevisionTransition,
            )?)
        } else {
            // None from B1 unique-position does not imply absence.
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        };
        let matching_target = delta.inserted.iter().filter(|row| {
            row.get(identity_column) == Some(&identity)
                && patch.value.as_ref().is_some_and(|value| {
                    row.get(column).is_some_and(|physical|
                        certified_object_field_matches482(physical, value))
                })
        }).count();
        if (patch.value.is_some() && matching_target != 1)
            || (patch.value.is_none() && delta.inserted.iter().any(|row| {
                row.get(identity_column) == Some(&identity)
            }))
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
        field_witnesses435.push(ObjectFieldTransitionWitness435 {
            source_revision,
            object_relation: object.relation,
            owner: patch.owner,
            historical_id: *historical_ids.first().ok_or(PhysicalExecutionError::InvalidRevisionTransition)?,
            field: patch.field,
            occurrence,
            physical_column: Some(column),
        });
    }
    // Re-admit every certificate from exactly the same source and P08
    // receipt consumed by publication, before taking the durability lock.
    for proof in &field_witnesses435 {
        let pinned = issued.source_root.pin_relation_epoch307(proof.object_relation)?;
        let b1 = pinned.admitted_b1_source330()?;
        let object = schema.object(proof.object_relation).ok_or(
            PhysicalExecutionError::InvalidRevisionTransition,
        )?;
        let identity_column = schema.relation_column_ordinal(
            proof.object_relation, object.identity_column,
        ).ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
        let verified = match proof.occurrence {
            ObjectFieldOccurrence436::Existing(handle) => {
                b1.unique_typed_entity_position(identity_column, object.entity_type, proof.historical_id)
                    .and_then(|rank| b1.occurrence_handle_at_position(rank)) == Some(handle)
                    && certified_object_identity_matches482(object.entity_type, proof.historical_id, proof.owner)
                    && issued.transitions.get(&proof.object_relation).is_some_and(|intent| {
                        intent.advance.removed_handles().contains(&handle)
                    })
            }
            ObjectFieldOccurrence436::Born(handle) => {
                b1.typed_entity_occurrence_count(identity_column, object.entity_type, proof.historical_id) == 0
                    && certified_object_identity_matches482(object.entity_type, proof.historical_id, proof.owner)
                    && issued.transitions.get(&proof.object_relation).is_some_and(|intent| {
                        intent.advance.inserted_handles().contains(&handle)
                    })
                    && model_delta.lifecycle_entities_inserted.contains(&proof.owner)
                    && model_delta.carriers.iter().any(|carrier| {
                        carrier.carrier == object.entity_type
                            && carrier.target_present
                            && carrier.inserted.contains(&proof.owner)
                    })
            }
        };
        if proof.source_revision != source_revision || !verified
            || schema.relation_column_ordinal(proof.object_relation, proof.field)
                != proof.physical_column
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition.into());
        }
    }
    Ok(())
}

/// Issue normalized, exact edits from an immutable predecessor. The caller
/// must consume these same transitions when preparing the successor.
fn group_cascade_edits1215<'a>(cascade: &'a SourceIssuedCascadeTransition450, raw: &[RevisionRelationMutation<'_>]) -> Vec<RevisionRelationMutation<'a>> {
    cascade.relations.mutations.iter().map(|(relation, delta)| RevisionRelationMutation {
        relation: *relation, delta, object_field_writes: &[],
        authorization: raw.iter().find(|m| m.relation == *relation).map_or_else(Default::default, |m| m.authorization),
    }).collect()
}

fn issue_group_relation_receipts1215(
    source: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
    edits: &[RevisionRelationMutation<'_>],
    target: RevisionId,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<SourceIssuedSchemaReceipts410, DurableRuntimeCommitError> {
    let mut issued = SourceIssuedSchemaReceipts410 {
        source_root: Arc::clone(&source.root().physical),
        source_identity: source.root().root_identity,
        transitions: BTreeMap::new(),
    };
    for edit in edits {
        if edit.delta.is_empty() { return Err(PhysicalExecutionError::InvalidRevisionTransition.into()); }
        let pinned = source.root().physical.pin_relation_epoch307(edit.relation)?;
        let advance = pinned.derive_receipt320(target, edit.delta, registry)?;
        pinned.certify_receipt(target, edit.delta, &advance)?;
        let removed_physical = advance.removed_handles().iter().map(|handle| {
            pinned.source().locations_map().get(handle).copied().ok_or(
                PhysicalExecutionError::LogicalPhysicalStateMismatch(edit.relation),
            )
        }).collect::<Result<Vec<_>, _>>()?;
        if issued.transitions.insert(edit.relation, SourceBoundOccurrenceIntent { advance, removed_physical }).is_some() {
            return Err(PhysicalExecutionError::DuplicateRelationMutation(edit.relation).into());
        }
    }
    SourceIssuedObjectCarrierEffect541::from_p08_receipts(source, &issued)?;
    Ok(issued)
}

fn canonical_client_relation_mutations1163(
    mutations: &[RevisionRelationMutation<'_>],
) -> Result<Vec<kernel_durability::DurableRelationMutation>, DurableRuntimeCommitError> {
    let mut client_mutations = mutations.iter().map(|mutation| {
        if (!mutation.object_field_writes.is_empty() && !mutation.authorization.relation_write)
            || mutation.object_field_writes.windows(2).any(|pair| {
                (pair[0].owner, pair[0].field) >= (pair[1].owner, pair[1].field)
            })
        {
            return Err(PhysicalExecutionError::InvalidRevisionTransition);
        }
        Ok(kernel_durability::DurableRelationMutation {
            relation: mutation.relation,
            inserted: mutation.delta.inserted.clone(),
            removed: mutation.delta.removed.clone(),
            object_field_writes: mutation.object_field_writes.to_vec(),
            authorization: mutation.authorization,
        })
    }).collect::<Result<Vec<_>, _>>()?;
    client_mutations.sort_by_key(|mutation| mutation.relation);
    if let Some(pair) = client_mutations.windows(2)
        .find(|pair| pair[0].relation == pair[1].relation)
    {
        return Err(PhysicalExecutionError::DuplicateRelationMutation(pair[0].relation).into());
    }
    Ok(client_mutations)
}

/// Replay the exact same-schema suffix on the independently rebuilt original
/// Forest, once per owner/epoch. Keep the original capsules as durable receipts;
/// the temporary successor exists only to detect intermediate changes.
fn certify_native_cohort_suffix1162(
    capsules: &[(u32,RelCausalCapsule)], formation: RevisionId, boundary: RevisionId,
    context: &kernel_schema::SemanticContext, registry: &kernel_semantics::SemanticRegistry,
    history: impl FnOnce(RevisionId,RevisionId,&BTreeSet<SemanticId>) -> Option<BTreeMap<RevisionId,BTreeMap<SemanticId,RelationDelta>>>,
    effect_at: impl Fn(RevisionId) -> Option<u128>,
    physical: Option<&crate::DirectRelationSetRoot>,
) -> Result<AdmissionCost1098,DurableRuntimeCommitError> {
    let invalid = || DurableRuntimeCommitError::SchemaAwareTransitionUnavailable { revision: formation };
    let span = boundary.raw().checked_sub(formation.raw()).ok_or_else(invalid)?;
    if span > MIGRATION_SUFFIX_RECORDS1090 as u64 { return Err(invalid()); }
    let _phase = cfmd_allocator::AllocationPhase::start("cont1162_native_cohort_suffix");
    let mut groups = BTreeMap::<usize,Vec<(usize,RelCausalCapsule)>>::new();
    let mut relations = BTreeSet::new();
    for (_,capsule) in capsules {
        let (owner,index,_,_,_) = capsule.forest_source_route732().ok_or_else(invalid)?;
        if capsule.revision() != formation { return Err(invalid()); }
        relations.extend(capsule.source_relations());
        groups.entry(owner).or_default().push((index,capsule.clone()));
    }
    let mut groups = groups.into_values().map(|mut roots| {
        roots.sort_by_key(|(index,_)| *index);
        let roots = roots.into_iter().map(|(_,root)| root).collect::<Vec<_>>();
        let relations = roots.iter().flat_map(RelCausalCapsule::source_relations).collect::<BTreeSet<_>>();
        (roots,relations)
    }).collect::<Vec<_>>();
    let mut counts = BTreeMap::new();
    if let Some(physical) = physical {
        if physical.revision() != formation { return Err(invalid()); }
        for &relation in &relations { counts.insert(relation,physical.relation(relation).ok_or_else(invalid)?.logical_row_count()); }
    }
    let mut cost = AdmissionCost1098::default();
    let mut deltas = history(formation,boundary,&relations).ok_or_else(invalid)?;
    for step in 1..=span {
        let revision = RevisionId::new(formation.raw()+step);
        let effect = effect_at(revision).ok_or_else(invalid)?;
        cost.work = cost.work.saturating_add(32);
        let Some(delta) = deltas.remove(&revision) else { continue; };
        for (&relation,change) in &delta {
            if let Some(count) = counts.get_mut(&relation) { *count = count.saturating_add(change.inserted.len()); }
            let rows = change.inserted.len().saturating_add(change.removed.len());
            cost.coordinates = cost.coordinates.saturating_add(rows);
            for row in change.inserted.iter().chain(&change.removed) {
                let units = row.iter().map(|value| kernel_semantics::semantic_value_work_estimate(value).total_units()).sum::<usize>();
                cost.work = cost.work.saturating_add(units.saturating_mul(8));
                cost.bytes = cost.bytes.saturating_add(u64::try_from(units.saturating_mul(8)).unwrap_or(u64::MAX));
            }
        }
        for (roots,source_relations) in &mut groups {
            let relevant = delta.iter().filter(|(relation,_)| source_relations.contains(relation))
                .map(|(&relation,change)| (relation,change.clone())).collect::<BTreeMap<_,_>>();
            if relevant.is_empty() { continue; }
            if physical.is_some() {
                let mut meter = NativeCohortMeter1161::default();
                for root in roots.iter() { meter.charge_counts1162(root,&context.schema,|relation| counts.get(&relation).copied(),&mut cost)?; }
            }
            let successor = RelCausalCapsule::advance_native_cohort_unchanged1162(roots,revision,&relevant,context,registry)
                .map_err(PhysicalExecutionError::from)?;
            let Some(successor) = successor else { return Err(DurableRuntimeCommitError::GuardDependencyConflict(RuntimeTransitionRebaseConflict {
                source_revision: formation,current_revision: boundary,conflicting_effects: Vec::new(),coordination_effects: vec![effect],coordinates: Vec::new(),opaque_effects: Vec::new(),
            })); };
            *roots = successor;
        }
    }
    if !deltas.is_empty() { return Err(invalid()); }
    Ok(cost)
}

fn reconstruct_native_cohort_group1161(
    physical: &crate::DirectRelationSetRoot,
    binding: &kernel_semantics::SchemaBinding,
    group: &[kernel_durability::DurableRelationalCausalObservation],
    registry: &kernel_semantics::SemanticRegistry,
    seal: [u8;32],
) -> Result<Vec<(u32, RelCausalCapsule)>, RuntimeRecoveryError> {
    let mut result = Vec::with_capacity(group.len());
    let invalid = || RuntimeRecoveryError::BaseRevisionMismatch;
    let first = group[0].forest_cohort_receipt732.ok_or_else(invalid)?;
    let revision = physical.revision();
    let semantic = physical.semantic_context().revision();
    if first.root_count as usize != group.len() || first.semantic_revision != semantic { return Err(invalid()); }
    let mut roots = Vec::with_capacity(group.len());
    for (root,item) in group.iter().enumerate() {
        let receipt = item.forest_cohort_receipt732.ok_or_else(invalid)?;
        if receipt.native_source1160 != Some(seal) || receipt.group_commitment != first.group_commitment
            || receipt.semantic_revision != semantic || receipt.root_count != first.root_count || receipt.node_count != first.node_count
            || receipt.root_index as usize != root || item.observed_revision != revision
            || item.source_transition_epoch != Some(1) || !item.intent_prefix.is_empty()
            || item.plan_factor_count_commitment700.is_some() || item.multi_root_count_receipt703.is_some() || item.mixed_count_sum_receipt707.is_some()
        { return Err(invalid()); }
        roots.push((item.observation_id,receipt.root_node,item.query.clone()));
    }
    let manifest = kernel_durability::canonical_forest_cohort_commitment732(revision,semantic,1,first.node_count,&roots).map_err(|_| invalid())?;
    if kernel_durability::native_forest_cohort_commitment1160(manifest,seal) != first.group_commitment { return Err(invalid()); }
    let queries = roots.into_iter().map(|(_,_,query)| query).collect::<Vec<_>>();
    let relations = queries.iter().flat_map(RelExpr::scan_relations).collect::<BTreeSet<_>>();
    let reader = PinnedDirectRelationRead::bind(physical,revision).map_err(PhysicalExecutionError::from)?;
    if native_cohort_physical_seal1161(physical,&relations)? != seal { return Err(invalid()); }
    let forest = Arc::new(kernel_query::RelObservationForest::build_source_native_cohort1160(
        &queries,&reader,binding,registry,revision,
    ).map_err(PhysicalExecutionError::from)?);
    for (root,item) in group.iter().enumerate() {
        let receipt = item.forest_cohort_receipt732.ok_or_else(invalid)?;
        let capsule = RelCausalCapsule::capture_forest_root(Arc::clone(&forest),root).map_err(PhysicalExecutionError::from)?;
        let (_, index,count,node,nodes) = capsule.forest_source_route732().ok_or_else(invalid)?;
        if (index,count,node,nodes) != (root,receipt.root_count as usize,receipt.root_node as usize,receipt.node_count as usize) { return Err(invalid()); }
        result.push((item.observation_id,capsule));
    }
    Ok(result)
}

/// A borrowed, literal prefix over the one admitted B1/Physical source.
/// Source-plan formation reads surviving source occurrences first, followed
/// by the ordered inserts. Incrementally maintained Set slots are not that
/// order after a removal, even when the canonical support agrees.
struct GroupLiteralPrefixRead1226<'a> {
    source: PinnedDirectRelationRead<'a>,
    edits: BTreeMap<SemanticId, Vec<&'a kernel_durability::DurableRelationMutation, cfmd_allocator::HistoryScratchAllocation>>,
}

impl kernel_query::RelationReadSource for GroupLiteralPrefixRead1226<'_> {
    fn row_count(&self, relation: SemanticId) -> Result<usize, kernel_query::RelQueryError> {
        let count = self.source.row_count(relation)?;
        let Some(edits) = self.edits.get(&relation) else { return Ok(count); };
        let invalid = kernel_query::RelQueryError::InvalidRevisionTransition;
        let (removed, inserted) = edits.iter().try_fold((0usize, 0usize), |(r, i), edit| {
            Some((r.checked_add(edit.removed.len())?, i.checked_add(edit.inserted.len())?))
        }).ok_or(invalid.clone())?;
        count.checked_sub(removed).and_then(|n| n.checked_add(inserted)).ok_or(invalid)
    }

    fn visit_rows(&self, relation: SemanticId, visitor: &mut dyn FnMut(&[Value]) -> Result<(), kernel_query::RelQueryError>) -> Result<(), kernel_query::RelQueryError> {
        let Some(edits) = self.edits.get(&relation) else { return self.source.visit_rows(relation, visitor); };
        let mut removed = std::collections::HashMap::<&[Value], usize>::new();
        for edit in edits {
            for row in &edit.removed {
                let count = removed.entry(row.as_slice()).or_default();
                *count = count.checked_add(1).ok_or(kernel_query::RelQueryError::InvalidRevisionTransition)?;
            }
        }
        self.source.visit_rows(relation, &mut |row| {
            if let Some(count) = removed.get_mut(row).filter(|count| **count != 0) {
                *count -= 1;
                Ok(())
            } else { visitor(row) }
        })?;
        if removed.values().any(|count| *count != 0) { return Err(kernel_query::RelQueryError::InvalidRevisionTransition); }
        for edit in edits { for row in &edit.inserted { visitor(row)?; } }
        Ok(())
    }
}

fn reconstruct_group_relational_capsules1226(
    source: &RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,
    observations: &[kernel_durability::DurableRelationalCausalObservation],
    registry: &kernel_semantics::SemanticRegistry,
    certified: Option<&dyn kernel_durability::PublishedNativeReplayEvidence557>,
) -> Result<Vec<(u32, RelCausalCapsule)>, RuntimeRecoveryError> {
    let schema = &source.rowless_revision().semantic_context().schema;
    let uses_ordered = |o: &kernel_durability::DurableRelationalCausalObservation| o.intent_prefix.segments_oldest_first().iter()
        .flat_map(|segment| segment.iter()).any(|edit| schema.owned_relationship(edit.relation).is_some() || schema.object(edit.relation).is_some() || !edit.object_field_writes.is_empty());
    if !observations.iter().any(uses_ordered) {
        return reconstruct_certified_relational_capsules(source, observations, registry, certified);
    }
    let mut ordinary = Vec::new_in(cfmd_allocator::HistoryScratchAllocation);
    let mut result = Vec::with_capacity(observations.len());
    for observation in observations {
        if !uses_ordered(observation) { ordinary.push(observation.clone()); continue; }
        if observation.observed_revision != source.revision_id()
            || observation.plan_factor_count_commitment700.is_some() || observation.multi_root_count_receipt703.is_some()
            || observation.mixed_count_sum_receipt707.is_some() || observation.forest_cohort_receipt732.is_some() {
            return Err(RuntimeRecoveryError::BaseRevisionMismatch);
        }
        let segments = observation.intent_prefix.segments_oldest_first();
        let revision = source.revision_id().raw().checked_add(u64::try_from(segments.len()).map_err(|_| RuntimeRecoveryError::BaseRevisionMismatch)?)
            .map(RevisionId::new).ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
        let mut edits = BTreeMap::new();
        for segment in segments { for edit in segment {
            edits.entry(edit.relation).or_insert_with(|| Vec::new_in(cfmd_allocator::HistoryScratchAllocation)).push(edit);
        } }
        let reader = GroupLiteralPrefixRead1226 { source: source.admitted_relation_reader409(observation.query.scan_relations())?, edits };
        let (mut forest, _) = kernel_query::RelObservationForest::build_with_stats_source_bound(
            std::slice::from_ref(&observation.query), &reader, source.rowless_revision().schema_binding(), registry,
        ).map_err(PhysicalExecutionError::from)?;
        forest.bind_revision(revision).map_err(PhysicalExecutionError::from)?;
        let capsule = RelCausalCapsule::capture_forest_root(Arc::new(forest), 0).map_err(PhysicalExecutionError::from)?;
        let epoch = observation.source_transition_epoch.ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
        result.push((observation.observation_id, capsule.with_source_issued_transition_epoch692(epoch)));
    }
    result.extend(reconstruct_certified_relational_capsules(source, &ordinary, registry, certified)?);
    result.sort_by_key(|(id, _)| *id);
    Ok(result)
}

fn reconstruct_certified_relational_capsules(
    source: &RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,
    observations: &[kernel_durability::DurableRelationalCausalObservation],
    registry: &kernel_semantics::SemanticRegistry,
    certified: Option<&dyn kernel_durability::PublishedNativeReplayEvidence557>,
) -> Result<Vec<(u32, RelCausalCapsule)>, RuntimeRecoveryError> {
    if observations.is_empty() {
        return Ok(Vec::new());
    }
    if observations.iter().any(|item| item.forest_cohort_receipt732.is_some()) {
        let mut groups = BTreeMap::<Option<[u8; 32]>, Vec<kernel_durability::DurableRelationalCausalObservation>>::new();
        for item in observations {
            groups.entry(item.forest_cohort_receipt732.map(|receipt| receipt.group_commitment))
                .or_default().push(item.clone());
        }
        let mut result = Vec::with_capacity(observations.len());
        for (commitment, mut group) in groups {
            if commitment.is_some() {
                group.sort_by_key(|item| item.forest_cohort_receipt732.unwrap().root_index);
            }
            if let Some(seal) = group.first().and_then(|item| item.forest_cohort_receipt732).and_then(|receipt| receipt.native_source1160) {
                let _reader=source.admitted_relation_reader409(group.iter().flat_map(|item|item.query.scan_relations()))?;
                result.extend(reconstruct_native_cohort_group1161(
                    &source.physical, source.rowless_revision().schema_binding(), &group, registry, seal,
                )?);
                continue;
            }
            if group.iter().any(|item| item.forest_cohort_receipt732.is_some_and(|receipt| receipt.native_source1160.is_some())) {
                return Err(RuntimeRecoveryError::BaseRevisionMismatch);
            }
            let expected = group.iter().map(|item| (item.observation_id, item.forest_cohort_receipt732))
                .collect::<BTreeMap<_, _>>();
            for item in &mut group { item.forest_cohort_receipt732 = None; }
            let recovered = reconstruct_certified_relational_capsules(source, &group, registry, certified)?;
            if recovered.len() != group.len() {
                return Err(RuntimeRecoveryError::BaseRevisionMismatch);
            }
            for (observation_id, capsule) in recovered {
                if let Some(receipt) = expected.get(&observation_id).copied().flatten() {
                    let Some((_, root, count, node, nodes)) = capsule.forest_source_route732() else {
                        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
                    };
                    if (root, count, node, nodes) != (
                        receipt.root_index as usize, receipt.root_count as usize,
                        receipt.root_node as usize, receipt.node_count as usize,
                    ) || capsule.revision() != observations.iter()
                        .find(|item| item.observation_id == observation_id)
                        .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?.observed_revision
                    {
                        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
                    }
                }
                result.push((observation_id, capsule));
            }
        }
        result.sort_by_key(|(id, _)| *id);
        return Ok(result);
    }
    let epoch = source.revision_id();
    if observations
        .iter()
        .any(|observation| observation.observed_revision > epoch)
    {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    let context = source.rowless_revision().semantic_context();
    let queries = observations
        .iter()
        .map(|observation| observation.query.clone())
        .collect::<Vec<_>>();
    let relations = queries
        .iter()
        .flat_map(RelExpr::scan_relations)
        .collect::<BTreeSet<_>>();
    let reader = source.admitted_relation_reader409(relations.iter().copied())?;
    let native_pair_shape = observations.len() == 2
        && observations.iter().enumerate().all(|(root,item)| item.multi_root_count_receipt703.is_some_and(|receipt|
            receipt.root_count == 2 && receipt.root_index == root as u32 && receipt.initial_revision == item.observed_revision)
            && item.source_transition_epoch == Some(1) && item.intent_prefix.is_empty())
        && kernel_query::SourceMultiRootFactorCountWitness702::admits_count_roots703(&queries)
        && queries.iter().all(|query| query.is_native_count_shape1157(&context.schema));
    let native_mixed_shape = observations.len() == 2
        && observations.iter().enumerate().all(|(root,item)| item.mixed_count_sum_receipt707.is_some_and(|receipt|
            receipt.root_count == 2 && receipt.root_index == root as u32) && item.intent_prefix.is_empty())
        && kernel_query::RelObservationForest::admits_source_native_mixed1159(&queries,&context.schema);
    let mut forest = if native_mixed_shape {
        kernel_query::RelObservationForest::build_source_native_mixed1159(
            &queries,&reader,source.rowless_revision().schema_binding(),registry,epoch,
        ).map_err(PhysicalExecutionError::from)?
    } else if native_pair_shape || (observations.len() == 1 && observations[0].plan_factor_count_commitment700.is_some()
        && queries[0].is_native_count_shape1157(&context.schema)) {
        kernel_query::RelObservationForest::build_source_native_count_roots1158(
            &queries, &reader, source.rowless_revision().schema_binding(), registry, epoch,
        ).map_err(PhysicalExecutionError::from)?
    } else {
        let (mut forest, _) = kernel_query::RelObservationForest::build_with_stats_source_bound(
            &queries, &reader, source.rowless_revision().schema_binding(), registry,
        ).map_err(PhysicalExecutionError::from)?;
        forest.bind_revision(epoch).map_err(PhysicalExecutionError::from)?;
        forest
    };
    // One source-bound forest with independently certified relation and model
    // transitions. Opaque full/schema boundaries cannot be reconstructed from
    // current-head rows and remain explicit errors.
    let earliest = observations
        .iter()
        .map(|observation| observation.observed_revision)
        .min()
        .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
    let mut forests = BTreeMap::<RevisionId, Arc<kernel_query::RelObservationForest>>::new();
    if observations
        .iter()
        .any(|observation| observation.observed_revision == epoch)
    {
        forests.insert(epoch, Arc::new(forest.clone()));
    }
    // Persistent non-relation coordinates share immutable structure with the
    // head. No relation rows are copied or reconstructed for this witness.
    let mut non_relation = source.rowless_revision().clone_non_relation_state();
    let mut typed_relations = BTreeMap::<SemanticId, kernel_query::RelType>::new();
    let mut cursor = epoch;
    while cursor > earliest {
        let durable = certified.ok_or(RuntimeRecoveryError::Durability(
            DurabilityError::Protocol {
                offset: 0,
                reason: "historical relational observation requires certified WAL lineage",
            },
        ))?;
        let receipt = durable
            .receipt(cursor)
            .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
        let effect = source
            .historical
            .carrier_effect_at(cursor)
            .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
        let (semantic_revision, committed, model_inverse) = match &receipt.change {
            kernel_durability::DurableRevisionChange::RelationData {
                semantic_revision,
                carrier_effect: Some(effect),
                ..
            } => (semantic_revision, effect, None),
            kernel_durability::DurableRevisionChange::MixedRevision {
                semantic_revision,
                model_delta,
                model_complement,
                carrier_effect: Some(effect),
                ..
            } => {
                let complement = match model_complement.as_deref() {
                    Some(inverse) => Some((model_delta, inverse)),
                    None if model_delta.is_empty() => None,
                    None => {
                        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
                    }
                };
                (semantic_revision, effect, complement)
            }
            _ => {
                return Err(RuntimeRecoveryError::Durability(
                    DurabilityError::Protocol {
                        offset: 0,
                        reason: "historical relational rewind crosses an uncertified semantic boundary",
                    },
                ));
            }
        };
        if receipt.validate_identity().is_err()
            || !receipt.change.matches_canonical_intent(&receipt.intent)
            || receipt.target_revision != cursor
            || receipt.source_revision >= cursor
            || receipt.source_revision < earliest
            || effect.target_revision() != cursor
            || effect.source_revision() != receipt.source_revision
            || effect != committed
            || *semantic_revision != context.revision()
        {
            return Err(RuntimeRecoveryError::BaseRevisionMismatch);
        }
        if let Some((delta, inverse)) = model_inverse {
            // The inverse is receipt-bound, not deduced uniquely from the
            // target. Confirm bidirectional algebraic consistency before
            // advancing; only the certified receipt authenticates prior values.
            rewind_certified_non_relation396(&mut non_relation, delta, inverse)?;
        }
        let mut forward = BTreeMap::<SemanticId, RelationDelta>::new();
        for mutation in effect.mutations() {
            let kernel_model::CarrierOwner::Relation(relation) = mutation.owner() else {
                return Err(RuntimeRecoveryError::BaseRevisionMismatch);
            };
            if !relations.contains(&relation) {
                continue;
            }
            let ty = match typed_relations.get(&relation) {
                Some(ty) => ty.clone(),
                None => {
                    let ty = RelExpr::Scan(relation)
                        .typecheck(context, registry)
                        .map_err(PhysicalExecutionError::from)?;
                    typed_relations.insert(relation, ty.clone());
                    ty
                }
            };
            let delta = forward.entry(relation).or_insert_with(|| RelationDelta {
                inserted: Vec::new(),
                removed: Vec::new(),
                result_type: ty.clone(),
            });
            if delta.result_type != ty {
                return Err(RuntimeRecoveryError::BaseRevisionMismatch);
            }
            if let Some(old) = mutation.previous() {
                let handle = mutation
                    .source()
                    .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
                if handle.revision != receipt.source_revision
                    || old.owner() != handle.owner
                    || old.occurrence() != handle.occurrence
                {
                    return Err(RuntimeRecoveryError::BaseRevisionMismatch);
                }
                delta.removed.push(
                    old.relation_row()
                        .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?
                        .clone(),
                );
            }
            if let Some(new) = mutation.replacement() {
                if new.owner() != kernel_model::CarrierOwner::Relation(relation)
                    || new.source_revision() != receipt.target_revision
                {
                    return Err(RuntimeRecoveryError::BaseRevisionMismatch);
                }
                delta.inserted.push(
                    new.relation_row()
                        .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?
                        .clone(),
                );
            }
        }
        forest = if forward.is_empty() {
            forest.rewind_certified_unaffected_epoch594(receipt.source_revision, context)
        } else {
            forest.rewind_certified_source_epoch(receipt.source_revision, &forward, context, registry)
        }
        .map_err(PhysicalExecutionError::from)?;
        cursor = receipt.source_revision;
        if observations
            .iter()
            .any(|observation| observation.observed_revision == cursor)
        {
            forests.insert(cursor, Arc::new(forest.clone()));
        }
    }
    if cursor != earliest {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    let mut rebuilt = Vec::with_capacity(observations.len());
    let mut issued_owners = BTreeMap::<(RevisionId,u64),Arc<kernel_query::RelObservationForest>>::new();
    for (root, observation) in observations.iter().enumerate() {
        let shared = Arc::clone(
            forests
                .get(&observation.observed_revision)
                .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?,
        );
        if observation.intent_prefix.is_empty() {
            let shared = if let Some(epoch) = observation.source_transition_epoch {
                Arc::clone(issued_owners.entry((observation.observed_revision,epoch))
                    .or_insert_with(|| kernel_query::RelObservationForest::shared_source_epoch1158(&shared,epoch)))
            } else { shared };
            let capsule = RelCausalCapsule::capture_forest_root(shared, root).map_err(PhysicalExecutionError::from)?;
            rebuilt.push((observation.observation_id,capsule));
            continue;
        }
        let mut prefixed = shared.as_ref().clone();
        let mut revision = observation.observed_revision;
        for segment in observation.intent_prefix.segments_oldest_first() {
            let mut deltas = BTreeMap::<SemanticId, RelationDelta>::new();
            for mutation in segment {
                if !relations.contains(&mutation.relation) {
                    continue;
                }
                let result_type = match typed_relations.get(&mutation.relation) {
                    Some(ty) => ty.clone(),
                    None => {
                        let ty = RelExpr::Scan(mutation.relation)
                            .typecheck(context, registry)
                            .map_err(PhysicalExecutionError::from)?;
                        typed_relations.insert(mutation.relation, ty.clone());
                        ty
                    }
                };
                let slot = deltas
                    .entry(mutation.relation)
                    .or_insert_with(|| RelationDelta {
                        inserted: Vec::new(),
                        removed: Vec::new(),
                        result_type: result_type.clone(),
                    });
                if slot.result_type != result_type {
                    return Err(RuntimeRecoveryError::BaseRevisionMismatch);
                }
                slot.inserted.extend(mutation.inserted.iter().cloned());
                slot.removed.extend(mutation.removed.iter().cloned());
            }
            revision = RevisionId::new(
                revision
                    .raw()
                    .checked_add(1)
                    .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?,
            );
            prefixed = if deltas.is_empty() {
                prefixed.advance_certified_unaffected_epoch596(revision, context)
            } else {
                prefixed
                    .candidate_from_relation_deltas_for_revision(revision, &deltas, context, registry)
                    .map(|(candidate, _)| candidate)
            }
            .map_err(PhysicalExecutionError::from)?;
        }
        let capsule = RelCausalCapsule::capture_forest_root(Arc::new(prefixed), root)
            .map_err(PhysicalExecutionError::from)?;
        rebuilt.push((
            observation.observation_id,
            observation.source_transition_epoch.map_or_else(|| capsule.clone(), |epoch| {
                capsule.with_source_issued_transition_epoch692(epoch)
            }),
        ));
    }
    Ok(rebuilt)
}

pub(crate) fn replay_native_relation_wal_inner381(
    checkpoint: RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,
    scan: &kernel_durability::RecoveryScan,
    registry: &kernel_semantics::SemanticRegistry,
    certified: Option<&dyn kernel_durability::PublishedNativeReplayEvidence557>,
    checkpoint_origins: Option<&mut CheckpointCarrierOrigins382>,
) -> Result<RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>, RuntimeRecoveryError>
{
    replay_native_relation_wal_observed794(
        checkpoint, scan, registry, certified, checkpoint_origins, None,
    )
}

fn replay_native_relation_wal_observed794(
    checkpoint: RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,
    scan: &kernel_durability::RecoveryScan,
    registry: &kernel_semantics::SemanticRegistry,
    certified: Option<&dyn kernel_durability::PublishedNativeReplayEvidence557>,
    checkpoint_origins: Option<&mut CheckpointCarrierOrigins382>,
    mut observe: Option<&mut dyn FnMut(
        &kernel_durability::DurableRevisionDescriptor,
        &RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>,
        &CheckpointCarrierOrigins382,
    ) -> Result<(), RuntimeRecoveryError>>,
) -> Result<RuntimeRevisionBundle<kernel_revision::RowlessRevisionCandidate>, RuntimeRecoveryError>
{
    if checkpoint.revision_id() != scan.base_revision() {
        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
    }
    let mut origins = checkpoint_origins;
    let mut cell = RuntimeRevisionCell::new(checkpoint);
    let mut formations1162 = BTreeMap::<RevisionId,Vec<&kernel_durability::DurableRevisionDescriptor>>::new();
    let mut original_cohorts1162 = BTreeMap::<RevisionId,Vec<(u32,RelCausalCapsule)>>::new();
    let mut group_formations1227 = BTreeMap::<RevisionId,RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>>::new();
    for committed in scan.committed() {
        let descriptor = &committed.descriptor;
        let observations = descriptor.intent.relational_causal_observations();
        if descriptor.intent.client_guard_digest().is_some_and(kernel_durability::ClientIntentGuardDigest::is_atomic_group_guarded1219)
            && observations.iter().any(|item| item.observed_revision != descriptor.source_revision) {
            let first = observations.first().ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?.observed_revision;
            if first < scan.base_revision() || first >= descriptor.source_revision || certified.is_none()
                || observations.iter().any(|item| item.observed_revision != first || item.forest_cohort_receipt732.is_some()
                    || item.plan_factor_count_commitment700.is_some() || item.multi_root_count_receipt703.is_some()
                    || item.mixed_count_sum_receipt707.is_some()) { return Err(RuntimeRecoveryError::BaseRevisionMismatch); }
            formations1162.entry(first).or_default().push(descriptor);
        } else if observations.iter().any(|item| item.forest_cohort_receipt732.is_some_and(|receipt| receipt.native_source1160.is_some())
            && item.observed_revision != descriptor.source_revision) {
            let first = observations.first().ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?.observed_revision;
            if first < scan.base_revision() || first >= descriptor.source_revision || certified.is_none()
                || observations.iter().any(|item| item.observed_revision != first || item.forest_cohort_receipt732.is_none_or(|receipt| receipt.native_source1160.is_none())) {
                return Err(RuntimeRecoveryError::BaseRevisionMismatch);
            }
            formations1162.entry(first).or_default().push(descriptor);
        }
    }
    for committed in scan.committed() {
        let descriptor = &committed.descriptor;
        let source = cell.snapshot()?;
        if descriptor.source_revision != source.revision_id() {
            return Err(RuntimeRecoveryError::BaseRevisionMismatch);
        }
        if let Some(formations) = formations1162.remove(&source.revision_id()) {
            for future in formations {
                let receipt = certified.and_then(|durable| durable.receipt(future.target_revision))
                    .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
                if !receipt_matches_native_descriptor598(receipt,future) { return Err(RuntimeRecoveryError::BaseRevisionMismatch); }
                let capsules = if future.intent.client_guard_digest().is_some_and(kernel_durability::ClientIntentGuardDigest::is_atomic_group_guarded1219) {
                    if group_formations1227.insert(future.target_revision,source.clone()).is_some() { return Err(RuntimeRecoveryError::BaseRevisionMismatch); }
                    reconstruct_group_relational_capsules1226(&source.root,future.intent.relational_causal_observations(),registry,certified)?
                } else {
                    reconstruct_certified_relational_capsules(&source.root,future.intent.relational_causal_observations(),registry,certified)?
                };
                if original_cohorts1162.insert(future.target_revision,capsules).is_some() { return Err(RuntimeRecoveryError::BaseRevisionMismatch); }
            }
        }
        if matches!(
            &descriptor.change,
            kernel_durability::DurableRevisionChange::SchemaMigration
        ) {
            let durable = certified.ok_or(RuntimeRecoveryError::Durability(
                DurabilityError::Protocol {
                    offset: 0,
                    reason: "schema migration requires independently certified durable authority",
                },
            ))?;
            let receipt = durable
                .receipt(descriptor.target_revision)
                .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
            if !receipt_matches_native_descriptor598(receipt, descriptor)
            {
                return Err(RuntimeRecoveryError::BaseRevisionMismatch);
            }
            let kernel_durability::DurableTransactionIntent::SchemaMigration {
                program,
                migration_complement,
                ..
            } = &descriptor.intent
            else {
                return Err(RuntimeRecoveryError::BaseRevisionMismatch);
            };
            let target_context = program.target();
            if migration_complement.source_schema
                != source.rowless_revision().semantic_context().schema.revision
                || migration_complement.target_schema != target_context.schema.revision
            {
                return Err(RuntimeRecoveryError::BaseRevisionMismatch);
            }
            let transport = program
                .verify(source.rowless_revision().semantic_context(), registry)
                .map_err(|_| RuntimeRecoveryError::BaseRevisionMismatch)?;
            for definition in target_context.schema.relations() {
                if !matches!(
                    transport.relation_slice(definition.id),
                    Some(
                        kernel_transport::MigrationRelationSlice::Passthrough { .. }
                            | kernel_transport::MigrationRelationSlice::RowLocal { .. }
                            | kernel_transport::MigrationRelationSlice::Query { .. }
                    )
                ) {
                    return Err(RuntimeRecoveryError::Durability(
                        DurabilityError::Protocol {
                            offset: 0,
                            reason: "native schema migration has no source-certified relation rewrite producer",
                        },
                    ));
                }
            }
            let image = descriptor
                .physical_transition
                .as_ref()
                .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
            if image.incremental
                || image.source_revision != descriptor.source_revision
                || image.target_revision != descriptor.target_revision
                || image.target_schema_revision != target_context.schema.revision
            {
                return Err(RuntimeRecoveryError::BaseRevisionMismatch);
            }
            let physical = crate::DirectRelationSetRoot::recover_source_native_migration393(
                &source.root.physical,
                descriptor.target_revision,
                target_context,
                durable.physical_artifact_specs(),
                &image.relations,
                registry,
                &transport,
            )?;
            if !image.row_local_preimages718.is_empty() {
                crate::DirectRelationSetRoot::certify_row_local_preimages718(
                    &source.root.physical, &physical, &transport, &image.row_local_preimages718,
                )?;
            }
            let source_non_relation = source.rowless_revision().clone_non_relation_state();
            let source_context = source.rowless_revision().semantic_context().clone();
            let non_relation = transport
                .transport_non_relation_state(&source_non_relation)
                .map_err(|_| RuntimeRecoveryError::BaseRevisionMismatch)?;
            let reader =
                PinnedDirectRelationRead::bind(physical.as_ref(), descriptor.target_revision)
                    .map_err(|_| RuntimeRecoveryError::BaseRevisionMismatch)?;
            let semantic =
                kernel_revision::RowlessRevisionCandidate::build_checkpoint_from_admitted_source(
                    descriptor.target_revision,
                    target_context,
                    registry,
                    non_relation,
                    &reader,
                )
                .map_err(|_| RuntimeRecoveryError::BaseRevisionMismatch)?;
            let desired=NativeMaterializationInputs1440::Source(source.root());
            let mut next = RuntimeRevisionBundle::<kernel_revision::RowlessRevisionCandidate>::build_native_checkpoint_impl407(
                semantic,Arc::clone(&physical),desired,registry,None,None,None,
                Some((source.root(), &transport)),
            )?;
            next.historical = source.root.historical.clone();
            next.historical.seal_schema_epoch(
                descriptor.source_revision,
                descriptor.target_revision,
                receipt.id.0,
                source_context,
                source_non_relation,
                program.clone(),
                &next.physical.relation_roots(),
            );
            if let Some(lineage) = origins.as_mut() {
                **lineage = lineage.rebind_recovered_migration1098(
                    physical,
                    source.root.physical.as_ref(),
                    &transport,
                )?;
                next.admit_native_migration_gamma1048(source.root(), lineage, registry)?;
            }
            drop(source);
            cell = RuntimeRevisionCell::new(next);
            if let Some(observer) = observe.as_mut() {
                let observed = cell.snapshot()?;
                observer(descriptor, observed.root(), origins.as_deref()
                    .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?)?;
            }
            continue;
        }
        if matches!(
            &descriptor.change,
            kernel_durability::DurableRevisionChange::FullRevision
                | kernel_durability::DurableRevisionChange::FullRevisionAndMaterializations
        ) {
            let durable = certified.ok_or(RuntimeRecoveryError::Durability(
                DurabilityError::Protocol {
                    offset: 0,
                    reason: "full replacement requires independently certified durable authority",
                },
            ))?;
            let receipt = durable
                .receipt(descriptor.target_revision)
                .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
            if !receipt_matches_native_descriptor598(receipt, descriptor)
            {
                return Err(RuntimeRecoveryError::BaseRevisionMismatch);
            }
            let target = descriptor
                .decode_full_revision(registry)?
                .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
            let image = descriptor
                .physical_transition
                .as_ref()
                .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
            if image.incremental
                || image.source_revision != descriptor.source_revision
                || image.target_revision != descriptor.target_revision
                || image.target_schema_revision != target.semantic_context().schema.revision
            {
                return Err(RuntimeRecoveryError::BaseRevisionMismatch);
            }
            // A separately persisted physical WAL image is mandatory: constructing
            // a root from target rows alone would be self-certification.
            let verified = crate::DirectRelationSetRoot::recover_verified_anchor327(
                &target,
                durable.physical_artifact_specs(),
                &image.relations,
                registry,
            )?;
            let physical = Arc::clone(verified.root());
            let births =
                CheckpointCarrierOrigins382::from_full_target392(Arc::clone(&physical), &target)?;
            let desired = match &descriptor.intent {
                kernel_durability::DurableTransactionIntent::FullRevision {
                    materializations: Some(specs),
                    ..
                } => specs
                    .iter()
                    .map(|spec| RuntimeMaterializationSpec {
                        id: spec.id,
                        query: spec.query.clone(),
                    })
                    .collect::<Vec<_>>(),
                kernel_durability::DurableTransactionIntent::FullRevision {
                    materializations: None,
                    ..
                } => source
                    .root
                    .durable_materialization_specs()
                    .into_iter()
                    .map(|spec| RuntimeMaterializationSpec {
                        id: spec.id,
                        query: spec.query,
                    })
                    .collect::<Vec<_>>(),
                _ => return Err(RuntimeRecoveryError::BaseRevisionMismatch),
            };
            let mut next = RuntimeRevisionBundle::<kernel_revision::RowlessRevisionCandidate>::build_native_checkpoint380(
                target.into_rowless_candidate(), physical, &desired, registry,
            )?;
            // A replacement is an opaque semantic boundary. Earlier causal
            // receipts remain in the durable ledger, never an invented inverse.
            next.historical = source.root.historical.clone();
            next.historical.reset_at(
                descriptor.target_revision,
                Some(receipt.id.0),
                &next.physical.relation_roots(),
            );
            if let Some(lineage) = origins.as_mut() {
                **lineage = births;
            }
            drop(source);
            cell = RuntimeRevisionCell::new(next);
            if let Some(observer) = observe.as_mut() {
                let observed = cell.snapshot()?;
                observer(descriptor, observed.root(), origins.as_deref()
                    .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?)?;
            }
            continue;
        }
        let phase1060 = cfmd_allocator::AllocationPhase::start("replay1060_descriptor");
        let (semantic_revision, mutations, expected_effect, model_transition) = match &descriptor
            .change
        {
            kernel_durability::DurableRevisionChange::RelationData {
                semantic_revision,
                relation_mutations,
                carrier_effect: Some(effect),
            } if matches!(
                &descriptor.intent,
                kernel_durability::DurableTransactionIntent::RelationData { .. }
            ) =>
            {
                (semantic_revision, relation_mutations, effect, None)
            }
            kernel_durability::DurableRevisionChange::MixedRevision {
                semantic_revision,
                relation_mutations,
                model_delta,
                model_complement,
                carrier_effect: Some(effect),
            } if matches!(
                &descriptor.intent,
                kernel_durability::DurableTransactionIntent::MixedRevision {
                    model_delta: intent_delta, ..
                } if intent_delta == model_delta
                    || descriptor.physical_transition.as_ref()
                        .and_then(|image| image.transition_receipt438.as_ref())
                        .and_then(|receipt| receipt.cascade_origin453.as_ref())
                        .is_some_and(|origin| origin.validate_against(
                            descriptor.source_revision, &descriptor.intent, &descriptor.change,
                        ).is_ok())
            ) =>
            {
                let inverse = match model_complement.as_deref() {
                    Some(inverse) => Some((model_delta, inverse)),
                    None if durable_model_delta_is_empty(model_delta) => None,
                    None => {
                        return Err(RuntimeRecoveryError::Durability(
                            DurabilityError::Protocol {
                                offset: 0,
                                reason: "mixed Carrier WAL lacks certified inverse model transition",
                            },
                        ));
                    }
                };
                (semantic_revision, relation_mutations, effect, inverse)
            }
            _ => {
                return Err(RuntimeRecoveryError::Durability(
                    DurabilityError::Protocol {
                        offset: 0,
                        reason: "native replay requires a Carrier effect and canonical transaction family",
                    },
                ));
            }
        };
        if *semantic_revision != source.rowless_revision().semantic_context().revision()
            || expected_effect.source_revision() != descriptor.source_revision
            || expected_effect.target_revision() != descriptor.target_revision
        {
            return Err(RuntimeRecoveryError::SemanticRevisionMismatch);
        }
        certify_delete_order1110(&source.root.physical, expected_effect)?;
        drop(phase1060);
        // The Carrier effect is the authoritative source-relative payload.
        // DurableRelationMutation may legitimately be empty for carrier-only
        // WAL frames. Never attempt to reconstruct rows from that adapter.
        let phase1060 = cfmd_allocator::AllocationPhase::start("replay1060_project");
        let mut groups = BTreeMap::<SemanticId, (Vec<Vec<Value>>, Vec<Vec<Value>>)>::new();
        let mut exact_removed642 = BTreeMap::<SemanticId, Vec<kernel_types::StableRowHandle>>::new();
        for effect in expected_effect.mutations() {
            let kernel_model::CarrierOwner::Relation(relation) = effect.owner() else {
                return Err(RuntimeRecoveryError::Durability(
                    DurabilityError::Protocol {
                        offset: 0,
                        reason: "relation WAL contains non-relation Carrier action",
                    },
                ));
            };
            let group = groups.entry(relation).or_default();
            if let Some(previous) = effect.previous() {
                let source_handle = effect
                    .source()
                    .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
                if source_handle.revision != descriptor.source_revision
                    || previous.occurrence() != source_handle.occurrence
                    || previous.owner() != source_handle.owner
                {
                    return Err(RuntimeRecoveryError::BaseRevisionMismatch);
                }
                exact_removed642.entry(relation).or_default().push(source_handle.occurrence);
                group.0.push(
                    previous
                        .relation_row()
                        .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?
                        .clone(),
                );
            }
            if let Some(replacement) = effect.replacement() {
                if replacement.source_revision() != descriptor.target_revision
                    || replacement.owner() != kernel_model::CarrierOwner::Relation(relation)
                {
                    return Err(RuntimeRecoveryError::BaseRevisionMismatch);
                }
                group.1.push(
                    replacement
                        .relation_row()
                        .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?
                        .clone(),
                );
            }
        }
        // A zero-net carrier transition is still an independently committed
        // causal epoch. It advances the root revision, history effect and WAL
        // receipt, even though there are no relation delta occurrences.
        // The common physical/semantic producer must certify the unchanged
        // source, not infer identity from endpoint equality.
        if groups.is_empty() && !expected_effect.is_empty() {
            return Err(RuntimeRecoveryError::BaseRevisionMismatch);
        }
        let deltas = groups
            .into_iter()
            .map(|(relation, (removed, inserted))| {
                let result_type = RelExpr::Scan(relation)
                    .typecheck(source.rowless_revision().semantic_context(), registry)
                    .map_err(PhysicalExecutionError::from)?;
                Ok((
                    relation,
                    RelationDelta {
                        inserted,
                        removed,
                        result_type,
                    },
                ))
            })
            .collect::<Result<Vec<_>, RuntimeRecoveryError>>()?;
        let mut native_mutations = Vec::with_capacity_in(deltas.len(), cfmd_allocator::MetadataAllocation);
        native_mutations.extend(deltas.iter().map(|(relation, delta)| {
                // Legacy relation mutations may be empty for Carrier-backed WAL.
                // The canonical client intent retains field authorization and
                // action footprints; do not silently lose them during replay.
                let intent_mutation = match &descriptor.intent {
                    kernel_durability::DurableTransactionIntent::RelationData {
                        relation_mutations,
                        ..
                    }
                    | kernel_durability::DurableTransactionIntent::MixedRevision {
                        relation_mutations,
                        ..
                    } => relation_mutations
                        .iter()
                        .find(|mutation| mutation.relation == *relation),
                    _ => None,
                };
                let source_mutation = intent_mutation.or_else(|| {
                    mutations
                        .iter()
                        .find(|mutation| mutation.relation == *relation)
                });
                RevisionRelationMutation {
                    relation: *relation,
                    delta,
                    object_field_writes: source_mutation
                        .map_or(&[][..], |m| m.object_field_writes.as_slice()),
                    authorization: source_mutation.map_or(
                        kernel_durability::DurableRelationAuthorization::default(),
                        |m| m.authorization,
                    ),
                }
            }));
        drop(phase1060);
        // A finite mixed Carrier edit must replay through the SAME exact
        // source-issued P09 producer. Value-level deltas are WAL projections,
        // never permission to select Bag identities or synthesize births.
        if descriptor.physical_transition.as_ref()
            .is_some_and(|image| image.source_issued_finite656)
            || (!expected_effect.is_empty() && expected_effect.mutations().iter().any(|mutation| {
                matches!(mutation, kernel_semantics::CarrierMutation::Update { .. })
            })) {
            let intent_mutations = match &descriptor.intent {
                kernel_durability::DurableTransactionIntent::RelationData { relation_mutations, .. }
                    if model_transition.is_none() => relation_mutations,
                kernel_durability::DurableTransactionIntent::MixedRevision { relation_mutations, .. }
                    if model_transition.is_some() => relation_mutations,
                _ => return Err(RuntimeRecoveryError::BaseRevisionMismatch),
            };
            let image = descriptor.physical_transition.as_ref()
                .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
            if !image.incremental
                || image.source_revision != descriptor.source_revision
                || image.target_revision != descriptor.target_revision
                || image.target_schema_revision != source.rowless_revision().semantic_context().schema.revision
                || !image.relations.is_empty() || image.transition_receipt438.is_some()
                || (!mutations.is_empty() && mutations.as_slice() != intent_mutations.as_slice())
                || !descriptor.intent.causal_observations().is_empty()
                || !descriptor.intent.causal_observation_groups().is_empty()
                || !descriptor.intent.relational_causal_observations().is_empty()
            { return Err(RuntimeRecoveryError::BaseRevisionMismatch); }
            let phase1060 = cfmd_allocator::AllocationPhase::start("replay1060_finite_project");
            let groups = source_issued_finite_rows655(expected_effect)
                .map_err(|_| RuntimeRecoveryError::BaseRevisionMismatch)?;
            let canonical_deltas = source_finite_deltas655(
                &groups, source.rowless_revision().semantic_context(), registry,
            ).map_err(|_| RuntimeRecoveryError::BaseRevisionMismatch)?;
            let canonical = canonical_deltas.iter().map(|(relation, delta)| {
                kernel_durability::DurableRelationMutation {
                    relation: *relation, inserted: delta.inserted.clone(),
                    removed: delta.removed.clone(), object_field_writes: Vec::new(),
                    authorization: kernel_durability::DurableRelationAuthorization::default(),
                }
            }).collect::<Vec<_>>();
            if canonical.as_slice() != intent_mutations.as_slice()
                || (!mutations.is_empty() && canonical != *mutations)
            { return Err(RuntimeRecoveryError::BaseRevisionMismatch); }
            let lineage = origins.as_deref_mut()
                .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
            let edits = source_finite_views655(&groups);
            drop(phase1060);
            let phase1060 = cfmd_allocator::AllocationPhase::start("replay1060_finite_prepare");
            let mut prepared = cell.prepare_source_issued_mixed_volatile653(
                lineage, descriptor.target_revision, &edits, registry, model_transition,
            )?;
            drop(phase1060);
            let phase1060 = cfmd_allocator::AllocationPhase::start("replay1060_finite_history");
            let computed = prepared.candidate.historical
                .carrier_effect_at(descriptor.target_revision)
                .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
            if !native_carrier_effect_matches_wal380(computed, expected_effect) {
                return Err(RuntimeRecoveryError::BaseRevisionMismatch);
            }
            let certified_receipt = if let Some(durable) = certified {
                let receipt = durable.receipt(descriptor.target_revision)
                    .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
                if !receipt_matches_native_descriptor598(receipt, descriptor) {
                    return Err(RuntimeRecoveryError::BaseRevisionMismatch);
                }
                Some(receipt)
            } else { None };
            drop(source);
            let lineage_target1098 = Arc::clone(&prepared.candidate.physical);
            cell = prepared.publish_private_replay1085(cell, |historical, context| {
                if let Some(receipt) = certified_receipt {
                    let native = canonical_deltas.iter().map(|(relation, delta)| {
                        RevisionRelationMutation {
                            relation: *relation, delta, object_field_writes: &[],
                            authorization: kernel_durability::DurableRelationAuthorization::default(),
                        }
                    }).collect::<Vec<_>>();
                    bind_durable_relation_history1085(historical, descriptor.source_revision,
                        descriptor.target_revision, context, Arc::clone(receipt), &native, registry, model_transition)?;
                }
                lineage.verify_and_advance(expected_effect, lineage_target1098)?;
                historical.index_carrier_effect(expected_effect.clone());
                Ok(())
            })?;
            drop(phase1060);
            if let Some(observer) = observe.as_mut() {
                let observed = cell.snapshot()?;
                observer(descriptor, observed.root(), origins.as_deref()
                    .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?)?;
            }
            continue;
        }
        // Authenticate the receipt before evaluating potentially expensive
        // user-authored relational observation plans from its canonical intent.
        let certified_receipt = if let Some(durable) = certified {
            let receipt = durable
                .receipt(descriptor.target_revision)
                .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
            if !receipt_matches_native_descriptor598(receipt, descriptor)
            {
                return Err(RuntimeRecoveryError::BaseRevisionMismatch);
            }
            Some(receipt)
        } else {
            None
        };
        let relational_capsules = if let Some(capsules) = original_cohorts1162.remove(&descriptor.target_revision) {
            let formation = descriptor.intent.relational_causal_observations()[0].observed_revision;
            if !group_formations1227.contains_key(&descriptor.target_revision) {
                let history = &source.root.historical;
                certify_native_cohort_suffix1162(&capsules,formation,source.revision_id(),source.source_semantic_context460(),registry,
                    |start,end,relations| history.relation_deltas_between511(start,end,relations),
                    |revision| history.exact_effects.get(&revision).copied(),None)
                    .map_err(|_| RuntimeRecoveryError::BaseRevisionMismatch)?;
            }
            capsules
        } else if certified_receipt.is_some() {
            if descriptor.intent.client_guard_digest().is_some_and(kernel_durability::ClientIntentGuardDigest::is_atomic_group_guarded1219) {
                reconstruct_group_relational_capsules1226(&source.root, descriptor.intent.relational_causal_observations(), registry, certified)?
            } else {
                reconstruct_certified_relational_capsules(&source.root, descriptor.intent.relational_causal_observations(), registry, certified)?
            }
        } else {
            Vec::new()
        };
        let source_non_relation_for_lifecycle441 = source.rowless_revision().clone_non_relation_state();
        // Independently reissue the entire schema-authorized closure from the
        // original WAL intent against the pinned Physical source before replay.
        // A stored origin is never trusted as permission to invent deletes.
        if let Some(origin) = descriptor.physical_transition.as_ref()
            .and_then(|image| image.transition_receipt438.as_ref())
            .and_then(|receipt| receipt.cascade_origin453.as_ref())
        {
            let (raw_relations, raw_model) = match &descriptor.intent {
                kernel_durability::DurableTransactionIntent::MixedRevision {
                    relation_mutations, model_delta, ..
                } => (relation_mutations, model_delta),
                _ => return Err(RuntimeRecoveryError::BaseRevisionMismatch),
            };
            if raw_relations.iter().any(|mutation| {
                !mutation.authorization.relation_write || !mutation.object_field_writes.is_empty()
            }) {
                return Err(RuntimeRecoveryError::BaseRevisionMismatch);
            }
            let raw = raw_relations.iter().map(|mutation| {
                let (_, delta) = deltas.iter().find(|(relation, _)| *relation == mutation.relation)
                    .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
                let result_type = delta.result_type.clone();
                Ok((mutation.relation, RelationDelta {
                    removed: mutation.removed.clone(),
                    inserted: mutation.inserted.clone(),
                    result_type,
                }))
            }).collect::<Result<Vec<_>, RuntimeRecoveryError>>()?;
            let borrowed = raw.iter().map(|(relation, delta)| (*relation, delta))
                .collect::<Vec<_>>();
            let reissued = source_issued_cascade_transition450(
                source.rowless_revision().semantic_context(),
                source.root.physical.as_ref(),
                &source_non_relation_for_lifecycle441,
                &borrowed, raw_model, registry,
            ).map_err(|_| RuntimeRecoveryError::BaseRevisionMismatch)?;
            if reissued.relations.mutations != deltas
                || reissued.model_delta != *model_transition
                    .map(|(forward, _)| forward)
                    .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?
                || reissued.provenance.0 != *origin
            {
                return Err(RuntimeRecoveryError::BaseRevisionMismatch);
            }
        }
        let source_physical_for_receipt438 = Arc::clone(&source.root.physical);
        let source_schema_for_ownership439 = source.rowless_revision().semantic_context().schema.clone();
        // WAL Carrier source handles are admissible only after the same live
        // Physical/B1 issuer checks every payload and exact occurrence. This
        // shared ingress replaces replay's value-equal FIFO selection.
        for (relation, _) in &deltas {
            exact_removed642.entry(*relation).or_default();
        }
        let phase1060 = cfmd_allocator::AllocationPhase::start("replay1060_exact_b1");
        let issued_exact642 = SourceIssuedSchemaReceipts410::exact_relation_effects643(
            &source.root, &native_mutations, &exact_removed642,
            descriptor.target_revision, registry,
        ).map_err(|_| RuntimeRecoveryError::BaseRevisionMismatch)?;
        if descriptor.atomic_group1213().is_some() {
            let proof = descriptor.physical_transition.as_ref().and_then(|image| image.transition_receipt438.as_ref())
                .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
            let cascade = descriptor.intent.client_guard_digest().is_some_and(kernel_durability::ClientIntentGuardDigest::is_atomic_group_cascade1215);
            if descriptor.intent.client_guard_digest().is_some_and(kernel_durability::ClientIntentGuardDigest::is_atomic_group_guarded1219) {
                certify_group_scalar_observations1219(&source, descriptor.intent.causal_observations(), descriptor.intent.causal_observation_groups()).map_err(|_| RuntimeRecoveryError::BaseRevisionMismatch)?;
                let raw = match &descriptor.intent { DurableTransactionIntent::RelationData { relation_mutations, .. } | DurableTransactionIntent::MixedRevision { relation_mutations, .. } => relation_mutations, _ => return Err(RuntimeRecoveryError::BaseRevisionMismatch) };
                let observations = descriptor.intent.relational_causal_observations();
                certify_group_virtual_prefix1219(&source, raw, observations, descriptor.target_revision, registry, model_transition.is_some() && !cascade && !group_formations1227.contains_key(&descriptor.target_revision)).map_err(|_| RuntimeRecoveryError::BaseRevisionMismatch)?;
                if let Some(formation) = group_formations1227.remove(&descriptor.target_revision) {
                    let mut history = Vec::new_in(cfmd_allocator::HistoryScratchAllocation);
                    let mut cursor = source.revision_id();
                    while cursor > formation.revision_id() {
                        let receipt = certified.and_then(|e| e.receipt(cursor)).ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
                        if receipt.target_revision != cursor || receipt.source_revision >= cursor { return Err(RuntimeRecoveryError::BaseRevisionMismatch); }
                        history.push(Arc::clone(receipt));
                        cursor = receipt.source_revision;
                    }
                    if cursor != formation.revision_id() { return Err(RuntimeRecoveryError::BaseRevisionMismatch); }
                    certify_stale_group_observations1227(&formation, &source, raw, observations, &relational_capsules,
                        descriptor.target_revision, &history, registry).map_err(|_| RuntimeRecoveryError::BaseRevisionMismatch)?;
                } else if observations.iter().any(|o| o.observed_revision != source.revision_id()) { return Err(RuntimeRecoveryError::BaseRevisionMismatch); }
            }
            if proof.cascade_origin453.is_some() != cascade || proof.lifecycle_proof441.is_none() || proof.ownership_proof439.is_none() {
                return Err(RuntimeRecoveryError::BaseRevisionMismatch);
            }
            let raw = match &descriptor.intent {
                DurableTransactionIntent::RelationData { relation_mutations, .. } | DurableTransactionIntent::MixedRevision { relation_mutations, .. } => relation_mutations,
                _ => return Err(RuntimeRecoveryError::BaseRevisionMismatch),
            };
            if !cascade && (raw.len() != native_mutations.len() || raw.iter().any(|m| !native_mutations.iter().any(|n| n.relation == m.relation))) {
                return Err(RuntimeRecoveryError::BaseRevisionMismatch);
            }
            let empty = DurableModelDelta::default();
            let model = model_transition.map_or(&empty, |(forward, _)| forward);
            certify_object_annotations1215(&source, &native_mutations, model).map_err(|_| RuntimeRecoveryError::BaseRevisionMismatch)?;
            certify_object_field_receipts1215(&source, &native_mutations, &native_mutations, model, &issued_exact642).map_err(|_| RuntimeRecoveryError::BaseRevisionMismatch)?;
        }
        drop(phase1060);
        drop(source);
        if model_transition.is_some_and(|(delta, inverse)| {
            durable_model_delta_is_empty(delta) && !durable_model_delta_is_empty(inverse)
        }) {
            return Err(RuntimeRecoveryError::BaseRevisionMismatch);
        }
        let phase1060 = cfmd_allocator::AllocationPhase::start("replay1060_prepare");
        let mut prepared = cell.prepare_combined_volatile387(
            &native_mutations,
            descriptor.target_revision,
            registry,
            model_transition.filter(|(delta, _)| !durable_model_delta_is_empty(delta)),
            Some(&issued_exact642),
        )?;
        drop(phase1060);
        let phase1060 = cfmd_allocator::AllocationPhase::start("replay1060_receipt");
        // Revalidate the persisted receipt against the independently replayed
        // Physical successor and newly issued B1/P08 handles. A WAL checksum
        // alone authenticates bytes, not their relation to the source root.
        if let Some(image) = descriptor.physical_transition.as_ref() {
            if let Some(receipt438) = &image.transition_receipt438 {
                receipt438.validate_intent(&descriptor.intent)
                    .map_err(|_| RuntimeRecoveryError::BaseRevisionMismatch)?;
                if let Some(persisted) = &receipt438.ownership_proof439 {
                    let borrowed = deltas.iter().map(|(relation, delta)| (*relation, delta))
                        .collect::<Vec<_>>();
                    let issued = source_ownership_receipt439(
                        &source_schema_for_ownership439,
                        &source_physical_for_receipt438,
                        &borrowed,
                    ).map_err(|_| RuntimeRecoveryError::BaseRevisionMismatch)?;
                    if persisted.affected_targets != issued.affected_targets
                        || persisted.orphan_deletions != issued.orphan_deletions
                        || persisted.digest != issued.digest {
                        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
                    }
                }
                if let Some(persisted) = &receipt438.lifecycle_proof441 {
                    let ownership = receipt438.ownership_proof439.as_ref()
                        .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
                    let issued = source_lifecycle_receipt441(
                        &source_schema_for_ownership439,
                        source_non_relation_for_lifecycle441.view(),
                        prepared.candidate.revision.non_relation_view(),
                        model_transition.map(|(delta, _)| delta),
                        &prepared.candidate.physical,
                        descriptor.source_revision,
                        ownership.digest,
                    ).map_err(|_| RuntimeRecoveryError::BaseRevisionMismatch)?;
                    if persisted.touched_entities != issued.touched_entities
                        || persisted.removed_entities != issued.removed_entities
                        || persisted.digest != issued.digest {
                        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
                    }
                }
                for proof in &receipt438.relations {
                    let old = source_physical_for_receipt438.relation(proof.relation)
                        .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
                    let new = prepared.candidate.physical.relation(proof.relation)
                        .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
                    let (_, delta) = deltas.iter().find(|(relation, _)| *relation == proof.relation)
                        .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
                    let pinned = source_physical_for_receipt438.pin_relation_epoch307(proof.relation)?;
                    let advanced = &issued_exact642.transitions.get(&proof.relation)
                        .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?.advance;
                    pinned.certify_receipt(descriptor.target_revision, delta, advanced)?;
                    if old.physical_page_root_digest121() != proof.source_page_digest
                        || new.physical_page_root_digest121() != proof.target_page_digest
                        || usize::try_from(proof.removed_count).ok() != Some(advanced.removed_handles().len())
                        || usize::try_from(proof.inserted_count).ok() != Some(advanced.inserted_handles().len())
                        || source_p08_handle_digest438(proof.relation,
                             advanced.removed_handles(), advanced.inserted_handles())? != proof.p08_handle_digest
                    {
                        return Err(RuntimeRecoveryError::BaseRevisionMismatch);
                    }
                }
            }
        }
        drop(phase1060);
        let phase1060 = cfmd_allocator::AllocationPhase::start("replay1060_births");
        let replayed = prepared
            .candidate
            .historical
            .carrier_effect_at(descriptor.target_revision)
            .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?;
        if !native_carrier_effect_matches_wal380(replayed, expected_effect) {
            return Err(RuntimeRecoveryError::Durability(
                DurabilityError::Protocol {
                    offset: 0,
                    reason: "native replay B1 Carrier identity or payload differs from persisted WAL",
                },
            ));
        }
        if let Some(lineage) = origins.as_mut() {
            lineage.verify_and_advance(expected_effect, Arc::clone(&prepared.candidate.physical))?;
        }
        drop(phase1060);
        let phase1060 = cfmd_allocator::AllocationPhase::start("replay1060_history");
        // The physical producer reissues the current root epoch for old
        // occurrence payloads. Preserve the original source epoch from WAL;
        // this field is immutable historical Carrier provenance, *not* the
        // transition's current source epoch (which was verified above).
        let mut prepared = prepared;
        if certified.is_none()
            && (!descriptor.intent.causal_observations().is_empty()
                || !descriptor.intent.causal_observation_groups().is_empty()
                || !descriptor
                    .intent
                    .relational_causal_observations()
                    .is_empty())
        {
            return Err(RuntimeRecoveryError::Durability(
                DurabilityError::Protocol {
                    offset: 0,
                    reason: "causal observations require durable receipt-bound replay",
                },
            ));
        }
        cell = prepared.publish_private_replay1085(cell, |historical, context| {
            if let Some(receipt) = certified_receipt {
                bind_durable_relation_history1085(historical, descriptor.source_revision,
                    descriptor.target_revision, context, Arc::clone(receipt), &native_mutations, registry, model_transition)?;
                for (observation_id, capsule) in &relational_capsules {
                    historical.index_relational_causal_capsule(
                        descriptor.target_revision, receipt.id.0, *observation_id, capsule,
                    )?;
                }
            }
            historical.index_carrier_effect(expected_effect.clone());
            Ok(())
        })?;
        drop(phase1060);
        if let Some(observer) = observe.as_mut() {
            let observed = cell.snapshot()?;
            observer(descriptor, observed.root(), origins.as_deref()
                    .ok_or(RuntimeRecoveryError::BaseRevisionMismatch)?)?;
        }
    }
    if !formations1162.is_empty() || !original_cohorts1162.is_empty() || !group_formations1227.is_empty() { return Err(RuntimeRecoveryError::BaseRevisionMismatch); }
    let state = cell
        .root
        .into_inner()
        .map_err(|_| PhysicalExecutionError::RuntimePublicationPoisoned)?;
    let RuntimeRevisionCellState::Serving(root) = state else {
        return Err(PhysicalExecutionError::RuntimeRecoveryRequired.into());
    };
    if root.revision_id() != scan.durable_revision() {
        return Err(RuntimeRecoveryError::DurableHeadMismatch);
    }
    Arc::try_unwrap(root).map_err(|_| PhysicalExecutionError::InvalidRevisionTransition.into())
}

/// Source-relative WAL parity, comparing all present logical/physical fields.
/// The previous Carrier's original creation epoch can predate the transition
/// source; only this historical field is obtained from the persisted WAL.
/// Every old/new handle, owner, row, coordinate and current transaction source
/// must still agree with the independently reissued B1 transition.
fn native_carrier_effect_matches_wal380(
    computed: &kernel_semantics::CarrierCommitEffect,
    persisted: &kernel_semantics::CarrierCommitEffect,
) -> bool {
    use kernel_semantics::CarrierMutation;
    fn same_old(
        computed: &kernel_model::Carrier,
        persisted: &kernel_model::Carrier,
        source: RevisionId,
    ) -> bool {
        persisted.source_revision() <= source
            && computed.owner() == persisted.owner()
            && computed.occurrence() == persisted.occurrence()
            && computed.relation_row() == persisted.relation_row()
            && computed.semantic_coordinates() == persisted.semantic_coordinates()
    }
    computed.source_revision() == persisted.source_revision()
        && computed.target_revision() == persisted.target_revision()
        && computed.mutations().len() == persisted.mutations().len()
        && computed
            .mutations()
            .iter()
            .zip(persisted.mutations())
            .all(|(a, b)| match (a, b) {
                (CarrierMutation::Create { new: a }, CarrierMutation::Create { new: b }) => a == b,
                (
                    CarrierMutation::Delete { source: a, old: ao },
                    CarrierMutation::Delete { source: b, old: bo },
                ) => a == b && same_old(ao, bo, computed.source_revision()),
                (
                    CarrierMutation::Update {
                        source: a,
                        old: ao,
                        new: an,
                    },
                    CarrierMutation::Update {
                        source: b,
                        old: bo,
                        new: bn,
                    },
                ) => a == b
                    && a.owner == ao.owner()
                    && a.owner == an.owner()
                    && a.occurrence == ao.occurrence()
                    && a.occurrence == an.occurrence()
                    && an == bn
                    && same_old(ao, bo, computed.source_revision()),
                _ => false,
            })
}

#[cfg(test)]
mod core_cut_witness_tests587 {
    use super::*;

    #[test]
    fn cont587_witness_digest_rejects_stale_epoch_forged_key_and_changed_ownership() {
        use kernel_durability::{DurableArtifactCore, DurablePhysicalArtifactSpec};
        let revision = RevisionId::new(58_720);
        let relation = SemanticId::new(58_721);
        let equivalence = SemanticId::new(101);
        let mut recipe = DurablePhysicalArtifactSpec::I64Index {
            relation, key_column: 0, equivalence, advisor_managed: true,
        };
        let core = DurableArtifactCore::I64Index {
            source_revision: revision,
            relation,
            key_column: 0,
            equivalence,
            keys_by_ordinal: vec![3, 7, 3],
        };
        let exact = core_cut_digest587(revision, &[recipe.clone()], &[core.clone()]);
        assert_ne!(exact, core_cut_digest587(RevisionId::new(58_721), &[recipe.clone()], &[core.clone()]));
        assert_ne!(exact, core_cut_digest587(revision, &[], &[core.clone()]));
        let mut forged = core.clone();
        let DurableArtifactCore::I64Index { keys_by_ordinal, .. } = &mut forged else { unreachable!() };
        keys_by_ordinal[1] = 9;
        assert_ne!(exact, core_cut_digest587(revision, &[recipe.clone()], &[forged]));
        let DurablePhysicalArtifactSpec::I64Index { advisor_managed, .. } = &mut recipe else { unreachable!() };
        *advisor_managed = false;
        assert_ne!(exact, core_cut_digest587(revision, &[recipe], &[core]));
    }
}

#[cfg(test)]
mod cont645_wal_update_parity_tests {
    use super::*;
    use kernel_semantics::{CarrierCommitEffect, CarrierMutation, SourceOccurrenceHandle};

    #[test]
    fn replay_wal_parity_rejects_replacement_of_a_different_b1_identity() {
        let relation = SemanticId::new(64_501);
        let source = RevisionId::new(64_510);
        let target = RevisionId::new(64_511);
        let birth = RevisionId::new(64_400);
        let handle = kernel_types::StableRowHandle { slot: 2, generation: 0 };
        let foreign = kernel_types::StableRowHandle { slot: 3, generation: 0 };
        let old = Arc::new(kernel_model::Carrier::new_relation_occurrence(
            relation, Arc::new(vec![Value::I64(10)]), birth, handle, Arc::from([]),
        ));
        let revised = Arc::new(kernel_model::Carrier::new_relation_occurrence(
            relation, Arc::new(vec![Value::I64(20)]), target, handle, Arc::from([]),
        ));
        let issued = SourceOccurrenceHandle::new(source, old.owner(), handle);
        let mutation = |new| CarrierMutation::Update {
            source: issued, old: Arc::clone(&old), new,
        };
        let correct = CarrierCommitEffect::new(source, target, vec![mutation(revised)]);
        assert!(native_carrier_effect_matches_wal380(&correct, &correct));
        let substitute = Arc::new(kernel_model::Carrier::new_relation_occurrence(
            relation, Arc::new(vec![Value::I64(20)]), target, foreign, Arc::from([]),
        ));
        let forged = CarrierCommitEffect::new(source, target, vec![mutation(substitute)]);
        assert!(!native_carrier_effect_matches_wal380(&forged, &forged));
        assert!(!native_carrier_effect_matches_wal380(&correct, &forged));
    }
}

/// This is an idempotency-only append to the single original source WAL.
/// No semantic source revision, Carrier relation owner or alternate publisher
/// is created. The caller must prove semantic satisfaction against this pinned
/// root; both WAL and root are held while the seal is published.
impl DurableRuntime<kernel_revision::RowlessRevisionCandidate> {
    pub fn source_native_committed_intent531(
        &self,
        transaction: kernel_types::ClientTransactionId,
        intent: &kernel_durability::DurableClientIntent,
    ) -> Result<Option<kernel_types::RevisionId>, DurableRuntimeCommitError> {
        self.source_native_committed_retry1042(transaction, |existing| existing.same_sealed_intent(intent))
    }

    pub fn source_native_hosted_retry1042(
        &self,
        transaction: kernel_types::ClientTransactionId,
        guard: kernel_durability::ClientIntentGuardDigest,
    ) -> Result<Option<kernel_types::RevisionId>, DurableRuntimeCommitError> {
        self.source_native_committed_retry1042(transaction, |existing| matches!(
            existing.borrowed_client_intent(),
            kernel_durability::DurableClientIntentView::RelationData { guard: Some(stored), retention805: None, .. }
                if stored == guard
        ))
    }

    fn source_native_committed_retry1042(
        &self,
        transaction: kernel_types::ClientTransactionId,
        matches: impl FnOnce(&kernel_durability::DurableCommittedTransaction) -> bool,
    ) -> Result<Option<kernel_types::RevisionId>, DurableRuntimeCommitError> {
        let durability = self.durability.lock_supported1098().map_err(|_| {
            DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
        })?;
        if durability.requires_recovery() {
            return Err(DurableRuntimeCommitError::Runtime(
                PhysicalExecutionError::RuntimeRecoveryRequired));
        }
        let Some(existing) = durability.transaction_intent(transaction) else {
            return Ok(None);
        };
        if matches(existing) {
            return Ok(Some(existing.target_revision()));
        }
        Err(DurableRuntimeCommitError::TransactionIdConflict {
            transaction_id: transaction,
            committed_target: existing.target_revision(),
            requested_target: durability.durable_head(),
        })
    }

    pub fn seal_source_native_satisfied530(
        &self,
        transaction: kernel_types::ClientTransactionId,
        snapshot: &RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
        intent: kernel_durability::DurableClientIntent,
    ) -> Result<DurableRuntimeCommitOutcome, DurableRuntimeCommitError> {
        let mut durability = self.durability.lock().map_err(|_| {
            let _ = self.cell.force_recovery_required();
            DurableRuntimeCommitError::PrepareDurability(DurabilityError::Poisoned)
        })?;
        let held = self.cell.root.read().map_err(|_| {
            DurableRuntimeCommitError::Runtime(
                PhysicalExecutionError::RuntimePublicationPoisoned)
        })?;
        let RuntimeRevisionCellState::Serving(current) = &*held else {
            return Err(DurableRuntimeCommitError::Runtime(
                PhysicalExecutionError::RuntimeRecoveryRequired));
        };
        if !std::ptr::eq(current.as_ref(), snapshot.root())
            || durability.requires_recovery()
            || durability.durable_head() != snapshot.revision.id()
            || current.physical.revision() != snapshot.revision.id()
        {
            return Err(DurableRuntimeCommitError::SchemaAwareTransitionUnavailable {
                revision: snapshot.revision.id(),
            });
        }
        let result = durability.durably_seal_satisfied_client_intent(transaction,intent)
            .map_err(DurableRuntimeCommitError::CommitDurabilityUncertain)?;
        Ok(match result {
            kernel_durability::DurableSatisfiedIntentSealOutcome::Sealed{revision} =>
                DurableRuntimeCommitOutcome::AlreadySatisfied{target_revision: revision},
            kernel_durability::DurableSatisfiedIntentSealOutcome::AlreadySealed{revision} =>
                DurableRuntimeCommitOutcome::AlreadyCommitted{target_revision: revision},
        })
    }
}


