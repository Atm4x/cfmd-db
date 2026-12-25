use std::borrow::Cow;
use std::collections::BTreeMap;
use std::sync::Arc;

use cfmd_allocator::CodecAllocation;
use kernel_change::RevisionEffectId;
use kernel_model::{
    Carrier, CarrierOwner, CarrierSemanticCoordinate, DatabaseState, ModelNonRelationState, Value,
};
use kernel_schema::SemanticContext;
use kernel_semantics::{CarrierCommitEffect, SemanticRegistry};
use kernel_types::{RevisionId, SemanticId, SemanticRevision, StableRowHandle};

use super::revision_codec::encode_context;
use super::semantic_codec::ordered_semantic_id;
use super::source_native_codec::{
    CheckpointBootstrapProposal, SourceNativeOccurrence, SourceNativeScan390,
};
use super::state_codec::{decode_non_relation_state, encode_non_relation_view457};
use crate::binary_codec::{
    BinarySink, BinarySource, StreamingBinarySink, encode_value, push_bytes, push_len, push_u16,
    push_u32, push_u64, push_u128,
};
use crate::domain::{DurableRevisionChange, DurableRevisionEffectRecord};
use crate::runtime::DurabilityError;
use crate::store::{SourceIssuedCheckpointLineage457, SourceIssuedCheckpointRows};

pub(crate) const VERSION1074: u16 = 4;
type Effects = crate::store::CausalEffectsH0007;

fn reject(reason: &'static str) -> DurabilityError {
    DurabilityError::Corruption { offset: 0, reason }
}

/// Derived, operation-local index over the existing immutable causal ledger.
/// The reference format uses the already encoded birth revision and the
/// mutation ordinal; no additional durable row authority or row copy.
struct ReceiptSlot1074<'a> {
    record: &'a DurableRevisionEffectRecord,
    start: usize,
    end: usize,
    unique_keys: bool,
}

pub(crate) struct ReceiptIndex1074<'a> {
    by_target: Vec<ReceiptSlot1074<'a>, CodecAllocation>,
    ordinals: Vec<u32, CodecAllocation>,
}

impl<'a> ReceiptIndex1074<'a> {
    fn carrier_edge(
        record: &DurableRevisionEffectRecord,
    ) -> Option<(&SemanticRevision, &CarrierCommitEffect)> {
        match &record.change {
            DurableRevisionChange::RelationData {
                semantic_revision,
                carrier_effect: Some(effect),
                ..
            }
            | DurableRevisionChange::MixedRevision {
                semantic_revision,
                carrier_effect: Some(effect),
                ..
            } => Some((semantic_revision, effect)),
            _ => None,
        }
    }

    pub(crate) fn new(effects: &'a Effects) -> Result<Self, DurabilityError> {
        let _phase = cfmd_allocator::AllocationPhase::start("compact1074_receipt_index");
        let capacity = effects
            .values()
            .try_fold(0usize, |total, record| {
                total.checked_add(
                    Self::carrier_edge(record).map_or(0, |(_, edge)| edge.mutations().len()),
                )
            })
            .ok_or(DurabilityError::PayloadTooLarge)?;
        let mut by_target = Vec::new_in(CodecAllocation);
        let mut ordinals = Vec::new_in(CodecAllocation);
        by_target
            .try_reserve_exact(effects.len())
            .map_err(|_| DurabilityError::PayloadTooLarge)?;
        ordinals
            .try_reserve_exact(capacity)
            .map_err(|_| DurabilityError::PayloadTooLarge)?;
        for (id, record) in effects {
            if id != &record.id {
                return Err(reject("compact checkpoint effect map identity mismatch"));
            }
            record.validate_identity().map_err(reject)?;
            let start = ordinals.len();
            let mut unique_keys = true;
            if let Some((_, edge)) = Self::carrier_edge(record) {
                for (i, mutation) in edge.mutations().iter().enumerate() {
                    if mutation.replacement().is_some() {
                        ordinals
                            .push(u32::try_from(i).map_err(|_| DurabilityError::PayloadTooLarge)?);
                    }
                }
                let key_at = |ordinal: u32| {
                    let carrier = edge.mutations()[ordinal as usize]
                        .replacement()
                        .expect("indexed replacement");
                    (carrier.owner(), carrier.occurrence())
                };
                ordinals[start..].sort_unstable_by_key(|&ordinal| key_at(ordinal));
                unique_keys = ordinals[start..]
                    .windows(2)
                    .all(|p| key_at(p[0]) != key_at(p[1]));
            }
            by_target.push(ReceiptSlot1074 {
                record,
                start,
                end: ordinals.len(),
                unique_keys,
            });
        }
        by_target.sort_unstable_by_key(|entry| entry.record.target_revision);
        Ok(Self {
            by_target,
            ordinals,
        })
    }

