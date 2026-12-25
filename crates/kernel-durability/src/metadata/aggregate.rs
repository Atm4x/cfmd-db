use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;

use kernel_change::RevisionEffectId;
use kernel_semantics::BuiltinSemanticModuleSpec;
use kernel_types::{ClientTransactionId, RevisionId, SchemaRevisionId};

use crate::binary_codec::{
    BinarySink, BinarySource, CountingBinarySink, Cursor, MAX_CANONICAL_PAYLOAD_LEN,
    MAX_COLLECTION_LEN, ReadBinarySource, StreamingBinarySink, push_byte_frame1030, push_len,
    push_u64, push_u128, read_byte_frame_len1030,
};
use crate::descriptor::{
    DurableArtifactCore, DurableCausalCheckpoint416, DurableCausalOutputImage416,
    DurableMaterializationSpec, DurablePhysicalArtifactSpec, DurablePhysicalCheckpointImage,
    DurablePhysicalRelationImage,
};
use crate::domain::{
    DurableCommittedTransaction, DurableExternalFreshnessBinding, DurableMigrationComplement,
    DurableRevisionEffectRecord, DurableTransactionKey, HistoricalEpochAnchor, IdempotencyEpoch,
};
use crate::runtime::{CodecError, DurabilityError};

use super::artifact_codec::{
    decode_artifact_cores, decode_materialization_specs, decode_migration_complements,
    decode_physical_artifact_specs, encode_artifact_cores, encode_materialization_specs,
    encode_migration_complements, encode_physical_artifact_specs,
};
use super::intent_codec::{
    decode_committed_transaction, decode_semantic_module_spec, decode_transaction_intent,
    encode_committed_transaction, encode_semantic_module_spec, encode_transaction_intent,
};

