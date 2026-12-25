//! Explicit allocation domains for kernel-owned storage. Counters track requested
//! layout bytes, not allocator usable size, RSS, or the backing heap's free lists.
use std::alloc::{AllocError, Allocator, Global, Layout};
use std::ptr::NonNull;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AllocationSnapshot {
    pub allocations: usize,
    pub grows: usize,
    pub shrinks: usize,
    pub frees: usize,
    pub adopted: usize,
    pub adopted_bytes: usize,
    pub requested_bytes: usize,
    pub live_bytes: usize,
    pub peak_live_bytes: usize,
    pub failures: usize,
}

struct Counters {
    allocations: AtomicUsize,
    grows: AtomicUsize,
    shrinks: AtomicUsize,
    frees: AtomicUsize,
    adopted: AtomicUsize,
    adopted_bytes: AtomicUsize,
    requested: AtomicUsize,
    live: AtomicUsize,
    peak: AtomicUsize,
    failures: AtomicUsize,
}
impl Counters {
    const fn new() -> Self {
        Self {
            allocations: AtomicUsize::new(0),
            grows: AtomicUsize::new(0),
            shrinks: AtomicUsize::new(0),
            frees: AtomicUsize::new(0),
            adopted: AtomicUsize::new(0),
            adopted_bytes: AtomicUsize::new(0),
            requested: AtomicUsize::new(0),
            live: AtomicUsize::new(0),
            peak: AtomicUsize::new(0),
            failures: AtomicUsize::new(0),
        }
    }
    fn add_live(&self, n: usize) {
        let old = self.live.fetch_add(n, Relaxed);
        self.peak.fetch_max(old.saturating_add(n), Relaxed);
    }
    fn snapshot(&self) -> AllocationSnapshot {
        AllocationSnapshot {
            allocations: self.allocations.load(Relaxed),
            grows: self.grows.load(Relaxed),
            shrinks: self.shrinks.load(Relaxed),
            frees: self.frees.load(Relaxed),
            adopted: self.adopted.load(Relaxed),
            adopted_bytes: self.adopted_bytes.load(Relaxed),
            requested_bytes: self.requested.load(Relaxed),
            live_bytes: self.live.load(Relaxed),
            peak_live_bytes: self.peak.load(Relaxed),
            failures: self.failures.load(Relaxed),
        }
    }
}

