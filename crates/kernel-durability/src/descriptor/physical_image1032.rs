use cfmd_allocator::PhysicalAllocation;
type PhysicalBuffer = Vec<u8, PhysicalAllocation>;
pub type PhysicalFrames1095 =
    kernel_persistent::PersistentVecWithPage<Arc<PhysicalChunkFrame1032>, 32>;
use crate::{
    binary_codec::{BinarySource, Cursor},
    runtime::CodecError,
};
use sha2::{Digest, Sha256};
use std::{borrow::Cow, sync::Arc};

use kernel_persistent::physical_page_directory121::PhysicalPageDirectory121;
const ENVELOPE: usize = 52;
const MAGIC: &[u8; 8] = b"CFMDPHYS";
const VERSION: u32 = 4;
pub type PhysicalFreeSlots1097 = kernel_persistent::PersistentVecWithPage<usize, 32>;

/// One validated, immutable physical chunk. Its digest and slot counts are
/// computed once; COW owners share it across publication epochs.
#[derive(Debug)]
pub struct PhysicalChunkFrame1032 {
    bytes: Box<[u8], PhysicalAllocation>,
    digest: [u8; 32],
    slots: usize,
    live: usize,
}

impl PhysicalChunkFrame1032 {
    pub fn new(bytes: PhysicalBuffer) -> Result<Self, CodecError> {
        let (slots, live) = native_chunk(&bytes).ok_or(CodecError::CollectionTooLarge)?;
        let digest = Sha256::digest(&bytes).into();
        Ok(Self {
            bytes: bytes.into_boxed_slice(),
            digest,
            slots,
            live,
        })
    }
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn len(&self) -> usize {
        self.bytes.len()
    }
    pub(crate) fn digest1033(&self) -> [u8; 32] {
        self.digest
    }
    pub(crate) fn live1097(&self) -> usize {
        self.live
    }
    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }
}

/// A native root owns its ordered descriptor and immutable chunk frames, not
/// a relation-sized byte array. Opaque frames are incremental receipts or
/// explicitly supplied unadmitted lower-level input, never a native fallback.
#[derive(Clone, Debug)]
pub struct PhysicalImageBytes1032 {
    storage: ImageStorage1032,
    len: usize,
}
#[derive(Clone, Debug)]
enum ImageStorage1032 {
    Bytes(Arc<PhysicalBuffer>),
    Native {
        header: Arc<PhysicalBuffer>,
        owner: Arc<dyn PhysicalFrameOwner1095>,
        directory: PhysicalPageDirectory121,
        allocated: usize,
        live: usize,
    },
}
/// Immutable source of native frames. The runtime implements this on a pin of
/// its existing persistent chunk owner; cold admission owns decoded frames in
/// the same persistent vector implementation. No full Arc roster is issued
/// by a live root. The returned frame is authenticated by its bound view.
/// The implementation may initialize a frame lazily or report absence.
pub trait PhysicalFrameOwner1095: std::fmt::Debug + Send + Sync {
    fn len(&self) -> usize;
    fn frame(&self, index: usize) -> Option<&Arc<PhysicalChunkFrame1032>>;
    fn free_len(&self) -> usize;
    fn free_page(&self, index: usize) -> Option<PhysicalFreePage1097>;
}

#[derive(Clone, Debug)]
pub struct PhysicalFreePage1097 {
    bytes: [u8; 256],
    len: usize,
}
impl PhysicalFreePage1097 {
    pub fn from_slots(free: &PhysicalFreeSlots1097, index: usize) -> Option<Self> {
        let start = index.checked_mul(32)?;
        let count = free.len().checked_sub(start)?.min(32);
        if count == 0 {
            return None;
        }
        let mut page = Self {
            bytes: [0; 256],
            len: count * 8,
        };
        for (i, &slot) in free.iter_from(start).take(count).enumerate() {
            page.bytes[i * 8..i * 8 + 8].copy_from_slice(&u64::try_from(slot).ok()?.to_le_bytes());
        }
        Some(page)
    }
    pub fn bytes(&self) -> &[u8] {
        &self.bytes[..self.len]
    }
    fn digest(&self, index: usize) -> [u8; 32] {
        let mut hash = Sha256::new();
        hash.update(b"CFMD/FREE-PAGE/120");
        hash.update((index as u64).to_le_bytes());
        hash.update(((self.len / 8) as u64).to_le_bytes());
        hash.update(self.bytes());
        hash.finalize().into()
    }
    pub fn slots(&self) -> impl Iterator<Item = usize> + '_ {
        // Construction and cold parsing accept only slots representable as usize.
        self.bytes()
            .chunks_exact(8)
            .map(|bytes| u64::from_le_bytes(bytes.try_into().unwrap()) as usize)
    }
}
#[derive(Debug)]
struct ColdFrameOwner1097 {
    frames: PhysicalFrames1095,
    free: PhysicalFreeSlots1097,
}
impl PhysicalFrameOwner1095 for ColdFrameOwner1097 {
    fn len(&self) -> usize {
        self.frames.len()
    }
    fn frame(&self, index: usize) -> Option<&Arc<PhysicalChunkFrame1032>> {
        self.frames.get(index)
    }
    fn free_len(&self) -> usize {
        self.free.len()
    }
    fn free_page(&self, index: usize) -> Option<PhysicalFreePage1097> {
        PhysicalFreePage1097::from_slots(&self.free, index)
    }
}

