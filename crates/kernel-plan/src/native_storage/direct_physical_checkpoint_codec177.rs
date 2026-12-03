use cfmd_allocator::PhysicalAllocation;
type PhysicalBuffer = Vec<u8, PhysicalAllocation>;

// CONT177: exact physical checkpoint bytes; the B1 witness is separately
// authenticated. Both the transient candidate and the live native chunk owner
// share this one canonical writer.
const PHYSICAL_HEADER_LEN1030: usize = 8 + 4 + 8 + 32;

struct PhysicalCheckpointHeader1030<'a> {
    shape: &'a [PhysicalShape63],
    allocated: usize,
    live: usize,
    append_order: bool,
    external_order: bool,
    default_codec: ChunkCodec,
    head: Option<PhysicalRowId>,
    tail: Option<PhysicalRowId>,
    free_count: usize,
    chunk_count: usize,
}

struct PhysicalCheckpointWriter1030 {
    bytes: PhysicalBuffer,
}

impl PhysicalCheckpointWriter1030 {
    fn invalid() -> PhysicalExecutionError { PhysicalExecutionError::UnsupportedPhysicalPlan }

    fn len<A: std::alloc::Allocator>(out: &mut Vec<u8,A>, n: usize) -> Result<(), PhysicalExecutionError> {
        out.extend_from_slice(&u64::try_from(n).map_err(|_| Self::invalid())?.to_le_bytes());
        Ok(())
    }

    fn id<A: std::alloc::Allocator>(out: &mut Vec<u8,A>, id: Option<PhysicalRowId>) -> Result<(), PhysicalExecutionError> {
        out.push(u8::from(id.is_some()));
        if let Some(id) = id {
            Self::len(out, id.slot)?;
            out.extend_from_slice(&id.generation.to_le_bytes());
        }
        Ok(())
    }

    fn codec(codec: ChunkCodec) -> u8 {
        match codec { ChunkCodec::RowMajorV1 => 1, ChunkCodec::ColumnMajorV2 => 2, ChunkCodec::TypedColumnsV3 => 3 }
    }

    fn exact_header_layout1405(h: &PhysicalCheckpointHeader1030<'_>) -> Result<usize, PhysicalExecutionError> {
        let shape_bytes = h.shape.iter().try_fold(0usize, |total, shape| {
            total.checked_add(match shape { PhysicalShape63::LiveEntity(_) | PhysicalShape63::HistoricalEntity(_) => 17, _ => 1 })
        }).ok_or_else(Self::invalid)?;
        PHYSICAL_HEADER_LEN1030.checked_add(8 + 8 + 8 + 3 + 8 + 8 + 2)
            .and_then(|n| n.checked_add(shape_bytes))
            .and_then(|n| n.checked_add(16 * (usize::from(h.head.is_some()) + usize::from(h.tail.is_some()))))
            .ok_or_else(Self::invalid)
    }

    fn new(h: PhysicalCheckpointHeader1030<'_>) -> Result<Self, PhysicalExecutionError> {
        let metadata_len = Self::exact_header_layout1405(&h)?;
        let mut bytes = PhysicalBuffer::new_in(PhysicalAllocation);
        bytes.try_reserve_exact(metadata_len).map_err(|_| Self::invalid())?;
        bytes.extend_from_slice(b"CFMDPHYS");
        bytes.extend_from_slice(&4_u32.to_le_bytes());
        bytes.resize(PHYSICAL_HEADER_LEN1030, 0);
        Self::len(&mut bytes, h.shape.len())?;
        for shape in h.shape {
            match shape {
                PhysicalShape63::Any => bytes.push(0),
                PhysicalShape63::Unit => bytes.push(1),
                PhysicalShape63::Bool => bytes.push(2),
                PhysicalShape63::I64 => bytes.push(3),
                PhysicalShape63::F64 => bytes.push(4),
                PhysicalShape63::Text => bytes.push(5),
                PhysicalShape63::LiveEntity(id) => {
                    bytes.push(6);
                    bytes.extend_from_slice(&id.raw().to_le_bytes());
                }
                PhysicalShape63::HistoricalEntity(id) => {
                    bytes.push(7);
                    bytes.extend_from_slice(&id.raw().to_le_bytes());
                }
            }
        }
        Self::len(&mut bytes, h.allocated)?;
        Self::len(&mut bytes, h.live)?;
        bytes.push(u8::from(h.append_order));
        bytes.push(u8::from(h.external_order));
        bytes.push(Self::codec(h.default_codec));
        Self::id(&mut bytes, h.head)?;
        Self::id(&mut bytes, h.tail)?;
        Self::len(&mut bytes, h.free_count)?;
        Self::len(&mut bytes, h.chunk_count)?;
        debug_assert_eq!(bytes.len(), metadata_len);
        Ok(Self { bytes })
    }

    fn write_chunk<A: std::alloc::Allocator>(
        bytes: &mut Vec<u8,A>, codec: ChunkCodec, count: usize,
        slots: impl IntoIterator<Item = Slot62>,
        append: impl FnOnce(&mut Vec<u8,A>, usize) -> Result<(), kernel_durability::CodecError>,
    ) -> Result<(), PhysicalExecutionError> {
        let occupied=Self::write_chunk_prefix1393(bytes,codec,count,slots)?;
        let length_offset=bytes.len();
        bytes.extend_from_slice(&0_u64.to_le_bytes());
        let start=bytes.len();
        append(bytes,occupied).map_err(|_|Self::invalid())?;
        let len=u64::try_from(bytes.len()-start).map_err(|_|Self::invalid())?;
        bytes[length_offset..start].copy_from_slice(&len.to_le_bytes());
        Ok(())
    }

    fn write_chunk_prefix1393<A:std::alloc::Allocator>(
        bytes:&mut Vec<u8,A>,codec:ChunkCodec,count:usize,slots:impl IntoIterator<Item=Slot62>,
    )->Result<usize,PhysicalExecutionError>{
        bytes.push(Self::codec(codec));
        Self::len(bytes,count)?;
        let mut seen = 0usize;
        let mut occupied = 0usize;
        for slot in slots {
            seen = seen.checked_add(1).ok_or_else(Self::invalid)?;
            if seen > count { return Err(Self::invalid()); }
            bytes.extend_from_slice(&slot.generation.to_le_bytes());
            Self::id(bytes, slot.previous)?;
            Self::id(bytes, slot.next)?;
            bytes.push(u8::from(slot.live));
            occupied += usize::from(slot.live);
        }
        if seen!=count{return Err(Self::invalid());}
        Ok(occupied)
    }


}

impl PhysicalChunk62 {
    fn append_borrowed_checkpoint_cells1073<A: std::alloc::Allocator>(
        &self, bytes: &mut Vec<u8, A>, columns: usize, occupied: usize,
    ) -> Result<(), kernel_durability::CodecError> {
        kernel_durability::append_checkpoint_cells1030(bytes,occupied,self.borrowed_checkpoint_rows1393(columns))
    }

    fn borrowed_checkpoint_rows1393(&self,columns:usize)
        ->impl Iterator<Item=(usize,impl Iterator<Item=Option<kernel_durability::CheckpointCellRef1030<'_>>>)>{
        use kernel_durability::CheckpointCellRef1030 as Cell;
        self.metadata.iter().enumerate().filter(|(_,slot)|slot.live).map(move |(at,_)|{
            let row = BorrowedRow67 { cells: &self.cells, offset: at, columns };
            (columns, (0..columns).map(move |column| row.cell(column).ok().map(|cell| match cell {
                BorrowedCell67::Unit => Cell::Unit,
                BorrowedCell67::Bool(v) => Cell::Bool(v),
                BorrowedCell67::I64(v) => Cell::I64(v),
                BorrowedCell67::F64Bits(v) => Cell::F64Bits(v),
                BorrowedCell67::Text(v) => Cell::Text(v.as_str()),
                BorrowedCell67::General(v) => Cell::Value(v),
            })))
        })
    }

    const fn checkpoint_digest_prefix_capacity1396()->usize{1+8+CHUNK_SIZE*(8+17+17+1)+8}
    fn digest_borrowed_checkpoint1393<A:std::alloc::Allocator>(
        &self,scratch:&mut Vec<u8,A>,columns:usize,
    )->Result<[u8;32],PhysicalExecutionError>{
        let invalid=PhysicalCheckpointWriter1030::invalid;
        scratch.clear();
        // A 32-slot chunk has at most two present 16-byte links and a
        // scalar-generation field per slot in its exact wire prefix.
        scratch.try_reserve_exact(Self::checkpoint_digest_prefix_capacity1396()).map_err(|_|invalid())?;
        let occupied=PhysicalCheckpointWriter1030::write_chunk_prefix1393(
            scratch,self.codec,self.metadata.len(),self.metadata.iter(),
        )?;
        let width=scratch.len().checked_add(8).ok_or_else(invalid)?;
        let body=self.checkpoint_len177.checked_sub(width).ok_or_else(invalid)?;
        PhysicalCheckpointWriter1030::len(scratch,body)?;
        kernel_durability::hash_checkpoint_cells1393(
            scratch,body,occupied,self.borrowed_checkpoint_rows1393(columns),
        ).map_err(|_|invalid())
    }
}

