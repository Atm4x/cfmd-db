// CONT26 opt-in R&D only: an actual native-column, dense-position, logical-order
// physical brick. It is evaluated against InstalledRelation under identical inputs.
// It must not be represented as a complete PhysicalStore/durable replacement.
// No CanonicalRowKey or schema encoding is consulted inside this brick.
use super::*;
use std::{array, hint::black_box, ops::Index, sync::Arc, time::Instant};

const PAGE: usize = 32;
const GROUP: usize = 64;

#[derive(Clone, Debug)]
struct PhysicalPageGroup<T: Clone> {
    pages: [Option<Arc<Vec<T>>>; GROUP],
}

#[derive(Clone, Debug)]
struct SegmentedNativeVec<T: Clone> {
    segments: Arc<Vec<Arc<PhysicalPageGroup<T>>>>,
    len: usize,
}

impl<T: Clone> SegmentedNativeVec<T> {
    fn empty() -> Self { Self { segments: Arc::new(Vec::new()), len: 0 } }
    fn from_vec(src: Vec<T>) -> Self {
        let len = src.len();
        let mut groups = Vec::<Arc<PhysicalPageGroup<T>>>::new();
        let mut pages = src.into_iter();
        loop {
            let next: Vec<T> = pages.by_ref().take(PAGE).collect();
            if next.is_empty() { break; }
            let page_index = groups.len() * GROUP;
            let _ = page_index;
            if groups.last().is_none_or(|group| group.pages[GROUP - 1].is_some()) {
                groups.push(Arc::new(PhysicalPageGroup { pages: array::from_fn(|_| None) }));
            }
            let group = Arc::make_mut(groups.last_mut().unwrap());
            let index = group.pages.iter().position(Option::is_none).unwrap();
            group.pages[index] = Some(Arc::new(next));
        }
        Self { segments: Arc::new(groups), len }
    }
    fn len(&self) -> usize { self.len }
    fn get(&self, index: usize) -> Option<&T> {
        if index >= self.len { return None; }
        let p = index / PAGE;
        self.segments.get(p / GROUP)? .pages[p % GROUP].as_ref()?.get(index % PAGE)
    }
    fn page_mut(&mut self, page_idx: usize) -> &mut Vec<T> {
        let group_idx = page_idx / GROUP;
        let groups = Arc::make_mut(&mut self.segments);
        while groups.len() <= group_idx {
            groups.push(Arc::new(PhysicalPageGroup { pages: array::from_fn(|_| None) }));
        }
        let group = Arc::make_mut(&mut groups[group_idx]);
        Arc::make_mut(group.pages[page_idx % GROUP].get_or_insert_with(|| Arc::new(Vec::with_capacity(PAGE))))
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
        let value = self.page_mut(index / PAGE).pop().unwrap();
        self.len -= 1;
        Some(value)
    }
    fn swap_remove(&mut self, index: usize) -> T {
        assert!(index < self.len);
        if index == self.len - 1 { return self.pop().unwrap(); }
        let old = self.get(index).unwrap().clone();
        let last = self.pop().unwrap();
        self.set(index, last);
        old
    }
}
impl<T: Clone> Index<usize> for SegmentedNativeVec<T> {
    type Output = T;
    fn index(&self, index: usize) -> &T { self.get(index).expect("valid segmented physical index") }
}

#[derive(Debug, Clone)]
struct SegmentedInstalledRelation {
    // The EXACT SAME native data implementation as InstalledRelation, including
    // arbitrary supported typed NativeColumn encodings, not opaque demo bytes.
    data: NativeRelation,
    row_ids: SegmentedNativeVec<PhysicalRowId>,
    slots: SegmentedNativeVec<PhysicalRowSlot>,
    free_slots: SegmentedNativeVec<usize>,
    logical_head: Option<PhysicalRowId>,
    logical_tail: Option<PhysicalRowId>,
    scan_order_is_physical: bool,
}

