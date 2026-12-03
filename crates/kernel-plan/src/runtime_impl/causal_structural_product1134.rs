use kernel_query::{StructuralProduct1134, StructuralRole1134, StructuralRoleKind1134, StructuralDifference1136, FirstWitnessCut1170, FirstWitnessGeometry1174, TopKCut1178};

fn structural_equal_keep1185(spec:&StructuralRole1134,class:&[i64],atoms:&ProductAtoms1142)->bool {
    class[0]==0 || (spec.predicates.iter().all(|&(c,v)|class[c]==v)
        &&spec.atom_predicates.iter().all(|(c,v)|atoms.get(class[*c])==Some(v)))
}

fn structural_keep1134(spec:&StructuralRole1134,class:&[i64],atoms:&ProductAtoms1142)->Result<bool,kernel_query::RelQueryError> {
    if class[0]==0{return Ok(true);}
    if !structural_equal_keep1185(spec,class,atoms){return Ok(false);}
    for predicate in &spec.order_predicates{
        let value=atoms.decode(&predicate.codec,class[predicate.column]).ok_or_else(invalid_key_product1127)?;
        if !predicate.keeps(&value)?{return Ok(false);}
    }
    Ok(true)
}

struct StructuralProbe1135 {
    graph:EqualityGraph1132,
    output:Vec<(usize,usize)>,
    tables:Vec<TreeTable1131>,
}
impl StructuralProbe1135 {
    fn geometry1135(start:usize,end:usize,edges:&[((usize,usize),(usize,usize))],gate:(usize,usize),output:&[(usize,usize)])->Result<(EqualityGraph1132,Vec<(usize,usize)>,(usize,usize)),kernel_query::RelQueryError>{
        let n=end.checked_sub(start).ok_or_else(invalid_key_product1127)?;
        let remap=|(r,c):(usize,usize)|r.checked_sub(start).filter(|&i|i<n).map(|i|(i,c)).ok_or_else(invalid_key_product1127);
        let gate=remap(gate)?;let output=output.iter().copied().map(remap).collect::<Result<Vec<_>,_>>()?;
        let mut edges=edges.iter().map(|&(l,r)|Ok((remap(l)?,remap(r)?))).collect::<Result<Vec<_>,kernel_query::RelQueryError>>()?;
        edges.extend(output.iter().map(|&key|(key,key)));
        let mut columns=vec![Vec::new();n];
        for &(l,r) in &edges{for (a,c) in [l,r]{let cols=columns.get_mut(a).ok_or_else(invalid_key_product1127)?;if cols.len()<=c{cols.resize(c+1,0);}}}
        let projection=PayloadProductProjection1130{columns,output:output.clone(),tree_edges:edges,predicates:Vec::new(),branch_counts:Vec::new(),structural:None};
        Ok((EqualityGraph1132::new(&projection)?,output,gate))
    }
    fn new(prior:&[Arc<PayloadRole1130>],start:usize,edges:&[((usize,usize),(usize,usize))],gate:(usize,usize),output:&[(usize,usize)],hidden:Option<&[bool]>)->Result<Self,kernel_query::RelQueryError>{
        let probe=prior.get(start..).ok_or_else(invalid_key_product1127)?;
        if hidden.is_some_and(|h|h.len()!=probe.len()){return Err(invalid_key_product1127());}
        let (mut graph,output,gate)=Self::geometry1135(start,prior.len(),edges,gate,output)?;
        let tables=probe.iter().enumerate().map(|(i,role)|{
            let mut table=TreeTable1131::scratch();
            table.extend(role.classes.iter().filter(|(k,_)|(i!=gate.0||k[gate.1]==1)&&(!hidden.is_some_and(|h|h[i])||k[0]==0)).map(|(k,p)|(Arc::clone(k),p.len() as u64)));table
        }).collect::<Vec<TreeTable1131>>();
        graph.prepare1141(&tables.iter().collect::<Vec<_>>());
        Ok(Self{graph,output,tables})
    }
    #[cfg(test)]
    fn support(&self)->Result<BTreeSet<i64>,kernel_query::RelQueryError>{self.graph.support1135(&self.tables.iter().collect::<Vec<_>>(),self.output[0])}
    fn matching_counts(&self)->StructuralProbeCounts1135<'_>{
        let mut bindings=vec![Vec::new();self.tables.len()];
        for (i,&(role,column)) in self.output.iter().enumerate(){bindings[role].push((i,column));}
        let groups=self.tables.iter().zip(&bindings).map(|(table,cols)|{
            let mut groups=BTreeMap::<Vec<i64,cfmd_allocator::NativeAllocation>,TreeTable1131>::new();
            if !cols.is_empty(){for (key,mass) in table{let mut values=Vec::with_capacity_in(cols.len(),cfmd_allocator::NativeAllocation);values.extend(cols.iter().map(|&(_,c)|key[c]));groups.entry(values).or_insert_with(TreeTable1131::scratch).push((Arc::clone(key),*mass));}}
            groups
        }).collect();
        StructuralProbeCounts1135{probe:self,bindings,groups}
    }
}
struct StructuralProbeCounts1135<'a>{
    probe:&'a StructuralProbe1135,
    bindings:Vec<Vec<(usize,usize)>>,
    groups:Vec<BTreeMap<Vec<i64,cfmd_allocator::NativeAllocation>,TreeTable1131>>,
}
impl StructuralProbeCounts1135<'_>{
    fn matching_tables(&self,class:&[i64])->Option<Vec<&TreeTable1131>>{
        let mut key=Vec::new_in(cfmd_allocator::NativeAllocation);
        let mut tables=Vec::with_capacity(self.bindings.len());
        for (i,cols) in self.bindings.iter().enumerate(){
            if cols.is_empty(){tables.push(&self.probe.tables[i]);continue;}
            key.clear();key.extend(cols.iter().map(|&(c,_)|class[c]));
            tables.push(self.groups[i].get(&key)?);
        }
        Some(tables)
    }
    fn count(&self,class:&[i64])->u128{
        self.matching_tables(class).map_or(0,|tables|self.probe.graph.count(&tables))
    }

}

#[cfg(test)]
fn structural_difference_role1135(spec:&StructuralRole1134,prior:&[Arc<PayloadRole1130>],atoms:&ProductAtoms1142)->Result<PayloadRole1130,kernel_query::RelQueryError>{
    let StructuralRoleKind1134::Difference{left_role,left_columns,left_equalities,right_output,right_gate,probe_start,probe_edges,..}=&spec.kind else{return Err(invalid_key_product1127());};
    let left=prior.get(*left_role).ok_or_else(invalid_key_product1127)?;
    let probe=StructuralProbe1135::new(prior,*probe_start,probe_edges,*right_gate,right_output,None)?;
    let counts=probe.matching_counts();
    let mut remaining=BTreeMap::<Vec<i64,cfmd_allocator::NativeAllocation>,u128>::new();
    let mut role=PayloadRoleBuilder1190::default();let mut key=Vec::with_capacity_in(left_columns.len(),cfmd_allocator::NativeAllocation);
    let mut values=Vec::with_capacity_in(spec.width,cfmd_allocator::NativeAllocation);
    for row in &left.rows{
        if row.class[0]==0||!left_equalities.iter().all(|&(l,r)|row.class[l]==row.class[r]){continue;}
        key.clear();key.extend(left_columns.iter().map(|&c|row.class[c]));
        let remaining=remaining.entry(key.clone()).or_insert_with(||counts.count(&key));
        if *remaining!=0{*remaining-=1;continue;}
        values.clear();values.extend([1,0]);values.extend_from_slice(&key);
        if structural_keep1134(spec,&values,atoms)?{let class=role.intern(&values);role.push_interned(0,row.handle,class);}
    }
    if spec.optional{values.clear();values.resize(spec.width,0);role.push_interned(1,None,Arc::new(values));}
    Ok(role.finish(false))
}

type WitnessTuple1170 = Vec<usize,cfmd_allocator::NativeAllocation>;
type WitnessKey1170 = Vec<i64,cfmd_allocator::NativeAllocation>;
type WitnessMessage1170 = BTreeMap<WitnessKey1170,WitnessTuple1170>;

fn witness_key1170(row:&PayloadOccurrence1130,columns:impl Iterator<Item=usize>)->WitnessKey1170{
    let mut key=Vec::new_in(cfmd_allocator::NativeAllocation);key.extend(columns.map(|c|row.class[c]));key
}

