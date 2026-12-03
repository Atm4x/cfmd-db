use kernel_query::{ReductionCut1171,ReductionResult1174};

// A quotient carries existential support and its earliest occurrence. A
// measured reduction additionally carries exact multiplicity and additive mass.
#[derive(Debug,Clone)]
enum ReductionAnnotation1174 {
    Support,
    Measured {
        count: kernel_exact::ExactNatural,
        sum: Option<kernel_aggregate::ExactF64Sum>,
        nonfinite: bool,
    },
}
#[derive(Clone)]
struct ReductionWeight1171<'w> {
    annotation: ReductionAnnotation1174,
    first: Vec<Option<&'w PayloadOrder1189>, cfmd_allocator::NativeAllocation>,
}
impl<'w> ReductionWeight1171<'w> {
    fn first(n:usize,role:usize,position:&'w PayloadOrder1189)->Vec<Option<&'w PayloadOrder1189>,cfmd_allocator::NativeAllocation>{
        let mut first=Vec::with_capacity_in(n,cfmd_allocator::NativeAllocation);
        first.resize(n,None);first[role]=Some(position);first
    }
    fn witness(n:usize,role:usize,position:&'w PayloadOrder1189)->Self{
        Self{annotation:ReductionAnnotation1174::Support,first:Self::first(n,role,position)}
    }
    fn local(n:usize,role:usize,position:&'w PayloadOrder1189,mass:u64,measure:Option<i64>)->Self{
        let count=kernel_exact::ExactNatural::from_u64(mass);
        let mut sum=None;let mut nonfinite=false;
        if let Some(word)=measure{
            let mut value=kernel_aggregate::ExactF64Sum::default();
            let bits=(word^(((word>>63) as u64>>1) as i64)) as u64;
            nonfinite=value.add_exact(f64::from_bits(bits),&count).is_err();sum=Some(value);
        }
        Self{annotation:ReductionAnnotation1174::Measured{count,sum,nonfinite},first:Self::first(n,role,position)}
    }
    fn add(&mut self,other:Self){
        match (&mut self.annotation,other.annotation){
            (ReductionAnnotation1174::Support,ReductionAnnotation1174::Support)=>{},
            (ReductionAnnotation1174::Measured{count,sum,nonfinite},ReductionAnnotation1174::Measured{count:other_count,sum:other_sum,nonfinite:other_nonfinite})=>{
                count.add_assign(&other_count);
                if let Some(value)=other_sum{if let Some(current)=sum{current.merge(&value);}else{*sum=Some(value);}}
                *nonfinite|=other_nonfinite;
            },
            _=>unreachable!("one reduction algebra per graph"),
        }
        if other.first<self.first{self.first=other.first;}
    }
    fn multiply(&self,other:&Self)->Self{
        let annotation=match (&self.annotation,&other.annotation){
            (ReductionAnnotation1174::Support,ReductionAnnotation1174::Support)=>ReductionAnnotation1174::Support,
            (ReductionAnnotation1174::Measured{count,sum,nonfinite},ReductionAnnotation1174::Measured{count:other_count,sum:other_sum,nonfinite:other_nonfinite})=>{
                let product=count.multiplied(other_count);
                let mut sum=sum.clone();
                if let Some(sum)=&mut sum{sum.multiply_exact(other_count);}
                if let Some(mut right)=other_sum.clone(){right.multiply_exact(count);if let Some(left)=&mut sum{left.merge(&right);}else{sum=Some(right);}}
                ReductionAnnotation1174::Measured{count:product,sum,nonfinite:*nonfinite||*other_nonfinite}
            },
            _=>unreachable!("one reduction algebra per graph"),
        };
        let mut first=Vec::with_capacity_in(self.first.len(),cfmd_allocator::NativeAllocation);
        first.extend(self.first.iter().zip(&other.first).map(|(a,b)|match (a,b){(Some(a),Some(b))=>Some(*a.min(b)),(Some(a),None)|(None,Some(a))=>Some(*a),(None,None)=>None}));
        Self{annotation,first}
    }
    fn witness_row1194<'a>(&self,prior:&'a [Arc<PayloadRole1130>],start:usize,role:usize)->Result<&'a PayloadOccurrence1130,kernel_query::RelQueryError>{
        let label=self.first.get(role.checked_sub(start).ok_or_else(invalid_key_product1127)?).and_then(Option::as_ref).ok_or_else(invalid_key_product1127)?;
        prior.get(role).and_then(|r|r.rows.0.get(label)).ok_or_else(invalid_key_product1127)
    }
    fn witness_positions1194(&self,roles:&[Arc<PayloadRole1130>])->Result<Vec<usize,cfmd_allocator::NativeAllocation>,kernel_query::RelQueryError>{
        if roles.len()!=self.first.len(){return Err(invalid_key_product1127());}
        let mut positions=Vec::with_capacity_in(roles.len(),cfmd_allocator::NativeAllocation);
        for (role,label) in roles.iter().zip(&self.first){positions.push(role.rows.0.rank_of(label.as_ref().ok_or_else(invalid_key_product1127)?).ok_or_else(invalid_key_product1127)?);}
        Ok(positions)
    }
    fn result(&self,measure:bool)->Result<i64,kernel_query::RelQueryError>{
        let ReductionAnnotation1174::Measured{count,sum,nonfinite}=&self.annotation else{return Err(invalid_key_product1127());};
        if measure{
            if *nonfinite{return Err(kernel_aggregate::AggregateError::NonFiniteInput.into());}
            let bits=sum.as_ref().map_or(0,|s|s.finish().to_bits()) as i64;
            Ok(bits^(((bits>>63) as u64>>1) as i64))
        }else{
            let mut output=kernel_aggregate::ExactCount::default();output.add_exact(count);Ok(output.finish_i64()?)
        }
    }
}

type ReductionKey1171=Vec<i64,cfmd_allocator::NativeAllocation>;
#[derive(Clone)]
struct ReductionFactor1171<'w>{
    scope:Vec<usize>,
    rows:BTreeMap<ReductionKey1171,ReductionWeight1171<'w>>,
}
impl<'w> ReductionFactor1171<'w>{
    fn new(scope:Vec<usize>)->Self{Self{scope,rows:BTreeMap::new()}}
    fn insert(&mut self,key:&ReductionKey1171,value:ReductionWeight1171<'w>,limit:usize)->Result<(),kernel_query::RelQueryError>{
        if let Some(old)=self.rows.get_mut(key){old.add(value);}else{
            if self.rows.len()>=limit{return Err(invalid_key_product1127());}
            self.rows.insert(key.clone(),value);
        }Ok(())
    }
    fn sum_out(self,variable:usize,limit:usize)->Result<Self,kernel_query::RelQueryError>{
        let column=self.scope.binary_search(&variable).map_err(|_|invalid_key_product1127())?;
        let mut scope=self.scope;scope.remove(column);let mut out=Self::new(scope);
        for (mut key,value) in self.rows{key.remove(column);out.insert(&key,value,limit)?;}Ok(out)
    }
    fn support_on(&self, columns: &[usize]) -> BTreeSet<ReductionKey1171> {
        self.rows.keys().map(|row| {
            let mut key = Vec::with_capacity_in(columns.len(), cfmd_allocator::NativeAllocation);
            key.extend(columns.iter().map(|&column| row[column]));
            key
        }).collect()
    }

    fn shared_columns(left: &[usize], right: &[usize]) -> (Vec<usize>, Vec<usize>) {
        let mut a = Vec::new();
        let mut b = Vec::new();
        for (i, variable) in left.iter().enumerate() {
            if let Ok(j) = right.binary_search(variable) {
                a.push(i);
                b.push(j);
            }
        }
        (a, b)
    }

    fn restrict_support1212(target: &mut Arc<Self>, other: &Self) -> bool {
        let (left, right) = Self::shared_columns(&target.scope, &other.scope);
        if left.is_empty() { return false; }
        let support = other.support_on(&right);
        let mut key = Vec::with_capacity_in(left.len(), cfmd_allocator::NativeAllocation);
        let mut supported = |row: &ReductionKey1171| {
            key.clear();
            key.extend(left.iter().map(|&column| row[column]));
            support.contains(&key)
        };
        if Arc::get_mut(target).is_none() && target.rows.keys().all(&mut supported) { return false; }
        let target = Arc::make_mut(target);
        let before = target.rows.len();
        target.rows.retain(|row, _| supported(row));
        target.rows.len() != before
    }

    // Propagate support, never multiplicities, across every shared separator.
    // Each successful revision strictly removes rows from a finite factor.
    fn prune_shared1212(factors: &mut [Arc<Self>], seeds: impl IntoIterator<Item = usize>) -> bool {
        let neighbours = (0..factors.len()).map(|i| {
            (0..factors.len()).filter(|&j| i != j && factors[i].scope.iter()
                .any(|v| factors[j].scope.binary_search(v).is_ok())).collect::<Vec<_>>()
        }).collect::<Vec<_>>();
        let mut queue = std::collections::VecDeque::from_iter(seeds);
        let mut queued = vec![false; factors.len()];
        for &seed in &queue { queued[seed] = true; }
        while let Some(i) = queue.pop_front() {
            queued[i] = false;
            if factors[i].rows.is_empty() { return false; }
            for &j in &neighbours[i] {
                let (target, source) = if j < i {
                    let (left, right) = factors.split_at_mut(i);
                    (&mut left[j], &right[0])
                } else {
                    let (left, right) = factors.split_at_mut(j);
                    (&mut right[0], &left[i])
                };
                if Self::restrict_support1212(target, source) {
                    if target.rows.is_empty() { return false; }
                    if !queued[j] { queued[j] = true; queue.push_back(j); }
                }
            }
        }
        true
    }

    #[cfg(test)]
    fn prune_support(factors: &mut [Self], seeds: impl IntoIterator<Item = usize>) -> bool {
        let mut shared = factors.iter().cloned().map(Arc::new).collect::<Vec<_>>();
        let result = Self::prune_shared1212(&mut shared, seeds);
        for (target, factor) in factors.iter_mut().zip(shared) { *target = Arc::unwrap_or_clone(factor); }
        result
    }

    // Cost of joining on the eliminated coordinate, ignoring additional
    // common constraints. Use actual local key frequencies rather than
    // width alone: control factors (rank automata) can have very different
    // fanout despite identical scope width.
    fn estimate_bucket(factors:&[Arc<Self>],variable:usize)->(u128,u128,usize){
        let mut frequency:Option<BTreeMap<i64,u128>>=None;
        let mut scope=BTreeSet::new();let mut projected=1u128;
        for f in factors.iter().filter(|f|f.scope.contains(&variable)){
            let column=f.scope.binary_search(&variable).expect("bucket");
            scope.extend(f.scope.iter().copied());
            projected=projected.saturating_mul(if f.scope.len()==1{1}else{f.rows.len() as u128});
            let mut local=BTreeMap::<i64,u128>::new();for row in f.rows.keys(){*local.entry(row[column]).or_default()+=1;}
            if let Some(prior)=&mut frequency{prior.retain(|v,n|if let Some(m)=local.get(v){*n=n.saturating_mul(*m);true}else{false});}else{frequency=Some(local);}
        }
        let work=frequency.map_or(0,|f|f.values().fold(0u128,|n,&m|n.saturating_add(m)));
        (work.min(projected),work,scope.len())
    }
    // Join the entire elimination bucket before emitting a projected row.
    // A pairwise materialized prefix can exceed the admitted factor census
    // even when a later constraint rejects almost all of that prefix.
    #[cfg(test)]
    fn contract(factors:Vec<Self>,eliminate:Option<usize>,boundary:&[Self],limit:usize)->Result<Self,kernel_query::RelQueryError>{
        Self::project1212(factors.iter().collect(),eliminate,&boundary.iter().collect::<Vec<_>>(),limit).ok_or_else(invalid_key_product1127)
    }
    /// A blocked projection has no result. An empty projected factor is a
    /// successful result and must not be confused with a blocked projection.
    fn project1212(mut factors:Vec<&Self>,eliminate:Option<usize>,boundary:&[&Self],limit:usize)->Option<Self>{
        assert!(!factors.is_empty());
        if factors.len()==1{let f=factors.pop().expect("factor").clone();return match eliminate{Some(v)=>f.sum_out(v,limit).ok(),None=>Some(f)};}
        let mut variables=factors.iter().flat_map(|f|f.scope.iter().copied()).collect::<Vec<_>>();variables.sort_unstable();variables.dedup();
        let scope=variables.iter().copied().filter(|v|Some(*v)!=eliminate).collect::<Vec<_>>();
        let selectors=scope.iter().map(|v|variables.binary_search(v).expect("scope")).collect::<Vec<_>>();
        let mut ordered=Vec::with_capacity(factors.len());let mut bound=BTreeSet::new();
        while !factors.is_empty(){
            let (i,_)=factors.iter().enumerate().min_by_key(|(_,f)|{
                let common=f.scope.iter().filter(|v|bound.contains(*v)).count();
                (usize::from(!bound.is_empty()&&common==0&&!f.scope.is_empty()),f.rows.len(),std::cmp::Reverse(common),std::cmp::Reverse(f.scope.len()))
            }).expect("factor");
            let f=factors.swap_remove(i);bound.extend(f.scope.iter().copied());ordered.push(f);
        }
        type IndexedRows<'a,'w>=Vec<(&'a ReductionKey1171,&'a ReductionWeight1171<'w>),cfmd_allocator::NativeAllocation>;
        struct Layer<'a,'w>{slots:Vec<usize>,shared:Vec<(usize,usize)>,index:BTreeMap<ReductionKey1171,IndexedRows<'a,'w>>}
        let mut layers=Vec::with_capacity(ordered.len());let mut bound=BTreeSet::new();
        for f in ordered.iter().copied(){
            let slots=f.scope.iter().map(|v|variables.binary_search(v).expect("scope")).collect::<Vec<_>>();
            let shared=slots.iter().enumerate().filter(|(_,p)|bound.contains(*p)).map(|(i,&p)|(i,p)).collect::<Vec<_>>();
            let mut index=BTreeMap::<ReductionKey1171,IndexedRows<'_,'w>>::new();
            for (row,value) in &f.rows{let mut key=Vec::with_capacity_in(shared.len(),cfmd_allocator::NativeAllocation);key.extend(shared.iter().map(|&(i,_)|row[i]));index.entry(key).or_insert_with(||Vec::new_in(cfmd_allocator::NativeAllocation)).push((row,value));}
            bound.extend(slots.iter().copied());layers.push(Layer{slots,shared,index});
        }
        struct BoundarySupport {
            slots: Vec<usize>,
            keys: BTreeSet<ReductionKey1171>,
            scratch: ReductionKey1171,
        }
        let mut checks: Vec<Vec<BoundarySupport>> = (0..ordered.len()).map(|_| Vec::new()).collect();
        for factor in boundary {
            let (left, right) = Self::shared_columns(&variables, &factor.scope);
            if left.is_empty() { continue; }
            let depth = left.iter().map(|slot| layers.iter().position(|layer| layer.slots.contains(slot)).expect("bound variable")).max().expect("separator");
            let scratch = Vec::with_capacity_in(left.len(), cfmd_allocator::NativeAllocation);
            checks[depth].push(BoundarySupport { slots: left, keys: factor.support_on(&right), scratch });
        }
        fn visit<'w>(layers:&[Layer<'_,'w>],checks:&mut [Vec<BoundarySupport>],scratch:&mut [ReductionKey1171],depth:usize,assignment:&mut [i64],weight:Option<&ReductionWeight1171<'w>>,selectors:&[usize],result:&mut ReductionFactor1171<'w>,limit:usize)->Option<()>{
            let (key,rest)=scratch.split_first_mut().expect("projection depth");key.clear();
            if depth==layers.len(){key.extend(selectors.iter().map(|&i|assignment[i]));return result.insert(key,weight.expect("joined weight").clone(),limit).ok();}
            let layer=&layers[depth];key.extend(layer.shared.iter().map(|&(_,i)|assignment[i]));
            if let Some(rows)=layer.index.get(key){for &(row,value) in rows{
                for (&slot,&word) in layer.slots.iter().zip(row.iter()){assignment[slot]=word;}
                let supported = checks[depth].iter_mut().all(|check| {
                    check.scratch.clear();
                    check.scratch.extend(check.slots.iter().map(|&slot| assignment[slot]));
                    check.keys.contains(&check.scratch)
                });
                if !supported { continue; }
                if let Some(weight)=weight{let next=weight.multiply(value);visit(layers,checks,rest,depth+1,assignment,Some(&next),selectors,result,limit)?;}
                else{visit(layers,checks,rest,depth+1,assignment,Some(value),selectors,result,limit)?;}
            }}Some(())
        }
        let mut scratch=layers.iter().map(|layer|Vec::with_capacity_in(layer.shared.len(),cfmd_allocator::NativeAllocation)).collect::<Vec<_>>();scratch.push(Vec::with_capacity_in(selectors.len(),cfmd_allocator::NativeAllocation));
        let mut result=Self::new(scope);let mut assignment=vec![0;variables.len()];visit(&layers,&mut checks,&mut scratch,0,&mut assignment,None,&selectors,&mut result,limit)?;Some(result)
    }
}

