// Exact alias-tree quotient. Retain local input positions, not output tuples.
type TreeKey1131 = Arc<Vec<i64, cfmd_allocator::NativeAllocation>>;
// Persistent support and operation-local sparse tables share a read contract.
#[derive(Debug,Clone)]
enum TreeTable1131 {
    Scratch(Vec<(TreeKey1131,u64),cfmd_allocator::NativeAllocation>),
    EmptySupport,
    SingleSupport(TreeKey1131,u64),
    Support(ConditionalWeightSupport1210),
}
type ConditionalPosting1210=PersistentOrdMap<(i64,TreeKey1131),()>;
#[derive(Debug,Clone)]
enum ConditionalColumn1210 {
    Full(ConditionalPosting1210),
    Implicit{word:i64,exceptions:ConditionalPosting1210},
}
impl ConditionalColumn1210 {
    fn build(primary:&PersistentOrdMap<TreeKey1131,u64>,column:usize,compact:bool)->Self{
        let n=primary.len();let first=primary.key_at_rank(0).expect("weighted support")[column];
        if compact&&primary.keys().all(|key|key[column]==first){return Self::Implicit{word:first,exceptions:PersistentOrdMap::default()};}
        let mut entries=Vec::with_capacity_in(n,cfmd_allocator::MetadataAllocation);
        entries.extend(primary.keys().map(|key|((key[column],Arc::clone(key)),())));entries.sort_unstable();
        if compact{
            let dominant=entries.chunk_by(|a,b|a.0.0==b.0.0).max_by_key(|g|g.len()).expect("nonempty postings");
            if dominant.len()>=n-n/4{
                let word=dominant[0].0.0;let count=n-dominant.len();
                let exceptions=PersistentOrdMap::from_sorted_unique_stream1079(entries.into_iter().filter(|(k,_)|k.0!=word),count).expect("conditional exceptions");
                return Self::Implicit{word,exceptions};
            }
        }
        Self::Full(PersistentOrdMap::from_sorted_unique_stream1079(entries.into_iter(),n).expect("conditional postings"))
    }
    fn posting(&self,value:i64)->Option<&ConditionalPosting1210>{match self{Self::Full(map)=>Some(map),Self::Implicit{word,exceptions}=>(*word!=value).then_some(exceptions)}}
    fn constant(&self)->Option<i64>{match self{
        Self::Full(map)=>{let first=map.key_at_rank(0)?.0;let last=map.key_at_rank(map.len()-1)?.0;(first==last).then_some(first)},
        Self::Implicit{word,exceptions}=>exceptions.is_empty().then_some(*word),
    }}
    fn change(&mut self,primary:&PersistentOrdMap<TreeKey1131,u64>,column:usize,key:&TreeKey1131,inserted:bool){
        let value=key[column];let map=match self{Self::Full(map)=>Some(map),Self::Implicit{word,exceptions}=>(*word!=value).then_some(exceptions)};
        if let Some(map)=map{let posting=(value,Arc::clone(key));if inserted{map.insert(posting,());}else{assert!(map.remove(&posting).is_some());}}
        // Initial implicit admission requires >= 3/4 majority. Promote only
        // after that majority drops below 1/2; membership changes pay for it.
        if matches!(self,Self::Implicit{exceptions,..} if exceptions.len()>primary.len()/2){*self=Self::build(primary,column,false);}
    }
}
/// The primary map is the sole weight owner. Secondary column postings only
/// borrow its immutable keys; weights and original ranks resolve at the root.
#[derive(Debug,Clone)]
struct ConditionalWeightSupport1210 {
    primary:PersistentOrdMap<TreeKey1131,u64>,
    postings:Option<Arc<Vec<ConditionalColumn1210,cfmd_allocator::PersistentAllocation>>>,
}
impl std::ops::Deref for ConditionalWeightSupport1210 {
    type Target=PersistentOrdMap<TreeKey1131,u64>;
    fn deref(&self)->&Self::Target{&self.primary}
}
impl PartialEq for ConditionalWeightSupport1210 {
    fn eq(&self,other:&Self)->bool{self.primary==other.primary}
}
impl Eq for ConditionalWeightSupport1210 {}
impl ConditionalWeightSupport1210 {
    const INDEX_AT:usize=128;
    fn new(primary:PersistentOrdMap<TreeKey1131,u64>)->Self{
        let mut out=Self{primary,postings:None};out.promote();out
    }
    fn promote(&mut self){
        if self.postings.is_some()||self.primary.len()<Self::INDEX_AT{return;}
        let width=self.primary.key_at_rank(0).expect("weighted support").len();
        if width<=1{return;}
        let mut postings=Vec::with_capacity_in(width-1,cfmd_allocator::PersistentAllocation);
        postings.extend((1..width).map(|c|ConditionalColumn1210::build(&self.primary,c,true)));
        self.postings=Some(Arc::new(postings));
    }
    fn replace(&mut self,key:&TreeKey1131,n:u64){
        let present=self.primary.contains_key(key);let inserted=n!=0;
        if inserted{self.primary.insert(Arc::clone(key),n);}else{self.primary.remove(key);}
        if present==inserted{return;}
        if self.primary.len()<Self::INDEX_AT/2{self.postings=None;return;}
        if let Some(postings)=&mut self.postings{
            for (i,column) in Arc::make_mut(postings).iter_mut().enumerate(){column.change(&self.primary,i+1,key,inserted);}
        }else{self.promote();}
    }
    fn column_constant(&self,c:usize)->Option<Option<i64>>{
        let postings=self.postings.as_ref()?;
        if c==0{let first=self.primary.key_at_rank(0)?[0];let last=self.primary.key_at_rank(self.primary.len()-1)?[0];return Some((first==last).then_some(first));}
        Some(postings.get(c-1)?.constant())
    }
    fn best_posting<'a>(&'a self,bindings:&[(usize,usize)],values:&[Option<i64>],mut best:usize)->Option<(&'a ConditionalPosting1210,std::ops::Range<usize>)>{
        if best<=1{return None;}let postings=self.postings.as_ref()?;let mut result=None;
        for &(v,c) in bindings{let Some(value)=values[v]else{continue;};let Some(map)=c.checked_sub(1).and_then(|i|postings.get(i)).and_then(|p|p.posting(value))else{continue;};
            let start=map.partition_point_keys1210(|(word,_)|*word<value);let end=map.partition_point_keys1210(|(word,_)|*word<=value);
            let len=end-start;
            if len==0||len.saturating_mul(4)<best{best=len;result=Some((map,start..end));if len==0{break;}}
        }result
    }
}
enum TreeTableIter1191<'a> {
    Scratch(std::slice::Iter<'a,(TreeKey1131,u64)>),
    Single(Option<(&'a TreeKey1131,&'a u64)>),
    Support(kernel_persistent::PersistentOrdMapIter<'a,TreeKey1131,u64>),
}
impl<'a> Iterator for TreeTableIter1191<'a> {
    type Item=(&'a TreeKey1131,&'a u64);
    fn next(&mut self)->Option<Self::Item>{match self{Self::Scratch(i)=>i.next().map(|(k,n)|(k,n)),Self::Single(i)=>i.take(),Self::Support(i)=>i.next()}}
    fn size_hint(&self)->(usize,Option<usize>){match self{Self::Scratch(i)=>i.size_hint(),Self::Single(i)=>{let n=usize::from(i.is_some());(n,Some(n))},Self::Support(i)=>i.size_hint()}}
}
impl ExactSizeIterator for TreeTableIter1191<'_>{}
impl<'a> IntoIterator for &'a TreeTable1131 {
    type Item=(&'a TreeKey1131,&'a u64);type IntoIter=TreeTableIter1191<'a>;
    fn into_iter(self)->Self::IntoIter{self.iter()}
}
impl TreeTable1131 {
    fn scratch()->Self{Self::Scratch(Vec::new_in(cfmd_allocator::NativeAllocation))}
    fn support(mut entries:impl Iterator<Item=(TreeKey1131,u64)>,len:usize)->Self{
        match len{
            0=>{assert!(entries.next().is_none());Self::EmptySupport},
            1=>{let (k,n)=entries.next().expect("singleton support");assert!(n!=0&&entries.next().is_none());Self::SingleSupport(k,n)},
            _=>Self::Support(ConditionalWeightSupport1210::new(PersistentOrdMap::from_sorted_unique_stream1079(entries,len).expect("strict support stream"))),
        }
    }
    fn empty_support()->Self{Self::EmptySupport}
    #[cfg(test)]
    fn support_map(&self)->&PersistentOrdMap<TreeKey1131,u64>{match self{Self::Support(map)=>map,_=>unreachable!("multi-key support required")}}
    fn change_support(&mut self,key:&TreeKey1131,delta:i128){
        if delta==0{return;}
        fn changed(old:u64,delta:i128)->u64{u64::try_from(i128::from(old).checked_add(delta).expect("support mass")).expect("sealed support mass")}
        match self{
            Self::Scratch(_)=>unreachable!("persistent support required"),
            Self::EmptySupport=>{let n=changed(0,delta);*self=Self::SingleSupport(Arc::clone(key),n);},
            Self::SingleSupport(k,n)=>{
                if k==key{*n=changed(*n,delta);if *n==0{*self=Self::EmptySupport;}}
                else{let m=changed(0,delta);let mut map=PersistentOrdMap::default();map.insert(Arc::clone(k),*n);map.insert(Arc::clone(key),m);*self=Self::Support(ConditionalWeightSupport1210::new(map));}
            }
            Self::Support(map)=>{
                let n=changed(map.get(key).copied().unwrap_or(0),delta);
                map.replace(key,n);
                if map.len()==1{let (k,n)=map.iter().next().expect("remaining support");*self=Self::SingleSupport(Arc::clone(k),*n);}
            }
        }
    }
    fn iter(&self)->TreeTableIter1191<'_>{match self{Self::Scratch(v)=>TreeTableIter1191::Scratch(v.iter()),Self::EmptySupport=>TreeTableIter1191::Single(None),Self::SingleSupport(k,n)=>TreeTableIter1191::Single(Some((k,n))),Self::Support(m)=>TreeTableIter1191::Support(m.iter())}}
    fn len(&self)->usize{match self{Self::Scratch(v)=>v.len(),Self::EmptySupport=>0,Self::SingleSupport(..)=>1,Self::Support(m)=>m.len()}}
    fn is_empty(&self)->bool{self.len()==0}
    fn first_mass(&self)->u64{match self{Self::SingleSupport(_,n)=>*n,Self::Scratch(v)=>v.first().expect("nonempty table").1,Self::Support(m)=>*m.entry_at_rank1189(0).expect("nonempty support").1,Self::EmptySupport=>unreachable!("nonempty support required")}}
    fn key_rank(&self,key:&TreeKey1131)->Option<usize>{match self{Self::Scratch(v)=>v.binary_search_by(|(k,_)|k.cmp(key)).ok(),Self::EmptySupport=>None,Self::SingleSupport(k,_)=>(k==key).then_some(0),Self::Support(m)=>m.rank_of(key)}}
    fn push(&mut self,item:(TreeKey1131,u64)){let Self::Scratch(v)=self else{unreachable!("scratch table required")};v.push(item);}
    fn clear(&mut self){let Self::Scratch(v)=self else{unreachable!("scratch table required")};v.clear();}
}
impl Extend<(TreeKey1131,u64)> for TreeTable1131 {
    fn extend<T:IntoIterator<Item=(TreeKey1131,u64)>>(&mut self,iter:T){let Self::Scratch(v)=self else{unreachable!("scratch table required")};v.extend(iter);}
}
impl PartialEq for TreeTable1131 {
    fn eq(&self,other:&Self)->bool{match (self,other){(Self::Support(a),Self::Support(b))=>a==b,(Self::SingleSupport(a,n),Self::SingleSupport(b,m))=>a==b&&n==m,(Self::EmptySupport,Self::EmptySupport)=>true,_=>self.len()==other.len()&&self.iter().eq(other.iter())}}
}
impl Eq for TreeTable1131{}
impl PartialOrd for TreeTable1131 {fn partial_cmp(&self,other:&Self)->Option<std::cmp::Ordering>{Some(self.cmp(other))}}
impl Ord for TreeTable1131 {
    fn cmp(&self,other:&Self)->std::cmp::Ordering{match (self,other){(Self::Support(a),Self::Support(b)) if a.shares_root_with(b)=>std::cmp::Ordering::Equal,(Self::SingleSupport(a,n),Self::SingleSupport(b,m))=>(a,n).cmp(&(b,m)),_=>self.iter().cmp(other.iter())}}
}
const TREE_CAP1131: u128 = u64::MAX as u128 + 1;
fn tree_add1131(a:u128,b:u128)->u128 { a.saturating_add(b).min(TREE_CAP1131) }
fn tree_mul1131(a:u128,b:u128)->u128 { a.saturating_mul(b).min(TREE_CAP1131) }

include!("causal_graph_rank1132.rs");

#[derive(Debug,Clone,PartialEq,Eq)]
struct TreeTopology1131 { children:Vec<Vec<(usize,usize,usize)>>, graph:EqualityGraph1132, tree:bool }
impl TreeTopology1131 {
    fn new(projection:&PayloadProductProjection1130)->Result<Self,kernel_query::RelQueryError>{
        let n=projection.columns.len();let mut adj=vec![Vec::new();n];
        if n==0||(n==1&&projection.structural.is_none())||(n>1&&projection.tree_edges.is_empty()){return Err(invalid_key_product1127());}
        let graph=EqualityGraph1132::new(projection)?;
        let mut tree=projection.tree_edges.len()+1==n;
        for &((a,ac),(b,bc)) in &projection.tree_edges {
            if a==b{tree=false;continue;}
            adj[a].push((b,ac,bc));adj[b].push((a,bc,ac));
        }
        let mut children=vec![Vec::new();n];let mut seen=vec![false;n];seen[0]=true;let mut todo=vec![0];
        while let Some(a)=todo.pop(){for &(b,ac,bc) in &adj[a]{if !seen[b]{seen[b]=true;todo.push(b);children[a].push((b,ac,bc));}}}
        if !seen.iter().all(|&v|v){return Err(invalid_key_product1127());}Ok(Self{children,graph,tree})
    }
    fn message(&self,node:usize,parent_column:Option<usize>,tables:&[&TreeTable1131])->BTreeMap<i64,u128>{
        let children=self.children[node].iter().map(|&(child,col,child_col)|(col,self.message(child,Some(child_col),tables))).collect::<Vec<_>>();
        let mut output=BTreeMap::new();
        for (keys,count) in tables[node] {
            let mut mass=u128::from(*count);
            for (col,child) in &children{mass=tree_mul1131(mass,child.get(&keys[*col]).copied().unwrap_or(0));if mass==0{break;}}
            if mass!=0{let value=output.entry(parent_column.map_or(0,|c|keys[c])).or_default();*value=tree_add1131(*value,mass);}
        }
        output
    }
    fn rooted_weights1184(&self,tables:&[&TreeTable1131],axis:usize,full:&TreeTable1131)->Vec<u128,cfmd_allocator::NativeAllocation>{
        fn message(node:usize,parent:usize,parent_col:usize,adj:&[Vec<(usize,usize,usize)>],tables:&[&TreeTable1131])->BTreeMap<i64,u128>{
            let children=adj[node].iter().filter(|&&(child,_,_)|child!=parent).map(|&(child,col,child_col)|(col,message(child,node,child_col,adj,tables))).collect::<Vec<_>>();
            let mut out=BTreeMap::new();
            for (key,n) in tables[node]{let weight=children.iter().fold(u128::from(*n),|mass,(col,child)|tree_mul1131(mass,child.get(&key[*col]).copied().unwrap_or(0)));if weight!=0{let m=out.entry(key[parent_col]).or_default();*m=tree_add1131(*m,weight);}}
            out
        }
        let mut adj=self.children.clone();for (parent,children) in self.children.iter().enumerate(){for &(child,col,child_col) in children{adj[child].push((parent,child_col,col));}}
        let messages=adj[axis].iter().map(|&(child,col,child_col)|(col,message(child,axis,child_col,&adj,tables))).collect::<Vec<_>>();
        let mut result=Vec::with_capacity_in(full.len(),cfmd_allocator::NativeAllocation);
        result.extend(full.iter().map(|(key,_)|messages.iter().fold(1,|mass,(col,child)|tree_mul1131(mass,child.get(&key[*col]).copied().unwrap_or(0)))));result
    }
    fn count(&self,tables:&[&TreeTable1131])->u128 {
        if tables.iter().any(|t|t.is_empty()){return 0;}
        if self.tree{self.message(0,None,tables).get(&0).copied().unwrap_or(0)}else{self.graph.count(tables)}
    }
}

#[derive(Debug,Clone,PartialEq,Eq)]
struct TreeGroup1131 {
    positions:PersistentOrdMap<TreeKey1131,PayloadPostings1189>,
    full:Arc<TreeTable1131>,
}
impl Default for TreeGroup1131 {
    fn default()->Self{Self{positions:PersistentOrdMap::default(),full:Arc::new(TreeTable1131::empty_support())}}
}
impl TreeGroup1131 {
    fn finish(&mut self){self.full=Arc::new(TreeTable1131::support(self.positions.iter().map(|(k,p)|(Arc::clone(k),p.len() as u64)),self.positions.len()));}
    fn bounds(&self,rows:&PayloadRows1189,bound:usize)->(TreeTable1131,TreeTable1131){
        let mut prefix=TreeTable1131::scratch();let mut fixed=TreeTable1131::scratch();
        let label=rows.key(bound);
        for (key,positions) in &self.positions{
            let n=label.map_or(positions.len(),|l|positions.before(l));if n!=0{prefix.push((Arc::clone(key),n as u64));}
            if label.is_some()&&positions.at(n)==label{fixed.push((Arc::clone(key),1));}
        }
        (prefix,fixed)
    }
}
#[derive(Debug,Clone)]
struct TreeRole1131 {
    source:Arc<PayloadRole1130>,
    groups:PersistentOrdMap<TreeKey1131,TreeGroup1131>,
    classes:PersistentOrdMap<ProductClass1128,(TreeKey1131,TreeKey1131)>,
    key_groups1211:Option<PersistentOrdMap<(TreeKey1131,TreeKey1131),()>>,
    all:TreeTable1131,
    key_width:usize,
    key_columns:BTreeSet<usize>,
    columns:Vec<usize>,
    inactive_only:bool,
    neutral:TreeKey1131,
}
impl PartialEq for TreeRole1131{
    fn eq(&self,other:&Self)->bool{self.source==other.source&&self.key_width==other.key_width&&self.key_columns==other.key_columns&&self.columns==other.columns&&self.inactive_only==other.inactive_only&&self.all==other.all}
}
impl Eq for TreeRole1131{}
impl TreeRole1131 {
    fn project(class:&ProductClass1128,key_width:usize,key_columns:&BTreeSet<usize>,columns:&[usize])->(TreeKey1131,TreeKey1131){
        let mut keys=Vec::with_capacity_in(key_width,cfmd_allocator::NativeAllocation);keys.extend((0..key_width).map(|c|if key_columns.contains(&c){class[c]}else{0}));
        let mut payload=Vec::with_capacity_in(columns.len(),cfmd_allocator::NativeAllocation);payload.extend(columns.iter().map(|&c|class[c]));
        (Arc::new(payload),Arc::new(keys))
    }
    fn new(role:&Arc<PayloadRole1130>,key_width:usize,key_columns:&BTreeSet<usize>,columns:&[usize],inactive_only:bool)->Self{
        enum ProjectedPosting1190{Shared(PayloadPostings1189),Merged(Vec<PayloadOrder1189,cfmd_allocator::NativeAllocation>)}
        let mut groups=BTreeMap::<TreeKey1131,BTreeMap<TreeKey1131,ProjectedPosting1190>>::new();let mut all=BTreeMap::<TreeKey1131,u64>::new();
        let mut classes=Vec::new_in(cfmd_allocator::NativeAllocation);
        for (class,positions) in &role.classes {
            if inactive_only&&class[0]!=0{continue;}
            let (payload,keys)=Self::project(class,key_width,key_columns,columns);
            let payload=groups.get_key_value(&payload).map(|(p,_)|Arc::clone(p)).unwrap_or(payload);
            let keys=all.get_key_value(&keys).map(|(k,_)|Arc::clone(k)).unwrap_or(keys);
            let group=groups.entry(Arc::clone(&payload)).or_default();
            use std::collections::btree_map::Entry;
            match group.entry(Arc::clone(&keys)){
                Entry::Vacant(e)=>{e.insert(ProjectedPosting1190::Shared(positions.clone()));},
                Entry::Occupied(mut e)=>{let target=e.get_mut();match target{
                    ProjectedPosting1190::Shared(old)=>{let mut labels=Vec::with_capacity_in(old.len()+positions.len(),cfmd_allocator::NativeAllocation);labels.extend(old.iter().cloned());labels.extend(positions.iter().cloned());*target=ProjectedPosting1190::Merged(labels);},
                    ProjectedPosting1190::Merged(labels)=>labels.extend(positions.iter().cloned()),
                }}
            }
            *all.entry(Arc::clone(&keys)).or_default()+=positions.len() as u64;
            classes.push((Arc::clone(class),(payload,keys)));
        }
        let n=groups.len();let groups=PersistentOrdMap::from_sorted_unique_stream1079(groups.into_iter().map(|(payload,positions)|{
            let n=positions.len();let positions=PersistentOrdMap::from_sorted_unique_stream1079(positions.into_iter().map(|(k,v)|(k,match v{
                ProjectedPosting1190::Shared(posting)=>posting,
                ProjectedPosting1190::Merged(mut labels)=>{labels.sort_unstable();PayloadPostings1189::from_labels1190(labels)},
            })),n).expect("strict projected posting stream");
            let mut group=TreeGroup1131{positions,..Default::default()};group.finish();(payload,group)
        }),n).expect("strict projected group stream");
        let classes=PersistentOrdMap::from_sorted_unique_in1059(classes).expect("strict projected class stream");
        // Only group membership is indexed, using shared canonical keys.
        // A keyless payload has exactly one group and needs no directory.
        let key_groups1211=if columns.is_empty(){None}else{
            let mut edges=Vec::new_in(cfmd_allocator::MetadataAllocation);
            for (payload,group) in &groups{edges.extend(group.positions.keys().map(|key|((Arc::clone(key),Arc::clone(payload)),())));}
            edges.sort_unstable();let count=edges.len();Some(PersistentOrdMap::from_sorted_unique_stream1079(edges.into_iter(),count).expect("strict reverse projected group membership"))
        };
        let count=all.len();let all_table=TreeTable1131::support(all.into_iter(),count);
        Self{source:Arc::clone(role),groups,classes,key_groups1211,all:all_table,key_width,key_columns:key_columns.clone(),columns:columns.to_vec(),inactive_only,neutral:Arc::new(Vec::new_in(cfmd_allocator::NativeAllocation))}
    }
    fn patch1189(&self,role:&Arc<PayloadRole1130>)->Self{
        let mut next=self.clone();let mut retired=BTreeSet::new();
        let mut events=Vec::<(TreeKey1131,TreeKey1131,i128),cfmd_allocator::MetadataAllocation>::new_in(cfmd_allocator::MetadataAllocation);
        self.source.rows.0.visit_exact_changes(&role.rows.0,|label,before,after|{
            let before=before.filter(|r|!self.inactive_only||r.class[0]==0).map(|row|{
                if !role.classes.contains_key(&row.class){retired.insert(Arc::clone(&row.class));}
                next.classes[&row.class].clone()
            });
            let after=after.filter(|r|!self.inactive_only||r.class[0]==0).map(|row|{
                if let Some(pair)=next.classes.get(&row.class){pair.clone()}else{
                    let pair=Self::project(&row.class,self.key_width,&self.key_columns,&self.columns);next.classes.insert(Arc::clone(&row.class),pair.clone());pair
                }
            });
            // A raw-only change at the same label does not change projected support or postings.
            if before==after{return;}
            if let Some((payload,key))=before{
                let group=next.groups.get_mut(&payload).expect("sealed projected group");payload_remove_posting1189(&mut group.positions,&key,label);
                events.push((payload,key,-1));
            }
            if let Some((payload,key))=after{
                if !next.groups.contains_key(&payload){next.groups.insert(Arc::clone(&payload),TreeGroup1131::default());}
                let group=next.groups.get_mut(&payload).unwrap();payload_add_posting1189(&mut group.positions,Arc::clone(&key),label.clone());
                events.push((payload,key,1));
            }
        });
        for class in retired{next.classes.remove(&class);}
        // Coalesce signed weights before touching either persistent support root.
        events.sort_unstable_by(|a,b|a.0.cmp(&b.0).then_with(||a.1.cmp(&b.1)));
        for group_events in events.chunk_by(|a,b|a.0==b.0){
            let payload=&group_events[0].0;
            let group=next.groups.get_mut(payload).expect("touched projected group");
            for key_events in group_events.chunk_by(|a,b|a.1==b.1){
                let delta=key_events.iter().map(|e|e.2).sum();
                if delta!=0{
                    let key=&key_events[0].1;let existed=group.full.key_rank(key).is_some();
                    Arc::make_mut(&mut group.full).change_support(key,delta);
                    let present=group.positions.contains_key(key);
                    if existed!=present{if let Some(index)=&mut next.key_groups1211{
                        let edge=(Arc::clone(key),Arc::clone(payload));if present{assert!(index.insert(edge,()).is_none());}else{assert!(index.remove(&edge).is_some());}
                    }}
                }
            }
            if group.positions.is_empty(){debug_assert!(group.full.is_empty());next.groups.remove(payload);}
        }
        events.sort_unstable_by(|a,b|a.1.cmp(&b.1));
        for key_events in events.chunk_by(|a,b|a.1==b.1){let delta=key_events.iter().map(|e|e.2).sum();next.all.change_support(&key_events[0].1,delta);}
        next.source=Arc::clone(role);next
    }
    fn len(&self)->usize{self.source.rows.len()}
    fn payload_at(&self,p:usize)->Option<&TreeKey1131>{let row=self.source.rows.get(p)?;Some(self.classes.get(&row.class).map_or(&self.neutral,|(payload,_)|payload))}
    fn payload_iter(&self)->impl Iterator<Item=&TreeKey1131>{self.source.rows.iter().map(|row|self.classes.get(&row.class).map_or(&self.neutral,|(payload,_)|payload))}
    fn positions<'a>(&'a self,postings:&'a PayloadPostings1189)->PayloadPositionView1189<'a>{self.source.positions(postings)}
    fn run_end1189(&self,p:usize)->usize{self.source.raw_run_end1189(p)}
}

impl EqualityAssignments1140<'_>{
    fn unique_group(&self,i:usize,role:&TreeRole1131,group:&TreeGroup1131)->Option<usize>{
        let mut candidate=None;for (key,_) in self.graph.matching1210(i,&self.values,&group.full){let positions=group.positions.get(key)?;if positions.len()!=1||candidate.is_some(){return None;}candidate=role.positions(positions).get(0);}candidate
    }
    fn unique_role(&self,i:usize,role:&TreeRole1131)->Option<usize>{
        if role.groups.len()==1{return self.unique_group(i,role,role.groups.values().next()?);}
        // Resolve uniqueness in the indexed projected support, not by walking
        // raw classes. The reverse directory owns neither weights nor labels.
        let mut matched=self.graph.matching1210(i,&self.values,&role.all);
        let (key,mass)=matched.next()?;if *mass!=1||matched.next().is_some(){return None;}
        let directory=role.key_groups1211.as_ref()?;
        let rank=directory.partition_point_keys1210(|(candidate,_)|candidate<key);
        let (candidate,payload)=directory.key_at_rank(rank)?;if candidate!=key{return None;}
        let postings=role.groups.get(payload)?.positions.get(key)?;if postings.len()!=1{return None;}
        role.positions(postings).get(0)
    }
}

