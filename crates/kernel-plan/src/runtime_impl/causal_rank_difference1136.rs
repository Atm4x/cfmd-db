/// Per-class suffix of a left product, backed by the original B1 axes.
#[derive(Debug,PartialEq,Eq)]
struct RankCutClass1136 {
    values: TreeKey1131,
    cutoff: Option<PayloadPositions1130>,
    survives: bool,
}
#[derive(Debug)]
struct RankCutGeometry1136 {
    classes: Vec<RankCutClass1136,cfmd_allocator::NativeAllocation>,
    cuts: Vec<PayloadPositions1130>,
    neutral: PayloadPositions1130,
    sparse: Option<RankSparseGeometry1137>,
    local: Option<Vec<RankLocalAxis1138>>,
    lookups: Vec<RankRightLookup1138>,
    support1207: Option<Arc<RankCutSupport1207>>,
}
#[derive(Default)]
struct StructuralBuild1136 {
    rank_cuts: BTreeMap<usize,Arc<RankCutGeometry1136>>,
    local_rank_cuts1208: BTreeMap<usize,Arc<RankCutSupport1207>>,
    top_k1178: BTreeMap<usize,TopKSelection1178>,
    witness_cuts1170: BTreeMap<usize,Vec<WitnessTuple1170,cfmd_allocator::NativeAllocation>>,
    aligned_cuts1145: BTreeMap<usize,Arc<AlignedBilateral1145>>,
}
include!("causal_aligned_bilateral1145.rs");
include!("causal_rank_support1207.rs");
include!("causal_rank_local1208.rs");
include!("causal_rank_fiber1209.rs");
impl StructuralBuild1136 {
    fn aligned1145(&mut self,cut:&StructuralDifference1136,prior:&[Arc<PayloadRole1130>])->Result<Arc<AlignedBilateral1145>,kernel_query::RelQueryError>{
        if let Some(g)=self.aligned_cuts1145.get(&cut.end){return Ok(Arc::clone(g));}
        let g=Arc::new(AlignedBilateral1145::new(cut,prior)?);self.aligned_cuts1145.insert(cut.end,Arc::clone(&g));Ok(g)
    }
    fn geometry(&mut self,cut:&StructuralDifference1136,prior:&[Arc<PayloadRole1130>])->Result<Arc<RankCutGeometry1136>,kernel_query::RelQueryError>{
        if let Some(g)=self.rank_cuts.get(&cut.end){return Ok(Arc::clone(g));}
        let g=Arc::new(RankCutGeometry1136::new(cut,prior)?);
        self.rank_cuts.insert(cut.end,Arc::clone(&g));Ok(g)
    }
}
impl StructuralProbeCounts1135<'_> {
    fn count_rank1179(&self,tables:&[&TreeTable1131],exact:bool)->Result<kernel_exact::ExactNatural,kernel_query::RelQueryError>{
        count_rank_tables1207(&self.probe.graph,tables,exact)
    }
    fn class_count1179(&self,class:&[i64])->Result<kernel_exact::ExactNatural,kernel_query::RelQueryError>{
        match self.matching_tables(class){Some(tables)=>self.count_rank1179(&tables,true),None=>Ok(kernel_exact::ExactNatural::zero())}
    }
    fn select_rank1179(&self,roles:&[Arc<PayloadRole1130>],class:&[i64],rank:kernel_exact::ExactNatural,exact:bool)->Result<PayloadPositions1130,kernel_query::RelQueryError>{
        let full=self.matching_tables(class).ok_or_else(invalid_key_product1127)?;
        select_rank_tables1207(&self.probe.graph,roles,full,rank,exact)
    }
}
/// A capped mass determines the FIFO cut unless both sides reach the cap.
/// Then contract the same conditioned tables over exact natural numbers.
fn rank_masses1229(a:u128,b:u128,force_exact:bool,
    left:impl FnOnce()->Result<kernel_exact::ExactNatural,kernel_query::RelQueryError>,
    right:impl FnOnce()->Result<kernel_exact::ExactNatural,kernel_query::RelQueryError>,
)->Result<(kernel_exact::ExactNatural,kernel_exact::ExactNatural,bool),kernel_query::RelQueryError>{
    let exact=force_exact||a==TREE_CAP1131&&b==TREE_CAP1131;
    if exact{Ok((left()?,right()?,true))}else{Ok((kernel_exact::ExactNatural::from_u128(a),kernel_exact::ExactNatural::from_u128(b),false))}
}
fn count_rank_tables1207(graph:&EqualityGraph1132,tables:&[&TreeTable1131],exact:bool)->Result<kernel_exact::ExactNatural,kernel_query::RelQueryError>{
    if exact{exact_fiber_count1179(graph,tables)}else{Ok(kernel_exact::ExactNatural::from_u128(graph.count(tables)))}
}
fn select_rank_tables1207(graph:&EqualityGraph1132,roles:&[Arc<PayloadRole1130>],full:Vec<&TreeTable1131>,mut rank:kernel_exact::ExactNatural,exact:bool)->Result<PayloadPositions1130,kernel_query::RelQueryError>{
        if full.len()!=roles.len()||rank>=count_rank_tables1207(graph,&full,exact)?{return Err(invalid_key_product1127());}
        let mut fixed:Vec<TreeTable1131>=Vec::with_capacity(roles.len());
        let mut selected=Vec::with_capacity_in(roles.len(),cfmd_allocator::NativeAllocation);
        let mut assignment=EqualityAssignments1140::new(graph);
        assignment.propagate(&full,None).ok_or_else(invalid_key_product1127)?;
        for (i,role) in roles.iter().enumerate(){
            let mut only=None;
            for (key,_) in graph.matching1210(i,&assignment.values,full[i]){
                let positions=role.positions(&role.classes[key]);
                if positions.len()!=1||only.is_some(){only=None;break;}
                only=positions.get(0);
            }
            let p=if let Some(p)=only{p}else{
                let before=|bound:usize|{
                    let mut prefix=TreeTable1131::scratch();
                    for (key,_) in graph.matching1210(i,&assignment.values,full[i]){
                        let n=role.positions(&role.classes[key]).before(bound);if n!=0{prefix.push((Arc::clone(key),n as u64));}
                    }
                    let mut tables=full.clone();for (j,t) in fixed.iter().enumerate(){tables[j]=t;}tables[i]=&prefix;
                    count_rank_tables1207(graph,&tables,exact)
                };
                let mut lo=1;let mut hi=role.rows.len();if hi==0{return Err(invalid_key_product1127());}
                while lo<hi{let mid=lo+(hi-lo)/2;if before(mid)?>rank{hi=mid;}else{lo=mid+1;}}
                let p=lo-1;if !rank.checked_sub_assign(&before(p)?){return Err(invalid_key_product1127());}p
            };
            let row=&role.rows[p];
            if !full[i].iter().any(|(k,_)|*k==row.class){return Err(invalid_key_product1127());}
            assignment.fix(i,&row.class).ok_or_else(invalid_key_product1127)?;
            assignment.propagate(&full,None).ok_or_else(invalid_key_product1127)?;
            let mut table=TreeTable1131::scratch();table.push((Arc::clone(&row.class),1));fixed.push(table);selected.push(p);
        }
        if !rank.is_zero()||!count_rank_tables1207(graph,&fixed.iter().collect::<Vec<_>>(),exact)?.is_one(){return Err(invalid_key_product1127());}
        Ok(selected)
    }