// Eliminate non-output variables first. The bound limits distinct factor
// rows, not contraction work or universal output cardinality.
fn reduce_graph1171(cut:&ReductionCut1171,prior:&[Arc<PayloadRole1130>])->Result<Vec<(Vec<usize,cfmd_allocator::NativeAllocation>,i64)>,kernel_query::RelQueryError>{
    let measure=matches!(cut.result,ReductionResult1174::Sum(_));
    let mut output=reduce_weights1178(cut,prior)?.into_iter().map(|w|{let value=if matches!(cut.result,ReductionResult1174::Quotient){0}else{w.result(measure)?};Ok((w.witness_positions1194(&prior[cut.start..cut.end])?,value))}).collect::<Result<Vec<_>,kernel_query::RelQueryError>>()?;
    output.sort_unstable_by(|a,b|a.0.cmp(&b.0));Ok(output)
}

fn reduce_weights1178<'w>(cut:&ReductionCut1171,prior:&'w [Arc<PayloadRole1130>])->Result<Vec<ReductionWeight1171<'w>>,kernel_query::RelQueryError>{
    let roles=prior.get(cut.start..cut.end).ok_or_else(invalid_key_product1127)?;
    reduce_weights_on1195(cut,roles.len(),|i|roles[i].classes.iter(),None)
}

fn reduce_weights_on1195<'w,I>(cut:&ReductionCut1171,n:usize,classes:impl Fn(usize)->I,global_limit:Option<usize>)->Result<Vec<ReductionWeight1171<'w>>,kernel_query::RelQueryError>
where I:Iterator<Item=(&'w ProductClass1128,&'w PayloadPostings1189)>{
    reduce_weights_scoped1204(cut,n,classes,global_limit,false,|_,_,p|p.len() as u64)
}

// A restricted term uses exact class masses from a subset of one endpoint.
// Connected quotient state also retains support mass, independently of the
// existential public result. Zero-mass rows are absent from every factor.
fn reduce_weights_scoped1204<'w,I>(cut:&ReductionCut1171,n:usize,classes:impl Fn(usize)->I,global_limit:Option<usize>,measured_support:bool,mass:impl Fn(usize,&ProductClass1128,&PayloadPostings1189)->u64)->Result<Vec<ReductionWeight1171<'w>>,kernel_query::RelQueryError>
where I:Iterator<Item=(&'w ProductClass1128,&'w PayloadPostings1189)>{
    let _phase=cfmd_allocator::AllocationPhase::start("native_reduction1171");
    if n==0||n!=cut.hidden.len(){return Err(invalid_key_product1127());}
    let remap=|(r,c):(usize,usize)|r.checked_sub(cut.start).filter(|&r|r<n).map(|r|(r,c)).ok_or_else(invalid_key_product1127);
    let gate=remap(cut.gate)?;let measure=match cut.result{ReductionResult1174::Sum(origin)=>Some(remap(origin)?),_=>None};
    let keys=cut.keys.iter().copied().map(remap).collect::<Result<Vec<_>,_>>()?;
    let mut edges=cut.edges.iter().map(|&(l,r)|Ok((remap(l)?,remap(r)?))).collect::<Result<Vec<_>,kernel_query::RelQueryError>>()?;
    edges.extend(keys.iter().map(|&o|(o,o)));
    let mut columns=vec![Vec::new();n];
    for &(l,r) in &edges{for (a,c) in [l,r]{if columns[a].len()<=c{columns[a].resize(c+1,0);}}}
    let projection=PayloadProductProjection1130{columns,output:keys.clone(),tree_edges:edges,predicates:Vec::new(),branch_counts:Vec::new(),structural:None};
    let mut graph=EqualityGraph1132::new(&projection)?;
    let visible=|i:usize,key:&[i64]|(!cut.hidden[i]||key[0]==0)&&(i!=gate.0||key[gate.1]==1);
    let tables=(0..n).map(|i|{
        let mut table=TreeTable1131::scratch();table.extend(classes(i).filter(|(k,_)|visible(i,k)).filter_map(|(k,p)|{let m=mass(i,k,p);(m!=0).then(||(Arc::clone(k),m))}));table
    }).collect::<Vec<TreeTable1131>>();
    let local_limit=tables.iter().try_fold(1usize,|n,t|n.checked_add(t.len())).ok_or_else(invalid_key_product1127)?;
    let limit=global_limit.unwrap_or(local_limit);if local_limit>limit{return Err(invalid_key_product1127());}
    graph.prepare1141(&tables.iter().collect::<Vec<_>>());
    if graph.impossible1141{return Ok(Vec::new());}
    let retained=keys.iter().map(|&(r,c)|graph.bindings[r].iter().find(|&&(_,column)|column==c).map(|&(v,_)|v).ok_or_else(invalid_key_product1127)).collect::<Result<BTreeSet<_>,_>>()?;
    let fixed=&graph.fixed1141;
    let mut factors=Vec::with_capacity(n);
    for i in 0..n{
        let scope=graph.scopes[i].iter().copied().filter(|&v|fixed[v].is_none()).collect::<Vec<_>>();
        let mut factor=ReductionFactor1171::new(scope);
        let mut key=Vec::with_capacity_in(factor.scope.len(),cfmd_allocator::NativeAllocation);key.resize(factor.scope.len(),0);
        let mut seen=vec![false;factor.scope.len()];
        for (row,positions) in classes(i){
            if !visible(i,row){continue;}let local_mass=mass(i,row,positions);if local_mass==0{continue;}
            seen.fill(false);let mut valid=true;
            for &(v,c) in &graph.bindings[i]{let word=row[c];if let Some(value)=fixed[v]{if word!=value{valid=false;break;}}else{
                let p=factor.scope.binary_search(&v).expect("scope");if seen[p]&&key[p]!=word{valid=false;break;}key[p]=word;seen[p]=true;
            }}
            if !valid{continue;}
            let value=measure.filter(|&(r,_)|r==i).map(|(_,c)|row[c]);
            let weight=if !measured_support&&matches!(cut.result,ReductionResult1174::Quotient){
                ReductionWeight1171::witness(n,i,positions.at(0).expect("nonempty class"))
            }else{ReductionWeight1171::local(n,i,positions.at(0).expect("nonempty class"),local_mass,value)};
            factor.insert(&key,weight,limit)?;
        }
        if factor.rows.is_empty(){return Ok(Vec::new());}factors.push(factor);
    }
    let pending=graph.elimination.iter().copied().filter(|v|!retained.contains(v)).collect::<Vec<_>>();
    Ok(contract_reduction1179(factors,pending,limit)?.map_or_else(Vec::new,|f|f.rows.into_values().collect()))
}

fn contract_reduction1179<'w>(factors:Vec<ReductionFactor1171<'w>>,pending:Vec<usize>,limit:usize)->Result<Option<ReductionFactor1171<'w>>,kernel_query::RelQueryError>{
    contract_reduction1212(factors.into_iter().map(Arc::new).collect(),pending,limit)
}

/// The same annotated projection algebra either eliminates a variable or
/// partitions its support into disjoint exact restrictions. Every split
/// removes one variable; only actual retained output support can overflow.
fn contract_reduction1212<'w>(mut factors:Vec<Arc<ReductionFactor1171<'w>>>,mut pending:Vec<usize>,limit:usize)->Result<Option<ReductionFactor1171<'w>>,kernel_query::RelQueryError>{
    if factors.is_empty(){return Err(invalid_key_product1127());}
    let all=0..factors.len();
    if !ReductionFactor1171::prune_shared1212(&mut factors,all){return Ok(None);}
    loop {
        pending.retain(|v|factors.iter().any(|f|f.scope.contains(v)));
        if pending.is_empty(){
            let reduced=if factors.len()==1{Arc::unwrap_or_clone(factors.pop().expect("factor"))}else{
                ReductionFactor1171::project1212(factors.iter().map(Arc::as_ref).collect(),None,&[],limit).ok_or_else(invalid_key_product1127)?
            };
            return Ok((!reduced.rows.is_empty()).then_some(reduced));
        }
        let (at,&variable)=pending.iter().enumerate().min_by_key(|&(_,v)|ReductionFactor1171::estimate_bucket(&factors,*v)).expect("nonempty");
        let contains=|f:&ReductionFactor1171<'w>|f.scope.contains(&variable);
        let (bucket,boundary):(Vec<_>,Vec<_>)=factors.iter().map(Arc::as_ref).partition(|f|contains(f));
        if bucket.len()==1{
            let pos=factors.iter().position(|f|contains(f)).expect("bucket");
            let f=Arc::unwrap_or_clone(factors.swap_remove(pos));
            factors.push(Arc::new(f.sum_out(variable,limit)?));
        }else{
            let split_scope=bucket.iter().flat_map(|f|f.scope.iter().copied()).collect::<BTreeSet<_>>();
            let Some(joined)=ReductionFactor1171::project1212(bucket,Some(variable),&boundary,limit)else{
                return partition_reduction1212(&factors,&pending,&split_scope,limit);
            };
            if joined.rows.is_empty(){return Ok(None);}
            factors.retain(|f|!contains(f));
            factors.push(Arc::new(joined));
        }
        pending.swap_remove(at);
        let added=factors.len()-1;
        if !ReductionFactor1171::prune_shared1212(&mut factors,[added]){return Ok(None);}
    }
}

fn partition_reduction1212<'w>(factors:&[Arc<ReductionFactor1171<'w>>],pending:&[usize],candidates:&BTreeSet<usize>,limit:usize)->Result<Option<ReductionFactor1171<'w>>,kernel_query::RelQueryError>{
    let _phase=cfmd_allocator::AllocationPhase::start("native_reduction_partition1212");
    let mut best:Option<(usize,BTreeSet<i64>)>=None;
    for &v in candidates{
        let mut domains=factors.iter().filter_map(|f|f.scope.binary_search(&v).ok().map(|c|f.rows.keys().map(|k|k[c]).collect::<BTreeSet<_>>()));
        let mut domain=domains.next().expect("active separator");
        for other in domains{domain.retain(|word|other.contains(word));}
        if domain.is_empty(){return Ok(None);}
        if domain.len()>1&&best.as_ref().is_none_or(|(old,words)|(domain.len(),!pending.contains(&v),v)<(words.len(),!pending.contains(old),*old)){
            best=Some((v,domain));
        }
    }
    // A one-valued scope cannot exceed the positive local factor census.
    let (variable,domain)=best.ok_or_else(invalid_key_product1127)?;
    let retained=!pending.contains(&variable);
    let remaining=pending.iter().copied().filter(|v|*v!=variable).collect::<Vec<_>>();
    let scope=factors.iter().flat_map(|f|f.scope.iter().copied()).filter(|v|!pending.contains(v)).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();
    let lift=retained.then(||scope.binary_search(&variable).expect("retained separator"));
    let mut result=ReductionFactor1171::new(scope);
    type Rows<'a,'w>=Vec<(&'a ReductionKey1171,&'a ReductionWeight1171<'w>),cfmd_allocator::MetadataAllocation>;
    struct Partition<'a,'w>{column:usize,scope:Vec<usize>,postings:BTreeMap<i64,Rows<'a,'w>>}
    let partitions=factors.iter().map(|f|f.scope.binary_search(&variable).ok().map(|column|{
        let mut scope=f.scope.clone();scope.remove(column);
        let mut postings=BTreeMap::<i64,Rows<'_,'w>>::new();
        for (key,weight) in &f.rows{if domain.contains(&key[column]){postings.entry(key[column]).or_insert_with(||Vec::new_in(cfmd_allocator::MetadataAllocation)).push((key,weight));}}
        Partition{column,scope,postings}
    })).collect::<Vec<_>>();
    for word in domain{
        let restricted=factors.iter().zip(&partitions).map(|(factor,partition)|{
            let Some(partition)=partition else{return Arc::clone(factor);};
            let mut out=ReductionFactor1171::new(partition.scope.clone());
            for &(key,weight) in &partition.postings[&word]{let mut key=key.clone();key.remove(partition.column);out.rows.insert(key,weight.clone());}
            Arc::new(out)
        }).collect();
        if let Some(part)=contract_reduction1212(restricted,remaining.clone(),limit)?{
            debug_assert_eq!(part.scope.len()+usize::from(retained),result.scope.len());
            for (mut key,weight) in part.rows{if let Some(column)=lift{key.insert(column,word);}result.insert(&key,weight,limit)?;}
        }
    }
    Ok((!result.rows.is_empty()).then_some(result))
}

// Contract a fiber or lexicographic prefix in the exact natural semiring.
// Its local tables are restrictions of the immutable graph census; no
// saturated comparison is used, even when both operands exceed u64.
fn exact_fiber_count1179(graph:&EqualityGraph1132,tables:&[&TreeTable1131])->Result<kernel_exact::ExactNatural,kernel_query::RelQueryError>{
    use kernel_exact::ExactNatural;
    if graph.impossible1141||tables.len()!=graph.scopes.len()||tables.iter().any(|t|t.is_empty()){return Ok(ExactNatural::zero());}
    let mut assignment=EqualityAssignments1140::new(graph);
    if assignment.propagate(tables,None).is_none(){return Ok(ExactNatural::zero());}
    let fixed=&assignment.values;
    let limit=tables.iter().try_fold(1usize,|n,t|n.checked_add(t.len())).ok_or_else(invalid_key_product1127)?;
    let mut scalar=ExactNatural::one();let mut factors=Vec::new();
    for (i,table) in tables.iter().enumerate(){
        let scope=graph.scopes[i].iter().copied().filter(|&v|fixed[v].is_none()).collect::<Vec<_>>();
        if scope.is_empty(){
            let mass=graph.matching1210(i,fixed,table).try_fold(0u64,|n,(_,m)|n.checked_add(*m)).ok_or_else(invalid_key_product1127)?;
            if mass==0{return Ok(ExactNatural::zero());}scalar.multiply_u64_assign(mass);continue;
        }
        let mut factor=ReductionFactor1171::new(scope);
        let mut key=Vec::with_capacity_in(factor.scope.len(),cfmd_allocator::NativeAllocation);key.resize(factor.scope.len(),0);
        let mut seen=vec![false;factor.scope.len()];
        for (row,mass) in graph.matching1210(i,fixed,table){
            seen.fill(false);let mut valid=true;
            for &(v,c) in &graph.bindings[i]{let word=row[c];if let Some(value)=fixed[v]{if word!=value{valid=false;break;}}else{
                let p=factor.scope.binary_search(&v).expect("scope");if seen[p]&&key[p]!=word{valid=false;break;}key[p]=word;seen[p]=true;
            }}
            if !valid||*mass==0{continue;}
            let weight=ReductionWeight1171{annotation:ReductionAnnotation1174::Measured{count:ExactNatural::from_u64(*mass),sum:None,nonfinite:false},first:Vec::new_in(cfmd_allocator::NativeAllocation)};
            factor.insert(&key,weight,limit)?;
        }
        if factor.rows.is_empty(){return Ok(ExactNatural::zero());}factors.push(factor);
    }
    if factors.is_empty(){return Ok(scalar);}
    let pending=graph.elimination.iter().copied().filter(|&v|fixed[v].is_none()).collect();
    let Some(factor)=contract_reduction1179(factors,pending,limit)?else{return Ok(ExactNatural::zero());};
    if !factor.scope.is_empty(){return Err(invalid_key_product1127());}
    let mut mass=ExactNatural::zero();
    for weight in factor.rows.into_values(){let ReductionAnnotation1174::Measured{count,..}=weight.annotation else{return Err(invalid_key_product1127());};mass.add_assign(&count);}
    scalar.multiply_assign(&mass);Ok(scalar)
}

