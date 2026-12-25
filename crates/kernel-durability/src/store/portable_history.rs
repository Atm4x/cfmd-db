use crate::history_frames1034::HistoryBuffer;
use cfmd_allocator::HistoryAllocation;
use std::collections::{BTreeMap, BTreeSet};

use kernel_change::RevisionEffectId;
use kernel_revision::Revision;
use kernel_types::{ClientTransactionId, RevisionId};

use crate::binary_codec::{
    Cursor, MAX_CANONICAL_PAYLOAD_LEN, crc32c, push_byte_frame1030, push_len, push_u32, push_u64,
    push_u128, read_byte_frame_len1030,
};
use crate::checkpoint;
use crate::descriptor::DurableRevisionDescriptor;
use crate::domain::{DurableTransactionIntent, DurableTransactionKey, IdempotencyEpoch};
use crate::metadata;
use crate::runtime::{
    CommittedRevision, DurabilityError, RecoveredAuthorityState, RecoveryScan, TailStatus,
};
use crate::wal_payload::{decode_prepare_payload, encode_prepare_payload};

use super::DurableRevisionStore;
use super::recovery::{HistoricalEpochMaterial, rebuild_semantic_registry};

const PORTABLE_HISTORY_TAG: u32 = 0x4350_4832; // CPH2, pre-release only.

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct PortableHistoricalEpochClosure {
    pub effect_id: RevisionEffectId,
    pub generation: u64,
    pub metadata: metadata::DurableStoreMetadata,
    pub checkpoint: Revision,
    pub recovery_scan: RecoveryScan,
}

impl PortableHistoricalEpochClosure {
    pub(super) fn from_material(
        effect_id: RevisionEffectId,
        material: &HistoricalEpochMaterial,
    ) -> Self {
        Self {
            effect_id,
            generation: material.generation(),
            metadata: material.metadata().clone(),
            checkpoint: material.checkpoint().clone(),
            recovery_scan: material.recovery_scan().clone(),
        }
    }

    pub(super) fn material(&self) -> Result<HistoricalEpochMaterial, DurabilityError> {
        let registry = rebuild_semantic_registry(&self.metadata)?;
        Ok(HistoricalEpochMaterial::portable(
            self.generation,
            self.checkpoint.clone(),
            self.recovery_scan.clone(),
            registry,
            self.metadata.clone(),
        ))
    }

    pub(super) fn into_material(self) -> Result<HistoricalEpochMaterial, DurabilityError> {
        let registry = rebuild_semantic_registry(&self.metadata)?;
        Ok(HistoricalEpochMaterial::portable(
            self.generation,
            self.checkpoint,
            self.recovery_scan,
            registry,
            self.metadata,
        ))
    }

    pub(super) fn encode(&self) -> Result<Vec<u8>, DurabilityError> {
        let metadata = metadata::encode(&self.metadata)?;
        let checkpoint = checkpoint::encode_revision(&self.checkpoint)?;
        let mut out = Vec::new();
        push_u32(&mut out, PORTABLE_HISTORY_TAG);
        push_u128(&mut out, self.effect_id.0);
        push_u64(&mut out, self.generation);
        push_bytes(&mut out, &metadata)?;
        push_bytes(&mut out, &checkpoint)?;
        encode_scan(&mut out, &self.recovery_scan)?;
        Ok(out)
    }

    pub(super) fn decode(bytes: &[u8]) -> Result<Self, DurabilityError> {
        let mut cursor = Cursor::new(bytes);
        if cursor.u32().map_err(codec_corruption)? != PORTABLE_HISTORY_TAG {
            return Err(corruption("unsupported portable historical closure format"));
        }
        let effect_id = RevisionEffectId(cursor.u128().map_err(codec_corruption)?);
        let generation = cursor.u64().map_err(codec_corruption)?;
        let metadata_bytes = take_bytes(&mut cursor)?;
        let metadata = metadata::decode(metadata_bytes).map_err(codec_corruption)?;
        let registry = rebuild_semantic_registry(&metadata)?;
        let checkpoint_bytes = take_bytes(&mut cursor)?;
        let checkpoint = checkpoint::decode_revision(checkpoint_bytes, &registry)?;
        let recovery_scan = decode_scan(&mut cursor)?;
        cursor.finish().map_err(codec_corruption)?;
        Ok(Self {
            effect_id,
            generation,
            metadata,
            checkpoint,
            recovery_scan,
        })
    }
}

/// The retained CPH1 is evidence inside the same manifest-CRC-bound metadata,
/// not a second publisher or an independently trusted initial source.
pub(super) fn certify_persisted_original_relation_cph1_817(
    metadata: &metadata::DurableStoreMetadata,
    checkpoint_id: RevisionId,
    scan: &RecoveryScan,
) -> Result<(), DurabilityError> {
    let Some(bytes) = metadata.retained_portable_checkpoint817.as_deref() else {
        return Ok(());
    };
    let invalid = || DurabilityError::Corruption {
        offset: 0,
        reason: "retained portable checkpoint contradicts published generation",
    };
    let source = PortableHistoricalEpochClosure::decode(bytes)?;
    if source.encode()?.as_slice() != bytes
        || source.effect_id != RevisionEffectId(0)
        || source.checkpoint.id() != checkpoint_id
        || source.recovery_scan.base_revision() != checkpoint_id
        || source.recovery_scan.durable_revision() > scan.durable_revision()
        || source.recovery_scan.tail_status() != &TailStatus::Clean
        || !source.recovery_scan.unresolved_prepares().is_empty()
        || source.metadata.retained_portable_checkpoint817.is_some()
        || source.metadata.early_source687.is_some()
        || source.metadata.historical_generation_capsule660.is_some()
        || metadata.early_source687.is_some()
        || metadata.historical_generation_capsule660.is_some()
        || source.metadata.physical_checkpoint != metadata.physical_checkpoint
        || source.metadata.causal_coverage_root != Some(checkpoint_id)
        || metadata.causal_coverage_root != Some(checkpoint_id)
        || source.metadata.committed_transactions != metadata.committed_transactions
        || source.metadata.retired_retry_keys744 != metadata.retired_retry_keys744
        || source.metadata.revision_effects != metadata.revision_effects
        || source.metadata.revision_effect_frontiers != metadata.revision_effect_frontiers
        || source
            .recovery_scan
            .committed_transactions()
            .iter()
            .any(|(key, value)| scan.committed_transactions().get(key) != Some(value))
        || source.recovery_scan.committed().len() > scan.committed().len()
        || source
            .recovery_scan
            .committed()
            .iter()
            .zip(scan.committed())
            .any(|(a, b)| a.descriptor != b.descriptor)
    {
        return Err(invalid());
    }
    Ok(())
}

/// A decoded CPH1 candidate with the exact checkpoint frame from its input.
/// This is not trusted issuance; the caller must independently admit Physical/B1,
/// Carrier births, semantic coordinates and the original WAL receipts.
#[derive(Debug)]
pub struct PortableCheckpointCandidate796 {
    material: HistoricalEpochMaterial,
    checkpoint_frame: Vec<u8>,
}

impl PortableCheckpointCandidate796 {
    pub fn material(&self) -> &HistoricalEpochMaterial {
        &self.material
    }
    pub fn checkpoint_frame(&self) -> &[u8] {
        &self.checkpoint_frame
    }
}

/// Exports a canonical CPH1 *candidate*, never a signed first-issuer record.
/// The source of authority still belongs to the original durability store.
pub fn encode_portable_checkpoint_candidate796(
    material: &HistoricalEpochMaterial,
    effect_id: RevisionEffectId,
) -> Result<Vec<u8>, DurabilityError> {
    PortableHistoricalEpochClosure::from_material(effect_id, material).encode()
}

/// Parses the original submitted CPH1 bytes and retains its exact checkpoint
/// frame. No re-encoding is substituted for the later source-native admission.
pub fn decode_portable_checkpoint_candidate796(
    bytes: &[u8],
) -> Result<PortableCheckpointCandidate796, DurabilityError> {
    let source = PortableHistoricalEpochClosure::decode(bytes)?;
    if source.encode()?.as_slice() != bytes
        || source.recovery_scan.base_revision() != source.checkpoint.id()
        || source.recovery_scan.tail_status() != &TailStatus::Clean
        || !source.recovery_scan.unresolved_prepares().is_empty()
        || source
            .metadata
            .physical_checkpoint
            .as_ref()
            .is_none_or(|physical| {
                physical.revision != source.checkpoint.id()
                    || physical.schema_revision
                        != source.checkpoint.semantic_context().schema.revision
                    || physical.validate().is_err()
            })
    {
        return Err(corruption(
            "portable CPH1 has no canonical native checkpoint source",
        ));
    }
    let mut cursor = Cursor::new(bytes);
    let _ = cursor.u32().map_err(codec_corruption)?;
    let _ = cursor.u128().map_err(codec_corruption)?;
    let _ = cursor.u64().map_err(codec_corruption)?;
    let _ = take_bytes(&mut cursor)?;
    let checkpoint_frame = take_bytes(&mut cursor)?.to_vec();
    if checkpoint::decode_revision(
        &checkpoint_frame,
        &rebuild_semantic_registry(&source.metadata)?,
    )? != source.checkpoint
    {
        return Err(corruption(
            "portable CPH1 checkpoint frame conflicts with decoded source",
        ));
    }
    Ok(PortableCheckpointCandidate796 {
        material: source.material()?,
        checkpoint_frame,
    })
}

fn push_bytes(
    out: &mut impl crate::binary_codec::BinarySink,
    bytes: &[u8],
) -> Result<(), DurabilityError> {
    push_byte_frame1030(out, bytes, MAX_CANONICAL_PAYLOAD_LEN)?;
    Ok(())
}

fn take_bytes<'a>(cursor: &mut Cursor<'a>) -> Result<&'a [u8], DurabilityError> {
    take_history_frame1030(cursor, MAX_CANONICAL_PAYLOAD_LEN)
}

fn take_history_frame1030<'a>(
    cursor: &mut Cursor<'a>,
    max_bytes: usize,
) -> Result<&'a [u8], DurabilityError> {
    let len = read_byte_frame_len1030(cursor, max_bytes).map_err(codec_corruption)?;
    cursor.take(len).map_err(codec_corruption)
}

fn encode_scan(
    out: &mut impl crate::binary_codec::BinarySink,
    scan: &RecoveryScan,
) -> Result<(), DurabilityError> {
    push_u64(out, scan.base_revision().raw());
    push_u64(out, scan.next_lsn());
    push_len(out, scan.committed().len())?;
    let mut scratch = HistoryBuffer::new_in(HistoryAllocation);
    for committed in scan.committed() {
        push_u64(out, committed.descriptor.target_revision.raw());
        crate::wal_payload::encode_prepare_payload_into1036(&committed.descriptor, &mut scratch)?;
        push_bytes(out, &scratch)?;
        push_u64(out, committed.prepare_lsn);
        out.extend_from_slice(&committed.prepare_payload_crc32c.to_le_bytes());
        push_u64(out, committed.commit_lsn);
    }
    push_len(out, scan.committed_transactions().len())?;
    for (key, committed) in scan.committed_transactions() {
        push_u64(out, key.epoch.raw());
        push_u128(out, key.transaction_id.raw());
        scratch.clear();
        committed
            .validate_atomic_group_retry1213(key.transaction_id)
            .map_err(codec_corruption)?;
        metadata::encode_committed_transaction(&mut scratch, committed)?;
        push_bytes(out, &scratch)?;
    }
    push_len(out, scan.unresolved_prepares().len())?;
    for (lsn, descriptor, crc) in scan.unresolved_prepares() {
        push_u64(out, *lsn);
        out.extend_from_slice(&crc.to_le_bytes());
        push_u64(out, descriptor.target_revision.raw());
        crate::wal_payload::encode_prepare_payload_into1036(descriptor, &mut scratch)?;
        push_bytes(out, &scratch)?;
    }
    push_len(out, scan.replication_authority_frames().len())?;
    for frame in scan.replication_authority_frames() {
        push_bytes(out, frame)?;
    }
    Ok(())
}

fn decode_scan(cursor: &mut Cursor<'_>) -> Result<RecoveryScan, DurabilityError> {
    let base_revision = RevisionId::new(cursor.u64().map_err(codec_corruption)?);
    let next_lsn = cursor.u64().map_err(codec_corruption)?;
    let committed_len = cursor.len().map_err(codec_corruption)?;
    let mut committed = Vec::with_capacity(cursor.bounded_capacity(committed_len));
    for _ in 0..committed_len {
        let target = RevisionId::new(cursor.u64().map_err(codec_corruption)?);
        let descriptor_bytes = take_bytes(cursor)?;
        let descriptor =
            decode_prepare_payload(target, descriptor_bytes).map_err(codec_corruption)?;
        let prepare_lsn = cursor.u64().map_err(codec_corruption)?;
        let prepare_payload_crc32c = cursor.u32().map_err(codec_corruption)?;
        let commit_lsn = cursor.u64().map_err(codec_corruption)?;
        committed.push(CommittedRevision {
            descriptor: std::sync::Arc::new(descriptor),
            prepare_lsn,
            prepare_payload_crc32c,
            commit_lsn,
        });
    }
    let tx_len = cursor.len().map_err(codec_corruption)?;
    let mut committed_transactions = BTreeMap::new();
    for _ in 0..tx_len {
        let epoch = IdempotencyEpoch::new(cursor.u64().map_err(codec_corruption)?);
        let transaction_id = ClientTransactionId::new(cursor.u128().map_err(codec_corruption)?);
        let bytes = take_bytes(cursor)?;
        let mut tx_cursor = Cursor::new(bytes);
        let committed_tx =
            metadata::decode_committed_transaction(&mut tx_cursor).map_err(codec_corruption)?;
        committed_tx
            .validate_atomic_group_retry1213(transaction_id)
            .map_err(codec_corruption)?;
        tx_cursor.finish().map_err(codec_corruption)?;
        committed_transactions.insert(
            DurableTransactionKey::new(epoch, transaction_id),
            committed_tx,
        );
    }
    let unresolved_len = cursor.len().map_err(codec_corruption)?;
    let mut unresolved_prepares = Vec::with_capacity(cursor.bounded_capacity(unresolved_len));
    for _ in 0..unresolved_len {
        let lsn = cursor.u64().map_err(codec_corruption)?;
        let crc = cursor.u32().map_err(codec_corruption)?;
        let target = RevisionId::new(cursor.u64().map_err(codec_corruption)?);
        let bytes = take_bytes(cursor)?;
        let descriptor = decode_prepare_payload(target, bytes).map_err(codec_corruption)?;
        unresolved_prepares.push((lsn, descriptor, crc));
    }
    let replication_len = cursor.len().map_err(codec_corruption)?;
    let mut replication_authority_frames =
        Vec::with_capacity(cursor.bounded_capacity(replication_len));
    for _ in 0..replication_len {
        replication_authority_frames.push(take_bytes(cursor)?.to_vec());
    }
    Ok(RecoveryScan::recovered(
        base_revision,
        committed,
        0,
        next_lsn,
        TailStatus::Clean,
        RecoveredAuthorityState {
            committed_transactions,
            unresolved_prepares,
            replication_authority_frames,
        },
    ))
}

fn codec_corruption(reason: &'static str) -> DurabilityError {
    DurabilityError::Corruption { offset: 0, reason }
}

fn corruption(reason: &'static str) -> DurabilityError {
    DurabilityError::Corruption { offset: 0, reason }
}

