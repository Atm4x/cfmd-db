use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use kernel_auth::Sha256Digest;
use kernel_types::RevisionId;
use sha2::{Digest, Sha256};

use crate::binary_codec::{crc32c, read_u16, read_u32, read_u64};

use super::file_io::sync_directory;
use super::format_registry::{DurableFormatRegistry, MANIFEST_ISSUED_FORMAT_TAG};
use super::generation_layout::{
    checkpoint_chunk_path, checkpoint_path, manifest_path, metadata_path, parse_generation_name,
    prepared_capsule_path, realization_path,
};
use super::publication_io_h0009 as io_work;
use super::publication_protocol::{PublicationAttempt, StoreFaultHook, StoreFaultPoint};
use crate::runtime::DurabilityError;

const MANIFEST_MAGIC: [u8; 4] = *b"CFMF";
const MANIFEST_HEADER_LEN: usize = 64;
const MANIFEST_ISSUED_LEN: usize = 96;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct ManifestRecord {
    pub(super) generation: u64,
    pub(super) base_revision: RevisionId,
    pub(super) published_head: RevisionId,
    pub(super) wal_first_lsn: u64,
    pub(super) published_tail_lsn: u64,
    pub(super) checkpoint_crc32c: u32,
    pub(super) metadata_crc32c: u32,
    pub(super) prepared_capsule_crc32c: u32,
}

pub(super) fn read_manifest_bytes_bounded(path: &Path) -> Result<Vec<u8>, DurabilityError> {
    let file = File::open(path)?;
    let mut bytes = Vec::new();
    file.take(u64::try_from(MANIFEST_ISSUED_LEN + 1).expect("manifest bound fits u64"))
        .read_to_end(&mut bytes)?;
    if bytes.len() > MANIFEST_ISSUED_LEN {
        return Err(DurabilityError::Corruption {
            offset: MANIFEST_ISSUED_LEN,
            reason: "manifest length mismatch",
        });
    }
    Ok(bytes)
}

/// The first issuer writes the immutable generation root directly into the
/// existing manifest rename/fdatasync publication boundary. WAL is excluded:
/// subsequent ordinary commits extend it after the source is first issued.
/// This local root is not a remote-origin signature or a WAL-retirement permit.
pub(super) fn publish_manifest_with_hook(
    directory: &Path,
    manifest: ManifestRecord,
    hook: &mut impl StoreFaultHook,
    publication: &mut PublicationAttempt,
) -> Result<(), DurabilityError> {
    let prepared = prepare_issued_manifest_h0010(directory, manifest)?;
    commit_issued_manifest_h0010(directory, &prepared, hook, publication)
}

pub(super) struct PreparedIssuedManifestH0010 {
    pub(super) record: ManifestRecord,
    bytes: Vec<u8>,
}

pub(super) fn prepare_issued_manifest_h0010(
    directory: &Path,
    manifest: ManifestRecord,
) -> Result<PreparedIssuedManifestH0010, DurabilityError> {
    let mut bytes = encode_manifest_header(manifest).to_vec();
    let metadata_root = super::metadata_storage::read_metadata_bytes_bounded(&metadata_path(
        directory,
        manifest.generation,
    ))?;
    if crc32c(&metadata_root) != manifest.metadata_crc32c {
        return Err(DurabilityError::Corruption {
            offset: 0,
            reason: "published durable metadata file checksum mismatch",
        });
    }
    let issued = issue_immutable_root833(directory, manifest.generation, &bytes)?;
    bytes.extend_from_slice(&issued.0);
    Ok(PreparedIssuedManifestH0010 {
        record: manifest,
        bytes,
    })
}

pub(super) fn commit_issued_manifest_h0010(
    directory: &Path,
    prepared: &PreparedIssuedManifestH0010,
    hook: &mut impl StoreFaultHook,
    publication: &mut PublicationAttempt,
) -> Result<(), DurabilityError> {
    stage_issued_manifest_h0010(directory, prepared, hook)?;
    commit_pending_manifest_h0010(directory, prepared.record.generation, hook, publication)
}

pub(super) fn pending_manifest_path_h0010(directory: &Path, generation: u64) -> PathBuf {
    directory.join(format!("pending-manifest-{generation:020}.tmp"))
}

pub(super) fn stage_issued_manifest_h0010(
    directory: &Path,
    prepared: &PreparedIssuedManifestH0010,
    hook: &mut impl StoreFaultHook,
) -> Result<(), DurabilityError> {
    let pending_path = pending_manifest_path_h0010(directory, prepared.record.generation);
    if pending_path.exists() {
        fs::remove_file(&pending_path)?;
    }
    let mut file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&pending_path)?;
    io_work::write_all(&mut file, &prepared.bytes)?;
    io_work::sync_all(&file)?;
    hook.hit(StoreFaultPoint::AfterPendingManifestSync)?;
    Ok(())
}