#[cfg(test)]
#[derive(Debug,Clone,Copy,Default)]
pub(crate) struct ReductionWork1194 {
    pub(crate) full_builds:usize,
    pub(crate) full_classes:usize,
    pub(crate) patches:usize,
    pub(crate) diff_callbacks:usize,
    pub(crate) changed_classes:usize,
    pub(crate) affected_fibers:usize,
    pub(crate) affected_groups1195:usize,
    pub(crate) conditioned_patches1195:usize,
    pub(crate) partial_patches1195:usize,
    pub(crate) local_classes1195:usize,
    pub(crate) output_changes:usize,
    pub(crate) witness_changes:usize,
    pub(crate) junction_patches1196:usize,
    pub(crate) junction_cohort_evals1197:usize,
    pub(crate) junction_local_class_events1197:usize,
    pub(crate) junction_initial_cohorts1197:usize,
    pub(crate) junction_affected_cohorts1197:usize,
    pub(crate) junction_changed_messages1196:usize,
    pub(crate) junction_posting_visits1197:usize,
    pub(crate) junction_message_lookups1197:usize,
    pub(crate) junction_residual_evals1198:usize,
    pub(crate) junction_residual_postings1198:usize,
    pub(crate) junction_heavy_keys1198:usize,
    pub(crate) junction_initial_residuals1198:usize,
    pub(crate) junction_epoch_changes1199:usize,
    pub(crate) junction_degree_checks1199:usize,
    pub(crate) junction_promotions1199:usize,
    pub(crate) junction_demotions1199:usize,
    pub(crate) junction_route_candidates1199:usize,
    pub(crate) junction_route_moves1199:usize,
    pub(crate) junction_pivot_swaps1199:usize,
    pub(crate) junction_structural_events1199:usize,
    pub(crate) junction_epoch_posting_keys1199:usize,
    pub(crate) component_patches1201:usize,
    pub(crate) component_bucket_visits1201:usize,
    pub(crate) component_postings1201:usize,
    pub(crate) component_discovered1201:usize,
    pub(crate) component_members1201:usize,
    pub(crate) component_contractions1201:usize,
    pub(crate) component_contracted_classes1201:usize,
    pub(crate) component_mass_patches1201:usize,
    pub(crate) component_conditioned_classes1201:usize,
    pub(crate) component_conditioned_postings1201:usize,
    pub(crate) component_delta_contractions1201:usize,
    pub(crate) structural_subtractions1204:usize,
    pub(crate) structural_additions1204:usize,
    pub(crate) witness_candidates1204:usize,
    pub(crate) witness_searches1204:usize,
    pub(crate) witness_rows1204:usize,
    pub(crate) witness_prefix_skipped1204:usize,
    pub(crate) witness_candidate_shortcuts1204:usize,
    pub(crate) witness_conditioned1204:usize,
    pub(crate) anchor_slices1202:usize,
    pub(crate) anchor_postings1202:usize,
    pub(crate) anchor_affected1202:usize,
    pub(crate) anchor_changed_buckets1202:usize,
    pub(crate) access_trees1203:usize,
    pub(crate) access_indirect_edges1203:usize,
    pub(crate) access_omitted_buckets1203:usize,
    pub(crate) access_omitted_postings1203:usize,
    pub(crate) access_planning_postings1203:usize,
}
#[cfg(test)]
thread_local!{static REDUCTION_WORK1194:std::cell::Cell<ReductionWork1194>=std::cell::Cell::new(Default::default());}
#[cfg(test)]
fn record_reduction1194(f:impl FnOnce(&mut ReductionWork1194)){REDUCTION_WORK1194.with(|c|{let mut work=c.get();f(&mut work);c.set(work);});}
#[cfg(test)]
pub(crate) fn take_reduction_work1194()->ReductionWork1194{REDUCTION_WORK1194.with(|c|c.replace(Default::default()))}

// A separated fiber is a product of local role supports. Every unfixed
// retained variable and every unfixed shared eliminated variable occurs in
// every role. Condition on the latter, then sum disjoint fibers by retained
// key. No intermediate support can exceed the local class census.
struct ReductionPartition1194 {
    columns:Vec<Vec<usize>>,
    fixed:Vec<Vec<(usize,i64)>>,
    equalities:Vec<Vec<(usize,usize)>>,
    measure:Option<(usize,usize)>,
    retained_width:usize,
    separator_width:usize,
}
impl ReductionPartition1194 {
    fn compile(cut:&ReductionCut1171)->Result<Option<Self>,kernel_query::RelQueryError>{Self::compile_boundary1195(cut,false)}
    fn separator1195(cut:&ReductionCut1171)->Result<Option<Self>,kernel_query::RelQueryError>{Self::compile_boundary1195(cut,true)}
    fn compile_boundary1195(cut:&ReductionCut1171,partial:bool)->Result<Option<Self>,kernel_query::RelQueryError>{
        let n=cut.end.checked_sub(cut.start).filter(|&n|n>0&&n==cut.hidden.len()).ok_or_else(invalid_key_product1127)?;
        let remap=|(r,c):(usize,usize)|r.checked_sub(cut.start).filter(|&r|r<n).map(|r|(r,c)).ok_or_else(invalid_key_product1127);
        let gate=remap(cut.gate)?;
        let measure=match cut.result{ReductionResult1174::Sum(o)=>Some(remap(o)?),_=>None};
        let keys=cut.keys.iter().copied().map(remap).collect::<Result<Vec<_>,_>>()?;
        let mut edges=cut.edges.iter().map(|&(l,r)|Ok((remap(l)?,remap(r)?))).collect::<Result<Vec<_>,kernel_query::RelQueryError>>()?;
        edges.extend(keys.iter().map(|&o|(o,o)));
        edges.push((gate,gate));
        edges.extend(cut.hidden.iter().enumerate().filter(|(_,h)|**h).map(|(i,_)|((i,0),(i,0))));
        let mut columns=vec![Vec::new();n];
        for &(l,r) in &edges{for (a,c) in [l,r]{if columns[a].len()<=c{columns[a].resize(c+1,0);}}}
        let graph=EqualityGraph1132::new(&PayloadProductProjection1130{columns,output:keys.clone(),tree_edges:edges,predicates:Vec::new(),branch_counts:Vec::new(),structural:None})?;
        let variable=|(r,c):(usize,usize)|graph.bindings[r].iter().find(|&&(_,col)|col==c).map(|&(v,_)|v).ok_or_else(invalid_key_product1127);
        let retained=keys.iter().copied().map(variable).collect::<Result<BTreeSet<_>,_>>()?;
        let mut fixed=vec![None;graph.variable_roles.len()];fixed[variable(gate)?]=Some(1);
        for (i,&hidden) in cut.hidden.iter().enumerate(){if hidden{let v=variable((i,0))?;if fixed[v].is_some_and(|x|x!=0){return Ok(None);}fixed[v]=Some(0);}}
        let mut varying=retained.iter().copied().filter(|&v|fixed[v].is_none()).collect::<Vec<_>>();
        // Every (separator, retained key) contribution is witnessed by a
        // distinct class of one anchor role. Without this cover the total
        // retained per-fiber witnesses can be superlinear in the census.
        if partial&&!(0..n).any(|axis|varying.iter().all(|&v|graph.variable_roles[v].contains(&axis))){return Ok(None);}
        if partial{varying.retain(|&v|graph.variable_roles[v].len()==n);}else if varying.iter().any(|&v|graph.variable_roles[v].len()!=n){return Ok(None);}
        let retained_width=varying.len();
        for (v,roles) in graph.variable_roles.iter().enumerate(){
            if fixed[v].is_none()&&!retained.contains(&v)&&roles.len()>1{
                if roles.len()!=n{if partial{continue;}return Ok(None);}
                varying.push(v);
            }
        }
        if partial&&varying.is_empty(){return Ok(None);}
        let separator_width=varying.len()-retained_width;
        let mut plan=Self{columns:vec![Vec::new();n],fixed:vec![Vec::new();n],equalities:vec![Vec::new();n],measure,retained_width,separator_width};
        for (i,bindings) in graph.bindings.iter().enumerate(){
            let mut first=vec![None;fixed.len()];
            for &(v,c) in bindings{
                if let Some(word)=fixed[v]{plan.fixed[i].push((c,word));}
                else if let Some(p)=first[v]{plan.equalities[i].push((p,c));}else{first[v]=Some(c);}
            }
            for &v in &varying{plan.columns[i].push(first[v].ok_or_else(invalid_key_product1127)?);}
        }
        Ok(Some(plan))
    }
    fn conditioned1195(&self)->bool{self.separator_width!=0}
    fn key(&self,axis:usize,class:&[i64])->Result<Option<ReductionKey1171>,kernel_query::RelQueryError>{
        for &(c,v) in &self.fixed[axis]{if *class.get(c).ok_or_else(invalid_key_product1127)?!=v{return Ok(None);}}
        for &(a,b) in &self.equalities[axis]{if class.get(a).ok_or_else(invalid_key_product1127)?!=class.get(b).ok_or_else(invalid_key_product1127)?{return Ok(None);}}
        let mut key=Vec::with_capacity_in(self.columns[axis].len(),cfmd_allocator::NativeAllocation);
        for &c in &self.columns[axis]{key.push(*class.get(c).ok_or_else(invalid_key_product1127)?);}
        Ok(Some(key))
    }
    fn measure(&self,axis:usize,class:&[i64])->Result<Option<f64>,kernel_query::RelQueryError>{
        if let Some((r,c))=self.measure.filter(|&(r,_)|r==axis){let _=r;let word=*class.get(c).ok_or_else(invalid_key_product1127)?;Ok(Some(f64::from_bits((word^(((word>>63) as u64>>1) as i64)) as u64)))}else{Ok(None)}
    }
}

#[derive(Debug,Clone,Default)]
struct ReductionAxis1194 {
    mass:u64,
    nonfinite:u64,
    sum:Option<kernel_aggregate::ExactF64Sum>,
    firsts:Option<PayloadPostings1189>,
}
impl ReductionAxis1194 {
    fn first(&self)->Option<&PayloadOrder1189>{self.firsts.as_ref().and_then(|p|p.at(0))}
    fn change(&mut self,amount:u64,measure:Option<f64>,add:bool)->Result<(),kernel_query::RelQueryError>{
        let adjust=|n:u64|if add{n.checked_add(amount)}else{n.checked_sub(amount)}.ok_or_else(invalid_key_product1127);
        self.mass=adjust(self.mass)?;
        if amount==0{return Ok(());}
        if let Some(value)=measure{
            if value.is_finite(){let sum=self.sum.get_or_insert_with(Default::default);if add{sum.add_many(value,amount)?;}else{sum.remove_many(value,amount)?;}}
            else{self.nonfinite=adjust(self.nonfinite)?;}
        }
        if self.mass==0{if self.nonfinite!=0{return Err(invalid_key_product1127());}self.sum=None;}
        Ok(())
    }
    fn insert_first(&mut self,label:PayloadOrder1189){if let Some(firsts)=&mut self.firsts{firsts.insert(label);}else{self.firsts=Some(PayloadPostings1189::One(label));}}
    fn remove_first(&mut self,label:&PayloadOrder1189)->Result<(),kernel_query::RelQueryError>{
        let p=self.firsts.as_mut().ok_or_else(invalid_key_product1127)?;
        if p.rank(label).is_none(){return Err(invalid_key_product1127());}
        if !p.remove(label){self.firsts=None;}Ok(())
    }
}
#[derive(Debug,Clone)]
struct ReductionFiber1194 { axes:Vec<ReductionAxis1194,cfmd_allocator::PersistentAllocation> }
impl ReductionFiber1194 {
    fn new(n:usize)->Self{let mut axes=Vec::with_capacity_in(n,cfmd_allocator::PersistentAllocation);axes.resize_with(n,Default::default);Self{axes}}
    fn empty(&self)->bool{self.axes.iter().all(|a|a.mass==0)}
    // All varying group variables are present in role zero. Distinct groups
    // therefore have distinct first role-zero labels; the lexicographic
    // tuple order reduces exactly to that label (not its transient rank).
    fn render(&self,spec:&StructuralRole1134,cut:&ReductionCut1171,prior:&[Arc<PayloadRole1130>],atoms:&ProductAtoms1142)->Result<Option<(Option<PayloadOrder1189>,ProductClass1128)>,kernel_query::RelQueryError>{
        let mut class=Vec::with_capacity_in(spec.width,cfmd_allocator::NativeAllocation);class.extend([1,0]);
        let order=if self.axes.iter().any(|a|a.mass==0){
            if !cut.keys.is_empty()||matches!(cut.result,ReductionResult1174::Quotient){return Ok(None);}
            class.push(0);None
        }else{
            for &(r,c) in &cut.raw{
                let a=self.axes.get(r.checked_sub(cut.start).ok_or_else(invalid_key_product1127)?).ok_or_else(invalid_key_product1127)?;
                let row=prior.get(r).and_then(|role|role.rows.0.get(a.first()?)).ok_or_else(invalid_key_product1127)?;
                class.push(*row.class.get(c).ok_or_else(invalid_key_product1127)?);
            }
            match cut.result{
                ReductionResult1174::Quotient=>{},
                ReductionResult1174::Count=>{
                    let mut count=kernel_exact::ExactNatural::one();for a in &self.axes{count.multiply_u64_assign(a.mass);}
                    let mut exact=kernel_aggregate::ExactCount::default();exact.add_exact(&count);class.push(exact.finish_i64()?);
                }
                ReductionResult1174::Sum((r,_))=>{
                    let axis=r.checked_sub(cut.start).filter(|&r|r<self.axes.len()).ok_or_else(invalid_key_product1127)?;
                    if self.axes[axis].nonfinite!=0{return Err(kernel_aggregate::AggregateError::NonFiniteInput.into());}
                    let mut scale=kernel_exact::ExactNatural::one();for (i,a) in self.axes.iter().enumerate(){if i!=axis{scale.multiply_u64_assign(a.mass);}}
                    let mut sum=self.axes[axis].sum.clone().unwrap_or_default();sum.multiply_exact(&scale);let bits=sum.finish().to_bits() as i64;class.push(bits^(((bits>>63) as u64>>1) as i64));
                }
            }
            Some(self.axes[0].first().ok_or_else(invalid_key_product1127)?.clone())
        };
        if class.len()!=spec.width{return Err(invalid_key_product1127());}
        if !structural_keep1134(spec,&class,atoms)?{return Ok(None);}
        Ok(Some((order,Arc::new(class))))
    }
}
type ReductionFiberKey1194=Vec<i64,cfmd_allocator::PersistentAllocation>;
fn reduction_fiber_key1194(words:&[i64])->ReductionFiberKey1194{let mut key=Vec::with_capacity_in(words.len(),cfmd_allocator::PersistentAllocation);key.extend_from_slice(words);key}
// A conditioned output group sums disjoint separator fibers. The exact
// aggregate is reversible; the witness is an ordered support of active
// fibers, not a componentwise minimum of unrelated tuples. All boundary
// variables occur in role zero, so distinct fibers have distinct first labels.
#[derive(Debug,Clone)]
struct ReductionGroup1195<W:Ord+Clone=PayloadOrder1189> {
    count:kernel_exact::ExactNatural,
    sum:kernel_aggregate::ExactF64Sum,
    nonfinite:usize,
    firsts:PersistentOrdSet<W>,
}
impl<W:Ord+Clone> Default for ReductionGroup1195<W>{
    fn default()->Self{Self{count:Default::default(),sum:Default::default(),nonfinite:0,firsts:Default::default()}}
}
impl<W:Ord+Clone> ReductionGroup1195<W>{
    fn empty(&self)->bool{self.firsts.is_empty()}
    fn change_first(&mut self,first:&W,add:bool)->Result<(),kernel_query::RelQueryError>{
        if !(if add{self.firsts.insert(first.clone())}else{self.firsts.remove(first)}){return Err(invalid_key_product1127());}Ok(())
    }
    fn change_count(&mut self,count:&kernel_exact::ExactNatural,add:bool)->Result<(),kernel_query::RelQueryError>{
        if add{self.count.add_assign(count);}else if !self.count.checked_sub_assign(count){return Err(invalid_key_product1127());}Ok(())
    }
    fn change_sum(&mut self,sum:Option<&kernel_aggregate::ExactF64Sum>,nonfinite:bool,add:bool)->Result<(),kernel_query::RelQueryError>{
        if nonfinite{self.nonfinite=if add{self.nonfinite.checked_add(1)}else{self.nonfinite.checked_sub(1)}.ok_or_else(invalid_key_product1127)?;}
        if let Some(sum)=sum{if add{self.sum.merge(sum);}else{self.sum.remove_sum(sum);}}Ok(())
    }
    fn result(&self,result:ReductionResult1174)->Result<Option<i64>,kernel_query::RelQueryError>{
        Ok(match result{
            ReductionResult1174::Quotient=>None,
            ReductionResult1174::Count=>{let mut exact=kernel_aggregate::ExactCount::default();exact.add_exact(&self.count);Some(exact.finish_i64()?)},
            ReductionResult1174::Sum(_)=>{
                if self.nonfinite!=0{return Err(kernel_aggregate::AggregateError::NonFiniteInput.into());}
                let bits=self.sum.finish().to_bits() as i64;Some(bits^(((bits>>63) as u64>>1) as i64))
            }
        })
    }
}
impl ReductionGroup1195<PayloadOrder1189>{
    fn change(&mut self,cut:&ReductionCut1171,fiber:&ReductionFiber1194,add:bool)->Result<(),kernel_query::RelQueryError>{
        if fiber.axes.iter().any(|a|a.mass==0){return Ok(());}
        let first=fiber.axes[0].first().ok_or_else(invalid_key_product1127)?;
        self.change_first(first,add)?;
        match cut.result{
            ReductionResult1174::Quotient=>{},
            ReductionResult1174::Count=>{
                let mut count=kernel_exact::ExactNatural::one();for a in &fiber.axes{count.multiply_u64_assign(a.mass);}
                self.change_count(&count,add)?;
            }
            ReductionResult1174::Sum((r,_))=>{
                let axis=r.checked_sub(cut.start).filter(|&r|r<fiber.axes.len()).ok_or_else(invalid_key_product1127)?;
                let mut scale=kernel_exact::ExactNatural::one();for (i,a) in fiber.axes.iter().enumerate(){if i!=axis{scale.multiply_u64_assign(a.mass);}}
                let term=fiber.axes[axis].sum.as_ref().map(|sum|{let mut term=sum.clone();term.multiply_exact(&scale);term});
                self.change_sum(term.as_ref(),fiber.axes[axis].nonfinite!=0,add)?;
            }
        }
        Ok(())
    }
    fn render(&self,spec:&StructuralRole1134,cut:&ReductionCut1171,plan:&ReductionPartition1194,prior:&[Arc<PayloadRole1130>],fibers:&PersistentOrdMap<ReductionFiberKey1194,Arc<ReductionFiber1194>>,atoms:&ProductAtoms1142)->Result<Option<(Option<PayloadOrder1189>,ProductClass1128)>,kernel_query::RelQueryError>{
        let mut class=Vec::with_capacity_in(spec.width,cfmd_allocator::NativeAllocation);class.extend([1,0]);
        let order=if let Some(label)=self.firsts.value_at_rank(0){
            let row=prior.get(cut.start).and_then(|r|r.rows.0.get(label)).ok_or_else(invalid_key_product1127)?;
            let key=plan.key(0,&row.class)?.ok_or_else(invalid_key_product1127)?;
            let fiber=fibers.get(key.as_slice()).ok_or_else(invalid_key_product1127)?;
            if fiber.axes[0].first()!=Some(label)||fiber.axes.iter().any(|a|a.mass==0){return Err(invalid_key_product1127());}
            for &(r,c) in &cut.raw{
                let axis=fiber.axes.get(r.checked_sub(cut.start).ok_or_else(invalid_key_product1127)?).ok_or_else(invalid_key_product1127)?;
                let row=prior.get(r).and_then(|role|role.rows.0.get(axis.first()?)).ok_or_else(invalid_key_product1127)?;
                class.push(*row.class.get(c).ok_or_else(invalid_key_product1127)?);
            }
            if let Some(value)=self.result(cut.result)?{class.push(value);}
            Some(label.clone())
        }else{
            if !cut.keys.is_empty()||matches!(cut.result,ReductionResult1174::Quotient){return Ok(None);}
            class.push(0);None
        };
        if class.len()!=spec.width{return Err(invalid_key_product1127());}
        if !structural_keep1134(spec,&class,atoms)?{return Ok(None);}
        Ok(Some((order,Arc::new(class))))
    }
}

