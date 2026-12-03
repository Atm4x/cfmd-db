// CONT27: first-principles physical ID → *typed* native payload, without a
// second dense physical-position authority. Physical slots own immutable rows;
// type tags are physical native layout constraints, NOT canonical row encoding A.
// Non-scalar/algebraic native kinds intentionally fail closed in this R&D brick.
use super::*;
use std::{array, hint::black_box, sync::Arc, time::Instant};

const PAGE: usize = 32;
const GROUP: usize = 64;

#[derive(Clone, Debug)]
struct SlotGroup<T: Clone> { pages: [Option<Arc<Vec<T>>>; GROUP] }
#[derive(Clone, Debug)]
struct SlotPages<T: Clone> { groups: Arc<Vec<Arc<SlotGroup<T>>>>, len: usize }
impl<T: Clone> SlotPages<T> {
    fn from_vec(src: Vec<T>) -> Self {
        let len = src.len();
        let mut groups: Vec<Arc<SlotGroup<T>>> = Vec::new();
        for (page, values) in src.chunks(PAGE).enumerate() {
            if page % GROUP == 0 { groups.push(Arc::new(SlotGroup { pages: array::from_fn(|_| None) })); }
            Arc::make_mut(groups.last_mut().unwrap()).pages[page % GROUP] = Some(Arc::new(values.to_vec()));
        }
        Self { groups: Arc::new(groups), len }
    }
    fn get(&self, index: usize) -> Option<&T> {
        if index >= self.len { return None; }
        let p = index / PAGE;
        self.groups.get(p / GROUP)?.pages[p % GROUP].as_ref()?.get(index % PAGE)
    }
    fn page_mut(&mut self, p: usize) -> &mut Vec<T> {
        let groups = Arc::make_mut(&mut self.groups);
        while groups.len() <= p / GROUP {
            groups.push(Arc::new(SlotGroup { pages: array::from_fn(|_| None) }));
        }
        let group = Arc::make_mut(&mut groups[p / GROUP]);
        Arc::make_mut(group.pages[p % GROUP].get_or_insert_with(|| Arc::new(Vec::with_capacity(PAGE))))
    }
    fn set(&mut self, index: usize, value: T) {
        assert!(index < self.len);
        self.page_mut(index / PAGE)[index % PAGE] = value;
    }
    fn push(&mut self, value: T) {
        let index = self.len;
        self.page_mut(index / PAGE).push(value);
        self.len += 1;
    }
    fn pop(&mut self) -> Option<T> {
        if self.len == 0 { return None; }
        let index = self.len - 1;
        let removed = self.page_mut(index / PAGE).pop();
        self.len -= 1;
        removed
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum PhysicalScalar {
    Unit, Bool, I64, F64Bits, Text,
}
impl PhysicalScalar {
    fn accepts(&self, v: &Value) -> bool {
        matches!((self,v),
            (Self::Unit, Value::Unit) |
            (Self::Bool, Value::Bool(_)) |
            (Self::I64, Value::I64(_)) |
            (Self::F64Bits, Value::F64Bits(_)) |
            (Self::Text, Value::Text(_)))
    }
}
fn scalar_schema(relation: &NativeRelation) -> Result<Vec<PhysicalScalar>, PhysicalExecutionError> {
    let NativeRelation::TypedColumnar { columns, .. } = relation else {
        return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
    };
    columns.iter().map(|c| match c {
        NativeColumn::Unit(_) => Ok(PhysicalScalar::Unit),
        NativeColumn::Bool(_) => Ok(PhysicalScalar::Bool),
        NativeColumn::I64(_) => Ok(PhysicalScalar::I64),
        NativeColumn::F64Bits(_) => Ok(PhysicalScalar::F64Bits),
        NativeColumn::Text(_) => Ok(PhysicalScalar::Text),
        _ => Err(PhysicalExecutionError::UnsupportedPhysicalPlan),
    }).collect()
}

#[derive(Clone, Debug)]
pub(super) struct TypedSlot {
    generation: u64,
    row: Option<Arc<kernel_query::Row>>,
    previous: Option<PhysicalRowId>,
    next: Option<PhysicalRowId>,
}
#[derive(Clone, Debug)]
pub(super) struct SlotNativeTyped {
    types: Arc<[PhysicalScalar]>,
    slots: SlotPages<TypedSlot>,
    free: SlotPages<usize>, // persistent free-slot stack; snapshot/bulk-delete remain bounded
    head: Option<PhysicalRowId>,
    tail: Option<PhysicalRowId>,
    live: usize,
}
impl SlotNativeTyped {
    pub(super) fn from_relation(data: &NativeRelation) -> Result<Self, PhysicalExecutionError> {
        let types = Arc::<[PhysicalScalar]>::from(scalar_schema(data)?);
        let n = native_relation::native_row_count(data);
        let mut slots = Vec::with_capacity(n);
        for i in 0..n {
            let row = native_relation::materialize_native_row(data, i)?;
            slots.push(TypedSlot {
                generation: 0,
                row: Some(Arc::new(row)),
                previous: i.checked_sub(1).map(|slot| PhysicalRowId { slot, generation: 0 }),
                next: (i + 1 < n).then_some(PhysicalRowId { slot: i+1, generation: 0 }),
            });
        }
        Ok(Self { types, slots: SlotPages::from_vec(slots), free: SlotPages::from_vec(Vec::new()),
            head: (n > 0).then_some(PhysicalRowId {slot:0,generation:0}),
            tail: n.checked_sub(1).map(|slot| PhysicalRowId {slot,generation:0}),live:n })
    }
    fn validate(&self, row: &kernel_query::Row) -> Result<(), PhysicalExecutionError> {
        if row.len() != self.types.len() || !row.iter().zip(self.types.iter()).all(|(v,k)|k.accepts(v)) {
            return Err(PhysicalExecutionError::PhysicalTypeMismatch);
        }
        Ok(())
    }
    fn get(&self, id: PhysicalRowId) -> Option<&kernel_query::Row> {
        let slot = self.slots.get(id.slot)?;
        if slot.generation != id.generation { return None; }
        slot.row.as_deref()
    }
    pub(super) fn remove_id(&mut self, id: PhysicalRowId) -> Result<Arc<kernel_query::Row>,PhysicalExecutionError> {
        let slot = self.slots.get(id.slot).ok_or(RelQueryError::InconsistentIncrementalDelta)?.clone();
        let Some(old) = slot.row.filter(|_|slot.generation==id.generation) else {
            return Err(RelQueryError::InconsistentIncrementalDelta.into());
        };
        let next_generation = slot.generation.checked_add(1).ok_or(PhysicalExecutionError::HandleGenerationExhausted)?;
        if let Some(prev) = slot.previous {
            let mut p = self.slots.get(prev.slot).unwrap().clone(); p.next = slot.next; self.slots.set(prev.slot,p);
        } else { self.head=slot.next; }
        if let Some(next) = slot.next {
            let mut n = self.slots.get(next.slot).unwrap().clone(); n.previous=slot.previous; self.slots.set(next.slot,n);
        } else { self.tail=slot.previous; }
        self.slots.set(id.slot, TypedSlot { generation:next_generation,row:None,previous:None,next:None });
        self.free.push(id.slot);
        self.live -= 1;
        Ok(old)
    }
    pub(super) fn push_row(&mut self,row:&kernel_query::Row) -> Result<PhysicalRowId,PhysicalExecutionError> {
        self.validate(row)?;
        let id=if let Some(slot)=self.free.pop() {
            let generation=self.slots.get(slot).unwrap().generation;
            let id=PhysicalRowId {slot,generation};
            self.slots.set(slot, TypedSlot {generation,row:Some(Arc::new(row.clone())),previous:self.tail,next:None}); id
        } else {
            let id=PhysicalRowId {slot:self.slots.len,generation:0};
            self.slots.push(TypedSlot {generation:0,row:Some(Arc::new(row.clone())),previous:self.tail,next:None}); id
        };
        if let Some(prev)=self.tail {
            let mut p=self.slots.get(prev.slot).unwrap().clone();p.next=Some(id);self.slots.set(prev.slot,p);
        } else {self.head=Some(id)}
        self.tail=Some(id); self.live += 1;
        Ok(id)
    }
    fn visit_ordered<F:FnMut(PhysicalRowId,&kernel_query::Row)>(&self,mut f:F) {
        let mut next=self.head;let mut count=0;
        while let Some(id)=next {
            let slot=self.slots.get(id.slot).unwrap();assert_eq!(slot.generation,id.generation);
            f(id,slot.row.as_deref().unwrap());next=slot.next;count+=1;
            assert!(count<=self.live);
        }
        assert_eq!(count,self.live);
    }
}

// Independent, ID-addressed physical owner implements the production-facing
// ordered-identity cursor without creating dense ordinals or materializing rows.
impl OrderedPhysicalIdSource for SlotNativeTyped {
    fn ordered_physical_ids(
        &self,
    ) -> Box<dyn Iterator<Item = Result<PhysicalRowId, PhysicalExecutionError>> + '_> {
        Box::new(std::iter::successors(self.head, |id| {
            self.slots.get(id.slot).and_then(|slot| slot.next)
        }).map(|id| {
            let slot = self.slots.get(id.slot).ok_or(
                PhysicalExecutionError::ColumnShapeMismatch
            )?;
            if slot.generation != id.generation || slot.row.is_none() {
                return Err(PhysicalExecutionError::ColumnShapeMismatch);
            }
            Ok(id)
        }))
    }
}

fn make_native(n:usize,mixed:bool)->NativeRelation {
    let mut columns=vec![NativeColumn::I64((0..n as i64).collect::<Vec<_>>().into())];
    if mixed {
        columns.push(NativeColumn::Bool((0..n).map(|i|i%2==0).collect::<Vec<_>>().into()));
        columns.push(NativeColumn::Text((0..n).map(|i|format!("v{i}")).collect::<Vec<_>>().into_iter().map(kernel_model::PayloadText::from).collect::<Vec<_>>().into()));
    }
    NativeRelation::typed_columnar(columns).unwrap()
}
fn value_row(value:i64,mixed:bool)->kernel_query::Row {
    if mixed {vec![Value::I64(value),Value::Bool(value%2==0),Value::Text(format!("v{value}").into())]}
    else {vec![Value::I64(value)]}
}
fn assert_matched(b:&InstalledRelation,c:&SlotNativeTyped) {
    assert_eq!(b.row_ids.len(),c.live);
    let mut pairs=Vec::new();
    c.visit_ordered(|id,row|pairs.push((id,row.clone())));
    let expected:Vec<_>=b.scan_positions().map(|p|(b.row_id_at(p).unwrap(),native_relation::materialize_native_row(&b.data,p).unwrap())).collect();
    assert_eq!(expected,pairs);
    // The same consumer-facing cursor works on either physical authority,
    // including nontrivial survivor order and recycled generations.
    let dense_ids = b.ordered_physical_ids().collect::<Result<Vec<_>, _>>().unwrap();
    let direct_ids = c.ordered_physical_ids().collect::<Result<Vec<_>, _>>().unwrap();
    assert_eq!(dense_ids, direct_ids);
    assert_eq!(dense_ids, pairs.iter().map(|(id, _)| *id).collect::<Vec<_>>());
}

#[test]
fn rnd_cont27_slot_native_typed_differential_and_source_snapshots() {
    for mixed in [false,true] {
        for n in [0_usize,1,31,32,33,63,64,65,1000] {
            let initial=make_native(n,mixed);
            let mut baseline=Arc::new(InstalledRelation::new(initial.clone()));
            let mut candidate=Arc::new(SlotNativeTyped::from_relation(&initial).unwrap());
            let old_base=baseline.clone();let old_candidate=candidate.clone();
            for step in 0..4096_usize {
                let mut bnew=baseline.clone();let mut cnew=candidate.clone();
                let b=Arc::make_mut(&mut bnew);let c=Arc::make_mut(&mut cnew);
                if !b.row_ids.is_empty() && step%7 !=0 {
                    let p=(step.wrapping_mul(7919)+11)%b.row_ids.len();
                    let id=b.row_id_at(p).unwrap();
                    let row=native_relation::materialize_native_row(&b.data,p).unwrap();
                    assert_eq!(c.get(id),Some(&row));
                    assert_eq!(*c.remove_id(id).unwrap(),row);
                    assert_eq!(b.remove_row(p).unwrap(),id);
                    assert_eq!(c.get(id),None); // stale physical generation rejected
                }
                let row=value_row((step+10_000) as i64,mixed);
                assert_eq!(b.push_row(&row).unwrap(),c.push_row(&row).unwrap());
                if step%89==0 || n<2 {
                    assert_matched(b,c);
                    assert_eq!(old_base.row_ids.len(),old_candidate.live); // immutable old root
                }
                baseline=bnew;candidate=cnew;
            }
            assert_matched(&baseline,&candidate);
            assert_eq!(old_base.row_ids.len(),n);
            assert_eq!(old_candidate.live,n);
            if mixed {
                let mut next=(*candidate).clone();
                let err=next.push_row(&vec![Value::Bool(true),Value::I64(2),Value::Text("wrong".into())]);
                assert!(err.is_err());
                assert_eq!(next.live,candidate.live);
            }
        }
    }
}

#[test]
#[ignore="CONT27 R&D paired microbench: direct-ID native row vs full installed typed native; not full CFMD"]
fn rnd_cont27_typed_slot_matched_benchmark() {
    let rounds=std::env::var("CONT27_ROUNDS").ok().and_then(|x|x.parse().ok()).unwrap_or(9);
    let operations=std::env::var("CONT27_OPS").ok().and_then(|x|x.parse().ok()).unwrap_or(600);
    for mixed in [false,true] {
        for n in [1000_usize,10000,20000,100000] {
            for round in 0..rounds {
                let initial=make_native(n,mixed);
                let mut b=Arc::new(InstalledRelation::new(initial.clone()));
                let mut c=Arc::new(SlotNativeTyped::from_relation(&initial).unwrap());
                let mut nanos=[0u128;2];
                for step in 0..operations {
                    let p=(step*7919+11+round)%n;
                    let id=b.row_id_at(p).unwrap();
                    let row=value_row((100000+step+round*operations) as i64,mixed);
                    for which in if (step+round)&1==0 {[0,1]}else{[1,0]} {
                        if which==0 {
                            let mut target=b.clone();
                            let start=Instant::now();
                            let relation=Arc::make_mut(&mut target);
                            relation.remove_row(relation.position(id).unwrap()).unwrap();
                            black_box(relation.push_row(&row).unwrap());
                            nanos[0]+=start.elapsed().as_nanos(); b=target;
                        } else {
                            let mut target=c.clone();
                            let start=Instant::now();
                            let relation=Arc::make_mut(&mut target);
                            relation.remove_id(id).unwrap();
                            black_box(relation.push_row(&row).unwrap());
                            nanos[1]+=start.elapsed().as_nanos();c=target;
                        }
                    }
                }
                assert_eq!(b.logical_head,c.head);assert_eq!(b.logical_tail,c.tail);
                eprintln!("CONT27_TYPED|mixed={mixed}|n={n}|round={round}|dense_us={:.6}|direct_us={:.6}|ops={operations}",nanos[0] as f64 / operations as f64/1000.,nanos[1] as f64/operations as f64/1000.);
            }
        }
    }
}

#[test]
#[ignore="CONT27 read-policy countercheck: direct typed scan vs actual typed native column scan"]
fn rnd_cont27_direct_native_scan_policy_benchmark() {
    let rounds=std::env::var("CONT27_ROUNDS").ok().and_then(|x|x.parse().ok()).unwrap_or(7);
    for mixed in [false,true] {
        for n in [1000_usize,10000,20000,100000] {
            let initial=make_native(n,mixed);
            let b=InstalledRelation::new(initial.clone());
            let c=SlotNativeTyped::from_relation(&initial).unwrap();
            for round in 0..rounds {
                let mut sums=[0i64;2];let mut nanos=[0u128;2];
                for which in if round&1==0 {[0,1]}else{[1,0]} {
                    let start=Instant::now();
                    if which==0 {
                        let values=native_relation::native_i64_column(&b.data,0).unwrap();
                        for p in b.scan_positions() { sums[0]+=values.value(p); }
                    } else {
                        c.visit_ordered(|_,row|if let Value::I64(v)=row[0] {sums[1]+=v}else{panic!()});
                    }
                    nanos[which]=start.elapsed().as_nanos();
                }
                assert_eq!(sums[0],sums[1]);black_box(sums);
                eprintln!("CONT27_SCAN|mixed={mixed}|n={n}|round={round}|dense_us={:.6}|direct_us={:.6}",nanos[0] as f64/1000.,nanos[1] as f64/1000.);
            }
        }
    }
}

// A SOURCE-BOUND physical admission brick: no implicit semantic equality or
// transition compiler is smuggled into physical allocation. The source is a
// physical root identity, and stale/incorrect physical generations fail closed.
#[derive(Debug)]
struct PreparedTypedPhysicalTransition {
    source: Arc<SlotNativeTyped>,
    successor: Arc<SlotNativeTyped>,
    inserted: PhysicalRowId,
}
fn prepare_physical_transition(
    source: &Arc<SlotNativeTyped>, removed: PhysicalRowId, inserted: &kernel_query::Row,
) -> Result<PreparedTypedPhysicalTransition, PhysicalExecutionError> {
    source.validate(inserted)?;
    let mut successor = (**source).clone();
    successor.remove_id(removed)?;
    let inserted_id = successor.push_row(inserted)?;
    Ok(PreparedTypedPhysicalTransition {
        source: source.clone(), successor: Arc::new(successor), inserted: inserted_id,
    })
}
fn publish_physical_transition(
    current: &mut Arc<SlotNativeTyped>, prepared: PreparedTypedPhysicalTransition,
) -> Result<PhysicalRowId, PhysicalExecutionError> {
    if !Arc::ptr_eq(current, &prepared.source) {
        return Err(PhysicalExecutionError::RevisionBindingMismatch);
    }
    *current = prepared.successor;
    Ok(prepared.inserted)
}

#[test]
fn rnd_cont27_source_bound_typed_physical_receipt_and_stale_generation() {
    let initial = make_native(128, true);
    let source = Arc::new(SlotNativeTyped::from_relation(&initial).unwrap());
    let original = source.clone();
    let id = PhysicalRowId {slot:41,generation:0};
    let row = value_row(777_777,true);
    let prepared = prepare_physical_transition(&source,id,&row).unwrap();
    assert_eq!(original.get(id).unwrap()[0], Value::I64(41));
    assert!(prepared.successor.get(id).is_none());
    assert_eq!(prepared.successor.get(prepared.inserted),Some(&row));
    // Rollback is just drop(prepared); source remains unchanged.
    drop(prepared);
    assert_eq!(source.get(id).unwrap()[0],Value::I64(41));
    let edge = prepare_physical_transition(&source,id,&row).unwrap();
    let mut current = source.clone();
    let new_id = publish_physical_transition(&mut current,edge).unwrap();
    assert_ne!(id, new_id);
    assert_eq!(current.get(new_id),Some(&row));
    assert!(current.get(id).is_none());
    assert!(prepare_physical_transition(&current,id,&row).is_err());
    let stale = prepare_physical_transition(&original,id,&row).unwrap();
    assert!(publish_physical_transition(&mut current,stale).is_err());
    assert_eq!(current.get(new_id),Some(&row));
    let malformed = vec![Value::I64(11),Value::Text("invalid".into()),Value::Bool(true)];
    assert!(prepare_physical_transition(&current,new_id,&malformed).is_err());
}

#[test]
fn rnd_cont27_bulk_delete_generation_order_and_type_fidelity() {
    let initial = make_native(2048,true);
    let mut base = Arc::new(InstalledRelation::new(initial.clone()));
    let mut direct = Arc::new(SlotNativeTyped::from_relation(&initial).unwrap());
    let old_base=base.clone();let old_direct=direct.clone();
    let mut removed_ids=Vec::new();
    for step in 0..1000_usize {
        let mut bnext=base.clone(); let mut dnext=direct.clone();
        let b=Arc::make_mut(&mut bnext);let d=Arc::make_mut(&mut dnext);
        let position = (step*71+7)%b.row_ids.len();
        let id=b.row_id_at(position).unwrap();
        assert_eq!(b.remove_row(position).unwrap(),id);
        d.remove_id(id).unwrap();removed_ids.push(id);
        base=bnext;direct=dnext;
        if step%199==0 { assert_matched(&base,&direct); }
    }
    assert_matched(&base,&direct);
    for step in 0..1000_usize {
        let mut bnext=base.clone(); let mut dnext=direct.clone();
        let b=Arc::make_mut(&mut bnext);let d=Arc::make_mut(&mut dnext);
        let row=value_row((100_000+step) as i64,true);
        assert_eq!(b.push_row(&row).unwrap(),d.push_row(&row).unwrap());
        base=bnext;direct=dnext;
        if step%199==0 { assert_matched(&base,&direct); }
    }
    assert_matched(&base,&direct);
    for id in removed_ids {assert!(direct.get(id).is_none());}
    assert_eq!(old_base.row_ids.len(),old_direct.live);
    assert_eq!(old_direct.get(PhysicalRowId{slot:21,generation:0}).unwrap()[0],Value::I64(21));
}

#[test]
fn rnd_cont27_unit_f64_bits_scalar_schema_and_unsupported_fail_closed() {
    let typed=NativeRelation::typed_columnar(vec![
        NativeColumn::Unit(3),NativeColumn::F64Bits(vec![0_u64,1,2].into()),
        NativeColumn::I64(vec![20_i64,21,22].into()),
    ]).unwrap();
    let mut direct=SlotNativeTyped::from_relation(&typed).unwrap();
    assert_eq!(direct.get(PhysicalRowId{slot:1,generation:0}).unwrap(),
        &vec![Value::Unit,Value::F64Bits(1),Value::I64(21)]);
    let row=vec![Value::Unit,Value::F64Bits(42),Value::I64(100)];
    direct.remove_id(PhysicalRowId{slot:1,generation:0}).unwrap();
    let id=direct.push_row(&row).unwrap();
    assert_eq!(id,PhysicalRowId{slot:1,generation:1});
    assert_eq!(direct.get(id),Some(&row));
    assert!(direct.push_row(&vec![Value::Unit,Value::I64(42),Value::I64(100)]).is_err());
    let generic=NativeRelation::row_store(vec![vec![Value::I64(1)]]);
    assert!(SlotNativeTyped::from_relation(&generic).is_err());
}

// Full native scalar projection comparison: both sides visit I64, Bool and Text,
// borrow native values (no Vec<Value> materialization), and honor logical order.
// This is the correct read countercheck for a *mixed* native typed schema.
#[test]
#[ignore="CONT27 research-only: matched full three-column typed read scan"]
fn rnd_cont27_mixed_three_column_native_scan_matched() {
    let rounds=std::env::var("CONT27_ROUNDS").ok().and_then(|x|x.parse().ok()).unwrap_or(11);
    for n in [1000_usize,10_000,20_000,100_000] {
        let data=make_native(n,true);
        let mut dense=InstalledRelation::new(data.clone());
        let mut direct=SlotNativeTyped::from_relation(&data).unwrap();
        // Ensure both scanners honor a nontrivial survivor order, not merely 0..n.
        for step in 0..128_usize {
            let p=(step*7919+11)%dense.row_ids.len();
            let id=dense.row_id_at(p).unwrap();
            let row=value_row((n+step+1000) as i64,true);
            dense.remove_row(p).unwrap(); direct.remove_id(id).unwrap();
            assert_eq!(dense.push_row(&row).unwrap(),direct.push_row(&row).unwrap());
        }
        let NativeRelation::TypedColumnar {columns,..}= &dense.data else {panic!()};
        let [NativeColumn::I64(ints),NativeColumn::Bool(bools),NativeColumn::Text(texts)]=columns.as_slice() else {panic!()};
        for round in 0..rounds {
            let mut checksums=[(0_i64,0_usize,0_usize);2];
            let mut nanos=[0_u128;2];
            for which in if round&1==0 {[0,1]} else {[1,0]} {
                let t=Instant::now();
                if which==0 {
                    let mut checksum=(0_i64,0_usize,0_usize);
                    for pos in dense.scan_positions() {
                        checksum.0+=ints[pos];
                        checksum.1+=usize::from(bools[pos]);
                        checksum.2+=texts[pos].len();
                    }
                    checksums[0]=checksum;
                } else {
                    let mut checksum=(0_i64,0_usize,0_usize);
                    direct.visit_ordered(|_,row|{
                        if let [Value::I64(a),Value::Bool(b),Value::Text(c)]=row.as_slice() {
                            checksum.0+=*a;checksum.1+=usize::from(*b);checksum.2+=c.len();
                        }else{panic!("typed row mismatch")}
                    });
                    checksums[1]=checksum;
                }
                nanos[which]=t.elapsed().as_nanos();
            }
            assert_eq!(checksums[0],checksums[1]);black_box(checksums);
            eprintln!("CONT27_FULL_TYPED_SCAN|n={n}|round={round}|dense_us={:.6}|direct_us={:.6}",nanos[0] as f64/1000.,nanos[1] as f64/1000.);
        }
    }
}

// CONT28: same ordinal contract for two layouts. No dense positions are
// required of the source; the required ordinal is only the order of IDs.
fn rnd_cont28_validate_ordinals(
    source: &impl OrderedPhysicalIdSource,
    ordinals: &[PhysicalRowId],
) -> Result<bool, PhysicalExecutionError> {
    let mut source_ids = source.ordered_physical_ids();
    for expected in ordinals {
        let Some(actual) = source_ids.next() else {
            return Ok(false);
        };
        if actual? != *expected {
            return Ok(false);
        }
    }
    Ok(source_ids.next().transpose()?.is_none())
}

#[test]
fn rnd_cont28_ordered_physical_cursor_durable_ordinal_hostile() {
    for size in [0, 1, 31, 32, 33, 64, 1010] {
        let initial = make_native(size, true);
        let mut dense = InstalledRelation::new(initial.clone());
        let mut direct = SlotNativeTyped::from_relation(&initial).unwrap();
        let old_dense = dense.clone();
        let old_direct = direct.clone();
        for step in 0..110_usize {
            if !dense.row_ids.is_empty() && step % 5 != 0 {
                let p = (step * 19 + 7) % dense.row_ids.len();
                let id = dense.row_id_at(p).unwrap();
                dense.remove_row(p).unwrap();
                direct.remove_id(id).unwrap();
            }
            let row = value_row((size + step + 1100) as i64, true);
            assert_eq!(dense.push_row(&row).unwrap(), direct.push_row(&row).unwrap());
            let ordinals = dense.ordered_physical_ids().collect::<Result<Vec<_>, _>>().unwrap();
            assert!(rnd_cont28_validate_ordinals(&dense, &ordinals).unwrap());
            assert!(rnd_cont28_validate_ordinals(&direct, &ordinals).unwrap());
            if !ordinals.is_empty() {
                let mut short = ordinals.clone();
                short.pop();
                assert!(!rnd_cont28_validate_ordinals(&direct, &short).unwrap());
                let mut extra = ordinals.clone();
                extra.push(PhysicalRowId { slot: usize::MAX, generation: 0 });
                assert!(!rnd_cont28_validate_ordinals(&direct, &extra).unwrap());
                let mut wrong_generation = ordinals;
                wrong_generation[0].generation ^= 1;
                assert!(!rnd_cont28_validate_ordinals(&direct, &wrong_generation).unwrap());
            }
        }
        let initial_order = old_dense.ordered_physical_ids().collect::<Result<Vec<_>, _>>().unwrap();
        assert!(rnd_cont28_validate_ordinals(&old_direct, &initial_order).unwrap());
    }
}

// Scope: ordered-physical-ID scan (only identity, no typed materialization).
// Compare actual old dense API, the generic cursor on InstalledRelation,
// and the same generic cursor on direct-ID authoritative pages.
#[test]
#[ignore = "CONT28 R&D-only matched physical-ID cursor throughput; not full CFMD"]
fn rnd_cont28_physical_id_cursor_matched_benchmark() {
    let rounds = std::env::var("CONT28_ROUNDS").ok().and_then(|x| x.parse::<usize>().ok()).unwrap_or(11);
    for size in [1000_usize, 10_000, 20_000, 100_000] {
        let initial = make_native(size, true);
        let mut dense = InstalledRelation::new(initial.clone());
        let mut direct = SlotNativeTyped::from_relation(&initial).unwrap();
        for step in 0..128_usize {
            let p = (step * 7919 + 11) % dense.row_ids.len();
            let id = dense.row_id_at(p).unwrap();
            let row = value_row((size + step + 10_000) as i64, true);
            dense.remove_row(p).unwrap();
            direct.remove_id(id).unwrap();
            assert_eq!(dense.push_row(&row).unwrap(), direct.push_row(&row).unwrap());
        }
        let expected = dense.ordered_physical_ids().collect::<Result<Vec<_>, _>>().unwrap();
        assert!(rnd_cont28_validate_ordinals(&direct, &expected).unwrap());
        for round in 0..rounds {
            let mut times = [0_u128; 3];
            let mut digests = [0_u64; 3];
            for which in if round & 1 == 0 { [0_usize, 1, 2] } else { [2_usize, 1, 0] } {
                let start = Instant::now();
                let mut checksum = 0_u64;
                for _ in 0..6 {
                    if which == 0 {
                        for p in dense.scan_positions() {
                            let id = dense.row_id_at(p).unwrap();
                            checksum = checksum.wrapping_add((id.slot as u64) ^ id.generation);
                        }
                    } else if which == 1 {
                        for id in dense.ordered_physical_ids() {
                            let id = id.unwrap();
                            checksum = checksum.wrapping_add((id.slot as u64) ^ id.generation);
                        }
                    } else {
                        for id in direct.ordered_physical_ids() {
                            let id = id.unwrap();
                            checksum = checksum.wrapping_add((id.slot as u64) ^ id.generation);
                        }
                    }
                }
                times[which] = start.elapsed().as_nanos();
                digests[which] = black_box(checksum);
            }
            assert_eq!(digests[0], digests[1]);
            assert_eq!(digests[1], digests[2]);
            eprintln!("CONT28_CURSOR_AB|n={size}|round={round}|dense_legacy_us={:.3}|dense_cursor_us={:.3}|direct_cursor_us={:.3}",
                times[0] as f64 / 6_000.0, times[1] as f64 / 6_000.0, times[2] as f64 / 6_000.0);
        }
    }
}

// CONT28 physical brick: page-local *typed SoA*, not Vec<Value> + Arc<Row> per
// occurrence. This is intentionally restricted to I64/Bool/Text for a matched
// mathematical test; unsupported native schemas must not select this layout.
// Physical ID/generation/order remain layout-owned and independent of encoding A.
#[derive(Clone, Debug)]
struct SoAPage {
    ints: [Option<i64>; PAGE],
    bools: [Option<bool>; PAGE],
    texts: [Option<Arc<str>>; PAGE],
}
impl SoAPage {
    fn empty() -> Self {
        Self {
            ints: [None; PAGE],
            bools: [None; PAGE],
            texts: array::from_fn(|_| None),
        }
    }
}
#[derive(Clone, Debug)]
struct SoAPageGroup {
    pages: [Option<Arc<SoAPage>>; GROUP],
}
#[derive(Clone, Debug)]
struct SoAPages {
    groups: Arc<Vec<Arc<SoAPageGroup>>>,
}
impl SoAPages {
    pub(super) fn from_native(data: &NativeRelation) -> Result<Self, PhysicalExecutionError> {
        let NativeRelation::TypedColumnar { columns, .. } = data else {
            return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
        };
        let [NativeColumn::I64(ints), NativeColumn::Bool(bools), NativeColumn::Text(texts)] = columns.as_slice() else {
            return Err(PhysicalExecutionError::UnsupportedPhysicalPlan);
        };
        let n = ints.len();
        if bools.len() != n || texts.len() != n {
            return Err(PhysicalExecutionError::PhysicalTypeMismatch);
        }
        let mut groups: Vec<Arc<SoAPageGroup>> = Vec::new();
        for (page_i, start) in (0..n).step_by(PAGE).enumerate() {
            if page_i % GROUP == 0 {
                groups.push(Arc::new(SoAPageGroup { pages: array::from_fn(|_| None) }));
            }
            let mut page = SoAPage::empty();
            for offset in 0..PAGE.min(n - start) {
                let i = start + offset;
                page.ints[offset] = Some(ints[i]);
                page.bools[offset] = Some(bools[i]);
                page.texts[offset] = Some(Arc::<str>::from(texts[i].as_str()));
            }
            Arc::make_mut(groups.last_mut().unwrap()).pages[page_i % GROUP] = Some(Arc::new(page));
        }
        Ok(Self { groups: Arc::new(groups) })
    }
    fn get(&self, index: usize) -> Option<(i64, bool, &str)> {
        let page_i = index / PAGE;
        let page = self.groups.get(page_i / GROUP)?.pages[page_i % GROUP].as_ref()?;
        let offset = index % PAGE;
        Some((page.ints[offset]?, page.bools[offset]?, page.texts[offset].as_ref()?.as_ref()))
    }
    fn set(&mut self, index: usize, row: Option<(i64, bool, &str)>) {
        let page_i = index / PAGE;
        let groups = Arc::make_mut(&mut self.groups);
        while groups.len() <= page_i / GROUP {
            groups.push(Arc::new(SoAPageGroup { pages: array::from_fn(|_| None) }));
        }
        let group = Arc::make_mut(&mut groups[page_i / GROUP]);
        let page = Arc::make_mut(group.pages[page_i % GROUP].get_or_insert_with(|| Arc::new(SoAPage::empty())));
        let off = index % PAGE;
        if let Some((i, b, t)) = row {
            page.ints[off] = Some(i);
            page.bools[off] = Some(b);
            page.texts[off] = Some(Arc::<str>::from(t));
        } else {
            page.ints[off] = None;
            page.bools[off] = None;
            page.texts[off] = None;
        }
    }
    fn estimated_min_header_bytes(&self) -> usize {
        self.groups.len() * std::mem::size_of::<SoAPageGroup>()
            + self.groups.iter().map(|g| g.pages.iter().filter(|p| p.is_some()).count()).sum::<usize>()
                * std::mem::size_of::<SoAPage>()
    }
}
#[derive(Clone, Debug)]
struct SoAMeta {
    generation: u64,
    live: bool,
    prev: Option<PhysicalRowId>,
    next: Option<PhysicalRowId>,
}
#[derive(Clone, Debug)]
pub(super) struct SlotNativeSoA {
    meta: SlotPages<SoAMeta>,
    values: SoAPages,
    free: SlotPages<usize>,
    head: Option<PhysicalRowId>,
    tail: Option<PhysicalRowId>,
    live: usize,
}
impl SlotNativeSoA {
    pub(super) fn from_native(data: &NativeRelation) -> Result<Self, PhysicalExecutionError> {
        let n = native_relation::native_row_count(data);
        let values = SoAPages::from_native(data)?;
        let meta = (0..n).map(|i| SoAMeta {
            generation: 0, live: true,
            prev: i.checked_sub(1).map(|slot| PhysicalRowId { slot, generation: 0 }),
            next: (i + 1 < n).then_some(PhysicalRowId { slot: i + 1, generation: 0 }),
        }).collect();
        Ok(Self { meta: SlotPages::from_vec(meta), values, free: SlotPages::from_vec(Vec::new()),
            head: (n > 0).then_some(PhysicalRowId { slot: 0, generation: 0 }),
            tail: n.checked_sub(1).map(|slot| PhysicalRowId {slot,generation:0}), live: n })
    }
    fn get(&self, id: PhysicalRowId) -> Option<(i64, bool, &str)> {
        let m = self.meta.get(id.slot)?;
        if !m.live || m.generation != id.generation { return None; }
        self.values.get(id.slot)
    }
    pub(super) fn remove(&mut self, id: PhysicalRowId) -> Result<(), PhysicalExecutionError> {
        let old = self.meta.get(id.slot).ok_or(RelQueryError::InconsistentIncrementalDelta)?.clone();
        if !old.live || old.generation != id.generation {
            return Err(RelQueryError::InconsistentIncrementalDelta.into());
        }
        let generation = old.generation.checked_add(1).ok_or(PhysicalExecutionError::HandleGenerationExhausted)?;
        if let Some(p) = old.prev {
            let mut prev = self.meta.get(p.slot).unwrap().clone(); prev.next = old.next; self.meta.set(p.slot,prev);
        } else { self.head = old.next; }
        if let Some(n) = old.next {
            let mut next = self.meta.get(n.slot).unwrap().clone(); next.prev = old.prev; self.meta.set(n.slot,next);
        } else { self.tail = old.prev; }
        self.meta.set(id.slot,SoAMeta {generation,live:false,prev:None,next:None});
        self.values.set(id.slot,None);
        self.free.push(id.slot);
        self.live -= 1;
        Ok(())
    }
    pub(super) fn insert(&mut self, row: (i64, bool, &str)) -> PhysicalRowId {
        let id = if let Some(slot)=self.free.pop() {
            PhysicalRowId {slot,generation:self.meta.get(slot).unwrap().generation}
        } else {PhysicalRowId {slot:self.meta.len,generation:0}};
        let meta=SoAMeta {generation:id.generation,live:true,prev:self.tail,next:None};
        if id.slot == self.meta.len { self.meta.push(meta); } else { self.meta.set(id.slot,meta); }
        self.values.set(id.slot,Some(row));
        if let Some(p)=self.tail {
            let mut prev=self.meta.get(p.slot).unwrap().clone();prev.next=Some(id);self.meta.set(p.slot,prev);
        } else { self.head=Some(id); }
        self.tail=Some(id); self.live+=1;
        id
    }
    fn visit(&self, mut visitor: impl FnMut(PhysicalRowId, (i64,bool,&str))) {
        let mut next=self.head;let mut count=0;
        while let Some(id)=next {
            let meta=self.meta.get(id.slot).unwrap();
            visitor(id,self.get(id).unwrap()); next=meta.next;count+=1;
            assert!(count<=self.live);
        }
        assert_eq!(count,self.live);
    }
}
impl OrderedPhysicalIdSource for SlotNativeSoA {
    fn ordered_physical_ids(&self) -> Box<dyn Iterator<Item = Result<PhysicalRowId, PhysicalExecutionError>> + '_> {
        Box::new(std::iter::successors(self.head, |id| self.meta.get(id.slot).and_then(|m| m.next))
            .map(|id| if self.get(id).is_some() { Ok(id) } else { Err(PhysicalExecutionError::ColumnShapeMismatch) }))
    }
}