#[derive(Debug,Clone,PartialEq,Eq)]
struct TreeEndpoint1131 { topology:TreeTopology1131, roles:Vec<Arc<TreeRole1131>>, fixed:Vec<Option<usize>>, raw_last_varying1144:Option<usize> }
impl TreeEndpoint1131 {
    fn new(projection:&PayloadProductProjection1130,roles:&[Arc<PayloadRole1130>],previous:Option<&PayloadInput1130>,source_issued:bool)->Result<(Self,Option<u64>),kernel_query::RelQueryError>{
        let mut topology=TreeTopology1131::new(projection)?;let n=roles.len();let mut widths=vec![0;n];let mut key_columns=vec![BTreeSet::new();n];let mut output=vec![Vec::new();n];
        for &(l,r) in &projection.tree_edges{for (i,c) in [l,r]{widths[i]=widths[i].max(c+1);key_columns[i].insert(c);}}
        let class_output=projection.structural.as_ref().map_or(projection.output.as_slice(),|s|s.output_classes.as_slice());
        for &(i,c) in class_output{if !output[i].contains(&c){output[i].push(c);}}
        let raw_last_varying1144=if class_output!=projection.output.as_slice(){
            // Signed ranks use semantic classes. Raw weighted visitation uses
            // a different boundary: raw columns can vary within one class.
            let mut raw_columns=vec![Vec::new();n];
            for &(i,c) in &projection.output{raw_columns[i].push(c);}
            Some(roles.iter().zip(&raw_columns).rposition(|(r,cols)|{
                if cols.is_empty(){return false;}
                let mut keys=r.classes.keys();let Some(first)=keys.next()else{return false;};
                keys.any(|key|cols.iter().any(|&c|key[c]!=first[c]))
            }).unwrap_or(0))
        }else{None};
        let hidden=projection.structural.as_ref().map_or_else(||vec![false;n],|spec|kernel_query::structural_consumed_roles1141(&spec.roles));
        let mut fixed=vec![None;n];
        for (i,role) in roles.iter().enumerate(){if hidden[i]{let units=role.keys.get(&0).ok_or_else(invalid_key_product1127)?;if units.len()!=1{return Err(invalid_key_product1127());}fixed[i]=Some(role.rows.rank(units.at(0).expect("sealed singleton control")));}}
        let mut indexes:Vec<Arc<TreeRole1131>>=Vec::with_capacity(n);
        for (i,role) in roles.iter().enumerate(){
            if let Some(p)=previous{if p.roles.get(i).is_some_and(|old|Arc::ptr_eq(old,role)){if let Some(tree)=&p.tree{indexes.push(Arc::clone(&tree.roles[i]));continue;}}}
            if let Some(j)=(0..i).find(|&j|hidden[j]==hidden[i]&&widths[j]==widths[i]&&key_columns[j]==key_columns[i]&&output[j]==output[i]&&Arc::ptr_eq(&roles[j],role)){indexes.push(Arc::clone(&indexes[j]));continue;}
            let incremental=projection.structural.as_ref().is_some_and(|spec|matches!(spec.roles[i].kind,StructuralRoleKind1134::Scan{first_witness:None,..})||source_issued&&(matches!(spec.roles[i].kind,StructuralRoleKind1134::SemanticKey{..}|StructuralRoleKind1134::Mux{..})||matches!(&spec.roles[i].kind,StructuralRoleKind1134::RankSlice{cut,..}|StructuralRoleKind1134::RankClass{cut}|StructuralRoleKind1134::RankBin{cut,..}|StructuralRoleKind1134::RankGuard{cut,..} if cut.fiber_rank1209())));
            if incremental{if let Some(prior)=previous.and_then(|p|p.tree.as_ref()).and_then(|tree|tree.roles.get(i)){indexes.push(Arc::new(prior.patch1189(role)));continue;}}
            indexes.push(Arc::new(TreeRole1131::new(role,widths[i],&key_columns[i],&output[i],hidden[i])));
        }
        let mass=previous.filter(|_|source_issued).and_then(|p|{
            let old=p.tree.as_ref()?;
            old.roles.iter().zip(&indexes).all(|(a,b)|Arc::ptr_eq(a,b)||a.all==b.all).then(||{
                topology.graph=old.topology.graph.clone();p.mass
            })
        });
        if mass.is_none(){topology.graph.prepare1141(&indexes.iter().map(|r|&r.all).collect::<Vec<_>>());}
        Ok((Self{topology,roles:indexes,fixed,raw_last_varying1144},mass))
    }
    fn mass(&self)->Result<u64,kernel_query::RelQueryError>{
        let tables=self.roles.iter().map(|r|&r.all).collect::<Vec<_>>();u64::try_from(self.topology.count(&tables)).map_err(|_|invalid_key_product1127())
    }
    fn class_count(&self,payloads:&[&TreeKey1131])->u64{
        let Some(tables)=self.roles.iter().zip(payloads).map(|(r,p)|r.groups.get(*p).map(|g|g.full.as_ref())).collect::<Option<Vec<_>>>()else{return 0;};
        self.topology.count(&tables) as u64
    }
    fn select_class(&self,payloads:&[&TreeKey1131],rank:u64)->Option<Vec<usize>>{
        self.select_class_at1210(payloads,rank,None)
    }
    // The optional mass is issued only by an exact count of these same
    // immutable endpoint groups, never by a caller-provided rank estimate.
    fn select_class_at1210(&self,payloads:&[&TreeKey1131],mut rank:u64,known:Option<u64>)->Option<Vec<usize>>{
        let groups=self.roles.iter().zip(payloads).map(|(r,p)|r.groups.get(*p)).collect::<Option<Vec<_>>>()?;
        let full=groups.iter().map(|g|g.full.as_ref()).collect::<Vec<_>>();
        let mut within=known.map(u128::from).unwrap_or_else(||self.topology.count(&full));if u128::from(rank)>=within{return None;}
        let mut bound=Vec::with_capacity(groups.len());let mut selection=EqualityAssignments1140::new(&self.topology.graph);
        let mut selected=Vec::<TreeTable1131>::with_capacity(groups.len());selection.propagate(&full,None)?;
        for (i,(role,group)) in self.roles.iter().zip(&groups).enumerate(){
            let p=if let Some(p)=self.fixed[i].or_else(||selection.unique_group(i,role,group)){p}else{
                let tables=full.iter().enumerate().map(|(j,&t)|selected.get(j).unwrap_or(t)).collect::<Vec<_>>();
                let weights=TreeRank1131::histogram_weights1183(&self.topology,&tables,i,&group.full,within);
                let before=|limit:usize|group.positions.values().zip(&weights).fold(0u128,|mass,(positions,&weight)|tree_add1131(mass,tree_mul1131(weight,role.positions(positions).before(limit) as u128)));
                let mut lo=1;let mut hi=role.len();while lo<hi{let mid=lo+(hi-lo)/2;if before(mid)>u128::from(rank){hi=mid;}else{lo=mid+1;}}
                let p=lo-1;let prefix=u64::try_from(before(p)).ok()?;rank=rank.checked_sub(prefix)?;
                within=before(p+1).checked_sub(u128::from(prefix))?;
                if u128::from(rank)>=within{return None;}p
            };
            let row=role.source.rows.get(p)?;let label=role.source.rows.key(p)?;let (_,key)=role.classes.get(&row.class)?;
            group.positions.get(key)?.rank(label)?;
            selection.fix(i,key)?;selection.propagate(&full,None)?;let mut table=TreeTable1131::scratch();table.push((Arc::clone(key),1));selected.push(table);bound.push(p);
        }
        (rank==0).then_some(bound)
    }
    fn class_prefix1180(&self,payloads:&[TreeKey1131],bound:&[usize])->Option<u64>{
        let groups=self.roles.iter().zip(payloads).map(|(r,p)|r.groups.get(p)).collect::<Option<Vec<_>>>()?;
        let sections=groups.iter().zip(bound).zip(&self.roles).map(|((g,&p),r)|g.bounds(&r.source.rows,p)).collect::<Vec<_>>();
        let mut tables=groups.iter().map(|g|g.full.as_ref()).collect::<Vec<_>>();let mut total=0;
        for (i,(before,fixed)) in sections.iter().enumerate(){if !before.is_empty(){tables[i]=before;total=tree_add1131(total,self.topology.count(&tables));}if fixed.is_empty(){break;}tables[i]=fixed;}
        u64::try_from(total).ok()
    }
    // A selected occurrence is already past its class's FIFO debt. Within
    // the same raw run the remaining valid coordinates therefore survive.
    // Count its fixed-prefix interval without evaluating unrelated classes.
    fn selected_run_tail1187(&self,positions:&[usize],axis:usize,end:usize)->Option<u64>{
        let groups=self.roles.iter().zip(positions).map(|(role,&p)|role.groups.get(role.payload_at(p)?)).collect::<Option<Vec<_>>>()?;
        let sections=groups.iter().zip(positions).zip(&self.roles).map(|((g,&p),r)|g.bounds(&r.source.rows,p)).collect::<Vec<_>>();
        let mut tables=groups.iter().map(|g|g.full.as_ref()).collect::<Vec<_>>();
        for (i,(_,fixed)) in sections.iter().enumerate().take(axis+1){if fixed.is_empty(){return None;}tables[i]=fixed;}
        let suffix=self.topology.count(&tables);
        let mut before=0;
        for (i,(prefix,fixed)) in sections.iter().enumerate().skip(axis+1){
            if !prefix.is_empty(){tables[i]=prefix;before=tree_add1131(before,self.topology.count(&tables));}
            if fixed.is_empty(){return None;}tables[i]=fixed;
        }
        let repeats=end.checked_sub(*positions.get(axis)?)?;
        let total=tree_mul1131(suffix,repeats as u128).checked_sub(before)?;
        u64::try_from(total).ok()
    }
    fn visit_classes1185<'a>(&'a self,visitor:&mut impl FnMut(&[&'a TreeKey1131],u64)->Result<(),kernel_query::RelQueryError>)->Result<(),kernel_query::RelQueryError>{
        let graph=&self.topology.graph;
        let variables=graph.fixed1141.len();
        let mut factors=Vec::with_capacity(self.roles.len());let mut keys=Vec::with_capacity(self.roles.len());let mut domains=Vec::with_capacity(self.roles.len());let mut limit=1usize;
        for (axis,role) in self.roles.iter().enumerate(){
            if role.groups.is_empty(){return Ok(());}
            let labelled=role.groups.len()>1;
            let mut factor=SparseFactor1132{scope:graph.scopes[axis].iter().copied().filter(|&v|graph.fixed1141[v].is_none()).collect(),rows:BTreeMap::new()};
            if labelled{factor.scope.push(variables+axis);}
            let mut axis_keys=Vec::with_capacity(role.groups.len());
            for (id,(payload,group)) in role.groups.iter().enumerate(){axis_keys.push(payload);
                for (mut key,mass) in CensusFactor1181::compile_sparse1183(graph,axis,&group.full).rows{if labelled{key.push(id as i64);}factor.add(&key,mass);}
            }
            limit=limit.saturating_add(factor.rows.len());factors.push(factor);domains.push((0..axis_keys.len()).collect::<Vec<_>>());keys.push(axis_keys);
        }
        let state=CensusCofactor1182::from_sparse1184(factors,graph,limit);
        fn visit<'a>(graph:&EqualityGraph1132,state:&CensusCofactor1182,keys:&[Vec<&'a TreeKey1131>],domains:&[Vec<usize>],chosen:&mut [Option<usize>],visitor:&mut impl FnMut(&[&'a TreeKey1131],u64)->Result<(),kernel_query::RelQueryError>)->Result<(),kernel_query::RelQueryError>{
            if state.scalar==0{return Ok(());}
            if let Some(axis)=(0..chosen.len()).filter(|&i|chosen[i].is_none()).min_by_key(|&i|(state.candidate_cost1183(i).min(domains[i].len()),domains[i].len(),i)){
                for id in state.candidates(axis,&domains[axis]){chosen[axis]=Some(id);visit(graph,&state.restrict(axis,id),keys,domains,chosen,visitor)?;chosen[axis]=None;}
                return Ok(());
            }
            let mass=u64::try_from(state.count(graph)).map_err(|_|invalid_key_product1127())?;
            if mass!=0{let payloads=keys.iter().zip(chosen).map(|(axis,id)|axis[id.expect("assigned class")]).collect::<Vec<_>>();visitor(&payloads,mass)?;}
            Ok(())
        }
        let mut chosen=domains.iter().map(|d|(d.len()==1).then_some(0)).collect::<Vec<_>>();
        visit(graph,&state,&keys,&domains,&mut chosen,visitor)
    }
}

#[derive(Debug,Clone,PartialEq,Eq,PartialOrd,Ord)]
struct TreeSignature1131 { full:Arc<TreeTable1131>, old:Option<Arc<TreeTable1131>>, prefix:TreeTable1131, fixed:TreeTable1131 }
impl TreeSignature1131 {
    fn new(group:&TreeGroup1131,opposite:Option<&TreeGroup1131>,bound:Option<(&PayloadRows1189,usize)>)->Self{
        let (prefix,fixed)=bound.map_or_else(||(TreeTable1131::scratch(),TreeTable1131::scratch()),|(rows,b)|group.bounds(rows,b));
        Self{full:Arc::clone(&group.full),old:opposite.map(|g|Arc::clone(&g.full)),prefix,fixed}
    }
}
// A cohort shares source and opposite local key multiplicities. Only the
// member position lists differ. Rank descent consumes whole class debt before
// distributing the remaining suffix over the next physical axis.
#[derive(Debug,Clone,PartialEq,Eq)]
struct TreeFiberCohort1180 {
    signature:TreeSignature1131,
    payloads:Vec<TreeKey1131,cfmd_allocator::NativeAllocation>,
}
#[derive(Debug,Clone,PartialEq,Eq)]
struct TreeFiberAxis1180 { cohorts:Vec<TreeFiberCohort1180,cfmd_allocator::NativeAllocation> }
impl TreeFiberAxis1180 {
    fn new(source:&TreeRole1131,opposite:&TreeRole1131)->Self{
        let _phase=cfmd_allocator::AllocationPhase::start("tree1180_fiber_cohorts");
        let mut entries=Vec::with_capacity_in(source.groups.len(),cfmd_allocator::NativeAllocation);
        entries.extend(source.groups.iter().map(|(p,g)|(TreeSignature1131::new(g,opposite.groups.get(p),None),Arc::clone(p))));
        entries.sort_unstable_by(|a,b|a.0.cmp(&b.0).then_with(||a.1.cmp(&b.1)));
        let mut cohorts=Vec::new_in(cfmd_allocator::NativeAllocation);
        for group in entries.chunk_by(|a,b|a.0==b.0){
            let mut payloads=Vec::with_capacity_in(group.len(),cfmd_allocator::NativeAllocation);
            payloads.extend(group.iter().map(|(_,p)|Arc::clone(p)));
            cohorts.push(TreeFiberCohort1180{signature:group[0].0.clone(),payloads});
        }
        Self{cohorts}
    }
}
#[derive(Debug,Clone,PartialEq,Eq)]
struct TreeSingleFiber1180 { payloads:Vec<TreeKey1131,cfmd_allocator::NativeAllocation>, first:u64, mass:u64 }
// One scratch debt ledger per local posting. A whole cancelled prefix adds
// one start/end event, regardless of its physical length or logical mass.
struct TreeDebtPosting1181 {
    len:usize,
    start:u128,
    events:BTreeMap<usize,(u128,u128)>,
}
impl TreeDebtPosting1181 {
    fn new(len:usize)->Self{Self{len,start:0,events:BTreeMap::new()}}
    fn charge(&mut self,n:usize,weight:u128,partial:u128)->Result<(),kernel_query::RelQueryError>{
        if n>self.len||(n==self.len&&partial!=0){return Err(invalid_key_product1127());}
        if n!=0{self.start=self.start.checked_add(weight).ok_or_else(invalid_key_product1127)?;
            if n<self.len&&weight!=0{let event=self.events.entry(n).or_default();event.0=event.0.checked_add(weight).ok_or_else(invalid_key_product1127)?;}}
        if partial!=0{let event=self.events.entry(n).or_default();event.1=event.1.checked_add(partial).ok_or_else(invalid_key_product1127)?;}
        Ok(())
    }
    fn survivors1190(self,base:u128)->Option<Vec<TreeWeightSpan1190,cfmd_allocator::NativeAllocation>>{
        let mut spans=Vec::new_in(cfmd_allocator::NativeAllocation);let mut start=0;let mut debt=self.start;let mut mass=0u128;
        let mut append=|start:usize,end:usize,weight:u128|->Option<()>{
            if start<end&&weight!=0{let next=mass.checked_add(weight.checked_mul((end-start) as u128)?)?;
                spans.push(TreeWeightSpan1190{start,end,weight,prefix:mass});mass=next;}
            Some(())
        };
        for (at,(end,partial)) in self.events{
            if start<at{append(start,at,base.checked_sub(debt)?)?;}
            debt=debt.checked_sub(end)?;
            append(at,at+1,base.checked_sub(debt.checked_add(partial)?)?)?;start=at+1;
        }
        if start<self.len{append(start,self.len,base.checked_sub(debt)?)?;}
        Some(spans)
    }
}
struct TreeWeightSpan1190 {start:usize,end:usize,weight:u128,prefix:u128}
impl TreeWeightSpan1190 {fn mass_end(&self)->u128{self.prefix+self.weight*(self.end-self.start) as u128}}
struct TreeWeightedPosting1190<'a>{positions:&'a PayloadPostings1189,spans:Vec<TreeWeightSpan1190,cfmd_allocator::NativeAllocation>}
impl TreeWeightedPosting1190<'_>{
    fn prefix(&self,n:usize)->u128{
        let i=self.spans.partition_point(|s|s.end<=n);
        self.spans.get(i).map_or_else(||self.mass(),|s|s.prefix+s.weight*n.saturating_sub(s.start) as u128)
    }
    fn mass(&self)->u128{self.spans.last().map_or(0,TreeWeightSpan1190::mass_end)}
    fn select(&self,rank:u128)->Option<(&PayloadOrder1189,u128)>{
        let span=self.spans.get(self.spans.partition_point(|s|s.mass_end()<=rank))?;
        let rank=rank.checked_sub(span.prefix)?;let pos=span.start+usize::try_from(rank/span.weight).ok()?;
        Some((self.positions.at(pos)?,rank%span.weight))
    }
}
// A rank query consumes weighted spans of the persistent postings, not a
// freshly materialized array indexed by every physical occurrence.
struct TreeAxisRank1190<'a>{rows:&'a PayloadRows1189,postings:Vec<TreeWeightedPosting1190<'a>,cfmd_allocator::NativeAllocation>,mass:u128}
impl<'a> TreeAxisRank1190<'a>{
    fn empty(role:&'a TreeRole1131)->Self{Self{rows:&role.source.rows,postings:Vec::new_in(cfmd_allocator::NativeAllocation),mass:0}}
    fn build(role:&'a TreeRole1131,weights:&[u128],mut debts:BTreeMap<usize,TreeDebtPosting1181>)->Option<Self>{
        let mut result=Self::empty(role);
        for group in role.groups.values(){for (key,positions) in &group.positions{
            let i=role.all.key_rank(key)?;
            let spans=debts.remove(&Self::identity(positions)).unwrap_or_else(||TreeDebtPosting1181::new(positions.len())).survivors1190(weights[i])?;
            if !spans.is_empty(){let posting=TreeWeightedPosting1190{positions,spans};result.mass=result.mass.checked_add(posting.mass())?;result.postings.push(posting);}
        }}
        if !debts.is_empty(){return None;}Some(result)
    }
    fn identity(positions:&PayloadPostings1189)->usize{std::ptr::from_ref(positions) as usize}
    fn prefix(&self,bound:usize)->Option<u128>{
        let Some(key)=self.rows.key(bound)else{return Some(self.mass);};
        self.postings.iter().try_fold(0u128,|m,p|m.checked_add(p.prefix(p.positions.before(key))))
    }
    fn select(&self,rank:u64)->Option<(usize,u64)>{
        let rank=u128::from(rank);if rank>=self.mass{return None;}
        if self.postings.len()==1{let (label,within)=self.postings[0].select(rank)?;return Some((self.rows.rank(label),u64::try_from(within).ok()?));}
        let mut lo=0;let mut hi=self.rows.len();while hi-lo>1{let mid=lo+(hi-lo)/2;if self.prefix(mid)?<=rank{lo=mid;}else{hi=mid;}}
        Some((lo,u64::try_from(rank.checked_sub(self.prefix(lo)?)?).ok()?))
    }
    #[cfg(test)]
    fn expand(&self)->Option<Vec<u64,cfmd_allocator::NativeAllocation>>{
        let mut out=Vec::new_in(cfmd_allocator::NativeAllocation);out.resize(self.rows.len(),0);
        for p in &self.postings{for span in &p.spans{for label in p.positions.iter_from1190(span.start).take(span.end-span.start){out[self.rows.rank(label)]=u64::try_from(span.weight).ok()?;}}}
        Some(out)
    }
}
struct TreeDebtAxis1181 {
    shared:Vec<usize,cfmd_allocator::NativeAllocation>,
    unchanged:TreeTable1131,
    changed:bool,
    source:Vec<Option<CensusFactor1181>>,
    opposite:Vec<Option<CensusFactor1181>>,
}
impl TreeDebtAxis1181 {
    fn new(axis:&TreeFiberAxis1180)->Self{
        let mut shared=Vec::new_in(cfmd_allocator::NativeAllocation);let mut unchanged=BTreeMap::<TreeKey1131,u64>::new();let mut changed=false;
        for (i,c) in axis.cohorts.iter().enumerate(){if let Some(old)=&c.signature.old{
            shared.push(i);if old==&c.signature.full{for (k,n) in c.signature.full.iter(){
                // The sum is bounded by the physical role's position count.
                *unchanged.entry(Arc::clone(k)).or_default()+=*n*c.payloads.len() as u64;
            }}else{changed=true;}
        }}
        let mut table=TreeTable1131::scratch();table.extend(unchanged);
        Self{shared,unchanged:table,changed,source:Vec::new(),opposite:Vec::new()}
    }
    fn compile1183(&mut self,axis:&TreeFiberAxis1180,role:usize,source:&TreeTopology1131,opposite:&TreeTopology1131){
        let compile=|topology:&TreeTopology1131,old:bool|if topology.tree{Vec::new()}else{axis.cohorts.iter().map(|c|c.signature.old.as_ref().map(|o|CensusFactor1181::compile(&topology.graph,role,if old{o}else{&c.signature.full}))).collect()};
        self.source=compile(source,false);self.opposite=compile(opposite,true);
    }
}
struct TreeCensusCandidate1181 { ids:Vec<usize>, weights:Vec<u128,cfmd_allocator::NativeAllocation>, old:u128 }
#[derive(Default)]
struct TreeCensusWork1181 { groups:usize, shared:usize, unchanged:usize, source_counts:usize, opposite_counts:usize, boundary_keys:usize, events:usize, eliminated:usize, cofactor_states:usize, cofactor_choices:usize, cofactor_classes:u128 }

#[derive(Clone,PartialEq,Eq,PartialOrd,Ord)]
struct TreeHistogramCofactor1183{within:CensusCofactor1182,old:CensusCofactor1182,before:Vec<CensusCofactor1182>}
impl TreeHistogramCofactor1183{
    fn live(&self)->bool{self.within.scalar!=0&&self.old.scalar!=0}
    fn candidates(&self,axis:usize,shared:&[usize])->Vec<usize,cfmd_allocator::NativeAllocation>{
        if self.within.candidate_cost1183(axis)<=self.old.candidate_cost1183(axis){self.within.candidates(axis,shared)}else{self.old.candidates(axis,shared)}
    }
    fn restrict(&self,axis:usize,id:usize)->Self{Self{within:self.within.restrict(axis,id),old:self.old.restrict(axis,id),before:self.before.iter().map(|state|state.restrict(axis,id)).collect()}}
}
#[derive(Debug,Clone,PartialEq,Eq)]
struct TreeRank1131 { opposite:Arc<PayloadInput1130>, axes:Vec<TreeFiberAxis1180>, disjoint1141:bool, single_fibers:BTreeMap<usize,TreeSingleFiber1180> }
impl TreeRank1131 {
    fn new(source:&PayloadInput1130,opposite:Arc<PayloadInput1130>)->Result<Self,kernel_query::RelQueryError>{
        if source.projection!=opposite.projection{return Err(invalid_key_product1127());}
        let s=source.tree.as_ref().ok_or_else(invalid_key_product1127)?;let o=opposite.tree.as_ref().ok_or_else(invalid_key_product1127)?;
        let axes=s.roles[1..].iter().zip(&o.roles[1..]).map(|(s,o)|TreeFiberAxis1180::new(s,o)).collect::<Vec<_>>();
        let disjoint1141=opposite.mass==0||axes.iter().any(|axis|axis.cohorts.iter().all(|c|c.signature.old.is_none()));
        Ok(Self{opposite,axes,disjoint1141,single_fibers:BTreeMap::new()})
    }
    fn left_signature(&self,source:&TreeEndpoint1131,left:usize)->TreeSignature1131{
        let role=&source.roles[0];let payload=role.payload_at(left).expect("sealed payload rank");let old=&self.opposite.tree.as_ref().expect("tree opposite").roles[0];
        TreeSignature1131::new(&role.groups[payload],old.groups.get(payload),Some((&role.source.rows,left)))
    }
    // With a fixed physical prefix, every class fiber occupies a contiguous
    // interval in its own lexicographic stream. Cancel its old mass exactly
    // once, then retain the suffix of this interval.
    fn fiber_interval(topology:&TreeTopology1131,opposite:&TreeTopology1131,sigs:&[&TreeSignature1131],fixed:usize)->Option<(u128,u128,u128)>{
        if sigs.iter().all(|s|s.old.as_ref().is_some_and(|o|o.as_ref()==s.full.as_ref())){return None;}
        let mut tables=sigs.iter().map(|s|s.full.as_ref()).collect::<Vec<_>>();
        for (slot,sig) in tables.iter_mut().zip(sigs).take(fixed){*slot=&sig.fixed;}
        let within=topology.count(&tables);if within==0{return None;}
        let old=if sigs.iter().any(|s|s.old.is_none()){0}else{
            let old_tables=sigs.iter().map(|s|s.old.as_deref().expect("present opposite class")).collect::<Vec<_>>();opposite.count(&old_tables)
        };
        let mut tables=sigs.iter().map(|s|s.full.as_ref()).collect::<Vec<_>>();let mut before=0u128;
        for i in 0..fixed{if !sigs[i].prefix.is_empty(){tables[i]=&sigs[i].prefix;before=tree_add1131(before,topology.count(&tables));}tables[i]=&sigs[i].fixed;}
        let debt=old.saturating_sub(before);(within>debt).then_some((within,before,debt))
    }
    // Enumerate only shared, changed signatures. The unchanged product has
    // already been contracted as a single factorized support rectangle.
    fn visit_debt1181<'a>(axes:&'a[TreeFiberAxis1180],debt:&[TreeDebtAxis1181],sigs:&mut Vec<&'a TreeSignature1131>,ids:&mut Vec<usize>,multiplicity:u128,changed:bool,visit:&mut impl FnMut(&[&TreeSignature1131],&[usize],u128)->Result<(),kernel_query::RelQueryError>)->Result<(),kernel_query::RelQueryError>{
        if !changed&&!debt.iter().any(|a|a.changed){return Ok(());}
        let Some((axis,rest))=axes.split_first()else{return visit(sigs,ids,multiplicity);};
        for &i in &debt[0].shared{let c=&axis.cohorts[i];let changed=changed||c.signature.old.as_ref()!=Some(&c.signature.full);
            sigs.push(&c.signature);ids.push(i);
            Self::visit_debt1181(rest,&debt[1..],sigs,ids,tree_mul1131(multiplicity,c.payloads.len() as u128),changed,visit)?;
            ids.pop();sigs.pop();
        }
        Ok(())
    }
    fn visit_cofactors1183(axes:&[TreeFiberAxis1180],debt:&[TreeDebtAxis1181],axis:usize,source:CensusCofactor1182,old:CensusCofactor1182,ids:&mut Vec<usize>,multiplicity:u128,changed:bool,states:&mut usize,choices:&mut usize,visit:&mut impl FnMut(&[usize],u128,&CensusCofactor1182,&CensusCofactor1182)->Result<(),kernel_query::RelQueryError>)->Result<(),kernel_query::RelQueryError>{
        *states+=1;
        if source.scalar==0||(!changed&&!debt[axis..].iter().any(|a|a.changed)){return Ok(());}
        if axis==axes.len(){
            return visit(ids,multiplicity,&source,&old);
        }
        if let [id]=debt[axis].shared.as_slice(){
            // A single shared choice has no selector in the prepared graph.
            let cohort=&axes[axis].cohorts[*id];let changed=changed||cohort.signature.old.as_ref()!=Some(&cohort.signature.full);
            ids.push(*id);let result=Self::visit_cofactors1183(axes,debt,axis+1,source,old,ids,tree_mul1131(multiplicity,cohort.payloads.len() as u128),changed,states,choices,visit);ids.pop();return result;
        }
        let mut groups=BTreeMap::<(CensusCofactor1182,CensusCofactor1182,bool),(usize,u128)>::new();
        for id in source.candidates(axis,&debt[axis].shared){
            *choices+=1;
            let cohort=&axes[axis].cohorts[id];let s=source.restrict(axis,id);if s.scalar==0{continue;}
            let o=old.restrict(axis,id);let changed=changed||cohort.signature.old.as_ref()!=Some(&cohort.signature.full);
            let entry=groups.entry((s,o,changed)).or_insert((id,0));entry.1=tree_add1131(entry.1,cohort.payloads.len() as u128);
        }
        for ((s,o,changed),(id,n)) in groups{ids.push(id);Self::visit_cofactors1183(axes,debt,axis+1,s,o,ids,tree_mul1131(multiplicity,n),changed,states,choices,visit)?;ids.pop();}
        Ok(())
    }
    fn census_weights1181(topology:&TreeTopology1131,tables:&mut[&TreeTable1131],full:&TreeTable1131,within:u128,work:&mut TreeCensusWork1181)->Vec<u128,cfmd_allocator::NativeAllocation>{
        work.boundary_keys+=full.len();
        if within==0{let mut result=Vec::new_in(cfmd_allocator::NativeAllocation);result.resize(full.len(),0);return result;}
        if full.len()>1{work.source_counts+=1;}
        Self::histogram_weights1183(topology,tables,0,full,within)
    }
    fn prefix_mass1181(rows:&PayloadRows1189,group:&TreeGroup1131,weights:&[u128],bound:usize)->u128{
        let label=rows.key(bound);group.positions.values().zip(weights).fold(0,|mass,(positions,&weight)|tree_add1131(mass,tree_mul1131(weight,label.map_or(positions.len(),|l|positions.before(l)) as u128)))
    }
    fn charge_debt1181(rows:&PayloadRows1189,group:&TreeGroup1131,weights:&[u128],within:u128,old:u128,multiplicity:u128,positions_end:usize,postings:&mut[TreeDebtPosting1181],work:&mut TreeCensusWork1181)->Result<(),kernel_query::RelQueryError>{
        if old==0||within==0{return Ok(());}
        if old>=within{
            for ((positions,&weight),posting) in group.positions.values().zip(weights).zip(postings){if weight!=0{posting.charge(positions.len(),tree_mul1131(weight,multiplicity),0)?;work.events+=1;}}
            return Ok(());
        }
        if group.positions.len()==1{
            let weight=weights[0];if weight==0{return Err(invalid_key_product1127());}
            let n=usize::try_from(old/weight).map_err(|_|invalid_key_product1127())?;
            postings[0].charge(n,tree_mul1131(weight,multiplicity),tree_mul1131(old%weight,multiplicity))?;work.events+=1;return Ok(());
        }
        // Largest physical boundary whose prefix fits the class debt. The
        // remaining partial debt belongs to exactly one physical position.
        let mut lo=0;let mut hi=positions_end;
        while hi-lo>1{let mid=lo+(hi-lo)/2;if Self::prefix_mass1181(rows,group,weights,mid)<=old{lo=mid;}else{hi=mid;}}
        let remainder=old-Self::prefix_mass1181(rows,group,weights,lo);let mut partial_found=remainder==0;
        for ((positions,&weight),posting) in group.positions.values().zip(weights).zip(postings){
            if weight==0{continue;}
            let label=rows.key(lo);let n=label.map_or(positions.len(),|l|positions.before(l));let partial=if label.is_some()&&positions.at(n)==label{if remainder>=weight{return Err(invalid_key_product1127());}partial_found=true;remainder}else{0};
            posting.charge(n,tree_mul1131(weight,multiplicity),tree_mul1131(partial,multiplicity))?;work.events+=1;
        }
        if !partial_found{return Err(invalid_key_product1127());}Ok(())
    }
    fn census1181(&mut self,source:&TreeEndpoint1131,source_mass:u64)->Result<Vec<PayloadRun1130,cfmd_allocator::NativeAllocation>,kernel_query::RelQueryError>{
        let _phase=cfmd_allocator::AllocationPhase::start("tree1181_signed_census");
        let old=self.opposite.tree.as_ref().ok_or_else(invalid_key_product1127)?;let role=&source.roles[0];let mut work=TreeCensusWork1181::default();
        let mut debt=self.axes.iter().map(TreeDebtAxis1181::new).collect::<Vec<_>>();
        let suffix_changed=debt.iter().any(|d|d.changed);
        let shared_support=debt.iter().all(|d|!d.shared.is_empty());
        let prepare=!self.disjoint1141&&shared_support&&debt.iter().any(|d|d.shared.len()>1)
            &&(suffix_changed||role.groups.iter().any(|(payload,g)|old.roles[0].groups.get(payload).is_some_and(|o|o.full!=g.full)));
        if prepare{for (i,(d,axis)) in debt.iter_mut().zip(&self.axes).enumerate(){d.compile1183(axis,i+1,&source.topology,&old.topology);}}
        let shared=debt.iter().map(|a|a.shared.as_slice()).collect::<Vec<_>>();let source_axes=debt.iter().map(|a|a.source.as_slice()).collect::<Vec<_>>();let old_axes=debt.iter().map(|a|a.opposite.as_slice()).collect::<Vec<_>>();
        let mut tables=source.roles.iter().map(|r|&r.all).collect::<Vec<_>>();
        let baseline=Self::census_weights1181(&source.topology,&mut tables,&role.all,u128::from(source_mass),&mut work);
        let mut runs=Vec::new_in(cfmd_allocator::NativeAllocation);
        for (payload,group) in &role.groups{
            work.groups+=1;
            let sig=TreeSignature1131::new(group,old.roles[0].groups.get(payload),None);
            let mut postings=Vec::with_capacity_in(group.positions.len(),cfmd_allocator::NativeAllocation);postings.extend(group.positions.values().map(|positions|TreeDebtPosting1181::new(positions.len())));
            let positions_end=role.len();let mut candidate=None;
            if !self.disjoint1141&&sig.old.is_some(){
                let unchanged=sig.old.as_ref()==Some(&sig.full);
                if unchanged&&debt.iter().all(|d|!d.unchanged.is_empty()){
                    let mut tables=vec![sig.full.as_ref()];tables.extend(debt.iter().map(|d|&d.unchanged));
                    work.unchanged+=1;work.source_counts+=1;let within=source.topology.count(&tables);
                    if within!=0{let weights=Self::census_weights1181(&source.topology,&mut tables,&sig.full,within,&mut work);
                        Self::charge_debt1181(&role.source.rows,group,&weights,within,within,1,positions_end,&mut postings,&mut work)?;}
                }
                if shared_support&&(!unchanged||suffix_changed){
                let source_plan=(prepare&&!source.topology.tree).then(||if sig.full.len()==1{CensusBoundary1182::new(&source.topology.graph,&CensusFactor1181::compile(&source.topology.graph,0,&sig.full),&source_axes,&shared)}else{CensusBoundary1182::vector1183(&source.topology.graph,&sig.full,&source_axes,&shared)});
                let old_plan=(prepare&&!old.topology.tree).then(||CensusBoundary1182::new(&old.topology.graph,&CensusFactor1181::compile(&old.topology.graph,0,sig.old.as_deref().expect("shared left")),&old_axes,&shared));
                if std::env::var_os("CFMD_TREE_CENSUS").is_some_and(|v|v=="1"){
                    for (name,plan) in [("source",&source_plan),("opposite",&old_plan)]{if let Some(p)=plan{eprintln!("CONT1182_BOUNDARY {name} projected={} factors={:?}",p.projected,p.factors.iter().map(|f|(f.scope.iter().map(|&v|if v>=p.variables{format!("c{}",v-p.variables)}else{format!("v{v}")}).collect::<Vec<_>>(),f.rows.len())).collect::<Vec<_>>());}}
                }
                work.eliminated+=source_plan.as_ref().map_or(0,|p|p.eliminated)+old_plan.as_ref().map_or(0,|p|p.eliminated);
                // Keep the entire vector of local left weights in the residual
                // product. Equal totals alone do not certify equal FIFO debt.
                if let (Some(source_plan),Some(old_plan))=(&source_plan,&old_plan){
                    let sp=CensusCofactor1182::new(source_plan,&source.topology.graph);
                    let op=CensusCofactor1182::new(old_plan,&old.topology.graph);
                    let mut states=0;let mut choices=0;
                    Self::visit_cofactors1183(&self.axes,&debt,0,sp,op,&mut Vec::new(),1,!unchanged,&mut states,&mut choices,&mut |ids,multiplicity,s,o|{
                        work.shared+=1;work.cofactor_classes=tree_add1131(work.cofactor_classes,multiplicity);
                        let old_mass=o.count(&old.topology.graph);
                        if old_mass==0&&(candidate.is_some()||multiplicity!=1){return Ok(());}
                        let mut weights=Vec::with_capacity_in(sig.full.len(),cfmd_allocator::NativeAllocation);
                        let within=if sig.full.len()==1{let within=s.count(&source.topology.graph);weights.push(within/u128::from(sig.full.first_mass()));within}else{
                            weights=s.weights1211(&source.topology.graph,self.axes.len(),sig.full.len());
                            sig.full.iter().zip(&weights).fold(0,|mass,((_,n),&w)|tree_add1131(mass,tree_mul1131(u128::from(*n),w)))
                        };
                        if within==0{return Ok(());}
                        Self::charge_debt1181(&role.source.rows,group,&weights,within,old_mass,multiplicity,positions_end,&mut postings,&mut work)?;
                        if candidate.is_none()&&multiplicity==1&&within>old_mass{candidate=Some(TreeCensusCandidate1181{ids:ids.to_vec(),weights,old:old_mass});}
                        Ok(())
                    })?;
                    work.cofactor_states+=states;work.cofactor_choices+=choices;
                }else{
                Self::visit_debt1181(&self.axes,&debt,&mut vec![&sig],&mut Vec::new(),1,!unchanged,&mut |sigs,ids,multiplicity|{
                    work.shared+=1;work.opposite_counts+=1;
                    let old_tables=sigs.iter().map(|s|s.old.as_deref().expect("shared debt")).collect::<Vec<_>>();let old_mass=old.topology.count(&old_tables);
                    if old_mass==0&&candidate.is_some(){return Ok(());}
                    let mut tables=sigs.iter().map(|s|s.full.as_ref()).collect::<Vec<_>>();work.source_counts+=1;
                    let within=source.topology.count(&tables);
                    if within==0{return Ok(());}
                    if old_mass==0&&multiplicity!=1{return Ok(());}
                    let weights=Self::census_weights1181(&source.topology,&mut tables,&sig.full,within,&mut work);
                    Self::charge_debt1181(&role.source.rows,group,&weights,within,old_mass,multiplicity,positions_end,&mut postings,&mut work)?;
                    if candidate.is_none()&&multiplicity==1&&within>old_mass{candidate=Some(TreeCensusCandidate1181{ids:ids.to_vec(),weights,old:old_mass});}
                    Ok(())
                })?;
                }
                }
            }
            // A singleton support is certified by comparing its exact local
            // surviving mass with the complete census, never by a heuristic.
            if candidate.is_none()&&self.axes.iter().all(|a|a.cohorts.len()==1&&a.cohorts[0].payloads.len()==1){
                let mut tables=vec![sig.full.as_ref()];tables.extend(self.axes.iter().map(|a|a.cohorts[0].signature.full.as_ref()));
                work.source_counts+=1;let within=source.topology.count(&tables);
                let old_mass=if let Some(old_tables)=std::iter::once(sig.old.as_deref()).chain(self.axes.iter().map(|a|a.cohorts[0].signature.old.as_deref())).collect::<Option<Vec<_>>>(){work.opposite_counts+=1;old.topology.count(&old_tables)}else{0};
                if within>old_mass{let weights=Self::census_weights1181(&source.topology,&mut tables,&sig.full,within,&mut work);candidate=Some(TreeCensusCandidate1181{ids:vec![0;self.axes.len()],weights,old:old_mass});}
            }
            // Work in stable posting order through the whole group. Only the
            // final public signed-run boundary needs a numerical source rank.
            let mut group_runs=Vec::<(&PayloadOrder1189,u64,Option<TreeSingleFiber1180>),cfmd_allocator::NativeAllocation>::new_in(cfmd_allocator::NativeAllocation);
            for ((key,positions),posting) in group.positions.iter().zip(postings){
                let i=role.all.key_rank(key).ok_or_else(invalid_key_product1127)?;
                let spans=posting.survivors1190(baseline[i]).ok_or_else(invalid_key_product1127)?;
                for span in spans{let n=u64::try_from(span.weight).map_err(|_|invalid_key_product1127())?;
                    group_runs.extend(positions.iter_from1190(span.start).take(span.end-span.start).map(|label|(label,n,None)));}
            }
            group_runs.sort_unstable_by(|a,b|a.0.cmp(b.0));
            if group_runs.windows(2).any(|p|p[0].0>=p[1].0){return Err(invalid_key_product1127());}
            if let Some(c)=&candidate{if !group_runs.is_empty(){
                let mut ordered=Vec::new_in(cfmd_allocator::NativeAllocation);for (positions,&weight) in group.positions.values().zip(&c.weights){ordered.extend(positions.iter().map(|label|(label,weight)));}ordered.sort_unstable_by(|a,b|a.0.cmp(b.0));
                let mut live=group_runs.iter_mut().peekable();let mut before=0u128;
                for (label,weight) in ordered{if live.peek().is_some_and(|r|r.0==label){let run=live.next().expect("live run");let surviving=weight.saturating_sub(c.old.saturating_sub(before));
                    if surviving==u128::from(run.1){let mut payloads=Vec::with_capacity_in(source.roles.len(),cfmd_allocator::NativeAllocation);payloads.push(Arc::clone(payload));payloads.extend(c.ids.iter().enumerate().map(|(i,&id)|Arc::clone(&self.axes[i].cohorts[id].payloads[0])));
                        run.2=Some(TreeSingleFiber1180{payloads,first:u64::try_from(before.max(c.old)).map_err(|_|invalid_key_product1127())?,mass:run.1});}}
                    before=tree_add1131(before,weight);
                }
            }}
            let mut cursor=None;
            let singleton=group_runs.len()==1;
            for (label,mass,fiber) in group_runs{
                let left=if singleton{role.source.rows.rank(label)}else{(cursor.get_or_insert_with(||role.source.rows.0.rank_cursor1190()))(label).ok_or_else(invalid_key_product1127)?};
                if let Some(fiber)=fiber{self.single_fibers.insert(left,fiber);}
                runs.push(PayloadRun1130{left,old_count:0,rank:0,mass});
            }
        }
        runs.sort_unstable_by_key(|r|r.left);
        if std::env::var_os("CFMD_TREE_CENSUS").is_some_and(|v|v=="1"){
            eprintln!("CONT1181_CENSUS groups={} shared={} unchanged={} source_counts={} opposite_counts={} boundary_keys={} events={} static_eliminated={} cofactor_states={} cofactor_choices={} cofactor_classes={} runs={} singleton={}",work.groups,work.shared,work.unchanged,work.source_counts,work.opposite_counts,work.boundary_keys,work.events,work.eliminated,work.cofactor_states,work.cofactor_choices,work.cofactor_classes,runs.len(),self.single_fibers.len());}
        Ok(runs)
    }
    fn run_class_mass1137(&self,source:&TreeEndpoint1131,left:usize,positions:&[usize])->u64{
        let old=self.opposite.tree.as_ref().expect("tree opposite");let mut sigs=Vec::with_capacity(source.roles.len());sigs.push(self.left_signature(source,left));
        for (i,&p) in positions.iter().enumerate().skip(1){let role=&source.roles[i];let payload=role.payload_at(p).expect("sealed payload rank");sigs.push(TreeSignature1131::new(&role.groups[payload],old.roles[i].groups.get(payload),None));}
        Self::fiber_interval(&source.topology,&old.topology,&sigs.iter().collect::<Vec<_>>(),1).map_or(0,|(within,_,debt)|u64::try_from(within-debt).expect("certified class mass"))
    }
    fn histogram_factors1183(graph:&EqualityGraph1132,start:usize,axes:&[TreeFiberAxis1180],shared:&[Vec<usize>],opposite:bool,vector:bool)->Vec<SparseFactor1132>{
        let variables=graph.fixed1141.len();
        axes.iter().zip(shared).enumerate().map(|(i,(axis,ids))|{
            let role=start+i;let multiple=ids.len()>1;let weighted=vector&&i==0;
            let mut scope=graph.scopes[role].iter().copied().filter(|&v|graph.fixed1141[v].is_none()).collect::<Vec<_>>();
            if multiple{scope.push(variables+i);}if weighted{scope.push(variables+axes.len());}
            let mut lifted=SparseFactor1132{scope,rows:BTreeMap::new()};
            for &id in ids{let sig=&axis.cohorts[id].signature;let table=if opposite{sig.old.as_deref().expect("shared histogram cohort")}else{&sig.full};
                if weighted{let factor=CensusBoundary1182::role_vector1183(graph,role,table,multiple.then_some((variables+i,id as i64)),variables+axes.len());for (k,mass) in factor.rows{lifted.add(&k,mass);}}
                else{for (mut k,mass) in CensusFactor1181::compile_sparse1183(graph,role,table).rows{if multiple{k.push(id as i64);}lifted.add(&k,mass);}}
            }lifted
        }).collect()
    }
    fn histogram_plan1183(graph:&EqualityGraph1132,tables:&[&TreeTable1131],suffix:Vec<SparseFactor1132>)->CensusCofactor1182{
        let mut factors=tables.iter().enumerate().map(|(i,t)|CensusFactor1181::compile_sparse1183(graph,i,t)).collect::<Vec<_>>();factors.extend(suffix);
        let limit=factors.iter().fold(1usize,|n,f|n.saturating_add(f.rows.len()));
        CensusCofactor1182::from_sparse1184(factors,graph,limit)
    }
    fn histogram_visit1183(axes:&[TreeFiberAxis1180],shared:&[Vec<usize>],axis:usize,state:TreeHistogramCofactor1183,multiplicity:u128,work:&mut usize,visit:&mut impl FnMut(&TreeHistogramCofactor1183,u128)->Result<(),kernel_query::RelQueryError>)->Result<(),kernel_query::RelQueryError>{
        if !state.live(){return Ok(());}if axis==axes.len(){return visit(&state,multiplicity);}
        let mut groups=BTreeMap::<TreeHistogramCofactor1183,u128>::new();
        for id in state.candidates(axis,&shared[axis]){*work+=1;let next=state.restrict(axis,id);if !next.live(){continue;}let n=groups.entry(next).or_default();*n=tree_add1131(*n,axes[axis].cohorts[id].payloads.len() as u128);}
        for (next,n) in groups{Self::histogram_visit1183(axes,shared,axis+1,next,tree_mul1131(multiplicity,n),work,visit)?;}Ok(())
    }
    fn histogram_weights1183(topology:&TreeTopology1131,tables:&[&TreeTable1131],axis:usize,full:&TreeTable1131,within:u128)->Vec<u128,cfmd_allocator::NativeAllocation>{
        if full.len()==1{let mut result=Vec::new_in(cfmd_allocator::NativeAllocation);result.push(within/u128::from(full.first_mass()));return result;}
        if topology.tree{return topology.rooted_weights1184(tables,axis,full);}
        let mut graph=topology.graph.clone();
        let values={let mut assignment=EqualityAssignments1140::new(&graph);let selected=tables.iter().enumerate().map(|(i,&t)|if i==axis{full}else{t}).collect::<Vec<_>>();assignment.propagate(&selected,None).map(|_|assignment.values.to_vec())};
        let Some(values)=values else{let mut out=Vec::new_in(cfmd_allocator::NativeAllocation);out.resize(full.len(),0);return out;};
        graph.fixed1141=values;let graph=&graph;let variables=graph.fixed1141.len();
        let factors=tables.iter().enumerate().map(|(i,t)|if i==axis{CensusBoundary1182::role_vector1183(graph,i,full,None,variables)}else{CensusFactor1181::compile_sparse1183(graph,i,t)}).collect::<Vec<_>>();
        let limit=factors.iter().fold(1usize,|n,f|n.saturating_add(f.rows.len()));
        let state=CensusCofactor1182::from_sparse1184(factors,graph,limit);
        state.weights1211(graph,0,full.len())
    }
    fn axis_rank1190<'a>(&self,source:&'a TreeEndpoint1131,prefix:&[usize])->Option<TreeAxisRank1190<'a>>{
        let _phase=cfmd_allocator::AllocationPhase::start("tree1183_axis_rank");
        let axis=prefix.len();let old=self.opposite.tree.as_ref()?;let role=&source.roles[axis];let graph=&source.topology.graph;let old_graph=&old.topology.graph;
        let mut debts=BTreeMap::new();
        let fixed=prefix.iter().enumerate().map(|(i,&p)|{let r=&source.roles[i];let payload=r.payload_at(p)?;Some(TreeSignature1131::new(r.groups.get(payload)?,old.roles[i].groups.get(payload),Some((&r.source.rows,p))))}).collect::<Option<Vec<_>>>()?;
        if fixed.iter().any(|s|s.fixed.is_empty()){return Some(TreeAxisRank1190::empty(role));}
        let mut tables=source.roles.iter().map(|r|&r.all).collect::<Vec<_>>();for (slot,sig) in tables.iter_mut().zip(&fixed){*slot=&sig.fixed;}
        let within=source.topology.count(&tables);if within==0{return Some(TreeAxisRank1190::empty(role));}
        let base=Self::histogram_weights1183(&source.topology,&tables,axis,&role.all,within);
        if self.disjoint1141||fixed.iter().any(|s|s.old.is_none()){return TreeAxisRank1190::build(role,&base,debts);}
        let axes=&self.axes[axis-1..];let shared=axes.iter().map(|a|a.cohorts.iter().enumerate().filter(|(_,c)|c.signature.old.is_some()).map(|(id,_)|id).collect::<Vec<_>>()).collect::<Vec<_>>();
        if shared.iter().any(Vec::is_empty){return TreeAxisRank1190::build(role,&base,debts);}
        // A shared rectangle with identical local class masses cancels in
        // full. Contract its support once, independently of class identity.
        if fixed.iter().all(|s|s.old.as_ref()==Some(&s.full))&&axes.iter().zip(&shared).all(|(a,ids)|ids.iter().all(|&id|{let s=&a.cohorts[id].signature;s.old.as_ref()==Some(&s.full)})){
            let rectangle=axes.iter().zip(&shared).map(|(a,ids)|{
                let mut counts=BTreeMap::<TreeKey1131,u64>::new();for &id in ids{let c=&a.cohorts[id];for (key,n) in c.signature.full.iter(){*counts.entry(Arc::clone(key)).or_default()+=*n*c.payloads.len() as u64;}}
                let mut table=TreeTable1131::scratch();table.extend(counts);table
            }).collect::<Vec<_>>();
            let mut tables=fixed.iter().map(|s|&s.fixed).collect::<Vec<_>>();tables.extend(rectangle.iter());
            let within=source.topology.count(&tables);if within==0{return TreeAxisRank1190::build(role,&base,debts);}
            let weights=Self::histogram_weights1183(&source.topology,&tables,axis,&rectangle[0],within);
            for &id in &shared[0]{for payload in &axes[0].cohorts[id].payloads{for (key,positions) in &role.groups.get(payload)?.positions{let i=rectangle[0].key_rank(key)?;let mut debt=TreeDebtPosting1181::new(positions.len());debt.charge(positions.len(),weights[i],0).ok()?;if debts.insert(TreeAxisRank1190::identity(positions),debt).is_some(){return None;}}}}
            return TreeAxisRank1190::build(role,&base,debts);
        }
        // A singleton selector domain has exactly one residual product, not
        // a search space. Use its direct boundary weights and prefix debt.
        if shared.iter().all(|ids|ids.len()==1){
            let cohorts=axes.iter().zip(&shared).map(|(a,ids)|&a.cohorts[ids[0]]).collect::<Vec<_>>();
            let mut sigs=fixed.iter().collect::<Vec<_>>();sigs.extend(cohorts.iter().map(|c|&c.signature));
            let old_tables=sigs.iter().map(|s|s.old.as_deref().expect("shared singleton")).collect::<Vec<_>>();let old_mass=old.topology.count(&old_tables);if old_mass==0{return TreeAxisRank1190::build(role,&base,debts);}
            let mut tables=sigs.iter().map(|s|s.full.as_ref()).collect::<Vec<_>>();let mut before=0;
            for (i,sig) in fixed.iter().enumerate(){if !sig.prefix.is_empty(){tables[i]=&sig.prefix;before=tree_add1131(before,source.topology.count(&tables));}tables[i]=&sig.fixed;}
            let debt=old_mass.saturating_sub(before);if debt==0{return TreeAxisRank1190::build(role,&base,debts);}
            let within=source.topology.count(&tables);if within==0{return TreeAxisRank1190::build(role,&base,debts);}
            let weights=Self::histogram_weights1183(&source.topology,&tables,axis,&cohorts[0].signature.full,within);
            let multiplicity=cohorts[1..].iter().fold(1,|n,c|tree_mul1131(n,c.payloads.len() as u128));
            let mut work=TreeCensusWork1181::default();
            for payload in &cohorts[0].payloads{let group=role.groups.get(payload)?;let mut postings=group.positions.values().map(|p|TreeDebtPosting1181::new(p.len())).collect::<Vec<_>>();
                Self::charge_debt1181(&role.source.rows,group,&weights,within,debt,multiplicity,role.len(),&mut postings,&mut work).ok()?;
                for (positions,posting) in group.positions.values().zip(postings){if debts.insert(TreeAxisRank1190::identity(positions),posting).is_some(){return None;}}
            }
            return TreeAxisRank1190::build(role,&base,debts);
        }
        let source_factors=Self::histogram_factors1183(graph,axis,axes,&shared,false,true);
        let old_factors=Self::histogram_factors1183(old_graph,axis,axes,&shared,true,false);
        let fixed_tables=fixed.iter().map(|s|&s.fixed).collect::<Vec<_>>();let old_tables=fixed.iter().map(|s|s.old.as_deref().expect("shared prefix")).collect::<Vec<_>>();
        let within=Self::histogram_plan1183(graph,&fixed_tables,source_factors);
        let old=Self::histogram_plan1183(old_graph,&old_tables,old_factors);
        let mut before=Vec::new();
        if fixed.iter().any(|s|!s.prefix.is_empty()){
            let full=Self::histogram_factors1183(graph,axis,axes,&shared,false,false);
            let mut tables=fixed.iter().map(|s|s.full.as_ref()).collect::<Vec<_>>();
            for (i,sig) in fixed.iter().enumerate(){if !sig.prefix.is_empty(){tables[i]=&sig.prefix;before.push(Self::histogram_plan1183(graph,&tables,full.clone()));}tables[i]=&sig.fixed;}
        }
        let root=TreeHistogramCofactor1183{within,old,before};if !root.live(){return TreeAxisRank1190::build(role,&base,debts);}
        let mut choices=0;let mut leaves=0;let mut posting_work=TreeCensusWork1181::default();
        for id in root.candidates(0,&shared[0]){choices+=1;let state=root.restrict(0,id);if !state.live(){continue;}
            let cohort=&axes[0].cohorts[id];let groups=cohort.payloads.iter().map(|p|role.groups.get(p)).collect::<Option<Vec<_>>>()?;
            let mut postings=groups.iter().map(|g|g.positions.values().map(|p|TreeDebtPosting1181::new(p.len())).collect::<Vec<_>>()).collect::<Vec<_>>();
            Self::histogram_visit1183(axes,&shared,1,state,1,&mut choices,&mut |state,multiplicity|{
                leaves+=1;let old_mass=state.old.count(old_graph);if old_mass==0{return Ok(());}
                let before=state.before.iter().fold(0,|n,s|tree_add1131(n,s.count(graph)));let debt=old_mass.saturating_sub(before);if debt==0{return Ok(());}
                let full=&cohort.signature.full;let weights=state.within.weights1211(graph,axes.len(),full.len());
                let within=full.iter().zip(&weights).fold(0,|n,((_,mass),&w)|tree_add1131(n,tree_mul1131(u128::from(*mass),w)));
                for (group,postings) in groups.iter().zip(&mut postings){Self::charge_debt1181(&role.source.rows,group,&weights,within,debt,multiplicity,role.len(),postings,&mut posting_work)?;}Ok(())
            }).ok()?;
            for (group,postings) in groups.iter().zip(postings){for (positions,posting) in group.positions.values().zip(postings){if debts.insert(TreeAxisRank1190::identity(positions),posting).is_some(){return None;}}}
        }
        if std::env::var_os("CFMD_TREE_CENSUS").is_some_and(|v|v=="1"){eprintln!("CONT1183_HISTOGRAM axis={axis} choices={choices} leaves={leaves} events={}",posting_work.events);}
        TreeAxisRank1190::build(role,&base,debts)
    }
    #[cfg(test)]
    fn histogram1180(&self,source:&TreeEndpoint1131,prefix:&[usize])->Option<Vec<u64,cfmd_allocator::NativeAllocation>>{self.axis_rank1190(source,prefix)?.expand()}
    fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
        if let Some(fiber)=self.single_fibers.get(&left){return Some(source.class_prefix1180(&fiber.payloads,bound)?.saturating_sub(fiber.first).min(fiber.mass));}
        let mut total=0u64;let mut prefix=vec![left];
        let end=bound[1..].iter().rposition(|&p|p!=0).map_or(0,|i|i+1);
        for &p in &bound[1..1+end]{let axis=self.axis_rank1190(source,&prefix)?;let before=axis.prefix(p)?;total=total.checked_add(u64::try_from(before).ok()?)?;
            if p>=axis.rows.len()||axis.prefix(p+1)?==before{break;}prefix.push(p);}
        Some(total)
    }
    fn select(&self,source:&PayloadInput1130,left:usize,mut rank:u64,mass:u64)->Option<Vec<usize>>{
        if rank>=mass{return None;}let tree=source.tree.as_ref()?;
        if let Some(fiber)=self.single_fibers.get(&left){let payloads=fiber.payloads.iter().collect::<Vec<_>>();return tree.select_class(&payloads,fiber.first.checked_add(rank)?);}
        let mut bound=vec![left];let mut selection=EqualityAssignments1140::new(&tree.topology.graph);selection.fix(0,&source.roles[0].rows[left].class)?;
        let tables=tree.roles.iter().map(|r|&r.all).collect::<Vec<_>>();selection.propagate(&tables,None)?;
        for i in 1..source.roles.len(){
            let p=if let Some(p)=tree.fixed[i].or_else(||selection.unique_role(i,&tree.roles[i])){p}else{
                let (p,within)=self.axis_rank1190(tree,&bound)?.select(rank)?;rank=within;p
            };
            bound.push(p);selection.fix(i,&source.roles[i].rows[p].class)?;selection.propagate(&tables,None)?;
        }
        (rank==0).then_some(bound)
    }
}
impl PayloadSection1130 {
    fn build_tree1131(source:Arc<PayloadInput1130>,opposite:Arc<PayloadInput1130>)->Result<Self,kernel_query::RelQueryError>{
        let _phase=cfmd_allocator::AllocationPhase::start("payload1131_tree_quotient");
        let mut index=TreeRank1131::new(&source,opposite)?;let tree=source.tree.as_ref().ok_or_else(invalid_key_product1127)?;
        let runs=index.census1181(tree,source.mass)?;
        let mass=runs.iter().try_fold(0u64,|mass,run|mass.checked_add(run.mass).ok_or_else(invalid_key_product1127))?;
        if mass>source.mass{return Err(invalid_key_product1127());}
        Ok(Self{source,index:PayloadRankIndex1130::Tree(Arc::new(index)),runs,mass})
    }
}
impl PayloadChronology1130 {
    fn live_tree_entries1131(&self,epochs:&[&Arc<PayloadInput1130>],current:&PayloadInput1130)->Result<Vec<((RevisionId,Vec<usize>),Vec<PayloadHandle1130>,kernel_query::Row)>,kernel_query::RelQueryError>{
        let len=usize::try_from(self.mass).map_err(|_|invalid_key_product1127())?;let mut out=Vec::new();out.try_reserve_exact(len).map_err(|_|invalid_key_product1127())?;
        if len==0{return Ok(out);}
        let tree=current.tree.as_ref().ok_or_else(invalid_key_product1127)?;
        tree.visit_classes1185(&mut |payloads,mass|{
            let mut remaining=mass;
            let mut counted=None;
            for i in (0..epochs.len()).rev(){if remaining==0{break;}let epoch=epochs[i];let geometry=epoch.tree.as_ref().ok_or_else(invalid_key_product1127)?;
                let mass=counted.unwrap_or_else(||geometry.class_count(payloads));
                let old=if i==0{0}else{epochs[i-1].tree.as_ref().ok_or_else(invalid_key_product1127)?.class_count(payloads)};
                let take=remaining.min(mass.saturating_sub(old));for r in mass-take..mass{
                    let positions=geometry.select_class_at1210(payloads,r,Some(mass)).ok_or_else(invalid_key_product1127)?;
                    let handles=epoch.handles_at(&positions);let row=epoch.row_at_positions(&positions);out.push(((epoch.revision,positions),handles,row));
                }remaining-=take;counted=Some(old);
            }
            if remaining!=0{return Err(invalid_key_product1127());}Ok(())
        })?;
        out.sort_unstable_by(|a,b|a.0.cmp(&b.0));if out.len()!=len||out.windows(2).any(|w|w[0].0>=w[1].0){return Err(invalid_key_product1127());}Ok(out)
    }
}

