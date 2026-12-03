// A projected separator message carries exact mass and the first raw witness.
// Local class membership owns the order index; separator messages retain one
// witness per contributing class product, never the joined occurrences.
use kernel_exact::ExactNatural;

use crate::conditioned_projection1218::{ConditionedKey1218 as TreeGroupKey1216, merge_admitted1636, prefix1218, prefix_interval1639, prefix_discharged1639};
type TreeGroupOrders1216 = Vec<(usize,Order),cfmd_allocator::NativeAllocation>;
type TreeGroupRaw1216 = Vec<(usize,Value),cfmd_allocator::NativeAllocation>;

// Both arrays are one immutable witness. Index pages refer to a single Arc;
// per-order and raw payload backings remain shared, not rematerialized.
#[derive(Debug)]
struct TreeGroupWitness1625 {
    orders:TreeGroupOrders1216,
    raw:TreeGroupRaw1216,
    charge:ReplayHeaderCharge1257,
}
impl PartialEq for TreeGroupWitness1625{fn eq(&self,b:&Self)->bool{self.orders==b.orders}}
impl Eq for TreeGroupWitness1625{}
impl PartialOrd for TreeGroupWitness1625{fn partial_cmp(&self,b:&Self)->Option<std::cmp::Ordering>{Some(self.cmp(b))}}
impl Ord for TreeGroupWitness1625{fn cmp(&self,b:&Self)->std::cmp::Ordering{self.orders.cmp(&b.orders)}}
type TreeGroupWitnessMap1625=kernel_persistent::AllocatedOrdMap1257<Arc<TreeGroupWitness1625>,(),ReplayBackingAllocation1257>;

fn witness_probe1625(orders:&TreeGroupOrders1216,calls:usize)->Result<CanonicalProbe1298,RelQueryError>{
    let layout=orders.iter().try_fold((0usize,0usize),|(atoms,bytes),(_,order)|{
        Ok::<_,RelQueryError>((hot_add1245(atoms,order.0.geometry1563.0)?,hot_add1245(bytes,order.0.geometry1563.1)?))
    })?;
    let mul=|a:usize,b:usize|a.checked_mul(b).ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105);
    Ok(CanonicalProbe1298{calls_left:mul(calls,orders.len())?,atoms_left:mul(calls,layout.0)?,
        bytes_left:mul(calls,mul(layout.1,2)?)?,calls:0,atoms:0,bytes:0})
}
fn compare_witness1625(probe:&mut CanonicalProbe1298,left:&TreeGroupOrders1216,right:&TreeGroupOrders1216)->Result<std::cmp::Ordering,RelQueryError>{
    for ((i,a),(j,b)) in left.iter().zip(right.iter()){
        let cmp=i.cmp(j);if cmp.is_ne(){return Ok(cmp);}
        let cmp=probe.compare_order1336(a,b)?;if cmp.is_ne(){return Ok(cmp);}
    }
    Ok(left.len().cmp(&right.len()))
}
fn raw_witness_equal1625(left:&TreeGroupRaw1216,right:&TreeGroupRaw1216,work:&mut OccurrenceWork1105)->Result<bool,RelQueryError>{
    if left.len()!=right.len(){return Ok(false);}
    for ((i,a),(j,b)) in left.iter().zip(right.iter()){
        if i!=j||!work.raw_values_equal1262(a,b)?{return Ok(false);}
    }
    Ok(true)
}
fn witness_bytes1625(orders:usize,raw:usize)->Result<usize,RelQueryError>{
    hot_add1245(rank_arc_layout1240::<TreeGroupWitness1625>()?,hot_vectors1245(0,orders,raw)?)
}
fn tree_witness_edit1625(map:&mut TreeGroupWitnessMap1625,orders:&TreeGroupOrders1216,raw:&TreeGroupRaw1216,after:bool,work:&mut OccurrenceWork1105)->Result<(),RelQueryError>{
    let funds=work.replay_backing_allocator1257()?;
    let key=if after{
        let bytes=witness_bytes1625(orders.len(),raw.len())?;
        work.reserve_message1244(bytes)?;
        Arc::new(TreeGroupWitness1625{orders:orders.clone(),raw:raw.clone(),charge:funds.charge_header(bytes)})
    }else{
        let mut probe=witness_probe1625(orders,map.lookup_comparison_bound1276())?;
        let found=map.try_get_by1276(|candidate|compare_witness1625(&mut probe,&candidate.orders,orders));
        work.settle_canonical_probe1298(probe)?;
        let key=found?.ok_or_else(invalid)?.0;
        if !raw_witness_equal1625(&key.raw,raw,work)?{return Err(invalid())}
        Arc::clone(key)
    };
    let old_allocator=map.allocator1257().clone();
    map.set_allocator1257(funds.clone());
    let probe=witness_probe1625(&key.orders,map.lookup_comparison_bound1276())?;
    let out=edit_output_key1339(map,Arc::clone(&key),after.then_some(()),work,probe,
        |p,a,b|compare_witness1625(p,&a.orders,&b.orders));
    if out.is_err(){map.set_allocator1257(old_allocator);}
    else if map.is_empty(){map.set_allocator1257(Default::default());}
    if out?.is_some()==after{return Err(invalid())}
    if !after&&Arc::strong_count(&key)==1&&Arc::weak_count(&key)==0
        &&cfmd_allocator::AllocationObserver1257::same_owner(key.charge.observer1311(),&funds.0){
        let bytes=witness_bytes1625(key.orders.capacity(),key.raw.capacity())?;
        drop(key);work.release_message1244(bytes);
    }
    Ok(())
}

#[cfg(test)]
#[test]
fn cont1631_projected_witness_owner_and_paid_raw_compare(){
    use std::{alloc::Layout,sync::atomic::AtomicUsize};
    let fund=OccurrenceWork1105::replay_backing_fund_layout1259();
    let pool=Arc::new(CoveredPreviewBudget1252::new(1<<20));
    let bytes=8*1024;
    let mut create=OccurrenceWork1105::new(8);
    let mut orders=TreeGroupOrders1216::with_capacity_in(1,cfmd_allocator::NativeAllocation);
    orders.push((0,own_order1295(&mut create,OccurrenceOrder1105::Source(5)).unwrap()));
    let form=||{let mut raw=TreeGroupRaw1216::with_capacity_in(1,cfmd_allocator::NativeAllocation);
        raw.push((0,Value::Text("x".repeat(bytes).into())));raw};
    let old=form();let distinct=form();
    let extract=|raw:&TreeGroupRaw1216|if let Value::Text(value)=&raw[0].1{value.as_ptr()}else{panic!()};
    assert_ne!(extract(&old),extract(&distinct));
    let header=Layout::new::<[AtomicUsize;2]>().extend(Layout::new::<TreeGroupWitness1625>()).unwrap().0.pad_to_align().size();
    let native=header+Layout::array::<(usize,Order)>(1).unwrap().size()
        +Layout::array::<(usize,Value)>(1).unwrap().size();
    let mut witnesses=TreeGroupWitnessMap1625::default();
    let growth=witnesses.private_insert_layout_bound1240().unwrap();
    let new_work=|raw_cap|OccurrenceWork1105::new(1024).with_raw_text_limit1262(raw_cap)
        .with_shared_preview_budget1252(Arc::clone(&pool));
    let mut short=OccurrenceWork1105::new(1024).with_covered_scratch_limit1241(fund+native+growth-1)
        .with_shared_preview_budget1252(Arc::clone(&pool));
    assert_eq!(tree_witness_edit1625(&mut witnesses,&orders,&old,true,&mut short),Err(RelQueryError::OccurrenceWorkBudgetExceeded1105));
    assert!(witnesses.is_empty());drop(short);assert_eq!(pool.reserved(),0);
    let mut first=new_work(0);
    tree_witness_edit1625(&mut witnesses,&orders,&old,true,&mut first).unwrap();
    assert_eq!(first.covered_scratch_peak1241(),fund+native+growth);
    assert_eq!(extract(&witnesses.keys().next().unwrap().raw),extract(&old));
    let pinned=witnesses.clone();
    let pages=witnesses.estimated_heap_bytes();
    drop(first);assert_eq!(pool.reserved(),fund+native+pages);
    let mut short=new_work(2*bytes-1);
    assert_eq!(tree_witness_edit1625(&mut witnesses,&orders,&distinct,false,&mut short),Err(RelQueryError::OccurrenceWorkBudgetExceeded1105));
    assert_eq!(short.raw_text_requested1262(),0);
    assert!(witnesses.shares_root_with(&pinned));
    drop(short);assert_eq!(pool.reserved(),fund+native+pages);
    let mut next=new_work(2*bytes);
    tree_witness_edit1625(&mut witnesses,&orders,&distinct,false,&mut next).unwrap();
    assert_eq!(next.raw_text_requested1262(),2*bytes);
    assert!(witnesses.is_empty());
    drop(witnesses);drop(next);assert_eq!(pool.reserved(),fund+native+pages);
    drop(pinned);assert_eq!(pool.reserved(),0);
    println!("CONT1631_PROJECTED_WITNESS native={native} pages={pages} exact_raw={} one_short=true same_raw_owner=true last_drop=0 PASS",2*bytes);
}

