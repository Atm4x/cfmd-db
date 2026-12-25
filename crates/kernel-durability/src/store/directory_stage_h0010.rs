use super::backend::ReplayGenerationPinH0006;
use super::generation_layout::{
    manifest_path, metadata_path, native_causal_path, next_generation, replay_stage_path_h0010,
};
use super::manifest::{
    ManifestRecord, PreparedIssuedManifestH0010, immutable_files833, pending_manifest_path_h0010,
    prepare_issued_manifest_h0010, read_current_manifest, stage_issued_manifest_h0010,
};
use super::metadata_storage::{VerifiedMetadataRoot1035, write_metadata_root_at_predecessor_h0010};
use super::prepared_metadata_h0009::PreparedMetadataH0009;
use super::publication_protocol::{StoreFaultHook, StoreFaultPoint};
use super::{DurableRevisionStore, SourceIssuedCheckpointLineage457};
use crate::{DurabilityError, native_causal_journal::NativeCausalAppendJournal};
use cfmd_allocator::MetadataAllocation;
use kernel_revision::RowlessRevisionCandidate;
use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};
use std::sync::Arc;

fn invalid(reason: &'static str) -> DurabilityError {
    DurabilityError::Protocol { offset: 0, reason }
}

/// The marker is a namespace reservation, not a published root. Both source
/// and destination pins use the existing GC and namespace lock protocol.
pub(super) struct DirectoryStageReservationH0010 {
    directory: PathBuf,
    predecessor: u64,
    generation: u64,
    prior_root: Arc<VerifiedMetadataRoot1035>,
    _source_pin: ReplayGenerationPinH0006,
    _destination_pin: ReplayGenerationPinH0006,
}

impl DirectoryStageReservationH0010 {
    pub(super) fn reserve(store: &DurableRevisionStore) -> Result<Self, DurabilityError> {
        let directory = store.backend.directory_root()?.to_path_buf();
        let predecessor = store.generation;
        let prior_root = store.backend.published_metadata1035()?.pin_root_h0010();
        let source_pin = store.backend.pin_replay_generation_h0006(predecessor)?;
        let generation = loop {
            let generation = next_generation(&directory)?;
            match OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(replay_stage_path_h0010(&directory, generation))
            {
                Ok(_) => break generation,
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e.into()),
            }
        };
        let destination_pin = match store.backend.pin_replay_generation_h0006(generation) {
            Ok(pin) => pin,
            Err(error) => {
                let _ = fs::remove_file(replay_stage_path_h0010(&directory, generation));
                return Err(error);
            }
        };
        Ok(Self {
            directory,
            predecessor,
            generation,
            prior_root,
            _source_pin: source_pin,
            _destination_pin: destination_pin,
        })
    }

    pub(super) fn stage(
        self,
        head: &RowlessRevisionCandidate,
        source: &dyn SourceIssuedCheckpointLineage457,
        plan: &PreparedMetadataH0009,
        hook: &mut impl StoreFaultHook,
    ) -> Result<DirectoryStageH0010, DurabilityError> {
        let _phase = cfmd_allocator::AllocationPhase::start("h0010_directory_stage_unlocked");
        let io = super::publication_io_h0009::PublicationIoScopeH0009::start();
        let directory = &self.directory;
        let generation = self.generation;
        let checkpoint_crc32c = super::checkpoint_storage::write_checkpoint_generation_source457(
            directory, generation, head, source,
        )?;
        hook.hit(StoreFaultPoint::AfterCheckpointSync)?;
        let wal = NativeCausalAppendJournal::create(
            &native_causal_path(directory, generation),
            generation,
            head.id(),
            1,
        )?;
        hook.hit(StoreFaultPoint::AfterWalSync)?;
        let root = write_metadata_root_at_predecessor_h0010(
            &metadata_path(directory, generation),
            None,
            Some(plan),
            Some(&self.prior_root),
            Some(self.predecessor),
        )?;
        hook.hit(StoreFaultPoint::AfterMetadataSync)?;
        let record = ManifestRecord {
            generation,
            base_revision: head.id(),
            published_head: head.id(),
            wal_first_lsn: 1,
            published_tail_lsn: 0,
            checkpoint_crc32c,
            metadata_crc32c: root.checksum(),
            prepared_capsule_crc32c: 0,
        };
        let mut identities = Vec::new_in(MetadataAllocation);
        for (_, path) in immutable_files833(directory, generation)? {
            identities.push(FileIdentityH0010::capture(path)?);
        }
        identities.push(FileIdentityH0010::capture(native_causal_path(
            directory, generation,
        ))?);
        let manifest = prepare_issued_manifest_h0010(directory, record)?;
        for identity in &identities {
            identity.validate()?;
        }
        super::file_io::sync_directory(directory)?;
        hook.hit(StoreFaultPoint::AfterPrerequisiteDirectorySync)?;
        stage_issued_manifest_h0010(directory, &manifest, hook)?;
        identities.push(FileIdentityH0010::capture(pending_manifest_path_h0010(
            directory, generation,
        ))?);
        let stage_io = io.finish();
        #[cfg(feature = "test-crash697")]
        if std::env::var_os("CFMD_ALLOC_PHASES").is_some() {
            eprintln!("H0010_STAGE_IO {:?} files={}", stage_io, identities.len());
        }
        Ok(DirectoryStageH0010 {
            reservation: self,
            manifest,
            root: Some(root),
            wal: Some(wal),
            identities,
            stage_io,
        })
    }
}

