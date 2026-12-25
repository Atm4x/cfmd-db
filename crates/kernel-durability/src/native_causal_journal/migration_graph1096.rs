use super::{Extent1092, JournalBuffer, MAX_RECORD, corrupted, extent_digest1092, invalid};
use crate::binary_codec::{BinarySink, BinarySource, Cursor};
use crate::storage_encryption::{StorageAeadCodec, StorageEncryptionDomain};
use crate::wal_payload::{
    PrepareDecodeSource1094, PreparePayloadSink1093, TYPED_MIGRATION_FORMAT1096,
    decode_prepare_source1094, encode_prepare_body1093,
};
use crate::{
    DurableRevisionDescriptor, PhysicalChunkFrame1032, PhysicalImageBytes1032,
    runtime::{CodecError, DurabilityError},
};
use cfmd_allocator::{JournalAllocation, PhysicalAllocation};
use kernel_persistent::physical_page_directory121::{
    PhysicalDirectoryAnchor122, PhysicalDirectoryDiskError122, PhysicalDirectoryWriteStream1094,
    PhysicalPageDirectory121, PhysicalPayloadRootAnchor124, visit_authenticated_physical_pages1094,
};
use kernel_types::RevisionId;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    io::{self, Read, Seek, SeekFrom, Write},
    sync::{Arc, Weak},
};

const MAGIC: &[u8; 8] = b"CFMIGP08";
const HEADER: usize = 80;
const OBJECT: usize = crate::MIGRATION_RESIDUAL_OBJECT_BYTES1114;
const MAX_OBJECTS: usize = 1_000_000;
pub(super) const RESIDUAL_STORED_PACK_LIMIT1324: usize = 16 * 1024 * 1024;

#[derive(Clone, Copy)]
pub(super) struct ResidualNativeLimits1113 {
    fragments: usize,
    inspected_bytes: usize,
    pack_bytes: usize,
    node_records: usize,
    arena_reads: usize,
    predecessors: usize,
}
impl ResidualNativeLimits1113 {
    pub(super) const DEFAULT: Self = Self {
        fragments: crate::MIGRATION_RESIDUAL_FRAGMENT_LIMIT1114,
        inspected_bytes: crate::MIGRATION_RESIDUAL_INSPECTED_BYTES1114,
        pack_bytes: RESIDUAL_STORED_PACK_LIMIT1324,
        node_records: 65_536,
        arena_reads: 262_144,
        predecessors: 256,
    };
    fn charge_replace(&mut self, fragments: usize, bytes: usize) -> Result<(), CodecError> {
        self.fragments = self
            .fragments
            .checked_sub(fragments)
            .ok_or(CodecError::CollectionTooLarge)?;
        self.inspected_bytes = self
            .inspected_bytes
            .checked_sub(bytes)
            .ok_or(CodecError::CollectionTooLarge)?;
        Ok(())
    }
}

fn canonical_limit1093() -> usize {
    MAX_RECORD - 9 - CARRY_HEADER - StorageAeadCodec::sealed_len(0).expect("fixed AEAD overhead")
}

pub(super) type Ordinals = Vec<u64, JournalAllocation>;
type NodeIndex1094 = Vec<(u64, usize, usize), JournalAllocation>;

fn disk_error1094(error: PhysicalDirectoryDiskError122) -> DurabilityError {
    match error {
        PhysicalDirectoryDiskError122::CapacityExceeded => DurabilityError::PayloadTooLarge,
        _ => invalid("invalid authenticated migration page directory"),
    }
}

// Only encoder-side relocation metadata. Neither the old canonical payload
// nor an alternative tree of values is retained between attempts.
struct NodeSegment1094 {
    records: JournalBuffer,
    offsets: NodeIndex1094,
    previous: Option<Arc<Self>>,
}
impl NodeSegment1094 {
    fn node_bytes(&self, position: u64) -> Option<&[u8]> {
        let mut current = Some(self);
        while let Some(segment) = current {
            let n = segment
                .offsets
                .partition_point(|&(offset, _, _)| offset <= position);
            if let Some(&(offset, start, len)) = segment.offsets.get(n.wrapping_sub(1)) {
                let local = usize::try_from(position.checked_sub(offset)?).ok()?;
                if local < len {
                    return Some(&segment.records[start + local..start + len]);
                }
            }
            current = segment.previous.as_deref();
        }
        None
    }
}

pub(super) struct MigrationGraphRoot1096 {
    directory: PhysicalPageDirectory121,
    anchor: PhysicalPayloadRootAnchor124,
    descriptor: Arc<DurableRevisionDescriptor>,
    payload_len: usize,
    metadata_len: usize,
    end: u64,
    nodes: Arc<NodeSegment1094>,
    predecessors: Ordinals,
}

pub struct MigrationExtentReuse1093 {
    pub(super) owner: Weak<()>,
    pub(super) generation: u64,
    candidate: MigrationGraphRoot1096,
    pack: u64,
}

fn seek_position(current: u64, end: u64, pos: SeekFrom) -> io::Result<u64> {
    let next = match pos {
        SeekFrom::Start(n) => Some(n),
        SeekFrom::Current(n) => current.checked_add_signed(n),
        SeekFrom::End(n) => end.checked_add_signed(n),
    }
    .filter(|n| *n <= end);
    next.ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "migration arena seek"))
}

struct WriteArena1094 {
    base: u64,
    pos: u64,
    bytes: JournalBuffer,
    nodes: NodeSegment1094,
    oversized: bool,
    limits: Option<ResidualNativeLimits1113>,
}
impl WriteArena1094 {
    fn new(
        prior: Option<&MigrationExtentReuse1093>,
        limits: Option<ResidualNativeLimits1113>,
    ) -> Self {
        let base = prior.map_or(0, |p| p.candidate.end);
        let mut bytes = JournalBuffer::with_capacity_in(HEADER, JournalAllocation);
        bytes.resize(HEADER, 0);
        Self {
            base,
            pos: base,
            bytes,
            oversized: false,
            limits,
            nodes: NodeSegment1094 {
                records: JournalBuffer::new_in(JournalAllocation),
                offsets: NodeIndex1094::new_in(JournalAllocation),
                previous: prior.map(|p| Arc::clone(&p.candidate.nodes)),
            },
        }
    }
    fn end(&self) -> u64 {
        self.base + (self.bytes.len() - HEADER) as u64
    }
}
impl Seek for WriteArena1094 {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.pos = seek_position(self.pos, self.end(), pos)?;
        Ok(self.pos)
    }
}
impl Read for WriteArena1094 {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if let Some(limits) = &mut self.limits {
            let Some(remaining) = limits.arena_reads.checked_sub(1) else {
                self.oversized = true;
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "residual directory read budget exceeded",
                ));
            };
            limits.arena_reads = remaining;
        }
        let bytes = if self.pos >= self.base {
            self.bytes.get(HEADER + (self.pos - self.base) as usize..)
        } else {
            self.nodes.node_bytes(self.pos)
        };
        let bytes = bytes.ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "missing migration directory node",
            )
        })?;
        let len = out.len().min(bytes.len());
        out[..len].copy_from_slice(&bytes[..len]);
        self.pos += len as u64;
        Ok(len)
    }
}
impl Write for WriteArena1094 {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let capacity = self
            .limits
            .map_or(MAX_RECORD, |l| l.pack_bytes)
            .min(MAX_RECORD)
            .saturating_sub(StorageAeadCodec::sealed_len(0).expect("fixed AEAD overhead"));
        if bytes.len() > capacity.saturating_sub(self.bytes.len()) {
            self.oversized = true;
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "migration arena capacity exceeded",
            ));
        }
        if self.pos != self.end() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "migration arena append exceeds capacity",
            ));
        }
        self.bytes.extend_from_slice(bytes);
        self.pos += bytes.len() as u64;
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
impl PhysicalDirectoryWriteStream1094 for WriteArena1094 {
    fn remember_directory_node1094(
        &mut self,
        offset: u64,
        record: &[u8],
    ) -> Result<(), PhysicalDirectoryDiskError122> {
        if self
            .limits
            .is_some_and(|limits| self.nodes.offsets.len() >= limits.node_records)
        {
            self.oversized = true;
            return Err(PhysicalDirectoryDiskError122::CapacityExceeded);
        }
        if self.nodes.offsets.last().is_some_and(|x| x.0 >= offset) {
            return Err(PhysicalDirectoryDiskError122::InvalidAnchor);
        }
        let start = self.nodes.records.len();
        self.nodes.records.extend_from_slice(record);
        self.nodes.offsets.push((offset, start, record.len()));
        Ok(())
    }
}
// The only migration graph consists of typed metadata, physical relation
// metadata/chunks and stable source occurrence pages. The metadata codec
// contains relation IDs, ownership order, lengths and the exact program.
// Owner indices are local to that canonical sorted relation/witness list.
const METADATA: u8 = 1;
const PHYSICAL_HEADER: u8 = 2;
const PHYSICAL_CHUNK: u8 = 3;
const PHYSICAL_OPAQUE: u8 = 4;
const ROWLOCAL_PREIMAGE: u8 = 5;
const PHYSICAL_FREE: u8 = 6;
const OWNER_BITS: u32 = 20;
const PART_BITS: u32 = 12;
const OWNER_SHIFT: u32 = 64 - OWNER_BITS;
const PART_MASK: u64 = (1 << PART_BITS) - 1;
const PAGE_MASK: u64 = (1 << (OWNER_SHIFT - PART_BITS)) - 1;
const CARRY_HEADER: usize = 8 + 32 + 4;
const CARRY_PAGE_HEADER: usize = 1 + 8 + 4;
type PageKey1096 = (u8, u64);
type PageKeys1096 = Vec<PageKey1096, JournalAllocation>;

fn key1096(kind: u8, owner: usize, page: usize, part: usize) -> Result<PageKey1096, CodecError> {
    let (owner, page, part) = (owner as u64, page as u64, part as u64);
    if owner >= 1 << OWNER_BITS || page > PAGE_MASK || part > PART_MASK {
        return Err(CodecError::CollectionTooLarge);
    }
    Ok((kind, (owner << OWNER_SHIFT) | (page << PART_BITS) | part))
}
fn owner1096(index: u64) -> u64 {
    index >> OWNER_SHIFT
}
fn page1096(index: u64) -> u64 {
    (index >> PART_BITS) & PAGE_MASK
}
fn part1096(index: u64) -> u64 {
    index & PART_MASK
}
fn typed_payload_fits1096(total: usize, count: usize) -> bool {
    count != 0
        && count <= MAX_OBJECTS
        && count
            .checked_mul(CARRY_PAGE_HEADER)
            .and_then(|n| n.checked_add(total))
            .is_some_and(|n| n <= canonical_limit1093())
}
pub(super) fn graph_checksum1096(target: RevisionId, root: [u8; 32]) -> u32 {
    let mut bytes = [0u8; 48];
    bytes[..8].copy_from_slice(MAGIC);
    bytes[8..16].copy_from_slice(&target.raw().to_le_bytes());
    bytes[16..].copy_from_slice(&root);
    crate::binary_codec::crc32c(&bytes)
}