impl SegmentedInstalledRelation {
    fn new(data: NativeRelation) -> Self {
        let n = native_relation::native_row_count(&data);
        let mut slots = Vec::with_capacity(n);
        let mut ids = Vec::with_capacity(n);
        for index in 0..n {
            let id = PhysicalRowId { slot: index, generation: 0 };
            ids.push(id);
            slots.push(PhysicalRowSlot {
                generation: 0,
                position: Some(index),
                previous: index.checked_sub(1).map(|slot| PhysicalRowId { slot, generation: 0 }),
                next: (index + 1 < n).then_some(PhysicalRowId { slot: index + 1, generation: 0 }),
            });
        }
        Self {
            data, row_ids: SegmentedNativeVec::from_vec(ids),
            slots: SegmentedNativeVec::from_vec(slots), free_slots: SegmentedNativeVec::empty(),
            logical_head: (n > 0).then_some(PhysicalRowId { slot: 0, generation: 0 }),
            logical_tail: n.checked_sub(1).map(|slot| PhysicalRowId { slot, generation: 0 }),
            scan_order_is_physical: true,
        }
    }
    fn row_id_at(&self, index: usize) -> Result<PhysicalRowId, PhysicalExecutionError> {
        self.row_ids.get(index).copied().ok_or(PhysicalExecutionError::ColumnShapeMismatch)
    }
    fn position(&self, id: PhysicalRowId) -> Option<usize> {
        let slot = self.slots.get(id.slot)?;
        (slot.generation == id.generation).then_some(slot.position).flatten()
    }
    fn remove_row(&mut self, index: usize) -> Result<PhysicalRowId, PhysicalExecutionError> {
        let id = self.row_id_at(index)?;
        let slot = self.slots.get(id.slot).ok_or(PhysicalExecutionError::ColumnShapeMismatch)?.clone();
        if slot.generation != id.generation || slot.position != Some(index) {
            return Err(RelQueryError::InconsistentIncrementalDelta.into());
        }
        let next_generation = slot.generation.checked_add(1)
            .ok_or(PhysicalExecutionError::HandleGenerationExhausted)?;
        native_relation::remove_native_row(&mut self.data, index)?;
        self.row_ids.swap_remove(index);
        self.scan_order_is_physical = false;
        if let Some(moved_id) = self.row_ids.get(index).copied() {
            let mut moved = self.slots[moved_id.slot].clone();
            moved.position = Some(index);
            self.slots.set(moved_id.slot, moved);
        }
        if let Some(prev) = slot.previous {
            let mut prev_slot = self.slots[prev.slot].clone();
            prev_slot.next = slot.next;
            self.slots.set(prev.slot, prev_slot);
        } else { self.logical_head = slot.next; }
        if let Some(next) = slot.next {
            let mut next_slot = self.slots[next.slot].clone();
            next_slot.previous = slot.previous;
            self.slots.set(next.slot, next_slot);
        } else { self.logical_tail = slot.previous; }
        self.slots.set(id.slot, PhysicalRowSlot {
            generation: next_generation, position: None, previous: None, next: None,
        });
        self.free_slots.push(id.slot);
        Ok(id)
    }
    fn push_row(&mut self, row: &kernel_query::Row) -> Result<PhysicalRowId, PhysicalExecutionError> {
        // Native mutator is byte/encoding agnostic with respect to semantic Γ.
        native_relation::push_native_row(&mut self.data, row)?;
        let position = self.row_ids.len();
        let id = if let Some(slot_idx) = self.free_slots.pop() {
            let mut slot = self.slots[slot_idx].clone();
            let id = PhysicalRowId { slot: slot_idx, generation: slot.generation };
            slot.position = Some(position);
            slot.previous = self.logical_tail;
            slot.next = None;
            self.slots.set(slot_idx, slot);
            id
        } else {
            let id = PhysicalRowId { slot: self.slots.len(), generation: 0 };
            self.slots.push(PhysicalRowSlot {
                generation: 0, position: Some(position), previous: self.logical_tail, next: None,
            });
            id
        };
        if let Some(prev) = self.logical_tail {
            let mut slot = self.slots[prev.slot].clone();
            slot.next = Some(id);
            self.slots.set(prev.slot, slot);
        } else { self.logical_head = Some(id); }
        self.logical_tail = Some(id);
        self.row_ids.push(id);
        Ok(id)
    }
    fn scan_positions(&self) -> Vec<usize> {
        if self.scan_order_is_physical { return (0..self.row_ids.len()).collect(); }
        let mut out = Vec::with_capacity(self.row_ids.len());
        let mut current = self.logical_head;
        while let Some(id) = current {
            let slot = &self.slots[id.slot];
            if slot.generation != id.generation { break; }
            out.push(slot.position.expect("valid live logical row"));
            current = slot.next;
        }
        out
    }
}

fn typed_i64(n: usize) -> NativeRelation {
    NativeRelation::typed_columnar(vec![NativeColumn::I64((0..n as i64).collect::<Vec<_>>().into())]).unwrap()
}