    fn effect(
        &self,
        birth: RevisionId,
        semantic: SemanticRevision,
    ) -> Option<(&'a CarrierCommitEffect, &[u32], bool)> {
        let start = self
            .by_target
            .partition_point(|entry| entry.record.target_revision < birth);
        let slot = self
            .by_target
            .get(start)
            .filter(|entry| entry.record.target_revision == birth)?;
        if self
            .by_target
            .get(start + 1)
            .is_some_and(|entry| entry.record.target_revision == birth)
        {
            return None;
        }
        let record = slot.record;
        let (epoch, effect) = Self::carrier_edge(record)?;
        (*epoch == semantic
            && effect.source_revision() == record.source_revision
            && effect.target_revision() == record.target_revision
            && record.source_revision < birth)
            .then_some((
                effect,
                &self.ordinals[slot.start..slot.end],
                slot.unique_keys,
            ))
    }

    fn matches(
        carrier: &Carrier,
        relation: SemanticId,
        birth: RevisionId,
        handle: StableRowHandle,
        coordinates: &[CarrierSemanticCoordinate],
    ) -> bool {
        carrier.owner() == CarrierOwner::Relation(relation)
            && carrier.source_revision() == birth
            && carrier.occurrence() == handle
            && carrier.semantic_coordinates() == coordinates
            && carrier.relation_row().is_some()
    }

    fn select(
        &self,
        semantic: SemanticRevision,
        relation: SemanticId,
        birth: RevisionId,
        handle: StableRowHandle,
        coordinates: &[CarrierSemanticCoordinate],
    ) -> Option<(u32, &'a Arc<Carrier>)> {
        let (effect, ordinals, _) = self.effect(birth, semantic)?;
        let key = (CarrierOwner::Relation(relation), handle);
        let at = |ordinal: u32| {
            effect.mutations()[ordinal as usize]
                .replacement()
                .expect("indexed replacement")
        };
        let key_at = |ordinal: u32| {
            let carrier = at(ordinal);
            (carrier.owner(), carrier.occurrence())
        };
        let index = ordinals.partition_point(|&ordinal| key_at(ordinal) < key);
        let ordinal = *ordinals.get(index)?;
        if key_at(ordinal) != key
            || ordinals
                .get(index + 1)
                .is_some_and(|&next| key_at(next) == key)
        {
            return None;
        }
        let carrier = at(ordinal);
        Self::matches(carrier, relation, birth, handle, coordinates).then_some((ordinal, carrier))
    }