/// Exact first-witness geometry. Tree messages are linear in their local
/// row supports; general structural quotients use bounded sparse reduction.
fn witness_coordinates1174(cut:&FirstWitnessCut1170,prior:&[Arc<PayloadRole1130>])->Result<Vec<WitnessTuple1170,cfmd_allocator::NativeAllocation>,kernel_query::RelQueryError>{
    fn visit(children:&[Vec<(usize,Vec<(usize,usize)>)>],equalities:&[Vec<(usize,usize)>],roles:&[Arc<PayloadRole1130>],axis:usize,up:&[usize])->WitnessMessage1170{
        let child_tables=children[axis].iter().map(|(child,edges)|{
            let columns=edges.iter().map(|&(_,c)|c).collect::<Vec<_>>();
            (edges,visit(children,equalities,roles,*child,&columns))
        }).collect::<Vec<_>>();
        let mut message=WitnessMessage1170::new();
        for (p,row) in roles[axis].rows.iter().enumerate(){
            if row.class[0]==0||!equalities[axis].iter().all(|&(a,b)|row.class[a]==row.class[b]){continue;}
            let mut tuple=Vec::with_capacity_in(roles.len(),cfmd_allocator::NativeAllocation);tuple.resize(roles.len(),usize::MAX);tuple[axis]=p;
            let mut live=true;
            for (edges,table) in &child_tables{
                let key=witness_key1170(row,edges.iter().map(|&(c,_)|c));
                let Some(witness)=table.get(&key)else{live=false;break;};
                for (slot,&position) in tuple.iter_mut().zip(witness){if position!=usize::MAX{*slot=position;}}
            }
            if !live{continue;}
            let key=witness_key1170(row,up.iter().copied());
            match message.entry(key){std::collections::btree_map::Entry::Vacant(e)=>{e.insert(tuple);},std::collections::btree_map::Entry::Occupied(mut e)=>{if tuple<*e.get(){e.insert(tuple);}}}
        }
        message
    }
    let roles=prior.get(cut.start..cut.end).ok_or_else(invalid_key_product1127)?;
    let mut out=Vec::new_in(cfmd_allocator::NativeAllocation);
    match &cut.geometry {
        FirstWitnessGeometry1174::Tree{visible,keys,equalities,children}=>out.extend(visit(children,equalities,roles,*visible,keys).into_values()),
        FirstWitnessGeometry1174::Reduction(reduction)=>out.extend(reduce_graph1171(reduction,prior)?.into_iter().map(|(first,_)|first)),
    }
    out.sort_unstable();Ok(out)
}

fn witness_slice1170(spec:&StructuralRole1134,prior:&[Arc<PayloadRole1130>],build:&mut StructuralBuild1136,atoms:&ProductAtoms1142)->Result<PayloadRole1130,kernel_query::RelQueryError>{
    let StructuralRoleKind1134::WitnessSlice1170{cut,source,leaf}=&spec.kind else{return Err(invalid_key_product1127());};
    if !build.witness_cuts1170.contains_key(&cut.end){build.witness_cuts1170.insert(cut.end,witness_coordinates1174(cut,prior)?);}
    let tuples=&build.witness_cuts1170[&cut.end];let mut role=PayloadRoleBuilder1190::default();
    // Selection and physical provenance are independent for inactive Union arms.
    let source_role=&prior[*source];
    let mut order=Vec::with_capacity_in(tuples.len(),cfmd_allocator::NativeAllocation);
    order.extend(0..tuples.len());
    if leaf.is_some(){order.sort_by_key(|&i|(source_role.rows[tuples[i][*source-cut.start]].branch,i));}
    for i in order{
        let row=&source_role.rows[tuples[i][*source-cut.start]];
        let mut class=Vec::with_capacity_in(spec.width,cfmd_allocator::NativeAllocation);class.extend_from_slice(&row.class);class[0]=1;class.push(i64::try_from(i+1).map_err(|_|invalid_key_product1127())?);class.push(0);
        if structural_keep1134(spec,&class,atoms)?{role.push_shared(if leaf.is_some(){row.branch}else{0},row.handle,Arc::new(class));}
    }
    if spec.optional{let mut class=Vec::with_capacity_in(spec.width,cfmd_allocator::NativeAllocation);class.resize(spec.width,0);role.push_shared(usize::from(leaf.is_some()),None,Arc::new(class));}
    Ok(role.finish(false))
}

include!("causal_rank_difference1136.rs");
include!("causal_reduction1171.rs");

/// Extensional anti-membership between two already reduced tuple sets.
/// The right support is keyed by full semantic tuple, never Bag rank.
fn structural_set_difference1176(spec:&StructuralRole1134,prior:&[Arc<PayloadRole1130>],atoms:&ProductAtoms1142)->Result<PayloadRole1130,kernel_query::RelQueryError>{
    let StructuralRoleKind1134::SetDifference1176{left,right,columns,..}=&spec.kind else{return Err(invalid_key_product1127());};
    let left=prior.get(*left).ok_or_else(invalid_key_product1127)?;
    let right=prior.get(*right).ok_or_else(invalid_key_product1127)?;
    let key=|row:&PayloadOccurrence1130|->Result<Vec<i64,cfmd_allocator::NativeAllocation>,kernel_query::RelQueryError>{
        if row.class.len()!=columns.len()+2{return Err(invalid_key_product1127());}
        let mut key=Vec::with_capacity_in(columns.len(),cfmd_allocator::NativeAllocation);
        for (i,(codec,transform)) in columns.iter().enumerate(){key.push(atoms.class_word1144(codec,transform,row.class[i+2])?);}
        Ok(key)
    };
    let mut support=BTreeSet::new();
    for row in right.rows.iter().filter(|r|r.class[0]==1){support.insert(key(row)?);}
    let mut role=PayloadRoleBuilder1190::default();
    for row in left.rows.iter().filter(|r|r.class[0]==1){
        if !support.contains(&key(row)?)&&structural_keep1134(spec,&row.class,atoms)?{
            role.push_interned(0,None,Arc::clone(&row.class));
        }
    }
    if spec.optional{let mut class=Vec::with_capacity_in(spec.width,cfmd_allocator::NativeAllocation);class.resize(spec.width,0);role.push_interned(0,None,Arc::new(class));}
    Ok(role.finish(false))
}

/// A selected ordering class contributes one control row, regardless of its
/// occurrence mass. Only the ordering-origin slice carries the class rank.
struct TopKSelection1178 {
    ranks: BTreeMap<i64,i64>,
    classes: usize,
}
impl TopKSelection1178 {
    fn build(cut:&TopKCut1178,prior:&[Arc<PayloadRole1130>],atoms:&ProductAtoms1142)->Result<Self,kernel_query::RelQueryError>{
        let mut selected=Self{ranks:BTreeMap::new(),classes:0};
        if cut.k==0{return Ok(selected);}
        let (source,column)=cut.reduction.keys[0];
        let mut classes=BTreeMap::<kernel_semantics::CanonicalOrderKey,(kernel_exact::ExactNatural,Vec<i64,cfmd_allocator::NativeAllocation>)>::new();
        for weight in reduce_weights1178(&cut.reduction,prior)?{
            let ReductionAnnotation1174::Measured{count,..}=&weight.annotation else{return Err(invalid_key_product1127());};
            let word=weight.witness_row1194(prior,cut.reduction.start,source)?.class[column];
            let value=atoms.decode(&cut.codec,word).ok_or_else(invalid_key_product1127)?;
            let key=cut.ordering.canonical_key(&value)?;
            let (mass,words)=classes.entry(key).or_insert_with(||(Default::default(),Vec::new_in(cfmd_allocator::NativeAllocation)));
            mass.add_assign(count);words.push(word);
        }
        let target=kernel_exact::ExactNatural::from_u64(u64::try_from(cut.k).map_err(|_|invalid_key_product1127())?);
        let mut cumulative=kernel_exact::ExactNatural::zero();
        let mut classes=classes.into_iter();
        while cumulative<target{
            let next=if cut.direction==kernel_query::OrderDirection::Ascending{classes.next()}else{classes.next_back()};
            let Some((_,(mass,words)))=next else{break;};
            selected.classes+=1;
            let rank=i64::try_from(selected.classes).map_err(|_|invalid_key_product1127())?;
            for word in words{if selected.ranks.insert(word,rank).is_some(){return Err(invalid_key_product1127());}}
            cumulative.add_assign(&mass);
        }
        Ok(selected)
    }
}

fn top_k_role1178(spec:&StructuralRole1134,cut:&TopKCut1178,source:Option<(usize,Option<usize>)>,prior:&[Arc<PayloadRole1130>],build:&mut StructuralBuild1136,atoms:&ProductAtoms1142)->Result<PayloadRole1130,kernel_query::RelQueryError>{
    let end=cut.reduction.end;
    if !build.top_k1178.contains_key(&end){build.top_k1178.insert(end,TopKSelection1178::build(cut,prior,atoms)?);}
    let selected=&build.top_k1178[&end];
    let mut role=PayloadRoleBuilder1190::default();
    let (key_role,key_column)=cut.reduction.keys[0];
    if let Some((source,leaf))=source{
        let ranked=source==key_role;
        let visible=cut.output_roles.contains(&source);
        if selected.classes!=0{for row in &prior[source].rows{
            // Every observable origin is active in a live operand tuple.
            // Other inactive arms remain real neutral rows, not B1 handles.
            if visible&&row.class[0]==0{continue;}
            let rank=if ranked{let Some(&rank)=selected.ranks.get(&row.class[key_column])else{continue;};Some(rank)}else{None};
            let mut class=Vec::with_capacity_in(spec.width,cfmd_allocator::NativeAllocation);
            class.push(1);class.extend_from_slice(&row.class);if let Some(rank)=rank{class.push(rank);}
            if structural_keep1134(spec,&class,atoms)?{role.push_shared(if leaf.is_some(){row.branch}else{0},row.handle,Arc::new(class));}
        }}
        if spec.optional{let mut class=Vec::with_capacity_in(spec.width,cfmd_allocator::NativeAllocation);class.resize(spec.width,0);role.push_shared(usize::from(leaf.is_some()),None,Arc::new(class));}
    }else{
        for rank in 1..=selected.classes{
            let mut class=Vec::with_capacity_in(3,cfmd_allocator::NativeAllocation);class.extend([1,0,i64::try_from(rank).map_err(|_|invalid_key_product1127())?]);
            if structural_keep1134(spec,&class,atoms)?{role.push_interned(0,None,Arc::new(class));}
        }
        if spec.optional{let mut class=Vec::with_capacity_in(3,cfmd_allocator::NativeAllocation);class.extend([0,0,0]);role.push_interned(0,None,Arc::new(class));}
    }
    Ok(role.finish(false))
}