#[derive(Debug)]
struct PinnedNativeFrames1095 {
    chunks: PersistentPhysicalVec<Arc<PhysicalChunk62>>,
    columns: usize,
    free: PersistentPhysicalVec<usize>,
}
impl kernel_durability::PhysicalFrameOwner1095 for PinnedNativeFrames1095 {
    fn len(&self) -> usize { self.chunks.len() }
    fn free_len(&self) -> usize { self.free.len() }
    fn free_page(&self,index:usize)->Option<kernel_durability::PhysicalFreePage1097>{kernel_durability::PhysicalFreePage1097::from_slots(&self.free,index)}
    fn frame(&self, index: usize) -> Option<&Arc<kernel_durability::PhysicalChunkFrame1032>> {
        let chunk=self.chunks.get(index)?;
        if let Some(frame)=chunk.checkpoint_frame1032.get() { return Some(frame); }
        let _phase=cfmd_allocator::AllocationPhase::start("physical1097_lazy_frame");
        let mut frame=PhysicalBuffer::new_in(PhysicalAllocation);
        frame.try_reserve_exact(chunk.checkpoint_len177).ok()?;
        PhysicalCheckpointWriter1030::write_chunk(&mut frame, chunk.codec, chunk.metadata.len(), chunk.metadata.iter(), |bytes, occupied| {
            chunk.append_borrowed_checkpoint_cells1073(bytes, self.columns, occupied)
        }).ok()?;
        if frame.len()!=chunk.checkpoint_len177 { return None; }
        let frame=Arc::new(kernel_durability::PhysicalChunkFrame1032::new(frame).ok()?);
        let _=chunk.checkpoint_frame1032.set(frame);
        chunk.checkpoint_frame1032.get()
    }
}

impl ChunkAuthority62 {
    /// Encode directly from the pinned native chunks. No whole-relation
    /// checkpoint image, cloned Row, or second serialized body is constructed.
    pub(crate) fn encode_checkpoint1030(&self) -> Result<Vec<u8>, PhysicalExecutionError> {
        self.encode_checkpoint_frames1032()?.to_vec().map_err(|_| PhysicalCheckpointWriter1030::invalid())
    }

    fn physical_checkpoint_header1405(&self)->PhysicalCheckpointHeader1030<'_>{
        PhysicalCheckpointHeader1030 {
            shape: &self.shape, allocated: self.allocated, live: self.live,
            append_order: self.append_order, external_order: self.external_order,
            default_codec: self.default_codec, head: self.head, tail: self.tail,
            free_count: self.free.len(), chunk_count: self.chunks.len(),
        }
    }

    pub(crate) fn encode_checkpoint_frames1032(&self)->Result<kernel_durability::PhysicalImageBytes1032,PhysicalExecutionError>{
        if let Some(image)=self.identity.issued.get(){return Ok(image.clone());}
        // This lock serializes only the first header/frame pin for this
        // immutable owner. It never encloses frame reads, hashing or IO.
        let _init=self.identity.issuing.lock().map_err(|_|PhysicalCheckpointWriter1030::invalid())?;
        if let Some(image)=self.identity.issued.get(){return Ok(image.clone());}
        let _phase=cfmd_allocator::AllocationPhase::start("physical1097_pin_commitment");
        let header=PhysicalCheckpointWriter1030::new(self.physical_checkpoint_header1405())?.bytes;
        let image=kernel_durability::PhysicalImageBytes1032::from_native_commitment1097(header,
            Arc::new(PinnedNativeFrames1095{chunks:self.chunks.clone(),columns:self.column_count,free:self.free.clone()}),
            &self.page_directory121,self.checkpoint_len177).map_err(|_|PhysicalCheckpointWriter1030::invalid())?;
        self.identity.issued.set(image.clone()).expect("one immutable physical image issuer");
        Ok(image)
    }

}

#[cfg(test)]
impl DirectPhysicalCheckpoint121 {
    pub(crate) fn encode_bytes177(&self) -> Result<Vec<u8>, PhysicalExecutionError> {
        let header = PhysicalCheckpointWriter1030::new(PhysicalCheckpointHeader1030 {
            shape: &self.shape, allocated: self.allocated, live: self.live,
            append_order: self.append_order, external_order: self.external_order,
            default_codec: self.default_codec, head: self.head, tail: self.tail,
            free_count: self.free.len(), chunk_count: self.chunks.len(),
        })?.bytes;
        let mut frames = kernel_durability::PhysicalFrames1095::default();
        for chunk in &self.chunks {
            let slots = chunk.slots.iter().map(|slot| Slot62 {
                generation: slot.generation, previous: slot.previous, next: slot.next, live: slot.row.is_some(),
            });
            let mut bytes = PhysicalBuffer::new_in(PhysicalAllocation);
            PhysicalCheckpointWriter1030::write_chunk(&mut bytes, chunk.codec, chunk.slots.len(), slots, |bytes, count| {
                kernel_durability::append_checkpoint_rows1030(bytes, count,
                    chunk.slots.iter().filter_map(|slot| slot.row.as_deref()))
            })?;
            frames.push(Arc::new(kernel_durability::PhysicalChunkFrame1032::new(bytes).map_err(|_| PhysicalCheckpointWriter1030::invalid())?));
        }
        kernel_durability::PhysicalImageBytes1032::admit_native_owner1097(header, self.free.iter().copied().collect(), frames)
            .and_then(|image| image.to_vec()).map_err(|_| PhysicalCheckpointWriter1030::invalid())
    }

    pub(crate) fn decode_bytes177(bytes: &[u8]) -> Result<Self, PhysicalExecutionError> {
        let image = kernel_durability::PhysicalImageBytes1032::parse_serialized(bytes)
            .map_err(|_| PhysicalExecutionError::UnsupportedPhysicalPlan)?;
        let decoded = Self::decode_image1032(&image)?;
        ChunkAuthority62::recover_checkpoint121(decoded.clone())?;
        Ok(decoded)
    }

    pub(crate) fn decode_image1032(image: &kernel_durability::PhysicalImageBytes1032) -> Result<Self, PhysicalExecutionError> {
        let invalid = || PhysicalExecutionError::UnsupportedPhysicalPlan;
        with_native_frames1073(image, |image| {
            let (header, frames) = read_physical_header1073(image)?;
            let mut chunks = Vec::with_capacity(frames.len());
            let mut live_slots = 0usize;
            for (index, frame) in frames.iter().enumerate() {
            let frame=frame.map_err(|_| PhysicalExecutionError::UnsupportedPhysicalPlan)?;
                let parsed = read_physical_frame1073(frame, header.slot_count(index))?;
                let values = kernel_durability::decode_checkpoint_rows(parsed.values).map_err(|_| invalid())?;
                if values.len() != parsed.occupied { return Err(invalid()); }
                live_slots += parsed.occupied;
                let mut rows = values.into_iter();
                chunks.push(DirectChunkCheckpoint121 {
                    codec: parsed.codec,
                    slots: parsed.slots().iter().map(|slot| DirectSlotCheckpoint121 {
                        generation: slot.generation, previous: slot.previous, next: slot.next,
                        row: if slot.live { rows.next() } else { None },
                    }).collect(),
                });
            }
            if live_slots != header.live { return Err(invalid()); }
            Ok(Self { shape: header.shape.into_iter().collect(), chunks, free: header.free.into_iter().collect(),
                allocated: header.allocated, live: header.live, append_order: header.append_order,
                external_order: header.external_order, default_codec: header.default_codec, head: header.head, tail: header.tail })
        })
    }
}

struct PhysicalReader1073<'a> { bytes: &'a [u8], position: usize }
impl<'a> PhysicalReader1073<'a> {
    fn take(&mut self, count: usize) -> Option<&'a [u8]> {
        let end = self.position.checked_add(count)?;
        let slice = self.bytes.get(self.position..end)?;
        self.position = end;
        Some(slice)
    }
    fn byte(&mut self) -> Option<u8> { Some(*self.take(1)?.first()?) }
    fn u64(&mut self) -> Option<u64> { Some(u64::from_le_bytes(self.take(8)?.try_into().ok()?)) }
    fn count(&mut self, min_bytes: usize) -> Option<usize> {
        let count = usize::try_from(self.u64()?).ok()?;
        (count <= self.bytes.len().saturating_sub(self.position) / min_bytes).then_some(count)
    }
    fn id(&mut self) -> Option<Option<PhysicalRowId>> {
        match self.byte()? {
            0 => Some(None),
            1 => Some(Some(PhysicalRowId { slot: usize::try_from(self.u64()?).ok()?, generation: self.u64()? })),
            _ => None,
        }
    }
    fn flag(&mut self) -> Option<bool> {
        match self.byte()? { 0 => Some(false), 1 => Some(true), _ => None }
    }
    fn codec(&mut self) -> Option<ChunkCodec> {
        match self.byte()? {
            1 => Some(ChunkCodec::RowMajorV1),
            2 => Some(ChunkCodec::ColumnMajorV2),
            3 => Some(ChunkCodec::TypedColumnsV3),
            _ => None,
        }
    }
}

struct ParsedPhysicalHeader1073 {
    shape: NativeVec<PhysicalShape63>,
    free: NativeVec<usize>,
    allocated: usize,
    live: usize,
    append_order: bool,
    external_order: bool,
    default_codec: ChunkCodec,
    head: Option<PhysicalRowId>,
    tail: Option<PhysicalRowId>,
}

impl ParsedPhysicalHeader1073 {
    fn slot_count(&self, chunk: usize) -> usize {
        (self.allocated - chunk * CHUNK_SIZE).min(CHUNK_SIZE)
    }
}

fn with_native_frames1073<T>(image: &kernel_durability::PhysicalImageBytes1032,
    visit: impl FnOnce(&kernel_durability::PhysicalImageBytes1032) -> Result<T, PhysicalExecutionError>,
) -> Result<T, PhysicalExecutionError> {
    if image.native_frames().is_some() { return visit(image); }
    let parsed = kernel_durability::PhysicalImageBytes1032::parse_serialized(&image.contiguous().map_err(|_| PhysicalExecutionError::UnsupportedPhysicalPlan)?)
        .map_err(|_| PhysicalExecutionError::UnsupportedPhysicalPlan)?;
    visit(&parsed)
}

