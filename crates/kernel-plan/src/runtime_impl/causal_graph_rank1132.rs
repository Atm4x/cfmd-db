// Equality classes of column origins. Tree messaging is a specialization;
// cyclic constraints use sparse sum-product elimination on local frequencies.
#[derive(Debug, Clone, PartialEq, Eq)]
struct EqualityGraph1132 {
    bindings: Vec<Vec<(usize, usize)>>,
    scopes: Vec<Vec<usize>>,
    elimination: Vec<usize>,
    variable_roles: Vec<Vec<usize>>,
    fixed1141: Vec<Option<i64>>,
    unresolved1141: Vec<bool>,
    impossible1141: bool,
}
impl EqualityGraph1132 {
    fn new(projection: &PayloadProductProjection1130) -> Result<Self, kernel_query::RelQueryError> {
        fn root(parent: &mut [usize], mut i: usize) -> usize {
            while parent[i] != i {
                parent[i] = parent[parent[i]];
                i = parent[i];
            }
            i
        }
        let mut columns = BTreeMap::new();
        for &(l, r) in &projection.tree_edges {
            for (alias, column) in [l, r] {
                if projection
                    .columns
                    .get(alias)
                    .is_none_or(|c| column >= c.len())
                {
                    return Err(invalid_key_product1127());
                }
                let n = columns.len();
                columns.entry((alias, column)).or_insert(n);
            }
        }
        let mut parent = (0..columns.len()).collect::<Vec<_>>();
        for &(l, r) in &projection.tree_edges {
            let a = root(&mut parent, columns[&l]);
            let b = root(&mut parent, columns[&r]);
            parent[b] = a;
        }
        let mut ids = BTreeMap::new();
        let mut bindings = vec![Vec::new(); projection.columns.len()];
        for ((alias, column), i) in columns {
            let r = root(&mut parent, i);
            let next = ids.len();
            let v = *ids.entry(r).or_insert(next);
            bindings[alias].push((v, column));
        }
        let scopes = bindings
            .iter()
            .map(|b| {
                let mut v = b.iter().map(|&(v, _)| v).collect::<Vec<_>>();
                v.sort_unstable();
                v.dedup();
                v
            })
            .collect::<Vec<_>>();
        let elimination = Self::elimination_order1147(&scopes, &vec![None; ids.len()]);
        let mut variable_roles=vec![Vec::new();elimination.len()];
        for (i,scope) in scopes.iter().enumerate(){for &v in scope{variable_roles[v].push(i);}}
        let fixed1141=vec![None;elimination.len()];let unresolved1141=vec![true;bindings.len()];
        Ok(Self {bindings,scopes,elimination,variable_roles,fixed1141,unresolved1141,impossible1141:false})
    }
    fn elimination_order1147(scopes: &[Vec<usize>], fixed: &[Option<i64>]) -> Vec<usize> {
        let mut active = scopes.iter().map(|s| s.iter().copied().filter(|&v| fixed[v].is_none()).collect::<Vec<_>>()).collect::<Vec<_>>();
        let mut vars = (0..fixed.len()).filter(|&v| fixed[v].is_none()).collect::<Vec<_>>();
        let mut elimination = Vec::with_capacity(vars.len());
        while !vars.is_empty() {
            let scope = |v: usize| {
                let mut union = active
                    .iter()
                    .filter(|s| s.contains(&v))
                    .flat_map(|s| s.iter().copied())
                    .collect::<Vec<_>>();
                union.sort_unstable();
                union.dedup();
                union
            };
            let (position, &v) = vars
                .iter()
                .enumerate()
                .min_by_key(|&(_, v)| scope(*v).len())
                .expect("nonempty variables");
            let mut combined = scope(v);
            combined.retain(|&x| x != v);
            active.retain(|s| !s.contains(&v));
            active.push(combined);
            vars.swap_remove(position);
            elimination.push(v);
        }
        elimination
    }
    /// Prepare constraints common to every tuple in this immutable endpoint.
    /// All later count tables are multiplicity-restricted subsets of these axes.
    fn prepare1141(&mut self,tables:&[&TreeTable1131]){
        let values={
            let mut assignment=EqualityAssignments1140::new(self);
            assignment.propagate(tables,None).map(|_|assignment.values.to_vec())
        };
        match values{
            Some(values)=>{
                self.unresolved1141=self.scopes.iter().map(|scope|scope.iter().any(|&v|values[v].is_none())).collect();
                self.elimination=Self::elimination_order1147(&self.scopes,&values);
                self.fixed1141=values;
            }
            None=>self.impossible1141=true,
        }
    }
    fn compatible1210(&self, role:usize, key:&[i64], values:&[Option<i64>])->bool {
        self.bindings[role].iter().all(|&(v,c)|values[v].is_none_or(|x|x==key[c]))
    }
    fn prefix1210(&self, role:usize, values:&[Option<i64>])->usize {
        self.bindings[role].iter().enumerate().take_while(|(column,binding)| {
            *column==binding.1 && values[binding.0].is_some()
        }).count()
    }
    fn map_interval1210(&self,role:usize,values:&[Option<i64>],map:&ConditionalWeightSupport1210)->std::ops::Range<usize>{
        let n=self.prefix1210(role,values);
        if map.len()<=1{return 0..map.len();}
        // A globally constant column is an exact word, even if it is not an
        // equality origin. Fill holes in the primary prefix before consulting
        // individual postings; correlated wide postings can then seek a point.
        if self.bindings[role].iter().any(|&(v,c)|c>n&&values[v].is_some())&&map.column_constant(n).flatten().is_some(){
            let width=map.key_at_rank(0).expect("weighted support").len();
            let mut prefix=Vec::with_capacity_in(width,cfmd_allocator::MetadataAllocation);
            let bindings=&self.bindings[role];let mut at=0;
            for c in 0..width{
                let fixed=if bindings.get(at).is_some_and(|&(_,column)|column==c){let value=values[bindings[at].0];at+=1;value}else{None};
                let Some(word)=fixed.or_else(||map.column_constant(c).flatten())else{break;};prefix.push(word);
            }
            if prefix.len()>n{
                let cmp=|key:&TreeKey1131|key.iter().take(prefix.len()).copied().cmp(prefix.iter().copied());
                return map.partition_point_keys1210(|key|cmp(key).is_lt())..map.partition_point_keys1210(|key|!cmp(key).is_gt());
            }
        }
        if n==0{return 0..map.len();}
        let cmp=|key:&TreeKey1131|key.iter().take(n).copied().cmp(self.bindings[role][..n].iter().map(|&(v,_)|values[v].expect("bound prefix")));
        map.partition_point_keys1210(|key|cmp(key).is_lt())..map.partition_point_keys1210(|key|!cmp(key).is_gt())
    }
    fn matching_indexed1210<'a>(&'a self,role:usize,values:&'a [Option<i64>],table:&'a TreeTable1131)->ConditionalRows1210<'a> {
        let (start,len,iter)=match table {
            TreeTable1131::Support(map)=>{
                let r=self.map_interval1210(role,values,map);
                if let Some((postings,p))=map.best_posting(&self.bindings[role],values,r.len()){
                    return ConditionalRows1210::Posting{graph:self,role,values,primary:&map.primary,iter:postings.iter_from_rank1103(p.start).take(p.len())};
                }
                (r.start,r.len(),TreeTableIter1191::Support(map.iter_from_rank1103(r.start)))
            },
            _=>(0,table.len(),table.iter()),
        };
        ConditionalRows1210::Primary{graph:self,role,values,next:start,iter:iter.take(len)}
    }
    fn matching1210<'a>(&'a self,role:usize,values:&'a [Option<i64>],table:&'a TreeTable1131)->impl Iterator<Item=(&'a TreeKey1131,&'a u64)>+'a {
        self.matching_indexed1210(role,values,table).map(|(_,key,mass)|(key,mass))
    }
    fn factors(&self, tables: &[&TreeTable1131], retain: Option<usize>) -> Option<(Vec<SparseFactor1132>,u128)> {
        if self.impossible1141 || tables.len() != self.scopes.len() || tables.iter().any(|t| t.is_empty()) { return None; }
        let mut assignment=EqualityAssignments1140::new(self);
        assignment.propagate(tables,retain)?;
        let fixed=&assignment.values;
        let mut factors = Vec::with_capacity(tables.len());
        let mut scalar=1u128;
        for (role,((scope, bindings), table)) in self.scopes.iter().zip(&self.bindings).zip(tables).enumerate() {
            if scope.iter().all(|&v|fixed[v].is_some()){
                let mass=self.matching1210(role,fixed,table).map(|(_,n)|u128::from(*n)).fold(0,tree_add1131);
                if mass==0{return None;}scalar=tree_mul1131(scalar,mass);continue;
            }
            let scope = scope.iter().copied().filter(|&v| fixed[v].is_none()).collect::<Vec<_>>();
            let mut factor = SparseFactor1132 { scope, rows: BTreeMap::new() };
            let mut columns = Vec::new();
            for &(v, c) in bindings {
                if fixed[v].is_none() { columns.push((factor.scope.binary_search(&v).expect("compiled variable"), c)); }
            }
            let mut key = Vec::with_capacity_in(factor.scope.len(), cfmd_allocator::MetadataAllocation);
            key.resize(factor.scope.len(), 0);
            let mut seen = vec![false; factor.scope.len()];
            for (values, mass) in self.matching1210(role,fixed,table) {
                seen.fill(false);
                let mut valid = true;
                for &(i, c) in &columns {
                    let value = values[c];
                    if seen[i] && key[i] != value { valid = false; break; }
                    key[i] = value;
                    seen[i] = true;
                }
                if valid { factor.add(&key, u128::from(*mass)); }
            }
            if factor.rows.is_empty() { return None; }
            factors.push(factor);
        }
        Some((factors,scalar))
    }
    fn eliminate(&self, (factors,scalar):(Vec<SparseFactor1132>,u128), retain:Option<usize>) -> Option<(Vec<SparseFactor1132>,u128)> {
        let limit=factors.iter().fold(1usize,|n,f|n.saturating_add(f.rows.len()));
        self.eliminate_bounded1186((factors,scalar),retain,limit)
    }
    fn eliminate_bounded1186(&self,(factors,scalar):(Vec<SparseFactor1132>,u128),retain:Option<usize>,limit:usize)->Option<(Vec<SparseFactor1132>,u128)>{
        if scalar==0{return None;}
        let result=SparseFactor1132::contract1186(factors,retain,limit)?;
        if retain.is_none(){Some((Vec::new(),tree_mul1131(scalar,result.rows.values().copied().fold(0,tree_add1131))))}
        else{Some((vec![result],scalar))}
    }
    fn count(&self,tables:&[&TreeTable1131])->u128 {
        let Some((factors,scalar))=self.factors(tables,None).and_then(|f|self.eliminate(f,None))else{return 0;};
        factors.into_iter().fold(scalar,|mass,factor|tree_mul1131(mass,factor.rows.values().copied().fold(0,tree_add1131)))
    }
    fn support1135(&self,tables:&[&TreeTable1131],origin:(usize,usize))->Result<BTreeSet<i64>,kernel_query::RelQueryError>{
        let variable=self.bindings.get(origin.0).and_then(|b|b.iter().find(|&&(_,c)|c==origin.1)).map(|&(v,_)|v).ok_or_else(invalid_key_product1127)?;
        if let Some(value)=self.fixed1141[variable]{return Ok(if self.count(tables)==0{BTreeSet::new()}else{BTreeSet::from([value])});}
        let Some((factors,_))=self.factors(tables,Some(variable)).and_then(|f|self.eliminate(f,Some(variable)))else{return Ok(BTreeSet::new());};
        let mut support:Option<BTreeSet<i64>>=None;
        for factor in factors {
            if factor.rows.is_empty(){return Ok(BTreeSet::new());}
            if factor.scope.is_empty(){continue;}
            if factor.scope!=[variable]{return Err(invalid_key_product1127());}
            if let Some(keys)=&mut support{
                let mut key=Vec::with_capacity_in(1,cfmd_allocator::MetadataAllocation);key.push(0);
                keys.retain(|v|{key[0]=*v;factor.rows.contains_key(&key)});
            }else{support=Some(factor.rows.keys().map(|k|k[0]).collect());}
        }
        support.ok_or_else(invalid_key_product1127)
    }
}
// A census boundary factor is a compiled local table, not a joined class
// table. Its per-variable postings contain only indexes into its own support.
struct CensusFactor1181 {
    scope:Vec<usize>,
    rows:Vec<(SparseKey1132,u128),cfmd_allocator::NativeAllocation>,
    postings:Vec<(usize,Vec<usize,cfmd_allocator::NativeAllocation>),cfmd_allocator::MetadataAllocation>,
}
// Auxiliary indexes are never part of exact cofactor identity.
impl PartialEq for CensusFactor1181{fn eq(&self,other:&Self)->bool{self.scope==other.scope&&self.rows==other.rows}}
impl Eq for CensusFactor1181{}
impl PartialOrd for CensusFactor1181{fn partial_cmp(&self,other:&Self)->Option<std::cmp::Ordering>{Some(self.cmp(other))}}
impl Ord for CensusFactor1181{fn cmp(&self,other:&Self)->std::cmp::Ordering{(&self.scope,&self.rows).cmp(&(&other.scope,&other.rows))}}
// Ordered row ordinals, not copies of keys or weights. A leading or constant
// column needs no posting allocation at all.
enum CensusRows1211<'a>{Range(std::ops::Range<usize>),Posting(std::slice::Iter<'a,usize>)}
impl Iterator for CensusRows1211<'_>{
    type Item=usize;
    fn next(&mut self)->Option<usize>{match self{Self::Range(r)=>r.next(),Self::Posting(p)=>p.next().copied()}}
    fn size_hint(&self)->(usize,Option<usize>){match self{Self::Range(r)=>r.size_hint(),Self::Posting(p)=>p.size_hint()}}
}
impl ExactSizeIterator for CensusRows1211<'_>{}
impl CensusFactor1181 {
    fn compile(graph:&EqualityGraph1132,role:usize,table:&TreeTable1131)->Self{Self::from_sparse(Self::compile_sparse1183(graph,role,table))}
    fn compile_sparse1183(graph:&EqualityGraph1132,role:usize,table:&TreeTable1131)->SparseFactor1132{
        let scope=graph.scopes[role].iter().copied().filter(|&v|graph.fixed1141[v].is_none()).collect::<Vec<_>>();
        let bindings=&graph.bindings[role];let mut map=SparseFactor1132{scope:scope.clone(),rows:BTreeMap::new()};
        let mut key=Vec::with_capacity_in(scope.len(),cfmd_allocator::MetadataAllocation);key.resize(scope.len(),0);
        let mut seen=vec![false;scope.len()];
        for (row,mass) in graph.matching1210(role,&graph.fixed1141,table){seen.fill(false);let mut valid=true;
            for &(v,c) in bindings{if let Some(fixed)=graph.fixed1141[v]{if row[c]!=fixed{valid=false;break;}}
                else{let j=scope.binary_search(&v).expect("compiled census boundary");if seen[j]&&key[j]!=row[c]{valid=false;break;}seen[j]=true;key[j]=row[c];}}
            if valid{map.add(&key,u128::from(*mass));}
        }
        map
    }
    fn from_sparse(map:SparseFactor1132)->Self{
        let mut rows=Vec::with_capacity_in(map.rows.len(),cfmd_allocator::NativeAllocation);rows.extend(map.rows);
        Self::from_rows1211(map.scope,rows)
    }
    fn from_rows1211(scope:Vec<usize>,rows:Vec<(SparseKey1132,u128),cfmd_allocator::NativeAllocation>)->Self{
        let mut postings=Vec::new_in(cfmd_allocator::MetadataAllocation);
        if let Some((first,_))=rows.first(){
            for j in 1..scope.len(){
                if rows.iter().all(|(k,_)|k[j]==first[j]){continue;}
                let mut ids=Vec::with_capacity_in(rows.len(),cfmd_allocator::NativeAllocation);ids.extend(0..rows.len());ids.sort_unstable_by_key(|&i|(rows[i].0[j],i));
                postings.push((j,ids));
            }
        }
        Self{scope,rows,postings}
    }
    fn constant1211(&self,column:usize)->Option<i64>{
        let first=self.rows.first()?.0[column];
        if column==0{return (self.rows.last()?.0[0]==first).then_some(first);}
        self.postings.binary_search_by_key(&column,|(j,_)|*j).is_err().then_some(first)
    }
    fn rows_for1211(&self,column:usize,value:i64)->CensusRows1211<'_>{
        if self.rows.is_empty(){return CensusRows1211::Range(0..0);}
        if column==0{
            let lo=self.rows.partition_point(|(k,_)|k[0]<value);let hi=self.rows.partition_point(|(k,_)|k[0]<=value);
            return CensusRows1211::Range(lo..hi);
        }
        let Ok(index)=self.postings.binary_search_by_key(&column,|(j,_)|*j)else{return CensusRows1211::Range(0..if self.rows[0].0[column]==value{self.rows.len()}else{0});};
        let ids=&self.postings[index].1;
        let lo=ids.partition_point(|&i|self.rows[i].0[column]<value);let hi=ids.partition_point(|&i|self.rows[i].0[column]<=value);
        CensusRows1211::Posting(ids[lo..hi].iter())
    }
    fn sparse(&self)->SparseFactor1132{SparseFactor1132{scope:self.scope.clone(),rows:self.rows.iter().cloned().collect()}}
    fn matches(&self,key:&SparseKey1132,values:&[Option<i64>])->bool{
        self.scope.iter().zip(key).all(|(&v,&k)|values[v].is_none_or(|x|x==k))
    }
    fn best_posting<'a>(&'a self,values:&[Option<i64>])->Option<CensusRows1211<'a>>{
        self.scope.iter().enumerate().filter_map(|(column,&v)|values[v].map(|x|self.rows_for1211(column,x))).min_by_key(ExactSizeIterator::len)
    }
    fn visit(&self,values:&[Option<i64>],mut f:impl FnMut(&SparseKey1132,u128)){
        if let Some(posting)=self.best_posting(values){for i in posting{let (k,m)=&self.rows[i];if self.matches(k,values){f(k,*m);}}}
        else{for (k,m) in &self.rows{f(k,*m);}}
    }
    fn fixed_mass(&self,values:&[Option<i64>])->u128{
        self.rows.binary_search_by(|(key,_)|key.iter().copied().cmp(self.scope.iter().map(|&v|values[v].expect("fixed census key"))))
            .ok().map_or(0,|i|self.rows[i].1)
    }
}
struct CensusBoundary1182 {
    factors:Vec<Arc<CensusFactor1181>>,
    variables:usize,
    axes:usize,
    eliminated:usize,
    projected:bool,
    limit:usize,
}
impl CensusBoundary1182 {
    fn new(graph:&EqualityGraph1132,left:&CensusFactor1181,axes:&[&[Option<CensusFactor1181>]],shared:&[&[usize]])->Self{
        Self::from_left1183(graph,left.sparse(),axes,shared,false)
    }
    fn role_vector1183(graph:&EqualityGraph1132,role:usize,table:&TreeTable1131,cohort:Option<(usize,i64)>,selector:usize)->SparseFactor1132{
        let mut scope=graph.scopes[role].iter().copied().filter(|&v|graph.fixed1141[v].is_none()).collect::<Vec<_>>();
        if let Some((axis,_))=cohort{scope.push(axis);}scope.push(selector);
        let mut lifted=SparseFactor1132{scope,rows:BTreeMap::new()};
        let width=lifted.scope.len()-1-usize::from(cohort.is_some());
        let mut key=Vec::with_capacity_in(lifted.scope.len(),cfmd_allocator::MetadataAllocation);key.resize(lifted.scope.len(),0);
        let mut seen=vec![false;width];
        let columns=graph.bindings[role].iter().filter_map(|&(v,c)|graph.fixed1141[v].is_none().then(||(lifted.scope[..width].binary_search(&v).expect("selector variable"),c))).collect::<Vec<_>>();
        for (id,row,_) in graph.matching_indexed1210(role,&graph.fixed1141,table){
            seen.fill(false);let mut valid=true;
            for &(j,c) in &columns{if seen[j]&&key[j]!=row[c]{valid=false;break;}seen[j]=true;key[j]=row[c];}
            if !valid{continue;}
            if let Some((_,value))=cohort{key[width]=value;}
            key[lifted.scope.len()-1]=id as i64;lifted.add(&key,1);
        }
        lifted
    }
    fn vector1183(graph:&EqualityGraph1132,left:&TreeTable1131,axes:&[&[Option<CensusFactor1181>]],shared:&[&[usize]])->Self{
        let lifted=Self::role_vector1183(graph,0,left,None,graph.fixed1141.len()+axes.len());
        Self::from_left1183(graph,lifted,axes,shared,true)
    }
    fn from_left1183(graph:&EqualityGraph1132,left:SparseFactor1132,axes:&[&[Option<CensusFactor1181>]],shared:&[&[usize]],vector:bool)->Self{
        let variables=graph.fixed1141.len();
        let mut limit=left.rows.len().saturating_add(1);
        let mut factors=vec![left];
        for (i,(axis,ids)) in axes.iter().zip(shared).enumerate(){
            if ids.len()==1{let f=axis[ids[0]].as_ref().expect("shared census factor");limit=limit.saturating_add(f.rows.len());factors.push(f.sparse());continue;}
            let mut scope=ids.iter().find_map(|&id|axis[id].as_ref().map(|f|f.scope.clone())).unwrap_or_default();
            scope.push(variables+i);
            let mut lifted=SparseFactor1132{scope,rows:BTreeMap::new()};
            let mut key=Vec::new_in(cfmd_allocator::MetadataAllocation);
            for &id in *ids{let f=axis[id].as_ref().expect("shared census factor");limit=limit.saturating_add(f.rows.len());
                for (row,mass) in &f.rows{key.clear();key.extend_from_slice(row);key.push(id as i64);lifted.add(&key,*mass);}}
            factors.push(lifted);
        }
        Self::from_sparse1183(factors,variables,axes.len()+usize::from(vector),limit)
    }
    fn from_sparse1183(mut factors:Vec<SparseFactor1132>,variables:usize,axes:usize,limit:usize)->Self{
        let eliminated=census_project1182(&mut factors,variables,limit);
        let projected=factors.iter().all(|f|f.scope.iter().all(|&v|v>=variables));
        Self{factors:factors.into_iter().map(|f|Arc::new(CensusFactor1181::from_sparse(f))).collect(),variables,axes,eliminated,projected,limit}
    }
    fn count(&self,graph:&EqualityGraph1132,ids:&[usize])->u128{
        if graph.impossible1141{return 0;}
        if self.projected{return self.factors.iter().fold(1,|mass,f|{
            if mass==0{return 0;}
            let n=f.rows.binary_search_by(|(key,_)|key.iter().copied().cmp(f.scope.iter().map(|&v|ids[v-self.variables] as i64))).ok().map_or(0,|i|f.rows[i].1);
            tree_mul1131(mass,n)
        });}
        let mut values=Vec::with_capacity_in(self.variables+self.axes,cfmd_allocator::MetadataAllocation);
        values.extend_from_slice(&graph.fixed1141);values.extend(ids.iter().map(|&id|Some(id as i64)));
        graph.count_census_seed1182(&self.factors.iter().map(Arc::as_ref).collect::<Vec<_>>(),values,self.limit)
    }
}