#[test]
fn rnd_cont26_segmented_native_differential_snapshots_order_generation() {
    for n in [0_usize, 1, 2, 31, 32, 33, 63, 64, 65, 1_000] {
        let mut baseline = Arc::new(InstalledRelation::new(typed_i64(n)));
        let mut candidate = Arc::new(SegmentedInstalledRelation::new(typed_i64(n)));
        let mut seed = 0xC0FFEE_u64 ^ n as u64;
        for step in 0..4096_usize {
            seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17;
            let src_b = baseline.clone();
            let src_c = candidate.clone();
            let mut next_b = baseline.clone();
            let mut next_c = candidate.clone();
            let b = Arc::make_mut(&mut next_b);
            let c = Arc::make_mut(&mut next_c);
            if b.row_ids.len() > 0 && (seed & 3) != 0 {
                let pos = (seed as usize) % b.row_ids.len();
                let id = b.row_id_at(pos).unwrap();
                assert_eq!(Some(pos), c.position(id));
                assert_eq!(b.remove_row(pos).unwrap(), c.remove_row(pos).unwrap());
                assert!(c.position(id).is_none());
            }
            let row = vec![Value::I64(step as i64 + 100_000)];
            assert_eq!(b.push_row(&row).unwrap(), c.push_row(&row).unwrap());
            if step % 97 == 0 || n <= 2 {
                assert_eq!(b.row_ids.len(), c.row_ids.len());
                assert_eq!(b.free_slots.len(), c.free_slots.len());
                assert_eq!(b.slots.len(), c.slots.len());
                for pos in 0..b.row_ids.len() {
                    let id = b.row_id_at(pos).unwrap();
                    assert_eq!(id, c.row_id_at(pos).unwrap());
                    assert_eq!(b.position(id), c.position(id));
                    assert_eq!(native_relation::materialize_native_row(&b.data, pos).unwrap(), native_relation::materialize_native_row(&c.data, pos).unwrap());
                }
                assert_eq!(b.scan_positions().collect::<Vec<_>>(), c.scan_positions());
                assert_eq!(src_b.row_ids.len(), src_c.row_ids.len());
                for pos in 0..src_b.row_ids.len().min(4) {
                    assert_eq!(src_b.row_id_at(pos).unwrap(), src_c.row_id_at(pos).unwrap());
                }
            }
            baseline = next_b;
            candidate = next_c;
        }
    }
}

#[test]
#[ignore = "paired release native equivalent benchmark; run explicitly"]
fn rnd_cont26_native_equivalent_paired_benchmark() {
    let rounds = std::env::var("CONT26_ROUNDS").ok().and_then(|v| v.parse().ok()).unwrap_or(9);
    let operations = std::env::var("CONT26_OPS").ok().and_then(|v| v.parse().ok()).unwrap_or(1500);
    for n in [1_000_usize, 10_000, 20_000, 100_000] {
        for round in 0..rounds {
            let mut baseline = Arc::new(InstalledRelation::new(typed_i64(n)));
            let mut candidate = Arc::new(SegmentedInstalledRelation::new(typed_i64(n)));
            let mut elapsed = [0_u128; 2];
            for step in 0..operations {
                let pos = (step * 7919 + 11 + round) % n;
                let row = vec![Value::I64((step + round * operations) as i64)];
                let order = if (step + round) % 2 == 0 { [0, 1] } else { [1, 0] };
                for variant in order {
                    if variant == 0 {
                        let mut next = baseline.clone();
                        let begin = Instant::now();
                        let rel = Arc::make_mut(&mut next);
                        let id = rel.remove_row(pos).unwrap();
                        let inserted = rel.push_row(&row).unwrap();
                        black_box((id, inserted));
                        elapsed[0] += begin.elapsed().as_nanos();
                        baseline = next;
                    } else {
                        let mut next = candidate.clone();
                        let begin = Instant::now();
                        let rel = Arc::make_mut(&mut next);
                        let id = rel.remove_row(pos).unwrap();
                        let inserted = rel.push_row(&row).unwrap();
                        black_box((id, inserted));
                        elapsed[1] += begin.elapsed().as_nanos();
                        candidate = next;
                    }
                }
            }
            assert_eq!(baseline.row_ids.len(), candidate.row_ids.len());
            assert_eq!(baseline.logical_head, candidate.logical_head);
            assert_eq!(baseline.logical_tail, candidate.logical_tail);
            eprintln!("CONT26_NATIVE_MATCH|n={n}|round={round}|baseline_us={:.6}|segmented_us={:.6}|ops={operations}", elapsed[0] as f64 / operations as f64 / 1000.0, elapsed[1] as f64 / operations as f64 / 1000.0);
        }
    }
}

