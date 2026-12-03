//! Matched map workloads. Build data outside the measured construction phase.
//! Use the same binary source against both revisions; `cont1037_probe` enables
//! whole-heap counters, not a different container implementation.
use cfmd_allocator::{AllocationSnapshot, HeapProbe, PersistentAllocation};
use kernel_model::Value;
use kernel_persistent::PersistentOrdMap;
use std::{fmt::Debug, hint::black_box, time::Instant};

#[cfg(cont1037_probe)]
#[global_allocator]
static HEAP: HeapProbe = HeapProbe;

fn report(name: &str, phase: &str, start: Instant, a: AllocationSnapshot) {
    let elapsed = start.elapsed().as_secs_f64();
    let b = HeapProbe::snapshot();
    println!("CONT1037_MAP payload={name} phase={phase} alloc={} grow={} shrink={} free={} bytes={} live_before={} live_after={} seconds={elapsed:.9}", b.allocations-a.allocations,b.grows-a.grows,b.shrinks-a.shrinks,b.frees-a.frees,b.requested_bytes-a.requested_bytes,a.live_bytes,b.live_bytes);
}

fn workload<V: Clone + Eq + Debug>(name: &str, make: impl Fn(u64) -> V) {
    let n=100_000u64;
    let base_domain=PersistentAllocation::snapshot().live_bytes;
    let base_heap=HeapProbe::snapshot().live_bytes;
    let before=HeapProbe::snapshot();let t=Instant::now();
    let entries=(0..n).map(|k|(k,make(k))).collect::<Vec<_>>();
    report(name,"prepare",t,before);
    let before=HeapProbe::snapshot();let t=Instant::now();
    let source=PersistentOrdMap::from_sorted_unique_owned(entries).unwrap();
    report(name,"build",t,before);
    assert_eq!(source.len(),n as usize);
    let before=HeapProbe::snapshot();let t=Instant::now();
    for i in 0..n {let k=i*4093%n;black_box(source.get(&k).unwrap());assert_eq!(source.rank_of(&k),Some(k as usize));}
    let mut count=0;for(k,v)in &source {black_box(v);assert_eq!(*k,count);count+=1;}assert_eq!(count,n);
    report(name,"lookup_iter",t,before);
    let edits=(0..1024).map(|i|{let k=i*97; (k,if i%3==0{None}else{Some(make(k+n))})}).collect::<Vec<_>>();
    {
        let mut next=source.clone();let before=HeapProbe::snapshot();let t=Instant::now();
        assert!(next.patch_sorted_unique_owned(&edits));report(name,"pinned_patch",t,before);
        let mut index=0;
        source.visit_exact_changes(&next,|k,a,b|{let (expected,after)=&edits[index];assert_eq!(k,expected);assert!(a.is_some());assert_eq!(b,after.as_ref());index+=1;});
        assert_eq!(index,edits.len());
    }
    drop(edits);
    {
        let replacements=(0..256).map(|i|{let k=i*389;(k,make(k+n))}).collect::<Vec<_>>();
        let mut next=source.clone();let before=HeapProbe::snapshot();let t=Instant::now();
        for(k,v)in replacements{*next.get_mut(&k).unwrap()=v;}
        report(name,"pinned_get_mut",t,before);
        let mut count=0;source.visit_exact_changes(&next,|_,a,b|{assert!(a.is_some()&&b.is_some());count+=1;});assert_eq!(count,256);
    }
    {
        let mut next=source.clone();let before=HeapProbe::snapshot();let t=Instant::now();
        next.retain(|k,_|k%3!=0);report(name,"pinned_retain",t,before);
        assert!(next.keys().copied().eq((0..n).filter(|k|k%3!=0)));
    }
    {
        let suffix=(n..n+20_000).map(|k|(k,make(k))).collect::<Vec<_>>();
        let mut next=source.clone();let before=HeapProbe::snapshot();let t=Instant::now();
        assert!(next.append_disjoint_sorted_suffix(suffix));report(name,"pinned_append",t,before);
        assert!(next.keys().copied().eq(0..n+20_000));
    }
    assert!(source.keys().copied().eq(0..n));
    let pinned=source.clone();drop(source);assert_eq!(pinned.get(&77),Some(&make(77)));drop(pinned);
    assert_eq!(PersistentAllocation::snapshot().live_bytes,base_domain);
    assert_eq!(HeapProbe::snapshot().live_bytes,base_heap);
    println!("CONT1037_MAP payload={name} PASS");
}
fn main(){
    println!("CONT1037_MAP warmup");
    match std::env::args().nth(1).as_deref(){
        Some("scalar")=>workload("scalar",|k|k^0x5a5a),
        Some("value")=>workload("value",|k|Value::Seq(vec![Value::I64(k as i64),Value::Text(format!("payload-{k:016x}-{}","x".repeat(96)).into())].into())),
        Some("direct_value")=>workload("direct_value",|k|Value::Seq([Value::I64(k as i64),Value::Text("a long preexisting payload string without any intermediate heap allocation 0123456789".into())].into())),
        _=>panic!("scalar, value or direct_value"),
    }
}