// Keep every intermediate within the local support limit. Failed buckets
// remain in the same product and are reconsidered when the boundary shrinks.
fn census_project1182(factors:&mut Vec<SparseFactor1132>,variables:usize,limit:usize)->usize{
    project_sparse1186(factors,variables,None,limit)
}
fn project_sparse1186(factors:&mut Vec<SparseFactor1132>,variables:usize,retain:Option<usize>,limit:usize)->usize{
    let mut eliminated=0;
    let slots=factors.iter().flat_map(|f|f.scope.iter().copied()).max().map_or(0,|v|v+1);
    let mut marked=vec![false;slots];
    loop{
        let before=eliminated;
        let mut pending=factors.iter().flat_map(|f|f.scope.iter().copied()).filter(|&v|v<variables&&Some(v)!=retain).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();
        while !pending.is_empty(){
            let mut estimate=|v:usize|{
                marked.fill(false);let mut retained=0;let mut width=0;let mut rows=0usize;
                for f in factors.iter().filter(|f|f.scope.binary_search(&v).is_ok()){
                    rows=rows.saturating_add(f.rows.len());for &x in &f.scope{if !std::mem::replace(&mut marked[x],true){width+=1;retained+=usize::from(x>=variables||Some(x)==retain);}}
                }
                (retained,width,rows)
            };
            let i=(0..pending.len()).min_by_key(|&i|estimate(pending[i])).expect("pending variable");let v=pending.swap_remove(i);
            let ids=factors.iter().enumerate().filter(|(_,f)|f.scope.binary_search(&v).is_ok()).map(|(i,_)|i).collect::<Vec<_>>();
            if ids.is_empty(){continue;}
            // A singleton support is a substitution, not a join. Preserve
            // the conditioned factors separately, including their weights.
            if let Some(value)=ids.iter().find_map(|&i|factors[i].constant1187(v)){
                for &i in &ids{factors[i]=factors[i].condition1186(v,value);}
                eliminated+=1;
                if factors.iter().any(|f|f.rows.is_empty()){break;}
                continue;
            }
            let bucket=ids.iter().map(|&i|&factors[i]).collect::<Vec<_>>();
            let boundary=factors.iter().enumerate().filter(|(i,_)|ids.binary_search(i).is_err()).map(|(_,f)|f).collect::<Vec<_>>();
            if let Some(joined)=SparseFactor1132::bucket1186(bucket,v,&boundary,limit){
                for i in ids.into_iter().rev(){factors.remove(i);}factors.push(joined);eliminated+=1;
                if factors.last().is_some_and(|f|f.rows.is_empty()){break;}
            }
        }
        if eliminated==before||factors.iter().any(|f|f.rows.is_empty()){break;}
    }
    eliminated
}

