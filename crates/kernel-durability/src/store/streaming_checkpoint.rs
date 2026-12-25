use super::checkpoint_storage::{
    DEFAULT_CHECKPOINT_CHUNK_SIZE, MAX_CHECKPOINT_LEN, checkpoint_chunk_count,
    read_checkpoint_generation, read_checkpoint_generation_source_native,
    write_chunked_checkpoint_root,
};
use super::file_io::sync_directory;
use super::freshness::ExternalFreshnessState;
use super::generation_layout::{
    checkpoint_chunk_path, checkpoint_stream_spool_path, metadata_path, native_causal_path,
    next_generation, prepared_capsule_path, realization_path,
};
use super::manifest::{ManifestRecord, publish_manifest_with_hook};
use super::metadata_storage::{
    VerifiedMetadataRoot1035, read_published_metadata_owned1035, write_metadata_root1035,
};
use super::prepared_capsule::{
    PreparedCutCapsule, encode_prepared_cut_capsule, read_prepared_cut_capsule_file,
    write_prepared_cut_capsule,
};
use super::publication_protocol::{NoStoreFault, PublicationAttempt};
use super::realization_storage::{
    read_published_factorized_realization, write_factorized_realization_file,
};
use super::single_file_backend::{
    CompactNativeRevisionSection1074, FactorizedRealizationSectionSource, MetadataSectionSource,
    RevisionSectionSource, SourceNativeRevisionSection550,
};
use super::{CheckpointAuthority, SourceIssuedCheckpointLineage457};
use super::{DurableGenerationReceipt, DurableRevisionStore, StreamingCheckpointProgress};
use crate::binary_codec::{crc32c, crc32c_update};
use crate::native_causal_journal::NativeCausalAppendJournal;
use crate::realization::DurableFactorizedRealization;
use crate::replication::authority::ReplicationAuthorityFrameSlice;
use crate::runtime::{CodecError, DurabilityError, TailStatus};
use crate::single_file::{
    CarriedNativePublication, HistoricalGenerationArchive, SingleFileSectionInput,
    SingleFileSectionKind, SingleFileSectionSource,
};
use crate::{checkpoint, metadata};
use kernel_realization::{FactorizedRealizationRoot, PhysicalAtomStore};
use kernel_revision::{Revision, RowlessRevisionCandidate};
use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(Debug)]
enum StreamingCheckpointPhysical {
    NativeDirectory {
        metadata_root: VerifiedMetadataRoot1035,
        early_source687: Option<super::portable_history::EarlySourceArchive1028>,
        historical_sources660:
            Option<std::collections::BTreeMap<kernel_change::RevisionEffectId, Vec<u8>>>,
        capsule_crc32c: u32,
        physical_realization: Option<DurableFactorizedRealization>,
        physical_binding: Option<metadata::DurableCheckpointRealizationBinding>,
    },
    SingleFile {
        carry_start_offset: u64,
        metadata_record: Box<metadata::DurableStoreMetadata>,
        prepared_bytes: Vec<u8>,
        replication_cut_frames: usize,
        physical_realization: Option<DurableFactorizedRealization>,
    },
}

#[derive(Debug)]
struct CheckpointSpool {
    file: Option<File>,
    path: PathBuf,
}

impl CheckpointSpool {
    fn file_mut(&mut self) -> Result<&mut File, DurabilityError> {
        self.file.as_mut().ok_or(DurabilityError::Protocol {
            offset: 0,
            reason: "checkpoint canonical spool is already closed",
        })
    }
}

impl Drop for CheckpointSpool {
    fn drop(&mut self) {
        drop(self.file.take());
        let _ = fs::remove_file(&self.path);
    }
}

struct PreparedCheckpointEncoding {
    spool: Option<CheckpointSpool>,
    spool_digest: Option<[u8; 32]>,
    encoded_len: usize,
    chunk_crcs: Vec<u32>,
    precomputed_checkpoint_crc32c: Option<u32>,
}

fn replication_prefix(
    replication: &crate::replication::authority::ReplicationAuthorityJournal,
    count: usize,
) -> Result<&[Vec<u8>], DurabilityError> {
    replication.single_file_live_frames_prefix(count)
}

#[derive(Debug)]
enum StreamCutH0013 {
    Full(Revision),
    Native {
        head: RowlessRevisionCandidate,
        source: Arc<dyn SourceIssuedCheckpointLineage457>,
    },
}
impl StreamCutH0013 {
    fn id(&self) -> kernel_types::RevisionId {
        match self {
            Self::Full(r) => r.id(),
            Self::Native { head, .. } => head.id(),
        }
    }
    fn with_section<T>(
        &self,
        single: bool,
        metadata: &metadata::DurableStoreMetadata,
        f: impl FnOnce(&dyn SingleFileSectionSource) -> Result<T, DurabilityError>,
    ) -> Result<T, DurabilityError> {
        match self {
            Self::Full(r) => f(&RevisionSectionSource(r)),
            Self::Native { head, source } if single => f(&CompactNativeRevisionSection1074 {
                head,
                source: source.as_ref(),
                receipts: checkpoint::ReceiptIndex1074::new(&metadata.revision_effects)?,
            }),
            Self::Native { head, source } => f(&SourceNativeRevisionSection550 {
                head,
                source: source.as_ref(),
            }),
        }
    }
    fn into_authority(self) -> CheckpointAuthority {
        match self {
            Self::Full(r) => CheckpointAuthority::Full(r),
            Self::Native { head, source } => CheckpointAuthority::Rowless {
                semantic: head,
                physical: source,
            },
        }
    }
}

