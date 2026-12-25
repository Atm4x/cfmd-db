use super::publication_io_h0009 as io_work;
use cfmd_allocator::MetadataAllocation;
type MetadataBuffer = Vec<u8, MetadataAllocation>;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, OpenOptions};
use std::io::{BufReader, Read, Write};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use sha2::{Digest, Sha256};

use crate::binary_codec::{BinarySink, crc32c, read_u16, read_u32, read_u64};
use crate::metadata;
use crate::runtime::{CodecError, DurabilityError};

use super::file_io::{read_exact_or_corruption, require_file_eof};
use super::format_registry::{DurableFormatRegistry, METADATA_FILE_TAG};
use super::generation_layout::{metadata_page_path1031, metadata_path, parse_generation_name};
use super::manifest::{
    ManifestRecord, highest_manifest_generation, read_current_manifest, read_manifest_generation,
};

pub(super) const METADATA_MAGIC: [u8; 4] = *b"CFDM";
pub(super) const METADATA_HEADER_LEN: usize = 16;
const MAX_METADATA_LEN: usize = 512 * 1024 * 1024;
const MAX_PAGES1031: usize = 4096;
const PAGE_BYTES1031: usize = crate::history_frames1034::HISTORY_PAGE_BYTES1034;
const PAGE_DESCRIPTOR_LEN1031: usize = 4 + 32 + 2 + 32;
const NATIVE_CHUNKS_PER_PACK1031: usize = 64;

fn corrupt(reason: &'static str) -> DurabilityError {
    DurabilityError::Corruption { offset: 0, reason }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct PageDescriptor1031 {
    pub(super) len: u32,
    pub(super) digest: [u8; 32],
}

type PackKey1033 = [u8; 32];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct PackMark1033 {
    count: u16,
    key: PackKey1033,
}

struct MetadataRoot1031 {
    bytes: Vec<u8>,
    payload_len: usize,
    pages: Vec<PageDescriptor1031>,
    marks: Vec<Option<PackMark1033>>,
}

// CFDM v3: the old flags field is the ordered page count. The manifest CRC
// covers the root bytes; every entry commits the exact page length and SHA-256.
// The first page of each native pack additionally commits its ordered chunk key
// and page count. Continuation and ordinary pages have an empty mark.
// The logical payload remains the single canonical metadata stream. A second
// full-payload CRC is redundant: the manifest binds this ordered SHA roster.
fn read_raw_root1031(path: &Path) -> Result<Vec<u8>, DurabilityError> {
    let mut file = File::open(path)?;
    let mut header = [0_u8; METADATA_HEADER_LEN];
    read_exact_or_corruption(
        &mut file,
        &mut header,
        0,
        "durable metadata header truncated",
    )?;
    if header[..4] != METADATA_MAGIC {
        return Err(corrupt("durable metadata magic mismatch"));
    }
    DurableFormatRegistry::require_metadata(read_u16(&header[4..6]))?;
    let count = usize::from(read_u16(&header[6..8]));
    if count > MAX_PAGES1031 {
        return Err(corrupt("durable metadata page count exceeds bound"));
    }
    let len =
        usize::try_from(read_u64(&header[8..16])).map_err(|_| DurabilityError::PayloadTooLarge)?;
    if len > MAX_METADATA_LEN {
        return Err(corrupt("durable metadata payload length mismatch"));
    }
    let root_len = METADATA_HEADER_LEN + count * PAGE_DESCRIPTOR_LEN1031;
    let mut bytes = vec![0; root_len];
    bytes[..METADATA_HEADER_LEN].copy_from_slice(&header);
    read_exact_or_corruption(
        &mut file,
        &mut bytes[METADATA_HEADER_LEN..],
        METADATA_HEADER_LEN,
        "durable metadata payload truncated",
    )?;
    require_file_eof(
        &mut file,
        root_len,
        "durable metadata file has trailing bytes",
    )?;
    Ok(bytes)
}

fn parse_root1031(bytes: Vec<u8>) -> Result<MetadataRoot1031, DurabilityError> {
    let payload_len =
        usize::try_from(read_u64(&bytes[8..16])).map_err(|_| DurabilityError::PayloadTooLarge)?;
    let count = (bytes.len() - METADATA_HEADER_LEN) / PAGE_DESCRIPTOR_LEN1031;
    let mut pages = Vec::with_capacity(count);
    let mut marks = Vec::with_capacity(count);
    let mut total = 0usize;
    for entry in bytes[METADATA_HEADER_LEN..].chunks_exact(PAGE_DESCRIPTOR_LEN1031) {
        let len = read_u32(&entry[..4]);
        if len == 0 || len as usize > PAGE_BYTES1031 {
            return Err(corrupt("durable metadata page length invalid"));
        }
        total = total
            .checked_add(len as usize)
            .ok_or(DurabilityError::PayloadTooLarge)?;
        pages.push(PageDescriptor1031 {
            len,
            digest: entry[4..36].try_into().expect("descriptor digest"),
        });
        let count = read_u16(&entry[36..38]);
        let key = entry[38..].try_into().expect("pack key");
        if count == 0 && key != [0; 32] {
            return Err(corrupt("invalid empty metadata pack mark"));
        }
        marks.push((count != 0).then_some(PackMark1033 { count, key }));
    }
    if total != payload_len || pages.is_empty() {
        return Err(corrupt("durable metadata page roster length mismatch"));
    }
    let root = MetadataRoot1031 {
        bytes,
        payload_len,
        pages,
        marks,
    };
    root.pack_ranges1033()?;
    Ok(root)
}

impl MetadataRoot1031 {
    fn pack_ranges1033(&self) -> Result<BTreeMap<PackKey1033, Range<usize>>, DurabilityError> {
        let mut result = BTreeMap::<PackKey1033, Range<usize>>::new();
        let mut i = 0;
        while i < self.pages.len() {
            let Some(mark) = self.marks[i] else {
                i += 1;
                continue;
            };
            let end = i + usize::from(mark.count);
            if end > self.pages.len()
                || self.marks[i + 1..end].iter().any(Option::is_some)
                || self.pages[i..end - 1]
                    .iter()
                    .any(|page| page.len as usize != PAGE_BYTES1031)
            {
                return Err(corrupt("invalid metadata pack page range"));
            }
            if let Some(prior) = result.get(&mark.key) {
                if self.pages[prior.clone()] != self.pages[i..end] {
                    return Err(corrupt("conflicting metadata pack recipes"));
                }
            } else {
                result.insert(mark.key, i..end);
            }
            i = end;
        }
        Ok(result)
    }

    fn ordered_packs1033(&self) -> Vec<(u64, PackKey1033, usize)> {
        let mut offset = 0u64;
        let mut result = Vec::new();
        for (i, page) in self.pages.iter().enumerate() {
            if let Some(mark) = self.marks[i] {
                let len = self.pages[i..i + usize::from(mark.count)]
                    .iter()
                    .map(|p| p.len as usize)
                    .sum();
                result.push((offset, mark.key, len));
            }
            offset += u64::from(page.len);
        }
        result
    }
}

fn pack_key1033(
    pack: crate::PhysicalFrameView1095<'_>,
) -> Result<(PackKey1033, usize, usize), &'static str> {
    let mut hash = Sha256::new();
    hash.update(b"CFMD-NATIVE-PACK-v3\0");
    hash.update((PAGE_BYTES1031 as u64).to_le_bytes());
    hash.update((pack.len() as u64).to_le_bytes());
    let mut total = 0usize;
    let mut live = 0usize;
    for chunk in pack.iter() {
        let chunk = chunk.map_err(|_| "invalid native frame commitment")?;
        hash.update((chunk.len() as u64).to_le_bytes());
        hash.update(chunk.digest1033());
        total = total
            .checked_add(chunk.len())
            .ok_or("native pack length overflow")?;
        live = live
            .checked_add(chunk.live1097())
            .ok_or("native pack live count overflow")?;
    }
    Ok((hash.finalize().into(), total, live))
}