#[cfg(test)]
#[derive(Debug,Clone,Copy,Default)]
pub(crate) struct ProjectedControlWork1192 {
    pub(crate) full_builds:usize,
    pub(crate) full_classes:usize,
    pub(crate) patches:usize,
    pub(crate) diff_callbacks:usize,
    pub(crate) presence_changes:usize,
    pub(crate) row_changes:usize,
    pub(crate) count_only:usize,
}
#[cfg(test)]
thread_local!{static PROJECTED_CONTROL_WORK1192:std::cell::Cell<ProjectedControlWork1192>=const{std::cell::Cell::new(ProjectedControlWork1192{full_builds:0,full_classes:0,patches:0,diff_callbacks:0,presence_changes:0,row_changes:0,count_only:0})};}
#[cfg(test)]
fn record_projected_control1192(f:impl FnOnce(&mut ProjectedControlWork1192)){PROJECTED_CONTROL_WORK1192.with(|c|{let mut work=c.get();f(&mut work);c.set(work);});}
#[cfg(test)]
pub(crate) fn take_projected_control_work1192()->ProjectedControlWork1192{PROJECTED_CONTROL_WORK1192.with(|c|c.replace(Default::default()))}

// Only extra distinct source-class witnesses are stored. The emitted singleton
// occurrence and its existing class posting own presence; no second row owner.
fn projected_control_sources1192(spec:&StructuralRole1134)->Result<[Option<usize>;2],kernel_query::RelQueryError>{
    match &spec.kind{
        StructuralRoleKind1134::SemanticKey{source,..}=>Ok([Some(*source),None]),
        StructuralRoleKind1134::Mux{left,right}=>Ok([Some(left.0),Some(right.0)]),
        _=>Err(invalid_key_product1127()),
    }
}
fn projected_control_class1192(spec:&StructuralRole1134,arm:usize,key:&[i64],atoms:&ProductAtoms1142)->Result<ProductClass1128,kernel_query::RelQueryError>{
    let mut values=Vec::with_capacity_in(spec.width,cfmd_allocator::NativeAllocation);
    match &spec.kind{
        StructuralRoleKind1134::SemanticKey{columns,..}=>{
            values.push(1);values.extend(columns.iter().map(|(c,..)|key[*c]));
            for (c,codec,transform) in columns{values.push(atoms.class_word1144(codec,transform,key[*c])?);}
        }
        StructuralRoleKind1134::Mux{left,right}=>{
            if arm==0{let v=key[left.1];values.extend([1,1,0,v,0,v]);}
            else{let v=key[right.1];values.extend([1,0,1,0,v,v]);}
        }
        _=>return Err(invalid_key_product1127()),
    }
    Ok(Arc::new(values))
}
fn projected_control_order1192(spec:&StructuralRole1134,a:&[i64],b:&[i64])->std::cmp::Ordering{
    b[0].cmp(&a[0]).then_with(||{
        if matches!(spec.kind,StructuralRoleKind1134::Mux{..}){b[1].cmp(&a[1]).then_with(||a.cmp(b))}else{a.cmp(b)}
    })
}
fn projected_control_full1192(spec:&StructuralRole1134,prior:&[Arc<PayloadRole1130>],atoms:&ProductAtoms1142)->Result<PayloadRole1130,kernel_query::RelQueryError>{
    let _phase=cfmd_allocator::AllocationPhase::start("projected_control1192_full");
    #[cfg(test)] let mut full_classes=0;
    let mut ordered=Vec::new_in(cfmd_allocator::MetadataAllocation);
    for (arm,source) in projected_control_sources1192(spec)?.into_iter().flatten().enumerate(){
        let source=prior.get(source).ok_or_else(invalid_key_product1127)?;
        for key in source.classes.keys().filter(|k|k[0]==1){
            #[cfg(test)] {full_classes+=1;}
            let class=projected_control_class1192(spec,arm,key,atoms)?;
            if structural_keep1134(spec,&class,atoms)?{ordered.push(class);}
        }
    }
    #[cfg(test)] record_projected_control1192(|w|{w.full_builds+=1;w.full_classes+=full_classes;});
    ordered.sort_unstable_by(|a,b|projected_control_order1192(spec,a,b));
    let mut builder=PayloadRoleBuilder1190::default();let mut excess=Vec::new_in(cfmd_allocator::MetadataAllocation);
    for group in ordered.chunk_by(|a,b|a==b){let class=&group[0];if group.len()>1{excess.push((Arc::clone(class),group.len()-1));}builder.push_shared(0,None,Arc::clone(class));}
    if spec.optional{let mut class=Vec::with_capacity_in(spec.width,cfmd_allocator::NativeAllocation);class.resize(spec.width,0);builder.push(None,class);}
    excess.sort_unstable_by(|a,b|a.0.cmp(&b.0));
    let mut role=builder.finish(false);role.projection_excess1192=PersistentOrdMap::from_sorted_unique_in1059(excess).expect("strict projected excess stream");Ok(role)
}
// All changes are exact differences in distinct active source classes; row
// multiplicity alone cannot change projected presence. Coalesce before COW.
fn projected_control_patch1192(spec:&StructuralRole1134,prior:&[Arc<PayloadRole1130>],old_prior:&[Arc<PayloadRole1130>],old:&Arc<PayloadRole1130>,atoms:&mut Arc<ProductAtoms1142>)->Result<Arc<PayloadRole1130>,kernel_query::RelQueryError>{
    let _phase=cfmd_allocator::AllocationPhase::start("projected_control1192_patch");
    #[cfg(test)] let mut diff_callbacks=0;
    let mut changes=Vec::new_in(cfmd_allocator::MetadataAllocation);
    for (arm,source) in projected_control_sources1192(spec)?.into_iter().flatten().enumerate(){
        let before=old_prior.get(source).ok_or_else(invalid_key_product1127)?;
        let after=prior.get(source).ok_or_else(invalid_key_product1127)?;
        before.classes.visit_exact_changes(&after.classes,|key,b,a|{
            #[cfg(test)] {diff_callbacks+=1;}
            if key[0]==1&&b.is_some()!=a.is_some(){changes.push((arm,Arc::clone(key),if a.is_some(){1i128}else{-1i128}));}
        });
    }
    #[cfg(test)] record_projected_control1192(|w|{w.patches+=1;w.diff_callbacks+=diff_callbacks;w.presence_changes+=changes.len();});
    if changes.is_empty(){return Ok(Arc::clone(old));}
    if let StructuralRoleKind1134::SemanticKey{columns,..}=&spec.kind{
        let mut words=Vec::new_in(cfmd_allocator::NativeAllocation);
        for (c,codec,transform) in columns{
            if *transform==kernel_query::ClassTransform1144::Identity{continue;}
            words.clear();words.extend(changes.iter().filter(|(_,_,d)|*d>0).map(|(_,key,_)|key[*c]));words.sort_unstable();words.dedup();
            for &word in &words{ProductAtoms1142::intern_class1144(atoms,codec,transform,word)?;}
        }
    }
    let mut events=Vec::with_capacity_in(changes.len(),cfmd_allocator::MetadataAllocation);
    for (arm,key,delta) in changes{
        let class=projected_control_class1192(spec,arm,&key,atoms)?;
        if structural_keep1134(spec,&class,atoms)?{events.push((class,delta));}
    }
    events.sort_unstable_by(|(a,_),(b,_)|projected_control_order1192(spec,a,b));
    let mut result=None;
    for group in events.chunk_by(|a,b|a.0==b.0){
        let delta:i128=group.iter().map(|(_,d)|*d).sum();if delta==0{continue;}
        let class=&group[0].0;
        let role=result.get_or_insert_with(||(**old).clone());
        let present=role.classes.get(class);
        if present.is_some_and(|p|p.len()!=1){return Err(invalid_key_product1127());}
        let count=if present.is_some(){1+role.projection_excess1192.get(class).copied().unwrap_or(0)}else{0};
        let next=usize::try_from(count as i128+delta).map_err(|_|invalid_key_product1127())?;
        #[cfg(test)] record_projected_control1192(|w|if (count==0)!=(next==0){w.row_changes+=1;}else{w.count_only+=1;});
        if count==0&&next>0{
            let mut lo=0;let mut hi=role.rows.len();
            while lo<hi{let mid=lo+(hi-lo)/2;if projected_control_order1192(spec,&role.rows[mid].class,class).is_lt(){lo=mid+1;}else{hi=mid;}}
            role.insert_at1189(lo,0,None,Arc::clone(class));
        }else if count>0&&next==0{
            let rank=role.rows.rank(present.and_then(|p|p.at(0)).ok_or_else(invalid_key_product1127)?);
            role.remove_at1189(rank).ok_or_else(invalid_key_product1127)?;
        }
        if next>1{role.projection_excess1192.insert(Arc::clone(role.classes.get_key_value(class).ok_or_else(invalid_key_product1127)?.0),next-1);}
        else if count>1{role.projection_excess1192.remove(class);}
    }
    Ok(result.map_or_else(||Arc::clone(old),Arc::new))
}

