use kernel_change::RevisionEffectId;
use kernel_types::{ClientTransactionId, RevisionId};

use crate::binary_codec::{
    BinarySink, BinarySource, Cursor, push_u16, push_u64, push_u128, read_u32, read_u64,
};
use crate::descriptor::{
    DurablePhysicalRelationImage, DurablePhysicalTransitionImage, DurableRelationProof438,
    DurableRemoteAdoption566, DurableRevisionDescriptor, DurableTransitionReceipt438,
};
use crate::domain::{
    DurableCommittedTransaction, DurableRevisionChange, DurableTransactionIntent,
    DurableTransactionKey, IdempotencyEpoch,
};
use crate::metadata;
use crate::runtime::CodecError;
use sha2::{Digest as _, Sha256};

/// Current pre-release mutation payload discriminator.
///
/// CFMD has no released on-disk compatibility boundary yet. This tag identifies
/// the one maintained layout; older internal pass layouts fail closed instead of
/// creating compatibility branches in the active runtime.
pub const MUTATION_FORMAT_TAG: u16 = 0xC473;
pub const INTENT_SEAL_FORMAT_TAG: u16 = 0xC511;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CommitRecord {
    pub(crate) target_revision: RevisionId,
    pub(crate) prepare_lsn: u64,
    pub(crate) prepare_payload_crc32c: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct IntentSealRecord {
    pub(crate) key: DurableTransactionKey,
    pub(crate) committed: DurableCommittedTransaction,
}

pub(crate) fn encode_intent_seal_payload(record: &IntentSealRecord) -> Result<Vec<u8>, CodecError> {
    if record.committed.atomic_group_retry1213().is_some() {
        return Err(CodecError::CollectionTooLarge);
    }
    let mut out = Vec::new();
    push_u16(&mut out, INTENT_SEAL_FORMAT_TAG);
    push_u128(&mut out, record.key.transaction_id.raw());
    push_u64(&mut out, record.key.epoch.raw());
    metadata::encode_committed_transaction(&mut out, &record.committed)?;
    Ok(out)
}

pub(crate) fn decode_intent_seal_payload(payload: &[u8]) -> Result<IntentSealRecord, &'static str> {
    let mut cursor = Cursor::new(payload);
    if cursor.u16()? != INTENT_SEAL_FORMAT_TAG {
        return Err("unsupported pre-release intent-seal payload format");
    }
    let transaction_id = ClientTransactionId::new(cursor.u128()?);
    let epoch = IdempotencyEpoch::new(cursor.u64()?);
    let committed = metadata::decode_committed_transaction(&mut cursor)?;
    if committed.atomic_group_retry1213().is_some() {
        return Err("standalone intent seal cannot issue atomic group identity");
    }
    cursor.finish()?;
    Ok(IntentSealRecord {
        key: DurableTransactionKey::new(epoch, transaction_id),
        committed,
    })
}

pub(crate) fn encode_commit_payload(record: &CommitRecord) -> Vec<u8> {
    let mut out = Vec::with_capacity(12);
    crate::binary_codec::push_u64(&mut out, record.prepare_lsn);
    crate::binary_codec::push_u32(&mut out, record.prepare_payload_crc32c);
    out
}

pub(crate) fn decode_commit_payload(
    target_revision: RevisionId,
    payload: &[u8],
) -> Result<CommitRecord, &'static str> {
    if payload.len() != 12 {
        return Err("commit payload length mismatch");
    }
    Ok(CommitRecord {
        target_revision,
        prepare_lsn: read_u64(&payload[0..8]),
        prepare_payload_crc32c: read_u32(&payload[8..12]),
    })
}

pub(crate) const PREPARE_ABORT_FORMAT_TAG: u16 = 0xC633;

pub(crate) fn encode_prepare_abort_payload(token: crate::runtime::DurablePrepareToken) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(46);
    push_u16(&mut bytes, PREPARE_ABORT_FORMAT_TAG);
    push_u128(&mut bytes, token.transaction_id().raw());
    push_u128(&mut bytes, token.revision_effect_id().0);
    push_u64(&mut bytes, token.prepare_lsn());
    crate::binary_codec::push_u32(&mut bytes, token.prepare_payload_crc32c());
    bytes
}

pub(crate) fn decode_prepare_abort_payload(
    target_revision: RevisionId,
    payload: &[u8],
) -> Result<crate::runtime::DurablePrepareToken, &'static str> {
    if payload.len() != 46
        || u16::from_le_bytes([payload[0], payload[1]]) != PREPARE_ABORT_FORMAT_TAG
    {
        return Err("invalid exact PREPARE ABORT payload");
    }
    let mut id = [0_u8; 16];
    id.copy_from_slice(&payload[2..18]);
    let mut effect = [0_u8; 16];
    effect.copy_from_slice(&payload[18..34]);
    Ok(crate::runtime::DurablePrepareToken::from_wal(
        ClientTransactionId::new(u128::from_le_bytes(id)),
        target_revision,
        RevisionEffectId(u128::from_le_bytes(effect)),
        read_u64(&payload[34..42]),
        read_u32(&payload[42..46]),
    ))
}