// Equal residual products are combined before descending to the next
// cohort axis. Real variables may survive the root's bounded projection.
#[derive(Clone,PartialEq,Eq,PartialOrd,Ord)]
struct CensusCofactor1182 {
    scalar:u128,
    factors:Vec<Arc<CensusFactor1181>>,
    variables:usize,
    limit:usize,
}
impl CensusCofactor1182 {
    fn new(plan:&CensusBoundary1182,graph:&EqualityGraph1132)->Self{
        let mut state=Self{scalar:if graph.impossible1141{0}else{1},factors:Vec::new(),variables:plan.variables,limit:plan.limit};
        for f in &plan.factors{state.append_message1211(Arc::clone(f));if state.scalar==0{break;}}
        state.finish();state
    }
    fn from_sparse1184(mut factors:Vec<SparseFactor1132>,graph:&EqualityGraph1132,limit:usize)->Self{
        let variables=graph.fixed1141.len();
        let mut state=Self{scalar:if graph.impossible1141{0}else{1},factors:Vec::new(),variables,limit};
        if state.scalar==0{return state;}
        census_project1182(&mut factors,variables,limit);
        for f in factors{state.append_message1211(Arc::new(CensusFactor1181::from_sparse(f)));if state.scalar==0{break;}}
        state.finish();state
    }
    fn append_message1211(&mut self,message:Arc<CensusFactor1181>){
        if message.rows.is_empty(){self.scalar=0;}
        else if message.scope.is_empty(){self.scalar=tree_mul1131(self.scalar,message.rows[0].1);}
        else{self.factors.push(message);}
    }
    fn finish(&mut self){if self.scalar==0{self.factors.clear();}else{self.factors.sort_unstable();}}
    fn candidate_cost1183(&self,axis:usize)->usize{
        let label=self.variables+axis;self.factors.iter().filter(|f|f.scope.binary_search(&label).is_ok()).map(|f|f.rows.len()).min().unwrap_or(usize::MAX)
    }
    fn candidates(&self,axis:usize,shared:&[usize])->Vec<usize,cfmd_allocator::NativeAllocation>{
        let label=self.variables+axis;
        let mut ids=Vec::new_in(cfmd_allocator::NativeAllocation);
        if let Some((f,column))=self.factors.iter().filter_map(|f|f.scope.binary_search(&label).ok().map(|i|(f,i))).min_by_key(|(f,_)|f.rows.len()){
            ids.extend(f.rows.iter().map(|(key,_)|key[column] as usize));ids.sort_unstable();ids.dedup();ids.retain(|id|shared.binary_search(id).is_ok());
        }else{ids.extend_from_slice(shared);}
        ids
    }
    fn restrict(&self,axis:usize,id:usize)->Self{
        let label=self.variables+axis;
        let mut state=Self{scalar:self.scalar,factors:Vec::with_capacity(self.factors.len()),variables:self.variables,limit:self.limit};
        if state.scalar==0{return state;}
        let needs_projection=self.factors.iter().any(|f|f.scope[0]<self.variables);
        let mut affected=BTreeSet::new();
        for f in &self.factors{
            let Ok(column)=f.scope.binary_search(&label)else{state.factors.push(Arc::clone(f));continue;};
            let selected=f.rows_for1211(column,id as i64);
            let mut rows=Vec::with_capacity_in(selected.len(),cfmd_allocator::NativeAllocation);
            rows.extend(selected.map(|i|{let (key,mass)=&f.rows[i];let mut k=key.clone();k.remove(column);(k,*mass)}));
            let mut scope=f.scope.clone();scope.remove(column);if needs_projection{affected.extend(scope.iter().copied());}
            state.append_message1211(Arc::new(CensusFactor1181::from_rows1211(scope,rows)));
            if state.scalar==0{state.finish();return state;}
        }
        // Reprojection can only affect the residual connected components
        // touched by the restriction. Include selector edges too, since
        // boundary semijoins may use them. Disjoint messages keep their Arc.
        if !affected.is_empty(){
            loop{
                let before=affected.len();
                for f in &state.factors{if f.scope.iter().any(|v|affected.contains(v)){affected.extend(f.scope.iter().copied());}}
                if affected.len()==before{break;}
            }
            if affected.iter().any(|&v|v<state.variables){
                let mut factors=Vec::new();
                state.factors.retain(|f|{if f.scope.iter().any(|v|affected.contains(v)){factors.push(f.sparse());false}else{true}});
                census_project1182(&mut factors,state.variables,state.limit);
                for f in factors{state.append_message1211(Arc::new(CensusFactor1181::from_sparse(f)));if state.scalar==0{break;}}
            }
        }
        state.finish();state
    }
    // One retained-selector contraction serves the complete local vector.
    // Its rows are bounded by the actual selector alphabet, not joined tuples.
    fn weights1211(&self,graph:&EqualityGraph1132,axis:usize,len:usize)->Vec<u128,cfmd_allocator::NativeAllocation>{
        let mut weights=Vec::with_capacity_in(len,cfmd_allocator::NativeAllocation);weights.resize(len,0);
        if self.scalar==0||graph.impossible1141||len==0{return weights;}
        let label=self.variables+axis;
        debug_assert!(self.factors.iter().all(|f|f.scope.iter().all(|&v|v<self.variables||v==label)));
        if !self.factors.iter().any(|f|f.scope.binary_search(&label).is_ok()){
            weights.fill(self.count(graph));return weights;
        }
        if self.factors.iter().all(|f|f.scope==[label]){
            let (first_index,first)=self.factors.iter().enumerate().min_by_key(|(_,f)|f.rows.len()).expect("selector message");
            for (key,n) in &first.rows{
                let id=usize::try_from(key[0]).expect("selector ordinal");if id>=len{continue;}
                weights[id]=self.factors.iter().enumerate().filter(|(i,_)|*i!=first_index).fold(tree_mul1131(self.scalar,*n),|mass,(_,f)|{
                    let n=f.rows.binary_search_by(|(k,_)|k.cmp(key)).ok().map_or(0,|i|f.rows[i].1);tree_mul1131(mass,n)
                });
            }
            return weights;
        }
        let factors=self.factors.iter().map(|f|f.sparse()).collect();
        if let Some(result)=SparseFactor1132::contract1186(factors,Some(label),self.limit){
            debug_assert_eq!(result.scope,[label]);
            for (key,mass) in result.rows{let id=usize::try_from(key[0]).expect("selector ordinal");if id<len{weights[id]=tree_mul1131(self.scalar,mass);}}
        }
        weights
    }
    fn count(&self,graph:&EqualityGraph1132)->u128{
        if self.scalar==0{return 0;}
        debug_assert!(self.factors.iter().all(|f|f.scope.iter().all(|&v|v<self.variables)));
        if self.factors.is_empty(){return self.scalar;}
        let factors=self.factors.iter().map(|f|SparseFactor1132{scope:f.scope.clone(),rows:f.rows.iter().cloned().collect()}).collect::<Vec<_>>();
        let Some((factors,scalar))=graph.eliminate_bounded1186((factors,self.scalar),None,self.limit)else{return 0;};
        factors.into_iter().fold(scalar,|mass,f|tree_mul1131(mass,f.rows.values().copied().fold(0,tree_add1131)))
    }
}