pub(super) fn same_portable_scan_semantics659(a: &RecoveryScan, b: &RecoveryScan) -> bool {
    a.base_revision() == b.base_revision()
        && a.committed() == b.committed()
        && a.next_lsn() == b.next_lsn()
        && a.tail_status() == &TailStatus::Clean
        && b.tail_status() == &TailStatus::Clean
        && a.committed_transactions() == b.committed_transactions()
        && a.unresolved_prepares() == b.unresolved_prepares()
        && a.replication_authority_frames() == b.replication_authority_frames()
}

const GENERATION_CAPSULE_TAG660: u32 = 0x4748_4731; // GHG1
const GENERATION_CAPSULE_LIMIT660: usize = 256 * 1024 * 1024;

/// One canonical historical source per physical generation. Every effect keeps
/// its own exact causal identity, while equivalent CPH1 scans are stored once.
/// The representation is independent of the active checkpoint publication.
fn encode_generation_capsule660(
    closures: &BTreeMap<RevisionEffectId, Vec<u8>>,
) -> Result<Vec<u8>, DurabilityError> {
    let mut generations = BTreeMap::<u64, PortableHistoricalEpochClosure>::new();
    let mut effect_generations = BTreeMap::new();
    for (&effect_id, bytes) in closures {
        let closure = PortableHistoricalEpochClosure::decode(bytes)?;
        if closure.effect_id != effect_id
            || closure.encode()? != *bytes
            || closure.recovery_scan.tail_status() != &TailStatus::Clean
        {
            return Err(corruption(
                "historical capsule contains a noncanonical source closure",
            ));
        }
        if let Some(representative) = generations.get(&closure.generation) {
            let mut normalized = representative.clone();
            normalized.effect_id = effect_id;
            if normalized.encode()? != *bytes {
                return Err(corruption(
                    "historical generation has divergent source authority",
                ));
            }
        } else {
            generations.insert(closure.generation, closure.clone());
        }
        effect_generations.insert(effect_id, closure.generation);
    }
    let mut encoded = Vec::new();
    push_u32(&mut encoded, GENERATION_CAPSULE_TAG660);
    push_len(&mut encoded, generations.len())?;
    for (&generation, representative) in &generations {
        push_u64(&mut encoded, generation);
        push_byte_frame1030(
            &mut encoded,
            &representative.encode()?,
            GENERATION_CAPSULE_LIMIT660,
        )?;
    }
    push_len(&mut encoded, effect_generations.len())?;
    for (effect_id, generation) in effect_generations {
        push_u128(&mut encoded, effect_id.0);
        push_u64(&mut encoded, generation);
    }
    if encoded
        .len()
        .checked_add(4)
        .is_none_or(|len| len > GENERATION_CAPSULE_LIMIT660)
    {
        return Err(corruption(
            "historical generation capsule exceeds bounded size",
        ));
    }
    let crc = crc32c(&encoded);
    push_u32(&mut encoded, crc);
    Ok(encoded)
}

pub(super) fn decode_generation_capsule660(
    bytes: &[u8],
) -> Result<BTreeMap<RevisionEffectId, Vec<u8>>, DurabilityError> {
    if bytes.len() < 8 || bytes.len() > GENERATION_CAPSULE_LIMIT660 {
        return Err(corruption("historical generation capsule has invalid size"));
    }
    let payload_len = bytes.len() - 4;
    if crc32c(&bytes[..payload_len])
        != u32::from_le_bytes(
            bytes[payload_len..]
                .try_into()
                .map_err(|_| corruption("invalid capsule checksum"))?,
        )
    {
        return Err(corruption(
            "historical generation capsule checksum mismatch",
        ));
    }
    let mut cursor = Cursor::new(&bytes[..payload_len]);
    if cursor.u32().map_err(codec_corruption)? != GENERATION_CAPSULE_TAG660 {
        return Err(corruption(
            "unsupported historical generation capsule format",
        ));
    }
    let group_count = cursor.len().map_err(codec_corruption)?;
    let mut generations = BTreeMap::new();
    for _ in 0..group_count {
        let generation = cursor.u64().map_err(codec_corruption)?;
        let closure_bytes = take_history_frame1030(&mut cursor, GENERATION_CAPSULE_LIMIT660)?;
        let closure = PortableHistoricalEpochClosure::decode(closure_bytes)?;
        if closure.generation != generation
            || closure.encode()? != closure_bytes
            || closure.recovery_scan.tail_status() != &TailStatus::Clean
            || generations.insert(generation, closure).is_some()
        {
            return Err(corruption("noncanonical historical generation source"));
        }
    }
    let count = cursor.len().map_err(codec_corruption)?;
    let mut expanded = BTreeMap::new();
    let mut first_effects = BTreeMap::new();
    let mut previous = None;
    for _ in 0..count {
        let effect_id = RevisionEffectId(cursor.u128().map_err(codec_corruption)?);
        let generation = cursor.u64().map_err(codec_corruption)?;
        if previous.is_some_and(|last| effect_id <= last) {
            return Err(corruption("noncanonical historical effect ordering"));
        }
        previous = Some(effect_id);
        let mut closure = generations
            .get(&generation)
            .ok_or(corruption(
                "historical effect references an absent generation",
            ))?
            .clone();
        first_effects.entry(generation).or_insert(effect_id);
        closure.effect_id = effect_id;
        expanded.insert(effect_id, closure.encode()?);
    }
    cursor.finish().map_err(codec_corruption)?;
    if first_effects.len() != generations.len()
        || generations
            .iter()
            .any(|(generation, closure)| first_effects.get(generation) != Some(&closure.effect_id))
        || encode_generation_capsule660(&expanded)? != bytes
    {
        return Err(corruption("historical generation capsule is not canonical"));
    }
    Ok(expanded)
}

/// Native in-memory portable history owns each encoded capsule once. A
/// detached read pins one immutable capsule, not a deep copy under the turn.
#[derive(Debug, Default, Clone)]
pub(super) struct PortableHistoryOwners1296(
    kernel_persistent::PersistentOrdMap<RevisionEffectId, std::sync::Arc<Vec<u8>>>,
);
impl PortableHistoryOwners1296 {
    pub(super) fn get(&self, id: &RevisionEffectId) -> Option<&Vec<u8>> {
        self.0.get(id).map(std::sync::Arc::as_ref)
    }
    pub(super) fn pin1296(&self, id: &RevisionEffectId) -> Option<std::sync::Arc<Vec<u8>>> {
        self.0.get(id).cloned()
    }
    pub(super) fn insert(
        &mut self,
        id: RevisionEffectId,
        bytes: impl Into<std::sync::Arc<Vec<u8>>>,
    ) {
        self.0.insert(id, bytes.into());
    }
    pub(super) fn remove(&mut self, id: &RevisionEffectId) -> Option<std::sync::Arc<Vec<u8>>> {
        self.0.remove(id)
    }
    pub(super) fn contains_key(&self, id: &RevisionEffectId) -> bool {
        self.0.contains_key(id)
    }
    pub(super) fn len(&self) -> usize {
        self.0.len()
    }
    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub(super) fn clear(&mut self) {
        *self = Self::default();
    }
    pub(super) fn keys(&self) -> impl Iterator<Item = &RevisionEffectId> {
        self.0.keys()
    }
    pub(super) fn iter(&self) -> impl Iterator<Item = (&RevisionEffectId, &Vec<u8>)> {
        self.0.iter().map(|(id, bytes)| (id, bytes.as_ref()))
    }
}
impl From<BTreeMap<RevisionEffectId, Vec<u8>>> for PortableHistoryOwners1296 {
    fn from(owned: BTreeMap<RevisionEffectId, Vec<u8>>) -> Self {
        Self(
            owned
                .into_iter()
                .map(|(id, bytes)| (id, std::sync::Arc::new(bytes)))
                .collect(),
        )
    }
}
impl PartialEq for PortableHistoryOwners1296 {
    fn eq(&self, right: &Self) -> bool {
        self.0.shares_root_with(&right.0) || self.iter().eq(right.iter())
    }
}
impl PartialEq<PortableHistoryOwners1296> for BTreeMap<RevisionEffectId, Vec<u8>> {
    fn eq(&self, right: &PortableHistoryOwners1296) -> bool {
        self.iter().eq(right.iter())
    }
}

/// One checked canonical generation capsule for one live immutable store
/// proof execution. Header/byte validation and source reissue do not repeat
/// once per Query, RowLocal or exact archived-source projection.
pub(super) struct CheckedHistoricalGeneration1438 {
    original: BTreeMap<RevisionEffectId, Vec<u8>>,
    causal: super::PinnedCausalLedgerH0007,
    anchors: kernel_persistent::PersistentOrdMap<RevisionEffectId, super::HistoricalEpochAnchor>,
    generation: u64,
    head: RevisionId,
    epoch: crate::IdempotencyEpoch,
    next_lsn: u64,
}
/// Detached native checkpoint proof for one exact original published cut.
/// The sealed issuer runs canonical and operator checks before constructing
/// it; it cannot authorize publication without rebinding the current store.
pub struct PreparedNativeHistoricalCheckpoint1453 {
    pub(super) checked: CheckedHistoricalGeneration1438,
    pub(super) bytes: Option<Vec<u8>>,
}
impl PreparedNativeHistoricalCheckpoint1453 {
    pub(super) fn take_source_map1455(&mut self) -> BTreeMap<RevisionEffectId, Vec<u8>> {
        std::mem::take(&mut self.checked.original)
    }
    pub(super) fn take_for_publication1453(
        &mut self,
        store: &DurableRevisionStore,
    ) -> Result<Vec<u8>, DurabilityError> {
        self.checked.check(store)?;
        self.bytes
            .take()
            .ok_or_else(|| corruption("historical checkpoint proof already consumed"))
    }
}

impl CheckedHistoricalGeneration1438 {
    pub(super) fn original1452(&self) -> &BTreeMap<RevisionEffectId, Vec<u8>> {
        &self.original
    }

    fn check(&self, store: &DurableRevisionStore) -> Result<(), DurabilityError> {
        if self.generation != store.generation
            || self.head != store.durable_head
            || self.epoch != store.current_idempotency_epoch
            || self.next_lsn != store.wal.next_lsn()
            || store.poisoned
            || store.streaming_checkpoint.is_some()
            || !self
                .anchors
                .shares_root_with(&store.historical_epoch_anchors)
        {
            return Err(corruption(
                "checked generation capsule no longer belongs to exact historical authority",
            ));
        }
        store.certify_pinned_causal_history1435(&self.causal)
    }
}

impl DurableRevisionStore {
    pub(super) fn normalize_composed_relation_migration_source1048(
        &self,
        effect_id: RevisionEffectId,
        material: &HistoricalEpochMaterial,
    ) -> Result<HistoricalEpochMaterial, DurabilityError> {
        self.historical_causal_read1319()
            .normalize_composed_relation_migration_source1048(effect_id, material)
    }

