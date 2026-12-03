#[derive(Debug,Clone,Default)]
struct RankFiberMap1209{
    groups:PersistentOrdMap<TreeKey1131,RankFiber1209>,
    sizes:PersistentOrdMap<usize,usize>,
}
impl RankFiberMap1209{
    fn change_size(&mut self,size:usize,add:bool)->Result<(),kernel_query::RelQueryError>{
        if add{if let Some(n)=self.sizes.get_mut(&size){*n=n.checked_add(1).ok_or_else(invalid_key_product1127)?;}else{self.sizes.insert(size,1);}}
        else{let n=self.sizes.get_mut(&size).ok_or_else(invalid_key_product1127)?;*n=n.checked_sub(1).ok_or_else(invalid_key_product1127)?;if *n==0{self.sizes.remove(&size);}}
        Ok(())
    }
}


#[derive(Debug,Clone,Default,PartialEq,Eq)]
struct RankFiber1209{
    visible:usize,
    boundaries:PersistentOrdMap<PayloadOrder1189,usize>,
}
impl RankFiber1209{
    fn size(&self)->usize{self.boundaries.len().checked_mul(2).and_then(|n|n.checked_add(1)).expect("sealed rank fiber size")}
    fn bin(&self,label:&PayloadOrder1189)->usize{2*self.boundaries.rank_before(label)+usize::from(self.boundaries.contains_key(label))}
    fn same_layout(b:Option<&Self>,a:Option<&Self>)->bool{
        match (b,a){
            (None,None)=>true,
            (Some(b),Some(a))=>{
                if b.boundaries.len()!=a.boundaries.len(){return false;}
                let mut same=true;b.boundaries.visit_exact_changes(&a.boundaries,|_,b,a|same&=b.is_some()==a.is_some());same
            }
            _=>false,
        }
    }
    fn change(&mut self,label:Option<&PayloadOrder1189>,add:bool)->Result<(),kernel_query::RelQueryError>{
        if add{
            self.visible=self.visible.checked_add(1).ok_or_else(invalid_key_product1127)?;
            if let Some(label)=label{
                if let Some(n)=self.boundaries.get_mut(label){*n=n.checked_add(1).ok_or_else(invalid_key_product1127)?;}else{self.boundaries.insert(label.clone(),1);}
            }
        }else{
            self.visible=self.visible.checked_sub(1).ok_or_else(invalid_key_product1127)?;
            if let Some(label)=label{
                let n=self.boundaries.get_mut(label).ok_or_else(invalid_key_product1127)?;
                *n=n.checked_sub(1).ok_or_else(invalid_key_product1127)?;if *n==0{self.boundaries.remove(label);}
            }
        }
        Ok(())
    }
}
impl RankCutSupport1207{
    fn fiber_visible1209(record:Option<&RankCandidate1207>)->Option<&RankStableCut1207>{record.and_then(|r|r.cut.as_ref()).filter(|r|r.survives)}
    fn build_fibers1209(&mut self,cut:&StructuralDifference1136)->Result<(),kernel_query::RelQueryError>{
        if !cut.fiber_rank1209(){return Ok(());}
        let plan=&self.plan.sides[0];
        for (axis,&source) in cut.live_left.iter().enumerate(){
            let local=source-cut.left_start;
            if plan.bindings[local].len()==cut.left_output.len(){self.fibers1209.push(None);continue;}
            let mut pairs=Vec::new_in(cfmd_allocator::MetadataAllocation);
            for (key,record) in &self.candidates{
                if let Some(c)=Self::fiber_visible1209(Some(record)){
                    pairs.push((plan.demand(local,key),c.cutoff.as_ref().map(|p|p[axis].clone())));
                }
            }
            pairs.sort_unstable();
            let mut fibers=Vec::new_in(cfmd_allocator::MetadataAllocation);
            for group in pairs.chunk_by(|a,b|a.0==b.0){
                let mut counts=Vec::new_in(cfmd_allocator::MetadataAllocation);
                for g in group.chunk_by(|a,b|a.1==b.1){if let Some(label)=&g[0].1{counts.push((label.clone(),g.len()));}}
                let boundaries=PersistentOrdMap::from_sorted_unique_in1059(counts).ok_or_else(invalid_key_product1127)?;
                fibers.push((Arc::clone(&group[0].0),RankFiber1209{visible:group.len(),boundaries}));
            }
            let groups=PersistentOrdMap::from_sorted_unique_in1059(fibers).ok_or_else(invalid_key_product1127)?;
            let mut sizes=Vec::new_in(cfmd_allocator::MetadataAllocation);sizes.extend(groups.values().map(RankFiber1209::size));sizes.sort_unstable();
            let sizes=PersistentOrdMap::from_sorted_unique_stream1079(sizes.chunk_by(|a,b|a==b).map(|g|(g[0],g.len())),sizes.chunk_by(|a,b|a==b).count()).ok_or_else(invalid_key_product1127)?;
            self.fibers1209.push(Some(RankFiberMap1209{groups,sizes}));
        }
        Ok(())
    }
    fn patch_fibers1209(&mut self,cut:&StructuralDifference1136,old:&Self)->Result<(),kernel_query::RelQueryError>{
        if !cut.fiber_rank1209(){return Ok(());}
        let plan=&self.plan.sides[0];
        for (axis,fibers) in self.fibers1209.iter_mut().enumerate(){
            let Some(fibers)=fibers else{continue;};let local=cut.live_left[axis]-cut.left_start;
            let mut changes=Vec::new_in(cfmd_allocator::MetadataAllocation);
            old.candidates.visit_exact_changes(&self.candidates,|key,b,a|{
                let b=Self::fiber_visible1209(b);let a=Self::fiber_visible1209(a);
                let label=|r:&RankStableCut1207|r.cutoff.as_ref().map(|p|p[axis].clone());
                let b=b.map(label);let a=a.map(label);
                if b!=a{changes.push((plan.demand(local,key),b,a));}
            });
            changes.sort_unstable_by(|a,b|a.0.cmp(&b.0));
            for g in changes.chunk_by(|a,b|a.0==b.0){
                let key=&g[0].0;let previous=fibers.groups.get(key).map(RankFiber1209::size);let mut fiber=fibers.groups.get(key).cloned().unwrap_or_default();
                for (_,b,_) in g{if let Some(b)=b{fiber.change(b.as_ref(),false)?;}}
                for (_,_,a) in g{if let Some(a)=a{fiber.change(a.as_ref(),true)?;}}
                let next=(fiber.visible!=0).then(||fiber.size());
                if previous!=next{if let Some(size)=previous{fibers.change_size(size,false)?;}if let Some(size)=next{fibers.change_size(size,true)?;}}
                if fiber.visible==0{if !fiber.boundaries.is_empty(){return Err(invalid_key_product1127());}fibers.groups.remove(key);}
                else if fibers.groups.get(key)!=Some(&fiber){fibers.groups.insert(Arc::clone(key),fiber);}
            }
        }
        Ok(())
    }
    fn fiber_slice_class1209(&self,spec:&StructuralRole1134,cut:&StructuralDifference1136,axis:usize,label:&PayloadOrder1189,row:&PayloadOccurrence1130,atoms:&ProductAtoms1142)->Result<Option<ProductClass1128>,kernel_query::RelQueryError>{
        if spec.width!=row.class.len()+2{return Err(invalid_key_product1127());}
        let local=cut.live_left[axis]-cut.left_start;
        let (size,bin)=if row.class[0]==0{(0,0)}else{self.plan.sides[0].group(local,&row.class).and_then(|k|self.fibers1209[axis].as_ref()?.groups.get(&k)).map_or((1,0),|f|(f.size(),f.bin(label)))};
        let size=i64::try_from(size).map_err(|_|invalid_key_product1127())?;let bin=i64::try_from(bin).map_err(|_|invalid_key_product1127())?;
        let class=DifferencePlan1206::key(row.class.iter().copied().chain([size,bin]),spec.width);
        if structural_keep1134(spec,&class,atoms)?{Ok(Some(class))}else{Ok(None)}
    }
    fn fiber_bin_classes1209(spec:&StructuralRole1134,size:usize,out:&mut Vec<ProductClass1128,cfmd_allocator::MetadataAllocation>,atoms:&ProductAtoms1142)->Result<(),kernel_query::RelQueryError>{
        let base=rank_cut_base1136(size)?;
        for bin in 0..size{
            let mut node=base+bin;
            while node!=0{
                let class=DifferencePlan1206::key([1,bin as i64,node as i64,size as i64].into_iter(),spec.width);
                if structural_keep1134(spec,&class,atoms)?{out.push(class);}
                #[cfg(test)] record_rank_support1207(|w|w.fiber_bin_rows1209+=1);
                node/=2;
            }
        }
        Ok(())
    }
    fn fiber_guard_classes1209(&self,spec:&StructuralRole1134,cut:&StructuralDifference1136,axis:usize,key:&TreeKey1131,out:&mut Vec<ProductClass1128,cfmd_allocator::MetadataAllocation>,atoms:&ProductAtoms1142)->Result<(),kernel_query::RelQueryError>{
        let Some(record)=Self::fiber_visible1209(self.candidates.get(key))else{return Ok(());};
        let group=self.plan.sides[0].demand(cut.live_left[axis]-cut.left_start,key);
        let fiber=self.fibers1209[axis].as_ref().and_then(|m|m.groups.get(&group)).ok_or_else(invalid_key_product1127)?;
        let size=fiber.size();let base=rank_cut_base1136(size)?;
        let mut emit=|words:[i64;5]|->Result<(),kernel_query::RelQueryError>{
            let class=DifferencePlan1206::key(words.into_iter().chain(key.iter().copied()),spec.width);
            if structural_keep1134(spec,&class,atoms)?{out.push(class);}
            #[cfg(test)] record_rank_support1207(|w|w.fiber_guard_rows1209+=1);
            Ok(())
        };
        if axis!=0{emit([1,0,1,1,1])?;}
        if let Some(labels)=&record.cutoff{
            let bound=fiber.bin(&labels[axis]);if bound%2!=1{return Err(invalid_key_product1127());}
            emit([1,0,(base+bound) as i64,0,0])?;
            let mut result=Ok(());rank_cut_cover1136(base,bound+1,size,|node|{if result.is_ok(){result=emit([1,0,node as i64,0,1]);}});result?;
        }else{emit([1,0,1,0,1])?;}
        Ok(())
    }
    fn fiber_role1209(self:&Arc<Self>,spec:&StructuralRole1134,cut:&StructuralDifference1136,prior:&[Arc<PayloadRole1130>],atoms:&ProductAtoms1142)->Result<PayloadRole1130,kernel_query::RelQueryError>{
        let axis=match &spec.kind{
            StructuralRoleKind1134::RankSlice{source,..}=>cut.live_left.binary_search(source).map_err(|_|invalid_key_product1127())?,
            StructuralRoleKind1134::RankBin{axis,..}|StructuralRoleKind1134::RankGuard{axis,..}=>*axis,
            StructuralRoleKind1134::RankClass{..}=>return self.local_role1208(spec,cut,prior,atoms),
            _=>return Err(invalid_key_product1127()),
        };
        if self.fibers1209[axis].is_none(){return self.local_role1208(spec,cut,prior,atoms);}
        let mut out=PayloadRoleBuilder1190::default();
        match &spec.kind{
            StructuralRoleKind1134::RankSlice{source,..}=>{
                for (label,row) in &prior[*source].rows.0{
                    if let Some(class)=self.fiber_slice_class1209(spec,cut,axis,label,row,atoms)?{out.push_labelled1206(label.clone(),row.branch,row.handle,class);}
                    #[cfg(test)] record_rank_support1207(|w|w.fiber_slice_rows1209+=1);
                }
            }
            _=>{
                let mut classes=Vec::new_in(cfmd_allocator::MetadataAllocation);
                match &spec.kind{
                    StructuralRoleKind1134::RankBin{..}=>for &size in self.fibers1209[axis].as_ref().unwrap().sizes.keys(){Self::fiber_bin_classes1209(spec,size,&mut classes,atoms)?;},
                    StructuralRoleKind1134::RankGuard{..}=>for key in self.candidates.keys(){self.fiber_guard_classes1209(spec,cut,axis,key,&mut classes,atoms)?;},
                    _=>return Err(invalid_key_product1127()),
                }
                classes.sort_unstable();if classes.windows(2).any(|p|p[0]==p[1]){return Err(invalid_key_product1127());}
                for class in classes{out.push_shared(0,None,class);}
                if spec.optional{out.push_shared(0,None,DifferencePlan1206::key(std::iter::repeat_n(0,spec.width),spec.width));}
            }
        }
        let mut role=out.finish(false);if prior.len()==cut.end{role.rank_cut1207=Some(Arc::clone(self));}Ok(role)
    }
    fn fiber_replace_controls1209(old:&Arc<PayloadRole1130>,mut before:Vec<ProductClass1128,cfmd_allocator::MetadataAllocation>,mut after:Vec<ProductClass1128,cfmd_allocator::MetadataAllocation>)->Result<Arc<PayloadRole1130>,kernel_query::RelQueryError>{
        before.sort_unstable();after.sort_unstable();before.dedup();after.dedup();
        let mut result=None;
        for class in &before{
            if after.binary_search(class).is_ok(){continue;}
            let role=result.get_or_insert_with(||old.as_ref().clone());
            let posting=role.classes.get(class).filter(|p|p.len()==1).ok_or_else(invalid_key_product1127)?;
            let rank=role.rows.rank(posting.at(0).ok_or_else(invalid_key_product1127)?);role.remove_at1189(rank).ok_or_else(invalid_key_product1127)?;
        }
        for class in after{
            if before.binary_search(&class).is_ok(){continue;}
            let role=result.get_or_insert_with(||old.as_ref().clone());
            if role.classes.contains_key(&class){return Err(invalid_key_product1127());}
            let (mut lo,mut hi)=(0,role.rows.len());while lo<hi{let mid=lo+(hi-lo)/2;let row=&role.rows[mid];if row.class[0]==1&&row.class<class{lo=mid+1;}else{hi=mid;}}
            role.insert_at1189(lo,0,None,class);
        }
        Ok(result.map_or_else(||Arc::clone(old),Arc::new))
    }
    fn fiber_patch1209(self:&Arc<Self>,spec:&StructuralRole1134,cut:&StructuralDifference1136,prior:&[Arc<PayloadRole1130>],old_prior:&[Arc<PayloadRole1130>],old:&Arc<PayloadRole1130>,before:&RankCutSupport1207,atoms:&ProductAtoms1142)->Result<Arc<PayloadRole1130>,kernel_query::RelQueryError>{
        let axis=match &spec.kind{
            StructuralRoleKind1134::RankSlice{source,..}=>cut.live_left.binary_search(source).map_err(|_|invalid_key_product1127())?,
            StructuralRoleKind1134::RankBin{axis,..}|StructuralRoleKind1134::RankGuard{axis,..}=>*axis,
            StructuralRoleKind1134::RankClass{..}=>return self.local_patch1208(spec,cut,prior,old_prior,old,before,atoms),
            _=>return Err(invalid_key_product1127()),
        };
        let Some(fibers)=self.fibers1209[axis].as_ref()else{return self.local_patch1208(spec,cut,prior,old_prior,old,before,atoms);};
        let old_fibers=before.fibers1209[axis].as_ref().ok_or_else(invalid_key_product1127)?;
        let local=cut.live_left[axis]-cut.left_start;
        let mut changed=Vec::new_in(cfmd_allocator::MetadataAllocation);
        old_fibers.groups.visit_exact_changes(&fibers.groups,|key,b,a|{if !RankFiber1209::same_layout(b,a){changed.push(Arc::clone(key));}});
        #[cfg(test)] record_rank_support1207(|w|w.fiber_groups1209+=changed.len());
        match &spec.kind{
            StructuralRoleKind1134::RankSlice{source,..}=>{
                let input=&prior[*source];let mut labels=Vec::new_in(cfmd_allocator::MetadataAllocation);
                old_prior[*source].rows.0.visit_exact_changes(&input.rows.0,|label,_,_|labels.push(label.clone()));
                for group in changed{
                    if let Some(table)=self.sides[0].groups[local].get(&group){for (class,_) in table{if class[0]==1{labels.extend(input.classes[class].iter().cloned());}}}
                }
                labels.sort_unstable();labels.dedup();let mut result=None;
                for label in labels{
                    let wanted=if let Some(row)=input.rows.0.get(&label){self.fiber_slice_class1209(spec,cut,axis,&label,row,atoms)?.map(|class|PayloadOccurrence1130{branch:row.branch,handle:row.handle,class})}else{None};
                    #[cfg(test)] record_rank_support1207(|w|w.fiber_slice_rows1209+=1);
                    if old.rows.0.get(&label)==wanted.as_ref(){continue;}
                    let role=result.get_or_insert_with(||old.as_ref().clone());
                    if let Some(row)=role.rows.0.remove(&label){payload_remove_posting1189(&mut role.classes,&row.class,&label);payload_remove_posting1189(&mut role.keys,&row.class[0],&label);}
                    if let Some(mut row)=wanted{
                        if let Some((class,_))=role.classes.get_key_value(&row.class){row.class=Arc::clone(class);}
                        payload_add_posting1189(&mut role.classes,Arc::clone(&row.class),label.clone());payload_add_posting1189(&mut role.keys,row.class[0],label.clone());role.rows.0.insert(label,row);
                    }
                }
                if prior.len()==cut.end{result.get_or_insert_with(||old.as_ref().clone()).rank_cut1207=Some(Arc::clone(self));}
                Ok(result.map_or_else(||Arc::clone(old),Arc::new))
            }
            StructuralRoleKind1134::RankBin{..}=>{
                let mut remove=Vec::new_in(cfmd_allocator::MetadataAllocation);let mut add=Vec::new_in(cfmd_allocator::MetadataAllocation);
                let mut sizes=Vec::new_in(cfmd_allocator::MetadataAllocation);
                old_fibers.sizes.visit_exact_changes(&fibers.sizes,|size,b,a|{if b.is_some()!=a.is_some(){sizes.push((*size,a.is_some()));}});
                for (size,insert) in sizes{Self::fiber_bin_classes1209(spec,size,if insert{&mut add}else{&mut remove},atoms)?;}
                Self::fiber_replace_controls1209(old,remove,add)
            }
            StructuralRoleKind1134::RankGuard{..}=>{
                let mut keys=Vec::new_in(cfmd_allocator::MetadataAllocation);
                before.candidates.visit_exact_changes(&self.candidates,|key,b,a|{
                    let sig=|r:Option<&RankCandidate1207>|Self::fiber_visible1209(r).map(|c|c.cutoff.as_ref().map(|v|v[axis].clone()));
                    if sig(b)!=sig(a){keys.push(Arc::clone(key));}
                });
                for group in changed{
                    if self.plan.sides[0].bindings[local].is_empty(){keys.extend(before.candidates.keys().cloned());keys.extend(self.candidates.keys().cloned());}
                    else{
                        if let Some(set)=before.sides[0].demands[local].get(&group){keys.extend(set.iter().cloned());}
                        if let Some(set)=self.sides[0].demands[local].get(&group){keys.extend(set.iter().cloned());}
                    }
                }
                keys.sort_unstable();keys.dedup();let mut remove=Vec::new_in(cfmd_allocator::MetadataAllocation);let mut add=Vec::new_in(cfmd_allocator::MetadataAllocation);
                for key in keys{before.fiber_guard_classes1209(spec,cut,axis,&key,&mut remove,atoms)?;self.fiber_guard_classes1209(spec,cut,axis,&key,&mut add,atoms)?;}
                Self::fiber_replace_controls1209(old,remove,add)
            }
            _=>Err(invalid_key_product1127()),
        }
    }
}