fn observe_image_packs1033(
    offset: u64,
    image: &crate::PhysicalImageBytes1032,
    expected: &mut impl Iterator<Item = (u64, PackKey1033, usize)>,
) -> Result<(), &'static str> {
    if let Some((header, chunks)) = image.native_frames() {
        let mut at = offset
            + header.len() as u64
            + (image
                .native_free1097()
                .ok_or("missing native free owner")?
                .slot_len() as u64)
                * 8;
        for pack in chunks.chunks(NATIVE_CHUNKS_PER_PACK1031) {
            let (key, len, _) = pack_key1033(pack)?;
            if expected.next() != Some((at, key, len)) {
                return Err("published metadata pack recipe differs from native chunks");
            }
            at += len as u64;
        }
    }
    Ok(())
}

pub(super) fn read_metadata_bytes_bounded(path: &Path) -> Result<Vec<u8>, DurabilityError> {
    read_raw_root1031(path)
}

pub(super) fn metadata_page_roster1031(
    directory: &Path,
    generation: u64,
) -> Result<Vec<PathBuf>, DurabilityError> {
    let root = parse_root1031(read_raw_root1031(&metadata_path(directory, generation))?)?;
    Ok((0..root.pages.len())
        .map(|i| metadata_page_path1031(directory, generation, i))
        .collect())
}

pub(super) fn metadata_page_bindings1031(
    directory: &Path,
    generation: u64,
) -> Result<Vec<(PathBuf, PageDescriptor1031)>, DurabilityError> {
    let root = parse_root1031(read_raw_root1031(&metadata_path(directory, generation))?)?;
    Ok(root
        .pages
        .into_iter()
        .enumerate()
        .map(|(i, page)| (metadata_page_path1031(directory, generation, i), page))
        .collect())
}

pub(super) fn verify_metadata_pages1031(
    directory: &Path,
    generation: u64,
) -> Result<(), DurabilityError> {
    let mut buffer = MetadataBuffer::new_in(MetadataAllocation);
    for (path, page) in metadata_page_bindings1031(directory, generation)? {
        read_page_into1036(&path, page, &mut buffer)?;
    }
    Ok(())
}

fn verify_reused_page1031(path: &Path, bytes: &[u8]) -> Result<(), DurabilityError> {
    let mut file = File::open(path)?;
    let meta = file.metadata()?;
    if !meta.is_file() || meta.len() != bytes.len() as u64 {
        return Err(corrupt("reused metadata page length mismatch"));
    }
    let mut buffer = [0; 64 * 1024];
    for expected in bytes.chunks(buffer.len()) {
        file.read_exact(&mut buffer[..expected.len()])?;
        if &buffer[..expected.len()] != expected {
            return Err(corrupt("reused metadata page content mismatch"));
        }
    }
    require_file_eof(
        &mut file,
        bytes.len(),
        "reused metadata page has trailing bytes",
    )
}

#[cfg(test)]
std::thread_local! {
    static METADATA_PAYLOAD_READ_BYTES1035: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
pub(super) fn take_metadata_payload_read_bytes1035() -> usize {
    METADATA_PAYLOAD_READ_BYTES1035.replace(0)
}

fn read_page_into1036(
    path: &Path,
    expected: PageDescriptor1031,
    bytes: &mut MetadataBuffer,
) -> Result<(), DurabilityError> {
    let mut file = File::open(path).map_err(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            corrupt("published durable metadata page is missing")
        } else {
            DurabilityError::Io(error)
        }
    })?;
    if !file.metadata()?.is_file() || file.metadata()?.len() != u64::from(expected.len) {
        return Err(corrupt("published durable metadata page length mismatch"));
    }
    let len = expected.len as usize;
    bytes
        .try_reserve_exact(len.saturating_sub(bytes.len()))
        .map_err(|_| DurabilityError::PayloadTooLarge)?;
    bytes.resize(len, 0);
    read_exact_or_corruption(
        &mut file,
        bytes,
        0,
        "published durable metadata page truncated",
    )?;
    require_file_eof(
        &mut file,
        bytes.len(),
        "published durable metadata page has trailing bytes",
    )?;
    if Sha256::digest(bytes.as_slice()).as_slice() != expected.digest {
        return Err(corrupt("published durable metadata page digest mismatch"));
    }
    #[cfg(test)]
    METADATA_PAYLOAD_READ_BYTES1035.set(METADATA_PAYLOAD_READ_BYTES1035.get() + bytes.len());
    Ok(())
}

struct MetadataPageReader1031<'a> {
    directory: &'a Path,
    generation: u64,
    pages: &'a [PageDescriptor1031],
    index: usize,
    bytes: MetadataBuffer,
    position: usize,
    failure: Option<DurabilityError>,
}

impl Read for MetadataPageReader1031<'_> {
    fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
        if out.is_empty() {
            return Ok(0);
        }
        if self.failure.is_some() {
            return Err(std::io::Error::other("metadata page validation failed"));
        }
        if self.position == self.bytes.len() {
            let Some(&expected) = self.pages.get(self.index) else {
                return Ok(0);
            };
            let path = metadata_page_path1031(self.directory, self.generation, self.index);
            if let Err(error) = read_page_into1036(&path, expected, &mut self.bytes) {
                self.failure = Some(error);
                return Err(std::io::Error::other("metadata page validation failed"));
            }
            self.index += 1;
            self.position = 0;
        }
        let count = out.len().min(self.bytes.len() - self.position);
        out[..count].copy_from_slice(&self.bytes[self.position..self.position + count]);
        self.position += count;
        Ok(count)
    }
}

pub(super) fn read_published_metadata(
    directory: &Path,
    manifest: ManifestRecord,
) -> Result<metadata::DurableStoreMetadata, DurabilityError> {
    read_published_metadata_pages1031(directory, manifest).map(|(metadata, _)| metadata)
}

/// Exact immutable metadata root produced by the writer or verified by cold admission.
#[derive(Debug)]
pub(super) struct VerifiedMetadataRoot1035 {
    directory: PathBuf,
    generation: u64,
    bytes: Vec<u8>,
    pages: Vec<PageIdentity1035>,
}

/// Cheap namespace sanity check, not a byte-integrity proof or an external
/// antirollback guarantee. Hardlinking does not modify the file's mtime.
#[derive(Debug, PartialEq, Eq)]
struct PageIdentity1035 {
    len: u64,
    modified: std::time::SystemTime,
    #[cfg(unix)]
    dev: u64,
    #[cfg(unix)]
    ino: u64,
}

