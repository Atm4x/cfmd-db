use super::publication_io_h0009 as io_work;
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::path::Path;

use kernel_revision::Revision;
use kernel_semantics::SemanticRegistry;
use kernel_types::RevisionId;

use crate::binary_codec::{crc32c, crc32c_update, read_u16, read_u32, read_u64};
use crate::checkpoint;

use super::file_io::{
    read_exact_file_payload, read_exact_or_corruption, read_exact_sized_file, require_file_eof,
};
use super::format_registry::{CHECKPOINT_FORMAT_TAG, DurableFormatRegistry};
use super::generation_layout::{checkpoint_chunk_path, checkpoint_path};
use super::manifest::ManifestRecord;
use crate::runtime::DurabilityError;

pub(super) const CHECKPOINT_MAGIC: [u8; 4] = *b"CFCP";
pub(super) const CHECKPOINT_HEADER_LEN: usize = 32;
pub(super) const MAX_CHECKPOINT_LEN: usize = 512 * 1024 * 1024;
pub(super) const DEFAULT_CHECKPOINT_CHUNK_SIZE: usize = 1024 * 1024;
pub(super) const CHECKPOINT_CHUNK_DESCRIPTOR_LEN: usize = 16;

pub(super) fn read_checkpoint_root_bounded(path: &Path) -> Result<Vec<u8>, DurabilityError> {
    let mut file = File::open(path)?;
    let mut header = [0_u8; CHECKPOINT_HEADER_LEN];
    read_exact_or_corruption(&mut file, &mut header, 0, "checkpoint header truncated")?;
    if header[..4] != CHECKPOINT_MAGIC {
        return Err(DurabilityError::Corruption {
            offset: 0,
            reason: "checkpoint magic mismatch",
        });
    }
    let version = read_u16(&header[4..6]);
    if crc32c(&header[..28]) != read_u32(&header[28..32]) {
        return Err(DurabilityError::Corruption {
            offset: 0,
            reason: "checkpoint header checksum mismatch",
        });
    }
    DurableFormatRegistry::require_checkpoint_current(version)?;
    let logical_len =
        usize::try_from(read_u64(&header[8..16])).map_err(|_| DurabilityError::PayloadTooLarge)?;
    if logical_len > MAX_CHECKPOINT_LEN {
        return Err(DurabilityError::Corruption {
            offset: 0,
            reason: "checkpoint logical stream exceeds configured bound",
        });
    }
    let tail_len = usize::from(read_u16(&header[6..8]))
        .checked_mul(CHECKPOINT_CHUNK_DESCRIPTOR_LEN)
        .ok_or(DurabilityError::PayloadTooLarge)?;
    let tail = read_exact_file_payload(
        &mut file,
        tail_len,
        CHECKPOINT_HEADER_LEN,
        "checkpoint file truncated",
    )?;
    require_file_eof(
        &mut file,
        CHECKPOINT_HEADER_LEN + tail_len,
        "checkpoint file has trailing bytes",
    )?;
    let mut root = Vec::new();
    root.try_reserve_exact(CHECKPOINT_HEADER_LEN + tail_len)
        .map_err(|_| DurabilityError::PayloadTooLarge)?;
    root.extend_from_slice(&header);
    root.extend_from_slice(&tail);
    Ok(root)
}

pub(super) fn checkpoint_chunk_count(
    logical_len: usize,
    chunk_size: usize,
) -> Result<usize, DurabilityError> {
    if chunk_size == 0 {
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: "checkpoint chunk size must be nonzero",
        });
    }
    let chunk_count = logical_len.div_ceil(chunk_size);
    u16::try_from(chunk_count).map_err(|_| DurabilityError::PayloadTooLarge)?;
    Ok(chunk_count)
}

