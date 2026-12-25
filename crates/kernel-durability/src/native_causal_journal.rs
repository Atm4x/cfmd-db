use cfmd_allocator::JournalAllocation;
use std::collections::{BTreeMap, BTreeSet};
type JournalBuffer = Vec<u8, JournalAllocation>;
use std::fs::{self, File, OpenOptions};
use std::io::{BufReader, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use kernel_change::RevisionEffectId;
use kernel_persistent::PersistentVecWithPage;
use kernel_types::RevisionId;
use sha2::{Digest, Sha256};

use crate::binary_codec::{Cursor, crc32c};
use crate::binary_codec::{push_len, push_u128};
use crate::descriptor::DurableRevisionDescriptor;
use crate::domain::{
    DurableCommittedTransaction, DurableRevisionEffectRecord, DurableTransactionKey,
};
use crate::runtime::{
    CommittedRevision, DurabilityError, DurableCommitReceipt, DurablePrepareToken, RecoveryScan,
    TailStatus,
};
use crate::storage_encryption::{StorageAeadCodec, StorageEncryptionDomain, StorageNonceSequence};
use crate::wal_payload::{
    IntentSealRecord, append_prepare_payload1036, decode_intent_seal_payload,
    decode_prepare_abort_payload, decode_prepare_payload, encode_intent_seal_payload,
    encode_prepare_abort_payload, encode_prepare_payload,
};

const MAGIC: &[u8; 4] = b"CFNA";
const VERSION: u16 = 9;
const HEADER_LEN: usize = 64;
const MAX_RECORD: usize = 64 * 1024 * 1024;
const MAX_RECORDS: usize = 1_000_000;
const MAX_GROUP: usize = 1024;
// Native publication now appends to fixed pages; rotation of a page cannot
// relocate the entire previously committed prefix under the writer fence.
const COMMIT_PAGE1501: usize = 64;
type NativeCommitPages1501<T> = PersistentVecWithPage<T, COMMIT_PAGE1501>;
// Retain small/medium scan scratch only; a large record must not pin its
// maximum capacity while subsequent small records retain their decoded owners.
const SCAN_SCRATCH_RETAIN1080: usize = 1024 * 1024;
fn resize_scan_scratch1080(record: &mut JournalBuffer, size: usize) {
    if size <= SCAN_SCRATCH_RETAIN1080 && record.capacity() > SCAN_SCRATCH_RETAIN1080 {
        *record = JournalBuffer::new_in(JournalAllocation);
    }
    record.resize(size, 0);
}
const DOMAIN: &[u8] = b"CFMD-NATIVE-CAUSAL-APPEND-v4\0";
mod extent1092;
mod migration_graph1096;
pub use migration_graph1096::MigrationExtentReuse1093;
use migration_graph1096::{
    EncodedGraph1096, MigrationGraphRoot1096, Ordinals, decode_carried_graph1096,
    encode_carried_graph1096, encode_graph1096, graph_checksum1096, pack_aad1093, read_graph1096,
};
const CARRIED_TYPED_PREPARE1096: u8 = 9;
// A private checkpoint staging extent is not a migration extent and can never
// be referenced by PREPARE. Its payload is not part of the semantic WAL.
const CHECKPOINT_STAGE_H0011: u8 = 10;
const REPREPARE1153: u8 = 11;
const REPREPARE_BODY1153: usize = 8 + 46 + 16;

fn reprepare_body1153(token: DurablePrepareToken, effect: RevisionEffectId) -> JournalBuffer {
    let mut body = JournalBuffer::with_capacity_in(REPREPARE_BODY1153, JournalAllocation);
    body.extend_from_slice(&token.target_revision().raw().to_le_bytes());
    body.extend_from_slice(&encode_prepare_abort_payload(token));
    body.extend_from_slice(&effect.0.to_le_bytes());
    body
}
const MAX_CHECKPOINT_STAGE_H0011: u64 = (1u64 << 44) + 4096;
use crate::store::ReplayCutScratchDebtH0012;

#[cfg(all(feature = "test-crash697", target_os = "linux"))]
pub(crate) fn checkpoint_stage_crash_requested_h0012(point: u8) -> bool {
    std::env::var("CFMD_H0012_STAGE_CRASH")
        .ok()
        .and_then(|v| v.parse::<u8>().ok())
        == Some(point)
        && std::env::var_os("CFMD_H0002_MARKER").is_some()
}

#[cfg(all(feature = "test-crash697", target_os = "linux"))]
pub(crate) fn checkpoint_stage_crash_h0012(point: u8) -> std::io::Result<()> {
    if !checkpoint_stage_crash_requested_h0012(point) {
        return Ok(());
    }
    let marker = PathBuf::from(std::env::var_os("CFMD_H0002_MARKER").expect("crash marker"));
    let pending = marker.with_extension("pending-h0012");
    let mut file = File::create(&pending)?;
    write!(file, "{point}")?;
    file.sync_all()?;
    drop(file);
    fs::rename(pending, marker)?;
    let started = std::time::Instant::now();
    while started.elapsed() < std::time::Duration::from_secs(60) {
        std::thread::park_timeout(std::time::Duration::from_secs(1));
    }
    Err(std::io::Error::other(
        "H0012 stage SIGKILL was not delivered",
    ))
}

use extent1092::{
    EXTENT_PREPARE1092, EXTENT_RESERVATION1092, Extent1092, ExtentReservation1092,
    MAX_UNREFERENCED_EXTENT_BYTES1092, MIGRATION_EXTENT_CHUNK1092, RegionReader1092,
    extent_body1092, extent_digest1092, extent_reference1092, verify_extent_digest1092,
};

fn record_prefix1036(kind: u8, ordinal: u64) -> JournalBuffer {
    let mut record = JournalBuffer::with_capacity_in(64, JournalAllocation);
    record.push(kind);
    record.extend_from_slice(&ordinal.to_le_bytes());
    record
}

fn prepare_record1036(
    ordinal: u64,
    descriptor: &DurableRevisionDescriptor,
) -> Result<JournalBuffer, DurabilityError> {
    let mut record = record_prefix1036(1, ordinal);
    record.extend_from_slice(&descriptor.target_revision.raw().to_le_bytes());
    append_prepare_payload1036(descriptor, &mut record)?;
    Ok(record)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct NativeMigrationCut1091 {
    generation: u64,
    base: RevisionId,
    head: RevisionId,
    lsn: u64,
    root: [u8; 32],
    encoded_len: usize,
}

impl NativeMigrationCut1091 {
    pub(crate) fn from_state(state: &NativeCausalJournalState) -> Self {
        Self {
            generation: state.generation,
            base: state.base_revision,
            head: state.head,
            lsn: state.next_lsn,
            root: state.root,
            encoded_len: state.encoded_len,
        }
    }

    fn aad(&self) -> [u8; 24] {
        pack_aad1093(self.generation, self.base)
    }
}

/// A nonce reserved from the original WAL's issuer. The sealer is consumed
/// exactly once; discarded candidates burn the nonce, never return it.
pub(crate) struct NativeMigrationSealer1091 {
    cut: NativeMigrationCut1091,
    crypto: Option<(StorageAeadCodec, [u8; 12])>,
    owner: std::sync::Weak<()>,
}

/// Single-use physical-prefix sealer. Rejected candidates burn their nonce.
pub(crate) struct NativeGroupSealer1238 {
    cut: NativeMigrationCut1091,
    crypto: Option<(StorageAeadCodec, [u8; 12])>,
    owner: std::sync::Weak<()>,
}

pub(crate) struct StagedNativeGroup1238 {
    cut: NativeMigrationCut1091,
    owner: std::sync::Weak<()>,
    encrypted: bool,
    members: DecodedNativeGroup1239,
    stored: JournalBuffer,
    new_root: [u8; 32],
    receipts: Vec<DurableCommitReceipt>,
}

impl NativeGroupSealer1238 {
    pub(crate) fn cut(&self) -> NativeMigrationCut1091 {
        self.cut
    }

    pub(crate) fn seal(
        self,
        group: &[(&DurableRevisionDescriptor, &DurableRevisionEffectRecord)],
    ) -> Result<StagedNativeGroup1238, DurabilityError> {
        let started = std::env::var_os("CFMD_FIFO_WAIT1114").map(|_| std::time::Instant::now());
        let (record, receipts) = group_record1036(self.cut.lsn, group)?;
        let members = decode_native_group1238(self.cut.lsn, &record[9..], group.len() * 2)?;
        if members
            .members
            .iter()
            .zip(group)
            .any(|((prepared, effect), (descriptor, expected))| {
                prepared.descriptor.as_ref() != *descriptor || effect != *expected
            })
        {
            return Err(invalid(
                "native group wire roundtrip differs from certified descriptor or effect",
            ));
        }
        let encrypted = self.crypto.is_some();
        let stored = match self.crypto {
            Some((crypto, nonce)) => {
                let aad = single_file_causal_aad_parts1091(
                    self.cut.generation,
                    self.cut.base,
                    self.cut.lsn,
                    &self.cut.root,
                );
                JournalAllocation::adopt(crypto.seal(
                    StorageEncryptionDomain::Wal,
                    nonce,
                    &aad,
                    &record,
                )?)
            }
            None => record,
        };
        if stored.len() > MAX_RECORD {
            return Err(DurabilityError::PayloadTooLarge);
        }
        let new_root = advance(&self.cut.root, &stored);
        if let Some(started) = started {
            eprintln!(
                "CONT1238_GROUP_SEAL members={} bytes={} encrypted={} ns={}",
                members.members.len(),
                stored.len(),
                encrypted,
                started.elapsed().as_nanos()
            );
        }
        Ok(StagedNativeGroup1238 {
            cut: self.cut,
            owner: self.owner,
            encrypted,
            members,
            stored,
            new_root,
            receipts,
        })
    }
}

pub(crate) struct StagedNativeMigration1090 {
    descriptor: Arc<DurableRevisionDescriptor>,
    commit_projection1300: Option<Arc<DurableRevisionEffectRecord>>,
    cut: NativeMigrationCut1091,
    stored: JournalBuffer,
    digest: [u8; 32],
    checksum: u32,
    owner: std::sync::Weak<()>,
    directory: MigrationGraphRoot1096,
    dependencies: Ordinals,
    online: bool,
    chunks1324: usize,
}

// Conditional logical I/O contract: chunks are API write_all calls, not
// physical device operations or scheduling latency. File and allocator
// service, fault-injected paths and extra external freshness are separate.
fn extent_chunks1324(stored: usize, residual: bool) -> Result<usize, DurabilityError> {
    let limit = if residual {
        migration_graph1096::RESIDUAL_STORED_PACK_LIMIT1324
    } else {
        MAX_RECORD
    };
    if stored == 0 || stored > limit {
        return Err(DurabilityError::PayloadTooLarge);
    }
    Ok(stored.div_ceil(MIGRATION_EXTENT_CHUNK1092))
}

pub(crate) struct ReservedNativeMigration1092 {
    stage: StagedNativeMigration1090,
    reservation_lsn: u64,
    written: usize,
    remaining_calls1324: usize,
    synced: bool,
}

// A duplicated descriptor can synchronize this exact inode but has no
// seek, write, WAL publication or generation authority.
pub(crate) struct NativeMigrationSyncPermit1583 {
    file: std::fs::File,
    cut: NativeMigrationCut1091,
    reservation_lsn: u64,
    owner: std::sync::Weak<()>,
    digest: [u8; 32],
    len: usize,
}
pub(crate) struct NativeMigrationSyncReceipt1583 {
    cut: NativeMigrationCut1091,
    reservation_lsn: u64,
    owner: std::sync::Weak<()>,
    digest: [u8; 32],
    len: usize,
    result: std::io::Result<()>,
}
impl NativeMigrationSyncPermit1583 {
    pub(crate) fn synchronize(self) -> NativeMigrationSyncReceipt1583 {
        let _phase = cfmd_allocator::AllocationPhase::start("migration1583_detached_extent_sync");
        let result = crate::store::publication_io_h0009::sync_data(&self.file);
        NativeMigrationSyncReceipt1583 {
            cut: self.cut,
            reservation_lsn: self.reservation_lsn,
            owner: self.owner,
            digest: self.digest,
            len: self.len,
            result,
        }
    }
}

pub(crate) struct SyncedNativeMigration1092 {
    descriptor: Arc<DurableRevisionDescriptor>,
    commit_projection1300: Option<Arc<DurableRevisionEffectRecord>>,
    cut: NativeMigrationCut1091,
    reservation_lsn: u64,
    len: usize,
    digest: [u8; 32],
    checksum: u32,
    owner: std::sync::Weak<()>,
    dependencies: Ordinals,
    reuse: Option<MigrationExtentReuse1093>,
}

impl ReservedNativeMigration1092 {
    pub(crate) fn cut(&self) -> NativeMigrationCut1091 {
        self.stage.cut
    }
    pub(crate) fn online1093(&self) -> bool {
        self.stage.online
    }
    pub(crate) fn finish(self) -> Result<SyncedNativeMigration1092, DurabilityError> {
        if !self.synced || self.written != self.stage.stored.len() || self.remaining_calls1324 != 0
        {
            return Err(invalid("migration extent has not been completely synced"));
        }
        let reuse = self.stage.online.then(|| {
            EncodedGraph1096::reuse(
                self.stage.directory,
                self.reservation_lsn,
                self.stage.owner.clone(),
                self.stage.cut.generation,
            )
        });
        let mut dependencies = self.stage.dependencies;
        dependencies.push(self.reservation_lsn);
        Ok(SyncedNativeMigration1092 {
            descriptor: self.stage.descriptor,
            commit_projection1300: self.stage.commit_projection1300,
            cut: self.stage.cut,
            reservation_lsn: self.reservation_lsn,
            len: self.written,
            digest: self.stage.digest,
            checksum: self.stage.checksum,
            owner: self.stage.owner,
            dependencies,
            reuse,
        })
    }
}

impl SyncedNativeMigration1092 {
    pub(crate) fn descriptor(&self) -> &Arc<DurableRevisionDescriptor> {
        &self.descriptor
    }
    pub(crate) fn take_reuse1093(&mut self) -> Option<MigrationExtentReuse1093> {
        self.reuse.take()
    }
}

impl NativeMigrationSealer1091 {
    #[cfg(test)]
    pub(crate) fn stage(
        self,
        descriptor: DurableRevisionDescriptor,
    ) -> Result<StagedNativeMigration1090, DurabilityError> {
        self.stage_graph1093(descriptor, None, false, false)
    }
    pub(crate) fn stage_graph1093(
        self,
        descriptor: DurableRevisionDescriptor,
        prior: Option<&MigrationExtentReuse1093>,
        online: bool,
        residual: bool,
    ) -> Result<StagedNativeMigration1090, DurabilityError> {
        let prior = prior.filter(|p| {
            online
                && p.generation == self.cut.generation
                && std::sync::Weak::ptr_eq(&p.owner, &self.owner)
        });
        let descriptor = Arc::new(descriptor);
        if residual && prior.is_none() {
            return Err(invalid(
                "residual staging requires a synchronized native prefix",
            ));
        }
        let graph = migration_graph1096::encode_graph_with_limits1113(
            Arc::clone(&descriptor),
            prior,
            residual.then_some(migration_graph1096::ResidualNativeLimits1113::DEFAULT),
        )?;
        let (record, checksum, dependencies, directory) = graph.into_parts();
        let aad = self.cut.aad();
        let stored = {
            let _phase = cfmd_allocator::AllocationPhase::start("migration1091_seal_prepare");
            if let Some((crypto, nonce)) = self.crypto {
                crypto.seal_owned1313(
                    StorageEncryptionDomain::ImmutableObject,
                    nonce,
                    &aad,
                    record,
                )?
            } else {
                record
            }
        };
        if std::env::var_os("CFMD_MIGRATION_TIMING1112").is_some() {
            eprintln!(
                "CONT1112_SEALED_EXTENT stored_bytes={} dependencies={}",
                stored.len(),
                dependencies.len()
            );
        }
        let chunks1324 = extent_chunks1324(stored.len(), residual)?;
        let digest = {
            let _phase = cfmd_allocator::AllocationPhase::start("migration1092_hash_extent");
            extent_digest1092(&stored)
        };
        Ok(StagedNativeMigration1090 {
            descriptor,
            commit_projection1300: None,
            cut: self.cut,
            stored,
            digest,
            checksum,
            owner: self.owner,
            directory,
            dependencies,
            online,
            chunks1324,
        })
    }
}

impl StagedNativeMigration1090 {
    /// Record the full existing native comparison while the stage is still
    /// private and off-turn. No second descriptor or alternate receipt.
    pub(crate) fn with_commit_projection1300(
        mut self,
        effect: Arc<DurableRevisionEffectRecord>,
    ) -> Result<Self, DurabilityError> {
        validate_commit_projection1070(&self.descriptor, &effect)?;
        self.commit_projection1300 = Some(effect);
        Ok(self)
    }
    pub(crate) fn descriptor(&self) -> &DurableRevisionDescriptor {
        &self.descriptor
    }
    pub(crate) fn online1093(&self) -> bool {
        self.online
    }
}

fn validate_commit_projection1070(
    descriptor: &DurableRevisionDescriptor,
    effect: &DurableRevisionEffectRecord,
) -> Result<(), DurabilityError> {
    effect.validate_identity().map_err(invalid)?;
    if !effect.matches_prepare_projection1091(descriptor) {
        return Err(invalid(
            "native COMMIT caller differs from exact PREPARE projection",
        ));
    }
    Ok(())
}

fn append_commit_binding1070(
    record: &mut JournalBuffer,
    effect: &DurableRevisionEffectRecord,
) -> Result<(), DurabilityError> {
    push_u128(record, effect.id.0);
    push_len(record, effect.prerequisites.len())?;
    for prerequisite in &effect.prerequisites {
        push_u128(record, prerequisite.0);
    }
    Ok(())
}

fn serialize_commit_binding1284(
    ordinal: u64,
    token: DurablePrepareToken,
    effect: &DurableRevisionEffectRecord,
) -> Result<JournalBuffer, DurabilityError> {
    let mut record = record_prefix1036(2, ordinal);
    record.extend_from_slice(&token.prepare_lsn().to_le_bytes());
    record.extend_from_slice(&token.prepare_payload_crc32c().to_le_bytes());
    append_commit_binding1070(&mut record, effect)?;
    Ok(record)
}
#[cfg(test)]
fn commit_record1036(
    ordinal: u64,
    token: DurablePrepareToken,
    descriptor: &DurableRevisionDescriptor,
    effect: &DurableRevisionEffectRecord,
) -> Result<JournalBuffer, DurabilityError> {
    validate_commit_projection1070(descriptor, effect)?;
    serialize_commit_binding1284(ordinal, token, effect)
}

fn finish_group_member1036(
    record: &mut JournalBuffer,
    prefix: usize,
) -> Result<(), DurabilityError> {
    let len = record.len() - prefix - 4;
    if record.len() > MAX_RECORD {
        return Err(DurabilityError::PayloadTooLarge);
    }
    let len = u32::try_from(len).map_err(|_| DurabilityError::PayloadTooLarge)?;
    record[prefix..prefix + 4].copy_from_slice(&len.to_le_bytes());
    Ok(())
}

fn group_record1036(
    first: u64,
    group: &[(&DurableRevisionDescriptor, &DurableRevisionEffectRecord)],
) -> Result<(JournalBuffer, Vec<DurableCommitReceipt>), DurabilityError> {
    if group.is_empty() || group.len() > MAX_GROUP {
        return Err(invalid(
            "native atomic group exceeds the bounded transaction count",
        ));
    }
    let mut record = record_prefix1036(6, first);
    record.extend_from_slice(&((group.len() * 2) as u32).to_le_bytes());
    let mut receipts = Vec::with_capacity(group.len());
    let mut ordinal = first;
    for (descriptor, effect) in group {
        let prefix = record.len();
        record.extend_from_slice(&[0; 4]);
        record.push(1);
        record.extend_from_slice(&ordinal.to_le_bytes());
        record.extend_from_slice(&descriptor.target_revision.raw().to_le_bytes());
        let payload = record.len();
        append_prepare_payload1036(descriptor, &mut record)?;
        let checksum = crc32c(&record[payload..]);
        finish_group_member1036(&mut record, prefix)?;
        let prepare_lsn = ordinal;
        ordinal = ordinal
            .checked_add(1)
            .ok_or(DurabilityError::LsnExhausted)?;
        let prefix = record.len();
        record.extend_from_slice(&[0; 4]);
        record.push(2);
        record.extend_from_slice(&ordinal.to_le_bytes());
        record.extend_from_slice(&prepare_lsn.to_le_bytes());
        record.extend_from_slice(&checksum.to_le_bytes());
        validate_commit_projection1070(descriptor, effect)?;
        append_commit_binding1070(&mut record, effect)?;
        finish_group_member1036(&mut record, prefix)?;
        receipts.push(DurableCommitReceipt::from_wal(
            descriptor.target_revision,
            prepare_lsn,
            ordinal,
        ));
        ordinal = ordinal
            .checked_add(1)
            .ok_or(DurabilityError::LsnExhausted)?;
    }
    Ok((record, receipts))
}

fn invalid(reason: &'static str) -> DurabilityError {
    DurabilityError::Protocol { offset: 0, reason }
}

fn corrupted(offset: usize, reason: &'static str) -> DurabilityError {
    DurabilityError::Corruption { offset, reason }
}

fn header(
    generation: u64,
    base: RevisionId,
    first_lsn: u64,
    established: &BTreeSet<RevisionEffectId>,
    encrypted: bool,
) -> Result<[u8; HEADER_LEN], DurabilityError> {
    if generation == 0 || first_lsn == 0 {
        return Err(invalid("native causal journal identity is invalid"));
    }
    let mut bytes = [0u8; HEADER_LEN];
    bytes[..4].copy_from_slice(MAGIC);
    bytes[4..6].copy_from_slice(&VERSION.to_le_bytes());
    bytes[6] = u8::from(encrypted);
    bytes[8..16].copy_from_slice(&generation.to_le_bytes());
    bytes[16..24].copy_from_slice(&base.raw().to_le_bytes());
    bytes[24..32].copy_from_slice(&first_lsn.to_le_bytes());
    bytes[32..64].copy_from_slice(&frontier_digest(established));
    Ok(bytes)
}

fn single_file_causal_aad(state: &NativeCausalJournalState) -> Vec<u8> {
    single_file_causal_aad_parts1091(
        state.generation,
        state.base_revision,
        state.next_lsn,
        &state.root,
    )
}

fn single_file_causal_aad_parts1091(
    generation: u64,
    base: RevisionId,
    lsn: u64,
    root: &[u8; 32],
) -> Vec<u8> {
    let mut aad = b"CFMD-single-file-CFNA-v9\0".to_vec();
    aad.extend_from_slice(&generation.to_le_bytes());
    aad.extend_from_slice(&base.raw().to_le_bytes());
    aad.extend_from_slice(&lsn.to_le_bytes());
    aad.extend_from_slice(root);
    aad
}

fn frontier_digest(established: &BTreeSet<RevisionEffectId>) -> [u8; 32] {
    let mut hash = Sha256::new();
    hash.update(b"CFMD-NATIVE-CAUSAL-CHECKPOINT-FRONTIER-v1\0");
    hash.update((established.len() as u64).to_le_bytes());
    for effect in established {
        hash.update(effect.0.to_le_bytes());
    }
    hash.finalize().into()
}

fn genesis(header: &[u8; HEADER_LEN]) -> [u8; 32] {
    let mut hash = Sha256::new();
    hash.update(DOMAIN);
    hash.update(header);
    hash.finalize().into()
}

fn advance(root: &[u8; 32], payload: &[u8]) -> [u8; 32] {
    let mut hash = Sha256::new();
    hash.update(DOMAIN);
    hash.update(root);
    hash.update(
        u32::try_from(payload.len())
            .expect("bounded native journal record")
            .to_le_bytes(),
    );
    hash.update(payload);
    hash.finalize().into()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct NativePreparedTransition {
    pub(crate) token: DurablePrepareToken,
    pub(crate) descriptor: Arc<DurableRevisionDescriptor>,
    checked_live_projection1300: Option<Arc<DurableRevisionEffectRecord>>,
}

type NativeGroupMembers1238 =
    Vec<(NativePreparedTransition, DurableRevisionEffectRecord), JournalAllocation>;

struct DecodedNativeGroup1239 {
    members: NativeGroupMembers1238,
    keys: Vec<(DurableTransactionKey, usize), JournalAllocation>,
    effects: Vec<(RevisionEffectId, usize), JournalAllocation>,
}

fn prefix_contains1239<T: Ord>(roster: &[(T, usize)], key: &T, before: usize) -> bool {
    roster
        .binary_search_by(|(candidate, _)| candidate.cmp(key))
        .is_ok_and(|index| roster[index].1 < before)
}

fn decode_native_prepare1238(
    lsn: u64,
    body: &[u8],
) -> Result<NativePreparedTransition, DurabilityError> {
    if body.len() < 8 {
        return Err(invalid("native PREPARE target is truncated"));
    }
    let target = RevisionId::new(u64::from_le_bytes(body[..8].try_into().unwrap()));
    let payload = &body[8..];
    let descriptor = decode_prepare_payload(target, payload).map_err(invalid)?;
    let token = DurablePrepareToken::from_wal(
        descriptor.transaction_id,
        descriptor.target_revision,
        descriptor
            .revision_effect_id
            .unwrap_or(RevisionEffectId(descriptor.transaction_id.raw())),
        lsn,
        crc32c(payload),
    );
    Ok(NativePreparedTransition {
        token,
        descriptor: Arc::new(descriptor),
        checked_live_projection1300: None,
    })
}

fn project_native_commit1238(
    prepared: &NativePreparedTransition,
    binding: CommitBinding1080,
) -> Result<DurableRevisionEffectRecord, DurabilityError> {
    let CommitBinding1080 {
        prepare_lsn,
        crc,
        id,
        prerequisites,
    } = binding;
    if prepared.token.prepare_lsn() != prepare_lsn
        || prepared.token.prepare_payload_crc32c() != crc
        || id != prepared.token.revision_effect_id()
        || prerequisites.contains(&id)
    {
        return Err(invalid(
            "native COMMIT effect does not match exact PREPARE and causal frontier",
        ));
    }
    let descriptor = &prepared.descriptor;
    let effect = DurableRevisionEffectRecord {
        atomic_group1213: descriptor.atomic_group1213,
        id,
        prerequisites,
        transaction_epoch: descriptor.idempotency_epoch,
        transaction_id: descriptor.transaction_id,
        intent: descriptor.intent.clone(),
        change: descriptor.change.canonical_causal_projection(),
        source_revision: descriptor.source_revision,
        target_revision: descriptor.target_revision,
    };
    effect.validate_identity().map_err(invalid)?;
    Ok(effect)
}

fn decode_native_group1238(
    first: u64,
    body: &[u8],
    count: usize,
) -> Result<DecodedNativeGroup1239, DurabilityError> {
    if body.len() < 4
        || count < 2
        || count > MAX_GROUP * 2
        || count % 2 != 0
        || u32::from_le_bytes(body[..4].try_into().unwrap()) as usize != count
    {
        return Err(invalid("native atomic group operation count is invalid"));
    }
    first
        .checked_add(count as u64)
        .ok_or(DurabilityError::LsnExhausted)?;
    let mut group = Vec::with_capacity_in(count / 2, JournalAllocation);
    let mut pos = 4;
    let mut lsn = first;
    for _ in 0..count / 2 {
        let prepared = decode_native_prepare1238(lsn, group_member1080(body, &mut pos, lsn, 1)?)?;
        lsn += 1;
        let binding = CommitBinding1080::decode(group_member1080(body, &mut pos, lsn, 2)?)?;
        let effect = project_native_commit1238(&prepared, binding)?;
        group.push((prepared, effect));
        lsn += 1;
    }
    if pos != body.len() {
        return Err(invalid(
            "native atomic group has trailing bytes or leaked PREPARE",
        ));
    }
    let mut keys = Vec::with_capacity_in(group.len(), JournalAllocation);
    let mut effects = Vec::with_capacity_in(group.len(), JournalAllocation);
    for (index, (_, effect)) in group.iter().enumerate() {
        keys.push((
            DurableTransactionKey::new(effect.transaction_epoch, effect.transaction_id),
            index,
        ));
        effects.push((effect.id, index));
    }
    keys.sort_unstable();
    effects.sort_unstable();
    if keys.windows(2).any(|pair| pair[0].0 == pair[1].0)
        || effects.windows(2).any(|pair| pair[0].0 == pair[1].0)
    {
        return Err(invalid(
            "native atomic group repeats a transaction key or effect id",
        ));
    }
    Ok(DecodedNativeGroup1239 {
        members: group,
        keys,
        effects,
    })
}

struct CommitBinding1080 {
    prepare_lsn: u64,
    crc: u32,
    id: RevisionEffectId,
    prerequisites: BTreeSet<RevisionEffectId>,
}

impl CommitBinding1080 {
    fn decode(body: &[u8]) -> Result<Self, DurabilityError> {
        if body.len() < 12 {
            return Err(invalid("native COMMIT reference is truncated"));
        }
        let prepare_lsn = u64::from_le_bytes(body[..8].try_into().unwrap());
        let crc = u32::from_le_bytes(body[8..12].try_into().unwrap());
        let mut cursor = Cursor::new(&body[12..]);
        let id = RevisionEffectId(cursor.u128().map_err(invalid)?);
        let count = cursor.len().map_err(invalid)?;
        let mut prerequisites = BTreeSet::new();
        let mut previous = None;
        for _ in 0..count {
            let prerequisite = RevisionEffectId(cursor.u128().map_err(invalid)?);
            if previous.is_some_and(|prior| prior >= prerequisite) {
                return Err(invalid(
                    "causal prerequisites are not strictly sorted and unique",
                ));
            }
            previous = Some(prerequisite);
            prerequisites.insert(prerequisite);
        }
        cursor.finish().map_err(invalid)?;
        Ok(Self {
            prepare_lsn,
            crc,
            id,
            prerequisites,
        })
    }
}

fn group_member1080<'a>(
    body: &'a [u8],
    pos: &mut usize,
    lsn: u64,
    kind: u8,
) -> Result<&'a [u8], DurabilityError> {
    if body.len().saturating_sub(*pos) < 4 {
        return Err(invalid("native atomic group member length is truncated"));
    }
    let size = u32::from_le_bytes(body[*pos..*pos + 4].try_into().unwrap()) as usize;
    *pos += 4;
    if size < 9 || size > MAX_RECORD || body.len().saturating_sub(*pos) < size {
        return Err(invalid("native atomic group member is truncated"));
    }
    let member = &body[*pos..*pos + size];
    *pos += size;
    if member[0] != kind {
        return Err(invalid(
            "native atomic group must alternate PREPARE and COMMIT",
        ));
    }
    if u64::from_le_bytes(member[1..9].try_into().unwrap()) != lsn {
        return Err(invalid(
            "native causal journal record LSN is not contiguous",
        ));
    }
    if lsn == u64::MAX {
        return Err(DurabilityError::LsnExhausted);
    }
    Ok(&member[9..])
}

#[derive(Debug)]
enum NativeCausalOperation {
    Prepare(NativePreparedTransition),
    Reprepare1153 {
        prior_lsn: u64,
        prepared: NativePreparedTransition,
    },
    ReserveExtent(ExtentReservation1092),
    ReserveCheckpointStageH0011(usize),
    PrepareExtent {
        prepared: NativePreparedTransition,
        reservations: Ordinals,
    },
    Commit {
        prepare_lsn: u64,
        effect: Arc<DurableRevisionEffectRecord>,
        // Live caller's original payload was compared to the independently
        // decoded exact PREPARE before constructing this operation.
        coalesce_exact_live1704: bool,
    },
    Abort(u64),
    Authority(Vec<u8>),
    Seal(IntentSealRecord),
    AtomicGroup(Vec<(NativePreparedTransition, DurableRevisionEffectRecord), JournalAllocation>),
}

#[derive(Debug, Clone)]
pub(crate) struct NativeCausalJournalState {
    pub(crate) generation: u64,
    pub(crate) base_revision: RevisionId,
    pub(crate) head: RevisionId,
    pub(crate) next_lsn: u64,
    pub(crate) root: [u8; 32],
    pub(crate) physical_prefix_roots: BTreeMap<u64, [u8; 32]>,
    pub(crate) prepares: BTreeMap<u64, NativePreparedTransition>,
    prepared_keys: BTreeMap<DurableTransactionKey, u64>,
    prepared_targets: BTreeSet<RevisionId>,
    committed_keys: BTreeMap<DurableTransactionKey, usize>,
    sealed_keys: BTreeSet<DurableTransactionKey>,
    pub(crate) committed: NativeCommitPages1501<Arc<DurableRevisionEffectRecord>>,
    pub(crate) committed_bindings: NativeCommitPages1501<CommittedRevision>,
    pub(crate) authority_frames: Vec<Vec<u8>>,
    pub(crate) seals: Vec<IntentSealRecord>,
    known_effects: BTreeSet<RevisionEffectId>,
    last_effect: Option<RevisionEffectId>,
    initial_frontier: BTreeSet<RevisionEffectId>,
    records: usize,
    encoded_len: usize,
    extents1092: BTreeMap<u64, Extent1092>,
    unreferenced_extent_bytes1092: usize,
    checkpoint_stages_h0011: BTreeMap<u64, usize>,
    checkpoint_stage_bytes_h0012: usize,
}

impl NativeCausalJournalState {
    fn new(
        generation: u64,
        base_revision: RevisionId,
        first_lsn: u64,
        header: &[u8; HEADER_LEN],
        established: &BTreeSet<RevisionEffectId>,
    ) -> Self {
        Self {
            generation,
            base_revision,
            head: base_revision,
            next_lsn: first_lsn,
            root: genesis(header),
            physical_prefix_roots: BTreeMap::from([(first_lsn - 1, genesis(header))]),
            prepares: BTreeMap::new(),
            prepared_keys: BTreeMap::new(),
            prepared_targets: BTreeSet::new(),
            committed_keys: BTreeMap::new(),
            sealed_keys: BTreeSet::new(),
            committed: Default::default(),
            committed_bindings: Default::default(),
            authority_frames: Vec::new(),
            seals: Vec::new(),
            known_effects: established.clone(),
            last_effect: None,
            initial_frontier: established.clone(),
            records: 0,
            encoded_len: HEADER_LEN,
            extents1092: BTreeMap::new(),
            unreferenced_extent_bytes1092: 0,
            checkpoint_stages_h0011: BTreeMap::new(),
            checkpoint_stage_bytes_h0012: 0,
        }
    }

    fn seed_prepared_cut(
        &mut self,
        seeds: &[(u64, DurableRevisionDescriptor, u32)],
    ) -> Result<(), DurabilityError> {
        let first_lsn = self.next_lsn;
        for (lsn, descriptor, checksum) in seeds {
            if *lsn == 0
                || *lsn >= first_lsn
                || crc32c(&encode_prepare_payload(descriptor)?) != *checksum
            {
                return Err(invalid(
                    "native checkpoint PREPARE seed is out of range or has wrong checksum",
                ));
            }
            let key =
                DurableTransactionKey::new(descriptor.idempotency_epoch, descriptor.transaction_id);
            if self.prepares.contains_key(lsn)
                || self.prepared_keys.contains_key(&key)
                || !self.prepared_targets.insert(descriptor.target_revision)
            {
                return Err(invalid("native checkpoint PREPARE seeds overlap"));
            }
            let token = DurablePrepareToken::from_wal(
                descriptor.transaction_id,
                descriptor.target_revision,
                descriptor
                    .revision_effect_id
                    .unwrap_or(RevisionEffectId(descriptor.transaction_id.raw())),
                *lsn,
                *checksum,
            );
            self.prepared_keys.insert(key, *lsn);
            self.prepares.insert(
                *lsn,
                NativePreparedTransition {
                    token,
                    descriptor: Arc::new(descriptor.clone()),
                    checked_live_projection1300: None,
                },
            );
        }
        Ok(())
    }

    fn admit_prepare1080(
        &self,
        lsn: u64,
        body: &[u8],
        head: RevisionId,
        group_committed: impl Fn(DurableTransactionKey) -> bool,
    ) -> Result<NativePreparedTransition, DurabilityError> {
        let prepared = decode_native_prepare1238(lsn, body)?;
        self.validate_prepare_authority1238(&prepared.descriptor, head, group_committed)?;
        Ok(prepared)
    }

    fn validate_prepare_authority1238(
        &self,
        descriptor: &DurableRevisionDescriptor,
        head: RevisionId,
        group_committed: impl Fn(DurableTransactionKey) -> bool,
    ) -> Result<(), DurabilityError> {
        let target = descriptor.target_revision;
        let key =
            DurableTransactionKey::new(descriptor.idempotency_epoch, descriptor.transaction_id);
        if descriptor.source_revision != head
            || target <= head
            || self.prepared_keys.contains_key(&key)
            || self.prepared_targets.contains(&target)
            || self.committed_keys.contains_key(&key)
            || group_committed(key)
        {
            return Err(invalid(
                "native PREPARE has a conflicting identity or source",
            ));
        }
        Ok(())
    }

    fn admit_prepare_descriptor1090(
        &self,
        lsn: u64,
        descriptor: Arc<DurableRevisionDescriptor>,
        checksum: u32,
        head: RevisionId,
        group_committed: impl Fn(DurableTransactionKey) -> bool,
    ) -> Result<NativePreparedTransition, DurabilityError> {
        self.validate_prepare_authority1238(&descriptor, head, group_committed)?;
        let token = DurablePrepareToken::from_wal(
            descriptor.transaction_id,
            descriptor.target_revision,
            descriptor
                .revision_effect_id
                .unwrap_or(RevisionEffectId(descriptor.transaction_id.raw())),
            lsn,
            checksum,
        );
        Ok(NativePreparedTransition {
            token,
            descriptor,
            checked_live_projection1300: None,
        })
    }

    fn validate_commit_authority1238(
        &self,
        effect: &DurableRevisionEffectRecord,
        head: RevisionId,
        last_effect: Option<RevisionEffectId>,
        committed_empty: bool,
        group_known: Option<(&[(RevisionEffectId, usize)], usize)>,
    ) -> Result<(), DurabilityError> {
        let known = |id| {
            group_known.is_some_and(|(ids, before)| prefix_contains1239(ids, &id, before))
                || self.known_effects.contains(&id)
        };
        let prerequisites = &effect.prerequisites;
        // The live comparison is pointwise over the staged prerequisite
        // roster. It cannot turn into a merge traversal over all historical
        // known effects when collection size heuristics change.
        if effect.source_revision != head
            || known(effect.id)
            || prerequisites.contains(&effect.id)
            || (committed_empty && self.initial_frontier.len() > prerequisites.len())
            || last_effect.is_some_and(|id| !prerequisites.contains(&id))
            || !prerequisites.iter().copied().all(known)
            || (committed_empty
                && !self
                    .initial_frontier
                    .iter()
                    .all(|id| prerequisites.contains(id)))
        {
            return Err(invalid(
                "native COMMIT effect does not match exact PREPARE and causal frontier",
            ));
        }
        Ok(())
    }

    fn admit_commit1080(
        &self,
        prepared: &NativePreparedTransition,
        binding: CommitBinding1080,
        head: RevisionId,
        last_effect: Option<RevisionEffectId>,
        committed_empty: bool,
        group_known: Option<(&[(RevisionEffectId, usize)], usize)>,
    ) -> Result<DurableRevisionEffectRecord, DurabilityError> {
        let effect = project_native_commit1238(prepared, binding)?;
        self.validate_commit_authority1238(
            &effect,
            head,
            last_effect,
            committed_empty,
            group_known,
        )?;
        Ok(effect)
    }

    /// Reuse the already owned exact live receipt. Verify the same exact
    /// token/projection/frontier as the serialized cold path before append,
    /// without regenerating the descriptor's deep intent under writer turn.
    fn admit_shared_commit1284(
        &self,
        token: DurablePrepareToken,
        effect: Arc<DurableRevisionEffectRecord>,
    ) -> Result<(JournalBuffer, NativeCausalOperation), DurabilityError> {
        if self.records >= MAX_RECORDS {
            return Err(invalid("native causal journal record exceeds limit"));
        }
        if self.next_lsn == u64::MAX {
            return Err(DurabilityError::LsnExhausted);
        }
        let prepare_lsn = token.prepare_lsn();
        let pending = self
            .prepares
            .get(&prepare_lsn)
            .filter(|pending| pending.token == token)
            .ok_or(invalid(
                "native COMMIT caller token differs from pending PREPARE",
            ))?;
        if effect.id != token.revision_effect_id() {
            return Err(invalid("native COMMIT effect id differs from PREPARE"));
        }
        if let Some(certified) = &pending.checked_live_projection1300 {
            if !Arc::ptr_eq(certified, &effect) {
                return Err(invalid(
                    "native live migration COMMIT changed the staged receipt owner",
                ));
            }
        } else {
            // Cold/reissued or ordinary native PREPARE still independently
            // validates the full bytes and semantic projection.
            validate_commit_projection1070(&pending.descriptor, &effect)?;
        }
        self.validate_commit_authority1238(
            &effect,
            self.head,
            self.last_effect,
            self.committed.is_empty(),
            None,
        )?;
        let record = serialize_commit_binding1284(self.next_lsn, token, &effect)?;
        if record.len() > MAX_RECORD {
            return Err(DurabilityError::PayloadTooLarge);
        }
        Ok((
            record,
            NativeCausalOperation::Commit {
                prepare_lsn,
                effect,
                coalesce_exact_live1704: pending.checked_live_projection1300.is_none(),
            },
        ))
    }

    /// The common live/cold admission of a decoded alternating group. Wire
    /// geometry, CRC and projection are already checked by the same parser.
    /// All preexisting authority is borrowed, not cloned or inferred.
    fn admit_decoded_group1238(
        &self,
        group: DecodedNativeGroup1239,
    ) -> Result<NativeCausalOperation, DurabilityError> {
        let DecodedNativeGroup1239 {
            members: group,
            keys,
            effects,
        } = group;
        let count = group.len() * 2;
        if count < 2
            || count > MAX_GROUP * 2
            || self
                .records
                .checked_add(count)
                .is_none_or(|total| total > MAX_RECORDS)
        {
            return Err(invalid("native atomic group operation count is invalid"));
        }
        self.next_lsn
            .checked_add(count as u64)
            .ok_or(DurabilityError::LsnExhausted)?;
        let mut head = self.head;
        let mut last = self.last_effect;
        let mut lsn = self.next_lsn;
        for (index, (prepared, effect)) in group.iter().enumerate() {
            if prepared.token.prepare_lsn() != lsn {
                return Err(invalid("native atomic group member LSN is not contiguous"));
            }
            self.validate_prepare_authority1238(&prepared.descriptor, head, |key| {
                prefix_contains1239(&keys, &key, index)
            })?;
            self.validate_commit_authority1238(
                effect,
                head,
                last,
                self.committed.is_empty() && index == 0,
                Some((&effects, index)),
            )?;
            head = effect.target_revision;
            last = Some(effect.id);
            lsn += 2;
        }
        Ok(NativeCausalOperation::AtomicGroup(group))
    }

    fn preflight(&self, record: &[u8]) -> Result<NativeCausalOperation, DurabilityError> {
        if record.len() < 9 || self.records >= MAX_RECORDS {
            return Err(invalid(
                "native causal journal record is missing an identity or exceeds limit",
            ));
        }
        let kind = record[0];
        let lsn = u64::from_le_bytes(record[1..9].try_into().unwrap());
        if lsn != self.next_lsn {
            return Err(invalid(
                "native causal journal record LSN is not contiguous",
            ));
        }
        if lsn == u64::MAX {
            return Err(DurabilityError::LsnExhausted);
        }
        let body = &record[9..];
        Ok(match kind {
            1 => {
                let prepared = self.admit_prepare1080(lsn, body, self.head, |_| false)?;
                if prepared.descriptor.atomic_group1213.is_some() {
                    return Err(invalid("atomic group member outside group frame"));
                }
                NativeCausalOperation::Prepare(prepared)
            }
            2 => {
                let binding = CommitBinding1080::decode(body)?;
                let prepared = self
                    .prepares
                    .get(&binding.prepare_lsn)
                    .ok_or(invalid("native COMMIT has no pending PREPARE"))?;
                let prepare_lsn = binding.prepare_lsn;
                let effect = self.admit_commit1080(
                    prepared,
                    binding,
                    self.head,
                    self.last_effect,
                    self.committed.is_empty(),
                    None,
                )?;
                NativeCausalOperation::Commit {
                    prepare_lsn,
                    effect: Arc::new(effect),
                    coalesce_exact_live1704: false,
                }
            }
            3 => {
                if body.len() < 8 {
                    return Err(invalid("native ABORT target is truncated"));
                }
                let target = RevisionId::new(u64::from_le_bytes(body[..8].try_into().unwrap()));
                let token = decode_prepare_abort_payload(target, &body[8..]).map_err(invalid)?;
                let prepared = self
                    .prepares
                    .get(&token.prepare_lsn())
                    .ok_or(invalid("native ABORT has no pending PREPARE"))?;
                if prepared.token != token || prepared.descriptor.source_revision != self.head {
                    return Err(invalid(
                        "native ABORT token does not match uncommitted PREPARE",
                    ));
                }
                NativeCausalOperation::Abort(token.prepare_lsn())
            }
            REPREPARE1153 => {
                if body.len() != REPREPARE_BODY1153 {
                    return Err(invalid("native replacement PREPARE geometry is invalid"));
                }
                let target = RevisionId::new(u64::from_le_bytes(body[..8].try_into().unwrap()));
                let prior = decode_prepare_abort_payload(target, &body[8..54]).map_err(invalid)?;
                let effect = RevisionEffectId(u128::from_le_bytes(body[54..].try_into().unwrap()));
                let old = self
                    .prepares
                    .get(&prior.prepare_lsn())
                    .ok_or(invalid("native replacement PREPARE lacks its original"))?;
                let key = DurableTransactionKey::new(
                    old.descriptor.idempotency_epoch,
                    old.descriptor.transaction_id,
                );
                if old.token != prior
                    || old.descriptor.source_revision != self.head
                    || !old.descriptor.is_native_reprepare1153()
                    || self.prepared_keys.get(&key) != Some(&prior.prepare_lsn())
                    || !self.prepared_targets.contains(&target)
                    || self.committed_keys.contains_key(&key)
                    || self.sealed_keys.contains(&key)
                    || effect.0 == 0
                    || effect.0 > u128::from(u64::MAX)
                    || self.known_effects.contains(&effect)
                {
                    return Err(invalid(
                        "native replacement PREPARE identity or authority differs",
                    ));
                }
                let (descriptor, checksum) = if old.descriptor.revision_effect_id == Some(effect) {
                    (Arc::clone(&old.descriptor), prior.prepare_payload_crc32c())
                } else {
                    let mut descriptor = old.descriptor.as_ref().clone();
                    descriptor.revision_effect_id = Some(effect);
                    let mut payload = JournalBuffer::new_in(JournalAllocation);
                    append_prepare_payload1036(&descriptor, &mut payload)?;
                    let checksum = crc32c(&payload);
                    (Arc::new(descriptor), checksum)
                };
                let token = DurablePrepareToken::from_wal(
                    prior.transaction_id(),
                    target,
                    effect,
                    lsn,
                    checksum,
                );
                NativeCausalOperation::Reprepare1153 {
                    prior_lsn: prior.prepare_lsn(),
                    prepared: NativePreparedTransition {
                        token,
                        descriptor,
                        checked_live_projection1300: None,
                    },
                }
            }
            4 => {
                if body.is_empty() {
                    return Err(invalid("native replication authority frame is empty"));
                }
                NativeCausalOperation::Authority(body.to_vec())
            }
            5 => {
                let seal = decode_intent_seal_payload(body).map_err(invalid)?;
                if self.sealed_keys.contains(&seal.key) {
                    return Err(invalid("native client intent seal is repeated"));
                }
                let valid = if let Some(index) = self.committed_keys.get(&seal.key) {
                    self.committed.get(*index).is_some_and(|effect| {
                        effect.target_revision == seal.committed.target_revision()
                            && seal.committed.same_client_intent(&effect.intent)
                    })
                } else {
                    seal.committed.target_revision() == self.head
                };
                if !valid {
                    return Err(invalid(
                        "native intent seal must match committed effect or satisfied durable head",
                    ));
                }
                NativeCausalOperation::Seal(seal)
            }
            6 => {
                if body.len() < 4 {
                    return Err(invalid("native atomic group header is truncated"));
                }
                let count = u32::from_le_bytes(body[..4].try_into().unwrap()) as usize;
                if count < 2
                    || count > MAX_GROUP * 2
                    || count % 2 != 0
                    || self
                        .records
                        .checked_add(count)
                        .is_none_or(|total| total > MAX_RECORDS)
                {
                    return Err(invalid("native atomic group operation count is invalid"));
                }
                self.admit_decoded_group1238(decode_native_group1238(lsn, body, count)?)?
            }
            CARRIED_TYPED_PREPARE1096 => {
                let (descriptor, checksum) = decode_carried_graph1096(body)?;
                if descriptor.atomic_group1213.is_some() {
                    return Err(invalid("atomic group member outside group frame"));
                }
                NativeCausalOperation::Prepare(self.admit_prepare_descriptor1090(
                    lsn,
                    Arc::new(descriptor),
                    checksum,
                    self.head,
                    |_| false,
                )?)
            }
            EXTENT_RESERVATION1092 => {
                let reservation = ExtentReservation1092::decode(body)?;
                if self
                    .unreferenced_extent_bytes1092
                    .checked_add(reservation.len)
                    .is_none_or(|bytes| bytes > MAX_UNREFERENCED_EXTENT_BYTES1092)
                {
                    return Err(invalid(
                        "native unreferenced extent budget exhausted; checkpoint required",
                    ));
                }
                NativeCausalOperation::ReserveExtent(reservation)
            }
            CHECKPOINT_STAGE_H0011 => {
                let len = u64::from_le_bytes(
                    body.try_into()
                        .map_err(|_| invalid("checkpoint stage geometry is invalid"))?,
                );
                if len > MAX_CHECKPOINT_STAGE_H0011 || (len != 0 && len < 4096) {
                    return Err(invalid("checkpoint stage geometry is out of range"));
                }
                let len = usize::try_from(len).map_err(|_| DurabilityError::PayloadTooLarge)?;
                let debt = ReplayCutScratchDebtH0012 {
                    active_reservations: self.checkpoint_stages_h0011.len() as u64,
                    active_reserved_bytes: self.checkpoint_stage_bytes_h0012 as u64,
                    reusable_tail_bytes: 0,
                };
                if len != 0
                    && (!debt.allows_fresh_reservation1155()
                        || self.checkpoint_stage_bytes_h0012.checked_add(len).is_none())
                {
                    return Err(invalid(
                        "native checkpoint scratch budget exhausted; rotate checkpoint required",
                    ));
                }
                NativeCausalOperation::ReserveCheckpointStageH0011(len)
            }
            _ => return Err(invalid("unknown native causal journal operation")),
        })
    }

    fn admit_extent_prepare1092(
        &self,
        record: &[u8],
        file: &mut (impl Read + Seek),
        crypto: Option<&StorageAeadCodec>,
    ) -> Result<NativeCausalOperation, DurabilityError> {
        if record.len() != 49
            || self.records >= MAX_RECORDS
            || self.next_lsn == u64::MAX
            || u64::from_le_bytes(record[1..9].try_into().unwrap()) != self.next_lsn
        {
            return Err(invalid("native referenced PREPARE identity is invalid"));
        }
        let (reservation_lsn, digest) = extent_reference1092(&record[9..])?;
        self.extents1092
            .get(&reservation_lsn)
            .filter(|e| !e.used && e.reservation.digest == digest)
            .ok_or(invalid(
                "native referenced PREPARE has no unused exact extent",
            ))?;
        let resume = file.stream_position()?;
        let (descriptor, reservations, root_digest) = read_graph1096(
            file,
            0,
            self.generation,
            self.base_revision,
            reservation_lsn,
            &self.extents1092,
            crypto,
            true,
        )?;
        file.seek(SeekFrom::Start(resume))?;
        let checksum = graph_checksum1096(descriptor.target_revision, root_digest);
        let prepared = self.admit_prepare_descriptor1090(
            self.next_lsn,
            Arc::new(descriptor),
            checksum,
            self.head,
            |_| false,
        )?;
        Ok(NativeCausalOperation::PrepareExtent {
            prepared,
            reservations,
        })
    }

    #[cfg(test)]
    fn last_committed1501(&self) -> Option<&Arc<DurableRevisionEffectRecord>> {
        self.committed.get(self.committed.len().checked_sub(1)?)
    }

    /// PREPARE was independently decoded, scope/identity checked, written
    /// and synced as before. Live COMMIT already proved the entire canonical
    /// projection (including raw client intent and exact Carrier payload).
    /// The binding and receipt now keep the same proven payload owner,
    /// without re-decoding, hashing-as-equality, or changing the PREPARE
    /// envelope, wire bytes, intended-vs-realized distinction or authority.
    /// No new heap allocation under publication: an externally pinned
    /// descriptor must not be changed; its old payload remains authoritative.
    fn share_admitted_live_owner1704(
        prepared: &mut NativePreparedTransition,
        effect: &DurableRevisionEffectRecord,
    ) {
        let Some(descriptor) = Arc::get_mut(&mut prepared.descriptor) else {
            return;
        };
        use crate::domain::{DurableRevisionChange as C, DurableTransactionIntent as I};
        match (&mut descriptor.change, &effect.change) {
            (
                C::RelationData {
                    carrier_effect: Some(stored),
                    ..
                },
                C::RelationData {
                    carrier_effect: Some(original),
                    ..
                },
            )
            | (
                C::MixedRevision {
                    carrier_effect: Some(stored),
                    ..
                },
                C::MixedRevision {
                    carrier_effect: Some(original),
                    ..
                },
            ) => {
                if !std::ptr::eq(stored.mutations(), original.mutations()) {
                    *stored = original.clone();
                }
            }
            _ => return,
        }
        match (&mut descriptor.intent, &effect.intent) {
            (
                I::RelationData {
                    relation_mutations: stored,
                    ..
                },
                I::RelationData {
                    relation_mutations: original,
                    ..
                },
            )
            | (
                I::MixedRevision {
                    relation_mutations: stored,
                    ..
                },
                I::MixedRevision {
                    relation_mutations: original,
                    ..
                },
            ) => {
                if stored.as_ptr() != original.as_ptr() {
                    *stored = original.clone();
                }
            }
            _ => {}
        }
        // The same whole live projection proof covers model payloads too.
        // Never conflate intent, realized side, or complement even when some
        // roles happen to have identical current bytes.
        if let (
            C::MixedRevision {
                model_delta: stored,
                model_complement: stored_inverse,
                ..
            },
            C::MixedRevision {
                model_delta: original,
                model_complement: original_inverse,
                ..
            },
        ) = (&mut descriptor.change, &effect.change)
        {
            if !stored.shares_owner1705(original) {
                *stored = original.clone();
            }
            if let (Some(stored), Some(original)) = (stored_inverse, original_inverse) {
                if !stored.shares_owner1705(original) {
                    **stored = (**original).clone();
                }
            }
        }
        if let (
            I::MixedRevision {
                model_delta: stored,
                ..
            },
            I::MixedRevision {
                model_delta: original,
                ..
            },
        ) = (&mut descriptor.intent, &effect.intent)
        {
            if !stored.shares_owner1705(original) {
                *stored = original.clone();
            }
        }
    }

    fn publish_committed1080(
        &mut self,
        prepared: NativePreparedTransition,
        effect: Arc<DurableRevisionEffectRecord>,
        commit_lsn: u64,
    ) {
        self.committed_bindings.push(CommittedRevision {
            descriptor: prepared.descriptor,
            prepare_lsn: prepared.token.prepare_lsn(),
            prepare_payload_crc32c: prepared.token.prepare_payload_crc32c(),
            commit_lsn,
        });
        let key = DurableTransactionKey::new(effect.transaction_epoch, effect.transaction_id);
        self.committed_keys.insert(key, self.committed.len());
        self.head = effect.target_revision;
        self.known_effects.insert(effect.id);
        self.last_effect = Some(effect.id);
        self.committed.push(effect);
    }

    fn publish_prepare1092(&mut self, prepared: NativePreparedTransition) {
        let key = DurableTransactionKey::new(
            prepared.descriptor.idempotency_epoch,
            prepared.descriptor.transaction_id,
        );
        self.prepared_keys.insert(key, prepared.token.prepare_lsn());
        self.prepared_targets
            .insert(prepared.descriptor.target_revision);
        self.prepares.insert(prepared.token.prepare_lsn(), prepared);
    }

    fn publish(&mut self, operation: NativeCausalOperation, new_root: [u8; 32], record_len: usize) {
        let mut extent_len = 0;
        match operation {
            NativeCausalOperation::Prepare(prepared) => self.publish_prepare1092(prepared),
            NativeCausalOperation::Reprepare1153 {
                prior_lsn,
                prepared,
            } => {
                self.prepares
                    .remove(&prior_lsn)
                    .expect("preflight certified original PREPARE");
                self.publish_prepare1092(prepared);
            }
            NativeCausalOperation::ReserveExtent(reservation) => {
                extent_len = reservation.len;
                if extent_len != 0 {
                    self.extents1092.insert(
                        self.next_lsn,
                        Extent1092 {
                            reservation,
                            offset: self.encoded_len + 4 + record_len + 32,
                            used: false,
                        },
                    );
                    self.unreferenced_extent_bytes1092 += extent_len;
                }
            }
            NativeCausalOperation::ReserveCheckpointStageH0011(len) => {
                extent_len = len;
                if len != 0 {
                    self.checkpoint_stages_h0011.insert(self.next_lsn, len);
                    self.checkpoint_stage_bytes_h0012 += len;
                }
            }
            NativeCausalOperation::PrepareExtent {
                prepared,
                reservations,
            } => {
                for reservation_lsn in reservations {
                    let extent = self
                        .extents1092
                        .get_mut(&reservation_lsn)
                        .expect("preflight certified exact reserved extent");
                    assert!(!extent.used);
                    extent.used = true;
                    self.unreferenced_extent_bytes1092 -= extent.reservation.len;
                }
                self.publish_prepare1092(prepared);
            }
            NativeCausalOperation::Commit {
                prepare_lsn,
                effect,
                coalesce_exact_live1704,
            } => {
                let mut prepared = self
                    .prepares
                    .remove(&prepare_lsn)
                    .expect("preflight has certified the exact pending PREPARE");
                if coalesce_exact_live1704 {
                    Self::share_admitted_live_owner1704(&mut prepared, &effect);
                }
                let key =
                    DurableTransactionKey::new(effect.transaction_epoch, effect.transaction_id);
                self.prepared_keys.remove(&key);
                self.prepared_targets.remove(&effect.target_revision);
                self.publish_committed1080(prepared, effect, self.next_lsn);
            }
            NativeCausalOperation::Abort(prepare_lsn) => {
                let prepared = self
                    .prepares
                    .remove(&prepare_lsn)
                    .expect("preflight certified native ABORT");
                self.prepared_keys.remove(&DurableTransactionKey::new(
                    prepared.descriptor.idempotency_epoch,
                    prepared.descriptor.transaction_id,
                ));
                self.prepared_targets
                    .remove(&prepared.descriptor.target_revision);
            }
            NativeCausalOperation::Authority(frame) => self.authority_frames.push(frame),
            NativeCausalOperation::Seal(seal) => {
                self.sealed_keys.insert(seal.key);
                self.seals.push(seal);
            }
            NativeCausalOperation::AtomicGroup(group) => {
                let count = group.len() * 2;
                for (prepared, effect) in group {
                    let commit_lsn = prepared.token.prepare_lsn() + 1;
                    self.publish_committed1080(prepared, Arc::new(effect), commit_lsn);
                }
                self.records += count;
                self.next_lsn += count as u64;
                self.encoded_len += 4 + record_len + 32;
                self.root = new_root;
                self.physical_prefix_roots
                    .insert(self.next_lsn - 1, new_root);
                return;
            }
        }
        self.records += 1;
        self.next_lsn += 1;
        self.encoded_len += 4 + record_len + 32 + extent_len;
        self.root = new_root;
        self.physical_prefix_roots
            .insert(self.next_lsn - 1, new_root);
    }

    pub(crate) fn recovery_scan(&self) -> RecoveryScan {
        use crate::runtime::RecoveredAuthorityState;
        let _phase = cfmd_allocator::AllocationPhase::start("recovery1069_native_scan");
        let mut committed_transactions: BTreeMap<
            DurableTransactionKey,
            DurableCommittedTransaction,
        > = self
            .committed
            .iter()
            .map(|effect| {
                let key =
                    DurableTransactionKey::new(effect.transaction_epoch, effect.transaction_id);
                (
                    key,
                    DurableCommittedTransaction::from_effect(Arc::clone(effect)),
                )
            })
            .collect();
        for seal in &self.seals {
            committed_transactions.insert(seal.key, seal.committed.clone());
        }
        let unresolved_prepares = self
            .prepares
            .iter()
            .map(|(lsn, prepared)| {
                (
                    *lsn,
                    prepared.descriptor.as_ref().clone(),
                    prepared.token.prepare_payload_crc32c(),
                )
            })
            .collect();
        RecoveryScan::recovered(
            self.base_revision,
            self.committed_bindings.iter().cloned().collect(),
            self.encoded_len,
            self.next_lsn,
            TailStatus::Clean,
            RecoveredAuthorityState {
                committed_transactions,
                unresolved_prepares,
                replication_authority_frames: self.authority_frames.clone(),
            },
        )
    }

    fn apply(&mut self, record: &[u8]) -> Result<(), DurabilityError> {
        let operation = self.preflight(record)?;
        self.publish(operation, advance(&self.root, record), record.len());
        Ok(())
    }
}

/// Process-local implementation of the same canonical causal state machine as CFNA.
/// No framed bytes, sidecar, shadow history, or filesystem issuer exists.
#[derive(Debug)]
pub(crate) struct NativeCausalVolatileJournal {
    state: NativeCausalJournalState,
    group_owner1238: Arc<()>,
}

impl NativeCausalVolatileJournal {
    pub(crate) fn new(
        generation: u64,
        base: RevisionId,
        first_lsn: u64,
        established: &BTreeSet<RevisionEffectId>,
    ) -> Result<Self, DurabilityError> {
        let encoded = header(generation, base, first_lsn, established, false)?;
        Ok(Self {
            group_owner1238: Arc::new(()),
            state: NativeCausalJournalState::new(
                generation,
                base,
                first_lsn,
                &encoded,
                established,
            ),
        })
    }

    pub(crate) fn state(&self) -> &NativeCausalJournalState {
        &self.state
    }

    fn append(&mut self, kind: u8, body: &[u8]) -> Result<u64, DurabilityError> {
        if body.len() > MAX_RECORD - 9 {
            return Err(DurabilityError::PayloadTooLarge);
        }
        let lsn = self.state.next_lsn;
        let mut record = JournalBuffer::with_capacity_in(9 + body.len(), JournalAllocation);
        record.push(kind);
        record.extend_from_slice(&lsn.to_le_bytes());
        record.extend_from_slice(body);
        self.append_record1036(record)
    }

    fn append_record1036(&mut self, record: JournalBuffer) -> Result<u64, DurabilityError> {
        if record.len() > MAX_RECORD {
            return Err(DurabilityError::PayloadTooLarge);
        }
        let lsn = self.state.next_lsn;
        self.state.apply(&record)?;
        Ok(lsn)
    }

    pub(crate) fn prepare(
        &mut self,
        descriptor: &DurableRevisionDescriptor,
    ) -> Result<DurablePrepareToken, DurabilityError> {
        let record = prepare_record1036(self.state.next_lsn, descriptor)?;
        let lsn = self.append_record1036(record)?;
        Ok(self
            .state
            .prepares
            .get(&lsn)
            .expect("native volatile PREPARE published")
            .token)
    }

    pub(crate) fn reprepare1153(
        &mut self,
        prior: DurablePrepareToken,
        effect: RevisionEffectId,
    ) -> Result<DurablePrepareToken, DurabilityError> {
        let lsn = self.append(REPREPARE1153, &reprepare_body1153(prior, effect))?;
        Ok(self
            .state
            .prepares
            .get(&lsn)
            .expect("replacement PREPARE published")
            .token)
    }

    pub(crate) fn commit_shared1284(
        &mut self,
        token: DurablePrepareToken,
        effect: Arc<DurableRevisionEffectRecord>,
    ) -> Result<u64, DurabilityError> {
        let (record, operation) = self.state.admit_shared_commit1284(token, effect)?;
        let lsn = self.state.next_lsn;
        self.state
            .publish(operation, advance(&self.state.root, &record), record.len());
        Ok(lsn)
    }

    #[cfg(test)]
    pub(crate) fn commit(
        &mut self,
        token: DurablePrepareToken,
        effect: &DurableRevisionEffectRecord,
    ) -> Result<u64, DurabilityError> {
        self.commit_shared1284(token, Arc::new(effect.clone()))
    }

    pub(crate) fn abort(&mut self, token: DurablePrepareToken) -> Result<u64, DurabilityError> {
        let mut body = token.target_revision().raw().to_le_bytes().to_vec();
        body.extend_from_slice(&encode_prepare_abort_payload(token));
        self.append(3, &body)
    }

    pub(crate) fn replication_authority(&mut self, frame: &[u8]) -> Result<u64, DurabilityError> {
        self.append(4, frame)
    }

    pub(crate) fn seal(&mut self, record: &IntentSealRecord) -> Result<u64, DurabilityError> {
        self.append(5, &encode_intent_seal_payload(record)?)
    }

    pub(crate) fn reserve_group_sealer1238(&self) -> NativeGroupSealer1238 {
        NativeGroupSealer1238 {
            cut: NativeMigrationCut1091::from_state(&self.state),
            crypto: None,
            owner: Arc::downgrade(&self.group_owner1238),
        }
    }

    pub(crate) fn commit_staged_group1238(
        &mut self,
        stage: StagedNativeGroup1238,
    ) -> Result<Vec<DurableCommitReceipt>, DurabilityError> {
        if stage.owner.as_ptr() != Arc::as_ptr(&self.group_owner1238)
            || stage.encrypted
            || stage.cut != NativeMigrationCut1091::from_state(&self.state)
        {
            return Err(invalid("native volatile group physical prefix changed"));
        }
        let operation = self.state.admit_decoded_group1238(stage.members)?;
        self.state
            .publish(operation, stage.new_root, stage.stored.len());
        Ok(stage.receipts)
    }

    #[cfg(test)]
    pub(crate) fn commit_group(
        &mut self,
        group: &[(&DurableRevisionDescriptor, &DurableRevisionEffectRecord)],
    ) -> Result<Vec<DurableCommitReceipt>, DurabilityError> {
        if group.is_empty() {
            return Ok(Vec::new());
        }
        let stage = self.reserve_group_sealer1238().seal(group)?;
        self.commit_staged_group1238(stage)
    }
}

#[derive(Debug)]
pub(crate) struct NativeCausalAppendJournal {
    path: PathBuf,
    file: File,
    start_offset: u64,
    state: NativeCausalJournalState,
    poisoned: bool,
    crypto: Option<StorageAeadCodec>,
    nonce_sequence: Option<StorageNonceSequence>,
    extent_owner1092: Arc<()>,
    checkpoint_stage_owner_h0012: std::sync::Weak<()>,
}

/// Exact native CFNA read range captured under the writer lock. The separate
/// positional cursor never seeks the append writer's shared OS file cursor.
/// The storage backend owns the generation lease preventing physical GC.
pub(crate) struct NativeReplayRangeH0006 {
    file: crate::pinned_read_h0006::PinnedReadCursorH0006,
    start: u64,
    cut: NativeMigrationCut1091,
    crypto: Option<StorageAeadCodec>,
    has_stage_h0011: bool,
}

impl NativeReplayRangeH0006 {
    pub(crate) fn len(&self) -> u64 {
        self.cut.encoded_len as u64
    }
    pub(crate) fn start(&self) -> u64 {
        self.start
    }

    fn digest(&mut self) -> Result<[u8; 32], DurabilityError> {
        let end = self
            .start
            .checked_add(self.len())
            .ok_or(DurabilityError::PayloadTooLarge)?;
        if self.file.len()? < end {
            return Err(invalid("pinned replay WAL prefix is truncated"));
        }
        if self.has_stage_h0011 {
            return Ok(checkpoint_stage_tail_commitment_h0011(self.cut));
        }
        self.file.seek(SeekFrom::Start(self.start))?;
        let mut remaining = self.len();
        let mut digest = Sha256::new();
        let mut scratch = [0u8; 64 * 1024];
        while remaining != 0 {
            let n = remaining.min(scratch.len() as u64) as usize;
            self.file.read_exact(&mut scratch[..n])?;
            digest.update(&scratch[..n]);
            remaining -= n as u64;
        }
        Ok(digest.finalize().into())
    }

    pub(crate) fn read(
        mut self,
        frontier: &BTreeSet<RevisionEffectId>,
        seeds: &[(u64, DurableRevisionDescriptor, u32)],
    ) -> Result<
        (
            RecoveryScan,
            [u8; 32],
            crate::pinned_read_h0006::PinnedReadStatsH0006,
        ),
        DurabilityError,
    > {
        let digest = self.digest()?;
        let end = self
            .start
            .checked_add(self.len())
            .ok_or(DurabilityError::PayloadTooLarge)?;
        self.file.seek(SeekFrom::Start(self.start))?;
        let (state, torn) = NativeCausalAppendJournal::scan_reader_seeded(
            &mut self.file,
            frontier,
            None,
            seeds,
            self.crypto.as_ref(),
            false,
            Some(end),
        )?;
        if torn
            || NativeMigrationCut1091::from_state(&state) != self.cut
            || (!state.checkpoint_stages_h0011.is_empty()) != self.has_stage_h0011
            || self.digest()? != digest
        {
            return Err(invalid("pinned replay WAL differs from captured CFNA cut"));
        }
        Ok((state.recovery_scan(), digest, self.file.stats()))
    }
}

fn checkpoint_stage_tail_commitment_h0011(cut: NativeMigrationCut1091) -> [u8; 32] {
    let mut digest = Sha256::new();
    digest.update(b"CFMD-H0011-CFNA-SEMANTIC-PREFIX-v1\0");
    digest.update(cut.generation.to_le_bytes());
    digest.update(cut.base.raw().to_le_bytes());
    digest.update(cut.head.raw().to_le_bytes());
    digest.update(cut.lsn.to_le_bytes());
    digest.update((cut.encoded_len as u64).to_le_bytes());
    digest.update(cut.root);
    digest.finalize().into()
}

impl NativeCausalAppendJournal {
    pub(crate) fn create(
        path: &Path,
        generation: u64,
        base: RevisionId,
        first_lsn: u64,
    ) -> Result<Self, DurabilityError> {
        Self::create_with_frontier(path, generation, base, first_lsn, &BTreeSet::new())
    }

    pub(crate) fn create_with_frontier(
        path: &Path,
        generation: u64,
        base: RevisionId,
        first_lsn: u64,
        established: &BTreeSet<RevisionEffectId>,
    ) -> Result<Self, DurabilityError> {
        let encoded = header(generation, base, first_lsn, established, false)?;
        let parent = path
            .parent()
            .ok_or(invalid("native causal append path has no parent"))?;
        let meta = fs::symlink_metadata(parent)?;
        if !meta.is_dir() || meta.file_type().is_symlink() {
            return Err(invalid(
                "native causal journal requires a real parent directory",
            ));
        }
        let mut file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .read(true)
            .open(path)?;
        file.lock()?;
        crate::store::publication_io_h0009::write_all(&mut file, &encoded)?;
        crate::store::publication_io_h0009::sync_all(&file)?;
        crate::store::publication_io_h0009::sync_all(&File::open(parent)?)?;
        Ok(Self {
            path: path.to_path_buf(),
            file,
            start_offset: 0,
            state: NativeCausalJournalState::new(
                generation,
                base,
                first_lsn,
                &encoded,
                established,
            ),
            poisoned: false,
            crypto: None,
            nonce_sequence: None,
            extent_owner1092: Arc::new(()),
            checkpoint_stage_owner_h0012: std::sync::Weak::new(),
        })
    }

    pub(crate) fn create_with_cut_seeds(
        path: &Path,
        generation: u64,
        base: RevisionId,
        first_lsn: u64,
        established: &BTreeSet<RevisionEffectId>,
        seeds: &[(u64, DurableRevisionDescriptor, u32)],
    ) -> Result<Self, DurabilityError> {
        let mut journal =
            Self::create_with_frontier(path, generation, base, first_lsn, established)?;
        journal.state.seed_prepared_cut(seeds)?;
        Ok(journal)
    }

    pub(crate) fn read(path: &Path) -> Result<NativeCausalJournalState, DurabilityError> {
        Self::read_with_frontier(path, &BTreeSet::new())
    }

    pub(crate) fn read_with_frontier(
        path: &Path,
        established: &BTreeSet<RevisionEffectId>,
    ) -> Result<NativeCausalJournalState, DurabilityError> {
        let mut file = File::open(path)?;
        Self::scan_reader(&mut file, established)
    }

    pub(crate) fn read_with_cut_seeds(
        path: &Path,
        established: &BTreeSet<RevisionEffectId>,
        seeds: &[(u64, DurableRevisionDescriptor, u32)],
    ) -> Result<NativeCausalJournalState, DurabilityError> {
        let mut file = File::open(path)?;
        let (state, truncated) =
            Self::scan_reader_seeded(&mut file, established, None, seeds, None, false, None)?;
        debug_assert!(!truncated);
        Ok(state)
    }

    pub(crate) fn read_local_active_tail1041(
        path: &Path,
        established: &BTreeSet<RevisionEffectId>,
        seeds: &[(u64, DurableRevisionDescriptor, u32)],
    ) -> Result<(NativeCausalJournalState, bool), DurabilityError> {
        let mut file = File::open(path)?;
        Self::scan_reader_seeded(&mut file, established, None, seeds, None, true, None)
    }

    // Called only after the exclusive local directory owner has admitted the
    // manifest floor, full causal prefix and replayed logical/physical state.
    pub(crate) fn open_local_verified_tail1041(
        path: &Path,
        established: &BTreeSet<RevisionEffectId>,
        next_lsn: u64,
        root: [u8; 32],
    ) -> Result<Self, DurabilityError> {
        let mut file = OpenOptions::new().read(true).write(true).open(path)?;
        file.lock()?;
        let (state, torn) =
            Self::scan_reader_seeded(&mut file, established, None, &[], None, true, None)?;
        if !torn || state.next_lsn != next_lsn || state.root != root {
            return Err(invalid(
                "local native torn tail changed during replay admission",
            ));
        }
        file.set_len(
            u64::try_from(state.encoded_len).map_err(|_| DurabilityError::PayloadTooLarge)?,
        )?;
        file.sync_all()?;
        file.seek(SeekFrom::End(0))?;
        Ok(Self {
            path: path.to_path_buf(),
            file,
            start_offset: 0,
            state,
            poisoned: false,
            crypto: None,
            nonce_sequence: None,
            extent_owner1092: Arc::new(()),
            checkpoint_stage_owner_h0012: std::sync::Weak::new(),
        })
    }

    fn scan_reader(
        file: &mut (impl Read + Seek),
        established: &BTreeSet<RevisionEffectId>,
    ) -> Result<NativeCausalJournalState, DurabilityError> {
        let (state, truncated) = Self::scan_reader_with_issuer_floor(file, established, None)?;
        debug_assert!(!truncated);
        Ok(state)
    }

    fn scan_reader_with_issuer_floor(
        file: &mut (impl Read + Seek),
        established: &BTreeSet<RevisionEffectId>,
        issuer_floor: Option<(u64, [u8; 32])>,
    ) -> Result<(NativeCausalJournalState, bool), DurabilityError> {
        Self::scan_reader_seeded(file, established, issuer_floor, &[], None, false, None)
    }

    fn scan_reader_seeded(
        file: &mut (impl Read + Seek),
        established: &BTreeSet<RevisionEffectId>,
        issuer_floor: Option<(u64, [u8; 32])>,
        seeds: &[(u64, DurableRevisionDescriptor, u32)],
        crypto: Option<&StorageAeadCodec>,
        allow_unissued_torn_tail: bool,
        region_end: Option<u64>,
    ) -> Result<(NativeCausalJournalState, bool), DurabilityError> {
        let region = RegionReader1092::new(file, region_end)?;
        let region_len = region.len();
        let mut file = BufReader::new(region);
        let mut encoded = [0u8; HEADER_LEN];
        file.read_exact(&mut encoded)?;
        if &encoded[..4] != MAGIC
            || u16::from_le_bytes(encoded[4..6].try_into().unwrap()) != VERSION
            || encoded[6] != u8::from(crypto.is_some())
            || encoded[7] != 0
        {
            return Err(corrupted(0, "native causal journal header is invalid"));
        }
        let generation = u64::from_le_bytes(encoded[8..16].try_into().unwrap());
        let base = RevisionId::new(u64::from_le_bytes(encoded[16..24].try_into().unwrap()));
        let first_lsn = u64::from_le_bytes(encoded[24..32].try_into().unwrap());
        if generation == 0 || first_lsn == 0 {
            return Err(invalid("native causal journal header identity is invalid"));
        }
        if encoded[32..64] != frontier_digest(established) {
            return Err(invalid(
                "native causal journal checkpoint frontier disagrees with issuer",
            ));
        }
        let mut state =
            NativeCausalJournalState::new(generation, base, first_lsn, &encoded, established);
        state.seed_prepared_cut(seeds)?;
        let mut issuer_seen =
            issuer_floor.is_some_and(|floor| floor == (state.next_lsn, state.root));
        let mut offset = HEADER_LEN;
        let mut record = JournalBuffer::new_in(JournalAllocation);
        loop {
            let mut len = [0u8; 4];
            let got = file.read(&mut len[..1])?;
            if got == 0 {
                break;
            }
            if let Err(error) = file.read_exact(&mut len[1..]) {
                if error.kind() == std::io::ErrorKind::UnexpectedEof
                    && (issuer_seen || allow_unissued_torn_tail)
                {
                    return Ok((state, true));
                }
                return Err(DurabilityError::Io(error));
            }
            let size = u32::from_le_bytes(len) as usize;
            if size < 9 || size > MAX_RECORD {
                return Err(corrupted(
                    offset,
                    "native causal append payload size is invalid",
                ));
            }
            resize_scan_scratch1080(&mut record, size);
            if let Err(error) = file.read_exact(&mut record) {
                if error.kind() == std::io::ErrorKind::UnexpectedEof
                    && (issuer_seen || allow_unissued_torn_tail)
                {
                    return Ok((state, true));
                }
                return Err(DurabilityError::Io(error));
            }
            let mut expected = [0u8; 32];
            if let Err(error) = file.read_exact(&mut expected) {
                if error.kind() == std::io::ErrorKind::UnexpectedEof
                    && (issuer_seen || allow_unissued_torn_tail)
                {
                    return Ok((state, true));
                }
                return Err(DurabilityError::Io(error));
            }
            if expected != advance(&state.root, &record) {
                return Err(corrupted(
                    offset,
                    "native causal append hash-chain mismatch",
                ));
            }
            let plaintext;
            let canonical = if let Some(codec) = crypto {
                plaintext = codec.open(
                    StorageEncryptionDomain::Wal,
                    &single_file_causal_aad(&state),
                    &record,
                )?;
                plaintext.as_slice()
            } else {
                record.as_slice()
            };
            let operation = if canonical.first() == Some(&EXTENT_PREPARE1092) {
                state.admit_extent_prepare1092(canonical, &mut file, crypto)?
            } else {
                state.preflight(canonical)?
            };
            let extent_len = match &operation {
                NativeCausalOperation::ReserveExtent(reservation) => reservation.len,
                NativeCausalOperation::ReserveCheckpointStageH0011(len) => *len,
                _ => 0,
            };
            let next_offset = offset
                .checked_add(4 + size + 32)
                .and_then(|v| v.checked_add(extent_len))
                .ok_or(DurabilityError::PayloadTooLarge)?;
            if next_offset as u64 > region_len {
                if issuer_seen || allow_unissued_torn_tail {
                    return Ok((state, true));
                }
                return Err(corrupted(
                    offset,
                    "native reserved extent geometry is truncated",
                ));
            }
            if extent_len != 0 {
                file.seek(SeekFrom::Start(next_offset as u64))?;
            }
            state.publish(operation, expected, record.len());
            issuer_seen |= issuer_floor.is_some_and(|floor| floor == (state.next_lsn, state.root));
            offset = next_offset;
        }
        if issuer_floor.is_some() && !issuer_seen {
            return Err(invalid(
                "native journal does not contain certified issuer floor",
            ));
        }
        Ok((state, false))
    }

    pub(crate) fn read_bound_to_issuer(
        path: &Path,
        established: &BTreeSet<RevisionEffectId>,
        expected_generation: u64,
        expected_base: RevisionId,
        expected_last_lsn: u64,
        expected_root: [u8; 32],
    ) -> Result<NativeCausalJournalState, DurabilityError> {
        let state = Self::read_with_frontier(path, established)?;
        if state.generation != expected_generation
            || state.base_revision != expected_base
            || state.next_lsn != expected_last_lsn
            || state.root != expected_root
        {
            return Err(invalid(
                "native append journal does not match independent publisher issuer",
            ));
        }
        Ok(state)
    }

    pub(crate) fn open_with_cut_seeds(
        path: &Path,
        established: &BTreeSet<RevisionEffectId>,
        seeds: &[(u64, DurableRevisionDescriptor, u32)],
    ) -> Result<Self, DurabilityError> {
        let mut file = OpenOptions::new().read(true).write(true).open(path)?;
        file.lock()?;
        let (state, truncated) =
            Self::scan_reader_seeded(&mut file, established, None, seeds, None, false, None)?;
        debug_assert!(!truncated);
        file.seek(SeekFrom::End(0))?;
        Ok(Self {
            path: path.to_path_buf(),
            file,
            start_offset: 0,
            state,
            poisoned: false,
            crypto: None,
            nonce_sequence: None,
            extent_owner1092: Arc::new(()),
            checkpoint_stage_owner_h0012: std::sync::Weak::new(),
        })
    }

    pub(crate) fn open(path: &Path) -> Result<Self, DurabilityError> {
        Self::open_with_frontier(path, &BTreeSet::new())
    }

    pub(crate) fn open_with_frontier(
        path: &Path,
        established: &BTreeSet<RevisionEffectId>,
    ) -> Result<Self, DurabilityError> {
        let mut file = OpenOptions::new().read(true).write(true).open(path)?;
        file.lock()?;
        file.seek(SeekFrom::Start(0))?;
        let state = Self::scan_reader(&mut file, established)?;
        file.seek(SeekFrom::End(0))?;
        Ok(Self {
            path: path.to_path_buf(),
            file,
            start_offset: 0,
            state,
            poisoned: false,
            crypto: None,
            nonce_sequence: None,
            extent_owner1092: Arc::new(()),
            checkpoint_stage_owner_h0012: std::sync::Weak::new(),
        })
    }

    pub(crate) fn open_recovering_torn_tail_bound_to_issuer(
        path: &Path,
        established: &BTreeSet<RevisionEffectId>,
        expected_generation: u64,
        expected_base: RevisionId,
        certified_next_lsn: u64,
        certified_root: [u8; 32],
    ) -> Result<Self, DurabilityError> {
        let mut file = OpenOptions::new().read(true).write(true).open(path)?;
        file.lock()?;
        file.seek(SeekFrom::Start(0))?;
        let (state, truncated) = Self::scan_reader_with_issuer_floor(
            &mut file,
            established,
            Some((certified_next_lsn, certified_root)),
        )?;
        if state.generation != expected_generation || state.base_revision != expected_base {
            return Err(invalid(
                "native torn-tail recovery rejects foreign generation or base",
            ));
        }
        if truncated {
            file.set_len(
                u64::try_from(state.encoded_len).map_err(|_| DurabilityError::PayloadTooLarge)?,
            )?;
            file.sync_all()?;
            let parent = path
                .parent()
                .ok_or(invalid("native journal path has no parent"))?;
            File::open(parent)?.sync_all()?;
        }
        file.seek(SeekFrom::End(0))?;
        Ok(Self {
            path: path.to_path_buf(),
            file,
            start_offset: 0,
            state,
            poisoned: false,
            crypto: None,
            nonce_sequence: None,
            extent_owner1092: Arc::new(()),
            checkpoint_stage_owner_h0012: std::sync::Weak::new(),
        })
    }

    /// The container owns the exclusive file lock.  A CFNA journal occupies
    /// exactly the active journal byte range following a published generation;
    /// it never creates a sidecar or reinterprets legacy WAL frames.
    pub(crate) fn create_in_region(
        path: &Path,
        mut file: File,
        start_offset: u64,
        generation: u64,
        base: RevisionId,
        first_lsn: u64,
        established: &BTreeSet<RevisionEffectId>,
        seeds: &[(u64, DurableRevisionDescriptor, u32)],
        crypto: Option<StorageAeadCodec>,
    ) -> Result<Self, DurabilityError> {
        let encoded = header(generation, base, first_lsn, established, crypto.is_some())?;
        if file.metadata()?.len() != start_offset {
            return Err(invalid(
                "native single-file journal must start at the exact container append boundary",
            ));
        }
        let mut state =
            NativeCausalJournalState::new(generation, base, first_lsn, &encoded, established);
        state.seed_prepared_cut(seeds)?;
        file.seek(SeekFrom::Start(start_offset))?;
        crate::store::publication_io_h0009::write_all(&mut file, &encoded)?;
        crate::store::publication_io_h0009::sync_all(&file)?;
        let nonce_sequence = crypto
            .as_ref()
            .map(|_| StorageNonceSequence::random())
            .transpose()?;
        Ok(Self {
            path: path.to_path_buf(),
            file,
            start_offset,
            state,
            poisoned: false,
            crypto,
            nonce_sequence,
            extent_owner1092: Arc::new(()),
            checkpoint_stage_owner_h0012: std::sync::Weak::new(),
        })
    }

    pub(crate) fn scan_complete_bytes(
        bytes: &[u8],
        generation: u64,
        base: RevisionId,
        first_lsn: u64,
        established: &BTreeSet<RevisionEffectId>,
        seeds: &[(u64, DurableRevisionDescriptor, u32)],
        crypto: Option<&StorageAeadCodec>,
    ) -> Result<RecoveryScan, DurabilityError> {
        let (state, torn) = Self::scan_reader_seeded(
            &mut std::io::Cursor::new(bytes),
            established,
            None,
            seeds,
            crypto,
            false,
            None,
        )?;
        if torn
            || state.generation != generation
            || state.base_revision != base
            || state.next_lsn < first_lsn
            || state.encoded_len != bytes.len()
        {
            return Err(invalid(
                "historical CFNA archive fails complete native causal verification",
            ));
        }
        Ok(state.recovery_scan())
    }

    pub(crate) fn open_in_region(
        path: &Path,
        start_offset: u64,
        end_offset: u64,
        generation: u64,
        base: RevisionId,
        first_lsn: u64,
        established: &BTreeSet<RevisionEffectId>,
        seeds: &[(u64, DurableRevisionDescriptor, u32)],
        crypto: Option<StorageAeadCodec>,
    ) -> Result<Self, DurabilityError> {
        let file = OpenOptions::new().read(true).write(true).open(path)?;
        Self::open_in_region_on_file1029(
            path,
            file,
            start_offset,
            end_offset,
            generation,
            base,
            first_lsn,
            established,
            seeds,
            crypto,
            false,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn open_in_region_on_file1029(
        path: &Path,
        mut file: File,
        start_offset: u64,
        end_offset: u64,
        generation: u64,
        base: RevisionId,
        first_lsn: u64,
        established: &BTreeSet<RevisionEffectId>,
        seeds: &[(u64, DurableRevisionDescriptor, u32)],
        crypto: Option<StorageAeadCodec>,
        recover_torn_tail: bool,
    ) -> Result<Self, DurabilityError> {
        let length = file.metadata()?.len();
        if end_offset > length || end_offset < start_offset + HEADER_LEN as u64 {
            return Err(invalid("native single-file journal range is incomplete"));
        }
        file.seek(SeekFrom::Start(start_offset))?;
        let (state, torn) = Self::scan_reader_seeded(
            &mut file,
            established,
            None,
            seeds,
            crypto.as_ref(),
            recover_torn_tail,
            Some(end_offset),
        )?;
        if (!recover_torn_tail && torn)
            || state.generation != generation
            || state.base_revision != base
            || state.next_lsn < first_lsn
            || (!torn
                && u64::try_from(state.encoded_len)
                    .map_err(|_| DurabilityError::PayloadTooLarge)?
                    != end_offset - start_offset)
        {
            return Err(invalid(
                "native single-file journal does not match its published root",
            ));
        }
        if torn {
            if !recover_torn_tail || end_offset != length {
                return Err(invalid(
                    "native torn-tail recovery requires the unsealed active endpoint",
                ));
            }
            file.set_len(
                start_offset
                    .checked_add(state.encoded_len as u64)
                    .ok_or(DurabilityError::PayloadTooLarge)?,
            )?;
            file.sync_all()?;
        }
        file.seek(SeekFrom::End(0))?;
        let nonce_sequence = crypto
            .as_ref()
            .map(|_| StorageNonceSequence::random())
            .transpose()?;
        Ok(Self {
            path: path.to_path_buf(),
            file,
            start_offset,
            state,
            poisoned: false,
            crypto,
            nonce_sequence,
            extent_owner1092: Arc::new(()),
            checkpoint_stage_owner_h0012: std::sync::Weak::new(),
        })
    }

    /// Changes the initial empty SingleFile journal LSN before importing a portable
    /// checkpoint that preserves older unresolved PREPARE identities.
    pub(crate) fn rebase_empty_region_first_lsn(
        &mut self,
        first_lsn: u64,
    ) -> Result<(), DurabilityError> {
        if self.poisoned
            || first_lsn <= self.state.next_lsn
            || self.state.encoded_len != HEADER_LEN
            || !self.state.prepares.is_empty()
            || !self.state.committed.is_empty()
            || !self.state.authority_frames.is_empty()
            || !self.state.seals.is_empty()
            || self.file.metadata()?.len() != self.start_offset + HEADER_LEN as u64
        {
            return Err(invalid(
                "native persistence-image LSN rebase requires an unused initial CFNA region",
            ));
        }
        let initial = self.state.initial_frontier.clone();
        let encoded = header(
            self.state.generation,
            self.state.base_revision,
            first_lsn,
            &initial,
            self.crypto.is_some(),
        )?;
        self.file.seek(SeekFrom::Start(self.start_offset))?;
        self.file.write_all(&encoded)?;
        self.file.sync_all()?;
        self.state = NativeCausalJournalState::new(
            self.state.generation,
            self.state.base_revision,
            first_lsn,
            &encoded,
            &initial,
        );
        Ok(())
    }

    pub(crate) fn pin_replay_range_h0006(&self) -> Result<NativeReplayRangeH0006, DurabilityError> {
        let end = self
            .start_offset
            .checked_add(self.region_len())
            .ok_or(DurabilityError::PayloadTooLarge)?;
        if self.poisoned || self.file.metadata()?.len() != end {
            return Err(invalid(
                "native replay capture requires the healthy active endpoint",
            ));
        }
        Ok(NativeReplayRangeH0006 {
            file: crate::pinned_read_h0006::PinnedReadCursorH0006::new(&self.file, &self.path)?,
            start: self.start_offset,
            cut: NativeMigrationCut1091::from_state(&self.state),
            crypto: self.crypto.clone(),
            has_stage_h0011: !self.state.checkpoint_stages_h0011.is_empty(),
        })
    }

    pub(crate) fn region_start(&self) -> u64 {
        self.start_offset
    }
    pub(crate) fn region_len(&self) -> u64 {
        self.state.encoded_len as u64
    }
    /// Hash only the active persisted CFNA extent, not the surrounding container.
    pub(crate) fn active_region_sha2561047(&self) -> Result<[u8; 32], DurabilityError> {
        let expected = self
            .start_offset
            .checked_add(self.region_len())
            .ok_or(DurabilityError::PayloadTooLarge)?;
        let mut reader = self.file.try_clone()?;
        if reader.metadata()?.len() != expected {
            return Err(invalid(
                "active journal extent differs from pinned native owner",
            ));
        }
        if !self.state.checkpoint_stages_h0011.is_empty() {
            return Ok(checkpoint_stage_tail_commitment_h0011(
                NativeMigrationCut1091::from_state(&self.state),
            ));
        }
        reader.seek(SeekFrom::Start(self.start_offset))?;
        let mut digest = Sha256::new();
        let mut remaining = self.region_len();
        let mut chunk = [0_u8; 64 * 1024];
        while remaining != 0 {
            let len = remaining.min(chunk.len() as u64) as usize;
            reader.read_exact(&mut chunk[..len])?;
            digest.update(&chunk[..len]);
            remaining -= len as u64;
        }
        if reader.metadata()?.len() != expected {
            return Err(invalid("active journal extent changed during source read"));
        }
        Ok(digest.finalize().into())
    }
    pub(crate) fn reset_region_writer_after_compaction(&mut self) -> Result<(), DurabilityError> {
        self.file.seek(SeekFrom::End(0))?;
        Ok(())
    }

    pub(crate) fn state(&self) -> &NativeCausalJournalState {
        &self.state
    }

    /// The container and native journal may share an OS file cursor. Always
    /// bind the write position to the exact certified physical endpoint.
    fn position_append1029(&mut self) -> Result<(), DurabilityError> {
        let expected = self
            .start_offset
            .checked_add(self.state.encoded_len as u64)
            .ok_or(DurabilityError::PayloadTooLarge)?;
        match self.file.seek(SeekFrom::End(0)) {
            Ok(actual) if actual == expected => Ok(()),
            Ok(_) => {
                self.poisoned = true;
                Err(invalid(
                    "native journal append endpoint differs from certified state",
                ))
            }
            Err(error) => {
                self.poisoned = true;
                Err(error.into())
            }
        }
    }

    fn append(&mut self, kind: u8, body: &[u8]) -> Result<u64, DurabilityError> {
        if self.poisoned {
            return Err(DurabilityError::Poisoned);
        }
        if body.len() > MAX_RECORD - 9 {
            return Err(DurabilityError::PayloadTooLarge);
        }
        let lsn = self.state.next_lsn;
        let mut record = JournalBuffer::with_capacity_in(9 + body.len(), JournalAllocation);
        record.push(kind);
        record.extend_from_slice(&lsn.to_le_bytes());
        record.extend_from_slice(body);
        self.append_record1036(record)
    }

    fn append_record1036(&mut self, record: JournalBuffer) -> Result<u64, DurabilityError> {
        if self.poisoned {
            return Err(DurabilityError::Poisoned);
        }
        if record.len() > MAX_RECORD {
            return Err(DurabilityError::PayloadTooLarge);
        }
        let operation = self.state.preflight(&record)?;
        self.append_admitted_record1090(record, operation)
    }

    /// The one-shot runtime PREPARE is independently admitted and written
    /// exactly as before, but is not a promised durable result. A successful
    /// COMMIT syncs both records on this same owned append file. A torn or
    /// incomplete PREPARE still cannot lead to a visible COMMIT in recovery.
    fn append_deferred_prepare1708(
        &mut self,
        record: JournalBuffer,
    ) -> Result<u64, DurabilityError> {
        if self.poisoned {
            return Err(DurabilityError::Poisoned);
        }
        if record.len() > MAX_RECORD {
            return Err(DurabilityError::PayloadTooLarge);
        }
        let operation = self.state.preflight(&record)?;
        self.append_admitted_record_with_fence1708(record, operation, false)
    }

    fn append_admitted_record1090(
        &mut self,
        record: JournalBuffer,
        operation: NativeCausalOperation,
    ) -> Result<u64, DurabilityError> {
        self.append_admitted_record_with_fence1708(record, operation, true)
    }

    fn append_admitted_record_with_fence1708(
        &mut self,
        record: JournalBuffer,
        operation: NativeCausalOperation,
        sync: bool,
    ) -> Result<u64, DurabilityError> {
        let kind = record[0];
        let joint1018 = kind == 4 && record.get(15) == Some(&40);
        let stored = if let Some(crypto) = self.crypto.as_ref() {
            let nonce = self
                .nonce_sequence
                .as_mut()
                .ok_or(invalid("native encrypted journal has no nonce issuer"))?
                .next_nonce()?;
            crypto.seal_owned1313(
                StorageEncryptionDomain::Wal,
                nonce,
                &single_file_causal_aad(&self.state),
                record,
            )?
        } else {
            record
        };
        if stored.len() > MAX_RECORD {
            return Err(DurabilityError::PayloadTooLarge);
        }
        let new_root = advance(&self.state.root, &stored);
        self.append_stored_record1091(stored, new_root, operation, kind, joint1018, sync)
    }

    /// Only canonical admitted records or a single-use sealer bound to this
    /// exact physical prefix may reach this append owner.
    fn append_stored_record1091(
        &mut self,
        stored: JournalBuffer,
        new_root: [u8; 32],
        operation: NativeCausalOperation,
        _kind: u8,
        _joint1018: bool,
        sync: bool,
    ) -> Result<u64, DurabilityError> {
        // No other append is allowed to acknowledge without its old fence.
        assert!(
            sync || (_kind == 1
                && !_joint1018
                && matches!(&operation, NativeCausalOperation::Prepare(_)))
        );
        let lsn = self.state.next_lsn;
        self.position_append1029()?;
        #[cfg(test)]
        if _kind == 2 && self.start_offset != 0 {
            if let Some(expected_file) = std::env::var_os("CFMD_CONT565_WAL_FILE") {
                if self.path == Path::new(&expected_file) {
                    let point = std::env::var("CFMD_CONT565_WAL_POINT")
                        .map_err(|_| invalid("missing native crash injection point"))?;
                    match point.as_str() {
                        "torn-synced" => {
                            self.file.write_all(&(stored.len() as u32).to_le_bytes())?;
                            self.file.write_all(&stored[..stored.len() / 2])?;
                            self.file.sync_all()?;
                        }
                        "full-unflushed" => {
                            self.file.write_all(&(stored.len() as u32).to_le_bytes())?;
                            self.file.write_all(&stored)?;
                            self.file.write_all(&new_root)?;
                        }
                        _ => return Err(invalid("unknown native CFNA crash injection point")),
                    }
                    std::fs::write(self.path.with_extension("cont565-ready"), point.as_bytes())?;
                    loop {
                        std::thread::park();
                    }
                }
            }
        }
        #[cfg(all(test, target_os = "linux"))]
        if _joint1018 {
            crate::replication::authority::joint_crash1018("native-before");
            if std::env::var("CFMD_CONT1018_KILL").ok().as_deref() == Some("native-torn") {
                self.file.write_all(&(stored.len() as u32).to_le_bytes())?;
                self.file.write_all(&stored[..stored.len() / 2])?;
                self.file.sync_data()?;
                crate::replication::authority::joint_crash1018("native-torn");
            }
        }
        let extent_len = match &operation {
            NativeCausalOperation::ReserveExtent(reservation) => reservation.len,
            NativeCausalOperation::ReserveCheckpointStageH0011(len) => *len,
            _ => 0,
        };
        let extent_end = self
            .state
            .encoded_len
            .checked_add(4 + stored.len() + 32)
            .and_then(|v| v.checked_add(extent_len))
            .and_then(|v| self.start_offset.checked_add(v as u64))
            .ok_or(DurabilityError::PayloadTooLarge)?;
        let result = (|| {
            #[cfg(all(any(test, feature = "test-crash697"), target_os = "linux"))]
            if _kind == 6 {
                if let (Some(point), Some(marker)) = (
                    std::env::var_os("CFMD_CONT1168_GROUP_FAULT"),
                    std::env::var_os("CFMD_CONT1168_GROUP_MARKER"),
                ) {
                    match point.to_str() {
                        Some("before_write") => {}
                        Some("torn_body") => {
                            self.file.write_all(&(stored.len() as u32).to_le_bytes())?;
                            self.file.write_all(&stored[..stored.len() / 2])?;
                            self.file.sync_data()?;
                        }
                        Some("torn_root") => {
                            self.file.write_all(&(stored.len() as u32).to_le_bytes())?;
                            self.file.write_all(&stored)?;
                            self.file.write_all(&new_root[..16])?;
                            self.file.sync_data()?;
                        }
                        Some("after_sync") | Some("uncertain") => {
                            self.file.write_all(&(stored.len() as u32).to_le_bytes())?;
                            self.file.write_all(&stored)?;
                            self.file.write_all(&new_root)?;
                            self.file.sync_data()?;
                            if point == "uncertain" {
                                return Err(std::io::Error::other("injected group ACK loss"));
                            }
                        }
                        _ => return Err(std::io::Error::other("unknown group crash boundary")),
                    }
                    File::create(marker)?.sync_all()?;
                    loop {
                        std::thread::park();
                    }
                }
            }
            #[cfg(all(any(test, feature = "test-crash697"), target_os = "linux"))]
            if _kind == REPREPARE1153 {
                if let Some(point) = std::env::var_os("CFMD_CONT1153_REPREPARE_FAULT") {
                    if let Some(marker) = std::env::var_os("CFMD_CONT1153_REPREPARE_MARKER") {
                        match point.to_str() {
                            Some("before_write") => {}
                            Some("torn_body") => {
                                self.file.write_all(&(stored.len() as u32).to_le_bytes())?;
                                self.file.write_all(&stored[..stored.len() / 2])?;
                                self.file.sync_data()?;
                            }
                            Some("torn_root") => {
                                self.file.write_all(&(stored.len() as u32).to_le_bytes())?;
                                self.file.write_all(&stored)?;
                                self.file.write_all(&new_root[..16])?;
                                self.file.sync_data()?;
                            }
                            Some("after_sync") => {
                                self.file.write_all(&(stored.len() as u32).to_le_bytes())?;
                                self.file.write_all(&stored)?;
                                self.file.write_all(&new_root)?;
                                self.file.sync_data()?;
                            }
                            _ => {
                                return Err(std::io::Error::other(
                                    "unknown replacement PREPARE test boundary",
                                ));
                            }
                        }
                        File::create(marker)?.sync_all()?;
                        loop {
                            std::thread::park();
                        }
                    }
                }
            }
            #[cfg(all(feature = "test-crash697", target_os = "linux"))]
            if _kind == CHECKPOINT_STAGE_H0011 && extent_len != 0 {
                checkpoint_stage_crash_h0012(21)?;
                if checkpoint_stage_crash_requested_h0012(22) {
                    self.file.write_all(&(stored.len() as u32).to_le_bytes())?;
                    self.file.write_all(&stored[..stored.len() / 2])?;
                    self.file.sync_data()?;
                    checkpoint_stage_crash_h0012(22)?;
                }
            }
            crate::store::publication_io_h0009::write_all(
                &mut self.file,
                &(stored.len() as u32).to_le_bytes(),
            )?;
            crate::store::publication_io_h0009::write_all(&mut self.file, &stored)?;
            crate::store::publication_io_h0009::write_all(&mut self.file, &new_root)?;
            if extent_len != 0 {
                // Persist authenticated reservation before exposing the hole.
                crate::store::publication_io_h0009::sync_data(&self.file)?;
                #[cfg(all(feature = "test-crash697", target_os = "linux"))]
                if _kind == CHECKPOINT_STAGE_H0011 {
                    checkpoint_stage_crash_h0012(23)?;
                }
                #[cfg(test)]
                self.extent_crash_boundary1092("reservation-metadata");
                crate::store::publication_io_h0009::set_len1290(&self.file, extent_end)?;
                #[cfg(all(feature = "test-crash697", target_os = "linux"))]
                if _kind == CHECKPOINT_STAGE_H0011 {
                    checkpoint_stage_crash_h0012(24)?;
                }
            }
            #[cfg(all(test, target_os = "linux"))]
            if _joint1018 {
                crate::replication::authority::joint_crash1018("native-write");
            }
            if extent_len == 0 {
                if sync {
                    crate::store::publication_io_h0009::sync_data(&self.file)?;
                }
            } else {
                crate::store::publication_io_h0009::sync_all(&self.file)?;
                #[cfg(all(feature = "test-crash697", target_os = "linux"))]
                if _kind == CHECKPOINT_STAGE_H0011 {
                    checkpoint_stage_crash_h0012(25)?;
                }
                #[cfg(test)]
                self.extent_crash_boundary1092("reservation-geometry");
            }
            #[cfg(all(test, target_os = "linux"))]
            if _joint1018 {
                crate::replication::authority::joint_crash1018("native-sync");
            }
            Ok::<(), std::io::Error>(())
        })();
        if let Err(error) = result {
            self.poisoned = true;
            return Err(DurabilityError::Io(error));
        }
        self.state.publish(operation, new_root, stored.len());
        Ok(lsn)
    }

    /// Reissues the verified complete source records after a checkpoint cut under
    /// the destination generation's independent CFNA hash and AEAD domain.
    pub(crate) fn carry_region_since_cut(
        &self,
        target: &mut NativeCausalAppendJournal,
        first_lsn: u64,
    ) -> Result<(), DurabilityError> {
        let mut source = self.file.try_clone()?;
        source.seek(SeekFrom::Start(self.start_offset))?;
        let mut source_header = [0u8; HEADER_LEN];
        source.read_exact(&mut source_header)?;
        if &source_header[..4] != MAGIC {
            return Err(invalid(
                "native CFNA streaming carry source header mismatch",
            ));
        }
        let mut previous_root = genesis(&source_header);
        let mut previous_next_lsn = u64::from_le_bytes(source_header[24..32].try_into().unwrap());
        let mut copied_len = HEADER_LEN;
        if self
            .state
            .physical_prefix_roots
            .get(&(previous_next_lsn - 1))
            != Some(&previous_root)
        {
            return Err(invalid(
                "native CFNA streaming carry has no certified genesis",
            ));
        }
        for (&end_lsn, &expected_root) in
            self.state.physical_prefix_roots.range(previous_next_lsn..)
        {
            // target and source can be duplicates of the same locked file.
            source.seek(SeekFrom::Start(
                self.start_offset
                    .checked_add(copied_len as u64)
                    .ok_or(DurabilityError::PayloadTooLarge)?,
            ))?;
            let mut encoded_len = [0u8; 4];
            source.read_exact(&mut encoded_len)?;
            let size = u32::from_le_bytes(encoded_len) as usize;
            if !(9..=MAX_RECORD).contains(&size) {
                return Err(invalid("native streaming causal record length is invalid"));
            }
            let mut stored = JournalBuffer::new_in(JournalAllocation);
            stored.resize(size, 0);
            source.read_exact(&mut stored)?;
            let mut physical_root = [0u8; 32];
            source.read_exact(&mut physical_root)?;
            if advance(&previous_root, &stored) != physical_root || physical_root != expected_root {
                return Err(invalid("native streaming causal source hash chain changed"));
            }
            if end_lsn < previous_next_lsn {
                return Err(invalid("native streaming causal LSN interval is inverted"));
            }
            if previous_next_lsn < first_lsn && end_lsn >= first_lsn {
                return Err(invalid(
                    "native checkpoint cut splits an atomic causal group",
                ));
            }
            if previous_next_lsn >= first_lsn {
                let decoded;
                let plaintext = if let Some(crypto) = &self.crypto {
                    decoded = crypto.open(
                        StorageEncryptionDomain::Wal,
                        &single_file_causal_aad_parts1091(
                            self.state.generation,
                            self.state.base_revision,
                            previous_next_lsn,
                            &previous_root,
                        ),
                        &stored,
                    )?;
                    decoded.as_slice()
                } else {
                    stored.as_slice()
                };
                if plaintext.len() < 9
                    || u64::from_le_bytes(plaintext[1..9].try_into().unwrap()) != previous_next_lsn
                {
                    return Err(invalid(
                        "native streaming causal record LSN identity mismatch",
                    ));
                }
                match plaintext[0] {
                    EXTENT_RESERVATION1092 => {
                        // Generation carry retires the physical reservation, preserving its ordinal.
                        target.append(EXTENT_RESERVATION1092, &extent_body1092(0, [0; 32])?)?;
                    }
                    CHECKPOINT_STAGE_H0011 => {
                        // Preserve the record ordinal, not its private physical image.
                        target.append(CHECKPOINT_STAGE_H0011, &0u64.to_le_bytes())?;
                    }
                    EXTENT_PREPARE1092 => {
                        let (reservation_lsn, digest) = extent_reference1092(&plaintext[9..])?;
                        self.state
                            .extents1092
                            .get(&reservation_lsn)
                            .filter(|e| e.used && e.reservation.digest == digest)
                            .ok_or(invalid("native carried PREPARE lost its exact extent"))?;
                        let (descriptor, _, root_digest) = read_graph1096(
                            &mut source,
                            self.start_offset,
                            self.state.generation,
                            self.state.base_revision,
                            reservation_lsn,
                            &self.state.extents1092,
                            self.crypto.as_ref(),
                            false,
                        )?;
                        target.append(
                            CARRIED_TYPED_PREPARE1096,
                            &encode_carried_graph1096(&descriptor, root_digest)?,
                        )?;
                    }
                    kind => {
                        target.append(kind, &plaintext[9..])?;
                    }
                }
            }
            let extent_len = if let Some(extent) = self.state.extents1092.get(&end_lsn) {
                if extent.used {
                    verify_extent_digest1092(&mut source, self.start_offset, extent)?;
                }
                extent.reservation.len
            } else {
                self.state
                    .checkpoint_stages_h0011
                    .get(&end_lsn)
                    .copied()
                    .unwrap_or(0)
            };
            copied_len = copied_len
                .checked_add(4 + size + 32 + extent_len)
                .ok_or(DurabilityError::PayloadTooLarge)?;
            previous_root = physical_root;
            previous_next_lsn = end_lsn
                .checked_add(1)
                .ok_or(DurabilityError::LsnExhausted)?;
        }
        if copied_len != self.state.encoded_len
            || previous_root != self.state.root
            || previous_next_lsn != self.state.next_lsn
            || target.state.next_lsn != self.state.next_lsn
            || target.state.head != self.state.head
        {
            return Err(invalid(
                "native streaming causal carry cannot certify publisher endpoint",
            ));
        }
        Ok(())
    }

    /// Rebase every complete physical causal record after the pinned cut into
    /// the next generation, without reconstructing WAL frames or reissuing effects.
    pub(crate) fn carry_since_cut(
        &self,
        target: &mut NativeCausalAppendJournal,
        first_lsn: u64,
    ) -> Result<(), DurabilityError> {
        let end = self
            .start_offset
            .checked_add(self.state.encoded_len as u64)
            .ok_or(DurabilityError::PayloadTooLarge)?;
        if self.file.metadata()?.len() != end {
            return Err(invalid("native directory carry source has unverified tail"));
        }
        self.carry_region_since_cut(target, first_lsn)?;
        if self.file.metadata()?.len() != end {
            return Err(invalid(
                "native directory carry source changed during checkpoint",
            ));
        }
        Ok(())
    }

    pub(crate) fn reserve_migration_sealer1091(
        &mut self,
    ) -> Result<(NativeMigrationCut1091, NativeMigrationSealer1091), DurabilityError> {
        if self.poisoned {
            return Err(DurabilityError::Poisoned);
        }
        if self
            .state
            .records
            .checked_add(3)
            .is_none_or(|n| n > MAX_RECORDS)
        {
            return Err(invalid(
                "native migration requires reservation, PREPARE and COMMIT record capacity",
            ));
        }
        if self.state.next_lsn.checked_add(3).is_none() {
            return Err(DurabilityError::LsnExhausted);
        }
        let cut = NativeMigrationCut1091::from_state(&self.state);
        let crypto = match self.crypto.as_ref() {
            Some(crypto) => Some((
                crypto.clone(),
                self.nonce_sequence
                    .as_mut()
                    .ok_or(invalid("native encrypted journal has no nonce issuer"))?
                    .next_nonce()?,
            )),
            None => None,
        };
        Ok((
            cut,
            NativeMigrationSealer1091 {
                cut,
                crypto,
                owner: Arc::downgrade(&self.extent_owner1092),
            },
        ))
    }

    pub(crate) fn poisoned1092(&self) -> bool {
        self.poisoned
    }

    #[cfg(test)]
    fn extent_crash_boundary1092(&self, point: &str) {
        if std::env::var("CFMD_EXTENT_CRASH_POINT1092").ok().as_deref() != Some(point)
            || std::env::var_os("CFMD_EXTENT_CRASH_PATH1092").as_deref()
                != Some(self.path.as_os_str())
        {
            return;
        }
        std::fs::write(self.path.with_extension("ready1092"), point.as_bytes()).unwrap();
        loop {
            std::thread::park();
        }
    }

    pub(crate) fn migration_cut_matches1091(&self, cut: NativeMigrationCut1091) -> bool {
        !self.poisoned && cut == NativeMigrationCut1091::from_state(&self.state)
    }

    pub(crate) fn checkpoint_stage_debt_h0012(&self) -> crate::store::ReplayCutScratchDebtH0012 {
        let reusable_tail_bytes = if self.poisoned
            || self.checkpoint_stage_owner_h0012.upgrade().is_some()
            || self
                .start_offset
                .checked_add(self.region_len())
                .is_none_or(|end| !end.is_multiple_of(4096))
        {
            0
        } else {
            self.state
                .next_lsn
                .checked_sub(1)
                .and_then(|lsn| self.state.checkpoint_stages_h0011.get(&lsn))
                .map_or(0, |len| (*len as u64) & !4095)
        };
        crate::store::ReplayCutScratchDebtH0012 {
            active_reservations: self.state.checkpoint_stages_h0011.len() as u64,
            active_reserved_bytes: self.state.checkpoint_stage_bytes_h0012 as u64,
            reusable_tail_bytes,
        }
    }

    /// Reserve page-aligned, non-semantic scratch at the current append end.
    /// Old-root recovery skips it even when only partly written. No migration
    /// PREPARE can refer to this extent. The existing CFNA reservation protocol
    /// syncs the record before extending and then syncs the geometry.
    pub(crate) fn reserve_checkpoint_stage_h0011(
        &mut self,
        generation_len: u64,
    ) -> Result<(u64, u64, Arc<()>, bool), DurabilityError> {
        if self.poisoned {
            return Err(DurabilityError::Poisoned);
        }
        if self.start_offset == 0
            || generation_len == 0
            || !generation_len.is_multiple_of(4096)
            || generation_len > MAX_CHECKPOINT_STAGE_H0011 - 4096
        {
            return Err(invalid(
                "checkpoint staging requires a single-file generation",
            ));
        }
        // Only the final authenticated scratch record can be reused: no
        // semantic record, committed root, or active stage can overlap it.
        // Keep the physical chain and ordinal unchanged, even across reopen.
        let end = self
            .start_offset
            .checked_add(self.region_len())
            .ok_or(DurabilityError::PayloadTooLarge)?;
        if self.checkpoint_stage_debt_h0012().reusable_tail_bytes >= generation_len {
            self.position_append1029()?;
            let owner = Arc::new(());
            self.checkpoint_stage_owner_h0012 = Arc::downgrade(&owner);
            return Ok((end - generation_len, end, owner, true));
        }
        let stored_len = if self.crypto.is_some() {
            StorageAeadCodec::sealed_len(17)?
        } else {
            17
        };
        let payload_start = self
            .start_offset
            .checked_add(self.region_len())
            .and_then(|n| n.checked_add((4 + stored_len + 32) as u64))
            .ok_or(DurabilityError::PayloadTooLarge)?;
        let generation_offset = payload_start
            .checked_add(4095)
            .ok_or(DurabilityError::PayloadTooLarge)?
            & !4095;
        let end = generation_offset
            .checked_add(generation_len)
            .ok_or(DurabilityError::PayloadTooLarge)?;
        let len = end - payload_start;
        self.append(CHECKPOINT_STAGE_H0011, &len.to_le_bytes())?;
        debug_assert_eq!(self.start_offset + self.region_len(), end);
        let owner = Arc::new(());
        self.checkpoint_stage_owner_h0012 = Arc::downgrade(&owner);
        Ok((generation_offset, end, owner, false))
    }

    pub(crate) fn reserve_migration_extent1092(
        &mut self,
        mut stage: StagedNativeMigration1090,
    ) -> Result<ReservedNativeMigration1092, DurabilityError> {
        if self.poisoned
            || stage.cut.generation != self.state.generation
            || stage.cut.base != self.state.base_revision
            || (!stage.online && !self.migration_cut_matches1091(stage.cut))
            || !std::ptr::eq(stage.owner.as_ptr(), Arc::as_ptr(&self.extent_owner1092))
        {
            return Err(invalid(
                "staged migration physical WAL prefix or owner changed",
            ));
        }
        if stage
            .dependencies
            .iter()
            .any(|lsn| self.state.extents1092.get(lsn).is_none_or(|e| e.used))
        {
            return Err(invalid("migration reuse extent is no longer available"));
        }
        let reservation_lsn = self.append(
            EXTENT_RESERVATION1092,
            &extent_body1092(stage.stored.len(), stage.digest)?,
        )?;
        stage.cut = NativeMigrationCut1091::from_state(&self.state);
        let remaining_calls1324 = stage.chunks1324;
        Ok(ReservedNativeMigration1092 {
            stage,
            reservation_lsn,
            written: 0,
            remaining_calls1324,
            synced: false,
        })
    }

    pub(crate) fn write_migration_extent_chunk1092(
        &mut self,
        reserved: &mut ReservedNativeMigration1092,
    ) -> Result<bool, DurabilityError> {
        self.write_migration_extent_bytes1583(reserved, false)?;
        Ok(reserved.synced)
    }
    pub(crate) fn write_migration_extent_bytes1583(
        &mut self,
        reserved: &mut ReservedNativeMigration1092,
        synchronize_detached: bool,
    ) -> Result<Option<NativeMigrationSyncPermit1583>, DurabilityError> {
        if synchronize_detached && !reserved.stage.online {
            return Err(invalid("strict migration cannot detach extent sync"));
        }
        let _phase = cfmd_allocator::AllocationPhase::start("migration1092_write_extent_chunk");
        if self.poisoned
            || reserved.stage.cut.generation != self.state.generation
            || reserved.stage.cut.base != self.state.base_revision
            || (!reserved.stage.online && !self.migration_cut_matches1091(reserved.stage.cut))
            || !std::ptr::eq(
                reserved.stage.owner.as_ptr(),
                Arc::as_ptr(&self.extent_owner1092),
            )
        {
            return Err(invalid(
                "migration extent source or physical WAL prefix changed",
            ));
        }
        let extent = self
            .state
            .extents1092
            .get(&reserved.reservation_lsn)
            .copied()
            .filter(|e| {
                !e.used
                    && e.reservation.digest == reserved.stage.digest
                    && e.reservation.len == reserved.stage.stored.len()
            })
            .ok_or(invalid("migration extent reservation identity changed"))?;
        if reserved.synced {
            return Ok(None);
        }
        let remaining_calls = reserved
            .remaining_calls1324
            .checked_sub(1)
            .ok_or(invalid("migration extent chunk authority exhausted"))?;
        let end = reserved
            .written
            .checked_add(MIGRATION_EXTENT_CHUNK1092)
            .ok_or(DurabilityError::PayloadTooLarge)?
            .min(extent.reservation.len);
        if (remaining_calls == 0) != (end == extent.reservation.len) {
            return Err(invalid(
                "migration extent differs from admitted stage chunk geometry",
            ));
        }
        let offset = self
            .start_offset
            .checked_add(extent.offset as u64)
            .and_then(|v| v.checked_add(reserved.written as u64))
            .ok_or(DurabilityError::PayloadTooLarge)?;
        // All seeks and writes run through this one physical file owner, including on Windows.
        // A cancelled or failed writer can never issue the final reference.
        let detached = synchronize_detached && end == extent.reservation.len;
        let mut file_for_sync = None;
        if let Err(error) = (|| {
            self.file.seek(SeekFrom::Start(offset))?;
            crate::store::publication_io_h0009::write_all(
                &mut self.file,
                &reserved.stage.stored[reserved.written..end],
            )?;
            if end == extent.reservation.len {
                if detached {
                    file_for_sync = Some(self.file.try_clone()?);
                } else {
                    crate::store::publication_io_h0009::sync_data(&self.file)?;
                    #[cfg(test)]
                    self.extent_crash_boundary1092("extent-synced");
                }
            } else if reserved.written == 0 {
                #[cfg(test)]
                self.extent_crash_boundary1092("extent-first-chunk");
            }
            Ok::<(), std::io::Error>(())
        })() {
            self.poisoned = true;
            return Err(error.into());
        }
        reserved.written = end;
        reserved.remaining_calls1324 = remaining_calls;
        reserved.synced = !detached && end == extent.reservation.len;
        Ok(file_for_sync.map(|file| NativeMigrationSyncPermit1583 {
            file,
            cut: reserved.stage.cut,
            reservation_lsn: reserved.reservation_lsn,
            owner: reserved.stage.owner.clone(),
            digest: reserved.stage.digest,
            len: extent.reservation.len,
        }))
    }

    pub(crate) fn finish_detached_extent_sync1583(
        &mut self,
        reserved: &mut ReservedNativeMigration1092,
        receipt: NativeMigrationSyncReceipt1583,
    ) -> Result<(), DurabilityError> {
        if self.poisoned
            || !reserved.stage.online
            || reserved.synced
            || reserved.remaining_calls1324 != 0
            || reserved.written != receipt.len
            || receipt.cut != reserved.stage.cut
            || self.state.generation != receipt.cut.generation
            || self.state.base_revision != receipt.cut.base
            || receipt.reservation_lsn != reserved.reservation_lsn
            || receipt.digest != reserved.stage.digest
            || !std::sync::Weak::ptr_eq(&receipt.owner, &reserved.stage.owner)
            || !std::ptr::eq(receipt.owner.as_ptr(), Arc::as_ptr(&self.extent_owner1092))
            || self
                .state
                .extents1092
                .get(&receipt.reservation_lsn)
                .is_none_or(|e| {
                    e.used
                        || e.reservation.digest != receipt.digest
                        || e.reservation.len != receipt.len
                })
        {
            return Err(invalid(
                "detached extent sync did not rejoin its original reservation",
            ));
        }
        receipt.result.inspect_err(|_| self.poisoned = true)?;
        #[cfg(test)]
        self.extent_crash_boundary1092("extent-synced");
        reserved.synced = true;
        Ok(())
    }

    pub(crate) fn prepare_staged_migration1090(
        &mut self,
        stage: SyncedNativeMigration1092,
    ) -> Result<DurablePrepareToken, DurabilityError> {
        if self.poisoned {
            return Err(DurabilityError::Poisoned);
        }
        if !self.migration_cut_matches1091(stage.cut)
            || !std::ptr::eq(stage.owner.as_ptr(), Arc::as_ptr(&self.extent_owner1092))
        {
            return Err(invalid(
                "migration PREPARE requires a synced extent of the exact WAL owner and prefix",
            ));
        }
        if self.state.records >= MAX_RECORDS {
            return Err(invalid("native causal journal record limit"));
        }
        let lsn = self.state.next_lsn;
        if lsn == u64::MAX {
            return Err(DurabilityError::LsnExhausted);
        }
        self.state
            .extents1092
            .get(&stage.reservation_lsn)
            .filter(|e| {
                !e.used && e.reservation.digest == stage.digest && e.reservation.len == stage.len
            })
            .ok_or(invalid("migration PREPARE extent identity changed"))?;
        if stage
            .dependencies
            .iter()
            .any(|lsn| self.state.extents1092.get(lsn).is_none_or(|e| e.used))
        {
            return Err(invalid(
                "migration reference dependency is no longer available",
            ));
        }
        let mut prepared = self.state.admit_prepare_descriptor1090(
            lsn,
            stage.descriptor,
            stage.checksum,
            self.state.head,
            |_| false,
        )?;
        prepared.checked_live_projection1300 = stage.commit_projection1300;
        let token = prepared.token;
        let mut record = record_prefix1036(EXTENT_PREPARE1092, lsn);
        record.extend_from_slice(&stage.reservation_lsn.to_le_bytes());
        record.extend_from_slice(&stage.digest);
        self.append_admitted_record1090(
            record,
            NativeCausalOperation::PrepareExtent {
                prepared,
                reservations: stage.dependencies,
            },
        )?;
        #[cfg(test)]
        self.extent_crash_boundary1092("reference-synced");
        Ok(token)
    }

    pub(crate) fn prepare_with_fence1708(
        &mut self,
        descriptor: &DurableRevisionDescriptor,
        durable_prepare: bool,
    ) -> Result<DurablePrepareToken, DurabilityError> {
        let record = prepare_record1036(self.state.next_lsn, descriptor)?;
        let lsn = if durable_prepare {
            self.append_record1036(record)?
        } else {
            self.append_deferred_prepare1708(record)?
        };
        Ok(self
            .state
            .prepares
            .get(&lsn)
            .expect("validated PREPARE is recorded")
            .token)
    }

    #[cfg(test)]
    pub(crate) fn prepare(
        &mut self,
        descriptor: &DurableRevisionDescriptor,
    ) -> Result<DurablePrepareToken, DurabilityError> {
        self.prepare_with_fence1708(descriptor, true)
    }

    pub(crate) fn reprepare1153(
        &mut self,
        prior: DurablePrepareToken,
        effect: RevisionEffectId,
    ) -> Result<DurablePrepareToken, DurabilityError> {
        let lsn = self.append(REPREPARE1153, &reprepare_body1153(prior, effect))?;
        Ok(self
            .state
            .prepares
            .get(&lsn)
            .expect("replacement PREPARE published")
            .token)
    }

    pub(crate) fn commit_shared1284(
        &mut self,
        token: DurablePrepareToken,
        effect: Arc<DurableRevisionEffectRecord>,
    ) -> Result<u64, DurabilityError> {
        if self.poisoned {
            return Err(DurabilityError::Poisoned);
        }
        let (record, operation) = self.state.admit_shared_commit1284(token, effect)?;
        self.append_admitted_record1090(record, operation)
    }

    #[cfg(test)]
    pub(crate) fn commit(
        &mut self,
        token: DurablePrepareToken,
        effect: &DurableRevisionEffectRecord,
    ) -> Result<u64, DurabilityError> {
        self.commit_shared1284(token, Arc::new(effect.clone()))
    }

    /// Publishes a whole certified contiguous group as one hash-chained disk
    /// record. A torn physical record cannot expose a partial committed group.
    /// Each member retains its exact causal PREPARE/COMMIT logical LSNs.
    pub(crate) fn commit_group(
        &mut self,
        group: &[(&DurableRevisionDescriptor, &DurableRevisionEffectRecord)],
    ) -> Result<Vec<DurableCommitReceipt>, DurabilityError> {
        if group.is_empty() {
            return Ok(Vec::new());
        }
        let stage = self.reserve_group_sealer1238()?.seal(group)?;
        self.commit_staged_group1238(stage)
    }

    pub(crate) fn reserve_group_sealer1238(
        &mut self,
    ) -> Result<NativeGroupSealer1238, DurabilityError> {
        if self.poisoned {
            return Err(DurabilityError::Poisoned);
        }
        let cut = NativeMigrationCut1091::from_state(&self.state);
        let crypto = match self.crypto.as_ref() {
            Some(crypto) => Some((
                crypto.clone(),
                self.nonce_sequence
                    .as_mut()
                    .ok_or(invalid("native encrypted journal has no nonce issuer"))?
                    .next_nonce()?,
            )),
            None => None,
        };
        Ok(NativeGroupSealer1238 {
            cut,
            crypto,
            owner: Arc::downgrade(&self.extent_owner1092),
        })
    }

    pub(crate) fn commit_staged_group1238(
        &mut self,
        stage: StagedNativeGroup1238,
    ) -> Result<Vec<DurableCommitReceipt>, DurabilityError> {
        if self.poisoned {
            return Err(DurabilityError::Poisoned);
        }
        if stage.cut != NativeMigrationCut1091::from_state(&self.state)
            || stage.owner.as_ptr() != Arc::as_ptr(&self.extent_owner1092)
            || stage.encrypted != self.crypto.is_some()
        {
            return Err(invalid("native atomic group physical prefix changed"));
        }
        let operation = self.state.admit_decoded_group1238(stage.members)?;
        self.append_stored_record1091(stage.stored, stage.new_root, operation, 6, false, true)?;
        Ok(stage.receipts)
    }

    /// Reissue an independently certified retained suffix in the destination
    /// generation's LSN and AEAD domain. Descriptor/effect identity is exact;
    /// old physical records and expired transactions are not carried.
    pub(crate) fn reissue_normalized_suffix_h0017(
        &mut self,
        expected: &RecoveryScan,
        effects: &crate::store::CausalEffectsH0007,
    ) -> Result<RecoveryScan, DurabilityError> {
        for entries in expected.committed().chunks(512) {
            let mut group = Vec::with_capacity_in(entries.len(), JournalAllocation);
            for entry in entries {
                let descriptor = entry.descriptor.as_ref();
                let id = descriptor
                    .revision_effect_id
                    .ok_or(invalid("retained native PREPARE lacks effect identity"))?;
                let effect = effects
                    .get(&id)
                    .ok_or(invalid("retained native suffix lacks causal effect"))?;
                if effect.source_revision != descriptor.source_revision
                    || effect.target_revision != descriptor.target_revision
                    || effect.transaction_id != descriptor.transaction_id
                    || effect.transaction_epoch != descriptor.idempotency_epoch
                    || effect.atomic_group1213 != descriptor.atomic_group1213
                    || effect.intent != descriptor.intent
                    || effect.change != descriptor.change.canonical_causal_projection()
                {
                    return Err(invalid(
                        "retained native causal effect diverges from source PREPARE",
                    ));
                }
                group.push((descriptor, effect.as_ref()));
            }
            self.commit_group(&group)?;
        }
        let scan = self.state().recovery_scan();
        if scan.base_revision() != expected.base_revision()
            || scan.committed().len() != expected.committed().len()
            || scan
                .committed()
                .iter()
                .zip(expected.committed())
                .any(|(a, b)| a.descriptor != b.descriptor)
            || scan.committed_transactions() != expected.committed_transactions()
            || scan.durable_revision() != expected.durable_revision()
            || !scan.unresolved_prepares().is_empty()
            || !scan.replication_authority_frames().is_empty()
            || scan.tail_status() != &TailStatus::Clean
        {
            return Err(invalid(
                "native normalized publication differs from original causal authority",
            ));
        }
        Ok(scan)
    }

    pub(crate) fn abort(&mut self, token: DurablePrepareToken) -> Result<u64, DurabilityError> {
        let mut body = token.target_revision().raw().to_le_bytes().to_vec();
        body.extend_from_slice(&encode_prepare_abort_payload(token));
        self.append(3, &body)
    }

    pub(crate) fn replication_authority(&mut self, encoded: &[u8]) -> Result<u64, DurabilityError> {
        self.append(4, encoded)
    }

    pub(crate) fn seal(&mut self, seal: &IntentSealRecord) -> Result<u64, DurabilityError> {
        self.append(5, &encode_intent_seal_payload(seal)?)
    }

    pub(crate) fn certify_original_causal_suffix(
        &self,
        base: RevisionId,
        first_lsn: u64,
        established: &BTreeSet<RevisionEffectId>,
    ) -> Result<(u64, u64, RecoveryScan, [u8; 32]), DurabilityError> {
        let mut source = BufReader::new(self.file.try_clone()?);
        source.seek(SeekFrom::Start(self.start_offset))?;
        let mut original_header = [0u8; HEADER_LEN];
        source.read_exact(&mut original_header)?;
        let mut source_root = genesis(&original_header);
        let rebased_header = header(self.state.generation, base, first_lsn, established, false)?;
        let mut suffix = NativeCausalJournalState::new(
            self.state.generation,
            base,
            first_lsn,
            &rebased_header,
            established,
        );
        let mut offset = HEADER_LEN as u64;
        let mut first_offset = None;
        let mut digest = Sha256::new();
        let mut record = JournalBuffer::new_in(JournalAllocation);
        loop {
            let mut len = [0u8; 4];
            if source.read(&mut len[..1])? == 0 {
                break;
            }
            source.read_exact(&mut len[1..])?;
            let size = u32::from_le_bytes(len) as usize;
            if !(9..=MAX_RECORD).contains(&size) {
                return Err(invalid(
                    "native retained suffix has an invalid physical record size",
                ));
            }
            resize_scan_scratch1080(&mut record, size);
            source.read_exact(&mut record)?;
            let mut checksum = [0u8; 32];
            source.read_exact(&mut checksum)?;
            source_root = advance(&source_root, &record);
            if checksum != source_root {
                return Err(corrupted(
                    offset as usize,
                    "native original causal suffix SHA mismatch",
                ));
            }
            let lsn = u64::from_le_bytes(record[1..9].try_into().unwrap());
            if lsn < first_lsn && record[0] == 6 && record.len() >= 13 {
                let member_count = u32::from_le_bytes(record[9..13].try_into().unwrap()) as u64;
                if lsn
                    .checked_add(member_count)
                    .is_some_and(|after| after > first_lsn)
                {
                    return Err(invalid(
                        "retained source boundary cuts through an atomic CFNA group",
                    ));
                }
            }
            if lsn >= first_lsn {
                if first_offset.is_none() {
                    if lsn != first_lsn {
                        return Err(invalid(
                            "native causal suffix starts inside an atomic group",
                        ));
                    }
                    first_offset = Some(offset);
                }
                suffix.apply(&record)?;
                digest.update(len);
                digest.update(&record);
                digest.update(checksum);
            }
            offset = offset
                .checked_add(4 + size as u64 + 32)
                .ok_or(DurabilityError::PayloadTooLarge)?;
        }
        if source_root != self.state.root
            || offset != self.state.encoded_len as u64
            || suffix.head != self.state.head
            || suffix.next_lsn != self.state.next_lsn
        {
            return Err(invalid(
                "native causal suffix cannot certify exact published endpoint",
            ));
        }
        let first_offset = first_offset.ok_or(invalid("native causal suffix LSN is missing"))?;
        Ok((
            first_offset,
            offset,
            suffix.recovery_scan(),
            digest.finalize().into(),
        ))
    }

    pub(crate) fn path(&self) -> &Path {
        &self.path
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::DurableRelationMutation;
    use kernel_change::RevisionEffectId;
    use kernel_model::{DatabaseState, Value};
    use kernel_persistent::PersistentVecWithPage;
    use kernel_schema::{Schema, SemanticContext, SemanticEnvironment};
    use kernel_semantics::SemanticRegistry;
    use kernel_types::{
        ClientTransactionId, RevisionId, SchemaRevisionId, SemanticEnvId, SemanticId,
    };
    use std::collections::BTreeSet;

    // Independent old whole-state-clone preflight used only as a differential oracle.
    fn reference_group1080(
        state: &NativeCausalJournalState,
        record: &[u8],
    ) -> Result<NativeCausalJournalState, DurabilityError> {
        if record.len() < 13
            || record[0] != 6
            || u64::from_le_bytes(record[1..9].try_into().unwrap()) != state.next_lsn
        {
            return Err(invalid("reference group header"));
        }
        let count = u32::from_le_bytes(record[9..13].try_into().unwrap()) as usize;
        if count < 2
            || count > MAX_GROUP * 2
            || count % 2 != 0
            || state
                .records
                .checked_add(count)
                .is_none_or(|total| total > MAX_RECORDS)
        {
            return Err(invalid("reference group count"));
        }
        let mut candidate = state.clone();
        let mut pos = 13;
        for index in 0..count {
            if record.len().saturating_sub(pos) < 4 {
                return Err(invalid("reference length"));
            }
            let size = u32::from_le_bytes(record[pos..pos + 4].try_into().unwrap()) as usize;
            pos += 4;
            if size < 9 || size > MAX_RECORD || record.len().saturating_sub(pos) < size {
                return Err(invalid("reference member"));
            }
            let member = &record[pos..pos + size];
            if member[0] != if index % 2 == 0 { 1 } else { 2 } {
                return Err(invalid("reference kind"));
            }
            candidate.apply(member)?;
            pos += size;
        }
        if pos != record.len() || candidate.prepares != state.prepares {
            return Err(invalid("reference pending mismatch"));
        }
        Ok(candidate)
    }

    fn compare_group1080(state: &NativeCausalJournalState, record: &[u8]) {
        let expected = reference_group1080(state, record);
        let mut actual = state.clone();
        let got = actual.apply(record);
        assert_eq!(got.is_ok(), expected.is_ok(), "record len {}", record.len());
        if let Ok(mut expected) = expected {
            expected.encoded_len = state.encoded_len + 4 + record.len() + 32;
            expected.root = advance(&state.root, record);
            expected.physical_prefix_roots = state.physical_prefix_roots.clone();
            expected
                .physical_prefix_roots
                .insert(expected.next_lsn - 1, expected.root);
            assert_eq!(actual.recovery_scan(), expected.recovery_scan());
            assert_eq!(actual.root, expected.root);
            assert_eq!(actual.physical_prefix_roots, expected.physical_prefix_roots);
            assert_eq!(actual.known_effects, expected.known_effects);
            assert_eq!(actual.committed_keys, expected.committed_keys);
            assert_eq!(actual.prepared_keys, expected.prepared_keys);
            assert_eq!(actual.prepared_targets, expected.prepared_targets);
            assert_eq!(actual.committed, expected.committed);
            assert_eq!(actual.last_effect, expected.last_effect);
            assert_eq!(actual.records, expected.records);
            assert_eq!(actual.next_lsn, expected.next_lsn);
            assert_eq!(actual.encoded_len, expected.encoded_len);
        } else {
            assert_eq!(actual.recovery_scan(), state.recovery_scan());
            assert_eq!(actual.root, state.root);
            assert_eq!(actual.physical_prefix_roots, state.physical_prefix_roots);
        }
    }

    #[test]
    fn cont1080_group_overlay_matches_clone_oracle_under_corruption() {
        let frontier = BTreeSet::from([RevisionEffectId(91), RevisionEffectId(92)]);
        let mut journal =
            NativeCausalVolatileJournal::new(1, RevisionId::new(1), 7, &frontier).unwrap();
        let first = descriptor(1, 2);
        let first_effect = effect(&first, frontier.clone());
        journal.commit_group(&[(&first, &first_effect)]).unwrap();
        let orphan = descriptor(2, 99);
        journal.prepare(&orphan).unwrap();
        let a = descriptor(2, 3);
        let b = descriptor(3, 4);
        let a_effect = effect(
            &a,
            BTreeSet::from([RevisionEffectId(2), RevisionEffectId(91)]),
        );
        let b_effect = effect(
            &b,
            BTreeSet::from([RevisionEffectId(3), RevisionEffectId(92)]),
        );
        let (group, _) =
            group_record1036(journal.state.next_lsn, &[(&a, &a_effect), (&b, &b_effect)]).unwrap();
        compare_group1080(&journal.state, &group);
        for cut in 0..group.len() {
            compare_group1080(&journal.state, &group[..cut]);
        }
        for i in 0..group.len() {
            let mut mutated = group.clone();
            mutated[i] ^= 0x80;
            compare_group1080(&journal.state, &mutated);
        }
        let mut trailing = group.clone();
        trailing.push(0);
        compare_group1080(&journal.state, &trailing);
        let mut near_limit = journal.state.clone();
        near_limit.next_lsn = u64::MAX - 1;
        let (mut last, _) = group_record1036(u64::MAX - 2, &[(&a, &a_effect)]).unwrap();
        last[1..9].copy_from_slice(&(u64::MAX - 1).to_le_bytes());
        last[18..26].copy_from_slice(&(u64::MAX - 1).to_le_bytes());
        let first_len = u32::from_le_bytes(last[13..17].try_into().unwrap()) as usize;
        let commit = 17 + first_len + 4;
        last[commit + 1..commit + 9].copy_from_slice(&u64::MAX.to_le_bytes());
        last[commit + 9..commit + 17].copy_from_slice(&(u64::MAX - 1).to_le_bytes());
        compare_group1080(&near_limit, &last);
    }

    #[test]
    fn cont1239_group_roster_prefix_oracle() {
        let frontier = BTreeSet::from([RevisionEffectId(91)]);
        let journal =
            NativeCausalVolatileJournal::new(1, RevisionId::new(1), 7, &frontier).unwrap();
        let a = descriptor(1, 2);
        let b = descriptor(2, 3);
        let a_effect = effect(&a, frontier.clone());
        let b_effect = effect(&b, BTreeSet::from([a_effect.id]));
        let (valid, _) =
            group_record1036(journal.state.next_lsn, &[(&a, &a_effect), (&b, &b_effect)]).unwrap();
        assert!(reference_group1080(&journal.state, &valid).is_ok());
        compare_group1080(&journal.state, &valid);
        let future = effect(&a, BTreeSet::from([RevisionEffectId(91), b_effect.id]));
        let (invalid, _) =
            group_record1036(journal.state.next_lsn, &[(&a, &future), (&b, &b_effect)]).unwrap();
        assert!(reference_group1080(&journal.state, &invalid).is_err());
        compare_group1080(&journal.state, &invalid);
        let (duplicate, _) =
            group_record1036(journal.state.next_lsn, &[(&a, &a_effect), (&a, &a_effect)]).unwrap();
        assert!(reference_group1080(&journal.state, &duplicate).is_err());
        compare_group1080(&journal.state, &duplicate);
        let roster = [(RevisionEffectId(2), 1), (RevisionEffectId(7), 0)];
        assert!(prefix_contains1239(&roster, &RevisionEffectId(7), 1));
        assert!(!prefix_contains1239(&roster, &RevisionEffectId(2), 1));
        assert!(prefix_contains1239(&roster, &RevisionEffectId(2), 2));
    }

    #[global_allocator]
    static GROUP_TEST_HEAP1080: cfmd_allocator::HeapProbe = cfmd_allocator::HeapProbe;

    #[test]
    #[ignore = "isolated bounded overlay R&D; run with --ignored --nocapture --test-threads=1"]
    fn cont1080_group_overlay_abba() {
        use cfmd_allocator::{HeapProbe, JournalAllocation};
        use std::time::Instant;
        let history: u64 = std::env::var("CFMD_GROUP_HISTORY")
            .unwrap_or_else(|_| "4096".into())
            .parse()
            .unwrap();
        let group_len: usize = std::env::var("CFMD_GROUP_LEN")
            .unwrap_or_else(|_| "8".into())
            .parse()
            .unwrap();
        let variant = std::env::var("CFMD_GROUP_VARIANT").unwrap_or_else(|_| "new".into());
        let mut journal =
            NativeCausalVolatileJournal::new(1, RevisionId::new(1), 1, &BTreeSet::new()).unwrap();
        for i in 1..=history {
            let d = descriptor(i, i + 1);
            let e = effect(
                &d,
                if i == 1 {
                    BTreeSet::new()
                } else {
                    BTreeSet::from([RevisionEffectId(i as u128)])
                },
            );
            journal.commit_group(&[(&d, &e)]).unwrap();
        }
        let descriptors: Vec<_> = (history + 1..history + 1 + group_len as u64)
            .map(|i| descriptor(i, i + 1))
            .collect();
        let effects: Vec<_> = descriptors
            .iter()
            .map(|d| {
                effect(
                    d,
                    if d.source_revision.raw() == 1 {
                        BTreeSet::new()
                    } else {
                        BTreeSet::from([RevisionEffectId(d.source_revision.raw() as u128)])
                    },
                )
            })
            .collect();
        let refs: Vec<_> = descriptors.iter().zip(&effects).collect();
        let (record, _) = group_record1036(journal.state.next_lsn, &refs).unwrap();
        compare_group1080(&journal.state, &record);
        let rounds = 16;
        let a = HeapProbe::snapshot();
        let ad = JournalAllocation::snapshot();
        let t = Instant::now();
        for _ in 0..rounds {
            if variant == "old" {
                std::hint::black_box(reference_group1080(&journal.state, &record).unwrap());
            } else {
                std::hint::black_box(journal.state.preflight(&record).unwrap());
            }
        }
        let ns = t.elapsed().as_nanos();
        let b = HeapProbe::snapshot();
        let bd = JournalAllocation::snapshot();
        println!(
            "GROUPMETRIC,{history},{group_len},{variant},{rounds},{ns},{},{},{},{},{},{},{},{}",
            b.allocations - a.allocations,
            b.grows - a.grows,
            b.requested_bytes - a.requested_bytes,
            b.live_bytes as i64 - a.live_bytes as i64,
            b.peak_live_bytes,
            bd.allocations - ad.allocations,
            bd.grows - ad.grows,
            bd.requested_bytes - ad.requested_bytes
        );
    }

    fn descriptor(source: u64, target: u64) -> DurableRevisionDescriptor {
        let registry = SemanticRegistry::default();
        let context = SemanticContext {
            schema: Schema::new(SchemaRevisionId::new(7)),
            environment: SemanticEnvironment::new(SemanticEnvId::new(9)),
        };
        let revision = kernel_revision::Revision::build(
            RevisionId::new(target),
            &context,
            &registry,
            DatabaseState::default(),
        )
        .unwrap();
        let mut descriptor = DurableRevisionDescriptor::relation_data(
            ClientTransactionId::new(target as u128),
            RevisionId::new(source),
            &revision,
            revision.semantic_revision(),
            vec![DurableRelationMutation {
                relation: SemanticId::new(11),
                inserted: vec![vec![Value::I64(target as i64)]],
                removed: Vec::new(),
                object_field_writes: Vec::new(),
                authorization: crate::DurableRelationAuthorization::default(),
            }],
            &registry,
        )
        .unwrap();
        descriptor.revision_effect_id = Some(RevisionEffectId(target as u128));
        descriptor
    }

    fn effect(
        descriptor: &DurableRevisionDescriptor,
        prerequisites: BTreeSet<RevisionEffectId>,
    ) -> DurableRevisionEffectRecord {
        DurableRevisionEffectRecord {
            atomic_group1213: None,
            id: descriptor.revision_effect_id.unwrap(),
            prerequisites,
            transaction_epoch: descriptor.idempotency_epoch,
            transaction_id: descriptor.transaction_id,
            intent: descriptor.intent.clone(),
            change: descriptor.change.canonical_causal_projection(),
            source_revision: descriptor.source_revision,
            target_revision: descriptor.target_revision,
        }
    }

    struct TestJournalDir(PathBuf);

    impl Drop for TestJournalDir {
        fn drop(&mut self) {
            std::fs::remove_dir_all(&self.0).unwrap();
        }
    }

    fn fresh_path(name: &str) -> (TestJournalDir, PathBuf) {
        let mut nonce = [0u8; 16];
        getrandom::fill(&mut nonce).unwrap();
        let dirname = nonce
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>();
        let dir = std::env::temp_dir().join(format!("cfmd-native-journal-{dirname}"));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join(name);
        (TestJournalDir(dir), path)
    }

    fn extent_fixture1092(
        path: &Path,
        profile: usize,
        generation: u64,
        base: RevisionId,
        first_lsn: u64,
        established: &BTreeSet<RevisionEffectId>,
    ) -> (NativeCausalAppendJournal, u64, Option<StorageAeadCodec>) {
        let crypto = if profile == 2 {
            Some(
                StorageAeadCodec::with_salt(
                    crate::StorageAeadAlgorithm::Aes256GcmSiv,
                    &crate::StorageEncryptionKey::try_new([0x21; 32]).unwrap(),
                    &[0x57; 32],
                )
                .unwrap(),
            )
        } else {
            None
        };
        let start = if profile == 0 { 0 } else { 128 };
        let journal = if profile == 0 {
            NativeCausalAppendJournal::create_with_frontier(
                path,
                generation,
                base,
                first_lsn,
                established,
            )
            .unwrap()
        } else {
            let mut file = OpenOptions::new()
                .create_new(true)
                .read(true)
                .write(true)
                .open(path)
                .unwrap();
            file.write_all(&[0x19; 128]).unwrap();
            NativeCausalAppendJournal::create_in_region(
                path,
                file,
                start,
                generation,
                base,
                first_lsn,
                established,
                &[],
                crypto.clone(),
            )
            .unwrap()
        };
        (journal, start, crypto)
    }

    fn extent_reopen1092(
        path: &Path,
        start: u64,
        generation: u64,
        base: RevisionId,
        first_lsn: u64,
        established: &BTreeSet<RevisionEffectId>,
        crypto: Option<StorageAeadCodec>,
    ) -> Result<NativeCausalAppendJournal, DurabilityError> {
        if start == 0 {
            NativeCausalAppendJournal::open_with_frontier(path, established)
        } else {
            NativeCausalAppendJournal::open_in_region(
                path,
                start,
                fs::metadata(path)?.len(),
                generation,
                base,
                first_lsn,
                established,
                &[],
                crypto,
            )
        }
    }

    #[test]
    fn cont1284_live_commit_shares_receipt_and_cold_decoder_reissues_same_binding() {
        for profile in 0..3 {
            let (_dir, path) = fresh_path("cont1284-shared-live-effect");
            let established = BTreeSet::new();
            let base = RevisionId::new(1);
            let (mut journal, start, crypto) =
                extent_fixture1092(&path, profile, 3, base, 1, &established);
            let descriptor = descriptor(1, 2);
            let prepare = journal.prepare(&descriptor).unwrap();
            let receipt = Arc::new(effect(&descriptor, BTreeSet::new()));
            let wrong = Arc::new(effect(
                &descriptor,
                BTreeSet::from([RevisionEffectId(999u64.into())]),
            ));
            let cut = NativeMigrationCut1091::from_state(journal.state());
            assert!(journal.commit_shared1284(prepare, wrong).is_err());
            assert_eq!(NativeMigrationCut1091::from_state(journal.state()), cut);
            let next = journal.state().next_lsn;
            assert_eq!(
                journal
                    .commit_shared1284(prepare, Arc::clone(&receipt))
                    .unwrap(),
                next
            );
            assert!(Arc::ptr_eq(
                journal.state.last_committed1501().unwrap(),
                &receipt
            ));
            let exact_root = journal.state().root;
            drop(journal);
            let cold = extent_reopen1092(&path, start, 3, base, 1, &established, crypto).unwrap();
            assert_eq!(cold.state().root, exact_root);
            let decoded = cold.state.last_committed1501().unwrap();
            assert_eq!(decoded.as_ref(), receipt.as_ref());
            assert!(!Arc::ptr_eq(decoded, &receipt));
            println!(
                "CONT1284_NATIVE_COMMIT mode={profile} shared_receipt=true reject_no_wal_change=true cold_independent=true PASS"
            );
        }
        let mut volatile =
            NativeCausalVolatileJournal::new(1, RevisionId::new(1), 1, &BTreeSet::new()).unwrap();
        let descriptor = descriptor(1, 2);
        let prepare = volatile.prepare(&descriptor).unwrap();
        let receipt = Arc::new(effect(&descriptor, BTreeSet::new()));
        volatile
            .commit_shared1284(prepare, Arc::clone(&receipt))
            .unwrap();
        assert!(Arc::ptr_eq(
            volatile.state.last_committed1501().unwrap(),
            &receipt
        ));
    }

    #[test]
    fn cont1704_native_live_published_binding_shares_exact_raw_owners() {
        use crate::domain::DurableRevisionChange as C;
        use kernel_model::Value;
        use kernel_semantics::{CarrierCommitEffect, CarrierMutation};
        fn row(change: &C) -> &Arc<kernel_model::Carrier> {
            let C::RelationData {
                carrier_effect: Some(e),
                ..
            } = change
            else {
                panic!("exact Carrier")
            };
            let [CarrierMutation::Create { new }] = e.mutations() else {
                panic!("one create")
            };
            new
        }
        for profile in 0..3 {
            let (_dir, path) = fresh_path("cont1704-prepared-owner-sharing");
            let established = BTreeSet::new();
            let base = RevisionId::new(1);
            let (mut journal, start, crypto) =
                extent_fixture1092(&path, profile, 3, base, 1, &established);
            let mut d = descriptor(1, 2);
            let make = |value| {
                CarrierCommitEffect::new(
                    base,
                    RevisionId::new(2),
                    vec![CarrierMutation::Create {
                        new: Arc::new(kernel_model::Carrier::new_relation_occurrence(
                            SemanticId::new(11),
                            Arc::new(vec![Value::I64(value)]),
                            RevisionId::new(2),
                            kernel_types::StableRowHandle {
                                slot: 0,
                                generation: 0,
                            },
                            Arc::from([]),
                        )),
                    }],
                )
            };
            let C::RelationData {
                semantic_revision,
                relation_mutations,
                carrier_effect,
            } = &mut d.change
            else {
                panic!("relation")
            };
            let semantic_revision = *semantic_revision;
            // Exact Carrier authority never keeps the legacy realized row
            // projection in PREPARE. The separately owned original intent
            // still contains that row and is independently compared.
            relation_mutations.clear();
            *carrier_effect = Some(make(2));
            let token = journal.prepare(&d).unwrap();
            let pending = &journal
                .state
                .prepares
                .get(&token.prepare_lsn())
                .unwrap()
                .descriptor;
            assert_eq!(pending.as_ref(), &d);
            let allocated_copy = Arc::downgrade(row(&pending.change));
            assert!(!Arc::ptr_eq(row(&pending.change), row(&d.change)));
            let correct = Arc::new(effect(&d, BTreeSet::new()));
            let wrong = Arc::new(DurableRevisionEffectRecord {
                change: C::RelationData {
                    semantic_revision,
                    relation_mutations: vec![],
                    carrier_effect: Some(make(700)),
                },
                ..correct.as_ref().clone()
            });
            let cut = NativeMigrationCut1091::from_state(journal.state());
            assert!(journal.commit_shared1284(token, wrong).is_err());
            assert_eq!(NativeMigrationCut1091::from_state(journal.state()), cut);
            assert!(allocated_copy.upgrade().is_some());
            journal
                .commit_shared1284(token, Arc::clone(&correct))
                .unwrap();
            assert!(allocated_copy.upgrade().is_none());
            let binding = journal.state.committed_bindings.get(0).unwrap();
            assert_eq!(binding.descriptor.as_ref(), &d);
            assert!(Arc::ptr_eq(
                row(&binding.descriptor.change),
                row(&correct.change)
            ));
            let exact_root = journal.state.root;
            drop(journal);
            let cold = extent_reopen1092(&path, start, 3, base, 1, &established, crypto).unwrap();
            assert_eq!(cold.state.root, exact_root);
            let decoded = cold.state.last_committed1501().unwrap();
            assert_eq!(decoded.as_ref(), correct.as_ref());
            assert!(!Arc::ptr_eq(row(&decoded.change), row(&correct.change)));
            assert_eq!(
                cold.state
                    .committed_bindings
                    .get(0)
                    .unwrap()
                    .descriptor
                    .as_ref(),
                &d
            );
        }
    }

    #[test]
    fn cont1501_native_append_does_not_relocate_committed_prefix() {
        for profile in 0..3 {
            let (_dir, path) = fresh_path("cont1501-native-fixed-commit-pages");
            let established = BTreeSet::new();
            let base = RevisionId::new(1);
            let (mut journal, start, crypto) =
                extent_fixture1092(&path, profile, 3, base, 1, &established);
            let mut independent = Vec::new();
            let mut prerequisites = BTreeSet::new();
            let mut pin = None;
            let mut sealed_page = None;
            for source in 1..=67 {
                let d = descriptor(source, source + 1);
                let token = journal.prepare(&d).unwrap();
                let receipt = Arc::new(effect(&d, prerequisites));
                prerequisites = BTreeSet::from([receipt.id]);
                let lsn = journal
                    .commit_shared1284(token, Arc::clone(&receipt))
                    .unwrap();
                assert_eq!((token.prepare_lsn(), lsn), (source * 2 - 1, source * 2));
                independent.push((d, receipt));
                if source == 63 {
                    let st = journal.state();
                    pin = Some((st.committed.clone(), st.committed_bindings.clone()));
                } else if source == 64 {
                    let st = journal.state();
                    sealed_page = Some((st.committed.clone(), st.committed_bindings.clone()));
                }
            }
            let (prior_effects, prior_bindings) = pin.unwrap();
            let st = journal.state();
            // The first stale partial page must copy at 64; later appends to
            // another page cannot move the completed live page.
            assert!(!prior_effects.shares_page_with(&st.committed, 0));
            assert!(!prior_bindings.shares_page_with(&st.committed_bindings, 0));
            assert_eq!(prior_effects.len(), 63);
            let (exact_effect_page, exact_binding_page) = sealed_page.unwrap();
            assert!(exact_effect_page.shares_page_with(&st.committed, 0));
            assert!(exact_binding_page.shares_page_with(&st.committed_bindings, 0));
            assert_eq!(exact_effect_page.len(), 64);
            assert_eq!(exact_binding_page.len(), 64);
            assert!(std::ptr::eq(
                &exact_binding_page[0],
                &st.committed_bindings[0]
            ));
            for (i, (d, effect)) in independent.iter().enumerate() {
                let projected = &st.committed[i];
                let binding = &st.committed_bindings[i];
                assert!(Arc::ptr_eq(projected, effect));
                assert_eq!(binding.descriptor.as_ref(), d);
                if i < 63 {
                    assert!(Arc::ptr_eq(&prior_effects[i], effect));
                    assert!(Arc::ptr_eq(
                        &prior_bindings[i].descriptor,
                        &binding.descriptor
                    ));
                }
            }
            let root = st.root;
            drop(journal);
            let cold = extent_reopen1092(&path, start, 3, base, 1, &established, crypto).unwrap();
            let cold = cold.state();
            assert_eq!(cold.root, root);
            assert_eq!(cold.committed.len(), 67);
            let scan = cold.recovery_scan();
            for (i, (d, e)) in independent.iter().enumerate() {
                assert_eq!(cold.committed[i].as_ref(), e.as_ref());
                assert_eq!(scan.committed()[i].descriptor.as_ref(), d);
            }
            println!(
                "CONT1501_WAL_COMMIT_PAGES mode={profile} published=67 oldest_pin=63 independent_cold=true PASS"
            );
        }
    }

    #[test]
    fn parallel_history_h0012_orphan_reservation_reuses_only_exact_tail() {
        for profile in [1, 2] {
            let (_dir, path) = fresh_path("h0012-orphan");
            let base = RevisionId::new(100);
            let established = BTreeSet::new();
            let (mut journal, start, crypto) =
                extent_fixture1092(&path, profile, 7, base, 1, &established);
            let (first_start, first_end, first, reused) =
                journal.reserve_checkpoint_stage_h0011(8192).unwrap();
            assert!(!reused);
            let (second_start, second_end, second, reused) =
                journal.reserve_checkpoint_stage_h0011(8192).unwrap();
            assert!(!reused && second_start >= first_end && first_start < first_end);
            let stamp = NativeMigrationCut1091::from_state(journal.state());
            let debt = journal.checkpoint_stage_debt_h0012();
            assert_eq!(debt.active_reservations, 2);
            assert_eq!(
                debt.active_reserved_bytes,
                journal
                    .state
                    .checkpoint_stages_h0011
                    .values()
                    .sum::<usize>() as u64
            );
            assert_eq!(debt.reusable_tail_bytes, 0);
            drop(second);
            let orphan_debt = journal.checkpoint_stage_debt_h0012();
            assert_eq!(orphan_debt.reusable_tail_bytes, 8192);
            for _ in 0..32 {
                let (offset, end, owner, reused) =
                    journal.reserve_checkpoint_stage_h0011(4096).unwrap();
                assert!(reused && offset == second_end - 4096 && end == second_end);
                assert_eq!(stamp, NativeMigrationCut1091::from_state(journal.state()));
                assert_eq!(fs::metadata(&path).unwrap().len(), second_end);
                drop(owner);
                assert_eq!(journal.checkpoint_stage_debt_h0012(), orphan_debt);
            }
            drop(first);
            drop(journal);
            let mut journal =
                extent_reopen1092(&path, start, 7, base, 1, &established, crypto).unwrap();
            assert_eq!(stamp, NativeMigrationCut1091::from_state(journal.state()));
            assert_eq!(journal.checkpoint_stage_debt_h0012(), orphan_debt);
            let (offset, end, owner, reused) =
                journal.reserve_checkpoint_stage_h0011(8192).unwrap();
            assert!(reused && offset == second_start && end == second_end);
            drop(owner);
            let (_, end, owner, reused) = journal.reserve_checkpoint_stage_h0011(16384).unwrap();
            assert!(!reused && end > second_end);
            drop(owner);
            journal
                .append(CHECKPOINT_STAGE_H0011, &0u64.to_le_bytes())
                .unwrap();
            let (_, later_end, owner, reused) =
                journal.reserve_checkpoint_stage_h0011(4096).unwrap();
            assert!(
                !reused && later_end > end,
                "cannot reuse a non-tail reservation"
            );
            drop(owner);
        }
    }

    #[test]
    fn cont1155_checkpoint_scratch_budget_cold_and_tail() {
        for profile in [1, 2] {
            for count_bound in [false, true] {
                let (_dir, path) = fresh_path("cont1155-stage-debt");
                let base = RevisionId::new(100);
                let established = BTreeSet::new();
                let (mut journal, start, crypto) =
                    extent_fixture1092(&path, profile, 7, base, 1, &established);
                let n = if count_bound {
                    ReplayCutScratchDebtH0012::MAX_RESERVATIONS1155 as usize
                } else {
                    1
                };
                let size = if count_bound {
                    4096
                } else {
                    ReplayCutScratchDebtH0012::MAX_PRIOR_RESERVED_BYTES1155 + 4096
                };
                for i in 0..n {
                    let (_, _, owner, reused) =
                        journal.reserve_checkpoint_stage_h0011(size).unwrap();
                    assert!(!reused);
                    drop(owner);
                    if i + 1 != n {
                        journal
                            .append(CHECKPOINT_STAGE_H0011, &0u64.to_le_bytes())
                            .unwrap();
                    }
                }
                let debt = journal.checkpoint_stage_debt_h0012();
                assert_eq!(debt.active_reservations, n as u64);
                assert!(debt.active_reserved_bytes >= n as u64 * size);
                assert!(debt.active_reserved_bytes <= (n as u64) * (size + 4095));
                assert_eq!(debt.reusable_tail_bytes, size);
                let stamp = NativeMigrationCut1091::from_state(journal.state());
                let len = fs::metadata(&path).unwrap().len();
                let (_, _, owner, reused) = journal.reserve_checkpoint_stage_h0011(4096).unwrap();
                assert!(reused);
                drop(owner);
                assert_eq!(stamp, NativeMigrationCut1091::from_state(journal.state()));
                assert_eq!(len, fs::metadata(&path).unwrap().len());
                journal
                    .append(CHECKPOINT_STAGE_H0011, &0u64.to_le_bytes())
                    .unwrap();
                let stamp = NativeMigrationCut1091::from_state(journal.state());
                let len = fs::metadata(&path).unwrap().len();
                let debt = journal.checkpoint_stage_debt_h0012();
                assert_eq!(debt.reusable_tail_bytes, 0);
                let assert_reject = |journal: &mut NativeCausalAppendJournal| {
                    assert!(matches!(
                        journal.reserve_checkpoint_stage_h0011(4096),
                        Err(DurabilityError::Protocol {
                            reason: "native checkpoint scratch budget exhausted; rotate checkpoint required",
                            ..
                        })
                    ));
                    assert_eq!(journal.checkpoint_stage_debt_h0012(), debt);
                    assert_eq!(NativeMigrationCut1091::from_state(journal.state()), stamp);
                    assert_eq!(fs::metadata(&path).unwrap().len(), len);
                    assert!(!journal.poisoned1092());
                };
                assert_reject(&mut journal);
                drop(journal);
                let mut journal =
                    extent_reopen1092(&path, start, 7, base, 1, &established, crypto).unwrap();
                assert_reject(&mut journal);
                println!(
                    "CONT1155 scratch budget profile={profile} count_bound={count_bound} reservations={} bytes={} PASS",
                    debt.active_reservations, debt.active_reserved_bytes
                );
            }
        }
    }

    fn large_descriptor1092(source: u64, target: u64) -> DurableRevisionDescriptor {
        large_descriptor_variant1093(source, target, false)
    }

    fn large_descriptor_variant1093(
        source: u64,
        target: u64,
        changed: bool,
    ) -> DurableRevisionDescriptor {
        let registry = SemanticRegistry::default();
        let context = SemanticContext {
            schema: Schema::new(SchemaRevisionId::new(7)),
            environment: SemanticEnvironment::new(SemanticEnvId::new(9)),
        };
        let revision = kernel_revision::Revision::build(
            RevisionId::new(target),
            &context,
            &registry,
            DatabaseState::default(),
        )
        .unwrap();
        let mut descriptor = DurableRevisionDescriptor::relation_data(
            ClientTransactionId::new(target as u128),
            RevisionId::new(source),
            &revision,
            revision.semantic_revision(),
            vec![DurableRelationMutation {
                relation: SemanticId::new(11),
                inserted: (0..4096)
                    .map(|i| {
                        vec![
                            Value::I64(if changed && i == 2048 { -i } else { i }),
                            Value::Text(
                                "extent-payload-64-bytes-abcdefghijklmnopqrstuvwxyz-0123456789--"
                                    .into(),
                            ),
                        ]
                    })
                    .collect(),
                removed: Vec::new(),
                object_field_writes: Vec::new(),
                authorization: crate::DurableRelationAuthorization::default(),
            }],
            &registry,
        )
        .unwrap();
        descriptor.revision_effect_id = Some(RevisionEffectId(target as u128));
        descriptor
    }

    #[test]
    fn cont1093_online_pack_survives_head_advance_and_reuses_two_ancestors() {
        for profile in 0..3 {
            let (_dir, path) = fresh_path("graph.cfnj");
            let (mut journal, start, crypto) =
                extent_fixture1092(&path, profile, 1, RevisionId::new(1), 1, &BTreeSet::new());
            let original = large_descriptor_variant1093(1, 2, false);
            let (_, sealer) = journal.reserve_migration_sealer1091().unwrap();
            let mut pending = journal
                .reserve_migration_extent1092(
                    sealer
                        .stage_graph1093(original.clone(), None, true, false)
                        .unwrap(),
                )
                .unwrap();
            let first = pending.reservation_lsn;
            let first_len = pending.stage.stored.len();
            assert!(
                !journal
                    .write_migration_extent_chunk1092(&mut pending)
                    .unwrap()
            );
            let normal = descriptor(1, 2);
            let e1 = effect(&normal, BTreeSet::new());
            let token = journal.prepare(&normal).unwrap();
            journal.commit(token, &e1).unwrap();
            while !journal
                .write_migration_extent_chunk1092(&mut pending)
                .unwrap()
            {}
            let mut stale = pending.finish().unwrap();
            let prior = stale.take_reuse1093().unwrap();
            assert!(journal.prepare_staged_migration1090(stale).is_err());
            assert!(!journal.poisoned);
            let second_desc = large_descriptor_variant1093(2, 3, true);
            let (_, sealer) = journal.reserve_migration_sealer1091().unwrap();
            let graph = encode_graph1096(Arc::new(second_desc.clone()), Some(&prior)).unwrap();
            assert!(graph.reused_bytes > graph.new_bytes);
            let stage = sealer
                .stage_graph1093(second_desc, Some(&prior), true, false)
                .unwrap();
            assert_eq!(stage.dependencies.as_slice(), &[first]);
            let second_len = stage.stored.len();
            let normal = descriptor(2, 3);
            let e2 = effect(&normal, BTreeSet::from([e1.id]));
            let token = journal.prepare(&normal).unwrap();
            journal.commit(token, &e2).unwrap();
            // An already sealed pack can reserve on a newer physical prefix.
            let mut pending = journal.reserve_migration_extent1092(stage).unwrap();
            let second = pending.reservation_lsn;
            while !journal
                .write_migration_extent_chunk1092(&mut pending)
                .unwrap()
            {}
            let mut stale = pending.finish().unwrap();
            let prior = stale.take_reuse1093().unwrap();
            assert!(journal.prepare_staged_migration1090(stale).is_err());
            let final_desc = large_descriptor_variant1093(3, 4, true);
            let graph = encode_graph1096(Arc::new(final_desc.clone()), Some(&prior)).unwrap();
            assert!(graph.reused_bytes > graph.new_bytes * 2);
            let (_, sealer) = journal.reserve_migration_sealer1091().unwrap();
            let stage = sealer
                .stage_graph1093(final_desc.clone(), Some(&prior), true, true)
                .unwrap();
            assert_eq!(stage.dependencies.as_slice(), &[first, second]);
            let final_len = stage.stored.len();
            assert!(final_len < first_len / 2);
            assert_eq!(stage.chunks1324, final_len.div_ceil(65_536));
            let final_effect = Arc::new(effect(&final_desc, BTreeSet::from([e2.id])));
            let stage = stage
                .with_commit_projection1300(Arc::clone(&final_effect))
                .unwrap();
            // Scope exactly the successful residual CFNA tail. Cold read_graph below is
            // an independent decoder and performs no writes; unrelated writers and
            // external freshness backends are deliberately outside this operation.
            let io = crate::store::publication_io_h0009::PublicationIoScopeH0009::start();
            let tail_before = journal.region_len();
            let mut pending = journal.reserve_migration_extent1092(stage).unwrap();
            let root = pending.reservation_lsn;
            while !journal
                .write_migration_extent_chunk1092(&mut pending)
                .unwrap()
            {}
            let synced = pending.finish().unwrap();
            let (decoded, dependencies, root_digest) = read_graph1096(
                &mut journal.file,
                journal.start_offset,
                journal.state.generation,
                journal.state.base_revision,
                root,
                &journal.state.extents1092,
                journal.crypto.as_ref(),
                true,
            )
            .unwrap();
            assert_eq!(decoded, final_desc);
            assert_eq!(
                graph_checksum1096(decoded.target_revision, root_digest),
                graph.checksum
            );
            assert_eq!(dependencies.as_slice(), &[first, second, root]);
            let token = journal.prepare_staged_migration1090(synced).unwrap();
            let sealed_cut = journal.state.root;
            assert!(
                journal
                    .commit_shared1284(token, Arc::new(final_effect.as_ref().clone()))
                    .is_err()
            );
            assert_eq!(
                journal.state.root, sealed_cut,
                "same-bytes alternate owner must not append"
            );
            journal
                .commit_shared1284(token, Arc::clone(&final_effect))
                .unwrap();
            assert!(Arc::ptr_eq(
                journal.state.last_committed1501().unwrap(),
                &final_effect
            ));
            let io = io.finish();
            let expected_writes = 9 + final_len.div_ceil(MIGRATION_EXTENT_CHUNK1092) as u64;
            assert_eq!(io.write_calls, expected_writes);
            assert_eq!(io.write_successes, expected_writes);
            assert_eq!(
                io.write_requested_bytes,
                (journal.region_len() - tail_before) as u64
            );
            assert_eq!(io.write_completed_bytes, io.write_requested_bytes);
            assert_eq!((io.sync_data_calls, io.sync_data_successes), (4, 4));
            assert_eq!((io.sync_all_calls, io.sync_all_successes), (1, 1));
            assert_eq!((io.set_len_calls1290, io.set_len_successes1290), (1, 1));
            println!(
                "CONT1290_RESIDUAL_CFNA_IO profile={profile} extent={final_len} writes={} bytes={} sync_data={} sync_all={} extend={} exact_live_owner=true PASS",
                io.write_calls,
                io.write_completed_bytes,
                io.sync_data_calls,
                io.sync_all_calls,
                io.set_len_calls1290
            );
            assert_eq!(journal.state.unreferenced_extent_bytes1092, 0);
            assert!(journal.state.extents1092.values().all(|e| e.used));
            println!(
                "CONT1093_PACK,profile={profile},first={first_len},second={second_len},final={final_len},new={},reused={}",
                graph.new_bytes, graph.reused_bytes
            );
            let first_offset = journal.state.extents1092[&first].offset;
            let root_digest = journal.state.root;
            drop(journal);
            let reopened = extent_reopen1092(
                &path,
                start,
                1,
                RevisionId::new(1),
                1,
                &BTreeSet::new(),
                crypto.clone(),
            )
            .unwrap();
            assert_eq!(reopened.state.root, root_digest);
            assert_eq!(
                reopened.state.last_committed1501().unwrap().as_ref(),
                final_effect.as_ref()
            );
            let (_out, target_path) = fresh_path("graph-carry.cfnj");
            let (mut target, tstart, tcrypto) = extent_fixture1092(
                &target_path,
                profile,
                2,
                RevisionId::new(3),
                token.prepare_lsn(),
                &BTreeSet::from([e2.id]),
            );
            reopened
                .carry_region_since_cut(&mut target, token.prepare_lsn())
                .unwrap();
            drop(target);
            let target = extent_reopen1092(
                &target_path,
                tstart,
                2,
                RevisionId::new(3),
                token.prepare_lsn(),
                &BTreeSet::from([e2.id]),
                tcrypto,
            )
            .unwrap();
            assert_eq!(
                target.state.last_committed1501().unwrap().as_ref(),
                final_effect.as_ref()
            );
            // Corruption in an older pack referenced by the new root must be
            // rejected even when the checkpoint cut is beyond its PREPARE.
            let mut file = OpenOptions::new()
                .read(true)
                .write(true)
                .open(&path)
                .unwrap();
            file.seek(SeekFrom::Start(start + first_offset as u64 + 40))
                .unwrap();
            let mut byte = [0];
            file.read_exact(&mut byte).unwrap();
            file.seek(SeekFrom::Current(-1)).unwrap();
            file.write_all(&[byte[0] ^ 1]).unwrap();
            file.sync_all().unwrap();
            drop(file);
            let (_out, p) = fresh_path("corrupt-graph-carry.cfnj");
            let cut = reopened.state.next_lsn;
            let (mut target, _, _) = extent_fixture1092(
                &p,
                profile,
                2,
                RevisionId::new(4),
                cut,
                &BTreeSet::from([final_effect.id]),
            );
            assert!(reopened.carry_region_since_cut(&mut target, cut).is_err());
            drop(reopened);
            assert!(
                extent_reopen1092(
                    &path,
                    start,
                    1,
                    RevisionId::new(1),
                    1,
                    &BTreeSet::new(),
                    crypto
                )
                .is_err()
            );
        }
    }

    #[test]
    fn cont1584_detached_extent_receipt_cannot_publish_wrong_or_unsynced_reservation() {
        for profile in 0..3 {
            let (_dir, path) = fresh_path("detached.cfnj");
            let (mut journal, _start, _crypto) =
                extent_fixture1092(&path, profile, 1, RevisionId::new(1), 1, &BTreeSet::new());
            let form = |journal: &mut NativeCausalAppendJournal, source, target| {
                let (_, seal) = journal.reserve_migration_sealer1091().unwrap();
                let stage = seal
                    .stage_graph1093(large_descriptor1092(source, target), None, true, false)
                    .unwrap();
                let mut pending = journal.reserve_migration_extent1092(stage).unwrap();
                let permit = loop {
                    if let Some(permit) = journal
                        .write_migration_extent_bytes1583(&mut pending, true)
                        .unwrap()
                    {
                        break permit;
                    }
                };
                assert!(!pending.synced);
                assert_eq!(pending.remaining_calls1324, 0);
                (pending, permit)
            };
            let (first, a) = form(&mut journal, 1, 2);
            let (mut second, b) = form(&mut journal, 1, 2);
            let before = journal.state.root;
            assert!(
                journal
                    .finish_detached_extent_sync1583(&mut second, a.synchronize())
                    .is_err()
            );
            assert!(!journal.poisoned);
            assert_eq!(journal.state.root, before);
            assert!(first.finish().is_err());
            // Same inode, different source HEAD: data synchronization remains
            // valid, but the original PREPARE source cannot publish now.
            let normal = descriptor(1, 2);
            let e = effect(&normal, BTreeSet::new());
            let token = journal.prepare(&normal).unwrap();
            journal.commit(token, &e).unwrap();
            journal
                .finish_detached_extent_sync1583(&mut second, b.synchronize())
                .unwrap();
            assert!(
                journal
                    .prepare_staged_migration1090(second.finish().unwrap())
                    .is_err()
            );
            assert!(!journal.poisoned);
            let (mut third, c) = form(&mut journal, 2, 3);
            let mut failed = c.synchronize();
            failed.result = Err(std::io::Error::other("injected detached sync failure"));
            assert!(
                journal
                    .finish_detached_extent_sync1583(&mut third, failed)
                    .is_err()
            );
            assert!(journal.poisoned);
            assert!(third.finish().is_err());
            println!(
                "CONT1584_SYNC_RECEIPT profile={profile} wrong_reservation_refused=true stale_source_refused=true exact_failed_poisoned=true PASS"
            );
        }
    }

    #[test]
    fn cont1092_extent_presealed_nonce_partial_orphan_reference_and_carry() {
        for profile in 0..3 {
            let (_dir, path) = fresh_path("extent.cfnj");
            let (mut journal, start, crypto) =
                extent_fixture1092(&path, profile, 1, RevisionId::new(1), 1, &BTreeSet::new());
            let descriptor = large_descriptor1092(1, 2);
            let (cut, a) = journal.reserve_migration_sealer1091().unwrap();
            let (same_cut, b) = journal.reserve_migration_sealer1091().unwrap();
            assert_eq!(cut, same_cut);
            let a = a.stage(descriptor.clone()).unwrap();
            let b = b.stage(descriptor.clone()).unwrap();
            let graph = encode_graph1096(Arc::new(descriptor.clone()), None).unwrap();
            assert!(a.stored.len() > MIGRATION_EXTENT_CHUNK1092 * 2);
            if let Some(codec) = &crypto {
                assert_ne!(&a.stored[6..18], &b.stored[6..18]);
                assert_eq!(
                    codec
                        .open(
                            StorageEncryptionDomain::ImmutableObject,
                            &cut.aad(),
                            &a.stored
                        )
                        .unwrap(),
                    graph.bytes.as_slice()
                );
                assert!(
                    codec
                        .open(StorageEncryptionDomain::Wal, &cut.aad(), &a.stored)
                        .is_err()
                );
            } else {
                assert_eq!(a.stored, graph.bytes);
            }
            assert_eq!(a.digest, extent_digest1092(&a.stored));
            let mut orphan = journal.reserve_migration_extent1092(a).unwrap();
            let orphan_lsn = orphan.reservation_lsn;
            assert_eq!(journal.state.head, cut.head);
            assert!(journal.state.prepares.is_empty());
            assert!(
                !journal
                    .write_migration_extent_chunk1092(&mut orphan)
                    .unwrap()
            );
            assert_eq!(orphan.written, MIGRATION_EXTENT_CHUNK1092);
            assert!(journal.reserve_migration_extent1092(b).is_err());
            assert!(!journal.poisoned);
            // The original append owner remains usable even with unwritten geometry.
            let normal = super::tests::descriptor(1, 2);
            let first_effect = effect(&normal, BTreeSet::new());
            let token = journal.prepare(&normal).unwrap();
            journal.commit(token, &first_effect).unwrap();
            assert!(
                journal
                    .write_migration_extent_chunk1092(&mut orphan)
                    .is_err()
            );
            assert!(orphan.finish().is_err());
            let first_root = journal.state.root;
            drop(journal);
            let mut journal = extent_reopen1092(
                &path,
                start,
                1,
                RevisionId::new(1),
                1,
                &BTreeSet::new(),
                crypto.clone(),
            )
            .unwrap();
            assert_eq!(journal.state.root, first_root);
            assert_eq!(journal.state.committed[0].as_ref(), &first_effect);
            assert!(journal.state.extents1092.contains_key(&orphan_lsn));
            let next = large_descriptor1092(2, 3);
            let (_, sealer) = journal.reserve_migration_sealer1091().unwrap();
            let mut reserved = journal
                .reserve_migration_extent1092(sealer.stage(next.clone()).unwrap())
                .unwrap();
            let reserved_lsn = reserved.reservation_lsn;
            let extent_offset = journal.state.extents1092[&reserved_lsn].offset;
            let extent_end = fs::metadata(&path).unwrap().len();
            let mut chunks = 1;
            while !journal
                .write_migration_extent_chunk1092(&mut reserved)
                .unwrap()
            {
                chunks += 1;
            }
            assert!(chunks > 2);
            assert_eq!(fs::metadata(&path).unwrap().len(), extent_end);
            let prepared = journal
                .prepare_staged_migration1090(reserved.finish().unwrap())
                .unwrap();
            assert_eq!(prepared.prepare_lsn(), reserved_lsn + 1);
            assert_eq!(
                prepared.prepare_payload_crc32c(),
                encode_graph1096(Arc::new(next.clone()), None)
                    .unwrap()
                    .checksum
            );
            assert!(fs::metadata(&path).unwrap().len() - extent_end <= 128);
            let expected = effect(&next, BTreeSet::from([first_effect.id]));
            journal.commit(prepared, &expected).unwrap();
            assert!(journal.state.extents1092[&reserved_lsn].used);
            assert_eq!(
                journal.state.unreferenced_extent_bytes1092,
                journal.state.extents1092[&orphan_lsn].reservation.len
            );
            // A cut after the reservation and before its referenced PREPARE
            // cannot copy the old physical address into the next generation.
            for first_lsn in [1, reserved_lsn, reserved_lsn + 1] {
                let (_target_dir, target_path) = fresh_path("carry.cfnj");
                let (base, frontier) = if first_lsn == 1 {
                    (RevisionId::new(1), BTreeSet::new())
                } else {
                    (RevisionId::new(2), BTreeSet::from([first_effect.id]))
                };
                let (mut target, tstart, tcrypto) =
                    extent_fixture1092(&target_path, profile, 2, base, first_lsn, &frontier);
                journal
                    .carry_region_since_cut(&mut target, first_lsn)
                    .unwrap();
                assert_eq!(target.state.head, journal.state.head);
                assert_eq!(target.state.next_lsn, journal.state.next_lsn);
                assert!(target.state.extents1092.is_empty());
                assert_eq!(
                    target.state.last_committed1501().unwrap().as_ref(),
                    &expected
                );
                let root = target.state.root;
                drop(target);
                let target =
                    extent_reopen1092(&target_path, tstart, 2, base, first_lsn, &frontier, tcrypto)
                        .unwrap();
                assert_eq!(target.state.root, root);
                assert_eq!(
                    target.state.last_committed1501().unwrap().as_ref(),
                    &expected
                );
            }
            let root = journal.state.root;
            drop(journal);
            let reopened = extent_reopen1092(
                &path,
                start,
                1,
                RevisionId::new(1),
                1,
                &BTreeSet::new(),
                crypto.clone(),
            )
            .unwrap();
            assert_eq!(reopened.state.root, root);
            assert_eq!(
                reopened.state.last_committed1501().unwrap().as_ref(),
                &expected
            );
            // Corrupt a referenced extent without touching its reservation or WAL chain.
            let mut file = OpenOptions::new()
                .read(true)
                .write(true)
                .open(&path)
                .unwrap();
            file.seek(SeekFrom::Start(start + extent_offset as u64 + 32))
                .unwrap();
            let mut byte = [0];
            file.read_exact(&mut byte).unwrap();
            file.seek(SeekFrom::Current(-1)).unwrap();
            file.write_all(&[byte[0] ^ 1]).unwrap();
            file.sync_all().unwrap();
            drop(file);
            let (_target_dir, target_path) = fresh_path("corrupt-carry.cfnj");
            let frontier = BTreeSet::from([expected.id]);
            let cut = reopened.state.next_lsn;
            let (mut target, _, _) =
                extent_fixture1092(&target_path, profile, 2, RevisionId::new(3), cut, &frontier);
            assert!(reopened.carry_region_since_cut(&mut target, cut).is_err());
            drop(reopened);
            assert!(
                extent_reopen1092(
                    &path,
                    start,
                    1,
                    RevisionId::new(1),
                    1,
                    &BTreeSet::new(),
                    crypto
                )
                .is_err()
            );
        }
    }

    #[test]
    fn cont1092_extent_torn_geometry_is_only_recoverable_as_unissued_tail() {
        let (_dir, path) = fresh_path("torn-reservation.cfnj");
        let (mut journal, _, _) =
            extent_fixture1092(&path, 0, 1, RevisionId::new(1), 1, &BTreeSet::new());
        let before = journal.state.root;
        let (_, sealer) = journal.reserve_migration_sealer1091().unwrap();
        let reserved = journal
            .reserve_migration_extent1092(sealer.stage(large_descriptor1092(1, 2)).unwrap())
            .unwrap();
        let reserved_root = journal.state.root;
        let truncated = journal.state.extents1092[&reserved.reservation_lsn].offset as u64 + 7;
        drop(reserved);
        drop(journal);
        let file = OpenOptions::new().write(true).open(&path).unwrap();
        file.set_len(truncated).unwrap();
        file.sync_all().unwrap();
        drop(file);
        assert!(NativeCausalAppendJournal::open(&path).is_err());
        assert!(
            NativeCausalAppendJournal::open_recovering_torn_tail_bound_to_issuer(
                &path,
                &BTreeSet::new(),
                1,
                RevisionId::new(1),
                2,
                reserved_root
            )
            .is_err()
        );
        let mut journal = NativeCausalAppendJournal::open_recovering_torn_tail_bound_to_issuer(
            &path,
            &BTreeSet::new(),
            1,
            RevisionId::new(1),
            1,
            before,
        )
        .unwrap();
        assert_eq!(journal.state.next_lsn, 1);
        assert_eq!(journal.state.encoded_len, HEADER_LEN);
        assert!(journal.state.extents1092.is_empty());
        let ordinary = descriptor(1, 2);
        let token = journal.prepare(&ordinary).unwrap();
        journal
            .commit(token, &effect(&ordinary, BTreeSet::new()))
            .unwrap();
        drop(journal);
        assert_eq!(
            NativeCausalAppendJournal::open(&path).unwrap().state.head,
            RevisionId::new(2)
        );
    }

    #[test]
    fn cont1092_extent_crash_worker() {
        let Some(path) = std::env::var_os("CFMD_EXTENT_CRASH_PATH1092") else {
            return;
        };
        let path = PathBuf::from(path);
        let profile = std::env::var("CFMD_EXTENT_CRASH_PROFILE1092")
            .unwrap()
            .parse::<usize>()
            .unwrap();
        let (mut journal, _, _) =
            extent_fixture1092(&path, profile, 1, RevisionId::new(1), 1, &BTreeSet::new());
        let descriptor = large_descriptor1092(1, 2);
        let (_, sealer) = journal.reserve_migration_sealer1091().unwrap();
        let mut reserved = journal
            .reserve_migration_extent1092(sealer.stage(descriptor.clone()).unwrap())
            .unwrap();
        while !journal
            .write_migration_extent_chunk1092(&mut reserved)
            .unwrap()
        {}
        let token = journal
            .prepare_staged_migration1090(reserved.finish().unwrap())
            .unwrap();
        journal
            .commit(token, &effect(&descriptor, BTreeSet::new()))
            .unwrap();
        journal.extent_crash_boundary1092("commit-synced");
        panic!("extent crash worker missed its durable boundary");
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn cont1092_extent_process_crash_each_durable_boundary() {
        for profile in 0..3 {
            for point in [
                "reservation-metadata",
                "reservation-geometry",
                "extent-first-chunk",
                "extent-synced",
                "reference-synced",
                "commit-synced",
            ] {
                let (_dir, path) = fresh_path("crash-extent.cfnj");
                let marker = path.with_extension("ready1092");
                let mut child = std::process::Command::new(std::env::current_exe().unwrap())
                    .arg("--exact")
                    .arg("native_causal_journal::tests::cont1092_extent_crash_worker")
                    .env("CFMD_EXTENT_CRASH_POINT1092", point)
                    .env("CFMD_EXTENT_CRASH_PATH1092", &path)
                    .env("CFMD_EXTENT_CRASH_PROFILE1092", profile.to_string())
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null())
                    .spawn()
                    .unwrap();
                let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
                while !marker.is_file() {
                    if let Some(status) = child.try_wait().unwrap() {
                        panic!("extent worker exited before {point}: {status}");
                    }
                    if std::time::Instant::now() >= deadline {
                        let _ = child.kill();
                        let _ = child.wait();
                        panic!("extent worker missed {point}");
                    }
                    std::thread::sleep(std::time::Duration::from_millis(5));
                }
                child.kill().unwrap();
                child.wait().unwrap();
                let start = if profile == 0 { 0 } else { 128 };
                let crypto = if profile == 2 {
                    Some(
                        StorageAeadCodec::with_salt(
                            crate::StorageAeadAlgorithm::Aes256GcmSiv,
                            &crate::StorageEncryptionKey::try_new([0x21; 32]).unwrap(),
                            &[0x57; 32],
                        )
                        .unwrap(),
                    )
                } else {
                    None
                };
                let mut journal = if point == "reservation-metadata" {
                    let frontier = BTreeSet::new();
                    if profile == 0 {
                        let initial =
                            genesis(&header(1, RevisionId::new(1), 1, &frontier, false).unwrap());
                        NativeCausalAppendJournal::open_recovering_torn_tail_bound_to_issuer(
                            &path,
                            &frontier,
                            1,
                            RevisionId::new(1),
                            1,
                            initial,
                        )
                        .unwrap()
                    } else {
                        let file = OpenOptions::new()
                            .read(true)
                            .write(true)
                            .open(&path)
                            .unwrap();
                        NativeCausalAppendJournal::open_in_region_on_file1029(
                            &path,
                            file,
                            start,
                            fs::metadata(&path).unwrap().len(),
                            1,
                            RevisionId::new(1),
                            1,
                            &frontier,
                            &[],
                            crypto.clone(),
                            true,
                        )
                        .unwrap()
                    }
                } else {
                    extent_reopen1092(
                        &path,
                        start,
                        1,
                        RevisionId::new(1),
                        1,
                        &BTreeSet::new(),
                        crypto.clone(),
                    )
                    .unwrap()
                };
                let committed = point == "commit-synced";
                let pending = point == "reference-synced";
                assert_eq!(
                    journal.state.head,
                    RevisionId::new(if committed { 2 } else { 1 }),
                    "{profile}/{point}"
                );
                assert_eq!(
                    journal.state.prepares.len(),
                    usize::from(pending),
                    "{profile}/{point}"
                );
                assert_eq!(
                    journal.state.committed.len(),
                    usize::from(committed),
                    "{profile}/{point}"
                );
                if committed {
                    assert_eq!(
                        journal.state.committed[0].as_ref(),
                        &effect(&large_descriptor1092(1, 2), BTreeSet::new())
                    );
                } else {
                    if pending {
                        let token = journal.state.prepares.values().next().unwrap().token;
                        assert_eq!(
                            journal
                                .state
                                .prepares
                                .values()
                                .next()
                                .unwrap()
                                .descriptor
                                .as_ref(),
                            &large_descriptor1092(1, 2)
                        );
                        journal.abort(token).unwrap();
                    }
                    let descriptor = descriptor(1, 2);
                    let token = journal.prepare(&descriptor).unwrap();
                    journal
                        .commit(token, &effect(&descriptor, BTreeSet::new()))
                        .unwrap();
                }
                let root = journal.state.root;
                drop(journal);
                let journal = extent_reopen1092(
                    &path,
                    start,
                    1,
                    RevisionId::new(1),
                    1,
                    &BTreeSet::new(),
                    crypto,
                )
                .unwrap();
                assert_eq!(journal.state.root, root);
                assert_eq!(journal.state.head, RevisionId::new(2));
                println!("CONT1092_EXTENT_CRASH,{profile},{point},PASS");
            }
        }
    }

    #[test]
    fn cont1070_compact_commit_rejects_forged_binding_and_caller() {
        let frontier = BTreeSet::from([RevisionEffectId(10), RevisionEffectId(11)]);
        let mut journal =
            NativeCausalVolatileJournal::new(1, RevisionId::new(1), 1, &frontier).unwrap();
        let descriptor = descriptor(1, 2);
        let token = journal.prepare(&descriptor).unwrap();
        let expected = effect(&descriptor, frontier);
        let root = journal.state.root;
        let mut wrong = expected.clone();
        wrong.change = crate::domain::DurableRevisionChange::FullRevision;
        assert!(journal.commit(token, &wrong).is_err());
        assert_eq!(journal.state.root, root);
        let valid = commit_record1036(2, token, &descriptor, &expected).unwrap();
        assert_eq!(valid.len(), 41 + 16 * expected.prerequisites.len());
        for offset in [9usize, 17, 21, 41] {
            let mut damaged = valid.clone();
            damaged[offset] ^= 1;
            assert!(journal.state.apply(&damaged).is_err());
            assert_eq!(journal.state.root, root);
        }
        let mut duplicate = valid.clone();
        duplicate[57..73].copy_from_slice(&valid[41..57]);
        assert!(journal.state.apply(&duplicate).is_err());
        let mut trailing = valid.clone();
        trailing.push(0);
        assert!(journal.state.apply(&trailing).is_err());
        for cut in 0..valid.len() {
            assert!(journal.state.apply(&valid[..cut]).is_err());
        }
        assert_eq!(journal.state.root, root);
        journal.commit(token, &expected).unwrap();
        assert_eq!(journal.state.committed[0].as_ref(), &expected);
    }

    #[test]
    fn cont1070_group_rejects_noncanonical_caller_projection() {
        let mut journal =
            NativeCausalVolatileJournal::new(1, RevisionId::new(1), 1, &BTreeSet::new()).unwrap();
        let first = descriptor(1, 2);
        let second = descriptor(2, 3);
        let a = effect(&first, BTreeSet::new());
        let b = effect(&second, BTreeSet::from([a.id]));
        let mut wrong = b.clone();
        wrong.transaction_id = a.transaction_id;
        let root = journal.state.root;
        assert!(
            journal
                .commit_group(&[(&first, &a), (&second, &wrong)])
                .is_err()
        );
        assert_eq!(journal.state.root, root);
        assert!(journal.state.committed.is_empty());
        journal
            .commit_group(&[(&first, &a), (&second, &b)])
            .unwrap();
        assert_eq!(journal.state.committed[0].as_ref(), &a);
        assert_eq!(journal.state.committed[1].as_ref(), &b);
    }

    #[test]
    fn cont1036_group_encoding_matches_independent_canonical_frames() {
        let first = descriptor(1, 2);
        let second = descriptor(2, 3);
        let a = effect(&first, BTreeSet::new());
        let b = effect(&second, BTreeSet::from([a.id]));
        let group = [(&first, &a), (&second, &b)];
        let (actual, receipts) = group_record1036(19, &group).unwrap();
        let mut expected = vec![6];
        expected.extend_from_slice(&19u64.to_le_bytes());
        expected.extend_from_slice(&4u32.to_le_bytes());
        for (i, (descriptor, effect)) in group.iter().enumerate() {
            let ordinal = 19 + 2 * i as u64;
            let payload = encode_prepare_payload(descriptor).unwrap();
            let mut prepare = vec![1];
            prepare.extend_from_slice(&ordinal.to_le_bytes());
            prepare.extend_from_slice(&descriptor.target_revision.raw().to_le_bytes());
            prepare.extend_from_slice(&payload);
            let mut commit = vec![2];
            commit.extend_from_slice(&(ordinal + 1).to_le_bytes());
            commit.extend_from_slice(&ordinal.to_le_bytes());
            commit.extend_from_slice(&crc32c(&payload).to_le_bytes());
            commit.extend_from_slice(&effect.id.0.to_le_bytes());
            commit.extend_from_slice(&(effect.prerequisites.len() as u32).to_le_bytes());
            for prerequisite in &effect.prerequisites {
                commit.extend_from_slice(&prerequisite.0.to_le_bytes());
            }
            assert_eq!(
                prepare_record1036(ordinal, descriptor).unwrap().as_slice(),
                prepare.as_slice()
            );
            for member in [prepare, commit] {
                expected.extend_from_slice(&(member.len() as u32).to_le_bytes());
                expected.extend_from_slice(&member);
            }
            assert_eq!(
                (receipts[i].prepare_lsn(), receipts[i].commit_lsn()),
                (ordinal, ordinal + 1)
            );
        }
        assert_eq!(actual.as_slice(), expected.as_slice());
    }

    #[test]
    fn cont964_volatile_and_disk_share_canonical_causal_state_and_root() {
        let (_dir, path) = fresh_path("volatile-parity.cfnj");
        let mut disk = NativeCausalAppendJournal::create(&path, 1, RevisionId::new(1), 1).unwrap();
        let mut volatile =
            NativeCausalVolatileJournal::new(1, RevisionId::new(1), 1, &BTreeSet::new()).unwrap();
        let first = descriptor(1, 2);
        let first_effect = effect(&first, BTreeSet::new());
        let disk_token = disk.prepare(&first).unwrap();
        let volatile_token = volatile.prepare(&first).unwrap();
        assert_eq!(disk_token, volatile_token);
        assert_eq!(
            disk.commit(disk_token, &first_effect).unwrap(),
            volatile.commit(volatile_token, &first_effect).unwrap()
        );
        let second = descriptor(2, 3);
        let second_effect = effect(&second, BTreeSet::from([first_effect.id]));
        let disk_token = disk.prepare(&second).unwrap();
        let volatile_token = volatile.prepare(&second).unwrap();
        assert_eq!(disk_token, volatile_token);
        assert_eq!(
            disk.commit(disk_token, &second_effect).unwrap(),
            volatile.commit(volatile_token, &second_effect).unwrap()
        );
        let third = descriptor(3, 4);
        let pending_disk = disk.prepare(&third).unwrap();
        let pending_volatile = volatile.prepare(&third).unwrap();
        assert_eq!(pending_disk, pending_volatile);
        assert_eq!(
            disk.abort(pending_disk).unwrap(),
            volatile.abort(pending_volatile).unwrap()
        );
        assert_eq!(
            disk.replication_authority(&[4, 5, 6]).unwrap(),
            volatile.replication_authority(&[4, 5, 6]).unwrap()
        );
        assert_eq!(volatile.state().root, disk.state().root);
        assert_eq!(volatile.state().next_lsn, disk.state().next_lsn);
        assert_eq!(
            volatile.state().recovery_scan(),
            disk.state().recovery_scan()
        );
        assert!(volatile.state().prepares.is_empty());
    }

    #[test]
    fn cont964_volatile_atomic_group_respects_head_and_retained_frontier() {
        let mut volatile = NativeCausalVolatileJournal::new(
            17,
            RevisionId::new(10),
            91,
            &BTreeSet::from([RevisionEffectId(10)]),
        )
        .unwrap();
        let first = descriptor(10, 11);
        let second = descriptor(11, 12);
        let first_effect = effect(&first, BTreeSet::from([RevisionEffectId(10)]));
        let second_effect = effect(&second, BTreeSet::from([first_effect.id]));
        let receipts = volatile
            .commit_group(&[(&first, &first_effect), (&second, &second_effect)])
            .unwrap();
        assert_eq!(receipts.len(), 2);
        assert_eq!(
            (receipts[0].prepare_lsn(), receipts[0].commit_lsn()),
            (91, 92)
        );
        assert_eq!(
            (receipts[1].prepare_lsn(), receipts[1].commit_lsn()),
            (93, 94)
        );
        assert_eq!(volatile.state().next_lsn, 95);
        assert_eq!(volatile.state().head, RevisionId::new(12));
        let scan = volatile.state().recovery_scan();
        assert_eq!(scan.base_revision(), RevisionId::new(10));
        assert_eq!(scan.committed().len(), 2);
        assert_eq!(scan.committed_transactions().len(), 2);
        for (binding, scanned) in volatile
            .state()
            .committed_bindings
            .iter()
            .zip(scan.committed())
        {
            assert!(Arc::ptr_eq(&binding.descriptor, &scanned.descriptor));
        }
        for receipt in &volatile.state().committed {
            let key = DurableTransactionKey::new(receipt.transaction_epoch, receipt.transaction_id);
            let projected = scan.committed_transactions()[&key].shared_effect().unwrap();
            assert!(Arc::ptr_eq(receipt, projected));
            assert_eq!(receipt.as_ref(), projected.as_ref());
        }
        let before_root = volatile.state().root;
        assert!(volatile.prepare(&first).is_err());
        assert_eq!(volatile.state().root, before_root);
    }

    #[test]
    fn cont1238_staged_group_requires_exact_physical_cut_and_owner() {
        for profile in 0..3 {
            let (_dir, path) = fresh_path("sealed-group.cfnj");
            let (_other_dir, other_path) = fresh_path("foreign-group.cfnj");
            let base = RevisionId::new(1);
            let established = BTreeSet::new();
            let (mut journal, start, crypto) =
                extent_fixture1092(&path, profile, 3, base, 1, &established);
            let (mut other, _, _) =
                extent_fixture1092(&other_path, profile, 3, base, 1, &established);
            let first = descriptor(1, 2);
            let second = descriptor(2, 3);
            let a = effect(&first, BTreeSet::new());
            let b = effect(&second, BTreeSet::from([a.id]));
            let group = [(&first, &a), (&second, &b)];
            let sealer = journal.reserve_group_sealer1238().unwrap();
            let competing = journal.reserve_group_sealer1238().unwrap();
            assert_eq!(sealer.cut(), competing.cut());
            if profile == 2 {
                assert_ne!(
                    sealer.crypto.as_ref().unwrap().1,
                    competing.crypto.as_ref().unwrap().1
                );
            }
            let foreign = sealer.seal(&group).unwrap();
            let stale = competing.seal(&group).unwrap();
            let old_other = fs::read(&other_path).unwrap();
            assert!(other.commit_staged_group1238(foreign).is_err());
            assert_eq!(fs::read(&other_path).unwrap(), old_other);
            assert!(!other.poisoned);
            // A physical-only reservation advances the hash/LSN but not the semantic HEAD.
            journal
                .append(CHECKPOINT_STAGE_H0011, &0u64.to_le_bytes())
                .unwrap();
            assert_eq!(journal.state.head, base);
            let before = fs::read(&path).unwrap();
            let cut = NativeMigrationCut1091::from_state(&journal.state);
            assert!(journal.commit_staged_group1238(stale).is_err());
            assert_eq!(fs::read(&path).unwrap(), before);
            assert_eq!(NativeMigrationCut1091::from_state(&journal.state), cut);
            assert!(!journal.poisoned);
            let sealer = journal.reserve_group_sealer1238().unwrap();
            let stage = sealer.seal(&group).unwrap();
            let next_root = stage.new_root;
            let expected_bytes = stage.stored.len();
            let receipts = journal.commit_staged_group1238(stage).unwrap();
            assert_eq!(
                (receipts[0].prepare_lsn(), receipts[1].commit_lsn()),
                (2, 5)
            );
            assert_eq!(journal.state.root, next_root);
            assert_eq!(journal.state.head, RevisionId::new(3));
            let expected = journal.state.recovery_scan();
            drop(journal);
            let reopened =
                extent_reopen1092(&path, start, 3, base, 1, &established, crypto).unwrap();
            assert_eq!(reopened.state.recovery_scan(), expected);
            assert_eq!(reopened.state.root, next_root);
            println!(
                "CONT1238_GROUP_WAL profile={profile} bytes={expected_bytes} stale=true foreign=true cold=true PASS"
            );
        }
    }

    #[test]
    fn cont1238_staged_group_volatile_owner_and_live_conflicts() {
        let base = RevisionId::new(1);
        let frontier = BTreeSet::new();
        let mut a = NativeCausalVolatileJournal::new(3, base, 1, &frontier).unwrap();
        let mut b = NativeCausalVolatileJournal::new(3, base, 1, &frontier).unwrap();
        let first = descriptor(1, 2);
        let second = descriptor(2, 3);
        let e1 = effect(&first, BTreeSet::new());
        let e2 = effect(&second, BTreeSet::from([e1.id]));
        let group = [(&first, &e1), (&second, &e2)];
        let staged = a.reserve_group_sealer1238().seal(&group).unwrap();
        assert!(b.commit_staged_group1238(staged).is_err());
        assert_eq!(b.state.head, base);
        let token = a.prepare(&descriptor(1, 3)).unwrap();
        let staged = a.reserve_group_sealer1238().seal(&group).unwrap();
        let before = a.state.recovery_scan();
        assert!(a.commit_staged_group1238(staged).is_err());
        assert_eq!(a.state.recovery_scan(), before);
        a.abort(token).unwrap();
        let staged = a.reserve_group_sealer1238().seal(&group).unwrap();
        a.commit_staged_group1238(staged).unwrap();
        assert_eq!(a.state.head, RevisionId::new(3));
        assert_eq!(a.state.committed.len(), 2);
        println!("CONT1238_VOLATILE_CUT foreign=true live_prepare_conflict=true PASS");
    }

    #[test]
    fn cont1238_staged_group_large_wire_roundtrip() {
        for profile in 0..3 {
            let (_dir, path) = fresh_path("large-sealed-group.cfnj");
            let base = RevisionId::new(1);
            let established = BTreeSet::new();
            let (mut journal, start, crypto) =
                extent_fixture1092(&path, profile, 3, base, 1, &established);
            let first = large_descriptor_variant1093(1, 2, false);
            let second = large_descriptor_variant1093(2, 3, true);
            let e1 = effect(&first, BTreeSet::new());
            let e2 = effect(&second, BTreeSet::from([e1.id]));
            let group = [(&first, &e1), (&second, &e2)];
            let before = journal.state.recovery_scan();
            let start_seal = std::time::Instant::now();
            let staged = journal
                .reserve_group_sealer1238()
                .unwrap()
                .seal(&group)
                .unwrap();
            let seal_ns = start_seal.elapsed().as_nanos();
            let bytes = staged.stored.len();
            assert!(bytes > 1_000_000);
            assert_eq!(journal.state.recovery_scan(), before);
            let start_append = std::time::Instant::now();
            let receipts = journal.commit_staged_group1238(staged).unwrap();
            let append_ns = start_append.elapsed().as_nanos();
            assert_eq!(receipts.len(), 2);
            let expected = journal.state.recovery_scan();
            drop(journal);
            let reopened =
                extent_reopen1092(&path, start, 3, base, 1, &established, crypto).unwrap();
            assert_eq!(reopened.state.recovery_scan(), expected);
            assert_eq!(reopened.state.committed[0].as_ref(), &e1);
            assert_eq!(reopened.state.committed[1].as_ref(), &e2);
            println!(
                "CONT1238_LARGE_WAL profile={profile} bytes={bytes} seal_ns={seal_ns} append_ns={append_ns} PASS"
            );
        }
    }

    #[test]
    fn cont958_atomic_native_group_carries_exact_causal_chain_and_lsn() {
        let (_dir, path) = fresh_path("atomic.cfnj");
        let mut journal =
            NativeCausalAppendJournal::create(&path, 1, RevisionId::new(1), 1).unwrap();
        let first = descriptor(1, 2);
        let second = descriptor(2, 3);
        let third = descriptor(3, 4);
        let effect_first = effect(&first, BTreeSet::new());
        let effect_second = effect(&second, BTreeSet::from([RevisionEffectId(2)]));
        let effects = vec![(&first, &effect_first), (&second, &effect_second)];
        let receipts = journal.commit_group(&effects).unwrap();
        assert_eq!(receipts.len(), 2);
        assert_eq!(
            (receipts[0].prepare_lsn(), receipts[0].commit_lsn()),
            (1, 2)
        );
        assert_eq!(
            (receipts[1].prepare_lsn(), receipts[1].commit_lsn()),
            (3, 4)
        );
        assert_eq!(journal.state().next_lsn, 5);
        assert_eq!(journal.state().head, RevisionId::new(3));
        assert_eq!(journal.state().committed.len(), 2);
        assert!(journal.state().prepares.is_empty());
        assert_eq!(std::fs::read(&path).unwrap()[HEADER_LEN + 4], 6);
        drop(journal);
        let recovered = NativeCausalAppendJournal::read(&path).unwrap();
        assert_eq!(recovered.recovery_scan().committed().len(), 2);
        assert_eq!(recovered.recovery_scan().committed()[1].commit_lsn, 4);
        let mut reopened = NativeCausalAppendJournal::open(&path).unwrap();
        let last_token = reopened.prepare(&third).unwrap();
        assert_eq!(last_token.prepare_lsn(), 5);
        reopened
            .commit(
                last_token,
                &effect(&third, BTreeSet::from([RevisionEffectId(3)])),
            )
            .unwrap();
        assert_eq!(
            NativeCausalAppendJournal::read(&path).unwrap().head,
            RevisionId::new(4)
        );
    }

    #[test]
    fn cont958_native_group_failed_preflight_cannot_append_prefix() {
        let (_dir, path) = fresh_path("invalid-group.cfnj");
        let mut journal =
            NativeCausalAppendJournal::create(&path, 2, RevisionId::new(1), 1).unwrap();
        let before = std::fs::read(&path).unwrap();
        let first = descriptor(1, 2);
        let second = descriptor(2, 3);
        let first_effect = effect(&first, BTreeSet::new());
        let wrong = effect(&second, BTreeSet::new());
        assert!(
            journal
                .commit_group(&[(&first, &first_effect), (&second, &wrong)])
                .is_err()
        );
        assert_eq!(std::fs::read(&path).unwrap(), before);
        assert_eq!(journal.state().next_lsn, 1);
        assert!(journal.state().committed.is_empty());
        assert!(journal.state().prepares.is_empty());
        let valid = effect(&second, BTreeSet::from([RevisionEffectId(2)]));
        journal
            .commit_group(&[(&first, &first_effect), (&second, &valid)])
            .unwrap();
        assert_eq!(journal.state().head, RevisionId::new(3));
    }

    #[test]
    fn cont958_native_group_framing_blocks_partial_group_visibility() {
        let (_dir, path) = fresh_path("torn-atomic.cfnj");
        let mut journal =
            NativeCausalAppendJournal::create(&path, 1, RevisionId::new(1), 1).unwrap();
        let first = descriptor(1, 2);
        let second = descriptor(2, 3);
        let first_effect = effect(&first, BTreeSet::new());
        let second_effect = effect(&second, BTreeSet::from([RevisionEffectId(2)]));
        journal
            .commit_group(&[(&first, &first_effect), (&second, &second_effect)])
            .unwrap();
        drop(journal);
        let good = std::fs::read(&path).unwrap();
        for truncated in [HEADER_LEN + 1, HEADER_LEN + 4 + 9, good.len() - 1] {
            std::fs::write(&path, &good[..truncated]).unwrap();
            assert!(
                NativeCausalAppendJournal::read(&path).is_err(),
                "accepted truncated {truncated}"
            );
        }
        let mut corrupted = good.clone();
        corrupted[HEADER_LEN + 4 + 9 + 5] ^= 1;
        std::fs::write(&path, &corrupted).unwrap();
        assert!(NativeCausalAppendJournal::read(&path).is_err());
        std::fs::write(&path, &good).unwrap();
        assert_eq!(
            NativeCausalAppendJournal::read(&path)
                .unwrap()
                .committed
                .len(),
            2
        );
    }

    #[test]
    fn cont958_native_group_preserves_preexisting_pending_prepare() {
        let (_dir, path) = fresh_path("pending-atomic.cfnj");
        let mut journal =
            NativeCausalAppendJournal::create(&path, 3, RevisionId::new(1), 5).unwrap();
        let orphan = descriptor(1, 9);
        let token = journal.prepare(&orphan).unwrap();
        let first = descriptor(1, 2);
        let second = descriptor(2, 3);
        let first_effect = effect(&first, BTreeSet::new());
        let second_effect = effect(&second, BTreeSet::from([RevisionEffectId(2)]));
        journal
            .commit_group(&[(&first, &first_effect), (&second, &second_effect)])
            .unwrap();
        assert_eq!(journal.state().next_lsn, 10);
        assert_eq!(journal.state().prepares.len(), 1);
        assert_eq!(
            journal
                .state()
                .prepares
                .get(&token.prepare_lsn())
                .unwrap()
                .token,
            token
        );
        drop(journal);
        let recovered = NativeCausalAppendJournal::read(&path).unwrap();
        assert_eq!(recovered.recovery_scan().unresolved_prepares().len(), 1);
        assert_eq!(recovered.recovery_scan().committed().len(), 2);
    }

    #[test]
    fn cont958_issuer_bound_torn_tail_recovery_preserves_complete_native_group() {
        let (_dir, path) = fresh_path("bound-prefix.cfnj");
        let mut writer =
            NativeCausalAppendJournal::create(&path, 13, RevisionId::new(1), 7).unwrap();
        let first = descriptor(1, 2);
        let second = descriptor(2, 3);
        let first_effect = effect(&first, BTreeSet::new());
        let second_effect = effect(&second, BTreeSet::from([RevisionEffectId(2)]));
        writer
            .commit_group(&[(&first, &first_effect), (&second, &second_effect)])
            .unwrap();
        let floor_lsn = writer.state().next_lsn;
        let floor_root = writer.state().root;
        let valid_prefix_len = writer.state().encoded_len;
        let third = descriptor(3, 4);
        let token = writer.prepare(&third).unwrap();
        writer
            .commit(
                token,
                &effect(&third, BTreeSet::from([RevisionEffectId(3)])),
            )
            .unwrap();
        drop(writer);
        let whole = std::fs::read(&path).unwrap();
        let cut = valid_prefix_len + 6;
        std::fs::write(&path, &whole[..cut]).unwrap();
        assert!(NativeCausalAppendJournal::read(&path).is_err());
        let mut recovered = NativeCausalAppendJournal::open_recovering_torn_tail_bound_to_issuer(
            &path,
            &BTreeSet::new(),
            13,
            RevisionId::new(1),
            floor_lsn,
            floor_root,
        )
        .unwrap();
        assert_eq!(recovered.state().head, RevisionId::new(3));
        assert_eq!(recovered.state().committed.len(), 2);
        assert_eq!(
            std::fs::metadata(&path).unwrap().len(),
            valid_prefix_len as u64
        );
        let third_token = recovered.prepare(&third).unwrap();
        recovered
            .commit(
                third_token,
                &effect(&third, BTreeSet::from([RevisionEffectId(3)])),
            )
            .unwrap();
        assert_eq!(recovered.state().head, RevisionId::new(4));
    }

    #[test]
    fn cont958_issuer_bound_recovery_cannot_erase_acknowledged_native_effect() {
        let (_dir, path) = fresh_path("bound-missing.cfnj");
        let mut writer =
            NativeCausalAppendJournal::create(&path, 9, RevisionId::new(1), 1).unwrap();
        let descriptor = descriptor(1, 2);
        let token = writer.prepare(&descriptor).unwrap();
        let prior_root = writer.state().root;
        let prior_lsn = writer.state().next_lsn;
        writer
            .commit(token, &effect(&descriptor, BTreeSet::new()))
            .unwrap();
        let acknowledged_root = writer.state().root;
        let acknowledged_lsn = writer.state().next_lsn;
        drop(writer);
        let contents = std::fs::read(&path).unwrap();
        std::fs::write(&path, &contents[..contents.len() - 1]).unwrap();
        let size_before = std::fs::metadata(&path).unwrap().len();
        assert!(
            NativeCausalAppendJournal::open_recovering_torn_tail_bound_to_issuer(
                &path,
                &BTreeSet::new(),
                9,
                RevisionId::new(1),
                acknowledged_lsn,
                acknowledged_root,
            )
            .is_err()
        );
        assert_eq!(std::fs::metadata(&path).unwrap().len(), size_before);
        let mut recovery = NativeCausalAppendJournal::open_recovering_torn_tail_bound_to_issuer(
            &path,
            &BTreeSet::new(),
            9,
            RevisionId::new(1),
            prior_lsn,
            prior_root,
        )
        .unwrap();
        assert_eq!(recovery.state().head, RevisionId::new(1));
        let token = recovery.state().prepares.values().next().unwrap().token;
        recovery
            .commit(token, &effect(&descriptor, BTreeSet::new()))
            .unwrap();
        assert_eq!(recovery.state().root, acknowledged_root);
    }

    #[test]
    fn cont958_issuer_bound_recovery_rejects_complete_corruption_and_foreign_root() {
        let (_dir, path) = fresh_path("bound-corrupted.cfnj");
        let mut writer =
            NativeCausalAppendJournal::create(&path, 10, RevisionId::new(1), 1).unwrap();
        let first = descriptor(1, 2);
        let token = writer.prepare(&first).unwrap();
        let certified_root = writer.state().root;
        let certified_lsn = writer.state().next_lsn;
        writer
            .commit(token, &effect(&first, BTreeSet::new()))
            .unwrap();
        drop(writer);
        let original = std::fs::read(&path).unwrap();
        let mut damaged = original.clone();
        damaged[original.len() - 33] ^= 1;
        std::fs::write(&path, &damaged).unwrap();
        assert!(
            NativeCausalAppendJournal::open_recovering_torn_tail_bound_to_issuer(
                &path,
                &BTreeSet::new(),
                10,
                RevisionId::new(1),
                certified_lsn,
                certified_root,
            )
            .is_err()
        );
        assert_eq!(std::fs::read(&path).unwrap(), damaged);
        std::fs::write(&path, &original).unwrap();
        assert!(
            NativeCausalAppendJournal::open_recovering_torn_tail_bound_to_issuer(
                &path,
                &BTreeSet::new(),
                11,
                RevisionId::new(1),
                certified_lsn,
                certified_root,
            )
            .is_err()
        );
        assert!(
            NativeCausalAppendJournal::open_recovering_torn_tail_bound_to_issuer(
                &path,
                &BTreeSet::new(),
                10,
                RevisionId::new(1),
                certified_lsn,
                [0x55; 32],
            )
            .is_err()
        );
    }

    #[test]
    fn cont1153_reprepare_seeded_carry_and_exact_record_fences() {
        let base = RevisionId::new(1);
        let frontier = BTreeSet::new();
        for profile in 0..3 {
            let (_dir, path) = fresh_path("reprepare-source.cfna");
            let (mut journal, start, crypto) =
                extent_fixture1092(&path, profile, 1, base, 1, &frontier);
            let mut first = descriptor(1, 2);
            let carrier = kernel_semantics::CarrierCommitEffect::new(
                base,
                first.target_revision,
                vec![kernel_semantics::CarrierMutation::Create {
                    new: Arc::new(kernel_model::Carrier::new_relation_occurrence(
                        SemanticId::new(11),
                        Arc::new(vec![Value::I64(2)]),
                        first.target_revision,
                        kernel_types::StableRowHandle {
                            slot: 0,
                            generation: 0,
                        },
                        Arc::from([]),
                    )),
                }],
            );
            match &mut first.change {
                crate::DurableRevisionChange::RelationData {
                    carrier_effect,
                    relation_mutations,
                    ..
                } => {
                    *carrier_effect = Some(carrier);
                    relation_mutations.clear();
                }
                _ => unreachable!(),
            }
            first.physical_transition = Some(crate::DurablePhysicalTransitionImage {
                incremental: true,
                source_revision: base,
                target_revision: first.target_revision,
                target_schema_revision: SchemaRevisionId::new(7),
                relations: std::sync::Arc::new(vec![]),
                transition_receipt438: None,
                source_issued_finite656: false,
                source_issued_query722: false,
                original_target_physical_digest819: None,
                row_local_preimages718: Default::default(),
            });
            let original = journal.prepare(&first).unwrap();
            let before = journal.state.clone();
            let old_len = fs::metadata(&path).unwrap().len();
            let valid_body = reprepare_body1153(original, RevisionEffectId(3));
            for byte in 0..54 {
                let mut body = valid_body.clone();
                body[byte] ^= 1;
                assert!(
                    journal.append(REPREPARE1153, &body).is_err(),
                    "profile={profile}, byte={byte}"
                );
                assert_eq!(journal.state.root, before.root);
                assert_eq!(journal.state.next_lsn, before.next_lsn);
                assert_eq!(journal.state.prepares, before.prepares);
                assert_eq!(fs::metadata(&path).unwrap().len(), old_len);
            }
            for size in [0, 1, REPREPARE_BODY1153 - 1] {
                assert!(journal.append(REPREPARE1153, &valid_body[..size]).is_err());
            }
            for effect_id in [
                RevisionEffectId(0),
                RevisionEffectId(u128::from(u64::MAX) + 1),
            ] {
                assert!(journal.reprepare1153(original, effect_id).is_err());
            }
            assert_eq!(journal.state.recovery_scan(), before.recovery_scan());
            let replacement = journal
                .reprepare1153(original, RevisionEffectId(3))
                .unwrap();
            assert_eq!(replacement.prepare_lsn(), original.prepare_lsn() + 1);
            assert_ne!(
                replacement.prepare_payload_crc32c(),
                original.prepare_payload_crc32c()
            );
            assert!(!journal.state.prepares.contains_key(&original.prepare_lsn()));
            let mut final_descriptor = first.clone();
            final_descriptor.revision_effect_id = Some(RevisionEffectId(3));
            assert_eq!(
                journal.state.prepares[&replacement.prepare_lsn()]
                    .descriptor
                    .as_ref(),
                &final_descriptor
            );
            assert!(
                journal
                    .reprepare1153(original, RevisionEffectId(4))
                    .is_err()
            );
            let final_token = journal
                .reprepare1153(replacement, RevisionEffectId(3))
                .unwrap();
            assert_eq!(
                replacement.prepare_payload_crc32c(),
                final_token.prepare_payload_crc32c()
            );
            let expected = effect(&final_descriptor, frontier.clone());
            assert!(journal.commit(original, &expected).is_err());
            assert!(journal.commit(replacement, &expected).is_err());
            journal.commit(final_token, &expected).unwrap();
            let source_root = journal.state.root;
            drop(journal);
            let source =
                extent_reopen1092(&path, start, 1, base, 1, &frontier, crypto.clone()).unwrap();
            assert_eq!(source.state.root, source_root);
            assert!(source.state.prepares.is_empty());
            assert_eq!(source.state.committed[0].as_ref(), &expected);
            // Carry all physical records, and carry just the suffix whose original
            // PREPARE is an authenticated checkpoint seed. Both must preserve LSNs.
            for seeded in [false, true] {
                let (_out, p) = fresh_path("reprepare-carry.cfna");
                let cut = if seeded {
                    replacement.prepare_lsn()
                } else {
                    original.prepare_lsn()
                };
                let seeds = if seeded {
                    vec![(
                        original.prepare_lsn(),
                        first.clone(),
                        original.prepare_payload_crc32c(),
                    )]
                } else {
                    vec![]
                };
                let mut target = if profile == 0 {
                    NativeCausalAppendJournal::create_with_cut_seeds(
                        &p, 2, base, cut, &frontier, &seeds,
                    )
                    .unwrap()
                } else {
                    let mut file = OpenOptions::new()
                        .create_new(true)
                        .read(true)
                        .write(true)
                        .open(&p)
                        .unwrap();
                    file.write_all(&[0x19; 128]).unwrap();
                    NativeCausalAppendJournal::create_in_region(
                        &p,
                        file,
                        start,
                        2,
                        base,
                        cut,
                        &frontier,
                        &seeds,
                        crypto.clone(),
                    )
                    .unwrap()
                };
                source.carry_region_since_cut(&mut target, cut).unwrap();
                assert_eq!(target.state.next_lsn, source.state.next_lsn);
                assert_eq!(target.state.head, source.state.head);
                let root = target.state.root;
                drop(target);
                let cold = if profile == 0 {
                    NativeCausalAppendJournal::read_with_cut_seeds(&p, &frontier, &seeds).unwrap()
                } else {
                    NativeCausalAppendJournal::open_in_region(
                        &p,
                        start,
                        fs::metadata(&p).unwrap().len(),
                        2,
                        base,
                        cut,
                        &frontier,
                        &seeds,
                        crypto.clone(),
                    )
                    .unwrap()
                    .state
                };
                assert_eq!(cold.root, root);
                assert_eq!(cold.next_lsn, source.state.next_lsn);
                assert_eq!(cold.head, source.state.head);
                assert_eq!(cold.committed[0].as_ref(), &expected);
                assert!(cold.prepares.is_empty());
                println!("CONT1153_CARRY profile={profile} seeded={seeded} PASS");
            }
        }
    }

    #[test]
    fn cont957_native_append_prepare_commit_reopen_with_causal_chain() {
        let (_dir, path) = fresh_path("causal.cfnj");
        let mut journal =
            NativeCausalAppendJournal::create(&path, 1, RevisionId::new(1), 1).unwrap();
        assert_eq!(std::fs::read(&path).unwrap()[..4], *b"CFNA");
        let first = descriptor(1, 2);
        let token = journal.prepare(&first).unwrap();
        journal
            .commit(token, &effect(&first, BTreeSet::new()))
            .unwrap();
        let second = descriptor(2, 3);
        let token = journal.prepare(&second).unwrap();
        journal
            .commit(
                token,
                &effect(&second, BTreeSet::from([RevisionEffectId(2)])),
            )
            .unwrap();
        drop(journal);
        let state = NativeCausalAppendJournal::read(&path).unwrap();
        assert_eq!(state.head, RevisionId::new(3));
        assert_eq!(state.committed.len(), 2);
        assert!(state.prepares.is_empty());
        let mut reopened = NativeCausalAppendJournal::open(&path).unwrap();
        let third = descriptor(3, 4);
        let token = reopened.prepare(&third).unwrap();
        reopened
            .commit(
                token,
                &effect(&third, BTreeSet::from([RevisionEffectId(3)])),
            )
            .unwrap();
        assert_eq!(
            NativeCausalAppendJournal::read(&path).unwrap().head,
            RevisionId::new(4)
        );
    }

    #[test]
    fn cont957_native_append_abort_and_pending_are_exact() {
        let (_dir, path) = fresh_path("causal.cfnj");
        let mut journal =
            NativeCausalAppendJournal::create(&path, 1, RevisionId::new(1), 1).unwrap();
        let first = descriptor(1, 2);
        let token = journal.prepare(&first).unwrap();
        assert!(
            journal
                .commit(
                    token,
                    &effect(&first, BTreeSet::from([RevisionEffectId(99)]))
                )
                .is_err()
        );
        assert_eq!(journal.state().next_lsn, 2);
        assert!(journal.prepare(&first).is_err());
        journal.abort(token).unwrap();
        assert!(
            journal
                .commit(token, &effect(&first, BTreeSet::new()))
                .is_err()
        );
        let second = descriptor(1, 3);
        journal.prepare(&second).unwrap();
        drop(journal);
        let state = NativeCausalAppendJournal::read(&path).unwrap();
        assert_eq!(state.head, RevisionId::new(1));
        assert_eq!(state.prepares.len(), 1);
        assert_eq!(state.next_lsn, 4);
    }

    #[test]
    fn cont957_native_append_replication_authority_and_corruption_fail_closed() {
        let (_dir, path) = fresh_path("causal.cfnj");
        let mut journal =
            NativeCausalAppendJournal::create(&path, 12, RevisionId::new(7), 5).unwrap();
        journal.replication_authority(b"authority-record").unwrap();
        drop(journal);
        let saved = std::fs::read(&path).unwrap();
        assert_eq!(
            NativeCausalAppendJournal::read(&path)
                .unwrap()
                .authority_frames,
            vec![b"authority-record".to_vec()]
        );
        let mut corrupted = saved.clone();
        corrupted[HEADER_LEN + 4 + 9] ^= 4;
        std::fs::write(&path, corrupted).unwrap();
        assert!(NativeCausalAppendJournal::read(&path).is_err());
        std::fs::write(&path, &saved[..saved.len() - 1]).unwrap();
        assert!(NativeCausalAppendJournal::read(&path).is_err());
        std::fs::write(&path, &saved).unwrap();
        let mut trailing = saved;
        trailing.push(0);
        std::fs::write(&path, trailing).unwrap();
        assert!(NativeCausalAppendJournal::read(&path).is_err());
    }

    #[test]
    fn cont957_native_append_binds_checkpoint_frontier_and_exact_token() {
        let (_dir, path) = fresh_path("causal.cfnj");
        let prior = RevisionEffectId(37);
        let frontier = BTreeSet::from([prior]);
        let mut journal = NativeCausalAppendJournal::create_with_frontier(
            &path,
            9,
            RevisionId::new(40),
            27,
            &frontier,
        )
        .unwrap();
        let descriptor = descriptor(40, 41);
        let token = journal.prepare(&descriptor).unwrap();
        let forged = DurablePrepareToken::from_wal(
            token.transaction_id(),
            token.target_revision(),
            RevisionEffectId(999),
            token.prepare_lsn(),
            token.prepare_payload_crc32c(),
        );
        assert!(
            journal
                .commit(forged, &effect(&descriptor, frontier.clone()))
                .is_err()
        );
        assert!(
            journal
                .commit(token, &effect(&descriptor, BTreeSet::new()))
                .is_err()
        );
        let committed = effect(&descriptor, frontier.clone());
        journal.commit(token, &committed).unwrap();
        assert!(NativeCausalAppendJournal::read(&path).is_err());
        assert!(
            NativeCausalAppendJournal::read_with_frontier(
                &path,
                &BTreeSet::from([RevisionEffectId(999)])
            )
            .is_err()
        );
        assert_eq!(
            NativeCausalAppendJournal::read_with_frontier(&path, &frontier)
                .unwrap()
                .head,
            RevisionId::new(41)
        );
        let seal = IntentSealRecord {
            key: DurableTransactionKey::new(committed.transaction_epoch, committed.transaction_id),
            committed: crate::domain::DurableCommittedTransaction::from_effect(
                std::sync::Arc::new(committed.clone()),
            ),
        };
        journal.seal(&seal).unwrap();
        assert!(journal.seal(&seal).is_err());
        let reopened = NativeCausalAppendJournal::read_with_frontier(&path, &frontier).unwrap();
        assert_eq!(reopened.seals.len(), 1);
    }

    #[test]
    fn cont957_native_append_root_bound_to_external_issuer_rejects_rollback() {
        let (_dir, path) = fresh_path("causal.cfnj");
        let mut writer =
            NativeCausalAppendJournal::create(&path, 2, RevisionId::new(1), 1).unwrap();
        assert_eq!(writer.path(), path.as_path());
        let original = std::fs::read(&path).unwrap();
        let prior = writer.state().root;
        let first = descriptor(1, 2);
        let token = writer.prepare(&first).unwrap();
        writer
            .commit(token, &effect(&first, BTreeSet::new()))
            .unwrap();
        let issued = writer.state().root;
        let next_lsn = writer.state().next_lsn;
        drop(writer);
        assert!(
            NativeCausalAppendJournal::read_bound_to_issuer(
                &path,
                &BTreeSet::new(),
                2,
                RevisionId::new(1),
                next_lsn,
                issued
            )
            .is_ok()
        );
        assert!(
            NativeCausalAppendJournal::read_bound_to_issuer(
                &path,
                &BTreeSet::new(),
                2,
                RevisionId::new(1),
                next_lsn,
                prior
            )
            .is_err()
        );
        std::fs::write(&path, original).unwrap();
        assert!(NativeCausalAppendJournal::read(&path).is_ok());
        assert!(
            NativeCausalAppendJournal::read_bound_to_issuer(
                &path,
                &BTreeSet::new(),
                2,
                RevisionId::new(1),
                next_lsn,
                issued
            )
            .is_err()
        );
    }

    #[test]
    fn cont957_native_append_recovery_scan_preserves_exact_transaction_authority() {
        let (_dir, path) = fresh_path("causal.cfnj");
        let mut writer =
            NativeCausalAppendJournal::create(&path, 1, RevisionId::new(5), 10).unwrap();
        let first = descriptor(5, 6);
        let token = writer.prepare(&first).unwrap();
        writer
            .commit(token, &effect(&first, BTreeSet::new()))
            .unwrap();
        writer.replication_authority(b"wire-authority").unwrap();
        let next = descriptor(6, 7);
        let pending = writer.prepare(&next).unwrap();
        assert_eq!(pending.prepare_lsn(), 13);
        drop(writer);
        let journal = NativeCausalAppendJournal::read(&path).unwrap();
        let scan = journal.recovery_scan();
        assert_eq!(scan.durable_revision(), RevisionId::new(6));
        assert_eq!(scan.committed().len(), 1);
        assert_eq!(scan.committed()[0].descriptor.as_ref(), &first);
        assert_eq!(scan.committed()[0].prepare_lsn, token.prepare_lsn());
        assert_eq!(scan.unresolved_prepares().len(), 1);
        assert_eq!(scan.replication_authority_frames().len(), 1);
        assert_eq!(scan.tail_status(), &TailStatus::Clean);
    }
}

#[test]
fn cont1324_residual_extent_chunks_are_finite_exact_and_unchanged() {
    let cap = 16 * 1024 * 1024;
    assert_eq!(extent_chunks1324(1, true).unwrap(), 1);
    assert_eq!(extent_chunks1324(65_536, true).unwrap(), 1);
    assert_eq!(extent_chunks1324(65_537, true).unwrap(), 2);
    assert_eq!(extent_chunks1324(cap - 1, true).unwrap(), 256);
    assert_eq!(extent_chunks1324(cap, true).unwrap(), 256);
    assert!(matches!(
        extent_chunks1324(cap + 1, true),
        Err(DurabilityError::PayloadTooLarge)
    ));
    assert!(matches!(
        extent_chunks1324(0, true),
        Err(DurabilityError::PayloadTooLarge)
    ));
    assert_eq!(extent_chunks1324(cap + 1, false).unwrap(), 257);
    println!(
        "CONT1324_RESIDUAL_EXTENT cap={cap} chunks=256 plain_encrypted_same_stored_limit=true PASS"
    );
}
