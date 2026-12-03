use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::hint::black_box;
use std::time::Instant;
use cfmd_grounded_stage7_baseline as base;
use kernel_grounded_closure as opt;

struct Tracker;
thread_local! { static ON: Cell<bool> = const { Cell::new(false) }; static N: Cell<u64> = const { Cell::new(0) }; static REALLOC: Cell<u64> = const { Cell::new(0) }; static BYTES: Cell<u64> = const { Cell::new(0) }; }
#[global_allocator] static GLOBAL: Tracker = Tracker;
unsafe impl GlobalAlloc for Tracker {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ON.try_with(|x| if x.get() { N.with(|v|v.set(v.get()+1)); BYTES.with(|v|v.set(v.get()+layout.size() as u64)); }).ok();
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr:*mut u8, layout:Layout) { unsafe { System.dealloc(ptr,layout); } }
    unsafe fn realloc(&self, ptr:*mut u8, layout:Layout, new_size:usize) -> *mut u8 {
        ON.try_with(|x| if x.get() { REALLOC.with(|v|v.set(v.get()+1)); BYTES.with(|v|v.set(v.get()+new_size as u64)); }).ok();
        unsafe { System.realloc(ptr,layout,new_size) }
    }
}
#[derive(Debug,Clone,Copy)] struct Counts { n:u64, realloc:u64, bytes:u64, ns:u128 }
fn measured<T>(f:impl FnOnce()->T) -> (T,Counts) {
    N.with(|v|v.set(0)); REALLOC.with(|v|v.set(0)); BYTES.with(|v|v.set(0));
    let start=Instant::now(); ON.with(|v|v.set(true)); let r=black_box(f()); ON.with(|v|v.set(false));
    let c=Counts{n:N.with(Cell::get),realloc:REALLOC.with(Cell::get),bytes:BYTES.with(Cell::get),ns:start.elapsed().as_nanos()};
    (r,c)
}
#[derive(Clone)] struct Fixture { n:usize, seeds:Vec<usize>, rules:Vec<(Vec<usize>,usize,bool)> }
fn fixture(kind:&str, n:usize)->Fixture {
    let mut seeds=vec![0]; let mut rules=vec![];
    match kind {
        "chain"=> for i in 1..n { rules.push((vec![i-1],i,true)); },
        "cycle"=> { seeds.clear(); for i in 0..n { rules.push((vec![i],(i+1)%n,true)); } },
        "fanout"=> for i in 1..n { rules.push((vec![0],i,true)); },
        "fan_in"=> for i in 1..n { rules.push((vec![i],0,true)); },
        "dense8"=> for i in 1..n { for j in 0..8.min(i) {rules.push((vec![i-1-j],i,true));} },
        "binary"=> for i in 1..n { rules.push((vec![(i-1)/2],i,true)); },
        "isolated"=>{},
        _=>panic!("unknown fixture")
    }
    Fixture{n,seeds,rules}
}
fn bprog(f:&Fixture)->base::GroundedProgram {
    base::GroundedProgram::new(f.n,f.seeds.iter().copied().map(base::GroundedAtomId::new),f.rules.iter().map(|(body,head,on)| {
        let iter=body.iter().copied().map(base::GroundedAtomId::new);
        if *on {base::GroundedRule::new(iter,base::GroundedAtomId::new(*head))} else {base::GroundedRule::disabled(iter,base::GroundedAtomId::new(*head))}
    }).collect()).unwrap()
}
fn oprog(f:&Fixture)->opt::GroundedProgram {
    opt::GroundedProgram::new(f.n,f.seeds.iter().copied().map(opt::GroundedAtomId::new),f.rules.iter().map(|(body,head,on)| {
        let iter=body.iter().copied().map(opt::GroundedAtomId::new);
        if *on {opt::GroundedRule::new(iter,opt::GroundedAtomId::new(*head))} else {opt::GroundedRule::disabled(iter,opt::GroundedAtomId::new(*head))}
    }).collect()).unwrap()
}
fn same(a:&base::GroundedCertificate,b:&opt::GroundedCertificate,n:usize) {
    for i in 0..n {
        assert_eq!(a.is_live(base::GroundedAtomId::new(i)),b.is_live(opt::GroundedAtomId::new(i)),"live {i}");
        assert_eq!(a.rank(base::GroundedAtomId::new(i)),b.rank(opt::GroundedAtomId::new(i)),"rank {i}");
        assert_eq!(format!("{:?}",a.witness(base::GroundedAtomId::new(i))),format!("{:?}",b.witness(opt::GroundedAtomId::new(i))),"witness {i}");
    }
}
fn step_updates(f:&Fixture, step:usize)->(base::GroundedUpdate,opt::GroundedUpdate) {
    let si=(step*17 + 5)%f.n;
    let ri=if f.rules.is_empty(){None}else{Some((step*29+7)%f.rules.len())};
    let mut a=base::GroundedUpdate::default();let mut b=opt::GroundedUpdate::default();
    match step%4 {
        0=>{a.add_seeds.push(base::GroundedAtomId::new(si));b.add_seeds.push(opt::GroundedAtomId::new(si));},
        1=>{if let Some(i)=ri{a.disable_rules.push(base::GroundedRuleId::new(i));b.disable_rules.push(opt::GroundedRuleId::new(i));}},
        2=>{a.remove_seeds.push(base::GroundedAtomId::new(si));b.remove_seeds.push(opt::GroundedAtomId::new(si));},
        _=>{if let Some(i)=ri{a.enable_rules.push(base::GroundedRuleId::new(i));b.enable_rules.push(opt::GroundedRuleId::new(i));}},
    }
    (a,b)
}
fn diff() {
    let mut rng=0x317EDu64; let mut cases=0; let mut invalid_both=0;
    for i in 0..260 {
        rng=rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let n=1+(rng as usize%75);let mut rules=vec![];
        for _ in 0..(n*2) {
            rng=rng.wrapping_mul(6364136223846793005).wrapping_add(1);let head=rng as usize%n;
            rng=rng.wrapping_mul(6364136223846793005).wrapping_add(1);let len=rng as usize%4;
            let mut body=vec![];
            for _ in 0..len{rng=rng.wrapping_mul(6364136223846793005).wrapping_add(1);body.push(rng as usize%n);}
            rng=rng.wrapping_mul(6364136223846793005).wrapping_add(1);rules.push((body,head,rng%4!=0));
        }
        let f=Fixture{n,seeds:(0..n).filter(|x|x%9==0).collect(),rules};
        let mut a=base::GroundedMaintenance::new(bprog(&f)).unwrap();let mut b=opt::GroundedMaintenance::new(oprog(&f)).unwrap();
        same(a.certificate(),b.certificate(),n);cases+=1;
        for step in 0..16 {
            let (ua,ub)=step_updates(&f,step+i);
            let prev_a=a.certificate().clone();let prev_b=b.certificate().clone();
            let prog_a=a.program().clone();let prog_b=b.program().clone();
            let sa=a.apply_update(&ua).unwrap();let sb=b.apply_update(&ub).unwrap();
            same(a.certificate(),b.certificate(),n);
            assert_eq!((sa.incidence_updates,sa.rule_fires,sa.dependency_walks,sa.affected_atoms),(sb.incidence_updates,sb.rule_fires,sb.dependency_walks,sb.affected_atoms));
            let check_a=base::check(a.program(),a.certificate());
            let check_b=opt::check(b.program(),b.certificate());
            assert_eq!(format!("{check_a:?}"),format!("{check_b:?}"),"check mismatch case={i} step={step}");
            if check_a.is_err() { invalid_both += 1; if invalid_both <= 4 { eprintln!("PREEXISTING_BASELINE_INVALID case={i} step={step} err={check_a:?}"); } }
            assert_eq!(format!("{:?}",base::check(&prog_a,&prev_a)),format!("{:?}",opt::check(&prog_b,&prev_b)));
            same(&prev_a,&prev_b,n);
            let full0=base::solve(a.program()).0;let full1=opt::solve(b.program()).0;
            for k in 0..n {assert_eq!(full0.is_live(base::GroundedAtomId::new(k)),full1.is_live(opt::GroundedAtomId::new(k))); if check_a.is_ok() { assert_eq!(full0.is_live(base::GroundedAtomId::new(k)),a.certificate().is_live(base::GroundedAtomId::new(k))); } }
            cases+=1;
        }
    }
    for k in ["chain","cycle","fanout","fan_in","dense8","binary","isolated"] {
        let f=fixture(k,128);let mut a=base::GroundedMaintenance::new(bprog(&f)).unwrap();let mut b=opt::GroundedMaintenance::new(oprog(&f)).unwrap();
        for i in 0..128 {let (ua,ub)=step_updates(&f,i);let sa=a.apply_update(&ua).unwrap();let sb=b.apply_update(&ub).unwrap();assert_eq!((sa.incidence_updates,sa.rule_fires,sa.dependency_walks,sa.affected_atoms),(sb.incidence_updates,sb.rule_fires,sb.dependency_walks,sb.affected_atoms));same(a.certificate(),b.certificate(),f.n);assert_eq!(format!("{:?}",base::check(a.program(),a.certificate())),format!("{:?}",opt::check(b.program(),b.certificate())));cases+=1;}
    }
    println!("STAGE8_DIFF PASS stage7_vs_stage8_equal_cases={cases} baseline_both_invalid={invalid_both} (incremental updates, snapshot COW, full-solve when valid)");
}
fn med(mut v:Vec<Counts>)->Counts {v.sort_by_key(|x|x.ns);v[v.len()/2]}
fn bench() {
    println!("kind,n,operation,stage7_ns,stage8_ns,speedup,stage7_alloc,stage8_alloc,stage7_realloc,stage8_realloc,stage7_requested_bytes,stage8_requested_bytes");
    for kind in ["chain","fanout","fan_in","binary","dense8","cycle","isolated"] {
        for n in [128,512] {
            let f=fixture(kind,n);let p0=bprog(&f);let p1=oprog(&f);
            let mut a=vec![];let mut b=vec![];
            for j in 0..15 {
                if j%2==0 {
                    let (_,x)=measured(||base::GroundedMaintenance::new(black_box(p0.clone())).unwrap());a.push(x);
                    let (_,x)=measured(||opt::GroundedMaintenance::new(black_box(p1.clone())).unwrap());b.push(x);
                }else{
                    let (_,x)=measured(||opt::GroundedMaintenance::new(black_box(p1.clone())).unwrap());b.push(x);
                    let (_,x)=measured(||base::GroundedMaintenance::new(black_box(p0.clone())).unwrap());a.push(x);
                }
            }
            let x=med(a);let y=med(b);
            println!("{kind},{n},maintenance_new,{},{},{:.3},{},{},{},{},{},{}",x.ns,y.ns,x.ns as f64/y.ns as f64,x.n,y.n,x.realloc,y.realloc,x.bytes,y.bytes);
            let mut a=vec![];let mut b=vec![];
            for j in 0..15 {
                let (ua,ub)=step_updates(&f,j);
                let mut ma=base::GroundedMaintenance::new(p0.clone()).unwrap();
                let mut mb=opt::GroundedMaintenance::new(p1.clone()).unwrap();
                if j%2==0 {
                    let (_,x)=measured(||ma.apply_update(black_box(&ua)).unwrap());a.push(x);
                    let (_,x)=measured(||mb.apply_update(black_box(&ub)).unwrap());b.push(x);
                }else{
                    let (_,x)=measured(||mb.apply_update(black_box(&ub)).unwrap());b.push(x);
                    let (_,x)=measured(||ma.apply_update(black_box(&ua)).unwrap());a.push(x);
                }
            }
            let x=med(a);let y=med(b);
            println!("{kind},{n},single_update,{},{},{:.3},{},{},{},{},{},{}",x.ns,y.ns,x.ns as f64/y.ns as f64,x.n,y.n,x.realloc,y.realloc,x.bytes,y.bytes);
        }
    }
}
fn main(){ match std::env::args().nth(1).as_deref() {Some("diff")=>diff(),Some("bench")=>bench(),Some("trace")=>trace_case232(),_=>{diff();bench();}} }