impl RankCutGeometry1136 {
    fn new(cut:&StructuralDifference1136,prior:&[Arc<PayloadRole1130>])->Result<Self,kernel_query::RelQueryError>{
        if RankCutSupport1207::admitted(cut){return RankCutSupport1207::build(cut,prior)?.render(cut,prior);}
        Self::new_full1207(cut,prior)
    }
    fn new_full1207(cut:&StructuralDifference1136,prior:&[Arc<PayloadRole1130>])->Result<Self,kernel_query::RelQueryError>{
        let _phase=cfmd_allocator::AllocationPhase::start("rank_difference1136_geometry");
        let left=prior.get(cut.left_start..cut.right_start).ok_or_else(invalid_key_product1127)?;
        let split=cut.right_start-cut.left_start;
        let hidden=cut.shared_support1179.as_deref();
        let left_probe=StructuralProbe1135::new(&prior[..cut.right_start],cut.left_start,&cut.left_edges,cut.left_gate,&cut.left_output,hidden.map(|h|&h[..split]))?;
        let right_probe=StructuralProbe1135::new(&prior[..cut.end],cut.right_start,&cut.right_edges,cut.right_gate,&cut.right_output,hidden.map(|h|&h[split..]))?;
        let lc=left_probe.matching_counts();let rc=right_probe.matching_counts();
        if cut.bilateral_signatures1138(){return Self::bilateral1138(cut,left,&lc,&rc);}
        let sparse=cut.sparse_exceptions1137();
        let mut candidates=BTreeSet::new();
        if cut.left_output.is_empty(){
            candidates.insert(Vec::new_in(cfmd_allocator::NativeAllocation));
        }else if let Some(hidden)=&cut.shared_support1179{
            // Contract the shared semantic boundary, not the independent output
            // products. Only intersecting classes need cancellation exceptions.
            let mut edges=cut.left_edges.clone();edges.extend_from_slice(&cut.right_edges);
            edges.push((cut.left_gate,cut.right_gate));
            edges.extend(cut.left_output.iter().copied().zip(cut.right_output.iter().copied()));
            let support=ReductionCut1171{start:cut.left_start,end:cut.end,gate:cut.left_gate,edges,hidden:hidden.clone(),keys:cut.left_output.clone(),raw:Vec::new(),result:ReductionResult1174::Quotient};
            for witness in reduce_weights1178(&support,prior)?{
                let mut values=Vec::with_capacity_in(cut.left_output.len(),cfmd_allocator::NativeAllocation);
                for &(r,c) in &cut.left_output{values.push(witness.witness_row1194(prior,cut.left_start,r)?.class[c]);}
                candidates.insert(values);
            }
        }else{
            let candidate_output=if sparse{&cut.right_output}else{&cut.left_output};
            let origin=candidate_output.first().ok_or_else(invalid_key_product1127)?.0;
            let role=prior.get(origin).ok_or_else(invalid_key_product1127)?;
            for k in role.classes.keys().filter(|k|k[0]==1){
                let mut values=Vec::with_capacity_in(candidate_output.len(),cfmd_allocator::NativeAllocation);
                for &(r,c) in candidate_output{if r!=origin{return Err(invalid_key_product1127());}values.push(k[c]);}
                candidates.insert(values);
            }
        }
        let mut classes=Vec::new_in(cfmd_allocator::NativeAllocation);
        let mut cuts=(0..cut.live_left.len()).map(|_|Vec::new_in(cfmd_allocator::NativeAllocation)).collect::<Vec<_>>();
        for values in candidates {
            let shared=cut.shared_support1179.is_some();
            let (a,b)=if shared{(0,0)}else{(lc.count(&values),rc.count(&values))};
            let (a,b,exact)=rank_masses1229(a,b,shared,||lc.class_count1179(&values),||rc.class_count1179(&values))?;
            if a.is_zero()||sparse&&b.is_zero(){continue;}
            if b>=a{
                if sparse{classes.push(RankCutClass1136{values:Arc::new(values),cutoff:None,survives:false});}
                continue;
            }
            let cutoff=if b.is_zero(){None}else{
                let all=lc.select_rank1179(left,&values,b,exact)?;
                let mut live=Vec::with_capacity_in(cut.live_left.len(),cfmd_allocator::NativeAllocation);
                live.extend(cut.live_left.iter().map(|&r|all[r-cut.left_start]));Some(live)
            };
            if let Some(p)=&cutoff{for (i,&x) in p.iter().enumerate(){if x>0{cuts[i].push(x);}if x+1<left[cut.live_left[i]-cut.left_start].rows.len(){cuts[i].push(x+1);}}}
            classes.push(RankCutClass1136{values:Arc::new(values),cutoff,survives:true});
        }
        let mut neutral=Vec::with_capacity_in(cut.live_left.len(),cfmd_allocator::NativeAllocation);
        for (i,&source) in cut.live_left.iter().enumerate(){let role=&left[source-cut.left_start];cuts[i].sort_unstable();cuts[i].dedup();let mut units=role.rows.iter().enumerate().filter(|(_,r)|r.class[0]==0).map(|(p,_)|p);let p=units.next().ok_or_else(invalid_key_product1127)?;if units.next().is_some(){return Err(invalid_key_product1127());}neutral.push(p);}
        let sparse=if sparse{Some(RankSparseGeometry1137::new(cut,prior,&classes)?)}else{None};
        Ok(Self{classes,cuts,neutral,sparse,local:None,lookups:Vec::new(),support1207:None})
    }
    fn bin(&self,axis:usize,p:usize)->i64{self.cuts[axis].partition_point(|&cut|cut<=p) as i64}
    fn role(&self,spec:&StructuralRole1134,prior:&[Arc<PayloadRole1130>],atoms:&ProductAtoms1142)->Result<PayloadRole1130,kernel_query::RelQueryError>{
        let mut role=PayloadRoleBuilder1190::default();
        match &spec.kind{
            StructuralRoleKind1134::RankSlice{cut,source,..}=>{
                let axis=cut.live_left.binary_search(source).map_err(|_|invalid_key_product1127())?;
                let input=&prior[*source];let mut values=Vec::with_capacity_in(spec.width,cfmd_allocator::NativeAllocation);
                let annotations=if self.local.is_some(){cut.lookup_symbols1139().into_iter().filter(|(_,_,o)|o.0==*source).collect::<Vec<_>>()}else{Vec::new()};
                for (p,row) in input.rows.iter().enumerate(){values.clear();values.extend_from_slice(&row.class);
                    let rank=if let Some(local)=&self.local{let (signature,rank)=local[axis].coordinates[p];values.push(signature);rank}else{p};
                    for &(lookup,column,(_,c)) in &annotations{
                        let index=&self.lookups[lookup];
                        let id=if row.class[0]==0{0}else{let bin=index.trie.symbols[column].binary_search(&row.class[c]).map_err(|_|invalid_key_product1127())?;index.symbols[column].ids[bin]};
                        values.push(id);
                    }
                    values.push(self.bin(axis,rank));
                    if structural_keep1134(spec,&values,atoms)?{let class=role.intern(&values);role.push_interned(row.branch,row.handle,class);}
                }
            }
            StructuralRoleKind1134::RankClass{..}=>{
                let mut values=Vec::with_capacity_in(spec.width,cfmd_allocator::NativeAllocation);
                if self.sparse.is_some(){values.extend([1,0,0]);if structural_keep1134(spec,&values,atoms)?{role.push(None,values.clone());}}
                for (i,class) in self.classes.iter().enumerate(){if !class.survives{continue;}values.clear();values.extend([1,i64::try_from(i+1).map_err(|_|invalid_key_product1127())?,0]);if self.sparse.is_none(){values.extend_from_slice(&class.values);}if structural_keep1134(spec,&values,atoms)?{role.push(None,values.clone());}}
                if spec.optional{values.clear();values.resize(spec.width,0);role.push(None,values);}
            }
            StructuralRoleKind1134::RankSymbol{column,..}|StructuralRoleKind1134::RankLookupSymbol{column,..}=>{
                let sparse=match &spec.kind{StructuralRoleKind1134::RankLookupSymbol{lookup,..}=>&self.lookups[*lookup].trie,_=>self.sparse.as_ref().ok_or_else(invalid_key_product1127)?};
                let values=&sparse.symbols[*column];let base=rank_cut_base1136(values.len().max(1))?;
                let mut emit=|values:[i64;3]|{let mut class=Vec::with_capacity_in(3,cfmd_allocator::NativeAllocation);class.extend(values);role.push(None,class);};
                if let StructuralRoleKind1134::RankLookupSymbol{lookup,..}=&spec.kind{
                    for (i,nodes) in self.lookups[*lookup].symbols[*column].nodes.iter().enumerate(){for &node in nodes{emit([1,i as i64+1,node]);}}
                }else{
                    let used=sparse.transitions[*column].iter().map(|t|t[1]).collect::<BTreeSet<_>>();
                    for (bin,&v) in values.iter().enumerate(){let mut node=base+bin;while node!=0{if used.contains(&(node as i64)){emit([1,v,node as i64]);}node/=2;}}
                }
                if spec.optional{
                    // The whole-cut inactive tuple must match the actual
                    // local neutral signature, including hidden role units.
                    let neutral=if let StructuralRoleKind1134::RankSymbol{cut,..}=&spec.kind{
                        self.local.as_ref().and_then(|local|local.get(*column)).map_or(0,|axis|{
                            let source=cut.live_left[*column];
                            let p=prior[source].rows.iter().position(|r|r.class[0]==0).expect("certified neutral role");
                            axis.coordinates[p].0
                        })
                    }else{0};
                    emit([0,neutral,0]);
                }
            }
            StructuralRoleKind1134::RankTransition{column,..}|StructuralRoleKind1134::RankLookupTransition{column,..}=>{
                let sparse=match &spec.kind{StructuralRoleKind1134::RankLookupTransition{lookup,..}=>&self.lookups[*lookup].trie,_=>self.sparse.as_ref().ok_or_else(invalid_key_product1127)?};
                let mut emit=|values:[i64;4]|{let mut class=Vec::with_capacity_in(4,cfmd_allocator::NativeAllocation);class.extend(values);role.push(None,class);};
                for &[from,node,to] in &sparse.transitions[*column]{emit([1,from,node,to]);}
                if spec.optional{emit([0,0,0,0]);}
            }
            StructuralRoleKind1134::RankBin{axis,..}=>{
                let size=self.cuts[*axis].len()+1;
                let base=rank_cut_base1136(size)?;
                let mut emit=|values:[i64;3]|{let mut class=Vec::with_capacity_in(3,cfmd_allocator::NativeAllocation);class.extend(values);role.push(None,class);};
                for bin in 0..size{let mut node=base+bin;while node!=0{emit([1,bin as i64,node as i64]);node/=2;}}
                if spec.optional{emit([0,self.bin(*axis,self.neutral[*axis]),0]);}
            }
            StructuralRoleKind1134::RankGuard{axis,..}=>{
                let size=self.cuts[*axis].len()+1;
                let base=rank_cut_base1136(size)?;
                let mut emit=|values:[i64;5]|{let mut class=Vec::with_capacity_in(5,cfmd_allocator::NativeAllocation);class.extend(values);role.push(None,class);};
                if self.sparse.is_some(){if *axis!=0{emit([1,0,1,1,1]);}emit([1,0,1,0,1]);}
                for (i,class) in self.classes.iter().enumerate(){if !class.survives{continue;}let id=i64::try_from(i+1).map_err(|_|invalid_key_product1127())?;
                    if *axis!=0{emit([1,id,1,1,1]);}
                    if let Some(p)=&class.cutoff{
                        let bound=self.bin(*axis,p[*axis]) as usize;
                        emit([1,id,(base+bound) as i64,0,0]);
                        rank_cut_cover1136(base,bound+1,size,|node|emit([1,id,node as i64,0,1]));
                    }else{emit([1,id,1,0,1]);}
                }
                if spec.optional{emit([0,0,0,0,0]);}
            }
            _=>return Err(invalid_key_product1127()),
        }
        let mut role=role.finish(false);
        if let StructuralRoleKind1134::RankSlice{cut,..}|StructuralRoleKind1134::RankClass{cut}=&spec.kind{
            if prior.len()==cut.end{role.rank_cut1207=self.support1207.clone();}
        }
        Ok(role)
    }
}