const METADATA_FORMAT_TAG: u16 = 0xC46D;
const RETIRED_RETRY_KEYS_TAG744: u16 = 0xC744;
const RETIRED_RETRY_KEYS_VERSION744: u16 = 1;
const CAUSAL_CHECKPOINT_TAG416: u16 = 0xC416;
const CHECKPOINT_ADOPTIONS_TAG568: u16 = 0xC568;
const PHYSICAL_CHECKPOINT_TAG188: u16 = 0xC188;
const MAX_PHYSICAL_CHECKPOINT_RELATIONS188: usize = 100_000;
const SEMANTIC_COMPILER_POLICY_TAG: u16 = 0xC76A;
const SEMANTIC_COMPILER_POLICY_VERSION: u16 = 1;
const EARLY_SOURCE_TAG687: u16 = 0xC687;
const EARLY_SOURCE_VERSION1035: u16 = 4;
const HISTORICAL_GENERATION_CAPSULE_TAG660: u16 = 0xC660;
const HISTORICAL_GENERATION_CAPSULE_VERSION660: u16 = 1;
const MAX_HISTORICAL_GENERATION_CAPSULE660: usize = 256 * 1024 * 1024;
const FORK_BIRTH_PARENT_TAG845: u16 = 0xC845;
const FORK_BIRTH_PARENT_VERSION845: u16 = 1;
const RETAINED_PORTABLE_CHECKPOINT_TAG817: u16 = 0xC817;
const RETAINED_PORTABLE_CHECKPOINT_VERSION817: u16 = 1;
const REPLAY_CUT_TAG_H0001: u16 = 0xC801;
const REPLAY_CUT_VERSION_H0001: u16 = 3;
const CARRIER_HISTORY_PINS_TAG_H0018: u16 = 0xC818;
const CARRIER_HISTORY_PINS_VERSION_H0018: u16 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct DurableCheckpointRealizationBinding {
    pub revision: RevisionId,
    pub encoded_len: u64,
    pub crc32c: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct DurableCheckpointAdoption568 {
    pub branch: crate::replication::ReplicationBranchId,
    pub local_effect: RevisionEffectId,
    pub target_revision: RevisionId,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct DurableStoreMetadata {
    pub external_freshness: Option<DurableExternalFreshnessBinding>,
    pub current_idempotency_epoch: IdempotencyEpoch,
    pub minimum_retry_epoch: IdempotencyEpoch,
    pub materializations: Vec<DurableMaterializationSpec>,
    pub semantic_compiler_policy: crate::DurableSemanticCompilerPolicy,
    pub physical_artifacts: Vec<DurablePhysicalArtifactSpec>,
    pub artifact_cores: Vec<DurableArtifactCore>,
    pub migration_complements: Vec<DurableMigrationComplement>,
    pub historical_epoch_anchors: BTreeMap<RevisionEffectId, HistoricalEpochAnchor>,
    pub carrier_history_pins_h0018: crate::store::CarrierHistoryPinsH0018,
    pub committed_transactions: crate::store::RetryTransactionsH0008,
    pub retired_retry_keys744: crate::store::RetiredRetryKeysH0008,
    pub semantic_modules: Vec<BuiltinSemanticModuleSpec>,
    pub next_revision_effect_id: u128,
    pub causal_coverage_root: Option<RevisionId>,
    pub revision_effects: crate::store::CausalEffectsH0007,
    pub revision_effect_frontiers: crate::store::CausalFrontiersH0007,
    pub checkpoint_realization: Option<DurableCheckpointRealizationBinding>,
    pub physical_checkpoint: Option<DurablePhysicalCheckpointImage>,
    pub causal_checkpoint416: Option<DurableCausalCheckpoint416>,
    pub checkpoint_adoptions568: BTreeMap<RevisionEffectId, DurableCheckpointAdoption568>,
    pub historical_generation_capsule660: Option<Vec<u8>>,
    pub early_source687: Option<crate::history_frames1034::HistoryFrames1034>,
    pub retained_portable_checkpoint817: Option<Vec<u8>>,
    pub fork_birth_parent845: Option<crate::replication::ForkBirthParent845>,
    pub replay_cut_h0001: Option<crate::ReplayCutAuthorityH0001>,
}

type DecodedRevisionEffectState = (
    Option<RevisionId>,
    crate::store::CausalEffectsH0007,
    crate::store::CausalFrontiersH0007,
);

pub(crate) fn encode(metadata: &DurableStoreMetadata) -> Result<Vec<u8>, CodecError> {
    let mut out = Vec::new();
    encode_into(&mut out, metadata)?;
    Ok(out)
}

#[cfg(feature = "test-crash697")]
pub(crate) fn encode_hostile_replay_fixture_h0003(
    metadata: &DurableStoreMetadata,
) -> Result<Vec<u8>, CodecError> {
    let mut candidate = metadata.clone();
    let proof = candidate.replay_cut_h0001.take();
    let mut bytes = encode(&candidate)?;
    if let Some(proof) = proof {
        bytes.extend_from_slice(&REPLAY_CUT_TAG_H0001.to_le_bytes());
        bytes.extend_from_slice(&REPLAY_CUT_VERSION_H0001.to_le_bytes());
        proof.encode(&mut bytes);
    }
    Ok(bytes)
}

pub(crate) fn encoded_len(metadata: &DurableStoreMetadata) -> Result<u64, CodecError> {
    let mut sink = CountingBinarySink::default();
    encode_into(&mut sink, metadata)?;
    sink.len()
}

pub(crate) fn stream(
    metadata: &DurableStoreMetadata,
    emit: &mut dyn FnMut(&[u8]) -> Result<(), DurabilityError>,
) -> Result<(), DurabilityError> {
    let mut sink = StreamingBinarySink::new(emit);
    encode_into(&mut sink, metadata)?;
    sink.finish()
}

pub(crate) fn encode_into(
    out: &mut impl BinarySink,
    metadata: &DurableStoreMetadata,
) -> Result<(), CodecError> {
    out.extend_from_slice(&METADATA_FORMAT_TAG.to_le_bytes());
    if metadata.minimum_retry_epoch > metadata.current_idempotency_epoch {
        return Err(CodecError::CollectionTooLarge);
    }
    push_u64(out, metadata.current_idempotency_epoch.raw());
    push_u64(out, metadata.minimum_retry_epoch.raw());
    encode_materialization_specs(out, &metadata.materializations)?;
    encode_physical_artifact_specs(out, &metadata.physical_artifacts)?;
    encode_artifact_cores(out, &metadata.artifact_cores)?;
    encode_migration_complements(out, &metadata.migration_complements)?;
    push_len(out, metadata.historical_epoch_anchors.len())?;
    for (effect_id, anchor) in &metadata.historical_epoch_anchors {
        if effect_id != &anchor.effect_id {
            return Err(CodecError::CollectionTooLarge);
        }
        push_u128(out, effect_id.0);
        push_u64(out, anchor.source_revision.raw());
        push_u64(out, anchor.source_schema.raw());
        push_u64(out, anchor.generation);
    }
    push_len(out, metadata.committed_transactions.len())?;
    for (key, intent) in &metadata.committed_transactions {
        if key.epoch < metadata.minimum_retry_epoch
            || key.epoch > metadata.current_idempotency_epoch
        {
            return Err(CodecError::CollectionTooLarge);
        }
        push_u64(out, key.epoch.raw());
        push_u128(out, key.transaction_id.raw());
        intent
            .validate_atomic_group_retry1213(key.transaction_id)
            .map_err(|_| CodecError::CollectionTooLarge)?;
        encode_committed_transaction(out, intent)?;
    }
    let mut modules = metadata.semantic_modules.clone();
    modules.sort_by_key(|spec| spec.digest());
    modules.dedup_by_key(|spec| spec.digest());
    push_len(out, modules.len())?;
    for spec in modules {
        encode_semantic_module_spec(out, spec);
    }
    push_u128(out, metadata.next_revision_effect_id);
    encode_revision_effect_state(
        out,
        metadata.causal_coverage_root,
        &metadata.revision_effects,
        &metadata.revision_effect_frontiers,
    )?;
    encode_external_freshness(out, metadata.external_freshness);
    encode_checkpoint_realization(out, metadata.checkpoint_realization);
    encode_physical_checkpoint188(out, metadata.physical_checkpoint.as_ref())?;
    encode_causal_checkpoint416(out, metadata)?;
    out.extend_from_slice(&CHECKPOINT_ADOPTIONS_TAG568.to_le_bytes());
    push_len(out, metadata.checkpoint_adoptions568.len())?;
    for (remote, certificate) in &metadata.checkpoint_adoptions568 {
        push_u128(out, remote.0);
        push_u128(out, certificate.branch.raw());
        push_u128(out, certificate.local_effect.0);
        push_u64(out, certificate.target_revision.raw());
    }
    if metadata.semantic_compiler_policy == crate::DurableSemanticCompilerPolicy::ExactI64V1
        || metadata.historical_generation_capsule660.is_some()
        || metadata.early_source687.is_some()
    {
        out.extend_from_slice(&SEMANTIC_COMPILER_POLICY_TAG.to_le_bytes());
        out.extend_from_slice(&SEMANTIC_COMPILER_POLICY_VERSION.to_le_bytes());
        out.push(u8::from(
            metadata.semantic_compiler_policy == crate::DurableSemanticCompilerPolicy::ExactI64V1,
        ));
    }
    if let Some(bytes) = &metadata.historical_generation_capsule660 {
        if bytes.len() > MAX_HISTORICAL_GENERATION_CAPSULE660 {
            return Err(CodecError::CollectionTooLarge);
        }
        out.extend_from_slice(&HISTORICAL_GENERATION_CAPSULE_TAG660.to_le_bytes());
        out.extend_from_slice(&HISTORICAL_GENERATION_CAPSULE_VERSION660.to_le_bytes());
        push_byte_frame1030(out, bytes, MAX_HISTORICAL_GENERATION_CAPSULE660)?;
    }
    if let Some(history) = &metadata.early_source687 {
        out.extend_from_slice(&EARLY_SOURCE_TAG687.to_le_bytes());
        out.extend_from_slice(&EARLY_SOURCE_VERSION1035.to_le_bytes());
        push_len(out, history.frames().len())?;
        for frame in history.frames() {
            out.extend_from_slice(&(frame.bytes().len() as u32).to_le_bytes());
            out.historical_frame1034(frame);
        }
    }
    if !metadata.retired_retry_keys744.is_empty() {
        out.extend_from_slice(&RETIRED_RETRY_KEYS_TAG744.to_le_bytes());
        out.extend_from_slice(&RETIRED_RETRY_KEYS_VERSION744.to_le_bytes());
        push_len(out, metadata.retired_retry_keys744.len())?;
        for key in &metadata.retired_retry_keys744 {
            if key.epoch < metadata.minimum_retry_epoch
                || key.epoch > metadata.current_idempotency_epoch
                || metadata.committed_transactions.contains_key(key)
            {
                return Err(CodecError::CollectionTooLarge);
            }
            push_u64(out, key.epoch.raw());
            push_u128(out, key.transaction_id.raw());
        }
    }
    if let Some(bytes) = &metadata.retained_portable_checkpoint817 {
        if bytes.is_empty() || bytes.len() > MAX_HISTORICAL_GENERATION_CAPSULE660 {
            return Err(CodecError::CollectionTooLarge);
        }
        out.extend_from_slice(&RETAINED_PORTABLE_CHECKPOINT_TAG817.to_le_bytes());
        out.extend_from_slice(&RETAINED_PORTABLE_CHECKPOINT_VERSION817.to_le_bytes());
        push_u64(
            out,
            u64::try_from(bytes.len()).map_err(|_| CodecError::LengthOverflow)?,
        );
        out.immutable_frame1031(bytes);
    }
    if let Some(parent) = &metadata.fork_birth_parent845 {
        if !parent.structurally_valid() {
            return Err(CodecError::LengthOverflow);
        }
        let signed = crate::replication::codec::encode_signed_peer_evidence(&parent.signed_source)
            .map_err(|_| CodecError::LengthOverflow)?;
        out.extend_from_slice(&FORK_BIRTH_PARENT_TAG845.to_le_bytes());
        out.extend_from_slice(&FORK_BIRTH_PARENT_VERSION845.to_le_bytes());
        out.extend_from_slice(&parent.cluster.0);
        push_u64(out, parent.fork_revision.raw());
        push_u64(out, parent.causal_coverage_root.raw());
        push_len(out, signed.len())?;
        out.extend_from_slice(&signed);
    }
    if let Some(proof) = &metadata.replay_cut_h0001 {
        proof
            .verify_metadata(metadata)
            .map_err(|_| CodecError::CollectionTooLarge)?;
        out.extend_from_slice(&REPLAY_CUT_TAG_H0001.to_le_bytes());
        out.extend_from_slice(&REPLAY_CUT_VERSION_H0001.to_le_bytes());
        proof.encode(out);
    }
    if !metadata.carrier_history_pins_h0018.is_empty() {
        out.extend_from_slice(&CARRIER_HISTORY_PINS_TAG_H0018.to_le_bytes());
        out.extend_from_slice(&CARRIER_HISTORY_PINS_VERSION_H0018.to_le_bytes());
        push_len(out, metadata.carrier_history_pins_h0018.len())?;
        for (id, reference) in &metadata.carrier_history_pins_h0018 {
            if *id != reference.id() {
                return Err(CodecError::CollectionTooLarge);
            }
            reference.encode(out)?;
        }
    }
    Ok(())
}

fn decode_metadata_header(
    cursor: &mut impl BinarySource,
) -> Result<(IdempotencyEpoch, IdempotencyEpoch), &'static str> {
    let tag = cursor.u16()?;
    if tag != METADATA_FORMAT_TAG {
        return Err("unsupported pre-release durable metadata format");
    }
    let current = IdempotencyEpoch::new(cursor.u64()?);
    let minimum = IdempotencyEpoch::new(cursor.u64()?);
    if minimum > current {
        return Err("minimum retry epoch exceeds current idempotency epoch");
    }
    Ok((current, minimum))
}

pub(crate) fn decode(bytes: &[u8]) -> Result<DurableStoreMetadata, &'static str> {
    let mut cursor = Cursor::new(bytes);
    decode_from_cursor(&mut cursor, &mut |_, _| Ok(()))
}

