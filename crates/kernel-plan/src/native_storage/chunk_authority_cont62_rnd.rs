use super::*;
use cfmd_allocator::NativeAllocation;
type NativeVec<T> = Vec<T, NativeAllocation>;

fn chunk_buffer<T>() -> NativeVec<T> { NativeVec::with_capacity_in(CHUNK_SIZE, NativeAllocation) }
fn chunk_filled<T: Clone>(value: T, len: usize) -> NativeVec<T> {
    let mut values = NativeVec::with_capacity_in(CHUNK_SIZE.max(len), NativeAllocation);
    values.resize(len, value);
    values
}

use std::{collections::BTreeSet, sync::Arc};
use super::physical_page_directory121::{
    PhysicalDirectoryAnchor122, PhysicalDirectoryDiskError122, PhysicalPageDirectory121,
    PhysicalPageProof121, PhysicalPayloadRootAnchor124,
};
use sha2::{Digest, Sha256};
#[cfg(test)]
use std::{hint::black_box, time::Instant};

const CHUNK_SIZE: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ChunkCodec {
    RowMajorV1,
    ColumnMajorV2,
    TypedColumnsV3,
}

// Physical shape is independent from the on-chunk encoding version.
// A compiled semantic canonicalizer remains responsible for algebraic types.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PhysicalShape63 {
    Any,
    Unit,
    Bool,
    I64,
    F64,
    Text,
    LiveEntity(SemanticId),
    HistoricalEntity(SemanticId),
}

impl PhysicalShape63 {
    fn accepts(self, value: &Value) -> bool {
        match (self, value) {
            (Self::Any, _)
            | (Self::Unit, Value::Unit)
            | (Self::Bool, Value::Bool(_))
            | (Self::I64, Value::I64(_))
            | (Self::F64, Value::F64Bits(_))
            | (Self::Text, Value::Text(_)) => true,
            (Self::LiveEntity(ty), Value::LiveEntityRef { entity_type, .. })
            | (Self::HistoricalEntity(ty), Value::HistoricalEntityId { entity_type, .. }) => {
                ty == *entity_type
            }
            _ => false,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Slot62 {
    generation: u64,
    live: bool,
    previous: Option<PhysicalRowId>,
    next: Option<PhysicalRowId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ExternalSlot62 {
    generation: u64,
    live: bool,
}

// Exactly one slot layout is present in any physical chunk. The external
// layout does not allocate or preserve linked-order metadata.
#[derive(Clone, Debug)]
enum SlotMetadata62 {
    Linked(NativeVec<Slot62>),
    External(NativeVec<ExternalSlot62>),
}

impl SlotMetadata62 {
    fn empty(external: bool) -> Self {
        if external {
            Self::External(chunk_buffer())
        } else {
            Self::Linked(chunk_buffer())
        }
    }

    fn len(&self) -> usize {
        match self {
            Self::Linked(items) => items.len(),
            Self::External(items) => items.len(),
        }
    }

    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn get(&self, index: usize) -> Option<Slot62> {
        match self {
            Self::Linked(items) => items.get(index).copied(),
            Self::External(items) => items.get(index).map(|slot| Slot62 {
                generation: slot.generation,
                live: slot.live,
                previous: None,
                next: None,
            }),
        }
    }

    fn iter(&self) -> impl Iterator<Item = Slot62> + '_ {
        (0..self.len()).map(|index| self.get(index).expect("slot within range"))
    }

    fn push(&mut self, slot: Slot62) {
        match self {
            Self::Linked(items) => items.push(slot),
            Self::External(items) => items.push(ExternalSlot62 {
                generation: slot.generation,
                live: slot.live,
            }),
        }
    }

    fn replace(&mut self, index: usize, slot: Slot62) {
        match self {
            Self::Linked(items) => items[index] = slot,
            Self::External(items) => {
                items[index] = ExternalSlot62 {
                    generation: slot.generation,
                    live: slot.live,
                }
            }
        }
    }

    fn set_next(&mut self, index: usize, next: Option<PhysicalRowId>) {
        match self {
            Self::Linked(items) => items[index].next = next,
            Self::External(_) => unreachable!("external order has no physical links"),
        }
    }

    fn set_previous(&mut self, index: usize, previous: Option<PhysicalRowId>) {
        match self {
            Self::Linked(items) => items[index].previous = previous,
            Self::External(_) => unreachable!("external order has no physical links"),
        }
    }

    fn set_last_next(&mut self, next: PhysicalRowId) {
        match self {
            Self::Linked(items) => {
                if let Some(last) = items.last_mut() {
                    last.next = Some(next);
                }
            }
            Self::External(_) => unreachable!("external order has no physical links"),
        }
    }

    fn capacity_bytes(&self) -> usize {
        match self {
            Self::Linked(items) => items.capacity() * std::mem::size_of::<Slot62>(),
            Self::External(items) => items.capacity() * std::mem::size_of::<ExternalSlot62>(),
        }
    }

    #[cfg(test)]
    fn set_generation(&mut self, index: usize, generation: u64) {
        match self {
            Self::Linked(items) => items[index].generation = generation,
            Self::External(items) => items[index].generation = generation,
        }
    }
}

#[derive(Clone, Debug)]
enum EncodedCells62 {
    RowMajor(NativeVec<Option<Arc<kernel_query::Row>>>),
    ColumnMajor(NativeVec<NativeVec<Option<Arc<Value>>>>),
    TypedColumns(NativeVec<TypedNativeColumn62>),
}

/// Compact native cells: rank(popcount(bitmap below slot)) is the
/// unique position of the slot's Value in this 32-slot column. Values carry
/// their own immutable nested backing; no per-cell outer Arc allocation.
#[derive(Clone,Debug)]
struct GeneralSlotSlab1552{
    slots:u8,
    occupied:u32,
    values:NativeVec<Value>,
}
impl GeneralSlotSlab1552{
    fn new(slots:usize)->Self{
        assert!(slots<=CHUNK_SIZE);
        Self::with_occupied_capacity1553(slots,0)
    }
    fn with_occupied_capacity1553(slots:usize,live:usize)->Self{
        assert!(live<=slots&&slots<=CHUNK_SIZE);
        Self{slots:slots as u8,occupied:0,values:NativeVec::with_capacity_in(live,NativeAllocation)}
    }
    fn len(&self)->usize{self.slots as usize}
    fn is_empty(&self)->bool{self.occupied==0}
    fn next_grow_capacity1554(&self)->Option<usize>{
        (self.values.len()==self.values.capacity()).then(||(self.values.capacity()*2).clamp(4,CHUNK_SIZE))
    }
    fn rank(&self,bit:u32)->usize{(self.occupied&(bit-1)).count_ones() as usize}
    fn get(&self,slot:usize)->Option<&Value>{
        if slot>=self.len(){return None;}
        let bit=1u32<<slot;
        if self.occupied&bit==0{return None;}
        self.values.get(self.rank(bit))
    }
    fn push_null(&mut self){
        assert!(self.len()<CHUNK_SIZE);
        self.slots+=1;
    }
    fn put(&mut self,slot:usize,value:Option<Value>){
        assert!(slot<self.len());
        let bit=1u32<<slot;
        let rank=self.rank(bit);
        match (self.occupied&bit!=0,value){
            (true,Some(value))=>self.values[rank]=value,
            (true,None)=>{self.values.remove(rank);self.occupied&=!bit;},
            (false,None)=>{},
            (false,Some(value))=>{
                if let Some(new)=self.next_grow_capacity1554(){
                    self.values.reserve_exact(new-self.values.len());
                }
                self.values.insert(rank,value);
                self.occupied|=bit;
            }
        }
        debug_assert_eq!(self.values.len(),self.occupied.count_ones() as usize);
    }
}

#[derive(Clone, Debug)]
enum TypedNativeColumn62 {
    Bool(NativeVec<Option<bool>>),
    I64(NativeVec<Option<i64>>),
    F64(NativeVec<Option<u64>>),
    Text(NativeVec<Option<kernel_model::PayloadText>>),
    Unit(NativeVec<bool>),
    General(GeneralSlotSlab1552),
}

impl TypedNativeColumn62 {
    fn general(len: usize) -> Self {
        Self::General(GeneralSlotSlab1552::new(len))
    }

    fn specialized(value: &Value, size: usize) -> Option<Self> {
        Self::specialized_sized1646(value,size,CHUNK_SIZE.max(size))
    }
    fn specialized_sized1646(value:&Value,size:usize,capacity:usize)->Option<Self>{
        fn filled<T:Clone>(value:T,len:usize,capacity:usize)->NativeVec<T>{
            let mut rows=Vec::with_capacity_in(capacity,NativeAllocation);
            rows.resize(len,value);rows
        }
        Some(match value{
            Value::Bool(_)=>Self::Bool(filled(None,size,capacity)),
            Value::I64(_)=>Self::I64(filled(None,size,capacity)),
            Value::F64Bits(_)=>Self::F64(filled(None,size,capacity)),
            Value::Text(_)=>Self::Text(filled(None,size,capacity)),
            Value::Unit=>Self::Unit(filled(false,size,capacity)),
            _=>return None,
        })
    }

    fn len(&self) -> usize {
        match self {
            Self::Bool(v) => v.len(),
            Self::I64(v) => v.len(),
            Self::F64(v) => v.len(),
            Self::Text(v) => v.len(),
            Self::Unit(v) => v.len(),
            Self::General(v) => v.len(),
        }
    }

    fn value(&self, at: usize) -> Option<Value> {
        match self {
            Self::Bool(v) => v.get(at)?.map(Value::Bool),
            Self::I64(v) => v.get(at)?.map(Value::I64),
            Self::F64(v) => v.get(at)?.map(Value::F64Bits),
            Self::Text(v) => v.get(at)?.as_ref().map(|s| Value::Text(s.clone())),
            Self::Unit(v) => v.get(at)?.then_some(Value::Unit),
            Self::General(v) => v.get(at).cloned(),
        }
    }

    fn replace(&mut self, at: usize, value: Option<Value>) {
        if let Self::General(items) = self
            && let Some(value) = &value
            && items.is_empty()
        {
            if let Some(specialized) = Self::specialized(value, items.len()) {
                *self = specialized;
            }
        }
        let representable = match (&*self, &value) {
            (_, None) | (Self::General(_), _) => true,
            (Self::Bool(_), Some(Value::Bool(_)))
            | (Self::I64(_), Some(Value::I64(_)))
            | (Self::F64(_), Some(Value::F64Bits(_)))
            | (Self::Text(_), Some(Value::Text(_)))
            | (Self::Unit(_), Some(Value::Unit)) => true,
            _ => false,
        };
        if !representable {
            let size = self.len();
            let live=(0..size).filter(|&slot| if slot==at{value.is_some()}else{
                match &*self{
                    Self::Bool(v)=>v[slot].is_some(),Self::I64(v)=>v[slot].is_some(),
                    Self::F64(v)=>v[slot].is_some(),Self::Text(v)=>v[slot].is_some(),
                    Self::Unit(v)=>v[slot],Self::General(v)=>v.get(slot).is_some(),
                }
            }).count();
            let mut general=GeneralSlotSlab1552::with_occupied_capacity1553(size,live);
            for slot in 0..size{
                if slot!=at{general.put(slot,self.value(slot));}
            }
            general.put(at,value);
            *self=Self::General(general);
            return;
        }
        match (self, value) {
            (Self::Bool(v), Some(Value::Bool(x))) => v[at] = Some(x),
            (Self::I64(v), Some(Value::I64(x))) => v[at] = Some(x),
            (Self::F64(v), Some(Value::F64Bits(x))) => v[at] = Some(x),
            (Self::Text(v), Some(Value::Text(x))) => v[at] = Some(x),
            (Self::Unit(v), Some(Value::Unit)) => v[at] = true,
            (Self::Bool(v), None) => v[at] = None,
            (Self::I64(v), None) => v[at] = None,
            (Self::F64(v), None) => v[at] = None,
            (Self::Text(v), None) => v[at] = None,
            (Self::Unit(v), None) => v[at] = false,
            (Self::General(v), x) => v.put(at,x),
            _ => unreachable!("typed column representability was checked"),
        }
    }

    fn push(&mut self, value: Option<Value>) {
        let at = self.len();
        if let Self::General(items) = self
            && let Some(input) = &value
            && items.is_empty()
            && let Some(specialized) = Self::specialized(input, at + 1)
        {
            *self = specialized;
            self.replace(at, value);
            return;
        }
        match self {
            Self::Bool(v) => v.push(None),
            Self::I64(v) => v.push(None),
            Self::F64(v) => v.push(None),
            Self::Text(v) => v.push(None),
            Self::Unit(v) => v.push(false),
            Self::General(v) => v.push_null(),
        }
        self.replace(at, value);
    }
}

impl EncodedCells62 {
    fn empty(codec: ChunkCodec, column_count: usize) -> Self {
        match codec {
            ChunkCodec::RowMajorV1 => Self::RowMajor(chunk_buffer()),
            ChunkCodec::ColumnMajorV2 => {
                let mut columns = NativeVec::with_capacity_in(column_count, NativeAllocation);
                columns.resize_with(column_count, chunk_buffer);
                Self::ColumnMajor(columns)
            }
            ChunkCodec::TypedColumnsV3 => {
                let mut columns = NativeVec::with_capacity_in(column_count, NativeAllocation);
                columns.resize_with(column_count, || TypedNativeColumn62::general(0));
                Self::TypedColumns(columns)
            }
        }
    }

    fn append_deleted(&mut self) {
        match self {
            Self::RowMajor(rows) => rows.push(None),
            Self::ColumnMajor(columns) => {
                for column in columns {
                    column.push(None);
                }
            }
            Self::TypedColumns(columns) => {
                for column in columns {
                    column.push(None);
                }
            }
        }
    }

    pub(crate) fn row(&self, at: usize) -> Option<kernel_query::Row> {
        match self {
            Self::RowMajor(rows) => rows.get(at)?.as_ref().map(|row| row.as_ref().clone()),
            Self::ColumnMajor(columns) => columns
                .iter()
                .map(|column| column.get(at)?.as_ref().map(|value| value.as_ref().clone()))
                .collect(),
            Self::TypedColumns(columns) => columns.iter().map(|column| column.value(at)).collect(),
        }
    }

    fn i64_at(&self, at: usize, column: usize) -> Option<i64> {
        match self {
            Self::RowMajor(rows) => match rows.get(at)?.as_ref()?.get(column)? {
                Value::I64(value) => Some(*value),
                _ => None,
            },
            Self::ColumnMajor(columns) => match columns.get(column)?.get(at)?.as_ref()?.as_ref() {
                Value::I64(value) => Some(*value),
                _ => None,
            },
            Self::TypedColumns(columns) => match columns.get(column)? {
                TypedNativeColumn62::I64(values) => *values.get(at)?,
                TypedNativeColumn62::General(values) => match values.get(at)? {
                    Value::I64(value) => Some(*value),
                    _ => None,
                },
                _ => None,
            },
        }
    }

    fn value(&self, at: usize, col: usize) -> Option<&Value> {
        match self {
            Self::RowMajor(rows) => rows.get(at)?.as_ref()?.get(col),
            Self::ColumnMajor(columns) => columns.get(col)?.get(at)?.as_deref(),
            Self::TypedColumns(_) => None,
        }
    }

    // Packed typed columns have no borrowed `Value` enum to return. Read one
    // scalar without allocating/materializing an entire physical row.
    fn value_owned(&self, at: usize, col: usize) -> Option<Value> {
        match self {
            Self::TypedColumns(columns) => columns.get(col)?.value(at),
            _ => self.value(at, col).cloned(),
        }
    }

    fn push(&mut self, row: kernel_query::Row) {
        match self {
            Self::RowMajor(rows) => rows.push(Some(Arc::new(row))),
            Self::ColumnMajor(columns) => {
                for (column, value) in columns.iter_mut().zip(row) {
                    column.push(Some(Arc::new(value)));
                }
            }
            Self::TypedColumns(columns) => {
                for (column, value) in columns.iter_mut().zip(row) {
                    column.push(Some(value));
                }
            }
        }
    }

    fn push_borrowed1457(&mut self,row:&[Value]){
        match self {
            Self::RowMajor(rows)=>rows.push(Some(Arc::new(row.to_vec()))),
            Self::ColumnMajor(columns)=>for (column,value) in columns.iter_mut().zip(row){
                column.push(Some(Arc::new(value.clone())));
            },
            Self::TypedColumns(columns)=>for (column,value) in columns.iter_mut().zip(row){
                column.push(Some(value.clone()));
            },
        }
    }

    fn replace_borrowed1488(&mut self,at:usize,row:&[Value]){
        match self {
            Self::RowMajor(rows)=>rows[at]=Some(Arc::new(row.to_vec())),
            Self::TypedColumns(columns)=>for (column,value) in columns.iter_mut().zip(row){
                column.replace(at,Some(value.clone()));
            },
            Self::ColumnMajor(columns)=>for (column,value) in columns.iter_mut().zip(row){
                column[at]=Some(Arc::new(value.clone()));
            },
        }
    }

    fn replace(&mut self, at: usize, row: Option<kernel_query::Row>) {
        match self {
            Self::RowMajor(rows) => rows[at] = row.map(Arc::new),
            Self::TypedColumns(columns) => match row {
                Some(row) => {
                    for (column, value) in columns.iter_mut().zip(row) {
                        column.replace(at, Some(value));
                    }
                }
                None => {
                    for column in columns {
                        column.replace(at, None);
                    }
                }
            },
            Self::ColumnMajor(columns) => match row {
                Some(row) => {
                    for (column, value) in columns.iter_mut().zip(row) {
                        column[at] = Some(Arc::new(value));
                    }
                }
                None => {
                    for column in columns {
                        column[at] = None;
                    }
                }
            },
        }
    }
}

#[derive(Debug)]
struct PhysicalChunk62 {
    charged_fixed1541:Option<kernel_query::ReplayHeaderCharge1257>,
    codec: ChunkCodec,
    metadata: SlotMetadata62,
    cells: EncodedCells62,
    checkpoint_len177: usize,
    checkpoint_dirty188: bool,
    checkpoint_frame1032: std::sync::OnceLock<Arc<kernel_durability::PhysicalChunkFrame1032>>,
}

impl Clone for PhysicalChunk62 {
    fn clone(&self)->Self{
        Self{charged_fixed1541:None,codec:self.codec,metadata:self.metadata.clone(),cells:self.cells.clone(),
            checkpoint_len177:self.checkpoint_len177,checkpoint_dirty188:self.checkpoint_dirty188,
            checkpoint_frame1032:self.checkpoint_frame1032.clone()}
    }
}
impl PhysicalChunk62 {
    fn empty_fixed_layout1562(codec:ChunkCodec,columns:usize,external:bool)->Result<usize,RelQueryError>{
        Self::empty_fixed_layout_sized1646(codec,columns,external,CHUNK_SIZE)
    }
    fn empty_fixed_layout_sized1646(codec:ChunkCodec,columns:usize,external:bool,rows:usize)->Result<usize,RelQueryError>{
        fn size<T>(count:usize)->Option<usize>{std::alloc::Layout::array::<T>(count).ok().map(|l|l.size())}
        let calc=||->Option<usize>{
            let h=std::alloc::Layout::new::<[std::sync::atomic::AtomicUsize;2]>()
                .extend(std::alloc::Layout::new::<Self>()).ok()?.0.pad_to_align().size();
            let m=if external{size::<ExternalSlot62>(CHUNK_SIZE)}else{size::<Slot62>(CHUNK_SIZE)}?;
            let a=match codec{
                ChunkCodec::RowMajorV1=>size::<Option<Arc<kernel_query::Row>>>(rows)?,
                ChunkCodec::ColumnMajorV2=>size::<NativeVec<Option<Arc<Value>>>>(columns)?
                    .checked_add(size::<Option<Arc<Value>>>(rows)?.checked_mul(columns)?)?,
                ChunkCodec::TypedColumnsV3=>size::<TypedNativeColumn62>(columns)?,
            };
            h.checked_add(m)?.checked_add(a)
        };
        calc().ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)
    }

    /// The exact Vec array request made by a clone (length), or owned
    /// allocation in the final chunk (capacity). Child payload Arcs are
    /// shared here and excluded by ownership rather than row length.
    fn fixed_layout1541(&self,cloned:bool)->Result<usize,RelQueryError>{
        fn buf<T>(v:&NativeVec<T>,cloned:bool)->Option<usize>{
            std::alloc::Layout::array::<T>(if cloned{v.len()}else{v.capacity()}).ok().map(|l|l.size())
        }
        let calc=||->Option<usize>{
            let h=std::alloc::Layout::new::<[std::sync::atomic::AtomicUsize;2]>()
                .extend(std::alloc::Layout::new::<Self>()).ok()?.0.pad_to_align().size();
            let m=match &self.metadata{SlotMetadata62::Linked(v)=>buf(v,cloned),SlotMetadata62::External(v)=>buf(v,cloned)}?;
            let a=match &self.cells{
                EncodedCells62::RowMajor(v)=>buf(v,cloned)?,
                EncodedCells62::ColumnMajor(v)=>v.iter().try_fold(buf(v,cloned)?,|s,c|s.checked_add(buf(c,cloned)?))?,
                EncodedCells62::TypedColumns(v)=>v.iter().try_fold(buf(v,cloned)?,|s,c|s.checked_add(match c{
                    TypedNativeColumn62::Bool(x)=>buf(x,cloned),TypedNativeColumn62::I64(x)=>buf(x,cloned),
                    TypedNativeColumn62::F64(x)=>buf(x,cloned),TypedNativeColumn62::Text(x)=>buf(x,cloned),
                    TypedNativeColumn62::Unit(x)=>buf(x,cloned),TypedNativeColumn62::General(x)=>buf(&x.values,cloned),
                }?))?,
            };
            h.checked_add(m)?.checked_add(a)
        };
        calc().ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)
    }

    fn push_fresh_borrowed1633(&mut self,slot:Slot62,row:&[Value],capacity:usize,work:Option<&mut kernel_query::OccurrenceWork1105>)
        ->Result<(),PhysicalExecutionError>{
        let Some(work)=work else{self.metadata.push(slot);self.cells.push_borrowed1457(row);return Ok(())};
        let budget=||RelQueryError::OccurrenceWorkBudgetExceeded1105;
        let plain=|size:usize,count:usize|size.checked_mul(count).ok_or_else(budget);
        fn extend_buffer<T>(buffer:&mut NativeVec<T>,capacity:usize,work:&mut kernel_query::OccurrenceWork1105)
            ->Result<(),PhysicalExecutionError>{
            if buffer.len()<buffer.capacity(){return Ok(());}
            let budget=||RelQueryError::OccurrenceWorkBudgetExceeded1105;
            if capacity<=buffer.len(){return Err(budget().into());}
            let size=std::alloc::Layout::array::<T>(capacity).map_err(|_|budget())?.size();
            let retired=std::alloc::Layout::array::<T>(buffer.capacity()).map_err(|_|budget())?.size();
            work.reserve_plan_layout1253(size)?;
            buffer.try_reserve_exact(capacity-buffer.len()).map_err(|_|budget())?;
            work.release_plan_layout1253(retired);Ok(())
        }
        match &mut self.metadata{
            SlotMetadata62::Linked(rows)=>extend_buffer(rows,capacity,work)?,
            SlotMetadata62::External(rows)=>extend_buffer(rows,capacity,work)?,
        }
        self.metadata.push(slot);
        match &mut self.cells{
            EncodedCells62::TypedColumns(columns)=>{
                for (column,value) in columns.iter_mut().zip(row){
                    if let TypedNativeColumn62::General(items)=column&&items.is_empty(){
                        let width=match value{
                            Value::Unit=>Some(std::mem::size_of::<bool>()),
                            Value::Bool(_)=>Some(std::mem::size_of::<Option<bool>>()),
                            Value::I64(_)=>Some(std::mem::size_of::<Option<i64>>()),
                            Value::F64Bits(_)=>Some(std::mem::size_of::<Option<u64>>()),
                            Value::Text(_)=>Some(std::mem::size_of::<Option<kernel_model::PayloadText>>()),
                            _=>None,
                        };
                        if let Some(width)=width{
                            let old=plain(std::mem::size_of::<Value>(),items.values.capacity())?;
                            work.reserve_plan_layout1253(plain(width,capacity)?)?;
                            let at=items.len();
                            *column=TypedNativeColumn62::specialized_sized1646(value,at+1,capacity).expect("checked native scalar");
                            column.replace(at,Some(value.clone()));
                            work.release_plan_layout1253(old);
                            continue;
                        }
                    }
                    // Fixed buffers may have shrunk to len on the single COW.
                    // Conversions use their own checked sparse-array request.
                    let use_general=match (&mut *column,value){
                        (TypedNativeColumn62::Bool(v),Value::Bool(_))=>{extend_buffer(v,capacity,work)?;false},
                        (TypedNativeColumn62::I64(v),Value::I64(_))=>{extend_buffer(v,capacity,work)?;false},
                        (TypedNativeColumn62::F64(v),Value::F64Bits(_))=>{extend_buffer(v,capacity,work)?;false},
                        (TypedNativeColumn62::Text(v),Value::Text(_))=>{extend_buffer(v,capacity,work)?;false},
                        (TypedNativeColumn62::Unit(v),Value::Unit)=>{extend_buffer(v,capacity,work)?;false},
                        (TypedNativeColumn62::General(_),_)=>false,
                        _=>true,
                    };
                    let (allocated,retired)=typed_column_push_layout1388(column,Some(value)).ok_or_else(budget)?;
                    work.reserve_plan_layout1253(allocated)?;
                    if use_general{
                        // A mismatched scalar would otherwise push a None
                        // into the old typed Vec (possibly growing it) only
                        // to discard it immediately in replace. The sparse
                        // conversion writes the prior occupied slots once.
                        let at=column.len();
                        let slots=allocated/std::mem::size_of::<Value>();
                        let mut general=GeneralSlotSlab1552::with_occupied_capacity1553(at+1,slots);
                        for i in 0..at{general.put(i,column.value(i));}
                        general.put(at,Some(value.clone()));
                        *column=TypedNativeColumn62::General(general);
                        work.release_plan_layout1253(retired);
                        continue;
                    }
                    column.push(Some(value.clone()));
                    work.release_plan_layout1253(retired);
                }
            },
            EncodedCells62::RowMajor(rows)=>{
                extend_buffer(rows,capacity,work)?;
                let shallow=plain(std::mem::size_of::<Value>(),row.len())?;
                let header=std::alloc::Layout::new::<[usize;2]>().extend(std::alloc::Layout::new::<kernel_query::Row>())
                    .map_err(|_|budget())?.0.pad_to_align().size();
                work.reserve_plan_layout1253(shallow.checked_add(header).ok_or_else(budget)?)?;
                rows.push(Some(Arc::new(row.to_vec())));
            },
            EncodedCells62::ColumnMajor(columns)=>{
                let header=std::alloc::Layout::new::<[usize;2]>().extend(std::alloc::Layout::new::<Value>())
                    .map_err(|_|budget())?.0.pad_to_align().size();
                for (column,value) in columns.iter_mut().zip(row){
                    extend_buffer(column,capacity,work)?;work.reserve_plan_layout1253(header)?;
                    column.push(Some(Arc::new(value.clone())));
                }
            }
        }
        let bytes=self.fixed_layout1541(false)?;
        if let Some(charge)=self.charged_fixed1541.as_mut(){charge.reconcile_owned_layout1335(bytes);}
        Ok(())
    }

    fn empty(codec: ChunkCodec, columns: usize, external: bool) -> Self {
        Self::empty_sized1646(codec,columns,external,CHUNK_SIZE)
    }
    fn empty_sized1646(codec:ChunkCodec,columns:usize,external:bool,capacity:usize)->Self{
        let metadata=if external{SlotMetadata62::External(NativeVec::with_capacity_in(capacity,NativeAllocation))}
            else{SlotMetadata62::Linked(NativeVec::with_capacity_in(capacity,NativeAllocation))};
        let cells=match codec{
            ChunkCodec::RowMajorV1=>EncodedCells62::RowMajor(NativeVec::with_capacity_in(capacity,NativeAllocation)),
            ChunkCodec::ColumnMajorV2=>{
                let mut out=NativeVec::with_capacity_in(columns,NativeAllocation);
                out.resize_with(columns,||NativeVec::with_capacity_in(capacity,NativeAllocation));
                EncodedCells62::ColumnMajor(out)
            },
            ChunkCodec::TypedColumnsV3=>EncodedCells62::empty(codec,columns),
        };
        Self {
            codec,metadata,cells,
            checkpoint_len177: 21,
            checkpoint_dirty188: false,
            charged_fixed1541:None,
            checkpoint_frame1032: std::sync::OnceLock::new(),
        }
    }

    fn exact_checkpoint_len177(&self, columns: usize) -> Result<usize, PhysicalExecutionError> {
        use kernel_durability::{checkpoint_text_encoded_len, checkpoint_value_encoded_len};
        let invalid = || PhysicalExecutionError::UnsupportedPhysicalPlan;
        let mut total = 1usize + 8 + 8 + 4;
        let mut add = |amount: usize| -> Result<(), PhysicalExecutionError> {
            total = total.checked_add(amount).ok_or_else(invalid)?;
            Ok(())
        };
        let id_len = |id: Option<PhysicalRowId>| if id.is_some() { 17 } else { 1 };
        let mut row_count = 0usize;
        for (at, slot) in self.metadata.iter().enumerate() {
            add(8 + id_len(slot.previous) + id_len(slot.next) + 1)?;
            if !slot.live { continue; }
            row_count = row_count.checked_add(1).ok_or_else(invalid)?;
            add(4)?;
            let row = BorrowedRow67 { cells: &self.cells, offset: at, columns };
            for column in 0..row.columns() {
                let count = match row.cell(column)? {
                    BorrowedCell67::Unit => 1,
                    BorrowedCell67::Bool(_) => 2,
                    BorrowedCell67::I64(_) | BorrowedCell67::F64Bits(_) => 9,
                    BorrowedCell67::Text(text) => checkpoint_text_encoded_len(text).map_err(|_| invalid())?,
                    BorrowedCell67::General(value) => checkpoint_value_encoded_len(value).map_err(|_| invalid())?,
                };
                add(count)?;
            }
        }
        if row_count > 1_000_000 || (row_count > 0 && columns > 1_000_000) {
            return Err(invalid());
        }
        Ok(total)
    }

    fn checkpoint_added_row_len187(row: &[Value]) -> Result<usize, PhysicalExecutionError> {
        use kernel_durability::{checkpoint_text_encoded_len, checkpoint_value_encoded_len};
        let invalid = || PhysicalExecutionError::UnsupportedPhysicalPlan;
        let mut length = 4usize;
        if row.len() > 1_000_000 { return Err(invalid()); }
        for value in row {
            let bytes = match value {
                Value::Unit => 1,
                Value::Bool(_) => 2,
                Value::I64(_) | Value::F64Bits(_) => 9,
                Value::Text(text) => checkpoint_text_encoded_len(text).map_err(|_| invalid())?,
                _ => checkpoint_value_encoded_len(value).map_err(|_| invalid())?,
            };
            length = length.checked_add(bytes).ok_or_else(invalid)?;
        }
        Ok(length)
    }

    fn reencode(&self, codec: ChunkCodec, columns: usize) -> Self {
        let mut replacement = Self {
            codec, metadata: self.metadata.clone(), cells: EncodedCells62::empty(codec, columns),
            checkpoint_len177: self.checkpoint_len177, checkpoint_dirty188: false,
            charged_fixed1541:None,
            checkpoint_frame1032: std::sync::OnceLock::new(),
        };
        for index in 0..self.metadata.len() {
            if self.metadata.get(index).expect("reencoded slot").live {
                replacement
                    .cells
                    .push(self.cells.row(index).expect("live chunk cell"));
            } else {
                replacement.cells.append_deleted();
            }
        }
        replacement
    }
}

#[derive(Debug,Default)]
struct PhysicalRootIdentity1565{
    issued:std::sync::OnceLock<kernel_durability::PhysicalImageBytes1032>,
    issuing:std::sync::Mutex<()>,
}

#[derive(Clone, Debug)]
pub(crate) struct ChunkAuthority62 {
    chunks: PersistentPhysicalVec<Arc<PhysicalChunk62>>,
    free: PersistentPhysicalVec<usize>,
    allocated: usize,
    live: usize,
    append_order: bool,
    external_order: bool,
    column_count: usize,
    shape: Arc<[PhysicalShape63]>,
    default_codec: ChunkCodec,
    head: Option<PhysicalRowId>,
    tail: Option<PhysicalRowId>,
    identity: Arc<PhysicalRootIdentity1565>,
    checkpoint_len177: usize,
    dirty_checkpoint_chunks177: NativeVec<usize>,
    committed_chunk_frontier119: NativeVec<usize>,
    page_directory121: PhysicalPageDirectory121,
}

type PhysicalDirectoryEdit1083 = (u8, u64, Option<[u8; 32]>);

// A small dirty frontier needs no separate heap allocation. Large frontiers
// use the existing physical allocation domain and the same sorted merge.
enum PhysicalDirectoryEdits1083 {
    Inline { entries: [PhysicalDirectoryEdit1083; 8], len: usize },
    Owned(Vec<PhysicalDirectoryEdit1083, cfmd_allocator::PhysicalAllocation>),
}

impl PhysicalDirectoryEdits1083 {
    fn with_capacity(capacity: usize) -> Self {
        if capacity <= 8 {
            Self::Inline { entries: [(0, 0, None); 8], len: 0 }
        } else {
            Self::Owned(Vec::with_capacity_in(capacity, cfmd_allocator::PhysicalAllocation))
        }
    }