macro_rules! domain {
    ($name:ident, $stats:ident) => {
        static $stats: Counters = Counters::new();
        #[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
        pub struct $name;
        impl Domain for $name {
            fn counters() -> &'static Counters {
                &$stats
            }
        }
        impl $name {
            pub fn snapshot() -> AllocationSnapshot {
                $stats.snapshot()
            }
        }
        // SAFETY: all pointers are allocated and released through the same Global
        // allocator; successful resize changes the charged layout exactly once.
        unsafe impl Allocator for $name {
            fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
                allocate::<Self>(layout, false)
            }
            fn allocate_zeroed(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
                allocate::<Self>(layout, true)
            }
            unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
                unsafe { Global.deallocate(ptr, layout) };
                if layout.size() != 0 {
                    $stats.frees.fetch_add(1, Relaxed);
                    $stats.live.fetch_sub(layout.size(), Relaxed);
                }
            }
            unsafe fn grow(
                &self,
                ptr: NonNull<u8>,
                old: Layout,
                new: Layout,
            ) -> Result<NonNull<[u8]>, AllocError> {
                let result = unsafe { Global.grow(ptr, old, new) };
                resize::<Self>(result, old, new, true)
            }
            unsafe fn grow_zeroed(
                &self,
                ptr: NonNull<u8>,
                old: Layout,
                new: Layout,
            ) -> Result<NonNull<[u8]>, AllocError> {
                let result = unsafe { Global.grow_zeroed(ptr, old, new) };
                resize::<Self>(result, old, new, true)
            }
            unsafe fn shrink(
                &self,
                ptr: NonNull<u8>,
                old: Layout,
                new: Layout,
            ) -> Result<NonNull<[u8]>, AllocError> {
                let result = unsafe { Global.shrink(ptr, old, new) };
                resize::<Self>(result, old, new, false)
            }
        }
        impl $name {
            /// Transfer an existing Global vector with no copy. Its original
            /// allocation is not counted as a new domain allocation.
            pub fn adopt<T>(value: Vec<T>) -> Vec<T, Self> {
                let (ptr, len, cap) = value.into_raw_parts();
                let bytes = if std::mem::size_of::<T>() == 0 {
                    0
                } else {
                    Layout::array::<T>(cap)
                        .expect("valid Vec capacity layout")
                        .size()
                };
                if bytes != 0 {
                    $stats.adopted.fetch_add(1, Relaxed);
                    $stats.adopted_bytes.fetch_add(bytes, Relaxed);
                    $stats.add_live(bytes);
                }
                // SAFETY: identical Global backing, element layout, initialized prefix and capacity.
                unsafe { Vec::from_raw_parts_in(ptr, len, cap, Self) }
            }
        }
    };
}
trait Domain {
    fn counters() -> &'static Counters;
}
fn allocate<A: Domain>(layout: Layout, zero: bool) -> Result<NonNull<[u8]>, AllocError> {
    let c = A::counters();
    let result = if zero {
        Global.allocate_zeroed(layout)
    } else {
        Global.allocate(layout)
    };
    if result.is_ok() {
        if layout.size() != 0 {
            c.allocations.fetch_add(1, Relaxed);
            c.requested.fetch_add(layout.size(), Relaxed);
            c.add_live(layout.size());
        }
    } else {
        c.failures.fetch_add(1, Relaxed);
    }
    result
}
fn resize<A: Domain>(
    result: Result<NonNull<[u8]>, AllocError>,
    old: Layout,
    new: Layout,
    grow: bool,
) -> Result<NonNull<[u8]>, AllocError> {
    let c = A::counters();
    if result.is_ok() {
        if grow {
            c.grows.fetch_add(1, Relaxed);
            c.requested.fetch_add(new.size(), Relaxed);
            c.add_live(new.size() - old.size());
        } else {
            c.shrinks.fetch_add(1, Relaxed);
            c.requested.fetch_add(new.size(), Relaxed);
            c.live.fetch_sub(old.size() - new.size(), Relaxed);
        }
    } else {
        c.failures.fetch_add(1, Relaxed);
    }
    result
}
domain!(PersistentAllocation, PERSISTENT);
domain!(MetadataAllocation, METADATA);
domain!(HistoryAllocation, HISTORY);
// Operation-local historical replay staging, never retained by a snapshot.
domain!(HistoryScratchAllocation, HISTORY_SCRATCH);
domain!(PhysicalAllocation, PHYSICAL);
domain!(NativeAllocation, NATIVE);
domain!(JournalAllocation, JOURNAL);
domain!(CodecAllocation, CODEC);
domain!(ValueAllocation, VALUE);
mod payload;
pub use payload::{
    ObservedPayloadBuildError1301, PayloadBox, PayloadLifetimeObserver1301, PayloadText, PayloadVec,
};

#[cfg(test)]
mod tests {
    use super::*;
    domain!(TestAllocation, TEST);
    domain!(AlignedTestAllocation, ALIGNED_TEST);
    #[test]
    fn aligned_box_and_cross_thread_drop_accounted_by_owner() {
        #[repr(align(128))]
        struct Aligned(u8);
        let before = AlignedTestAllocation::snapshot();
        let boxed = Box::new_in(Aligned(17), AlignedTestAllocation);
        assert_eq!((&*boxed as *const Aligned as usize) % 128, 0);
        assert_eq!(
            AlignedTestAllocation::snapshot().live_bytes - before.live_bytes,
            128
        );
        std::thread::spawn(move || {
            assert_eq!(boxed.0, 17);
            drop(boxed);
        })
        .join()
        .unwrap();
        let after = AlignedTestAllocation::snapshot();
        assert_eq!(after.live_bytes, before.live_bytes);
        assert_eq!(after.allocations - before.allocations, 1);
        assert_eq!(after.frees - before.frees, 1);
    }