#[test]
fn rnd_cont28_page_local_typed_soa_differential_and_snapshots() {
    for n in [0_usize,1,31,32,33,64,1000] {
        let initial=make_native(n,true);
        let mut dense=Arc::new(InstalledRelation::new(initial.clone()));
        let mut soa=Arc::new(SlotNativeSoA::from_native(&initial).unwrap());
        let old=soa.clone();
        for step in 0..1024_usize {
            let mut db=dense.clone(); let mut sb=soa.clone();
            let b=Arc::make_mut(&mut db);let s=Arc::make_mut(&mut sb);
            if !b.row_ids.is_empty() && step%7!=0 {
                let p=(step*119+11)%b.row_ids.len();
                let id=b.row_id_at(p).unwrap();
                let row=native_relation::materialize_native_row(&b.data,p).unwrap();
                assert_eq!(s.get(id).map(|(i,bo,t)| vec![Value::I64(i),Value::Bool(bo),Value::Text(t.to_owned().into())]),Some(row));
                b.remove_row(p).unwrap();s.remove(id).unwrap();assert!(s.get(id).is_none());
            }
            let value=(step+n+1111) as i64;
            let row=value_row(value,true);
            let id=b.push_row(&row).unwrap();
            assert_eq!(s.insert((value,value%2==0,&format!("v{value}"))),id);
            if step%67==0 || n==0 {
                let expect=b.ordered_physical_ids().collect::<Result<Vec<_>,_>>().unwrap();
                assert!(rnd_cont28_validate_ordinals(s,&expect).unwrap());
                let mut observed=Vec::new();
                s.visit(|id,(i,bo,t)|observed.push((id,vec![Value::I64(i),Value::Bool(bo),Value::Text(t.to_owned().into())])));
                let truth=b.scan_positions().map(|p|(b.row_id_at(p).unwrap(),native_relation::materialize_native_row(&b.data,p).unwrap())).collect::<Vec<_>>();
                assert_eq!(observed,truth);
            }
            dense=db;soa=sb;
        }
        assert_eq!(old.live,n);
        assert!(old.get(PhysicalRowId {slot:0,generation:0}).is_some() || n==0);
    }
}