// NEXT FIRST-PRINCIPLES PHYSICAL BRICK: abolish dense-position authority inside
// the native payload carrier for a physical-ID addressed workload. This is an
// I64-typed physical layout, not a universal replacement for arbitrary schema.
// The physical slot still has no equivalence, Γ or schema-encoding authority.
#[derive(Clone, Debug)]
struct TypedI64Slot {
    generation: u64,
    value: Option<i64>,
    previous: Option<PhysicalRowId>,
    next: Option<PhysicalRowId>,
}
#[derive(Clone, Debug)]
struct SlotNativeI64 {
    slots: SegmentedNativeVec<TypedI64Slot>,
    free: SegmentedNativeVec<usize>,
    head: Option<PhysicalRowId>,
    tail: Option<PhysicalRowId>,
    live: usize,
}
impl SlotNativeI64 {
    fn seeded(n: usize) -> Self {
        let slots: Vec<_> = (0..n).map(|i| TypedI64Slot {
            generation: 0, value: Some(i as i64),
            previous: i.checked_sub(1).map(|slot| PhysicalRowId { slot, generation: 0 }),
            next: (i+1 < n).then_some(PhysicalRowId { slot: i+1, generation: 0 }),
        }).collect();
        Self {
            slots: SegmentedNativeVec::from_vec(slots),
            free: SegmentedNativeVec::empty(),
            head: (n > 0).then_some(PhysicalRowId { slot: 0, generation: 0 }),
            tail: n.checked_sub(1).map(|slot| PhysicalRowId { slot, generation: 0 }),
            live: n,
        }
    }
    fn get(&self, id: PhysicalRowId) -> Option<i64> {
        let slot = self.slots.get(id.slot)?;
        (slot.generation == id.generation).then_some(slot.value).flatten()
    }
    fn remove_id(&mut self, id: PhysicalRowId) -> Result<i64, PhysicalExecutionError> {
        let slot = self.slots.get(id.slot).ok_or(RelQueryError::InconsistentIncrementalDelta)?.clone();
        let Some(value) = (slot.generation == id.generation).then_some(slot.value).flatten() else {
            return Err(RelQueryError::InconsistentIncrementalDelta.into());
        };
        let generation = slot.generation.checked_add(1)
            .ok_or(PhysicalExecutionError::HandleGenerationExhausted)?;
        if let Some(prev) = slot.previous {
            let mut s = self.slots[prev.slot].clone();
            s.next = slot.next;
            self.slots.set(prev.slot, s);
        } else { self.head = slot.next; }
        if let Some(next) = slot.next {
            let mut s = self.slots[next.slot].clone();
            s.previous = slot.previous;
            self.slots.set(next.slot, s);
        } else { self.tail = slot.previous; }
        self.slots.set(id.slot, TypedI64Slot {
            generation, value: None, previous: None, next: None,
        });
        self.free.push(id.slot);
        self.live -= 1;
        Ok(value)
    }
    fn push_i64(&mut self, value: i64) -> PhysicalRowId {
        let id = if let Some(slot) = self.free.pop() {
            let entry = self.slots[slot].clone();
            let id = PhysicalRowId { slot, generation: entry.generation };
            self.slots.set(slot, TypedI64Slot {
                generation: id.generation, value: Some(value),
                previous: self.tail, next: None,
            });
            id
        } else {
            let id = PhysicalRowId { slot: self.slots.len(), generation: 0 };
            self.slots.push(TypedI64Slot {
                generation: 0, value: Some(value), previous: self.tail, next: None,
            });
            id
        };
        if let Some(prev) = self.tail {
            let mut s = self.slots[prev.slot].clone();
            s.next = Some(id);
            self.slots.set(prev.slot, s);
        } else { self.head = Some(id); }
        self.tail = Some(id);
        self.live += 1;
        id
    }
    fn ordered_pairs(&self) -> Vec<(PhysicalRowId,i64)> {
        let mut result = Vec::with_capacity(self.live);
        let mut id = self.head;
        while let Some(key) = id {
            let slot = &self.slots[key.slot];
            assert_eq!(key.generation, slot.generation);
            result.push((key, slot.value.expect("live physical slot")));
            id = slot.next;
            assert!(result.len() <= self.live);
        }
        result
    }
}

#[test]
fn rnd_cont26_slot_native_has_exact_logical_order_and_generation() {
    for n in [0_usize, 1, 31, 32, 33, 1000] {
        let mut baseline = Arc::new(InstalledRelation::new(typed_i64(n)));
        let mut slot = Arc::new(SlotNativeI64::seeded(n));
        for step in 0..4096_usize {
            let pos = if baseline.row_ids.is_empty() { None } else {
                Some(step.wrapping_mul(7919).wrapping_add(11) % baseline.row_ids.len())
            };
            let mut b_new = baseline.clone();
            let mut s_new = slot.clone();
            let b = Arc::make_mut(&mut b_new);
            let s = Arc::make_mut(&mut s_new);
            if let Some(pos) = pos {
                let id = b.row_id_at(pos).unwrap();
                let old = native_relation::materialize_native_row(&b.data, pos).unwrap();
                assert_eq!(s.remove_id(id).unwrap(), match old[0] { Value::I64(v) => v, _ => panic!() });
                assert_eq!(b.remove_row(pos).unwrap(), id);
                assert_eq!(s.get(id), None);
            }
            let value = i64::try_from(step+100_000).unwrap();
            let physical = b.push_row(&vec![Value::I64(value)]).unwrap();
            assert_eq!(s.push_i64(value), physical);
            if step % 73 == 0 || n < 2 {
                let old_order: Vec<_> = b.scan_positions().map(|pos| {
                    let id = b.row_id_at(pos).unwrap();
                    let row = native_relation::materialize_native_row(&b.data, pos).unwrap();
                    (id, match row[0] { Value::I64(v) => v, _ => unreachable!() })
                }).collect();
                assert_eq!(old_order, s.ordered_pairs());
                assert_eq!(b.row_ids.len(), s.live);
                assert_eq!(baseline.row_ids.len(), slot.live);
            }
            baseline = b_new;
            slot = s_new;
        }
    }
}