/// Heap-numbered dyadic intervals. Every bin meets exactly one ancestor in a
/// disjoint cover, so factor multiplication preserves unit multiplicity.
fn rank_cut_base1136(size:usize)->Result<usize,kernel_query::RelQueryError>{
    let base=size.checked_next_power_of_two().ok_or_else(invalid_key_product1127)?;
    if base>i64::MAX as usize/2{return Err(invalid_key_product1127());}Ok(base)
}
fn rank_cut_cover1136(base:usize,start:usize,end:usize,mut visit:impl FnMut(usize)){
    let (mut l,mut r)=(base+start,base+end);
    while l<r{if l&1!=0{visit(l);l+=1;}if r&1!=0{r-=1;visit(r);}l/=2;r/=2;}
}
#[cfg(test)]
#[test]
fn cont1136_rank_dyadic_cover(){
    for size in 1..=96{let base=rank_cut_base1136(size).unwrap();for start in 0..=size{for end in start..=size{
        let mut nodes=BTreeSet::new();rank_cut_cover1136(base,start,end,|node|assert!(nodes.insert(node)));
        assert!(nodes.len()<=2*(base.ilog2() as usize+1));
        for bin in 0..size{let mut hits=0;let mut node=base+bin;while node!=0{hits+=usize::from(nodes.contains(&node));node/=2;}assert_eq!(hits,usize::from(start<=bin&&bin<end));}
    }}}
}