pub(crate) fn decode_from_reader(
    reader: &mut dyn Read,
    len: u64,
) -> Result<DurableStoreMetadata, &'static str> {
    let mut cursor = ReadBinarySource::new(reader, len);
    decode_from_cursor(&mut cursor, &mut |_, _| Ok(()))
}

/// Decode the canonical stream and expose the exact C188 frame position to
/// directory admission. The observer never supplies bytes or changes the codec.
pub(crate) fn decode_directory_reader1033(
    reader: &mut dyn Read,
    len: u64,
    observe: &mut impl FnMut(u64, &crate::PhysicalImageBytes1032) -> Result<(), &'static str>,
) -> Result<DurableStoreMetadata, &'static str> {
    let mut cursor = ReadBinarySource::new(reader, len);
    decode_from_cursor(&mut cursor, &mut |remaining, image| {
        observe(len - remaining, image)
    })
}

fn decode_from_cursor(
    cursor: &mut impl BinarySource,
    observe: &mut impl FnMut(u64, &crate::PhysicalImageBytes1032) -> Result<(), &'static str>,
) -> Result<DurableStoreMetadata, &'static str> {
    let (current_idempotency_epoch, minimum_retry_epoch) = decode_metadata_header(cursor)?;
    let materializations = decode_materialization_specs(cursor)?;
    let physical_artifacts = decode_physical_artifact_specs(cursor)?;
    let artifact_cores = decode_artifact_cores(cursor)?;
    let migration_complements = decode_migration_complements(cursor)?;
    let count = cursor.len()?;
    let mut historical_epoch_anchors = BTreeMap::new();
    for _ in 0..count {
        let effect_id = RevisionEffectId(cursor.u128()?);
        let anchor = HistoricalEpochAnchor {
            effect_id,
            source_revision: RevisionId::new(cursor.u64()?),
            source_schema: SchemaRevisionId::new(cursor.u64()?),
            generation: cursor.u64()?,
        };
        if historical_epoch_anchors.insert(effect_id, anchor).is_some() {
            return Err("historical epoch anchors are not unique by effect identity");
        }
    }

    let transaction_count = cursor.len()?;
    let mut committed_transactions = crate::store::RetryTransactionsH0008::default();
    let mut previous_transaction = None;
    for _ in 0..transaction_count {
        let epoch = IdempotencyEpoch::new(cursor.u64()?);
        let transaction_id = ClientTransactionId::new(cursor.u128()?);
        let key = DurableTransactionKey::new(epoch, transaction_id);
        if previous_transaction.is_some_and(|prior: DurableTransactionKey| prior >= key) {
            return Err("transaction retry keys are not strictly sorted and unique");
        }
        if epoch < minimum_retry_epoch || epoch > current_idempotency_epoch {
            return Err("transaction retry epoch is outside durable retry window");
        }
        previous_transaction = Some(key);
        let committed = decode_committed_transaction(cursor)?;
        committed.validate_atomic_group_retry1213(transaction_id)?;
        committed_transactions.insert(key, committed);
    }

    let count = cursor.len()?;
    let mut semantic_modules = Vec::with_capacity(cursor.bounded_capacity(count));
    let mut previous = None;
    for _ in 0..count {
        let spec = decode_semantic_module_spec(cursor)?;
        let digest = spec.digest();
        if previous.is_some_and(|prior| prior >= digest) {
            return Err("semantic module digests are not strictly sorted and unique");
        }
        previous = Some(digest);
        semantic_modules.push(spec);
    }
    let next_revision_effect_id = cursor.u128()?;
    let (causal_coverage_root, revision_effects, revision_effect_frontiers) =
        decode_revision_effect_state(cursor)?;
    let external_freshness = decode_external_freshness(cursor)?;
    let checkpoint_realization = decode_checkpoint_realization(cursor)?;
    let physical_checkpoint = decode_physical_checkpoint188(cursor, observe)?;
    let causal_checkpoint416 =
        decode_causal_checkpoint416(cursor, physical_checkpoint.as_ref(), &materializations)?;
    if cursor.u16()? != CHECKPOINT_ADOPTIONS_TAG568 {
        return Err("missing canonical checkpoint adoption certificate tag");
    }
    let adoption_count = cursor.len()?;
    let mut checkpoint_adoptions568 = BTreeMap::new();
    let mut previous_remote = None;
    for _ in 0..adoption_count {
        let remote = RevisionEffectId(cursor.u128()?);
        if previous_remote.is_some_and(|prior| prior >= remote) {
            return Err("checkpoint adoption remote identities are not canonical");
        }
        previous_remote = Some(remote);
        let branch = crate::replication::ReplicationBranchId::new(cursor.u128()?);
        let local_effect = RevisionEffectId(cursor.u128()?);
        let target_revision = RevisionId::new(cursor.u64()?);
        if branch.raw() == 0
            || checkpoint_adoptions568
                .insert(
                    remote,
                    DurableCheckpointAdoption568 {
                        branch,
                        local_effect,
                        target_revision,
                    },
                )
                .is_some()
        {
            return Err("invalid or duplicate checkpoint adoption identity");
        }
    }
    let mut next_tag = if cursor.remaining() == 0 {
        None
    } else {
        Some(cursor.u16()?)
    };
    let semantic_compiler_policy = if next_tag == Some(SEMANTIC_COMPILER_POLICY_TAG) {
        if cursor.u16()? != SEMANTIC_COMPILER_POLICY_VERSION {
            return Err("unsupported durable semantic compiler descriptor version");
        }
        let policy = match cursor.u8()? {
            0 => crate::DurableSemanticCompilerPolicy::Legacy,
            1 => crate::DurableSemanticCompilerPolicy::ExactI64V1,
            _ => return Err("unsupported durable semantic compiler selection"),
        };
        next_tag = if cursor.remaining() == 0 {
            None
        } else {
            Some(cursor.u16()?)
        };
        policy
    } else {
        crate::DurableSemanticCompilerPolicy::Legacy
    };
    let historical_generation_capsule660 = if next_tag == Some(HISTORICAL_GENERATION_CAPSULE_TAG660)
    {
        if cursor.u16()? != HISTORICAL_GENERATION_CAPSULE_VERSION660 {
            return Err("unsupported historical generation capsule metadata version");
        }
        let len = read_byte_frame_len1030(cursor, MAX_HISTORICAL_GENERATION_CAPSULE660)?;
        let bytes = cursor.take_owned(len)?;
        next_tag = if cursor.remaining() == 0 {
            None
        } else {
            Some(cursor.u16()?)
        };
        Some(bytes)
    } else {
        None
    };
    let early_source687 = if next_tag == Some(EARLY_SOURCE_TAG687) {
        if cursor.u16()? != EARLY_SOURCE_VERSION1035 {
            return Err("unsupported early source archive version");
        }
        let archive = crate::history_frames1034::HistoryFrames1034::read(cursor)?;
        next_tag = if cursor.remaining() == 0 {
            None
        } else {
            Some(cursor.u16()?)
        };
        Some(archive)
    } else {
        None
    };
    let mut retired_retry_keys744 = crate::store::RetiredRetryKeysH0008::default();
    if next_tag == Some(RETIRED_RETRY_KEYS_TAG744) {
        if cursor.u16()? != RETIRED_RETRY_KEYS_VERSION744 {
            return Err("unsupported retired retry key version");
        }
        let count = cursor.len()?;
        if count == 0 {
            return Err("empty retired retry keys appendix is noncanonical");
        }
        let mut previous = None;
        for _ in 0..count {
            let key = DurableTransactionKey::new(
                IdempotencyEpoch::new(cursor.u64()?),
                ClientTransactionId::new(cursor.u128()?),
            );
            if previous.is_some_and(|prior| prior >= key)
                || key.epoch < minimum_retry_epoch
                || key.epoch > current_idempotency_epoch
                || committed_transactions.contains_key(&key)
            {
                return Err(
                    "retired retry keys must be ordered, disjoint and in retry epoch range",
                );
            }
            retired_retry_keys744.insert(key);
            previous = Some(key);
        }
        next_tag = if cursor.remaining() == 0 {
            None
        } else {
            Some(cursor.u16()?)
        };
    }
    let retained_portable_checkpoint817 = if next_tag == Some(RETAINED_PORTABLE_CHECKPOINT_TAG817) {
        if cursor.u16()? != RETAINED_PORTABLE_CHECKPOINT_VERSION817 {
            return Err("unsupported retained portable checkpoint metadata version");
        }
        let len = usize::try_from(cursor.u64()?)
            .map_err(|_| "retained portable checkpoint length is not representable")?;
        if len == 0 || len > MAX_HISTORICAL_GENERATION_CAPSULE660 {
            return Err("retained portable checkpoint metadata exceeds bound");
        }
        let bytes = cursor.take_owned(len)?;
        next_tag = if cursor.remaining() == 0 {
            None
        } else {
            Some(cursor.u16()?)
        };
        Some(bytes)
    } else {
        None
    };
    let fork_birth_parent845 = if next_tag == Some(FORK_BIRTH_PARENT_TAG845) {
        if cursor.u16()? != FORK_BIRTH_PARENT_VERSION845 {
            return Err("unsupported fork birth lineage version");
        }
        let cluster = crate::replication::ReplicationClusterId(
            cursor
                .take_owned(32)?
                .try_into()
                .map_err(|_| "fork parent cluster")?,
        );
        let fork_revision = RevisionId::new(cursor.u64()?);
        let causal_coverage_root = RevisionId::new(cursor.u64()?);
        let len = cursor.len()?;
        if len == 0 || len > 4096 {
            return Err("fork birth signed parent length invalid");
        }
        let signed_source =
            crate::replication::codec::decode_signed_peer_evidence(&cursor.take_owned(len)?)?;
        let parent = crate::replication::ForkBirthParent845 {
            cluster,
            signed_source,
            fork_revision,
            causal_coverage_root,
        };
        if !parent.structurally_valid() {
            return Err("fork birth parent is not canonical");
        }
        next_tag = if cursor.remaining() == 0 {
            None
        } else {
            Some(cursor.u16()?)
        };
        Some(parent)
    } else {
        None
    };
    let replay_cut_h0001 = if next_tag == Some(REPLAY_CUT_TAG_H0001) {
        if cursor.u16()? != REPLAY_CUT_VERSION_H0001 {
            return Err("unsupported replay cut version");
        }
        let proof = crate::ReplayCutAuthorityH0001::decode(cursor)?;
        next_tag = if cursor.remaining() == 0 {
            None
        } else {
            Some(cursor.u16()?)
        };
        Some(proof)
    } else {
        None
    };
    let mut carrier_history_pins_h0018 = crate::store::CarrierHistoryPinsH0018::default();
    if next_tag == Some(CARRIER_HISTORY_PINS_TAG_H0018) {
        if cursor.u16()? != CARRIER_HISTORY_PINS_VERSION_H0018 {
            return Err("unsupported Carrier history pin version");
        }
        let count = cursor.len()?;
        if count == 0 {
            return Err("empty Carrier history pin appendix");
        }
        let mut previous = None;
        for _ in 0..count {
            let reference = crate::HistoricalCarrierPinH0018::decode(cursor)?;
            let id = reference.id();
            if previous.is_some_and(|prior| prior >= id) {
                return Err("Carrier history references not canonical");
            }
            carrier_history_pins_h0018.insert(id, reference);
            previous = Some(id);
        }
        next_tag = if cursor.remaining() == 0 {
            None
        } else {
            Some(cursor.u16()?)
        };
    }
    if next_tag.is_some() {
        return Err("unsupported metadata appendix tag");
    }
    cursor.finish()?;
    let metadata = DurableStoreMetadata {
        replay_cut_h0001,
        historical_generation_capsule660,
        early_source687,
        retained_portable_checkpoint817,
        fork_birth_parent845,
        external_freshness,
        current_idempotency_epoch,
        minimum_retry_epoch,
        materializations,
        physical_artifacts,
        artifact_cores,
        migration_complements,
        historical_epoch_anchors,
        carrier_history_pins_h0018,
        committed_transactions,
        retired_retry_keys744,
        semantic_modules,
        next_revision_effect_id,
        causal_coverage_root,
        revision_effects,
        revision_effect_frontiers,
        checkpoint_realization,
        physical_checkpoint,
        causal_checkpoint416,
        checkpoint_adoptions568,
        semantic_compiler_policy,
    };
    if let Some(proof) = &metadata.replay_cut_h0001 {
        proof.verify_metadata(&metadata)?;
    }
    Ok(metadata)
}