enum TypedPageData1096 {
    Metadata {
        start: usize,
        end: usize,
    },
    Owned {
        start: usize,
        end: usize,
    },
    Native {
        frame: Arc<PhysicalChunkFrame1032>,
        start: usize,
        end: usize,
    },
}
struct TypedPage1096 {
    key: PageKey1096,
    data: TypedPageData1096,
    digest: [u8; 32],
}
impl TypedPage1096 {
    fn bytes<'a>(&'a self, graph: &'a TypedGraph1096<'_>) -> &'a [u8] {
        match &self.data {
            TypedPageData1096::Metadata { start, end } => &graph.metadata[*start..*end],
            TypedPageData1096::Owned { start, end } => &graph.owned[*start..*end],
            TypedPageData1096::Native { frame, start, end } => &frame.bytes()[*start..*end],
        }
    }
}

struct TypedGraph1096<'a> {
    prior: Option<&'a MigrationGraphRoot1096>,
    metadata: JournalBuffer,
    owned: JournalBuffer,
    pages: Vec<TypedPage1096, JournalAllocation>,
    removed: PageKeys1096,
    total: usize,
    count: usize,
    oversized: bool,
    limits: Option<ResidualNativeLimits1113>,
}
impl<'a> TypedGraph1096<'a> {
    fn new(
        prior: Option<&'a MigrationGraphRoot1096>,
        limits: Option<ResidualNativeLimits1113>,
    ) -> Self {
        Self {
            prior,
            metadata: JournalBuffer::new_in(JournalAllocation),
            owned: JournalBuffer::new_in(JournalAllocation),
            pages: Vec::new_in(JournalAllocation),
            removed: PageKeys1096::new_in(JournalAllocation),
            total: prior.map_or(0, |p| p.payload_len),
            count: prior.map_or(0, |p| p.directory.page_count1095()),
            oversized: false,
            limits,
        }
    }
    fn prior_digest(&self, key: PageKey1096) -> Option<[u8; 32]> {
        self.prior.and_then(|p| p.directory.digest_at(key.0, key.1))
    }
    fn begin_replace(
        &mut self,
        kind: u8,
        owner: usize,
        page: usize,
        old_len: usize,
        new_len: usize,
    ) -> Result<(), CodecError> {
        if new_len > canonical_limit1093() {
            return Err(CodecError::CollectionTooLarge);
        }
        let old = old_len.div_ceil(OBJECT);
        let new = new_len.div_ceil(OBJECT);
        if old.max(new) > (PART_MASK as usize) + 1 {
            return Err(CodecError::CollectionTooLarge);
        }
        if let Some(limits) = &mut self.limits {
            limits.charge_replace(
                old.max(new),
                old_len
                    .checked_add(new_len)
                    .ok_or(CodecError::LengthOverflow)?,
            )?;
        }
        self.total = self
            .total
            .checked_sub(old_len)
            .and_then(|v| v.checked_add(new_len))
            .ok_or(CodecError::LengthOverflow)?;
        self.count = self
            .count
            .checked_sub(old)
            .and_then(|v| v.checked_add(new))
            .ok_or(CodecError::LengthOverflow)?;
        for part in new..old {
            let key = key1096(kind, owner, page, part)?;
            if self.prior_digest(key).is_none() {
                return Err(CodecError::LengthOverflow);
            }
            self.removed.push(key);
        }
        Ok(())
    }
    fn changed_part(
        &self,
        key: PageKey1096,
        part: usize,
        old_len: usize,
        len: usize,
        digest: [u8; 32],
    ) -> Result<bool, CodecError> {
        let old_part_len = old_len.saturating_sub(part * OBJECT).min(OBJECT);
        match self.prior_digest(key) {
            Some(old) if old_part_len != 0 => Ok(old_part_len != len || old != digest),
            None if old_part_len == 0 => Ok(true),
            _ => Err(CodecError::LengthOverflow),
        }
    }
    fn replace_owned(
        &mut self,
        kind: u8,
        owner: usize,
        page: usize,
        old_len: usize,
        bytes: &[u8],
    ) -> Result<(), CodecError> {
        self.begin_replace(kind, owner, page, old_len, bytes.len())?;
        for (part, bytes) in bytes.chunks(OBJECT).enumerate() {
            let key = key1096(kind, owner, page, part)?;
            let digest = Sha256::digest(bytes).into();
            if !self.changed_part(key, part, old_len, bytes.len(), digest)? {
                continue;
            }
            let start = self.owned.len();
            if bytes.len() > canonical_limit1093().saturating_sub(start) {
                return Err(CodecError::CollectionTooLarge);
            }
            self.owned.extend_from_slice(bytes);
            self.pages.push(TypedPage1096 {
                key,
                data: TypedPageData1096::Owned {
                    start,
                    end: self.owned.len(),
                },
                digest,
            });
        }
        Ok(())
    }
    fn replace_native(
        &mut self,
        owner: usize,
        page: usize,
        old_len: usize,
        frame: Option<&Arc<PhysicalChunkFrame1032>>,
    ) -> Result<(), CodecError> {
        self.begin_replace(
            PHYSICAL_CHUNK,
            owner,
            page,
            old_len,
            frame.map_or(0, |f| f.len()),
        )?;
        let Some(frame) = frame else {
            return Ok(());
        };
        for (part, bytes) in frame.bytes().chunks(OBJECT).enumerate() {
            let key = key1096(PHYSICAL_CHUNK, owner, page, part)?;
            let digest = if frame.len() <= OBJECT {
                frame.digest1033()
            } else {
                Sha256::digest(bytes).into()
            };
            if !self.changed_part(key, part, old_len, bytes.len(), digest)? {
                continue;
            }
            let start = part * OBJECT;
            self.pages.push(TypedPage1096 {
                key,
                data: TypedPageData1096::Native {
                    frame: Arc::clone(frame),
                    start,
                    end: start + bytes.len(),
                },
                digest,
            });
        }
        Ok(())
    }
    fn replace_physical(
        &mut self,
        owner: usize,
        old: Option<&PhysicalImageBytes1032>,
        new: Option<&PhysicalImageBytes1032>,
    ) -> Result<(), CodecError> {
        if matches!((old,new),(Some(old),Some(new)) if old.shares_exact_native_owner1565(new)) {
            return Ok(());
        }

        // Raw native input is normalized by independent admission. Live
        // native owners already carry the exact certified page directory.
        let old_admitted = old
            .filter(|i| i.native_frames().is_none() && i.starts_with(b"CFMDPHYS"))
            .map(|i| {
                PhysicalImageBytes1032::parse_serialized(&i.contiguous()?)
                    .map_err(|_| CodecError::LengthOverflow)
            })
            .transpose()?;
        let new_admitted = new
            .filter(|i| i.native_frames().is_none() && i.starts_with(b"CFMDPHYS"))
            .map(|i| {
                PhysicalImageBytes1032::parse_serialized(&i.contiguous()?)
                    .map_err(|_| CodecError::LengthOverflow)
            })
            .transpose()?;
        let old = old_admitted.as_ref().or(old);
        let new = new_admitted.as_ref().or(new);
        let a = old.and_then(|i| i.native_frames());
        let b = new.and_then(|i| i.native_frames());
        match (a, b) {
            (Some((old_header, old_frames)), Some((header, frames))) => {
                if old_header != header {
                    self.replace_owned(PHYSICAL_HEADER, owner, 0, old_header.len(), header)?;
                }
                let old_dir = old.unwrap().native_directory1095().unwrap();
                let dir = new.unwrap().native_directory1095().unwrap();
                let invalid = || CodecError::LengthOverflow;
                let mut size = old
                    .unwrap()
                    .len()
                    .checked_sub(old_header.len())
                    .and_then(|n| n.checked_add(header.len()))
                    .ok_or_else(invalid)?;
                let mut live = old.unwrap().native_live1097().ok_or_else(invalid)?;
                let old_free = old.unwrap().native_free1097().ok_or_else(invalid)?;
                let free = new.unwrap().native_free1097().ok_or_else(invalid)?;
                old_dir.try_visit_changed_leaves1096(dir, |kind, index, before, after| {
                    let i = usize::try_from(index).map_err(|_| CodecError::LengthOverflow)?;
                    if kind == 0 {
                        return if index == 0 { Ok(()) } else { Err(invalid()) };
                    }
                    if kind == 1 {
                        let a = (i < old_free.len()).then(|| old_free.get(i)).transpose()?;
                        let b = (i < free.len()).then(|| free.get(i)).transpose()?;
                        if a.is_some() != before.is_some() || b.is_some() != after.is_some() {
                            return Err(invalid());
                        }
                        let a = a.as_ref().map_or(&[][..], |p| p.bytes());
                        let b = b.as_ref().map_or(&[][..], |p| p.bytes());
                        size = size
                            .checked_sub(a.len())
                            .and_then(|n| n.checked_add(b.len()))
                            .ok_or_else(invalid)?;
                        return self.replace_owned(PHYSICAL_FREE, owner, i, a.len(), b);
                    }
                    if kind != 2 {
                        return Err(invalid());
                    }
                    let old_frame = (i < old_frames.len())
                        .then(|| old_frames.get(i))
                        .transpose()?;
                    let frame = (i < frames.len()).then(|| frames.get(i)).transpose()?;
                    if old_frame.map(|f| f.digest1033()) != before
                        || frame.map(|f| f.digest1033()) != after
                    {
                        return Err(invalid());
                    }
                    size = size
                        .checked_sub(old_frame.map_or(0, |f| f.len()))
                        .and_then(|n| n.checked_add(frame.map_or(0, |f| f.len())))
                        .ok_or_else(invalid)?;
                    live = live
                        .checked_sub(old_frame.map_or(0, |f| f.live1097()))
                        .and_then(|n| n.checked_add(frame.map_or(0, |f| f.live1097())))
                        .ok_or_else(invalid)?;
                    self.replace_native(owner, i, old_frame.map_or(0, |f| f.len()), frame)
                })?;
                if size != new.unwrap().len() || Some(live) != new.unwrap().native_live1097() {
                    return Err(invalid());
                }
            }
            (Some((header, frames)), None) => {
                self.replace_owned(PHYSICAL_HEADER, owner, 0, header.len(), &[])?;
                for (i, page) in old
                    .unwrap()
                    .native_free1097()
                    .ok_or(CodecError::LengthOverflow)?
                    .iter()
                    .enumerate()
                {
                    self.replace_owned(PHYSICAL_FREE, owner, i, page?.bytes().len(), &[])?;
                }
                for (i, frame) in frames.iter().enumerate() {
                    self.replace_native(owner, i, frame?.len(), None)?;
                }
                if let Some(new) = new {
                    self.replace_owned(PHYSICAL_OPAQUE, owner, 0, 0, &new.contiguous()?)?;
                }
            }
            (None, Some((header, frames))) => {
                if let Some(old) = old {
                    self.replace_owned(PHYSICAL_OPAQUE, owner, 0, old.len(), &[])?;
                }
                self.replace_owned(PHYSICAL_HEADER, owner, 0, 0, header)?;
                let mut size = header.len();
                let mut live = 0usize;
                for (i, page) in new
                    .unwrap()
                    .native_free1097()
                    .ok_or(CodecError::LengthOverflow)?
                    .iter()
                    .enumerate()
                {
                    let page = page?;
                    size = size
                        .checked_add(page.bytes().len())
                        .ok_or(CodecError::LengthOverflow)?;
                    self.replace_owned(PHYSICAL_FREE, owner, i, 0, page.bytes())?;
                }
                for (i, frame) in frames.iter().enumerate() {
                    let frame = frame?;
                    size = size
                        .checked_add(frame.len())
                        .ok_or(CodecError::LengthOverflow)?;
                    live = live
                        .checked_add(frame.live1097())
                        .ok_or(CodecError::LengthOverflow)?;
                    self.replace_native(owner, i, 0, Some(frame))?;
                }
                if size != new.unwrap().len() || Some(live) != new.unwrap().native_live1097() {
                    return Err(CodecError::LengthOverflow);
                }
            }
            (None, None) => {
                let len = old.map_or(0, |i| i.len());
                if old != new {
                    self.replace_owned(
                        PHYSICAL_OPAQUE,
                        owner,
                        0,
                        len,
                        new.map(|i| i.contiguous())
                            .transpose()?
                            .as_deref()
                            .unwrap_or(&[]),
                    )?;
                }
            }
        }
        Ok(())
    }
    fn replace_preimages(
        &mut self,
        owner: usize,
        old: Option<&crate::RowLocalPreimages1095>,
        new: Option<&crate::RowLocalPreimages1095>,
    ) -> Result<(), CodecError> {
        let mut after = JournalBuffer::new_in(JournalAllocation);
        let mut replace = |page,
                           old: Option<
            &[(kernel_types::StableRowHandle, Vec<kernel_model::Value>)],
        >,
                           new: Option<
            &[(kernel_types::StableRowHandle, Vec<kernel_model::Value>)],
        >| {
            let maximum = self
                .limits
                .map_or(usize::MAX, |limits| limits.inspected_bytes);
            let before = measure_preimage_page1369(old, maximum)?;
            let wanted = measure_preimage_page1369(
                new,
                maximum
                    .checked_sub(before)
                    .ok_or(CodecError::CollectionTooLarge)?,
            )?;
            let fragments = before.div_ceil(OBJECT).max(wanted.div_ceil(OBJECT));
            if wanted > canonical_limit1093()
                || fragments > (PART_MASK as usize) + 1
                || self
                    .limits
                    .is_some_and(|limits| fragments > limits.fragments)
            {
                return Err(CodecError::CollectionTooLarge);
            }
            after.clear();
            after
                .try_reserve_exact(wanted)
                .map_err(|_| CodecError::CollectionTooLarge)?;
            encode_preimage_page1369(&mut after, new)?;
            if after.len() != wanted {
                return Err(CodecError::LengthOverflow);
            }
            self.replace_owned(ROWLOCAL_PREIMAGE, owner, page, before, &after)
        };
        match (old, new) {
            (Some(old), Some(new)) => old.visit_exact_page_changes1096(new, &mut replace),
            (Some(old), None) => old
                .pages()
                .try_for_each(|entries| replace(entries[0].0.slot / 32, Some(entries), None)),
            (None, Some(new)) => new
                .pages()
                .try_for_each(|entries| replace(entries[0].0.slot / 32, None, Some(entries))),
            (None, None) => Ok(()),
        }
    }
    fn finish(&mut self) -> Result<(), DurabilityError> {
        if self.oversized || self.metadata.is_empty() {
            return Err(DurabilityError::PayloadTooLarge);
        }
        let old_len = self.prior.map_or(0, |p| p.metadata_len);
        self.begin_replace(METADATA, 0, 0, old_len, self.metadata.len())
            .map_err(|_| DurabilityError::PayloadTooLarge)?;
        for part in 0..self.metadata.len().div_ceil(OBJECT) {
            let start = part * OBJECT;
            let end = (start + OBJECT).min(self.metadata.len());
            let key = key1096(METADATA, 0, 0, part)?;
            let digest = Sha256::digest(&self.metadata[start..end]).into();
            if self.changed_part(key, part, old_len, end - start, digest)? {
                self.pages.push(TypedPage1096 {
                    key,
                    data: TypedPageData1096::Metadata { start, end },
                    digest,
                });
            }
        }
        if !typed_payload_fits1096(self.total, self.count) {
            return Err(DurabilityError::PayloadTooLarge);
        }
        self.pages.sort_unstable_by_key(|p| p.key);
        self.removed.sort_unstable();
        if self.pages.windows(2).any(|p| p[0].key >= p[1].key)
            || self.removed.windows(2).any(|p| p[0] >= p[1])
        {
            return Err(invalid("duplicate typed migration page edit"));
        }
        Ok(())
    }
    fn page(&self, kind: u8, index: u64) -> Option<&[u8]> {
        let i = self
            .pages
            .binary_search_by_key(&(kind, index), |p| p.key)
            .ok()?;
        Some(self.pages[i].bytes(self))
    }
    fn logical_directory(&self) -> Result<PhysicalPageDirectory121, DurabilityError> {
        if self.prior.is_some() || self.pages.len() != self.count {
            return Err(invalid("not a full typed migration graph"));
        }
        let mut entries = Vec::with_capacity_in(self.pages.len(), JournalAllocation);
        entries.extend(self.pages.iter().map(|p| (p.key.0, p.key.1, p.digest)));
        PhysicalPageDirectory121::from_sorted_pages1073(&entries)
            .ok_or(invalid("invalid typed migration directory"))
    }
}
struct BoundedPreimageSize1369 {
    used: usize,
    limit: usize,
    full: bool,
}
impl BinarySink for BoundedPreimageSize1369 {
    fn push(&mut self, byte: u8) {
        self.extend_from_slice(&[byte]);
    }
    fn extend_from_slice(&mut self, bytes: &[u8]) {
        if !self.full {
            if let Some(next) = self
                .used
                .checked_add(bytes.len())
                .filter(|n| *n <= self.limit)
            {
                self.used = next;
            } else {
                self.full = true;
            }
        }
    }
    fn check_budget1369(&self) -> Result<(), CodecError> {
        if self.full {
            Err(CodecError::CollectionTooLarge)
        } else {
            Ok(())
        }
    }
}
fn measure_preimage_page1369(
    entries: Option<&[(kernel_types::StableRowHandle, Vec<kernel_model::Value>)]>,
    limit: usize,
) -> Result<usize, CodecError> {
    let mut counter = BoundedPreimageSize1369 {
        used: 0,
        limit,
        full: false,
    };
    encode_preimage_page1369(&mut counter, entries)?;
    Ok(counter.used)
}
fn encode_preimage_page1369(
    raw: &mut impl BinarySink,
    entries: Option<&[(kernel_types::StableRowHandle, Vec<kernel_model::Value>)]>,
) -> Result<(), CodecError> {
    if let Some(entries) = entries {
        crate::binary_codec::push_len(raw, entries.len())?;
        for (handle, row) in entries {
            crate::binary_codec::push_u64(
                raw,
                u64::try_from(handle.slot).map_err(|_| CodecError::LengthOverflow)?,
            );
            crate::binary_codec::push_u64(raw, handle.generation);
            crate::binary_codec::push_len(raw, row.len())?;
            raw.check_budget1369()?;
            for value in row {
                crate::binary_codec::encode_value(raw, value, 0)?;
            }
        }
    }
    raw.check_budget1369()
}
impl BinarySink for TypedGraph1096<'_> {
    fn check_budget1369(&self) -> Result<(), CodecError> {
        if self.oversized {
            Err(CodecError::CollectionTooLarge)
        } else {
            Ok(())
        }
    }
    fn remaining_bytes1374(&self) -> Option<usize> {
        self.limits.map(|limits| {
            if self.oversized {
                0
            } else {
                limits
                    .inspected_bytes
                    .min(canonical_limit1093())
                    .saturating_sub(self.metadata.len())
            }
        })
    }
    fn push(&mut self, byte: u8) {
        self.extend_from_slice(&[byte]);
    }
    fn extend_from_slice(&mut self, bytes: &[u8]) {
        let limit = self
            .limits
            .map_or(canonical_limit1093(), |l| l.inspected_bytes)
            .min(canonical_limit1093());
        if self.oversized || bytes.len() > limit.saturating_sub(self.metadata.len()) {
            self.oversized = true;
        } else {
            self.metadata.extend_from_slice(bytes);
        }
    }
}
impl PreparePayloadSink1093 for TypedGraph1096<'_> {
    fn format_tag1096(&self) -> u16 {
        TYPED_MIGRATION_FORMAT1096
    }
    fn payload_digest1093(&mut self) -> [u8; 32] {
        Sha256::digest(&self.metadata).into()
    }
    fn physical_relation1096(
        &mut self,
        owner: usize,
        image: &PhysicalImageBytes1032,
    ) -> Result<(), CodecError> {
        let old = self
            .prior
            .and_then(|p| p.descriptor.physical_transition.as_ref())
            .and_then(|i| i.relations.get(owner))
            .map(|r| &r.bytes);
        self.replace_physical(owner, old, Some(image))
    }
    fn preimages1096(
        &mut self,
        owner: usize,
        preimages: &crate::RowLocalPreimages1095,
    ) -> Result<(), CodecError> {
        let old = self
            .prior
            .and_then(|p| p.descriptor.physical_transition.as_ref())
            .and_then(|i| i.row_local_preimages718.get(owner))
            .map(|r| &r.old_occurrences);
        self.replace_preimages(owner, old, Some(preimages))
    }
}
// Independently decode the small typed metadata before durable publication.
// The already-admitted immutable native owners are pinned, not decoded again.
struct LiveMetadataSource1096<'a> {
    metadata: Cursor<'a>,
    descriptor: &'a DurableRevisionDescriptor,
}
impl BinarySource for LiveMetadataSource1096<'_> {
    fn read_exact_into(&mut self, out: &mut [u8]) -> Result<(), &'static str> {
        self.metadata.read_exact_into(out)
    }
    fn remaining(&self) -> u64 {
        self.metadata.remaining()
    }
}
impl PrepareDecodeSource1094 for LiveMetadataSource1096<'_> {
    fn format_tag1096(&self) -> u16 {
        TYPED_MIGRATION_FORMAT1096
    }
    fn prefix_digest1094(&self) -> [u8; 32] {
        Sha256::digest(self.metadata.consumed1094()).into()
    }
    fn pinned_physical_relations1579(
        &self,
    ) -> Option<Arc<Vec<crate::DurablePhysicalRelationImage>>> {
        self.descriptor
            .physical_transition
            .as_ref()
            .map(|image| Arc::clone(&image.relations))
    }
    fn physical_relation1096(
        &mut self,
        _owner: usize,
        _len: usize,
    ) -> Result<PhysicalImageBytes1032, &'static str> {
        Err("live metadata cannot materialize an unbound physical owner")
    }
    fn pinned_row_local_roster1601(&self) -> Option<crate::DurableRowLocalRoster1601> {
        self.descriptor
            .physical_transition
            .as_ref()
            .map(|image| image.row_local_preimages718.clone())
    }
    fn preimages1096(
        &mut self,
        _owner: usize,
        _count: usize,
    ) -> Result<crate::RowLocalPreimages1095, &'static str> {
        Err("live metadata cannot materialize an unbound RowLocal owner")
    }
}
fn build_graph1096<'a>(
    descriptor: &DurableRevisionDescriptor,
    prior: Option<&'a MigrationGraphRoot1096>,
) -> Result<TypedGraph1096<'a>, DurabilityError> {
    build_graph_with_limits1113(descriptor, prior, None)
}
fn build_graph_with_limits1113<'a>(
    descriptor: &DurableRevisionDescriptor,
    prior: Option<&'a MigrationGraphRoot1096>,
    limits: Option<ResidualNativeLimits1113>,
) -> Result<TypedGraph1096<'a>, DurabilityError> {
    let mut graph = TypedGraph1096::new(prior, limits);
    encode_prepare_body1093(descriptor, &mut graph).map_err(|e| match e {
        CodecError::CollectionTooLarge => DurabilityError::PayloadTooLarge,
        _ => e.into(),
    })?;
    if let Some(old) = prior.and_then(|p| p.descriptor.physical_transition.as_ref()) {
        let next = descriptor.physical_transition.as_ref();
        for (owner, relation) in old
            .relations
            .iter()
            .enumerate()
            .skip(next.map_or(0, |i| i.relations.len()))
        {
            graph.replace_physical(owner, Some(&relation.bytes), None)?;
        }
        for (owner, witness) in old
            .row_local_preimages718
            .iter()
            .enumerate()
            .skip(next.map_or(0, |i| i.row_local_preimages718.len()))
        {
            graph.replace_preimages(owner, Some(&witness.old_occurrences), None)?;
        }
    }
    graph.finish()?;
    let mut metadata = LiveMetadataSource1096 {
        metadata: Cursor::new(&graph.metadata),
        descriptor,
    };
    if decode_prepare_source1094(descriptor.target_revision, &mut metadata).map_err(invalid)?
        != *descriptor
    {
        return Err(invalid("typed migration metadata roundtrip mismatch"));
    }
    Ok(graph)
}

