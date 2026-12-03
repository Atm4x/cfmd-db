use cfmd_cont883_prod_baseline::PersistentVecWithPage as Baseline;
use kernel_persistent::PersistentVecWithPage as Candidate;
use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
    env,
    hint::black_box,
    time::Instant,
};

thread_local! {
    static TRACKING: Cell<bool> = const { Cell::new(false) };
    static CALLS: Cell<u64> = const { Cell::new(0) };
    static BYTES: Cell<u64> = const { Cell::new(0) };
}

struct TrackingAllocator;

unsafe impl GlobalAlloc for TrackingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        TRACKING
            .try_with(|flag| {
                if flag.get() {
                    CALLS.with(|calls| calls.set(calls.get() + 1));
                    BYTES.with(|bytes| bytes.set(bytes.get() + layout.size() as u64));
                }
            })
            .ok();
        unsafe { System.alloc(layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        TRACKING
            .try_with(|flag| {
                if flag.get() {
                    CALLS.with(|calls| calls.set(calls.get() + 1));
                    BYTES.with(|bytes| bytes.set(bytes.get() + layout.size() as u64));
                }
            })
            .ok();
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        TRACKING
            .try_with(|flag| {
                if flag.get() {
                    CALLS.with(|calls| calls.set(calls.get() + 1));
                    BYTES.with(|bytes| bytes.set(bytes.get() + new_size as u64));
                }
            })
            .ok();
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOC: TrackingAllocator = TrackingAllocator;

trait Trial: Clone {
    fn new(n: usize) -> Self;
    fn truncate_to(&mut self, n: usize);
    fn swap_at(&mut self, a: usize, b: usize);
    fn remove_at(&mut self, i: usize) -> usize;
    fn swap_remove_at(&mut self, i: usize) -> usize;
    fn pop_last(&mut self) -> Option<usize>;
    fn len(&self) -> usize;
    fn first(&self) -> usize;
}
macro_rules! impl_trial {
    ($ty:ty) => {
        impl Trial for $ty {
            fn new(n: usize) -> Self {
                (0..n).collect()
            }
            fn truncate_to(&mut self, n: usize) {
                self.resize(n, 0);
            }
            fn swap_at(&mut self, a: usize, b: usize) {
                self.swap(a, b);
            }
            fn remove_at(&mut self, i: usize) -> usize {
                self.remove(i)
            }
            fn swap_remove_at(&mut self, i: usize) -> usize {
                self.swap_remove(i)
            }
            fn pop_last(&mut self) -> Option<usize> {
                self.pop()
            }
            fn len(&self) -> usize {
                self.len()
            }
            fn first(&self) -> usize {
                self[0]
            }
        }
    };
}
impl_trial!(Candidate<usize,32>);
impl_trial!(Baseline<usize,32>);

fn measure<V: Trial>(case: &str, held: bool, instrument: bool) -> (f64, u64, u64) {
    let rows = if case == "truncate" { 262144 } else { 8192 };
    let mut vec = V::new(rows);
    let pinned = held.then(|| vec.clone());
    CALLS.with(|cell| cell.set(0));
    BYTES.with(|cell| cell.set(0));
    if instrument {
        TRACKING.with(|cell| cell.set(true));
    }
    let start = Instant::now();
    match case {
        "truncate" => vec.truncate_to(3),
        "pop" => {
            for _ in 0..96 {
                black_box(vec.pop_last());
            }
        }
        "swap" => {
            for i in 0..96 {
                vec.swap_at((i * 97 + 3) % rows, (rows - 1 - i * 11) % rows);
            }
        }
        "remove" => {
            for i in 0..24 {
                black_box(vec.remove_at((i * 137 + 5) % (vec.len() / 2)));
            }
        }
        "swap_remove" => {
            for i in 0..96 {
                black_box(vec.swap_remove_at((i * 137 + 5) % (vec.len() / 2)));
            }
        }
        _ => panic!("invalid case"),
    }
    let us = start.elapsed().as_secs_f64() * 1e6;
    TRACKING.with(|cell| cell.set(false));
    let calls = CALLS.with(Cell::get);
    let bytes = BYTES.with(Cell::get);
    assert_eq!(
        vec.len(),
        if case == "swap" {
            rows
        } else if case == "truncate" {
            3
        } else if case == "remove" {
            rows - 24
        } else {
            rows - 96
        }
    );
    if case != "swap" {
        assert_eq!(vec.first(), 0);
    }
    if let Some(pinned) = pinned {
        assert_eq!(pinned.len(), rows);
        assert_eq!(pinned.first(), 0);
    }
    black_box(vec);
    (us, calls, bytes)
}

fn quantiles(mut values: Vec<f64>) -> (f64, f64, f64) {
    values.sort_by(f64::total_cmp);
    let n = values.len();
    (values[n / 2], values[n * 95 / 100], values[n * 99 / 100])
}
fn main() {
    let args: Vec<String> = env::args().collect();
    assert!(args.len() == 4, "usage: bench case held samples");
    let case = args[1].as_str();
    let held = args[2] == "held";
    let n = args[3].parse::<usize>().unwrap();
    assert!(n >= 10);
    let rotate = env::var("CONT883_ROTATE")
        .unwrap_or_default()
        .parse::<usize>()
        .unwrap_or(0);
    let instrument = env::var("CONT883_ALLOC").ok().as_deref() == Some("1");
    let mut baseline = Vec::new();
    let mut candidate = Vec::new();
    let mut base_calls = 0;
    let mut cand_calls = 0;
    let mut base_bytes = 0;
    let mut cand_bytes = 0;
    for i in 0..n {
        let mut one = |old: bool| {
            if old {
                let (dur, calls, bytes) = measure::<Baseline<usize, 32>>(case, held, instrument);
                baseline.push(dur);
                base_calls += calls;
                base_bytes += bytes;
            } else {
                let (dur, calls, bytes) = measure::<Candidate<usize, 32>>(case, held, instrument);
                candidate.push(dur);
                cand_calls += calls;
                cand_bytes += bytes;
            }
        };
        if (i + rotate) % 2 == 0 {
            one(true);
            one(false)
        } else {
            one(false);
            one(true)
        }
    }
    let (o50, o95, o99) = quantiles(baseline);
    let (n50, n95, n99) = quantiles(candidate);
    println!(
        "{case},{held},{n},{o50:.3},{o95:.3},{o99:.3},{n50:.3},{n95:.3},{n99:.3},{base_calls},{cand_calls},{base_bytes},{cand_bytes}"
    );
}