#[cfg(test)]
mod cont1131_tree_oracle {
    use super::*;
    type Coord=(Vec<PayloadHandle1130>,kernel_query::Row);
    fn input(rows:&[Vec<[i64;3]>],revision:u64,edges:&[((usize,usize),(usize,usize))],visible:bool,omit:bool)->Result<Arc<PayloadInput1130>,kernel_query::RelQueryError>{
        let columns=vec![vec![0,1,2];rows.len()];let mut output=(0..rows.len()).filter(|&i|!omit||i!=1).map(|i|(i,2)).collect::<Vec<_>>();if visible{output.push((1,1));output.push((0,0));}output.push((0,2));
        let mut roles=Vec::new();for axis in rows{let mut role=PayloadRole1130::default();for (p,row) in axis.iter().enumerate(){let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.extend(row);role.push(PayloadHandle1130{slot:axis.len()-p,generation:revision},class);}roles.push(role);}
        Ok(Arc::new(PayloadInput1130::new(RevisionId::new(revision),PayloadProductProjection1130{columns,output,tree_edges:edges.to_vec(),predicates:Vec::new(),branch_counts:Vec::new(),structural:None},roles)?))
    }
    fn explicit(input:&PayloadInput1130)->Vec<(Vec<usize>,Coord)>{
        fn walk(input:&PayloadInput1130,prefix:&mut Vec<usize>,out:&mut Vec<(Vec<usize>,Coord)>){let i=prefix.len();if i==input.roles.len(){
            if input.projection.tree_edges.iter().all(|&((a,ac),(b,bc))|input.roles[a].rows[prefix[a]].class[ac]==input.roles[b].rows[prefix[b]].class[bc]){out.push((prefix.clone(),(input.handles_at(prefix),input.row_at_positions(prefix))));}return;}
            for p in 0..input.roles[i].rows.len(){prefix.push(p);walk(input,prefix,out);prefix.pop();}}
        let mut out=Vec::new();walk(input,&mut Vec::new(),&mut out);out
    }
    fn surplus(a:&[(Vec<usize>,Coord)],b:&[(Vec<usize>,Coord)])->Vec<(Vec<usize>,Coord)>{let mut used=vec![false;b.len()];a.iter().filter_map(|v|{if let Some(i)=b.iter().enumerate().position(|(i,w)|!used[i]&&v.1.1==w.1.1){used[i]=true;None}else{Some(v.clone())}}).collect()}
    fn check(section:&PayloadSection1130,expected:&[(Vec<usize>,Coord)]){
        assert_eq!(section.mass,expected.len() as u64);let mut actual=Vec::new();for run in &section.runs{for rank in 0..run.mass{actual.push((section.coordinate(run,rank).unwrap(),section.row_at(run,rank).unwrap()));}assert!(section.coordinate(run,run.mass).is_none());}
        assert_eq!(actual,expected.iter().map(|(_,c)|c.clone()).collect::<Vec<_>>());let mut weighted=Vec::new();section.visit_weighted(|mass,row|weighted.extend(std::iter::repeat_n(row.clone(),mass as usize)));assert_eq!(weighted,expected.iter().map(|(_,(_,r))|r.clone()).collect::<Vec<_>>());
        let PayloadRankIndex1130::Tree(index)=&section.index else{panic!("tree rank not selected")};let tree=section.source.tree.as_ref().unwrap();
        for (pos,_) in expected{let count=expected.iter().filter(|(p,_)|p[0]==pos[0]&&p<pos).count() as u64;assert_eq!(index.rank(tree,pos[0],pos),Some(count));}
    }
    #[test]
    fn cont1186_class_select_oracle(){
        let mut seed=1186u64;let mut draw=||{seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);seed>>32};let mut checks=0;
        for cyclic in [false,true]{let mut edges=vec![((0,0),(1,0)),((1,1),(2,0))];if cyclic{edges.push(((2,1),(0,1)));}
            for case in 0..120u64{let rows=(0..3).map(|_|(0..6).map(|_|[(draw()%3) as i64,(draw()%3) as i64,(draw()%2) as i64]).collect::<Vec<_>>()).collect::<Vec<_>>();
                let root=input(&rows,case+1,&edges,false,false).unwrap();let tree=root.tree.as_ref().unwrap();let mut classes=BTreeMap::<Vec<TreeKey1131>,Vec<Vec<usize>>>::new();
                for (pos,_) in explicit(&root){let class=tree.roles.iter().zip(&pos).map(|(r,&p)|Arc::clone(r.payload_at(p).unwrap())).collect::<Vec<_>>();classes.entry(class).or_default().push(pos);}
                for (class,positions) in classes{let refs=class.iter().collect::<Vec<_>>();assert_eq!(tree.class_count(&refs),positions.len() as u64);
                    for (rank,pos) in positions.iter().enumerate(){assert_eq!(tree.select_class(&refs,rank as u64).as_ref(),Some(pos));assert_eq!(tree.class_prefix1180(&class,pos),Some(rank as u64));checks+=1;}
                    assert!(tree.select_class(&refs,positions.len() as u64).is_none());}
            }}
        println!("CONT1186_CLASS_SELECT coordinates={checks} PASS");
    }
    #[test]
    fn cont1184_histogram_degenerate_oracle(){
        let mut checks=0;
        for cyclic in [false,true]{
            let mut edges=vec![((0,0),(1,0)),((1,1),(2,0))];if cyclic{edges.push(((2,1),(0,1)));}
            let shared=vec![[0,0,0],[1,1,0],[0,0,1],[1,1,1],[0,0,0]];
            for singleton in [false,true]{
                let mut a=shared.clone();let mut b=shared.clone();let mut c=shared.clone();
                let mut old_a=a.clone();let old_b;let old_c;
                if singleton{
                    a=vec![[0,0,7],[1,1,7],[0,0,7],[1,1,7]];old_a=a[..2].to_vec();
                    b=vec![[0,0,0],[1,1,0],[0,0,1],[1,1,1],[0,0,0],[0,0,1]];
                    c=b.clone();old_b=b[..4].to_vec();old_c=c.clone();
                }else{old_b=b.clone();old_c=c.clone();}
                a.push([0,0,9]);b.push([1,1,9]);c.push([0,0,9]);
                let source=input(&[a,b,c],2,&edges,false,false).unwrap();let opposite=input(&[old_a,old_b,old_c],1,&edges,false,false).unwrap();
                let expected=surplus(&explicit(&source),&explicit(&opposite));let tree=source.tree.as_ref().unwrap();let index=TreeRank1131::new(&source,Arc::clone(&opposite)).unwrap();
                assert!(index.axes.iter().all(|a|a.cohorts.iter().filter(|c|c.signature.old.is_some()).count()==if singleton{1}else{2}));
                for left in 0..source.roles[0].rows.len(){
                    let h=index.histogram1180(tree,&[left]).unwrap();let mut want=vec![0u64;source.roles[1].rows.len()];
                    for (pos,_) in &expected{if pos[0]==left{want[pos[1]]+=1;}}
                    assert_eq!(h.as_slice(),want.as_slice());checks+=want.len();
                    for middle in 0..source.roles[1].rows.len(){let h=index.histogram1180(tree,&[left,middle]).unwrap();let mut want=vec![0u64;source.roles[2].rows.len()];
                        for (pos,_) in &expected{if pos[0]==left&&pos[1]==middle{want[pos[2]]+=1;}}
                        assert_eq!(h.as_slice(),want.as_slice());checks+=want.len();
                    }
                }
            }
        }
        println!("CONT1184_HISTOGRAM_DEGENERATE cells={checks} PASS");
    }
    #[test]
    fn cont1180_fiber_cohort_oracle(){
        let mut state=1147u64;let mut draw=||{state=state.wrapping_mul(6364136223846793005).wrapping_add(1);(state>>32) as usize};let mut checks=0;
        let edges=[((0,0),(1,0)),((1,1),(2,0))];
        for trial in 0..160u64{
            let mut make=|revision|{let rows=(0..3).map(|_|{let len=draw()%65;(0..len).map(|_|[(draw()%3) as i64,(draw()%5) as i64,(draw()%(1+trial as usize%35)) as i64]).collect::<Vec<_>>()}).collect::<Vec<_>>();input(&rows,revision,&edges,trial%2==0,trial%3==0).unwrap()};
            let source=make(1);let opposite=make(2);
            let source=source.tree.as_ref().unwrap();let opposite=opposite.tree.as_ref().unwrap();
            for (s,o) in source.roles.iter().zip(&opposite.roles){let axis=TreeFiberAxis1180::new(s,o);let mut seen=BTreeSet::new();
                for c in &axis.cohorts{assert!(!c.payloads.is_empty());for p in &c.payloads{assert!(seen.insert(Arc::clone(p)));assert_eq!(c.signature,TreeSignature1131::new(&s.groups[p],o.groups.get(p),None));checks+=1;}}
                assert_eq!(seen,s.groups.keys().cloned().collect());}
        }
        println!("CONT1180_FIBER_COHORT classes={checks} PASS");
    }
    #[test]
    fn cont1182_sparse_cohort_n4096(){
        let edges=[((0,0),(1,0)),((1,1),(2,0)),((2,1),(0,1))];
        for n in [32usize,4096]{
            let a=vec![[0,0,7]];let b=(0..n).map(|i|[0,(i/2) as i64,(i/2) as i64]).collect::<Vec<_>>();let c=(0..n).map(|i|[(i/2) as i64,0,(i/2) as i64]).collect::<Vec<_>>();
            let prior=b.iter().step_by(2).copied().collect::<Vec<_>>();
            let old=input(&[a.clone(),prior,c.clone()],1,&edges,false,false).unwrap();let new=input(&[a,b,c],2,&edges,false,false).unwrap();
            let start=std::time::Instant::now();let tree=new.tree.as_ref().unwrap();let opposite=old.tree.as_ref().unwrap();assert!(!tree.topology.tree);
            let index=TreeRank1131::new(&new,Arc::clone(&old)).unwrap();
            let debt=index.axes.iter().enumerate().map(|(i,axis)|{let mut d=TreeDebtAxis1181::new(axis);d.compile1183(axis,i+1,&tree.topology,&opposite.topology);d}).collect::<Vec<_>>();
            let shared=debt.iter().map(|a|a.shared.as_slice()).collect::<Vec<_>>();let s=debt.iter().map(|a|a.source.as_slice()).collect::<Vec<_>>();let o=debt.iter().map(|a|a.opposite.as_slice()).collect::<Vec<_>>();
            let group=tree.roles[0].groups.values().next().unwrap();let prior=opposite.roles[0].groups.values().next().unwrap();
            let sp=CensusBoundary1182::new(&tree.topology.graph,&CensusFactor1181::compile(&tree.topology.graph,0,&group.full),&s,&shared);
            let op=CensusBoundary1182::new(&opposite.topology.graph,&CensusFactor1181::compile(&opposite.topology.graph,0,&prior.full),&o,&shared);
            let mut states=0;let mut choices=0;let mut mass=0;let mut represented=0;let mut leaves=0;
            TreeRank1131::visit_cofactors1183(&index.axes,&debt,0,CensusCofactor1182::new(&sp,&tree.topology.graph),CensusCofactor1182::new(&op,&opposite.topology.graph),&mut Vec::new(),1,false,&mut states,&mut choices,&mut |_,multiplicity,s,o|{let within=s.count(&tree.topology.graph);let old=o.count(&opposite.topology.graph);leaves+=1;represented+=multiplicity;mass+=(within-old)*multiplicity;Ok(())}).unwrap();
            assert_eq!(mass,n as u128);assert_eq!(represented,(n/2) as u128);assert!(choices<=n*2,"diagonal cohort traversal expanded: {choices}");
            let section=PayloadSection1130::build(Arc::clone(&new),&old).unwrap();assert_eq!(section.mass,n as u64);assert_eq!(section.runs.len(),1);
            let reverse=PayloadSection1130::build(Arc::clone(&old),&new).unwrap();assert_eq!(reverse.mass,0);
            if n==32{check(&section,&surplus(&explicit(&new),&explicit(&old)));}
            println!("CONT1182_SPARSE_COHORT n={n} potential={} represented={represented} states={states} choices={choices} leaves={leaves} surviving={mass} ms={:.3} PASS",(n/2).pow(2),start.elapsed().as_secs_f64()*1000.);
        }
    }
    #[test]
    fn cont1183_multikey_sparse_n4096(){
        let edges=[((0,0),(1,0)),((1,1),(2,0)),((2,1),(0,1))];
        for n in [32usize,4096]{
            let a=(0..n).map(|i|[(i%2) as i64,(i%2) as i64,7]).collect::<Vec<_>>();
            let b=(0..n).map(|i|[((i/2)%2) as i64,(i/2) as i64,(i/2) as i64]).collect::<Vec<_>>();
            let c=(0..n/2).map(|i|[i as i64,(i%2) as i64,i as i64]).collect::<Vec<_>>();
            let prior=b.iter().step_by(2).copied().collect::<Vec<_>>();
            let old=input(&[a.clone(),prior,c.clone()],1,&edges,false,false).unwrap();let new=input(&[a,b,c],2,&edges,false,false).unwrap();
            let started=std::time::Instant::now();let tree=new.tree.as_ref().unwrap();let opposite=old.tree.as_ref().unwrap();
            let index=TreeRank1131::new(&new,Arc::clone(&old)).unwrap();
            let debt=index.axes.iter().enumerate().map(|(i,axis)|{let mut d=TreeDebtAxis1181::new(axis);d.compile1183(axis,i+1,&tree.topology,&opposite.topology);d}).collect::<Vec<_>>();
            let shared=debt.iter().map(|a|a.shared.as_slice()).collect::<Vec<_>>();let s=debt.iter().map(|a|a.source.as_slice()).collect::<Vec<_>>();let o=debt.iter().map(|a|a.opposite.as_slice()).collect::<Vec<_>>();
            let group=tree.roles[0].groups.values().next().unwrap();let prior=opposite.roles[0].groups.values().next().unwrap();assert_eq!(group.full.len(),2);
            let sp=CensusBoundary1182::vector1183(&tree.topology.graph,&group.full,&s,&shared);
            let op=CensusBoundary1182::new(&opposite.topology.graph,&CensusFactor1181::compile(&opposite.topology.graph,0,&prior.full),&o,&shared);
            let mut states=0;let mut choices=0;let mut represented=0;let mut leaves=0;let mut mass=0;let mut vectors=BTreeMap::new();
            TreeRank1131::visit_cofactors1183(&index.axes,&debt,0,CensusCofactor1182::new(&sp,&tree.topology.graph),CensusCofactor1182::new(&op,&opposite.topology.graph),&mut Vec::new(),1,false,&mut states,&mut choices,&mut |_,multiplicity,s,o|{
                let weights=[s.restrict(index.axes.len(),0).count(&tree.topology.graph),s.restrict(index.axes.len(),1).count(&tree.topology.graph)];
                let old=o.count(&opposite.topology.graph);assert_eq!(old,(n/2) as u128);assert!(weights==[2,0]||weights==[0,2]);
                *vectors.entry(weights).or_insert(0u128)+=multiplicity;leaves+=1;represented+=multiplicity;mass+=((n/2) as u128*weights.iter().sum::<u128>()-old)*multiplicity;Ok(())
            }).unwrap();
            assert_eq!(vectors,BTreeMap::from([([0,2],(n/4) as u128),([2,0],(n/4) as u128)]));
            assert_eq!(represented,(n/2) as u128);assert_eq!(mass,(n*n/4) as u128);assert!(choices<=n*2,"diagonal vector traversal expanded: {choices}");
            let section=PayloadSection1130::build(Arc::clone(&new),&old).unwrap();assert_eq!(section.mass,(n*n/4) as u64);assert_eq!(section.runs.len(),n/2);
            for (p,run) in section.runs.iter().enumerate(){assert_eq!(run.left,n/2+p);assert_eq!(run.mass,(n/2) as u64);}
            assert_eq!(PayloadSection1130::build(Arc::clone(&old),&new).unwrap().mass,0);
            if n==32{check(&section,&surplus(&explicit(&new),&explicit(&old)));}else{
                let PayloadRankIndex1130::Tree(index)=&section.index else{panic!("tree rank not selected")};
                for left in [n/2,n/2+1,n-1]{let histogram=index.histogram1180(tree,&[left]).unwrap();assert_eq!(histogram.len(),n);
                    for (p,&mass) in histogram.iter().enumerate(){assert_eq!(mass,u64::from((p/2)%2==left%2));}
                    let run=&section.runs[left-n/2];for rank in [0,run.mass/2,run.mass-1]{let p=(rank as usize/2)*4+(left%2)*2+(rank as usize%2);let expected=vec![left,p,p/2];assert_eq!(section.coordinate(run,rank).unwrap(),new.handles_at(&expected));assert_eq!(index.rank(tree,left,&expected),Some(rank));}
                }
            }
            println!("CONT1183_MULTIKEY n={n} potential={} represented={represented} states={states} choices={choices} leaves={leaves} surviving={mass} ms={:.3} PASS",(n/2).pow(2),started.elapsed().as_secs_f64()*1000.);
        }
    }
    #[test]
    fn cont1181_debt_posting_oracle(){
        let mut seed=1181u64;let mut draw=||{seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);(seed>>32) as usize};let mut cases=0;
        for _ in 0..180{
            let mut group=TreeGroup1131::default();let mut flat=Vec::new();
            let mut rows=PayloadRole1130::default();for p in 0..33{let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.push(0);rows.push(PayloadHandle1130{slot:p,generation:0},class);}
            for p in 0..(1+draw()%32){if draw()%4==0{continue;}let k=draw()%5;
                let mut key=Vec::new_in(cfmd_allocator::NativeAllocation);key.push(k as i64);
                payload_add_posting1189(&mut group.positions,Arc::new(key),rows.rows.key(p).unwrap().clone());flat.push((p,k));}
            group.finish();if flat.is_empty(){continue;}
            let weights=group.positions.keys().map(|k|(k[0] as usize,draw()%12)).collect::<BTreeMap<_,_>>();
            let w=weights.values().map(|&v|v as u128).collect::<Vec<_>>();let within=flat.iter().map(|(_,k)|weights[k] as u128).sum::<u128>();
            for old in 0..=within+2{let mut postings=group.positions.values().map(|p|TreeDebtPosting1181::new(p.len())).collect::<Vec<_>>();let mut work=TreeCensusWork1181::default();
                TreeRank1131::charge_debt1181(&rows.rows,&group,&w,within,old,3,33,&mut postings,&mut work).unwrap();
                let mut remaining=old;let expected=flat.iter().map(|&(p,k)|{let n=remaining.min(weights[&k] as u128);remaining-=n;(p,n*3)}).collect::<BTreeMap<_,_>>();
                for ((key,positions),posting) in group.positions.iter().zip(postings){let base=weights[&(key[0] as usize)] as u128*3;let spans=posting.survivors1190(base).unwrap();for (i,p) in rows.positions(positions).iter().enumerate(){let actual=spans.iter().find(|s|s.start<=i&&i<s.end).map_or(0,|s|s.weight);assert_eq!(base-actual,expected[&p]);}}
                cases+=1;
            }
        }
        println!("CONT1181_DEBT_POSTING cases={cases} PASS");
    }
    #[test]
    fn cont1181_unchanged_rectangle_n4096(){
        let n=4096usize;let edges=[((0,0),(1,0)),((1,1),(2,0))];
        let make=|middle:i64|{let mut out=Vec::new();for class in 0..64{for _ in 0..=class{out.push([0,middle,class]);}}out.resize(n,[0,middle,64]);out};
        let a=make(0);let b=make(0);let c=make(0);let mut prior=a.clone();prior.remove(0);
        let old=input(&[prior,b.clone(),c.clone()],1,&edges,false,false).unwrap();let new=input(&[a,b,c],2,&edges,false,false).unwrap();
        let start=std::time::Instant::now();let section=PayloadSection1130::build(Arc::clone(&new),&old).unwrap();let elapsed=start.elapsed().as_secs_f64()*1000.;
        assert_eq!(section.mass,(n*n) as u64);assert_eq!(section.runs.len(),1);let run=&section.runs[0];assert_eq!(run.left,0);
        for rank in [0,1,n as u64-1,n as u64,section.mass/2,section.mass-1]{let expected=vec![0,rank as usize/n,rank as usize%n];assert_eq!(section.positions_at(run,rank),Some(expected.clone()));assert_eq!(section.coordinate(run,rank),Some(new.handles_at(&expected)));}
        let reverse=PayloadSection1130::build(old,&new).unwrap();assert_eq!(reverse.mass,0);
        println!("CONT1181_RECTANGLE N4096 input={} classes=65^3 surviving={} census_ms={elapsed:.3} PASS",(n as u64).pow(3),section.mass);
    }
    #[test]
    fn cont1180_multifiber_rank_n4096(){
        let n=4096usize;let edges=[((0,0),(1,0)),((1,1),(2,0))];
        let a=vec![[0,0,7]];let b=(0..n).map(|i|[0,1,(i%16) as i64]).collect::<Vec<_>>();let c=(0..n).map(|i|[1,0,(i%16) as i64]).collect::<Vec<_>>();
        let old=input(&[a.clone(),b[..n/2].to_vec(),c.clone()],1,&edges,false,false).unwrap();
        let new=input(&[a,b,c],2,&edges,false,false).unwrap();let section=PayloadSection1130::build(Arc::clone(&new),&old).unwrap();
        let PayloadRankIndex1130::Tree(index)=&section.index else{panic!("tree rank");};assert!(index.single_fibers.is_empty());assert_eq!(section.runs.len(),1);
        assert_eq!(section.mass,(n*n/2) as u64);let run=&section.runs[0];let start=std::time::Instant::now();let tree=new.tree.as_ref().unwrap();
        for rank in [0,1,15,16,n as u64-1,n as u64,n as u64+1,section.mass/2,section.mass-2,section.mass-1]{
            let expected=vec![0,n/2+rank as usize/n,rank as usize%n];assert_eq!(section.positions_at(run,rank),Some(expected.clone()));assert_eq!(index.rank(tree,0,&expected),Some(rank));assert_eq!(section.coordinate(run,rank),Some(new.handles_at(&expected)));}
        println!("CONT1180_MULTIFIBER N4096 mass={} classes=256 checks=10 ms={:.3} PASS",section.mass,start.elapsed().as_secs_f64()*1000.);
    }
    #[test]
    fn cont1131_tree_signed_fifo_oracle(){tree_graph_oracle1132(false);}
    #[test]
    fn cont1132_graph_signed_fifo_oracle(){tree_graph_oracle1132(true);}
    fn tree_graph_oracle1132(cyclic:bool){
        let mut seed=if cyclic{1132u64}else{1131u64};let mut draw=||{seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);(seed>>32) as usize};let mut transitions=0;
        for arity in [3,4,5]{for visible in [false,true]{for omit in [false,true]{for trial in 0..90u64{
            let mut edges=vec![((0,0),(1,0)),((1,1),(2,0))];for i in 3..arity{edges.push(((draw()%i,draw()%2),(i,draw()%2)));}
            if cyclic{
                // A0=B0, B1=C0, C1=A1: genuine triangle of distinct variables.
                // Additional paths, duplicate edges, and intra-role equality.
                edges.push(((2,1),(0,1)));
                if arity>3{edges.push(((arity-1,1),(0,0)));}
                if trial%3==0{edges.push(((1,0),(1,1)));}
                if trial%5==0{edges.push(edges[0]);}
            }
            let mut make=|rev|{let rows=(0..arity).map(|_|{let n=draw()%5;(0..n).map(|_|[(draw()%2) as i64,(draw()%2) as i64,(draw()%3) as i64]).collect::<Vec<_>>()}).collect::<Vec<_>>();input(&rows,rev,&edges,visible,omit).unwrap()};
            let mut old=make(trial*4+1);let mut previous=explicit(&old);assert_eq!(old.mass,previous.len() as u64);let mut live=previous.iter().map(|(_,c)|c.clone()).collect::<Vec<_>>();let mut owner=PayloadChronology1130::seed(&old);let mut frontier=old.mass;
            for step in 2..=4{let new=make(trial*4+step);let next=explicit(&new);assert_eq!(new.mass,next.len() as u64);
                if !cyclic {for (endpoint,tuples) in [(&old,&previous),(&new,&next)]{let keep=endpoint.historical_support1165().unwrap();for (role,mask) in keep.iter().enumerate(){for (pos,&live) in mask.iter().enumerate(){assert_eq!(live,tuples.iter().any(|(p,_)|p[role]==pos));}}}}
                let plus=surplus(&next,&previous);let minus=surplus(&previous,&next);
                let (successor,f,sections)=owner.successor(frontier,&old,&new).unwrap();check(&sections[0],&plus);check(&sections[1],&minus);assert_eq!(f,frontier+plus.len() as u64);
                for (_,(_,row)) in &minus{let i=live.iter().position(|c|&c.1==row).unwrap();live.remove(i);}live.extend(plus.iter().map(|(_,c)|c.clone()));
                assert_eq!(successor.live_entries().unwrap().into_iter().map(|(_,h,r)|(h,r)).collect::<Vec<_>>(),live);
                let encoded=successor.encode().unwrap();let recovered=PayloadChronology1130::decode(&encoded,f,new.revision,&new).unwrap();assert_eq!(recovered,successor);assert_eq!(recovered.live_entries().unwrap().into_iter().map(|(_,h,r)|(h,r)).collect::<Vec<_>>(),live);
                owner=successor;frontier=f;old=new;previous=next;transitions+=1;
            }
        }}}}println!("TREE_GRAPH_ORACLE cyclic={cyclic} transitions={transitions} signed_sections={} PASS",transitions*2);
    }
    #[test]
    fn cont1132_graph_overflow_and_empty_cycle(){
        let n=11;let mut edges=(1..n).map(|i|((i-1,1),(i,0))).collect::<Vec<_>>();edges.push(((n-1,1),(0,0)));
        let mut rows=vec![vec![[0,0,0];64];n];assert!(input(&rows,1,&edges,false,false).is_err());
        rows[0]=vec![[1,0,0];64];let zero=input(&rows,2,&edges,false,false).unwrap();assert_eq!(zero.mass,0);
        rows[0]=vec![[0,0,0]];rows[1]=vec![[0,0,0]];let valid=input(&rows,3,&edges,false,false).unwrap();assert_eq!(valid.mass,1u64<<54);
    }
    #[test]
    fn cont1131_tree_overflow_and_zero_message(){
        let n=11;let edges=(1..n).map(|i|((i-1,usize::from(i%2==0)),(i,0))).collect::<Vec<_>>();let mut rows=vec![vec![[0,0,0];64];n];assert!(input(&rows,1,&edges,false,false).is_err());rows[0]=vec![[1,1,0];64];let zero=input(&rows,1,&edges,false,false).unwrap();assert_eq!(zero.mass,0);assert!(PayloadChronology1130::seed(&zero).live_entries().unwrap().is_empty());
        rows[0]=vec![[0,0,0]];rows[1]=vec![[0,0,0]];let valid=input(&rows,2,&edges,false,false).unwrap();assert_eq!(valid.mass,1u64<<54);println!("CONT1131_TREE_OVERFLOW checked overflow and empty branch PASS");
    }
    #[test]
    fn cont1131_tree_history_shares_unchanged_indexes(){
        let edges=[((0,0),(1,0)),((1,1),(2,0))];let l=vec![[0,0,7],[0,0,8]];let m=vec![[0,1,8]];let r=vec![[1,0,9]];
        let old=input(&[l.clone(),m.clone(),r.clone()],1,&edges,false,false).unwrap();
        let new=Arc::new(PayloadInput1130::from_roles(RevisionId::new(2),old.projection.clone(),vec![Arc::clone(&old.roles[0]),Arc::clone(&input(&[l,vec![[0,1,8],[0,1,9]],r],2,&edges,false,false).unwrap().roles[1]),Arc::clone(&old.roles[2])]).unwrap());
        let owner=PayloadChronology1130::seed(&old);let (next,f,_)=owner.successor(old.mass,&old,&new).unwrap();let epochs=next.epochs.values().collect::<Vec<_>>();
        let a=epochs[0].tree.as_ref().unwrap();let b=epochs[1].tree.as_ref().unwrap();assert!(Arc::ptr_eq(&a.roles[0],&b.roles[0]));assert!(Arc::ptr_eq(&a.roles[2],&b.roles[2]));assert!(!Arc::ptr_eq(&a.roles[1],&b.roles[1]));
        let recovered=PayloadChronology1130::decode(&next.encode().unwrap(),f,new.revision,&new).unwrap();let epochs=recovered.epochs.values().collect::<Vec<_>>();let a=epochs[0].tree.as_ref().unwrap();let b=epochs[1].tree.as_ref().unwrap();assert!(Arc::ptr_eq(&a.roles[0],&b.roles[0]));assert!(Arc::ptr_eq(&a.roles[2],&b.roles[2]));assert_eq!(recovered,next);
    }
    fn cont1165_tree_roster(owner:&PayloadChronology1130,boundary:Option<RevisionId>,n:usize)->Result<BTreeSet<(u64,PayloadHandle1130)>,kernel_query::RelQueryError>{
        let aliases=(0..n).map(|i|(SemanticId::new((i+1) as u128),0)).collect::<Vec<_>>();let mut out=BTreeSet::new();owner.boundary_roster1165(boundary,&aliases,kernel_types::MaterializationId::new(1),&mut out)?;Ok(out.into_iter().map(|(_,_,role,_,h)|(role,h)).collect())
    }
    #[test]
    fn cont1165_tree_fifo_roster_finite(){
        let mut state=1165u64;let mut draw=||{state=state.wrapping_mul(6364136223846793005).wrapping_add(1);(state>>32) as usize};let mut checks=0;
        for n in [3,4,5]{for _ in 0..120{
            let edges=(1..n).map(|i|((draw()%i,draw()%2),(i,draw()%2))).collect::<Vec<_>>();
            let mut make=|rev|{let rows=(0..n).map(|_|{let payload=(draw()%2) as i64;(0..draw()%6).map(|_|[(draw()%3) as i64,(draw()%3) as i64,payload]).collect::<Vec<_>>()}).collect::<Vec<_>>();input(&rows,rev,&edges,false,false).unwrap()};
            let mut old=make(1);let mut prior=explicit(&old);let mut live=prior.iter().map(|(_,c)|(old.revision,c.clone())).collect::<Vec<_>>();let mut owner=PayloadChronology1130::seed(&old);let mut frontier=old.mass;
            for rev in 2..=5{let new=make(rev);let current=explicit(&new);for (_,c) in surplus(&prior,&current){let i=live.iter().position(|(_,v)|v.1==c.1).unwrap();live.remove(i);}live.extend(surplus(&current,&prior).into_iter().map(|(_,c)|(new.revision,c)));
                let (next,f,_)=owner.successor(frontier,&old,&new).unwrap();for boundary in std::iter::once(None).chain((1..=rev).map(|r|Some(RevisionId::new(r)))){
                    let actual=cont1165_tree_roster(&next,boundary,n);if boundary.is_some_and(|b|live.iter().any(|(r,_)|*r<b)){assert!(actual.is_err());}
                    else{let expected=live.iter().filter(|(r,_)|boundary.is_none_or(|b|*r==b)).flat_map(|(_,c)|c.0.iter().enumerate().map(|(i,&h)|(i as u64,h))).collect::<BTreeSet<_>>();assert_eq!(actual.unwrap(),expected);}checks+=1;
                }owner=next;frontier=f;old=new;prior=current;
            }
        }}println!("CONT1165_TREE_ROSTER finite_checks={checks} PASS");
    }
    #[test]
    fn cont1165_tree_fifo_roster_n4096(){
        let n=4096;let edges=[((0,0),(1,0)),((1,1),(2,0))];let mut a=vec![[0,0,7];n/2];a.extend(vec![[1,0,7];n/2]);let mut b=vec![[0,3,9];n/2];b.extend(vec![[1,4,9];n/2]);let mut c=vec![[3,0,11];n/2];c.extend(vec![[4,0,11];n/2]);
        let old=input(&[a.clone(),b.clone(),c.clone()],1,&edges,false,false).unwrap();let new=input(&[a,b,c[..n/2].to_vec()],2,&edges,false,false).unwrap();let owner=PayloadChronology1130::seed(&old);let (next,f,_)=owner.successor(old.mass,&old,&new).unwrap();assert_eq!(next.mass,1u64<<33);assert_eq!(f,1u64<<34);
        let start=std::time::Instant::now();let live=cont1165_tree_roster(&next,Some(old.revision),3).unwrap();let elapsed=start.elapsed();assert_eq!(live.len(),3*n/2);
        for role in 0..3{for pos in 0..n{assert_eq!(live.contains(&(role as u64,old.roles[role].rows[pos].handle.unwrap())),pos>=n/2);}}
        println!("CONT1165_TREE_ROSTER N4096 mass={} handles={} ms={:.3} PASS",next.mass,live.len(),elapsed.as_secs_f64()*1000.0);
    }
    #[test]
    fn cont1165_tree_unjoined_support_n4096(){
        let n=4096;let edges=[((0,0),(1,0)),((1,1),(2,0))];let mut a=vec![[0,0,7];n/2];a.extend(vec![[1,0,8];n/2]);let mut b=vec![[0,3,9];n/2];b.extend(vec![[1,4,10];n/2]);let mut c=vec![[3,0,11];n/2];c.extend(vec![[5,0,12];n/2]);
        let old=input(&[a.clone(),b.clone(),c.clone()],1,&edges,true,false).unwrap();let new=input(&[a,b,c[..n/2].to_vec()],2,&edges,true,false).unwrap();
        let owner=PayloadChronology1130::seed(&old);let (next,frontier,sections)=owner.successor(old.mass,&old,&new).unwrap();assert_eq!(next.mass,1u64<<33);assert_eq!(frontier,old.mass);assert_eq!((sections[0].mass,sections[1].mass),(0,0));
        let historical=next.epochs.get(&old.revision).unwrap();for (role,original) in historical.roles.iter().zip(&old.roles){assert_eq!(role.rows.len(),n/2);assert!(role.rows.iter().zip(&original.rows).all(|(a,b)|a.handle==b.handle));}
        let mut unpruned=owner.clone();unpruned.epochs.insert(new.revision,Arc::clone(&new));let before=unpruned.encode().unwrap();let bytes=next.encode().unwrap();assert!(bytes.len()<before.len());assert_eq!(PayloadChronology1130::decode(&bytes,frontier,new.revision,&new).unwrap(),next);assert!(PayloadChronology1130::decode(&before,frontier,new.revision,&new).is_err());
        println!("CONT1165_TREE_UNJOINED N4096 mass={} erased={} raw_bytes={} canonical_bytes={} PASS",next.mass,3*n/2,before.len(),bytes.len());
    }
    #[test]
    fn cont1131_tree_large_uniform_weighted(){
        let edges=[((0,0),(1,0)),((1,1),(2,0))];let l=vec![[0,0,7];4096];let m=vec![[0,1,8];4096];let r=vec![[1,0,9];4096];let old=input(&[l.clone(),m[..2048].to_vec(),r.clone()],1,&edges,false,false).unwrap();let new=input(&[l,m,r],2,&edges,false,false).unwrap();let section=PayloadSection1130::build(new,&old).unwrap();assert_eq!(section.mass,1u64<<35);assert_eq!(section.runs.len(),2048);let mut receipts=Vec::new();section.visit_weighted(|mass,row|receipts.push((mass,row.clone())));assert_eq!(receipts,vec![(1u64<<35,vec![Value::I64(7),Value::I64(8),Value::I64(9),Value::I64(7)])]);println!("CONT1131_TREE_UNIFORM mass={} ranges={} weighted={}",section.mass,section.runs.len(),receipts.len());
    }
}

