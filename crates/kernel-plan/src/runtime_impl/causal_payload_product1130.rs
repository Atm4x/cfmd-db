// Exact N-ary payload products. Only the leaf roles and their ordered local
// equivalence classes are retained. A visible or functionally determined join
// key permits threshold indexing; hidden keys use a sparse quotient of local classes.
use kernel_query::{PayloadProductProjection1130,ProductAtom1142,ProductWord1142};
include!("causal_atoms1142.rs");
include!("causal_structural_product1134.rs");
fn product_predicate1132(actual:i64,value:i64,comparison:Option<kernel_query::OrderComparison>)->bool{
    use kernel_query::OrderComparison::*;
    match comparison{None=>actual==value,Some(Less)=>actual<value,Some(LessOrEqual)=>actual<=value,Some(Greater)=>actual>value,Some(GreaterOrEqual)=>actual>=value}
}
#[derive(Clone, Copy)]
enum PayloadSourceTransition1193<'a> {
    Carrier(&'a kernel_semantics::CarrierCommitEffect),
    Migration(&'a crate::direct_relation_root::CertifiedMigrationTargetTransition1193),
}

type PayloadHandle1130 = kernel_types::StableRowHandle;
type PayloadPositions1130 = Vec<usize, cfmd_allocator::NativeAllocation>;

#[derive(Debug, Clone, PartialEq, Eq)]
struct PayloadOccurrence1130 { branch:usize, handle: Option<PayloadHandle1130>, class: ProductClass1128 }

// Local order labels are independent of rank and of the durable encoding.
// A hidden source occurrence can re-enter between two old labels.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct PayloadOrder1189 {
    head:u64,
    tail:Option<Arc<Vec<u32,cfmd_allocator::PersistentAllocation>>>,
}
impl PayloadOrder1189 {
    const STRIDE:u64=1u64<<32;
    fn between(left:Option<&Self>,right:Option<&Self>)->Self{
        let lo=left.map_or(0,|x|x.head);let hi=right.map_or(u64::MAX,|x|x.head);
        if right.is_none()&&lo<u64::MAX-Self::STRIDE{return Self{head:lo+Self::STRIDE,tail:None};}
        if hi-lo>1{return Self{head:lo+(hi-lo)/2,tail:None};}
        let a=left.and_then(|x|x.tail.as_deref()).map_or(&[][..],|v|v.as_slice());
        let mut b=if hi==lo{right.and_then(|x|x.tail.as_deref()).map(|v|v.as_slice())}else{None};
        let mut tail=Vec::new_in(cfmd_allocator::PersistentAllocation);let mut i=0;
        loop{
            let x=a.get(i).copied().unwrap_or(0);
            let y=b.map_or(u32::MAX,|v|v.get(i).copied().expect("strict upper order label"));
            if x==y{tail.push(x);i+=1;continue;}
            assert!(x<y,"strict local order interval");
            if y-x>1{tail.push(x+(y-x)/2);break;}
            tail.push(x);i+=1;b=None;
        }
        let key=Self{head:lo,tail:Some(Arc::new(tail))};
        debug_assert!(left.is_none_or(|x|x<&key)&&right.is_none_or(|x|&key<x));key
    }
}
#[derive(Debug,Clone,Default)]
struct PayloadRows1189(PersistentOrdMap<PayloadOrder1189,PayloadOccurrence1130>);
impl PartialEq for PayloadRows1189 {
    fn eq(&self,other:&Self)->bool{self.0.shares_root_with(&other.0)||(self.len()==other.len()&&self.iter().eq(other.iter()))}
}
impl Eq for PayloadRows1189{}
impl PayloadRows1189 {
    fn len(&self)->usize{self.0.len()}
    fn key(&self,rank:usize)->Option<&PayloadOrder1189>{self.0.key_at_rank(rank)}
    fn get(&self,rank:usize)->Option<&PayloadOccurrence1130>{self.0.entry_at_rank1189(rank).map(|(_,v)|v)}
    fn last(&self)->Option<&PayloadOccurrence1130>{self.get(self.len().checked_sub(1)?)}
    fn iter(&self)->impl DoubleEndedIterator<Item=&PayloadOccurrence1130>+ExactSizeIterator{self.0.iter().map(|(_,v)|v)}
    fn iter_range(&self,start:usize,end:usize)->impl Iterator<Item=&PayloadOccurrence1130>{self.0.iter_from_rank1103(start).take(end-start).map(|(_,v)|v)}
    fn rank(&self,key:&PayloadOrder1189)->usize{self.0.rank_of(key).expect("sealed role posting")}
}
impl std::ops::Index<usize> for PayloadRows1189{
    type Output=PayloadOccurrence1130;
    fn index(&self,rank:usize)->&Self::Output{self.get(rank).expect("sealed role rank")}
}
impl<'a> IntoIterator for &'a PayloadRows1189 {
    type Item=&'a PayloadOccurrence1130;
    type IntoIter=std::iter::Map<kernel_persistent::PersistentOrdMapIter<'a,PayloadOrder1189,PayloadOccurrence1130>,fn((&'a PayloadOrder1189,&'a PayloadOccurrence1130))->&'a PayloadOccurrence1130>;
    fn into_iter(self)->Self::IntoIter{self.0.iter().map(|(_,v)|v)}
}
#[derive(Debug,Clone,PartialEq,Eq)]
enum PayloadPostings1189 { One(PayloadOrder1189), Many(PersistentOrdSet<PayloadOrder1189>) }
impl PayloadPostings1189 {
    fn len(&self)->usize{match self{Self::One(_)=>1,Self::Many(s)=>s.len()}}
    fn at(&self,rank:usize)->Option<&PayloadOrder1189>{match self{Self::One(k)=>(rank==0).then_some(k),Self::Many(s)=>s.value_at_rank(rank)}}
    fn before(&self,key:&PayloadOrder1189)->usize{match self{Self::One(k)=>usize::from(k<key),Self::Many(s)=>s.rank_before(key)}}
    fn rank(&self,key:&PayloadOrder1189)->Option<usize>{match self{Self::One(k)=>(k==key).then_some(0),Self::Many(s)=>s.rank_of(key)}}
    fn iter(&self)->impl DoubleEndedIterator<Item=&PayloadOrder1189>{let (one,many)=match self{Self::One(k)=>(Some(k),None),Self::Many(s)=>(None,Some(s.iter()))};one.into_iter().chain(many.into_iter().flatten())}
    fn iter_from1190(&self,rank:usize)->impl Iterator<Item=&PayloadOrder1189>{let (one,many)=match self{Self::One(k)=>((rank==0).then_some(k),None),Self::Many(s)=>(None,Some(s.iter_from_rank1103(rank)))};one.into_iter().chain(many.into_iter().flatten())}
    fn from_labels1190(labels:Vec<PayloadOrder1189,cfmd_allocator::NativeAllocation>)->Self{
        assert!(!labels.is_empty());
        if labels.len()==1{return Self::One(labels.into_iter().next().unwrap());}
        Self::Many(PersistentOrdSet::from_sorted_unique_by1065(&labels,|k|k).expect("strict posting stream"))
    }
    fn insert(&mut self,key:PayloadOrder1189){match self{Self::One(old)=>{assert_ne!(old,&key);let mut set=PersistentOrdSet::default();set.insert(old.clone());set.insert(key);*self=Self::Many(set);},Self::Many(s)=>assert!(s.insert(key))}}
    fn remove(&mut self,key:&PayloadOrder1189)->bool{match self{Self::One(old)=>{assert_eq!(old,key);false},Self::Many(s)=>{assert!(s.remove(key));if s.len()==1{*self=Self::One(s.value_at_rank(0).unwrap().clone());}true}}}
}
fn payload_add_posting1189<K:Ord+Clone>(map:&mut PersistentOrdMap<K,PayloadPostings1189>,key:K,label:PayloadOrder1189){
    if let Some(p)=map.get_mut(&key){p.insert(label);}else{map.insert(key,PayloadPostings1189::One(label));}
}
fn payload_remove_posting1189<K:Ord+Clone>(map:&mut PersistentOrdMap<K,PayloadPostings1189>,key:&K,label:&PayloadOrder1189){
    if !map.get_mut(key).expect("sealed role class").remove(label){map.remove(key);}
}
#[derive(Clone,Copy)]
struct PayloadPositionView1189<'a>{rows:&'a PayloadRows1189,postings:&'a PayloadPostings1189}
impl<'a> PayloadPositionView1189<'a>{
    fn len(&self)->usize{self.postings.len()}
    fn get(&self,rank:usize)->Option<usize>{Some(self.rows.rank(self.postings.at(rank)?))}
    fn iter(&self)->impl DoubleEndedIterator<Item=usize>+'a{let rows=self.rows;let single=self.postings.len()==1;let mut cursor=None;self.postings.iter().map(move |k|if single{rows.rank(k)}else{(cursor.get_or_insert_with(||rows.0.rank_cursor1190()))(k).expect("sealed posting cursor")})}
    fn before(&self,bound:usize)->usize{self.rows.key(bound).map_or(self.len(),|key|self.postings.before(key))}
    fn rank(&self,pos:usize)->Option<usize>{self.postings.rank(self.rows.key(pos)?)}
}
#[derive(Debug, Clone, PartialEq, Eq)]
struct KeylessGroup1129 {
    keys: BTreeMap<i64, ProductClass1128>,
    positions: PayloadPositions1130,
}
impl Default for KeylessGroup1129 {
    fn default() -> Self { Self { keys:BTreeMap::new(), positions:Vec::new_in(cfmd_allocator::NativeAllocation) } }
}
#[derive(Debug, Clone, Default)]
struct PayloadRole1130 {
    rows:PayloadRows1189,
    classes:PersistentOrdMap<ProductClass1128,PayloadPostings1189>,
    keys:PersistentOrdMap<i64,PayloadPostings1189>,
    projection_excess1192:PersistentOrdMap<ProductClass1128,usize>,
    reduction1194:Option<ReductionState1195>,
    anti1205:Option<Arc<AntiSupport1205>>,
    difference1206:Option<Arc<DifferenceSupport1206>>,
    rank_cut1207:Option<Arc<RankCutSupport1207>>,
    quotient:BTreeMap<Vec<i64,cfmd_allocator::NativeAllocation>,KeylessGroup1129>,
    key_classes:BTreeMap<i64,Vec<ProductClass1128,cfmd_allocator::NativeAllocation>>,
}
impl PartialEq for PayloadRole1130 {fn eq(&self,other:&Self)->bool{self.rows==other.rows&&self.projection_excess1192==other.projection_excess1192}}
impl Eq for PayloadRole1130{}
impl PayloadRole1130 {
    fn push(&mut self,handle:impl Into<Option<PayloadHandle1130>>,class:Vec<i64,cfmd_allocator::NativeAllocation>){self.push_shared(0,handle,Arc::new(class));}
    fn push_shared(&mut self,branch:usize,handle:impl Into<Option<PayloadHandle1130>>,class:ProductClass1128){self.push_interned(branch,handle,class);}
    fn push_interned(&mut self,branch:usize,handle:impl Into<Option<PayloadHandle1130>>,class:ProductClass1128){self.insert_at1189(self.rows.len(),branch,handle,class);}
    fn insert_at1189(&mut self,rank:usize,branch:usize,handle:impl Into<Option<PayloadHandle1130>>,class:ProductClass1128){
        assert!(rank<=self.rows.len());
        let class=self.classes.get_key_value(&class).map(|(k,_)|Arc::clone(k)).unwrap_or(class);
        let label=PayloadOrder1189::between(rank.checked_sub(1).and_then(|p|self.rows.key(p)),self.rows.key(rank));
        payload_add_posting1189(&mut self.classes,Arc::clone(&class),label.clone());
        payload_add_posting1189(&mut self.keys,class[0],label.clone());
        assert!(self.rows.0.insert(label,PayloadOccurrence1130{branch,handle:handle.into(),class}).is_none());
    }
    fn remove_at1189(&mut self,rank:usize)->Option<PayloadOccurrence1130>{
        let label=self.rows.key(rank)?.clone();let row=self.rows.0.remove(&label)?;
        payload_remove_posting1189(&mut self.classes,&row.class,&label);payload_remove_posting1189(&mut self.keys,&row.class[0],&label);Some(row)
    }
    // A prior role is eligible only on an issued source transition, after
    // the same projection admitted it. Removing rows preserves order; every
    // new or replaced row must agree with both adjacent surviving rows.
    fn validate_branches1191(&self,count:usize,prior:Option<&Self>)->bool{
        if count==0{return false;}
        if let Some(prior)=prior{
            let mut valid=true;
            prior.rows.0.visit_exact_changes(&self.rows.0,|label,_,after|{
                if let Some(row)=after{
                    valid &= row.branch<count
                        &&self.rows.0.predecessor(label).is_none_or(|(_,r)|r.branch<=row.branch)
                        &&self.rows.0.successor(label).is_none_or(|(_,r)|row.branch<=r.branch);
                }
            });
            valid
        }else{
            let mut previous=0;
            self.rows.iter().all(|row|{let valid=row.branch<count&&previous<=row.branch;previous=row.branch;valid})
        }
    }
    // Retained independent support oracle for the prior contract.
    #[cfg(test)]
    fn same_active_class_support1191(&self,other:&Self)->bool{
        let mut same=true;
        self.classes.visit_exact_changes(&other.classes,|class,before,after|{
            if class[0]==1&&before.is_some()!=after.is_some(){same=false;}
        });
        same
    }
    fn positions<'a>(&'a self,postings:&'a PayloadPostings1189)->PayloadPositionView1189<'a>{PayloadPositionView1189{rows:&self.rows,postings}}
    fn class_rank1189(&self,pos:usize)->usize{let row=&self.rows[pos];self.positions(&self.classes[&row.class]).rank(pos).expect("sealed class rank")}
    fn raw_run_end1189(&self,pos:usize)->usize{
        let row=&self.rows[pos];let class=&self.classes[&row.class];let label=self.rows.key(pos).unwrap();let prefix=class.before(label);
        if class.len()==self.rows.len(){return self.rows.len();}
        let mut lo=pos+1;let mut hi=self.rows.len();
        while lo<hi{let mid=lo+(hi-lo+1)/2;let count=self.rows.key(mid).map_or(class.len(),|k|class.before(k))-prefix;
            if count==mid-pos{lo=mid;}else{hi=mid-1;}}
        lo
    }
    fn key_run_end1189(&self,pos:usize)->usize{
        let row=&self.rows[pos];let key=&self.keys[&row.class[0]];let class=&self.classes[&row.class];let label=self.rows.key(pos).unwrap();
        let start=key.rank(label).expect("sealed key rank");let prefix=class.before(label);
        if key.len()==class.len(){return key.len();}
        let mut lo=start+1;let mut hi=key.len();
        while lo<hi{let mid=lo+(hi-lo+1)/2;let count=key.at(mid).map_or(class.len(),|k|class.before(k))-prefix;
            if count==mid-start{lo=mid;}else{hi=mid-1;}}
        lo
    }
    fn finish(&mut self,keyless:bool){if keyless{self.build_quotient();}}
    fn build_quotient(&mut self){
        self.quotient.clear();self.key_classes.clear();
        for (class,postings) in &self.classes{
            let mut payload=Vec::with_capacity_in(class.len()-1,cfmd_allocator::NativeAllocation);payload.extend_from_slice(&class[1..]);
            let group=self.quotient.entry(payload).or_default();group.keys.insert(class[0],Arc::clone(class));
            group.positions.extend(PayloadPositionView1189{rows:&self.rows,postings}.iter());
            self.key_classes.entry(class[0]).or_insert_with(||Vec::new_in(cfmd_allocator::NativeAllocation)).push(Arc::clone(class));
        }
        for group in self.quotient.values_mut(){group.positions.sort_unstable();}
    }
    fn count(&self,class:&ProductClass1128)->u64{self.classes.get(class).map_or(0,|p|p.len() as u64)}
}
// Consumed transient builder. Persistent pages are constructed once per
// sorted stream; no staging arrays survive publication.
struct PayloadRoleBuilder1190 {
    rows:Vec<(PayloadOrder1189,PayloadOccurrence1130),cfmd_allocator::NativeAllocation>,
    classes:BTreeMap<ProductClass1128,Vec<PayloadOrder1189,cfmd_allocator::NativeAllocation>>,
    keys:BTreeMap<i64,Vec<PayloadOrder1189,cfmd_allocator::NativeAllocation>>,
}
impl Default for PayloadRoleBuilder1190{fn default()->Self{Self{rows:Vec::new_in(cfmd_allocator::NativeAllocation),classes:BTreeMap::new(),keys:BTreeMap::new()}}}
impl PayloadRoleBuilder1190 {
    fn len(&self)->usize{self.rows.len()}
    fn push(&mut self,handle:impl Into<Option<PayloadHandle1130>>,class:Vec<i64,cfmd_allocator::NativeAllocation>){self.push_interned(0,handle,Arc::new(class));}
    fn push_shared(&mut self,branch:usize,handle:impl Into<Option<PayloadHandle1130>>,class:ProductClass1128){self.push_interned(branch,handle,class);}
    fn intern(&self,class:&Vec<i64,cfmd_allocator::NativeAllocation>)->ProductClass1128{self.classes.get_key_value(class).map(|(k,_)|Arc::clone(k)).unwrap_or_else(||Arc::new(class.clone()))}
    fn push_interned(&mut self,branch:usize,handle:impl Into<Option<PayloadHandle1130>>,class:ProductClass1128){
        let label=PayloadOrder1189::between(self.rows.last().map(|(l,_)|l),None);
        self.push_labelled1206(label,branch,handle,class);
    }
    fn push_labelled1206(&mut self,label:PayloadOrder1189,branch:usize,handle:impl Into<Option<PayloadHandle1130>>,class:ProductClass1128){
        assert!(self.rows.last().is_none_or(|(last,_)|last<&label));
        let class=self.classes.get_key_value(&class).map(|(k,_)|Arc::clone(k)).unwrap_or(class);
        self.classes.entry(Arc::clone(&class)).or_insert_with(||Vec::new_in(cfmd_allocator::NativeAllocation)).push(label.clone());
        self.keys.entry(class[0]).or_insert_with(||Vec::new_in(cfmd_allocator::NativeAllocation)).push(label.clone());
        self.rows.push((label,PayloadOccurrence1130{branch,handle:handle.into(),class}));
    }
    fn finish(self,keyless:bool)->PayloadRole1130{
        let nc=self.classes.len();let nk=self.keys.len();
        let rows=PayloadRows1189(PersistentOrdMap::from_sorted_unique_in1059(self.rows).expect("strict primary stream"));
        let classes=PersistentOrdMap::from_sorted_unique_stream1079(self.classes.into_iter().map(|(k,v)|(k,PayloadPostings1189::from_labels1190(v))),nc).expect("strict class stream");
        let keys=PersistentOrdMap::from_sorted_unique_stream1079(self.keys.into_iter().map(|(k,v)|(k,PayloadPostings1189::from_labels1190(v))),nk).expect("strict key stream");
        let mut role=PayloadRole1130{rows,classes,keys,..Default::default()};role.finish(keyless);role
    }
}
#[derive(Debug,Clone,PartialEq,Eq)]
struct PayloadInput1130 {
    revision:RevisionId,
    projection:PayloadProductProjection1130,
    roles:Vec<Arc<PayloadRole1130>>,
    mass:u64,
    tree:Option<Arc<TreeEndpoint1131>>,
    atoms:Arc<ProductAtoms1142>,
}
#[derive(Clone,Copy)]
enum PayloadAdmission1191<'a>{
    Independent,
    SourceIssued{patched:&'a [usize]},
}
impl PayloadInput1130 {
    fn new(revision:RevisionId,projection:PayloadProductProjection1130,mut roles:Vec<PayloadRole1130>)->Result<Self,kernel_query::RelQueryError>{
        let keyless=projection.tree_edges.is_empty() && (roles.len()>2 || !projection.output.iter().any(|&(_,column)|column==0));
        for role in &mut roles {role.finish(keyless);}
        Self::from_roles(revision,projection,roles.into_iter().map(Arc::new).collect())
    }
    fn from_roles(revision:RevisionId,projection:PayloadProductProjection1130,roles:Vec<Arc<PayloadRole1130>>)->Result<Self,kernel_query::RelQueryError>{
        Self::from_roles_reusing1131(revision,projection,roles,None,PayloadAdmission1191::Independent)
    }
    fn from_roles_reusing1131(revision:RevisionId,projection:PayloadProductProjection1130,roles:Vec<Arc<PayloadRole1130>>,previous:Option<&Self>,admission:PayloadAdmission1191<'_>)->Result<Self,kernel_query::RelQueryError>{
        if roles.is_empty() || (roles.len()<2&&projection.structural.is_none()) || roles.len()!=projection.columns.len(){return Err(invalid_key_product1127());}
        let previous=previous.filter(|p|p.projection==projection&&p.roles.len()==roles.len());
        if let Some(prior)=previous.filter(|p|p.roles.iter().zip(&roles).all(|(a,b)|Arc::ptr_eq(a,b))){
            return Ok(Self{revision,projection,roles,mass:prior.mass,tree:prior.tree.clone(),atoms:Arc::clone(&prior.atoms)});
        }
        let prior_role=|i:usize|match admission{
            PayloadAdmission1191::Independent=>None,
            PayloadAdmission1191::SourceIssued{patched}=>previous.and_then(|p|{
                let old=&p.roles[i];(Arc::ptr_eq(old,&roles[i])||patched.binary_search(&i).is_ok()).then_some(old.as_ref())
            }),
        };
        if projection.structural.is_none()&&matches!(admission,PayloadAdmission1191::Independent)&&roles.iter().any(|r|r.rows.iter().any(|row|row.handle.is_none())){return Err(invalid_key_product1127());}
        if let Some(spec)=&projection.structural{
            for (i,(axis,role)) in spec.roles.iter().zip(&roles).enumerate(){
                if structural_physical_leaf1192(axis).is_none(){continue;}
                let valid=|row:&PayloadOccurrence1130|row.handle.is_some()==(row.branch==0);
                if let Some(old)=prior_role(i){
                    let mut ok=true;old.rows.0.visit_exact_changes(&role.rows.0,|_,_,after|{if let Some(row)=after{ok&=valid(row);}});
                    if !ok{return Err(invalid_key_product1127());}
                }else if !role.rows.iter().all(valid){return Err(invalid_key_product1127());}
            }
        }
        if !projection.branch_counts.is_empty(){
            if projection.branch_counts.len()!=roles.len(){return Err(invalid_key_product1127());}
            for (i,(role,&count)) in roles.iter().zip(&projection.branch_counts).enumerate(){
                if !role.validate_branches1191(count,prior_role(i)){return Err(invalid_key_product1127());}
            }
        }
        for &(alias,column,value,comparison) in &projection.predicates {
            let role=roles.get(alias).ok_or_else(invalid_key_product1127)?;
            let keep=|class:&ProductClass1128|class.get(column).is_some_and(|v|product_predicate1132(*v,value,comparison));
            if let Some(old)=prior_role(alias){
                let mut valid=true;old.classes.visit_exact_changes(&role.classes,|class,_,after|{if after.is_some(){valid &= keep(class);}});
                if !valid{return Err(invalid_key_product1127());}
            }else if role.classes.keys().any(|class|!keep(class)){return Err(invalid_key_product1127());}
        }
        if projection.structural.is_some()||!projection.tree_edges.is_empty(){
            let (tree,reused)=TreeEndpoint1131::new(&projection,&roles,previous,matches!(admission,PayloadAdmission1191::SourceIssued{..}))?;
            let mass=match reused{Some(mass)=>mass,None=>tree.mass()?};let tree=Arc::new(tree);
            return Ok(Self{revision,projection,roles,mass,tree:Some(tree),atoms:Arc::default()});
        }
        let mut mass=0u64;
        for (key,left) in &roles[0].keys {
            if roles[1..].iter().any(|role|!role.keys.contains_key(key)){continue;}
            let count=roles[1..].iter().try_fold(left.len() as u64,|n,r|n.checked_mul(r.keys[key].len() as u64)).ok_or_else(invalid_key_product1127)?;
            mass=mass.checked_add(count).ok_or_else(invalid_key_product1127)?;
        }
        Ok(Self{revision,projection,roles,mass,tree:None,atoms:Arc::default()})
    }
    fn share_roles(&self,previous:&Self)->Self {
        if self.same_role_roots1188(previous){return self.clone();}
        // A reduction support root is tied to the exact local order labels
        // of its inputs, not merely their equal visible row sequences.
        let mut protected=vec![false;self.roles.len()];
        if let Some(spec)=&self.projection.structural{for (i,axis) in spec.roles.iter().enumerate(){match &axis.kind{StructuralRoleKind1134::Reduction1171{cut} if self.roles[i].reduction1194.is_some()=>protected[cut.start..=i].fill(true),StructuralRoleKind1134::Anti{..} if self.roles[i].anti1205.is_some()=>protected[i]=true,StructuralRoleKind1134::Difference{left_role,..} if self.roles[i].difference1206.is_some()=>{protected[i]=true;protected[*left_role]=true;},StructuralRoleKind1134::RankSlice{cut,..} if cut.fiber_rank1209()=>protected[cut.left_start..=i].fill(true),StructuralRoleKind1134::RankSlice{cut,..}|StructuralRoleKind1134::RankClass{cut} if self.roles[i].rank_cut1207.is_some()=>protected[cut.left_start..=i].fill(true),_=>{}}}}
        let reuse=|i:usize|!protected[i]&&previous.roles.get(i)==Some(&self.roles[i]);
        let roles=self.roles.iter().enumerate().map(|(i,r)|if reuse(i){Arc::clone(&previous.roles[i])}else{Arc::clone(r)}).collect();
        let tree=self.tree.as_ref().map(|current|{
            if self.projection!=previous.projection{return Arc::clone(current);}
            let Some(prior)=previous.tree.as_ref()else{return Arc::clone(current);};
            let indexes=current.roles.iter().enumerate().map(|(i,r)|if reuse(i){Arc::clone(&prior.roles[i])}else{Arc::clone(r)}).collect();
            Arc::new(TreeEndpoint1131{topology:current.topology.clone(),roles:indexes,fixed:current.fixed.clone(),raw_last_varying1144:current.raw_last_varying1144})
        });
        Self{revision:self.revision,projection:self.projection.clone(),roles,mass:self.mass,tree,atoms:Arc::clone(&self.atoms)}
    }
    fn capture(plan:&kernel_query::KeyProductPlan1127,roots:&BTreeMap<SemanticId,Arc<crate::DirectRelationRoot>>,revision:RevisionId)->Result<Self,kernel_query::RelQueryError>{
        Self::capture_reusing(plan,roots,revision,None,None)
    }
    fn capture_reusing(plan:&kernel_query::KeyProductPlan1127,roots:&BTreeMap<SemanticId,Arc<crate::DirectRelationRoot>>,revision:RevisionId,
        previous:Option<(&Self,&BTreeMap<SemanticId,Arc<crate::DirectRelationRoot>>)>,edge:Option<PayloadSourceTransition1193<'_>>) -> Result<Self,kernel_query::RelQueryError>{
        let _phase=cfmd_allocator::AllocationPhase::start("payload1130_input_census");
        let projection=plan.payload_projection.clone().ok_or_else(invalid_key_product1127)?;
        if projection.structural.is_some(){return Self::capture_structural1134(projection,roots,revision,previous,edge);}
        let keyless=projection.tree_edges.is_empty() && (plan.role_sources.len()>2||!projection.output.iter().any(|&(_,c)|c==0));
        let mut roles:Vec<Arc<PayloadRole1130>>=Vec::with_capacity(plan.role_sources.len());
        for (i,branches) in plan.role_sources.iter().enumerate(){
            for branch in branches{if roots.get(&branch.relation).is_none_or(|r|r.revision()>revision){return Err(invalid_key_product1127());}}
            if let Some((old,old_roots))=previous{
                if old.projection==projection && old.roles.len()==plan.role_sources.len() && branches.iter().all(|b|old_roots.get(&b.relation).zip(roots.get(&b.relation)).is_some_and(|(a,b)|Arc::ptr_eq(a,b))){
                    roles.push(Arc::clone(&old.roles[i]));continue;
                }
            }
            if let Some(j)=(0..i).find(|&j|projection.columns[j]==projection.columns[i]&&projection.predicates.is_empty()&&plan.role_sources[j]==*branches){
                roles.push(Arc::clone(&roles[j]));continue;
            }
            let mut role=PayloadRoleBuilder1190::default();
            let mut class=Vec::with_capacity_in(projection.columns[i].len(),cfmd_allocator::NativeAllocation);
            for (ordinal,branch) in branches.iter().enumerate(){
                let root=&roots[&branch.relation];
                root.visit_certified_logical_occurrences1039(|handle,row|{
                    use kernel_query::ProductBranchPredicate1133;
                    let exact_value=|c|match row.get(c){Some(Value::I64(v))=>Ok(*v),_=>Err(invalid_key_product1127())};
                    for predicate in &branch.predicates {
                        let keep=match *predicate{
                            ProductBranchPredicate1133::EqualColumns(l,r)=>exact_value(l)?==exact_value(r)?,
                            ProductBranchPredicate1133::Constant(c,v,comparison)=>product_predicate1132(exact_value(c)?,v,comparison),
                        };
                        if !keep{return Ok(());}
                    }
                    class.clear();
                    for &column in &projection.columns[i]{let Some(Value::I64(value))=branch.columns.get(column).and_then(|&c|row.get(c)) else{return Err(invalid_key_product1127());};class.push(*value);}
                    if projection.predicates.iter().any(|&(alias,column,value,comparison)|alias==i&&!product_predicate1132(class[column],value,comparison)){return Ok(());}
                    let interned=role.intern(&class);
                    role.push_interned(ordinal,handle,interned);Ok(())
                })?;
            }
            roles.push(Arc::new(role.finish(keyless)));
        }
        Self::from_roles_reusing1131(revision,projection,roles,previous.map(|(old,_)|old),PayloadAdmission1191::SourceIssued{patched:&[]})
    }
    // Acyclic equality support under arbitrary local row restrictions.
    fn reduce_tree_support1165(&self,keep:&mut [Vec<bool,cfmd_allocator::NativeAllocation>])->Option<()> {
        let tree=self.tree.as_ref()?;if !tree.topology.tree{return None;}
        let mut edges=Vec::new_in(cfmd_allocator::NativeAllocation);
        let mut order=vec![0];let mut i=0;
        while i<order.len(){let a=order[i];i+=1;for &(b,ac,bc) in &tree.topology.children[a]{edges.push((a,ac,b,bc));order.push(b);}}
        let mut semijoin=|target:usize,tc:usize,source:usize,sc:usize|{
            let mut keys=Vec::new_in(cfmd_allocator::NativeAllocation);
            keys.extend(self.roles[source].rows.iter().zip(&keep[source]).filter(|(_,live)|**live).map(|(r,_)|r.class[sc]));
            keys.sort_unstable();keys.dedup();
            for (row,live) in self.roles[target].rows.iter().zip(&mut keep[target]){*live &= keys.binary_search(&row.class[tc]).is_ok();}
        };
        for &(a,ac,b,bc) in edges.iter().rev(){semijoin(a,ac,b,bc);}
        for &(a,ac,b,bc) in &edges{semijoin(b,bc,a,ac);}
        Some(())
    }
    // For plain equijoins only: the two-pass reduction preserves every
    // ordered output occurrence, not just total mass.
    fn historical_support1165(&self)->Option<Vec<Vec<bool,cfmd_allocator::NativeAllocation>>> {
        if self.projection.structural.is_some(){return None;}
        let mut keep=self.roles.iter().map(|r|{
            let mut v=Vec::with_capacity_in(r.rows.len(),cfmd_allocator::NativeAllocation);v.resize(r.rows.len(),true);v
        }).collect::<Vec<_>>();
        if self.tree.is_some(){self.reduce_tree_support1165(&mut keep)?;}
        else{
            let mut keys=Vec::new_in(cfmd_allocator::NativeAllocation);
            keys.extend(self.roles[0].keys.keys().copied().filter(|key|self.roles[1..].iter().all(|r|r.keys.contains_key(key))));
            for (role,mask) in self.roles.iter().zip(&mut keep){for (row,live) in role.rows.iter().zip(mask){*live=keys.binary_search(&row.class[0]).is_ok();}}
        }
        Some(keep)
    }
    fn erase_unjoined_historical_rows1165(&self)->Result<Option<Arc<Self>>,kernel_query::RelQueryError>{
        let _phase=cfmd_allocator::AllocationPhase::start("payload1165_historical_support");
        let Some(keep)=self.historical_support1165()else{return Ok(None);};
        if keep.iter().flatten().all(|live|*live){return Ok(None);}
        let keyless=self.projection.tree_edges.is_empty()&&(self.hidden_key()||self.roles.len()>2);
        let mut roles:Vec<Arc<PayloadRole1130>>=Vec::with_capacity(self.roles.len());
        for (i,(role,mask)) in self.roles.iter().zip(&keep).enumerate(){
            if mask.iter().all(|live|*live){roles.push(Arc::clone(role));continue;}
            if let Some(j)=(0..i).find(|&j|Arc::ptr_eq(&self.roles[j],role)&&keep[j]==*mask){roles.push(Arc::clone(&roles[j]));continue;}
            let mut reduced=PayloadRoleBuilder1190::default();
            for (row,live) in role.rows.iter().zip(mask){if *live{reduced.push_shared(row.branch,row.handle,Arc::clone(&row.class));}}
            roles.push(Arc::new(reduced.finish(keyless)));
        }
        let reduced=Self::from_roles_reusing1131(self.revision,self.projection.clone(),roles,Some(self),PayloadAdmission1191::Independent)?;
        if reduced.mass!=self.mass{return Err(invalid_key_product1127());}
        Ok(Some(Arc::new(reduced)))
    }
    fn same_role_roots1188(&self,other:&Self)->bool {
        self.projection==other.projection&&self.mass==other.mass&&self.roles.len()==other.roles.len()&&self.roles.iter().zip(&other.roles).all(|(a,b)|Arc::ptr_eq(a,b))
    }
    fn same_geometry(&self,other:&Self)->bool { self.same_role_roots1188(other)||(self.projection==other.projection && self.roles==other.roles && self.mass==other.mass) }
    // Independently captured current endpoints may number interned atoms differently.
    // Physical B1 scan words, decoded to typed values, are the authority; all
    // other structural roles are deterministic functions of these scans.
    fn same_current1142(&self,other:&Self)->bool{
        if self.projection!=other.projection||self.mass!=other.mass{return false;}
        let Some(spec)=self.projection.structural.as_ref().filter(|s|s.uses_atoms1142())else{return self.same_geometry(other);};
        spec.roles.iter().enumerate().all(|(i,axis)|{
            let StructuralRoleKind1134::Scan{codecs,..}=&axis.kind else{return true;};
            let a=&self.roles[i].rows;let b=&other.roles[i].rows;
            a.len()==b.len()&&a.iter().zip(b).all(|(a,b)|a.branch==b.branch&&a.handle==b.handle&&a.class.len()==b.class.len()&&a.class[0]==b.class[0]&&
                if a.branch!=0{a.class==b.class}else{codecs.iter().zip(a.class[1..].iter().zip(&b.class[1..])).all(|(codec,(&a,&b))|if codec.is_atom(){self.atoms.get(a)==other.atoms.get(b)}else{a==b})})
        })
    }
    fn row(&self,left:&[i64],right:&[i64])->kernel_query::Row {
        self.projection.output.iter().map(|&(role,column)|Value::I64(if role==0 {left[column]}else{right[column]})).collect()
    }
    fn hidden_key(&self)->bool { !self.projection.output.iter().any(|&(_,column)|column==0) }
    fn quotient_mass(&self,left:&[i64],right:&[i64],left_before:Option<usize>)->u64 {
        let Some(l)=self.roles[0].quotient.get(left)else{return 0;};
        let Some(r)=self.roles[1].quotient.get(right)else{return 0;};
        let mut mass=0u64;
        let (small,other)=if l.keys.len()<=r.keys.len(){(&l.keys,&r.keys)}else{(&r.keys,&l.keys)};
        for key in small.keys(){if !other.contains_key(key){continue;}
            let lp=self.roles[0].positions(&self.roles[0].classes[&l.keys[key]]);
            let lc=left_before.map_or(lp.len(),|before|lp.before(before));
            let rc=self.roles[1].classes[&r.keys[key]].len();
            // Each term is a disjoint subset of the checked endpoint mass.
            mass+=(lc as u64)*(rc as u64);
        }
        mass
    }
    fn class_mass(&self,left:&ProductClass1128,right:&ProductClass1128)->u64 {
        // Each same-key class product is bounded by the checked total mass.
        self.roles[0].count(left)*self.roles[1].count(right)
    }
}

