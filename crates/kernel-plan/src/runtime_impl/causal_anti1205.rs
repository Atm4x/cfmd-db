// Exact distinct-class support, independent of physical occurrence masses
// and order labels. Suppressed left keys retain their source-class counts.
#[derive(Debug,Clone)]
struct AntiSupport1205 {
    cut:Arc<ReductionCut1171>,
    access:ReductionAccess1205,
    left:PersistentOrdMap<i64,usize>,
    right:PersistentOrdMap<i64,kernel_exact::ExactNatural>,
}
#[cfg(test)]
#[derive(Debug,Clone,Copy,Default)]
pub(crate) struct AntiWork1205 {
    pub(crate) builds:usize,
    pub(crate) full_classes:usize,
    pub(crate) patches:usize,
    pub(crate) class_callbacks:usize,
    pub(crate) left_events:usize,
    pub(crate) right_events:usize,
    pub(crate) terms:usize,
    pub(crate) touched_keys:usize,
    pub(crate) output_changes:usize,
}
#[cfg(test)]
thread_local!{static ANTI_WORK1205:std::cell::Cell<AntiWork1205>=const{std::cell::Cell::new(AntiWork1205{builds:0,full_classes:0,patches:0,class_callbacks:0,left_events:0,right_events:0,terms:0,touched_keys:0,output_changes:0})};}
#[cfg(test)]
fn record_anti1205(f:impl FnOnce(&mut AntiWork1205)){ANTI_WORK1205.with(|c|{let mut w=c.get();f(&mut w);c.set(w);});}
#[cfg(test)]
pub(crate) fn take_anti_work1205()->AntiWork1205{ANTI_WORK1205.with(|c|c.replace(Default::default()))}