#[test]
#[ignore = "R&D only: different layout family, I64-typed physical-ID workload"]
fn rnd_cont26_slot_native_vs_dense_physical_matched() {
    let rounds = std::env::var("CONT26_ROUNDS").ok().and_then(|v| v.parse().ok()).unwrap_or(9);
    let operations = std::env::var("CONT26_OPS").ok().and_then(|v| v.parse().ok()).unwrap_or(1500);
    for n in [1_000_usize, 10_000, 20_000, 100_000] {
        for round in 0..rounds {
            let mut baseline = Arc::new(InstalledRelation::new(typed_i64(n)));
            let mut candidate = Arc::new(SlotNativeI64::seeded(n));
            let mut timings = [0_u128; 2];
            for step in 0..operations {
                let pos = (step * 7919 + 11 + round) % n;
                let id = baseline.row_id_at(pos).unwrap();
                assert!(candidate.get(id).is_some());
                let value = (step + round * operations + 100_000) as i64;
                let order = if (step + round) & 1 == 0 { [0, 1] } else { [1, 0] };
                for kind in order {
                    if kind == 0 {
                        let mut next = baseline.clone();
                        let started = Instant::now();
                        let b = Arc::make_mut(&mut next);
                        let p = b.position(id).unwrap();
                        b.remove_row(p).unwrap();
                        let insert = b.push_row(&vec![Value::I64(value)]).unwrap();
                        timings[0] += started.elapsed().as_nanos();
                        black_box(insert);
                        baseline = next;
                    } else {
                        let mut next = candidate.clone();
                        let started = Instant::now();
                        let c = Arc::make_mut(&mut next);
                        c.remove_id(id).unwrap();
                        let insert = c.push_i64(value);
                        timings[1] += started.elapsed().as_nanos();
                        black_box(insert);
                        candidate = next;
                    }
                }
            }
            assert_eq!(baseline.row_ids.len(), candidate.live);
            assert_eq!(baseline.logical_head, candidate.head);
            assert_eq!(baseline.logical_tail, candidate.tail);
            eprintln!("CONT26_SLOT_NATIVE|n={n}|round={round}|dense_us={:.6}|slot_us={:.6}|ops={operations}", timings[0] as f64 / operations as f64 / 1000.0, timings[1] as f64 / operations as f64 / 1000.0);
        }
    }
}

// Real typed-column differential: the segmented index must not alter the
// native storage's representation, typed values, physical positions or
// scan-order. Typed encoding is independent of Γ/semantic equivalences.
#[test]
fn rnd_cont26_mixed_native_types_and_snapshot_parity() {
    let n = 173usize;
    let make = || NativeRelation::typed_columnar(vec![
        NativeColumn::I64((0..n as i64).collect::<Vec<_>>().into()),
        NativeColumn::Bool((0..n).map(|x| x % 2 == 0).collect::<Vec<_>>().into()),
        NativeColumn::Text((0..n).map(|x| format!("payload-{x}")).collect::<Vec<_>>().into_iter().map(kernel_model::PayloadText::from).collect::<Vec<_>>().into()),
    ]).unwrap();
    let mut base = Arc::new(InstalledRelation::new(make()));
    let mut new = Arc::new(SegmentedInstalledRelation::new(make()));
    let first_b = base.clone();
    let first_n = new.clone();
    for step in 0..2015_usize {
        let mut bnext = base.clone();
        let mut nnext = new.clone();
        let b = Arc::make_mut(&mut bnext);
        let c = Arc::make_mut(&mut nnext);
        if step % 5 != 0 {
            let position = (step * 127 + 7) % b.row_ids.len();
            assert_eq!(b.remove_row(position).unwrap(), c.remove_row(position).unwrap());
        }
        let row = vec![Value::I64(step as i64 + 50_000), Value::Bool(step % 2 == 0), Value::Text(format!("added-{step}").into())];
        assert_eq!(b.push_row(&row).unwrap(), c.push_row(&row).unwrap());
        if step % 61 == 0 {
            assert_eq!(b.row_ids.len(), c.row_ids.len());
            for p in 0..b.row_ids.len() {
                assert_eq!(b.row_id_at(p).unwrap(), c.row_id_at(p).unwrap());
                assert_eq!(native_relation::materialize_native_row(&b.data, p).unwrap(), native_relation::materialize_native_row(&c.data, p).unwrap());
            }
            assert_eq!(b.scan_positions().collect::<Vec<_>>(), c.scan_positions());
            for p in 0..n {
                assert_eq!(first_b.row_id_at(p).unwrap(), first_n.row_id_at(p).unwrap());
                assert_eq!(native_relation::materialize_native_row(&first_b.data, p).unwrap(), native_relation::materialize_native_row(&first_n.data, p).unwrap());
            }
        }
        base = bnext; new = nnext;
    }
}