impl EqualityGraph1132 {
    // Propagate fixed boundary values through indexed local supports. Only
    // unresolved restrictions become residual elimination factors.
    #[cfg(test)]
    fn count_census1181(&self,selected:&[&CensusFactor1181])->u128{
        let mut values=Vec::with_capacity_in(self.fixed1141.len(),cfmd_allocator::MetadataAllocation);values.extend_from_slice(&self.fixed1141);
        self.count_census_seed1182(selected,values,selected.iter().fold(1usize,|n,f|n.saturating_add(f.rows.len())))
    }
    fn count_census_seed1182(&self,selected:&[&CensusFactor1181],mut values:Vec<Option<i64>,cfmd_allocator::MetadataAllocation>,limit:usize)->u128{
        if self.impossible1141||selected.iter().any(|f|f.rows.is_empty()){return 0;}
        for factor in selected{for (column,&v) in factor.scope.iter().enumerate(){if let Some(k)=factor.constant1211(column){if values[v].is_some_and(|x|x!=k){return 0;}values[v]=Some(k);}}}
        let mut common=Vec::new_in(cfmd_allocator::MetadataAllocation);
        loop{
            let mut changed=false;
            for factor in selected{
                if factor.scope.iter().all(|&v|values[v].is_some()){if factor.fixed_mass(&values)==0{return 0;}continue;}
                if factor.scope.iter().all(|&v|values[v].is_none()){continue;}
                common.clear();let mut found=false;
                factor.visit(&values,|key,_|{
                    if !found{found=true;common.extend(factor.scope.iter().enumerate().filter(|&(_,v)|values[*v].is_none()).map(|(j,&v)|(j,v,key[j],true)));}
                    else{for (j,_,k,constant) in &mut common{*constant &= key[*j]==*k;}}
                });
                if !found{return 0;}
                for &(_,v,k,constant) in &common{if constant{values[v]=Some(k);changed=true;}}
            }
            if !changed{break;}
        }
        let mut scalar=1u128;let mut residual=Vec::new();
        for factor in selected{
            if factor.scope.iter().all(|&v|values[v].is_some()){scalar=tree_mul1131(scalar,factor.fixed_mass(&values));if scalar==0{return 0;}continue;}
            let columns=factor.scope.iter().enumerate().filter(|&(_,v)|values[*v].is_none()).map(|(j,&v)|(j,v)).collect::<Vec<_>>();
            let mut f=SparseFactor1132{scope:columns.iter().map(|&(_,v)|v).collect(),rows:BTreeMap::new()};
            let mut key=Vec::with_capacity_in(columns.len(),cfmd_allocator::MetadataAllocation);
            factor.visit(&values,|row,mass|{key.clear();key.extend(columns.iter().map(|&(j,_)|row[j]));f.add(&key,mass);});
            if f.rows.is_empty(){return 0;}residual.push(f);
        }
        let Some((factors,scalar))=self.eliminate_bounded1186((residual,scalar),None,limit)else{return 0;};
        factors.into_iter().fold(scalar,|mass,factor|tree_mul1131(mass,factor.rows.values().copied().fold(0,tree_add1131)))
    }
}

enum ConditionalRows1210<'a>{
    Primary{graph:&'a EqualityGraph1132,role:usize,values:&'a[Option<i64>],next:usize,iter:std::iter::Take<TreeTableIter1191<'a>>},
    Posting{graph:&'a EqualityGraph1132,role:usize,values:&'a[Option<i64>],primary:&'a PersistentOrdMap<TreeKey1131,u64>,iter:std::iter::Take<kernel_persistent::PersistentOrdMapIter<'a,(i64,TreeKey1131),()>>},
}
impl<'a> Iterator for ConditionalRows1210<'a>{
    type Item=(usize,&'a TreeKey1131,&'a u64);
    fn next(&mut self)->Option<Self::Item>{match self{
        Self::Primary{graph,role,values,next,iter}=>{
            for (key,mass) in iter{let i=*next;*next+=1;if graph.compatible1210(*role,key,values){return Some((i,key,mass));}}None
        }
        Self::Posting{graph,role,values,primary,iter}=>{
            for ((_,key),()) in iter{if !graph.compatible1210(*role,key,values){continue;}let rank=primary.rank_of(key).expect("sealed conditional membership");let (key,mass)=primary.entry_at_rank1189(rank).expect("sealed conditional rank");return Some((rank,key,mass));}None
        }
    }}
}