fn read_physical_header1073(image: &kernel_durability::PhysicalImageBytes1032)
    -> Result<(ParsedPhysicalHeader1073,kernel_durability::PhysicalFrameView1095<'_>),PhysicalExecutionError>{
    read_physical_header_accounted1376(image,&mut None).map(|(header,frames,_)|(header,frames))
}
fn reserve_cold_physical1376<T>(count:usize,cold:&mut Option<&mut kernel_query::OccurrenceWork1105>)->Result<usize,PhysicalExecutionError>{
    if let Some(work)=cold.as_deref_mut(){
        let bytes=std::alloc::Layout::array::<T>(count)
            .map_err(|_|kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105)?.size();
        work.reserve_native_cold_layout1348(bytes)?;
        Ok(bytes)
    }else{Ok(0)}
}
fn read_physical_header_accounted1376<'a>(image:&'a kernel_durability::PhysicalImageBytes1032,
    cold:&mut Option<&mut kernel_query::OccurrenceWork1105>,
)->Result<(ParsedPhysicalHeader1073,kernel_durability::PhysicalFrameView1095<'a>,usize),PhysicalExecutionError>{
    let invalid = || PhysicalExecutionError::UnsupportedPhysicalPlan;
    let (_, frames) = image.native_frames().ok_or_else(invalid)?;
    let body = image.native_metadata().ok_or_else(invalid)?.get(PHYSICAL_HEADER_LEN1030..).ok_or_else(invalid)?;
    let mut rd = PhysicalReader1073 { bytes: body, position: 0 };
    let shape_count = rd.count(1).ok_or_else(invalid)?;
    let shape_bytes=reserve_cold_physical1376::<PhysicalShape63>(shape_count,cold)?;
    let mut shape=NativeVec::new_in(NativeAllocation);
    shape.try_reserve_exact(shape_count).map_err(|_|invalid())?;
    for _ in 0..shape_count {
        shape.push(match rd.byte().ok_or_else(invalid)? {
            0 => PhysicalShape63::Any,
            1 => PhysicalShape63::Unit,
            2 => PhysicalShape63::Bool,
            3 => PhysicalShape63::I64,
            4 => PhysicalShape63::F64,
            5 => PhysicalShape63::Text,
            6 => PhysicalShape63::LiveEntity(SemanticId::new(u128::from_le_bytes(rd.take(16).ok_or_else(invalid)?.try_into().map_err(|_| invalid())?))),
            7 => PhysicalShape63::HistoricalEntity(SemanticId::new(u128::from_le_bytes(rd.take(16).ok_or_else(invalid)?.try_into().map_err(|_| invalid())?))),
            _ => return Err(invalid()),
        });
    }
    let allocated = usize::try_from(rd.u64().ok_or_else(invalid)?).map_err(|_| invalid())?;
    let live = usize::try_from(rd.u64().ok_or_else(invalid)?).map_err(|_| invalid())?;
    let append_order = rd.flag().ok_or_else(invalid)?;
    let external_order = rd.flag().ok_or_else(invalid)?;
    let default_codec = rd.codec().ok_or_else(invalid)?;
    let head = rd.id().ok_or_else(invalid)?;
    let tail = rd.id().ok_or_else(invalid)?;
    let free_count=usize::try_from(rd.u64().ok_or_else(invalid)?).map_err(|_|invalid())?;
    let pages=image.native_free1097().ok_or_else(invalid)?;
    if pages.slot_len()!=free_count {return Err(invalid());}
    let free_bytes=reserve_cold_physical1376::<usize>(free_count,cold)?;
    let mut free=NativeVec::new_in(NativeAllocation);
    free.try_reserve_exact(free_count).map_err(|_|invalid())?;
    for page in pages.iter() {free.extend(page.map_err(|_|invalid())?.slots());}
    let chunk_count = usize::try_from(rd.u64().ok_or_else(invalid)?).map_err(|_| invalid())?;
    if chunk_count != frames.len() || rd.position != body.len()
        || live > allocated || free_count != allocated - live
        || chunk_count != allocated.div_ceil(CHUNK_SIZE) { return Err(invalid()); }
    let staging=shape_bytes.checked_add(free_bytes).ok_or(kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
    Ok((ParsedPhysicalHeader1073 {shape,free,allocated,live,append_order,external_order,default_codec,head,tail},frames,staging))
}

struct ParsedPhysicalFrame1073<'a> {
    codec: ChunkCodec,
    metadata: [Slot62; CHUNK_SIZE],
    count: usize,
    occupied: usize,
    values: &'a [u8],
}

impl ParsedPhysicalFrame1073<'_> {
    fn slots(&self) -> &[Slot62] { &self.metadata[..self.count] }
}

fn read_physical_frame1073(frame: &kernel_durability::PhysicalChunkFrame1032, expected_slots: usize)
    -> Result<ParsedPhysicalFrame1073<'_>, PhysicalExecutionError>
{
    let invalid = || PhysicalExecutionError::UnsupportedPhysicalPlan;
    let mut rd = PhysicalReader1073 { bytes: frame.bytes(), position: 0 };
    let codec = rd.codec().ok_or_else(invalid)?;
    let count = rd.count(11).ok_or_else(invalid)?;
    if count == 0 || count > CHUNK_SIZE || count != expected_slots { return Err(invalid()); }
    let mut metadata = [Slot62 { generation: 0, previous: None, next: None, live: false }; CHUNK_SIZE];
    let mut occupied = 0;
    for slot in &mut metadata[..count] {
        slot.generation = rd.u64().ok_or_else(invalid)?;
        slot.previous = rd.id().ok_or_else(invalid)?;
        slot.next = rd.id().ok_or_else(invalid)?;
        slot.live = rd.flag().ok_or_else(invalid)?;
        occupied += usize::from(slot.live);
    }
    let values_len = rd.count(1).ok_or_else(invalid)?;
    let values = rd.take(values_len).ok_or_else(invalid)?;
    if rd.position != frame.len() { return Err(invalid()); }
    Ok(ParsedPhysicalFrame1073 { codec, metadata, count, occupied, values })
}

/// Account the actual native column mutations from the same existing typed
/// representation. Allocations can overlap until a replaced array drops.
struct ColdDecodedCells1388<'a>{
    work:Option<&'a mut kernel_query::OccurrenceWork1105>,payload:usize,arrays:usize,
    rejected:Option<kernel_query::RelQueryError>,
}
impl ColdDecodedCells1388<'_>{
    fn fail(&mut self)->&'static str{
        self.rejected=Some(kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105);
        "decoded physical allocation admission exceeded"
    }

    fn reserve1388(&mut self,bytes:usize)->Result<(),&'static str>{
        if let Some(work)=self.work.as_deref_mut(){
            if let Err(error)=work.reserve_native_cold_layout1348(bytes){
                self.rejected=Some(error);
                return Err("decoded physical allocation admission exceeded");
            }
        }
        Ok(())
    }

    fn push_payload1388(&mut self,bytes:usize)->Result<(),&'static str>{
        let next=self.payload.checked_add(bytes).ok_or_else(||self.fail())?;
        self.reserve1388(bytes)?;
        self.payload=next;Ok(())
    }

    fn typed_push1388(&mut self,column:&mut TypedNativeColumn62,value:Option<Value>)->Result<(),&'static str>{
        if self.work.is_none(){column.push(value);return Ok(());}
        let (fresh,retire)=typed_column_push_layout1388(column,value.as_ref()).ok_or_else(||self.fail())?;
        let next=self.arrays.checked_add(fresh).and_then(|n|n.checked_sub(retire)).ok_or_else(||self.fail())?;
        self.reserve1388(fresh)?;
        column.push(value);
        self.work.as_deref_mut().expect("active").release_native_cold_layout1348(retire);
        self.arrays=next;
        Ok(())
    }

    fn append_deleted1388(&mut self,cells:&mut EncodedCells62)->Result<(),&'static str>{
        if let EncodedCells62::TypedColumns(columns)=cells{
            for column in columns{self.typed_push1388(column,None)?;}
        }else{cells.append_deleted();}
        Ok(())
    }
}

fn typed_column_push_layout1388(column:&TypedNativeColumn62,value:Option<&Value>)->Option<(usize,usize)>{
    use std::alloc::Layout;
    let slot=|size:usize|size.checked_mul(CHUNK_SIZE);
    let value_array=|count|Layout::array::<Value>(count).ok().map(|l|l.size());
    if let TypedNativeColumn62::General(items)=column{
        if let Some(value)=value.filter(|_|items.is_empty()){
            let specialized=match value{
                Value::Unit=>Some(std::mem::size_of::<bool>()),
                Value::Bool(_)=>Some(std::mem::size_of::<Option<bool>>()),
                Value::I64(_)=>Some(std::mem::size_of::<Option<i64>>()),
                Value::F64Bits(_)=>Some(std::mem::size_of::<Option<u64>>()),
                Value::Text(_)=>Some(std::mem::size_of::<Option<kernel_model::PayloadText>>()),
                _=>None,
            };
            if let Some(width)=specialized{
                return Some((slot(width)?,value_array(items.values.capacity())?));
            }
        }
        let grow=value.and_then(|_|items.next_grow_capacity1554());
        return match grow{
            Some(cap)=>Some((value_array(cap)?,value_array(items.values.capacity())?)),
            None=>Some((0,0)),
        };
    }
    macro_rules! layout{
        ($storage:expr,$representable:expr,$ty:ty)=>{
            ($representable,$storage.iter().flatten().count(),Layout::array::<$ty>($storage.capacity()).ok()?.size())
        }
    }
    let (fits,occupied,retire)=match column{
        TypedNativeColumn62::Bool(v)=>layout!(v,matches!(value,Some(Value::Bool(_))),Option<bool>),
        TypedNativeColumn62::I64(v)=>layout!(v,matches!(value,Some(Value::I64(_))),Option<i64>),
        TypedNativeColumn62::F64(v)=>layout!(v,matches!(value,Some(Value::F64Bits(_))),Option<u64>),
        TypedNativeColumn62::Text(v)=>layout!(v,matches!(value,Some(Value::Text(_))),Option<kernel_model::PayloadText>),
        TypedNativeColumn62::Unit(v)=>(matches!(value,Some(Value::Unit)),v.iter().filter(|x|**x).count(),Layout::array::<bool>(v.capacity()).ok()?.size()),
        TypedNativeColumn62::General(_)=>unreachable!(),
    };
    if fits||value.is_none(){Some((0,0))}else{
        Some((value_array(occupied.checked_add(1)?)?,retire))
    }
}