#[derive(Clone, Copy)]
pub struct PhysicalFreeView1097<'a> {
    owner: &'a dyn PhysicalFrameOwner1095,
    directory: &'a PhysicalPageDirectory121,
    allocated: usize,
    slots: usize,
}
impl PhysicalFreeView1097<'_> {
    pub fn len(self) -> usize {
        self.slots.div_ceil(32)
    }
    pub fn slot_len(self) -> usize {
        self.slots
    }
    pub fn get(self, index: usize) -> Result<PhysicalFreePage1097, CodecError> {
        if index >= self.len() {
            return Err(CodecError::LengthOverflow);
        }
        let page = self
            .owner
            .free_page(index)
            .ok_or(CodecError::LengthOverflow)?;
        if page.len != (self.slots - index * 32).min(32) * 8
            || page.slots().any(|slot| slot >= self.allocated)
            || self.directory.digest_at(1, index as u64) != Some(page.digest(index))
        {
            return Err(CodecError::LengthOverflow);
        }
        Ok(page)
    }
    pub fn iter(self) -> impl Iterator<Item = Result<PhysicalFreePage1097, CodecError>> {
        (0..self.len()).map(move |i| self.get(i))
    }
}

#[derive(Clone, Copy)]
pub struct PhysicalFrameView1095<'a> {
    owner: &'a dyn PhysicalFrameOwner1095,
    directory: &'a PhysicalPageDirectory121,
    allocated: usize,
    start: usize,
    end: usize,
}
impl<'a> PhysicalFrameView1095<'a> {
    pub fn len(self) -> usize {
        self.end - self.start
    }
    pub fn is_empty(self) -> bool {
        self.start == self.end
    }
    pub fn get(self, index: usize) -> Result<&'a Arc<PhysicalChunkFrame1032>, CodecError> {
        if index >= self.len() {
            return Err(CodecError::LengthOverflow);
        }
        let i = self.start + index;
        let frame = self.owner.frame(i).ok_or(CodecError::LengthOverflow)?;
        let slots = self
            .allocated
            .checked_sub(i.checked_mul(32).ok_or(CodecError::LengthOverflow)?)
            .ok_or(CodecError::LengthOverflow)?
            .min(32);
        if frame.slots != slots || self.directory.digest_at(2, i as u64) != Some(frame.digest) {
            return Err(CodecError::LengthOverflow);
        }
        Ok(frame)
    }
    pub fn iter(
        self,
    ) -> impl ExactSizeIterator<Item = Result<&'a Arc<PhysicalChunkFrame1032>, CodecError>>
    + DoubleEndedIterator
    + 'a {
        (0..self.len()).map(move |i| self.get(i))
    }
    pub fn chunks(self, size: usize) -> impl Iterator<Item = Self> + 'a {
        assert!(size > 0);
        (self.start..self.end).step_by(size).map(move |start| Self {
            start,
            end: start.saturating_add(size).min(self.end),
            ..self
        })
    }
}

impl From<Vec<u8>> for PhysicalImageBytes1032 {
    fn from(bytes: Vec<u8>) -> Self {
        Self {
            len: bytes.len(),
            storage: ImageStorage1032::Bytes(Arc::new(PhysicalAllocation::adopt(bytes))),
        }
    }
}