    fn resolve(
        &self,
        semantic: SemanticRevision,
        relation: SemanticId,
        entry: &SourceNativeOccurrence,
        ordinal: u32,
    ) -> Result<&'a Arc<Carrier>, DurabilityError> {
        let (effect, _, unique_keys) = self
            .effect(entry.source_revision, semantic)
            .ok_or_else(|| reject("compact checkpoint has no exact replacement Carrier"))?;
        if unique_keys {
            let carrier = effect
                .mutations()
                .get(ordinal as usize)
                .and_then(|mutation| mutation.replacement())
                .ok_or_else(|| reject("compact checkpoint Carrier ordinal mismatch"))?;
            if !Self::matches(
                carrier,
                relation,
                entry.source_revision,
                entry.handle,
                &entry.coordinates,
            ) {
                return Err(reject("compact checkpoint Carrier ordinal mismatch"));
            }
            return Ok(carrier);
        }
        let (expected, carrier) = self
            .select(
                semantic,
                relation,
                entry.source_revision,
                entry.handle,
                &entry.coordinates,
            )
            .ok_or_else(|| reject("compact checkpoint has no exact replacement Carrier"))?;
        if expected != ordinal {
            return Err(reject("compact checkpoint Carrier ordinal mismatch"));
        }
        Ok(carrier)
    }
}

fn write_lineage(
    out: &mut impl BinarySink,
    birth: RevisionId,
    handle: StableRowHandle,
    coordinates: &[CarrierSemanticCoordinate],
) -> Result<(), DurabilityError> {
    push_u64(out, birth.raw());
    push_u64(
        out,
        u64::try_from(handle.slot).map_err(|_| DurabilityError::PayloadTooLarge)?,
    );
    push_u64(out, handle.generation);
    push_len(out, coordinates.len())?;
    for coordinate in coordinates {
        push_u128(out, coordinate.coordinate().raw());
        push_u128(out, coordinate.equivalence().raw());
        push_bytes(out, coordinate.key())?;
    }
    Ok(())
}

/// Native single-file cut format. Lineage is written first for each relation.
/// A raw selector is either a literal or an exact reference into already
/// persisted causal payload. Both forms are part of one canonical format.
pub(crate) fn stream1074(
    id: RevisionId,
    context: &SemanticContext,
    non_relation: kernel_model::ModelNonRelationView<'_>,
    source: &dyn SourceIssuedCheckpointLineage457,
    receipts: &ReceiptIndex1074<'_>,
    emit: &mut dyn FnMut(&[u8]) -> Result<(), DurabilityError>,
) -> Result<(), DurabilityError> {
    let _phase = cfmd_allocator::AllocationPhase::start("compact1074_write");
    if source.source_revision() != id || source.semantic_context() != context {
        return Err(reject("compact checkpoint source epoch mismatch"));
    }
    let mut out = StreamingBinarySink::new(emit);
    push_u16(&mut out, VERSION1074);
    push_u64(&mut out, id.raw());
    encode_context(&mut out, context)?;
    encode_non_relation_view457(&mut out, non_relation)?;
    push_len(&mut out, context.schema.relations().count())?;
    let mut entries = Vec::new_in(CodecAllocation);
    let mut handles = Vec::new_in(CodecAllocation);
    for definition in context.schema.relations() {
        let relation = definition.id;
        push_u128(&mut out, relation.raw());
        let mut count = 0usize;
        source.visit_handles(relation, &mut |_| {
            count = count
                .checked_add(1)
                .ok_or(DurabilityError::PayloadTooLarge)?;
            Ok(())
        })?;
        push_len(&mut out, count)?;
        entries.clear();
        handles.clear();
        entries
            .try_reserve_exact(count)
            .map_err(|_| DurabilityError::PayloadTooLarge)?;
        handles
            .try_reserve_exact(count)
            .map_err(|_| DurabilityError::PayloadTooLarge)?;
        source.visit_carrier_lineage457(relation, &mut |handle, birth, coordinates| {
            if birth > id || entries.len() >= count {
                return Err(reject("compact checkpoint invalid source lineage"));
            }
            write_lineage(&mut out, birth, handle, coordinates)?;
            handles.push(handle);
            entries.push((
                handle,
                receipts.select(context.revision(), relation, birth, handle, coordinates),
            ));
            Ok(())
        })?;
        if entries.len() != count {
            return Err(reject("compact checkpoint source lineage count mismatch"));
        }
        handles.sort_unstable();
        if handles.windows(2).any(|p| p[0] == p[1]) {
            return Err(reject("compact checkpoint repeated source handle"));
        }
        let mut rank = 0usize;
        source.visit_occurrences(relation, &mut |handle, row| {
            let (expected, proof) = entries
                .get(rank)
                .ok_or_else(|| reject("compact checkpoint extra source row"))?;
            if *expected != handle {
                return Err(reject(
                    "compact checkpoint source row/lineage order mismatch",
                ));
            }
            if let Some((ordinal, carrier)) = proof.filter(|(_, carrier)| {
                carrier
                    .relation_row()
                    .is_some_and(|raw| raw.as_slice() == row)
            }) {
                out.push(1);
                push_u32(&mut out, ordinal);
                let _ = carrier;
            } else {
                out.push(0);
                push_len(&mut out, row.len())?;
                for value in row {
                    encode_value(&mut out, value, 0)?;
                }
            }
            rank += 1;
            Ok(())
        })?;
        if rank != count {
            return Err(reject("compact checkpoint source row count mismatch"));
        }
    }
    out.finish()
}