impl ChunkAuthority62 {
    pub(crate) fn recover_native_image1032(image: &kernel_durability::PhysicalImageBytes1032) -> Result<Self, PhysicalExecutionError> {
        Self::recover_native_image_reusing1087(image, None)
    }

    /// The previous root is an independently admitted immutable owner. Only
    /// pointer-identical frames under the same shape/slot layout can reuse its
    /// decoded chunks. The new header, free set and FIFO links are still audited.
    pub(crate) fn recover_native_image_reusing1087(
        image: &kernel_durability::PhysicalImageBytes1032,
        previous: Option<&Self>,
    ) -> Result<Self, PhysicalExecutionError> {
        with_native_frames1073(image,|image|Self::install_native_frames1073(image,previous,None))
    }

    #[cfg(test)]
    pub(crate) fn recover_native_image_accounted1376(image:&kernel_durability::PhysicalImageBytes1032,
        work:&mut kernel_query::OccurrenceWork1105,
    )->Result<Self,PhysicalExecutionError>{
        Self::recover_native_image_with_passthrough1405(image,work,None).map(|(root,_)|root)
    }

    /// Keep the old exact native-image equality (length, original canonical
    /// header bytes and directory root). Compare during the same authenticated
    /// decode, without constructing another frame owner or parsing flat bytes
    /// twice. The pinned source is still not authority for the incoming body.
    pub(crate) fn recover_native_image_with_passthrough1405(
        image:&kernel_durability::PhysicalImageBytes1032,work:&mut kernel_query::OccurrenceWork1105,
        old:Option<&Self>,
    )->Result<(Self,bool),PhysicalExecutionError>{
        let plan=image.plan_opaque_native1412().map_err(|_|PhysicalCheckpointWriter1030::invalid())?;
        let (requested,chunk_backing)=plan.as_ref().map_or((0,0),|p|(p.requested_layout(),p.chunk_backing_layout()));
        work.reserve_native_cold_layout1348(requested)?;
        let result=(||{
            let parsed=plan.map(|p|p.parse()).transpose().map_err(|_|PhysicalCheckpointWriter1030::invalid())?;
            let native=parsed.as_ref().unwrap_or(image);
            let fresh=Self::install_native_frames1073(native,None,Some(work))?;
            let equal=if let Some(old)=old.filter(|old|
                old.checkpoint_len177==native.len() && old.page_root_digest121()==fresh.page_root_digest121()){
                let invalid=PhysicalCheckpointWriter1030::invalid;
                let (actual,_)=native.native_frames().ok_or_else(invalid)?;
                let fields=old.physical_checkpoint_header1405();
                let bytes=PhysicalCheckpointWriter1030::exact_header_layout1405(&fields)?;
                work.reserve_native_cold_layout1348(bytes)?;
                let result=(||{
                    let mut expected=PhysicalCheckpointWriter1030::new(fields)?.bytes;
                    let len=old.checkpoint_len177.checked_sub(PHYSICAL_HEADER_LEN1030).ok_or_else(invalid)?;
                    expected[12..20].copy_from_slice(&u64::try_from(len).map_err(|_|invalid())?.to_le_bytes());
                    expected[20..PHYSICAL_HEADER_LEN1030].copy_from_slice(&old.page_root_digest121());
                    Ok::<_,PhysicalExecutionError>(expected.as_slice()==actual)
                })();
                work.release_native_cold_layout1348(bytes);
                result?
            }else{false};
            Ok((fresh,equal))
        })();
        // The compound parse owner, header, directory, free radix and
        // roster are destroyed at closure exit. Only its exact original
        // chunk bytes and Arc headers transferred to the installed root.
        if requested!=0 && result.is_ok(){
            work.retain_native_cold_placement1349(requested,chunk_backing)?;
        }else{
            work.release_native_cold_layout1348(requested);
        }
        result
    }

    fn physical_chunk_fixed_layout1387(codec:ChunkCodec,width:usize,live:usize,external:bool)->Option<usize>{
        use std::{alloc::Layout,sync::atomic::AtomicUsize};
        let native_meta=if external{Layout::array::<ExternalSlot62>(CHUNK_SIZE).ok()?.size()}
            else{Layout::array::<Slot62>(CHUNK_SIZE).ok()?.size()};
        let header=Layout::new::<(AtomicUsize,AtomicUsize)>();
        let cell_bytes=match codec{
            ChunkCodec::RowMajorV1=>{
                let owner=header.extend(Layout::new::<kernel_query::Row>()).ok()?.0.pad_to_align().size();
                let row=Layout::array::<Value>(width).ok()?.size();
                Layout::array::<Option<Arc<kernel_query::Row>>>(CHUNK_SIZE).ok()?.size()
                    .checked_add(owner.checked_add(row)?.checked_mul(live)?)?
            }
            ChunkCodec::ColumnMajorV2=>{
                let owner=header.extend(Layout::new::<Value>()).ok()?.0.pad_to_align().size();
                let columns=Layout::array::<NativeVec<Option<Arc<Value>>>>(width).ok()?.size();
                let slots=Layout::array::<Option<Arc<Value>>>(CHUNK_SIZE).ok()?.size();
                columns.checked_add(slots.checked_add(owner.checked_mul(live)?)?.checked_mul(width)?)?
            }
            ChunkCodec::TypedColumnsV3=>Layout::array::<TypedNativeColumn62>(width).ok()?.size(),
        };
        native_meta.checked_add(cell_bytes)
    }

