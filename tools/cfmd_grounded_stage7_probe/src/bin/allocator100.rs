use std::alloc::{AllocError, Allocator, Layout, System};
use std::ptr::NonNull;
use std::sync::atomic::{AtomicUsize, Ordering};

pub struct Budget {
    max_live: usize,
    live: AtomicUsize,
    peak: AtomicUsize,
    requests: AtomicUsize,
    denials: AtomicUsize,
}

impl Budget {
    pub const fn new(max_live: usize) -> Self {
        Self {
            max_live,
            live: AtomicUsize::new(0),
            peak: AtomicUsize::new(0),
            requests: AtomicUsize::new(0),
            denials: AtomicUsize::new(0),
        }
    }

    pub fn live(&self) -> usize {
        self.live.load(Ordering::Acquire)
    }

    pub fn peak(&self) -> usize {
        self.peak.load(Ordering::Relaxed)
    }

    pub fn denials(&self) -> usize {
        self.denials.load(Ordering::Relaxed)
    }

    fn charge(&self, bytes: usize) -> Result<(), AllocError> {
        self.requests.fetch_add(1, Ordering::Relaxed);
        let result = self
            .live
            .try_update(Ordering::AcqRel, Ordering::Acquire, |old| {
                old.checked_add(bytes).filter(|new| *new <= self.max_live)
            });
        match result {
            Ok(old) => {
                self.peak.fetch_max(old + bytes, Ordering::Relaxed);
                Ok(())
            }
            Err(_) => {
                self.denials.fetch_add(1, Ordering::Relaxed);
                Err(AllocError)
            }
        }
    }

    fn discharge(&self, bytes: usize) {
        self.live.fetch_sub(bytes, Ordering::AcqRel);
    }
}

unsafe impl Allocator for Budget {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        self.charge(layout.size())?;
        match System.allocate(layout) {
            Ok(memory) => Ok(memory),
            Err(error) => {
                self.discharge(layout.size());
                Err(error)
            }
        }
    }

    fn allocate_zeroed(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        self.charge(layout.size())?;
        match System.allocate_zeroed(layout) {
            Ok(memory) => Ok(memory),
            Err(error) => {
                self.discharge(layout.size());
                Err(error)
            }
        }
    }

    unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
        unsafe { System.deallocate(ptr, layout) };
        self.discharge(layout.size());
    }

    unsafe fn grow(
        &self,
        ptr: NonNull<u8>,
        old_layout: Layout,
        new_layout: Layout,
    ) -> Result<NonNull<[u8]>, AllocError> {
        let additional = new_layout.size() - old_layout.size();
        self.charge(additional)?;
        match unsafe { System.grow(ptr, old_layout, new_layout) } {
            Ok(memory) => Ok(memory),
            Err(error) => {
                self.discharge(additional);
                Err(error)
            }
        }
    }

    unsafe fn grow_zeroed(
        &self,
        ptr: NonNull<u8>,
        old_layout: Layout,
        new_layout: Layout,
    ) -> Result<NonNull<[u8]>, AllocError> {
        let additional = new_layout.size() - old_layout.size();
        self.charge(additional)?;
        match unsafe { System.grow_zeroed(ptr, old_layout, new_layout) } {
            Ok(memory) => Ok(memory),
            Err(error) => {
                self.discharge(additional);
                Err(error)
            }
        }
    }

    unsafe fn shrink(
        &self,
        ptr: NonNull<u8>,
        old_layout: Layout,
        new_layout: Layout,
    ) -> Result<NonNull<[u8]>, AllocError> {
        let resized = unsafe { System.shrink(ptr, old_layout, new_layout) }?;
        self.discharge(old_layout.size() - new_layout.size());
        Ok(resized)
    }
}


use std::hint::black_box;
use std::time::Instant;

struct BoundedCsr<'a> {
    offsets: Vec<usize, &'a Budget>,
    edges: Vec<usize, &'a Budget>,
}

fn try_build<'a>(nodes: usize, incidence: &[(usize, usize)], budget: &'a Budget)
    -> Result<BoundedCsr<'a>, &'static str> {
    let mut offsets = Vec::new_in(budget);
    offsets.try_reserve_exact(nodes.checked_add(1).ok_or("overflow")?)
        .map_err(|_| "offsets budget")?;
    offsets.resize(nodes + 1, 0);
    for &(source, _) in incidence {
        if source >= nodes { return Err("source outside universe"); }
        offsets[source + 1] += 1;
    }
    for i in 1..=nodes {
        offsets[i] += offsets[i - 1];
    }
    let mut cursor = Vec::new_in(budget);
    cursor.try_reserve_exact(nodes).map_err(|_| "cursor budget")?;
    cursor.extend_from_slice(&offsets[..nodes]);
    let mut edges = Vec::new_in(budget);
    edges.try_reserve_exact(incidence.len()).map_err(|_| "edges budget")?;
    edges.resize(incidence.len(), 0);
    for &(source, target) in incidence {
        let slot = &mut cursor[source];
        edges[*slot] = target;
        *slot += 1;
    }
    Ok(BoundedCsr { offsets, edges })
}

fn main() {
    let n = 512;
    let incidence = (0..n-1).map(|i| (i, i+1)).collect::<Vec<_>>();
    for bytes in [0, 2048, 4096, 8192, 12280, 12288, 16_384] {
        let budget = Budget::new(bytes);
        let start = Instant::now();
        let result = try_build(n, &incidence, &budget);
        let elapsed = start.elapsed().as_nanos();
        let ok = result.is_ok();
        if let Ok(ref g) = result {
            assert_eq!(g.offsets.len(), 513);
            assert_eq!(g.edges.len(), 511);
            assert_eq!(g.edges[0], 1);
            assert_eq!(g.edges[510], 511);
            black_box(g);
        }
        let peak = budget.peak();
        let live_before_drop = budget.live();
        drop(result);
        assert_eq!(budget.live(), 0, "budget must return to zero, even after failed reserve");
        assert!(peak <= bytes);
        println!("budget={bytes},success={ok},peak={peak},live_before_drop={live_before_drop},denials={},elapsed_ns={elapsed},live_after_drop={}",budget.denials(),budget.live());
        if bytes < 12_288 { assert!(!ok, "insufficient budget should fail cleanly"); }
        if bytes >= 16_384 { assert!(ok); }
    }
    println!("Rust 1.100 stable typed allocator bounded CSR PASS");
}
