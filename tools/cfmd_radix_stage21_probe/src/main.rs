use cfmd_persistent_stage20_baseline as old;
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
            CALLS.with(|count| count.set(count.get() + 1));
            BYTES.with(|bytes| bytes.set(bytes.get() + layout.size() as u64));
        }
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        if TRACK.try_with(Cell::get).unwrap_or(false) {
            CALLS.with(|count| count.set(count.get() + 1));
            BYTES.with(|bytes| bytes.set(bytes.get() + size as u64));
        }
        unsafe { System.realloc(ptr, layout, size) }
    }
}

fn collect_new<const P: usize>(v: &new::PersistentVecWithPage<usize, P>) -> Vec<usize> {
    v.iter().copied().collect()
}
fn collect_old<const P: usize>(v: &old::PersistentVecWithPage<usize, P>) -> Vec<usize> {
    v.iter().copied().collect()
}

fn verify<const P: usize>() {
    let lengths = [0, 1, 2, 7, 8, 9, 15, 16, 17, 31, 32, 33, 255, 256, 257, 511, 512, 513, 8191, 8192, 8193, 16385, 65537, 262145];
    for length in lengths {
        let origin: Vec<usize> = (0..length).collect();
        let mut old = old::PersistentVecWithPage::<usize, P>::from_vec(origin.clone());
        let mut new = new::PersistentVecWithPage::<usize, P>::from_vec(origin.clone());
        let mut dense = origin.clone();
        let mut retained = vec![(origin, old.clone(), new.clone())];
        let rounds = if length > 65536 { 72 } else if length > 8192 { 120 } else { 430 };
        for step in 0usize..rounds {
            let opcode = (step * 13 + length) % 11;
            match opcode {
                0 | 5 => {
                    let value = length + 1_000_001 + step;
                    old.push(value);new.push(value);dense.push(value);
                }
                1 | 7 if !dense.is_empty() => {
                    let at = (step * 1789 + 17) % dense.len();
                    let expected = dense.remove(at);
                    assert_eq!(old.remove(at), expected);
                    assert_eq!(new.remove(at), expected);
                }
                2 if !dense.is_empty() => {
                    let at = (step * 997 + 3) % dense.len();
                    let expected = dense.swap_remove(at);
                    assert_eq!(old.swap_remove(at), expected);
                    assert_eq!(new.swap_remove(at), expected);
                }
                3 if dense.len() > 1 => {
                    let at = (step * 17 + 5) % dense.len();
                    let other = (step * 313 + 9) % dense.len();
                    old.swap(at, other);new.swap(at, other);dense.swap(at, other);
                }
                4 if !dense.is_empty() => {
                    let expected = dense.pop();
                    assert_eq!(old.pop(), expected);
                    assert_eq!(new.pop(), expected);
                }
                6 | 8 => {
                    let target = if dense.len() > 1024 {
                        (dense.len() / 3).saturating_add(step % 7)
                    } else {
                        dense.len() + step % (P * 2 + 1)
                    };
                    old.resize(target, step);new.resize(target, step);dense.resize(target, step);
                }
                9 if !dense.is_empty() => {
                    let at = (step * 19 + 7) % dense.len();
                    old.set(at, step + 77_777);new.set(at, step + 77_777);dense[at] = step + 77_777;
                }
                _ => {
                    let target = dense.len() + (P + step % 11);
                    old.resize_with(target, || step + 777);
                    new.resize_with(target, || step + 777);
                    dense.resize(target, step + 777);
                }
            }
            if step % 40 == 0 {
                retained.push((dense.clone(),old.clone(),new.clone()));
            }
            if step % 13 == 0 || step + 1 == rounds {
                assert_eq!(collect_old(&old), dense, "old P={P} len={length} step={step}");
                assert_eq!(collect_new(&new), dense, "new P={P} len={length} step={step}");
                assert_eq!(old.changed_indices(&retained[0].1), new.changed_indices(&retained[0].2));
                for (values,old_copy,new_copy) in &retained {
                    assert_eq!(old_copy.len(), values.len());
                    assert_eq!(new_copy.len(),values.len());
                    if !values.is_empty() {
                        assert_eq!(old_copy[values.len()/2], values[values.len()/2]);
                        assert_eq!(new_copy[values.len()/2], values[values.len()/2]);
                    }
                }
            }
        }
        for (values, old_copy, new_copy) in retained {
            assert_eq!(collect_old(&old_copy), values);
            assert_eq!(collect_new(&new_copy), values);
        }
        assert_eq!(old.as_slice(), dense.as_slice());
        assert_eq!(new.as_slice(), dense.as_slice());
    }
    println!("RADIX_STAGE21_DIFFERENTIAL PASS page={P} lengths=24 mixed_updates=success COW=immutable");
}