/// Local, monotone equality assignment.  The worklist is owned by a single
/// count or coordinate selection; it never retains a historical root.
struct EqualityAssignments1140<'a>{
    graph:&'a EqualityGraph1132,
    values:Vec<Option<i64>,cfmd_allocator::MetadataAllocation>,
    pending:Vec<usize,cfmd_allocator::MetadataAllocation>,
    queued:Vec<bool,cfmd_allocator::MetadataAllocation>,
    common:Vec<(usize,usize,i64,bool),cfmd_allocator::MetadataAllocation>,
}
impl<'a> EqualityAssignments1140<'a>{
    fn new(graph:&'a EqualityGraph1132)->Self{
        let mut values=Vec::new_in(cfmd_allocator::MetadataAllocation);values.extend_from_slice(&graph.fixed1141);
        let mut pending=Vec::new_in(cfmd_allocator::MetadataAllocation);pending.extend((0..graph.bindings.len()).rev().filter(|&i|graph.unresolved1141[i]));
        let mut queued=Vec::new_in(cfmd_allocator::MetadataAllocation);queued.extend_from_slice(&graph.unresolved1141);
        Self{graph,values,pending,queued,common:Vec::new_in(cfmd_allocator::MetadataAllocation)}
    }
    fn bind(&mut self,v:usize,value:i64,except:Option<usize>)->Option<()>{
        if let Some(old)=self.values[v]{return (old==value).then_some(());}
        self.values[v]=Some(value);
        for &role in &self.graph.variable_roles[v]{if Some(role)!=except&&self.graph.unresolved1141[role]&&!self.queued[role]{self.queued[role]=true;self.pending.push(role);}}
        Some(())
    }
    fn fix(&mut self,i:usize,key:&[i64])->Option<()>{
        for &(v,c) in &self.graph.bindings[i]{self.bind(v,key[c],None)?;}Some(())
    }
    fn propagate(&mut self,tables:&[&TreeTable1131],retain:Option<usize>)->Option<()>{
        if self.graph.impossible1141{return None;}
        while let Some(i)=self.pending.pop(){
            self.queued[i]=false;let bindings=&self.graph.bindings[i];
            if bindings.is_empty(){continue;}
            // If all current bindings cover the whole support, its exact
            // column summaries certify propagation without a row traversal.
            if let TreeTable1131::Support(support)=tables[i]{
                let covers=bindings.iter().all(|&(v,c)|self.values[v].is_none()||support.column_constant(c)==Some(self.values[v]));
                if covers&&bindings.iter().all(|&(_,c)|support.column_constant(c).is_some()){
                    for &(v,c) in bindings{if Some(v)!=retain{if let Some(Some(value))=support.column_constant(c){self.bind(v,value,Some(i))?;}}}
                    continue;
                }
            }
            self.common.clear();let values=&self.values;
            let mut compatible=self.graph.matching1210(i,values,tables[i]).filter(|(_,mass)|**mass!=0);
            let (first,_)=compatible.next()?;
            self.common.extend(bindings.iter().filter(|&&(v,_)|Some(v)!=retain&&values[v].is_none()).map(|&(v,c)|(v,c,first[c],true)));
            if self.common.is_empty(){continue;}
            for (key,_) in compatible{
                for (_,c,value,constant) in &mut self.common{*constant &= key[*c]==*value;}
                if !self.common.iter().any(|x|x.3){break;}
            }
            for j in 0..self.common.len(){let (v,_,value,constant)=self.common[j];if constant{self.bind(v,value,Some(i))?;}}
        }
        Some(())
    }
}
type SparseKey1132 = Vec<i64, cfmd_allocator::MetadataAllocation>;
#[derive(Clone)]
struct SparseFactor1132 {
    scope: Vec<usize>,
    rows: BTreeMap<SparseKey1132, u128>,
}
impl SparseFactor1132 {
    fn add(&mut self, key: &SparseKey1132, mass: u128) {
        if mass == 0 {
            return;
        }
        if let Some(value) = self.rows.get_mut(key) {
            *value = tree_add1131(*value, mass);
        } else {
            self.rows.insert(key.clone(), mass);
        }
    }
    fn sum_out(self, variable: usize) -> Self {
        let column = self
            .scope
            .binary_search(&variable)
            .expect("eliminated variable");
        let mut scope = self.scope;
        scope.remove(column);
        let mut result = Self {
            scope,
            rows: BTreeMap::new(),
        };
        for (mut key, mass) in self.rows {
            key.remove(column);
            result.add(&key, mass);
        }
        result
    }
    fn shared1186(left:&[usize],right:&[usize])->Vec<(usize,usize)>{
        left.iter().enumerate().filter_map(|(i,v)|right.binary_search(v).ok().map(|j|(i,j))).collect()
    }
    fn support_on1186(&self,columns:&[usize])->BTreeSet<SparseKey1132>{
        self.rows.keys().map(|row|{let mut key=Vec::with_capacity_in(columns.len(),cfmd_allocator::MetadataAllocation);key.extend(columns.iter().map(|&i|row[i]));key}).collect()
    }
    fn prune1186(factors:&mut [Self])->bool{
        let neighbours=(0..factors.len()).map(|i|(0..factors.len()).filter(|&j|j!=i&&factors[i].scope.iter().any(|v|factors[j].scope.binary_search(v).is_ok())).collect::<Vec<_>>()).collect::<Vec<_>>();
        let mut queue=std::collections::VecDeque::from_iter(0..factors.len());let mut queued=vec![true;factors.len()];
        while let Some(i)=queue.pop_front(){queued[i]=false;if factors[i].rows.is_empty(){return false;}
            for &j in &neighbours[i]{
                let shared=Self::shared1186(&factors[j].scope,&factors[i].scope);
                let support=factors[i].support_on1186(&shared.iter().map(|&(_,b)|b).collect::<Vec<_>>());
                let mut key=Vec::with_capacity_in(shared.len(),cfmd_allocator::MetadataAllocation);
                let before=factors[j].rows.len();factors[j].rows.retain(|row,_|{key.clear();key.extend(shared.iter().map(|&(a,_)|row[a]));support.contains(&key)});
                if factors[j].rows.is_empty(){return false;}
                if factors[j].rows.len()!=before&&!queued[j]{queued[j]=true;queue.push_back(j);}
            }
        }true
    }
    fn constant1187(&self,variable:usize)->Option<i64>{
        let column=self.scope.binary_search(&variable).ok()?;
        let mut rows=self.rows.keys();let value=rows.next()?[column];
        rows.all(|row|row[column]==value).then_some(value)
    }
    fn absorb1187(&mut self,other:&Self){
        let columns=other.scope.iter().map(|v|self.scope.binary_search(v).expect("subset factor")).collect::<Vec<_>>();
        let mut key=Vec::with_capacity_in(columns.len(),cfmd_allocator::MetadataAllocation);
        self.rows.retain(|row,mass|{
            key.clear();key.extend(columns.iter().map(|&i|row[i]));
            if let Some(&weight)=other.rows.get(&key){*mass=tree_mul1131(*mass,weight);true}else{false}
        });
    }
    // Project the whole indexed bucket, not a materialized prefix of it.
    // Boundary supports reject impossible assignments without contributing mass.
    fn bucket1186(bucket:Vec<&Self>,variable:usize,boundary:&[&Self],limit:usize)->Option<Self>{
        // Absorb factors whose entire scope is already present in another
        // factor. This is a weighted lookup, never a Cartesian expansion.
        let mut factors=bucket.into_iter().map(|f|std::borrow::Cow::Borrowed(f)).collect::<Vec<_>>();
        factors.sort_by_key(|f|std::cmp::Reverse(f.scope.len()));
        let mut i=1;
        while i<factors.len(){
            if let Some(parent)=(0..i).find(|&j|factors[i].scope.iter().all(|v|factors[j].scope.binary_search(v).is_ok())){
                let other=factors.remove(i);factors[parent].to_mut().absorb1187(&other);
            }else{i+=1;}
        }
        let mut bucket=factors.iter().map(|f|f.as_ref()).collect::<Vec<_>>();
        if bucket.len()==1{return Some(bucket[0].clone().sum_out(variable));}
        if bucket.len()==2{return bucket[0].clone().multiply_bounded1181(bucket[1].clone(),Some(variable),limit);}
        let variables=bucket.iter().flat_map(|f|f.scope.iter().copied()).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();
        let scope=variables.iter().copied().filter(|&v|v!=variable).collect::<Vec<_>>();
        let selectors=scope.iter().map(|v|variables.binary_search(v).expect("bucket variable")).collect::<Vec<_>>();
        let mut ordered=Vec::with_capacity(bucket.len());let mut bound=BTreeSet::new();
        while !bucket.is_empty(){let i=(0..bucket.len()).min_by_key(|&i|{
            let f=bucket[i];let common=f.scope.iter().filter(|v|bound.contains(*v)).count();
            (f.rows.len(),std::cmp::Reverse(common),std::cmp::Reverse(f.scope.len()))
        }).expect("bucket");let f=bucket.swap_remove(i);bound.extend(f.scope.iter().copied());ordered.push(f);}
        type Rows<'a>=Vec<(&'a SparseKey1132,u128),cfmd_allocator::MetadataAllocation>;
        struct Layer<'a>{slots:Vec<usize>,shared:Vec<(usize,usize)>,index:BTreeMap<SparseKey1132,Rows<'a>>}
        let mut layers=Vec::with_capacity(ordered.len());let mut bound=BTreeSet::new();
        for f in ordered{
            let slots=f.scope.iter().map(|v|variables.binary_search(v).expect("bucket variable")).collect::<Vec<_>>();
            let shared=slots.iter().enumerate().filter(|(_,p)|bound.contains(*p)).map(|(i,&p)|(i,p)).collect::<Vec<_>>();
            let mut index=BTreeMap::<SparseKey1132,Rows<'_>>::new();let mut key=Vec::with_capacity_in(shared.len(),cfmd_allocator::MetadataAllocation);
            for (row,&mass) in &f.rows{key.clear();key.extend(shared.iter().map(|&(i,_)|row[i]));if let Some(rows)=index.get_mut(&key){rows.push((row,mass));}else{let mut rows=Vec::new_in(cfmd_allocator::MetadataAllocation);rows.push((row,mass));index.insert(key.clone(),rows);}}
            bound.extend(slots.iter().copied());layers.push(Layer{slots,shared,index});
        }
        struct Check{slots:Vec<usize>,support:BTreeSet<SparseKey1132>,scratch:SparseKey1132}
        let mut checks:Vec<Vec<Check>>=(0..layers.len()).map(|_|Vec::new()).collect();
        for f in boundary{
            let shared=Self::shared1186(&variables,&f.scope);if shared.is_empty(){continue;}
            let slots=shared.iter().map(|&(i,_)|i).collect::<Vec<_>>();
            let depth=slots.iter().map(|p|layers.iter().position(|l|l.slots.contains(p)).expect("boundary variable")).max().expect("boundary");
            checks[depth].push(Check{slots,support:f.support_on1186(&shared.iter().map(|&(_,i)|i).collect::<Vec<_>>()),scratch:Vec::with_capacity_in(shared.len(),cfmd_allocator::MetadataAllocation)});
        }
        fn visit(layers:&[Layer<'_>],checks:&mut [Vec<Check>],scratch:&mut [SparseKey1132],depth:usize,assignment:&mut [i64],mass:u128,selectors:&[usize],result:&mut SparseFactor1132,limit:usize)->Option<()>{
            let (key,rest)=scratch.split_first_mut().expect("bucket scratch depth");key.clear();
            if depth==layers.len(){key.extend(selectors.iter().map(|&i|assignment[i]));result.add(key,mass);return (result.rows.len()<=limit).then_some(());}
            let layer=&layers[depth];key.extend(layer.shared.iter().map(|&(_,p)|assignment[p]));
            if let Some(rows)=layer.index.get(key){for &(row,n) in rows{
                for (&slot,&word) in layer.slots.iter().zip(row.iter()){assignment[slot]=word;}
                if !checks[depth].iter_mut().all(|c|{c.scratch.clear();c.scratch.extend(c.slots.iter().map(|&p|assignment[p]));c.support.contains(&c.scratch)}){continue;}
                visit(layers,checks,rest,depth+1,assignment,tree_mul1131(mass,n),selectors,result,limit)?;
            }}Some(())
        }
        let mut scratch=layers.iter().map(|l|Vec::with_capacity_in(l.shared.len(),cfmd_allocator::MetadataAllocation)).collect::<Vec<_>>();scratch.push(Vec::with_capacity_in(selectors.len(),cfmd_allocator::MetadataAllocation));
        let mut result=Self{scope,rows:BTreeMap::new()};visit(&layers,&mut checks,&mut scratch,0,&mut vec![0;variables.len()],1,&selectors,&mut result,limit)?;Some(result)
    }
    fn condition1186(&self,variable:usize,value:i64)->Self{
        let Ok(column)=self.scope.binary_search(&variable)else{return self.clone();};
        let mut scope=self.scope.clone();scope.remove(column);let mut result=Self{scope,rows:BTreeMap::new()};
        for (row,&mass) in &self.rows{if row[column]==value{let mut key=row.clone();key.remove(column);result.add(&key,mass);}}result
    }
    // Bounded elimination and disjoint conditioning share the same sparse
    // factors. A blocked projection is not an empty fiber: split a real
    // separator and sum its disjoint restrictions without growing the cap.
    fn contract1186(mut factors:Vec<Self>,retain:Option<usize>,limit:usize)->Option<Self>{
        if factors.iter().any(|f|f.rows.is_empty()){return None;}
        let variables=factors.iter().flat_map(|f|f.scope.iter().copied()).max().map_or(0,|v|v+1);
        project_sparse1186(&mut factors,variables,retain,limit);
        if factors.iter().any(|f|f.rows.is_empty()){return None;}
        if factors.iter().any(|f|f.scope.iter().any(|v|Some(*v)!=retain)){
            if !Self::prune1186(&mut factors){return None;}
            project_sparse1186(&mut factors,variables,retain,limit);
            if factors.iter().any(|f|f.rows.is_empty()){return None;}
        }
        let pending=factors.iter().flat_map(|f|f.scope.iter().copied()).filter(|&v|Some(v)!=retain).collect::<BTreeSet<_>>();
        if !pending.is_empty(){
            let (variable,domain)=pending.into_iter().map(|v|{
                let mut domains=factors.iter().filter_map(|f|f.scope.binary_search(&v).ok().map(|i|(f,i))).map(|(f,i)|f.rows.keys().map(|k|k[i]).collect::<BTreeSet<_>>());
                let mut domain=domains.next().expect("active separator");for other in domains{domain.retain(|k|other.contains(k));}(v,domain)
            }).min_by_key(|(v,domain)|(domain.len(),*v)).expect("active separator");
            let mut result=Self{scope:retain.into_iter().collect(),rows:BTreeMap::new()};
            for value in domain{if let Some(part)=Self::contract1186(factors.iter().map(|f|f.condition1186(variable,value)).collect(),retain,limit){for (row,mass) in part.rows{result.add(&row,mass);}}}
            return (!result.rows.is_empty()).then_some(result);
        }
        let mut scalar=1;let mut output:Option<Self>=None;
        for f in factors{if f.scope.is_empty(){scalar=tree_mul1131(scalar,f.rows.values().copied().fold(0,tree_add1131));}
            else if let Some(out)=&mut output{out.rows.retain(|key,mass|if let Some(other)=f.rows.get(key){*mass=tree_mul1131(*mass,*other);true}else{false});}
            else{output=Some(f);}}
        let mut result=output.unwrap_or_else(||{let mut f=Self{scope:Vec::new(),rows:BTreeMap::new()};f.add(&Vec::new_in(cfmd_allocator::MetadataAllocation),1);f});
        if scalar==0||result.rows.is_empty(){return None;}
        for mass in result.rows.values_mut(){*mass=tree_mul1131(*mass,scalar);}Some(result)
    }
    fn multiply_bounded1181(self, right: Self, eliminate: Option<usize>,limit:usize) -> Option<Self> {
        let common = self
            .scope
            .iter()
            .enumerate()
            .filter_map(|(i, v)| right.scope.binary_search(v).ok().map(|j| (i, j)))
            .collect::<Vec<_>>();
        let mut scope = self
            .scope
            .iter()
            .chain(&right.scope)
            .copied()
            .collect::<Vec<_>>();
        scope.sort_unstable();
        scope.dedup();
        scope.retain(|v| Some(*v) != eliminate);
        let selectors = scope
            .iter()
            .map(|v| {
                self.scope
                    .binary_search(v)
                    .map(|i| (true, i))
                    .unwrap_or_else(|_| {
                        (false, right.scope.binary_search(v).expect("union variable"))
                    })
            })
            .collect::<Vec<_>>();
        let mut index = BTreeMap::<
            SparseKey1132,
            Vec<(&SparseKey1132, u128), cfmd_allocator::MetadataAllocation>,
        >::new();
        let mut key = Vec::with_capacity_in(common.len(), cfmd_allocator::MetadataAllocation);
        for (r, mass) in &right.rows {
            key.clear();
            key.extend(common.iter().map(|&(_, j)| r[j]));
            if let Some(entries) = index.get_mut(&key) {
                entries.push((r, *mass));
            } else {
                let mut entries = Vec::new_in(cfmd_allocator::MetadataAllocation);
                entries.push((r, *mass));
                index.insert(key.clone(), entries);
            }
        }
        let mut result = Self {
            scope,
            rows: BTreeMap::new(),
        };
        let mut output = Vec::with_capacity_in(selectors.len(), cfmd_allocator::MetadataAllocation);
        for (l, mass) in self.rows {
            key.clear();
            key.extend(common.iter().map(|&(i, _)| l[i]));
            if let Some(entries) = index.get(&key) {
                for &(r, other) in entries {
                    output.clear();
                    output.extend(
                        selectors
                            .iter()
                            .map(|&(left, i)| if left { l[i] } else { r[i] }),
                    );
                    result.add(&output, tree_mul1131(mass, other));
                    if result.rows.len()>limit{return None;}
                }
            }
        }
        Some(result)
    }
}