impl PageIdentity1035 {
    fn read(path: &Path, descriptor: PageDescriptor1031) -> Result<Self, DurabilityError> {
        #[cfg(unix)]
        use std::os::unix::fs::MetadataExt;
        let meta = fs::symlink_metadata(path)?;
        if !meta.is_file() || meta.len() != u64::from(descriptor.len) {
            return Err(corrupt("published metadata page length or type mismatch"));
        }
        Ok(Self {
            len: meta.len(),
            modified: meta.modified()?,
            #[cfg(unix)]
            dev: meta.dev(),
            #[cfg(unix)]
            ino: meta.ino(),
        })
    }
}

fn capture_page_identities1035(
    directory: &Path,
    generation: u64,
    pages: &[PageDescriptor1031],
) -> Result<Vec<PageIdentity1035>, DurabilityError> {
    pages
        .iter()
        .enumerate()
        .map(|(i, page)| {
            PageIdentity1035::read(&metadata_page_path1031(directory, generation, i), *page)
        })
        .collect()
}

impl VerifiedMetadataRoot1035 {
    pub(super) fn checksum(&self) -> u32 {
        crc32c(&self.bytes)
    }
    pub(super) fn same_root(&self, other: &Self) -> bool {
        self.directory == other.directory
            && self.generation == other.generation
            && self.bytes == other.bytes
            && self.pages == other.pages
    }

    fn validate_pages(&self, root: &MetadataRoot1031) -> Result<(), DurabilityError> {
        if self.pages != capture_page_identities1035(&self.directory, self.generation, &root.pages)?
        {
            return Err(corrupt(
                "published metadata page identity changed under active owner",
            ));
        }
        Ok(())
    }
}

/// The directory lock owns one published metadata cut. The active runtime can
/// mutate its retry/effect state, but never changes this published projection.
/// Once a historical base exists, only the frontier and shared history owner
/// are needed for subsequent CFT5 issuance.
#[derive(Debug)]
pub(super) struct PublishedMetadata1035 {
    manifest: ManifestRecord,
    root: Arc<VerifiedMetadataRoot1035>,
    frontier: BTreeSet<kernel_change::RevisionEffectId>,
    causal_root: Option<kernel_types::RevisionId>,
    history: Option<crate::history_frames1034::HistoryFrames1034>,
    base_metadata: Option<Box<metadata::DurableStoreMetadata>>,
}

pub(super) struct PublishedRelativeMetadata1320 {
    manifest: ManifestRecord,
    root: Arc<VerifiedMetadataRoot1035>,
    history: Option<crate::history_frames1034::HistoryFrames1034>,
}
impl PublishedRelativeMetadata1320 {
    pub(super) fn certify(
        &self,
        directory: &Path,
        generation: u64,
        base: kernel_types::RevisionId,
        expected: Option<&crate::history_frames1034::HistoryFrames1034>,
    ) -> Result<bool, DurabilityError> {
        let manifest = super::manifest::read_manifest_generation(directory, generation)?;
        self.certify_manifest1383(directory, manifest)?;
        super::manifest::issued_root833(directory, generation)?;
        if self.history.as_ref() != expected {
            return Err(corrupt(
                "published history differs from captured generation",
            ));
        }
        Ok(manifest.generation == generation && manifest.base_revision == base)
    }
    pub(super) fn certify_manifest1383(
        &self,
        directory: &Path,
        manifest: ManifestRecord,
    ) -> Result<(), DurabilityError> {
        if self.manifest != manifest
            || self.root.directory != directory
            || self.root.generation != manifest.generation
            || self.root.checksum() != manifest.metadata_crc32c
            || read_raw_root1031(&metadata_path(directory, manifest.generation))? != self.root.bytes
        {
            return Err(corrupt(
                "published metadata owner differs from captured generation",
            ));
        }
        Ok(())
    }
}

impl PublishedMetadata1035 {
    pub(super) fn from_written(
        manifest: ManifestRecord,
        root: VerifiedMetadataRoot1035,
        metadata: metadata::DurableStoreMetadata,
    ) -> Self {
        let frontier = metadata
            .revision_effect_frontiers
            .get(&manifest.base_revision)
            .cloned()
            .unwrap_or_default();
        let causal_root = metadata.causal_coverage_root;
        let history = metadata.early_source687.clone();
        let base_metadata = if history.is_none() {
            Some(Box::new(metadata))
        } else {
            None
        };
        Self {
            manifest,
            root: Arc::new(root),
            frontier,
            causal_root,
            history,
            base_metadata,
        }
    }

    fn from_read(
        manifest: ManifestRecord,
        root: VerifiedMetadataRoot1035,
        metadata: &metadata::DurableStoreMetadata,
    ) -> Self {
        Self {
            manifest,
            root: Arc::new(root),
            frontier: metadata
                .revision_effect_frontiers
                .get(&manifest.base_revision)
                .cloned()
                .unwrap_or_default(),
            causal_root: metadata.causal_coverage_root,
            history: metadata.early_source687.clone(),
            base_metadata: if metadata.early_source687.is_none() {
                Some(Box::new(metadata.clone()))
            } else {
                None
            },
        }
    }

    pub(super) fn root(&self) -> &VerifiedMetadataRoot1035 {
        &self.root
    }
    pub(super) fn pin_root_h0010(&self) -> Arc<VerifiedMetadataRoot1035> {
        Arc::clone(&self.root)
    }

    pub(super) fn prior_root(
        &self,
        directory: &Path,
    ) -> Result<&VerifiedMetadataRoot1035, DurabilityError> {
        if self.manifest != read_current_manifest(directory)? || self.root.directory != directory {
            return Err(corrupt(
                "published metadata owner differs from current generation",
            ));
        }
        Ok(&self.root)
    }
    /// The coordinator owns this exact already-published generation and
    /// keeps it under a namespace/replay pin. Read/verify its files after
    /// releasing the writer mutex; do not enumerate newer manifests here.
    pub(super) fn pin_relative1320(
        &self,
        directory: &Path,
        generation: u64,
        base: kernel_types::RevisionId,
    ) -> Result<PublishedRelativeMetadata1320, DurabilityError> {
        if self.manifest.generation != generation
            || self.manifest.base_revision != base
            || self.root.directory != directory
            || self.root.generation != generation
            || self.root.checksum() != self.manifest.metadata_crc32c
        {
            return Err(corrupt(
                "published metadata owner differs from captured generation",
            ));
        }
        Ok(PublishedRelativeMetadata1320 {
            manifest: self.manifest,
            root: Arc::clone(&self.root),
            history: self.history.clone(),
        })
    }
    pub(super) fn causal_root1046(&self) -> Option<kernel_types::RevisionId> {
        self.causal_root
    }
    pub(super) fn frontier(&self) -> &BTreeSet<kernel_change::RevisionEffectId> {
        &self.frontier
    }
    pub(super) fn base_metadata(&self) -> Result<&metadata::DurableStoreMetadata, DurabilityError> {
        self.base_metadata
            .as_deref()
            .ok_or_else(|| corrupt("published metadata has no unarchived base"))
    }