    /// Issues a byte-exact, read-only historical durability closure for every
    /// retained migration anchor. This is a prepublication certificate only:
    /// it neither replaces the pinned Γ index nor authorizes checkpoint WAL
    /// truncation until a source-issued restorable index is bound to it.
    pub fn issue_durable_historical_epoch_closures659(
        &mut self,
    ) -> Result<BTreeMap<RevisionEffectId, Vec<u8>>, DurabilityError> {
        if self.poisoned || self.streaming_checkpoint.is_some() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "historical closure issuance requires a stable durable source",
            });
        }
        let anchors = self.historical_epoch_anchors.clone();
        let mut issued = BTreeMap::new();
        for (&effect_id, &anchor) in &anchors {
            issued.insert(
                effect_id,
                self.issue_one_historical_epoch1331(effect_id, anchor)?,
            );
        }
        Ok(issued)
    }

    pub(super) fn issue_one_historical_epoch1331(
        &mut self,
        effect_id: RevisionEffectId,
        anchor: super::HistoricalEpochAnchor,
    ) -> Result<Vec<u8>, DurabilityError> {
        let record = self
            .revision_effects
            .get(&effect_id)
            .ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "historical closure is missing its canonical migration effect",
            })?;
        let event = record
            .semantic_change_event()
            .ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "historical closure effect is not a schema migration",
            })?;
        if event.source_revision != anchor.source_revision
            || event.source_schema != anchor.source_schema
            || anchor.effect_id != effect_id
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "historical closure anchor conflicts with causal authority",
            });
        }
        let material =
            self.historical_epoch_material(effect_id)?
                .ok_or(DurabilityError::Protocol {
                    offset: 0,
                    reason: "historical closure has no retained source material",
                })?;
        Self::encode_source_historical_epoch1448(
            effect_id,
            anchor,
            &material,
            self.causal_coverage_root,
            &self.portable_historical_epochs,
            self.early_source687.as_ref(),
            self.historical_causal_read1319(),
            || self.published_relative_root1046(),
        )
    }

    fn encode_source_historical_epoch1448(
        effect_id: RevisionEffectId,
        anchor: super::HistoricalEpochAnchor,
        material: &HistoricalEpochMaterial,
        root: RevisionId,
        portable: &PortableHistoryOwners1296,
        early: Option<&EarlySourceArchive1028>,
        authority: HistoricalCausalRead1319<'_>,
        relative: impl FnOnce() -> Result<bool, DurabilityError>,
    ) -> Result<Vec<u8>, DurabilityError> {
        let mut closure = PortableHistoricalEpochClosure::from_material(effect_id, material);
        if closure.checkpoint.id() > root
            && closure.metadata.causal_coverage_root == Some(root)
            && relative()?
        {
            // The generation already belongs to the sanitized causal root.
            // Its older migration sources are separately owned by their
            // anchors, so never nest their identical capsule in this CPH1.
            if let Some(nested) = closure.metadata.historical_generation_capsule660.take() {
                let nested = decode_generation_capsule660(&nested)?;
                if nested
                    .iter()
                    .any(|(id, bytes)| portable.get(id) != Some(bytes))
                {
                    return Err(corruption(
                        "post-cut source has an unbound nested historical capsule",
                    ));
                }
            }
            if let Some(nested) = closure.metadata.early_source687.take() {
                let archive = early
                    .ok_or_else(|| corruption("post-cut source lacks normalized early owner"))?;
                if &nested != archive.frames() {
                    return Err(corruption(
                        "post-cut source has an unbound nested early archive",
                    ));
                }
                archive.visit_closures1028(|source| {
                    authority.certify_published_early_source1048(source, root)
                })?;
            }
            authority.certify_published_postcut_source1046(&closure, root)?;
        }
        if closure.generation != anchor.generation {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "historical closure generation conflicts with its retained anchor",
            });
        }
        let bytes = closure.encode()?;
        let restored = PortableHistoricalEpochClosure::decode(&bytes)?;
        if restored.effect_id != closure.effect_id
            || restored.generation != closure.generation
            || restored.checkpoint != closure.checkpoint
            || restored.metadata != closure.metadata
            || !same_portable_scan_semantics659(&restored.recovery_scan, &closure.recovery_scan)
            || restored.encode()? != bytes
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "historical closure is not independently byte-exact restorable",
            });
        }
        Ok(bytes)
    }

    /// Pin native original readers and immutable source authority. The captured
    /// job is read-only: it neither seals a cut nor permits publication.
    pub fn pin_historical_generation_capsule1448(
        &mut self,
    ) -> Result<impl FnOnce() -> Result<Vec<u8>, DurabilityError> + use<>, DurabilityError> {
        if self.poisoned || self.streaming_checkpoint.is_some() {
            return Err(corruption(
                "historical closure issuance requires a stable durable source",
            ));
        }
        let anchors = self.historical_epoch_anchors.clone();
        let authority = self.pin_historical_causal1319();
        let portable = self.portable_historical_epochs.clone();
        let early = self.early_source687.clone();
        let root = self.causal_coverage_root;
        let relative = self.pin_published_relative_cut1448()?;
        let mut jobs = Vec::with_capacity(anchors.len());
        for (&effect, &anchor) in &anchors {
            let event = self
                .revision_effects
                .get(&effect)
                .and_then(|record| record.semantic_change_event())
                .ok_or(DurabilityError::Protocol {
                    offset: 0,
                    reason: "historical closure effect is not a schema migration",
                })?;
            if event.source_revision != anchor.source_revision
                || event.source_schema != anchor.source_schema
                || anchor.effect_id != effect
            {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "historical closure anchor conflicts with causal authority",
                });
            }
            let reader = self.pin_historical_epoch_material1280(effect)?.ok_or(
                DurabilityError::Protocol {
                    offset: 0,
                    reason: "historical closure has no retained source material",
                },
            )?;
            jobs.push((effect, anchor, reader));
        }
        Ok(move || {
            let mut relative = Some(relative);
            let mut certified = None;
            let mut issued = BTreeMap::new();
            for (effect, anchor, read) in jobs {
                let material = read()?;
                let bytes = Self::encode_source_historical_epoch1448(
                    effect,
                    anchor,
                    &material,
                    root,
                    &portable,
                    early.as_ref(),
                    authority.read(),
                    || {
                        if let Some(certified) = certified {
                            return Ok(certified);
                        }
                        let result = relative
                            .take()
                            .expect("native relative proof consumed once")
                            .certify(root, early.as_ref())?;
                        certified = Some(result);
                        Ok(result)
                    },
                )?;
                issued.insert(effect, bytes);
            }
            let capsule = encode_generation_capsule660(&issued)?;
            if decode_generation_capsule660(&capsule)? != issued {
                return Err(corruption(
                    "historical generation capsule does not recover exact source effects",
                ));
            }
            Ok(capsule)
        })
    }

    /// Issues a single generation-keyed immutable historical preflight. The
    /// exact CPH1 source for all effects is independently reconstructible;
    /// issuance does not permit or perform checkpoint rotation.
    pub fn issue_historical_generation_capsule660(&mut self) -> Result<Vec<u8>, DurabilityError> {
        let issued = self.issue_durable_historical_epoch_closures659()?;
        let bytes = encode_generation_capsule660(&issued)?;
        if decode_generation_capsule660(&bytes)? != issued {
            return Err(corruption(
                "historical generation capsule does not recover exact source effects",
            ));
        }
        Ok(bytes)
    }

    /// Prepare two independently decoded source reads plus the original
    /// compatibility/operator proof without retaining a live store borrow.
    pub fn pin_native_historical_checkpoint1453(
        &mut self,
    ) -> Result<
        impl FnOnce() -> Result<PreparedNativeHistoricalCheckpoint1453, DurabilityError> + use<>,
        DurabilityError,
    > {
        let original = self.pin_historical_generation_capsule1448()?;
        let source_reference = self.pin_historical_generation_capsule1448()?;
        let authority = self.pin_historical_causal1319();
        let causal = self.pin_causal_history1239();
        let anchors = self.historical_epoch_anchors.clone();
        let (generation, head, epoch, next_lsn) = (
            self.generation,
            self.durable_head,
            self.current_idempotency_epoch,
            self.wal.next_lsn(),
        );
        Ok(move || {
            let bytes = original()?;
            let reference = source_reference()?;
            let recovered = decode_generation_capsule660(&bytes)?;
            if reference != bytes || encode_generation_capsule660(&recovered)? != bytes {
                return Err(corruption(
                    "historical generation capsule is stale or not source-bound",
                ));
            }
            drop(reference);
            authority
                .read()
                .certify_native_historical_operators1452(&recovered)?;
            Ok(PreparedNativeHistoricalCheckpoint1453 {
                checked: CheckedHistoricalGeneration1438 {
                    original: recovered,
                    causal,
                    anchors,
                    generation,
                    head,
                    epoch,
                    next_lsn,
                },
                bytes: Some(bytes),
            })
        })
    }

    /// Rebind an already verified proof before any unrelated publication
    /// operation begins. Its immutable source survives a stale rejection.
    pub fn certify_prepared_historical_checkpoint1453(
        &self,
        proof: &PreparedNativeHistoricalCheckpoint1453,
    ) -> Result<(), DurabilityError> {
        if proof.bytes.is_none() {
            return Err(corruption("historical checkpoint proof already consumed"));
        }
        proof.checked.check(self)
    }

    /// Compares a candidate against a freshly issued, source-bound generation
    /// capsule. A valid but stale archive is rejected by this equality check.
    pub fn certify_historical_generation_capsule660(
        &mut self,
        candidate: &[u8],
    ) -> Result<(), DurabilityError> {
        self.check_historical_generation_capsule1438(candidate)
            .map(|_| ())
    }

    pub(super) fn check_historical_generation_capsule1438(
        &mut self,
        candidate: &[u8],
    ) -> Result<CheckedHistoricalGeneration1438, DurabilityError> {
        let recovered = decode_generation_capsule660(candidate)?;
        let exact = self.issue_durable_historical_epoch_closures659()?;
        if recovered != exact || encode_generation_capsule660(&recovered)? != candidate {
            return Err(corruption(
                "historical generation capsule is stale or not source-bound",
            ));
        }
        Ok(CheckedHistoricalGeneration1438 {
            original: recovered,
            causal: self.pin_causal_history1239(),
            anchors: self.historical_epoch_anchors.clone(),
            generation: self.generation,
            head: self.durable_head,
            epoch: self.current_idempotency_epoch,
            next_lsn: self.wal.next_lsn(),
        })
    }

    /// Constructs CPH1 from the independently certified retained boundary and
    /// original pinned source. The caller must first certify the boundary
    /// Revision/Physical/B1 through the kernel-plan 740 oracle; this operation
    /// issues a candidate and does not permit checkpoint publication or erasure.
    pub fn issue_boundary_normalized_historical_sources746(
        &mut self,
        head: &Revision,
        retention_epoch: u64,
        boundary: &Revision,
        boundary_physical: &crate::descriptor::DurablePhysicalCheckpointImage,
    ) -> Result<BTreeMap<RevisionEffectId, Vec<u8>>, DurabilityError> {
        let invalid = || DurabilityError::Protocol {
            offset: 0,
            reason: "normalized retained source lacks exact original cut authority",
        };
        let (partition, _, suffix) =
            self.issue_retained_suffix_replay_inputs737(head, retention_epoch)?;
        let receipt = self.issue_selective_predecessor_receipt739(head, retention_epoch)?;
        self.certify_selective_predecessor_receipt739(head, retention_epoch, &receipt)?;
        if boundary.id() != partition.boundary_revision
            || boundary.semantic_revision().schema != receipt.boundary_schema
            || boundary_physical.revision != boundary.id()
            || boundary_physical.schema_revision != receipt.boundary_schema
            || boundary_physical.validate().is_err()
        {
            return Err(invalid());
        }
        let retained = partition
            .retained_suffix
            .into_iter()
            .collect::<std::collections::BTreeSet<_>>();
        let effects = retained
            .iter()
            .map(|id| {
                self.revision_effects
                    .get(id)
                    .map(|effect| effect.as_ref().clone())
                    .ok_or_else(invalid)
            })
            .collect::<Result<Vec<_>, _>>()?;
        suffix
            .audit_selective_retained_lineage741(&receipt, &effects)
            .map_err(|_| invalid())?;
        let start = partition.expired_prefix.len();
        if self.migration_complements.len().checked_sub(start) != Some(retained.len()) {
            return Err(invalid());
        }
        let retained_complements = self
            .migration_complements
            .iter_from(start)
            .cloned()
            .collect::<Vec<_>>();

        let mut metadata = self.portable_history_metadata_snapshot();
        metadata.causal_coverage_root = Some(boundary.id());
        metadata
            .revision_effects
            .retain(|id, _| retained.contains(id));
        metadata
            .revision_effect_frontiers
            .retain(|revision, _| *revision >= boundary.id());
        let retry = self.issue_selective_retry_projection744(head, retention_epoch)?;
        metadata.committed_transactions = retry.committed;
        metadata.retired_retry_keys744 = retry.retired;
        metadata
            .historical_epoch_anchors
            .retain(|id, _| retained.contains(id));
        metadata.migration_complements = retained_complements;
        metadata.physical_checkpoint = Some(boundary_physical.clone());
        metadata.checkpoint_realization = None;
        metadata.causal_checkpoint416 = None;
        metadata.replay_cut_h0001 = None;
        metadata.checkpoint_adoptions568.clear();
        metadata.early_source687 = None;
        metadata.historical_generation_capsule660 = None;
        super::causal_ledger::validate_revision_effect_state(
            boundary.id(),
            &metadata.revision_effects,
            &metadata.revision_effect_frontiers,
        )?;
        let mut result = BTreeMap::new();
        for id in retained {
            let anchor = self.historical_epoch_anchors.get(&id).ok_or_else(invalid)?;
            let source = PortableHistoricalEpochClosure {
                effect_id: id,
                generation: anchor.generation,
                metadata: metadata.clone(),
                checkpoint: boundary.clone(),
                recovery_scan: suffix.clone(),
            };
            self.certify_boundary_normalized_closure746(&source, boundary.id())?;
            let bytes = source.encode()?;
            let decoded = PortableHistoricalEpochClosure::decode(&bytes)?;
            if decoded != source || decoded.encode()? != bytes {
                return Err(invalid());
            }
            result.insert(id, bytes);
        }
        Ok(result)
    }

    /// Writes a canonical CPH1 *candidate* for the original RelationData cut.
    /// All metadata is projected from the active WAL/causal/retry owner; the
    /// caller-supplied native image remains untrusted and cannot publish this
    /// candidate. Physical issuance and atomic manifest installation are
    /// separate obligations of the higher-level native recovery publisher.
    pub fn stage_original_relation_cph1_candidate815(
        &mut self,
        head: kernel_types::RevisionId,
        retention_epoch: u64,
        boundary: &Revision,
        boundary_physical: &crate::descriptor::DurablePhysicalCheckpointImage,
    ) -> Result<Vec<u8>, DurabilityError> {
        let invalid = || DurabilityError::Protocol {
            offset: 0,
            reason: "RelationData CPH1 candidate lacks canonical source-bound causal closure",
        };
        if self.poisoned
            || self.streaming_checkpoint.is_some()
            || !self.migration_complements.is_empty()
            || !self.historical_epoch_anchors.is_empty()
            || !self.portable_historical_epochs.is_empty()
            || (self.early_source687.is_some()
                && !self.published_relation_cut1046()?
                && !self.finite_relation_history1048())
            || !self.checkpoint_adoptions568.is_empty()
            || !self.prepared_transactions.is_empty()
            || self.replication.has_retention_dependents734()
        {
            return Err(invalid());
        }
        let source = self.issue_original_relation_boundary_source813(head, retention_epoch)?;
        let partition = &source.retained().dependencies.partition;
        let scan = &source.retained().retained_scan;
        if boundary.id() != partition.boundary_revision
            || boundary.id() <= source.checkpoint().id()
            || scan.base_revision() != boundary.id()
            || scan.durable_revision() != head
            || scan.committed().len() != partition.retained_suffix.len()
            || boundary_physical.revision != boundary.id()
            || boundary_physical.schema_revision != boundary.semantic_revision().schema
            || boundary_physical.validate().is_err()
            || boundary.semantic_context().schema.revision
                != source.checkpoint().semantic_context().schema.revision
        {
            return Err(invalid());
        }
        let retained = partition
            .retained_suffix
            .iter()
            .copied()
            .collect::<BTreeSet<_>>();
        let expired = partition
            .expired_prefix
            .iter()
            .copied()
            .collect::<BTreeSet<_>>();
        let mut projected = self.portable_history_metadata_snapshot();
        projected.causal_coverage_root = Some(boundary.id());
        projected
            .revision_effects
            .retain(|id, _| retained.contains(id));
        projected
            .revision_effect_frontiers
            .retain(|revision, _| *revision >= boundary.id());
        projected.committed_transactions.retain(|_, committed| {
            committed
                .shared_effect()
                .is_some_and(|effect| retained.contains(&effect.id))
        });
        projected.retired_retry_keys744.extend(
            self.revision_effects
                .values()
                .filter(|effect| expired.contains(&effect.id))
                .map(|effect| {
                    crate::domain::DurableTransactionKey::new(
                        effect.transaction_epoch,
                        effect.transaction_id,
                    )
                }),
        );
        projected.physical_checkpoint = Some(boundary_physical.clone());
        projected.causal_checkpoint416 = None;
        projected.replay_cut_h0001 = None;
        projected.checkpoint_realization = None;
        projected.checkpoint_adoptions568.clear();
        projected.early_source687 = None;
        projected.historical_generation_capsule660 = None;
        if projected.revision_effects.len() != retained.len()
            || !projected
                .committed_transactions
                .iter()
                .eq(scan.committed_transactions().iter())
            || projected.revision_effect_frontiers.get(&boundary.id())
                != Some(&BTreeSet::from([partition.predecessor_effect]))
        {
            return Err(invalid());
        }
        super::causal_ledger::validate_revision_effect_state(
            boundary.id(),
            &projected.revision_effects,
            &projected.revision_effect_frontiers,
        )
        .map_err(|_| invalid())?;
        let closure = PortableHistoricalEpochClosure {
            effect_id: RevisionEffectId(0),
            generation: self.generation,
            metadata: projected,
            checkpoint: boundary.clone(),
            recovery_scan: scan.clone(),
        };
        self.certify_boundary_normalized_closure746(&closure, boundary.id())?;
        let bytes = closure.encode()?;
        let decoded = PortableHistoricalEpochClosure::decode(&bytes)?;
        if decoded != closure
            || decoded.encode()? != bytes
            || self.issue_original_relation_boundary_source813(head, retention_epoch)? != source
        {
            return Err(invalid());
        }
        Ok(bytes)
    }

    /// Reuses the canonical GHG1 grouping for an independently issued retained
    /// CPH1 set. Every group is bound to its original migration anchor; the
    /// capsule is an input to the existing publisher, never another catalog.
    pub fn issue_boundary_normalized_generation_capsule747(
        &mut self,
        head: &Revision,
        retention_epoch: u64,
        boundary: &Revision,
        boundary_physical: &crate::descriptor::DurablePhysicalCheckpointImage,
    ) -> Result<Vec<u8>, DurabilityError> {
        let invalid = || DurabilityError::Protocol {
            offset: 0,
            reason: "normalized historical generation capsule differs from retained source authority",
        };
        let sources = self.issue_boundary_normalized_historical_sources746(
            head,
            retention_epoch,
            boundary,
            boundary_physical,
        )?;
        if sources.is_empty() {
            return Err(invalid());
        }
        for (&id, bytes) in &sources {
            let source = PortableHistoricalEpochClosure::decode(bytes)?;
            if source.effect_id != id
                || self
                    .historical_epoch_anchors
                    .get(&id)
                    .is_none_or(|anchor| anchor.generation != source.generation)
            {
                return Err(invalid());
            }
            self.certify_boundary_normalized_closure746(&source, boundary.id())?;
        }
        let capsule = encode_generation_capsule660(&sources)?;
        if decode_generation_capsule660(&capsule)? != sources {
            return Err(invalid());
        }
        Ok(capsule)
    }

    /// Only source reissuance, never a public checksum, authorizes this GHG1.
    pub fn certify_boundary_normalized_generation_capsule747(
        &mut self,
        head: &Revision,
        retention_epoch: u64,
        boundary: &Revision,
        boundary_physical: &crate::descriptor::DurablePhysicalCheckpointImage,
        candidate: &[u8],
    ) -> Result<(), DurabilityError> {
        if self.issue_boundary_normalized_generation_capsule747(
            head,
            retention_epoch,
            boundary,
            boundary_physical,
        )? != candidate
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "normalized historical generation capsule was not issued by pinned source",
            });
        }
        Ok(())
    }

    /// Certifies a CPH1 candidate by exact reissuance from the original
    /// pinned store. An independently decoded closure alone is not trusted.
    pub fn certify_boundary_normalized_historical_material746(
        &mut self,
        head: &Revision,
        retention_epoch: u64,
        boundary: &Revision,
        boundary_physical: &crate::descriptor::DurablePhysicalCheckpointImage,
        effect_id: RevisionEffectId,
        candidate: &[u8],
    ) -> Result<HistoricalEpochMaterial, DurabilityError> {
        let source = self.issue_boundary_normalized_historical_sources746(
            head,
            retention_epoch,
            boundary,
            boundary_physical,
        )?;
        if source
            .get(&effect_id)
            .is_none_or(|bytes| bytes != candidate)
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "retained CPH1 candidate differs from pinned source issuance",
            });
        }
        let closure = PortableHistoricalEpochClosure::decode(candidate)?;
        self.certify_boundary_normalized_closure746(&closure, boundary.id())?;
        closure.material()
    }

    /// Checks the entire nested CPH1 authority, not just its checkpoint and
    /// WAL revision coordinates. Used by the actual checkpoint publisher.
    pub(super) fn certify_boundary_normalized_closure746(
        &self,
        source: &PortableHistoricalEpochClosure,
        root: RevisionId,
    ) -> Result<(), DurabilityError> {
        self.historical_causal_read1319()
            .certify_boundary_normalized_closure_at1046(source, root, self.durable_head)
    }

    pub(super) fn certify_boundary_normalized_closure_prefix1046(
        &self,
        source: &PortableHistoricalEpochClosure,
        root: RevisionId,
    ) -> Result<(), DurabilityError> {
        self.historical_causal_read1319()
            .certify_boundary_normalized_closure_prefix1046(source, root)
    }

    // A later anchor is issued by an already sanitized generation. Its own
    // checkpoint is a newer base, while the metadata still describes exactly
    // the same retained causal root. No predecessor capsule is nested again.

    /// Certifies that every native RowLocal cut in a GHG1 closure is tied to
    /// its exact retained source generation, committed revision effect, and
    /// original WAL preimage/frontier. This is read-only historical admission
    /// evidence, not authorization to compact or replace the pinned Γ index.
    pub fn certify_row_local_source_archive720(
        &mut self,
        capsule: &[u8],
    ) -> Result<usize, DurabilityError> {
        let checked = self.check_historical_generation_capsule1438(capsule)?;
        self.certify_row_local_checked_archive1438(&checked)
    }

    pub(super) fn certify_row_local_checked_archive1438(
        &self,
        checked: &CheckedHistoricalGeneration1438,
    ) -> Result<usize, DurabilityError> {
        checked.check(self)?;
        self.historical_causal_read1319()
            .certify_row_local_checked_archive1452(&checked.original)
    }

    /// Query has no generally defined old-to-new occurrence bijection: a union,
    /// projection or aggregation can change multiplicity. Historical Γ is
    /// instead certified by preserving the entire source Physical/B1 in CPH1
    /// and re-executing the exact query against that source in cold preflight.
    /// This admission binds the canonical archived WAL image to its causal
    /// migration identity; it never derives old rows from query output.
    pub fn certify_query_source_archive722(
        &mut self,
        capsule: &[u8],
    ) -> Result<usize, DurabilityError> {
        let checked = self.check_historical_generation_capsule1438(capsule)?;
        self.certify_query_checked_archive1438(&checked)
    }

    pub(super) fn certify_query_checked_archive1438(
        &self,
        checked: &CheckedHistoricalGeneration1438,
    ) -> Result<usize, DurabilityError> {
        checked.check(self)?;
        self.historical_causal_read1319()
            .certify_query_checked_archive1452(&checked.original)
    }

    /// Returns a self-contained, source-bound CPH1 closure; no generation file
    /// is consulted after this value has been issued.
    pub fn certified_archived_epoch_material721(
        &mut self,
        capsule: &[u8],
        effect_id: RevisionEffectId,
    ) -> Result<HistoricalEpochMaterial, DurabilityError> {
        let checked = self.check_historical_generation_capsule1438(capsule)?;
        self.certified_checked_epoch_material1438(&checked, effect_id)
    }

    pub(super) fn certified_checked_epoch_material1438(
        &self,
        checked: &CheckedHistoricalGeneration1438,
        effect_id: RevisionEffectId,
    ) -> Result<HistoricalEpochMaterial, DurabilityError> {
        checked.check(self)?;
        self.historical_causal_read1319()
            .certified_checked_epoch_material1452(&checked.original, effect_id)
    }

    /// Produces prospective checkpoint metadata in the existing M1 metadata
    /// envelope, with a versioned historical-generation appendix. This
    /// remains read-only until independent post-rotation Γ recovery is proven.
    pub fn issue_historical_generation_metadata660(&mut self) -> Result<Vec<u8>, DurabilityError> {
        let capsule = self.issue_historical_generation_capsule660()?;
        let mut metadata = self.portable_history_metadata_snapshot();
        metadata.historical_generation_capsule660 = Some(capsule);
        let bytes = metadata::encode(&metadata)
            .map_err(|_| corruption("historical generation metadata encoding is not bounded"))?;
        if metadata::decode(&bytes).map_err(codec_corruption)? != metadata {
            return Err(corruption(
                "historical generation metadata is not independently restorable",
            ));
        }
        Ok(bytes)
    }

    pub fn certify_historical_generation_metadata660(
        &mut self,
        candidate: &[u8],
    ) -> Result<(), DurabilityError> {
        let metadata = metadata::decode(candidate).map_err(codec_corruption)?;
        let capsule = metadata
            .historical_generation_capsule660
            .as_ref()
            .ok_or(corruption(
                "historical generation metadata lacks its source capsule",
            ))?;
        self.certify_historical_generation_capsule660(capsule)?;
        if self.issue_historical_generation_metadata660()? != candidate {
            return Err(corruption(
                "historical generation metadata is not current-source-bound",
            ));
        }
        Ok(())
    }

    /// Makes every retained historical epoch self-contained before the physical
    /// durable backend is retired. A volatile owner cannot depend on directory
    /// or single-file bytes that cease to be part of its authority.
    pub(super) fn materialize_retained_history_for_volatile(
        &mut self,
    ) -> Result<(), DurabilityError> {
        let missing = self
            .historical_epoch_anchors
            .keys()
            .copied()
            .filter(|effect_id| !self.portable_historical_epochs.contains_key(effect_id))
            .collect::<Vec<_>>();
        for effect_id in missing {
            let material = self
                .historical_epoch_material(effect_id)?
                .ok_or(DurabilityError::Protocol {
                    offset: 0,
                    reason: "retained historical epoch has no materialization authority before volatile transition",
                })?;
            let closure = PortableHistoricalEpochClosure::from_material(effect_id, &material);
            self.portable_historical_epochs
                .insert(effect_id, closure.encode()?);
        }
        Ok(())
    }

    fn portable_history_metadata_snapshot(&self) -> metadata::DurableStoreMetadata {
        metadata::DurableStoreMetadata {
            external_freshness: self
                .external_freshness
                .as_ref()
                .map(super::freshness::ExternalFreshnessState::metadata_binding),
            current_idempotency_epoch: self.current_idempotency_epoch,
            minimum_retry_epoch: self.minimum_retry_epoch,
            materializations: self.materialization_specs.clone(),
            semantic_compiler_policy: self.semantic_compiler_policy,
            physical_artifacts: self.physical_artifact_specs.clone(),
            artifact_cores: self.artifact_cores.clone(),
            migration_complements: self.migration_complements.iter().cloned().collect(),
            historical_epoch_anchors: self
                .historical_epoch_anchors
                .iter()
                .map(|(id, anchor)| (*id, *anchor))
                .collect(),
            carrier_history_pins_h0018: self.carrier_history_pins_h0018.clone(),
            committed_transactions: self.committed_transactions.clone(),
            retired_retry_keys744: self.retired_retry_keys744.clone(),
            semantic_modules: self.semantic_registry.builtin_module_specs(),
            next_revision_effect_id: self.next_revision_effect_id,
            causal_coverage_root: Some(self.causal_coverage_root),
            revision_effects: self.revision_effects.clone(),
            revision_effect_frontiers: self.revision_effect_frontiers.clone(),
            checkpoint_realization: None,
            physical_checkpoint: None,
            causal_checkpoint416: None,
            checkpoint_adoptions568: self.checkpoint_adoptions568.clone(),
            historical_generation_capsule660: None,
            early_source687: None,
            retained_portable_checkpoint817: None,
            fork_birth_parent845: self.fork_birth_parent845.clone(),
            replay_cut_h0001: None,
        }
    }

    /// Captures source-independent retained migration history directly from a
    /// volatile authority cut. The same portable closure is later consumed by
    /// single-file staging; no filesystem generation is invented for RAM mode.
    pub(super) fn capture_volatile_historical_epochs(
        &mut self,
        descriptors: &[DurableRevisionDescriptor],
    ) -> Result<(), DurabilityError> {
        if !self.backend.is_volatile() {
            return Ok(());
        }
        let migration_effects = descriptors
            .iter()
            .filter(|descriptor| {
                matches!(
                    descriptor.intent,
                    DurableTransactionIntent::SchemaMigration { .. }
                )
            })
            .map(|descriptor| {
                descriptor
                    .revision_effect_id
                    .map(|effect_id| (effect_id, descriptor.source_revision))
                    .ok_or(DurabilityError::Protocol {
                        offset: 0,
                        reason: "volatile migration descriptor has no revision effect id",
                    })
            })
            .collect::<Result<Vec<_>, _>>()?;
        if migration_effects.is_empty() {
            return Ok(());
        }

        let scan = self
            .wal
            .volatile_recovery_scan(self.checkpoint.id())?
            .ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "volatile historical capture requires volatile WAL authority",
            })?;
        let metadata = self.portable_history_metadata_snapshot();
        for (effect_id, source_revision) in migration_effects {
            let source_present = source_revision == self.checkpoint.id()
                || scan
                    .committed()
                    .iter()
                    .any(|committed| committed.descriptor.target_revision == source_revision);
            if !source_present {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "volatile historical closure does not contain migration source revision",
                });
            }
            let closure = PortableHistoricalEpochClosure {
                effect_id,
                generation: self.generation,
                metadata: metadata.clone(),
                checkpoint: self.checkpoint.full()?.clone(),
                recovery_scan: scan.clone(),
            };
            self.portable_historical_epochs
                .insert(effect_id, closure.encode()?);
        }
        Ok(())
    }
}