// Diagnostic-only isolated NATIVE COLUMN mutation contribution. This is not
// an equal operation to InstalledRelation: it does not update physical IDs or
// linked logical order. It establishes a lower physical cost substage.
#[test]
#[ignore = "release diagnostic of NativeRelation data only"]
fn rnd_cont26_native_column_component_benchmark() {
    let rounds = 9usize;
    for n in [1_000_usize, 10_000, 20_000, 100_000] {
        for repeat in 0..rounds {
            let mut data = Arc::new(typed_i64(n));
            let mut elapsed_ns = 0_u128;
            for step in 0..1500_usize {
                let mut next = data.clone();
                let pos = (step * 7919 + 11 + repeat) % n;
                let row = vec![Value::I64(step as i64)];
                let start = Instant::now();
                let m = Arc::make_mut(&mut next);
                native_relation::remove_native_row(m, pos).unwrap();
                native_relation::push_native_row(m, &row).unwrap();
                elapsed_ns += start.elapsed().as_nanos();
                data = next;
            }
            eprintln!("CONT26_NATIVE_COLUMN|n={n}|round={repeat}|column_us={:.6}", elapsed_ns as f64 / 1500.0 / 1000.0);
        }
    }
}

// Physical admission and publication have independent source-root identity;
// neither a revision counter alone nor a stale generation suffices.
struct PreparedSlotPhysicalTransition {
    source: Arc<SlotNativeI64>,
    target: Arc<SlotNativeI64>,
    removed: PhysicalRowId,
    inserted: PhysicalRowId,
}
fn prepare_slot_physical(
    source: &Arc<SlotNativeI64>,
    removed: PhysicalRowId,
    new_value: i64,
) -> Result<PreparedSlotPhysicalTransition, PhysicalExecutionError> {
    let mut target = (**source).clone();
    target.remove_id(removed)?;
    let inserted = target.push_i64(new_value);
    Ok(PreparedSlotPhysicalTransition {
        source: Arc::clone(source), target: Arc::new(target), removed, inserted,
    })
}
fn publish_slot_physical(
    current: &Arc<SlotNativeI64>,
    prepared: PreparedSlotPhysicalTransition,
) -> Result<Arc<SlotNativeI64>, &'static str> {
    if !Arc::ptr_eq(current, &prepared.source) { return Err("stale physical source root"); }
    if current.get(prepared.removed).is_none() { return Err("stale physical generation"); }
    if prepared.target.get(prepared.inserted).is_none() { return Err("invalid physical receipt"); }
    Ok(prepared.target)
}

#[test]
fn rnd_cont26_source_bound_physical_receipt_rejects_stale_publication() {
    let source = Arc::new(SlotNativeI64::seeded(10));
    let id = PhysicalRowId { slot: 3, generation: 0 };
    let before = source.get(id);
    let p1 = prepare_slot_physical(&source, id, 111).unwrap();
    let p2 = prepare_slot_physical(&source, id, 222).unwrap();
    let published = publish_slot_physical(&source, p1).unwrap();
    assert!(publish_slot_physical(&published, p2).is_err());
    assert_eq!(source.get(id), before);
    assert_eq!(published.get(id), None);
    assert_eq!(published.get(PhysicalRowId { slot: 3, generation: 1 }), Some(111));
    assert!(prepare_slot_physical(&published, id, 333).is_err());
    let other_source = Arc::new((*source).clone());
    let stale_same_values = prepare_slot_physical(&source, id, 444).unwrap();
    assert!(publish_slot_physical(&other_source, stale_same_values).is_err());
}