    fn push(&mut self, entry: PhysicalDirectoryEdit1083) {
        match self {
            Self::Inline { entries, len } => { entries[*len] = entry; *len += 1; }
            Self::Owned(entries) => entries.push(entry),
        }
    }

    fn sorted_unique(&mut self) -> &[PhysicalDirectoryEdit1083] {
        let entries = match self {
            Self::Inline { entries, len } => &mut entries[..*len],
            Self::Owned(entries) => entries.as_mut_slice(),
        };
        entries.sort_unstable_by_key(|edit| (edit.0, edit.1));
        let mut len = 0;
        for i in 0..entries.len() {
            if len == 0 || (entries[len - 1].0, entries[len - 1].1) != (entries[i].0, entries[i].1) {
                entries[len] = entries[i];
                len += 1;
            }
        }
        &entries[..len]
    }
}

// Transient recovery image only. Never a second persistent physical owner.
#[derive(Debug)]
pub(crate) struct ExternalI64SlotImage {
    pub generation: u64,
    pub value: Option<i64>,
}

#[derive(Debug)]
pub(crate) struct ExternalI64ChunkImage {
    pub codec: ChunkCodec,
    pub slots: Vec<ExternalI64SlotImage>,
}

#[derive(Debug)]
pub(crate) struct ExternalI64PhysicalImage {
    pub chunks: Vec<ExternalI64ChunkImage>,
    pub free: Vec<usize>,
    pub allocated: usize,
    pub live: usize,
    pub append_order: bool,
    pub default_codec: ChunkCodec,
}

#[derive(Debug)]
pub(crate) struct PhysicalAdmission62 {
    source_identity: std::sync::Weak<PhysicalRootIdentity1565>,
    removed: Vec<PhysicalRowId>,
    inserted: Vec<(PhysicalRowId, kernel_query::Row)>,
}

impl PhysicalAdmission62 {
    pub(crate) fn inserted(&self) -> &[(PhysicalRowId, kernel_query::Row)] {
        &self.inserted
    }

    #[cfg(test)]
    pub(crate) fn removed(&self) -> &[PhysicalRowId] {
        &self.removed
    }
}

// CONT121: portable, physical-only checkpoint image. This is a TRANSIENT
// representation of the sole ChunkAuthority62 owner, not a retained mirror.
// Values, slot generations, FIFO links, free list and per-chunk codecs are exact.
// Semantic identity and B1 occurrence IDs are deliberately NOT serialized here:
// those belong to the enclosing revision/checkpoint contract.
#[cfg(test)]
#[derive(Clone, Debug)]
pub(crate) struct DirectPhysicalCheckpoint121 {
    shape: Vec<PhysicalShape63>,
    chunks: Vec<DirectChunkCheckpoint121>,
    free: Vec<usize>,
    allocated: usize,
    live: usize,
    append_order: bool,
    external_order: bool,
    default_codec: ChunkCodec,
    head: Option<PhysicalRowId>,
    tail: Option<PhysicalRowId>,
}

#[cfg(test)]
#[derive(Clone, Debug)]
struct DirectChunkCheckpoint121 {
    codec: ChunkCodec,
    slots: Vec<DirectSlotCheckpoint121>,
}

#[cfg(test)]
#[derive(Clone, Debug)]
struct DirectSlotCheckpoint121 {
    generation: u64,
    previous: Option<PhysicalRowId>,
    next: Option<PhysicalRowId>,
    row: Option<kernel_query::Row>,
}

pub(crate) struct PhysicalFreshBorrow1559<'a>{
    source_identity:std::sync::Weak<PhysicalRootIdentity1565>,
    removed:&'a[PhysicalRowId],rows:&'a[&'a[Value]],
    start:usize,end:usize,
}
impl PhysicalFreshBorrow1559<'_>{
    pub(crate) fn issued_ids(&self)->impl ExactSizeIterator<Item=PhysicalRowId>+'_{
        (self.start..self.end).map(|slot|PhysicalRowId{slot,generation:0})
    }
}

impl ChunkAuthority62 {
    fn checkpoint_header_len177(&self) -> Result<usize, PhysicalExecutionError> {
        let invalid = || PhysicalExecutionError::UnsupportedPhysicalPlan;
        // Framing, shape count, root counters / flags, free count and chunk count.
        let mut total = 8usize + 4 + 8 + 32 + 8 + 8 + 8 + 3 + 8 + 8;
        for shape in self.shape.iter() {
            total = total.checked_add(match shape {
                PhysicalShape63::LiveEntity(_) | PhysicalShape63::HistoricalEntity(_) => 17,
                _ => 1,
            }).ok_or_else(invalid)?;
        }
        for id in [self.head, self.tail] {
            total = total.checked_add(if id.is_some() { 17 } else { 1 }).ok_or_else(invalid)?;
        }
        total = total.checked_add(self.free.len().checked_mul(8).ok_or_else(invalid)?)
            .ok_or_else(invalid)?;
        Ok(total)
    }

    fn rebuild_checkpoint_len177(&mut self) -> Result<(), PhysicalExecutionError> {
        let invalid = || PhysicalExecutionError::UnsupportedPhysicalPlan;
        let mut total = self.checkpoint_header_len177()?;
        for index in 0..self.chunks.len() {
            let chunk = Arc::make_mut(&mut self.chunks[index]);
            chunk.checkpoint_len177 = chunk.exact_checkpoint_len177(self.column_count)?;
            chunk.checkpoint_dirty188 = false;
            total = total.checked_add(chunk.checkpoint_len177).ok_or_else(invalid)?;
        }
        self.checkpoint_len177 = total;
        self.dirty_checkpoint_chunks177.clear();
        self.rebuild_page_directory121()?;
        Ok(())
    }

    fn publish_checkpoint_delta177(&mut self, parent_header: usize, parent_chunk_count: usize)
        -> Result<(), PhysicalExecutionError>
    {
        let invalid = || PhysicalExecutionError::UnsupportedPhysicalPlan;
        let mut old_dirty_bytes = 0usize;
        let mut new_dirty_bytes = 0usize;
        std::mem::swap(&mut self.committed_chunk_frontier119, &mut self.dirty_checkpoint_chunks177);
        self.dirty_checkpoint_chunks177.clear();
        for &index in &self.committed_chunk_frontier119 {
            let chunk = Arc::make_mut(&mut self.chunks[index]);
            let updated = chunk.exact_checkpoint_len177(self.column_count)?;
            let prior = if index < parent_chunk_count { chunk.checkpoint_len177 } else { 0 };
            old_dirty_bytes = old_dirty_bytes.checked_add(prior).ok_or_else(invalid)?;
            new_dirty_bytes = new_dirty_bytes.checked_add(updated).ok_or_else(invalid)?;
            chunk.checkpoint_len177 = updated;
            chunk.checkpoint_dirty188 = false;
        }
        self.checkpoint_len177 = self.checkpoint_len177
            .checked_sub(parent_header).ok_or_else(invalid)?
            .checked_sub(old_dirty_bytes).ok_or_else(invalid)?
            .checked_add(self.checkpoint_header_len177()?).ok_or_else(invalid)?
            .checked_add(new_dirty_bytes).ok_or_else(invalid)?;
        Ok(())
    }

    pub(crate) fn page_root_digest121(&self) -> [u8; 32] {
        self.page_directory121.root_digest()
    }

    pub(crate) fn persist_page_directory122(
        &self,
        source: Option<(&Self, PhysicalDirectoryAnchor122)>,
        bytes: &mut Vec<u8>,
    ) -> Result<PhysicalDirectoryAnchor122, PhysicalDirectoryDiskError122> {
        match source {
            Some((previous, anchor)) => self.page_directory121.persist_successor122(
                &previous.page_directory121, anchor, bytes,
            ),
            None => self.page_directory121.persist_full122(bytes),
        }
    }

    pub(crate) fn persist_page_directory_to_stream123(
        &self,
        source: Option<(&Self, PhysicalDirectoryAnchor122)>,
        stream: &mut (impl std::io::Read + std::io::Write + std::io::Seek),
    ) -> Result<PhysicalDirectoryAnchor122, PhysicalDirectoryDiskError122> {
        match source {
            Some((previous, anchor)) => self.page_directory121.persist_successor_to_stream123(
                &previous.page_directory121, anchor, stream,
            ),
            None => self.page_directory121.persist_full_to_stream123(stream),
        }
    }

    pub(crate) fn persist_authenticated_physical_pages124(
        &self,
        source: Option<(&Self, PhysicalPayloadRootAnchor124)>,
        stream: &mut (impl std::io::Read + std::io::Write + std::io::Seek),
    ) -> Result<PhysicalPayloadRootAnchor124, PhysicalDirectoryDiskError122> {
        let source_directory = source.map(|(old, anchor)| (&old.page_directory121, anchor));
        self.page_directory121.persist_payloads_to_stream124(
            source_directory,
            stream,
            |kind, index| {
                let index = usize::try_from(index)
                    .map_err(|_| PhysicalDirectoryDiskError122::CapacityExceeded)?;
                match kind {
                    0 if index == 0 => self.root_metadata_bytes120().map(Some),
                    1 => self.free_page_bytes120(index),
                    2 => self.chunk_page_bytes119(index),
                    _ => return Err(PhysicalDirectoryDiskError122::InvalidNode),
                }
                .map_err(|_| PhysicalDirectoryDiskError122::InvalidNode)
            },
        )
    }

    pub(crate) fn page_proof121(&self, kind: u8, index: u64) -> PhysicalPageProof121 {
        self.page_directory121.prove(kind, index)
    }

    fn rebuild_page_directory121(&mut self)->Result<(),PhysicalExecutionError>{
        self.rebuild_page_directory_accounted1396(None)
    }

    fn rebuild_page_directory_accounted1396(&mut self,mut cold:Option<&mut kernel_query::OccurrenceWork1105>)
        ->Result<(),PhysicalExecutionError>{
        let _phase = cfmd_allocator::AllocationPhase::start("physical1073_directory_build");
        let invalid = || PhysicalExecutionError::UnsupportedPhysicalPlan;
        let free_pages = self.free.len().div_ceil(32);
        let count = 1usize.checked_add(free_pages).and_then(|n| n.checked_add(self.chunks.len())).ok_or_else(invalid)?;
        let budget=||kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105;
        let mut pages=Vec::new_in(cfmd_allocator::PhysicalAllocation);
        let mut scratch=Vec::new_in(cfmd_allocator::PhysicalAllocation);
        let admitted=if let Some(work)=cold.as_deref_mut(){
            let roster=std::alloc::Layout::array::<(u8,u64,[u8;32])>(count).map_err(|_|budget())?.size();
            let maximum=self.root_metadata_size1396().ok_or_else(budget)?
                .max(PhysicalChunk62::checkpoint_digest_prefix_capacity1396())
                .max(b"CFMD/FREE-PAGE/120".len()+16+32*8);
            let directory=PhysicalPageDirectory121::sorted_bulk_layout_upper1396(count).ok_or_else(budget)?;
            let sum=roster.checked_add(maximum).and_then(|n|n.checked_add(directory)).ok_or_else(budget)?;
            work.reserve_native_cold_layout1348(sum)?;
            scratch.try_reserve_exact(maximum).map_err(|_|budget())?;
            Some((sum,directory))
        }else{None};
        pages.try_reserve_exact(count).map_err(|_|invalid())?;
        self.write_root_metadata1083(&mut scratch)?;
        pages.push((0, 0, Sha256::digest(&scratch).into()));
        for index in 0..free_pages {
            if !self.write_free_page1083(index, &mut scratch)? { return Err(PhysicalExecutionError::InvalidRevisionTransition); }
            pages.push((1, u64::try_from(index).map_err(|_| invalid())?, Sha256::digest(&scratch).into()));
        }
        for (index, chunk) in self.chunks.iter().enumerate() {
            let digest=chunk.digest_borrowed_checkpoint1393(&mut scratch,self.column_count)?;
            pages.push((2,u64::try_from(index).map_err(|_|invalid())?,digest));
        }
        self.page_directory121=PhysicalPageDirectory121::from_sorted_pages1073(&pages).ok_or_else(invalid)?;
        if let (Some(work),Some((reserved,bound)))=(cold,admitted){
            let retained=self.page_directory121.requested_layout1396().ok_or_else(budget)?;
            if retained>bound{return Err(invalid());}
            drop(scratch);drop(pages);
            work.retain_native_cold_placement1349(reserved,retained)?;
        }
        Ok(())
    }

    #[cfg(test)]
    pub(crate) fn verify_full_page_directory121(&self) -> Result<bool, PhysicalExecutionError> {
        let mut rebuilt = self.clone();
        rebuilt.rebuild_page_directory121()?;
        Ok(self.page_directory121.root_digest() == rebuilt.page_directory121.root_digest())
    }

    fn fresh_directory_envelope1640(&self,source:&Self)->Result<(usize,usize),PhysicalExecutionError>{
        let budget=||RelQueryError::OccurrenceWorkBudgetExceeded1105;
        let mut bytes=0usize;
        let mut maximum=if self.committed_chunk_frontier119.is_empty(){0}else{PhysicalChunk62::checkpoint_digest_prefix_capacity1396()};
        if !self.root_metadata_eq1083(source){
            let root=self.root_metadata_size1396().ok_or_else(budget)?;
            bytes=root;maximum=maximum.max(root);
        }
        let first=self.free.len().min(source.free.len())/32;
        let end=self.free.len().max(source.free.len()).div_ceil(32);
        let free_count=if self.free.len()==source.free.len(){0}else{end-first};
        if free_count!=0{
            for index in first..end{
                let stored=self.free.len().saturating_sub(index.checked_mul(32).ok_or_else(budget)?).min(32);
                if stored==0{continue;}
                let size=b"CFMD/FREE-PAGE/120".len()+16+stored*8;
                bytes=bytes.checked_add(size).ok_or_else(budget)?;maximum=maximum.max(size);
            }
        }
        let edits=1usize.checked_add(free_count).and_then(|n|n.checked_add(self.committed_chunk_frontier119.len())).ok_or_else(budget)?;
        let roster=if edits<=8{0}else{std::alloc::Layout::array::<PhysicalDirectoryEdit1083>(edits).map_err(|_|budget())?.size()};
        Ok((bytes,maximum.checked_add(roster).ok_or_else(budget)?))
    }

    fn advance_page_directory121(&mut self, source: &Self) -> Result<(), PhysicalExecutionError> {
        let invalid = || PhysicalExecutionError::UnsupportedPhysicalPlan;
        let first = self.free.len().min(source.free.len()) / 32;
        let end = self.free.len().max(source.free.len()).div_ceil(32);
        let free_count = if self.free.len() == source.free.len() { 0 } else { end - first };
        let capacity = 1usize.checked_add(free_count).and_then(|n| n.checked_add(self.committed_chunk_frontier119.len())).ok_or_else(invalid)?;
        let mut edits = PhysicalDirectoryEdits1083::with_capacity(capacity);
        let mut scratch = Vec::new_in(cfmd_allocator::PhysicalAllocation);
        if !self.root_metadata_eq1083(source) {
            self.write_root_metadata1083(&mut scratch)?;
            edits.push((0,0,Some(Sha256::digest(&scratch).into())));
        }
        if self.free.len() != source.free.len() {
            for index in first..end {
                let digest = self.write_free_page1083(index, &mut scratch)?
                    .then(|| Sha256::digest(&scratch).into());
                edits.push((1,u64::try_from(index).map_err(|_| invalid())?,digest));
            }
        }
        for &index in &self.committed_chunk_frontier119 {
            let chunk = self.chunks.get(index).ok_or(PhysicalExecutionError::InvalidRevisionTransition)?;
            let digest=chunk.digest_borrowed_checkpoint1393(&mut scratch,self.column_count)?;
            edits.push((2,u64::try_from(index).map_err(|_| invalid())?,Some(digest)));
        }
        // Repeated dirty indices, if any, refer to the same final immutable page.
        if !self.page_directory121.update_sorted1074(edits.sorted_unique()) { return Err(invalid()); }
        Ok(())
    }

    /// Exactly the page indices mutated by this accepted source-native Apply.
    /// These are metadata/row pages in the only ChunkAuthority62 owner, not a
    /// reconstructed secondary relation. The frontier is reset per Apply.
    pub(crate) fn committed_chunk_frontier119(&self) -> &[usize] {
        &self.committed_chunk_frontier119
    }

    pub(crate) fn root_metadata_eq1083(&self, other: &Self) -> bool {
        self.column_count == other.column_count
            && self.allocated == other.allocated
            && self.live == other.live
            && self.chunks.len() == other.chunks.len()
            && self.free.len() == other.free.len()
            && self.append_order == other.append_order
            && self.external_order == other.external_order
            && self.default_codec == other.default_codec
            && (Arc::ptr_eq(&self.shape, &other.shape) || self.shape == other.shape)
            && self.head == other.head
            && self.tail == other.tail
    }

    pub(crate) fn root_metadata_bytes120(&self) -> Result<Vec<u8>, PhysicalExecutionError> {
        let mut bytes = Vec::new();
        self.write_root_metadata1083(&mut bytes)?;
        Ok(bytes)
    }

    fn root_metadata_size1396(&self)->Option<usize>{
        self.shape.iter().try_fold(b"CFMD/ROOT-META/120".len()+6*8+3+2+
            16*(usize::from(self.head.is_some())+usize::from(self.tail.is_some())),|size,shape|
                size.checked_add(match shape{PhysicalShape63::LiveEntity(_)|PhysicalShape63::HistoricalEntity(_)=>17,_=>1}))
    }
    fn write_root_metadata1083<A:std::alloc::Allocator>(&self,bytes:&mut Vec<u8,A>)->Result<(),PhysicalExecutionError>{
        let invalid=||PhysicalExecutionError::UnsupportedPhysicalPlan;
        bytes.clear();
        let size=self.root_metadata_size1396().ok_or_else(invalid)?;
        bytes.try_reserve_exact(size).map_err(|_| invalid())?;
        bytes.extend_from_slice(b"CFMD/ROOT-META/120");
        let encode_usize = |value: usize, output: &mut Vec<u8, A>| {
            let narrowed = u64::try_from(value).map_err(|_| invalid())?;
            output.extend_from_slice(&narrowed.to_le_bytes());
            Ok::<(), PhysicalExecutionError>(())
        };
        for value in [
            self.column_count,
            self.shape.len(),
            self.allocated,
            self.live,
            self.chunks.len(),
            self.free.len(),
        ] {
            encode_usize(value, bytes)?;
        }
        bytes.push(u8::from(self.append_order));
        bytes.push(u8::from(self.external_order));
        bytes.push(match self.default_codec {
            ChunkCodec::RowMajorV1 => 1,
            ChunkCodec::ColumnMajorV2 => 2,
            ChunkCodec::TypedColumnsV3 => 3,
        });
        for shape in self.shape.iter() {
            let (tag, id) = match shape {
                PhysicalShape63::Any => (0, None),
                PhysicalShape63::Unit => (1, None),
                PhysicalShape63::Bool => (2, None),
                PhysicalShape63::I64 => (3, None),
                PhysicalShape63::F64 => (4, None),
                PhysicalShape63::Text => (5, None),
                PhysicalShape63::LiveEntity(id) => (6, Some(id.raw())),
                PhysicalShape63::HistoricalEntity(id) => (7, Some(id.raw())),
            };
            bytes.push(tag);
            if let Some(id) = id {
                bytes.extend_from_slice(&id.to_le_bytes());
            }
        }
        for position in [self.head, self.tail] {
            bytes.push(u8::from(position.is_some()));
            if let Some(position) = position {
                encode_usize(position.slot, bytes)?;
                bytes.extend_from_slice(&position.generation.to_le_bytes());
            }
        }
        debug_assert_eq!(bytes.len(), size);
        Ok(())
    }

    pub(crate) fn free_len120(&self) -> usize {
        self.free.len()
    }

    pub(crate) fn free_page_bytes120(&self, page_index: usize) -> Result<Option<Vec<u8>>, PhysicalExecutionError> {
        let mut bytes = Vec::new();
        Ok(self.write_free_page1083(page_index, &mut bytes)?.then_some(bytes))
    }

    fn write_free_page1083<A: std::alloc::Allocator>(&self, page_index: usize, bytes: &mut Vec<u8, A>) -> Result<bool, PhysicalExecutionError> {
        let invalid = || PhysicalExecutionError::UnsupportedPhysicalPlan;
        let start = page_index.checked_mul(32).ok_or_else(invalid)?;
        bytes.clear();
        if start >= self.free.len() { return Ok(false); }
        let count = (self.free.len() - start).min(32);
        bytes.try_reserve_exact(b"CFMD/FREE-PAGE/120".len() + 16 + count * 8).map_err(|_| invalid())?;
        bytes.extend_from_slice(b"CFMD/FREE-PAGE/120");
        bytes.extend_from_slice(&u64::try_from(page_index)
            .map_err(|_| PhysicalExecutionError::UnsupportedPhysicalPlan)?.to_le_bytes());
        bytes.extend_from_slice(&u64::try_from(count)
            .map_err(|_| PhysicalExecutionError::UnsupportedPhysicalPlan)?.to_le_bytes());
        for &slot in self.free.iter_from(start).take(count) {
            bytes.extend_from_slice(&u64::try_from(slot)
                .map_err(|_| PhysicalExecutionError::UnsupportedPhysicalPlan)?.to_le_bytes());
        }
        Ok(true)
    }

    pub(crate) fn chunk_page_bytes119(&self, index: usize) -> Result<Option<Vec<u8>>, PhysicalExecutionError> {
        let Some(chunk) = self.chunks.get(index) else { return Ok(None); };
        let mut bytes = Vec::new();
        self.write_chunk_page1073(index, chunk, &mut bytes)?;
        Ok(Some(bytes))
    }

    fn write_chunk_page1073<A: std::alloc::Allocator>(&self, _index: usize, chunk: &PhysicalChunk62,
        bytes: &mut Vec<u8, A>,
    ) -> Result<(), PhysicalExecutionError> {
        let invalid = || PhysicalExecutionError::UnsupportedPhysicalPlan;
        bytes.clear();
        bytes.try_reserve_exact(chunk.checkpoint_len177).map_err(|_| invalid())?;
        PhysicalCheckpointWriter1030::write_chunk(bytes, chunk.codec, chunk.metadata.len(), chunk.metadata.iter(), |bytes, occupied| {
            chunk.append_borrowed_checkpoint_cells1073(bytes, self.column_count, occupied)
        })
    }

    #[cfg(test)]
    fn materialized_chunk_page_oracle1073(
        &self,
        index: usize,
    ) -> Result<Option<Vec<u8>>, PhysicalExecutionError> {
        let Some(chunk) = self.chunks.get(index) else {
            return Ok(None);
        };
        let invalid = || PhysicalExecutionError::UnsupportedPhysicalPlan;
        let mut bytes = Vec::new();
        bytes.push(match chunk.codec {
            ChunkCodec::RowMajorV1 => 1,
            ChunkCodec::ColumnMajorV2 => 2,
            ChunkCodec::TypedColumnsV3 => 3,
        });
        bytes.extend_from_slice(&u64::try_from(chunk.metadata.len()).map_err(|_| invalid())?.to_le_bytes());
        let mut rows = Vec::new();
        for slot_index in 0..chunk.metadata.len() {
            let slot = chunk.metadata.get(slot_index).ok_or_else(invalid)?;
            bytes.extend_from_slice(&slot.generation.to_le_bytes());
            for id in [slot.previous, slot.next] {
                bytes.push(u8::from(id.is_some()));
                if let Some(id) = id {
                    bytes.extend_from_slice(&u64::try_from(id.slot).map_err(|_| invalid())?.to_le_bytes());
                    bytes.extend_from_slice(&id.generation.to_le_bytes());
                }
            }
            bytes.push(u8::from(slot.live));
            if slot.live {
                rows.push(chunk.cells.row(slot_index).ok_or_else(invalid)?);
            }
        }
        let values = kernel_durability::encode_checkpoint_rows(&rows).map_err(|_| invalid())?;
        bytes.extend_from_slice(&u64::try_from(values.len()).map_err(|_| invalid())?.to_le_bytes());
        bytes.extend_from_slice(&values);
        Ok(Some(bytes))
    }

    /// Derived exact byte length of the immutable physical owner, updated at
    /// publication by visiting only changed 32-slot chunks.
    pub(crate) fn checkpoint_encoded_len177(&self) -> Result<usize, PhysicalExecutionError> {
        Ok(self.checkpoint_len177)
    }

    /// Extracts one physical checkpoint from the authoritative chunks. The
    /// returned image can be encoded then discarded; no NativeRelation is built.
    #[cfg(test)]
    pub(crate) fn checkpoint_image121(&self) -> DirectPhysicalCheckpoint121 {
        DirectPhysicalCheckpoint121 {
            shape: self.shape.to_vec(),
            chunks: self.chunks.iter().map(|chunk| DirectChunkCheckpoint121 {
                codec: chunk.codec,
                slots: (0..chunk.metadata.len()).map(|at| {
                    let slot = chunk.metadata.get(at).expect("allocated slot");
                    DirectSlotCheckpoint121 {
                        generation: slot.generation,
                        previous: slot.previous,
                        next: slot.next,
                        row: slot.live.then(|| chunk.cells.row(at).expect("live row")),
                    }
                }).collect(),
            }).collect(),
            free: self.free.iter().copied().collect(),
            allocated: self.allocated,
            live: self.live,
            append_order: self.append_order,
            external_order: self.external_order,
            default_codec: self.default_codec,
            head: self.head,
            tail: self.tail,
        }
    }

    /// Restores the *one* physical root from a checkpoint image. All input is
    /// untrusted: invalid count/shape, stale links, duplicate frees, cycles and
    /// phantom rows fail closed instead of producing partially valid snapshots.
    #[cfg(test)]
    pub(crate) fn recover_checkpoint121(
        image: DirectPhysicalCheckpoint121,
    ) -> Result<Self, PhysicalExecutionError> {
        let invalid = || PhysicalExecutionError::UnsupportedPhysicalPlan;
        if image.live > image.allocated || image.free.len() != image.allocated - image.live {
            return Err(invalid());
        }
        let count = image.chunks.iter().try_fold(0usize, |total, chunk| {
            if chunk.slots.is_empty() || chunk.slots.len() > CHUNK_SIZE {
                return Err(invalid());
            }
            total.checked_add(chunk.slots.len()).ok_or_else(invalid)
        })?;
        if count != image.allocated
            || image.chunks.iter().take(image.chunks.len().saturating_sub(1))
                .any(|chunk| chunk.slots.len() != CHUNK_SIZE)
        {
            return Err(invalid());
        }
        let _phase = cfmd_allocator::AllocationPhase::start("checkpoint1071_physical_install");
        let mut marks = NativeVec::with_capacity_in(image.allocated, NativeAllocation);
        marks.resize(image.allocated, false);
        for &slot in &image.free {
            if slot >= image.allocated || std::mem::replace(&mut marks[slot], true) {
                return Err(invalid());
            }
        }
        let mut chunks = Vec::with_capacity(image.chunks.len());
        let mut position = 0usize;
        for chunk in image.chunks {
            let mut native = PhysicalChunk62::empty(
                chunk.codec, image.shape.len(), image.external_order,
            );
            for slot in chunk.slots {
                let live = slot.row.is_some();
                if marks[position] == live || image.external_order &&
                    (slot.previous.is_some() || slot.next.is_some())
                {
                    return Err(invalid());
                }
                if let Some(row) = &slot.row && (row.len() != image.shape.len()
                    || !image.shape.iter().zip(row).all(|(ty, value)| ty.accepts(value))) {
                    return Err(invalid());
                }
                let metadata = Slot62 {
                    generation: slot.generation,
                    live,
                    previous: slot.previous,
                    next: slot.next,
                };
                native.metadata.push(metadata);
                if let Some(row) = slot.row {
                    native.cells.push(row);
                } else {
                    native.cells.append_deleted();
                }
                position += 1;
            }
            chunks.push(Arc::new(native));
        }
        Self::validate_recovered_order1073(&chunks, &mut marks, image.external_order,
            image.append_order, image.allocated, image.live, image.head, image.tail)?;
        let mut root = Self {
            chunks: PersistentPhysicalVec::from_vec(chunks),
            free: PersistentPhysicalVec::from_vec(image.free),
            allocated: image.allocated,
            live: image.live,
            append_order: image.append_order,
            external_order: image.external_order,
            column_count: image.shape.len(),
            shape: Arc::from(image.shape),
            default_codec: image.default_codec,
            head: image.head,
            tail: image.tail,
            identity: Arc::new(PhysicalRootIdentity1565::default()),
            checkpoint_len177: 0,
            dirty_checkpoint_chunks177: NativeVec::new_in(NativeAllocation),
            committed_chunk_frontier119: NativeVec::new_in(NativeAllocation),
            page_directory121: PhysicalPageDirectory121::default(),
        };
        root.rebuild_checkpoint_len177()?;
        Ok(root)
    }
    fn validate_recovered_order1073(chunks: &[Arc<PhysicalChunk62>], marks: &mut [bool],
        external_order: bool, append_order: bool, allocated: usize, live: usize,
        head: Option<PhysicalRowId>, tail: Option<PhysicalRowId>,
    ) -> Result<(), PhysicalExecutionError> {
        let invalid = || PhysicalExecutionError::UnsupportedPhysicalPlan;
        if external_order {
            if head.is_some() || tail.is_some() {
                return Err(invalid());
            }
        } else {
            if (head.is_some() || tail.is_some()) != (live > 0) {
                return Err(invalid());
            }
            let mut cursor = head;
            let mut previous = None;
            let mut visited = 0;
            while let Some(id) = cursor {
                let Some(slot) = chunks.get(id.slot / CHUNK_SIZE)
                    .and_then(|chunk| chunk.metadata.get(id.slot % CHUNK_SIZE)) else { return Err(invalid()); };
                if !slot.live || slot.generation != id.generation ||
                    marks[id.slot] || slot.previous != previous ||
                    append_order && (id.slot != visited || id.generation != 0) {
                    return Err(invalid());
                }
                marks[id.slot] = true;
                visited += 1;
                previous = Some(id);
                cursor = slot.next;
            }
            if visited != live || previous != tail {
                return Err(invalid());
            }
            if append_order && (live != allocated ||
                marks.iter().any(|mark| !mark)) {
                return Err(invalid());
            }
        }
        Ok(())
    }

}

impl ChunkAuthority62 {
    fn empty(columns: usize, codec: ChunkCodec) -> Self {
        Self {
            chunks: PersistentPhysicalVec::default(),
            free: PersistentPhysicalVec::default(),
            allocated: 0,
            live: 0,
            append_order: true,
            external_order: false,
            column_count: columns,
            shape: vec![PhysicalShape63::Any; columns].into(),
            default_codec: codec,
            head: None,
            tail: None,
            identity: Arc::new(PhysicalRootIdentity1565::default()),
            checkpoint_len177: 0,
            dirty_checkpoint_chunks177: NativeVec::new_in(NativeAllocation),
            committed_chunk_frontier119: NativeVec::new_in(NativeAllocation),
            page_directory121: PhysicalPageDirectory121::default(),
        }
    }