fn validate_physical_target_schema(
    descriptor: &DurableRevisionDescriptor,
) -> Result<(), &'static str> {
    let Some(image) = &descriptor.physical_transition else {
        return Ok(());
    };
    let target_schema = match &descriptor.change {
        DurableRevisionChange::RelationData {
            semantic_revision, ..
        }
        | DurableRevisionChange::MixedRevision {
            semantic_revision, ..
        } => Some(semantic_revision.schema),
        DurableRevisionChange::SchemaMigration => {
            let crate::domain::DurableTransactionIntent::SchemaMigration { program, .. } =
                &descriptor.intent
            else {
                return Err("migration realization has no canonical program intent");
            };
            Some(program.target().schema.revision)
        }
        DurableRevisionChange::FullRevision
        | DurableRevisionChange::FullRevisionAndMaterializations => None,
    };
    if target_schema.is_some_and(|schema| schema != image.target_schema_revision) {
        return Err("physical transition schema is not bound to realized change");
    }
    Ok(())
}

/// A canonical intent owns each full target or migration program exactly once.
/// The realized change carries only a family marker; mismatched pairings must
/// fail before encoding, and before recovery admits an untrusted WAL frame.
fn validate_unique_payload_family(
    descriptor: &DurableRevisionDescriptor,
) -> Result<(), &'static str> {
    descriptor
        .change
        .matches_canonical_intent(&descriptor.intent)
        .then_some(())
        .ok_or("realized transition family differs from canonical intent")
}

fn validate_row_local_witness718(
    intent: &DurableTransactionIntent,
    image: &DurablePhysicalTransitionImage,
) -> Result<(), &'static str> {
    let DurableTransactionIntent::SchemaMigration {
        program,
        migration_complement,
        ..
    } = intent
    else {
        return if image.row_local_preimages718.is_empty() {
            Ok(())
        } else {
            Err("RowLocal preimage cannot accompany a non-migration effect")
        };
    };
    if image.incremental || image.transition_receipt438.is_some() {
        return Err("RowLocal migration must use one full physical transition");
    }
    let mut expected = if migration_complement.allows_native_forward_archive1042() {
        program
            .relation_rewrites()
            .iter()
            .filter_map(|rewrite| {
                if let kernel_transport::MigrationRelationRewrite::Rows(rows) = rewrite {
                    Some((rows.target_relation, rows.source_relation))
                } else {
                    None
                }
            })
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };
    expected.sort_unstable();
    let actual = image
        .row_local_preimages718
        .iter()
        .map(|proof| (proof.target_relation, proof.source_relation))
        .collect::<Vec<_>>();
    if (image.source_issued_query722 && actual != expected)
        || actual
            .iter()
            .any(|entry| expected.binary_search(entry).is_err())
    {
        return Err("RowLocal preimage is not an eligible canonical forward rewrite");
    }
    if image.row_local_preimages718.iter().any(|proof| {
        image
            .relations
            .binary_search_by_key(&proof.target_relation, |relation| relation.relation)
            .is_err()
    }) {
        return Err("RowLocal preimage lacks its physical target relation image");
    }
    Ok(())
}

fn validate_query_source_issuer722(
    intent: &DurableTransactionIntent,
    image: &DurablePhysicalTransitionImage,
) -> Result<(), &'static str> {
    if !image.source_issued_query722 {
        return Ok(());
    }
    let DurableTransactionIntent::SchemaMigration {
        program,
        migration_complement,
        ..
    } = intent
    else {
        return Err("Query source issuer requires a canonical migration intent");
    };
    if image.incremental
        || image.transition_receipt438.is_some()
        || image.source_issued_finite656
        || !migration_complement.allows_native_forward_archive1042()
        || !program.field_rewrites().is_empty()
        || program.relation_rewrites().is_empty()
        || image.target_schema_revision != program.target().schema.revision
        || !program.relation_rewrites().iter().any(|rewrite| {
            matches!(
                rewrite,
                kernel_transport::MigrationRelationRewrite::Query(_)
            )
        })
        || program
            .relation_rewrites()
            .iter()
            .any(|rewrite| match rewrite {
                kernel_transport::MigrationRelationRewrite::Query(query) => image
                    .relations
                    .binary_search_by_key(&query.target_relation, |relation| relation.relation)
                    .is_err(),
                kernel_transport::MigrationRelationRewrite::Rows(rows) => image
                    .row_local_preimages718
                    .binary_search_by_key(&rows.target_relation, |preimage| {
                        preimage.target_relation
                    })
                    .is_err(),
            })
    {
        return Err("Query source issuer is not a complete native forward query migration");
    }
    Ok(())
}

fn encode_prepare_identity_prefix(
    out: &mut impl PreparePayloadSink1093,
    descriptor: &DurableRevisionDescriptor,
) {
    let tag = out.format_tag1096();
    push_u16(out, tag);
    push_u128(out, descriptor.transaction_id.raw());
    push_u64(out, descriptor.idempotency_epoch.raw());
    match descriptor.revision_effect_id {
        Some(id) => {
            out.push(1);
            push_u128(out, id.0);
        }
        None => out.push(0),
    }
    push_u64(out, descriptor.source_revision.raw());
    crate::native_causal_codec::encode_atomic_group1213(out, descriptor.atomic_group1213);
}

/// PREPARE is deliberately just three orthogonal authorities:
/// transaction/provenance identity, canonical client intent, and realized change.
/// Direct vs residual/rebased/schema-transported is not a durable wire taxonomy.
fn receipt_has_lifecycle441(image: &crate::DurablePhysicalTransitionImage) -> bool {
    image
        .transition_receipt438
        .as_ref()
        .is_some_and(|receipt| receipt.lifecycle_proof441.is_some())
}