struct Frame<'a> {
    bytes: &'a [u8],
    at: usize,
}
impl<'a> Frame<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let end = self.at.checked_add(n)?;
        let bytes = self.bytes.get(self.at..end)?;
        self.at = end;
        Some(bytes)
    }
    fn byte(&mut self) -> Option<u8> {
        Some(self.take(1)?[0])
    }
    fn len(&mut self) -> Option<usize> {
        usize::try_from(u64::from_le_bytes(self.take(8)?.try_into().ok()?)).ok()
    }
    fn id(&mut self) -> Option<()> {
        self.row_id1106().map(|_| ())
    }
    fn row_id1106(&mut self) -> Option<Option<kernel_types::StableRowHandle>> {
        match self.byte()? {
            0 => Some(None),
            1 => Some(Some(kernel_types::StableRowHandle {
                slot: self.len()?,
                generation: u64::from_le_bytes(self.take(8)?.try_into().ok()?),
            })),
            _ => None,
        }
    }
    fn flag(&mut self) -> Option<()> {
        (self.byte()? <= 1).then_some(())
    }
    fn codec(&mut self) -> Option<()> {
        (1..=3).contains(&self.byte()?).then_some(())
    }
}
struct NativeHeader1095 {
    allocated: usize,
    live: usize,
    count: usize,
    free: usize,
    metadata_digest: [u8; 32],
    external: bool,
    head: Option<kernel_types::StableRowHandle>,
    tail: Option<kernel_types::StableRowHandle>,
}
/// The v4 envelope commits the actual typed physical directory, not SHA of a
/// flat descriptor roster. Reconstruct its metadata/free-page commitments
/// independently from the canonical envelope fields.
fn native_header(header: &[u8]) -> Option<NativeHeader1095> {
    let mut rd = Frame {
        bytes: header,
        at: 0,
    };
    if rd.take(8)? != MAGIC || rd.take(4)? != VERSION.to_le_bytes() {
        return None;
    }
    rd.take(40)?;
    let columns = rd.len()?;
    if columns > header.len().saturating_sub(rd.at) {
        return None;
    }
    let shape_start = rd.at;
    for _ in 0..columns {
        match rd.byte()? {
            0..=5 => (),
            6 | 7 => {
                rd.take(16)?;
            }
            _ => return None,
        }
    }
    let shape_end = rd.at;
    let allocated = rd.len()?;
    let live = rd.len()?;
    let flags = rd.at;
    rd.flag()?;
    let external = match rd.byte()? {
        0 => false,
        1 => true,
        _ => return None,
    };
    rd.codec()?;
    let ids = rd.at;
    let head = rd.row_id1106()?;
    let tail = rd.row_id1106()?;
    let ids_end = rd.at;
    let free = rd.len()?;
    if live > allocated || free != allocated - live {
        return None;
    }
    let count = rd.len()?;
    if count != allocated.div_ceil(32) || rd.at != header.len() {
        return None;
    }
    let mut hash = Sha256::new();
    hash.update(b"CFMD/ROOT-META/120");
    for number in [columns, columns, allocated, live, count, free] {
        hash.update(u64::try_from(number).ok()?.to_le_bytes());
    }
    hash.update(&header[flags..ids]);
    hash.update(&header[shape_start..shape_end]);
    hash.update(&header[ids..ids_end]);
    Some(NativeHeader1095 {
        allocated,
        live,
        count,
        free,
        metadata_digest: hash.finalize().into(),
        external,
        head,
        tail,
    })
}
impl NativeHeader1095 {
    fn page_count(&self) -> Option<usize> {
        1usize
            .checked_add(self.free.div_ceil(32))?
            .checked_add(self.count)
    }
}
fn native_chunk(frame: &[u8]) -> Option<(usize, usize)> {
    let mut rd = Frame {
        bytes: frame,
        at: 0,
    };
    rd.codec()?;
    let count = rd.len()?;
    if !(1..=32).contains(&count) {
        return None;
    }
    let mut live = 0;
    for _ in 0..count {
        rd.take(8)?;
        rd.id()?;
        rd.id()?;
        match rd.byte()? {
            0 => (),
            1 => live += 1,
            _ => return None,
        }
    }
    let values = rd.len()?;
    rd.take(values)?;
    (rd.at == frame.len()).then_some((count, live))
}
/// Bounded reader for one C188/WAL frame. It never consumes the next field,
/// and only allocates the root/index and the individual declared chunks.
struct ImageReader<'a, S: BinarySource> {
    input: &'a mut S,
    remaining: usize,
}
impl<S: BinarySource> ImageReader<'_, S> {
    fn read(&mut self, out: &mut [u8]) -> Result<(), &'static str> {
        self.remaining = self
            .remaining
            .checked_sub(out.len())
            .ok_or("truncated native image")?;
        self.input.read_exact_into(out)
    }
    fn take(&mut self, n: usize) -> Result<PhysicalBuffer, &'static str> {
        if n > self.remaining {
            return Err("truncated native image");
        }
        let mut bytes = PhysicalBuffer::new_in(PhysicalAllocation);
        bytes
            .try_reserve_exact(n)
            .map_err(|_| "native image allocation failed")?;
        bytes.resize(n, 0);
        self.read(&mut bytes)?;
        Ok(bytes)
    }
    fn append(&mut self, out: &mut PhysicalBuffer, n: usize) -> Result<(), &'static str> {
        if n > self.remaining {
            return Err("truncated native image");
        }
        let start = out.len();
        let end = start.checked_add(n).ok_or("native image length overflow")?;
        out.try_reserve(n)
            .map_err(|_| "native image allocation failed")?;
        out.resize(end, 0);
        self.read(&mut out[start..])
    }
    fn byte(&mut self, header: &mut PhysicalBuffer) -> Result<u8, &'static str> {
        let mut b = [0];
        self.read(&mut b)?;
        header.push(b[0]);
        Ok(b[0])
    }
    fn size(&mut self, header: &mut PhysicalBuffer) -> Result<usize, &'static str> {
        let mut b = [0; 8];
        self.read(&mut b)?;
        header.extend_from_slice(&b);
        usize::try_from(u64::from_le_bytes(b)).map_err(|_| "native image length overflow")
    }
    fn id(&mut self, header: &mut PhysicalBuffer) -> Result<(), &'static str> {
        match self.byte(header)? {
            0 => Ok(()),
            1 => self.append(header, 16),
            _ => Err("invalid native row id"),
        }
    }
    fn chunk1095(&mut self) -> Result<PhysicalBuffer, &'static str> {
        let mut prefix = [0u8; 9 + 32 * (8 + 17 + 17 + 1) + 8];
        self.read(&mut prefix[..9])?;
        let slots = usize::try_from(u64::from_le_bytes(prefix[1..9].try_into().unwrap()))
            .map_err(|_| "native chunk slots overflow")?;
        if !(1..=3).contains(&prefix[0]) || !(1..=32).contains(&slots) {
            return Err("invalid native chunk shape");
        }
        let mut at = 9;
        for _ in 0..slots {
            self.read(&mut prefix[at..at + 8])?;
            at += 8;
            for _ in 0..2 {
                self.read(&mut prefix[at..at + 1])?;
                let flag = prefix[at];
                at += 1;
                match flag {
                    0 => {}
                    1 => {
                        self.read(&mut prefix[at..at + 16])?;
                        at += 16;
                    }
                    _ => return Err("invalid native chunk id"),
                }
            }
            self.read(&mut prefix[at..at + 1])?;
            if prefix[at] > 1 {
                return Err("invalid native chunk occupancy");
            }
            at += 1;
        }
        self.read(&mut prefix[at..at + 8])?;
        let values = usize::try_from(u64::from_le_bytes(prefix[at..at + 8].try_into().unwrap()))
            .map_err(|_| "native chunk value length overflow")?;
        at += 8;
        if values > self.remaining {
            return Err("truncated native chunk values");
        }
        let total = at
            .checked_add(values)
            .ok_or("native chunk frame length overflow")?;
        let mut bytes = PhysicalBuffer::new_in(PhysicalAllocation);
        bytes
            .try_reserve_exact(total)
            .map_err(|_| "native chunk allocation failed")?;
        bytes.extend_from_slice(&prefix[..at]);
        bytes.resize(total, 0);
        self.read(&mut bytes[at..])?;
        Ok(bytes)
    }
}