// Only cold, untrusted input constructs this page set. Every typed page is
// consumed exactly once by the metadata-bound owner; unreferenced pages fail.
struct ColdPages1096 {
    pages: Vec<(PageKey1096, Option<JournalBuffer>), JournalAllocation>,
    total: usize,
}
impl ColdPages1096 {
    fn new() -> Self {
        Self {
            pages: Vec::new_in(JournalAllocation),
            total: 0,
        }
    }
    fn insert(&mut self, key: PageKey1096, bytes: &[u8]) -> Result<(), &'static str> {
        if !matches!(
            key.0,
            METADATA
                | PHYSICAL_HEADER
                | PHYSICAL_CHUNK
                | PHYSICAL_OPAQUE
                | ROWLOCAL_PREIMAGE
                | PHYSICAL_FREE
        ) || bytes.is_empty()
            || bytes.len() > OBJECT
            || self.pages.last().is_some_and(|p| p.0 >= key)
        {
            return Err("invalid typed migration page kind, order or length");
        }
        self.total = self
            .total
            .checked_add(bytes.len())
            .ok_or("typed migration payload overflow")?;
        if !typed_payload_fits1096(self.total, self.pages.len() + 1) {
            return Err("typed migration payload exceeds limit");
        }
        let mut buffer = JournalBuffer::with_capacity_in(bytes.len(), JournalAllocation);
        buffer.extend_from_slice(bytes);
        self.pages.push((key, Some(buffer)));
        Ok(())
    }
    fn take_owner<A: std::alloc::Allocator + Copy>(
        &mut self,
        kind: u8,
        owner: usize,
        allocator: A,
    ) -> Result<Vec<(u64, Vec<u8, A>), JournalAllocation>, &'static str> {
        let owner = u64::try_from(owner).map_err(|_| "typed owner overflow")?;
        if owner >= 1 << OWNER_BITS {
            return Err("typed owner overflow");
        }
        let first = self
            .pages
            .partition_point(|p| (p.0.0, owner1096(p.0.1)) < (kind, owner));
        let end = self
            .pages
            .partition_point(|p| (p.0.0, owner1096(p.0.1)) <= (kind, owner));
        let mut result: Vec<(u64, Vec<u8, A>), JournalAllocation> = Vec::new_in(JournalAllocation);
        let mut next_part = 0;
        for ((_, index), bytes) in &mut self.pages[first..end] {
            let page = page1096(*index);
            let part = part1096(*index);
            if result.last().is_none_or(|p| p.0 != page) {
                result.push((page, Vec::new_in(allocator)));
                next_part = 0;
            }
            let dst = &mut result.last_mut().unwrap().1;
            if part != next_part || dst.len() != next_part as usize * OBJECT {
                return Err("typed page fragment gap or noncanonical length");
            }
            let bytes = bytes.take().ok_or("typed page consumed twice")?;
            dst.try_reserve(bytes.len())
                .map_err(|_| "typed page allocation failed")?;
            dst.extend_from_slice(&bytes);
            next_part += 1;
        }
        Ok(result)
    }
    fn take_single<A: std::alloc::Allocator + Copy>(
        &mut self,
        kind: u8,
        owner: usize,
        allocator: A,
    ) -> Result<Option<Vec<u8, A>>, &'static str> {
        let mut group = self.take_owner(kind, owner, allocator)?;
        if group.is_empty() {
            return Ok(None);
        }
        if group.len() != 1 || group[0].0 != 0 {
            return Err("typed single-page owner has extra pages");
        }
        Ok(group.pop().map(|p| p.1))
    }
    fn decode(mut self, target: RevisionId) -> Result<DurableRevisionDescriptor, DurabilityError> {
        let metadata = self
            .take_single(METADATA, 0, JournalAllocation)
            .map_err(invalid)?
            .ok_or(invalid("missing typed migration metadata"))?;
        let mut source = TypedPrepareSource1096 {
            metadata: Cursor::new(&metadata),
            pages: self,
        };
        let descriptor = decode_prepare_source1094(target, &mut source).map_err(invalid)?;
        if source.pages.pages.iter().any(|p| p.1.is_some()) {
            return Err(invalid("unbound typed migration page"));
        }
        Ok(descriptor)
    }
    fn root(&self) -> Result<[u8; 32], DurabilityError> {
        let mut entries = Vec::with_capacity_in(self.pages.len(), JournalAllocation);
        entries.extend(self.pages.iter().map(|(key, bytes)| {
            (
                key.0,
                key.1,
                Sha256::digest(bytes.as_ref().expect("unconsumed cold page")).into(),
            )
        }));
        Ok(PhysicalPageDirectory121::from_sorted_pages1073(&entries)
            .ok_or(invalid("invalid cold typed migration directory"))?
            .root_digest())
    }
}
struct TypedPrepareSource1096<'a> {
    metadata: Cursor<'a>,
    pages: ColdPages1096,
}
impl BinarySource for TypedPrepareSource1096<'_> {
    fn read_exact_into(&mut self, out: &mut [u8]) -> Result<(), &'static str> {
        self.metadata.read_exact_into(out)
    }
    fn remaining(&self) -> u64 {
        self.metadata.remaining()
    }
}
impl PrepareDecodeSource1094 for TypedPrepareSource1096<'_> {
    fn format_tag1096(&self) -> u16 {
        TYPED_MIGRATION_FORMAT1096
    }
    fn prefix_digest1094(&self) -> [u8; 32] {
        Sha256::digest(self.metadata.consumed1094()).into()
    }
    fn physical_relation1096(
        &mut self,
        owner: usize,
        len: usize,
    ) -> Result<PhysicalImageBytes1032, &'static str> {
        let header = self
            .pages
            .take_single(PHYSICAL_HEADER, owner, PhysicalAllocation)?;
        let opaque = self
            .pages
            .take_single(PHYSICAL_OPAQUE, owner, PhysicalAllocation)?;
        let chunks = self
            .pages
            .take_owner(PHYSICAL_CHUNK, owner, PhysicalAllocation)?;
        let free_pages = self
            .pages
            .take_owner(PHYSICAL_FREE, owner, PhysicalAllocation)?;
        match (header, opaque) {
            (Some(header), None) => {
                let mut frames = crate::PhysicalFrames1095::default();
                for (i, (page, bytes)) in chunks.into_iter().enumerate() {
                    if page != i as u64 {
                        return Err("noncontiguous typed physical chunk index");
                    }
                    frames.push(Arc::new(
                        PhysicalChunkFrame1032::new(bytes)
                            .map_err(|_| "invalid typed physical chunk")?,
                    ));
                }
                let mut free = crate::PhysicalFreeSlots1097::default();
                let page_count = free_pages.len();
                for (i, (page, bytes)) in free_pages.into_iter().enumerate() {
                    if page != i as u64
                        || bytes.is_empty()
                        || bytes.len() > 256
                        || bytes.len() % 8 != 0
                        || (i + 1 < page_count && bytes.len() != 256)
                    {
                        return Err("invalid typed physical free page");
                    }
                    for slot in bytes.chunks_exact(8) {
                        free.push(
                            usize::try_from(u64::from_le_bytes(slot.try_into().unwrap()))
                                .map_err(|_| "typed free slot overflow")?,
                        );
                    }
                }
                PhysicalImageBytes1032::from_typed_frames1096(header, free, frames, len)
            }
            (None, Some(bytes))
                if chunks.is_empty()
                    && free_pages.is_empty()
                    && bytes.len() == len
                    && !bytes.starts_with(b"CFMDPHYS") =>
            {
                PhysicalImageBytes1032::parse_serialized(&bytes)
            }
            _ => Err("invalid typed physical owner coverage"),
        }
    }
    fn preimages1096(
        &mut self,
        owner: usize,
        count: usize,
    ) -> Result<crate::RowLocalPreimages1095, &'static str> {
        let pages = self
            .pages
            .take_owner(ROWLOCAL_PREIMAGE, owner, JournalAllocation)?;
        let mut entries = Vec::new_in(JournalAllocation);
        for (page, bytes) in pages {
            let mut cursor = Cursor::new(&bytes);
            let n = cursor.len()?;
            if n == 0 || n > 32 || n > count.saturating_sub(entries.len()) {
                return Err("invalid typed RowLocal page count");
            }
            for _ in 0..n {
                let slot =
                    usize::try_from(cursor.u64()?).map_err(|_| "typed RowLocal slot overflow")?;
                if (slot / 32) as u64 != page {
                    return Err("typed RowLocal page/slot mismatch");
                }
                let generation = cursor.u64()?;
                let columns = cursor.len()?;
                let mut row = Vec::with_capacity(cursor.bounded_capacity(columns));
                for _ in 0..columns {
                    row.push(cursor.value(0)?);
                }
                entries.push((kernel_types::StableRowHandle { slot, generation }, row));
            }
            cursor.finish()?;
        }
        if entries.len() != count {
            return Err("typed RowLocal cardinality mismatch");
        }
        crate::RowLocalPreimages1095::from_ordered(entries)
    }
}