#[cfg(test)]
#[test]
fn cont1190_weighted_posting_exact_oracle(){
    let mut seed=1190u64;let mut draw=||{seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);(seed>>32) as usize};
    let mut checks=0usize;
    for trial in 0..96{
        let n=1+draw()%96;
        let mut builder=PayloadRoleBuilder1190::default();
        for p in 0..n{let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.extend([1,(draw()%4) as i64,(draw()%5) as i64,(draw()%3) as i64]);builder.push(PayloadHandle1130{slot:p,generation:1},class);}
        let mut role=builder.finish(false);
        for p in 0..if trial%4==0{40}else{4}{let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.extend([1,(draw()%4) as i64,(draw()%5) as i64,(draw()%3) as i64]);role.insert_at1189(if trial%4==0{1}else{draw()%(role.rows.len()+1)},0,PayloadHandle1130{slot:n+p,generation:1},Arc::new(class));}
        let role=Arc::new(role);let tree=TreeRole1131::new(&role,2,&BTreeSet::from([1]),&[2],false);
        let weights=tree.all.iter().map(|_|(draw()%8) as u128).collect::<Vec<_>>();
        let mut debts=BTreeMap::new();let mut oracle=vec![0u128;role.rows.len()];
        for group in tree.groups.values(){for (key,positions) in &group.positions{
            let base=weights[tree.all.key_rank(key).unwrap()];
            let mut debt=TreeDebtPosting1181::new(positions.len());let mut expected=vec![base;positions.len()];
            let mut remaining=base;
            for _ in 0..3{let w=(draw() as u128)%(remaining+1);remaining-=w;if w==0{continue;}
                let end=draw()%(positions.len()+1);let partial=if end<positions.len(){(draw() as u128)%w}else{0};
                debt.charge(end,w,partial).unwrap();for v in &mut expected[..end]{*v-=w;}if end<positions.len(){expected[end]-=partial;}
            }
            for (p,w) in positions.iter().zip(expected){oracle[role.rows.rank(p)]=w;}
            assert!(debts.insert(TreeAxisRank1190::identity(positions),debt).is_none());
        }}
        let axis=TreeAxisRank1190::build(&tree,&weights,debts).unwrap();let mut prefix=0u128;
        for (i,&w) in oracle.iter().enumerate(){assert_eq!(axis.prefix(i),Some(prefix));for j in 0..w{assert_eq!(axis.select((prefix+j) as u64),Some((i,j as u64)));checks+=1;}prefix+=w;checks+=1;}
        assert_eq!(axis.prefix(oracle.len()),Some(prefix));assert_eq!(axis.mass,prefix);assert!(axis.select(prefix as u64).is_none());
        assert_eq!(axis.expand().unwrap().iter().map(|&v|u128::from(v)).collect::<Vec<_>>(),oracle);
    }
    let n=4096;let mut builder=PayloadRoleBuilder1190::default();for p in 0..n{let mut class=Vec::new_in(cfmd_allocator::NativeAllocation);class.extend([1,0,if p==n-1{1}else{0}]);builder.push(PayloadHandle1130{slot:p,generation:1},class);}
    let role=Arc::new(builder.finish(false));let tree=TreeRole1131::new(&role,2,&BTreeSet::from([1]),&[2],false);let mut debts=BTreeMap::new();
    let positions=tree.groups.values().next().unwrap().positions.values().next().unwrap();let mut debt=TreeDebtPosting1181::new(positions.len());debt.charge(positions.len(),4096,0).unwrap();assert!(debts.insert(TreeAxisRank1190::identity(positions),debt).is_none());
    let axis=TreeAxisRank1190::build(&tree,&[4096],debts).unwrap();assert_eq!(axis.postings.len(),1);assert_eq!(axis.postings[0].spans.len(),1);assert_eq!(axis.mass,4096);for r in 0..4096{assert_eq!(axis.select(r),Some((n-1,r)));}
    println!("CONT1190_WEIGHTED_SPANS checks={checks} large_n={n} spans=1 selects=4096 PASS");
}