include!("causal_anti1205.rs");
include!("causal_difference1206.rs");

fn structural_control_role1134(spec:&StructuralRole1134,prior:&[Arc<PayloadRole1130>],build:&mut StructuralBuild1136,atoms:&ProductAtoms1142)->Result<PayloadRole1130,kernel_query::RelQueryError>{
    if let StructuralRoleKind1134::TopKAxis1178{cut}=&spec.kind{return top_k_role1178(spec,cut,None,prior,build,atoms);}
    if let StructuralRoleKind1134::TopKSlice1178{cut,source,leaf}=&spec.kind{return top_k_role1178(spec,cut,Some((*source,*leaf)),prior,build,atoms);}
    if matches!(spec.kind,StructuralRoleKind1134::Reduction1171{..}){return structural_reduction1171(spec,prior,atoms);}
    if matches!(spec.kind,StructuralRoleKind1134::SetDifference1176{..}){return structural_set_difference1176(spec,prior,atoms);}
    if matches!(spec.kind,StructuralRoleKind1134::WitnessSlice1170{..}){return witness_slice1170(spec,prior,build,atoms);}
    if let StructuralRoleKind1134::BilateralRankSlice1145{cut,..}|StructuralRoleKind1134::BilateralRankNode1145{cut}|StructuralRoleKind1134::BilateralRankThreshold1145{cut}|StructuralRoleKind1134::BilateralOverlapNode1147{cut}|StructuralRoleKind1134::BilateralOverlapFrequency1147{cut}=&spec.kind{
        return build.aligned1145(cut,prior)?.role(spec,prior,atoms);
    }
    if let StructuralRoleKind1134::RankSlice{cut,..}|StructuralRoleKind1134::RankClass{cut}|StructuralRoleKind1134::RankSymbol{cut,..}|StructuralRoleKind1134::RankLookupSymbol{cut,..}|StructuralRoleKind1134::RankLookupTransition{cut,..}|StructuralRoleKind1134::RankTransition{cut,..}|StructuralRoleKind1134::RankGuard{cut,..}|StructuralRoleKind1134::RankBin{cut,..}=&spec.kind{
        if cut.fiber_rank1209(){return build.local_rank1208(cut,prior)?.fiber_role1209(spec,cut,prior,atoms);}
        let geometry=build.geometry(cut,prior)?;
        return geometry.role(spec,prior,atoms);
    }
    if matches!(spec.kind,StructuralRoleKind1134::Difference{..}){return DifferenceSupport1206::build(spec,prior,atoms);}
    let mut role=PayloadRoleBuilder1190::default();
    let mut emit=|values:&[i64]|->Result<(),kernel_query::RelQueryError>{
        if !structural_keep1134(spec,values,atoms)?{return Ok(());}
        let mut class=Vec::with_capacity_in(values.len(),cfmd_allocator::NativeAllocation);class.extend_from_slice(values);
        role.push_interned(0,None,Arc::new(class));
        Ok(())
    };
    match &spec.kind{
        StructuralRoleKind1134::Choice=>{
            emit(&[1,1,0])?;emit(&[1,0,1])?;if spec.optional{emit(&[0,0,0])?;}
        }
        StructuralRoleKind1134::SemanticKey{..}|StructuralRoleKind1134::Mux{..}=>return projected_control_full1192(spec,prior,atoms),
        StructuralRoleKind1134::Anti{..}=>return AntiSupport1205::build(spec,prior,atoms),
        StructuralRoleKind1134::TopKAxis1178{..}|StructuralRoleKind1134::TopKSlice1178{..}|StructuralRoleKind1134::SetDifference1176{..}|StructuralRoleKind1134::Reduction1171{..}|StructuralRoleKind1134::WitnessSlice1170{..}|StructuralRoleKind1134::BilateralRankSlice1145{..}|StructuralRoleKind1134::BilateralRankNode1145{..}|StructuralRoleKind1134::BilateralRankThreshold1145{..}|StructuralRoleKind1134::BilateralOverlapNode1147{..}|StructuralRoleKind1134::BilateralOverlapFrequency1147{..}|StructuralRoleKind1134::Scan{..}|StructuralRoleKind1134::Difference{..}|StructuralRoleKind1134::RankSlice{..}|StructuralRoleKind1134::RankClass{..}|StructuralRoleKind1134::RankSymbol{..}|StructuralRoleKind1134::RankLookupSymbol{..}|StructuralRoleKind1134::RankLookupTransition{..}|StructuralRoleKind1134::RankTransition{..}|StructuralRoleKind1134::RankGuard{..}|StructuralRoleKind1134::RankBin{..}=>return Err(invalid_key_product1127()),
    }
    Ok(role.finish(false))
}

#[cfg(test)]
thread_local! { static SCAN_ROWS1188: std::cell::Cell<usize> = const {std::cell::Cell::new(0)}; }
fn structural_scan_class1188(spec:&StructuralRole1134,row:&[Value],atoms:&mut Arc<ProductAtoms1142>,
    class:&mut Vec<i64,cfmd_allocator::NativeAllocation>,class_cache:&mut PersistentOrdMap<(usize,i64),i64>)->Result<bool,kernel_query::RelQueryError>{
    #[cfg(test)]
    SCAN_ROWS1188.with(|n|n.set(n.get()+1));
    let StructuralRoleKind1134::Scan{codecs,class_keys,..}=&spec.kind else{return Err(invalid_key_product1127());};
    class.clear();class.push(1);
    if row.len()!=codecs.len(){return Err(invalid_key_product1127());}
    // Test raw scan predicates before interning any atom from a rejected row.
    for &(c,v) in &spec.predicates{
        if c>codecs.len(){continue;}
        let actual=codecs[c-1].encode(&row[c-1]).ok_or_else(invalid_key_product1127)?;
        if actual!=v{return Ok(false);}
    }
    for (c,v) in &spec.atom_predicates{
        if *c>codecs.len(){continue;}
        let actual=codecs[c-1].atom(&row[c-1]).ok_or_else(invalid_key_product1127)?;
        if &actual!=v{return Ok(false);}
    }
    for predicate in &spec.order_predicates{
        let value=row.get(predicate.column.checked_sub(1).ok_or_else(invalid_key_product1127)?).ok_or_else(invalid_key_product1127)?;
        if !predicate.keeps(value)?{return Ok(false);}
    }
    for (codec,value) in codecs.iter().zip(row){
        let word=ProductAtoms1142::intern_word(atoms,codec,value)?;
        class.push(word);
    }
    for (i,(column,codec,transform)) in class_keys.iter().enumerate(){
        let word=class[*column];let key=(i,word);
        let normalized=if let Some(&v)=class_cache.get(&key){v}else{
            ProductAtoms1142::intern_class1144(atoms,codec,transform,word)?;
            let v=atoms.class_word1144(codec,transform,word)?;class_cache.insert(key,v);v
        };
        class.push(normalized);
    }
    if class.len()!=spec.width{return Err(invalid_key_product1127());}
    if !structural_equal_keep1185(spec,class,atoms){return Ok(false);}
    Ok(true)
}

fn structural_scan_role1134(spec:&StructuralRole1134,root:&crate::DirectRelationRoot,atoms:&mut Arc<ProductAtoms1142>)->Result<PayloadRole1130,kernel_query::RelQueryError>{
    let StructuralRoleKind1134::Scan{first_witness,..}=&spec.kind else{return Err(invalid_key_product1127());};
    let mut role=PayloadRoleBuilder1190::default();
    let mut class=Vec::with_capacity_in(spec.width,cfmd_allocator::NativeAllocation);
    let mut class_cache=PersistentOrdMap::<(usize,i64),i64>::default();
    let mut seen=PersistentOrdSet::<Vec<i64,cfmd_allocator::NativeAllocation>>::default();
    let _witness_phase=first_witness.as_ref().map(|_|cfmd_allocator::AllocationPhase::start("first_witness1146_scan"));
    root.visit_certified_logical_occurrences1039(|handle,row|{
        if !structural_scan_class1188(spec,row,atoms,&mut class,&mut class_cache)?{return Ok(());}
        if let Some(witness)=first_witness{
            if !witness.equalities.iter().all(|&(a,b)|class[a]==class[b]){return Ok(());}
            let mut key=Vec::with_capacity_in(witness.columns.len(),cfmd_allocator::NativeAllocation);key.extend(witness.columns.iter().map(|&c|class[c]));
            if !seen.insert(key){return Ok(());}
        }
        let k=role.intern(&class);role.push_interned(0,handle,k);
        Ok(())
    })?;
    if spec.optional{class.clear();class.resize(spec.width,0);role.push_interned(1,None,Arc::new(class));}
    Ok(role.finish(false))
}