const EARLY_TAIL_TAG1035: u32 = 0x4346_5435; // CFT5
const CAUSAL_TIER_FANOUT1035: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HistoricalSegment1034 {
    pub generation: u64,
    pub last_generation: u64,
    pub source_generations: u64,
    pub base: RevisionId,
    pub head: RevisionId,
    pub commits: usize,
}

fn validate_early_segment1028(
    effect_id: RevisionEffectId,
    generation: u64,
    base: RevisionId,
    metadata: &metadata::DurableStoreMetadata,
    scan: &RecoveryScan,
) -> Result<HistoricalSegment1034, DurabilityError> {
    if effect_id.0 != 0 || metadata.early_source687.is_some() {
        return Err(corruption(
            "historical source chain has noncanonical authority",
        ));
    }
    validate_early_scan1034(generation, base, scan)
}

fn validate_early_scan1034(
    generation: u64,
    base: RevisionId,
    scan: &RecoveryScan,
) -> Result<HistoricalSegment1034, DurabilityError> {
    if generation == 0
        || scan.base_revision() != base
        || scan.tail_status() != &TailStatus::Clean
        || !scan.unresolved_prepares().is_empty()
        || !scan.replication_authority_frames().is_empty()
    {
        return Err(corruption(
            "historical source chain has noncanonical authority",
        ));
    }
    let mut previous = base;
    for committed in scan.committed() {
        if committed.descriptor.source_revision != previous
            || committed.descriptor.target_revision <= previous
        {
            return Err(corruption(
                "historical source chain has an invalid causal edge",
            ));
        }
        previous = committed.descriptor.target_revision;
    }
    if previous != scan.durable_revision() {
        return Err(corruption("historical source scan has inconsistent head"));
    }
    Ok(HistoricalSegment1034 {
        generation,
        last_generation: generation,
        source_generations: 1,
        base,
        head: previous,
        commits: scan.committed().len(),
    })
}

fn source_segment1028(
    source: &PortableHistoricalEpochClosure,
) -> Result<HistoricalSegment1034, DurabilityError> {
    validate_early_segment1028(
        source.effect_id,
        source.generation,
        source.checkpoint.id(),
        &source.metadata,
        &source.recovery_scan,
    )
}

fn validate_adjacent1028(
    prior: HistoricalSegment1034,
    next: HistoricalSegment1034,
) -> Result<(), DurabilityError> {
    if prior.last_generation >= next.generation
        || prior.head != next.base
        || prior.base >= next.base
    {
        return Err(corruption(
            "historical source generations are not contiguous",
        ));
    }
    Ok(())
}

fn checked_early_frame1028(
    bytes: &[u8],
) -> Result<PortableHistoricalEpochClosure, DurabilityError> {
    let source = PortableHistoricalEpochClosure::decode(bytes)?;
    if source.encode()?.as_slice() != bytes {
        return Err(corruption(
            "historical source generation is not byte canonical",
        ));
    }
    Ok(source)
}

fn validate_tail_extent1035(segment: HistoricalSegment1034) -> Result<(), DurabilityError> {
    let span = segment.source_generations;
    if segment.generation == 0
        || segment.last_generation < segment.generation
        || !span.is_power_of_two()
        || span.trailing_zeros() % 2 != 0
        || span - 1 > segment.last_generation - segment.generation
        || (span == 1 && segment.generation != segment.last_generation)
        || usize::try_from(span).map_or(true, |span| span > segment.commits)
    {
        return Err(corruption("historical tail has invalid tier extent"));
    }
    Ok(())
}

fn encode_early_tail1035(
    segment: HistoricalSegment1034,
    scan: &RecoveryScan,
) -> Result<HistoryBuffer, DurabilityError> {
    validate_tail_extent1035(segment)?;
    let exact = validate_early_scan1034(segment.generation, segment.base, scan)?;
    if exact.head != segment.head || exact.commits != segment.commits {
        return Err(corruption(
            "historical tail extent differs from causal scan",
        ));
    }
    let mut out = HistoryBuffer::new_in(HistoryAllocation);
    push_u32(&mut out, EARLY_TAIL_TAG1035);
    push_u64(&mut out, segment.generation);
    push_u64(&mut out, segment.last_generation);
    push_u64(&mut out, segment.source_generations);
    encode_scan(&mut out, scan)?;
    Ok(out)
}

fn decode_early_tail1035(
    bytes: &[u8],
) -> Result<(HistoricalSegment1034, RecoveryScan), DurabilityError> {
    let mut cursor = Cursor::new(bytes);
    if cursor.u32().map_err(codec_corruption)? != EARLY_TAIL_TAG1035 {
        return Err(corruption(
            "historical tail must be a tiered causal transcript",
        ));
    }
    let generation = cursor.u64().map_err(codec_corruption)?;
    let last_generation = cursor.u64().map_err(codec_corruption)?;
    let source_generations = cursor.u64().map_err(codec_corruption)?;
    let scan = decode_scan(&mut cursor)?;
    cursor.finish().map_err(codec_corruption)?;
    let mut segment = validate_early_scan1034(generation, scan.base_revision(), &scan)?;
    segment.last_generation = last_generation;
    segment.source_generations = source_generations;
    if encode_early_tail1035(segment, &scan)?.as_slice() != bytes {
        return Err(corruption("historical causal transcript is not canonical"));
    }
    Ok((segment, scan))
}