pub(super) fn write_chunked_checkpoint_root(
    directory: &Path,
    generation: u64,
    revision: RevisionId,
    logical_len: usize,
    chunk_crcs: &[u32],
    chunk_size: usize,
) -> Result<u32, DurabilityError> {
    let expected_chunk_count = checkpoint_chunk_count(logical_len, chunk_size)?;
    if chunk_crcs.len() != expected_chunk_count {
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: "checkpoint chunk count disagrees with logical stream layout",
        });
    }
    let descriptor_capacity = chunk_crcs
        .len()
        .checked_mul(CHECKPOINT_CHUNK_DESCRIPTOR_LEN)
        .ok_or(DurabilityError::PayloadTooLarge)?;
    let mut descriptors = Vec::with_capacity(descriptor_capacity);
    for (ordinal, crc) in chunk_crcs.iter().copied().enumerate() {
        let start = ordinal.saturating_mul(chunk_size);
        let len = logical_len.saturating_sub(start).min(chunk_size);
        descriptors.extend_from_slice(
            &u32::try_from(ordinal)
                .map_err(|_| DurabilityError::PayloadTooLarge)?
                .to_le_bytes(),
        );
        descriptors.extend_from_slice(
            &u64::try_from(len)
                .map_err(|_| DurabilityError::PayloadTooLarge)?
                .to_le_bytes(),
        );
        descriptors.extend_from_slice(&crc.to_le_bytes());
    }
    let mut header = [0_u8; CHECKPOINT_HEADER_LEN];
    header[0..4].copy_from_slice(&CHECKPOINT_MAGIC);
    header[4..6].copy_from_slice(&CHECKPOINT_FORMAT_TAG.to_le_bytes());
    header[6..8].copy_from_slice(
        &u16::try_from(chunk_crcs.len())
            .map_err(|_| DurabilityError::PayloadTooLarge)?
            .to_le_bytes(),
    );
    header[8..16].copy_from_slice(
        &u64::try_from(logical_len)
            .map_err(|_| DurabilityError::PayloadTooLarge)?
            .to_le_bytes(),
    );
    header[16..24].copy_from_slice(&revision.raw().to_le_bytes());
    header[24..28].copy_from_slice(&crc32c(&descriptors).to_le_bytes());
    let header_crc = crc32c(&header[..28]);
    header[28..32].copy_from_slice(&header_crc.to_le_bytes());
    let path = checkpoint_path(directory, generation);
    let mut file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&path)?;
    io_work::write_all(&mut file, &header)?;
    io_work::write_all(&mut file, &descriptors)?;
    io_work::sync_all(&file)?;
    let crc = crc32c_update(!0_u32, &header);
    Ok(!crc32c_update(crc, &descriptors))
}

pub(super) fn validate_checkpoint_chunk_descriptors(
    descriptors: &[u8],
    chunk_count: usize,
    logical_len: usize,
) -> Result<(), DurabilityError> {
    let mut described_len = 0_usize;
    for ordinal in 0..chunk_count {
        let off = ordinal * CHECKPOINT_CHUNK_DESCRIPTOR_LEN;
        if usize::try_from(read_u32(&descriptors[off..off + 4])).ok() != Some(ordinal) {
            return Err(DurabilityError::Corruption {
                offset: off,
                reason: "checkpoint chunk ordinal mismatch",
            });
        }
        let len = usize::try_from(read_u64(&descriptors[off + 4..off + 12]))
            .map_err(|_| DurabilityError::PayloadTooLarge)?;
        described_len = described_len
            .checked_add(len)
            .ok_or(DurabilityError::PayloadTooLarge)?;
        if described_len > MAX_CHECKPOINT_LEN {
            return Err(DurabilityError::Corruption {
                offset: off,
                reason: "checkpoint chunk descriptors exceed configured bound",
            });
        }
    }
    if described_len != logical_len {
        return Err(DurabilityError::Corruption {
            offset: 0,
            reason: "checkpoint root logical length disagrees with chunk descriptors",
        });
    }
    Ok(())
}

/// Supplies only one verified checkpoint chunk at a time to the canonical
/// decoder. Chunk hashes and physical file framing are checked before their
/// bytes become visible to the logical parser.
struct VerifiedCheckpointChunks<'a> {
    directory: &'a Path,
    generation: u64,
    descriptors: &'a [u8],
    next_chunk: usize,
    chunk: Vec<u8>,
    cursor: usize,
    failure: Option<DurabilityError>,
}

