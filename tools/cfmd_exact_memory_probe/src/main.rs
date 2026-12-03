#![allow(dead_code)]
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::hint::black_box;
use std::time::Instant;

use kernel_exact::ExactNatural as New;
use cfmd_exact_baseline_stage5::ExactNatural as Old;

thread_local! {
    static ACTIVE: Cell<bool> = const { Cell::new(false) };
    static ALLOCS: Cell<u64> = const { Cell::new(0) };
    static REALLOCS: Cell<u64> = const { Cell::new(0) };
}
struct Recorder;
#[global_allocator]
static GLOBAL: Recorder = Recorder;
unsafe impl GlobalAlloc for Recorder {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        if ACTIVE.try_with(|c| c.get()).unwrap_or(false) {
            let _ = ALLOCS.try_with(|c| c.set(c.get() + 1));
        }
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) { unsafe { System.dealloc(p,l); } }
    unsafe fn realloc(&self,p:*mut u8,l:Layout,n:usize)->*mut u8 {
        if ACTIVE.try_with(|c| c.get()).unwrap_or(false) {
            let _ = REALLOCS.try_with(|c| c.set(c.get() + 1));
        }
        unsafe { System.realloc(p,l,n) }
    }
}
fn track<T>(f: impl FnOnce() -> T) -> (T,u64,u64) {
    ALLOCS.with(|v| v.set(0));
    REALLOCS.with(|v| v.set(0));
    ACTIVE.with(|v| v.set(true));
    let result = f();
    ACTIVE.with(|v| v.set(false));
    (result,ALLOCS.with(Cell::get),REALLOCS.with(Cell::get))
}
fn next(s: &mut u64)->u64 { *s ^= *s << 13; *s ^= *s >> 7; *s ^= *s << 17; *s }
fn limbs(n:usize, seed:u64) -> Vec<u64> {
    let mut state=seed;
    let mut v = (0..n).map(|i| {
        let mut x=next(&mut state);
        if i % 7 == 0 { x=u64::MAX; }
        if i % 11 == 3 { x=1; }
        x
    }).collect::<Vec<_>>();
    if let Some(x)=v.last_mut() { *x |= 1; }
    v
}
fn mk_old(a:&[u64])->Old {
    let mut r=Old::zero();
    for (i,&v) in a.iter().enumerate() {
        if v != 0 { r.add_assign(&Old::from_shifted_u64(v,i*64)); }
    }
    r
}
fn mk_new(a:&[u64])->New {
    let mut r=New::zero();
    for (i,&v) in a.iter().enumerate() {
        if v != 0 { r.add_assign(&New::from_shifted_u64(v,i*64)); }
    }
    r
}
fn equal(x:&Old,y:&New) -> bool {
    x.bit_len()==y.bit_len() && (0..x.bit_len()).all(|i|x.bit(i)==y.bit(i))
}
fn correctness() {
    let mut st=0xF00DFACE12345678;
    let mut tests=0u64;
    for n in [0,1,2,3,4,8,16,32,64,128] {
        for m in [0,1,2,3,4,8,16,32,64] {
            for variant in 0..40 {
                let mut l=limbs(n,next(&mut st));
                let mut r=limbs(m,next(&mut st));
                if variant % 7 == 0 { l.fill(u64::MAX); }
                if variant % 11 == 0 { r.fill(u64::MAX); }
                if variant % 13 == 0 { l.fill(0); }
                if variant % 17 == 0 { r.fill(0); }
                let (x,y)=(mk_old(&l), mk_new(&l));
                let (a,b)=(mk_old(&r), mk_new(&r));
                assert!(equal(&x,&y),"init left n={n} m={m}");
                let mut xx=x.clone(); let mut yy=y.clone();
                xx.multiply_assign(&a); yy.multiply_assign(&b);
                assert!(equal(&xx,&yy),"multiplication n={n} m={m} v={variant}");
                let mut xx=x.clone(); let mut yy=y.clone();
                let v=(next(&mut st) as u128) | (next(&mut st) as u128)<<64;
                xx.add_u128(v); yy.add_u128(v);
                assert!(equal(&xx,&yy),"addition n={n} m={m} v={variant}");
                tests+=2;
            }
        }
    }
    println!("correctness_cases={tests} status=PASS");
}
fn python_oracle() {
    let path=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("data/oracle_vectors.tsv");
    let data=std::fs::read_to_string(&path).expect("Python oracle vectors required");
    let mut count=0;
    for (line_number,line) in data.lines().enumerate() {
        let cols=line.split('\t').collect::<Vec<_>>();
        assert_eq!(cols.len(),5,"oracle schema at line {}",line_number+1);
        let parse=|text:&str| -> Vec<u64> {
            if text.is_empty() {return Vec::new();}
            text.split(',').map(|hex|u64::from_str_radix(hex,16).unwrap()).collect()
        };
        let a=mk_new(&parse(cols[0]));
        let b=mk_new(&parse(cols[1]));
        let mut product=a.clone();
        product.multiply_assign(&b);
        assert_eq!(product.to_decimal_string(),cols[3],"Python product line {}",line_number+1);
        let mut added=a;
        added.add_u128(cols[2].parse::<u128>().unwrap());
        assert_eq!(added.to_decimal_string(),cols[4],"Python addition line {}",line_number+1);
        count+=2;
    }
    println!("python_bigint_oracle_cases={count} status=PASS");
}
fn median(v:&mut [u128])->u128 { v.sort_unstable();v[v.len()/2] }
fn benchmark(n:usize,m:usize,iterations:usize) {
    let lhs=limbs(n,0xACED12);
    let rhs=limbs(m,0xC0FFEE);
    let a=mk_old(&lhs); let b=mk_old(&rhs);
    let x=mk_new(&lhs); let y=mk_new(&rhs);
    let (_,oa,or)=track(||{let mut t=a.clone(); t.multiply_assign(&b);black_box(t);});
    let (_,na,nr)=track(||{let mut t=x.clone(); t.multiply_assign(&y);black_box(t);});
    let (_,oa1,or1)=track(||{let mut t=mk_old(&lhs);t.multiply_assign(&b);black_box(t);});
    let (_,na1,nr1)=track(||{let mut t=mk_new(&lhs);t.multiply_assign(&y);black_box(t);});
    // The raw counts above include cloning or construction; subtract them via a separate baseline.
    let (_,oc,ocr)=track(||{black_box(a.clone());});
    let (_,nc,ncr)=track(||{black_box(x.clone());});
    let mut old_times=Vec::new(); let mut new_times=Vec::new();
    for round in 0..9 {
        for variant in [round%2,1-round%2] {
            let start=Instant::now();
            for _ in 0..iterations {
                if variant==0 {
                    let mut val=black_box(a.clone()); val.multiply_assign(black_box(&b)); black_box(val);
                } else {
                    let mut val=black_box(x.clone()); val.multiply_assign(black_box(&y)); black_box(val);
                }
            }
            let elapsed=start.elapsed().as_nanos()/(iterations as u128);
            if variant==0 { old_times.push(elapsed); } else {new_times.push(elapsed);}
        }
    }
    println!("mul,{n},{m},{iterations},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",median(&mut old_times),median(&mut new_times),oa.saturating_sub(oc),or.saturating_sub(ocr),na.saturating_sub(nc),nr.saturating_sub(ncr),oa1,or1,na1,nr1,oc,ocr,nc,ncr);
}
fn add_bench(n:usize,iterations:usize) {
    let lhs=limbs(n,0xACED12);
    let a=mk_old(&lhs);let x=mk_new(&lhs);
    let v=u128::MAX;
    let (_,oa,or)=track(||{let mut t=a.clone(); t.add_u128(v);black_box(t);});
    let (_,na,nr)=track(||{let mut t=x.clone(); t.add_u128(v);black_box(t);});
    let (_,oc,ocr)=track(||{black_box(a.clone());});
    let (_,nc,ncr)=track(||{black_box(x.clone());});
    let mut old=Vec::new();let mut new=Vec::new();
    for round in 0..9 {
        for variant in [round%2,1-round%2] {
            let start=Instant::now();
            for _ in 0..iterations {
                if variant==0 { let mut t=black_box(a.clone()); t.add_u128(black_box(v)); black_box(t); }
                else {let mut t=black_box(x.clone());t.add_u128(black_box(v));black_box(t);}
            }
            let elapsed=start.elapsed().as_nanos()/iterations as u128;
            if variant==0 {old.push(elapsed);}else{new.push(elapsed);}
        }
    }
    println!("add,{n},1,{iterations},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",median(&mut old),median(&mut new),oa.saturating_sub(oc),or.saturating_sub(ocr),na.saturating_sub(nc),nr.saturating_sub(ncr),0,0,0,0,oc,ocr,nc,ncr);
}
fn main() {
    let mode=std::env::args().nth(1).unwrap_or_else(||"correct".into());
    match mode.as_str() {
        "correct"=>correctness(),
        "oracle"=>python_oracle(),
        "bench"=>{
            println!("op,lhs_limbs,rhs_limbs,iterations,old_ns,new_ns,old_alloc,old_realloc,new_alloc,new_realloc,old_cold_alloc,old_cold_realloc,new_cold_alloc,new_cold_realloc,old_clone_alloc,old_clone_realloc,new_clone_alloc,new_clone_realloc");
            for (n,m,iterations) in [(1,1,100000),(2,2,100000),(4,4,80000),(8,8,30000),(32,32,7000),(128,128,500),(128,1,10000),(1,128,10000)] {benchmark(n,m,iterations);}
            for (n,iterations) in [(0,200000),(1,200000),(4,100000),(32,20000)] {add_bench(n,iterations);}
        },
        _=>panic!("unknown mode"),
    }
}