pub struct OpaqueNativeParse1412<'a> {
    bytes: &'a [u8],
    header_end: usize,
    meta: NativeHeader1095,
    requested: usize,
    chunk_backing: usize,
}
impl OpaqueNativeParse1412<'_> {
    pub fn requested_layout(&self) -> usize {
        self.requested
    }
    pub fn chunk_backing_layout(&self) -> usize {
        self.chunk_backing
    }
    pub fn parse(self) -> Result<PhysicalImageBytes1032, &'static str> {
        let mut header = PhysicalBuffer::new_in(PhysicalAllocation);
        header
            .try_reserve_exact(self.header_end)
            .map_err(|_| "opaque native header allocation failed")?;
        header.extend_from_slice(&self.bytes[..self.header_end]);
        let payload = &self.bytes[self.header_end..];
        let mut cursor = Cursor::new(payload);
        let rd = ImageReader {
            input: &mut cursor,
            remaining: payload.len(),
        };
        PhysicalImageBytes1032::decode_native_body1412(rd, header, self.meta, self.bytes.len())
    }
}

impl PhysicalImageBytes1032 {
    /// This does not substitute byte equality, proof, or a hash comparison.
    /// Both images are identical pins of the same original native owner.
    pub fn shares_exact_native_owner1565(&self, other: &Self) -> bool {
        match (&self.storage, &other.storage) {
            (
                ImageStorage1032::Native {
                    header: h,
                    owner: o,
                    directory: d,
                    allocated: a,
                    live: l,
                },
                ImageStorage1032::Native {
                    header: hh,
                    owner: oo,
                    directory: dd,
                    allocated: aa,
                    live: ll,
                },
            ) => {
                self.len == other.len
                    && a == aa
                    && l == ll
                    && Arc::ptr_eq(h, hh)
                    && Arc::ptr_eq(o, oo)
                    && d.shares_issued_root1565(dd)
            }
            _ => false,
        }
    }

    /// Bind the existing immutable native commitment. Access to each frame is
    /// fallible and authenticated against its directory leaf; cold admission
    /// independently checks the entire image, including aggregate geometry.
    pub fn from_native_commitment1097(
        mut header: PhysicalBuffer,
        owner: Arc<dyn PhysicalFrameOwner1095>,
        directory: &PhysicalPageDirectory121,
        len: usize,
    ) -> Result<Self, CodecError> {
        let invalid = || CodecError::LengthOverflow;
        let metadata = native_header(&header).ok_or_else(invalid)?;
        if metadata.count != owner.len()
            || metadata.free != owner.free_len()
            || metadata.page_count() != Some(directory.page_count1095())
            || len
                < header
                    .len()
                    .checked_add(metadata.free.checked_mul(8).ok_or_else(invalid)?)
                    .ok_or_else(invalid)?
            || directory.digest_at(0, 0) != Some(metadata.metadata_digest)
        {
            return Err(invalid());
        }
        let allocated = metadata.allocated;
        let live = metadata.live;
        header[12..20].copy_from_slice(
            &u64::try_from(len - ENVELOPE)
                .map_err(|_| invalid())?
                .to_le_bytes(),
        );
        header[20..ENVELOPE].copy_from_slice(&directory.root_digest());
        Ok(Self {
            len,
            storage: ImageStorage1032::Native {
                header: Arc::new(header),
                owner,
                directory: directory.clone(),
                allocated,
                live,
            },
        })
    }