fn receipt_has_ownership439(image: &crate::DurablePhysicalTransitionImage) -> bool {
    image
        .transition_receipt438
        .as_ref()
        .is_some_and(|receipt| receipt.ownership_proof439.is_some())
}

/// The tag is meaningful only for the finite relation-only P09 protocol.
/// The actual B1 issuer is independently reissued and compared on replay.
fn validate_finite_source_issuer656(
    intent: &DurableTransactionIntent,
    change: &DurableRevisionChange,
    image: &DurablePhysicalTransitionImage,
    source_revision: RevisionId,
    target_revision: RevisionId,
) -> Result<(), &'static str> {
    if !image.incremental || !image.relations.is_empty() || image.transition_receipt438.is_some() {
        return Err("finite issuer cannot carry historical physical receipt");
    }
    let (relation_mutations, effect, change) = match (intent, change) {
        (
            DurableTransactionIntent::RelationData {
                relation_mutations, ..
            },
            DurableRevisionChange::RelationData {
                carrier_effect: Some(effect),
                relation_mutations: change,
                ..
            },
        ) => (relation_mutations, effect, change),
        (
            DurableTransactionIntent::MixedRevision {
                relation_mutations,
                model_delta: intent_model,
                ..
            },
            DurableRevisionChange::MixedRevision {
                carrier_effect: Some(effect),
                relation_mutations: change,
                model_delta,
                model_complement: Some(inverse),
                ..
            },
        ) if !model_delta.is_empty() && model_delta == intent_model && !inverse.is_empty() => {
            (relation_mutations, effect, change)
        }
        _ => return Err("finite issuer requires exact single-owner Carrier authority"),
    };
    if !change.is_empty()
        || effect.is_empty()
        || effect.source_revision() != source_revision
        || effect.target_revision() != target_revision
        || !intent.causal_observations().is_empty()
        || !intent.causal_observation_groups().is_empty()
        || !intent.relational_causal_observations().is_empty()
        || relation_mutations.is_empty()
    {
        return Err("finite issuer has incompatible causal or row payload");
    }
    Ok(())
}

pub(crate) fn encode_prepare_payload(
    descriptor: &DurableRevisionDescriptor,
) -> Result<Vec<u8>, CodecError> {
    let mut out = Vec::new();
    encode_prepare_payload_into1036(descriptor, &mut out)?;
    Ok(out)
}

/// Encode one PREPARE into a caller-owned reusable buffer. The same canonical
/// codec is used for journal writes and historical transcripts.
pub(crate) fn encode_prepare_payload_into1036<A: std::alloc::Allocator>(
    descriptor: &DurableRevisionDescriptor,
    out: &mut Vec<u8, A>,
) -> Result<(), CodecError> {
    out.clear();
    append_prepare_payload1036(descriptor, out)
}

/// Append a canonical payload to an already framed record. The checksum is
/// over the payload alone, not the record prefix.
pub(crate) fn append_prepare_payload1036<A: std::alloc::Allocator>(
    descriptor: &DurableRevisionDescriptor,
    out: &mut Vec<u8, A>,
) -> Result<(), CodecError> {
    let payload_start = out.len();
    encode_prepare_body1093(
        descriptor,
        &mut ContiguousPrepareSink1093 { out, payload_start },
    )
}

pub(crate) const TYPED_MIGRATION_FORMAT1096: u16 = 0xC698;
pub(crate) trait PreparePayloadSink1093: BinarySink + Sized {
    fn format_tag1096(&self) -> u16 {
        MUTATION_FORMAT_TAG
    }
    fn payload_digest1093(&mut self) -> [u8; 32];
    fn physical_relation1096(
        &mut self,
        _index: usize,
        image: &crate::PhysicalImageBytes1032,
    ) -> Result<(), CodecError> {
        self.physical_image1032(image)
    }
    fn preimages1096(
        &mut self,
        _index: usize,
        preimages: &crate::RowLocalPreimages1095,
    ) -> Result<(), CodecError> {
        for (handle, _) in preimages.iter() {
            push_u64(
                self,
                u64::try_from(handle.slot).map_err(|_| CodecError::LengthOverflow)?,
            );
            push_u64(self, handle.generation);
        }
        crate::binary_codec::push_len(self, preimages.len())?;
        for (_, row) in preimages.iter() {
            crate::binary_codec::push_len(self, row.len())?;
            for value in row {
                crate::binary_codec::encode_value(self, value, 0)?;
            }
        }
        Ok(())
    }
}

struct ContiguousPrepareSink1093<'a, A: std::alloc::Allocator> {
    out: &'a mut Vec<u8, A>,
    payload_start: usize,
}
impl<A: std::alloc::Allocator> BinarySink for ContiguousPrepareSink1093<'_, A> {
    fn push(&mut self, byte: u8) {
        self.out.push(byte);
    }
    fn extend_from_slice(&mut self, bytes: &[u8]) {
        self.out.extend_from_slice(bytes);
    }
}
impl<A: std::alloc::Allocator> PreparePayloadSink1093 for ContiguousPrepareSink1093<'_, A> {
    fn payload_digest1093(&mut self) -> [u8; 32] {
        Sha256::digest(&self.out[self.payload_start..]).into()
    }
}

