use cfmd::{CfmdEntity,CfmdSchema,CommitOutcome,Database,EntitySet,Id,Storage,TransactionId};
use std::io::Write;
use std::time::Instant;

#[cfg(alloc_probe)]
#[global_allocator]
static HEAP: cfmd_allocator::HeapProbe = cfmd_allocator::HeapProbe;
#[cfg(alloc_probe)]
fn snapshot(phase:&str){
    use cfmd_allocator::{HeapProbe,KernelAllocationCensus};
    let d=KernelAllocationCensus::snapshot();
    for (name,a) in [("global",HeapProbe::snapshot()),("persistent",d.persistent),("native",d.native),("physical",d.physical),("metadata",d.metadata),("history",d.history),("history_scratch",d.history_scratch),("journal",d.journal),("codec",d.codec),("value",d.value)] {
        println!("ALLOC_TOTAL,{phase},{name},{},{},{},{},{},{}",a.allocations,a.grows,a.frees,a.requested_bytes,a.live_bytes,a.peak_live_bytes);
    }
}
#[cfg(not(alloc_probe))]
fn snapshot(_: &str){}
#[cfg(alloc_probe)]
fn trim_diagnostic(){
    if std::env::var_os("CFMD_LARGE_PROBE_TRIM").is_none(){return;}
    unsafe extern "C"{fn malloc_trim(pad:usize)->std::ffi::c_int;}
    event("begin","allocator_trim_diagnostic");
    let result=unsafe{malloc_trim(0)};
    println!("TRIM,{result}");std::thread::sleep(std::time::Duration::from_millis(100));
    event("end","allocator_trim_diagnostic");
}
#[cfg(not(alloc_probe))]
fn trim_diagnostic(){}

#[derive(Debug,Clone,CfmdEntity)]
#[cfmd(key="cont1051.bench.item", authoritative)]
struct Item { #[cfmd(id)] id: Id<Item>, value: i64 }
#[derive(CfmdSchema)]
struct Model { items: EntitySet<Item> }
// Opt-in isolated owner census: same public workload, never a timing sample.
// Read proc synchronously at the exact boundary using bounded stack buffers.
#[cfg(target_os = "linux")]
fn exact_resident(phase:&str) {
    use std::io::Read;
    let mut buffer=[0;8192];
    let files=[("/proc/self/status","status",&["VmRSS:","VmHWM:","RssAnon:","RssFile:","RssShmem:"][..]),
        ("/proc/self/smaps_rollup","smaps",&["Rss:","Pss:","Pss_Anon:","Pss_File:","Pss_Shmem:","Anonymous:","Private_Dirty:"][..]),
        ("/proc/self/io","io",&["read_bytes:","write_bytes:","rchar:","wchar:"][..])];
    for (path,kind,keys) in files {
        if let Ok(mut f)=std::fs::File::open(path) {
            let mut used=0;
            while used<buffer.len(){
                match f.read(&mut buffer[used..]){Ok(0)|Err(_)=>break,Ok(n)=>used+=n}
            }
            if let Ok(text)=std::str::from_utf8(&buffer[..used]){
                for line in text.lines(){
                    if let Some((id,value))=line.split_once(':'){
                        if keys.iter().any(|k|k.strip_suffix(':')==Some(id)){
                            if let Some(k)=value.split_whitespace().next(){println!("EXACT_PROC,{phase},{kind},{id},{k}");}
                        }
                    }
                }
            }
        }
    }
}
#[cfg(not(target_os = "linux"))]
fn exact_resident(_: &str){}
fn event(kind:&str,phase:&str) {
    println!("EVENT,{kind},{phase}");if kind=="end"{snapshot(phase);exact_resident(phase);}std::io::stdout().flush().unwrap();
}
fn verify(db:&Database,n:u64,full_count:bool)->Result<(),Box<dyn std::error::Error>>{
    let ctx=db.context::<Model>()?;
    let ids=[1,(n/4).max(1),(n/2).max(1),(n-10).max(1),n];
    for id in ids {
        let v=ctx.items.require(Id::new(id.into()))?;
        assert_eq!(v.value,(id%64) as i64);
        println!("POINT,{id},{}",v.value);
    }
    if full_count {
        let count=ctx.items.count()?;
        assert_eq!(count as u64,n);
        println!("COUNT,{count}");
    }
    Ok(())
}
fn geometry_before_read(db:&Database,phase:&str)->Result<(),Box<dyn std::error::Error>>{
    let (b1,history,model,wal)=db.audit_live_owner_geometry1717()?;
    for (name,values) in [("b1",b1.as_slice()),("history",history.as_slice()),("model",model.as_slice()),("durability",wal.as_slice())]{
        print!("EXACT_OWNER,{phase},{name}");
        for v in values {print!(",{v}");}
        println!();
    }
    std::io::stdout().flush()?;
    Ok(())
}
fn main()->Result<(),Box<dyn std::error::Error>>{
    let a=std::env::args().collect::<Vec<_>>();let (mode,path)=(&a[1],&a[2]);let n=a[3].parse::<u64>()?;
    assert!((1..=1_000_000).contains(&n));
    let now=Instant::now();event("end","baseline");
    if mode=="seed"{
        event("begin","create");
        let db=Database::builder(path).storage(Storage::SingleFile).create_authoritative::<Model>()?;
        let initial=db.snapshot()?.revision().raw();
        event("end","create");event("begin","seed");
        let mut tx=1u128;
        for first in (1..=n).step_by(128){
            let ctx=db.context::<Model>()?.with_idempotency_key(TransactionId::new(tx))?;
            for id in first..=n.min(first+127) {ctx.items.add(Item{id:Id::new(id.into()),value:(id%64) as i64})?;}
            let out=ctx.commit()?;
            assert!(matches!(out,CommitOutcome::Committed{revision} if revision.raw()==initial+tx as u64));
            tx+=1;
            if tx%512==0 {println!("PROGRESS,{tx},{}",first);snapshot("seed_progress");}
        }
        event("end","seed");geometry_before_read(&db,"seed")?;
        println!("RECEIPTS,{}",tx-1);
        event("begin","steady");verify(&db,n,false)?;
        std::thread::sleep(std::time::Duration::from_millis(100));
        event("end","steady");event("begin","verify");verify(&db,n,true)?;event("end","verify");
        event("begin","close");drop(db);event("end","close");trim_diagnostic();
    }else if mode=="reopen"{
        event("begin","reopen");
        let db=Database::builder(path).storage(Storage::SingleFile).open()?;
        event("end","reopen");geometry_before_read(&db,"reopen")?;
        event("begin","steady");verify(&db,n,false)?;
        std::thread::sleep(std::time::Duration::from_millis(100));
        event("end","steady");event("begin","verify");verify(&db,n,true)?;event("end","verify");
        event("begin","close");drop(db);event("end","close");trim_diagnostic();
    }else{panic!("invalid job mode");}
    println!("COMPLETE,{n},{}",now.elapsed().as_nanos());
    Ok(())
}