// Generation carry is a cold typed-page transport of the same logical root,
// independent of old pack addresses. It does not restore a stream graph.
pub(super) fn encode_carried_graph1096(
    descriptor: &DurableRevisionDescriptor,
    expected_root: [u8; 32],
) -> Result<JournalBuffer, DurabilityError> {
    let graph = build_graph1096(descriptor, None)?;
    let digest = graph.logical_directory()?.root_digest();
    if digest != expected_root {
        return Err(invalid("carried typed PREPARE root changed"));
    }
    let mut out = JournalBuffer::with_capacity_in(
        CARRY_HEADER + graph.total + graph.pages.len() * CARRY_PAGE_HEADER,
        JournalAllocation,
    );
    out.extend_from_slice(&descriptor.target_revision.raw().to_le_bytes());
    out.extend_from_slice(&digest);
    out.extend_from_slice(&(graph.pages.len() as u32).to_le_bytes());
    for page in &graph.pages {
        out.push(page.key.0);
        out.extend_from_slice(&page.key.1.to_le_bytes());
        let bytes = page.bytes(&graph);
        out.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
        out.extend_from_slice(bytes);
    }
    Ok(out)
}
pub(super) fn decode_carried_graph1096(
    body: &[u8],
) -> Result<(DurableRevisionDescriptor, u32), DurabilityError> {
    let mut input = Cursor::new(body);
    let target = RevisionId::new(input.u64().map_err(invalid)?);
    let digest: [u8; 32] = input.take(32).map_err(invalid)?.try_into().unwrap();
    let count = input.len().map_err(invalid)?;
    let mut pages = ColdPages1096::new();
    for _ in 0..count {
        let kind = input.u8().map_err(invalid)?;
        let index = input.u64().map_err(invalid)?;
        let len = input.u32().map_err(invalid)? as usize;
        pages
            .insert((kind, index), input.take(len).map_err(invalid)?)
            .map_err(invalid)?;
    }
    input.finish().map_err(invalid)?;
    if pages.root()? != digest {
        return Err(invalid("carried typed migration root digest mismatch"));
    }
    Ok((pages.decode(target)?, graph_checksum1096(target, digest)))
}

