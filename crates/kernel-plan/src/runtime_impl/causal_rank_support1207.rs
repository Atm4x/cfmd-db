// A single candidate alphabet and persistent weighted local fibers. Cutoffs
// are source order labels, never persistent dense ranks.
#[derive(Debug)]
struct RankSidePlan1207 {
    graph: EqualityGraph1132,
    start: usize,
    gate: (usize,usize),
    bindings: Vec<Vec<(usize,usize)>>,
}
impl RankSidePlan1207 {
    fn compile(start:usize,end:usize,edges:&[((usize,usize),(usize,usize))],gate:(usize,usize),output:&[(usize,usize)])->Result<Self,kernel_query::RelQueryError>{
        let (graph,output,gate)=StructuralProbe1135::geometry1135(start,end,edges,gate,output)?;
        let variables=output.iter().map(|&(r,c)|graph.bindings[r].iter().find(|&&(_,col)|col==c).map(|&(v,_)|v).ok_or_else(invalid_key_product1127)).collect::<Result<Vec<_>,_>>()?;
        let bindings=graph.bindings.iter().map(|local|variables.iter().enumerate().filter_map(|(i,&v)|local.iter().find(|&&(var,_)|var==v).map(|&(_,c)|(i,c))).collect()).collect();
        Ok(Self{graph,start,gate,bindings})
    }
    fn group(&self,axis:usize,class:&[i64])->Option<TreeKey1131>{
        if axis==self.gate.0&&class[self.gate.1]!=1{return None;}
        let local=&self.graph.bindings[axis];
        if local.iter().enumerate().any(|(i,&(v,c))|local[..i].iter().any(|&(u,d)|v==u&&class[c]!=class[d])){return None;}
        Some(DifferencePlan1206::key(self.bindings[axis].iter().map(|&(_,c)|class[c]),self.bindings[axis].len()))
    }
    fn demand(&self,axis:usize,key:&TreeKey1131)->TreeKey1131{
        let columns=&self.bindings[axis];if columns.len()==key.len(){return Arc::clone(key);}
        DifferencePlan1206::key(columns.iter().map(|&(i,_)|key[i]),columns.len())
    }
}
#[derive(Debug)]
struct RankPlan1207 {
    sides:[RankSidePlan1207;2],
    candidate_source:usize,
    candidate_columns:Vec<usize>,
    sparse:bool,
}
impl RankPlan1207 {
    fn compile(cut:&StructuralDifference1136)->Result<Self,kernel_query::RelQueryError>{
        let sparse=cut.sparse_exceptions1137();let output=if sparse{&cut.right_output}else{&cut.left_output};
        let candidate_source=output.first().ok_or_else(invalid_key_product1127)?.0;
        if output.iter().any(|&(r,_)|r!=candidate_source){return Err(invalid_key_product1127());}
        let candidate_columns=output.iter().map(|&(_,c)|c).collect();
        Ok(Self{sides:[RankSidePlan1207::compile(cut.left_start,cut.right_start,&cut.left_edges,cut.left_gate,&cut.left_output)?,RankSidePlan1207::compile(cut.right_start,cut.end,&cut.right_edges,cut.right_gate,&cut.right_output)?],candidate_source,candidate_columns,sparse})
    }
    fn candidate(&self,class:&[i64])->TreeKey1131{DifferencePlan1206::key(self.candidate_columns.iter().map(|&c|class[c]),self.candidate_columns.len())}
}
#[derive(Debug,Clone,PartialEq,Eq)]
struct RankStableCut1207 {
    survives:bool,
    cutoff:Option<Arc<Vec<PayloadOrder1189,cfmd_allocator::PersistentAllocation>>>,
}
#[derive(Debug,Clone,PartialEq,Eq)]
struct RankCandidate1207 { origins:usize, cut:Option<RankStableCut1207> }
#[derive(Debug,Clone)]
struct RankSideSupport1207 {
    groups:Vec<DifferenceTable1206,cfmd_allocator::PersistentAllocation>,
    demands:Vec<DifferenceDemand1206,cfmd_allocator::PersistentAllocation>,
}
impl RankSideSupport1207 {
    fn build(plan:&RankSidePlan1207,prior:&[Arc<PayloadRole1130>],keys:&PersistentOrdMap<TreeKey1131,RankCandidate1207>,width:usize)->Result<Self,kernel_query::RelQueryError>{
        let mut groups=Vec::with_capacity_in(plan.bindings.len(),cfmd_allocator::PersistentAllocation);
        let mut demands=Vec::with_capacity_in(plan.bindings.len(),cfmd_allocator::PersistentAllocation);
        for axis in 0..plan.bindings.len(){
            let role=&prior[plan.start+axis];let mut entries=Vec::with_capacity_in(role.classes.len(),cfmd_allocator::MetadataAllocation);
            for (class,p) in &role.classes{if let Some(key)=plan.group(axis,class){entries.push((key,Arc::clone(class),p.len() as u64));}}
            entries.sort_unstable_by(|a,b|a.0.cmp(&b.0).then_with(||a.1.cmp(&b.1)));
            groups.push(PersistentOrdMap::from_sorted_unique_stream1079(entries.chunk_by(|a,b|a.0==b.0).map(|g|(Arc::clone(&g[0].0),TreeTable1131::support(g.iter().map(|(_,c,n)|(Arc::clone(c),*n)),g.len()))),entries.chunk_by(|a,b|a.0==b.0).count()).ok_or_else(invalid_key_product1127)?);
            let len=plan.bindings[axis].len();
            if len==0||len==width{demands.push(PersistentOrdMap::default());continue;}
            let mut pairs=Vec::with_capacity_in(keys.len(),cfmd_allocator::MetadataAllocation);pairs.extend(keys.keys().map(|k|(plan.demand(axis,k),Arc::clone(k))));pairs.sort_unstable();
            let mut entries=Vec::new_in(cfmd_allocator::MetadataAllocation);
            for g in pairs.chunk_by(|a,b|a.0==b.0){entries.push((Arc::clone(&g[0].0),JunctionSmallSet1197::from_sorted_by(g,|(_,k)|k)?));}
            demands.push(PersistentOrdMap::from_sorted_unique_in1059(entries).ok_or_else(invalid_key_product1127)?);
        }
        Ok(Self{groups,demands})
    }
    fn change_demand(&mut self,plan:&RankSidePlan1207,key:&TreeKey1131,add:bool)->Result<(),kernel_query::RelQueryError>{
        for (axis,index) in self.demands.iter_mut().enumerate(){let len=plan.bindings[axis].len();if len==0||len==key.len(){continue;}
            let group=plan.demand(axis,key);
            if add{if let Some(set)=index.get_mut(&group){set.insert(Arc::clone(key))?;}else{index.insert(group,JunctionSmallSet1197::One(Arc::clone(key)));}}
            else if !index.get_mut(&group).ok_or_else(invalid_key_product1127)?.remove(key)?{index.remove(&group);}
        }Ok(())
    }
    fn tables(&self,plan:&RankSidePlan1207,key:&TreeKey1131)->Option<Vec<&TreeTable1131>>{
        self.groups.iter().enumerate().map(|(axis,g)|g.get(&plan.demand(axis,key))).collect()
    }
    fn patch(&mut self,plan:&RankSidePlan1207,prior:&[Arc<PayloadRole1130>],old_prior:&[Arc<PayloadRole1130>],keys:&PersistentOrdMap<TreeKey1131,RankCandidate1207>,width:usize,order_sensitive:bool,dirty:&mut Vec<TreeKey1131,cfmd_allocator::MetadataAllocation>)->Result<(),kernel_query::RelQueryError>{
        for axis in 0..self.groups.len(){
            let mut events=Vec::new_in(cfmd_allocator::MetadataAllocation);
            old_prior[plan.start+axis].classes.visit_exact_changes(&prior[plan.start+axis].classes,|class,b,a|{
                let delta=a.map_or(0,|p|p.len() as i128)-b.map_or(0,|p|p.len() as i128);
                if (order_sensitive||delta!=0)&&b!=a{if let Some(group)=plan.group(axis,class){events.push((group,Arc::clone(class),delta));}}
            });
            #[cfg(test)] record_rank_support1207(|w|w.source_events+=events.len());
            events.sort_unstable_by(|a,b|a.0.cmp(&b.0));
            for changes in events.chunk_by(|a,b|a.0==b.0){
                let group=&changes[0].0;
                for (_,class,delta) in changes{if *delta==0{continue;}
                    let groups=&mut self.groups[axis];
                    if let Some(table)=groups.get_mut(group){table.change_support(class,*delta);if table.is_empty(){groups.remove(group);}}
                    else{if *delta<=0{return Err(invalid_key_product1127());}let mut table=TreeTable1131::empty_support();table.change_support(class,*delta);groups.insert(Arc::clone(group),table);}
                }
                let mut visit=|key:&TreeKey1131|{#[cfg(test)] record_rank_support1207(|w|w.demand_visits+=1);dirty.push(Arc::clone(key));};
                let len=plan.bindings[axis].len();
                if len==width{if let Some((key,_))=keys.get_key_value(group){visit(key);}}
                else if len==0{for key in keys.keys(){visit(key);}}
                else if let Some(set)=self.demands[axis].get(group){for key in set.iter(){visit(key);}}
            }
        }Ok(())
    }
}
#[derive(Debug,Clone)]
struct RankCutSupport1207 {
    plan:Arc<RankPlan1207>,
    sides:[RankSideSupport1207;2],
    candidates:PersistentOrdMap<TreeKey1131,RankCandidate1207>,
    fibers1209:Vec<Option<RankFiberMap1209>,cfmd_allocator::PersistentAllocation>,
}
#[cfg(test)]
#[derive(Debug,Clone,Copy,Default)]
pub(crate) struct RankSupportWork1207 {
    pub(crate) builds:usize,pub(crate) patches:usize,pub(crate) source_events:usize,pub(crate) demand_visits:usize,pub(crate) recounts:usize,pub(crate) conditioned_classes:usize,pub(crate) rendered_classes:usize,
    pub(crate) local_slice_rows1208:usize,pub(crate) local_interval_labels1208:usize,pub(crate) local_postings1208:usize,pub(crate) local_map_changes1208:usize,
    pub(crate) fiber_groups1209:usize,pub(crate) fiber_slice_rows1209:usize,pub(crate) fiber_bin_rows1209:usize,pub(crate) fiber_guard_rows1209:usize,
}
#[cfg(test)]
thread_local!{static RANK_SUPPORT_WORK1207:std::cell::Cell<RankSupportWork1207>=std::cell::Cell::new(RankSupportWork1207::default());}
#[cfg(test)]
fn record_rank_support1207(f:impl FnOnce(&mut RankSupportWork1207)){RANK_SUPPORT_WORK1207.with(|c|{let mut w=c.get();f(&mut w);c.set(w);});}
#[cfg(test)]
pub(crate) fn take_rank_support_work1207()->RankSupportWork1207{RANK_SUPPORT_WORK1207.with(|c|c.replace(Default::default()))}
impl RankCutSupport1207 {
    fn admitted(cut:&StructuralDifference1136)->bool{!cut.left_output.is_empty()&&cut.shared_support1179.is_none()&&!cut.bilateral_signatures1138()}
    fn build(cut:&StructuralDifference1136,prior:&[Arc<PayloadRole1130>])->Result<Arc<Self>,kernel_query::RelQueryError>{
        let _phase=cfmd_allocator::AllocationPhase::start("rank_support1207_build");
        let plan=Arc::new(RankPlan1207::compile(cut)?);
        let mut keys=Vec::new_in(cfmd_allocator::MetadataAllocation);keys.extend(prior[plan.candidate_source].classes.keys().filter(|k|k[0]==1).map(|k|plan.candidate(k)));keys.sort_unstable();
        let candidates=PersistentOrdMap::from_sorted_unique_stream1079(keys.chunk_by(|a,b|a==b).map(|g|(Arc::clone(&g[0]),RankCandidate1207{origins:g.len(),cut:None})),keys.chunk_by(|a,b|a==b).count()).ok_or_else(invalid_key_product1127)?;
        let sides=[RankSideSupport1207::build(&plan.sides[0],prior,&candidates,plan.candidate_columns.len())?,RankSideSupport1207::build(&plan.sides[1],prior,&candidates,plan.candidate_columns.len())?];
        let mut state=Self{plan,sides,candidates,fibers1209:Vec::new_in(cfmd_allocator::PersistentAllocation)};
        #[cfg(test)] record_rank_support1207(|w|w.builds+=1);
        for g in keys.chunk_by(|a,b|a==b){state.recount(cut,prior,&g[0])?;}
        state.build_fibers1209(cut)?;
        Ok(Arc::new(state))
    }
    fn recount(&mut self,cut:&StructuralDifference1136,prior:&[Arc<PayloadRole1130>],key:&TreeKey1131)->Result<(),kernel_query::RelQueryError>{
        #[cfg(test)] record_rank_support1207(|w|w.recounts+=1);
        let record=self.cut_for(cut,prior,key)?;
        let current=self.candidates.get(key).ok_or_else(invalid_key_product1127)?;
        if current.cut!=record{self.candidates.get_mut(key).ok_or_else(invalid_key_product1127)?.cut=record;}
        Ok(())
    }
    fn cut_for(&self,cut:&StructuralDifference1136,prior:&[Arc<PayloadRole1130>],key:&TreeKey1131)->Result<Option<RankStableCut1207>,kernel_query::RelQueryError>{
        let left=self.sides[0].tables(&self.plan.sides[0],key);
        let right=self.sides[1].tables(&self.plan.sides[1],key);
        #[cfg(test)] record_rank_support1207(|w|w.conditioned_classes+=left.as_ref().map_or(0,|v|v.iter().map(|t|t.len()).sum::<usize>())+right.as_ref().map_or(0,|v|v.iter().map(|t|t.len()).sum::<usize>()));
        let lg=&self.plan.sides[0].graph;let a=left.as_ref().map_or(0,|t|lg.count(t));
        let rg=&self.plan.sides[1].graph;let b=right.as_ref().map_or(0,|t|rg.count(t));
        let (a,b,exact)=rank_masses1229(a,b,false,
            ||exact_fiber_count1179(lg,left.as_deref().ok_or_else(invalid_key_product1127)?),
            ||exact_fiber_count1179(rg,right.as_deref().ok_or_else(invalid_key_product1127)?))?;
        if a.is_zero()||self.plan.sparse&&b.is_zero(){return Ok(None);}
        if b>=a{return Ok(self.plan.sparse.then_some(RankStableCut1207{survives:false,cutoff:None}));}
        let cutoff=if b.is_zero(){None}else{
            let all=select_rank_tables1207(lg,&prior[cut.left_start..cut.right_start],left.ok_or_else(invalid_key_product1127)?,b,exact)?;
            let mut labels=Vec::with_capacity_in(cut.live_left.len(),cfmd_allocator::PersistentAllocation);
            for &r in &cut.live_left{labels.push(prior[r].rows.key(all[r-cut.left_start]).ok_or_else(invalid_key_product1127)?.clone());}
            Some(Arc::new(labels))
        };
        Ok(Some(RankStableCut1207{survives:true,cutoff}))
    }
    fn patch(self:&Arc<Self>,cut:&StructuralDifference1136,prior:&[Arc<PayloadRole1130>],old_prior:&[Arc<PayloadRole1130>])->Result<Arc<Self>,kernel_query::RelQueryError>{
        let _phase=cfmd_allocator::AllocationPhase::start("rank_support1207_patch");
        #[cfg(test)] record_rank_support1207(|w|w.patches+=1);
        let plan=&self.plan;let mut state=self.as_ref().clone();let mut changes=Vec::new_in(cfmd_allocator::MetadataAllocation);
        old_prior[plan.candidate_source].classes.visit_exact_changes(&prior[plan.candidate_source].classes,|class,b,a|{
            if class[0]==1&&a.is_some()!=b.is_some(){changes.push((plan.candidate(class),if a.is_some(){1i128}else{-1i128}));}
        });
        changes.sort_unstable_by(|a,b|a.0.cmp(&b.0));let mut dirty=Vec::new_in(cfmd_allocator::MetadataAllocation);
        for g in changes.chunk_by(|a,b|a.0==b.0){let key=&g[0].0;let delta:i128=g.iter().map(|(_,d)|*d).sum();if delta==0{continue;}
            let old=state.candidates.get(key).map_or(0,|c|c.origins);let next=usize::try_from(old as i128+delta).map_err(|_|invalid_key_product1127())?;
            if old==0&&next>0{state.candidates.insert(Arc::clone(key),RankCandidate1207{origins:next,cut:None});for i in 0..2{state.sides[i].change_demand(&plan.sides[i],key,true)?;}dirty.push(Arc::clone(key));}
            else if next==0{state.candidates.remove(key);for i in 0..2{state.sides[i].change_demand(&plan.sides[i],key,false)?;}}
            else{state.candidates.get_mut(key).ok_or_else(invalid_key_product1127)?.origins=next;}
        }
        for i in 0..2{state.sides[i].patch(&plan.sides[i],prior,old_prior,&state.candidates,plan.candidate_columns.len(),i==0,&mut dirty)?;}
        dirty.sort_unstable();dirty.dedup();for key in dirty{state.recount(cut,prior,&key)?;}
        state.patch_fibers1209(cut,self)?;
        Ok(Arc::new(state))
    }
    fn render(self:Arc<Self>,cut:&StructuralDifference1136,prior:&[Arc<PayloadRole1130>])->Result<RankCutGeometry1136,kernel_query::RelQueryError>{
        let _phase=cfmd_allocator::AllocationPhase::start("rank_support1207_render");
        let mut classes=Vec::new_in(cfmd_allocator::NativeAllocation);let mut cuts=(0..cut.live_left.len()).map(|_|Vec::new_in(cfmd_allocator::NativeAllocation)).collect::<Vec<_>>();
        for (key,record) in &self.candidates{let Some(stable)=&record.cut else{continue;};
            let cutoff=if let Some(labels)=&stable.cutoff{let mut ranks=Vec::with_capacity_in(labels.len(),cfmd_allocator::NativeAllocation);
                if labels.len()!=cut.live_left.len(){return Err(invalid_key_product1127());}
                for (i,(label,&source)) in labels.iter().zip(&cut.live_left).enumerate(){let rows=&prior[source].rows;let p=rows.0.rank_of(label).ok_or_else(invalid_key_product1127)?;ranks.push(p);if p>0{cuts[i].push(p);}if p+1<rows.len(){cuts[i].push(p+1);}}
                Some(ranks)
            }else{None};
            classes.push(RankCutClass1136{values:Arc::clone(key),cutoff,survives:stable.survives});
        }
        #[cfg(test)] record_rank_support1207(|w|w.rendered_classes+=classes.len());
        let mut neutral=Vec::with_capacity_in(cut.live_left.len(),cfmd_allocator::NativeAllocation);
        for (i,&source) in cut.live_left.iter().enumerate(){let role=&prior[source];cuts[i].sort_unstable();cuts[i].dedup();let units=role.keys.get(&0).filter(|p|p.len()==1).ok_or_else(invalid_key_product1127)?;neutral.push(role.rows.rank(units.at(0).ok_or_else(invalid_key_product1127)?));}
        let sparse=if self.plan.sparse{Some(RankSparseGeometry1137::new(cut,prior,&classes)?)}else{None};
        Ok(RankCutGeometry1136{classes,cuts,neutral,sparse,local:None,lookups:Vec::new(),support1207:Some(self)})
    }
}

#[cfg(test)]
fn rank_role1207(rows:impl IntoIterator<Item=[i64;4]>)->Arc<PayloadRole1130>{
    let mut b=PayloadRoleBuilder1190::default();for (i,row) in rows.into_iter().enumerate(){b.push_shared(0,PayloadHandle1130{slot:i,generation:12},DifferencePlan1206::key(row.into_iter(),4));}
    b.push_shared(1,None,DifferencePlan1206::key([0;4].into_iter(),4));Arc::new(b.finish(false))
}
#[cfg(test)]
fn rank_geometry_eq1207(a:&RankCutGeometry1136,b:&RankCutGeometry1136){
    assert_eq!(a.classes,b.classes);assert_eq!(a.cuts,b.cuts);assert_eq!(a.neutral,b.neutral);
    assert_eq!(a.sparse.as_ref().map(|s|(&s.symbols,&s.transitions)),b.sparse.as_ref().map(|s|(&s.symbols,&s.transitions)));
}
#[cfg(test)]
fn rank_explicit1207(cut:&StructuralDifference1136,roles:&[Arc<PayloadRole1130>],geometry:&RankCutGeometry1136){
    fn walk(roles:&[Arc<PayloadRole1130>],start:usize,gate:(usize,usize),output:&[(usize,usize)],edges:&[((usize,usize),(usize,usize))],p:&mut Vec<usize>,result:&mut Vec<(Vec<i64>,Vec<usize>)>){
        if p.len()==roles.len(){let read=|(r,c):(usize,usize)|roles[r-start].rows[p[r-start]].class[c];if read(gate)==1&&edges.iter().all(|&(a,b)|read(a)==read(b)){result.push((output.iter().map(|&o|read(o)).collect(),p.clone()));}return;}
        for i in 0..roles[p.len()].rows.len(){p.push(i);walk(roles,start,gate,output,edges,p,result);p.pop();}
    }
    let mut l=Vec::new();let mut r=Vec::new();walk(&roles[cut.left_start..cut.right_start],cut.left_start,cut.left_gate,&cut.left_output,&cut.left_edges,&mut Vec::new(),&mut l);walk(&roles[cut.right_start..cut.end],cut.right_start,cut.right_gate,&cut.right_output,&cut.right_edges,&mut Vec::new(),&mut r);
    let mut debt=BTreeMap::<Vec<i64>,usize>::new();for (key,_) in r{*debt.entry(key).or_default()+=1;}
    for (key,positions) in l{let left=debt.entry(key.clone()).or_default();let expected=*left==0;*left=left.saturating_sub(1);
        let actual=match geometry.classes.binary_search_by(|c|c.values.as_slice().cmp(&key)){
            Ok(i)=>{let c=&geometry.classes[i];c.survives&&c.cutoff.as_ref().is_none_or(|bound|positions.as_slice()>=bound.as_slice())},
            Err(_)=>cut.sparse_exceptions1137(),
        };assert_eq!(actual,expected,"key={key:?} positions={positions:?}");
    }
}
#[cfg(test)]
#[test]
fn cont1207_rank_support_finite(){
    let mut checks=0;
    for (lo,ro,le,re) in [
        (vec![(0,1),(0,2)],vec![(2,1),(2,2)],vec![((0,0),(1,0)),((0,1),(1,1))],vec![((2,0),(3,0)),((2,2),(3,2))]),
        (vec![(0,1),(1,2)],vec![(2,1),(2,2)],vec![((0,0),(1,0)),((0,3),(1,3))],vec![((2,0),(3,0)),((2,1),(3,1))]),
        (vec![(0,1),(0,2)],vec![(2,1),(3,2)],vec![((0,0),(1,0))],vec![((2,0),(3,0)),((2,3),(3,3))]),
        (vec![(0,1),(0,1)],vec![(2,1),(3,2)],vec![((0,0),(1,0)),((0,1),(1,2))],vec![((2,0),(3,0)),((2,1),(3,2))]),
        (vec![(0,1),(0,2)],vec![(2,1),(2,2)],vec![((0,0),(1,0)),((0,1),(0,2)),((0,1),(1,1))],vec![((2,0),(3,0)),((2,1),(2,2)),((2,2),(3,2))]),
    ]{
        let cut=StructuralDifference1136{left_start:0,right_start:2,end:4,live_left:vec![0,1],left_gate:(0,0),right_gate:(2,0),left_output:lo,right_output:ro,left_edges:le,right_edges:re,shared_support1179:None};
        let make=|axis:usize,seed:usize|rank_role1207((0..7).filter(|i|(seed.wrapping_mul(13+axis*4)+i*7+axis)&7<5).map(|i|[1,((i+seed)%3) as i64,((i+axis)%3) as i64,((i+seed+axis)%2) as i64]));
        for seed in 0..48usize{
            let mut roles=(0..4).map(|axis|make(axis,seed)).collect::<Vec<_>>();let mut state=RankCutSupport1207::build(&cut,&roles).unwrap();
            for round in 0..5{
                let geo=Arc::clone(&state).render(&cut,&roles).unwrap();let full=RankCutGeometry1136::new_full1207(&cut,&roles).unwrap();rank_geometry_eq1207(&geo,&full);rank_explicit1207(&cut,&roles,&geo);checks+=1;
                if round==4{break;}
                let next=(0..4).map(|axis|make(axis,seed+(round+1)*3)).collect::<Vec<_>>();let next_state=state.patch(&cut,&next,&roles).unwrap();rank_geometry_eq1207(&Arc::clone(&state).render(&cut,&roles).unwrap(),&geo);roles=next;state=next_state;
            }
        }
    }
    println!("CONT1207_RANK_FINITE checks={checks} PASS");
}
#[cfg(test)]
#[test]
fn cont1207_rank_support_sparse_n4096(){
    let n=4096usize;let cut=StructuralDifference1136{left_start:0,right_start:2,end:3,live_left:vec![0,1],left_gate:(0,0),right_gate:(2,0),left_output:vec![(0,1)],right_output:vec![(2,1)],left_edges:vec![((0,0),(1,0)),((0,1),(1,1))],right_edges:vec![],shared_support1179:None};
    let make=|repeats|rank_role1207((0..n).flat_map(move |i|(0..repeats).map(move |_|[1,i as i64,0,0])));
    let roles=vec![make(1),make(2),make(1)];let original=RankCutSupport1207::build(&cut,&roles).unwrap();let old=Arc::clone(&original).render(&cut,&roles).unwrap();assert_eq!(old.classes.len(),n);
    let mut after=roles.clone();let extra=DifferencePlan1206::key([1,0,0,0].into_iter(),4);Arc::make_mut(&mut after[0]).insert_at1189(0,0,PayloadHandle1130{slot:n,generation:12},extra);
    let key=DifferencePlan1206::key([123].into_iter(),1);let labels=original.candidates[&key].cut.as_ref().unwrap().cutoff.as_ref().unwrap().clone();
    take_rank_support_work1207();let start=cfmd_allocator::KernelAllocationCensus::snapshot();let patched=original.patch(&cut,&after,&roles).unwrap();let end=cfmd_allocator::KernelAllocationCensus::snapshot();let work=take_rank_support_work1207();
    assert_eq!(work.recounts,1);assert_eq!(work.conditioned_classes,4);assert_eq!(work.demand_visits,1);assert_eq!(work.builds,0);assert_eq!(work.rendered_classes,0);
    assert!(Arc::ptr_eq(&labels,patched.candidates[&key].cut.as_ref().unwrap().cutoff.as_ref().unwrap()));
    let shared=(original.candidates.shared_structural_node_count_with(&patched.candidates),original.candidates.structural_node_count());
    let rendered=Arc::clone(&patched).render(&cut,&after).unwrap();assert_eq!(rendered.classes[123].cutoff.as_deref(),Some(&[124,247][..]));assert_eq!(old.classes[123].cutoff.as_deref(),Some(&[123,247][..]));
    let rebuilt=RankCutSupport1207::build(&cut,&after).unwrap().render(&cut,&after).unwrap();rank_geometry_eq1207(&rendered,&rebuilt);
    println!("CONT1207_RANK_N4096 shared={shared:?} persistent_requested={} metadata_requested={} native_requested={} work={work:?}",end.persistent.requested_bytes-start.persistent.requested_bytes,end.metadata.requested_bytes-start.metadata.requested_bytes,end.native.requested_bytes-start.native.requested_bytes);
    let mut next=after.clone();Arc::make_mut(&mut next[2]).remove_at1189(123).unwrap();take_rank_support_work1207();let cleared=patched.patch(&cut,&next,&after).unwrap();let work2=take_rank_support_work1207();assert_eq!(work2.recounts,1);assert_eq!(work2.conditioned_classes,2);assert!(cleared.candidates[&key].cut.as_ref().unwrap().cutoff.is_none());
    let restored=cleared.patch(&cut,&after,&next).unwrap();rank_geometry_eq1207(&restored.render(&cut,&after).unwrap(),&rendered);println!("CONT1207_RANK_N4096 right={work2:?} PASS");
}
#[cfg(test)]
#[test]
fn cont1207_rank_support_saturated(){
    let left=rank_role1207([[1,7,0,0]]);let dense=rank_role1207(std::iter::repeat_n([1,0,0,0],64));let split=12;let end=24;
    let cut=StructuralDifference1136{left_start:0,right_start:split,end,live_left:(0..split).collect(),left_gate:(0,0),right_gate:(split,0),left_output:vec![(0,1)],right_output:vec![(split,1)],left_edges:(1..split).map(|i|((0,0),(i,0))).collect(),right_edges:(split+1..end).map(|i|((split,0),(i,0))).collect(),shared_support1179:None};
    let mut roles=vec![left.clone()];roles.extend(std::iter::repeat_n(dense.clone(),11));roles.push(left.clone());roles.extend(std::iter::repeat_n(dense,11));
    let key=DifferencePlan1206::key([7].into_iter(),1);
    let equal=RankCutSupport1207::build(&cut,&roles).unwrap();assert!(equal.candidates[&key].cut.is_none());
    let check=|state:&Arc<RankCutSupport1207>,roles:&[Arc<PayloadRole1130>]|{let maintained=Arc::clone(state).render(&cut,roles).unwrap();rank_geometry_eq1207(&maintained,&RankCutGeometry1136::new_full1207(&cut,roles).unwrap());maintained};
    assert!(check(&equal,&roles).classes.is_empty());
    let mut less=roles.clone();less[end-1]=rank_role1207(std::iter::repeat_n([1,0,0,0],63));
    let state=equal.patch(&cut,&less,&roles).unwrap();let geometry=check(&state,&less);
    let mut expected=vec![0;split];expected[1]=63;
    assert_eq!(geometry.classes.len(),1);assert_eq!(geometry.classes[0].cutoff.as_deref(),Some(expected.as_slice()));
    assert!(check(&equal,&roles).classes.is_empty());
    let mut greater=less.clone();greater[end-1]=rank_role1207(std::iter::repeat_n([1,0,0,0],65));
    let state2=state.patch(&cut,&greater,&less).unwrap();assert!(check(&state2,&greater).classes.is_empty());
    let restored=state2.patch(&cut,&less,&greater).unwrap();rank_geometry_eq1207(&check(&restored,&less),&geometry);
    let mut zero=greater.clone();zero[split+1]=rank_role1207([]);let zero_state=state2.patch(&cut,&zero,&greater).unwrap();assert!(zero_state.candidates[&key].cut.as_ref().unwrap().cutoff.is_none());check(&zero_state,&zero);
    println!("CONT1229_RANK_SATURATED equal=empty left_mass={} right_mass={} first_survivor={expected:?} right_greater=empty zero_right=survive PASS",64u128.pow(11),63*64u128.pow(10));
}