    // Source-native physical installation. No InstalledRelation, row_ids, or
    // intermediate native columnar owner is built. The caller supplies the
    // immutable physical shape independently of the per-chunk codec.
    pub(crate) fn install_rows(
        shape: &[PhysicalShape63],
        rows: impl IntoIterator<Item = kernel_query::Row>,
        codec: ChunkCodec,
    ) -> Result<Self, PhysicalExecutionError> {
        Self::install_rows_with_order(shape, rows, codec, false)
    }

    fn install_rows_with_order(
        shape: &[PhysicalShape63],
        rows: impl IntoIterator<Item = kernel_query::Row>,
        codec: ChunkCodec,
        external: bool,
    ) -> Result<Self, PhysicalExecutionError> {
        Self::install_rows_with_input1457(shape,rows,codec,external,EncodedCells62::push)
    }

    pub(crate) fn install_borrowed_rows1457<'a>(
        shape:&[PhysicalShape63],rows:impl IntoIterator<Item=&'a kernel_query::Row>,codec:ChunkCodec,
    )->Result<Self,PhysicalExecutionError>{
        Self::install_rows_with_input1457(shape,rows,codec,false,|cells,row|cells.push_borrowed1457(row))
    }

    pub(crate) fn install_borrowed_accounted_directory1506<'a>(
        shape:&[PhysicalShape63],rows:impl IntoIterator<Item=&'a kernel_query::Row>,codec:ChunkCodec,
        work:&mut kernel_query::OccurrenceWork1105,
    )->Result<Self,PhysicalExecutionError>{
        Self::install_rows_with_input_accounted1506(shape,rows,codec,false,Some(work),|cells,row|cells.push_borrowed1457(row))
    }

    fn install_rows_with_input1457<R:AsRef<[Value]>>(
        shape:&[PhysicalShape63],rows:impl IntoIterator<Item=R>,codec:ChunkCodec,external:bool,
        push:impl Fn(&mut EncodedCells62,R),
    )->Result<Self,PhysicalExecutionError>{
        Self::install_rows_with_input_accounted1506(shape,rows,codec,external,None,push)
    }

    fn install_rows_with_input_accounted1506<R:AsRef<[Value]>>(
        shape:&[PhysicalShape63],rows:impl IntoIterator<Item=R>,codec:ChunkCodec,external:bool,
        mut work:Option<&mut kernel_query::OccurrenceWork1105>, push:impl Fn(&mut EncodedCells62,R),
    )->Result<Self,PhysicalExecutionError>{
        let mut chunks=Vec::new();
        let observer=work.as_deref_mut().map(kernel_query::OccurrenceWork1105::replay_backing_allocator1257).transpose()?;
        let initial=PhysicalChunk62::empty_fixed_layout1562(codec,shape.len(),external)?;
        if let Some(w)=work.as_deref_mut(){w.reserve_plan_layout1253(initial)?;}
        let mut pending = PhysicalChunk62::empty(codec, shape.len(), external);
        let mut charged=initial;
        let mut count = 0usize;
        let invalid = || PhysicalExecutionError::UnsupportedPhysicalPlan;
        for row in rows {
            if row.as_ref().len() != shape.len()
                || !shape.iter().zip(row.as_ref()).all(|(ty, value)| ty.accepts(value))
            {
                return Err(PhysicalExecutionError::PhysicalTypeMismatch);
            }
            let row_len = PhysicalChunk62::checkpoint_added_row_len187(row.as_ref())?;
            let next_id = PhysicalRowId {
                slot: count,
                generation: 0,
            };
            if pending.metadata.len() == CHUNK_SIZE {
                if !external {
                    pending.metadata.set_last_next(next_id);
                    pending.checkpoint_len177 = pending.checkpoint_len177.checked_add(16).ok_or_else(invalid)?;
                }
                if let Some(observer)=&observer{
                    debug_assert_eq!(pending.fixed_layout1541(false)?,charged);
                    pending.charged_fixed1541=Some(observer.charge_header(charged));
                }
                chunks.push(Arc::new(pending));
                if let Some(w)=work.as_deref_mut(){w.reserve_plan_layout1253(initial)?;}
                pending = PhysicalChunk62::empty(codec, shape.len(), external);
                charged=initial;
            } else if !external && !pending.metadata.is_empty() {
                pending.metadata.set_last_next(next_id);
                pending.checkpoint_len177 = pending.checkpoint_len177.checked_add(16).ok_or_else(invalid)?;
            }
            let record_len = (11usize + if !external && count > 0 { 16 } else { 0 })
                .checked_add(row_len).ok_or_else(invalid)?;
            pending.checkpoint_len177 = pending.checkpoint_len177.checked_add(record_len).ok_or_else(invalid)?;
            pending.metadata.push(Slot62 {
                generation: 0,
                live: true,
                previous: if external {
                    None
                } else {
                    count.checked_sub(1).map(|slot| PhysicalRowId {
                        slot,
                        generation: 0,
                    })
                },
                next: None,
            });
            match (&mut pending.cells,work.as_deref_mut()){
                (EncodedCells62::TypedColumns(columns),Some(w))=>{
                    let budget=||RelQueryError::OccurrenceWorkBudgetExceeded1105;
                    for (column,value) in columns.iter_mut().zip(row.as_ref()){
                        let (allocate,retire)=typed_column_push_layout1388(column,Some(value)).ok_or_else(budget)?;
                        let next=charged.checked_add(allocate).and_then(|n|n.checked_sub(retire)).ok_or_else(budget)?;
                        w.reserve_plan_layout1253(allocate)?;
                        column.push(Some(value.clone()));
                        w.release_plan_layout1253(retire);
                        charged=next;
                    }
                },
                _=>push(&mut pending.cells,row),
            }
            count = count
                .checked_add(1)
                .ok_or(PhysicalExecutionError::TransitionEpochExhausted)?;
        }
        if !pending.metadata.is_empty() {
            if let Some(observer)=&observer{
                debug_assert_eq!(pending.fixed_layout1541(false)?,charged);
                pending.charged_fixed1541=Some(observer.charge_header(charged));
            }
            chunks.push(Arc::new(pending));
        }else if let Some(w)=work.as_deref_mut(){
            drop(pending);
            w.release_plan_layout1253(charged);
        }
        let chunks_encoded_len = chunks.iter().try_fold(0usize, |sum: usize, chunk: &Arc<PhysicalChunk62>| {
            sum.checked_add(chunk.checkpoint_len177).ok_or_else(invalid)
        })?;
        let mut root = Self {
            chunks: PersistentPhysicalVec::from_vec(chunks),
            free: PersistentPhysicalVec::default(),
            allocated: count,
            live: count,
            append_order: true,
            external_order: external,
            column_count: shape.len(),
            shape: Arc::from(shape),
            default_codec: codec,
            head: (!external && count > 0).then_some(PhysicalRowId {
                slot: 0,
                generation: 0,
            }),
            tail: if external {
                None
            } else {
                count.checked_sub(1).map(|slot| PhysicalRowId {
                    slot,
                    generation: 0,
                })
            },
            identity: Arc::new(PhysicalRootIdentity1565::default()),
            checkpoint_len177: 0,
            dirty_checkpoint_chunks177: NativeVec::new_in(NativeAllocation),
            committed_chunk_frontier119: NativeVec::new_in(NativeAllocation),
            page_directory121: PhysicalPageDirectory121::default(),
        };
        root.checkpoint_len177 = root.checkpoint_header_len177()?
            .checked_add(chunks_encoded_len).ok_or_else(invalid)?;
        root.rebuild_page_directory_accounted1396(work)?;
        Ok(root)
    }

    // Snapshot encoding consumes the single physical owner; live rows are
    // represented once. Per-chunk codecs remain independent of semantic schema.
    pub(crate) fn live_count_for_snapshot(&self) -> usize { self.live }

    pub(crate) fn external_i64_image(
        &self,
    ) -> Result<ExternalI64PhysicalImage, PhysicalExecutionError> {
        if !self.external_order || self.column_count != 1 || self.shape.as_ref() != [PhysicalShape63::I64] {
            return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
        }
        let mut chunks = Vec::with_capacity(self.chunks.len());
        for chunk in self.chunks.iter() {
            if !matches!(chunk.metadata, SlotMetadata62::External(_)) {
                return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
            }
            let mut slots = Vec::with_capacity(chunk.metadata.len());
            for at in 0..chunk.metadata.len() {
                let slot = chunk.metadata.get(at).ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?;
                let value = if slot.live {
                    Some(chunk.cells.i64_at(at, 0).ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?)
                } else {
                    None
                };
                slots.push(ExternalI64SlotImage { generation: slot.generation, value });
            }
            chunks.push(ExternalI64ChunkImage { codec: chunk.codec, slots });
        }
        Ok(ExternalI64PhysicalImage {
            chunks, free: self.free.iter().copied().collect(), allocated: self.allocated,
            live: self.live, append_order: self.append_order, default_codec: self.default_codec,
        })
    }

    pub(crate) fn recover_external_i64(
        image: ExternalI64PhysicalImage,
    ) -> Result<Self, PhysicalExecutionError> {
        let invalid = || PhysicalExecutionError::UnsupportedPhysicalPlan;
        let count: usize = image.chunks.iter().try_fold(0usize, |sum, chunk| {
            if chunk.slots.is_empty() || chunk.slots.len() > CHUNK_SIZE {
                return Err(invalid());
            }
            sum.checked_add(chunk.slots.len()).ok_or_else(invalid)
        })?;
        if count != image.allocated || image.live > count
            || image.free.len() != count - image.live
            || image.chunks.iter().take(image.chunks.len().saturating_sub(1))
                .any(|chunk| chunk.slots.len() != CHUNK_SIZE)
        {
            return Err(invalid());
        }
        let mut freed = vec![false; count];
        for &slot in &image.free {
            if slot >= count || std::mem::replace(&mut freed[slot], true) {
                return Err(invalid());
            }
        }
        let mut chunks = Vec::with_capacity(image.chunks.len());
        let mut global = 0usize;
        for chunk in image.chunks {
            let mut physical = PhysicalChunk62::empty(chunk.codec, 1, true);
            for slot in chunk.slots {
                let live = slot.value.is_some();
                if live == freed[global] {
                    return Err(invalid());
                }
                physical.metadata.push(Slot62 {
                    generation: slot.generation, live, previous: None, next: None,
                });
                if let Some(value) = slot.value {
                    physical.cells.push(vec![Value::I64(value)]);
                } else {
                    physical.cells.append_deleted();
                }
                global += 1;
            }
            chunks.push(Arc::new(physical));
        }
        let mut root = Self {
            chunks: PersistentPhysicalVec::from_vec(chunks),
            free: PersistentPhysicalVec::from_vec(image.free),
            allocated: count, live: image.live, append_order: image.append_order,
            external_order: true, column_count: 1,
            shape: vec![PhysicalShape63::I64].into(), default_codec: image.default_codec,
            head: None, tail: None, identity: Arc::new(PhysicalRootIdentity1565::default()),
            checkpoint_len177: 0,
            dirty_checkpoint_chunks177: NativeVec::new_in(NativeAllocation),
            committed_chunk_frontier119: NativeVec::new_in(NativeAllocation),
            page_directory121: PhysicalPageDirectory121::default(),
        };
        root.rebuild_checkpoint_len177()?;
        Ok(root)
    }

    /// A physical store whose occurrence order is exclusively owned by the caller.
    /// Random row access, generation checks, chunk codecs and physical slot reuse
    /// remain authoritative here. Ordered scans through this store are prohibited.
    pub(crate) fn install_rows_external_order(
        shape: &[PhysicalShape63],
        rows: impl IntoIterator<Item = kernel_query::Row>,
        codec: ChunkCodec,
    ) -> Result<Self, PhysicalExecutionError> {
        Self::install_rows_with_order(shape, rows, codec, true)
    }

    #[cfg(test)]
    pub(crate) fn layout_stats_for_test(&self) -> (usize, usize, usize, bool, bool) {
        let external_layout = self
            .chunks
            .iter()
            .all(|chunk| matches!(chunk.metadata, SlotMetadata62::External(_)));
        (
            self.chunks.len(),
            self.chunks.iter().map(|chunk| chunk.metadata.len()).sum(),
            self.chunks
                .iter()
                .map(|chunk| chunk.metadata.capacity_bytes())
                .sum(),
            self.external_order,
            external_layout,
        )
    }

    #[cfg(test)]
    pub(crate) fn slot_size_pair_for_test() -> (usize, usize) {
        (
            std::mem::size_of::<Slot62>(),
            std::mem::size_of::<ExternalSlot62>(),
        )
    }

    #[cfg(test)]
    pub(crate) fn install_external_linked_layout_for_test(
        shape: &[PhysicalShape63],
        rows: impl IntoIterator<Item = kernel_query::Row>,
        codec: ChunkCodec,
    ) -> Result<Self, PhysicalExecutionError> {
        let mut physical = Self::install_rows_with_order(shape, rows, codec, false)?;
        physical.external_order = true;
        physical.head = None;
        physical.tail = None;
        physical.rebuild_checkpoint_len177()?;
        Ok(physical)
    }

    pub(crate) fn from_native(
        data: &NativeRelation,
        codec: ChunkCodec,
    ) -> Result<Self, PhysicalExecutionError> {
        let n = native_relation::native_row_count(data);
        let columns = if n > 0 {
            native_relation::materialize_native_row(data, 0)?.len()
        } else {
            return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
        };
        let mut physical = Self::empty(columns, codec);
        if let NativeRelation::TypedColumnar { columns, .. } = data {
            physical.shape = columns
                .iter()
                .map(|column| match column {
                    NativeColumn::Unit(_) => PhysicalShape63::Unit,
                    NativeColumn::Bool(_) => PhysicalShape63::Bool,
                    NativeColumn::I64(_) => PhysicalShape63::I64,
                    NativeColumn::F64Bits(_) => PhysicalShape63::F64,
                    NativeColumn::Text(_) => PhysicalShape63::Text,
                    NativeColumn::LiveEntityIds { entity_type, .. }
                    | NativeColumn::DenseLiveEntityIds { entity_type, .. } => {
                        PhysicalShape63::LiveEntity(*entity_type)
                    }
                    NativeColumn::HistoricalEntityIds { entity_type, .. } => {
                        PhysicalShape63::HistoricalEntity(*entity_type)
                    }
                    NativeColumn::Algebraic(_) => PhysicalShape63::Any,
                })
                .collect::<Vec<_>>()
                .into();
        }
        for p in 0..n {
            let row = native_relation::materialize_native_row(data, p)?;
            let id = physical.insert(row)?;
            if id
                != (PhysicalRowId {
                    slot: p,
                    generation: 0,
                })
            {
                return Err(RelQueryError::InconsistentIncrementalDelta.into());
            }
        }
        physical.rebuild_checkpoint_len177()?;
        Ok(physical)
    }

    fn certified_shape(&self,row:&[Value])->bool {
        row.len() == self.column_count
            && self
                .shape
                .iter()
                .zip(row)
                .all(|(tag, value)| tag.accepts(value))
    }

    fn slot(&self, id: PhysicalRowId) -> Option<Slot62> {
        let chunk = self.chunks.get(id.slot / CHUNK_SIZE)?;
        let slot = chunk.metadata.get(id.slot % CHUNK_SIZE)?;
        (slot.generation == id.generation && slot.live).then_some(slot)
    }

    fn position_live(&self, id: PhysicalRowId) -> bool {
        self.slot(id).is_some()
    }

    pub(crate) fn i64_at(&self, id: PhysicalRowId, column: usize) -> Option<i64> {
        self.slot(id)?;
        self.chunks
            .get(id.slot / CHUNK_SIZE)?
            .cells
            .i64_at(id.slot % CHUNK_SIZE, column)
    }

    pub(crate) fn row(&self, id: PhysicalRowId) -> Option<kernel_query::Row> {
        self.slot(id)?;
        self.chunks
            .get(id.slot / CHUNK_SIZE)?
            .cells
            .row(id.slot % CHUNK_SIZE)
    }

    pub(crate) fn contains_live_id(&self, id: PhysicalRowId) -> bool {
        self.slot(id).is_some()
    }

    pub(crate) fn value_owned(&self, id: PhysicalRowId, column: usize) -> Option<Value> {
        self.slot(id)?;
        self.chunks
            .get(id.slot / CHUNK_SIZE)?
            .cells
            .value_owned(id.slot % CHUNK_SIZE, column)
    }

    pub(crate) fn value(&self, id: PhysicalRowId, column: usize) -> Option<&Value> {
        self.slot(id)?;
        self.chunks
            .get(id.slot / CHUNK_SIZE)?
            .cells
            .value(id.slot % CHUNK_SIZE, column)
    }

    fn chunk_mut(&mut self, slot: usize) -> &mut PhysicalChunk62 {
        let chunk_index = slot / CHUNK_SIZE;
        let chunk = Arc::make_mut(&mut self.chunks[chunk_index]);
        chunk.checkpoint_frame1032.take();
        if !chunk.checkpoint_dirty188 {
            chunk.checkpoint_dirty188 = true;
            self.dirty_checkpoint_chunks177.push(chunk_index);
        }
        chunk
    }

    fn remove(&mut self, id: PhysicalRowId) -> Result<(), PhysicalExecutionError> {
        self.remove_private1633(id,|this,slot|Ok(this.chunk_mut(slot)))
    }

    fn remove_private1633(&mut self,id:PhysicalRowId,
        mut touch:impl for<'a> FnMut(&'a mut Self,usize)->Result<&'a mut PhysicalChunk62,PhysicalExecutionError>,
    )->Result<(),PhysicalExecutionError>{
        let old = self
            .slot(id)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        let next_generation = old
            .generation
            .checked_add(1)
            .ok_or(PhysicalExecutionError::HandleGenerationExhausted)?;
        if !self.external_order {
            if let Some(previous) = old.previous {
                touch(self,previous.slot)?
                    .metadata
                    .set_next(previous.slot % CHUNK_SIZE, old.next);
            } else {
                self.head = old.next;
            }
            if let Some(next) = old.next {
                touch(self,next.slot)?
                    .metadata
                    .set_previous(next.slot % CHUNK_SIZE, old.previous);
            } else {
                self.tail = old.previous;
            }
        }
        let chunk = touch(self,id.slot)?;
        chunk.metadata.replace(
            id.slot % CHUNK_SIZE,
            Slot62 {
                generation: next_generation,
                live: false,
                previous: None,
                next: None,
            },
        );
        chunk.cells.replace(id.slot % CHUNK_SIZE, None);
        self.free.push(id.slot);
        self.live -= 1;
        self.append_order = false;
        Ok(())
    }

    fn insert(&mut self, row: kernel_query::Row) -> Result<PhysicalRowId, PhysicalExecutionError> {
        self.insert_with_reuse1106(row, true)
    }

    fn insert_with_reuse1106(&mut self, row: kernel_query::Row, reuse_free:bool) -> Result<PhysicalRowId, PhysicalExecutionError> {
        if !self.certified_shape(&row) {
            return Err(PhysicalExecutionError::PhysicalTypeMismatch);
        }
        let id = if let Some(slot) = if reuse_free { self.free.pop() } else { None } {
            let generation = self.chunks[slot / CHUNK_SIZE]
                .metadata
                .get(slot % CHUNK_SIZE)
                .expect("allocated slot")
                .generation;
            let id = PhysicalRowId { slot, generation };
            let tail = (!self.external_order).then_some(self.tail).flatten();
            let chunk = self.chunk_mut(slot);
            chunk.metadata.replace(
                slot % CHUNK_SIZE,
                Slot62 {
                    generation,
                    live: true,
                    previous: tail,
                    next: None,
                },
            );
            chunk.cells.replace(slot % CHUNK_SIZE, Some(row));
            id
        } else {
            let slot = self.allocated;
            let id = PhysicalRowId {
                slot,
                generation: 0,
            };
            if slot % CHUNK_SIZE == 0 {
                self.chunks.push(Arc::new(PhysicalChunk62::empty(
                    self.default_codec,
                    self.column_count,
                    self.external_order,
                )));
            }
            let tail = (!self.external_order).then_some(self.tail).flatten();
            let chunk = self.chunk_mut(slot);
            chunk.metadata.push(Slot62 {
                generation: 0,
                live: true,
                previous: tail,
                next: None,
            });
            chunk.cells.push(row);
            self.allocated += 1;
            id
        };
        if !self.external_order {
            if let Some(tail) = self.tail {
                self.chunk_mut(tail.slot)
                    .metadata
                    .set_next(tail.slot % CHUNK_SIZE, Some(id));
            } else {
                self.head = Some(id);
            }
            self.tail = Some(id);
        }
        self.live += 1;
        Ok(id)
    }

    pub(crate) fn plan(
        &self,
        removed: &[PhysicalRowId],
        inserted: &[kernel_query::Row],
    ) -> Result<PhysicalAdmission62, PhysicalExecutionError> {
        self.plan_borrowed_reusing1559(removed,inserted)
    }

    fn plan_borrowed_reusing1559<R:AsRef<[Value]>>(
        &self,removed:&[PhysicalRowId],inserted:&[R],
    )->Result<PhysicalAdmission62,PhysicalExecutionError>{
        let mut unique = BTreeSet::new();
        for id in removed {
            if !unique.insert(*id) || !self.position_live(*id) {
                return Err(RelQueryError::InconsistentIncrementalDelta.into());
            }
            self.slot(*id)
                .unwrap()
                .generation
                .checked_add(1)
                .ok_or(PhysicalExecutionError::HandleGenerationExhausted)?;
        }
        let mut output = Vec::with_capacity(inserted.len());
        for (i, row) in inserted.iter().enumerate() {
            if !self.certified_shape(row.as_ref()) {
                return Err(PhysicalExecutionError::PhysicalTypeMismatch);
            }
            let id = if i < removed.len() {
                let prev = removed[removed.len() - i - 1];
                PhysicalRowId {
                    slot: prev.slot,
                    generation: prev.generation + 1,
                }
            } else if i - removed.len() < self.free.len() {
                let slot = self.free[self.free.len() - 1 - (i - removed.len())];
                PhysicalRowId {
                    slot,
                    generation: self.chunks[slot / CHUNK_SIZE]
                        .metadata
                        .get(slot % CHUNK_SIZE)
                        .expect("allocated slot")
                        .generation,
                }
            } else {
                PhysicalRowId {
                    slot: self
                        .allocated
                        .checked_add(i - removed.len() - self.free.len())
                        .ok_or(PhysicalExecutionError::TransitionEpochExhausted)?,
                    generation: 0,
                }
            };
            output.push((id,row.as_ref().to_vec()));
        }
        Ok(PhysicalAdmission62 {
            source_identity: Arc::downgrade(&self.identity),
            removed: removed.to_vec(),
            inserted: output,
        })
    }

    /// Immutable in-place payload replacement: neither stable B1 handle nor
    /// physical slot/generation is retired. The new source-root identity alone
    /// distinguishes the old and new bytes, while linked FIFO stays untouched.
    pub(crate) fn replace_live_rows644(
        &self,
        updates: &[(PhysicalRowId, kernel_query::Row)],
    ) -> Result<Self, PhysicalExecutionError> {
        self.replace_live_borrowed_rows1488(updates)
    }

    pub(crate) fn replace_live_borrowed_rows1488<R:AsRef<[Value]>>(
        &self,updates:&[(PhysicalRowId,R)],
    )->Result<Self,PhysicalExecutionError>{
        if updates.is_empty() {
            return Err(RelQueryError::InconsistentIncrementalDelta.into());
        }
        let mut seen = BTreeSet::new();
        for (id, row) in updates {
            if !seen.insert(*id) || !self.position_live(*id) {
                return Err(RelQueryError::InconsistentIncrementalDelta.into());
            }
            if !self.certified_shape(row.as_ref()) {
                return Err(PhysicalExecutionError::PhysicalTypeMismatch);
            }
        }
        let source_header = self.checkpoint_header_len177()?;
        let mut successor = self.clone();
        for (id, row) in updates {
            successor.chunk_mut(id.slot)
                .cells.replace_borrowed1488(id.slot%CHUNK_SIZE,row.as_ref());
        }
        successor.publish_checkpoint_delta177(source_header, self.chunks.len())?;
        successor.advance_page_directory121(self)?;
        successor.identity = Arc::new(PhysicalRootIdentity1565::default());
        Ok(successor)
    }

    pub(crate) fn apply(
        &self,
        admission: PhysicalAdmission62,
    ) -> Result<Self, PhysicalExecutionError> {
        self.apply_impl::<true>(admission, None)
    }

    /// Predecessors are certified by the final private B1 order.
    pub(crate) fn apply_private_query_order1104(
        &self, admission: PhysicalAdmission62, predecessors: &[Option<PhysicalRowId>],
    ) -> Result<Self, PhysicalExecutionError> {
        if self.external_order || predecessors.len() != admission.inserted.len() {
            return Err(RelQueryError::InconsistentIncrementalDelta.into());
        }
        self.apply_impl::<false>(admission, Some(predecessors))
    }

    /// A private graph owns monotone births independent of output order. Do not
    /// reuse retired physical slots until publication; the authenticated native
    /// FIFO can then certify the private identity placement without an extra row owner.
    pub(crate) const PRIVATE_GRAPH_CHUNK_SLOTS1114: usize = CHUNK_SIZE;
    pub(crate) const PRIVATE_GRAPH_CHUNK_HEADER1114: usize = 1 + 8 + 8 + 4;
    pub(crate) const PRIVATE_GRAPH_SLOT_MAX1114: usize = 8 + 17 + 17 + 1;

    /// Project size metadata from the existing private target, without decoding
    /// any row or constructing a second physical owner. The payload mass of a
    /// chunk is the canonical encoded length excluding linked slot metadata.
    pub(crate) fn private_graph_payloads1114(&self, frontier: usize, live: usize)
        -> Result<(kernel_persistent::PersistentOrdMap<usize, usize>, usize), PhysicalExecutionError> {
        let invalid = || PhysicalExecutionError::InvalidRevisionTransition;
        if self.external_order || self.allocated != frontier || self.live != live
            || frontier.checked_sub(live) != Some(self.free.len()) {
            return Err(invalid());
        }
        let mut entries = Vec::with_capacity_in(self.chunks.len(), cfmd_allocator::MetadataAllocation);
        for (index, chunk) in self.chunks.iter().enumerate() {
            let mut overhead = Self::PRIVATE_GRAPH_CHUNK_HEADER1114;
            for slot in chunk.metadata.iter() {
                overhead = overhead.checked_add(8 + 1 + 1 + 1
                    + 16 * (usize::from(slot.previous.is_some()) + usize::from(slot.next.is_some())))
                    .ok_or_else(invalid)?;
            }
            entries.push((index, chunk.checkpoint_len177.checked_sub(overhead).ok_or_else(invalid)?));
        }
        let header = self.checkpoint_header_len177()?.checked_sub(self.free.len().checked_mul(8).ok_or_else(invalid)?)
            .and_then(|n|n.checked_add(32)).ok_or_else(invalid)?;
        Ok((kernel_persistent::PersistentOrdMap::from_sorted_unique_in1059(entries).ok_or_else(invalid)?, header))
    }
    pub(crate) fn private_graph_row_payload1114(row: &[Value]) -> Result<usize, PhysicalExecutionError> {
        PhysicalChunk62::checkpoint_added_row_len187(row)
    }

    pub(crate) fn plan_private_fresh_borrowed1559<'a>(&self,removed:&'a[PhysicalRowId],rows:&'a[&'a[Value]],
    )->Result<PhysicalFreshBorrow1559<'a>,PhysicalExecutionError>{
        let invalid=||RelQueryError::InconsistentIncrementalDelta;
        if self.external_order{return Err(invalid().into());}
        let mut unique=BTreeSet::new();
        for &id in removed{
            if !unique.insert(id){return Err(invalid().into());}
            self.slot(id).ok_or_else(invalid)?.generation.checked_add(1)
                .ok_or(PhysicalExecutionError::HandleGenerationExhausted)?;
        }
        let end=self.allocated.checked_add(rows.len()).ok_or(PhysicalExecutionError::TransitionEpochExhausted)?;
        if rows.iter().any(|row|!self.certified_shape(row)){return Err(PhysicalExecutionError::PhysicalTypeMismatch);}
        Ok(PhysicalFreshBorrow1559{source_identity:Arc::downgrade(&self.identity),
            removed,rows,start:self.allocated,end})
    }

    pub(crate) fn apply_private_fresh_borrowed1559(&self,plan:PhysicalFreshBorrow1559<'_>)->Result<Self,PhysicalExecutionError>{
        if self.external_order||!std::ptr::eq(Arc::as_ptr(&self.identity),plan.source_identity.as_ptr())||self.allocated!=plan.start{
            return Err(RelQueryError::InconsistentIncrementalDelta.into());
        }
        let header=self.checkpoint_header_len177()?;
        let mut next=self.clone();
        for &id in plan.removed{next.remove(id)?;}
        for (index,row) in plan.rows.iter().enumerate(){
            let slot=plan.start+index;
            if next.allocated!=slot{return Err(RelQueryError::InconsistentIncrementalDelta.into());}
            // Fresh slots never consume the retired free stack.
            let id=PhysicalRowId{slot,generation:0};
            if slot%CHUNK_SIZE==0{
                next.chunks.push(Arc::new(PhysicalChunk62::empty(next.default_codec,next.column_count,false)));
            }
            let tail=next.tail;
            let chunk=next.chunk_mut(slot);
            chunk.metadata.push(Slot62{generation:0,live:true,previous:tail,next:None});
            chunk.cells.push_borrowed1457(row);
            if let Some(tail)=tail{next.chunk_mut(tail.slot).metadata.set_next(tail.slot%CHUNK_SIZE,Some(id));}
            else{next.head=Some(id);}
            next.tail=Some(id);
            next.allocated+=1;
            next.live+=1;
        }
        if next.allocated!=plan.end{return Err(RelQueryError::InconsistentIncrementalDelta.into());}
        next.publish_checkpoint_delta177(header,self.chunks.len())?;
        next.advance_page_directory121(self)?;
        next.identity=Arc::new(PhysicalRootIdentity1565::default());
        Ok(next)
    }

    fn place_new_after1104(&mut self, id: PhysicalRowId, previous: Option<PhysicalRowId>) -> Result<(),PhysicalExecutionError> {
        if self.tail!=Some(id){return Err(RelQueryError::InconsistentIncrementalDelta.into());}
        self.place_live_after1106(id,previous)
    }

    /// Source-bound linked order edit; payload and generation are unchanged.
    fn place_live_after1106(&mut self, id: PhysicalRowId, previous: Option<PhysicalRowId>)
        -> Result<(), PhysicalExecutionError> {
        self.place_live_with1541(id,previous,|this,slot|Ok(this.chunk_mut(slot)))
    }

    fn place_live_with1541(&mut self, id:PhysicalRowId,previous:Option<PhysicalRowId>,
        mut touch:impl for<'a> FnMut(&'a mut Self,usize)->Result<&'a mut PhysicalChunk62,PhysicalExecutionError>,
    )->Result<(),PhysicalExecutionError>{
        let invalid = || RelQueryError::InconsistentIncrementalDelta;
        let slot = self.slot(id).ok_or_else(invalid)?;
        if self.external_order || previous == Some(id) || previous.is_some_and(|p|self.slot(p).is_none()) {return Err(invalid().into());}
        if slot.previous == previous { return Ok(()); }
        if let Some(p)=slot.previous {touch(self,p.slot)?.metadata.set_next(p.slot%CHUNK_SIZE,slot.next);} else {self.head=slot.next;}
        if let Some(n)=slot.next {touch(self,n.slot)?.metadata.set_previous(n.slot%CHUNK_SIZE,slot.previous);} else {self.tail=slot.previous;}
        let next = match previous {Some(p)=>self.slot(p).ok_or_else(invalid)?.next,None=>self.head};
        if let Some(p)=previous {touch(self,p.slot)?.metadata.set_next(p.slot%CHUNK_SIZE,Some(id));} else {self.head=Some(id);}
        if let Some(n)=next {touch(self,n.slot)?.metadata.set_previous(n.slot%CHUNK_SIZE,Some(id));} else {self.tail=Some(id);}
        let chunk=touch(self,id.slot)?;
        chunk.metadata.set_previous(id.slot%CHUNK_SIZE,previous);
        chunk.metadata.set_next(id.slot%CHUNK_SIZE,next);
        self.append_order=false;
        Ok(())
    }

    pub(crate) fn reorder_private_graph1106(&self, moves:&[(PhysicalRowId,Option<PhysicalRowId>)])->Result<Self,PhysicalExecutionError>{
        if moves.is_empty(){return Ok(self.clone());}
        let invalid=||RelQueryError::InconsistentIncrementalDelta;
        let mut seen=BTreeSet::new();
        for (id,previous) in moves {if !seen.insert(*id)||!self.position_live(*id)||previous.is_some_and(|p|!self.position_live(p)||p==*id){return Err(invalid().into());}}
        let source_header=self.checkpoint_header_len177()?;
        let mut successor=self.clone();
        for &(id,previous) in moves {successor.place_live_after1106(id,previous)?;}
        successor.publish_checkpoint_delta177(source_header,self.chunks.len())?;
        successor.advance_page_directory121(self)?;
        successor.identity=Arc::new(PhysicalRootIdentity1565::default());Ok(successor)
    }


    fn admit_chunk_touch1541<'a>(&self,next:&'a mut Self,slot:usize,
        work:Option<&mut kernel_query::OccurrenceWork1105>,observer:Option<&kernel_query::ReplayBackingAllocation1257>,
    )->Result<&'a mut PhysicalChunk62,PhysicalExecutionError>{
            let invalid=||RelQueryError::InconsistentIncrementalDelta;
            let index=slot/CHUNK_SIZE;
            let candidate=next.chunks.get(index).ok_or_else(invalid)?;
            let is_new=self.chunks.get(index).is_some_and(|source|Arc::ptr_eq(source,candidate));
            if let Some(work)=work{
                let budget=||RelQueryError::OccurrenceWorkBudgetExceeded1105;
                let path=next.chunks.existing_cow_path_layout1547(index).ok_or_else(budget)?;
                let arrays=if is_new{candidate.fixed_layout1541(true)?}else{0};
                work.reserve_plan_layout1253(path.checked_add(arrays).ok_or_else(budget)?)?;
            }
            let chunk=next.chunk_mut(slot);
            if is_new{
                if let Some(observer)=observer{
                    let bytes=chunk.fixed_layout1541(false)?;
                    chunk.charged_fixed1541=Some(observer.charge_header(bytes));
                }
            }
            Ok(chunk)
    }

    /// One physical successor for both native value and FIFO edits. Initial
    /// clone never allocates a new chunk; only actual edits reach `touch`.
    /// No intermediate publication, directory rebuild or second chunk copy.
    pub(crate) fn edit_private_graph1541<R:AsRef<[Value]>>(&self,updates:&[(PhysicalRowId,R)],
        moves:&[(PhysicalRowId,Option<PhysicalRowId>)],mut work:Option<&mut kernel_query::OccurrenceWork1105>,
    )->Result<Self,PhysicalExecutionError>{
        self.edit_private_graph_fresh1633(None,updates,moves,work.take())
    }

    /// The same native authority handles births, removals, same-ID edit and
    /// final FIFO relink. A newly issued slot can never be mistaken for an
    /// original owner, and dirty native bytes are admitted once before hash.
    pub(crate) fn edit_private_graph_fresh1633<R:AsRef<[Value]>>(&self,fresh:Option<PhysicalFreshBorrow1559<'_>>,
        updates:&[(PhysicalRowId,R)],moves:&[(PhysicalRowId,Option<PhysicalRowId>)],work:Option<&mut kernel_query::OccurrenceWork1105>,
    )->Result<Self,PhysicalExecutionError>{
        if let Some(work)=work{
            work.with_physical_plan_scope1646(|work|self.edit_private_graph_impl1646(fresh,updates,moves,Some(work)))
        }else{self.edit_private_graph_impl1646(fresh,updates,moves,None)}
    }
    fn edit_private_graph_impl1646<R:AsRef<[Value]>>(&self,fresh:Option<PhysicalFreshBorrow1559<'_>>,
        updates:&[(PhysicalRowId,R)],moves:&[(PhysicalRowId,Option<PhysicalRowId>)],mut work:Option<&mut kernel_query::OccurrenceWork1105>,
    )->Result<Self,PhysicalExecutionError>{
        if fresh.is_none()&&updates.is_empty()&&moves.is_empty(){return Ok(self.clone());}
        let native_extent_changed=fresh.is_some();
        let invalid=||RelQueryError::InconsistentIncrementalDelta;
        let budget=||RelQueryError::OccurrenceWorkBudgetExceeded1105;
        let observer=work.as_deref_mut().map(kernel_query::OccurrenceWork1105::replay_backing_allocator1257).transpose()?;
        let source_header=self.checkpoint_header_len177()?;
        let mut next=self.clone();
        if let Some(fresh)=fresh{
            if self.external_order||!std::ptr::eq(Arc::as_ptr(&self.identity),fresh.source_identity.as_ptr())
                ||self.allocated!=fresh.start{return Err(invalid().into());}
            for &id in fresh.removed{
                if let Some(work)=work.as_deref_mut(){work.reserve_plan_layout1253(next.free.next_push_layout1633().ok_or_else(budget)?)?;}
                next.remove_private1633(id,|this,slot|self.admit_chunk_touch1541(this,slot,work.as_deref_mut(),observer.as_ref()))?;
            }
            for (index,row) in fresh.rows.iter().enumerate(){
                let slot=fresh.start+index;
                if next.allocated!=slot{return Err(invalid().into());}
                let id=PhysicalRowId{slot,generation:0};
                // The exact monotone end is known before allocation. The
                // previous two-phase clone compacted partial newly linked
                // tails; choose that final geometry directly, no second COW.
                let capacity=(fresh.end-slot/CHUNK_SIZE*CHUNK_SIZE).min(CHUNK_SIZE);
                if slot%CHUNK_SIZE==0{
                    let bytes=PhysicalChunk62::empty_fixed_layout_sized1646(next.default_codec,next.column_count,false,capacity)?;
                    if let Some(work)=work.as_deref_mut(){
                        work.reserve_plan_layout1253(bytes.checked_add(next.chunks.next_push_layout1633().ok_or_else(budget)?).ok_or_else(budget)?)?;
                    }
                    let mut chunk=PhysicalChunk62::empty_sized1646(next.default_codec,next.column_count,false,capacity);
                    if let Some(observer)=observer.as_ref(){chunk.charged_fixed1541=Some(observer.charge_header(bytes));}
                    next.chunks.push(Arc::new(chunk));
                }
                let tail=next.tail;
                let chunk=self.admit_chunk_touch1541(&mut next,slot,work.as_deref_mut(),observer.as_ref())?;
                chunk.push_fresh_borrowed1633(Slot62{generation:0,live:true,previous:tail,next:None},row,capacity,work.as_deref_mut())?;
                if let Some(tail)=tail{self.admit_chunk_touch1541(&mut next,tail.slot,work.as_deref_mut(),observer.as_ref())?
                    .metadata.set_next(tail.slot%CHUNK_SIZE,Some(id));}
                else{next.head=Some(id);}
                next.tail=Some(id);next.allocated+=1;next.live+=1;
            }
            if next.allocated!=fresh.end{return Err(invalid().into());}
        }
        for (id,row) in updates{
            if !next.position_live(*id)||!next.certified_shape(row.as_ref()){return Err(invalid().into());}
            let chunk=self.admit_chunk_touch1541(&mut next,id.slot,work.as_deref_mut(),observer.as_ref())?;
            let before=chunk.fixed_layout1541(false)?;
            // Potential type conversion may allocate parallel General backing
            // while the prior arrays stay live. Bound the fixed geometry before
            // conversion; actual arrays replace only their own charge.
            let temp=std::alloc::Layout::array::<Value>(CHUNK_SIZE).map_err(|_|budget())?.size()
                .checked_mul(row.as_ref().len()).ok_or_else(budget)?;
            if let Some(w)=work.as_deref_mut(){w.reserve_plan_layout1253(temp)?;}
            chunk.cells.replace_borrowed1488(id.slot%CHUNK_SIZE,row.as_ref());
            let bytes=chunk.fixed_layout1541(false)?;
            if let Some(charge)=chunk.charged_fixed1541.as_mut(){charge.reconcile_owned_layout1335(bytes);}
            if let Some(w)=work.as_deref_mut(){w.release_plan_layout1253(temp.checked_add(before).and_then(|b|b.checked_sub(bytes)).ok_or_else(budget)?);}
        }
        for &(id,prev) in moves {next.place_live_with1541(id,prev,|this,slot|{
            self.admit_chunk_touch1541(this,slot,work.as_deref_mut(),observer.as_ref())
        })?;}
        next.publish_checkpoint_delta177(source_header,self.chunks.len())?;
        if let Some(work)=work.as_deref_mut(){
            let (metadata,scratch)=if native_extent_changed{next.fresh_directory_envelope1640(self)?}else{(0,0)};
            let bytes=next.committed_chunk_frontier119.iter().try_fold(metadata,|sum,&index|
                sum.checked_add(next.chunks.get(index)?.checkpoint_len177)).ok_or_else(budget)?;
            work.reserve_plan_layout1253(scratch)?;
            let finish=work.admit_dirty_native_digest1547(bytes).map_err(PhysicalExecutionError::from)
                .and_then(|()|next.advance_page_directory121(self));
            work.release_plan_layout1253(scratch);
            finish?;
        }else{next.advance_page_directory121(self)?;}
        next.identity=Arc::new(PhysicalRootIdentity1565::default());Ok(next)
    }

    #[cfg(test)]
    pub(crate) fn audit_bootstrap_shared_fixed_owners1562(&self,prior:&Self,unchanged:&BTreeSet<usize>){
        let exact=self.chunks.iter().zip(prior.chunks.iter()).enumerate()
            .filter(|(_,pair)|Arc::ptr_eq(pair.0,pair.1)).map(|(i,_)|i).collect::<BTreeSet<_>>();
        assert_eq!(&exact,unchanged,"bootstrap carries only original unchanged owners");
    }
    #[cfg(test)]
    pub(crate) fn audit_bootstrap_i64_fixed1578(&self,source_rows:usize,width:usize)->usize{
        use std::{alloc::Layout,sync::atomic::AtomicUsize};
        let pages=source_rows.div_ceil(32);
        assert_eq!(self.chunks.len(),pages);
        let header=Layout::new::<[AtomicUsize;2]>().extend(Layout::new::<PhysicalChunk62>()).unwrap().0.pad_to_align().size();
        for chunk in self.chunks.iter(){
            assert!(chunk.charged_fixed1541.is_some());
            let SlotMetadata62::Linked(metadata)=&chunk.metadata else{panic!("linked physical slots")};
            assert_eq!(metadata.capacity(),32);
            let EncodedCells62::TypedColumns(columns)=&chunk.cells else{panic!("typed physical columns")};
            assert_eq!(columns.capacity(),width);
            assert!(columns.iter().all(|c|matches!(c,TypedNativeColumn62::I64(a) if a.capacity()==32)));
        }
        pages*(header+Layout::array::<Slot62>(32).unwrap().size()
            +Layout::array::<TypedNativeColumn62>(width).unwrap().size()
            +width*Layout::array::<Option<i64>>(32).unwrap().size())
    }
    #[cfg(test)]
    pub(crate) fn audit_i64_fixed_owners1543(&self,changed:&BTreeSet<usize>,width:usize)->usize{
        use std::{alloc::Layout,sync::atomic::AtomicUsize};
        let owned=self.chunks.iter().enumerate().filter(|(_,part)|part.charged_fixed1541.is_some()).map(|(i,_)|i).collect::<BTreeSet<_>>();
        assert_eq!(&owned,changed,"independently derived PhysicalRowId changes must agree with observed native COW owners");
        let header=Layout::new::<[AtomicUsize;2]>().extend(Layout::new::<PhysicalChunk62>()).unwrap().0.pad_to_align().size();
        changed.iter().map(|&index|{
            let chunk=self.chunks.get(index).unwrap();
            let slots=self.allocated.saturating_sub(index*32).min(32);
            assert!(slots>0);
            let SlotMetadata62::Linked(metadata)=&chunk.metadata else{panic!()};
            assert_eq!(metadata.capacity(),slots);
            let EncodedCells62::TypedColumns(columns)=&chunk.cells else{panic!()};
            assert_eq!(columns.capacity(),width);
            assert!(columns.iter().all(|c|matches!(c,TypedNativeColumn62::I64(a) if a.capacity()==slots)));
            header+Layout::array::<Slot62>(slots).unwrap().size()
                +Layout::array::<TypedNativeColumn62>(width).unwrap().size()
                +width*Layout::array::<Option<i64>>(slots).unwrap().size()
        }).sum()
    }
    #[cfg(test)]
    pub(crate) fn apply_transient_free_for_test(
        &self,
        admission: PhysicalAdmission62,
    ) -> Result<Self, PhysicalExecutionError> {
        self.apply_impl::<false>(admission, None)
    }

    fn apply_impl<const MATCHED_REPLACE: bool>(
        &self,
        admission: PhysicalAdmission62,
        predecessors: Option<&[Option<PhysicalRowId>]>,
    ) -> Result<Self, PhysicalExecutionError> {
        if !std::ptr::eq(Arc::as_ptr(&self.identity),admission.source_identity.as_ptr()) {
            return Err(PhysicalExecutionError::StalePreparedTransition);
        }
        let source_header = self.checkpoint_header_len177()?;
        let mut successor = self.clone();
        if MATCHED_REPLACE
            && self.external_order
            && !admission.removed.is_empty()
            && admission.removed.len() == admission.inserted.len()
        {
            let count = admission.removed.len();
            for (i, (expected, row)) in admission.inserted.into_iter().enumerate() {
                let old = admission.removed[count - 1 - i];
                if expected.slot != old.slot
                    || old.generation.checked_add(1) != Some(expected.generation)
                    || !successor.position_live(old)
                    || !successor.certified_shape(&row)
                {
                    return Err(RelQueryError::InconsistentIncrementalDelta.into());
                }
                let chunk = successor.chunk_mut(old.slot);
                let at = old.slot % CHUNK_SIZE;
                chunk.metadata.replace(
                    at,
                    Slot62 {
                        generation: expected.generation,
                        live: true,
                        previous: None,
                        next: None,
                    },
                );
                chunk.cells.replace(at, Some(row));
            }
        } else {
            for id in admission.removed {
                successor.remove(id)?;
            }
            for (index, (expected, row)) in admission.inserted.into_iter().enumerate() {
                if successor.insert(row)? != expected {
                    return Err(RelQueryError::InconsistentIncrementalDelta.into());
                }
                if let Some(order) = predecessors {
                    successor.place_new_after1104(expected, order[index])?;
                }
            }
        }
        successor.publish_checkpoint_delta177(source_header, self.chunks.len())?;
        successor.advance_page_directory121(self)?;
        successor.identity = Arc::new(PhysicalRootIdentity1565::default());
        Ok(successor)
    }

    /// The identity token is minted at physical installation, mutation and
    /// reencoding, and cloned only with unchanged physical authority. Pointer
    /// identity therefore certifies exact immutable pages, slot generations,
    /// placement and checkpoint state without decoding a second row image.
    pub(crate) fn shares_immutable_physical_authority(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.identity, &other.identity)
    }

    pub(crate) fn reencode_chunk(&self, chunk_index: usize, codec: ChunkCodec) -> Option<Self> {
        let chunk = self.chunks.get(chunk_index)?;
        let mut next = self.clone();
        next.chunks[chunk_index] = Arc::new(chunk.reencode(codec, self.column_count));
        next.identity = Arc::new(PhysicalRootIdentity1565::default());
        next.committed_chunk_frontier119.clear();
        next.committed_chunk_frontier119.push(chunk_index);
        let page = next.chunk_page_bytes119(chunk_index).ok()??;
        next.page_directory121.update(2, u64::try_from(chunk_index).ok()?,
            Some(Sha256::digest(&page).into()));
        Some(next)
    }

    #[cfg(test)]
    pub(crate) fn physical_chunk_metadata_for_test(&self) -> Vec<(usize, usize)> {
        self.chunks
            .iter()
            .map(|chunk| {
                (
                    Arc::as_ptr(chunk) as usize,
                    chunk.metadata.capacity_bytes(),
                )
            })
            .collect()
    }

    pub(crate) fn estimated_retained_bytes(&self) -> usize {
        let mut bytes = std::mem::size_of::<Self>()
            + self.chunks.estimated_heap_bytes()
            + self.free.estimated_heap_bytes()
            + self.shape.len() * std::mem::size_of::<PhysicalShape63>();
        for chunk in self.chunks.iter() {
            bytes += std::mem::size_of::<PhysicalChunk62>() + chunk.metadata.capacity_bytes();
            if let Some(frame) = chunk.checkpoint_frame1032.get() {
                bytes += std::mem::size_of::<kernel_durability::PhysicalChunkFrame1032>() + frame.len();
            }
            bytes += match &chunk.cells {
                EncodedCells62::RowMajor(rows) => {
                    rows.capacity() * std::mem::size_of::<Option<Arc<kernel_query::Row>>>()
                        + rows
                            .iter()
                            .flatten()
                            .map(|row| {
                                std::mem::size_of::<kernel_query::Row>()
                                    + row.capacity() * std::mem::size_of::<Value>()
                            })
                            .sum::<usize>()
                }
                EncodedCells62::ColumnMajor(columns) => columns
                    .iter()
                    .map(|col| {
                        col.capacity() * std::mem::size_of::<Option<Arc<Value>>>()
                            + col
                                .iter()
                                .flatten()
                                .map(|_| std::mem::size_of::<Value>())
                                .sum::<usize>()
                    })
                    .sum::<usize>(),
                EncodedCells62::TypedColumns(columns) => columns
                    .iter()
                    .map(|col| match col {
                        TypedNativeColumn62::Bool(v) => {
                            v.capacity() * std::mem::size_of::<Option<bool>>()
                        }
                        TypedNativeColumn62::I64(v) => {
                            v.capacity() * std::mem::size_of::<Option<i64>>()
                        }
                        TypedNativeColumn62::F64(v) => {
                            v.capacity() * std::mem::size_of::<Option<u64>>()
                        }
                        TypedNativeColumn62::Unit(v) => v.capacity() * std::mem::size_of::<bool>(),
                        TypedNativeColumn62::Text(v) => {
                            v.capacity() * std::mem::size_of::<Option<kernel_model::PayloadText>>()
                                + v.iter().flatten().map(kernel_model::PayloadText::heap_capacity).sum::<usize>()
                        }
                        TypedNativeColumn62::General(v) => {
                            v.values.capacity() * std::mem::size_of::<Value>()
                        }
                    })
                    .sum::<usize>(),
            };
        }
        bytes
    }

    pub(crate) fn ordered(
        &self,
    ) -> Result<Vec<(PhysicalRowId, kernel_query::Row)>, PhysicalExecutionError> {
        if self.external_order {
            return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
        }
        let mut out = Vec::with_capacity(self.live);
        if self.append_order {
            for (chunk_index, chunk) in self.chunks.iter().enumerate() {
                // Compiled per-chunk decoder capability: one layout dispatch,
                // a tight typed loop, and no intermediate physical row index.
                // This branch is a scalar 3-column R&D specialization; the
                // generic branch remains authoritative for every other shape.
                if let EncodedCells62::TypedColumns(columns) = &chunk.cells
                    && let [
                        TypedNativeColumn62::I64(first),
                        TypedNativeColumn62::Bool(second),
                        TypedNativeColumn62::Text(third),
                    ] = columns.as_slice()
                {
                    for (offset, slot) in chunk.metadata.iter().enumerate() {
                        if !slot.live || slot.generation != 0 {
                            return Err(PhysicalExecutionError::ColumnShapeMismatch);
                        }
                        let number =
                            first[offset].ok_or(PhysicalExecutionError::ColumnShapeMismatch)?;
                        let flag =
                            second[offset].ok_or(PhysicalExecutionError::ColumnShapeMismatch)?;
                        let text = third[offset]
                            .as_ref()
                            .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?;
                        out.push((
                            PhysicalRowId {
                                slot: chunk_index * CHUNK_SIZE + offset,
                                generation: slot.generation,
                            },
                            vec![
                                Value::I64(number),
                                Value::Bool(flag),
                                Value::Text(text.clone()),
                            ],
                        ));
                    }
                    continue;
                }
                if let EncodedCells62::TypedColumns(columns) = &chunk.cells {
                    let start = out.len();
                    for (offset, slot) in chunk.metadata.iter().enumerate() {
                        if !slot.live || slot.generation != 0 {
                            return Err(PhysicalExecutionError::ColumnShapeMismatch);
                        }
                        out.push((
                            PhysicalRowId {
                                slot: chunk_index * CHUNK_SIZE + offset,
                                generation: slot.generation,
                            },
                            Vec::with_capacity(columns.len()),
                        ));
                    }
                    // Compile once per physical column, not for each Value cell.
                    // Each match arm traverses a concrete typed slice.
                    for column in columns {
                        if column.len() != chunk.metadata.len() {
                            return Err(PhysicalExecutionError::ColumnShapeMismatch);
                        }
                        match column {
                            TypedNativeColumn62::Bool(values) => {
                                for (i, v) in values.iter().enumerate() {
                                    out[start + i].1.push(Value::Bool(
                                        v.ok_or(PhysicalExecutionError::ColumnShapeMismatch)?,
                                    ));
                                }
                            }
                            TypedNativeColumn62::I64(values) => {
                                for (i, v) in values.iter().enumerate() {
                                    out[start + i].1.push(Value::I64(
                                        v.ok_or(PhysicalExecutionError::ColumnShapeMismatch)?,
                                    ));
                                }
                            }
                            TypedNativeColumn62::F64(values) => {
                                for (i, v) in values.iter().enumerate() {
                                    out[start + i].1.push(Value::F64Bits(
                                        v.ok_or(PhysicalExecutionError::ColumnShapeMismatch)?,
                                    ));
                                }
                            }
                            TypedNativeColumn62::Text(values) => {
                                for (i, v) in values.iter().enumerate() {
                                    out[start + i].1.push(Value::Text(
                                        v.as_ref()
                                            .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?
                                            .clone(),
                                    ));
                                }
                            }
                            TypedNativeColumn62::Unit(values) => {
                                for (i, v) in values.iter().enumerate() {
                                    if !*v {
                                        return Err(PhysicalExecutionError::ColumnShapeMismatch);
                                    }
                                    out[start + i].1.push(Value::Unit);
                                }
                            }
                            TypedNativeColumn62::General(values) => {
                                for i in 0..values.len(){
                                    out[start+i].1.push(values.get(i).ok_or(PhysicalExecutionError::ColumnShapeMismatch)?.clone());
                                }
                            }
                        }
                    }
                    continue;
                }
                for (offset, slot) in chunk.metadata.iter().enumerate() {
                    if !slot.live || slot.generation != 0 {
                        return Err(PhysicalExecutionError::ColumnShapeMismatch);
                    }
                    out.push((
                        PhysicalRowId {
                            slot: chunk_index * CHUNK_SIZE + offset,
                            generation: slot.generation,
                        },
                        chunk
                            .cells
                            .row(offset)
                            .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?,
                    ));
                }
            }
            if out.len() != self.live || self.live != self.allocated {
                return Err(PhysicalExecutionError::ColumnShapeMismatch);
            }
            return Ok(out);
        }
        let mut next = self.head;
        while let Some(id) = next {
            if out.len() >= self.live {
                return Err(PhysicalExecutionError::ColumnShapeMismatch);
            }
            let slot = self
                .slot(id)
                .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?;
            out.push((
                id,
                self.row(id)
                    .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?,
            ));
            next = slot.next;
        }
        if out.len() != self.live {
            return Err(PhysicalExecutionError::ColumnShapeMismatch);
        }
        Ok(out)
    }
}