// A byte image is not a collection of logical values. C188/C416 already use
// a u32 byte length on disk; keep that exact framing, but enforce the image
// budget separately from the logical element-count budget.
fn encode_checkpoint_image1030(out: &mut impl BinarySink, bytes: &[u8]) -> Result<(), CodecError> {
    if bytes.len() > MAX_CANONICAL_PAYLOAD_LEN {
        return Err(CodecError::CollectionTooLarge);
    }
    out.extend_from_slice(
        &u32::try_from(bytes.len())
            .map_err(|_| CodecError::LengthOverflow)?
            .to_le_bytes(),
    );
    out.physical_frame1031(bytes);
    Ok(())
}

fn decode_checkpoint_image1030(cursor: &mut impl BinarySource) -> Result<Vec<u8>, &'static str> {
    let len = read_byte_frame_len1030(cursor, MAX_CANONICAL_PAYLOAD_LEN)?;
    cursor.take_owned(len)
}

fn encode_physical_checkpoint188(
    out: &mut impl BinarySink,
    image: Option<&DurablePhysicalCheckpointImage>,
) -> Result<(), CodecError> {
    out.extend_from_slice(&PHYSICAL_CHECKPOINT_TAG188.to_le_bytes());
    let Some(image) = image else {
        out.push(0);
        return Ok(());
    };
    image.validate().map_err(|_| CodecError::LengthOverflow)?;
    if image.relations.len() > MAX_PHYSICAL_CHECKPOINT_RELATIONS188 {
        return Err(CodecError::CollectionTooLarge);
    }
    out.push(1);
    push_u64(out, image.revision.raw());
    push_u64(out, image.schema_revision.raw());
    push_len(out, image.relations.len())?;
    for relation in &image.relations {
        push_u128(out, relation.relation.raw());
        push_u64(out, relation.next_occurrence_slot);
        if relation.bytes.len() > MAX_CANONICAL_PAYLOAD_LEN {
            return Err(CodecError::CollectionTooLarge);
        }
        out.extend_from_slice(
            &u32::try_from(relation.bytes.len())
                .map_err(|_| CodecError::LengthOverflow)?
                .to_le_bytes(),
        );
        out.physical_image1032(&relation.bytes)?;
    }
    Ok(())
}