#[derive(Default, Clone, Copy)]
struct Sample { nanos: u128, calls: u64, bytes: u64 }
fn measure(f: impl FnOnce()) -> Sample {
    CALLS.with(|c|c.set(0)); BYTES.with(|b|b.set(0));
    TRACK.with(|t| t.set(true));
    let start=Instant::now(); f(); let nanos=start.elapsed().as_nanos();
    TRACK.with(|t| t.set(false));
    Sample{nanos,calls:CALLS.with(Cell::get),bytes:BYTES.with(Cell::get)}
}
fn median(mut v: Vec<u128>) -> u128 { v.sort_unstable(); v[v.len()/2] }
fn run_old(v: &mut old::PersistentVec<usize>, kind: &str, n:usize) {
    match kind {
        "truncate" => v.resize(3, 0),
        "pop" => { for _ in 0..n {black_box(v.pop());} },
        "swap" => {for i in 0..n {v.swap(i%v.len(),(i*71+3)%v.len());}},
        "swap_remove" => {for i in 0..n {black_box(v.swap_remove((i*31+3)%v.len()));}},
        "remove" => {for i in 0..n {black_box(v.remove((i*31+3)%v.len()));}},
        "resize_tail" => {for i in 0..n {v.resize(v.len()+17,i);}},
        _ => unreachable!(),
    }
}
fn run_new(v: &mut new::PersistentVec<usize>, kind: &str, n:usize) {
    match kind {
        "truncate" => v.resize(3, 0),
        "pop" => { for _ in 0..n {black_box(v.pop());} },
        "swap" => {for i in 0..n {v.swap(i%v.len(),(i*71+3)%v.len());}},
        "swap_remove" => {for i in 0..n {black_box(v.swap_remove((i*31+3)%v.len()));}},
        "remove" => {for i in 0..n {black_box(v.remove((i*31+3)%v.len()));}},
        "resize_tail" => {for i in 0..n {v.resize(v.len()+17,i);}},
        _ => unreachable!(),
    }
}
fn bench() {
    println!("kind,len,held,n,old_calls,new_calls,old_bytes,new_bytes,old_ns_p50,new_ns_p50,old_ns_p95,new_ns_p95");
    for (kind,len,n) in [("truncate",8192,1),("truncate",262144,1),("pop",8192,96),("swap",8192,96),("swap_remove",8192,96),("remove",8192,24),("resize_tail",257,24)] {
        for held in [false,true] {
            let mut older=Vec::new(); let mut newer=Vec::new();
            for i in 0..17 {
                let baseline_old=old::PersistentVec::from_vec((0..len).collect());
                let baseline_new=new::PersistentVec::from_vec((0..len).collect());
                let mut left=baseline_old.clone(); let mut right=baseline_new.clone();
                let old_hold=held.then_some(baseline_old);
                let new_hold=held.then_some(baseline_new);
                let (a,b)=if i%2==0 {
                    (measure(||run_old(&mut left,kind,n)),measure(||run_new(&mut right,kind,n)))
                } else {
                    let b=measure(||run_new(&mut right,kind,n));
                    let a=measure(||run_old(&mut left,kind,n));(a,b)
                };
                assert_eq!(left.iter().copied().collect::<Vec<_>>(),right.iter().copied().collect::<Vec<_>>());
                black_box((&old_hold,&new_hold));
                older.push(a);newer.push(b);
            }
            let (a,b)=(median(older.iter().map(|s|s.calls as u128).collect()),median(newer.iter().map(|s|s.calls as u128).collect()));
            let (ab,bb)=(median(older.iter().map(|s|s.bytes as u128).collect()),median(newer.iter().map(|s|s.bytes as u128).collect()));
            let (an,bn)=(median(older.iter().map(|s|s.nanos).collect()),median(newer.iter().map(|s|s.nanos).collect()));
            let mut ax:Vec<_>=older.iter().map(|s|s.nanos).collect(); let mut bx:Vec<_>=newer.iter().map(|s|s.nanos).collect();ax.sort_unstable();bx.sort_unstable();
            println!("{kind},{len},{held},{n},{a},{b},{ab},{bb},{an},{bn},{},{}",ax[15],bx[15]);
        }
    }
}
fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("verify") => {verify::<8>();verify::<256>();},
        Some("bench") => bench(),
        _ => panic!("use verify or bench"),
    }
}