#[derive(Debug,Default)]
struct TreeGroupMessage1216 {
    mass:ExactNatural,
    sum:kernel_aggregate::ExactF64Sum,
    witnesses:TreeGroupWitnessMap1625,
    coefficient_charge1335:ReplayHeaderCharge1257,
}
impl Clone for TreeGroupMessage1216{
    fn clone(&self)->Self{Self{mass:self.mass.clone(),sum:self.sum.clone(),witnesses:self.witnesses.clone(),
        coefficient_charge1335:Default::default()}}
}
impl TreeGroupMessage1216 {
    fn first(&self)->Result<(&TreeGroupOrders1216,&TreeGroupRaw1216),RelQueryError>{
        self.witnesses.iter().next().map(|(key,_)|(&key.orders,&key.raw)).ok_or_else(invalid)
    }
    fn same_projection(&self,other:&Self,work:&mut OccurrenceWork1105)->Result<bool,RelQueryError>{
        if self.mass!=other.mass{return Ok(false);}
        let Some((a,_))=self.witnesses.iter().next() else{return Ok(other.witnesses.is_empty());};
        let Some((b,_))=other.witnesses.iter().next() else{return Ok(false);};
        if Arc::ptr_eq(a,b){return Ok(true);}
        let mut probe=witness_probe1625(&b.orders,1)?;
        let result=compare_witness1625(&mut probe,&a.orders,&b.orders);
        work.settle_canonical_probe1298(probe)?;
        Ok(result?.is_eq()&&raw_witness_equal1625(&a.raw,&b.raw,work)?)
    }
}
// Two-level separator directory. Aggregate coefficients, representative
// witnesses, conditioned key storage, and index pages each have their real
// issuing fund; a prior generation cannot refund bytes in this edit.
#[derive(Debug)]
struct TreeGroupRetainedKey1632{
    cells:TreeGroupKey1216,
    _charge:ReplayHeaderCharge1257,
}
impl std::ops::Deref for TreeGroupRetainedKey1632{
    type Target=TreeGroupKey1216;
    fn deref(&self)->&Self::Target{&self.cells}
}
impl PartialEq for TreeGroupRetainedKey1632{fn eq(&self,b:&Self)->bool{self.cells==b.cells}}
impl Eq for TreeGroupRetainedKey1632{}
impl PartialOrd for TreeGroupRetainedKey1632{fn partial_cmp(&self,b:&Self)->Option<std::cmp::Ordering>{Some(self.cmp(b))}}
impl Ord for TreeGroupRetainedKey1632{fn cmp(&self,b:&Self)->std::cmp::Ordering{self.cells.cmp(&b.cells)}}
type TreeMessagePages1632<K,V>=kernel_persistent::AllocatedOrdMap1257<K,V,ReplayBackingAllocation1257>;
type TreeGroupBucket1216=TreeMessagePages1632<Arc<TreeGroupRetainedKey1632>,Arc<TreeGroupMessage1216>>;
type TreeGroupMessages1216=TreeMessagePages1632<Option<TreeKey1214>,TreeGroupBucket1216>;
fn tree_conditioned_probe1632(key:&TreeGroupKey1216,calls:usize)->Result<CanonicalProbe1298,RelQueryError>{
    let shape=key.iter().fold(kernel_semantics::SemanticWorkEstimate::default(),|shape,(_,atom)|
        shape.saturating_add(kernel_semantics::canonical_eq_key_work_estimate(atom)));
    let mul=|a:usize,b:usize|a.checked_mul(b).ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105);
    Ok(CanonicalProbe1298{calls_left:mul(calls,key.len())?,atoms_left:mul(mul(shape.value_nodes,3)?,calls)?,
        bytes_left:mul(mul(shape.payload_bytes,2)?,calls)?,calls:0,atoms:0,bytes:0})
}
fn tree_conditioned_cmp1632(probe:&mut CanonicalProbe1298,left:&[(usize,TreeKey1214)],right:&[(usize,TreeKey1214)])
    ->Result<std::cmp::Ordering,RelQueryError>{
    for ((i,a),(j,b)) in left.iter().zip(right.iter()){
        let cmp=i.cmp(j);if cmp.is_ne(){return Ok(cmp);}
        let cmp=probe.compare_cells1364(std::slice::from_ref(a),std::slice::from_ref(b))?;
        if cmp.is_ne(){return Ok(cmp);}
    }
    Ok(left.len().cmp(&right.len()))
}
fn tree_conditioned_interval1639<K:Ord+Clone,V:Clone,A:kernel_persistent::MapAllocation1257>(
    map:&kernel_persistent::AllocatedOrdMap1257<K,V,A>,prefix:&TreeGroupKey1216,
    cells:impl Fn(&K)->&TreeGroupKey1216,work:&mut OccurrenceWork1105,
)->Result<std::ops::Range<usize>,RelQueryError>{
    let calls=map.lookup_comparison_bound1276().checked_mul(2).ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
    let mut probe=tree_conditioned_probe1632(prefix,calls)?;
    let result=prefix_interval1639(map,prefix,cells,|left,right|tree_conditioned_cmp1632(&mut probe,left,right));
    work.settle_canonical_probe1298(probe)?;
    result
}
#[cfg(test)]
#[test]
fn cont1639_typed_prefix_interval_does_not_reread_each_witness(){
    use kernel_semantics::CanonicalEqKey::{I64,TextExact};
    let text=|c:char|TextExact(c.to_string().repeat(8192).into());
    let prefix_for=|c|{let mut p=TreeGroupKey1216::with_capacity_in(1,cfmd_allocator::NativeAllocation);
        p.push((0,text(c)));p};
    let make=|c,i|{let mut key=prefix_for(c);key.push((1,I64(i)));Arc::new(key)};
    let mut index=PersistentOrdMap::default();
    index.insert(make('a',-1),());index.insert(make('z',-1),());
    for i in 0..64{index.insert(make('m',i),());}
    let prefix=prefix_for('m');
    let mut work=OccurrenceWork1105::new(1<<20);
    let range=tree_conditioned_interval1639(&index,&prefix,|k|k.as_ref(),&mut work).unwrap();
    assert_eq!(range,1..65);
    let found=index.iter_from_rank1103(range.start).take(range.len()).map(|(key,_)|key[1].1.clone()).collect::<Vec<_>>();
    assert_eq!(found,(0..64).map(I64).collect::<Vec<_>>());
    let actual=work.canonical_text_requested1274;
    assert!(actual>0&&actual<64*16384);
    assert_eq!(tree_conditioned_interval1639(&index,&prefix_for('n'),|k|k.as_ref(),&mut work).unwrap(),65..65);
    assert!(prefix_discharged1639(&prefix,0));assert!(!prefix_discharged1639(&prefix,1));
    println!("CONT1639_PREFIX_INTERVAL exact_matches=64 actual_text={actual} independent_per_row_lower=1048576 no_second_payload_pass=true PASS");
}
fn tree_canonical_eq1636(a:&TreeKey1214,b:&TreeKey1214,work:&mut OccurrenceWork1105)->Result<bool,RelQueryError>{
    Ok(work.compare_cold_gamma_cells1364(std::slice::from_ref(a),std::slice::from_ref(b))?.is_eq())
}
fn tree_member_count1636(class:&JoinGroup1212,restriction:Option<(&Order,bool)>,work:&mut OccurrenceWork1105)->Result<usize,RelQueryError>{
    let Some((order,exact))=restriction else{return Ok(class.members.len())};
    let map=&class.members;
    let mut probe=CanonicalProbe1298::for_order1336(order,map.lookup_comparison_bound1276())?;
    let result=if exact{map.try_get_by1276(|candidate|probe.compare_order1336(candidate,order)).map(|hit|usize::from(hit.is_some()))}
        else{map.try_rank_before1336(|candidate|{
            let cmp=probe.compare_order1336(candidate,order)?;
            Ok::<_,RelQueryError>(if cmp.is_eq(){std::cmp::Ordering::Less}else{cmp})
        })};
    work.settle_canonical_probe1298(probe)?;
    result
}
fn tree_separator_cmp1632(probe:&mut CanonicalProbe1298,left:&Option<TreeKey1214>,right:&Option<TreeKey1214>)
    ->Result<std::cmp::Ordering,RelQueryError>{probe.compare_cells1364(left.as_slice(),right.as_slice())}
fn tree_separator_get1632<'a>(map:&'a TreeGroupMessages1216,key:&Option<TreeKey1214>,work:&mut OccurrenceWork1105)
    ->Result<Option<&'a TreeGroupBucket1216>,RelQueryError>{
    let mut probe=CanonicalProbe1298::for_cells1364(key.as_slice(),map.lookup_comparison_bound1276())?;
    let result=map.try_get_by1276(|old|tree_separator_cmp1632(&mut probe,old,key));
    work.settle_canonical_probe1298(probe)?;
    Ok(result?.map(|(_,value)|value))
}
fn tree_conditioned_get1632<'a>(map:&'a TreeGroupBucket1216,key:&TreeGroupKey1216,work:&mut OccurrenceWork1105)
    ->Result<Option<(&'a Arc<TreeGroupRetainedKey1632>,&'a Arc<TreeGroupMessage1216>)>,RelQueryError>{
    let mut probe=tree_conditioned_probe1632(key,map.lookup_comparison_bound1276())?;
    let result=map.try_get_by1276(|old|tree_conditioned_cmp1632(&mut probe,old,key));
    work.settle_canonical_probe1298(probe)?;
    result
}
fn tree_full_message_get1632<'a>(messages:&'a TreeGroupMessages1216,separator:&Option<TreeKey1214>,group:&TreeGroupKey1216,
    work:&mut OccurrenceWork1105)->Result<Option<&'a Arc<TreeGroupMessage1216>>,RelQueryError>{
    Ok(if let Some(bucket)=tree_separator_get1632(messages,separator,work)?{
        tree_conditioned_get1632(bucket,group,work)?.map(|(_,v)|v)
    }else{None})
}
fn tree_message_page_edit1632<K:Ord+Clone,V:Clone>(map:&mut TreeMessagePages1632<K,V>,key:K,value:Option<V>,work:&mut OccurrenceWork1105,
    probe:CanonicalProbe1298,compare:impl Fn(&mut CanonicalProbe1298,&K,&K)->Result<std::cmp::Ordering,RelQueryError>)
    ->Result<Option<V>,RelQueryError>{
    let old_allocator=map.allocator1257().clone();
    map.set_allocator1257(work.replay_backing_allocator1257()?);
    let result=edit_output_key1339(map,key,value,work,probe,compare);
    if result.is_err(){map.set_allocator1257(old_allocator);}
    else if map.is_empty(){map.set_allocator1257(Default::default());}
    result
}
fn tree_message_page_mut1632<'a,K:Ord+Clone,V:Clone>(map:&'a mut TreeMessagePages1632<K,V>,key:&K,work:&mut OccurrenceWork1105,
    mut probe:CanonicalProbe1298,compare:impl Fn(&mut CanonicalProbe1298,&K,&K)->Result<std::cmp::Ordering,RelQueryError>)
    ->Result<&'a mut V,RelQueryError>{
    let allocator=work.replay_backing_allocator1257()?;
    map.set_allocator1257(allocator.clone());
    let before=allocator.0.live1257();let mut copied=0;
    let result=map.try_get_mut_admitted1298(key,|a,b|compare(&mut probe,a,b),|bytes|{
        copied=bytes.ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
        work.reserve_message1244(copied)
    });
    work.settle_canonical_probe1298(probe)?;
    let result=result?.ok_or_else(invalid)?;
    if allocator.0.is_funded1264(){
        let refund=hot_add1245(copied,before)?.checked_sub(allocator.0.live1257()).ok_or_else(invalid)?;
        work.release_message1244(refund);
    }
    Ok(result)
}
#[derive(Debug,Clone)]
struct TreeGroupRoleState1216 {
    classes:GroupBuckets1111,
    postings:Vec<TreePostings1214,cfmd_allocator::NativeAllocation>,
    messages:TreeGroupMessages1216,
}
#[derive(Debug)]
struct TreeGroupState1216 {
    roles:Vec<TreeGroupRoleState1216,cfmd_allocator::NativeAllocation>,
    backing1623:ReplayHeaderCharge1257,
}
impl TreeGroupState1216{
    fn owner_layout1623(&self)->Result<usize,RelQueryError>{
        let root=hot_add1245(rank_arc_layout1240::<Self>()?,rank_layout1240::<TreeGroupRoleState1216>(self.roles.capacity())?)?;
        self.roles.iter().try_fold(root,|n,role|hot_add1245(n,rank_layout1240::<TreePostings1214>(role.postings.capacity())?))
    }
}

