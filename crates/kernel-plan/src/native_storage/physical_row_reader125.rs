use std::io::{Read, Seek};

use super::*;
use super::physical_page_directory121::{
    read_authenticated_physical_page124, PhysicalDirectoryDiskError122,
    PhysicalPayloadRootAnchor124,
};

use PhysicalDirectoryDiskError122::{InvalidAnchor, InvalidNode};

struct PageCursor125<'a> {
    bytes: &'a [u8],
    position: usize,
}

impl<'a> PageCursor125<'a> {
    fn new(bytes: &'a [u8], magic: &[u8]) -> Result<Self, PhysicalDirectoryDiskError122> {
        if !bytes.starts_with(magic) { return Err(InvalidNode); }
        Ok(Self { bytes, position: magic.len() })
    }

    fn take(&mut self, count: usize) -> Result<&'a [u8], PhysicalDirectoryDiskError122> {
        let end = self.position.checked_add(count).ok_or(InvalidNode)?;
        let value = self.bytes.get(self.position..end).ok_or(InvalidNode)?;
        self.position = end;
        Ok(value)
    }

    fn byte(&mut self) -> Result<u8, PhysicalDirectoryDiskError122> { Ok(self.take(1)?[0]) }

    fn boolean(&mut self) -> Result<bool, PhysicalDirectoryDiskError122> {
        match self.byte()? { 0 => Ok(false), 1 => Ok(true), _ => Err(InvalidNode) }
    }

    fn number(&mut self) -> Result<u64, PhysicalDirectoryDiskError122> {
        Ok(u64::from_le_bytes(self.take(8)?.try_into().map_err(|_| InvalidNode)?))
    }

    fn usize(&mut self) -> Result<usize, PhysicalDirectoryDiskError122> {
        usize::try_from(self.number()?).map_err(|_| InvalidNode)
    }

    fn id(&mut self, allocated: usize) -> Result<Option<PhysicalRowId>, PhysicalDirectoryDiskError122> {
        if !self.boolean()? { return Ok(None); }
        let slot = self.usize()?;
        let generation = self.number()?;
        if slot >= allocated { return Err(InvalidNode); }
        Ok(Some(PhysicalRowId { slot, generation }))
    }

    fn finish(&self) -> Result<(), PhysicalDirectoryDiskError122> {
        if self.position == self.bytes.len() { Ok(()) } else { Err(InvalidNode) }
    }
}

#[derive(Clone, Debug)]
struct RootMetadata125 {
    allocated: usize,
    live: usize,
    chunks: usize,
    external: bool,
    shapes: Vec<(u8, Option<u128>)>,
}

impl RootMetadata125 {
    fn decode(bytes: &[u8]) -> Result<Self, PhysicalDirectoryDiskError122> {
        let mut cursor = PageCursor125::new(bytes, b"CFMD/ROOT-META/120")?;
        let columns = cursor.usize()?;
        let shapes = cursor.usize()?;
        let allocated = cursor.usize()?;
        let live = cursor.usize()?;
        let chunks = cursor.usize()?;
        let free = cursor.usize()?;
        let append_order = cursor.boolean()?;
        let external = cursor.boolean()?;
        if !(1..=3).contains(&cursor.byte()?) || shapes != columns ||
            live > allocated || allocated.checked_sub(live) != Some(free) ||
            chunks != allocated.div_ceil(32) || columns > 1_000_000 ||
            (append_order && live != allocated)
        { return Err(InvalidNode); }
        let mut kinds = Vec::with_capacity(columns);
        for _ in 0..columns {
            let tag = cursor.byte()?;
            let id = match tag {
                0..=5 => None,
                6 | 7 => Some(u128::from_le_bytes(cursor.take(16)?.try_into().map_err(|_| InvalidNode)?)),
                _ => return Err(InvalidNode),
            };
            kinds.push((tag, id));
        }
        let head = cursor.id(allocated)?;
        let tail = cursor.id(allocated)?;
        cursor.finish()?;
        if external && (head.is_some() || tail.is_some()) ||
            !external && (head.is_some() != tail.is_some() || head.is_some() != (live > 0))
        { return Err(InvalidNode); }
        Ok(Self { allocated, live, chunks, external, shapes: kinds })
    }