impl AntiSupport1205 {
    fn compile(spec:&StructuralRole1134,end:usize)->Result<((usize,usize),ReductionCut1171),kernel_query::RelQueryError>{
        let StructuralRoleKind1134::Anti{left_key,right_key,right_gate,probe_start,probe_edges}=&spec.kind else{return Err(invalid_key_product1127());};
        let n=end.checked_sub(*probe_start).filter(|&n|n>0).ok_or_else(invalid_key_product1127)?;
        Ok((*left_key,ReductionCut1171{start:*probe_start,end,gate:*right_gate,edges:probe_edges.clone(),hidden:vec![false;n],keys:vec![*right_key],raw:Vec::new(),result:ReductionResult1174::Count}))
    }
    fn class(key:i64)->ProductClass1128{
        let mut class=Vec::with_capacity_in(3,cfmd_allocator::NativeAllocation);class.extend([1,key,0]);Arc::new(class)
    }
    fn right_weight(cut:&ReductionCut1171,prior:&[Arc<PayloadRole1130>],weight:ReductionWeight1171<'_>)->Result<(i64,kernel_exact::ExactNatural),kernel_query::RelQueryError>{
        let (r,c)=cut.keys[0];let key=*weight.witness_row1194(prior,cut.start,r)?.class.get(c).ok_or_else(invalid_key_product1127)?;
        let ReductionAnnotation1174::Measured{count,sum:None,nonfinite:false}=weight.annotation else{return Err(invalid_key_product1127());};
        if count.is_zero(){return Err(invalid_key_product1127());}Ok((key,count))
    }
    fn build(spec:&StructuralRole1134,prior:&[Arc<PayloadRole1130>],atoms:&ProductAtoms1142)->Result<PayloadRole1130,kernel_query::RelQueryError>{
        let _phase=cfmd_allocator::AllocationPhase::start("anti1205_build");
        let (left_key,cut)=Self::compile(spec,prior.len())?;let cut=Arc::new(cut);
        let input=prior.get(left_key.0).ok_or_else(invalid_key_product1127)?;
        let mut keys=Vec::new_in(cfmd_allocator::MetadataAllocation);
        for class in input.classes.keys().filter(|k|k[0]==1){keys.push(*class.get(left_key.1).ok_or_else(invalid_key_product1127)?);}
        keys.sort_unstable();
        let left=PersistentOrdMap::from_sorted_unique_stream1079(keys.chunk_by(|a,b|a==b).map(|g|(g[0],g.len())),keys.chunk_by(|a,b|a==b).count()).ok_or_else(invalid_key_product1127)?;
        let (access,_)=ReductionAccess1205::build(&cut,prior,false,false)?;
        let roles=&prior[cut.start..cut.end];
        let mut right=Vec::new_in(cfmd_allocator::MetadataAllocation);
        for w in reduce_weights_scoped1204(&cut,roles.len(),|i|roles[i].classes.iter(),Some(access.limit()?),true,|_,_,_|1)?{right.push(Self::right_weight(&cut,prior,w)?);}
        right.sort_unstable_by_key(|(key,_)|*key);
        let right=PersistentOrdMap::from_sorted_unique_in1059(right).ok_or_else(invalid_key_product1127)?;
        #[cfg(test)] record_anti1205(|w|{w.builds+=1;w.full_classes+=input.classes.len()+roles.iter().map(|r|r.classes.len()).sum::<usize>();});
        let mut builder=PayloadRoleBuilder1190::default();
        for &key in left.keys(){if !right.contains_key(&key){let class=Self::class(key);if structural_keep1134(spec,&class,atoms)?{builder.push_shared(0,None,class);}}}
        if spec.optional{let mut class=Vec::with_capacity_in(3,cfmd_allocator::NativeAllocation);class.extend([0;3]);builder.push(None,class);}
        let mut role=builder.finish(false);role.anti1205=Some(Arc::new(Self{cut,access,left,right}));Ok(role)
    }
    fn change_right(&mut self,key:i64,count:&kernel_exact::ExactNatural,add:bool)->Result<(),kernel_query::RelQueryError>{
        if let Some(current)=self.right.get_mut(&key){
            if add{current.add_assign(count);}else if !current.checked_sub_assign(count){return Err(invalid_key_product1127());}
            if current.is_zero(){self.right.remove(&key);}
        }else if add{self.right.insert(key,count.clone());}else{return Err(invalid_key_product1127());}
        Ok(())
    }
    fn patch(spec:&StructuralRole1134,prior:&[Arc<PayloadRole1130>],old_prior:&[Arc<PayloadRole1130>],old:&Arc<PayloadRole1130>,atoms:&ProductAtoms1142)->Result<Arc<PayloadRole1130>,kernel_query::RelQueryError>{
        let _phase=cfmd_allocator::AllocationPhase::start("anti1205_patch");
        let before=old.anti1205.as_ref().ok_or_else(invalid_key_product1127)?;
        let StructuralRoleKind1134::Anti{left_key,..}=&spec.kind else{return Err(invalid_key_product1127());};
        let cut=Arc::clone(&before.cut);if cut.end!=prior.len(){return Err(invalid_key_product1127());}
        let mut left_events=Vec::new_in(cfmd_allocator::MetadataAllocation);
        let mut right_events=Vec::new_in(cfmd_allocator::MetadataAllocation);
        let mut status=Ok(());let mut visible=before.access.visible;
        #[cfg(test)] record_anti1205(|w|w.patches+=1);
        old_prior[left_key.0].classes.visit_exact_changes(&prior[left_key.0].classes,|class,b,a|{
            #[cfg(test)] record_anti1205(|w|w.class_callbacks+=1);
            if b.is_some()==a.is_some()||class[0]!=1{return;}
            if let Some(&key)=class.get(left_key.1){left_events.push((key,i128::from(a.is_some())-i128::from(b.is_some())));}else{status=Err(invalid_key_product1127());}
        });
        for axis in 0..cut.end-cut.start{old_prior[cut.start+axis].classes.visit_exact_changes(&prior[cut.start+axis].classes,|class,b,a|{
            #[cfg(test)] record_anti1205(|w|w.class_callbacks+=1);
            if status.is_err()||b.is_some()==a.is_some(){return;}
            if ReductionSeparatorSupport1195::visible(&cut,axis,class){let next=if a.is_some(){visible.checked_add(1)}else{visible.checked_sub(1)};let Some(next)=next else{status=Err(invalid_key_product1127());return;};visible=next;}
            if before.access.plan.accepts(axis,class){right_events.push(((axis,Arc::clone(class)),a.is_some()));}
        });}status?;
        #[cfg(test)] record_anti1205(|w|{w.left_events+=left_events.len();w.right_events+=right_events.len();});
        if left_events.is_empty()&&right_events.is_empty()&&visible==before.access.visible{return Ok(Arc::clone(old));}
        let mut state=before.as_ref().clone();state.access.visible=visible;
        let old_limit=before.access.limit()?;let limit=state.access.limit()?;
        let mut touched=Vec::new_in(cfmd_allocator::MetadataAllocation);
        left_events.sort_unstable_by_key(|(key,_)|*key);
        for events in left_events.chunk_by(|a,b|a.0==b.0){let key=events[0].0;let delta=events.iter().map(|(_,d)|*d).sum::<i128>();if delta==0{continue;}
            let count=state.left.get(&key).copied().unwrap_or(0);let next=usize::try_from(count as i128+delta).map_err(|_|invalid_key_product1127())?;
            if next==0{state.left.remove(&key);}else{state.left.insert(key,next);}touched.push(key);
        }
        for (node,add) in &right_events{if !*add{state.access.change_index(node,false)?;}}
        for (node,add) in &right_events{if *add{state.access.change_index(node,true)?;}}
        let known=BTreeMap::new();
        // Old -> intersection -> new: every tuple belongs to precisely one
        // changed-axis term. Unit class masses suffice for existential support.
        for add in [false,true]{for (node,event_add) in &right_events{if *event_add!=add{continue;}
            let (access,endpoint,other,cap)=if add{(&state.access,prior,old_prior,limit)}else{(&before.access,old_prior,prior,old_limit)};
            let weights=access.weights1205(&cut,endpoint,node,&known,cap,|i,k,_|{
                if i==node.0{return 1;}
                if (add&&i>node.0)||(!add&&i<node.0){u64::from(other[cut.start+i].classes.contains_key(k))}else{1}
            })?;
            #[cfg(test)] record_anti1205(|w|w.terms+=1);
            for w in weights{let (key,count)=Self::right_weight(&cut,endpoint,w)?;state.change_right(key,&count,add)?;touched.push(key);}
        }}
        if state.right.len()>limit{return Err(invalid_key_product1127());}
        touched.sort_unstable();touched.dedup();
        #[cfg(test)] record_anti1205(|w|w.touched_keys+=touched.len());
        let mut role=old.as_ref().clone();
        for key in touched{
            let class=Self::class(key);let keep=structural_keep1134(spec,&class,atoms)?;
            let was=before.left.contains_key(&key)&&!before.right.contains_key(&key)&&keep;
            let now=state.left.contains_key(&key)&&!state.right.contains_key(&key)&&keep;
            if was==now{continue;}
            #[cfg(test)] record_anti1205(|w|w.output_changes+=1);
            if was{let posting=role.classes.get(&class).filter(|p|p.len()==1).ok_or_else(invalid_key_product1127)?;let rank=role.rows.rank(posting.at(0).ok_or_else(invalid_key_product1127)?);let row=role.remove_at1189(rank).ok_or_else(invalid_key_product1127)?;if row.class!=class||row.handle.is_some(){return Err(invalid_key_product1127());}}
            else{let rank=role.classes.rank_before(&class).checked_sub(usize::from(spec.optional)).ok_or_else(invalid_key_product1127)?;if role.classes.contains_key(&class){return Err(invalid_key_product1127());}role.insert_at1189(rank,0,None,class);}
        }
        role.anti1205=Some(Arc::new(state));Ok(Arc::new(role))
    }
}