fn hot_add1245(a:usize,b:usize)->Result<usize,RelQueryError>{rank_bytes_add1240(a,b)}
fn hot_vectors1245(groups:usize,orders:usize,raw:usize)->Result<usize,RelQueryError>{
    hot_add1245(rank_layout1240::<(usize,TreeKey1214)>(groups)?,hot_add1245(rank_layout1240::<(usize,Order)>(orders)?,rank_layout1240::<(usize,Value)>(raw)?)?)
}
// The predecessor stays pinned during an ordered graph edit. A decrease in
// reachable structural layout can retire a newly owned page; an affected
// predecessor page still reachable through another root is covered by copies.
// This settles structural bytes only, not nested K/V backing.
fn settle_hot_layout1248(work:&mut OccurrenceWork1105,reserved:usize,copies:usize,before:usize,after:usize)->Result<(),RelQueryError>{
    let total=hot_add1245(reserved,before)?;
    let keep=hot_add1245(copies,after)?;
    if keep>total{return Err(invalid())}
    work.release_message1244(total-keep);Ok(())
}
fn hot_insert1245<K:Ord+Clone,V:Clone>(map:&mut PersistentOrdMap<K,V>,key:K,value:V,work:&mut OccurrenceWork1105)->Result<Option<V>,RelQueryError>{
    let copies=map.cow_path_layout1245(&key,true).ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
    let bound=map.private_insert_layout_bound1240().ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
    let reserved=hot_add1245(copies,bound)?;
    work.reserve_message1244(reserved)?;
    let before=map.estimated_heap_bytes();
    let (next,old)=std::mem::take(map).into_insert1085(key,value);
    let after=next.estimated_heap_bytes();*map=next;
    settle_hot_layout1248(work,reserved,copies,before,after)?;Ok(old)
}
fn hot_mut1245<'a,K:Ord+Clone,V:Clone>(map:&'a mut PersistentOrdMap<K,V>,key:&K,work:&mut OccurrenceWork1105)->Result<&'a mut V,RelQueryError>{
    work.reserve_message1244(map.cow_path_layout1245(key,false).ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?)?;
    map.get_mut(key).ok_or_else(invalid)
}
fn hot_remove1245<K:Ord+Clone,V:Clone>(map:&mut PersistentOrdMap<K,V>,key:&K,work:&mut OccurrenceWork1105)->Result<V,RelQueryError>{
    let copies=map.cow_remove_path_layout1245(key).ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
    let bound=map.private_insert_layout_bound1240().and_then(|b|b.checked_mul(2)).ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
    let reserved=hot_add1245(copies,bound)?;
    work.reserve_message1244(reserved)?;
    let before=map.estimated_heap_bytes();
    let (next,old)=std::mem::take(map).into_remove1085(key);
    let after=next.estimated_heap_bytes();*map=next;
    settle_hot_layout1248(work,reserved,copies,before,after)?;old.ok_or_else(invalid)
}
fn hot_mark1245<K:Ord+Clone>(map:&mut PersistentOrdMap<K,()>,key:K,work:&mut OccurrenceWork1105)->Result<(),RelQueryError>{
    if !map.contains_key(&key){hot_insert1245(map,key,(),work)?;}Ok(())
}
fn hot_sum1245(value:&mut kernel_aggregate::ExactF64Sum,sum:&kernel_aggregate::ExactF64Sum,after:bool,work:&mut OccurrenceWork1105)->Result<(),RelQueryError>{
    let before=rank_layout1240::<u64>(value.limb_capacity1248())?;
    let (reserve,request)=value.merge_layout1245(sum,!after);
    let bytes=rank_layout1240::<u64>(request)?;work.reserve_message1244(bytes)?;
    if reserve!=0{value.try_reserve_limbs1244(reserve).map_err(|_|RelQueryError::OccurrenceWorkBudgetExceeded1105)?;}
    if after{value.merge(sum);}else{value.remove_sum(sum);}
    settle_hot_layout1248(work,bytes,0,before,rank_layout1240::<u64>(value.limb_capacity1248())?)
}
fn reconcile_coefficient_charge1335(charge:&mut ReplayHeaderCharge1257,allocator:&ReplayBackingAllocation1257,bytes:usize){
    if cfmd_allocator::AllocationObserver1257::same_owner(charge.observer1311(),&allocator.0){
        charge.reconcile_owned_layout1335(bytes);
    }else{*charge=allocator.charge_header(bytes);}
}
fn hot_class_mut1245<'a>(class:&'a mut Arc<JoinGroup1212>,work:&mut OccurrenceWork1105)->Result<&'a mut JoinGroup1212,RelQueryError>{
    let allocator=work.replay_backing_allocator1257()?;
    let header=rank_arc_layout1240::<JoinGroup1212>()?;
    let foreign=class.measure_charge1335.observer1311().is_funded1264()
        && !cfmd_allocator::AllocationObserver1257::same_owner(class.measure_charge1335.observer1311(),&allocator.0);
    if Arc::get_mut(class).is_none()||foreign{
        work.reserve_message1244(hot_add1245(header,rank_layout1240::<u64>(class.sum.magnitude_bits1244().div_ceil(64))?)?)?;
        *class=Arc::new(class.as_ref().clone());
    }
    let class=Arc::get_mut(class).expect("private coefficient owner");
    let bytes=hot_add1245(header,rank_layout1240::<u64>(class.sum.limb_capacity1248())?)?;
    reconcile_coefficient_charge1335(&mut class.measure_charge1335,&allocator,bytes);
    Ok(class)
}
fn hot_edit_measure1245(class:&mut JoinGroup1212,row:&Row,column:Option<usize>,after:bool,work:&mut OccurrenceWork1105)->Result<(),RelQueryError>{
    let Some(column)=column else{return Ok(())};
    let Some(Value::F64Bits(bits))=row.get(column) else{return Err(RelQueryError::TypeMismatch)};
    let value=f64::from_bits(*bits);
    if !value.is_finite(){class.nonfinite=if after{class.nonfinite.checked_add(1)}else{class.nonfinite.checked_sub(1)}.ok_or_else(invalid)?;return Ok(())}
    hot_edit_sum1248(&mut class.sum,value,after,work)?;
    let bytes=hot_add1245(rank_arc_layout1240::<JoinGroup1212>()?,rank_layout1240::<u64>(class.sum.limb_capacity1248())?)?;
    let allocator=work.replay_backing_allocator1257()?;
    reconcile_coefficient_charge1335(&mut class.measure_charge1335,&allocator,bytes);
    Ok(())
}
// Caller owns a newly allocated/cloned sum in the current admission scope.
fn hot_edit_sum1248(sum:&mut kernel_aggregate::ExactF64Sum,value:f64,after:bool,work:&mut OccurrenceWork1105)->Result<(),RelQueryError>{
    if !value.is_finite(){return Err(kernel_aggregate::AggregateError::NonFiniteInput.into())}
    if value==0.0{return Ok(())}
    let shift=((value.to_bits()>>52)&0x7ff).saturating_sub(1) as usize;
    // The local term owns a shifted mantissa, multiplication by one,
    // and the copied exact magnitude; no resident source payload is copied.
    let limbs=hot_add1245(shift/64,3)?.checked_mul(5).ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
    work.with_message1244(rank_layout1240::<u64>(limbs)?,|work|{
        let mut term=kernel_aggregate::ExactF64Sum::default();term.add(value)?;
        hot_sum1245(sum,&term,after,work)
    })
}
fn hot_message_mut1245<'a>(message:&'a mut Arc<TreeGroupMessage1216>,work:&mut OccurrenceWork1105)->Result<&'a mut TreeGroupMessage1216,RelQueryError>{
    let allocator=work.replay_backing_allocator1257()?;
    let header=rank_arc_layout1240::<TreeGroupMessage1216>()?;
    let foreign=message.coefficient_charge1335.observer1311().is_funded1264()
        && !cfmd_allocator::AllocationObserver1257::same_owner(message.coefficient_charge1335.observer1311(),&allocator.0);
    if Arc::get_mut(message).is_none()||foreign{
        let limbs=hot_add1245(message.mass.bit_len().div_ceil(64),message.sum.magnitude_bits1244().div_ceil(64))?;
        work.reserve_message1244(hot_add1245(header,rank_layout1240::<u64>(limbs)?)?)?;
        *message=Arc::new(message.as_ref().clone());
    }
    let message=Arc::get_mut(message).expect("private group message owner");
    let limbs=hot_add1245(message.mass.limb_capacity(),message.sum.limb_capacity1248())?;
    reconcile_coefficient_charge1335(&mut message.coefficient_charge1335,&allocator,
        hot_add1245(header,rank_layout1240::<u64>(limbs)?)?);
    Ok(message)
}
fn hot_coefficients1245(value:&mut TreeGroupMessage1216,mass:&ExactNatural,sum:&kernel_aggregate::ExactF64Sum,after:bool,work:&mut OccurrenceWork1105)->Result<(),RelQueryError>{
    let before=rank_layout1240::<u64>(value.mass.limb_capacity())?;
    let mass_reserve=if after&&!mass.is_zero(){hot_add1245(value.mass.bit_len().div_ceil(64).max(mass.bit_len().div_ceil(64)),1)?}else{0};
    let mass_request=if mass_reserve>value.mass.limb_capacity(){mass_reserve}else{0};
    let requested=rank_layout1240::<u64>(mass_request)?;work.reserve_message1244(requested)?;
    if mass_request!=0{value.mass.try_reserve_limbs1244(mass_reserve).map_err(|_|RelQueryError::OccurrenceWorkBudgetExceeded1105)?;}
    if after{
        if !value.mass.checked_add_assign_reserved1240(mass){return Err(invalid())}
    }else if !value.mass.checked_sub_assign(mass){return Err(invalid())}
    settle_hot_layout1248(work,requested,0,before,rank_layout1240::<u64>(value.mass.limb_capacity())?)?;
    hot_sum1245(&mut value.sum,sum,after,work)

}
fn tree_group_merge1216<T:Clone>(a:&[(usize,T)],b:&[(usize,T)])->Vec<(usize,T),cfmd_allocator::NativeAllocation>{
    let mut result=Vec::with_capacity_in(a.len()+b.len(),cfmd_allocator::NativeAllocation);
    let mut i=0;let mut j=0;
    while i<a.len()&&j<b.len(){if a[i].0<b[j].0{result.push(a[i].clone());i+=1;}else{debug_assert_ne!(a[i].0,b[j].0);result.push(b[j].clone());j+=1;}}
    result.extend_from_slice(&a[i..]);result.extend_from_slice(&b[j..]);result
}