fn decode_physical_checkpoint188(
    cursor: &mut impl BinarySource,
    observe: &mut impl FnMut(u64, &crate::PhysicalImageBytes1032) -> Result<(), &'static str>,
) -> Result<Option<DurablePhysicalCheckpointImage>, &'static str> {
    if cursor.u16()? != PHYSICAL_CHECKPOINT_TAG188 {
        return Err("unsupported mandatory physical checkpoint metadata tag");
    }
    match cursor.u8()? {
        0 => Ok(None),
        1 => {
            let revision = RevisionId::new(cursor.u64()?);
            let schema_revision = kernel_types::SchemaRevisionId::new(cursor.u64()?);
            let count = cursor.len()?;
            if count > MAX_PHYSICAL_CHECKPOINT_RELATIONS188 {
                return Err("physical checkpoint relation count exceeds bound");
            }
            let mut relations = Vec::with_capacity(cursor.bounded_capacity(count));
            for _ in 0..count {
                let relation = kernel_types::SemanticId::new(cursor.u128()?);
                let next_occurrence_slot = cursor.u64()?;
                let len = read_byte_frame_len1030(cursor, MAX_CANONICAL_PAYLOAD_LEN)?;
                let remaining = cursor.remaining();
                let bytes = crate::PhysicalImageBytes1032::decode_frame(cursor, len)?;
                observe(remaining, &bytes)?;
                relations.push(DurablePhysicalRelationImage {
                    relation,
                    next_occurrence_slot,
                    bytes,
                });
            }
            let image = DurablePhysicalCheckpointImage {
                revision,
                schema_revision,
                relations,
            };
            image.validate()?;
            Ok(Some(image))
        }
        _ => Err("invalid physical checkpoint presence tag"),
    }
}