#[cfg(test)]
#[test]
fn cont1190_bulk_and_projected_patch_oracle(){
    let class=|i:usize|{let mut v=Vec::new_in(cfmd_allocator::NativeAllocation);v.extend([1,(i%7) as i64,(i%11) as i64,(i%13) as i64]);Arc::new(v)};
    let n=4096;let mut flat=PayloadRole1130::default();let mut builder=PayloadRoleBuilder1190::default();
    for p in 0..n{let c=class(p);let h=PayloadHandle1130{slot:p,generation:1};flat.push_shared(0,h,Arc::clone(&c));builder.push_shared(0,h,c);}
    let mut fresh=builder.finish(false);assert_eq!(fresh.rows,flat.rows);assert_eq!(fresh.classes,flat.classes);assert_eq!(fresh.keys,flat.keys);assert!(fresh.rows.0.structural_node_count()<flat.rows.0.structural_node_count());
    let mut a=Vec::new();let mut b=Vec::new();encode_role1129(&mut a,&flat,None,false).unwrap();encode_role1129(&mut b,&fresh,None,false).unwrap();assert_eq!(a,b);
    let old=Arc::new(fresh.clone());let project=|r:&Arc<PayloadRole1130>|TreeRole1131::new(r,3,&BTreeSet::from([1,2]),&[3],false);let mut view=project(&old);let mut seed=1190u64;let mut checks=0;
    for p in 0..90{
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);let at=(seed>>32) as usize%fresh.rows.len();
        fresh.remove_at1189(at).unwrap();let c=class(n+p*17);fresh.insert_at1189(at,0,PayloadHandle1130{slot:n+p,generation:2},c);
        if p%5==0{let pos=at.min(fresh.rows.len()-1);let mut c=Vec::new_in(cfmd_allocator::NativeAllocation);c.extend([1,9999,9999,p as i64]);fresh.insert_at1189(pos,0,PayloadHandle1130{slot:n+100+p,generation:1},Arc::new(c));}
        let root=Arc::new(fresh.clone());let patched=view.patch1189(&root);let rebuilt=project(&root);assert_eq!(patched.groups,rebuilt.groups);assert_eq!(patched.classes,rebuilt.classes);assert_eq!(patched.all,rebuilt.all);
        for bound in [0,at,fresh.rows.len()/2,fresh.rows.len()]{for (payload,g) in &patched.groups{assert_eq!(g.bounds(&fresh.rows,bound),rebuilt.groups[payload].bounds(&fresh.rows,bound));checks+=1;}}
        view=patched;
    }
    assert_eq!(old.rows.len(),n);assert!(old.rows.iter().enumerate().all(|(p,r)|r.handle.unwrap().slot==p));
    let mut copied=Vec::new();encode_role1129(&mut copied,&fresh,Some(&old),false).unwrap();let decoded=decode_role1129(&mut HistoryReader1129(&copied),4,false,Some(&old),1).unwrap();assert_eq!(*decoded,fresh);
    println!("CONT1190_BULK n={n} append_pages={} bulk_pages={} diff_checks={checks} cold=1 PASS",flat.rows.0.structural_node_count(),old.rows.0.structural_node_count());
}