// Packed rank bitvectors: O(log U) rank, O(log n log U) select. One
// threshold matrix per distinct positive OLD left multiplicity, not per class.
#[derive(Debug,Clone,PartialEq,Eq)]
struct ThresholdLevel1128 { bits:Vec<u64,cfmd_allocator::NativeAllocation>, prefix:Vec<usize,cfmd_allocator::NativeAllocation>, zeros:usize, shift:u32 }
impl ThresholdLevel1128 {
    fn ones(&self,end:usize)->usize {
        let word=end/64;let bit=end%64;
        self.prefix[word]+if bit==0{0}else{(self.bits[word]&((1u64<<bit)-1)).count_ones() as usize}
    }
}
#[derive(Debug,Clone,PartialEq,Eq)]
struct ThresholdIndex1128 { levels:Vec<ThresholdLevel1128,cfmd_allocator::NativeAllocation>, max:u64, len:usize }
impl ThresholdIndex1128 {
    fn new(mut values:Vec<u64,cfmd_allocator::NativeAllocation>)->Self {
        let len=values.len();let max=values.iter().copied().max().unwrap_or(0);let mut levels=Vec::new_in(cfmd_allocator::NativeAllocation);
        let mut reordered=Vec::with_capacity_in(len,cfmd_allocator::NativeAllocation);
        for shift in (0..(64-max.leading_zeros())).rev(){
            let mut bits=Vec::new_in(cfmd_allocator::NativeAllocation);bits.resize(len.div_ceil(64),0u64);
            let mut zeros=0;
            for (i,&v) in values.iter().enumerate(){if (v>>shift)&1==1{bits[i/64]|=1u64<<(i%64);}else{zeros+=1;}}
            let mut prefix=Vec::with_capacity_in(bits.len()+1,cfmd_allocator::NativeAllocation);prefix.push(0);
            for &word in &bits{prefix.push(prefix.last().copied().unwrap()+word.count_ones() as usize);}
            reordered.clear();reordered.extend(values.iter().copied().filter(|v|(v>>shift)&1==0));reordered.extend(values.iter().copied().filter(|v|(v>>shift)&1==1));
            std::mem::swap(&mut values,&mut reordered);
            levels.push(ThresholdLevel1128{bits,prefix,zeros,shift});
        }
        Self{levels,max,len}
    }
    fn rank(&self,end:usize,value:u64)->usize{
        debug_assert!(end<=self.len);if value>=self.max{return end;}
        let bound=value+1;let (mut lo,mut hi,mut count)=(0,end,0);
        for level in &self.levels{
            let a=lo-level.ones(lo);let b=hi-level.ones(hi);
            if (bound>>level.shift)&1==1{count+=b-a;lo=level.zeros+lo-a;hi=level.zeros+hi-b;}
            else{lo=a;hi=b;}
        }
        count
    }
    fn select(&self,rank:usize,value:u64)->Option<usize>{
        if rank>=self.rank(self.len,value){return None;}
        let (mut lo,mut hi)=(1,self.len);
        while lo<hi{let mid=lo+(hi-lo)/2;if self.rank(mid,value)>rank{hi=mid;}else{lo=mid+1;}}
        Some(lo-1)
    }
}
// The hidden-key quotient groups right payloads by their exact old/new
// frequency vectors, not by output class pairs. Every right input occurrence
// appears in one packed rank index per section. Equal left frequency histories
// share construction work without caching or enumerating the output support.
type KeylessCounts1129 = Vec<(i64,u64),cfmd_allocator::NativeAllocation>;
fn keyless_counts1129(role:&PayloadRole1130,group:Option<&KeylessGroup1129>)->KeylessCounts1129 {
    let mut counts=Vec::new_in(cfmd_allocator::NativeAllocation);
    if let Some(group)=group{counts.extend(group.keys.iter().map(|(&key,class)|(key,role.count(class))));}
    counts
}
#[derive(Debug,Clone,PartialEq,Eq,PartialOrd,Ord)]
struct KeylessRightSignature1129 { source:KeylessCounts1129, opposite:KeylessCounts1129 }
#[derive(Debug,Clone,PartialEq,Eq)]
struct KeylessSignatureRank1129 { signature:usize, positions:PayloadPositions1130, ranks:ThresholdIndex1128 }
#[derive(Debug,Clone,PartialEq,Eq)]
struct KeylessRank1129 {
    opposite:Arc<PayloadInput1130>,
    axis:PayloadAxisRank1130,
}
impl KeylessRank1129 {
    fn new(source:&PayloadInput1130,opposite:Arc<PayloadInput1130>)->Self {
        let axis=PayloadAxisRank1130::new(&source.roles[1],&opposite.roles[1]);Self{opposite,axis}
    }
    fn dot(role:&PayloadRole1130,group:&KeylessGroup1129,counts:&KeylessCounts1129,before:Option<usize>)->u64 {
        let mut mass=0;
        let mut add=|class:&ProductClass1128,count:u64|{
            let positions=role.positions(&role.classes[class]);
            let n=before.map_or(positions.len(),|limit|positions.before(limit));
            // Each term is a disjoint subset of the checked endpoint mass.
            mass+=n as u64*count;
        };
        if counts.len()<=group.keys.len(){for &(key,count) in counts{if let Some(class)=group.keys.get(&key){add(class,count);}}}
        else{for (&key,class) in &group.keys{if let Ok(index)=counts.binary_search_by_key(&key,|&(k,_)|k){add(class,counts[index].1);}}}
        mass
    }
    fn rank(&self,source:&PayloadInput1130,left:usize,end:usize)->usize {
        if end==0{return 0;}
        let row=&source.roles[0].rows[left];let payload=&row.class[1..];
        let Some(old_group)=self.opposite.roles[0].quotient.get(payload)else{return end;};
        let source_group=&source.roles[0].quotient[payload];
        self.axis.keys[&row.class[0]].iter().map(|index|{
            let prefix=index.positions.partition_point(|&p|p<end);if prefix==0{return 0;}
            let signature=&self.axis.signatures[index.signature];
            let old=Self::dot(&self.opposite.roles[0],old_group,&signature.opposite,None);
            if old==0{return prefix;}
            let preceding=Self::dot(&source.roles[0],source_group,&signature.source,Some(left));
            let skip=old.saturating_sub(preceding);
            if skip==0{prefix}else{prefix-index.ranks.rank(prefix,skip-1)}
        }).sum()
    }
    fn select(&self,source:&PayloadInput1130,left:usize,rank:usize)->usize{
        let key=source.roles[0].rows[left].class[0];
        let (mut lo,mut hi)=(1,source.roles[1].keys[&key].len());
        while lo<hi{let mid=lo+(hi-lo)/2;if self.rank(source,left,mid)>rank{hi=mid;}else{lo=mid+1;}}
        lo-1
    }
    fn run_masses(&self,source:&PayloadInput1130)->Vec<u64,cfmd_allocator::NativeAllocation>{
        quotient_run_masses1130(source,&self.opposite,|pos|source.roles[1].keys.get(&source.roles[0].rows[pos].class[0]).map_or(0,|right|self.rank(source,pos,right.len()) as u64))
    }
}