#[cfg(test)]
fn original_order62(source: &InstalledRelation) -> Vec<(PhysicalRowId, kernel_query::Row)> {
    source
        .ordered_rows_with_positions()
        .map(|p| {
            let (id, pos) = p.unwrap();
            (
                id,
                native_relation::materialize_native_row(&source.data, pos).unwrap(),
            )
        })
        .collect()
}

#[cfg(test)]
fn sample62(n: usize) -> NativeRelation {
    NativeRelation::typed_columnar(vec![
        NativeColumn::I64((0..n as i64).collect::<Vec<_>>().into()),
        NativeColumn::Bool((0..n).map(|i| i % 2 == 0).collect::<Vec<_>>().into()),
        NativeColumn::Text((0..n).map(|i| format!("v{i}")).collect::<Vec<_>>().into_iter().map(kernel_model::PayloadText::from).collect::<Vec<_>>().into()),
    ])
    .unwrap()
}

#[cfg(test)]
fn sample_row62(i: usize) -> kernel_query::Row {
    vec![
        Value::I64(i as i64),
        Value::Bool(i % 2 == 0),
        Value::Text(format!("v{i}").into()),
    ]
}

#[test]
fn cont175_physical_fifo_borrowed_matches_native_owned_all_codecs_and_generations() {
    let rows = (0..99).map(sample_row62).collect::<Vec<_>>();
    let mut direct = ChunkAuthority62::install_rows(
        &[PhysicalShape63::Any; 3], rows,
        ChunkCodec::TypedColumnsV3,
    ).unwrap();
    let visit = |direct: &ChunkAuthority62| {
        let owned = direct.ordered().unwrap();
        let mut index = 0usize;
        direct.visit_physical_fifo_borrowed(|id, borrowed| {
            let (expected_id, expected_row) = &owned[index];
            assert_eq!(id, *expected_id);
            assert_eq!(borrowed.columns(), expected_row.len());
            for (column, value) in expected_row.iter().enumerate() {
                assert!(borrowed.cell(column)?.matches_value(value));
            }
            index += 1;
            Ok(())
        }).unwrap();
        assert_eq!(index, owned.len());
    };
    visit(&direct); // Dense append-order without an owned row array.
    let removed = direct.ordered().unwrap()[10].0;
    direct = direct.apply(
        direct.plan(&[removed], &[sample_row62(300)]).unwrap(),
    ).unwrap();
    assert_ne!(direct.ordered().unwrap()[10].0, removed);
    direct = direct.reencode_chunk(0, ChunkCodec::RowMajorV1).unwrap();
    direct = direct.reencode_chunk(1, ChunkCodec::ColumnMajorV2).unwrap();
    visit(&direct); // Sparse physical FIFO with mixed codecs, reused generation.
    let external = ChunkAuthority62::install_rows_external_order(
        &[PhysicalShape63::Any], [vec![Value::I64(1)]],
        ChunkCodec::TypedColumnsV3,
    ).unwrap();
    assert!(external.visit_physical_fifo_borrowed(|_, _| Ok(())).is_err());
    // Every typed and general cell must compare to its exact model type.
    assert!(!BorrowedCell67::I64(7).matches_value(&Value::Bool(true)));
    assert!(!BorrowedCell67::Text(&kernel_model::PayloadText::from("7")).matches_value(&Value::Text("8".into())));
}

#[test]
fn cont1057_exact_borrowed_postimage_rejects_raw_alias_width_and_stale_generation() {
    let first = vec![Value::Text("Alpha".into()), Value::F64Bits(0), Value::Seq(vec![Value::I64(7)].into())];
    let second = vec![Value::Text("Beta".into()), Value::F64Bits(1u64 << 63), Value::Seq(vec![Value::I64(8)].into())];
    for codec in [ChunkCodec::RowMajorV1, ChunkCodec::ColumnMajorV2, ChunkCodec::TypedColumnsV3] {
        let root = ChunkAuthority62::install_rows(&[PhysicalShape63::Any; 3], [first.clone(), second.clone()], codec).unwrap();
        let pinned = root.clone();
        let old = PhysicalRowId { slot: 0, generation: 0 };
        let other = PhysicalRowId { slot: 1, generation: 0 };
        assert!(root.matches_raw_row1057(old, &first));
        assert!(root.matches_raw_row1057(other, &second));
        let mut alias = first.clone(); alias[0] = Value::Text("alpha".into());
        assert!(!root.matches_raw_row1057(old, &alias));
        alias = first.clone(); alias[1] = Value::F64Bits(1u64 << 63);
        assert!(!root.matches_raw_row1057(old, &alias));
        assert!(!root.matches_raw_row1057(old, &first[..2]));
        let mut wider = first.clone(); wider.push(Value::Unit);
        assert!(!root.matches_raw_row1057(old, &wider));
        let successor = root.apply(root.plan(&[old], std::slice::from_ref(&second)).unwrap()).unwrap();
        let new = successor.ordered().unwrap().last().unwrap().0;
        assert_eq!(new, PhysicalRowId { slot: 0, generation: 1 });
        assert!(!successor.matches_raw_row1057(old, &first));
        assert!(!successor.matches_raw_row1057(old, &second));
        assert!(successor.matches_raw_row1057(new, &second));
        assert!(pinned.matches_raw_row1057(old, &first));
        assert!(!pinned.matches_raw_row1057(new, &second));
    }
}

#[test]
fn cont1037_native_scan_reuses_columnar_scratch_and_borrows_row_major() {
    let rows = (0..99).map(|i| vec![Value::I64(i), Value::Seq(vec![Value::Text(format!("nested-{i}").into())].into())]).collect::<Vec<_>>();
    for codec in [ChunkCodec::RowMajorV1, ChunkCodec::ColumnMajorV2, ChunkCodec::TypedColumnsV3] {
        let source = ChunkAuthority62::install_rows(&[PhysicalShape63::Any; 2], rows.clone(), codec).unwrap();
        let pinned = source.clone();
        let removed = source.ordered().unwrap()[10].0;
        let next = source.apply(source.plan(&[removed], &[vec![Value::I64(100), Value::Seq(vec![].into())]]).unwrap()).unwrap();
        let next = next.reencode_chunk(0, ChunkCodec::RowMajorV1).unwrap().reencode_chunk(1, ChunkCodec::ColumnMajorV2).unwrap();
        for owner in [&pinned, &next] {
            let expected = owner.ordered().unwrap();
            let mut scratch = NativeVec::new_in(NativeAllocation);
            let mut index = 0;
            let mut reused = None;
            owner.visit_physical_fifo_borrowed(|id, borrowed| {
                let direct = match borrowed.cells {
                    EncodedCells62::RowMajor(rows) => Some(rows[borrowed.offset].as_ref().unwrap().as_ptr()),
                    _ => None,
                };
                let prior_capacity = scratch.capacity();
                borrowed.visit_values(&mut scratch, |values| {
                    assert_eq!((id, values), (expected[index].0, expected[index].1.as_slice()));
                    if let Some(ptr) = direct {
                        assert_eq!(values.as_ptr(), ptr);
                    } else if let Some(ptr) = reused {
                        assert_eq!(values.as_ptr(), ptr);
                    } else {
                        reused = Some(values.as_ptr());
                    }
                    Ok(())
                })?;
                if direct.is_some() {
                    assert_eq!(scratch.capacity(), prior_capacity);
                }
                index += 1;
                Ok(())
            }).unwrap();
            assert_eq!(index, expected.len());
            let err = owner.visit_physical_fifo_borrowed(|_, borrowed| {
                borrowed.visit_values(&mut scratch, |_| Err(PhysicalExecutionError::ColumnShapeMismatch))
            });
            assert!(matches!(err, Err(PhysicalExecutionError::ColumnShapeMismatch)));
        }
    }
}