fn read_relation(
    cursor: &mut impl BinarySource,
    context: &SemanticContext,
    previous: &mut Option<SemanticId>,
) -> Result<(SemanticId, usize), DurabilityError> {
    let relation = ordered_semantic_id(
        cursor,
        previous,
        "compact checkpoint relations not strictly sorted",
    )?;
    if context.schema.relation(relation).is_none() {
        return Err(reject("compact checkpoint undefined relation"));
    }
    let count = cursor.len().map_err(reject)?;
    // Minimum 28 bytes lineage + one selector, even for zero-width rows.
    if count as u64 > cursor.remaining() / 29 {
        return Err(reject("compact checkpoint truncated lineage"));
    }
    Ok((relation, count))
}

fn read_lineages<'a>(
    cursor: &mut impl BinarySource,
    revision: RevisionId,
    count: usize,
    expected: Option<&'a [SourceNativeOccurrence]>,
    empty: &mut Option<Arc<[CarrierSemanticCoordinate]>>,
) -> Result<Cow<'a, [SourceNativeOccurrence]>, DurabilityError> {
    if expected.is_some_and(|entries| entries.len() != count) {
        return Err(reject("compact checkpoint proposed lineage count mismatch"));
    }
    let mut entries = Vec::with_capacity(if expected.is_none() { count } else { 0 });
    let mut handles =
        Vec::with_capacity_in(if expected.is_none() { count } else { 0 }, CodecAllocation);
    let mut scratch = [0u8; 1024];
    for rank in 0..count {
        let birth = RevisionId::new(cursor.u64().map_err(reject)?);
        let slot = usize::try_from(cursor.u64().map_err(reject)?)
            .map_err(|_| reject("compact checkpoint handle overflow"))?;
        let generation = cursor.u64().map_err(reject)?;
        let handle = StableRowHandle { slot, generation };
        if birth > revision {
            return Err(reject("compact checkpoint birth beyond revision"));
        }
        let coordinate_count = cursor.len().map_err(reject)?;
        if let Some(reference) = expected.map(|entries| &entries[rank]) {
            if reference.source_revision != birth
                || reference.handle != handle
                || reference.coordinates.len() != coordinate_count
            {
                return Err(reject("compact checkpoint proposed lineage mismatch"));
            }
            for coordinate in reference.coordinates.iter() {
                let kind = SemanticId::new(cursor.u128().map_err(reject)?);
                let equivalence = SemanticId::new(cursor.u128().map_err(reject)?);
                let length = cursor.len().map_err(reject)?;
                if coordinate.coordinate() != kind
                    || coordinate.equivalence() != equivalence
                    || coordinate.key().len() != length
                {
                    return Err(reject("compact checkpoint proposed Gamma mismatch"));
                }
                cursor
                    .validate_borrowed_bytes1072(coordinate.key(), &mut scratch)
                    .map_err(reject)?;
            }
        } else {
            handles.push(handle);
            let mut coordinates = Vec::with_capacity(coordinate_count.min(1024));
            for _ in 0..coordinate_count {
                let kind = SemanticId::new(cursor.u128().map_err(reject)?);
                let equivalence = SemanticId::new(cursor.u128().map_err(reject)?);
                let length = cursor.len().map_err(reject)?;
                coordinates.push(CarrierSemanticCoordinate::new(
                    kind,
                    equivalence,
                    cursor.take_owned(length).map_err(reject)?,
                ));
            }
            let coordinates = if coordinates.is_empty() {
                Arc::clone(empty.get_or_insert_with(|| Arc::from([])))
            } else {
                Arc::from(coordinates)
            };
            entries.push(SourceNativeOccurrence {
                source_revision: birth,
                handle,
                coordinates,
            });
        }
    }
    if let Some(expected) = expected {
        return Ok(Cow::Borrowed(expected));
    }
    handles.sort_unstable();
    if handles.windows(2).any(|p| p[0] == p[1]) {
        return Err(reject("compact checkpoint duplicate handle"));
    }
    Ok(Cow::Owned(entries))
}