fn quotient_run_masses1130(source:&PayloadInput1130,opposite:&PayloadInput1130,mut rank:impl FnMut(usize)->u64)->Vec<u64,cfmd_allocator::NativeAllocation>{
    let left=&source.roles[0];let old=&opposite.roles[0];
    let mut result=Vec::new_in(cfmd_allocator::NativeAllocation);result.resize(left.rows.len(),0);
    let mut patterns=BTreeMap::<(KeylessCounts1129,Vec<i64,cfmd_allocator::NativeAllocation>),Vec<u64,cfmd_allocator::NativeAllocation>>::new();
    for (payload,group) in &left.quotient{
        let mut sequence=Vec::with_capacity_in(group.positions.len(),cfmd_allocator::NativeAllocation);
        sequence.extend(group.positions.iter().map(|&pos|left.rows[pos].class[0]));
        let signature=(keyless_counts1129(old,old.quotient.get(payload)),sequence);
        let masses=patterns.entry(signature).or_insert_with(||{
            let mut masses=Vec::with_capacity_in(group.positions.len(),cfmd_allocator::NativeAllocation);
            masses.extend(group.positions.iter().map(|&pos|rank(pos)));masses
        });
        for (&pos,&mass) in group.positions.iter().zip(masses.iter()){result[pos]=mass;}
    }
    result
}

#[derive(Debug,Clone,PartialEq,Eq)]
enum PayloadRankIndex1130 { Empty, Visible(BTreeMap<(i64,u64),ThresholdIndex1128>), Hidden(Arc<KeylessRank1129>), Nary(Arc<NaryRank1130>), Tree(Arc<TreeRank1131>) }
#[derive(Debug,Clone,PartialEq,Eq)]
struct PayloadRun1130 { left:usize, old_count:u64, rank:u64, mass:u64 }
#[derive(Debug,Clone,PartialEq,Eq)]
struct PayloadSection1130 {
    source:Arc<PayloadInput1130>,
    index:PayloadRankIndex1130,
    runs:Vec<PayloadRun1130,cfmd_allocator::NativeAllocation>,
    mass:u64,
}
impl PayloadSection1130 {
    fn build(source:Arc<PayloadInput1130>,opposite:&Arc<PayloadInput1130>)->Result<Self,kernel_query::RelQueryError>{
        let _phase=cfmd_allocator::AllocationPhase::start("binary_payload1128_threshold");
        if source.same_role_roots1188(opposite){return Ok(Self{source,index:PayloadRankIndex1130::Empty,runs:Vec::new_in(cfmd_allocator::NativeAllocation),mass:0});}
        if source.tree.is_some(){return Self::build_tree1131(source,Arc::clone(opposite));}
        if source.roles.len()>2{return Self::build_nary(source,Arc::clone(opposite));}
        if source.hidden_key(){return Self::build_quotient(source,Arc::clone(opposite));}
        let mut indexes=BTreeMap::new();let mut runs=Vec::new_in(cfmd_allocator::NativeAllocation);let mut mass=0u64;
        for (left,occurrence) in source.roles[0].rows.iter().enumerate(){
            let key=occurrence.class[0];let Some(right)=source.roles[1].keys.get(&key) else{continue;};
            let old_count=opposite.roles[0].count(&occurrence.class);let rank=source.roles[0].class_rank1189(left) as u64;
            let n=if old_count==0{right.len()}else{
                let index=match indexes.entry((key,old_count)){
                    std::collections::btree_map::Entry::Occupied(e)=>e.into_mut(),
                    std::collections::btree_map::Entry::Vacant(e)=>{
                        let mut thresholds=Vec::with_capacity_in(right.len(),cfmd_allocator::NativeAllocation);
                        for pos in source.roles[1].positions(right).iter(){
                            let r=&source.roles[1].rows[pos];let a=source.roles[1].count(&r.class);let b=opposite.roles[1].count(&r.class);
                            let t=old_count.checked_mul(b).ok_or_else(invalid_key_product1127)?.saturating_sub(source.roles[1].class_rank1189(pos) as u64).div_ceil(a);
                            thresholds.push(t);
                        }
                        e.insert(ThresholdIndex1128::new(thresholds))
                    }
                };index.rank(right.len(),rank)
            };
            if n!=0{let n=n as u64;mass=mass.checked_add(n).ok_or_else(invalid_key_product1127)?;runs.push(PayloadRun1130{left,old_count,rank,mass:n});}
        }
        Ok(Self{source,index:PayloadRankIndex1130::Visible(indexes),runs,mass})
    }
    fn build_quotient(source:Arc<PayloadInput1130>,opposite:Arc<PayloadInput1130>)->Result<Self,kernel_query::RelQueryError>{
        let _phase=cfmd_allocator::AllocationPhase::start("binary_payload1129_quotient");
        let quotient=Arc::new(KeylessRank1129::new(&source,opposite));
        let masses=quotient.run_masses(&source);
        let mut runs=Vec::new_in(cfmd_allocator::NativeAllocation);let mut mass=0u64;
        for (left,n) in masses.into_iter().enumerate(){
            if n!=0{mass=mass.checked_add(n).ok_or_else(invalid_key_product1127)?;runs.push(PayloadRun1130{left,old_count:0,rank:0,mass:n});}
        }
        Ok(Self{source,index:PayloadRankIndex1130::Hidden(quotient),runs,mass})
    }
    fn key_position(&self,run:&PayloadRun1130,rank:u64)->Option<usize>{
        if rank>=run.mass{return None;}
        let key=self.source.roles[0].rows[run.left].class[0];let index=usize::try_from(rank).ok()?;
        match &self.index{
            PayloadRankIndex1130::Hidden(quotient)=>Some(quotient.select(&self.source,run.left,index)),
            PayloadRankIndex1130::Empty|PayloadRankIndex1130::Nary(_)|PayloadRankIndex1130::Tree(_)=>None,
            PayloadRankIndex1130::Visible(indexes)=>if run.old_count==0{Some(index)}else{indexes.get(&(key,run.old_count))?.select(index,run.rank)},
        }
    }
    fn position(&self,run:&PayloadRun1130,rank:u64)->Option<usize>{
        let key=self.source.roles[0].rows[run.left].class[0];
        self.source.roles[1].positions(self.source.roles[1].keys.get(&key)?).get(self.key_position(run,rank)?)
    }
    fn positions_at(&self,run:&PayloadRun1130,rank:u64)->Option<Vec<usize>>{
        if matches!(self.index,PayloadRankIndex1130::Empty){return None;}
        if let PayloadRankIndex1130::Tree(index)=&self.index{return index.select(&self.source,run.left,rank,run.mass);}
        if let PayloadRankIndex1130::Nary(index)=&self.index{return index.select(&self.source,run.left,rank,run.mass);}
        Some(vec![run.left,self.position(run,rank)?])
    }
    fn coordinate(&self,run:&PayloadRun1130,rank:u64)->Option<Vec<PayloadHandle1130>>{
        if matches!(self.index,PayloadRankIndex1130::Empty){return None;}
        if matches!(self.index,PayloadRankIndex1130::Tree(_)|PayloadRankIndex1130::Nary(_)){return Some(self.source.handles_at(&self.positions_at(run,rank)?));}
        let right=self.position(run,rank)?;Some(vec![self.source.roles[0].rows[run.left].handle?,self.source.roles[1].rows[right].handle?])
    }
    fn qualified_coordinate1133(&self,run:&PayloadRun1130,rank:u64)->Option<Vec<(usize,PayloadHandle1130)>>{
        Some(self.source.qualified_at1134(&self.positions_at(run,rank)?))
    }
    fn row_at(&self,run:&PayloadRun1130,rank:u64)->Option<kernel_query::Row>{
        if matches!(self.index,PayloadRankIndex1130::Tree(_)|PayloadRankIndex1130::Nary(_)){return Some(self.source.row_at_positions(&self.positions_at(run,rank)?));}
        let right=self.position(run,rank)?;Some(self.source.row(&self.source.roles[0].rows[run.left].class,&self.source.roles[1].rows[right].class))
    }
    fn visit_weighted(&self,mut visit:impl FnMut(u64,&kernel_query::Row)){
        let mut pending:Option<(u64,kernel_query::Row)>=None;
        for run in &self.runs {
            if let PayloadRankIndex1130::Tree(index)=&self.index {
                let tree=self.source.tree.as_ref().expect("tree rank input");
                let last_payload=tree.raw_last_varying1144.unwrap_or_else(||tree.roles.iter().rposition(|r|r.groups.len()>1).unwrap_or(0));
                let uniform=last_payload==0;
                let mut rank=0;
                while rank<run.mass {
                    let (positions,count)=if uniform{
                        let positions=if tree.raw_last_varying1144.is_some(){index.select(&self.source,run.left,rank,run.mass).expect("certified semantic rank")}else{let mut p=vec![0;self.source.roles.len()];p[0]=run.left;p};(positions,run.mass)
                    }else{
                        let positions=index.select(&self.source,run.left,rank,run.mass).expect("certified tree rank");
                        let count=if tree.raw_last_varying1144.is_none()&&rank==0&&index.run_class_mass1137(tree,run.left,&positions)==run.mass{run.mass}else if last_payload+1==positions.len(){
                            let pos=positions[last_payload];(tree.roles[last_payload].run_end1189(pos)-pos) as u64
                        }else{
                            let end=tree.roles[last_payload].run_end1189(positions[last_payload]);
                            tree.selected_run_tail1187(&positions,last_payload,end).expect("certified selected payload interval")
                        };
                        (positions,count)
                    };
                    debug_assert!(count>0&&count<=run.mass-rank);rank+=count;
                    let row=self.source.row_at_positions(&positions);
                    if let Some((mass,old))=&mut pending{if *old==row{*mass+=count;continue;}visit(*mass,old);}
                    pending=Some((count,row));
                }
                continue;
            }
            if let PayloadRankIndex1130::Nary(index)=&self.index{
                let key=self.source.roles[0].rows[run.left].class[0];let uniform=self.source.roles[1..].iter().all(|r|r.key_classes[&key].len()==1);
                let mut rank=0;
                while rank<run.mass{
                    let positions=index.select(&self.source,run.left,rank,run.mass).expect("certified product rank");
                    let last=self.source.roles.last().unwrap();let pos=*positions.last().unwrap();let axis=last.positions(&last.keys[&key]);let at=axis.rank(pos).expect("certified key axis");
                    let count=if uniform{run.mass}else{(last.key_run_end1189(pos)-at) as u64};debug_assert!(count>0&&count<=run.mass-rank);rank+=count;
                    let row=self.source.row_at_positions(&positions);
                    if let Some((mass,old))=&mut pending{if *old==row{*mass+=count;continue;}visit(*mass,old);}
                    pending=Some((count,row));
                }
                continue;
            }
            let left=&self.source.roles[0].rows[run.left];let right=&self.source.roles[1];let positions=right.positions(&right.keys[&left.class[0]]);
            let mut rank=0;
            while rank<run.mass {
                let index=self.key_position(run,rank).expect("certified binary rank");let pos=positions.get(index).expect("certified posting");
                // Within a local class the threshold is nonincreasing, so all
                // later occurrences of this contiguous class run are selected.
                let count=(right.key_run_end1189(pos)-index) as u64;debug_assert!(count>0&&count<=run.mass-rank);rank+=count;
                let row=self.source.row(&left.class,&right.rows[pos].class);
                if let Some((mass,old))=&mut pending{if *old==row{*mass+=count;continue;}visit(*mass,old);}
                pending=Some((count,row));
            }
        }
        if let Some((mass,row))=pending{visit(mass,&row);}
    }
}