impl Drop for DirectoryStageReservationH0010 {
    fn drop(&mut self) {
        // A failed or stale generation may contain incomplete artifacts. GC
        // owns their removal; never unlink a possibly committed manifest.
        let _ = fs::remove_file(replay_stage_path_h0010(&self.directory, self.generation));
    }
}

/// Namespace identity sanity check under the same exclusive directory lease
/// as the normal publisher. Not an external hostile-filesystem attestation.
struct FileIdentityH0010 {
    path: PathBuf,
    len: u64,
    modified: std::time::SystemTime,
    #[cfg(unix)]
    dev: u64,
    #[cfg(unix)]
    ino: u64,
}
impl FileIdentityH0010 {
    fn capture(path: PathBuf) -> Result<Self, DurabilityError> {
        #[cfg(unix)]
        use std::os::unix::fs::MetadataExt;
        let meta = fs::symlink_metadata(&path)?;
        if !meta.is_file() {
            return Err(invalid("staged directory artifact is not a regular file"));
        }
        Ok(Self {
            path,
            len: meta.len(),
            modified: meta.modified()?,
            #[cfg(unix)]
            dev: meta.dev(),
            #[cfg(unix)]
            ino: meta.ino(),
        })
    }
    fn validate(&self) -> Result<(), DurabilityError> {
        #[cfg(unix)]
        use std::os::unix::fs::MetadataExt;
        let meta = fs::symlink_metadata(&self.path)?;
        if !meta.is_file() || meta.len() != self.len || meta.modified()? != self.modified {
            return Err(invalid("staged directory artifact identity changed"));
        }
        #[cfg(unix)]
        if meta.dev() != self.dev || meta.ino() != self.ino {
            return Err(invalid("staged directory artifact identity changed"));
        }
        Ok(())
    }
}

pub(super) struct DirectoryStageH0010 {
    pub(super) manifest: PreparedIssuedManifestH0010,
    pub(super) root: Option<VerifiedMetadataRoot1035>,
    pub(super) wal: Option<NativeCausalAppendJournal>,
    identities: Vec<FileIdentityH0010, MetadataAllocation>,
    pub(super) stage_io: super::ReplayCutPublicationIoH0009,
    reservation: DirectoryStageReservationH0010,
}

impl DirectoryStageH0010 {
    pub(super) fn validate(
        &self,
        directory: &Path,
        predecessor: u64,
    ) -> Result<(), DurabilityError> {
        let _phase = cfmd_allocator::AllocationPhase::start("h0010_stage_validate_locked");
        let r = &self.reservation;
        if r.directory != directory
            || r.predecessor != predecessor
            || read_current_manifest(directory)?.generation != predecessor
            || manifest_path(directory, r.generation).exists()
            || !replay_stage_path_h0010(directory, r.generation).is_file()
            || self.root.is_none()
            || self.wal.is_none()
        {
            return Err(invalid("staged directory generation is stale or consumed"));
        }
        for identity in &self.identities {
            identity.validate()?;
            super::publication_io_h0009::staged_file_validated_h0012();
        }
        Ok(())
    }
    pub(super) fn file_count(&self) -> usize {
        self.identities.len()
    }
}