#[cfg(test)]
fn fiber_cut1209(mode:usize)->Arc<StructuralDifference1136>{
    let mut edges=vec![((0,0),(1,0))];
    if mode!=0{edges.push(((0,1),(1,1)));}
    if mode==2{edges.push(((0,2),(1,2)));}
    Arc::new(StructuralDifference1136{left_start:0,right_start:2,end:3,live_left:vec![0,1],left_gate:(0,0),right_gate:(2,0),left_output:vec![(0,1),(0,2)],right_output:vec![(2,1),(2,2)],left_edges:edges,right_edges:vec![],shared_support1179:None})
}
#[cfg(test)]
fn fiber_specs1209(cut:&Arc<StructuralDifference1136>)->Vec<StructuralRole1134>{
    let spec=|kind,width|StructuralRole1134{kind,width,optional:true,predicates:vec![],atom_predicates:vec![],order_predicates:vec![]};
    let mut specs=cut.live_left.iter().enumerate().map(|(axis,&source)|spec(StructuralRoleKind1134::RankSlice{cut:Arc::clone(cut),source,leaf:Some(source)},5+usize::from(!cut.rank_axis_local1209(axis)))).collect::<Vec<_>>();
    specs.push(spec(StructuralRoleKind1134::RankClass{cut:Arc::clone(cut)},3+cut.left_output.len()));
    for axis in 0..cut.live_left.len(){
        let local=cut.rank_axis_local1209(axis);
        if !local{specs.push(spec(StructuralRoleKind1134::RankBin{cut:Arc::clone(cut),axis},4));}
        specs.push(spec(StructuralRoleKind1134::RankGuard{cut:Arc::clone(cut),axis},5+if local{0}else{cut.left_output.len()}));
    }
    specs
}
#[cfg(test)]
fn fiber_patch_test1209(cut:&StructuralDifference1136,specs:&[StructuralRole1134],source:&[Arc<PayloadRole1130>],before:&[Arc<PayloadRole1130>])->Vec<Arc<PayloadRole1130>>{
    let old=before[cut.end].rank_cut1207.as_ref().unwrap();let next=old.patch(cut,source,before).unwrap();let mut all=source.to_vec();let atoms=ProductAtoms1142::default();
    for (i,spec) in specs.iter().enumerate(){all.push(next.fiber_patch1209(spec,cut,&all,before,&before[cut.end+i],old,&atoms).unwrap());}all
}
#[cfg(test)]
fn fiber_oracle1209(cut:&StructuralDifference1136,specs:&[StructuralRole1134],all:&[Arc<PayloadRole1130>]){
    let map=&all[cut.end+cut.live_left.len()];let mut debt=BTreeMap::<[i64;2],usize>::new();
    for row in &all[2].rows{if row.class[0]==1{*debt.entry([row.class[1],row.class[2]]).or_default()+=1;}}
    for (a,l) in all[0].rows.iter().enumerate(){for (b,r) in all[1].rows.iter().enumerate(){
        let read=|(i,j):(usize,usize)|if i==0{l.class[j]}else{r.class[j]};
        if !cut.left_edges.iter().all(|&(x,y)|read(x)==read(y)){continue;}
        let active=l.class[0];let key=[l.class[1],l.class[2]];
        let expected=if active==0{true}else{let d=debt.entry(key).or_default();let keep=*d==0;*d=d.saturating_sub(1);keep};
        let count=map.rows.iter().filter(|row|row.class[0]==active&&row.class[3..]==key).count();
        let mut states=vec![(0,count)];let pos=[a,b];let mut symbols=Vec::new();
        for (i,spec) in specs.iter().enumerate().skip(3){
            match &spec.kind{
                StructuralRoleKind1134::RankBin{axis,..}=>{
                    let slice=&all[cut.end+axis].rows[pos[*axis]].class;let size=slice[4];let bin=slice[5];
                    symbols=all[cut.end+i].rows.iter().filter(|r|r.class[0]==active&&r.class[1]==bin&&r.class[3]==size).map(|r|r.class[2]).collect();
                }
                StructuralRoleKind1134::RankGuard{axis,..}=>{
                    let local=cut.rank_axis_local1209(*axis);if local{symbols=vec![all[cut.end+axis].rows[pos[*axis]].class[4]];}
                    let mut next=Vec::new();for (state,mass) in states{for row in &all[cut.end+i].rows{
                        if row.class[0]==active&&row.class[1]==0&&symbols.contains(&row.class[2])&&row.class[3]==state&&(local||row.class[5..]==key){next.push((row.class[4],mass));}
                    }}states=next;
                }
                _=>unreachable!(),
            }
        }
        assert_eq!(states.iter().map(|(_,n)|n).sum::<usize>(),usize::from(expected),"key={key:?} pos={pos:?} active={active}");
    }}
}
#[cfg(test)]
#[test]
fn cont1209_rank_fiber_finite(){
    let mut checks=0;
    for mode in 0..3{let cut=fiber_cut1209(mode);assert!(cut.fiber_rank1209());assert_eq!(cut.local_rank1208(),mode==2);let specs=fiber_specs1209(&cut);
        let make=|axis:usize,seed:usize|rank_role1207((0..8).filter(|i|(seed.wrapping_mul(13+axis*4)+i*7+axis)&7<5).map(|i|[1,((i+seed+axis)%3) as i64,((i/2+seed)%3) as i64,i as i64]));
        for seed in 0..48usize{
            let mut source=(0..3).map(|axis|make(axis,seed)).collect::<Vec<_>>();let mut all=local_build1208(&cut,&specs,&source);fiber_oracle1209(&cut,&specs,&all);checks+=1;
            for round in 1..5{source=(0..3).map(|axis|make(axis,seed+round*3)).collect();let next=fiber_patch_test1209(&cut,&specs,&source,&all);let fresh=local_build1208(&cut,&specs,&source);assert_eq!(&next[cut.end..],&fresh[cut.end..]);fiber_oracle1209(&cut,&specs,&next);fiber_oracle1209(&cut,&specs,&all);all=next;checks+=1;}
        }
    }
    println!("CONT1209_RANK_FIBER_FINITE checks={checks} PASS");
}
#[cfg(test)]
#[test]
fn cont1209_rank_fiber_sparse_n4096(){
    let n=4096usize;let cut=fiber_cut1209(1);let specs=fiber_specs1209(&cut);
    let mut source=vec![rank_role1207((0..n).map(|i|[1,i as i64,i as i64,0])),rank_role1207((0..n).flat_map(|i|[[1,i as i64,0,0],[1,i as i64,1,0]])),rank_role1207((0..n).map(|i|[1,i as i64,i as i64,0]))];
    let old=local_build1208(&cut,&specs,&source);let old_fibers=old[cut.end].rank_cut1207.as_ref().unwrap().fibers1209[1].as_ref().unwrap();
    take_rank_support_work1207();let b=cfmd_allocator::KernelAllocationCensus::snapshot();Arc::make_mut(&mut source[2]).remove_at1189(0).unwrap();
    let next=fiber_patch_test1209(&cut,&specs,&source,&old);let a=cfmd_allocator::KernelAllocationCensus::snapshot();let w=take_rank_support_work1207();
    assert_eq!(w.builds,0);assert_eq!(w.recounts,1);assert_eq!(w.rendered_classes,0);assert_eq!(w.fiber_slice_rows1209,2);assert_eq!(w.fiber_groups1209,3);assert!(w.fiber_bin_rows1209<=10&&w.fiber_guard_rows1209<=8,"{w:?}");
    let new_fibers=next[cut.end].rank_cut1207.as_ref().unwrap().fibers1209[1].as_ref().unwrap();assert_eq!(old_fibers.groups.len(),n);assert_eq!(new_fibers.groups.len(),n);let mut changed=0;old_fibers.groups.visit_exact_changes(&new_fibers.groups,|_,_,_|changed+=1);assert_eq!(changed,1);
    assert_eq!(&next[cut.end..],&local_build1208(&cut,&specs,&source)[cut.end..]);println!("CONT1209_RANK_FIBER_N4096 work={w:?} persistent_requested={} metadata_requested={} native_requested={} PASS",a.persistent.requested_bytes-b.persistent.requested_bytes,a.metadata.requested_bytes-b.metadata.requested_bytes,a.native.requested_bytes-b.native.requested_bytes);
    let old=next;Arc::make_mut(&mut source[0]).insert_at1189(0,0,PayloadHandle1130{slot:n,generation:12},DifferencePlan1206::key([1,0,0,9].into_iter(),4));take_rank_support_work1207();let next=fiber_patch_test1209(&cut,&specs,&source,&old);let w=take_rank_support_work1207();assert_eq!(w.recounts,1);assert!(w.fiber_slice_rows1209<=2&&w.fiber_groups1209<=3,"{w:?}");assert_eq!(&next[cut.end..],&local_build1208(&cut,&specs,&source)[cut.end..]);println!("CONT1209_RANK_FIBER_N4096 front_insert={w:?} PASS");
}