/// A sparse exception trie over the projected values. A failed prefix enters
/// the default state (0), which accepts the entire remaining left product.
/// Each complement is encoded as a disjoint dyadic cover of a local alphabet.
#[derive(Debug)]
struct RankSparseGeometry1137 {
    symbols: Vec<Vec<i64,cfmd_allocator::NativeAllocation>>,
    transitions: Vec<Vec<[i64;3],cfmd_allocator::NativeAllocation>>,
}
impl RankSparseGeometry1137 {
    fn new(cut:&StructuralDifference1136,prior:&[Arc<PayloadRole1130>],classes:&[RankCutClass1136])->Result<Self,kernel_query::RelQueryError>{
        let symbols=cut.left_output.iter().map(|&(r,c)|{
            let mut values=Vec::new_in(cfmd_allocator::NativeAllocation);
            values.extend(prior[r].classes.keys().filter(|k|k[0]==1).map(|k|k[c]));values.sort_unstable();values.dedup();values
        }).collect::<Vec<_>>();
        Self::from_alphabets(symbols,classes)
    }
    fn from_alphabets(symbols:Vec<Vec<i64,cfmd_allocator::NativeAllocation>>,classes:&[RankCutClass1136])->Result<Self,kernel_query::RelQueryError>{
        let entries=classes.iter().enumerate().map(|(i,c)|Ok((Arc::clone(&c.values),i64::try_from(i+1).map_err(|_|invalid_key_product1127())?))).collect::<Result<Vec<_>,kernel_query::RelQueryError>>()?;
        Self::from_labels1138(symbols,&entries)
    }
    fn from_labels1138(symbols:Vec<Vec<i64,cfmd_allocator::NativeAllocation>>,entries:&[(TreeKey1131,i64)])->Result<Self,kernel_query::RelQueryError>{
        if symbols.is_empty(){return Err(invalid_key_product1127());}
        type Run=(usize,usize,i64);
        struct Layer {
            base:usize,
            size:usize,
            states:BTreeMap<Vec<Run,cfmd_allocator::MetadataAllocation>,i64>,
            table:Vec<[i64;3],cfmd_allocator::NativeAllocation>,
        }
        impl Layer {
            fn intern(&mut self,runs:Vec<Run,cfmd_allocator::MetadataAllocation>)->Result<i64,kernel_query::RelQueryError>{
                if let Some(&id)=self.states.get(&runs){return Ok(id);}
                let id=i64::try_from(self.states.len()+1).map_err(|_|invalid_key_product1127())?;
                let mut end=0;
                for &(lo,hi,to) in &runs{
                    rank_cut_cover1136(self.base,end,lo,|node|self.table.push([id,node as i64,0]));
                    rank_cut_cover1136(self.base,lo,hi,|node|self.table.push([id,node as i64,to]));
                    end=hi;
                }
                rank_cut_cover1136(self.base,end,self.size,|node|self.table.push([id,node as i64,0]));
                self.states.insert(runs,id);Ok(id)
            }
        }
        // Intern the exact suffix function and coalesce its equal runs.
        fn build(layers:&mut [Layer],depth:usize,entries:&[(Vec<usize,cfmd_allocator::MetadataAllocation>,i64)])->Result<i64,kernel_query::RelQueryError>{
            let mut runs=Vec::<Run,cfmd_allocator::MetadataAllocation>::new_in(cfmd_allocator::MetadataAllocation);
            let mut i=0;
            while i<entries.len(){
                let bin=entries[i].0[depth];let end=i+entries[i..].partition_point(|(key,_)|key[depth]==bin);
                let to=if depth+1==layers.len(){if end!=i+1{return Err(invalid_key_product1127());}entries[i].1}else{build(layers,depth+1,&entries[i..end])?};
                if to!=0{if let Some(run)=runs.last_mut(){if run.1==bin&&run.2==to{run.1=bin+1;}else{runs.push((bin,bin+1,to));}}else{runs.push((bin,bin+1,to));}}
                i=end;
            }
            if depth!=0&&runs.is_empty(){return Ok(0);}
            layers[depth].intern(runs)
        }
        let mut layers=symbols.iter().enumerate().map(|(i,a)|{
            let mut table=Vec::new_in(cfmd_allocator::NativeAllocation);if i!=0{table.push([0,1,0]);}
            Ok(Layer{base:rank_cut_base1136(a.len().max(1))?,size:a.len(),states:BTreeMap::new(),table})
        }).collect::<Result<Vec<_>,kernel_query::RelQueryError>>()?;
        let mut ordered=Vec::with_capacity_in(entries.len(),cfmd_allocator::MetadataAllocation);
        for (key,id) in entries{
            if key.len()!=symbols.len(){return Err(invalid_key_product1127());}
            let mut bins=Vec::with_capacity_in(symbols.len(),cfmd_allocator::MetadataAllocation);
            for (a,v) in symbols.iter().zip(key.iter()){bins.push(a.binary_search(v).map_err(|_|invalid_key_product1127())?);}
            ordered.push((bins,*id));
        }
        ordered.sort_unstable_by(|a,b|a.0.cmp(&b.0));
        if ordered.windows(2).any(|w|w[0].0==w[1].0){return Err(invalid_key_product1127());}
        if build(&mut layers,0,&ordered)?!=1{return Err(invalid_key_product1127());}
        let transitions=layers.into_iter().map(|layer|layer.table).collect();
        Ok(Self{symbols,transitions})
    }
}