    fn install_native_frames1073(
        image:&kernel_durability::PhysicalImageBytes1032,previous:Option<&Self>,
        mut cold:Option<&mut kernel_query::OccurrenceWork1105>,
    )->Result<Self,PhysicalExecutionError>{
        use std::{alloc::Layout,sync::atomic::AtomicUsize};
        let invalid=||PhysicalExecutionError::UnsupportedPhysicalPlan;
        let budget=||kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105;
        let (header,frames,header_staging)=read_physical_header_accounted1376(image,&mut cold)?;
        let previous = previous.filter(|old| old.shape.as_ref() == header.shape.as_slice()
            && old.external_order == header.external_order);
        let _phase = cfmd_allocator::AllocationPhase::start("checkpoint1071_physical_install");
        // Header counts are bounded by actual frame count before allocating marks.
        let marks_bytes=reserve_cold_physical1376::<bool>(header.allocated,&mut cold)?;
        let mut marks = NativeVec::new_in(NativeAllocation);
        marks.try_reserve_exact(header.allocated).map_err(|_| invalid())?;
        marks.resize(header.allocated, false);
        for &slot in &header.free {
            if slot >= header.allocated || std::mem::replace(&mut marks[slot], true) { return Err(invalid()); }
        }
        let chunk_staging=reserve_cold_physical1376::<Arc<PhysicalChunk62>>(frames.len(),&mut cold)?;
        let mut chunks=NativeVec::new_in(NativeAllocation);
        chunks.try_reserve_exact(frames.len()).map_err(|_|invalid())?;
        let root_arc_headers=if let Some(work)=cold.as_deref_mut(){
            let header_arc=Layout::new::<(AtomicUsize,AtomicUsize)>();
            let chunk_arc=header_arc.extend(Layout::new::<PhysicalChunk62>()).map_err(|_|budget())?.0.pad_to_align().size();
            let shape_arc=header_arc.extend(Layout::array::<PhysicalShape63>(header.shape.len()).map_err(|_|budget())?)
                .map_err(|_|budget())?.0.pad_to_align().size();
            let bytes=chunk_arc.checked_mul(frames.len()).and_then(|n|n.checked_add(shape_arc))
                .and_then(|n|n.checked_add(header_arc.size())).ok_or_else(budget)?;
            work.reserve_native_cold_layout1348(bytes)?;
            bytes
        }else{0};
        let mut live_slots = 0usize;
        let mut owned_payload1385=0usize;
        let mut physical_arrays1387=0usize;
        for (index, frame) in frames.iter().enumerate() {
            let frame=frame.map_err(|_| PhysicalExecutionError::UnsupportedPhysicalPlan)?;
            if let Some(chunk) = previous.and_then(|old| old.chunks.get(index)).filter(|chunk|
                chunk.metadata.len() == header.slot_count(index)
                && chunk.checkpoint_frame1032.get().is_some_and(|old_frame| Arc::ptr_eq(old_frame, frame))) {
                for (offset, slot) in chunk.metadata.iter().enumerate() {
                    if marks[index * CHUNK_SIZE + offset] == slot.live || header.external_order &&
                        (slot.previous.is_some() || slot.next.is_some()) { return Err(invalid()); }
                    live_slots += usize::from(slot.live);
                }
                chunks.push(Arc::clone(chunk));
                continue;
            }
            let parsed = read_physical_frame1073(frame, header.slot_count(index))?;
            if let Some(work)=cold.as_deref_mut(){
                let array=Self::physical_chunk_fixed_layout1387(parsed.codec,header.shape.len(),parsed.occupied,header.external_order)
                    .ok_or_else(budget)?;
                let total=physical_arrays1387.checked_add(array).ok_or_else(budget)?;
                work.reserve_native_cold_layout1348(array)?;
                physical_arrays1387=total;
            }
            let mut native=PhysicalChunk62::empty(parsed.codec,header.shape.len(),header.external_order);
            for (offset, &slot) in parsed.slots().iter().enumerate() {
                if marks[index * CHUNK_SIZE + offset] == slot.live || header.external_order &&
                    (slot.previous.is_some() || slot.next.is_some()) { return Err(invalid()); }
                native.metadata.push(slot);
            }
            live_slots += parsed.occupied;
            let mut offset=0;
            let mut row=Vec::new(); // only RowMajor needs an owned row
            let measured=cold.is_some();
            let ledger=std::cell::RefCell::new(ColdDecodedCells1388{
                work:cold.as_deref_mut(),payload:0,arrays:0,rejected:None,
            });
            let mut visit=|_,cell:Option<(usize,Value)>|{
                while offset<parsed.count&&!parsed.metadata[offset].live{
                    ledger.borrow_mut().append_deleted1388(&mut native.cells)?;
                    offset += 1;
                }
                if offset >= parsed.count { return Err("physical slot missing for decoded row"); }
                match cell {
                    Some((column, value)) => {
                        if !header.shape[column].accepts(&value) { return Err("checkpoint physical type mismatch"); }
                        match &mut native.cells {
                            EncodedCells62::RowMajor(_) => {
                                if column == 0 { row = Vec::with_capacity(header.shape.len()); }
                                row.push(value);
                            }
                            EncodedCells62::ColumnMajor(columns) => columns[column].push(Some(Arc::new(value))),
                            EncodedCells62::TypedColumns(columns)=>ledger.borrow_mut().typed_push1388(&mut columns[column],Some(value))?,
                        }
                    }
                    None => {
                        if let EncodedCells62::RowMajor(rows) = &mut native.cells {
                            rows.push(Some(Arc::new(std::mem::take(&mut row))));
                        }
                        offset += 1;
                    }
                }
                Ok(())
            };
            let decoded=if measured{
                kernel_durability::visit_checkpoint_cells_accounted1385(
                    parsed.values,parsed.occupied,header.shape.len(),|bytes|ledger.borrow_mut().push_payload1388(bytes),&mut visit,
                )
            }else{
                kernel_durability::visit_checkpoint_cells1073(parsed.values,parsed.occupied,header.shape.len(),&mut visit)
            };
            drop(visit);
            if let Some(error)=ledger.borrow_mut().rejected.take(){return Err(error.into());}
            decoded.map_err(|_|invalid())?;
            while offset<parsed.count{
                if parsed.metadata[offset].live{return Err(invalid());}
                let mut work=ledger.borrow_mut();
                if work.append_deleted1388(&mut native.cells).is_err(){
                    return Err(work.rejected.take().ok_or_else(invalid)?.into());
                }
                offset+=1;
            }
            let ledger=ledger.into_inner();
            owned_payload1385=owned_payload1385.checked_add(ledger.payload).ok_or_else(budget)?;
            physical_arrays1387=physical_arrays1387.checked_add(ledger.arrays).ok_or_else(budget)?;
            // Independently count canonical bytes from native cells before binding
            // the immutable original frame. Never trust an advertised length alone.
            native.checkpoint_len177 = native.exact_checkpoint_len177(header.shape.len())?;
            if native.checkpoint_len177 != frame.len() { return Err(invalid()); }
            native.checkpoint_frame1032.set(Arc::clone(frame)).map_err(|_| invalid())?;
            chunks.push(Arc::new(native));
        }
        if live_slots != header.live { return Err(invalid()); }
        Self::validate_recovered_order1073(&chunks, &mut marks, header.external_order, header.append_order,
            header.allocated, header.live, header.head, header.tail)?;
        let (radix,empty_dir)=if let Some(work)=cold.as_deref_mut(){
            let radix=PersistentPhysicalVec::<Arc<PhysicalChunk62>>::owned_bulk_layout1396(chunks.len()).and_then(|left|
                PersistentPhysicalVec::<usize>::owned_bulk_layout1396(header.free.len()).and_then(|right|left.checked_add(right)),
            ).ok_or_else(budget)?;
            let empty=PhysicalPageDirectory121::sorted_bulk_layout_upper1396(0).ok_or_else(budget)?;
            work.reserve_native_cold_layout1348(radix.checked_add(empty).ok_or_else(budget)?)?;
            (radix,empty)
        }else{(0,0)};
        let mut root = Self {
            chunks: chunks.into_iter().collect(), free: header.free.into_iter().collect(),
            allocated: header.allocated, live: header.live, append_order: header.append_order,
            external_order: header.external_order, column_count: header.shape.len(),
            shape: Arc::from(header.shape.as_slice()), default_codec: header.default_codec,
            head: header.head, tail: header.tail, identity: Arc::new(PhysicalRootIdentity1565::default()), checkpoint_len177: 0,
            dirty_checkpoint_chunks177: NativeVec::new_in(NativeAllocation),
            committed_chunk_frontier119: NativeVec::new_in(NativeAllocation),
            page_directory121: PhysicalPageDirectory121::default(),
        };
        if let Some(work)=cold.as_deref_mut(){
            drop(marks);
            drop(header.shape);
            let staging=header_staging.checked_add(marks_bytes).and_then(|n|n.checked_add(chunk_staging)).ok_or_else(budget)?;
            work.release_native_cold_layout1348(staging);
            let actual=root.chunks.radix_requested_layout1396().and_then(|left|
                root.free.radix_requested_layout1396().and_then(|right|left.checked_add(right))).ok_or_else(budget)?;
            if actual!=radix{return Err(invalid());}
            let resident=root_arc_headers.checked_add(owned_payload1385).and_then(|n|n.checked_add(physical_arrays1387))
                .and_then(|n|n.checked_add(radix)).ok_or_else(budget)?;
            work.retain_native_cold_placement1349(resident,resident)?;
        }
        root.checkpoint_len177 = root.chunks.iter().try_fold(root.checkpoint_header_len177()?, |sum, chunk| {
            sum.checked_add(chunk.checkpoint_len177).ok_or_else(invalid)
        })?;
        if root.checkpoint_len177 != image.len() { return Err(invalid()); }
        root.rebuild_page_directory_accounted1396(cold.as_deref_mut())?;
        if let Some(work)=cold{work.release_native_cold_layout1348(empty_dir);}
        if image.native_directory1095().map(|d| d.root_digest()) != Some(root.page_root_digest121()) { return Err(invalid()); }
        Ok(root)
    }
}

#[cfg(test)]
#[test]
fn cont1030_native_borrowed_checkpoint_matches_materialized_candidate() {
    let shapes = [PhysicalShape63::Unit, PhysicalShape63::Bool, PhysicalShape63::I64,
        PhysicalShape63::F64, PhysicalShape63::Text, PhysicalShape63::Any];
    for size in [0, 1, 31, 32, 33, 72, 129] {
        let values = |i: usize| vec![Value::Unit, Value::Bool(i % 2 == 0), Value::I64(i as i64),
            Value::F64Bits((i as f64 + 0.125).to_bits()), Value::Text(format!("строка-{i}").into()),
            Value::Option(Some(kernel_model::PayloadBox::new(Value::I64(i as i64))))];
        let source = ChunkAuthority62::install_rows(&shapes, (0..size).map(values), ChunkCodec::TypedColumnsV3).unwrap();
        let mut root = source.clone();
        if size > 1 {
            let removed = [PhysicalRowId { slot: 1, generation: 0 }];
            root = root.apply(root.plan(&removed, &[]).unwrap()).unwrap();
        }
        if size > 33 {
            root = root.reencode_chunk(0, ChunkCodec::RowMajorV1).unwrap()
                .reencode_chunk(1, ChunkCodec::ColumnMajorV2).unwrap();
        }
        let actual = root.encode_checkpoint1030().unwrap();
        assert_eq!(actual, root.checkpoint_image121().encode_bytes177().unwrap());
        assert_eq!(actual.len(), root.checkpoint_encoded_len177().unwrap());
        let recovered = ChunkAuthority62::recover_checkpoint121(DirectPhysicalCheckpoint121::decode_bytes177(&actual).unwrap()).unwrap();
        assert_eq!(root.ordered().unwrap(), recovered.ordered().unwrap());
        if size > 1 {
            let next = root.apply(root.plan(&[], &[values(size + 1)]).unwrap()).unwrap();
            assert_eq!(next.encode_checkpoint1030().unwrap(), next.checkpoint_image121().encode_bytes177().unwrap());
        }
    }
}