#[test]
#[ignore = "read/scan tradeoff for I64 typed slot-native physical representation"]
fn rnd_cont26_native_read_scan_matched() {
    let rounds = 7;
    for n in [1_000_usize, 10_000, 20_000, 100_000] {
        let baseline = InstalledRelation::new(typed_i64(n));
        let slot = SlotNativeI64::seeded(n);
        for round in 0..rounds {
            let mut nanos = [0_u128; 4];
            for step in 0..20_000_usize {
                let id = PhysicalRowId { slot: (step * 7919 + round * 131) % n, generation: 0 };
                let before = Instant::now();
                let pos = baseline.position(id).unwrap();
                let original = native_relation::materialize_native_row(&baseline.data, pos).unwrap();
                nanos[0] += before.elapsed().as_nanos();
                let before = Instant::now();
                let native = slot.get(id).unwrap();
                nanos[1] += before.elapsed().as_nanos();
                assert_eq!(original[0], Value::I64(native));
                black_box((original,native));
            }
            for _ in 0..5 {
                let before = Instant::now();
                let mut sum = 0_i64;
                for pos in baseline.scan_positions() {
                    if let Value::I64(v) = native_relation::materialize_native_row(&baseline.data, pos).unwrap()[0] { sum += v; }
                }
                nanos[2] += before.elapsed().as_nanos();
                black_box(sum);
                let before = Instant::now();
                let mut sum2 = 0_i64;
                let mut current = slot.head;
                while let Some(id) = current {
                    let entry = &slot.slots[id.slot];
                    sum2 += entry.value.unwrap();
                    current = entry.next;
                }
                nanos[3] += before.elapsed().as_nanos();
                assert_eq!(sum, sum2);
                black_box(sum2);
            }
            eprintln!("CONT26_READ_SCAN|n={n}|round={round}|point_baseline_ns={:.3}|point_slot_ns={:.3}|scan_base_us={:.3}|scan_slot_us={:.3}", nanos[0] as f64 / 20_000.0, nanos[1] as f64 / 20_000.0, nanos[2] as f64 / 5.0 / 1000.0, nanos[3] as f64 / 5.0 / 1000.0);
        }
    }
}