#[cfg(test)]
#[test]
fn cont1137_graph_fixed_variables_oracle(){
    let edges=vec![((0,0),(1,0)),((1,1),(2,0)),((2,1),(0,1)),((0,0),(0,2))];
    let projection=PayloadProductProjection1130{columns:vec![vec![0,1,2];3],output:vec![(0,0)],tree_edges:edges.clone(),predicates:vec![],branch_counts:vec![],structural:None};
    let graph=EqualityGraph1132::new(&projection).unwrap();
    let mut seed=1137u64;let mut draw=||{seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);seed>>32};
    for _ in 0..6000{
        let tables=(0..3).map(|_|{let mut t=TreeTable1131::scratch();let n=draw()%5;for _ in 0..n{let mut k=Vec::new_in(cfmd_allocator::NativeAllocation);k.extend((0..3).map(|_|(draw()%3) as i64-1));t.push((Arc::new(k),1+draw()%17));}t}).collect::<Vec<TreeTable1131>>();
        let mut expected=0;let mut support=BTreeSet::new();
        for (a,ma) in &tables[0]{for (b,mb) in &tables[1]{for (c,mc) in &tables[2]{let rows=[a,b,c];if edges.iter().all(|&((l,lc),(r,rc))|rows[l][lc]==rows[r][rc]){expected+=u128::from(*ma)*u128::from(*mb)*u128::from(*mc);support.insert(a[0]);}}}}
        let refs=tables.iter().collect::<Vec<_>>();assert_eq!(graph.count(&refs),expected);assert_eq!(graph.support1135(&refs,(0,0)).unwrap(),support);
    }
    println!("CONT1137_GRAPH_FIXED oracle=6000 count_and_support PASS");
}

#[cfg(test)]
#[test]
fn cont1141_prepared_subset_oracle(){
    let edges=vec![((0,0),(1,0)),((1,1),(2,0)),((2,1),(0,1)),((0,0),(0,2))];
    let projection=PayloadProductProjection1130{columns:vec![vec![0,1,2];3],output:vec![(0,0)],tree_edges:edges.clone(),predicates:vec![],branch_counts:vec![],structural:None};
    let mut seed=1141u64;let mut draw=||{seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);seed>>32};
    let mut checked=0;let mut fixed=0;let mut feasible=0;
    for case in 0..1200{
        let full=(0..3).map(|_|{let mut t=TreeTable1131::scratch();let n=1+draw()%5;let shared=(case%3) as i64;for j in 0..n{let mut k=Vec::new_in(cfmd_allocator::NativeAllocation);k.extend((0..3).map(|_|if j==0||case%4==0{shared}else{(draw()%3) as i64}));t.push((Arc::new(k),1+draw()%7));}t}).collect::<Vec<TreeTable1131>>();
        let mut graph=EqualityGraph1132::new(&projection).unwrap();graph.prepare1141(&full.iter().collect::<Vec<_>>());fixed+=graph.fixed1141.iter().filter(|v|v.is_some()).count();
        for variant in 0..8{
            let subset=full.iter().map(|table|{let mut t=TreeTable1131::scratch();for (k,m) in table{if variant==0||draw()%3!=0{t.push((Arc::clone(k),if variant==0{*m}else{1+draw()%m}));}}t}).collect::<Vec<TreeTable1131>>();
            let mut expected=0;let mut support=BTreeSet::new();
            for (a,ma) in &subset[0]{for (b,mb) in &subset[1]{for (c,mc) in &subset[2]{let rows=[a,b,c];if edges.iter().all(|&((l,lc),(r,rc))|rows[l][lc]==rows[r][rc]){expected+=u128::from(*ma)*u128::from(*mb)*u128::from(*mc);support.insert(a[0]);}}}}
            let refs=subset.iter().collect::<Vec<_>>();assert_eq!(graph.count(&refs),expected);let compiled=refs.iter().enumerate().map(|(i,t)|CensusFactor1181::compile(&graph,i,t)).collect::<Vec<_>>();assert_eq!(graph.count_census1181(&compiled.iter().collect::<Vec<_>>()),expected);let mut iter=compiled.into_iter();let left=iter.next().unwrap();let axes=iter.map(|f|vec![Some(f)]).collect::<Vec<_>>();let axis_refs=axes.iter().map(Vec::as_slice).collect::<Vec<_>>();let plan=CensusBoundary1182::new(&graph,&left,&axis_refs,&[&[0],&[0]]);assert_eq!(plan.count(&graph,&[0,0]),expected);assert_eq!(graph.support1135(&refs,(0,0)).unwrap(),support);checked+=1;feasible+=usize::from(expected!=0);
        }
    }
    assert!(fixed>0&&feasible>0);println!("CONT1141_PREPARED_ORACLE checked={checked} fixed={fixed} feasible={feasible}");
}

#[cfg(test)]
#[test]
fn cont1182_cohort_boundary_oracle(){
    let edges=vec![((0,0),(1,0)),((1,1),(2,0)),((2,1),(0,1))];
    let projection=PayloadProductProjection1130{columns:vec![vec![0,1];3],output:vec![(0,0)],tree_edges:edges.clone(),predicates:vec![],branch_counts:vec![],structural:None};
    let mut seed=1182u64;let mut draw=||{seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);seed>>32};
    let mut checked=0;let mut projected=0;let mut residual=0;
    for _ in 0..300{
        let mut table=||{let mut t=TreeTable1131::scratch();for _ in 0..(draw()%5){let mut k=Vec::new_in(cfmd_allocator::NativeAllocation);k.extend((0..2).map(|_|(draw()%3) as i64));t.push((Arc::new(k),1+draw()%5));}t};
        let left=table();let right=(0..4).map(|_|table()).collect::<Vec<_>>();let last=(0..3).map(|_|table()).collect::<Vec<_>>();
        let mut graph=EqualityGraph1132::new(&projection).unwrap();
        let union=|ts:&[TreeTable1131]|{let mut out=TreeTable1131::scratch();out.extend(ts.iter().flatten().map(|(k,n)|(Arc::clone(k),*n)));out};
        graph.prepare1141(&[&left,&union(&right),&union(&last)]);
        let first=CensusFactor1181::compile(&graph,0,&left);
        let r=right.iter().map(|t|Some(CensusFactor1181::compile(&graph,1,t))).collect::<Vec<_>>();let l=last.iter().map(|t|Some(CensusFactor1181::compile(&graph,2,t))).collect::<Vec<_>>();
        let plan=CensusBoundary1182::new(&graph,&first,&[&r,&l],&[&[0,1,2,3],&[0,1,2]]);projected+=usize::from(plan.projected);residual+=usize::from(!plan.projected);
        for i in 0..4{for j in 0..3{
            let mut expected=0u128;for (a,ma) in &left{for (b,mb) in &right[i]{for (c,mc) in &last[j]{if a[0]==b[0]&&b[1]==c[0]&&c[1]==a[1]{expected+=u128::from(*ma)*u128::from(*mb)*u128::from(*mc);}}}}
            assert_eq!(plan.count(&graph,&[i,j]),expected);
            let state=CensusCofactor1182::new(&plan,&graph).restrict(0,i).restrict(1,j);assert_eq!(state.count(&graph),expected);
            checked+=1;
        }}
    }
    assert!(projected>0);println!("CONT1182_BOUNDARY_ORACLE checked={checked} projected={projected} residual={residual} PASS");
}

#[cfg(test)]
#[test]
fn cont1186_bounded_contraction_oracle(){
    let n=16i64;let mut factors=Vec::new();
    let weight=|x:i64,y:i64|1+((x+2*y)%3) as u128;
    for i in 0..4{for j in i+1..4{let mut f=SparseFactor1132{scope:vec![i,j],rows:BTreeMap::new()};
        for x in 0..n{for y in 0..n{let mut key=Vec::new_in(cfmd_allocator::MetadataAllocation);key.extend([x,y]);f.add(&key,weight(x,y));}}factors.push(f);}}
    let limit=1+factors.iter().map(|f|f.rows.len()).sum::<usize>();
    let mut projected=factors.clone();assert_eq!(project_sparse1186(&mut projected,4,None,limit),0,"dense clique must condition");
    let mut expected=vec![0u128;n as usize];for a in 0..n{for b in 0..n{for c in 0..n{for d in 0..n{expected[a as usize]+=weight(a,b)*weight(a,c)*weight(a,d)*weight(b,c)*weight(b,d)*weight(c,d);}}}}
    let total=expected.iter().sum::<u128>();let scalar=SparseFactor1132::contract1186(factors.clone(),None,limit).unwrap();assert!(scalar.scope.is_empty());assert_eq!(scalar.rows.values().copied().collect::<Vec<_>>(),vec![total]);
    let marginal=SparseFactor1132::contract1186(factors,Some(0),limit).unwrap();assert_eq!(marginal.scope,vec![0]);assert_eq!(marginal.rows.values().copied().collect::<Vec<_>>(),expected);
    println!("CONT1186_BOUNDED_CLIQUE n={n} local_limit={limit} first_projection={} total={total} PASS",n*n*n);
}

#[cfg(test)]
#[test]
fn cont1187_fixed_subset_projection_oracle(){
    let factor=|scope:Vec<usize>,rows:Vec<(Vec<i64>,u128)>|{
        let mut out=SparseFactor1132{scope,rows:BTreeMap::new()};
        for (row,mass) in rows{let mut key=Vec::new_in(cfmd_allocator::MetadataAllocation);key.extend(row);out.add(&key,mass);}out
    };
    let lookup=|f:&SparseFactor1132,assignment:&[i64]|{let mut key=Vec::new_in(cfmd_allocator::MetadataAllocation);key.extend(f.scope.iter().map(|&v|assignment[v]));f.rows.get(&key).copied().unwrap_or(0)};
    let mut seed=1187u64;let mut draw=||{seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);seed>>32};
    let mut checked=0;
    for case in 0..400{
        let mut table=|scope:Vec<usize>|{
            let mut rows=Vec::new();for index in 0..3usize.pow(scope.len() as u32){let row=(0..scope.len()).map(|i|((index/3usize.pow(i as u32))%3) as i64).collect::<Vec<_>>();
                if draw()%4!=0&&!(case%2==0&&scope[0]==0&&scope.len()==2&&scope[1]==1&&row[0]!=1){rows.push((row,u128::from(1+draw()%7)));}}
            factor(scope,rows)
        };
        let inputs=vec![table(vec![0,1,2]),table(vec![0,1]),table(vec![0,2]),table(vec![0]),table(vec![1,2])];
        let mut projected=inputs.clone();let limit=1+inputs.iter().map(|f|f.rows.len()).sum::<usize>();
        project_sparse1186(&mut projected,1,None,limit);
        for a in 0..3i64{for b in 0..3i64{
            let expected=(0..3).map(|v|inputs.iter().fold(1,|m,f|tree_mul1131(m,lookup(f,&[v,a,b])))).fold(0,tree_add1131);
            let got=if projected.iter().any(|f|f.rows.is_empty()){0}else{assert!(projected.iter().all(|f|f.scope.iter().all(|&v|v!=0)));projected.iter().fold(1,|m,f|tree_mul1131(m,lookup(f,&[0,a,b])))};
            assert_eq!(got,expected,"case={case}, boundary={a},{b}");checked+=1;
        }}
    }
    let n=4096i64;let inputs=vec![factor(vec![0,1],(0..n).map(|v|(vec![7,v],2)).collect()),factor(vec![0,2],(0..n).map(|v|(vec![7,v],3)).collect()),factor(vec![0],vec![(vec![7],5)])];
    let mut projected=inputs.clone();let limit=1+inputs.iter().map(|f|f.rows.len()).sum::<usize>();
    assert_eq!(project_sparse1186(&mut projected,1,None,limit),1);assert_eq!(projected.iter().map(|f|f.rows.len()).sum::<usize>(),8193);assert!(projected.iter().all(|f|f.scope.len()<=1));
    assert_eq!(SparseFactor1132::contract1186(inputs,None,limit).unwrap().rows.values().next().copied(),Some(30*(n as u128).pow(2)));
    println!("CONT1187_FIXED_SUBSET_ORACLE random={checked} N4096_joint={} retained_rows=8193 PASS",n*n);
}