// The ordinary Carrier edge is admitted by the materialization publisher. The
// locator diff contributes births/retirements/relocations; the Carrier source
// handles also include same-locator raw updates (even equal Gamma classes).
fn structural_touched1188(old:&crate::DirectRelationRoot,new:&crate::DirectRelationRoot,
    edge:&kernel_semantics::CarrierCommitEffect)->Result<Vec<PayloadHandle1130,cfmd_allocator::NativeAllocation>,kernel_query::RelQueryError>{
    if old.relation()!=new.relation()||old.revision()>edge.source_revision()||new.revision()>edge.target_revision(){return Err(invalid_key_product1127());}
    let mut touched=Vec::new_in(cfmd_allocator::NativeAllocation);
    old.locations_map().visit_exact_changes(new.locations_map(),|h,_,_|touched.push(*h));
    for mutation in edge.mutations(){
        if mutation.owner()==kernel_model::CarrierOwner::Relation(old.relation()){
            if let Some(source)=mutation.source(){
                if source.revision!=edge.source_revision()||old.physical_id(source.occurrence).is_none(){return Err(invalid_key_product1127());}
                touched.push(source.occurrence);
            }
        }
    }
    touched.sort_unstable();touched.dedup();Ok(touched)
}

// A plain scan's membership is row-local. Surviving B1 identities retain
// their relative order on an ordinary Carrier edge; newly issued handles
// are merged at their exact target ranks. A witness scan is not row-local.
fn structural_patch_scan1188(spec:&StructuralRole1134,old:&crate::DirectRelationRoot,new:&crate::DirectRelationRoot,
    prior:&Arc<PayloadRole1130>,touched:&[PayloadHandle1130],may_reorder:bool,atoms:&mut Arc<ProductAtoms1142>)->Result<Arc<PayloadRole1130>,kernel_query::RelQueryError>{
    let _phase=cfmd_allocator::AllocationPhase::start("payload1188_scan_patch");
    let mut scratch=Vec::new_in(cfmd_allocator::NativeAllocation);
    let mut class=Vec::with_capacity_in(spec.width,cfmd_allocator::NativeAllocation);
    let mut class_cache=PersistentOrdMap::default();
    let mut removed=Vec::new_in(cfmd_allocator::NativeAllocation);
    let mut inserted=Vec::new_in(cfmd_allocator::NativeAllocation);
    let mut selected=|root:&crate::DirectRelationRoot,handle:PayloadHandle1130|->Result<Option<ProductClass1128>,kernel_query::RelQueryError>{
        if root.physical_id(handle).is_none(){return Ok(None);}
        let mut result=None;
        root.visit_certified_handle1188(handle,&mut scratch,|row|{
            if structural_scan_class1188(spec,row,atoms,&mut class,&mut class_cache)?{result=Some(Arc::new(class.clone()));}Ok(())
        })?;
        Ok(result)
    };
    for &handle in touched{
        let before=selected(old,handle)?;let after=selected(new,handle)?;
        if before==after && (!may_reorder || before.is_none()){continue;}
        if before.is_some(){removed.push(handle);}
        if let Some(class)=after{
            let rank=new.occurrence().logical_position_of_handle(handle).ok_or_else(invalid_key_product1127)?;
            inserted.push((rank,handle,class));
        }
    }
    if removed.is_empty()&&inserted.is_empty(){return Ok(Arc::clone(prior));}
    // Untouched identities keep their relative order on both certified edges.
    // Remove all touched selected occurrences before inserting in target order.
    // Search only the logarithmic rank path, not every survivor. The order
    // labels themselves remain unchanged across physical rank shifts.
    fn lower_bound(role:&PayloadRole1130,root:&crate::DirectRelationRoot,rank:usize)->Result<usize,kernel_query::RelQueryError>{
        let mut lo=0;let mut hi=role.rows.len();
        while lo<hi{let mid=lo+(hi-lo)/2;let row=&role.rows[mid];
            if row.branch!=0||root.occurrence().logical_position_of_handle(row.handle.ok_or_else(invalid_key_product1127)?).ok_or_else(invalid_key_product1127)?>=rank{hi=mid;}else{lo=mid+1;}}
        Ok(lo)
    }
    let mut result=(**prior).clone();
    for handle in removed{
        let rank=old.occurrence().logical_position_of_handle(handle).ok_or_else(invalid_key_product1127)?;
        let pos=lower_bound(&result,old,rank)?;
        if result.rows.get(pos).is_none_or(|r|r.branch!=0||r.handle!=Some(handle)){return Err(invalid_key_product1127());}
        result.remove_at1189(pos).ok_or_else(invalid_key_product1127)?;
    }
    inserted.sort_unstable_by_key(|r|r.0);
    for (rank,handle,class) in inserted{
        let pos=lower_bound(&result,new,rank)?;
        if result.rows.get(pos).is_some_and(|r|r.branch==0&&r.handle==Some(handle)){return Err(invalid_key_product1127());}
        result.insert_at1189(pos,0,handle,class);
    }
    if spec.optional&&result.rows.last().is_none_or(|r|r.branch!=1){return Err(invalid_key_product1127());}
    Ok(Arc::new(result))
}

fn structural_physical_leaf1192(axis:&StructuralRole1134)->Option<usize>{
    match axis.kind{
        StructuralRoleKind1134::Scan{leaf,..}=>Some(leaf),
        StructuralRoleKind1134::Difference{left_leaf,..}=>Some(left_leaf),
        StructuralRoleKind1134::RankSlice{leaf,..}|StructuralRoleKind1134::WitnessSlice1170{leaf,..}|StructuralRoleKind1134::TopKSlice1178{leaf,..}=>leaf,
        StructuralRoleKind1134::BilateralRankSlice1145{leaf,..}=>Some(leaf),
        _=>None,
    }
}