/// Non-WAL administrative state cannot be silently rolled back by carrying
/// a committed suffix. Ordinary relation commits and intent seals are WAL
/// events and are carried by the existing native streaming publisher.
#[derive(Debug)]
struct NativeStreamStampH0013 {
    generation: u64,
    coverage: kernel_types::RevisionId,
    current_epoch: crate::IdempotencyEpoch,
    minimum_epoch: crate::IdempotencyEpoch,
    retired: super::RetiredRetryKeysH0008,
}
impl NativeStreamStampH0013 {
    fn capture(store: &DurableRevisionStore) -> Self {
        Self {
            generation: store.generation,
            coverage: store.causal_coverage_root,
            current_epoch: store.current_idempotency_epoch,
            minimum_epoch: store.minimum_retry_epoch,
            retired: store.retired_retry_keys744.clone(),
        }
    }
    fn current(&self, store: &DurableRevisionStore) -> bool {
        self.generation == store.generation
            && self.coverage == store.causal_coverage_root
            && self.current_epoch == store.current_idempotency_epoch
            && self.minimum_epoch == store.minimum_retry_epoch
            && self.retired.shares_root_with(&store.retired_retry_keys744)
            && store.portable_relation_archive1049()
            && store.external_freshness.is_none()
            && store.retained_portable_checkpoint817.is_none()
            && store.fork_birth_parent845.is_none()
            && store.checkpoint_realization.is_none()
    }
}

#[derive(Debug)]
pub(super) struct StreamingCheckpointJob {
    generation: u64,
    cut_revision: StreamCutH0013,
    native_stamp: Option<NativeStreamStampH0013>,
    spool: Option<CheckpointSpool>,
    expected_spool_digest: Option<[u8; 32]>,
    spool_hasher: Option<Sha256>,
    encoded_len: usize,
    chunk_size: usize,
    chunk_crcs: Vec<u32>,
    precomputed_checkpoint_crc32c: Option<u32>,
    next_chunk: usize,
    checkpoint_crc32c: Option<u32>,
    prepared_capsule: PreparedCutCapsule,
    physical: Option<StreamingCheckpointPhysical>,
    wal_first_lsn: u64,
    mirrored_lsn: u64,
    durable_shadow_lsn: u64,
    failed: bool,
}

fn checkpoint_stream_summary(
    source: &dyn SingleFileSectionSource,
) -> Result<(usize, u32), DurabilityError> {
    let mut encoded_len = 0_usize;
    let mut full_crc = !0_u32;
    source.write_to(&mut |bytes| {
        encoded_len = encoded_len
            .checked_add(bytes.len())
            .ok_or(DurabilityError::PayloadTooLarge)?;
        full_crc = crc32c_update(full_crc, bytes);
        Ok(())
    })?;
    Ok((encoded_len, !full_crc))
}

fn prepare_checkpoint_encoding(
    source: &dyn SingleFileSectionSource,
    chunk_size: usize,
    directory_spool: Option<(PathBuf, u64)>,
) -> Result<PreparedCheckpointEncoding, DurabilityError> {
    if directory_spool.is_none() {
        let (encoded_len, checkpoint_crc32c) = checkpoint_stream_summary(source)?;
        if encoded_len > MAX_CHECKPOINT_LEN {
            return Err(DurabilityError::PayloadTooLarge);
        }
        checkpoint_chunk_count(encoded_len, chunk_size)?;
        return Ok(PreparedCheckpointEncoding {
            spool: None,
            spool_digest: None,
            encoded_len,
            chunk_crcs: Vec::new(),
            precomputed_checkpoint_crc32c: Some(checkpoint_crc32c),
        });
    }

    let encoded_len =
        usize::try_from(source.plaintext_len()?).map_err(|_| DurabilityError::PayloadTooLarge)?;
    if encoded_len > MAX_CHECKPOINT_LEN {
        return Err(DurabilityError::PayloadTooLarge);
    }
    checkpoint_chunk_count(encoded_len, chunk_size)?;

    let Some((directory, generation)) = directory_spool else {
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: "directory checkpoint encoding requires a canonical spool location",
        });
    };
    let path = checkpoint_stream_spool_path(&directory, generation);
    let mut file = OpenOptions::new()
        .create_new(true)
        .read(true)
        .write(true)
        .open(&path)?;
    let mut emitted = 0_usize;
    let mut hasher = Sha256::new();
    let stream_result = source.write_to(&mut |bytes| {
        emitted = emitted
            .checked_add(bytes.len())
            .ok_or(DurabilityError::PayloadTooLarge)?;
        if emitted > encoded_len {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "checkpoint canonical stream exceeded counted length",
            });
        }
        file.write_all(bytes)?;
        hasher.update(bytes);
        Ok(())
    });
    if let Err(error) = stream_result {
        drop(file);
        let _ = fs::remove_file(&path);
        return Err(error);
    }
    if emitted != encoded_len {
        drop(file);
        let _ = fs::remove_file(&path);
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: "checkpoint canonical stream disagrees with counted length",
        });
    }
    file.seek(SeekFrom::Start(0))?;
    Ok(PreparedCheckpointEncoding {
        spool: Some(CheckpointSpool {
            file: Some(file),
            path,
        }),
        spool_digest: Some(hasher.finalize().into()),
        encoded_len,
        chunk_crcs: Vec::new(),
        precomputed_checkpoint_crc32c: None,
    })
}