#[test]
#[ignore = "CONT28 R&D-only same I64/Bool/Text direct-ID physical mutation: row Arc vs page-local SoA"]
fn rnd_cont28_page_local_soa_matched_mutation_benchmark() {
    let rounds=std::env::var("CONT28_ROUNDS").ok().and_then(|x|x.parse::<usize>().ok()).unwrap_or(11);
    for n in [1000_usize,10_000,20_000,100_000] {
        let data=make_native(n,true);
        let mut rows=Arc::new(SlotNativeTyped::from_relation(&data).unwrap());
        let mut soa=Arc::new(SlotNativeSoA::from_native(&data).unwrap());
        eprintln!("CONT28_SOA_STATIC|n={n}|typed_slot_size={}|value_size={}|soa_page_size={}|soa_page_headers_bytes={}",
            std::mem::size_of::<TypedSlot>(),std::mem::size_of::<Value>(),std::mem::size_of::<SoAPage>(),soa.values.estimated_min_header_bytes());
        for round in 0..rounds {
            let mut nanos=[0_u128;2];
            for step in 0..300usize {
                let offset=(round*300+step)*7919+11;
                let id=rows.ordered_physical_ids().nth(offset%n).unwrap().unwrap();
                let value=(100_000+round*300+step) as i64;
                let text=format!("v{value}");
                for which in if (round+step)%2==0 {[0,1]}else{[1,0]} {
                    if which==0 {
                        let mut next=rows.clone();
                        let t=Instant::now();
                        let s=Arc::make_mut(&mut next);
                        s.remove_id(id).unwrap();
                        let fresh=s.push_row(&value_row(value,true)).unwrap();
                        nanos[0]+=t.elapsed().as_nanos();
                        rows=next;
                        black_box(fresh);
                    } else {
                        let mut next=soa.clone();
                        let t=Instant::now();
                        let s=Arc::make_mut(&mut next);
                        s.remove(id).unwrap();
                        let fresh=s.insert((value,value%2==0,text.as_str()));
                        nanos[1]+=t.elapsed().as_nanos();
                        soa=next;
                        black_box(fresh);
                    }
                }
            }
            assert_eq!(rows.live,soa.live);
            eprintln!("CONT28_SOA_AB|n={n}|round={round}|row_arc_us={:.3}|soa_us={:.3}",
                nanos[0] as f64/300_000.0,nanos[1] as f64/300_000.0);
        }
    }
}
