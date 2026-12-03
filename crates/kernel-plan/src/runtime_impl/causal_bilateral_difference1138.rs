/// A local class signature retains the ordered left equality keys and the
/// unordered right key histogram. Payload values not used by an equality
/// cannot affect cancellation. Equal signatures share one local-rank cutoff.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct RankLocalSignature1138 {
    sequence: Vec<usize,cfmd_allocator::NativeAllocation>,
    right: Vec<(usize,u64),cfmd_allocator::NativeAllocation>,
}
#[derive(Debug)]
struct RankLocalAxis1138 {
    coordinates: Vec<(i64,usize),cfmd_allocator::NativeAllocation>,
    representatives: Vec<(i64,TreeKey1131),cfmd_allocator::NativeAllocation>,
    alphabet: Vec<i64,cfmd_allocator::NativeAllocation>,
}
impl RankLocalAxis1138 {
    fn new(left:&PayloadRole1130,columns:&[(usize,usize)],right:Option<(&StructuralProbeCounts1135<'_>,usize)>,left_keys:&BTreeSet<usize>,right_keys:&BTreeSet<usize>)->Result<Self,kernel_query::RelQueryError>{
        type LocalValues=Vec<i64,cfmd_allocator::NativeAllocation>;
        let mut groups=BTreeMap::<LocalValues,PayloadPositions1130>::new();
        for (p,row) in left.rows.iter().enumerate(){
            // A hidden role can be inactive inside an active Union, AntiJoin
            // or nested Difference. Its unit belongs to the ordered local
            // signature; only output-bearing roles require a live value.
            if row.class[0]==0&&!columns.is_empty(){continue;}
            let mut key=Vec::with_capacity_in(columns.len(),cfmd_allocator::NativeAllocation);
            key.extend(columns.iter().map(|&(_,c)|row.class[c]));
            groups.entry(key).or_insert_with(||Vec::new_in(cfmd_allocator::NativeAllocation)).push(p);
        }
        let mut left_ids=BTreeMap::<LocalValues,usize>::new();let mut right_ids=BTreeMap::<LocalValues,usize>::new();
        let intern=|ids:&mut BTreeMap<LocalValues,usize>,values:&[i64],cols:&BTreeSet<usize>|{
            let mut key=Vec::with_capacity_in(cols.len(),cfmd_allocator::NativeAllocation);key.extend(cols.iter().map(|&c|values[c]));let next=ids.len();*ids.entry(key).or_insert(next)
        };
        let mut signatures=BTreeMap::<RankLocalSignature1138,i64>::new();
        let mut coordinates=Vec::with_capacity_in(left.rows.len(),cfmd_allocator::NativeAllocation);coordinates.resize(left.rows.len(),(0,0));
        let mut representatives=Vec::new_in(cfmd_allocator::NativeAllocation);
        let mut alphabet=Vec::new_in(cfmd_allocator::NativeAllocation);
        for (key,positions) in groups{
            let mut histogram=BTreeMap::<usize,u64>::new();
            if let Some((probe,axis))=right{
                if let Some(table)=probe.groups[axis].get(&key){for (k,n) in table{if k[0]==0{continue;}let id=intern(&mut right_ids,k,right_keys);let mass=histogram.entry(id).or_default();*mass=mass.checked_add(*n).ok_or_else(invalid_key_product1127)?;}}
            }else{histogram.insert(0,1);}
            let mut sequence=Vec::with_capacity_in(positions.len(),cfmd_allocator::NativeAllocation);sequence.extend(positions.iter().map(|&p|intern(&mut left_ids,&left.rows[p].class,left_keys)));
            let mut right=Vec::with_capacity_in(histogram.len(),cfmd_allocator::NativeAllocation);right.extend(histogram);
            let present=!right.is_empty();let signature=RankLocalSignature1138{sequence,right};
            let id=if let Some(&id)=signatures.get(&signature){id}else{
                let id=i64::try_from(signatures.len()+1).map_err(|_|invalid_key_product1127())?;
                signatures.insert(signature,id);alphabet.push(id);
                if present{representatives.push((id,Arc::new(key)));}id
            };
            for (rank,&p) in positions.iter().enumerate(){coordinates[p]=(id,rank);}
        }
        Ok(Self{coordinates,representatives,alphabet})
    }
}
/// Intern the observable ancestor set of each alphabet value.  Equal sets
/// have identical transitions from every state of this layer.  The original
/// projected value is retained on the physical/derived axis, not in the
/// equality graph used by the quotient.  At most log(alphabet) nodes per key.
#[derive(Debug)]
struct LookupAlphabet1139 {
    ids:Vec<i64,cfmd_allocator::NativeAllocation>,
    nodes:Vec<Vec<i64,cfmd_allocator::NativeAllocation>>,
}
impl LookupAlphabet1139 {
    fn new(symbols:&[i64],transitions:&[[i64;3]])->Result<Self,kernel_query::RelQueryError>{
        let base=rank_cut_base1136(symbols.len().max(1))?;
        let used=transitions.iter().map(|t|t[1]).collect::<BTreeSet<_>>();
        let mut unique=BTreeMap::<Vec<i64,cfmd_allocator::NativeAllocation>,i64>::new();
        let mut ids=Vec::with_capacity_in(symbols.len(),cfmd_allocator::NativeAllocation);
        let mut nodes=Vec::new();
        for bin in 0..symbols.len(){
            let mut signature=Vec::new_in(cfmd_allocator::NativeAllocation);let mut node=base+bin;
            while node!=0{if used.contains(&(node as i64)){signature.push(node as i64);}node/=2;}
            if signature.is_empty(){return Err(invalid_key_product1127());}
            let id=if let Some(&id)=unique.get(&signature){id}else{
                let id=i64::try_from(nodes.len()+1).map_err(|_|invalid_key_product1127())?;
                unique.insert(signature.clone(),id);nodes.push(signature);id
            };
            ids.push(id);
        }
        Ok(Self{ids,nodes})
    }
}

/// An unmatched right output partition is a finite deterministic lookup
/// from projected values to its local equality-key histogram signature.
#[derive(Debug)]
struct RankRightLookup1138 {
    axis:usize,
    representatives:Vec<(i64,TreeKey1131),cfmd_allocator::NativeAllocation>,
    alphabet:Vec<i64,cfmd_allocator::NativeAllocation>,
    trie:RankSparseGeometry1137,
    symbols:Vec<LookupAlphabet1139>,
}
impl RankRightLookup1138 {
    fn new(axis:usize,cut:&StructuralDifference1136,left:&[Arc<PayloadRole1130>],rc:&StructuralProbeCounts1135<'_>,keys:&BTreeSet<usize>)->Result<Self,kernel_query::RelQueryError>{
        let symbols=rc.bindings[axis].iter().map(|&(i,_)|{
            let (r,c)=cut.left_output[i];let mut values=Vec::new_in(cfmd_allocator::NativeAllocation);
            values.extend(left[r-cut.left_start].classes.keys().filter(|k|k[0]==1).map(|k|k[c]));values.sort_unstable();values.dedup();values
        }).collect::<Vec<_>>();
        type LocalValues=Vec<i64,cfmd_allocator::NativeAllocation>;
        let mut ids=BTreeMap::<LocalValues,usize>::new();let mut signatures=BTreeMap::<Vec<(usize,u64),cfmd_allocator::NativeAllocation>,i64>::new();
        let mut entries=Vec::new_in(cfmd_allocator::NativeAllocation);let mut representatives=Vec::new_in(cfmd_allocator::NativeAllocation);let mut alphabet=Vec::new_in(cfmd_allocator::NativeAllocation);alphabet.push(0);
        for (key,table) in &rc.groups[axis]{
            if !key.iter().zip(&symbols).all(|(v,a)|a.binary_search(v).is_ok()){continue;}
            let mut histogram=BTreeMap::<usize,u64>::new();
            for (values,n) in table {if values[0]==0{continue;}let mut k=Vec::with_capacity_in(keys.len(),cfmd_allocator::NativeAllocation);k.extend(keys.iter().map(|&c|values[c]));let next=ids.len();let id=*ids.entry(k).or_insert(next);let mass=histogram.entry(id).or_default();*mass=mass.checked_add(*n).ok_or_else(invalid_key_product1127)?;}
            if histogram.is_empty(){continue;}
            let mut signature=Vec::with_capacity_in(histogram.len(),cfmd_allocator::NativeAllocation);signature.extend(histogram);
            let key=Arc::new(key.clone());let id=if let Some(&id)=signatures.get(&signature){id}else{let id=i64::try_from(signatures.len()+1).map_err(|_|invalid_key_product1127())?;signatures.insert(signature,id);representatives.push((id,Arc::clone(&key)));alphabet.push(id);id};
            entries.push((key,id));
        }
        let trie=RankSparseGeometry1137::from_labels1138(symbols,&entries)?;
        let symbols=trie.symbols.iter().zip(&trie.transitions).map(|(a,t)|LookupAlphabet1139::new(a,t)).collect::<Result<Vec<_>,_>>()?;
        Ok(Self{axis,representatives,alphabet,trie,symbols})
    }
}
/// Lift the representative table of each observable local signature, not
/// the Cartesian product of representatives. A right lookup may observe a
/// different concrete projected tuple from the left representative.
type RankSignatureChoices1183<'a> = Option<(usize,&'a [(i64,TreeKey1131)])>;
impl StructuralProbeCounts1135<'_>{
    fn exact_rank_boundary1229(&self,choices:&[RankSignatureChoices1183<'_>],signature:&[i64])->Result<kernel_exact::ExactNatural,kernel_query::RelQueryError>{
        let mut tables=Vec::with_capacity(self.bindings.len());
        for (role,columns) in self.bindings.iter().enumerate(){
            let table=if columns.is_empty(){Some(&self.probe.tables[role])}
            else if let Some((axis,reps))=choices[role]{
                let id=*signature.get(axis).ok_or_else(invalid_key_product1127)?;
                let (_,key)=reps.get(reps.binary_search_by_key(&id,|(id,_)|*id).map_err(|_|invalid_key_product1127())?).ok_or_else(invalid_key_product1127)?;
                self.groups[role].get(key.as_ref())
            }else{
                let mut key=Vec::with_capacity_in(columns.len(),cfmd_allocator::NativeAllocation);key.resize(columns.len(),0);
                self.groups[role].get(&key)
            };
            let Some(table)=table else{return Ok(kernel_exact::ExactNatural::zero())};tables.push(table);
        }
        exact_fiber_count1179(&self.probe.graph,&tables)
    }
    fn rank_boundary1183(&self,choices:&[RankSignatureChoices1183<'_>],axes:usize)->CensusBoundary1182{
        let graph=&self.probe.graph;let variables=graph.fixed1141.len();
        let mut factors=Vec::with_capacity(self.bindings.len());let mut limit=1usize;
        let empty=TreeTable1131::scratch();
        for (role,columns) in self.bindings.iter().enumerate(){
            let factor=if columns.is_empty(){CensusFactor1181::compile_sparse1183(graph,role,&self.probe.tables[role])}
            else if let Some((axis,reps))=choices[role]{
                let mut scope=graph.scopes[role].iter().copied().filter(|&v|graph.fixed1141[v].is_none()).collect::<Vec<_>>();
                let multiple=reps.len()>1;if multiple{scope.push(variables+axis);}
                let mut lifted=SparseFactor1132{scope,rows:BTreeMap::new()};
                for (id,key) in reps{
                    let table=self.groups[role].get(key.as_ref()).unwrap_or(&empty);
                    let f=CensusFactor1181::compile_sparse1183(graph,role,table);
                    for (mut key,mass) in f.rows{if multiple{key.push(*id);}lifted.add(&key,mass);}
                }
                lifted
            }else{
                let mut key=Vec::with_capacity_in(columns.len(),cfmd_allocator::NativeAllocation);key.resize(columns.len(),0);
                CensusFactor1181::compile_sparse1183(graph,role,self.groups[role].get(&key).unwrap_or(&empty))
            };
            limit=limit.saturating_add(factor.rows.len());factors.push(factor);
        }
        CensusBoundary1182::from_sparse1183(factors,variables,axes,limit)
    }
}
#[derive(Default)]
struct RankBilateralWork1183{choices:usize,leaves:usize}
impl RankCutGeometry1136 {
    fn bilateral1138(cut:&StructuralDifference1136,left:&[Arc<PayloadRole1130>],lc:&StructuralProbeCounts1135<'_>,rc:&StructuralProbeCounts1135<'_>)->Result<Self,kernel_query::RelQueryError>{
        let mut work=RankBilateralWork1183::default();
        let result=Self::bilateral_boundary1183(cut,left,lc,rc,&mut work);
        if std::env::var_os("CFMD_TREE_CENSUS").is_some_and(|v|v=="1"){eprintln!("CONT1183_BILATERAL choices={} leaves={}",work.choices,work.leaves);}
        result
    }
    fn bilateral_boundary1183(cut:&StructuralDifference1136,left:&[Arc<PayloadRole1130>],lc:&StructuralProbeCounts1135<'_>,rc:&StructuralProbeCounts1135<'_>,work:&mut RankBilateralWork1183)->Result<Self,kernel_query::RelQueryError>{
        let _phase=cfmd_allocator::AllocationPhase::start("rank_difference1183_boundary");
        let mapping=cut.aligned_roles1138();
        let keys=|start:usize,n:usize,edges:&[((usize,usize),(usize,usize))]|{
            let mut columns=vec![BTreeSet::from([0]);n];for &(l,r) in edges{for (i,c) in [l,r]{columns[i-start].insert(c);}}columns
        };
        let left_keys=keys(cut.left_start,left.len(),&cut.left_edges);
        let right_keys=keys(cut.right_start,rc.groups.len(),&cut.right_edges);
        let empty=BTreeSet::new();
        let local=cut.live_left.iter().map(|&source|{let i=source-cut.left_start;RankLocalAxis1138::new(&left[i],&lc.bindings[i],mapping[i].map(|r|(rc,r)),&left_keys[i],mapping[i].map_or(&empty,|r|&right_keys[r]))}).collect::<Result<Vec<_>,_>>()?;
        let lookups=cut.unpaired_roles1138().into_iter().map(|r|RankRightLookup1138::new(r,cut,left,rc,&right_keys[r])).collect::<Result<Vec<_>,_>>()?;
        let mut classes=Vec::new_in(cfmd_allocator::NativeAllocation);
        let mut cuts=(0..local.len()).map(|_|Vec::new_in(cfmd_allocator::NativeAllocation)).collect::<Vec<_>>();
        let mut left_class=vec![0;cut.left_output.len()];let mut signature=Vec::new_in(cfmd_allocator::NativeAllocation);
        let mut source=vec![None;lc.bindings.len()];let mut opposite=vec![None;rc.bindings.len()];
        for (axis,&role) in cut.live_left.iter().enumerate(){let role=role-cut.left_start;let reps=local[axis].representatives.as_slice();source[role]=Some((axis,reps));if let Some(r)=mapping[role]{opposite[r]=Some((axis,reps));}}
        for (i,lookup) in lookups.iter().enumerate(){opposite[lookup.axis]=Some((local.len()+i,lookup.representatives.as_slice()));}
        let domains=local.iter().map(|a|a.representatives.as_slice()).chain(lookups.iter().map(|a|a.representatives.as_slice())).map(|reps|{
            let mut ids=reps.iter().map(|(id,_)|*id as usize).collect::<Vec<_>>();ids.sort_unstable();ids
        }).collect::<Vec<_>>();
        struct Build<'a,'p>{cut:&'a StructuralDifference1136,local:&'a[RankLocalAxis1138],left:&'a[Arc<PayloadRole1130>],lc:&'a StructuralProbeCounts1135<'p>,rc:&'a StructuralProbeCounts1135<'p>,classes:&'a mut Vec<RankCutClass1136,cfmd_allocator::NativeAllocation>,cuts:&'a mut [PayloadPositions1130],domains:&'a[Vec<usize>],right_choices:&'a[RankSignatureChoices1183<'a>],work:&'a mut RankBilateralWork1183}
        impl Build<'_,'_>{
            fn visit(&mut self,i:usize,left_class:&mut [i64],signature:&mut Vec<i64,cfmd_allocator::NativeAllocation>,source:&CensusCofactor1182,opposite:&CensusCofactor1182)->Result<(),kernel_query::RelQueryError>{
                if source.scalar==0||opposite.scalar==0{return Ok(());}
                if let Some(domain)=self.domains.get(i){
                    let candidates=if source.candidate_cost1183(i)<=opposite.candidate_cost1183(i){source.candidates(i,domain)}else{opposite.candidates(i,domain)};
                    for id in candidates{
                        self.work.choices+=1;
                        let s=source.restrict(i,id);let o=opposite.restrict(i,id);
                        if s.scalar==0||o.scalar==0{continue;}
                        if i<self.local.len(){
                            let source=self.cut.live_left[i]-self.cut.left_start;
                            let reps=&self.local[i].representatives;let (_,representative)=&reps[reps.binary_search_by_key(&(id as i64),|(k,_)|*k).map_err(|_|invalid_key_product1127())?];
                            for (&(column,_),&value) in self.lc.bindings[source].iter().zip(representative.iter()){left_class[column]=value;}
                        }
                        signature.push(id as i64);self.visit(i+1,left_class,signature,&s,&o)?;signature.pop();
                    }
                    return Ok(());
                }
                self.work.leaves+=1;
                let a=source.count(&self.lc.probe.graph);if a==0{return Ok(());}let b=opposite.count(&self.rc.probe.graph);if b==0{return Ok(());}
                let (a,b,exact)=rank_masses1229(a,b,false,||self.lc.class_count1179(left_class),||self.rc.exact_rank_boundary1229(self.right_choices,signature))?;
                if b>=a{self.classes.push(RankCutClass1136{values:Arc::new(signature.clone()),cutoff:None,survives:false});return Ok(());}
                let all=self.lc.select_rank1179(self.left,left_class,b,exact)?;
                let mut cutoff=Vec::with_capacity_in(self.cut.live_left.len(),cfmd_allocator::NativeAllocation);cutoff.extend(self.cut.live_left.iter().map(|&r|all[r-self.cut.left_start]));
                for (i,p) in cutoff.iter_mut().enumerate(){let (id,rank)=self.local[i].coordinates[*p];if id!=signature[i]{return Err(invalid_key_product1127());}*p=rank;if rank>0{self.cuts[i].push(rank);}self.cuts[i].push(rank.checked_add(1).ok_or_else(invalid_key_product1127)?);}
                self.classes.push(RankCutClass1136{values:Arc::new(signature.clone()),cutoff:Some(cutoff),survives:true});Ok(())
            }
        }
        if domains.iter().all(|d|!d.is_empty()){
            let sp=lc.rank_boundary1183(&source,domains.len());let op=rc.rank_boundary1183(&opposite,domains.len());
            let s=CensusCofactor1182::new(&sp,&lc.probe.graph);let o=CensusCofactor1182::new(&op,&rc.probe.graph);
            Build{cut,local:&local,left,lc,rc,classes:&mut classes,cuts:&mut cuts,domains:&domains,right_choices:&opposite,work}.visit(0,&mut left_class,&mut signature,&s,&o)?;
        }
        let mut neutral=Vec::with_capacity_in(local.len(),cfmd_allocator::NativeAllocation);
        for (i,&source) in cut.live_left.iter().enumerate(){let role=&left[source-cut.left_start];cuts[i].sort_unstable();cuts[i].dedup();let mut units=role.rows.iter().enumerate().filter(|(_,r)|r.class[0]==0).map(|(p,_)|p);let p=units.next().ok_or_else(invalid_key_product1127)?;if units.next().is_some(){return Err(invalid_key_product1127());}neutral.push(local[i].coordinates[p].1);}
        let sparse=RankSparseGeometry1137::from_alphabets(local.iter().map(|a|a.alphabet.clone()).chain(lookups.iter().map(|a|a.alphabet.clone())).collect(),&classes)?;
        Ok(Self{classes,cuts,neutral,sparse:Some(sparse),local:Some(local),lookups,support1207:None})
    }
}

#[cfg(test)]
#[test]
fn cont1138_bilateral_signature_oracle(){
    fn role(rows:&[(i64,i64)])->Arc<PayloadRole1130>{
        let mut result=PayloadRole1130::default();for (slot,&(p,k)) in rows.iter().enumerate(){let mut values=Vec::new_in(cfmd_allocator::NativeAllocation);values.extend([1,p,k]);result.push(PayloadHandle1130{slot,generation:1},values);}
        let mut values=Vec::new_in(cfmd_allocator::NativeAllocation);values.extend([0,0,0]);result.push_interned(1,None,Arc::new(values));result.finish(false);Arc::new(result)
    }
    fn cut(hidden:bool,unaligned:bool)->StructuralDifference1136{
        let n=if hidden{3}else{2};
        let edges=|start:usize,len:usize|(start+1..start+len).flat_map(|r|[((start,0),(r,0)),((start,2),(r,2))]).collect();
        StructuralDifference1136{left_start:0,live_left:(0..n).collect(),right_start:n,end:n+2,left_gate:(0,0),right_gate:(n,0),left_output:if unaligned{vec![(0,1),(n-1,1),(0,2)]}else{vec![(0,1),(n-1,1)]},right_output:if unaligned{vec![(n+1,1),(n,1),(n,2)]}else{vec![(n+1,1),(n,1)]},left_edges:edges(0,n),right_edges:edges(n,2),shared_support1179:None}
    }
    fn verify(cut:&StructuralDifference1136,rows:&[Vec<(i64,i64)>])->(usize,usize){
        let roles=rows.iter().map(|r|role(r)).collect::<Vec<_>>();let geometry=RankCutGeometry1136::new(cut,&roles).unwrap();let local=geometry.local.as_ref().unwrap();
        let value=|(p,k):(i64,i64),c:usize|if c==1{p}else{k};
        let mut right=BTreeMap::<Vec<i64>,usize>::new();for &a in &rows[cut.right_start]{for &b in &rows[cut.right_start+1]{if a.1==b.1{let class=cut.right_output.iter().map(|&(r,c)|value(if r==cut.right_start{a}else{b},c)).collect();*right.entry(class).or_default()+=1;}}}
        let mut checked=0;let mut expected=0;let mut seen=BTreeMap::<Vec<i64>,usize>::new();let mut positions=vec![0;cut.right_start];
        loop{
            if positions.iter().enumerate().all(|(i,&p)|rows[i][p].1==rows[0][positions[0]].1){
                let class=cut.left_output.iter().map(|&(r,c)|value(rows[r][positions[r]],c)).collect::<Vec<_>>();let count=seen.entry(class.clone()).or_default();let survives=*count>=right.get(&class).copied().unwrap_or(0);*count+=1;
                let mut signatures=positions.iter().enumerate().map(|(i,&p)|local[i].coordinates[p].0).collect::<Vec<_>>();
                for lookup in &geometry.lookups{
                    let mut state=1;let values=cut.right_output.iter().enumerate().filter(|(_,o)|o.0==cut.right_start+lookup.axis).map(|(i,_)|class[i]);
                    for (col,v) in values.enumerate(){let alphabet=&lookup.trie.symbols[col];let base=rank_cut_base1136(alphabet.len()).unwrap();let mut node=base+alphabet.binary_search(&v).unwrap();let mut found=None;while node!=0{for &[from,n,to] in &lookup.trie.transitions[col]{if from==state&&n==node as i64{assert!(found.replace(to).is_none());}}node/=2;}state=found.unwrap();}signatures.push(state);
                }
                let ranks=positions.iter().enumerate().map(|(i,&p)|local[i].coordinates[p].1).collect::<Vec<_>>();
                let actual=geometry.classes.iter().find(|c|c.values.as_slice()==signatures).is_none_or(|c|c.survives&&c.cutoff.as_ref().is_none_or(|bound|ranks.as_slice()>=bound.as_slice()));
                assert_eq!(actual,survives,"rows={rows:?} positions={positions:?} signatures={signatures:?} ranks={ranks:?}");checked+=1;expected+=usize::from(survives);
            }
            let mut carry=true;for (i,p) in positions.iter_mut().enumerate().rev(){*p+=1;if *p<rows[i].len(){carry=false;break;}*p=0;}if carry{break;}
        }
        (checked,expected)
    }
    let mut seed=0x9a19_1138_1a1a_u64;let mut checked=0;let mut survived=0;
    for (hidden,unaligned) in [(false,false),(true,false),(false,true),(true,true)]{let cut=cut(hidden,unaligned);for _ in 0..1000{let rows=(0..cut.end).map(|_|{seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);let n=1+(seed>>32)%5;(0..n).map(|_|{seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);let a=(seed>>32)%3;seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);(a as i64-1,((seed>>32)%3) as i64)}).collect::<Vec<_>>()}).collect::<Vec<_>>();let (a,b)=verify(&cut,&rows);checked+=a;survived+=b;}}
    let cut=cut(false,false);let left=(0..4096).map(|i|(i,0)).collect::<Vec<_>>();let right=(0..2048).map(|i|(i,0)).collect::<Vec<_>>();let roles=[role(&left),role(&left),role(&right),role(&right)];let geometry=RankCutGeometry1136::new(&cut,&roles).unwrap();assert_eq!(geometry.classes.len(),1);assert!(geometry.classes.iter().all(|c|!c.survives));let axes=geometry.local.as_ref().unwrap();assert!(axes.iter().all(|a|a.alphabet.len()==2&&a.representatives.len()==1));
    println!("CONT1138_SIGNATURE_ORACLE scenarios=4000 checked={checked} survived={survived} large_classes=16777216 exception_classes=4194304 signatures=1");
}