pub(super) fn commit_pending_manifest_h0010(
    directory: &Path,
    generation: u64,
    hook: &mut impl StoreFaultHook,
    publication: &mut PublicationAttempt,
) -> Result<(), DurabilityError> {
    let final_path = manifest_path(directory, generation);
    let pending_path = pending_manifest_path_h0010(directory, generation);
    publication.mark_manifest_rename_attempted();
    fs::rename(&pending_path, &final_path)?;
    hook.hit(StoreFaultPoint::AfterManifestRename)?;
    sync_directory(directory)?;
    hook.hit(StoreFaultPoint::AfterManifestDirectorySync)?;
    Ok(())
}

/// A canonical local source root has exactly one ordered immutable file set.
/// Transport includes the metadata pages; the issuer commits their SHA-256
/// roster via the metadata root. Non-page files contribute exact bytes.
pub(super) fn immutable_files833(
    directory: &Path,
    generation: u64,
) -> Result<Vec<(String, PathBuf)>, DurabilityError> {
    let root = checkpoint_path(directory, generation);
    let metadata = metadata_path(directory, generation);
    let descriptor = super::checkpoint_storage::read_checkpoint_root_bounded(&root)?;
    let chunks = usize::from(read_u16(&descriptor[6..8]));
    let mut files = Vec::with_capacity(chunks + 4);
    for path in [root, metadata] {
        if !path.is_file() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "issued generation lacks its original immutable checkpoint or metadata",
            });
        }
        files.push((
            path.file_name()
                .expect("generation file name")
                .to_string_lossy()
                .into_owned(),
            path,
        ));
    }
    for path in [
        prepared_capsule_path(directory, generation),
        realization_path(directory, generation),
    ] {
        if path.is_file() {
            files.push((
                path.file_name()
                    .expect("generation file name")
                    .to_string_lossy()
                    .into_owned(),
                path,
            ));
        }
    }
    for ordinal in 0..chunks {
        let path = checkpoint_chunk_path(directory, generation, ordinal);
        files.push((
            path.file_name()
                .expect("generation file name")
                .to_string_lossy()
                .into_owned(),
            path,
        ));
    }
    for path in super::metadata_storage::metadata_page_roster1031(directory, generation)? {
        files.push((
            path.file_name()
                .expect("metadata page name")
                .to_string_lossy()
                .into_owned(),
            path,
        ));
    }
    files.sort_unstable_by(|left, right| left.0.cmp(&right.0));
    Ok(files)
}

pub(super) fn immutable_root_prefix833(header: &[u8], files: usize) -> Sha256 {
    let mut digest = Sha256::new();
    digest.update(b"CFMD-ORIGINAL-PUBLISHER-ROOT-v2\0");
    digest.update(header);
    digest.update(
        u64::try_from(files)
            .expect("file roster fits u64")
            .to_le_bytes(),
    );
    digest
}

pub(super) fn immutable_root_file833(digest: &mut Sha256, name: &str, length: u64) {
    digest.update(
        u64::try_from(name.len())
            .expect("file name fits u64")
            .to_le_bytes(),
    );
    digest.update(name.as_bytes());
    digest.update(length.to_le_bytes());
}

fn issue_immutable_root833(
    directory: &Path,
    generation: u64,
    manifest_header: &[u8],
) -> Result<Sha256Digest, DurabilityError> {
    // CFDM v3 already commits each page ordinal, length and SHA-256. The
    // publisher binds that index once; rehashing page payloads here is redundant.
    let files = immutable_files833(directory, generation)?
        .into_iter()
        .filter(|(name, _)| {
            super::generation_layout::parse_metadata_page_generation1031(name).is_none()
        })
        .collect::<Vec<_>>();
    let mut digest = immutable_root_prefix833(manifest_header, files.len());
    let mut buffer = [0_u8; 64 * 1024];
    for (name, path) in files {
        let mut file = File::open(path)?;
        let len = file.metadata()?.len();
        immutable_root_file833(&mut digest, &name, len);
        let mut remaining = len;
        while remaining != 0 {
            let next_len =
                usize::try_from(remaining.min(buffer.len() as u64)).expect("bounded read size");
            let read = io_work::manifest_hash_read(&mut file, &mut buffer[..next_len])?;
            if read == 0 {
                return Err(DurabilityError::Corruption {
                    offset: 0,
                    reason: "issued generation immutable file truncated during verification",
                });
            }
            digest.update(&buffer[..read]);
            remaining -= read as u64;
        }
        if io_work::manifest_hash_read(&mut file, &mut buffer[..1])? != 0 {
            return Err(DurabilityError::Corruption {
                offset: 0,
                reason: "issued generation immutable file extended during verification",
            });
        }
    }
    Ok(Sha256Digest(digest.finalize().into()))
}