#[cfg(test)]
#[test]
fn cont1210_conditional_support_n4096(){
    let projection=PayloadProductProjection1130{columns:vec![vec![0,1,2];2],output:vec![(0,1)],tree_edges:vec![((0,0),(1,0)),((0,2),(1,2))],predicates:vec![],branch_counts:vec![],structural:None};
    let graph=EqualityGraph1132::new(&projection).unwrap();
    let key=|a:i64,b:i64,c:i64|{let mut v=Vec::new_in(cfmd_allocator::NativeAllocation);v.extend([a,b,c]);Arc::new(v)};
    let n=4096usize;let table=TreeTable1131::support((0..n).map(|i|(key(1,i as i64,(n-1-i) as i64),2)),n);
    let TreeTable1131::Support(owner)=&table else{panic!("wide support")};
    let mut values=vec![None;graph.fixed1141.len()];for &(v,c) in &graph.bindings[0]{values[v]=Some(if c==0{1}else{2048});}
    let interval=graph.map_interval1210(0,&values,owner);assert_eq!(interval.len(),n);
    let candidate_count=match graph.matching_indexed1210(0,&values,&table){ConditionalRows1210::Posting{iter,..}=>iter.len(),_=>panic!("nonleading posting must be selected")};
    assert_eq!(candidate_count,1);
    let actual=graph.matching_indexed1210(0,&values,&table).map(|(i,k,m)|(i,k[1],*m)).collect::<Vec<_>>();assert_eq!(actual,vec![(2047,2047,2)]);
    let mut right=TreeTable1131::scratch();right.push((key(1,0,2048),3));assert_eq!(graph.count(&[&table,&right]),6);assert_eq!(exact_fiber_count1179(&graph,&[&table,&right]).unwrap(),kernel_exact::ExactNatural::from_u64(6));
    let before=cfmd_allocator::PersistentAllocation::snapshot();let mut next=table.clone();next.change_support(&key(1,2047,2048),1);let after=cfmd_allocator::PersistentAllocation::snapshot();
    let TreeTable1131::Support(changed)=&next else{panic!()};assert!(Arc::ptr_eq(owner.postings.as_ref().unwrap(),changed.postings.as_ref().unwrap()));assert_eq!(graph.count(&[&next,&right]),9);
    let patch_before=cfmd_allocator::PersistentAllocation::snapshot();next.change_support(&key(1,2047,2048),-3);next.change_support(&key(1,n as i64,2048),5);let patch_after=cfmd_allocator::PersistentAllocation::snapshot();
    assert_eq!(graph.count(&[&next,&right]),15);assert_eq!(graph.count(&[&table,&right]),6);
    let mut rebuilt=TreeTable1131::scratch();rebuilt.extend(next.iter().map(|(k,m)|(Arc::clone(k),*m)));assert_eq!(next,rebuilt);
    assert_eq!(graph.matching_indexed1210(0,&values,&next).map(|(i,k,m)|(i,k[1],*m)).collect::<Vec<_>>(),vec![(n-1,n as i64,5)]);
    let TreeTable1131::Support(changed)=&next else{panic!()};let old_index=owner.postings.as_ref().unwrap()[1].posting(2048).unwrap();let new_index=changed.postings.as_ref().unwrap()[1].posting(2048).unwrap();
    let shared=old_index.shared_structural_node_count_with(new_index);let pages=new_index.structural_node_count();assert!(shared*10>pages*9);
    let first=graph.matching_indexed1210(0,&values,&rebuilt).next().unwrap();assert_eq!(first.0,n-1);
    println!("CONT1210_CONDITIONAL n={n} prefix_candidates={} indexed_candidates={candidate_count} index_shared={shared}/{pages} weight_requested={} membership_requested={} PASS",interval.len(),after.requested_bytes-before.requested_bytes,patch_after.requested_bytes-patch_before.requested_bytes);
}

#[cfg(test)]
#[test]
fn cont1210_conditional_finite(){
    let edges=vec![((0,0),(1,0)),((0,2),(1,2)),((0,2),(2,0)),((2,1),(1,1)),((0,2),(0,3))];
    let projection=PayloadProductProjection1130{columns:vec![vec![0,1,2,3];3],output:vec![(0,1)],tree_edges:edges.clone(),predicates:vec![],branch_counts:vec![],structural:None};
    let graph=EqualityGraph1132::new(&projection).unwrap();let mut seed=1210u64;let mut draw=||{seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);seed>>32};
    let mut checks=0;
    for _ in 0..300{
        let mut maps=Vec::new();for axis in 0..3{let n=if axis==0{160}else{5};let mut map=BTreeMap::new();for i in 0..n{let mut key=Vec::new_in(cfmd_allocator::NativeAllocation);key.extend([(draw()%3) as i64,i as i64,(draw()%4) as i64,(draw()%4) as i64]);map.insert(Arc::new(key),1+draw()%7);}maps.push(map);}
        let tables=maps.iter().map(|map|TreeTable1131::support(map.iter().map(|(k,n)|(Arc::clone(k),*n)),map.len())).collect::<Vec<_>>();
        let refs=tables.iter().collect::<Vec<_>>();let mut expected=0u128;let mut support=BTreeSet::new();
        for (a,ma) in &maps[0]{for (b,mb) in &maps[1]{for (c,mc) in &maps[2]{let rows=[a,b,c];if edges.iter().all(|&((x,u),(y,v))|rows[x][u]==rows[y][v]){expected+=u128::from(*ma)*u128::from(*mb)*u128::from(*mc);support.insert(a[0]);}}}}
        assert_eq!(graph.count(&refs),expected);assert_eq!(graph.support1135(&refs,(0,0)).unwrap(),support);assert_eq!(exact_fiber_count1179(&graph,&refs).unwrap(),kernel_exact::ExactNatural::from_u128(expected));
        for axis in 0..3{let mut fixed=vec![None;graph.fixed1141.len()];for x in &mut fixed{if draw()%3==0{*x=Some((draw()%5) as i64);}}
            let expected=maps[axis].iter().enumerate().filter(|(_, (k,_))|graph.bindings[axis].iter().all(|&(v,c)|fixed[v].is_none_or(|x|x==k[c]))).map(|(i,(k,m))|(i,Arc::clone(k),*m)).collect::<Vec<_>>();
            let actual=graph.matching_indexed1210(axis,&fixed,&tables[axis]).map(|(i,k,m)|(i,Arc::clone(k),*m)).collect::<Vec<_>>();assert_eq!(actual,expected);checks+=1;
        }
        checks+=3;
    }
    // Promotion and demotion preserve the index and old snapshot semantics.
    let mut t=TreeTable1131::empty_support();let make=|i:i64|{let mut k=Vec::new_in(cfmd_allocator::NativeAllocation);k.extend([1,i,i,0]);Arc::new(k)};
    for i in 0..128{t.change_support(&make(i),1);}
    let pinned=t.clone();assert!(matches!(&t,TreeTable1131::Support(s) if s.postings.is_some()));
    for i in 0..65{t.change_support(&make(i),-1);}assert!(matches!(&t,TreeTable1131::Support(s) if s.postings.is_none()));assert_eq!(pinned.len(),128);
    for i in 128..193{t.change_support(&make(i),1);}assert!(matches!(&t,TreeTable1131::Support(s) if s.postings.is_some()));assert_eq!(t.len(),128);
    println!("CONT1210_FINITE checks={checks} promotion_demotion=1 PASS");
}

#[cfg(test)]
#[test]
fn cont1210_implicit_column_n4096(){
    let projection=PayloadProductProjection1130{columns:vec![vec![0,1,2];2],output:vec![(0,1)],tree_edges:vec![((0,0),(1,0)),((0,2),(1,2))],predicates:vec![],branch_counts:vec![],structural:None};let graph=EqualityGraph1132::new(&projection).unwrap();
    let key=|i:i64,c:i64|{let mut v=Vec::new_in(cfmd_allocator::NativeAllocation);v.extend([1,i,c]);Arc::new(v)};let n=4096usize;
    let before=cfmd_allocator::PersistentAllocation::snapshot();let mut t=TreeTable1131::support((0..n).map(|i|(key(i as i64,0),1)),n);let after=cfmd_allocator::PersistentAllocation::snapshot();
    let pinned=t.clone();let TreeTable1131::Support(owner)=&pinned else{panic!()};let column=&owner.postings.as_ref().unwrap()[1];assert!(matches!(column,ConditionalColumn1210::Implicit{word:0,exceptions} if exceptions.is_empty()));
    let values=|x:i64|{let mut values=vec![None;graph.fixed1141.len()];for &(v,c) in &graph.bindings[0]{values[v]=Some(if c==0{1}else{x});}values};
    let mut right=TreeTable1131::scratch();right.push((key(0,1),2));assert_eq!(graph.count(&[&t,&right]),0);
    let patch_before=cfmd_allocator::PersistentAllocation::snapshot();t.change_support(&key(100,0),-1);t.change_support(&key(100,1),1);let patch_after=cfmd_allocator::PersistentAllocation::snapshot();
    let fixed=values(1);assert_eq!(graph.matching_indexed1210(0,&fixed,&t).count(),1);assert_eq!(graph.count(&[&t,&right]),2);assert_eq!(graph.count(&[&pinned,&right]),0);
    for i in 0..=n/2{if i==100{continue;}t.change_support(&key(i as i64,0),-1);t.change_support(&key(i as i64,1),1);}
    let TreeTable1131::Support(changed)=&t else{panic!()};assert!(matches!(&changed.postings.as_ref().unwrap()[1],ConditionalColumn1210::Full(_)));assert_eq!(graph.count(&[&t,&right]),2*(n/2+1) as u128);assert_eq!(graph.matching_indexed1210(0,&values(0),&t).count(),n/2-1);
    let fixed=values(1);assert_eq!(graph.matching_indexed1210(0,&fixed,&pinned).count(),0);
    println!("CONT1210_IMPLICIT n={n} omitted={n} build_requested={} single_exception_patch={} promoted=1 PASS",after.requested_bytes-before.requested_bytes,patch_after.requested_bytes-patch_before.requested_bytes);
}

