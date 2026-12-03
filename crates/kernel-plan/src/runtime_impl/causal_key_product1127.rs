/// Source-qualified, immutable right B1 class coordinates. Every left run of
/// this class and publication shares this owner; no Cartesian tuple array.
#[derive(Debug, Clone, PartialEq, Eq)]
struct KeyProductAxis1127 {
    revision: RevisionId,
    key: i64,
    handles: Vec<Vec<kernel_types::StableRowHandle, cfmd_allocator::NativeAllocation>, cfmd_allocator::NativeAllocation>,
    suffix_mass: u64,
}

type ProductClass1128 = Arc<Vec<i64, cfmd_allocator::NativeAllocation>>;

#[derive(Debug, Clone, PartialEq, Eq)]
struct KeyProductRun1127 {
    left: kernel_types::StableRowHandle,
    class: ProductClass1128,
    right: Arc<KeyProductAxis1127>,
    first: u64,
    end: u64,
}
impl KeyProductRun1127 {
    fn mass(&self) -> u64 { self.end - self.first }
    fn row(&self) -> kernel_query::Row { self.class.iter().copied().map(Value::I64).collect() }
    fn coordinate(&self, rank: u64) -> Option<Vec<kernel_types::StableRowHandle>> {
        if rank >= self.mass() { return None; }
        let mut rank = self.first.checked_add(rank)?;
        let mut result = vec![self.left; self.right.handles.len() + 1];
        for (index, role) in self.right.handles.iter().enumerate().rev() {
            let radix = u64::try_from(role.len()).ok()?;
            result[index + 1] = *role.get(usize::try_from(rank % radix).ok()?)?;
            rank /= radix;
        }
        (rank == 0).then_some(result)
    }
}

/// Borrowed signed endpoint range. Negative ranges identify the endpoint's
/// net surplus, not the historical FIFO victims. Binary threshold ranges
/// address a filtered right axis; uniform ranges address a mixed-radix slice.
#[derive(Clone, Copy, Debug)]
enum ProductRangeKind1128<'a> { Uniform(&'a KeyProductRun1127), Payload(&'a PayloadSection1130,&'a PayloadRun1130) }
#[derive(Clone, Copy, Debug)]
pub struct ProductOutputRange1128<'a> { kind: ProductRangeKind1128<'a> }
impl ProductOutputRange1128<'_> {
    pub fn revision(&self)->RevisionId{match self.kind{ProductRangeKind1128::Uniform(r)=>r.right.revision,ProductRangeKind1128::Payload(s,_)=>s.source.revision}}
    pub fn join_key(&self)->Option<i64>{match self.kind{ProductRangeKind1128::Uniform(r)=>Some(r.right.key),ProductRangeKind1128::Payload(s,r)=>s.source.tree.is_none().then(||s.source.roles[0].rows[r.left].class[0])}}
    pub fn join_edges(&self)->Option<&[((usize,usize),(usize,usize))]>{match self.kind{ProductRangeKind1128::Uniform(_)=>None,ProductRangeKind1128::Payload(s,_)=>s.source.tree.as_ref().map(|_|s.source.projection.tree_edges.as_slice())}}
    pub fn uniform_output_class(&self)->Option<&[i64]>{match self.kind{ProductRangeKind1128::Uniform(r)=>Some(r.class.as_slice()),ProductRangeKind1128::Payload(..)=>None}}
    /// In a structural choice range, the first physical handle of the first coordinate.
    /// It need not be fixed for the whole range; use qualified_coordinate_at1133.
    pub fn left(&self)->kernel_types::StableRowHandle{match self.kind{ProductRangeKind1128::Uniform(r)=>r.left,ProductRangeKind1128::Payload(s,r)=>if s.source.projection.structural.is_some(){s.coordinate(r,0).expect("nonempty structural range")[0]}else{s.source.roles[0].rows[r.left].handle.expect("certified physical occurrence")}}}
    pub fn is_structural1134(&self)->bool{matches!(self.kind,ProductRangeKind1128::Payload(s,_) if s.source.projection.structural.is_some())}
    pub fn right_arity(&self)->usize{match self.kind{ProductRangeKind1128::Uniform(r)=>r.right.handles.len(),ProductRangeKind1128::Payload(s,_)=>s.source.projection.structural.as_ref().map_or(s.source.roles.len(),|p|p.roles.iter().filter(|a|matches!(a.kind,kernel_query::StructuralRoleKind1134::Scan{..})).count())-1}}
    pub fn uniform_right_axis(&self,ordinal:usize)->Option<&[kernel_types::StableRowHandle]>{match self.kind{ProductRangeKind1128::Uniform(r)=>r.right.handles.get(ordinal).map(|axis|axis.as_slice()),ProductRangeKind1128::Payload(..)=>None}}
    pub fn mixed_radix_suffix_range(&self)->Option<std::ops::Range<u64>>{match self.kind{ProductRangeKind1128::Uniform(r)=>Some(r.first..r.end),ProductRangeKind1128::Payload(..)=>None}}
    pub fn mass(&self)->u64{match self.kind{ProductRangeKind1128::Uniform(r)=>r.mass(),ProductRangeKind1128::Payload(_,r)=>r.mass}}
    /// Branch ordinal within each logical role, followed by the physical B1 handle.
    /// Structural products use absolute AST leaf ordinals and omit inactive/control axes.
    pub fn qualified_coordinate_at1133(&self,rank:u64)->Option<Vec<(usize,kernel_types::StableRowHandle)>>{
        match self.kind{ProductRangeKind1128::Uniform(r)=>Some(r.coordinate(rank)?.into_iter().map(|h|(0,h)).collect()),ProductRangeKind1128::Payload(s,r)=>s.qualified_coordinate1133(r,rank)}
    }
    /// Physical handles only; Union axes require qualified_coordinate_at1133 for identity.
    pub fn coordinate_at(&self,rank:u64)->Option<Vec<kernel_types::StableRowHandle>>{match self.kind{ProductRangeKind1128::Uniform(r)=>r.coordinate(rank),ProductRangeKind1128::Payload(s,r)=>s.coordinate(r,rank)}}
    pub fn row_at(&self,rank:u64)->Option<kernel_query::Row>{match self.kind{ProductRangeKind1128::Uniform(r)=>(rank<r.mass()).then(||r.row()),ProductRangeKind1128::Payload(s,r)=>s.row_at(r,rank)}}
}