#[test]
fn cont62_mixed_chunk_codecs_snapshots_generations_and_exact_fifo() {
    let nested = NativeRelation::row_store(
        (0..91)
            .map(|i| {
                vec![
                    Value::I64(i),
                    Value::Seq(vec![
                        Value::Option(Some(kernel_model::PayloadBox::new(Value::Text(format!("key{i}").into())))),
                        Value::I64(i * 2),
                    ].into()),
                    Value::Bag {
                        equivalence: SemanticId::new(1),
                        entries: vec![(Value::I64(i), 2)].into(),
                    },
                ]
            })
            .collect(),
    );
    for data in [sample62(91), nested] {
        let mut legacy = InstalledRelation::new(data.clone());
        let mut source = ChunkAuthority62::from_native(&data, ChunkCodec::RowMajorV1).unwrap();
        let retained = source.clone();
        let legacy_retained = legacy.clone();
        assert_eq!(source.ordered().unwrap(), original_order62(&legacy));
        source = source.reencode_chunk(0, ChunkCodec::ColumnMajorV2).unwrap();
        source = source.reencode_chunk(2, ChunkCodec::ColumnMajorV2).unwrap();
        source = source
            .reencode_chunk(1, ChunkCodec::TypedColumnsV3)
            .unwrap();
        assert_eq!(source.chunks[0].codec, ChunkCodec::ColumnMajorV2);
        assert_eq!(source.chunks[1].codec, ChunkCodec::TypedColumnsV3);
        assert_eq!(source.ordered().unwrap(), original_order62(&legacy));
        assert_eq!(
            source.value(
                PhysicalRowId {
                    slot: 1,
                    generation: 0
                },
                0
            ),
            Some(&Value::I64(1))
        );
        assert_eq!(
            retained.ordered().unwrap(),
            original_order62(&legacy_retained)
        );
        for step in 0..160 {
            let ordered = source.ordered().unwrap();
            let removed = if step % 5 == 0 {
                vec![]
            } else {
                vec![ordered[(step * 37 + 3) % ordered.len()].0]
            };
            let row = if step % 5 == 0 || !matches!(&data, NativeRelation::RowStore { .. }) {
                if matches!(&data, NativeRelation::RowStore { .. }) {
                    vec![
                        Value::I64((1000 + step) as i64),
                        Value::Seq(vec![Value::I64(step as i64)].into()),
                        Value::Bag {
                            equivalence: SemanticId::new(1),
                            entries: vec![].into(),
                        },
                    ]
                } else {
                    sample_row62(step + 1000)
                }
            } else {
                vec![
                    Value::I64((1000 + step) as i64),
                    Value::Seq(vec![Value::I64(step as i64)].into()),
                    Value::Bag {
                        equivalence: SemanticId::new(1),
                        entries: vec![].into(),
                    },
                ]
            };
            let next = source.plan(&removed, std::slice::from_ref(&row)).unwrap();
            let sibling = source.clone();
            let stale = source.plan(&removed, std::slice::from_ref(&row)).unwrap();
            let new_source = source.apply(next).unwrap();
            assert!(new_source.apply(stale).is_err());
            assert!(
                sibling
                    .apply(source.plan(&removed, std::slice::from_ref(&row)).unwrap())
                    .is_ok()
            );
            for id in removed {
                let pos = legacy.position(id).unwrap();
                assert_eq!(legacy.remove_row(pos).unwrap(), id);
            }
            let inserted_id = legacy.push_row(&row).unwrap();
            let actual_last = new_source.ordered().unwrap().last().unwrap().0;
            assert_eq!(inserted_id, actual_last);
            assert_eq!(new_source.ordered().unwrap(), original_order62(&legacy));
            source = new_source;
            if step % 17 == 0 {
                let ci = (step / 17) % source.chunks.len();
                source = source
                    .reencode_chunk(ci, ChunkCodec::ColumnMajorV2)
                    .unwrap();
            }
        }
        assert_eq!(
            retained.ordered().unwrap(),
            original_order62(&legacy_retained)
        );
    }
}

#[test]
fn cont62_invalid_source_and_generational_overflow_fail_closed() {
    let mut source = ChunkAuthority62::from_native(&sample62(3), ChunkCodec::RowMajorV1).unwrap();
    let removed = PhysicalRowId {
        slot: 1,
        generation: 0,
    };
    let plan = source.plan(&[removed], &[sample_row62(7)]).unwrap();
    let sibling = source.reencode_chunk(0, ChunkCodec::ColumnMajorV2).unwrap();
    assert!(sibling.apply(plan).is_err());
    assert!(source.plan(&[removed, removed], &[]).is_err());
    source.chunk_mut(1).metadata.set_generation(1, u64::MAX);
    assert!(
        source
            .plan(
                &[PhysicalRowId {
                    slot: 1,
                    generation: u64::MAX
                }],
                &[]
            )
            .is_err()
    );
}

#[test]
#[ignore = "CONT62 native-only 44-pair release benchmark; not whole B1-B3"]
fn cont62_native_physical_singleton_matched_benchmark() {
    for n in [1000, 10000, 20000] {
        let data = sample62(n);
        let legacy = InstalledRelation::new(data.clone());
        let candidate = ChunkAuthority62::from_native(&data, ChunkCodec::RowMajorV1).unwrap();
        let row = sample_row62(n + 41);
        let mut legacy_times = Vec::new();
        let mut candidate_times = Vec::new();
        for round in 0..44 {
            let run_legacy = || {
                let tick = Instant::now();
                let mut x = legacy.clone();
                black_box(x.push_row(&row).unwrap());
                black_box(x);
                tick.elapsed().as_nanos()
            };
            let run_candidate = || {
                let tick = Instant::now();
                let plan = candidate.plan(&[], std::slice::from_ref(&row)).unwrap();
                let next = candidate.apply(plan).unwrap();
                black_box(next);
                tick.elapsed().as_nanos()
            };
            let (a, b) = if round % 2 == 0 {
                (run_legacy(), run_candidate())
            } else {
                let b = run_candidate();
                let a = run_legacy();
                (a, b)
            };
            legacy_times.push(a);
            candidate_times.push(b);
            println!("CONT62_NATIVE|n={n}|pair={round}|legacy_ns={a}|chunk_ns={b}");
        }
        legacy_times.sort_unstable();
        candidate_times.sort_unstable();
        println!(
            "CONT62_NATIVE_SUMMARY|n={n}|legacy_median_ns={}|chunk_median_ns={}",
            legacy_times[22], candidate_times[22]
        );
    }
}

#[test]
fn cont62_untouched_chunks_are_shared_and_codec_is_per_chunk() {
    let data = sample62(320);
    let source = ChunkAuthority62::from_native(&data, ChunkCodec::RowMajorV1).unwrap();
    let after = source
        .apply(source.plan(&[], &[sample_row62(777)]).unwrap())
        .unwrap();
    assert_eq!(source.chunks.len(), after.chunks.len() - 1);
    for k in 0..source.chunks.len() - 1 {
        assert!(Arc::ptr_eq(&source.chunks[k], &after.chunks[k]));
    }
    let after_reencode = after.reencode_chunk(1, ChunkCodec::ColumnMajorV2).unwrap();
    assert!(!Arc::ptr_eq(&after.chunks[1], &after_reencode.chunks[1]));
    for k in 0..after.chunks.len() {
        if k != 1 {
            assert!(Arc::ptr_eq(&after.chunks[k], &after_reencode.chunks[k]));
        }
    }
    assert_eq!(after.ordered().unwrap(), after_reencode.ordered().unwrap());
    assert_eq!(
        source.ordered().unwrap(),
        original_order62(&InstalledRelation::new(data))
    );
}

#[test]
#[ignore = "CONT62 native-only DELETE+INSERT 44-pair release benchmark"]
fn cont62_native_delete_insert_matched_benchmark() {
    for n in [1000, 10000, 20000] {
        let data = sample62(n);
        let legacy = InstalledRelation::new(data.clone());
        let candidate = ChunkAuthority62::from_native(&data, ChunkCodec::TypedColumnsV3).unwrap();
        let removed = PhysicalRowId {
            slot: n / 2,
            generation: 0,
        };
        let row = sample_row62(n + 41);
        let expected = {
            let mut a = legacy.clone();
            a.remove_row(n / 2).unwrap();
            a.push_row(&row).unwrap();
            original_order62(&a)
        };
        let new = candidate
            .apply(
                candidate
                    .plan(&[removed], std::slice::from_ref(&row))
                    .unwrap(),
            )
            .unwrap();
        assert_eq!(new.ordered().unwrap(), expected);
        let mut old_ns = Vec::new();
        let mut new_ns = Vec::new();
        for round in 0..44 {
            let do_old = || {
                let tick = Instant::now();
                let mut a = legacy.clone();
                a.remove_row(n / 2).unwrap();
                a.push_row(&row).unwrap();
                black_box(a);
                tick.elapsed().as_nanos()
            };
            let do_new = || {
                let tick = Instant::now();
                let p = candidate
                    .plan(&[removed], std::slice::from_ref(&row))
                    .unwrap();
                let a = candidate.apply(p).unwrap();
                black_box(a);
                tick.elapsed().as_nanos()
            };
            let (a, b) = if round % 2 == 0 {
                (do_old(), do_new())
            } else {
                let b = do_new();
                let a = do_old();
                (a, b)
            };
            old_ns.push(a);
            new_ns.push(b);
            println!("CONT62_DELETE_INSERT|n={n}|pair={round}|legacy_ns={a}|chunk_ns={b}");
        }
        old_ns.sort_unstable();
        new_ns.sort_unstable();
        println!(
            "CONT62_DELETE_INSERT_SUMMARY|n={n}|legacy_median_ns={}|chunk_median_ns={}",
            old_ns[22], new_ns[22]
        );
    }
}

#[test]
fn cont62_multi_remove_lifo_and_independent_codec_change() {
    let data = sample62(97);
    let mut legacy = InstalledRelation::new(data.clone());
    let source = ChunkAuthority62::from_native(&data, ChunkCodec::TypedColumnsV3).unwrap();
    let remove = [
        PhysicalRowId {
            slot: 4,
            generation: 0,
        },
        PhysicalRowId {
            slot: 35,
            generation: 0,
        },
        PhysicalRowId {
            slot: 66,
            generation: 0,
        },
    ];
    let inserted = [
        sample_row62(200),
        sample_row62(201),
        sample_row62(202),
        sample_row62(203),
        sample_row62(204),
    ];
    let plan = source.plan(&remove, &inserted).unwrap();
    let ids = plan.inserted.iter().map(|(id, _)| *id).collect::<Vec<_>>();
    assert_eq!(ids[0].slot, 66);
    assert_eq!(ids[1].slot, 35);
    assert_eq!(ids[2].slot, 4);
    assert_eq!(ids[3].slot, 97);
    assert_eq!(ids[4].slot, 98);
    let mut successor = source.apply(plan).unwrap();
    for id in remove {
        let position = legacy.position(id).unwrap();
        legacy.remove_row(position).unwrap();
    }
    for row in &inserted {
        legacy.push_row(row).unwrap();
    }
    assert_eq!(successor.ordered().unwrap(), original_order62(&legacy));
    let snap = successor.clone();
    successor = successor.reencode_chunk(1, ChunkCodec::RowMajorV1).unwrap();
    successor = successor
        .reencode_chunk(0, ChunkCodec::TypedColumnsV3)
        .unwrap();
    assert_eq!(successor.ordered().unwrap(), snap.ordered().unwrap());
}

#[test]
fn cont63_physical_shape_independent_of_codec_and_failed_admission_is_atomic() {
    let data = sample62(97);
    let source = ChunkAuthority62::from_native(&data, ChunkCodec::TypedColumnsV3).unwrap();
    let before = source.ordered().unwrap();
    let malformed = vec![
        Value::I64(200),
        Value::Text("invalid bool".into()),
        Value::Text("ok".into()),
    ];
    assert!(matches!(
        source.plan(&[], &[malformed]),
        Err(PhysicalExecutionError::PhysicalTypeMismatch)
    ));
    assert_eq!(source.ordered().unwrap(), before);
    let changed_codec = source.reencode_chunk(0, ChunkCodec::RowMajorV1).unwrap();
    assert_eq!(changed_codec.shape, source.shape);
    assert_eq!(changed_codec.ordered().unwrap(), before);
    let valid = sample_row62(300);
    let successor = changed_codec
        .apply(changed_codec.plan(&[], &[valid]).unwrap())
        .unwrap();
    assert_eq!(successor.live, 98);
    assert_eq!(source.live, 97);
}

#[test]
#[ignore = "CONT62 memory estimate, per-owned-root logical bytes, not allocator RSS"]
fn cont62_native_memory_estimate() {
    for n in [1000, 10000, 20000] {
        let source = sample62(n);
        let baseline = InstalledRelation::new(source.clone());
        let chunk = ChunkAuthority62::from_native(&source, ChunkCodec::TypedColumnsV3).unwrap();
        let row_major = ChunkAuthority62::from_native(&source, ChunkCodec::RowMajorV1).unwrap();
        println!(
            "CONT63_MEMORY|n={n}|rowmajor_est={}|baseline_est={}",
            row_major.estimated_retained_bytes(),
            installed_relation_estimated_retained_bytes(&baseline)
        );
        println!(
            "CONT62_MEMORY|n={n}|baseline_est={}|chunk_est={}|value_size={}|slot_size={}",
            installed_relation_estimated_retained_bytes(&baseline),
            chunk.estimated_retained_bytes(),
            std::mem::size_of::<Value>(),
            std::mem::size_of::<Slot62>()
        );
    }
}

#[test]
#[ignore = "CONT63 44-pair read/scan sentinel; includes full typed row materialization"]
fn cont63_read_scan_matched_benchmark() {
    for n in [1000, 10000, 20000] {
        let data = sample62(n);
        let legacy = InstalledRelation::new(data.clone());
        for codec in [
            ChunkCodec::RowMajorV1,
            ChunkCodec::ColumnMajorV2,
            ChunkCodec::TypedColumnsV3,
        ] {
            let candidate = ChunkAuthority62::from_native(&data, codec).unwrap();
            assert_eq!(original_order62(&legacy), candidate.ordered().unwrap());
            for round in 0..44 {
                let old_scan = || {
                    let t = Instant::now();
                    black_box(original_order62(&legacy));
                    t.elapsed().as_nanos()
                };
                let new_scan = || {
                    let t = Instant::now();
                    black_box(candidate.ordered().unwrap());
                    t.elapsed().as_nanos()
                };
                let (baseline_ns, direct_ns) = if round % 2 == 0 {
                    (old_scan(), new_scan())
                } else {
                    let b = new_scan();
                    let a = old_scan();
                    (a, b)
                };
                println!(
                    "CONT63_SCAN|codec={codec:?}|n={n}|round={round}|baseline_ns={baseline_ns}|direct_ns={direct_ns}"
                );
            }
        }
    }
}

#[test]
fn cont64_source_native_install_exact_multi_transition_and_snapshot() {
    let schema = [
        PhysicalShape63::I64,
        PhysicalShape63::Bool,
        PhysicalShape63::Text,
    ];
    for n in [0, 1, 31, 32, 33, 95, 320] {
        let installed = ChunkAuthority62::install_rows(
            &schema,
            (0..n).map(sample_row62),
            ChunkCodec::TypedColumnsV3,
        )
        .unwrap();
        assert_eq!(installed.live, n);
        assert_eq!(installed.allocated, n);
        assert_eq!(installed.chunks.len(), n.div_ceil(CHUNK_SIZE));
        assert_eq!(
            installed.ordered().unwrap(),
            (0..n)
                .map(|i| (
                    PhysicalRowId {
                        slot: i,
                        generation: 0
                    },
                    sample_row62(i),
                ))
                .collect::<Vec<_>>()
        );
        let original = installed.clone();
        let after = installed
            .apply(installed.plan(&[], &[sample_row62(999)]).unwrap())
            .unwrap();
        assert_eq!(original.ordered().unwrap().len(), n);
        assert_eq!(after.ordered().unwrap().len(), n + 1);
        assert!(
            original
                .apply(after.plan(&[], &[sample_row62(1000)]).unwrap())
                .is_err()
        );
    }
    let wrong_schema = [PhysicalShape63::Bool];
    assert!(
        ChunkAuthority62::install_rows(
            &wrong_schema,
            [sample_row62(1)],
            ChunkCodec::TypedColumnsV3
        )
        .is_err()
    );
    let data = sample62(97);
    let mut baseline = InstalledRelation::new(data);
    let mut current = ChunkAuthority62::install_rows(
        &schema,
        (0..97).map(sample_row62),
        ChunkCodec::TypedColumnsV3,
    )
    .unwrap();
    let retained = current.clone();
    let initial = original_order62(&baseline);
    for step in 0..128 {
        let before = current.ordered().unwrap();
        let victim = before[(step * 17) % before.len()].0;
        let count = 1 + (step % 3 == 0) as usize;
        let rows = (0..count)
            .map(|k| sample_row62(1000 + step * 3 + k))
            .collect::<Vec<_>>();
        let plan = current.plan(&[victim], &rows).unwrap();
        let branch = current.apply(plan).unwrap();
        let position = baseline.position(victim).unwrap();
        assert_eq!(baseline.remove_row(position).unwrap(), victim);
        for row in &rows {
            baseline.push_row(row).unwrap();
        }
        assert_eq!(
            branch.ordered().unwrap(),
            original_order62(&baseline),
            "step {step}"
        );
        assert!(
            current
                .apply(branch.plan(&[], &[sample_row62(2000 + step)]).unwrap())
                .is_err()
        );
        current = branch;
        if step % 19 == 0 {
            let ci = (step / 19) % current.chunks.len();
            current = current.reencode_chunk(ci, ChunkCodec::RowMajorV1).unwrap();
        }
        assert_eq!(
            current.ordered().unwrap(),
            original_order62(&baseline),
            "reencode {step}"
        );
    }
    assert_eq!(retained.ordered().unwrap(), initial);
}

#[test]
#[ignore = "CONT64 source-native installation vs row-by-row from_native; setup cost only"]
fn cont64_initial_install_matched_benchmark() {
    let schema = [
        PhysicalShape63::I64,
        PhysicalShape63::Bool,
        PhysicalShape63::Text,
    ];
    for n in [1000, 10000, 20000] {
        let data = sample62(n);
        let candidate = ChunkAuthority62::install_rows(
            &schema,
            (0..n).map(sample_row62),
            ChunkCodec::TypedColumnsV3,
        )
        .unwrap();
        let baseline = ChunkAuthority62::from_native(&data, ChunkCodec::TypedColumnsV3).unwrap();
        assert_eq!(baseline.ordered().unwrap(), candidate.ordered().unwrap());
        for pair in 0..44 {
            let original = || {
                let tick = Instant::now();
                black_box(
                    ChunkAuthority62::from_native(&data, ChunkCodec::TypedColumnsV3).unwrap(),
                );
                tick.elapsed().as_nanos()
            };
            let native = || {
                let tick = Instant::now();
                black_box(
                    ChunkAuthority62::install_rows(
                        &schema,
                        (0..n).map(sample_row62),
                        ChunkCodec::TypedColumnsV3,
                    )
                    .unwrap(),
                );
                tick.elapsed().as_nanos()
            };
            let (baseline_ns, candidate_ns) = if pair % 2 == 0 {
                (original(), native())
            } else {
                let b = native();
                let a = original();
                (a, b)
            };
            println!(
                "CONT64_INSTALL|n={n}|pair={pair}|baseline_ns={baseline_ns}|candidate_ns={candidate_ns}"
            );
        }
    }
}

fn cont64_mixed_row(i: usize) -> kernel_query::Row {
    vec![
        Value::I64(i as i64),
        Value::Bool(i % 2 == 0),
        Value::Text(format!("mixed{i}").into()),
        Value::F64Bits((i as f64 / 3.0).to_bits()),
        Value::Unit,
    ]
}

