use super::{RelDifferentialNode, RelDifferentialProgram};
use crate::{
    AggregateSpec, CanonicalRowKey, LinearIslandPredicate, NodeId, OrderDirection,
    PreparedRelGraph, RelExpr, RelQueryError, Row, Value,
};
use kernel_persistent::PersistentOrdMap;
use kernel_schema::{RelationSemantics, SemanticContext};
use kernel_semantics::{CanonicalEqKey, CanonicalOrderKey, SemanticRegistry};
use kernel_types::{SemanticId, StableRowHandle};
use std::cmp::Reverse;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

/// Maximum requested text reads in the existing borrowed matcher. Each
/// ordered leaf compares at most two equal-length peers; finite canonical
/// preparation additionally folds the original raw payload and compares
/// paired keys during private heapsort and its two class-reduction passes.
/// The largest atom bounds either operand of every comparison. The
/// independent canonical result still supplies all equality/ordering proof.
fn cold_borrowed_gamma_text_bound1419(value: &Value) -> Option<usize> {
    fn joined<'a>(
        values: impl IntoIterator<Item = &'a Value>,
        normalizing: bool,
    ) -> Option<(usize, usize)> {
        values
            .into_iter()
            .try_fold((0usize, 0usize), |(payload, work), child| {
                let (bytes, reads) = measure(child, normalizing)?;
                Some((payload.checked_add(bytes)?, work.checked_add(reads)?))
            })
    }
    fn finite(
        values: impl IntoIterator<Item = Option<(usize, usize)>>,
        count: usize,
    ) -> Option<(usize, usize)> {
        let (payload, child_work, max_atom) =
            values
                .into_iter()
                .try_fold((0usize, 0usize, 0usize), |(all, work, max), atom| {
                    let (bytes, reads) = atom?;
                    Some((
                        all.checked_add(bytes)?,
                        work.checked_add(reads)?,
                        max.max(bytes),
                    ))
                })?;
        let probes = if count < 2 {
            0
        } else {
            count
                .checked_mul((usize::BITS - count.leading_zeros()) as usize)?
                .checked_mul(4)?
                .checked_add(count.checked_mul(2)?)?
        };
        let compared = max_atom.checked_mul(2)?.checked_mul(probes)?;
        Some((payload, child_work.checked_add(compared)?))
    }
    fn measure(value: &Value, normalizing: bool) -> Option<(usize, usize)> {
        match value {
            Value::Text(text) => Some((
                text.len(),
                if normalizing {
                    text.len().checked_mul(2)?
                } else {
                    0
                },
            )),
            Value::Product(fields) => joined(fields.values(), normalizing),
            Value::Seq(items) => joined(items.iter(), normalizing),
            Value::Option(Some(child)) | Value::Variant { value: child, .. } => {
                measure(child, normalizing)
            }
            Value::Set { elements, .. } => finite(
                elements.iter().map(|child| measure(child, true)),
                elements.len(),
            ),
            Value::Bag { entries, .. } => finite(
                entries.iter().map(|(child, _)| measure(child, true)),
                entries.len(),
            ),
            Value::Map { entries, .. } => finite(
                entries.iter().map(|(k, v)| joined([k, v], true)),
                entries.len(),
            ),
            _ => Some((0, 0)),
        }
    }
    let (payload, extra) = measure(value, false)?;
    payload.checked_mul(2)?.checked_add(extra)
}

type Shared<T> = Arc<T>;
fn share<T>(v: T) -> Shared<T> {
    Arc::new(v)
}
fn invalid() -> RelQueryError {
    RelQueryError::InconsistentIncrementalDelta
}

/// Identity is a derivation, never an output rank. Ordering is independently maintained.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Derivation1105 {
    Scan(NodeId, StableRowHandle),
    Branch(NodeId, bool, RetainedDerivation1291),
    Pair(NodeId, RetainedDerivation1291, RetainedDerivation1291),
    Class(NodeId, CanonicalRowKey),
}
/// Provenance indices and composed derivations share the original node charge.
#[derive(Clone)]
pub struct RetainedDerivation1291(Arc<ObservedDerivation1291>);
struct ObservedDerivation1291 {
    value: Derivation1105,
    _charge: ReplayHeaderCharge1257,
}
impl std::ops::Deref for RetainedDerivation1291 {
    type Target = Derivation1105;
    fn deref(&self) -> &Derivation1105 {
        &self.0.value
    }
}
impl std::borrow::Borrow<Derivation1105> for RetainedDerivation1291 {
    fn borrow(&self) -> &Derivation1105 {
        self
    }
}
impl AsRef<Derivation1105> for RetainedDerivation1291 {
    fn as_ref(&self) -> &Derivation1105 {
        self
    }
}
impl std::fmt::Debug for RetainedDerivation1291 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.value.fmt(f)
    }
}
impl PartialEq for RetainedDerivation1291 {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0) || self.0.value.eq(&other.0.value)
    }
}
impl Eq for RetainedDerivation1291 {}
impl PartialOrd for RetainedDerivation1291 {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for RetainedDerivation1291 {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        if Arc::ptr_eq(&self.0, &other.0) {
            std::cmp::Ordering::Equal
        } else {
            self.0.value.cmp(&other.0.value)
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum OccurrenceOrder1105 {
    Minimum,
    Global,
    Source(usize),
    Branch(bool, RetainedOrder1295),
    Pair(RetainedOrder1295, RetainedOrder1295),
    Top(DirectedOrder1105, RetainedOrder1295),
    Maximum,
}
/// Ordered representatives retain the exact Arc header through shared index
/// pages, pairs and snapshots, without separately charging borrowed children.
#[derive(Clone)]
pub struct RetainedOrder1295(Arc<ObservedOrder1295>);
struct ObservedOrder1295 {
    value: OccurrenceOrder1105,
    geometry1563: (usize, usize),
    _charge: ReplayHeaderCharge1257,
}
impl RetainedOrder1295 {
    /// Independent test-only caller's inventory of actually retained immutable
    /// order labels, never a read from the queried credit total.
    #[doc(hidden)]
    pub fn resident_layout1311(
        &self,
        target: &CoveredPreviewBudget1252,
        nodes: &mut BTreeSet<usize>,
        funds: &mut BTreeSet<usize>,
    ) -> usize {
        let identity = Arc::as_ptr(&self.0) as usize;
        if !nodes.insert(identity) {
            return 0;
        }
        let mut bytes = 0;
        if let Some(fund) = self
            .0
            ._charge
            .observer1311()
            .0
            .as_ref()
            .filter(|fund| std::ptr::eq(fund.budget.as_ref(), target))
        {
            bytes = rank_arc_layout1240::<ObservedOrder1295>().expect("valid order layout");
            if funds.insert(Arc::as_ptr(fund) as usize) {
                bytes += ReplayBackingFund1257::layout();
            }
        }
        let children = match self.as_ref() {
            OccurrenceOrder1105::Pair(a, b) => {
                a.resident_layout1311(target, nodes, funds)
                    + b.resident_layout1311(target, nodes, funds)
            }
            OccurrenceOrder1105::Branch(_, child) | OccurrenceOrder1105::Top(_, child) => {
                child.resident_layout1311(target, nodes, funds)
            }
            _ => 0,
        };
        bytes
            .checked_add(children)
            .expect("live order allocation layout fits address space")
    }
}
impl std::ops::Deref for RetainedOrder1295 {
    type Target = OccurrenceOrder1105;
    fn deref(&self) -> &OccurrenceOrder1105 {
        &self.0.value
    }
}
impl AsRef<OccurrenceOrder1105> for RetainedOrder1295 {
    fn as_ref(&self) -> &OccurrenceOrder1105 {
        self
    }
}
impl std::fmt::Debug for RetainedOrder1295 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.value.fmt(f)
    }
}
impl PartialEq for RetainedOrder1295 {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0) || self.0.value.eq(&other.0.value)
    }
}
impl Eq for RetainedOrder1295 {}
impl PartialOrd for RetainedOrder1295 {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for RetainedOrder1295 {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        if Arc::ptr_eq(&self.0, &other.0) {
            std::cmp::Ordering::Equal
        } else {
            self.0.value.cmp(&other.0.value)
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum DirectedOrder1105 {
    Asc(CanonicalOrderKey),
    Desc(Reverse<CanonicalOrderKey>),
}
/// One shallow row allocation, including its backing Vec and Arc header.
/// Cloning the witness shares these bytes and all borrowed Value payloads.
#[derive(Clone)]
pub struct OrderedOccurrenceRow1260(Arc<ObservedOccurrenceRow1260>);
struct ObservedOccurrenceRow1260 {
    values: Row,
    // Drop the buffer before releasing its requested-layout credit.
    _charge: ReplayHeaderCharge1257,
}
impl std::ops::Deref for OrderedOccurrenceRow1260 {
    type Target = Row;
    fn deref(&self) -> &Row {
        &self.0.values
    }
}
impl AsRef<Row> for OrderedOccurrenceRow1260 {
    fn as_ref(&self) -> &Row {
        self
    }
}
impl std::fmt::Debug for OrderedOccurrenceRow1260 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.values.fmt(f)
    }
}
impl PartialEq for OrderedOccurrenceRow1260 {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0) || self.0.values == other.0.values
    }
}
impl Eq for OrderedOccurrenceRow1260 {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrderedOccurrence1105 {
    pub identity: RetainedDerivation1291,
    pub order: RetainedOrder1295,
    pub row: OrderedOccurrenceRow1260,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OccurrenceChange1105 {
    pub before: Option<OrderedOccurrence1105>,
    pub after: Option<OrderedOccurrence1105>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanOccurrenceChange1105 {
    pub handle: StableRowHandle,
    pub before: Option<Row>,
    pub after: Option<Row>,
}
/// Shared high-water admission for independent ordered previews. A byte is
/// reserved before a covered allocation, then retained by the preview until
/// its last owner is destroyed (including an acknowledged replay step).
/// This is requested-layout admission, not a global allocator or RSS limit.
#[derive(Debug)]
pub struct CoveredPreviewBudget1252 {
    limit: usize,
    reserved: std::sync::atomic::AtomicUsize,
}
impl CoveredPreviewBudget1252 {
    pub fn new(limit: usize) -> Self {
        Self {
            limit,
            reserved: std::sync::atomic::AtomicUsize::new(0),
        }
    }
    pub fn reserved(&self) -> usize {
        self.reserved.load(std::sync::atomic::Ordering::Acquire)
    }
}
/// Actual structural allocation backing. A preview's high-water charge
/// includes these allocations until the step token dies; afterwards only
/// its still-live allocation layouts remain charged to the same pool.
#[derive(Debug)]
struct ReplayBackingFund1257 {
    budget: Arc<CoveredPreviewBudget1252>,
    state: std::sync::Mutex<ReplayBackingState1257>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BackingPhase1257 {
    Preview,
    Loan,
    Resident,
    Cancelled,
}
#[derive(Debug)]
struct ReplayBackingState1257 {
    reserved: usize,
    live: usize,
    escrow: usize,
    phase: BackingPhase1257,
}
impl ReplayBackingFund1257 {
    fn layout() -> usize {
        std::alloc::Layout::new::<[usize; 2]>()
            .extend(std::alloc::Layout::new::<Self>())
            .unwrap()
            .0
            .pad_to_align()
            .size()
    }
    fn new(
        budget: Arc<CoveredPreviewBudget1252>,
        reserved: usize,
        phase: BackingPhase1257,
    ) -> Arc<Self> {
        assert!(reserved >= Self::layout());
        Arc::new(Self {
            budget,
            state: std::sync::Mutex::new(ReplayBackingState1257 {
                reserved,
                live: Self::layout(),
                escrow: 0,
                phase,
            }),
        })
    }
    fn lock(&self) -> std::sync::MutexGuard<'_, ReplayBackingState1257> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
    fn release(&self, bytes: usize) {
        let before = self
            .budget
            .reserved
            .fetch_sub(bytes, std::sync::atomic::Ordering::AcqRel);
        assert!(before >= bytes, "backing credit underflow");
    }
    fn add_live(&self, bytes: usize) {
        let mut s = self.lock();
        assert!(matches!(
            s.phase,
            BackingPhase1257::Preview | BackingPhase1257::Loan
        ));
        let next = s.live.checked_add(bytes).expect("backing layout overflow");
        assert!(
            next <= s.reserved - s.escrow,
            "pre-admitted backing layout exceeded"
        );
        s.live = next;
    }
    fn sub_live(&self, bytes: usize) {
        let mut s = self.lock();
        s.live = s.live.checked_sub(bytes).expect("backing layout underflow");
        if s.phase == BackingPhase1257::Resident {
            s.reserved -= bytes;
            self.release(bytes);
        }
    }
    fn finish(&self) {
        let mut s = self.lock();
        assert!(matches!(
            s.phase,
            BackingPhase1257::Preview | BackingPhase1257::Loan
        ));
        let excess = s.reserved - s.live;
        s.reserved = s.live;
        s.escrow = 0;
        s.phase = BackingPhase1257::Resident;
        self.release(excess);
    }
    fn lend(&self, bytes: usize) -> Result<(), RelQueryError> {
        let mut s = self.lock();
        if s.phase != BackingPhase1257::Preview || bytes > s.escrow {
            return Err(RelQueryError::OccurrenceWorkBudgetExceeded1105);
        }
        s.escrow -= bytes;
        s.reserved -= bytes;
        Ok(())
    }
    fn repay(&self, bytes: usize) {
        let mut s = self.lock();
        if s.phase == BackingPhase1257::Preview {
            s.reserved = s
                .reserved
                .checked_add(bytes)
                .expect("returned backing credit");
            s.escrow = s.escrow.checked_add(bytes).unwrap();
        } else {
            assert_eq!(s.phase, BackingPhase1257::Resident);
            self.release(bytes);
        }
    }
}
impl cfmd_allocator::PayloadLifetimeObserver1301 for ReplayBackingFund1257 {
    fn allocated_payload1301(&self, bytes: usize) {
        self.add_live(bytes);
    }
    fn released_payload1301(&self, bytes: usize) {
        self.sub_live(bytes);
    }
}
impl Drop for ReplayBackingFund1257 {
    fn drop(&mut self) {
        let s = self
            .state
            .get_mut()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if s.phase == BackingPhase1257::Cancelled {
            assert_eq!(s.reserved, 0);
            return;
        }
        assert_eq!(s.phase, BackingPhase1257::Resident);
        assert_eq!(s.live, Self::layout());
        assert_eq!(s.reserved, s.live);
        let before = self
            .budget
            .reserved
            .fetch_sub(s.live, std::sync::atomic::Ordering::AcqRel);
        assert!(before >= s.live);
    }
}
/// The allocator is selected explicitly for each consuming edit, and is
/// stored in the actual page/route buffers. Shared pages keep their owner.
#[derive(Debug, Clone, Default)]
pub struct ReplayBackingObserver1257(Option<Arc<ReplayBackingFund1257>>);
impl ReplayBackingObserver1257 {
    pub fn live1257(&self) -> usize {
        self.0.as_ref().map_or(0, |f| f.lock().live)
    }
    #[doc(hidden)]
    pub fn issued_by1665(&self, budget: &CoveredPreviewBudget1252) -> bool {
        self.0
            .as_ref()
            .is_some_and(|fund| std::ptr::eq(fund.budget.as_ref(), budget))
    }
    fn is_funded1264(&self) -> bool {
        self.0.is_some()
    }
}
impl cfmd_allocator::AllocationObserver1257 for ReplayBackingObserver1257 {
    fn allocated(&self, n: usize) {
        if n != 0 {
            if let Some(f) = &self.0 {
                f.add_live(n)
            }
        }
    }
    fn released(&self, n: usize) {
        if n != 0 {
            if let Some(f) = &self.0 {
                f.sub_live(n)
            }
        }
    }
    fn same_owner(&self, other: &Self) -> bool {
        match (&self.0, &other.0) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        }
    }
}
pub type ReplayBackingAllocation1257 =
    cfmd_allocator::ObservedPersistentAllocation1257<ReplayBackingObserver1257>;
pub type ReplayHeaderCharge1257 =
    cfmd_allocator::ObservedHeaderCharge1257<ReplayBackingObserver1257>;
fn backing_allocator1257(fund: Option<Arc<ReplayBackingFund1257>>) -> ReplayBackingAllocation1257 {
    cfmd_allocator::ObservedPersistentAllocation1257(ReplayBackingObserver1257(fund))
}
/// A private retirement borrows already-reserved escrow, never new pool
/// capacity. Stale candidates repay it after their pages have been destroyed.
#[derive(Debug)]
pub struct RetirementBackingLoan1257 {
    donors: Vec<(Arc<ReplayBackingFund1257>, usize)>,
    fund: Option<Arc<ReplayBackingFund1257>>,
    committed: bool,
}
impl RetirementBackingLoan1257 {
    fn roster_layout1258(count: usize) -> Option<usize> {
        std::alloc::Layout::array::<(Arc<ReplayBackingFund1257>, usize)>(count)
            .ok()
            .map(|l| l.size())
    }
    pub fn metadata_layout1257(count: usize) -> Option<usize> {
        Self::roster_layout1258(count)?.checked_add(ReplayBackingFund1257::layout())
    }
    pub fn new<'a>(
        count: usize,
        mut donors: impl Iterator<Item = (&'a CoveredPreviewReservation1252, usize)>,
    ) -> Result<Self, RelQueryError> {
        use RelQueryError::OccurrenceWorkBudgetExceeded1105 as Budget;
        let metadata = Self::metadata_layout1257(count).ok_or(Budget)?;
        if count == 0 {
            return Err(Budget);
        }
        let (first, bytes) = donors.next().ok_or(Budget)?;
        let first = first.fund.as_ref().ok_or(Budget)?;
        if bytes < metadata {
            return Err(Budget);
        }
        first.lend(bytes)?;
        let mut roster = Vec::new();
        if roster.try_reserve_exact(count).is_err() {
            first.repay(bytes);
            return Err(Budget);
        }
        let roster_bytes =
            Self::roster_layout1258(roster.capacity()).expect("allocated roster layout");
        if roster_bytes > bytes - ReplayBackingFund1257::layout() {
            drop(roster);
            first.repay(bytes);
            return Err(Budget);
        }
        roster.push((Arc::clone(first), bytes));
        let mut loan = Self {
            donors: roster,
            fund: None,
            committed: false,
        };
        let mut total = bytes;
        for (reservation, bytes) in donors {
            if loan.donors.len() == count {
                return Err(Budget);
            }
            let fund = reservation.fund.as_ref().ok_or(Budget)?;
            if !Arc::ptr_eq(&first.budget, &fund.budget) {
                return Err(Budget);
            }
            let next = total.checked_add(bytes).ok_or(Budget)?;
            fund.lend(bytes)?;
            loan.donors.push((fund.clone(), bytes));
            total = next;
        }
        if loan.donors.len() != count {
            return Err(Budget);
        }
        let fund = ReplayBackingFund1257::new(first.budget.clone(), total, BackingPhase1257::Loan);
        fund.lock().escrow = roster_bytes;
        loan.fund = Some(fund);
        Ok(loan)
    }
    pub fn allocator(&self) -> ReplayBackingAllocation1257 {
        backing_allocator1257(self.fund.clone())
    }
    /// Publication only marks transfer; settlement happens off writer authority.
    pub fn commit(&mut self) {
        assert!(!self.committed);
        self.committed = true;
    }
}
impl Drop for RetirementBackingLoan1257 {
    fn drop(&mut self) {
        let mut donors = std::mem::take(&mut self.donors);
        if donors.is_empty() {
            return;
        }
        let (first, first_amount) = donors.swap_remove(0);
        let mut excess = if let Some(f) = self.fund.take() {
            let mut s = f.lock();
            assert_eq!(s.phase, BackingPhase1257::Loan);
            let excess = if self.committed {
                let excess = s.reserved - s.live;
                assert!(excess >= s.escrow, "retirement roster still allocated");
                s.reserved = s.live;
                s.escrow = 0;
                s.phase = BackingPhase1257::Resident;
                excess
            } else {
                assert_eq!(
                    s.live,
                    ReplayBackingFund1257::layout(),
                    "stale successor must drop before escrow repayment"
                );
                assert_eq!(
                    Arc::strong_count(&f),
                    1,
                    "stale allocator must drop before escrow repayment"
                );
                let excess = s.reserved;
                s.reserved = 0;
                s.live = 0;
                s.escrow = 0;
                s.phase = BackingPhase1257::Cancelled;
                excess
            };
            drop(s);
            drop(f);
            excess
        } else {
            assert!(!self.committed);
            donors.iter().fold(first_amount, |n, (_, bytes)| {
                n.checked_add(*bytes).expect("bounded donor credit")
            })
        };
        // First donor's roster credit survives until after freeing its Vec.
        let first_refund = excess.min(first_amount);
        excess -= first_refund;
        assert!(first_refund >= Self::roster_layout1258(donors.capacity()).unwrap());
        for (donor, amount) in donors.drain(..) {
            let n = excess.min(amount);
            donor.repay(n);
            excess -= n;
        }
        assert_eq!(excess, 0);
        drop(donors);
        first.repay(first_refund);
    }
}
/// Unique high-water token. Actual replay backing is transferred to its own
/// lifetime when the token is dropped, rather than refunded prematurely.
#[derive(Debug)]
pub struct CoveredPreviewReservation1252 {
    budget: Arc<CoveredPreviewBudget1252>,
    bytes: usize,
    fund: Option<Arc<ReplayBackingFund1257>>,
}
impl CoveredPreviewReservation1252 {
    fn grow_to(&mut self, peak: usize) -> Result<(), RelQueryError> {
        use std::sync::atomic::Ordering::{AcqRel, Acquire};
        if peak <= self.bytes {
            return Ok(());
        }
        let extra = peak - self.bytes;
        self.budget
            .reserved
            .try_update(AcqRel, Acquire, |used| {
                used.checked_add(extra)
                    .filter(|next| *next <= self.budget.limit)
            })
            .map_err(|_| RelQueryError::OccurrenceSharedBudgetBusy1252)?;
        self.bytes = peak;
        if let Some(f) = &self.fund {
            let mut s = f.lock();
            assert_eq!(s.phase, BackingPhase1257::Preview);
            s.reserved = peak;
        }
        Ok(())
    }
}
impl Drop for CoveredPreviewReservation1252 {
    fn drop(&mut self) {
        if let Some(f) = &self.fund {
            f.finish();
            return;
        }
        let before = self
            .budget
            .reserved
            .fetch_sub(self.bytes, std::sync::atomic::Ordering::AcqRel);
        assert!(
            before >= self.bytes,
            "covered preview reservation underflow"
        );
    }
}
// Private to one forest evaluation/cut; no persistent secondary key index.
#[derive(Debug)]
struct SemanticEntries1261 {
    context: Arc<SemanticContext>,
    epoch: kernel_semantics::RegistryValidationEpoch,
    checked: PersistentOrdMap<SemanticId, kernel_semantics::VerifiedEquivalenceEntry1261>,
    definitions: usize,
}

/// Cardinality admission and separately measured source payload work.
/// A semantic payload unit is not interchangeable with a cardinality visit.
#[derive(Debug)]
pub struct OccurrenceWork1105 {
    remaining: usize,
    used: usize,
    payload: usize,
    rank_scratch_live1235: usize,
    rank_scratch_peak1235: usize,
    rank_scratch_requested1235: usize,
    rank_scratch_limit1240: usize,
    capture_live1241: usize,
    normalization_live1242: usize,
    normalization_peak1242: usize,
    key_backing_reserved1243: usize,
    message_live1244: usize,
    message_peak1244: usize,
    covered_scratch_peak1241: usize,
    covered_scratch_limit1241: usize,
    shared_preview1252: Option<CoveredPreviewReservation1252>,
    semantic_entries1261: Option<SemanticEntries1261>,
    semantic_entry_live1261: usize,
    validation_visits1261: usize,
    canonical_key_work1261: usize,
    canonical_atoms1274: usize,
    canonical_text_requested1274: usize,
    canonical_probe_calls1276: usize,
    predicate_text_remaining1288: usize,
    predicate_text_requested1288: usize,
    raw_text_left1262: usize,
    raw_text_requested1262: usize,
    raw_pair_visits1262: usize,
    placement_text_left1512: usize,
    cold_native_scan1265: bool,
    cold_scan_live1265: usize,
    cold_scan_peak1265: usize,
    cold_catalog_live1375: usize,
    cold_fixed_index_probes1421: usize,
    cold_placement_resident1349: usize,
    cold_root_output1277: Option<usize>,
}
impl OccurrenceWork1105 {
    pub fn new(limit: usize) -> Self {
        Self {
            remaining: limit,
            used: 0,
            payload: 0,
            rank_scratch_live1235: 0,
            rank_scratch_peak1235: 0,
            rank_scratch_requested1235: 0,
            rank_scratch_limit1240: usize::MAX,
            capture_live1241: 0,
            normalization_live1242: 0,
            normalization_peak1242: 0,
            key_backing_reserved1243: 0,
            message_live1244: 0,
            message_peak1244: 0,
            covered_scratch_peak1241: 0,
            covered_scratch_limit1241: usize::MAX,
            shared_preview1252: None,
            semantic_entries1261: None,
            semantic_entry_live1261: 0,
            validation_visits1261: 0,
            canonical_key_work1261: 0,
            canonical_atoms1274: 0,
            canonical_text_requested1274: 0,
            canonical_probe_calls1276: 0,
            predicate_text_remaining1288: usize::MAX,
            predicate_text_requested1288: 0,
            raw_text_left1262: usize::MAX,
            raw_text_requested1262: 0,
            raw_pair_visits1262: 0,
            placement_text_left1512: usize::MAX,
            cold_native_scan1265: false,
            cold_scan_live1265: 0,
            cold_scan_peak1265: 0,
            cold_catalog_live1375: 0,
            cold_fixed_index_probes1421: 0,
            cold_placement_resident1349: 0,
            cold_root_output1277: None,
        }
    }
    /// Separate byte-read ceiling for admitted raw row comparisons, not
    /// interchangeable with scratch bytes or canonical node work.
    pub fn with_raw_text_limit1262(mut self, bytes: usize) -> Self {
        self.raw_text_left1262 = bytes;
        self
    }
    pub fn raw_text_requested1262(&self) -> usize {
        self.raw_text_requested1262
    }
    /// Use only with a pinned reader whose row counts are certified by its
    /// authoritative physical/B1 source. Shallow input scan layouts remain
    /// conservatively charged until the whole cold root has been consumed.
    pub fn with_native_cold_scan1265(mut self) -> Self {
        self.cold_native_scan1265 = true;
        self
    }
    pub fn reset_native_cold_scan1265(&mut self) {
        assert!(self.cold_native_scan1265);
        self.cold_scan_live1265 = 0;
    }
    /// Reuse the verified physical cardinality only as an upper allocation
    /// extent, not as the cold semantic result. Call after decoding the native
    /// image geometry; independently recomputed rows must still match exactly.
    pub fn begin_native_cold_query1277(&mut self, expected_output_rows: usize) {
        self.reset_native_cold_scan1265();
        self.cold_root_output1277 = Some(expected_output_rows);
    }
    pub(crate) fn cold_root_output1277(&self) -> Option<usize> {
        self.cold_root_output1277
    }
    pub fn native_cold_scan_peak1265(&self) -> usize {
        self.cold_scan_peak1265
    }
    #[cfg(test)]
    pub(crate) fn test_cold_canonical_text_requested1361(&self) -> usize {
        self.canonical_text_requested1274
    }

    /// Account the source-bound requested layouts of independent physical
    /// placement/pin verification alongside the semantic cold result owners.
    pub fn reserve_native_cold_layout1348(&mut self, bytes: usize) -> Result<(), RelQueryError> {
        assert!(self.cold_native_scan1265);
        self.reserve_cold_extra1307(bytes)
    }
    pub fn release_native_cold_layout1348(&mut self, bytes: usize) {
        assert!(self.cold_native_scan1265);
        self.release_cold_extra1307(bytes);
    }
    /// Transfer the exact admitted placement page bytes from the current
    /// transient output into the cross-relation resident budget. The next
    /// relation resets only its own scratch and never these native pages.
    pub fn retain_native_cold_placement1349(
        &mut self,
        transfer: usize,
        retained: usize,
    ) -> Result<(), RelQueryError> {
        assert!(self.cold_native_scan1265 && retained <= transfer);
        let before = self.cold_placement_resident1349;
        let next = hot_add1245(before, retained)?;
        self.release_cold_extra1307(transfer);
        self.cold_placement_resident1349 = next;
        Ok(())
    }
    pub fn native_cold_placement_resident1349(&self) -> usize {
        self.cold_placement_resident1349
    }
    pub fn release_native_cold_placement1377(&mut self, bytes: usize) {
        assert!(self.cold_native_scan1265);
        self.cold_placement_resident1349 = self
            .cold_placement_resident1349
            .checked_sub(bytes)
            .expect("retired candidate only");
    }
    pub fn reserve_native_cold_catalog1375(&mut self, bytes: usize) -> Result<(), RelQueryError> {
        assert!(self.cold_native_scan1265);
        let before = self.cold_catalog_live1375;
        self.cold_catalog_live1375 = hot_add1245(before, bytes)?;
        let live = match self.covered_live1241(self.capture_live1241, self.rank_scratch_live1235) {
            Ok(live) => live,
            Err(error) => {
                self.cold_catalog_live1375 = before;
                return Err(error);
            }
        };
        self.covered_scratch_peak1241 = self.covered_scratch_peak1241.max(live);
        Ok(())
    }
    /// Only for scalar layout/issuer coordinates with bounded-size comparison.
    /// No source bytes or comparison events are reclassified as graph steps.
    pub fn sort_native_cold_fixed_index1421<T, K: Ord>(
        &mut self,
        values: &mut [T],
        key: impl Fn(&T) -> K,
    ) -> Result<(), RelQueryError> {
        assert!(self.cold_native_scan1265);
        let budget = || RelQueryError::OccurrenceWorkBudgetExceeded1105;
        let n = values.len();
        let mut left = if n < 2 {
            0
        } else {
            n.checked_mul((usize::BITS - n.leading_zeros()) as usize)
                .and_then(|n| n.checked_mul(4))
                .ok_or_else(budget)?
        };
        kernel_semantics::checked_canonical_sort1307(values, |a, b| {
            left = left.checked_sub(1).ok_or_else(budget)?;
            self.cold_fixed_index_probes1421 = self
                .cold_fixed_index_probes1421
                .checked_add(1)
                .ok_or_else(budget)?;
            Ok(key(a).cmp(&key(b)))
        })
    }
    pub fn native_cold_fixed_index_probes1421(&self) -> usize {
        self.cold_fixed_index_probes1421
    }
    pub fn release_native_cold_catalog1375(&mut self, bytes: usize) {
        assert!(self.cold_native_scan1265);
        self.cold_catalog_live1375 = self
            .cold_catalog_live1375
            .checked_sub(bytes)
            .expect("catalog staging exactly retired");
    }
    pub(crate) fn native_cold_scan1265(&self) -> bool {
        self.cold_native_scan1265
    }
    pub(crate) fn reserve_cold_eager_rows1287(
        &mut self,
        count: usize,
        width: usize,
    ) -> Result<(), RelQueryError> {
        if self.cold_native_scan1265 {
            self.reserve_cold_scan1265(count, width)?;
        }
        Ok(())
    }
    pub(crate) fn reserve_cold_scan1265(
        &mut self,
        count: usize,
        width: usize,
    ) -> Result<(), RelQueryError> {
        assert!(self.cold_native_scan1265);
        let one = hot_add1245(std::mem::size_of::<Row>(), rank_layout1240::<Value>(width)?)?;
        let bytes = one
            .checked_mul(count)
            .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
        self.reserve_cold_extra1307(bytes)
    }
    pub(crate) fn reserve_cold_extra1307(&mut self, bytes: usize) -> Result<(), RelQueryError> {
        if !self.cold_native_scan1265 {
            return Ok(());
        }
        let before = self.cold_scan_live1265;
        let next = hot_add1245(before, bytes)?;
        self.cold_scan_live1265 = next;
        let total = match self.covered_live1241(self.capture_live1241, self.rank_scratch_live1235) {
            Ok(n) => n,
            Err(error) => {
                self.cold_scan_live1265 = before;
                return Err(error);
            }
        };
        self.cold_scan_peak1265 = self.cold_scan_peak1265.max(next);
        self.covered_scratch_peak1241 = self.covered_scratch_peak1241.max(total);
        Ok(())
    }

    pub(crate) fn release_cold_extra1307(&mut self, bytes: usize) {
        if self.cold_native_scan1265 {
            self.cold_scan_live1265 = self
                .cold_scan_live1265
                .checked_sub(bytes)
                .expect("exact cold scratch");
        }
    }
    pub(crate) fn cold_compare_eq1307(
        &mut self,
        a: &kernel_semantics::CanonicalEqKey,
        b: &kernel_semantics::CanonicalEqKey,
        shape: kernel_semantics::SemanticWorkEstimate,
    ) -> Result<std::cmp::Ordering, RelQueryError> {
        if !self.cold_native_scan1265 {
            return Ok(a.cmp(b));
        }
        let budget = || RelQueryError::OccurrenceWorkBudgetExceeded1105;
        let mut atoms = shape.value_nodes.checked_mul(3).ok_or_else(budget)?;
        let mut text = shape.payload_bytes.checked_mul(2).ok_or_else(budget)?;
        self.canonical_probe_calls1276 = self
            .canonical_probe_calls1276
            .checked_add(1)
            .ok_or_else(budget)?;
        a.try_compare_typed1274(b, &mut |event| {
            let (remaining, count, request) = match event {
                kernel_semantics::CanonicalCompareEvent1274::Atom => {
                    (&mut atoms, &mut self.canonical_atoms1274, 1)
                }
                kernel_semantics::CanonicalCompareEvent1274::TextReadBytes(read) => {
                    (&mut text, &mut self.canonical_text_requested1274, read)
                }
            };
            *remaining = remaining.checked_sub(request).ok_or_else(budget)?;
            *count = count.checked_add(request).ok_or_else(budget)?;
            Ok(())
        })
    }

    pub(crate) fn cold_compare_order1310(
        &mut self,
        a: &CanonicalOrderKey,
        b: &CanonicalOrderKey,
        shape: kernel_semantics::SemanticWorkEstimate,
    ) -> Result<std::cmp::Ordering, RelQueryError> {
        if !self.cold_native_scan1265 {
            return Ok(a.cmp(b));
        }
        let budget = || RelQueryError::OccurrenceWorkBudgetExceeded1105;
        let mut atoms = shape.value_nodes.checked_mul(3).ok_or_else(budget)?;
        let mut text = shape.payload_bytes.checked_mul(4).ok_or_else(budget)?;
        self.canonical_probe_calls1276 = self
            .canonical_probe_calls1276
            .checked_add(1)
            .ok_or_else(budget)?;
        a.try_compare_typed1310(b, &mut |event| {
            let (remaining, count, request) = match event {
                kernel_semantics::CanonicalCompareEvent1274::Atom => {
                    (&mut atoms, &mut self.canonical_atoms1274, 1)
                }
                kernel_semantics::CanonicalCompareEvent1274::TextReadBytes(read) => {
                    (&mut text, &mut self.canonical_text_requested1274, read)
                }
            };
            *remaining = remaining.checked_sub(request).ok_or_else(budget)?;
            *count = count.checked_add(request).ok_or_else(budget)?;
            Ok(())
        })
    }

    /// The dirty physical page hash spends the same inspected-byte
    /// envelope as raw native Value comparisons. No credit on rejection.
    pub fn admit_dirty_native_digest1547(&mut self, bytes: usize) -> Result<(), RelQueryError> {
        let budget = || RelQueryError::OccurrenceWorkBudgetExceeded1105;
        let rest = self
            .raw_text_left1262
            .checked_sub(bytes)
            .ok_or_else(budget)?;
        let total = self
            .raw_text_requested1262
            .checked_add(bytes)
            .ok_or_else(budget)?;
        self.raw_text_left1262 = rest;
        self.raw_text_requested1262 = total;
        Ok(())
    }

    pub fn certify_native_raw_cell1495(
        &mut self,
        expected: &Value,
        compare: impl FnOnce(
            &mut dyn FnMut(kernel_model::RawValueCompare1262) -> Result<(), RelQueryError>,
        ) -> Result<bool, RelQueryError>,
    ) -> Result<bool, RelQueryError> {
        use kernel_model::RawValueCompare1262::{Pair, TextBytes};
        let shape = kernel_semantics::semantic_value_work_estimate(expected);
        let budget = || RelQueryError::OccurrenceWorkBudgetExceeded1105;
        let mut pairs = shape.value_nodes;
        let mut bytes = shape.payload_bytes.checked_mul(2).ok_or_else(budget)?;
        compare(&mut |event| match event {
            Pair => {
                pairs = pairs.checked_sub(1).ok_or_else(budget)?;
                self.raw_pair_visits1262 =
                    self.raw_pair_visits1262.checked_add(1).ok_or_else(budget)?;
                Ok(())
            }
            TextBytes(n) => {
                bytes = bytes.checked_sub(n).ok_or_else(budget)?;
                self.raw_text_left1262 =
                    self.raw_text_left1262.checked_sub(n).ok_or_else(budget)?;
                self.raw_text_requested1262 = self
                    .raw_text_requested1262
                    .checked_add(n)
                    .ok_or_else(budget)?;
                Ok(())
            }
        })
    }

    pub fn compare_retained_placement_order1675(
        &mut self,
        left: &RetainedOrder1295,
        right: &RetainedOrder1295,
    ) -> Result<std::cmp::Ordering, RelQueryError> {
        placement_order_compare1660(left, right, self)
    }
    pub fn with_placement_text_limit1512(mut self, bytes: usize) -> Self {
        self.placement_text_left1512 = bytes;
        self
    }

    fn raw_values_equal1262(&mut self, left: &Value, right: &Value) -> Result<bool, RelQueryError> {
        self.certify_native_raw_cell1495(right, |charge| {
            left.try_raw_equal1262(right, &mut |event| charge(event))
        })
    }
    pub fn raw_rows_equal1262(
        &mut self,
        left: &[Value],
        right: &[Value],
    ) -> Result<bool, RelQueryError> {
        if std::ptr::eq(left, right) {
            return Ok(true);
        }
        if left.len() != right.len() {
            return Ok(false);
        }
        for (a, b) in left.iter().zip(right) {
            if !self.raw_values_equal1262(a, b)? {
                return Ok(false);
            }
        }
        Ok(true)
    }
    pub fn used(&self) -> usize {
        self.used
    }
    pub fn payload_used(&self) -> usize {
        self.payload
    }
    pub fn remaining(&self) -> usize {
        self.remaining
    }
    pub fn charge(&mut self, n: usize) -> Result<(), RelQueryError> {
        self.remaining = self
            .remaining
            .checked_sub(n)
            .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
        self.used += n;
        Ok(())
    }
    /// Independent requested-layout ceiling for the admitted Rank workspaces.
    /// It is not a cardinality credit, a resident-state budget or a heap cap.
    pub fn with_rank_scratch_limit1240(mut self, bytes: usize) -> Self {
        self.rank_scratch_limit1240 = bytes;
        self
    }
    /// Independent layout budget for source capture and the scoped Rank
    /// workspace, finite-measure normalization arrays and conservative
    /// cumulative newly constructed canonical payload backing. Shared source
    /// payloads are not new allocations. Includes scoped cold contraction
    /// messages and projected hot class/message owners; other graph/map owners
    /// and unmetered cold paths remain outside.
    pub fn with_covered_scratch_limit1241(mut self, bytes: usize) -> Self {
        self.covered_scratch_limit1241 = bytes;
        self
    }
    /// Attach once, before any allocations. Local admission remains in force;
    /// the shared ceiling additionally covers overlapping previews and steps.
    pub fn with_shared_preview_budget1252(mut self, budget: Arc<CoveredPreviewBudget1252>) -> Self {
        assert!(self.shared_preview1252.is_none() && self.covered_scratch_peak1241 == 0);
        self.shared_preview1252 = Some(CoveredPreviewReservation1252 {
            budget,
            bytes: 0,
            fund: None,
        });
        self
    }
    /// Called only after all preview allocations have been admitted. Reserve
    /// independent retirement headroom in the same local/shared high-water
    /// token, not against slack in the already measured preview peak.
    pub fn reserve_retirement_headroom1256(&mut self, bytes: usize) -> Result<(), RelQueryError> {
        let total = self
            .covered_scratch_peak1241
            .checked_add(bytes)
            .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
        if total > self.covered_scratch_limit1241 {
            return Err(RelQueryError::OccurrenceWorkBudgetExceeded1105);
        }
        if let Some(reservation) = self.shared_preview1252.as_mut() {
            reservation.grow_to(total)?;
            if let Some(f) = &reservation.fund {
                let mut state = f.lock();
                assert_eq!(state.escrow, 0);
                state.escrow = bytes;
            }
        }
        self.covered_scratch_peak1241 = total;
        Ok(())
    }
    /// Requested layout of the shared backing fund used by observed maps.
    pub fn replay_backing_fund_layout1259() -> usize {
        ReplayBackingFund1257::layout()
    }
    pub fn replay_backing_allocator1257(
        &mut self,
    ) -> Result<ReplayBackingAllocation1257, RelQueryError> {
        if self
            .shared_preview1252
            .as_ref()
            .is_some_and(|r| r.fund.is_none())
        {
            self.reserve_plan_layout1253(ReplayBackingFund1257::layout())?;
            let r = self.shared_preview1252.as_mut().unwrap();
            r.fund = Some(ReplayBackingFund1257::new(
                r.budget.clone(),
                r.bytes,
                BackingPhase1257::Preview,
            ));
        }
        Ok(backing_allocator1257(
            self.shared_preview1252
                .as_ref()
                .and_then(|r| r.fund.clone()),
        ))
    }
    pub fn insert_replay_map1257<K: Ord + Clone, V: Clone>(
        &mut self,
        map: &mut kernel_persistent::AllocatedOrdMap1257<K, V, ReplayBackingAllocation1257>,
        key: K,
        value: V,
    ) -> Result<Option<V>, RelQueryError> {
        let path = map
            .cow_path_layout1245(&key, true)
            .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
        let growth = map
            .private_insert_layout_bound1240()
            .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
        let alloc = map.allocator1257().clone();
        let before = alloc.0.live1257();
        let reachable = map.estimated_heap_bytes();
        let reserve = path
            .checked_add(growth)
            .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
        self.reserve_plan_layout1253(reserve)?;
        let (next, old) = std::mem::take(map).into_insert1085(key, value);
        *map = next;
        if alloc.0.is_funded1264() {
            let after = alloc.0.live1257();
            let refund = reserve
                .checked_add(before)
                .and_then(|n| n.checked_sub(after))
                .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
            self.release_plan_layout1253(refund);
        } else {
            settle_hot_layout1248(self, reserve, path, reachable, map.estimated_heap_bytes())?;
        }
        Ok(old)
    }
    pub fn remove_replay_map1264<K: Ord + Clone, V: Clone>(
        &mut self,
        map: &mut kernel_persistent::AllocatedOrdMap1257<K, V, ReplayBackingAllocation1257>,
        key: &K,
    ) -> Result<V, RelQueryError> {
        let path = map
            .cow_remove_path_layout1245(key)
            .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
        let growth = map
            .private_insert_layout_bound1240()
            .and_then(|b| b.checked_mul(2))
            .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
        let alloc = map.allocator1257().clone();
        let before = alloc.0.live1257();
        let reachable = map.estimated_heap_bytes();
        let reserve = path
            .checked_add(growth)
            .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
        self.reserve_plan_layout1253(reserve)?;
        let (next, old) = std::mem::take(map).into_remove1085(key);
        *map = next;
        if alloc.0.is_funded1264() {
            let after = alloc.0.live1257();
            let refund = reserve
                .checked_add(before)
                .and_then(|n| n.checked_sub(after))
                .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
            self.release_plan_layout1253(refund);
        } else {
            settle_hot_layout1248(self, reserve, path, reachable, map.estimated_heap_bytes())?;
        }
        old.ok_or_else(invalid)
    }
    pub fn edit_explicit_index1666<K: Ord + Clone, V: Clone>(
        &mut self,
        map: &mut kernel_persistent::AllocatedOrdMap1257<K, V, ReplayBackingAllocation1257>,
        key: K,
        value: Option<V>,
        mut compare: impl FnMut(&K, &K, &mut Self) -> Result<std::cmp::Ordering, RelQueryError>,
    ) -> Result<Option<V>, RelQueryError> {
        use RelQueryError::OccurrenceWorkBudgetExceeded1105 as Budget;
        let alloc = self.replay_backing_allocator1257()?;
        let before = alloc.0.live1257();
        let reachable = map.estimated_heap_bytes();
        let growth = map
            .private_insert_layout_bound1240()
            .and_then(|b| {
                if value.is_some() {
                    Some(b)
                } else {
                    b.checked_mul(2)
                }
            })
            .ok_or(Budget)?;
        let mut reservation = None;
        let admit = |work: &mut Self, path: Option<usize>| {
            let path = path.ok_or(Budget)?;
            let bytes = path.checked_add(growth).ok_or(Budget)?;
            work.reserve_plan_layout1253(bytes)?;
            reservation = Some((path, bytes));
            Ok(())
        };
        map.set_allocator1257(alloc.clone());
        let previous = match value {
            Some(value) => {
                map.try_insert_state1666(key, value, self, |w, a, b| compare(a, b, w), admit)
            }
            None => map.try_remove_state1666(&key, self, |w, a, b| compare(a, b, w), admit),
        };
        map.set_allocator1257(Default::default());
        let previous = previous?;
        if let Some((path, bytes)) = reservation {
            if alloc.0.is_funded1264() {
                let refund = bytes
                    .checked_add(before)
                    .and_then(|n| n.checked_sub(alloc.0.live1257()))
                    .ok_or(Budget)?;
                self.release_plan_layout1253(refund);
            } else {
                settle_hot_layout1248(self, bytes, path, reachable, map.estimated_heap_bytes())?;
            }
        }
        Ok(previous)
    }
    pub fn into_shared_preview_reservation1252(self) -> Option<CoveredPreviewReservation1252> {
        self.shared_preview1252
    }
    pub fn covered_scratch_peak1241(&self) -> usize {
        self.covered_scratch_peak1241
    }
    pub fn source_capture_live1255(&self) -> usize {
        self.capture_live1241
    }
    fn covered_live1241(&mut self, capture: usize, rank: usize) -> Result<usize, RelQueryError> {
        let live = capture
            .checked_add(rank)
            .and_then(|n| n.checked_add(self.normalization_live1242))
            .and_then(|n| n.checked_add(self.key_backing_reserved1243))
            .and_then(|n| n.checked_add(self.message_live1244))
            .and_then(|n| n.checked_add(self.semantic_entry_live1261))
            .and_then(|n| n.checked_add(self.cold_scan_live1265))
            .and_then(|n| n.checked_add(self.cold_placement_resident1349))
            .and_then(|n| n.checked_add(self.cold_catalog_live1375))
            .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
        if live > self.covered_scratch_limit1241 {
            return Err(RelQueryError::OccurrenceWorkBudgetExceeded1105);
        }
        if let Some(reservation) = self.shared_preview1252.as_mut() {
            reservation.grow_to(live)?;
        }
        Ok(live)
    }
    pub fn message_peak1244(&self) -> usize {
        self.message_peak1244
    }
    pub(crate) fn reserve_message1244(&mut self, bytes: usize) -> Result<(), RelQueryError> {
        let base = self.message_live1244;
        self.message_live1244 = base
            .checked_add(bytes)
            .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
        let live = match self.covered_live1241(self.capture_live1241, self.rank_scratch_live1235) {
            Ok(live) => live,
            Err(err) => {
                self.message_live1244 = base;
                return Err(err);
            }
        };
        self.message_peak1244 = self.message_peak1244.max(self.message_live1244);
        self.covered_scratch_peak1241 = self.covered_scratch_peak1241.max(live);
        Ok(())
    }
    pub(crate) fn release_message1244(&mut self, bytes: usize) {
        self.message_live1244 = self
            .message_live1244
            .checked_sub(bytes)
            .expect("owned message reservation");
    }
    fn with_message1244<T>(
        &mut self,
        bytes: usize,
        f: impl FnOnce(&mut Self) -> Result<T, RelQueryError>,
    ) -> Result<T, RelQueryError> {
        self.reserve_message1244(bytes)?;
        let result = f(self);
        self.release_message1244(bytes);
        result
    }
    fn with_hot_message_owner1245<T>(
        &mut self,
        f: impl FnOnce(&mut Self) -> Result<T, RelQueryError>,
    ) -> Result<T, RelQueryError> {
        let base = self.message_live1244;
        let result = f(self);
        if result.is_err() {
            self.message_live1244 = base;
        }
        result
    }
    /// A native physical cut with a preview fund transfers exactly the
    /// observer-backed persistent pages; an unfunded measurement owns only
    /// scoped scratch, because there is no lifetime fund in that context.
    pub fn with_physical_plan_scope1646<T, E>(
        &mut self,
        f: impl FnOnce(&mut Self) -> Result<T, E>,
    ) -> Result<T, E> {
        let base = self.message_live1244;
        let result = f(self);
        if self.shared_preview1252.is_none() || result.is_err() {
            self.message_live1244 = base;
        }
        result
    }
    /// Reuse the covered message ledger for private physical-plan metadata.
    /// Callers must reserve before allocating and release only after the backing dies.
    pub fn reserve_plan_layout1253(&mut self, bytes: usize) -> Result<(), RelQueryError> {
        self.reserve_message1244(bytes)
    }
    pub fn release_plan_layout1253(&mut self, bytes: usize) {
        self.release_message1244(bytes)
    }
    pub fn insert_plan_map1253<K: Ord + Clone, V: Clone>(
        &mut self,
        map: &mut PersistentOrdMap<K, V>,
        key: K,
        value: V,
    ) -> Result<Option<V>, RelQueryError> {
        hot_insert1245(map, key, value, self)
    }
    pub fn remove_plan_map1468<K: Ord + Clone, V: Clone>(
        &mut self,
        map: &mut PersistentOrdMap<K, V>,
        key: &K,
    ) -> Result<V, RelQueryError> {
        hot_remove1245(map, key, self)
    }
    pub fn normalization_peak1242(&self) -> usize {
        self.normalization_peak1242
    }
    pub(crate) fn begin_semantic_entries1261(
        &mut self,
        binding: &kernel_semantics::SchemaBinding,
        reg: &SemanticRegistry,
    ) {
        let context = binding.pinned_context();
        if let Some(entries) = self.semantic_entries1261.as_mut() {
            if reg.shares_validation_epoch(&entries.epoch)
                && Arc::ptr_eq(&entries.context, &context)
            {
                return;
            }
        }
        self.clear_semantic_entries1261();
        self.semantic_entries1261 = Some(SemanticEntries1261 {
            definitions: context.schema.structural_equivalences().count(),
            context,
            epoch: reg.validation_epoch(),
            checked: PersistentOrdMap::default(),
        });
    }
    fn clear_semantic_entries1261(&mut self) {
        drop(self.semantic_entries1261.take());
        self.semantic_entry_live1261 = 0;
    }
    fn semantic_error1261(err: kernel_semantics::SemanticError) -> RelQueryError {
        if matches!(
            err,
            kernel_semantics::SemanticError::CanonicalWorkBudgetExceeded1261
        ) {
            RelQueryError::OccurrenceWorkBudgetExceeded1105
        } else {
            err.into()
        }
    }
    fn scope_structural_entry1261(
        &mut self,
        ctx: &SemanticContext,
        reg: &SemanticRegistry,
        eq: SemanticId,
    ) -> Result<(), RelQueryError> {
        let entries = self.semantic_entries1261.as_ref().ok_or_else(invalid)?;
        if !std::ptr::eq(entries.context.as_ref(), ctx)
            || !reg.shares_validation_epoch(&entries.epoch)
        {
            return Err(invalid());
        }
        if entries.checked.contains_key(&eq) {
            return Ok(());
        }
        let (proof, visits) = reg
            .verify_equivalence_entry1261(entries.context.clone(), eq, self.remaining())
            .map_err(Self::semantic_error1261)?;
        self.charge(visits)?;
        self.validation_visits1261 = self
            .validation_visits1261
            .checked_add(visits)
            .ok_or_else(invalid)?;
        let entries = self.semantic_entries1261.as_ref().unwrap();
        let path = entries
            .checked
            .cow_path_layout1245(&eq, true)
            .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
        let growth = entries
            .checked
            .private_insert_layout_bound1240()
            .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
        let before = self.semantic_entry_live1261;
        let envelope = hot_add1245(before, hot_add1245(path, growth)?)?;
        self.semantic_entry_live1261 = envelope;
        let live = match self.covered_live1241(self.capture_live1241, self.rank_scratch_live1235) {
            Ok(live) => live,
            Err(err) => {
                self.semantic_entry_live1261 = before;
                return Err(err);
            }
        };
        self.covered_scratch_peak1241 = self.covered_scratch_peak1241.max(live);
        let entries = self.semantic_entries1261.as_mut().unwrap();
        let (checked, old) = std::mem::take(&mut entries.checked).into_insert1085(eq, proof);
        debug_assert!(old.is_none());
        self.semantic_entry_live1261 = checked.estimated_heap_bytes();
        debug_assert!(self.semantic_entry_live1261 <= envelope);
        entries.checked = checked;
        Ok(())
    }
    fn with_normalization1242<T>(
        &mut self,
        bytes: usize,
        f: impl FnOnce(&mut Self) -> Result<T, RelQueryError>,
    ) -> Result<T, RelQueryError> {
        let base = self.normalization_live1242;
        self.normalization_live1242 = base
            .checked_add(bytes)
            .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
        let live = match self.covered_live1241(self.capture_live1241, self.rank_scratch_live1235) {
            Ok(live) => live,
            Err(err) => {
                self.normalization_live1242 = base;
                return Err(err);
            }
        };
        self.covered_scratch_peak1241 = self.covered_scratch_peak1241.max(live);
        self.normalization_peak1242 = self.normalization_peak1242.max(self.normalization_live1242);
        let result = f(self);
        self.normalization_live1242 = base;
        result
    }
    pub fn key_backing_reserved1243(&self) -> usize {
        self.key_backing_reserved1243
    }
    fn reserve_key_backing1243(&mut self, bytes: usize) -> Result<(), RelQueryError> {
        let base = self.key_backing_reserved1243;
        self.key_backing_reserved1243 = base
            .checked_add(bytes)
            .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
        let live = match self.covered_live1241(self.capture_live1241, self.rank_scratch_live1235) {
            Ok(live) => live,
            Err(err) => {
                self.key_backing_reserved1243 = base;
                return Err(err);
            }
        };
        self.covered_scratch_peak1241 = self.covered_scratch_peak1241.max(live);
        Ok(())
    }
    pub(crate) fn key_backing_bound1243(&mut self, value: &Value) -> Result<usize, RelQueryError> {
        let mut remaining = kernel_semantics::semantic_value_work_estimate(value).payload_bytes;
        kernel_semantics::canonical_key_backing_bound_observed1390(value, &mut |reads| {
            remaining = remaining.checked_sub(reads)?;
            self.canonical_text_requested1274 =
                self.canonical_text_requested1274.checked_add(reads)?;
            Some(())
        })
        .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)
    }
    fn ascii_fold_key1302(
        &mut self,
        text: &kernel_model::PayloadText,
    ) -> Result<kernel_model::PayloadText, RelQueryError> {
        use cfmd_allocator::ObservedPayloadBuildError1301::{
            Element, InvalidLength, LayoutOrAllocation,
        };
        let base = self.key_backing_reserved1243;
        let observer = if text.is_inline() {
            None
        } else {
            self.replay_backing_allocator1257()?
                .0
                .0
                .map(|owner| owner as Arc<dyn cfmd_allocator::PayloadLifetimeObserver1301>)
        };
        let fold = text
            .ascii_lowercase_admitted1302(observer, |read, layout| {
                let requested = self
                    .canonical_text_requested1274
                    .checked_add(read)
                    .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
                if layout > 0 {
                    self.reserve_key_backing1243(layout)?;
                }
                self.canonical_text_requested1274 = requested;
                Ok(())
            })
            .map_err(|error| match error {
                Element(error) => error,
                InvalidLength => invalid(),
                LayoutOrAllocation => RelQueryError::OccurrenceWorkBudgetExceeded1105,
            });
        if fold.is_err() {
            self.key_backing_reserved1243 = base;
        }
        fold
    }
    /// Return the original canonical key with its owned requested layout
    /// reserved until its eager caller retires the key. Constructor-local
    /// folding and comparison bytes are metered against input-shaped bounds.
    pub(crate) fn cold_eager_eq_key1423(
        &mut self,
        context: &SemanticContext,
        registry: &SemanticRegistry,
        equivalence: SemanticId,
        value: &Value,
    ) -> Result<(kernel_semantics::CanonicalEqKey, usize), RelQueryError> {
        if !self.cold_native_scan1265 {
            return Ok((
                registry.canonical_equivalence_key(context, equivalence, value)?,
                0,
            ));
        }
        let budget = || RelQueryError::OccurrenceWorkBudgetExceeded1105;
        let primitive = registry.resolve_primitive_equivalence(context, equivalence)?;
        let borrowed = matches!(value, Value::Text(_))
            && primitive
                .is_some_and(|p| p.contract() == kernel_semantics::EquivalenceModule::TextExact);
        let backing = if borrowed {
            0
        } else {
            self.key_backing_bound1243(value)?
        };
        let scratch = kernel_semantics::canonical_normalization_scratch_bound1242(value)
            .ok_or_else(budget)?;
        let validation = SemanticRegistry::equivalence_validation_layout1425(context, equivalence)
            .ok_or_else(budget)?;
        let temporary = scratch.checked_add(validation).ok_or_else(budget)?;
        let aggregate = backing.checked_add(temporary).ok_or_else(budget)?;
        let shape = kernel_semantics::semantic_value_work_estimate(value);
        let limit = kernel_semantics::canonical_key_events_bound1261(
            value,
            context.schema.structural_equivalences().len(),
        )
        .ok_or_else(budget)?;
        let atoms = shape
            .value_nodes
            .checked_mul(3)
            .and_then(|n| n.checked_mul(limit))
            .ok_or_else(budget)?;
        let bytes = cold_borrowed_gamma_text_bound1419(value).ok_or_else(budget)?;
        let mut fold_left = shape.payload_bytes.checked_mul(2).ok_or_else(budget)?;
        self.reserve_cold_extra1307(aggregate)?;
        let result = registry.canonical_equivalence_key_cold_metered1423(
            context,
            equivalence,
            value,
            limit,
            atoms,
            bytes,
            |reads, layout| {
                use kernel_semantics::SemanticError::CanonicalWorkBudgetExceeded1261 as Error;
                if (reads == 0 && layout > validation) || (reads != 0 && layout > backing) {
                    return Err(Error);
                }
                fold_left = fold_left.checked_sub(reads).ok_or(Error)?;
                self.canonical_text_requested1274 = self
                    .canonical_text_requested1274
                    .checked_add(reads)
                    .ok_or(Error)?;
                Ok(())
            },
        );
        let (key, work) = match result {
            Ok(data) => data,
            Err(error) => {
                self.release_cold_extra1307(aggregate);
                return Err(Self::semantic_error1261(error));
            }
        };
        self.release_cold_extra1307(temporary);
        self.validation_visits1261 = self
            .validation_visits1261
            .checked_add(work.validation_units1261())
            .ok_or_else(budget)?;
        self.canonical_key_work1261 = self
            .canonical_key_work1261
            .checked_add(work.key_units1261())
            .ok_or_else(budget)?;
        self.canonical_atoms1274 = self
            .canonical_atoms1274
            .checked_add(work.comparison_atoms1274)
            .ok_or_else(budget)?;
        self.canonical_text_requested1274 = self
            .canonical_text_requested1274
            .checked_add(work.comparison_bytes1274)
            .ok_or_else(budget)?;
        Ok((key, backing))
    }

    pub(crate) fn cold_eager_order_key1429(
        &mut self,
        context: &SemanticContext,
        registry: &SemanticRegistry,
        ordering: SemanticId,
        value: &Value,
    ) -> Result<(CanonicalOrderKey, usize), RelQueryError> {
        assert!(self.cold_native_scan1265);
        let budget = || RelQueryError::OccurrenceWorkBudgetExceeded1105;
        let borrowed = matches!(value, Value::Text(_))
            && context.schema.structural_ordering(ordering).is_none()
            && registry
                .resolve_primitive_ordering(context, ordering)?
                .contract()
                == kernel_semantics::OrderingModule::TextBinary;
        let backing = if borrowed {
            0
        } else {
            self.key_backing_bound1243(value)?
        };
        let scratch = kernel_semantics::canonical_normalization_scratch_bound1242(value)
            .ok_or_else(budget)?;
        let aggregate = backing.checked_add(scratch).ok_or_else(budget)?;
        let shape = kernel_semantics::semantic_value_work_estimate(value);
        let limit = kernel_semantics::canonical_key_events_bound1261(
            value,
            context.schema.structural_orderings().len(),
        )
        .ok_or_else(budget)?;
        let atoms = shape
            .value_nodes
            .checked_mul(3)
            .and_then(|n| n.checked_mul(limit))
            .ok_or_else(budget)?;
        // Case-fold-then-binary order can read raw and normalized peers.
        let bytes = cold_borrowed_gamma_text_bound1419(value)
            .and_then(|n| n.checked_mul(2))
            .ok_or_else(budget)?;
        let mut fold_left = shape.payload_bytes.checked_mul(2).ok_or_else(budget)?;
        self.reserve_cold_extra1307(aggregate)?;
        let result = registry.canonical_order_key_cold_metered1429(
            context,
            ordering,
            value,
            limit,
            atoms,
            bytes,
            |reads, layout| {
                use kernel_semantics::SemanticError::CanonicalWorkBudgetExceeded1261 as Error;
                if layout > backing {
                    return Err(Error);
                }
                fold_left = fold_left.checked_sub(reads).ok_or(Error)?;
                self.canonical_text_requested1274 = self
                    .canonical_text_requested1274
                    .checked_add(reads)
                    .ok_or(Error)?;
                Ok(())
            },
        );
        let (key, work) = match result {
            Ok(data) => data,
            Err(error) => {
                self.release_cold_extra1307(aggregate);
                return Err(Self::semantic_error1261(error));
            }
        };
        self.release_cold_extra1307(scratch);
        self.canonical_key_work1261 = self
            .canonical_key_work1261
            .checked_add(work.key_units1261())
            .ok_or_else(budget)?;
        self.canonical_atoms1274 = self
            .canonical_atoms1274
            .checked_add(work.comparison_atoms1274)
            .ok_or_else(budget)?;
        self.canonical_text_requested1274 = self
            .canonical_text_requested1274
            .checked_add(work.comparison_bytes1274)
            .ok_or_else(budget)?;
        Ok((key, backing))
    }

    pub(crate) fn validate_cold_gamma_type1433(
        &mut self,
        value: &Value,
        ty: &kernel_schema::TypeExpr,
    ) -> Result<bool, RelQueryError> {
        let budget = || RelQueryError::OccurrenceWorkBudgetExceeded1105;
        let (nodes, binders, bytes) =
            crate::relational_operators::cold_type_validation_shape1433(ty).ok_or_else(budget)?;
        let value_nodes = kernel_semantics::semantic_value_work_estimate(value).value_nodes;
        let limit = nodes
            .checked_add(1)
            .and_then(|n| n.checked_mul(value_nodes))
            .and_then(|n| n.checked_mul(binders.checked_add(1)?))
            .ok_or_else(budget)?;
        self.reserve_cold_extra1307(bytes)?;
        let result = crate::relational_operators::cold_value_shape_matches_type1433(
            value, ty, binders, limit,
        );
        self.release_cold_extra1307(bytes);
        let (valid, visited) = result?;
        self.validation_visits1261 = self
            .validation_visits1261
            .checked_add(visited)
            .ok_or_else(budget)?;
        Ok(valid)
    }

    pub(crate) fn matches_cold_physical_gamma1399(
        &mut self,
        eq: &kernel_semantics::CompiledEquivalence,
        value: &Value,
        key: &kernel_semantics::CanonicalEqKey,
    ) -> Result<bool, RelQueryError> {
        use kernel_semantics::CanonicalBorrowMatchEvent1399::{
            Atom, EnterFinite, ExitFinite, TextReadBytes,
        };
        let overflow = || RelQueryError::OccurrenceWorkBudgetExceeded1105;
        let mut bytes = cold_borrowed_gamma_text_bound1419(value).ok_or_else(overflow)?;
        let mut finite = None;
        let mut rejected = None;
        let result = eq.matches_canonical_key_observed1399(value, key, |event| {
            let checked = (|| {
                match event {
                    Atom => {
                        self.canonical_atoms1274 = self
                            .canonical_atoms1274
                            .checked_add(1)
                            .ok_or_else(overflow)?;
                    }
                    TextReadBytes(want) => {
                        bytes = bytes.checked_sub(want).ok_or_else(overflow)?;
                        self.canonical_text_requested1274 = self
                            .canonical_text_requested1274
                            .checked_add(want)
                            .ok_or_else(overflow)?;
                    }
                    EnterFinite(value) => {
                        if finite.is_some() {
                            return Err(invalid());
                        }
                        let backing = self.key_backing_bound1243(value)?;
                        let scratch =
                            kernel_semantics::canonical_normalization_scratch_bound1242(value)
                                .ok_or_else(overflow)?;
                        let total = backing.checked_add(scratch).ok_or_else(overflow)?;
                        self.reserve_native_cold_layout1348(total)?;
                        finite = Some(total);
                    }
                    ExitFinite => {
                        self.release_native_cold_layout1348(finite.take().ok_or_else(invalid)?)
                    }
                }
                Ok::<(), RelQueryError>(())
            })();
            checked.map_err(|error| {
                rejected = Some(error);
                kernel_semantics::SemanticError::CanonicalWorkBudgetExceeded1261
            })
        });
        if let Some(error) = rejected {
            return Err(error);
        }
        result.map_err(Self::semantic_error1261)
    }

    pub(crate) fn compare_cold_gamma_cells1364(
        &mut self,
        left: &[kernel_semantics::CanonicalEqKey],
        right: &[kernel_semantics::CanonicalEqKey],
    ) -> Result<std::cmp::Ordering, RelQueryError> {
        let mut probe = CanonicalProbe1298::for_cells1364(right, 1)?;
        let result = probe.compare_cells1364(left, right);
        self.settle_canonical_probe1298(probe)?;
        result
    }
    pub(crate) fn edit_existing_cold_gamma1364<
        'a,
        V: Clone,
        A: kernel_persistent::MapAllocation1257,
    >(
        &mut self,
        map: &'a mut kernel_persistent::AllocatedOrdMap1257<CanonicalRowKey, V, A>,
        key: &[kernel_semantics::CanonicalEqKey],
    ) -> Result<(Option<&'a mut V>, usize), RelQueryError> {
        let mut probe = CanonicalProbe1298::for_cells1364(key, map.lookup_comparison_bound1276())?;
        let mut admitted = 0;
        let found = map.try_get_mut_admitted1298(
            key,
            |candidate, key| probe.compare_cells1364(candidate.as_slice(), key),
            |bytes| {
                admitted = bytes.ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
                self.reserve_native_cold_layout1348(admitted)
            },
        );
        self.settle_canonical_probe1298(probe)?;
        Ok((found?, admitted))
    }
    pub(crate) fn insert_cold_gamma1364<V: Clone, A: kernel_persistent::MapAllocation1257>(
        &mut self,
        map: &mut kernel_persistent::AllocatedOrdMap1257<CanonicalRowKey, V, A>,
        key: CanonicalRowKey,
        value: V,
    ) -> Result<usize, RelQueryError> {
        let budget = || RelQueryError::OccurrenceWorkBudgetExceeded1105;
        let growth = map.private_insert_layout_bound1240().ok_or_else(budget)?;
        let mut probe = CanonicalProbe1298::new(&key, map.lookup_comparison_bound1276())?;
        let mut admitted = 0;
        let old = map.try_insert_admitted1298(
            key,
            value,
            |candidate, key| probe.compare(candidate, key),
            |copies| {
                admitted = copies
                    .ok_or_else(budget)?
                    .checked_add(growth)
                    .ok_or_else(budget)?;
                self.reserve_native_cold_layout1348(admitted)
            },
        );
        self.settle_canonical_probe1298(probe)?;
        if old?.is_some() {
            return Err(invalid());
        }
        Ok(admitted)
    }
    pub(crate) fn begin_cold_gamma_backing1362(&self) -> usize {
        assert!(self.cold_native_scan1265);
        self.key_backing_reserved1243
    }
    pub(crate) fn settle_cold_gamma_backing1362(
        &mut self,
        base: usize,
        retained: bool,
    ) -> Result<(), RelQueryError> {
        assert!(self.cold_native_scan1265);
        let fresh = self
            .key_backing_reserved1243
            .checked_sub(base)
            .ok_or_else(invalid)?;
        if retained {
            self.cold_placement_resident1349 =
                hot_add1245(self.cold_placement_resident1349, fresh)?;
        }
        self.key_backing_reserved1243 = base;
        Ok(())
    }
    pub(crate) fn eq_key1242(
        &mut self,
        ctx: &SemanticContext,
        reg: &SemanticRegistry,
        eq: SemanticId,
        value: &Value,
    ) -> Result<kernel_semantics::CanonicalEqKey, RelQueryError> {
        let bytes = kernel_semantics::canonical_normalization_scratch_bound1242(value)
            .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
        let primitive = reg.resolve_primitive_equivalence(ctx, eq)?;
        if let Value::Text(text) = value {
            if primitive.is_some_and(|resolved| {
                resolved.contract() == kernel_semantics::EquivalenceModule::TextAsciiCaseInsensitive
            }) {
                return Ok(kernel_semantics::CanonicalEqKey::TextAsciiCaseInsensitive(
                    self.ascii_fold_key1302(text)?,
                ));
            }
        }
        let owner = if primitive.is_none() {
            self.replay_backing_allocator1257()?
                .0
                .0
                .map(|fund| fund as Arc<dyn cfmd_allocator::PayloadLifetimeObserver1301>)
        } else {
            None
        };
        // Observed structural keys perform layout admission at the real
        // allocating constructor. Borrowed source backing is never charged.
        let backing = if owner.is_some()
            || (matches!(value, Value::Text(_))
                && primitive.is_some_and(|resolved| {
                    resolved.contract() == kernel_semantics::EquivalenceModule::TextExact
                })) {
            0
        } else {
            self.key_backing_bound1243(value)?
        };
        if primitive.is_none() {
            self.scope_structural_entry1261(ctx, reg, eq)?;
        }
        let base = self.key_backing_reserved1243;
        self.reserve_key_backing1243(backing)?;
        let result = self.with_normalization1242(bytes, |work| {
            if let Some(primitive) = primitive {
                return Ok(primitive.canonical_key(value)?);
            }
            let entries = work.semantic_entries1261.as_ref().ok_or_else(invalid)?;
            let proof = entries.checked.get(&eq).ok_or_else(invalid)?;
            let envelope =
                kernel_semantics::canonical_key_events_bound1261(value, entries.definitions)
                    .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
            // This policy is a separate, source-shaped operation envelope.
            // Do not debit canonical calls as if they were legacy graph
            // transitions, bytes or physical residual-page visits.
            let (key, visits) = if let Some(owner) = owner {
                let proof = proof.clone();
                let mut rejected = None;
                let measured = proof.canonical_key_typed_observed1304(
                    reg,
                    value,
                    envelope,
                    owner,
                    |reads, layout| {
                        let admitted = (|| {
                            let total = work
                                .canonical_text_requested1274
                                .checked_add(reads)
                                .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
                            if layout > 0 {
                                work.reserve_key_backing1243(layout)?;
                            }
                            work.canonical_text_requested1274 = total;
                            Ok::<(), RelQueryError>(())
                        })();
                        admitted.map_err(|error| {
                            rejected = Some(error);
                            kernel_semantics::SemanticError::CanonicalWorkBudgetExceeded1261
                        })
                    },
                );
                if let Some(error) = rejected {
                    return Err(error);
                }
                measured.map_err(Self::semantic_error1261)?
            } else {
                proof
                    .canonical_key_typed1274(reg, value, envelope)
                    .map_err(Self::semantic_error1261)?
            };
            work.canonical_key_work1261 = work
                .canonical_key_work1261
                .checked_add(visits.key_units1261())
                .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
            work.canonical_atoms1274 = work
                .canonical_atoms1274
                .checked_add(visits.comparison_atoms1274)
                .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
            work.canonical_text_requested1274 = work
                .canonical_text_requested1274
                .checked_add(visits.comparison_bytes1274)
                .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
            Ok(key)
        });
        if result.is_err() {
            self.key_backing_reserved1243 = base;
        }
        result
    }
    fn order_key1242(
        &mut self,
        ctx: &SemanticContext,
        reg: &SemanticRegistry,
        ord: SemanticId,
        value: &Value,
    ) -> Result<CanonicalOrderKey, RelQueryError> {
        let bytes = kernel_semantics::canonical_normalization_scratch_bound1242(value)
            .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
        let primitive = if ctx.schema.structural_ordering(ord).is_none() {
            Some(reg.resolve_primitive_ordering(ctx, ord)?)
        } else {
            None
        };
        if let (Value::Text(text), Some(resolved)) = (value, primitive) {
            use kernel_semantics::OrderingModule::{
                TextAsciiCaseInsensitive, TextAsciiCaseInsensitiveThenBinary,
            };
            match resolved.contract() {
                TextAsciiCaseInsensitive => {
                    return Ok(CanonicalOrderKey::TextAsciiCaseInsensitive(
                        self.ascii_fold_key1302(text)?,
                    ));
                }
                TextAsciiCaseInsensitiveThenBinary => {
                    return Ok(CanonicalOrderKey::TextAsciiCaseInsensitiveThenBinary(
                        self.ascii_fold_key1302(text)?,
                        text.clone(),
                    ));
                }
                _ => (),
            }
        }
        let owner = if primitive.is_none() {
            self.replay_backing_allocator1257()?
                .0
                .0
                .map(|fund| fund as Arc<dyn cfmd_allocator::PayloadLifetimeObserver1301>)
        } else {
            None
        };
        let backing = if owner.is_some()
            || (matches!(value, Value::Text(_))
                && primitive.is_some_and(|contract| {
                    contract.contract() == kernel_semantics::OrderingModule::TextBinary
                })) {
            0
        } else {
            self.key_backing_bound1243(value)?
        };
        let base = self.key_backing_reserved1243;
        self.reserve_key_backing1243(backing)?;
        let result = self.with_normalization1242(bytes, |work| {
            if let Some(primitive) = primitive {
                return Ok(primitive.canonical_key(value)?);
            }
            let envelope = kernel_semantics::canonical_key_events_bound1261(
                value,
                ctx.schema.structural_orderings().count(),
            )
            .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
            let (key, visits) = if let Some(owner) = owner {
                let mut rejected = None;
                let measured = reg.canonical_order_key_typed_observed1305(
                    ctx,
                    ord,
                    value,
                    envelope,
                    owner,
                    |reads, layout| {
                        let admitted = (|| {
                            let total = work
                                .canonical_text_requested1274
                                .checked_add(reads)
                                .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
                            if layout > 0 {
                                work.reserve_key_backing1243(layout)?;
                            }
                            work.canonical_text_requested1274 = total;
                            Ok::<(), RelQueryError>(())
                        })();
                        admitted.map_err(|error| {
                            rejected = Some(error);
                            kernel_semantics::SemanticError::CanonicalWorkBudgetExceeded1261
                        })
                    },
                );
                if let Some(error) = rejected {
                    return Err(error);
                }
                measured.map_err(Self::semantic_error1261)?
            } else {
                reg.canonical_order_key_typed1293(ctx, ord, value, envelope)
                    .map_err(Self::semantic_error1261)?
            };
            work.canonical_key_work1261 = work
                .canonical_key_work1261
                .checked_add(visits.key_units1261())
                .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
            work.canonical_atoms1274 = work
                .canonical_atoms1274
                .checked_add(visits.comparison_atoms1274)
                .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
            work.canonical_text_requested1274 = work
                .canonical_text_requested1274
                .checked_add(visits.comparison_bytes1274)
                .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
            Ok(key)
        });
        if result.is_err() {
            self.key_backing_reserved1243 = base;
        }
        result
    }
    fn settle_canonical_probe1298(
        &mut self,
        probe: CanonicalProbe1298,
    ) -> Result<(), RelQueryError> {
        let overflow = || RelQueryError::OccurrenceWorkBudgetExceeded1105;
        self.canonical_probe_calls1276 = self
            .canonical_probe_calls1276
            .checked_add(probe.calls)
            .ok_or_else(overflow)?;
        self.canonical_atoms1274 = self
            .canonical_atoms1274
            .checked_add(probe.atoms)
            .ok_or_else(overflow)?;
        self.canonical_text_requested1274 = self
            .canonical_text_requested1274
            .checked_add(probe.bytes)
            .ok_or_else(overflow)?;
        Ok(())
    }
    fn lookup_canonical_key1276<'a, V: Clone, A: kernel_persistent::MapAllocation1257>(
        &mut self,
        map: &'a kernel_persistent::AllocatedOrdMap1257<CanonicalRowKey, V, A>,
        key: &CanonicalRowKey,
    ) -> Result<Option<(&'a CanonicalRowKey, &'a V)>, RelQueryError> {
        let mut probe = CanonicalProbe1298::new(key, map.lookup_comparison_bound1276())?;
        let result = map.try_get_by1276(|candidate| probe.compare(candidate, key));
        self.settle_canonical_probe1298(probe)?;
        result
    }
    /// Actual typed B1 comparison, not a row-count proxy; source-derived
    /// per-probe shape and the common placement Text cap both precede reads.
    pub(crate) fn compare_placement_class1663(
        &mut self,
        left: &[CanonicalEqKey],
        right: &[CanonicalEqKey],
    ) -> Result<std::cmp::Ordering, RelQueryError> {
        use kernel_semantics::CanonicalCompareEvent1274::{Atom, TextReadBytes};
        let overflow = || RelQueryError::OccurrenceWorkBudgetExceeded1105;
        let mut probe = CanonicalProbe1298::for_cells1364(right, 1)?;
        let result = probe.compare_cells_admitted1663(left, right, |event| {
            match event {
                Atom => self.charge(1)?,
                TextReadBytes(n) => {
                    self.placement_text_left1512 = self
                        .placement_text_left1512
                        .checked_sub(n)
                        .ok_or_else(overflow)?
                }
            }
            Ok(())
        });
        self.settle_canonical_probe1298(probe)?;
        result
    }
    pub(crate) fn b1_key_scope1489(&self) -> usize {
        self.key_backing_reserved1243
    }
    pub(crate) fn finish_b1_key_probe1489(&mut self, base: usize) {
        assert!(base <= self.key_backing_reserved1243);
        self.key_backing_reserved1243 = base;
    }
    pub(crate) fn admit_b1_tuple1489(
        &mut self,
        count: usize,
        atoms: impl IntoIterator<Item = Result<kernel_semantics::CanonicalEqKey, RelQueryError>>,
    ) -> Result<CanonicalRowKey, RelQueryError> {
        canonical_tuple_atoms1309(self, count, atoms)
    }
    fn key_tuple1243(&mut self, count: usize) -> Result<(), RelQueryError> {
        self.reserve_key_backing1243(
            CanonicalRowKey::requested_layout_bytes(count)
                .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?,
        )
    }
    pub(crate) fn charge_predicate_text1328(&mut self, n: usize) -> Result<(), RelQueryError> {
        let budget = || RelQueryError::OccurrenceWorkBudgetExceeded1105;
        let remaining = self
            .predicate_text_remaining1288
            .checked_sub(n)
            .ok_or_else(budget)?;
        let requested = self
            .predicate_text_requested1288
            .checked_add(n)
            .ok_or_else(budget)?;
        self.predicate_text_remaining1288 = remaining;
        self.predicate_text_requested1288 = requested;
        Ok(())
    }
    fn predicate1242(
        &mut self,
        predicate: &LinearIslandPredicate,
        row: &[Value],
        ctx: &SemanticContext,
        reg: &SemanticRegistry,
    ) -> Result<bool, RelQueryError> {
        let col = |i: usize| row.get(i).ok_or(RelQueryError::ColumnOutOfBounds);
        let (a, b) = match predicate {
            LinearIslandPredicate::EqConst {
                source_column,
                value,
                ..
            }
            | LinearIslandPredicate::OrderConst {
                source_column,
                value,
                ..
            } => (col(*source_column)?, value),
            LinearIslandPredicate::EqColumns {
                left_source_column,
                right_source_column,
                ..
            } => (col(*left_source_column)?, col(*right_source_column)?),
        };
        if let (Value::Text(left), Value::Text(right)) = (a, b) {
            let mut admit = |n| self.charge_predicate_text1328(n);
            match predicate {
                LinearIslandPredicate::EqConst { equivalence, .. }
                | LinearIslandPredicate::EqColumns { equivalence, .. } => {
                    if let Some(resolved) = reg.resolve_primitive_equivalence(ctx, *equivalence)?
                        && let Some(equal) =
                            resolved.compare_borrowed_text1288(left, right, &mut admit)?
                    {
                        return Ok(equal);
                    }
                }
                LinearIslandPredicate::OrderConst {
                    ordering,
                    comparison,
                    ..
                } => {
                    if ctx.schema.structural_ordering(*ordering).is_none()
                        && let Some(order) = reg
                            .resolve_primitive_ordering(ctx, *ordering)?
                            .compare_borrowed_text1288(left, right, &mut admit)?
                    {
                        use crate::OrderComparison::*;
                        return Ok(match comparison {
                            Less => order.is_lt(),
                            LessOrEqual => order.is_le(),
                            Greater => order.is_gt(),
                            GreaterOrEqual => order.is_ge(),
                        });
                    }
                }
            }
        }
        let bound = |v: &Value| {
            kernel_semantics::canonical_normalization_scratch_bound1242(v)
                .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)
        };
        // Both keys may be alive during comparison. The predicate retains none
        // of this backing. Primitive comparisons can avoid it entirely.
        let backing = self
            .key_backing_bound1243(a)?
            .checked_add(self.key_backing_bound1243(b)?)
            .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
        let bytes = bound(a)?
            .max(bound(b)?)
            .checked_add(backing)
            .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
        self.with_normalization1242(bytes, |_| predicate.accepts1218(row, ctx, reg))
    }
    pub(crate) fn admit_native_cold_predicate1653(
        &mut self,
        predicate: &LinearIslandPredicate,
        row: &[Value],
        ctx: &SemanticContext,
        reg: &SemanticRegistry,
    ) -> Result<bool, RelQueryError> {
        assert!(self.cold_native_scan1265);
        let baseline = self.cold_scan_live1265;
        let result = (|| {
            let cell = |i: usize| row.get(i).ok_or(RelQueryError::ColumnOutOfBounds);
            let equality = |work: &mut Self, a: &Value, b: &Value, eq| {
                let (a, _) = work.cold_eager_eq_key1423(ctx, reg, eq, a)?;
                let (b, _) = work.cold_eager_eq_key1423(ctx, reg, eq, b)?;
                Ok::<_, RelQueryError>(
                    work.compare_cold_gamma_cells1364(
                        std::slice::from_ref(&a),
                        std::slice::from_ref(&b),
                    )?
                    .is_eq(),
                )
            };
            match predicate {
                LinearIslandPredicate::EqConst {
                    source_column,
                    value,
                    equivalence,
                } => equality(self, cell(*source_column)?, value, *equivalence),
                LinearIslandPredicate::EqColumns {
                    left_source_column,
                    right_source_column,
                    equivalence,
                } => equality(
                    self,
                    cell(*left_source_column)?,
                    cell(*right_source_column)?,
                    *equivalence,
                ),
                LinearIslandPredicate::OrderConst {
                    source_column,
                    value,
                    ordering,
                    comparison,
                } => {
                    let input = cell(*source_column)?;
                    let (a, _) = self.cold_eager_order_key1429(ctx, reg, *ordering, input)?;
                    let (b, _) = self.cold_eager_order_key1429(ctx, reg, *ordering, value)?;
                    let shape = kernel_semantics::semantic_value_work_estimate(input)
                        .saturating_add(kernel_semantics::semantic_value_work_estimate(value));
                    let ord = self.cold_compare_order1310(&a, &b, shape)?;
                    use crate::OrderComparison::*;
                    Ok(match comparison {
                        Less => ord.is_lt(),
                        LessOrEqual => ord.is_le(),
                        Greater => ord.is_gt(),
                        GreaterOrEqual => ord.is_ge(),
                    })
                }
            }
        })();
        // Both actual predicate keys have left the closure before repayment.
        self.cold_scan_live1265 = baseline;
        result
    }
    pub fn source_capture_layout1243(rows: impl IntoIterator<Item = usize>) -> Option<usize> {
        rows.into_iter().try_fold(
            std::alloc::Layout::new::<ScanOccurrenceChange1105>().size(),
            |total, len| total.checked_add(std::alloc::Layout::array::<Value>(len).ok()?.size()),
        )
    }
    fn capture_vec1241<T>(&mut self, count: usize) -> Result<Vec<T>, RelQueryError> {
        let bytes = std::alloc::Layout::array::<T>(count)
            .map_err(|_| RelQueryError::OccurrenceWorkBudgetExceeded1105)?
            .size();
        let capture = self
            .capture_live1241
            .checked_add(bytes)
            .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
        let live = self.covered_live1241(capture, self.rank_scratch_live1235)?;
        let mut v = Vec::new();
        v.try_reserve_exact(count)
            .map_err(|_| RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
        self.capture_live1241 = capture;
        self.covered_scratch_peak1241 = self.covered_scratch_peak1241.max(live);
        Ok(v)
    }
    pub fn capture_changes1241(
        &mut self,
        count: usize,
    ) -> Result<Vec<ScanOccurrenceChange1105>, RelQueryError> {
        self.capture_vec1241(count)
    }
    pub fn capture_row1241(&mut self, row: &[Value]) -> Result<Row, RelQueryError> {
        let mut owned = self.capture_vec1241(row.len())?;
        owned.extend_from_slice(row);
        self.measure_payload_row(row);
        Ok(owned)
    }
    /// The caller must drop all capture buffers before returning. Returned
    /// graph/delta owners have independent backing, not the capture vectors.
    pub fn with_capture_scope1241<T, E>(
        &mut self,
        f: impl FnOnce(&mut Self) -> Result<T, E>,
    ) -> Result<T, E> {
        let base = self.capture_live1241;
        let result = f(self);
        self.capture_live1241 = base;
        result
    }
    /// Scoped upper bound covering merge workspace and hot restricted tree
    /// probe maps/coordinate/limb buffers. Excludes cold and resident owners.
    pub fn rank_scratch_peak_bytes1235(&self) -> usize {
        self.rank_scratch_peak1235
    }
    pub fn rank_scratch_requested_bytes1235(&self) -> usize {
        self.rank_scratch_requested1235
    }
    fn reserve_rank_scratch1240(&mut self, bytes: usize) -> Result<(), RelQueryError> {
        let live = self
            .rank_scratch_live1235
            .checked_add(bytes)
            .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
        if live > self.rank_scratch_limit1240 {
            return Err(RelQueryError::OccurrenceWorkBudgetExceeded1105);
        }
        let covered = self.covered_live1241(self.capture_live1241, live)?;
        let requested = self
            .rank_scratch_requested1235
            .checked_add(bytes)
            .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
        self.rank_scratch_live1235 = live;
        self.rank_scratch_peak1235 = self.rank_scratch_peak1235.max(live);
        self.rank_scratch_requested1235 = requested;
        self.covered_scratch_peak1241 = self.covered_scratch_peak1241.max(covered);
        Ok(())
    }
    fn release_rank_scratch1240(&mut self, bytes: usize) {
        self.rank_scratch_live1235 = self
            .rank_scratch_live1235
            .checked_sub(bytes)
            .expect("owned rank scratch reservation");
    }
    fn with_rank_scratch1235<T>(
        &mut self,
        bytes: usize,
        f: impl FnOnce(&mut Self) -> Result<T, RelQueryError>,
    ) -> Result<T, RelQueryError> {
        self.reserve_rank_scratch1240(bytes)?;
        let result = f(self);
        self.release_rank_scratch1240(bytes);
        result
    }
    /// The probe owns all retained messages. Even a failed recursive emission
    /// drops them before restoring its caller's live reservation.
    fn with_rank_probe1240<T>(
        &mut self,
        derived_bytes: usize,
        f: impl FnOnce(&mut Self) -> Result<T, RelQueryError>,
    ) -> Result<T, RelQueryError> {
        let base = self.rank_scratch_live1235;
        let old_limit = self.rank_scratch_limit1240;
        self.rank_scratch_limit1240 = old_limit.min(
            base.checked_add(derived_bytes)
                .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?,
        );
        let result = f(self);
        self.rank_scratch_live1235 = base;
        self.rank_scratch_limit1240 = old_limit;
        result
    }
    /// Additional structural nodes and text bytes, not heap capacity.
    pub fn row_payload_units(row: &[Value]) -> usize {
        row.iter().fold(0usize, |sum, value| {
            sum.saturating_add(
                kernel_semantics::semantic_value_work_estimate(value)
                    .total_units()
                    .saturating_sub(1),
            )
        })
    }
    pub fn measure_payload_row(&mut self, row: &[Value]) {
        self.payload = self.payload.saturating_add(Self::row_payload_units(row));
    }
}
type Id = RetainedDerivation1291;
type Order = RetainedOrder1295;
type Entry = OrderedOccurrence1105;
type Members = RetainedOutputMap1264<Order>;
/// Private sorted transition table. Its pages are charged once, independent
/// of the backing shared by the entries themselves.
#[derive(Default)]
struct Desired(PersistentOrdMap<Id, Option<Entry>>);
impl Desired {
    fn new() -> Self {
        Self::default()
    }
    fn insert(
        &mut self,
        id: Id,
        entry: Option<Entry>,
        work: &mut OccurrenceWork1105,
    ) -> Result<Option<Option<Entry>>, RelQueryError> {
        hot_insert1245(&mut self.0, id, entry, work)
    }
    fn insert_absent(
        &mut self,
        id: Id,
        work: &mut OccurrenceWork1105,
    ) -> Result<(), RelQueryError> {
        if !self.0.contains_key(&id) {
            self.insert(id, None, work)?;
        }
        Ok(())
    }
    fn contains_key(&self, id: &Id) -> bool {
        self.0.contains_key(id)
    }
    fn iter(&self) -> impl Iterator<Item = (&Id, &Option<Entry>)> {
        self.0.iter()
    }
    fn suppress(
        &mut self,
        work: &mut OccurrenceWork1105,
        mut reject: impl FnMut(&Entry, &mut OccurrenceWork1105) -> Result<bool, RelQueryError>,
    ) -> Result<(), RelQueryError> {
        work.with_message1244(rank_layout1240::<Id>(self.0.len())?, |work| {
            let mut ids = Vec::with_capacity(self.0.len());
            for (id, entry) in self.0.iter() {
                if let Some(entry) = entry {
                    if reject(entry, work)? {
                        ids.push(id.clone());
                    }
                }
            }
            for id in ids {
                *hot_mut1245(&mut self.0, &id, work)? = None;
            }
            Ok(())
        })
    }
    fn release(self, work: &mut OccurrenceWork1105) {
        release_private1247(self.0, work);
    }
}
fn release_private1247<K: Ord + Clone, V: Clone>(
    map: PersistentOrdMap<K, V>,
    work: &mut OccurrenceWork1105,
) {
    let bytes = map.estimated_heap_bytes();
    drop(map);
    work.release_message1244(bytes);
}
fn owned_row1260(
    work: &mut OccurrenceWork1105,
    width: usize,
    fill: impl FnOnce(&mut Row) -> Result<(), RelQueryError>,
) -> Result<OrderedOccurrenceRow1260, RelQueryError> {
    let bytes = hot_add1245(
        rank_arc_layout1240::<ObservedOccurrenceRow1260>()?,
        rank_layout1240::<Value>(width)?,
    )?;
    let alloc = work.replay_backing_allocator1257()?;
    work.reserve_message1244(bytes)?;
    let charge = alloc.charge_header(bytes);
    let mut values = Vec::new();
    let result = values
        .try_reserve_exact(width)
        .map_err(|_| RelQueryError::OccurrenceWorkBudgetExceeded1105)
        .and_then(|_| fill(&mut values))
        .and_then(|_| {
            if values.len() == width {
                Ok(())
            } else {
                Err(invalid())
            }
        });
    if let Err(e) = result {
        drop(values);
        drop(charge);
        work.release_message1244(bytes);
        return Err(e);
    }
    Ok(OrderedOccurrenceRow1260(Arc::new(
        ObservedOccurrenceRow1260 {
            values,
            _charge: charge,
        },
    )))
}
fn scalar_row1260(
    work: &mut OccurrenceWork1105,
    value: Value,
) -> Result<OrderedOccurrenceRow1260, RelQueryError> {
    owned_row1260(work, 1, |row| {
        row.push(value);
        Ok(())
    })
}
fn projected_row1260(
    work: &mut OccurrenceWork1105,
    source: &Row,
    columns: &[usize],
) -> Result<OrderedOccurrenceRow1260, RelQueryError> {
    owned_row1260(work, columns.len(), |row| {
        for &col in columns {
            row.push(
                source
                    .get(col)
                    .ok_or(RelQueryError::ColumnOutOfBounds)?
                    .clone(),
            );
        }
        Ok(())
    })
}
fn own_identity1291(
    work: &mut OccurrenceWork1105,
    value: Derivation1105,
) -> Result<Id, RelQueryError> {
    let bytes = rank_arc_layout1240::<ObservedDerivation1291>()?;
    let allocator = work.replay_backing_allocator1257()?;
    work.reserve_message1244(bytes)?;
    Ok(RetainedDerivation1291(Arc::new(ObservedDerivation1291 {
        value,
        _charge: allocator.charge_header(bytes),
    })))
}
#[cfg(test)]
pub(crate) fn test_source_order1676(
    rank: usize,
    work: &mut OccurrenceWork1105,
) -> RetainedOrder1295 {
    own_order1295(work, OccurrenceOrder1105::Source(rank)).expect("finite test rank")
}
fn own_order1295(
    work: &mut OccurrenceWork1105,
    value: OccurrenceOrder1105,
) -> Result<Order, RelQueryError> {
    let geometry1563 =
        order_shape1336(&value).ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
    let bytes = rank_arc_layout1240::<ObservedOrder1295>()?;
    let allocator = work.replay_backing_allocator1257()?;
    work.reserve_message1244(bytes)?;
    Ok(RetainedOrder1295(Arc::new(ObservedOrder1295 {
        value,
        geometry1563,
        _charge: allocator.charge_header(bytes),
    })))
}
#[cfg(test)]
#[test]
fn cont1644_captured_bulk_scan_preserves_distinct_fifo_and_stable_id_orders() {
    let mut setup = OccurrenceWork1105::new(1 << 20);
    const N: usize = 128;
    let rows = (0..N)
        .map(|pos| CapturedScanRow1504 {
            handle: StableRowHandle {
                slot: (pos * 53) % N,
                generation: 0,
            },
            row: scalar_row1260(&mut setup, Value::I64(pos as i64)).unwrap(),
        })
        .collect::<Vec<_>>();
    let pool = Arc::new(CoveredPreviewBudget1252::new(1 << 20));
    let mut output = Output::default();
    let mut frontier = 0;
    let mut work =
        OccurrenceWork1105::new(1 << 20).with_shared_preview_budget1252(Arc::clone(&pool));
    let changes = output
        .admit_captured_scan1643(1, &rows, &mut frontier, &mut work)
        .unwrap();
    assert_eq!(frontier, N);
    assert_eq!(changes.len(), N);
    for (pos, (row, (_, entry))) in rows.iter().zip(output.order.iter()).enumerate() {
        assert_eq!(entry.order.as_ref(), &OccurrenceOrder1105::Source(pos));
        assert_eq!(entry.row.as_ptr(), row.row.as_ptr());
        let probe = Derivation1105::Scan(1, row.handle);
        assert!(Arc::ptr_eq(
            &output.ids.get(&probe).unwrap().identity.0,
            &entry.identity.0
        ));
    }
    for (slot, change) in changes.iter().enumerate() {
        assert!(change.before.is_none());
        assert_eq!(
            change.after.as_ref().unwrap().identity.as_ref(),
            &Derivation1105::Scan(
                1,
                StableRowHandle {
                    slot,
                    generation: 0
                }
            )
        );
    }
    let peak = work.covered_scratch_peak1241();
    let mut held = OccurrenceWork1105::new(1 << 20).with_covered_scratch_limit1241(peak - 1);
    let mut untouched = Output::default();
    let mut unfired = 0;
    // The test uses the same fund-header geometry as the real admission.
    held = held.with_shared_preview_budget1252(Arc::new(CoveredPreviewBudget1252::new(1 << 20)));
    assert!(matches!(
        untouched.admit_captured_scan1643(1, &rows, &mut unfired, &mut held),
        Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)
    ));
    assert!(untouched.ids.is_empty() && untouched.order.is_empty());
    assert_eq!(unfired, 0);
    drop(work);
    assert!(pool.reserved() > 0);
    drop(changes);
    assert!(pool.reserved() > 0);
    drop(output);
    assert_eq!(pool.reserved(), 0);
    println!(
        "CONT1644_BULK_CAPTURE n={N} covered_peak={peak} distinct_fifo_and_stable_order=true one_short=true same_raw_owners=true last_drop=0 PASS"
    );
}
fn push_vec1247<T>(
    vec: &mut Vec<T>,
    value: T,
    work: &mut OccurrenceWork1105,
) -> Result<(), RelQueryError> {
    if vec.len() == vec.capacity() {
        let old = rank_layout1240::<T>(vec.capacity())?;
        let capacity = vec
            .capacity()
            .checked_mul(2)
            .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?
            .max(4);
        let bytes = rank_layout1240::<T>(capacity)?;
        work.reserve_message1244(bytes)?;
        if vec.try_reserve_exact(capacity - vec.len()).is_err() {
            work.release_message1244(bytes);
            return Err(RelQueryError::OccurrenceWorkBudgetExceeded1105);
        }
        work.release_message1244(old);
    }
    vec.push(value);
    Ok(())
}
type Delta = Vec<OccurrenceChange1105>;
type NodeDeltas1233 = PersistentOrdMap<NodeId, Shared<Delta>>;
type NodeDebtChanges1233 = PersistentOrdMap<NodeId, Shared<Vec<CanonicalRowKey>>>;
type RetainedOutputMap1264<K> =
    kernel_persistent::AllocatedOrdMap1257<K, Entry, ReplayBackingAllocation1257>;
#[derive(Debug, Clone, Default)]
struct Output {
    ids: RetainedOutputMap1264<Id>,
    order: RetainedOutputMap1264<Order>,
}
impl Output {
    // Only the stable-handle roster sorts. FIFO is already monotone in
    // source visitation; the two indices point to the same Entry owners.
    fn admit_captured_scan1643(
        &mut self,
        node: NodeId,
        rows: &[CapturedScanRow1504],
        frontier: &mut usize,
        work: &mut OccurrenceWork1105,
    ) -> Result<Delta, RelQueryError> {
        if !self.ids.is_empty() || !self.order.is_empty() || *frontier != 0 {
            return Err(invalid());
        }
        let n = rows.len();
        let budget = || RelQueryError::OccurrenceWorkBudgetExceeded1105;
        let ids = rank_layout1240::<(Id, Entry)>(n)?;
        let orders = rank_layout1240::<(Order, Entry)>(n)?;
        let delta = rank_layout1240::<OccurrenceChange1105>(n)?;
        work.charge(n.checked_mul(2).ok_or_else(budget)?)?;
        work.reserve_message1244(hot_add1245(hot_add1245(ids, orders)?, delta)?)?;
        let mut by_id = Vec::new_in(cfmd_allocator::NativeAllocation);
        let mut by_order = Vec::new_in(cfmd_allocator::NativeAllocation);
        let mut changes = Vec::new();
        by_id.try_reserve_exact(n).map_err(|_| budget())?;
        by_order.try_reserve_exact(n).map_err(|_| budget())?;
        changes.try_reserve_exact(n).map_err(|_| budget())?;
        for (ordinal, row) in rows.iter().enumerate() {
            work.measure_payload_row(&row.row);
            let identity = own_identity1291(work, Derivation1105::Scan(node, row.handle))?;
            let order = own_order1295(work, OccurrenceOrder1105::Source(ordinal))?;
            let entry = Entry {
                identity: identity.clone(),
                order: order.clone(),
                row: row.row.clone(),
            };
            by_id.push((identity, entry.clone()));
            by_order.push((order, entry));
        }
        let mut monotone = true;
        for pair in by_id.windows(2) {
            work.charge(1)?;
            if pair[0].0 >= pair[1].0 {
                monotone = false;
                break;
            }
        }
        if !monotone {
            kernel_semantics::checked_canonical_sort1307(&mut by_id, |(a, _), (b, _)| {
                work.charge(1)?;
                Ok::<_, RelQueryError>(a.cmp(b))
            })?;
        }
        // Both strict order proofs are numeric adjacent scans.
        work.charge(n.saturating_sub(1).checked_mul(2).ok_or_else(budget)?)?;
        for (_, entry) in &by_id {
            changes.push(OccurrenceChange1105 {
                before: None,
                after: Some(entry.clone()),
            });
        }
        let allocator = work.replay_backing_allocator1257()?;
        let mut left = RetainedOutputMap1264::try_from_sorted_compact_in1642(
            by_id,
            allocator.clone(),
            |x, y| Ok::<_, RelQueryError>(x.cmp(y)),
            |bytes| work.reserve_message1244(bytes.ok_or_else(budget)?),
        )?
        .ok_or_else(invalid)?;
        work.release_message1244(ids);
        let mut right = RetainedOutputMap1264::try_from_sorted_compact_in1642(
            by_order,
            allocator,
            |x, y| Ok::<_, RelQueryError>(x.cmp(y)),
            |bytes| work.reserve_message1244(bytes.ok_or_else(budget)?),
        )?
        .ok_or_else(invalid)?;
        work.release_message1244(orders);
        left.set_allocator1257(Default::default());
        right.set_allocator1257(Default::default());
        self.ids = left;
        self.order = right;
        *frontier = n;
        Ok(changes)
    }
    fn apply(
        &mut self,
        wanted: Desired,
        work: &mut OccurrenceWork1105,
    ) -> Result<Delta, RelQueryError> {
        let mut attached = false;
        let result = (|| {
            let mut changes = Vec::new();
            for (id, after) in wanted.iter() {
                let before = lookup_output_identity1339(&self.ids, id, work)?.cloned();
                let same = match (before.as_ref(), after.as_ref()) {
                    (None, None) => true,
                    (Some(a), Some(b)) => {
                        identity_compare1339(&a.identity, &b.identity, work)?.is_eq()
                            && order_compare1336(&a.order, &b.order, work)?.is_eq()
                            && work.raw_rows_equal1262(&a.row, &b.row)?
                    }
                    _ => false,
                };
                if same {
                    continue;
                }
                work.charge(1)?;
                if !attached {
                    let allocation = work.replay_backing_allocator1257()?;
                    self.ids.set_allocator1257(allocation.clone());
                    self.order.set_allocator1257(allocation);
                    attached = true;
                }
                if let Some(old) = &before {
                    let by_id = edit_output_identity1339(&mut self.ids, id.clone(), None, work)?
                        .ok_or_else(invalid)?;
                    let by_order = edit_replay_output_order1337(
                        &mut self.order,
                        old.order.clone(),
                        None,
                        work,
                    )?
                    .ok_or_else(invalid)?;
                    for candidate in [by_id, by_order] {
                        if identity_compare1339(&candidate.identity, &old.identity, work)?.is_ne()
                            || order_compare1336(&candidate.order, &old.order, work)?.is_ne()
                            || !work.raw_rows_equal1262(&candidate.row, &old.row)?
                        {
                            return Err(invalid());
                        }
                    }
                }
                push_vec1247(
                    &mut changes,
                    OccurrenceChange1105 {
                        before,
                        after: after.clone(),
                    },
                    work,
                )?;
            }
            for change in &changes {
                if let Some(new) = &change.after {
                    if edit_output_identity1339(
                        &mut self.ids,
                        new.identity.clone(),
                        Some(new.clone()),
                        work,
                    )?
                    .is_some()
                        || edit_replay_output_order1337(
                            &mut self.order,
                            new.order.clone(),
                            Some(new.clone()),
                            work,
                        )?
                        .is_some()
                    {
                        return Err(invalid());
                    }
                }
            }
            Ok(changes)
        })();
        if attached {
            self.ids.set_allocator1257(Default::default());
            self.order.set_allocator1257(Default::default());
        }
        wanted.release(work);
        result
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
enum KeySpec {
    Row(Vec<SemanticId>),
    Column(usize, SemanticId),
    Group(Vec<usize>, Vec<SemanticId>),
}
fn canonical_tuple1301(
    work: &mut OccurrenceWork1105,
    count: usize,
    fill: impl FnOnce(
        &mut OccurrenceWork1105,
        Option<Arc<dyn cfmd_allocator::PayloadLifetimeObserver1301>>,
    ) -> Result<CanonicalRowKey, RelQueryError>,
) -> Result<CanonicalRowKey, RelQueryError> {
    let base = work.key_backing_reserved1243;
    let observer = if count == 0 {
        None
    } else {
        work.replay_backing_allocator1257()?
            .0
            .0
            .map(|owner| owner as Arc<dyn cfmd_allocator::PayloadLifetimeObserver1301>)
    };
    if observer.is_some() {
        work.reserve_key_backing1243(
            CanonicalRowKey::observed_requested_layout1301(count)
                .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?,
        )?;
    } else {
        work.key_tuple1243(count)?;
    }
    let result = fill(work, observer);
    if result.is_err() {
        work.key_backing_reserved1243 = base;
    }
    result
}
fn decode_tuple1301(
    count: usize,
    observer: Option<Arc<dyn cfmd_allocator::PayloadLifetimeObserver1301>>,
    atoms: impl IntoIterator<Item = Result<kernel_semantics::CanonicalEqKey, RelQueryError>>,
) -> Result<CanonicalRowKey, RelQueryError> {
    use cfmd_allocator::ObservedPayloadBuildError1301::{
        Element, InvalidLength, LayoutOrAllocation,
    };
    if let Some(observer) = observer {
        CanonicalRowKey::try_from_iter_observed1301(count, observer, atoms).map_err(|error| {
            match error {
                Element(error) => error,
                InvalidLength => invalid(),
                LayoutOrAllocation => RelQueryError::OccurrenceWorkBudgetExceeded1105,
            }
        })
    } else {
        CanonicalRowKey::try_from_iter(atoms)
    }
}
fn canonical_tuple_atoms1309(
    work: &mut OccurrenceWork1105,
    count: usize,
    atoms: impl IntoIterator<Item = Result<kernel_semantics::CanonicalEqKey, RelQueryError>>,
) -> Result<CanonicalRowKey, RelQueryError> {
    canonical_tuple1301(work, count, |_, owner| {
        decode_tuple1301(count, owner, atoms)
    })
}
impl KeySpec {
    fn lookup1248<'a, V: Clone, A: kernel_persistent::MapAllocation1257>(
        &self,
        map: &'a kernel_persistent::AllocatedOrdMap1257<CanonicalRowKey, V, A>,
        row: &Row,
        ctx: &SemanticContext,
        reg: &SemanticRegistry,
        work: &mut OccurrenceWork1105,
    ) -> Result<Option<&'a V>, RelQueryError> {
        let checkpoint = work.key_backing_reserved1243;
        let candidate = self.key(row, ctx, reg, work);
        let result = candidate
            .and_then(|key| work.lookup_canonical_key1276(map, &key))
            .map(|entry| entry.map(|(_, v)| v));
        work.key_backing_reserved1243 = checkpoint;
        result
    }
    fn key(
        &self,
        row: &Row,
        ctx: &SemanticContext,
        reg: &SemanticRegistry,
        work: &mut OccurrenceWork1105,
    ) -> Result<CanonicalRowKey, RelQueryError> {
        match self {
            Self::Group(cols, eq) => {
                if cols.len() != eq.len() {
                    return Err(RelQueryError::EquivalenceArityMismatch);
                }
                canonical_tuple1301(work, cols.len(), |work, owner| {
                    decode_tuple1301(
                        cols.len(),
                        owner,
                        cols.iter().zip(eq).map(|(&c, &e)| {
                            work.eq_key1242(
                                ctx,
                                reg,
                                e,
                                row.get(c).ok_or(RelQueryError::ColumnOutOfBounds)?,
                            )
                        }),
                    )
                })
            }
            Self::Row(eq) => {
                if row.len() != eq.len() {
                    return Err(RelQueryError::EquivalenceArityMismatch);
                }
                canonical_tuple1301(work, eq.len(), |work, owner| {
                    decode_tuple1301(
                        eq.len(),
                        owner,
                        row.iter()
                            .zip(eq)
                            .map(|(v, &e)| work.eq_key1242(ctx, reg, e, v)),
                    )
                })
            }
            Self::Column(col, eq) => {
                let value = row.get(*col).ok_or(RelQueryError::ColumnOutOfBounds)?;
                canonical_tuple1301(work, 1, |work, owner| {
                    decode_tuple1301(
                        1,
                        owner,
                        std::iter::once_with(|| work.eq_key1242(ctx, reg, *eq, value)),
                    )
                })
            }
        }
    }
}
/// A query-shaped allowance for one real comparator route. Comparison counts,
/// typed visits, and potential buffer reads are independent of heap bytes.
struct CanonicalProbe1298 {
    calls_left: usize,
    atoms_left: usize,
    bytes_left: usize,
    calls: usize,
    atoms: usize,
    bytes: usize,
}
impl CanonicalProbe1298 {
    fn new(key: &CanonicalRowKey, calls: usize) -> Result<Self, RelQueryError> {
        Self::for_cells1364(key.as_slice(), calls)
    }
    fn for_cells1364(
        key: &[kernel_semantics::CanonicalEqKey],
        calls: usize,
    ) -> Result<Self, RelQueryError> {
        let mut shape = kernel_semantics::SemanticWorkEstimate::default();
        for atom in key.iter() {
            shape = shape.saturating_add(kernel_semantics::canonical_eq_key_work_estimate(atom));
        }
        let overflow = || RelQueryError::OccurrenceWorkBudgetExceeded1105;
        Ok(Self {
            calls_left: calls,
            atoms_left: shape
                .value_nodes
                .checked_mul(3)
                .and_then(|n| n.checked_mul(calls))
                .ok_or_else(overflow)?,
            bytes_left: shape
                .payload_bytes
                .checked_mul(2)
                .and_then(|n| n.checked_mul(calls))
                .ok_or_else(overflow)?,
            calls: 0,
            atoms: 0,
            bytes: 0,
        })
    }
    fn compare(
        &mut self,
        candidate: &CanonicalRowKey,
        key: &CanonicalRowKey,
    ) -> Result<std::cmp::Ordering, RelQueryError> {
        self.compare_cells1364(candidate.as_slice(), key.as_slice())
    }
    fn compare_cells1364(
        &mut self,
        candidate: &[kernel_semantics::CanonicalEqKey],
        key: &[kernel_semantics::CanonicalEqKey],
    ) -> Result<std::cmp::Ordering, RelQueryError> {
        self.compare_cells_admitted1663(candidate, key, |_| Ok(()))
    }
    fn compare_cells_admitted1663(
        &mut self,
        candidate: &[kernel_semantics::CanonicalEqKey],
        key: &[kernel_semantics::CanonicalEqKey],
        mut admit: impl FnMut(kernel_semantics::CanonicalCompareEvent1274) -> Result<(), RelQueryError>,
    ) -> Result<std::cmp::Ordering, RelQueryError> {
        use kernel_semantics::CanonicalCompareEvent1274::{Atom, TextReadBytes};
        let overflow = || RelQueryError::OccurrenceWorkBudgetExceeded1105;
        self.calls_left = self.calls_left.checked_sub(1).ok_or_else(overflow)?;
        self.calls = self.calls.checked_add(1).ok_or_else(overflow)?;
        for (a, b) in candidate.iter().zip(key.iter()) {
            let order = a.try_compare_typed1274(b, &mut |event| {
                admit(event)?;
                let (remaining, count, request) = match event {
                    Atom => (&mut self.atoms_left, &mut self.atoms, 1),
                    TextReadBytes(n) => (&mut self.bytes_left, &mut self.bytes, n),
                };
                *remaining = remaining.checked_sub(request).ok_or_else(overflow)?;
                *count = count.checked_add(request).ok_or_else(overflow)?;
                Ok::<(), RelQueryError>(())
            })?;
            if order.is_ne() {
                return Ok(order);
            }
        }
        Ok(candidate.len().cmp(&key.len()))
    }
}
fn order_shape1336(order: &OccurrenceOrder1105) -> Option<(usize, usize)> {
    use OccurrenceOrder1105::*;
    let combine = |(a, b): (usize, usize), (c, d): (usize, usize)| {
        Some((a.checked_add(c)?, b.checked_add(d)?))
    };
    match order {
        Pair(a, b) => combine((1, 0), combine(a.0.geometry1563, b.0.geometry1563)?),
        Branch(_, child) => combine((1, 0), child.0.geometry1563),
        Top(DirectedOrder1105::Asc(key) | DirectedOrder1105::Desc(Reverse(key)), child) => combine(
            (1, 0),
            combine(key.comparison_shape1336()?, child.0.geometry1563)?,
        ),
        _ => Some((1, 0)),
    }
}
impl CanonicalProbe1298 {
    fn for_order1336(key: &Order, calls: usize) -> Result<Self, RelQueryError> {
        let overflow = || RelQueryError::OccurrenceWorkBudgetExceeded1105;
        let (atoms, bytes) = key.0.geometry1563;
        Ok(Self {
            calls_left: calls,
            atoms_left: atoms.checked_mul(calls).ok_or_else(overflow)?,
            bytes_left: bytes
                .checked_mul(2)
                .and_then(|n| n.checked_mul(calls))
                .ok_or_else(overflow)?,
            calls: 0,
            atoms: 0,
            bytes: 0,
        })
    }
    fn compare_order1336(
        &mut self,
        left: &Order,
        right: &Order,
    ) -> Result<std::cmp::Ordering, RelQueryError> {
        self.compare_order_admitted1512(left, right, |_| Ok(()))
    }
    fn compare_order_admitted1512(
        &mut self,
        left: &Order,
        right: &Order,
        mut admit: impl FnMut(kernel_semantics::CanonicalCompareEvent1274) -> Result<(), RelQueryError>,
    ) -> Result<std::cmp::Ordering, RelQueryError> {
        use OccurrenceOrder1105::*;
        use kernel_semantics::CanonicalCompareEvent1274::{Atom, TextReadBytes};
        use std::cmp::Ordering;
        fn tag(order: &OccurrenceOrder1105) -> u8 {
            match order {
                Minimum => 0,
                Global => 1,
                Source(_) => 2,
                Branch(..) => 3,
                Pair(..) => 4,
                Top(..) => 5,
                Maximum => 6,
            }
        }
        fn compare(
            a: &Order,
            b: &Order,
            meter: &mut impl FnMut(
                kernel_semantics::CanonicalCompareEvent1274,
            ) -> Result<(), RelQueryError>,
        ) -> Result<Ordering, RelQueryError> {
            if Arc::ptr_eq(&a.0, &b.0) {
                return Ok(Ordering::Equal);
            }
            meter(Atom)?;
            match (a.as_ref(), b.as_ref()) {
                (Source(i), Source(j)) => Ok(i.cmp(j)),
                (Branch(i, a), Branch(j, b)) => {
                    if i == j {
                        compare(a, b, meter)
                    } else {
                        Ok(i.cmp(j))
                    }
                }
                (Pair(a, u), Pair(b, v)) => {
                    let order = compare(a, b, meter)?;
                    if order.is_eq() {
                        compare(u, v, meter)
                    } else {
                        Ok(order)
                    }
                }
                (Top(a, x), Top(b, y)) => {
                    use DirectedOrder1105::*;
                    let first = match (a, b) {
                        (Asc(a), Asc(b)) => a.try_compare_typed1310(b, meter)?,
                        (Desc(Reverse(a)), Desc(Reverse(b))) => {
                            a.try_compare_typed1310(b, meter)?.reverse()
                        }
                        (Asc(_), Desc(_)) => Ordering::Less,
                        (Desc(_), Asc(_)) => Ordering::Greater,
                    };
                    if first.is_eq() {
                        compare(x, y, meter)
                    } else {
                        Ok(first)
                    }
                }
                (a, b) => Ok(tag(a).cmp(&tag(b))),
            }
        }
        let overflow = || RelQueryError::OccurrenceWorkBudgetExceeded1105;
        self.calls_left = self.calls_left.checked_sub(1).ok_or_else(overflow)?;
        self.calls = self.calls.checked_add(1).ok_or_else(overflow)?;
        compare(left, right, &mut |event| {
            admit(event)?;
            let (remaining, count, request) = match event {
                Atom => (&mut self.atoms_left, &mut self.atoms, 1),
                TextReadBytes(n) => (&mut self.bytes_left, &mut self.bytes, n),
            };
            *remaining = remaining.checked_sub(request).ok_or_else(overflow)?;
            *count = count.checked_add(request).ok_or_else(overflow)?;
            Ok(())
        })
    }
}
fn order_compare1336(
    a: &Order,
    b: &Order,
    work: &mut OccurrenceWork1105,
) -> Result<std::cmp::Ordering, RelQueryError> {
    let mut probe = CanonicalProbe1298::for_order1336(b, 1)?;
    let result = probe.compare_order1336(a, b);
    work.settle_canonical_probe1298(probe)?;
    result
}
pub(crate) fn placement_order_compare1660(
    a: &Order,
    b: &Order,
    work: &mut OccurrenceWork1105,
) -> Result<std::cmp::Ordering, RelQueryError> {
    use kernel_semantics::CanonicalCompareEvent1274::{Atom, TextReadBytes};
    let budget = || RelQueryError::OccurrenceWorkBudgetExceeded1105;
    let mut probe = CanonicalProbe1298::for_order1336(b, 1)?;
    let result = probe.compare_order_admitted1512(a, b, |event| {
        match event {
            Atom => work.charge(1)?,
            TextReadBytes(n) => {
                work.placement_text_left1512 = work
                    .placement_text_left1512
                    .checked_sub(n)
                    .ok_or_else(budget)?
            }
        }
        Ok(())
    });
    work.settle_canonical_probe1298(probe)?;
    result
}
#[test]
fn cont1663_b1_class_probe_admits_equal_distinct_text_before_touch() {
    let text = "x".repeat(8192);
    let send = || vec![CanonicalEqKey::TextExact(text.as_str().into())];
    let (a, b) = (send(), send());
    let mut exact = OccurrenceWork1105::new(1024).with_placement_text_limit1512(16384);
    assert!(exact.compare_placement_class1663(&a, &b).unwrap().is_eq());
    assert_eq!(exact.canonical_text_requested1274, 16384);
    let mut short = OccurrenceWork1105::new(1024).with_placement_text_limit1512(16383);
    assert!(matches!(
        short.compare_placement_class1663(&a, &b),
        Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)
    ));
    assert_eq!(short.canonical_probe_calls1276, 1);
    assert_eq!(short.canonical_text_requested1274, 0);
    eprintln!("CONT1663_B1_CLASS bytes=16384 typed_equal=true one_short_read=0 PASS");
}
fn sort_placement_births1512(
    births: &mut [&Entry],
    work: &mut OccurrenceWork1105,
) -> Result<(), RelQueryError> {
    // The existing private roster is the only allocation. Both the actual
    // comparator geometry and the remaining Text envelope are checked
    // before comparing contents. An error never publishes a partial order.
    use kernel_semantics::CanonicalCompareEvent1274::TextReadBytes;
    let overflow = || RelQueryError::OccurrenceWorkBudgetExceeded1105;
    let count = births.len();
    let mut calls = count
        .checked_mul((usize::BITS - count.leading_zeros()) as usize)
        .and_then(|n| n.checked_mul(4))
        .ok_or_else(overflow)?;
    kernel_semantics::checked_canonical_sort1307(births, |a, b| {
        calls = calls.checked_sub(1).ok_or_else(overflow)?;
        let mut probe = CanonicalProbe1298::for_order1336(&b.order, 1)?;
        let result = probe.compare_order_admitted1512(&a.order, &b.order, |event| {
            if let TextReadBytes(n) = event {
                work.placement_text_left1512 = work
                    .placement_text_left1512
                    .checked_sub(n)
                    .ok_or_else(overflow)?;
            }
            Ok(())
        });
        work.settle_canonical_probe1298(probe)?;
        result
    })
}
fn order_rank1336<V: Clone, A: kernel_persistent::MapAllocation1257>(
    map: &kernel_persistent::AllocatedOrdMap1257<Order, V, A>,
    key: &Order,
    work: &mut OccurrenceWork1105,
) -> Result<usize, RelQueryError> {
    let mut probe = CanonicalProbe1298::for_order1336(key, map.lookup_comparison_bound1276())?;
    let result = map.try_rank_before1336(|candidate| probe.compare_order1336(candidate, key));
    work.settle_canonical_probe1298(probe)?;
    result
}
fn order_edit1336<V: Clone>(
    map: &mut PersistentOrdMap<Order, V>,
    key: Order,
    value: Option<V>,
    work: &mut OccurrenceWork1105,
) -> Result<Option<V>, RelQueryError> {
    let overflow = || RelQueryError::OccurrenceWorkBudgetExceeded1105;
    let before = map.estimated_heap_bytes();
    let growth = map
        .private_insert_layout_bound1240()
        .and_then(|n| n.checked_mul(if value.is_some() { 1 } else { 2 }))
        .ok_or_else(overflow)?;
    let mut probe = CanonicalProbe1298::for_order1336(&key, map.lookup_comparison_bound1276())?;
    let (mut copies, mut reserved) = (0, 0);
    let admit = |layout: Option<usize>| {
        copies = layout.ok_or_else(overflow)?;
        reserved = hot_add1245(copies, growth)?;
        work.reserve_message1244(reserved)
    };
    let result = if let Some(value) = value {
        map.try_insert_admitted1298(key, value, |a, b| probe.compare_order1336(a, b), admit)
    } else {
        map.try_remove_admitted1298(&key, |a, b| probe.compare_order1336(a, b), admit)
    };
    work.settle_canonical_probe1298(probe)?;
    let old = result?;
    settle_hot_layout1248(work, reserved, copies, before, map.estimated_heap_bytes())?;
    Ok(old)
}

// This typed route is also used by the actual retained Output order index,
// not merely the TopK selection tree. Exact observed layout retains its
// owner while copied and reused pages remain shared.
fn edit_replay_output_order1337(
    map: &mut RetainedOutputMap1264<Order>,
    key: Order,
    value: Option<Entry>,
    work: &mut OccurrenceWork1105,
) -> Result<Option<Entry>, RelQueryError> {
    let probe = CanonicalProbe1298::for_order1336(&key, map.lookup_comparison_bound1276())?;
    edit_output_key1339(
        map,
        key,
        value,
        work,
        probe,
        CanonicalProbe1298::compare_order1336,
    )
}
fn edit_output_key1339<K: Ord + Clone, V: Clone>(
    map: &mut kernel_persistent::AllocatedOrdMap1257<K, V, ReplayBackingAllocation1257>,
    key: K,
    value: Option<V>,
    work: &mut OccurrenceWork1105,
    mut probe: CanonicalProbe1298,
    compare: impl Fn(&mut CanonicalProbe1298, &K, &K) -> Result<std::cmp::Ordering, RelQueryError>,
) -> Result<Option<V>, RelQueryError> {
    let budget = || RelQueryError::OccurrenceWorkBudgetExceeded1105;
    let allocation = map.allocator1257().clone();
    let before = allocation.0.live1257();
    let reachable = map.estimated_heap_bytes();
    let growth = map
        .private_insert_layout_bound1240()
        .and_then(|n| n.checked_mul(if value.is_some() { 1 } else { 2 }))
        .ok_or_else(budget)?;
    let (mut copies, mut reserved) = (0, 0);
    let admit = |layout: Option<usize>| {
        copies = layout.ok_or_else(budget)?;
        reserved = hot_add1245(copies, growth)?;
        work.reserve_message1244(reserved)
    };
    let removing = value.is_none();
    let result = if let Some(value) = value {
        map.try_insert_admitted1298(key, value, |a, b| compare(&mut probe, a, b), admit)
    } else {
        map.try_remove_admitted1298(&key, |a, b| compare(&mut probe, a, b), admit)
    };
    work.settle_canonical_probe1298(probe)?;
    let old = result?;
    if removing && old.is_none() {
        return Ok(None);
    }
    if allocation.0.is_funded1264() {
        let after = allocation.0.live1257();
        let refund = reserved
            .checked_add(before)
            .and_then(|n| n.checked_sub(after))
            .ok_or_else(budget)?;
        work.release_message1244(refund);
    } else {
        settle_hot_layout1248(
            work,
            reserved,
            copies,
            reachable,
            map.estimated_heap_bytes(),
        )?;
    }
    Ok(old)
}

fn derivation_shape1339(key: &Id) -> Option<(usize, usize)> {
    use Derivation1105::*;
    let combine = |(a, b): (usize, usize), (c, d): (usize, usize)| {
        Some((a.checked_add(c)?, b.checked_add(d)?))
    };
    match key.as_ref() {
        Scan(..) => Some((1, 0)),
        Branch(_, _, child) => combine((1, 0), derivation_shape1339(child)?),
        Pair(_, a, b) => combine(
            (1, 0),
            combine(derivation_shape1339(a)?, derivation_shape1339(b)?)?,
        ),
        Class(_, key) => key.iter().try_fold((1, 0), |sum, atom| {
            let shape = kernel_semantics::canonical_eq_key_work_estimate(atom);
            combine(
                sum,
                (shape.value_nodes.checked_mul(3)?, shape.payload_bytes),
            )
        }),
    }
}
impl CanonicalProbe1298 {
    fn for_identity1339(key: &Id, calls: usize) -> Result<Self, RelQueryError> {
        let overflow = || RelQueryError::OccurrenceWorkBudgetExceeded1105;
        let (atoms, bytes) = derivation_shape1339(key).ok_or_else(overflow)?;
        Ok(Self {
            calls_left: calls,
            atoms_left: atoms.checked_mul(calls).ok_or_else(overflow)?,
            bytes_left: bytes
                .checked_mul(2)
                .and_then(|n| n.checked_mul(calls))
                .ok_or_else(overflow)?,
            calls: 0,
            atoms: 0,
            bytes: 0,
        })
    }
    fn compare_identity1339(
        &mut self,
        left: &Id,
        right: &Id,
    ) -> Result<std::cmp::Ordering, RelQueryError> {
        use Derivation1105::*;
        use kernel_semantics::CanonicalCompareEvent1274::{Atom, TextReadBytes};
        use std::cmp::Ordering;
        fn tag(d: &Derivation1105) -> u8 {
            match d {
                Scan(..) => 0,
                Branch(..) => 1,
                Pair(..) => 2,
                Class(..) => 3,
            }
        }
        fn compare(
            a: &Id,
            b: &Id,
            meter: &mut impl FnMut(
                kernel_semantics::CanonicalCompareEvent1274,
            ) -> Result<(), RelQueryError>,
        ) -> Result<Ordering, RelQueryError> {
            if Arc::ptr_eq(&a.0, &b.0) {
                return Ok(Ordering::Equal);
            }
            meter(Atom)?;
            match (a.as_ref(), b.as_ref()) {
                (Scan(node, x), Scan(other, y)) => Ok(node.cmp(other).then_with(|| x.cmp(y))),
                (Branch(node, i, a), Branch(other, j, b)) => {
                    let head = node.cmp(other).then_with(|| i.cmp(j));
                    if head.is_eq() {
                        compare(a, b, meter)
                    } else {
                        Ok(head)
                    }
                }
                (Pair(node, a, x), Pair(other, b, y)) => {
                    let head = node.cmp(other);
                    if !head.is_eq() {
                        return Ok(head);
                    }
                    let first = compare(a, b, meter)?;
                    if first.is_eq() {
                        compare(x, y, meter)
                    } else {
                        Ok(first)
                    }
                }
                (Class(node, a), Class(other, b)) => {
                    let head = node.cmp(other);
                    if !head.is_eq() {
                        return Ok(head);
                    }
                    for (left, right) in a.iter().zip(b.iter()) {
                        let order = left.try_compare_typed1274(right, meter)?;
                        if order.is_ne() {
                            return Ok(order);
                        }
                    }
                    Ok(a.len().cmp(&b.len()))
                }
                (a, b) => Ok(tag(a).cmp(&tag(b))),
            }
        }
        let overflow = || RelQueryError::OccurrenceWorkBudgetExceeded1105;
        self.calls_left = self.calls_left.checked_sub(1).ok_or_else(overflow)?;
        self.calls = self.calls.checked_add(1).ok_or_else(overflow)?;
        compare(left, right, &mut |event| {
            let (remaining, count, request) = match event {
                Atom => (&mut self.atoms_left, &mut self.atoms, 1),
                TextReadBytes(n) => (&mut self.bytes_left, &mut self.bytes, n),
            };
            *remaining = remaining.checked_sub(request).ok_or_else(overflow)?;
            *count = count.checked_add(request).ok_or_else(overflow)?;
            Ok(())
        })
    }
}
fn identity_compare1339(
    a: &Id,
    b: &Id,
    work: &mut OccurrenceWork1105,
) -> Result<std::cmp::Ordering, RelQueryError> {
    let mut probe = CanonicalProbe1298::for_identity1339(b, 1)?;
    let result = probe.compare_identity1339(a, b);
    work.settle_canonical_probe1298(probe)?;
    result
}
fn lookup_output_identity1339<'a>(
    map: &'a RetainedOutputMap1264<Id>,
    key: &Id,
    work: &mut OccurrenceWork1105,
) -> Result<Option<&'a Entry>, RelQueryError> {
    let mut probe = CanonicalProbe1298::for_identity1339(key, map.lookup_comparison_bound1276())?;
    let result = map.try_get_by1276(|candidate| probe.compare_identity1339(candidate, key));
    work.settle_canonical_probe1298(probe)?;
    Ok(result?.map(|(_, entry)| entry))
}
fn edit_output_identity1339(
    map: &mut RetainedOutputMap1264<Id>,
    key: Id,
    value: Option<Entry>,
    work: &mut OccurrenceWork1105,
) -> Result<Option<Entry>, RelQueryError> {
    let probe = CanonicalProbe1298::for_identity1339(&key, map.lookup_comparison_bound1276())?;
    edit_output_key1339(
        map,
        key,
        value,
        work,
        probe,
        CanonicalProbe1298::compare_identity1339,
    )
}

fn canonical_insert1298<V: Clone>(
    map: &mut PersistentOrdMap<CanonicalRowKey, V>,
    key: CanonicalRowKey,
    value: V,
    work: &mut OccurrenceWork1105,
) -> Result<Option<V>, RelQueryError> {
    let overflow = || RelQueryError::OccurrenceWorkBudgetExceeded1105;
    let before = map.estimated_heap_bytes();
    let growth = map.private_insert_layout_bound1240().ok_or_else(overflow)?;
    let mut probe = CanonicalProbe1298::new(&key, map.lookup_comparison_bound1276())?;
    let (mut copies, mut reserved) = (0, 0);
    let result = map.try_insert_admitted1298(
        key,
        value,
        |a, b| probe.compare(a, b),
        |layout| {
            copies = layout.ok_or_else(overflow)?;
            reserved = hot_add1245(copies, growth)?;
            work.reserve_message1244(reserved)
        },
    );
    work.settle_canonical_probe1298(probe)?;
    let old = result?;
    settle_hot_layout1248(work, reserved, copies, before, map.estimated_heap_bytes())?;
    Ok(old)
}
fn canonical_remove1298<V: Clone>(
    map: &mut PersistentOrdMap<CanonicalRowKey, V>,
    key: &CanonicalRowKey,
    work: &mut OccurrenceWork1105,
) -> Result<V, RelQueryError> {
    let overflow = || RelQueryError::OccurrenceWorkBudgetExceeded1105;
    let before = map.estimated_heap_bytes();
    let growth = map
        .private_insert_layout_bound1240()
        .and_then(|n| n.checked_mul(2))
        .ok_or_else(overflow)?;
    let mut probe = CanonicalProbe1298::new(key, map.lookup_comparison_bound1276())?;
    let (mut copies, mut reserved) = (0, 0);
    let result = map.try_remove_admitted1298(
        key,
        |a, b| probe.compare(a, b),
        |layout| {
            copies = layout.ok_or_else(overflow)?;
            reserved = hot_add1245(copies, growth)?;
            work.reserve_message1244(reserved)
        },
    );
    work.settle_canonical_probe1298(probe)?;
    let old = result?.ok_or_else(invalid)?;
    settle_hot_layout1248(work, reserved, copies, before, map.estimated_heap_bytes())?;
    Ok(old)
}
fn canonical_mut1298<'a, V: Clone>(
    map: &'a mut PersistentOrdMap<CanonicalRowKey, V>,
    key: &CanonicalRowKey,
    work: &mut OccurrenceWork1105,
) -> Result<&'a mut V, RelQueryError> {
    let mut probe = CanonicalProbe1298::new(key, map.lookup_comparison_bound1276())?;
    let result = map.try_get_mut_admitted1298(
        key,
        |a, b| probe.compare(a, b),
        |copies| {
            work.reserve_message1244(copies.ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?)
        },
    );
    work.settle_canonical_probe1298(probe)?;
    result?.ok_or_else(invalid)
}

type FiberMembers1608 = RetainedOutputMap1264<Order>;
type FiberMap1608 = kernel_persistent::AllocatedOrdMap1257<
    CanonicalRowKey,
    FiberMembers1608,
    ReplayBackingAllocation1257,
>;
#[derive(Debug, Clone, Default)]
struct Fibers(FiberMap1608);
impl Fibers {
    fn get(&self, key: &CanonicalRowKey) -> Option<&FiberMembers1608> {
        self.0.get(key)
    }
    fn key1247(
        &self,
        touched: &PersistentOrdMap<CanonicalRowKey, ()>,
        row: &Row,
        spec: &KeySpec,
        ctx: &SemanticContext,
        reg: &SemanticRegistry,
        work: &mut OccurrenceWork1105,
    ) -> Result<CanonicalRowKey, RelQueryError> {
        let checkpoint = work.key_backing_reserved1243;
        let candidate = spec.key(row, ctx, reg, work)?;
        let keys = (|| {
            if let Some((key, _)) = work.lookup_canonical_key1276(&self.0, &candidate)? {
                return Ok(Some(key));
            }
            work.lookup_canonical_key1276(touched, &candidate)
                .map(|entry| entry.map(|(key, _)| key))
        })();
        if keys.is_err() {
            drop(candidate);
            work.key_backing_reserved1243 = checkpoint;
            return Err(keys.unwrap_err());
        }
        if let Some(key) = keys.unwrap() {
            let existing = key.clone();
            drop(candidate);
            work.key_backing_reserved1243 = checkpoint;
            Ok(existing)
        } else {
            Ok(candidate)
        }
    }
    fn edit1608(
        &mut self,
        key: &CanonicalRowKey,
        entry: &Entry,
        after: bool,
        work: &mut OccurrenceWork1105,
    ) -> Result<(), RelQueryError> {
        let allocator = work.replay_backing_allocator1257()?;
        let prior = self.0.allocator1257().clone();
        let mut probe = CanonicalProbe1298::new(key, self.0.lookup_comparison_bound1276())?;
        self.0.set_allocator1257(allocator.clone());
        let result = (|| -> Result<(), RelQueryError> {
            let mut copied = 0;
            let before = allocator.0.live1257();
            let bucket = self.0.try_get_mut_admitted1298(
                key,
                |a, b| probe.compare(a, b),
                |bytes| {
                    copied = bytes.ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
                    work.reserve_message1244(copied)
                },
            );
            work.settle_canonical_probe1298(probe)?;
            let bucket = bucket?;
            if allocator.0.is_funded1264() {
                let refund = hot_add1245(copied, before)?
                    .checked_sub(allocator.0.live1257())
                    .ok_or_else(invalid)?;
                work.release_message1244(refund);
            }
            if let Some(bucket) = bucket {
                // The exact matched native outer route already owns this
                // private slot. Repeated edits of one fiber do not clone
                // its root again merely to replace its outer value.
                bucket.set_allocator1257(allocator.clone());
                let old = edit_replay_output_order1337(
                    bucket,
                    entry.order.clone(),
                    after.then(|| entry.clone()),
                    work,
                )?;
                if (after && old.is_some()) || (!after && old.as_ref() != Some(entry)) {
                    return Err(invalid());
                }
                if !bucket.is_empty() {
                    return Ok(());
                }
                let probe = CanonicalProbe1298::new(key, self.0.lookup_comparison_bound1276())?;
                edit_output_key1339(
                    &mut self.0,
                    key.clone(),
                    None,
                    work,
                    probe,
                    CanonicalProbe1298::compare,
                )?;
            } else {
                if !after {
                    return Err(invalid());
                }
                let mut bucket = FiberMembers1608::new_in(allocator.clone());
                edit_replay_output_order1337(
                    &mut bucket,
                    entry.order.clone(),
                    Some(entry.clone()),
                    work,
                )?;
                let probe = CanonicalProbe1298::new(key, self.0.lookup_comparison_bound1276())?;
                edit_output_key1339(
                    &mut self.0,
                    key.clone(),
                    Some(bucket),
                    work,
                    probe,
                    CanonicalProbe1298::compare,
                )?;
            }
            Ok(())
        })();
        if result.is_err() {
            self.0.set_allocator1257(prior);
        } else if self.0.is_empty() {
            self.0.set_allocator1257(Default::default());
        }
        result
    }
    fn apply(
        &mut self,
        delta: &[OccurrenceChange1105],
        spec: &KeySpec,
        ctx: &SemanticContext,
        reg: &SemanticRegistry,
        work: &mut OccurrenceWork1105,
    ) -> Result<PersistentOrdMap<CanonicalRowKey, ()>, RelQueryError> {
        let mut touched = PersistentOrdMap::default();
        for after in [false, true] {
            for ch in delta {
                if let Some(entry) = if after { &ch.after } else { &ch.before } {
                    work.charge(1)?;
                    let key = self.key1247(&touched, &entry.row, spec, ctx, reg, work)?;
                    self.edit1608(&key, entry, after, work)?;
                    if work.lookup_canonical_key1276(&touched, &key)?.is_none() {
                        canonical_insert1298(&mut touched, key, (), work)?;
                    }
                }
            }
        }
        Ok(touched)
    }
}
#[cfg(test)]
#[test]
fn cont1610_fiber_members_edit_private_page_and_retain_original_fifo() {
    use kernel_types::{SchemaRevisionId, SemanticEnvId};
    let eq = SemanticId::new(1);
    let mut reg = SemanticRegistry::default();
    let mut env = kernel_schema::SemanticEnvironment::new(SemanticEnvId::new(1));
    env.pin_module(
        eq,
        reg.install_equivalence(kernel_semantics::EquivalenceModule::I64Exact),
    );
    let context = SemanticContext {
        schema: kernel_schema::Schema::new(SchemaRevisionId::new(1)),
        environment: env,
    };
    let pool = Arc::new(CoveredPreviewBudget1252::new(1 << 20));
    let new_work =
        || OccurrenceWork1105::new(8192).with_shared_preview_budget1252(Arc::clone(&pool));
    let mut first = new_work();
    let mut active = Fibers::default();
    let entries = (0usize..128)
        .map(|slot| {
            let h = StableRowHandle {
                slot,
                generation: 0,
            };
            Entry {
                identity: own_identity1291(&mut first, Derivation1105::Scan(0, h)).unwrap(),
                order: own_order1295(&mut first, OccurrenceOrder1105::Source(slot)).unwrap(),
                row: owned_row1260(&mut first, 2, |r| {
                    r.push(Value::I64(5));
                    r.push(Value::I64(slot as i64));
                    Ok(())
                })
                .unwrap(),
            }
        })
        .collect::<Vec<_>>();
    let add = entries
        .iter()
        .map(|e| OccurrenceChange1105 {
            before: None,
            after: Some(e.clone()),
        })
        .collect::<Vec<_>>();
    let key = CanonicalRowKey::from(vec![kernel_semantics::CanonicalEqKey::I64(5)]);
    let lookup = KeySpec::Column(0, eq);
    release_private1247(
        active
            .apply(&add, &lookup, &context, &reg, &mut first)
            .unwrap(),
        &mut first,
    );
    let old = active.clone();
    let expected = (0..128)
        .map(|i| vec![Value::I64(5), Value::I64(i)])
        .collect::<Vec<_>>();
    let rows = |f: &Fibers| {
        f.get(&key).map(|bucket| {
            bucket
                .iter()
                .map(|(_, e)| e.row.as_ref().clone())
                .collect::<Vec<_>>()
        })
    };
    assert_eq!(rows(&old), Some(expected.clone()));
    let old_page_bytes =
        old.0.estimated_heap_bytes() + old.get(&key).unwrap().estimated_heap_bytes();
    drop(add);
    drop(first);
    let mut remove_work = new_work();
    let remove = entries
        .into_iter()
        .map(|e| OccurrenceChange1105 {
            before: Some(e),
            after: None,
        })
        .collect::<Vec<_>>();
    release_private1247(
        active
            .apply(&remove, &lookup, &context, &reg, &mut remove_work)
            .unwrap(),
        &mut remove_work,
    );
    assert_eq!(rows(&active), None);
    assert_eq!(rows(&old), Some(expected));
    drop(remove);
    drop(active);
    drop(remove_work);
    assert!(
        pool.reserved() >= old_page_bytes + OccurrenceWork1105::replay_backing_fund_layout1259()
    );
    drop(old);
    assert_eq!(pool.reserved(), 0);
    println!(
        "CONT1610_NATIVE_FIBERS rows=128 original_pages={old_page_bytes} exact_fifo=true old_pin=true last_drop=0 PASS"
    );
}
#[derive(Debug, Clone, Default)]
struct State {
    output: Output,
    left: Fibers,
    right: Fibers,
    sums: SimpleSumMap1334,
    ordered: RetainedOutputMap1264<Order>,
    scan_frontier: usize,
    count_join: Option<Arc<CountJoinState1108>>,
    tree_join: Option<Arc<TreeJoinState1214>>,
    tree_group: Option<Arc<TreeGroupState1216>>,
    group_join: Option<Arc<GroupJoinState1111>>,
    debt: Option<Arc<DebtState1221>>,
}
type PlacementIndex1285 =
    kernel_persistent::AllocatedOrdMap1257<Id, StableRowHandle, ReplayBackingAllocation1257>;
type StateIndex1282 =
    kernel_persistent::AllocatedOrdMap1257<NodeId, SharedState1282, ReplayBackingAllocation1257>;
type SharedState1282 = Arc<ObservedState1282>;
#[derive(Debug)]
struct ObservedState1282 {
    state: State,
    _charge: ReplayHeaderCharge1257,
}
impl std::ops::Deref for ObservedState1282 {
    type Target = State;
    fn deref(&self) -> &State {
        &self.state
    }
}
impl ObservedState1282 {
    fn payload(&self) -> &State {
        &self.state
    }
    fn unobserved(state: State) -> SharedState1282 {
        Arc::new(Self {
            state,
            _charge: ReplayBackingAllocation1257::default().charge_header(0),
        })
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
enum Linear {
    Pass,
    Project(Vec<usize>),
    Filter(LinearIslandPredicate),
}
impl Linear {
    fn entry(
        &self,
        e: &Entry,
        ctx: &SemanticContext,
        reg: &SemanticRegistry,
        work: &mut OccurrenceWork1105,
    ) -> Result<Option<Entry>, RelQueryError> {
        match self {
            Self::Pass => Ok(Some(e.clone())),
            Self::Project(cols) => {
                let row = projected_row1260(work, &e.row, cols)?;
                Ok(Some(Entry {
                    identity: e.identity.clone(),
                    order: e.order.clone(),
                    row,
                }))
            }
            Self::Filter(predicate) => Ok(work
                .predicate1242(predicate, &e.row, ctx, reg)?
                .then(|| e.clone())),
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
enum Op {
    Scan(SemanticId),
    Linear(NodeId, Linear, Option<KeySpec>),
    Union(NodeId, NodeId, Option<KeySpec>, Option<[usize; 2]>),
    Join(NodeId, NodeId, KeySpec, KeySpec),
    CountJoin(Vec<GlobalJoinInput1213>, bool),
    TreeJoin(TreeJoinSpec1214),
    TreeProject(TreeJoinSpec1214, ProjectedOutput1217),
    DebtBinary(NodeId, NodeId, KeySpec, [bool; 2], bool, bool),
    DebtProject(NodeId, Vec<usize>, bool),
    DebtAnti(NodeId, NodeId, usize, KeySpec, bool),
    GroupJoin(NodeId, NodeId, KeySpec, KeySpec, GroupJoinSpec1111),
    Blocker(NodeId, NodeId, KeySpec, BlockerRight1220),
    Group(NodeId, Vec<usize>, KeySpec, AggregateSpec),
    Top(NodeId, usize, SemanticId, OrderDirection, usize),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ProjectedOutput1217 {
    Aggregate,
    Quotient,
    Debt,
    Rank,
}
impl ProjectedOutput1217 {
    fn tracks_mass(self) -> bool {
        self != Self::Quotient
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
enum BlockerRight1220 {
    Occurrences(KeySpec, bool),
    Debt,
}
#[derive(Debug, Clone, PartialEq, Eq)]
struct GlobalJoinInput1213 {
    node: NodeId,
    key: KeySpec,
    measure: Option<usize>,
}

// Contract the maximal connected equality fiber through single-consumer joins.
// A child with a different separator is a genuine boundary, not a row fallback.
fn global_join_inputs1213(
    node: NodeId,
    demand: Option<(usize, SemanticId)>,
    measure: Option<usize>,
    g: &PreparedRelGraph,
    ops: &BTreeMap<NodeId, Op>,
    inputs: &mut Vec<GlobalJoinInput1213>,
    removed: &mut Vec<NodeId>,
) -> Result<(), RelQueryError> {
    if g.user_count(node) == Some(1) {
        if let Some(Op::Join(a, b, KeySpec::Column(l, eq), KeySpec::Column(r, req))) =
            ops.get(&node)
        {
            let width = g.result_type(*a).ok_or_else(invalid)?.columns.len();
            if eq == req
                && demand.is_none_or(|(col, requested)| {
                    requested == *eq && (col == *l || col == width + *r)
                })
            {
                removed.push(node);
                global_join_inputs1213(
                    *a,
                    Some((*l, *eq)),
                    measure.filter(|&c| c < width),
                    g,
                    ops,
                    inputs,
                    removed,
                )?;
                global_join_inputs1213(
                    *b,
                    Some((*r, *eq)),
                    measure.filter(|&c| c >= width).map(|c| c - width),
                    g,
                    ops,
                    inputs,
                    removed,
                )?;
                return Ok(());
            }
        }
    }
    let (column, eq) = demand.ok_or_else(invalid)?;
    inputs.push(GlobalJoinInput1213 {
        node,
        key: KeySpec::Column(column, eq),
        measure,
    });
    Ok(())
}
// A quotient can consume the projected support of an entire single-consumer
// join tree. Pass/Bag projections preserve occurrence order and multiplicity.
// A prior quotient is a real semantic boundary, not a removable projection.
fn lower_tree_quotient1217(
    id: NodeId,
    child: NodeId,
    columns: Vec<usize>,
    eqs: &[SemanticId],
    g: &PreparedRelGraph,
    ops: &mut BTreeMap<NodeId, Op>,
) -> Result<bool, RelQueryError> {
    let groups = columns
        .into_iter()
        .zip(eqs.iter().copied())
        .collect::<Vec<_>>();
    let mut removed = Vec::new();
    let tree = TreeJoinSpec1214::compile(child, None, &groups, g, ops, &mut removed)?;
    if tree.roles.len() < 2 {
        return Ok(false);
    }
    for node in removed {
        ops.remove(&node);
    }
    ops.insert(id, Op::TreeProject(tree, ProjectedOutput1217::Quotient));
    Ok(true)
}
// Only Anti's right input consumes existential support. The typed demand
// is not legal for Bag Difference, which consumes exact natural debt.
// A single-consumer boundary may change its private row layout; the left
// occurrence identities and the public result type remain unchanged.
fn lower_anti_support1220(
    node: NodeId,
    column: usize,
    eq: SemanticId,
    g: &PreparedRelGraph,
    ops: &mut BTreeMap<NodeId, Op>,
) -> Result<usize, RelQueryError> {
    if g.user_count(node) != Some(1) {
        return Ok(column);
    }
    let mut removed = Vec::new();
    let tree = TreeJoinSpec1214::compile(node, None, &[(column, eq)], g, ops, &mut removed)?;
    if tree.roles.len() > 1 {
        for n in removed {
            ops.remove(&n);
        }
        ops.insert(node, Op::TreeProject(tree, ProjectedOutput1217::Quotient));
        return Ok(0);
    }
    match ops.get(&node).cloned() {
        Some(Op::Union(a, b, None, None)) => {
            let ac = lower_anti_support1220(a, column, eq, g, ops)?;
            let bc = lower_anti_support1220(b, column, eq, g, ops)?;
            ops.insert(
                node,
                Op::Union(a, b, Some(KeySpec::Row(vec![eq])), Some([ac, bc])),
            );
            Ok(0)
        }
        Some(Op::Linear(c, linear, None)) => {
            let requested = match linear {
                Linear::Pass => column,
                Linear::Project(cols) => *cols.get(column).ok_or_else(invalid)?,
                Linear::Filter(_) => return Ok(column),
            };
            let actual = lower_anti_support1220(c, requested, eq, g, ops)?;
            ops.insert(
                node,
                Op::Linear(
                    c,
                    Linear::Project(vec![actual]),
                    Some(KeySpec::Row(vec![eq])),
                ),
            );
            Ok(0)
        }
        _ => Ok(column),
    }
}
// Only consumers of exact full-row coefficients may discard right occurrence
// order. Union adds coefficients, Difference truncates subtraction before any
// projection, and a Bag projection sums the preimages of its canonical key.
fn lower_debt1221(
    node: NodeId,
    g: &PreparedRelGraph,
    ops: &mut BTreeMap<NodeId, Op>,
) -> Result<bool, RelQueryError> {
    let ty = g.result_type(node).ok_or_else(invalid)?;
    if g.user_count(node) != Some(1) || !matches!(ty.semantics, RelationSemantics::Bag { .. }) {
        return Ok(false);
    }
    if let Some(Op::TreeProject(_, output)) = ops.get_mut(&node) {
        if *output == ProjectedOutput1217::Rank {
            *output = ProjectedOutput1217::Debt;
            return Ok(true);
        }
    }
    if let Some(Op::DebtBinary(a, b, spec, projected, subtract, true)) = ops.get(&node).cloned() {
        for (i, child) in [a, b].into_iter().enumerate() {
            if projected[i] && !lower_debt1221(child, g, ops)? {
                return Err(invalid());
            }
        }
        ops.insert(node, Op::DebtBinary(a, b, spec, projected, subtract, false));
        return Ok(true);
    }
    if let Some(Op::DebtProject(c, columns, true)) = ops.get(&node).cloned() {
        if !lower_debt1221(c, g, ops)? {
            return Err(invalid());
        }
        ops.insert(node, Op::DebtProject(c, columns, false));
        return Ok(true);
    }
    if let Some(Op::DebtAnti(a, b, column, right, true)) = ops.get(&node).cloned() {
        if !lower_debt1221(a, g, ops)? {
            return Err(invalid());
        }
        ops.insert(node, Op::DebtAnti(a, b, column, right, false));
        return Ok(true);
    }
    if matches!(
        ops.get(&node),
        Some(
            Op::TreeProject(_, ProjectedOutput1217::Debt)
                | Op::DebtBinary(..)
                | Op::DebtProject(..)
                | Op::DebtAnti(..)
        )
    ) {
        return Ok(true);
    }
    let eqs = super::relation_column_equivalences(ty).to_vec();
    let mut removed = Vec::new();
    let tree = TreeJoinSpec1214::compile(
        node,
        None,
        &eqs.iter().copied().enumerate().collect::<Vec<_>>(),
        g,
        ops,
        &mut removed,
    )?;
    if tree.roles.len() > 1 {
        for n in removed {
            ops.remove(&n);
        }
        ops.insert(node, Op::TreeProject(tree, ProjectedOutput1217::Debt));
        return Ok(true);
    }
    let binary = match ops.get(&node).cloned() {
        Some(Op::Blocker(
            a,
            b,
            KeySpec::Column(column, eq),
            BlockerRight1220::Occurrences(right, true),
        )) => {
            if eqs.get(column) == Some(&eq) && lower_debt1221(a, g, ops)? {
                ops.insert(node, Op::DebtAnti(a, b, column, right, false));
                return Ok(true);
            }
            return Ok(false);
        }
        Some(Op::Union(a, b, None, None)) => Some((a, b, false)),
        Some(Op::Blocker(
            a,
            b,
            KeySpec::Row(_),
            BlockerRight1220::Debt | BlockerRight1220::Occurrences(KeySpec::Row(_), false),
        )) => Some((a, b, true)),
        Some(Op::Linear(c, linear, None)) => {
            let columns = match linear {
                Linear::Pass => (0..eqs.len()).collect(),
                Linear::Project(columns) => columns,
                Linear::Filter(_) => return Ok(false),
            };
            if lower_debt1221(c, g, ops)? {
                ops.insert(node, Op::DebtProject(c, columns, false));
                return Ok(true);
            }
            return Ok(false);
        }
        _ => None,
    };
    if let Some((a, b, subtract)) = binary {
        let projected = [lower_debt1221(a, g, ops)?, lower_debt1221(b, g, ops)?];
        if projected.iter().any(|&v| v) {
            ops.insert(
                node,
                Op::DebtBinary(a, b, KeySpec::Row(eqs), projected, subtract, false),
            );
            return Ok(true);
        }
    }
    Ok(false)
}
fn rank_owner1231(op: Option<&Op>) -> bool {
    matches!(
        op,
        Some(
            Op::TreeProject(_, ProjectedOutput1217::Rank)
                | Op::DebtBinary(_, _, _, _, _, true)
                | Op::DebtAnti(_, _, _, _, true)
                | Op::DebtProject(_, _, true)
        )
    )
}
fn lower_rank1231(
    node: NodeId,
    g: &PreparedRelGraph,
    ops: &mut BTreeMap<NodeId, Op>,
) -> Result<bool, RelQueryError> {
    let ty = g.result_type(node).ok_or_else(invalid)?;
    if g.user_count(node) != Some(1) || !matches!(ty.semantics, RelationSemantics::Bag { .. }) {
        return Ok(false);
    }
    if rank_owner1231(ops.get(&node)) {
        return Ok(true);
    }
    let eqs = super::relation_column_equivalences(ty).to_vec();
    match ops.get(&node).cloned() {
        Some(Op::Blocker(
            a,
            b,
            KeySpec::Column(column, eq),
            BlockerRight1220::Occurrences(right, true),
        )) => {
            if eqs.get(column) == Some(&eq) && lower_rank1231(a, g, ops)? {
                ops.insert(node, Op::DebtAnti(a, b, column, right, true));
                return Ok(true);
            }
        }
        Some(Op::Union(a, b, None, None)) => {
            let projected = [lower_rank1231(a, g, ops)?, lower_rank1231(b, g, ops)?];
            if projected.iter().any(|&v| v) {
                ops.insert(
                    node,
                    Op::DebtBinary(a, b, KeySpec::Row(eqs), projected, false, true),
                );
                return Ok(true);
            }
        }
        Some(Op::Blocker(
            a,
            b,
            KeySpec::Row(_),
            right
            @ (BlockerRight1220::Debt | BlockerRight1220::Occurrences(KeySpec::Row(_), false)),
        )) => {
            let projected = [
                lower_rank1231(a, g, ops)?,
                matches!(right, BlockerRight1220::Debt),
            ];
            if projected.iter().any(|&v| v) {
                ops.insert(
                    node,
                    Op::DebtBinary(a, b, KeySpec::Row(eqs), projected, true, true),
                );
                return Ok(true);
            }
        }
        _ => {
            let mut removed = Vec::new();
            let tree = TreeJoinSpec1214::compile(
                node,
                None,
                &eqs.into_iter().enumerate().collect::<Vec<_>>(),
                g,
                ops,
                &mut removed,
            )?;
            if tree.roles.len() > 1 {
                for n in removed {
                    ops.remove(&n);
                }
                ops.insert(node, Op::TreeProject(tree, ProjectedOutput1217::Rank));
                return Ok(true);
            }
            if let Some(Op::Linear(c, linear, None)) = ops.get(&node).cloned() {
                let columns = match linear {
                    Linear::Pass => (0..super::relation_column_equivalences(ty).len()).collect(),
                    Linear::Project(columns) => columns,
                    Linear::Filter(_) => return Ok(false),
                };
                if lower_rank1231(c, g, ops)? {
                    ops.insert(node, Op::DebtProject(c, columns, true));
                    return Ok(true);
                }
            }
        }
    }
    Ok(false)
}
fn lower(
    n: &RelDifferentialNode,
    id: NodeId,
    g: &PreparedRelGraph,
    ops: &mut BTreeMap<NodeId, Op>,
) -> Result<bool, RelQueryError> {
    let eqs = |i| {
        g.result_type(i)
            .map(|t| super::relation_column_equivalences(t).to_vec())
            .ok_or_else(invalid)
    };
    let set = |i| {
        g.result_type(i)
            .is_some_and(|t| matches!(t.semantics, RelationSemantics::Set { .. }))
    };
    let unary = |input: &RelDifferentialNode,
                 ops: &mut BTreeMap<NodeId, Op>|
     -> Result<Option<NodeId>, RelQueryError> {
        let c = g.unary_input(id).ok_or_else(invalid)?;
        Ok(lower(input, c, g, ops)?.then_some(c))
    };
    let binary = |l: &RelDifferentialNode,
                  r: &RelDifferentialNode,
                  ops: &mut BTreeMap<NodeId, Op>|
     -> Result<Option<(NodeId, NodeId)>, RelQueryError> {
        let (a, b) = g.binary_inputs(id).ok_or_else(invalid)?;
        Ok((lower(l, a, g, ops)? && lower(r, b, g, ops)?).then_some((a, b)))
    };
    let op = match n {
        RelDifferentialNode::Scan { relation } => Op::Scan(*relation),
        RelDifferentialNode::FilterEqConst {
            input,
            column,
            value,
            equivalence,
        } => {
            let Some(c) = unary(input, ops)? else {
                return Ok(false);
            };
            Op::Linear(
                c,
                Linear::Filter(LinearIslandPredicate::EqConst {
                    source_column: *column,
                    value: value.clone(),
                    equivalence: *equivalence,
                }),
                None,
            )
        }
        RelDifferentialNode::FilterEqColumns {
            input,
            left_column,
            right_column,
            equivalence,
        } => {
            let Some(c) = unary(input, ops)? else {
                return Ok(false);
            };
            Op::Linear(
                c,
                Linear::Filter(LinearIslandPredicate::EqColumns {
                    left_source_column: *left_column,
                    right_source_column: *right_column,
                    equivalence: *equivalence,
                }),
                None,
            )
        }
        RelDifferentialNode::FilterOrderConst {
            input,
            column,
            value,
            ordering,
            comparison,
        } => {
            let Some(c) = unary(input, ops)? else {
                return Ok(false);
            };
            Op::Linear(
                c,
                Linear::Filter(LinearIslandPredicate::OrderConst {
                    source_column: *column,
                    value: value.clone(),
                    ordering: *ordering,
                    comparison: *comparison,
                }),
                None,
            )
        }
        RelDifferentialNode::Project { input, columns, .. } => {
            let Some(c) = unary(input, ops)? else {
                return Ok(false);
            };
            let q = if set(id) {
                let eq = eqs(id)?;
                if lower_tree_quotient1217(id, c, columns.clone(), &eq, g, ops)? {
                    return Ok(true);
                }
                Some(KeySpec::Row(eq))
            } else {
                None
            };
            Op::Linear(c, Linear::Project(columns.clone()), q)
        }
        RelDifferentialNode::Distinct { input, .. } => {
            let Some(c) = unary(input, ops)? else {
                return Ok(false);
            };
            let eq = eqs(id)?;
            if lower_tree_quotient1217(id, c, (0..eq.len()).collect(), &eq, g, ops)? {
                return Ok(true);
            }
            Op::Linear(c, Linear::Pass, Some(KeySpec::Row(eq)))
        }
        RelDifferentialNode::PromoteToBag { input, .. } => {
            let Some(c) = unary(input, ops)? else {
                return Ok(false);
            };
            Op::Linear(c, Linear::Pass, None)
        }
        RelDifferentialNode::Union { left, right, .. } => {
            let Some((a, b)) = binary(left, right, ops)? else {
                return Ok(false);
            };
            Op::Union(
                a,
                b,
                if set(id) {
                    Some(KeySpec::Row(eqs(id)?))
                } else {
                    None
                },
                None,
            )
        }
        RelDifferentialNode::JoinEq {
            left,
            right,
            result_expr,
            ..
        } => {
            let Some((a, b)) = binary(left, right, ops)? else {
                return Ok(false);
            };
            let RelExpr::JoinEq {
                left_column,
                right_column,
                equivalence,
                ..
            } = result_expr
            else {
                return Err(invalid());
            };
            Op::Join(
                a,
                b,
                KeySpec::Column(*left_column, *equivalence),
                KeySpec::Column(*right_column, *equivalence),
            )
        }
        RelDifferentialNode::AntiJoin {
            left,
            right,
            result_expr,
        } => {
            let Some((a, b)) = binary(left, right, ops)? else {
                return Ok(false);
            };
            let RelExpr::AntiJoin {
                left_column,
                right_column,
                equivalence,
                ..
            } = result_expr
            else {
                return Err(invalid());
            };
            let actual = lower_anti_support1220(b, *right_column, *equivalence, g, ops)?;
            Op::Blocker(
                a,
                b,
                KeySpec::Column(*left_column, *equivalence),
                BlockerRight1220::Occurrences(KeySpec::Column(actual, *equivalence), true),
            )
        }
        RelDifferentialNode::Difference { left, right, .. } => {
            let Some((a, b)) = binary(left, right, ops)? else {
                return Ok(false);
            };
            let right = if lower_debt1221(b, g, ops)? {
                BlockerRight1220::Debt
            } else {
                BlockerRight1220::Occurrences(KeySpec::Row(eqs(b)?), false)
            };
            if !set(a) && matches!(right, BlockerRight1220::Debt) {
                lower_rank1231(a, g, ops)?;
            }
            Op::Blocker(a, b, KeySpec::Row(eqs(a)?), right)
        }
        RelDifferentialNode::Group {
            input, result_expr, ..
        } => {
            let Some(c) = unary(input, ops)? else {
                return Ok(false);
            };
            let RelExpr::Group {
                group_columns,
                group_equivalences,
                aggregate,
                ..
            } = result_expr
            else {
                return Err(invalid());
            };
            {
                // Only remove single-consumer, cardinality-preserving Bag
                // projections. Set projections are quotient barriers.
                let mut child = c;
                let mut columns = group_columns.clone();
                let mut measure = match aggregate {
                    AggregateSpec::Count { .. } => None,
                    AggregateSpec::ExactF64Sum { value_column, .. } => Some(*value_column),
                };
                let mut absorbed = Vec::new();
                while g.user_count(child) == Some(1) {
                    match ops.get(&child) {
                        Some(Op::Linear(input, Linear::Project(projection), None)) => {
                            columns = columns
                                .iter()
                                .map(|&col| projection.get(col).copied().ok_or_else(invalid))
                                .collect::<Result<_, _>>()?;
                            measure = measure
                                .map(|col| projection.get(col).copied().ok_or_else(invalid))
                                .transpose()?;
                            absorbed.push(child);
                            child = *input;
                        }
                        Some(Op::Linear(input, Linear::Pass, None)) => {
                            absorbed.push(child);
                            child = *input;
                        }
                        _ => break,
                    }
                }
                if g.user_count(child) == Some(1) {
                    let mut fused = Vec::new();
                    let groups = columns
                        .iter()
                        .copied()
                        .zip(group_equivalences.iter().copied())
                        .collect::<Vec<_>>();
                    let tree =
                        TreeJoinSpec1214::compile(child, measure, &groups, g, ops, &mut fused)?;
                    if tree.roles.len() > 1
                        && fused
                            .iter()
                            .any(|n| matches!(ops.get(n), Some(Op::Linear(..))))
                    {
                        for n in fused.into_iter().chain(absorbed) {
                            ops.remove(&n);
                        }
                        ops.insert(
                            id,
                            if columns.is_empty() && tree.crossings == 0 {
                                Op::TreeJoin(tree)
                            } else {
                                Op::TreeProject(tree, ProjectedOutput1217::Aggregate)
                            },
                        );
                        return Ok(true);
                    }
                    if let Some(Op::Join(a, b, lk, rk)) = ops.get(&child).cloned() {
                        let width = g.result_type(a).ok_or_else(invalid)?.columns.len();
                        if columns.is_empty() {
                            let mut inputs = Vec::new();
                            let mut removed = Vec::new();
                            global_join_inputs1213(
                                child,
                                None,
                                measure,
                                g,
                                ops,
                                &mut inputs,
                                &mut removed,
                            )?;
                            let different = inputs.iter().any(|i| {
                                g.user_count(i.node) == Some(1)
                                    && matches!(ops.get(&i.node), Some(Op::Join(..)))
                            });
                            let contracted = if different {
                                removed.clear();
                                Op::TreeJoin(TreeJoinSpec1214::compile(
                                    child,
                                    measure,
                                    &[],
                                    g,
                                    ops,
                                    &mut removed,
                                )?)
                            } else {
                                Op::CountJoin(inputs, measure.is_some())
                            };
                            for n in removed {
                                ops.remove(&n);
                            }
                            for n in absorbed {
                                ops.remove(&n);
                            }
                            ops.insert(id, contracted);
                        } else {
                            let mut removed = Vec::new();
                            let groups = columns
                                .iter()
                                .copied()
                                .zip(group_equivalences.iter().copied())
                                .collect::<Vec<_>>();
                            let tree = TreeJoinSpec1214::compile(
                                child,
                                measure,
                                &groups,
                                g,
                                ops,
                                &mut removed,
                            )?;
                            if tree.roles.len() > 2 {
                                for n in removed {
                                    ops.remove(&n);
                                }
                                ops.insert(
                                    id,
                                    Op::TreeProject(tree, ProjectedOutput1217::Aggregate),
                                );
                            } else {
                                ops.remove(&child);
                                let spec = GroupJoinSpec1111::new(
                                    &columns,
                                    group_equivalences,
                                    width,
                                    measure,
                                )?;
                                ops.insert(id, Op::GroupJoin(a, b, lk, rk, spec));
                            }
                            for n in absorbed {
                                ops.remove(&n);
                            }
                        }
                        return Ok(true);
                    }
                }
            }
            Op::Group(
                c,
                group_columns.clone(),
                KeySpec::Group(group_columns.clone(), group_equivalences.clone()),
                aggregate.clone(),
            )
        }
        RelDifferentialNode::TopKWithTies {
            input, result_expr, ..
        } => {
            let Some(c) = unary(input, ops)? else {
                return Ok(false);
            };
            let RelExpr::TopKWithTies {
                column,
                ordering,
                direction,
                k,
                ..
            } = result_expr
            else {
                return Err(invalid());
            };
            Op::Top(c, *column, *ordering, *direction, *k)
        }
    };
    ops.insert(id, op);
    Ok(true)
}
// Only exact coefficient owners may be commoned. Two equal expressions in
// the same pinned semantic context have the same canonical mass function;
// their occurrence identities and raw representative order remain separate
// everywhere outside this private demand graph.
#[derive(PartialEq, Eq)]
struct DebtExpression1221<'a>(&'a RelDifferentialNode);
impl std::hash::Hash for DebtExpression1221<'_> {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        match self.0 {
            RelDifferentialNode::Scan { relation } => {
                0u8.hash(h);
                relation.hash(h);
            }
            RelDifferentialNode::FilterEqConst {
                input,
                column,
                value,
                equivalence,
            } => {
                1u8.hash(h);
                DebtExpression1221(input).hash(h);
                column.hash(h);
                value.hash(h);
                equivalence.hash(h);
            }
            RelDifferentialNode::FilterEqColumns {
                input,
                left_column,
                right_column,
                equivalence,
            } => {
                2u8.hash(h);
                DebtExpression1221(input).hash(h);
                left_column.hash(h);
                right_column.hash(h);
                equivalence.hash(h);
            }
            RelDifferentialNode::FilterOrderConst {
                input,
                column,
                value,
                ordering,
                comparison,
            } => {
                3u8.hash(h);
                DebtExpression1221(input).hash(h);
                column.hash(h);
                value.hash(h);
                ordering.hash(h);
                comparison.hash(h);
            }
            RelDifferentialNode::PromoteToBag { input, .. } => {
                4u8.hash(h);
                DebtExpression1221(input).hash(h);
            }
            RelDifferentialNode::Project { result_expr, .. }
            | RelDifferentialNode::JoinEq { result_expr, .. }
            | RelDifferentialNode::Difference { result_expr, .. }
            | RelDifferentialNode::Union { result_expr, .. }
            | RelDifferentialNode::AntiJoin { result_expr, .. }
            | RelDifferentialNode::Distinct { result_expr, .. }
            | RelDifferentialNode::Group { result_expr, .. }
            | RelDifferentialNode::TopKWithTies { result_expr, .. } => {
                5u8.hash(h);
                result_expr.hash(h);
            }
        }
    }
}
fn share_debt_owners1221(
    root: &RelDifferentialNode,
    g: &PreparedRelGraph,
    ops: &mut BTreeMap<NodeId, Op>,
) -> Result<(), RelQueryError> {
    fn collect<'a>(
        node: &'a RelDifferentialNode,
        id: NodeId,
        g: &PreparedRelGraph,
        ops: &BTreeMap<NodeId, Op>,
        owners: &mut std::collections::HashMap<DebtExpression1221<'a>, NodeId>,
        aliases: &mut BTreeMap<NodeId, NodeId>,
    ) -> Result<(), RelQueryError> {
        match node {
            RelDifferentialNode::Scan { .. } => {}
            RelDifferentialNode::FilterEqConst { input, .. }
            | RelDifferentialNode::FilterEqColumns { input, .. }
            | RelDifferentialNode::FilterOrderConst { input, .. }
            | RelDifferentialNode::Project { input, .. }
            | RelDifferentialNode::Distinct { input, .. }
            | RelDifferentialNode::Group { input, .. }
            | RelDifferentialNode::TopKWithTies { input, .. }
            | RelDifferentialNode::PromoteToBag { input, .. } => collect(
                input,
                g.unary_input(id).ok_or_else(invalid)?,
                g,
                ops,
                owners,
                aliases,
            )?,
            RelDifferentialNode::JoinEq { left, right, .. }
            | RelDifferentialNode::Difference { left, right, .. }
            | RelDifferentialNode::Union { left, right, .. }
            | RelDifferentialNode::AntiJoin { left, right, .. } => {
                let (a, b) = g.binary_inputs(id).ok_or_else(invalid)?;
                collect(left, a, g, ops, owners, aliases)?;
                collect(right, b, g, ops, owners, aliases)?;
            }
        }
        let rank = rank_owner1231(ops.get(&id));
        if rank
            || matches!(
                ops.get(&id),
                Some(
                    Op::TreeProject(_, ProjectedOutput1217::Debt)
                        | Op::DebtBinary(_, _, _, _, _, false)
                        | Op::DebtProject(..)
                        | Op::DebtAnti(_, _, _, _, false)
                )
            )
        {
            let first = *owners.entry(DebtExpression1221(node)).or_insert(id);
            // A later mass-only view may use an earlier full-row rank owner.
            // The inverse is not legal: distinct occurrence identities must
            // survive even when two expressions have identical coefficients.
            if !rank && first != id {
                aliases.insert(id, first);
            }
        }
        Ok(())
    }
    let mut aliases = BTreeMap::new();
    collect(
        root,
        g.root(),
        g,
        ops,
        &mut std::collections::HashMap::new(),
        &mut aliases,
    )?;
    if aliases.is_empty() {
        return Ok(());
    }
    let remap = |id: &mut NodeId| {
        if let Some(&owner) = aliases.get(id) {
            *id = owner
        }
    };
    for op in ops.values_mut() {
        match op {
            Op::DebtBinary(a, b, _, projected, _, _) => {
                if projected[0] {
                    remap(a);
                }
                if projected[1] {
                    remap(b);
                }
            }
            Op::DebtProject(c, _, false) | Op::DebtAnti(c, _, _, _, false) => remap(c),
            Op::Blocker(_, b, _, BlockerRight1220::Debt) => remap(b),
            _ => {}
        }
    }
    // Eliminate duplicate owners and their private input paths, not just
    // their outputs. Other ordinary consumers retain their own live paths.
    let mut live = BTreeSet::new();
    let mut stack = vec![g.root()];
    while let Some(id) = stack.pop() {
        if !live.insert(id) {
            continue;
        }
        stack.extend(ops.get(&id).ok_or_else(invalid)?.inputs1232());
    }
    ops.retain(|id, _| live.contains(id));
    Ok(())
}
impl Op {
    fn inputs1232(&self) -> Vec<NodeId> {
        match self {
            Self::Scan(_) => vec![],
            Self::Linear(c, ..)
            | Self::Group(c, ..)
            | Self::Top(c, ..)
            | Self::DebtProject(c, ..) => vec![*c],
            Self::Union(a, b, ..)
            | Self::Join(a, b, ..)
            | Self::GroupJoin(a, b, ..)
            | Self::Blocker(a, b, ..)
            | Self::DebtBinary(a, b, ..)
            | Self::DebtAnti(a, b, ..) => vec![*a, *b],
            Self::CountJoin(inputs, _) => inputs.iter().map(|i| i.node).collect(),
            Self::TreeJoin(spec) | Self::TreeProject(spec, _) => {
                spec.roles.iter().map(|r| r.node).collect()
            }
        }
    }
}
fn ordered_ops1221(
    program: &RelDifferentialProgram,
) -> Result<Option<BTreeMap<NodeId, Op>>, RelQueryError> {
    let g = program.physical_program().execution_graph();
    let mut ops = BTreeMap::new();
    if !lower(&program.root, g.root(), g, &mut ops)? {
        return Ok(None);
    }
    share_debt_owners1221(&program.root, g, &mut ops)?;
    Ok(Some(ops))
}
fn desires(
    delta: &[OccurrenceChange1105],
    work: &mut OccurrenceWork1105,
) -> Result<Desired, RelQueryError> {
    let mut result = Desired::new();
    for d in delta {
        if let Some(e) = &d.before {
            result.insert(e.identity.clone(), None, work)?;
        }
        if let Some(e) = &d.after {
            result.insert(e.identity.clone(), Some(e.clone()), work)?;
        }
    }
    Ok(result)
}
fn quotient(
    state: &mut State,
    node: NodeId,
    delta: &[OccurrenceChange1105],
    spec: &KeySpec,
    ctx: &SemanticContext,
    reg: &SemanticRegistry,
    work: &mut OccurrenceWork1105,
) -> Result<Desired, RelQueryError> {
    let keys = state.left.apply(delta, spec, ctx, reg, work)?;
    let mut wanted = Desired::new();
    for key in keys.keys() {
        let id = own_identity1291(work, Derivation1105::Class(node, key.clone()))?;
        let entry = state
            .left
            .get(key)
            .and_then(|b| b.iter().next())
            .map(|(_, e)| Entry {
                identity: id.clone(),
                order: e.order.clone(),
                row: e.row.clone(),
            });
        wanted.insert(id, entry, work)?;
    }
    release_private1247(keys, work);
    Ok(wanted)
}
fn branch(
    node: NodeId,
    side: bool,
    e: &Entry,
    work: &mut OccurrenceWork1105,
) -> Result<Entry, RelQueryError> {
    Ok(Entry {
        identity: own_identity1291(work, Derivation1105::Branch(node, side, e.identity.clone()))?,
        order: own_order1295(work, OccurrenceOrder1105::Branch(side, e.order.clone()))?,
        row: e.row.clone(),
    })
}
fn pair(
    node: NodeId,
    l: &Entry,
    r: &Entry,
    work: &mut OccurrenceWork1105,
) -> Result<Entry, RelQueryError> {
    let row = owned_row1260(work, hot_add1245(l.row.len(), r.row.len())?, |row| {
        row.extend_from_slice(&l.row);
        row.extend_from_slice(&r.row);
        Ok(())
    })?;
    Ok(Entry {
        identity: own_identity1291(
            work,
            Derivation1105::Pair(node, l.identity.clone(), r.identity.clone()),
        )?,
        order: own_order1295(
            work,
            OccurrenceOrder1105::Pair(l.order.clone(), r.order.clone()),
        )?,
        row,
    })
}
fn join(
    state: &mut State,
    node: NodeId,
    dl: &Delta,
    dr: &Delta,
    lk: &KeySpec,
    rk: &KeySpec,
    ctx: &SemanticContext,
    reg: &SemanticRegistry,
    work: &mut OccurrenceWork1105,
) -> Result<Desired, RelQueryError> {
    let oldl = state.left.clone();
    let oldr = (!oldl.0.is_empty()).then(|| state.right.clone());
    release_private1247(state.left.apply(dl, lk, ctx, reg, work)?, work);
    release_private1247(state.right.apply(dr, rk, ctx, reg, work)?, work);
    // Empty old L implies empty old join and every resulting left
    // occurrence must appear as an after endpoint in dl. Therefore the
    // left sweep covers all surviving pairs exactly once; a right sweep
    // could only revisit a pair it then discards, and needs no owner map.
    if oldl.0.is_empty() {
        let mut out = Desired::new();
        for l in dl.iter().filter_map(|change| change.after.as_ref()) {
            if let Some(bucket) = lk.lookup1248(&state.right.0, &l.row, ctx, reg, work)? {
                work.charge(bucket.len())?;
                for (_, r) in bucket.iter() {
                    let e = pair(node, l, r, work)?;
                    out.insert(e.identity.clone(), Some(e), work)?;
                }
            }
        }
        return Ok(out);
    }
    let oldr = oldr.expect("nonempty original left needs original right index");
    let mut changed = PersistentOrdMap::default();
    for e in dl
        .iter()
        .flat_map(|d| d.before.iter().chain(d.after.iter()))
    {
        hot_mark1245(&mut changed, e.identity.clone(), work)?;
    }
    let mut out = Desired::new();
    for after in [false, true] {
        let (left, right) = if after {
            (&state.left, &state.right)
        } else {
            (&oldl, &oldr)
        };
        for d in dl {
            if let Some(l) = if after { &d.after } else { &d.before } {
                if let Some(bucket) = lk.lookup1248(&right.0, &l.row, ctx, reg, work)? {
                    work.charge(bucket.len())?;
                    for (_, r) in bucket.iter() {
                        let e = pair(node, l, r, work)?;
                        out.insert(e.identity.clone(), after.then_some(e), work)?;
                    }
                }
            }
        }
        for d in dr {
            if let Some(r) = if after { &d.after } else { &d.before } {
                if let Some(bucket) = rk.lookup1248(&left.0, &r.row, ctx, reg, work)? {
                    work.charge(bucket.len())?;
                    for (_, l) in bucket.iter() {
                        if changed.contains_key(&l.identity) {
                            continue;
                        }
                        let e = pair(node, l, r, work)?;
                        out.insert(e.identity.clone(), after.then_some(e), work)?;
                    }
                }
            }
        }
    }
    release_private1247(changed, work);
    Ok(out)
}
#[cfg(test)]
#[test]
fn cont1575_empty_left_join_sweeps_each_final_pair_once() {
    use kernel_schema::{Schema, SemanticEnvironment};
    use kernel_types::{SchemaRevisionId, SemanticEnvId};
    let mut reg = SemanticRegistry::default();
    let mut env = SemanticEnvironment::new(SemanticEnvId::new(1));
    let eq = SemanticId::new(1);
    env.pin_module(
        eq,
        reg.install_equivalence(kernel_semantics::EquivalenceModule::I64Exact),
    );
    let context = SemanticContext {
        schema: Schema::new(SchemaRevisionId::new(1)),
        environment: env,
    };
    fn previous_join(
        state: &mut State,
        node: NodeId,
        dl: &Delta,
        dr: &Delta,
        lk: &KeySpec,
        rk: &KeySpec,
        ctx: &SemanticContext,
        reg: &SemanticRegistry,
        work: &mut OccurrenceWork1105,
    ) -> Result<Desired, RelQueryError> {
        let oldl = state.left.clone();
        let oldr = state.right.clone();
        release_private1247(state.left.apply(dl, lk, ctx, reg, work)?, work);
        release_private1247(state.right.apply(dr, rk, ctx, reg, work)?, work);
        let mut changed = PersistentOrdMap::default();
        for e in dl
            .iter()
            .flat_map(|d| d.before.iter().chain(d.after.iter()))
        {
            hot_mark1245(&mut changed, e.identity.clone(), work)?;
        }
        let mut out = Desired::new();
        for after in [false, true] {
            let (left, right) = if after {
                (&state.left, &state.right)
            } else {
                (&oldl, &oldr)
            };
            for d in dl {
                if let Some(l) = if after { &d.after } else { &d.before } {
                    if let Some(bucket) = lk.lookup1248(&right.0, &l.row, ctx, reg, work)? {
                        work.charge(bucket.len())?;
                        for (_, r) in bucket.iter() {
                            let e = pair(node, l, r, work)?;
                            out.insert(e.identity.clone(), after.then_some(e), work)?;
                        }
                    }
                }
            }
            for d in dr {
                if let Some(r) = if after { &d.after } else { &d.before } {
                    if let Some(bucket) = rk.lookup1248(&left.0, &r.row, ctx, reg, work)? {
                        work.charge(bucket.len())?;
                        for (_, l) in bucket.iter() {
                            if changed.contains_key(&l.identity) {
                                continue;
                            }
                            let e = pair(node, l, r, work)?;
                            out.insert(e.identity.clone(), after.then_some(e), work)?;
                        }
                    }
                }
            }
        }
        release_private1247(changed, work);
        Ok(out)
    }
    let run = |native: bool| -> (Vec<(usize, usize, i64, i64)>, usize, usize) {
        let mut work = OccurrenceWork1105::new(10_000);
        let mut state = State::default();
        let mk = |node, slot, value, work: &mut OccurrenceWork1105| {
            let h = StableRowHandle {
                slot,
                generation: 0,
            };
            Entry {
                identity: own_identity1291(work, Derivation1105::Scan(node, h)).unwrap(),
                order: own_order1295(work, OccurrenceOrder1105::Source(slot)).unwrap(),
                row: owned_row1260(work, 1, |r| {
                    r.push(Value::I64(value));
                    Ok(())
                })
                .unwrap(),
            }
        };
        let l0 = mk(0, 0, 9, &mut work);
        let l1 = mk(0, 1, 7, &mut work);
        let l2 = mk(0, 2, 9, &mut work);
        let old0 = mk(1, 0, 9, &mut work);
        let old1 = mk(1, 1, 7, &mut work);
        let new2 = mk(1, 2, 9, &mut work);
        let add = |r| OccurrenceChange1105 {
            before: None,
            after: Some(r),
        };
        let spec = KeySpec::Column(0, eq);
        let seeded = state
            .right
            .apply(
                &[add(old0.clone()), add(old1)],
                &spec,
                &context,
                &reg,
                &mut work,
            )
            .unwrap();
        release_private1247(seeded, &mut work);
        let left = vec![add(l2), add(l0), add(l1)];
        let right = vec![
            OccurrenceChange1105 {
                before: Some(old0),
                after: None,
            },
            add(new2),
        ];
        let before = work.canonical_probe_calls1276;
        let f = if native { join } else { previous_join };
        let result = f(
            &mut state, 2, &left, &right, &spec, &spec, &context, &reg, &mut work,
        )
        .unwrap();
        let probes = work.canonical_probe_calls1276 - before;
        let values = result
            .iter()
            .map(|(_, entry)| {
                let entry = entry.as_ref().unwrap();
                let OccurrenceOrder1105::Pair(l, r) = entry.order.as_ref() else {
                    panic!("pair")
                };
                let (OccurrenceOrder1105::Source(l), OccurrenceOrder1105::Source(r)) =
                    (l.as_ref(), r.as_ref())
                else {
                    panic!("source")
                };
                let [Value::I64(a), Value::I64(b)] = entry.row.as_slice() else {
                    panic!("values")
                };
                (*l, *r, *a, *b)
            })
            .collect::<Vec<_>>();
        let peak = work.covered_scratch_peak1241();
        result.release(&mut work);
        (values, probes, peak)
    };
    let old = run(false);
    let new = run(true);
    let independent = vec![(0, 2, 9, 9), (1, 1, 7, 7), (2, 2, 9, 9)];
    assert_eq!(old.0, independent);
    assert_eq!(new.0, independent);
    assert!(
        new.1 < old.1 && new.2 < old.2,
        "old {:?} new {:?}",
        (old.1, old.2),
        (new.1, new.2)
    );
    println!(
        "CONT1575_NATIVE_JOIN pairs=3 old_probes={} new_probes={} old_layout={} new_layout={} fifo=true PASS",
        old.1, new.1, old.2, new.2
    );
}

/// One exact annotated message per equality fiber and input. The inputs own
/// their occurrences; the contraction retains only mass and measured sum.
#[derive(Debug, Default)]
struct GlobalJoinClass1213 {
    count: usize,
    sum: kernel_aggregate::ExactF64Sum,
    nonfinite: usize,
    charge1588: ReplayHeaderCharge1257,
}
impl GlobalJoinClass1213 {
    fn owner_layout1588(&self) -> Result<usize, RelQueryError> {
        hot_add1245(
            rank_arc_layout1240::<Self>()?,
            rank_layout1240::<u64>(self.sum.limb_capacity1248())?,
        )
    }
}
type GlobalClassMap1590<K> = kernel_persistent::AllocatedOrdMap1257<
    K,
    Arc<GlobalJoinClass1213>,
    ReplayBackingAllocation1257,
>;
type GlobalInput1589 = GlobalClassMap1590<CanonicalRowKey>;
#[derive(Debug)]
struct CountJoinState1108 {
    inputs: Vec<GlobalInput1589, cfmd_allocator::NativeAllocation>,
    count: kernel_aggregate::ExactCount,
    sum: kernel_aggregate::ExactF64Sum,
    backing1589: ReplayHeaderCharge1257,
}
impl CountJoinState1108 {
    fn owner_layout1589(&self) -> Result<usize, RelQueryError> {
        let limbs = hot_add1245(self.count.limb_capacity1248(), self.sum.limb_capacity1248())?;
        hot_add1245(
            rank_arc_layout1240::<Self>()?,
            hot_add1245(
                rank_layout1240::<GlobalInput1589>(self.inputs.capacity())?,
                rank_layout1240::<u64>(limbs)?,
            )?,
        )
    }
    fn reconcile1589(&mut self) -> Result<(), RelQueryError> {
        let layout = self.owner_layout1589()?;
        self.backing1589.reconcile_owned_layout1335(layout);
        Ok(())
    }
}
trait GlobalClassKey1594: Ord + Clone {
    fn cells1594(&self) -> &[kernel_semantics::CanonicalEqKey];
}
impl GlobalClassKey1594 for CanonicalRowKey {
    fn cells1594(&self) -> &[kernel_semantics::CanonicalEqKey] {
        self.as_slice()
    }
}
impl GlobalClassKey1594 for kernel_semantics::CanonicalEqKey {
    fn cells1594(&self) -> &[kernel_semantics::CanonicalEqKey] {
        std::slice::from_ref(self)
    }
}
fn compare_global_class1594<K: GlobalClassKey1594>(
    probe: &mut CanonicalProbe1298,
    a: &K,
    b: &K,
) -> Result<std::cmp::Ordering, RelQueryError> {
    probe.compare_cells1364(a.cells1594(), b.cells1594())
}
fn lookup_global_class1594<
    'a,
    K: GlobalClassKey1594,
    V: Clone,
    A: kernel_persistent::MapAllocation1257,
>(
    map: &'a kernel_persistent::AllocatedOrdMap1257<K, V, A>,
    key: &[kernel_semantics::CanonicalEqKey],
    work: &mut OccurrenceWork1105,
) -> Result<Option<(&'a K, &'a V)>, RelQueryError> {
    let mut probe = CanonicalProbe1298::for_cells1364(key, map.lookup_comparison_bound1276())?;
    let result =
        map.try_get_by1276(|candidate| probe.compare_cells1364(candidate.cells1594(), key));
    work.settle_canonical_probe1298(probe)?;
    result
}
fn hot_global_class1248<K: GlobalClassKey1594>(
    map: &mut GlobalClassMap1590<K>,
    key: K,
    row: &Row,
    measure: Option<usize>,
    after: bool,
    work: &mut OccurrenceWork1105,
) -> Result<(bool, bool), RelQueryError> {
    let present = lookup_global_class1594(map, key.cells1594(), work)?.is_some();
    if !present && !after {
        return Err(invalid());
    }
    let allocator = work.replay_backing_allocator1257()?;
    let header = rank_arc_layout1240::<GlobalJoinClass1213>()?;
    if !present {
        work.reserve_message1244(header)?;
    }
    map.set_allocator1257(allocator.clone());
    if !present {
        let probe =
            CanonicalProbe1298::for_cells1364(key.cells1594(), map.lookup_comparison_bound1276())?;
        edit_output_key1339(
            map,
            key.clone(),
            Some(Arc::new(GlobalJoinClass1213 {
                charge1588: allocator.charge_header(header),
                ..Default::default()
            })),
            work,
            probe,
            compare_global_class1594,
        )?;
    }
    let mut probe =
        CanonicalProbe1298::for_cells1364(key.cells1594(), map.lookup_comparison_bound1276())?;
    let mut copied = 0;
    let before = allocator.0.live1257();
    let class = map.try_get_mut_admitted1298(
        &key,
        |a, b| compare_global_class1594(&mut probe, a, b),
        |bytes| {
            copied = bytes.ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
            work.reserve_message1244(copied)
        },
    );
    work.settle_canonical_probe1298(probe)?;
    let class = class?.ok_or_else(invalid)?;
    if allocator.0.is_funded1264() {
        let refund = hot_add1245(copied, before)?
            .checked_sub(allocator.0.live1257())
            .ok_or_else(invalid)?;
        work.release_message1244(refund);
    }
    let foreign = !cfmd_allocator::AllocationObserver1257::same_owner(
        class.charge1588.observer1311(),
        &allocator.0,
    );
    if Arc::get_mut(class).is_none() || foreign {
        let limbs = rank_layout1240::<u64>(class.sum.magnitude_bits1244().div_ceil(64))?;
        work.reserve_message1244(hot_add1245(header, limbs)?)?;
        let mut next = GlobalJoinClass1213 {
            count: class.count,
            sum: class.sum.clone(),
            nonfinite: class.nonfinite,
            charge1588: Default::default(),
        };
        next.charge1588 = allocator.charge_header(next.owner_layout1588()?);
        *class = Arc::new(next);
    }
    let class = Arc::get_mut(class).expect("private observed Global class");
    class.count = if after {
        class.count.checked_add(1)
    } else {
        class.count.checked_sub(1)
    }
    .ok_or_else(invalid)?;
    if let Some(column) = measure {
        let Some(Value::F64Bits(bits)) = row.get(column) else {
            return Err(RelQueryError::TypeMismatch);
        };
        let value = f64::from_bits(*bits);
        if value.is_finite() {
            let result = hot_edit_sum1248(&mut class.sum, value, after, work);
            let bytes = class.owner_layout1588()?;
            class.charge1588.reconcile_owned_layout1335(bytes);
            result?;
        } else {
            class.nonfinite = if after {
                class.nonfinite.checked_add(1)
            } else {
                class.nonfinite.checked_sub(1)
            }
            .ok_or_else(invalid)?;
        }
    }
    let nonempty = class.count != 0;
    if !nonempty {
        let probe =
            CanonicalProbe1298::for_cells1364(key.cells1594(), map.lookup_comparison_bound1276())?;
        let class = edit_output_key1339(map, key, None, work, probe, compare_global_class1594)?
            .ok_or_else(invalid)?;
        if Arc::strong_count(&class) == 1
            && Arc::weak_count(&class) == 0
            && cfmd_allocator::AllocationObserver1257::same_owner(
                class.charge1588.observer1311(),
                &allocator.0,
            )
        {
            let bytes = class.owner_layout1588()?;
            drop(class);
            work.release_message1244(bytes);
        }
    }
    Ok((present, nonempty))
}
#[cfg(test)]
#[test]
fn cont1588_global_join_signed_class_tracks_native_backing_across_exact_cow() {
    let pool = Arc::new(CoveredPreviewBudget1252::new(1 << 20));
    let fund = OccurrenceWork1105::replay_backing_fund_layout1259();
    let header = std::alloc::Layout::new::<[std::sync::atomic::AtomicUsize; 2]>()
        .extend(std::alloc::Layout::new::<GlobalJoinClass1213>())
        .unwrap()
        .0
        .pad_to_align()
        .size();
    let key = kernel_semantics::CanonicalEqKey::I64(2);
    let row = |x: f64| vec![Value::F64Bits(x.to_bits())];
    let mut map = GlobalClassMap1590::default();
    let mut short = OccurrenceWork1105::new(1)
        .with_covered_scratch_limit1241(fund + header - 1)
        .with_shared_preview_budget1252(Arc::clone(&pool));
    assert_eq!(
        hot_global_class1248(
            &mut map,
            key.clone(),
            &row(f64::MAX),
            Some(0),
            true,
            &mut short
        ),
        Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)
    );
    assert!(map.is_empty());
    drop(short);
    assert_eq!(pool.reserved(), 0);
    let work = || OccurrenceWork1105::new(128).with_shared_preview_budget1252(Arc::clone(&pool));
    let mut first = work();
    let mut exact = kernel_aggregate::ExactF64Sum::default();
    for x in [f64::MAX, -f64::MAX, 0.5] {
        hot_global_class1248(&mut map, key.clone(), &row(x), Some(0), true, &mut first).unwrap();
        exact.add(x).unwrap();
    }
    hot_global_class1248(
        &mut map,
        key.clone(),
        &row(-f64::MAX),
        Some(0),
        false,
        &mut first,
    )
    .unwrap();
    exact.remove(-f64::MAX).unwrap();
    let old = Arc::clone(map.get(&key).unwrap());
    assert_eq!(old.sum, exact);
    assert_eq!(old.count, 2);
    assert!(old.sum.magnitude_bits1244() > 2000);
    let bytes = |x: &GlobalJoinClass1213| {
        header
            + std::alloc::Layout::array::<u64>(x.sum.limb_capacity1248())
                .unwrap()
                .size()
    };
    let starter_pages = map.estimated_heap_bytes();
    assert!(starter_pages > 0);
    drop(first);
    assert_eq!(pool.reserved(), fund + bytes(&old) + starter_pages);
    let mut changed = work();
    hot_global_class1248(
        &mut map,
        key.clone(),
        &row(f64::MAX),
        Some(0),
        false,
        &mut changed,
    )
    .unwrap();
    let latest = Arc::clone(map.get(&key).unwrap());
    assert!(!Arc::ptr_eq(&old, &latest));
    assert_eq!(latest.count, 1);
    assert_eq!(latest.sum.finish(), 0.5);
    drop(changed);
    let mut retire = work();
    assert_eq!(
        hot_global_class1248(
            &mut map,
            key.clone(),
            &row(0.5),
            Some(0),
            false,
            &mut retire
        )
        .unwrap(),
        (true, false)
    );
    assert!(map.is_empty());
    drop(map);
    drop(retire);
    assert_eq!(pool.reserved(), 2 * fund + bytes(&old) + bytes(&latest));
    drop(old);
    assert_eq!(pool.reserved(), fund + bytes(&latest));
    drop(latest);
    assert_eq!(pool.reserved(), 0);
    println!(
        "CONT1588_GLOBAL_CLASS signs=true exact_COW=true limbs_retained=true one_short=true last_drop=0 PASS"
    );
}
#[cfg(test)]
#[test]
fn cont1596_global_retained_class_lookup_charges_real_equal_text_request() {
    use kernel_semantics::CanonicalEqKey::TextExact;
    let len = 8 * 1024;
    let old_text = kernel_model::PayloadText::from("a".repeat(len));
    let query_text = kernel_model::PayloadText::from("a".repeat(len));
    assert_ne!(old_text.as_ptr(), query_text.as_ptr());
    let owner = CanonicalRowKey::from(vec![TextExact(old_text)]);
    let query = CanonicalRowKey::from(vec![TextExact(query_text)]);
    let mut map = GlobalClassMap1590::default();
    let mut work = OccurrenceWork1105::new(4);
    hot_global_class1248(&mut map, owner, &Vec::new(), None, true, &mut work).unwrap();
    let (a, b) = (
        work.canonical_probe_calls1276,
        work.canonical_text_requested1274,
    );
    let (_, class) = lookup_global_class1594(&map, query.as_slice(), &mut work)
        .unwrap()
        .unwrap();
    let calls = work.canonical_probe_calls1276 - a;
    assert_eq!(class.count, 1);
    assert!(calls > 0);
    assert_eq!(work.canonical_text_requested1274 - b, 2 * len * calls);
    println!(
        "CONT1596_GLOBAL_CANONICAL probes={calls} bound_read_bytes={}",
        2 * len * calls
    );
}
fn aggregate_clone_layout1248(
    count: &kernel_aggregate::ExactCount,
    sum: &kernel_aggregate::ExactF64Sum,
) -> Result<usize, RelQueryError> {
    rank_layout1240::<u64>(hot_add1245(
        count.magnitude_bits1248().div_ceil(64),
        sum.magnitude_bits1244().div_ceil(64),
    )?)
}
fn hot_count_change1248(
    count: &mut kernel_aggregate::ExactCount,
    before: &ExactNatural,
    after: &ExactNatural,
    work: &mut OccurrenceWork1105,
) -> Result<(), RelQueryError> {
    count.remove_exact(before)?;
    let old = count.limb_capacity1248();
    let needed = hot_add1245(
        count
            .magnitude_bits1248()
            .div_ceil(64)
            .max(after.bit_len().div_ceil(64)),
        1,
    )?;
    let request = if !after.is_zero() && needed > old {
        needed
    } else {
        0
    };
    let bytes = rank_layout1240::<u64>(request)?;
    work.reserve_message1244(bytes)?;
    if request != 0 {
        count
            .try_reserve_limbs1248(request)
            .map_err(|_| RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
    }
    if !after.is_zero() {
        count.add_exact(after);
    }
    settle_hot_layout1248(
        work,
        bytes,
        0,
        rank_layout1240::<u64>(old)?,
        rank_layout1240::<u64>(count.limb_capacity1248())?,
    )
}
// Each term contracts disjoint input roles. A role contributes at most
// usize::MAX occurrences; finite F64 magnitudes use at most 2098 bits
// before multiplicity. Include both returned terms and old/new product
// overlap (plus a small fixed limb margin), not joined output cardinality.
fn aggregate_term_layout1248(roles: usize, sum: bool) -> Result<usize, RelQueryError> {
    let mass = hot_add1245(
        roles
            .checked_mul((usize::BITS as usize).div_ceil(64))
            .ok_or_else(invalid)?,
        4,
    )?;
    let measure = if sum {
        hot_add1245(mass, 2098usize.div_ceil(64) + 2)?
    } else {
        0
    };
    rank_layout1240::<u64>(
        hot_add1245(mass, measure)?
            .checked_mul(8)
            .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?,
    )
}
fn count_join_owner1248<'a>(
    owner: &'a mut Option<Arc<CountJoinState1108>>,
    roles: usize,
    work: &mut OccurrenceWork1105,
) -> Result<&'a mut CountJoinState1108, RelQueryError> {
    let allocator = work.replay_backing_allocator1257()?;
    let needs_owner = match owner {
        None => true,
        Some(old) => {
            if old.inputs.len() != roles {
                return Err(invalid());
            }
            !cfmd_allocator::AllocationObserver1257::same_owner(
                old.backing1589.observer1311(),
                &allocator.0,
            ) || Arc::get_mut(old).is_none()
        }
    };
    if needs_owner {
        let clone = owner
            .as_ref()
            .map(|o| aggregate_clone_layout1248(&o.count, &o.sum))
            .transpose()?
            .unwrap_or(0);
        work.reserve_message1244(hot_add1245(
            rank_arc_layout1240::<CountJoinState1108>()?,
            hot_add1245(rank_layout1240::<GlobalInput1589>(roles)?, clone)?,
        )?)?;
        let mut inputs = Vec::new_in(cfmd_allocator::NativeAllocation);
        inputs
            .try_reserve_exact(roles)
            .map_err(|_| RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
        let (count, sum) = if let Some(old) = owner.as_ref() {
            inputs.extend(old.inputs.iter().cloned());
            (old.count.clone(), old.sum.clone())
        } else {
            inputs.resize_with(roles, GlobalInput1589::default);
            (Default::default(), Default::default())
        };
        let mut next = CountJoinState1108 {
            inputs,
            count,
            sum,
            backing1589: Default::default(),
        };
        next.backing1589 = allocator.charge_header(next.owner_layout1589()?);
        *owner = Some(Arc::new(next));
    }
    Ok(
        Arc::get_mut(owner.as_mut().expect("classified Global owner"))
            .expect("private observed Global state"),
    )
}
#[cfg(test)]
#[test]
fn cont1591_global_join_root_retains_exact_coefficients_and_role_array() {
    let pool = Arc::new(CoveredPreviewBudget1252::new(1 << 20));
    let fund = OccurrenceWork1105::replay_backing_fund_layout1259();
    let mut slot = None;
    let new_work =
        || OccurrenceWork1105::new(1024).with_shared_preview_budget1252(Arc::clone(&pool));
    let mut first = new_work();
    let state = count_join_owner1248(&mut slot, 3, &mut first).unwrap();
    let big = (1u128 << 99) + 3;
    let wide = ExactNatural::from_u128(big);
    hot_count_change1248(&mut state.count, &ExactNatural::zero(), &wide, &mut first).unwrap();
    hot_edit_sum1248(&mut state.sum, f64::MAX, true, &mut first).unwrap();
    state.reconcile1589().unwrap();
    let old = Arc::clone(slot.as_ref().unwrap());
    assert_eq!(old.count, kernel_aggregate::ExactCount::from_u128(big));
    assert_eq!(old.sum.finish(), f64::MAX);
    let bytes = |x: &CountJoinState1108| {
        use std::{alloc::Layout, sync::atomic::AtomicUsize};
        assert_eq!(x.inputs.capacity(), 3);
        Layout::new::<[AtomicUsize; 2]>()
            .extend(Layout::new::<CountJoinState1108>())
            .unwrap()
            .0
            .pad_to_align()
            .size()
            + Layout::array::<GlobalInput1589>(3).unwrap().size()
            + Layout::array::<u64>(x.count.limb_capacity1248() + x.sum.limb_capacity1248())
                .unwrap()
                .size()
    };
    drop(first);
    assert_eq!(pool.reserved(), fund + bytes(&old));
    let mut second = new_work();
    let state = count_join_owner1248(&mut slot, 3, &mut second).unwrap();
    hot_count_change1248(
        &mut state.count,
        &wide,
        &ExactNatural::from_u128(7),
        &mut second,
    )
    .unwrap();
    hot_edit_sum1248(&mut state.sum, f64::MAX, false, &mut second).unwrap();
    hot_edit_sum1248(&mut state.sum, 0.5, true, &mut second).unwrap();
    state.reconcile1589().unwrap();
    let successor = slot.take().unwrap();
    assert_eq!(successor.count.finish_u64().unwrap(), 7);
    assert_eq!(successor.sum.finish(), 0.5);
    assert_eq!(old.count, kernel_aggregate::ExactCount::from_u128(big));
    assert_eq!(old.sum.finish(), f64::MAX);
    drop(second);
    assert_eq!(pool.reserved(), 2 * fund + bytes(&old) + bytes(&successor));
    drop(old);
    assert_eq!(pool.reserved(), fund + bytes(&successor));
    drop(successor);
    assert_eq!(pool.reserved(), 0);
    println!(
        "CONT1591_GLOBAL_ROOT exact_count_bits=100 native_roles=3 retained_sum=true exact_COW=true last_drop=0 PASS"
    );
}
fn global_join_contribution1213(
    inputs: &[GlobalInput1589],
    spec: &[GlobalJoinInput1213],
    key: &CanonicalRowKey,
    sum: bool,
    work: &mut OccurrenceWork1105,
) -> Result<(kernel_exact::ExactNatural, kernel_aggregate::ExactF64Sum), RelQueryError> {
    // Every live input mass is a native machine scalar, even when their
    // exact product greatly exceeds that scalar. One limb per role is
    // sufficient and already included by aggregate_term_layout1248.
    let mut mass = kernel_exact::ExactNatural::try_one_with_limb_capacity1597(spec.len())
        .map_err(|_| RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
    let mut measure = None;
    for (input, role) in inputs.iter().zip(spec) {
        work.charge(1)?;
        let Some((_, class)) = lookup_global_class1594(input, key.as_slice(), work)? else {
            return Ok((kernel_exact::ExactNatural::zero(), Default::default()));
        };
        if sum && role.measure.is_some() {
            measure = Some(class);
        } else {
            mass.multiply_u64_assign(u64::try_from(class.count).map_err(|_| invalid())?);
        }
    }
    let mut value = kernel_aggregate::ExactF64Sum::default();
    if sum {
        let measured = measure.ok_or_else(invalid)?;
        if measured.nonfinite != 0 {
            return Err(kernel_aggregate::AggregateError::NonFiniteInput.into());
        }
        value = measured.sum.clone();
        value.multiply_exact(&mass);
    }
    Ok((mass, value))
}
fn count_join1108(
    state: &mut CountJoinState1108,
    node: NodeId,
    spec: &[GlobalJoinInput1213],
    sum: bool,
    deltas: &NodeDeltas1233,
    ctx: &SemanticContext,
    reg: &SemanticRegistry,
    work: &mut OccurrenceWork1105,
) -> Result<Desired, RelQueryError> {
    let _phase = cfmd_allocator::AllocationPhase::start("query1213_global_join_fibers");
    let result = work.with_message1244(rank_layout1240::<GlobalInput1589>(spec.len())?, |work| {
        let old = state.inputs.clone();
        let mut touched = PersistentOrdMap::<CanonicalRowKey, ()>::default();
        for (input, role) in state.inputs.iter_mut().zip(spec) {
            let delta = deltas.get(&role.node).ok_or_else(invalid)?;
            for after in [false, true] {
                for edit in delta.iter() {
                    let Some(entry) = (if after { &edit.after } else { &edit.before }) else {
                        continue;
                    };
                    work.charge(1)?;
                    let base = work.key_backing_reserved1243;
                    let candidate = role.key.key(&entry.row, ctx, reg, work)?;
                    let existing =
                        lookup_global_class1594(input, candidate.as_slice(), work)?.map(|(k, _)| k);
                    let existing = if existing.is_some() {
                        existing
                    } else {
                        lookup_global_class1594(&touched, candidate.as_slice(), work)?
                            .map(|(k, _)| k)
                    };
                    let key = if let Some(existing) = existing {
                        let existing = existing.clone();
                        drop(candidate);
                        work.key_backing_reserved1243 = base;
                        existing
                    } else {
                        candidate
                    };
                    hot_global_class1248(
                        input,
                        key.clone(),
                        &entry.row,
                        role.measure,
                        after,
                        work,
                    )?;
                    hot_mark1245(&mut touched, key, work)?;
                }
            }
        }
        let term = aggregate_term_layout1248(spec.len(), sum)?;
        for key in touched.keys() {
            work.with_message1244(term, |work| {
                let (before, before_sum) =
                    global_join_contribution1213(&old, spec, key, sum, work)?;
                let (after, after_sum) =
                    global_join_contribution1213(&state.inputs, spec, key, sum, work)?;
                if sum {
                    hot_sum1245(&mut state.sum, &before_sum, false, work)?;
                    hot_sum1245(&mut state.sum, &after_sum, true, work)?;
                } else {
                    hot_count_change1248(&mut state.count, &before, &after, work)?;
                }
                Ok(())
            })?;
        }
        release_private1247(touched, work);
        let value = if sum {
            Value::F64Bits(state.sum.finish().to_bits())
        } else {
            Value::I64(state.count.finish_i64()?)
        };
        let identity = own_identity1291(
            work,
            Derivation1105::Class(node, CanonicalRowKey::default()),
        )?;
        let mut wanted = Desired::new();
        wanted.insert(
            identity.clone(),
            Some(Entry {
                identity,
                order: own_order1295(work, OccurrenceOrder1105::Global)?,
                row: scalar_row1260(work, value)?,
            }),
            work,
        )?;
        Ok(wanted)
    });
    state.reconcile1589()?;
    result
}

// A binary Join tree induces a tree on its single-consumer input roles:
// each absorbed Join adds one edge between its two disjoint leaf sets.
#[derive(Debug, Clone, PartialEq, Eq)]
struct TreeJoinRole1214 {
    node: NodeId,
    keys: Vec<(usize, SemanticId)>,
    children: Vec<(usize, usize)>, // (child postorder index, local key slot)
    measure: Option<usize>,
    leaf: usize,
    groups: Vec<(usize, usize, SemanticId)>, // (output position, local column, equivalence)
    predicates: Vec<LinearIslandPredicate>,
    constraints: Vec<(usize, usize, SemanticId)>,
}
impl TreeJoinRole1214 {
    fn accepts1218(
        &self,
        row: &[Value],
        ctx: &SemanticContext,
        reg: &SemanticRegistry,
        work: &mut OccurrenceWork1105,
    ) -> Result<bool, RelQueryError> {
        for predicate in &self.predicates {
            work.charge(1)?;
            if !work.predicate1242(predicate, row, ctx, reg)? {
                return Ok(false);
            }
        }
        Ok(true)
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
enum TreeOrderShape1216 {
    Leaf(usize),
    Pair(NodeId, Box<Self>, Box<Self>),
}
impl TreeOrderShape1216 {
    fn order(
        &self,
        leaves: &[(usize, Order)],
        work: &mut OccurrenceWork1105,
    ) -> Result<Order, RelQueryError> {
        match self {
            Self::Leaf(i) => leaves
                .get(*i)
                .filter(|(j, _)| i == j)
                .map(|(_, o)| o.clone())
                .ok_or_else(invalid),
            Self::Pair(_, a, b) => {
                let a = a.order(leaves, work)?;
                let b = b.order(leaves, work)?;
                own_order1295(work, OccurrenceOrder1105::Pair(a, b))
            }
        }
    }
    fn identity1230(
        &self,
        leaves: &[&Entry],
        work: &mut OccurrenceWork1105,
    ) -> Result<Id, RelQueryError> {
        match self {
            Self::Leaf(i) => leaves
                .get(*i)
                .map(|e| e.identity.clone())
                .ok_or_else(invalid),
            Self::Pair(node, a, b) => {
                let a = a.identity1230(leaves, work)?;
                let b = b.identity1230(leaves, work)?;
                own_identity1291(work, Derivation1105::Pair(*node, a, b))
            }
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
struct TreeJoinSpec1214 {
    roles: Vec<TreeJoinRole1214>,
    sum: bool,
    shape: TreeOrderShape1216,
    crossings: usize,
    output_width: usize,
}
impl TreeJoinSpec1214 {
    fn compile(
        node: NodeId,
        measure: Option<usize>,
        groups: &[(usize, SemanticId)],
        g: &PreparedRelGraph,
        ops: &BTreeMap<NodeId, Op>,
        removed: &mut Vec<NodeId>,
    ) -> Result<Self, RelQueryError> {
        type Column = (usize, usize); // role, local column
        type Edge = (Column, Column, SemanticId);
        fn flatten(
            n: NodeId,
            g: &PreparedRelGraph,
            ops: &BTreeMap<NodeId, Op>,
            nodes: &mut Vec<NodeId>,
            edges: &mut Vec<Edge>,
            predicates: &mut Vec<(usize, LinearIslandPredicate)>,
            crossings: &mut Vec<Edge>,
            removed: &mut Vec<NodeId>,
        ) -> Result<(Vec<Column>, TreeOrderShape1216), RelQueryError> {
            if g.user_count(n) == Some(1) {
                match ops.get(&n) {
                    Some(Op::Join(a, b, KeySpec::Column(l, eq), KeySpec::Column(r, req))) => {
                        if eq != req {
                            return Err(invalid());
                        }
                        let (mut left, ls) =
                            flatten(*a, g, ops, nodes, edges, predicates, crossings, removed)?;
                        let (right, rs) =
                            flatten(*b, g, ops, nodes, edges, predicates, crossings, removed)?;
                        edges.push((
                            *left.get(*l).ok_or_else(invalid)?,
                            *right.get(*r).ok_or_else(invalid)?,
                            *eq,
                        ));
                        left.extend(right);
                        removed.push(n);
                        return Ok((
                            left,
                            TreeOrderShape1216::Pair(n, Box::new(ls), Box::new(rs)),
                        ));
                    }
                    Some(Op::Linear(c, linear, None)) => {
                        let before = (
                            nodes.len(),
                            edges.len(),
                            predicates.len(),
                            crossings.len(),
                            removed.len(),
                        );
                        let (mut columns, shape) =
                            flatten(*c, g, ops, nodes, edges, predicates, crossings, removed)?;
                        let absorbed = match linear {
                            Linear::Pass => true,
                            Linear::Project(projection) => {
                                columns = projection
                                    .iter()
                                    .map(|&i| columns.get(i).copied().ok_or_else(invalid))
                                    .collect::<Result<_, _>>()?;
                                true
                            }
                            Linear::Filter(predicate) => {
                                let input = g.result_type(*c).ok_or_else(invalid)?;
                                if let Some(local) =
                                    predicate.relocate_typed1229(&columns, input)?
                                {
                                    predicates.push(local);
                                    true
                                } else if let Some(crossing) =
                                    predicate.crossing_typed1228(&columns, input)
                                {
                                    crossings.push(crossing);
                                    true
                                } else {
                                    false
                                }
                            }
                        };
                        if absorbed {
                            removed.push(n);
                            return Ok((columns, shape));
                        }
                        nodes.truncate(before.0);
                        edges.truncate(before.1);
                        predicates.truncate(before.2);
                        crossings.truncate(before.3);
                        removed.truncate(before.4);
                    }
                    _ => {}
                }
            }
            let index = nodes.len();
            nodes.push(n);
            Ok((
                (0..g.result_type(n).ok_or_else(invalid)?.columns.len())
                    .map(|col| (index, col))
                    .collect(),
                TreeOrderShape1216::Leaf(index),
            ))
        }
        let mut nodes = Vec::new();
        let mut edges = Vec::new();
        let mut predicates = Vec::new();
        let mut crossings = Vec::new();
        let (cols, shape) = flatten(
            node,
            g,
            ops,
            &mut nodes,
            &mut edges,
            &mut predicates,
            &mut crossings,
            removed,
        )?;
        let measured = measure
            .map(|i| cols.get(i).copied().ok_or_else(invalid))
            .transpose()?;
        let mut projected = vec![Vec::new(); nodes.len()];
        for (pos, &(col, eq)) in groups.iter().enumerate() {
            let &(r, c) = cols.get(col).ok_or_else(invalid)?;
            projected[r].push((pos, c, eq));
        }
        let root = measured.map_or_else(
            || projected.iter().position(|g| !g.is_empty()).unwrap_or(0),
            |(r, _)| r,
        );
        let mut adj = vec![Vec::<(usize, usize, usize, SemanticId)>::new(); nodes.len()];
        for ((a, ac), (b, bc), eq) in edges {
            adj[a].push((b, ac, bc, eq));
            adj[b].push((a, bc, ac, eq));
        }
        fn orient(
            r: usize,
            parent: Option<(usize, usize, SemanticId)>,
            nodes: &[NodeId],
            adj: &[Vec<(usize, usize, usize, SemanticId)>],
            measured: Option<Column>,
            projected: &[Vec<(usize, usize, SemanticId)>],
            out: &mut Vec<TreeJoinRole1214>,
        ) -> usize {
            let mut keys = Vec::new();
            if let Some((_, col, eq)) = parent {
                keys.push((col, eq));
            }
            let mut children = Vec::new();
            for &(child, col, cc, eq) in &adj[r] {
                if parent.is_some_and(|(p, _, _)| p == child) {
                    continue;
                }
                let slot = keys
                    .iter()
                    .position(|k| *k == (col, eq))
                    .unwrap_or_else(|| {
                        keys.push((col, eq));
                        keys.len() - 1
                    });
                let idx = orient(
                    child,
                    Some((r, cc, eq)),
                    nodes,
                    adj,
                    measured,
                    projected,
                    out,
                );
                children.push((idx, slot));
            }
            let index = out.len();
            out.push(TreeJoinRole1214 {
                node: nodes[r],
                keys,
                children,
                measure: measured.filter(|(i, _)| *i == r).map(|(_, c)| c),
                leaf: r,
                groups: projected[r].clone(),
                predicates: Vec::new(),
                constraints: Vec::new(),
            });
            index
        }
        let mut roles = Vec::new();
        orient(root, None, &nodes, &adj, measured, &projected, &mut roles);
        for (leaf, predicate) in predicates {
            roles
                .iter_mut()
                .find(|r| r.leaf == leaf)
                .ok_or_else(invalid)?
                .predicates
                .push(predicate);
        }
        for (id, ((a, l), (b, r), eq)) in crossings.iter().copied().enumerate() {
            roles
                .iter_mut()
                .find(|role| role.leaf == a)
                .ok_or_else(invalid)?
                .constraints
                .push((id, l, eq));
            roles
                .iter_mut()
                .find(|role| role.leaf == b)
                .ok_or_else(invalid)?
                .constraints
                .push((id, r, eq));
        }
        Ok(Self {
            roles,
            sum: measure.is_some(),
            shape,
            crossings: crossings.len(),
            output_width: groups.len(),
        })
    }
    fn bound(
        &self,
        mass: &PersistentOrdMap<NodeId, usize>,
        delta: &PersistentOrdMap<NodeId, usize>,
    ) -> (usize, usize) {
        let mut changed = Vec::<usize>::with_capacity(self.roles.len());
        let mut work = 0usize;
        let mut output = false;
        for role in &self.roles {
            let direct = delta[&role.node].saturating_mul(2);
            let n = mass[&role.node].saturating_mul(2);
            let active_children = role
                .children
                .iter()
                .filter(|(c, _)| changed[*c] != 0)
                .count();
            let probes = role.children.iter().fold(0usize, |acc, (c, _)| {
                acc.saturating_add(changed[*c].saturating_mul(2))
            });
            let candidates = if active_children == 0 {
                direct.min(n)
            } else {
                n
            };
            // Each old/new class belongs to exactly one posting for a child slot.
            work = work
                .saturating_add(
                    direct.saturating_mul(
                        role.keys
                            .len()
                            .saturating_add(role.predicates.len())
                            .saturating_add(1),
                    ),
                )
                .saturating_add(probes)
                .saturating_add(n.saturating_mul(active_children))
                .saturating_add(
                    candidates.saturating_mul(
                        2usize
                            .saturating_mul(role.children.len().saturating_add(1))
                            .saturating_add(2),
                    ),
                );
            changed.push(candidates);
            output = direct != 0 || active_children != 0;
        }
        let out = usize::from(output);
        (out, work.saturating_add(out))
    }
    fn initial_bound(&self, mass: &BTreeMap<NodeId, usize>) -> usize {
        self.roles.iter().fold(0usize, |acc, r| {
            acc.saturating_add(
                mass[&r.node].saturating_mul(
                    r.keys
                        .len()
                        .saturating_add(r.predicates.len())
                        .saturating_add(r.children.len().saturating_mul(3))
                        .saturating_add(4),
                ),
            )
        })
    }
    fn grouped_bound1216(
        &self,
        mass: &impl for<'k> std::ops::Index<&'k NodeId, Output = usize>,
        delta: &impl for<'k> std::ops::Index<&'k NodeId, Output = usize>,
    ) -> (usize, usize, usize) {
        let mut group_mass = Vec::<usize>::with_capacity(self.roles.len());
        let mut active = Vec::<bool>::with_capacity(self.roles.len());
        let mut work = 0usize;
        for role in &self.roles {
            let n = mass[&role.node];
            let direct = delta[&role.node].saturating_mul(2);
            let local = if role.groups.is_empty() && role.constraints.is_empty() {
                1
            } else {
                n
            };
            let child_product = role
                .children
                .iter()
                .fold(1usize, |p, (i, _)| p.saturating_mul(group_mass[*i].max(1)));
            let changed = role.children.iter().any(|(i, _)| active[*i]);
            let visits = if changed {
                n.saturating_mul(2)
            } else {
                direct.min(n.saturating_mul(2))
            };
            let probes =
                role.children
                    .iter()
                    .filter(|(i, _)| active[*i])
                    .fold(0usize, |p, (i, _)| {
                        let child = &self.roles[*i];
                        p.saturating_add(mass[&child.node].saturating_mul(4))
                            .saturating_add(n.saturating_mul(2))
                    });
            work = work
                .saturating_add(
                    direct.saturating_mul(
                        role.keys
                            .len()
                            .saturating_add(role.groups.len())
                            .saturating_add(role.constraints.len())
                            .saturating_add(role.predicates.len())
                            .saturating_add(2),
                    ),
                )
                .saturating_add(probes)
                .saturating_add(
                    visits.saturating_mul(child_product).saturating_mul(
                        role.children
                            .len()
                            .saturating_mul(4usize.saturating_add(self.crossings.saturating_mul(8)))
                            .saturating_add(12),
                    ),
                );
            group_mass.push(
                local.saturating_mul(
                    role.children
                        .iter()
                        .fold(1usize, |p, (i, _)| p.saturating_mul(group_mass[*i])),
                ),
            );
            active.push(changed || direct != 0);
        }
        let n = if self.output_width == 0 {
            1
        } else {
            *group_mass.last().unwrap_or(&0)
        };
        let out = if active.last() == Some(&true) {
            n.saturating_mul(2)
        } else {
            0
        };
        (n, out, work.saturating_add(out.saturating_mul(4)))
    }
}
type TreeKey1214 = kernel_semantics::CanonicalEqKey;
type TreePostingBucket1600 =
    kernel_persistent::AllocatedOrdMap1257<CanonicalRowKey, (), ReplayBackingAllocation1257>;
type TreePostings1214 = kernel_persistent::AllocatedOrdMap1257<
    TreeKey1214,
    TreePostingBucket1600,
    ReplayBackingAllocation1257,
>;
fn lookup_tree_posting1600<'a>(
    map: &'a TreePostings1214,
    key: &TreeKey1214,
    work: &mut OccurrenceWork1105,
) -> Result<Option<&'a TreePostingBucket1600>, RelQueryError> {
    Ok(lookup_global_class1594(map, key.cells1594(), work)?.map(|(_, bucket)| bucket))
}
fn edit_tree_posting1600(
    map: &mut TreePostings1214,
    cell: &TreeKey1214,
    key: &CanonicalRowKey,
    remove: bool,
    work: &mut OccurrenceWork1105,
) -> Result<(), RelQueryError> {
    let old_bucket = lookup_tree_posting1600(map, cell, work)?;
    if remove && old_bucket.is_none() {
        return Err(invalid());
    }
    let mut bucket = old_bucket.cloned().unwrap_or_default();
    let allocator = work.replay_backing_allocator1257()?;
    bucket.set_allocator1257(allocator.clone());
    let probe =
        CanonicalProbe1298::for_cells1364(key.as_slice(), bucket.lookup_comparison_bound1276())?;
    let old = edit_output_key1339(
        &mut bucket,
        key.clone(),
        (!remove).then_some(()),
        work,
        probe,
        compare_global_class1594,
    )?;
    if old.is_some() != remove {
        return Err(invalid());
    }
    let replacement = (!bucket.is_empty()).then_some(bucket);
    let prior = map.allocator1257().clone();
    let probe =
        CanonicalProbe1298::for_cells1364(cell.cells1594(), map.lookup_comparison_bound1276())?;
    map.set_allocator1257(allocator);
    let edited = edit_output_key1339(
        map,
        cell.clone(),
        replacement,
        work,
        probe,
        compare_global_class1594,
    );
    if edited.is_err() {
        map.set_allocator1257(prior);
    }
    edited.map(|_| ())
}
#[cfg(test)]
#[test]
fn cont1600_tree_posting_pages_keep_their_issuing_preview_and_refuse_one_short() {
    use kernel_semantics::CanonicalEqKey::I64;
    let key = |i| CanonicalRowKey::from(vec![I64(9), I64(i)]);
    let pool = Arc::new(CoveredPreviewBudget1252::new(1 << 20));
    let fund = OccurrenceWork1105::replay_backing_fund_layout1259();
    let mut hierarchy = TreePostings1214::default();
    let mut independent = TreePostingBucket1600::default();
    let inner_bound = independent.private_insert_layout_bound1240().unwrap();
    let outer_bound = hierarchy.private_insert_layout_bound1240().unwrap();
    independent.insert(key(1), ());
    let inner = independent.estimated_heap_bytes();
    let exact = fund + inner_bound.max(inner + outer_bound);
    let mut short = OccurrenceWork1105::new(8)
        .with_covered_scratch_limit1241(exact - 1)
        .with_shared_preview_budget1252(Arc::clone(&pool));
    assert_eq!(
        edit_tree_posting1600(&mut hierarchy, &I64(9), &key(1), false, &mut short),
        Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)
    );
    assert!(hierarchy.is_empty());
    drop(short);
    assert_eq!(pool.reserved(), 0);
    let mut first = OccurrenceWork1105::new(8)
        .with_covered_scratch_limit1241(exact)
        .with_shared_preview_budget1252(Arc::clone(&pool));
    edit_tree_posting1600(&mut hierarchy, &I64(9), &key(1), false, &mut first).unwrap();
    assert_eq!(first.covered_scratch_peak1241(), exact);
    let old = hierarchy.clone();
    let bytes = |x: &TreePostings1214| {
        x.estimated_heap_bytes() + x.get(&I64(9)).unwrap().estimated_heap_bytes()
    };
    drop(first);
    assert_eq!(pool.reserved(), fund + bytes(&old));
    let mut next = OccurrenceWork1105::new(8).with_shared_preview_budget1252(Arc::clone(&pool));
    edit_tree_posting1600(&mut hierarchy, &I64(9), &key(2), false, &mut next).unwrap();
    edit_tree_posting1600(&mut hierarchy, &I64(9), &key(1), true, &mut next).unwrap();
    assert_eq!(
        old.get(&I64(9))
            .unwrap()
            .keys()
            .cloned()
            .collect::<Vec<_>>(),
        [key(1)]
    );
    assert_eq!(
        hierarchy
            .get(&I64(9))
            .unwrap()
            .keys()
            .cloned()
            .collect::<Vec<_>>(),
        [key(2)]
    );
    drop(next);
    assert_eq!(pool.reserved(), 2 * fund + bytes(&old) + bytes(&hierarchy));
    drop(old);
    assert_eq!(pool.reserved(), fund + bytes(&hierarchy));
    drop(hierarchy);
    assert_eq!(pool.reserved(), 0);
    println!(
        "CONT1600_NATIVE_TREE_POSTINGS exact_peak={exact} two_original_owners=true one_short=true last_drop=0 PASS"
    );
}
type TreeMessageMap1605 = kernel_persistent::AllocatedOrdMap1257<
    TreeKey1214,
    Arc<ObservedDebtMass1312>,
    ReplayBackingAllocation1257,
>;
fn tree_message_get1605<'a>(
    map: &'a TreeMessageMap1605,
    key: &TreeKey1214,
    work: &mut OccurrenceWork1105,
) -> Result<Option<&'a Arc<ObservedDebtMass1312>>, RelQueryError> {
    Ok(lookup_global_class1594(map, key.cells1594(), work)?.map(|(_, mass)| mass))
}
fn tree_message_edit1605(
    map: &mut TreeMessageMap1605,
    key: TreeKey1214,
    value: ExactNatural,
    work: &mut OccurrenceWork1105,
) -> Result<(), RelQueryError> {
    let allocator = work.replay_backing_allocator1257()?;
    let header = rank_arc_layout1240::<ObservedDebtMass1312>()?;
    let replacement = if value.is_zero() {
        release_natural1248(value, work)?;
        None
    } else {
        let charge = hot_add1245(header, rank_layout1240::<u64>(value.limb_capacity())?)?;
        work.reserve_message1244(header)?;
        Some(Arc::new(ObservedDebtMass1312 {
            value,
            _charge: allocator.charge_header(charge),
        }))
    };
    let prior = map.allocator1257().clone();
    let probe =
        CanonicalProbe1298::for_cells1364(key.cells1594(), map.lookup_comparison_bound1276())?;
    map.set_allocator1257(allocator.clone());
    let result = edit_output_key1339(map, key, replacement, work, probe, compare_global_class1594);
    if result.is_err() {
        map.set_allocator1257(prior);
    }
    if let Some(old) = result? {
        if cfmd_allocator::AllocationObserver1257::same_owner(
            old._charge.observer1311(),
            &allocator.0,
        ) && Arc::strong_count(&old) == 1
            && Arc::weak_count(&old) == 0
        {
            let bytes = hot_add1245(header, rank_layout1240::<u64>(old.value.limb_capacity())?)?;
            drop(old);
            work.release_message1244(bytes);
        }
    }
    Ok(())
}
#[cfg(test)]
#[test]
fn cont1605_tree_separator_message_predecessor_owns_pages_and_wide_mass() {
    use kernel_semantics::CanonicalEqKey::I64;
    let pool = Arc::new(CoveredPreviewBudget1252::new(1 << 20));
    let fund = OccurrenceWork1105::replay_backing_fund_layout1259();
    let new_work =
        || OccurrenceWork1105::new(1024).with_shared_preview_budget1252(Arc::clone(&pool));
    let mut map = TreeMessageMap1605::default();
    let mut old_work = new_work();
    let big = ExactNatural::from_u128((1u128 << 99) + 1);
    let initial = debt_combine1246(Some(&big), None, false, &mut old_work).unwrap();
    tree_message_edit1605(&mut map, I64(7), initial, &mut old_work).unwrap();
    let before = map.clone();
    let header = rank_arc_layout1240::<ObservedDebtMass1312>().unwrap();
    let expected = |root: &TreeMessageMap1605| {
        let old = root.get(&I64(7)).unwrap();
        root.estimated_heap_bytes()
            + header
            + old.value.limb_capacity() * std::mem::size_of::<u64>()
    };
    drop(old_work);
    assert_eq!(pool.reserved(), fund + expected(&before));
    let mut next = new_work();
    let deletion = debt_combine1246(Some(&big), Some(&big), true, &mut next).unwrap();
    tree_message_edit1605(&mut map, I64(7), deletion, &mut next).unwrap();
    assert!(map.is_empty());
    assert_eq!(before.get(&I64(7)).unwrap().value, big);
    drop(map);
    drop(next);
    assert_eq!(pool.reserved(), fund + expected(&before));
    drop(before);
    assert_eq!(pool.reserved(), 0);
    println!("CONT1605_TREE_SEPARATOR wide_mass=true retained_pages=true last_drop=0 PASS");
}
#[derive(Debug, Clone)]
struct TreeRoleState1214 {
    classes: GlobalClassMap1590<CanonicalRowKey>,
    postings: Vec<TreePostings1214, cfmd_allocator::NativeAllocation>,
    message: TreeMessageMap1605,
}
impl Default for TreeRoleState1214 {
    fn default() -> Self {
        Self {
            classes: Default::default(),
            postings: Vec::new_in(cfmd_allocator::NativeAllocation),
            message: Default::default(),
        }
    }
}
#[derive(Debug)]
struct TreeJoinState1214 {
    roles: Vec<TreeRoleState1214, cfmd_allocator::NativeAllocation>,
    count: kernel_aggregate::ExactCount,
    sum: kernel_aggregate::ExactF64Sum,
    backing1603: ReplayHeaderCharge1257,
}
impl TreeJoinState1214 {
    fn owner_layout1603(&self) -> Result<usize, RelQueryError> {
        let limbs = hot_add1245(self.count.limb_capacity1248(), self.sum.limb_capacity1248())?;
        let root = hot_add1245(
            rank_arc_layout1240::<Self>()?,
            rank_layout1240::<u64>(limbs)?,
        )?;
        self.roles.iter().try_fold(
            hot_add1245(
                root,
                rank_layout1240::<TreeRoleState1214>(self.roles.capacity())?,
            )?,
            |total, role| {
                hot_add1245(
                    total,
                    rank_layout1240::<TreePostings1214>(role.postings.capacity())?,
                )
            },
        )
    }
}
fn tree_term1214(
    states: &[TreeRoleState1214],
    index: usize,
    role: &TreeJoinRole1214,
    key: &CanonicalRowKey,
    work: &mut OccurrenceWork1105,
) -> Result<(kernel_exact::ExactNatural, kernel_aggregate::ExactF64Sum), RelQueryError> {
    use kernel_exact::ExactNatural;
    work.charge(1)?;
    let Some((_, class)) = lookup_global_class1594(&states[index].classes, key.as_slice(), work)?
    else {
        return Ok((ExactNatural::zero(), Default::default()));
    };
    let mut factor = ExactNatural::one();
    for &(child, slot) in &role.children {
        work.charge(1)?;
        let Some(m) = tree_message_get1605(&states[child].message, &key[slot], work)? else {
            return Ok((ExactNatural::zero(), Default::default()));
        };
        factor.multiply_assign(m);
    }
    if role.measure.is_some() {
        if class.nonfinite != 0 {
            return Err(kernel_aggregate::AggregateError::NonFiniteInput.into());
        }
        let mut sum = class.sum.clone();
        sum.multiply_exact(&factor);
        Ok((ExactNatural::zero(), sum))
    } else {
        factor.multiply_u64_assign(u64::try_from(class.count).map_err(|_| invalid())?);
        Ok((factor, Default::default()))
    }
}
#[cfg(test)]
#[test]
fn cont1598_tree_class_key_aliases_direct_native_payload_without_wrapper() {
    use kernel_semantics::CanonicalEqKey::{I64, TextExact};
    let native = CanonicalRowKey::from(vec![
        I64(1),
        TextExact(kernel_model::PayloadText::from("π".repeat(8192))),
    ]);
    assert_eq!(
        std::mem::size_of::<CanonicalRowKey>(),
        std::mem::size_of::<Arc<CanonicalRowKey>>()
    );
    let owner = native.as_slice().as_ptr();
    let mut role = TreeRoleState1214::default();
    let mut work = OccurrenceWork1105::new(8);
    hot_global_class1248(
        &mut role.classes,
        native.clone(),
        &Vec::new(),
        None,
        true,
        &mut work,
    )
    .unwrap();
    let mut postings = TreePostings1214::default();
    edit_tree_posting1600(&mut postings, &I64(1), &native, false, &mut work).unwrap();
    drop(native);
    let [(_, value)] = postings.iter().collect::<Vec<_>>().try_into().unwrap();
    let k = value.keys().next().unwrap();
    assert_eq!(k.as_slice().as_ptr(), owner);
    assert_eq!(
        role.classes.iter().next().unwrap().0.as_slice().as_ptr(),
        owner
    );
    assert_eq!(role.classes.get(k).unwrap().count, 1);
    println!(
        "CONT1598_DIRECT_TREE_CLASS one_atom_owner=true same_index_width=true no_outer_arc=true PASS"
    );
}
fn tree_join_layout1248(spec: &TreeJoinSpec1214) -> Result<usize, RelQueryError> {
    spec.roles.iter().try_fold(
        rank_layout1240::<TreeRoleState1214>(spec.roles.len())?,
        |n, r| hot_add1245(n, rank_layout1240::<TreePostings1214>(r.keys.len())?),
    )
}
fn tree_join_owner1248<'a>(
    owner: &'a mut Option<Arc<TreeJoinState1214>>,
    spec: &TreeJoinSpec1214,
    work: &mut OccurrenceWork1105,
) -> Result<&'a mut TreeJoinState1214, RelQueryError> {
    let allocator = work.replay_backing_allocator1257()?;
    let needs_owner = match owner {
        None => true,
        Some(old) => {
            if old.roles.len() != spec.roles.len()
                || old
                    .roles
                    .iter()
                    .zip(&spec.roles)
                    .any(|(a, b)| a.postings.len() != b.keys.len())
            {
                return Err(invalid());
            }
            !cfmd_allocator::AllocationObserver1257::same_owner(
                old.backing1603.observer1311(),
                &allocator.0,
            ) || Arc::get_mut(old).is_none()
        }
    };
    if needs_owner {
        let limbs = owner
            .as_ref()
            .map(|o| aggregate_clone_layout1248(&o.count, &o.sum))
            .transpose()?
            .unwrap_or(0);
        work.reserve_message1244(hot_add1245(
            hot_add1245(
                rank_arc_layout1240::<TreeJoinState1214>()?,
                tree_join_layout1248(spec)?,
            )?,
            limbs,
        )?)?;
        let mut roles = Vec::new_in(cfmd_allocator::NativeAllocation);
        roles
            .try_reserve_exact(spec.roles.len())
            .map_err(|_| RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
        let (count, sum) = if let Some(old) = owner.as_ref() {
            roles.extend(old.roles.iter().cloned());
            (old.count.clone(), old.sum.clone())
        } else {
            for role in &spec.roles {
                let mut native = TreeRoleState1214::default();
                native
                    .postings
                    .try_reserve_exact(role.keys.len())
                    .map_err(|_| RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
                native
                    .postings
                    .resize_with(role.keys.len(), TreePostings1214::default);
                roles.push(native);
            }
            (Default::default(), Default::default())
        };
        let mut formed = TreeJoinState1214 {
            roles,
            count,
            sum,
            backing1603: Default::default(),
        };
        formed.backing1603 = allocator.charge_header(formed.owner_layout1603()?);
        *owner = Some(Arc::new(formed));
    }
    Ok(
        Arc::get_mut(owner.as_mut().expect("classified Tree Global owner"))
            .expect("private observed Tree Global state"),
    )
}
#[cfg(test)]
#[test]
fn cont1603_tree_global_root_owns_native_role_layout_and_limbs() {
    let pool = Arc::new(CoveredPreviewBudget1252::new(1 << 20));
    let fund = OccurrenceWork1105::replay_backing_fund_layout1259();
    let role = |node, columns| TreeJoinRole1214 {
        node,
        keys: (0..columns).map(|i| (i, SemanticId::new(1))).collect(),
        children: vec![],
        measure: None,
        leaf: node,
        groups: vec![],
        predicates: vec![],
        constraints: vec![],
    };
    let spec = TreeJoinSpec1214 {
        roles: vec![role(0, 1), role(1, 2), role(2, 1)],
        sum: false,
        shape: TreeOrderShape1216::Leaf(0),
        crossings: 0,
        output_width: 0,
    };
    let new_work =
        || OccurrenceWork1105::new(1024).with_shared_preview_budget1252(Arc::clone(&pool));
    let mut slot = None;
    let mut first = new_work();
    let owner = tree_join_owner1248(&mut slot, &spec, &mut first).unwrap();
    let huge = ExactNatural::from_u128(1u128 << 99);
    hot_count_change1248(&mut owner.count, &ExactNatural::zero(), &huge, &mut first).unwrap();
    let bytes = owner.owner_layout1603().unwrap();
    owner.backing1603.reconcile_owned_layout1335(bytes);
    let old = Arc::clone(slot.as_ref().unwrap());
    assert_eq!(
        old.count,
        kernel_aggregate::ExactCount::from_u128(1u128 << 99)
    );
    let expected = |x: &TreeJoinState1214| {
        use std::{alloc::Layout, sync::atomic::AtomicUsize};
        assert_eq!(x.roles.capacity(), 3);
        assert!(
            x.roles
                .iter()
                .zip([1, 2, 1])
                .all(|(r, n)| r.postings.capacity() == n)
        );
        Layout::new::<[AtomicUsize; 2]>()
            .extend(Layout::new::<TreeJoinState1214>())
            .unwrap()
            .0
            .pad_to_align()
            .size()
            + Layout::array::<TreeRoleState1214>(3).unwrap().size()
            + Layout::array::<TreePostings1214>(4).unwrap().size()
            + Layout::array::<u64>(x.count.limb_capacity1248() + x.sum.limb_capacity1248())
                .unwrap()
                .size()
    };
    drop(first);
    assert_eq!(pool.reserved(), fund + expected(&old));
    let mut change = new_work();
    let owner = tree_join_owner1248(&mut slot, &spec, &mut change).unwrap();
    hot_count_change1248(
        &mut owner.count,
        &huge,
        &ExactNatural::from_u128(2),
        &mut change,
    )
    .unwrap();
    let bytes = owner.owner_layout1603().unwrap();
    owner.backing1603.reconcile_owned_layout1335(bytes);
    let current = slot.take().unwrap();
    assert_eq!(current.count.finish_u64().unwrap(), 2);
    drop(change);
    assert_eq!(
        pool.reserved(),
        2 * fund + expected(&old) + expected(&current)
    );
    drop(old);
    assert_eq!(pool.reserved(), fund + expected(&current));
    drop(current);
    assert_eq!(pool.reserved(), 0);
    println!(
        "CONT1603_TREE_GLOBAL_ROOT native_roles=3 posting_slots=4 exact_mass=true last_drop=0 PASS"
    );
}
fn tree_join1214(
    state: &mut TreeJoinState1214,
    node: NodeId,
    spec: &TreeJoinSpec1214,
    deltas: &NodeDeltas1233,
    ctx: &SemanticContext,
    reg: &SemanticRegistry,
    work: &mut OccurrenceWork1105,
) -> Result<Desired, RelQueryError> {
    let _phase = cfmd_allocator::AllocationPhase::start("query1214_tree_join");
    let result = work.with_message1244(
        hot_add1245(
            tree_join_layout1248(spec)?,
            rank_layout1240::<PersistentOrdMap<TreeKey1214, ()>>(spec.roles.len())?,
        )?,
        |work| {
            let old = state.roles.clone();
            let mut changed =
                Vec::<PersistentOrdMap<TreeKey1214, ()>>::with_capacity(spec.roles.len());
            let term = aggregate_term_layout1248(spec.roles.len(), spec.sum)?;
            for (index, role) in spec.roles.iter().enumerate() {
                let root = index + 1 == spec.roles.len();
                let mut touched = PersistentOrdMap::<CanonicalRowKey, ()>::default();
                let local = &mut state.roles[index];
                for after in [false, true] {
                    for edit in deltas.get(&role.node).ok_or_else(invalid)?.iter() {
                        let Some(entry) = (if after { &edit.after } else { &edit.before }) else {
                            continue;
                        };
                        if !role.accepts1218(&entry.row, ctx, reg, work)? {
                            continue;
                        }
                        work.charge(role.keys.len().saturating_add(1))?;
                        let checkpoint = work.key_backing_reserved1243;
                        let width = role.keys.len();
                        let candidate = canonical_tuple1301(work, width, |work, owner| {
                            decode_tuple1301(
                                width,
                                owner,
                                role.keys.iter().map(|&(col, eq)| {
                                    work.eq_key1242(
                                        ctx,
                                        reg,
                                        eq,
                                        entry.row.get(col).ok_or_else(invalid)?,
                                    )
                                }),
                            )
                        })?;
                        let existing =
                            lookup_global_class1594(&local.classes, candidate.as_slice(), work)?
                                .map(|(k, _)| k);
                        let existing = if existing.is_some() {
                            existing
                        } else {
                            lookup_global_class1594(&touched, candidate.as_slice(), work)?
                                .map(|(k, _)| k)
                        };
                        let key = if let Some(existing) = existing {
                            let existing = existing.clone();
                            drop(candidate);
                            work.key_backing_reserved1243 = checkpoint;
                            existing
                        } else {
                            candidate
                        };
                        let (present, nonempty) = hot_global_class1248(
                            &mut local.classes,
                            key.clone(),
                            &entry.row,
                            role.measure,
                            after,
                            work,
                        )?;
                        if present != nonempty {
                            for (slot, postings) in local.postings.iter_mut().enumerate() {
                                if !role.children.iter().any(|&(_, s)| s == slot) {
                                    continue;
                                }
                                edit_tree_posting1600(postings, &key[slot], &key, present, work)?;
                            }
                        }
                        hot_mark1245(&mut touched, key, work)?;
                    }
                }
                for &(child, slot) in &role.children {
                    for k in changed[child].keys() {
                        work.charge(2)?;
                        let before = lookup_tree_posting1600(&old[index].postings[slot], k, work)?;
                        let after =
                            lookup_tree_posting1600(&state.roles[index].postings[slot], k, work)?;
                        for bucket in [
                            before,
                            after.filter(|a| before.is_none_or(|b| !b.shares_root_with(a))),
                        ]
                        .into_iter()
                        .flatten()
                        {
                            for (key, _) in bucket.iter() {
                                work.charge(1)?;
                                hot_mark1245(&mut touched, key.clone(), work)?;
                            }
                        }
                    }
                }
                let mut modified = PersistentOrdMap::default();
                for key in touched.keys() {
                    work.with_message1244(term, |work| {
                        let (before, before_sum) = tree_term1214(&old, index, role, key, work)?;
                        let (after, after_sum) =
                            tree_term1214(&state.roles, index, role, key, work)?;
                        if root {
                            if spec.sum {
                                hot_sum1245(&mut state.sum, &before_sum, false, work)?;
                                hot_sum1245(&mut state.sum, &after_sum, true, work)?;
                            } else {
                                hot_count_change1248(&mut state.count, &before, &after, work)?;
                            }
                        } else if before != after {
                            work.charge(1)?;
                            let k = &key[0];
                            let table = &mut state.roles[index].message;
                            let prior =
                                tree_message_get1605(table, k, work)?.map(|mass| &mass.value);
                            let capacity = hot_add1245(
                                prior
                                    .map_or(0, |n| n.bit_len().div_ceil(64))
                                    .max(after.bit_len().div_ceil(64)),
                                1,
                            )?;
                            work.reserve_message1244(rank_layout1240::<u64>(capacity)?)?;
                            let mut total = ExactNatural::try_with_limb_capacity(capacity)
                                .map_err(|_| RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
                            if let Some(prior) = prior {
                                if !total.checked_add_assign_reserved1240(prior) {
                                    return Err(invalid());
                                }
                            }
                            if !total.checked_sub_assign(&before)
                                || !total.checked_add_assign_reserved1240(&after)
                            {
                                return Err(invalid());
                            }
                            tree_message_edit1605(table, k.clone(), total, work)?;
                            hot_mark1245(&mut modified, k.clone(), work)?;
                        }
                        Ok(())
                    })?;
                }
                release_private1247(touched, work);
                work.charge(modified.len())?;
                let mut frontier = PersistentOrdMap::default();
                for k in modified.keys() {
                    if tree_message_get1605(&old[index].message, k, work)?
                        != tree_message_get1605(&state.roles[index].message, k, work)?
                    {
                        hot_mark1245(&mut frontier, k.clone(), work)?;
                    }
                }
                release_private1247(modified, work);
                changed.push(frontier);
            }
            for frontier in changed {
                release_private1247(frontier, work);
            }
            let value = if spec.sum {
                Value::F64Bits(state.sum.finish().to_bits())
            } else {
                Value::I64(state.count.finish_i64()?)
            };
            let identity = own_identity1291(
                work,
                Derivation1105::Class(node, CanonicalRowKey::default()),
            )?;
            let mut wanted = Desired::new();
            wanted.insert(
                identity.clone(),
                Some(Entry {
                    identity,
                    order: own_order1295(work, OccurrenceOrder1105::Global)?,
                    row: scalar_row1260(work, value)?,
                }),
                work,
            )?;
            Ok(wanted)
        },
    );
    let bytes = state.owner_layout1603()?;
    state.backing1603.reconcile_owned_layout1335(bytes);
    result
}

include!("tree_group1216.rs");

/// Join factors are partitioned by (join equality key, projected group key).
/// A class pair contributes the product of its masses and one earliest-pair
/// witness. Distinct join keys may contribute to the same output group.
#[derive(Debug, Clone, PartialEq, Eq)]
struct GroupJoinSpec1111 {
    left_key: KeySpec,
    right_key: KeySpec,
    left_columns: Vec<usize>,
    right_columns: Vec<usize>,
    // The original order of projected columns, including repetitions.
    output: Vec<(bool, usize)>,
    measure: Option<(bool, usize)>,
}
impl GroupJoinSpec1111 {
    fn new(
        cols: &[usize],
        eqs: &[SemanticId],
        left_width: usize,
        measure: Option<usize>,
    ) -> Result<Self, RelQueryError> {
        if cols.len() != eqs.len() {
            return Err(invalid());
        }
        let mut left_columns = Vec::new();
        let mut right_columns = Vec::new();
        let mut left_eq = Vec::new();
        let mut right_eq = Vec::new();
        let mut output = Vec::new();
        for (&col, &eq) in cols.iter().zip(eqs) {
            if col < left_width {
                output.push((true, left_columns.len()));
                left_columns.push(col);
                left_eq.push(eq);
            } else {
                output.push((false, right_columns.len()));
                right_columns.push(col - left_width);
                right_eq.push(eq);
            }
        }
        Ok(Self {
            left_key: KeySpec::Group(left_columns.clone(), left_eq),
            right_key: KeySpec::Group(right_columns.clone(), right_eq),
            left_columns,
            right_columns,
            output,
            measure: measure.map(|col| {
                if col < left_width {
                    (true, col)
                } else {
                    (false, col - left_width)
                }
            }),
        })
    }
    fn combine_key(
        &self,
        left: &CanonicalRowKey,
        right: &CanonicalRowKey,
        work: &mut OccurrenceWork1105,
    ) -> Result<CanonicalRowKey, RelQueryError> {
        canonical_tuple_atoms1309(
            work,
            self.output.len(),
            self.output.iter().map(|&(l, i)| {
                (if l { left.get(i) } else { right.get(i) })
                    .cloned()
                    .ok_or_else(invalid)
            }),
        )
    }
    fn representative(
        &self,
        left: &Row,
        right: &Row,
        work: &mut OccurrenceWork1105,
    ) -> Result<OrderedOccurrenceRow1260, RelQueryError> {
        owned_row1260(work, self.output.len(), |values| {
            for &(l, i) in &self.output {
                let value = if l {
                    left.get(self.left_columns[i])
                } else {
                    right.get(self.right_columns[i])
                }
                .ok_or_else(invalid)?;
                values.push(value.clone());
            }
            Ok(())
        })
    }
    fn mass_bound(&self, l: usize, r: usize) -> usize {
        if self.output.is_empty() {
            1
        } else if self.left_columns.is_empty() {
            r
        } else if self.right_columns.is_empty() {
            l
        } else {
            l.saturating_mul(r)
        }
    }
    fn visits_bound(&self, l: usize, r: usize, dl: usize, dr: usize) -> usize {
        // For an empty projected side there is exactly one subgroup per join
        // key, and changing that side visits disjoint opposite fibers.
        if self.output.is_empty() {
            return dl.saturating_add(dr).saturating_mul(4);
        }
        let left = if dl == 0 {
            0
        } else if self.left_columns.is_empty() {
            r.saturating_mul(2)
        } else if self.right_columns.is_empty() {
            dl.saturating_mul(4)
        } else {
            dl.saturating_mul(r).saturating_mul(4)
        };
        let right = if dr == 0 {
            0
        } else if self.right_columns.is_empty() {
            l.saturating_mul(2)
        } else if self.left_columns.is_empty() {
            dr.saturating_mul(4)
        } else {
            dr.saturating_mul(l).saturating_mul(4)
        };
        left.saturating_add(right)
    }
}
#[derive(Debug, Default)]
struct JoinGroup1212 {
    members: Members,
    sum: kernel_aggregate::ExactF64Sum,
    nonfinite: usize,
    // Independent COW allocations are attached to the mutating fund.
    measure_charge1335: ReplayHeaderCharge1257,
}
fn edit_group_member1615(
    class: &mut JoinGroup1212,
    entry: &Entry,
    after: bool,
    work: &mut OccurrenceWork1105,
) -> Result<(), RelQueryError> {
    let previous = class.members.allocator1257().clone();
    class
        .members
        .set_allocator1257(work.replay_backing_allocator1257()?);
    let change = edit_replay_output_order1337(
        &mut class.members,
        entry.order.clone(),
        after.then(|| entry.clone()),
        work,
    );
    if change.is_err() {
        class.members.set_allocator1257(previous);
    }
    let old = change?;
    if class.members.is_empty() {
        class.members.set_allocator1257(Default::default());
    }
    if (after && old.is_some()) || (!after && old.as_ref() != Some(entry)) {
        return Err(invalid());
    }
    Ok(())
}
impl Clone for JoinGroup1212 {
    fn clone(&self) -> Self {
        Self {
            members: self.members.clone(),
            sum: self.sum.clone(),
            nonfinite: self.nonfinite,
            measure_charge1335: Default::default(),
        }
    }
}
type RetainedGroupedMap1616<V> =
    kernel_persistent::AllocatedOrdMap1257<CanonicalRowKey, V, ReplayBackingAllocation1257>;
type GroupBuckets1111 = RetainedGroupedMap1616<Arc<JoinGroup1212>>;
fn grouped_lookup1616<'a, V: Clone>(
    map: &'a RetainedGroupedMap1616<V>,
    key: &CanonicalRowKey,
    work: &mut OccurrenceWork1105,
) -> Result<Option<&'a V>, RelQueryError> {
    Ok(work
        .lookup_canonical_key1276(map, key)?
        .map(|(_, value)| value))
}
fn grouped_edit1616<V: Clone>(
    map: &mut RetainedGroupedMap1616<V>,
    key: CanonicalRowKey,
    value: Option<V>,
    work: &mut OccurrenceWork1105,
) -> Result<Option<V>, RelQueryError> {
    let probe = CanonicalProbe1298::new(&key, map.lookup_comparison_bound1276())?;
    let prior = map.allocator1257().clone();
    map.set_allocator1257(work.replay_backing_allocator1257()?);
    let result = edit_output_key1339(map, key, value, work, probe, CanonicalProbe1298::compare);
    if result.is_err() {
        map.set_allocator1257(prior);
    } else if map.is_empty() {
        map.set_allocator1257(Default::default());
    }
    result
}
fn grouped_mut1616<'a, V: Clone>(
    map: &'a mut RetainedGroupedMap1616<V>,
    key: &CanonicalRowKey,
    work: &mut OccurrenceWork1105,
) -> Result<&'a mut V, RelQueryError> {
    let allocator = work.replay_backing_allocator1257()?;
    map.set_allocator1257(allocator.clone());
    let mut probe = CanonicalProbe1298::new(key, map.lookup_comparison_bound1276())?;
    let before = allocator.0.live1257();
    let mut copied = 0;
    let result = map.try_get_mut_admitted1298(
        key,
        |a, b| probe.compare(a, b),
        |bytes| {
            copied = bytes.ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
            work.reserve_message1244(copied)
        },
    );
    work.settle_canonical_probe1298(probe)?;
    let result = result?.ok_or_else(invalid)?;
    if allocator.0.is_funded1264() {
        let refund = hot_add1245(copied, before)?
            .checked_sub(allocator.0.live1257())
            .ok_or_else(invalid)?;
        work.release_message1244(refund);
    }
    Ok(result)
}
fn retire_group_class1616(
    class: Arc<JoinGroup1212>,
    work: &mut OccurrenceWork1105,
) -> Result<(), RelQueryError> {
    let allocator = work.replay_backing_allocator1257()?;
    if cfmd_allocator::AllocationObserver1257::same_owner(
        class.measure_charge1335.observer1311(),
        &allocator.0,
    ) && Arc::strong_count(&class) == 1
        && Arc::weak_count(&class) == 0
    {
        let bytes = hot_add1245(
            rank_arc_layout1240::<JoinGroup1212>()?,
            rank_layout1240::<u64>(class.sum.limb_capacity1248())?,
        )?;
        drop(class);
        work.release_message1244(bytes);
    }
    Ok(())
}
#[derive(Debug, Clone, Default)]
struct JoinGroups1111(RetainedGroupedMap1616<GroupBuckets1111>);
impl JoinGroups1111 {
    fn get<'a>(
        &'a self,
        join_key: &CanonicalRowKey,
        group_key: &CanonicalRowKey,
        work: &mut OccurrenceWork1105,
    ) -> Result<Option<&'a JoinGroup1212>, RelQueryError> {
        let Some(groups) = grouped_lookup1616(&self.0, join_key, work)? else {
            return Ok(None);
        };
        Ok(grouped_lookup1616(groups, group_key, work)?.map(Arc::as_ref))
    }
    fn apply(
        &mut self,
        delta: &Delta,
        join_spec: &KeySpec,
        group_spec: &KeySpec,
        measure: Option<usize>,
        ctx: &SemanticContext,
        reg: &SemanticRegistry,
        work: &mut OccurrenceWork1105,
    ) -> Result<PersistentOrdMap<(CanonicalRowKey, CanonicalRowKey), ()>, RelQueryError> {
        let mut touched = PersistentOrdMap::default();
        for after in [false, true] {
            for edit in delta {
                let Some(e) = (if after { &edit.after } else { &edit.before }) else {
                    continue;
                };
                work.charge(1)?;
                let checkpoint = work.key_backing_reserved1243;
                let candidate = join_spec.key(&e.row, ctx, reg, work)?;
                let join_key = if let Some((existing, _)) =
                    work.lookup_canonical_key1276(&self.0, &candidate)?
                {
                    let existing = existing.clone();
                    drop(candidate);
                    work.key_backing_reserved1243 = checkpoint;
                    existing
                } else {
                    candidate
                };
                let checkpoint = work.key_backing_reserved1243;
                let candidate = group_spec.key(&e.row, ctx, reg, work)?;
                let groups = grouped_lookup1616(&self.0, &join_key, work)?;
                let existing = if let Some(groups) = groups {
                    work.lookup_canonical_key1276(groups, &candidate)?
                } else {
                    None
                };
                let group_key = if let Some((existing, _)) = existing {
                    let existing = existing.clone();
                    drop(candidate);
                    work.key_backing_reserved1243 = checkpoint;
                    existing
                } else {
                    candidate
                };
                if after {
                    if grouped_lookup1616(&self.0, &join_key, work)?.is_none() {
                        grouped_edit1616(
                            &mut self.0,
                            join_key.clone(),
                            Some(GroupBuckets1111::default()),
                            work,
                        )?;
                    }
                    let groups = grouped_mut1616(&mut self.0, &join_key, work)?;
                    if grouped_lookup1616(groups, &group_key, work)?.is_none() {
                        work.reserve_message1244(rank_arc_layout1240::<JoinGroup1212>()?)?;
                        grouped_edit1616(
                            groups,
                            group_key.clone(),
                            Some(share(JoinGroup1212::default())),
                            work,
                        )?;
                    }
                    let bucket =
                        hot_class_mut1245(grouped_mut1616(groups, &group_key, work)?, work)?;
                    edit_group_member1615(bucket, e, true, work)?;
                    hot_edit_measure1245(bucket, &e.row, measure, true, work)?;
                } else {
                    let groups = grouped_mut1616(&mut self.0, &join_key, work)?;
                    let bucket =
                        hot_class_mut1245(grouped_mut1616(groups, &group_key, work)?, work)?;
                    edit_group_member1615(bucket, e, false, work)?;
                    hot_edit_measure1245(bucket, &e.row, measure, false, work)?;
                    if bucket.members.is_empty() {
                        debug_assert_eq!(bucket.nonfinite, 0);
                        debug_assert_eq!(bucket.sum, kernel_aggregate::ExactF64Sum::default());
                        retire_group_class1616(
                            grouped_edit1616(groups, group_key.clone(), None, work)?
                                .ok_or_else(invalid)?,
                            work,
                        )?;
                    }
                    if groups.is_empty() {
                        grouped_edit1616(&mut self.0, join_key.clone(), None, work)?;
                    }
                }
                hot_mark1245(&mut touched, (join_key, group_key), work)?;
            }
        }
        Ok(touched)
    }
}
type GroupRepresentatives1617 = kernel_persistent::AllocatedOrdMap1257<
    Order,
    OrderedOccurrenceRow1260,
    ReplayBackingAllocation1257,
>;
#[derive(Debug, Default)]
struct GroupMeasure1111 {
    count: kernel_aggregate::ExactCount,
    sum: kernel_aggregate::ExactF64Sum,
    representatives: GroupRepresentatives1617,
    charge1617: ReplayHeaderCharge1257,
}
impl GroupMeasure1111 {
    fn layout1617(&self) -> Result<usize, RelQueryError> {
        let limbs = hot_add1245(self.count.limb_capacity1248(), self.sum.limb_capacity1248())?;
        hot_add1245(
            rank_arc_layout1240::<Self>()?,
            rank_layout1240::<u64>(limbs)?,
        )
    }
    fn reconcile1617(&mut self) -> Result<(), RelQueryError> {
        let bytes = self.layout1617()?;
        self.charge1617.reconcile_owned_layout1335(bytes);
        Ok(())
    }
}
#[derive(Debug, Default)]
struct GroupJoinState1111 {
    left: JoinGroups1111,
    right: JoinGroups1111,
    groups: RetainedGroupedMap1616<Arc<GroupMeasure1111>>,
    initialized: bool,
    charge1617: ReplayHeaderCharge1257,
}
fn group_join_owner1249<'a>(
    owner: &'a mut Option<Arc<GroupJoinState1111>>,
    work: &mut OccurrenceWork1105,
) -> Result<&'a mut GroupJoinState1111, RelQueryError> {
    let allocator = work.replay_backing_allocator1257()?;
    let header = rank_arc_layout1240::<GroupJoinState1111>()?;
    let needs = owner.as_mut().is_none_or(|old| {
        !cfmd_allocator::AllocationObserver1257::same_owner(
            old.charge1617.observer1311(),
            &allocator.0,
        ) || Arc::get_mut(old).is_none()
    });
    if needs {
        work.reserve_message1244(header)?;
        let formed = if let Some(old) = owner.as_ref() {
            GroupJoinState1111 {
                left: old.left.clone(),
                right: old.right.clone(),
                groups: old.groups.clone(),
                initialized: old.initialized,
                charge1617: allocator.charge_header(header),
            }
        } else {
            GroupJoinState1111 {
                charge1617: allocator.charge_header(header),
                ..Default::default()
            }
        };
        *owner = Some(Arc::new(formed));
    }
    Ok(
        Arc::get_mut(owner.as_mut().expect("classified GroupJoin root"))
            .expect("private observed GroupJoin root"),
    )
}
fn group_measure_mut1249<'a>(
    owner: &'a mut Arc<GroupMeasure1111>,
    work: &mut OccurrenceWork1105,
) -> Result<&'a mut GroupMeasure1111, RelQueryError> {
    let allocator = work.replay_backing_allocator1257()?;
    let old_observed = owner.charge1617.observer1311().is_funded1264();
    if Arc::get_mut(owner).is_none()
        || (old_observed
            && !cfmd_allocator::AllocationObserver1257::same_owner(
                owner.charge1617.observer1311(),
                &allocator.0,
            ))
    {
        work.reserve_message1244(hot_add1245(
            rank_arc_layout1240::<GroupMeasure1111>()?,
            aggregate_clone_layout1248(&owner.count, &owner.sum)?,
        )?)?;
        *owner = Arc::new(GroupMeasure1111 {
            count: owner.count.clone(),
            sum: owner.sum.clone(),
            representatives: owner.representatives.clone(),
            charge1617: Default::default(),
        });
    }
    let value = Arc::get_mut(owner).expect("private observed grouped coefficient");
    let bytes = value.layout1617()?;
    reconcile_coefficient_charge1335(&mut value.charge1617, &allocator, bytes);
    Ok(value)
}
fn edit_group_representative1617(
    map: &mut GroupRepresentatives1617,
    key: Order,
    value: Option<OrderedOccurrenceRow1260>,
    work: &mut OccurrenceWork1105,
) -> Result<Option<OrderedOccurrenceRow1260>, RelQueryError> {
    let probe = CanonicalProbe1298::for_order1336(&key, map.lookup_comparison_bound1276())?;
    let prior = map.allocator1257().clone();
    map.set_allocator1257(work.replay_backing_allocator1257()?);
    let result = edit_output_key1339(
        map,
        key,
        value,
        work,
        probe,
        CanonicalProbe1298::compare_order1336,
    );
    if result.is_err() {
        map.set_allocator1257(prior);
    } else if map.is_empty() {
        map.set_allocator1257(Default::default());
    }
    result
}
fn retire_group_measure1617(
    old: Arc<GroupMeasure1111>,
    work: &mut OccurrenceWork1105,
) -> Result<(), RelQueryError> {
    let allocator = work.replay_backing_allocator1257()?;
    if cfmd_allocator::AllocationObserver1257::same_owner(
        old.charge1617.observer1311(),
        &allocator.0,
    ) && Arc::strong_count(&old) == 1
        && Arc::weak_count(&old) == 0
    {
        let bytes = old.layout1617()?;
        drop(old);
        work.release_message1244(bytes);
    }
    Ok(())
}
fn group_join1111(
    state: &mut GroupJoinState1111,
    node: NodeId,
    dl: &Delta,
    dr: &Delta,
    lk: &KeySpec,
    rk: &KeySpec,
    spec: &GroupJoinSpec1111,
    ctx: &SemanticContext,
    reg: &SemanticRegistry,
    work: &mut OccurrenceWork1105,
) -> Result<Desired, RelQueryError> {
    let _phase = cfmd_allocator::AllocationPhase::start("query1111_group_join_fibers");
    let old_left = state.left.clone();
    let old_right = state.right.clone();
    let changed_left = state.left.apply(
        dl,
        lk,
        &spec.left_key,
        spec.measure.filter(|&(left, _)| left).map(|(_, col)| col),
        ctx,
        reg,
        work,
    )?;
    let changed_right = state.right.apply(
        dr,
        rk,
        &spec.right_key,
        spec.measure.filter(|&(left, _)| !left).map(|(_, col)| col),
        ctx,
        reg,
        work,
    )?;
    let mut touched = PersistentOrdMap::default();
    for (left, changes, old, new, opp_old, opp_new, columns) in [
        (
            true,
            changed_left,
            &old_left,
            &state.left,
            &old_right,
            &state.right,
            &spec.left_columns,
        ),
        (
            false,
            changed_right,
            &old_right,
            &state.right,
            &old_left,
            &state.left,
            &spec.right_columns,
        ),
    ] {
        for ((join_key, group_key), _) in changes.iter() {
            let old_bucket = old.get(&join_key, &group_key, work)?;
            let new_bucket = new.get(&join_key, &group_key, work)?;
            // Only projected representative values, order, cardinality and
            // exact measure affect the group. Dormant nonfinite support is retained.
            let same = match (old_bucket, new_bucket) {
                (None, None) => true,
                (Some(a), Some(b))
                    if a.members.len() == b.members.len()
                        && a.sum == b.sum
                        && a.nonfinite == b.nonfinite =>
                {
                    let (ao, ae) = a.members.iter().next().ok_or_else(invalid)?;
                    let (bo, be) = b.members.iter().next().ok_or_else(invalid)?;
                    ao == bo
                        && columns
                            .iter()
                            .all(|&col| ae.row.get(col) == be.row.get(col))
                }
                _ => false,
            };
            if same {
                continue;
            }
            for groups in [
                grouped_lookup1616(&opp_old.0, join_key, work)?,
                grouped_lookup1616(&opp_new.0, join_key, work)?,
            ]
            .into_iter()
            .flatten()
            {
                work.charge(groups.len())?;
                for (key, _) in groups.iter() {
                    let (l, r) = if left {
                        (group_key.clone(), key.clone())
                    } else {
                        (key.clone(), group_key.clone())
                    };
                    hot_mark1245(&mut touched, (join_key.clone(), l, r), work)?;
                }
            }
        }
        release_private1247(changes, work);
    }
    let contribution = |left: &JoinGroups1111,
                        right: &JoinGroups1111,
                        j: &CanonicalRowKey,
                        l: &CanonicalRowKey,
                        r: &CanonicalRowKey,
                        work: &mut OccurrenceWork1105|
     -> Result<
        Option<(
            u128,
            OccurrenceOrder1105,
            OrderedOccurrenceRow1260,
            OrderedOccurrenceRow1260,
            Option<kernel_aggregate::ExactF64Sum>,
        )>,
        RelQueryError,
    > {
        let (Some(a), Some(b)) = (left.get(j, l, work)?, right.get(j, r, work)?) else {
            return Ok(None);
        };
        let (ao, ae) = a.members.iter().next().ok_or_else(invalid)?;
        let (bo, be) = b.members.iter().next().ok_or_else(invalid)?;
        let sum = if let Some((left, _)) = spec.measure {
            let (measured, other) = if left { (a, b) } else { (b, a) };
            if measured.nonfinite != 0 {
                return Err(kernel_aggregate::AggregateError::NonFiniteInput.into());
            }
            let mut sum = measured.sum.clone();
            sum.multiply_exact(&kernel_exact::ExactNatural::from_u128(
                other.members.len() as u128
            ));
            Some(sum)
        } else {
            None
        };
        Ok(Some((
            a.members.len() as u128 * b.members.len() as u128,
            OccurrenceOrder1105::Pair(ao.clone(), bo.clone()),
            ae.row.clone(),
            be.row.clone(),
            sum,
        )))
    };
    let mut changed_groups = PersistentOrdMap::<CanonicalRowKey, ()>::default();
    // Remove all old witnesses before inserting any new ones. A pair's
    // representative may move between groups in the same transition.
    for after in [false, true] {
        for ((j, l, r), _) in touched.iter() {
            work.charge(1)?;
            let temporary = aggregate_term_layout1248(2, spec.measure.is_some())?;
            work.with_message1244(temporary, |work| {
                let c = if after {
                    contribution(&state.left, &state.right, j, l, r, work)
                } else {
                    contribution(&old_left, &old_right, j, l, r, work)
                };
                let Some((count, order, lrow, rrow, sum)) = c? else {
                    return Ok(());
                };
                let checkpoint = work.key_backing_reserved1243;
                let candidate = spec.combine_key(l, r, work)?;
                let existing = work
                    .lookup_canonical_key1276(&state.groups, &candidate)?
                    .map(|(k, _)| k);
                let existing = if existing.is_some() {
                    existing
                } else {
                    work.lookup_canonical_key1276(&changed_groups, &candidate)?
                        .map(|(k, _)| k)
                };
                let key = if let Some(existing) = existing {
                    let existing = existing.clone();
                    drop(candidate);
                    work.key_backing_reserved1243 = checkpoint;
                    existing
                } else {
                    candidate
                };
                let count = ExactNatural::from_u128(count);
                if after {
                    if grouped_lookup1616(&state.groups, &key, work)?.is_none() {
                        work.reserve_message1244(rank_arc_layout1240::<GroupMeasure1111>()?)?;
                        grouped_edit1616(
                            &mut state.groups,
                            key.clone(),
                            Some(share(GroupMeasure1111::default())),
                            work,
                        )?;
                    }
                    let group = group_measure_mut1249(
                        grouped_mut1616(&mut state.groups, &key, work)?,
                        work,
                    )?;
                    hot_count_change1248(&mut group.count, &ExactNatural::default(), &count, work)?;
                    if let Some(sum) = &sum {
                        hot_sum1245(&mut group.sum, sum, true, work)?;
                    }
                    group.reconcile1617()?;
                    let order = own_order1295(work, order)?;
                    let representative = spec.representative(&lrow, &rrow, work)?;
                    if edit_group_representative1617(
                        &mut group.representatives,
                        order,
                        Some(representative),
                        work,
                    )?
                    .is_some()
                    {
                        return Err(invalid());
                    }
                } else {
                    let group = group_measure_mut1249(
                        grouped_mut1616(&mut state.groups, &key, work)?,
                        work,
                    )?;
                    hot_count_change1248(&mut group.count, &count, &ExactNatural::default(), work)?;
                    if let Some(sum) = &sum {
                        hot_sum1245(&mut group.sum, sum, false, work)?;
                    }
                    group.reconcile1617()?;
                    // The retired lookup key is a scoped temporary, not retained replay storage.
                    let representative = work.with_message1244(
                        rank_arc_layout1240::<ObservedOrder1295>()?,
                        |work| {
                            let geometry1563 = order_shape1336(&order)
                                .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
                            let order = RetainedOrder1295(Arc::new(ObservedOrder1295 {
                                value: order,
                                geometry1563,
                                _charge: ReplayBackingAllocation1257::default().charge_header(0),
                            }));
                            edit_group_representative1617(
                                &mut group.representatives,
                                order,
                                None,
                                work,
                            )?
                            .ok_or_else(invalid)
                        },
                    )?;
                    if representative.len() != spec.output.len()
                        || !spec.output.iter().zip(representative.iter()).all(
                            |(&(left, index), value)| {
                                if left {
                                    lrow.get(spec.left_columns[index]) == Some(value)
                                } else {
                                    rrow.get(spec.right_columns[index]) == Some(value)
                                }
                            },
                        )
                    {
                        return Err(invalid());
                    }
                    if group.count.is_zero() {
                        if !group.representatives.is_empty()
                            || group.sum != kernel_aggregate::ExactF64Sum::default()
                        {
                            return Err(invalid());
                        }
                        retire_group_measure1617(
                            grouped_edit1616(&mut state.groups, key.clone(), None, work)?
                                .ok_or_else(invalid)?,
                            work,
                        )?;
                    }
                }
                hot_mark1245(&mut changed_groups, key, work)?;
                Ok(())
            })?;
        }
    }
    release_private1247(touched, work);
    if spec.output.is_empty() && !state.initialized {
        hot_mark1245(&mut changed_groups, CanonicalRowKey::default(), work)?;
    }
    state.initialized = true;
    let mut out = Desired::new();
    for (key, _) in changed_groups.iter() {
        work.charge(1)?;

        let identity = own_identity1291(work, Derivation1105::Class(node, key.clone()))?;
        let after = if let Some(group) = grouped_lookup1616(&state.groups, key, work)? {
            let (order, witness) = group.representatives.iter().next().ok_or_else(invalid)?;
            let row = owned_row1260(work, hot_add1245(spec.output.len(), 1)?, |row| {
                row.extend_from_slice(witness);
                row.push(if spec.measure.is_some() {
                    Value::F64Bits(group.sum.finish().to_bits())
                } else {
                    Value::I64(group.count.finish_i64()?)
                });
                Ok(())
            })?;
            let order = if spec.output.is_empty() {
                own_order1295(work, OccurrenceOrder1105::Global)?
            } else {
                order.clone()
            };
            Some(Entry {
                identity: identity.clone(),
                order,
                row,
            })
        } else if spec.output.is_empty() {
            Some(Entry {
                identity: identity.clone(),
                order: own_order1295(work, OccurrenceOrder1105::Global)?,
                row: scalar_row1260(work, Value::F64Bits(0))?,
            })
        } else {
            None
        };
        out.insert(identity, after, work)?;
    }
    release_private1247(changed_groups, work);
    Ok(out)
}
#[cfg(test)]
#[test]
fn cont1618_grouped_join_keeps_exact_owner_after_raw_representative_and_mass_change() {
    use kernel_types::{SchemaRevisionId, SemanticEnvId};
    let eq = SemanticId::new(1);
    let mut reg = SemanticRegistry::default();
    let mut env = kernel_schema::SemanticEnvironment::new(SemanticEnvId::new(1));
    env.pin_module(
        eq,
        reg.install_equivalence(kernel_semantics::EquivalenceModule::I64Exact),
    );
    let context = SemanticContext {
        schema: kernel_schema::Schema::new(SchemaRevisionId::new(1)),
        environment: env,
    };
    let pool = Arc::new(CoveredPreviewBudget1252::new(1 << 20));
    let new_work =
        || OccurrenceWork1105::new(4096).with_shared_preview_budget1252(Arc::clone(&pool));
    let mut first = new_work();
    let mut root = None;
    let entry = |node, slot, value, work: &mut OccurrenceWork1105| {
        let h = StableRowHandle {
            slot,
            generation: 0,
        };
        Entry {
            identity: own_identity1291(work, Derivation1105::Scan(node, h)).unwrap(),
            order: own_order1295(work, OccurrenceOrder1105::Source(slot)).unwrap(),
            row: owned_row1260(work, 2, |r| {
                r.push(Value::I64(5));
                r.push(Value::I64(value));
                Ok(())
            })
            .unwrap(),
        }
    };
    let a = entry(0, 0, 1, &mut first);
    let b = entry(0, 1, 1, &mut first);
    let c = entry(1, 0, 9, &mut first);
    let add = |e: Entry| OccurrenceChange1105 {
        before: None,
        after: Some(e),
    };
    let keys = KeySpec::Column(0, eq);
    let spec = GroupJoinSpec1111::new(&[1, 3], &[eq, eq], 2, None).unwrap();
    let desired = group_join1111(
        group_join_owner1249(&mut root, &mut first).unwrap(),
        2,
        &vec![add(a.clone()), add(b)],
        &vec![add(c)],
        &keys,
        &keys,
        &spec,
        &context,
        &reg,
        &mut first,
    )
    .unwrap();
    let row = |desired: &Desired| {
        desired
            .iter()
            .find_map(|(_, e)| e.as_ref().map(|e| e.row.as_ref().clone()))
            .unwrap()
    };
    assert_eq!(
        row(&desired),
        vec![Value::I64(1), Value::I64(9), Value::I64(2)]
    );
    desired.release(&mut first);
    let old = Arc::clone(root.as_ref().unwrap());
    assert_eq!(
        old.groups
            .iter()
            .next()
            .unwrap()
            .1
            .count
            .finish_u64()
            .unwrap(),
        2
    );
    drop(first);
    let mut next = new_work();
    let desired = group_join1111(
        group_join_owner1249(&mut root, &mut next).unwrap(),
        2,
        &vec![OccurrenceChange1105 {
            before: Some(a),
            after: None,
        }],
        &vec![],
        &keys,
        &keys,
        &spec,
        &context,
        &reg,
        &mut next,
    )
    .unwrap();
    assert_eq!(
        row(&desired),
        vec![Value::I64(1), Value::I64(9), Value::I64(1)]
    );
    desired.release(&mut next);
    assert_eq!(
        old.groups
            .iter()
            .next()
            .unwrap()
            .1
            .count
            .finish_u64()
            .unwrap(),
        2
    );
    let bytes = old.groups.estimated_heap_bytes()
        + old
            .groups
            .iter()
            .next()
            .unwrap()
            .1
            .representatives
            .estimated_heap_bytes();
    drop(root);
    drop(next);
    assert!(pool.reserved() > bytes);
    drop(old);
    assert_eq!(pool.reserved(), 0);
    println!(
        "CONT1618_GROUP_NATIVE_OWNER old_mass=2 new_mass=1 old_pages={bytes} exact_representative=true final_drop=0 PASS"
    );
}
#[derive(Debug)]
struct ObservedDebtMass1312 {
    value: ExactNatural,
    _charge: ReplayHeaderCharge1257,
}
impl std::ops::Deref for ObservedDebtMass1312 {
    type Target = ExactNatural;
    fn deref(&self) -> &ExactNatural {
        &self.value
    }
}
impl PartialEq for ObservedDebtMass1312 {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}
impl Eq for ObservedDebtMass1312 {}
type DebtMap1221 = RetainedGroupedMap1616<Arc<ObservedDebtMass1312>>;
#[derive(Debug, Default)]
struct DebtState1221 {
    operands: [DebtMap1221; 2],
    masses: DebtMap1221,
    preimages1233: RetainedGroupedMap1616<RetainedGroupedMap1616<()>>,
    backing1619: ReplayHeaderCharge1257,
}

fn debt_mass1221<'a>(
    state: Option<&'a State>,
    key: &CanonicalRowKey,
    work: &mut OccurrenceWork1105,
) -> Result<Option<&'a kernel_exact::ExactNatural>, RelQueryError> {
    let Some(state) = state else { return Ok(None) };
    if let Some(debt) = &state.debt {
        return Ok(grouped_lookup1616(&debt.masses, key, work)?.map(|mass| &mass.value));
    }
    projected_debt1220(state.tree_group.as_deref(), key, work)
}
fn visit_debt_keys1232(
    state: &State,
    work: &mut OccurrenceWork1105,
    mut visit: impl FnMut(CanonicalRowKey, &mut OccurrenceWork1105) -> Result<(), RelQueryError>,
) -> Result<(), RelQueryError> {
    if let Some(debt) = &state.debt {
        for (key, _) in debt.masses.iter() {
            work.charge(1)?;
            visit(key.clone(), work)?;
        }
    } else if let Some(bucket) = state
        .tree_group
        .as_deref()
        .and_then(|s| s.roles.last())
        .and_then(|r| r.messages.get(&None))
    {
        for (key, _) in bucket.iter() {
            work.charge(1)?;
            let tuple =
                canonical_tuple_atoms1309(work, key.len(), key.iter().map(|(_, v)| Ok(v.clone())))?;
            visit(tuple, work)?;
        }
    }
    Ok(())
}
fn debt_anti1232(
    state: &mut State,
    left: &State,
    column: usize,
    right_spec: &KeySpec,
    rank: bool,
    left_changes: &[CanonicalRowKey],
    right_delta: &Delta,
    ctx: &SemanticContext,
    reg: &SemanticRegistry,
    work: &mut OccurrenceWork1105,
) -> Result<Vec<CanonicalRowKey>, RelQueryError> {
    let pinned = state.right.clone();
    let right_changes = state.right.apply(right_delta, right_spec, ctx, reg, work)?;
    let mut toggled = PersistentOrdMap::default();
    for key in right_changes.keys() {
        if pinned.get(key).is_some() != state.right.get(key).is_some() {
            hot_mark1245(&mut toggled, key.clone(), work)?;
        }
    }
    release_private1247(right_changes, work);
    work.charge(left_changes.len())?;
    let mut touched = PersistentOrdMap::default();
    for key in left_changes {
        hot_mark1245(&mut touched, key.clone(), work)?;
    }
    if !toggled.is_empty() {
        visit_debt_keys1232(left, work, |key, work| {
            let base = work.key_backing_reserved1243;
            work.key_tuple1243(1)?;
            let blocker = std::iter::once(key.get(column).cloned().ok_or_else(invalid)?)
                .collect::<CanonicalRowKey>();
            let hit = toggled.contains_key(&blocker);
            drop(blocker);
            work.key_backing_reserved1243 = base;
            if hit {
                hot_mark1245(&mut touched, key, work)?;
            }
            Ok(())
        })?;
    }
    release_private1247(toggled, work);
    let debt = debt_owner1246(&mut state.debt, work)?;
    let mut changed = debt_frontier1246(touched.len(), work)?;
    for (key, _) in touched.iter() {
        work.charge(1)?;
        let base = work.key_backing_reserved1243;
        work.key_tuple1243(1)?;
        let blocker = std::iter::once(key.get(column).cloned().ok_or_else(invalid)?)
            .collect::<CanonicalRowKey>();
        let blocked = state.right.get(&blocker).is_some();
        drop(blocker);
        work.key_backing_reserved1243 = base;
        let result = if blocked {
            kernel_exact::ExactNatural::zero()
        } else {
            let mass = debt_mass1221(Some(left), key, work)?;
            debt_combine1246(mass, None, false, work)?
        };
        if debt
            .masses
            .get(key)
            .map_or(!result.is_zero(), |old| old.value != result)
        {
            debt_replace1221(&mut debt.masses, key.clone(), result, work)?;
            changed.push(key.clone());
        } else {
            if rank && !result.is_zero() {
                changed.push(key.clone());
            }
            release_natural1248(result, work)?;
        }
    }
    release_private1247(touched, work);
    Ok(changed)
}
fn debt_cutoff1221(
    state: Option<&State>,
    key: &CanonicalRowKey,
    work: &mut OccurrenceWork1105,
) -> Result<usize, RelQueryError> {
    Ok(debt_mass1221(state, key, work)?.map_or(0, |m| {
        m.to_u64()
            .and_then(|n| usize::try_from(n).ok())
            .unwrap_or(usize::MAX)
    }))
}
fn debt_owner1246<'a>(
    owner: &'a mut Option<Arc<DebtState1221>>,
    work: &mut OccurrenceWork1105,
) -> Result<&'a mut DebtState1221, RelQueryError> {
    let allocator = work.replay_backing_allocator1257()?;
    let header = rank_arc_layout1240::<DebtState1221>()?;
    let needs = owner.as_mut().is_none_or(|old| {
        !cfmd_allocator::AllocationObserver1257::same_owner(
            old.backing1619.observer1311(),
            &allocator.0,
        ) || Arc::get_mut(old).is_none()
    });
    if needs {
        work.reserve_message1244(header)?;
        let formed = if let Some(old) = owner.as_ref() {
            DebtState1221 {
                operands: old.operands.clone(),
                masses: old.masses.clone(),
                preimages1233: old.preimages1233.clone(),
                backing1619: allocator.charge_header(header),
            }
        } else {
            DebtState1221 {
                backing1619: allocator.charge_header(header),
                ..Default::default()
            }
        };
        *owner = Some(Arc::new(formed));
    }
    Ok(Arc::get_mut(owner.as_mut().expect("classified Debt owner"))
        .expect("private observed Debt state"))
}
fn debt_frontier1246(
    keys: usize,
    work: &mut OccurrenceWork1105,
) -> Result<Vec<CanonicalRowKey>, RelQueryError> {
    work.reserve_message1244(rank_layout1240::<CanonicalRowKey>(keys)?)?;
    work.reserve_message1244(rank_arc_layout1240::<Vec<CanonicalRowKey>>()?)?;
    Ok(Vec::with_capacity(keys))
}
fn debt_combine1246(
    left: Option<&ExactNatural>,
    right: Option<&ExactNatural>,
    subtract: bool,
    work: &mut OccurrenceWork1105,
) -> Result<ExactNatural, RelQueryError> {
    let limbs = left
        .map_or(0, |v| v.bit_len().div_ceil(64))
        .max(right.map_or(0, |v| v.bit_len().div_ceil(64)));
    let capacity = if subtract || right.is_none() {
        limbs
    } else {
        hot_add1245(limbs, 1)?
    };
    work.reserve_message1244(rank_layout1240::<u64>(capacity)?)?;
    let mut result = ExactNatural::try_with_limb_capacity(capacity)
        .map_err(|_| RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
    if let Some(left) = left {
        if !result.checked_add_assign_reserved1240(left) {
            return Err(invalid());
        }
    }
    if let Some(right) = right {
        if subtract {
            if !result.checked_sub_assign(right) {
                result.clear();
            }
        } else if !result.checked_add_assign_reserved1240(right) {
            return Err(invalid());
        }
    }
    Ok(result)
}
fn release_natural1248(
    value: ExactNatural,
    work: &mut OccurrenceWork1105,
) -> Result<(), RelQueryError> {
    let bytes = rank_layout1240::<u64>(value.limb_capacity())?;
    drop(value);
    work.release_message1244(bytes);
    Ok(())
}
fn debt_replace1221(
    map: &mut DebtMap1221,
    key: CanonicalRowKey,
    value: ExactNatural,
    work: &mut OccurrenceWork1105,
) -> Result<(), RelQueryError> {
    let allocator = work.replay_backing_allocator1257()?;
    let header = rank_arc_layout1240::<ObservedDebtMass1312>()?;
    let old = if value.is_zero() {
        release_natural1248(value, work)?;
        grouped_edit1616(map, key, None, work)?
    } else {
        let charge = hot_add1245(header, rank_layout1240::<u64>(value.limb_capacity())?)?;
        // Limbs were admitted before arithmetic into this exact buffer.
        // Moving the result into its retained Arc reserves only the header.
        work.reserve_message1244(header)?;
        let owner = Arc::new(ObservedDebtMass1312 {
            value,
            _charge: allocator.charge_header(charge),
        });
        grouped_edit1616(map, key, Some(owner), work)?
    };
    if let Some(old) = old {
        let same = cfmd_allocator::AllocationObserver1257::same_owner(
            old._charge.observer1311(),
            &allocator.0,
        );
        if same && Arc::strong_count(&old) == 1 && Arc::weak_count(&old) == 0 {
            let bytes = hot_add1245(header, rank_layout1240::<u64>(old.value.limb_capacity())?)?;
            drop(old);
            work.release_message1244(bytes);
        }
    }
    Ok(())
}
fn debt_edit1221(
    map: &mut DebtMap1221,
    key: CanonicalRowKey,
    value: &ExactNatural,
    after: bool,
    work: &mut OccurrenceWork1105,
) -> Result<(), RelQueryError> {
    let old = grouped_lookup1616(map, &key, work)?.map(|mass| &mass.value);
    if !after && !value.is_zero() && old.is_none_or(|n| n < value) {
        return Err(invalid());
    }
    let next = debt_combine1246(old, Some(value), !after, work)?;
    debt_replace1221(map, key, next, work)
}
fn debt_binary1221(
    state: &mut DebtState1221,
    children: [NodeId; 2],
    key_spec: &KeySpec,
    projected: [bool; 2],
    subtract: bool,
    rank: bool,
    deltas: &NodeDeltas1233,
    debt_changes: &NodeDebtChanges1233,
    next: &StateIndex1282,
    ctx: &SemanticContext,
    reg: &SemanticRegistry,
    work: &mut OccurrenceWork1105,
) -> Result<Vec<CanonicalRowKey>, RelQueryError> {
    let mut touched = PersistentOrdMap::default();
    work.reserve_message1244(rank_layout1240::<u64>(1)?)?;
    let one = ExactNatural::one();
    for (i, &child) in children.iter().enumerate() {
        if projected[i] {
            let changes = debt_changes.get(&child).ok_or_else(invalid)?;
            work.charge(changes.len())?;
            for key in changes.iter() {
                hot_mark1245(&mut touched, key.clone(), work)?;
            }
        } else {
            for after in [false, true] {
                for edit in deltas.get(&child).ok_or_else(invalid)?.iter() {
                    let Some(entry) = (if after { &edit.after } else { &edit.before }) else {
                        continue;
                    };
                    work.charge(1)?;
                    let base = work.key_backing_reserved1243;
                    let candidate = key_spec.key(&entry.row, ctx, reg, work)?;
                    let key = if let Some(existing) = state.operands[i]
                        .get_key_value(&candidate)
                        .map(|(k, _)| k)
                        .or_else(|| touched.get_key_value(&candidate).map(|(k, _)| k))
                    {
                        let existing = existing.clone();
                        drop(candidate);
                        work.key_backing_reserved1243 = base;
                        existing
                    } else {
                        candidate
                    };
                    debt_edit1221(&mut state.operands[i], key.clone(), &one, after, work)?;
                    hot_mark1245(&mut touched, key, work)?;
                }
            }
        }
    }
    release_natural1248(one, work)?;
    let mut changed = debt_frontier1246(touched.len(), work)?;
    for (key, _) in touched.iter() {
        work.charge(3)?;
        let mass = |i: usize, work: &mut OccurrenceWork1105| {
            if projected[i] {
                debt_mass1221(
                    next.get(&children[i]).map(|state| state.payload()),
                    key,
                    work,
                )
            } else {
                Ok(grouped_lookup1616(&state.operands[i], key, work)?.map(|mass| &mass.value))
            }
        };
        let a = mass(0, work)?;
        let b = mass(1, work)?;
        let result = debt_combine1246(a, b, subtract, work)?;
        if state
            .masses
            .get(key)
            .map_or(!result.is_zero(), |old| old.value != result)
        {
            debt_replace1221(&mut state.masses, key.clone(), result, work)?;
            changed.push(key.clone());
        } else {
            if rank {
                changed.push(key.clone());
            }
            release_natural1248(result, work)?;
        }
    }
    release_private1247(touched, work);
    Ok(changed)
}
fn debt_project1221(
    state: &mut DebtState1221,
    columns: &[usize],
    rank: bool,
    changes: &[CanonicalRowKey],
    old: Option<&State>,
    new: &State,
    work: &mut OccurrenceWork1105,
) -> Result<Vec<CanonicalRowKey>, RelQueryError> {
    let pinned = state.masses.clone();
    let mut touched = PersistentOrdMap::default();
    for after in [false, true] {
        for key in changes {
            let Some(mass) = debt_mass1221(if after { Some(new) } else { old }, key, work)? else {
                continue;
            };
            work.charge(columns.len().saturating_add(1))?;
            let base = work.key_backing_reserved1243;
            let candidate = canonical_tuple_atoms1309(
                work,
                columns.len(),
                columns
                    .iter()
                    .map(|&c| key.get(c).cloned().ok_or_else(invalid)),
            )?;
            let projected = if let Some(existing) = state
                .masses
                .get_key_value(&candidate)
                .map(|(k, _)| k)
                .or_else(|| {
                    state
                        .preimages1233
                        .get_key_value(&candidate)
                        .map(|(k, _)| k)
                })
                .or_else(|| touched.get_key_value(&candidate).map(|(k, _)| k))
            {
                let existing = existing.clone();
                drop(candidate);
                work.key_backing_reserved1243 = base;
                existing
            } else {
                candidate
            };
            debt_edit1221(&mut state.masses, projected.clone(), mass, after, work)?;
            if rank {
                work.charge(1)?;
                if after {
                    if grouped_lookup1616(&state.preimages1233, &projected, work)?.is_none() {
                        grouped_edit1616(
                            &mut state.preimages1233,
                            projected.clone(),
                            Some(Default::default()),
                            work,
                        )?;
                    }
                    if grouped_edit1616(
                        grouped_mut1616(&mut state.preimages1233, &projected, work)?,
                        key.clone(),
                        Some(()),
                        work,
                    )?
                    .is_some()
                    {
                        return Err(invalid());
                    }
                } else {
                    let bucket = grouped_mut1616(&mut state.preimages1233, &projected, work)?;
                    grouped_edit1616(bucket, key.clone(), None, work)?.ok_or_else(invalid)?;
                    if bucket.is_empty() {
                        grouped_edit1616(&mut state.preimages1233, projected.clone(), None, work)?;
                    }
                }
            }
            hot_mark1245(&mut touched, projected, work)?;
        }
    }
    let mut result = debt_frontier1246(touched.len(), work)?;
    for (key, _) in touched.iter() {
        if rank || pinned.get(key) != state.masses.get(key) {
            result.push(key.clone());
        }
    }
    release_private1247(touched, work);
    Ok(result)
}
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Cutoff1295<'a> {
    Minimum,
    Entry(&'a Order),
    Maximum,
}
impl Cutoff1295<'_> {
    fn rank(
        self,
        rows: &FiberMembers1608,
        work: &mut OccurrenceWork1105,
    ) -> Result<usize, RelQueryError> {
        match self {
            Self::Minimum => Ok(0),
            Self::Entry(order) => order_rank1336(rows, order, work),
            Self::Maximum => Ok(rows.len()),
        }
    }
    fn excludes(self, order: &Order) -> bool {
        match self {
            Self::Minimum => false,
            Self::Entry(bound) => order < bound,
            Self::Maximum => true,
        }
    }
}
fn cutoff(l: Option<&FiberMembers1608>, debt: usize) -> Cutoff1295<'_> {
    if debt == 0 {
        Cutoff1295::Minimum
    } else {
        l.and_then(|rows| rows.key_at_rank(debt))
            .map_or(Cutoff1295::Maximum, Cutoff1295::Entry)
    }
}
enum BlockerInput1220<'a> {
    Occurrences(&'a Delta, &'a KeySpec, bool),
    Debt {
        changed: &'a [CanonicalRowKey],
        old: Option<&'a State>,
        new: &'a State,
    },
}
fn blocker(
    state: &mut State,
    dl: &Delta,
    lk: &KeySpec,
    right: BlockerInput1220<'_>,
    ctx: &SemanticContext,
    reg: &SemanticRegistry,
    work: &mut OccurrenceWork1105,
) -> Result<Desired, RelQueryError> {
    let oldl = state.left.clone();
    let oldr = state.right.clone();
    let mut keys = state.left.apply(dl, lk, ctx, reg, work)?;
    match &right {
        BlockerInput1220::Occurrences(dr, rk, _) => {
            let other = state.right.apply(dr, rk, ctx, reg, work)?;
            for key in other.keys() {
                hot_mark1245(&mut keys, key.clone(), work)?;
            }
            release_private1247(other, work);
        }
        BlockerInput1220::Debt { changed, .. } => {
            work.charge(changed.len())?;
            for key in *changed {
                hot_mark1245(&mut keys, key.clone(), work)?;
            }
        }
    }
    let debt = |key: &CanonicalRowKey,
                after: bool,
                work: &mut OccurrenceWork1105|
     -> Result<usize, RelQueryError> {
        match &right {
            BlockerInput1220::Occurrences(_, _, anti) => {
                let n = (if after { &state.right } else { &oldr })
                    .get(key)
                    .map_or(0, |members| members.len());
                Ok(if *anti && n != 0 { usize::MAX } else { n })
            }
            BlockerInput1220::Debt { old, new, .. } => {
                debt_cutoff1221(if after { Some(*new) } else { *old }, key, work)
            }
        }
    };
    let mut affected = Desired::new();
    for d in dl {
        if let Some(e) = &d.before {
            affected.insert(e.identity.clone(), None, work)?;
        }
        if let Some(e) = &d.after {
            affected.insert(e.identity.clone(), Some(e.clone()), work)?;
        }
    }
    for key in keys.keys() {
        work.charge(1)?;
        let a = cutoff(oldl.get(key), debt(key, false, work)?);
        let b = cutoff(state.left.get(key), debt(key, true, work)?);
        if a == b {
            continue;
        }
        let (lo, hi) = if a < b { (a, b) } else { (b, a) };
        if let Some(bucket) = oldl.get(&key) {
            let start = lo.rank(bucket, work)?;
            let end = hi.rank(bucket, work)?;
            work.charge(end - start)?;
            for (_, e) in bucket.iter_from_rank1103(start).take(end - start) {
                affected.insert_absent(e.identity.clone(), work)?;
            }
        }
        if let Some(bucket) = state.left.get(&key) {
            let start = lo.rank(bucket, work)?;
            let end = hi.rank(bucket, work)?;
            work.charge(end - start)?;
            for (_, e) in bucket.iter_from_rank1103(start).take(end - start) {
                affected.insert(e.identity.clone(), Some(e.clone()), work)?;
            }
        }
    }
    release_private1247(keys, work);
    affected.suppress(work, |row, work| {
        let base = work.key_backing_reserved1243;
        let key = lk.key(&row.row, ctx, reg, work)?;
        let rejected = cutoff(state.left.get(&key), debt(&key, true, work)?).excludes(&row.order);
        drop(key);
        work.key_backing_reserved1243 = base;
        Ok(rejected)
    })?;
    Ok(affected)
}
#[derive(Debug)]
struct ObservedSimpleSum1334 {
    value: kernel_aggregate::ExactF64Sum,
    // Limb backing and the Arc header reclaim together, not at publication.
    charge: ReplayHeaderCharge1257,
}
impl std::ops::Deref for ObservedSimpleSum1334 {
    type Target = kernel_aggregate::ExactF64Sum;
    fn deref(&self) -> &Self::Target {
        &self.value
    }
}
type SimpleSumMap1334 = RetainedGroupedMap1616<Arc<ObservedSimpleSum1334>>;
fn release_simple_sum1334(
    old: Arc<ObservedSimpleSum1334>,
    work: &mut OccurrenceWork1105,
) -> Result<(), RelQueryError> {
    let allocator = work.replay_backing_allocator1257()?;
    if cfmd_allocator::AllocationObserver1257::same_owner(old.charge.observer1311(), &allocator.0)
        && Arc::strong_count(&old) == 1
        && Arc::weak_count(&old) == 0
    {
        let bytes = hot_add1245(
            rank_arc_layout1240::<ObservedSimpleSum1334>()?,
            rank_layout1240::<u64>(old.limb_capacity1248())?,
        )?;
        drop(old);
        work.release_message1244(bytes);
    }
    Ok(())
}
fn edit_simple_sum1334(
    map: &mut SimpleSumMap1334,
    key: CanonicalRowKey,
    measure: f64,
    after: bool,
    work: &mut OccurrenceWork1105,
) -> Result<(), RelQueryError> {
    let prior = grouped_lookup1616(map, &key, work)?;
    if prior.is_none() && !after {
        return Err(invalid());
    }
    let allocator = work.replay_backing_allocator1257()?;
    let header = rank_arc_layout1240::<ObservedSimpleSum1334>()?;
    let cloned = rank_layout1240::<u64>(prior.map_or(0, |p| p.magnitude_bits1244().div_ceil(64)))?;
    work.reserve_message1244(hot_add1245(header, cloned)?)?;
    let mut value = prior.map_or_else(Default::default, |prior| prior.value.clone());
    hot_edit_sum1248(&mut value, measure, after, work)?;
    let bytes = hot_add1245(header, rank_layout1240::<u64>(value.limb_capacity1248())?)?;
    let owner = Arc::new(ObservedSimpleSum1334 {
        value,
        charge: allocator.charge_header(bytes),
    });
    if let Some(old) = grouped_edit1616(map, key, Some(owner), work)? {
        release_simple_sum1334(old, work)?;
    }
    Ok(())
}

fn group(
    state: &mut State,
    node: NodeId,
    delta: &Delta,
    cols: &[usize],
    spec: &KeySpec,
    aggregate: &AggregateSpec,
    ctx: &SemanticContext,
    reg: &SemanticRegistry,
    work: &mut OccurrenceWork1105,
) -> Result<Desired, RelQueryError> {
    let mut keys = state.left.apply(delta, spec, ctx, reg, work)?;
    if cols.is_empty() {
        hot_mark1245(&mut keys, CanonicalRowKey::default(), work)?;
    }
    if let AggregateSpec::ExactF64Sum { value_column, .. } = aggregate {
        for after in [false, true] {
            for d in delta {
                if let Some(e) = if after { &d.after } else { &d.before } {
                    work.charge(1)?;
                    let key = state.left.key1247(&keys, &e.row, spec, ctx, reg, work)?;
                    let Some(Value::F64Bits(bits)) = e.row.get(*value_column) else {
                        return Err(RelQueryError::TypeMismatch);
                    };
                    edit_simple_sum1334(&mut state.sums, key, f64::from_bits(*bits), after, work)?;
                }
            }
        }
    }
    let mut out = Desired::new();
    for key in keys.keys() {
        let id = own_identity1291(work, Derivation1105::Class(node, key.clone()))?;
        let bucket = state.left.get(key);
        let count = bucket.map_or(0, |members| members.len());
        if count == 0 && !cols.is_empty() {
            if let Some(sum) = grouped_edit1616(&mut state.sums, key.clone(), None, work)? {
                release_simple_sum1334(sum, work)?;
            }
            out.insert(id, None, work)?;
            continue;
        }
        let first = bucket.and_then(|b| b.iter().next()).map(|(_, e)| e);
        let order = if let Some(e) = first {
            e.order.clone()
        } else {
            own_order1295(work, OccurrenceOrder1105::Global)?
        };
        let sum = if matches!(aggregate, AggregateSpec::ExactF64Sum { .. }) {
            grouped_lookup1616(&state.sums, key, work)?.map_or(0.0, |s| s.finish())
        } else {
            0.0
        };
        let row = owned_row1260(work, hot_add1245(cols.len(), 1)?, |row| {
            if let Some(e) = first {
                for &column in cols {
                    row.push(e.row.get(column).ok_or_else(invalid)?.clone());
                }
            }
            let value = match aggregate {
                AggregateSpec::Count { .. } => Value::I64(
                    i64::try_from(count)
                        .map_err(|_| kernel_aggregate::AggregateError::CountOverflow)?,
                ),
                AggregateSpec::ExactF64Sum { .. } => Value::F64Bits(sum.to_bits()),
            };
            row.push(value);
            Ok(())
        })?;
        out.insert(
            id.clone(),
            Some(Entry {
                identity: id,
                order,
                row,
            }),
            work,
        )?;
    }
    release_private1247(keys, work);
    Ok(out)
}
fn top_entry(
    e: &Entry,
    col: usize,
    ord: SemanticId,
    dir: OrderDirection,
    ctx: &SemanticContext,
    reg: &SemanticRegistry,
    work: &mut OccurrenceWork1105,
) -> Result<Entry, RelQueryError> {
    let value = e.row.get(col).ok_or(RelQueryError::ColumnOutOfBounds)?;
    let key = work.order_key1242(ctx, reg, ord, value)?;
    let key = match dir {
        OrderDirection::Ascending => DirectedOrder1105::Asc(key),
        OrderDirection::Descending => DirectedOrder1105::Desc(Reverse(key)),
    };
    Ok(Entry {
        identity: e.identity.clone(),
        order: own_order1295(work, OccurrenceOrder1105::Top(key, e.order.clone()))?,
        row: e.row.clone(),
    })
}
fn top_bound(
    rows: &RetainedOutputMap1264<Order>,
    k: usize,
    work: &mut OccurrenceWork1105,
) -> Result<Order, RelQueryError> {
    if k == 0 {
        return own_order1295(work, OccurrenceOrder1105::Minimum);
    }
    if k >= rows.len() {
        return own_order1295(work, OccurrenceOrder1105::Maximum);
    }
    let Some(key) = rows.key_at_rank(k - 1) else {
        return Err(invalid());
    };
    let OccurrenceOrder1105::Top(key, _) = key.as_ref() else {
        return Err(invalid());
    };
    let end = own_order1295(work, OccurrenceOrder1105::Maximum)?;
    own_order1295(work, OccurrenceOrder1105::Top(key.clone(), end))
}
fn top(
    state: &mut State,
    delta: &Delta,
    col: usize,
    ord: SemanticId,
    dir: OrderDirection,
    k: usize,
    ctx: &SemanticContext,
    reg: &SemanticRegistry,
    work: &mut OccurrenceWork1105,
) -> Result<Desired, RelQueryError> {
    let old = state.ordered.clone();
    let a = top_bound(&old, k, work)?;
    let mut out = Desired::new();
    if !delta.is_empty() {
        state
            .ordered
            .set_allocator1257(work.replay_backing_allocator1257()?);
    }
    for ch in delta {
        if let Some(e) = &ch.before {
            work.charge(1)?;
            let e = top_entry(e, col, ord, dir, ctx, reg, work)?;
            if edit_replay_output_order1337(&mut state.ordered, e.order.clone(), None, work)?
                .as_ref()
                != Some(&e)
            {
                return Err(invalid());
            }
            out.insert(e.identity.clone(), None, work)?;
        }
    }
    for ch in delta {
        if let Some(e) = &ch.after {
            work.charge(1)?;
            let e = top_entry(e, col, ord, dir, ctx, reg, work)?;
            if edit_replay_output_order1337(
                &mut state.ordered,
                e.order.clone(),
                Some(e.clone()),
                work,
            )?
            .is_some()
            {
                return Err(invalid());
            }
            out.insert(e.identity.clone(), Some(e), work)?;
        }
    }
    let b = top_bound(&state.ordered, k, work)?;
    let (lo, hi) = if order_compare1336(&a, &b, work)?.is_lt() {
        (&a, &b)
    } else {
        (&b, &a)
    };
    for (rows, after) in [(&old, false), (&state.ordered, true)] {
        let start = order_rank1336(rows, lo, work)?;
        let end = order_rank1336(rows, hi, work)?;
        work.charge(end - start)?;
        for (_, e) in rows.iter_from_rank1103(start).take(end - start) {
            if after {
                out.insert(e.identity.clone(), Some(e.clone()), work)?;
            } else {
                out.insert_absent(e.identity.clone(), work)?;
            }
        }
    }
    out.suppress(work, |e, work| {
        Ok(!order_compare1336(&e.order, &b, work)?.is_lt())
    })?;
    Ok(out)
}
#[cfg(test)]
#[test]
fn cont1606_top_selection_retains_original_order_pages_through_delete_all() {
    use kernel_types::{SchemaRevisionId, SemanticEnvId};
    let order = SemanticId::new(1);
    let mut reg = SemanticRegistry::default();
    let mut env = kernel_schema::SemanticEnvironment::new(SemanticEnvId::new(1));
    env.pin_module(
        order,
        reg.install_ordering(kernel_semantics::OrderingModule::I64Ascending),
    );
    let context = SemanticContext {
        schema: kernel_schema::Schema::new(SchemaRevisionId::new(1)),
        environment: env,
    };
    let pool = Arc::new(CoveredPreviewBudget1252::new(1 << 20));
    let new_work =
        || OccurrenceWork1105::new(4096).with_shared_preview_budget1252(Arc::clone(&pool));
    let mut first = new_work();
    let mut state = State::default();
    let entries = [3i64, 1, 1, 7]
        .into_iter()
        .enumerate()
        .map(|(slot, n)| {
            let h = StableRowHandle {
                slot,
                generation: 0,
            };
            Entry {
                identity: own_identity1291(&mut first, Derivation1105::Scan(0, h)).unwrap(),
                order: own_order1295(&mut first, OccurrenceOrder1105::Source(slot)).unwrap(),
                row: owned_row1260(&mut first, 1, |r| {
                    r.push(Value::I64(n));
                    Ok(())
                })
                .unwrap(),
            }
        })
        .collect::<Vec<_>>();
    let insert = entries
        .iter()
        .map(|entry| OccurrenceChange1105 {
            before: None,
            after: Some(entry.clone()),
        })
        .collect();
    let desired = top(
        &mut state,
        &insert,
        0,
        order,
        OrderDirection::Ascending,
        1,
        &context,
        &reg,
        &mut first,
    )
    .unwrap();
    let inserted = desired
        .iter()
        .filter_map(|(_, entry)| entry.as_ref())
        .map(|e| e.row.as_ref().clone())
        .collect::<Vec<_>>();
    assert_eq!(inserted, vec![vec![Value::I64(1)], vec![Value::I64(1)]]);
    desired.release(&mut first);
    let old = state.ordered.clone();
    let raw = old.estimated_heap_bytes();
    assert!(raw > 0);
    drop(insert);
    drop(first);
    let mut next = new_work();
    let remove = entries
        .into_iter()
        .map(|entry| OccurrenceChange1105 {
            before: Some(entry),
            after: None,
        })
        .collect();
    let desired = top(
        &mut state,
        &remove,
        0,
        order,
        OrderDirection::Ascending,
        1,
        &context,
        &reg,
        &mut next,
    )
    .unwrap();
    assert!(desired.iter().all(|(_, e)| e.is_none()));
    assert!(state.ordered.is_empty());
    assert_eq!(old.len(), 4);
    desired.release(&mut next);
    drop(remove);
    drop(state);
    drop(next);
    assert!(pool.reserved() >= raw + OccurrenceWork1105::replay_backing_fund_layout1259());
    drop(old);
    assert_eq!(pool.reserved(), 0);
    println!(
        "CONT1606_TOP_NATIVE_SELECTION distinct_rows=4 ties=2 pages={raw} delete_all=true last_drop=0 PASS"
    );
}
/// Immutable operator topology for a conservative pre-PREPARE reservation.
/// Counts only graph work units and root transitions, not CPU time or heap.
/// Old/new cardinality upper bounds are propagated through every operator;
/// no candidate rows or second physical owner are needed during admission.
#[derive(Debug, Clone)]
pub struct OccurrenceAdmissionPlan1107 {
    ops: Arc<BTreeMap<NodeId, Op>>,
    root: NodeId,
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OccurrenceAdmissionBound1107 {
    pub work: usize,
    pub output: usize,
}
impl OccurrenceAdmissionPlan1107 {
    pub fn compile(program: &RelDifferentialProgram) -> Result<Option<Self>, RelQueryError> {
        let g = program.physical_program().execution_graph();
        let Some(ops) = ordered_ops1221(program)? else {
            return Ok(None);
        };
        Ok(Some(Self {
            ops: Arc::new(ops),
            root: g.root(),
        }))
    }
    pub fn bound(
        &self,
        counts: &BTreeMap<SemanticId, usize>,
        changes: &BTreeMap<SemanticId, usize>,
    ) -> Result<OccurrenceAdmissionBound1107, RelQueryError> {
        self.bound_and_mass1126(
            |r| counts.get(r).copied(),
            changes,
            None,
            &mut OccurrenceWork1105::new(usize::MAX),
        )
        .map(|(bound, _)| bound)
    }
    pub fn output_mass_upper1126(
        &self,
        counts: impl Fn(&SemanticId) -> Option<usize>,
        meter: &mut OccurrenceWork1105,
    ) -> Result<usize, RelQueryError> {
        self.bound_and_mass1126(counts, &BTreeMap::new(), None, meter)
            .map(|(_, mass)| mass)
    }
    /// Reserve cardinality and memo work for a whole affected forest root.
    pub fn forest_bound1234(
        &self,
        counts: &BTreeMap<SemanticId, usize>,
        changes: &BTreeMap<SemanticId, usize>,
        earlier_roots: usize,
    ) -> Result<OccurrenceAdmissionBound1107, RelQueryError> {
        if !self
            .ops
            .values()
            .any(|op| matches!(op,Op::Scan(rel) if changes.get(rel).copied().unwrap_or(0)!=0))
        {
            return Ok(OccurrenceAdmissionBound1107::default());
        }
        self.bound_and_mass1126(
            |r| counts.get(r).copied(),
            changes,
            Some(earlier_roots),
            &mut OccurrenceWork1105::new(usize::MAX),
        )
        .map(|(bound, _)| bound)
    }
    fn bound_and_mass1126(
        &self,
        counts: impl Fn(&SemanticId) -> Option<usize>,
        changes: &BTreeMap<SemanticId, usize>,
        memo_predecessors: Option<usize>,
        meter: &mut OccurrenceWork1105,
    ) -> Result<(OccurrenceAdmissionBound1107, usize), RelQueryError> {
        let mut mass = PersistentOrdMap::<NodeId, usize>::default();
        let mut delta = PersistentOrdMap::<NodeId, usize>::default();
        let mut work = 0usize;
        for (&id, op) in self.ops.iter() {
            meter.charge(1)?;
            let (n, d, w) = match op {
                Op::Scan(rel) => {
                    let n = counts(rel).ok_or_else(invalid)?;
                    let d = changes.get(rel).copied().unwrap_or(0);
                    (n, d, d.saturating_mul(2))
                }
                Op::Linear(c, _, q) => {
                    let d = delta[c];
                    if q.is_some() {
                        (mass[c], d.saturating_mul(2), d.saturating_mul(5))
                    } else {
                        (mass[c], d, d.saturating_mul(2))
                    }
                }
                Op::Union(a, b, q, _) => {
                    let d = delta[a].saturating_add(delta[b]);
                    let n = mass[a].saturating_add(mass[b]);
                    if q.is_some() {
                        (n, d.saturating_mul(2), d.saturating_mul(5))
                    } else {
                        (n, d, d.saturating_mul(2))
                    }
                }
                Op::Join(a, b, ..) => {
                    let d = delta[a].saturating_add(delta[b]);
                    let visits = delta[a]
                        .saturating_mul(mass[b])
                        .saturating_add(delta[b].saturating_mul(mass[a]))
                        .saturating_mul(2);
                    (
                        mass[a].saturating_mul(mass[b]),
                        visits,
                        d.saturating_mul(2).saturating_add(visits.saturating_mul(2)),
                    )
                }
                Op::CountJoin(inputs, _) => {
                    let d = inputs
                        .iter()
                        .fold(0usize, |d, i| d.saturating_add(delta[&i.node]));
                    let out = usize::from(d != 0);
                    (
                        1,
                        out,
                        d.saturating_mul(inputs.len().saturating_mul(4).saturating_add(2))
                            .saturating_add(out),
                    )
                }
                Op::TreeJoin(spec) => {
                    meter.charge(spec.roles.len())?;
                    let (out, work) = meter
                        .with_message1244(rank_layout1240::<usize>(spec.roles.len())?, |_| {
                            Ok(spec.bound(&mass, &delta))
                        })?;
                    (1, out, work)
                }
                Op::TreeProject(spec, ProjectedOutput1217::Rank) => {
                    // Before the exact private graph is ready, no cardinality-only
                    // claim may bound a changed FIFO suffix by its class count.
                    let n = spec
                        .roles
                        .iter()
                        .fold(1usize, |n, r| n.saturating_mul(mass[&r.node]));
                    let active = spec.roles.iter().any(|r| delta[&r.node] != 0);
                    (
                        n,
                        if active { n.saturating_mul(2) } else { 0 },
                        if active { usize::MAX } else { 0 },
                    )
                }
                Op::TreeProject(spec, _) => {
                    meter.charge(spec.roles.len())?;
                    let bytes = rank_layout1240::<usize>(spec.roles.len())?
                        .checked_add(rank_layout1240::<bool>(spec.roles.len())?)
                        .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
                    meter.with_message1244(bytes, |_| Ok(spec.grouped_bound1216(&mass, &delta)))?
                }
                Op::DebtBinary(a, b, _, _, subtract, rank) => {
                    let d = delta[a].saturating_add(delta[b]).saturating_mul(2);
                    (
                        if *subtract {
                            mass[a]
                        } else {
                            mass[a].saturating_add(mass[b])
                        },
                        d,
                        if *rank && d != 0 {
                            usize::MAX
                        } else {
                            d.saturating_mul(5)
                        },
                    )
                }
                Op::DebtAnti(a, b, ..) => {
                    let active = delta[a] != 0 || delta[b] != 0;
                    (
                        mass[a],
                        if active { mass[a].saturating_mul(2) } else { 0 },
                        if active { usize::MAX } else { 0 },
                    )
                }
                Op::DebtProject(c, columns, rank) => {
                    let d = delta[c].saturating_mul(2);
                    (
                        mass[c],
                        d,
                        if *rank && d != 0 {
                            usize::MAX
                        } else {
                            d.saturating_mul(columns.len().saturating_add(2))
                        },
                    )
                }
                Op::GroupJoin(a, b, _, _, spec) => {
                    let d = delta[a].saturating_add(delta[b]);
                    let visits = spec.visits_bound(mass[a], mass[b], delta[a], delta[b]);
                    (
                        spec.mass_bound(mass[a], mass[b]),
                        visits,
                        d.saturating_mul(2).saturating_add(visits.saturating_mul(5)),
                    )
                }
                Op::Blocker(a, b, ..) => {
                    let d = delta[a].saturating_add(delta[b]);
                    if d != 0 && rank_owner1231(self.ops.get(a)) {
                        (mass[a], mass[a].saturating_mul(2), usize::MAX)
                    } else {
                        // Changed-key fibers are disjoint on each side of the transition.
                        let visits = if d == 0 { 0 } else { mass[a].saturating_mul(2) };
                        let out = delta[a].saturating_mul(2).saturating_add(visits);
                        (
                            mass[a],
                            out,
                            d.saturating_mul(4)
                                .saturating_add(visits)
                                .saturating_add(out),
                        )
                    }
                }
                Op::Group(c, cols, ..) => {
                    let d = delta[c];
                    let out = d
                        .saturating_mul(2)
                        .saturating_add(usize::from(cols.is_empty() && d != 0));
                    (
                        if cols.is_empty() { 1 } else { mass[c] },
                        out,
                        d.saturating_mul(4).saturating_add(out),
                    )
                }
                Op::Top(c, ..) => {
                    let d = delta[c];
                    let visits = if d == 0 { 0 } else { mass[c].saturating_mul(2) };
                    let out = d.saturating_mul(2).saturating_add(visits);
                    (
                        mass[c],
                        out,
                        d.saturating_mul(2)
                            .saturating_add(visits)
                            .saturating_add(out),
                    )
                }
            };
            // A transition is keyed by one derivation; the union of before and
            // after supports has cardinality at most twice the mass bound.
            hot_insert1245(&mut mass, id, n, meter)?;
            hot_insert1245(&mut delta, id, d.min(n.saturating_mul(2)), meter)?;
            work = work.saturating_add(w);
            if let Some(prior) = memo_predecessors {
                let export = match op {
                    Op::TreeProject(_, ProjectedOutput1217::Debt | ProjectedOutput1217::Rank)
                    | Op::DebtBinary(..)
                    | Op::DebtProject(..)
                    | Op::DebtAnti(..) => w,
                    _ => delta[&id],
                };
                work = work
                    .saturating_add(op.inputs1232().len())
                    .saturating_add(1)
                    .saturating_add(prior)
                    .saturating_add(export);
            }
        }
        let output = delta[&self.root];
        let root_mass = mass[&self.root];
        let bytes = mass
            .estimated_heap_bytes()
            .checked_add(delta.estimated_heap_bytes())
            .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
        drop((mass, delta));
        meter.release_message1244(bytes);
        Ok((
            OccurrenceAdmissionBound1107 {
                work: work.saturating_add(output),
                output,
            },
            root_mass,
        ))
    }
}

/// A second lowering of the existing typed differential program. The raw ordered
/// output is necessary for physical migration; the value-only delta is not used.
/// Explicit intermediate occurrences require an output-work budget; this is not a factorized physical row store.
#[derive(Debug, Clone)]
pub struct OrderedOccurrenceGraph1105 {
    program: Arc<RelDifferentialProgram>,
    ops: Arc<BTreeMap<NodeId, Op>>,
    states: StateIndex1282,
    placement: PlacementIndex1285,
    placement_frontier: usize,
}
// A forest memo belongs to exactly one bootstrap or signed source transition.
// Local NodeId is part of the proof: never merge distinct derivation spaces.
// Each hit also requires the identical pinned predecessor, exact lowered op
// and the same already-certified child transitions. The source edit map and
// registry are immutable for the lifetime of a transition memo.
#[derive(Clone)]
struct ForestNode1232 {
    ops: Arc<BTreeMap<NodeId, Op>>,
    before: SharedState1282,
    after: SharedState1282,
    deps: Vec<(NodeId, usize)>,
    delta: Shared<Delta>,
    debt: Option<Shared<Vec<CanonicalRowKey>>>,
}
#[derive(Default)]
struct ForestMemo1232 {
    nodes: PersistentOrdMap<NodeId, Vec<ForestNode1232>>,
    reused: usize,
}
#[derive(Clone)]
struct CapturedScanRow1504 {
    handle: StableRowHandle,
    row: OrderedOccurrenceRow1260,
}
type CapturedScanIndex1504 = PersistentOrdMap<SemanticId, Vec<CapturedScanRow1504>>;
#[derive(Clone, Copy)]
enum ScanInputs1504<'a> {
    Captured(&'a CapturedScanIndex1504),
    Signed(&'a PersistentOrdMap<SemanticId, Vec<ScanOccurrenceChange1105>>),
}
enum ScanAfter1504<'a> {
    Owner(&'a OrderedOccurrenceRow1260),
    Borrowed(&'a Row),
}
impl ScanAfter1504<'_> {
    fn values(&self) -> &Row {
        match self {
            Self::Owner(row) => row,
            Self::Borrowed(row) => row,
        }
    }
    fn retain(
        self,
        work: &mut OccurrenceWork1105,
    ) -> Result<OrderedOccurrenceRow1260, RelQueryError> {
        match self {
            Self::Owner(row) => Ok(row.clone()),
            Self::Borrowed(row) => owned_row1260(work, row.len(), |owned| {
                owned.extend_from_slice(row);
                Ok(())
            }),
        }
    }
}
/// The one lowering of an exact ordered Query. Its existing native
/// operator roster is consumed by the forest after checked admission,
/// not compiled again to ask several questions about the same AST.
pub struct PreparedOrderedOccurrence1571 {
    program: Arc<RelDifferentialProgram>,
    ops: Arc<BTreeMap<NodeId, Op>>,
}
impl PreparedOrderedOccurrence1571 {
    pub fn from_verified(
        program: Arc<RelDifferentialProgram>,
    ) -> Result<Option<Self>, RelQueryError> {
        let Some(ops) = ordered_ops1221(&program)? else {
            return Ok(None);
        };
        Ok(Some(Self {
            program,
            ops: Arc::new(ops),
        }))
    }
    pub fn projected_tree(&self) -> bool {
        self.ops
            .values()
            .any(|op| matches!(op, Op::TreeProject(..)))
    }
    pub fn initial_work_bound(
        &self,
        counts: &BTreeMap<SemanticId, usize>,
    ) -> Result<usize, RelQueryError> {
        OrderedOccurrenceGraph1105::initial_work_bound_from_ops1571(self.ops.as_ref(), counts)
    }
}

pub struct OrderedOccurrenceForest1232<'a> {
    context: &'a SemanticContext,
    registry: &'a SemanticRegistry,
    initial: Option<SharedState1282>,
    inputs: PersistentOrdMap<SemanticId, Vec<ScanOccurrenceChange1105>>,
    captured: CapturedScanIndex1504,
    memo: ForestMemo1232,
}
impl<'a> OrderedOccurrenceForest1232<'a> {
    pub fn bootstrap(context: &'a SemanticContext, registry: &'a SemanticRegistry) -> Self {
        Self {
            context,
            registry,
            initial: Some(ObservedState1282::unobserved(State::default())),
            inputs: PersistentOrdMap::default(),
            captured: Default::default(),
            memo: Default::default(),
        }
    }
    pub fn transition(
        context: &'a SemanticContext,
        registry: &'a SemanticRegistry,
        inputs: PersistentOrdMap<SemanticId, Vec<ScanOccurrenceChange1105>>,
    ) -> Self {
        Self {
            context,
            registry,
            initial: None,
            inputs,
            captured: Default::default(),
            memo: Default::default(),
        }
    }
    pub fn contains_initial_rows(&self, relation: SemanticId) -> bool {
        self.captured.contains_key(&relation)
    }
    pub fn add_initial_rows(
        &mut self,
        relation: SemanticId,
        rows: Vec<(StableRowHandle, Row)>,
        work: &mut OccurrenceWork1105,
    ) -> Result<(), RelQueryError> {
        self.capture_initial_rows1241(relation, rows.len(), work, |visit| {
            for (handle, row) in &rows {
                visit(*handle, row)?;
            }
            Ok(())
        })
    }
    /// Admit and allocate each observed Scan row once on the same ledger as
    /// the graph. Every root and Scan alias reuses the captured row owner,
    /// not a second Value array; only the locator roster is temporary.
    pub fn capture_initial_rows1241(
        &mut self,
        relation: SemanticId,
        count: usize,
        work: &mut OccurrenceWork1105,
        visit: impl FnOnce(
            &mut dyn FnMut(StableRowHandle, &[Value]) -> Result<(), RelQueryError>,
        ) -> Result<(), RelQueryError>,
    ) -> Result<(), RelQueryError> {
        if self.initial.is_none() || self.captured.contains_key(&relation) {
            return Err(invalid());
        }
        work.charge(count)?;
        let base = work.capture_live1241;
        let result = work.with_hot_message_owner1245(|work| {
            let mut rows = work.capture_vec1241::<CapturedScanRow1504>(count)?;
            visit(&mut |handle, row| {
                if rows.len() == count {
                    return Err(invalid());
                }
                let retained = owned_row1260(work, row.len(), |out| {
                    out.extend_from_slice(row);
                    Ok(())
                })?;
                work.measure_payload_row(row);
                rows.push(CapturedScanRow1504 {
                    handle,
                    row: retained,
                });
                Ok(())
            })?;
            if rows.len() != count {
                return Err(invalid());
            }
            hot_insert1245(&mut self.captured, relation, rows, work)?;
            Ok(())
        });
        if result.is_err() {
            work.capture_live1241 = base;
        }
        result
    }
    pub fn affects(&self, dependencies: &BTreeSet<SemanticId>) -> bool {
        dependencies
            .iter()
            .any(|r| self.inputs.get(r).is_some_and(|v| !v.is_empty()))
    }
    pub fn reused_nodes(&self) -> usize {
        self.memo.reused
    }
    pub fn build(
        &mut self,
        program: Arc<RelDifferentialProgram>,
        work: &mut OccurrenceWork1105,
    ) -> Result<Option<OrderedOccurrenceGraph1105>, RelQueryError> {
        let Some(plan) = PreparedOrderedOccurrence1571::from_verified(program)? else {
            return Ok(None);
        };
        self.build_admitted1571(plan, work).map(Some)
    }
    pub fn build_admitted1571(
        &mut self,
        plan: PreparedOrderedOccurrence1571,
        work: &mut OccurrenceWork1105,
    ) -> Result<OrderedOccurrenceGraph1105, RelQueryError> {
        let empty = self.initial.as_ref().ok_or_else(invalid)?;
        let PreparedOrderedOccurrence1571 { program, ops } = plan;
        if program.schema_binding().context() != self.context {
            return Err(invalid());
        }
        if ops
            .values()
            .any(|op| matches!(op,Op::Scan(r) if !self.captured.contains_key(r)))
        {
            return Err(invalid());
        }
        let mut states = StateIndex1282::default();
        for id in ops.keys() {
            work.insert_replay_map1257(&mut states, *id, empty.clone())?;
        }
        let graph = OrderedOccurrenceGraph1105 {
            program,
            ops,
            states,
            placement: Default::default(),
            placement_frontier: 0,
        };
        Ok(graph
            .advance_inner1232(
                ScanInputs1504::Captured(&self.captured),
                self.registry,
                work,
                Some(&mut self.memo),
            )?
            .0)
    }
    pub fn advance(
        &mut self,
        graph: &OrderedOccurrenceGraph1105,
        work: &mut OccurrenceWork1105,
    ) -> Result<(OrderedOccurrenceGraph1105, Vec<OccurrenceChange1105>), RelQueryError> {
        let (next, delta) = self.advance_shared1253(graph, work)?;
        Ok((next, owned_delta1247(delta, work)?))
    }
    /// Retain the existing memo-owned delta instead of duplicating its array.
    pub fn advance_shared1253(
        &mut self,
        graph: &OrderedOccurrenceGraph1105,
        work: &mut OccurrenceWork1105,
    ) -> Result<(OrderedOccurrenceGraph1105, Arc<Vec<OccurrenceChange1105>>), RelQueryError> {
        if self.initial.is_some() || graph.semantic_context1232() != self.context {
            return Err(invalid());
        }
        graph.advance_inner1232(
            ScanInputs1504::Signed(&self.inputs),
            self.registry,
            work,
            Some(&mut self.memo),
        )
    }
}
impl OrderedOccurrenceGraph1105 {
    pub fn semantic_context1232(&self) -> &SemanticContext {
        self.program.schema_binding().context()
    }
    pub fn compilation_owner1231(&self) -> usize {
        Arc::as_ptr(&self.ops) as usize
    }
    pub fn shares_state1231(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.ops, &other.ops)
            && Arc::ptr_eq(&self.program, &other.program)
            && self.states.shares_root_with(&other.states)
            && self.placement.shares_root_with(&other.placement)
            && self.placement_frontier == other.placement_frontier
    }
    /// Small-shape diagnostic: independently estimate all newly owned output
    /// leaves, excluding shared roots and any child backing. A split tree is
    /// outside this diagnostic; actual allocation charges do not use it.
    #[doc(hidden)]
    pub fn changed_single_leaf_graph_layout1282(&self, before: &Self) -> Option<usize> {
        let mut bytes = if self.states.shares_root_with(&before.states) {
            0
        } else {
            if self.states.structural_node_count() != 1 {
                return None;
            }
            self.states.estimated_heap_bytes()
        };
        if !self.placement.shares_root_with(&before.placement) {
            if self.placement.structural_node_count() != 1 {
                return None;
            }
            bytes = bytes.checked_add(self.placement.estimated_heap_bytes())?;
        }
        for (node, state) in self.states.iter() {
            let old = before.states.get(node)?;
            if !Arc::ptr_eq(old, state) {
                bytes = bytes.checked_add(rank_arc_layout1240::<ObservedState1282>().ok()?)?;
            }
            let output = &state.output;
            if !output.ids.shares_root_with(&old.output.ids) {
                if output.ids.structural_node_count() != 1 {
                    return None;
                }
                bytes = bytes.checked_add(output.ids.estimated_heap_bytes())?;
            }
            if !output.order.shares_root_with(&old.output.order) {
                if output.order.structural_node_count() != 1 {
                    return None;
                }
                bytes = bytes.checked_add(output.order.estimated_heap_bytes())?;
            }
        }
        Some(bytes)
    }
    pub fn supports(program: &RelDifferentialProgram) -> Result<bool, RelQueryError> {
        Ok(ordered_ops1221(program)?.is_some())
    }
    /// A projected tree may have an enormous cardinality-only upper bound
    /// even when the exact separator messages fit the unchanged work ceiling.
    /// Stage it under that ceiling rather than routing to explicit Join rows.
    pub fn projected_tree_bootstrap1216(
        program: &RelDifferentialProgram,
    ) -> Result<bool, RelQueryError> {
        Ok(ordered_ops1221(program)?
            .is_some_and(|ops| ops.values().any(|op| matches!(op, Op::TreeProject(..)))))
    }
    /// Conservative initial explicit-owner bound. A product upper bound keeps
    /// a factored Count-over-Join from accidentally expanding an unbounded intermediate.
    pub fn initial_work_bound(
        program: &RelDifferentialProgram,
        counts: &BTreeMap<SemanticId, usize>,
    ) -> Result<Option<usize>, RelQueryError> {
        let Some(ops) = ordered_ops1221(program)? else {
            return Ok(None);
        };
        Self::initial_work_bound_from_ops1571(&ops, counts).map(Some)
    }
    fn initial_work_bound_from_ops1571(
        ops: &BTreeMap<NodeId, Op>,
        counts: &BTreeMap<SemanticId, usize>,
    ) -> Result<usize, RelQueryError> {
        let mut mass = BTreeMap::<NodeId, usize>::new();
        let mut work = 0usize;
        for (&id, op) in ops {
            let (n, input) = match op {
                Op::Scan(rel) => {
                    let n = *counts.get(rel).ok_or_else(invalid)?;
                    (n, n)
                }
                Op::Linear(c, ..) | Op::Top(c, ..) => {
                    let n = mass[c];
                    (n, n)
                }
                Op::Group(c, ..) => {
                    let n = mass[c];
                    (n.max(1), n)
                }
                Op::Union(a, b, ..) => {
                    let n = mass[a].saturating_add(mass[b]);
                    (n, n)
                }
                Op::Join(a, b, ..) => (
                    mass[a].saturating_mul(mass[b]),
                    mass[a].saturating_add(mass[b]),
                ),
                Op::CountJoin(inputs, _) => (
                    1,
                    inputs
                        .iter()
                        .fold(0usize, |d, i| d.saturating_add(mass[&i.node]))
                        .saturating_mul(inputs.len().saturating_add(2).div_ceil(8).max(1)),
                ),
                Op::TreeJoin(spec) => (1, spec.initial_bound(&mass)),
                Op::TreeProject(spec, ProjectedOutput1217::Rank) => (
                    spec.roles
                        .iter()
                        .fold(1usize, |n, r| n.saturating_mul(mass[&r.node])),
                    usize::MAX,
                ),
                Op::TreeProject(spec, _) => {
                    let (n, _, w) = spec.grouped_bound1216(&mass, &mass);
                    (n, w)
                }
                Op::DebtBinary(a, b, _, _, subtract, rank) => {
                    let n = mass[a].saturating_add(mass[b]);
                    (
                        if *subtract { mass[a] } else { n },
                        if *rank { usize::MAX } else { n },
                    )
                }
                Op::DebtProject(c, _, rank) => (mass[c], if *rank { usize::MAX } else { mass[c] }),
                Op::DebtAnti(a, b, ..) => (mass[a], mass[a].saturating_add(mass[b])),
                Op::GroupJoin(a, b, _, _, spec) => (
                    spec.mass_bound(mass[a], mass[b]),
                    mass[a]
                        .saturating_add(mass[b])
                        .saturating_add(spec.mass_bound(mass[a], mass[b]).saturating_mul(2)),
                ),
                Op::Blocker(a, b, ..) => (mass[a], mass[a].saturating_add(mass[b])),
            };
            mass.insert(id, n);
            work = work.saturating_add(n.saturating_add(input).saturating_mul(8));
        }
        Ok(work)
    }
    pub fn build(
        program: Arc<RelDifferentialProgram>,
        inputs: &BTreeMap<SemanticId, Vec<(StableRowHandle, Row)>>,
        reg: &SemanticRegistry,
        work: &mut OccurrenceWork1105,
    ) -> Result<Option<Self>, RelQueryError> {
        let Some(ops) = ordered_ops1221(&program)? else {
            return Ok(None);
        };
        work.reserve_message1244(rank_arc_layout1240::<ObservedState1282>()?)?;
        let empty = ObservedState1282::unobserved(State::default());
        let mut states = StateIndex1282::default();
        for id in ops.keys() {
            work.insert_replay_map1257(&mut states, *id, empty.clone())?;
        }
        let graph = Self {
            program,
            ops: Arc::new(ops),
            states,
            placement: PlacementIndex1285::default(),
            placement_frontier: 0,
        };
        let mut changes = PersistentOrdMap::default();
        for (rel, rows) in inputs {
            work.charge(rows.len())?;
            for (_, row) in rows {
                work.measure_payload_row(row);
            }
            hot_insert1245(
                &mut changes,
                *rel,
                rows.iter()
                    .map(|(handle, row)| ScanOccurrenceChange1105 {
                        handle: *handle,
                        before: None,
                        after: Some(row.clone()),
                    })
                    .collect(),
                work,
            )?;
        }
        let next = graph.advance(&changes, reg, work);
        let bytes = changes.estimated_heap_bytes();
        drop(changes);
        work.release_message1244(bytes);
        Ok(Some(next?.0))
    }
    #[cfg(test)]
    pub(crate) fn test_rank_project_owners1233(&self) -> usize {
        self.ops
            .values()
            .filter(|op| matches!(op, Op::DebtProject(_, _, true)))
            .count()
    }
    #[cfg(test)]
    pub(crate) fn test_debt_tree_owners1221(&self) -> usize {
        self.ops
            .values()
            .filter(|op| matches!(op, Op::TreeProject(_, ProjectedOutput1217::Debt)))
            .count()
    }
    fn root(&self) -> &Output {
        &self
            .states
            .get(&self.program.physical_program().execution_graph().root())
            .expect("compiled root")
            .output
    }
    pub fn len(&self) -> usize {
        self.root().ids.len()
    }
    pub fn occurrences(&self) -> impl Iterator<Item = &Entry> {
        self.root().order.iter().map(|(_, e)| e)
    }
    pub fn rank(&self, id: &Derivation1105) -> Option<usize> {
        let entry = self.root().ids.get(id)?;
        self.root().order.rank_of(&entry.order)
    }
    /// Allocation frontier belongs to the private target, independent of rank.
    pub fn placement_frontier1106(&self) -> usize {
        self.placement_frontier
    }
    pub fn placed_handle1106(&self, id: &Derivation1105) -> Option<StableRowHandle> {
        self.placement.get(id).copied()
    }
    /// Exact predecessor/successor identities in the graph's logical order.
    /// These coordinates are used for the private native linked-order budget,
    /// never for assigning a new stable handle.
    pub fn placed_neighbors1114(
        &self,
        id: &Derivation1105,
    ) -> Option<[Option<StableRowHandle>; 2]> {
        let rank = self.rank(id)?;
        let at = |index: usize| {
            let key = self.root().order.key_at_rank(index)?;
            let entry = self.root().order.get(key)?;
            self.placed_handle1106(&entry.identity)
        };
        Some([
            rank.checked_sub(1).and_then(at),
            rank.checked_add(1).and_then(at),
        ])
    }
    pub fn placed_occurrences1106(&self) -> impl Iterator<Item = (StableRowHandle, &Entry)> {
        self.occurrences().map(|entry| {
            (
                self.placed_handle1106(&entry.identity)
                    .expect("admitted placement"),
                entry,
            )
        })
    }
    fn advance_placement1106(
        &mut self,
        delta: &Delta,
        work: &mut OccurrenceWork1105,
    ) -> Result<(), RelQueryError> {
        let _phase = cfmd_allocator::AllocationPhase::start("query1106_placement");
        let birth_count = delta
            .iter()
            .filter(|edit| edit.before.is_none() && edit.after.is_some())
            .count();
        let birth_bytes = rank_layout1240::<&Entry>(birth_count)?;
        work.reserve_message1244(birth_bytes)?;
        let mut births = Vec::with_capacity_in(birth_count, cfmd_allocator::MetadataAllocation);
        let place_edits = delta
            .iter()
            .any(|e| e.before.is_none() || e.after.is_none());
        if place_edits {
            self.placement
                .set_allocator1257(work.replay_backing_allocator1257()?);
        }
        for edit in delta.iter() {
            work.charge(1)?;
            match (&edit.before, &edit.after) {
                (Some(old), Some(new)) if old.identity == new.identity => {
                    if !self.placement.contains_key(&old.identity) {
                        return Err(invalid());
                    }
                }
                (Some(old), None) => {
                    work.remove_replay_map1264(&mut self.placement, &old.identity)?;
                }
                (None, Some(new)) => births.push(new),
                _ => return Err(invalid()),
            }
        }
        sort_placement_births1512(&mut births, work)?;
        for entry in births {
            let handle = StableRowHandle {
                slot: self.placement_frontier,
                generation: 0,
            };
            self.placement_frontier = self
                .placement_frontier
                .checked_add(1)
                .ok_or(RelQueryError::DerivedIdentityExhausted)?;
            if work
                .insert_replay_map1257(&mut self.placement, entry.identity.clone(), handle)?
                .is_some()
            {
                return Err(invalid());
            }
        }
        if place_edits {
            self.placement.set_allocator1257(Default::default());
        }
        work.release_message1244(birth_bytes);
        if self.placement.len() != self.len() {
            return Err(invalid());
        }
        Ok(())
    }
    pub fn advance(
        &self,
        inputs: &PersistentOrdMap<SemanticId, Vec<ScanOccurrenceChange1105>>,
        reg: &SemanticRegistry,
        work: &mut OccurrenceWork1105,
    ) -> Result<(Self, Delta), RelQueryError> {
        let key_base = work.key_backing_reserved1243;
        let result = work.with_hot_message_owner1245(|work| {
            let (next, delta) =
                self.advance_inner1232(ScanInputs1504::Signed(inputs), reg, work, None)?;
            Ok((next, owned_delta1247(delta, work)?))
        });
        if result.is_err() {
            work.key_backing_reserved1243 = key_base;
        }
        result
    }
    fn advance_inner1232(
        &self,
        inputs: ScanInputs1504<'_>,
        reg: &SemanticRegistry,
        work: &mut OccurrenceWork1105,
        memo: Option<&mut ForestMemo1232>,
    ) -> Result<(Self, Shared<Delta>), RelQueryError> {
        work.begin_semantic_entries1261(self.program.schema_binding(), reg);
        let result = self.advance_checked_entries1261(inputs, reg, work, memo);
        if result.is_err() {
            work.clear_semantic_entries1261();
        }
        result
    }
    fn advance_checked_entries1261(
        &self,
        inputs: ScanInputs1504<'_>,
        reg: &SemanticRegistry,
        work: &mut OccurrenceWork1105,
        mut memo: Option<&mut ForestMemo1232>,
    ) -> Result<(Self, Shared<Delta>), RelQueryError> {
        let ctx = self.program.schema_binding().context();
        let mut next = self.clone();
        let mut deltas = NodeDeltas1233::default();
        let mut debt_changes = NodeDebtChanges1233::default();
        let mut tokens = PersistentOrdMap::<NodeId, usize>::default();
        let allocator = work.replay_backing_allocator1257()?;
        next.states.set_allocator1257(allocator.clone());
        for (&id, op) in self.ops.iter() {
            let old = self.states.get(&id).ok_or_else(invalid)?;
            let deps = if memo.is_some() {
                let count = match op {
                    Op::Scan(_) => 0,
                    Op::Linear(..) | Op::Group(..) | Op::Top(..) | Op::DebtProject(..) => 1,
                    Op::CountJoin(inputs, _) => inputs.len(),
                    Op::TreeJoin(spec) | Op::TreeProject(spec, _) => spec.roles.len(),
                    _ => 2,
                };
                work.reserve_message1244(rank_layout1240::<(NodeId, usize)>(count)?)?;
                let deps = work.with_message1244(rank_layout1240::<NodeId>(count)?, |work| {
                    let deps = op.inputs1232();
                    work.charge(deps.len().saturating_add(1))?;
                    let mut result = Vec::with_capacity(count);
                    for d in deps {
                        result.push((d, *tokens.get(&d).ok_or_else(invalid)?));
                    }
                    Ok(result)
                })?;
                deps
            } else {
                Vec::new()
            };
            if let Some(cache) = memo.as_deref_mut() {
                let mut hit = None;
                if let Some(entries) = cache.nodes.get(&id) {
                    for (i, entry) in entries.iter().enumerate() {
                        work.charge(1)?;
                        if Arc::ptr_eq(old, &entry.before)
                            && entry.deps == deps
                            && entry.ops.get(&id) == Some(op)
                        {
                            hit = Some((i, entry));
                            break;
                        }
                    }
                }
                if let Some((i, entry)) = hit {
                    work.charge(
                        entry
                            .delta
                            .len()
                            .saturating_add(entry.debt.as_ref().map_or(0, |d| d.len())),
                    )?;
                    work.insert_replay_map1257(&mut next.states, id, entry.after.clone())?;
                    hot_insert1245(&mut deltas, id, entry.delta.clone(), work)?;
                    if let Some(debt) = &entry.debt {
                        hot_insert1245(&mut debt_changes, id, debt.clone(), work)?;
                    }
                    hot_insert1245(&mut tokens, id, i, work)?;
                    cache.reused += 1;
                    let bytes = rank_layout1240::<(NodeId, usize)>(deps.capacity())?;
                    drop(deps);
                    work.release_message1244(bytes);
                    continue;
                }
            }
            let header = rank_arc_layout1240::<ObservedState1282>()?;
            work.reserve_message1244(header)?;
            let mut state = old.state.clone();
            let mut captured_delta1643 = None;
            let wanted = match op {
                Op::Scan(rel) => {
                    let mut wanted = Desired::new();
                    let mut apply = |handle,
                                     before: Option<&Row>,
                                     after: Option<ScanAfter1504<'_>>|
                     -> Result<(), RelQueryError> {
                        work.charge(1)?;
                        if let Some(row) = before {
                            work.measure_payload_row(row);
                        }
                        if let Some(row) = after.as_ref() {
                            work.measure_payload_row(row.values());
                        }
                        let probe = Derivation1105::Scan(id, handle);
                        let existing = old.output.ids.get(&probe);
                        let key = if let Some(entry) = existing {
                            entry.identity.clone()
                        } else {
                            own_identity1291(work, probe)?
                        };
                        let same = match (existing, before) {
                            (None, None) => true,
                            (Some(entry), Some(old)) => work.raw_rows_equal1262(&entry.row, old)?,
                            _ => false,
                        };
                        if !same || wanted.contains_key(&key) {
                            return Err(invalid());
                        }
                        let after = if let Some(row) = after {
                            let order = if let Some(entry) = existing {
                                entry.order.clone()
                            } else {
                                let ordinal = state.scan_frontier;
                                state.scan_frontier = ordinal
                                    .checked_add(1)
                                    .ok_or(RelQueryError::DerivedIdentityExhausted)?;
                                own_order1295(work, OccurrenceOrder1105::Source(ordinal))?
                            };
                            Some(Entry {
                                identity: key.clone(),
                                order,
                                row: row.retain(work)?,
                            })
                        } else {
                            None
                        };
                        wanted.insert(key, after, work)?;
                        Ok(())
                    };
                    match inputs {
                        ScanInputs1504::Captured(rows) => {
                            captured_delta1643 = Some(state.output.admit_captured_scan1643(
                                id,
                                rows.get(rel).map(Vec::as_slice).unwrap_or_default(),
                                &mut state.scan_frontier,
                                work,
                            )?);
                        }
                        ScanInputs1504::Signed(changes) => {
                            for ch in changes.get(rel).map(Vec::as_slice).unwrap_or_default() {
                                apply(
                                    ch.handle,
                                    ch.before.as_ref(),
                                    ch.after.as_ref().map(ScanAfter1504::Borrowed),
                                )?;
                            }
                        }
                    }
                    wanted
                }
                Op::Linear(c, linear, q) => {
                    let source = deltas.get(c).ok_or_else(invalid)?;
                    work.with_message1244(
                        rank_layout1240::<OccurrenceChange1105>(source.len())?,
                        |work| {
                            let mut delta = Vec::with_capacity(source.len());
                            for ch in source.iter() {
                                work.charge(1)?;
                                delta.push(OccurrenceChange1105 {
                                    before: ch
                                        .before
                                        .as_ref()
                                        .map(|e| linear.entry(e, ctx, reg, work))
                                        .transpose()?
                                        .flatten(),
                                    after: ch
                                        .after
                                        .as_ref()
                                        .map(|e| linear.entry(e, ctx, reg, work))
                                        .transpose()?
                                        .flatten(),
                                });
                            }
                            if let Some(spec) = q {
                                quotient(&mut state, id, &delta, spec, ctx, reg, work)
                            } else {
                                desires(&delta, work)
                            }
                        },
                    )?
                }
                Op::Union(a, b, q, projection) => {
                    let count = hot_add1245(
                        deltas.get(a).ok_or_else(invalid)?.len(),
                        deltas.get(b).ok_or_else(invalid)?.len(),
                    )?;
                    work.with_message1244(
                        rank_layout1240::<OccurrenceChange1105>(count)?,
                        |work| {
                            let mut delta = Vec::with_capacity(count);
                            for (child, side) in [(*a, false), (*b, true)] {
                                for ch in deltas.get(&child).ok_or_else(invalid)?.iter() {
                                    work.charge(1)?;
                                    let mut project = |e: &Entry| -> Result<Entry, RelQueryError> {
                                        let mut e = branch(id, side, e, work)?;
                                        if let Some(cols) = projection {
                                            let value = e
                                                .row
                                                .get(cols[usize::from(side)])
                                                .cloned()
                                                .ok_or_else(invalid)?;
                                            e.row = scalar_row1260(work, value)?;
                                        }
                                        Ok(e)
                                    };
                                    let before =
                                        ch.before.as_ref().map(&mut project).transpose()?;
                                    let after = ch.after.as_ref().map(project).transpose()?;
                                    delta.push(OccurrenceChange1105 { before, after });
                                }
                            }
                            if let Some(spec) = q {
                                quotient(&mut state, id, &delta, spec, ctx, reg, work)
                            } else {
                                desires(&delta, work)
                            }
                        },
                    )?
                }
                Op::Join(a, b, lk, rk) => join(
                    &mut state,
                    id,
                    deltas.get(a).ok_or_else(invalid)?,
                    deltas.get(b).ok_or_else(invalid)?,
                    lk,
                    rk,
                    ctx,
                    reg,
                    work,
                )?,
                Op::CountJoin(inputs, sum) => count_join1108(
                    count_join_owner1248(&mut state.count_join, inputs.len(), work)?,
                    id,
                    inputs,
                    *sum,
                    &deltas,
                    ctx,
                    reg,
                    work,
                )?,
                Op::TreeJoin(spec) => tree_join1214(
                    tree_join_owner1248(&mut state.tree_join, spec, work)?,
                    id,
                    spec,
                    &deltas,
                    ctx,
                    reg,
                    work,
                )?,
                Op::TreeProject(spec, output) => {
                    let mut changed = Vec::new();
                    let wanted = tree_group1216(
                        &mut state.tree_group,
                        id,
                        spec,
                        *output,
                        &deltas,
                        ctx,
                        reg,
                        work,
                        &mut changed,
                    )?;
                    if matches!(
                        output,
                        ProjectedOutput1217::Debt | ProjectedOutput1217::Rank
                    ) {
                        work.reserve_message1244(rank_arc_layout1240::<Vec<CanonicalRowKey>>()?)?;
                        hot_insert1245(&mut debt_changes, id, share(changed), work)?;
                    }
                    wanted
                }
                Op::DebtBinary(a, b, spec, projected, subtract, rank) => {
                    if *rank {
                        if !projected[0] {
                            release_private1247(
                                state.left.apply(
                                    deltas.get(a).ok_or_else(invalid)?,
                                    spec,
                                    ctx,
                                    reg,
                                    work,
                                )?,
                                work,
                            );
                        }
                        if !*subtract && !projected[1] {
                            release_private1247(
                                state.right.apply(
                                    deltas.get(b).ok_or_else(invalid)?,
                                    spec,
                                    ctx,
                                    reg,
                                    work,
                                )?,
                                work,
                            );
                        }
                    }
                    let changed = work.with_hot_message_owner1245(|work| {
                        debt_binary1221(
                            debt_owner1246(&mut state.debt, work)?,
                            [*a, *b],
                            spec,
                            *projected,
                            *subtract,
                            *rank,
                            &deltas,
                            &debt_changes,
                            &next.states,
                            ctx,
                            reg,
                            work,
                        )
                    })?;
                    hot_insert1245(&mut debt_changes, id, share(changed), work)?;
                    Desired::new()
                }
                Op::DebtAnti(a, b, column, right, rank) => {
                    let changed = work.with_hot_message_owner1245(|work| {
                        debt_anti1232(
                            &mut state,
                            next.states
                                .get(a)
                                .map(|state| state.payload())
                                .ok_or_else(invalid)?,
                            *column,
                            right,
                            *rank,
                            debt_changes.get(a).ok_or_else(invalid)?,
                            deltas.get(b).ok_or_else(invalid)?,
                            ctx,
                            reg,
                            work,
                        )
                    })?;
                    hot_insert1245(&mut debt_changes, id, share(changed), work)?;
                    Desired::new()
                }
                Op::DebtProject(c, columns, rank) => {
                    let changed = work.with_hot_message_owner1245(|work| {
                        debt_project1221(
                            debt_owner1246(&mut state.debt, work)?,
                            columns,
                            *rank,
                            debt_changes.get(c).ok_or_else(invalid)?,
                            self.states.get(c).map(|state| state.payload()),
                            next.states
                                .get(c)
                                .map(|state| state.payload())
                                .ok_or_else(invalid)?,
                            work,
                        )
                    })?;
                    hot_insert1245(&mut debt_changes, id, share(changed), work)?;
                    Desired::new()
                }
                Op::GroupJoin(a, b, lk, rk, spec) => group_join1111(
                    group_join_owner1249(&mut state.group_join, work)?,
                    id,
                    deltas.get(a).ok_or_else(invalid)?,
                    deltas.get(b).ok_or_else(invalid)?,
                    lk,
                    rk,
                    spec,
                    ctx,
                    reg,
                    work,
                )?,
                Op::Blocker(a, b, lk, right) => {
                    if rank_owner1231(self.ops.get(a)) {
                        if !matches!(right, BlockerRight1220::Debt) {
                            return Err(invalid());
                        }
                        tree_rank_blocker1230(
                            &mut state,
                            &self.ops,
                            *a,
                            *b,
                            &debt_changes,
                            &next.states,
                            lk,
                            ctx,
                            reg,
                            work,
                        )?
                    } else {
                        let right = match right {
                            BlockerRight1220::Occurrences(rk, anti) => {
                                BlockerInput1220::Occurrences(
                                    deltas.get(b).ok_or_else(invalid)?,
                                    rk,
                                    *anti,
                                )
                            }
                            BlockerRight1220::Debt => BlockerInput1220::Debt {
                                changed: debt_changes.get(b).ok_or_else(invalid)?,
                                old: self.states.get(b).map(|state| state.payload()),
                                new: next
                                    .states
                                    .get(b)
                                    .map(|state| state.payload())
                                    .ok_or_else(invalid)?,
                            },
                        };
                        blocker(
                            &mut state,
                            deltas.get(a).ok_or_else(invalid)?,
                            lk,
                            right,
                            ctx,
                            reg,
                            work,
                        )?
                    }
                }
                Op::Group(c, cols, spec, agg) => group(
                    &mut state,
                    id,
                    deltas.get(c).ok_or_else(invalid)?,
                    cols,
                    spec,
                    agg,
                    ctx,
                    reg,
                    work,
                )?,
                Op::Top(c, col, ord, dir, k) => top(
                    &mut state,
                    deltas.get(c).ok_or_else(invalid)?,
                    *col,
                    *ord,
                    *dir,
                    *k,
                    ctx,
                    reg,
                    work,
                )?,
            };
            work.reserve_message1244(rank_arc_layout1240::<Delta>()?)?;
            let delta = share(match captured_delta1643 {
                Some(delta) => delta,
                None => state.output.apply(wanted, work)?,
            });
            let state = Arc::new(ObservedState1282 {
                state,
                _charge: allocator.charge_header(header),
            });
            if let Some(cache) = memo.as_deref_mut() {
                let debt = debt_changes.get(&id);
                work.charge(delta.len().saturating_add(debt.map_or(0, |d| d.len())))?;
                if !cache.nodes.contains_key(&id) {
                    hot_insert1245(&mut cache.nodes, id, Vec::new(), work)?;
                }
                let entries = hot_mut1245(&mut cache.nodes, &id, work)?;
                hot_insert1245(&mut tokens, id, entries.len(), work)?;
                push_vec1247(
                    entries,
                    ForestNode1232 {
                        ops: self.ops.clone(),
                        before: old.clone(),
                        after: state.clone(),
                        deps,
                        delta: delta.clone(),
                        debt: debt.cloned(),
                    },
                    work,
                )?;
            }
            work.insert_replay_map1257(&mut next.states, id, state)?;
            hot_insert1245(&mut deltas, id, delta, work)?;
        }
        let root = self.program.physical_program().execution_graph().root();
        let delta = deltas.get(&root).ok_or_else(invalid)?.clone();
        let mut retired = 0usize;
        for value in deltas.values() {
            if Arc::strong_count(value) == 1 {
                retired = hot_add1245(
                    retired,
                    hot_add1245(
                        rank_arc_layout1240::<Delta>()?,
                        rank_layout1240::<OccurrenceChange1105>(value.capacity())?,
                    )?,
                )?;
            }
        }
        release_private1247(deltas, work);
        work.release_message1244(retired);
        let mut retired_debt = 0usize;
        for value in debt_changes.values() {
            if Arc::strong_count(value) == 1 {
                retired_debt = hot_add1245(
                    retired_debt,
                    hot_add1245(
                        rank_arc_layout1240::<Vec<CanonicalRowKey>>()?,
                        rank_layout1240::<CanonicalRowKey>(value.capacity())?,
                    )?,
                )?;
            }
        }
        release_private1247(debt_changes, work);
        work.release_message1244(retired_debt);
        release_private1247(tokens, work);
        next.advance_placement1106(&delta, work)?;
        next.states.set_allocator1257(Default::default());
        Ok((next, delta))
    }
}

fn owned_delta1247(
    delta: Shared<Delta>,
    work: &mut OccurrenceWork1105,
) -> Result<Delta, RelQueryError> {
    match Arc::try_unwrap(delta) {
        Ok(delta) => {
            work.release_message1244(rank_arc_layout1240::<Delta>()?);
            Ok(delta)
        }
        Err(delta) => {
            work.reserve_message1244(rank_layout1240::<OccurrenceChange1105>(delta.len())?)?;
            Ok((*delta).clone())
        }
    }
}

#[cfg(test)]
mod cont1248_owner_retirement {
    use super::*;

    #[test]
    fn private_page_and_coefficient_reuse1248() {
        let mut work = OccurrenceWork1105::new(usize::MAX);
        let mut map = PersistentOrdMap::<u64, u64>::default();
        for round in 0..8 {
            for i in 0..1024 {
                let k = (i * 509) % 1024;
                assert!(
                    hot_insert1245(&mut map, k, round, &mut work)
                        .unwrap()
                        .is_none()
                );
                assert_eq!(work.message_live1244, map.estimated_heap_bytes());
            }
            for i in 0..1024 {
                let k = (i * 811) % 1024;
                assert_eq!(hot_remove1245(&mut map, &k, &mut work).unwrap(), round);
                assert_eq!(work.message_live1244, map.estimated_heap_bytes());
            }
            assert!(map.is_empty());
            assert_eq!(work.message_live1244, 0);
        }
        let page_peak = work.message_peak1244();
        let mut pinned = PersistentOrdMap::<u64, u64>::default();
        for i in 0..1024 {
            pinned.insert(i, i);
        }
        let mut successor = pinned.clone();
        let mut edit = OccurrenceWork1105::new(usize::MAX);
        for i in 0..1024 {
            assert_eq!(hot_remove1245(&mut successor, &i, &mut edit).unwrap(), i);
            assert_eq!(pinned.get(&i), Some(&i));
        }
        assert_eq!(pinned.len(), 1024);
        assert!(successor.is_empty());
        let mut sum = kernel_aggregate::ExactF64Sum::default();
        let mut independent = kernel_aggregate::ExactF64Sum::default();
        for _ in 0..64 {
            for (v, after) in [
                (1e-300, true),
                (1e300, true),
                (1e300, false),
                (1e-300, false),
                (-1e100, true),
                (1e200, true),
                (1e200, false),
                (-1e100, false),
            ] {
                hot_edit_sum1248(&mut sum, v, after, &mut work).unwrap();
                if after {
                    independent.add(v).unwrap();
                } else {
                    independent.remove(v).unwrap();
                }
                assert_eq!(sum, independent);
                assert_eq!(work.message_live1244, sum.limb_capacity1248() * 8);
            }
            assert_eq!(sum, Default::default());
            assert_eq!(work.message_live1244, 0);
        }
        let mut debt = DebtMap1221::default();
        let key = CanonicalRowKey::default();
        let amount = ExactNatural::from_shifted_u64(1, 1024);
        for _ in 0..64 {
            debt_edit1221(&mut debt, key.clone(), &amount, true, &mut work).unwrap();
            debt_edit1221(&mut debt, key.clone(), &amount, true, &mut work).unwrap();
            debt_edit1221(&mut debt, key.clone(), &amount, false, &mut work).unwrap();
            debt_edit1221(&mut debt, key.clone(), &amount, false, &mut work).unwrap();
            assert!(debt.is_empty());
            assert_eq!(work.message_live1244, 0);
        }
        println!(
            "CONT1248_RETIREMENT page_edits=16384 pinned_deletes=1024 sum_edits=512 debt_edits=256 page_peak={page_peak} live=0 PASS"
        );
    }
}

#[cfg(test)]
mod cont1252_shared_preview_budget {
    use super::*;
    use std::sync::{
        Barrier,
        atomic::{AtomicUsize, Ordering},
    };

    #[test]
    fn cont1252_exact_peak_and_last_owner() {
        let cap = 4096;
        let budget = Arc::new(CoveredPreviewBudget1252::new(cap));
        let work = || {
            OccurrenceWork1105::new(65536)
                .with_covered_scratch_limit1241(cap)
                .with_shared_preview_budget1252(Arc::clone(&budget))
        };
        let mut a = work();
        a.reserve_message1244(1024).unwrap();
        a.release_message1244(1024);
        assert_eq!(budget.reserved(), 1024);
        a.reserve_message1244(2048).unwrap();
        a.release_message1244(2048);
        let pin = Arc::new(a.into_shared_preview_reservation1252().unwrap());
        let same = Arc::clone(&pin);
        assert_eq!(budget.reserved(), 2048);
        let mut b = work();
        b.reserve_message1244(2048).unwrap();
        assert_eq!(budget.reserved(), cap);
        assert!(matches!(
            b.reserve_message1244(1),
            Err(RelQueryError::OccurrenceSharedBudgetBusy1252)
        ));
        assert_eq!(b.message_live1244, 2048);
        assert_eq!(budget.reserved(), cap);
        let mut local = work().with_covered_scratch_limit1241(1);
        assert!(matches!(
            local.reserve_message1244(2),
            Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)
        ));
        drop(local);
        drop(b);
        assert_eq!(budget.reserved(), 2048);
        drop(pin);
        assert_eq!(budget.reserved(), 2048);
        drop(same);
        assert_eq!(budget.reserved(), 0);
        let mut retry = work();
        retry.reserve_message1244(cap).unwrap();
        assert_eq!(budget.reserved(), cap);
        drop(retry);
        assert_eq!(budget.reserved(), 0);
        println!(
            "CONT1252_EXACT_PEAK cap={cap} one_short=true local_distinct=true last_arc=true retry=true live=0 PASS"
        );
    }

    #[test]
    fn cont1252_sixteen_concurrent_reservations() {
        let cap = 16 * 1024 * 1024;
        for workers in [1usize, 4, 16] {
            for round in 0..8 {
                let budget = Arc::new(CoveredPreviewBudget1252::new(cap));
                let before = Barrier::new(workers + 1);
                let held = Barrier::new(workers + 1);
                let release = Barrier::new(workers + 1);
                let successes = AtomicUsize::new(0);
                std::thread::scope(|scope| {
                    for _ in 0..workers {
                        let (budget, before, held, release, successes) =
                            (&budget, &before, &held, &release, &successes);
                        scope.spawn(move || {
                            let mut work = OccurrenceWork1105::new(65536)
                                .with_covered_scratch_limit1241(cap)
                                .with_shared_preview_budget1252(Arc::clone(budget));
                            before.wait();
                            match work.reserve_message1244(cap / 4) {
                                Ok(()) => {
                                    successes.fetch_add(1, Ordering::Relaxed);
                                }
                                Err(RelQueryError::OccurrenceSharedBudgetBusy1252) => {
                                    assert_eq!(work.message_live1244, 0)
                                }
                                other => panic!("unexpected reservation: {other:?}"),
                            }
                            held.wait();
                            release.wait();
                            drop(work);
                        });
                    }
                    before.wait();
                    held.wait();
                    let count = workers.min(4);
                    assert_eq!(successes.load(Ordering::Relaxed), count);
                    assert_eq!(budget.reserved(), count * (cap / 4));
                    release.wait();
                });
                assert_eq!(budget.reserved(), 0, "workers={workers} round={round}");
            }
            println!(
                "CONT1252_CONCURRENT_RESERVE workers={workers} rounds=8 admitted={} cap={cap} released=true PASS",
                workers.min(4)
            );
        }
    }
}

#[cfg(test)]
#[test]
fn cont1257_replay_backing_lifetime_and_escrow() {
    use kernel_persistent::AllocatedOrdMap1257;
    type Map = AllocatedOrdMap1257<u64, u64, ReplayBackingAllocation1257>;
    let cap = 16 * 1024 * 1024;
    let pool = Arc::new(CoveredPreviewBudget1252::new(cap));
    let mut work = OccurrenceWork1105::new(65536)
        .with_covered_scratch_limit1241(cap)
        .with_shared_preview_budget1252(pool.clone());
    let alloc = work.replay_backing_allocator1257().unwrap();
    let mut map = Map::new_in(alloc.clone());
    for i in 0..256 {
        work.insert_replay_map1257(&mut map, i, i * 3).unwrap();
    }
    let metadata = ReplayBackingFund1257::layout();
    assert_eq!(alloc.0.live1257(), metadata + map.estimated_heap_bytes());
    let escrow = Map::private_remove_layout_for_entries1256(256).unwrap()
        + RetirementBackingLoan1257::metadata_layout1257(1).unwrap();
    work.reserve_retirement_headroom1256(escrow).unwrap();
    let preview = work.into_shared_preview_reservation1252().unwrap();
    let mut pressure = OccurrenceWork1105::new(1).with_shared_preview_budget1252(pool.clone());
    pressure
        .reserve_plan_layout1253(cap - pool.reserved())
        .unwrap();
    let baseline = map.clone();
    let prepare = || {
        let loan = RetirementBackingLoan1257::new(1, std::iter::once((&preview, escrow))).unwrap();
        let a = loan.allocator();
        let mut next = map.clone();
        next.set_allocator1257(a.clone());
        let (next, old) = next.into_remove1085(&0);
        assert_eq!(old, Some(0));
        (next, loan)
    };
    let (cancelled, loan) = prepare();
    drop(cancelled);
    drop(loan);
    assert_eq!(pool.reserved(), cap);
    let (next, mut loan) = prepare();
    loan.commit();
    drop(loan);
    assert_eq!(pool.reserved(), cap);
    assert_eq!(baseline.len(), 256);
    assert_eq!(next.len(), 255);
    assert_eq!(next.get(&1), Some(&3));
    drop(pressure);
    drop(preview);
    drop(map);
    drop(alloc);
    let pinned = pool.reserved();
    assert!(pinned > next.estimated_heap_bytes());
    drop(baseline);
    let resident = pool.reserved();
    assert_eq!(resident, next.estimated_heap_bytes() + 2 * metadata);
    assert!(resident < pinned);
    drop(next);
    assert_eq!(pool.reserved(), 0);
    println!(
        "CONT1257_BACKING pinned={pinned} resident={resident} fund_metadata={metadata} exact_cap=true stale_repay=true last_pin=true PASS"
    );
}

#[cfg(test)]
#[test]
fn cont1258_retirement_loan_overlap_and_stale_donors() {
    use kernel_persistent::AllocatedOrdMap1257;
    use std::sync::Barrier;
    type Map = AllocatedOrdMap1257<u64, u64, ReplayBackingAllocation1257>;
    let cap = 16 * 1024 * 1024;
    let pool = Arc::new(CoveredPreviewBudget1252::new(cap));
    let escrow = 8192usize;
    let metadata = ReplayBackingFund1257::layout();
    let preview = |budget: &Arc<CoveredPreviewBudget1252>| {
        let mut work =
            OccurrenceWork1105::new(1).with_shared_preview_budget1252(Arc::clone(budget));
        drop(work.replay_backing_allocator1257().unwrap());
        work.reserve_retirement_headroom1256(escrow).unwrap();
        work.into_shared_preview_reservation1252().unwrap()
    };
    let donors = (0..256).map(|_| preview(&pool)).collect::<Vec<_>>();
    let foreign = Arc::new(CoveredPreviewBudget1252::new(cap));
    let foreign_donor = preview(&foreign);
    let initial = pool.reserved();
    assert_eq!(initial, 256 * (escrow + metadata));
    let mut pressure = OccurrenceWork1105::new(1).with_shared_preview_budget1252(pool.clone());
    pressure.reserve_plan_layout1253(cap - initial).unwrap();
    let form = || RetirementBackingLoan1257::new(donors.len(), donors.iter().map(|d| (d, escrow)));
    let loan = form().unwrap();
    assert_eq!(pool.reserved(), cap);
    assert!(form().is_err());
    assert_eq!(
        loan.fund.as_ref().unwrap().lock().escrow,
        RetirementBackingLoan1257::roster_layout1258(256).unwrap()
    );
    assert!(
        RetirementBackingLoan1257::new(
            2,
            [(&donors[0], escrow), (&foreign_donor, escrow)].into_iter()
        )
        .is_err()
    );
    drop(loan);
    assert_eq!(pool.reserved(), cap);
    // Late failure must repay already-lent first credit, including on unwind.
    assert!(
        RetirementBackingLoan1257::new(
            2,
            [(&donors[0], escrow), (&foreign_donor, escrow)].into_iter()
        )
        .is_err()
    );
    assert!(RetirementBackingLoan1257::new(2, std::iter::once((&donors[0], escrow))).is_err());
    let panic = std::panic::catch_unwind(|| {
        RetirementBackingLoan1257::new(
            2,
            std::iter::once((&donors[0], escrow))
                .chain(std::iter::from_fn(|| panic!("late donor failure"))),
        )
    });
    assert!(panic.is_err());
    assert_eq!(pool.reserved(), cap);
    for workers in [1, 4, 16] {
        let before = Barrier::new(workers);
        let held = Barrier::new(workers);
        let successes = std::sync::atomic::AtomicUsize::new(0);
        std::thread::scope(|scope| {
            for _ in 0..workers {
                let (before, held, successes, donor) = (&before, &held, &successes, &donors[0]);
                scope.spawn(move || {
                    before.wait();
                    let loan = RetirementBackingLoan1257::new(1, std::iter::once((donor, escrow)));
                    if loan.is_ok() {
                        successes.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    }
                    held.wait();
                    drop(loan);
                });
            }
        });
        assert_eq!(successes.load(std::sync::atomic::Ordering::Relaxed), 1);
        assert_eq!(pool.reserved(), cap);
    }
    let mut loan = form().unwrap();
    let alloc = loan.allocator();
    let mut map = Map::new_in(alloc.clone());
    map = map.into_insert1085(1, 2).0;
    let retained = map.estimated_heap_bytes() + metadata;
    drop(alloc);
    drop(donors);
    // Donor tokens can retire while a loan is alive. Their metadata remains
    // pinned by the roster, and no escrow byte becomes available prematurely.
    assert_eq!(pool.reserved(), cap);
    loan.commit();
    drop(loan);
    assert_eq!(pool.reserved(), cap - initial + retained);
    drop(pressure);
    assert_eq!(pool.reserved(), retained);
    assert_eq!(map.get(&1), Some(&2));
    drop(map);
    assert_eq!(pool.reserved(), 0);
    let donor = preview(&pool);
    let loan = RetirementBackingLoan1257::new(1, std::iter::once((&donor, escrow))).unwrap();
    drop(donor);
    assert_eq!(pool.reserved(), escrow + metadata);
    drop(loan);
    assert_eq!(pool.reserved(), 0);
    drop(foreign_donor);
    assert_eq!(foreign.reserved(), 0);
    println!(
        "CONT1258_LOAN cap={cap} donors=256 escrow={escrow} roster={} resident={retained} competitors=1/4/16 foreign=true unwind=true stale_commit=true stale_cancel=true released=true PASS",
        RetirementBackingLoan1257::roster_layout1258(256).unwrap()
    );
}

#[cfg(test)]
#[test]
fn cont1260_row_backing_exact_overlap_and_last_owner() {
    let source = vec![Value::Text("x".repeat(300 * 1024).into()), Value::I64(19)];
    let header = std::alloc::Layout::new::<[usize; 2]>()
        .extend(std::alloc::Layout::new::<ObservedOccurrenceRow1260>())
        .unwrap()
        .0
        .pad_to_align()
        .size();
    let expected = header
        + 2 * std::mem::size_of::<Value>()
        + OccurrenceWork1105::replay_backing_fund_layout1259();
    let pool = Arc::new(CoveredPreviewBudget1252::new(2 * expected - 1));
    let reserve = |limit| {
        OccurrenceWork1105::new(0)
            .with_covered_scratch_limit1241(limit)
            .with_shared_preview_budget1252(Arc::clone(&pool))
    };
    let mut short = reserve(expected - 1);
    assert!(matches!(
        projected_row1260(&mut short, &source, &[1, 0]),
        Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)
    ));
    drop(short);
    assert_eq!(pool.reserved(), 0);
    let mut work = reserve(expected);
    let row = projected_row1260(&mut work, &source, &[1, 0]).unwrap();
    let Value::Text(orig) = &source[0] else {
        panic!()
    };
    let Value::Text(copied) = &row[1] else {
        panic!()
    };
    assert_eq!(orig.as_ptr(), copied.as_ptr());
    assert_eq!(row[0], source[1]);
    let pin = row.clone();
    assert!(Arc::ptr_eq(&pin.0, &row.0));
    assert_eq!(pool.reserved(), expected);
    drop(work);
    drop(row);
    assert_eq!(pool.reserved(), expected);
    let mut other = reserve(expected);
    assert!(matches!(
        projected_row1260(&mut other, &source, &[1, 0]),
        Err(RelQueryError::OccurrenceSharedBudgetBusy1252)
    ));
    drop(other);
    assert_eq!(pool.reserved(), expected);
    drop(pin);
    assert_eq!(pool.reserved(), 0);
    let mut retry = reserve(expected);
    let newer = projected_row1260(&mut retry, &source, &[1, 0]).unwrap();
    assert_eq!(pool.reserved(), expected);
    assert_eq!(newer.as_ref(), &vec![source[1].clone(), source[0].clone()]);
    drop(newer);
    drop(retry);
    assert_eq!(pool.reserved(), 0);
    println!(
        "CONT1260_ROW_OWNER requested={expected} source_text=307200 short=true shared_busy=true pinned=true last_release=true PASS"
    );
}

#[cfg(test)]
#[test]
fn cont1261_bounded_structural_entry_reuse() {
    use kernel_schema::{Schema, SemanticEnvironment, StructuralEquivalenceDef};
    use kernel_semantics::{EquivalenceModule, SchemaAuthority, SemanticError};
    use kernel_types::{SchemaRevisionId, SemanticEnvId};
    let (active, option, var) = (SemanticId::new(1), SemanticId::new(2), SemanticId::new(3));
    let mut schema = Schema::new(SchemaRevisionId::new(1));
    schema
        .define_structural_equivalence(active, StructuralEquivalenceDef::Mu { body: option })
        .unwrap();
    schema
        .define_structural_equivalence(option, StructuralEquivalenceDef::Option { inner: var })
        .unwrap();
    schema
        .define_structural_equivalence(var, StructuralEquivalenceDef::Var { binder: active })
        .unwrap();
    let context = Arc::new(SemanticContext {
        schema,
        environment: SemanticEnvironment::new(SemanticEnvId::new(1)),
    });
    let mut reg = SemanticRegistry::default();
    let binding = SchemaAuthority::certify(&context, &reg).unwrap();
    let mut value = Value::Option(None);
    for _ in 0..16 {
        value = Value::Option(Some(kernel_model::PayloadBox::new(value)));
    }
    // Root Mu, body Option, Var, and one Var-binder comparison = 4;
    // 17 levels x Mu/Option, plus 16 intermediate Vars = 50 dispatches.
    let standard = reg
        .canonical_equivalence_key(&context, active, &value)
        .unwrap();
    let (proof, validation) = reg
        .verify_equivalence_entry1261(Arc::clone(&context), active, 4)
        .unwrap();
    assert_eq!(validation, 4);
    assert!(matches!(
        reg.verify_equivalence_entry1261(Arc::clone(&context), active, 3),
        Err(SemanticError::CanonicalWorkBudgetExceeded1261)
    ));
    assert!(matches!(
        reg.verify_equivalence_entry1261(Arc::clone(&context), option, 4),
        Err(SemanticError::FreeStructuralRecursion(_))
    ));
    assert_eq!(
        proof.canonical_key(&reg, &value, 50).unwrap(),
        (standard.clone(), 50)
    );
    assert!(matches!(
        proof.canonical_key(&reg, &value, 49),
        Err(SemanticError::CanonicalWorkBudgetExceeded1261)
    ));
    let run = |cap| {
        let mut work = OccurrenceWork1105::new(cap);
        work.begin_semantic_entries1261(&binding, &reg);
        work
    };
    let mut work = run(4);
    for _ in 0..5 {
        assert_eq!(
            work.eq_key1242(binding.context(), &reg, active, &value)
                .unwrap(),
            standard
        );
    }
    assert_eq!(work.validation_visits1261, 4);
    assert_eq!(work.canonical_key_work1261, 250);
    assert_eq!(work.remaining(), 0);
    let mut short = run(3);
    assert!(matches!(
        short.eq_key1242(binding.context(), &reg, active, &value),
        Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)
    ));
    let envelope = kernel_semantics::canonical_key_events_bound1261(&value, 3).unwrap();
    assert_eq!(envelope, 17 * 4);
    assert!(envelope >= 50);
    // A changed registry can't use the earlier exact certificate.
    reg.install_equivalence(EquivalenceModule::BoolExact);
    assert!(matches!(
        proof.canonical_key(&reg, &value, 50),
        Err(SemanticError::ImplementationContractMismatch)
    ));
    println!(
        "CONT1261_CHECKED_EQ validation=4 visits=250 calls=5 exact=true one_short=true free_var_rejected=true epoch_rejected=true PASS"
    );
}

#[cfg(test)]
#[test]
fn cont1262_signed_raw_comparison_text_admission() {
    use kernel_schema::{RelationDef, ScalarType, Schema, SemanticEnvironment, TypeExpr};
    use kernel_types::{SchemaRevisionId, SemanticEnvId};
    let (table, eq) = (SemanticId::new(1), SemanticId::new(2));
    let mut reg = SemanticRegistry::default();
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1));
    environment.pin_module(
        eq,
        reg.install_equivalence(kernel_semantics::EquivalenceModule::TextExact),
    );
    let mut schema = Schema::new(SchemaRevisionId::new(1));
    schema
        .define_relation(RelationDef {
            id: table,
            columns: vec![TypeExpr::Scalar(ScalarType::Text)],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![eq],
            },
        })
        .unwrap();
    let context = SemanticContext {
        schema,
        environment,
    };
    let plan =
        Arc::new(RelDifferentialProgram::compile(&RelExpr::Scan(table), &context, &reg).unwrap());
    let h = StableRowHandle {
        slot: 0,
        generation: 0,
    };
    let bytes = 300 * 1024;
    let input = |ch: char| vec![Value::Text(ch.to_string().repeat(bytes).into())];
    let baseline = input('r');
    let original = BTreeMap::from([(table, vec![(h, baseline.clone())])]);
    let graph = OrderedOccurrenceGraph1105::build(
        plan,
        &original,
        &reg,
        &mut OccurrenceWork1105::new(1024),
    )
    .unwrap()
    .unwrap();
    let old_representative = input('r');
    let Value::Text(orig) = &baseline[0] else {
        panic!()
    };
    let Value::Text(old) = &old_representative[0] else {
        panic!()
    };
    assert_ne!(
        orig.as_ptr(),
        old.as_ptr(),
        "actual distinct buffers must compare"
    );
    let new = vec![Value::Text("shorter".into())];
    let change = |before| {
        PersistentOrdMap::from_iter([(
            table,
            vec![ScanOccurrenceChange1105 {
                handle: h,
                before: Some(before),
                after: Some(new.clone()),
            }],
        )])
    };
    let meter = |cap| OccurrenceWork1105::new(1024).with_raw_text_limit1262(cap);
    let mut short = meter(2 * bytes - 1);
    assert!(matches!(
        graph.advance(&change(old_representative.clone()), &reg, &mut short),
        Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)
    ));
    assert_eq!(
        short.raw_text_requested1262(),
        0,
        "one-short must not read payload"
    );
    assert_eq!(graph.occurrences().next().unwrap().row.as_ref(), &baseline);
    let mut exact = meter(2 * bytes);
    let (next, changes) = graph
        .advance(&change(old_representative), &reg, &mut exact)
        .unwrap();
    assert_eq!(exact.raw_text_requested1262(), 2 * bytes);
    assert_eq!(next.occurrences().next().unwrap().row.as_ref(), &new);
    assert_eq!(changes.len(), 1);
    let mut same_alloc = meter(0);
    assert!(
        graph
            .advance(&change(baseline.clone()), &reg, &mut same_alloc)
            .is_ok()
    );
    assert_eq!(
        same_alloc.raw_text_requested1262(),
        0,
        "shared source bytes need no compare"
    );
    let mut wrong = meter(2 * bytes);
    assert_eq!(
        graph
            .advance(&change(input('s')), &reg, &mut wrong)
            .unwrap_err(),
        RelQueryError::InconsistentIncrementalDelta
    );
    assert_eq!(wrong.raw_text_requested1262(), 2 * bytes);
    println!(
        "CONT1262_RAW_COMPARE bytes={} exact=true one_short=true shared_skip=true mismatched_source_rejected=true pinned=true PASS",
        2 * bytes
    );
}

#[cfg(test)]
#[test]
fn cont1505_captured_scan_owner_is_shared_across_real_query_roots() {
    use kernel_schema::{RelationDef, ScalarType, Schema, SemanticEnvironment, TypeExpr};
    use kernel_types::{SchemaRevisionId, SemanticEnvId};
    let (table, eq) = (SemanticId::new(1), SemanticId::new(2));
    let mut reg = SemanticRegistry::default();
    let mut env = SemanticEnvironment::new(SemanticEnvId::new(1));
    env.pin_module(
        eq,
        reg.install_equivalence(kernel_semantics::EquivalenceModule::TextExact),
    );
    let mut schema = Schema::new(SchemaRevisionId::new(1));
    schema
        .define_relation(RelationDef {
            id: table,
            columns: vec![TypeExpr::Scalar(ScalarType::Text)],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![eq],
            },
        })
        .unwrap();
    let context = SemanticContext {
        schema,
        environment: env,
    };
    let scan = RelExpr::Scan(table);
    let union = RelExpr::Union {
        left: Box::new(scan.clone()),
        right: Box::new(scan.clone()),
    };
    let scan = Arc::new(RelDifferentialProgram::compile(&scan, &context, &reg).unwrap());
    let union = Arc::new(RelDifferentialProgram::compile(&union, &context, &reg).unwrap());
    let source = (0..7)
        .map(|i| {
            (
                StableRowHandle {
                    slot: i,
                    generation: 0,
                },
                vec![Value::Text(format!("{i}{}", "é".repeat(150 * 1024)).into())],
            )
        })
        .collect::<Vec<_>>();
    let independent = source.iter().map(|(_, r)| r.clone()).collect::<Vec<_>>();
    let run = |cap| -> Result<usize, RelQueryError> {
        let pool = Arc::new(CoveredPreviewBudget1252::new(cap));
        let mut work = OccurrenceWork1105::new(8192)
            .with_covered_scratch_limit1241(cap)
            .with_shared_preview_budget1252(Arc::clone(&pool));
        let mut forest = OrderedOccurrenceForest1232::bootstrap(&context, &reg);
        forest.capture_initial_rows1241(table, source.len(), &mut work, |visit| {
            for (handle, row) in &source {
                visit(*handle, row)?;
            }
            Ok(())
        })?;
        let locator_bytes = std::alloc::Layout::array::<CapturedScanRow1504>(source.len())
            .unwrap()
            .size();
        assert_eq!(work.source_capture_live1255(), locator_bytes);
        let once = rank_arc_layout1240::<ObservedOccurrenceRow1260>().unwrap()
            + std::mem::size_of::<Value>();
        let captured = forest.captured.get(&table).unwrap();
        let wanted = captured.iter().map(|r| r.row.clone()).collect::<Vec<_>>();
        let prepared_scan =
            PreparedOrderedOccurrence1571::from_verified(Arc::clone(&scan))?.unwrap();
        let prepared_union =
            PreparedOrderedOccurrence1571::from_verified(Arc::clone(&union))?.unwrap();
        let owner_scan = Arc::as_ptr(&prepared_scan.ops) as usize;
        let owner_union = Arc::as_ptr(&prepared_union.ops) as usize;
        assert_ne!(owner_scan, owner_union);
        let counts = [(table, source.len())].into_iter().collect();
        assert_eq!(
            OrderedOccurrenceGraph1105::initial_work_bound(&scan, &counts)?,
            Some(prepared_scan.initial_work_bound(&counts)?)
        );
        assert_eq!(
            OrderedOccurrenceGraph1105::initial_work_bound(&union, &counts)?,
            Some(prepared_union.initial_work_bound(&counts)?)
        );
        let one = forest.build_admitted1571(prepared_scan, &mut work)?;
        let twice = forest.build_admitted1571(prepared_union, &mut work)?;
        assert_eq!(one.compilation_owner1231(), owner_scan);
        assert_eq!(twice.compilation_owner1231(), owner_union);
        let mut round = independent.clone();
        round.extend(independent.iter().cloned());
        assert_eq!(
            one.occurrences()
                .map(|r| r.row.as_ref().clone())
                .collect::<Vec<_>>(),
            independent
        );
        assert_eq!(
            twice
                .occurrences()
                .map(|r| r.row.as_ref().clone())
                .collect::<Vec<_>>(),
            round
        );
        for (i, entry) in one.occurrences().enumerate() {
            assert!(Arc::ptr_eq(&entry.row.0, &wanted[i].0));
        }
        for (i, entry) in twice.occurrences().enumerate() {
            assert!(Arc::ptr_eq(&entry.row.0, &wanted[i % wanted.len()].0));
        }
        let peak = work.covered_scratch_peak1241();
        drop(forest);
        drop(one);
        drop(work);
        drop(twice);
        let fund = OccurrenceWork1105::replay_backing_fund_layout1259();
        assert_eq!(pool.reserved(), once * source.len() + fund);
        drop(wanted);
        assert_eq!(pool.reserved(), 0);
        Ok(peak)
    };
    let peak = run(1 << 20).unwrap();
    assert_eq!(run(peak).unwrap(), peak);
    assert_eq!(
        run(peak - 1).unwrap_err(),
        RelQueryError::OccurrenceWorkBudgetExceeded1105
    );
    println!(
        "CONT1505_SCAN_OWNER_ALIAS rows=7 output_rows=7+14 requested_peak={peak} exact_owner=true last_release=true PASS"
    );
}

#[cfg(test)]
#[test]
fn cont1264_two_output_indices_keep_actual_backing_until_last_pin() {
    use kernel_schema::{RelationDef, ScalarType, Schema, SemanticEnvironment, TypeExpr};
    use kernel_types::{SchemaRevisionId, SemanticEnvId};
    let (table, eq) = (SemanticId::new(1), SemanticId::new(2));
    let mut reg = SemanticRegistry::default();
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1));
    environment.pin_module(
        eq,
        reg.install_equivalence(kernel_semantics::EquivalenceModule::I64Exact),
    );
    let mut schema = Schema::new(SchemaRevisionId::new(1));
    schema
        .define_relation(RelationDef {
            id: table,
            columns: vec![TypeExpr::Scalar(ScalarType::I64)],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![eq],
            },
        })
        .unwrap();
    let context = SemanticContext {
        schema,
        environment,
    };
    let plan =
        Arc::new(RelDifferentialProgram::compile(&RelExpr::Scan(table), &context, &reg).unwrap());
    let h = |slot| StableRowHandle {
        slot,
        generation: 0,
    };
    let row = |i| vec![Value::I64(i)];
    let original = BTreeMap::from([(table, vec![(h(0), row(10)), (h(1), row(20))])]);
    let graph = OrderedOccurrenceGraph1105::build(
        plan,
        &original,
        &reg,
        &mut OccurrenceWork1105::new(1024),
    )
    .unwrap()
    .unwrap();
    let effect = PersistentOrdMap::from_iter([(
        table,
        vec![ScanOccurrenceChange1105 {
            handle: h(2),
            before: None,
            after: Some(row(30)),
        }],
    )]);
    let pool = Arc::new(CoveredPreviewBudget1252::new(1 << 20));
    let mut work = OccurrenceWork1105::new(1024).with_shared_preview_budget1252(Arc::clone(&pool));
    let (next, delta) = graph.advance(&effect, &reg, &mut work).unwrap();
    let root = next.root();
    assert_eq!(delta.len(), 1);
    assert_eq!(root.ids.structural_node_count(), 1);
    assert_eq!(root.order.structural_node_count(), 1);
    assert!(!root.ids.shares_root_with(&graph.root().ids));
    assert!(!root.order.shares_root_with(&graph.root().order));
    let idx_bytes = root.ids.estimated_heap_bytes() + root.order.estimated_heap_bytes();
    let row_bytes =
        rank_arc_layout1240::<ObservedOccurrenceRow1260>().unwrap() + std::mem::size_of::<Value>();
    let graph_bytes = next.changed_single_leaf_graph_layout1282(&graph).unwrap();
    assert_eq!(
        graph_bytes,
        idx_bytes
            + next.states.estimated_heap_bytes()
            + next.placement.estimated_heap_bytes()
            + rank_arc_layout1240::<ObservedState1282>().unwrap()
    );
    let id_bytes = rank_arc_layout1240::<ObservedDerivation1291>().unwrap();
    let order_bytes = rank_arc_layout1240::<ObservedOrder1295>().unwrap();
    let want = graph_bytes
        + row_bytes
        + id_bytes
        + order_bytes
        + OccurrenceWork1105::replay_backing_fund_layout1259();
    assert!(pool.reserved() > want);
    let pin = next.clone();
    drop(delta);
    drop(work);
    drop(next);
    assert_eq!(
        pool.reserved(),
        want,
        "expected two output leaves, state/placement tables and node, one row, one identity and one fund header"
    );
    assert_eq!(
        pin.occurrences()
            .map(|e| e.row.as_ref().clone())
            .collect::<Vec<_>>(),
        [row(10), row(20), row(30)]
    );
    assert_eq!(
        graph
            .occurrences()
            .map(|e| e.row.as_ref().clone())
            .collect::<Vec<_>>(),
        [row(10), row(20)]
    );
    drop(pin);
    assert_eq!(pool.reserved(), 0);
    println!(
        "CONT1264_OUTPUT_BACKING leaves={idx_bytes} graph={graph_bytes} row={row_bytes} identity={id_bytes} order={order_bytes} retained={want} independently_counted=true old_snapshot=true last_release=true PASS"
    );
}

#[test]
fn cont1288_large_primitive_predicate_checks_text_before_read() {
    use kernel_schema::{Schema, SemanticContext, SemanticEnvironment};
    use kernel_types::{SchemaRevisionId, SemanticEnvId};
    let (eq, ord) = (SemanticId::new(1), SemanticId::new(2));
    let mut reg = SemanticRegistry::default();
    let mut env = SemanticEnvironment::new(SemanticEnvId::new(1));
    env.pin_module(
        eq,
        reg.install_equivalence(kernel_semantics::EquivalenceModule::TextAsciiCaseInsensitive),
    );
    env.pin_module(
        ord,
        reg.install_ordering(kernel_semantics::OrderingModule::TextAsciiCaseInsensitiveThenBinary),
    );
    let ctx = SemanticContext {
        schema: Schema::new(SchemaRevisionId::new(1)),
        environment: env,
    };
    let len = 300 * 1024usize;
    let (a, b) = (
        Value::Text("A".repeat(len).into()),
        Value::Text("a".repeat(len).into()),
    );
    let make = |bytes| {
        let mut work = OccurrenceWork1105::new(1).with_covered_scratch_limit1241(0);
        work.predicate_text_remaining1288 = bytes;
        work
    };
    let equal = LinearIslandPredicate::EqConst {
        source_column: 0,
        value: b.clone(),
        equivalence: eq,
    };
    let compare = LinearIslandPredicate::OrderConst {
        source_column: 0,
        value: b,
        ordering: ord,
        comparison: crate::OrderComparison::Less,
    };
    let mut short = make(2 * len - 1);
    assert_eq!(
        short.predicate1242(&equal, &[a.clone()], &ctx, &reg),
        Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)
    );
    assert_eq!(short.predicate_text_requested1288, 0);
    let mut exact = make(2 * len);
    assert!(
        exact
            .predicate1242(&equal, &[a.clone()], &ctx, &reg)
            .unwrap()
    );
    assert_eq!(exact.predicate_text_requested1288, 2 * len);
    let mut second_short = make(4 * len - 1);
    assert!(
        second_short
            .predicate1242(&compare, &[a.clone()], &ctx, &reg)
            .is_err()
    );
    assert_eq!(second_short.predicate_text_requested1288, 2 * len);
    let mut second_exact = make(4 * len);
    assert!(
        second_exact
            .predicate1242(&compare, &[a.clone()], &ctx, &reg)
            .unwrap()
    );
    assert_eq!(second_exact.predicate_text_requested1288, 4 * len);
    let same = LinearIslandPredicate::EqConst {
        source_column: 0,
        value: a.clone(),
        equivalence: eq,
    };
    assert!(make(0).predicate1242(&same, &[a], &ctx, &reg).unwrap());
    assert_eq!(second_exact.covered_scratch_peak1241(), 0);
    println!(
        "CONT1288_TEXT_PREDICATE first_pass={} tied_binary={} short_guard=true shared_skip=true scratch=0 PASS",
        2 * len,
        4 * len
    );
}

#[test]
fn cont1293_structural_order_finite_measure_has_checked_hot_comparisons() {
    use kernel_schema::{Schema, SemanticContext, SemanticEnvironment, StructuralOrderingDef};
    use kernel_types::{SchemaRevisionId, SemanticEnvId};
    let (binary, tie, set, eq) = (
        SemanticId::new(1),
        SemanticId::new(2),
        SemanticId::new(3),
        SemanticId::new(4),
    );
    let mut reg = SemanticRegistry::default();
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1));
    environment.pin_module(
        binary,
        reg.install_ordering(kernel_semantics::OrderingModule::TextBinary),
    );
    environment.pin_module(
        tie,
        reg.install_ordering(kernel_semantics::OrderingModule::TextAsciiCaseInsensitiveThenBinary),
    );
    environment.pin_module(
        eq,
        reg.install_equivalence(kernel_semantics::EquivalenceModule::TextExact),
    );
    let mut schema = Schema::new(SchemaRevisionId::new(1));
    schema
        .define_structural_ordering(set, StructuralOrderingDef::Set { element: tie })
        .unwrap();
    let ctx = SemanticContext {
        schema,
        environment,
    };
    let len = 300 * 1024usize;
    let a = "A".repeat(len);
    let b = "a".repeat(len);
    let value = Value::Set {
        equivalence: eq,
        elements: vec![
            Value::Text(a.as_str().into()),
            Value::Text(b.as_str().into()),
        ]
        .into(),
    };
    let raw = reg.canonical_order_key(&ctx, set, &value).unwrap();
    let mut work = OccurrenceWork1105::new(1);
    let hot = work.order_key1242(&ctx, &reg, set, &value).unwrap();
    assert_eq!(hot, raw);
    let meter_limit = work.canonical_key_work1261;
    let (again, measured) = reg
        .canonical_order_key_typed1293(&ctx, set, &value, meter_limit)
        .unwrap();
    assert_eq!(again, raw);
    assert_eq!(measured.key_units1261(), meter_limit);
    assert_eq!(measured.key_dispatches, 3);
    assert!(measured.comparison_calls1261 > 0);
    assert_eq!(
        measured.comparison_bytes1274,
        measured.comparison_calls1261 * 4 * len
    );
    // The independently typed comparator is still exactly measured above.
    // The new backing classifier separately requests one raw scan of each
    // of the two shared source text owners before admitting allocation.
    let classifier_bytes = 2 * len;
    assert_eq!(
        work.canonical_text_requested1274,
        measured.comparison_bytes1274 + classifier_bytes
    );
    assert!(matches!(
        reg.canonical_order_key_typed1293(&ctx, set, &value, meter_limit - 1),
        Err(kernel_semantics::SemanticError::CanonicalWorkBudgetExceeded1261)
    ));
    println!(
        "CONT1293_TYPED_ORDER dispatches={} comparisons={} atoms={} text_bytes={} hot_cold_equal=true exact_one_short=true PASS",
        measured.key_dispatches,
        measured.comparison_calls1261,
        measured.comparison_atoms1274,
        measured.comparison_bytes1274
    );
}

#[test]
fn cont1301_actual_canonical_tuple_survives_accepted_preview_while_physically_pinned() {
    use kernel_schema::{Schema, SemanticContext, SemanticEnvironment};
    use kernel_types::{SchemaRevisionId, SemanticEnvId};
    let eq = SemanticId::new(1);
    let mut reg = SemanticRegistry::default();
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1));
    environment.pin_module(
        eq,
        reg.install_equivalence(kernel_semantics::EquivalenceModule::TextExact),
    );
    let ctx = SemanticContext {
        schema: Schema::new(SchemaRevisionId::new(1)),
        environment,
    };
    let value = Value::Text("A".repeat(300 * 1024).into());
    let row = vec![value.clone(), value];
    let spec = KeySpec::Row(vec![eq, eq]);
    let tuple = CanonicalRowKey::observed_requested_layout1301(2).unwrap();
    let fund = OccurrenceWork1105::replay_backing_fund_layout1259();
    let limit = tuple + fund;
    let pool = Arc::new(CoveredPreviewBudget1252::new(limit));
    let mut work = OccurrenceWork1105::new(1)
        .with_covered_scratch_limit1241(limit)
        .with_shared_preview_budget1252(Arc::clone(&pool));
    let key = spec.key(&row, &ctx, &reg, &mut work).unwrap();
    assert_eq!(work.covered_scratch_peak1241(), limit);
    let pinned = key.clone();
    assert!(pinned.ptr_eq(&key));
    drop(key);
    drop(work);
    drop(row);
    assert_eq!(
        pool.reserved(),
        limit,
        "actual tuple plus fund only, source Text is borrowed"
    );
    assert_eq!(pinned.len(), 2);
    drop(pinned);
    assert_eq!(pool.reserved(), 0);
    let short = Arc::new(CoveredPreviewBudget1252::new(limit - 1));
    let mut reject = OccurrenceWork1105::new(1)
        .with_covered_scratch_limit1241(limit - 1)
        .with_shared_preview_budget1252(Arc::clone(&short));
    assert!(matches!(
        spec.key(&vec![Value::Text("x".into()); 2], &ctx, &reg, &mut reject),
        Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)
    ));
    drop(reject);
    assert_eq!(short.reserved(), 0);
    println!(
        "CONT1301_CANONICAL_TUPLE tuple={tuple} fund={fund} retained={limit} same_backing=true borrowed_source=true one_short=true last_drop=true PASS"
    );
}

#[test]
fn cont1302_folded_text_retains_actual_new_bytes_and_borrows_unchanged_input() {
    use kernel_schema::{Schema, SemanticContext, SemanticEnvironment};
    use kernel_types::{SchemaRevisionId, SemanticEnvId};
    let (eq, ord) = (SemanticId::new(1), SemanticId::new(2));
    let mut reg = SemanticRegistry::default();
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1));
    environment.pin_module(
        eq,
        reg.install_equivalence(kernel_semantics::EquivalenceModule::TextAsciiCaseInsensitive),
    );
    environment.pin_module(
        ord,
        reg.install_ordering(kernel_semantics::OrderingModule::TextAsciiCaseInsensitiveThenBinary),
    );
    let ctx = SemanticContext {
        schema: Schema::new(SchemaRevisionId::new(1)),
        environment,
    };
    let long = 300 * 1024usize;
    let value = Value::Text("A".repeat(long).into());
    let layout = kernel_model::PayloadVec::<u8>::observed_requested_layout1301(long).unwrap();
    let fund = OccurrenceWork1105::replay_backing_fund_layout1259();
    for ordering in [false, true] {
        let pool = Arc::new(CoveredPreviewBudget1252::new(layout + fund));
        let mut work = OccurrenceWork1105::new(1)
            .with_covered_scratch_limit1241(layout + fund)
            .with_shared_preview_budget1252(Arc::clone(&pool));
        if ordering {
            let key = work.order_key1242(&ctx, &reg, ord, &value).unwrap();
            assert_eq!(key, reg.canonical_order_key(&ctx, ord, &value).unwrap());
            assert_eq!(work.canonical_text_requested1274, 2 * long);
            drop(work);
            assert_eq!(pool.reserved(), layout + fund);
            drop(key);
        } else {
            let key = work.eq_key1242(&ctx, &reg, eq, &value).unwrap();
            assert_eq!(
                key,
                reg.canonical_equivalence_key(&ctx, eq, &value).unwrap()
            );
            assert_eq!(work.canonical_text_requested1274, 2 * long);
            drop(work);
            assert_eq!(pool.reserved(), layout + fund);
            drop(key);
        }
        assert_eq!(pool.reserved(), 0);
    }
    let short = Arc::new(CoveredPreviewBudget1252::new(layout + fund - 1));
    let mut work = OccurrenceWork1105::new(1).with_shared_preview_budget1252(Arc::clone(&short));
    assert!(matches!(
        work.eq_key1242(&ctx, &reg, eq, &value),
        Err(RelQueryError::OccurrenceSharedBudgetBusy1252)
    ));
    assert_eq!(
        work.canonical_text_requested1274, long,
        "copy pass must not run"
    );
    drop(work);
    assert_eq!(short.reserved(), 0);
    let unchanged = Value::Text("a".repeat(long).into());
    let tiny = Arc::new(CoveredPreviewBudget1252::new(fund));
    let mut work = OccurrenceWork1105::new(1).with_shared_preview_budget1252(Arc::clone(&tiny));
    let key = work.eq_key1242(&ctx, &reg, eq, &unchanged).unwrap();
    assert_eq!(work.canonical_text_requested1274, long);
    drop(work);
    assert_eq!(tiny.reserved(), 0);
    drop(key);
    println!(
        "CONT1302_FOLDED_TEXT payload={long} exact_owned={layout} requested_bytes={} one_short_before_copy=true borrowed_unchanged=true Eq_Order_cold=true PASS",
        2 * long
    );
}

#[test]
fn cont1304_nested_canonical_key_retains_original_owning_blocks() {
    use kernel_schema::{
        RelationDef, ScalarType, Schema, SemanticContext, SemanticEnvironment,
        StructuralEquivalenceDef, TypeExpr,
    };
    use kernel_semantics::{CanonicalEqKey, FiniteMeasureEntry};
    use kernel_types::{SchemaRevisionId, SemanticEnvId};
    let (r, text, opt, seq, set) = (
        SemanticId::new(1),
        SemanticId::new(2),
        SemanticId::new(3),
        SemanticId::new(4),
        SemanticId::new(5),
    );
    let mut reg = SemanticRegistry::default();
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1));
    environment.pin_module(
        text,
        reg.install_equivalence(kernel_semantics::EquivalenceModule::TextAsciiCaseInsensitive),
    );
    let mut schema = Schema::new(SchemaRevisionId::new(1));
    for (id, def) in [
        (opt, StructuralEquivalenceDef::Option { inner: text }),
        (seq, StructuralEquivalenceDef::Seq { element: opt }),
        (set, StructuralEquivalenceDef::Set { element: seq }),
    ] {
        schema.define_structural_equivalence(id, def).unwrap();
    }
    let ty = TypeExpr::Set {
        element: Box::new(TypeExpr::Seq(Box::new(TypeExpr::Option(Box::new(
            TypeExpr::Scalar(ScalarType::Text),
        ))))),
        equivalence: seq,
    };
    schema
        .define_relation(RelationDef {
            id: r,
            columns: vec![ty],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![set],
            },
        })
        .unwrap();
    let ctx = SemanticContext {
        schema,
        environment,
    };
    let plan = RelDifferentialProgram::compile(&RelExpr::Scan(r), &ctx, &reg).unwrap();
    let ctx = plan.schema_binding().context();
    let nesting = |v: &str| {
        Value::Seq(
            vec![Value::Option(Some(kernel_model::PayloadBox::new(
                Value::Text(v.into()),
            )))]
            .into(),
        )
    };
    let len = 300 * 1024usize;
    let value = Value::Set {
        equivalence: seq,
        elements: vec![nesting(&"A".repeat(len)), nesting(&"b".repeat(len))].into(),
    };
    let raw = reg.canonical_equivalence_key(&ctx, set, &value).unwrap();
    let expected=kernel_model::PayloadVec::<u8>::observed_requested_layout1301(len).unwrap()
        +4*kernel_model::PayloadVec::<CanonicalEqKey>::observed_requested_layout1301(1).unwrap()
        +kernel_model::PayloadVec::<FiniteMeasureEntry<CanonicalEqKey>>::observed_requested_layout1301(2).unwrap()
        +OccurrenceWork1105::replay_backing_fund_layout1259();
    let make = |cap: usize| {
        let p = Arc::new(CoveredPreviewBudget1252::new(cap));
        let mut work = OccurrenceWork1105::new(1024)
            .with_covered_scratch_limit1241(cap)
            .with_shared_preview_budget1252(Arc::clone(&p));
        work.begin_semantic_entries1261(plan.schema_binding(), &reg);
        (p, work)
    };
    let (pool, mut work) = make(1 << 20);
    let canonical = work.eq_key1242(ctx, &reg, set, &value).unwrap();
    assert_eq!(canonical, raw);
    let peak = work.covered_scratch_peak1241();
    let pin = canonical.clone();
    drop(canonical);
    drop(work);
    assert_eq!(
        pool.reserved(),
        expected,
        "actual Set/Seq/Box/fold owner only"
    );
    drop(pin);
    assert_eq!(pool.reserved(), 0);
    let (small, mut short) = make(peak - 1);
    assert!(matches!(
        short.eq_key1242(ctx, &reg, set, &value),
        Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)
    ));
    drop(short);
    assert_eq!(small.reserved(), 0);
    let (exact, mut work) = make(peak);
    assert_eq!(work.eq_key1242(ctx, &reg, set, &value).unwrap(), raw);
    drop(work);
    assert_eq!(exact.reserved(), 0);
    println!(
        "CONT1304_NESTED_CANONICAL peak={peak} retained={expected} compounds=5 folded_buffers=1 exact_one_short=true original_cold=true last_owner=true PASS"
    );
}

#[test]
fn cont1305_nested_order_retains_fold_and_quotient_without_copy_of_tie_witness() {
    use kernel_schema::{Schema, SemanticContext, SemanticEnvironment, StructuralOrderingDef};
    use kernel_semantics::FiniteMeasureEntry;
    use kernel_types::{SchemaRevisionId, SemanticEnvId};
    let (ord, seq, set) = (SemanticId::new(1), SemanticId::new(2), SemanticId::new(3));
    let mut reg = SemanticRegistry::default();
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1));
    environment.pin_module(
        ord,
        reg.install_ordering(kernel_semantics::OrderingModule::TextAsciiCaseInsensitiveThenBinary),
    );
    let mut schema = Schema::new(SchemaRevisionId::new(1));
    for (id, def) in [
        (seq, StructuralOrderingDef::Seq { element: ord }),
        (set, StructuralOrderingDef::Set { element: seq }),
    ] {
        schema.define_structural_ordering(id, def).unwrap();
    }
    let ctx = SemanticContext {
        schema,
        environment,
    };
    let nested = |v: &str| Value::Seq(vec![Value::Text(v.into())].into());
    let len = 300 * 1024usize;
    let value = Value::Set {
        equivalence: ord,
        elements: vec![nested(&"A".repeat(len)), nested(&"b".repeat(len))].into(),
    };
    let raw = reg.canonical_order_key(&ctx, set, &value).unwrap();
    let expected=kernel_model::PayloadVec::<u8>::observed_requested_layout1301(len).unwrap()
        +2*kernel_model::PayloadVec::<CanonicalOrderKey>::observed_requested_layout1301(1).unwrap()
        +kernel_model::PayloadVec::<FiniteMeasureEntry<CanonicalOrderKey>>::observed_requested_layout1301(2).unwrap()
        +OccurrenceWork1105::replay_backing_fund_layout1259();
    let make = |cap: usize| {
        let p = Arc::new(CoveredPreviewBudget1252::new(cap));
        let work = OccurrenceWork1105::new(1)
            .with_covered_scratch_limit1241(cap)
            .with_shared_preview_budget1252(Arc::clone(&p));
        (p, work)
    };
    let (pool, mut work) = make(1 << 20);
    let canonical = work.order_key1242(&ctx, &reg, set, &value).unwrap();
    assert_eq!(canonical, raw);
    let peak = work.covered_scratch_peak1241();
    let pin = canonical.clone();
    drop(canonical);
    drop(work);
    assert_eq!(
        pool.reserved(),
        expected,
        "sole fold and requested child/Set blocks"
    );
    drop(pin);
    assert_eq!(pool.reserved(), 0);
    let (small, mut short) = make(peak - 1);
    assert!(matches!(
        short.order_key1242(&ctx, &reg, set, &value),
        Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)
    ));
    drop(short);
    assert_eq!(small.reserved(), 0);
    println!(
        "CONT1305_NESTED_ORDER peak={peak} retained={expected} compounds=3 folded_buffers=1 borrowed_raw_tie=true exact_one_short=true original_cold=true last_owner=true PASS"
    );
}

#[test]
fn cont1312_retained_exact_debt_owns_real_global_limb_capacity() {
    let key = CanonicalRowKey::default();
    let mut map = DebtMap1221::default();
    let pool = Arc::new(CoveredPreviewBudget1252::new(1 << 20));
    let mut work = OccurrenceWork1105::new(128).with_shared_preview_budget1252(Arc::clone(&pool));
    let natural = ExactNatural::from_shifted_u64(1, 1024);
    debt_edit1221(&mut map, key.clone(), &natural, true, &mut work).unwrap();
    let active = map.get(&key).unwrap();
    let retained = OccurrenceWork1105::replay_backing_fund_layout1259()
        + rank_arc_layout1240::<ObservedDebtMass1312>().unwrap()
        + rank_layout1240::<u64>(active.value.limb_capacity()).unwrap();
    assert_eq!(active.value, natural);
    assert_eq!(active.value.bit_len(), 1025);
    let pin = active.clone();
    drop(map);
    drop(work);
    assert_eq!(pool.reserved(), retained);
    drop(pin);
    assert_eq!(pool.reserved(), 0);
    println!(
        "CONT1312_DEBT_LIMBS magnitude_bits=1025 actual_layout={retained} exact_arithmetic=true last_pin_zero=true PASS"
    );
}

#[test]
fn cont1328_cold_eq_filter_reserves_source_geometry_and_borrowed_text() {
    use kernel_schema::{
        RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext, SemanticEnvironment,
        TypeExpr,
    };
    use kernel_semantics::{EquivalenceModule, SemanticRegistry};
    use kernel_types::{SchemaRevisionId, SemanticEnvId, SemanticId};
    use std::{cell::RefCell, mem::size_of};
    let (a, eq) = (SemanticId::new(1), SemanticId::new(2));
    let mut registry = SemanticRegistry::default();
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1));
    environment.pin_module(
        eq,
        registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive),
    );
    let mut schema = Schema::new(SchemaRevisionId::new(1));
    schema
        .define_relation(RelationDef {
            id: a,
            columns: vec![TypeExpr::Scalar(ScalarType::Text)],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![eq],
            },
        })
        .unwrap();
    let ctx = SemanticContext {
        schema,
        environment,
    };
    let len = 300 * 1024;
    let raw = "A".repeat(len);
    let query = crate::RelExpr::FilterEqConst {
        input: Box::new(crate::RelExpr::Scan(a)),
        column: 0,
        value: Value::Text(raw.to_ascii_lowercase().into()),
        equivalence: eq,
    }
    .prepare(&ctx, &registry)
    .unwrap();
    let rows = vec![vec![Value::Text(raw.into())], vec![Value::Text("x".into())]];
    let mut model = kernel_model::FiniteModel::default();
    model.relations.insert(a, rows.clone());
    let declared = size_of::<Row>() + size_of::<Value>();
    let run = |cap, text| {
        let mut work = OccurrenceWork1105::new(usize::MAX)
            .with_covered_scratch_limit1241(cap)
            .with_native_cold_scan1265();
        work.predicate_text_remaining1288 = text;
        work.begin_native_cold_query1277(1);
        let work = RefCell::new(work);
        let got = query.evaluate_with_work1244(&model, &ctx, &registry, &work);
        (got, work.into_inner())
    };
    let (err, work) = run(declared - 1, usize::MAX);
    assert_eq!(err, Err(RelQueryError::OccurrenceWorkBudgetExceeded1105));
    assert_eq!((work.used(), work.predicate_text_requested1288), (0, 0));
    let (err, work) = run(declared, 2 * len - 1);
    assert_eq!(err, Err(RelQueryError::OccurrenceWorkBudgetExceeded1105));
    assert_eq!(work.predicate_text_requested1288, 0);
    let (result, work) = run(declared, 2 * len);
    let result = result.unwrap();
    assert_eq!(result.rows(), &rows[..1]);
    let (Value::Text(old), Value::Text(new)) = (&rows[0][0], &result.rows()[0][0]) else {
        panic!()
    };
    assert_eq!(old.as_ptr(), new.as_ptr());
    assert_eq!(work.predicate_text_requested1288, 2 * len);
    assert_eq!(work.native_cold_scan_peak1265(), declared);
    println!(
        "CONT1328_COLD_EQ source_layout={declared} read={} reused_raw=true pre_refusal=true PASS",
        2 * len
    );
}

#[test]
fn cont1334_simple_f64_sum_reclaims_actual_signed_mass_with_last_pin() {
    let key = CanonicalRowKey::default();
    let pool = Arc::new(CoveredPreviewBudget1252::new(1 << 20));
    let mut map = SimpleSumMap1334::default();
    let mut work = OccurrenceWork1105::new(128).with_shared_preview_budget1252(Arc::clone(&pool));
    let mut oracle = kernel_aggregate::ExactF64Sum::default();
    let values = [
        (f64::MAX, true),
        (-f64::MAX, true),
        (0.5, true),
        (-f64::MAX, false),
    ];
    for (term, after) in values {
        edit_simple_sum1334(&mut map, key.clone(), term, after, &mut work).unwrap();
        if after {
            oracle.add(term).unwrap();
        } else {
            oracle.remove(term).unwrap();
        }
        assert_eq!(map.get(&key).unwrap().value, oracle);
    }
    let old = Arc::clone(map.get(&key).unwrap());
    assert!(old.magnitude_bits1244() > 2000);
    let bytes = |x: &ObservedSimpleSum1334| {
        rank_arc_layout1240::<ObservedSimpleSum1334>().unwrap()
            + rank_layout1240::<u64>(x.limb_capacity1248()).unwrap()
    };
    let fund = OccurrenceWork1105::replay_backing_fund_layout1259();
    let original_pages = map.estimated_heap_bytes();
    drop(work);
    assert_eq!(pool.reserved(), fund + bytes(&old) + original_pages);
    let mut next = OccurrenceWork1105::new(128).with_shared_preview_budget1252(Arc::clone(&pool));
    edit_simple_sum1334(&mut map, key.clone(), f64::MAX, false, &mut next).unwrap();
    let live = Arc::clone(map.get(&key).unwrap());
    assert_eq!(live.finish(), 0.5);
    drop(map);
    drop(next);
    assert_eq!(pool.reserved(), 2 * fund + bytes(&old) + bytes(&live));
    drop(old);
    assert_eq!(pool.reserved(), fund + bytes(&live));
    drop(live);
    assert_eq!(pool.reserved(), 0);
    println!(
        "CONT1334_SIMPLE_SUM bits_gt_2000=true negative_cancellation=true pinned_exact=true last_drop=0 PASS"
    );
}

#[test]
fn cont1336_hot_top_order_uses_typed_text_and_single_rank_route() {
    use std::{cell::Cell, cmp::Ordering};
    let text = "a".repeat(300 * 1024);
    let canonical = || {
        DirectedOrder1105::Asc(CanonicalOrderKey::TextAsciiCaseInsensitiveThenBinary(
            text.as_str().into(),
            text.as_str().into(),
        ))
    };
    let mut work = OccurrenceWork1105::new(0);
    let direction = canonical();
    let mut model = std::collections::BTreeMap::new();
    let mut map = PersistentOrdMap::default();
    for i in (0..256).rev() {
        let ordinal = own_order1295(&mut work, OccurrenceOrder1105::Source(i)).unwrap();
        let top = own_order1295(
            &mut work,
            OccurrenceOrder1105::Top(direction.clone(), ordinal),
        )
        .unwrap();
        assert_eq!(
            order_edit1336(&mut map, top.clone(), Some(i), &mut work).unwrap(),
            model.insert(top, i)
        );
    }
    let cut = own_order1295(&mut work, OccurrenceOrder1105::Source(129)).unwrap();
    let bound = own_order1295(&mut work, OccurrenceOrder1105::Top(canonical(), cut)).unwrap();
    let queried = map.key_at_rank(129).unwrap();
    let mut short = CanonicalProbe1298::for_order1336(&bound, 1).unwrap();
    short.bytes_left = 4 * text.len() - 1;
    assert_eq!(
        short.compare_order1336(queried, &bound),
        Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)
    );
    assert_eq!(
        short.bytes,
        2 * text.len(),
        "never read rejected second raw tie"
    );
    let mut exact = CanonicalProbe1298::for_order1336(&bound, 1).unwrap();
    assert_eq!(
        exact.compare_order1336(queried, &bound).unwrap(),
        Ordering::Equal
    );
    assert_eq!(exact.bytes, 4 * text.len());
    let before = work.canonical_probe_calls1276;
    assert_eq!(
        order_rank1336(&map, &bound, &mut work).unwrap(),
        model.range(..bound.clone()).count()
    );
    assert!(work.canonical_probe_calls1276 > before);
    assert!(work.canonical_probe_calls1276 - before <= map.lookup_comparison_bound1276());
    let rejected = Cell::new(0);
    assert_eq!(
        map.try_rank_before1336(|_| {
            rejected.set(rejected.get() + 1);
            Err("outside budget")
        }),
        Err("outside budget")
    );
    assert_eq!(rejected.get(), 1);
    let old = map.clone();
    assert_eq!(
        order_edit1336(&mut map, bound.clone(), None, &mut work).unwrap(),
        model.remove(&bound)
    );
    assert_eq!(old.len(), 256);
    assert_eq!(map.len(), 255);
    assert_eq!(
        map.iter().map(|(_, x)| *x).collect::<Vec<_>>(),
        model.values().copied().collect::<Vec<_>>()
    );
    println!(
        "CONT1336_HOT_ORDER text_per_tie={} exact_rank=true first_refusal_stops=true immutable_old=true PASS",
        4 * text.len()
    );
}

#[test]
fn cont1513_placement_native_order_sort_refuses_before_second_text_read() {
    let text = "a".repeat(300 * 1024);
    let canonical = || {
        DirectedOrder1105::Asc(CanonicalOrderKey::TextAsciiCaseInsensitiveThenBinary(
            text.as_str().into(),
            text.as_str().into(),
        ))
    };
    let mut build = OccurrenceWork1105::new(0);
    let result = (0..2)
        .map(|id| {
            let ordinal = own_order1295(&mut build, OccurrenceOrder1105::Source(id)).unwrap();
            let order =
                own_order1295(&mut build, OccurrenceOrder1105::Top(canonical(), ordinal)).unwrap();
            let handle = StableRowHandle {
                slot: id,
                generation: 0,
            };
            let identity = own_identity1291(&mut build, Derivation1105::Scan(0, handle)).unwrap();
            let row = scalar_row1260(&mut build, Value::I64(id as i64)).unwrap();
            Entry {
                identity,
                order,
                row,
            }
        })
        .collect::<Vec<_>>();
    let mut short = OccurrenceWork1105::new(0).with_placement_text_limit1512(4 * text.len() - 1);
    let mut roster = [&result[1], &result[0]];
    assert_eq!(
        sort_placement_births1512(&mut roster, &mut short),
        Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)
    );
    assert_eq!(short.canonical_probe_calls1276, 1);
    assert_eq!(short.canonical_text_requested1274, 2 * text.len());
    assert!(std::ptr::eq(roster[0], &result[1]));
    let mut exact = OccurrenceWork1105::new(0).with_placement_text_limit1512(4 * text.len());
    sort_placement_births1512(&mut roster, &mut exact).unwrap();
    let mut independent = vec![&result[1], &result[0]];
    independent.sort_unstable_by(|a, b| a.order.cmp(&b.order));
    assert_eq!(
        roster.into_iter().map(|x| &x.identity).collect::<Vec<_>>(),
        independent
            .into_iter()
            .map(|x| &x.identity)
            .collect::<Vec<_>>()
    );
    assert_eq!(exact.canonical_text_requested1274, 4 * text.len());
    assert_eq!(exact.placement_text_left1512, 0);
    println!(
        "CONT1513_PLACEMENT_SORT bytes={} one_short_before_second_read=true original_order=true PASS",
        4 * text.len()
    );
}

#[test]
fn cont1339_retained_output_uses_typed_class_keys_and_observed_paths() {
    use kernel_semantics::CanonicalEqKey;
    let text = "a".repeat(300 * 1024);
    let pool = Arc::new(CoveredPreviewBudget1252::new(1 << 20));
    let mut work = OccurrenceWork1105::new(128).with_shared_preview_budget1252(Arc::clone(&pool));
    let identity = |work: &mut OccurrenceWork1105| {
        let key: CanonicalRowKey =
            std::iter::once(CanonicalEqKey::TextExact(text.as_str().into())).collect();
        let class = own_identity1291(work, Derivation1105::Class(1, key)).unwrap();
        own_identity1291(work, Derivation1105::Branch(2, false, class)).unwrap()
    };
    let original = identity(&mut work);
    let other = identity(&mut work);
    let pos = own_order1295(&mut work, OccurrenceOrder1105::Source(7)).unwrap();
    let mut current = Output::default();
    let old_row = scalar_row1260(&mut work, Value::I64(10)).unwrap();
    let mut first = Desired::new();
    first
        .insert(
            original.clone(),
            Some(Entry {
                identity: original.clone(),
                order: pos.clone(),
                row: old_row.clone(),
            }),
            &mut work,
        )
        .unwrap();
    assert_eq!(current.apply(first, &mut work).unwrap().len(), 1);
    let pin = current.clone();
    let before = work.canonical_text_requested1274;
    let mut same = Desired::new();
    same.insert(
        other.clone(),
        Some(Entry {
            identity: other.clone(),
            order: pos.clone(),
            row: old_row,
        }),
        &mut work,
    )
    .unwrap();
    assert!(current.apply(same, &mut work).unwrap().is_empty());
    assert_eq!(
        work.canonical_text_requested1274 - before,
        4 * text.len(),
        "lookup plus exact equality, neither raw nor duplicate route"
    );
    let mut changed = Desired::new();
    let replacement = scalar_row1260(&mut work, Value::I64(12)).unwrap();
    changed
        .insert(
            other.clone(),
            Some(Entry {
                identity: other.clone(),
                order: pos.clone(),
                row: replacement,
            }),
            &mut work,
        )
        .unwrap();
    assert_eq!(current.apply(changed, &mut work).unwrap().len(), 1);
    assert_eq!(
        lookup_output_identity1339(&current.ids, &original, &mut work)
            .unwrap()
            .unwrap()
            .row[0],
        Value::I64(12)
    );
    assert_eq!(pin.order.get(&pos).unwrap().row[0], Value::I64(10));
    assert!(!pin.ids.shares_root_with(&current.ids));
    assert!(!pin.order.shares_root_with(&current.order));
    assert!(pool.reserved() > 0);
    println!(
        "CONT1339_OUTPUT_KEYS text_lookup_and_identity={} retained_cow=true semantic_noop=true PASS",
        4 * text.len()
    );
}

#[test]
fn cont1344_cold_order_range_uses_source_typed_bytes_and_exact_output() {
    use kernel_schema::{
        RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext, SemanticEnvironment,
        TypeExpr,
    };
    use kernel_semantics::{EquivalenceModule, OrderingModule, SemanticRegistry};
    use kernel_types::{SchemaRevisionId, SemanticEnvId, SemanticId};
    use std::{cell::RefCell, mem::size_of};
    let (a, eq, ord) = (SemanticId::new(1), SemanticId::new(2), SemanticId::new(3));
    let mut registry = SemanticRegistry::default();
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1));
    environment.pin_module(
        eq,
        registry.install_equivalence(EquivalenceModule::TextExact),
    );
    environment.pin_module(ord, registry.install_ordering(OrderingModule::TextBinary));
    let mut schema = Schema::new(SchemaRevisionId::new(1));
    schema
        .define_relation(RelationDef {
            id: a,
            columns: vec![TypeExpr::Scalar(ScalarType::Text)],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![eq],
            },
        })
        .unwrap();
    let ctx = SemanticContext {
        schema,
        environment,
    };
    let len = 300 * 1024;
    let input = vec![
        vec![Value::Text("a".repeat(len).into())],
        vec![Value::Text("b".repeat(len).into())],
        vec![Value::Text("z".into())],
    ];
    let mut model = kernel_model::FiniteModel::default();
    model.relations.insert(a, input.clone());
    let predicate = crate::RelExpr::FilterOrderConst {
        input: Box::new(crate::RelExpr::Scan(a)),
        column: 0,
        value: Value::Text("b".repeat(len).into()),
        ordering: ord,
        comparison: crate::OrderComparison::LessOrEqual,
    }
    .prepare(&ctx, &registry)
    .unwrap();
    let extent = 2 * (size_of::<Row>() + size_of::<Value>());
    let run = |cap, count| {
        let mut work = OccurrenceWork1105::new(16)
            .with_covered_scratch_limit1241(cap)
            .with_native_cold_scan1265();
        work.begin_native_cold_query1277(count);
        let work = RefCell::new(work);
        let got = predicate.evaluate_with_work1244(&model, &ctx, &registry, &work);
        (got, work.into_inner())
    };
    let (err, proof) = run(extent - 1, 2);
    assert_eq!(err, Err(RelQueryError::OccurrenceWorkBudgetExceeded1105));
    assert_eq!((proof.used(), proof.canonical_text_requested1274), (0, 0));
    let (value, proof) = run(extent, 2);
    assert_eq!(value.unwrap().rows(), &input[..2]);
    assert_eq!(proof.used(), 3);
    assert_eq!(proof.canonical_text_requested1274, 4 * len + 2);
    assert_eq!(proof.native_cold_scan_peak1265(), extent);
    for forged in [1, 3] {
        let (err, proof) = run(usize::MAX, forged);
        assert_eq!(err, Err(RelQueryError::InconsistentIncrementalDelta));
        assert_eq!(
            proof.used(),
            3,
            "forged physical output never truncates independent source evaluation"
        );
    }
    println!(
        "CONT1344_COLD_RANGE source_rows=3 output_layout={extent} typed_text={} forged_extent_rejected=true PASS",
        4 * len + 2
    );
}

#[test]
fn cont1419_physical_gamma_consumer_admits_finite_sort_work_without_relaxing_equality() {
    use kernel_schema::{Schema, SemanticContext, SemanticEnvironment, StructuralEquivalenceDef};
    use kernel_types::{SchemaRevisionId, SemanticEnvId};
    let (ci, set, bag) = (
        SemanticId::new(14191),
        SemanticId::new(14192),
        SemanticId::new(14193),
    );
    let mut registry = SemanticRegistry::default();
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(14190));
    environment.pin_module(
        ci,
        registry.install_equivalence(kernel_semantics::EquivalenceModule::TextAsciiCaseInsensitive),
    );
    let mut schema = Schema::new(SchemaRevisionId::new(14190));
    schema
        .define_structural_equivalence(set, StructuralEquivalenceDef::Set { element: ci })
        .unwrap();
    schema
        .define_structural_equivalence(bag, StructuralEquivalenceDef::Bag { element: set })
        .unwrap();
    let context = SemanticContext {
        schema,
        environment,
    };
    let compiled = registry.compile_equivalence(&context, bag).unwrap();
    let make = |upper: bool, forged: bool| {
        let set_value = |order: [&str; 3]| Value::Set {
            equivalence: ci,
            elements: order
                .map(|stem| {
                    Value::Text(
                        if upper {
                            stem.to_ascii_uppercase()
                        } else {
                            stem.to_string()
                        }
                        .repeat(4096)
                        .into(),
                    )
                })
                .to_vec()
                .into(),
        };
        let mut two = vec![
            (set_value(["z", "a", "m"]), 3),
            (set_value(["c", "b", "a"]), 2),
        ];
        if forged {
            two[0].1 = 4;
        } else if !upper {
            two.reverse();
        }
        Value::Bag {
            equivalence: set,
            entries: two.into(),
        }
    };
    let raw = make(true, false);
    let canonical = registry
        .canonical_equivalence_key(&context, bag, &make(false, false))
        .unwrap();
    let forged = registry
        .canonical_equivalence_key(&context, bag, &make(false, true))
        .unwrap();
    let legacy_bytes = 2 * kernel_semantics::semantic_value_work_estimate(&raw).payload_bytes;
    let bound = cold_borrowed_gamma_text_bound1419(&raw).unwrap();
    let mut work = OccurrenceWork1105::new(usize::MAX).with_native_cold_scan1265();
    assert!(
        work.matches_cold_physical_gamma1399(&compiled, &raw, &canonical)
            .unwrap()
    );
    assert!(
        !work
            .matches_cold_physical_gamma1399(&compiled, &raw, &forged)
            .unwrap()
    );
    assert_eq!(work.cold_scan_live1265, 0);
    assert!(
        work.canonical_text_requested1274 > legacy_bytes
            && work.canonical_text_requested1274 <= bound * 2
    );
    println!(
        "CONT1419_GAMMA_FINITE legacy_bytes={legacy_bytes} source_bound={bound} exact_and_forged_reads={} PASS",
        work.canonical_text_requested1274
    );
}

#[test]
fn cont1424_native_cold_eq_eager_key_prep_pays_actual_folds_and_finite_sort() {
    use kernel_schema::{Schema, SemanticContext, SemanticEnvironment, StructuralEquivalenceDef};
    use kernel_types::{SchemaRevisionId, SemanticEnvId};
    let (ci, set) = (SemanticId::new(14241), SemanticId::new(14242));
    let mut registry = SemanticRegistry::default();
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(14240));
    environment.pin_module(
        ci,
        registry.install_equivalence(kernel_semantics::EquivalenceModule::TextAsciiCaseInsensitive),
    );
    let mut schema = Schema::new(SchemaRevisionId::new(14240));
    schema
        .define_structural_equivalence(set, StructuralEquivalenceDef::Set { element: ci })
        .unwrap();
    let context = SemanticContext {
        schema,
        environment,
    };
    let value = Value::Set {
        equivalence: ci,
        elements: ["K", "A", "K", "Y"]
            .map(|s| Value::Text(s.repeat(4096).into()))
            .to_vec()
            .into(),
    };
    let exact = registry
        .canonical_equivalence_key(&context, set, &value)
        .unwrap();
    let run = |cap| {
        let mut work = OccurrenceWork1105::new(usize::MAX)
            .with_native_cold_scan1265()
            .with_covered_scratch_limit1241(cap);
        let got = work.cold_eager_eq_key1423(&context, &registry, set, &value);
        (got, work)
    };
    let ((actual, owned), mut full) = {
        let (value, work) = run(usize::MAX);
        (value.unwrap(), work)
    };
    assert_eq!(actual, exact);
    let structural_scans = 4096 * 4 * 3; // descriptor probe + classifier + fold pass for 4 long Texts.
    assert!(
        full.canonical_text_requested1274 > structural_scans,
        "typed sorter must debit beyond source fold"
    );
    assert!(full.validation_visits1261 > 0 && full.canonical_key_work1261 > 4);
    let cap = full.covered_scratch_peak1241();
    assert!(cap > owned);
    assert_eq!(
        run(cap - 1).0,
        Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)
    );
    assert_eq!(run(cap).0.unwrap().0, exact);
    assert_eq!(full.cold_scan_live1265, owned);
    drop(actual);
    full.release_cold_extra1307(owned);
    assert_eq!(full.cold_scan_live1265, 0);
    println!(
        "CONT1424_COLD_KEY raw_requested={} temporary_plus_result={cap} retained={owned} PASS",
        full.canonical_text_requested1274
    );
}

#[test]
fn cont1431_cold_order_folds_and_finite_cmp_charge_actual_two_lane_text() {
    use kernel_schema::{Schema, SemanticContext, SemanticEnvironment, StructuralOrderingDef};
    use kernel_types::{SchemaRevisionId, SemanticEnvId};
    let (tie, set, eq) = (
        SemanticId::new(14311),
        SemanticId::new(14312),
        SemanticId::new(14313),
    );
    let mut reg = SemanticRegistry::default();
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(14310));
    environment.pin_module(
        tie,
        reg.install_ordering(kernel_semantics::OrderingModule::TextAsciiCaseInsensitiveThenBinary),
    );
    environment.pin_module(
        eq,
        reg.install_equivalence(kernel_semantics::EquivalenceModule::TextExact),
    );
    let mut schema = Schema::new(SchemaRevisionId::new(14310));
    schema
        .define_structural_ordering(set, StructuralOrderingDef::Set { element: tie })
        .unwrap();
    let cx = SemanticContext {
        schema,
        environment,
    };
    let len = 4096usize;
    let value = Value::Set {
        equivalence: eq,
        elements: vec![
            Value::Text("A".repeat(len).into()),
            Value::Text("a".repeat(len).into()),
        ]
        .into(),
    };
    let raw = reg
        .compile_ordering(&cx, set)
        .unwrap()
        .canonical_key(&value)
        .unwrap();
    let run = |cap| {
        let mut work = OccurrenceWork1105::new(usize::MAX)
            .with_native_cold_scan1265()
            .with_covered_scratch_limit1241(cap);
        let got = work.cold_eager_order_key1429(&cx, &reg, set, &value);
        (got, work)
    };
    let (actual, mut work) = run(usize::MAX);
    let (actual, retained) = actual.unwrap();
    assert_eq!(actual, raw);
    let peak = work.covered_scratch_peak1241();
    let (_, old_approx) = reg
        .canonical_order_key_typed1293(&cx, set, &value, work.canonical_key_work1261)
        .unwrap();
    // Two estimator probes, two classifier probes, one real fold pass.
    assert_eq!(
        work.canonical_text_requested1274,
        old_approx.comparison_bytes1274 + 5 * len
    );
    assert_eq!(
        run(peak - 1).0,
        Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)
    );
    assert_eq!(run(peak).0.unwrap().0, raw);
    drop(actual);
    work.release_cold_extra1307(retained);
    assert_eq!(work.cold_scan_live1265, 0);
    println!(
        "CONT1431_COLD_ORDER_KEY requested={} paired_peak={peak} retained={retained} PASS",
        work.canonical_text_requested1274
    );
}

#[test]
fn cont1434_recursive_shape_has_one_binder_owner_and_exact_dispatch() {
    use kernel_schema::{TypeExpr, TypeVar};
    let bind = TypeVar(1);
    let shape = TypeExpr::Mu {
        binder: bind,
        body: Box::new(TypeExpr::Option(Box::new(TypeExpr::Var(bind)))),
    };
    shape.validate().unwrap();
    let wrap = |inner, n| {
        (0..n).fold(inner, |value, _| {
            Value::Option(Some(kernel_model::PayloadBox::new(value)))
        })
    };
    let valid = wrap(Value::Option(None), 64);
    let bad = wrap(Value::I64(4), 64);
    let (nodes, binders, bytes) =
        crate::relational_operators::cold_type_validation_shape1433(&shape).unwrap();
    assert_eq!(
        (nodes, binders, bytes),
        (3, 1, std::mem::size_of::<(TypeVar, &TypeExpr)>())
    );
    let exact = 5 * 64 + 2; // per node: 2 type dispatches, Mu hit, Var dispatch + one lookup
    let measured = |value: &Value, limit| {
        crate::relational_operators::cold_value_shape_matches_type1433(value, &shape, 1, limit)
    };
    assert_eq!(measured(&valid, exact).unwrap(), (true, exact));
    assert_eq!(measured(&bad, exact).unwrap(), (false, exact));
    assert_eq!(
        measured(&valid, exact - 1),
        Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)
    );
    let work = |cap| {
        OccurrenceWork1105::new(usize::MAX)
            .with_native_cold_scan1265()
            .with_covered_scratch_limit1241(cap)
    };
    assert_eq!(
        work(bytes - 1).validate_cold_gamma_type1433(&valid, &shape),
        Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)
    );
    let mut owned = work(bytes);
    assert!(owned.validate_cold_gamma_type1433(&valid, &shape).unwrap());
    assert_eq!(owned.validation_visits1261, exact);
    assert_eq!(owned.covered_scratch_peak1241(), bytes);
    assert_eq!(owned.cold_scan_live1265, 0);
    println!(
        "CONT1434_RECURSIVE_SHAPE active_binder_bytes={bytes} exact_visits={exact} no_duplicate_map=true PASS"
    );
}

#[test]
fn cont1563_order_geometry_folds_shared_exact_dag_in_constant_head_work() {
    let mut work = OccurrenceWork1105::new(0);
    let source = own_order1295(&mut work, OccurrenceOrder1105::Source(7)).unwrap();
    let mut head = source.clone();
    for depth in 1..=28 {
        head = own_order1295(&mut work, OccurrenceOrder1105::Pair(head.clone(), head)).unwrap();
        let wanted = (1usize << (depth + 1)) - 1;
        assert_eq!(head.0.geometry1563, (wanted, 0));
        let p = CanonicalProbe1298::for_order1336(&head, 3).unwrap();
        assert_eq!(
            (p.atoms_left, p.bytes_left, p.calls_left),
            (wanted * 3, 0, 3)
        );
    }
    let long = "p".repeat(300 * 1024);
    let ordered = own_order1295(
        &mut work,
        OccurrenceOrder1105::Top(
            DirectedOrder1105::Asc(CanonicalOrderKey::TextAsciiCaseInsensitiveThenBinary(
                long.as_str().into(),
                long.as_str().into(),
            )),
            source,
        ),
    )
    .unwrap();
    let twice = own_order1295(
        &mut work,
        OccurrenceOrder1105::Pair(ordered.clone(), ordered.clone()),
    )
    .unwrap();
    assert_eq!(twice.0.geometry1563.1, 4 * long.len());
    let logical_atoms = head.0.geometry1563.0;
    for _ in 28..(usize::BITS - 1) {
        head = own_order1295(&mut work, OccurrenceOrder1105::Pair(head.clone(), head)).unwrap();
    }
    assert_eq!(head.0.geometry1563.0, usize::MAX);
    let reserved = work.message_live1244;
    assert!(matches!(
        own_order1295(&mut work, OccurrenceOrder1105::Pair(head.clone(), head)),
        Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)
    ));
    assert_eq!(work.message_live1244, reserved);
    println!(
        "CONT1563_CACHED_ORDER logical_atoms={logical_atoms} actual_owner_depth=29 raw_text={} overflow_before_reserve=true exact_multiplicity=true PASS",
        twice.0.geometry1563.1
    );
}