#[derive(Debug,Clone,Default)]
struct ReductionSupport1194 {
    fibers:PersistentOrdMap<ReductionFiberKey1194,Arc<ReductionFiber1194>>,
    groups1195:Option<PersistentOrdMap<ReductionFiberKey1194,ReductionGroup1195>>,
    order:PersistentOrdSet<Option<PayloadOrder1189>>,
}
struct ReductionClassEvent1194 {
    axis:usize,
    class:ProductClass1128,
    before:Option<(u64,PayloadOrder1189)>,
    after:Option<(u64,PayloadOrder1189)>,
}
fn reduction_class_state1194(p:Option<&PayloadPostings1189>)->Option<(u64,PayloadOrder1189)>{p.map(|p|(p.len() as u64,p.at(0).expect("nonempty class").clone()))}

impl ReductionSupport1194 {
    fn build(spec:&StructuralRole1134,cut:&ReductionCut1171,plan:&ReductionPartition1194,prior:&[Arc<PayloadRole1130>],atoms:&ProductAtoms1142)->Result<PayloadRole1130,kernel_query::RelQueryError>{
        let _phase=cfmd_allocator::AllocationPhase::start("reduction1194_partition_build");
        let roles=prior.get(cut.start..cut.end).ok_or_else(invalid_key_product1127)?;
        let n=roles.len();let mut fibers=BTreeMap::<ReductionKey1171,ReductionFiber1194>::new();
        #[cfg(test)] record_reduction1194(|w|{w.full_builds+=1;w.full_classes+=roles.iter().map(|r|r.classes.len()).sum::<usize>();});
        if cut.keys.is_empty()&&!plan.conditioned1195(){fibers.insert(Vec::new_in(cfmd_allocator::NativeAllocation),ReductionFiber1194::new(n));}
        for (axis,role) in roles.iter().enumerate(){for (class,postings) in &role.classes{
            let Some(key)=plan.key(axis,class)? else{continue;};let fiber=fibers.entry(key).or_insert_with(||ReductionFiber1194::new(n));
            let local=&mut fiber.axes[axis];local.change(postings.len() as u64,plan.measure(axis,class)?,true)?;local.insert_first(postings.at(0).ok_or_else(invalid_key_product1127)?.clone());
        }}
        let mut outputs=Vec::new_in(cfmd_allocator::MetadataAllocation);let mut entries=Vec::with_capacity_in(fibers.len(),cfmd_allocator::MetadataAllocation);
        let mut grouped=plan.conditioned1195().then(BTreeMap::<ReductionFiberKey1194,ReductionGroup1195>::new);
        if let Some(groups)=&mut grouped{if cut.keys.is_empty(){groups.insert(reduction_fiber_key1194(&[]),ReductionGroup1195::default());}}
        for (key,fiber) in fibers{
            if let Some(groups)=&mut grouped{
                if !fiber.axes.iter().any(|a|a.mass==0){groups.entry(reduction_fiber_key1194(&key[..plan.retained_width])).or_default().change(cut,&fiber,true)?;}
            }else if let Some(output)=fiber.render(spec,cut,prior,atoms)?{outputs.push(output);}
            entries.push((reduction_fiber_key1194(&key),Arc::new(fiber)));
        }
        let fibers=PersistentOrdMap::from_sorted_unique_in1059(entries).ok_or_else(invalid_key_product1127)?;
        let groups1195=if let Some(groups)=grouped{
            let mut entries=Vec::with_capacity_in(groups.len(),cfmd_allocator::MetadataAllocation);
            for (key,group) in groups{if let Some(output)=group.render(spec,cut,plan,prior,&fibers,atoms)?{outputs.push(output);}entries.push((key,group));}
            Some(PersistentOrdMap::from_sorted_unique_in1059(entries).ok_or_else(invalid_key_product1127)?)
        }else{None};
        outputs.sort_unstable_by(|a,b|a.0.cmp(&b.0));
        let order=PersistentOrdSet::from_sorted_unique_by1065(&outputs,|o|&o.0).ok_or_else(invalid_key_product1127)?;
        let mut builder=PayloadRoleBuilder1190::default();for (_,class) in outputs{builder.push_shared(0,None,class);}
        if spec.optional{let mut class=Vec::with_capacity_in(spec.width,cfmd_allocator::NativeAllocation);class.resize(spec.width,0);builder.push(None,class);}
        let mut role=builder.finish(false);
        role.reduction1194=Some(ReductionState1195::Product(Arc::new(Self{fibers,groups1195,order})));Ok(role)
    }
    fn patch(spec:&StructuralRole1134,cut:&ReductionCut1171,plan:&ReductionPartition1194,prior:&[Arc<PayloadRole1130>],old_prior:&[Arc<PayloadRole1130>],old:&Arc<PayloadRole1130>,atoms:&ProductAtoms1142)->Result<Arc<PayloadRole1130>,kernel_query::RelQueryError>{
        let _phase=cfmd_allocator::AllocationPhase::start("reduction1194_partition_patch");
        let mut events=BTreeMap::<ReductionKey1171,Vec<ReductionClassEvent1194,cfmd_allocator::MetadataAllocation>>::new();
        let mut status=Ok(());let n=cut.end-cut.start;
        #[cfg(test)] let mut callbacks=0;#[cfg(test)] let mut changed=0;
        for axis in 0..n{
            let b=&old_prior[cut.start+axis];let a=&prior[cut.start+axis];
            b.classes.visit_exact_changes(&a.classes,|class,b,a|{
                #[cfg(test)] {callbacks+=1;}
                if status.is_err(){return;}
                let before=reduction_class_state1194(b);let after=reduction_class_state1194(a);if before==after{return;}
                match plan.key(axis,class){Ok(Some(key))=>{
                    #[cfg(test)] {changed+=1;}
                    events.entry(key).or_insert_with(||Vec::new_in(cfmd_allocator::MetadataAllocation)).push(ReductionClassEvent1194{axis,class:Arc::clone(class),before,after});
                },Ok(None)=>{},Err(err)=>status=Err(err)}
            });
        }
        status?;
        #[cfg(test)] record_reduction1194(|w|{w.patches+=1;w.diff_callbacks+=callbacks;w.changed_classes+=changed;w.affected_fibers+=events.len();});
        if events.is_empty(){return Ok(Arc::clone(old));}
        let mut role=old.as_ref().clone();let state=Arc::make_mut(role.reduction1194.as_mut().and_then(ReductionState1195::product_mut).ok_or_else(invalid_key_product1127)?);
        let mut removals=Vec::new_in(cfmd_allocator::MetadataAllocation);let mut insertions=Vec::new_in(cfmd_allocator::MetadataAllocation);
        let mut group_before=BTreeMap::new();
        let mut changed_fibers=Vec::new_in(cfmd_allocator::MetadataAllocation);
        if let Some(groups)=&mut state.groups1195{
            // Capture output once per touched retained key, before changing any
            // local support. All old contributions must be removed before any
            // insertion, since order labels can move between separator fibers.
            for key in events.keys(){
                let group_key=&key[..plan.retained_width];
                if !group_before.contains_key(group_key){
                    let before=match groups.get(group_key){Some(group)=>group.render(spec,cut,plan,old_prior,&state.fibers,atoms)?,None=>None};
                    group_before.insert(reduction_fiber_key1194(group_key),before);
                }
            }
            #[cfg(test)] record_reduction1194(|w|{w.affected_groups1195+=group_before.len();w.conditioned_patches1195+=1;});
            for key in events.keys(){
                if let Some(fiber)=state.fibers.get(key.as_slice()){
                    if !fiber.axes.iter().any(|a|a.mass==0){groups.get_mut(&key[..plan.retained_width]).ok_or_else(invalid_key_product1127)?.change(cut,fiber,false)?;}
                }
            }
        }
        for (key,events) in events{
            let mut fiber=state.fibers.get(key.as_slice()).cloned().unwrap_or_else(||Arc::new(ReductionFiber1194::new(n)));
            let before=if plan.conditioned1195(){None}else{fiber.render(spec,cut,old_prior,atoms)?};
            let local=Arc::make_mut(&mut fiber);
            // Remove all displaced firsts before inserting new labels; a full
            // producer or migration can reassign an old label to another class.
            for event in &events{
                let axis=&mut local.axes[event.axis];let before=event.before.as_ref();let after=event.after.as_ref();
                let b=before.map_or(0,|p|p.0);let a=after.map_or(0,|p|p.0);
                if b>a{axis.change(b-a,plan.measure(event.axis,&event.class)?,false)?;}
                if let Some((_,label))=before.filter(|p|after.is_none_or(|a|a.1!=p.1)){axis.remove_first(label)?;}
            }
            for event in &events{
                let axis=&mut local.axes[event.axis];let before=event.before.as_ref();let after=event.after.as_ref();
                let b=before.map_or(0,|p|p.0);let a=after.map_or(0,|p|p.0);
                if a>b{axis.change(a-b,plan.measure(event.axis,&event.class)?,true)?;}
                if let Some((_,label))=after.filter(|p|before.is_none_or(|b|b.1!=p.1)){axis.insert_first(label.clone());}
                #[cfg(test)] if before.map(|p|&p.1)!=after.map(|p|&p.1){record_reduction1194(|w|w.witness_changes+=1);}
            }
            if plan.conditioned1195(){changed_fibers.push(reduction_fiber_key1194(&key));}
            else{
                let after=local.render(spec,cut,prior,atoms)?;
                if before!=after{
                    #[cfg(test)] record_reduction1194(|w|w.output_changes+=1);
                    if let Some((order,class))=before{removals.push((order,class));}if let Some(output)=after{insertions.push(output);}
                }
            }
            if local.empty()&&(plan.conditioned1195()||!cut.keys.is_empty()){state.fibers.remove(&reduction_fiber_key1194(&key));}
            else{state.fibers.insert(reduction_fiber_key1194(&key),fiber);}
        }
        if let Some(groups)=&mut state.groups1195{
            for key in changed_fibers{
                if let Some(fiber)=state.fibers.get(key.as_slice()){
                    if fiber.axes.iter().any(|a|a.mass==0){continue;}
                    let group_key=&key[..plan.retained_width];
                    if groups.get(group_key).is_none(){groups.insert(reduction_fiber_key1194(group_key),ReductionGroup1195::default());}
                    groups.get_mut(group_key).ok_or_else(invalid_key_product1127)?.change(cut,fiber,true)?;
                }
            }
            for (key,before) in group_before{
                let after=match groups.get(key.as_slice()){Some(group)=>group.render(spec,cut,plan,prior,&state.fibers,atoms)?,None=>None};
                if before!=after{
                    #[cfg(test)] record_reduction1194(|w|w.output_changes+=1);
                    if let Some((order,class))=before{removals.push((order,class));}if let Some(output)=after{insertions.push(output);}
                }
                if !cut.keys.is_empty()&&groups.get(key.as_slice()).is_some_and(ReductionGroup1195::empty){groups.remove(&key);}
            }
        }
        // Split the borrow: ordered output support is the placement index,
        // while PayloadRows1189 remains the sole emitted occurrence owner.
        let mut state=role.reduction1194.take().ok_or_else(invalid_key_product1127)?;let order=&mut Arc::make_mut(state.product_mut().ok_or_else(invalid_key_product1127)?).order;
        for (label,class) in removals{
            let rank=order.rank_of(&label).ok_or_else(invalid_key_product1127)?;
            let row=role.remove_at1189(rank).ok_or_else(invalid_key_product1127)?;
            if row.class!=class||row.handle.is_some()||!order.remove(&label){return Err(invalid_key_product1127());}
        }
        for (label,class) in insertions{
            let rank=order.rank_before(&label);if !order.insert(label){return Err(invalid_key_product1127());}
            role.insert_at1189(rank,0,None,class);
        }
        role.reduction1194=Some(state);Ok(Arc::new(role))
    }
}