#[test]
fn cont64_compiled_shape_generic_scan_parity() {
    let shape = [
        PhysicalShape63::I64,
        PhysicalShape63::Bool,
        PhysicalShape63::Text,
        PhysicalShape63::F64,
        PhysicalShape63::Unit,
    ];
    let base = ChunkAuthority62::install_rows(
        &shape,
        (0..101).map(cont64_mixed_row),
        ChunkCodec::TypedColumnsV3,
    )
    .unwrap();
    let original = (0..101)
        .map(|i| {
            (
                PhysicalRowId {
                    slot: i,
                    generation: 0,
                },
                cont64_mixed_row(i),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(base.ordered().unwrap(), original);
    let mixed = base
        .reencode_chunk(0, ChunkCodec::ColumnMajorV2)
        .unwrap()
        .reencode_chunk(2, ChunkCodec::RowMajorV1)
        .unwrap();
    assert_eq!(mixed.ordered().unwrap(), original);
    assert_eq!(base.ordered().unwrap(), original);
    let after = mixed
        .apply(
            mixed
                .plan(
                    &[PhysicalRowId {
                        slot: 31,
                        generation: 0,
                    }],
                    &[cont64_mixed_row(10000)],
                )
                .unwrap(),
        )
        .unwrap();
    assert_eq!(after.ordered().unwrap().len(), 101);
    assert_eq!(
        after.ordered().unwrap().last().unwrap().1,
        cont64_mixed_row(10000)
    );
    assert_eq!(base.ordered().unwrap(), original);
}

#[test]
#[ignore = "CONT64 per-column compiled scan, 44 matched AB/BA pairs, no general speedup presumed"]
fn cont64_compiled_scan_matched_benchmark() {
    for n in [1000, 10000, 20000] {
        let shape = [
            PhysicalShape63::I64,
            PhysicalShape63::Bool,
            PhysicalShape63::Text,
            PhysicalShape63::F64,
            PhysicalShape63::Unit,
        ];
        let old_rows = (0..n).map(cont64_mixed_row).collect::<Vec<_>>();
        let types = [
            kernel_schema::TypeExpr::Scalar(kernel_schema::ScalarType::I64),
            kernel_schema::TypeExpr::Scalar(kernel_schema::ScalarType::Bool),
            kernel_schema::TypeExpr::Scalar(kernel_schema::ScalarType::Text),
            kernel_schema::TypeExpr::Scalar(kernel_schema::ScalarType::F64),
            kernel_schema::TypeExpr::Scalar(kernel_schema::ScalarType::Unit),
        ];
        let legacy =
            InstalledRelation::new(NativeRelation::typed_from_rows(&old_rows, &types).unwrap());
        let new = ChunkAuthority62::install_rows(
            &shape,
            (0..n).map(cont64_mixed_row),
            ChunkCodec::TypedColumnsV3,
        )
        .unwrap();
        assert_eq!(original_order62(&legacy), new.ordered().unwrap());
        for round in 0..44 {
            let old_scan = || {
                let t = Instant::now();
                black_box(original_order62(&legacy));
                t.elapsed().as_nanos()
            };
            let compiled_scan = || {
                let t = Instant::now();
                black_box(new.ordered().unwrap());
                t.elapsed().as_nanos()
            };
            let (a, b) = if round % 2 == 0 {
                (old_scan(), compiled_scan())
            } else {
                let b = compiled_scan();
                let a = old_scan();
                (a, b)
            };
            println!("CONT64_SCAN|n={n}|round={round}|baseline_ns={a}|candidate_ns={b}");
            let generic = || {
                let t = Instant::now();
                let mut out = Vec::with_capacity(new.live);
                for (ci, chunk) in new.chunks.iter().enumerate() {
                    for (offset, slot) in chunk.metadata.iter().enumerate() {
                        out.push((
                            PhysicalRowId {
                                slot: ci * CHUNK_SIZE + offset,
                                generation: slot.generation,
                            },
                            chunk.cells.row(offset).unwrap(),
                        ));
                    }
                }
                black_box(out);
                t.elapsed().as_nanos()
            };
            let (generic_ns, compiled_ns) = if round % 2 == 0 {
                (generic(), compiled_scan())
            } else {
                let b = compiled_scan();
                let a = generic();
                (a, b)
            };
            println!(
                "CONT64_GENERIC_SCAN|n={n}|round={round}|generic_ns={generic_ns}|compiled_ns={compiled_ns}"
            );
        }
    }
}

// Borrowed, chunk-local typed value. The lifetime is tied to an immutable
// physical root, not a schema version or a transaction scratch buffer.
#[derive(Clone, Copy, Debug)]
pub(crate) enum BorrowedCell67<'a> {
    Unit,
    Bool(bool),
    I64(i64),
    F64Bits(u64),
    Text(&'a kernel_model::PayloadText),
    General(&'a Value),
}

impl BorrowedCell67<'_> {
    // Compare encoded cell data to the canonical model row without
    // allocating a second owned Value/Row. General supports algebraic
    // values, while specialized cells retain their exact scalar identity.
    pub(crate) fn matches_value(self, expected: &Value) -> bool {
        self.try_matches_value1262(expected,&mut |_|Ok::<(),std::convert::Infallible>(()))
            .unwrap_or_else(|impossible|match impossible {})
    }
    pub(crate) fn try_matches_value1262<E>(self,expected:&Value,charge:&mut impl FnMut(kernel_model::RawValueCompare1262)->Result<(),E>)->Result<bool,E>{
        if let Self::General(a)=self{return a.try_raw_equal1262(expected,charge)}
        charge(kernel_model::RawValueCompare1262::Pair)?;
        Ok(match (self,expected){
            (Self::Unit, Value::Unit) => true,
            (Self::Bool(a), Value::Bool(b)) => a == *b,
            (Self::I64(a), Value::I64(b)) => a == *b,
            (Self::F64Bits(a), Value::F64Bits(b)) => a == *b,
            (Self::Text(a), Value::Text(b)) => kernel_model::try_raw_text_equal1262(a,b,charge)?,
            _ => false,
        })
    }

    pub(crate) fn to_owned(self) -> Value {
        match self {
            Self::Unit => Value::Unit,
            Self::Bool(value) => Value::Bool(value),
            Self::I64(value) => Value::I64(value),
            Self::F64Bits(value) => Value::F64Bits(value),
            Self::Text(value) => Value::Text(value.clone()),
            Self::General(value) => value.clone(),
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct BorrowedRow67<'a> {
    cells: &'a EncodedCells62,
    offset: usize,
    columns: usize,
}

impl<'a> BorrowedRow67<'a> {
    pub(crate) fn columns(&self) -> usize {
        self.columns
    }

    pub(crate) fn cell(
        &self,
        column: usize,
    ) -> Result<BorrowedCell67<'a>, PhysicalExecutionError> {
        if column >= self.columns {
            return Err(PhysicalExecutionError::ColumnShapeMismatch);
        }
        match self.cells {
            EncodedCells62::TypedColumns(columns) => match columns.get(column) {
                Some(TypedNativeColumn62::Unit(data))
                    if data.get(self.offset) == Some(&true) =>
                {
                    Ok(BorrowedCell67::Unit)
                }
                Some(TypedNativeColumn62::Bool(data)) => data
                    .get(self.offset)
                    .and_then(|x| *x)
                    .map(BorrowedCell67::Bool)
                    .ok_or(PhysicalExecutionError::ColumnShapeMismatch),
                Some(TypedNativeColumn62::I64(data)) => data
                    .get(self.offset)
                    .and_then(|x| *x)
                    .map(BorrowedCell67::I64)
                    .ok_or(PhysicalExecutionError::ColumnShapeMismatch),
                Some(TypedNativeColumn62::F64(data)) => data
                    .get(self.offset)
                    .and_then(|x| *x)
                    .map(BorrowedCell67::F64Bits)
                    .ok_or(PhysicalExecutionError::ColumnShapeMismatch),
                Some(TypedNativeColumn62::Text(data)) => data
                    .get(self.offset)
                    .and_then(Option::as_ref)
                    .map(BorrowedCell67::Text)
                    .ok_or(PhysicalExecutionError::ColumnShapeMismatch),
                Some(TypedNativeColumn62::General(data)) => data
                    .get(self.offset)
                    .map(BorrowedCell67::General)
                    .ok_or(PhysicalExecutionError::ColumnShapeMismatch),
                _ => Err(PhysicalExecutionError::ColumnShapeMismatch),
            },
            EncodedCells62::RowMajor(rows) => rows
                .get(self.offset)
                .and_then(Option::as_deref)
                .and_then(|row| row.get(column))
                .map(BorrowedCell67::General)
                .ok_or(PhysicalExecutionError::ColumnShapeMismatch),
            EncodedCells62::ColumnMajor(columns) => columns
                .get(column)
                .and_then(|data| data.get(self.offset))
                .and_then(Option::as_deref)
                .map(BorrowedCell67::General)
                .ok_or(PhysicalExecutionError::ColumnShapeMismatch),
        }
    }

    /// Expose a contiguous logical row for one callback, borrowing row-major
    /// storage directly and reusing a caller-owned buffer for columnar storage.
    pub(crate) fn visit_values(
        &self,
        scratch: &mut NativeVec<Value>,
        visit: impl FnOnce(&[Value]) -> Result<(), PhysicalExecutionError>,
    ) -> Result<(), PhysicalExecutionError> {
        if let EncodedCells62::RowMajor(rows) = self.cells {
            let row = rows.get(self.offset).and_then(Option::as_deref)
                .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?;
            if row.len() != self.columns {
                return Err(PhysicalExecutionError::ColumnShapeMismatch);
            }
            return visit(row);
        }
        scratch.clear();
        scratch.reserve_exact(self.columns);
        for column in 0..self.columns {
            scratch.push(self.cell(column)?.to_owned());
        }
        visit(scratch.as_slice())
    }

    #[cfg(test)]
    pub(crate) fn materialize(&self) -> Result<kernel_query::Row, PhysicalExecutionError> {
        (0..self.columns)
            .map(|column| self.cell(column).map(BorrowedCell67::to_owned))
            .collect()
    }
}

impl ChunkAuthority62 {
    pub(crate) fn has_external_order1055(&self) -> bool { self.external_order }

    /// Exact raw equality over a live generational slot, without building a
    /// Value row for packed/columnar codecs. Not a Γ equality check.
    pub(crate) fn matches_raw_row1057(&self, id: PhysicalRowId, expected: &[Value]) -> bool {
        if self.slot(id).is_none() || expected.len() != self.shape.len() { return false; }
        let Some(chunk) = self.chunks.get(id.slot / CHUNK_SIZE) else { return false; };
        let offset = id.slot % CHUNK_SIZE;
        if let EncodedCells62::RowMajor(rows) = &chunk.cells {
            return rows.get(offset).and_then(Option::as_deref).is_some_and(|row| row.as_slice() == expected);
        }
        let row = BorrowedRow67 { cells: &chunk.cells, offset, columns: self.shape.len() };
        expected.iter().enumerate().all(|(column, value)| {
            row.cell(column).is_ok_and(|cell| cell.matches_value(value))
        })
    }

    /// Borrow one exact generational row through the existing physical owner.
    pub(crate) fn visit_row_at1053(
        &self, id: PhysicalRowId, scratch: &mut NativeVec<Value>,
        visit: impl FnOnce(&[Value]) -> Result<(), PhysicalExecutionError>,
    ) -> Result<(), PhysicalExecutionError> {
        self.slot(id).ok_or(PhysicalExecutionError::ColumnShapeMismatch)?;
        let chunk = self.chunks.get(id.slot / CHUNK_SIZE)
            .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?;
        BorrowedRow67 { cells: &chunk.cells, offset: id.slot % CHUNK_SIZE, columns: self.shape.len() }
            .visit_values(scratch, visit)
    }

    pub(crate) fn borrowed_cell_at(
        &self,
        id: PhysicalRowId,
        column: usize,
    ) -> Result<BorrowedCell67<'_>, PhysicalExecutionError> {
        self.slot(id).ok_or(PhysicalExecutionError::ColumnShapeMismatch)?;
        let chunk = self.chunks.get(id.slot / CHUNK_SIZE)
            .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?;
        let borrowed = BorrowedRow67 {
            cells: &chunk.cells,
            offset: id.slot % CHUNK_SIZE,
            columns: self.shape.len(),
        };
        borrowed.cell(column)
    }

    // Visit the *authoritative physical FIFO order*, not an externally
    // supplied semantic order. A forged locator permutation between two
    // byte-identical Bag rows must still fail admission. No per-row Vec,
    // text copy, or owned physical row is produced.
    pub(crate) fn visit_physical_fifo_borrowed(
        &self,
        mut consume: impl FnMut(
            PhysicalRowId,
            BorrowedRow67<'_>,
        ) -> Result<(), PhysicalExecutionError>,
    ) -> Result<(), PhysicalExecutionError> {
        if self.external_order {
            return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
        }
        let mut seen = 0usize;
        if self.append_order {
            if self.live != self.allocated || !self.free.is_empty() {
                return Err(PhysicalExecutionError::ColumnShapeMismatch);
            }
            for (chunk_index, chunk) in self.chunks.iter().enumerate() {
                for (offset, slot) in chunk.metadata.iter().enumerate() {
                    if !slot.live || slot.generation != 0 {
                        return Err(PhysicalExecutionError::ColumnShapeMismatch);
                    }
                    consume(
                        PhysicalRowId { slot: chunk_index * CHUNK_SIZE + offset, generation: 0 },
                        BorrowedRow67 { cells: &chunk.cells, offset, columns: self.shape.len() },
                    )?;
                    seen += 1;
                }
            }
        } else {
            let mut next = self.head;
            while let Some(id) = next {
                if seen >= self.live {
                    return Err(PhysicalExecutionError::ColumnShapeMismatch);
                }
                let slot = self.slot(id).ok_or(PhysicalExecutionError::ColumnShapeMismatch)?;
                let chunk = self.chunks.get(id.slot / CHUNK_SIZE)
                    .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?;
                consume(id, BorrowedRow67 {
                    cells: &chunk.cells,
                    offset: id.slot % CHUNK_SIZE,
                    columns: self.shape.len(),
                })?;
                next = slot.next;
                seen += 1;
            }
        }
        if seen != self.live {
            return Err(PhysicalExecutionError::ColumnShapeMismatch);
        }
        Ok(())
    }

}

#[cfg(test)]
pub(crate) mod cont65_link_free {
    use super::*;
    pub(crate) use super::BorrowedCell67;

    // One dispatch per physical column/chunk, not per row/value. This is a
    // borrowed view only; codec and generations remain owned by the root.
    pub(crate) struct BorrowedChunk67<'a> {
        cells: &'a EncodedCells62,
        base_slot: usize,
        len: usize,
        columns: usize,
    }

    impl<'a> BorrowedChunk67<'a> {
        pub(crate) fn len(&self) -> usize {
            self.len
        }
        pub(crate) fn is_empty(&self) -> bool {
            self.len == 0
        }
        pub(crate) fn base_slot(&self) -> usize {
            self.base_slot
        }

        pub(crate) fn i64_column(&self, column: usize) -> Option<&'a [Option<i64>]> {
            if column >= self.columns {
                return None;
            }
            match self.cells {
                EncodedCells62::TypedColumns(columns) => match columns.get(column)? {
                    TypedNativeColumn62::I64(values) if values.len() == self.len => Some(values),
                    _ => None,
                },
                _ => None,
            }
        }

        pub(crate) fn row(&self, offset: usize) -> Option<BorrowedRow67<'a>> {
            (offset < self.len).then_some(BorrowedRow67 {
                cells: self.cells,
                offset,
                columns: self.columns,
            })
        }
    }

    #[derive(Clone, Debug)]
    struct Slot65 {
        generation: u64,
        live: bool,
    }

    #[derive(Clone, Debug)]
    struct Chunk65 {
        codec: ChunkCodec,
        slots: Vec<Slot65>,
        cells: EncodedCells62,
    }

    impl Chunk65 {
        fn empty(codec: ChunkCodec, columns: usize) -> Self {
            Self {
                codec,
                slots: Vec::with_capacity(CHUNK_SIZE),
                cells: EncodedCells62::empty(codec, columns),
            }
        }

        pub(crate) fn reencode(&self, codec: ChunkCodec, columns: usize) -> Self {
            debug_assert_ne!(self.codec as u8, 255);
            let mut out = Self::empty(codec, columns);
            out.slots = self.slots.clone();
            for (index, slot) in self.slots.iter().enumerate() {
                if slot.live {
                    out.cells.push(self.cells.row(index).expect("live row"));
                } else {
                    out.cells.append_deleted();
                }
            }
            out
        }
    }

    #[derive(Clone, Debug)]
    pub(crate) struct LinkFree65 {
        chunks: PersistentPhysicalVec<Arc<Chunk65>>,
        free: PersistentPhysicalVec<usize>,
        allocated: usize,
        live: usize,
        shape: Arc<[PhysicalShape63]>,
        codec: ChunkCodec,
        identity: Arc<()>,
    }

    #[derive(Clone, Debug)]
    pub(crate) struct Admission65 {
        identity: Arc<()>,
        pub(crate) removed: Vec<PhysicalRowId>,
        pub(crate) inserted: Vec<(PhysicalRowId, kernel_query::Row)>,
    }

    impl LinkFree65 {
        pub(crate) fn install(
            shape: &[PhysicalShape63],
            rows: impl IntoIterator<Item = kernel_query::Row>,
            codec: ChunkCodec,
        ) -> Result<Self, PhysicalExecutionError> {
            let mut chunks = Vec::new();
            let mut chunk = Chunk65::empty(codec, shape.len());
            let mut count = 0usize;
            for row in rows {
                if row.len() != shape.len()
                    || !shape.iter().zip(&row).all(|(ty, val)| ty.accepts(val))
                {
                    return Err(PhysicalExecutionError::PhysicalTypeMismatch);
                }
                if chunk.slots.len() == CHUNK_SIZE {
                    chunks.push(Arc::new(chunk));
                    chunk = Chunk65::empty(codec, shape.len());
                }
                chunk.slots.push(Slot65 {
                    generation: 0,
                    live: true,
                });
                chunk.cells.push(row);
                count = count
                    .checked_add(1)
                    .ok_or(PhysicalExecutionError::TransitionEpochExhausted)?;
            }
            if !chunk.slots.is_empty() {
                chunks.push(Arc::new(chunk));
            }
            Ok(Self {
                chunks: PersistentPhysicalVec::from_vec(chunks),
                free: PersistentPhysicalVec::default(),
                allocated: count,
                live: count,
                shape: Arc::from(shape),
                codec,
                identity: Arc::new(()),
            })
        }

        pub(crate) fn cont68_source_stamp(&self) -> Arc<()> {
            Arc::clone(&self.identity)
        }

        pub(crate) fn physical_allocated_count(&self) -> usize {
            self.allocated
        }

        fn slot(&self, id: PhysicalRowId) -> Option<&Slot65> {
            let slot = self
                .chunks
                .get(id.slot / CHUNK_SIZE)?
                .slots
                .get(id.slot % CHUNK_SIZE)?;
            (slot.live && slot.generation == id.generation).then_some(slot)
        }

        pub(crate) fn row(&self, id: PhysicalRowId) -> Option<kernel_query::Row> {
            self.slot(id)?;
            self.chunks
                .get(id.slot / CHUNK_SIZE)?
                .cells
                .row(id.slot % CHUNK_SIZE)
        }

        fn mutable_chunk(&mut self, physical_slot: usize) -> &mut Chunk65 {
            Arc::make_mut(&mut self.chunks[physical_slot / CHUNK_SIZE])
        }

        pub(crate) fn plan(
            &self,
            removed: &[PhysicalRowId],
            rows: &[kernel_query::Row],
        ) -> Result<Admission65, PhysicalExecutionError> {
            let mut unique = BTreeSet::new();
            for id in removed {
                if !unique.insert(*id) || self.slot(*id).is_none() {
                    return Err(RelQueryError::InconsistentIncrementalDelta.into());
                }
                id.generation
                    .checked_add(1)
                    .ok_or(PhysicalExecutionError::HandleGenerationExhausted)?;
            }
            let mut inserted = Vec::with_capacity(rows.len());
            for (i, row) in rows.iter().enumerate() {
                if row.len() != self.shape.len()
                    || !self.shape.iter().zip(row).all(|(ty, val)| ty.accepts(val))
                {
                    return Err(PhysicalExecutionError::PhysicalTypeMismatch);
                }
                let id = if i < removed.len() {
                    let prior = removed[removed.len() - 1 - i];
                    PhysicalRowId {
                        slot: prior.slot,
                        generation: prior.generation + 1,
                    }
                } else if i - removed.len() < self.free.len() {
                    let slot = self.free[self.free.len() - 1 - (i - removed.len())];
                    PhysicalRowId {
                        slot,
                        generation: self.chunks[slot / CHUNK_SIZE].slots[slot % CHUNK_SIZE]
                            .generation,
                    }
                } else {
                    PhysicalRowId {
                        slot: self
                            .allocated
                            .checked_add(i - removed.len() - self.free.len())
                            .ok_or(PhysicalExecutionError::TransitionEpochExhausted)?,
                        generation: 0,
                    }
                };
                inserted.push((id, row.clone()));
            }
            Ok(Admission65 {
                identity: Arc::clone(&self.identity),
                removed: removed.to_vec(),
                inserted,
            })
        }

        pub(crate) fn apply(&self, receipt: &Admission65) -> Result<Self, PhysicalExecutionError> {
            if !Arc::ptr_eq(&self.identity, &receipt.identity) {
                return Err(PhysicalExecutionError::StalePreparedTransition);
            }
            let mut next = self.clone();
            for id in &receipt.removed {
                let generation = next
                    .slot(*id)
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?
                    .generation
                    .checked_add(1)
                    .ok_or(PhysicalExecutionError::HandleGenerationExhausted)?;
                let chunk = next.mutable_chunk(id.slot);
                chunk.slots[id.slot % CHUNK_SIZE] = Slot65 {
                    generation,
                    live: false,
                };
                chunk.cells.replace(id.slot % CHUNK_SIZE, None);
                next.free.push(id.slot);
                next.live -= 1;
            }
            for (expected, row) in &receipt.inserted {
                if let Some(slot) = next.free.pop() {
                    let current_generation =
                        next.chunks[slot / CHUNK_SIZE].slots[slot % CHUNK_SIZE].generation;
                    if *expected
                        != (PhysicalRowId {
                            slot,
                            generation: current_generation,
                        })
                    {
                        return Err(RelQueryError::InconsistentIncrementalDelta.into());
                    }
                    let chunk = next.mutable_chunk(slot);
                    chunk.slots[slot % CHUNK_SIZE].live = true;
                    chunk.cells.replace(slot % CHUNK_SIZE, Some(row.clone()));
                } else {
                    let slot = next.allocated;
                    if *expected
                        != (PhysicalRowId {
                            slot,
                            generation: 0,
                        })
                    {
                        return Err(RelQueryError::InconsistentIncrementalDelta.into());
                    }
                    if slot % CHUNK_SIZE == 0 {
                        next.chunks
                            .push(Arc::new(Chunk65::empty(next.codec, next.shape.len())));
                    }
                    let chunk = next.mutable_chunk(slot);
                    chunk.slots.push(Slot65 {
                        generation: 0,
                        live: true,
                    });
                    chunk.cells.push(row.clone());
                    next.allocated += 1;
                }
                next.live += 1;
            }
            next.identity = Arc::new(());
            Ok(next)
        }

        pub(crate) fn reencode(&self, chunk_index: usize, codec: ChunkCodec) -> Option<Self> {
            let old = self.chunks.get(chunk_index)?;
            let mut next = self.clone();
            next.chunks[chunk_index] = Arc::new(old.reencode(codec, self.shape.len()));
            next.identity = Arc::new(());
            Some(next)
        }

        // A typed vector-span route. A batch contains only references into
        // existing immutable chunks. Callers can consume a whole I64 slice,
        // or fall back to per-row borrowed access for any other physical codec.
        pub(crate) fn visit_dense_chunks_borrowed(
            &self,
            mut consume: impl FnMut(BorrowedChunk67<'_>) -> Result<(), PhysicalExecutionError>,
        ) -> Result<(), PhysicalExecutionError> {
            if self.live != self.allocated || !self.free.is_empty() {
                return Err(PhysicalExecutionError::ColumnShapeMismatch);
            }
            let mut seen = 0usize;
            for (chunk_index, chunk) in self.chunks.iter().enumerate() {
                if chunk
                    .slots
                    .iter()
                    .any(|slot| !slot.live || slot.generation != 0)
                {
                    return Err(PhysicalExecutionError::ColumnShapeMismatch);
                }
                consume(BorrowedChunk67 {
                    cells: &chunk.cells,
                    base_slot: chunk_index * CHUNK_SIZE,
                    len: chunk.slots.len(),
                    columns: self.shape.len(),
                })?;
                seen += chunk.slots.len();
            }
            if seen != self.live {
                return Err(PhysicalExecutionError::ColumnShapeMismatch);
            }
            Ok(())
        }

        // For a general semantic-order certificate, consume its exact physical
        // IDs without creating owned rows. Physical generation validity and
        // relation cardinality are checked; semantic ordering is caller-owned.
        pub(crate) fn visit_ordered_ids_borrowed(
            &self,
            ids: impl IntoIterator<Item = Result<PhysicalRowId, PhysicalExecutionError>>,
            mut consume: impl FnMut(
                PhysicalRowId,
                BorrowedRow67<'_>,
            ) -> Result<(), PhysicalExecutionError>,
        ) -> Result<(), PhysicalExecutionError> {
            let mut visited = 0usize;
            for id in ids {
                let id = id?;
                if visited >= self.live {
                    return Err(PhysicalExecutionError::ColumnShapeMismatch);
                }
                let chunk = self
                    .chunks
                    .get(id.slot / CHUNK_SIZE)
                    .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?;
                let offset = id.slot % CHUNK_SIZE;
                let slot = chunk
                    .slots
                    .get(offset)
                    .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?;
                if !slot.live || slot.generation != id.generation {
                    return Err(PhysicalExecutionError::ColumnShapeMismatch);
                }
                consume(
                    id,
                    BorrowedRow67 {
                        cells: &chunk.cells,
                        offset,
                        columns: self.shape.len(),
                    },
                )?;
                visited += 1;
            }
            if visited != self.live {
                return Err(PhysicalExecutionError::ColumnShapeMismatch);
            }
            Ok(())
        }

        // Consumer only borrows typed values from one immutable root. Every
        // callback receives a stack-only view: no Vec<Value>, String copy or
        // per-row physical-index lookup is required on the dense path.
        pub(crate) fn visit_dense_borrowed(
            &self,
            mut consume: impl FnMut(
                PhysicalRowId,
                BorrowedRow67<'_>,
            ) -> Result<(), PhysicalExecutionError>,
        ) -> Result<(), PhysicalExecutionError> {
            if self.live != self.allocated || !self.free.is_empty() {
                return Err(PhysicalExecutionError::ColumnShapeMismatch);
            }
            let mut visited = 0usize;
            for (chunk_index, chunk) in self.chunks.iter().enumerate() {
                for (offset, slot) in chunk.slots.iter().enumerate() {
                    if !slot.live || slot.generation != 0 {
                        return Err(PhysicalExecutionError::ColumnShapeMismatch);
                    }
                    consume(
                        PhysicalRowId {
                            slot: chunk_index * CHUNK_SIZE + offset,
                            generation: 0,
                        },
                        BorrowedRow67 {
                            cells: &chunk.cells,
                            offset,
                            columns: self.shape.len(),
                        },
                    )?;
                    visited += 1;
                }
            }
            if visited != self.live {
                return Err(PhysicalExecutionError::ColumnShapeMismatch);
            }
            Ok(())
        }

        // Source-ordinal projection is exact for one certified dense source
        // transition. The B1 receipt supplies already sorted removal positions
        // and insertion-order physical IDs; neither order nor a row is copied.
        pub(crate) fn visit_sparse_borrowed(
            &self,
            source_count: usize,
            removed_positions: &[usize],
            appended: &[(PhysicalRowId, kernel_query::Row)],
            mut consume: impl FnMut(
                PhysicalRowId,
                BorrowedRow67<'_>,
            ) -> Result<(), PhysicalExecutionError>,
        ) -> Result<(), PhysicalExecutionError> {
            if removed_positions
                .iter()
                .any(|position| *position >= source_count)
                || removed_positions.windows(2).any(|pair| pair[0] >= pair[1])
                || source_count
                    .checked_sub(removed_positions.len())
                    .and_then(|n| n.checked_add(appended.len()))
                    != Some(self.live)
            {
                return Err(PhysicalExecutionError::ColumnShapeMismatch);
            }
            let mut removed_cursor = 0;
            let mut visited = 0;
            for (chunk_index, chunk) in self.chunks.iter().enumerate() {
                let begin = chunk_index * CHUNK_SIZE;
                if begin >= source_count {
                    break;
                }
                for offset in 0..chunk.slots.len().min(source_count - begin) {
                    let slot_index = begin + offset;
                    if removed_positions.get(removed_cursor) == Some(&slot_index) {
                        removed_cursor += 1;
                        continue;
                    }
                    let slot = &chunk.slots[offset];
                    if !slot.live || slot.generation != 0 {
                        return Err(PhysicalExecutionError::ColumnShapeMismatch);
                    }
                    consume(
                        PhysicalRowId {
                            slot: slot_index,
                            generation: 0,
                        },
                        BorrowedRow67 {
                            cells: &chunk.cells,
                            offset,
                            columns: self.shape.len(),
                        },
                    )?;
                    visited += 1;
                }
            }
            if removed_cursor != removed_positions.len() {
                return Err(PhysicalExecutionError::ColumnShapeMismatch);
            }
            for (id, _) in appended {
                let chunk = self
                    .chunks
                    .get(id.slot / CHUNK_SIZE)
                    .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?;
                let offset = id.slot % CHUNK_SIZE;
                let slot = chunk
                    .slots
                    .get(offset)
                    .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?;
                if !slot.live || slot.generation != id.generation {
                    return Err(PhysicalExecutionError::ColumnShapeMismatch);
                }
                consume(
                    *id,
                    BorrowedRow67 {
                        cells: &chunk.cells,
                        offset,
                        columns: self.shape.len(),
                    },
                )?;
                visited += 1;
            }
            if visited != self.live {
                return Err(PhysicalExecutionError::ColumnShapeMismatch);
            }
            Ok(())
        }

        // The caller's immutable semantic order and its exact location mapping
        // are the order authority. No copy or index is constructed by the
        // physical owner. The trusted certificate obligation is external.
        pub(crate) fn ordered_from_ids(
            &self,
            ids: impl IntoIterator<Item = PhysicalRowId>,
        ) -> Result<Vec<(PhysicalRowId, kernel_query::Row)>, PhysicalExecutionError> {
            self.ordered_from_result_ids(ids.into_iter().map(Ok))
        }

        pub(crate) fn ordered_from_result_ids(
            &self,
            ids: impl IntoIterator<Item = Result<PhysicalRowId, PhysicalExecutionError>>,
        ) -> Result<Vec<(PhysicalRowId, kernel_query::Row)>, PhysicalExecutionError> {
            let mut out = Vec::with_capacity(self.live);
            for id in ids {
                let id = id?;
                if out.len() >= self.live {
                    return Err(PhysicalExecutionError::ColumnShapeMismatch);
                }
                out.push((
                    id,
                    self.row(id)
                        .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?,
                ));
            }
            if out.len() != self.live {
                return Err(PhysicalExecutionError::ColumnShapeMismatch);
            }
            Ok(out)
        }

        // R&D: physical cursor compiles the common typed triplet once per chunk
        // access, preserving the exact generational ID and the supplied order.
        // No persisted selection vector or duplicate row owner is created.
        pub(crate) fn ordered_from_result_ids_compiled(
            &self,
            ids: impl IntoIterator<Item = Result<PhysicalRowId, PhysicalExecutionError>>,
        ) -> Result<Vec<(PhysicalRowId, kernel_query::Row)>, PhysicalExecutionError> {
            let mut out = Vec::with_capacity(self.live);
            for id in ids {
                let id = id?;
                if out.len() >= self.live {
                    return Err(PhysicalExecutionError::ColumnShapeMismatch);
                }
                let chunk = self
                    .chunks
                    .get(id.slot / CHUNK_SIZE)
                    .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?;
                let offset = id.slot % CHUNK_SIZE;
                let slot = chunk
                    .slots
                    .get(offset)
                    .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?;
                if !slot.live || slot.generation != id.generation {
                    return Err(PhysicalExecutionError::ColumnShapeMismatch);
                }
                let row = match &chunk.cells {
                    EncodedCells62::TypedColumns(columns) => match columns.as_slice() {
                        [
                            TypedNativeColumn62::I64(first),
                            TypedNativeColumn62::Bool(second),
                            TypedNativeColumn62::Text(third),
                        ] => {
                            let number = first
                                .get(offset)
                                .and_then(|x| *x)
                                .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?;
                            let flag = second
                                .get(offset)
                                .and_then(|x| *x)
                                .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?;
                            let text = third
                                .get(offset)
                                .and_then(Option::as_ref)
                                .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?;
                            vec![
                                Value::I64(number),
                                Value::Bool(flag),
                                Value::Text(text.to_string().into()),
                            ]
                        }
                        _ => chunk
                            .cells
                            .row(offset)
                            .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?,
                    },
                    _ => chunk
                        .cells
                        .row(offset)
                        .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?,
                };
                out.push((id, row));
            }
            if out.len() != self.live {
                return Err(PhysicalExecutionError::ColumnShapeMismatch);
            }
            Ok(out)
        }

        // A source-certified dense-order capability may bypass semantic/physical
        // zipper traversal only when every live generation-zero slot is present
        // and semantic order has been proved to be this exact slot sequence.
        // The physical root *never* infers semantic order on its own.
        pub(crate) fn dense_rows_for_certified_order(
            &self,
        ) -> Result<Vec<(PhysicalRowId, kernel_query::Row)>, PhysicalExecutionError> {
            if self.live != self.allocated || !self.free.is_empty() {
                return Err(PhysicalExecutionError::ColumnShapeMismatch);
            }
            let mut result = Vec::with_capacity(self.live);
            for (chunk_index, chunk) in self.chunks.iter().enumerate() {
                for (offset, slot) in chunk.slots.iter().enumerate() {
                    if !slot.live || slot.generation != 0 {
                        return Err(PhysicalExecutionError::ColumnShapeMismatch);
                    }
                    let row = match &chunk.cells {
                        EncodedCells62::TypedColumns(columns) => match columns.as_slice() {
                            [
                                TypedNativeColumn62::I64(first),
                                TypedNativeColumn62::Bool(second),
                                TypedNativeColumn62::Text(third),
                            ] => {
                                let number = first
                                    .get(offset)
                                    .and_then(|x| *x)
                                    .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?;
                                let flag = second
                                    .get(offset)
                                    .and_then(|x| *x)
                                    .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?;
                                let text = third
                                    .get(offset)
                                    .and_then(Option::as_ref)
                                    .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?;
                                vec![
                                    Value::I64(number),
                                    Value::Bool(flag),
                                    Value::Text(text.to_string().into()),
                                ]
                            }
                            _ => chunk
                                .cells
                                .row(offset)
                                .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?,
                        },
                        _ => chunk
                            .cells
                            .row(offset)
                            .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?,
                    };
                    result.push((
                        PhysicalRowId {
                            slot: chunk_index * CHUNK_SIZE + offset,
                            generation: slot.generation,
                        },
                        row,
                    ));
                }
            }
            if result.len() != self.live {
                return Err(PhysicalExecutionError::ColumnShapeMismatch);
            }
            Ok(result)
        }

        // A one-step sparse order projection is certified by the source dense
        // order and the exact B1/physical receipt. It requires no order links
        // and only a transition-local O(k) removed-slot scratch vector.
        pub(crate) fn sparse_projected_rows_for_certified_source(
            &self,
            source_count: usize,
            removed_positions: &[usize],
            appended: &[(PhysicalRowId, kernel_query::Row)],
        ) -> Result<Vec<(PhysicalRowId, kernel_query::Row)>, PhysicalExecutionError> {
            if removed_positions
                .iter()
                .any(|position| *position >= source_count)
                || removed_positions.windows(2).any(|pair| pair[0] >= pair[1])
            {
                return Err(PhysicalExecutionError::ColumnShapeMismatch);
            }
            if source_count
                .checked_sub(removed_positions.len())
                .and_then(|count| count.checked_add(appended.len()))
                != Some(self.live)
            {
                return Err(PhysicalExecutionError::ColumnShapeMismatch);
            }
            let mut output = Vec::with_capacity(self.live);
            let mut removal_cursor = 0usize;
            for (chunk_index, chunk) in self.chunks.iter().enumerate() {
                let start = chunk_index * CHUNK_SIZE;
                if start >= source_count {
                    break;
                }
                for offset in 0..chunk.slots.len().min(source_count - start) {
                    let slot_index = start + offset;
                    if removed_positions.get(removal_cursor) == Some(&slot_index) {
                        removal_cursor += 1;
                        continue;
                    }
                    let slot = &chunk.slots[offset];
                    if !slot.live || slot.generation != 0 {
                        return Err(PhysicalExecutionError::ColumnShapeMismatch);
                    }
                    output.push((
                        PhysicalRowId {
                            slot: slot_index,
                            generation: 0,
                        },
                        Self::decode_chunk_cell(chunk, offset)?,
                    ));
                }
            }
            if removal_cursor != removed_positions.len() {
                return Err(PhysicalExecutionError::ColumnShapeMismatch);
            }
            for (id, _) in appended {
                let chunk = self
                    .chunks
                    .get(id.slot / CHUNK_SIZE)
                    .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?;
                let offset = id.slot % CHUNK_SIZE;
                let slot = chunk
                    .slots
                    .get(offset)
                    .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?;
                if !slot.live || slot.generation != id.generation {
                    return Err(PhysicalExecutionError::ColumnShapeMismatch);
                }
                output.push((*id, Self::decode_chunk_cell(chunk, offset)?));
            }
            if output.len() != self.live {
                return Err(PhysicalExecutionError::ColumnShapeMismatch);
            }
            Ok(output)
        }

        #[inline]
        fn decode_chunk_cell(
            chunk: &Chunk65,
            offset: usize,
        ) -> Result<kernel_query::Row, PhysicalExecutionError> {
            if let EncodedCells62::TypedColumns(columns) = &chunk.cells
                && let [
                    TypedNativeColumn62::I64(a),
                    TypedNativeColumn62::Bool(b),
                    TypedNativeColumn62::Text(c),
                ] = columns.as_slice()
            {
                return Ok(vec![
                    Value::I64(
                        a.get(offset)
                            .and_then(|x| *x)
                            .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?,
                    ),
                    Value::Bool(
                        b.get(offset)
                            .and_then(|x| *x)
                            .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?,
                    ),
                    Value::Text(
                        c.get(offset)
                            .and_then(Option::as_ref)
                            .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?
                            .to_string().into(),
                    ),
                ]);
            }
            chunk
                .cells
                .row(offset)
                .ok_or(PhysicalExecutionError::ColumnShapeMismatch)
        }

        fn touched_chunks(&self, next: &Self) -> usize {
            (0..self.chunks.len().min(next.chunks.len()))
                .filter(|&i| !Arc::ptr_eq(&self.chunks[i], &next.chunks[i]))
                .count()
        }
    }

    #[test]
    fn cont67_borrowed_dense_sparse_all_codecs_and_retained_snapshot() {
        let shape = [
            PhysicalShape63::I64,
            PhysicalShape63::Bool,
            PhysicalShape63::Text,
        ];
        for codec in [
            ChunkCodec::RowMajorV1,
            ChunkCodec::ColumnMajorV2,
            ChunkCodec::TypedColumnsV3,
        ] {
            let source_rows = (0..97).map(sample_row62).collect::<Vec<_>>();
            let source = LinkFree65::install(&shape, source_rows.clone(), codec).unwrap();
            let mut dense = Vec::new();
            source
                .visit_dense_borrowed(|id, row| {
                    assert_eq!(row.columns(), shape.len());
                    dense.push((id, row.materialize()?));
                    Ok(())
                })
                .unwrap();
            let expected_dense = (0..97)
                .map(|i| {
                    (
                        PhysicalRowId {
                            slot: i,
                            generation: 0,
                        },
                        source_rows[i].clone(),
                    )
                })
                .collect::<Vec<_>>();
            assert_eq!(dense, expected_dense);
            let old_snapshot = source.clone();
            let removed = PhysicalRowId {
                slot: 1,
                generation: 0,
            };
            let new_row = sample_row62(1001);
            let receipt = source
                .plan(&[removed], std::slice::from_ref(&new_row))
                .unwrap();
            let next_id = receipt.inserted[0].0;
            assert_eq!(
                next_id,
                PhysicalRowId {
                    slot: 1,
                    generation: 1
                }
            );
            let successor = source.apply(&receipt).unwrap();
            let mut sparse = Vec::new();
            successor
                .visit_sparse_borrowed(97, &[1], &receipt.inserted, |id, row| {
                    sparse.push((id, row.materialize()?));
                    Ok(())
                })
                .unwrap();
            let mut expected = expected_dense.clone();
            expected.remove(1);
            expected.push((next_id, new_row));
            assert_eq!(sparse, expected);
            let mut arbitrary = Vec::new();
            successor
                .visit_ordered_ids_borrowed(expected.iter().map(|(id, _)| Ok(*id)), |id, row| {
                    arbitrary.push((id, row.materialize()?));
                    Ok(())
                })
                .unwrap();
            assert_eq!(arbitrary, expected);
            assert!(
                successor
                    .visit_ordered_ids_borrowed(
                        std::iter::repeat(Ok(removed)).take(successor.live),
                        |_, _| Ok(())
                    )
                    .is_err()
            );

            assert!(successor.row(removed).is_none());
            assert!(successor.visit_dense_borrowed(|_, _| Ok(())).is_err());
            assert!(
                successor
                    .visit_sparse_borrowed(97, &[1, 1], &receipt.inserted, |_, _| Ok(()))
                    .is_err()
            );
            assert!(
                successor
                    .visit_sparse_borrowed(97, &[97], &receipt.inserted, |_, _| Ok(()))
                    .is_err()
            );
            let mut retained = Vec::new();
            old_snapshot
                .visit_dense_borrowed(|id, row| {
                    retained.push((id, row.materialize()?));
                    Ok(())
                })
                .unwrap();
            assert_eq!(retained, expected_dense);
            if codec != ChunkCodec::RowMajorV1 {
                let reencoded = successor.reencode(0, ChunkCodec::RowMajorV1).unwrap();
                let mut reencoded_values = Vec::new();
                reencoded
                    .visit_sparse_borrowed(97, &[1], &receipt.inserted, |id, row| {
                        reencoded_values.push((id, row.materialize()?));
                        Ok(())
                    })
                    .unwrap();
                assert_eq!(reencoded_values, expected);
            }
        }
    }

    #[test]
    fn cont67_chunk_span_and_generic_fallback_are_exact() {
        let shape = [
            PhysicalShape63::I64,
            PhysicalShape63::Bool,
            PhysicalShape63::Text,
        ];
        let reference = (0..65).map(sample_row62).collect::<Vec<_>>();
        for codec in [
            ChunkCodec::RowMajorV1,
            ChunkCodec::ColumnMajorV2,
            ChunkCodec::TypedColumnsV3,
        ] {
            let source = LinkFree65::install(&shape, reference.clone(), codec).unwrap();
            let mut recovered = Vec::new();
            source
                .visit_dense_chunks_borrowed(|chunk| {
                    assert!(!chunk.is_empty());
                    if codec == ChunkCodec::TypedColumnsV3 {
                        let values = chunk.i64_column(0).unwrap();
                        assert_eq!(values.len(), chunk.len());
                        assert_eq!(values[0], Some(chunk.base_slot() as i64));
                    } else {
                        assert!(chunk.i64_column(0).is_none());
                    }
                    assert!(chunk.i64_column(1).is_none());
                    for i in 0..chunk.len() {
                        recovered
                            .push((chunk.base_slot() + i, chunk.row(i).unwrap().materialize()?));
                    }
                    assert!(chunk.row(chunk.len()).is_none());
                    Ok(())
                })
                .unwrap();
            assert_eq!(
                recovered,
                reference.iter().cloned().enumerate().collect::<Vec<_>>()
            );
        }
    }

    #[test]
    fn cont67_borrowed_typed_value_covers_scalar_and_general() {
        let shape = [
            PhysicalShape63::I64,
            PhysicalShape63::Bool,
            PhysicalShape63::F64,
            PhysicalShape63::Text,
            PhysicalShape63::Unit,
            PhysicalShape63::Any,
        ];
        let row = vec![
            Value::I64(9),
            Value::Bool(true),
            Value::F64Bits(3f64.to_bits()),
            Value::Text("immutable".into()),
            Value::Unit,
            Value::I64(41),
        ];
        let source =
            LinkFree65::install(&shape, [row.clone()], ChunkCodec::TypedColumnsV3).unwrap();
        source
            .visit_dense_borrowed(|_, borrowed| {
                assert!(matches!(borrowed.cell(0)?, BorrowedCell67::I64(9)));
                assert!(matches!(borrowed.cell(1)?, BorrowedCell67::Bool(true)));
                assert!(
                    matches!(borrowed.cell(2)?, BorrowedCell67::F64Bits(x) if x == 3f64.to_bits())
                );
                assert!(matches!(
                    borrowed.cell(3)?,
                    BorrowedCell67::Text(value) if value.as_str()=="immutable"
                ));
                assert!(matches!(borrowed.cell(4)?, BorrowedCell67::Unit));
                assert_eq!(borrowed.cell(5)?.to_owned(), Value::I64(41));
                assert!(borrowed.cell(6).is_err());
                assert_eq!(borrowed.materialize()?, row);
                Ok(())
            })
            .unwrap();
    }

    #[test]
    #[ignore = "CONT67 diagnostic release full-owned versus borrowed stream"]
    fn cont67_borrowed_owned_matched_scan() {
        for n in [1_000usize, 10_000, 20_000] {
            let shape = [
                PhysicalShape63::I64,
                PhysicalShape63::Bool,
                PhysicalShape63::Text,
            ];
            let source =
                LinkFree65::install(&shape, (0..n).map(sample_row62), ChunkCodec::TypedColumnsV3)
                    .unwrap();
            let ids = (0..n)
                .map(|slot| PhysicalRowId {
                    slot,
                    generation: 0,
                })
                .collect::<Vec<_>>();
            let baseline = || {
                let start = Instant::now();
                let owned = source.ordered_from_ids(ids.iter().copied()).unwrap();
                let sum: i128 = owned
                    .iter()
                    .map(|(_, row)| match &row[0] {
                        Value::I64(x) => i128::from(*x),
                        _ => panic!("shape"),
                    })
                    .sum();
                black_box((sum, owned.len()));
                start.elapsed().as_nanos()
            };
            let borrowed = || {
                let start = Instant::now();
                let mut sum = 0i128;
                let mut count = 0usize;
                source
                    .visit_dense_borrowed(|_, row| {
                        if let BorrowedCell67::I64(value) = row.cell(0)? {
                            sum += i128::from(value);
                            count += 1;
                        } else {
                            return Err(PhysicalExecutionError::ColumnShapeMismatch);
                        }
                        Ok(())
                    })
                    .unwrap();
                assert_eq!(count, n);
                black_box((sum, count));
                start.elapsed().as_nanos()
            };
            let chunk_borrowed = || {
                let start = Instant::now();
                let mut sum = 0i128;
                let mut count = 0usize;
                source
                    .visit_dense_chunks_borrowed(|chunk| {
                        let values = chunk
                            .i64_column(0)
                            .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?;
                        for value in values {
                            sum += i128::from(
                                value.ok_or(PhysicalExecutionError::ColumnShapeMismatch)?,
                            );
                            count += 1;
                        }
                        Ok(())
                    })
                    .unwrap();
                assert_eq!(count, n);
                black_box((sum, count));
                start.elapsed().as_nanos()
            };
            let target_sum = (0..n).map(|x| x as i128).sum::<i128>();
            let mut control = 0i128;
            source
                .visit_dense_borrowed(|_, row| {
                    if let BorrowedCell67::I64(value) = row.cell(0)? {
                        control += i128::from(value);
                    }
                    Ok(())
                })
                .unwrap();
            assert_eq!(control, target_sum);
            for round in 0..44 {
                let (owned_ns, borrowed_ns) = if round % 2 == 0 {
                    (baseline(), borrowed())
                } else {
                    let b = borrowed();
                    let a = baseline();
                    (a, b)
                };
                println!(
                    "CONT67_SCAN|n={n}|round={round}|owned_ns={owned_ns}|borrowed_ns={borrowed_ns}"
                );
                let (row_ns, chunk_ns) = if round % 2 == 0 {
                    (borrowed(), chunk_borrowed())
                } else {
                    let b = chunk_borrowed();
                    let a = borrowed();
                    (a, b)
                };
                println!("CONT67_CHUNK|n={n}|round={round}|row_ns={row_ns}|chunk_ns={chunk_ns}");
            }
        }
    }

    #[test]
    fn cont65_linkfree_exact_orderview_128_generational_transitions() {
        let shape = [
            PhysicalShape63::I64,
            PhysicalShape63::Bool,
            PhysicalShape63::Text,
        ];
        let mut physical = LinkFree65::install(
            &shape,
            (0..97).map(sample_row62),
            ChunkCodec::TypedColumnsV3,
        )
        .unwrap();
        let mut old = InstalledRelation::new(sample62(97));
        let retained = physical.clone();
        let mut external_order = (0..97)
            .map(|slot| PhysicalRowId {
                slot,
                generation: 0,
            })
            .collect::<Vec<_>>();
        let source_order = external_order.clone();
        for step in 0..128 {
            let removal = if step % 5 == 0 {
                Vec::new()
            } else {
                vec![external_order[(step * 37 + 3) % external_order.len()]]
            };
            let addition = sample_row62(2000 + step);
            let plan = physical
                .plan(&removal, std::slice::from_ref(&addition))
                .unwrap();
            let sibling = physical.reencode(0, ChunkCodec::RowMajorV1).unwrap();
            assert!(sibling.apply(&plan).is_err());
            let next = physical.apply(&plan).unwrap();
            assert!(next.apply(&plan).is_err());
            for id in removal {
                old.remove_row(old.position(id).unwrap()).unwrap();
                external_order.retain(|candidate| *candidate != id);
            }
            old.push_row(&addition).unwrap();
            external_order.extend(plan.inserted.iter().map(|(id, _)| *id));
            assert_eq!(
                next.ordered_from_ids(external_order.iter().copied())
                    .unwrap(),
                original_order62(&old)
            );
            let mut borrowed_order = Vec::with_capacity(external_order.len());
            next.visit_ordered_ids_borrowed(external_order.iter().copied().map(Ok), |id, row| {
                borrowed_order.push((id, row.materialize()?));
                Ok(())
            })
            .unwrap();
            assert_eq!(borrowed_order, original_order62(&old));
            assert_eq!(
                next.ordered_from_result_ids_compiled(external_order.iter().copied().map(Ok))
                    .unwrap(),
                original_order62(&old),
            );
            assert_eq!(next.live, external_order.len());
            physical = next;
            if step % 19 == 0 {
                physical = physical
                    .reencode(
                        (step / 19) % physical.chunks.len(),
                        ChunkCodec::ColumnMajorV2,
                    )
                    .unwrap();
            }
        }
        assert_eq!(
            retained.ordered_from_ids(source_order).unwrap(),
            original_order62(&InstalledRelation::new(sample62(97)))
        );
        assert!(physical.dense_rows_for_certified_order().is_err());
        assert_eq!(
            retained.dense_rows_for_certified_order().unwrap(),
            original_order62(&InstalledRelation::new(sample62(97)))
        );
    }

    #[test]
    fn cont65_linkfree_mutates_only_affected_chunk_and_has_no_links() {
        let shape = [
            PhysicalShape63::I64,
            PhysicalShape63::Bool,
            PhysicalShape63::Text,
        ];
        let source = LinkFree65::install(
            &shape,
            (0..20000).map(sample_row62),
            ChunkCodec::TypedColumnsV3,
        )
        .unwrap();
        let removed = PhysicalRowId {
            slot: 7000,
            generation: 0,
        };
        let successor = source
            .apply(&source.plan(&[removed], &[sample_row62(21000)]).unwrap())
            .unwrap();
        assert_eq!(source.touched_chunks(&successor), 1);
        assert_eq!(std::mem::size_of::<Slot65>(), 16);
        assert_eq!(source.row(removed).unwrap(), sample_row62(7000));
        assert!(successor.row(removed).is_none());
        assert_eq!(
            successor
                .row(PhysicalRowId {
                    slot: 7000,
                    generation: 1
                })
                .unwrap(),
            sample_row62(21000)
        );
    }

    #[test]
    #[ignore = "CONT65 R&D native benchmark; ordered read requires external certified semantics"]
    fn cont65_linkfree_native_44_pair_gate() {
        for n in [1000, 10000, 20000] {
            let shape = [
                PhysicalShape63::I64,
                PhysicalShape63::Bool,
                PhysicalShape63::Text,
            ];
            let old = ChunkAuthority62::install_rows(
                &shape,
                (0..n).map(sample_row62),
                ChunkCodec::TypedColumnsV3,
            )
            .unwrap();
            let new =
                LinkFree65::install(&shape, (0..n).map(sample_row62), ChunkCodec::TypedColumnsV3)
                    .unwrap();
            for (label, removed) in [
                ("insert", Vec::new()),
                (
                    "delete_insert",
                    vec![PhysicalRowId {
                        slot: n / 2,
                        generation: 0,
                    }],
                ),
            ] {
                let row = sample_row62(n + 41);
                for k in 0..44 {
                    let run_old = || {
                        let t = Instant::now();
                        black_box(
                            old.apply(old.plan(&removed, std::slice::from_ref(&row)).unwrap())
                                .unwrap(),
                        );
                        t.elapsed().as_nanos()
                    };
                    let run_new = || {
                        let t = Instant::now();
                        let admission = new.plan(&removed, std::slice::from_ref(&row)).unwrap();
                        black_box(new.apply(&admission).unwrap());
                        t.elapsed().as_nanos()
                    };
                    let (a, b) = if k % 2 == 0 {
                        (run_old(), run_new())
                    } else {
                        let b = run_new();
                        let a = run_old();
                        (a, b)
                    };
                    println!(
                        "CONT65_LINKFREE|n={n}|op={label}|pair={k}|links_ns={a}|linkfree_ns={b}"
                    );
                }
            }
        }
    }

    #[test]
    #[ignore = "CONT68 aggregate-only in-memory stream comparison to external SQLite SQL SUM"]
    fn cont68_matched_i64_sum_borrowed_owned_gate() {
        for n in [1_000_usize, 10_000, 20_000] {
            let root = LinkFree65::install(
                &[PhysicalShape63::I64],
                (1..=n).map(|v| vec![Value::I64(i64::try_from(v).unwrap())]),
                ChunkCodec::TypedColumnsV3,
            )
            .unwrap();
            let expected = (n as i128) * (n as i128 + 1) / 2;
            let borrowed = || {
                let start = Instant::now();
                let mut sum = 0_i128;
                root.visit_dense_chunks_borrowed(|chunk| {
                    if let Some(values) = chunk.i64_column(0) {
                        for value in values {
                            sum += i128::from(
                                value.ok_or(PhysicalExecutionError::ColumnShapeMismatch)?,
                            );
                        }
                    } else {
                        for off in 0..chunk.len() {
                            let row = chunk
                                .row(off)
                                .ok_or(PhysicalExecutionError::ColumnShapeMismatch)?;
                            match row.cell(0)? {
                                BorrowedCell67::I64(value) => sum += i128::from(value),
                                BorrowedCell67::General(Value::I64(value)) => {
                                    sum += i128::from(*value)
                                }
                                _ => return Err(PhysicalExecutionError::ColumnShapeMismatch),
                            }
                        }
                    }
                    Ok(())
                })
                .unwrap();
                assert_eq!(sum, expected);
                black_box(sum);
                start.elapsed().as_nanos()
            };
            let owned = || {
                let start = Instant::now();
                let rows = root.dense_rows_for_certified_order().unwrap();
                let sum = rows
                    .iter()
                    .map(|(_, row)| match row.as_slice() {
                        [Value::I64(v)] => i128::from(*v),
                        _ => panic!("shape"),
                    })
                    .sum::<i128>();
                assert_eq!(sum, expected);
                black_box(rows);
                start.elapsed().as_nanos()
            };
            for pair in 0..44 {
                let (owned_ns, borrowed_ns) = if pair % 2 == 0 {
                    (owned(), borrowed())
                } else {
                    let b = borrowed();
                    let a = owned();
                    (a, b)
                };
                println!(
                    "CONT68_SCAN|n={n}|pair={pair}|owned_ns={owned_ns}|borrowed_ns={borrowed_ns}"
                );
            }
        }
    }
}

#[cfg(test)]
mod cont121_direct_checkpoint_tests {
    use super::*;

    fn mixed_rows(n: usize) -> Vec<kernel_query::Row> {
        (0..n).map(|i| vec![Value::I64(i as i64), Value::Text(format!("item-{i}").into())]).collect()
    }


    fn legacy_metadata1083(root: &ChunkAuthority62) -> Result<Vec<u8>, PhysicalExecutionError> {
        let invalid = || PhysicalExecutionError::UnsupportedPhysicalPlan;
        let mut bytes = b"CFMD/ROOT-META/120".to_vec();
        let encode_usize = |value: usize, output: &mut Vec<u8>| {
            let narrowed = u64::try_from(value).map_err(|_| invalid())?;
            output.extend_from_slice(&narrowed.to_le_bytes());
            Ok::<(), PhysicalExecutionError>(())
        };
        for value in [
            root.column_count,
            root.shape.len(),
            root.allocated,
            root.live,
            root.chunks.len(),
            root.free.len(),
        ] {
            encode_usize(value, &mut bytes)?;
        }
        bytes.push(u8::from(root.append_order));
        bytes.push(u8::from(root.external_order));
        bytes.push(match root.default_codec {
            ChunkCodec::RowMajorV1 => 1,
            ChunkCodec::ColumnMajorV2 => 2,
            ChunkCodec::TypedColumnsV3 => 3,
        });
        for shape in root.shape.iter() {
            let (tag, id) = match shape {
                PhysicalShape63::Any => (0, None),
                PhysicalShape63::Unit => (1, None),
                PhysicalShape63::Bool => (2, None),
                PhysicalShape63::I64 => (3, None),
                PhysicalShape63::F64 => (4, None),
                PhysicalShape63::Text => (5, None),
                PhysicalShape63::LiveEntity(id) => (6, Some(id.raw())),
                PhysicalShape63::HistoricalEntity(id) => (7, Some(id.raw())),
            };
            bytes.push(tag);
            if let Some(id) = id {
                bytes.extend_from_slice(&id.to_le_bytes());
            }
        }
        for position in [root.head, root.tail] {
            bytes.push(u8::from(position.is_some()));
            if let Some(position) = position {
                encode_usize(position.slot, &mut bytes)?;
                bytes.extend_from_slice(&position.generation.to_le_bytes());
            }
        }
        Ok(bytes)
    }

    fn legacy_free1083(
        root: &ChunkAuthority62,
        page_index: usize,
    ) -> Result<Option<Vec<u8>>, PhysicalExecutionError> {
        let start = page_index.checked_mul(32)
            .ok_or(PhysicalExecutionError::UnsupportedPhysicalPlan)?;
        if start >= root.free.len() {
            return Ok(None);
        }
        let mut bytes = b"CFMD/FREE-PAGE/120".to_vec();
        bytes.extend_from_slice(&u64::try_from(page_index)
            .map_err(|_| PhysicalExecutionError::UnsupportedPhysicalPlan)?.to_le_bytes());
        let count = (root.free.len() - start).min(32);
        bytes.extend_from_slice(&u64::try_from(count)
            .map_err(|_| PhysicalExecutionError::UnsupportedPhysicalPlan)?.to_le_bytes());
        for &slot in root.free.iter_from(start).take(count) {
            bytes.extend_from_slice(&u64::try_from(slot)
                .map_err(|_| PhysicalExecutionError::UnsupportedPhysicalPlan)?.to_le_bytes());
        }
        Ok(Some(bytes))
    }

    #[test]
    fn cont1083_root_metadata_and_dirty_frontier_exact() {
        let source = ChunkAuthority62::install_rows(
            &[PhysicalShape63::I64, PhysicalShape63::Text], mixed_rows(512), ChunkCodec::TypedColumnsV3,
        ).unwrap();
        let check = |next: &ChunkAuthority62| {
            let before = legacy_metadata1083(&source).unwrap();
            let after = legacy_metadata1083(next).unwrap();
            assert_eq!(source.root_metadata_eq1083(next), before == after);
            assert_eq!(next.root_metadata_bytes120().unwrap(), after);
            for page in 0..20 { assert_eq!(next.free_page_bytes120(page).unwrap(), legacy_free1083(next, page).unwrap()); }
        };
        check(&source.clone());
        let mut varied = source.clone(); varied.column_count += 1; check(&varied);
        let mut varied = source.clone(); varied.allocated += 1; check(&varied);
        let mut varied = source.clone(); varied.live -= 1; check(&varied);
        let mut varied = source.clone(); varied.append_order = !varied.append_order; check(&varied);
        let mut varied = source.clone(); varied.external_order = !varied.external_order; check(&varied);
        let mut varied = source.clone(); varied.default_codec = ChunkCodec::RowMajorV1; check(&varied);
        let mut varied = source.clone(); varied.shape = Arc::from([PhysicalShape63::Bool, PhysicalShape63::Text]); check(&varied);
        let mut varied = source.clone(); varied.shape = Arc::from(source.shape.to_vec()); check(&varied);
        let mut varied = source.clone(); varied.head = None; check(&varied);
        let mut varied = source.clone(); varied.tail = None; check(&varied);
        for remove_count in [0, 1, 7, 8, 9, 33, 65, 256] {
            let removed: Vec<_> = (0..remove_count).map(|i| PhysicalRowId { slot: i * 2, generation: 0 }).collect();
            let added = mixed_rows(remove_count / 2 + 1);
            let next = source.apply(source.plan(&removed, &added).unwrap()).unwrap();
            check(&next);
            assert!(next.verify_full_page_directory121().unwrap());
            assert!(source.verify_full_page_directory121().unwrap());
        }
        for count in [0, 1, 7, 8, 9, 32, 64] {
            let mut frontier = PhysicalDirectoryEdits1083::with_capacity(count);
            let mut expected = Vec::new();
            for i in (0..count).rev() { let index = (i / 2) as u64; let entry = (2, index, Some([index as u8;32])); frontier.push(entry); expected.push(entry); }
            expected.sort_unstable_by_key(|edit| (edit.0, edit.1)); expected.dedup_by_key(|edit| (edit.0,edit.1));
            assert_eq!(frontier.sorted_unique(), expected);
        }
    }

    #[test]
    fn rnd122_real_physical_owner_persists_only_changed_directory_paths() {
        use super::super::physical_page_directory121::persisted_page_digest122;
        let source = ChunkAuthority62::install_rows(
            &[PhysicalShape63::I64, PhysicalShape63::Text],
            mixed_rows(8192), ChunkCodec::TypedColumnsV3,
        ).unwrap();
        let mut directory_bytes = Vec::new();
        let source_anchor = source.persist_page_directory122(None, &mut directory_bytes).unwrap();
        let source_size = directory_bytes.len();
        assert_eq!(source_anchor.digest, source.page_root_digest121());
        let removed = PhysicalRowId { slot: 7, generation: 0 };
        let successor = source.apply(source.plan(
            &[removed], &[vec![Value::I64(9999), Value::Text("reuse".into())]],
        ).unwrap()).unwrap();
        assert!(successor.row(removed).is_none());
        assert!(successor.row(PhysicalRowId { slot: 7, generation: 1 }).is_some());
        let target = successor.persist_page_directory122(
            Some((&source, source_anchor)), &mut directory_bytes,
        ).unwrap();
        let append = directory_bytes.len() - source_size;
        assert!(append < source_size / 4, "append {append} vs full {source_size}");
        assert_eq!(target.digest, successor.page_root_digest121());
        for index in [0, 1, 10, 31] {
            let actual = persisted_page_digest122(&directory_bytes, target, 2, index).unwrap();
            let page = successor.chunk_page_bytes119(usize::try_from(index).unwrap()).unwrap().unwrap();
            assert_eq!(actual, Some(sha2::Sha256::digest(page).into()));
        }
        assert_ne!(
            persisted_page_digest122(&directory_bytes, target, 2, 0).unwrap(),
            persisted_page_digest122(&directory_bytes, source_anchor, 2, 0).unwrap(),
        );
        assert_eq!(
            persisted_page_digest122(&directory_bytes, target, 2, 31).unwrap(),
            persisted_page_digest122(&directory_bytes, source_anchor, 2, 31).unwrap(),
        );
    }

    #[test]
    fn rnd124_red_missing_authoritative_page_payload_root_api() {
        use super::super::physical_page_directory121::read_authenticated_physical_page124;
        let source = ChunkAuthority62::install_rows(
            &[PhysicalShape63::I64], vec![vec![Value::I64(17)]], ChunkCodec::TypedColumnsV3,
        ).unwrap();
        let mut disk = std::io::Cursor::new(Vec::new());
        let head = source.persist_authenticated_physical_pages124(None, &mut disk).unwrap();
        assert_eq!(head.directory.digest, source.page_root_digest121());
        assert_eq!(
            read_authenticated_physical_page124(&mut disk, head, 2, 0).unwrap(),
            source.chunk_page_bytes119(0).unwrap(),
        );
        assert_eq!(
            read_authenticated_physical_page124(&mut disk, head, 0, 0).unwrap(),
            Some(source.root_metadata_bytes120().unwrap()),
        );
    }

    #[test]
    fn rnd124_real_physical_owner_persists_page_payloads_once_per_cow_frontier() {
        use super::super::physical_page_directory121::read_authenticated_physical_page124;
        let source = ChunkAuthority62::install_rows(
            &[PhysicalShape63::I64, PhysicalShape63::Text],
            mixed_rows(8192), ChunkCodec::TypedColumnsV3,
        ).unwrap();
        let mut file = std::io::Cursor::new(Vec::new());
        let old = source.persist_authenticated_physical_pages124(None, &mut file).unwrap();
        let full_len = file.get_ref().len();
        let removed = PhysicalRowId { slot: 7, generation: 0 };
        let successor = source.apply(source.plan(
            &[removed], &[vec![Value::I64(9999), Value::Text("new".into())]],
        ).unwrap()).unwrap();
        assert!(successor.row(removed).is_none());
        assert!(successor.row(PhysicalRowId { slot: 7, generation: 1 }).is_some());
        let latest = successor.persist_authenticated_physical_pages124(
            Some((&source, old)), &mut file,
        ).unwrap();
        assert!(file.get_ref().len() - full_len < full_len / 8);
        for page in [0, 1, 10, 31, 64, 255] {
            assert_eq!(
                read_authenticated_physical_page124(&mut file, latest, 2, page).unwrap(),
                successor.chunk_page_bytes119(page as usize).unwrap(),
            );
        }
        assert_eq!(
            read_authenticated_physical_page124(&mut file, old, 2, 0).unwrap(),
            source.chunk_page_bytes119(0).unwrap(),
        );
        assert_eq!(
            read_authenticated_physical_page124(&mut file, latest, 0, 0).unwrap(),
            Some(successor.root_metadata_bytes120().unwrap()),
        );
    }

    #[test]
    fn rnd123_real_physical_owner_streams_and_reopens_cow_merkle_paths() {
        use super::super::physical_page_directory121::persisted_page_digest_from_reader122;
        let source = ChunkAuthority62::install_rows(
            &[PhysicalShape63::I64, PhysicalShape63::Text],
            mixed_rows(8192), ChunkCodec::TypedColumnsV3,
        ).unwrap();
        let mut disk = std::io::Cursor::new(Vec::new());
        let old = source.persist_page_directory_to_stream123(None, &mut disk).unwrap();
        let before = disk.get_ref().len();
        let removed = PhysicalRowId { slot: 7, generation: 0 };
        let next = source.apply(source.plan(
            &[removed], &[vec![Value::I64(9000), Value::Text("new".into())]],
        ).unwrap()).unwrap();
        let head = next.persist_page_directory_to_stream123(Some((&source, old)), &mut disk).unwrap();
        assert!(disk.get_ref().len() - before < before / 4);
        assert_eq!(head.digest, next.page_root_digest121());
        assert!(next.verify_full_page_directory121().unwrap());
        let mut reopened = std::io::Cursor::new(disk.into_inner());
        for index in [0, 1, 10, 31, 128, 255] {
            let leaf = persisted_page_digest_from_reader122(&mut reopened, head, 2, index).unwrap();
            let actual = next.chunk_page_bytes119(usize::try_from(index).unwrap()).unwrap().unwrap();
            assert_eq!(leaf, Some(sha2::Sha256::digest(actual).into()));
        }
        assert_ne!(persisted_page_digest_from_reader122(&mut reopened, old, 2, 0).unwrap(),
                   persisted_page_digest_from_reader122(&mut reopened, head, 2, 0).unwrap());
        assert_eq!(persisted_page_digest_from_reader122(&mut reopened, old, 2, 31).unwrap(),
                   persisted_page_digest_from_reader122(&mut reopened, head, 2, 31).unwrap());
    }

    #[test]
    fn rnd86_incremental_checkpoint_descriptor_tracks_transition() {
        let mut root = ChunkAuthority62::install_rows(
            &[PhysicalShape63::I64, PhysicalShape63::Text],
            (0..4096).map(|i| vec![Value::I64(i), Value::Text(format!("ключ-{i}").into())]),
            ChunkCodec::TypedColumnsV3,
        ).unwrap();
        let assert_exact = |root: &ChunkAuthority62| {
            let actual = root.checkpoint_image121().encode_bytes177().unwrap().len();
            assert_eq!(root.checkpoint_encoded_len177().unwrap(), actual);
        };
        assert_exact(&root);
        root = root.apply(root.plan(&[], &[
            vec![Value::I64(7_777), Value::Text("new-chunk-boundary".into())],
        ]).unwrap()).unwrap();
        assert_exact(&root);
        for n in 0..80 {
            let ids = root.ordered().unwrap();
            let deleted = ids[(n * 43) % ids.len()].0;
            root = root.apply(root.plan(
                &[deleted],
                &[vec![Value::I64(8_000 + n as i64), Value::Text("изменение🚀".repeat((n % 7 + 1) as usize).into())]],
            ).unwrap()).unwrap();
            assert_exact(&root);
        }
        for codec in [ChunkCodec::RowMajorV1, ChunkCodec::ColumnMajorV2, ChunkCodec::TypedColumnsV3] {
            root = root.reencode_chunk(10, codec).unwrap();
            assert_exact(&root);
        }
        let ids = root.ordered().unwrap();
        root = root.apply(root.plan(&ids.iter().take(42).map(|entry| entry.0).collect::<Vec<_>>(), &[]).unwrap()).unwrap();
        assert_exact(&root);
        root = root.apply(root.plan(&[], &(0..41).map(|i| vec![Value::I64(i), Value::Text("reused".into())]).collect::<Vec<_>>()).unwrap()).unwrap();
        assert_exact(&root);
    }

    #[test]
    fn rnd88_dirty_chunk_marks_are_exact_and_order_independent() {
        let source = ChunkAuthority62::install_rows(
            &[PhysicalShape63::I64],
            (0..160).map(|i| vec![Value::I64(i)]),
            ChunkCodec::TypedColumnsV3,
        ).unwrap();
        for order in [vec![7, 141, 38, 141, 7, 96], vec![96, 7, 141, 38, 7, 141]] {
            let mut candidate = source.clone();
            for &slot in &order {
                let chunk = candidate.chunk_mut(slot);
                assert!(chunk.metadata.get(slot % CHUNK_SIZE).unwrap().live);
            }
            let mut marked = candidate.dirty_checkpoint_chunks177.clone();
            marked.sort_unstable();
            assert_eq!(marked, vec![0, 1, 3, 4]);
            assert_eq!(candidate.dirty_checkpoint_chunks177.len(), 4);
            for (i, chunk) in candidate.chunks.iter().enumerate() {
                assert_eq!(chunk.checkpoint_dirty188, marked.contains(&i));
            }
            candidate.publish_checkpoint_delta177(
                source.checkpoint_header_len177().unwrap(), source.chunks.len(),
            ).unwrap();
            assert!(candidate.dirty_checkpoint_chunks177.is_empty());
            assert!(candidate.chunks.iter().all(|chunk| !chunk.checkpoint_dirty188));
            assert_eq!(candidate.checkpoint_encoded_len177().unwrap(),
                candidate.checkpoint_image121().encode_bytes177().unwrap().len());
        }
        assert!(source.chunks.iter().all(|chunk| !chunk.checkpoint_dirty188));
    }

    #[test]
    fn rnd85_borrowed_checkpoint_len_matches_exact_codec() {
        let cases = [0_usize, 1, 7, 31, 32, 33, 71, 200];
        for n in cases {
            let rows = (0..n).map(|i| {
                vec![
                    Value::I64(i as i64),
                    Value::Text(format!("UTF-8/кот/{i}").into()),
                    Value::Option(Some(kernel_model::PayloadBox::new(Value::Seq(vec![
                        Value::Bool(i % 2 == 0), Value::I64(-(i as i64)),
                    ].into())))),
                    Value::Bag { equivalence: SemanticId::new(300),
                        entries: vec![(Value::I64(i as i64), 2)].into() },
                ]
            }).collect::<Vec<_>>();
            let root = ChunkAuthority62::install_rows(
                &[PhysicalShape63::Any; 4], rows,
                ChunkCodec::TypedColumnsV3,
            ).unwrap();
            let variants = [
                root.clone(),
                if n > 0 { root.reencode_chunk(0, ChunkCodec::RowMajorV1).unwrap() } else { root.clone() },
                if n > 0 { root.reencode_chunk(0, ChunkCodec::ColumnMajorV2).unwrap() } else { root.clone() },
            ];
            for candidate in variants {
                let actual = candidate.checkpoint_image121().encode_bytes177().unwrap().len();
                assert_eq!(candidate.checkpoint_encoded_len177().unwrap(), actual, "n={n}");
                if n > 1 {
                    let removed = candidate.ordered().unwrap()[0].0;
                    let advanced = candidate.apply(candidate.plan(&[removed], &[]).unwrap()).unwrap();
                    assert_eq!(advanced.checkpoint_encoded_len177().unwrap(),
                        advanced.checkpoint_image121().encode_bytes177().unwrap().len());
                }
            }
        }
        let sparse = ChunkAuthority62::install_rows_external_order(
            &[PhysicalShape63::Text],
            (0..33).map(|i| vec![Value::Text(format!("ключ-{i}").into())]),
            ChunkCodec::TypedColumnsV3,
        ).unwrap();
        assert_eq!(sparse.checkpoint_encoded_len177().unwrap(),
            sparse.checkpoint_image121().encode_bytes177().unwrap().len());
    }

    #[test]
    fn checkpoint_preserves_exact_ids_generations_fifo_codecs_and_snapshots() {
        let first = ChunkAuthority62::install_rows(
            &[PhysicalShape63::I64, PhysicalShape63::Text], mixed_rows(70),
            ChunkCodec::TypedColumnsV3,
        ).unwrap();
        let original = first.ordered().unwrap();
        let removed = [original[1].0, original[32].0, original[65].0];
        let delta = first.plan(&removed, &[
            vec![Value::I64(900), Value::Text("x".into())],
            vec![Value::I64(901), Value::Text("y".into())],
            vec![Value::I64(902), Value::Text("z".into())],
        ]).unwrap();
        let mutated = first.apply(delta).unwrap()
            .reencode_chunk(0, ChunkCodec::RowMajorV1).unwrap()
            .reencode_chunk(1, ChunkCodec::ColumnMajorV2).unwrap();
        let image = mutated.checkpoint_image121();
        assert_eq!(image.chunks[0].codec, ChunkCodec::RowMajorV1);
        assert_eq!(image.chunks[1].codec, ChunkCodec::ColumnMajorV2);
        let restored = ChunkAuthority62::recover_checkpoint121(image).unwrap();
        assert_eq!(mutated.ordered().unwrap(), restored.ordered().unwrap());
        assert_eq!(restored.live_count_for_snapshot(), 70);
        for id in removed {
            assert!(restored.row(id).is_none(), "stale generation {id:?}");
            assert!(first.row(id).is_some(), "retained snapshot {id:?}");
        }
        for (id, row) in restored.ordered().unwrap() {
            assert_eq!(restored.row(id), Some(row));
        }
        let admission = mutated.plan(&[], &mixed_rows(1)).unwrap();
        assert!(matches!(restored.apply(admission), Err(PhysicalExecutionError::StalePreparedTransition)));
        let next = restored.apply(restored.plan(&[], &mixed_rows(1)).unwrap()).unwrap();
        assert_eq!(next.live_count_for_snapshot(), 71);
        assert_eq!(restored.live_count_for_snapshot(), 70);
    }

    #[test]
    fn cont177_exact_byte_image_reconstructs_mixed_chunk_codecs_and_fifo() {
        use sha2::{Digest, Sha256};
        let source = ChunkAuthority62::install_rows(
            &[PhysicalShape63::I64, PhysicalShape63::Text], mixed_rows(72),
            ChunkCodec::TypedColumnsV3,
        ).unwrap();
        let removed = [
            PhysicalRowId { slot: 2, generation: 0 },
            PhysicalRowId { slot: 34, generation: 0 },
        ];
        let root = source.apply(source.plan(&removed, &[
            vec![Value::I64(201), Value::Text("retired-2".into())],
            vec![Value::I64(202), Value::Text("retired-34".into())],
        ]).unwrap()).unwrap()
            .reencode_chunk(0, ChunkCodec::RowMajorV1).unwrap()
            .reencode_chunk(1, ChunkCodec::ColumnMajorV2).unwrap();
        let bytes = root.checkpoint_image121().encode_bytes177().unwrap();
        let bytes2 = root.checkpoint_image121().encode_bytes177().unwrap();
        assert_eq!(bytes, bytes2);
        let restored = ChunkAuthority62::recover_checkpoint121(
            DirectPhysicalCheckpoint121::decode_bytes177(&bytes).unwrap(),
        ).unwrap();
        assert_eq!(root.ordered().unwrap(), restored.ordered().unwrap());
        assert_eq!(root.checkpoint_image121().free, restored.checkpoint_image121().free);
        for id in removed {
            assert!(restored.row(id).is_none());
        }
        let mut inconsistent = root.checkpoint_image121();
        inconsistent.chunks[0].slots[0].next = Some(PhysicalRowId {slot: 0, generation: 0});
        let bytes = inconsistent.encode_bytes177().unwrap();
        assert!(DirectPhysicalCheckpoint121::decode_bytes177(&bytes).is_err(),
            "valid digest must not override broken physical FIFO");
        let mut corrupted = root.checkpoint_image121().encode_bytes177().unwrap();
        corrupted[60] ^= 1;
        assert!(DirectPhysicalCheckpoint121::decode_bytes177(&corrupted).is_err());
        let mut forged_length = root.checkpoint_image121().encode_bytes177().unwrap();
        forged_length[12..20].copy_from_slice(&u64::MAX.to_le_bytes());
        assert!(DirectPhysicalCheckpoint121::decode_bytes177(&forged_length).is_err());
        let mut trailing = root.checkpoint_image121().encode_bytes177().unwrap();
        trailing.push(0);
        assert!(DirectPhysicalCheckpoint121::decode_bytes177(&trailing).is_err());
        let mut invalid_shape = root.checkpoint_image121();
        invalid_shape.shape[0] = PhysicalShape63::Bool;
        let malicious = invalid_shape.encode_bytes177().unwrap();
        assert!(DirectPhysicalCheckpoint121::decode_bytes177(&malicious).is_err());
        let framed = root.encode_checkpoint_frames1032().unwrap();
        let mut payload = framed.to_vec().unwrap();
        payload[52] = 255;
        payload[20..52].copy_from_slice(&source.page_root_digest121());
        assert!(DirectPhysicalCheckpoint121::decode_bytes177(&payload).is_err());
    }

    #[test]
    fn checkpoint_rejects_invalid_free_lists_rows_links_and_counts() {
        let root = ChunkAuthority62::install_rows(&[PhysicalShape63::I64],
            (0..35).map(|i| vec![Value::I64(i)]), ChunkCodec::TypedColumnsV3).unwrap();
        let removed = root.plan(&[PhysicalRowId { slot: 12, generation: 0 }], &[]).unwrap();
        let root = root.apply(removed).unwrap();
        let image = root.checkpoint_image121();
        let mut duplicate = image.clone();
        duplicate.free.push(12);
        duplicate.free.push(12);
        duplicate.allocated += 2;
        assert!(ChunkAuthority62::recover_checkpoint121(duplicate).is_err());
        let mut wrong_type = image.clone();
        wrong_type.chunks[0].slots[0].row = Some(vec![Value::Text("bad".into())]);
        assert!(ChunkAuthority62::recover_checkpoint121(wrong_type).is_err());
        let mut wrong_count = image.clone();
        wrong_count.live += 1;
        assert!(ChunkAuthority62::recover_checkpoint121(wrong_count).is_err());
        let mut broken_link = image.clone();
        broken_link.chunks[0].slots[0].next = Some(PhysicalRowId {slot: 0, generation: 0});
        assert!(ChunkAuthority62::recover_checkpoint121(broken_link).is_err());
        let mut wrong_generation = image.clone();
        wrong_generation.chunks[0].slots[1].generation = 9;
        assert!(ChunkAuthority62::recover_checkpoint121(wrong_generation).is_err());
        let mut phantom = image.clone();
        phantom.chunks[0].slots[12].row = Some(vec![Value::I64(12)]);
        assert!(ChunkAuthority62::recover_checkpoint121(phantom).is_err());
    }

    #[test]
    fn external_order_checkpoint_preserves_reused_id_and_mixed_codecs() {
        let root = ChunkAuthority62::install_rows_external_order(
            &[PhysicalShape63::I64], (0..67).map(|i| vec![Value::I64(i)]),
            ChunkCodec::TypedColumnsV3,
        ).unwrap();
        let prior = PhysicalRowId { slot: 12, generation: 0 };
        let root = root.apply(root.plan(&[prior], &[vec![Value::I64(123)]]).unwrap()).unwrap();
        let replaced = PhysicalRowId { slot: 12, generation: 1 };
        let root = root.reencode_chunk(0, ChunkCodec::RowMajorV1).unwrap();
        let restored = ChunkAuthority62::recover_checkpoint121(root.checkpoint_image121()).unwrap();
        assert_eq!(restored.row(prior), None);
        assert_eq!(restored.row(replaced), Some(vec![Value::I64(123)]));
        assert_eq!(restored.i64_at(replaced, 0), Some(123));
        assert_eq!(restored.live_count_for_snapshot(), 67);
        assert!(restored.ordered().is_err(), "external order must not be guessed");
    }
}
// CONT160: directly install the exclusive source owner with exact sparse slots,
// free frontier and logical links. No materialized checkpoint roster is issued.
impl ChunkAuthority62 {
    pub(crate) fn from_installed_relation160(installed: &InstalledRelation) -> Result<Self, PhysicalExecutionError> {
        let invalid = || PhysicalExecutionError::ColumnShapeMismatch;
        let allocated = installed.slots.len();
        let live = installed.row_ids.len();
        let width = crate::native_relation::native_column_count(&installed.data);
        if live > allocated || installed.free_slots.len() != allocated-live { return Err(invalid()); }
        let mut marks = NativeVec::with_capacity_in(allocated, NativeAllocation);
        marks.resize(allocated, false);
        for &slot in &installed.free_slots {
            if slot >= allocated || std::mem::replace(&mut marks[slot], true) { return Err(invalid()); }
        }
        let mut chunks = NativeVec::with_capacity_in(allocated.div_ceil(CHUNK_SIZE), NativeAllocation);
        for start in (0..allocated).step_by(CHUNK_SIZE) {
            let mut native = PhysicalChunk62::empty(ChunkCodec::TypedColumnsV3, width, false);
            for index in start..allocated.min(start + CHUNK_SIZE) {
                let slot = installed.slots.get(index).ok_or_else(invalid)?;
                let occupied = slot.position.is_some();
                if marks[index] == occupied { return Err(invalid()); }
                native.metadata.push(Slot62 { generation: slot.generation, live: occupied,
                    previous: slot.previous, next: slot.next });
                if let Some(position) = slot.position {
                    let id = PhysicalRowId { slot: index, generation: slot.generation };
                    if installed.row_ids.get(position).copied() != Some(id) { return Err(invalid()); }
                    let row = crate::native_relation::materialize_native_row(&installed.data, position)?;
                    if row.len() != width { return Err(invalid()); }
                    native.cells.push(row);
                } else { native.cells.append_deleted(); }
            }
            chunks.push(Arc::new(native));
        }
        Self::validate_recovered_order1073(&chunks, &mut marks, false, false, allocated, live,
            installed.logical_head, installed.logical_tail)?;
        let mut root = Self {
            chunks: chunks.into_iter().collect(), free: installed.free_slots.iter().copied().collect(),
            allocated, live, append_order: false, external_order: false, column_count: width,
            shape: Arc::from(vec![PhysicalShape63::Any; width]), default_codec: ChunkCodec::TypedColumnsV3,
            head: installed.logical_head, tail: installed.logical_tail, identity: Arc::new(PhysicalRootIdentity1565::default()),
            checkpoint_len177: 0, dirty_checkpoint_chunks177: NativeVec::new_in(NativeAllocation),
            committed_chunk_frontier119: NativeVec::new_in(NativeAllocation), page_directory121: PhysicalPageDirectory121::default(),
        };
        root.rebuild_checkpoint_len177()?;
        Ok(root)
    }
}

include!("direct_physical_checkpoint_codec177.rs");

#[test]
fn cont1459_borrowed_chunk_install_matches_owned_wire_and_keeps_source_rows(){
    let shape=[PhysicalShape63::Any;4];
    let long=kernel_model::PayloadText::from("π".repeat(7800));
    let rows=(0..97).map(|i|vec![
        Value::I64(i),Value::Text(long.clone()),Value::Bool(i%2==0),
        if i%7==0{Value::Unit}else{Value::Seq(vec![Value::I64(i)].into())},
    ]).collect::<Vec<_>>();
    let ptrs=rows.iter().map(|r|r.as_ptr()).collect::<Vec<_>>();
    for codec in [ChunkCodec::RowMajorV1,ChunkCodec::ColumnMajorV2,ChunkCodec::TypedColumnsV3]{
        let owned=ChunkAuthority62::install_rows(&shape,rows.clone(),codec).unwrap();
        let borrowed=ChunkAuthority62::install_borrowed_rows1457(&shape,rows.iter(),codec).unwrap();
        let physical=borrowed.encode_checkpoint_frames1032().unwrap();
        assert_eq!(physical,owned.encode_checkpoint_frames1032().unwrap());
        assert_eq!(borrowed.ordered().unwrap(),owned.ordered().unwrap());
        assert!(rows.iter().zip(&ptrs).all(|(r,p)|r.as_ptr()==*p));
        assert!(ChunkAuthority62::install_borrowed_rows1457(&shape[..3],rows.iter(),codec).is_err());
        assert!(ChunkAuthority62::recover_native_image1032(&physical).is_ok());
        println!("CONT1459_BORROWED_CHUNK codec={codec:?} rows={} owned_wires_identical=true no_input_move=true invalid_width_refused=true PASS",rows.len());
    }
}

#[test]
fn cont1507_bootstrap_physical_directory_one_short_and_exact_original_wire(){
    use kernel_query::{OccurrenceWork1105,RelQueryError};
    let shape=[PhysicalShape63::Any;3];
    let long=kernel_model::PayloadText::from("π".repeat(7800));
    let input=(0..97).map(|i|vec![Value::I64(i),Value::Text(long.clone()),
        Value::Seq(vec![Value::I64(i%7)].into())]).collect::<Vec<_>>();
    for codec in [ChunkCodec::RowMajorV1,ChunkCodec::ColumnMajorV2,ChunkCodec::TypedColumnsV3]{
        let reference=ChunkAuthority62::install_rows(&shape,input.clone(),codec).unwrap();
        let pages=1+input.len().div_ceil(CHUNK_SIZE);
        let roster=std::alloc::Layout::array::<(u8,u64,[u8;32])>(pages).unwrap().size();
        let node_upper=PhysicalPageDirectory121::sorted_bulk_layout_upper1396(pages).unwrap();
        let fixed=reference.root_metadata_size1396().unwrap()
            .max(PhysicalChunk62::checkpoint_digest_prefix_capacity1396())
            .max(b"CFMD/FREE-PAGE/120".len()+16+32*8);
        use std::{alloc::Layout,sync::atomic::AtomicUsize};
        let header=Layout::new::<[AtomicUsize;2]>().extend(Layout::new::<PhysicalChunk62>()).unwrap().0.pad_to_align().size();
        let per_chunk=header+Layout::array::<Slot62>(32).unwrap().size()
            +match codec{
                ChunkCodec::RowMajorV1=>Layout::array::<Option<Arc<kernel_query::Row>>>(32).unwrap().size(),
                ChunkCodec::ColumnMajorV2=>Layout::array::<NativeVec<Option<Arc<Value>>>>(3).unwrap().size()
                    +3*Layout::array::<Option<Arc<Value>>>(32).unwrap().size(),
                ChunkCodec::TypedColumnsV3=>Layout::array::<TypedNativeColumn62>(3).unwrap().size()
                    +Layout::array::<Option<i64>>(32).unwrap().size()
                    +Layout::array::<Option<kernel_model::PayloadText>>(32).unwrap().size(),
            };
        let resident=per_chunk*4+if codec==ChunkCodec::TypedColumnsV3{Layout::array::<Value>(32*3+4).unwrap().size()}else{0};
        let expected=roster+node_upper+fixed+resident;
        let work=|cap|OccurrenceWork1105::new(0).with_native_cold_scan1265().with_covered_scratch_limit1241(cap);
        let mut short=work(expected-1);
        assert!(matches!(ChunkAuthority62::install_borrowed_accounted_directory1506(&shape,input.iter(),codec,&mut short),
            Err(PhysicalExecutionError::Query(RelQueryError::OccurrenceWorkBudgetExceeded1105))));
        assert_eq!(short.native_cold_placement_resident1349(),0);
        let mut exact=work(expected);
        let checked=ChunkAuthority62::install_borrowed_accounted_directory1506(&shape,input.iter(),codec,&mut exact).unwrap();
        assert_eq!(exact.covered_scratch_peak1241(),expected);
        assert_eq!(exact.native_cold_placement_resident1349(),reference.page_directory121.requested_layout1396().unwrap());
        assert_eq!(checked.encode_checkpoint_frames1032().unwrap(),reference.encode_checkpoint_frames1032().unwrap());
        assert_eq!(checked.ordered().unwrap(),reference.ordered().unwrap());
        println!("CONT1507_BOOT_DIRECTORY codec={codec:?} rows={} scratch_peak={expected} retained={} PASS",input.len(),exact.native_cold_placement_resident1349());
    }
}

#[test]
fn cont1496_hot_native_raw_borrowed_cell_exact_and_one_short(){
    use kernel_query::{OccurrenceWork1105,RelQueryError};
    let text="строка ".repeat(2048);
    let issued=vec![Value::Text(text.clone().into())];
    let expected=Value::Text(text.into());
    for codec in [ChunkCodec::RowMajorV1,ChunkCodec::ColumnMajorV2,ChunkCodec::TypedColumnsV3]{
        let physical=ChunkAuthority62::install_rows(&[PhysicalShape63::Text],vec![issued.clone()],codec).unwrap();
        let id=PhysicalRowId{slot:0,generation:0};
        let compare=|work:&mut OccurrenceWork1105|{
            let cell=physical.borrowed_cell_at(id,0).unwrap();
            work.certify_native_raw_cell1495(&expected,|charge|cell.try_matches_value1262(&expected,&mut |event|charge(event)))
        };
        let mut probe=OccurrenceWork1105::new(1);
        assert!(compare(&mut probe).unwrap());
        let bytes=probe.raw_text_requested1262();
        assert!(bytes>0);
        let mut exact=OccurrenceWork1105::new(1).with_raw_text_limit1262(bytes);
        assert!(compare(&mut exact).unwrap());
        let mut rejected=OccurrenceWork1105::new(1).with_raw_text_limit1262(bytes-1);
        assert!(matches!(compare(&mut rejected),Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)));
        assert!(physical.contains_live_id(id));
        println!("CONT1496_NATIVE_RAW codec={codec:?} actual_text_bytes={bytes} exact=true one_short=true original_unchanged=true PASS");
    }
}