pub(super) struct EncodedGraph1096 {
    pub(super) bytes: JournalBuffer,
    pub(super) checksum: u32,
    pub(super) dependencies: Ordinals,
    candidate: MigrationGraphRoot1096,
    pub(super) new_bytes: usize,
    pub(super) reused_bytes: usize,
}
impl EncodedGraph1096 {
    pub(super) fn reuse(
        candidate: MigrationGraphRoot1096,
        pack: u64,
        owner: Weak<()>,
        generation: u64,
    ) -> MigrationExtentReuse1093 {
        MigrationExtentReuse1093 {
            owner,
            generation,
            candidate,
            pack,
        }
    }
    pub(super) fn into_parts(self) -> (JournalBuffer, u32, Ordinals, MigrationGraphRoot1096) {
        (self.bytes, self.checksum, self.dependencies, self.candidate)
    }
}

pub(super) fn encode_graph1096(
    descriptor: Arc<DurableRevisionDescriptor>,
    prior: Option<&MigrationExtentReuse1093>,
) -> Result<EncodedGraph1096, DurabilityError> {
    encode_graph_with_limits1113(descriptor, prior, None)
}
pub(super) fn encode_graph_with_limits1113(
    descriptor: Arc<DurableRevisionDescriptor>,
    prior: Option<&MigrationExtentReuse1093>,
    limits: Option<ResidualNativeLimits1113>,
) -> Result<EncodedGraph1096, DurabilityError> {
    if let Some(limits) = limits {
        let previous = prior.ok_or(invalid("bounded residual requires native prefix"))?;
        if previous.candidate.predecessors.len() >= limits.predecessors {
            return Err(DurabilityError::PayloadTooLarge);
        }
    }
    let _phase = cfmd_allocator::AllocationPhase::start("migration1096_typed_graph");
    let graph = build_graph_with_limits1113(&descriptor, prior.map(|p| &p.candidate), limits)?;
    let count = graph.count;
    let new_bytes = graph
        .pages
        .iter()
        .map(|p| p.bytes(&graph).len())
        .sum::<usize>();
    let reused_bytes = graph
        .total
        .checked_sub(new_bytes)
        .ok_or(invalid("typed graph size underflow"))?;
    let directory = if let Some(prior) = prior {
        let mut edits =
            Vec::with_capacity_in(graph.pages.len() + graph.removed.len(), JournalAllocation);
        edits.extend(
            graph
                .pages
                .iter()
                .map(|p| (p.key.0, p.key.1, Some(p.digest))),
        );
        edits.extend(
            graph
                .removed
                .iter()
                .map(|&(kind, index)| (kind, index, None)),
        );
        edits.sort_unstable_by_key(|e| (e.0, e.1));
        let mut directory = prior.candidate.directory.clone();
        if !directory.update_sorted1074(&edits) {
            return Err(invalid("unsorted or overlapping typed graph edits"));
        }
        directory
    } else {
        graph.logical_directory()?
    };
    if directory.page_count1095() != count {
        return Err(invalid("typed graph page cardinality mismatch"));
    }
    let checksum = graph_checksum1096(descriptor.target_revision, directory.root_digest());
    let mut arena = WriteArena1094::new(prior, limits);
    let old = prior.map(|p| (&p.candidate.directory, p.candidate.anchor));
    let result = directory
        .persist_payloads_to_arena1094(old, &mut arena, |kind, index| Ok(graph.page(kind, index)));
    let anchor = result.map_err(|error| {
        if arena.oversized {
            DurabilityError::PayloadTooLarge
        } else {
            disk_error1094(error)
        }
    })?;
    let end = arena.end();
    let previous = prior.map_or(0, |p| p.pack);
    arena.bytes[..8].copy_from_slice(MAGIC);
    arena.bytes[8..16].copy_from_slice(&descriptor.target_revision.raw().to_le_bytes());
    arena.bytes[16..20].copy_from_slice(&(graph.total as u32).to_le_bytes());
    arena.bytes[20..24].copy_from_slice(&(count as u32).to_le_bytes());
    arena.bytes[24..32].copy_from_slice(&previous.to_le_bytes());
    arena.bytes[32..40].copy_from_slice(&arena.base.to_le_bytes());
    arena.bytes[40..48].copy_from_slice(&anchor.directory.offset.to_le_bytes());
    arena.bytes[48..80].copy_from_slice(&anchor.directory.digest);
    let mut dependencies = Ordinals::new_in(JournalAllocation);
    if let Some(prior) = prior {
        dependencies.extend_from_slice(&prior.candidate.predecessors);
        dependencies.push(prior.pack);
    }
    let candidate = MigrationGraphRoot1096 {
        directory,
        anchor,
        descriptor: Arc::clone(&descriptor),
        payload_len: graph.total,
        metadata_len: graph.metadata.len(),
        end,
        nodes: Arc::new(arena.nodes),
        predecessors: dependencies.clone(),
    };
    if std::env::var_os("CFMD_ALLOC_PHASES").is_some() {
        eprintln!(
            "CONT1096_TYPED_GRAPH pages={} new_bytes={} reused_bytes={} node_bytes={} node_records={} pack_bytes={} dependencies={} owned_bytes={} borrowed_bytes={} metadata_bytes={} changed_pages={} removed_pages={}",
            count,
            new_bytes,
            reused_bytes,
            candidate.nodes.records.len(),
            candidate.nodes.offsets.len(),
            arena.bytes.len(),
            dependencies.len(),
            graph.owned.len() + graph.metadata.len(),
            graph
                .pages
                .iter()
                .filter_map(|p| match &p.data {
                    TypedPageData1096::Native { start, end, .. } => Some(end - start),
                    _ => None,
                })
                .sum::<usize>(),
            graph.metadata.len(),
            graph.pages.len(),
            graph.removed.len()
        );
    }
    if std::env::var_os("CFMD_MIGRATION_TIMING1112").is_some() {
        let mut chunks = std::collections::BTreeSet::new();
        let mut free = std::collections::BTreeSet::new();
        for (kind, index) in graph
            .pages
            .iter()
            .map(|p| p.key)
            .chain(graph.removed.iter().copied())
        {
            let key = index >> PART_BITS;
            if kind == PHYSICAL_CHUNK {
                chunks.insert(key);
            }
            if kind == PHYSICAL_FREE {
                free.insert(key);
            }
        }
        eprintln!(
            "CONT1112_NATIVE_PACK chunks={} free_pages={} changed_fragments={} removed_fragments={} merkle_records={} pack_bytes={} prerequisites={}",
            chunks.len(),
            free.len(),
            graph.pages.len(),
            graph.removed.len(),
            candidate.nodes.offsets.len(),
            arena.bytes.len(),
            dependencies.len()
        );
    }
    Ok(EncodedGraph1096 {
        bytes: arena.bytes,
        checksum,
        dependencies,
        candidate,
        new_bytes,
        reused_bytes,
    })
}

pub(super) fn pack_aad1093(generation: u64, base: RevisionId) -> [u8; 24] {
    let mut aad = [0; 24];
    aad[..8].copy_from_slice(MAGIC);
    aad[8..16].copy_from_slice(&generation.to_le_bytes());
    aad[16..].copy_from_slice(&base.raw().to_le_bytes());
    aad
}