#[cfg(test)]
#[test]
#[ignore = "isolated physical encoding benchmark, 100000 rows, same native owner"]
fn cont1030_physical_encoder_benchmark() {
    let n = 100_000usize;
    let root = ChunkAuthority62::install_rows(&[PhysicalShape63::I64, PhysicalShape63::Text],
        (0..n).map(|i| vec![Value::I64((i % 1021) as i64), Value::Text(format!("payload-{i:08}").into())]),
        ChunkCodec::TypedColumnsV3).unwrap();
    let baseline = std::env::var_os("CFMD_CONT1030_MATERIALIZE").is_some();
    let start = std::time::Instant::now();
    let bytes = if baseline { root.checkpoint_image121().encode_bytes177().unwrap() }
        else { root.encode_checkpoint1030().unwrap() };
    let elapsed = start.elapsed().as_secs_f64();
    assert_eq!(bytes.len(), root.checkpoint_encoded_len177().unwrap());
    let digest: [u8;32] = Sha256::digest(&bytes).into();
    println!("CONT1030_ENCODER materialize={baseline} seconds={elapsed:.9} bytes={} sha={digest:02x?}", bytes.len());
    std::hint::black_box(bytes);
}

#[cfg(test)]
#[test]
fn cont1032_native_chunk_frames_share_only_unchanged_cow_chunks_and_cold_admission() {
    use kernel_durability::PhysicalImageBytes1032;
    let source = ChunkAuthority62::install_rows(&[PhysicalShape63::I64, PhysicalShape63::Text],
        (0..16_384).map(|i| vec![Value::I64(i), Value::Text(format!("row-{i}").into())]),
        ChunkCodec::TypedColumnsV3).unwrap();
    let initial = source.encode_checkpoint_frames1032().unwrap();
    let (_, old_frames) = initial.native_frames().unwrap();
    assert_eq!(old_frames.len(),512);
    let next = source.apply(source.plan(&[PhysicalRowId {slot: 100, generation: 0}],
        &[vec![Value::I64(999_999), Value::Text("new".into())]]).unwrap()).unwrap();
    let current = next.encode_checkpoint_frames1032().unwrap();
    let (_, new_frames) = current.native_frames().unwrap();
    let mut shared=0; let mut changed_bytes=0;
    for (i,(old,new)) in old_frames.iter().zip(new_frames.iter()).enumerate() {
        let (old,new)=(old.unwrap(),new.unwrap());
        let same=Arc::ptr_eq(old,new);
        assert_eq!(same, Arc::ptr_eq(&source.chunks[i], &next.chunks[i]));
        if same { shared+=1; } else { changed_bytes+=new.len(); }
    }
    assert!(shared>=508 && shared<512);
    assert_eq!(source.encode_checkpoint_frames1032().unwrap(),initial);
    assert_ne!(initial,current);
    assert_eq!(current.to_vec().unwrap(),next.checkpoint_image121().encode_bytes177().unwrap());
    let parsed=PhysicalImageBytes1032::parse_serialized(&current.to_vec().unwrap()).unwrap();
    assert_eq!(parsed,current);
    let cold=ChunkAuthority62::recover_native_image1032(&parsed).unwrap();
    assert_eq!(cold.ordered().unwrap(),next.ordered().unwrap());
    let cold_image=cold.encode_checkpoint_frames1032().unwrap();
    assert_eq!(cold_image,current);
    assert!(cold_image.native_frames().unwrap().1.iter().zip(parsed.native_frames().unwrap().1.iter()).all(|(a,b)|Arc::ptr_eq(a.unwrap(),b.unwrap())));
    // Reencoding a chunk must invalidate the frame even without row changes.
    let changed_codec=cold.reencode_chunk(2,ChunkCodec::RowMajorV1).unwrap();
    let changed_image=changed_codec.encode_checkpoint_frames1032().unwrap();
    assert!(!Arc::ptr_eq(cold_image.native_frames().unwrap().1.get(2).unwrap(),changed_image.native_frames().unwrap().1.get(2).unwrap()));
    assert_eq!(changed_image.to_vec().unwrap(),changed_codec.checkpoint_image121().encode_bytes177().unwrap());
    // Reject root, descriptor, payload, old version, truncation and trailing data.
    assert_eq!(current.native_directory1095().unwrap().root_digest(), next.page_root_digest121());
    assert_eq!(parsed.native_directory1095().unwrap().root_digest(), next.page_root_digest121());
    let canonical=current.to_vec().unwrap();
    let header_len=current.native_frames().unwrap().0.len();
    for offset in [20, current.native_metadata().unwrap().len()+8, header_len+30, canonical.len()-1] {
        let mut corrupted=canonical.clone(); corrupted[offset]^=1;
        assert!(PhysicalImageBytes1032::parse_serialized(&corrupted).is_err());
    }
    let mut old=canonical.clone();old[8..12].copy_from_slice(&2u32.to_le_bytes());
    assert!(PhysicalImageBytes1032::parse_serialized(&old).is_err());
    assert!(PhysicalImageBytes1032::parse_serialized(&canonical[..canonical.len()-1]).is_err());
    let mut trailing=canonical;trailing.push(0);assert!(PhysicalImageBytes1032::parse_serialized(&trailing).is_err());
    println!("CONT1032_FRAMES total={} shared={} changed={} changed_bytes={} full_image_bytes={} root_bytes={}",new_frames.len(),shared,new_frames.len()-shared,changed_bytes,current.len(),header_len);
}

#[cfg(test)]
#[test]
fn cont1073_native_frame_install_matches_materialized_oracle() {
    use kernel_types::EntityId;
    let ty = SemanticId::new(773);
    let shape = [PhysicalShape63::I64, PhysicalShape63::Bool, PhysicalShape63::Text,
        PhysicalShape63::F64, PhysicalShape63::Unit, PhysicalShape63::Any,
        PhysicalShape63::HistoricalEntity(ty), PhysicalShape63::LiveEntity(ty)];
    let make = |i: usize| vec![Value::I64(i as i64), Value::Bool(i % 2 == 0),
        Value::Text(format!("row-{i}-строка").into()), Value::F64Bits(u64::MAX - i as u64), Value::Unit,
        if i % 3 == 0 { Value::I64(i as i64) } else { Value::Option(Some(kernel_model::PayloadBox::new(
            Value::Seq(vec![Value::Text("nested".into()), Value::I64(i as i64)].into())))) },
        Value::HistoricalEntityId { entity_type: ty, id: EntityId::new(i as u128) },
        Value::LiveEntityRef { entity_type: ty, id: EntityId::new(i as u128) }];
    let mut cases = 0;
    for external in [false, true] {
        for codec in [ChunkCodec::RowMajorV1, ChunkCodec::ColumnMajorV2, ChunkCodec::TypedColumnsV3] {
            for size in [0, 1, 31, 32, 33, 65, 97] {
                let root = ChunkAuthority62::install_rows_with_order(&shape, (0..size).map(make), codec, external).unwrap();
                let mut variants = vec![root.clone()];
                if size > 2 {
                    let remove = [PhysicalRowId { slot: 1, generation: 0 }, PhysicalRowId { slot: size - 1, generation: 0 }];
                    let sparse = root.apply(root.plan(&remove, &[]).unwrap()).unwrap();
                    variants.push(sparse.clone());
                    variants.push(sparse.apply(sparse.plan(&[], &[make(size + 10)]).unwrap()).unwrap());
                    let all = (0..size).map(|slot| PhysicalRowId { slot, generation: 0 }).collect::<Vec<_>>();
                    variants.push(root.apply(root.plan(&all, &[]).unwrap()).unwrap());
                }
                for original in variants {
                    let original = if size > 32 { original.reencode_chunk(1, ChunkCodec::ColumnMajorV2).unwrap() } else { original };
                    let bytes = original.checkpoint_image121().encode_bytes177().unwrap();
                    let frames = kernel_durability::PhysicalImageBytes1032::parse_serialized(&bytes).unwrap();
                    let old = ChunkAuthority62::recover_checkpoint121(DirectPhysicalCheckpoint121::decode_image1032(&frames).unwrap()).unwrap();
                    let new = ChunkAuthority62::recover_native_image1032(&frames).unwrap();
                    assert_eq!(new.checkpoint_image121().encode_bytes177().unwrap(), bytes);
                    assert_eq!(new.page_root_digest121(), old.page_root_digest121());
                    assert_eq!(new.page_root_digest121(), original.page_root_digest121());
                    let encoded = new.encode_checkpoint_frames1032().unwrap();
                    assert!(encoded.native_frames().unwrap().1.iter().zip(frames.native_frames().unwrap().1.iter()).all(|(a,b)| Arc::ptr_eq(a.unwrap(),b.unwrap())));
                    for (index, chunk) in original.chunks.iter().enumerate() {
                        assert_eq!(new.chunk_page_bytes119(index).unwrap(), old.materialized_chunk_page_oracle1073(index).unwrap());
                        for (offset, slot) in chunk.metadata.iter().enumerate() {
                            let id = PhysicalRowId { slot: index * CHUNK_SIZE + offset, generation: slot.generation };
                            assert_eq!(new.row(id), original.row(id));
                        }
                    }
                    if !external { assert_eq!(new.ordered().unwrap(), original.ordered().unwrap()); }
                    let insertion = [make(size + 99)];
                    let after = new.apply(new.plan(&[], &insertion).unwrap()).unwrap();
                    let expected = old.apply(old.plan(&[], &insertion).unwrap()).unwrap();
                    assert_eq!(after.encode_checkpoint1030().unwrap(), expected.encode_checkpoint1030().unwrap());
                    assert_eq!(after.page_root_digest121(), expected.page_root_digest121());
                    cases += 1;
                }
            }
            let zero = ChunkAuthority62::install_rows_with_order(&[], (0..33).map(|_| Vec::new()), codec, external).unwrap();
            let image = zero.encode_checkpoint_frames1032().unwrap();
            let recovered = ChunkAuthority62::recover_native_image1032(&image).unwrap();
            assert_eq!(recovered.checkpoint_image121().encode_bytes177().unwrap(), image.to_vec().unwrap());
            cases += 1;
        }
    }
    println!("CONT1073_PHYSICAL_ORACLE cases={cases}");
}