#[cfg(test)]
fn anti_test_role1205(rows:impl IntoIterator<Item=[i64;4]>)->Arc<PayloadRole1130>{
    let mut b=PayloadRoleBuilder1190::default();for (i,row) in rows.into_iter().enumerate(){let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.extend(row);b.push_shared(0,PayloadHandle1130{slot:i,generation:1},Arc::new(class));}Arc::new(b.finish(false))
}
#[cfg(test)]
fn anti_test_spec1205(edges:Vec<((usize,usize),(usize,usize))>,optional:bool)->StructuralRole1134{
    StructuralRole1134{kind:StructuralRoleKind1134::Anti{left_key:(0,1),right_key:(1,1),right_gate:(1,0),probe_start:1,probe_edges:edges},width:3,optional,predicates:vec![],atom_predicates:vec![],order_predicates:vec![]}
}
#[cfg(test)]
fn anti_finite1205(spec:&StructuralRole1134,roles:&[Arc<PayloadRole1130>],out:&PayloadRole1130){
    let StructuralRoleKind1134::Anti{left_key,right_key,right_gate,probe_start,probe_edges}=&spec.kind else{panic!()};
    let mut right=BTreeMap::<i64,kernel_exact::ExactNatural>::new();
    fn walk<'a>(roles:&'a [Arc<PayloadRole1130>],start:usize,gate:(usize,usize),key:(usize,usize),edges:&[((usize,usize),(usize,usize))],selected:&mut Vec<&'a ProductClass1128>,right:&mut BTreeMap<i64,kernel_exact::ExactNatural>){
        let axis=start+selected.len();if axis==roles.len(){let word=selected[key.0-start][key.1];right.entry(word).or_default().add_u128(1);return;}
        for class in roles[axis].classes.keys(){if axis==gate.0&&class[gate.1]!=1{continue;}selected.push(class);
            if edges.iter().all(|&(a,b)|a.0>axis||b.0>axis||selected[a.0-start][a.1]==selected[b.0-start][b.1]){walk(roles,start,gate,key,edges,selected,right);}selected.pop();}
    }
    walk(roles,*probe_start,*right_gate,*right_key,probe_edges,&mut Vec::new(),&mut right);
    let mut left=BTreeMap::new();for class in roles[left_key.0].classes.keys().filter(|k|k[0]==1){*left.entry(class[left_key.1]).or_insert(0usize)+=1;}
    let state=out.anti1205.as_ref().unwrap();assert_eq!(state.left.iter().map(|(k,v)|(*k,*v)).collect::<BTreeMap<_,_>>(),left);assert_eq!(state.right.iter().map(|(k,v)|(*k,v.clone())).collect::<BTreeMap<_,_>>(),right);
    let expected=left.keys().copied().filter(|k|!right.contains_key(k)).map(|k|vec![1,k,0]).chain(spec.optional.then_some(vec![0;3])).collect::<Vec<_>>();assert_eq!(out.rows.iter().map(|r|{assert!(r.handle.is_none());r.class.to_vec()}).collect::<Vec<_>>(),expected);
    let old_support=StructuralProbe1135::new(roles,*probe_start,probe_edges,*right_gate,&[*right_key],None).unwrap().support().unwrap();assert_eq!(old_support,right.keys().copied().collect());
}
#[cfg(test)]
#[test]
fn cont1205_anti_finite_oracle(){
    let atoms=ProductAtoms1142::default();let mut checks=0;
    for optional in [false,true]{for edges in [vec![],vec![((1,2),(2,2)),((2,3),(3,3))],vec![((1,2),(2,2)),((2,3),(3,3)),((1,1),(3,1))],vec![((1,0),(2,0)),((2,0),(3,0)),((1,2),(2,3)),((2,3),(3,1))],vec![((1,1),(1,2)),((1,0),(2,0)),((1,2),(2,2)),((2,3),(3,3))]]{
        let spec=anti_test_spec1205(edges,optional);
        let make=|axis:usize,mask:usize|anti_test_role1205((0..4).filter(|&i|mask&(1<<i)!=0).map(|i|if i==3{[0,0,0,0]}else{[1,(i%2) as i64,((i+axis)%2) as i64,((i+axis/2)%2) as i64]}));
        for seed in 0..64usize{let mut current=(0..4).map(|axis|make(axis,(seed.wrapping_mul(13+axis*6)+axis*7)%16)).collect::<Vec<_>>();let old=Arc::new(AntiSupport1205::build(&spec,&current,&atoms).unwrap());anti_finite1205(&spec,&current,&old);checks+=1;let mut result=Arc::clone(&old);
            for round in 0..3{let next=(0..4).map(|axis|make(axis,(seed.wrapping_mul(9+axis*8)+round*5+axis*3)%16)).collect::<Vec<_>>();result=AntiSupport1205::patch(&spec,&next,&current,&result,&atoms).unwrap();anti_finite1205(&spec,&next,&result);assert_eq!(*result,AntiSupport1205::build(&spec,&next,&atoms).unwrap());current=next;checks+=1;}
        }
    }}println!("CONT1205_ANTI_FINITE checks={checks} PASS");
}
#[cfg(test)]
#[test]
fn cont1205_anti_sparse_n4096(){
    let n=4096usize;let atoms=ProductAtoms1142::default();let spec=anti_test_spec1205(vec![((1,2),(2,2)),((2,3),(3,3)),((1,1),(3,1))],true);
    let rows=|all:bool|anti_test_role1205((0..n).filter(|i|all||i%2==0).map(|i|[1,i as i64,i as i64,i as i64]));
    let before=vec![rows(true),rows(true),rows(true),rows(false)];let original=Arc::new(AntiSupport1205::build(&spec,&before,&atoms).unwrap());assert_eq!(original.rows.len(),n/2+1);
    let mut next=before.clone();let r=Arc::make_mut(&mut next[3]);let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.extend([1,7,7,7]);r.push(None,class);
    take_anti_work1205();take_reduction_work1194();let census=cfmd_allocator::KernelAllocationCensus::snapshot();let patched=AntiSupport1205::patch(&spec,&next,&before,&original,&atoms).unwrap();let after=cfmd_allocator::KernelAllocationCensus::snapshot();let work=take_anti_work1205();let reduction=take_reduction_work1194();assert_eq!(work.builds,0);assert_eq!(work.right_events,1);assert_eq!(work.terms,1);assert_eq!(work.output_changes,1);assert_eq!(reduction.component_conditioned_classes1201,3);assert_eq!(patched.rows.len(),n/2);assert_eq!(*patched,AntiSupport1205::build(&spec,&next,&atoms).unwrap());
    let a=original.anti1205.as_ref().unwrap();let b=patched.anti1205.as_ref().unwrap();assert!(a.left.shares_root_with(&b.left));let shared=(a.right.shared_structural_node_count_with(&b.right),a.right.structural_node_count());assert!(shared.0*10>shared.1*9);
    println!("CONT1205_ANTI_N4096 n={n} shared={shared:?} persistent_requested={} metadata_requested={} native_requested={} work={work:?} contraction={reduction:?} PASS",after.persistent.requested_bytes-census.persistent.requested_bytes,after.metadata.requested_bytes-census.metadata.requested_bytes,after.native.requested_bytes-census.native.requested_bytes);
    // Duplicate and reorder physical witnesses: no distinct-class event.
    let mut duplicate=next.clone();let r=Arc::make_mut(&mut duplicate[3]);let class=Arc::clone(&r.rows[r.rows.len()-1].class);r.insert_at1189(0,0,None,class);take_anti_work1205();let same=AntiSupport1205::patch(&spec,&duplicate,&next,&patched,&atoms).unwrap();assert!(Arc::ptr_eq(&same,&patched));assert_eq!(take_anti_work1205().terms,0);
    // Update suppressed left membership without publishing a row. Removing
    // the right support afterwards must not resurrect the deleted left key.
    let mut suppressed=duplicate.clone();Arc::make_mut(&mut suppressed[0]).remove_at1189(7).unwrap();let no_output=AntiSupport1205::patch(&spec,&suppressed,&duplicate,&same,&atoms).unwrap();assert_eq!(*no_output,*same);assert!(!Arc::ptr_eq(&no_output,&same));
    let mut remove=suppressed.clone();let r=Arc::make_mut(&mut remove[3]);r.remove_at1189(r.rows.len()-1).unwrap();r.remove_at1189(0).unwrap();let gone=AntiSupport1205::patch(&spec,&remove,&suppressed,&no_output,&atoms).unwrap();assert_eq!(*gone,AntiSupport1205::build(&spec,&remove,&atoms).unwrap());assert!(!gone.classes.contains_key(&AntiSupport1205::class(7)));
    let restored=AntiSupport1205::patch(&spec,&before,&remove,&gone,&atoms).unwrap();assert_eq!(*restored,*original);
}
#[cfg(test)]
#[test]
fn cont1205_anti_unbounded_mass(){
    let atoms=ProductAtoms1142::default();let spec=anti_test_spec1205(Vec::new(),true);let mut roles=vec![anti_test_role1205([[1,7,0,0]])];
    let local=anti_test_role1205((0..8).map(|i|[1,7,i,0]));roles.extend(std::iter::repeat_n(local,45));
    let before=Arc::new(AntiSupport1205::build(&spec,&roles,&atoms).unwrap());let exact=kernel_exact::ExactNatural::from_shifted_u64(1,135);assert_eq!(before.anti1205.as_ref().unwrap().right.get(&7),Some(&exact));assert_eq!(before.rows.len(),1);
    let mut next=roles.clone();Arc::make_mut(&mut next[2]).remove_at1189(0).unwrap();let p=AntiSupport1205::patch(&spec,&next,&roles,&before,&atoms).unwrap();assert_eq!(p.anti1205.as_ref().unwrap().right.get(&7),Some(&kernel_exact::ExactNatural::from_shifted_u64(7,132)));assert_eq!(*p,*before);
    let mut empty=next.clone();empty[2]=anti_test_role1205([]);let p=AntiSupport1205::patch(&spec,&empty,&next,&p,&atoms).unwrap();assert_eq!(p.rows.len(),2);assert!(p.anti1205.as_ref().unwrap().right.is_empty());
    let p=AntiSupport1205::patch(&spec,&roles,&empty,&p,&atoms).unwrap();assert_eq!(*p,*before);assert_eq!(p.anti1205.as_ref().unwrap().right.get(&7),Some(&exact));println!("CONT1205_ANTI_EXACT_MASS 2^135 PASS");
}
