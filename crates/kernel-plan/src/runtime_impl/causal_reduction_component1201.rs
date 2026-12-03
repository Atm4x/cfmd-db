// The selected access tree restricts exact signed terms to reachable classes.
// Connected mode owns group annotations, not mutable connectivity components.
// Components of the selected tree are only initial construction partitions.
#[derive(Debug)]
struct ReductionComponentPlan1201 {
    incidence: Vec<Vec<(usize,Vec<usize>)>>,
    buckets: usize,
    edges: Vec<(usize,usize)>,
    projection_bucket: Option<usize>,
    bindings: Vec<Vec<(usize,usize)>>,
    constants: Vec<Vec<(usize,i64)>>,
    equalities: Vec<Vec<(usize,usize)>>,
    impossible: bool,
}
impl ReductionComponentPlan1201 {
    fn compile(cut:&ReductionCut1171,witness_projection:bool)->Result<Self,kernel_query::RelQueryError>{
        let n=cut.end.checked_sub(cut.start).filter(|&n|n>0&&n==cut.hidden.len()).ok_or_else(invalid_key_product1127)?;
        let remap=|(r,c):(usize,usize)|r.checked_sub(cut.start).filter(|&r|r<n).map(|r|(r,c)).ok_or_else(invalid_key_product1127);
        let gate=remap(cut.gate)?;
        let keys=cut.keys.iter().copied().map(remap).collect::<Result<Vec<_>,_>>()?;
        let mut edges=cut.edges.iter().map(|&(l,r)|Ok((remap(l)?,remap(r)?))).collect::<Result<Vec<_>,kernel_query::RelQueryError>>()?;
        edges.extend(keys.iter().map(|&o|(o,o)));edges.push((gate,gate));
        edges.extend(cut.hidden.iter().enumerate().filter(|(_,h)|**h).map(|(i,_)|((i,0),(i,0))));
        let mut columns=vec![Vec::new();n];
        for &(l,r) in &edges{for (a,c) in [l,r]{if columns[a].len()<=c{columns[a].resize(c+1,0);}}}
        let graph=EqualityGraph1132::new(&PayloadProductProjection1130{columns,output:keys.clone(),tree_edges:edges,predicates:Vec::new(),branch_counts:Vec::new(),structural:None})?;
        let variable=|(r,c):(usize,usize)|graph.bindings[r].iter().find(|&&(_,col)|col==c).map(|&(v,_)|v).ok_or_else(invalid_key_product1127);
        let mut fixed=vec![None;graph.variable_roles.len()];fixed[variable(gate)?]=Some(1);let mut impossible=false;
        for (i,&hidden) in cut.hidden.iter().enumerate(){if hidden{let v=variable((i,0))?;impossible|=fixed[v].is_some_and(|x|x!=0);fixed[v]=Some(0);}}
        let retained=keys.iter().copied().map(variable).collect::<Result<BTreeSet<_>,_>>()?;
        let scopes=graph.scopes.iter().map(|s|s.iter().copied().filter(|&v|fixed[v].is_none()).collect::<Vec<_>>()).collect::<Vec<_>>();
        let col=|i:usize,v:usize|graph.bindings[i].iter().find(|&&(w,_)|v==w).map(|&(_,c)|c).ok_or_else(invalid_key_product1127);
        let intersection=|a:usize,b:usize|scopes[a].iter().copied().filter(|v|scopes[b].contains(v)).collect::<Vec<_>>();
        let mut plan=Self{incidence:vec![Vec::new();n],buckets:0,edges:Vec::new(),projection_bucket:None,bindings:graph.bindings.clone(),constants:vec![Vec::new();n],equalities:vec![Vec::new();n],impossible};
        // Compile all actual pair separators, then just enough empty edges
        // to connect disconnected scope components. The concrete support
        // selects the connectivity/access tree; schema width alone does not.
        let mut components=(0..n).collect::<Vec<_>>();
        for i in 0..n{for j in i+1..n{
            let shared=intersection(i,j);if shared.is_empty(){continue;}
            for a in [i,j]{plan.incidence[a].push((plan.buckets,shared.iter().map(|&v|col(a,v)).collect::<Result<Vec<_>,_>>()?));}
            plan.edges.push((i,j));plan.buckets+=1;
            let (old,new)=(components[j],components[i]);for c in &mut components{if *c==old{*c=new;}}
        }}
        for i in 1..n{if components[i]!=components[0]{
            for a in [0,i]{plan.incidence[a].push((plan.buckets,Vec::new()));}
            plan.edges.push((0,i));plan.buckets+=1;
            let (old,new)=(components[i],components[0]);for c in &mut components{if *c==old{*c=new;}}
        }}
        // A retained projection bucket supports selective repair of a lost
        // group witness. It never participates in connectivity.
        let projection=|i:usize|scopes[i].iter().copied().filter(|v|retained.contains(v)).collect::<Vec<_>>();
        let anchor=(0..n).max_by_key(|&i|projection(i).len()).expect("role");let projected=projection(anchor);
        if witness_projection&&!projected.is_empty(){plan.incidence[anchor].push((plan.buckets,projected.iter().map(|&v|col(anchor,v)).collect::<Result<Vec<_>,_>>()?));plan.edges.push((anchor,anchor));plan.projection_bucket=Some(plan.buckets);plan.buckets+=1;}
        for i in 0..n{for &(v,c) in &graph.bindings[i]{if let Some(value)=fixed[v]{plan.constants[i].push((c,value));}else{let first=col(i,v)?;if first!=c{plan.equalities[i].push((first,c));}}}}
        Ok(plan)
    }
    fn accepts(&self,axis:usize,class:&[i64])->bool{
        !self.impossible&&self.constants[axis].iter().all(|&(c,v)|class.get(c)==Some(&v))&&self.equalities[axis].iter().all(|&(a,b)|class.get(a)==class.get(b)&&class.get(a).is_some())
    }
    fn key(cols:&[usize],class:&[i64])->ReductionKey1171{let mut key=Vec::with_capacity_in(cols.len(),cfmd_allocator::NativeAllocation);key.extend(cols.iter().map(|&c|class[c]));key}
}
type ComponentClass1201=(usize,ProductClass1128);
type ComponentEvent1201=(ComponentClass1201,Option<(u64,PayloadOrder1189)>,Option<(u64,PayloadOrder1189)>);
type ComponentIndex1201=PersistentOrdMap<ReductionFiberKey1194,JunctionSmallSet1197<ComponentClass1201>>;
type ComponentStage1203=BTreeMap<ReductionKey1171,Vec<ComponentClass1201,cfmd_allocator::MetadataAllocation>>;
type ComponentNodes1203=Vec<ComponentClass1201,cfmd_allocator::MetadataAllocation>;
#[derive(Debug,Clone)]
struct ComponentContribution1201 {
    witness:ReductionWitness1195,
    annotation:ReductionAnnotation1174,
}
#[derive(Debug,Clone)]
struct ComponentMessage1201 {
    key:ReductionFiberKey1194,
    contribution:ComponentContribution1201,
}
impl ComponentMessage1201 {
    fn contributions(&self)->impl Iterator<Item=(&ReductionFiberKey1194,&ComponentContribution1201)>{
        std::iter::once((&self.key,&self.contribution))
    }
}
#[derive(Debug)]
struct ReductionAccessStep1203 {
    parent:usize,
    child:usize,
    bucket:usize,
    parent_cols:Vec<usize>,
    child_cols:Vec<usize>,
}
#[derive(Debug)]
struct ReductionAccessTree1203 {
    root:usize,
    steps:Vec<ReductionAccessStep1203>,
    active:Vec<bool>,
    depth_sum:usize,
}
impl ReductionAccessTree1203 {
    fn compile(plan:&ReductionComponentPlan1201,root:usize,cost:&[usize])->Option<Self>{
        let n=plan.incidence.len();let mut seen=vec![false;n];seen[root]=true;
        let mut depth=vec![0usize;n];let mut steps=Vec::with_capacity(n.saturating_sub(1));let mut active=vec![false;plan.buckets];
        for _ in 1..n{
            let (bucket,parent,child)=plan.edges.iter().enumerate().filter_map(|(i,&(a,b))|{
                if seen[a]==seen[b]{return None;}
                let (p,c)=if seen[a]{(a,b)}else{(b,a)};
                Some((i,p,c))
            }).min_by_key(|&(i,p,c)|(cost[i],depth[p],p,c,i))?;
            let cols=|axis:usize|plan.incidence[axis].iter().find(|(i,_)|*i==bucket).map(|(_,cols)|cols.clone());
            let parent_cols=cols(parent)?;let child_cols=cols(child)?;
            depth[child]=depth[parent]+1;seen[child]=true;active[bucket]=true;
            steps.push(ReductionAccessStep1203{parent,child,bucket,parent_cols,child_cols});
        }
        Some(Self{root,steps,active,depth_sum:depth.iter().sum()})
    }
}
#[derive(Debug,Clone)]
struct ReductionAccess1205 {
    plan:Arc<ReductionComponentPlan1201>,
    index:Vec<ComponentIndex1201,cfmd_allocator::PersistentAllocation>,
    visible:usize,
    access1203:Option<Arc<ReductionAccessTree1203>>,
    connectivity1203:Option<Arc<Vec<bool>>>,
}
impl ReductionAccess1205 {
    fn limit(&self)->Result<usize,kernel_query::RelQueryError>{self.visible.checked_add(1).ok_or_else(invalid_key_product1127)}
    fn change_index(&mut self,node:&ComponentClass1201,add:bool)->Result<(),kernel_query::RelQueryError>{
        for (i,cols) in &self.plan.incidence[node.0]{
            let active=self.access1203.as_ref().map(|t|t.active[*i]).or_else(||self.connectivity1203.as_ref().map(|t|t[*i])).ok_or_else(invalid_key_product1127)?;if !active{continue;}
            let key=ReductionComponentPlan1201::key(cols,&node.1);let map=&mut self.index[*i];
            if add{if let Some(bucket)=map.get_mut(key.as_slice()){bucket.insert(node.clone())?;}else{map.insert(reduction_fiber_key1194(&key),JunctionSmallSet1197::One(node.clone()));}}
            else{let keep=map.get_mut(key.as_slice()).ok_or_else(invalid_key_product1127)?.remove(node)?;if !keep{map.remove(&reduction_fiber_key1194(&key));}}
        }Ok(())
    }
    fn component(&self,seed:ComponentClass1201,seen:&mut BTreeSet<ComponentClass1201>)->Result<Vec<ComponentClass1201,cfmd_allocator::MetadataAllocation>,kernel_query::RelQueryError>{
        let topology=self.connectivity1203.as_ref().ok_or_else(invalid_key_product1127)?;
        let mut queue=Vec::new_in(cfmd_allocator::MetadataAllocation);if !seen.insert(seed.clone()){return Ok(queue);}queue.push(seed);
        let mut buckets=BTreeSet::<(usize,ReductionKey1171)>::new();let mut pos=0;
        while pos<queue.len(){
            let (axis,class)=queue[pos].clone();pos+=1;
            for (i,cols) in &self.plan.incidence[axis]{if !topology[*i]||self.plan.projection_bucket==Some(*i){continue;}let key=ReductionComponentPlan1201::key(cols,&class);
                if buckets.contains(&(*i,key.clone())){continue;}
                let bucket=self.index[*i].get(key.as_slice()).ok_or_else(invalid_key_product1127)?;
                buckets.insert((*i,key));
                #[cfg(test)] record_reduction1194(|w|{w.component_bucket_visits1201+=1;w.component_postings1201+=bucket.len();});
                for node in bucket.iter(){if seen.insert(node.clone()){queue.push(node.clone());}}
            }
        }
        queue.sort_unstable();
        #[cfg(test)] record_reduction1194(|w|{w.component_discovered1201+=1;w.component_members1201+=queue.len();});
        Ok(queue)
    }
    fn build(cut:&ReductionCut1171,prior:&[Arc<PayloadRole1130>],allow_anchor:bool,witness_projection:bool)->Result<(Self,ComponentNodes1203),kernel_query::RelQueryError>{
        let plan=Arc::new(ReductionComponentPlan1201::compile(cut,witness_projection)?);let roles=prior.get(cut.start..cut.end).ok_or_else(invalid_key_product1127)?;
        let mut scratch=Vec::with_capacity_in(plan.buckets,cfmd_allocator::MetadataAllocation);
        scratch.resize_with(plan.buckets,ComponentStage1203::new);
        let mut nodes=Vec::new_in(cfmd_allocator::MetadataAllocation);let mut visible=0usize;
        for (axis,role) in roles.iter().enumerate(){for (class,_) in &role.classes{
            if ReductionSeparatorSupport1195::visible(cut,axis,class){visible=visible.checked_add(1).ok_or_else(invalid_key_product1127)?;}
            if !plan.accepts(axis,class){continue;}
            let node=(axis,Arc::clone(class));
            for (i,cols) in &plan.incidence[axis]{scratch[*i].entry(ReductionComponentPlan1201::key(cols,class)).or_insert_with(||Vec::new_in(cfmd_allocator::MetadataAllocation)).push(node.clone());}
            nodes.push(node);
        }}
        let costs=scratch.iter().map(|index|index.values().map(Vec::len).max().unwrap_or(0)).collect::<Vec<_>>();
        let access1203=if allow_anchor{Self::choose_access1203(&plan,cut,&nodes,&scratch,&costs).map(Arc::new)}else{None};
        let connectivity1203=if access1203.is_none(){
            let mut active=ReductionAccessTree1203::compile(&plan,0,&costs).ok_or_else(invalid_key_product1127)?.active;
            if let Some(bucket)=plan.projection_bucket{active[bucket]=true;}
            Some(Arc::new(active))
        }else{None};
        let mut index=Vec::with_capacity_in(plan.buckets,cfmd_allocator::PersistentAllocation);
        for (i,buckets) in scratch.into_iter().enumerate(){
            let active=access1203.as_ref().map(|tree|tree.active[i]).or_else(||connectivity1203.as_ref().map(|t|t[i])).ok_or_else(invalid_key_product1127)?;
            if !active{
                #[cfg(test)] record_reduction1194(|w|{w.access_omitted_buckets1203+=1;w.access_omitted_postings1203+=buckets.values().map(Vec::len).sum::<usize>();});
                index.push(Default::default());continue;
            }
            let mut entries=Vec::with_capacity_in(buckets.len(),cfmd_allocator::MetadataAllocation);
            for (key,members) in buckets{entries.push((reduction_fiber_key1194(&key),JunctionSmallSet1197::from_sorted_by(&members,|node|node)?));}
            index.push(PersistentOrdMap::from_sorted_unique_in1059(entries).ok_or_else(invalid_key_product1127)?);
        }
        Ok((Self{plan,index,visible,access1203,connectivity1203},nodes))
    }
    // Each satisfying tuple belongs to exactly one covering-anchor slice.
    // The pinned tree is only an access restriction: the bounded contractor
    // still enforces every equality, including non-tree cycle edges.
    fn choose_access1203(plan:&ReductionComponentPlan1201,cut:&ReductionCut1171,nodes:&[ComponentClass1201],scratch:&[ComponentStage1203],costs:&[usize])->Option<ReductionAccessTree1203>{
        let retained=cut.keys.iter().map(|&(r,c)|plan.bindings[r-cut.start].iter().find(|&&(_,col)|col==c).map(|&(v,_)|v)).collect::<Option<Vec<_>>>()?;
        let n=plan.incidence.len();let budget=nodes.len().saturating_mul(8);
        let mut best:Option<((usize,usize,usize,usize),ReductionAccessTree1203)>=None;
        for root in 0..n{
            if !retained.iter().all(|v|plan.bindings[root].iter().any(|(w,_)|w==v)){continue;}
            let Some(tree)=ReductionAccessTree1203::compile(plan,root,costs)else{continue;};
            let hot=plan.edges.iter().enumerate().filter(|&(i,&(a,b))|a!=b&&!tree.active[i]).map(|(i,_)|costs[i]).max().unwrap_or(0);
            if hot<=n{continue;}
            let mut work=0usize;let mut max_slice=0usize;let mut anchors=0usize;
            for node in nodes.iter().filter(|(i,_)|*i==root){
                anchors+=1;
                let selected=Self::access_members1203(&tree,node,n,budget.saturating_sub(work),|step,key,remaining,members|{
                    let Some(postings)=scratch[step.bucket].get(key)else{return Some(0);};
                    let start=postings.partition_point(|node|node.0<step.child);let end=postings.partition_point(|node|node.0<=step.child);
                    let count=end-start;if count>remaining{return None;}
                    members.extend_from_slice(&postings[start..end]);
                    #[cfg(test)] record_reduction1194(|w|w.access_planning_postings1203+=count);
                    Some(count)
                });
                let Some((_,local))=selected else{work=budget.saturating_add(1);break;};
                max_slice=max_slice.max(local);work=work.saturating_add(local);if work>budget||max_slice>=hot{break;}
            }
            if anchors==0||work>budget||max_slice>=hot{continue;}
            let score=(work,max_slice,tree.depth_sum,root);
            if best.as_ref().is_none_or(|(b,_)|score<*b){best=Some((score,tree));}
        }
        best.map(|(_,tree)|tree)
    }
    // Component classes are ordered by (axis, class). Seek the relevant
    // role's interval instead of scanning the opposite side of a bucket.
    fn visit_axis1202(postings:&JunctionSmallSet1197<ComponentClass1201>,axis:usize,empty:&ProductClass1128,mut visit:impl FnMut(&ComponentClass1201))->usize{
        let mut visited=0;
        match postings{
            JunctionSmallSet1197::One(node)=>{if node.0==axis{visit(node);visited+=1;}},
            JunctionSmallSet1197::Many(set)=>{
                let lower=(axis,Arc::clone(empty));let start=set.rank_before(&lower);
                for node in set.iter_from_rank1103(start).take_while(|node|node.0==axis){visit(node);visited+=1;}
            }
        }
        visited
    }
    fn access_members1203(tree:&ReductionAccessTree1203,node:&ComponentClass1201,n:usize,budget:usize,mut append:impl FnMut(&ReductionAccessStep1203,&[i64],usize,&mut ComponentNodes1203)->Option<usize>)->Option<(ComponentNodes1203,usize)>{
        if node.0!=tree.root||budget==0{return None;}
        let mut members=Vec::new_in(cfmd_allocator::MetadataAllocation);members.push(node.clone());
        let mut ranges=Vec::with_capacity_in(n,cfmd_allocator::MetadataAllocation);ranges.resize(n,0..0);ranges[tree.root]=0..1;
        let mut work=1usize;
        for step in &tree.steps{
            let start=members.len();let mut keys=Vec::with_capacity_in(ranges[step.parent].len(),cfmd_allocator::MetadataAllocation);
            for member in &members[ranges[step.parent].clone()]{keys.push(ReductionComponentPlan1201::key(&step.parent_cols,&member.1));}
            keys.sort_unstable();keys.dedup();
            for key in keys{work=work.checked_add(append(step,&key,budget.checked_sub(work)?,&mut members)?)?;if work>budget{return None;}}
            ranges[step.child]=start..members.len();
        }
        members.sort_unstable();Some((members,work))
    }
    fn anchor_members1202(&self,node:&ComponentClass1201)->Result<ComponentNodes1203,kernel_query::RelQueryError>{
        let tree=self.access1203.as_ref().ok_or_else(invalid_key_product1127)?;let empty=Arc::new(Vec::new_in(cfmd_allocator::NativeAllocation));
        let (members,_)=Self::access_members1203(tree,node,self.plan.incidence.len(),usize::MAX,|step,key,_,members|{
            let Some(postings)=self.index[step.bucket].get(key)else{return Some(0);};
            let count=Self::visit_axis1202(postings,step.child,&empty,|member|members.push(member.clone()));
            #[cfg(test)] record_reduction1194(|w|w.anchor_postings1202+=count);
            Some(count)
        }).ok_or_else(invalid_key_product1127)?;
        #[cfg(test)] record_reduction1194(|w|w.anchor_slices1202+=1);
        Ok(members)
    }
    // Root the same conservative tree at a changed class. Every actual
    // cyclic join containing that class occurs in the resulting restriction;
    // the existing bounded contractor enforces all the omitted cycle edges.
    fn conditioned<'a>(&'a self,node:&'a ComponentClass1201,group:&BTreeMap<usize,i64>)->Result<Vec<Vec<&'a ProductClass1128,cfmd_allocator::MetadataAllocation>,cfmd_allocator::MetadataAllocation>,kernel_query::RelQueryError>{
        let topology=self.connectivity1203.as_ref().ok_or_else(invalid_key_product1127)?;
        let n=self.plan.incidence.len();let mut rows=Vec::with_capacity_in(n,cfmd_allocator::MetadataAllocation);rows.resize_with(n,||Vec::new_in(cfmd_allocator::MetadataAllocation));rows[node.0].push(&node.1);
        let mut known=group.clone();for &(v,c) in &self.plan.bindings[node.0]{
            let word=node.1[c];if known.insert(v,word).is_some_and(|old|old!=word){rows[node.0].clear();return Ok(rows);}
        }
        let mut pending=Vec::with_capacity_in(n,cfmd_allocator::MetadataAllocation);pending.push(node.0);let mut visited=vec![false;n];visited[node.0]=true;let mut at=0;
        while at<pending.len(){let axis=pending[at];at+=1;
            // Reroot the pinned connectivity tree at the changed class.
            for (bucket,cols) in self.plan.incidence[axis].iter().filter(|(i,_)|topology[*i]&&self.plan.edges[*i].0!=self.plan.edges[*i].1){let (a,b)=self.plan.edges[*bucket];let child=if a==axis{b}else{a};if visited[child]{continue;}visited[child]=true;
                let mut keys=BTreeSet::new();let mut local=Vec::new_in(cfmd_allocator::MetadataAllocation);
                for class in &rows[axis]{let key=ReductionComponentPlan1201::key(cols,class);if !keys.insert(key.clone()){continue;}
                    if let Some(postings)=self.index[*bucket].get(key.as_slice()){
                        // Ordered seek avoids walking the opposite side of a
                        // large bucket. Group and root bindings filter the
                        // conservative tree restriction before contraction.
                        let empty=Arc::new(Vec::new_in(cfmd_allocator::NativeAllocation));
                        let count=match postings{
                            JunctionSmallSet1197::One((r,class))=>{if *r==child{if self.plan.bindings[child].iter().all(|&(v,c)|known.get(&v).is_none_or(|word|class.get(c)==Some(word))){local.push(class);}1}else{0}},
                            JunctionSmallSet1197::Many(set)=>{let start=set.rank_before(&(child,empty));let mut count=0;for (_,class) in set.iter_from_rank1103(start).take_while(|(r,_)|*r==child){count+=1;if self.plan.bindings[child].iter().all(|&(v,c)|known.get(&v).is_none_or(|word|class.get(c)==Some(word))){local.push(class);}}count}
                        };
                        #[cfg(test)] record_reduction1194(|w|w.component_conditioned_postings1201+=count);
                        #[cfg(not(test))] let _=count;
                    }
                }rows[child]=local;pending.push(child);
            }
        }
        #[cfg(test)] record_reduction1194(|w|w.component_conditioned_classes1201+=rows.iter().map(|r|r.len()).sum::<usize>());
        Ok(rows)
    }
    fn weights1205<'w>(&self,cut:&ReductionCut1171,prior:&'w [Arc<PayloadRole1130>],node:&ComponentClass1201,known:&BTreeMap<usize,i64>,limit:usize,mass:impl Fn(usize,&ProductClass1128,&PayloadPostings1189)->u64)->Result<Vec<ReductionWeight1171<'w>>,kernel_query::RelQueryError>{
        let selected=self.conditioned(node,known)?;let n=cut.end-cut.start;
        if selected.iter().any(Vec::is_empty){return Ok(Vec::new());}
        let mut input=Vec::with_capacity_in(n,cfmd_allocator::MetadataAllocation);
        for (i,rows) in selected.iter().enumerate(){let mut local=Vec::with_capacity_in(rows.len(),cfmd_allocator::MetadataAllocation);for class in rows{local.push(prior[cut.start+i].classes.get_key_value(*class).ok_or_else(invalid_key_product1127)?);}input.push(local);}
        #[cfg(test)] record_reduction1194(|w|w.component_delta_contractions1201+=1);
        reduce_weights_scoped1204(cut,n,|i|input[i].iter().copied(),Some(limit),true,mass)
    }
}
#[derive(Debug,Clone)]
struct ReductionComponentSupport1201 {
    access:ReductionAccess1205,
    messages:PersistentOrdMap<ComponentClass1201,Arc<ComponentMessage1201>>,
    groups:PersistentOrdMap<ReductionFiberKey1194,ReductionGroup1195<ReductionWitness1195>>,
    order:PersistentOrdSet<Option<ReductionWitness1195>>,
    message_rows:usize,
}
impl ReductionComponentSupport1201 {
    fn contract_rows1202(members:&[ComponentClass1201],cut:&ReductionCut1171,prior:&[Arc<PayloadRole1130>],limit:usize,measured_support:bool)->Result<Vec<(ReductionFiberKey1194,ComponentContribution1201),cfmd_allocator::MetadataAllocation>,kernel_query::RelQueryError>{
        let n=cut.end-cut.start;
        let mut input=Vec::with_capacity_in(n,cfmd_allocator::MetadataAllocation);input.resize_with(n,||Vec::new_in(cfmd_allocator::MetadataAllocation));
        for (axis,class) in members{input[*axis].push(prior[cut.start+axis].classes.get_key_value(class).ok_or_else(invalid_key_product1127)?);}
        let mut output=Vec::new_in(cfmd_allocator::MetadataAllocation);
        if input.iter().any(Vec::is_empty){return Ok(output);}
        #[cfg(test)] record_reduction1194(|w|{w.component_contractions1201+=1;w.component_contracted_classes1201+=members.len();});
        for weight in reduce_weights_scoped1204(cut,n,|i|input[i].iter().copied(),Some(limit),measured_support,|_,_,p|p.len() as u64)?{
            let mut key=Vec::with_capacity_in(cut.keys.len(),cfmd_allocator::PersistentAllocation);
            for &(r,c) in &cut.keys{key.push(*weight.witness_row1194(prior,cut.start,r)?.class.get(c).ok_or_else(invalid_key_product1127)?);}
            let mut witness=Vec::with_capacity_in(weight.first.len(),cfmd_allocator::PersistentAllocation);
            for label in &weight.first{witness.push(label.ok_or_else(invalid_key_product1127)?.clone());}
            output.push((key,ComponentContribution1201{witness:Arc::new(witness),annotation:weight.annotation}));
        }output.sort_unstable_by(|a,b|a.0.cmp(&b.0));Ok(output)
    }
    fn change_group(&mut self,cut:&ReductionCut1171,key:&ReductionFiberKey1194,c:&ComponentContribution1201,add:bool,limit:usize)->Result<(),kernel_query::RelQueryError>{
        if add{
            self.message_rows=self.message_rows.checked_add(1).filter(|&n|n<=limit).ok_or_else(invalid_key_product1127)?;
            if !self.groups.contains_key(key.as_slice()){
                if self.groups.len()>=limit{return Err(invalid_key_product1127());}self.groups.insert(key.clone(),ReductionGroup1195::default());
            }
        }else{self.message_rows=self.message_rows.checked_sub(1).ok_or_else(invalid_key_product1127)?;}
        let group=self.groups.get_mut(key.as_slice()).ok_or_else(invalid_key_product1127)?;group.change_first(&c.witness,add)?;
        match (cut.result,&c.annotation){
            (ReductionResult1174::Quotient,ReductionAnnotation1174::Support)=>{},
            (ReductionResult1174::Count,ReductionAnnotation1174::Measured{count,..})=>group.change_count(count,add)?,
            (ReductionResult1174::Sum(_),ReductionAnnotation1174::Measured{sum,nonfinite,..})=>group.change_sum(sum.as_ref(),*nonfinite,add)?,
            _=>return Err(invalid_key_product1127()),
        }
        if !add&&!cut.keys.is_empty()&&group.empty(){self.groups.remove(key);}
        Ok(())
    }
    fn build(spec:&StructuralRole1134,cut:&ReductionCut1171,prior:&[Arc<PayloadRole1130>],atoms:&ProductAtoms1142)->Result<PayloadRole1130,kernel_query::RelQueryError>{
        let _phase=cfmd_allocator::AllocationPhase::start("reduction1201_component_build");
        #[cfg(test)] record_reduction1194(|w|{w.full_builds+=1;w.full_classes+=prior[cut.start..cut.end].iter().map(|r|r.classes.len()).sum::<usize>();});
        let (access,nodes)=ReductionAccess1205::build(cut,prior,true,true)?;
        let mut state=Self{access,messages:Default::default(),groups:Default::default(),order:Default::default(),message_rows:0};let limit=state.access.limit()?;
        if cut.keys.is_empty(){state.groups.insert(reduction_fiber_key1194(&[]),ReductionGroup1195::default());}
        if let Some(tree)=state.access.access1203.as_ref(){
            let anchor=tree.root;
            #[cfg(test)] record_reduction1194(|w|{w.access_trees1203+=1;w.access_indirect_edges1203+=tree.steps.iter().filter(|step|step.parent!=tree.root).count();});
            let mut messages=Vec::new_in(cfmd_allocator::MetadataAllocation);
            for node in nodes.iter().filter(|(axis,_)|*axis==anchor){if let Some(message)=state.anchor_message1202(node,cut,prior,limit)?{
                for (key,c) in message.contributions(){state.change_group(cut,key,c,true,limit)?;}messages.push((node.clone(),message));
            }}
            messages.sort_unstable_by(|a,b|a.0.cmp(&b.0));state.messages=PersistentOrdMap::from_sorted_unique_in1059(messages).ok_or_else(invalid_key_product1127)?;
        }else{
            let mut seen=BTreeSet::new();
            for node in nodes{if seen.contains(&node){continue;}
                let members=state.access.component(node,&mut seen)?;
                for (key,c) in Self::contract_rows1202(&members,cut,prior,limit,true)?{
                    state.change_connected1204(&key,&c.annotation,true,limit)?;
                    state.consider_witness1204(&key,c.witness)?;
                }
            }
        }
        let mut outputs=Vec::with_capacity_in(state.groups.len(),cfmd_allocator::MetadataAllocation);
        for (_,group) in &state.groups{if let Some(output)=group.render_separator(spec,cut,prior,atoms)?{outputs.push(output);}}
        outputs.sort_unstable_by(|a,b|a.0.cmp(&b.0));state.order=PersistentOrdSet::from_sorted_unique_by1065(&outputs,|o|&o.0).ok_or_else(invalid_key_product1127)?;
        let mut builder=PayloadRoleBuilder1190::default();for (_,class) in outputs{builder.push_shared(0,None,class);}
        if spec.optional{let mut class=Vec::with_capacity_in(spec.width,cfmd_allocator::NativeAllocation);class.resize(spec.width,0);builder.push(None,class);}
        let mut role=builder.finish(false);role.reduction1194=Some(ReductionState1195::Component(Arc::new(state)));Ok(role)
    }
    fn anchor_message1202(&self,node:&ComponentClass1201,cut:&ReductionCut1171,prior:&[Arc<PayloadRole1130>],limit:usize)->Result<Option<Arc<ComponentMessage1201>>,kernel_query::RelQueryError>{
        let selected=self.access.anchor_members1202(node)?;
        let mut contributions=Self::contract_rows1202(&selected,cut,prior,limit,false)?;
        if contributions.len()>1{return Err(invalid_key_product1127());}
        Ok(contributions.pop().map(|(key,contribution)|Arc::new(ComponentMessage1201{key,contribution})))
    }
    fn patch_anchors1202(&mut self,cut:&ReductionCut1171,prior:&[Arc<PayloadRole1130>],before:&Self,events:&[ComponentEvent1201],limit:usize)->Result<BTreeSet<ReductionFiberKey1194>,kernel_query::RelQueryError>{
        let tree=Arc::clone(self.access.access1203.as_ref().ok_or_else(invalid_key_product1127)?);
        let mut pending=Vec::with_capacity_in(self.access.plan.incidence.len(),cfmd_allocator::MetadataAllocation);pending.resize_with(self.access.plan.incidence.len(),||Vec::<(ComponentClass1201,u8),_>::new_in(cfmd_allocator::MetadataAllocation));
        for (node,b,a) in events{
            pending[node.0].push((node.clone(),u8::from(b.is_some())|u8::from(a.is_some())*2));
            if b.is_some()&&a.is_none(){self.access.change_index(node,false)?;}
        }
        for (node,b,a) in events{if b.is_none()&&a.is_some(){self.access.change_index(node,true)?;}}
        let empty=Arc::new(Vec::new_in(cfmd_allocator::NativeAllocation));
        // Endpoint bits keep paths in the prior and successor support
        // separate. Shared bucket roots can service both in one traversal.
        for step in tree.steps.iter().rev(){
            let nodes=std::mem::replace(&mut pending[step.child],Vec::new_in(cfmd_allocator::MetadataAllocation));
            let mut keys=Vec::with_capacity_in(nodes.len(),cfmd_allocator::MetadataAllocation);
            for ((_,class),flags) in nodes{keys.push((ReductionComponentPlan1201::key(&step.child_cols,&class),flags));}
            keys.sort_unstable_by(|a,b|a.0.cmp(&b.0));keys.dedup_by(|a,b|{if a.0==b.0{b.1|=a.1;true}else{false}});
            let shared=self.access.index[step.bucket].shares_root_with(&before.access.index[step.bucket]);
            for (key,flags) in keys{
                #[cfg(test)] record_reduction1194(|w|w.anchor_changed_buckets1202+=1);
                let mut count=0usize;
                if shared{
                    if let Some(postings)=self.access.index[step.bucket].get(key.as_slice()){count+=ReductionAccess1205::visit_axis1202(postings,step.parent,&empty,|node|pending[step.parent].push((node.clone(),flags)));}
                }else{
                    if flags&1!=0{if let Some(postings)=before.access.index[step.bucket].get(key.as_slice()){count+=ReductionAccess1205::visit_axis1202(postings,step.parent,&empty,|node|pending[step.parent].push((node.clone(),1)));}}
                    if flags&2!=0{if let Some(postings)=self.access.index[step.bucket].get(key.as_slice()){count+=ReductionAccess1205::visit_axis1202(postings,step.parent,&empty,|node|pending[step.parent].push((node.clone(),2)));}}
                }
                #[cfg(test)] record_reduction1194(|w|w.anchor_postings1202+=count);
                #[cfg(not(test))] let _=count;
            }
        }
        let root_nodes=&mut pending[tree.root];root_nodes.sort_unstable_by(|a,b|a.0.cmp(&b.0));root_nodes.dedup_by(|a,b|a.0==b.0);
        let affected=std::mem::replace(root_nodes,Vec::new_in(cfmd_allocator::MetadataAllocation));
        #[cfg(test)] record_reduction1194(|w|w.anchor_affected1202+=affected.len());
        let mut touched=BTreeSet::new();
        for (node,_) in &affected{if let Some(message)=self.messages.remove(node){for (key,c) in message.contributions(){touched.insert(key.clone());self.change_group(cut,key,c,false,limit)?;}}}
        for (node,_) in affected{if !prior[cut.start+node.0].classes.contains_key(&node.1){continue;}
            if let Some(message)=self.anchor_message1202(&node,cut,prior,limit)?{for (key,c) in message.contributions(){touched.insert(key.clone());self.change_group(cut,key,c,true,limit)?;}if self.messages.insert(node,message).is_some(){return Err(invalid_key_product1127());}}
        }Ok(touched)
    }
    fn set_witness1204(group:&mut ReductionGroup1195<ReductionWitness1195>,witness:ReductionWitness1195){
        if group.firsts.value_at_rank(0)==Some(&witness){return;}
        group.firsts=Default::default();group.firsts.insert(witness);
    }
    fn consider_witness1204(&mut self,key:&[i64],witness:ReductionWitness1195)->Result<(),kernel_query::RelQueryError>{
        let group=self.groups.get_mut(key).ok_or_else(invalid_key_product1127)?;
        if group.firsts.value_at_rank(0).is_none_or(|old|&witness<old){Self::set_witness1204(group,witness);}Ok(())
    }
    fn change_connected1204(&mut self,key:&ReductionFiberKey1194,annotation:&ReductionAnnotation1174,add:bool,limit:usize)->Result<(),kernel_query::RelQueryError>{
        let ReductionAnnotation1174::Measured{count,sum,nonfinite}=annotation else{return Err(invalid_key_product1127());};
        if *nonfinite{return Err(kernel_aggregate::AggregateError::NonFiniteInput.into());}
        if count.is_zero(){return Err(invalid_key_product1127());}
        if !self.groups.contains_key(key.as_slice()){
            if !add||self.groups.len()>=limit{return Err(invalid_key_product1127());}
            self.groups.insert(key.clone(),ReductionGroup1195::default());
        }
        let group=self.groups.get_mut(key.as_slice()).ok_or_else(invalid_key_product1127)?;
        group.change_count(count,add)?;group.change_sum(sum.as_ref(),false,add)?;
        if group.count.is_zero(){if key.is_empty(){group.firsts=Default::default();}else{self.groups.remove(key);}}
        Ok(())
    }
    fn term1204(&self,cut:&ReductionCut1171,prior:&[Arc<PayloadRole1130>],node:&ComponentClass1201,known:&BTreeMap<usize,i64>,limit:usize,mass:impl Fn(usize,&ProductClass1128,&PayloadPostings1189)->u64)->Result<Vec<(ReductionFiberKey1194,ComponentContribution1201),cfmd_allocator::MetadataAllocation>,kernel_query::RelQueryError>{
        let n=cut.end-cut.start;let mut output=Vec::new_in(cfmd_allocator::MetadataAllocation);
        for weight in self.access.weights1205(cut,prior,node,known,limit,mass)?{
            let mut key=Vec::with_capacity_in(cut.keys.len(),cfmd_allocator::PersistentAllocation);
            for &(r,c) in &cut.keys{key.push(*weight.witness_row1194(prior,cut.start,r)?.class.get(c).ok_or_else(invalid_key_product1127)?);}
            let mut witness=Vec::with_capacity_in(n,cfmd_allocator::PersistentAllocation);
            for label in &weight.first{witness.push(label.ok_or_else(invalid_key_product1127)?.clone());}
            output.push((key,ComponentContribution1201{witness:Arc::new(witness),annotation:weight.annotation}));
        }Ok(output)
    }
    fn known_group1204(&self,cut:&ReductionCut1171,key:&[i64])->Result<BTreeMap<usize,i64>,kernel_query::RelQueryError>{
        if key.len()!=cut.keys.len(){return Err(invalid_key_product1127());}let mut known=BTreeMap::new();
        for (&(r,c),&word) in cut.keys.iter().zip(key){let v=self.access.plan.bindings[r-cut.start].iter().find(|&&(_,col)|col==c).map(|&(v,_)|v).ok_or_else(invalid_key_product1127)?;
            if known.insert(v,word).is_some_and(|old|old!=word){return Err(invalid_key_product1127());}}
        Ok(known)
    }
    fn witness_valid1204(&self,cut:&ReductionCut1171,prior:&[Arc<PayloadRole1130>],key:&[i64],witness:&ReductionWitness1195)->Result<bool,kernel_query::RelQueryError>{
        let mut known=self.known_group1204(cut,key)?;
        if witness.len()!=cut.end-cut.start{return Err(invalid_key_product1127());}
        for (i,label) in witness.iter().enumerate(){let Some(row)=prior[cut.start+i].rows.0.get(label)else{return Ok(false);};
            if !self.access.plan.accepts(i,&row.class){return Ok(false);}
            for &(v,c) in &self.access.plan.bindings[i]{let word=row.class[c];if known.insert(v,word).is_some_and(|old|old!=word){return Ok(false);}}
        }Ok(true)
    }
    // Search only a lost group's support. A small retained projection bucket
    // supplies candidate roots directly; otherwise ordered first-role search
    // stops at the first feasible class. The latter has an explicit worst-case
    // scan, rather than a hidden complete connected-component rebuild.
    fn repair_witness1204(&self,cut:&ReductionCut1171,prior:&[Arc<PayloadRole1130>],key:&[i64],limit:usize,previous:&ReductionWitness1195,candidate:Option<ReductionWitness1195>)->Result<ReductionWitness1195,kernel_query::RelQueryError>{
        #[cfg(test)] record_reduction1194(|w|w.witness_searches1204+=1);
        let known=self.known_group1204(cut,key)?;
        let upper=candidate.as_ref().and_then(|w|w.first()).cloned();let mut best=candidate;
        let mut consider=|node:&ComponentClass1201|->Result<bool,kernel_query::RelQueryError>{
            #[cfg(test)] record_reduction1194(|w|w.witness_conditioned1204+=1);
            let terms=self.term1204(cut,prior,node,&known,limit,|_,_,p|p.len() as u64)?;
            let mut found=false;for (group,c) in terms{if group.as_slice()!=key{return Err(invalid_key_product1127());}found=true;
                if best.as_ref().is_none_or(|w|&c.witness<w){best=Some(c.witness);}}
            Ok(found)
        };
        let mut used_bucket=false;
        if let Some(bucket)=self.access.plan.projection_bucket{
            let axis=self.access.plan.edges[bucket].0;
            let cols=&self.access.plan.incidence[axis].iter().find(|(i,_)|*i==bucket).ok_or_else(invalid_key_product1127)?.1;
            let mut projected=Vec::with_capacity_in(cols.len(),cfmd_allocator::NativeAllocation);
            for &col in cols{let v=self.access.plan.bindings[axis].iter().find(|&&(_,c)|c==col).map(|&(v,_)|v).ok_or_else(invalid_key_product1127)?;projected.push(*known.get(&v).ok_or_else(invalid_key_product1127)?);}
            if let Some(postings)=self.access.index[bucket].get(projected.as_slice()){
                if postings.len()<=64{used_bucket=true;for node in postings.iter(){
                    #[cfg(test)] record_reduction1194(|w|w.witness_rows1204+=1);
                    consider(node)?;}}
            }
        }
        if !used_bucket{
            let role=&prior[cut.start];
            // Every tuple whose earliest labels are unchanged was present in
            // the prior endpoint and is >= its old winner. All other tuples
            // are covered by insertion/earliest-change candidates. If the
            // candidate was earlier, the caller has already returned it.
            let start=role.rows.0.rank_before(previous.first().ok_or_else(invalid_key_product1127)?);
            #[cfg(test)] record_reduction1194(|w|w.witness_prefix_skipped1204+=start);
            for (label,row) in role.rows.0.iter_from_rank1103(start){
                if upper.as_ref().is_some_and(|u|label>u){break;}
                #[cfg(test)] record_reduction1194(|w|w.witness_rows1204+=1);
                if !self.access.plan.accepts(0,&row.class)||!self.access.plan.bindings[0].iter().all(|&(v,c)|known.get(&v).is_none_or(|word|row.class.get(c)==Some(word))){continue;}
                if role.classes.get(&row.class).and_then(|p|p.at(0))!=Some(label){continue;}
                if consider(&(0,Arc::clone(&row.class)))?{break;}
            }
        }
        best.ok_or_else(invalid_key_product1127)
    }
    fn patch_connected1204(&mut self,cut:&ReductionCut1171,prior:&[Arc<PayloadRole1130>],old_prior:&[Arc<PayloadRole1130>],before:&Self,events:&[ComponentEvent1201],limit:usize)->Result<BTreeSet<ReductionFiberKey1194>,kernel_query::RelQueryError>{
        let mut touched=BTreeSet::new();if events.is_empty(){return Ok(touched);}
        #[cfg(test)] record_reduction1194(|w|w.component_mass_patches1201+=usize::from(events.iter().all(|(_,b,a)|matches!((b,a),(Some((_,b)),Some((_,a))) if b==a))));
        let old_limit=before.access.limit()?;let empty=BTreeMap::new();
        // Both endpoints remain immutable while their incidence changes are
        // applied to the private target index. No component membership owner
        // survives initial construction.
        for (node,b,a) in events{if b.is_some()&&a.is_none(){self.access.change_index(node,false)?;}}
        for (node,b,a) in events{if b.is_none()&&a.is_some(){self.access.change_index(node,true)?;}}
        // Retractions telescope old -> pointwise minimum in axis order.
        // Insertions telescope minimum -> new in the same axis order. Each
        // term is a sub-bag of a single endpoint, so it cannot transiently
        // activate a nonfinite tuple absent from both endpoints.
        for (node,b,a) in events{
            let b=b.as_ref().map_or(0,|(m,_)|*m);let a=a.as_ref().map_or(0,|(m,_)|*m);if b<=a{continue;}let axis=node.0;
            let terms=before.term1204(cut,old_prior,node,&empty,old_limit,|i,k,p|{
                if i==axis{b-a}else if i<axis{(p.len() as u64).min(prior[cut.start+i].classes.get(k).map_or(0,|p|p.len() as u64))}else{p.len() as u64}
            })?;
            #[cfg(test)] record_reduction1194(|w|w.structural_subtractions1204+=1);
            for (key,c) in terms{self.change_connected1204(&key,&c.annotation,false,old_limit)?;touched.insert(key);}
        }
        let mut candidates=BTreeMap::<ReductionFiberKey1194,ReductionWitness1195>::new();
        let mut candidate=|key:ReductionFiberKey1194,witness:ReductionWitness1195|{
            #[cfg(test)] record_reduction1194(|w|w.witness_candidates1204+=1);
            candidates.entry(key).and_modify(|old|{if &witness<old{*old=Arc::clone(&witness);}}).or_insert(witness);
        };
        for (node,b,a) in events{
            let b=b.as_ref().map_or(0,|(m,_)|*m);let a=a.as_ref().map_or(0,|(m,_)|*m);if a<=b{continue;}let axis=node.0;
            let terms=self.term1204(cut,prior,node,&empty,limit,|i,k,p|{
                if i==axis{a-b}else if i>axis{(p.len() as u64).min(old_prior[cut.start+i].classes.get(k).map_or(0,|p|p.len() as u64))}else{p.len() as u64}
            })?;
            #[cfg(test)] record_reduction1194(|w|w.structural_additions1204+=1);
            for (key,c) in terms{self.change_connected1204(&key,&c.annotation,true,limit)?;touched.insert(key.clone());candidate(key,c.witness);}
        }
        // An existing class can change its first occurrence without changing
        // multiplicity. This is a witness-only event, not an aggregate delta.
        for (node,b,a) in events{if matches!((b,a),(Some((_,b)),Some((_,a))) if b!=a){
            for (key,_) in before.term1204(cut,old_prior,node,&empty,old_limit,|_,_,p|p.len() as u64)?{touched.insert(key);}
            for (key,c) in self.term1204(cut,prior,node,&empty,limit,|_,_,p|p.len() as u64)?{touched.insert(key.clone());candidate(key,c.witness);}
        }}
        for key in &touched{
            let Some(group)=self.groups.get(key.as_slice())else{continue;};if group.count.is_zero(){continue;}
            let previous=before.groups.get(key.as_slice()).and_then(|g|g.firsts.value_at_rank(0));
            let added=candidates.remove(key);
            let witness=if let Some(previous)=previous{
                if self.witness_valid1204(cut,prior,key,previous)?{
                    match added{Some(a) if &a<previous=>a,_=>Arc::clone(previous)}
                }else if added.as_ref().is_some_and(|a|a<=previous){
                    #[cfg(test)] record_reduction1194(|w|w.witness_candidate_shortcuts1204+=1);
                    added.ok_or_else(invalid_key_product1127)?
                }else{self.repair_witness1204(cut,prior,key,limit,previous,added)?}
            }else{added.ok_or_else(invalid_key_product1127)?};
            Self::set_witness1204(self.groups.get_mut(key.as_slice()).ok_or_else(invalid_key_product1127)?,witness);
        }
        Ok(touched)
    }
    fn patch(spec:&StructuralRole1134,cut:&ReductionCut1171,prior:&[Arc<PayloadRole1130>],old_prior:&[Arc<PayloadRole1130>],old:&Arc<PayloadRole1130>,atoms:&ProductAtoms1142)->Result<Arc<PayloadRole1130>,kernel_query::RelQueryError>{
        let _phase=cfmd_allocator::AllocationPhase::start("reduction1201_component_patch");
        let Some(ReductionState1195::Component(before))=&old.reduction1194 else{return Err(invalid_key_product1127());};
        let mut state=before.as_ref().clone();let mut events=Vec::new_in(cfmd_allocator::MetadataAllocation);let mut status=Ok(());
        #[cfg(test)] let mut callbacks=0;
        for axis in 0..cut.end-cut.start{old_prior[cut.start+axis].classes.visit_exact_changes(&prior[cut.start+axis].classes,|class,b,a|{
            #[cfg(test)] {callbacks+=1;}
            if status.is_err(){return;}
            if b.is_some()!=a.is_some()&&ReductionSeparatorSupport1195::visible(cut,axis,class){let next=if a.is_some(){state.access.visible.checked_add(1)}else{state.access.visible.checked_sub(1)};let Some(next)=next else{status=Err(invalid_key_product1127());return;};state.access.visible=next;}
            let b=reduction_class_state1194(b);let a=reduction_class_state1194(a);
            if b!=a&&state.access.plan.accepts(axis,class){events.push(((axis,Arc::clone(class)),b,a));}
        });}
        status?;let limit=state.access.limit()?;
        #[cfg(test)] record_reduction1194(|w|{w.patches+=1;w.component_patches1201+=1;w.diff_callbacks+=callbacks;w.changed_classes+=events.len();});
        if state.access.access1203.is_some(){
            let touched=if cut.result==ReductionResult1174::Quotient&&events.iter().all(|(_,b,a)|matches!((b,a),(Some((_,b)),Some((_,a))) if b==a)){BTreeSet::new()}else{state.patch_anchors1202(cut,prior,before,&events,limit)?};
            return state.publish(spec,cut,prior,old_prior,old,before,atoms,touched);
        }
        let touched=state.patch_connected1204(cut,prior,old_prior,before,&events,limit)?;
        state.publish(spec,cut,prior,old_prior,old,before,atoms,touched)
    }
    fn publish(mut self,spec:&StructuralRole1134,cut:&ReductionCut1171,prior:&[Arc<PayloadRole1130>],old_prior:&[Arc<PayloadRole1130>],old:&Arc<PayloadRole1130>,before:&Self,atoms:&ProductAtoms1142,touched:BTreeSet<ReductionFiberKey1194>)->Result<Arc<PayloadRole1130>,kernel_query::RelQueryError>{
        let state=&mut self;let limit=state.access.limit()?;
        if state.groups.len()>limit||state.message_rows>limit{return Err(invalid_key_product1127());}
        #[cfg(test)] record_reduction1194(|w|w.affected_groups1195+=touched.len());
        let mut role=old.as_ref().clone();let mut removals=Vec::new_in(cfmd_allocator::MetadataAllocation);let mut insertions=Vec::new_in(cfmd_allocator::MetadataAllocation);
        for key in touched{
            let b=match before.groups.get(key.as_slice()){Some(g)=>g.render_separator(spec,cut,old_prior,atoms)?,None=>None};
            let a=match state.groups.get(key.as_slice()){Some(g)=>g.render_separator(spec,cut,prior,atoms)?,None=>None};
            if b!=a{#[cfg(test)] record_reduction1194(|w|w.output_changes+=1);if let Some(b)=b{removals.push(b);}if let Some(a)=a{insertions.push(a);}}
        }
        for (label,class) in removals{let rank=state.order.rank_of(&label).ok_or_else(invalid_key_product1127)?;let row=role.remove_at1189(rank).ok_or_else(invalid_key_product1127)?;if row.class!=class||row.handle.is_some()||!state.order.remove(&label){return Err(invalid_key_product1127());}}
        for (label,class) in insertions{let rank=state.order.rank_before(&label);if !state.order.insert(label){return Err(invalid_key_product1127());}role.insert_at1189(rank,0,None,class);}
        role.reduction1194=Some(ReductionState1195::Component(Arc::new(self)));Ok(Arc::new(role))
    }
}

#[cfg(test)]
fn component_class1201(x:i64,y:i64,z:i64,raw:i64,value:f64)->ProductClass1128{
    let mut row=Vec::new_in(cfmd_allocator::NativeAllocation);row.extend([1,x,y,z,raw,ProductWord1142::F64.encode(&Value::F64Bits(value.to_bits())).unwrap()]);Arc::new(row)
}
#[cfg(test)]
fn component_cut1201(result:ReductionResult1174,grouped:bool)->(Arc<ReductionCut1171>,StructuralRole1134){
    let keys=if grouped{vec![(0,4),(1,4)]}else{vec![]};let cut=Arc::new(ReductionCut1171{start:0,end:3,gate:(0,0),edges:vec![((0,1),(1,1)),((1,2),(2,2)),((0,3),(2,3))],hidden:vec![false;3],raw:keys.clone(),keys,result});
    let spec=StructuralRole1134{kind:StructuralRoleKind1134::Reduction1171{cut:Arc::clone(&cut)},width:2+cut.keys.len()+usize::from(result!=ReductionResult1174::Quotient),optional:true,predicates:vec![],atom_predicates:vec![],order_predicates:vec![]};(cut,spec)
}
#[cfg(test)]
#[test]
fn cont1201_component_sparse_n4096(){
    let n=4096usize;let atoms=ProductAtoms1142::default();
    let roles=(0..3).map(|axis|{let mut b=PayloadRoleBuilder1190::default();for i in 0..n{b.push_shared(0,PayloadHandle1130{slot:i,generation:1},component_class1201(i as i64,i as i64,i as i64,(axis*n+i) as i64,[1e16,1.,-1e16,2.][i%4]));}Arc::new(b.finish(false))}).collect::<Vec<_>>();
    let mut checks=0;
    for grouped in [false,true]{for result in [ReductionResult1174::Count,ReductionResult1174::Sum((1,5)),ReductionResult1174::Quotient]{
        let (cut,spec)=component_cut1201(result,grouped);assert!(ReductionJunctionPlan1196::compile(&cut).unwrap().is_none());
        let old=Arc::new(structural_reduction1171(&spec,&roles,&atoms).unwrap());let Some(ReductionState1195::Component(a))=&old.reduction1194 else{panic!("not component");};assert!(a.messages.is_empty());assert_eq!(a.groups.len(),if grouped{n}else{1});assert_eq!(a.message_rows,0);assert_eq!(*old,reduction_contract_role1194(&spec,&cut,&roles,&atoms).unwrap());checks+=1;
        let mut next=roles.clone();let r=Arc::make_mut(&mut next[1]);let before=r.remove_at1189(0).unwrap();r.insert_at1189(0,before.branch,before.handle,component_class1201(0,0,0,n as i64,0.5));r.push_shared(0,PayloadHandle1130{slot:n,generation:1},component_class1201(0,0,0,n as i64,0.5));
        take_reduction_work1194();let census=cfmd_allocator::KernelAllocationCensus::snapshot();let patched=ReductionComponentSupport1201::patch(&spec,&cut,&next,&roles,&old,&atoms).unwrap();let after=cfmd_allocator::KernelAllocationCensus::snapshot();let work=take_reduction_work1194();
        assert_eq!(work.full_builds,0);assert_eq!(work.component_members1201,0);assert_eq!(work.component_contractions1201,0);assert_eq!(work.structural_subtractions1204,1);assert_eq!(work.structural_additions1204,1);assert_eq!(*patched,reduction_contract_role1194(&spec,&cut,&next,&atoms).unwrap());checks+=1;
        let Some(ReductionState1195::Component(b))=&patched.reduction1194 else{panic!("not component");};let shared=a.groups.shared_structural_node_count_with(&b.groups);let total=a.groups.structural_node_count();if grouped{assert!(shared*10>total*9);}
        println!("CONT1201_COMPONENT_N4096 grouped={grouped} result={result:?} n={n} shared={shared}/{total} persistent_requested={} metadata_requested={} native_requested={} work={work:?} PASS",after.persistent.requested_bytes-census.persistent.requested_bytes,after.metadata.requested_bytes-census.metadata.requested_bytes,after.native.requested_bytes-census.native.requested_bytes);
        let mut bridge=next.clone();Arc::make_mut(&mut bridge[0]).push_shared(0,PayloadHandle1130{slot:n+1,generation:1},component_class1201(0,0,1,100000,1.));Arc::make_mut(&mut bridge[1]).push_shared(0,PayloadHandle1130{slot:n+1,generation:1},component_class1201(0,1,0,100001,1.));
        take_reduction_work1194();let merged=ReductionComponentSupport1201::patch(&spec,&cut,&bridge,&next,&patched,&atoms).unwrap();let work=take_reduction_work1194();assert_eq!(work.component_members1201,0);assert_eq!(work.structural_additions1204,2);assert_eq!(*merged,reduction_contract_role1194(&spec,&cut,&bridge,&atoms).unwrap());checks+=1;
        take_reduction_work1194();let split=ReductionComponentSupport1201::patch(&spec,&cut,&next,&bridge,&merged,&atoms).unwrap();let work=take_reduction_work1194();assert_eq!(work.component_members1201,0);assert_eq!(work.structural_subtractions1204,2);assert_eq!(*split,*patched);checks+=1;
        let restored=ReductionComponentSupport1201::patch(&spec,&cut,&roles,&next,&split,&atoms).unwrap();assert_eq!(*restored,*old);assert_eq!(*old,reduction_contract_role1194(&spec,&cut,&roles,&atoms).unwrap());checks+=2;
    }}println!("CONT1201_COMPONENT_SPARSE checks={checks} PASS");
}
#[cfg(test)]
#[test]
fn cont1201_component_finite_oracle(){
    let atoms=ProductAtoms1142::default();let make=|axis:usize,mask:usize|{let mut b=PayloadRoleBuilder1190::default();for i in 0..4{if mask&(1<<i)!=0{let a=(i&1) as i64;let c=(i>>1) as i64;let (x,y,z)=match axis{0=>(a,0,c),1=>(a,c,0),_=>(0,a,c)};b.push_shared(0,PayloadHandle1130{slot:i,generation:1},component_class1201(x,y,z,(i%2) as i64,[1e16,1.,-1e16,2.][i]));}}Arc::new(b.finish(false))};
    let mut cases=0;
    for grouped in [false,true]{for result in [ReductionResult1174::Count,ReductionResult1174::Sum((1,5)),ReductionResult1174::Quotient]{let (cut,spec)=component_cut1201(result,grouped);
        let mut roles=vec![make(0,0),make(1,0),make(2,0)];let mut old=Arc::new(structural_reduction1171(&spec,&roles,&atoms).unwrap());
        for step in 0..192usize{let mut next=roles.clone();let axis=step%3;next[axis]=make(axis,(step*13+step/3)%16);let patched=ReductionComponentSupport1201::patch(&spec,&cut,&next,&roles,&old,&atoms).unwrap();
            // Explicit row combinations independent of the contraction and
            // component partition; tuple iteration fixes earliest witness.
            let mut groups=BTreeMap::<Vec<i64>,(Vec<i64>,i64,kernel_aggregate::ExactF64Sum)>::new();
            for a in next[0].rows.iter(){for b in next[1].rows.iter(){for c in next[2].rows.iter(){if a.class[1]!=b.class[1]||b.class[2]!=c.class[2]||a.class[3]!=c.class[3]{continue;}let k=if grouped{vec![a.class[4],b.class[4]]}else{vec![]};let entry=groups.entry(k.clone()).or_insert_with(||(k,0,Default::default()));entry.1+=1;let Value::F64Bits(bits)=ProductWord1142::F64.decode(b.class[5]).unwrap()else{panic!()};entry.2.add(f64::from_bits(bits)).unwrap();}}}
            // Compare class multisets here; full independent contraction also
            // checks exact emitted order and sentinel on every transition.
            let mut expected=groups.into_values().map(|(key,count,sum)|{let mut out=vec![1,0];out.extend(key);match result{ReductionResult1174::Count=>out.push(count),ReductionResult1174::Sum(_)=>out.push(ProductWord1142::F64.encode(&Value::F64Bits(sum.finish().to_bits())).unwrap()),_=>{}}out}).collect::<Vec<_>>();
            if expected.is_empty()&&!grouped&&result!=ReductionResult1174::Quotient{expected.push(vec![1,0,0]);}expected.push(vec![0;spec.width]);expected.sort_unstable();let mut actual=patched.rows.iter().map(|r|r.class.to_vec()).collect::<Vec<_>>();actual.sort_unstable();assert_eq!(actual,expected,"step={step} grouped={grouped} result={result:?}");assert_eq!(*patched,reduction_contract_role1194(&spec,&cut,&next,&atoms).unwrap());
            let rebuilt=structural_reduction1171(&spec,&next,&atoms).unwrap();assert_eq!(*patched,rebuilt);roles=next;old=patched;cases+=1;
        }
    }}println!("CONT1201_COMPONENT_FINITE cases={cases} PASS");
}

#[cfg(test)]
#[test]
fn cont1201_component_mass_n4096(){
    let n=4096usize;let atoms=ProductAtoms1142::default();let roles=(0..3).map(|axis|{let mut b=PayloadRoleBuilder1190::default();for i in 0..n{let v=i as i64;let (x,y,z)=match axis{0=>(0,0,v),1=>(0,v,0),_=>(0,v,v)};b.push_shared(0,PayloadHandle1130{slot:i,generation:1},component_class1201(x,y,z,(axis*n+i) as i64,[1e16,1.,-1e16,2.][i%4]));}Arc::new(b.finish(false))}).collect::<Vec<_>>();
    let mut checks=0;
    for grouped in [false,true]{let grouped_roles=if grouped{Some((0..3).map(|axis|{let mut b=PayloadRoleBuilder1190::default();for row in roles[axis].rows.iter(){let mut class=row.class.as_ref().clone();class[4]=0;b.push_shared(0,row.handle,Arc::new(class));}Arc::new(b.finish(false))}).collect::<Vec<_>>())}else{None};let roles=grouped_roles.as_ref().unwrap_or(&roles);
    for result in [ReductionResult1174::Count,ReductionResult1174::Sum((1,5)),ReductionResult1174::Quotient]{let (cut,spec)=component_cut1201(result,grouped);let old=Arc::new(structural_reduction1171(&spec,&roles,&atoms).unwrap());let Some(ReductionState1195::Component(a))=&old.reduction1194 else{panic!("not component")};assert_eq!(a.access.access1203.as_ref().map(|tree|tree.root),if grouped{None}else{Some(2)});assert_eq!(a.messages.len(),if grouped{0}else{n});assert_eq!(*old,reduction_contract_role1194(&spec,&cut,&roles,&atoms).unwrap());checks+=1;
        let mut next=roles.clone();let r=Arc::make_mut(&mut next[2]);let class=Arc::clone(&r.rows[7].class);r.push_shared(0,PayloadHandle1130{slot:n,generation:1},class);
        take_reduction_work1194();let census=cfmd_allocator::KernelAllocationCensus::snapshot();let patched=ReductionComponentSupport1201::patch(&spec,&cut,&next,&roles,&old,&atoms).unwrap();let after=cfmd_allocator::KernelAllocationCensus::snapshot();let work=take_reduction_work1194();if grouped{assert_eq!(work.component_mass_patches1201,1);assert_eq!(work.component_members1201,0);assert_eq!(work.component_contractions1201,0);assert_eq!(work.component_conditioned_classes1201,3);assert_eq!(work.component_conditioned_postings1201,2);}else{let measured=usize::from(result!=ReductionResult1174::Quotient);assert_eq!(work.anchor_affected1202,measured);assert_eq!(work.anchor_slices1202,measured);assert_eq!(work.component_contracted_classes1201,3*measured);assert_eq!(work.component_members1201,0);}assert_eq!(*patched,reduction_contract_role1194(&spec,&cut,&next,&atoms).unwrap());checks+=1;
        let Some(ReductionState1195::Component(b))=&patched.reduction1194 else{panic!("not component")};for (a,b) in a.access.index.iter().zip(&b.access.index){assert!(a.shares_root_with(b));}if grouped{assert!(b.messages.is_empty());}else{assert!(Arc::ptr_eq(a.messages.iter().next().unwrap().1,b.messages.iter().next().unwrap().1));}
        println!("CONT1201_COMPONENT_MASS_N4096 grouped={grouped} result={result:?} n={n} persistent_requested={} metadata_requested={} native_requested={} work={work:?} PASS",after.persistent.requested_bytes-census.persistent.requested_bytes,after.metadata.requested_bytes-census.metadata.requested_bytes,after.native.requested_bytes-census.native.requested_bytes);
        let mut next2=next.clone();for axis in [0,1,2]{let r=Arc::make_mut(&mut next2[axis]);let class=Arc::clone(&r.rows[7].class);r.push_shared(0,PayloadHandle1130{slot:n+1,generation:1},class);}
        let p2=ReductionComponentSupport1201::patch(&spec,&cut,&next2,&next,&patched,&atoms).unwrap();assert_eq!(*p2,reduction_contract_role1194(&spec,&cut,&next2,&atoms).unwrap());checks+=1;
        let restored=ReductionComponentSupport1201::patch(&spec,&cut,&roles,&next2,&p2,&atoms).unwrap();assert_eq!(*restored,*old);assert_eq!(*old,reduction_contract_role1194(&spec,&cut,&roles,&atoms).unwrap());checks+=2;
        // A structural deletion following the signed path must retract the
        // updated cached annotation, not its original build-time mass.
        let mut removed=next2.clone();let r=Arc::make_mut(&mut removed[2]);r.remove_at1189(7).unwrap();let p3=ReductionComponentSupport1201::patch(&spec,&cut,&removed,&next2,&p2,&atoms).unwrap();assert_eq!(*p3,reduction_contract_role1194(&spec,&cut,&removed,&atoms).unwrap());checks+=1;
    }}println!("CONT1201_COMPONENT_MASS checks={checks} PASS");
}


#[cfg(test)]
#[test]
fn cont1202_anchor_structural_n4096(){
    let n=4096usize;let atoms=ProductAtoms1142::default();
    let roles=(0..3).map(|axis|{let mut b=PayloadRoleBuilder1190::default();for i in 0..n{let v=i as i64;let (x,y,z)=match axis{0=>(0,0,v),1=>(0,v,0),_=>(0,v,v)};b.push_shared(0,PayloadHandle1130{slot:i,generation:1},component_class1201(x,y,z,(axis*n+i) as i64,[1e16,1.,-1e16,2.][i%4]));}Arc::new(b.finish(false))}).collect::<Vec<_>>();
    let mut checks=0;
    for grouped in [false,true]{for result in [ReductionResult1174::Count,ReductionResult1174::Sum((1,5)),ReductionResult1174::Quotient]{
        let (cut0,mut spec)=component_cut1201(result,false);let mut cut=cut0.as_ref().clone();if grouped{cut.keys=vec![(2,4)];cut.raw=cut.keys.clone();spec.width+=1;}
        let cut=Arc::new(cut);spec.kind=StructuralRoleKind1134::Reduction1171{cut:Arc::clone(&cut)};
        let mut current=roles.clone();let mut old=Arc::new(structural_reduction1171(&spec,&current,&atoms).unwrap());
        let Some(ReductionState1195::Component(initial))=&old.reduction1194 else{panic!("not component")};assert_eq!(initial.access.access1203.as_ref().map(|tree|tree.root),Some(2));assert_eq!(initial.messages.len(),n);
        assert_eq!(*old,reduction_contract_role1194(&spec,&cut,&current,&atoms).unwrap());checks+=1;
        let pinned=old.clone();
        for step in 0..8{let mut next=current.clone();match step{
            0=>{Arc::make_mut(&mut next[0]).remove_at1189(0).unwrap();},
            1=>{let row=&roles[0].rows[0];Arc::make_mut(&mut next[0]).push_shared(0,row.handle,Arc::clone(&row.class));},
            2=>{let r=Arc::make_mut(&mut next[1]);let row=r.remove_at1189(7).unwrap();r.insert_at1189(0,0,row.handle,component_class1201(0,7,0,999999,0.5));},
            3=>{let r=Arc::make_mut(&mut next[1]);let class=Arc::clone(&r.rows[7].class);r.insert_at1189(0,0,PayloadHandle1130{slot:n,generation:1},class);},
            4=>{Arc::make_mut(&mut next[2]).remove_at1189(7).unwrap();},
            5=>{let row=&roles[2].rows[7];Arc::make_mut(&mut next[2]).push_shared(0,row.handle,Arc::clone(&row.class));},
            6=>{for axis in [0,1,2]{let r=Arc::make_mut(&mut next[axis]);let row=r.remove_at1189(0).unwrap();r.push_shared(0,row.handle,row.class);}},
            _=>{next=roles.clone();},
        }
        take_reduction_work1194();let census=cfmd_allocator::KernelAllocationCensus::snapshot();let begin=std::time::Instant::now();let patched=ReductionComponentSupport1201::patch(&spec,&cut,&next,&current,&old,&atoms).unwrap();let ms=begin.elapsed().as_secs_f64()*1000.;let after=cfmd_allocator::KernelAllocationCensus::snapshot();let work=take_reduction_work1194();
        assert_eq!(work.component_members1201,0);assert_eq!(work.full_builds,0);assert!(work.anchor_affected1202<=8&&work.component_contracted_classes1201<=40,"step={step} {work:?}");
        assert_eq!(*patched,reduction_contract_role1194(&spec,&cut,&next,&atoms).unwrap());checks+=1;
        let Some(ReductionState1195::Component(before))=&old.reduction1194 else{panic!()};let Some(ReductionState1195::Component(after_state))=&patched.reduction1194 else{panic!()};let shared=before.messages.shared_structural_node_count_with(&after_state.messages);let pages=before.messages.structural_node_count();assert!(shared*10>pages*9);
        println!("CONT1202_ANCHOR_N4096 grouped={grouped} result={result:?} step={step} shared={shared}/{pages} ms={ms:.3} persistent_requested={} metadata_requested={} native_requested={} work={work:?} PASS",after.persistent.requested_bytes-census.persistent.requested_bytes,after.metadata.requested_bytes-census.metadata.requested_bytes,after.native.requested_bytes-census.native.requested_bytes);
        current=next;old=patched;
        }assert_eq!(*old,*pinned);checks+=1;
    }}println!("CONT1202_ANCHOR_STRUCTURAL checks={checks} PASS");
}

#[cfg(test)]
#[test]
fn cont1202_anchor_raw_witness_and_nonfinite(){
    let n=128usize;let atoms=ProductAtoms1142::default();
    let mk=|axis:usize,i:usize,value:f64|{let v=i as i64;let (x,y,z)=match axis{0=>(0,0,v),1=>(0,v,0),_=>(0,v,v)};let mut class=component_class1201(x,y,z,(i%2) as i64,value).as_ref().clone();class.push((100+i) as i64);Arc::new(class)};
    let roles=(0..3).map(|axis|{let mut b=PayloadRoleBuilder1190::default();for i in 0..n{b.push_shared(0,PayloadHandle1130{slot:i,generation:1},mk(axis,i,1.));}Arc::new(b.finish(false))}).collect::<Vec<_>>();
    let (cut0,mut spec)=component_cut1201(ReductionResult1174::Sum((1,5)),false);let mut cut=cut0.as_ref().clone();cut.keys=vec![(2,4)];cut.raw=vec![(2,6)];let cut=Arc::new(cut);spec.width+=1;spec.kind=StructuralRoleKind1134::Reduction1171{cut:Arc::clone(&cut)};
    let mut current=roles.clone();let mut old=Arc::new(structural_reduction1171(&spec,&current,&atoms).unwrap());let mut checks=0;
    let explicit=|input:&[Arc<PayloadRole1130>]|{
        let mut order=Vec::<i64>::new();let mut groups=BTreeMap::<i64,(i64,kernel_aggregate::ExactF64Sum)>::new();
        for a in input[0].rows.iter(){for b in input[1].rows.iter(){if a.class[1]!=b.class[1]{continue;}for c in input[2].rows.iter(){if b.class[2]!=c.class[2]||a.class[3]!=c.class[3]{continue;}let k=c.class[4];let entry=groups.entry(k).or_insert_with(||{order.push(k);(c.class[6],Default::default())});let Value::F64Bits(bits)=ProductWord1142::F64.decode(b.class[5]).unwrap()else{panic!()};entry.1.add(f64::from_bits(bits)).unwrap();}}}
        let mut out=order.into_iter().map(|k|{let (raw,sum)=&groups[&k];vec![1,0,*raw,ProductWord1142::F64.encode(&Value::F64Bits(sum.finish().to_bits())).unwrap()]}).collect::<Vec<_>>();out.push(vec![0;4]);out
    };
    for step in 0..8{let mut next=current.clone();let axis=step%3;let r=Arc::make_mut(&mut next[axis]);let row=r.remove_at1189(0).unwrap();r.push_shared(0,row.handle,row.class);let patched=ReductionComponentSupport1201::patch(&spec,&cut,&next,&current,&old,&atoms).unwrap();assert_eq!(patched.rows.iter().map(|r|r.class.to_vec()).collect::<Vec<_>>(),explicit(&next));assert_eq!(*patched,reduction_contract_role1194(&spec,&cut,&next,&atoms).unwrap());current=next;old=patched;checks+=1;}
    let mut dormant=current.clone();Arc::make_mut(&mut dormant[1]).push_shared(0,PayloadHandle1130{slot:n,generation:1},mk(1,n,f64::NAN));let with_dormant=ReductionComponentSupport1201::patch(&spec,&cut,&dormant,&current,&old,&atoms).unwrap();assert_eq!(*with_dormant,*old);checks+=1;
    let mut activated=dormant.clone();for axis in [0,2]{Arc::make_mut(&mut activated[axis]).push_shared(0,PayloadHandle1130{slot:n,generation:1},mk(axis,n,1.));}
    assert!(ReductionComponentSupport1201::patch(&spec,&cut,&activated,&dormant,&with_dormant,&atoms).is_err());assert!(reduction_contract_role1194(&spec,&cut,&activated,&atoms).is_err());assert_eq!(*with_dormant,*old);checks+=1;
    let restored=ReductionComponentSupport1201::patch(&spec,&cut,&current,&dormant,&with_dormant,&atoms).unwrap();assert_eq!(*restored,*old);checks+=1;
    println!("CONT1202_ANCHOR_RAW_NONFINITE checks={checks} PASS");
}

#[cfg(test)]
#[test]
fn cont1202_anchor_batched_separator_n4096(){
    let n=4096usize;let atoms=ProductAtoms1142::default();let roles=(0..3).map(|axis|{let mut b=PayloadRoleBuilder1190::default();for i in 0..n{let v=i as i64;let (x,y,z)=match axis{0=>(0,0,v),1=>(0,v,0),_=>(0,v,v)};b.push_shared(0,PayloadHandle1130{slot:i,generation:1},component_class1201(x,y,z,(axis*n+i) as i64,1.));}Arc::new(b.finish(false))}).collect::<Vec<_>>();
    let (cut,spec)=component_cut1201(ReductionResult1174::Sum((1,5)),false);let old=Arc::new(structural_reduction1171(&spec,&roles,&atoms).unwrap());let mut next=roles.clone();let r=Arc::make_mut(&mut next[1]);for i in 0..64{r.push_shared(0,PayloadHandle1130{slot:n+i,generation:1},component_class1201(0,7,0,(10*n+i) as i64,0.5));}
    take_reduction_work1194();let census=cfmd_allocator::KernelAllocationCensus::snapshot();let patched=ReductionComponentSupport1201::patch(&spec,&cut,&next,&roles,&old,&atoms).unwrap();let after=cfmd_allocator::KernelAllocationCensus::snapshot();let work=take_reduction_work1194();assert_eq!(work.changed_classes,64);assert_eq!(work.anchor_changed_buckets1202,1);assert_eq!(work.anchor_slices1202,1);assert_eq!(work.anchor_affected1202,1);assert_eq!(work.component_contracted_classes1201,67);assert_eq!(work.anchor_postings1202,67);assert_eq!(*patched,reduction_contract_role1194(&spec,&cut,&next,&atoms).unwrap());
    println!("CONT1202_BATCH_ANCHOR n={n} persistent_requested={} metadata_requested={} native_requested={} work={work:?} PASS",after.persistent.requested_bytes-census.persistent.requested_bytes,after.metadata.requested_bytes-census.metadata.requested_bytes,after.native.requested_bytes-census.native.requested_bytes);
    let restored=ReductionComponentSupport1201::patch(&spec,&cut,&roles,&next,&patched,&atoms).unwrap();assert_eq!(*restored,*old);
}

#[cfg(test)]
fn access_class1203(axis:usize,i:usize,raw:i64,value:f64)->ProductClass1128{
    let v=i as i64;let (x,y,z)=match axis{0=>(v,0,0),1=>(v,v,0),2=>(0,v,v),_=>(0,0,v)};
    let mut row=Vec::new_in(cfmd_allocator::NativeAllocation);row.extend([1,x,y,z,0,(i%2) as i64,raw,ProductWord1142::F64.encode(&Value::F64Bits(value.to_bits())).unwrap()]);Arc::new(row)
}
#[cfg(test)]
fn access_cut1203(result:ReductionResult1174)->(ReductionCut1171,StructuralRole1134){
    let cut=ReductionCut1171{start:0,end:4,gate:(0,0),edges:vec![((0,1),(1,1)),((1,2),(2,2)),((2,3),(3,3)),((1,4),(3,4))],hidden:vec![false;4],keys:vec![(0,5)],raw:vec![(0,6)],result};
    let spec=StructuralRole1134{kind:StructuralRoleKind1134::Reduction1171{cut:Arc::new(cut.clone())},width:3+usize::from(result!=ReductionResult1174::Quotient),optional:true,predicates:vec![],atom_predicates:vec![],order_predicates:vec![]};(cut,spec)
}
#[cfg(test)]
fn access_explicit1203(input:&[Arc<PayloadRole1130>],result:ReductionResult1174,width:usize)->Vec<Vec<i64>>{
    let mut order=Vec::new();let mut groups=BTreeMap::<i64,(i64,i64,kernel_aggregate::ExactF64Sum)>::new();
    for a in input[0].rows.iter(){for b in input[1].rows.iter(){if a.class[1]!=b.class[1]{continue;}for c in input[2].rows.iter(){if b.class[2]!=c.class[2]{continue;}for d in input[3].rows.iter(){if c.class[3]!=d.class[3]||b.class[4]!=d.class[4]{continue;}
        let key=a.class[5];let entry=groups.entry(key).or_insert_with(||{order.push(key);(a.class[6],0,Default::default())});entry.1+=1;
        let Value::F64Bits(bits)=ProductWord1142::F64.decode(d.class[7]).unwrap()else{panic!()};entry.2.add(f64::from_bits(bits)).unwrap();
    }}}}
    let mut out=order.into_iter().map(|key|{let (raw,count,sum)=&groups[&key];let mut row=vec![1,0,*raw];match result{ReductionResult1174::Count=>row.push(*count),ReductionResult1174::Sum(_)=>row.push(ProductWord1142::F64.encode(&Value::F64Bits(sum.finish().to_bits())).unwrap()),_=>{}}row}).collect::<Vec<_>>();out.push(vec![0;width]);out
}
#[cfg(test)]
fn access_test1203(n:usize){
    let atoms=ProductAtoms1142::default();let original=(0..4).map(|axis|{let mut b=PayloadRoleBuilder1190::default();for i in 0..n{b.push_shared(0,PayloadHandle1130{slot:i,generation:1},access_class1203(axis,i,(axis*n+i) as i64,[1e16,1.,-1e16,2.][i%4]));}Arc::new(b.finish(false))}).collect::<Vec<_>>();
    let mut checks=0;
    for result in [ReductionResult1174::Count,ReductionResult1174::Sum((3,7)),ReductionResult1174::Quotient]{
        let (cut,spec)=access_cut1203(result);let mut current=original.clone();take_reduction_work1194();let census=cfmd_allocator::KernelAllocationCensus::snapshot();let mut old=Arc::new(structural_reduction1171(&spec,&current,&atoms).unwrap());let after=cfmd_allocator::KernelAllocationCensus::snapshot();let build=take_reduction_work1194();
        let Some(ReductionState1195::Component(initial))=&old.reduction1194 else{panic!("not component")};let tree=Arc::clone(initial.access.access1203.as_ref().expect("selective tree"));assert_eq!(tree.root,0);assert_eq!(tree.steps.len(),3);assert_eq!(tree.steps.iter().filter(|s|s.parent!=tree.root).count(),2);assert_eq!(initial.access.index.iter().filter(|i|!i.is_empty()).count(),3);assert_eq!(initial.messages.len(),n);assert!(build.access_omitted_postings1203>=2*n);assert_eq!(*old,reduction_contract_role1194(&spec,&cut,&current,&atoms).unwrap());checks+=1;
        if n<64{assert_eq!(old.rows.iter().map(|r|r.class.to_vec()).collect::<Vec<_>>(),access_explicit1203(&current,result,spec.width));}
        println!("CONT1203_ACCESS_BUILD n={n} result={result:?} active_indexes=3 omitted_buckets={} omitted_postings={} planning_postings={} persistent_requested={} metadata_requested={} native_requested={} PASS",build.access_omitted_buckets1203,build.access_omitted_postings1203,build.access_planning_postings1203,after.persistent.requested_bytes-census.persistent.requested_bytes,after.metadata.requested_bytes-census.metadata.requested_bytes,after.native.requested_bytes-census.native.requested_bytes);
        let pinned=Arc::clone(&old);
        for step in 0..10{
            let mut next=current.clone();let replace=|input:&mut Vec<Arc<PayloadRole1130>>,axis:usize,rank:usize,col:usize,value:i64|{let r=Arc::make_mut(&mut input[axis]);let before=r.remove_at1189(rank).unwrap();let mut class=before.class.as_ref().clone();class[col]=value;r.insert_at1189(rank,0,before.handle,Arc::new(class));};
            match step{
                0=>replace(&mut next,3,0,7,ProductWord1142::F64.encode(&Value::F64Bits(0.5f64.to_bits())).unwrap()),
                1=>replace(&mut next,3,0,4,1),
                2=>replace(&mut next,1,0,4,1),
                3=>replace(&mut next,2,0,3,1),
                4=>{let r=Arc::make_mut(&mut next[0]);let row=r.remove_at1189(0).unwrap();r.push_shared(0,row.handle,row.class);},
                5=>{replace(&mut next,1,1,2,0);replace(&mut next,2,1,2,0);replace(&mut next,3,1,4,1);},
                6=>{next=original.clone();},
                7=>{let r=Arc::make_mut(&mut next[3]);for i in 0..64{r.push_shared(0,PayloadHandle1130{slot:n+i,generation:1},access_class1203(3,7,(10*n+i) as i64,0.5));}},
                8=>{replace(&mut next,1,7,4,1);},
                _=>{next=original.clone();},
            }
            take_reduction_work1194();let census=cfmd_allocator::KernelAllocationCensus::snapshot();let begin=std::time::Instant::now();let patched=ReductionComponentSupport1201::patch(&spec,&cut,&next,&current,&old,&atoms).unwrap();let ms=begin.elapsed().as_secs_f64()*1000.;let after=cfmd_allocator::KernelAllocationCensus::snapshot();let work=take_reduction_work1194();
            assert_eq!(work.component_members1201,0);assert_eq!(work.full_builds,0);assert_eq!(*patched,reduction_contract_role1194(&spec,&cut,&next,&atoms).unwrap(),"step={step} result={result:?}");
            if n<64{assert_eq!(patched.rows.iter().map(|r|r.class.to_vec()).collect::<Vec<_>>(),access_explicit1203(&next,result,spec.width),"step={step}");}
            if step==0{assert_eq!(work.anchor_affected1202,1);assert_eq!(work.anchor_slices1202,1);assert_eq!(work.component_contracted_classes1201,4);}
            if step==7{assert_eq!(work.anchor_affected1202,1);assert_eq!(work.anchor_changed_buckets1202,3);assert_eq!(work.component_contracted_classes1201,68);assert_eq!(work.anchor_postings1202,70);}
            let Some(ReductionState1195::Component(state))=&patched.reduction1194 else{panic!()};assert!(Arc::ptr_eq(&tree,state.access.access1203.as_ref().unwrap()));assert_eq!(state.access.index.iter().filter(|i|!i.is_empty()).count(),3);
            let Some(ReductionState1195::Component(before))=&old.reduction1194 else{panic!()};let shared=before.messages.shared_structural_node_count_with(&state.messages);let pages=before.messages.structural_node_count();
            println!("CONT1203_ACCESS_PATCH n={n} result={result:?} step={step} shared={shared}/{pages} ms={ms:.3} persistent_requested={} metadata_requested={} native_requested={} work={work:?} PASS",after.persistent.requested_bytes-census.persistent.requested_bytes,after.metadata.requested_bytes-census.metadata.requested_bytes,after.native.requested_bytes-census.native.requested_bytes);
            old=patched;current=next;checks+=1;
        }
        assert_eq!(*old,*pinned);checks+=1;
    }
    println!("CONT1203_ACCESS_ORACLE n={n} checks={checks} PASS");
}
#[cfg(test)]
#[test]
fn cont1203_indirect_access_n4096(){access_test1203(4096);}
#[cfg(test)]
#[test]
fn cont1203_indirect_access_finite(){access_test1203(16);}

#[cfg(test)]
#[test]
fn cont1203_selective_components_n4096(){
    let n=4096usize;let atoms=ProductAtoms1142::default();let roles=(0..3).map(|axis|{let mut b=PayloadRoleBuilder1190::default();for i in 0..n{let v=i as i64;let (x,y,z)=match axis{0=>(0,0,v),1=>(0,v,0),_=>(0,v,v)};b.push_shared(0,PayloadHandle1130{slot:i,generation:1},component_class1201(x,y,z,(axis*n+i) as i64,1.));}Arc::new(b.finish(false))}).collect::<Vec<_>>();
    for result in [ReductionResult1174::Count,ReductionResult1174::Sum((1,5)),ReductionResult1174::Quotient]{let (cut,spec)=component_cut1201(result,true);take_reduction_work1194();let old=Arc::new(structural_reduction1171(&spec,&roles,&atoms).unwrap());let build=take_reduction_work1194();let Some(ReductionState1195::Component(a))=&old.reduction1194 else{panic!()};assert!(a.access.access1203.is_none());assert!(a.messages.is_empty());assert_eq!(a.groups.len(),n);assert_eq!(a.access.index.iter().filter(|i|!i.is_empty()).count(),3);assert_eq!(build.access_omitted_postings1203,2*n);
        let mut next=roles.clone();let r=Arc::make_mut(&mut next[1]);let before=r.remove_at1189(7).unwrap();r.insert_at1189(7,0,before.handle,component_class1201(0,7,0,999999,0.5));take_reduction_work1194();let census=cfmd_allocator::KernelAllocationCensus::snapshot();let patched=ReductionComponentSupport1201::patch(&spec,&cut,&next,&roles,&old,&atoms).unwrap();let after=cfmd_allocator::KernelAllocationCensus::snapshot();let work=take_reduction_work1194();assert_eq!(work.component_members1201,0);assert_eq!(work.component_contracted_classes1201,0);assert_eq!(work.structural_subtractions1204,1);assert_eq!(work.structural_additions1204,1);assert_eq!(*patched,reduction_contract_role1194(&spec,&cut,&next,&atoms).unwrap());
        let restored=ReductionComponentSupport1201::patch(&spec,&cut,&roles,&next,&patched,&atoms).unwrap();assert_eq!(*restored,*old);println!("CONT1203_SELECTIVE_COMPONENT n={n} result={result:?} groups={} omitted_postings={} persistent_requested={} metadata_requested={} native_requested={} work={work:?} PASS",a.groups.len(),build.access_omitted_postings1203,after.persistent.requested_bytes-census.persistent.requested_bytes,after.metadata.requested_bytes-census.metadata.requested_bytes,after.native.requested_bytes-census.native.requested_bytes);
    }
}

#[cfg(test)]
#[test]
fn cont1204_connected_structural_n4096(){
    let n=4096usize;let atoms=ProductAtoms1142::default();
    // The selected x/y tree is genuinely connected (an alternating ring of
    // two-element buckets); the omitted z edge is constant and dense.
    let make=|axis:usize,i:usize,value:f64|{let x=(i/2) as i64;let y=(((i+1)%n)/2) as i64;
        let (x,y,z)=match axis{0=>(x,0,0),1=>(x,y,0),_=>(0,y,0)};component_class1201(x,y,z,0,value)};
    let roles=(0..3).map(|axis|{let mut b=PayloadRoleBuilder1190::default();for i in 0..n{b.push_shared(0,PayloadHandle1130{slot:i,generation:1},make(axis,i,(i+1) as f64));}Arc::new(b.finish(false))}).collect::<Vec<_>>();
    let mut checks=0;
    for result in [ReductionResult1174::Count,ReductionResult1174::Sum((1,5)),ReductionResult1174::Quotient]{
        let (mut cut,mut spec)=component_cut1201(result,true);Arc::make_mut(&mut cut).raw=vec![(0,5),(1,5)];spec.kind=StructuralRoleKind1134::Reduction1171{cut:Arc::clone(&cut)};
        take_reduction_work1194();let old=Arc::new(structural_reduction1171(&spec,&roles,&atoms).unwrap());let build=take_reduction_work1194();let Some(ReductionState1195::Component(a))=&old.reduction1194 else{panic!()};assert!(a.access.access1203.is_none());assert_eq!(build.component_discovered1201,1);assert_eq!(build.component_members1201,3*n);assert!(a.messages.is_empty());assert_eq!(a.groups.len(),1);assert_eq!(*old,reduction_contract_role1194(&spec,&cut,&roles,&atoms).unwrap());checks+=1;
        let mut next=roles.clone();let removed=Arc::make_mut(&mut next[0]).remove_at1189(0).unwrap();
        take_reduction_work1194();let census=cfmd_allocator::KernelAllocationCensus::snapshot();let patched=ReductionComponentSupport1201::patch(&spec,&cut,&next,&roles,&old,&atoms).unwrap();let after=cfmd_allocator::KernelAllocationCensus::snapshot();let work=take_reduction_work1194();assert_eq!(work.component_members1201,0);assert_eq!(work.component_contractions1201,0);assert_eq!(work.structural_subtractions1204,1);assert_eq!(work.witness_searches1204,1);assert!(work.witness_rows1204<=2,"{work:?}");assert!(work.component_conditioned_classes1201<64,"{work:?}");assert_eq!(*patched,reduction_contract_role1194(&spec,&cut,&next,&atoms).unwrap());checks+=1;
        println!("CONT1204_CONNECTED_STRUCTURAL_N4096 n={n} result={result:?} initial_component={} persistent_requested={} metadata_requested={} native_requested={} work={work:?} PASS",build.component_members1201,after.persistent.requested_bytes-census.persistent.requested_bytes,after.metadata.requested_bytes-census.metadata.requested_bytes,after.native.requested_bytes-census.native.requested_bytes);
        let mut mixed=next.clone();Arc::make_mut(&mut mixed[0]).insert_at1189(0,removed.branch,removed.handle,removed.class);for axis in [1,2]{let r=Arc::make_mut(&mut mixed[axis]);let old=r.remove_at1189(1).unwrap();r.insert_at1189(1,old.branch,old.handle,make(axis,1,-17.));let class=Arc::clone(&r.rows[2].class);r.push_shared(0,PayloadHandle1130{slot:n,generation:1},class);}
        let p2=ReductionComponentSupport1201::patch(&spec,&cut,&mixed,&next,&patched,&atoms).unwrap();assert_eq!(*p2,reduction_contract_role1194(&spec,&cut,&mixed,&atoms).unwrap());checks+=1;
        let mut reordered=mixed.clone();let r=Arc::make_mut(&mut reordered[0]);let row=r.remove_at1189(0).unwrap();r.push_shared(row.branch,row.handle,row.class);let p3=ReductionComponentSupport1201::patch(&spec,&cut,&reordered,&mixed,&p2,&atoms).unwrap();assert_eq!(*p3,reduction_contract_role1194(&spec,&cut,&reordered,&atoms).unwrap());checks+=1;
        let restored=ReductionComponentSupport1201::patch(&spec,&cut,&roles,&reordered,&p3,&atoms).unwrap();assert_eq!(*restored,*old);assert_eq!(*old,reduction_contract_role1194(&spec,&cut,&roles,&atoms).unwrap());checks+=2;
    }println!("CONT1204_CONNECTED_STRUCTURAL checks={checks} PASS");
}

#[cfg(test)]
#[test]
fn cont1204_endpoint_nonfinite_and_witness(){
    let atoms=ProductAtoms1142::default();let (cut,spec)=component_cut1201(ReductionResult1174::Sum((1,5)),true);
    let role=|rows:&[(i64,i64,i64,i64,f64)]|{let mut b=PayloadRoleBuilder1190::default();for (i,&(x,y,z,raw,value)) in rows.iter().enumerate(){b.push_shared(0,PayloadHandle1130{slot:i,generation:1},component_class1201(x,y,z,raw,value));}Arc::new(b.finish(false))};
    let a=vec![role(&[(0,0,0,0,1.)]),role(&[(0,0,0,0,2.),(1,1,1,0,f64::NAN)]),role(&[(0,0,0,0,1.),(1,1,1,0,1.)])];
    let b=vec![role(&[(0,0,0,0,1.),(1,1,1,0,1.)]),role(&[(0,0,0,0,2.),(1,1,1,0,3.)]),a[2].clone()];
    let old=Arc::new(structural_reduction1171(&spec,&a,&atoms).unwrap());let p=ReductionComponentSupport1201::patch(&spec,&cut,&b,&a,&old,&atoms).unwrap();assert_eq!(*p,reduction_contract_role1194(&spec,&cut,&b,&atoms).unwrap());
    let restored=ReductionComponentSupport1201::patch(&spec,&cut,&a,&b,&p,&atoms).unwrap();assert_eq!(*restored,*old);
    let mut bad=b.clone();bad[1]=a[1].clone();assert!(ReductionComponentSupport1201::patch(&spec,&cut,&bad,&b,&p,&atoms).is_err());assert_eq!(*p,reduction_contract_role1194(&spec,&cut,&b,&atoms).unwrap());
    println!("CONT1204_ENDPOINT_NONFINITE checks=4 PASS");
}

#[cfg(test)]
#[test]
fn cont1204_batch_finite_oracle(){
    let atoms=ProductAtoms1142::default();let mut seed=0x9e3779b97f4a7c15u64;
    let mut random=||{seed^=seed<<13;seed^=seed>>7;seed^=seed<<17;seed};
    let mut cases=0;
    for grouped in [false,true]{for result in [ReductionResult1174::Count,ReductionResult1174::Sum((1,5)),ReductionResult1174::Quotient]{
        let (mut cut,mut spec)=component_cut1201(result,grouped);if grouped{Arc::make_mut(&mut cut).raw=vec![(0,5),(1,5)];spec.kind=StructuralRoleKind1134::Reduction1171{cut:Arc::clone(&cut)};}
        let mut roles=vec![Arc::new(PayloadRole1130::default());3];let mut old=Arc::new(structural_reduction1171(&spec,&roles,&atoms).unwrap());
        for step in 0..192usize{let mut next=Vec::new();for axis in 0..3{let mut builder=PayloadRoleBuilder1190::default();let n=(random()%9) as usize;for slot in 0..n{let x=(random()%2) as i64;let y=(random()%2) as i64;let z=(random()%2) as i64;let raw=(random()%2) as i64;let value=[1e16,1.,-1e16,2.,-3.][(random()%5) as usize];let _=axis;builder.push_shared(0,PayloadHandle1130{slot,generation:1},component_class1201(x,y,z,raw,value));}next.push(Arc::new(builder.finish(false)));}
            let patched=ReductionComponentSupport1201::patch(&spec,&cut,&next,&roles,&old,&atoms).unwrap();
            // Explicit multiset of tuples and first raw row in lexicographic
            // occurrence order; not the variable-elimination contractor.
            let mut groups=BTreeMap::<Vec<i64>,(Vec<i64>,i64,kernel_aggregate::ExactF64Sum)>::new();let mut order=Vec::new();
            for a in next[0].rows.iter(){for b in next[1].rows.iter(){for c in next[2].rows.iter(){if a.class[1]!=b.class[1]||b.class[2]!=c.class[2]||a.class[3]!=c.class[3]{continue;}let k=if grouped{vec![a.class[4],b.class[4]]}else{vec![]};if !groups.contains_key(&k){order.push(k.clone());}
                let e=groups.entry(k).or_insert_with(||(if grouped{vec![a.class[5],b.class[5]]}else{vec![]},0,Default::default()));e.1+=1;let Value::F64Bits(bits)=ProductWord1142::F64.decode(b.class[5]).unwrap()else{panic!()};e.2.add(f64::from_bits(bits)).unwrap();}}}
            let mut expected=order.into_iter().map(|k|{let (raw,count,sum)=groups.remove(&k).unwrap();let mut out=vec![1,0];out.extend(raw);match result{ReductionResult1174::Count=>out.push(count),ReductionResult1174::Sum(_)=>out.push(ProductWord1142::F64.encode(&Value::F64Bits(sum.finish().to_bits())).unwrap()),_=>{}}out}).collect::<Vec<_>>();
            if expected.is_empty()&&!grouped&&result!=ReductionResult1174::Quotient{expected.push(vec![1,0,0]);}expected.push(vec![0;spec.width]);let actual=patched.rows.iter().map(|r|r.class.to_vec()).collect::<Vec<_>>();assert_eq!(actual,expected,"step={step} grouped={grouped} result={result:?}");assert_eq!(*patched,reduction_contract_role1194(&spec,&cut,&next,&atoms).unwrap());
            if let Some(ReductionState1195::Component(state))=&patched.reduction1194{if state.access.access1203.is_none(){assert!(state.messages.is_empty());assert!(state.groups.iter().all(|(_,g)|g.firsts.len()<=1));}}
            roles=next;old=patched;cases+=1;
        }
    }}println!("CONT1204_BATCH_FINITE cases={cases} PASS");
}

#[cfg(test)]
#[test]
fn cont1204_witness_prefix_n4096(){
    let n=4096usize;let atoms=ProductAtoms1142::default();let (cut,spec)=component_cut1201(ReductionResult1174::Count,true);
    let roles=(0..3).map(|axis|{let mut b=PayloadRoleBuilder1190::default();for i in 0..n{
        if axis==2&&i<n-2{continue;}let k=if axis==1&&i<n-2{i+n}else{i} as i64;
        b.push_shared(0,PayloadHandle1130{slot:i,generation:1},component_class1201(k,k,k,0,1.));}Arc::new(b.finish(false))}).collect::<Vec<_>>();
    let old=Arc::new(structural_reduction1171(&spec,&roles,&atoms).unwrap());let mut next=roles.clone();Arc::make_mut(&mut next[0]).remove_at1189(n-2).unwrap();take_reduction_work1194();
    let patched=ReductionComponentSupport1201::patch(&spec,&cut,&next,&roles,&old,&atoms).unwrap();let work=take_reduction_work1194();assert_eq!(*patched,reduction_contract_role1194(&spec,&cut,&next,&atoms).unwrap());assert_eq!(work.witness_searches1204,1);assert_eq!(work.witness_prefix_skipped1204,n-2);assert_eq!(work.witness_rows1204,1);println!("CONT1204_WITNESS_PREFIX n={n} skipped={} visited={} PASS",work.witness_prefix_skipped1204,work.witness_rows1204);
}