fn write_spooled_checkpoint_chunk(
    spool: &mut File,
    output: &mut File,
    start: u64,
    len: usize,
    stream_hasher: &mut Sha256,
) -> Result<u32, DurabilityError> {
    spool.seek(SeekFrom::Start(start))?;
    let mut remaining = len;
    let mut crc = !0_u32;
    let mut buffer = vec![0_u8; 64 * 1024];
    while remaining != 0 {
        let take = remaining.min(buffer.len());
        spool.read_exact(&mut buffer[..take])?;
        output.write_all(&buffer[..take])?;
        crc = crc32c_update(crc, &buffer[..take]);
        stream_hasher.update(&buffer[..take]);
        remaining -= take;
    }
    Ok(!crc)
}

fn prepare_store_checkpoint_encoding(
    store: &DurableRevisionStore,
    source: &dyn SingleFileSectionSource,
    chunk_size: usize,
) -> Result<(u64, PreparedCheckpointEncoding), DurabilityError> {
    let generation = if store.backend.is_single_file() {
        store
            .generation
            .checked_add(1)
            .ok_or(DurabilityError::LsnExhausted)?
    } else {
        next_generation(store.backend.directory_root()?)?
    };
    let directory_spool = if store.backend.is_single_file() {
        None
    } else {
        Some((store.backend.directory_root()?.to_path_buf(), generation))
    };
    let encoding = prepare_checkpoint_encoding(source, chunk_size, directory_spool)?;
    Ok((generation, encoding))
}

fn write_next_directory_checkpoint_chunk(
    job: &mut StreamingCheckpointJob,
    directory: &Path,
) -> Result<u32, DurabilityError> {
    let ordinal = job.next_chunk;
    let start = ordinal
        .checked_mul(job.chunk_size)
        .ok_or(DurabilityError::PayloadTooLarge)?;
    let end = job.encoded_len.min(
        start
            .checked_add(job.chunk_size)
            .ok_or(DurabilityError::PayloadTooLarge)?,
    );
    let spool = job.spool.as_mut().ok_or(DurabilityError::Protocol {
        offset: 0,
        reason: "directory streaming checkpoint lost its canonical spool",
    })?;
    let stream_hasher = job.spool_hasher.as_mut().ok_or(DurabilityError::Protocol {
        offset: 0,
        reason: "directory streaming checkpoint lost its spool digest state",
    })?;
    let mut file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(checkpoint_chunk_path(directory, job.generation, ordinal))?;
    let crc = write_spooled_checkpoint_chunk(
        spool.file_mut()?,
        &mut file,
        u64::try_from(start).map_err(|_| DurabilityError::PayloadTooLarge)?,
        end - start,
        stream_hasher,
    )?;
    file.sync_all()?;
    Ok(crc)
}

impl DurableRevisionStore {
    /// Captures an immutable authority cut and starts an unpublished chunked
    /// checkpoint generation. Commits may continue between subsequent chunk
    /// writes; their exact WAL frames are mirrored into the shadow WAL.
    pub fn begin_streaming_checkpoint(
        &mut self,
        revision: &Revision,
    ) -> Result<StreamingCheckpointProgress, DurabilityError> {
        self.begin_streaming_checkpoint_with_chunk_size(revision, DEFAULT_CHECKPOINT_CHUNK_SIZE)
    }

    pub fn begin_streaming_checkpoint_with_chunk_size(
        &mut self,
        revision: &Revision,
        chunk_size: usize,
    ) -> Result<StreamingCheckpointProgress, DurabilityError> {
        let physical = self
            .checkpoint_realization
            .as_ref()
            .filter(|physical| physical.revision() == revision.id())
            .cloned();
        self.begin_streaming_checkpoint_with_chunk_size_and_physical(revision, chunk_size, physical)
    }

    pub fn begin_streaming_checkpoint_with_factorized_realization(
        &mut self,
        revision: &Revision,
        atoms: &PhysicalAtomStore,
        root: &FactorizedRealizationRoot,
    ) -> Result<StreamingCheckpointProgress, DurabilityError> {
        self.begin_streaming_checkpoint_with_factorized_realization_and_chunk_size(
            revision,
            atoms,
            root,
            DEFAULT_CHECKPOINT_CHUNK_SIZE,
        )
    }

    pub fn begin_streaming_checkpoint_with_factorized_realization_and_chunk_size(
        &mut self,
        revision: &Revision,
        atoms: &PhysicalAtomStore,
        root: &FactorizedRealizationRoot,
        chunk_size: usize,
    ) -> Result<StreamingCheckpointProgress, DurabilityError> {
        let mut physical =
            DurableFactorizedRealization::new(revision.id(), atoms.clone(), root.clone())?;
        if let Some(previous) = self.checkpoint_realization.as_ref() {
            physical.inherit_retained_historical_roots(
                previous,
                self.checkpoint.semantic_context(),
                self.historical_epoch_anchors
                    .values()
                    .map(|anchor| (anchor.effect_id, anchor.source_revision)),
            )?;
        }
        self.begin_streaming_checkpoint_with_chunk_size_and_physical(
            revision,
            chunk_size,
            Some(physical),
        )
    }

