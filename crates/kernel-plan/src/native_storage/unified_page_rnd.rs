// CONT29 R&D: ONE page-owning physical root for ID/generation/order/typed payload.
// Row-level canonical encoding, Γ and Carrier are deliberately absent.
// The test-only tuple shape is exactly TypedColumnar(I64, Bool, Text), nothing more.
use super::*;
use std::{hint::black_box, sync::Arc, time::Instant};

const PAGE29: usize = 32;
const GROUP29: usize = 64;
#[derive(Clone, Debug)]
struct Page29<T: Clone> { pages: [Option<Arc<Vec<T>>>; GROUP29] }
#[derive(Clone, Debug)]
struct Pages29<T: Clone> { groups: Arc<Vec<Arc<Page29<T>>>>, len: usize }
impl<T: Clone> Pages29<T> {
    fn from_vec(source: Vec<T>) -> Self {
        let len=source.len();
        let mut groups: Vec<Arc<Page29<T>>> = Vec::new();
        for (p, chunk) in source.chunks(PAGE29).enumerate() {
            if p%GROUP29==0 { groups.push(Arc::new(Page29 { pages: std::array::from_fn(|_|None) })); }
            Arc::make_mut(groups.last_mut().unwrap()).pages[p%GROUP29]=Some(Arc::new(chunk.to_vec()));
        }
        Self { groups:Arc::new(groups),len }
    }
    fn get(&self, i:usize)->Option<&T> {
        if i>=self.len {return None}
        let p=i/PAGE29;
        self.groups.get(p/GROUP29)?.pages[p%GROUP29].as_ref()?.get(i%PAGE29)
    }
    fn page_mut(&mut self,p:usize)->&mut Vec<T> {
        let groups=Arc::make_mut(&mut self.groups);
        while groups.len()<=p/GROUP29 {groups.push(Arc::new(Page29 { pages: std::array::from_fn(|_|None) }));}
        let group=Arc::make_mut(&mut groups[p/GROUP29]);
        Arc::make_mut(group.pages[p%GROUP29].get_or_insert_with(||Arc::new(Vec::with_capacity(PAGE29))))
    }
    fn set(&mut self,i:usize,x:T) {assert!(i<self.len);self.page_mut(i/PAGE29)[i%PAGE29]=x;}
    fn push(&mut self,x:T){let i=self.len;self.page_mut(i/PAGE29).push(x);self.len+=1;}
    fn pop(&mut self)->Option<T>{if self.len==0{return None}let i=self.len-1;let x=self.page_mut(i/PAGE29).pop();self.len-=1;x}
}
#[derive(Clone,Debug,PartialEq,Eq)]
struct Triple29 { i:i64, b:bool, t:Arc<str> }
#[derive(Clone,Debug)]
struct UnifiedSlot29 {
    generation:u64,
    payload:Option<Triple29>,
    prev:Option<PhysicalRowId>,next:Option<PhysicalRowId>,
}
#[derive(Clone,Debug)]
struct UnifiedRoot29 {
    slots:Pages29<UnifiedSlot29>,
    free:Pages29<usize>,
    head:Option<PhysicalRowId>,tail:Option<PhysicalRowId>,live:usize,
}
impl UnifiedRoot29 {
    fn from_native(data:&NativeRelation)->Result<Self,PhysicalExecutionError> {
        let NativeRelation::TypedColumnar {columns,..}=data else {return Err(PhysicalExecutionError::UnsupportedPhysicalPlan)};
        let [NativeColumn::I64(ints),NativeColumn::Bool(bools),NativeColumn::Text(texts)]=columns.as_slice() else {return Err(PhysicalExecutionError::UnsupportedPhysicalPlan)};
        let n=ints.len();if bools.len()!=n||texts.len()!=n{return Err(PhysicalExecutionError::PhysicalTypeMismatch)}
        let mut slots=Vec::with_capacity(n);
        for i in 0..n {
            slots.push(UnifiedSlot29 { generation:0,payload:Some(Triple29{i:ints[i],b:bools[i],t:Arc::from(texts[i].as_str())}),
              prev:i.checked_sub(1).map(|slot|PhysicalRowId{slot,generation:0}),
              next:(i+1<n).then_some(PhysicalRowId{slot:i+1,generation:0}) });
        }
        Ok(Self{slots:Pages29::from_vec(slots),free:Pages29::from_vec(Vec::new()),
            head:(n>0).then_some(PhysicalRowId{slot:0,generation:0}),
            tail:n.checked_sub(1).map(|slot|PhysicalRowId{slot,generation:0}),live:n})
    }
    fn get(&self,id:PhysicalRowId)->Option<(i64,bool,&str)> {
        let s=self.slots.get(id.slot)?;
        if s.generation!=id.generation {return None}
        let row=s.payload.as_ref()?;Some((row.i,row.b,row.t.as_ref()))
    }
    fn remove(&mut self,id:PhysicalRowId)->Result<(),PhysicalExecutionError> {
        let slot=self.slots.get(id.slot).ok_or(RelQueryError::InconsistentIncrementalDelta)?.clone();
        if slot.generation!=id.generation || slot.payload.is_none() {return Err(RelQueryError::InconsistentIncrementalDelta.into())}
        let generation=slot.generation.checked_add(1).ok_or(PhysicalExecutionError::HandleGenerationExhausted)?;
        if let Some(p)=slot.prev {
            let mut v=self.slots.get(p.slot).unwrap().clone();v.next=slot.next;self.slots.set(p.slot,v);
        }else{self.head=slot.next}
        if let Some(n)=slot.next {
            let mut v=self.slots.get(n.slot).unwrap().clone();v.prev=slot.prev;self.slots.set(n.slot,v);
        }else{self.tail=slot.prev}
        self.slots.set(id.slot,UnifiedSlot29{generation,payload:None,prev:None,next:None});
        self.free.push(id.slot);self.live-=1;Ok(())
    }
    fn insert(&mut self,row:(i64,bool,&str))->PhysicalRowId {
        let slot=self.free.pop();
        let id=if let Some(slot)=slot{PhysicalRowId{slot,generation:self.slots.get(slot).unwrap().generation}}
            else {PhysicalRowId{slot:self.slots.len,generation:0}};
        let state=UnifiedSlot29 {generation:id.generation,
            payload:Some(Triple29{i:row.0,b:row.1,t:Arc::from(row.2)}),prev:self.tail,next:None};
        if id.slot==self.slots.len{self.slots.push(state)}else{self.slots.set(id.slot,state)}
        if let Some(p)=self.tail {let mut v=self.slots.get(p.slot).unwrap().clone();v.next=Some(id);self.slots.set(p.slot,v)}
        else{self.head=Some(id)}
        self.tail=Some(id);self.live+=1;id
    }
    fn visit(&self,mut f:impl FnMut(PhysicalRowId,(i64,bool,&str))) {
        let mut id=self.head;let mut count=0;
        while let Some(cur)=id {
            let s=self.slots.get(cur.slot).unwrap();assert_eq!(s.generation,cur.generation);
            let row=s.payload.as_ref().unwrap();f(cur,(row.i,row.b,row.t.as_ref()));
            id=s.next;count+=1;assert!(count<=self.live);
        }
        assert_eq!(count,self.live);
    }
    fn heap_header_bytes(&self)->usize {
        self.slots.groups.len()*std::mem::size_of::<Page29<UnifiedSlot29>>()
          +self.slots.groups.iter().map(|g|g.pages.iter().filter(|p|p.is_some()).count()).sum::<usize>()
           *PAGE29*std::mem::size_of::<UnifiedSlot29>()
    }
}
// Borrowed physical-row cursor: the consumer receives ID + borrowed native data;
// it does NOT request dense position, construct Vec<Value>, or decode semantic A.
impl OrderedPhysicalIdSource for UnifiedRoot29 {
    fn ordered_physical_ids(&self)->Box<dyn Iterator<Item=Result<PhysicalRowId,PhysicalExecutionError>>+'_> {
        Box::new(std::iter::successors(self.head,|id|self.slots.get(id.slot).and_then(|s|s.next))
            .map(|id|if self.get(id).is_some(){Ok(id)}else{Err(PhysicalExecutionError::ColumnShapeMismatch)}))
    }
}
fn native29(n:usize)->NativeRelation {
    NativeRelation::typed_columnar(vec![
        NativeColumn::I64((0..n as i64).collect::<Vec<_>>().into()),
        NativeColumn::Bool((0..n).map(|i|i%2==0).collect::<Vec<_>>().into()),
        NativeColumn::Text((0..n).map(|i|format!("v{i}")).collect::<Vec<_>>().into_iter().map(kernel_model::PayloadText::from).collect::<Vec<_>>().into()),
    ]).unwrap()
}
fn owned29(row:(i64,bool,&str))->kernel_query::Row {
    vec![Value::I64(row.0),Value::Bool(row.1),Value::Text(row.2.to_owned().into())]
}
fn match29(dense:&InstalledRelation,unified:&UnifiedRoot29) {
    assert_eq!(dense.row_ids.len(),unified.live);
    let mut actual=Vec::new();unified.visit(|id,r|actual.push((id,owned29(r))));
    let expected=dense.scan_positions().map(|p|(dense.row_id_at(p).unwrap(),native_relation::materialize_native_row(&dense.data,p).unwrap())).collect::<Vec<_>>();
    assert_eq!(actual,expected);
    assert_eq!(dense.ordered_physical_ids().collect::<Result<Vec<_>,_>>().unwrap(),
      unified.ordered_physical_ids().collect::<Result<Vec<_>,_>>().unwrap());
}
#[test]
fn rnd_cont29_unified_page_exact_native_differential() {
    for n in [0usize,1,31,32,33,64,1000,20000] {
        let data=native29(n);
        let mut dense=Arc::new(InstalledRelation::new(data.clone()));
        let mut root=Arc::new(UnifiedRoot29::from_native(&data).unwrap());
        let old=root.clone();
        for step in 0..4096usize {
            let mut d=dense.clone();let mut r=root.clone();
            let b=Arc::make_mut(&mut d);let u=Arc::make_mut(&mut r);
            if !b.row_ids.is_empty() && step%5!=0 {
                let p=(step*7919+13)%b.row_ids.len();
                let id=b.row_id_at(p).unwrap();
                assert!(u.get(id).is_some());
                b.remove_row(p).unwrap();u.remove(id).unwrap();
                assert!(u.get(id).is_none());
                assert!(u.remove(id).is_err());
            }
            let val=(n+50000+step) as i64;
            let row=vec![Value::I64(val),Value::Bool(val%2==0),Value::Text(format!("v{val}").into())];
            let bid=b.push_row(&row).unwrap();
            let uid=u.insert((val,val%2==0,&format!("v{val}")));
            assert_eq!(bid,uid);
            if step%127==0 {match29(b,u);}
            dense=d;root=r;
        }
        match29(&dense,&root);
        assert_eq!(old.live,n);if n>0 {assert!(old.get(PhysicalRowId{slot:0,generation:0}).is_some())}
    }
    // Intentional schema rejection: do not smuggle encoding interpretation into physical.
    assert!(UnifiedRoot29::from_native(&NativeRelation::i64_columnar(vec![vec![1,2]]).unwrap()).is_err());
}
#[test]
fn rnd_cont29_unified_page_source_rollback_and_stale_generation() {
    let root=Arc::new(UnifiedRoot29::from_native(&native29(64)).unwrap());
    let mut candidate=Arc::clone(&root);
    let old=PhysicalRowId{slot:17,generation:0};
    Arc::make_mut(&mut candidate).remove(old).unwrap();
    let fresh=Arc::make_mut(&mut candidate).insert((777,true,"v777"));
    assert_eq!(fresh.slot,old.slot);
    assert_ne!(fresh.generation,old.generation);
    assert_eq!(root.get(old),Some((17,false,"v17")));
    assert!(candidate.get(old).is_none());
    assert!(Arc::make_mut(&mut candidate).remove(old).is_err());
    drop(candidate);assert!(root.get(old).is_some());
}
#[test]
#[ignore="CONT29 matched scalar I64/Bool/Text native physical DELETE+INSERT only; no WAL/migration/semantic"]
fn rnd_cont29_unified_page_matched_physical_benchmark() {
    let rounds=std::env::var("CONT29_ROUNDS").ok().and_then(|x|x.parse::<usize>().ok()).unwrap_or(11);
    let steps=std::env::var("CONT29_STEPS").ok().and_then(|x|x.parse::<usize>().ok()).unwrap_or(300);
    for n in [1000usize,10000,20000,100000] {
        let data=native29(n);
        let mut dense=Arc::new(InstalledRelation::new(data.clone()));
        let mut unified=Arc::new(UnifiedRoot29::from_native(&data).unwrap());
        let mut rowarc=Arc::new(super::rnd_cont27_slot_typed::SlotNativeTyped::from_relation(&data).unwrap());
        let mut twotree=Arc::new(super::rnd_cont27_slot_typed::SlotNativeSoA::from_native(&data).unwrap());
        eprintln!("CONT29_SIZE|n={n}|unified_slot={}|unified_header={} |rowarc_slot={}",std::mem::size_of::<UnifiedSlot29>(),unified.heap_header_bytes(),std::mem::size_of::<super::rnd_cont27_slot_typed::TypedSlot>());
        for round in 0..rounds {
            let mut nanos=[0_u128;4];
            for step in 0..steps {
                let p=(round*steps*71+step*7919+19)%n;
                let id=dense.row_id_at(p).unwrap();
                let val=(n+100000+round*steps+step) as i64;
                let text=format!("v{val}");
                let sequence=if (round+step)%2==0 {[0,1,2,3]}else{[3,2,1,0]};
                for which in sequence {
                    match which {
                        0=>{let mut next=dense.clone();let t=Instant::now();let s=Arc::make_mut(&mut next);s.remove_row(p).unwrap();s.push_row(&owned29((val,val%2==0,&text))).unwrap();nanos[0]+=t.elapsed().as_nanos();dense=next;},
                        1=>{let mut next=rowarc.clone();let t=Instant::now();let s=Arc::make_mut(&mut next);s.remove_id(id).unwrap();s.push_row(&owned29((val,val%2==0,&text))).unwrap();nanos[1]+=t.elapsed().as_nanos();rowarc=next;},
                        2=>{let mut next=twotree.clone();let t=Instant::now();let s=Arc::make_mut(&mut next);s.remove(id).unwrap();s.insert((val,val%2==0,&text));nanos[2]+=t.elapsed().as_nanos();twotree=next;},
                        _=>{let mut next=unified.clone();let t=Instant::now();let s=Arc::make_mut(&mut next);s.remove(id).unwrap();s.insert((val,val%2==0,&text));nanos[3]+=t.elapsed().as_nanos();unified=next;},
                    }
                }
            }
            match29(&dense,&unified);
            let digest=unified.ordered_physical_ids().count();black_box(digest);
            eprintln!("CONT29_PAGE_AB|n={n}|round={round}|installed_us={:.3}|rowarc_us={:.3}|twotree_us={:.3}|unified_us={:.3}",
              nanos[0] as f64/steps as f64/1000.0,nanos[1] as f64/steps as f64/1000.0,nanos[2] as f64/steps as f64/1000.0,nanos[3] as f64/steps as f64/1000.0);
        }
    }
}