fn trace_case232() {
    let mut rng=0x317EDu64;
    for case in 0..=232 {
        rng=rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let n=1+(rng as usize%75);let mut rules=vec![];
        for _ in 0..(n*2) {
            rng=rng.wrapping_mul(6364136223846793005).wrapping_add(1);let head=rng as usize%n;
            rng=rng.wrapping_mul(6364136223846793005).wrapping_add(1);let len=rng as usize%4;
            let mut body=vec![];
            for _ in 0..len{rng=rng.wrapping_mul(6364136223846793005).wrapping_add(1);body.push(rng as usize%n);}
            rng=rng.wrapping_mul(6364136223846793005).wrapping_add(1);rules.push((body,head,rng%4!=0));
        }
        if case!=232 { continue; }
        let f=Fixture{n,seeds:(0..n).filter(|x|x%9==0).collect(),rules};
        let mut obj=opt::GroundedMaintenance::new(oprog(&f)).unwrap();
        println!("case={case} n={} rules={} seeds={:?}",f.n,f.rules.len(),f.seeds);
        for (j,(body,head,en)) in f.rules.iter().enumerate(){println!("rule {j}: {:?}->{head} enabled={en}",body);}
        for step in 0..16 {
            let (_,up)=step_updates(&f,step+case);
            println!("\nSTEP {step} (number {}) update {:?}",step+case,up);
            for i in 0..n {
                let a=opt::GroundedAtomId::new(i);
                if obj.certificate().is_live(a) {println!(" pre atom {i}: witness={:?} rank={:?}",obj.certificate().witness(a),obj.certificate().rank(a));}
            }
            let stats=obj.apply_update(&up).unwrap();
            println!("stats {:?} check {:?}",stats,opt::check(obj.program(),obj.certificate()));
            if opt::check(obj.program(),obj.certificate()).is_err(){
                println!("FAIL STEP {}",step);
                for i in 0..n {
                  let a=opt::GroundedAtomId::new(i);
                  if obj.certificate().is_live(a){println!(" post atom {i}: witness={:?} rank={:?}",obj.certificate().witness(a),obj.certificate().rank(a));}
                }
                break;
            }
        }
    }
}