#[test]
fn cont1541_one_native_chunk_owner_for_replace_and_relink(){
    use kernel_query::{CoveredPreviewBudget1252,OccurrenceWork1105};
    use std::{alloc::Layout,sync::atomic::AtomicUsize};
    let rows=(0..65).map(|i|vec![Value::I64(i)]).collect::<Vec<_>>();
    let old=ChunkAuthority62::install_borrowed_rows1457(&[PhysicalShape63::Any],rows.iter(),ChunkCodec::TypedColumnsV3).unwrap();
    let source=old.ordered().unwrap();
    let moved=source[32].0;
    let expected=(std::iter::once((moved,vec![Value::I64(-1)])))
        .chain(source.iter().filter(|(id,_)|*id!=moved).cloned()).collect::<Vec<_>>();
    let row_diffs=source.iter().map(|(id,row)|(*id,row)).collect::<std::collections::BTreeMap<_,_>>();
    let same_id_changed=expected.iter().filter(|(id,row)|row_diffs[id]!=row)
        .map(|(id,_)|id.slot/32).collect::<BTreeSet<_>>();
    assert_eq!(same_id_changed,BTreeSet::from([1]));
    let neighbors=|rows:&[(PhysicalRowId,kernel_query::Row)]| rows.iter().enumerate()
        .map(|(i,(id,_))|(*id,(i.checked_sub(1).map(|p|rows[p].0),rows.get(i+1).map(|x|x.0))))
        .collect::<std::collections::BTreeMap<_,_>>();
    let before=neighbors(&source);let after=neighbors(&expected);
    let relink=after.iter().filter(|(id,n)| before[id]!=**n).map(|(id,_)|id.slot/32).collect::<BTreeSet<_>>();
    assert_eq!(relink,BTreeSet::from([0,1]));
    let chunk=Layout::new::<[AtomicUsize;2]>().extend(Layout::new::<PhysicalChunk62>()).unwrap().0.pad_to_align().size()
        +Layout::array::<Slot62>(32).unwrap().size()
        +Layout::new::<TypedNativeColumn62>().size()+Layout::array::<Option<i64>>(32).unwrap().size();
    let retained=chunk*relink.union(&same_id_changed).count()+OccurrenceWork1105::replay_backing_fund_layout1259();
    let pool=Arc::new(CoveredPreviewBudget1252::new(1<<20));
    let mut work=OccurrenceWork1105::new(0).with_shared_preview_budget1252(Arc::clone(&pool));
    let edits=[(moved,vec![Value::I64(-1)])];let moves=[(moved,None)];
    let fused=old.edit_private_graph1541(&edits,&moves,Some(&mut work)).unwrap();
    let sequential=old.replace_live_borrowed_rows1488(&edits).unwrap().reorder_private_graph1106(&moves).unwrap();
    assert_eq!(fused.ordered().unwrap(),expected);
    assert_eq!(old.ordered().unwrap(),source);
    for index in 0..3{
        assert_eq!(fused.chunk_page_bytes119(index).unwrap(),sequential.chunk_page_bytes119(index).unwrap());
        assert_eq!(Arc::ptr_eq(old.chunks.get(index).unwrap(),fused.chunks.get(index).unwrap()),index==2);
    }
    let fused_pin=fused.encode_checkpoint_frames1032().unwrap();drop((work,fused));
    assert_eq!(pool.reserved(),retained);
    drop(fused_pin);assert_eq!(pool.reserved(),0);
    println!("CONT1541_FUSED_NATIVE_COW same_id=1 relink=2 shared=1 retained={retained} exact_wire=true last_pin_zero=true PASS");
}