    /// Independent full admission of a cold frame owner, without a prior commitment.
    pub fn admit_native_owner1097(
        mut header: PhysicalBuffer,
        free: PhysicalFreeSlots1097,
        frames: PhysicalFrames1095,
    ) -> Result<Self, CodecError> {
        let invalid = || CodecError::CollectionTooLarge;
        let metadata = native_header(&header).ok_or_else(invalid)?;
        if metadata.count != frames.len() || metadata.free != free.len() {
            return Err(invalid());
        }
        let mut pages = Vec::new_in(PhysicalAllocation);
        pages
            .try_reserve_exact(metadata.page_count().ok_or_else(invalid)?)
            .map_err(|_| invalid())?;
        pages.push((0, 0, metadata.metadata_digest));
        for i in 0..free.len().div_ceil(32) {
            let page = PhysicalFreePage1097::from_slots(&free, i).ok_or_else(invalid)?;
            if page.slots().any(|s| s >= metadata.allocated) {
                return Err(invalid());
            }
            pages.push((1, i as u64, page.digest(i)));
        }
        let mut len = header
            .len()
            .checked_add(free.len().checked_mul(8).ok_or_else(invalid)?)
            .ok_or_else(invalid)?;
        let mut live = 0usize;
        for (i, chunk) in frames.iter().enumerate() {
            if chunk.slots != (metadata.allocated - i * 32).min(32) {
                return Err(invalid());
            }
            live = live.checked_add(chunk.live).ok_or_else(invalid)?;
            len = len.checked_add(chunk.len()).ok_or_else(invalid)?;
            pages.push((2, i as u64, chunk.digest));
        }
        if live != metadata.live {
            return Err(invalid());
        }
        let allocated = metadata.allocated;
        let directory =
            PhysicalPageDirectory121::from_sorted_pages1073(&pages).ok_or_else(invalid)?;
        header[12..20].copy_from_slice(
            &u64::try_from(len - ENVELOPE)
                .map_err(|_| invalid())?
                .to_le_bytes(),
        );
        header[20..ENVELOPE].copy_from_slice(&directory.root_digest());
        Ok(Self {
            len,
            storage: ImageStorage1032::Native {
                header: Arc::new(header),
                owner: Arc::new(ColdFrameOwner1097 { frames, free }),
                directory,
                allocated,
                live,
            },
        })
    }