/// Original generation namespace/pins, used only to stage a physical
/// checkpoint stream; the canonical manifest publisher remains unchanged.
pub struct HistoricalDirectoryCheckpointReservation1466(DirectoryStageReservationH0010);
pub struct HistoricalDirectoryCheckpointStage1466 {
    reservation: DirectoryStageReservationH0010,
    source: Arc<dyn SourceIssuedCheckpointLineage457>,
    checksum: u32,
    image: Arc<crate::DurablePhysicalCheckpointImage>,
    files: Vec<FileIdentityH0010, MetadataAllocation>,
}
impl DurableRevisionStore {
    pub fn reserve_historical_directory_checkpoint1466(
        &self,
    ) -> Result<Option<HistoricalDirectoryCheckpointReservation1466>, DurabilityError> {
        if self.backend.is_single_file() || self.backend.is_volatile() {
            return Ok(None);
        }
        if self.poisoned
            || self.streaming_checkpoint.is_some()
            || self.historical_epoch_anchors.is_empty()
        {
            return Err(invalid(
                "historical checkpoint staging requires exact directory source",
            ));
        }
        Ok(Some(HistoricalDirectoryCheckpointReservation1466(
            DirectoryStageReservationH0010::reserve(self)?,
        )))
    }
}
impl HistoricalDirectoryCheckpointReservation1466 {
    pub fn stage1466(
        self,
        head: &RowlessRevisionCandidate,
        source: Arc<dyn SourceIssuedCheckpointLineage457>,
        image: Arc<crate::DurablePhysicalCheckpointImage>,
    ) -> Result<HistoricalDirectoryCheckpointStage1466, DurabilityError> {
        let _phase =
            cfmd_allocator::AllocationPhase::start("historical_checkpoint_physical_unlocked1466");
        if head.id() != source.source_revision()
            || head.semantic_context() != source.semantic_context()
        {
            return Err(invalid(
                "staged historical physical source disagrees with semantic head",
            ));
        }
        if image.revision != head.id()
            || image.schema_revision != head.semantic_context().schema.revision
        {
            return Err(invalid(
                "staged historical physical image disagrees with semantic head",
            ));
        }
        image.validate().map_err(invalid)?;
        source.certify_physical_image457(&image)?;
        source.certify_lineage457()?;
        let r = self.0;
        let checksum = super::checkpoint_storage::write_checkpoint_generation_source457(
            &r.directory,
            r.generation,
            head,
            source.as_ref(),
        )?;
        let root_path = super::generation_layout::checkpoint_path(&r.directory, r.generation);
        let descriptor = super::checkpoint_storage::read_checkpoint_root_bounded(&root_path)?;
        let chunks = usize::from(crate::binary_codec::read_u16(&descriptor[6..8]));
        let mut files = Vec::with_capacity_in(chunks + 1, MetadataAllocation);
        files.push(FileIdentityH0010::capture(root_path)?);
        for n in 0..chunks {
            files.push(FileIdentityH0010::capture(
                super::generation_layout::checkpoint_chunk_path(&r.directory, r.generation, n),
            )?);
        }
        Ok(HistoricalDirectoryCheckpointStage1466 {
            reservation: r,
            source,
            checksum,
            image,
            files,
        })
    }
}
impl HistoricalDirectoryCheckpointStage1466 {
    pub(super) fn certify_source1466(
        &self,
        source: &Arc<dyn SourceIssuedCheckpointLineage457>,
        image: &crate::DurablePhysicalCheckpointImage,
    ) -> Result<(), DurabilityError> {
        if !Arc::ptr_eq(&self.source, source) || !std::ptr::eq(self.image.as_ref(), image) {
            return Err(invalid(
                "staged historical checkpoint has another original source",
            ));
        }
        Ok(())
    }
    pub(super) fn bind1466(
        &self,
        directory: &Path,
        predecessor: u64,
    ) -> Result<(u64, u32), DurabilityError> {
        let _phase =
            cfmd_allocator::AllocationPhase::start("historical_checkpoint_physical_bind1466");
        let r = &self.reservation;
        if r.directory != directory
            || r.predecessor != predecessor
            || read_current_manifest(directory)?.generation != predecessor
            || manifest_path(directory, r.generation).exists()
            || !replay_stage_path_h0010(directory, r.generation).is_file()
        {
            return Err(invalid(
                "staged historical checkpoint no longer binds current directory generation",
            ));
        }
        for file in &self.files {
            file.validate()?;
            super::publication_io_h0009::staged_file_validated_h0012();
        }
        Ok((r.generation, self.checksum))
    }
}