// Publication history is a persistent sequence of factorized endpoints. The
// surviving per-class births are the suffix of its chronological birth stream.
// Zero product mass is a complete, independently safe history reclamation.
#[derive(Debug,Clone,PartialEq,Eq)]
struct PayloadChronology1130 { epochs:PersistentOrdMap<RevisionId,Arc<PayloadInput1130>>, base_frontier:u64, mass:u64 }
impl PayloadChronology1130 {
    fn seed(input:&Arc<PayloadInput1130>)->Self{let mut epochs=PersistentOrdMap::default();epochs.insert(input.revision,Arc::clone(input));Self{epochs,base_frontier:0,mass:input.mass}}
    fn successor(&self,frontier:u64,old:&Arc<PayloadInput1130>,new:&Arc<PayloadInput1130>)->Result<(Self,u64,[PayloadSection1130;2]),kernel_query::RelQueryError>{
        let last=self.epochs.iter().next_back().ok_or_else(invalid_key_product1127)?.1;
        if !last.same_geometry(old)||old.revision>=new.revision||last.revision>old.revision{return Err(invalid_key_product1127());}
        let old=Arc::new(old.share_roles(last));let new=Arc::new(new.share_roles(last));
        let positive=PayloadSection1130::build(Arc::clone(&new),&old)?;let negative=PayloadSection1130::build(Arc::clone(&old),&new)?;
        if self.mass.checked_sub(negative.mass).and_then(|m|m.checked_add(positive.mass))!=Some(new.mass){return Err(invalid_key_product1127());}
        let frontier=frontier.checked_add(positive.mass).ok_or_else(invalid_key_product1127)?;
        let mut next=self.clone();next.mass=new.mass;
        if new.mass==0{next.epochs=PersistentOrdMap::default();next.base_frontier=frontier;next.epochs.insert(new.revision,Arc::clone(&new));}
        else if !last.same_geometry(&new){
            // The old endpoint is no longer the current B1 census. Signed
            // sections were issued from the complete endpoints above.
            if let Some(reduced)=last.erase_unjoined_historical_rows1165()?{
                let prior=next.epochs.iter().rev().nth(1).map(|(_,p)|Arc::clone(p));
                if let Some(prior)=prior {
                    if prior.same_geometry(&reduced){next.epochs.remove(&last.revision);}
                    else{next.epochs.insert(last.revision,Arc::new(reduced.share_roles(&prior)));}
                }else{next.epochs.insert(last.revision,reduced);}
            }
            let previous=next.epochs.iter().next_back().ok_or_else(invalid_key_product1127)?.1;
            if !previous.same_geometry(&new){let new=Arc::new(new.share_roles(previous));next.epochs.insert(new.revision,new);}
        }
        Ok((next,frontier,[positive,negative]))
    }
    // Group current classes by their complete multiplicity histories. A
    // signature product may be traversed only within the input class budget.
    // Marginal suffixes are unioned before any physical coordinate is visited.
    fn boundary_roster1165(&self,boundary:Option<RevisionId>,aliases:&[(SemanticId,usize)],consumer:kernel_types::MaterializationId,
        out:&mut BTreeSet<(RevisionId,kernel_types::MaterializationId,u64,SemanticId,PayloadHandle1130)>)->Result<(),kernel_query::RelQueryError>{
        let _phase=cfmd_allocator::AllocationPhase::start("payload1165_fifo_marginals");
        let epochs=self.epochs.values().collect::<Vec<_>>();let current=epochs.last().ok_or_else(invalid_key_product1127)?;
        if current.projection.structural.is_some()||current.roles.len()!=aliases.len()
            ||current.projection.branch_counts.iter().any(|&n|n!=1){return Err(invalid_key_product1127());}
        if current.tree.is_some(){return self.boundary_tree_roster1165(&epochs,current,boundary,aliases,consumer,out);}
        if current.hidden_key(){return Err(invalid_key_product1127());}
        let groups=current.roles.iter().map(|role|{
            let mut by_key=BTreeMap::<i64,Vec<&ProductClass1128,cfmd_allocator::NativeAllocation>>::new();
            for class in role.classes.keys(){by_key.entry(class[0]).or_insert_with(||Vec::new_in(cfmd_allocator::NativeAllocation)).push(class);}
            by_key
        }).collect::<Vec<_>>();
        let mut accounted=0u64;
        for key in groups[0].keys(){
            let Some(classes)=groups.iter().map(|role|role.get(key)).collect::<Option<Vec<_>>>()else{continue;};
            let budget=classes.iter().try_fold(0usize,|n,c|n.checked_add(c.len())).ok_or_else(invalid_key_product1127)?;
            let signatures=classes.iter().enumerate().map(|(role,classes)|{
                let mut groups=BTreeMap::<Vec<u64,cfmd_allocator::NativeAllocation>,Vec<&ProductClass1128,cfmd_allocator::NativeAllocation>>::new();
                for &class in *classes{
                    let mut counts=Vec::with_capacity_in(epochs.len(),cfmd_allocator::NativeAllocation);
                    counts.extend(epochs.iter().map(|e|e.roles[role].count(class)));
                    groups.entry(counts).or_insert_with(||Vec::new_in(cfmd_allocator::NativeAllocation)).push(class);
                }
                groups.into_iter().collect::<Vec<_>>()
            }).collect::<Vec<_>>();
            let combinations=signatures.iter().try_fold(1usize,|n,s|n.checked_mul(s.len()).filter(|&v|v<=budget)).ok_or_else(invalid_key_product1127)?;
            let mut marginals=signatures.iter().map(|groups|{
                let len=epochs.len().checked_mul(groups.len()).ok_or_else(invalid_key_product1127)?;
                let mut counts=Vec::new_in(cfmd_allocator::NativeAllocation);counts.try_reserve_exact(len).map_err(|_|invalid_key_product1127())?;counts.resize(len,0u64);Ok(counts)
            }).collect::<Result<Vec<_>,kernel_query::RelQueryError>>()?;
            let mut indices=vec![0usize;signatures.len()];
            for _ in 0..combinations{
                let tuple=signatures.iter().zip(&indices).map(|(s,&i)|&s[i]).collect::<Vec<_>>();
                let mass_at=|i:usize|{
                    if tuple.iter().any(|(counts,_)|counts[i]==0){return Ok(0);}
                    tuple.iter().try_fold(1u64,|n,(counts,_)|n.checked_mul(counts[i])).ok_or_else(invalid_key_product1127)
                };
                let mut remaining=mass_at(epochs.len()-1)?;
                let represented=tuple.iter().try_fold(remaining,|n,(_,members)|n.checked_mul(members.len() as u64)).ok_or_else(invalid_key_product1127)?;
                accounted=accounted.checked_add(represented).ok_or_else(invalid_key_product1127)?;
                let mut mass=remaining;
                for i in (0..epochs.len()).rev(){
                    if remaining==0{break;}
                    let old=if i==0{0}else{mass_at(i-1)?};
                    let take=remaining.min(mass.saturating_sub(old));
                    if take!=0{
                        if boundary.is_some_and(|b|epochs[i].revision<b){return Err(invalid_key_product1127());}
                        if boundary.is_none_or(|b|epochs[i].revision==b){
                            let mut stride=1u64;
                            for (role,(counts,_)) in tuple.iter().enumerate().rev(){
                                let radix=counts[i];if radix==0{return Err(invalid_key_product1127());}
                                let count=((take-1)/stride+1).min(radix);
                                let entry=&mut marginals[role][i*signatures[role].len()+indices[role]];*entry=(*entry).max(count);
                                stride=stride.checked_mul(radix).ok_or_else(invalid_key_product1127)?;
                            }
                            if stride!=mass{return Err(invalid_key_product1127());}
                        }
                        remaining-=take;
                    }
                    mass=old;
                }
                if remaining!=0{return Err(invalid_key_product1127());}
                for (role,index) in indices.iter_mut().enumerate().rev(){*index+=1;if *index<signatures[role].len(){break;}*index=0;}
            }
            for (role,groups) in signatures.iter().enumerate(){
                for (i,epoch) in epochs.iter().enumerate(){
                    let source=&epoch.roles[role];
                    for (g,(_,members)) in groups.iter().enumerate(){
                        let count=marginals[role][i*groups.len()+g];if count==0{continue;}
                        let count=usize::try_from(count).map_err(|_|invalid_key_product1127())?;
                        for class in members{
                            let positions=source.classes.get(*class).ok_or_else(invalid_key_product1127)?;
                            let start=positions.len().checked_sub(count).ok_or_else(invalid_key_product1127)?;
                            for pos in source.positions(positions).iter().skip(start){let row=&source.rows[pos];if row.branch!=0{return Err(invalid_key_product1127());}out.insert((epoch.revision,consumer,role as u64,aliases[role].0,row.handle.ok_or_else(invalid_key_product1127)?));}
                        }
                    }
                }
            }
        }
        if accounted!=self.mass{return Err(invalid_key_product1127());}
        Ok(())
    }
    // One live output class per role, but arbitrary equality keys in the
    // tree. Split its lexicographic FIFO suffix into disjoint local bounds;
    // exact two-pass support gives every marginal without visiting tuples.
    fn boundary_tree_roster1165(&self,epochs:&[&Arc<PayloadInput1130>],current:&PayloadInput1130,boundary:Option<RevisionId>,aliases:&[(SemanticId,usize)],consumer:kernel_types::MaterializationId,
        out:&mut BTreeSet<(RevisionId,kernel_types::MaterializationId,u64,SemanticId,PayloadHandle1130)>)->Result<(),kernel_query::RelQueryError>{
        let tree=current.tree.as_ref().ok_or_else(invalid_key_product1127)?;
        if !tree.topology.tree{return Err(invalid_key_product1127());}
        if self.mass==0{return Ok(());}
        let payloads=tree.roles.iter().map(|role|role.groups.iter().next().filter(|_|role.groups.len()==1).map(|(p,_)|p)).collect::<Option<Vec<_>>>().ok_or_else(invalid_key_product1127)?;
        let mut remaining=tree.class_count(&payloads);if remaining!=self.mass{return Err(invalid_key_product1127());}
        let mut mass=remaining;
        for i in (0..epochs.len()).rev(){
            if remaining==0{break;}
            let epoch=epochs[i];let geometry=epoch.tree.as_ref().ok_or_else(invalid_key_product1127)?;
            let old=if i==0{0}else{epochs[i-1].tree.as_ref().ok_or_else(invalid_key_product1127)?.class_count(&payloads)};
            let take=remaining.min(mass.saturating_sub(old));
            if take!=0{
                if boundary.is_some_and(|b|epoch.revision<b){return Err(invalid_key_product1127());}
                if boundary.is_none_or(|b|epoch.revision==b){
                    let first=geometry.select_class_at1210(&payloads,mass-take,Some(mass)).ok_or_else(invalid_key_product1127)?;
                    let n=epoch.roles.len();let mut union=epoch.roles.iter().map(|role|{let mut mask=Vec::new_in(cfmd_allocator::NativeAllocation);mask.resize(role.rows.len(),false);mask}).collect::<Vec<_>>();
                    for split in 0..n{
                        let mut keep=epoch.roles.iter().enumerate().map(|(role,rows)|{
                            let mut mask=Vec::with_capacity_in(rows.rows.len(),cfmd_allocator::NativeAllocation);
                            mask.extend(geometry.roles[role].payload_iter().enumerate().map(|(p,class)|class==payloads[role]&&
                                if role<split{p==first[role]}else if role==split{p>first[role]||split+1==n&&p==first[role]}else{true}));mask
                        }).collect::<Vec<_>>();
                        epoch.reduce_tree_support1165(&mut keep).ok_or_else(invalid_key_product1127)?;
                        for (dst,src) in union.iter_mut().zip(keep){for (dst,src) in dst.iter_mut().zip(src){*dst|=src;}}
                    }
                    for (role,mask) in union.into_iter().enumerate(){for (row,live) in epoch.roles[role].rows.iter().zip(mask){if live{if row.branch!=0{return Err(invalid_key_product1127());}out.insert((epoch.revision,consumer,role as u64,aliases[role].0,row.handle.ok_or_else(invalid_key_product1127)?));}}}
                }
                remaining-=take;
            }
            mass=old;
        }
        if remaining!=0{return Err(invalid_key_product1127());}Ok(())
    }
    // Only the explicit full-output boundary enumerates output classes. For
    // each *live* pair, take its newest class-local births, never dead tuples.
    fn live_entries(&self)->Result<Vec<((RevisionId,Vec<usize>),Vec<PayloadHandle1130>,kernel_query::Row)>,kernel_query::RelQueryError>{
        let epochs=self.epochs.values().collect::<Vec<_>>();let current=epochs.last().ok_or_else(invalid_key_product1127)?;
        if current.tree.is_some(){return self.live_tree_entries1131(&epochs,current);}
        if current.roles.len()>2{return self.live_nary_entries(&epochs,current);}
        if current.hidden_key(){return self.live_quotient_entries(&epochs,current);}
        let len=usize::try_from(self.mass).map_err(|_|invalid_key_product1127())?;let mut out=Vec::new();out.try_reserve_exact(len).map_err(|_|invalid_key_product1127())?;
        let mut by_key=BTreeMap::<i64,Vec<&ProductClass1128>>::new();for class in current.roles[1].classes.keys(){by_key.entry(class[0]).or_default().push(class);}
        for left in current.roles[0].classes.keys(){let Some(right_classes)=by_key.get(&left[0])else{continue;};for right in right_classes{
            let mut remaining=current.class_mass(left,right);
            for index in (0..epochs.len()).rev(){if remaining==0{break;}
                let epoch=epochs[index];let mass=epoch.class_mass(left,right);let old=if index==0{0}else{epochs[index-1].class_mass(left,right)};
                let take=remaining.min(mass.saturating_sub(old));if take==0{continue;}
                let lp=epoch.roles[0].positions(epoch.roles[0].classes.get(left).ok_or_else(invalid_key_product1127)?);let rp=epoch.roles[1].positions(epoch.roles[1].classes.get(*right).ok_or_else(invalid_key_product1127)?);
                for rank in mass-take..mass{
                    let l=lp.get((rank/rp.len() as u64) as usize).unwrap();let r=rp.get((rank%rp.len() as u64) as usize).unwrap();
                    out.push(((epoch.revision,vec![l,r]),vec![epoch.roles[0].rows[l].handle.ok_or_else(invalid_key_product1127)?,epoch.roles[1].rows[r].handle.ok_or_else(invalid_key_product1127)?],epoch.row(left,right)));
                }
                remaining-=take;
            }
            if remaining!=0{return Err(invalid_key_product1127());}
        }}
        out.sort_unstable_by(|a,b|a.0.cmp(&b.0));if out.len()!=len||out.windows(2).any(|w|w[0].0>=w[1].0){return Err(invalid_key_product1127());}Ok(out)
    }
    // Only explicit live-output enumeration allocates a set of live pairs.
    // Publication, checkpoints and recovery retain only input-sized owners.
    fn live_quotient_entries(&self,epochs:&[&Arc<PayloadInput1130>],current:&PayloadInput1130)->Result<Vec<((RevisionId,Vec<usize>),Vec<PayloadHandle1130>,kernel_query::Row)>,kernel_query::RelQueryError>{
        let len=usize::try_from(self.mass).map_err(|_|invalid_key_product1127())?;
        let mut out=Vec::new();out.try_reserve_exact(len).map_err(|_|invalid_key_product1127())?;
        let mut visited=BTreeSet::new();
        for (left_key,left_classes) in &current.roles[0].key_classes{
            let Some(right_classes)=current.roles[1].key_classes.get(left_key)else{continue;};
            for left in left_classes{for right in right_classes{
                let (l,r)=(&left[1..],&right[1..]);
                if !visited.insert((l,r)){continue;}
                let mut remaining=current.quotient_mass(l,r,None);
                for index in (0..epochs.len()).rev(){if remaining==0{break;}
                    let epoch=epochs[index];let mass=epoch.quotient_mass(l,r,None);
                    let old=if index==0{0}else{epochs[index-1].quotient_mass(l,r,None)};
                    let take=remaining.min(mass.saturating_sub(old));if take==0{continue;}
                    let lp=epoch.roles[0].quotient.get(l).ok_or_else(invalid_key_product1127)?;
                    let rp=epoch.roles[1].quotient.get(r).ok_or_else(invalid_key_product1127)?;
                    let mut needed=take;
                    for &left_pos in lp.positions.iter().rev(){if needed==0{break;}
                        let left_row=&epoch.roles[0].rows[left_pos];
                        let Some(right_class)=rp.keys.get(&left_row.class[0])else{continue;};
                        let right_positions=epoch.roles[1].positions(&epoch.roles[1].classes[right_class]);
                        let n=needed.min(right_positions.len() as u64) as usize;
                        for right_pos in right_positions.iter().rev().take(n){
                            let right_row=&epoch.roles[1].rows[right_pos];
                            out.push(((epoch.revision,vec![left_pos,right_pos]),vec![left_row.handle.ok_or_else(invalid_key_product1127)?,right_row.handle.ok_or_else(invalid_key_product1127)?],epoch.row(&left_row.class,&right_row.class)));
                        }
                        needed-=n as u64;
                    }
                    if needed!=0{return Err(invalid_key_product1127());}
                    remaining-=take;
                }
                if remaining!=0{return Err(invalid_key_product1127());}
            }}
        }
        out.sort_unstable_by(|a,b|a.0.cmp(&b.0));if out.len()!=len||out.windows(2).any(|w|w[0].0>=w[1].0){return Err(invalid_key_product1127());}Ok(out)
    }
    fn output(&self)->Result<RelationValue,kernel_query::RelQueryError>{Ok(RelationValue::Bag(self.live_entries()?.into_iter().map(|(_,_,row)|row).collect()))}
    fn encode(&self)->Result<Vec<u8>,kernel_query::RelQueryError>{
        let _phase=cfmd_allocator::AllocationPhase::start("binary_payload1129_history_encode");
        let mut out=Vec::new();history_word1129(&mut out,self.base_frontier);history_word1129(&mut out,self.epochs.len() as u64);
        let mut previous:Option<&PayloadInput1130>=None;
        for epoch in self.epochs.values(){
            history_word1129(&mut out,epoch.revision.raw());
            if epoch.projection.structural.as_ref().is_some_and(|s|s.uses_atoms1142()){
                epoch.atoms.encode_since(previous.map_or(0,|p|p.atoms.len()),&mut out)?;
            }
            for (i,role) in epoch.roles.iter().enumerate(){if epoch.projection.structural.as_ref().is_some_and(|p|!matches!(p.roles[i].kind,StructuralRoleKind1134::Scan{..})){continue;}encode_role1129(&mut out,role,previous.map(|p|p.roles[i].as_ref()),epoch.projection.branch_counts.get(i).copied().unwrap_or(1)>1)?;}
            previous=Some(epoch);
        }
        Ok(out)
    }
    fn decode(bytes:&[u8],frontier:u64,checkpoint:RevisionId,current:&PayloadInput1130)->Result<Self,kernel_query::RelQueryError>{
        let _phase=cfmd_allocator::AllocationPhase::start("binary_payload1129_history_decode");
        let mut r=HistoryReader1129(bytes);let base_frontier=r.word()?;let stored=current.projection.structural.as_ref().map_or(current.roles.len(),|p|p.roles.iter().filter(|s|matches!(s.kind,StructuralRoleKind1134::Scan{..})).count());let count=r.count(8+8*stored)?;if count==0{return Err(invalid_key_product1127());}
        let mut epochs=PersistentOrdMap::default();let mut computed=base_frontier;let mut previous:Option<Arc<PayloadInput1130>>=None;
        for _ in 0..count{let revision=RevisionId::new(r.word()?);if revision>checkpoint||previous.as_ref().is_some_and(|p|p.revision>=revision){return Err(invalid_key_product1127());}
            let mut atoms=previous.as_ref().map_or_else(Arc::default,|p|Arc::clone(&p.atoms));
            if current.projection.structural.as_ref().is_some_and(|s|s.uses_atoms1142()){
                ProductAtoms1142::decode_append(&mut atoms,&mut r)?;
            }
            let mut roles=Vec::with_capacity(current.roles.len());
            let mut build=StructuralBuild1136::default();
            for i in 0..current.roles.len(){
                if let Some(axis)=current.projection.structural.as_ref().map(|p|&p.roles[i]){
                    if !matches!(axis.kind,StructuralRoleKind1134::Scan{..}){
                        let derived=structural_control_role1134(axis,&roles,&mut build,&atoms)?;
                        if let Some(old)=previous.as_ref().filter(|p|derived.reduction1194.is_none()&&derived.anti1205.is_none()&&derived.difference1206.is_none()&&derived.rank_cut1207.is_none()&&!matches!(&axis.kind,StructuralRoleKind1134::RankSlice{cut,..} if cut.fiber_rank1209())&&*p.roles[i]==derived){roles.push(Arc::clone(&old.roles[i]));}else{roles.push(Arc::new(derived));}continue;
                    }
                }
                roles.push(decode_role1129(&mut r,current.projection.columns[i].len(),current.projection.structural.is_none()&&current.projection.tree_edges.is_empty()&&(current.hidden_key()||current.roles.len()>2),previous.as_ref().map(|p|&p.roles[i]),current.projection.branch_counts.get(i).copied().unwrap_or(1))?);
            }
            if let Some(spec)=&current.projection.structural{PayloadInput1130::validate_structural1134(spec,&roles,&atoms)?;}
            let mut next=PayloadInput1130::from_roles_reusing1131(revision,current.projection.clone(),roles,previous.as_deref(),PayloadAdmission1191::Independent)?;
            next.atoms=atoms;let next=Arc::new(next);
            if let Some(old)=&previous{if next.mass==0||old.same_geometry(&next)||old.historical_support1165().is_some_and(|keep|keep.iter().flatten().any(|live|!*live)){return Err(invalid_key_product1127());}let delta=PayloadSection1130::build(Arc::clone(&next),old)?;computed=computed.checked_add(delta.mass).ok_or_else(invalid_key_product1127)?;}
            else{if base_frontier!=0&&next.mass!=0{return Err(invalid_key_product1127());}computed=computed.checked_add(next.mass).ok_or_else(invalid_key_product1127)?;}
            epochs.insert(revision,Arc::clone(&next));previous=Some(next);
        }
        if !r.0.is_empty()||computed!=frontier||!previous.as_ref().is_some_and(|p|p.same_current1142(current)){return Err(invalid_key_product1127());}
        let owner=Self{epochs,base_frontier,mass:current.mass};
        if owner.encode()?.as_slice()!=bytes{return Err(invalid_key_product1127());}
        Ok(owner)
    }

}

