// A key-local lexicographic cut has no global rank alphabet. Slices retain
// source labels; the class map uses semantic keys and guards consume trits.
impl StructuralBuild1136 {
    fn local_rank1208(&mut self,cut:&StructuralDifference1136,prior:&[Arc<PayloadRole1130>])->Result<Arc<RankCutSupport1207>,kernel_query::RelQueryError>{
        if let Some(state)=self.local_rank_cuts1208.get(&cut.end){return Ok(Arc::clone(state));}
        let state=RankCutSupport1207::build(cut,prior)?;
        self.local_rank_cuts1208.insert(cut.end,Arc::clone(&state));Ok(state)
    }
}
impl RankCutSupport1207 {
    fn local_bound1208(record:Option<&RankCandidate1207>,axis:usize)->Option<&PayloadOrder1189>{
        record.and_then(|r|r.cut.as_ref()).filter(|c|c.survives).and_then(|c|c.cutoff.as_ref()).map(|labels|&labels[axis])
    }
    fn local_visible1208(record:Option<&RankCandidate1207>)->bool{record.and_then(|r|r.cut.as_ref()).is_some_and(|c|c.survives)}
    fn local_map_class1208(key:&[i64])->ProductClass1128{
        DifferencePlan1206::key([1,0,0].into_iter().chain(key.iter().copied()),key.len()+3)
    }
    fn local_slice_class1208(&self,spec:&StructuralRole1134,cut:&StructuralDifference1136,source:usize,label:&PayloadOrder1189,row:&PayloadOccurrence1130,atoms:&ProductAtoms1142)->Result<Option<ProductClass1128>,kernel_query::RelQueryError>{
        let axis=cut.live_left.binary_search(&source).map_err(|_|invalid_key_product1127())?;
        let local=source-cut.left_start;let plan=&self.plan.sides[0];
        if plan.bindings[local].len()!=cut.left_output.len()||spec.width!=row.class.len()+1{return Err(invalid_key_product1127());}
        let group=plan.group(local,&row.class);
        let bound=group.as_ref().and_then(|k|Self::local_bound1208(self.candidates.get(k),axis));
        let trit=if row.class[0]==0{0}else{bound.map_or(1,|b|match label.cmp(b){std::cmp::Ordering::Less=>-1,std::cmp::Ordering::Equal=>0,std::cmp::Ordering::Greater=>1})};
        let class=DifferencePlan1206::key(row.class.iter().copied().chain([trit]),spec.width);
        if structural_keep1134(spec,&class,atoms)?{Ok(Some(class))}else{Ok(None)}
    }
    fn local_role1208(self:&Arc<Self>,spec:&StructuralRole1134,cut:&StructuralDifference1136,prior:&[Arc<PayloadRole1130>],atoms:&ProductAtoms1142)->Result<PayloadRole1130,kernel_query::RelQueryError>{
        let mut out=PayloadRoleBuilder1190::default();
        match &spec.kind{
            StructuralRoleKind1134::RankSlice{source,..}=>{
                for (label,row) in &prior[*source].rows.0{
                    if let Some(class)=self.local_slice_class1208(spec,cut,*source,label,row,atoms)?{out.push_labelled1206(label.clone(),row.branch,row.handle,class);}
                    #[cfg(test)] record_rank_support1207(|w|w.local_slice_rows1208+=1);
                }
            }
            StructuralRoleKind1134::RankClass{..}=>{
                for (key,record) in &self.candidates{
                    if !Self::local_visible1208(Some(record)){continue;}
                    let class=Self::local_map_class1208(key);
                    if structural_keep1134(spec,&class,atoms)?{out.push_shared(0,None,class);}
                    #[cfg(test)] record_rank_support1207(|w|{w.local_map_changes1208+=1;w.rendered_classes+=1;});
                }
                if spec.optional{out.push_shared(0,None,DifferencePlan1206::key(std::iter::repeat_n(0,spec.width),spec.width));}
            }
            StructuralRoleKind1134::RankGuard{axis,..}=>{
                let mut emit=|words:[i64;5]|out.push_shared(0,None,DifferencePlan1206::key(words.into_iter(),5));
                emit([1,0,0,0,0]);emit([1,0,1,0,1]);
                if *axis!=0{for trit in [-1,0,1]{emit([1,0,trit,1,1]);}}
                if spec.optional{emit([0,0,0,0,0]);}
            }
            _=>return Err(invalid_key_product1127()),
        }
        let mut role=out.finish(false);
        if prior.len()==cut.end{role.rank_cut1207=Some(Arc::clone(self));}
        Ok(role)
    }
    fn local_patch1208(self:&Arc<Self>,spec:&StructuralRole1134,cut:&StructuralDifference1136,prior:&[Arc<PayloadRole1130>],old_prior:&[Arc<PayloadRole1130>],old:&Arc<PayloadRole1130>,before:&RankCutSupport1207,atoms:&ProductAtoms1142)->Result<Arc<PayloadRole1130>,kernel_query::RelQueryError>{
        let _phase=cfmd_allocator::AllocationPhase::start("rank_local1208_patch");
        let owner=prior.len()==cut.end;
        match &spec.kind{
            StructuralRoleKind1134::RankGuard{..}=>return Ok(Arc::clone(old)),
            StructuralRoleKind1134::RankSlice{source,..}=>{
                let source=*source;let axis=cut.live_left.binary_search(&source).map_err(|_|invalid_key_product1127())?;
                let local=source-cut.left_start;
                let input=&prior[source];let mut candidates=Vec::new_in(cfmd_allocator::MetadataAllocation);
                old_prior[source].rows.0.visit_exact_changes(&input.rows.0,|label,_,_|candidates.push(label.clone()));
                before.candidates.visit_exact_changes(&self.candidates,|key,b,a|{
                    let b=Self::local_bound1208(b,axis);let a=Self::local_bound1208(a,axis);
                    if b==a{return;}
                    let (lo,hi)=match (b,a){(Some(b),Some(a))=>(Some(b.min(a)),b.max(a)),(Some(b),None)|(None,Some(b))=>(None,b),(None,None)=>unreachable!()};
                    if let Some(table)=self.sides[0].groups[local].get(key){
                        for (class,_) in table{
                            #[cfg(test)] record_rank_support1207(|w|w.local_postings1208+=1);
                            let postings=&input.classes[class];
                            let start=lo.map_or(0,|l|postings.before(l));
                            let end=postings.before(hi)+usize::from(postings.rank(hi).is_some());
                            if end>start{for label in postings.iter_from1190(start).take(end-start){
                                candidates.push(label.clone());
                                #[cfg(test)] record_rank_support1207(|w|w.local_interval_labels1208+=1);
                            }}
                        }
                    }
                });
                candidates.sort_unstable();candidates.dedup();let mut result=None;
                for label in candidates{
                    let wanted=if let Some(row)=input.rows.0.get(&label){self.local_slice_class1208(spec,cut,source,&label,row,atoms)?.map(|class|PayloadOccurrence1130{branch:row.branch,handle:row.handle,class})}else{None};
                    #[cfg(test)] record_rank_support1207(|w|w.local_slice_rows1208+=1);
                    if old.rows.0.get(&label)==wanted.as_ref(){continue;}
                    let role=result.get_or_insert_with(||old.as_ref().clone());
                    if let Some(row)=role.rows.0.remove(&label){payload_remove_posting1189(&mut role.classes,&row.class,&label);payload_remove_posting1189(&mut role.keys,&row.class[0],&label);}
                    if let Some(mut row)=wanted{
                        if let Some((class,_))=role.classes.get_key_value(&row.class){row.class=Arc::clone(class);}
                        payload_add_posting1189(&mut role.classes,Arc::clone(&row.class),label.clone());payload_add_posting1189(&mut role.keys,row.class[0],label.clone());role.rows.0.insert(label,row);
                    }
                }
                if owner{result.get_or_insert_with(||old.as_ref().clone()).rank_cut1207=Some(Arc::clone(self));}
                return Ok(result.map_or_else(||Arc::clone(old),Arc::new));
            }
            StructuralRoleKind1134::RankClass{..}=>{
                let mut changes=Vec::new_in(cfmd_allocator::MetadataAllocation);
                before.candidates.visit_exact_changes(&self.candidates,|key,b,a|{
                    let b=Self::local_visible1208(b);let a=Self::local_visible1208(a);
                    if b!=a{changes.push((Arc::clone(key),a));}
                });
                let mut result=None;
                for (key,add) in changes{
                    let class=Self::local_map_class1208(&key);
                    if !structural_keep1134(spec,&class,atoms)?{continue;}
                    #[cfg(test)] record_rank_support1207(|w|{w.local_map_changes1208+=1;w.rendered_classes+=1;});
                    let role=result.get_or_insert_with(||old.as_ref().clone());
                    if add{
                        if role.classes.contains_key(&class){return Err(invalid_key_product1127());}
                        let (mut lo,mut hi)=(0,role.rows.len());
                        while lo<hi{let mid=lo+(hi-lo)/2;let row=&role.rows[mid];if row.class[0]==1&&row.class<class{lo=mid+1;}else{hi=mid;}}
                        role.insert_at1189(lo,0,None,class);
                    }else{
                        let postings=role.classes.get(&class).filter(|p|p.len()==1).ok_or_else(invalid_key_product1127)?;
                        let pos=role.rows.rank(postings.at(0).ok_or_else(invalid_key_product1127)?);role.remove_at1189(pos).ok_or_else(invalid_key_product1127)?;
                    }
                }
                if owner{result.get_or_insert_with(||old.as_ref().clone()).rank_cut1207=Some(Arc::clone(self));}
                Ok(result.map_or_else(||Arc::clone(old),Arc::new))
            }
            _=>Err(invalid_key_product1127()),
        }
    }
}