impl PayloadInput1130 {
    fn capture_structural1134(projection:PayloadProductProjection1130,roots:&BTreeMap<SemanticId,Arc<crate::DirectRelationRoot>>,revision:RevisionId,
        previous:Option<(&Self,&BTreeMap<SemanticId,Arc<crate::DirectRelationRoot>>)>,edge:Option<PayloadSourceTransition1193<'_>>) -> Result<Self,kernel_query::RelQueryError>{
        let _phase=cfmd_allocator::AllocationPhase::start("payload1134_structural_capture");
        let spec=projection.structural.as_ref().ok_or_else(invalid_key_product1127)?;
        let previous=previous.filter(|(p,_)|p.projection==projection);
        let mut atoms=previous.map(|(p,_)|&p.atoms).cloned().unwrap_or_default();
        let mut roles:Vec<Arc<PayloadRole1130>>=Vec::with_capacity(spec.roles.len());
        let mut build=StructuralBuild1136::default();
        let mut touched=BTreeMap::new();let mut patched=Vec::new_in(cfmd_allocator::MetadataAllocation);
        for (i,axis) in spec.roles.iter().enumerate(){
            let role=match &axis.kind{
                StructuralRoleKind1134::Scan{relation,first_witness,..}=>{
                    let root=roots.get(relation).ok_or_else(invalid_key_product1127)?;
                    if root.revision()>revision{return Err(invalid_key_product1127());}
                    if let Some((old,old_roots))=previous{
                        let prior=old_roots.get(relation).ok_or_else(invalid_key_product1127)?;
                        if root.shares_passthrough_content1118(prior){roles.push(Arc::clone(&old.roles[i]));continue;}
                        if let Some(edge)=edge.filter(|_|first_witness.is_none()){
                            let changes=match touched.entry(*relation){
                                std::collections::btree_map::Entry::Occupied(e)=>e.into_mut(),
                                std::collections::btree_map::Entry::Vacant(e)=>e.insert(match edge{
                                    PayloadSourceTransition1193::Carrier(effect)=>(structural_touched1188(prior,root,effect)?,false),
                                    PayloadSourceTransition1193::Migration(delta)=>{
                                        let (changed,may_reorder)=delta.relation_changes(*relation,prior,root).ok_or_else(invalid_key_product1127)?;
                                        if changed.windows(2).any(|p|p[0]>=p[1])||changed.iter().any(|&h|prior.physical_id(h).is_none()&&root.physical_id(h).is_none()){return Err(invalid_key_product1127());}
                                        let mut handles=Vec::new_in(cfmd_allocator::NativeAllocation);handles.extend_from_slice(changed);
                                        (handles,may_reorder&&!root.occurrence().shares_handle_order1098(prior.occurrence()))
                                    }
                                })
                            };
                            roles.push(structural_patch_scan1188(axis,prior,root,&old.roles[i],&changes.0,changes.1,&mut atoms)?);patched.push(i);continue;
                        }
                    }
                    structural_scan_role1134(axis,root,&mut atoms)?
                }
                StructuralRoleKind1134::Choice=>{
                    if let Some((old,_))=previous{roles.push(Arc::clone(&old.roles[i]));continue;}
                    structural_control_role1134(axis,&roles,&mut build,&atoms)?
                }
                StructuralRoleKind1134::SemanticKey{source,columns}=>{
                    if let Some((old,_))=previous{roles.push(projected_control_patch1192(axis,&roles,&old.roles,&old.roles[i],&mut atoms)?);patched.push(i);continue;}
                    let mut words=Vec::new_in(cfmd_allocator::NativeAllocation);
                    for (column,codec,transform) in columns{if *transform==kernel_query::ClassTransform1144::Identity{continue;}
                        words.clear();words.extend(roles[*source].classes.keys().filter(|k|k[0]==1).map(|k|k[*column]));words.sort_unstable();words.dedup();
                        for &word in &words{ProductAtoms1142::intern_class1144(&mut atoms,codec,transform,word)?;}
                    }structural_control_role1134(axis,&roles,&mut build,&atoms)?
                }
                StructuralRoleKind1134::Mux{..}=>{
                    if let Some((old,_))=previous{roles.push(projected_control_patch1192(axis,&roles,&old.roles,&old.roles[i],&mut atoms)?);patched.push(i);continue;}
                    structural_control_role1134(axis,&roles,&mut build,&atoms)?
                }
                StructuralRoleKind1134::Anti{..}=>{
                    if let Some((old,_))=previous{roles.push(AntiSupport1205::patch(axis,&roles,&old.roles,&old.roles[i],&atoms)?);patched.push(i);continue;}
                    structural_control_role1134(axis,&roles,&mut build,&atoms)?
                }
                StructuralRoleKind1134::Difference{..}=>{
                    if let Some((old,_))=previous{roles.push(DifferenceSupport1206::patch(axis,&roles,&old.roles,&old.roles[i],&atoms)?);patched.push(i);continue;}
                    structural_control_role1134(axis,&roles,&mut build,&atoms)?
                }
                StructuralRoleKind1134::SetDifference1176{start,left,right,columns}=>{
                    if let Some((old,_))=previous{if (*start..i).all(|a|Arc::ptr_eq(&roles[a],&old.roles[a])){roles.push(Arc::clone(&old.roles[i]));continue;}}
                    for source in [*left,*right]{for row in roles[source].rows.iter().filter(|r|r.class[0]==1){
                        for (c,(codec,transform)) in columns.iter().enumerate(){ProductAtoms1142::intern_class1144(&mut atoms,codec,transform,row.class[c+2])?;}
                    }}
                    structural_control_role1134(axis,&roles,&mut build,&atoms)?
                }
                StructuralRoleKind1134::TopKAxis1178{cut}|StructuralRoleKind1134::TopKSlice1178{cut,..}=>{
                    if let Some((old,_))=previous{if (cut.reduction.start..cut.reduction.end).all(|a|Arc::ptr_eq(&roles[a],&old.roles[a])){roles.push(Arc::clone(&old.roles[i]));continue;}}
                    structural_control_role1134(axis,&roles,&mut build,&atoms)?
                }
                StructuralRoleKind1134::Reduction1171{cut}=>{
                    if let Some((old,_))=previous{
                        if (cut.start..cut.end).all(|a|Arc::ptr_eq(&roles[a],&old.roles[a])){roles.push(Arc::clone(&old.roles[i]));continue;}
                        if matches!(&old.roles[i].reduction1194,Some(ReductionState1195::Component(_))){
                            roles.push(ReductionComponentSupport1201::patch(axis,cut,&roles,&old.roles,&old.roles[i],&atoms)?);patched.push(i);continue;
                        }
                        if matches!(&old.roles[i].reduction1194,Some(ReductionState1195::Junction(_))){
                            roles.push(ReductionJunctionSupport1196::patch(axis,cut,&roles,&old.roles,&old.roles[i],&atoms)?);patched.push(i);continue;
                        }
                        if let Some(plan)=ReductionPartition1194::compile(cut)?{
                            roles.push(ReductionSupport1194::patch(axis,cut,&plan,&roles,&old.roles,&old.roles[i],&atoms)?);patched.push(i);continue;
                        }
                        if let Some(plan)=ReductionPartition1194::separator1195(cut)?{
                            roles.push(ReductionSeparatorSupport1195::patch(axis,cut,&plan,&roles,&old.roles,&old.roles[i],&atoms)?);patched.push(i);continue;
                        }
                    }
                    structural_control_role1134(axis,&roles,&mut build,&atoms)?
                }
                StructuralRoleKind1134::WitnessSlice1170{cut,..}=>{
                    if let Some((old,_))=previous{if (cut.start..cut.end).all(|a|Arc::ptr_eq(&roles[a],&old.roles[a])){roles.push(Arc::clone(&old.roles[i]));continue;}}
                    structural_control_role1134(axis,&roles,&mut build,&atoms)?
                }
                StructuralRoleKind1134::BilateralRankSlice1145{cut,..}|StructuralRoleKind1134::BilateralRankNode1145{cut}|StructuralRoleKind1134::BilateralRankThreshold1145{cut}|StructuralRoleKind1134::BilateralOverlapNode1147{cut}|StructuralRoleKind1134::BilateralOverlapFrequency1147{cut}|StructuralRoleKind1134::RankSlice{cut,..}|StructuralRoleKind1134::RankClass{cut}|StructuralRoleKind1134::RankSymbol{cut,..}|StructuralRoleKind1134::RankLookupSymbol{cut,..}|StructuralRoleKind1134::RankLookupTransition{cut,..}|StructuralRoleKind1134::RankTransition{cut,..}|StructuralRoleKind1134::RankGuard{cut,..}|StructuralRoleKind1134::RankBin{cut,..}=>{
                    if let Some((old,_))=previous{if (cut.left_start..cut.end).all(|a|Arc::ptr_eq(&roles[a],&old.roles[a])){roles.push(Arc::clone(&old.roles[i]));continue;}}
                    if cut.fiber_rank1209(){
                        if let Some((old,_))=previous{
                            let state=old.roles[cut.end].rank_cut1207.as_ref().ok_or_else(invalid_key_product1127)?;
                            if i==cut.end{build.local_rank_cuts1208.insert(cut.end,state.patch(cut,&roles,&old.roles)?);}
                            let next=build.local_rank1208(cut,&roles)?;
                            roles.push(next.fiber_patch1209(axis,cut,&roles,&old.roles,&old.roles[i],state,&atoms)?);
                            patched.push(i);continue;
                        }
                    }
                    if i==cut.end{
                        if let Some((old,_))=previous{
                            if let Some(state)=&old.roles[i].rank_cut1207{
                                let geometry=state.patch(cut,&roles,&old.roles)?.render(cut,&roles)?;
                                build.rank_cuts.insert(cut.end,Arc::new(geometry));
                            }
                        }
                    }
                    structural_control_role1134(axis,&roles,&mut build,&atoms)?
                }
            };
            if let Some((old,_))=previous{if role.rank_cut1207.is_none()&&role==*old.roles[i]{roles.push(Arc::clone(&old.roles[i]));continue;}}
            roles.push(Arc::new(role));
        }
        let mut input=Self::from_roles_reusing1131(revision,projection,roles,previous.map(|(p,_)|p),PayloadAdmission1191::SourceIssued{patched:&patched})?;
        input.atoms=atoms;Ok(input)
    }

    fn validate_structural1134(spec:&StructuralProduct1134,roles:&[Arc<PayloadRole1130>],atoms:&ProductAtoms1142)->Result<(),kernel_query::RelQueryError>{
        if spec.roles.len()!=roles.len(){return Err(invalid_key_product1127());}
        for (axis,role) in spec.roles.iter().zip(roles){
            if role.rows.iter().any(|r|r.class.len()!=axis.width){return Err(invalid_key_product1127());}
            match axis.kind{
                StructuralRoleKind1134::Scan{ref codecs,ref class_keys,ref first_witness,..}=>{
                    let mut units=0;
                    let mut seen=PersistentOrdSet::<Vec<i64,cfmd_allocator::NativeAllocation>>::default();
                    for row in &role.rows{
                        if row.branch==0{
                            if row.handle.is_none()||row.class[0]!=1||row.class.len()!=codecs.len()+1+class_keys.len()||!codecs.iter().zip(&row.class[1..]).all(|(c,&v)|atoms.valid(c,v))||!structural_keep1134(axis,&row.class,atoms)?||!class_keys.iter().enumerate().all(|(i,(column,codec,transform))|atoms.class_word1144(codec,transform,row.class[*column])==Ok(row.class[codecs.len()+1+i])){return Err(invalid_key_product1127());}
                            if let Some(witness)=first_witness{
                                if !witness.equalities.iter().all(|&(a,b)|row.class[a]==row.class[b]){return Err(invalid_key_product1127());}
                                let mut key=Vec::with_capacity_in(witness.columns.len(),cfmd_allocator::NativeAllocation);key.extend(witness.columns.iter().map(|&c|row.class[c]));
                                if !seen.insert(key){return Err(invalid_key_product1127());}
                            }
                        }else{
                            if row.branch!=1||!axis.optional||row.handle.is_some()||row.class.iter().any(|&v|v!=0){return Err(invalid_key_product1127());}
                            units+=1;
                        }
                    }
                    if units!=usize::from(axis.optional){return Err(invalid_key_product1127());}
                }
                _=>{}
            }
        }
        Ok(())
    }

    fn qualified_at1134(&self,positions:&[usize])->Vec<(usize,PayloadHandle1130)>{
        if let Some(spec)=&self.projection.structural{
            spec.roles.iter().zip(positions).enumerate().filter_map(|(i,(axis,&p))|{
                let leaf=structural_physical_leaf1192(axis)?;
                let row=&self.roles[i].rows[p];(row.branch==0).then(||(leaf,row.handle.expect("certified physical provenance")))
            }).collect()
        }else{
            positions.iter().enumerate().map(|(i,&p)|{let row=&self.roles[i].rows[p];(row.branch,row.handle.expect("certified physical occurrence"))}).collect()
        }
    }
}