// An epoch is an ordered vector of immutable alias-role roots. Identical roles are shared;
// changed roles encode exact contiguous old-coordinate copies and literal
// runs. A copy never aliases by value or ignores the handle generation.
const HISTORY_COPY1129:u64=1u64<<63;
const HISTORY_SAME1129:u64=u64::MAX;
fn history_word1129(out:&mut Vec<u8>,value:u64){out.extend_from_slice(&value.to_le_bytes());}
fn encode_occurrence1129(out:&mut Vec<u8>,row:&PayloadOccurrence1130,qualified:bool)->Result<(),kernel_query::RelQueryError>{
    if qualified{history_word1129(out,u64::try_from(row.branch).map_err(|_|invalid_key_product1127())?);}
    match row.handle {
        Some(handle)=>{let slot=u64::try_from(handle.slot).map_err(|_|invalid_key_product1127())?;if slot==u64::MAX{return Err(invalid_key_product1127());}history_word1129(out,slot);history_word1129(out,handle.generation);}
        None=>{if !qualified||row.branch!=1||row.class.iter().any(|&v|v!=0){return Err(invalid_key_product1127());}history_word1129(out,u64::MAX);history_word1129(out,0);}
    }
    for &value in row.class.iter(){out.extend_from_slice(&value.to_le_bytes());}
    Ok(())
}
fn encode_role1129(out:&mut Vec<u8>,role:&PayloadRole1130,previous:Option<&PayloadRole1130>,qualified:bool)->Result<(),kernel_query::RelQueryError>{
    if previous.is_some_and(|old|std::ptr::eq(role,old)||role==old){history_word1129(out,HISTORY_SAME1129);return Ok(());}
    let n=u64::try_from(role.rows.len()).map_err(|_|invalid_key_product1127())?;
    if n>=HISTORY_COPY1129{return Err(invalid_key_product1127());}history_word1129(out,n);
    let Some(old)=previous else{for row in &role.rows{encode_occurrence1129(out,row,qualified)?;}return Ok(());};
    let positions=old.rows.iter().enumerate().map(|(i,row)|((row.branch,row.handle),(i,&row.class))).collect::<BTreeMap<_,_>>();
    let copy_at=|row:&PayloadOccurrence1130|positions.get(&(row.branch,row.handle)).filter(|(_,class)|**class==row.class).map(|(rank,_)|*rank);
    let mut rows=role.rows.iter().peekable();
    while let Some(row)=rows.next(){
        if let Some(prior)=copy_at(row){
            let mut count=1usize;while rows.peek().is_some_and(|r|copy_at(r)==prior.checked_add(count)){rows.next();count+=1;}
            let start=u64::try_from(prior).map_err(|_|invalid_key_product1127())?;if start>=HISTORY_COPY1129-1{return Err(invalid_key_product1127());}
            history_word1129(out,HISTORY_COPY1129|start);history_word1129(out,count as u64);
        }else{
            let offset=out.len();history_word1129(out,0);encode_occurrence1129(out,row,qualified)?;
            let mut count=1u64;while rows.peek().is_some_and(|r|copy_at(r).is_none()){encode_occurrence1129(out,rows.next().unwrap(),qualified)?;count+=1;}
            out[offset..offset+8].copy_from_slice(&count.to_le_bytes());
        }
    }
    Ok(())
}
struct HistoryReader1129<'a>(&'a[u8]);
impl HistoryReader1129<'_>{
    fn word(&mut self)->Result<u64,kernel_query::RelQueryError>{let (head,tail)=self.0.split_at_checked(8).ok_or_else(invalid_key_product1127)?;self.0=tail;Ok(u64::from_le_bytes(head.try_into().map_err(|_|invalid_key_product1127())?))}
    fn count(&mut self,min:usize)->Result<usize,kernel_query::RelQueryError>{let n=usize::try_from(self.word()?).map_err(|_|invalid_key_product1127())?;if n>self.0.len()/min{return Err(invalid_key_product1127());}Ok(n)}
    fn occurrence(&mut self,width:usize,branches:usize)->Result<(usize,Option<PayloadHandle1130>,Vec<i64,cfmd_allocator::NativeAllocation>),kernel_query::RelQueryError>{
        let branch=if branches>1{usize::try_from(self.word()?).map_err(|_|invalid_key_product1127())?}else{0};if branch>=branches{return Err(invalid_key_product1127());}
        let slot=self.word()?;let generation=self.word()?;
        let mut class=Vec::with_capacity_in(width,cfmd_allocator::NativeAllocation);for _ in 0..width{class.push(i64::from_le_bytes(self.word()?.to_le_bytes()));}
        let handle=if slot==u64::MAX{if branch!=1||generation!=0||class.iter().any(|&v|v!=0){return Err(invalid_key_product1127());}None}else{Some(PayloadHandle1130{slot:usize::try_from(slot).map_err(|_|invalid_key_product1127())?,generation})};
        Ok((branch,handle,class))
    }
}
fn decode_role1129(r:&mut HistoryReader1129<'_>,width:usize,hidden:bool,previous:Option<&Arc<PayloadRole1130>>,branches:usize)->Result<Arc<PayloadRole1130>,kernel_query::RelQueryError>{
    let min=(16usize+8*usize::from(branches>1)).checked_add(width.checked_mul(8).ok_or_else(invalid_key_product1127)?).ok_or_else(invalid_key_product1127)?;
    let raw=r.word()?;
    if raw==HISTORY_SAME1129{return previous.cloned().ok_or_else(invalid_key_product1127);}
    if raw>=HISTORY_COPY1129{return Err(invalid_key_product1127());}
    let n=usize::try_from(raw).map_err(|_|invalid_key_product1127())?;
    let max=previous.map_or(0,|p|p.rows.len()).checked_add(r.0.len()/min).ok_or_else(invalid_key_product1127)?;
    if n>max{return Err(invalid_key_product1127());}
    let mut role=PayloadRoleBuilder1190::default();let mut slots=BTreeSet::new();
    if let Some(old)=previous{
        while role.len()<n{
            let code=r.word()?;
            if code&HISTORY_COPY1129!=0{
                let start=usize::try_from(code&!HISTORY_COPY1129).map_err(|_|invalid_key_product1127())?;
                let count=usize::try_from(r.word()?).map_err(|_|invalid_key_product1127())?;
                let end=start.checked_add(count).ok_or_else(invalid_key_product1127)?;
                if count==0||count>n-role.len(){return Err(invalid_key_product1127());}
                if end>old.rows.len(){return Err(invalid_key_product1127());}for row in old.rows.iter_range(start,end){
                    if !slots.insert((row.branch,row.handle.map(|h|h.slot))){return Err(invalid_key_product1127());}role.push_shared(row.branch,row.handle,Arc::clone(&row.class));
                }
            }else{
                let count=usize::try_from(code).map_err(|_|invalid_key_product1127())?;
                if count==0||count>n-role.len()||count>r.0.len()/min{return Err(invalid_key_product1127());}
                for _ in 0..count{let (branch,handle,class)=r.occurrence(width,branches)?;if !slots.insert((branch,handle.map(|h|h.slot))){return Err(invalid_key_product1127());}role.push_shared(branch,handle,Arc::new(class));}
            }
        }
    }else{
        for _ in 0..n{let (branch,handle,class)=r.occurrence(width,branches)?;if !slots.insert((branch,handle.map(|h|h.slot))){return Err(invalid_key_product1127());}role.push_shared(branch,handle,Arc::new(class));}
    }
    Ok(Arc::new(role.finish(hidden)))
}

impl PayloadInput1130 {
    fn suffix_mass1130(&self,key:i64)->u64 {
        if self.roles[1..].iter().any(|r|!r.keys.contains_key(&key)){return 0;}
        self.roles[1..].iter().map(|r|r.keys[&key].len() as u64).product()
    }
    fn positions1130(&self,left:usize,mut rank:u64)->Vec<usize>{
        let key=self.roles[0].rows[left].class[0];let mut positions=vec![left;self.roles.len()];
        for i in (1..self.roles.len()).rev(){let axis=self.roles[i].positions(&self.roles[i].keys[&key]);let n=axis.len() as u64;positions[i]=axis.get((rank%n) as usize).unwrap();rank/=n;}
        debug_assert_eq!(rank,0);positions
    }
    fn handles_at(&self,positions:&[usize])->Vec<PayloadHandle1130>{self.qualified_at1134(positions).into_iter().map(|(_,h)|h).collect()}
    fn row_at_positions(&self,positions:&[usize])->kernel_query::Row{
        if let Some(spec)=&self.projection.structural{
            self.projection.output.iter().zip(&spec.output_codecs).map(|(&(i,c),codec)|self.atoms.decode(codec,self.roles[i].rows[positions[i]].class[c]).expect("certified product word")).collect()
        }else{self.projection.output.iter().map(|&(i,c)|Value::I64(self.roles[i].rows[positions[i]].class[c])).collect()}
    }
    fn class_axes1130<'a>(&'a self,key:i64,payloads:&[&[i64]])->Option<Vec<PayloadPositionView1189<'a>>>{
        self.roles.iter().zip(payloads).map(|(r,p)|Some(r.positions(r.classes.get(r.quotient.get(*p)?.keys.get(&key)?)?))).collect()
    }
    fn class_total1130(&self,key:Option<i64>,payloads:&[&[i64]])->u64{
        let Some(left)=self.roles[0].quotient.get(payloads[0])else{return 0;};
        left.keys.keys().filter(|&&k|key.is_none_or(|v|v==k)).filter_map(|&k|self.class_axes1130(k,payloads)).map(|axes|axes.iter().map(|a|a.len() as u64).product::<u64>()).sum()
    }
}