#[cfg(test)]
#[test]
fn cont1191_persistent_support_delta_n4096(){
    let n=4096usize;
    let class=|key:i64,raw:i64,payload:i64|{let mut v=Vec::new_in(cfmd_allocator::NativeAllocation);v.extend([1,key,raw,payload]);Arc::new(v)};
    let handle=|i|PayloadHandle1130{slot:i,generation:1};
    let mut builder=PayloadRoleBuilder1190::default();for i in 0..n{builder.push_shared(0,handle(i),class(i as i64,i as i64,7));}
    let old=Arc::new(builder.finish(false));
    let project=|r:&Arc<PayloadRole1130>|TreeRole1131::new(r,2,&BTreeSet::from([1]),&[3],false);
    let pinned=project(&old);let payload=pinned.groups.keys().next().unwrap().clone();let old_group=&pinned.groups[&payload];
    let mut raw=(*old).clone();let label=raw.rows.key(n/2).unwrap().clone();raw.remove_at1189(n/2).unwrap();raw.insert_at1189(n/2,0,handle(n),class((n/2) as i64,-1,7));assert_eq!(raw.rows.key(n/2),Some(&label));
    let raw=Arc::new(raw);let raw_view=pinned.patch1189(&raw);let raw_group=&raw_view.groups[&payload];
    assert!(pinned.all.support_map().shares_root_with(raw_view.all.support_map()));assert!(old_group.full.support_map().shares_root_with(raw_group.full.support_map()));assert!(old_group.positions.shares_root_with(&raw_group.positions));
    let mut edited=(*raw).clone();edited.remove_at1189(99).unwrap();edited.insert_at1189(99,0,handle(n+1),class(n as i64,-2,7));
    let edited=Arc::new(edited);let before=cfmd_allocator::PersistentAllocation::snapshot();let view=raw_view.patch1189(&edited);let after=cfmd_allocator::PersistentAllocation::snapshot();
    let rebuilt=project(&edited);assert_eq!(view.all,rebuilt.all);assert_eq!(view.groups,rebuilt.groups);assert_eq!(view.classes,rebuilt.classes);
    let group=&view.groups[&payload];let all_pages=view.all.support_map().structural_node_count();let group_pages=group.full.support_map().structural_node_count();
    let all_shared=view.all.support_map().shared_structural_node_count_with(raw_view.all.support_map());let group_shared=group.full.support_map().shared_structural_node_count_with(raw_group.full.support_map());
    assert!(all_shared>all_pages*9/10);assert!(group_shared>group_pages*9/10);
    let mut truth=BTreeMap::new();for row in edited.rows.iter(){*truth.entry(row.class[1]).or_insert(0u64)+=1;}
    assert!(view.all.iter().map(|(k,n)|(k[1],*n)).eq(truth.into_iter()));
    // Move one occurrence to a new payload; all-key support must be shared.
    let mut moved=(*edited).clone();let k=moved.remove_at1189(0).unwrap().class[1];moved.insert_at1189(0,0,handle(n+2),class(k,-3,8));
    let moved=Arc::new(moved);let moved_view=view.patch1189(&moved);assert!(view.all.support_map().shares_root_with(moved_view.all.support_map()));assert_eq!(moved_view.groups,project(&moved).groups);
    // Exercise compact support transitions and ordering against the scratch contract.
    let key=|i:i64|{let mut v=Vec::new_in(cfmd_allocator::NativeAllocation);v.push(i);Arc::new(v)};
    let a=key(1);let b=key(2);let mut support=TreeTable1131::empty_support();support.change_support(&a,2);support.change_support(&b,3);
    let mut scratch=TreeTable1131::scratch();scratch.push((a.clone(),2));scratch.push((b.clone(),3));assert_eq!(support,scratch);assert_eq!(support.cmp(&scratch),std::cmp::Ordering::Equal);support.change_support(&a,-2);assert_eq!(support.first_mass(),3);support.change_support(&b,-3);assert!(support.is_empty());
    assert_eq!(pinned.all.len(),n);assert_eq!(pinned.all.first_mass(),1);assert_eq!(old_group.full.len(),n);
    println!("CONT1191_SUPPORT_N4096 n={n} all_shared={all_shared}/{all_pages} group_shared={group_shared}/{group_pages} persistent_requested={} raw_root_reuse=1 cross_group_root_reuse=1 PASS",after.requested_bytes-before.requested_bytes);
}