#[test]
fn cont1549_same_native_raw_and_dirty_wire_envelope_is_exact(){
    use kernel_query::{CoveredPreviewBudget1252,OccurrenceWork1105};
    let text=kernel_model::PayloadText::from("π".repeat(150*1024));
    let rows=(0..35).map(|_|vec![Value::Text(text.clone())]).collect::<Vec<_>>();
    let source=ChunkAuthority62::install_borrowed_rows1457(&[PhysicalShape63::Any],rows.iter(),ChunkCodec::TypedColumnsV3).unwrap();
    let original=source.ordered().unwrap();
    let slot=original[17].0;
    let edits=[(slot,vec![Value::Text("Ω".repeat(150*1024).into())])];
    let place=[(slot,None)];
    let oracle=source.replace_live_borrowed_rows1488(&edits).unwrap().reorder_private_graph1106(&place).unwrap();
    let dirty=oracle.materialized_chunk_page_oracle1073(0).unwrap().unwrap().len();
    assert!(Arc::ptr_eq(source.chunks.get(1).unwrap(),oracle.chunks.get(1).unwrap()));
    let left=[Value::Text("A".repeat(160).into())];
    let right=[Value::Text("A".repeat(160).into())];
    let raw=320;
    let pool=Arc::new(CoveredPreviewBudget1252::new(1<<20));
    let work=|limit|OccurrenceWork1105::new(0).with_raw_text_limit1262(limit).with_shared_preview_budget1252(Arc::clone(&pool));
    let mut before=work(raw+dirty-1);
    assert!(before.raw_rows_equal1262(&left,&right).unwrap());
    assert_eq!(before.raw_text_requested1262(),raw);
    assert!(matches!(source.edit_private_graph1541(&edits,&place,Some(&mut before)),
        Err(PhysicalExecutionError::Query(RelQueryError::OccurrenceWorkBudgetExceeded1105))));
    assert_eq!(before.raw_text_requested1262(),raw,"one-short fails before reading the dirty payload");
    assert_eq!(source.ordered().unwrap(),original);
    drop(before);assert_eq!(pool.reserved(),0);
    let mut exact=work(raw+dirty);
    assert!(exact.raw_rows_equal1262(&left,&right).unwrap());
    let result=source.edit_private_graph1541(&edits,&place,Some(&mut exact)).unwrap();
    assert_eq!(exact.raw_text_requested1262(),raw+dirty);
    assert_eq!(result.ordered().unwrap(),oracle.ordered().unwrap());
    assert_eq!(result.page_directory121.root_digest(),oracle.page_directory121.root_digest());
    drop((exact,result));assert_eq!(pool.reserved(),0);
    println!("CONT1549_EXACT_RAW_DIRTY bytes={} dirty={} raw={} one_short=true unchanged_source=true PASS",raw+dirty,dirty,raw);
}

#[test]
fn cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire(){
    let val=|seed:i64|Value::Seq(vec![Value::I64(seed),Value::Text("π".repeat(160).into())].into());
    let mut col=GeneralSlotSlab1552::new(32);
    let mut independent=std::collections::BTreeMap::new();
    for step in 0..512usize {
        let slot=(step*17+step/3)%32;
        let raw=(step%5!=0).then(||val(step as i64));
        col.put(slot,raw.clone());
        if let Some(raw)=raw{independent.insert(slot,raw);}else{independent.remove(&slot);}
        for at in 0..32{assert_eq!(col.get(at),independent.get(&at));}
        assert_eq!(col.values.len(),independent.len());
    }
    let source_rows=(0..35).map(|n|vec![val(n)]).collect::<Vec<_>>();
    let source=ChunkAuthority62::install_borrowed_rows1457(&[PhysicalShape63::Any],source_rows.iter(),ChunkCodec::TypedColumnsV3).unwrap();
    let first=source.ordered().unwrap();
    let edit=[(first[17].0,vec![val(-17)])];
    let place=[(first[17].0,None)];
    let target=source.edit_private_graph1541(&edit,&place,None).unwrap();
    let mut expected=first.clone();expected.remove(17);expected.insert(0,edit[0].clone());
    assert_eq!(target.ordered().unwrap(),expected);
    assert_eq!(source.ordered().unwrap(),first);
    assert_eq!(target.materialized_chunk_page_oracle1073(0).unwrap(),target.chunk_page_bytes119(0).unwrap());
    assert!(target.verify_full_page_directory121().unwrap());
    let EncodedCells62::TypedColumns(c)=&target.chunks.get(0).unwrap().cells else{panic!()};
    let TypedNativeColumn62::General(slab)=&c[0]else{panic!()};
    assert_eq!(slab.values.len(),32);
    println!("CONT1552_BITMAP_SLAB operations=512 live_payload_owners=1 per_cell_outer_arc=0 native_wire=true PASS");
}

#[test]
fn cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire(){
    let rows=(0..35).map(|i|vec![Value::Seq(vec![Value::I64(i),Value::Text("p".repeat(160).into())].into())]).collect::<Vec<_>>();
    let source=ChunkAuthority62::install_borrowed_rows1457(&[PhysicalShape63::Any],rows.iter(),ChunkCodec::TypedColumnsV3).unwrap();
    let extra=vec![Value::Seq(vec![Value::I64(-1)].into())];
    let refs=[extra.as_slice()];
    let normal=source.apply(source.plan(&[],&[extra.clone()]).unwrap()).unwrap();
    let plan=source.plan_private_fresh_borrowed1559(&[],&refs).unwrap();
    assert_eq!(plan.issued_ids().collect::<Vec<_>>(),vec![PhysicalRowId{slot:35,generation:0}]);
    let borrowed=source.apply_private_fresh_borrowed1559(plan).unwrap();
    assert_eq!(normal.ordered().unwrap(),borrowed.ordered().unwrap());
    assert_eq!(normal.page_directory121.root_digest(),borrowed.page_directory121.root_digest());
    assert_eq!(normal.chunk_page_bytes119(1).unwrap(),borrowed.chunk_page_bytes119(1).unwrap());
    let original=source.ordered().unwrap();
    let removed=[original[3].0];
    let plan=source.plan_private_fresh_borrowed1559(&removed,&refs).unwrap();
    let successor=source.apply_private_fresh_borrowed1559(plan).unwrap();
    assert_eq!(successor.free.iter().copied().collect::<Vec<_>>(),vec![3]);
    let mut expected=original.clone();expected.remove(3);expected.push((PhysicalRowId{slot:35,generation:0},extra.clone()));
    assert_eq!(successor.ordered().unwrap(),expected);
    assert_eq!(source.ordered().unwrap(),original);
    assert!(matches!(source.plan_private_fresh_borrowed1559(&[removed[0],removed[0]],&refs),
        Err(PhysicalExecutionError::Query(RelQueryError::InconsistentIncrementalDelta))));
    println!("CONT1560_BORROWED_FRESH same_wire=true exact_monotone_id=true retires_original=true PASS");
}

#[test]
fn cont1635_fused_native_birth_remove_relink_preserves_exact_chunk_owners(){
    use std::{alloc::Layout,sync::atomic::AtomicUsize};
    let rows=(0..130i64).map(|i|vec![Value::I64(i)]).collect::<Vec<_>>();
    let mut created=(130..163i64).map(|i|vec![Value::I64(i)]).collect::<Vec<_>>();
    created[0][0]=Value::Seq(vec![Value::I64(130),Value::Text("native".repeat(1024).into())].into());
    let source=ChunkAuthority62::install_borrowed_rows1457(&[PhysicalShape63::Any],rows.iter(),ChunkCodec::TypedColumnsV3).unwrap();
    let id=|slot|PhysicalRowId{slot,generation:0};
    let deletes=[id(1)];
    let future=created.iter().map(Vec::as_slice).collect::<Vec<_>>();
    let stored=[Value::I64(10000)];
    let updates=[(id(100),stored.as_slice())];
    let relink=[(id(130),Some(id(100)))];
    let fresh=||source.plan_private_fresh_borrowed1559(&deletes,&future).unwrap();
    let old_way=source.apply_private_fresh_borrowed1559(fresh()).unwrap()
        .edit_private_graph1541(&updates,&relink,None).unwrap();
    // Independent mutation set: c0 frees id1; c3 updates id100 and its
    // successor link; c4 changes old tail130 and installs mixed slots; c5
    // contains the remaining three new ids. c1 and c2 stay exact same Arc.
    let changed=[0usize,3,4,5];
    let chunk_bytes=changed.iter().map(|&i|old_way.materialized_chunk_page_oracle1073(i).unwrap().unwrap().len()).sum::<usize>();
    let metadata_bytes=old_way.root_metadata_bytes120().unwrap().len()+old_way.free_page_bytes120(0).unwrap().unwrap().len();
    let total_bytes=chunk_bytes+metadata_bytes;
    let bytes=|n|Layout::array::<Slot62>(n).unwrap().size();
    let header=Layout::new::<[AtomicUsize;2]>().extend(Layout::new::<PhysicalChunk62>()).unwrap().0.pad_to_align().size();
    let meta=Layout::array::<TypedNativeColumn62>(1).unwrap().size();
    let ordinary=Layout::array::<Option<i64>>(32).unwrap().size();
    let mixed=Layout::array::<Value>(32).unwrap().size();
    let resident=4*(header+meta)+3*bytes(32)+bytes(3)+2*ordinary+mixed+Layout::array::<Option<i64>>(3).unwrap().size();
    let fund=kernel_query::OccurrenceWork1105::replay_backing_fund_layout1259();
    let pool=Arc::new(kernel_query::CoveredPreviewBudget1252::new(1<<20));
    let work=|cap|kernel_query::OccurrenceWork1105::new(1<<20).with_raw_text_limit1262(cap)
        .with_shared_preview_budget1252(Arc::clone(&pool));
    let original_wire=source.encode_checkpoint_frames1032().unwrap();
    let mut short=work(total_bytes-1);
    assert!(matches!(source.edit_private_graph_fresh1633(Some(fresh()),&updates,&relink,Some(&mut short)),
        Err(PhysicalExecutionError::Query(RelQueryError::OccurrenceWorkBudgetExceeded1105))));
    assert_eq!(short.raw_text_requested1262(),0);
    drop(short);assert_eq!(pool.reserved(),0);
    assert_eq!(source.encode_checkpoint_frames1032().unwrap(),original_wire);
    let mut exact=work(total_bytes);
    let current=source.edit_private_graph_fresh1633(Some(fresh()),&updates,&relink,Some(&mut exact)).unwrap();
    assert_eq!(exact.raw_text_requested1262(),total_bytes);
    let mut actual=current.committed_chunk_frontier119.to_vec();actual.sort_unstable();assert_eq!(actual,changed);
    for i in [1,2]{assert!(Arc::ptr_eq(&source.chunks[i],&current.chunks[i]));}
    for i in [0,3,4]{assert!(!Arc::ptr_eq(&source.chunks[i],&current.chunks[i]));}
    assert!(!current.contains_live_id(id(1)));
    assert_eq!(current.free.iter().copied().collect::<Vec<_>>(),[1]);
    let archive=current.encode_checkpoint_frames1032().unwrap();
    assert_eq!(archive,old_way.encode_checkpoint_frames1032().unwrap());
    assert_eq!(current.page_root_digest121(),old_way.page_root_digest121());
    drop(exact);assert_eq!(pool.reserved(),fund+resident);
    drop(current);assert_eq!(pool.reserved(),fund+resident);
    drop(archive);assert_eq!(pool.reserved(),0);
    println!("CONT1635_BIRTH_RELINK affected={changed:?} arrays={resident} dirty_wire={total_bytes} chunk_bytes={chunk_bytes} metadata_bytes={metadata_bytes} exact_ids=true one_short=true same_wire=true last_pin_zero=true PASS");
}

#[test]
fn cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes(){
    let rows=(0..35).map(|i|vec![Value::I64(i)]).collect::<Vec<_>>();
    let build=||ChunkAuthority62::install_borrowed_rows1457(&[PhysicalShape63::Any],rows.iter(),ChunkCodec::TypedColumnsV3).unwrap();
    let source=build();
    let pin=source.encode_checkpoint_frames1032().unwrap();
    let alias=source.clone().encode_checkpoint_frames1032().unwrap();
    assert!(pin.shares_exact_native_owner1565(&alias));
    let independent=build().encode_checkpoint_frames1032().unwrap();
    assert_eq!(independent,pin);
    assert!(!pin.shares_exact_native_owner1565(&independent),"equal independently admitted wire is not identical owner");
    let changed=source.replace_live_borrowed_rows1488(&[(PhysicalRowId{slot:17,generation:0},vec![Value::I64(-1)])]).unwrap();
    let later=changed.encode_checkpoint_frames1032().unwrap();
    assert!(!pin.shares_exact_native_owner1565(&later));
    assert_ne!(pin,later);
    let admitted=source.plan(&[],&[vec![Value::I64(90)]]).unwrap();
    let weak=admitted.source_identity.clone();
    drop((source,pin,alias));
    assert!(weak.upgrade().is_none(),"admission token must not retain an image or old chunk owners");
    assert!(changed.apply(admitted).is_err());
    let recovered=ChunkAuthority62::recover_native_image1032(&later).unwrap();
    assert_eq!(recovered.ordered().unwrap(),changed.ordered().unwrap());
    println!("CONT1565_IMAGE_IDENTITY exact_owner=true independent_equal_not_same=true weak_admission_no_pin=true newer_cold_exact=true PASS");
}