#[derive(Debug,Clone,PartialEq,Eq)]
struct PayloadAxisRank1130 {
    signatures:Vec<KeylessRightSignature1129,cfmd_allocator::NativeAllocation>,
    keys:BTreeMap<i64,Vec<KeylessSignatureRank1129,cfmd_allocator::NativeAllocation>>,
}
impl PayloadAxisRank1130 {
    fn new(source:&PayloadRole1130,opposite:&PayloadRole1130)->Self{
        let mut intern=BTreeMap::<KeylessRightSignature1129,usize>::new();let mut by_class=BTreeMap::<ProductClass1128,usize>::new();
        for (payload,group) in &source.quotient {
            let signature=KeylessRightSignature1129{source:keyless_counts1129(source,Some(group)),opposite:keyless_counts1129(opposite,opposite.quotient.get(payload))};
            let n=intern.len();let id=*intern.entry(signature).or_insert(n);
            for class in group.keys.values(){by_class.insert(Arc::clone(class),id);}
        }
        let mut signatures=Vec::new_in(cfmd_allocator::NativeAllocation);signatures.extend(intern.into_iter().map(|(s,i)|(i,s)));signatures.sort_unstable_by_key(|v|v.0);
        let mut owned=Vec::with_capacity_in(signatures.len(),cfmd_allocator::NativeAllocation);owned.extend(signatures.into_iter().map(|(_,s)|s));
        let mut keys=BTreeMap::new();
        for (&key,positions) in &source.keys{
            let mut partitions=BTreeMap::<usize,(PayloadPositions1130,Vec<u64,cfmd_allocator::NativeAllocation>)>::new();
            for (index,pos) in source.positions(positions).iter().enumerate(){let row=&source.rows[pos];let id=by_class[&row.class];let (p,r)=partitions.entry(id).or_insert_with(||(Vec::new_in(cfmd_allocator::NativeAllocation),Vec::new_in(cfmd_allocator::NativeAllocation)));p.push(index);r.push(source.class_rank1189(pos) as u64);}
            let mut indexes=Vec::with_capacity_in(partitions.len(),cfmd_allocator::NativeAllocation);
            indexes.extend(partitions.into_iter().map(|(signature,(positions,ranks))|KeylessSignatureRank1129{signature,positions,ranks:ThresholdIndex1128::new(ranks)}));keys.insert(key,indexes);
        }
        Self{signatures:owned,keys}
    }
}

/// One partition per input occurrence. Signature products are traversed on
/// demand; no Cartesian index, tuple array or per-output-class owner.
#[derive(Debug,Clone,PartialEq,Eq)]
struct NaryRank1130 {opposite:Arc<PayloadInput1130>,axes:Vec<PayloadAxisRank1130,cfmd_allocator::NativeAllocation>}
impl NaryRank1130 {
    fn new(source:&PayloadInput1130,opposite:Arc<PayloadInput1130>)->Self{
        let mut axes=Vec::with_capacity_in(source.roles.len()-1,cfmd_allocator::NativeAllocation);
        axes.extend(source.roles[1..].iter().zip(&opposite.roles[1..]).map(|(a,b)|PayloadAxisRank1130::new(a,b)));Self{opposite,axes}
    }
    fn count_at(counts:&KeylessCounts1129,key:i64)->u64{counts.binary_search_by_key(&key,|&(k,_)|k).ok().map_or(0,|i|counts[i].1)}
    fn left_mass(role:&PayloadRole1130,group:&KeylessGroup1129,sigs:&[&KeylessRightSignature1129],old:bool,visible:Option<i64>,before:Option<usize>)->u64{
        let mut total=0u64;
        for (&key,class) in &group.keys{
            if visible.is_some_and(|k|k!=key){continue;}
            let p=role.positions(&role.classes[class]);let n=before.map_or(p.len(),|b|p.before(b));if n==0{continue;}
            let counts=|s:&&KeylessRightSignature1129|Self::count_at(if old{&s.opposite}else{&s.source},key);
            if sigs.iter().any(|s|counts(s)==0){continue;}
            // All factors are positive and the full class term is bounded by
            // the checked endpoint mass, including when only a prefix is used.
            total+=(n as u64)*sigs.iter().map(counts).product::<u64>();
        }
        total
    }
    fn digits(mut n:u64,radices:&[u64])->Vec<u64,cfmd_allocator::NativeAllocation>{
        let mut digits=Vec::with_capacity_in(radices.len(),cfmd_allocator::NativeAllocation);digits.resize(radices.len(),0);
        for (i,&r) in radices.iter().enumerate().rev(){digits[i]=n%r;n/=r;}digits
    }
    /// Count a rectangle in lexicographic product order: global coordinate
    /// < end and class-local coordinate >= skip. Two tightness flags suffice;
    /// each transition is a packed rank query on one input partition.
    fn count_prefix(partitions:&[&KeylessSignatureRank1129],global:&[u64],global_full:bool,local:&[u64])->u64{
        let mut dp=[[0u64;2];2];dp[usize::from(global_full)][0]=1;
        for (i,p) in partitions.iter().enumerate(){
            let n=p.positions.len();let g=global[i] as usize;let before=p.positions.partition_point(|&x|x<g);let through=p.positions.partition_point(|&x|x<=g);let t=local[i];let mut next=[[0u64;2];2];
            for less in 0..2 {for greater in 0..2 {
                let base=dp[less][greater];if base==0{continue;}
                for (new_less,lo,hi) in if less==1{[(1,0,n),(0,0,0)]}else{[(1,0,before),(0,before,through)]}{
                    if lo==hi{continue;}
                    if greater==1{next[new_less][1]+=base*(hi-lo) as u64;}
                    else{
                        let le=p.ranks.rank(hi,t)-p.ranks.rank(lo,t);
                        let lt=if t==0{0}else{p.ranks.rank(hi,t-1)-p.ranks.rank(lo,t-1)};
                        next[new_less][0]+=base*(le-lt) as u64;
                        next[new_less][1]+=base*(hi-lo-le) as u64;
                    }
                }
            }}dp=next;
        }
        dp[1][0]+dp[1][1]
    }
    fn rank(&self,source:&PayloadInput1130,left:usize,end:u64)->u64{
        if end==0{return 0;}
        let row=&source.roles[0].rows[left];let key=row.class[0];let payload=&row.class[1..];
        let Some(old_group)=self.opposite.roles[0].quotient.get(payload)else{return end;};
        let source_group=&source.roles[0].quotient[payload];let visible=(!source.hidden_key()).then_some(key);
        let global_radices:Vec<_>=source.roles[1..].iter().map(|r|r.keys[&key].len() as u64).collect();let global_full=end==global_radices.iter().product();let global=Self::digits(end,&global_radices);
        let choices:Vec<_>=self.axes.iter().map(|a|a.keys[&key].as_slice()).collect();
        let mut partitions=Vec::with_capacity(choices.len());let mut sigs=Vec::with_capacity(choices.len());let mut total=0u64;
        fn walk<'a>(axes:&'a[PayloadAxisRank1130],choices:&[&'a[KeylessSignatureRank1129]],parts:&mut Vec<&'a KeylessSignatureRank1129>,sigs:&mut Vec<&'a KeylessRightSignature1129>,visit:&mut impl FnMut(&[&KeylessSignatureRank1129],&[&KeylessRightSignature1129])){
            let i=parts.len();if i==axes.len(){visit(parts,sigs);return;}
            for p in choices[i]{parts.push(p);sigs.push(&axes[i].signatures[p.signature]);walk(axes,choices,parts,sigs,visit);sigs.pop();parts.pop();}
        }
        walk(&self.axes,&choices,&mut partitions,&mut sigs,&mut |parts,sigs|{
            let old=Self::left_mass(&self.opposite.roles[0],old_group,sigs,true,visible,None);
            let preceding=if old==0{0}else{Self::left_mass(&source.roles[0],source_group,sigs,false,visible,Some(left))};
            let skip=old.saturating_sub(preceding);
            let radices:Vec<_>=sigs.iter().map(|s|Self::count_at(&s.source,key)).collect();let mass=radices.iter().product::<u64>();
            if skip>=mass{return;}
            let local=Self::digits(skip,&radices);total+=Self::count_prefix(parts,&global,global_full,&local);
        });total
    }
    fn select(&self,source:&PayloadInput1130,left:usize,rank:u64,mass:u64)->Option<Vec<usize>>{
        if rank>=mass{return None;}
        let key=source.roles[0].rows[left].class[0];let (mut lo,mut hi)=(1,source.suffix_mass1130(key));
        while lo<hi{let mid=lo+(hi-lo)/2;if self.rank(source,left,mid)>rank{hi=mid;}else{lo=mid+1;}}
        Some(source.positions1130(left,lo-1))
    }
}
impl PayloadSection1130 {
    fn build_nary(source:Arc<PayloadInput1130>,opposite:Arc<PayloadInput1130>)->Result<Self,kernel_query::RelQueryError>{
        let _phase=cfmd_allocator::AllocationPhase::start("payload1130_nary_quotient");
        let index=Arc::new(NaryRank1130::new(&source,opposite));let mut runs=Vec::new_in(cfmd_allocator::NativeAllocation);let mut mass=0u64;
        let masses=quotient_run_masses1130(&source,&index.opposite,|left|index.rank(&source,left,source.suffix_mass1130(source.roles[0].rows[left].class[0])));
        for (left,n) in masses.into_iter().enumerate(){if n!=0{mass=mass.checked_add(n).ok_or_else(invalid_key_product1127)?;runs.push(PayloadRun1130{left,old_count:0,rank:0,mass:n});}}
        Ok(Self{source,index:PayloadRankIndex1130::Nary(index),runs,mass})
    }
}
impl PayloadChronology1130 {
    fn live_nary_entries(&self,epochs:&[&Arc<PayloadInput1130>],current:&PayloadInput1130)->Result<Vec<((RevisionId,Vec<usize>),Vec<PayloadHandle1130>,kernel_query::Row)>,kernel_query::RelQueryError>{
        let len=usize::try_from(self.mass).map_err(|_|invalid_key_product1127())?;let mut out=Vec::new();out.try_reserve_exact(len).map_err(|_|invalid_key_product1127())?;
        let mut visited=BTreeSet::new();
        fn walk<'a>(roles:&'a[Arc<PayloadRole1130>],key:i64,payloads:&mut Vec<&'a[i64]>,visit:&mut impl FnMut(&[&'a[i64]])->Result<(),kernel_query::RelQueryError>)->Result<(),kernel_query::RelQueryError>{
            let i=payloads.len();if i==roles.len(){return visit(payloads);}
            if let Some(classes)=roles[i].key_classes.get(&key){for c in classes{payloads.push(&c[1..]);walk(roles,key,payloads,visit)?;payloads.pop();}}Ok(())
        }
        for &key in current.roles[0].keys.keys(){
            let visible=(!current.hidden_key()).then_some(key);
            walk(&current.roles,key,&mut Vec::new(),&mut |payloads|{
                if !visited.insert((visible,payloads.to_vec())){return Ok(());}
                let mut remaining=current.class_total1130(visible,payloads);
                for i in (0..epochs.len()).rev(){if remaining==0{break;}
                    let epoch=epochs[i];let mass=epoch.class_total1130(visible,payloads);let old=if i==0{0}else{epochs[i-1].class_total1130(visible,payloads)};let take=remaining.min(mass.saturating_sub(old));if take==0{continue;}
                    let left=epoch.roles[0].quotient.get(payloads[0]).ok_or_else(invalid_key_product1127)?;let mut needed=take;
                    for &p in left.positions.iter().rev(){if needed==0{break;}let key=epoch.roles[0].rows[p].class[0];if visible.is_some_and(|v|v!=key){continue;}
                        let Some(axes)=epoch.class_axes1130(key,payloads)else{continue;};let suffix=axes[1..].iter().map(|a|a.len() as u64).product::<u64>();let count=needed.min(suffix);
                        for r in suffix-count..suffix{let mut rank=r;let mut positions=vec![p;axes.len()];for axis in (1..axes.len()).rev(){let n=axes[axis].len() as u64;positions[axis]=axes[axis].get((rank%n) as usize).unwrap();rank/=n;}
                            let row=epoch.row_at_positions(&positions);let handles=epoch.handles_at(&positions);out.push(((epoch.revision,positions),handles,row));}
                        needed-=count;
                    }
                    if needed!=0{return Err(invalid_key_product1127());}remaining-=take;
                }
                if remaining!=0{return Err(invalid_key_product1127());}Ok(())
            })?;
        }
        out.sort_unstable_by(|a,b|a.0.cmp(&b.0));if out.len()!=len||out.windows(2).any(|w|w[0].0>=w[1].0){return Err(invalid_key_product1127());}Ok(out)
    }
}