// Contract borrowed messages. Recursive frames are released after their
// callback, while only newly owned message backing is retained in the ledger.
fn tree_group_terms1216(states:&[TreeGroupRoleState1216],index:usize,role:&TreeJoinRole1214,key:&CanonicalRowKey,output:ProjectedOutput1217,crossings:usize,
    work:&mut OccurrenceWork1105,mut emit:impl FnMut(&TreeGroupKey1216,&ExactNatural,&kernel_aggregate::ExactF64Sum,&TreeGroupOrders1216,&TreeGroupRaw1216,&mut OccurrenceWork1105)->Result<(),RelQueryError>)->Result<(),RelQueryError>{
    work.charge(1)?;
    let Some(class)=grouped_lookup1616(&states[index].classes,key,work)? else{return Ok(())};
    let fixed=hot_add1245(rank_layout1240::<&TreeGroupBucket1216>(role.children.len())?,hot_add1245(hot_vectors1245(hot_add1245(role.groups.len(),role.constraints.len())?,1,role.groups.len())?,rank_layout1240::<u64>(1)?)?)?;
    work.with_message1244(fixed,|work|{
        let mut buckets=Vec::with_capacity_in(role.children.len(),cfmd_allocator::MetadataAllocation);
        for &(child,slot) in &role.children {
            work.charge(1)?;
            let Some(bucket)=tree_separator_get1632(&states[child].messages,&Some(key[slot].clone()),work)? else{return Ok(())};
            buckets.push(bucket);
        }
        let count=class.members.len();
        if count==0{return Ok(())}
        let (order,entry)=class.members.iter().next().ok_or_else(invalid)?;
        let mut group=TreeGroupKey1216::with_capacity_in(role.groups.len()+role.constraints.len(),cfmd_allocator::NativeAllocation);
        let mut raw=TreeGroupRaw1216::with_capacity_in(role.groups.len(),cfmd_allocator::NativeAllocation);
        for (i,&(id,_,_)) in role.constraints.iter().enumerate(){group.push((id,key[role.keys.len()+i].clone()));}
        for (i,&(pos,col,_)) in role.groups.iter().enumerate(){group.push((crossings+pos,key[role.keys.len()+role.constraints.len()+i].clone()));raw.push((pos,entry.row.get(col).cloned().ok_or_else(invalid)?));}
        let mut orders=TreeGroupOrders1216::with_capacity_in(1,cfmd_allocator::NativeAllocation);orders.push((role.leaf,order.clone()));
        fn visit(buckets:&[&TreeGroupBucket1216],group:&TreeGroupKey1216,mass:&ExactNatural,orders:&TreeGroupOrders1216,raw:&TreeGroupRaw1216,class:&JoinGroup1212,local_count:usize,measured:bool,output:ProjectedOutput1217,crossings:usize,work:&mut OccurrenceWork1105,
            emit:&mut impl FnMut(&TreeGroupKey1216,&ExactNatural,&kernel_aggregate::ExactF64Sum,&TreeGroupOrders1216,&TreeGroupRaw1216,&mut OccurrenceWork1105)->Result<(),RelQueryError>)->Result<(),RelQueryError>{
            if let Some((bucket,rest))=buckets.split_first(){
                work.with_message1244(rank_layout1240::<(usize,TreeKey1214)>(group.len().min(crossings))?,|work|{
                    let prefix=bucket.iter().next().map(|(key,_)|prefix1218(group,key,crossings)).unwrap_or_else(||TreeGroupKey1216::new_in(cfmd_allocator::NativeAllocation));
                    if !prefix.is_empty(){work.charge(prefix.len().saturating_add(1))?;}
                    let range=tree_conditioned_interval1639(bucket,&prefix,|k|&k.cells,work)?;
                    for (key,msg) in bucket.iter_from_rank1103(range.start).take(range.len()){
                        work.charge(1)?;
                        if crossings!=0{work.charge(crossings.saturating_mul(2))?;}
                        let (o,r)=msg.first()?;
                        let vectors=hot_vectors1245(hot_add1245(group.len(),key.len())?,hot_add1245(orders.len(),o.len())?,hot_add1245(raw.len(),r.len())?)?;
                        let m=mass.bit_len().div_ceil(64);let n=if output.tracks_mass(){msg.mass.bit_len().div_ceil(64)}else{0};
                        let bytes=hot_add1245(vectors,rank_layout1240::<u64>(hot_add1245(hot_add1245(m,m)?,n)?)?)?;
                        work.with_message1244(bytes,|work|{
                            let Some(joined)=merge_admitted1636(group,key,crossings,|id,a,b|if prefix_discharged1639(&prefix,id){Ok(true)}else{tree_canonical_eq1636(a,b,work)})? else {return Ok(())};
                            let mut product=mass.clone();if output.tracks_mass(){product.multiply_assign(&msg.mass);}
                            visit(rest,&joined,&product,&tree_group_merge1216(orders,o),&tree_group_merge1216(raw,r),class,local_count,measured,output,crossings,work,emit)
                        })?;
                    }Ok(())
                })?;
            }else{
                work.charge(1)?;
                if class.nonfinite!=0{return Err(kernel_aggregate::AggregateError::NonFiniteInput.into())}
                let m=mass.bit_len().div_ceil(64);let s=if measured{class.sum.magnitude_bits1244().div_ceil(64)}else{0};
                let count_limbs=if output.tracks_mass(){hot_add1245(hot_add1245(m,m)?,2)?}else{0};
                let sum_limbs=if measured{hot_add1245(hot_add1245(s,s)?,m)?}else{0};
                work.with_message1244(rank_layout1240::<u64>(hot_add1245(count_limbs,sum_limbs)?)?,|work|{
                    let count=if output.tracks_mass(){let mut count=mass.clone();count.multiply_assign(&ExactNatural::from_u128(local_count as u128));count}else{ExactNatural::zero()};
                    let mut sum=kernel_aggregate::ExactF64Sum::default();if measured{sum=class.sum.clone();sum.multiply_exact(mass);}
                    emit(group,&count,&sum,orders,raw,work)
                })?;
            }Ok(())
        }
        visit(&buckets,&group,&ExactNatural::one(),&orders,&raw,class,count,role.measure.is_some(),output,crossings,work,&mut emit)
    })
}