    pub(crate) fn from_typed_frames1096(
        header: PhysicalBuffer,
        free: PhysicalFreeSlots1097,
        frames: PhysicalFrames1095,
        len: usize,
    ) -> Result<Self, &'static str> {
        let envelope: [u8; ENVELOPE] = header
            .get(..ENVELOPE)
            .ok_or("truncated physical metadata")?
            .try_into()
            .unwrap();
        let image = Self::admit_native_owner1097(header, free, frames)
            .map_err(|_| "invalid typed physical root")?;
        if image.len != len || image.native_metadata().unwrap()[..ENVELOPE] != envelope {
            return Err("typed physical root commitment or length mismatch");
        }
        Ok(image)
    }
    pub(crate) fn decode_frame(
        cursor: &mut impl BinarySource,
        len: usize,
    ) -> Result<Self, &'static str> {
        if u64::try_from(len).map_err(|_| "native image length overflow")? > cursor.remaining() {
            return Err("truncated native image");
        }
        let mut rd = ImageReader {
            input: cursor,
            remaining: len,
        };
        let mut header = rd.take(len.min(8))?;
        if header.as_slice() != MAGIC {
            let remaining = rd.remaining;
            rd.append(&mut header, remaining)?;
            return Ok(Self {
                len,
                storage: ImageStorage1032::Bytes(Arc::new(header)),
            });
        }
        rd.append(&mut header, 44)?;
        if header[8..12] != VERSION.to_le_bytes() {
            return Err("unsupported native physical image version");
        }
        let body = usize::try_from(u64::from_le_bytes(header[12..20].try_into().unwrap()))
            .map_err(|_| "native image length overflow")?;
        if body != len - ENVELOPE {
            return Err("invalid native physical image length");
        }
        let columns = rd.size(&mut header)?;
        if columns > rd.remaining {
            return Err("invalid native physical shape");
        }
        for _ in 0..columns {
            match rd.byte(&mut header)? {
                0..=5 => (),
                6 | 7 => rd.append(&mut header, 16)?,
                _ => return Err("invalid native physical shape"),
            }
        }
        rd.size(&mut header)?;
        rd.size(&mut header)?;
        rd.append(&mut header, 3)?;
        rd.id(&mut header)?;
        rd.id(&mut header)?;
        rd.size(&mut header)?;
        rd.size(&mut header)?;
        let metadata = native_header(&header).ok_or("invalid native physical root")?;
        Self::decode_native_body1412(rd, header, metadata, len)
    }

    fn decode_native_body1412(
        mut rd: ImageReader<'_, impl BinarySource>,
        header: PhysicalBuffer,
        metadata: NativeHeader1095,
        len: usize,
    ) -> Result<Self, &'static str> {
        // Ordered free pages precede self-delimiting chunks in the portable image.
        let free_bytes = metadata
            .free
            .checked_mul(8)
            .ok_or("native free length overflow")?;
        if free_bytes > rd.remaining || metadata.count > (rd.remaining - free_bytes) / 21 {
            return Err("invalid native page count");
        }
        let mut pages = Vec::new_in(PhysicalAllocation);
        pages
            .try_reserve_exact(metadata.page_count().ok_or("native page count overflow")?)
            .map_err(|_| "native directory allocation failed")?;
        pages.push((0, 0, metadata.metadata_digest));
        let mut free = PhysicalFreeSlots1097::default();
        for i in 0..metadata.free.div_ceil(32) {
            let count = (metadata.free - i * 32).min(32);
            let mut page = PhysicalFreePage1097 {
                bytes: [0; 256],
                len: count * 8,
            };
            rd.read(&mut page.bytes[..page.len])?;
            for bytes in page.bytes().chunks_exact(8) {
                let slot = usize::try_from(u64::from_le_bytes(bytes.try_into().unwrap()))
                    .map_err(|_| "native free slot overflow")?;
                if slot >= metadata.allocated {
                    return Err("invalid native free slot");
                }
                free.push(slot);
            }
            pages.push((1, i as u64, page.digest(i)));
        }
        let mut chunks = PhysicalFrames1095::default();
        let mut live = 0usize;
        for i in 0..metadata.count {
            let bytes = rd.chunk1095()?;
            let frame =
                PhysicalChunkFrame1032::new(bytes).map_err(|_| "invalid native physical chunk")?;
            if frame.slots != (metadata.allocated - i * 32).min(32) {
                return Err("native physical chunk slot count mismatch");
            }
            live = live
                .checked_add(frame.live)
                .ok_or("native live count overflow")?;
            pages.push((2, i as u64, frame.digest));
            chunks.push(Arc::new(frame));
        }
        if live != metadata.live || rd.remaining != 0 {
            return Err("native physical image count or trailing bytes mismatch");
        }
        let allocated = metadata.allocated;
        let directory = PhysicalPageDirectory121::from_sorted_pages1073(&pages)
            .ok_or("invalid native directory geometry")?;
        if header[20..ENVELOPE] != directory.root_digest() {
            return Err("invalid native physical directory root digest");
        }
        Ok(Self {
            len,
            storage: ImageStorage1032::Native {
                header: Arc::new(header),
                owner: Arc::new(ColdFrameOwner1097 {
                    frames: chunks,
                    free,
                }),
                directory,
                allocated,
                live,
            },
        })
    }

    /// Only for a native owner not yet admitted by the wire decoder. Before
    /// any copies, exact borrowed frame geometry yields an upper requested
    /// layout that includes native owner plus directory staging while decoded
    /// physical cells may coexist. No second decoder or authority is issued.
    pub fn plan_opaque_native1412(
        &self,
    ) -> Result<Option<OpaqueNativeParse1412<'_>>, &'static str> {
        let ImageStorage1032::Bytes(bytes) = &self.storage else {
            return Ok(None);
        };
        use std::{alloc::Layout, sync::atomic::AtomicUsize};
        let shape = || "invalid opaque native header geometry";
        let alloc = || "opaque native requested layout overflow";
        let mut frame = Frame { bytes, at: 0 };
        if frame.take(8).ok_or_else(shape)? != MAGIC
            || frame.take(4).ok_or_else(shape)? != VERSION.to_le_bytes()
        {
            return Err(shape());
        }
        let body = frame.len().ok_or_else(shape)?;
        if body.checked_add(ENVELOPE) != Some(bytes.len()) {
            return Err(shape());
        }
        frame.take(32).ok_or_else(shape)?;
        let columns = frame.len().ok_or_else(shape)?;
        if columns > bytes.len().saturating_sub(frame.at) {
            return Err(shape());
        }
        for _ in 0..columns {
            match frame.byte().ok_or_else(shape)? {
                0..=5 => (),
                6 | 7 => {
                    frame.take(16).ok_or_else(shape)?;
                }
                _ => return Err(shape()),
            }
        }
        frame.len().ok_or_else(shape)?;
        frame.len().ok_or_else(shape)?;
        frame.flag().ok_or_else(shape)?;
        frame.flag().ok_or_else(shape)?;
        frame.codec().ok_or_else(shape)?;
        frame.id().ok_or_else(shape)?;
        frame.id().ok_or_else(shape)?;
        frame.len().ok_or_else(shape)?;
        frame.len().ok_or_else(shape)?;
        let header_end = frame.at;
        let meta = native_header(&bytes[..header_end]).ok_or_else(shape)?;
        let free = meta.free.checked_mul(8).ok_or_else(alloc)?;
        let left = bytes
            .len()
            .checked_sub(header_end)
            .and_then(|n| n.checked_sub(free))
            .ok_or_else(shape)?;
        if meta.count > left / 21 {
            return Err(shape());
        }
        let pages = meta.page_count().ok_or_else(alloc)?;
        fn arc_layout<T>() -> Option<usize> {
            Some(
                Layout::new::<(AtomicUsize, AtomicUsize)>()
                    .extend(Layout::new::<T>())
                    .ok()?
                    .0
                    .pad_to_align()
                    .size(),
            )
        }
        // Once the header plus exact chunk byte buffers are owned, all
        // directory index pages overlap the temporary sorted digest roster.
        // Unique radix append never copies any old node onto its own path.
        let frame_arcs = arc_layout::<PhysicalChunkFrame1032>()
            .and_then(|sz| sz.checked_mul(meta.count))
            .ok_or_else(alloc)?;
        let chunk_backing = left.checked_add(frame_arcs).ok_or_else(alloc)?;
        let components = [
            bytes.len() - free,
            Layout::array::<(u8, u64, [u8; 32])>(pages)
                .map_err(|_| alloc())?
                .size(),
            PhysicalPageDirectory121::sorted_bulk_layout_upper1396(pages).ok_or_else(alloc)?,
            PhysicalFrames1095::owned_bulk_layout1396(meta.count).ok_or_else(alloc)?,
            PhysicalFreeSlots1097::owned_bulk_layout1396(meta.free).ok_or_else(alloc)?,
            frame_arcs,
            arc_layout::<PhysicalBuffer>().ok_or_else(alloc)?,
            arc_layout::<ColdFrameOwner1097>().ok_or_else(alloc)?,
        ];
        let requested = components
            .into_iter()
            .try_fold(0usize, usize::checked_add)
            .ok_or_else(alloc)?;
        Ok(Some(OpaqueNativeParse1412 {
            bytes,
            header_end,
            meta,
            requested,
            chunk_backing,
        }))
    }

    pub fn parse_serialized(bytes: &[u8]) -> Result<Self, &'static str> {
        Self::decode_frame(&mut Cursor::new(bytes), bytes.len())
    }
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    pub fn native_frames(&self) -> Option<(&[u8], PhysicalFrameView1095<'_>)> {
        match &self.storage {
            ImageStorage1032::Native {
                header,
                owner,
                directory,
                allocated,
                ..
            } => Some((
                header,
                PhysicalFrameView1095 {
                    owner: owner.as_ref(),
                    directory,
                    allocated: *allocated,
                    start: 0,
                    end: allocated.div_ceil(32),
                },
            )),
            ImageStorage1032::Bytes(_) => None,
        }
    }
    pub fn native_free1097(&self) -> Option<PhysicalFreeView1097<'_>> {
        match &self.storage {
            ImageStorage1032::Native {
                owner,
                directory,
                allocated,
                live,
                ..
            } => Some(PhysicalFreeView1097 {
                owner: owner.as_ref(),
                directory,
                allocated: *allocated,
                slots: allocated - live,
            }),
            _ => None,
        }
    }
    pub fn native_metadata(&self) -> Option<&[u8]> {
        match &self.storage {
            ImageStorage1032::Native { header, .. } => Some(header.as_slice()),
            ImageStorage1032::Bytes(_) => None,
        }
    }
    pub fn native_directory1095(&self) -> Option<&PhysicalPageDirectory121> {
        match &self.storage {
            ImageStorage1032::Native { directory, .. } => Some(directory),
            _ => None,
        }
    }
    pub(crate) fn native_live1097(&self) -> Option<usize> {
        match &self.storage {
            ImageStorage1032::Native { live, .. } => Some(*live),
            _ => None,
        }
    }

    /// Exact requested layout of the dense independent FIFO verifier.
    /// Both counts are verified against the already decoded native geometry.
    pub fn private_query_placement_layout1348(
        &self,
        frontier: usize,
        live: usize,
    ) -> Result<(usize, usize), &'static str> {
        use kernel_types::StableRowHandle;
        let invalid = "invalid private Query placement layout";
        let header = self.native_metadata().ok_or(invalid)?;
        let meta = native_header(header).ok_or(invalid)?;
        if meta.external || meta.allocated != frontier || meta.live != live {
            return Err(invalid);
        }
        Ok((
            std::alloc::Layout::array::<PrivateQuerySlot1348>(frontier)
                .map_err(|_| invalid)?
                .size(),
            std::alloc::Layout::array::<StableRowHandle>(live)
                .map_err(|_| invalid)?
                .size(),
        ))
    }

    /// Cold proof of nonlinear Query placement: all private births use fresh
    /// generation-zero slots. The committed FIFO determines logical rank;
    /// retired slots stay free until cutover. No row payload is decoded here.
    pub fn private_query_placement1106(
        &self,
        frontier: usize,
    ) -> Result<Vec<kernel_types::StableRowHandle>, &'static str> {
        use kernel_types::StableRowHandle;
        let invalid = "invalid private Query physical placement";
        let (header, frames) = self.native_frames().ok_or(invalid)?;
        let meta = native_header(header).ok_or(invalid)?;
        if meta.external || meta.allocated != frontier {
            return Err(invalid);
        }
        let mut slots = Vec::<PrivateQuerySlot1348, _>::new_in(cfmd_allocator::MetadataAllocation);
        slots
            .try_reserve_exact(meta.allocated)
            .map_err(|_| invalid)?;
        for frame in frames.iter() {
            let frame = frame.map_err(|_| invalid)?;
            let mut rd = Frame {
                bytes: frame.bytes(),
                at: 0,
            };
            rd.codec().ok_or(invalid)?;
            let n = rd.len().ok_or(invalid)?;
            for _ in 0..n {
                let generation = u64::from_le_bytes(rd.take(8).ok_or(invalid)?.try_into().unwrap());
                let previous = rd.row_id1106().ok_or(invalid)?;
                let next = rd.row_id1106().ok_or(invalid)?;
                let live = match rd.byte().ok_or(invalid)? {
                    1 if generation == 0 => true,
                    0 if generation == 1 && previous.is_none() && next.is_none() => false,
                    _ => return Err(invalid),
                };
                slots.push((live, previous, next, false));
            }
        }
        if slots.len() != meta.allocated {
            return Err(invalid);
        }
        for page in self.native_free1097().ok_or(invalid)?.iter() {
            for slot in page.map_err(|_| invalid)?.slots() {
                let entry = slots.get_mut(slot).ok_or(invalid)?;
                if entry.0 || entry.3 {
                    return Err(invalid);
                }
                entry.3 = true;
            }
        }
        let mut order = Vec::new();
        order.try_reserve_exact(meta.live).map_err(|_| invalid)?;
        let mut cursor = meta.head;
        let mut previous = None;
        while let Some(h) = cursor {
            if h.generation != 0 || order.len() >= meta.live {
                return Err(invalid);
            }
            let entry = slots.get_mut(h.slot).ok_or(invalid)?;
            if !entry.0 || entry.3 || entry.1 != previous {
                return Err(invalid);
            }
            entry.3 = true;
            cursor = entry.2;
            previous = Some(h);
            order.push(h);
        }
        if order.len() != meta.live || previous != meta.tail || slots.iter().any(|s| !s.3) {
            return Err(invalid);
        }
        Ok(order)
    }

    /// Full portable emission verifies every frame and aggregate length/mass.
    /// Migration staging instead verifies the aggregate from authenticated edits.
    pub fn visit_segments1097(
        &self,
        mut visit: impl FnMut(&[u8]) -> Result<(), CodecError>,
    ) -> Result<(), CodecError> {
        match &self.storage {
            ImageStorage1032::Bytes(bytes) => visit(bytes),
            ImageStorage1032::Native { header, live, .. } => {
                let (_, frames) = self.native_frames().ok_or(CodecError::LengthOverflow)?;
                let mut size = header.len();
                let mut mass = 0usize;
                visit(header)?;
                for page in self
                    .native_free1097()
                    .ok_or(CodecError::LengthOverflow)?
                    .iter()
                {
                    let page = page?;
                    size = size
                        .checked_add(page.bytes().len())
                        .ok_or(CodecError::LengthOverflow)?;
                    if size > self.len {
                        return Err(CodecError::LengthOverflow);
                    }
                    visit(page.bytes())?;
                }
                for frame in frames.iter() {
                    let frame = frame?;
                    size = size
                        .checked_add(frame.len())
                        .ok_or(CodecError::LengthOverflow)?;
                    mass = mass
                        .checked_add(frame.live)
                        .ok_or(CodecError::LengthOverflow)?;
                    if size > self.len || mass > *live {
                        return Err(CodecError::LengthOverflow);
                    }
                    visit(frame.bytes())?;
                }
                if size != self.len || mass != *live {
                    return Err(CodecError::LengthOverflow);
                }
                Ok(())
            }
        }
    }
    /// Native identity is the committed header and directory, not the cache
    /// population or availability of the lazy frame source. A raw input
    /// is never allowed to claim a native digest merely from its header.
    pub fn update_hash(&self, hash: &mut Sha256) {
        if let Some((header, _)) = self.native_frames() {
            hash.update([1]);
            hash.update(&header[20..ENVELOPE]);
            return;
        }
        let ImageStorage1032::Bytes(raw) = &self.storage else {
            unreachable!()
        };
        if raw.starts_with(MAGIC) {
            if let Ok(native) = Self::parse_serialized(raw) {
                if native.native_frames().is_some() {
                    native.update_hash(hash);
                    return;
                }
            }
        }
        hash.update([0]);
        hash.update(Sha256::digest(raw.as_slice()));
    }
    pub fn starts_with(&self, prefix: &[u8]) -> bool {
        match &self.storage {
            ImageStorage1032::Bytes(bytes) => bytes.starts_with(prefix),
            ImageStorage1032::Native { header, .. } if prefix.len() <= header.len() => {
                header.starts_with(prefix)
            }
            _ => self.to_vec().is_ok_and(|bytes| bytes.starts_with(prefix)),
        }
    }
    pub fn contiguous(&self) -> Result<Cow<'_, [u8]>, CodecError> {
        match &self.storage {
            ImageStorage1032::Bytes(bytes) => Ok(Cow::Borrowed(bytes)),
            ImageStorage1032::Native { .. } => self.to_vec().map(Cow::Owned),
        }
    }
    pub fn to_vec(&self) -> Result<Vec<u8>, CodecError> {
        let mut bytes = Vec::new();
        bytes
            .try_reserve_exact(self.len)
            .map_err(|_| CodecError::CollectionTooLarge)?;
        self.visit_segments1097(|part| {
            bytes.extend_from_slice(part);
            Ok(())
        })?;
        Ok(bytes)
    }
}
impl PartialEq for PhysicalImageBytes1032 {
    fn eq(&self, other: &Self) -> bool {
        if self.len != other.len {
            return false;
        }
        match (&self.storage, &other.storage) {
            (
                ImageStorage1032::Native {
                    header: a,
                    directory: ad,
                    ..
                },
                ImageStorage1032::Native {
                    header: b,
                    directory: bd,
                    ..
                },
            ) => a == b && ad.root_digest() == bd.root_digest(),
            (ImageStorage1032::Bytes(a), ImageStorage1032::Bytes(b)) => Arc::ptr_eq(a, b) || a == b,
            (ImageStorage1032::Bytes(flat), ImageStorage1032::Native { .. }) => {
                Self::parse_serialized(flat)
                    .is_ok_and(|parsed| parsed.native_frames().is_some() && parsed == *other)
            }
            (ImageStorage1032::Native { .. }, ImageStorage1032::Bytes(_)) => other == self,
        }
    }
}

impl Eq for PhysicalImageBytes1032 {}

// The live/free bit and original physical FIFO links used by the verifier.
type PrivateQuerySlot1348 = (
    bool,
    Option<kernel_types::StableRowHandle>,
    Option<kernel_types::StableRowHandle>,
    bool,
);