    #[allow(
        clippy::too_many_lines,
        reason = "Keep the complete operator or protocol case analysis together."
    )]
    fn begin_streaming_checkpoint_with_chunk_size_and_physical(
        &mut self,
        revision: &Revision,
        chunk_size: usize,
        physical_realization: Option<DurableFactorizedRealization>,
    ) -> Result<StreamingCheckpointProgress, DurabilityError> {
        self.begin_streaming_cut_h0013(
            StreamCutH0013::Full(revision.clone()),
            chunk_size,
            physical_realization,
            None,
        )
    }

    /// Issue a streaming successor from pinned native B1, retaining the
    /// original proof and committed transcript. Never relabel an old proof.
    pub fn begin_replay_successor_stream_h0013(
        &mut self,
        head: RowlessRevisionCandidate,
        source: Arc<dyn SourceIssuedCheckpointLineage457>,
        physical: crate::DurablePhysicalCheckpointImage,
        causal: crate::DurableCausalCheckpoint416,
        recipes: Vec<crate::DurablePhysicalArtifactSpec>,
        cores: Vec<crate::DurableArtifactCore>,
        chunk_size: usize,
        replay: impl FnOnce(
            &super::recovery::HistoricalEpochMaterial,
            kernel_types::RevisionId,
        ) -> Result<super::ReplayCutResultH0001, DurabilityError>,
    ) -> Result<StreamingCheckpointProgress, DurabilityError> {
        let _phase = cfmd_allocator::AllocationPhase::start("h0013_native_stream_begin");
        let reject = || DurabilityError::Protocol {
            offset: 0,
            reason: "native successor stream requires a healthy proof-bearing relation cut",
        };
        if self.poisoned
            || self.streaming_checkpoint.is_some()
            || self.backend.is_volatile()
            || !self.backend.capabilities().streaming_checkpoint
            || chunk_size == 0
            || self.durable_head != head.id()
            || head.id() <= self.checkpoint.id()
            || source.source_revision() != head.id()
            || source.semantic_context() != head.semantic_context()
            || self.retained_replay_origin_h0003()?.is_none()
            || !self.portable_relation_archive1049()
            || self.external_freshness.is_some()
            || self.checkpoint_realization.is_some()
            || self.retained_portable_checkpoint817.is_some()
            || self.fork_birth_parent845.is_some()
            || physical.revision != head.id()
            || physical.schema_revision != head.semantic_context().schema.revision
        {
            return Err(reject());
        }
        physical
            .validate()
            .map_err(|reason| DurabilityError::Protocol { offset: 0, reason })?;
        source.certify_lineage457()?;
        source.certify_physical_image457(&physical)?;
        source.certify_artifact_cut458(&recipes, &cores)?;
        RowlessRevisionCandidate::build_checkpoint_from_admitted_source(
            head.id(),
            head.semantic_context(),
            &self.semantic_registry,
            head.clone_non_relation_state(),
            &super::bootstrap::PinnedNativeRuleRows(source.as_ref()),
        )
        .map_err(|_| reject())?;
        causal
            .certify_required_coverage416(
                &physical,
                &self.materialization_specs,
                head.semantic_context(),
            )
            .map_err(|reason| DurabilityError::Protocol { offset: 0, reason })?;
        self.wal
            .durability_barrier()
            .inspect_err(|_| self.poisoned = true)?;
        let archive = self.issue_early_source687()?.ok_or_else(reject)?;
        let closure = archive.composed_closure1034()?;
        self.certify_relation_archive1046(&closure, head.id())?;
        let material = closure.into_material()?;
        material
            .certify_replay_cut_h0001(material.causal_output_checkpoint416().ok_or_else(reject)?)
            .map_err(|reason| DurabilityError::Protocol { offset: 0, reason })?;
        let result = replay(&material, head.id())?;
        if result.head.id() != head.id()
            || result.head.semantic_context() != head.semantic_context()
            || result.head.clone_non_relation_state() != head.clone_non_relation_state()
            || result.physical != physical
            || result.causal != causal
        {
            return Err(reject());
        }
        self.certify_replay_transfer_h0003(None, Some(&archive))?;
        let mut metadata = self.streaming_metadata_record();
        metadata.physical_checkpoint = Some(physical);
        metadata.causal_checkpoint416 = Some(causal);
        metadata.physical_artifacts = recipes;
        metadata.artifact_cores = cores;
        metadata.early_source687 = Some(archive.shared_bytes());
        self.begin_streaming_cut_h0013(
            StreamCutH0013::Native { head, source },
            chunk_size,
            None,
            Some((metadata, Some(archive))),
        )
    }

    fn begin_streaming_cut_h0013(
        &mut self,
        cut: StreamCutH0013,
        chunk_size: usize,
        physical_realization: Option<DurableFactorizedRealization>,
        native: Option<(
            metadata::DurableStoreMetadata,
            Option<super::portable_history::EarlySourceArchive1028>,
        )>,
    ) -> Result<StreamingCheckpointProgress, DurabilityError> {
        self.require_no_carrier_history_pins_h0018()?;
        if !self.backend.capabilities().streaming_checkpoint {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "durability backend does not support streaming checkpoints",
            });
        }
        if self.poisoned {
            return Err(DurabilityError::Poisoned);
        }
        if self.streaming_checkpoint.is_some() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "streaming checkpoint job already active",
            });
        }
        if chunk_size == 0 || cut.id() != self.durable_head {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "streaming checkpoint requires nonzero chunk size at durable head",
            });
        }
        let replay_transfer = match &cut {
            StreamCutH0013::Full(r) => self.pinned_replay_transfer_h0003(r)?,
            _ => None,
        };
        self.certify_checkpoint_remote_adoptions568()?;
        self.wal
            .durability_barrier()
            .inspect_err(|_| self.poisoned = true)?;
        let wal_first_lsn = self.wal.next_lsn();
        let native_cut = native.is_some();
        let (mut metadata_record, native_archive) =
            native.unwrap_or_else(|| (self.streaming_metadata_record(), None));
        let (planned_generation, encoding) =
            cut.with_section(self.backend.is_single_file(), &metadata_record, |section| {
                prepare_store_checkpoint_encoding(self, section, chunk_size)
            })?;
        let PreparedCheckpointEncoding {
            spool,
            spool_digest,
            encoded_len,
            chunk_crcs,
            precomputed_checkpoint_crc32c,
        } = encoding;
        let prepared_capsule = PreparedCutCapsule::from_prepared_transactions(
            &self.prepared_transactions,
            self.durable_head,
        );
        if let Some(material) = replay_transfer.as_ref() {
            let source = material.metadata();
            metadata_record.physical_checkpoint = source.physical_checkpoint.clone();
            metadata_record.causal_checkpoint416 = source.causal_checkpoint416.clone();
            metadata_record.replay_cut_h0001 = source.replay_cut_h0001;
            metadata_record.early_source687 = source.early_source687.clone();
        }
        let (generation, physical) = if self.backend.is_single_file() {
            let generation = planned_generation;
            self.certify_replay_transfer_h0003(
                metadata_record.replay_cut_h0001,
                if native_cut {
                    native_archive.as_ref()
                } else {
                    replay_transfer.as_ref().and(self.early_source687.as_ref())
                },
            )?;
            let carry_start_offset = self.wal.current_end_offset()?;
            let prepared_bytes = encode_prepared_cut_capsule(&prepared_capsule)?;
            let replication_cut_frames = self.replication.single_file_live_frame_count();
            (
                generation,
                StreamingCheckpointPhysical::SingleFile {
                    carry_start_offset,
                    metadata_record: Box::new(metadata_record),
                    prepared_bytes,
                    replication_cut_frames,
                    physical_realization,
                },
            )
        } else {
            let directory = self.backend.directory_root()?.to_path_buf();
            let generation = planned_generation;
            if self.retained_portable_checkpoint817.is_some() {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "streaming rotation cannot silently drop a retained portable source",
                });
            }
            self.certify_retained_historical_source_closure745()?;
            let early_source687 = if native_cut {
                native_archive
            } else if replay_transfer.is_some() {
                self.early_source687.clone()
            } else {
                self.issue_early_source_at_cut1035(Some(&prepared_capsule))?
            };
            self.certify_replay_transfer_h0003(
                metadata_record.replay_cut_h0001,
                early_source687.as_ref(),
            )?;
            metadata_record.early_source687 = early_source687
                .as_ref()
                .map(super::portable_history::EarlySourceArchive1028::shared_bytes);
            let historical_sources660 = if !self.portable_historical_epochs.is_empty() {
                let capsule = self.issue_historical_generation_capsule660()?;
                let sources = super::portable_history::decode_generation_capsule660(&capsule)?;
                metadata_record.historical_generation_capsule660 = Some(capsule);
                Some(sources)
            } else {
                None
            };
            self.certify_retained_publication_sources747(
                metadata_record.early_source687.as_ref(),
                metadata_record.historical_generation_capsule660.as_deref(),
            )?;
            let capsule_crc32c = write_prepared_cut_capsule(
                &prepared_capsule_path(&directory, generation),
                &prepared_capsule,
            )?;
            let physical_binding = physical_realization
                .as_ref()
                .map(|physical| {
                    write_factorized_realization_file(
                        &realization_path(&directory, generation),
                        physical,
                    )
                })
                .transpose()?;
            metadata_record.checkpoint_realization = physical_binding;
            let metadata_root = write_metadata_root1035(
                &metadata_path(&directory, generation),
                &metadata_record,
                Some(
                    self.backend
                        .published_metadata1035()?
                        .prior_root(&directory)?,
                ),
            )?;
            sync_directory(&directory)?;
            (
                generation,
                StreamingCheckpointPhysical::NativeDirectory {
                    metadata_root,
                    early_source687,
                    historical_sources660,
                    capsule_crc32c,
                    physical_realization,
                    physical_binding,
                },
            )
        };
        self.streaming_checkpoint = Some(StreamingCheckpointJob {
            generation,
            cut_revision: cut,
            native_stamp: native_cut.then(|| NativeStreamStampH0013::capture(self)),
            spool,
            expected_spool_digest: spool_digest,
            spool_hasher: spool_digest.map(|_| Sha256::new()),
            encoded_len,
            chunk_size,
            chunk_crcs,
            precomputed_checkpoint_crc32c,
            next_chunk: 0,
            checkpoint_crc32c: None,
            prepared_capsule,
            physical: Some(physical),
            wal_first_lsn,
            mirrored_lsn: wal_first_lsn - 1,
            durable_shadow_lsn: wal_first_lsn - 1,
            failed: false,
        });
        self.streaming_checkpoint_progress()
    }

    fn streaming_metadata_record(&self) -> metadata::DurableStoreMetadata {
        metadata::DurableStoreMetadata {
            external_freshness: self
                .external_freshness
                .as_ref()
                .map(ExternalFreshnessState::metadata_binding),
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

    pub fn write_streaming_checkpoint_chunks(
        &mut self,
        max_chunks: usize,
    ) -> Result<StreamingCheckpointProgress, DurabilityError> {
        if max_chunks == 0 {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "streaming checkpoint chunk budget must be nonzero",
            });
        }
        let directory = if self.backend.is_single_file() {
            None
        } else {
            Some(self.backend.directory_root()?.to_path_buf())
        };
        let job = self
            .streaming_checkpoint
            .as_mut()
            .ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "no streaming checkpoint job is active",
            })?;
        if job.failed {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "streaming checkpoint job has failed",
            });
        }
        let total = job.encoded_len.div_ceil(job.chunk_size);
        let end_chunk = total.min(job.next_chunk.saturating_add(max_chunks));
        if let Some(directory) = &directory {
            while job.next_chunk < end_chunk {
                let crc = match write_next_directory_checkpoint_chunk(job, directory) {
                    Ok(crc) => crc,
                    Err(error) => {
                        job.failed = true;
                        return Err(error);
                    }
                };
                job.chunk_crcs.push(crc);
                job.next_chunk += 1;
            }
        } else {
            job.next_chunk = end_chunk;
        }
        if job.next_chunk == total && job.checkpoint_crc32c.is_none() {
            if let Some(expected) = job.expected_spool_digest {
                let actual: [u8; 32] = job
                    .spool_hasher
                    .as_ref()
                    .ok_or(DurabilityError::Protocol {
                        offset: 0,
                        reason: "directory streaming checkpoint lost its spool digest state",
                    })?
                    .clone()
                    .finalize()
                    .into();
                if actual != expected {
                    job.failed = true;
                    return Err(DurabilityError::Corruption {
                        offset: 0,
                        reason: "checkpoint canonical spool changed during resumable publication",
                    });
                }
            }
            if let Some(directory) = &directory {
                job.checkpoint_crc32c = Some(write_chunked_checkpoint_root(
                    directory,
                    job.generation,
                    job.cut_revision.id(),
                    job.encoded_len,
                    &job.chunk_crcs,
                    job.chunk_size,
                )?);
                sync_directory(directory)?;
            } else {
                job.checkpoint_crc32c = job.precomputed_checkpoint_crc32c;
            }
        }
        self.streaming_checkpoint_progress()
    }

    pub fn finalize_streaming_checkpoint(
        &mut self,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        if self.poisoned {
            return Err(DurabilityError::Poisoned);
        }
        if self
            .streaming_checkpoint
            .as_ref()
            .and_then(|job| job.native_stamp.as_ref())
            .is_some_and(|stamp| !stamp.current(self))
        {
            // A stale stream is private work, not authority. Keep the live
            // administrative state and allow a fresh native cut to be issued.
            self.streaming_checkpoint.take();
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "native successor stream administrative authority changed",
            });
        }
        self.wal
            .durability_barrier()
            .inspect_err(|_| self.poisoned = true)?;
        self.barrier_streaming_shadow();
        let checkpoint_crc32c = self.ready_streaming_checkpoint_crc32c()?;
        let mut job = self
            .streaming_checkpoint
            .take()
            .expect("streaming checkpoint presence was validated above");
        let physical = job
            .physical
            .take()
            .expect("streaming checkpoint physical state is present");
        match physical {
            StreamingCheckpointPhysical::NativeDirectory {
                metadata_root,
                early_source687,
                historical_sources660,
                capsule_crc32c,
                physical_realization,
                physical_binding,
            } => self.finalize_native_directory_streaming_checkpoint(
                job,
                checkpoint_crc32c,
                metadata_root,
                early_source687,
                historical_sources660,
                capsule_crc32c,
                physical_realization,
                physical_binding,
            ),
            StreamingCheckpointPhysical::SingleFile {
                carry_start_offset,
                metadata_record,
                prepared_bytes,
                replication_cut_frames,
                physical_realization,
            } => self.finalize_single_file_streaming_checkpoint(
                job,
                carry_start_offset,
                &metadata_record,
                &prepared_bytes,
                replication_cut_frames,
                physical_realization,
            ),
        }
    }

    fn finalize_native_directory_streaming_checkpoint(
        &mut self,
        job: StreamingCheckpointJob,
        checkpoint_crc32c: u32,
        metadata_root: VerifiedMetadataRoot1035,
        early_source687: Option<super::portable_history::EarlySourceArchive1028>,
        historical_sources660: Option<
            std::collections::BTreeMap<kernel_change::RevisionEffectId, Vec<u8>>,
        >,
        capsule_crc32c: u32,
        physical_realization: Option<DurableFactorizedRealization>,
        physical_binding: Option<metadata::DurableCheckpointRealizationBinding>,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        let directory = self.backend.directory_root()?.to_path_buf();
        let seeds = job.prepared_capsule.scan_seeds();
        let frontier = self
            .revision_effect_frontiers
            .get(&job.cut_revision.id())
            .cloned()
            .unwrap_or_default();
        let path = native_causal_path(&directory, job.generation);
        let mut candidate = NativeCausalAppendJournal::create_with_cut_seeds(
            &path,
            job.generation,
            job.cut_revision.id(),
            job.wal_first_lsn,
            &frontier,
            &seeds,
        )?;
        self.wal
            .native_mut()
            .ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "native streaming publisher lost its original causal source",
            })?
            .carry_since_cut(&mut candidate, job.wal_first_lsn)?;
        let scan = candidate.state().recovery_scan();
        if candidate.state().head != self.durable_head
            || scan.next_lsn() != self.wal.next_lsn()
            || !matches!(scan.tail_status(), TailStatus::Clean)
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "native streaming causal carry does not match committed head and LSN",
            });
        }
        let metadata_crc32c = metadata_root.checksum();
        let manifest = ManifestRecord {
            generation: job.generation,
            base_revision: job.cut_revision.id(),
            published_head: self.durable_head,
            wal_first_lsn: job.wal_first_lsn,
            published_tail_lsn: candidate.state().next_lsn - 1,
            checkpoint_crc32c,
            metadata_crc32c,
            prepared_capsule_crc32c: capsule_crc32c,
        };
        let verified = match &job.cut_revision {
            StreamCutH0013::Full(r) => {
                read_checkpoint_generation(&directory, manifest, &self.semantic_registry)?.id()
                    == r.id()
            }
            StreamCutH0013::Native { head, source } => {
                let observed = read_checkpoint_generation_source_native(
                    &directory,
                    manifest,
                    source.as_ref(),
                )?;
                observed.revision == head.id()
                    && &observed.semantic_context == head.semantic_context()
                    && observed.non_relation_state == head.clone_non_relation_state()
            }
        };
        if !verified {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "streaming checkpoint differs from pinned cut",
            });
        }
        let (metadata, published_metadata) =
            read_published_metadata_owned1035(&directory, manifest)?;
        if !metadata_root.same_root(published_metadata.root()) {
            return Err(DurabilityError::Corruption {
                offset: 0,
                reason: "streaming native metadata modified before publication",
            });
        }
        read_prepared_cut_capsule_file(
            &prepared_capsule_path(&directory, job.generation),
            capsule_crc32c,
        )?;
        if let Some(binding) = physical_binding {
            let verified =
                read_published_factorized_realization(&directory, job.generation, binding)?;
            if verified.revision() != job.cut_revision.id() {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "native streaming physical realization does not match cut",
                });
            }
        }
        sync_directory(&directory)?;
        let mut publication = PublicationAttempt::default();
        if let Err(error) =
            publish_manifest_with_hook(&directory, manifest, &mut NoStoreFault, &mut publication)
        {
            if publication.requires_recovery_after_error() {
                self.poisoned = true;
            }
            return Err(error);
        }
        self.backend
            .replace_published_metadata1035(published_metadata)?;
        self.early_source687 = early_source687;
        if let Some(sources) = historical_sources660 {
            self.portable_historical_epochs = sources.into();
        }
        let digest = kernel_auth::AuthorityDigest(candidate.state().root);
        self.prepared_transactions
            .retain_published_generation(job.wal_first_lsn, job.prepared_capsule.prepare_lsns());
        self.generation = job.generation;
        if matches!(&job.cut_revision, StreamCutH0013::Native { .. }) {
            self.install_native_stream_metadata_h0013(&metadata);
        }
        self.checkpoint = job.cut_revision.into_authority();
        self.checkpoint_realization = physical_realization;
        self.wal = candidate.into();
        self.advance_external_freshness_generation_with_digest(
            self.generation,
            self.wal.last_lsn(),
            digest,
        )?;
        Ok(DurableGenerationReceipt {
            generation: self.generation,
            base_revision: self.checkpoint.id(),
        })
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "Keep explicit semantic and durability inputs at this boundary."
    )]
    fn finalize_single_file_streaming_checkpoint(
        &mut self,
        job: StreamingCheckpointJob,
        carry_start_offset: u64,
        metadata_record: &metadata::DurableStoreMetadata,
        prepared_bytes: &[u8],
        replication_cut_frames: usize,
        physical_realization: Option<DurableFactorizedRealization>,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        let seeds = job.prepared_capsule.scan_seeds();
        let native = self.wal.native_ref().ok_or(DurabilityError::Protocol {
            offset: 0,
            reason: "SingleFile streaming checkpoint requires native CFNA issuer",
        })?;
        let active_end = native
            .region_start()
            .checked_add(native.region_len())
            .ok_or(DurabilityError::PayloadTooLarge)?;
        if carry_start_offset < native.region_start()
            || carry_start_offset > active_end
            || native.state().next_lsn != self.wal.next_lsn()
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "native SingleFile streaming cut left the certified journal range",
            });
        }
        let frontier = self
            .revision_effect_frontiers
            .get(&job.cut_revision.id())
            .cloned()
            .unwrap_or_default();
        let metadata_source = MetadataSectionSource(metadata_record);
        let replication_frames = replication_prefix(&self.replication, replication_cut_frames)?;
        let replication_source = ReplicationAuthorityFrameSlice::new(replication_frames);
        let retained_historical_generations =
            self.pinned_historical_generations_for(physical_realization.as_ref());
        let retained_historical_effects = self
            .historical_epoch_anchors
            .keys()
            .copied()
            .collect::<std::collections::BTreeSet<_>>();
        let archive_outgoing = retained_historical_generations
            .contains(&self.generation)
            .then_some(HistoricalGenerationArchive {
                generation: self.generation,
                checkpoint_revision: self.checkpoint.id(),
                durable_head: self.durable_head,
            });
        let view = job
            .cut_revision
            .with_section(true, metadata_record, |checkpoint_source| {
                let mut sections = vec![
                    SingleFileSectionInput::streaming(
                        SingleFileSectionKind::Checkpoint,
                        0,
                        checkpoint_source,
                    ),
                    SingleFileSectionInput::streaming(
                        SingleFileSectionKind::Metadata,
                        0,
                        &metadata_source,
                    ),
                    SingleFileSectionInput::bytes(
                        SingleFileSectionKind::PreparedCapsule,
                        0,
                        prepared_bytes,
                    ),
                ];
                let physical_source = physical_realization
                    .as_ref()
                    .map(FactorizedRealizationSectionSource);
                if let Some(source) = physical_source.as_ref() {
                    sections.push(SingleFileSectionInput::streaming(
                        SingleFileSectionKind::PhysicalArtifact,
                        0,
                        source,
                    ));
                }
                let (backend, wal) = (&mut self.backend, &mut self.wal);
                let container = backend.single_file_container()?;
                container
                    .publish_generation_with_native_suffix_h0017(
                        wal.native_ref().ok_or(DurabilityError::Protocol {
                            offset: 0,
                            reason: "native SingleFile streaming publisher has no CFNA issuer",
                        })?,
                        crate::single_file::NativePublicationSuffixH0017::Carry(
                            CarriedNativePublication {
                                first_lsn: job.wal_first_lsn,
                                base_revision: job.cut_revision.id(),
                                expected_durable_revision: self.durable_head,
                                frontier: &frontier,
                                seeded_prepares: &seeds,
                            },
                        ),
                        &sections,
                        &replication_source,
                        archive_outgoing,
                        &retained_historical_generations,
                        &retained_historical_effects,
                        &mut |_| Ok(()),
                    )
                    .inspect_err(|_| self.poisoned = true)
            })?;
        let container = self.backend.single_file_container()?;
        let (wal, reopened_scan) = container
            .open_native_journal_recovered(
                job.cut_revision.id(),
                view.journal_first_lsn,
                &frontier,
                &seeds,
            )
            .inspect_err(|_| self.poisoned = true)?;
        if reopened_scan.durable_revision() != self.durable_head
            || reopened_scan.next_lsn() != self.wal.next_lsn()
            || !matches!(reopened_scan.tail_status(), TailStatus::Clean)
        {
            self.poisoned = true;
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "published carried WAL does not reopen at certified endpoint",
            });
        }
        self.prepared_transactions
            .retain_published_generation(job.wal_first_lsn, job.prepared_capsule.prepare_lsns());
        self.generation = view.generation;
        if matches!(&job.cut_revision, StreamCutH0013::Native { .. }) {
            self.install_native_stream_metadata_h0013(metadata_record);
            self.early_source687 = metadata_record
                .early_source687
                .clone()
                .map(super::portable_history::EarlySourceArchive1028::from_persisted);
        }
        self.checkpoint = job.cut_revision.into_authority();
        self.checkpoint_realization = physical_realization;
        self.wal = wal.into();
        self.replication
            .advance_single_file_generation_prefix(replication_cut_frames);
        let freshness_digest = self.wal.freshness_digest();
        self.advance_external_freshness_generation_with_digest(
            self.generation,
            self.wal.last_lsn(),
            freshness_digest,
        )?;
        Ok(DurableGenerationReceipt {
            generation: self.generation,
            base_revision: self.checkpoint.id(),
        })
    }

    fn install_native_stream_metadata_h0013(&mut self, metadata: &metadata::DurableStoreMetadata) {
        self.physical_checkpoint
            .clone_from(&metadata.physical_checkpoint);
        self.causal_checkpoint416
            .clone_from(&metadata.causal_checkpoint416);
        self.replay_cut_h0001 = metadata.replay_cut_h0001;
        self.physical_artifact_specs
            .clone_from(&metadata.physical_artifacts);
        self.artifact_cores.clone_from(&metadata.artifact_cores);
    }

    fn ready_streaming_checkpoint_crc32c(&self) -> Result<u32, DurabilityError> {
        let job = self
            .streaming_checkpoint
            .as_ref()
            .ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "no streaming checkpoint job is active",
            })?;
        let checkpoint_crc32c = job.checkpoint_crc32c.ok_or(DurabilityError::Protocol {
            offset: 0,
            reason: "streaming checkpoint chunks are not complete",
        })?;
        let native_carry = matches!(
            job.physical.as_ref(),
            Some(StreamingCheckpointPhysical::NativeDirectory { .. })
        );
        if job.failed
            || (!native_carry
                && (job.mirrored_lsn != self.wal.last_lsn()
                    || job.durable_shadow_lsn != job.mirrored_lsn))
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "streaming WAL projection is not durably caught up to active WAL",
            });
        }
        Ok(checkpoint_crc32c)
    }

    #[must_use]
    pub fn has_streaming_checkpoint(&self) -> bool {
        self.streaming_checkpoint.is_some()
    }

    fn streaming_checkpoint_progress(
        &self,
    ) -> Result<StreamingCheckpointProgress, DurabilityError> {
        let job = self
            .streaming_checkpoint
            .as_ref()
            .ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "no streaming checkpoint job is active",
            })?;
        let total = job.encoded_len.div_ceil(job.chunk_size);
        Ok(StreamingCheckpointProgress {
            generation: job.generation,
            chunks_written: u32::try_from(job.next_chunk)
                .map_err(|_| DurabilityError::PayloadTooLarge)?,
            chunks_total: u32::try_from(total).map_err(|_| DurabilityError::PayloadTooLarge)?,
            mirrored_lsn: job.mirrored_lsn,
            durable_shadow_lsn: job.durable_shadow_lsn,
            ready_to_publish: job.checkpoint_crc32c.is_some() && !job.failed,
        })
    }

    pub(super) fn barrier_streaming_shadow(&mut self) {
        let single_file = self.streaming_checkpoint.as_ref().is_some_and(|job| {
            matches!(
                job.physical.as_ref(),
                Some(StreamingCheckpointPhysical::SingleFile { .. })
            )
        });
        if single_file && self.wal.durability_barrier().is_err() {
            if let Some(job) = &mut self.streaming_checkpoint {
                job.failed = true;
            }
            return;
        }
        let active_last_lsn = self.wal.last_lsn();
        let Some(job) = &mut self.streaming_checkpoint else {
            return;
        };
        if job.failed {
            return;
        }
        match job
            .physical
            .as_mut()
            .expect("streaming checkpoint physical state is present")
        {
            StreamingCheckpointPhysical::SingleFile { .. } => {
                job.mirrored_lsn = active_last_lsn;
            }
            StreamingCheckpointPhysical::NativeDirectory { .. } => {
                job.mirrored_lsn = active_last_lsn;
            }
        }
        job.durable_shadow_lsn = job.mirrored_lsn;
    }

    #[cfg(test)]
    pub(super) fn test_mark_streaming_checkpoint_failed(&mut self) {
        self.streaming_checkpoint
            .as_mut()
            .expect("test requires active streaming checkpoint")
            .failed = true;
    }
}