/// Publication owns the same immutable product ranges as the causal producer.
/// No output rows are synthesized until an explicit row visitor requests them.
#[derive(Debug, Clone, PartialEq, Eq)]
struct UniformProductPublication1128 {
    sections: [Vec<KeyProductRun1127, cfmd_allocator::NativeAllocation>; 2],
    totals: [u64; 2],
}
impl Default for UniformProductPublication1128 {
    fn default() -> Self { Self { sections: std::array::from_fn(|_| Vec::new_in(cfmd_allocator::NativeAllocation)), totals: [0;2] } }
}
impl UniformProductPublication1128 {
    fn push(&mut self, negative: bool, run: KeyProductRun1127) -> Result<(), kernel_query::RelQueryError> {
        let i=usize::from(negative);
        let total=self.totals[i].checked_add(run.mass()).ok_or(kernel_query::RelQueryError::DerivedIdentityExhausted)?;
        // Match the existing explicit Vec observation domain, without visiting rows.
        if usize::try_from(total).ok().is_none_or(|n| n > (isize::MAX as usize)/std::mem::size_of::<kernel_query::Row>()) {
            return Err(kernel_query::RelQueryError::DerivedIdentityExhausted);
        }
        self.totals[i]=total;self.sections[i].push(run);Ok(())
    }
    fn visit_ranges(&self, negative: bool, mut visit: impl FnMut(ProductOutputRange1128<'_>)) {
        for run in &self.sections[usize::from(negative)] { visit(ProductOutputRange1128{kind:ProductRangeKind1128::Uniform(run)}); }
    }
    fn visit_weighted(&self, negative: bool, mut visit: impl FnMut(u64, &kernel_query::Row)) {
        let mut pending: Option<(&ProductClass1128,u64)>=None;
        for run in &self.sections[usize::from(negative)] {
            if let Some((class,mass))=&mut pending {
                if *class==&run.class { *mass+=run.mass(); continue; }
                let row=class.iter().copied().map(Value::I64).collect();visit(*mass,&row);
            }
            pending=Some((&run.class,run.mass()));
        }
        if let Some((class,mass))=pending { let row=class.iter().copied().map(Value::I64).collect();visit(mass,&row); }
    }
}

fn invalid_key_product1127() -> kernel_query::RelQueryError { kernel_query::RelQueryError::InconsistentIncrementalDelta }

/// Temporary input-sized census; right classes are constructed in B1 logical
/// order, not by physical slot. The two alias roles remain distinct for self-Join.
struct UniformProductInput1128 {
    revision: RevisionId,
    left: Vec<(kernel_types::StableRowHandle, i64, ProductClass1128), cfmd_allocator::MetadataAllocation>,
    right: BTreeMap<i64, Arc<KeyProductAxis1127>>,
    masses: BTreeMap<ProductClass1128, u64>,
    right_arity: usize,
    key_output: Vec<bool>,
}
impl UniformProductInput1128 {
    fn capture(query: &RelExpr, roots: &BTreeMap<SemanticId, Arc<crate::DirectRelationRoot>>,
        context: &kernel_schema::SemanticContext, revision: RevisionId,
    ) -> Result<Self, kernel_query::RelQueryError> {
        let _phase = cfmd_allocator::AllocationPhase::start("key_product1127_input_census");
        let plan = kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(query, context)
            .ok_or_else(invalid_key_product1127)?;
        let (left_role, right_roles) = plan.aliases.split_first().ok_or_else(invalid_key_product1127)?;
        type Handles = Vec<kernel_types::StableRowHandle, cfmd_allocator::NativeAllocation>;
        let mut classes = Vec::with_capacity_in(right_roles.len(), cfmd_allocator::MetadataAllocation);
        for &(relation, column) in right_roles {
            let root = roots.get(&relation).ok_or_else(invalid_key_product1127)?;
            if root.revision() > revision { return Err(invalid_key_product1127()); }
            let mut role = BTreeMap::<i64, Handles>::new();
            root.visit_certified_logical_occurrences1039(|handle, row| {
                let Some(Value::I64(key)) = row.get(column) else { return Err(invalid_key_product1127()); };
                role.entry(*key).or_insert_with(|| Vec::new_in(cfmd_allocator::NativeAllocation)).push(handle);
                Ok(())
            })?;
            classes.push(role);
        }
        let first = std::mem::take(classes.first_mut().ok_or_else(invalid_key_product1127)?);
        let mut right = BTreeMap::new();
        for (key, handles) in first {
            if !classes[1..].iter().all(|role| role.contains_key(&key)) { continue; }
            let mut axes = Vec::with_capacity_in(right_roles.len(), cfmd_allocator::NativeAllocation);
            axes.push(handles);
            for role in &mut classes[1..] { axes.push(role.remove(&key).ok_or_else(invalid_key_product1127)?); }
            right.insert(key, axes);
        }
        let &(relation, column) = left_role;
        let left = roots.get(&relation).ok_or_else(invalid_key_product1127)?;
        if left.revision() > revision { return Err(invalid_key_product1127()); }
        let mut left_rows = Vec::with_capacity_in(left.occurrence().occurrence_count(), cfmd_allocator::MetadataAllocation);
        let mut masses = BTreeMap::<ProductClass1128, u64>::new();
        let mut matched: BTreeMap<i64, Arc<KeyProductAxis1127>> = BTreeMap::new();
        let key_output = plan.left_output_columns.iter().map(|&c| c == column).collect();
        let mut projected = Vec::with_capacity_in(plan.output_width, cfmd_allocator::NativeAllocation);
        left.visit_certified_logical_occurrences1039(|handle, row| {
            let Some(Value::I64(key)) = row.get(column) else { return Err(invalid_key_product1127()); };
            if let Some(axes) = right.remove(key) {
                // An unmatched suffix is irrelevant even if its product overflows.
                let suffix_mass = axes.iter().try_fold(1u64, |mass, role| mass.checked_mul(u64::try_from(role.len()).ok()?)).ok_or_else(invalid_key_product1127)?;
                matched.insert(*key, Arc::new(KeyProductAxis1127 { revision, key: *key, handles: axes, suffix_mass }));
            }
            if let Some(axis) = matched.get(key) {
                projected.clear();
                for &column in &plan.left_output_columns {
                    let Some(Value::I64(value)) = row.get(column) else { return Err(invalid_key_product1127()); };
                    projected.push(*value);
                }
                let class = masses.get_key_value(&projected).map(|(class, _)| Arc::clone(class))
                    .unwrap_or_else(|| Arc::new(projected.clone()));
                left_rows.push((handle, *key, Arc::clone(&class)));
                let mass = masses.entry(class).or_default();
                *mass = mass.checked_add(axis.suffix_mass).ok_or_else(invalid_key_product1127)?;
            }
            Ok(())
        })?;
        Ok(Self { revision, left: left_rows, right: matched, masses, right_arity: right_roles.len(), key_output })
    }