    pub(super) fn validate_current(
        &self,
        directory: &Path,
        manifest: ManifestRecord,
        expected: Option<&crate::history_frames1034::HistoryFrames1034>,
    ) -> Result<(), DurabilityError> {
        if self.manifest != manifest
            || self.root.directory != directory
            || self.root.generation != manifest.generation
            || self.root.checksum() != manifest.metadata_crc32c
            || self.history.as_ref() != expected
            || read_raw_root1031(&metadata_path(directory, manifest.generation))? != self.root.bytes
        {
            return Err(corrupt(
                "published metadata owner differs from current generation",
            ));
        }
        Ok(())
    }
}

pub(super) fn read_published_metadata_owned1035(
    directory: &Path,
    manifest: ManifestRecord,
) -> Result<(metadata::DurableStoreMetadata, PublishedMetadata1035), DurabilityError> {
    let (metadata, root) = read_published_metadata_pages1031(directory, manifest)?;
    let owner = PublishedMetadata1035::from_read(manifest, root, &metadata);
    Ok((metadata, owner))
}

fn read_published_metadata_pages1031(
    directory: &Path,
    manifest: ManifestRecord,
) -> Result<(metadata::DurableStoreMetadata, VerifiedMetadataRoot1035), DurabilityError> {
    let bytes =
        read_raw_root1031(&metadata_path(directory, manifest.generation)).map_err(|error| {
            match error {
                DurabilityError::Io(ref io) if io.kind() == std::io::ErrorKind::NotFound => {
                    corrupt("published durable metadata file is missing")
                }
                _ => error,
            }
        })?;
    if crc32c(&bytes) != manifest.metadata_crc32c {
        return Err(corrupt("published durable metadata file checksum mismatch"));
    }
    let root = parse_root1031(bytes)?;
    let mut pages = MetadataPageReader1031 {
        directory,
        generation: manifest.generation,
        pages: &root.pages,
        index: 0,
        bytes: MetadataBuffer::new_in(MetadataAllocation),
        position: 0,
        failure: None,
    };
    let (decoded, drained) = {
        let mut reader = BufReader::with_capacity(64 * 1024, &mut pages);
        let mut expected = root.ordered_packs1033().into_iter();
        let decoded = metadata::decode_directory_reader1033(
            &mut reader,
            root.payload_len as u64,
            &mut |offset, image| observe_image_packs1033(offset, image, &mut expected),
        )
        .and_then(|metadata| {
            if expected.next().is_none() {
                Ok(metadata)
            } else {
                Err("unclaimed published metadata pack recipe")
            }
        });
        let drained = std::io::copy(&mut reader, &mut std::io::sink());
        (decoded, drained)
    };
    if let Some(error) = pages.failure {
        return Err(error);
    }
    drained?;
    if pages.index != root.pages.len() || pages.position != pages.bytes.len() {
        return Err(corrupt("durable metadata payload truncated"));
    }
    let decoded = decoded.map_err(corrupt)?;
    let identities = capture_page_identities1035(directory, manifest.generation, &root.pages)?;
    Ok((
        decoded,
        VerifiedMetadataRoot1035 {
            directory: directory.to_path_buf(),
            generation: manifest.generation,
            bytes: root.bytes,
            pages: identities,
        },
    ))
}

struct MetadataPageWriter1031<'a> {
    directory: &'a Path,
    generation: u64,
    reusable: BTreeMap<PageDescriptor1031, PathBuf>,
    prior_read: bool,
    reusable_packs: BTreeMap<PackKey1033, Vec<(PageDescriptor1031, PathBuf)>>,
    marks: Vec<Option<PackMark1033>>,
    #[cfg(test)]
    pack_stats: PackStats1033,
    pages: Vec<PageDescriptor1031>,
    buffer: MetadataBuffer,
    total: usize,
    failure: Option<DurabilityError>,
}

#[cfg(test)]
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
struct PackStats1033 {
    built: usize,
    reused: usize,
    built_bytes: usize,
    reused_bytes: usize,
    page_hash_bytes: usize,
    page_read_bytes: usize,
    page_written_bytes: usize,
    history_hash_bytes: usize,
    history_reused_bytes: usize,
    prior_read_reused_bytes: usize,
}

#[cfg(test)]
std::thread_local! {
    static LAST_PACK_STATS1033: std::cell::Cell<PackStats1033> = std::cell::Cell::new(PackStats1033::default());
}