    #[test]
    fn allocation_lifecycle_adoption_and_resize() {
        let before = TestAllocation::snapshot();
        let mut v = Vec::with_capacity_in(16, TestAllocation);
        v.extend(0u64..16);
        assert_eq!(
            TestAllocation::snapshot().live_bytes - before.live_bytes,
            128
        );
        v.reserve_exact(16);
        assert_eq!(
            TestAllocation::snapshot().live_bytes - before.live_bytes,
            256
        );
        v.shrink_to_fit();
        let mut original = vec![3u64; 8];
        let ptr = original.as_mut_ptr();
        let adopted = TestAllocation::adopt(original);
        assert_eq!(adopted.as_ptr(), ptr);
        let zst = TestAllocation::adopt(vec![(); 20]);
        assert_eq!(zst.len(), 20);
        drop((v, adopted, zst));
        let after = TestAllocation::snapshot();
        assert_eq!(after.live_bytes, before.live_bytes);
        assert_eq!(after.allocations - before.allocations, 1);
        assert_eq!(after.grows - before.grows, 1);
        assert_eq!(after.shrinks - before.shrinks, 1);
        assert_eq!(after.adopted_bytes - before.adopted_bytes, 64);
    }
}
/// Opt-in process heap probe for isolated test/benchmark executables. It must
/// NOT be installed by a library or silently used in the production runtime.
#[derive(Debug, Clone, Copy, Default)]
pub struct HeapProbe;
static HEAP: Counters = Counters::new();
impl HeapProbe {
    pub fn snapshot() -> AllocationSnapshot {
        HEAP.snapshot()
    }
}
// SAFETY: this wrapper delegates the entire GlobalAlloc contract to System.
// Accounting is allocation-free and does not use a TLS destructor or a lock.
unsafe impl std::alloc::GlobalAlloc for HeapProbe {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { std::alloc::GlobalAlloc::alloc(&std::alloc::System, layout) };
        heap_allocation(ptr, layout);
        ptr
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { std::alloc::GlobalAlloc::alloc_zeroed(&std::alloc::System, layout) };
        heap_allocation(ptr, layout);
        ptr
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { std::alloc::GlobalAlloc::dealloc(&std::alloc::System, ptr, layout) };
        HEAP.frees.fetch_add(1, Relaxed);
        HEAP.live.fetch_sub(layout.size(), Relaxed);
    }
    unsafe fn realloc(&self, ptr: *mut u8, old: Layout, size: usize) -> *mut u8 {
        let result =
            unsafe { std::alloc::GlobalAlloc::realloc(&std::alloc::System, ptr, old, size) };
        if result.is_null() {
            HEAP.failures.fetch_add(1, Relaxed);
        } else {
            HEAP.requested.fetch_add(size, Relaxed);
            if size >= old.size() {
                HEAP.grows.fetch_add(1, Relaxed);
                HEAP.add_live(size - old.size());
            } else {
                HEAP.shrinks.fetch_add(1, Relaxed);
                HEAP.live.fetch_sub(old.size() - size, Relaxed);
            }
        }
        result
    }
}
fn heap_allocation(ptr: *mut u8, layout: Layout) {
    if ptr.is_null() {
        HEAP.failures.fetch_add(1, Relaxed);
    } else {
        HEAP.allocations.fetch_add(1, Relaxed);
        HEAP.requested.fetch_add(layout.size(), Relaxed);
        HEAP.add_live(layout.size());
    }
}

/// The domains count distinct kernel-owned backing buffers. HeapProbe is a
/// separate measurement of the entire process and must not be added to them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KernelAllocationCensus {
    pub persistent: AllocationSnapshot,
    pub native: AllocationSnapshot,
    pub physical: AllocationSnapshot,
    pub metadata: AllocationSnapshot,
    pub history: AllocationSnapshot,
    pub history_scratch: AllocationSnapshot,
    pub journal: AllocationSnapshot,
    pub codec: AllocationSnapshot,
    pub value: AllocationSnapshot,
}
impl KernelAllocationCensus {
    pub fn snapshot() -> Self {
        Self {
            persistent: PersistentAllocation::snapshot(),
            native: NativeAllocation::snapshot(),
            physical: PhysicalAllocation::snapshot(),
            metadata: MetadataAllocation::snapshot(),
            history: HistoryAllocation::snapshot(),
            history_scratch: HistoryScratchAllocation::snapshot(),
            journal: JournalAllocation::snapshot(),
            codec: CodecAllocation::snapshot(),
            value: ValueAllocation::snapshot(),
        }
    }
}