    /// First-used quotient matching removes the first opposite class mass.
    /// Traverse each left occurrence once and emit the remaining right slice.
    /// Filtering the global left-major stream preserves cross-class ordering.
    fn visit_surplus(&self, opposite: &BTreeMap<ProductClass1128, u64>,
        mut visit: impl FnMut(KeyProductRun1127) -> Result<(), kernel_query::RelQueryError>,
    ) -> Result<(), kernel_query::RelQueryError> {
        let mut remaining = opposite.clone();
        for (left, key, class) in &self.left {
            let Some(right) = self.right.get(key) else { continue; };
            let end = right.suffix_mass;
            let skip = remaining.entry(Arc::clone(class)).or_default();
            let first = (*skip).min(end);
            *skip -= first;
            if first != end { visit(KeyProductRun1127 { left: *left, class: Arc::clone(class), right: Arc::clone(right), first, end })?; }
        }
        Ok(())
    }
}

/// Product variant of the one causal witness. The two persistent indexes share
/// run identities. Retiring a prefix adjusts only the oldest run of its class.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct UniformProductChronology1128 {
    runs: PersistentOrdMap<u64, KeyProductRun1127>,
    by_class: PersistentOrdMap<ProductClass1128, PersistentOrdSet<u64>>,
    mass: u64,
    key_output: Vec<bool>,
}
type UniformMarginals1160 = Vec<Vec<(u64,u64,u64),cfmd_allocator::MetadataAllocation>,cfmd_allocator::MetadataAllocation>;
impl UniformProductChronology1128 {
    fn insert_at(&mut self, sequence: u64, run: KeyProductRun1127) -> Result<(), kernel_query::RelQueryError> {
        if run.first >= run.end || run.end > run.right.suffix_mass { return Err(invalid_key_product1127()); }
        let mass = run.mass();
        if mass == 0 || sequence.checked_add(mass).is_none()
            || self.runs.iter().next_back().is_some_and(|(start, old)| start.checked_add(old.mass()).is_none_or(|end| end > sequence)) {
            return Err(invalid_key_product1127());
        }
        let mut bucket = self.by_class.get(&run.class).cloned().unwrap_or_default();
        if !bucket.insert(sequence) { return Err(invalid_key_product1127()); }
        self.by_class.insert(Arc::clone(&run.class), bucket);
        self.mass = self.mass.checked_add(mass).ok_or_else(invalid_key_product1127)?;
        if self.runs.insert(sequence, run).is_some() { return Err(invalid_key_product1127()); }
        Ok(())
    }
    fn append(&mut self, next_event: &mut u64, run: KeyProductRun1127) -> Result<(), kernel_query::RelQueryError> {
        let end = next_event.checked_add(run.mass()).ok_or_else(invalid_key_product1127)?;
        self.insert_at(*next_event, run)?;
        *next_event = end;
        Ok(())
    }
    fn remove_fifo(&mut self, class: &ProductClass1128, mut mass: u64) -> Result<(), kernel_query::RelQueryError> {
        if mass == 0 { return Ok(()); }
        self.mass = self.mass.checked_sub(mass).ok_or_else(invalid_key_product1127)?;
        let mut bucket = self.by_class.get(class).cloned().ok_or_else(invalid_key_product1127)?;
        while mass != 0 {
            let start = *bucket.iter().next().ok_or_else(invalid_key_product1127)?;
            let mut run = self.runs.remove(&start).ok_or_else(invalid_key_product1127)?;
            if !bucket.remove(&start) || &run.class != class { return Err(invalid_key_product1127()); }
            let retired = mass.min(run.mass());
            mass -= retired;
            if retired < run.mass() {
                run.first += retired;
                let start = start.checked_add(retired).ok_or_else(invalid_key_product1127)?;
                if !bucket.insert(start) || self.runs.insert(start, run).is_some() { return Err(invalid_key_product1127()); }
            }
        }
        if bucket.is_empty() { self.by_class.remove(class); }
        else { self.by_class.insert(Arc::clone(class), bucket); }
        Ok(())
    }
    /// The initial and recovered run sequences are already globally sorted.
    /// Form each persistent page once, rather than COW-inserting every run.
    fn from_ordered_runs(entries: Vec<(u64, KeyProductRun1127), cfmd_allocator::MetadataAllocation>, key_output: Vec<bool>)
        -> Result<Self, kernel_query::RelQueryError> {
        let mut by_class = BTreeMap::<ProductClass1128, Vec<u64, cfmd_allocator::MetadataAllocation>>::new();
        let mut mass = 0u64;
        let mut end = 0u64;
        for (start, run) in &entries {
            if run.first >= run.end || run.end > run.right.suffix_mass || *start < end {
                return Err(invalid_key_product1127());
            }
            end = start.checked_add(run.mass()).ok_or_else(invalid_key_product1127)?;
            mass = mass.checked_add(run.mass()).ok_or_else(invalid_key_product1127)?;
            by_class.entry(Arc::clone(&run.class)).or_insert_with(|| Vec::new_in(cfmd_allocator::MetadataAllocation)).push(*start);
        }
        let len = by_class.len();
        let mut buckets = Vec::with_capacity_in(len, cfmd_allocator::MetadataAllocation);
        for (key, starts) in by_class {
            let set = PersistentOrdSet::from_sorted_unique_by1065(&starts, |start| start).ok_or_else(invalid_key_product1127)?;
            buckets.push((key, set));
        }
        let by_class = PersistentOrdMap::from_sorted_unique_in1059(buckets).ok_or_else(invalid_key_product1127)?;
        let runs = PersistentOrdMap::from_sorted_unique_in1059(entries).ok_or_else(invalid_key_product1127)?;
        Ok(Self { runs, by_class, mass, key_output })
    }
    fn seed(input: &UniformProductInput1128) -> Result<(Self, u64), kernel_query::RelQueryError> {
        let _phase = cfmd_allocator::AllocationPhase::start("key_product1127_seed_runs");
        let mut entries = Vec::with_capacity_in(input.left.len(), cfmd_allocator::MetadataAllocation);
        let mut frontier = 0u64;
        input.visit_surplus(&BTreeMap::new(), |run| {
            let end = frontier.checked_add(run.mass()).ok_or_else(invalid_key_product1127)?;
            entries.push((frontier, run)); frontier = end; Ok(())
        })?;
        Ok((Self::from_ordered_runs(entries, input.key_output.clone())?, frontier))
    }
    fn successor(&self, mut frontier: u64, old: &UniformProductInput1128, new: &UniformProductInput1128,
     ) -> Result<(Self, u64, UniformProductPublication1128), kernel_query::RelQueryError> {
        let mut next = self.clone();
        let mut delta = UniformProductPublication1128::default();
        old.visit_surplus(&new.masses, |run| {
            let mass = run.mass();
            next.remove_fifo(&run.class, mass)?;
            delta.push(true,run)?;
            Ok(())
        })?;
        new.visit_surplus(&old.masses, |run| {
            delta.push(false,run.clone())?;
            next.append(&mut frontier, run)
        })?;
        next.erase_dead_historical_right_coordinates1159(new.revision)?;
        Ok((next, frontier, delta))
    }
    fn live_axis_marginals1160(&self, include: impl Fn(RevisionId) -> bool) -> Result<BTreeMap<usize, (&KeyProductAxis1127, UniformMarginals1160)>, kernel_query::RelQueryError> {
        let mut live = BTreeMap::<usize, (&KeyProductAxis1127, UniformMarginals1160)>::new();
        for run in self.runs.values() {
            if !include(run.right.revision) { continue; }
            let axis = &run.right;
            if run.first >= run.end || run.end > axis.suffix_mass || axis.handles.is_empty() { return Err(invalid_key_product1127()); }
            let pointer = Arc::as_ptr(axis) as usize;
            let (_,marginals) = live.entry(pointer).or_insert_with(|| {
                let mut marginals = Vec::with_capacity_in(axis.handles.len(),cfmd_allocator::MetadataAllocation);
                marginals.resize_with(axis.handles.len(),|| Vec::new_in(cfmd_allocator::MetadataAllocation));
                (axis,marginals)
            });
            // Project a contiguous mixed-radix rank interval onto each role.
            // The projection is at most two intervals (wrap) or the full role.
            let mut stride = 1u64;
            for (role,handles) in axis.handles.iter().enumerate().rev() {
                let radix = u64::try_from(handles.len()).map_err(|_| invalid_key_product1127())?;
                if radix == 0 { return Err(invalid_key_product1127()); }
                let lo = run.first / stride;
                let hi = (run.end-1) / stride;
                let blocks = hi.checked_sub(lo).and_then(|n| n.checked_add(1)).ok_or_else(invalid_key_product1127)?;
                let intervals = &mut marginals[role];
                if intervals.as_slice() == [(0,radix,0)] { }
                else if blocks >= radix { intervals.clear(); intervals.push((0,radix,0)); }
                else {
                    let first = lo % radix;
                    let end = first.checked_add(blocks).ok_or_else(invalid_key_product1127)?;
                    intervals.push((first,end.min(radix),0));
                    if end > radix { intervals.push((0,end-radix,0)); }
                }
                stride = stride.checked_mul(radix).ok_or_else(invalid_key_product1127)?;
            }
            if stride != axis.suffix_mass { return Err(invalid_key_product1127()); }
        }
        Ok(live)
    }
    fn boundary_roster1160(&self, boundary: Option<RevisionId>, aliases: &[(SemanticId, usize)], consumer: kernel_types::MaterializationId,
        out: &mut BTreeSet<(RevisionId,kernel_types::MaterializationId,u64,SemanticId,kernel_types::StableRowHandle)>) -> Result<(), kernel_query::RelQueryError> {
        if aliases.len() < 2 { return Err(invalid_key_product1127()); }
        for run in self.runs.values() {
            if boundary.is_some_and(|boundary| run.right.revision < boundary) { return Err(invalid_key_product1127()); }
            if boundary.is_none_or(|boundary| run.right.revision == boundary) {
                if run.right.handles.len()+1 != aliases.len() { return Err(invalid_key_product1127()); }
                out.insert((run.right.revision,consumer,0,aliases[0].0,run.left));
            }
        }
        for (_, (axis, mut marginals)) in self.live_axis_marginals1160(|revision| boundary.is_none_or(|boundary| revision == boundary))? {
            for (role, intervals) in marginals.iter_mut().enumerate() {
                intervals.sort_unstable_by_key(|&(first,end,_)| (first,end));
                let mut previous_end=0u64;
                for &(first,end,_) in intervals.iter() {
                    if first >= end || end > axis.handles[role].len() as u64 { return Err(invalid_key_product1127()); }
                    for &handle in &axis.handles[role][first.max(previous_end).min(end) as usize..end as usize] {
                        out.insert((axis.revision,consumer,(role+1) as u64,aliases[role+1].0,handle));
                    }
                    previous_end=previous_end.max(end);
                }
            }
        }
        Ok(())
    }
    fn erase_dead_historical_right_coordinates1159(&mut self, current: RevisionId) -> Result<(), kernel_query::RelQueryError> {
        type Marginals = UniformMarginals1160;
        struct Replacement {
            axis: Arc<KeyProductAxis1127>,
            old_radices: Vec<u64, cfmd_allocator::MetadataAllocation>,
            marginals: Marginals,
        }
        impl Replacement {
            fn rank(&self, mut old: u64) -> Result<u64, kernel_query::RelQueryError> {
                let mut result = 0u64;
                let mut stride = 1u64;
                for role in (0..self.old_radices.len()).rev() {
                    let coordinate = old % self.old_radices[role];
                    old /= self.old_radices[role];
                    let intervals = &self.marginals[role];
                    let index = intervals.partition_point(|&(first,_,_)| first <= coordinate)
                        .checked_sub(1).ok_or_else(invalid_key_product1127)?;
                    let (first,end,offset) = intervals[index];
                    if coordinate >= end { return Err(invalid_key_product1127()); }
                    let coordinate = offset.checked_add(coordinate-first).ok_or_else(invalid_key_product1127)?;
                    result = result.checked_add(coordinate.checked_mul(stride).ok_or_else(invalid_key_product1127)?).ok_or_else(invalid_key_product1127)?;
                    stride = stride.checked_mul(self.axis.handles[role].len() as u64).ok_or_else(invalid_key_product1127)?;
                }
                if old != 0 || stride != self.axis.suffix_mass { return Err(invalid_key_product1127()); }
                Ok(result)
            }
        }
        let _phase = cfmd_allocator::AllocationPhase::start("uniform_historical_axis_erasure1159");
        let live = self.live_axis_marginals1160(|revision| revision < current)?;
        let mut replacements = BTreeMap::<usize, Replacement>::new();
        for (pointer, (axis, mut marginals)) in live {
            let mut new_mass = 1u64;
            let mut lengths = Vec::with_capacity_in(marginals.len(),cfmd_allocator::MetadataAllocation);
            for (role,intervals) in marginals.iter_mut().enumerate() {
                intervals.sort_unstable_by_key(|&(first,end,_)| (first,end));
                let mut used = 0usize;
                for index in 0..intervals.len() {
                    let (first,end,_) = intervals[index];
                    if first >= end || end > axis.handles[role].len() as u64 { return Err(invalid_key_product1127()); }
                    if used > 0 && first <= intervals[used-1].1 { intervals[used-1].1 = intervals[used-1].1.max(end); }
                    else { intervals[used] = (first,end,0); used += 1; }
                }
                intervals.truncate(used);
                let mut mass = 0u64;
                for (first,end,offset) in intervals { *offset=mass; mass=mass.checked_add(*end-*first).ok_or_else(invalid_key_product1127)?; }
                if mass == 0 { return Err(invalid_key_product1127()); }
                new_mass = new_mass.checked_mul(mass).ok_or_else(invalid_key_product1127)?;
                lengths.push(mass);
            }
            if new_mass == axis.suffix_mass { continue; }
            let mut handles = Vec::with_capacity_in(marginals.len(),cfmd_allocator::NativeAllocation);
            let mut old_radices = Vec::with_capacity_in(marginals.len(),cfmd_allocator::MetadataAllocation);
            for (role,intervals) in marginals.iter().enumerate() {
                old_radices.push(axis.handles[role].len() as u64);
                let mut retained = Vec::with_capacity_in(usize::try_from(lengths[role]).map_err(|_|invalid_key_product1127())?,cfmd_allocator::NativeAllocation);
                for &(first,end,_) in intervals {
                    retained.extend_from_slice(axis.handles[role].get(usize::try_from(first).map_err(|_|invalid_key_product1127())?..usize::try_from(end).map_err(|_|invalid_key_product1127())?).ok_or_else(invalid_key_product1127)?);
                }
                handles.push(retained);
            }
            replacements.insert(pointer,Replacement {axis:Arc::new(KeyProductAxis1127 {revision:axis.revision,key:axis.key,handles,suffix_mass:new_mass}),old_radices,marginals});
        }
        if replacements.is_empty() { return Ok(()); }
        let mut entries = Vec::with_capacity_in(self.runs.len(),cfmd_allocator::MetadataAllocation);
        for (start,run) in &self.runs {
            let mut next = run.clone();
            if let Some(replacement) = replacements.get(&(Arc::as_ptr(&run.right) as usize)) {
                next.first = replacement.rank(run.first)?;
                next.end = replacement.rank(run.end-1)?.checked_add(1).ok_or_else(invalid_key_product1127)?;
                // Every tuple in the original interval survives every marginal
                // projection; order-preserving compression must retain its length.
                if next.end.checked_sub(next.first) != Some(run.mass()) { return Err(invalid_key_product1127()); }
                next.right = Arc::clone(&replacement.axis);
            }
            entries.push((*start,next));
        }
        self.runs = PersistentOrdMap::from_sorted_unique_in1059(entries).ok_or_else(invalid_key_product1127)?;
        Ok(())
    }
    fn validate_current_mass(&self, input: &UniformProductInput1128) -> Result<(), kernel_query::RelQueryError> {
        let mut masses = BTreeMap::<ProductClass1128, u64>::new();
        for run in self.runs.values() {
            let mass = masses.entry(Arc::clone(&run.class)).or_default();
            *mass = mass.checked_add(run.mass()).ok_or_else(invalid_key_product1127)?;
        }
        if self.key_output != input.key_output || masses != input.masses || masses.values().try_fold(0u64, |sum, n| sum.checked_add(*n)) != Some(self.mass) {
            return Err(invalid_key_product1127());
        }
        Ok(())
    }
    fn output(&self) -> Result<RelationValue, kernel_query::RelQueryError> {
        let mut rows = Vec::new();
        rows.try_reserve_exact(usize::try_from(self.mass).map_err(|_| invalid_key_product1127())?).map_err(|_| invalid_key_product1127())?;
        for run in self.runs.values() { rows.extend(std::iter::repeat_n(run.row(), usize::try_from(run.mass()).map_err(|_| invalid_key_product1127())?)); }
        Ok(RelationValue::Bag(rows))
    }