impl MetadataPageWriter1031<'_> {
    fn write_page(&mut self, bytes: &[u8]) -> Result<(), DurabilityError> {
        if bytes.is_empty() {
            return Ok(());
        }
        let digest = Sha256::digest(bytes).into();
        io_work::metadata_page_hash(bytes.len());
        #[cfg(test)]
        {
            self.pack_stats.page_hash_bytes += bytes.len();
        }
        self.write_page_digest1034(bytes, digest)
    }

    fn write_page_digest1034(
        &mut self,
        bytes: &[u8],
        digest: [u8; 32],
    ) -> Result<(), DurabilityError> {
        if bytes.is_empty() {
            return Ok(());
        }
        if bytes.len() > PAGE_BYTES1031 || self.pages.len() == MAX_PAGES1031 {
            return Err(DurabilityError::PayloadTooLarge);
        }
        self.total = self
            .total
            .checked_add(bytes.len())
            .filter(|&n| n <= MAX_METADATA_LEN)
            .ok_or(DurabilityError::PayloadTooLarge)?;
        let descriptor = PageDescriptor1031 {
            len: bytes.len() as u32,
            digest,
        };
        let path = metadata_page_path1031(self.directory, self.generation, self.pages.len());
        if let Some(source) = self.reusable.get(&descriptor) {
            // Reuse is not a fallback. A broken predecessor must not be hidden
            // by silently replacing a page whose exact digest was already issued.
            if self.prior_read {
                let meta = fs::symlink_metadata(source)?;
                if !meta.is_file() || meta.len() != u64::from(descriptor.len) {
                    return Err(corrupt("reused metadata page length or type mismatch"));
                }
                #[cfg(test)]
                {
                    self.pack_stats.prior_read_reused_bytes += bytes.len();
                }
            } else {
                verify_reused_page1031(source, bytes)?;
                #[cfg(test)]
                {
                    self.pack_stats.page_read_bytes += bytes.len();
                }
            }
            io_work::metadata_link(source, &path, descriptor.len)?;
        } else {
            let mut file = OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(&path)?;
            io_work::write_all(&mut file, bytes)?;
            io_work::sync_all(&file)?;
            io_work::metadata_page_written();
            #[cfg(test)]
            {
                self.pack_stats.page_written_bytes += bytes.len();
            }
        }
        self.reusable.insert(descriptor, path);
        self.pages.push(descriptor);
        self.marks.push(None);
        Ok(())
    }

    fn flush(&mut self) -> Result<(), DurabilityError> {
        if self.buffer.is_empty() {
            return Ok(());
        }
        let mut bytes =
            std::mem::replace(&mut self.buffer, MetadataBuffer::new_in(MetadataAllocation));
        let result = self.write_page(&bytes);
        bytes.clear();
        self.buffer = bytes;
        result
    }

    fn append(&mut self, mut bytes: &[u8]) -> Result<(), DurabilityError> {
        while !bytes.is_empty() {
            let count = bytes.len().min(PAGE_BYTES1031 - self.buffer.len());
            self.buffer.extend_from_slice(&bytes[..count]);
            bytes = &bytes[count..];
            if self.buffer.len() == PAGE_BYTES1031 {
                self.flush()?;
            }
        }
        Ok(())
    }

    fn frame(&mut self, bytes: &[u8]) -> Result<(), DurabilityError> {
        self.flush()?;
        for page in bytes.chunks(PAGE_BYTES1031) {
            self.write_page(page)?;
        }
        Ok(())
    }

    fn native_pack1033(
        &mut self,
        pack: crate::PhysicalFrameView1095<'_>,
    ) -> Result<(usize, usize), DurabilityError> {
        self.flush()?;
        let (key, len, live) = pack_key1033(pack).map_err(corrupt)?;
        let start = self.pages.len();
        if let Some(recipe) = self.reusable_packs.get(&key) {
            // Committed native packs are immutable within the store-owner contract.
            // We check their namespace and lengths, but do not reread their payload.
            // Cold admission checks both page digests and the exact C188 recipe.
            if recipe.len() != len.div_ceil(PAGE_BYTES1031)
                || recipe
                    .iter()
                    .map(|(page, _)| page.len as usize)
                    .sum::<usize>()
                    != len
            {
                return Err(corrupt("reused native pack length mismatch"));
            }
            if self.pages.len() + recipe.len() > MAX_PAGES1031 {
                return Err(DurabilityError::PayloadTooLarge);
            }
            self.total = self
                .total
                .checked_add(len)
                .filter(|&n| n <= MAX_METADATA_LEN)
                .ok_or(DurabilityError::PayloadTooLarge)?;
            for (page, source) in recipe {
                let meta = fs::symlink_metadata(source)?;
                if !meta.is_file() || meta.len() != u64::from(page.len) {
                    return Err(corrupt("reused native pack page length or type mismatch"));
                }
                let path =
                    metadata_page_path1031(self.directory, self.generation, self.pages.len());
                io_work::metadata_link(source, &path, page.len)?;
                self.reusable.insert(*page, path);
                self.pages.push(*page);
                self.marks.push(None);
            }
            #[cfg(test)]
            {
                self.pack_stats.reused += 1;
                self.pack_stats.reused_bytes += len;
            }
        } else {
            for chunk in pack.iter() {
                self.append(
                    chunk
                        .map_err(|_| corrupt("invalid native frame commitment"))?
                        .bytes(),
                )?;
            }
            self.flush()?;
            #[cfg(test)]
            {
                self.pack_stats.built += 1;
                self.pack_stats.built_bytes += len;
            }
        }
        let count = u16::try_from(self.pages.len() - start)
            .map_err(|_| DurabilityError::PayloadTooLarge)?;
        if count == 0 {
            return Err(corrupt("empty native pack"));
        }
        self.marks[start] = Some(PackMark1033 { count, key });
        Ok((len, live))
    }

    fn native_image(
        &mut self,
        image: &crate::PhysicalImageBytes1032,
    ) -> Result<(), DurabilityError> {
        if let Some((header, chunks)) = image.native_frames() {
            self.flush()?;
            for page in header.chunks(PAGE_BYTES1031) {
                self.write_page(page)?;
            }
            let mut size = header.len();
            let mut mass = 0usize;
            for page in image
                .native_free1097()
                .ok_or_else(|| corrupt("missing native free owner"))?
                .iter()
            {
                let page = page.map_err(|_| corrupt("invalid native free page"))?;
                size = size
                    .checked_add(page.bytes().len())
                    .ok_or(DurabilityError::PayloadTooLarge)?;
                self.append(page.bytes())?;
            }
            self.flush()?;
            for pack in chunks.chunks(NATIVE_CHUNKS_PER_PACK1031) {
                let (len, live) = self.native_pack1033(pack)?;
                size = size
                    .checked_add(len)
                    .ok_or(DurabilityError::PayloadTooLarge)?;
                mass = mass
                    .checked_add(live)
                    .ok_or(DurabilityError::PayloadTooLarge)?;
            }
            if size != image.len() || Some(mass) != image.native_live1097() {
                return Err(corrupt("invalid native aggregate commitment"));
            }
            return Ok(());
        }
        let raw = image
            .contiguous()
            .map_err(|_| corrupt("invalid native image commitment"))?;
        if raw.starts_with(b"CFMDPHYS") {
            let admitted = crate::PhysicalImageBytes1032::parse_serialized(&raw)
                .map_err(|_| corrupt("invalid native physical page framing"))?;
            if admitted.native_frames().is_none() {
                return Err(corrupt("invalid native physical page framing"));
            }
            self.native_image(&admitted)
        } else {
            self.frame(&raw)
        }
    }
}

impl BinarySink for MetadataPageWriter1031<'_> {
    fn push(&mut self, byte: u8) {
        self.extend_from_slice(&[byte]);
    }
    fn extend_from_slice(&mut self, bytes: &[u8]) {
        if self.failure.is_none() {
            self.failure = self.append(bytes).err();
        }
    }
    fn immutable_frame1031(&mut self, bytes: &[u8]) {
        if self.failure.is_none() {
            self.failure = self.frame(bytes).err();
        }
    }
    fn historical_frame1034(&mut self, frame: &crate::history_frames1034::HistoryFrame1034) {
        if self.failure.is_some() {
            return;
        }
        self.failure = (|| {
            self.flush()?;
            #[cfg(test)]
            if !frame.digests_cached() {
                self.pack_stats.history_hash_bytes += frame.bytes().len();
            }
            for (page, digest) in frame
                .bytes()
                .chunks(PAGE_BYTES1031)
                .zip(frame.page_digests())
            {
                #[cfg(test)]
                if self.reusable.contains_key(&PageDescriptor1031 {
                    len: page.len() as u32,
                    digest: *digest,
                }) {
                    self.pack_stats.history_reused_bytes += page.len();
                }
                self.write_page_digest1034(page, *digest)?;
            }
            Ok(())
        })()
        .err();
    }
    fn physical_frame1031(&mut self, bytes: &[u8]) {
        if self.failure.is_none() {
            self.failure = self.frame(bytes).err();
        }
    }
    fn physical_image1032(
        &mut self,
        image: &crate::PhysicalImageBytes1032,
    ) -> Result<(), CodecError> {
        if self.failure.is_none() {
            self.failure = self.native_image(image).err();
        }
        Ok(())
    }
}

#[cfg(test)]
pub(super) fn write_metadata_file(
    path: &Path,
    metadata: &metadata::DurableStoreMetadata,
) -> Result<u32, DurabilityError> {
    Ok(write_metadata_root1035(path, metadata, None)?.checksum())
}

pub(super) fn write_metadata_root1035(
    path: &Path,
    metadata: &metadata::DurableStoreMetadata,
    prior_read: Option<&VerifiedMetadataRoot1035>,
) -> Result<VerifiedMetadataRoot1035, DurabilityError> {
    write_metadata_root_with_plan_h0009(path, Some(metadata), None, prior_read)
}

pub(super) fn write_metadata_root_with_plan_h0009(
    path: &Path,
    metadata: Option<&metadata::DurableStoreMetadata>,
    prepared: Option<&super::prepared_metadata_h0009::PreparedMetadataH0009>,
    prior_read: Option<&VerifiedMetadataRoot1035>,
) -> Result<VerifiedMetadataRoot1035, DurabilityError> {
    write_metadata_root_at_predecessor_h0010(path, metadata, prepared, prior_read, None)
}