#[cfg(test)]
#[test]
fn cont1137_sparse_exception_trie_oracle(){
    let make=|classes:Vec<Vec<i64>>|classes.into_iter().map(|v|{let mut values=Vec::new_in(cfmd_allocator::NativeAllocation);values.extend(v);RankCutClass1136{values:Arc::new(values),cutoff:None,survives:false}}).collect::<Vec<_>>();
    let alphabet=|n:usize|{let mut v=Vec::new_in(cfmd_allocator::NativeAllocation);v.extend((0..n).map(|i|i as i64-4));v};
    let visit=|g:&RankSparseGeometry1137,values:&[i64]|{
        let mut state=1;
        for (col,v) in values.iter().enumerate(){let alphabet=&g.symbols[col];let base=rank_cut_base1136(alphabet.len()).unwrap();let bin=alphabet.binary_search(v).unwrap();
            let mut node=base+bin;let mut found=None;while node!=0{for &[from,n,to] in &g.transitions[col]{if from==state&&n==node as i64{assert!(found.replace(to).is_none());}}node/=2;}state=found.unwrap();
        }state
    };
    let mut checked=0;
    for mask in 0..512u64{let candidates=(0..9).filter(|i|mask&(1<<i)!=0).map(|i|vec![i/3-4,i%3-4]).collect::<Vec<_>>();let classes=make(candidates.clone());let g=RankSparseGeometry1137::from_alphabets(vec![alphabet(4),alphabet(4)],&classes).unwrap();
        for a in -4..0{for b in -4..0{let expected=candidates.iter().position(|v|v==&[a,b]).map_or(0,|i|i as i64+1);assert_eq!(visit(&g,&[a,b]),expected);checked+=1;}}
    }
    let candidates=(0..4096i64).map(|i|vec![i-4,4091-i]).collect::<Vec<_>>();let classes=make(candidates);
    let g=RankSparseGeometry1137::from_alphabets(vec![alphabet(4096),alphabet(4096)],&classes).unwrap();
    let entries=g.transitions.iter().map(Vec::len).sum::<usize>();assert!(entries<4096*32);
    for i in [0,1,1023,2048,4095]{assert_eq!(visit(&g,&[i-4,4091-i]),i+1);assert_eq!(visit(&g,&[i-4,4091-(i+1)%4096]),0);}
    println!("CONT1137_TRIE checked={checked} domain=16777216 exceptions=4096 transitions={entries}");
}