impl VerifiedCheckpointChunks<'_> {
    fn chunk_count(&self) -> usize {
        self.descriptors.len() / CHECKPOINT_CHUNK_DESCRIPTOR_LEN
    }

    fn load_next(&mut self) -> std::io::Result<bool> {
        if self.next_chunk == self.chunk_count() {
            return Ok(false);
        }
        let ordinal = self.next_chunk;
        let off = ordinal * CHECKPOINT_CHUNK_DESCRIPTOR_LEN;
        let len = usize::try_from(read_u64(&self.descriptors[off + 4..off + 12]))
            .map_err(|_| std::io::Error::from(std::io::ErrorKind::InvalidData))?;
        let expected_crc = read_u32(&self.descriptors[off + 12..off + 16]);
        let chunk = match read_exact_sized_file(
            &checkpoint_chunk_path(self.directory, self.generation, ordinal),
            len,
            "checkpoint chunk truncated",
            "checkpoint chunk has trailing bytes",
        ) {
            Ok(chunk) => chunk,
            Err(error) => {
                self.failure = Some(error);
                return Err(std::io::ErrorKind::InvalidData.into());
            }
        };
        if crc32c(&chunk) != expected_crc {
            self.failure = Some(DurabilityError::Corruption {
                offset: ordinal,
                reason: "checkpoint chunk integrity mismatch",
            });
            return Err(std::io::ErrorKind::InvalidData.into());
        }
        self.next_chunk += 1;
        self.chunk = chunk;
        self.cursor = 0;
        Ok(true)
    }
}

impl Read for VerifiedCheckpointChunks<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        if buffer.is_empty() {
            return Ok(0);
        }
        while self.cursor == self.chunk.len() {
            if !self.load_next()? {
                return Ok(0);
            }
        }
        let count = (self.chunk.len() - self.cursor).min(buffer.len());
        buffer[..count].copy_from_slice(&self.chunk[self.cursor..self.cursor + count]);
        self.cursor += count;
        Ok(count)
    }
}

/// One framing, checksum and epoch admission for both full and source-native
/// checkpoint decoders. It never accumulates all logical checkpoint bytes.
fn with_verified_checkpoint_stream<T>(
    directory: &Path,
    manifest: ManifestRecord,
    decode: impl FnOnce(&mut dyn Read, u64) -> Result<(RevisionId, T), DurabilityError>,
) -> Result<T, DurabilityError> {
    let root = read_checkpoint_root_bounded(&checkpoint_path(directory, manifest.generation))?;
    if crc32c(&root) != manifest.checkpoint_crc32c {
        return Err(DurabilityError::Corruption {
            offset: 0,
            reason: "published checkpoint file checksum mismatch",
        });
    }
    let header = &root[..CHECKPOINT_HEADER_LEN];
    DurableFormatRegistry::require_checkpoint_current(read_u16(&header[4..6]))?;
    let descriptors = &root[CHECKPOINT_HEADER_LEN..];
    if crc32c(descriptors) != read_u32(&header[24..28]) {
        return Err(DurabilityError::Corruption {
            offset: 0,
            reason: "checkpoint root descriptor checksum mismatch",
        });
    }
    let chunk_count = usize::from(read_u16(&header[6..8]));
    let descriptor_len = chunk_count
        .checked_mul(CHECKPOINT_CHUNK_DESCRIPTOR_LEN)
        .ok_or(DurabilityError::PayloadTooLarge)?;
    if root.len() != CHECKPOINT_HEADER_LEN + descriptor_len {
        return Err(DurabilityError::Corruption {
            offset: 0,
            reason: "checkpoint root descriptor length mismatch",
        });
    }
    let logical_len =
        usize::try_from(read_u64(&header[8..16])).map_err(|_| DurabilityError::PayloadTooLarge)?;
    validate_checkpoint_chunk_descriptors(descriptors, chunk_count, logical_len)?;
    let mut stream = VerifiedCheckpointChunks {
        directory,
        generation: manifest.generation,
        descriptors,
        next_chunk: 0,
        chunk: Vec::new(),
        cursor: 0,
        failure: None,
    };
    let decoded = decode(&mut stream, logical_len as u64);
    if let Some(error) = stream.failure.take() {
        return Err(error);
    }
    let (revision, image) = decoded?;
    if revision.raw() != read_u64(&header[16..24]) {
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: "checkpoint root cut revision mismatch",
        });
    }
    Ok(image)
}

/// Returns the byte-original, manifest-admitted logical checkpoint stream.
/// No semantic re-encoding is permitted: the physical checkpoint and its
/// stable handles must be checked independently by the native caller.
pub(super) fn read_original_checkpoint_frame797(
    directory: &Path,
    manifest: ManifestRecord,
    registry: &SemanticRegistry,
) -> Result<Vec<u8>, DurabilityError> {
    with_verified_checkpoint_stream(directory, manifest, |reader, len| {
        let size = usize::try_from(len).map_err(|_| DurabilityError::PayloadTooLarge)?;
        if size > MAX_CHECKPOINT_LEN {
            return Err(DurabilityError::PayloadTooLarge);
        }
        let mut bytes = vec![0_u8; size];
        reader
            .read_exact(&mut bytes)
            .map_err(|_| DurabilityError::Corruption {
                offset: 0,
                reason: "original checkpoint stream was truncated",
            })?;
        let revision = checkpoint::decode_revision(&bytes, registry)?;
        Ok((revision.id(), bytes))
    })
}