fn encode_causal_checkpoint416(
    out: &mut impl BinarySink,
    metadata: &DurableStoreMetadata,
) -> Result<(), CodecError> {
    out.extend_from_slice(&CAUSAL_CHECKPOINT_TAG416.to_le_bytes());
    let Some(bundle) = &metadata.causal_checkpoint416 else {
        out.push(0);
        return Ok(());
    };
    let physical = metadata
        .physical_checkpoint
        .as_ref()
        .ok_or(CodecError::CollectionTooLarge)?;
    bundle
        .validate416(physical, &metadata.materializations)
        .map_err(|_| CodecError::CollectionTooLarge)?;
    out.push(1);
    push_u64(out, bundle.revision.raw());
    push_u64(out, bundle.schema_revision.raw());
    out.extend_from_slice(&bundle.physical_digest);
    push_len(out, bundle.images.len())?;
    for image in &bundle.images {
        push_u128(out, image.materialization.raw());
        encode_checkpoint_image1030(out, &image.bytes)?;
    }
    Ok(())
}

fn decode_causal_checkpoint416(
    cursor: &mut impl BinarySource,
    physical: Option<&DurablePhysicalCheckpointImage>,
    specs: &[DurableMaterializationSpec],
) -> Result<Option<DurableCausalCheckpoint416>, &'static str> {
    if cursor.u16()? != CAUSAL_CHECKPOINT_TAG416 {
        return Err("unsupported mandatory causal checkpoint metadata tag");
    }
    match cursor.u8()? {
        0 => Ok(None),
        1 => {
            let revision = RevisionId::new(cursor.u64()?);
            let schema_revision = SchemaRevisionId::new(cursor.u64()?);
            let digest: [u8; 32] = cursor
                .take_owned(32)?
                .try_into()
                .map_err(|_| "invalid causal checkpoint digest")?;
            let count = cursor.len()?;
            if count > 100_000 {
                return Err("causal checkpoint materialization count exceeds bound");
            }
            let mut images = Vec::with_capacity(cursor.bounded_capacity(count));
            for _ in 0..count {
                let materialization = kernel_types::MaterializationId::new(cursor.u128()?);
                images.push(DurableCausalOutputImage416 {
                    materialization,
                    bytes: decode_checkpoint_image1030(cursor)?,
                });
            }
            let bundle = DurableCausalCheckpoint416 {
                revision,
                schema_revision,
                physical_digest: digest,
                images,
            };
            let physical = physical.ok_or("causal checkpoint missing physical authority")?;
            bundle.validate416(physical, specs)?;
            Ok(Some(bundle))
        }
        _ => Err("invalid causal checkpoint presence tag"),
    }
}