#[cfg(test)]
#[test]
fn cont1191_support_mass_reuse_oracle(){
    let projection=PayloadProductProjection1130{columns:vec![vec![0,1];2],output:vec![(0,1),(1,1)],tree_edges:vec![((0,0),(1,0))],predicates:vec![],branch_counts:vec![1,1],structural:None};
    let build=|i:u64|{let mut b=PayloadRoleBuilder1190::default();for k in 0..256{let mut c=Vec::new_in(cfmd_allocator::NativeAllocation);c.extend([(k%17) as i64,(k as u64+i) as i64]);b.push(PayloadHandle1130{slot:k,generation:1},c);}Arc::new(b.finish(false))};
    let roles=vec![build(0),build(1)];let prior=PayloadInput1130::from_roles(RevisionId::new(1),projection.clone(),roles.clone()).unwrap();
    let changed=vec![build(5),Arc::clone(&roles[1])];let (tree,reused)=TreeEndpoint1131::new(&projection,&changed,Some(&prior),true).unwrap();assert_eq!(reused,Some(prior.mass));assert_eq!(tree.mass().unwrap(),prior.mass);
    let (fresh,reused)=TreeEndpoint1131::new(&projection,&changed,Some(&prior),false).unwrap();assert!(reused.is_none());assert_eq!(tree,fresh);
    let mut altered=(*changed[0]).clone();altered.remove_at1189(0).unwrap();let next=vec![Arc::new(altered),Arc::clone(&changed[1])];let (tree,reused)=TreeEndpoint1131::new(&projection,&next,Some(&prior),true).unwrap();assert!(reused.is_none());assert!(tree.mass().unwrap()<prior.mass);
    println!("CONT1191_SUPPORT_MASS mass={} raw_only_reuse=1 independent=1 changed_recompute=1 PASS",prior.mass);
}