/// Read the exact published frame once and compare it to the already pinned
/// checkpoint authority. Unlike the public full-frame audit this is the
/// internal rotation path, under the existing exclusive store lock.
pub(super) fn read_pinned_checkpoint_frame1028(
    directory: &Path,
    manifest: ManifestRecord,
    authority: &super::CheckpointAuthority,
) -> Result<Vec<u8>, DurabilityError> {
    with_verified_checkpoint_stream(directory, manifest, |reader, len| {
        let size = usize::try_from(len).map_err(|_| DurabilityError::PayloadTooLarge)?;
        if size > MAX_CHECKPOINT_LEN {
            return Err(DurabilityError::PayloadTooLarge);
        }
        let mut bytes = vec![0_u8; size];
        reader
            .read_exact(&mut bytes)
            .map_err(|_| DurabilityError::Corruption {
                offset: 0,
                reason: "original checkpoint stream was truncated",
            })?;
        match authority {
            super::CheckpointAuthority::Full(revision) => {
                let mut remaining = bytes.as_slice();
                checkpoint::stream_revision(revision, &mut |chunk| {
                    remaining =
                        remaining
                            .strip_prefix(chunk)
                            .ok_or(DurabilityError::Corruption {
                                offset: 0,
                                reason: "published checkpoint differs from pinned full owner",
                            })?;
                    Ok(())
                })?;
                if !remaining.is_empty() {
                    return Err(DurabilityError::Corruption {
                        offset: 0,
                        reason: "published checkpoint has trailing bytes",
                    });
                }
            }
            super::CheckpointAuthority::Rowless { semantic, physical } => {
                checkpoint::verify_pinned_rowless_frame1028(&bytes, semantic, physical.as_ref())?;
            }
        }
        Ok((authority.id(), bytes))
    })
}

pub(super) fn read_checkpoint_generation(
    directory: &Path,
    manifest: ManifestRecord,
    registry: &SemanticRegistry,
) -> Result<Revision, DurabilityError> {
    with_verified_checkpoint_stream(directory, manifest, |reader, len| {
        let revision = checkpoint::decode_revision_from_reader(reader, len, registry)?;
        Ok((revision.id(), revision))
    })
}

/// A source-native checkpoint entrypoint over the same checked chunk framing.
/// The independently issued physical source must be supplied by the caller;
/// a failure never invokes the full semantic revision decoder.
/// Parses only the independently framed checkpoint lineage/cardinality
/// proposal. It must be paired with a second verified physical observation;
/// this first scan does not itself grant source or durable authority.
pub(super) fn read_checkpoint_generation_bootstrap378(
    directory: &Path,
    manifest: ManifestRecord,
) -> Result<crate::CheckpointBootstrapProposal, DurabilityError> {
    with_verified_checkpoint_stream(directory, manifest, |reader, len| {
        let proposal = crate::parse_unadmitted_checkpoint_bootstrap(reader, len)?;
        Ok((proposal.revision(), proposal))
    })
}

pub(super) fn read_checkpoint_generation_source_native(
    directory: &Path,
    manifest: ManifestRecord,
    source: &dyn super::SourceIssuedCheckpointRows,
) -> Result<crate::SourceNativeCheckpointImage, DurabilityError> {
    with_verified_checkpoint_stream(directory, manifest, |reader, len| {
        let image = crate::decode_source_native_checkpoint(reader, len, source)?;
        Ok((image.revision, image))
    })
}

pub(super) fn read_checkpoint_generation_source_native_births390(
    directory: &Path,
    manifest: ManifestRecord,
    source: &dyn super::SourceIssuedCheckpointRows,
    proposal: &crate::CheckpointBootstrapProposal,
) -> Result<crate::SourceNativeBirthImage390, DurabilityError> {
    with_verified_checkpoint_stream(directory, manifest, |reader, len| {
        let image =
            crate::decode_source_native_checkpoint_births390(reader, len, source, proposal)?;
        Ok((image.revision(), image))
    })
}