// Read-only native row boundary. It conveys physical values by borrow, not
// canonicalized semantic rows, and does not require a persisted dense ordinal.
// The schema is restricted to (I64,Bool,Text), so unsupported native types
// fail *before* iterating, rather than silently converting to an untyped row.
trait NativeTripleCursor29 {
    fn for_each_native29(&self, f:&mut dyn FnMut(PhysicalRowId,i64,bool,&str))
        ->Result<(),PhysicalExecutionError>;
}
impl NativeTripleCursor29 for InstalledRelation {
    fn for_each_native29(&self,f:&mut dyn FnMut(PhysicalRowId,i64,bool,&str))
        ->Result<(),PhysicalExecutionError> {
        let NativeRelation::TypedColumnar {columns,..}=&self.data else {
            return Err(PhysicalExecutionError::UnsupportedPhysicalPlan)
        };
        let [NativeColumn::I64(ints),NativeColumn::Bool(bools),NativeColumn::Text(texts)]=columns.as_slice() else {
            return Err(PhysicalExecutionError::UnsupportedPhysicalPlan)
        };
        for p in self.scan_positions() {
            f(self.row_id_at(p)?,ints[p],bools[p],&texts[p]);
        }
        Ok(())
    }
}
impl NativeTripleCursor29 for UnifiedRoot29 {
    fn for_each_native29(&self,f:&mut dyn FnMut(PhysicalRowId,i64,bool,&str))
        ->Result<(),PhysicalExecutionError> {
        self.visit(|id,(i,b,t)|f(id,i,b,t));Ok(())
    }
}
fn native_rows29(source:&impl NativeTripleCursor29)->Vec<(PhysicalRowId,i64,bool,String)> {
    let mut rows=Vec::new();
    source.for_each_native29(&mut |id,i,b,t|rows.push((id,i,b,t.to_owned()))).unwrap();rows
}
#[test]
fn rnd_cont29_borrowed_cursor_exact_after_reordering() {
    for n in [0usize,1,32,33,1000] {
        let data=native29(n);
        let mut dense=InstalledRelation::new(data.clone());
        let mut page=UnifiedRoot29::from_native(&data).unwrap();
        assert_eq!(native_rows29(&dense),native_rows29(&page));
        for step in 0..1000usize {
            if !dense.row_ids.is_empty() && step%3!=0 {
                let p=(step*937+17)%dense.row_ids.len();
                let id=dense.row_id_at(p).unwrap();
                dense.remove_row(p).unwrap();page.remove(id).unwrap();
            }
            let val=(n+step+100_000) as i64;
            let newrow=owned29((val,val%2==0,&format!("v{val}")));
            assert_eq!(dense.push_row(&newrow).unwrap(),page.insert((val,val%2==0,&format!("v{val}"))));
            if step%113==0 {assert_eq!(native_rows29(&dense),native_rows29(&page));}
        }
        assert_eq!(native_rows29(&dense),native_rows29(&page));
    }
}
#[test]
#[ignore="CONT29 borrowed full typed row scan, no Value/Row allocation on either side"]
fn rnd_cont29_borrowed_full_native_scan_benchmark() {
    let rounds=std::env::var("CONT29_ROUNDS").ok().and_then(|x|x.parse::<usize>().ok()).unwrap_or(11);
    for n in [1000usize,10_000,20_000,100_000] {
        let data=native29(n);
        let mut dense=InstalledRelation::new(data.clone());
        let mut page=UnifiedRoot29::from_native(&data).unwrap();
        for step in 0..128usize {
            let p=(step*7919+13)%dense.row_ids.len();
            let id=dense.row_id_at(p).unwrap();
            dense.remove_row(p).unwrap();page.remove(id).unwrap();
            let val=(100_000+step) as i64;
            assert_eq!(dense.push_row(&owned29((val,val%2==0,&format!("v{val}")))).unwrap(),
                page.insert((val,val%2==0,&format!("v{val}"))));
        }
        assert_eq!(native_rows29(&dense),native_rows29(&page));
        for r in 0..rounds {
            let mut values=[0u128;2];
            let mut checksum=[0u64;2];
            for k in if r%2==0{[0usize,1]}else{[1usize,0]} {
                let start=Instant::now();
                for _ in 0..5 {
                    let mut digest=0u64;
                    let source:&dyn NativeTripleCursor29=if k==0{&dense}else{&page};
                    source.for_each_native29(&mut |id,i,b,t| {
                        digest=digest.wrapping_add((id.slot as u64).wrapping_mul(31) ^ id.generation ^ (i as u64).rotate_left(11) ^ (b as u64) ^ t.len() as u64);
                    }).unwrap();
                    checksum[k]^=black_box(digest);
                }
                values[k]=start.elapsed().as_nanos()/5;
            }
            assert_eq!(checksum[0],checksum[1]);
            eprintln!("CONT29_SCAN_AB|n={n}|round={r}|installed_us={:.3}|unified_us={:.3}",values[0] as f64/1000.0,values[1] as f64/1000.0);
        }
    }
}

