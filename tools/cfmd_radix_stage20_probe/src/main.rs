use cfmd_persistent_stage19_baseline as old;
use kernel_persistent as new;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::hint::black_box;
use std::time::Instant;

struct Counting;
thread_local! {
    static COUNT: Cell<bool> = const { Cell::new(false) };
    static CALLS: Cell<u64> = const { Cell::new(0) };
    static BYTES: Cell<u64> = const { Cell::new(0) };
}
#[cfg(not(feature = "raw"))]
#[global_allocator]
static ALLOC: Counting = Counting;
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if COUNT.try_with(Cell::get).unwrap_or(false) {
            CALLS.with(|x| x.set(x.get() + 1));
            BYTES.with(|x| x.set(x.get() + layout.size() as u64));
        }
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new: usize) -> *mut u8 {
        if COUNT.try_with(Cell::get).unwrap_or(false) {
            CALLS.with(|x| x.set(x.get() + 1));
            BYTES.with(|x| x.set(x.get() + new as u64));
        }
        unsafe { System.realloc(ptr, layout, new) }
    }
}
#[derive(Debug, Copy, Clone, Default)]
struct Sample { ns: u128, calls: u64, bytes: u64 }
fn measure(f: impl FnOnce()) -> Sample {
    CALLS.with(|x| x.set(0)); BYTES.with(|x| x.set(0));
    COUNT.with(|x| x.set(true));
    let start = Instant::now(); f();
    let ns = start.elapsed().as_nanos();
    COUNT.with(|x| x.set(false));
    Sample { ns, calls: CALLS.with(Cell::get), bytes: BYTES.with(Cell::get) }
}
fn percent(mut x: Vec<u128>, numer: usize, denom: usize) -> u128 {
    x.sort_unstable(); x[(x.len()-1)*numer/denom]
}
fn check() {
    for len in [0,1,3,7,31,255,256,257,511,512,1024,8191,8192,8193,16385,65537,262145] {
        let source: Vec<usize> = (0..len).collect();
        let mut left = old::PersistentVec::from_vec(source.clone());
        let mut right = new::PersistentVec::from_vec(source.clone());
        let left_snap = left.clone(); let right_snap = right.clone();
        let mut oracle=source.clone();
        for k in 0_usize..1001 {
            if !oracle.is_empty() {
                let idx = (k.wrapping_mul(92821) + 777) % oracle.len();
                let v = 100_000+k;
                left.set(idx,v); right.set(idx,v); oracle[idx]=v;
            }
            if k%17 == 0 {
                let v = 1_000_000+k;
                left.push(v);right.push(v);oracle.push(v);
            }
            if k%31 == 0 && !oracle.is_empty() {
                let index=oracle.len()-1;
                left.set(index,k); right.set(index,k);oracle[index]=k;
            }
            if k%37 == 0 {
                assert_eq!(left_snap.iter().copied().collect::<Vec<_>>(),source);
                assert_eq!(right_snap.iter().copied().collect::<Vec<_>>(),source);
            }
        }
        assert_eq!(left.iter().copied().collect::<Vec<_>>(),oracle);
        assert_eq!(right.iter().copied().collect::<Vec<_>>(),oracle);
        assert_eq!(left.changed_indices(&left_snap),right.changed_indices(&right_snap));
        assert_eq!(left.as_slice(),oracle.as_slice());
        assert_eq!(right.as_slice(),oracle.as_slice());
        assert_eq!(left_snap.as_slice(),source.as_slice());
        assert_eq!(right_snap.as_slice(),source.as_slice());
    }
    println!("STAGE20_RADIX_DIFFERENTIAL PASS lengths=17 mutations_per_length=1001 snapshots=unchanged changes=exact pages_8192_boundary=PASS");
}
fn bench() {
    println!("case,len,held,old_allocs,new_allocs,old_bytes,new_bytes,old_ns_p50,new_ns_p50,old_ns_p95,new_ns_p95");
    for len in [256,512,8192,65536] {
        for held in [false,true] {
            for kind in ["hot", "scatter", "append"] {
                let mut a=Vec::new();let mut b=Vec::new();
                for rep in 0..17 {
                    let old_values=old::PersistentVec::from_vec((0..len).collect());
                    let new_values=new::PersistentVec::from_vec((0..len).collect());
                    let mut x=old_values.clone();let mut y=new_values.clone();
                    let old_keep=held.then_some(old_values);
                    let new_keep=held.then_some(new_values);
                    let ops=if kind=="append" {512} else {1024};
                    let test_old=|| {
                        for k in 0..ops {
                            if kind=="append" {x.push(len+k);} else {
                                let idx=if kind=="hot" {k%32} else {(k*71)%len};
                                x.set(idx,len+k);
                            }
                        }
                        black_box(x.get(0));
                    };
                    let test_new=|| {
                        for k in 0..ops {
                            if kind=="append" {y.push(len+k);} else {
                                let idx=if kind=="hot" {k%32} else {(k*71)%len};
                                y.set(idx,len+k);
                            }
                        }
                        black_box(y.get(0));
                    };
                    if rep%2==0 {a.push(measure(test_old));b.push(measure(test_new));}
                    else {b.push(measure(test_new));a.push(measure(test_old));}
                    assert_eq!(x.iter().copied().collect::<Vec<_>>(),y.iter().copied().collect::<Vec<_>>());
                    if let Some(keep)=old_keep {assert_eq!(keep.len(),len);}
                    if let Some(keep)=new_keep {assert_eq!(keep.len(),len);}
                }
                let med=|x: &[Sample],f:fn(&Sample)->u128| percent(x.iter().map(f).collect(),1,2);
                let p95=|x: &[Sample]|percent(x.iter().map(|s|s.ns).collect(),95,100);
                println!("{kind},{len},{held},{},{},{},{},{},{},{},{}",med(&a,|s|s.calls as u128),med(&b,|s|s.calls as u128),med(&a,|s|s.bytes as u128),med(&b,|s|s.bytes as u128),med(&a,|s|s.ns),med(&b,|s|s.ns),p95(&a),p95(&b));
            }
        }
    }
}
fn construct() {
    println!("case,len,old_allocs,new_allocs,old_bytes,new_bytes,old_ns_p50,new_ns_p50,old_ns_p95,new_ns_p95");
    for len in [256,8192,65536,262144] {
        for case in ["from_vec", "resize"] {
            let mut a=Vec::new();let mut b=Vec::new();
            for rep in 0..17 {
                let mut left=old::PersistentVec::from_vec(vec![0_usize;256]);
                let mut right=new::PersistentVec::from_vec(vec![0_usize;256]);
                let test_left=|| {
                    if case=="from_vec" {
                        left=old::PersistentVec::from_vec(vec![7_usize;len]);
                    } else { left.resize(len,7); }
                    black_box(left.len());
                };
                let test_right=|| {
                    if case=="from_vec" {
                        right=new::PersistentVec::from_vec(vec![7_usize;len]);
                    } else { right.resize(len,7); }
                    black_box(right.len());
                };
                if rep%2==0 {a.push(measure(test_left));b.push(measure(test_right));}
                else {b.push(measure(test_right));a.push(measure(test_left));}
                assert_eq!(left.iter().copied().collect::<Vec<_>>(),right.iter().copied().collect::<Vec<_>>());
            }
            let med=|x: &[Sample],f:fn(&Sample)->u128| percent(x.iter().map(f).collect(),1,2);
            let p95=|x: &[Sample]|percent(x.iter().map(|s|s.ns).collect(),95,100);
            println!("{case},{len},{},{},{},{},{},{},{},{}",med(&a,|s|s.calls as u128),med(&b,|s|s.calls as u128),med(&a,|s|s.bytes as u128),med(&b,|s|s.bytes as u128),med(&a,|s|s.ns),med(&b,|s|s.ns),p95(&a),p95(&b));
        }
    }
}
fn main() { match std::env::args().nth(1).as_deref() { Some("bench")=>bench(),Some("construct")=>construct(), _=>check() } }