pub(super) fn read_checkpoint_generation_source_native_admission390(
    directory: &Path,
    manifest: ManifestRecord,
    source: &dyn super::SourceIssuedCheckpointRows,
    proposal: &crate::CheckpointBootstrapProposal,
) -> Result<crate::SourceNativeAdmissionImage390, DurabilityError> {
    with_verified_checkpoint_stream(directory, manifest, |reader, len| {
        let image =
            crate::decode_source_native_checkpoint_admission390(reader, len, source, proposal)?;
        Ok((image.revision(), image))
    })
}

pub(super) fn write_checkpoint_generation(
    directory: &Path,
    generation: u64,
    revision: &Revision,
) -> Result<u32, DurabilityError> {
    let mut logical_len = 0_usize;
    let mut chunk = Vec::with_capacity(DEFAULT_CHECKPOINT_CHUNK_SIZE);
    let mut chunk_crcs = Vec::new();

    let mut flush_chunk = |chunk: &mut Vec<u8>| -> Result<(), DurabilityError> {
        if chunk.is_empty() {
            return Ok(());
        }
        let ordinal = chunk_crcs.len();
        let mut file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(checkpoint_chunk_path(directory, generation, ordinal))?;
        file.write_all(chunk)?;
        file.sync_all()?;
        chunk_crcs.push(crc32c(chunk));
        chunk.clear();
        Ok(())
    };

    checkpoint::stream_revision(revision, &mut |mut bytes| {
        logical_len = logical_len
            .checked_add(bytes.len())
            .ok_or(DurabilityError::PayloadTooLarge)?;
        if logical_len > MAX_CHECKPOINT_LEN {
            return Err(DurabilityError::PayloadTooLarge);
        }
        while !bytes.is_empty() {
            let remaining = DEFAULT_CHECKPOINT_CHUNK_SIZE - chunk.len();
            let take = remaining.min(bytes.len());
            chunk.extend_from_slice(&bytes[..take]);
            bytes = &bytes[take..];
            if chunk.len() == DEFAULT_CHECKPOINT_CHUNK_SIZE {
                flush_chunk(&mut chunk)?;
            }
        }
        Ok(())
    })?;
    flush_chunk(&mut chunk)?;
    write_chunked_checkpoint_root(
        directory,
        generation,
        revision.id(),
        logical_len,
        &chunk_crcs,
        DEFAULT_CHECKPOINT_CHUNK_SIZE,
    )
}

/// Same chunked checkpoint root as the full serializer, sourced only from
/// a pinned Physical/B1 and the immutable non-relation semantic candidate.
pub(super) fn write_checkpoint_generation_source457(
    directory: &Path,
    generation: u64,
    head: &kernel_revision::RowlessRevisionCandidate,
    source: &dyn super::SourceIssuedCheckpointLineage457,
) -> Result<u32, DurabilityError> {
    let mut logical_len = 0_usize;
    let mut chunk = Vec::with_capacity(DEFAULT_CHECKPOINT_CHUNK_SIZE);
    let mut chunk_crcs = Vec::new();
    let mut flush = |chunk: &mut Vec<u8>| -> Result<(), DurabilityError> {
        if chunk.is_empty() {
            return Ok(());
        }
        let ordinal = chunk_crcs.len();
        let mut file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(checkpoint_chunk_path(directory, generation, ordinal))?;
        io_work::write_all(&mut file, chunk)?;
        io_work::sync_all(&file)?;
        io_work::checkpoint_chunk_written();
        chunk_crcs.push(crc32c(chunk));
        chunk.clear();
        Ok(())
    };
    crate::checkpoint::stream_source_native_revision457(
        head.id(),
        head.semantic_context(),
        head.non_relation_view(),
        source,
        &mut |mut bytes| {
            logical_len = logical_len
                .checked_add(bytes.len())
                .ok_or(DurabilityError::PayloadTooLarge)?;
            if logical_len > MAX_CHECKPOINT_LEN {
                return Err(DurabilityError::PayloadTooLarge);
            }
            while !bytes.is_empty() {
                let count = (DEFAULT_CHECKPOINT_CHUNK_SIZE - chunk.len()).min(bytes.len());
                chunk.extend_from_slice(&bytes[..count]);
                bytes = &bytes[count..];
                if chunk.len() == DEFAULT_CHECKPOINT_CHUNK_SIZE {
                    flush(&mut chunk)?;
                }
            }
            Ok(())
        },
    )?;
    flush(&mut chunk)?;
    write_chunked_checkpoint_root(
        directory,
        generation,
        head.id(),
        logical_len,
        &chunk_crcs,
        DEFAULT_CHECKPOINT_CHUNK_SIZE,
    )
}