fn reference<'a>(
    cursor: &mut impl BinarySource,
    receipts: &ReceiptIndex1074<'a>,
    context: &SemanticContext,
    relation: SemanticId,
    entry: &SourceNativeOccurrence,
) -> Result<Option<&'a Arc<Carrier>>, DurabilityError> {
    match cursor.u8().map_err(reject)? {
        0 => Ok(None),
        1 => {
            let ordinal = cursor.u32().map_err(reject)?;
            receipts
                .resolve(context.revision(), relation, entry, ordinal)
                .map(Some)
        }
        _ => Err(reject("compact checkpoint invalid raw selector")),
    }
}

fn literal(cursor: &mut impl BinarySource) -> Result<Vec<Value>, DurabilityError> {
    let width = cursor.len().map_err(reject)?;
    let mut row = Vec::with_capacity(cursor.bounded_capacity(width));
    for _ in 0..width {
        row.push(cursor.value(0).map_err(reject)?);
    }
    Ok(row)
}

fn relation_count(
    cursor: &mut impl BinarySource,
    context: &SemanticContext,
) -> Result<usize, DurabilityError> {
    let count = cursor.len().map_err(reject)?;
    if count != context.schema.relations().count() {
        return Err(reject("compact checkpoint relation coverage mismatch"));
    }
    Ok(count)
}

pub(super) fn bootstrap1074(
    cursor: &mut impl BinarySource,
    revision: RevisionId,
    context: SemanticContext,
    state: ModelNonRelationState,
    retain_model: bool,
    receipts: &ReceiptIndex1074<'_>,
) -> Result<CheckpointBootstrapProposal, DurabilityError> {
    let mut cardinalities = BTreeMap::new();
    let mut provenance = BTreeMap::new();
    let mut previous = None;
    let mut empty = None;
    for _ in 0..relation_count(cursor, &context)? {
        let (relation, count) = read_relation(cursor, &context, &mut previous)?;
        let entries = read_lineages(cursor, revision, count, None, &mut empty)?.into_owned();
        for entry in &entries {
            if reference(cursor, receipts, &context, relation, entry)?.is_none() {
                for _ in 0..cursor.len().map_err(reject)? {
                    let _ = cursor.value(0).map_err(reject)?;
                }
            }
        }
        cardinalities.insert(relation, count);
        provenance.insert(relation, entries);
    }
    cursor.finish().map_err(reject)?;
    Ok(CheckpointBootstrapProposal {
        revision,
        semantic_context: context,
        cardinalities,
        provenance,
        non_relation_state: retain_model.then_some(state),
    })
}