#[cfg(test)]
#[test]
fn cont1073_native_frame_install_rejects_rehashed_invalid_images() {
    let root = ChunkAuthority62::install_rows(&[PhysicalShape63::I64],
        (0..35).map(|i| vec![Value::I64(i)]), ChunkCodec::TypedColumnsV3).unwrap();
    let reject = |image: DirectPhysicalCheckpoint121| {
        match image.encode_bytes177() {
            Err(_) => {},
            Ok(bytes) => if let Ok(frames) = kernel_durability::PhysicalImageBytes1032::parse_serialized(&bytes) {
                assert!(ChunkAuthority62::recover_native_image1032(&frames).is_err());
            },
        }
    };
    let base = root.checkpoint_image121();
    let mut wrong = base.clone(); wrong.chunks[0].slots[0].row = Some(vec![Value::Bool(false)]); reject(wrong);
    let mut wrong = base.clone(); wrong.chunks[0].slots[0].row = Some(vec![]); reject(wrong);
    let mut wrong = base.clone(); wrong.chunks[0].slots[0].next = Some(PhysicalRowId { slot: 0, generation: 0 }); reject(wrong);
    let mut wrong = base.clone(); wrong.chunks[0].slots[1].generation = 1; reject(wrong);
    let mut wrong = base.clone(); wrong.head = Some(PhysicalRowId { slot: 9999, generation: 0 }); reject(wrong);
    let mut wrong = base.clone(); wrong.external_order = true; reject(wrong);
    let sparse = root.apply(root.plan(&[PhysicalRowId { slot: 1, generation: 0 }, PhysicalRowId { slot: 2, generation: 0 }], &[]).unwrap()).unwrap();
    let mut wrong = sparse.checkpoint_image121(); wrong.free[0] = wrong.free[1]; reject(wrong);
    let mut wrong = sparse.checkpoint_image121(); wrong.free[0] = 9999; reject(wrong);
    let mut wrong = sparse.checkpoint_image121(); wrong.free[0] = 0; reject(wrong);
    let reused = sparse.apply(sparse.plan(&[], &[vec![Value::I64(100)], vec![Value::I64(200)]]).unwrap()).unwrap();
    let mut wrong = reused.checkpoint_image121(); wrong.append_order = true; reject(wrong);
    let image = root.encode_checkpoint_frames1032().unwrap();
    let (_, frames) = image.native_frames().unwrap();
    let parsed = read_physical_frame1073(frames.get(0).unwrap(), CHUNK_SIZE).unwrap();
    let payload_at = frames.get(0).unwrap().len() - parsed.values.len();
    for (relative, value) in [(0, 31), (4, 0), (8, 255)] {
        let mut damaged = frames.get(0).unwrap().bytes().to_vec(); damaged[payload_at + relative] = value;
        let mut new_frames: kernel_durability::PhysicalFrames1095 = frames.iter().map(|f|Arc::clone(f.unwrap())).collect();
        new_frames.set(0, Arc::new(kernel_durability::PhysicalChunkFrame1032::new(PhysicalAllocation::adopt(damaged)).unwrap()));
        let header = PhysicalAllocation::adopt(image.native_metadata().unwrap().to_vec());
        let rehashed = kernel_durability::PhysicalImageBytes1032::admit_native_owner1097(header, image.native_free1097().unwrap().iter().flat_map(|p|p.unwrap().slots().collect::<Vec<_>>()).collect(), new_frames).unwrap();
        assert!(ChunkAuthority62::recover_native_image1032(&rehashed).is_err());
    }
}

#[cfg(test)]
#[test]
fn cont1087_certified_native_frame_reuse_matches_cold() {
    let root = ChunkAuthority62::install_rows(&[PhysicalShape63::I64],
        (0..96).map(|i| vec![Value::I64(i)]), ChunkCodec::TypedColumnsV3).unwrap();
    let base = root.encode_checkpoint_frames1032().unwrap();
    let prior = ChunkAuthority62::recover_native_image1032(&base).unwrap();
    let changed = prior.apply(prior.plan(&[PhysicalRowId { slot: 1, generation: 0 }],
        &[vec![Value::I64(100)]]).unwrap()).unwrap();
    let frames = changed.encode_checkpoint_frames1032().unwrap();
    let reused = ChunkAuthority62::recover_native_image_reusing1087(&frames, Some(&prior)).unwrap();
    let cold = ChunkAuthority62::recover_native_image1032(&frames).unwrap();
    assert!(Arc::ptr_eq(&prior.chunks[1], &reused.chunks[1]));
    assert!(!Arc::ptr_eq(&prior.chunks[0], &reused.chunks[0]));
    assert_eq!(reused.ordered().unwrap(), cold.ordered().unwrap());
    assert_eq!(reused.encode_checkpoint1030().unwrap(), cold.encode_checkpoint1030().unwrap());
    let parsed = kernel_durability::PhysicalImageBytes1032::parse_serialized(&frames.to_vec().unwrap()).unwrap();
    let fresh = ChunkAuthority62::recover_native_image_reusing1087(&parsed, Some(&prior)).unwrap();
    assert!(!Arc::ptr_eq(&prior.chunks[1], &fresh.chunks[1]));
    assert_eq!(fresh.encode_checkpoint1030().unwrap(), cold.encode_checkpoint1030().unwrap());
}

#[cfg(test)]
#[test]
fn cont1097_lazy_native_issuer_free_pages_and_aba() {
    use kernel_durability::PhysicalImageBytes1032;
    for size in [4096usize,32768] {
        let root=ChunkAuthority62::install_rows(&[PhysicalShape63::I64],
            (0..size).map(|i|vec![Value::I64(i as i64)]),ChunkCodec::TypedColumnsV3).unwrap();
        let removes=(0..size).step_by(2).map(|slot|PhysicalRowId{slot,generation:0}).collect::<Vec<_>>();
        let sparse=root.apply(root.plan(&removes,&[]).unwrap()).unwrap();
        assert!(sparse.chunks.iter().all(|c|c.checkpoint_frame1032.get().is_none()));
        let image=sparse.encode_checkpoint_frames1032().unwrap();
        assert!(sparse.chunks.iter().all(|c|c.checkpoint_frame1032.get().is_none()));
        assert_eq!(image.native_free1097().unwrap().slot_len(),size/2);
        let header=image.native_metadata().unwrap().len();
        assert!(header<160);
        let pages=image.native_free1097().unwrap();
        assert_eq!(pages.get(0).unwrap().bytes().len(),256);
        assert_eq!(pages.get(pages.len()-1).unwrap().bytes().len(),256);
        assert!(pages.get(pages.len()).is_err());
        let (_,frames)=image.native_frames().unwrap();
        frames.get(0).unwrap();
        assert!(frames.get(frames.len()).is_err());
        assert_eq!(sparse.chunks.iter().filter(|c|c.checkpoint_frame1032.get().is_some()).count(),1);
        let next=sparse.apply(sparse.plan(&[PhysicalRowId{slot:1,generation:0}],&[vec![Value::I64(999_999)]]).unwrap()).unwrap();
        let changed=next.encode_checkpoint_frames1032().unwrap();
        let full=changed.to_vec().unwrap();
        let raw=next.checkpoint_image121().encode_bytes177().unwrap();
        assert_eq!(full,raw);
        let parsed=PhysicalImageBytes1032::parse_serialized(&full).unwrap();
        let cold=ChunkAuthority62::recover_native_image1032(&parsed).unwrap();
        assert_eq!(cold.ordered().unwrap(),next.ordered().unwrap());
        assert_eq!(cold.page_root_digest121(),next.page_root_digest121());
        println!("CONT1097_LAZY size={size} free_pages={} header={header} initial_frames=0 requested_frames=1",pages.len());
    }
}