fn tree_group_role_layout1245(spec:&TreeJoinSpec1214)->Result<usize,RelQueryError>{
    spec.roles.iter().try_fold(rank_layout1240::<TreeGroupRoleState1216>(spec.roles.len())?,|n,r|hot_add1245(n,rank_layout1240::<TreePostings1214>(r.keys.len())?))
}
// One retained native layout per generation. The old contraction borrows the
// exact prior role-array owner instead of allocating an additional snapshot.
fn tree_group_owner1623<'a>(owner:&'a mut Option<Arc<TreeGroupState1216>>,spec:&TreeJoinSpec1214,work:&mut OccurrenceWork1105)
    ->Result<(&'a mut TreeGroupState1216,Option<Arc<TreeGroupState1216>>),RelQueryError>{
    let allocator=work.replay_backing_allocator1257()?;
    if let Some(old)=owner.as_ref(){
        if old.roles.len()!=spec.roles.len()||old.roles.iter().zip(&spec.roles).any(|(a,b)|a.postings.len()!=b.keys.len()){
            return Err(invalid());
        }
    }
    work.reserve_message1244(hot_add1245(rank_arc_layout1240::<TreeGroupState1216>()?,tree_group_role_layout1245(spec)?)?)?;
    let mut roles=Vec::new_in(cfmd_allocator::NativeAllocation);
    roles.try_reserve_exact(spec.roles.len()).map_err(|_|RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
    for (i,role) in spec.roles.iter().enumerate(){
        let mut postings=Vec::new_in(cfmd_allocator::NativeAllocation);
        postings.try_reserve_exact(role.keys.len()).map_err(|_|RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
        if let Some(old)=owner.as_ref(){
            let role=&old.roles[i];
            postings.extend(role.postings.iter().cloned());
            roles.push(TreeGroupRoleState1216{postings,classes:role.classes.clone(),messages:role.messages.clone()});
        }else{
            postings.resize_with(role.keys.len(),TreePostings1214::default);
            roles.push(TreeGroupRoleState1216{postings,classes:Default::default(),messages:Default::default()});
        }
    }
    let mut state=TreeGroupState1216{roles,backing1623:Default::default()};
    state.backing1623=allocator.charge_header(state.owner_layout1623()?);
    let old=std::mem::replace(owner,Some(Arc::new(state)));
    Ok((Arc::get_mut(owner.as_mut().expect("installed projected tree role owner")).expect("private projected tree role owner"),old))
}
#[cfg(test)]
#[test]
fn cont1624_projected_tree_roles_borrow_original_generation(){
    use std::{alloc::Layout,sync::atomic::AtomicUsize};
    let fund=OccurrenceWork1105::replay_backing_fund_layout1259();
    let role=|node,columns|TreeJoinRole1214{node,keys:(0..columns).map(|i|(i,SemanticId::new(1))).collect(),
        children:vec![],measure:None,leaf:node,groups:vec![],predicates:vec![],constraints:vec![]};
    let spec=TreeJoinSpec1214{roles:vec![role(0,1),role(1,2),role(2,1)],sum:false,
        shape:TreeOrderShape1216::Leaf(0),crossings:0,output_width:0};
    let header=Layout::new::<[AtomicUsize;2]>().extend(Layout::new::<TreeGroupState1216>()).unwrap().0.pad_to_align().size();
    let expected=header+Layout::array::<TreeGroupRoleState1216>(3).unwrap().size()
        +Layout::array::<TreePostings1214>(4).unwrap().size();
    let new_work=|pool:&Arc<_>|OccurrenceWork1105::new(1024).with_shared_preview_budget1252(Arc::clone(pool));
    let short=Arc::new(CoveredPreviewBudget1252::new(fund+expected-1));
    let mut slot=None;let mut refuse=new_work(&short);
    assert!(matches!(tree_group_owner1623(&mut slot,&spec,&mut refuse),Err(RelQueryError::OccurrenceSharedBudgetBusy1252)));
    let unshared=Arc::new(CoveredPreviewBudget1252::new(1<<20));
    let mut local=OccurrenceWork1105::new(1024).with_covered_scratch_limit1241(fund+expected-1)
        .with_shared_preview_budget1252(Arc::clone(&unshared));
    assert!(matches!(tree_group_owner1623(&mut slot,&spec,&mut local),Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)));
    drop(local);assert_eq!(unshared.reserved(),0);
    assert!(slot.is_none());drop(refuse);assert_eq!(short.reserved(),0);
    let pool=Arc::new(CoveredPreviewBudget1252::new(2*(fund+expected)));
    let mut first=new_work(&pool);
    let (active,prior)=tree_group_owner1623(&mut slot,&spec,&mut first).unwrap();
    assert!(prior.is_none());
    let pointer=active.roles.as_ptr();
    let posting=active.roles[1].postings.as_ptr();
    drop(first);assert_eq!(pool.reserved(),fund+expected);
    let mut second=new_work(&pool);
    let (active,prior)=tree_group_owner1623(&mut slot,&spec,&mut second).unwrap();
    let prior=prior.unwrap();
    assert_ne!(active.roles.as_ptr(),pointer);
    assert_eq!(prior.roles.as_ptr(),pointer);
    assert_eq!(prior.roles[1].postings.as_ptr(),posting);
    assert_eq!(active.roles.capacity(),3);
    assert_eq!(active.roles.iter().map(|r|r.postings.capacity()).sum::<usize>(),4);
    drop(second);assert_eq!(pool.reserved(),2*(fund+expected));
    drop(slot);assert_eq!(pool.reserved(),fund+expected);
    drop(prior);assert_eq!(pool.reserved(),0);
    println!("CONT1624_PROJECTED_ROLE exact_layout={expected} same_predecessor_arrays=true one_short=true last_drop=0 PASS");
}
fn tree_group1216(owner:&mut Option<Arc<TreeGroupState1216>>,node:NodeId,spec:&TreeJoinSpec1214,output:ProjectedOutput1217,deltas:&NodeDeltas1233,ctx:&SemanticContext,reg:&SemanticRegistry,work:&mut OccurrenceWork1105,debt_changes:&mut Vec<CanonicalRowKey>)->Result<Desired,RelQueryError>{
    let _phase=cfmd_allocator::AllocationPhase::start("query1216_projected_tree_join");
    work.with_hot_message_owner1245(|work|{
    let (state,old_owner)=tree_group_owner1623(owner,spec,work)?;
    let old=old_owner.as_ref().map(|s|s.roles.as_slice()).unwrap_or_default();
    let changed_layout=rank_layout1240::<PersistentOrdMap<TreeKey1214,()>>(spec.roles.len())?;
    work.with_message1244(changed_layout,|work|{
    let mut changed=Vec::<PersistentOrdMap<TreeKey1214,()>>::with_capacity(spec.roles.len());let mut out=Desired::new();
    for (index,role) in spec.roles.iter().enumerate(){
        let root=index+1==spec.roles.len();let mut touched=PersistentOrdMap::<CanonicalRowKey,()>::default();
        let local=&mut state.roles[index];
        for after in [false,true]{for edit in deltas.get(&role.node).ok_or_else(invalid)?.iter(){
            let Some(entry)=(if after{&edit.after}else{&edit.before})else{continue};
            if !role.accepts1218(&entry.row,ctx,reg,work)?{continue;}
            work.charge(role.keys.len().saturating_add(role.groups.len()).saturating_add(role.constraints.len()).saturating_add(1))?;
            let checkpoint=work.key_backing_reserved1243;
            let width=role.keys.len().checked_add(role.constraints.len()).and_then(|n|n.checked_add(role.groups.len()))
                .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
            let candidate=canonical_tuple1301(work,width,|work,owner|decode_tuple1301(width,owner,
                role.keys.iter().copied().chain(role.constraints.iter().map(|&(_,c,eq)|(c,eq)))
                .chain(role.groups.iter().map(|&(_,c,eq)|(c,eq))).map(|(col,eq)|
                    work.eq_key1242(ctx,reg,eq,entry.row.get(col).ok_or_else(invalid)?))))?;
            let existing=work.lookup_canonical_key1276(&local.classes,&candidate)?.map(|(k,_)|k);
            let existing=if existing.is_some(){existing}else{work.lookup_canonical_key1276(&touched,&candidate)?.map(|(k,_)|k)};
            let key=if let Some(existing)=existing{
                let key=existing.clone();drop(candidate);work.key_backing_reserved1243=checkpoint;key
            }else{candidate};
            let present=grouped_lookup1616(&local.classes,&key,work)?.is_some();
            if after{
                if !present{
                    work.reserve_message1244(rank_arc_layout1240::<JoinGroup1212>()?)?;
                    grouped_edit1616(&mut local.classes,key.clone(),Some(share(Default::default())),work)?;
                }
                let class=hot_class_mut1245(grouped_mut1616(&mut local.classes,&key,work)?,work)?;
                edit_group_member1615(class,entry,true,work)?;
                hot_edit_measure1245(class,&entry.row,role.measure,true,work)?;
            }else{
                let class=hot_class_mut1245(grouped_mut1616(&mut local.classes,&key,work)?,work)?;
                edit_group_member1615(class,entry,false,work)?;
                hot_edit_measure1245(class,&entry.row,role.measure,false,work)?;
                if class.members.is_empty(){retire_group_class1616(grouped_edit1616(&mut local.classes,key.clone(),None,work)?.ok_or_else(invalid)?,work)?;}
            }
            if present!=grouped_lookup1616(&local.classes,&key,work)?.is_some(){for (slot,postings) in local.postings.iter_mut().enumerate(){
                if !role.children.iter().any(|&(_,s)|s==slot){continue;}
                edit_tree_posting1600(postings,&key[slot],&key,present,work)?;
            }}
            hot_mark1245(&mut touched,key,work)?;
        }}
        for &(child,slot) in &role.children{for (k,_) in changed[child].iter(){
            work.charge(2)?;let before=if let Some(role)=old.get(index){lookup_tree_posting1600(&role.postings[slot],k,work)?}else{None};let after=lookup_tree_posting1600(&state.roles[index].postings[slot],k,work)?;
            for bucket in [before,after.filter(|a|before.is_none_or(|b|!b.shares_root_with(a)))].into_iter().flatten(){
                for (key,_) in bucket.iter(){work.charge(1)?;hot_mark1245(&mut touched,key.clone(),work)?;}
            }
        }}
        // Stage only the changed role's message root; remove every old term
        // before installing new witnesses, so order reuse cannot collide.
        let mut messages=state.roles[index].messages.clone();
        let mut modified=PersistentOrdMap::<(Option<TreeKey1214>,Arc<TreeGroupRetainedKey1632>),()>::default();
        for after in [false,true]{let roles=if after{state.roles.as_slice()}else if old.is_empty(){continue}else{old};for (key,_) in touched.iter(){
            let separator=if root{None}else{Some(key[0].clone())};
            tree_group_terms1216(roles,index,role,key,output,spec.crossings,work,|group,mass,sum,orders,raw,work|{
                work.charge(1)?;
                if after&&tree_separator_get1632(&messages,&separator,work)?.is_none(){
                    let probe=CanonicalProbe1298::for_cells1364(separator.as_slice(),messages.lookup_comparison_bound1276())?;
                    tree_message_page_edit1632(&mut messages,separator.clone(),Some(Default::default()),work,probe,tree_separator_cmp1632)?;
                }
                let probe=CanonicalProbe1298::for_cells1364(separator.as_slice(),messages.lookup_comparison_bound1276())?;
                let bucket=tree_message_page_mut1632(&mut messages,&separator,work,probe,tree_separator_cmp1632)?;
                let group=if let Some((existing,_))=tree_conditioned_get1632(bucket,group,work)?{existing.clone()}else{
                    if !after{return Err(invalid())}
                    let alloc=work.replay_backing_allocator1257()?;
                    let bytes=hot_add1245(rank_arc_layout1240::<TreeGroupRetainedKey1632>()?,rank_layout1240::<(usize,TreeKey1214)>(group.len())?)?;
                    let header=rank_arc_layout1240::<TreeGroupMessage1216>()?;
                    work.reserve_message1244(hot_add1245(bytes,header)?)?;
                    let key=Arc::new(TreeGroupRetainedKey1632{cells:group.clone(),_charge:alloc.charge_header(bytes)});
                    let value=Arc::new(TreeGroupMessage1216{coefficient_charge1335:alloc.charge_header(header),..Default::default()});
                    let probe=tree_conditioned_probe1632(&key,bucket.lookup_comparison_bound1276())?;
                    tree_message_page_edit1632(bucket,key.clone(),Some(value),work,probe,
                        |p,a,b|tree_conditioned_cmp1632(p,a,b))?;key
                };
                let probe=tree_conditioned_probe1632(&group,bucket.lookup_comparison_bound1276())?;
                let value=tree_message_page_mut1632(bucket,&group,work,probe,|p,a,b|tree_conditioned_cmp1632(p,a,b))?;
                let value=hot_message_mut1245(value,work)?;
                hot_coefficients1245(value,mass,sum,after,work)?;
                let coefficient_words=hot_add1245(value.mass.limb_capacity(),value.sum.limb_capacity1248())?;
                let coefficient_bytes=hot_add1245(rank_arc_layout1240::<TreeGroupMessage1216>()?,rank_layout1240::<u64>(coefficient_words)?)?;
                let allocator=work.replay_backing_allocator1257()?;
                reconcile_coefficient_charge1335(&mut value.coefficient_charge1335,&allocator,coefficient_bytes);
                tree_witness_edit1625(&mut value.witnesses,orders,raw,after,work)?;
                if !after{
                    if output.tracks_mass()&&value.mass.is_zero()!=value.witnesses.is_empty(){return Err(invalid())}
                    if value.witnesses.is_empty(){
                        if !value.mass.is_zero()||value.sum!=Default::default(){return Err(invalid())}
                        let probe=tree_conditioned_probe1632(&group,bucket.lookup_comparison_bound1276())?;
                        tree_message_page_edit1632(bucket,group.clone(),None,work,probe,
                            |p,a,b|tree_conditioned_cmp1632(p,a,b))?.ok_or_else(invalid)?;
                    }
                    if bucket.is_empty(){
                        let probe=CanonicalProbe1298::for_cells1364(separator.as_slice(),messages.lookup_comparison_bound1276())?;
                        tree_message_page_edit1632(&mut messages,separator.clone(),None,work,probe,tree_separator_cmp1632)?.ok_or_else(invalid)?;
                    }
                }
                let modified_key=(separator.clone(),group);
                hot_mark1245(&mut modified,modified_key,work)?;
                Ok(())
            })?;
        }}
        release_private1247(touched,work);
        state.roles[index].messages=messages;
        let mut changed_separators=PersistentOrdMap::default();
        for ((separator,group),_) in modified.iter(){
            work.charge(1)?;
            let before=if let Some(role)=old.get(index){tree_full_message_get1632(&role.messages,separator,group,work)?}else{None};
            let after=tree_full_message_get1632(&state.roles[index].messages,separator,group,work)?;
            if root{
                if group.iter().any(|(id,_)|*id<spec.crossings){return Err(invalid())}
                if matches!(output,ProjectedOutput1217::Debt|ProjectedOutput1217::Rank){
                    if output==ProjectedOutput1217::Rank || before.map(|m|&m.mass)!=after.map(|m|&m.mass){
                        let key=canonical_tuple_atoms1309(work,group.len(),group.iter().map(|(_,v)|Ok(v.clone())))?;push_vec1247(debt_changes,key,work)?;
                    }
                    continue;
                }
                if output==ProjectedOutput1217::Aggregate && spec.output_width==0{continue;}
                let key=canonical_tuple_atoms1309(work,group.len(),group.iter().map(|(_,v)|Ok(v.clone())))?;let identity=own_identity1291(work,Derivation1105::Class(node,key))?;
                let entry=if let Some(value)=after{
                    let (orders,raw)=value.first()?;let width=hot_add1245(raw.len(),usize::from(output==ProjectedOutput1217::Aggregate))?;
                    let row=owned_row1260(work,width,|row|{
                        row.extend(raw.iter().map(|(_,v)|v.clone()));
                        if output==ProjectedOutput1217::Aggregate{
                            let aggregate=if spec.sum{Value::F64Bits(value.sum.finish().to_bits())}else{let mut count=kernel_aggregate::ExactCount::default();count.add_exact(&value.mass);Value::I64(count.finish_i64()?)};
                            row.push(aggregate);
                        }
                        Ok(())
                    })?;
                    Some(Entry{identity:identity.clone(),order:spec.shape.order(orders,work)?,row})
                }else{None};out.insert(identity,entry,work)?;
            }else if output==ProjectedOutput1217::Rank || match (before,after){(Some(a),Some(b))=>!a.same_projection(b,work)?,(None,None)=>false,_=>true}{
                hot_mark1245(&mut changed_separators,separator.clone().ok_or_else(invalid)?,work)?;
            }
        }
        if root && output==ProjectedOutput1217::Aggregate && spec.output_width==0{
            let value=state.roles[index].messages.get(&None).and_then(|b|b.iter().next().map(|(_,m)|m));
            let aggregate=if spec.sum{Value::F64Bits(value.map_or_else(||kernel_aggregate::ExactF64Sum::default().finish(),|v|v.sum.finish()).to_bits())}
                else{let mut count=kernel_aggregate::ExactCount::default();if let Some(v)=value{count.add_exact(&v.mass);}Value::I64(count.finish_i64()?)};
            let identity=own_identity1291(work,Derivation1105::Class(node,CanonicalRowKey::default()))?;
            out.insert(identity.clone(),Some(Entry{identity,order:own_order1295(work,OccurrenceOrder1105::Global)?,row:scalar_row1260(work,aggregate)?}),work)?;
        }
        release_private1247(modified,work);
        changed.push(changed_separators);
    }
    for frontier in changed{release_private1247(frontier,work);}
    Ok(out)
    })
    })
}

// A debt is exact in its owning separator message. The only narrowing is at
// the consumer's finite FIFO cutoff: any coefficient >= usize::MAX consumes
// every representable left occurrence, even if the exact coefficient is 2^72.
fn projected_debt1220<'a>(state:Option<&'a TreeGroupState1216>,key:&CanonicalRowKey,work:&mut OccurrenceWork1105)
    ->Result<Option<&'a ExactNatural>,RelQueryError>{
    let Some(bucket)=state.and_then(|s|s.roles.last()).and_then(|r|r.messages.get(&None)) else{return Ok(None)};
    // Closed root keys share one coordinate schema. Comparing just borrowed
    // values is therefore monotone, so no derived tuple, rank, or second
    // descent is required. The exact data-sensitive probe meters each atom.
    let calls=bucket.lookup_comparison_bound1276();
    let mut probe=CanonicalProbe1298::new(key,calls)?;
    probe.calls_left=calls.checked_mul(key.len()).ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
    let result=bucket.try_get_by1276(|projected|->Result<std::cmp::Ordering,RelQueryError>{
        for ((_,a),b) in projected.iter().zip(key.iter()){
            let cmp=probe.compare_cells1364(std::slice::from_ref(a),std::slice::from_ref(b))?;
            if cmp.is_ne(){return Ok(cmp);}
        }
        Ok(projected.len().cmp(&key.len()))
    });
    work.settle_canonical_probe1298(probe)?;
    Ok(result?.map(|(_,m)|&m.mass))
}