#[cfg(test)]
#[test]
fn cont1139_lookup_quotient_oracle(){
    let alphabet=|n:usize|{let mut v=Vec::new_in(cfmd_allocator::NativeAllocation);v.extend(0..n as i64);v};
    let key=|v:&[i64]|Arc::new({let mut k=Vec::new_in(cfmd_allocator::NativeAllocation);k.extend_from_slice(v);k});
    let check=|g:&RankSparseGeometry1137,alphabets:&[LookupAlphabet1139],values:&[i64]|{
        let mut state=1;
        for (i,v) in values.iter().enumerate(){let bin=g.symbols[i].binary_search(v).unwrap();let id=alphabets[i].ids[bin];let nodes=&alphabets[i].nodes[id as usize-1];let mut next=None;
            for &[s,n,t] in &g.transitions[i]{if s==state&&nodes.contains(&n){assert!(next.replace(t).is_none());}}state=next.unwrap();}
        state
    };
    let mut checked=0;
    let mut seed=1139u64;
    for _ in 0..1000{
        let mut entries=Vec::new();let mut oracle=BTreeMap::new();for a in 0..5{for b in 0..7{for c in 0..3{seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);let label=((seed>>32)%4) as i64;if label!=0{let v=vec![a,b,c];entries.push((key(&v),label));oracle.insert(v,label);}}}}
        let g=RankSparseGeometry1137::from_labels1138(vec![alphabet(5),alphabet(7),alphabet(3)],&entries).unwrap();let q=g.symbols.iter().zip(&g.transitions).map(|(a,t)|LookupAlphabet1139::new(a,t).unwrap()).collect::<Vec<_>>();
        for a in 0..5{for b in 0..7{for c in 0..3{let v=vec![a,b,c];assert_eq!(check(&g,&q,&v),oracle.get(&v).copied().unwrap_or(0));checked+=1;}}}
    }
    let entries=(0..2048).map(|a|(key(&[a,0]),1)).collect::<Vec<_>>();
    let g=RankSparseGeometry1137::from_labels1138(vec![alphabet(4096),alphabet(1)],&entries).unwrap();let q=g.symbols.iter().zip(&g.transitions).map(|(a,t)|LookupAlphabet1139::new(a,t).unwrap()).collect::<Vec<_>>();
    assert_eq!(q[0].nodes.len(),2);assert_eq!(q[1].nodes.len(),1);assert_eq!(g.transitions.iter().map(Vec::len).sum::<usize>(),4);
    for i in 0..4096{assert_eq!(check(&g,&q,&[i,0]),i64::from(i<2048));}
    assert!(RankSparseGeometry1137::from_labels1138(vec![alphabet(1)],&[(key(&[0]),1),(key(&[0]),1)]).is_err());
    println!("CONT1139_LOOKUP oracle={checked} large_keys=4096 symbol_classes=2 transitions=4");
}