struct Pack1094 {
    bytes: JournalBuffer,
    target: RevisionId,
    payload_len: usize,
    count: usize,
    previous: u64,
    base: u64,
    root: PhysicalPayloadRootAnchor124,
}
impl Pack1094 {
    fn parse(bytes: JournalBuffer, ordinal: u64) -> Result<Self, DurabilityError> {
        if bytes.len() < HEADER || &bytes[..8] != MAGIC {
            return Err(invalid("invalid migration directory pack header"));
        }
        let target = RevisionId::new(u64::from_le_bytes(bytes[8..16].try_into().unwrap()));
        let payload_len = u32::from_le_bytes(bytes[16..20].try_into().unwrap()) as usize;
        let count = u32::from_le_bytes(bytes[20..24].try_into().unwrap()) as usize;
        let previous = u64::from_le_bytes(bytes[24..32].try_into().unwrap());
        let base = u64::from_le_bytes(bytes[32..40].try_into().unwrap());
        let root = PhysicalPayloadRootAnchor124 {
            directory: PhysicalDirectoryAnchor122 {
                offset: u64::from_le_bytes(bytes[40..48].try_into().unwrap()),
                digest: bytes[48..80].try_into().unwrap(),
            },
        };
        let end = base
            .checked_add((bytes.len() - HEADER) as u64)
            .ok_or(DurabilityError::PayloadTooLarge)?;
        if payload_len < count
            || !typed_payload_fits1096(payload_len, count)
            || previous >= ordinal
            || (previous == 0 && base != 0)
            || root.directory.offset >= end
        {
            return Err(invalid("invalid migration directory pack geometry"));
        }
        Ok(Self {
            bytes,
            target,
            payload_len,
            count,
            previous,
            base,
            root,
        })
    }
    fn end(&self) -> u64 {
        self.base + (self.bytes.len() - HEADER) as u64
    }
}
fn read_pack1094(
    file: &mut (impl Read + Seek),
    start: u64,
    generation: u64,
    base: RevisionId,
    ordinal: u64,
    extent: &Extent1092,
    crypto: Option<&StorageAeadCodec>,
) -> Result<Pack1094, DurabilityError> {
    let offset = start
        .checked_add(extent.offset as u64)
        .ok_or(DurabilityError::PayloadTooLarge)?;
    file.seek(SeekFrom::Start(offset))?;
    let mut bytes = JournalBuffer::new_in(JournalAllocation);
    bytes.resize(extent.reservation.len, 0);
    file.read_exact(&mut bytes)?;
    if extent_digest1092(&bytes) != extent.reservation.digest {
        return Err(corrupted(
            extent.offset,
            "native migration extent digest mismatch",
        ));
    }
    let canonical = if let Some(crypto) = crypto {
        JournalAllocation::adopt(crypto.open(
            StorageEncryptionDomain::ImmutableObject,
            &pack_aad1093(generation, base),
            &bytes,
        )?)
    } else {
        bytes
    };
    Pack1094::parse(canonical, ordinal)
}

struct ReadArena1094 {
    packs: Vec<Pack1094, JournalAllocation>,
    pos: u64,
    end: u64,
    record_end: u64,
}
impl Seek for ReadArena1094 {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        let next = seek_position(self.pos, self.end, pos)?;
        let index = self.packs.partition_point(|pack| pack.base <= next);
        let pack = self.packs.get(index.wrapping_sub(1)).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "missing migration arena segment",
            )
        })?;
        self.pos = next;
        self.record_end = pack.end();
        Ok(self.pos)
    }
}
impl Read for ReadArena1094 {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if self.pos >= self.record_end {
            return Ok(0);
        }
        let index = self.packs.partition_point(|pack| pack.base <= self.pos);
        let pack = self.packs.get(index.wrapping_sub(1)).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "missing migration arena segment",
            )
        })?;
        let bytes = pack
            .bytes
            .get(HEADER + (self.pos - pack.base) as usize..)
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "invalid migration arena segment",
                )
            })?;
        let count = out.len().min(bytes.len());
        out[..count].copy_from_slice(&bytes[..count]);
        self.pos += count as u64;
        Ok(count)
    }
}