    /// Canonical shared-axis table followed by disjoint live event ranges.
    /// Captured historical B1 coordinates are durable capsules. The enclosing
    /// publication authenticates their history; cold B1 independently checks
    /// current mass and all coordinates issued at the checkpoint revision.
    fn encode(&self) -> Result<Vec<u8>, kernel_query::RelQueryError> {
        fn word(bytes: &mut Vec<u8>, n: u64) { bytes.extend_from_slice(&n.to_le_bytes()); }
        fn handle(bytes: &mut Vec<u8>, h: kernel_types::StableRowHandle) -> Result<(), kernel_query::RelQueryError> {
            word(bytes, u64::try_from(h.slot).map_err(|_| invalid_key_product1127())?); word(bytes,h.generation); Ok(())
        }
        let mut axes = Vec::<&KeyProductAxis1127, cfmd_allocator::NativeAllocation>::new_in(cfmd_allocator::NativeAllocation);
        let mut indexes = BTreeMap::<usize, u64>::new();
        for run in self.runs.values() {
            let pointer = Arc::as_ptr(&run.right) as usize;
            if !indexes.contains_key(&pointer) {
                let id = u64::try_from(axes.len()).map_err(|_| invalid_key_product1127())?;
                indexes.insert(pointer, id);
                axes.push(&run.right);
            }
        }
        let mut bytes = Vec::new();
        word(&mut bytes, axes.len() as u64);
        for axis in axes {
            word(&mut bytes, axis.revision.raw());
            bytes.extend_from_slice(&axis.key.to_le_bytes());
            for role in &axis.handles {
                word(&mut bytes, u64::try_from(role.len()).map_err(|_| invalid_key_product1127())?);
                for &h in role { handle(&mut bytes, h)?; }
            }
        }
        word(&mut bytes, self.runs.len() as u64);
        for (start,run) in &self.runs {
            word(&mut bytes,*start); word(&mut bytes,indexes[&(Arc::as_ptr(&run.right) as usize)]);
            handle(&mut bytes,run.left)?; word(&mut bytes,run.first); word(&mut bytes,run.end);
            if run.class.len() != self.key_output.len() { return Err(invalid_key_product1127()); }
            for (&value, &is_key) in run.class.iter().zip(&self.key_output) {
                if is_key { if value != run.right.key { return Err(invalid_key_product1127()); } }
                else { bytes.extend_from_slice(&value.to_le_bytes()); }
            }
        }
        Ok(bytes)
    }
    fn decode(bytes: &[u8], frontier: u64, checkpoint: RevisionId, current: &UniformProductInput1128,
    ) -> Result<Self, kernel_query::RelQueryError> {
        struct Reader<'a>(&'a [u8]);
        impl Reader<'_> {
            fn word(&mut self) -> Result<u64,kernel_query::RelQueryError> {
                let (head, tail) = self.0.split_at_checked(8).ok_or_else(invalid_key_product1127)?;
                self.0 = tail; Ok(u64::from_le_bytes(head.try_into().map_err(|_| invalid_key_product1127())?))
            }
            fn count(&mut self, minimum: usize) -> Result<usize,kernel_query::RelQueryError> {
                let count=usize::try_from(self.word()?).map_err(|_|invalid_key_product1127())?;
                if count > self.0.len()/minimum { return Err(invalid_key_product1127()); } Ok(count)
            }
            fn handle(&mut self) -> Result<kernel_types::StableRowHandle,kernel_query::RelQueryError> {
                Ok(kernel_types::StableRowHandle { slot: usize::try_from(self.word()?).map_err(|_| invalid_key_product1127())?, generation: self.word()? })
            }
        }
        let mut reader=Reader(bytes);
        let n=reader.count(40)?;
        let mut axes=Vec::with_capacity_in(n,cfmd_allocator::NativeAllocation);
        let mut axis_keys=BTreeSet::new();
        let mut right_slots=BTreeSet::new();
        for _ in 0..n {
            let revision=RevisionId::new(reader.word()?);
            let key=i64::from_le_bytes(reader.word()?.to_le_bytes());
            if revision>checkpoint || !axis_keys.insert((revision,key)) { return Err(invalid_key_product1127()); }
            let mut handles = Vec::with_capacity_in(current.right_arity, cfmd_allocator::NativeAllocation);
            let mut suffix_mass = 1u64;
            for role in 0..current.right_arity {
                let len=reader.count(16)?;
                if len==0 { return Err(invalid_key_product1127()); }
                suffix_mass = suffix_mass.checked_mul(u64::try_from(len).map_err(|_|invalid_key_product1127())?).ok_or_else(invalid_key_product1127)?;
                let mut coordinates=Vec::with_capacity_in(len,cfmd_allocator::NativeAllocation);
                for _ in 0..len {
                    let h=reader.handle()?;
                    if !right_slots.insert((revision,role,h.slot)) {return Err(invalid_key_product1127());}
                    coordinates.push(h);
                }
                handles.push(coordinates);
            }
            if revision==checkpoint && current.right.get(&key).is_none_or(|axis| axis.handles!=handles) { return Err(invalid_key_product1127()); }
            axes.push(Arc::new(KeyProductAxis1127{revision,key,handles,suffix_mass}));
        }
        let run_width = 48usize.checked_add(current.key_output.iter().filter(|&&is_key| !is_key).count().checked_mul(8).ok_or_else(invalid_key_product1127)?).ok_or_else(invalid_key_product1127)?;
        let n=reader.count(run_width)?;
        let mut classes = BTreeSet::<ProductClass1128>::new();
        let mut projected = Vec::with_capacity_in(current.key_output.len(), cfmd_allocator::NativeAllocation);
        let mut left_slots=BTreeSet::new();
        let mut prior_revision=None;
        let mut current_start=None;
        let mut current_end=None;
        let mut prior_mass=current.masses.clone();
        let mut entries=Vec::with_capacity_in(n,cfmd_allocator::MetadataAllocation);
        let mut used=BTreeSet::new();
        for _ in 0..n {
            let start=reader.word()?;
            let axis=usize::try_from(reader.word()?).map_err(|_|invalid_key_product1127())?;
            let right=axes.get(axis).ok_or_else(invalid_key_product1127)?.clone();
            let left=reader.handle()?;
            let first=reader.word()?; let end=reader.word()?;
            projected.clear();
            for &is_key in &current.key_output {
                projected.push(if is_key { right.key } else { i64::from_le_bytes(reader.word()?.to_le_bytes()) });
            }
            let class = if let Some(class) = classes.get(&projected) { Arc::clone(class) } else {
                let class = Arc::new(projected.clone()); classes.insert(Arc::clone(&class)); class
            };
            if first>=end || end>right.suffix_mass || start.checked_add(end-first).is_none_or(|last|last>frontier)
                || !left_slots.insert((right.revision,left.slot)) || prior_revision.is_some_and(|prior|prior>right.revision) {return Err(invalid_key_product1127());}
            prior_revision=Some(right.revision);
            if right.revision==checkpoint {
                if current_end.is_some_and(|prior|prior!=start) {return Err(invalid_key_product1127());}
                current_start.get_or_insert(start);
                current_end=Some(start.checked_add(end-first).ok_or_else(invalid_key_product1127)?);
                let mass=prior_mass.get_mut(&class).ok_or_else(invalid_key_product1127)?;
                *mass=mass.checked_sub(end-first).ok_or_else(invalid_key_product1127)?;
            }
            if used.insert(axis) && axis!=used.len()-1 { return Err(invalid_key_product1127()); }
            entries.push((start,KeyProductRun1127{left,class,right,first,end}));
        }
        if !reader.0.is_empty() || used.len()!=axes.len() {return Err(invalid_key_product1127());}
        let next=Self::from_ordered_runs(entries,current.key_output.clone())?;
        next.validate_current_mass(current)?;
        // If this epoch appended births, its surviving run sequence must be
        // exactly the current B1 net suffix for the issued mass. No later
        // retirement can have occurred at the very same revision.
        if let Some(start)=current_start {
            if current_end!=Some(frontier) {return Err(invalid_key_product1127());}
            let mut actual=next.runs.iter().filter(|(_,run)|run.right.revision==checkpoint);
            let mut cursor=start;
            current.visit_surplus(&prior_mass, |expected| {
                let (sequence,run)=actual.next().ok_or_else(invalid_key_product1127)?;
                if *sequence!=cursor || *run!=expected {return Err(invalid_key_product1127());}
                cursor=cursor.checked_add(expected.mass()).ok_or_else(invalid_key_product1127)?;
                Ok(())
            })?;
            if actual.next().is_some() || cursor!=frontier {return Err(invalid_key_product1127());}
        }
        Ok(next)
    }
}