/// Mandatory fixed Physical metadata, before the encoded program and change.
pub fn physical_migration_roster_floor1580(relation_count: usize) -> Option<usize> {
    (1usize + 3 * 8 + 4 + 32).checked_add(relation_count.checked_mul(16 + 8 + 4)?)
}

// Every typed owner has at least this fixed metadata, even if its
// authenticated buffer is identical to the predecessor. Check the original
// encoding cap before validating or opening a catalogue that cannot fit.
fn physical_fixed_metadata_floor1577(
    image: &crate::DurablePhysicalTransitionImage,
) -> Result<usize, CodecError> {
    let bad = || CodecError::CollectionTooLarge;
    let mut total = physical_migration_roster_floor1580(image.relations.len()).ok_or_else(bad)?;
    if let Some(receipt) = &image.transition_receipt438 {
        total = total
            .checked_add(4 + 5 * 4)
            .and_then(|n| {
                receipt
                    .relations
                    .len()
                    .checked_mul(16 + 3 * 32 + 2 * 4)
                    .and_then(|r| n.checked_add(r))
            })
            .ok_or_else(bad)?;
    }
    if !image.row_local_preimages718.is_empty() {
        let frontier = usize::from(
            image.row_local_preimages718[0]
                .source_next_occurrence_slot719
                .is_some(),
        ) * 8;
        total = total
            .checked_add(4)
            .and_then(|n| {
                image
                    .row_local_preimages718
                    .len()
                    .checked_mul(2 * 8 + 2 * 16 + frontier + 4)
                    .and_then(|r| n.checked_add(r))
            })
            .ok_or_else(bad)?;
    }
    if image.original_target_physical_digest819.is_some() {
        total = total.checked_add(32).ok_or_else(bad)?;
    }
    Ok(total)
}