pub(super) fn write_metadata_root_at_predecessor_h0010(
    path: &Path,
    metadata: Option<&metadata::DurableStoreMetadata>,
    prepared: Option<&super::prepared_metadata_h0009::PreparedMetadataH0009>,
    prior_read: Option<&VerifiedMetadataRoot1035>,
    pinned_predecessor: Option<u64>,
) -> Result<VerifiedMetadataRoot1035, DurabilityError> {
    let directory = path
        .parent()
        .ok_or_else(|| corrupt("metadata root has no directory"))?;
    let generation = path
        .file_name()
        .and_then(|n| n.to_str())
        .and_then(|n| parse_generation_name(n, "metadata-", ".cfdm"))
        .ok_or_else(|| corrupt("invalid metadata generation filename"))?;
    let mut reusable = BTreeMap::new();
    let mut reusable_packs = BTreeMap::new();
    let had_prior_read = prior_read.is_some();
    let previous = match pinned_predecessor {
        Some(generation) => Some(generation),
        None => highest_manifest_generation(directory)?,
    };
    if let Some(previous) = previous {
        if previous >= generation {
            return Err(corrupt("metadata publication is not a new generation"));
        }
        let manifest = read_manifest_generation(directory, previous)?;
        let root = parse_root1031(read_raw_root1031(&metadata_path(directory, previous))?)?;
        if crc32c(&root.bytes) != manifest.metadata_crc32c {
            return Err(corrupt("published durable metadata file checksum mismatch"));
        }
        if let Some(prior_read) = prior_read {
            if prior_read.directory != directory
                || prior_read.generation != previous
                || prior_read.bytes != root.bytes
            {
                return Err(corrupt("metadata root changed after rotation read"));
            }
            prior_read.validate_pages(&root)?;
        }
        for (key, range) in root.pack_ranges1033()? {
            reusable_packs.insert(
                key,
                range
                    .map(|i| {
                        (
                            root.pages[i],
                            metadata_page_path1031(directory, previous, i),
                        )
                    })
                    .collect(),
            );
        }
        for (i, descriptor) in root.pages.into_iter().enumerate() {
            reusable.insert(descriptor, metadata_page_path1031(directory, previous, i));
        }
    } else if had_prior_read {
        return Err(corrupt("metadata root disappeared after rotation read"));
    }
    let mut writer = MetadataPageWriter1031 {
        directory,
        generation,
        reusable,
        prior_read: had_prior_read,
        reusable_packs,
        marks: Vec::new(),
        #[cfg(test)]
        pack_stats: PackStats1033::default(),
        pages: Vec::new(),
        buffer: MetadataBuffer::with_capacity_in(PAGE_BYTES1031, MetadataAllocation),
        total: 0,
        failure: None,
    };
    let encoded = match (metadata, prepared) {
        (Some(metadata), None) => metadata::encode_into(&mut writer, metadata),
        (None, Some(prepared)) => prepared.emit_into(&mut writer),
        _ => {
            return Err(corrupt(
                "metadata writer requires exactly one encoding source",
            ));
        }
    };
    if let Some(error) = writer.failure {
        return Err(error);
    }
    encoded?;
    writer.flush()?;
    #[cfg(test)]
    LAST_PACK_STATS1033.set(writer.pack_stats);
    let mut root =
        Vec::with_capacity(METADATA_HEADER_LEN + writer.pages.len() * PAGE_DESCRIPTOR_LEN1031);
    root.extend_from_slice(&METADATA_MAGIC);
    root.extend_from_slice(&METADATA_FILE_TAG.to_le_bytes());
    root.extend_from_slice(&(writer.pages.len() as u16).to_le_bytes());
    root.extend_from_slice(&(writer.total as u64).to_le_bytes());
    let identities = capture_page_identities1035(directory, generation, &writer.pages)?;
    for (page, mark) in writer.pages.into_iter().zip(writer.marks) {
        root.extend_from_slice(&page.len.to_le_bytes());
        root.extend_from_slice(&page.digest);
        let mark = mark.unwrap_or(PackMark1033 {
            count: 0,
            key: [0; 32],
        });
        root.extend_from_slice(&mark.count.to_le_bytes());
        root.extend_from_slice(&mark.key);
    }
    let mut file = OpenOptions::new().create_new(true).write(true).open(path)?;
    io_work::write_all(&mut file, &root)?;
    io_work::sync_all(&file)?;
    Ok(VerifiedMetadataRoot1035 {
        directory: directory.to_path_buf(),
        generation,
        bytes: root,
        pages: identities,
    })
}

#[cfg(test)]
mod dirty_pack_tests1033 {
    use super::*;
    use crate::{
        DurablePhysicalCheckpointImage, DurablePhysicalRelationImage, PhysicalChunkFrame1032,
        PhysicalImageBytes1032,
    };
    use kernel_types::{RevisionId, SchemaRevisionId, SemanticId};

    fn temp_dir1033() -> PathBuf {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "cfmd-dirty-pack-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        path
    }

    fn chunk1033(seed: u8) -> Arc<PhysicalChunkFrame1032> {
        let mut bytes = vec![1];
        bytes.extend_from_slice(&32u64.to_le_bytes());
        for i in 0..32u64 {
            bytes.extend_from_slice(&i.to_le_bytes());
            bytes.extend_from_slice(&[0, 0, 1]);
        }
        bytes.extend_from_slice(&8192u64.to_le_bytes());
        bytes.extend_from_slice(&vec![seed; 8192]);
        Arc::new(
            PhysicalChunkFrame1032::new(cfmd_allocator::PhysicalAllocation::adopt(bytes)).unwrap(),
        )
    }

    fn image1033(chunks: Vec<Arc<PhysicalChunkFrame1032>>) -> PhysicalImageBytes1032 {
        let n = chunks.len() as u64;
        let mut header = b"CFMDPHYS".to_vec();
        header.extend_from_slice(&4u32.to_le_bytes());
        header.extend_from_slice(&[0; 40]);
        header.extend_from_slice(&0u64.to_le_bytes());
        header.extend_from_slice(&(32 * n).to_le_bytes());
        header.extend_from_slice(&(32 * n).to_le_bytes());
        header.extend_from_slice(&[0, 0, 1, 0, 0]);
        header.extend_from_slice(&0u64.to_le_bytes());
        header.extend_from_slice(&n.to_le_bytes());
        PhysicalImageBytes1032::admit_native_owner1097(
            cfmd_allocator::PhysicalAllocation::adopt(header),
            Default::default(),
            chunks.into_iter().collect::<crate::PhysicalFrames1095>(),
        )
        .unwrap()
    }

    fn manifest1033(generation: u64) -> ManifestRecord {
        ManifestRecord {
            generation,
            base_revision: RevisionId::new(generation),
            published_head: RevisionId::new(generation),
            wal_first_lsn: 1,
            published_tail_lsn: 0,
            checkpoint_crc32c: 0,
            metadata_crc32c: 0,
            prepared_capsule_crc32c: 0,
        }
    }

    fn write1033(
        directory: &Path,
        generation: u64,
        meta: &metadata::DurableStoreMetadata,
    ) -> ManifestRecord {
        let mut manifest = manifest1033(generation);
        manifest.metadata_crc32c =
            write_metadata_file(&metadata_path(directory, generation), meta).unwrap();
        fs::write(
            super::super::generation_layout::manifest_path(directory, generation),
            super::super::manifest::encode_manifest_test_frame(manifest, [0; 32]),
        )
        .unwrap();
        manifest
    }

