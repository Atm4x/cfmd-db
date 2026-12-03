// Direct Bag Difference: persistent demanded FIFO boundaries and local
// right-side class tables. No right output Cartesian product is retained.
type DifferenceKey1206=ProductClass1128;
type DifferenceTable1206=PersistentOrdMap<DifferenceKey1206,TreeTable1131>;
type DifferenceDemand1206=PersistentOrdMap<DifferenceKey1206,JunctionSmallSet1197<DifferenceKey1206>>;
#[derive(Debug)]
struct DifferencePlan1206 {
    graph:EqualityGraph1132,left:usize,start:usize,gate:(usize,usize),
    columns:Vec<usize>,equalities:Vec<(usize,usize)>,bindings:Vec<Vec<(usize,usize)>>,
}
#[derive(Debug,Clone)]
struct DifferenceFiber1206 { labels:PayloadPostings1189,debt:usize }
#[derive(Debug,Clone)]
struct DifferenceSupport1206 {
    plan:Arc<DifferencePlan1206>,
    left:PersistentOrdMap<DifferenceKey1206,DifferenceFiber1206>,
    right:Vec<DifferenceTable1206,cfmd_allocator::PersistentAllocation>,
    demands:Vec<DifferenceDemand1206,cfmd_allocator::PersistentAllocation>,
}
#[cfg(test)]
#[derive(Debug,Clone,Copy,Default)]
pub(crate) struct DifferenceWork1206 {
    pub(crate) builds:usize,pub(crate) patches:usize,pub(crate) left_events:usize,
    pub(crate) right_events:usize,pub(crate) demand_visits:usize,pub(crate) counts:usize,
    pub(crate) count_classes:usize,pub(crate) boundary_labels:usize,pub(crate) row_changes:usize,
}
#[cfg(test)]
thread_local!{static DIFFERENCE_WORK1206:std::cell::Cell<DifferenceWork1206>=std::cell::Cell::new(DifferenceWork1206::default());}
#[cfg(test)]
fn record_difference1206(f:impl FnOnce(&mut DifferenceWork1206)){DIFFERENCE_WORK1206.with(|c|{let mut w=c.get();f(&mut w);c.set(w);});}
#[cfg(test)]
pub(crate) fn take_difference_work1206()->DifferenceWork1206{DIFFERENCE_WORK1206.with(|c|c.replace(Default::default()))}
impl DifferencePlan1206 {
    fn compile(spec:&StructuralRole1134,end:usize)->Result<Self,kernel_query::RelQueryError>{
        let StructuralRoleKind1134::Difference{left_role,left_columns,left_equalities,right_output,right_gate,probe_start,probe_edges,..}=&spec.kind else{return Err(invalid_key_product1127());};
        if *left_role>=*probe_start||right_output.len()!=left_columns.len()||spec.width!=left_columns.len()+2{return Err(invalid_key_product1127());}
        let (graph,output,gate)=StructuralProbe1135::geometry1135(*probe_start,end,probe_edges,*right_gate,right_output)?;
        let vars=output.iter().map(|&(r,c)|graph.bindings[r].iter().find(|&&(_,col)|col==c).map(|&(v,_)|v).ok_or_else(invalid_key_product1127)).collect::<Result<Vec<_>,_>>()?;
        let bindings=graph.bindings.iter().map(|local|vars.iter().enumerate().filter_map(|(i,&v)|local.iter().find(|&&(var,_)|var==v).map(|&(_,c)|(i,c))).collect()).collect();
        Ok(Self{graph,left:*left_role,start:*probe_start,gate,columns:left_columns.clone(),equalities:left_equalities.clone(),bindings})
    }
    fn key(words:impl Iterator<Item=i64>,len:usize)->DifferenceKey1206{let mut k=Vec::with_capacity_in(len,cfmd_allocator::NativeAllocation);k.extend(words);Arc::new(k)}
    fn left_key(&self,row:&PayloadOccurrence1130)->Option<DifferenceKey1206>{
        (row.class[0]!=0&&self.equalities.iter().all(|&(a,b)|row.class[a]==row.class[b])).then(||Self::key(self.columns.iter().map(|&c|row.class[c]),self.columns.len()))
    }
    fn right_key(&self,axis:usize,class:&[i64])->Option<DifferenceKey1206>{
        if axis==self.gate.0&&class[self.gate.1]!=1{return None;}
        let local=&self.graph.bindings[axis];if local.iter().enumerate().any(|(i,&(v,c))|local[..i].iter().any(|&(u,d)|u==v&&class[c]!=class[d])){return None;}
        Some(Self::key(self.bindings[axis].iter().map(|&(_,c)|class[c]),self.bindings[axis].len()))
    }
    fn demand_key(&self,axis:usize,key:&DifferenceKey1206)->DifferenceKey1206{
        let binding=&self.bindings[axis];if binding.len()==self.columns.len(){return Arc::clone(key);}
        Self::key(binding.iter().map(|&(i,_)|key[i]),binding.len())
    }
    fn class(key:&[i64])->ProductClass1128{Self::key([1,0].into_iter().chain(key.iter().copied()),key.len()+2)}
    fn sentinel()->PayloadOrder1189{PayloadOrder1189{head:u64::MAX,tail:None}}
}
impl DifferenceSupport1206 {
    fn count(&self,key:&DifferenceKey1206)->usize{
        let mut tables=Vec::with_capacity_in(self.right.len(),cfmd_allocator::MetadataAllocation);
        for (axis,groups) in self.right.iter().enumerate(){let group=self.plan.demand_key(axis,key);let Some(table)=groups.get(&group)else{return 0;};tables.push(table);}
        #[cfg(test)] record_difference1206(|w|{w.counts+=1;w.count_classes+=tables.iter().map(|t|t.len()).sum::<usize>();});
        self.plan.graph.count(&tables).min(usize::MAX as u128) as usize
    }
    fn partial(&self,axis:usize)->bool{let len=self.plan.bindings[axis].len();len!=0&&len!=self.plan.columns.len()}
    fn change_demand(&mut self,key:&DifferenceKey1206,add:bool)->Result<(),kernel_query::RelQueryError>{
        for axis in 0..self.right.len(){if !self.partial(axis){continue;}
            let group=self.plan.demand_key(axis,key);let index=&mut self.demands[axis];
            if add{if let Some(set)=index.get_mut(&group){set.insert(Arc::clone(key))?;}else{index.insert(group,JunctionSmallSet1197::One(Arc::clone(key)));}}
            else if !index.get_mut(&group).ok_or_else(invalid_key_product1127)?.remove(key)?{index.remove(&group);}
        }Ok(())
    }
    fn visit_demand(&self,axis:usize,group:&DifferenceKey1206,mut visit:impl FnMut(&DifferenceKey1206)){
        let len=self.plan.bindings[axis].len();
        if len==self.plan.columns.len(){if let Some((key,_))=self.left.get_key_value(group){visit(key);}}
        else if len==0{for key in self.left.keys(){visit(key);}}
        else if let Some(keys)=self.demands[axis].get(group){for key in keys.iter(){visit(key);}}
    }
    fn build(spec:&StructuralRole1134,prior:&[Arc<PayloadRole1130>],atoms:&ProductAtoms1142)->Result<PayloadRole1130,kernel_query::RelQueryError>{
        let _phase=cfmd_allocator::AllocationPhase::start("difference1206_build");
        let plan=Arc::new(DifferencePlan1206::compile(spec,prior.len())?);let source=&prior[plan.left];
        let mut rows=Vec::new_in(cfmd_allocator::MetadataAllocation);
        for (label,row) in &source.rows.0{if let Some(key)=plan.left_key(row){rows.push((key,label.clone()));}}
        rows.sort_unstable();
        let left=PersistentOrdMap::from_sorted_unique_stream1079(rows.chunk_by(|a,b|a.0==b.0).map(|g|{
            let mut labels=Vec::with_capacity_in(g.len(),cfmd_allocator::NativeAllocation);labels.extend(g.iter().map(|(_,l)|l.clone()));
            (Arc::clone(&g[0].0),DifferenceFiber1206{labels:PayloadPostings1189::from_labels1190(labels),debt:0})
        }),rows.chunk_by(|a,b|a.0==b.0).count()).ok_or_else(invalid_key_product1127)?;
        let mut right=Vec::with_capacity_in(plan.bindings.len(),cfmd_allocator::PersistentAllocation);
        for (axis,role) in prior[plan.start..].iter().enumerate(){
            let mut entries=Vec::with_capacity_in(role.classes.len(),cfmd_allocator::MetadataAllocation);
            for (class,p) in &role.classes{if let Some(key)=plan.right_key(axis,class){entries.push((key,Arc::clone(class),p.len() as u64));}}
            entries.sort_unstable_by(|a,b|a.0.cmp(&b.0).then_with(||a.1.cmp(&b.1)));
            right.push(PersistentOrdMap::from_sorted_unique_stream1079(entries.chunk_by(|a,b|a.0==b.0).map(|g|{
                (Arc::clone(&g[0].0),TreeTable1131::support(g.iter().map(|(_,c,n)|(Arc::clone(c),*n)),g.len()))
            }),entries.chunk_by(|a,b|a.0==b.0).count()).ok_or_else(invalid_key_product1127)?);
        }
        let mut demands=Vec::with_capacity_in(right.len(),cfmd_allocator::PersistentAllocation);demands.resize_with(right.len(),PersistentOrdMap::default);
        let mut state=Self{plan,left,right,demands};
        let mut keys=Vec::new_in(cfmd_allocator::MetadataAllocation);keys.extend(state.left.keys().cloned());
        for axis in 0..state.right.len(){if !state.partial(axis){continue;}
            let mut pairs=Vec::with_capacity_in(keys.len(),cfmd_allocator::MetadataAllocation);pairs.extend(keys.iter().map(|k|(state.plan.demand_key(axis,k),Arc::clone(k))));pairs.sort_unstable();
            let mut entries=Vec::new_in(cfmd_allocator::MetadataAllocation);
            for g in pairs.chunk_by(|a,b|a.0==b.0){entries.push((Arc::clone(&g[0].0),JunctionSmallSet1197::from_sorted_by(g,|(_,k)|k)?));}
            state.demands[axis]=PersistentOrdMap::from_sorted_unique_in1059(entries).ok_or_else(invalid_key_product1127)?;
        }
        for key in keys{let debt=state.count(&key);state.left.get_mut(&key).expect("sealed demand").debt=debt;}
        let mut builder=PayloadRoleBuilder1190::default();
        for (label,row) in &source.rows.0{if let Some(class)=state.output(spec,label,row,atoms)?{builder.push_labelled1206(label.clone(),0,row.handle,class);}}
        if spec.optional{let class=DifferencePlan1206::key(std::iter::repeat_n(0,spec.width),spec.width);builder.push_labelled1206(DifferencePlan1206::sentinel(),1,None,class);}
        #[cfg(test)] record_difference1206(|w|w.builds+=1);
        let mut role=builder.finish(false);role.difference1206=Some(Arc::new(state));Ok(role)
    }
    fn output(&self,spec:&StructuralRole1134,label:&PayloadOrder1189,row:&PayloadOccurrence1130,atoms:&ProductAtoms1142)->Result<Option<ProductClass1128>,kernel_query::RelQueryError>{
        let Some(key)=self.plan.left_key(row)else{return Ok(None);};let fiber=self.left.get(&key).ok_or_else(invalid_key_product1127)?;
        if fiber.labels.rank(label).ok_or_else(invalid_key_product1127)?<fiber.debt{return Ok(None);}
        let class=DifferencePlan1206::class(&key);Ok(structural_keep1134(spec,&class,atoms)?.then_some(class))
    }
    fn boundary(fiber:Option<&DifferenceFiber1206>)->Option<&PayloadOrder1189>{let f=fiber?;f.debt.min(f.labels.len()).checked_sub(1).and_then(|i|f.labels.at(i))}
    fn boundary_delta(old:Option<&DifferenceFiber1206>,new:Option<&DifferenceFiber1206>,mut visit:impl FnMut(&PayloadOrder1189)){
        let a=Self::boundary(old);let b=Self::boundary(new);let (fiber,lo,hi)=if a<b{(old,a,b)}else if b<a{(new,b,a)}else{return;};
        let Some(fiber)=fiber else{return;};let Some(hi)=hi else{return;};
        let start=lo.map_or(0,|l|fiber.labels.before(l)+usize::from(fiber.labels.rank(l).is_some()));
        for label in fiber.labels.iter_from1190(start).take_while(|label|*label<=hi){visit(label);}
    }
    fn patch(spec:&StructuralRole1134,prior:&[Arc<PayloadRole1130>],old_prior:&[Arc<PayloadRole1130>],old:&Arc<PayloadRole1130>,atoms:&ProductAtoms1142)->Result<Arc<PayloadRole1130>,kernel_query::RelQueryError>{
        let _phase=cfmd_allocator::AllocationPhase::start("difference1206_patch");
        let before=old.difference1206.as_ref().ok_or_else(invalid_key_product1127)?;let plan=&before.plan;
        if prior.len()!=plan.start+plan.bindings.len(){return Err(invalid_key_product1127());}
        if (plan.left..prior.len()).all(|i|Arc::ptr_eq(&prior[i],&old_prior[i])){return Ok(Arc::clone(old));}
        #[cfg(test)] record_difference1206(|w|w.patches+=1);
        let source=&prior[plan.left];let previous=&old_prior[plan.left];let mut state=before.as_ref().clone();
        let mut touched=Vec::new_in(cfmd_allocator::MetadataAllocation);let mut candidates=Vec::new_in(cfmd_allocator::MetadataAllocation);let mut left_events=Vec::new_in(cfmd_allocator::MetadataAllocation);
        previous.rows.0.visit_exact_changes(&source.rows.0,|label,b,a|{
            let bk=b.and_then(|r|plan.left_key(r));let ak=a.and_then(|r|plan.left_key(r));
            if bk.is_some()||ak.is_some(){candidates.push(label.clone());}
            if bk!=ak{if let Some(key)=bk{left_events.push((key,label.clone(),false));}if let Some(key)=ak{left_events.push((key,label.clone(),true));}}
        });
        #[cfg(test)] record_difference1206(|w|w.left_events+=left_events.len());
        for add in [false,true]{for (key,label,event_add) in &left_events{if *event_add!=add{continue;}
            if add{if let Some(fiber)=state.left.get_mut(key){fiber.labels.insert(label.clone());}else{state.left.insert(Arc::clone(key),DifferenceFiber1206{labels:PayloadPostings1189::One(label.clone()),debt:0});}}
            else if !state.left.get_mut(key).ok_or_else(invalid_key_product1127)?.labels.remove(label){state.left.remove(key);}
            touched.push(Arc::clone(key));
        }}
        touched.sort_unstable();touched.dedup();let mut recount=Vec::new_in(cfmd_allocator::MetadataAllocation);
        for key in &touched{let was=before.left.contains_key(key);let now=state.left.contains_key(key);if was!=now{state.change_demand(key,now)?;if now{recount.push(Arc::clone(key));}}else if now{
            let debt=before.left.get(key).ok_or_else(invalid_key_product1127)?.debt;state.left.get_mut(key).ok_or_else(invalid_key_product1127)?.debt=debt;
        }}
        let mut dirty=Vec::new_in(cfmd_allocator::MetadataAllocation);
        for axis in 0..state.right.len(){let mut changes=Vec::new_in(cfmd_allocator::MetadataAllocation);
            old_prior[plan.start+axis].classes.visit_exact_changes(&prior[plan.start+axis].classes,|class,b,a|{
                let delta=a.map_or(0,|p|p.len() as i128)-b.map_or(0,|p|p.len() as i128);
                if delta!=0{if let Some(key)=plan.right_key(axis,class){changes.push((key,Arc::clone(class),delta));}}
            });
            #[cfg(test)] record_difference1206(|w|w.right_events+=changes.len());
            for (key,class,delta) in changes{let groups=&mut state.right[axis];
                if let Some(table)=groups.get_mut(&key){table.change_support(&class,delta);if table.is_empty(){groups.remove(&key);}}
                else{if delta<=0{return Err(invalid_key_product1127());}let mut table=TreeTable1131::empty_support();table.change_support(&class,delta);groups.insert(Arc::clone(&key),table);}
                dirty.push((axis,key));
            }
        }
        dirty.sort_unstable();dirty.dedup();
        for (axis,group) in &dirty{state.visit_demand(*axis,group,|key|{
            #[cfg(test)] record_difference1206(|w|w.demand_visits+=1);
            recount.push(Arc::clone(key));
        });}
        recount.sort_unstable();recount.dedup();
        for key in recount{let debt=state.count(&key);state.left.get_mut(&key).ok_or_else(invalid_key_product1127)?.debt=debt;touched.push(key);}
        touched.sort_unstable();touched.dedup();
        for key in touched{Self::boundary_delta(before.left.get(&key),state.left.get(&key),|label|{
            #[cfg(test)] record_difference1206(|w|w.boundary_labels+=1);
            candidates.push(label.clone());
        });}
        if left_events.is_empty()&&dirty.is_empty()&&candidates.is_empty(){return Ok(Arc::clone(old));}
        candidates.sort_unstable();candidates.dedup();let mut role=old.as_ref().clone();
        for label in candidates{
            let wanted=if let Some(row)=source.rows.0.get(&label){state.output(spec,&label,row,atoms)?.map(|class|PayloadOccurrence1130{branch:0,handle:row.handle,class})}else{None};
            if role.rows.0.get(&label)==wanted.as_ref(){continue;}
            #[cfg(test)] record_difference1206(|w|w.row_changes+=1);
            if let Some(row)=role.rows.0.remove(&label){payload_remove_posting1189(&mut role.classes,&row.class,&label);payload_remove_posting1189(&mut role.keys,&row.class[0],&label);}
            if let Some(mut row)=wanted{if let Some((class,_))=role.classes.get_key_value(&row.class){row.class=Arc::clone(class);}
                payload_add_posting1189(&mut role.classes,Arc::clone(&row.class),label.clone());payload_add_posting1189(&mut role.keys,row.class[0],label.clone());role.rows.0.insert(label,row);}
        }
        role.difference1206=Some(Arc::new(state));Ok(Arc::new(role))
    }
}