// A common separator partitions complete joined tuples even when retained
// variables occur in only a subset of the roles. The index contains class
// references, not occurrences or a second mass/row owner. A touched separator
// contracts only its local authoritative classes. Its contributions are then
// subtracted/added from persistent output groups with exact signed arithmetic.
#[derive(Debug,Clone)]
enum ReductionState1195 {
    Product(Arc<ReductionSupport1194>),
    Separator(Arc<ReductionSeparatorSupport1195>),
    Junction(Arc<ReductionJunctionSupport1196>),
    Component(Arc<ReductionComponentSupport1201>),
}
impl ReductionState1195 {
    #[cfg(test)]
    fn product(&self)->Option<&ReductionSupport1194>{match self{Self::Product(s)=>Some(s),_=>None}}
    fn product_mut(&mut self)->Option<&mut Arc<ReductionSupport1194>>{match self{Self::Product(s)=>Some(s),_=>None}}
    fn separator(&self)->Option<&ReductionSeparatorSupport1195>{match self{Self::Separator(s)=>Some(s),_=>None}}
    fn separator_mut(&mut self)->Option<&mut Arc<ReductionSeparatorSupport1195>>{match self{Self::Separator(s)=>Some(s),_=>None}}
}
type ReductionWitness1195=Arc<Vec<PayloadOrder1189,cfmd_allocator::PersistentAllocation>>;
type ReductionOutput1195=(Option<ReductionWitness1195>,ProductClass1128);
#[derive(Debug,Clone)]
struct ReductionSeparatorFiber1195 {
    classes:Vec<PersistentOrdSet<ProductClass1128>,cfmd_allocator::PersistentAllocation>,
}
impl ReductionSeparatorFiber1195 {
    fn new(n:usize)->Self{let mut classes=Vec::with_capacity_in(n,cfmd_allocator::PersistentAllocation);classes.resize_with(n,Default::default);Self{classes}}
    fn empty(&self)->bool{self.classes.iter().all(PersistentOrdSet::is_empty)}
    fn contributions(&self,cut:&ReductionCut1171,prior:&[Arc<PayloadRole1130>],limit:usize)->Result<Vec<ReductionContribution1195,cfmd_allocator::MetadataAllocation>,kernel_query::RelQueryError>{
        let mut output=Vec::new_in(cfmd_allocator::MetadataAllocation);
        if self.classes.iter().any(PersistentOrdSet::is_empty){return Ok(output);}
        let mut input=Vec::with_capacity_in(self.classes.len(),cfmd_allocator::MetadataAllocation);
        for (i,classes) in self.classes.iter().enumerate(){
            let role=prior.get(cut.start+i).ok_or_else(invalid_key_product1127)?;
            let mut rows=Vec::with_capacity_in(classes.len(),cfmd_allocator::MetadataAllocation);
            for class in classes{rows.push(role.classes.get_key_value(class).ok_or_else(invalid_key_product1127)?);}
            input.push(rows);
        }
        #[cfg(test)] record_reduction1194(|w|w.local_classes1195+=input.iter().map(|r|r.len()).sum::<usize>());
        for weight in reduce_weights_on1195(cut,input.len(),|i|input[i].iter().copied(),Some(limit))?{
            let mut key=Vec::with_capacity_in(cut.keys.len(),cfmd_allocator::NativeAllocation);
            for &(r,c) in &cut.keys{key.push(*weight.witness_row1194(prior,cut.start,r)?.class.get(c).ok_or_else(invalid_key_product1127)?);}
            let mut witness=Vec::with_capacity_in(weight.first.len(),cfmd_allocator::PersistentAllocation);
            for label in &weight.first{witness.push(label.ok_or_else(invalid_key_product1127)?.clone());}
            output.push(ReductionContribution1195{key,witness:Arc::new(witness),annotation:weight.annotation});
        }
        Ok(output)
    }
}
struct ReductionContribution1195 {
    key:ReductionKey1171,
    witness:ReductionWitness1195,
    annotation:ReductionAnnotation1174,
}
impl ReductionGroup1195<ReductionWitness1195>{
    fn contribution(&mut self,cut:&ReductionCut1171,c:&ReductionContribution1195,add:bool)->Result<(),kernel_query::RelQueryError>{
        self.change_first(&c.witness,add)?;
        match (cut.result,&c.annotation){
            (ReductionResult1174::Quotient,ReductionAnnotation1174::Support)=>{},
            (ReductionResult1174::Count,ReductionAnnotation1174::Measured{count,..})=>self.change_count(count,add)?,
            (ReductionResult1174::Sum(_),ReductionAnnotation1174::Measured{sum,nonfinite,..})=>self.change_sum(sum.as_ref(),*nonfinite,add)?,
            _=>return Err(invalid_key_product1127()),
        }
        Ok(())
    }
    fn render_separator(&self,spec:&StructuralRole1134,cut:&ReductionCut1171,prior:&[Arc<PayloadRole1130>],atoms:&ProductAtoms1142)->Result<Option<ReductionOutput1195>,kernel_query::RelQueryError>{
        let mut class=Vec::with_capacity_in(spec.width,cfmd_allocator::NativeAllocation);class.extend([1,0]);
        let order=if let Some(witness)=self.firsts.value_at_rank(0){
            for &(r,c) in &cut.raw{
                let label=witness.get(r.checked_sub(cut.start).ok_or_else(invalid_key_product1127)?).ok_or_else(invalid_key_product1127)?;
                let row=prior.get(r).and_then(|role|role.rows.0.get(label)).ok_or_else(invalid_key_product1127)?;
                class.push(*row.class.get(c).ok_or_else(invalid_key_product1127)?);
            }
            if let Some(value)=self.result(cut.result)?{class.push(value);}
            Some(Arc::clone(witness))
        }else{
            if !cut.keys.is_empty()||matches!(cut.result,ReductionResult1174::Quotient){return Ok(None);}
            class.push(0);None
        };
        if class.len()!=spec.width{return Err(invalid_key_product1127());}
        if !structural_keep1134(spec,&class,atoms)?{return Ok(None);}
        Ok(Some((order,Arc::new(class))))
    }
}
#[derive(Debug,Clone,Default)]
struct ReductionSeparatorSupport1195 {
    fibers:PersistentOrdMap<ReductionFiberKey1194,Arc<ReductionSeparatorFiber1195>>,
    groups:PersistentOrdMap<ReductionFiberKey1194,ReductionGroup1195<ReductionWitness1195>>,
    order:PersistentOrdSet<Option<ReductionWitness1195>>,
    // Same visible-class census as general reduce_weights1178. Local
    // contraction and total output support retain its original factor cap.
    visible:usize,
}
impl ReductionSeparatorSupport1195 {
    fn visible(cut:&ReductionCut1171,axis:usize,class:&[i64])->bool{(!cut.hidden[axis]||class[0]==0)&&(cut.start+axis!=cut.gate.0||class[cut.gate.1]==1)}
    fn limit(&self)->Result<usize,kernel_query::RelQueryError>{self.visible.checked_add(1).ok_or_else(invalid_key_product1127)}
    fn add(&mut self,cut:&ReductionCut1171,c:&ReductionContribution1195,limit:usize)->Result<(),kernel_query::RelQueryError>{
        if self.groups.get(c.key.as_slice()).is_none(){
            if self.groups.len()>=limit{return Err(invalid_key_product1127());}
            self.groups.insert(reduction_fiber_key1194(&c.key),ReductionGroup1195::default());
        }
        self.groups.get_mut(c.key.as_slice()).ok_or_else(invalid_key_product1127)?.contribution(cut,c,true)
    }
    fn remove(&mut self,cut:&ReductionCut1171,c:&ReductionContribution1195)->Result<(),kernel_query::RelQueryError>{
        let group=self.groups.get_mut(c.key.as_slice()).ok_or_else(invalid_key_product1127)?;group.contribution(cut,c,false)?;
        if group.empty()&&!cut.keys.is_empty(){self.groups.remove(&reduction_fiber_key1194(&c.key));}Ok(())
    }
    fn build(spec:&StructuralRole1134,cut:&ReductionCut1171,plan:&ReductionPartition1194,prior:&[Arc<PayloadRole1130>],atoms:&ProductAtoms1142)->Result<PayloadRole1130,kernel_query::RelQueryError>{
        let _phase=cfmd_allocator::AllocationPhase::start("reduction1195_separator_build");
        let roles=prior.get(cut.start..cut.end).ok_or_else(invalid_key_product1127)?;let n=roles.len();
        let mut scratch=BTreeMap::<ReductionKey1171,ReductionSeparatorFiber1195>::new();let mut state=Self::default();
        #[cfg(test)] record_reduction1194(|w|{w.full_builds+=1;w.full_classes+=roles.iter().map(|r|r.classes.len()).sum::<usize>();});
        for (axis,role) in roles.iter().enumerate(){for (class,_) in &role.classes{
            if Self::visible(cut,axis,class){state.visible=state.visible.checked_add(1).ok_or_else(invalid_key_product1127)?;}
            let Some(key)=plan.key(axis,class)?else{continue;};let fiber=scratch.entry(key).or_insert_with(||ReductionSeparatorFiber1195::new(n));
            if !fiber.classes[axis].insert(Arc::clone(class)){return Err(invalid_key_product1127());}
        }}
        let limit=state.limit()?;
        if cut.keys.is_empty(){state.groups.insert(reduction_fiber_key1194(&[]),ReductionGroup1195::default());}
        let mut entries=Vec::with_capacity_in(scratch.len(),cfmd_allocator::MetadataAllocation);
        for (key,fiber) in scratch{
            for c in fiber.contributions(cut,prior,limit)?{state.add(cut,&c,limit)?;}
            entries.push((reduction_fiber_key1194(&key),Arc::new(fiber)));
        }
        state.fibers=PersistentOrdMap::from_sorted_unique_in1059(entries).ok_or_else(invalid_key_product1127)?;
        let mut outputs=Vec::with_capacity_in(state.groups.len(),cfmd_allocator::MetadataAllocation);
        for (_,group) in &state.groups{if let Some(output)=group.render_separator(spec,cut,prior,atoms)?{outputs.push(output);}}
        outputs.sort_unstable_by(|a,b|a.0.cmp(&b.0));state.order=PersistentOrdSet::from_sorted_unique_by1065(&outputs,|o|&o.0).ok_or_else(invalid_key_product1127)?;
        let mut builder=PayloadRoleBuilder1190::default();for (_,class) in outputs{builder.push_shared(0,None,class);}
        if spec.optional{let mut class=Vec::with_capacity_in(spec.width,cfmd_allocator::NativeAllocation);class.resize(spec.width,0);builder.push(None,class);}
        let mut role=builder.finish(false);role.reduction1194=Some(ReductionState1195::Separator(Arc::new(state)));Ok(role)
    }
    fn patch(spec:&StructuralRole1134,cut:&ReductionCut1171,plan:&ReductionPartition1194,prior:&[Arc<PayloadRole1130>],old_prior:&[Arc<PayloadRole1130>],old:&Arc<PayloadRole1130>,atoms:&ProductAtoms1142)->Result<Arc<PayloadRole1130>,kernel_query::RelQueryError>{
        let _phase=cfmd_allocator::AllocationPhase::start("reduction1195_separator_patch");
        let before_state=old.reduction1194.as_ref().and_then(ReductionState1195::separator).ok_or_else(invalid_key_product1127)?;
        let mut events=BTreeMap::<ReductionKey1171,Vec<(usize,ProductClass1128,bool,bool),cfmd_allocator::MetadataAllocation>>::new();
        let mut visible=before_state.visible;let n=cut.end-cut.start;let mut status=Ok(());
        #[cfg(test)] let mut callbacks=0;#[cfg(test)] let mut changed=0;
        for axis in 0..n{old_prior[cut.start+axis].classes.visit_exact_changes(&prior[cut.start+axis].classes,|class,b,a|{
            #[cfg(test)] {callbacks+=1;}
            if status.is_err(){return;}
            if b.is_some()!=a.is_some()&&Self::visible(cut,axis,class){
                let next=if a.is_some(){visible.checked_add(1)}else{visible.checked_sub(1)};
                let Some(next)=next else{status=Err(invalid_key_product1127());return;};visible=next;
            }
            if reduction_class_state1194(b)==reduction_class_state1194(a){return;}
            match plan.key(axis,class){Ok(Some(key))=>{
                #[cfg(test)] {changed+=1;}
                events.entry(key).or_insert_with(||Vec::new_in(cfmd_allocator::MetadataAllocation)).push((axis,Arc::clone(class),b.is_some(),a.is_some()));
            },Ok(None)=>{},Err(err)=>status=Err(err)}
        });}
        status?;
        #[cfg(test)] record_reduction1194(|w|{w.patches+=1;w.partial_patches1195+=1;w.diff_callbacks+=callbacks;w.changed_classes+=changed;w.affected_fibers+=events.len();});
        if events.is_empty()&&visible==before_state.visible{return Ok(Arc::clone(old));}
        let old_limit=before_state.limit()?;
        let mut role=old.as_ref().clone();let mut support=role.reduction1194.take().ok_or_else(invalid_key_product1127)?;
        let state=Arc::make_mut(support.separator_mut().ok_or_else(invalid_key_product1127)?);state.visible=visible;let limit=state.limit()?;
        let mut before_groups=BTreeMap::<ReductionKey1171,Option<ReductionOutput1195>>::new();
        let mut remember=|key:&ReductionKey1171|->Result<(),kernel_query::RelQueryError>{
            if !before_groups.contains_key(key){let before=match before_state.groups.get(key.as_slice()){Some(g)=>g.render_separator(spec,cut,old_prior,atoms)?,None=>None};before_groups.insert(key.clone(),before);}Ok(())
        };
        // Drain old contributions first; a witness label can move to another
        // separator or group. New contractions see only the new local index.
        for (key,events) in &events{
            let mut fiber=state.fibers.get(key.as_slice()).cloned().unwrap_or_else(||Arc::new(ReductionSeparatorFiber1195::new(n)));
            for c in fiber.contributions(cut,old_prior,old_limit)?{remember(&c.key)?;state.remove(cut,&c)?;}
            let local=Arc::make_mut(&mut fiber);
            for (axis,class,b,a) in events{if *b&&!*a&&!local.classes[*axis].remove(class){return Err(invalid_key_product1127());}}
            for (axis,class,b,a) in events{if !*b&&*a&&!local.classes[*axis].insert(Arc::clone(class)){return Err(invalid_key_product1127());}}
            if local.empty(){state.fibers.remove(&reduction_fiber_key1194(key));}else{state.fibers.insert(reduction_fiber_key1194(key),fiber);}
        }
        for key in events.keys(){if let Some(fiber)=state.fibers.get(key.as_slice()){
            let contributions=fiber.contributions(cut,prior,limit)?;for c in contributions{remember(&c.key)?;state.add(cut,&c,limit)?;}
        }}
        if state.groups.len()>limit{return Err(invalid_key_product1127());}
        #[cfg(test)] record_reduction1194(|w|w.affected_groups1195+=before_groups.len());
        let mut removals=Vec::new_in(cfmd_allocator::MetadataAllocation);let mut insertions=Vec::new_in(cfmd_allocator::MetadataAllocation);
        for (key,before) in before_groups{
            let after=match state.groups.get(key.as_slice()){Some(g)=>g.render_separator(spec,cut,prior,atoms)?,None=>None};
            if before!=after{
                #[cfg(test)] record_reduction1194(|w|w.output_changes+=1);
                if let Some(output)=before{removals.push(output);}if let Some(output)=after{insertions.push(output);}
            }
        }
        for (label,class) in removals{
            let rank=state.order.rank_of(&label).ok_or_else(invalid_key_product1127)?;let row=role.remove_at1189(rank).ok_or_else(invalid_key_product1127)?;
            if row.class!=class||row.handle.is_some()||!state.order.remove(&label){return Err(invalid_key_product1127());}
        }
        for (label,class) in insertions{
            let rank=state.order.rank_before(&label);if !state.order.insert(label){return Err(invalid_key_product1127());}role.insert_at1189(rank,0,None,class);
        }
        role.reduction1194=Some(support);Ok(Arc::new(role))
    }
}

include!("causal_reduction_junction1196.rs");
include!("causal_reduction_component1201.rs");

fn structural_reduction1171(spec:&StructuralRole1134,prior:&[Arc<PayloadRole1130>],atoms:&ProductAtoms1142)->Result<PayloadRole1130,kernel_query::RelQueryError>{
    let StructuralRoleKind1134::Reduction1171{cut}=&spec.kind else{return Err(invalid_key_product1127());};
    if let Some(plan)=ReductionPartition1194::compile(cut)?{return ReductionSupport1194::build(spec,cut,&plan,prior,atoms);}
    if let Some(plan)=ReductionPartition1194::separator1195(cut)?{return ReductionSeparatorSupport1195::build(spec,cut,&plan,prior,atoms);}
    if let Some(plan)=ReductionJunctionPlan1196::compile(cut)?{return ReductionJunctionSupport1196::build(spec,cut,&plan,prior,atoms);}
    ReductionComponentSupport1201::build(spec,cut,prior,atoms)
}
#[cfg(test)]
fn reduction_contract_role1194(spec:&StructuralRole1134,cut:&ReductionCut1171,prior:&[Arc<PayloadRole1130>],atoms:&ProductAtoms1142)->Result<PayloadRole1130,kernel_query::RelQueryError>{
    let mut role=PayloadRoleBuilder1190::default();let mut weights=reduce_weights1178(cut,prior)?;
    weights.sort_unstable_by(|a,b|a.first.cmp(&b.first));
    if weights.is_empty()&&cut.keys.is_empty()&&!matches!(cut.result,ReductionResult1174::Quotient){
        let mut class=Vec::with_capacity_in(spec.width,cfmd_allocator::NativeAllocation);class.extend([1,0,0]);if structural_keep1134(spec,&class,atoms)?{role.push(None,class);}
    }
    for weight in weights{
        let mut class=Vec::with_capacity_in(spec.width,cfmd_allocator::NativeAllocation);class.extend([1,0]);
        for &(r,c) in &cut.raw{class.push(weight.witness_row1194(prior,cut.start,r)?.class[c]);}
        if !matches!(cut.result,ReductionResult1174::Quotient){class.push(weight.result(matches!(cut.result,ReductionResult1174::Sum(_)))?);}
        if structural_keep1134(spec,&class,atoms)?{role.push(None,class);}
    }
    if spec.optional{let mut class=Vec::with_capacity_in(spec.width,cfmd_allocator::NativeAllocation);class.resize(spec.width,0);role.push(None,class);}
    Ok(role.finish(false))
}