#[derive(Debug,Clone,PartialEq,Eq)]
enum ProductPublication1128 { Uniform(UniformProductPublication1128), Payload([PayloadSection1130;2]) }
impl ProductPublication1128 {
    fn total(&self,negative:bool)->u64{match self{Self::Uniform(u)=>u.totals[usize::from(negative)],Self::Payload(b)=>b[usize::from(negative)].mass}}
    fn validate(&self)->Result<(),kernel_query::RelQueryError>{
        if [false,true].into_iter().any(|n|usize::try_from(self.total(n)).ok().is_none_or(|m|m>(isize::MAX as usize)/std::mem::size_of::<kernel_query::Row>())){return Err(kernel_query::RelQueryError::DerivedIdentityExhausted);}Ok(())
    }
    fn visit_ranges(&self,negative:bool,mut visit:impl FnMut(ProductOutputRange1128<'_>)){match self{
        Self::Uniform(u)=>u.visit_ranges(negative,visit),Self::Payload(b)=>{let section=&b[usize::from(negative)];for run in &section.runs{visit(ProductOutputRange1128{kind:ProductRangeKind1128::Payload(section,run)});}}
    }}
    fn visit_weighted(&self,negative:bool,visit:impl FnMut(u64,&kernel_query::Row)){match self{Self::Uniform(u)=>u.visit_weighted(negative,visit),Self::Payload(b)=>b[usize::from(negative)].visit_weighted(visit)}}
}