// A source-bound publication *brick*, not CFMD's durable commit protocol.
// Physical payload publication is still independent of canonical encoding A.
struct PhysicalCell29<T:Clone> { sequence:u64, published:Arc<T> }
struct PreparedPhysical29<T:Clone> { source_sequence:u64, source:Arc<T>, target:Arc<T> }
impl<T:Clone> PhysicalCell29<T> {
    fn new(root:T)->Self {Self {sequence:0,published:Arc::new(root)}}
    fn prepare(&self,mutate:impl FnOnce(&mut T)->Result<(),PhysicalExecutionError>)->Result<PreparedPhysical29<T>,PhysicalExecutionError>{
        let source=Arc::clone(&self.published);
        let mut target=Arc::clone(&source);
        mutate(Arc::make_mut(&mut target))?;
        Ok(PreparedPhysical29{source_sequence:self.sequence,source,target})
    }
    fn publish(&mut self,p:PreparedPhysical29<T>)->Result<(),PhysicalExecutionError>{
        if self.sequence!=p.source_sequence || !Arc::ptr_eq(&self.published,&p.source) {
            return Err(RelQueryError::InconsistentIncrementalDelta.into())
        }
        self.sequence=self.sequence.checked_add(1).ok_or(PhysicalExecutionError::HandleGenerationExhausted)?;
        self.published=p.target;Ok(())
    }
}
#[test]
fn rnd_cont29_source_bound_publication_rollback() {
    let root=UnifiedRoot29::from_native(&native29(32)).unwrap();
    let mut cell=PhysicalCell29::new(root);
    let id=PhysicalRowId{slot:17,generation:0};
    let old=cell.published.clone();
    let p=cell.prepare(|r|{r.remove(id)?;r.insert((123,true,"v123"));Ok(())}).unwrap();
    let stale=cell.prepare(|r|{r.remove(id)?;r.insert((456,false,"v456"));Ok(())}).unwrap();
    assert_eq!(cell.sequence,0);
    assert_eq!(cell.published.get(id),Some((17,false,"v17")));
    cell.publish(p).unwrap();
    assert_eq!(cell.sequence,1);
    assert!(cell.publish(stale).is_err());
    assert_eq!(cell.published.get(PhysicalRowId{slot:17,generation:1}),Some((123,true,"v123")));
    assert_eq!(old.get(id),Some((17,false,"v17")));
    let candidate=cell.prepare(|r|{r.insert((111,true,"v111"));Ok(())}).unwrap();
    drop(candidate);assert_eq!(cell.sequence,1);
    // On exhaustion of the generation counter, source must be unchanged.
    let mut near=UnifiedRoot29::from_native(&native29(1)).unwrap();
    near.slots.set(0,UnifiedSlot29{generation:u64::MAX,payload:Some(Triple29{i:0,b:true,t:Arc::from("v0")}),prev:None,next:None});
    near.head=Some(PhysicalRowId{slot:0,generation:u64::MAX});near.tail=near.head;
    assert!(near.remove(near.head.unwrap()).is_err());
    assert_eq!(near.get(near.head.unwrap()),Some((0,true,"v0")));
}
#[test]
#[ignore="CONT29 matched source-bound in-memory prepare + publish; no WAL/durable/recovery"]
fn rnd_cont29_publication_matched_physical_benchmark() {
    let rounds=std::env::var("CONT29_ROUNDS").ok().and_then(|x|x.parse::<usize>().ok()).unwrap_or(11);
    for n in [1000usize,10000,20000,100000] {
        let data=native29(n);
        let mut dense=PhysicalCell29::new(InstalledRelation::new(data.clone()));
        let mut unified=PhysicalCell29::new(UnifiedRoot29::from_native(&data).unwrap());
        for round in 0..rounds {
            let mut elapsed=[0u128;2];
            for step in 0..200usize {
                let pos=(round*7919+step*31337+7)%n;
                let id=dense.published.row_id_at(pos).unwrap();
                let value=(n+99999+round*200+step) as i64;
                let s=format!("v{value}");
                for branch in if (step+round)%2==0{[0,1]}else{[1,0]} {
                    if branch==0 {
                        let start=Instant::now();
                        let prep=dense.prepare(|r| {r.remove_row(pos)?;r.push_row(&owned29((value,value%2==0,&s)))?;Ok(())}).unwrap();
                        dense.publish(prep).unwrap();elapsed[0]+=start.elapsed().as_nanos();
                    } else {
                        let start=Instant::now();
                        let prep=unified.prepare(|r| {r.remove(id)?;r.insert((value,value%2==0,&s));Ok(())}).unwrap();
                        unified.publish(prep).unwrap();elapsed[1]+=start.elapsed().as_nanos();
                    }
                }
            }
            assert_eq!(dense.sequence,unified.sequence);
            match29(&dense.published,&unified.published);
            eprintln!("CONT29_PUBLISH_AB|n={n}|round={round}|installed_us={:.3}|unified_us={:.3}",
              elapsed[0] as f64/200_000.0,elapsed[1] as f64/200_000.0);
        }
    }
}
include!("unified_page_scalar_rnd.rs");