#[cfg(test)]
#[test]
fn cont1171_reduction_exact_oracle(){
    let make=|length:usize,mask:usize,axis:usize|{
        let mut role=PayloadRole1130::default();
        for p in 0..length{
            let key=((mask>>p)&1) as i64;let group=((mask>>(p+2))&1) as i64;
            let value=[1e16,1.,-1e16][p%3];let word=ProductWord1142::F64.encode(&Value::F64Bits(f64::to_bits(value))).unwrap();
            let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.extend([1,key,group,word]);
            role.push(PayloadHandle1130{slot:p,generation:axis as u64+1},class);
        }role.finish(false);Arc::new(role)
    };
    let mut cases=0;
    for a in 0..16{for b in 0..16{for c in 0..16{for cyclic in [false,true]{
        let roles=[make(a%3,a,0),make(b%3,b,1),make(c%3,c,2)];
        let mut edges=vec![((0,0),(1,0)),((1,0),(2,0)),((0,1),(1,1)),((1,1),(2,1))];if cyclic{edges.push(((0,2),(2,2)));}
        for keys in [vec![],vec![(0,2)],vec![(0,2),(2,2)],vec![(1,1),(0,2)]]{for measure in [None,Some((1,3))]{
            let cut=ReductionCut1171{start:0,end:3,gate:(0,0),edges:edges.clone(),hidden:vec![false;3],keys:keys.clone(),raw:keys.clone(),result:measure.map_or(ReductionResult1174::Count,ReductionResult1174::Sum)};
            let mut groups=BTreeMap::<Vec<i64>,(Vec<usize>,i64,kernel_aggregate::ExactF64Sum)>::new();
            for (i,x) in roles[0].rows.iter().enumerate(){for (j,y) in roles[1].rows.iter().enumerate(){for (k,z) in roles[2].rows.iter().enumerate(){
                if x.class[1]!=y.class[1]||y.class[1]!=z.class[1]||cyclic&&x.class[2]!=z.class[2]{continue;}
                let rows=[x,y,z];let key=keys.iter().map(|&(r,c)|rows[r].class[c]).collect::<Vec<_>>();
                let entry=groups.entry(key).or_insert_with(||(vec![i,j,k],0,Default::default()));entry.1+=1;
                if let Some((r,c))=measure{let Value::F64Bits(bits)=ProductWord1142::F64.decode(rows[r].class[c]).unwrap()else{panic!()};entry.2.add(f64::from_bits(bits)).unwrap();}
            }}}
            let mut expected=groups.into_values().map(|(p,n,s)|(p,if measure.is_some(){ProductWord1142::F64.encode(&Value::F64Bits(s.finish().to_bits())).unwrap()}else{n})).collect::<Vec<_>>();expected.sort_unstable();
            let actual=reduce_graph1171(&cut,&roles).unwrap().into_iter().map(|(p,n)|(p.to_vec(),n)).collect::<Vec<_>>();assert_eq!(actual,expected,"{a}/{b}/{c}/{cyclic}/{keys:?}/{measure:?}");cases+=1;
            if measure.is_none(){let mut quotient=cut.clone();quotient.result=ReductionResult1174::Quotient;let witnesses=reduce_graph1171(&quotient,&roles).unwrap();assert_eq!(witnesses.into_iter().map(|(p,n)|{assert_eq!(n,0);p.to_vec()}).collect::<Vec<_>>(),expected.iter().map(|(p,_)|p.clone()).collect::<Vec<_>>());}
        }}
    }}}}
    println!("CONT1171_REDUCTION_ORACLE cases={cases} PASS");
}

#[cfg(test)]
#[test]
fn cont1171_reduction_exact_wide_and_nonfinite(){
    let make=|key:i64,value:f64,n:usize|{let mut role=PayloadRole1130::default();let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.extend([1,key,ProductWord1142::F64.encode(&Value::F64Bits(value.to_bits())).unwrap()]);let class=Arc::new(class);for p in 0..n{role.push_interned(0,PayloadHandle1130{slot:p,generation:1},Arc::clone(&class));}role.finish(false);Arc::new(role)};
    let roles=vec![make(1,0.5,4096);6];let mut edges=Vec::new();for i in 1..6{edges.extend([((0,0),(i,0)),((0,1),(i,1))]);}
    let mut cut=ReductionCut1171{start:0,end:6,gate:(0,0),edges,hidden:vec![false;6],keys:vec![],raw:vec![],result:ReductionResult1174::Count};
    assert!(matches!(reduce_graph1171(&cut,&roles),Err(kernel_query::RelQueryError::Aggregate(_))));
    cut.result=ReductionResult1174::Quotient;let witnesses=reduce_graph1171(&cut,&roles).unwrap();assert_eq!(witnesses.len(),1);assert_eq!(witnesses[0].0.as_slice(),&[0;6]);
    cut.result=ReductionResult1174::Sum((0,2));let value=reduce_graph1171(&cut,&roles).unwrap();assert_eq!(value.len(),1);assert_eq!(ProductWord1142::F64.decode(value[0].1),Some(Value::F64Bits((2f64.powi(71)).to_bits())));
    let roles=[make(1,f64::NAN,1),make(2,1.,1)];let cut=ReductionCut1171{start:0,end:2,gate:(0,0),edges:vec![((0,1),(1,1))],hidden:vec![false;2],keys:vec![],raw:vec![],result:ReductionResult1174::Sum((0,2))};assert!(reduce_graph1171(&cut,&roles).unwrap().is_empty());
    let roles=[Arc::clone(&roles[0]),make(1,1.,1)];assert!(matches!(reduce_graph1171(&cut,&roles),Err(kernel_query::RelQueryError::Aggregate(kernel_aggregate::AggregateError::NonFiniteInput))));
    println!("CONT1171_REDUCTION_WIDE mass=2^72 exact_sum=2^71 count_overflow=1 nonfinite_guard=1 PASS");
}

#[cfg(test)]
fn reduction_test_label1194(p:usize)->PayloadOrder1189{PayloadOrder1189{head:p as u64,tail:None}}
#[cfg(test)]
fn reduction_test_positions1194(w:&ReductionWeight1171)->Vec<usize>{w.first.iter().map(|p|p.as_ref().map_or(usize::MAX,|p|p.head as usize)).collect()}

#[cfg(test)]
#[test]
fn cont1172_fused_bucket_selective_oracle(){
    let labels=(0..64).map(reduction_test_label1194).collect::<Vec<_>>();
    let key=|words:&[i64]|{let mut k=Vec::new_in(cfmd_allocator::NativeAllocation);k.extend_from_slice(words);k};
    let limit=193;
    for n in [1usize,8,64]{
        for order in [[0,1,2],[1,2,0],[2,0,1]]{
            for measure in [false,true]{
                for empty in [false,true]{
                    let mut factors=[ReductionFactor1171::new(vec![0,1]),ReductionFactor1171::new(vec![0,2]),ReductionFactor1171::new(vec![0,1,2])];
                    for i in 0..n{
                        let f=if measure{Some(ProductWord1142::F64.encode(&Value::F64Bits(((i+1) as f64).to_bits())).unwrap())}else{None};
                        factors[0].insert(&key(&[0,i as i64]),ReductionWeight1171::local(3,0,&labels[i],2,f),limit).unwrap();
                        factors[1].insert(&key(&[0,i as i64]),ReductionWeight1171::local(3,1,&labels[i],3,None),limit).unwrap();
                        if !empty{factors[2].insert(&key(&[0,i as i64,i as i64]),ReductionWeight1171::local(3,2,&labels[i],5,None),limit).unwrap();}
                    }
                    let mut slots=factors.map(Some);let ordered=order.map(|i|slots[i].take().unwrap()).into_iter().collect();
                    let out=ReductionFactor1171::contract(ordered,Some(0),&[],limit).unwrap();
                    assert_eq!(out.scope,vec![1,2]);assert_eq!(out.rows.len(),if empty{0}else{n});
                    for (k,w) in out.rows{let i=k[0] as usize;assert_eq!(k.as_slice(),&[i as i64,i as i64]);assert_eq!(reduction_test_positions1194(&w),vec![i,i,i]);assert_eq!(w.result(false).unwrap(),30);if measure{assert_eq!(ProductWord1142::F64.decode(w.result(true).unwrap()),Some(Value::F64Bits((30.0*(i+1) as f64).to_bits())));}}
                }
            }
        }
    }
    let mut a=ReductionFactor1171::new(vec![0,1]);let mut b=ReductionFactor1171::new(vec![0,2]);
    for i in 0..64{a.insert(&key(&[0,i]),ReductionWeight1171::local(2,0,&labels[i as usize],1,None),limit).unwrap();b.insert(&key(&[0,i]),ReductionWeight1171::local(2,1,&labels[i as usize],1,None),limit).unwrap();}
    assert!(ReductionFactor1171::contract(vec![a,b],Some(0),&[],limit).is_err());
    println!("CONT1172_FUSED_ORACLE cases=36 pair_prefix=4096 constrained_rows=64 limit={limit} over_limit_rejected=1 PASS");
}

#[cfg(test)]
#[test]
fn cont1173_boundary_support_exact_oracle(){
    let labels=(0..64).map(reduction_test_label1194).collect::<Vec<_>>();
    let key = |words: &[i64]| {
        let mut k = Vec::new_in(cfmd_allocator::NativeAllocation);
        k.extend_from_slice(words); k
    };
    for n in [1usize, 8, 64] {
        for shift in [0, 1, 3] {
            for reverse in [false, true] {
                let mut a = ReductionFactor1171::new(vec![0,1]);
                let mut b = ReductionFactor1171::new(vec![0,2]);
                let mut outside = ReductionFactor1171::new(vec![1,2]);
                let limit = 3*n+1;
                for i in 0..n {
                    let j = (i+shift)%n;
                    let word = ProductWord1142::F64.encode(&Value::F64Bits(((i+1) as f64).to_bits())).unwrap();
                    a.insert(&key(&[0,i as i64]), ReductionWeight1171::local(3,0,&labels[i],2,Some(word)),limit).unwrap();
                    b.insert(&key(&[0,i as i64]), ReductionWeight1171::local(3,1,&labels[i],3,None),limit).unwrap();
                    outside.insert(&key(&[i as i64,j as i64]), ReductionWeight1171::local(3,2,&labels[i],5,None),limit).unwrap();
                }
                let bucket = if reverse {vec![b,a]} else {vec![a,b]};
                let boundary = vec![outside];
                let reduced = ReductionFactor1171::contract(bucket,Some(0),&boundary,limit).unwrap();
                assert_eq!(reduced.rows.len(),n);
                for (k,w) in &reduced.rows {
                    let i=k[0] as usize;
                    assert_eq!(k[1],((i+shift)%n) as i64);
                    assert_eq!(w.result(false).unwrap(),6);
                    assert_eq!(w.first[2],None);
                }
                let mut factors=boundary; factors.push(reduced);
                let out=ReductionFactor1171::contract(factors,None,&[],limit).unwrap();
                for (k,w) in out.rows {
                    let i=k[0] as usize;
                    assert_eq!(w.result(false).unwrap(),30);
                    assert_eq!(ProductWord1142::F64.decode(w.result(true).unwrap()),Some(Value::F64Bits((30.*(i+1) as f64).to_bits())));
                    assert_eq!(reduction_test_positions1194(&w),vec![i,(i+shift)%n,i]);
                }
            }
        }
    }
    let mut a=ReductionFactor1171::new(vec![0]);
    let mut b=ReductionFactor1171::new(vec![0,1]);
    let mut c=ReductionFactor1171::new(vec![1]);
    for i in 0..4 {
        a.insert(&key(&[i]),ReductionWeight1171::local(3,0,&labels[i as usize],1,None),10).unwrap();
        b.insert(&key(&[i,i]),ReductionWeight1171::local(3,1,&labels[i as usize],2,None),10).unwrap();
    }
    c.insert(&key(&[2]),ReductionWeight1171::local(3,2,&labels[0],3,None),10).unwrap();
    let mut factors=vec![a,b,c];
    assert!(ReductionFactor1171::prune_support(&mut factors,0..3));
    assert!(factors.iter().all(|f| f.rows.len()==1));
    assert_eq!(factors[0].rows.keys().next().unwrap().as_slice(),&[2]);
    let total=ReductionFactor1171::contract(factors,None,&[],10).unwrap();
    assert_eq!(total.rows.values().next().unwrap().result(false).unwrap(),6);
    println!("CONT1173_BOUNDARY_ORACLE cases=18 + propagation PASS");
}

#[cfg(test)]
#[test]
fn cont1174_quotient_budget_and_empty() {
    let make=|axis:usize,n:usize|{
        let mut role=PayloadRole1130::default();
        for p in 0..n {
            let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);
            class.extend([1,7,p as i64]);
            role.push(PayloadHandle1130{slot:p,generation:axis as u64+1},class);
        }
        role.finish(false);Arc::new(role)
    };
    let roles=[make(0,64),make(1,64)];
    let mut cut=ReductionCut1171{start:0,end:2,gate:(0,0),edges:vec![((0,0),(1,0)),((0,1),(1,1))],hidden:vec![false;2],keys:vec![(0,2),(1,2)],raw:vec![(0,2),(1,2)],result:ReductionResult1174::Quotient};
    assert!(matches!(reduce_graph1171(&cut,&roles),Err(kernel_query::RelQueryError::InconsistentIncrementalDelta)));
    cut.keys.pop();cut.raw.pop();
    let reduced=reduce_graph1171(&cut,&roles).unwrap();assert_eq!(reduced.len(),64);
    for (i,(first,_)) in reduced.iter().enumerate(){assert_eq!(first.as_slice(),&[i,0]);}
    let empty=[Arc::clone(&roles[0]),make(1,0)];
    assert!(reduce_graph1171(&cut,&empty).unwrap().is_empty());
    println!("CONT1174_QUOTIENT_BUDGET output=4096 limit=129 rejected=1 accepted=64 empty=1 PASS");
}

#[cfg(test)]
#[test]
fn cont1194_partitioned_reduction_n4096(){
    let n=4096usize;let atoms=ProductAtoms1142::default();
    let class=|key:i64,raw:i64,value:f64|{let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.extend([1,key,raw,ProductWord1142::F64.encode(&Value::F64Bits(value.to_bits())).unwrap()]);Arc::new(class)};
    let mut roles=Vec::new();for axis in 0..3{let mut builder=PayloadRoleBuilder1190::default();for i in 0..n{builder.push_shared(0,PayloadHandle1130{slot:i,generation:1},class(i as i64,i as i64,1.));}
        if axis==0{builder.push_shared(0,PayloadHandle1130{slot:n,generation:1},class(0,99,-1.));builder.push_shared(0,PayloadHandle1130{slot:n+1,generation:1},class(0,0,1.));}
        roles.push(Arc::new(builder.finish(false)));}
    let mut edges=Vec::new();for i in 1..3{edges.extend([((0,0),(i,0)),((0,1),(i,1))]);}
    let mut checks=0;let mut shared=(0,0);let mut allocation=0;
    for result in [ReductionResult1174::Count,ReductionResult1174::Sum((0,3)),ReductionResult1174::Quotient]{
        let cut=Arc::new(ReductionCut1171{start:0,end:3,gate:(0,0),edges:edges.clone(),hidden:vec![false;3],keys:vec![(0,1)],raw:vec![(0,2)],result});
        let spec=StructuralRole1134{kind:StructuralRoleKind1134::Reduction1171{cut:Arc::clone(&cut)},width:3+usize::from(result!=ReductionResult1174::Quotient),optional:true,predicates:vec![],atom_predicates:vec![],order_predicates:vec![]};
        let plan=ReductionPartition1194::compile(&cut).unwrap().unwrap();let mut prior=roles.clone();let mut old=Arc::new(structural_reduction1171(&spec,&prior,&atoms).unwrap());let pinned=Arc::clone(&old);
        assert_eq!(*old,reduction_contract_role1194(&spec,&cut,&prior,&atoms).unwrap());
        let mut next=prior.clone();let a=Arc::make_mut(&mut next[0]);let first=a.remove_at1189(0).unwrap();a.push_shared(first.branch,first.handle,first.class);
        // A class's count and row values are unchanged, but its earliest
        // occurrence moves after the other representative of the group.
        take_reduction_work1194();let census=cfmd_allocator::KernelAllocationCensus::snapshot();
        let patched=ReductionSupport1194::patch(&spec,&cut,&plan,&next,&prior,&old,&atoms).unwrap();let after=cfmd_allocator::KernelAllocationCensus::snapshot();
        let work=take_reduction_work1194();assert_eq!(work.full_builds,0);assert_eq!(work.changed_classes,1);assert_eq!(work.affected_fibers,1);assert_eq!(work.witness_changes,1);assert_eq!(work.output_changes,1);assert_eq!(patched.rows[n-1].class[2],99);
        assert_eq!(*patched,reduction_contract_role1194(&spec,&cut,&next,&atoms).unwrap());
        let old_state=old.reduction1194.as_ref().unwrap().product().unwrap();let new_state=patched.reduction1194.as_ref().unwrap().product().unwrap();
        shared=(old_state.fibers.shared_structural_node_count_with(&new_state.fibers),old_state.fibers.structural_node_count());assert!(shared.0*10>shared.1*9);allocation=after.persistent.requested_bytes-census.persistent.requested_bytes;
        old=patched;prior=next;checks+=1;
        // Multi-role simultaneous change, class appearance/disappearance and
        // exact signed sum of cancellation; one unmatched nonfinite class.
        let mut next=prior.clone();for axis in 0..3{let role=Arc::make_mut(&mut next[axis]);let row=role.remove_at1189(5).unwrap();role.push_shared(row.branch,row.handle,class(n as i64,123,if axis==0{1e16}else{2.}));}
        let a=Arc::make_mut(&mut next[0]);a.push_shared(0,PayloadHandle1130{slot:n+2,generation:1},class(n as i64,124,-1e16));a.push_shared(0,PayloadHandle1130{slot:n+3,generation:1},class(n as i64,125,1.));a.push_shared(0,PayloadHandle1130{slot:n+4,generation:1},class(n as i64+1,126,f64::NAN));
        take_reduction_work1194();let patched=ReductionSupport1194::patch(&spec,&cut,&plan,&next,&prior,&old,&atoms).unwrap();let work=take_reduction_work1194();assert_eq!(work.full_builds,0);assert!(work.affected_fibers<=4,"{work:?}");assert_eq!(*patched,reduction_contract_role1194(&spec,&cut,&next,&atoms).unwrap());checks+=1;
        if matches!(result,ReductionResult1174::Sum(_)){
            let mut matched=next.clone();for axis in [1,2]{let r=Arc::make_mut(&mut matched[axis]);r.push_shared(0,PayloadHandle1130{slot:n+5,generation:1},class(n as i64+1,126,1.));}
            assert!(matches!(ReductionSupport1194::patch(&spec,&cut,&plan,&matched,&next,&patched,&atoms),Err(kernel_query::RelQueryError::Aggregate(kernel_aggregate::AggregateError::NonFiniteInput))));
            // Remove the nonfinite occurrence before completing the match.
            let a=Arc::make_mut(&mut matched[0]);a.remove_at1189(a.rows.len()-1).unwrap();a.push_shared(0,PayloadHandle1130{slot:n+4,generation:1},class(n as i64+1,126,0.5));
            let clean=ReductionSupport1194::patch(&spec,&cut,&plan,&matched,&next,&patched,&atoms).unwrap();assert_eq!(*clean,reduction_contract_role1194(&spec,&cut,&matched,&atoms).unwrap());checks+=2;
        }
        assert_eq!(*pinned,reduction_contract_role1194(&spec,&cut,&roles,&atoms).unwrap());
    }
    // The global empty aggregate is a singleton, not absent group support.
    let cut=Arc::new(ReductionCut1171{start:0,end:1,gate:(0,0),edges:vec![],hidden:vec![false],keys:vec![],raw:vec![],result:ReductionResult1174::Count});
    let spec=StructuralRole1134{kind:StructuralRoleKind1134::Reduction1171{cut:Arc::clone(&cut)},width:3,optional:false,predicates:vec![],atom_predicates:vec![],order_predicates:vec![]};
    let plan=ReductionPartition1194::compile(&cut).unwrap().unwrap();let empty=[Arc::new(PayloadRole1130::default())];let old=Arc::new(structural_reduction1171(&spec,&empty,&atoms).unwrap());assert_eq!(old.rows[0].class.as_slice(),&[1,0,0]);
    let mut one=PayloadRole1130::default();one.push_shared(0,PayloadHandle1130{slot:0,generation:1},class(1,2,3.));let one=[Arc::new(one)];let patched=ReductionSupport1194::patch(&spec,&cut,&plan,&one,&empty,&old,&atoms).unwrap();assert_eq!(patched.rows[0].class.as_slice(),&[1,0,1]);let zero=ReductionSupport1194::patch(&spec,&cut,&plan,&empty,&one,&patched,&atoms).unwrap();assert_eq!(*zero,*old);checks+=2;
    println!("CONT1194_REDUCTION_N4096 n={n} checks={checks} shared={}/{} persistent_requested={allocation} PASS",shared.0,shared.1);
}