fn encode_manifest_header(manifest: ManifestRecord) -> [u8; MANIFEST_HEADER_LEN] {
    let mut bytes = [0_u8; MANIFEST_HEADER_LEN];
    bytes[0..4].copy_from_slice(&MANIFEST_MAGIC);
    bytes[4..6].copy_from_slice(&MANIFEST_ISSUED_FORMAT_TAG.to_le_bytes());
    bytes[6..8].copy_from_slice(&0_u16.to_le_bytes());
    bytes[8..16].copy_from_slice(&manifest.generation.to_le_bytes());
    bytes[16..24].copy_from_slice(&manifest.base_revision.raw().to_le_bytes());
    bytes[24..32].copy_from_slice(&manifest.published_head.raw().to_le_bytes());
    bytes[32..40].copy_from_slice(&manifest.wal_first_lsn.to_le_bytes());
    bytes[40..48].copy_from_slice(&manifest.published_tail_lsn.to_le_bytes());
    bytes[48..52].copy_from_slice(&manifest.checkpoint_crc32c.to_le_bytes());
    bytes[52..56].copy_from_slice(&manifest.metadata_crc32c.to_le_bytes());
    bytes[56..60].copy_from_slice(&manifest.prepared_capsule_crc32c.to_le_bytes());
    let checksum = crc32c(&bytes[..60]);
    bytes[60..64].copy_from_slice(&checksum.to_le_bytes());
    bytes
}

/// A current-format test frame with an explicitly supplied root. Tests that
/// exercise publication must use the real issuer instead.
#[cfg(test)]
pub(super) fn encode_manifest_test_frame(
    manifest: ManifestRecord,
    root: [u8; 32],
) -> [u8; MANIFEST_ISSUED_LEN] {
    let mut bytes = [0_u8; MANIFEST_ISSUED_LEN];
    bytes[..MANIFEST_HEADER_LEN].copy_from_slice(&encode_manifest_header(manifest));
    bytes[MANIFEST_HEADER_LEN..].copy_from_slice(&root);
    bytes
}

pub(super) fn decode_manifest(bytes: &[u8]) -> Result<ManifestRecord, DurabilityError> {
    if bytes.len() != MANIFEST_ISSUED_LEN {
        return Err(DurabilityError::Corruption {
            offset: 0,
            reason: "manifest length mismatch",
        });
    }
    if bytes[..4] != MANIFEST_MAGIC {
        return Err(DurabilityError::Corruption {
            offset: 0,
            reason: "manifest magic mismatch",
        });
    }
    let version = read_u16(&bytes[4..6]);
    DurableFormatRegistry::require_manifest(version)?;
    if read_u16(&bytes[6..8]) != 0 {
        return Err(DurabilityError::Corruption {
            offset: 0,
            reason: "unsupported manifest flags",
        });
    }
    if crc32c(&bytes[..60]) != read_u32(&bytes[60..64]) {
        return Err(DurabilityError::Corruption {
            offset: 0,
            reason: "manifest checksum mismatch",
        });
    }
    Ok(ManifestRecord {
        generation: read_u64(&bytes[8..16]),
        base_revision: RevisionId::new(read_u64(&bytes[16..24])),
        published_head: RevisionId::new(read_u64(&bytes[24..32])),
        wal_first_lsn: read_u64(&bytes[32..40]),
        published_tail_lsn: read_u64(&bytes[40..48]),
        checkpoint_crc32c: read_u32(&bytes[48..52]),
        metadata_crc32c: read_u32(&bytes[52..56]),
        prepared_capsule_crc32c: read_u32(&bytes[56..60]),
    })
}

pub(super) fn read_current_manifest(directory: &Path) -> Result<ManifestRecord, DurabilityError> {
    let generation = highest_manifest_generation(directory)?.ok_or(DurabilityError::Protocol {
        offset: 0,
        reason: "durable store has no published manifest",
    })?;
    read_manifest_generation(directory, generation)
}

pub(super) fn read_manifest_generation(
    directory: &Path,
    generation: u64,
) -> Result<ManifestRecord, DurabilityError> {
    let bytes = read_manifest_bytes_bounded(&manifest_path(directory, generation))?;
    let manifest = decode_manifest(&bytes)?;
    if manifest.generation != generation {
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: "manifest filename generation mismatch",
        });
    }
    Ok(manifest)
}

/// Verify the mandatory first-publication root against its immutable files.
pub(super) fn issued_root833(
    directory: &Path,
    generation: u64,
) -> Result<Sha256Digest, DurabilityError> {
    let _ = read_manifest_generation(directory, generation)?;
    let bytes = read_manifest_bytes_bounded(&manifest_path(directory, generation))?;
    decode_manifest(&bytes)?;
    if issue_immutable_root833(directory, generation, &bytes[..MANIFEST_HEADER_LEN])?.0
        != bytes[MANIFEST_HEADER_LEN..MANIFEST_ISSUED_LEN]
    {
        return Err(DurabilityError::Corruption {
            offset: 0,
            reason: "original issuer immutable generation commitment mismatch",
        });
    }
    super::metadata_storage::verify_metadata_pages1031(directory, generation)?;
    let mut digest = [0_u8; 32];
    digest.copy_from_slice(&bytes[MANIFEST_HEADER_LEN..MANIFEST_ISSUED_LEN]);
    Ok(Sha256Digest(digest))
}

pub(super) fn highest_manifest_generation(
    directory: &Path,
) -> Result<Option<u64>, DurabilityError> {
    let mut highest = None;
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            continue;
        };
        if let Some(generation) = parse_generation_name(name, "manifest-", ".cfmf") {
            highest = Some(highest.map_or(generation, |current: u64| current.max(generation)));
        }
    }
    Ok(highest)
}
