/// Factorized mixed-radix cancellation for two aligned projected partitions.
/// For local ranks (r1,r2), left multiplicity a2 and right multiplicities
/// (b1,b2), FIFO survival is r1*a2+r2 >= b1*b2. For fixed b1 and right
/// local rank signature the allowed r1 values form a suffix interval.
#[derive(Debug)]
struct AlignedBilateral1145 {
    left: Vec<(i64,i64),cfmd_allocator::NativeAllocation>,
    right: Vec<i64,cfmd_allocator::NativeAllocation>,
    frequencies: Vec<u64,cfmd_allocator::NativeAllocation>,
    signatures: Vec<(u64,u64,u64),cfmd_allocator::NativeAllocation>,
    rank_bound: usize,
    overlap: Option<BilateralOverlap1147>,
    right_overlap: PayloadPositions1130,
}
fn aligned_rank_threshold1145(b1:u64,a2:u64,b2:u64,r2:u64)->u128 {
    (u128::from(b1)*u128::from(b2)).saturating_sub(u128::from(r2)).div_ceil(u128::from(a2))
}
type BilateralKey1147=Vec<i64,cfmd_allocator::NativeAllocation>;

/// Sparse crossing frequency function on two local projected alphabets.
/// Every x has a disjoint dyadic partition of the y domain: explicit
/// positive points and interval covers for zero-frequency gaps. There is
/// no allocation or construction loop over the product of the alphabets.
#[derive(Debug)]
struct BilateralOverlap1147 {
    alphabets:[Vec<BilateralKey1147,cfmd_allocator::NativeAllocation>;2],
    frequencies:Vec<(usize,usize,u64),cfmd_allocator::NativeAllocation>,
    base:usize,
    columns:[Vec<(usize,usize)>;2],
}
impl BilateralOverlap1147 {
    fn project(class:&[i64],columns:&[(usize,usize)],right:bool)->BilateralKey1147{
        let mut key=Vec::with_capacity_in(columns.len(),cfmd_allocator::NativeAllocation);
        key.extend(columns.iter().map(|&(l,r)|class[if right{r}else{l}]));key
    }
    fn unique_projection(class:&[i64],columns:&[(usize,usize)],right:bool)->Option<BilateralKey1147>{
        let mut key=Vec::with_capacity_in(columns.len(),cfmd_allocator::NativeAllocation);
        let mut previous=None;
        for &(l,r) in columns{
            let value=class[if right{r}else{l}];
            if let Some((column,prior))=previous{if column==l{if value!=prior{return None;}continue;}}
            key.push(value);previous=Some((l,value));
        }
        Some(key)
    }
    fn new(cut:&StructuralDifference1136,prior:&[Arc<PayloadRole1130>],mixed:&[usize],local_x:&[usize])->Result<Self,kernel_query::RelQueryError>{
        let _phase=cfmd_allocator::AllocationPhase::start("bilateral1148_fused_overlap_geometry");
        let first=*mixed.first().ok_or_else(invalid_key_product1127)?;
        let columns=std::array::from_fn(|axis|{
            let mut c=cut.bilateral_columns1148(axis,first);c.dedup_by_key(|v|v.0);c
        });
        let alphabets=std::array::from_fn(|axis|{
            let mut a=Vec::new_in(cfmd_allocator::NativeAllocation);a.extend(prior[cut.left_start+axis].classes.keys().filter(|c|c[0]!=0).map(|class|Self::project(class,&columns[axis],false)));a.sort_unstable();a.dedup();a
        });
        let base=rank_cut_base1136(alphabets[1].len().max(1))?;
        let mut support=Vec::<(usize,usize,u64),_>::new_in(cfmd_allocator::NativeAllocation);
        for (factor,&mixed_axis) in mixed.iter().enumerate(){
            let projection=[cut.bilateral_columns1148(0,mixed_axis),cut.bilateral_columns1148(1,mixed_axis)];
            let mut points=Vec::new_in(cfmd_allocator::NativeAllocation);
            for (class,positions) in prior[mixed_axis].classes.iter().filter(|(c,_)|c[0]!=0){
                let Some(kx)=Self::unique_projection(class,&projection[0],true)else{continue;};
                let Some(ky)=Self::unique_projection(class,&projection[1],true)else{continue;};
                let Ok(x)=alphabets[0].binary_search(&kx)else{continue;};
                let Ok(y)=alphabets[1].binary_search(&ky)else{continue;};
                points.push((x+1,y,positions.len() as u64));
            }
            points.sort_unstable_by_key(|&(x,y,_)|(x,y));
            let mut next=Vec::new_in(cfmd_allocator::NativeAllocation);
            let mut old=0;
            for group in points.chunk_by(|a,b|(a.0,a.1)==(b.0,b.1)){
                let (x,y,_)=group[0];let count=group.iter().try_fold(0u64,|n,&(_,_,m)|n.checked_add(m)).ok_or_else(invalid_key_product1127)?;
                if factor==0{next.push((x,y,count));continue;}
                while old<support.len()&&(support[old].0,support[old].1)<(x,y){old+=1;}
                if old<support.len()&&(support[old].0,support[old].1)==(x,y){
                    next.push((x,y,count.checked_mul(support[old].2).ok_or_else(invalid_key_product1127)?));old+=1;
                }
            }
            support=next;
        }
        // A local x projection is a restriction of the common x key, so
        // multiply its frequency without expanding the crossing alphabet.
        for &local in local_x{
            let projection=cut.bilateral_columns1148(0,local);
            let mut positions=projection.iter().map(|&(l,_)|columns[0].binary_search_by_key(&l,|v|v.0).map_err(|_|invalid_key_product1127())).collect::<Result<Vec<_>,_>>()?;
            positions.dedup();
            let mut counts=PersistentOrdMap::<BilateralKey1147,u64>::default();
            for (class,rows) in prior[local].classes.iter().filter(|(c,_)|c[0]!=0){
                let Some(key)=Self::unique_projection(class,&projection,true)else{continue;};
                let count=counts.get(&key).copied().unwrap_or(0).checked_add(rows.len() as u64).ok_or_else(invalid_key_product1127)?;
                counts.insert(key,count);
            }
            let mut active_x=0;let mut multiplier=0;
            for (x,_,count) in &mut support{
                if *x!=active_x{
                    active_x=*x;let mut key=Vec::with_capacity_in(positions.len(),cfmd_allocator::NativeAllocation);
                    key.extend(positions.iter().map(|&i|alphabets[0][*x-1][i]));
                    multiplier=counts.get(&key).copied().unwrap_or(0);
                }
                *count=count.checked_mul(multiplier).ok_or_else(invalid_key_product1127)?;
            }
            support.retain(|&(_,_,count)|count!=0);
        }
        let mut frequencies=Vec::new_in(cfmd_allocator::NativeAllocation);
        let mut points=support.into_iter().peekable();
        for x in 1..=alphabets[0].len(){
            let mut start=0;
            while points.peek().is_some_and(|p|p.0==x){
                let (_,y,count)=points.next().expect("present point");
                rank_cut_cover1136(base,start,y,|node|frequencies.push((x,node,0)));
                frequencies.push((x,base+y,count));start=y+1;
            }
            rank_cut_cover1136(base,start,alphabets[1].len(),|node|frequencies.push((x,node,0)));
        }
        Ok(Self{alphabets,frequencies,base,columns})
    }
    fn id(&self,axis:usize,class:&[i64])->usize{self.alphabets[axis].binary_search(&Self::project(class,&self.columns[axis],false)).expect("local overlap projection")+1}
}
impl AlignedBilateral1145 {
    fn new(cut:&StructuralDifference1136,prior:&[Arc<PayloadRole1130>])->Result<Self,kernel_query::RelQueryError>{
        let _phase=cfmd_allocator::AllocationPhase::start("aligned_bilateral1145_geometry");
        let (local,mixed)=cut.bilateral_partitions1148().ok_or_else(invalid_key_product1127)?;
        let overlap=if mixed.is_empty(){None}else{Some(BilateralOverlap1147::new(cut,prior,&mixed,&local[0])?)};
        let mut geometry=Self{left:Vec::new_in(cfmd_allocator::NativeAllocation),right:Vec::new_in(cfmd_allocator::NativeAllocation),frequencies:Vec::new_in(cfmd_allocator::NativeAllocation),signatures:Vec::new_in(cfmd_allocator::NativeAllocation),rank_bound:1,overlap,right_overlap:Vec::new_in(cfmd_allocator::NativeAllocation)};
        let mut frequency_set=PersistentOrdSet::default();
        if let Some(overlap)=&geometry.overlap{for &(_,_,count) in &overlap.frequencies{if count>i64::MAX as u64{return Err(invalid_key_product1127());}frequency_set.insert(count);}}
        let mut signature_ids=PersistentOrdMap::<(u64,u64,u64),i64>::default();
        for axis in 0..2{
            let source=cut.left_start+axis;
            let cols=cut.left_output.iter().filter(|o|o.0==source).map(|o|o.1).collect::<Vec<_>>();
            let project=|class:&[i64]|{let mut key=Vec::with_capacity_in(cols.len(),cfmd_allocator::NativeAllocation);key.extend(cols.iter().map(|&c|class[c]));key};
            let left_role=&prior[source];let mut left_groups=BTreeMap::<BilateralKey1147,u64>::new();
            for (class,positions) in &left_role.classes{if class[0]!=0{let n=left_groups.entry(project(class)).or_default();*n=n.checked_add(positions.len() as u64).ok_or_else(invalid_key_product1127)?;}}
            let mut right_groups=Vec::new();
            for &right_axis in &local[axis]{
                if axis==0&&geometry.overlap.is_some(){continue;}
                let columns=cut.left_output.iter().zip(&cut.right_output).filter(|(_,r)|r.0==right_axis).map(|(l,r)|(l.1,r.1)).collect::<Vec<_>>();
                let mut groups=BTreeMap::<BilateralKey1147,u64>::new();
                for (class,positions) in &prior[right_axis].classes{if class[0]!=0{let n=groups.entry(BilateralOverlap1147::project(class,&columns,true)).or_default();*n=n.checked_add(positions.len() as u64).ok_or_else(invalid_key_product1127)?;}}
                right_groups.push((columns,groups));
            }
            let mut ranks=BTreeMap::<BilateralKey1147,u64>::new();
            for row in &left_role.rows{
                if row.class[0]==0{if axis==0{geometry.left.push((0,0));}else{geometry.right.push(0);if geometry.overlap.is_some(){geometry.right_overlap.push(0);}}continue;}
                let key=project(&row.class);let a=left_groups[&key];let mut b=1u128;
                for (cols,groups) in &right_groups{b=b.saturating_mul(u128::from(groups.get(&BilateralOverlap1147::project(&row.class,cols,false)).copied().unwrap_or(0)));}
                let b=u64::try_from(b).map_err(|_|invalid_key_product1127())?;
                let rank=ranks.entry(key).or_default();
                if axis==0{
                    let b_word=if let Some(overlap)=&geometry.overlap{i64::try_from(overlap.id(0,&row.class))}else{frequency_set.insert(b);i64::try_from(b)}.map_err(|_|invalid_key_product1127())?;
                    let rank_word=i64::try_from(*rank).map_err(|_|invalid_key_product1127())?;
                    geometry.left.push((b_word,rank_word));
                    geometry.rank_bound=geometry.rank_bound.max(usize::try_from(*rank).ok().and_then(|v|v.checked_add(1)).ok_or_else(invalid_key_product1127)?);
                }else{
                    let signature=(a,b,*rank);
                    let id=if let Some(&id)=signature_ids.get(&signature){id}else{
                        let id=i64::try_from(geometry.signatures.len()+1).map_err(|_|invalid_key_product1127())?;signature_ids.insert(signature,id);geometry.signatures.push(signature);id
                    };
                    geometry.right.push(id);
                    if let Some(overlap)=&geometry.overlap{geometry.right_overlap.push(overlap.id(1,&row.class));}
                }
                *rank=rank.checked_add(1).ok_or_else(invalid_key_product1127)?;
            }
        }
        geometry.frequencies.extend(frequency_set.iter().copied());
        Ok(geometry)
    }
    fn role(&self,spec:&StructuralRole1134,prior:&[Arc<PayloadRole1130>],atoms:&ProductAtoms1142)->Result<PayloadRole1130,kernel_query::RelQueryError>{
        let mut role=PayloadRoleBuilder1190::default();
        match &spec.kind{
            StructuralRoleKind1134::BilateralRankSlice1145{cut,axis,..}=>{
                let input=&prior[cut.left_start+axis];let mut values=Vec::with_capacity_in(spec.width,cfmd_allocator::NativeAllocation);
                for (p,row) in input.rows.iter().enumerate(){values.clear();values.extend_from_slice(&row.class);
                    if *axis==0{let (b,r)=self.left[p];values.extend([b,r]);}else{values.push(self.right[p]);if self.overlap.is_some(){values.push(self.right_overlap[p] as i64);}}
                    if structural_keep1134(spec,&values,atoms)?{let class=role.intern(&values);role.push_interned(row.branch,row.handle,class);}
                }
            }
            StructuralRoleKind1134::BilateralRankNode1145{..}=>{
                let base=rank_cut_base1136(self.rank_bound)?;
                let mut emit=|v:[i64;3]|{let mut values=Vec::with_capacity_in(3,cfmd_allocator::NativeAllocation);values.extend(v);role.push(None,values);};
                for rank in 0..self.rank_bound{let mut node=base+rank;while node!=0{emit([1,rank as i64,node as i64]);node/=2;}}
                if spec.optional{emit([0,0,0]);}
            }
            StructuralRoleKind1134::BilateralRankThreshold1145{..}=>{
                let base=rank_cut_base1136(self.rank_bound)?;
                let mut emit=|v:[i64;5]|{let mut values=Vec::with_capacity_in(5,cfmd_allocator::NativeAllocation);values.extend(v);role.push(None,values);};
                for &b1 in &self.frequencies{for (i,&(a2,b2,r2)) in self.signatures.iter().enumerate(){
                    let threshold=aligned_rank_threshold1145(b1,a2,b2,r2);
                    if threshold>=self.rank_bound as u128{continue;}
                    rank_cut_cover1136(base,threshold as usize,self.rank_bound,|node|emit([1,0,b1 as i64,(i+1) as i64,node as i64]));
                }}
                if spec.optional{emit([0,0,0,0,0]);}
            }
            StructuralRoleKind1134::BilateralOverlapNode1147{..}=>{
                let overlap=self.overlap.as_ref().ok_or_else(invalid_key_product1127)?;
                let mut emit=|v:[i64;3]|{let mut values=Vec::with_capacity_in(3,cfmd_allocator::NativeAllocation);values.extend(v);role.push(None,values);};
                for y in 1..=overlap.alphabets[1].len(){let mut node=overlap.base+y-1;while node!=0{emit([1,y as i64,node as i64]);node/=2;}}
                if spec.optional{emit([0,0,0]);}
            }
            StructuralRoleKind1134::BilateralOverlapFrequency1147{..}=>{
                let overlap=self.overlap.as_ref().ok_or_else(invalid_key_product1127)?;
                let mut emit=|v:[i64;4]|{let mut values=Vec::with_capacity_in(4,cfmd_allocator::NativeAllocation);values.extend(v);role.push(None,values);};
                for &(x,node,count) in &overlap.frequencies{emit([1,x as i64,node as i64,count as i64]);}
                if spec.optional{emit([0,0,0,0]);}
            }
            _=>return Err(invalid_key_product1127()),
        }
        Ok(role.finish(false))
    }
}
#[cfg(test)]
#[test]
fn cont1145_aligned_rank_arithmetic_oracle(){
    let mut checked=0;
    for a1 in 1..=9u64{for a2 in 1..=9u64{for b1 in 0..=12u64{for b2 in 0..=12u64{for r2 in 0..a2{
        let threshold=aligned_rank_threshold1145(b1,a2,b2,r2);let base=rank_cut_base1136(a1 as usize).unwrap();let mut cover=PersistentOrdSet::default();
        if threshold<u128::from(a1){rank_cut_cover1136(base,threshold as usize,a1 as usize,|node|{cover.insert(node);});}
        for r1 in 0..a1{let mut node=base+r1 as usize;let mut count=0;while node>0{count+=usize::from(cover.contains(&node));node/=2;}
            assert_eq!(count,usize::from(r1*a2+r2>=b1*b2));checked+=1;
        }
    }}}}}
    assert_eq!(aligned_rank_threshold1145(u64::MAX,1,u64::MAX,0),u128::from(u64::MAX)*u128::from(u64::MAX));
    println!("CONT1145_ALIGNED_ARITHMETIC cases={checked} PASS");
}