fn encode_checkpoint_realization(
    out: &mut impl crate::binary_codec::BinarySink,
    binding: Option<DurableCheckpointRealizationBinding>,
) {
    let Some(binding) = binding else {
        out.push(0);
        return;
    };
    out.push(1);
    push_u64(out, binding.revision.raw());
    push_u64(out, binding.encoded_len);
    out.extend_from_slice(&binding.crc32c.to_le_bytes());
}

fn decode_checkpoint_realization(
    cursor: &mut impl BinarySource,
) -> Result<Option<DurableCheckpointRealizationBinding>, &'static str> {
    match cursor.u8()? {
        0 => Ok(None),
        1 => Ok(Some(DurableCheckpointRealizationBinding {
            revision: RevisionId::new(cursor.u64()?),
            encoded_len: cursor.u64()?,
            crc32c: cursor.u32()?,
        })),
        _ => Err("invalid checkpoint realization binding tag"),
    }
}

fn encode_external_freshness(
    out: &mut impl crate::binary_codec::BinarySink,
    binding: Option<DurableExternalFreshnessBinding>,
) {
    let Some(binding) = binding else {
        out.push(0);
        return;
    };
    out.push(2);
    out.extend_from_slice(&binding.store_id);
    out.extend_from_slice(&binding.birth_nonce_h0014);
    if let Some(digest) = binding.previous_generation_digest {
        out.push(1);
        out.extend_from_slice(&digest.0);
    } else {
        out.push(0);
        out.extend_from_slice(&[0; 32]);
    }
    push_u64(out, binding.trust_root_epoch);
    push_u64(out, binding.deployment_policy_epoch);
}