pub(crate) fn encode_prepare_body1093(
    descriptor: &DurableRevisionDescriptor,
    out: &mut impl PreparePayloadSink1093,
) -> Result<(), CodecError> {
    if let Some(group) = descriptor.atomic_group1213 {
        group
            .validate(
                descriptor.transaction_id,
                descriptor.source_revision,
                descriptor.target_revision,
            )
            .map_err(|_| CodecError::LengthOverflow)?;
    }
    validate_unique_payload_family(descriptor).map_err(|_| CodecError::LengthOverflow)?;
    validate_physical_target_schema(descriptor).map_err(|_| CodecError::LengthOverflow)?;
    if descriptor.intent.target_revision() != descriptor.target_revision
        || descriptor
            .intent
            .source_revision()
            .is_some_and(|source| source != descriptor.source_revision)
    {
        return Err(CodecError::LengthOverflow);
    }
    encode_prepare_identity_prefix(out, descriptor);
    metadata::encode_transaction_intent(out, &descriptor.intent)?;
    metadata::encode_revision_change(out, &descriptor.change)?;
    match &descriptor.physical_transition {
        Some(image) => {
            out.check_budget1369()?;
            if let Some(remaining) = out.remaining_bytes1374() {
                if physical_fixed_metadata_floor1577(image)? > remaining {
                    return Err(CodecError::CollectionTooLarge);
                }
            }
            image.validate().map_err(|_| CodecError::LengthOverflow)?;
            validate_row_local_witness718(&descriptor.intent, image)
                .map_err(|_| CodecError::LengthOverflow)?;
            if image.source_revision != descriptor.source_revision
                || image.target_revision != descriptor.target_revision
            {
                return Err(CodecError::LengthOverflow);
            }
            if let Some(receipt) = &image.transition_receipt438 {
                if !image.incremental {
                    return Err(CodecError::LengthOverflow);
                }
                receipt
                    .validate_intent(&descriptor.intent)
                    .map_err(|_| CodecError::LengthOverflow)?;
                receipt
                    .validate_realized_cascade454(&descriptor.change)
                    .map_err(|_| CodecError::LengthOverflow)?;
                if let Some(origin) = &receipt.cascade_origin453 {
                    origin
                        .validate_against(
                            descriptor.source_revision,
                            &descriptor.intent,
                            &descriptor.change,
                        )
                        .map_err(|_| CodecError::LengthOverflow)?;
                }
            }
            if image.source_issued_finite656 {
                validate_finite_source_issuer656(
                    &descriptor.intent,
                    &descriptor.change,
                    image,
                    descriptor.source_revision,
                    descriptor.target_revision,
                )
                .map_err(|_| CodecError::LengthOverflow)?;
            }
            validate_query_source_issuer722(&descriptor.intent, image)
                .map_err(|_| CodecError::LengthOverflow)?;
            out.push(if image.original_target_physical_digest819.is_some() {
                if !matches!(
                    descriptor.intent,
                    crate::DurableTransactionIntent::RelationData { .. }
                ) {
                    return Err(CodecError::LengthOverflow);
                }
                17
            } else if image.source_issued_query722 {
                if image.row_local_preimages718.is_empty() {
                    15
                } else {
                    16
                }
            } else if image
                .row_local_preimages718
                .iter()
                .any(|w| w.source_next_occurrence_slot719.is_some())
            {
                14
            } else if !image.row_local_preimages718.is_empty() {
                13
            } else if image.source_issued_finite656 {
                12
            } else if !image.incremental {
                1
            } else if image.transition_receipt438.is_some() {
                if image
                    .transition_receipt438
                    .as_ref()
                    .is_some_and(|r| r.cascade_origin453.is_some())
                {
                    if image.relations.is_empty() { 10 } else { 11 }
                } else if receipt_has_lifecycle441(image) {
                    if image.relations.is_empty() { 8 } else { 9 }
                } else if receipt_has_ownership439(image) {
                    if image.relations.is_empty() { 6 } else { 7 }
                } else if image.relations.is_empty() {
                    4
                } else {
                    5
                }
            } else if image.relations.is_empty() {
                2
            } else {
                3
            });
            push_u64(out, image.source_revision.raw());
            push_u64(out, image.target_revision.raw());
            push_u64(out, image.target_schema_revision.raw());
            let count =
                u32::try_from(image.relations.len()).map_err(|_| CodecError::LengthOverflow)?;
            crate::binary_codec::push_u32(out, count);
            for (index, relation) in image.relations.iter().enumerate() {
                push_u128(out, relation.relation.raw());
                push_u64(out, relation.next_occurrence_slot);
                let len =
                    u32::try_from(relation.bytes.len()).map_err(|_| CodecError::LengthOverflow)?;
                crate::binary_codec::push_u32(out, len);
                out.physical_relation1096(index, &relation.bytes)?;
            }
            if let Some(receipt) = &image.transition_receipt438 {
                crate::binary_codec::push_u32(
                    out,
                    u32::try_from(receipt.relations.len())
                        .map_err(|_| CodecError::LengthOverflow)?,
                );
                for proof in &receipt.relations {
                    push_u128(out, proof.relation.raw());
                    out.extend_from_slice(&proof.source_page_digest);
                    out.extend_from_slice(&proof.target_page_digest);
                    out.extend_from_slice(&proof.p08_handle_digest);
                    crate::binary_codec::push_u32(out, proof.removed_count);
                    crate::binary_codec::push_u32(out, proof.inserted_count);
                }
                for count in [
                    receipt.field_patches,
                    receipt.lifecycle_changes,
                    receipt.ownership_changes,
                    receipt.causal_observations,
                    receipt.relational_causal_observations,
                ] {
                    crate::binary_codec::push_u32(out, count);
                }
                if let Some(proof) = &receipt.ownership_proof439 {
                    crate::binary_codec::push_u32(out, proof.affected_targets);
                    crate::binary_codec::push_u32(out, proof.orphan_deletions);
                    out.extend_from_slice(&proof.digest);
                }
                if let Some(proof) = &receipt.lifecycle_proof441 {
                    crate::binary_codec::push_u32(out, proof.touched_entities);
                    crate::binary_codec::push_u32(out, proof.removed_entities);
                    out.extend_from_slice(&proof.digest);
                }
                if let Some(origin) = &receipt.cascade_origin453 {
                    metadata::cascade_origin_codec::encode_origin(out, origin)?;
                }
            }
            if !image.row_local_preimages718.is_empty() {
                crate::binary_codec::push_len(out, image.row_local_preimages718.len())?;
                for (index, witness) in image.row_local_preimages718.iter().enumerate() {
                    push_u64(out, witness.source_revision.raw());
                    push_u64(out, witness.target_revision.raw());
                    push_u128(out, witness.source_relation.raw());
                    push_u128(out, witness.target_relation.raw());
                    if let Some(frontier) = witness.source_next_occurrence_slot719 {
                        push_u64(out, frontier);
                    }
                    crate::binary_codec::push_len(out, witness.old_occurrences.len())?;
                    out.preimages1096(index, &witness.old_occurrences)?;
                }
            }
            if let Some(digest) = image.original_target_physical_digest819 {
                out.extend_from_slice(&digest);
            }
            let checksum = out.payload_digest1093();
            out.extend_from_slice(&checksum);
        }
        None => out.push(0),
    }
    // No compatibility fallback: pre-release WAL has one canonical layout.
    // A remote adoption identity travels in the SAME PREPARE as the physical
    // and semantic effect; COMMIT refers to that exact PREPARE LSN and CRC.
    if let Some(provenance) = descriptor.remote_adoption566 {
        if provenance.branch.raw() == 0
            || crate::replication::replicated_origin(provenance.remote_effect).is_none()
        {
            return Err(CodecError::LengthOverflow);
        }
        out.push(1);
        push_u128(out, provenance.remote_effect.0);
        push_u128(out, provenance.branch.raw());
    }
    Ok(())
}

