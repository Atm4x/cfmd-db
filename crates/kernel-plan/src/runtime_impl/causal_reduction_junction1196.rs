
// A rooted join tree is admissible only if every varying equality variable
// satisfies running intersection and one role covers the retained key.
#[derive(Debug,Clone)]
struct ReductionJunctionPlan1196 {
    root: usize,
    postorder: Vec<usize>,
    children: Vec<Vec<usize>>,
    projection: Vec<Vec<usize>>,
    outgoing: Vec<Vec<usize>>,
    incoming: Vec<Vec<Vec<usize>>>,
    constants: Vec<Vec<(usize, i64)>>,
    equalities: Vec<Vec<(usize, usize)>>,
}
impl ReductionJunctionPlan1196 {
    fn compile(cut: &ReductionCut1171) -> Result<Option<Self>, kernel_query::RelQueryError> {
        let n = cut.end.checked_sub(cut.start).filter(|&n| n > 0 && n == cut.hidden.len()).ok_or_else(invalid_key_product1127)?;
        let remap = |(r,c):(usize,usize)| r.checked_sub(cut.start).filter(|&r|r<n).map(|r|(r,c)).ok_or_else(invalid_key_product1127);
        let gate = remap(cut.gate)?;
        let keys = cut.keys.iter().copied().map(remap).collect::<Result<Vec<_>,_>>()?;
        let mut edges = cut.edges.iter().map(|&(l,r)|Ok((remap(l)?,remap(r)?))).collect::<Result<Vec<_>,kernel_query::RelQueryError>>()?;
        edges.extend(keys.iter().map(|&o|(o,o)));
        edges.push((gate,gate));
        edges.extend(cut.hidden.iter().enumerate().filter(|(_,h)|**h).map(|(i,_)|((i,0),(i,0))));
        let mut columns = vec![Vec::new();n];
        for &(l,r) in &edges { for (a,c) in [l,r] { if columns[a].len()<=c { columns[a].resize(c+1,0); } } }
        let graph=EqualityGraph1132::new(&PayloadProductProjection1130{columns,output:keys.clone(),tree_edges:edges,predicates:Vec::new(),branch_counts:Vec::new(),structural:None})?;
        let variable=|(r,c):(usize,usize)|graph.bindings[r].iter().find(|&&(_,col)|col==c).map(|&(v,_)|v).ok_or_else(invalid_key_product1127);
        let mut fixed=vec![None;graph.variable_roles.len()]; fixed[variable(gate)?]=Some(1);
        for (i,&hidden) in cut.hidden.iter().enumerate(){if hidden {let v=variable((i,0))?;if fixed[v].is_some_and(|x|x!=0){return Ok(None);}fixed[v]=Some(0);}}
        let retained=keys.iter().copied().map(variable).collect::<Result<BTreeSet<_>,_>>()?.into_iter().filter(|&v|fixed[v].is_none()).collect::<Vec<_>>();
        let scopes=graph.scopes.iter().map(|s|s.iter().copied().filter(|&v|fixed[v].is_none()).collect::<Vec<_>>()).collect::<Vec<_>>();
        let Some(root)=(0..n).find(|&i|retained.iter().all(|v|scopes[i].contains(v))) else {return Ok(None);};
        let intersection=|a:usize,b:usize|scopes[a].iter().copied().filter(|v|scopes[b].contains(v)).collect::<Vec<_>>();
        // Maximum-weight spanning tree, with empty separators between independent components.
        let mut parent=vec![None;n];let mut visited=vec![false;n];visited[root]=true;
        let mut order=vec![root];let mut best=vec![(0usize,root);n];
        for i in 0..n {best[i]=(intersection(root,i).len(),root);}
        while order.len()<n {
            let i=(0..n).filter(|&i|!visited[i]).max_by_key(|&i|best[i].0).expect("unvisited role");
            parent[i]=Some(best[i].1);visited[i]=true;order.push(i);
            for j in 0..n {if !visited[j] {let w=intersection(i,j).len();if w>best[j].0 {best[j]=(w,i);}}}
        }
        for (v,roles) in graph.variable_roles.iter().enumerate(){if fixed[v].is_some(){continue;}
            let edges=roles.iter().filter(|&&i|parent[i].is_some_and(|p|scopes[p].contains(&v))).count();
            if edges+1!=roles.len(){return Ok(None);}
        }
        let col=|i:usize,v:usize|graph.bindings[i].iter().find(|&&(w,_)|v==w).map(|&(_,c)|c).ok_or_else(invalid_key_product1127);
        let mut children=vec![Vec::new();n];let mut outgoing=vec![Vec::new();n];let mut incoming=vec![Vec::new();n];
        outgoing[root]=retained.iter().map(|&v|col(root,v)).collect::<Result<_,_>>()?;
        for &i in order.iter().skip(1){let p=parent[i].expect("nonroot");let shared=intersection(i,p);
            outgoing[i]=shared.iter().map(|&v|col(i,v)).collect::<Result<_,_>>()?;
            children[p].push(i);incoming[p].push(shared.iter().map(|&v|col(p,v)).collect::<Result<Vec<_>,_>>()?);
        }
        let mut constants=vec![Vec::new();n];let mut equalities=vec![Vec::new();n];
        for i in 0..n {for &(v,c) in &graph.bindings[i] {if let Some(value)=fixed[v]{constants[i].push((c,value));}else {let first=col(i,v)?;if first!=c{equalities[i].push((first,c));}}}}
        let mut projection=vec![Vec::new();n];
        for axis in 0..n {
            let cols=&mut projection[axis];cols.extend_from_slice(&outgoing[axis]);
            for key in &incoming[axis]{cols.extend_from_slice(key);}
            cols.sort_unstable();cols.dedup();
            for c in &mut outgoing[axis]{*c=cols.binary_search(c).expect("outgoing column");}
            for key in &mut incoming[axis]{for c in key{*c=cols.binary_search(c).expect("incoming column");}}
        }
        order.reverse();Ok(Some(Self{root,postorder:order,children,projection,outgoing,incoming,constants,equalities}))
    }
    fn accepts(&self,axis:usize,class:&[i64])->bool {
        self.constants[axis].iter().all(|&(c,v)|class.get(c)==Some(&v))&&self.equalities[axis].iter().all(|&(a,b)|class.get(a)==class.get(b)&&class.get(a).is_some())
    }
    fn key(columns:&[usize],class:&[i64])->ReductionKey1171 {
        let mut key=Vec::with_capacity_in(columns.len(),cfmd_allocator::NativeAllocation);key.extend(columns.iter().map(|&c|class[c]));key
    }
}
// A class reference disambiguates a reused label across two endpoints.
// Within one endpoint the label uniquely orders a local occurrence.
type JunctionWitness1196=Arc<Vec<Option<(PayloadOrder1189,ProductClass1128)>,cfmd_allocator::PersistentAllocation>>;
type JunctionGroup1196=ReductionGroup1195<JunctionWitness1196>;
type JunctionOutput1196=(Option<JunctionWitness1196>,ProductClass1128);
type JunctionLocalWitness1197=(PayloadOrder1189,ProductClass1128);
#[derive(Debug,Clone)]
enum JunctionSmallSet1197<T>{One(T),Many(PersistentOrdSet<T>)}
impl<T:Ord+Clone> JunctionSmallSet1197<T>{
    fn first(&self)->&T{match self{Self::One(x)=>x,Self::Many(s)=>s.value_at_rank(0).expect("nonempty support")}}
    fn len(&self)->usize{match self{Self::One(_)=>1,Self::Many(s)=>s.len()}}
    fn iter(&self)->impl Iterator<Item=&T>{let (one,many)=match self{Self::One(x)=>(Some(x),None),Self::Many(s)=>(None,Some(s.iter()))};one.into_iter().chain(many.into_iter().flatten())}
    fn from_sorted_by<D>(rows:&[D],key:impl Fn(&D)->&T)->Result<Self,kernel_query::RelQueryError>{
        if rows.len()==1{return Ok(Self::One(key(&rows[0]).clone()));}
        if rows.is_empty(){return Err(invalid_key_product1127());}
        Ok(Self::Many(PersistentOrdSet::from_sorted_unique_by1065(rows,key).ok_or_else(invalid_key_product1127)?))
    }
    fn insert(&mut self,key:T)->Result<(),kernel_query::RelQueryError>{match self{
        Self::One(old)=>{if *old==key{return Err(invalid_key_product1127());}let mut s=PersistentOrdSet::default();s.insert(old.clone());s.insert(key);*self=Self::Many(s);},
        Self::Many(s)=>{if !s.insert(key){return Err(invalid_key_product1127());}}
    }Ok(())}
    fn remove(&mut self,key:&T)->Result<bool,kernel_query::RelQueryError>{match self{
        Self::One(old)=>{if old!=key{return Err(invalid_key_product1127());}Ok(false)},
        Self::Many(s)=>{if !s.remove(key){return Err(invalid_key_product1127());}if s.len()==1{*self=Self::One(s.value_at_rank(0).expect("singleton support").clone());}Ok(true)}
    }}
}
#[derive(Debug,Clone,PartialEq,Eq)]
enum JunctionRoute1200 {
    Inline(u64),
    Wide(Vec<usize,cfmd_allocator::PersistentAllocation>),
}
impl Default for JunctionRoute1200 {fn default()->Self{Self::Inline(0)}}
impl JunctionRoute1200 {
    fn push(&mut self,axis:usize){match self{
        Self::Inline(mask) if axis<64=>*mask|=1u64<<axis,
        Self::Inline(mask)=>{let mut route=Vec::with_capacity_in(mask.count_ones() as usize+1,cfmd_allocator::PersistentAllocation);route.extend(self.iter());route.push(axis);*self=Self::Wide(route);},
        Self::Wide(route)=>route.push(axis),
    }}
    fn len(&self)->usize{match self{Self::Inline(mask)=>mask.count_ones() as usize,Self::Wide(route)=>route.len()}}
    fn is_empty(&self)->bool{self.len()==0}
    fn contains(&self,axis:usize)->bool{match self{Self::Inline(mask)=>axis<64&&mask&(1u64<<axis)!=0,Self::Wide(route)=>route.binary_search(&axis).is_ok()}}
    fn iter(&self)->impl Iterator<Item=usize>+'_ {
        let (mut mask,wide)=match self{Self::Inline(mask)=>(*mask,&[][..]),Self::Wide(route)=>(0,route.as_slice())};
        std::iter::from_fn(move ||{if mask==0{None}else{let axis=mask.trailing_zeros() as usize;mask&=mask-1;Some(axis)}}).chain(wide.iter().copied())
    }
}
#[derive(Debug,Clone,Default)]
struct JunctionCohort1197{
    mass:u64,
    sum:kernel_aggregate::ExactF64Sum,
    nonfinite:usize,
    firsts:Option<JunctionSmallSet1197<JunctionLocalWitness1197>>,
    route:JunctionRoute1200,
}
impl JunctionCohort1197{
    fn change_mass(&mut self,cut:&ReductionCut1171,axis:usize,class:&ProductClass1128,mass:u64,add:bool)->Result<(),kernel_query::RelQueryError>{
        self.mass=if add{self.mass.checked_add(mass)}else{self.mass.checked_sub(mass)}.ok_or_else(invalid_key_product1127)?;
        if let ReductionResult1174::Sum((r,c))=cut.result{if r==cut.start+axis{
            let word=class[c];let bits=(word^(((word>>63) as u64>>1) as i64)) as u64;let value=f64::from_bits(bits);
            if !value.is_finite(){self.nonfinite=if add{self.nonfinite.checked_add(1)}else{self.nonfinite.checked_sub(1)}.ok_or_else(invalid_key_product1127)?;}
            else if add{self.sum.add_many(value,mass)?;}else{self.sum.remove_many(value,mass)?;}
        }}Ok(())
    }
    fn change_class(&mut self,cut:&ReductionCut1171,axis:usize,class:&ProductClass1128,state:&(u64,PayloadOrder1189),same_first:bool,add:bool)->Result<(),kernel_query::RelQueryError>{
        self.change_mass(cut,axis,class,state.0,add)?;
        if !same_first{
            let witness=(state.1.clone(),Arc::clone(class));
            if add{if let Some(firsts)=&mut self.firsts{firsts.insert(witness)?;}else{self.firsts=Some(JunctionSmallSet1197::One(witness));}}
            else if !self.firsts.as_mut().ok_or_else(invalid_key_product1127)?.remove(&witness)?{self.firsts=None;}
        }
        #[cfg(test)] record_reduction1194(|w|w.junction_local_class_events1197+=1);
        Ok(())
    }
    fn same_annotation(&self,other:&Self,result:ReductionResult1174)->bool{
        self.firsts.as_ref().map(JunctionSmallSet1197::first)==other.firsts.as_ref().map(JunctionSmallSet1197::first)
            &&(result==ReductionResult1174::Quotient||self.mass==other.mass)
            &&self.sum==other.sum&&(self.nonfinite!=0)==(other.nonfinite!=0)
    }
}
struct JunctionWeight1196 { count:kernel_exact::ExactNatural,sum:kernel_aggregate::ExactF64Sum,nonfinite:bool,first:JunctionWitness1196 }
impl JunctionWeight1196 {
    fn local(cut:&ReductionCut1171,axis:usize,cohort:&JunctionCohort1197)->Result<Self,kernel_query::RelQueryError> {
        let mut first=Vec::with_capacity_in(cut.end-cut.start,cfmd_allocator::PersistentAllocation);first.resize(cut.end-cut.start,None);
        first[axis]=Some(cohort.firsts.as_ref().ok_or_else(invalid_key_product1127)?.first().clone());
        Ok(Self{count:kernel_exact::ExactNatural::from_u64(cohort.mass),sum:cohort.sum.clone(),nonfinite:cohort.nonfinite!=0,first:Arc::new(first)})
    }
    fn from_group(group:&JunctionGroup1196)->Result<Self,kernel_query::RelQueryError>{
        Ok(Self{count:group.count.clone(),sum:group.sum.clone(),nonfinite:group.nonfinite!=0,first:Arc::clone(group.firsts.value_at_rank(0).ok_or_else(invalid_key_product1127)?)})
    }
    fn multiply(&mut self,child:&JunctionGroup1196,cut:&ReductionCut1171)->Result<(),kernel_query::RelQueryError>{
        let witness=child.firsts.value_at_rank(0).ok_or_else(invalid_key_product1127)?;
        let first=Arc::make_mut(&mut self.first);for (slot,source) in first.iter_mut().zip(witness.iter()){if let Some(value)=source{if slot.is_some(){return Err(invalid_key_product1127());}*slot=Some(value.clone());}}
        if matches!(cut.result,ReductionResult1174::Sum(_)){self.sum.multiply_exact(&child.count);let mut rhs=child.sum.clone();rhs.multiply_exact(&self.count);self.sum.merge(&rhs);self.nonfinite|=child.nonfinite!=0;}
        if !matches!(cut.result,ReductionResult1174::Quotient){self.count=self.count.multiplied(&child.count);}
        Ok(())
    }
    fn apply(&self,group:&mut JunctionGroup1196,cut:&ReductionCut1171,add:bool)->Result<(),kernel_query::RelQueryError>{
        group.change_first(&self.first,add)?;
        self.apply_mass(group,cut,add)
    }
    fn apply_mass(&self,group:&mut JunctionGroup1196,cut:&ReductionCut1171,add:bool)->Result<(),kernel_query::RelQueryError>{
        if !matches!(cut.result,ReductionResult1174::Quotient){group.change_count(&self.count,add)?;}
        if matches!(cut.result,ReductionResult1174::Sum(_)){group.change_sum(Some(&self.sum),self.nonfinite,add)?;}
        Ok(())
    }
}
type JunctionCohortMap1197=PersistentOrdMap<ReductionFiberKey1194,JunctionCohort1197>;
type JunctionPostingMap1197=PersistentOrdMap<ReductionFiberKey1194,JunctionSmallSet1197<ReductionFiberKey1194>>;
#[derive(Debug,Clone,Default)]
struct JunctionHeavy1200 {
    heavy:PersistentOrdMap<ReductionFiberKey1194,()>,
    oriented:JunctionPostingMap1197,
    postings:JunctionPostingMap1197,
}
#[derive(Debug,Clone,Default)]
struct JunctionChild1198 {
    direct:JunctionPostingMap1197,
    heavy:Option<JunctionHeavy1200>,
}
#[derive(Debug,Clone)]
struct JunctionNode1196 {
    messages:PersistentOrdMap<ReductionFiberKey1194,JunctionGroup1196>,
    cohorts:JunctionCohortMap1197,
    residuals:PersistentOrdMap<ReductionFiberKey1194,JunctionGroup1196>,
    children:Vec<JunctionChild1198,cfmd_allocator::PersistentAllocation>,
    epoch:usize,
}
impl JunctionNode1196 {
    fn new(n:usize)->Self{let mut children=Vec::with_capacity_in(n,cfmd_allocator::PersistentAllocation);children.resize_with(n,||JunctionChild1198{heavy:(n>1).then(Default::default),..Default::default()});Self{messages:Default::default(),cohorts:Default::default(),residuals:Default::default(),children,epoch:1}}
    fn threshold(epoch:usize,arity:usize)->usize{
        if arity<2{return epoch;}
        let exponent=u32::try_from(arity).unwrap_or(u32::MAX);
        let (mut lo,mut hi)=(1usize,epoch.isqrt()+1);
        while hi-lo>1{let mid=lo+(hi-lo)/2;if mid.checked_pow(exponent).is_some_and(|p|p<=epoch){lo=mid;}else{hi=mid;}}
        epoch.div_ceil(lo)
    }
    fn route_for(children:&[JunctionChild1198],plan:&ReductionJunctionPlan1196,axis:usize,cohort_key:&[i64])->JunctionRoute1200{
        let mut route=JunctionRoute1200::default();
        for (i,c) in children.iter().enumerate(){if let Some(heavy)=&c.heavy{let key=ReductionJunctionPlan1196::key(&plan.incoming[axis][i],cohort_key);if heavy.heavy.get(key.as_slice()).is_some(){route.push(i);}}}route
    }
    fn index_child(&mut self,plan:&ReductionJunctionPlan1196,axis:usize,i:usize,cohort_key:&[i64],oriented:bool,add:bool)->Result<(),kernel_query::RelQueryError>{
        let key=ReductionJunctionPlan1196::key(&plan.incoming[axis][i],cohort_key);let child=&mut self.children[i];
        let index=if oriented{&mut child.heavy.as_mut().ok_or_else(invalid_key_product1127)?.oriented}else{&mut child.direct};
        if add{let member=reduction_fiber_key1194(cohort_key);if let Some(set)=index.get_mut(key.as_slice()){set.insert(member)?;}else{index.insert(reduction_fiber_key1194(&key),JunctionSmallSet1197::One(member));}}
        else{let set=index.get_mut(key.as_slice()).ok_or_else(invalid_key_product1127)?;if !set.remove(&reduction_fiber_key1194(cohort_key))?{index.remove(&reduction_fiber_key1194(&key));}}
        Ok(())
    }
    fn index(&mut self,plan:&ReductionJunctionPlan1196,axis:usize,cohort_key:&[i64],route:&JunctionRoute1200,add:bool)->Result<(),kernel_query::RelQueryError>{
        for i in 0..self.children.len(){self.index_child(plan,axis,i,cohort_key,route.contains(i),add)?;}Ok(())
    }
    // Route membership partitions each child key's degree into direct and oriented sets.
    // Only structural cohort events affect degrees; changing a child weight never reclassifies.
    // Route is the intersection of all currently heavy child keys; each cohort has exactly one route.
    fn reorient1199(&mut self,plan:&ReductionJunctionPlan1196,axis:usize,structural:&[ReductionKey1171],affected:&mut Vec<ReductionKey1171,cfmd_allocator::MetadataAllocation>)->Result<(),kernel_query::RelQueryError>{
        if self.children.len()<2||structural.is_empty(){return Ok(());}
        let size=self.cohorts.len();let resize=size>self.epoch.saturating_mul(2)||size.saturating_mul(2)<self.epoch;
        if resize{self.epoch=size.max(1);#[cfg(test)] record_reduction1194(|w|w.junction_epoch_changes1199+=1);}
        let threshold=Self::threshold(self.epoch,self.children.len());
        let mut routes=Vec::new_in(cfmd_allocator::MetadataAllocation);
        for (i,child) in self.children.iter_mut().enumerate(){
            let pivot=child.heavy.as_mut().ok_or_else(invalid_key_product1127)?;
            let mut keys=Vec::new_in(cfmd_allocator::MetadataAllocation);
            for key in structural{keys.push(ReductionJunctionPlan1196::key(&plan.incoming[axis][i],key));}
            if resize{for index in [&child.direct,&pivot.oriented]{#[cfg(test)] record_reduction1194(|w|w.junction_epoch_posting_keys1199+=index.len());for (key,_) in index{let mut copy=Vec::with_capacity_in(key.len(),cfmd_allocator::NativeAllocation);copy.extend_from_slice(key);keys.push(copy);}}}
            keys.sort_unstable();keys.dedup();
            #[cfg(test)] record_reduction1194(|w|w.junction_degree_checks1199+=keys.len());
            for key in keys{
                let direct=child.direct.get(key.as_slice());let oriented=pivot.oriented.get(key.as_slice());
                let degree=direct.map_or(0,JunctionSmallSet1197::len).checked_add(oriented.map_or(0,JunctionSmallSet1197::len)).ok_or_else(invalid_key_product1127)?;
                let was=pivot.heavy.get(key.as_slice()).is_some();let heavy=if was{degree>threshold/2}else{degree>threshold};
                if was==heavy{continue;}
                if heavy{pivot.heavy.insert(reduction_fiber_key1194(&key),());}else{pivot.heavy.remove(&reduction_fiber_key1194(&key));}
                #[cfg(test)] record_reduction1194(|w|{if heavy{w.junction_promotions1199+=1;}else{w.junction_demotions1199+=1;}w.junction_route_candidates1199+=degree;});
                for set in direct.into_iter().chain(oriented){routes.extend(set.iter().map(|member|{let mut key=Vec::with_capacity_in(member.len(),cfmd_allocator::NativeAllocation);key.extend_from_slice(member);key}));}
            }
        }
        routes.sort_unstable();routes.dedup();
        for key in routes{
            let old=self.cohorts.get(key.as_slice()).ok_or_else(invalid_key_product1127)?.route.clone();
            let new=Self::route_for(&self.children,plan,axis,&key);
            if old==new{continue;}
            for i in old.iter(){if !new.contains(i){self.index_child(plan,axis,i,&key,true,false)?;self.index_child(plan,axis,i,&key,false,true)?;}}
            for i in new.iter(){if !old.contains(i){self.index_child(plan,axis,i,&key,false,false)?;self.index_child(plan,axis,i,&key,true,true)?;}}
            #[cfg(test)] record_reduction1194(|w|{w.junction_route_moves1199+=1;w.junction_pivot_swaps1199+=usize::from(!old.is_empty()&&!new.is_empty());});
            self.cohorts.get_mut(key.as_slice()).ok_or_else(invalid_key_product1127)?.route=new;
            affected.push(key);
        }
        Ok(())
    }
    fn build_local(plan:&ReductionJunctionPlan1196,cut:&ReductionCut1171,axis:usize,role:&PayloadRole1130)->Result<Self,kernel_query::RelQueryError>{
        let mut rows=Vec::new_in(cfmd_allocator::MetadataAllocation);
        for (class,postings) in &role.classes{if plan.accepts(axis,class){
            let (mass,label)=reduction_class_state1194(Some(postings)).ok_or_else(invalid_key_product1127)?;
            rows.push((ReductionJunctionPlan1196::key(&plan.projection[axis],class),(label,Arc::clone(class)),mass));
        }}
        rows.sort_unstable_by(|a,b|a.0.cmp(&b.0).then_with(||a.1.cmp(&b.1)));
        let mut entries=Vec::new_in(cfmd_allocator::MetadataAllocation);
        for group in rows.chunk_by(|a,b|a.0==b.0){
            let mut cohort=JunctionCohort1197::default();
            for (_,(_,class),mass) in group{cohort.change_mass(cut,axis,class,*mass,true)?;}
            cohort.firsts=Some(JunctionSmallSet1197::from_sorted_by(group,|r|&r.1)?);
            entries.push((reduction_fiber_key1194(&group[0].0),cohort));
        }
        #[cfg(test)] record_reduction1194(|w|{w.junction_local_class_events1197+=rows.len();w.junction_initial_cohorts1197+=entries.len();});
        drop(rows);
        let mut children=Vec::with_capacity_in(plan.children[axis].len(),cfmd_allocator::PersistentAllocation);
        children.resize_with(plan.children[axis].len(),||JunctionChild1198{heavy:(plan.children[axis].len()>1).then(Default::default),..Default::default()});
        let epoch=entries.len().max(1);
        if children.len()>1 && entries.len()>1{
            let threshold=Self::threshold(epoch,children.len());
            let mut keys=Vec::with_capacity_in(entries.len(),cfmd_allocator::MetadataAllocation);keys.extend(entries.iter().map(|(key,_)|key));
            for (i,columns) in plan.incoming[axis].iter().enumerate(){
                let compare=|a:&ReductionFiberKey1194,b:&ReductionFiberKey1194|columns.iter().map(|&c|a[c]).cmp(columns.iter().map(|&c|b[c]));
                keys.sort_unstable_by(|a,b|compare(a,b));
                let mut heavy=Vec::new_in(cfmd_allocator::MetadataAllocation);
                for group in keys.chunk_by(|a,b|compare(a,b)==std::cmp::Ordering::Equal){if group.len()>threshold{
                    let key=ReductionJunctionPlan1196::key(columns,group[0]);heavy.push((reduction_fiber_key1194(&key),()));
                }}
                if !heavy.is_empty(){
                    #[cfg(test)] record_reduction1194(|w|w.junction_heavy_keys1198+=heavy.len());
                    children[i].heavy=Some(JunctionHeavy1200{heavy:PersistentOrdMap::from_sorted_unique_in1059(heavy).ok_or_else(invalid_key_product1127)?,..Default::default()});
                }
            }
            drop(keys);
            for (key,cohort) in &mut entries{cohort.route=Self::route_for(&children,plan,axis,key);}
        }
        let cohorts=PersistentOrdMap::from_sorted_unique_in1059(entries).ok_or_else(invalid_key_product1127)?;
        for (i,columns) in plan.incoming[axis].iter().enumerate(){
            let mut rows=Vec::with_capacity_in(cohorts.len(),cfmd_allocator::MetadataAllocation);
            for (key,cohort) in &cohorts{rows.push((cohort.route.contains(i),ReductionJunctionPlan1196::key(columns,key),key));}
            rows.sort_unstable_by(|a,b|a.0.cmp(&b.0).then_with(||a.1.cmp(&b.1)).then_with(||a.2.cmp(b.2)));
            let mut direct=Vec::new_in(cfmd_allocator::MetadataAllocation);let mut oriented=Vec::new_in(cfmd_allocator::MetadataAllocation);
            for group in rows.chunk_by(|a,b|a.0==b.0&&a.1==b.1){let entry=(reduction_fiber_key1194(&group[0].1),JunctionSmallSet1197::from_sorted_by(group,|r|r.2)?);if group[0].0{oriented.push(entry);}else{direct.push(entry);}}
            children[i].direct=PersistentOrdMap::from_sorted_unique_in1059(direct).ok_or_else(invalid_key_product1127)?;
            if let Some(pivot)=&mut children[i].heavy{pivot.oriented=PersistentOrdMap::from_sorted_unique_in1059(oriented).ok_or_else(invalid_key_product1127)?;}else if !oriented.is_empty(){return Err(invalid_key_product1127());}
        }
        Ok(Self{messages:Default::default(),cohorts,residuals:Default::default(),children,epoch})
    }
    // Key contains a self-delimiting sorted axis list, then the keys of those axes and the outgoing key.
    // Values alone cannot identify a route when projections have different widths or overlap.
    fn residual_key(plan:&ReductionJunctionPlan1196,axis:usize,route:&JunctionRoute1200,key:&[i64])->ReductionKey1171{
        let size=1+route.len()+route.iter().map(|i|plan.incoming[axis][i].len()).sum::<usize>()+plan.outgoing[axis].len();
        let mut result=Vec::with_capacity_in(size,cfmd_allocator::NativeAllocation);
        result.push(i64::try_from(route.len()).expect("route length"));result.extend(route.iter().map(|i|i64::try_from(i).expect("child axis")));
        for i in route.iter(){result.extend(plan.incoming[axis][i].iter().map(|&c|key[c]));}
        result.extend(plan.outgoing[axis].iter().map(|&c|key[c]));result
    }
    fn residual_parts<'a>(plan:&'a ReductionJunctionPlan1196,axis:usize,key:&'a [i64])->impl Iterator<Item=(usize,&'a [i64])>+'a{
        let n=usize::try_from(key[0]).expect("internal route length");let mut offset=1+n;
        key[1..offset].iter().map(move |&i|{let i=usize::try_from(i).expect("internal child axis");let end=offset+plan.incoming[axis][i].len();let part=&key[offset..end];offset=end;(i,part)})
    }
    fn residual_out<'a>(plan:&ReductionJunctionPlan1196,axis:usize,key:&'a [i64])->&'a [i64]{&key[key.len()-plan.outgoing[axis].len()..]}
    fn residual_index(&mut self,plan:&ReductionJunctionPlan1196,axis:usize,key:&[i64],add:bool)->Result<(),kernel_query::RelQueryError>{
        let member=reduction_fiber_key1194(key);
        for (i,prefix) in Self::residual_parts(plan,axis,key){
            let index=&mut self.children[i].heavy.as_mut().ok_or_else(invalid_key_product1127)?.postings;
            if add{if let Some(set)=index.get_mut(prefix){set.insert(member.clone())?;}else{index.insert(reduction_fiber_key1194(prefix),JunctionSmallSet1197::One(member.clone()));}}
            else{let set=index.get_mut(prefix).ok_or_else(invalid_key_product1127)?;if !set.remove(&member)?{index.remove(&reduction_fiber_key1194(prefix));}}
        }Ok(())
    }
    fn build_residual_index(&mut self,plan:&ReductionJunctionPlan1196,axis:usize)->Result<(),kernel_query::RelQueryError>{
        let mut rows=Vec::with_capacity_in(self.children.len(),cfmd_allocator::MetadataAllocation);rows.resize_with(self.children.len(),||Vec::new_in(cfmd_allocator::MetadataAllocation));
        for (key,_) in &self.residuals{for (i,prefix) in Self::residual_parts(plan,axis,key){rows[i].push((prefix,key));}}
        for (i,mut local) in rows.into_iter().enumerate(){if let Some(heavy)=&mut self.children[i].heavy{
            local.sort_unstable_by(|a,b|a.0.cmp(b.0).then_with(||a.1.cmp(b.1)));
            let mut entries=Vec::new_in(cfmd_allocator::MetadataAllocation);
            for group in local.chunk_by(|a,b|a.0==b.0){entries.push((reduction_fiber_key1194(group[0].0),JunctionSmallSet1197::from_sorted_by(group,|r|r.1)?));}
            heavy.postings=PersistentOrdMap::from_sorted_unique_in1059(entries).ok_or_else(invalid_key_product1127)?;
        }else if !local.is_empty(){return Err(invalid_key_product1127());}}Ok(())
    }
    fn apply_group(groups:&mut PersistentOrdMap<ReductionFiberKey1194,JunctionGroup1196>,key:&[i64],weight:&JunctionWeight1196,cut:&ReductionCut1171,add:bool)->Result<(),kernel_query::RelQueryError>{
        if add&&groups.get(key).is_none(){groups.insert(reduction_fiber_key1194(key),Default::default());}
        let group=groups.get_mut(key).ok_or_else(invalid_key_product1127)?;weight.apply(group,cut,add)?;
        if group.empty(){groups.remove(&reduction_fiber_key1194(key));}Ok(())
    }
    fn aggregate_weights(mut weights:Vec<(ReductionKey1171,JunctionWeight1196),cfmd_allocator::MetadataAllocation>,cut:&ReductionCut1171)->Result<PersistentOrdMap<ReductionFiberKey1194,JunctionGroup1196>,kernel_query::RelQueryError>{
        weights.sort_unstable_by(|a,b|a.0.cmp(&b.0).then_with(||a.1.first.cmp(&b.1.first)));
        let mut entries=Vec::new_in(cfmd_allocator::MetadataAllocation);
        for group in weights.chunk_by(|a,b|a.0==b.0){
            let mut summary=JunctionGroup1196::default();
            for (_,weight) in group{weight.apply_mass(&mut summary,cut,true)?;}
            summary.firsts=PersistentOrdSet::from_sorted_unique_by1065(group,|r|&r.1.first).ok_or_else(invalid_key_product1127)?;
            entries.push((reduction_fiber_key1194(&group[0].0),summary));
        }
        PersistentOrdMap::from_sorted_unique_in1059(entries).ok_or_else(invalid_key_product1127)
    }
    fn apply(&mut self,key:&[i64],weight:&JunctionWeight1196,cut:&ReductionCut1171,add:bool)->Result<(),kernel_query::RelQueryError>{
        Self::apply_group(&mut self.messages,key,weight,cut,add)
    }
}
#[derive(Debug,Clone)]
struct ReductionJunctionSupport1196 {
    plan:Arc<ReductionJunctionPlan1196>,
    nodes:Vec<JunctionNode1196,cfmd_allocator::PersistentAllocation>,
    order:PersistentOrdSet<Option<JunctionWitness1196>>,
}
impl ReductionJunctionSupport1196 {
    fn weight(&self,plan:&ReductionJunctionPlan1196,cut:&ReductionCut1171,axis:usize,key:&[i64],cohort:&JunctionCohort1197,skip:&JunctionRoute1200)->Result<Option<JunctionWeight1196>,kernel_query::RelQueryError>{
        #[cfg(test)] record_reduction1194(|w|w.junction_cohort_evals1197+=1);
        let mut weight=JunctionWeight1196::local(cut,axis,cohort)?;
        for (i,&child) in plan.children[axis].iter().enumerate(){if skip.contains(i){continue;}let child_key=ReductionJunctionPlan1196::key(&plan.incoming[axis][i],key);
            #[cfg(test)] record_reduction1194(|w|w.junction_message_lookups1197+=1);
            let Some(message)=self.nodes[child].messages.get(child_key.as_slice())else{return Ok(None);};weight.multiply(message,cut)?;
        }Ok(Some(weight))
    }
    fn residual_weight(&self,plan:&ReductionJunctionPlan1196,cut:&ReductionCut1171,axis:usize,key:&[i64],group:&JunctionGroup1196)->Result<Option<JunctionWeight1196>,kernel_query::RelQueryError>{
        #[cfg(test)] record_reduction1194(|w|w.junction_residual_evals1198+=1);
        let mut weight=JunctionWeight1196::from_group(group)?;
        for (i,prefix) in JunctionNode1196::residual_parts(plan,axis,key){
            #[cfg(test)] record_reduction1194(|w|w.junction_message_lookups1197+=1);
            let Some(child)=self.nodes[plan.children[axis][i]].messages.get(prefix)else{return Ok(None);};weight.multiply(child,cut)?;
        }Ok(Some(weight))
    }
    fn render(group:Option<&JunctionGroup1196>,spec:&StructuralRole1134,cut:&ReductionCut1171,prior:&[Arc<PayloadRole1130>],atoms:&ProductAtoms1142)->Result<Option<JunctionOutput1196>,kernel_query::RelQueryError>{
        let mut class=Vec::with_capacity_in(spec.width,cfmd_allocator::NativeAllocation);class.extend([1,0]);
        let order=if let Some(group)=group{let witness=group.firsts.value_at_rank(0).ok_or_else(invalid_key_product1127)?;
            for &(r,c) in &cut.raw{let (label,expected)=witness.get(r.checked_sub(cut.start).ok_or_else(invalid_key_product1127)?).and_then(Option::as_ref).ok_or_else(invalid_key_product1127)?;let row=prior.get(r).and_then(|role|role.rows.0.get(label)).ok_or_else(invalid_key_product1127)?;if &row.class!=expected{return Err(invalid_key_product1127());}class.push(*row.class.get(c).ok_or_else(invalid_key_product1127)?);}
            if let Some(value)=group.result(cut.result)?{class.push(value);}Some(Arc::clone(witness))
        }else{if !cut.keys.is_empty()||matches!(cut.result,ReductionResult1174::Quotient){return Ok(None);}class.push(0);None};
        if class.len()!=spec.width{return Err(invalid_key_product1127());}if !structural_keep1134(spec,&class,atoms)?{return Ok(None);}Ok(Some((order,Arc::new(class))))
    }
    fn same_message(a:Option<&JunctionGroup1196>,b:Option<&JunctionGroup1196>)->bool{match(a,b){(None,None)=>true,(Some(a),Some(b))=>a.count==b.count&&a.sum==b.sum&&(a.nonfinite!=0)==(b.nonfinite!=0)&&a.firsts.value_at_rank(0)==b.firsts.value_at_rank(0),_=>false}}
    fn build(spec:&StructuralRole1134,cut:&ReductionCut1171,plan:&ReductionJunctionPlan1196,prior:&[Arc<PayloadRole1130>],atoms:&ProductAtoms1142)->Result<PayloadRole1130,kernel_query::RelQueryError>{
        let _phase=cfmd_allocator::AllocationPhase::start("reduction1196_junction_build");let n=cut.end-cut.start;
        let mut nodes=Vec::with_capacity_in(n,cfmd_allocator::PersistentAllocation);nodes.extend(plan.children.iter().map(|c|JunctionNode1196::new(c.len())));let mut state=Self{plan:Arc::new(plan.clone()),nodes,order:Default::default()};
        #[cfg(test)] record_reduction1194(|w|{w.full_builds+=1;w.full_classes+=prior[cut.start..cut.end].iter().map(|r|r.classes.len()).sum::<usize>();});
        for &axis in &plan.postorder{
            let mut node=JunctionNode1196::build_local(plan,cut,axis,&prior[cut.start+axis])?;
            let mut weights=Vec::new_in(cfmd_allocator::MetadataAllocation);
            let mut residual_weights=Vec::new_in(cfmd_allocator::MetadataAllocation);
            for (key,cohort) in &node.cohorts{if let Some(weight)=state.weight(plan,cut,axis,key,cohort,&cohort.route)?{
                if cohort.route.is_empty(){weights.push((ReductionJunctionPlan1196::key(&plan.outgoing[axis],key),weight));}
                else{residual_weights.push((JunctionNode1196::residual_key(plan,axis,&cohort.route,key),weight));}
            }}
            node.residuals=JunctionNode1196::aggregate_weights(residual_weights,cut)?;
            node.build_residual_index(plan,axis)?;
            for (key,group) in &node.residuals{if let Some(weight)=state.residual_weight(plan,cut,axis,key,group)?{weights.push(({let out=JunctionNode1196::residual_out(plan,axis,key);let mut copy=Vec::with_capacity_in(out.len(),cfmd_allocator::NativeAllocation);copy.extend_from_slice(out);copy},weight));}}
            #[cfg(test)] record_reduction1194(|w|w.junction_initial_residuals1198+=node.residuals.len());
            node.messages=JunctionNode1196::aggregate_weights(weights,cut)?;
            state.nodes[axis]=node;
        }
        let mut outputs=Vec::new_in(cfmd_allocator::MetadataAllocation);let root=&state.nodes[plan.root];
        for (_,group) in &root.messages{if let Some(output)=Self::render(Some(group),spec,cut,prior,atoms)?{outputs.push(output);}}
        if root.messages.is_empty(){if let Some(output)=Self::render(None,spec,cut,prior,atoms)?{outputs.push(output);}}
        outputs.sort_unstable_by(|a,b|a.0.cmp(&b.0));state.order=PersistentOrdSet::from_sorted_unique_by1065(&outputs,|o|&o.0).ok_or_else(invalid_key_product1127)?;
        let mut builder=PayloadRoleBuilder1190::default();for (_,class) in outputs{builder.push_shared(0,None,class);}if spec.optional{let mut class=Vec::with_capacity_in(spec.width,cfmd_allocator::NativeAllocation);class.resize(spec.width,0);builder.push(None,class);}
        let mut role=builder.finish(false);role.reduction1194=Some(ReductionState1195::Junction(Arc::new(state)));Ok(role)
    }
    fn patch(spec:&StructuralRole1134,cut:&ReductionCut1171,prior:&[Arc<PayloadRole1130>],old_prior:&[Arc<PayloadRole1130>],old:&Arc<PayloadRole1130>,atoms:&ProductAtoms1142)->Result<Arc<PayloadRole1130>,kernel_query::RelQueryError>{
        let _phase=cfmd_allocator::AllocationPhase::start("reduction1196_junction_patch");
        let Some(ReductionState1195::Junction(before))=&old.reduction1194 else{return Err(invalid_key_product1127());};
        let plan=&*before.plan;let mut state=before.as_ref().clone();let n=cut.end-cut.start;
        let mut changed=Vec::with_capacity_in(n,cfmd_allocator::MetadataAllocation);changed.resize_with(n,||Vec::<ReductionKey1171,_>::new_in(cfmd_allocator::MetadataAllocation));
        #[cfg(test)] record_reduction1194(|w|{w.patches+=1;w.junction_patches1196+=1;});
        for &axis in &plan.postorder{
            let old_role=&old_prior[cut.start+axis];let new_role=&prior[cut.start+axis];let mut affected=Vec::<ReductionKey1171,_>::new_in(cfmd_allocator::MetadataAllocation);let mut direct=Vec::new_in(cfmd_allocator::MetadataAllocation);
            old_role.classes.visit_exact_changes(&new_role.classes,|class,b,a|{
                #[cfg(test)] record_reduction1194(|w|w.diff_callbacks+=1);
                if plan.accepts(axis,class){let b=reduction_class_state1194(b);let a=reduction_class_state1194(a);if b!=a{direct.push((ReductionJunctionPlan1196::key(&plan.projection[axis],class),Arc::clone(class),b,a));}}
            });
            let old_node=&before.nodes[axis];let mut node=old_node.clone();
            direct.sort_unstable_by(|a,b|a.0.cmp(&b.0));
            let mut structural=Vec::new_in(cfmd_allocator::MetadataAllocation);
            for events in direct.chunk_by(|a,b|a.0==b.0){
                let key=&events[0].0;let previous=old_node.cohorts.get(key.as_slice());let mut cohort=previous.cloned().unwrap_or_else(||JunctionCohort1197{route:JunctionNode1196::route_for(&node.children,plan,axis,key),..Default::default()});
                for (_,class,b,a) in events{if let Some(b)=b{cohort.change_class(cut,axis,class,b,a.as_ref().is_some_and(|a|a.1==b.1),false)?;}}
                for (_,class,b,a) in events{if let Some(a)=a{cohort.change_class(cut,axis,class,a,b.as_ref().is_some_and(|b|b.1==a.1),true)?;}}
                let exists=cohort.firsts.is_some();if exists!=(cohort.mass!=0){return Err(invalid_key_product1127());}
                if previous.is_some()!=exists{node.index(plan,axis,key,&cohort.route,exists)?;if node.children.len()>1{structural.push(key.clone());#[cfg(test)] record_reduction1194(|w|w.junction_structural_events1199+=1);}}
                if previous.is_none_or(|b|!b.same_annotation(&cohort,cut.result)){affected.push(key.clone());}
                if exists{node.cohorts.insert(reduction_fiber_key1194(key),cohort);}else{node.cohorts.remove(&reduction_fiber_key1194(key));}
            }
            node.reorient1199(plan,axis,&structural,&mut affected)?;
            for (i,&child) in plan.children[axis].iter().enumerate(){for key in &changed[child]{
                if let Some(cohorts)=node.children[i].direct.get(key.as_slice()){
                    #[cfg(test)] record_reduction1194(|w|w.junction_posting_visits1197+=cohorts.len());
                    for key in cohorts.iter(){let mut local=Vec::with_capacity_in(key.len(),cfmd_allocator::NativeAllocation);local.extend_from_slice(key);affected.push(local);}
                }
            }}
            affected.sort_unstable();affected.dedup();
            #[cfg(test)] record_reduction1194(|w|{w.changed_classes+=direct.len();w.junction_affected_cohorts1197+=affected.len();});
            if affected.is_empty() && plan.children[axis].iter().all(|&child|changed[child].is_empty()){state.nodes[axis]=node;continue;}
            let mut keys=Vec::new_in(cfmd_allocator::MetadataAllocation);
            let mut residual_keys=Vec::new_in(cfmd_allocator::MetadataAllocation);
            // Retract all old routes before installing new ones, including witnesses crossing residual intersections.
            for key in &affected{if let Some(cohort)=old_node.cohorts.get(key.as_slice()){if let Some(weight)=before.weight(plan,cut,axis,key,cohort,&cohort.route)?{
                if cohort.route.is_empty(){let out=ReductionJunctionPlan1196::key(&plan.outgoing[axis],key);node.apply(&out,&weight,cut,false)?;keys.push(out);}
                else{let r=JunctionNode1196::residual_key(plan,axis,&cohort.route,key);JunctionNode1196::apply_group(&mut node.residuals,&r,&weight,cut,false)?;residual_keys.push(r);}
            }}}
            for key in &affected{if let Some(cohort)=node.cohorts.get(key.as_slice()){if !cohort.route.is_empty(){if let Some(weight)=state.weight(plan,cut,axis,key,cohort,&cohort.route)?{
                let r=JunctionNode1196::residual_key(plan,axis,&cohort.route,key);JunctionNode1196::apply_group(&mut node.residuals,&r,&weight,cut,true)?;residual_keys.push(r);
            }}}}
            residual_keys.sort_unstable();residual_keys.dedup();
            residual_keys.retain(|key|!Self::same_message(old_node.residuals.get(key.as_slice()),node.residuals.get(key.as_slice())));
            for key in &residual_keys{let b=old_node.residuals.get(key.as_slice()).is_some();let a=node.residuals.get(key.as_slice()).is_some();if b!=a{node.residual_index(plan,axis,key,a)?;}}
            // A group can depend on several changed child axes; evaluate its old/new contribution only once.
            for (i,&child) in plan.children[axis].iter().enumerate(){if let Some(heavy)=&node.children[i].heavy{for key in &changed[child]{if let Some(groups)=heavy.postings.get(key.as_slice()){
                #[cfg(test)] record_reduction1194(|w|w.junction_residual_postings1198+=groups.len());
                for key in groups.iter(){let mut local=Vec::with_capacity_in(key.len(),cfmd_allocator::NativeAllocation);local.extend_from_slice(key);residual_keys.push(local);}
            }}}}
            residual_keys.sort_unstable();residual_keys.dedup();
            for key in &residual_keys{if let Some(group)=old_node.residuals.get(key.as_slice()){if let Some(weight)=before.residual_weight(plan,cut,axis,key,group)?{node.apply(JunctionNode1196::residual_out(plan,axis,key),&weight,cut,false)?;}}}
            for key in &affected{if let Some(cohort)=node.cohorts.get(key.as_slice()){if cohort.route.is_empty(){if let Some(weight)=state.weight(plan,cut,axis,key,cohort,&cohort.route)?{
                let out=ReductionJunctionPlan1196::key(&plan.outgoing[axis],key);node.apply(&out,&weight,cut,true)?;keys.push(out);
            }}}}
            for key in residual_keys{let out=JunctionNode1196::residual_out(plan,axis,&key);
                if let Some(group)=node.residuals.get(key.as_slice()){if let Some(weight)=state.residual_weight(plan,cut,axis,&key,group)?{node.apply(out,&weight,cut,true)?;}}
                let mut copy=Vec::with_capacity_in(out.len(),cfmd_allocator::NativeAllocation);copy.extend_from_slice(out);keys.push(copy);
            }
            keys.sort_unstable();keys.dedup();
            for key in keys{if !Self::same_message(old_node.messages.get(key.as_slice()),node.messages.get(key.as_slice())){changed[axis].push(key);}}
            #[cfg(test)] record_reduction1194(|w|w.junction_changed_messages1196+=changed[axis].len());
            state.nodes[axis]=node;
        }
        let mut role=old.as_ref().clone();let mut removals=Vec::new_in(cfmd_allocator::MetadataAllocation);let mut insertions=Vec::new_in(cfmd_allocator::MetadataAllocation);
        let root=plan.root;for key in &changed[root]{let b=Self::render(before.nodes[root].messages.get(key.as_slice()),spec,cut,old_prior,atoms)?;let a=Self::render(state.nodes[root].messages.get(key.as_slice()),spec,cut,prior,atoms)?;
            if b!=a{if let Some(b)=b{removals.push(b);}if let Some(a)=a{insertions.push(a);}}
        }
        #[cfg(test)] record_reduction1194(|w|{w.affected_groups1195+=changed[root].len();w.output_changes+=removals.len().max(insertions.len());});
        for (label,class) in removals{let rank=state.order.rank_of(&label).ok_or_else(invalid_key_product1127)?;let row=role.remove_at1189(rank).ok_or_else(invalid_key_product1127)?;if row.class!=class||row.handle.is_some()||!state.order.remove(&label){return Err(invalid_key_product1127());}}
        for (label,class) in insertions{let rank=state.order.rank_before(&label);if !state.order.insert(label){return Err(invalid_key_product1127());}role.insert_at1189(rank,0,None,class);}
        role.reduction1194=Some(ReductionState1195::Junction(Arc::new(state)));Ok(Arc::new(role))
    }

}

#[cfg(test)]
#[test]
fn cont1196_junction_n4096(){
    let n=4096usize;let atoms=ProductAtoms1142::default();
    let class=|axis:usize,i:usize,raw:i64,value:f64|{let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.extend([1,i as i64,(i+17) as i64,(i%64) as i64,raw,ProductWord1142::F64.encode(&Value::F64Bits(value.to_bits())).unwrap(),axis as i64]);Arc::new(class)};
    let roles=(0..3).map(|axis|{let mut builder=PayloadRoleBuilder1190::default();for i in 0..n{builder.push_shared(0,PayloadHandle1130{slot:i,generation:1},class(axis,i,(axis*n+i) as i64,[1e16,-1e16,1.,2.][i%4]));}Arc::new(builder.finish(false))}).collect::<Vec<_>>();
    let edges=vec![((0,1),(1,1)),((1,2),(2,2))];let mut checks=0;let mut measured=None;
    for result in [ReductionResult1174::Count,ReductionResult1174::Sum((2,5)),ReductionResult1174::Quotient]{
        let cut=Arc::new(ReductionCut1171{start:0,end:3,gate:(0,0),edges:edges.clone(),hidden:vec![false;3],keys:vec![(1,3)],raw:vec![(1,3),(2,4)],result});
        let spec=StructuralRole1134{kind:StructuralRoleKind1134::Reduction1171{cut:Arc::clone(&cut)},width:4+usize::from(result!=ReductionResult1174::Quotient),optional:true,predicates:vec![],atom_predicates:vec![],order_predicates:vec![]};
        assert!(ReductionPartition1194::compile(&cut).unwrap().is_none()&&ReductionPartition1194::separator1195(&cut).unwrap().is_none());let plan=ReductionJunctionPlan1196::compile(&cut).unwrap().unwrap();assert_eq!(plan.root,1);
        let old=Arc::new(structural_reduction1171(&spec,&roles,&atoms).unwrap());assert_eq!(*old,reduction_contract_role1194(&spec,&cut,&roles,&atoms).unwrap());checks+=1;
        let mut next=roles.clone();let r=Arc::make_mut(&mut next[2]);let removed=r.remove_at1189(0).unwrap();r.insert_at1189(0,removed.branch,removed.handle,class(2,0,99999,0.5));
        take_reduction_work1194();let census=cfmd_allocator::KernelAllocationCensus::snapshot();let patched=ReductionJunctionSupport1196::patch(&spec,&cut,&next,&roles,&old,&atoms).unwrap();let after=cfmd_allocator::KernelAllocationCensus::snapshot();let work=take_reduction_work1194();assert_eq!(work.full_builds,0);assert_eq!(work.junction_cohort_evals1197,4);assert_eq!(work.junction_affected_cohorts1197,2);assert_eq!(work.junction_changed_messages1196,2);
        assert_eq!(*patched,reduction_contract_role1194(&spec,&cut,&next,&atoms).unwrap());checks+=1;
        let (Some(ReductionState1195::Junction(a)),Some(ReductionState1195::Junction(b)))=(&old.reduction1194,&patched.reduction1194)else{panic!("junction")};let shared=a.nodes[2].messages.shared_structural_node_count_with(&b.nodes[2].messages);let total=a.nodes[2].messages.structural_node_count();assert!(shared*10>total*9);measured=Some((shared,total,after.persistent.requested_bytes-census.persistent.requested_bytes,work));
        let mut next2=next.clone();for axis in 0..3{let r=Arc::make_mut(&mut next2[axis]);let row=r.remove_at1189(1).unwrap();r.push_shared(row.branch,row.handle,class(axis,n,123,2.));}
        let patched2=ReductionJunctionSupport1196::patch(&spec,&cut,&next2,&next,&patched,&atoms).unwrap();assert_eq!(*patched2,reduction_contract_role1194(&spec,&cut,&next2,&atoms).unwrap());checks+=1;
        let restored=ReductionJunctionSupport1196::patch(&spec,&cut,&roles,&next2,&patched2,&atoms).unwrap();assert_eq!(*restored,*old);checks+=1;
    }
    let cut=ReductionCut1171{start:0,end:3,gate:(0,0),edges:vec![((0,1),(1,1)),((1,2),(2,2)),((0,3),(2,3))],hidden:vec![false;3],keys:vec![],raw:vec![],result:ReductionResult1174::Count};assert!(ReductionJunctionPlan1196::compile(&cut).unwrap().is_none());
    let (shared,total,bytes,work)=measured.unwrap();println!("CONT1197_JUNCTION_COHORT_N4096 n={n} checks={checks} shared={shared}/{total} persistent_requested={bytes} work={work:?} PASS");
}

#[cfg(test)]
#[test]
fn cont1196_junction_dense_fanout_n4096(){
    let n=4096usize;let atoms=ProductAtoms1142::default();
    let row=|x:i64,y:i64,group:i64,raw:i64|{let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.extend([1,x,y,group,raw]);Arc::new(class)};
    let mut roles=Vec::new();for axis in 0..3{let mut builder=PayloadRoleBuilder1190::default();for i in 0..if axis==1{n}else{1}{builder.push_shared(0,PayloadHandle1130{slot:i,generation:1},row(1,2,7,i as i64));}roles.push(Arc::new(builder.finish(false)));}
    let cut=Arc::new(ReductionCut1171{start:0,end:3,gate:(0,0),edges:vec![((0,1),(1,1)),((1,2),(2,2))],hidden:vec![false;3],keys:vec![(1,3)],raw:vec![(1,3)],result:ReductionResult1174::Count});
    let spec=StructuralRole1134{kind:StructuralRoleKind1134::Reduction1171{cut:Arc::clone(&cut)},width:4,optional:false,predicates:vec![],atom_predicates:vec![],order_predicates:vec![]};
    let old=Arc::new(structural_reduction1171(&spec,&roles,&atoms).unwrap());assert_eq!(*old,reduction_contract_role1194(&spec,&cut,&roles,&atoms).unwrap());assert_eq!(old.rows[0].class[3],n as i64);
    let mut next=roles.clone();let r=Arc::make_mut(&mut next[2]);r.push_shared(0,PayloadHandle1130{slot:1,generation:1},row(1,2,7,0));
    take_reduction_work1194();let census=cfmd_allocator::KernelAllocationCensus::snapshot();let patched=ReductionJunctionSupport1196::patch(&spec,&cut,&next,&roles,&old,&atoms).unwrap();let after=cfmd_allocator::KernelAllocationCensus::snapshot();let work=take_reduction_work1194();
    assert_eq!(*patched,reduction_contract_role1194(&spec,&cut,&next,&atoms).unwrap());assert_eq!(patched.rows[0].class[3],2*n as i64);assert_eq!(old.rows[0].class[3],n as i64);
    assert_eq!(work.junction_posting_visits1197,1);assert_eq!(work.junction_cohort_evals1197,4);assert_eq!(work.junction_local_class_events1197,2);assert_eq!(work.junction_affected_cohorts1197,2);assert_eq!(work.output_changes,1);
    println!("CONT1197_JUNCTION_COHORT_FANOUT_N4096 n={n} work={work:?} persistent_requested={} metadata_requested={} native_requested={} PASS",after.persistent.requested_bytes-census.persistent.requested_bytes,after.metadata.requested_bytes-census.metadata.requested_bytes,after.native.requested_bytes-census.native.requested_bytes);
}

#[cfg(test)]
#[test]
fn cont1196_junction_nonfinite_and_component(){
    let atoms=ProductAtoms1142::default();
    let class=|x:i64,y:i64,group:i64,raw:i64,value:f64|{let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.extend([1,x,y,group,raw,ProductWord1142::F64.encode(&Value::F64Bits(value.to_bits())).unwrap()]);Arc::new(class)};
    let make=|axis:usize,rows:Vec<ProductClass1128>|{let mut builder=PayloadRoleBuilder1190::default();for (i,row) in rows.into_iter().enumerate(){builder.push_shared(0,PayloadHandle1130{slot:axis*32+i,generation:1},row);}Arc::new(builder.finish(false))};
    let roles=vec![make(0,vec![class(1,0,0,10,1.)]),make(1,vec![class(1,2,7,20,1.)]),make(2,vec![class(0,2,0,30,1.),class(0,3,0,31,f64::NAN)])];
    let cut=Arc::new(ReductionCut1171{start:0,end:3,gate:(0,0),edges:vec![((0,1),(1,1)),((1,2),(2,2))],hidden:vec![false;3],keys:vec![(1,3)],raw:vec![(1,3),(2,4)],result:ReductionResult1174::Sum((2,5))});
    let spec=StructuralRole1134{kind:StructuralRoleKind1134::Reduction1171{cut:Arc::clone(&cut)},width:5,optional:true,predicates:vec![],atom_predicates:vec![],order_predicates:vec![]};
    let old=Arc::new(structural_reduction1171(&spec,&roles,&atoms).unwrap());assert_eq!(*old,reduction_contract_role1194(&spec,&cut,&roles,&atoms).unwrap());
    let mut next=roles.clone();next[1]=make(1,vec![class(1,3,7,20,1.)]);assert!(matches!(ReductionJunctionSupport1196::patch(&spec,&cut,&next,&roles,&old,&atoms),Err(kernel_query::RelQueryError::Aggregate(kernel_aggregate::AggregateError::NonFiniteInput))));
    next[2]=make(2,vec![class(0,2,0,30,1.),class(0,3,0,32,0.5)]);let fixed=ReductionJunctionSupport1196::patch(&spec,&cut,&next,&roles,&old,&atoms).unwrap();assert_eq!(*fixed,reduction_contract_role1194(&spec,&cut,&next,&atoms).unwrap());assert_eq!(*old,reduction_contract_role1194(&spec,&cut,&roles,&atoms).unwrap());
    // Disconnect role 2; its scalar message must be multiplied into each
    // output group, and an empty component suppresses the complete join.
    let mut disconnected=(*cut).clone();disconnected.edges.pop();let disconnected=Arc::new(disconnected);let mut spec2=spec.clone();spec2.kind=StructuralRoleKind1134::Reduction1171{cut:Arc::clone(&disconnected)};
    let old2=Arc::new(structural_reduction1171(&spec2,&next,&atoms).unwrap());assert!(matches!(&old2.reduction1194,Some(ReductionState1195::Junction(_))));assert_eq!(*old2,reduction_contract_role1194(&spec2,&disconnected,&next,&atoms).unwrap());
    let mut empty=next.clone();empty[2]=make(2,vec![]);let patched=ReductionJunctionSupport1196::patch(&spec2,&disconnected,&empty,&next,&old2,&atoms).unwrap();assert_eq!(*patched,reduction_contract_role1194(&spec2,&disconnected,&empty,&atoms).unwrap());let restored=ReductionJunctionSupport1196::patch(&spec2,&disconnected,&next,&empty,&patched,&atoms).unwrap();assert_eq!(*restored,*old2);
    println!("CONT1196_JUNCTION_NONFINITE_COMPONENT PASS");
}

#[cfg(test)]
#[test]
fn cont1197_cohort_witness_sum_n4096(){
    let n=4096usize;let atoms=ProductAtoms1142::default();
    let row=|x:i64,y:i64,group:i64,raw:i64,value:f64|{let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.extend([1,x,y,group,raw,ProductWord1142::F64.encode(&Value::F64Bits(value.to_bits())).unwrap()]);Arc::new(class)};
    let make=|axis:usize,rows:Vec<ProductClass1128>|{let mut b=PayloadRoleBuilder1190::default();for (i,class) in rows.into_iter().enumerate(){b.push_shared(0,PayloadHandle1130{slot:axis*n+i,generation:1},class);}Arc::new(b.finish(false))};
    let left=make(0,vec![row(1,0,0,0,1.)]);let middle=make(1,(0..n).map(|i|row(1,2,7,i as i64,[1e16,1.,-1e16,2.][i%4])).collect());let right=make(2,vec![row(0,2,0,0,1.),row(0,3,0,1,1.)]);
    let roles=vec![left,middle,right];let mut checks=0;
    for result in [ReductionResult1174::Count,ReductionResult1174::Sum((1,5)),ReductionResult1174::Quotient]{
        let cut=Arc::new(ReductionCut1171{start:0,end:3,gate:(0,0),edges:vec![((0,1),(1,1)),((1,2),(2,2))],hidden:vec![false;3],keys:vec![(1,3)],raw:vec![(1,3),(1,4)],result});
        let spec=StructuralRole1134{kind:StructuralRoleKind1134::Reduction1171{cut:Arc::clone(&cut)},width:4+usize::from(result!=ReductionResult1174::Quotient),optional:false,predicates:vec![],atom_predicates:vec![],order_predicates:vec![]};
        let old=Arc::new(structural_reduction1171(&spec,&roles,&atoms).unwrap());assert_eq!(*old,reduction_contract_role1194(&spec,&cut,&roles,&atoms).unwrap());assert_eq!(old.rows[0].class[3],0);checks+=1;
        let mut next=roles.clone();let middle=Arc::make_mut(&mut next[1]);let first=middle.remove_at1189(0).unwrap();middle.push_shared(first.branch,first.handle,first.class);let second=middle.remove_at1189(0).unwrap();middle.push_shared(second.branch,second.handle,row(1,3,7,99999,0.5));
        let right=Arc::make_mut(&mut next[2]);right.push_shared(0,PayloadHandle1130{slot:3*n,generation:1},row(0,2,0,0,1.));
        take_reduction_work1194();let patched=ReductionJunctionSupport1196::patch(&spec,&cut,&next,&roles,&old,&atoms).unwrap();let work=take_reduction_work1194();assert_eq!(work.full_builds,0);assert!(work.junction_cohort_evals1197<=8&&work.junction_local_class_events1197<=10&&work.junction_posting_visits1197<=2,"{work:?}");
        assert_eq!(*patched,reduction_contract_role1194(&spec,&cut,&next,&atoms).unwrap());assert_eq!(patched.rows[0].class[3],2);assert_eq!(old.rows[0].class[3],0);checks+=1;
        let restored=ReductionJunctionSupport1196::patch(&spec,&cut,&roles,&next,&patched,&atoms).unwrap();assert_eq!(*restored,*old);checks+=1;
    }
    println!("CONT1197_COHORT_WITNESS_SUM_N4096 n={n} checks={checks} PASS");
}

#[cfg(test)]
#[test]
fn cont1197_cohort_same_annotation_n4096(){
    let n=4096usize;let atoms=ProductAtoms1142::default();
    let row=|x:i64,y:i64,g:i64,raw:i64|{let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.extend([1,x,y,g,raw]);Arc::new(class)};
    let make=|axis:usize,rows:Vec<ProductClass1128>|{let mut b=PayloadRoleBuilder1190::default();for (i,class) in rows.into_iter().enumerate(){b.push_shared(0,PayloadHandle1130{slot:axis*n+i,generation:1},class);}Arc::new(b.finish(false))};
    let roles=vec![make(0,vec![row(1,0,0,0)]),make(1,(0..n).map(|i|row(1,2,7,i as i64)).collect()),make(2,vec![row(0,2,0,0)])];
    let cut=Arc::new(ReductionCut1171{start:0,end:3,gate:(0,0),edges:vec![((0,1),(1,1)),((1,2),(2,2))],hidden:vec![false;3],keys:vec![(1,3)],raw:vec![(1,3),(1,4)],result:ReductionResult1174::Count});
    let spec=StructuralRole1134{kind:StructuralRoleKind1134::Reduction1171{cut:Arc::clone(&cut)},width:5,optional:false,predicates:vec![],atom_predicates:vec![],order_predicates:vec![]};
    let old=Arc::new(structural_reduction1171(&spec,&roles,&atoms).unwrap());let mut next=roles.clone();let r=Arc::make_mut(&mut next[1]);let previous=r.remove_at1189(n-1).unwrap();r.push_shared(previous.branch,previous.handle,row(1,2,7,99999));
    take_reduction_work1194();let patched=ReductionJunctionSupport1196::patch(&spec,&cut,&next,&roles,&old,&atoms).unwrap();let work=take_reduction_work1194();assert_eq!(work.junction_cohort_evals1197,0);assert_eq!(work.junction_local_class_events1197,2);assert_eq!(work.output_changes,0);assert_eq!(*patched,*old);assert_eq!(*patched,reduction_contract_role1194(&spec,&cut,&next,&atoms).unwrap());
    let (Some(ReductionState1195::Junction(a)),Some(ReductionState1195::Junction(b)))=(&old.reduction1194,&patched.reduction1194)else{panic!("junction")};assert!(a.nodes[1].messages.shares_root_with(&b.nodes[1].messages));assert!(!a.nodes[1].cohorts.shares_root_with(&b.nodes[1].cohorts));
    let mut next2=next.clone();let r=Arc::make_mut(&mut next2[1]);r.remove_at1189(n-1).unwrap();let p2=ReductionJunctionSupport1196::patch(&spec,&cut,&next2,&next,&patched,&atoms).unwrap();assert_eq!(*p2,reduction_contract_role1194(&spec,&cut,&next2,&atoms).unwrap());assert_eq!(p2.rows[0].class[4],n as i64-1);assert_eq!(old.rows[0].class[4],n as i64);
    // Adding multiplicity of a nonfirst class changes mass but not its first support.
    let mut next3=roles.clone();Arc::make_mut(&mut next3[1]).push_shared(0,PayloadHandle1130{slot:4*n,generation:1},row(1,2,7,1));let p3=ReductionJunctionSupport1196::patch(&spec,&cut,&next3,&roles,&old,&atoms).unwrap();assert_eq!(*p3,reduction_contract_role1194(&spec,&cut,&next3,&atoms).unwrap());let Some(ReductionState1195::Junction(c))=&p3.reduction1194 else{panic!("junction")};
    let firsts=|state:&ReductionJunctionSupport1196|match &state.nodes[1].cohorts.entry_at_rank1189(0).unwrap().1.firsts{Some(JunctionSmallSet1197::Many(s))=>s.clone(),_=>panic!("many classes")};assert!(firsts(a).shares_root_with(&firsts(c)));
    println!("CONT1197_COHORT_SAME_ANNOTATION_N4096 n={n} local_events={} evaluations={} messages_reused=1 witness_root_reused=1 PASS",work.junction_local_class_events1197,work.junction_cohort_evals1197);
}

#[cfg(test)]
#[test]
fn cont1197_distinct_cohort_fanout_n4096(){
    let n=4096usize;let atoms=ProductAtoms1142::default();
    let row=|x:i64,y:i64,g:i64|{let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.extend([1,x,y,g]);Arc::new(class)};
    let make=|axis:usize,rows:Vec<ProductClass1128>|{let mut b=PayloadRoleBuilder1190::default();for (i,class) in rows.into_iter().enumerate(){b.push_shared(0,PayloadHandle1130{slot:axis*n+i,generation:1},class);}Arc::new(b.finish(false))};
    let roles=vec![make(0,vec![row(1,0,0)]),make(1,(0..n).map(|i|row(1,i as i64,7)).collect()),make(2,(0..n).map(|i|row(0,i as i64,0)).collect())];
    let cut=Arc::new(ReductionCut1171{start:0,end:3,gate:(0,0),edges:vec![((0,1),(1,1)),((1,2),(2,2))],hidden:vec![false;3],keys:vec![(1,3)],raw:vec![(1,3)],result:ReductionResult1174::Count});
    let spec=StructuralRole1134{kind:StructuralRoleKind1134::Reduction1171{cut:Arc::clone(&cut)},width:4,optional:false,predicates:vec![],atom_predicates:vec![],order_predicates:vec![]};
    let old=Arc::new(structural_reduction1171(&spec,&roles,&atoms).unwrap());let mut next=roles.clone();Arc::make_mut(&mut next[0]).push_shared(0,PayloadHandle1130{slot:4*n,generation:1},row(1,0,0));
    take_reduction_work1194();let census=cfmd_allocator::KernelAllocationCensus::snapshot();let patched=ReductionJunctionSupport1196::patch(&spec,&cut,&next,&roles,&old,&atoms).unwrap();let after=cfmd_allocator::KernelAllocationCensus::snapshot();let work=take_reduction_work1194();assert_eq!(patched.rows[0].class[3],2*n as i64);assert_eq!(*patched,reduction_contract_role1194(&spec,&cut,&next,&atoms).unwrap());assert_eq!(work.junction_cohort_evals1197,2);assert_eq!(work.junction_posting_visits1197,0);assert_eq!(work.junction_residual_evals1198,2);assert_eq!(work.junction_residual_postings1198,1);assert_eq!(work.output_changes,1);
    let (Some(ReductionState1195::Junction(a)),Some(ReductionState1195::Junction(b)))=(&old.reduction1194,&patched.reduction1194)else{panic!("junction")};let root=a.plan.root;let a=&a.nodes[root];let b=&b.nodes[root];assert_eq!(a.residuals.len(),1);assert!(a.residuals.shares_root_with(&b.residuals));
    println!("CONT1198_DISTINCT_COHORT_FANOUT_N4096 n={n} work={work:?} persistent_requested={} metadata_requested={} native_requested={} residual_root_reused=1 PASS",after.persistent.requested_bytes-census.persistent.requested_bytes,after.metadata.requested_bytes-census.metadata.requested_bytes,after.native.requested_bytes-census.native.requested_bytes);
}

#[cfg(test)]
#[test]
fn cont1197_cohort_nonfinite_count_transition(){
    let atoms=ProductAtoms1142::default();
    let row=|x:i64,y:i64,g:i64,raw:i64,value:f64|{let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.extend([1,x,y,g,raw,ProductWord1142::F64.encode(&Value::F64Bits(value.to_bits())).unwrap()]);Arc::new(class)};
    let make=|axis:usize,rows:Vec<ProductClass1128>|{let mut b=PayloadRoleBuilder1190::default();for (i,class) in rows.into_iter().enumerate(){b.push_shared(0,PayloadHandle1130{slot:axis*32+i,generation:1},class);}Arc::new(b.finish(false))};
    let roles=vec![make(0,vec![row(1,0,0,0,1.)]),make(1,vec![row(1,2,7,0,1.),row(1,3,7,1,2.),row(1,3,7,2,f64::NAN),row(1,3,7,3,f64::INFINITY)]),make(2,vec![row(0,2,0,0,1.)])];
    let cut=Arc::new(ReductionCut1171{start:0,end:3,gate:(0,0),edges:vec![((0,1),(1,1)),((1,2),(2,2))],hidden:vec![false;3],keys:vec![(1,3)],raw:vec![(1,3)],result:ReductionResult1174::Sum((1,5))});
    let spec=StructuralRole1134{kind:StructuralRoleKind1134::Reduction1171{cut:Arc::clone(&cut)},width:4,optional:false,predicates:vec![],atom_predicates:vec![],order_predicates:vec![]};
    let old=Arc::new(structural_reduction1171(&spec,&roles,&atoms).unwrap());assert_eq!(*old,reduction_contract_role1194(&spec,&cut,&roles,&atoms).unwrap());
    let mut next=roles.clone();let r=Arc::make_mut(&mut next[1]);let before=r.remove_at1189(2).unwrap();r.insert_at1189(2,before.branch,before.handle,row(1,3,7,2,0.));
    take_reduction_work1194();let patched=ReductionJunctionSupport1196::patch(&spec,&cut,&next,&roles,&old,&atoms).unwrap();let work=take_reduction_work1194();assert_eq!(work.junction_cohort_evals1197,0);assert_eq!(*patched,*old);
    let mut matching=next.clone();Arc::make_mut(&mut matching[2]).push_shared(0,PayloadHandle1130{slot:65,generation:1},row(0,3,0,1,1.));
    assert!(matches!(ReductionJunctionSupport1196::patch(&spec,&cut,&matching,&next,&patched,&atoms),Err(kernel_query::RelQueryError::Aggregate(kernel_aggregate::AggregateError::NonFiniteInput))));
    let r=Arc::make_mut(&mut matching[1]);let before=r.remove_at1189(3).unwrap();r.insert_at1189(3,before.branch,before.handle,row(1,3,7,3,0.));
    let fixed=ReductionJunctionSupport1196::patch(&spec,&cut,&matching,&next,&patched,&atoms).unwrap();assert_eq!(*fixed,reduction_contract_role1194(&spec,&cut,&matching,&atoms).unwrap());assert_eq!(fixed.rows[0].class[3],ProductWord1142::F64.encode(&Value::F64Bits(3f64.to_bits())).unwrap());assert_eq!(*old,reduction_contract_role1194(&spec,&cut,&roles,&atoms).unwrap());
    println!("CONT1197_COHORT_NONFINITE_COUNT_TRANSITION PASS");
}

#[cfg(test)]
#[test]
fn cont1198_residual_transition_oracle(){
    let atoms=ProductAtoms1142::default();
    let row=|x:i64,y:i64,g:i64,raw:i64,v:f64|{let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.extend([1,x,y,g,raw,ProductWord1142::F64.encode(&Value::F64Bits(v.to_bits())).unwrap()]);Arc::new(class)};
    let make=|axis:usize,rows:Vec<ProductClass1128>|{let mut b=PayloadRoleBuilder1190::default();for (i,class) in rows.into_iter().enumerate(){b.push_shared(0,PayloadHandle1130{slot:axis*100+i,generation:1},class);}Arc::new(b.finish(false))};
    let original=vec![make(0,vec![row(1,0,0,10,1.),row(2,0,0,11,2.)]),make(1,(0..12).map(|i|row(1+i/6,i,7+i%2,i,[1e16,1.,-1e16,2.][i as usize%4])).collect()),make(2,(0..12).map(|i|row(0,i,0,i,0.5+i as f64)).collect())];
    let mut checks=0;
    for result in [ReductionResult1174::Count,ReductionResult1174::Sum((0,5)),ReductionResult1174::Sum((1,5)),ReductionResult1174::Sum((2,5)),ReductionResult1174::Quotient]{
        let cut=Arc::new(ReductionCut1171{start:0,end:3,gate:(0,0),edges:vec![((0,1),(1,1)),((1,2),(2,2))],hidden:vec![false;3],keys:vec![(1,3)],raw:vec![(1,3),(0,4),(1,4),(2,4)],result});
        let spec=StructuralRole1134{kind:StructuralRoleKind1134::Reduction1171{cut:Arc::clone(&cut)},width:6+usize::from(result!=ReductionResult1174::Quotient),optional:true,predicates:vec![],atom_predicates:vec![],order_predicates:vec![]};
        let old=Arc::new(structural_reduction1171(&spec,&original,&atoms).unwrap());let Some(ReductionState1195::Junction(state))=&old.reduction1194 else{panic!("junction")};let root=state.plan.root;assert_eq!(state.nodes[root].residuals.len(),4);assert_eq!(*old,reduction_contract_role1194(&spec,&cut,&original,&atoms).unwrap());checks+=1;
        let mut current=original.clone();let mut published=old.clone();
        for step in 0..7{
            let mut next=current.clone();match step{
                0=>{Arc::make_mut(&mut next[0]).push_shared(0,PayloadHandle1130{slot:400,generation:1},row(1,0,0,12,3.));},
                1=>{let r=Arc::make_mut(&mut next[0]);r.remove_at1189(0).unwrap();},
                2=>{next[0]=make(0,vec![]);},
                3=>{let r=Arc::make_mut(&mut next[1]);let before=r.remove_at1189(0).unwrap();r.push_shared(before.branch,before.handle,row(2,12,8,99,4.));next[2]=make(2,vec![row(0,12,0,100,2.)]);},
                4=>{next[0]=original[0].clone();},
                5=>{next[1]=original[1].clone();next[2]=original[2].clone();let r=Arc::make_mut(&mut next[2]);let before=r.remove_at1189(0).unwrap();r.push_shared(before.branch,before.handle,row(0,0,0,100,0.25));},
                _=>{next=original.clone();}
            }
            let patched=ReductionJunctionSupport1196::patch(&spec,&cut,&next,&current,&published,&atoms).unwrap();assert_eq!(*patched,reduction_contract_role1194(&spec,&cut,&next,&atoms).unwrap(),"step={step} result={result:?}");assert_eq!(*old,reduction_contract_role1194(&spec,&cut,&original,&atoms).unwrap());checks+=2;current=next;published=patched;
        }
        assert_eq!(*published,*old);
    }
    println!("CONT1198_RESIDUAL_TRANSITION checks={checks} PASS");
}

#[cfg(test)]
#[test]
fn cont1198_oriented_cross_fanout_n4096(){
    let n=4096usize;let half=n/2;let atoms=ProductAtoms1142::default();
    let row=|x:i64,y:i64,g:i64,raw:i64,v:f64|{let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.extend([1,x,y,g,raw,ProductWord1142::F64.encode(&Value::F64Bits(v.to_bits())).unwrap()]);Arc::new(class)};
    let make=|axis:usize,rows:Vec<ProductClass1128>|{let mut b=PayloadRoleBuilder1190::default();for (i,class) in rows.into_iter().enumerate(){b.push_shared(0,PayloadHandle1130{slot:axis*n+i,generation:1},class);}Arc::new(b.finish(false))};
    let roles=vec![make(0,(0..=half).map(|i|row(i as i64,0,0,i as i64,1.)).collect()),make(1,(0..n).map(|i|if i<=half{row(0,i as i64,7,i as i64,[1e16,1.,-1e16,2.][i%4])}else{row((i-half) as i64,0,7,i as i64,1.)}).collect()),make(2,(0..=half).map(|i|row(0,i as i64,0,i as i64,2.)).collect())];
    let mut checks=0;
    for result in [ReductionResult1174::Count,ReductionResult1174::Sum((0,5)),ReductionResult1174::Sum((1,5)),ReductionResult1174::Sum((2,5)),ReductionResult1174::Quotient]{
        let cut=Arc::new(ReductionCut1171{start:0,end:3,gate:(0,0),edges:vec![((0,1),(1,1)),((1,2),(2,2))],hidden:vec![false;3],keys:vec![(1,3)],raw:vec![(1,3),(0,4),(1,4),(2,4)],result});
        let spec=StructuralRole1134{kind:StructuralRoleKind1134::Reduction1171{cut:Arc::clone(&cut)},width:6+usize::from(result!=ReductionResult1174::Quotient),optional:false,predicates:vec![],atom_predicates:vec![],order_predicates:vec![]};
        let old=Arc::new(structural_reduction1171(&spec,&roles,&atoms).unwrap());let Some(ReductionState1195::Junction(state))=&old.reduction1194 else{panic!("junction")};let root=state.plan.root;assert_eq!(state.nodes[root].residuals.len(),3);assert_eq!(*old,reduction_contract_role1194(&spec,&cut,&roles,&atoms).unwrap());checks+=1;
        let mut current=roles.clone();let mut published=old.clone();
        for (step,axis) in [0,2,0,2].into_iter().enumerate(){
            let mut next=current.clone();let r=Arc::make_mut(&mut next[axis]);
            if step<2{r.push_shared(0,PayloadHandle1130{slot:4*n+axis,generation:1},row(0,0,0,90000+axis as i64,3.));}else{r.remove_at1189(0).unwrap();}
            take_reduction_work1194();let census=cfmd_allocator::KernelAllocationCensus::snapshot();let patched=ReductionJunctionSupport1196::patch(&spec,&cut,&next,&current,&published,&atoms).unwrap();let after=cfmd_allocator::KernelAllocationCensus::snapshot();let work=take_reduction_work1194();
            assert_eq!(work.full_builds,0);assert!(work.junction_cohort_evals1197<=6&&work.junction_posting_visits1197<=1&&work.junction_residual_evals1198<=4&&work.junction_residual_postings1198<=2,"{work:?}");
            assert_eq!(*patched,reduction_contract_role1194(&spec,&cut,&next,&atoms).unwrap(),"step={step} result={result:?}");assert_eq!(*old,reduction_contract_role1194(&spec,&cut,&roles,&atoms).unwrap());checks+=2;
            if result==ReductionResult1174::Count{println!("CONT1198_ORIENTED_FANOUT_N4096 n={n} axis={axis} step={step} work={work:?} persistent_requested={} metadata_requested={} native_requested={} PASS",after.persistent.requested_bytes-census.persistent.requested_bytes,after.metadata.requested_bytes-census.metadata.requested_bytes,after.native.requested_bytes-census.native.requested_bytes);}
            current=next;published=patched;
        }
        let restored=ReductionJunctionSupport1196::patch(&spec,&cut,&roles,&current,&published,&atoms).unwrap();assert_eq!(*restored,*old);checks+=1;
    }
    println!("CONT1198_ORIENTED_FANOUT_CHECKS checks={checks} PASS");
}

#[cfg(test)]
#[test]
fn cont1198_residual_nonfinite_dormant(){
    let atoms=ProductAtoms1142::default();
    let row=|x:i64,y:i64,g:i64,v:f64|{let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.extend([1,x,y,g,ProductWord1142::F64.encode(&Value::F64Bits(v.to_bits())).unwrap()]);Arc::new(class)};
    let make=|axis:usize,rows:Vec<ProductClass1128>|{let mut b=PayloadRoleBuilder1190::default();for (i,class) in rows.into_iter().enumerate(){b.push_shared(0,PayloadHandle1130{slot:axis*100+i,generation:1},class);}Arc::new(b.finish(false))};
    let roles=vec![make(0,vec![]),make(1,(0..8).map(|i|row(1,i,7,if i==0{f64::NAN}else{1.})).collect()),make(2,(0..8).map(|i|row(0,i,0,1.)).collect())];
    let cut=Arc::new(ReductionCut1171{start:0,end:3,gate:(0,0),edges:vec![((0,1),(1,1)),((1,2),(2,2))],hidden:vec![false;3],keys:vec![(1,3)],raw:vec![(1,3)],result:ReductionResult1174::Sum((1,4))});
    let spec=StructuralRole1134{kind:StructuralRoleKind1134::Reduction1171{cut:Arc::clone(&cut)},width:4,optional:false,predicates:vec![],atom_predicates:vec![],order_predicates:vec![]};
    let old=Arc::new(structural_reduction1171(&spec,&roles,&atoms).unwrap());assert_eq!(*old,reduction_contract_role1194(&spec,&cut,&roles,&atoms).unwrap());
    let mut next=roles.clone();next[0]=make(0,vec![row(1,0,0,1.)]);assert!(matches!(ReductionJunctionSupport1196::patch(&spec,&cut,&next,&roles,&old,&atoms),Err(kernel_query::RelQueryError::Aggregate(kernel_aggregate::AggregateError::NonFiniteInput))));
    let r=Arc::make_mut(&mut next[1]);let before=r.remove_at1189(0).unwrap();r.insert_at1189(0,before.branch,before.handle,row(1,0,7,2.));
    let patched=ReductionJunctionSupport1196::patch(&spec,&cut,&next,&roles,&old,&atoms).unwrap();assert_eq!(*patched,reduction_contract_role1194(&spec,&cut,&next,&atoms).unwrap());assert_eq!(patched.rows[0].class[3],ProductWord1142::F64.encode(&Value::F64Bits(9f64.to_bits())).unwrap());assert_eq!(*old,reduction_contract_role1194(&spec,&cut,&roles,&atoms).unwrap());
    println!("CONT1198_RESIDUAL_NONFINITE_DORMANT PASS");
}

#[cfg(test)]
fn verify_orientation1199(role:&PayloadRole1130)->(usize,usize,usize){
    let Some(ReductionState1195::Junction(state))=&role.reduction1194 else{panic!("junction")};let root=state.plan.root;let node=&state.nodes[root];let k=node.cohorts.len();
    assert!(k<=node.epoch.saturating_mul(2));assert!(k.saturating_mul(2)>=node.epoch||k==0&&node.epoch==1);
    let t=JunctionNode1196::threshold(node.epoch,node.children.len());let mut heavy=0;let mut oriented=0;
    for (i,child) in node.children.iter().enumerate(){let pivot=child.heavy.as_ref().unwrap();let mut degree=BTreeMap::new();let mut total=0;
        for (is_oriented,index) in [(false,&child.direct),(true,&pivot.oriented)]{for (key,set) in index{*degree.entry(key.clone()).or_insert(0usize)+=set.len();total+=set.len();if is_oriented{oriented+=set.len();}
            for member in set.iter(){let cohort=node.cohorts.get(member.as_slice()).unwrap();assert_eq!(cohort.route.contains(i),is_oriented);assert_eq!(ReductionJunctionPlan1196::key(&state.plan.incoming[root][i],member).as_slice(),key.as_slice());assert_eq!(cohort.route,JunctionNode1196::route_for(&node.children,&state.plan,root,member));}
        }}
        assert_eq!(total,k);for (key,d) in &degree{if pivot.heavy.get(key.as_slice()).is_some(){assert!(*d>t/2);}else{assert!(*d<=t);}}
        for (key,_) in &pivot.heavy{assert!(degree.contains_key(key));heavy+=1;}
    }
    let mut expected=BTreeMap::<ReductionKey1171,BTreeSet<usize>>::new();
    for (key,cohort) in &node.cohorts{if !cohort.route.is_empty(){let residual=JunctionNode1196::residual_key(&state.plan,root,&cohort.route,key);expected.entry(residual).or_default().extend(cohort.route.iter());}}
    assert!(node.residuals.len()<=expected.len()&&expected.len()<=k);
    for (key,_) in &node.residuals{let route=expected.get(key.as_slice()).expect("residual without local support");let parts=JunctionNode1196::residual_parts(&state.plan,root,key).collect::<Vec<_>>();assert_eq!(parts.iter().map(|(i,_)|*i).collect::<BTreeSet<_>>(),*route);
        for (i,prefix) in parts{let postings=node.children[i].heavy.as_ref().unwrap().postings.get(prefix).expect("missing residual reverse posting");assert_eq!(postings.iter().filter(|k|k.as_slice()==key.as_slice()).count(),1);}}
    for (i,child) in node.children.iter().enumerate(){for (prefix,postings) in &child.heavy.as_ref().unwrap().postings{for key in postings.iter(){assert!(node.residuals.get(key.as_slice()).is_some());assert!(JunctionNode1196::residual_parts(&state.plan,root,key).any(|(axis,part)|axis==i&&part==prefix.as_slice()));}}}
    (node.epoch,heavy,oriented)
}

#[cfg(test)]
#[test]
fn cont1199_dynamic_orientation_n4096(){
    let n=4096usize;let atoms=ProductAtoms1142::default();
    let row=|x:i64,y:i64,g:i64,raw:i64,v:f64|{let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.extend([1,x,y,g,raw,ProductWord1142::F64.encode(&Value::F64Bits(v.to_bits())).unwrap()]);Arc::new(class)};
    let make=|axis:usize,rows:Vec<ProductClass1128>|{let mut b=PayloadRoleBuilder1190::default();for (i,class) in rows.into_iter().enumerate(){b.push_shared(0,PayloadHandle1130{slot:axis*(n+1)+i,generation:1},class);}Arc::new(b.finish(false))};
    let center=|dx:usize,dy:usize|make(1,(0..n).map(|i|row(if i<dx{0}else{(i+1) as i64},if dy>0&&(i==0||(i>=n/2&&i<n/2+dy-1)){0}else{(i+1) as i64},7,i as i64,[1e16,-1e16,1.,2.][i%4])).collect());
    let roles=vec![make(0,(0..=n).map(|i|row(i as i64,0,0,i as i64,1.)).collect()),center(64,64),make(2,(0..=n).map(|i|row(0,i as i64,0,i as i64,2.)).collect())];
    let mut checks=0;let mut swaps=0;
    for result in [ReductionResult1174::Count,ReductionResult1174::Sum((0,5)),ReductionResult1174::Sum((1,5)),ReductionResult1174::Sum((2,5)),ReductionResult1174::Quotient]{
        let cut=Arc::new(ReductionCut1171{start:0,end:3,gate:(0,0),edges:vec![((0,1),(1,1)),((1,2),(2,2))],hidden:vec![false;3],keys:vec![(1,3)],raw:vec![(1,3),(0,4),(1,4),(2,4)],result});
        let spec=StructuralRole1134{kind:StructuralRoleKind1134::Reduction1171{cut:Arc::clone(&cut)},width:6+usize::from(result!=ReductionResult1174::Quotient),optional:false,predicates:vec![],atom_predicates:vec![],order_predicates:vec![]};
        let old=Arc::new(structural_reduction1171(&spec,&roles,&atoms).unwrap());assert_eq!(verify_orientation1199(&old),(n,0,0));assert_eq!(*old,reduction_contract_role1194(&spec,&cut,&roles,&atoms).unwrap());checks+=1;
        let mut current=roles.clone();let mut published=old.clone();
        for (step,(dx,dy,promote,demote,heavy)) in [(65,64,1,0,1),(64,64,0,0,1),(64,65,1,0,2),(33,64,0,0,2),(32,64,0,1,1),(32,32,0,1,0),(65,65,2,0,2),(64,64,0,0,2)].into_iter().enumerate(){
            let mut next=current.clone();next[1]=center(dx,dy);if step==0||step==4{let r=Arc::make_mut(&mut next[0]);r.push_shared(0,PayloadHandle1130{slot:10*n+step,generation:1},row(0,0,0,100000+step as i64,3.));}
            take_reduction_work1194();let patched=ReductionJunctionSupport1196::patch(&spec,&cut,&next,&current,&published,&atoms).unwrap();let work=take_reduction_work1194();
            assert_eq!(work.full_builds,0);assert_eq!(work.junction_epoch_changes1199,0);assert_eq!((work.junction_promotions1199,work.junction_demotions1199),(promote,demote),"step={step} {work:?}");assert_eq!(verify_orientation1199(&patched).1,heavy);assert_eq!(*patched,reduction_contract_role1194(&spec,&cut,&next,&atoms).unwrap(),"step={step} {result:?}");assert_eq!(*old,reduction_contract_role1194(&spec,&cut,&roles,&atoms).unwrap());checks+=2;swaps+=work.junction_pivot_swaps1199;
            if result==ReductionResult1174::Count{println!("CONT1199_DYNAMIC_TRANSITION_N4096 step={step} dx={dx} dy={dy} work={work:?}");}
            current=next;published=patched;
        }
        // Both keys remain heavy at degree 64. A pure child edit does not reorient or scan all members.
        for axis in [0,2,0,2]{let mut next=current.clone();let r=Arc::make_mut(&mut next[axis]);r.push_shared(0,PayloadHandle1130{slot:20*n+r.rows.len(),generation:1},row(0,0,0,200000+r.rows.len() as i64,0.5));take_reduction_work1194();let patched=ReductionJunctionSupport1196::patch(&spec,&cut,&next,&current,&published,&atoms).unwrap();let work=take_reduction_work1194();assert_eq!(work.junction_degree_checks1199,0);assert_eq!(work.junction_route_moves1199,0);assert!(work.junction_posting_visits1197<=1&&work.junction_cohort_evals1197<=6,"{work:?}");assert_eq!(*patched,reduction_contract_role1194(&spec,&cut,&next,&atoms).unwrap());checks+=1;current=next;published=patched;}
    }
    assert!(swaps>0);println!("CONT1199_DYNAMIC_ORIENTATION_N4096 checks={checks} pivot_swaps={swaps} PASS");
}

#[cfg(test)]
#[test]
fn cont1199_epoch_growth_shrink_n4096(){
    let n=4096usize;let atoms=ProductAtoms1142::default();let row=|x:i64,y:i64,g:i64|{let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.extend([1,x,y,g]);Arc::new(class)};
    let make=|axis:usize,rows:Vec<ProductClass1128>|{let mut b=PayloadRoleBuilder1190::default();for (i,class) in rows.into_iter().enumerate(){b.push_shared(0,PayloadHandle1130{slot:axis*(n+1)+i,generation:1},class);}Arc::new(b.finish(false))};
    let center=|size:usize|make(1,(0..size).map(|i|row(if i<5{0}else{(i+1) as i64},if i>=16{0}else{(i+1) as i64},7)).collect());
    let roles=vec![make(0,(0..=n).map(|i|row(i as i64,0,0)).collect()),center(16),make(2,(0..=n).map(|i|row(0,i as i64,0)).collect())];
    let cut=Arc::new(ReductionCut1171{start:0,end:3,gate:(0,0),edges:vec![((0,1),(1,1)),((1,2),(2,2))],hidden:vec![false;3],keys:vec![(1,3)],raw:vec![(1,3)],result:ReductionResult1174::Count});
    let spec=StructuralRole1134{kind:StructuralRoleKind1134::Reduction1171{cut:Arc::clone(&cut)},width:4,optional:false,predicates:vec![],atom_predicates:vec![],order_predicates:vec![]};
    let old=Arc::new(structural_reduction1171(&spec,&roles,&atoms).unwrap());assert_eq!(verify_orientation1199(&old),(16,1,5));let mut current=roles.clone();let mut published=old.clone();let mut checks=0;
    for size in [n,2048,2047,16,0,1,16,n,16]{let mut next=current.clone();next[1]=center(size);take_reduction_work1194();let patched=ReductionJunctionSupport1196::patch(&spec,&cut,&next,&current,&published,&atoms).unwrap();let work=take_reduction_work1194();let (epoch,heavy,oriented)=verify_orientation1199(&patched);assert_eq!(work.full_builds,0);assert_eq!(*patched,reduction_contract_role1194(&spec,&cut,&next,&atoms).unwrap());assert_eq!(*old,reduction_contract_role1194(&spec,&cut,&roles,&atoms).unwrap());checks+=2;println!("CONT1199_EPOCH size={size} epoch={epoch} heavy={heavy} oriented={oriented} work={work:?}");current=next;published=patched;}
    println!("CONT1199_EPOCH_N4096 checks={checks} PASS");
}

#[cfg(test)]
#[test]
fn cont1199_charged_point_growth_n4096(){
    let n=4096usize;let atoms=ProductAtoms1142::default();let row=|x:i64,y:i64,g:i64|{let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.extend([1,x,y,g]);Arc::new(class)};
    let make=|axis:usize,rows:Vec<ProductClass1128>|{let mut b=PayloadRoleBuilder1190::default();for (i,class) in rows.into_iter().enumerate(){b.push_shared(0,PayloadHandle1130{slot:axis*(n+1)+i,generation:1},class);}Arc::new(b.finish(false))};
    let roles=vec![make(0,(0..=n).map(|i|row(i as i64,0,0)).collect()),make(1,(0..n).map(|i|row((i+1) as i64,(i+1) as i64,7)).collect()),make(2,(0..=n).map(|i|row(0,i as i64,0)).collect())];
    let cut=Arc::new(ReductionCut1171{start:0,end:3,gate:(0,0),edges:vec![((0,1),(1,1)),((1,2),(2,2))],hidden:vec![false;3],keys:vec![(1,3)],raw:vec![(1,3)],result:ReductionResult1174::Count});
    let spec=StructuralRole1134{kind:StructuralRoleKind1134::Reduction1171{cut:Arc::clone(&cut)},width:4,optional:false,predicates:vec![],atom_predicates:vec![],order_predicates:vec![]};
    let old=Arc::new(structural_reduction1171(&spec,&roles,&atoms).unwrap());let mut current=roles.clone();let mut published=old.clone();let mut degree=0;let mut events=0;let mut promos=0;let mut demotes=0;let mut candidates=0;let mut moves=0;let mut checks=0;
    for target in [65,64,65,64,65,32,31,32,65,64,65,32,65,1024]{
        while degree!=target{
            let grow=degree<target;let at=if grow{degree}else{degree-1};let mut next=current.clone();let r=Arc::make_mut(&mut next[1]);let before=r.remove_at1189(at).unwrap();r.insert_at1189(at,before.branch,before.handle,row(if grow{0}else{(at+1) as i64},(at+1) as i64,7));
            take_reduction_work1194();let patched=ReductionJunctionSupport1196::patch(&spec,&cut,&next,&current,&published,&atoms).unwrap();let work=take_reduction_work1194();assert_eq!(work.full_builds,0);assert_eq!(work.junction_epoch_changes1199,0);assert_eq!(work.junction_degree_checks1199,3);assert_eq!(work.changed_classes,2);assert_eq!(work.junction_structural_events1199,2);events+=work.junction_structural_events1199;promos+=work.junction_promotions1199;demotes+=work.junction_demotions1199;candidates+=work.junction_route_candidates1199;moves+=work.junction_route_moves1199;
            assert_eq!(patched.rows[0].class[3],n as i64);degree=if grow{degree+1}else{degree-1};current=next;published=patched;
        }
        assert_eq!(*published,reduction_contract_role1194(&spec,&cut,&current,&atoms).unwrap());verify_orientation1199(&published);checks+=1;
    }
    assert_eq!(promos,3);assert_eq!(demotes,2);assert_eq!(candidates,3*65+2*32);assert_eq!(moves,candidates);assert!(candidates<=events);
    // The hot key was absent at initial build; after 1024 point insertions its change must not scan 1024 cohorts.
    let mut next=current.clone();Arc::make_mut(&mut next[0]).push_shared(0,PayloadHandle1130{slot:10*n,generation:1},row(0,0,0));take_reduction_work1194();let census=cfmd_allocator::KernelAllocationCensus::snapshot();let patched=ReductionJunctionSupport1196::patch(&spec,&cut,&next,&current,&published,&atoms).unwrap();let after=cfmd_allocator::KernelAllocationCensus::snapshot();let work=take_reduction_work1194();assert_eq!(work.junction_cohort_evals1197,2);assert_eq!(work.junction_residual_evals1198,2);assert_eq!(work.junction_posting_visits1197,0);assert_eq!(work.junction_route_moves1199,0);assert_eq!(patched.rows[0].class[3],(n+degree) as i64);assert_eq!(*patched,reduction_contract_role1194(&spec,&cut,&next,&atoms).unwrap());assert_eq!(*old,reduction_contract_role1194(&spec,&cut,&roles,&atoms).unwrap());checks+=2;
    println!("CONT1199_CHARGED_GROWTH_N4096 n={n} structural_events={events} promotions={promos} demotions={demotes} route_candidates={candidates} route_moves={moves} final_degree={degree} comparisons={checks} persistent_requested={} metadata_requested={} native_requested={} final_work={work:?} PASS",after.persistent.requested_bytes-census.persistent.requested_bytes,after.metadata.requested_bytes-census.metadata.requested_bytes,after.native.requested_bytes-census.native.requested_bytes);
}

#[cfg(test)]
#[test]
fn cont1200_three_child_fanout_n4096(){
    let n=4096usize;let atoms=ProductAtoms1142::default();let row=|x:i64,y:i64,z:i64,g:i64|{let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.extend([1,x,y,z,g]);Arc::new(class)};
    let make=|axis:usize,rows:Vec<ProductClass1128>|{let mut b=PayloadRoleBuilder1190::default();for (i,class) in rows.into_iter().enumerate(){b.push_shared(0,PayloadHandle1130{slot:axis*(n+1)+i,generation:1},class);}Arc::new(b.finish(false))};
    let roles=vec![make(0,vec![row(0,0,0,0)]),make(1,(0..n).map(|i|row(0,0,i as i64,7)).collect()),make(2,vec![row(0,0,0,0)]),make(3,(0..n).map(|i|row(0,0,i as i64,0)).collect())];
    let cut=Arc::new(ReductionCut1171{start:0,end:4,gate:(0,0),edges:vec![((0,1),(1,1)),((1,2),(2,2)),((1,3),(3,3))],hidden:vec![false;4],keys:vec![(1,4)],raw:vec![(1,4)],result:ReductionResult1174::Count});
    let spec=StructuralRole1134{kind:StructuralRoleKind1134::Reduction1171{cut:Arc::clone(&cut)},width:4,optional:false,predicates:vec![],atom_predicates:vec![],order_predicates:vec![]};
    let old=Arc::new(structural_reduction1171(&spec,&roles,&atoms).unwrap());let Some(ReductionState1195::Junction(state))=&old.reduction1194 else{panic!("junction")};let root=state.plan.root;assert_eq!(root,1);let node=&state.nodes[root];assert_eq!(node.residuals.len(),1);assert_eq!(verify_orientation1199(&old),(n,2,2*n));let other=2;
    let mut next=roles.clone();Arc::make_mut(&mut next[other]).push_shared(0,PayloadHandle1130{slot:10*n,generation:1},row(0,0,0,0));take_reduction_work1194();let census=cfmd_allocator::KernelAllocationCensus::snapshot();let patched=ReductionJunctionSupport1196::patch(&spec,&cut,&next,&roles,&old,&atoms).unwrap();let after=cfmd_allocator::KernelAllocationCensus::snapshot();let work=take_reduction_work1194();assert_eq!(work.full_builds,0);assert_eq!(work.junction_cohort_evals1197,2);assert_eq!(work.junction_posting_visits1197,0);assert_eq!(work.junction_residual_evals1198,2);assert_eq!(work.junction_residual_postings1198,1);assert_eq!(work.junction_route_moves1199,0);assert_eq!(work.output_changes,1);assert_eq!(patched.rows[0].class[3],2*n as i64);assert_eq!(*patched,reduction_contract_role1194(&spec,&cut,&next,&atoms).unwrap());assert_eq!(*old,reduction_contract_role1194(&spec,&cut,&roles,&atoms).unwrap());
    println!("CONT1200_THREE_CHILD_N4096 n={n} changed_axis={other} work={work:?} persistent_requested={} metadata_requested={} native_requested={} PASS",after.persistent.requested_bytes-census.persistent.requested_bytes,after.metadata.requested_bytes-census.metadata.requested_bytes,after.native.requested_bytes-census.native.requested_bytes);
}

#[cfg(test)]
#[test]
fn cont1199_dynamic_dormant_nonfinite(){
    let atoms=ProductAtoms1142::default();let row=|x:i64,y:i64,g:i64,v:f64|{let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.extend([1,x,y,g,ProductWord1142::F64.encode(&Value::F64Bits(v.to_bits())).unwrap()]);Arc::new(class)};
    let make=|axis:usize,rows:Vec<ProductClass1128>|{let mut b=PayloadRoleBuilder1190::default();for (i,class) in rows.into_iter().enumerate(){b.push_shared(0,PayloadHandle1130{slot:axis*100+i,generation:1},class);}Arc::new(b.finish(false))};
    let center=|degree:usize,nan:bool|make(1,(0..16).map(|i|row(if i<degree{0}else{(i+1) as i64},i as i64,7,if nan&&i==0{f64::NAN}else{1.})).collect());
    let roles=vec![make(0,(1..=16).map(|i|row(i,0,0,1.)).collect()),center(4,true),make(2,(0..16).map(|i|row(0,i,0,1.)).collect())];
    let cut=Arc::new(ReductionCut1171{start:0,end:3,gate:(0,0),edges:vec![((0,1),(1,1)),((1,2),(2,2))],hidden:vec![false;3],keys:vec![(1,3)],raw:vec![(1,3)],result:ReductionResult1174::Sum((1,4))});
    let spec=StructuralRole1134{kind:StructuralRoleKind1134::Reduction1171{cut:Arc::clone(&cut)},width:4,optional:false,predicates:vec![],atom_predicates:vec![],order_predicates:vec![]};
    let old=Arc::new(structural_reduction1171(&spec,&roles,&atoms).unwrap());assert_eq!(verify_orientation1199(&old),(16,0,0));assert_eq!(*old,reduction_contract_role1194(&spec,&cut,&roles,&atoms).unwrap());
    let mut next=roles.clone();next[1]=center(5,true);let promoted=ReductionJunctionSupport1196::patch(&spec,&cut,&next,&roles,&old,&atoms).unwrap();assert_eq!(verify_orientation1199(&promoted),(16,1,5));assert_eq!(*promoted,reduction_contract_role1194(&spec,&cut,&next,&atoms).unwrap());
    let mut active=next.clone();Arc::make_mut(&mut active[0]).push_shared(0,PayloadHandle1130{slot:999,generation:1},row(0,0,0,1.));assert!(matches!(ReductionJunctionSupport1196::patch(&spec,&cut,&active,&next,&promoted,&atoms),Err(kernel_query::RelQueryError::Aggregate(kernel_aggregate::AggregateError::NonFiniteInput))));
    let mut demoted=next.clone();demoted[1]=center(2,true);let demoted_role=ReductionJunctionSupport1196::patch(&spec,&cut,&demoted,&next,&promoted,&atoms).unwrap();assert_eq!(verify_orientation1199(&demoted_role),(16,0,0));assert_eq!(*demoted_role,reduction_contract_role1194(&spec,&cut,&demoted,&atoms).unwrap());
    active[1]=center(5,false);let repaired=ReductionJunctionSupport1196::patch(&spec,&cut,&active,&demoted,&demoted_role,&atoms).unwrap();assert_eq!(verify_orientation1199(&repaired),(16,1,5));assert_eq!(*repaired,reduction_contract_role1194(&spec,&cut,&active,&atoms).unwrap());assert_eq!(*promoted,reduction_contract_role1194(&spec,&cut,&next,&atoms).unwrap());assert_eq!(*old,reduction_contract_role1194(&spec,&cut,&roles,&atoms).unwrap());
    println!("CONT1199_DYNAMIC_DORMANT_NONFINITE checks=7 PASS");
}

#[cfg(test)]
#[test]
fn cont1200_multi_axis_exact_oracle_n4096(){
    let n=4096usize;let atoms=ProductAtoms1142::default();let mut checks=0;
    for arity in 3..=5{
        let row=|axis:usize,keys:&[i64],raw:i64,v:f64|{let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.push(1);class.extend_from_slice(keys);class.extend([if axis==0{7}else{0},raw,ProductWord1142::F64.encode(&Value::F64Bits(v.to_bits())).unwrap()]);Arc::new(class)};
        let leaf=|axis:usize,key:i64,raw:i64,v:f64|{let mut keys=vec![0;arity];keys[axis-1]=key;row(axis,&keys,raw,v)};
        let center=|i:usize,x:i64,raw:i64,v:f64|{let mut keys=vec![0;arity];keys[0]=x;keys[arity-1]=i as i64;row(0,&keys,raw,v)};
        let make=|axis:usize,rows:Vec<ProductClass1128>|{let mut b=PayloadRoleBuilder1190::default();for (i,class) in rows.into_iter().enumerate(){b.push_shared(0,PayloadHandle1130{slot:axis*(n+1)+i,generation:1},class);}Arc::new(b.finish(false))};
        let mut roles=vec![make(0,(0..n).map(|i|center(i,0,i as i64,[1e16,1.,-1e16,2.][i%4])).collect())];
        for axis in 1..=arity{roles.push(if axis==arity{make(axis,(0..n).map(|i|leaf(axis,i as i64,i as i64,0.5)).collect())}else{make(axis,vec![leaf(axis,0,axis as i64,1.25)])});}
        let mut results=vec![ReductionResult1174::Count,ReductionResult1174::Quotient];results.extend((0..=arity).map(|axis|ReductionResult1174::Sum((axis,arity+3))));
        for result in results{
            let mut raw=vec![(0,arity+1)];raw.extend((0..=arity).map(|axis|(axis,arity+2)));
            let cut=Arc::new(ReductionCut1171{start:0,end:arity+1,gate:(0,0),edges:(1..=arity).map(|i|((0,i),(i,i))).collect(),hidden:vec![false;arity+1],keys:vec![(0,arity+1)],raw,result});
            let spec=StructuralRole1134{kind:StructuralRoleKind1134::Reduction1171{cut:Arc::clone(&cut)},width:4+arity+usize::from(result!=ReductionResult1174::Quotient),optional:true,predicates:vec![],atom_predicates:vec![],order_predicates:vec![]};
            let old=Arc::new(structural_reduction1171(&spec,&roles,&atoms).unwrap());let Some(ReductionState1195::Junction(state))=&old.reduction1194 else{panic!("junction")};let root=state.plan.root;assert_eq!(root,0);assert_eq!(state.nodes[root].residuals.len(),1);assert_eq!(verify_orientation1199(&old),(n,arity-1,(arity-1)*n));assert_eq!(*old,reduction_contract_role1194(&spec,&cut,&roles,&atoms).unwrap());checks+=1;
            let mut current=roles.clone();let mut published=old.clone();
            for step in 0..6{let mut next=current.clone();match step{
                0=>{Arc::make_mut(&mut next[1]).push_shared(0,PayloadHandle1130{slot:20*n,generation:1},leaf(1,0,10000,0.25));},
                1=>{let r=Arc::make_mut(&mut next[2]);let before=r.remove_at1189(0).unwrap();r.insert_at1189(0,before.branch,before.handle,leaf(2,0,10001,2.5));},
                2=>{next[1]=make(1,vec![]);},
                3=>{next[1]=roles[1].clone();let r=Arc::make_mut(&mut next[2]);let before=r.remove_at1189(0).unwrap();r.insert_at1189(0,before.branch,before.handle,leaf(2,0,10002,0.5));},
                4=>{let r=Arc::make_mut(&mut next[0]);let before=r.remove_at1189(0).unwrap();r.insert_at1189(0,before.branch,before.handle,center(0,1,10003,3.));Arc::make_mut(&mut next[1]).push_shared(0,PayloadHandle1130{slot:20*n+1,generation:1},leaf(1,1,10004,2.));},
                _=>{next=roles.clone();}
            }
            take_reduction_work1194();let patched=ReductionJunctionSupport1196::patch(&spec,&cut,&next,&current,&published,&atoms).unwrap();let work=take_reduction_work1194();
            assert_eq!(work.full_builds,0);assert!(work.junction_cohort_evals1197<=12&&work.junction_residual_evals1198<=6&&work.junction_posting_visits1197<=1&&work.junction_residual_postings1198<=4,"arity={arity} step={step} {work:?}");
            if step==3{assert!(work.junction_residual_evals1198<=2,"{work:?}");}
            assert_eq!(*patched,reduction_contract_role1194(&spec,&cut,&next,&atoms).unwrap(),"arity={arity} step={step} {result:?}");assert_eq!(*old,reduction_contract_role1194(&spec,&cut,&roles,&atoms).unwrap());checks+=2;current=next;published=patched;
            }
            assert_eq!(*published,*old);verify_orientation1199(&published);
        }
        println!("CONT1200_MULTI_AXIS_EXACT_N4096 n={n} arity={arity} cumulative_checks={checks} PASS");
    }
}

#[cfg(test)]
#[test]
fn cont1200_arity_threshold_grid_n4096(){
    let n=4096usize;let atoms=ProductAtoms1142::default();let row=|x:i64,y:i64,z:i64,g:i64|{let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.extend([1,x,y,z,g]);Arc::new(class)};
    let make=|axis:usize,rows:Vec<ProductClass1128>|{let mut b=PayloadRoleBuilder1190::default();for (i,class) in rows.into_iter().enumerate(){b.push_shared(0,PayloadHandle1130{slot:axis*(n+1)+i,generation:1},class);}Arc::new(b.finish(false))};
    let cut=Arc::new(ReductionCut1171{start:0,end:4,gate:(0,0),edges:vec![((0,1),(1,1)),((0,2),(2,2)),((0,3),(3,3))],hidden:vec![false;4],keys:vec![(0,4)],raw:vec![(0,4)],result:ReductionResult1174::Count});
    let spec=StructuralRole1134{kind:StructuralRoleKind1134::Reduction1171{cut:Arc::clone(&cut)},width:4,optional:false,predicates:vec![],atom_predicates:vec![],order_predicates:vec![]};
    assert_eq!(JunctionNode1196::threshold(n,3),256);assert_eq!(JunctionNode1196::threshold(n,4),512);
    // All 4096 cohorts have distinct projected triples, one outgoing group.
    let roles=vec![make(0,(0..n).map(|i|row((i/1024)as i64,((i/32)%32)as i64,(i%32)as i64,7)).collect()),make(1,(0..4).map(|i|row(i,0,0,0)).collect()),make(2,(0..32).map(|i|row(0,i,0,0)).collect()),make(3,(0..32).map(|i|row(0,0,i,0)).collect())];
    let old=Arc::new(structural_reduction1171(&spec,&roles,&atoms).unwrap());assert_eq!(verify_orientation1199(&old),(n,4,n));assert_eq!(*old,reduction_contract_role1194(&spec,&cut,&roles,&atoms).unwrap());let Some(ReductionState1195::Junction(state))=&old.reduction1194 else{panic!("junction")};assert_eq!(state.nodes[0].residuals.len(),4);
    for axis in 1..=3{let mut next=roles.clone();Arc::make_mut(&mut next[axis]).push_shared(0,PayloadHandle1130{slot:10*n,generation:1},row(0,0,0,0));take_reduction_work1194();let patched=ReductionJunctionSupport1196::patch(&spec,&cut,&next,&roles,&old,&atoms).unwrap();let work=take_reduction_work1194();assert_eq!(work.output_changes,1);assert_eq!(*patched,reduction_contract_role1194(&spec,&cut,&next,&atoms).unwrap());if axis==1{assert_eq!(work.junction_posting_visits1197,0);assert_eq!(work.junction_residual_postings1198,1);assert_eq!(work.junction_cohort_evals1197,2);}else{assert_eq!(work.junction_posting_visits1197,128);assert_eq!(work.junction_cohort_evals1197,258);assert_eq!(work.junction_residual_postings1198,0);}
        println!("CONT1200_ARITY_GRID_N4096 n={n} axis={axis} work={work:?} PASS");}
    // All three axes are heavy, 16 outgoing groups; each reached group has exactly 64 intersections for one x.
    let roles=vec![make(0,(0..n).map(|i|row(((i/64)%4)as i64,((i/8)%8)as i64,(i%8)as i64,(i/256)as i64)).collect()),make(1,(0..4).map(|i|row(i,0,0,0)).collect()),make(2,(0..8).map(|i|row(0,i,0,0)).collect()),make(3,(0..8).map(|i|row(0,0,i,0)).collect())];
    let old=Arc::new(structural_reduction1171(&spec,&roles,&atoms).unwrap());assert_eq!(verify_orientation1199(&old),(n,20,3*n));let mut next=roles.clone();Arc::make_mut(&mut next[1]).push_shared(0,PayloadHandle1130{slot:10*n,generation:1},row(0,0,0,0));take_reduction_work1194();let patched=ReductionJunctionSupport1196::patch(&spec,&cut,&next,&roles,&old,&atoms).unwrap();let work=take_reduction_work1194();assert_eq!(work.output_changes,16);assert_eq!(work.junction_posting_visits1197,0);assert_eq!(work.junction_cohort_evals1197,2);assert_eq!(work.junction_residual_postings1198,64*16);assert_eq!(work.junction_residual_evals1198,128*16);assert_eq!(*patched,reduction_contract_role1194(&spec,&cut,&next,&atoms).unwrap());
    println!("CONT1200_ALL_HEAVY_GRID_N4096 n={n} residuals_per_reached_output=64 work={work:?} PASS");
}

#[cfg(test)]
#[test]
fn cont1200_multi_axis_reorientation_n4096(){
    let n=4096usize;let atoms=ProductAtoms1142::default();let row=|x:i64,y:i64,z:i64,g:i64,v:f64|{let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.extend([1,x,y,z,g,ProductWord1142::F64.encode(&Value::F64Bits(v.to_bits())).unwrap()]);Arc::new(class)};
    let make=|axis:usize,rows:Vec<ProductClass1128>|{let mut b=PayloadRoleBuilder1190::default();for (i,class) in rows.into_iter().enumerate(){b.push_shared(0,PayloadHandle1130{slot:axis*(n+1)+i,generation:1},class);}Arc::new(b.finish(false))};
    let center=|degree:usize,nan:bool|make(0,(0..n).map(|i|row(if i<degree{0}else{(i+1)as i64},0,i as i64,7,if nan&&i==0{f64::NAN}else{[1e16,1.,-1e16,2.][i%4]})).collect());
    let roles=vec![center(256,true),make(1,(1..=n).map(|i|row(i as i64,0,0,0,1.)).collect()),make(2,vec![row(0,0,0,0,1.)]),make(3,(0..n).map(|i|row(0,0,i as i64,0,1.)).collect())];
    let cut=Arc::new(ReductionCut1171{start:0,end:4,gate:(0,0),edges:vec![((0,1),(1,1)),((0,2),(2,2)),((0,3),(3,3))],hidden:vec![false;4],keys:vec![(0,4)],raw:vec![(0,4)],result:ReductionResult1174::Sum((0,5))});
    let spec=StructuralRole1134{kind:StructuralRoleKind1134::Reduction1171{cut:Arc::clone(&cut)},width:4,optional:false,predicates:vec![],atom_predicates:vec![],order_predicates:vec![]};
    let old=Arc::new(structural_reduction1171(&spec,&roles,&atoms).unwrap());assert_eq!(verify_orientation1199(&old),(n,1,n));assert_eq!(*old,reduction_contract_role1194(&spec,&cut,&roles,&atoms).unwrap());
    let mut next=roles.clone();next[0]=center(257,true);take_reduction_work1194();let promoted=ReductionJunctionSupport1196::patch(&spec,&cut,&next,&roles,&old,&atoms).unwrap();let work=take_reduction_work1194();assert_eq!(work.junction_promotions1199,1);assert_eq!(work.junction_route_moves1199,257);assert_eq!(verify_orientation1199(&promoted),(n,2,n+257));assert_eq!(*promoted,reduction_contract_role1194(&spec,&cut,&next,&atoms).unwrap());
    let mut active=next.clone();Arc::make_mut(&mut active[1]).push_shared(0,PayloadHandle1130{slot:10*n,generation:1},row(0,0,0,0,1.));Arc::make_mut(&mut active[2]).push_shared(0,PayloadHandle1130{slot:10*n+1,generation:1},row(0,0,0,0,1.));assert!(matches!(ReductionJunctionSupport1196::patch(&spec,&cut,&active,&next,&promoted,&atoms),Err(kernel_query::RelQueryError::Aggregate(kernel_aggregate::AggregateError::NonFiniteInput))));
    active[0]=center(257,false);take_reduction_work1194();let repaired=ReductionJunctionSupport1196::patch(&spec,&cut,&active,&next,&promoted,&atoms).unwrap();let work=take_reduction_work1194();assert_eq!(work.junction_route_moves1199,0);assert_eq!(work.junction_posting_visits1197,0);assert_eq!(*repaired,reduction_contract_role1194(&spec,&cut,&active,&atoms).unwrap());
    let mut demoted=active.clone();demoted[0]=center(128,false);take_reduction_work1194();let demoted_role=ReductionJunctionSupport1196::patch(&spec,&cut,&demoted,&active,&repaired,&atoms).unwrap();let work=take_reduction_work1194();assert_eq!(work.junction_demotions1199,1);assert_eq!(verify_orientation1199(&demoted_role),(n,1,n));assert_eq!(*demoted_role,reduction_contract_role1194(&spec,&cut,&demoted,&atoms).unwrap());
    let restored=ReductionJunctionSupport1196::patch(&spec,&cut,&roles,&demoted,&demoted_role,&atoms).unwrap();assert_eq!(*restored,*old);assert_eq!(*promoted,reduction_contract_role1194(&spec,&cut,&next,&atoms).unwrap());assert_eq!(*old,reduction_contract_role1194(&spec,&cut,&roles,&atoms).unwrap());println!("CONT1200_MULTI_AXIS_REORIENT_N4096 n={n} checks=7 PASS");
}

#[cfg(test)]
#[test]
fn cont1200_route_wide_and_threshold_oracle(){
    let mut route=JunctionRoute1200::default();for axis in [0,2,63,64,65,129]{route.push(axis);}
    assert_eq!(route.iter().collect::<Vec<_>>(),[0,2,63,64,65,129]);assert_eq!(route.len(),6);for axis in 0..140{assert_eq!(route.contains(axis),[0,2,63,64,65,129].contains(&axis));}assert_eq!(route,route.clone());
    let mut checks=0;for n in [1,2,3,7,8,15,16,63,64,65,255,256,257,4096,usize::MAX]{for arity in [2,3,4,5,16,64,129]{let threshold=JunctionNode1196::threshold(n,arity);assert!(threshold>=1&&threshold<=n);let root=n.div_ceil(threshold);assert!(root>=1);checks+=1;}}
    println!("CONT1200_ROUTE_WIDE threshold_cases={checks} PASS");
}