enum KeyProductInput1127 { Uniform(UniformProductInput1128), Payload(Arc<PayloadInput1130>) }
impl KeyProductInput1127 {
    fn capture(query:&RelExpr,roots:&BTreeMap<SemanticId,Arc<crate::DirectRelationRoot>>,context:&kernel_schema::SemanticContext,revision:RevisionId)->Result<Self,kernel_query::RelQueryError>{
        let plan=kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(query,context).ok_or_else(invalid_key_product1127)?;
        if plan.payload_projection.is_some(){Ok(Self::Payload(Arc::new(PayloadInput1130::capture(&plan,roots,revision)?)))}else{Ok(Self::Uniform(UniformProductInput1128::capture(query,roots,context,revision)?))}
    }
    fn capture_migration1193(query:&RelExpr,roots:&BTreeMap<SemanticId,Arc<crate::DirectRelationRoot>>,context:&kernel_schema::SemanticContext,revision:RevisionId,
        chronology:&KeyProductChronology1127,old_roots:&BTreeMap<SemanticId,Arc<crate::DirectRelationRoot>>,old_revision:RevisionId,delta:&crate::direct_relation_root::CertifiedMigrationTargetTransition1193)->Result<Self,kernel_query::RelQueryError>{
        let plan=kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(query,context).ok_or_else(invalid_key_product1127)?;
        if plan.payload_projection.is_some(){
            let KeyProductChronology1127::Payload(history)=chronology else{return Err(invalid_key_product1127());};
            let old=history.epochs.values().next_back().ok_or_else(invalid_key_product1127)?;
            if history.epochs.len()!=1||history.base_frontier!=0||old.revision!=old_revision||old.mass!=history.mass||old_revision>=revision
                ||Some(&old.projection)!=plan.payload_projection.as_ref()||old_roots.values().any(|r|r.revision()>old_revision){return Err(invalid_key_product1127());}
            let new=PayloadInput1130::capture_reusing(&plan,roots,revision,Some((old,old_roots)),Some(PayloadSourceTransition1193::Migration(delta)))?;
            Ok(Self::Payload(Arc::new(new)))
        }else{
            if !matches!(chronology,KeyProductChronology1127::Uniform(_)){return Err(invalid_key_product1127());}
            Ok(Self::Uniform(UniformProductInput1128::capture(query,roots,context,revision)?))
        }
    }
    fn capture_pair(query:&RelExpr,old_roots:&BTreeMap<SemanticId,Arc<crate::DirectRelationRoot>>,new_roots:&BTreeMap<SemanticId,Arc<crate::DirectRelationRoot>>,context:&kernel_schema::SemanticContext,old_revision:RevisionId,new_revision:RevisionId,chronology:&KeyProductChronology1127,edge:&kernel_semantics::CarrierCommitEffect)->Result<(Self,Self),kernel_query::RelQueryError>{
        let plan=kernel_query::WorkloadSelectedObservationPlan::key_product_plan1127(query,context).ok_or_else(invalid_key_product1127)?;
        if plan.payload_projection.is_some(){
            let KeyProductChronology1127::Payload(history)=chronology else{return Err(invalid_key_product1127());};
            let current=history.epochs.values().next_back().ok_or_else(invalid_key_product1127)?;
            if Some(&current.projection)!=plan.payload_projection.as_ref() || current.revision>old_revision
                || current.mass!=history.mass || old_revision>=new_revision
                || old_roots.values().any(|r|r.revision()>old_revision){return Err(invalid_key_product1127());}
            // The last epoch is the complete current endpoint, sealed at
            // seed/successor or by independent cold admission. Earlier epochs
            // alone may be support-pruned. The view owns the pinned old roots.
            let old=if current.revision==old_revision{Arc::clone(current)}else{
                let mut bound=current.as_ref().clone();bound.revision=old_revision;Arc::new(bound)
            };
            let new=Arc::new(PayloadInput1130::capture_reusing(&plan,new_roots,new_revision,Some((&old,old_roots)),Some(PayloadSourceTransition1193::Carrier(edge)))?);
            Ok((Self::Payload(old),Self::Payload(new)))
        }else{Ok((Self::Uniform(UniformProductInput1128::capture(query,old_roots,context,old_revision)?),Self::Uniform(UniformProductInput1128::capture(query,new_roots,context,new_revision)?)))}
    }

}
#[derive(Debug,Clone,PartialEq,Eq)]
enum KeyProductChronology1127 { Uniform(UniformProductChronology1128), Payload(PayloadChronology1130) }
impl KeyProductChronology1127 {
    fn mass(&self)->u64{match self{Self::Uniform(u)=>u.mass,Self::Payload(b)=>b.mass}}
    fn seed(input:&KeyProductInput1127)->Result<(Self,u64),kernel_query::RelQueryError>{match input{
        KeyProductInput1127::Uniform(u)=>{let (p,f)=UniformProductChronology1128::seed(u)?;Ok((Self::Uniform(p),f))},KeyProductInput1127::Payload(b)=>Ok((Self::Payload(PayloadChronology1130::seed(b)),b.mass))
    }}
    fn successor(&self,frontier:u64,old:&KeyProductInput1127,new:&KeyProductInput1127)->Result<(Self,u64,ProductPublication1128),kernel_query::RelQueryError>{
        let (p,f,d)=match (self,old,new){
            (Self::Uniform(p),KeyProductInput1127::Uniform(o),KeyProductInput1127::Uniform(n))=>{let(p,f,d)=p.successor(frontier,o,n)?;(Self::Uniform(p),f,ProductPublication1128::Uniform(d))},
            (Self::Payload(p),KeyProductInput1127::Payload(o),KeyProductInput1127::Payload(n))=>{let(p,f,d)=p.successor(frontier,o,n)?;(Self::Payload(p),f,ProductPublication1128::Payload(d))},_=>return Err(invalid_key_product1127())};d.validate()?;Ok((p,f,d))
    }
    fn output(&self)->Result<RelationValue,kernel_query::RelQueryError>{match self{Self::Uniform(u)=>u.output(),Self::Payload(b)=>b.output()}}
    fn encode(&self)->Result<Vec<u8>,kernel_query::RelQueryError>{match self{Self::Uniform(u)=>u.encode(),Self::Payload(b)=>b.encode()}}
    fn decode(bytes:&[u8],frontier:u64,checkpoint:RevisionId,current:&KeyProductInput1127)->Result<Self,kernel_query::RelQueryError>{match current{
        KeyProductInput1127::Uniform(u)=>Ok(Self::Uniform(UniformProductChronology1128::decode(bytes,frontier,checkpoint,u)?)),KeyProductInput1127::Payload(b)=>Ok(Self::Payload(PayloadChronology1130::decode(bytes,frontier,checkpoint,b)?))
    }}
    #[cfg(test)]
    fn coordinates(&self,limit:usize)->Result<Vec<(Vec<kernel_types::StableRowHandle>,kernel_query::Row)>,kernel_query::RelQueryError>{
        let count=usize::try_from(self.mass()).map_err(|_|invalid_key_product1127())?;if count>limit{return Err(invalid_key_product1127());}
        match self{Self::Uniform(u)=>{let mut output=Vec::with_capacity(count);for run in u.runs.values(){for rank in 0..run.mass(){output.push((run.coordinate(rank).ok_or_else(invalid_key_product1127)?,run.row()));}}Ok(output)},Self::Payload(b)=>Ok(b.live_entries()?.into_iter().map(|(_,coordinates,row)|(coordinates,row)).collect())}
    }
    #[cfg(test)]
    fn qualified_coordinates1133(&self,limit:usize)->Result<Vec<(Vec<(usize,kernel_types::StableRowHandle)>,kernel_query::Row)>,kernel_query::RelQueryError>{
        if usize::try_from(self.mass()).ok().is_none_or(|n|n>limit){return Err(invalid_key_product1127());}
        match self {
            Self::Uniform(_)=>Ok(self.coordinates(limit)?.into_iter().map(|(handles,row)|(handles.into_iter().map(|h|(0,h)).collect(),row)).collect()),
            Self::Payload(b)=>b.live_entries()?.into_iter().map(|((revision,positions),_,row)|{
                let epoch=b.epochs.get(&revision).ok_or_else(invalid_key_product1127)?;
                let coordinates=epoch.qualified_at1134(&positions);Ok((coordinates,row))
            }).collect(),
        }
    }
    #[cfg(test)]
    fn descriptor_count(&self)->Result<usize,kernel_query::RelQueryError>{match self{Self::Uniform(u)=>{
        let mut coordinates=0u64;for run in u.runs.values(){if run.coordinate(0).is_none()||run.coordinate(run.mass()-1).is_none()||run.coordinate(run.mass()).is_some(){return Err(invalid_key_product1127());}coordinates=coordinates.checked_add(run.mass()).ok_or_else(invalid_key_product1127)?;}if coordinates!=u.mass{return Err(invalid_key_product1127());}Ok(u.runs.len())},Self::Payload(b)=>Ok(b.epochs.values().map(|e|e.roles.iter().map(|r|r.rows.len()).sum::<usize>()).sum())}}
}