#[test]
fn cont1377_native_physical_cold_staging_same_wire_and_one_short(){
    use std::{alloc::Layout,sync::atomic::AtomicUsize};
    let shapes=[PhysicalShape63::Text,PhysicalShape63::I64];
    let word=Value::Text("Y".repeat(300*1024).into());
    let rows=(0..66i64).map(|i|vec![if i==0{word.clone()}else{Value::Text("p".into())},Value::I64(i)]);
    for codec in [ChunkCodec::RowMajorV1,ChunkCodec::ColumnMajorV2,ChunkCodec::TypedColumnsV3]{
        let source=ChunkAuthority62::install_rows(&shapes,rows.clone(),codec).unwrap();
        let image=source.encode_checkpoint_frames1032().unwrap();
        let run=|cap|{
            let mut work=kernel_query::OccurrenceWork1105::new(usize::MAX).with_native_cold_scan1265().with_covered_scratch_limit1241(cap);
            let fresh=ChunkAuthority62::recover_native_image_accounted1376(&image,&mut work);
            (fresh,work)
        };
        let (actual,mut work)=run(usize::MAX);
        let fresh=actual.unwrap();
        assert_eq!(fresh.encode_checkpoint_frames1032().unwrap(),image);
        assert!(fresh.visit_physical_fifo_borrowed(|_,_|Ok(())).is_ok());
        let arc=Layout::new::<(AtomicUsize,AtomicUsize)>();
        let chunks=image.native_frames().unwrap().1.len();
        let mut resident=arc.size()+arc.extend(Layout::array::<PhysicalShape63>(shapes.len()).unwrap()).unwrap().0.pad_to_align().size()+
            chunks*arc.extend(Layout::new::<PhysicalChunk62>()).unwrap().0.pad_to_align().size()+
            kernel_model::PayloadVec::<u8>::requested_layout_bytes(300*1024).unwrap();
        for physical in fresh.chunks.iter(){
            resident+=physical.metadata.capacity_bytes();
            resident+=match &physical.cells{
                EncodedCells62::RowMajor(rows)=>std::mem::size_of::<Option<Arc<kernel_query::Row>>>()*rows.capacity()+
                    rows.iter().flatten().map(|row|{
                        std::mem::size_of::<Value>()*row.capacity()+arc.extend(Layout::new::<kernel_query::Row>()).unwrap().0.pad_to_align().size()
                    }).sum::<usize>(),
                EncodedCells62::ColumnMajor(columns)=>std::mem::size_of::<NativeVec<Option<Arc<Value>>>>()*columns.capacity()+
                    columns.iter().map(|column|{
                        std::mem::size_of::<Option<Arc<Value>>>()*column.capacity()+column.iter().flatten().count()*
                            arc.extend(Layout::new::<Value>()).unwrap().0.pad_to_align().size()
                    }).sum::<usize>(),
                EncodedCells62::TypedColumns(columns)=>std::mem::size_of::<TypedNativeColumn62>()*columns.capacity()+
                    columns.iter().map(|column|match column{
                        TypedNativeColumn62::Text(data)=>std::mem::size_of::<Option<kernel_model::PayloadText>>()*data.capacity(),
                        TypedNativeColumn62::I64(data)=>std::mem::size_of::<Option<i64>>()*data.capacity(),
                        _=>panic!("both fixture columns are natively specialized"),
                    }).sum::<usize>(),
            };
        }
        resident+=fresh.chunks.radix_requested_layout1396().unwrap()+fresh.free.radix_requested_layout1396().unwrap()
            +fresh.page_directory121.requested_layout1396().unwrap();
        assert_eq!(work.native_cold_placement_resident1349(),resident);
        let peak=work.covered_scratch_peak1241();
        assert!(peak>resident);
        assert!(matches!(run(peak-1).0,Err(PhysicalExecutionError::Query(kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105))));
        assert!(run(peak).0.is_ok());
        drop(fresh);
        work.release_native_cold_placement1377(resident);
        assert_eq!(work.native_cold_placement_resident1349(),0);
        println!("CONT1377_PHYSICAL_STAGING codec={codec:?} rows=66 peak={peak} retained_headers={resident} same_wire=true one_short=true PASS");
    }
}

#[test]
fn cont1389_typed_column_observed_transition_accounts_actual_native_layout(){
    use std::alloc::Layout;
    let whole=[None,Some(Value::Text("Y".repeat(300*1024).into())),Some(Value::I64(12)),Some(Value::Text("small".into())),None];
    let mut warm=TypedNativeColumn62::general(0);
    for value in whole.clone(){warm.push(value);}
    let run=|cap|{
        let mut work=kernel_query::OccurrenceWork1105::new(0).with_native_cold_scan1265().with_covered_scratch_limit1241(cap);
        let mut col=TypedNativeColumn62::general(0);
        let mut ledger=ColdDecodedCells1388{work:Some(&mut work),payload:0,arrays:0,rejected:None};
        let result=whole.clone().into_iter().try_for_each(|cell|ledger.typed_push1388(&mut col,cell));
        let resident=ledger.arrays;
        drop(ledger);
        (result,col,resident,work.covered_scratch_peak1241())
    };
    let (result,col,resident,peak)=run(usize::MAX);
    result.unwrap();
    for i in 0..whole.len(){assert_eq!(col.value(i),warm.value(i));}
    let TypedNativeColumn62::General(data)=col else{panic!("typed text followed by integer must promote");};
    // Initial Text array is fixed. Exact two occupied Values are
    // retained at promotion, then one independent 2 -> 4 geometric grow.
    let at_promotion=Layout::array::<Value>(2).unwrap().size();
    let general=Layout::array::<Value>(4).unwrap().size();
    let specialised=Layout::array::<Option<kernel_model::PayloadText>>(32).unwrap().size();
    assert_eq!(data.values.len(),3);
    assert_eq!(data.values.capacity(),4);
    assert_eq!(resident,general);
    assert_eq!(peak,(at_promotion+specialised).max(at_promotion+general));
    assert!(run(peak-1).0.is_err());
    assert!(run(peak).0.is_ok());
    println!("CONT1389_NATIVE_TYPED_COLUMN retired_specialized={specialised} final_resident={resident} peak={peak} exact_owner=true one_short=true PASS");
}

#[test]
fn cont1406_cold_passthrough_matches_exact_original_wire_with_one_native_decode(){
    use kernel_durability::PhysicalImageBytes1032;
    for codec in [ChunkCodec::RowMajorV1,ChunkCodec::ColumnMajorV2,ChunkCodec::TypedColumnsV3]{
        let text=Value::Text("R".repeat(300*1024).into());
        let shapes=[PhysicalShape63::Text,PhysicalShape63::I64];
        let rows=(0..35).map(|i|vec![text.clone(),Value::I64(i)]);
        let source=ChunkAuthority62::install_rows(&shapes,rows,codec).unwrap();
        let image=source.encode_checkpoint_frames1032().unwrap();
        let thin=source.apply(source.plan(&[PhysicalRowId{slot:0,generation:0}],&[]).unwrap()).unwrap();
        let different=thin.encode_checkpoint_frames1032().unwrap();
        let wire=image.to_vec().unwrap();
        let flat=PhysicalImageBytes1032::from(wire.clone());
        assert!(flat.native_frames().is_none());
        let run=|candidate:&PhysicalImageBytes1032|{
            let mut work=kernel_query::OccurrenceWork1105::new(usize::MAX).with_native_cold_scan1265();
            let (fresh,equal)=ChunkAuthority62::recover_native_image_with_passthrough1405(candidate,&mut work,Some(&source)).unwrap();
            assert_eq!(equal, image==*candidate);
            assert_eq!(candidate.clone(),fresh.encode_checkpoint_frames1032().unwrap());
            equal
        };
        assert!(run(&image));
        assert!(run(&flat));
        assert!(!run(&different));
        let mut bad=wire;
        *bad.last_mut().unwrap()^=1;
        let mut work=kernel_query::OccurrenceWork1105::new(usize::MAX).with_native_cold_scan1265();
        assert!(ChunkAuthority62::recover_native_image_with_passthrough1405(&bad.into(),&mut work,Some(&source)).is_err());
    }
}

#[test]
fn cont1413_flat_native_owner_admits_before_copy_and_transfers_only_chunk_bytes(){
    use cfmd_allocator::KernelAllocationCensus;
    use kernel_durability::{PhysicalChunkFrame1032,PhysicalImageBytes1032};
    use std::{alloc::Layout,sync::atomic::AtomicUsize};
    let text=Value::Text("S".repeat(300*1024).into());
    let root=ChunkAuthority62::install_rows(&[PhysicalShape63::Text],(0..65).map(|i|
        vec![if i!=0{Value::Text("short".into())}else{text.clone()}]),ChunkCodec::TypedColumnsV3).unwrap();
    let sparse=root.apply(root.plan(&[PhysicalRowId{slot:1,generation:0}],&[]).unwrap()).unwrap();
    let image=sparse.encode_checkpoint_frames1032().unwrap();
    let wire=image.to_vec().unwrap();
    let flat=PhysicalImageBytes1032::from(wire.clone());
    let plan=flat.plan_opaque_native1412().unwrap().unwrap();
    let frames=image.native_frames().unwrap().1;
    let arc=Layout::new::<(AtomicUsize,AtomicUsize)>().extend(Layout::new::<PhysicalChunkFrame1032>()).unwrap().0.pad_to_align().size();
    let expected=(0..frames.len()).map(|i|frames.get(i).unwrap().len()+arc).sum::<usize>();
    assert_eq!(plan.chunk_backing_layout(),expected);
    assert!(plan.requested_layout()>expected);
    let work=|cap|kernel_query::OccurrenceWork1105::new(usize::MAX).with_native_cold_scan1265().with_covered_scratch_limit1241(cap);
    let before=KernelAllocationCensus::snapshot();
    assert!(ChunkAuthority62::recover_native_image_with_passthrough1405(&flat,&mut work(plan.requested_layout()-1),None).is_err());
    let refused=KernelAllocationCensus::snapshot();
    assert_eq!(refused.physical.requested_bytes,before.physical.requested_bytes);
    let mut regular=work(usize::MAX);
    let norm=ChunkAuthority62::recover_native_image_with_passthrough1405(&image,&mut regular,None).unwrap().0;
    let mut measured=work(usize::MAX);
    let recovered=ChunkAuthority62::recover_native_image_with_passthrough1405(&flat,&mut measured,None).unwrap().0;
    assert_eq!(recovered.page_root_digest121(),norm.page_root_digest121());
    assert_eq!(recovered.encode_checkpoint_frames1032().unwrap().to_vec().unwrap(),wire);
    assert_eq!(measured.native_cold_placement_resident1349()-regular.native_cold_placement_resident1349(),expected);
    let peak=measured.covered_scratch_peak1241();
    assert!(ChunkAuthority62::recover_native_image_with_passthrough1405(&flat,&mut work(peak),None).is_ok());
    assert!(ChunkAuthority62::recover_native_image_with_passthrough1405(&flat,&mut work(peak-1),None).is_err());
    println!("CONT1413_OPAQUE_NATIVE plan={} retained_chunks={expected} paired_peak={peak} PASS",plan.requested_layout());
}