#[cfg(test)]
fn local_specs1208(cut:&Arc<StructuralDifference1136>)->Vec<StructuralRole1134>{
    let spec=|kind,width|StructuralRole1134{kind,width,optional:true,predicates:vec![],atom_predicates:vec![],order_predicates:vec![]};
    let mut specs=cut.live_left.iter().map(|&source|spec(StructuralRoleKind1134::RankSlice{cut:Arc::clone(cut),source,leaf:Some(source)},5)).collect::<Vec<_>>();
    specs.push(spec(StructuralRoleKind1134::RankClass{cut:Arc::clone(cut)},4));
    for axis in 0..cut.live_left.len(){specs.push(spec(StructuralRoleKind1134::RankGuard{cut:Arc::clone(cut),axis},5));}specs
}
#[cfg(test)]
fn local_cut1208(n:usize)->Arc<StructuralDifference1136>{
    Arc::new(StructuralDifference1136{left_start:0,right_start:n,end:n+1,live_left:(0..n).collect(),left_gate:(0,0),right_gate:(n,0),left_output:vec![(0,1)],right_output:vec![(n,1)],left_edges:(1..n).flat_map(|i|[((i-1,0),(i,0)),((i-1,1),(i,1))]).collect(),right_edges:vec![],shared_support1179:None})
}
#[cfg(test)]
fn local_build1208(cut:&StructuralDifference1136,specs:&[StructuralRole1134],source:&[Arc<PayloadRole1130>])->Vec<Arc<PayloadRole1130>>{
    let mut all=source.to_vec();let mut build=StructuralBuild1136::default();let atoms=ProductAtoms1142::default();
    for spec in specs{all.push(Arc::new(structural_control_role1134(spec,&all,&mut build,&atoms).unwrap()));}
    assert!(all[cut.end].rank_cut1207.is_some());all
}
#[cfg(test)]
fn local_patch_roles1208(cut:&StructuralDifference1136,specs:&[StructuralRole1134],source:&[Arc<PayloadRole1130>],before:&[Arc<PayloadRole1130>])->Vec<Arc<PayloadRole1130>>{
    let old=before[cut.end].rank_cut1207.as_ref().unwrap();let next=old.patch(cut,source,before).unwrap();let mut all=source.to_vec();let atoms=ProductAtoms1142::default();
    for (i,spec) in specs.iter().enumerate(){all.push(next.local_patch1208(spec,cut,&all,before,&before[cut.end+i],old,&atoms).unwrap());}all
}
#[cfg(test)]
fn local_oracle1208(cut:&StructuralDifference1136,all:&[Arc<PayloadRole1130>]){
    let n=cut.live_left.len();let source=&all[..n];let map=&all[cut.end+n];let guards=&all[cut.end+n+1..];
    let mut debt=BTreeMap::<i64,usize>::new();for row in &all[n].rows{if row.class[0]==1{*debt.entry(row.class[1]).or_default()+=1;}}
    fn walk(source:&[Arc<PayloadRole1130>],p:&mut Vec<usize>,visit:&mut impl FnMut(&[usize])){if p.len()==source.len(){visit(p);return;}for i in 0..source[p.len()].rows.len(){p.push(i);walk(source,p,visit);p.pop();}}
    walk(source,&mut Vec::new(),&mut |p|{
        let rows=p.iter().enumerate().map(|(i,&r)|&source[i].rows[r]).collect::<Vec<_>>();
        let key=rows[0].class[1];let active=rows[0].class[0]==1;
        if !rows.iter().all(|r|r.class[0]==rows[0].class[0]&&r.class[1]==key){return;}
        let expected=if active{let count=debt.entry(key).or_default();let keep=*count==0;*count=count.saturating_sub(1);keep}else{true};
        let map_count=map.rows.iter().filter(|r|r.class[0]==i64::from(active)&&r.class[3]==key).count();
        let mut states=vec![(0i64,map_count)];
        for (i,g) in guards.iter().enumerate(){let trit=*all[cut.end+i].rows[p[i]].class.last().unwrap();let mut next=Vec::new();for (s,c) in states{for row in &g.rows{if row.class[0]==i64::from(active)&&row.class[2]==trit&&row.class[3]==s{next.push((row.class[4],c));}}}states=next;}
        assert_eq!(states.iter().map(|(_,c)|c).sum::<usize>(),usize::from(expected),"key={key} positions={p:?}");
    });
}
#[cfg(test)]
#[test]
fn cont1208_rank_local_finite(){
    let mut checks=0;
    for n in [2,3]{let cut=local_cut1208(n);assert!(cut.local_rank1208());let specs=local_specs1208(&cut);
        let make=|axis:usize,seed:usize|rank_role1207((0..7).filter(|i|(seed.wrapping_mul(13+axis*4)+i*7+axis)&7<5).map(|i|[1,((i+seed+axis)%3) as i64,((i+seed)%2) as i64,i as i64]));
        for seed in 0..48usize{let mut source=(0..=n).map(|axis|make(axis,seed)).collect::<Vec<_>>();let mut all=local_build1208(&cut,&specs,&source);local_oracle1208(&cut,&all);checks+=1;
            for round in 1..5{source=(0..=n).map(|axis|make(axis,seed+round*3)).collect();let next=local_patch_roles1208(&cut,&specs,&source,&all);let rebuilt=local_build1208(&cut,&specs,&source);assert_eq!(&next[cut.end..],&rebuilt[cut.end..]);local_oracle1208(&cut,&next);local_oracle1208(&cut,&all);all=next;checks+=1;}
        }
    }println!("CONT1208_RANK_LOCAL_FINITE checks={checks} PASS");
}
#[cfg(test)]
#[test]
fn cont1208_rank_local_sparse_n4096(){
    let n=4096usize;let cut=local_cut1208(2);let specs=local_specs1208(&cut);
    let mut source=vec![rank_role1207((0..n).map(|i|[1,i as i64,0,0])),rank_role1207((0..n).flat_map(|i|[[1,i as i64,0,0],[1,i as i64,1,0]])),rank_role1207((0..n).map(|i|[1,i as i64,0,0]))];
    let old=local_build1208(&cut,&specs,&source);let old_guard=Arc::clone(&old[cut.end+3]);
    take_rank_support_work1207();let b=cfmd_allocator::KernelAllocationCensus::snapshot();
    Arc::make_mut(&mut source[2]).remove_at1189(0).unwrap();
    let next=local_patch_roles1208(&cut,&specs,&source,&old);let a=cfmd_allocator::KernelAllocationCensus::snapshot();let w=take_rank_support_work1207();
    assert_eq!(w.builds,0);assert_eq!(w.recounts,1);assert_eq!(w.local_map_changes1208,0);assert!(w.local_slice_rows1208<=3,"{w:?}");assert!(Arc::ptr_eq(&old_guard,&next[cut.end+3]));
    assert_eq!(&next[cut.end..],&local_build1208(&cut,&specs,&source)[cut.end..]);
    println!("CONT1208_RANK_LOCAL_N4096 work={w:?} persistent_requested={} metadata_requested={} native_requested={} PASS",a.persistent.requested_bytes-b.persistent.requested_bytes,a.metadata.requested_bytes-b.metadata.requested_bytes,a.native.requested_bytes-b.native.requested_bytes);
    let old=next;Arc::make_mut(&mut source[0]).insert_at1189(0,0,PayloadHandle1130{slot:n,generation:12},DifferencePlan1206::key([1,0,5,0].into_iter(),4));take_rank_support_work1207();let next=local_patch_roles1208(&cut,&specs,&source,&old);let w=take_rank_support_work1207();assert_eq!(w.recounts,1);assert!(w.local_slice_rows1208<=2,"{w:?}");assert_eq!(&next[cut.end..],&local_build1208(&cut,&specs,&source)[cut.end..]);println!("CONT1208_RANK_LOCAL_N4096 front_insert={w:?} PASS");
}