#[cfg(test)]
mod cont1126_join_coordinate_tests {
    use super::*;
    type H=kernel_types::StableRowHandle;
    fn h(slot:usize,generation:u64)->H { H{slot,generation} }
    fn input(left:&[(H,i64)],right:&[(H,i64)],revision:u64)->UniformProductInput1128 {
        let mut classes=BTreeMap::<i64,Vec<_,cfmd_allocator::NativeAllocation>>::new();
        for &(handle,key) in right {classes.entry(key).or_insert_with(||Vec::new_in(cfmd_allocator::NativeAllocation)).push(handle);}
        let right:BTreeMap<_,_>=classes.into_iter().map(|(key,handles)| {
            let suffix_mass=handles.len() as u64;
            let mut axes=Vec::new_in(cfmd_allocator::NativeAllocation); axes.push(handles);
            (key,Arc::new(KeyProductAxis1127{revision:RevisionId::new(revision),key,handles:axes,suffix_mass}))
        }).collect();
        let mut masses=BTreeMap::new();
        let mut ordered=Vec::new_in(cfmd_allocator::MetadataAllocation);
        for &(handle,key) in left {if let Some(axis)=right.get(&key){
            let mut projected=Vec::new_in(cfmd_allocator::NativeAllocation); projected.extend([key,key]);
            let class=Arc::new(projected); *masses.entry(Arc::clone(&class)).or_default()+=axis.suffix_mass;
            ordered.push((handle,key,class));
        }}
        UniformProductInput1128{revision:RevisionId::new(revision),left:ordered,right,masses,right_arity:1,key_output:vec![true,true]}
    }
    fn tuples(left:&[(H,i64)],right:&[(H,i64)])->Vec<([H;2],i64)> {
        left.iter().flat_map(|&(l,k)|right.iter().filter_map(move |&(r,q)|(k==q).then_some(([l,r],k)))).collect()
    }
    fn surplus(a:&[([H;2],i64)],b:&[([H;2],i64)])->Vec<([H;2],i64)> {
        let mut used=vec![false;b.len()];
        a.iter().filter_map(|item|if let Some(i)=b.iter().enumerate().position(|(i,v)|!used[i]&&v.1==item.1){used[i]=true;None}else{Some(*item)}).collect()
    }
    fn words(mask:u32,generation:u64)->Vec<(H,i64)> {
        let length=(mask%5) as usize; let keys=mask/5;
        (0..length).map(|i|(h(length-i+4,generation),((keys>>i)&1) as i64)).collect()
    }
    #[test]
    fn cont1126_finite_global_surplus_coordinates() {
        let mut checked=0;
        for a in 0..35 {for b in 0..35 {for step in 0..16 {
            let old_l=words(a,0);let old_r=words(b,0);
            let new_l=words((a+step*7)%35,1);let new_r=words((b+step*13)%35,1);
            let old=input(&old_l,&old_r,10);let new=input(&new_l,&new_r,11);
            let old_t=tuples(&old_l,&old_r);let new_t=tuples(&new_l,&new_r);
            let removed=surplus(&old_t,&new_t);let inserted=surplus(&new_t,&old_t);
            for (source,opposite,expected) in [(&old,&new,&removed),(&new,&old,&inserted)] {
                let mut actual=Vec::new();source.visit_surplus(&opposite.masses,|run|{for i in 0..run.mass(){actual.push((<[H;2]>::try_from(run.coordinate(i).unwrap()).unwrap(),run.right.key));}Ok(())}).unwrap();
                assert_eq!(&actual,expected);
            }
            let (chronology,frontier)=UniformProductChronology1128::seed(&old).unwrap();
            let (next,next_frontier,effect)=chronology.successor(frontier,&old,&new).unwrap();
            let mut expected=old_t.clone();
            for &(_,key) in &removed {let index=expected.iter().position(|(_,k)|*k==key).unwrap();expected.remove(index);}
            expected.extend_from_slice(&inserted);
            let mut actual=Vec::new();for run in next.runs.values(){for i in 0..run.mass(){actual.push((<[H;2]>::try_from(run.coordinate(i).unwrap()).unwrap(),run.right.key));}}
            assert_eq!(actual,expected);
            let mut signed=[Vec::new(),Vec::new()];for negative in [false,true]{effect.visit_weighted(negative,|mass,row|{let [Value::I64(k),Value::I64(q)]=row.as_slice() else{panic!()};assert_eq!(k,q);signed[usize::from(negative)].extend(std::iter::repeat_n(*k,mass as usize));});}
            assert_eq!(signed[0],inserted.iter().map(|v|v.1).collect::<Vec<_>>());assert_eq!(signed[1],removed.iter().map(|v|v.1).collect::<Vec<_>>());
            let payload=next.encode().unwrap();assert_eq!(UniformProductChronology1128::decode(&payload,next_frontier,RevisionId::new(11),&new).unwrap(),next);
            checked+=1;
        }}}
        println!("CONT1126_GLOBAL_SURPLUS_ORACLE transitions={checked}");
    }
    #[test]
    fn cont1159_uniform_marginal_interval_oracle() {
        let mut tested = 0usize;
        for radices in [vec![2,3,2],vec![3,4],vec![1,2,3],vec![3,1,2,2]] {
            let mut handles = Vec::new_in(cfmd_allocator::NativeAllocation);
            for (role,&radix) in radices.iter().enumerate() {
                let mut axis = Vec::new_in(cfmd_allocator::NativeAllocation);
                axis.extend((0..radix).map(|n| h(100*role+radix-n,role as u64+10)));
                handles.push(axis);
            }
            let mass = radices.iter().product::<usize>() as u64;
            let axis = Arc::new(KeyProductAxis1127{revision:RevisionId::new(10),key:7,handles,suffix_mass:mass});
            let mut class = Vec::new_in(cfmd_allocator::NativeAllocation); class.push(7); let class=Arc::new(class);
            let intervals=(0..mass).flat_map(|first|(first+1..=mass).map(move|end|(first,end))).collect::<Vec<_>>();
            for &(a,b) in &intervals { for &(c,d) in &intervals {
                let mut entries=Vec::new_in(cfmd_allocator::MetadataAllocation);
                for (start,left,first,end) in [(3,h(300,1),a,b),(mass+5,h(301,2),c,d)] {
                    entries.push((start,KeyProductRun1127{left,class:Arc::clone(&class),right:Arc::clone(&axis),first,end}));
                }
                let old=UniformProductChronology1128::from_ordered_runs(entries,vec![true]).unwrap();
                let oracle=old.runs.iter().map(|(start,run)|(*start,(0..run.mass()).map(|rank|run.coordinate(rank).unwrap()).collect::<Vec<_>>())).collect::<Vec<_>>();
                let mut next=old.clone();next.erase_dead_historical_right_coordinates1159(RevisionId::new(11)).unwrap();
                assert_eq!(next.mass,old.mass);assert_eq!(next.by_class,old.by_class);
                assert_eq!(next.runs.iter().map(|(start,run)|(*start,(0..run.mass()).map(|rank|run.coordinate(rank).unwrap()).collect::<Vec<_>>())).collect::<Vec<_>>(),oracle);
                let replacement=&next.runs.iter().next().unwrap().1.right;
                assert!(Arc::ptr_eq(replacement,&next.runs.iter().next_back().unwrap().1.right));
                for (role,original) in axis.handles.iter().enumerate() {
                    let live=oracle.iter().flat_map(|(_,rows)|rows.iter().map(|row|row[role+1])).collect::<BTreeSet<_>>();
                    let expected=original.iter().copied().filter(|handle|live.contains(handle)).collect::<Vec<_>>();
                    assert_eq!(replacement.handles[role].as_slice(),expected.as_slice());
                }
                let mut again=next.clone();again.erase_dead_historical_right_coordinates1159(RevisionId::new(12)).unwrap();assert_eq!(again,next);
                let mut current=old.clone();current.erase_dead_historical_right_coordinates1159(RevisionId::new(10)).unwrap();assert_eq!(current,old);
                tested+=1;
            }}
        }
        println!("CONT1159_MARGINAL_ORACLE cases={tested} PASS");
    }
    #[test]
    fn cont1158_selective_fifo_axis_erasure() {
        let left = [(h(17,4),7)];
        let right = (0..4096).map(|i|(h(4095-i,9),7)).collect::<Vec<_>>();
        let old = input(&left,&right,10);
        let new = input(&left,&right[..2048],11);
        let (seed,frontier) = UniformProductChronology1128::seed(&old).unwrap();
        let (next,frontier,delta) = seed.successor(frontier,&old,&new).unwrap();
        assert_eq!(frontier,4096);
        assert_eq!(next.mass,2048);
        assert_eq!(delta.totals,[0,2048]);
        let run = next.runs.get(&2048).unwrap();
        assert_eq!(run.right.revision,RevisionId::new(10));
        assert_eq!((run.first,run.end),(0,2048));
        assert_eq!(run.right.handles[0].as_slice(),&right[2048..].iter().map(|v|v.0).collect::<Vec<_>>());
        for i in 0..2048 { assert_eq!(run.coordinate(i),Some(vec![left[0].0,right[2048+i as usize].0])); }
        for i in 0..4096 { assert_eq!(seed.runs.get(&0).unwrap().coordinate(i),Some(vec![left[0].0,right[i as usize].0])); }
        let encoded = next.encode().unwrap();
        let recovered = UniformProductChronology1128::decode(&encoded,frontier,RevisionId::new(11),&new).unwrap();
        assert_eq!(recovered,next);
        let empty = input(&left,&[],12);
        let (last,frontier,delta) = recovered.successor(frontier,&new,&empty).unwrap();
        assert_eq!(frontier,4096);assert_eq!(delta.totals,[0,2048]);assert_eq!(last.mass,0);assert_eq!(last.encode().unwrap().len(),16);
        println!("CONT1158_ERASURE old_bytes={} retained_bytes={} surviving=2048 retired=2048 PASS",seed.encode().unwrap().len(),encoded.len());
    }
    #[test]
    fn cont1126_shared_right_axis_large_and_forged_geometry() {
        let left=(0..4096).map(|i|(h(4095-i,4),(i%2) as i64)).collect::<Vec<_>>();
        let right=(0..4096).map(|i|(h(i,9),(i%2) as i64)).collect::<Vec<_>>();
        let data=input(&left,&right,10);let (chronology,frontier)=UniformProductChronology1128::seed(&data).unwrap();
        assert_eq!(chronology.runs.len(),4096);assert_eq!(chronology.mass,8_388_608);
        assert_eq!(frontier,chronology.mass);assert_eq!(chronology.runs.get(&0).unwrap().coordinate(2047),Some(vec![left[0].0,right[4094].0]));
        let payload=chronology.encode().unwrap();assert!(payload.len()<300_000);
        assert_eq!(UniformProductChronology1128::decode(&payload,frontier,RevisionId::new(10),&data).unwrap(),chronology);
        assert!(UniformProductChronology1128::decode(&payload,frontier-1,RevisionId::new(10),&data).is_err());
        assert!(UniformProductChronology1128::decode(&payload[..payload.len()-1],frontier,RevisionId::new(10),&data).is_err());
        let mut wrong=payload.clone();wrong[32..40].copy_from_slice(&u64::MAX.to_le_bytes());
        assert!(UniformProductChronology1128::decode(&wrong,frontier,RevisionId::new(10),&data).is_err());
        let mut wrong=payload.clone();let first_run=8+2*(24+2048*16)+8;
        wrong[first_run+32..first_run+40].copy_from_slice(&2048u64.to_le_bytes());
        assert!(UniformProductChronology1128::decode(&wrong,frontier,RevisionId::new(10),&data).is_err());
        let mut wrong=payload.clone();wrong[first_run+48..first_run+56].copy_from_slice(&0u64.to_le_bytes());
        assert!(UniformProductChronology1128::decode(&wrong,frontier,RevisionId::new(10),&data).is_err());
        println!("CONT1126_PRODUCT_4096 runs={} logical={} bytes={}",chronology.runs.len(),chronology.mass,payload.len()+104);
    }
}