#[cfg(test)]
#[test]
fn cont1211_projected_unique_n4096(){
    let n=4096usize;let target=n/2-1;
    let projection=PayloadProductProjection1130{columns:vec![vec![0,1,2,3];2],output:vec![(0,3)],tree_edges:vec![((0,1),(1,1)),((0,2),(1,2))],predicates:vec![],branch_counts:vec![],structural:None};
    let graph=EqualityGraph1132::new(&projection).unwrap();
    let class=|a:i64,b:i64,p:i64|{let mut c=Vec::new_in(cfmd_allocator::NativeAllocation);c.extend([1,a,b,p]);Arc::new(c)};
    let handle=|i|PayloadHandle1130{slot:i,generation:1};
    let mut builder=PayloadRoleBuilder1190::default();for i in 0..n{builder.push_shared(0,handle(i),class(if i<=target{7}else{i as i64+10},if i>=target{9}else{i as i64+10},i as i64));}
    let raw=Arc::new(builder.finish(false));let project=|r:&Arc<PayloadRole1130>|TreeRole1131::new(r,3,&BTreeSet::from([1,2]),&[3],false);
    let pinned=project(&raw);let mut assignment=EqualityAssignments1140::new(&graph);assignment.fix(1,&class(7,9,0)).unwrap();
    let TreeTable1131::Support(owner)=&pinned.all else{panic!()};let interval=graph.map_interval1210(0,&assignment.values,owner);assert_eq!(interval.len(),1);
    assert_eq!(assignment.unique_role(0,&pinned),Some(target));assert_eq!(pinned.key_groups1211.as_ref().unwrap().len(),n);
    let mut changed=(*raw).clone();changed.insert_at1189(n,0,handle(n),class(7,9,n as i64));let changed=Arc::new(changed);let duplicate=pinned.patch1189(&changed);assert_eq!(assignment.unique_role(0,&duplicate),None);
    let mut changed=(*changed).clone();changed.remove_at1189(target).unwrap();let changed=Arc::new(changed);
    let before=cfmd_allocator::PersistentAllocation::snapshot();let next=duplicate.patch1189(&changed);let after=cfmd_allocator::PersistentAllocation::snapshot();
    assert_eq!(assignment.unique_role(0,&next),Some(n-1));assert_eq!(assignment.unique_role(0,&pinned),Some(target));
    let rebuilt=project(&changed);assert_eq!(next.key_groups1211,rebuilt.key_groups1211);assert_eq!(next.groups,rebuilt.groups);assert_eq!(next.all,rebuilt.all);
    let old_directory=duplicate.key_groups1211.as_ref().unwrap();let new_directory=next.key_groups1211.as_ref().unwrap();let shared=old_directory.shared_structural_node_count_with(new_directory);let pages=new_directory.structural_node_count();assert!(shared*10>pages*9);
    let mut moved=(*changed).clone();moved.remove_at1189(n-1).unwrap();moved.insert_at1189(n-1,0,handle(n+1),class(7,9,n as i64+1));let moved=Arc::new(moved);let moved_view=next.patch1189(&moved);
    assert!(next.all.support_map().shares_root_with(moved_view.all.support_map()));assert_eq!(moved_view.key_groups1211,project(&moved).key_groups1211);assert_eq!(assignment.unique_role(0,&moved_view),Some(n-1));
    let hidden=TreeRole1131::new(&moved,3,&BTreeSet::from([1,2]),&[],false);assert!(hidden.key_groups1211.is_none());assert_eq!(assignment.unique_role(0,&hidden),Some(n-1));
    println!("CONT1211_PROJECTED_UNIQUE n={n} intersection_candidates={} reverse_shared={shared}/{pages} persistent_requested={} pinned_and_cold=PASS",interval.len(),after.requested_bytes-before.requested_bytes);
}