#[cfg(test)]
#[test]
fn cont1577_prepare_fixed_owner_floor_rejects_before_opening_any_image() {
    use crate::{
        DurableMigrationComplement, DurablePhysicalRelationImage, DurablePhysicalTransitionImage,
    };
    use kernel_lens::{ComplementCapsule, ComplementRetention, LensSpecId, SemanticManifestId};
    use kernel_schema::{Schema, SemanticContext, SemanticEnvironment};
    use kernel_types::{ClientTransactionId, SchemaRevisionId, SemanticEnvId, SemanticId};
    struct Sink {
        bytes: Vec<u8>,
        limit: usize,
        owners: usize,
    }
    impl BinarySink for Sink {
        fn push(&mut self, byte: u8) {
            self.bytes.push(byte);
        }
        fn extend_from_slice(&mut self, bytes: &[u8]) {
            self.bytes.extend_from_slice(bytes);
        }
        fn remaining_bytes1374(&self) -> Option<usize> {
            Some(self.limit.saturating_sub(self.bytes.len()))
        }
    }
    impl PreparePayloadSink1093 for Sink {
        fn format_tag1096(&self) -> u16 {
            TYPED_MIGRATION_FORMAT1096
        }
        fn payload_digest1093(&mut self) -> [u8; 32] {
            Sha256::digest(&self.bytes).into()
        }
        fn physical_relation1096(
            &mut self,
            _index: usize,
            _image: &crate::PhysicalImageBytes1032,
        ) -> Result<(), CodecError> {
            self.owners += 1;
            Ok(())
        }
    }
    let source = RevisionId::new(1);
    let target = RevisionId::new(2);
    let source_schema = SchemaRevisionId::new(1);
    let target_schema = SchemaRevisionId::new(2);
    let program = kernel_transport::SchemaMigrationProgram::new(
        SemanticContext {
            schema: Schema::new(target_schema),
            environment: SemanticEnvironment::new(SemanticEnvId::new(1)),
        },
        vec![],
        vec![],
    );
    let complement = DurableMigrationComplement::from_capsule(
        ComplementCapsule {
            source_schema,
            target_schema,
            lens_spec: LensSpecId(SemanticId::new(3)),
            semantic_pins: SemanticManifestId(SemanticId::new(4)),
            encoding_version: 1,
            complement: kernel_model::Value::Unit,
        },
        ComplementRetention::Forever,
    );
    let mut descriptor = DurableRevisionDescriptor::schema_migration_program(
        ClientTransactionId::new(9),
        source,
        target,
        program,
        complement,
        &kernel_semantics::SemanticRegistry::default(),
    )
    .unwrap();
    let sink = |limit| Sink {
        limit,
        bytes: Vec::new(),
        owners: 0,
    };
    let mut prefix = sink(usize::MAX);
    encode_prepare_body1093(&descriptor, &mut prefix).unwrap();
    assert_eq!(prefix.bytes.pop(), Some(0)); // independent original missing-physical tag
    for n in [0u64, 1, 4096] {
        descriptor.physical_transition = Some(DurablePhysicalTransitionImage {
            incremental: false,
            source_revision: source,
            target_revision: target,
            target_schema_revision: target_schema,
            relations: std::sync::Arc::new(
                (1..=n)
                    .map(|id| DurablePhysicalRelationImage {
                        relation: SemanticId::new(u128::from(id)),
                        next_occurrence_slot: 1,
                        bytes: vec![1u8].into(),
                    })
                    .collect(),
            ),
            transition_receipt438: None,
            row_local_preimages718: Default::default(),
            source_issued_finite656: false,
            source_issued_query722: false,
            original_target_physical_digest819: None,
        });
        let exact = prefix.bytes.len() + 61 + 28 * n as usize;
        let mut too_short = sink(exact - 1);
        assert!(matches!(
            encode_prepare_body1093(&descriptor, &mut too_short),
            Err(CodecError::CollectionTooLarge)
        ));
        assert_eq!(too_short.bytes, prefix.bytes);
        assert_eq!(too_short.owners, 0);
        let mut admitted = sink(exact);
        encode_prepare_body1093(&descriptor, &mut admitted).unwrap();
        let mut independent = sink(usize::MAX);
        encode_prepare_body1093(&descriptor, &mut independent).unwrap();
        assert_eq!(admitted.bytes, independent.bytes);
        assert_eq!(admitted.bytes.len(), exact);
        assert_eq!(admitted.owners, n as usize);
    }
    println!(
        "CONT1577_PHYSICAL_ROSTER owner_rows=0,1,4096 one_short_zero_opens=true exact_wire=true PASS"
    );
}

pub(crate) fn decode_prepare_payload(
    target_revision: RevisionId,
    payload: &[u8],
) -> Result<DurableRevisionDescriptor, &'static str> {
    decode_prepare_source1094(target_revision, &mut Cursor::new(payload))
}

pub(crate) trait PrepareDecodeSource1094: BinarySource + Sized {
    fn format_tag1096(&self) -> u16 {
        MUTATION_FORMAT_TAG
    }
    fn prefix_digest1094(&self) -> [u8; 32];
    fn pinned_row_local_roster1601(&self) -> Option<crate::DurableRowLocalRoster1601> {
        None
    }
    fn pinned_physical_relations1579(
        &self,
    ) -> Option<std::sync::Arc<Vec<DurablePhysicalRelationImage>>> {
        None
    }
    fn physical_relation1096(
        &mut self,
        _index: usize,
        len: usize,
    ) -> Result<crate::PhysicalImageBytes1032, &'static str> {
        crate::PhysicalImageBytes1032::decode_frame(self, len)
    }
    fn preimages1096(
        &mut self,
        _index: usize,
        count: usize,
    ) -> Result<crate::RowLocalPreimages1095, &'static str> {
        let mut handles = Vec::with_capacity(self.bounded_capacity(count));
        for _ in 0..count {
            handles.push(kernel_types::StableRowHandle {
                slot: usize::try_from(self.u64()?)
                    .map_err(|_| "RowLocal old handle slot overflow")?,
                generation: self.u64()?,
            });
        }
        let rows = self.rows(0)?;
        if rows.len() != handles.len() {
            return Err("RowLocal old occurrence/raw cardinality mismatch");
        }
        crate::RowLocalPreimages1095::from_ordered(handles.into_iter().zip(rows))
    }
}

impl PrepareDecodeSource1094 for Cursor<'_> {
    fn prefix_digest1094(&self) -> [u8; 32] {
        Sha256::digest(self.consumed1094()).into()
    }
}