/// Restricted contraction over the same pinned local member owner. All
/// output coordinates are fixed by the requested class, so rank probes need
/// only open crossing coordinates, not raw witnesses or joined rows. Child
/// mass messages are retired once consumed by their unique tree parent.
fn rank_layout1240<T>(n:usize)->Result<usize,RelQueryError>{
    std::alloc::Layout::array::<T>(n).map(|layout|layout.size()).map_err(|_|RelQueryError::OccurrenceWorkBudgetExceeded1105)
}
fn rank_bytes_add1240(a:usize,b:usize)->Result<usize,RelQueryError>{
    a.checked_add(b).ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)
}
fn rank_arc_layout1240<T>()->Result<usize,RelQueryError>{
    std::alloc::Layout::new::<[usize;2]>().extend(std::alloc::Layout::new::<T>())
        .map(|(layout,_)|layout.pad_to_align().size()).map_err(|_|RelQueryError::OccurrenceWorkBudgetExceeded1105)
}
fn tree_rank_mass1230(state:&TreeGroupState1216,spec:&TreeJoinSpec1214,key:&CanonicalRowKey,
    bounds:&[Option<(&Order,bool)>],sizes:&[usize],work:&mut OccurrenceWork1105)->Result<ExactNatural,RelQueryError>{
    // These maps are private to one contraction and never cloned/published.
    // A branch separator shares coordinate backing; only new vectors and
    // limbs are charged, not the pinned semantic payload.
    type Bucket=PersistentOrdMap<Arc<TreeGroupKey1216>,ExactNatural>;
    type Messages=PersistentOrdMap<Option<TreeKey1214>,Bucket>;
    type Coord=(usize,TreeKey1214);
    fn visit(buckets:&[&Bucket],group:&TreeGroupKey1216,mass:&ExactNatural,crossings:usize,work:&mut OccurrenceWork1105,
        emit:&mut impl FnMut(&TreeGroupKey1216,&ExactNatural,&mut OccurrenceWork1105)->Result<(),RelQueryError>)->Result<(),RelQueryError>{
        if let Some((bucket,rest))=buckets.split_first(){
            let prefix_capacity=group.len().min(crossings);
            work.with_rank_scratch1235(rank_layout1240::<Coord>(prefix_capacity)?,|work|{
                let mut prefix=TreeGroupKey1216::new_in(cfmd_allocator::NativeAllocation);
                prefix.try_reserve_exact(prefix_capacity).map_err(|_|RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
                if let Some((sample,_))=bucket.iter().next(){for (id,_) in sample.iter(){
                    if *id>=crossings{break}let Ok(at)=group.binary_search_by_key(id,|p|p.0)else{break};prefix.push(group[at].clone());
                }}
                if !prefix.is_empty(){work.charge(prefix.len().saturating_add(1))?;}
                let range=tree_conditioned_interval1639(bucket,&prefix,|k|k.as_ref(),work)?;
                for (key,coefficient) in bucket.iter_from_rank1103(range.start).take(range.len()){
                    work.charge(1)?;
                    if crossings!=0{work.charge(crossings.saturating_mul(2))?;}
                    let coordinates=rank_layout1240::<Coord>(rank_bytes_add1240(group.len(),key.len())?)?;
                    // multiplied() temporarily retains the left clone and the
                    // m+n-limb product. Schoolbook multiplication cannot carry
                    // beyond m+n limbs (each operand is below its radix power).
                    let m=mass.bit_len().div_ceil(64);let n=coefficient.bit_len().div_ceil(64);
                    let limbs=rank_layout1240::<u64>(rank_bytes_add1240(rank_bytes_add1240(m,m)?,n)?)?;
                    work.with_rank_scratch1235(rank_bytes_add1240(coordinates,limbs)?,|work|{
                        let Some(joined)=merge_admitted1636(group,key,crossings,|id,a,b|if prefix_discharged1639(&prefix,id){Ok(true)}else{tree_canonical_eq1636(a,b,work)})? else{return Ok(())};
                        let product=mass.multiplied(coefficient);
                        visit(rest,&joined,&product,crossings,work,emit)
                    })?;
                }Ok(())
            })?;
        }else{work.charge(1)?;emit(group,mass,work)?;}
        Ok(())
    }
    // A term consumes at least one unit of the existing logical ledger. It
    // creates at most one separator and one coefficient. The source-derived
    // ceiling uses the largest possible private map height, crossing width,
    // and coefficient bits; recursive siblings need at most one frame per
    // role. No new fixed cap or conversion of payload bytes into work units.
    let role_count=spec.roles.len();
    let terms=work.remaining();
    let coords=spec.roles.iter().try_fold(0usize,|n,r|rank_bytes_add1240(n,r.constraints.len()))?;
    let bits=sizes.iter().try_fold(0usize,|n,&size|rank_bytes_add1240(n,(usize::BITS-size.leading_zeros()) as usize))?;
    let limbs=bits.div_ceil(64).max(1);
    let largest_key=rank_layout1240::<Coord>(coords)?;
    let largest_coefficient=rank_layout1240::<u64>(limbs)?;
    let array=rank_layout1240::<(Messages,usize,usize)>(role_count)?;
    let buckets_bytes=rank_layout1240::<&Bucket>(spec.roles.iter().map(|r|r.children.len()).max().unwrap_or(0))?;
    let group_bytes=rank_layout1240::<Coord>(spec.roles.iter().map(|r|r.constraints.len()).max().unwrap_or(0))?;
    let fixed=rank_bytes_add1240(rank_bytes_add1240(array,buckets_bytes)?,group_bytes)?;
    let map_bytes=rank_bytes_add1240(Messages::private_insert_layout_for_entries1240(terms).ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?,Bucket::private_insert_layout_for_entries1240(terms).ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?)?;
    let per_term=rank_bytes_add1240(rank_bytes_add1240(map_bytes,rank_arc_layout1240::<TreeGroupKey1216>()?)?,rank_bytes_add1240(largest_key,largest_coefficient)?)?;
    let per_frame=rank_bytes_add1240(rank_bytes_add1240(largest_key,largest_key)?,rank_bytes_add1240(rank_bytes_add1240(largest_coefficient,largest_coefficient)?,largest_coefficient)?)?;
    let derived=rank_bytes_add1240(fixed,rank_bytes_add1240(per_term.checked_mul(terms).ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?,rank_bytes_add1240(per_frame.checked_mul(role_count).ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?,rank_layout1240::<u64>(2)?)?)?)?;
    work.with_rank_probe1240(derived,|work|{
        // Product of the full cardinalities of a role's subtree bounds every
        // separator coefficient, including sums over disjoint local classes.
        // Sum the individual bit lengths instead of multiplying cardinalities.
        work.reserve_rank_scratch1240(fixed)?;
        let mut completed=Vec::<(Messages,usize,usize),_>::new_in(cfmd_allocator::NativeAllocation);
        completed.try_reserve_exact(role_count).map_err(|_|RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
        for (index,role) in spec.roles.iter().enumerate(){
            let mut messages=Messages::default();let root=index+1==role_count;
            let mut held=0usize;
            let size=*sizes.get(role.leaf).ok_or_else(invalid)?;
            let mut bits=(usize::BITS-size.leading_zeros()) as usize;
            for &(child,_) in &role.children{bits=rank_bytes_add1240(bits,completed[child].2)?;}
            let limbs=bits.div_ceil(64).max(1);
            let coefficient_bytes=rank_layout1240::<u64>(limbs)?;
            let mut buckets=Vec::new_in(cfmd_allocator::NativeAllocation);
            buckets.try_reserve_exact(role.children.len()).map_err(|_|RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
            let mut group=TreeGroupKey1216::new_in(cfmd_allocator::NativeAllocation);
            group.try_reserve_exact(role.constraints.len()).map_err(|_|RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
            'class: for (local,class) in state.roles[index].classes.iter(){
                work.charge(role.groups.len().saturating_add(1))?;
                for (i,(pos,_,_)) in role.groups.iter().enumerate(){
                    let a=key.get(*pos).ok_or_else(invalid)?;
                    let b=local.get(role.keys.len()+role.constraints.len()+i).ok_or_else(invalid)?;
                    if !tree_canonical_eq1636(a,b,work)?{continue 'class;}
                }
                work.charge(1)?;buckets.clear();
                for &(child,slot) in &role.children{
                    work.charge(1)?;
                    let Some(bucket)=completed[child].0.get(&Some(local[slot].clone()))else{continue 'class};
                    buckets.push(bucket);
                }
                let count=tree_member_count1636(class,bounds[role.leaf],work)?;
                if count==0{continue}
                let separator=if root{None}else{Some(local[0].clone())};
                group.clear();for (i,&(id,_,_)) in role.constraints.iter().enumerate(){group.push((id,local[role.keys.len()+i].clone()));}
                work.with_rank_scratch1235(rank_layout1240::<u64>(2)?,|work|{
                    let mass=ExactNatural::from_u128(count as u128);
                    visit(&buckets,&group,&mass,spec.crossings,work,&mut |group,mass,work|{
                        if class.nonfinite!=0{return Err(kernel_aggregate::AggregateError::NonFiniteInput.into())}
                        work.charge(1)?;
                        if !messages.contains_key(&separator){
                            let before=messages.estimated_heap_bytes();
                            let reserved=messages.private_insert_layout_bound1240().ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
                            work.reserve_rank_scratch1240(reserved)?;
                            messages=std::mem::take(&mut messages).into_insert1085(separator.clone(),Default::default()).0;
                            let retained=messages.estimated_heap_bytes().saturating_sub(before);
                            if retained>reserved{return Err(invalid())}
                            work.release_rank_scratch1240(reserved-retained);held=rank_bytes_add1240(held,retained)?;
                        }
                        let bucket=messages.get_mut(&separator).ok_or_else(invalid)?;
                        if let Some(value)=bucket.get_mut(group){
                            if !value.checked_add_assign_reserved1240(mass){return Err(invalid())}
                        }else{
                            let before=bucket.estimated_heap_bytes();
                            let structural=bucket.private_insert_layout_bound1240().ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
                            let key_bytes=rank_bytes_add1240(rank_layout1240::<Coord>(group.len())?,rank_arc_layout1240::<TreeGroupKey1216>()?)?;
                            let payload=rank_bytes_add1240(key_bytes,coefficient_bytes)?;
                            let reserved=rank_bytes_add1240(structural,payload)?;
                            work.reserve_rank_scratch1240(reserved)?;
                            let mut owned=TreeGroupKey1216::new_in(cfmd_allocator::NativeAllocation);
                            owned.try_reserve_exact(group.len()).map_err(|_|RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
                            owned.extend_from_slice(group);
                            let mut value=ExactNatural::try_with_limb_capacity(limbs).map_err(|_|RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
                            if mass.bit_len().div_ceil(64)>limbs{return Err(invalid())}
                            value.clone_from(mass);
                            *bucket=std::mem::take(bucket).into_insert1085(Arc::new(owned),value).0;
                            let retained=rank_bytes_add1240(bucket.estimated_heap_bytes().saturating_sub(before),payload)?;
                            if retained>reserved{return Err(invalid())}
                            work.release_rank_scratch1240(reserved-retained);held=rank_bytes_add1240(held,retained)?;
                        }Ok(())
                    })
                })?;
            }
            drop(buckets);drop(group);
            for &(child,_) in &role.children{
                let (retired,bytes,_)=std::mem::take(&mut completed[child]);drop(retired);work.release_rank_scratch1240(bytes);
            }
            completed.push((messages,held,bits));
        }
        let empty=TreeGroupKey1216::new_in(cfmd_allocator::NativeAllocation);
        Ok(completed.last().and_then(|m|m.0.get(&None)).and_then(|m|m.get(&empty)).cloned().unwrap_or_default())
    })
}
fn tree_rank_entry1230(state:&TreeGroupState1216,spec:&TreeJoinSpec1214,key:&CanonicalRowKey,rank:ExactNatural,
    leaves:&[&RetainedOutputMap1264<Order>],work:&mut OccurrenceWork1105)->Result<Entry,RelQueryError>{
    let count=leaves.len();
    let bits=leaves.iter().try_fold(0usize,|n,l|rank_bytes_add1240(n,(usize::BITS-l.len().leading_zeros()) as usize))?;
    let vectors=rank_bytes_add1240(rank_layout1240::<usize>(count.checked_mul(2).ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?)?,rank_layout1240::<Option<(&Order,bool)>>(count)?)?;
    let descriptors=rank_bytes_add1240(rank_layout1240::<&Entry>(count)?,rank_layout1240::<(usize,Order)>(count)?)?;
    let bytes=rank_bytes_add1240(rank_bytes_add1240(vectors,descriptors)?,rank_layout1240::<u64>(bits.div_ceil(64).max(1))?)?;
    work.with_rank_scratch1235(bytes,|work|{
    let sizes=leaves.iter().map(|l|l.len()).collect::<Vec<_>>();
    let selected=crate::conditioned_projection1218::select_rank1230(&sizes,rank,|prefix,upper|{
        work.charge(prefix.len().saturating_add(1))?;
        let mut bounds=vec![None;leaves.len()];
        for (i,&p) in prefix.iter().enumerate(){bounds[i]=Some((leaves[i].key_at_rank(p).ok_or_else(invalid)?,true));}
        bounds[prefix.len()]=Some((leaves[prefix.len()].key_at_rank(upper).ok_or_else(invalid)?,false));
        tree_rank_mass1230(state,spec,key,&bounds,&sizes,work)
    })?;
    let entries=leaves.iter().zip(selected).map(|(l,p)|l.entry_at_rank1189(p).map(|(_,e)|e).ok_or_else(invalid)).collect::<Result<Vec<_>,_>>()?;
    let orders=entries.iter().enumerate().map(|(i,e)|(i,e.order.clone())).collect::<Vec<_>>();
    let row=owned_row1260(work,spec.output_width,|row|{
        row.resize(spec.output_width,Value::Unit);
        for role in &spec.roles{for &(pos,col,_) in &role.groups{row[pos]=entries[role.leaf].row.get(col).cloned().ok_or_else(invalid)?;}}
        Ok(())
    })?;
    Ok(Entry{identity:spec.shape.identity1230(&entries,work)?,order:spec.shape.order(&orders,work)?,row})
    })
}
fn rank_entry1231(node:NodeId,ops:&BTreeMap<NodeId,Op>,states:&StateIndex1282,key:&CanonicalRowKey,mut rank:ExactNatural,work:&mut OccurrenceWork1105)->Result<Entry,RelQueryError>{
    work.charge(1)?;
    let state=states.get(&node).ok_or_else(invalid)?;
    match ops.get(&node).ok_or_else(invalid)? {
        Op::TreeProject(spec,ProjectedOutput1217::Rank)=>{
            let tree=state.tree_group.as_deref().ok_or_else(invalid)?;
            let mut roles=spec.roles.iter().collect::<Vec<_>>();roles.sort_unstable_by_key(|r|r.leaf);
            let leaves=roles.into_iter().map(|r|states.get(&r.node).map(|s|&s.output.order).ok_or_else(invalid)).collect::<Result<Vec<_>,_>>()?;
            tree_rank_entry1230(tree,spec,key,rank,&leaves,work)
        },
        Op::DebtProject(child,columns,true)=>{
            let debt=state.debt.as_deref().ok_or_else(invalid)?;
            let child_state=states.get(child).map(|state|state.payload()).ok_or_else(invalid)?;
            let bucket=debt.preimages1233.get(key).ok_or_else(invalid)?;
            work.charge(bucket.len())?;
            let descriptors=std::alloc::Layout::array::<&CanonicalRowKey>(bucket.len()).map_err(|_|RelQueryError::OccurrenceWorkBudgetExceeded1105)?.size()
                .checked_add(std::alloc::Layout::array::<&ExactNatural>(bucket.len()).map_err(|_|RelQueryError::OccurrenceWorkBudgetExceeded1105)?.size()).ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
            work.with_rank_scratch1235(descriptors,|work|{
                let mut keys=Vec::new_in(cfmd_allocator::NativeAllocation);
                let mut masses=Vec::new_in(cfmd_allocator::NativeAllocation);
                keys.try_reserve_exact(bucket.len()).map_err(|_|RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
                masses.try_reserve_exact(bucket.len()).map_err(|_|RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
                for (key,_) in bucket.iter(){keys.push(key);masses.push(debt_mass1221(Some(child_state),key,work)?.ok_or_else(invalid)?);}
                let layout=crate::conditioned_projection1218::RankMergeLayout1235::new(&masses)?;
                let (_,mut entry)=work.with_rank_scratch1235(layout.bytes,|work|crate::conditioned_projection1218::select_merged_rank_with_layout1235(&masses,rank,layout,|i,r|{
                    let entry=rank_entry1231(*child,ops,states,keys[i],r.clone(),work)?;Ok((entry.order.clone(),entry))
                }))?;
                entry.row=projected_row1260(work,&entry.row,columns)?;Ok(entry)
            })
        },
        Op::DebtAnti(a,_,_,_,true)=>{
            if !debt_mass1221(Some(state),key,work)?.is_some_and(|mass|&rank<mass){return Err(invalid())}
            rank_entry1231(*a,ops,states,key,rank,work)
        },
        Op::DebtBinary(a,b,_,projected,subtract,true)=>{
            let debt=state.debt.as_deref().ok_or_else(invalid)?;
            let children=[*a,*b];
            let mass=|i:usize,work:&mut OccurrenceWork1105|if projected[i]{debt_mass1221(states.get(&children[i]).map(|state|state.payload()),key,work)}else{Ok(grouped_lookup1616(&debt.operands[i],key,work)?.map(|mass|&mass.value))};
            let side=if *subtract{if let Some(right)=mass(1,work)?{rank.add_assign(right);}0}
                else if mass(0,work)?.is_some_and(|left|&rank<left){0}
                else{if let Some(left)=mass(0,work)?{if !rank.checked_sub_assign(left){return Err(invalid())}}1};
            let entry=if projected[side]{rank_entry1231(children[side],ops,states,key,rank,work)?}
                else{let at=rank.to_u64().and_then(|n|usize::try_from(n).ok()).ok_or_else(invalid)?;
                    let fiber=if side==0{&state.left}else{&state.right};
                    fiber.get(key).and_then(|f|f.entry_at_rank1189(at)).map(|(_,e)|e.clone()).ok_or_else(invalid)?};
            if *subtract{Ok(entry)}else{branch(node,side!=0,&entry,work)}
        },
        _=>Err(invalid()),
    }
}
fn tree_rank_blocker1230(state:&mut State,ops:&BTreeMap<NodeId,Op>,left:NodeId,right:NodeId,
    changes:&NodeDebtChanges1233,next:&StateIndex1282,key_spec:&KeySpec,
    ctx:&SemanticContext,reg:&SemanticRegistry,work:&mut OccurrenceWork1105)->Result<Desired,RelQueryError>{
    let _phase=cfmd_allocator::AllocationPhase::start("query1230_rank_suffix");
    let left_state=next.get(&left).map(Arc::as_ref).ok_or_else(invalid)?;
    let right_state=next.get(&right).map(Arc::as_ref).ok_or_else(invalid)?;
    let mut keys=BTreeSet::new();
    for node in [left,right]{let changed=changes.get(&node).ok_or_else(invalid)?;work.charge(changed.len())?;keys.extend(changed.iter().cloned());}
    let mut wanted=Desired::new();
    for key in keys{
        work.charge(1)?;
        if let Some(old)=state.left.get(&key){work.charge(old.len())?;for (_,e) in old.iter(){wanted.insert(e.identity.clone(),None,work)?;}}
        let mass=debt_mass1221(Some(left_state),&key,work)?.cloned().unwrap_or_default();
        let mut rank=debt_mass1221(Some(right_state),&key,work)?.cloned().unwrap_or_default();
        let mut survivors=mass;
        if !survivors.checked_sub_assign(&rank){continue}
        let count=survivors.to_u64().and_then(|n|usize::try_from(n).ok()).ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
        work.charge(count)?;
        for _ in 0..count{
            let entry=rank_entry1231(left,ops,next,&key,rank.clone(),work)?;
            if key_spec.key(&entry.row,ctx,reg,work)?!=key{return Err(invalid())}
            if wanted.insert(entry.identity.clone(),Some(entry),work)?.flatten().is_some(){return Err(invalid())}
            rank.add_assign(&ExactNatural::one());
        }
    }
    work.with_message1244(rank_layout1240::<OccurrenceChange1105>(wanted.0.len())?,|work|{
        let mut delta=Vec::with_capacity(wanted.0.len());
        for (id,after) in wanted.iter(){let before=state.output.ids.get(id).cloned();if before!=*after{delta.push(OccurrenceChange1105{before,after:after.clone()});}}
        release_private1247(state.left.apply(&delta,key_spec,ctx,reg,work)?,work);Ok(())
    })?;
    Ok(wanted)
}