    fn accepts(&self, row: &kernel_query::Row) -> bool {
        row.len() == self.shapes.len() && self.shapes.iter().zip(row).all(|((tag, ty), value)| {
            match (tag, value) {
                (0, _) | (1, Value::Unit) | (2, Value::Bool(_)) |
                (3, Value::I64(_)) | (4, Value::F64Bits(_)) |
                (5, Value::Text(_)) => true,
                (6, Value::LiveEntityRef { entity_type, .. }) |
                (7, Value::HistoricalEntityId { entity_type, .. }) => Some(entity_type.raw()) == *ty,
                _ => false,
            }
        })
    }
}

/// A pinned authenticated read view. It holds only root metadata, not an N-row
/// materialization; immutable page locators and the root digest remain authoritative.
pub(crate) struct PinnedPhysicalPageView125<'a, R> {
    reader: &'a mut R,
    root: PhysicalPayloadRootAnchor124,
    metadata: RootMetadata125,
}

impl<'a, R: Read + Seek> PinnedPhysicalPageView125<'a, R> {
    pub(crate) fn open(
        reader: &'a mut R,
        root: PhysicalPayloadRootAnchor124,
    ) -> Result<Self, PhysicalDirectoryDiskError122> {
        let bytes = read_authenticated_physical_page124(reader, root, 0, 0)?
            .ok_or(InvalidAnchor)?;
        let metadata = RootMetadata125::decode(&bytes)?;
        Ok(Self { reader, root, metadata })
    }

    pub(crate) fn row(&mut self, id: PhysicalRowId)
        -> Result<Option<kernel_query::Row>, PhysicalDirectoryDiskError122>
    {
        if id.slot >= self.metadata.allocated { return Ok(None); }
        let index = id.slot / 32;
        if index >= self.metadata.chunks { return Err(InvalidNode); }
        let bytes = read_authenticated_physical_page124(
            self.reader, self.root, 2, u64::try_from(index).map_err(|_| InvalidNode)?,
        )?.ok_or(InvalidAnchor)?;
        let mut cursor = PageCursor125::new(&bytes, b"")?;
        if !(1..=3).contains(&cursor.byte()?) {
            return Err(InvalidNode);
        }
        let count = cursor.usize()?;
        let expected = (self.metadata.allocated - index * 32).min(32);
        if count != expected { return Err(InvalidNode); }
        let mut occupied = 0usize;
        let mut selected = None;
        for offset in 0..count {
            let generation = cursor.number()?;
            let previous = cursor.id(self.metadata.allocated)?;
            let next = cursor.id(self.metadata.allocated)?;
            let live = cursor.boolean()?;
            if self.metadata.external && (previous.is_some() || next.is_some()) { return Err(InvalidNode); }
            if !live && (previous.is_some() || next.is_some()) { return Err(InvalidNode); }
            if live {
                if offset == id.slot % 32 && generation == id.generation { selected = Some(occupied); }
                occupied += 1;
            }
        }
        let size = cursor.usize()?;
        let encoded = cursor.take(size)?;
        cursor.finish()?;
        let rows = kernel_durability::decode_checkpoint_rows(encoded).map_err(|_| InvalidNode)?;
        if rows.len() != occupied || rows.iter().any(|row| !self.metadata.accepts(row)) {
            return Err(InvalidNode);
        }
        Ok(selected.map(|index| rows[index].clone()))
    }

    pub(crate) fn live_count(&self) -> usize { self.metadata.live }
}

pub(crate) fn read_pinned_physical_row125(
    reader: &mut (impl Read + Seek),
    root: PhysicalPayloadRootAnchor124,
    id: PhysicalRowId,
) -> Result<Option<kernel_query::Row>, PhysicalDirectoryDiskError122> {
    PinnedPhysicalPageView125::open(reader, root)?.row(id)
}