#[cfg(test)]
fn cont1211_factor(scope:Vec<usize>,rows:impl IntoIterator<Item=(Vec<i64>,u128)>)->SparseFactor1132{
    let mut factor=SparseFactor1132{scope,rows:BTreeMap::new()};
    for (words,mass) in rows{let mut key=Vec::with_capacity_in(words.len(),cfmd_allocator::MetadataAllocation);key.extend(words);factor.add(&key,mass);}
    factor
}
#[cfg(test)]
fn cont1211_state(graph:&EqualityGraph1132,factors:Vec<SparseFactor1132>,scalar:u128)->CensusCofactor1182{
    let limit=factors.iter().fold(1usize,|n,f|n.saturating_add(f.rows.len()));
    let mut state=CensusCofactor1182{scalar,factors:Vec::new(),variables:graph.fixed1141.len(),limit};
    for f in factors{state.append_message1211(Arc::new(CensusFactor1181::from_sparse(f)));}
    state.finish();state
}
#[cfg(test)]
#[test]
fn cont1211_vector_finite(){
    let projection=PayloadProductProjection1130{columns:vec![vec![0,1];2],output:vec![(0,1)],tree_edges:vec![((0,0),(1,0)),((0,1),(1,1))],predicates:vec![],branch_counts:vec![],structural:None};
    let graph=EqualityGraph1132::new(&projection).unwrap();assert_eq!(graph.fixed1141.len(),2);
    let mut seed=1211u64;let mut draw=||{seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);seed>>32};
    let mut checked=0;
    for _ in 0..180{
        let mut xy=[[0u128;4];4];let mut xi=[[0u128;5];4];let mut yi=[[0u128;5];4];let mut id=[0u128;5];
        for row in &mut xy{for w in row{*w=u128::from(draw()%5);}}
        for row in &mut xi{for w in row{*w=u128::from(draw()%5);}}
        for row in &mut yi{for w in row{*w=u128::from(draw()%5);}}
        for w in &mut id{*w=u128::from(draw()%4);}
        let fxy=cont1211_factor(vec![0,1],(0..4).flat_map(|x|(0..4).map(move|y|(vec![x as i64,y as i64],xy[x][y]))));
        let fxi=cont1211_factor(vec![0,2],(0..4).flat_map(|x|(0..5).map(move|i|(vec![x as i64,i as i64],xi[x][i]))));
        let fyi=cont1211_factor(vec![1,2],(0..4).flat_map(|y|(0..5).map(move|i|(vec![y as i64,i as i64],yi[y][i]))));
        let fi=cont1211_factor(vec![2],(0..5).map(|i|(vec![i as i64],id[i])));
        let scalar=1+u128::from(draw()%7);let factors=vec![fxy,fxi,fyi,fi];
        let state=cont1211_state(&graph,factors.clone(),scalar);
        let projected=CensusCofactor1182::from_sparse1184(factors,&graph,state.limit);
        let weights=state.weights1211(&graph,0,7);let pweights=projected.weights1211(&graph,0,7);
        for i in 0..7{
            let expected=if i>=5{0}else{(0..4).flat_map(|x|(0..4).map(move|y|xy[x][y]*xi[x][i]*yi[y][i]*id[i]*scalar)).sum()};
            assert_eq!(weights[i],expected);assert_eq!(tree_mul1131(pweights[i],scalar),expected);assert_eq!(state.restrict(0,i).count(&graph),expected);checked+=3;
        }
    }
    // Multiplicity of the same Arc is semantic, not a deduplicated factor.
    let f=Arc::new(CensusFactor1181::from_sparse(cont1211_factor(vec![2],[(vec![0],3),(vec![2],TREE_CAP1131)])));
    let state=CensusCofactor1182{scalar:2,factors:vec![Arc::clone(&f),f],variables:2,limit:5};
    assert_eq!(state.weights1211(&graph,0,4).as_slice(),[18,0,TREE_CAP1131,0]);
    let scalar=CensusCofactor1182{scalar:9,factors:vec![],variables:2,limit:1};assert_eq!(scalar.weights1211(&graph,0,3).as_slice(),[9;3]);
    println!("CONT1211_VECTOR_FINITE checks={checked} saturated_and_repeated_message=PASS");
}
#[cfg(test)]
#[test]
fn cont1211_indexed_cofactor_n4096(){
    let projection=PayloadProductProjection1130{columns:vec![vec![0,1];2],output:vec![(0,1)],tree_edges:vec![((0,0),(1,0)),((0,1),(1,1))],predicates:vec![],branch_counts:vec![],structural:None};
    let graph=EqualityGraph1132::new(&projection).unwrap();let n=4096usize;let v=graph.fixed1141.len();
    let selector=cont1211_factor(vec![v,v+1],(0..n).map(|i|(vec![i as i64,(n-1-i) as i64],(i%7+1) as u128)));
    let independent=cont1211_factor(vec![0,v+2],(0..n).map(|i|(vec![i as i64,i as i64],2)));
    let state=cont1211_state(&graph,vec![selector,independent],1);
    let message=state.factors.iter().find(|f|f.scope==[v,v+1]).unwrap();let untouched=state.factors.iter().find(|f|f.scope==[0,v+2]).unwrap();
    assert_eq!(message.rows_for1211(1,2048).len(),1);assert_eq!(message.rows_for1211(1,2048).collect::<Vec<_>>(),[2047]);
    let before=cfmd_allocator::KernelAllocationCensus::snapshot();let next=state.restrict(1,2048);let after=cfmd_allocator::KernelAllocationCensus::snapshot();
    assert!(next.factors.iter().any(|f|Arc::ptr_eq(f,untouched)));assert_eq!(message.rows.len(),n);
    let scalar=next.restrict(0,2047).restrict(2,1).count(&graph);assert_eq!(scalar,2*(2047%7+1));
    assert_eq!(next.restrict(0,0).restrict(2,1).count(&graph),0);assert_eq!(state.restrict(1,2047).restrict(0,2048).restrict(2,4095).count(&graph),2*(2048%7+1));
    assert!(after.native.requested_bytes-before.native.requested_bytes<4096);
    // Boundary and cofactor share the same immutable message, not duplicate rows.
    let boundary=CensusBoundary1182::from_sparse1183(vec![cont1211_factor(vec![v,v+1],(0..n).map(|i|(vec![i as i64,i as i64],1)))],v,2,n+1);
    let root=CensusCofactor1182::new(&boundary,&graph);assert!(Arc::ptr_eq(&boundary.factors[0],&root.factors[0]));
    println!("CONT1211_INDEXED n={n} candidates=1 unrelated_rows_shared={} native_requested={} metadata_requested={} PASS",untouched.rows.len(),after.native.requested_bytes-before.native.requested_bytes,after.metadata.requested_bytes-before.metadata.requested_bytes);
}
#[cfg(test)]
#[test]
fn cont1211_vector_residual_n4096(){
    let projection=PayloadProductProjection1130{columns:vec![vec![0,1];2],output:vec![(0,1)],tree_edges:vec![((0,0),(1,0)),((0,1),(1,1))],predicates:vec![],branch_counts:vec![],structural:None};
    let graph=EqualityGraph1132::new(&projection).unwrap();let n=4096usize;
    let factors=vec![cont1211_factor(vec![0,2],(0..n).map(|i|(vec![i as i64,(n-1-i) as i64],(i%7+1) as u128))),cont1211_factor(vec![0,1],(0..n).map(|i|(vec![i as i64,(i%31) as i64],2))),cont1211_factor(vec![1],(0..31).map(|i|(vec![i as i64],(i+1) as u128)))];
    let state=cont1211_state(&graph,factors,3);let before=cfmd_allocator::KernelAllocationCensus::snapshot();let start=std::time::Instant::now();let weights=state.weights1211(&graph,0,n+1);let batch_ms=start.elapsed().as_secs_f64()*1000.;let after=cfmd_allocator::KernelAllocationCensus::snapshot();
    assert_eq!(weights[n],0);for (i,&w) in weights[..n].iter().enumerate(){let x=n-1-i;assert_eq!(w,6*(x%7+1) as u128*(x%31+1) as u128);}
    let start=std::time::Instant::now();for i in [0,1,7,31,1024,2048,4095]{assert_eq!(weights[i],state.restrict(0,i).count(&graph));}let sample_ms=start.elapsed().as_secs_f64()*1000.;
    println!("CONT1211_VECTOR_RESIDUAL n={n} output={} batch_ms={batch_ms:.3} seven_point_ms={sample_ms:.3} native_requested={} metadata_requested={} PASS",weights.len(),after.native.requested_bytes-before.native.requested_bytes,after.metadata.requested_bytes-before.metadata.requested_bytes);
}
#[cfg(test)]
#[test]
fn cont1211_role_vector_finite(){
    let edges=vec![((0,0),(1,0)),((1,1),(2,0)),((2,1),(0,1))];
    let projection=PayloadProductProjection1130{columns:vec![vec![0,1];3],output:vec![(0,1)],tree_edges:edges.clone(),predicates:vec![],branch_counts:vec![],structural:None};
    let mut seed=121103u64;let mut draw=||{seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);seed>>32};let mut checked=0;
    for _ in 0..100{
        let maps=(0..3).map(|_|{let mut m=BTreeMap::new();for _ in 0..10{let mut key=Vec::new_in(cfmd_allocator::NativeAllocation);key.extend([(draw()%4) as i64,(draw()%4) as i64]);m.insert(Arc::new(key),1+draw()%5);}m}).collect::<Vec<_>>();
        let tables=maps.iter().map(|m|TreeTable1131::support(m.iter().map(|(k,n)|(Arc::clone(k),*n)),m.len())).collect::<Vec<_>>();let refs=tables.iter().collect::<Vec<_>>();
        let mut topology=TreeTopology1131::new(&projection).unwrap();assert!(!topology.tree);topology.graph.prepare1141(&refs);
        let within=topology.count(&refs);for axis in 0..3{
            let weights=TreeRank1131::histogram_weights1183(&topology,&refs,axis,&tables[axis],within);
            let mut expected=vec![0u128;tables[axis].len()];
            for (ia,(a,ma)) in tables[0].iter().enumerate(){for (ib,(b,mb)) in tables[1].iter().enumerate(){for (ic,(c,mc)) in tables[2].iter().enumerate(){let keys=[a,b,c];if edges.iter().all(|&((x,u),(y,v))|keys[x][u]==keys[y][v]){let ns=[*ma,*mb,*mc];let ids=[ia,ib,ic];expected[ids[axis]]+=ns.iter().enumerate().filter(|(i,_)|*i!=axis).map(|(_,n)|u128::from(*n)).product::<u128>();}}}}
            assert_eq!(weights.as_slice(),expected.as_slice());assert_eq!(weights.iter().zip(tables[axis].iter()).map(|(&w,(_,m))|w*u128::from(*m)).sum::<u128>(),within);checked+=weights.len();
        }
    }
    println!("CONT1211_ROLE_VECTOR checks={checked} PASS");
}