pub(super) fn read_graph1096(
    file: &mut (impl Read + Seek),
    start: u64,
    generation: u64,
    base: RevisionId,
    root: u64,
    extents: &BTreeMap<u64, Extent1092>,
    crypto: Option<&StorageAeadCodec>,
    require_unused: bool,
) -> Result<(DurableRevisionDescriptor, Ordinals, [u8; 32]), DurabilityError> {
    let get = |ordinal| {
        extents
            .get(&ordinal)
            .filter(|e| e.used != require_unused)
            .ok_or(invalid("migration directory references unavailable extent"))
    };
    let mut ordinal = root;
    let mut packs = Vec::new_in(JournalAllocation);
    let mut dependencies = Ordinals::new_in(JournalAllocation);
    while ordinal != 0 {
        let pack = read_pack1094(
            file,
            start,
            generation,
            base,
            ordinal,
            get(ordinal)?,
            crypto,
        )?;
        dependencies.push(ordinal);
        ordinal = pack.previous;
        packs.push(pack);
    }
    let head = packs
        .first()
        .ok_or(invalid("missing migration directory root"))?;
    let anchor = head.root;
    let count = head.count;
    let payload_len = head.payload_len;
    let target = head.target;
    let end = head.end();
    dependencies.reverse();
    packs.reverse();
    let mut offset = 0u64;
    for pack in &packs {
        if pack.base != offset {
            return Err(invalid("migration directory arena discontinuity"));
        }
        offset = pack.end();
    }
    let mut reader = ReadArena1094 {
        packs,
        pos: 0,
        end,
        record_end: 0,
    };
    let mut pages = ColdPages1096::new();
    let mut scratch = JournalBuffer::new_in(JournalAllocation);
    visit_authenticated_physical_pages1094(
        &mut reader,
        anchor,
        OBJECT,
        &mut scratch,
        |kind, index, bytes| {
            if pages.pages.len() >= count || bytes.len() > payload_len.saturating_sub(pages.total) {
                return Err(PhysicalDirectoryDiskError122::InvalidNode);
            }
            pages
                .insert((kind, index), bytes)
                .map_err(|_| PhysicalDirectoryDiskError122::InvalidNode)
        },
    )
    .map_err(disk_error1094)?;
    if pages.pages.len() != count || pages.total != payload_len {
        return Err(invalid(
            "typed migration directory count or length mismatch",
        ));
    }
    Ok((pages.decode(target)?, dependencies, anchor.directory.digest))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cont1096_typed_delta_matches_independent_full_root() {
        use crate::{
            DurableMigrationComplement, DurablePhysicalRelationImage,
            DurablePhysicalTransitionImage, DurableRowLocalPreimage718, PhysicalFrames1095,
            RowLocalPreimages1095,
        };
        use kernel_lens::{ComplementCapsule, ComplementRetention, LensSpecId, SemanticManifestId};
        use kernel_model::Value;
        use kernel_schema::{Schema, SemanticContext, SemanticEnvironment};
        use kernel_semantics::SemanticRegistry;
        use kernel_types::{
            ClientTransactionId, SchemaRevisionId, SemanticEnvId, SemanticId, StableRowHandle,
        };
        fn frame(base: usize, changed: bool) -> Arc<PhysicalChunkFrame1032> {
            let rows: Vec<_> = (0..32)
                .map(|i| {
                    vec![if changed && i == 0 {
                        Value::Text("x".repeat(75000).into())
                    } else {
                        Value::I64((base + i) as i64)
                    }]
                })
                .collect();
            let values = crate::encode_checkpoint_rows(&rows).unwrap();
            let mut bytes = Vec::new_in(PhysicalAllocation);
            bytes.push(3);
            bytes.extend_from_slice(&32u64.to_le_bytes());
            for _ in 0..32 {
                bytes.extend_from_slice(&0u64.to_le_bytes());
                bytes.extend_from_slice(&[0, 0, 1]);
            }
            bytes.extend_from_slice(&(values.len() as u64).to_le_bytes());
            bytes.extend_from_slice(&values);
            Arc::new(PhysicalChunkFrame1032::new(bytes).unwrap())
        }
        fn image(frames: PhysicalFrames1095) -> PhysicalImageBytes1032 {
            let mut header = Vec::new_in(PhysicalAllocation);
            header.extend_from_slice(b"CFMDPHYS");
            header.extend_from_slice(&4u32.to_le_bytes());
            header.resize(52, 0);
            header.extend_from_slice(&1u64.to_le_bytes());
            header.push(0);
            let slots = (frames.len() * 32) as u64;
            header.extend_from_slice(&slots.to_le_bytes());
            header.extend_from_slice(&slots.to_le_bytes());
            header.extend_from_slice(&[0, 0, 3, 0, 0]);
            header.extend_from_slice(&0u64.to_le_bytes());
            header.extend_from_slice(&(frames.len() as u64).to_le_bytes());
            PhysicalImageBytes1032::admit_native_owner1097(header, Default::default(), frames)
                .unwrap()
        }
        for n in [4096usize, 32768] {
            let relation = SemanticId::new(718);
            let source = RevisionId::new(718);
            let target = RevisionId::new(719);
            let program = kernel_transport::SchemaMigrationProgram::new(
                SemanticContext {
                    schema: Schema::new(SchemaRevisionId::new(719)),
                    environment: SemanticEnvironment::new(SemanticEnvId::new(1)),
                },
                Vec::new(),
                vec![kernel_transport::MigrationRelationRewrite::Rows(
                    kernel_transport::MigrationRowRewrite {
                        source_relation: relation,
                        target_relation: relation,
                        columns: Vec::new(),
                    },
                )],
            );
            let capsule = ComplementCapsule {
                source_schema: SchemaRevisionId::new(718),
                target_schema: SchemaRevisionId::new(719),
                lens_spec: LensSpecId(SemanticId::new(17)),
                semantic_pins: SemanticManifestId(SemanticId::new(18)),
                encoding_version: 1,
                complement: Value::Unit,
            };
            let mut descriptor = DurableRevisionDescriptor::schema_migration_program(
                ClientTransactionId::new(718),
                source,
                target,
                program,
                DurableMigrationComplement::from_capsule(capsule, ComplementRetention::Forever),
                &SemanticRegistry::default(),
            )
            .unwrap();
            let mut frames = PhysicalFrames1095::default();
            for i in 0..n / 32 {
                frames.push(frame(i * 32, false));
            }
            let old = RowLocalPreimages1095::from_ordered((0..n).map(|slot| {
                (
                    StableRowHandle {
                        slot,
                        generation: 0,
                    },
                    vec![Value::I64(slot as i64)],
                )
            }))
            .unwrap();
            descriptor.physical_transition = Some(DurablePhysicalTransitionImage {
                incremental: false,
                source_revision: source,
                target_revision: target,
                target_schema_revision: SchemaRevisionId::new(719),
                relations: std::sync::Arc::new(vec![DurablePhysicalRelationImage {
                    next_occurrence_slot: n as u64,
                    relation,
                    bytes: image(frames.clone()),
                }]),
                transition_receipt438: None,
                source_issued_finite656: false,
                source_issued_query722: false,
                original_target_physical_digest819: None,
                row_local_preimages718: vec![DurableRowLocalPreimage718 {
                    source_revision: source,
                    target_revision: target,
                    source_relation: relation,
                    target_relation: relation,
                    source_next_occurrence_slot719: Some(n as u64),
                    old_occurrences: old.clone(),
                }]
                .into(),
            });
            let first = encode_graph1096(Arc::new(descriptor.clone()), None).unwrap();
            let first_size = first.bytes.len();
            let first_root = first.candidate.directory.root_digest();
            let prior = EncodedGraph1096::reuse(first.candidate, 1, Weak::new(), 1);
            let mut next = old.clone();
            for slot in (0..32).chain(n / 2 - 32..n / 2).chain(n - 32..n) {
                next.set_slot(slot, None).unwrap();
            }
            next.set_slot(
                n / 2,
                Some((
                    StableRowHandle {
                        slot: n / 2,
                        generation: 1,
                    },
                    vec![Value::Text("a".repeat(75000).into())],
                )),
            )
            .unwrap();
            next.set_slot(
                n,
                Some((
                    StableRowHandle {
                        slot: n,
                        generation: 0,
                    },
                    vec![Value::I64(-1)],
                )),
            )
            .unwrap();
            frames.set(n / 64, frame(n / 2, true));
            let transition = descriptor.physical_transition.as_mut().unwrap();
            Arc::make_mut(&mut transition.relations)[0].bytes = image(frames.clone());
            transition.row_local_preimages718.edit1601()[0].old_occurrences = next.clone();
            transition.row_local_preimages718.edit1601()[0].source_next_occurrence_slot719 =
                Some((n + 1) as u64);
            let delta = encode_graph1096(Arc::new(descriptor.clone()), Some(&prior)).unwrap();
            let full = encode_graph1096(Arc::new(descriptor.clone()), None).unwrap();
            let bounded = encode_graph_with_limits1113(
                Arc::new(descriptor.clone()),
                Some(&prior),
                Some(ResidualNativeLimits1113::DEFAULT),
            )
            .unwrap();
            assert_eq!(bounded.bytes, delta.bytes);
            assert_eq!(bounded.checksum, delta.checksum);
            assert!(
                encode_graph_with_limits1113(
                    Arc::new(descriptor.clone()),
                    None,
                    Some(ResidualNativeLimits1113::DEFAULT)
                )
                .is_err()
            );
            for limits in [
                ResidualNativeLimits1113 {
                    fragments: 0,
                    ..ResidualNativeLimits1113::DEFAULT
                },
                ResidualNativeLimits1113 {
                    inspected_bytes: 0,
                    ..ResidualNativeLimits1113::DEFAULT
                },
                ResidualNativeLimits1113 {
                    pack_bytes: HEADER,
                    ..ResidualNativeLimits1113::DEFAULT
                },
                ResidualNativeLimits1113 {
                    node_records: 0,
                    ..ResidualNativeLimits1113::DEFAULT
                },
                ResidualNativeLimits1113 {
                    predecessors: 0,
                    ..ResidualNativeLimits1113::DEFAULT
                },
            ] {
                assert!(
                    encode_graph_with_limits1113(
                        Arc::new(descriptor.clone()),
                        Some(&prior),
                        Some(limits)
                    )
                    .is_err()
                );
            }
            eprintln!(
                "CONT1113_NATIVE_BUDGET n={n} bounded_pack={} negative_limits=5 PASS",
                bounded.bytes.len()
            );
            assert_ne!(first_root, delta.candidate.directory.root_digest());
            assert_eq!(delta.checksum, full.checksum);
            assert_eq!(
                delta.candidate.directory.root_digest(),
                full.candidate.directory.root_digest()
            );
            assert_eq!(delta.candidate.payload_len, full.candidate.payload_len);
            assert_eq!(
                delta.candidate.directory.page_count1095(),
                full.candidate.directory.page_count1095()
            );
            assert!(delta.bytes.len() < full.bytes.len());
            let carried =
                encode_carried_graph1096(&descriptor, delta.candidate.directory.root_digest())
                    .unwrap();
            let (cold, checksum) = decode_carried_graph1096(&carried).unwrap();
            assert_eq!(cold, descriptor);
            assert_eq!(checksum, delta.checksum);
            let mut forged = carried;
            *forged.last_mut().unwrap() ^= 1;
            assert!(decode_carried_graph1096(&forged).is_err());
            // Hash-consistent malformed graph: the independent decoder must reject
            // an unbound owner and an invalid RowLocal page identity, not just hash corruption.
            let cold_graph = build_graph1096(&descriptor, None).unwrap();
            let original = descriptor.physical_transition.as_ref().unwrap();
            let mut metadata = LiveMetadataSource1096 {
                metadata: Cursor::new(&cold_graph.metadata),
                descriptor: &descriptor,
            };
            let verified = decode_prepare_source1094(target, &mut metadata)
                .unwrap()
                .physical_transition
                .unwrap();
            assert!(Arc::ptr_eq(&original.relations, &verified.relations));
            assert!(
                original
                    .row_local_preimages718
                    .shares_nonempty1601(&verified.row_local_preimages718)
            );
            let mut wrong_row_local = descriptor.clone();
            let roster = wrong_row_local
                .physical_transition
                .as_mut()
                .unwrap()
                .row_local_preimages718
                .edit1601();
            roster[0].source_next_occurrence_slot719 = Some(0);
            let mut cursor = LiveMetadataSource1096 {
                metadata: Cursor::new(&cold_graph.metadata),
                descriptor: &wrong_row_local,
            };
            assert_eq!(
                decode_prepare_source1094(target, &mut cursor).unwrap_err(),
                "pinned RowLocal owner coordinates mismatch"
            );
            println!(
                "CONT1601_PREPARE_SHARED_ROWLOCAL same_original_owner=true wrong_frontier_rejected=true PASS"
            );
            let mut alien = descriptor.clone();
            let forged = Arc::make_mut(&mut alien.physical_transition.as_mut().unwrap().relations);
            forged[0].next_occurrence_slot += 1;
            let mut metadata = LiveMetadataSource1096 {
                metadata: Cursor::new(&cold_graph.metadata),
                descriptor: &alien,
            };
            assert_eq!(
                decode_prepare_source1094(target, &mut metadata).unwrap_err(),
                "pinned physical owner coordinates mismatch"
            );
            println!(
                "CONT1579_PREPARE_SHARED_ROSTER no_second_table=true exact_owner_fields=true PASS"
            );
            let mut cold_pages = ColdPages1096::new();
            for p in &cold_graph.pages {
                cold_pages.insert(p.key, p.bytes(&cold_graph)).unwrap();
            }
            cold_pages
                .insert(key1096(ROWLOCAL_PREIMAGE, 1, 0, 0).unwrap(), b"unbound")
                .unwrap();
            assert!(cold_pages.root().is_ok());
            assert!(cold_pages.decode(target).is_err());
            let mut cold_pages = ColdPages1096::new();
            let mut mutated = false;
            for p in &cold_graph.pages {
                if p.key.0 == ROWLOCAL_PREIMAGE && !mutated {
                    let mut bad = p.bytes(&cold_graph).to_vec();
                    bad[4..12].copy_from_slice(&0u64.to_le_bytes());
                    cold_pages.insert(p.key, &bad).unwrap();
                    mutated = true;
                } else {
                    cold_pages.insert(p.key, p.bytes(&cold_graph)).unwrap();
                }
            }
            assert!(mutated && cold_pages.root().is_ok());
            assert!(cold_pages.decode(target).is_err());

            eprintln!(
                "CONT1096_DELTA_ORACLE n={} first={} delta={} full={} reused={} new={}",
                n,
                first_size,
                delta.bytes.len(),
                full.bytes.len(),
                delta.reused_bytes,
                delta.new_bytes
            );
            let prior = EncodedGraph1096::reuse(delta.candidate, 2, Weak::new(), 1);
            frames.set(n / 64, frame(n / 2, false));
            next.set_slot(
                n / 2,
                Some((
                    StableRowHandle {
                        slot: n / 2,
                        generation: 2,
                    },
                    vec![Value::I64((n / 2) as i64)],
                )),
            )
            .unwrap();
            let transition = descriptor.physical_transition.as_mut().unwrap();
            Arc::make_mut(&mut transition.relations)[0].bytes = image(frames);
            transition.row_local_preimages718.edit1601()[0].old_occurrences = next;
            let delta = encode_graph1096(Arc::new(descriptor.clone()), Some(&prior)).unwrap();
            let full = encode_graph1096(Arc::new(descriptor.clone()), None).unwrap();
            assert_eq!(
                delta.candidate.directory.root_digest(),
                full.candidate.directory.root_digest()
            );
            assert_eq!(delta.candidate.payload_len, full.candidate.payload_len);
            assert_eq!(
                delta.candidate.directory.page_count1095(),
                full.candidate.directory.page_count1095()
            );
            assert_eq!(
                decode_carried_graph1096(
                    &encode_carried_graph1096(&descriptor, delta.candidate.directory.root_digest())
                        .unwrap()
                )
                .unwrap()
                .0,
                descriptor
            );
        }
    }
    #[test]
    fn cont1097_free_pages_and_lazy_source_authentication() {
        use crate::{
            DurableMigrationComplement, DurablePhysicalRelationImage,
            DurablePhysicalTransitionImage, PhysicalFrameOwner1095, PhysicalFrames1095,
            PhysicalFreePage1097, PhysicalFreeSlots1097,
        };
        use kernel_lens::{ComplementCapsule, ComplementRetention, LensSpecId, SemanticManifestId};
        use kernel_model::Value;
        use kernel_schema::{Schema, SemanticContext, SemanticEnvironment};
        use kernel_semantics::SemanticRegistry;
        use kernel_types::{ClientTransactionId, SchemaRevisionId, SemanticEnvId, SemanticId};
        #[derive(Debug)]
        struct TestOwner {
            frames: PhysicalFrames1095,
            free: PhysicalFreeSlots1097,
            wrong_frame: bool,
            wrong_free: bool,
        }
        impl PhysicalFrameOwner1095 for TestOwner {
            fn len(&self) -> usize {
                self.frames.len()
            }
            fn frame(&self, i: usize) -> Option<&Arc<PhysicalChunkFrame1032>> {
                self.frames
                    .get(if self.wrong_frame && i == 0 { 1 } else { i })
            }
            fn free_len(&self) -> usize {
                self.free.len()
            }
            fn free_page(&self, i: usize) -> Option<PhysicalFreePage1097> {
                PhysicalFreePage1097::from_slots(
                    &self.free,
                    if self.wrong_free && i == 0 { 1 } else { i },
                )
            }
        }
        for n in [4096usize, 32768] {
            let mut frames = PhysicalFrames1095::default();
            for i in 0..n / 32 {
                let rows: Vec<_> = (0..16)
                    .map(|j| vec![Value::I64((i * 32 + j * 2 + 1) as i64)])
                    .collect();
                let values = crate::encode_checkpoint_rows(&rows).unwrap();
                let mut bytes = Vec::new_in(PhysicalAllocation);
                bytes.push(3);
                bytes.extend_from_slice(&32u64.to_le_bytes());
                for j in 0..32 {
                    bytes.extend_from_slice(&0u64.to_le_bytes());
                    bytes.extend_from_slice(&[0, 0, (j % 2) as u8]);
                }
                bytes.extend_from_slice(&(values.len() as u64).to_le_bytes());
                bytes.extend_from_slice(&values);
                frames.push(Arc::new(PhysicalChunkFrame1032::new(bytes).unwrap()));
            }
            let mut free: PhysicalFreeSlots1097 = (0..n).step_by(2).collect();
            let mut header = Vec::new_in(PhysicalAllocation);
            header.extend_from_slice(b"CFMDPHYS");
            header.extend_from_slice(&4u32.to_le_bytes());
            header.resize(52, 0);
            header.extend_from_slice(&1u64.to_le_bytes());
            header.push(0);
            header.extend_from_slice(&(n as u64).to_le_bytes());
            header.extend_from_slice(&((n / 2) as u64).to_le_bytes());
            header.extend_from_slice(&[0, 0, 3, 0, 0]);
            header.extend_from_slice(&((n / 2) as u64).to_le_bytes());
            header.extend_from_slice(&((n / 32) as u64).to_le_bytes());
            let first = PhysicalImageBytes1032::admit_native_owner1097(
                header.clone(),
                free.clone(),
                frames.clone(),
            )
            .unwrap();
            let relation = SemanticId::new(718);
            let source = RevisionId::new(718);
            let target = RevisionId::new(719);
            let program = kernel_transport::SchemaMigrationProgram::new(
                SemanticContext {
                    schema: Schema::new(SchemaRevisionId::new(719)),
                    environment: SemanticEnvironment::new(SemanticEnvId::new(1)),
                },
                Vec::new(),
                Vec::new(),
            );
            let capsule = ComplementCapsule {
                source_schema: SchemaRevisionId::new(718),
                target_schema: SchemaRevisionId::new(719),
                lens_spec: LensSpecId(SemanticId::new(17)),
                semantic_pins: SemanticManifestId(SemanticId::new(18)),
                encoding_version: 1,
                complement: Value::Unit,
            };
            let mut descriptor = DurableRevisionDescriptor::schema_migration_program(
                ClientTransactionId::new(718),
                source,
                target,
                program,
                DurableMigrationComplement::from_capsule(capsule, ComplementRetention::Forever),
                &SemanticRegistry::default(),
            )
            .unwrap();
            descriptor.physical_transition = Some(DurablePhysicalTransitionImage {
                incremental: false,
                source_revision: source,
                target_revision: target,
                target_schema_revision: SchemaRevisionId::new(719),
                relations: std::sync::Arc::new(vec![DurablePhysicalRelationImage {
                    next_occurrence_slot: n as u64,
                    relation,
                    bytes: first.clone(),
                }]),
                transition_receipt438: None,
                source_issued_finite656: false,
                source_issued_query722: false,
                original_target_physical_digest819: None,
                row_local_preimages718: Default::default(),
            });
            let initial = encode_graph1096(Arc::new(descriptor.clone()), None).unwrap();
            let prior = EncodedGraph1096::reuse(initial.candidate, 1, Weak::new(), 1);
            for (wrong_frame, wrong_free, bad_size) in [
                (true, false, false),
                (false, true, false),
                (false, false, true),
            ] {
                let fake = PhysicalImageBytes1032::from_native_commitment1097(
                    header.clone(),
                    Arc::new(TestOwner {
                        frames: frames.clone(),
                        free: free.clone(),
                        wrong_frame,
                        wrong_free,
                    }),
                    first.native_directory1095().unwrap(),
                    first.len() + usize::from(bad_size),
                )
                .unwrap();
                assert!(fake.to_vec().is_err());
                Arc::make_mut(&mut descriptor.physical_transition.as_mut().unwrap().relations)[0]
                    .bytes = fake;
                assert!(encode_graph1096(Arc::new(descriptor.clone()), None).is_err());
            }
            // A changed free-stack page leaves the exact native chunks untouched.
            let a = free[0];
            let b = free[1];
            free.set(0, b);
            free.set(1, a);
            let next =
                PhysicalImageBytes1032::admit_native_owner1097(header, free, frames).unwrap();
            Arc::make_mut(&mut descriptor.physical_transition.as_mut().unwrap().relations)[0]
                .bytes = next;
            let delta = encode_graph1096(Arc::new(descriptor.clone()), Some(&prior)).unwrap();
            let full = encode_graph1096(Arc::new(descriptor.clone()), None).unwrap();
            assert_eq!(
                delta.candidate.directory.root_digest(),
                full.candidate.directory.root_digest()
            );
            assert_eq!(delta.candidate.payload_len, full.candidate.payload_len);
            assert!(delta.new_bytes < 1024);
            assert_eq!(
                decode_carried_graph1096(
                    &encode_carried_graph1096(&descriptor, delta.candidate.directory.root_digest())
                        .unwrap()
                )
                .unwrap()
                .0,
                descriptor
            );
            eprintln!(
                "CONT1097_FREE_DELTA n={n} new={} pack={}",
                delta.new_bytes,
                delta.bytes.len()
            );
        }
    }
    #[test]
    fn cont1094_directory_rejects_forged_root_and_forward_predecessor() {
        assert_eq!(
            StorageAeadCodec::sealed_len(canonical_limit1093() + 9 + CARRY_HEADER).unwrap(),
            MAX_RECORD
        );
        let page = b"abcdef";
        let digest = Sha256::digest(page).into();
        let directory =
            PhysicalPageDirectory121::from_sorted_pages1073(&[(METADATA, 0, digest)]).unwrap();
        let mut arena = WriteArena1094::new(None, None);
        let anchor = directory
            .persist_payloads_to_arena1094(None, &mut arena, |_, _| Ok(Some(page.as_slice())))
            .unwrap();
        arena.bytes[..8].copy_from_slice(MAGIC);
        arena.bytes[8..16].copy_from_slice(&2u64.to_le_bytes());
        arena.bytes[16..20].copy_from_slice(&6u32.to_le_bytes());
        arena.bytes[20..24].copy_from_slice(&1u32.to_le_bytes());
        arena.bytes[40..48].copy_from_slice(&anchor.directory.offset.to_le_bytes());
        arena.bytes[48..80].copy_from_slice(&anchor.directory.digest);
        let pack = Pack1094::parse(arena.bytes.clone(), 2).unwrap();
        let end = pack.end();
        let mut packs = Vec::new_in(JournalAllocation);
        packs.push(pack);
        let mut reader = ReadArena1094 {
            packs,
            pos: 0,
            end,
            record_end: 0,
        };
        let mut scratch = JournalBuffer::new_in(JournalAllocation);
        let mut visited = 0;
        visit_authenticated_physical_pages1094(
            &mut reader,
            anchor,
            OBJECT,
            &mut scratch,
            |kind, index, bytes| {
                assert_eq!((kind, index, bytes), (METADATA, 0, page.as_slice()));
                visited += 1;
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(visited, 1);
        let mut bounded = JournalBuffer::new_in(JournalAllocation);
        assert!(
            visit_authenticated_physical_pages1094(
                &mut reader,
                anchor,
                5,
                &mut bounded,
                |_, _, _| Ok(())
            )
            .is_err()
        );
        assert_eq!(bounded.capacity(), 0);
        reader.seek(SeekFrom::Start(end - 1)).unwrap();
        let mut across = [0; 2];
        assert!(reader.read_exact(&mut across).is_err());
        let mut forged = anchor;
        forged.directory.digest[0] ^= 1;
        assert!(
            visit_authenticated_physical_pages1094(
                &mut reader,
                forged,
                OBJECT,
                &mut scratch,
                |_, _, _| Ok(())
            )
            .is_err()
        );
        arena.bytes[24..32].copy_from_slice(&2u64.to_le_bytes());
        assert!(Pack1094::parse(arena.bytes, 2).is_err());
    }
}

#[test]
fn cont1370_native_preimage_counts_before_writing_exact_old_wire() {
    use kernel_model::Value;
    let n = 300 * 1024;
    let lower = Value::Text("p".repeat(n).into());
    let seq = Value::Seq(vec![Value::Unit, lower.clone()].into());
    let slot = kernel_types::StableRowHandle {
        slot: 17,
        generation: 4,
    };
    let entries = [(slot, vec![lower, seq])];
    let one_text = 1 + 4 + n;
    let len = 4 + 8 + 8 + 4 + one_text + 1 + 4 + 1 + one_text;
    let mut oracle = Vec::new();
    oracle.extend(1u32.to_le_bytes());
    oracle.extend(17u64.to_le_bytes());
    oracle.extend(4u64.to_le_bytes());
    oracle.extend(2u32.to_le_bytes());
    for tail in [false, true] {
        if tail {
            oracle.extend([10, 2, 0, 0, 0, 0]);
        }
        oracle.push(4);
        oracle.extend((n as u32).to_le_bytes());
        oracle.resize(oracle.len() + n, b'p');
    }
    assert_eq!(oracle.len(), len);
    assert_eq!(measure_preimage_page1369(Some(&entries), len), Ok(len));
    assert_eq!(
        measure_preimage_page1369(Some(&entries), len - 1),
        Err(CodecError::CollectionTooLarge)
    );
    assert_eq!(measure_preimage_page1369(None, 0), Ok(0));
    let mut buffer = JournalBuffer::new_in(JournalAllocation);
    buffer.try_reserve_exact(len).unwrap();
    encode_preimage_page1369(&mut buffer, Some(&entries)).unwrap();
    assert_eq!(buffer.as_slice(), oracle.as_slice());
    let mut limits = ResidualNativeLimits1113::DEFAULT;
    limits.inspected_bytes = len - 1;
    let mut graph = TypedGraph1096::new(None, Some(limits));
    let material = crate::RowLocalPreimages1095::from_ordered(entries.into_iter()).unwrap();
    assert_eq!(
        graph.replace_preimages(0, None, Some(&material)),
        Err(CodecError::CollectionTooLarge)
    );
    assert!(graph.owned.is_empty() && graph.pages.is_empty() && graph.removed.is_empty());
    println!(
        "CONT1370_RESIDUAL_PREIMAGE n={n} bytes={len} exact_wire=true one_short_before_copy_or_pages=true PASS"
    );
}