#[cfg(test)]
#[test]
fn cont1195_conditioned_reduction_n4096(){
    let n=4096usize;let atoms=ProductAtoms1142::default();
    let class=|group:i64,sep:i64,raw:i64,value:f64|{let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.extend([1,group,sep,raw,ProductWord1142::F64.encode(&Value::F64Bits(value.to_bits())).unwrap()]);Arc::new(class)};
    let mut roles=Vec::new();for axis in 0..3{let mut builder=PayloadRoleBuilder1190::default();for j in 0..n{
        let i=if axis==1{n-1-j}else{j};let value=if axis==0{[1e16,1.,-1e16,2.][i%4]}else{1.};builder.push_shared(0,PayloadHandle1130{slot:i,generation:1},class((i%16) as i64,i as i64,(axis*n+i) as i64,value));}
        if axis==0{builder.push_shared(0,PayloadHandle1130{slot:n,generation:1},class(0,0,90001,-1e16));}
        roles.push(Arc::new(builder.finish(false)));}
    let mut edges=Vec::new();for i in 1..3{edges.extend([((0,0),(i,0)),((0,1),(i,1)),((0,2),(i,2))]);}
    let mut checks=0;let mut shared=(0,0);let mut allocation=0;
    for result in [ReductionResult1174::Count,ReductionResult1174::Sum((0,4)),ReductionResult1174::Quotient]{
        let cut=Arc::new(ReductionCut1171{start:0,end:3,gate:(0,0),edges:edges.clone(),hidden:vec![false;3],keys:vec![(0,1)],raw:vec![(0,3),(1,3)],result});
        let spec=StructuralRole1134{kind:StructuralRoleKind1134::Reduction1171{cut:Arc::clone(&cut)},width:4+usize::from(result!=ReductionResult1174::Quotient),optional:true,predicates:vec![],atom_predicates:vec![],order_predicates:vec![]};
        let plan=ReductionPartition1194::compile(&cut).unwrap().unwrap();assert_eq!((plan.retained_width,plan.separator_width),(1,1));
        let mut prior=roles.clone();let mut old=Arc::new(structural_reduction1171(&spec,&prior,&atoms).unwrap());let pinned=Arc::clone(&old);
        assert_eq!(*old,reduction_contract_role1194(&spec,&cut,&prior,&atoms).unwrap());assert_eq!(old.rows.len(),17);
        // Move the first role-zero witness to the end of its group. The
        // chosen role-one representative must be the one in the same fiber.
        let mut next=prior.clone();let a=Arc::make_mut(&mut next[0]);let first=a.remove_at1189(0).unwrap();a.push_shared(first.branch,first.handle,first.class);
        take_reduction_work1194();let census=cfmd_allocator::KernelAllocationCensus::snapshot();let patched=ReductionSupport1194::patch(&spec,&cut,&plan,&next,&prior,&old,&atoms).unwrap();let after=cfmd_allocator::KernelAllocationCensus::snapshot();
        let work=take_reduction_work1194();assert_eq!(work.full_builds,0);assert_eq!(work.changed_classes,1);assert_eq!(work.affected_fibers,1);assert_eq!(work.affected_groups1195,1);assert_eq!(work.output_changes,1);
        assert_eq!(*patched,reduction_contract_role1194(&spec,&cut,&next,&atoms).unwrap());let chosen=patched.rows.iter().find(|r|r.class[0]==1&&r.class[2]==16).unwrap();assert_eq!(chosen.class[3],(n+16) as i64);
        let before_state=old.reduction1194.as_ref().unwrap().product().unwrap();let after_state=patched.reduction1194.as_ref().unwrap().product().unwrap();shared=(before_state.fibers.shared_structural_node_count_with(&after_state.fibers),before_state.fibers.structural_node_count());assert!(shared.0*10>shared.1*9);allocation=after.persistent.requested_bytes-census.persistent.requested_bytes;
        old=patched;prior=next;checks+=1;
        // Simultaneous changes across two fibers and all three axes,
        // including new retained group, matched and unmatched separator.
        let mut next=prior.clone();for axis in 0..3{let role=Arc::make_mut(&mut next[axis]);let row=role.remove_at1189(5).unwrap();role.push_shared(row.branch,row.handle,class(99,n as i64,123+axis as i64,2.));}
        let a=Arc::make_mut(&mut next[0]);a.push_shared(0,PayloadHandle1130{slot:n+2,generation:1},class(99,n as i64,124,-1e16));a.push_shared(0,PayloadHandle1130{slot:n+3,generation:1},class(99,n as i64,125,1e16));a.push_shared(0,PayloadHandle1130{slot:n+4,generation:1},class(99,n as i64+1,126,f64::NAN));
        take_reduction_work1194();let patched=ReductionSupport1194::patch(&spec,&cut,&plan,&next,&prior,&old,&atoms).unwrap();let work=take_reduction_work1194();assert_eq!(work.full_builds,0);assert!(work.affected_fibers<=6&&work.affected_groups1195<=4,"{work:?}");assert_eq!(*patched,reduction_contract_role1194(&spec,&cut,&next,&atoms).unwrap());checks+=1;
        if matches!(result,ReductionResult1174::Sum(_)){
            let mut matched=next.clone();for axis in [1,2]{let r=Arc::make_mut(&mut matched[axis]);r.push_shared(0,PayloadHandle1130{slot:n+5,generation:1},class(99,n as i64+1,126,1.));}
            assert!(matches!(ReductionSupport1194::patch(&spec,&cut,&plan,&matched,&next,&patched,&atoms),Err(kernel_query::RelQueryError::Aggregate(kernel_aggregate::AggregateError::NonFiniteInput))));
            let a=Arc::make_mut(&mut matched[0]);a.remove_at1189(a.rows.len()-1).unwrap();a.push_shared(0,PayloadHandle1130{slot:n+4,generation:1},class(99,n as i64+1,126,0.5));
            let clean=ReductionSupport1194::patch(&spec,&cut,&plan,&matched,&next,&patched,&atoms).unwrap();assert_eq!(*clean,reduction_contract_role1194(&spec,&cut,&matched,&atoms).unwrap());checks+=2;
        }
        assert_eq!(*pinned,reduction_contract_role1194(&spec,&cut,&roles,&atoms).unwrap());
    }
    // Global aggregate with 4096 independent eliminated fibers must sum the
    // exact annotations, and retain the canonical singleton on empty input.
    for result in [ReductionResult1174::Count,ReductionResult1174::Sum((0,4)),ReductionResult1174::Quotient]{
        let cut=Arc::new(ReductionCut1171{start:0,end:3,gate:(0,0),edges:edges.clone(),hidden:vec![false;3],keys:vec![],raw:vec![],result});
        let spec=StructuralRole1134{kind:StructuralRoleKind1134::Reduction1171{cut:Arc::clone(&cut)},width:2+usize::from(result!=ReductionResult1174::Quotient),optional:false,predicates:vec![],atom_predicates:vec![],order_predicates:vec![]};
        let plan=ReductionPartition1194::compile(&cut).unwrap().unwrap();assert_eq!((plan.retained_width,plan.separator_width),(0,2));
        let old=Arc::new(structural_reduction1171(&spec,&roles,&atoms).unwrap());assert_eq!(*old,reduction_contract_role1194(&spec,&cut,&roles,&atoms).unwrap());
        let mut next=roles.clone();next[1]=Arc::new(PayloadRole1130::default());let empty=ReductionSupport1194::patch(&spec,&cut,&plan,&next,&roles,&old,&atoms).unwrap();assert_eq!(*empty,reduction_contract_role1194(&spec,&cut,&next,&atoms).unwrap());
        let restored=ReductionSupport1194::patch(&spec,&cut,&plan,&roles,&next,&empty,&atoms).unwrap();assert_eq!(*restored,*old);checks+=2;
    }
    println!("CONT1195_CONDITIONED_N4096 n={n} checks={checks} shared={}/{} persistent_requested={allocation} PASS",shared.0,shared.1);
}
#[cfg(test)]
#[test]
fn cont1195_partial_separator_n4096(){
    let n=4096usize;let atoms=ProductAtoms1142::default();
    let class=|sep:i64,group:i64,residual:i64,local:i64,raw:i64,value:f64|{let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.extend([1,sep,group,residual,local,raw,ProductWord1142::F64.encode(&Value::F64Bits(value.to_bits())).unwrap()]);Arc::new(class)};
    let mut roles=Vec::new();for axis in 0..3{let mut builder=PayloadRoleBuilder1190::default();for j in 0..n{
        let i=if axis==1{n-1-j}else{j};let sep=i/4;let g=i%4;let value=if axis==0{[1e16,1.,-1e16,2.][sep%4]}else{1.};builder.push_shared(0,PayloadHandle1130{slot:i,generation:1},class(sep as i64,g as i64,g as i64,(sep%4) as i64,(axis*n+i) as i64,value));}
        if axis==0{builder.push_shared(0,PayloadHandle1130{slot:n,generation:1},class(0,0,0,0,90001,-1e16));}
        roles.push(Arc::new(builder.finish(false)));}
    let edges=vec![((0,0),(1,0)),((0,0),(2,0)),((0,1),(1,1)),((0,1),(2,1)),((0,2),(1,2)),((0,3),(2,3))];
    let mut checks=0;let mut shared=(0,0);let mut allocation=0;let mut local=0;
    for result in [ReductionResult1174::Count,ReductionResult1174::Sum((0,6)),ReductionResult1174::Quotient]{
        let cut=Arc::new(ReductionCut1171{start:0,end:3,gate:(0,0),edges:edges.clone(),hidden:vec![false;3],keys:vec![(0,2),(0,4)],raw:vec![(0,5),(2,5)],result});
        let spec=StructuralRole1134{kind:StructuralRoleKind1134::Reduction1171{cut:Arc::clone(&cut)},width:4+usize::from(result!=ReductionResult1174::Quotient),optional:true,predicates:vec![],atom_predicates:vec![],order_predicates:vec![]};
        assert!(ReductionPartition1194::compile(&cut).unwrap().is_none());let plan=ReductionPartition1194::separator1195(&cut).unwrap().unwrap();assert_eq!((plan.retained_width,plan.separator_width),(0,1));
        let mut prior=roles.clone();let mut old=Arc::new(structural_reduction1171(&spec,&prior,&atoms).unwrap());let pinned=Arc::clone(&old);
        assert_eq!(*old,reduction_contract_role1194(&spec,&cut,&prior,&atoms).unwrap());assert_eq!(old.rows.len(),17);
        let mut next=prior.clone();let a=Arc::make_mut(&mut next[0]);let first=a.remove_at1189(0).unwrap();a.push_shared(first.branch,first.handle,first.class);
        take_reduction_work1194();let census=cfmd_allocator::KernelAllocationCensus::snapshot();let patched=ReductionSeparatorSupport1195::patch(&spec,&cut,&plan,&next,&prior,&old,&atoms).unwrap();let after=cfmd_allocator::KernelAllocationCensus::snapshot();
        let work=take_reduction_work1194();assert_eq!(work.full_builds,0);assert_eq!(work.changed_classes,1);assert_eq!(work.affected_fibers,1);assert_eq!(work.partial_patches1195,1);assert_eq!(work.local_classes1195,26);assert_eq!(work.affected_groups1195,4);assert_eq!(work.output_changes,1);
        assert_eq!(*patched,reduction_contract_role1194(&spec,&cut,&next,&atoms).unwrap());let chosen=patched.rows.iter().find(|r|r.class[0]==1&&r.class[2]==16).unwrap();assert_eq!(chosen.class[3],(2*n+16) as i64);
        let before_state=old.reduction1194.as_ref().unwrap().separator().unwrap();let after_state=patched.reduction1194.as_ref().unwrap().separator().unwrap();shared=(before_state.fibers.shared_structural_node_count_with(&after_state.fibers),before_state.fibers.structural_node_count());assert!(shared.0*10>shared.1*9);allocation=after.persistent.requested_bytes-census.persistent.requested_bytes;local=work.local_classes1195;
        old=patched;prior=next;checks+=1;
        let mut next=prior.clone();for axis in 0..3{let role=Arc::make_mut(&mut next[axis]);let row=role.remove_at1189(5).unwrap();role.push_shared(row.branch,row.handle,class(n as i64,0,0,99,123+axis as i64,2.));}
        let a=Arc::make_mut(&mut next[0]);a.push_shared(0,PayloadHandle1130{slot:n+2,generation:1},class(n as i64,0,0,99,124,-1e16));a.push_shared(0,PayloadHandle1130{slot:n+3,generation:1},class(n as i64,0,0,99,125,1e16));a.push_shared(0,PayloadHandle1130{slot:n+4,generation:1},class(n as i64+1,0,0,99,126,f64::NAN));
        take_reduction_work1194();let patched=ReductionSeparatorSupport1195::patch(&spec,&cut,&plan,&next,&prior,&old,&atoms).unwrap();let work=take_reduction_work1194();assert_eq!(work.full_builds,0);assert!(work.affected_fibers<=6&&work.local_classes1195<100,"{work:?}");assert_eq!(*patched,reduction_contract_role1194(&spec,&cut,&next,&atoms).unwrap());checks+=1;
        if matches!(result,ReductionResult1174::Sum(_)){
            let mut matched=next.clone();for axis in [1,2]{let r=Arc::make_mut(&mut matched[axis]);r.push_shared(0,PayloadHandle1130{slot:n+5,generation:1},class(n as i64+1,0,0,99,126,1.));}
            assert!(matches!(ReductionSeparatorSupport1195::patch(&spec,&cut,&plan,&matched,&next,&patched,&atoms),Err(kernel_query::RelQueryError::Aggregate(kernel_aggregate::AggregateError::NonFiniteInput))));
            let a=Arc::make_mut(&mut matched[0]);a.remove_at1189(a.rows.len()-1).unwrap();a.push_shared(0,PayloadHandle1130{slot:n+4,generation:1},class(n as i64+1,0,0,99,126,0.5));
            let clean=ReductionSeparatorSupport1195::patch(&spec,&cut,&plan,&matched,&next,&patched,&atoms).unwrap();assert_eq!(*clean,reduction_contract_role1194(&spec,&cut,&matched,&atoms).unwrap());checks+=2;
        }
        assert_eq!(*pinned,reduction_contract_role1194(&spec,&cut,&roles,&atoms).unwrap());
    }
    let cut=ReductionCut1171{start:0,end:3,gate:(0,0),edges,hidden:vec![false;3],keys:vec![(0,4),(2,4)],raw:vec![],result:ReductionResult1174::Quotient};
    assert!(ReductionPartition1194::separator1195(&cut).unwrap().is_none(),"no anchor must not admit dense witness retention");
    println!("CONT1195_PARTIAL_SEPARATOR_N4096 n={n} checks={checks} shared={}/{} local_classes={local} persistent_requested={allocation} anchor_guard=1 PASS",shared.0,shared.1);
}
#[cfg(test)]
#[test]
fn cont1195_separator_transition_matrix(){
    let atoms=ProductAtoms1142::default();let mut seed=0xa11c_1195_7777_0001u64;
    fn rng(seed:&mut u64,n:u64)->i64{*seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);((*seed>>32)%n) as i64}
    let mut make=||{let mut roles=Vec::new();for axis in 0..3{let n=rng(&mut seed,8) as usize;let mut builder=PayloadRoleBuilder1190::default();for p in 0..n{
        let branch=if rng(&mut seed,5)==0{usize::from(axis!=2)}else{usize::from(axis==2)};
        let value=[1e16,-1e16,1.,2.,-0.,f64::MIN_POSITIVE][rng(&mut seed,6) as usize];
        let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.extend([i64::from(branch==0),rng(&mut seed,3),rng(&mut seed,3),rng(&mut seed,2),rng(&mut seed,2),rng(&mut seed,5),ProductWord1142::F64.encode(&Value::F64Bits(value.to_bits())).unwrap()]);
        builder.push_shared(0,PayloadHandle1130{slot:p,generation:1},Arc::new(class));
    }roles.push(Arc::new(builder.finish(false)));}roles};
    fn finite(cut:&ReductionCut1171,spec:&StructuralRole1134,roles:&[Arc<PayloadRole1130>],local:bool)->PayloadRole1130{
        let mut groups=BTreeMap::<Vec<i64>,([usize;3],i64,kernel_aggregate::ExactF64Sum)>::new();
        for (i,a) in roles[0].rows.iter().enumerate(){for (j,b) in roles[1].rows.iter().enumerate(){for (k,c) in roles[2].rows.iter().enumerate(){
            if a.class[0]!=1||c.class[0]!=0||a.class[1]!=b.class[1]||a.class[1]!=c.class[1]||a.class[2]!=b.class[2]||a.class[3]!=c.class[3]||local&&b.class[3]!=b.class[4]{continue;}
            let rows=[a,b,c];let key=cut.keys.iter().map(|&(r,col)|rows[r].class[col]).collect::<Vec<_>>();
            let entry=groups.entry(key).or_insert_with(||([i,j,k],0,Default::default()));entry.1+=1;
            if let ReductionResult1174::Sum((r,col))=cut.result{let Some(Value::F64Bits(bits))=ProductWord1142::F64.decode(rows[r].class[col])else{panic!("F64")};entry.2.add(f64::from_bits(bits)).unwrap();}
        }}}
        let mut outputs=groups.into_values().collect::<Vec<_>>();outputs.sort_unstable_by_key(|r|r.0);
        let mut builder=PayloadRoleBuilder1190::default();if outputs.is_empty()&&cut.keys.is_empty()&&cut.result!=ReductionResult1174::Quotient{
            let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.extend([1,0,0]);builder.push(None,class);
        }
        for (positions,count,sum) in outputs{
            let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.extend([1,0]);for &(r,c) in &cut.raw{class.push(roles[r].rows[positions[r]].class[c]);}
            match cut.result{ReductionResult1174::Quotient=>{},ReductionResult1174::Count=>class.push(count),ReductionResult1174::Sum(_)=>class.push(ProductWord1142::F64.encode(&Value::F64Bits(sum.finish().to_bits())).unwrap())}
            builder.push(None,class);
        }
        if spec.optional{let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.resize(spec.width,0);builder.push(None,class);}
        builder.finish(false)
    }
    let mut checks=0;let mut changed=0;let mut empty=0;let mut populated=0;
    for trial in 0..192{
        let roles=make();let next=make();let local=trial%2==0;let global=trial%3==0;
        let mut edges=vec![((0,1),(1,1)),((0,1),(2,1)),((0,2),(1,2)),((0,3),(2,3))];if local{edges.push(((1,3),(1,4)));}
        for result in [ReductionResult1174::Count,ReductionResult1174::Sum((1,6)),ReductionResult1174::Quotient]{
            let cut=Arc::new(ReductionCut1171{start:0,end:3,gate:(0,0),edges:edges.clone(),hidden:vec![false,false,true],keys:if global{vec![]}else{vec![(0,2),(0,4)]},raw:if global{vec![]}else{vec![(0,5),(1,5)]},result});
            let spec=StructuralRole1134{kind:StructuralRoleKind1134::Reduction1171{cut:Arc::clone(&cut)},width:2+cut.raw.len()+usize::from(result!=ReductionResult1174::Quotient),optional:trial%2==1,predicates:vec![],atom_predicates:vec![],order_predicates:vec![]};
            assert!(ReductionPartition1194::compile(&cut).unwrap().is_none());let plan=ReductionPartition1194::separator1195(&cut).unwrap().unwrap();
            let expected=finite(&cut,&spec,&roles,local);let old=Arc::new(structural_reduction1171(&spec,&roles,&atoms).unwrap());assert_eq!(*old,expected,"initial {trial}/{result:?}");
            let expected_next=finite(&cut,&spec,&next,local);take_reduction_work1194();let patched=ReductionSeparatorSupport1195::patch(&spec,&cut,&plan,&next,&roles,&old,&atoms).unwrap();let work=take_reduction_work1194();assert_eq!(work.full_builds,0);
            assert_eq!(*patched,expected_next,"patched {trial}/{result:?}");assert_eq!(*old,expected,"pinned {trial}/{result:?}");
            let restored=ReductionSeparatorSupport1195::patch(&spec,&cut,&plan,&roles,&next,&patched,&atoms).unwrap();assert_eq!(*restored,expected,"restored {trial}/{result:?}");
            if expected_next.rows.len()>usize::from(spec.optional)+usize::from(global&&result!=ReductionResult1174::Quotient){populated+=1;}else{empty+=1;}
            if work.changed_classes>0{changed+=1;}checks+=3;
        }
    }
    assert!(populated>0&&empty>0&&changed>0);println!("CONT1195_SEPARATOR_TRANSITION checks={checks} changed={changed} populated={populated} empty={empty} PASS");
}