fn decode_external_freshness(
    cursor: &mut impl BinarySource,
) -> Result<Option<DurableExternalFreshnessBinding>, &'static str> {
    match cursor.u8()? {
        0 => return Ok(None),
        2 => {}
        _ => return Err("unsupported external freshness binding version"),
    }
    let mut store_id = [0_u8; 32];
    store_id.copy_from_slice(&cursor.take_owned(32)?);
    let birth_nonce_h0014: [u8; 32] = cursor
        .take_owned(32)?
        .try_into()
        .map_err(|_| "invalid external freshness birth nonce")?;
    if birth_nonce_h0014 == [0; 32] {
        return Err("zero external freshness birth nonce");
    }
    let previous_generation_digest = if cursor.u8()? == 0 {
        let zero = cursor.take_owned(32)?;
        if zero.iter().any(|byte| *byte != 0) {
            return Err("external freshness none digest is nonzero");
        }
        None
    } else {
        let mut digest = [0_u8; 32];
        digest.copy_from_slice(&cursor.take_owned(32)?);
        Some(kernel_auth::AuthorityDigest(digest))
    };
    Ok(Some(DurableExternalFreshnessBinding {
        store_id,
        birth_nonce_h0014,
        previous_generation_digest,
        trust_root_epoch: cursor.u64()?,
        deployment_policy_epoch: cursor.u64()?,
    }))
}

fn encode_revision_effect_state(
    out: &mut impl crate::binary_codec::BinarySink,
    causal_coverage_root: Option<RevisionId>,
    effects: &crate::store::CausalEffectsH0007,
    frontiers: &crate::store::CausalFrontiersH0007,
) -> Result<(), CodecError> {
    match causal_coverage_root {
        Some(root) => {
            out.push(1);
            push_u64(out, root.raw());
        }
        None => out.push(0),
    }
    push_len(out, effects.len())?;
    for (&id, effect) in effects {
        effect
            .validate_identity()
            .map_err(|_| CodecError::CollectionTooLarge)?;
        if id != effect.id {
            return Err(CodecError::CollectionTooLarge);
        }
        push_u128(out, id.0);
        push_len(out, effect.prerequisites.len())?;
        for prerequisite in &effect.prerequisites {
            push_u128(out, prerequisite.0);
        }
        push_u64(out, effect.transaction_epoch.raw());
        push_u128(out, effect.transaction_id.raw());
        encode_transaction_intent(out, &effect.intent)?;
        super::encode_revision_change(out, &effect.change)?;
        push_u64(out, effect.source_revision.raw());
        push_u64(out, effect.target_revision.raw());
        crate::native_causal_codec::encode_atomic_group1213(out, effect.atomic_group1213);
    }
    push_len(out, frontiers.len())?;
    for (&revision, frontier) in frontiers {
        push_u64(out, revision.raw());
        push_len(out, frontier.len())?;
        for effect in frontier {
            push_u128(out, effect.0);
        }
    }
    Ok(())
}

fn decode_revision_effect_state(
    cursor: &mut impl BinarySource,
) -> Result<DecodedRevisionEffectState, &'static str> {
    let _phase = cfmd_allocator::AllocationPhase::start("cont1075_decode_revision_effect_state");
    let causal_coverage_root = match cursor.u8()? {
        0 => None,
        1 => Some(RevisionId::new(cursor.u64()?)),
        _ => return Err("invalid causal coverage root tag"),
    };
    let effect_count = cursor.len()?;
    let mut effects = crate::store::CausalEffectsH0007::default();
    let mut previous_effect = None;
    for _ in 0..effect_count {
        let id = RevisionEffectId(cursor.u128()?);
        if previous_effect.is_some_and(|previous| previous >= id) {
            return Err("revision effect ids are not strictly sorted and unique");
        }
        previous_effect = Some(id);
        let prerequisite_count = cursor.len()?;
        let mut prerequisites = BTreeSet::new();
        let mut previous_prerequisite = None;
        for _ in 0..prerequisite_count {
            let prerequisite = RevisionEffectId(cursor.u128()?);
            if previous_prerequisite.is_some_and(|previous| previous >= prerequisite) {
                return Err("revision effect prerequisites are not strictly sorted and unique");
            }
            previous_prerequisite = Some(prerequisite);
            prerequisites.insert(prerequisite);
        }
        let transaction_epoch = IdempotencyEpoch::new(cursor.u64()?);
        let transaction_id = ClientTransactionId::new(cursor.u128()?);
        let intent = decode_transaction_intent(cursor)?;
        let change = super::decode_revision_change(cursor)?;
        let source_revision = RevisionId::new(cursor.u64()?);
        let target_revision = RevisionId::new(cursor.u64()?);
        let atomic_group1213 = crate::native_causal_codec::decode_atomic_group1213(cursor)?;
        let effect = DurableRevisionEffectRecord {
            atomic_group1213,
            id,
            prerequisites,
            transaction_epoch,
            transaction_id,
            intent,
            change,
            source_revision,
            target_revision,
        };
        effect.validate_identity()?;
        effects.insert(id, std::sync::Arc::new(effect));
    }
    let frontier_count = cursor.len()?;
    let mut frontiers = crate::store::CausalFrontiersH0007::default();
    let mut previous_revision = None;
    for _ in 0..frontier_count {
        let revision = RevisionId::new(cursor.u64()?);
        if previous_revision.is_some_and(|previous| previous >= revision) {
            return Err("revision effect frontier revisions are not strictly sorted and unique");
        }
        previous_revision = Some(revision);
        let effect_count = cursor.len()?;
        let mut frontier = BTreeSet::new();
        let mut previous_effect = None;
        for _ in 0..effect_count {
            let effect = RevisionEffectId(cursor.u128()?);
            if previous_effect.is_some_and(|previous| previous >= effect) {
                return Err("revision frontier effect ids are not strictly sorted and unique");
            }
            previous_effect = Some(effect);
            frontier.insert(effect);
        }
        frontiers.insert(revision, frontier);
    }
    Ok((causal_coverage_root, effects, frontiers))
}