fn validate_causal_tiers1035(
    mut segments: impl Iterator<Item = HistoricalSegment1034>,
) -> Result<(), DurabilityError> {
    let mut previous = segments
        .next()
        .ok_or_else(|| corruption("empty indexed archive"))?;
    if previous.source_generations != 1
        || previous.generation != previous.last_generation
        || previous.commits == 0
    {
        return Err(corruption(
            "historical base must be one nonempty source generation",
        ));
    }
    let mut tier = u64::MAX;
    let mut occupied = 0;
    for next in segments {
        validate_adjacent1028(previous, next)?;
        validate_tail_extent1035(next)?;
        if next.source_generations > tier {
            return Err(corruption(
                "historical tail tiers are not in descending order",
            ));
        }
        if next.source_generations < tier {
            tier = next.source_generations;
            occupied = 0;
        }
        occupied += 1;
        if occupied >= CAUSAL_TIER_FANOUT1035 {
            return Err(corruption("historical tail contains an unmerged tier"));
        }
        previous = next;
    }
    Ok(())
}

#[derive(Debug, Clone)]
struct EarlyFrameIndex1028 {
    index: usize,
    segment: HistoricalSegment1034,
}

#[derive(Debug)]
struct EarlyArchiveInner1028 {
    frames: crate::history_frames1034::HistoryFrames1034,
    layout: std::sync::OnceLock<Vec<EarlyFrameIndex1028, HistoryAllocation>>,
    replay_origin: std::sync::OnceLock<Option<crate::ReplayCutAuthorityH0001>>,
}

#[derive(Debug, Clone)]
pub(super) struct EarlySourceArchive1028(std::sync::Arc<EarlyArchiveInner1028>);

impl EarlySourceArchive1028 {
    pub(super) fn shares_owner_h0009(&self, other: &Self) -> bool {
        std::sync::Arc::ptr_eq(&self.0, &other.0)
    }

    pub(super) fn from_persisted(frames: crate::history_frames1034::HistoryFrames1034) -> Self {
        Self(std::sync::Arc::new(EarlyArchiveInner1028 {
            frames,
            layout: std::sync::OnceLock::new(),
            replay_origin: std::sync::OnceLock::new(),
        }))
    }

    pub(super) fn from_normalized_relation_cut1047(bytes: &[u8]) -> Result<Self, DurabilityError> {
        let source = checked_early_frame1028(bytes)?;
        let segment = source_segment1028(&source)?;
        let mut frame = HistoryBuffer::with_capacity_in(bytes.len(), HistoryAllocation);
        frame.extend_from_slice(bytes);
        Self::append(
            None,
            crate::history_frames1034::HistoryFrame1034::from_buffer(frame),
            segment,
        )
    }

    pub(super) fn frames(&self) -> &crate::history_frames1034::HistoryFrames1034 {
        &self.0.frames
    }

    pub(super) fn shared_bytes(&self) -> crate::history_frames1034::HistoryFrames1034 {
        self.0.frames.clone()
    }

    fn frame(&self, index: usize) -> &[u8] {
        self.frames().frames()[index].bytes()
    }

    fn layout(&self) -> Result<&[EarlyFrameIndex1028], DurabilityError> {
        if let Some(layout) = self.0.layout.get() {
            return Ok(layout);
        }
        let mut layout = Vec::with_capacity_in(self.frames().frames().len(), HistoryAllocation);
        for (index, frame) in self.frames().frames().iter().enumerate() {
            let segment = if index == 0 {
                source_segment1028(&checked_early_frame1028(frame.bytes())?)?
            } else {
                decode_early_tail1035(frame.bytes())?.0
            };
            layout.push(EarlyFrameIndex1028 { index, segment });
        }
        validate_causal_tiers1035(layout.iter().map(|item| item.segment))?;
        let _ = self.0.layout.set(layout);
        Ok(self
            .0
            .layout
            .get()
            .expect("immutable archive layout installed"))
    }

    fn assemble(
        parts: Vec<
            (
                std::sync::Arc<crate::history_frames1034::HistoryFrame1034>,
                HistoricalSegment1034,
            ),
            HistoryAllocation,
        >,
        origin: Option<Option<crate::ReplayCutAuthorityH0001>>,
    ) -> Result<Self, DurabilityError> {
        validate_causal_tiers1035(parts.iter().map(|item| item.1))?;
        let mut layout = Vec::with_capacity_in(parts.len(), HistoryAllocation);
        let mut frames = Vec::with_capacity_in(parts.len(), HistoryAllocation);
        for (index, (frame, segment)) in parts.into_iter().enumerate() {
            layout.push(EarlyFrameIndex1028 { index, segment });
            frames.push(frame);
        }
        let frames = crate::history_frames1034::HistoryFrames1034::from_buffer(frames)
            .map_err(corruption)?;
        Ok(Self(std::sync::Arc::new(EarlyArchiveInner1028 {
            frames,
            layout: std::sync::OnceLock::from(layout),
            replay_origin: origin.map(std::sync::OnceLock::from).unwrap_or_default(),
        })))
    }

    fn append(
        previous: Option<&Self>,
        frame: std::sync::Arc<crate::history_frames1034::HistoryFrame1034>,
        segment: HistoricalSegment1034,
    ) -> Result<Self, DurabilityError> {
        let mut parts = Vec::with_capacity_in(
            previous.map_or(1, |p| p.frames().frames().len() + 1),
            HistoryAllocation,
        );
        if let Some(previous) = previous {
            parts.extend(previous.layout()?.iter().map(|item| {
                (
                    std::sync::Arc::clone(&previous.frames().frames()[item.index]),
                    item.segment,
                )
            }));
        }
        if segment.source_generations != 1
            || segment.last_generation != segment.generation
            || segment.commits == 0
        {
            return Err(corruption(
                "historical append requires one nonempty source generation",
            ));
        }
        if let Some((_, last)) = parts.last() {
            validate_adjacent1028(*last, segment)?;
        }
        parts.push((frame, segment));
        // Radix-4 carry. The first CPH1 is never a tail or a merge input.
        // Every tail byte can enter at most 31 equal-tier promotions (u64).
        // No repeated rewriting of a growing oldest tail at a frame limit.
        while parts.len() > CAUSAL_TIER_FANOUT1035 {
            let at = parts.len() - CAUSAL_TIER_FANOUT1035;
            let first = parts[at].1;
            if parts[at..]
                .iter()
                .any(|(_, item)| item.source_generations != first.source_generations)
            {
                break;
            }
            let (_, initial) = decode_early_tail1035(parts[at].0.bytes())?;
            let mut chain = super::recovery::HistoricalCausalChain1028::start(first.base, initial)?;
            for (frame, segment) in &parts[at + 1..] {
                let (decoded, scan) = decode_early_tail1035(frame.bytes())?;
                if decoded != *segment {
                    return Err(corruption(
                        "historical tier differs from its immutable index",
                    ));
                }
                chain.append(segment.base, scan)?;
            }
            let merged = chain.finish()?;
            let last = parts.last().unwrap().1;
            let commits = parts[at..].iter().try_fold(0usize, |total, (_, item)| {
                total
                    .checked_add(item.commits)
                    .ok_or(DurabilityError::PayloadTooLarge)
            })?;
            let promoted = HistoricalSegment1034 {
                generation: first.generation,
                last_generation: last.last_generation,
                source_generations: first
                    .source_generations
                    .checked_mul(CAUSAL_TIER_FANOUT1035 as u64)
                    .ok_or(DurabilityError::PayloadTooLarge)?,
                base: first.base,
                head: last.head,
                commits,
            };
            let frame = encode_early_tail1035(promoted, &merged)?;
            parts.truncate(at);
            parts.push((
                crate::history_frames1034::HistoryFrame1034::from_buffer(frame),
                promoted,
            ));
        }
        Self::assemble(
            parts,
            previous.and_then(|archive| archive.0.replay_origin.get().copied()),
        )
    }

    #[cfg(test)]
    pub(super) fn exercise_rollup1028(
        sources: &[PortableHistoricalEpochClosure],
    ) -> Result<Self, DurabilityError> {
        use crate::history_frames1034::{HistoryFrame1034, HistoryFrames1034};
        assert_eq!(sources.len(), 129);
        let base = HistoryFrame1034::new(sources[0].encode()?);
        let mut archive = Self::append(
            None,
            std::sync::Arc::clone(&base),
            source_segment1028(&sources[0])?,
        )?;
        let mut rewritten_bytes = 0usize;
        let mut initial_bytes = 0usize;
        for source in &sources[1..] {
            let segment = source_segment1028(source)?;
            let frame = HistoryFrame1034::from_buffer(encode_early_tail1035(
                segment,
                &source.recovery_scan,
            )?);
            initial_bytes += frame.bytes().len();
            let old = archive.shared_bytes();
            let next = Self::append(Some(&archive), std::sync::Arc::clone(&frame), segment)?;
            for new in next.frames().frames() {
                if !old
                    .frames()
                    .iter()
                    .any(|prior| std::sync::Arc::ptr_eq(prior, new))
                    && !std::sync::Arc::ptr_eq(&frame, new)
                {
                    rewritten_bytes += new.bytes().len();
                }
            }
            if segment.generation == 129 {
                let cold = Self::from_persisted(archive.shared_bytes());
                assert!(cold.0.layout.get().is_none());
                let cold_next = Self::append(Some(&cold), frame, segment)?;
                assert_eq!(next.frames(), cold_next.frames());
                // The first complete 64-generation tail is untouched by the
                // carry that builds the second complete 64-generation tail.
                assert!(std::sync::Arc::ptr_eq(
                    &old.frames()[1],
                    &next.frames().frames()[1]
                ));
            }
            archive = next;
        }
        let layout = archive.layout()?;
        assert_eq!(
            layout
                .iter()
                .map(|item| item.segment.source_generations)
                .collect::<Vec<_>>(),
            vec![1, 64, 64]
        );
        assert!(std::sync::Arc::ptr_eq(&archive.frames().frames()[0], &base));
        assert_eq!(archive.frame(0), sources[0].encode()?);
        assert!(rewritten_bytes <= initial_bytes * 3);
        println!(
            "CONT1035_TIER_129 frames={} initial_tail_bytes={initial_bytes} retained_promoted_output_bytes={rewritten_bytes}",
            layout.len()
        );
        let mut reference = super::recovery::HistoricalCausalChain1028::start(
            sources[0].checkpoint.id(),
            sources[0].recovery_scan.clone(),
        )?;
        for source in &sources[1..] {
            reference.append(source.checkpoint.id(), source.recovery_scan.clone())?;
        }
        let composed = archive.composed_closure1034()?;
        assert_eq!(composed.checkpoint, sources[0].checkpoint);
        assert_eq!(composed.metadata, sources[0].metadata);
        assert!(same_portable_scan_semantics659(
            &composed.recovery_scan,
            &reference.finish()?
        ));
        for index in [0, 1] {
            for trailing in [true, false] {
                let mut frames = archive.frames().frames().to_vec();
                let mut malformed = frames[index].bytes().to_vec();
                if trailing {
                    malformed.push(0);
                } else {
                    malformed[0] ^= 1;
                }
                frames[index] = HistoryFrame1034::new(malformed);
                let malformed =
                    Self::from_persisted(HistoryFrames1034::new(frames).map_err(corruption)?);
                assert!(malformed.layout().is_err());
                assert!(malformed.0.layout.get().is_none());
            }
        }
        // Invalid source span, old CFT4, or full checkpoint in place of a tail.
        for (offset, replacement) in [
            (0usize, 0x4346_5434u32.to_le_bytes().to_vec()),
            (20usize, 3u64.to_le_bytes().to_vec()),
            (12usize, 0u64.to_le_bytes().to_vec()),
        ] {
            let mut frames = archive.frames().frames().to_vec();
            let mut bad = frames[1].bytes().to_vec();
            bad[offset..offset + replacement.len()].copy_from_slice(&replacement);
            frames[1] = HistoryFrame1034::new(bad);
            assert!(
                Self::from_persisted(HistoryFrames1034::new(frames).map_err(corruption)?)
                    .layout()
                    .is_err()
            );
        }
        let mut frames = archive.frames().frames().to_vec();
        frames[1] = HistoryFrame1034::new(sources[1].encode()?);
        assert!(
            Self::from_persisted(HistoryFrames1034::new(frames).map_err(corruption)?)
                .layout()
                .is_err()
        );
        Ok(archive)
    }

    pub(super) fn composed_closure1034(
        &self,
    ) -> Result<PortableHistoricalEpochClosure, DurabilityError> {
        let layout = self.layout()?;
        let (first, rest) = layout
            .split_first()
            .ok_or_else(|| corruption("empty indexed archive"))?;
        let mut source = PortableHistoricalEpochClosure::decode(self.frame(first.index))?;
        if !rest.is_empty() {
            let mut chain = super::recovery::HistoricalCausalChain1028::start(
                first.segment.base,
                source.recovery_scan,
            )?;
            for item in rest {
                let (_, scan) = decode_early_tail1035(self.frame(item.index))?;
                chain.append(item.segment.base, scan)?;
            }
            source.recovery_scan = chain.finish()?;
        }
        Ok(source)
    }

    pub(super) fn visit_closures1028(
        &self,
        mut visit: impl FnMut(&PortableHistoricalEpochClosure) -> Result<(), DurabilityError>,
    ) -> Result<(), DurabilityError> {
        visit(&self.composed_closure1034()?)
    }

    pub(super) fn last_generation_h0003(&self) -> Result<u64, DurabilityError> {
        Ok(self
            .layout()?
            .last()
            .ok_or_else(|| corruption("empty historical source"))?
            .segment
            .last_generation)
    }

    pub(super) fn base_material1034(&self) -> Result<HistoricalEpochMaterial, DurabilityError> {
        self.layout()?;
        PortableHistoricalEpochClosure::decode(self.frame(0))?.into_material()
    }

    /// Cache only a successfully verified origin of the immutable first frame.
    /// Radix-4 promotion never changes that frame. No replay material is retained.
    pub(super) fn replay_origin_h0004(
        &self,
    ) -> Result<Option<crate::ReplayCutAuthorityH0001>, DurabilityError> {
        if let Some(origin) = self.0.replay_origin.get() {
            return Ok(*origin);
        }
        let base = self.base_material1034()?;
        let origin = base.replay_cut_authority_h0001().copied();
        if origin.is_some() {
            base.certify_replay_cut_h0001(
                base.causal_output_checkpoint416()
                    .ok_or_else(|| corruption("replay origin lacks causal image"))?,
            )
            .map_err(corruption)?;
        }
        let _ = self.0.replay_origin.set(origin);
        Ok(*self
            .0
            .replay_origin
            .get()
            .expect("immutable replay origin installed"))
    }

    /// Historical inverse uses the sole earliest checkpoint and the exact
    /// causal suffix, without retaining intermediate physical snapshots.
    pub(super) fn merge_before(
        &self,
        generation: u64,
        checkpoint: &Revision,
        scan: &RecoveryScan,
    ) -> Result<Option<HistoricalEpochMaterial>, DurabilityError> {
        let layout = self.layout()?;
        let (first, rest) = layout
            .split_first()
            .ok_or_else(|| corruption("empty indexed archive"))?;
        if layout.last().unwrap().segment.head != checkpoint.id()
            || first.segment.base >= checkpoint.id()
        {
            return Ok(None);
        }
        let early = self.base_material1034()?;
        let tail = rest.iter().map(|item| {
            let (_, scan) = decode_early_tail1035(self.frame(item.index))?;
            Ok((item.segment.generation, item.segment.base, scan))
        });
        super::recovery::merge_causal_source_chain688(early, tail, generation, checkpoint, scan)
            .map(Some)
    }
}