#[cfg(test)]
#[test]
fn cont1196_junction_transition_matrix(){
    let atoms=ProductAtoms1142::default();let mut seed=0xa11c_1195_7777_0001u64;
    fn rng(seed:&mut u64,n:u64)->i64{*seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);((*seed>>32)%n) as i64}
    let mut make=||{let mut roles=Vec::new();for axis in 0..3{let n=rng(&mut seed,8) as usize;let mut builder=PayloadRoleBuilder1190::default();for p in 0..n{
        let branch=if rng(&mut seed,5)==0{usize::from(axis!=2)}else{usize::from(axis==2)};
        let value=[1e16,-1e16,1.,2.,-0.,f64::MIN_POSITIVE][rng(&mut seed,6) as usize];
        let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.extend([i64::from(branch==0),rng(&mut seed,3),rng(&mut seed,3),rng(&mut seed,2),rng(&mut seed,2),rng(&mut seed,5),ProductWord1142::F64.encode(&Value::F64Bits(value.to_bits())).unwrap()]);
        builder.push_shared(0,PayloadHandle1130{slot:p,generation:1},Arc::new(class));
    }roles.push(Arc::new(builder.finish(false)));}roles};
    fn finite(cut:&ReductionCut1171,spec:&StructuralRole1134,roles:&[Arc<PayloadRole1130>],local:bool)->PayloadRole1130{
        let mut groups=BTreeMap::<Vec<i64>,([usize;3],i64,kernel_aggregate::ExactF64Sum)>::new();
        for (i,a) in roles[0].rows.iter().enumerate(){for (j,b) in roles[1].rows.iter().enumerate(){for (k,c) in roles[2].rows.iter().enumerate(){
            if a.class[0]!=1||c.class[0]!=0||a.class[1]!=b.class[1]||b.class[2]!=c.class[2]||local&&b.class[3]!=b.class[4]{continue;}
            let rows=[a,b,c];let key=cut.keys.iter().map(|&(r,col)|rows[r].class[col]).collect::<Vec<_>>();
            let entry=groups.entry(key).or_insert_with(||([i,j,k],0,Default::default()));entry.1+=1;
            if let ReductionResult1174::Sum((r,col))=cut.result{let Some(Value::F64Bits(bits))=ProductWord1142::F64.decode(rows[r].class[col])else{panic!("F64")};entry.2.add(f64::from_bits(bits)).unwrap();}
        }}}
        let mut outputs=groups.into_values().collect::<Vec<_>>();outputs.sort_unstable_by_key(|r|r.0);
        let mut builder=PayloadRoleBuilder1190::default();if outputs.is_empty()&&cut.keys.is_empty()&&cut.result!=ReductionResult1174::Quotient{
            let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.extend([1,0,0]);builder.push(None,class);
        }
        for (positions,count,sum) in outputs{
            let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.extend([1,0]);for &(r,c) in &cut.raw{class.push(roles[r].rows[positions[r]].class[c]);}
            match cut.result{ReductionResult1174::Quotient=>{},ReductionResult1174::Count=>class.push(count),ReductionResult1174::Sum(_)=>class.push(ProductWord1142::F64.encode(&Value::F64Bits(sum.finish().to_bits())).unwrap())}
            builder.push(None,class);
        }
        if spec.optional{let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.resize(spec.width,0);builder.push(None,class);}
        builder.finish(false)
    }
    let mut checks=0;let mut changed=0;let mut empty=0;let mut populated=0;
    for trial in 0..192{
        let roles=make();let next=make();let local=trial%2==0;let global=trial%3==0;
        let mut edges=vec![((0,1),(1,1)),((1,2),(2,2))];if local{edges.push(((1,3),(1,4)));}
        for result in [ReductionResult1174::Count,ReductionResult1174::Sum((1,6)),ReductionResult1174::Quotient]{
            let cut=Arc::new(ReductionCut1171{start:0,end:3,gate:(0,0),edges:edges.clone(),hidden:vec![false,false,true],keys:if global{vec![]}else{vec![(1,1),(1,4)]},raw:if global{vec![]}else{vec![(0,5),(1,5)]},result});
            let spec=StructuralRole1134{kind:StructuralRoleKind1134::Reduction1171{cut:Arc::clone(&cut)},width:2+cut.raw.len()+usize::from(result!=ReductionResult1174::Quotient),optional:trial%2==1,predicates:vec![],atom_predicates:vec![],order_predicates:vec![]};
            assert!(ReductionPartition1194::compile(&cut).unwrap().is_none());assert!(ReductionPartition1194::separator1195(&cut).unwrap().is_none());let _plan=ReductionJunctionPlan1196::compile(&cut).unwrap().unwrap();
            let expected=finite(&cut,&spec,&roles,local);let old=Arc::new(structural_reduction1171(&spec,&roles,&atoms).unwrap());assert_eq!(*old,expected,"initial {trial}/{result:?}");
            let expected_next=finite(&cut,&spec,&next,local);take_reduction_work1194();let patched=ReductionJunctionSupport1196::patch(&spec,&cut,&next,&roles,&old,&atoms).unwrap();let work=take_reduction_work1194();assert_eq!(work.full_builds,0);
            assert_eq!(*patched,expected_next,"patched {trial}/{result:?}");assert_eq!(*old,expected,"pinned {trial}/{result:?}");
            let restored=ReductionJunctionSupport1196::patch(&spec,&cut,&roles,&next,&patched,&atoms).unwrap();assert_eq!(*restored,expected,"restored {trial}/{result:?}");
            if expected_next.rows.len()>usize::from(spec.optional)+usize::from(global&&result!=ReductionResult1174::Quotient){populated+=1;}else{empty+=1;}
            if work.changed_classes>0{changed+=1;}checks+=3;
        }
    }
    assert!(populated>0&&empty>0&&changed>0);println!("CONT1196_JUNCTION_TRANSITION checks={checks} changed={changed} populated={populated} empty={empty} PASS");
}

#[cfg(test)]
#[test]
fn cont1212_bounded_separator_oracle(){
    use kernel_exact::ExactNatural;
    use kernel_aggregate::ExactF64Sum;
    let scopes=[[0,1],[0,2],[0,3],[1,2],[1,3],[2,3]];
    let labels=(0..64).map(reduction_test_label1194).collect::<Vec<_>>();
    let mut comparisons=0;
    for (domains,limit,keep) in [([8,8,8,8],385,vec![]),([8,8,8,8],385,vec![0,1]),([3,8,8,8],64,vec![0])]{
        let pending=(0..4).filter(|v|!keep.contains(v)).collect::<Vec<_>>();
        let key=|a:&[i64]|{let mut out=Vec::new_in(cfmd_allocator::NativeAllocation);out.extend_from_slice(a);out};
        for (wide,measure,quotient) in [(false,false,false),(false,true,false),(false,false,true),(true,false,false)]{
            let mass=|r:usize,a:usize,b:usize|if wide{u64::MAX-(r+a+b) as u64}else{1+((r+a+2*b)%3) as u64};
            let value=|a:usize,b:usize|->f64 { [1e16,1.,-1e16,2.][(a+b)%4] };
            let factors=scopes.iter().enumerate().map(|(r,&[x,y])|{
                let mut f=ReductionFactor1171::new(vec![x,y]);
                for a in 0..domains[x]{for b in 0..domains[y]{
                    let label=&labels[a*8+b];
                    let weight=if quotient{ReductionWeight1171::witness(6,r,label)}else{
                        ReductionWeight1171::local(6,r,label,mass(r,a,b),(measure&&r==0).then(||ProductWord1142::F64.encode(&Value::F64Bits(value(a,b).to_bits())).unwrap()))
                    };
                    f.insert(&key(&[a as i64,b as i64]),weight,limit).unwrap();
                }}f
            }).collect::<Vec<_>>();
            for &v in &pending{
                let (bucket,boundary):(Vec<_>,Vec<_>)=factors.iter().partition(|f|f.scope.contains(&v));
                assert!(ReductionFactor1171::project1212(bucket,Some(v),&boundary,limit).is_none(),"old schedule must block");
            }
            let mut expected=BTreeMap::<Vec<i64>,(Vec<usize>,ExactNatural,ExactF64Sum)>::new();
            for a in 0..domains[0]{for b in 0..domains[1]{for c in 0..domains[2]{for d in 0..domains[3]{
                let assignment=[a,b,c,d];
                let k=keep.iter().map(|&v|assignment[v] as i64).collect::<Vec<_>>();
                let positions=scopes.iter().map(|&[x,y]|assignment[x]*8+assignment[y]).collect::<Vec<_>>();
                let mut count=ExactNatural::one();for (r,&[x,y]) in scopes.iter().enumerate(){count.multiply_u64_assign(mass(r,assignment[x],assignment[y]));}
                let entry=expected.entry(k).or_insert_with(||(positions.clone(),ExactNatural::zero(),ExactF64Sum::default()));
                if positions<entry.0{entry.0=positions;}
                entry.1.add_assign(&count);if measure{entry.2.add_exact(value(a,b),&count).unwrap();}
            }}}}
            for reverse in [false,true]{
                let mut input=factors.clone();if reverse{input.reverse();}
                let result=contract_reduction1179(input,pending.clone(),limit).unwrap().unwrap();
                assert_eq!(result.scope,keep);assert_eq!(result.rows.len(),expected.len());
                for (key,weight) in result.rows{
                    let (positions,count,sum)=&expected[&key.to_vec()];
                    assert_eq!(&reduction_test_positions1194(&weight),positions);
                    match &weight.annotation{
                        ReductionAnnotation1174::Support=>assert!(quotient),
                        ReductionAnnotation1174::Measured{count:actual,sum:actual_sum,nonfinite}=>{
                            assert!(!quotient&&!*nonfinite);assert_eq!(actual,count);
                            if measure{assert_eq!(actual_sum.as_ref().unwrap().finish().to_bits(),sum.finish().to_bits());}else{assert!(actual_sum.is_none());}
                        }
                    }
                    comparisons+=1;
                }
            }
            assert!(contract_reduction1179(factors,vec![],limit).is_err(),"true retained output bound is not relaxed");
        }
    }
    println!("CONT1212_SEPARATOR_ORACLE comparisons={comparisons} all_original_buckets_blocked=true retained_separator=true exact_wide=true true_output_cap=true PASS");
}