pub(super) fn scan1074(
    cursor: &mut impl BinarySource,
    revision: RevisionId,
    context: SemanticContext,
    state: ModelNonRelationState,
    source: &dyn SourceIssuedCheckpointRows,
    proposal: Option<&CheckpointBootstrapProposal>,
    collect_births: bool,
    receipts: &ReceiptIndex1074<'_>,
) -> Result<SourceNativeScan390, DurabilityError> {
    let _phase = cfmd_allocator::AllocationPhase::start("compact1074_exact_scan");
    let mut provenance = BTreeMap::new();
    let mut births = BTreeMap::new();
    let mut previous = None;
    let mut empty = None;
    for _ in 0..relation_count(cursor, &context)? {
        let (relation, count) = read_relation(cursor, &context, &mut previous)?;
        let expected = if let Some(proposal) = proposal {
            if proposal.cardinality(relation) != Some(count) {
                return Err(reject("compact checkpoint proposal count mismatch"));
            }
            Some(
                proposal
                    .provenance
                    .get(&relation)
                    .ok_or_else(|| reject("compact checkpoint missing proposed lineage"))?
                    .as_slice(),
            )
        } else {
            None
        };
        let entries = read_lineages(cursor, revision, count, expected, &mut empty)?;
        let mut rank = 0usize;
        source.visit_occurrences(relation, &mut |handle, row| {
            let entry = entries
                .get(rank)
                .ok_or_else(|| reject("compact checkpoint extra physical row"))?;
            if handle != entry.handle {
                return Err(reject("compact checkpoint physical B1 handle mismatch"));
            }
            if let Some(carrier) = reference(cursor, receipts, &context, relation, entry)? {
                if carrier
                    .relation_row()
                    .is_none_or(|raw| raw.as_slice() != row)
                {
                    return Err(reject("compact checkpoint receipt/Physical raw mismatch"));
                }
            } else {
                cursor.validate_borrowed_row(row).map_err(reject)?;
            }
            rank += 1;
            Ok(())
        })?;
        if rank != count {
            return Err(reject("compact checkpoint missing physical rows"));
        }
        // Independent handle traversal is part of the issuer contract. Do not
        // accept a row callback which forges the B1 handle order.
        let mut rank = 0usize;
        source.visit_handles(relation, &mut |handle| {
            if entries.get(rank).is_none_or(|entry| entry.handle != handle) {
                return Err(reject("compact checkpoint B1 traversal mismatch"));
            }
            rank += 1;
            Ok(())
        })?;
        if rank != count {
            return Err(reject("compact checkpoint missing physical handles"));
        }
        if proposal.is_some() {
            births.insert(
                relation,
                if collect_births {
                    entries.iter().map(|e| e.source_revision).collect()
                } else {
                    Vec::new()
                },
            );
        } else {
            provenance.insert(relation, entries.into_owned());
        }
    }
    if proposal.is_some_and(|p| p.provenance.len() != births.len()) {
        return Err(reject(
            "compact checkpoint proposed relation coverage mismatch",
        ));
    }
    cursor.finish().map_err(reject)?;
    Ok(SourceNativeScan390 {
        revision,
        semantic_context: context,
        non_relation_state: state,
        provenance,
        births,
    })
}

/// Explicit full historical/portable projection, never the native cold serving
/// path. Referenced carriers borrow the same immutable ledger payload via Arc.
pub(super) fn full1074(
    cursor: &mut impl BinarySource,
    revision: RevisionId,
    context: SemanticContext,
    registry: &SemanticRegistry,
    receipts: &ReceiptIndex1074<'_>,
) -> Result<kernel_revision::Revision, DurabilityError> {
    let mut state: DatabaseState = decode_non_relation_state(cursor)?;
    let mut previous = None;
    let mut empty = None;
    for _ in 0..relation_count(cursor, &context)? {
        let (relation, count) = read_relation(cursor, &context, &mut previous)?;
        let entries = read_lineages(cursor, revision, count, None, &mut empty)?.into_owned();
        let mut carriers = Vec::with_capacity(count);
        for entry in entries {
            if let Some(carrier) = reference(cursor, receipts, &context, relation, &entry)? {
                carriers.push(Arc::clone(carrier));
            } else {
                let row = literal(cursor)?;
                carriers.push(Arc::new(Carrier::new_relation_occurrence(
                    relation,
                    Arc::new(row),
                    entry.source_revision,
                    entry.handle,
                    entry.coordinates,
                )));
            }
        }
        if !state.model.relations.insert_carriers(relation, carriers) {
            return Err(reject("compact checkpoint Carrier binding failed"));
        }
    }
    cursor.finish().map_err(reject)?;
    kernel_revision::Revision::build(revision, &context, registry, state)
        .map_err(|_| reject("compact checkpoint semantic validation failed"))
}