#[cfg(test)]
mod cont1128_binary_oracle {
    use super::*;
    type Coord=(Vec<PayloadHandle1130>,kernel_query::Row);
    fn input(left:&[(i64,i64)],right:&[(i64,i64)],revision:u64)->Arc<PayloadInput1130>{input_projected(left,right,revision,false)}
    fn input_projected(left:&[(i64,i64)],right:&[(i64,i64)],revision:u64,hidden:bool)->Arc<PayloadInput1130>{
        let projection=PayloadProductProjection1130{structural:None,branch_counts:Vec::new(),predicates:Vec::new(),tree_edges:Vec::new(),columns:vec![vec![0,1],vec![0,1]],output:if hidden{vec![(1,1),(0,1),(1,1)]}else{vec![(0,0),(0,1),(1,1)]}};let mut roles:Vec<PayloadRole1130>=(0..projection.columns.len()).map(|_|PayloadRole1130::default()).collect();
        for (role,rows) in roles.iter_mut().zip([left,right]){for (i,&(key,payload)) in rows.iter().enumerate(){let mut values=Vec::new_in(cfmd_allocator::NativeAllocation);values.extend([key,payload]);role.push(PayloadHandle1130{slot:rows.len()-i,generation:revision},values);}}
        Arc::new(PayloadInput1130::new(RevisionId::new(revision),projection,roles).unwrap())
    }
    fn explicit(input:&PayloadInput1130)->Vec<Coord>{let mut out=Vec::new();for l in &input.roles[0].rows{for r in &input.roles[1].rows{if l.class[0]==r.class[0]{out.push((vec![l.handle.unwrap(),r.handle.unwrap()],input.row(&l.class,&r.class)));}}}out}
    fn surplus(a:&[Coord],b:&[Coord])->Vec<Coord>{let mut used=vec![false;b.len()];a.iter().filter_map(|v|{if let Some(i)=b.iter().enumerate().position(|(i,w)|!used[i]&&w.1==v.1){used[i]=true;None}else{Some(v.clone())}}).collect()}
    fn coordinates(section:&PayloadSection1130)->Vec<Coord>{let mut out=Vec::new();for run in &section.runs{for rank in 0..run.mass{out.push((section.coordinate(run,rank).unwrap(),section.row_at(run,rank).unwrap()));}assert!(section.coordinate(run,run.mass).is_none());}out}
    fn words(mut code:usize)->Vec<(i64,i64)>{let len=code%4;code/=4;(0..len).map(|_|{let v=code%4;code/=4;((v/2) as i64,(v%2) as i64)}).collect()}
    #[test]
    fn cont1128_binary_finite_history(){finite_history(false);}
    #[test]
    fn cont1129_keyless_finite_history(){finite_history(true);}
    fn finite_history(hidden:bool){
        let mut rng=1128u64;let mut draw=||{rng=rng.wrapping_mul(6364136223846793005).wrapping_add(1);((rng>>32)%256) as usize};
        let mut checks=0;for cycle in 0..2000u64{
            let mut old=input_projected(&words(draw()),&words(draw()),cycle*8+1,hidden);let mut live=explicit(&old);let mut owner=PayloadChronology1130::seed(&old);let mut frontier=old.mass;
            for step in 1..7{let new=input_projected(&words(draw()),&words(draw()),cycle*8+1+step,hidden);let before=explicit(&old);let after=explicit(&new);let removed=surplus(&before,&after);let inserted=surplus(&after,&before);let (next,f,sections)=owner.successor(frontier,&old,&new).unwrap();
                assert_eq!(coordinates(&sections[0]),inserted);assert_eq!(coordinates(&sections[1]),removed);
                for (section,expected) in sections.iter().zip([&inserted,&removed]) {let mut weighted=Vec::new();section.visit_weighted(|mass,row|weighted.extend(std::iter::repeat_n(row.clone(),mass as usize)));assert_eq!(weighted,expected.iter().map(|(_,row)|row.clone()).collect::<Vec<_>>());}
                for (_,row) in removed{let index=live.iter().position(|v|v.1==row).unwrap();live.remove(index);}live.extend(inserted);
                assert_eq!(next.live_entries().unwrap().into_iter().map(|(_,h,row)|(h,row)).collect::<Vec<_>>(),live);
                let bytes=next.encode().unwrap();assert_eq!(PayloadChronology1130::decode(&bytes,f,new.revision,&new).unwrap(),next);assert!(PayloadChronology1130::decode(&bytes,f+1,new.revision,&new).is_err());
                if new.mass==0{assert_eq!(next.epochs.len(),1);assert_eq!(next.base_frontier,f);}
                old=new;owner=next;frontier=f;checks+=1;
            }
        }println!("CONT1129_BINARY_ORACLE hidden={hidden} transitions={checks}");
    }
    #[test]
    fn cont1129_keyless_cross_key_aba(){
        let a=input_projected(&[(0,7),(1,7)],&[(0,8),(1,8)],1,true);
        let b=input_projected(&[(2,7),(3,7)],&[(2,8),(3,8)],2,true);
        let c=input_projected(&[(3,7),(2,7),(3,7)],&[(2,8),(3,8)],3,true);
        let d=input_projected(&[(0,7)],&[(0,8)],4,true);
        let mut owner=PayloadChronology1130::seed(&a);let mut frontier=a.mass;let mut expected=explicit(&a);
        for (old,new) in [(&a,&b),(&b,&c),(&c,&d)]{
            let (next,f,sections)=owner.successor(frontier,old,new).unwrap();
            assert!(matches!(sections[0].index,PayloadRankIndex1130::Hidden(_)));
            let removed=surplus(&explicit(old),&explicit(new));let inserted=surplus(&explicit(new),&explicit(old));
            assert_eq!(coordinates(&sections[0]),inserted);assert_eq!(coordinates(&sections[1]),removed);
            for (_,row) in removed{let pos=expected.iter().position(|v|v.1==row).unwrap();expected.remove(pos);}expected.extend(inserted);
            assert_eq!(next.live_entries().unwrap().into_iter().map(|(_,h,r)|(h,r)).collect::<Vec<_>>(),expected);
            let bytes=next.encode().unwrap();assert_eq!(PayloadChronology1130::decode(&bytes,f,new.revision,new).unwrap(),next);
            owner=next;frontier=f;
        }
        assert_eq!(expected.len(),1);assert_eq!(expected[0].0[0].generation,3);
    }
    #[test]
    fn cont1129_keyless_large_separated(){
        let left=(0..4096).map(|i|(i%2,i)).collect::<Vec<_>>();
        let right=(0..4096).map(|i|(i%2,i+10000)).collect::<Vec<_>>();
        let old=input_projected(&left,&right[..2048],1,true);let new=input_projected(&left,&right,2,true);
        let section=PayloadSection1130::build(new,&old).unwrap();
        let PayloadRankIndex1130::Hidden(index)=&section.index else{panic!("hidden quotient")};assert!(index.axis.signatures.len()<=4);assert_eq!(section.mass,4_194_304);assert_eq!(section.runs.len(),4096);
        for run in &section.runs{assert_eq!(run.mass,1024);assert!(section.coordinate(run,0).is_some());assert!(section.coordinate(run,1023).is_some());assert!(section.coordinate(run,1024).is_none());}
    }
    #[test]
    fn cont1129_keyless_large_colliding_signatures(){
        let left=(0..4096).map(|i|(i%2,i/2)).collect::<Vec<_>>();
        let right=(0..4096).map(|i|(i%2,i/2+10000)).collect::<Vec<_>>();
        let old=input_projected(&left,&right[..2048],1,true);let new=input_projected(&left,&right,2,true);
        let section=PayloadSection1130::build(Arc::clone(&new),&old).unwrap();
        let PayloadRankIndex1130::Hidden(index)=&section.index else{panic!("hidden quotient")};
        assert_eq!(index.axis.signatures.len(),2);assert_eq!(index.axis.keys.values().flatten().map(|i|i.positions.len()).sum::<usize>(),4096);
        assert_eq!(section.mass,4_194_304);assert_eq!(section.runs.len(),4096);
        for run in &section.runs{assert_eq!(run.mass,1024);let expected_right=2048+run.left%2;assert_eq!(section.position(run,0),Some(expected_right));assert_eq!(section.position(run,1023),Some(expected_right+2046));}
        println!("CONT1129_COLLIDING_SIGNATURES roles=4096 output={} delta={} runs={} right_signatures={}",new.mass,section.mass,section.runs.len(),index.axis.signatures.len());
    }
    fn stable_input(left:&[(i64,i64)],right:&[(i64,i64)],revision:u64)->Arc<PayloadInput1130>{
        let projection=PayloadProductProjection1130{structural:None,branch_counts:Vec::new(),predicates:Vec::new(),tree_edges:Vec::new(),columns:vec![vec![0,1],vec![0,1]],output:vec![(0,1),(1,1)]};
        let mut roles:Vec<PayloadRole1130>=(0..projection.columns.len()).map(|_|PayloadRole1130::default()).collect();
        for (role,rows) in roles.iter_mut().zip([left,right]){for (slot,&(key,payload)) in rows.iter().enumerate(){let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.extend([key,payload]);role.push(PayloadHandle1130{slot,generation:1},class);}}
        Arc::new(PayloadInput1130::new(RevisionId::new(revision),projection,roles).unwrap())
    }
    #[test]
    fn cont1129_history_copy_checkpoint(){
        let left=(0..4096).map(|i|(i%2,i/2)).collect::<Vec<_>>();let right=(0..4096).map(|i|(i%2,i/2+10000)).collect::<Vec<_>>();
        let old=stable_input(&left,&right[..2048],1);let new=stable_input(&left,&right,2);
        let owner=PayloadChronology1130::seed(&old);let initial=owner.encode().unwrap();
        let (next,frontier,_)=owner.successor(old.mass,&old,&new).unwrap();
        let endpoints=next.epochs.values().collect::<Vec<_>>();
        assert!(Arc::ptr_eq(&endpoints[0].roles[0],&endpoints[1].roles[0]));assert!(!Arc::ptr_eq(&endpoints[0].roles[1],&endpoints[1].roles[1]));
        let bytes=next.encode().unwrap();assert_eq!(bytes.len()-initial.len(),65584);
        let cold=PayloadChronology1130::decode(&bytes,frontier,new.revision,&new).unwrap();assert_eq!(cold,next);
        let endpoints=cold.epochs.values().collect::<Vec<_>>();assert!(Arc::ptr_eq(&endpoints[0].roles[0],&endpoints[1].roles[0]));assert!(Arc::ptr_eq(&endpoints[0].roles[1].rows[0].class,&endpoints[1].roles[1].rows[0].class));
        let copy=initial.len()+24;
        assert_eq!(u64::from_le_bytes(bytes[copy..copy+8].try_into().unwrap()),HISTORY_COPY1129);
        for (offset,value) in [(copy,HISTORY_COPY1129|2048),(copy+8,0),(copy+8,2049),(copy+16,HISTORY_COPY1129)]{
            let mut forged=bytes.clone();forged[offset..offset+8].copy_from_slice(&value.to_le_bytes());assert!(PayloadChronology1130::decode(&forged,frontier,new.revision,&new).is_err());
        }
        let full_snapshot_bytes=16+2*24+(6144+8192)*32;
        println!("CONT1129_HISTORY_COPY initial={} compressed={} full_snapshots={full_snapshot_bytes}",initial.len(),bytes.len());
    }
    #[test]
    fn cont1129_history_copy_reorder_and_aba(){
        let mut old=PayloadRole1130::default();let mut new=PayloadRole1130::default();
        let push=|role:&mut PayloadRole1130,slot,generation,key,payload|{let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.extend([key,payload]);role.push(PayloadHandle1130{slot,generation},class);};
        for slot in 0..5{push(&mut old,slot,1,slot as i64%2,slot as i64);}
        for (slot,generation,key,payload) in [(3,1,1,3),(4,1,0,4),(0,2,0,0),(1,1,1,1),(2,1,0,9),(5,1,0,5)]{push(&mut new,slot,generation,key,payload);}
        old.finish(true);new.finish(true);let old=Arc::new(old);
        let mut bytes=Vec::new();encode_role1129(&mut bytes,&new,Some(&old),false).unwrap();let mut reader=HistoryReader1129(&bytes);
        let decoded=decode_role1129(&mut reader,2,true,Some(&old),1).unwrap();assert!(reader.0.is_empty());assert_eq!(*decoded,new);
        assert!(Arc::ptr_eq(&decoded.rows[0].class,&old.rows[3].class));assert_eq!(decoded.rows[2].handle.unwrap().generation,2);
    }
    #[test]
    fn cont1128_weighted_duplicate_product(){let old=input(&[(0,1);4096],&[(0,2);2048],1);let new=input(&[(0,1);4096],&[(0,2);4096],2);let section=PayloadSection1130::build(new,&old).unwrap();let mut receipts=Vec::new();section.visit_weighted(|mass,row|receipts.push((mass,row.clone())));assert_eq!(receipts,vec![(8_388_608,vec![Value::I64(0),Value::I64(1),Value::I64(2)])]);}
    #[test]
    fn cont1128_packed_threshold_rank(){for n in [0,1,63,64,65,127,128,129,4096]{let mut data=Vec::new_in(cfmd_allocator::NativeAllocation);data.extend((0..n).map(|i|((i*997)%131) as u64));let index=ThresholdIndex1128::new(data.clone());for threshold in [0,1,64,130,131,u64::MAX]{for prefix in [0,n/2,n]{assert_eq!(index.rank(prefix,threshold),data[..prefix].iter().filter(|&&v|v<=threshold).count());}let expected=data.iter().enumerate().filter_map(|(i,&v)|(v<=threshold).then_some(i)).collect::<Vec<_>>();for rank in [0,expected.len()/2,expected.len().saturating_sub(1),expected.len()]{assert_eq!(index.select(rank,threshold),expected.get(rank).copied());}}}}
}

#[cfg(test)]
mod cont1130_nary_oracle {
    use super::*;
    type Coord=(Vec<PayloadHandle1130>,kernel_query::Row);
    fn input(rows:&[Vec<(i64,i64)>],revision:u64,hidden:bool,omit_middle:bool)->Arc<PayloadInput1130>{
        let columns=rows.iter().enumerate().map(|(i,_)|if omit_middle&&i==1{vec![0]}else{vec![0,1]}).collect::<Vec<_>>();
        let mut output=columns.iter().enumerate().filter_map(|(i,c)|(c.len()>1).then_some((i,1))).collect::<Vec<_>>();if !hidden{output.push((rows.len()-1,0));}output.push((0,1));
        let mut roles=Vec::new();for (i,axis) in rows.iter().enumerate(){let mut role=PayloadRole1130::default();for (p,&(key,value)) in axis.iter().enumerate(){let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.push(key);if columns[i].len()>1{class.push(value);}role.push(PayloadHandle1130{slot:axis.len()-p,generation:revision},class);}roles.push(role);}
        Arc::new(PayloadInput1130::new(RevisionId::new(revision),PayloadProductProjection1130{columns,output,tree_edges:Vec::new(),predicates:Vec::new(),branch_counts:Vec::new(),structural:None},roles).unwrap())
    }
    fn explicit(input:&PayloadInput1130)->Vec<Coord>{
        fn walk(input:&PayloadInput1130,key:Option<i64>,prefix:&mut Vec<usize>,out:&mut Vec<Coord>){let i=prefix.len();if i==input.roles.len(){out.push((input.handles_at(prefix),input.row_at_positions(prefix)));return;}for (p,r) in input.roles[i].rows.iter().enumerate(){if key.is_none_or(|k|k==r.class[0]){prefix.push(p);walk(input,Some(r.class[0]),prefix,out);prefix.pop();}}}
        let mut out=Vec::new();walk(input,None,&mut Vec::new(),&mut out);out
    }
    fn surplus(a:&[Coord],b:&[Coord])->Vec<Coord>{let mut used=vec![false;b.len()];a.iter().filter_map(|v|{if let Some(i)=b.iter().enumerate().position(|(i,w)|!used[i]&&v.1==w.1){used[i]=true;None}else{Some(v.clone())}}).collect()}
    fn check_section(section:&PayloadSection1130,expected:&[Coord]){
        let mut actual=Vec::new();for run in &section.runs{for rank in 0..run.mass{actual.push((section.coordinate(run,rank).unwrap(),section.row_at(run,rank).unwrap()));}assert!(section.coordinate(run,run.mass).is_none());}
        assert_eq!(actual,expected);let mut weighted=Vec::new();section.visit_weighted(|mass,row|weighted.extend(std::iter::repeat_n(row.clone(),mass as usize)));assert_eq!(weighted,expected.iter().map(|(_,r)|r.clone()).collect::<Vec<_>>());
        let PayloadRankIndex1130::Nary(index)=&section.index else{panic!("nary rank not selected");};
        let selected=expected.iter().map(|(h,_)|h).collect::<BTreeSet<_>>();
        for (left,r) in section.source.roles[0].rows.iter().enumerate(){let full=section.source.suffix_mass1130(r.class[0]);let mut count=0;for end in 0..=full{assert_eq!(index.rank(&section.source,left,end),count);if end<full{let positions=section.source.positions1130(left,end);count+=u64::from(selected.contains(&section.source.handles_at(&positions)));}}}
    }
    #[test]
    fn cont1130_nary_signed_fifo_rank_oracle(){
        let mut rng=1130u64;let mut draw=||{rng=rng.wrapping_mul(6364136223846793005).wrapping_add(1);(rng>>32) as usize};let mut checked=0;
        for arity in [3,4]{for hidden in [false,true]{for omit in [false,true]{for cycle in 0..400u64{
            let mut draw_input=|rev|{let rows=(0..arity).map(|_|{let n=draw()%5;(0..n).map(|_|((draw()%3) as i64,(draw()%3) as i64)).collect::<Vec<_>>()}).collect::<Vec<_>>();input(&rows,rev,hidden,omit)};
            let mut old=draw_input(cycle*8+1);let mut live=explicit(&old);let mut owner=PayloadChronology1130::seed(&old);let mut frontier=old.mass;
            for step in 1..7{let new=draw_input(cycle*8+1+step);let before=explicit(&old);let after=explicit(&new);let inserted=surplus(&after,&before);let removed=surplus(&before,&after);let (next,f,sections)=owner.successor(frontier,&old,&new).unwrap();check_section(&sections[0],&inserted);check_section(&sections[1],&removed);
                for (_,r) in removed{let i=live.iter().position(|(_,v)|*v==r).unwrap();live.remove(i);}live.extend(inserted);
                assert_eq!(next.live_entries().unwrap().into_iter().map(|(_,h,r)|(h,r)).collect::<Vec<_>>(),live);
                let bytes=next.encode().unwrap();assert_eq!(PayloadChronology1130::decode(&bytes,f,new.revision,&new).unwrap(),next);assert!(PayloadChronology1130::decode(&bytes,f+1,new.revision,&new).is_err());old=new;owner=next;frontier=f;checked+=1;
            }
        }}}}println!("CONT1130_NARY_ORACLE transitions={checked}");
    }
    #[test]
    fn cont1130_nary_same_key_large_rank(){
        let axis=(0..4096).map(|i|(i%2,i/2)).collect::<Vec<_>>();let half=axis[..2048].to_vec();
        let old=input(&[axis.clone(),half,axis.clone()],1,true,false);let new=input(&[axis.clone(),axis.clone(),axis],2,true,false);
        let owner=PayloadChronology1130::seed(&old);let (next,frontier,sections)=owner.successor(old.mass,&old,&new).unwrap();let section=&sections[0];assert_eq!(new.mass,17_179_869_184);assert_eq!(section.mass,8_589_934_592);assert_eq!(sections[1].mass,0);assert_eq!(section.runs.len(),4096);
        for i in [0,1,2048,4095]{let r=&section.runs[i];assert_eq!(r.mass,2_097_152);assert_eq!(section.row_at(r,0),Some(vec![Value::I64(i as i64/2),Value::I64(1024),Value::I64(0),Value::I64(i as i64/2)]));assert_eq!(section.row_at(r,r.mass-1),Some(vec![Value::I64(i as i64/2),Value::I64(2047),Value::I64(2047),Value::I64(i as i64/2)]));}
        let bytes=next.encode().unwrap();assert_eq!(PayloadChronology1130::decode(&bytes,frontier,new.revision,&new).unwrap(),next);println!("CONT1130_NARY_LARGE mass={} births={} runs={} bytes={}",new.mass,section.mass,section.runs.len(),bytes.len());
    }
}