#[cfg(test)]
fn difference_role1206(rows:impl IntoIterator<Item=[i64;4]>)->Arc<PayloadRole1130>{
    let mut b=PayloadRoleBuilder1190::default();for (i,row) in rows.into_iter().enumerate(){b.push_shared(0,PayloadHandle1130{slot:i,generation:11},DifferencePlan1206::key(row.into_iter(),4));}Arc::new(b.finish(false))
}
#[cfg(test)]
fn difference_spec1206(columns:Vec<usize>,output:Vec<(usize,usize)>,edges:Vec<((usize,usize),(usize,usize))>,optional:bool)->StructuralRole1134{
    StructuralRole1134{width:columns.len()+2,optional,kind:StructuralRoleKind1134::Difference{left_role:0,left_leaf:0,left_columns:columns,left_equalities:vec![],right_output:output,right_gate:(1,0),probe_start:1,probe_edges:edges},predicates:vec![],atom_predicates:vec![],order_predicates:vec![]}
}
#[cfg(test)]
fn difference_finite1206(spec:&StructuralRole1134,roles:&[Arc<PayloadRole1130>],result:&PayloadRole1130){
    let StructuralRoleKind1134::Difference{left_columns,left_equalities,right_output,right_gate,probe_edges,..}=&spec.kind else{panic!()};
    fn walk<'a>(roles:&'a [Arc<PayloadRole1130>],gate:(usize,usize),output:&[(usize,usize)],edges:&[((usize,usize),(usize,usize))],selected:&mut Vec<&'a PayloadOccurrence1130>,counts:&mut BTreeMap<Vec<i64>,usize>){
        let axis=selected.len()+1;if axis==roles.len(){let key=output.iter().map(|&(r,c)|selected[r-1].class[c]).collect();*counts.entry(key).or_default()+=1;return;}
        for row in &roles[axis].rows{if axis==gate.0&&row.class[gate.1]!=1{continue;}selected.push(row);
            if edges.iter().all(|&(a,b)|a.0>axis||b.0>axis||selected[a.0-1].class[a.1]==selected[b.0-1].class[b.1]){walk(roles,gate,output,edges,selected,counts);}selected.pop();}
    }
    let mut debt=BTreeMap::new();walk(roles,*right_gate,right_output,probe_edges,&mut Vec::new(),&mut debt);
    let atoms=ProductAtoms1142::default();let mut expected=Vec::new();
    for row in &roles[0].rows{if row.class[0]==0||!left_equalities.iter().all(|&(a,b)|row.class[a]==row.class[b]){continue;}
        let key=left_columns.iter().map(|&c|row.class[c]).collect::<Vec<_>>();let d=debt.entry(key.clone()).or_default();if *d>0{*d-=1;continue;}
        let class=DifferencePlan1206::class(&key);if structural_keep1134(spec,&class,&atoms).unwrap(){expected.push((0,row.handle,class.to_vec()));}}
    if spec.optional{expected.push((1,None,vec![0;spec.width]));}
    assert_eq!(result.rows.iter().map(|r|(r.branch,r.handle,r.class.to_vec())).collect::<Vec<_>>(),expected);
    assert_eq!(*result,structural_difference_role1135(spec,roles,&atoms).unwrap());
}
#[cfg(test)]
#[test]
fn cont1206_difference_finite_oracle(){
    let atoms=ProductAtoms1142::default();let mut checks=0;
    for optional in [false,true]{for (columns,output,edges) in [
        (vec![1,2],vec![(1,1),(2,2)],vec![]),
        (vec![1,2],vec![(1,1),(1,2)],vec![((1,1),(2,1)),((2,2),(3,2))]),
        (vec![1,2],vec![(1,1),(2,2)],vec![((1,1),(2,1)),((2,2),(3,2)),((3,1),(1,1))]),
        (vec![1,2],vec![(1,1),(1,1)],vec![((1,1),(2,1)),((1,1),(1,2))]),
        (vec![],vec![],vec![((1,3),(2,3)),((2,2),(3,2))]),
    ]{
        let mut spec=difference_spec1206(columns,output,edges,optional);
        let rows=|axis:usize,seed:usize|difference_role1206((0..6).filter(|i|((seed.wrapping_mul(13+axis*4)+i*7+axis)&7)<5).map(|i|if i==5{[0,0,0,0]}else{[1,(i%2) as i64,((i+axis)%3) as i64,((i+seed)%2) as i64]}));
        for seed in 0..48usize{
            if let StructuralRoleKind1134::Difference{left_equalities,..}=&mut spec.kind{*left_equalities=if seed%3==0{vec![(1,3)]}else{vec![]};}
            spec.predicates=if seed%5==0&&spec.width>2{vec![(2,1)]}else{vec![]};
            let mut roles=(0..4).map(|axis|rows(axis,seed)).collect::<Vec<_>>();let mut result=Arc::new(DifferenceSupport1206::build(&spec,&roles,&atoms).unwrap());difference_finite1206(&spec,&roles,&result);checks+=1;
            for round in 1..5{let next=(0..4).map(|axis|rows(axis,seed+round*3)).collect::<Vec<_>>();let old=Arc::clone(&result);result=DifferenceSupport1206::patch(&spec,&next,&roles,&result,&atoms).unwrap();difference_finite1206(&spec,&next,&result);difference_finite1206(&spec,&roles,&old);assert_eq!(*result,DifferenceSupport1206::build(&spec,&next,&atoms).unwrap());roles=next;checks+=1;}
        }
    }}println!("CONT1206_DIFFERENCE_FINITE checks={checks} PASS");
}
#[cfg(test)]
#[test]
fn cont1206_difference_sparse_n4096(){
    let n=4096usize;let atoms=ProductAtoms1142::default();
    let spec=difference_spec1206(vec![1,2],vec![(1,1),(1,2)],vec![((1,1),(2,1)),((1,2),(2,2))],true);
    let rows=|all:bool|difference_role1206((0..n).filter(|i|all||i%2==0).map(|i|[1,i as i64,i as i64,0]));
    let before=vec![rows(true),rows(true),rows(false)];let original=Arc::new(DifferenceSupport1206::build(&spec,&before,&atoms).unwrap());assert_eq!(original.rows.len(),n/2+1);
    let mut after=before.clone();Arc::make_mut(&mut after[2]).push(PayloadHandle1130{slot:n,generation:11},DifferencePlan1206::key([1,7,7,0].into_iter(),4).as_ref().clone());
    take_difference_work1206();let census=cfmd_allocator::KernelAllocationCensus::snapshot();let p=DifferenceSupport1206::patch(&spec,&after,&before,&original,&atoms).unwrap();let end=cfmd_allocator::KernelAllocationCensus::snapshot();let work=take_difference_work1206();
    assert_eq!(work.builds,0);assert_eq!(work.right_events,1);assert_eq!(work.demand_visits,1);assert_eq!(work.count_classes,2);assert_eq!(work.row_changes,1);assert_eq!(work.boundary_labels,1);
    let a=original.difference1206.as_ref().unwrap();let b=p.difference1206.as_ref().unwrap();let shared=(a.left.shared_structural_node_count_with(&b.left),a.left.structural_node_count());assert!(shared.0*10>shared.1*9);assert_eq!(*p,structural_difference_role1135(&spec,&after,&atoms).unwrap());
    println!("CONT1206_DIFFERENCE_N4096 n={n} shared={shared:?} persistent_requested={} metadata_requested={} native_requested={} work={work:?} PASS",end.persistent.requested_bytes-census.persistent.requested_bytes,end.metadata.requested_bytes-census.metadata.requested_bytes,end.native.requested_bytes-census.native.requested_bytes);
    // An edited fully blocked key must stay hidden, even if its debt later clears.
    let mut next=after.clone();Arc::make_mut(&mut next[0]).remove_at1189(7).unwrap();let hidden=DifferenceSupport1206::patch(&spec,&next,&after,&p,&atoms).unwrap();assert_eq!(*hidden,*p);
    let mut cleared=next.clone();let last=cleared[2].rows.len()-1;Arc::make_mut(&mut cleared[2]).remove_at1189(last).unwrap();let cleared_role=DifferenceSupport1206::patch(&spec,&cleared,&next,&hidden,&atoms).unwrap();assert_eq!(*cleared_role,*hidden);assert_eq!(*cleared_role,structural_difference_role1135(&spec,&cleared,&atoms).unwrap());
}
#[cfg(test)]
#[test]
fn cont1206_difference_fifo_boundary_n4096(){
    let n=4096usize;let atoms=ProductAtoms1142::default();let spec=difference_spec1206(vec![1],vec![(1,1)],vec![],true);
    let before=vec![difference_role1206(std::iter::repeat_n([1,7,0,0],n)),difference_role1206(std::iter::repeat_n([1,7,0,0],n/2))];
    let original=Arc::new(DifferenceSupport1206::build(&spec,&before,&atoms).unwrap());let mut after=before.clone();Arc::make_mut(&mut after[0]).remove_at1189(0).unwrap();
    take_difference_work1206();let patched=DifferenceSupport1206::patch(&spec,&after,&before,&original,&atoms).unwrap();let work=take_difference_work1206();assert_eq!(work.counts,0);assert_eq!(work.boundary_labels,1);assert_eq!(work.row_changes,1);assert_eq!(patched.rows[0].handle.unwrap().slot,n/2+1);assert_eq!(*patched,structural_difference_role1135(&spec,&after,&atoms).unwrap());
    let mut next=after.clone();Arc::make_mut(&mut next[1]).remove_at1189(0).unwrap();take_difference_work1206();let result=DifferenceSupport1206::patch(&spec,&next,&after,&patched,&atoms).unwrap();let work2=take_difference_work1206();assert_eq!(work2.count_classes,1);assert_eq!(work2.boundary_labels,1);assert_eq!(work2.row_changes,1);assert_eq!(result.rows[0].handle.unwrap().slot,n/2);assert_eq!(*result,structural_difference_role1135(&spec,&next,&atoms).unwrap());
    println!("CONT1206_DIFFERENCE_FIFO_N4096 n={n} left={work:?} right={work2:?} PASS");
}
#[cfg(test)]
#[test]
fn cont1206_difference_saturated_debt(){
    let atoms=ProductAtoms1142::default();let spec=difference_spec1206(vec![1],vec![(1,1)],vec![],true);
    let left=difference_role1206([[1,7,0,0],[1,8,0,0],[1,7,0,0]]);let right=difference_role1206([[1,7,0,0]]);let dense=difference_role1206(std::iter::repeat_n([1,0,0,0],64));
    let mut before=vec![left,right];before.extend(std::iter::repeat_n(dense,11));
    let original=Arc::new(DifferenceSupport1206::build(&spec,&before,&atoms).unwrap());let key=DifferencePlan1206::key([7].into_iter(),1);assert_eq!(original.difference1206.as_ref().unwrap().left.get(&key).unwrap().debt,usize::MAX);assert_eq!(original.rows.len(),2);
    let mut after=before.clone();after[2]=difference_role1206([]);let cleared=DifferenceSupport1206::patch(&spec,&after,&before,&original,&atoms).unwrap();assert_eq!(cleared.rows.len(),4);assert_eq!(*cleared,structural_difference_role1135(&spec,&after,&atoms).unwrap());
    let restored=DifferenceSupport1206::patch(&spec,&before,&after,&cleared,&atoms).unwrap();assert_eq!(*restored,*original);
    println!("CONT1206_DIFFERENCE_SATURATED 2^66 PASS");
}