#[cfg(test)]
mod cont1075_receipt_tests {
    use super::*;
    use crate::domain::{DurableTransactionIntent, IdempotencyEpoch};
    use kernel_semantics::CarrierMutation;
    use kernel_types::{ClientTransactionId, SchemaRevisionId, SemanticEnvId};
    use std::collections::BTreeSet;

    #[test]
    fn cont1075_direct_ordinal_matches_canonical_lookup_with_ambiguity() {
        let relation = SemanticId::new(17);
        let semantic = SemanticRevision::new(SchemaRevisionId::new(1), SemanticEnvId::new(1));
        let source = RevisionId::new(7);
        let birth = RevisionId::new(8);
        for slots in [vec![4, 2, 0], vec![4, 2, 4, 0], vec![4, 4], vec![]] {
            let mutations: Vec<_> = slots
                .iter()
                .enumerate()
                .map(|(i, &slot)| CarrierMutation::Create {
                    new: Arc::new(Carrier::new_relation_occurrence(
                        relation,
                        Arc::new(vec![Value::I64(i as i64)]),
                        birth,
                        StableRowHandle {
                            slot,
                            generation: 0,
                        },
                        Arc::<[CarrierSemanticCoordinate]>::from([]),
                    )),
                })
                .collect();
            let id = RevisionEffectId(1);
            let record = DurableRevisionEffectRecord {
                atomic_group1213: None,
                id,
                prerequisites: BTreeSet::new(),
                transaction_epoch: IdempotencyEpoch::ZERO,
                transaction_id: ClientTransactionId::new(1),
                source_revision: source,
                target_revision: birth,
                intent: DurableTransactionIntent::RelationData {
                    source_revision: source,
                    target_revision: birth,
                    semantic_revision: semantic,
                    relation_mutations: vec![].into(),
                    client_guard_digest: None,
                    causal_observations: vec![],
                    causal_observation_groups: vec![],
                    relational_causal_observations: vec![],
                    semantic_modules: vec![],
                    retention805: None,
                },
                change: DurableRevisionChange::RelationData {
                    semantic_revision: semantic,
                    relation_mutations: vec![],
                    carrier_effect: Some(CarrierCommitEffect::new(source, birth, mutations)),
                },
            };
            let effects = [(id, Arc::new(record))].into_iter().collect();
            let index = ReceiptIndex1074::new(&effects).unwrap();
            for slot in 0..6 {
                let entry = SourceNativeOccurrence {
                    source_revision: birth,
                    handle: StableRowHandle {
                        slot,
                        generation: 0,
                    },
                    coordinates: Arc::from([]),
                };
                let matches: Vec<_> = slots
                    .iter()
                    .enumerate()
                    .filter(|(_, s)| **s == slot)
                    .map(|(i, _)| i as u32)
                    .collect();
                let expected = (matches.len() == 1).then(|| matches[0]);
                for ordinal in 0..=slots.len() as u32 {
                    let got = index.resolve(semantic, relation, &entry, ordinal);
                    assert_eq!(got.is_ok(), expected == Some(ordinal));
                    if let Ok(carrier) = got {
                        assert_eq!(
                            carrier.relation_row().unwrap(),
                            &vec![Value::I64(ordinal as i64)]
                        );
                    }
                }
            }
        }
    }
}