#[cfg(test)]
#[test]
fn cont1183_bilateral_diagonal_n4096(){
    fn role(n:usize,repeats:usize)->Arc<PayloadRole1130>{
        let mut result=PayloadRole1130::default();for key in 0..n{for repeat in 0..repeats{
            let mut values=Vec::new_in(cfmd_allocator::NativeAllocation);values.extend([1,key as i64,key as i64]);
            result.push(PayloadHandle1130{slot:key*repeats+repeat,generation:1},values);
        }}
        let mut values=Vec::new_in(cfmd_allocator::NativeAllocation);values.extend([0,0,0]);result.push_interned(1,None,Arc::new(values));result.finish(false);Arc::new(result)
    }
    let cut=StructuralDifference1136{left_start:0,live_left:vec![0,1],right_start:2,end:4,left_gate:(0,0),right_gate:(2,0),left_output:vec![(0,1),(1,1)],right_output:vec![(2,1),(3,1)],left_edges:vec![((0,0),(1,0)),((0,2),(1,2))],right_edges:vec![((2,0),(3,0)),((2,2),(3,2))],shared_support1179:None};
    for (n,repeats) in [(4096,1),(2048,2)]{
        let start=std::time::Instant::now();let roles=[role(n,repeats),role(n,repeats),role(n,1),role(n,1)];
        let l=StructuralProbe1135::new(&roles[..2],0,&cut.left_edges,cut.left_gate,&cut.left_output,None).unwrap();
        let r=StructuralProbe1135::new(&roles,2,&cut.right_edges,cut.right_gate,&cut.right_output,None).unwrap();
        let mut work=RankBilateralWork1183::default();let g=RankCutGeometry1136::bilateral_boundary1183(&cut,&roles[..2],&l.matching_counts(),&r.matching_counts(),&mut work).unwrap();
        assert_eq!(g.classes.len(),n);assert_eq!(work.leaves,n);assert!(work.choices<=2*n,"expanded diagonal: {}",work.choices);
        let local=g.local.as_ref().unwrap();
        let mut checked=0;for key in 0..n{
            let ids=[local[0].coordinates[key*repeats].0,local[1].coordinates[key*repeats].0];
            let class=&g.classes[g.classes.binary_search_by(|c|c.values.as_slice().cmp(&ids)).unwrap()];
            assert_eq!(class.survives,repeats>1);
            if repeats==1{assert!(class.cutoff.is_none());}else{assert_eq!(class.cutoff.as_deref(),Some(&[0,1][..]));}
            for i in 0..repeats{for j in 0..repeats{
                let ranks=[local[0].coordinates[key*repeats+i].1,local[1].coordinates[key*repeats+j].1];
                let actual=class.survives&&class.cutoff.as_ref().is_none_or(|b|ranks.as_slice()>=b.as_slice());assert_eq!(actual,i*repeats+j>=1);checked+=1;
            }}
        }
        println!("CONT1183_BILATERAL_DIAGONAL n={} repeats={repeats} potential={} choices={} leaves={} checked={checked} ms={:.3} PASS",n*repeats,n*n,work.choices,work.leaves,start.elapsed().as_secs_f64()*1000.);
    }
}
#[cfg(test)]
#[test]
fn cont1229_bilateral_saturated(){
    let split=12;let end=24;
    for unaligned in [false,true]{
        let cut=StructuralDifference1136{left_start:0,right_start:split,end,live_left:(0..split).collect(),left_gate:(0,0),right_gate:(split,0),left_output:if unaligned{vec![(0,1),(0,2),(1,1)]}else{vec![(0,1),(1,1)]},right_output:if unaligned{vec![(split,1),(split+1,2),(split,2)]}else{vec![(split,1),(split+1,1)]},left_edges:(1..split).map(|i|((0,0),(i,0))).collect(),right_edges:(split+1..end).map(|i|((split,0),(i,0))).collect(),shared_support1179:None};
        assert!(cut.bilateral_signatures1138());
        let mut roles=vec![rank_role1207([[1,7,0,0]]),rank_role1207(std::iter::repeat_n([1,9,0,0],64))];
        roles.extend((2..split).map(|_|rank_role1207(std::iter::repeat_n([1,0,0,0],64))));
        roles.push(rank_role1207([[1,7,if unaligned{9}else{0},0]]));
        roles.push(rank_role1207(std::iter::repeat_n([1,if unaligned{0}else{9},0,0],64)));
        roles.extend((split+2..end).map(|_|rank_role1207(std::iter::repeat_n([1,0,0,0],64))));
        for n in [64,63,65]{
            roles[end-1]=rank_role1207(std::iter::repeat_n([1,0,0,0],n));
            let g=RankCutGeometry1136::new_full1207(&cut,&roles).unwrap();
            let local=g.local.as_ref().unwrap();
            let live=local.iter().map(|a|a.coordinates[0].0).collect::<Vec<_>>();
            let c=g.classes.iter().find(|c|c.values.starts_with(&live)).expect("active signature");
            assert_eq!(c.survives,n==63,"unaligned={unaligned} n={n}");
            if n==63{let mut expected=vec![0;split];expected[1]=63;assert_eq!(c.cutoff.as_deref(),Some(expected.as_slice()));}
            else{assert!(c.cutoff.is_none());}
        }
        println!("CONT1229_BILATERAL_SATURATED unaligned={unaligned} PASS");
    }
}