pub(crate) fn decode_prepare_source1094(
    target_revision: RevisionId,
    cursor: &mut impl PrepareDecodeSource1094,
) -> Result<DurableRevisionDescriptor, &'static str> {
    if cursor.u16()? != cursor.format_tag1096() {
        return Err("unsupported pre-release mutation payload format");
    }
    let transaction_id = ClientTransactionId::new(cursor.u128()?);
    let idempotency_epoch = IdempotencyEpoch::new(cursor.u64()?);
    let revision_effect_id = match cursor.u8()? {
        0 => None,
        1 => Some(RevisionEffectId(cursor.u128()?)),
        _ => return Err("invalid revision effect identity tag"),
    };
    let source_revision = RevisionId::new(cursor.u64()?);
    let atomic_group1213 = crate::native_causal_codec::decode_atomic_group1213(cursor)?;
    if let Some(group) = atomic_group1213 {
        group.validate(transaction_id, source_revision, target_revision)?;
    }
    let intent = metadata::decode_transaction_intent(cursor)?;
    let change = metadata::decode_revision_change(cursor)?;
    let physical_transition = match cursor.u8()? {
        0 => None,
        tag @ (1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17) => {
            let incremental = tag != 1 && tag != 13 && tag != 14 && tag != 15 && tag != 16;
            let source_revision_image = RevisionId::new(cursor.u64()?);
            let target_revision_image = RevisionId::new(cursor.u64()?);
            let target_schema_revision = kernel_types::SchemaRevisionId::new(cursor.u64()?);
            if source_revision_image != source_revision || target_revision_image != target_revision
            {
                return Err("physical image revision binding mismatch");
            }
            let count = cursor.len()?;
            let pinned = cursor.pinned_physical_relations1579();
            if pinned.as_ref().is_some_and(|roster| roster.len() != count) {
                return Err("pinned physical roster length mismatch");
            }
            let mut relations = pinned
                .is_none()
                .then(|| Vec::with_capacity(cursor.bounded_capacity(count)));
            for index in 0..count {
                let relation = kernel_types::SemanticId::new(cursor.u128()?);
                let next_occurrence_slot = cursor.u64()?;
                let len =
                    usize::try_from(cursor.u32()?).map_err(|_| "physical image length overflow")?;
                if let Some(pinned) = &pinned {
                    let original = &pinned[index];
                    if original.relation != relation
                        || original.next_occurrence_slot != next_occurrence_slot
                        || original.bytes.len() != len
                    {
                        return Err("pinned physical owner coordinates mismatch");
                    }
                } else {
                    let bytes = cursor.physical_relation1096(index, len)?;
                    relations
                        .as_mut()
                        .expect("untrusted roster allocator")
                        .push(DurablePhysicalRelationImage {
                            relation,
                            next_occurrence_slot,
                            bytes,
                        });
                }
            }
            let relations =
                pinned.unwrap_or_else(|| std::sync::Arc::new(relations.expect("untrusted roster")));
            let transition_receipt438 = if matches!(tag, 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11) {
                let count = cursor.len()?;
                let mut proofs = Vec::with_capacity(cursor.bounded_capacity(count));
                for _ in 0..count {
                    let relation = kernel_types::SemanticId::new(cursor.u128()?);
                    let mut source_page_digest = [0; 32];
                    cursor.read_exact_into(&mut source_page_digest)?;
                    let mut target_page_digest = [0; 32];
                    cursor.read_exact_into(&mut target_page_digest)?;
                    let mut p08_handle_digest = [0; 32];
                    cursor.read_exact_into(&mut p08_handle_digest)?;
                    proofs.push(DurableRelationProof438 {
                        relation,
                        source_page_digest,
                        target_page_digest,
                        p08_handle_digest,
                        removed_count: cursor.u32()?,
                        inserted_count: cursor.u32()?,
                    });
                }
                let field_patches = cursor.u32()?;
                let lifecycle_changes = cursor.u32()?;
                let ownership_changes = cursor.u32()?;
                let causal_observations = cursor.u32()?;
                let relational_causal_observations = cursor.u32()?;
                let ownership_proof439 = if matches!(tag, 6 | 7 | 8 | 9 | 10 | 11) {
                    let affected_targets = cursor.u32()?;
                    let orphan_deletions = cursor.u32()?;
                    let mut digest = [0u8; 32];
                    cursor.read_exact_into(&mut digest)?;
                    Some(crate::DurableOwnershipProof439 {
                        affected_targets,
                        orphan_deletions,
                        digest,
                    })
                } else {
                    None
                };
                let lifecycle_proof441 = if matches!(tag, 8 | 9 | 10 | 11) {
                    let touched_entities = cursor.u32()?;
                    let removed_entities = cursor.u32()?;
                    let mut digest = [0u8; 32];
                    cursor.read_exact_into(&mut digest)?;
                    Some(crate::DurableLifecycleProof441 {
                        touched_entities,
                        removed_entities,
                        digest,
                    })
                } else {
                    None
                };
                let cascade_origin453 = if matches!(tag, 10 | 11) {
                    Some(metadata::cascade_origin_codec::decode_origin(cursor)?)
                } else {
                    None
                };
                let receipt = DurableTransitionReceipt438 {
                    cascade_origin453,
                    ownership_proof439,
                    lifecycle_proof441,
                    relations: proofs,
                    field_patches,
                    lifecycle_changes,
                    ownership_changes,
                    causal_observations,
                    relational_causal_observations,
                };
                receipt.validate_intent(&intent)?;
                receipt.validate_realized_cascade454(&change)?;
                if let Some(origin) = &receipt.cascade_origin453 {
                    origin.validate_against(source_revision, &intent, &change)?;
                }
                Some(receipt)
            } else {
                None
            };
            let row_local_preimages718 = if tag == 13 || tag == 14 || tag == 16 {
                let count = cursor.len()?;
                let pinned = cursor.pinned_row_local_roster1601();
                if pinned.as_ref().is_some_and(|r| r.len() != count) {
                    return Err("pinned RowLocal roster length mismatch");
                }
                let mut proofs = pinned
                    .is_none()
                    .then(|| Vec::with_capacity(cursor.bounded_capacity(count)));
                for index in 0..count {
                    let source_revision = RevisionId::new(cursor.u64()?);
                    let target_revision = RevisionId::new(cursor.u64()?);
                    let source_relation = kernel_types::SemanticId::new(cursor.u128()?);
                    let target_relation = kernel_types::SemanticId::new(cursor.u128()?);
                    let source_next_occurrence_slot719 = if tag == 14 || tag == 16 {
                        Some(cursor.u64()?)
                    } else {
                        None
                    };
                    let count = cursor.len()?;
                    if let Some(pinned) = &pinned {
                        let fixed = &pinned[index];
                        if fixed.source_revision != source_revision
                            || fixed.target_revision != target_revision
                            || fixed.source_relation != source_relation
                            || fixed.target_relation != target_relation
                            || fixed.source_next_occurrence_slot719
                                != source_next_occurrence_slot719
                            || fixed.old_occurrences.len() != count
                        {
                            return Err("pinned RowLocal owner coordinates mismatch");
                        }
                    } else {
                        let old_occurrences = cursor.preimages1096(index, count)?;
                        proofs.as_mut().expect("untrusted RowLocal roster").push(
                            crate::DurableRowLocalPreimage718 {
                                source_revision,
                                target_revision,
                                source_relation,
                                target_relation,
                                source_next_occurrence_slot719,
                                old_occurrences,
                            },
                        );
                    }
                }
                pinned.unwrap_or_else(|| proofs.expect("untrusted RowLocal roster").into())
            } else {
                crate::DurableRowLocalRoster1601::default()
            };
            let original_target_physical_digest819 = if tag == 17 {
                if !matches!(intent, crate::DurableTransactionIntent::RelationData { .. }) {
                    return Err("original physical-root issuer belongs to RelationData");
                }
                let mut digest = [0u8; 32];
                cursor.read_exact_into(&mut digest)?;
                Some(digest)
            } else {
                None
            };
            let expected_digest = cursor.prefix_digest1094();
            let mut digest = [0u8; 32];
            cursor.read_exact_into(&mut digest)?;
            if expected_digest != digest {
                return Err("physical image digest mismatch");
            }
            if ((tag == 2 || tag == 4 || tag == 6 || tag == 8 || tag == 10)
                && !relations.is_empty())
                || ((tag == 3 || tag == 5 || tag == 7 || tag == 9 || tag == 11)
                    && relations.is_empty())
            {
                return Err("invalid incremental physical receipt mode");
            }
            let image = DurablePhysicalTransitionImage {
                incremental,
                source_revision: source_revision_image,
                target_revision: target_revision_image,
                target_schema_revision,
                relations,
                transition_receipt438,
                source_issued_finite656: tag == 12,
                source_issued_query722: tag == 15 || tag == 16,
                original_target_physical_digest819,
                row_local_preimages718,
            };
            image.validate()?;
            validate_row_local_witness718(&intent, &image)?;
            validate_query_source_issuer722(&intent, &image)?;
            if image.source_issued_finite656 {
                validate_finite_source_issuer656(
                    &intent,
                    &change,
                    &image,
                    source_revision,
                    target_revision,
                )?;
            }
            Some(image)
        }
        _ => return Err("invalid physical image presence tag"),
    };
    let remote_adoption566 = if cursor.remaining() == 0 {
        None
    } else {
        match cursor.u8()? {
            1 => {
                let remote_effect = RevisionEffectId(cursor.u128()?);
                let branch = crate::replication::ReplicationBranchId::new(cursor.u128()?);
                if crate::replication::replicated_origin(remote_effect).is_none()
                    || branch.raw() == 0
                {
                    return Err("remote adoption has zero causal identity or branch");
                }
                Some(DurableRemoteAdoption566 {
                    remote_effect,
                    branch,
                })
            }
            _ => return Err("invalid remote adoption presence tag"),
        }
    };
    if cursor.remaining() != 0 {
        return Err("trailing bytes in mutation payload");
    }

    let descriptor = DurableRevisionDescriptor {
        atomic_group1213,
        idempotency_epoch,
        revision_effect_id,
        transaction_id,
        source_revision,
        target_revision,
        intent,
        change,
        physical_transition,
        remote_adoption566,
    };
    validate_unique_payload_family(&descriptor)?;
    validate_physical_target_schema(&descriptor)?;
    if descriptor.intent.target_revision() != target_revision {
        return Err("prepare intent target revision mismatch");
    }
    if descriptor
        .intent
        .source_revision()
        .is_some_and(|source| source != source_revision)
    {
        return Err("prepare intent source revision mismatch");
    }
    Ok(descriptor)
}