#[cfg(test)]
mod cont1165_payload_support_oracle {
    use super::*;
    type H=PayloadHandle1130;
    type Entry=(RevisionId,Vec<H>,kernel_query::Row);
    fn input(data:&[Vec<(i64,i64)>],revision:u64,hidden:bool)->Arc<PayloadInput1130>{
        let columns=vec![vec![0,1];data.len()];let mut output=(0..data.len()).map(|i|(i,1)).collect::<Vec<_>>();if !hidden{output.push((0,0));}
        let projection=PayloadProductProjection1130{columns,output,tree_edges:vec![],predicates:vec![],branch_counts:vec![],structural:None};
        let roles=data.iter().map(|rows|{let mut role=PayloadRole1130::default();for (slot,&(key,payload)) in rows.iter().enumerate(){let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.extend([key,payload]);role.push(H{slot,generation:revision},class);}role}).collect();
        Arc::new(PayloadInput1130::new(RevisionId::new(revision),projection,roles).unwrap())
    }
    fn explicit(e:&PayloadInput1130)->Vec<Entry>{
        fn walk(e:&PayloadInput1130,positions:&mut Vec<usize>,key:Option<i64>,out:&mut Vec<Entry>){
            let role=positions.len();if role==e.roles.len(){out.push((e.revision,e.handles_at(positions),e.row_at_positions(positions)));return;}
            for (p,row) in e.roles[role].rows.iter().enumerate(){if key.is_none_or(|k|k==row.class[0]){positions.push(p);walk(e,positions,Some(row.class[0]),out);positions.pop();}}
        }
        let mut out=Vec::new();walk(e,&mut Vec::new(),None,&mut out);out
    }
    fn surplus(a:&[Entry],b:&[Entry])->Vec<Entry>{let mut used=vec![false;b.len()];a.iter().filter_map(|v|{if let Some(i)=b.iter().enumerate().position(|(i,w)|!used[i]&&w.2==v.2){used[i]=true;None}else{Some(v.clone())}}).collect()}
    fn aliases(n:usize)->Vec<(SemanticId,usize)>{(0..n).map(|i|(SemanticId::new((i+1) as u128),0)).collect()}
    fn roster(owner:&PayloadChronology1130,boundary:Option<RevisionId>,n:usize)->Result<BTreeSet<(u64,H)>,kernel_query::RelQueryError>{
        let mut out=BTreeSet::new();owner.boundary_roster1165(boundary,&aliases(n),kernel_types::MaterializationId::new(1),&mut out)?;Ok(out.into_iter().map(|(_,_,i,_,h)|(i,h)).collect())
    }
    #[test]
    fn cont1165_payload_fifo_roster_finite(){
        let mut state=1165u64;let mut draw=||{state=state.wrapping_mul(6364136223846793005).wrapping_add(1);(state>>32) as usize};let mut checked=0;
        for n in [2,3,4]{for trial in 0..160u64{
            let varying=trial as usize%n;let mut make=|revision|{let data=(0..n).map(|role|{
                let fixed=[draw()%3,draw()%3];(0..draw()%6).map(|_|{let k=draw()%2;(k as i64,if role==varying{(draw()%3) as i64}else{fixed[k] as i64})}).collect::<Vec<_>>()
            }).collect::<Vec<_>>();input(&data,revision,false)};
            let mut old=make(1);let mut owner=PayloadChronology1130::seed(&old);let mut frontier=old.mass;let mut prior=explicit(&old);let mut live=prior.clone();
            for revision in 2..=5{
                let new=make(revision);let current=explicit(&new);let negative=surplus(&prior,&current);let positive=surplus(&current,&prior);
                for v in negative{let i=live.iter().position(|x|x.2==v.2).unwrap();live.remove(i);}live.extend(positive);
                let (next,f,_)=owner.successor(frontier,&old,&new).unwrap();
                for boundary in std::iter::once(None).chain((1..=revision).map(|r|Some(RevisionId::new(r)))){
                    let actual=roster(&next,boundary,n);
                    if boundary.is_some_and(|b|live.iter().any(|v|v.0<b)){assert!(actual.is_err());}
                    else{let expected=live.iter().filter(|v|boundary.is_none_or(|b|v.0==b)).flat_map(|v|v.1.iter().enumerate().map(|(i,&h)|(i as u64,h))).collect::<BTreeSet<_>>();assert_eq!(actual.unwrap(),expected);}
                    checked+=1;
                }
                let encoded=next.encode().unwrap();assert_eq!(PayloadChronology1130::decode(&encoded,f,new.revision,&new).unwrap(),next);
                old=new;owner=next;frontier=f;prior=current;
            }
        }}
        let multi=input(&[vec![(0,1),(0,2)],vec![(0,3),(0,4)]],1,false);assert_eq!(roster(&PayloadChronology1130::seed(&multi),None,2).unwrap().len(),4);
        let unequal=vec![(0,1),(0,2),(0,2),(0,3),(0,3),(0,3)];let over=input(&[unequal.clone(),unequal.clone(),unequal],1,false);assert!(roster(&PayloadChronology1130::seed(&over),None,3).is_err());
        let hidden=input(&[vec![(0,1)],vec![(0,2)]],1,true);assert!(roster(&PayloadChronology1130::seed(&hidden),None,2).is_err());
        println!("CONT1165_FIFO_ROSTER finite_checks={checked} PASS");
    }
    #[test]
    fn cont1165_payload_fifo_roster_n4096(){
        let n=4096;let a=(0..n).map(|i|(7,i as i64)).collect::<Vec<_>>();let b=vec![(7,9);n];let c=vec![(7,11);n];
        let old=input(&[a.clone(),b.clone(),c.clone()],1,false);let new=input(&[a,b[..n/2].to_vec(),c],2,false);
        let owner=PayloadChronology1130::seed(&old);let (next,f,_)=owner.successor(old.mass,&old,&new).unwrap();assert_eq!(f,1u64<<36);assert_eq!(next.mass,1u64<<35);
        let start=std::time::Instant::now();let live=roster(&next,Some(RevisionId::new(1)),3).unwrap();let elapsed=start.elapsed();
        assert_eq!(live.len(),n*2+n/2);for i in 0..n{assert!(live.contains(&(0,H{slot:i,generation:1})));assert!(live.contains(&(2,H{slot:i,generation:1})));assert_eq!(live.contains(&(1,H{slot:i,generation:1})),i>=n/2);}
        println!("CONT1165_FIFO_ROSTER N4096 mass={} handles={} ms={:.3} PASS",next.mass,live.len(),elapsed.as_secs_f64()*1000.0);
    }
    #[test]
    fn cont1165_payload_signature_roster_n4096(){
        let n=4096;let a=(0..n).map(|i|(7,i as i64)).collect::<Vec<_>>();let b=(0..n).map(|i|(7,10000+i as i64)).collect::<Vec<_>>();let c=(0..n).map(|i|(7,20000+i as i64)).collect::<Vec<_>>();
        let old=input(&[a.clone(),b.clone(),c.clone()],1,false);let new=input(&[a,b[..n/2].to_vec(),c],2,false);
        let owner=PayloadChronology1130::seed(&old);let (next,f,_)=owner.successor(old.mass,&old,&new).unwrap();assert_eq!(f,1u64<<36);assert_eq!(next.mass,1u64<<35);
        let start=std::time::Instant::now();let live=roster(&next,Some(RevisionId::new(1)),3).unwrap();let elapsed=start.elapsed();
        assert_eq!(live.len(),n*2+n/2);for i in 0..n{assert!(live.contains(&(0,H{slot:i,generation:1})));assert!(live.contains(&(2,H{slot:i,generation:1})));assert_eq!(live.contains(&(1,H{slot:i,generation:1})),i<n/2);}
        println!("CONT1165_SIGNATURE_ROSTER N4096 distinct_output_classes={} handles={} ms={:.3} PASS",next.mass,live.len(),elapsed.as_secs_f64()*1000.0);
    }
    #[test]
    fn cont1165_payload_multi_signature_finite(){
        let data=|a:usize,b:usize,c:usize,d:usize|[[(0,1,a),(0,2,b)].into_iter().flat_map(|(k,p,n)|std::iter::repeat_n((k,p),n)).collect::<Vec<_>>(),[(0,3,c),(0,4,d)].into_iter().flat_map(|(k,p,n)|std::iter::repeat_n((k,p),n)).collect::<Vec<_>>()];
        let mut cases=0;
        for a in 1..=3{for b in 1..=3{for c in 1..=3{for d in 1..=3{
            let old=input(&data(a,b,c,d),1,false);let mid=input(&data(b,a,d,c),2,false);let new=input(&data(c,d,a,b),3,false);
            let mut owner=PayloadChronology1130::seed(&old);let mut frontier=old.mass;let mut prior=explicit(&old);let mut live=prior.clone();
            for (before,after) in [(&old,&mid),(&mid,&new)]{
                let current=explicit(after);for v in surplus(&prior,&current){let i=live.iter().position(|x|x.2==v.2).unwrap();live.remove(i);}live.extend(surplus(&current,&prior));
                let (next,f,_)=owner.successor(frontier,before,after).unwrap();let expected=live.iter().flat_map(|v|v.1.iter().enumerate().map(|(i,&h)|(i as u64,h))).collect::<BTreeSet<_>>();assert_eq!(roster(&next,None,2).unwrap(),expected);owner=next;frontier=f;prior=current;cases+=1;
            }
        }}}}println!("CONT1165_MULTI_SIGNATURE finite={cases} PASS");
    }
    #[test]
    fn cont1165_unjoined_support_n4096(){
        let n=4096;let mut a=vec![(1,4);n/2];a.extend(vec![(2,5);n/2]);let mut b=vec![(1,6);n/2];b.extend(vec![(3,7);n/2]);
        let old=input(&[a.clone(),b.clone()],1,false);let current=input(&[a,b[..n/2].to_vec()],2,false);
        let owner=PayloadChronology1130::seed(&old);let initial=owner.encode().unwrap();let (next,frontier,sections)=owner.successor(old.mass,&old,&current).unwrap();
        assert_eq!(frontier,old.mass);assert_eq!(sections[0].mass,0);assert_eq!(sections[1].mass,0);let historical=next.epochs.get(&old.revision).unwrap();
        assert_eq!(historical.roles[0].rows.len(),n/2);assert_eq!(historical.roles[1].rows.len(),n/2);for i in 0..n/2{assert_eq!(historical.roles[0].rows[i].handle,old.roles[0].rows[i].handle);assert_eq!(historical.roles[1].rows[i].handle,old.roles[1].rows[i].handle);}
        assert_eq!(owner.epochs.get(&old.revision).unwrap().roles[0].rows.len(),n);assert_eq!(owner.encode().unwrap(),initial);
        let mut unpruned=owner.clone();unpruned.epochs.insert(current.revision,Arc::clone(&current));let before=unpruned.encode().unwrap();let bytes=next.encode().unwrap();
        assert!(bytes.len()<before.len());assert!(PayloadChronology1130::decode(&before,frontier,current.revision,&current).is_err());assert_eq!(PayloadChronology1130::decode(&bytes,frontier,current.revision,&current).unwrap(),next);
        println!("CONT1165_UNJOINED N4096 mass={} erased={} raw_bytes={} canonical_bytes={} PASS",next.mass,n,before.len(),bytes.len());
    }
}

#[cfg(test)]
#[test]
fn cont1189_persistent_role_oracle_n4096(){
    let n=4096usize;
    let class=|i:usize|{let mut v=Vec::new_in(cfmd_allocator::NativeAllocation);v.extend([(i%7) as i64,(i%31) as i64]);Arc::new(v)};
    let handle=|i|PayloadHandle1130{slot:i,generation:0};
    let mut role=PayloadRole1130::default();
    let mut oracle=(0..n).map(|i|PayloadOccurrence1130{branch:0,handle:Some(handle(i)),class:class(i)}).collect::<Vec<_>>();
    for r in &oracle{role.push_shared(r.branch,r.handle,Arc::clone(&r.class));}
    let pinned=role.clone();let before=cfmd_allocator::PersistentAllocation::snapshot();
    let removed=role.remove_at1189(7).unwrap();assert_eq!(removed,oracle.remove(7));
    let row=PayloadOccurrence1130{branch:0,handle:Some(handle(n)),class:class(5)};role.insert_at1189(11,row.branch,row.handle,Arc::clone(&row.class));oracle.insert(11,row);
    let after=cfmd_allocator::PersistentAllocation::snapshot();
    let shared=role.rows.0.shared_structural_node_count_with(&pinned.rows.0);let total=role.rows.0.structural_node_count();
    let class_shared=role.classes.shared_structural_node_count_with(&pinned.classes);
    let key_shared=role.keys.shared_structural_node_count_with(&pinned.keys);
    assert!(shared>total/2,"primary COW {shared}/{total}");assert!(class_shared>0);
    assert!(pinned.rows.iter().enumerate().all(|(i,r)|r.handle==Some(handle(i))));
    let mut checks=0;
    let mut seed=1189u64;
    for step in 0..180{
        let at=if step<110{1}else{seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);(seed>>32) as usize%oracle.len()};
        let row=PayloadOccurrence1130{branch:0,handle:Some(handle(n+1+step)),class:class(step)};role.insert_at1189(at,row.branch,row.handle,Arc::clone(&row.class));oracle.insert(at,row);
        if step>=110{let d=(at+17)%oracle.len();assert_eq!(role.remove_at1189(d).unwrap(),oracle.remove(d));}
        assert!(role.rows.iter().eq(oracle.iter()));
        for p in [0,at.min(oracle.len()-1),oracle.len()/2,oracle.len()-1]{
            let row=&oracle[p];let cp=oracle.iter().enumerate().filter_map(|(i,r)|(r.class==row.class).then_some(i)).collect::<Vec<_>>();
            let kp=oracle.iter().enumerate().filter_map(|(i,r)|(r.class[0]==row.class[0]).then_some(i)).collect::<Vec<_>>();
            let c=role.positions(&role.classes[&row.class]);let k=role.positions(&role.keys[&row.class[0]]);
            assert_eq!(c.iter().collect::<Vec<_>>(),cp);assert_eq!(k.iter().collect::<Vec<_>>(),kp);
            assert_eq!(c.before(p),cp.partition_point(|&i|i<p));assert_eq!(role.class_rank1189(p),cp.binary_search(&p).unwrap());
            let start=kp.binary_search(&p).unwrap();let end=kp[start..].iter().position(|&i|oracle[i].class!=row.class).map_or(kp.len(),|i|start+i);
            assert_eq!(role.key_run_end1189(p),end);checks+=1;
        }
    }
    assert!(role.rows.0.keys().any(|k|k.tail.is_some()));
    assert_eq!(pinned.rows.len(),n);
    let mut bytes=Vec::new();encode_role1129(&mut bytes,&role,None,false).unwrap();
    let decoded=decode_role1129(&mut HistoryReader1129(&bytes),2,false,None,1).unwrap();assert_eq!(*decoded,role);
    println!("CONT1189_ROLE n={n} shared_rows={shared}/{total} shared_class_pages={class_shared} shared_key_pages={key_shared} patch_requested={} checks={checks} fractional=1 cold=1 PASS",after.requested_bytes-before.requested_bytes);
}

#[cfg(test)]
#[test]
fn cont1191_branch_transition_oracle(){
    let mut builder=PayloadRoleBuilder1190::default();let n=64usize;let class=||{let mut c=Vec::new_in(cfmd_allocator::NativeAllocation);c.push(1);Arc::new(c)};
    for i in 0..n{builder.push_shared(i/16,PayloadHandle1130{slot:i,generation:1},class());}
    let prior=builder.finish(false);assert!(prior.validate_branches1191(4,None));
    let mut checked=0;let mut rejected=0;
    for at in 0..=n{for branch in 0..=4{
        let mut candidate=prior.clone();candidate.insert_at1189(at,branch,PayloadHandle1130{slot:n,generation:1},class());
        let full=candidate.validate_branches1191(4,None);assert_eq!(candidate.validate_branches1191(4,Some(&prior)),full);rejected+=usize::from(!full);checked+=1;
        if at<n{let mut candidate=prior.clone();candidate.remove_at1189(at).unwrap();candidate.insert_at1189(at,branch,PayloadHandle1130{slot:n+1,generation:1},class());
            let full=candidate.validate_branches1191(4,None);assert_eq!(candidate.validate_branches1191(4,Some(&prior)),full);rejected+=usize::from(!full);checked+=1;}
    }}
    for at in 0..n{let mut candidate=prior.clone();candidate.remove_at1189(at).unwrap();assert!(candidate.validate_branches1191(4,Some(&prior)));checked+=1;}
    assert!(!prior.validate_branches1191(0,Some(&prior)));assert!(rejected>0);
    println!("CONT1191_BRANCH_ORACLE checked={checked} rejected={rejected} PASS");
}

#[cfg(test)]
#[test]
fn cont1191_active_class_support_oracle(){
    let class=|active:i64,key:i64|{let mut v=Vec::new_in(cfmd_allocator::NativeAllocation);v.extend([active,key]);Arc::new(v)};
    let handle=|i|PayloadHandle1130{slot:i,generation:1};
    let n=4096usize;let mut builder=PayloadRoleBuilder1190::default();for i in 0..n{builder.push_shared(0,handle(i),class(1,i as i64));}
    let prior=builder.finish(false);let mut next=prior.clone();next.insert_at1189(0,0,handle(n),class(1,1));assert!(prior.same_active_class_support1191(&next));
    next.insert_at1189(next.rows.len(),1,handle(n+1),class(0,0));assert!(prior.same_active_class_support1191(&next));
    next.remove_at1189(1).unwrap();assert!(!prior.same_active_class_support1191(&next));
    let support=|r:&PayloadRole1130|r.classes.keys().filter(|k|k[0]==1).cloned().collect::<BTreeSet<_>>();
    let mut seed=713u64;let mut checked=0;let mut equal=0;
    for i in 0..256{
        let old=next.clone();seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);let at=(seed as usize)%next.rows.len();let c=Arc::clone(&next.rows[at].class);
        match i%4{0=>next.insert_at1189(at,0,handle(n+2+i),c),1=>{next.remove_at1189(at).unwrap();},2=>next.insert_at1189(at,0,handle(n+2+i),class(1,(n+i) as i64)),_=>next.insert_at1189(at,0,handle(n+2+i),class(0,i as i64))};
        let expected=support(&old)==support(&next);assert_eq!(old.same_active_class_support1191(&next),expected);equal+=usize::from(expected);checked+=1;
    }
    assert!(equal>0&&equal<checked);println!("CONT1191_ACTIVE_SUPPORT checks={checked} unchanged={equal} n={n} PASS");
}