// Source-bound transaction shell common to BOTH native physical representations.
// It demonstrates atomic prepare/publish without placing semantic equivalence
// or schema encoding inside the physical brick. Admission of the logical-to-
// physical map and WAL recovery is NOT implemented in this test-only shell.
trait PhysicalNativeBrick: Clone {
    fn physical_id_at(&self, position: usize) -> PhysicalRowId;
    fn remove_position(&mut self, position: usize) -> PhysicalRowId;
    fn insert_i64(&mut self, value: i64) -> PhysicalRowId;
}
impl PhysicalNativeBrick for InstalledRelation {
    fn physical_id_at(&self, position: usize) -> PhysicalRowId { self.row_id_at(position).unwrap() }
    fn remove_position(&mut self, position: usize) -> PhysicalRowId { self.remove_row(position).unwrap() }
    fn insert_i64(&mut self, value: i64) -> PhysicalRowId {
        self.push_row(&vec![Value::I64(value)]).unwrap()
    }
}
impl PhysicalNativeBrick for SegmentedInstalledRelation {
    fn physical_id_at(&self, position: usize) -> PhysicalRowId { self.row_id_at(position).unwrap() }
    fn remove_position(&mut self, position: usize) -> PhysicalRowId { self.remove_row(position).unwrap() }
    fn insert_i64(&mut self, value: i64) -> PhysicalRowId {
        self.push_row(&vec![Value::I64(value)]).unwrap()
    }
}
#[derive(Clone)]
struct PhysicalRevision<R> { generation: u64, root: Arc<R> }
struct PreparedPhysical<R> {
    source_generation: u64,
    source_root: Arc<R>,
    target_root: Arc<R>,
    removed: PhysicalRowId,
    inserted: PhysicalRowId,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AdmissionError { Stale, WrongRow, Exhausted }
impl<R: PhysicalNativeBrick> PhysicalRevision<R> {
    fn prepare(&self, position: usize, exact_source: PhysicalRowId, value: i64)
        -> Result<PreparedPhysical<R>, AdmissionError> {
        if self.root.physical_id_at(position) != exact_source { return Err(AdmissionError::WrongRow); }
        let target_generation = self.generation.checked_add(1).ok_or(AdmissionError::Exhausted)?;
        let mut successor = self.root.clone();
        let writable = Arc::make_mut(&mut successor);
        let removed = writable.remove_position(position);
        if removed != exact_source { return Err(AdmissionError::WrongRow); }
        let inserted = writable.insert_i64(value);
        let _ = target_generation;
        Ok(PreparedPhysical {
            source_generation: self.generation,
            source_root: self.root.clone(),
            target_root: successor, removed, inserted,
        })
    }
    fn publish(&mut self, pending: PreparedPhysical<R>) -> Result<(PhysicalRowId, PhysicalRowId), AdmissionError> {
        if self.generation != pending.source_generation || !Arc::ptr_eq(&self.root, &pending.source_root) {
            return Err(AdmissionError::Stale);
        }
        self.generation += 1;
        self.root = pending.target_root;
        Ok((pending.removed, pending.inserted))
    }
}
#[test]
fn rnd_cont26_source_bound_prepare_publish_and_rollback_for_both_native_bricks() {
    fn trial<R: PhysicalNativeBrick>(relation: R) {
        let mut current = PhysicalRevision { generation: 0, root: Arc::new(relation) };
        let old = current.clone();
        let id = current.root.physical_id_at(7);
        let candidate = current.prepare(7, id, 99).unwrap();
        assert_eq!(current.generation, 0);
        assert!(current.root.physical_id_at(7) == id);
        let aborted = current.prepare(7, id, 400).unwrap();
        drop(aborted);
        let receipt = current.publish(candidate).unwrap();
        assert_eq!(receipt.0, id);
        assert_eq!(current.generation, 1);
        assert_eq!(old.generation, 0);
        assert_eq!(old.root.physical_id_at(7), id);
        assert_eq!(current.prepare(7, id, 100).err(), Some(AdmissionError::WrongRow));
        let next_id = current.root.physical_id_at(7);
        let mut stranger = current.clone();
        stranger.root = Arc::new((*stranger.root).clone());
        let next = current.prepare(7, next_id, 777).unwrap();
        assert_eq!(stranger.publish(next).err(), Some(AdmissionError::Stale));
    }
    trial(InstalledRelation::new(typed_i64(29)));
    trial(SegmentedInstalledRelation::new(typed_i64(29)));
}

#[test]
#[ignore = "physical prepare+publish boundary comparison without semantic adapter/durability"]
fn rnd_cont26_paired_source_bound_publish_benchmark() {
    for n in [1_000usize, 10_000, 20_000, 100_000] {
        for round in 0..11usize {
            let mut old = PhysicalRevision { generation: 0, root: Arc::new(InstalledRelation::new(typed_i64(n))) };
            let mut candidate = PhysicalRevision { generation: 0, root: Arc::new(SegmentedInstalledRelation::new(typed_i64(n))) };
            let mut elapsed = [0_u128; 2];
            for step in 0..1400usize {
                let pos = (step * 7919 + round + 11) % n;
                let value = i64::try_from(step).unwrap();
                let order = if (step + round) & 1 == 0 { [0, 1] } else { [1, 0] };
                for variant in order {
                    if variant == 0 {
                        let id = old.root.physical_id_at(pos);
                        let start = Instant::now();
                        let pending = old.prepare(pos, id, value).unwrap();
                        black_box(old.publish(pending).unwrap());
                        elapsed[0] += start.elapsed().as_nanos();
                    } else {
                        let id = candidate.root.physical_id_at(pos);
                        let start = Instant::now();
                        let pending = candidate.prepare(pos, id, value).unwrap();
                        black_box(candidate.publish(pending).unwrap());
                        elapsed[1] += start.elapsed().as_nanos();
                    }
                }
            }
            eprintln!("CONT26_PUBLISHED|n={n}|round={round}|base_us={:.6}|candidate_us={:.6}|ops=1400", elapsed[0] as f64 / 1400000.0, elapsed[1] as f64 / 1400000.0);
        }
    }
}

// Countercheck: a dense native typed column supports a highly favorable
// contiguous scalar scan. Do NOT replace it based solely on row-materialization
// scan benchmarks, which include a Vec<Value> allocation per row.
#[test]
#[ignore = "countercheck direct typed column scan against physical-slot linked scan"]
fn rnd_cont26_direct_typed_scalar_scan_countercheck() {
    for n in [1_000_usize, 10_000, 20_000, 100_000] {
        let dense = InstalledRelation::new(typed_i64(n));
        let slot = SlotNativeI64::seeded(n);
        for repeat in 0..7 {
            let mut dense_ns = 0_u128;
            let mut slot_ns = 0_u128;
            for _ in 0..20 {
                let started = Instant::now();
                let mut sum = 0_i64;
                if let NativeRelation::TypedColumnar { columns, .. } = &dense.data {
                    if let NativeColumn::I64(values) = &columns[0] {
                        for p in dense.scan_positions() { sum += values[p]; }
                    } else { panic!("unexpected type"); }
                } else { panic!("unexpected storage"); }
                dense_ns += started.elapsed().as_nanos();
                black_box(sum);
                let started = Instant::now();
                let mut sum2 = 0_i64;
                let mut id = slot.head;
                while let Some(k) = id {
                    let s = &slot.slots[k.slot];
                    sum2 += s.value.unwrap();
                    id = s.next;
                }
                slot_ns += started.elapsed().as_nanos();
                assert_eq!(sum, sum2);
                black_box(sum2);
            }
            eprintln!("CONT26_TYPED_SCAN|n={n}|round={repeat}|dense_us={:.3}|slot_us={:.3}", dense_ns as f64/20.0/1000.0, slot_ns as f64/20.0/1000.0);
        }
    }
}