/// Encode a newly admitted source without re-creating its checkpoint. The
/// metadata and CFNA-derived scan must survive their own canonical codec;
/// the immutable checkpoint bytes were already compared against the owner.
fn encode_early_source_frame1028(
    generation: u64,
    metadata: &metadata::DurableStoreMetadata,
    checkpoint_frame: &[u8],
    scan: &RecoveryScan,
) -> Result<HistoryBuffer, DurabilityError> {
    let metadata_bytes = metadata::encode(metadata)?;
    if &metadata::decode(&metadata_bytes).map_err(codec_corruption)? != metadata {
        return Err(corruption("early source metadata fails canonical recovery"));
    }
    encode_early_frame_parts1028(generation, &metadata_bytes, checkpoint_frame, scan)
}

fn encode_early_frame_parts1028(
    generation: u64,
    metadata_bytes: &[u8],
    checkpoint_frame: &[u8],
    scan: &RecoveryScan,
) -> Result<HistoryBuffer, DurabilityError> {
    let mut scan_bytes = HistoryBuffer::new_in(HistoryAllocation);
    encode_scan(&mut scan_bytes, scan)?;
    let mut cursor = Cursor::new(&scan_bytes);
    let restored = decode_scan(&mut cursor)?;
    cursor.finish().map_err(codec_corruption)?;
    if !same_portable_scan_semantics659(&restored, scan) {
        return Err(corruption("early source scan fails canonical recovery"));
    }
    let capacity = metadata_bytes
        .len()
        .checked_add(checkpoint_frame.len())
        .and_then(|n| n.checked_add(scan_bytes.len()))
        .and_then(|n| n.checked_add(36))
        .ok_or(DurabilityError::PayloadTooLarge)?;
    let mut out = HistoryBuffer::new_in(HistoryAllocation);
    out.try_reserve_exact(capacity)
        .map_err(|_| DurabilityError::PayloadTooLarge)?;
    push_u32(&mut out, PORTABLE_HISTORY_TAG);
    push_u128(&mut out, 0);
    push_u64(&mut out, generation);
    push_bytes(&mut out, metadata_bytes)?;
    push_bytes(&mut out, checkpoint_frame)?;
    out.extend_from_slice(&scan_bytes);
    debug_assert_eq!(out.len(), capacity);
    Ok(out)
}

impl DurableRevisionStore {
    /// Retain the exact first CPH1 and subsequent committed CFNA tails from
    /// the published metadata owner, not the mutable runtime projection.
    pub(super) fn issue_early_source687(
        &self,
    ) -> Result<Option<EarlySourceArchive1028>, DurabilityError> {
        self.issue_early_source_at_cut1035(None)
    }

    pub(super) fn issue_early_source_at_cut1035(
        &self,
        carried: Option<&super::prepared_capsule::PreparedCutCapsule>,
    ) -> Result<Option<EarlySourceArchive1028>, DurabilityError> {
        if self.causal_coverage_root == self.durable_head
            && self.revision_effects.is_empty()
            && self.historical_epoch_anchors.is_empty()
            && self.portable_historical_epochs.is_empty()
            && self.committed_transactions.is_empty()
            && self.migration_complements.iter().all(|step| step.released)
            && self.checkpoint_adoptions568.is_empty()
            && !self.replication.has_retention_dependents734()
            && self.prepared_transactions.is_empty()
            && self.causal_checkpoint416.is_none()
        {
            return Ok(None);
        }
        if self.causal_coverage_root < self.durable_head
            && self
                .revision_effect_frontiers
                .get(&self.causal_coverage_root)
                .is_some_and(|frontier| !frontier.is_empty())
            && !self.published_relation_cut1046()?
        {
            // The current on-disk generation still precedes a selective cut.
            // Synthesizing C687 from its original checkpoint/WAL here would
            // reintroduce expired client intent *after* publisher preflight.
            // A sanitized early source must already be staged and certified.
            if self.historical_epoch_anchors.is_empty() && self.early_source687.is_none() {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "relative causal checkpoint lacks normalized early source",
                });
            }
            return Ok(self.early_source687.clone());
        }
        let previous = self.early_source687.as_ref();
        let layout = previous
            .map(EarlySourceArchive1028::layout)
            .transpose()?
            .unwrap_or_default();
        if self.initial_mixed_archive1225() {
            if carried.is_some() {
                return Err(corruption(
                    "mixed SingleFile source cannot carry prepared cut",
                ));
            }
            let (material, _) = self.read_current_persisted_material1047()?;
            if material.recovery_scan().committed().is_empty() {
                return Ok(previous.cloned());
            }
            let archive = if let Some(previous) = previous {
                let last = layout
                    .last()
                    .ok_or_else(|| corruption("empty mixed archive"))?
                    .segment;
                if last.head != material.checkpoint().id()
                    || material.metadata().early_source687.as_ref() != Some(previous.frames())
                {
                    return Err(corruption(
                        "mixed SingleFile source chain misses checkpoint",
                    ));
                }
                let generation = self.generation.max(
                    last.last_generation
                        .checked_add(1)
                        .ok_or(DurabilityError::PayloadTooLarge)?,
                );
                let segment = validate_early_scan1034(
                    generation,
                    material.checkpoint().id(),
                    material.recovery_scan(),
                )?;
                let frame = encode_early_tail1035(segment, material.recovery_scan())?;
                EarlySourceArchive1028::append(
                    Some(previous),
                    crate::history_frames1034::HistoryFrame1034::from_buffer(frame),
                    segment,
                )?
            } else {
                let closure =
                    PortableHistoricalEpochClosure::from_material(RevisionEffectId(0), &material);
                EarlySourceArchive1028::from_normalized_relation_cut1047(&closure.encode()?)?
            };
            archive.visit_closures1028(|source| {
                self.certify_initial_mixed_archive1225(source, self.durable_head)
            })?;
            return Ok(Some(archive));
        }
        if self.backend.is_single_file()
            && (self.published_relation_cut1046()?
                || self.finite_relation_history1048()
                || self.archive_replay_source_h0002()
                || (previous.is_some() && self.portable_relation_archive1049()))
        {
            if carried.is_some() {
                return Err(corruption(
                    "relation Single-file source cannot carry prepared cut",
                ));
            }
            let Some(previous) = previous else {
                if self.checkpoint.id() != self.causal_coverage_root {
                    return Err(corruption(
                        "finite relation history lacks original source archive",
                    ));
                }
                let (material, _) = self.read_current_persisted_material1047()?;
                if material.recovery_scan().committed().is_empty() {
                    return Ok(None);
                }
                let closure =
                    PortableHistoricalEpochClosure::from_material(RevisionEffectId(0), &material);
                self.certify_relation_archive1046(&closure, self.durable_head)?;
                return EarlySourceArchive1028::from_normalized_relation_cut1047(
                    &closure.encode()?,
                )
                .map(Some);
            };
            previous.visit_closures1028(|source| {
                self.certify_relation_archive1046(source, self.checkpoint.id())
            })?;
            let mut reader = self.backend.single_file_source_reader856()?;
            let view = reader.generation_view()?;
            let metadata = reader
                .with_section_reader(
                    crate::single_file::SingleFileSectionKind::Metadata,
                    0,
                    |r, len| {
                        metadata::decode_from_reader(r, len)
                            .map_err(|reason| DurabilityError::Corruption { offset: 0, reason })
                    },
                )?
                .ok_or_else(|| corruption("relative Single-file source lacks metadata"))?;
            if metadata.early_source687.as_ref() != Some(previous.frames()) {
                return Err(corruption(
                    "relative Single-file source differs from published archive",
                ));
            }
            let scan = self.read_pinned_single_file_tail1047(&mut reader, &view, &metadata)?;
            let scan = &scan;
            if layout
                .last()
                .is_none_or(|last| last.segment.head != self.checkpoint.id())
            {
                return Err(corruption(
                    "relative Single-file source chain misses checkpoint",
                ));
            }
            if scan.committed().is_empty() {
                return Ok(Some(previous.clone()));
            }
            // Imported backup frames retain their source generation coordinates.
            // The independently pinned native generation starts a new physical namespace;
            // archive ordering remains monotone across that boundary.
            let last = layout
                .last()
                .ok_or_else(|| corruption("empty relation archive"))?
                .segment;
            let archive_generation = self.generation.max(
                last.last_generation
                    .checked_add(1)
                    .ok_or(DurabilityError::PayloadTooLarge)?,
            );
            let segment = validate_early_scan1034(archive_generation, self.checkpoint.id(), scan)?;
            let frame = encode_early_tail1035(segment, scan)?;
            return Ok(Some(EarlySourceArchive1028::append(
                Some(previous),
                crate::history_frames1034::HistoryFrame1034::from_buffer(frame),
                segment,
            )?));
        }
        if self.backend.is_single_file()
            || self.backend.is_volatile()
            || !self.historical_epoch_anchors.is_empty()
        {
            return Ok(self.early_source687.clone());
        }
        let directory = self.backend.directory_root()?;
        let manifest = super::manifest::read_current_manifest(directory)?;
        if manifest.generation != self.generation || manifest.base_revision != self.checkpoint.id()
        {
            return Err(corruption("early source has a stale published generation"));
        }
        let owner = self.backend.published_metadata1035()?;
        owner.validate_current(
            directory,
            manifest,
            previous.map(EarlySourceArchive1028::frames),
        )?;
        let wal = self
            .wal
            .native_ref()
            .ok_or_else(|| corruption("historical source lacks native WAL owner"))?;
        if wal.path()
            != super::generation_layout::native_causal_path(directory, manifest.generation)
            || wal.state().generation != manifest.generation
            || wal.state().base_revision != manifest.base_revision
            || wal.state().head != self.durable_head
        {
            return Err(corruption("historical source native WAL owner is stale"));
        }
        let scan = super::recovery::scan_published_causal_tail_with_frontier1035(
            directory,
            manifest,
            owner.frontier(),
            self.checkpoint.id(),
            Some(wal.state().root),
        )?;
        if scan.durable_revision() != self.durable_head {
            return Err(corruption(
                "early source does not cover the published causal cut",
            ));
        }
        let scan = if let Some(carried) = carried {
            scan.into_committed_streaming_cut1035(&carried.scan_seeds())
                .ok_or_else(|| {
                    corruption("streaming source PREPARE cut does not match carried authority")
                })?
        } else {
            scan
        };
        if scan.committed().is_empty() {
            return if layout.is_empty() {
                Ok(None)
            } else if layout.last().unwrap().segment.head == self.checkpoint.id() {
                Ok(self.early_source687.clone())
            } else {
                Err(corruption(
                    "early source chain misses the checkpoint predecessor",
                ))
            };
        }
        let segment = validate_early_scan1034(self.generation, self.checkpoint.id(), &scan)?;
        let new_base = layout.is_empty();
        let frame = if new_base {
            let original_checkpoint_frame =
                super::checkpoint_storage::read_pinned_checkpoint_frame1028(
                    directory,
                    manifest,
                    &self.checkpoint,
                )?;
            let metadata = owner.base_metadata()?;
            validate_early_segment1028(
                RevisionEffectId(0),
                self.generation,
                self.checkpoint.id(),
                metadata,
                &scan,
            )?;
            if metadata.retained_portable_checkpoint817.is_some() {
                certify_persisted_original_relation_cph1_817(
                    metadata,
                    self.checkpoint.id(),
                    &scan,
                )?;
                let mut normalized = metadata.clone();
                normalized.retained_portable_checkpoint817 = None;
                encode_early_source_frame1028(
                    self.generation,
                    &normalized,
                    &original_checkpoint_frame,
                    &scan,
                )?
            } else {
                encode_early_source_frame1028(
                    self.generation,
                    metadata,
                    &original_checkpoint_frame,
                    &scan,
                )?
            }
        } else {
            // Every later segment is exactly the observed committed CFNA tail.
            // The currently admitted checkpoint is not another historical base.
            encode_early_tail1035(segment, &scan)?
        };
        Ok(Some(EarlySourceArchive1028::append(
            previous,
            crate::history_frames1034::HistoryFrame1034::from_buffer(frame),
            segment,
        )?))
    }

    /// Generation-local causal boundaries; no intermediate physical
    /// checkpoint is retained solely for an inspection API.
    pub fn early_source_segments1034(&self) -> Result<Vec<HistoricalSegment1034>, DurabilityError> {
        let Some(archive) = &self.early_source687 else {
            return Ok(Vec::new());
        };
        Ok(archive.layout()?.iter().map(|item| item.segment).collect())
    }

    /// The one earliest source and complete committed causal transcript.
    pub fn early_source_transcript1034(
        &self,
    ) -> Result<Option<HistoricalEpochMaterial>, DurabilityError> {
        let Some(archive) = &self.early_source687 else {
            return Ok(None);
        };
        archive.composed_closure1034()?.into_material().map(Some)
    }

    /// Original earliest material, without constructing later checkpoints.
    pub fn early_source_material687(
        &self,
    ) -> Result<Option<HistoricalEpochMaterial>, DurabilityError> {
        let Some(archive) = &self.early_source687 else {
            return Ok(None);
        };
        archive.base_material1034().map(Some)
    }
}

