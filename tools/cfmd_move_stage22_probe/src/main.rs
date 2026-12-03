use cfmd_persistent_stage21_baseline as old;
use kernel_persistent as new;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::hint::black_box;
use std::time::Instant;

struct AllocationCount;
thread_local! {
    static TRACK: Cell<bool> = const { Cell::new(false) };
    static CALLS: Cell<u64> = const { Cell::new(0) };
    static BYTES: Cell<u64> = const { Cell::new(0) };
}
#[cfg(not(feature = "raw"))]
#[global_allocator]
static ALLOCATOR: AllocationCount = AllocationCount;
unsafe impl GlobalAlloc for AllocationCount {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if TRACK.try_with(Cell::get).unwrap_or(false) {
            CALLS.with(|v| v.set(v.get() + 1));
            BYTES.with(|v| v.set(v.get() + layout.size() as u64));
        }
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        if TRACK.try_with(Cell::get).unwrap_or(false) {
            CALLS.with(|v| v.set(v.get() + 1));
            BYTES.with(|v| v.set(v.get() + size as u64));
        }
        unsafe { System.realloc(ptr, layout, size) }
    }
}
#[derive(Clone, Copy)]
struct Sample { ns: u128, calls: u64, bytes: u64 }
fn measure(f: impl FnOnce()) -> Sample {
    CALLS.with(|c| c.set(0));
    BYTES.with(|b| b.set(0));
    TRACK.with(|t| t.set(true));
    let start = Instant::now();
    f();
    let ns = start.elapsed().as_nanos();
    TRACK.with(|t| t.set(false));
    Sample { ns, calls: CALLS.with(Cell::get), bytes: BYTES.with(Cell::get) }
}
fn operation_old<T: Clone, const P: usize>(v: &mut old::PersistentVecWithPage<T, P>, op: &str) {
    let at = 17;
    match op {
        "swap" => v.swap(at, v.len()-2),
        "swap_remove" => { black_box(v.swap_remove(at)); }
        "remove" => { black_box(v.remove(at)); }
        _ => panic!("unknown operation"),
    }
}
fn operation_new<T: Clone, const P: usize>(v: &mut new::PersistentVecWithPage<T, P>, op: &str) {
    let at = 17;
    match op {
        "swap" => v.swap(at, v.len()-2),
        "swap_remove" => { black_box(v.swap_remove(at)); }
        "remove" => { black_box(v.remove(at)); }
        _ => panic!("unknown operation"),
    }
}
fn trial<T: Clone + PartialEq + std::fmt::Debug, const P: usize>(
    values: Vec<T>, typ: &str, operation: &str, held: bool, round: usize
) {
    let old_source = old::PersistentVecWithPage::<T,P>::from_vec(values.clone());
    let new_source = new::PersistentVecWithPage::<T,P>::from_vec(values);
    let (mut oldv, old_hold) = if held { (old_source.clone(), Some(old_source)) } else { (old_source, None) };
    let (mut newv, new_hold) = if held { (new_source.clone(), Some(new_source)) } else { (new_source, None) };
    let (a,b) = if round%2 == 0 {
        (measure(||operation_old(&mut oldv,operation)),measure(||operation_new(&mut newv,operation)))
    } else {
        let b=measure(||operation_new(&mut newv,operation));
        let a=measure(||operation_old(&mut oldv,operation));
        (a,b)
    };
    assert_eq!(oldv.iter().collect::<Vec<_>>(),newv.iter().collect::<Vec<_>>());
    if let (Some(x),Some(y))=(old_hold.as_ref(),new_hold.as_ref()) {
        assert_eq!(x.iter().collect::<Vec<_>>(),y.iter().collect::<Vec<_>>());
    }
    println!("{typ},{P},{operation},{held},{round},{},{},{},{},{},{}",a.ns,b.ns,a.calls,b.calls,a.bytes,b.bytes);
}
fn run<const P: usize>(rounds: usize) {
    for kind in ["usize","string256"] {
        for op in ["swap","swap_remove","remove"] {
            for held in [false,true] {
                for i in 0..rounds {
                    match kind {
                        "usize" => trial::<usize,P>((0..1024).collect(), kind, op, held, i),
                        "string256" => trial::<String,P>((0..1024).map(|n|format!("{n:08}-{}", "z".repeat(256))).collect(),kind,op,held,i),
                        _ => unreachable!()
                    }
                }
            }
        }
    }
}
fn main() {
    println!("kind,page,operation,held,round,old_ns,new_ns,old_calls,new_calls,old_bytes,new_bytes");
    let rounds = std::env::args().nth(1).and_then(|s|s.parse().ok()).unwrap_or(35);
    run::<32>(rounds);
    run::<256>(rounds);
}