mod phase;
pub use phase::AllocationPhase;

/// Explicit allocation observer. Its owner is cloned with the allocator,
/// not inferred from a thread-local or a process-wide active operation.
pub trait AllocationObserver1257: Clone + std::fmt::Debug {
    fn allocated(&self, bytes: usize);
    fn released(&self, bytes: usize);
    fn same_owner(&self, other: &Self) -> bool;
}
#[derive(Debug, Clone, Default)]
pub struct ObservedPersistentAllocation1257<O: AllocationObserver1257>(pub O);
impl<O: AllocationObserver1257> ObservedPersistentAllocation1257<O> {
    pub fn charge_header(&self, bytes: usize) -> ObservedHeaderCharge1257<O> {
        self.0.allocated(bytes);
        ObservedHeaderCharge1257 {
            observer: self.0.clone(),
            bytes,
        }
    }
}
#[derive(Debug, Default)]
pub struct ObservedHeaderCharge1257<O: AllocationObserver1257> {
    observer: O,
    bytes: usize,
}
impl<O: AllocationObserver1257> ObservedHeaderCharge1257<O> {
    #[doc(hidden)]
    pub fn observer1311(&self) -> &O {
        &self.observer
    }
    /// Reconcile an already-admitted owned buffer *after* allocation or
    /// reclamation. This never reserves unadmitted growth by itself.
    pub fn reconcile_owned_layout1335(&mut self, bytes: usize) {
        if bytes > self.bytes {
            self.observer.allocated(bytes - self.bytes);
        } else if bytes < self.bytes {
            self.observer.released(self.bytes - bytes);
        }
        self.bytes = bytes;
    }
}
impl<O: AllocationObserver1257> Drop for ObservedHeaderCharge1257<O> {
    fn drop(&mut self) {
        self.observer.released(self.bytes)
    }
}
// SAFETY: all backing is allocated and freed by PersistentAllocation.
// Clones share the same observer; observation never changes pointer/layout.
unsafe impl<O: AllocationObserver1257> Allocator for ObservedPersistentAllocation1257<O> {
    fn allocate(&self, l: Layout) -> Result<NonNull<[u8]>, AllocError> {
        self.0.allocated(l.size());
        let result = PersistentAllocation.allocate(l);
        if result.is_err() {
            self.0.released(l.size());
        }
        result
    }
    unsafe fn deallocate(&self, p: NonNull<u8>, l: Layout) {
        unsafe { PersistentAllocation.deallocate(p, l) };
        self.0.released(l.size());
    }
    unsafe fn grow(
        &self,
        p: NonNull<u8>,
        old: Layout,
        new: Layout,
    ) -> Result<NonNull<[u8]>, AllocError> {
        let delta = new.size() - old.size();
        self.0.allocated(delta);
        let result = unsafe { PersistentAllocation.grow(p, old, new) };
        if result.is_err() {
            self.0.released(delta);
        }
        result
    }
    unsafe fn grow_zeroed(
        &self,
        p: NonNull<u8>,
        old: Layout,
        new: Layout,
    ) -> Result<NonNull<[u8]>, AllocError> {
        let delta = new.size() - old.size();
        self.0.allocated(delta);
        let result = unsafe { PersistentAllocation.grow_zeroed(p, old, new) };
        if result.is_err() {
            self.0.released(delta);
        }
        result
    }
    unsafe fn shrink(
        &self,
        p: NonNull<u8>,
        old: Layout,
        new: Layout,
    ) -> Result<NonNull<[u8]>, AllocError> {
        let delta = old.size() - new.size();
        self.0.released(delta);
        let result = unsafe { PersistentAllocation.shrink(p, old, new) };
        if result.is_err() {
            self.0.allocated(delta);
        }
        result
    }
}