/// Uses the exact live persistent roots or their one-shot immutable pin.
/// Both readers invoke the same verification, not a shallow alternate check.
pub(super) struct HistoricalCausalRead1319<'a> {
    pub(super) causal_coverage_root: RevisionId,
    pub(super) durable_head: RevisionId,
    next_revision_effect_id: u128,
    revision_effects: &'a super::CausalEffectsH0007,
    revision_effect_frontiers: &'a super::CausalFrontiersH0007,
    committed_transactions: &'a super::RetryTransactionsH0008,
    retired_retry_keys744: &'a super::RetiredRetryKeysH0008,
    pub(super) historical_epoch_anchors: &'a super::HistoricalAnchors1317,
    migration_complements: &'a super::HistoricalComplements1318,
}
/// These are root references, not a second map or duplicated historical wire bytes.
pub(super) struct HistoricalCausalPin1319 {
    causal_coverage_root: RevisionId,
    durable_head: RevisionId,
    next_revision_effect_id: u128,
    revision_effects: super::CausalEffectsH0007,
    revision_effect_frontiers: super::CausalFrontiersH0007,
    committed_transactions: super::RetryTransactionsH0008,
    retired_retry_keys744: super::RetiredRetryKeysH0008,
    historical_epoch_anchors: super::HistoricalAnchors1317,
    migration_complements: super::HistoricalComplements1318,
}
macro_rules! causal_history_authority1319 {
    ($s:ident,$ty:ident,$get:expr) => {
        $ty {
            causal_coverage_root: $s.causal_coverage_root,
            durable_head: $s.durable_head,
            next_revision_effect_id: $s.next_revision_effect_id,
            revision_effects: $get(&$s.revision_effects),
            revision_effect_frontiers: $get(&$s.revision_effect_frontiers),
            committed_transactions: $get(&$s.committed_transactions),
            retired_retry_keys744: $get(&$s.retired_retry_keys744),
            historical_epoch_anchors: $get(&$s.historical_epoch_anchors),
            migration_complements: $get(&$s.migration_complements),
        }
    };
}
impl DurableRevisionStore {
    pub(super) fn historical_causal_read1319(&self) -> HistoricalCausalRead1319<'_> {
        causal_history_authority1319!(self, HistoricalCausalRead1319, std::convert::identity)
    }
    pub(super) fn pin_historical_causal1319(&self) -> HistoricalCausalPin1319 {
        causal_history_authority1319!(self, HistoricalCausalPin1319, Clone::clone)
    }
}
impl HistoricalCausalPin1319 {
    pub(super) fn read(&self) -> HistoricalCausalRead1319<'_> {
        causal_history_authority1319!(self, HistoricalCausalRead1319, std::convert::identity)
    }
    pub(super) fn root(&self) -> RevisionId {
        self.causal_coverage_root
    }
}
impl HistoricalCausalRead1319<'_> {
    pub(super) fn certify_row_local_checked_archive1452(
        &self,
        original: &BTreeMap<RevisionEffectId, Vec<u8>>,
    ) -> Result<usize, DurabilityError> {
        let mut count = 0usize;
        for (&effect_id, bytes) in original {
            let closure = PortableHistoricalEpochClosure::decode(bytes)?;
            let anchor =
                self.historical_epoch_anchors
                    .get(&effect_id)
                    .ok_or(DurabilityError::Protocol {
                        offset: 0,
                        reason: "RowLocal archive effect lacks a source anchor",
                    })?;
            let record =
                self.revision_effects
                    .get(&effect_id)
                    .ok_or(DurabilityError::Protocol {
                        offset: 0,
                        reason: "RowLocal archive effect lacks a causal record",
                    })?;
            let DurableTransactionIntent::SchemaMigration {
                program,
                migration_complement,
                ..
            } = &record.intent
            else {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "RowLocal archive effect is not a migration",
                });
            };
            let has_query = program.relation_rewrites().iter().any(|rewrite| {
                matches!(
                    rewrite,
                    kernel_transport::MigrationRelationRewrite::Query(_)
                )
            });
            let mut expected = program
                .relation_rewrites()
                .iter()
                .filter_map(|rewrite| match rewrite {
                    kernel_transport::MigrationRelationRewrite::Rows(rows) => {
                        Some((rows.target_relation, rows.source_relation))
                    }
                    kernel_transport::MigrationRelationRewrite::Query(_) => None,
                })
                .collect::<Vec<_>>();
            if expected.is_empty() {
                continue;
            }
            if !migration_complement.allows_native_forward_archive1042()
                || anchor.source_revision != record.source_revision
                || anchor.source_schema != migration_complement.source_schema
                || closure.generation != anchor.generation
                || record.validate_identity().is_err()
            {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "RowLocal archive lacks an exact retained source identity",
                });
            }
            expected.sort_unstable();
            if expected.windows(2).any(|two| two[0] == two[1]) {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "RowLocal archive has repeated target relation",
                });
            }
            let mut current = closure.checkpoint.id();
            let mut migration = None;
            for committed in closure.recovery_scan.committed() {
                let candidate = &committed.descriptor;
                if candidate.source_revision != current
                    || candidate.target_revision <= candidate.source_revision
                {
                    return Err(DurabilityError::Protocol {
                        offset: 0,
                        reason: "RowLocal source archive has discontinuous WAL chronology",
                    });
                }
                let effect = candidate
                    .revision_effect_id
                    .and_then(|id| self.revision_effects.get(&id))
                    .ok_or(DurabilityError::Protocol {
                        offset: 0,
                        reason: "RowLocal archive WAL step lacks causal identity",
                    })?;
                if effect.validate_identity().is_err()
                    || effect.source_revision != candidate.source_revision
                    || effect.target_revision != candidate.target_revision
                    || effect.transaction_epoch != candidate.idempotency_epoch
                    || effect.transaction_id != candidate.transaction_id
                    || effect.intent != candidate.intent
                    || effect.change != candidate.change
                {
                    return Err(DurabilityError::Protocol {
                        offset: 0,
                        reason: "RowLocal archive WAL chronology differs from causal ledger",
                    });
                }
                current = candidate.target_revision;
                if current == record.target_revision {
                    migration = Some(candidate);
                    break;
                }
            }
            let migration = migration.ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "RowLocal source archive omits its migration cutover",
            })?;
            if migration.revision_effect_id != Some(effect_id)
                || migration.source_revision != anchor.source_revision
                || migration.target_revision != record.target_revision
                || migration.intent != record.intent
                || migration.change != record.change
            {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "RowLocal source archive migration differs from causal ledger",
                });
            }
            let image =
                migration
                    .physical_transition
                    .as_ref()
                    .ok_or(DurabilityError::Protocol {
                        offset: 0,
                        reason: "RowLocal source archive lacks native physical migration",
                    })?;
            let actual = image
                .row_local_preimages718
                .iter()
                .map(|proof| (proof.target_relation, proof.source_relation))
                .collect::<Vec<_>>();
            if image.incremental
                || image.validate().is_err()
                || (has_query && !image.source_issued_query722)
                || image.source_revision != anchor.source_revision
                || image.target_revision != record.target_revision
                || image.target_schema_revision != program.target().schema.revision
                || expected != actual
                || image.row_local_preimages718.iter().any(|proof| {
                    proof.source_next_occurrence_slot719.is_none()
                        || image
                            .relations
                            .binary_search_by_key(&proof.target_relation, |relation| {
                                relation.relation
                            })
                            .is_err()
                })
            {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "RowLocal source archive lacks complete native B1 preimages",
                });
            }
            if !program.field_rewrites().is_empty() {
                let material = closure.material()?;
                let records = self
                    .revision_transition_records_back_to(
                        self.causal_coverage_root,
                        self.durable_head,
                    )?
                    .ok_or(DurabilityError::Protocol {
                        offset: 0,
                        reason: "combined RowLocal archive lacks a complete causal chain",
                    })?;
                let exact_inverse = records.iter().any(|inverse| {
                    let DurableTransactionIntent::MixedRevision {
                        client_guard_digest: Some(guard),
                        ..
                    } = &inverse.intent
                    else {
                        return false;
                    };
                    inverse.source_revision == record.target_revision
                        && super::migration_history::allows_native_epoch_mixed_checkpoint865(
                            Some(&material),
                            inverse,
                            &records,
                            *guard,
                        )
                });
                if !exact_inverse {
                    return Err(DurabilityError::Protocol {
                        offset: 0,
                        reason: "combined RowLocal/field migration has no exact original WAL inverse",
                    });
                }
            }
            count += 1;
        }
        if count == 0 {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "historical archive contains no certified RowLocal cutover",
            });
        }
        Ok(count)
    }

    pub(super) fn certify_query_checked_archive1452(
        &self,
        original: &BTreeMap<RevisionEffectId, Vec<u8>>,
    ) -> Result<usize, DurabilityError> {
        let mut count = 0usize;
        for (&effect_id, bytes) in original {
            let closure = PortableHistoricalEpochClosure::decode(bytes)?;
            let anchor =
                self.historical_epoch_anchors
                    .get(&effect_id)
                    .ok_or(DurabilityError::Protocol {
                        offset: 0,
                        reason: "Query source archive has no source anchor",
                    })?;
            let record =
                self.revision_effects
                    .get(&effect_id)
                    .ok_or(DurabilityError::Protocol {
                        offset: 0,
                        reason: "Query source archive has no causal record",
                    })?;
            let DurableTransactionIntent::SchemaMigration {
                program,
                migration_complement,
                ..
            } = &record.intent
            else {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "Query source archive effect is not a migration",
                });
            };
            let query_targets = program
                .relation_rewrites()
                .iter()
                .filter_map(|rewrite| match rewrite {
                    kernel_transport::MigrationRelationRewrite::Query(query) => {
                        Some(query.target_relation)
                    }
                    _ => None,
                })
                .collect::<Vec<_>>();
            if query_targets.is_empty() {
                continue;
            }
            if !program.field_rewrites().is_empty()
                || !migration_complement.allows_native_forward_archive1042()
                || anchor.source_revision != record.source_revision
                || anchor.source_schema != migration_complement.source_schema
                || closure.generation != anchor.generation
                || record.validate_identity().is_err()
            {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "Query historical source is not a pure eligible native forward migration",
                });
            }
            let mut targets = query_targets;
            targets.sort_unstable();
            if targets.windows(2).any(|two| two[0] == two[1]) {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "Query source archive has repeated target relation",
                });
            }
            let mut current = closure.checkpoint.id();
            let mut migration = None;
            for committed in closure.recovery_scan.committed() {
                let candidate = &committed.descriptor;
                if candidate.source_revision != current || candidate.target_revision <= current {
                    return Err(DurabilityError::Protocol {
                        offset: 0,
                        reason: "Query source archive has discontinuous WAL chronology",
                    });
                }
                let effect = candidate
                    .revision_effect_id
                    .and_then(|id| self.revision_effects.get(&id))
                    .ok_or(DurabilityError::Protocol {
                        offset: 0,
                        reason: "Query source archive step has no causal identity",
                    })?;
                if effect.validate_identity().is_err()
                    || effect.source_revision != candidate.source_revision
                    || effect.target_revision != candidate.target_revision
                    || effect.transaction_epoch != candidate.idempotency_epoch
                    || effect.transaction_id != candidate.transaction_id
                    || effect.intent != candidate.intent
                    || effect.change != candidate.change
                {
                    return Err(DurabilityError::Protocol {
                        offset: 0,
                        reason: "Query source archive WAL differs from causal ledger",
                    });
                }
                current = candidate.target_revision;
                if current == record.target_revision {
                    migration = Some(candidate);
                    break;
                }
            }
            let migration = migration.ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "Query source archive is missing its migration cutover",
            })?;
            if migration.revision_effect_id != Some(effect_id)
                || migration.source_revision != anchor.source_revision
                || migration.target_revision != record.target_revision
                || migration.intent != record.intent
                || migration.change != record.change
            {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "Query source archive migration differs from causal ledger",
                });
            }
            let image =
                migration
                    .physical_transition
                    .as_ref()
                    .ok_or(DurabilityError::Protocol {
                        offset: 0,
                        reason: "Query source archive has no native physical transition",
                    })?;
            let mut expected_rows = program
                .relation_rewrites()
                .iter()
                .filter_map(|rewrite| match rewrite {
                    kernel_transport::MigrationRelationRewrite::Rows(rows) => {
                        Some((rows.target_relation, rows.source_relation))
                    }
                    kernel_transport::MigrationRelationRewrite::Query(_) => None,
                })
                .collect::<Vec<_>>();
            expected_rows.sort_unstable();
            if expected_rows.windows(2).any(|pair| pair[0] == pair[1]) {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "Query source archive has duplicate RowLocal target relation",
                });
            }
            let actual_rows = image
                .row_local_preimages718
                .iter()
                .map(|proof| (proof.target_relation, proof.source_relation))
                .collect::<Vec<_>>();
            if image.incremental
                || !image.source_issued_query722
                || image.validate().is_err()
                || image.source_revision != record.source_revision
                || image.target_revision != record.target_revision
                || image.target_schema_revision != program.target().schema.revision
                || expected_rows != actual_rows
                || image
                    .row_local_preimages718
                    .iter()
                    .any(|proof| proof.source_next_occurrence_slot719.is_none())
                || targets.iter().any(|target| {
                    image
                        .relations
                        .binary_search_by_key(target, |entry| entry.relation)
                        .is_err()
                })
            {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "Query historical source has no complete native target images",
                });
            }
            count += 1;
        }
        if count == 0 {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "historical archive has no certified Query cutover",
            });
        }
        Ok(count)
    }

    pub(super) fn certified_checked_epoch_material1452(
        &self,
        original: &BTreeMap<RevisionEffectId, Vec<u8>>,
        effect_id: RevisionEffectId,
    ) -> Result<HistoricalEpochMaterial, DurabilityError> {
        let bytes = original.get(&effect_id).ok_or(DurabilityError::Protocol {
            offset: 0,
            reason: "archived physical source lacks selected migration effect",
        })?;
        let closure = PortableHistoricalEpochClosure::decode(bytes)?;
        let anchor =
            self.historical_epoch_anchors
                .get(&effect_id)
                .ok_or(DurabilityError::Protocol {
                    offset: 0,
                    reason: "archived physical source lacks a causal anchor",
                })?;
        if closure.effect_id != effect_id
            || closure.generation != anchor.generation
            || (closure.checkpoint.id() != anchor.source_revision
                && !closure
                    .recovery_scan
                    .committed()
                    .iter()
                    .any(|commit| commit.descriptor.target_revision == anchor.source_revision))
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "archived physical closure conflicts with source anchor",
            });
        }
        closure.material()
    }

    pub(super) fn revision_transition_records_back_to(
        &self,
        source: RevisionId,
        head: RevisionId,
    ) -> Result<
        Option<Vec<std::sync::Arc<crate::domain::DurableRevisionEffectRecord>>>,
        DurabilityError,
    > {
        super::causal_ledger::CausalHistoryRead1237 {
            effects: self.revision_effects,
            frontiers: self.revision_effect_frontiers,
            coverage_root: self.causal_coverage_root,
        }
        .revision_transition_records_back_to_in1053(source, head, std::alloc::Global)
    }

    pub(super) fn normalize_composed_relation_migration_source1048(
        &self,
        effect_id: RevisionEffectId,
        material: &HistoricalEpochMaterial,
    ) -> Result<HistoricalEpochMaterial, DurabilityError> {
        let mut closure = PortableHistoricalEpochClosure::from_material(effect_id, material);
        let root = self.causal_coverage_root;
        let head = closure.recovery_scan.durable_revision();
        let metadata = &mut closure.metadata;
        metadata.revision_effects = self
            .revision_effects
            .iter()
            .filter(|(_, effect)| effect.source_revision >= root && effect.target_revision <= head)
            .map(|(id, effect)| (*id, effect.clone()))
            .collect();
        metadata.revision_effect_frontiers = self
            .revision_effect_frontiers
            .iter()
            .filter(|(revision, _)| **revision >= root && **revision <= head)
            .map(|(revision, frontier)| (*revision, frontier.clone()))
            .collect();
        metadata.committed_transactions = self
            .committed_transactions
            .iter()
            .filter(|(_, entry)| entry.target_revision() > root && entry.target_revision() <= head)
            .map(|(key, entry)| (*key, entry.clone()))
            .collect();
        metadata.retired_retry_keys744 = self.retired_retry_keys744.clone();
        metadata.historical_epoch_anchors = self
            .historical_epoch_anchors
            .iter()
            .filter(|(id, _)| metadata.revision_effects.contains_key(id))
            .map(|(id, anchor)| (*id, *anchor))
            .collect();
        let count = metadata.historical_epoch_anchors.len();
        if count > self.migration_complements.len() {
            return Err(corruption(
                "composed relation source omits migration complement",
            ));
        }
        metadata.migration_complements = self
            .migration_complements
            .iter()
            .take(count)
            .cloned()
            .collect();
        metadata.next_revision_effect_id = self.next_revision_effect_id;
        self.certify_boundary_normalized_closure_prefix1046(&closure, root)?;
        closure.into_material()
    }

    pub(super) fn certify_boundary_normalized_closure_prefix1046(
        &self,
        source: &PortableHistoricalEpochClosure,
        root: RevisionId,
    ) -> Result<(), DurabilityError> {
        if source.checkpoint.id() > root {
            self.certify_published_postcut_source1046(source, root)
        } else {
            self.certify_boundary_normalized_closure_at1046(
                source,
                root,
                source.recovery_scan.durable_revision(),
            )
        }
    }

    fn certify_published_postcut_source1046(
        &self,
        source: &PortableHistoricalEpochClosure,
        root: RevisionId,
    ) -> Result<(), DurabilityError> {
        let invalid = || DurabilityError::Protocol {
            offset: 0,
            reason: "post-cut historical source differs from sanitized causal lineage",
        };
        let base = source.checkpoint.id();
        let head = source.recovery_scan.durable_revision();
        let metadata = &source.metadata;
        let scan = &source.recovery_scan;
        let anchor = self
            .historical_epoch_anchors
            .get(&source.effect_id)
            .ok_or_else(invalid)?;
        let effect = self
            .revision_effects
            .get(&source.effect_id)
            .ok_or_else(invalid)?;
        let chain = self
            .revision_transition_records_back_to(base, head)?
            .ok_or_else(invalid)?;
        if base <= root
            || base > anchor.source_revision
            || head < effect.target_revision
            || head > self.durable_head
            || source.generation != anchor.generation
            || scan.base_revision() != base
            || scan.tail_status() != &TailStatus::Clean
            || !scan.unresolved_prepares().is_empty()
            || !scan.replication_authority_frames().is_empty()
            || metadata.causal_coverage_root != Some(root)
            || metadata.historical_generation_capsule660.is_some()
            || metadata.early_source687.is_some()
            || metadata.retained_portable_checkpoint817.is_some()
            || metadata.checkpoint_realization.is_some()
            || !metadata.checkpoint_adoptions568.is_empty()
            || metadata
                .physical_checkpoint
                .as_ref()
                .is_none_or(|physical| {
                    physical.revision != base
                        || physical.schema_revision != source.checkpoint.semantic_revision().schema
                        || physical.validate().is_err()
                        || metadata
                            .causal_checkpoint416
                            .as_ref()
                            .is_some_and(|causal| {
                                causal
                                    .certify_required_coverage416(
                                        physical,
                                        &metadata.materializations,
                                        source.checkpoint.semantic_context(),
                                    )
                                    .is_err()
                            })
                })
            || &metadata.retired_retry_keys744 != self.retired_retry_keys744
            || metadata.revision_effects.len()
                != self
                    .revision_effects
                    .values()
                    .filter(|effect| effect.target_revision <= base)
                    .count()
            || metadata.revision_effect_frontiers.len()
                != self
                    .revision_effect_frontiers
                    .keys()
                    .filter(|revision| **revision <= base)
                    .count()
            || metadata.revision_effects.iter().any(|(id, effect)| {
                effect.source_revision < root
                    || effect.target_revision > base
                    || self.revision_effects.get(id) != Some(effect)
            })
            || metadata
                .revision_effect_frontiers
                .iter()
                .any(|(revision, ids)| {
                    *revision < root
                        || *revision > base
                        || self.revision_effect_frontiers.get(revision) != Some(ids)
                })
            || metadata.historical_epoch_anchors.len()
                != self
                    .historical_epoch_anchors
                    .keys()
                    .filter(|id| {
                        self.revision_effects
                            .get(id)
                            .is_some_and(|effect| effect.target_revision <= base)
                    })
                    .count()
            || metadata
                .historical_epoch_anchors
                .iter()
                .any(|(id, anchor)| self.historical_epoch_anchors.get(id) != Some(anchor))
            || metadata
                .committed_transactions
                .iter()
                .any(|(key, committed)| {
                    committed.target_revision() > base
                        || self.committed_transactions.get(key) != Some(committed)
                })
            || scan
                .committed_transactions()
                .iter()
                .any(|(key, committed)| self.committed_transactions.get(key) != Some(committed))
            || scan.committed().len() != chain.len()
            || scan
                .committed()
                .iter()
                .zip(chain.iter().rev())
                .any(|(commit, effect)| {
                    let descriptor = &commit.descriptor;
                    descriptor.revision_effect_id != Some(effect.id)
                        || descriptor.source_revision != effect.source_revision
                        || descriptor.target_revision != effect.target_revision
                        || descriptor.transaction_id != effect.transaction_id
                        || descriptor.idempotency_epoch != effect.transaction_epoch
                        || descriptor.intent != effect.intent
                        || descriptor.change.canonical_causal_projection() != effect.change
                })
        {
            return Err(invalid());
        }
        let later = self
            .revision_effects
            .values()
            .filter(|effect| {
                effect.target_revision > base
                    && matches!(
                        effect.intent,
                        DurableTransactionIntent::SchemaMigration { .. }
                    )
            })
            .count();
        if self
            .migration_complements
            .len()
            .checked_sub(later)
            .is_none_or(|len| {
                !metadata
                    .migration_complements
                    .iter()
                    .eq(self.migration_complements.iter().take(len))
            })
        {
            return Err(invalid());
        }
        super::causal_ledger::validate_revision_effect_state(
            root,
            &metadata.revision_effects,
            &metadata.revision_effect_frontiers,
        )?;
        Ok(())
    }

    fn certify_boundary_normalized_closure_at1046(
        &self,
        source: &PortableHistoricalEpochClosure,
        root: RevisionId,
        head: RevisionId,
    ) -> Result<(), DurabilityError> {
        let invalid = || DurabilityError::Protocol {
            offset: 0,
            reason: "retained historical closure contains authority outside its causal boundary",
        };
        let metadata = &source.metadata;
        if head <= root
            || head > self.durable_head
            || source.checkpoint.id() != root
            || source.recovery_scan.base_revision() != root
            || source.recovery_scan.durable_revision() != head
            || source.recovery_scan.tail_status() != &TailStatus::Clean
            || !source.recovery_scan.unresolved_prepares().is_empty()
            || !source
                .recovery_scan
                .replication_authority_frames()
                .is_empty()
            || metadata.causal_coverage_root != Some(root)
            || metadata.early_source687.is_some()
            || metadata.historical_generation_capsule660.is_some()
            || metadata.causal_checkpoint416.is_some()
            || !metadata.checkpoint_adoptions568.is_empty()
            || metadata.checkpoint_realization.is_some()
            || metadata.physical_checkpoint.as_ref().is_none_or(|image| {
                image.revision != root
                    || image.schema_revision != source.checkpoint.semantic_revision().schema
                    || image.validate().is_err()
            })
            || metadata.revision_effects.len()
                != self
                    .revision_effects
                    .values()
                    .filter(|effect| {
                        effect.source_revision >= root && effect.target_revision <= head
                    })
                    .count()
            || metadata.revision_effect_frontiers.len()
                != self
                    .revision_effect_frontiers
                    .keys()
                    .filter(|revision| **revision >= root && **revision <= head)
                    .count()
            || metadata.historical_epoch_anchors.len()
                != self
                    .historical_epoch_anchors
                    .values()
                    .filter(|anchor| {
                        anchor.source_revision >= root
                            && self
                                .revision_effects
                                .get(&anchor.effect_id)
                                .is_some_and(|effect| effect.target_revision <= head)
                    })
                    .count()
            || metadata.committed_transactions.len()
                != self
                    .committed_transactions
                    .values()
                    .filter(|committed| {
                        committed.shared_effect().is_some_and(|effect| {
                            effect.source_revision >= root && effect.target_revision <= head
                        })
                    })
                    .count()
            || metadata.retired_retry_keys744
                != self
                    .retired_retry_keys744
                    .iter()
                    .copied()
                    .chain(
                        self.revision_effects
                            .values()
                            .filter(|effect| effect.source_revision < root)
                            .map(|effect| {
                                crate::domain::DurableTransactionKey::new(
                                    effect.transaction_epoch,
                                    effect.transaction_id,
                                )
                            }),
                    )
                    .collect::<crate::store::RetiredRetryKeysH0008>()
            || metadata.revision_effect_frontiers.get(&root)
                != self.revision_effect_frontiers.get(&root)
            || metadata
                .revision_effect_frontiers
                .iter()
                .any(|(revision, ids)| {
                    *revision < root
                        || *revision > head
                        || self.revision_effect_frontiers.get(revision) != Some(ids)
                })
            || metadata.revision_effects.iter().any(|(id, effect)| {
                effect.source_revision < root
                    || effect.target_revision > head
                    || self.revision_effects.get(id) != Some(effect)
            })
            || metadata
                .historical_epoch_anchors
                .iter()
                .any(|(id, anchor)| {
                    anchor.source_revision < root
                        || self.historical_epoch_anchors.get(id) != Some(anchor)
                        || self
                            .revision_effects
                            .get(id)
                            .is_none_or(|effect| effect.target_revision > head)
                })
            || metadata
                .committed_transactions
                .iter()
                .any(|(key, committed)| {
                    self.committed_transactions.get(key).is_none_or(|source| {
                        source != committed
                            || source.target_revision() <= root
                            || source.target_revision() > head
                            || source.shared_effect().is_none_or(|effect| {
                                effect.source_revision < root
                                    || self
                                        .revision_effects
                                        .get(&effect.id)
                                        .is_none_or(|original| original.as_ref() != effect.as_ref())
                            })
                    })
                })
            || source
                .recovery_scan
                .committed_transactions()
                .iter()
                .any(|(key, committed)| {
                    self.committed_transactions.get(key) != Some(committed)
                        || committed.target_revision() <= root
                        || committed.target_revision() > head
                })
            || source.recovery_scan.committed().iter().any(|commit| {
                let descriptor = &commit.descriptor;
                descriptor.source_revision < root
                    || descriptor.target_revision > head
                    || descriptor.revision_effect_id.is_none_or(|id| {
                        self.revision_effects.get(&id).is_none_or(|effect| {
                            effect.source_revision != descriptor.source_revision
                                || effect.target_revision != descriptor.target_revision
                                || effect.transaction_id != descriptor.transaction_id
                                || effect.transaction_epoch != descriptor.idempotency_epoch
                                || effect.intent != descriptor.intent
                                || effect.change != descriptor.change
                        })
                    })
            })
        {
            return Err(invalid());
        }
        if self.migration_complements.is_empty() {
            if !metadata.migration_complements.is_empty() {
                return Err(invalid());
            }
        } else {
            let start = self
                .migration_complements
                .iter()
                .position(|step| step.source_schema == source.checkpoint.semantic_revision().schema)
                .ok_or_else(invalid)?;
            let suffix_len = self.migration_complements.len() - start;
            let later_migrations = self
                .revision_effects
                .values()
                .filter(|effect| {
                    effect.target_revision > head
                        && matches!(
                            effect.intent,
                            DurableTransactionIntent::SchemaMigration { .. }
                        )
                })
                .count();
            if suffix_len.checked_sub(later_migrations).is_none_or(|len| {
                !metadata
                    .migration_complements
                    .iter()
                    .eq(self.migration_complements.iter_from(start).take(len))
            }) {
                return Err(invalid());
            }
        }
        super::causal_ledger::validate_revision_effect_state(
            root,
            &metadata.revision_effects,
            &metadata.revision_effect_frontiers,
        )?;
        Ok(())
    }

    pub(super) fn certify_relation_archive1046(
        &self,
        source: &super::portable_history::PortableHistoricalEpochClosure,
        head: RevisionId,
    ) -> Result<(), DurabilityError> {
        let invalid = || DurabilityError::Protocol {
            offset: 0,
            reason: "sanitized relation archive differs from retained causal lineage",
        };
        let root = self.causal_coverage_root;
        let metadata = &source.metadata;
        let scan = &source.recovery_scan;
        let initial_root = self
            .revision_effect_frontiers
            .get(&root)
            .is_some_and(|ids| ids.is_empty());
        let has_replay_proof = metadata.replay_cut_h0001.is_some();
        let certified_retry_root = if let Some(proof) = &metadata.replay_cut_h0001 {
            proof.verify_metadata(metadata).map_err(|_| invalid())?;
            proof
                .verify_checkpoint(
                    source.checkpoint.id(),
                    source.checkpoint.semantic_revision(),
                    source.generation,
                )
                .map_err(|_| invalid())?;
            initial_root && proof.target_revision() == root
        } else {
            false
        };
        let chain = self
            .revision_transition_records_back_to(root, head)?
            .ok_or_else(invalid)?;
        if source.effect_id.0 != 0
            || source.checkpoint.id() != root
            || head > self.durable_head
            || scan.committed().iter().any(|entry| {
                !matches!(
                    entry.descriptor.intent,
                    DurableTransactionIntent::RelationData { .. }
                )
            })
            || scan.base_revision() != root
            || scan.durable_revision() != head
            || scan.tail_status() != &crate::runtime::TailStatus::Clean
            || !scan.unresolved_prepares().is_empty()
            || !scan.replication_authority_frames().is_empty()
            || metadata.causal_coverage_root != Some(root)
            || metadata.early_source687.is_some()
            || metadata.retained_portable_checkpoint817.is_some()
            || metadata.historical_generation_capsule660.is_some()
            || !metadata.historical_epoch_anchors.is_empty()
            || !metadata.migration_complements.is_empty()
            || !metadata.checkpoint_adoptions568.is_empty()
            || metadata.checkpoint_realization.is_some()
            || (!initial_root && !has_replay_proof && metadata.causal_checkpoint416.is_some())
            || metadata.physical_checkpoint.as_ref().is_none_or(|image| {
                image.revision != root
                    || image.schema_revision != source.checkpoint.semantic_revision().schema
                    || image.validate().is_err()
                    || metadata
                        .causal_checkpoint416
                        .as_ref()
                        .is_some_and(|causal| {
                            causal
                                .certify_required_coverage416(
                                    image,
                                    &metadata.materializations,
                                    source.checkpoint.semantic_context(),
                                )
                                .is_err()
                        })
            })
            || &metadata.retired_retry_keys744 != self.retired_retry_keys744
            || metadata.revision_effect_frontiers.get(&root)
                != self.revision_effect_frontiers.get(&root)
            || metadata
                .revision_effect_frontiers
                .iter()
                .any(|(revision, ids)| {
                    *revision < root
                        || *revision > head
                        || self.revision_effect_frontiers.get(revision) != Some(ids)
                })
            || metadata.revision_effects.iter().any(|(id, effect)| {
                effect.source_revision < root
                    || effect.target_revision > head
                    || self.revision_effects.get(id) != Some(effect)
            })
            || metadata
                .committed_transactions
                .iter()
                .any(|(key, committed)| {
                    (committed.target_revision() <= root
                        && (!certified_retry_root || committed.shared_effect().is_some()))
                        || committed.target_revision() > head
                        || self.committed_transactions.get(key) != Some(committed)
                })
            || scan.committed_transactions().len() != chain.len()
            || scan
                .committed_transactions()
                .iter()
                .any(|(key, committed)| self.committed_transactions.get(key) != Some(committed))
            || scan.committed().len() != chain.len()
            || scan
                .committed()
                .iter()
                .zip(chain.iter().rev())
                .any(|(commit, effect)| {
                    let descriptor = &commit.descriptor;
                    descriptor.revision_effect_id != Some(effect.id)
                        || descriptor.source_revision != effect.source_revision
                        || descriptor.target_revision != effect.target_revision
                        || descriptor.transaction_id != effect.transaction_id
                        || descriptor.idempotency_epoch != effect.transaction_epoch
                        || descriptor.intent != effect.intent
                        || descriptor.change.canonical_causal_projection() != effect.change
                })
        {
            return Err(invalid());
        }
        super::causal_ledger::validate_revision_effect_state(
            root,
            &metadata.revision_effects,
            &metadata.revision_effect_frontiers,
        )?;
        Ok(())
    }

    pub(super) fn certify_published_early_source1048(
        &self,
        source: &super::portable_history::PortableHistoricalEpochClosure,
        root: RevisionId,
    ) -> Result<(), DurabilityError> {
        if source.effect_id.0 == 0
            && source.checkpoint.id() == root
            && source.metadata.migration_complements.is_empty()
            && source.recovery_scan.committed().iter().all(|entry| {
                matches!(
                    entry.descriptor.intent,
                    DurableTransactionIntent::RelationData { .. }
                )
            })
        {
            self.certify_relation_archive1046(source, source.recovery_scan.durable_revision())
        } else {
            self.certify_boundary_normalized_closure_prefix1046(source, root)
        }
    }
}