#[cfg(test)]
#[test]
fn cont1135_difference_exact_prefix_and_saturation(){
    fn role(values:&[[i64;3]])->Arc<PayloadRole1130>{
        let mut role=PayloadRole1130::default();for (slot,values) in values.iter().enumerate(){
            let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.extend_from_slice(values);
            role.push_interned(0,PayloadHandle1130{slot,generation:23},Arc::new(class));
        }role.finish(false);Arc::new(role)
    }
    let left=role(&[[1,7,0],[1,8,0],[1,7,0],[1,7,0],[0,0,0]]);
    let right=role(&[[1,7,0],[0,0,0]]);
    let other=role(&[[1,9,0],[1,9,0],[0,0,0]]);
    let spec=|edges|StructuralRole1134{kind:StructuralRoleKind1134::Difference{left_role:0,left_leaf:0,left_columns:vec![1,2],left_equalities:vec![],right_output:vec![(1,1),(1,2)],right_gate:(1,0),probe_start:1,probe_edges:edges},width:4,optional:true,predicates:vec![],atom_predicates:vec![],order_predicates:vec![]};
    let out=structural_difference_role1135(&spec(vec![((1,0),(2,0)),((1,2),(2,2))]),&[Arc::clone(&left),Arc::clone(&right),other],&ProductAtoms1142::default()).unwrap();
    assert_eq!(out.rows.iter().filter(|r|r.branch==0).map(|r|r.handle.unwrap().slot).collect::<Vec<_>>(),vec![1,3]);
    assert_eq!(out.rows.last().unwrap().branch,1);
    let dense=role(&[[1,9,0];64]);let mut prior=vec![left,right];prior.extend(std::iter::repeat_n(dense,11));
    let edges=(2..prior.len()).flat_map(|i|[((i-1,0),(i,0)),((i-1,2),(i,2))]).collect();
    let out=structural_difference_role1135(&spec(edges),&prior,&ProductAtoms1142::default()).unwrap();
    assert_eq!(out.rows.iter().filter(|r|r.branch==0).map(|r|r.handle.unwrap().slot).collect::<Vec<_>>(),vec![1]);
}

#[cfg(test)]
#[test]
fn cont1170_hidden_witness_tree_oracle(){
    fn role(rows:&[[i64;2]])->Arc<PayloadRole1130>{
        let mut role=PayloadRole1130::default();for (i,r) in rows.iter().enumerate(){let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.extend([1,r[0],r[1]]);role.push(PayloadHandle1130{slot:i,generation:1},class);}
        role.finish(false);Arc::new(role)
    }
    let symbols=[[0,0],[0,1],[1,0],[1,1]];let mut sequences=vec![Vec::new()];
    for a in symbols{sequences.push(vec![a]);for b in symbols{sequences.push(vec![a,b]);}}
    let roles=sequences.iter().map(|r|role(r)).collect::<Vec<_>>();let mut cases=0;
    for edges in [[((0,2),(1,1)),((1,2),(2,2))],[((0,2),(2,1)),((1,2),(2,2))]]{for visible in 0..3{for local in [false,true]{
        let mut adj=vec![Vec::<(usize,Vec<(usize,usize)>)>::new();3];for &((a,ac),(b,bc)) in &edges{adj[a].push((b,vec![(ac,bc)]));adj[b].push((a,vec![(bc,ac)]));}
        let mut children=vec![Vec::new();3];let mut pending=vec![visible];let mut seen=[false;3];seen[visible]=true;while let Some(parent)=pending.pop(){for (child,columns) in &adj[parent]{if seen[*child]{continue;}seen[*child]=true;pending.push(*child);children[parent].push((*child,columns.clone()));}}
        let equalities=vec![vec![],if local{vec![(1,2)]}else{vec![]},vec![]];let cut=FirstWitnessCut1170{start:0,end:3,geometry:FirstWitnessGeometry1174::Tree{visible,keys:vec![1],equalities,children}};
        for a in 0..roles.len(){for b in 0..roles.len(){for c in 0..roles.len(){
            let input=[Arc::clone(&roles[a]),Arc::clone(&roles[b]),Arc::clone(&roles[c])];let mut expected=Vec::new();let mut emitted=BTreeSet::new();
            for i in 0..input[0].rows.len(){for j in 0..input[1].rows.len(){for k in 0..input[2].rows.len(){
                let p=[i,j,k];let row=|axis:usize,column:usize|input[axis].rows[p[axis]].class[column];if local&&row(1,1)!=row(1,2){continue;}if !edges.iter().all(|&((a,ac),(b,bc))|row(a,ac)==row(b,bc)){continue;}if emitted.insert(row(visible,1)){expected.push(p);}
            }}}
            let actual=witness_coordinates1174(&cut,&input).unwrap();assert_eq!(actual.iter().map(|p|<[usize;3]>::try_from(p.as_slice()).unwrap()).collect::<Vec<_>>(),expected);cases+=1;
        }}}
    }}}
    println!("CONT1170_WITNESS_ORACLE cases={cases} PASS");
}

#[cfg(test)]
#[test]
fn cont1170_hidden_witness_dense_class_n4096(){
    let n=4096;let mut input=Vec::new();for axis in 0..3{let mut role=PayloadRole1130::default();for i in 0..n{let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.extend([1,if axis==0{i as i64}else{0},7]);role.push(PayloadHandle1130{slot:i,generation:1},class);}role.finish(false);input.push(Arc::new(role));}
    let cut=FirstWitnessCut1170{start:0,end:3,geometry:FirstWitnessGeometry1174::Tree{visible:0,keys:vec![1],equalities:vec![vec![];3],children:vec![vec![(1,vec![(2,2)])],vec![(2,vec![(2,2)])],vec![]]}};
    let before=cfmd_allocator::KernelAllocationCensus::snapshot();let start=std::time::Instant::now();let out=witness_coordinates1174(&cut,&input).unwrap();let elapsed=start.elapsed();let after=cfmd_allocator::KernelAllocationCensus::snapshot();
    assert_eq!(out.len(),n);for (i,p) in out.iter().enumerate(){assert_eq!(p.as_slice(),&[i,0,0]);}
    println!("CONT1170_WITNESS_DENSE n={n} input_join_mass={} classes={} ms={:.3} native_requested={} PASS",(n as u64).pow(3),out.len(),elapsed.as_secs_f64()*1000.,after.native.requested_bytes-before.native.requested_bytes);
}

#[cfg(test)]
#[test]
fn cont1178_top_k_exact_wide_mass(){
    let mut registry=kernel_semantics::SemanticRegistry::default();
    let id=kernel_types::SemanticId::new(1);let mut environment=kernel_schema::SemanticEnvironment::new(kernel_types::SemanticEnvId::new(1));
    environment.pin_module(id,registry.install_ordering(kernel_semantics::OrderingModule::I64Ascending));
    let context=kernel_schema::SemanticContext{schema:kernel_schema::Schema::new(kernel_types::SchemaRevisionId::new(1)),environment};
    let mut roles=Vec::new();
    for i in 0..6{let mut role=PayloadRole1130::default();for p in 0..4096{let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.extend([1,1,if i==0{(p%2) as i64}else{0}]);role.push_interned(0,PayloadHandle1130{slot:p,generation:1},Arc::new(class));}role.finish(false);roles.push(Arc::new(role));}
    let mut edges=Vec::new();for i in 1..6{edges.extend([((0,0),(i,0)),((0,1),(i,1))]);}
    let mut cut=TopKCut1178{reduction:ReductionCut1171{start:0,end:6,gate:(0,0),edges,hidden:vec![false;6],keys:vec![(0,2)],raw:vec![(0,2)],result:ReductionResult1174::Count},output_roles:vec![0],codec:ProductWord1142::I64,ordering:registry.compile_ordering(&context,id).unwrap(),direction:kernel_query::OrderDirection::Ascending,k:usize::MAX};
    let atoms=ProductAtoms1142::default();let selected=TopKSelection1178::build(&cut,&roles,&atoms).unwrap();assert_eq!(selected.classes,1);assert_eq!(selected.ranks,BTreeMap::from([(0,1)]));
    cut.direction=kernel_query::OrderDirection::Descending;let selected=TopKSelection1178::build(&cut,&roles,&atoms).unwrap();assert_eq!(selected.ranks,BTreeMap::from([(1,1)]));
    cut.k=0;assert!(TopKSelection1178::build(&cut,&roles,&atoms).unwrap().ranks.is_empty());
    println!("CONT1178_TOP_K_WIDE input_mass=2^72 class_mass=2^71 max_k={} PASS",usize::MAX);
}