    #[test]
    fn cont1034_history_frames_share_pages_and_reuse_checked_predecessor() {
        use crate::history_frames1034::{HistoryFrame1034, HistoryFrames1034};
        let dir = temp_dir1033();
        let mut bytes = vec![3; 2 * PAGE_BYTES1031 + 17];
        bytes[PAGE_BYTES1031..2 * PAGE_BYTES1031].fill(5);
        let first_frame = HistoryFrame1034::new(bytes);
        let history = HistoryFrames1034::new(vec![Arc::clone(&first_frame)]).unwrap();
        let mut meta = metadata::DurableStoreMetadata {
            next_revision_effect_id: 1,
            early_source687: Some(history.clone()),
            ..Default::default()
        };
        let first = write1033(&dir, 1, &meta);
        let first_stats = LAST_PACK_STATS1033.get();
        assert_eq!(first_stats.history_hash_bytes, first_frame.bytes().len());
        assert_eq!(first_stats.history_reused_bytes, 0);
        assert_eq!(read_published_metadata(&dir, first).unwrap(), meta);
        let (decoded, owner) = read_published_metadata_owned1035(&dir, first).unwrap();
        assert_eq!(decoded, meta);
        owner.validate_current(&dir, first, Some(&history)).unwrap();
        let second_frame = HistoryFrame1034::new(vec![9; PAGE_BYTES1031 + 3]);
        let successor =
            HistoryFrames1034::new(vec![Arc::clone(&first_frame), Arc::clone(&second_frame)])
                .unwrap();
        assert!(Arc::ptr_eq(&history.frames()[0], &successor.frames()[0]));
        meta.early_source687 = Some(successor.clone());
        meta.next_revision_effect_id = 2;
        let mut second = manifest1033(2);
        second.metadata_crc32c =
            write_metadata_root1035(&metadata_path(&dir, 2), &meta, Some(owner.root()))
                .unwrap()
                .checksum();
        let second_stats = LAST_PACK_STATS1033.get();
        fs::write(
            super::super::generation_layout::manifest_path(&dir, 2),
            super::super::manifest::encode_manifest_test_frame(second, [0; 32]),
        )
        .unwrap();
        assert_eq!(second_stats.history_hash_bytes, second_frame.bytes().len());
        assert_eq!(second_stats.history_reused_bytes, first_frame.bytes().len());
        assert_eq!(second_stats.page_read_bytes, 0);
        assert!(second_stats.prior_read_reused_bytes >= first_frame.bytes().len());
        let a = parse_root1031(read_raw_root1031(&metadata_path(&dir, 1)).unwrap()).unwrap();
        let b = parse_root1031(read_raw_root1031(&metadata_path(&dir, 2)).unwrap()).unwrap();
        for (page, digest) in first_frame
            .bytes()
            .chunks(PAGE_BYTES1031)
            .zip(first_frame.page_digests())
        {
            let descriptor = PageDescriptor1031 {
                len: page.len() as u32,
                digest: *digest,
            };
            let i = a.pages.iter().position(|p| *p == descriptor).unwrap();
            let j = b.pages.iter().position(|p| *p == descriptor).unwrap();
            let path_a = metadata_page_path1031(&dir, 1, i);
            let path_b = metadata_page_path1031(&dir, 2, j);
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                assert_eq!(
                    fs::metadata(&path_a).unwrap().ino(),
                    fs::metadata(&path_b).unwrap().ino()
                );
            }
            assert_eq!(fs::read(path_a).unwrap(), page);
            assert_eq!(fs::read(path_b).unwrap(), page);
        }
        let cold = read_published_metadata(&dir, second).unwrap();
        assert_eq!(cold, meta);
        assert!(!Arc::ptr_eq(
            &cold.early_source687.as_ref().unwrap().frames()[0],
            &first_frame
        ));
        assert!(matches!(
            write_metadata_root1035(&metadata_path(&dir, 3), &meta, Some(owner.root())),
            Err(DurabilityError::Corruption {
                reason: "metadata root changed after rotation read",
                ..
            })
        ));
        assert!(!metadata_path(&dir, 3).exists());
        let old_page = b
            .pages
            .iter()
            .position(|p| p.digest == first_frame.page_digests()[0])
            .unwrap();
        let path = metadata_page_path1031(&dir, 2, old_page);
        let mut damaged = fs::read(&path).unwrap();
        damaged[0] ^= 1;
        fs::write(path, damaged).unwrap();
        assert!(read_published_metadata_owned1035(&dir, second).is_err());
        assert!(read_published_metadata(&dir, second).is_err());
        println!(
            "CONT1034_HISTORY_PAGES first={first_stats:?} successor={second_stats:?} old_bytes={} new_bytes={}",
            first_frame.bytes().len(),
            second_frame.bytes().len()
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn parallel_history_h0009_prepared_metadata_pack_parity() {
        use super::super::prepared_metadata_h0009::PreparedMetadataH0009;
        use super::super::publication_io_h0009::PublicationIoScopeH0009;
        let ordinary = temp_dir1033();
        let planned = temp_dir1033();
        let mut frames = (0..130).map(|i| chunk1033(i as u8)).collect::<Vec<_>>();
        let mut meta = metadata::DurableStoreMetadata {
            next_revision_effect_id: 1,
            physical_checkpoint: Some(DurablePhysicalCheckpointImage {
                revision: RevisionId::new(1),
                schema_revision: SchemaRevisionId::new(1),
                relations: vec![DurablePhysicalRelationImage {
                    next_occurrence_slot: 0,
                    relation: SemanticId::new(2),
                    bytes: image1033(frames.clone()),
                }],
            }),
            ..Default::default()
        };
        let a = write1033(&ordinary, 1, &meta);
        let b = write1033(&planned, 1, &meta);
        let (_, a_owner) = read_published_metadata_owned1035(&ordinary, a).unwrap();
        let (_, b_owner) = read_published_metadata_owned1035(&planned, b).unwrap();
        frames[70] = chunk1033(222);
        let physical = meta.physical_checkpoint.as_mut().unwrap();
        physical.relations[0].bytes = image1033(frames);
        physical.relations.insert(
            0,
            DurablePhysicalRelationImage {
                next_occurrence_slot: 0,
                relation: SemanticId::new(1),
                bytes: vec![7; 1937].into(),
            },
        );
        let plan = PreparedMetadataH0009::test_prepare_codec1167(meta.clone()).unwrap();
        assert!(plan.verified_payload1167().is_err());
        let mut stream = Vec::new();
        plan.emit_into(&mut stream).unwrap();
        assert_eq!(stream, metadata::encode(&meta).unwrap());
        assert_eq!(plan.work().0, stream.len() as u64);
        assert!(plan.work().0 > 1_000_000 && plan.work().1 < 1024);
        let a2 = write_metadata_root1035(&metadata_path(&ordinary, 2), &meta, Some(a_owner.root()))
            .unwrap();
        let ordinary_stats = LAST_PACK_STATS1033.get();
        let scope = PublicationIoScopeH0009::start();
        let b2 = write_metadata_root_with_plan_h0009(
            &metadata_path(&planned, 2),
            None,
            Some(&plan),
            Some(b_owner.root()),
        )
        .unwrap();
        let work = scope.finish();
        let planned_stats = LAST_PACK_STATS1033.get();
        assert_eq!((ordinary_stats.built, ordinary_stats.reused), (1, 2));
        assert_eq!((planned_stats.built, planned_stats.reused), (1, 2));
        assert_eq!(a2.checksum(), b2.checksum());
        assert_eq!(
            fs::read(metadata_path(&ordinary, 2)).unwrap(),
            fs::read(metadata_path(&planned, 2)).unwrap()
        );
        let mut manifest = manifest1033(2);
        manifest.metadata_crc32c = b2.checksum();
        assert_eq!(read_published_metadata(&planned, manifest).unwrap(), meta);
        assert!(
            work.metadata_pages_linked > 0
                && work.metadata_bytes_linked > 0
                && work.metadata_pages_written > 0
        );
        assert_eq!(work.write_calls, work.write_successes);
        assert_eq!(work.sync_all_calls, work.sync_all_successes);
        println!("H0009_PLAN work={:?} io={work:?}", plan.work());
        fs::remove_dir_all(ordinary).unwrap();
        fs::remove_dir_all(planned).unwrap();
    }

    #[test]
    fn cont1033_dirty_multipage_packs_reuse_exact_bytes_at_shifted_offsets() {
        let dir = temp_dir1033();
        let mut frames = (0..130).map(|i| chunk1033(i as u8)).collect::<Vec<_>>();
        let mut meta = metadata::DurableStoreMetadata {
            next_revision_effect_id: 1,
            physical_checkpoint: Some(DurablePhysicalCheckpointImage {
                revision: RevisionId::new(1),
                schema_revision: SchemaRevisionId::new(1),
                relations: vec![DurablePhysicalRelationImage {
                    next_occurrence_slot: 0,
                    relation: SemanticId::new(2),
                    bytes: image1033(frames.clone()),
                }],
            }),
            ..Default::default()
        };
        let first = write1033(&dir, 1, &meta);
        let s1 = LAST_PACK_STATS1033.get();
        assert_eq!((s1.built, s1.reused), (3, 0));
        assert_eq!(read_published_metadata(&dir, first).unwrap(), meta);
        let a = parse_root1031(read_raw_root1031(&metadata_path(&dir, 1)).unwrap()).unwrap();
        let a_ranges = a.pack_ranges1033().unwrap();
        assert_eq!(a_ranges.len(), 3);
        assert_eq!(a_ranges.values().filter(|range| range.len() > 1).count(), 2);
        frames[70] = chunk1033(222);
        let image = image1033(frames.clone());
        let physical = meta.physical_checkpoint.as_mut().unwrap();
        physical.relations[0].bytes = image;
        physical.relations.insert(
            0,
            DurablePhysicalRelationImage {
                next_occurrence_slot: 0,
                relation: SemanticId::new(1),
                bytes: vec![7; 1937].into(),
            },
        );
        let second = write1033(&dir, 2, &meta);
        let s2 = LAST_PACK_STATS1033.get();
        assert_eq!((s2.built, s2.reused), (1, 2));
        assert_eq!(
            s2.built_bytes,
            frames[64..128].iter().map(|f| f.len()).sum::<usize>()
        );
        assert_eq!(s2.reused_bytes + s2.built_bytes, s1.built_bytes);
        assert_eq!(read_published_metadata(&dir, second).unwrap(), meta);
        let b = parse_root1031(read_raw_root1031(&metadata_path(&dir, 2)).unwrap()).unwrap();
        let b_ranges = b.pack_ranges1033().unwrap();
        let mut overlap = 0;
        for (key, old_range) in &a_ranges {
            if let Some(new_range) = b_ranges.get(key) {
                overlap += 1;
                assert_eq!(a.pages[old_range.clone()], b.pages[new_range.clone()]);
                for (i, j) in old_range.clone().zip(new_range.clone()) {
                    let old_path = metadata_page_path1031(&dir, 1, i);
                    let new_path = metadata_page_path1031(&dir, 2, j);
                    #[cfg(unix)]
                    {
                        use std::os::unix::fs::MetadataExt;
                        assert_eq!(
                            fs::metadata(&old_path).unwrap().ino(),
                            fs::metadata(&new_path).unwrap().ino()
                        );
                    }
                    assert_eq!(fs::read(old_path).unwrap(), fs::read(new_path).unwrap());
                }
            }
        }
        assert_eq!(overlap, 2);
        let old_offsets = a.ordered_packs1033();
        let new_offsets = b.ordered_packs1033();
        assert!(old_offsets[0].0 < new_offsets[0].0);
        assert_eq!(old_offsets[0].1, new_offsets[0].1);
        println!(
            "CONT1033_DIRTY_PACKS genesis={s1:?} sparse={s2:?} root1={} root2={}",
            a.bytes.len(),
            b.bytes.len()
        );

        let path = metadata_path(&dir, 2);
        let mut wrong = b.bytes.clone();
        let i = b_ranges[&new_offsets[0].1].start;
        wrong[METADATA_HEADER_LEN + i * PAGE_DESCRIPTOR_LEN1031 + 38] ^= 0x80;
        fs::write(&path, &wrong).unwrap();
        let mut altered = second;
        altered.metadata_crc32c = crc32c(&wrong);
        assert!(matches!(
            read_published_metadata(&dir, altered),
            Err(DurabilityError::Corruption {
                reason: "published metadata pack recipe differs from native chunks",
                ..
            })
        ));
        fs::write(&path, &b.bytes).unwrap();
        let mut wrong = b.bytes.clone();
        wrong[METADATA_HEADER_LEN + i * PAGE_DESCRIPTOR_LEN1031 + 36
            ..METADATA_HEADER_LEN + i * PAGE_DESCRIPTOR_LEN1031 + 38]
            .copy_from_slice(&u16::MAX.to_le_bytes());
        fs::write(&path, &wrong).unwrap();
        altered.metadata_crc32c = crc32c(&wrong);
        assert!(matches!(
            read_published_metadata(&dir, altered),
            Err(DurabilityError::Corruption {
                reason: "invalid metadata pack page range",
                ..
            })
        ));
        fs::write(&path, &b.bytes).unwrap();
        let page_path = metadata_page_path1031(&dir, 2, i);
        let payload = fs::read(&page_path).unwrap();
        let mut corrupt = payload.clone();
        corrupt[10] ^= 1;
        fs::write(&page_path, &corrupt).unwrap();
        assert!(matches!(
            read_published_metadata(&dir, second),
            Err(DurabilityError::Corruption {
                reason: "published durable metadata page digest mismatch",
                ..
            })
        ));
        fs::write(&page_path, &payload).unwrap();
        fs::remove_file(&page_path).unwrap();
        assert!(write_metadata_file(&metadata_path(&dir, 3), &meta).is_err());
        assert!(!metadata_path(&dir, 3).exists());
        let mut legacy = b.bytes;
        legacy[4..6].copy_from_slice(&2u16.to_le_bytes());
        fs::write(&path, legacy).unwrap();
        assert!(matches!(
            read_published_metadata(&dir, second),
            Err(DurabilityError::UnsupportedDurableFormat { version: 2, .. })
        ));
        fs::remove_dir_all(&dir).unwrap();
    }
}