include!("causal_bilateral_difference1138.rs");

#[cfg(test)]
#[test]
fn cont1179_exact_wide_rank_and_support_budget(){
    let role=|n:usize,unique:bool|{
        let mut role=PayloadRole1130::default();for p in 0..n{let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.extend([1,if unique{p as i64+1}else{7}]);role.push(PayloadHandle1130{slot:p,generation:1},class);}
        let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.extend([0,0]);role.push_interned(1,None,Arc::new(class));role.finish(false);Arc::new(role)
    };
    let cut=|n:usize,width:usize|StructuralDifference1136{left_start:0,live_left:(0..n).collect(),right_start:n,end:2*n,left_gate:(0,0),right_gate:(n,0),left_output:(0..width).map(|i|(i,1)).collect(),right_output:(0..width).map(|i|(i+n,1)).collect(),left_edges:(1..n).map(|i|((0,0),(i,0))).collect(),right_edges:(1..n).map(|i|((n,0),(n+i,0))).collect(),shared_support1179:Some(vec![false;2*n])};
    let full=role(4096,false);let half=role(2048,false);let mut roles=vec![full;12];roles[11]=half;
    let geometry=RankCutGeometry1136::new(&cut(6,2),&roles).unwrap();assert_eq!(geometry.classes.len(),1);assert!(geometry.classes[0].survives);
    assert_eq!(geometry.classes[0].cutoff.as_ref().unwrap().as_slice(),[2048,0,0,0,0,0]);
    let dense=vec![role(16,true);6];assert!(RankCutGeometry1136::new(&cut(3,3),&dense).is_err());
    println!("CONT1179_RANK_WIDE left=2^72 right=2^71 cutoff=2048/0/0/0/0/0 dense_support=4096 rejected PASS");
}