#[cfg(test)]
#[test]
fn cont1192_projected_control_delta_n4096(){
    use kernel_query::ClassTransform1144;
    let n=4096usize;
    let make_class=|key:i64,extra:i64|{let mut c=Vec::new_in(cfmd_allocator::NativeAllocation);c.extend([1,key,extra]);Arc::new(c)};
    let handle=|slot|PayloadHandle1130{slot,generation:1};
    let source=|offset:i64|{let mut b=PayloadRoleBuilder1190::default();for p in 0..n{b.push_shared(0,handle(p),make_class(p as i64+offset,p as i64%17));}Arc::new(b.finish(false))};
    let spec=|kind,width|StructuralRole1134{kind,width,optional:true,predicates:vec![],atom_predicates:vec![],order_predicates:vec![]};
    let specs=[spec(StructuralRoleKind1134::SemanticKey{source:0,columns:vec![(1,ProductWord1142::I64,ClassTransform1144::Identity)]},3),spec(StructuralRoleKind1134::Mux{left:(0,1),right:(1,1)},6),spec(StructuralRoleKind1134::Mux{left:(0,1),right:(0,1)},6)];
    let mut sources=vec![source(0),source(4096)];let mut atoms=Arc::new(ProductAtoms1142::default());
    let full=|s:&StructuralRole1134,rs:&[Arc<PayloadRole1130>],a:&ProductAtoms1142|Arc::new(projected_control_full1192(s,rs,a).unwrap());
    let mut roles=specs.iter().map(|s|full(s,&sources,&atoms)).collect::<Vec<_>>();
    // Independent truth: enumerate distinct source raw classes, then project
    // keys by arm; full producer and patched producer are both checked.
    let verify=|index:usize,rs:&[Arc<PayloadRole1130>],role:&PayloadRole1130|{
        let mut expected=Vec::new();let mut excess=BTreeMap::new();
        let arms=if index==0{vec![0]}else if index==1{vec![0,1]}else{vec![0,0]};
        for (arm,source) in arms.into_iter().enumerate(){
            let distinct=rs[source].rows.iter().filter(|r|r.class[0]==1).map(|r|(r.class[1],r.class[2])).collect::<BTreeSet<_>>();
            let mut keys=BTreeMap::new();for (k,_) in distinct{*keys.entry(k).or_insert(0usize)+=1;}
            for (k,count) in keys{let class=if index==0{vec![1,k,k]}else if arm==0{vec![1,1,0,k,0,k]}else{vec![1,0,1,0,k,k]};if count>1{excess.insert(class.clone(),count-1);}expected.push(class);}
        }
        expected.push(vec![0;specs[index].width]);assert!(role.rows.iter().all(|r|r.branch==0&&r.handle.is_none()));
        assert_eq!(role.rows.iter().map(|r|r.class.to_vec()).collect::<Vec<_>>(),expected);
        assert_eq!(role.projection_excess1192.iter().map(|(k,n)|(k.to_vec(),*n)).collect::<BTreeMap<_,_>>(),excess);
    };
    for (i,r) in roles.iter().enumerate(){verify(i,&sources,r);}
    let pinned=roles.clone();let old_sources=sources.clone();
    let mut changed=(*sources[0]).clone();changed.remove_at1189(17).unwrap();changed.insert_at1189(0,0,handle(n),make_class(-1,777));sources[0]=Arc::new(changed);
    take_projected_control_work1192();
    let before=cfmd_allocator::KernelAllocationCensus::snapshot();
    roles=specs.iter().zip(&roles).map(|(s,r)|projected_control_patch1192(s,&sources,&old_sources,r,&mut atoms).unwrap()).collect();
    let after=cfmd_allocator::KernelAllocationCensus::snapshot();
    let work=take_projected_control_work1192();assert_eq!(work.full_builds,0);assert_eq!(work.patches,3);assert_eq!(work.diff_callbacks,8);assert_eq!(work.presence_changes,8);assert_eq!(work.row_changes,8);
    for (i,r) in roles.iter().enumerate(){verify(i,&sources,r);assert_eq!(**r,*full(&specs[i],&sources,&atoms));}
    let shared=roles[0].rows.0.shared_structural_node_count_with(&pinned[0].rows.0);let pages=roles[0].rows.0.structural_node_count();
    assert!(shared>pages*9/10);assert_eq!(pinned[0].rows.len(),n+1);assert_eq!(pinned[0].rows[17].class[1],17);assert_eq!(roles[0].rows[0].class[1],-1);
    let view=TreeRole1131::new(&pinned[0],3,&BTreeSet::from([1,2]),&[1],false);let next=view.patch1189(&roles[0]);let fresh=TreeRole1131::new(&roles[0],3,&BTreeSet::from([1,2]),&[1],false);assert_eq!(next,fresh);
    let mut seed=1192u64;let mut unchanged=0;let mut count_only=0;
    for step in 0..128usize{
        let old_sources=sources.clone();let old_roles=roles.clone();let source=step%2;let mut r=(*sources[source]).clone();seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);let at=(seed as usize)%r.rows.len();let c=Arc::clone(&r.rows[at].class);
        match step%8{
            0=>r.insert_at1189(at,0,handle(n+1+step),c),
            1=>r.insert_at1189(at,0,handle(n+1+step),make_class(c[1],10000+step as i64)),
            2=>{r.remove_at1189(at).unwrap();},
            3=>{r.remove_at1189(at).unwrap();r.insert_at1189(at,0,handle(n+1+step),make_class(c[1],20000+step as i64));},
            4=>r.insert_at1189(at,0,handle(n+1+step),make_class(-1000-step as i64,0)),
            5=>{r.remove_at1189(at).unwrap();r.insert_at1189(at,0,handle(n+1+step),make_class(10000+step as i64,0));},
            6=>{r.remove_at1189(0).unwrap();},
            _=>r.insert_at1189(at,0,handle(n+1+step),make_class(0,step as i64)),
        }
        sources[source]=Arc::new(r);
        for (i,s) in specs.iter().enumerate(){roles[i]=projected_control_patch1192(s,&sources,&old_sources,&old_roles[i],&mut atoms).unwrap();verify(i,&sources,&roles[i]);assert_eq!(*roles[i],*full(s,&sources,&atoms));
            if Arc::ptr_eq(&roles[i],&old_roles[i]){unchanged+=1;}else if roles[i].rows.0.shares_root_with(&old_roles[i].rows.0){count_only+=1;}
        }
    }
    assert!(unchanged>0&&count_only>0);
    println!("CONT1192_PROJECTED_CONTROL n={n} checks={} shared={shared}/{pages} persistent_requested={} metadata_requested={} native_requested={} unchanged={unchanged} count_only={count_only} work={work:?} PASS",128*specs.len(),after.persistent.requested_bytes-before.persistent.requested_bytes,after.metadata.requested_bytes-before.metadata.requested_bytes,after.native.requested_bytes-before.native.requested_bytes);
}

#[cfg(test)]
#[test]
fn cont1192_control_provenance_codec(){
    let class=|values:&[i64]|{let mut c=Vec::new_in(cfmd_allocator::NativeAllocation);c.extend_from_slice(values);Arc::new(c)};
    let physical=PayloadHandle1130{slot:0,generation:0};let mut role=PayloadRole1130::default();role.push_shared(0,physical,class(&[1,7]));role.push_shared(1,None,class(&[0,0]));
    let role=Arc::new(role);let mut bytes=Vec::new();encode_role1129(&mut bytes,&role,None,true).unwrap();let mut reader=HistoryReader1129(&bytes);let decoded=decode_role1129(&mut reader,2,false,None,2).unwrap();assert_eq!(decoded,role);assert!(reader.0.is_empty());
    let axis=StructuralRole1134{kind:StructuralRoleKind1134::Scan{relation:SemanticId::new(1),leaf:0,codecs:vec![ProductWord1142::I64],class_keys:vec![],first_witness:None},width:2,optional:true,predicates:vec![],atom_predicates:vec![],order_predicates:vec![]};
    let spec=StructuralProduct1134{roles:vec![axis],output_codecs:vec![ProductWord1142::I64],output_classes:vec![(0,1)]};
    let atoms=ProductAtoms1142::default();assert!(PayloadInput1130::validate_structural1134(&spec,&[decoded],&atoms).is_ok());
    // Reserved no-handle word cannot be substituted for an active scan; a
    // formerly positional neutral handle is rejected by independent admission.
    for (offset,word) in [(16,u64::MAX),(64,1),(72,1)]{let mut forged=bytes.clone();forged[offset..offset+8].copy_from_slice(&word.to_le_bytes());assert!(decode_role1129(&mut HistoryReader1129(&forged),2,false,None,2).is_err());}
    let mut obsolete=bytes.clone();obsolete[56..64].copy_from_slice(&0u64.to_le_bytes());let decoded=decode_role1129(&mut HistoryReader1129(&obsolete),2,false,None,2).unwrap();assert!(PayloadInput1130::validate_structural1134(&spec,&[decoded],&atoms).is_err());
    let mut next=(*role).clone();next.insert_at1189(0,0,PayloadHandle1130{slot:1,generation:2},class(&[1,3]));let mut patch=Vec::new();encode_role1129(&mut patch,&next,Some(&role),true).unwrap();let decoded=decode_role1129(&mut HistoryReader1129(&patch),2,false,Some(&role),2).unwrap();assert_eq!(*decoded,next);assert!(decoded.rows.last().unwrap().handle.is_none());
    println!("CONT1192_CONTROL_PROVENANCE physical_and_neutral=1 forged_rejected=4 copy=1 PASS");
}
