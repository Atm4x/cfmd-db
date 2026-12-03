from pathlib import Path
p=Path(__file__).parent/'ordered.rs';s=p.read_text()
needle='fn retain_page<K: Ord + Clone, V: Clone>('
insert='''// Consuming sorted upsert: retain unique page storage unless a split is
// actually necessary. Existing values are updated by mutable borrow.
fn owned_batch_page1085<K: Ord + Clone,V:Clone,D>(
    source:&mut Link<K,V>,changes:&[(K,D)],
    make:&mut impl FnMut(&K,&D)->V,
    update:&mut impl FnMut(&K,&mut V,&D),
)->Option<Vec<Link<K,V>,cfmd_allocator::MetadataAllocation>> {
    if changes.is_empty(){return None;}
    let page=page_mut(source);
    let cap=page.capacity();
    match &mut page.items {
        PageItems::Leaf(entries)=>{
            let mut pos=0;
            let mut added=0;
            for (key,_) in changes {
                while pos<entries.len() && entries[pos].0 < *key {pos+=1;}
                if pos==entries.len() || entries[pos].0!=*key {added+=1;}
            }
            let len=entries.len()+added;
            if len<=cap {
                if len>entries.capacity(){entries.reserve_exact(len-entries.len());}
                let mut pos=0;
                for (key,delta) in changes {
                    pos+=entries[pos..].partition_point(|(k,_)|k<key);
                    if let Some((k,v))=entries.get_mut(pos).filter(|(k,_)|k==key) {
                        update(k,v,delta);
                    }else{ entries.insert(pos,(key.clone(),make(key,delta))); }
                    pos+=1;
                }
                page.refresh();return None;
            }
            let mut old=std::mem::replace(entries,page_vec(0)).into_iter().peekable();
            let mut edits=changes.iter().peekable();
            let mut merged=std::iter::from_fn(||{
                match (old.peek(),edits.peek()){
                    (Some((k,_)),Some((key,_)))=>match k.cmp(key){
                        Ordering::Less=>old.next(),
                        Ordering::Equal=>{let (k,mut v)=old.next().unwrap();let (_,d)=edits.next().unwrap();update(&k,&mut v,d);Some((k,v))},
                        Ordering::Greater=>{let (k,d)=edits.next().unwrap();Some((k.clone(),make(k,d)))},
                    },
                    (Some(_),None)=>old.next(),
                    (None,Some(_))=>{let (k,d)=edits.next().unwrap();Some((k.clone(),make(k,d)))},
                    (None,None)=>None,
                }
            });
            let count=len.div_ceil(cap);
            let first=len/count+usize::from(len%count>0);
            let mut out=page_vec(first);out.extend(merged.by_ref().take(first));*entries=out;
            let mut more=Vec::with_capacity_in(count-1,cfmd_allocator::MetadataAllocation);
            for i in 1..count{let n=len/count+usize::from(i<len%count);let mut out=page_vec(n);out.extend(merged.by_ref().take(n));more.push(MapPage::leaf(out));}
            page.refresh();Some(more)
        }
        PageItems::Branch{children}=>{
            let mut extra:Option<OwnedVec<Link<K,V>>>=None;
            let mut offset=0;
            let mut copied=0;
            while offset<changes.len(){
                let i=copied+child_index(&children.bounds[copied..],&changes[offset].0);
                let end=if i+1==children.len(){changes.len()}else{offset+changes[offset..].partition_point(|(k,_)|k<=&children.bounds[i])};
                if let Some(out)=extra.as_mut(){out.extend(children.links[copied..i].iter().cloned());}
                let split=owned_batch_page1085(&mut children.links[i],&changes[offset..end],make,update);
                if let Some(split)=split {
                    let out=extra.get_or_insert_with(||{let mut out=page_vec(children.len()+split.len());out.extend(children.links[..i].iter().cloned());out});
                    out.push(children.links[i].clone());out.extend(split);
                }else if let Some(out)=extra.as_mut(){out.push(children.links[i].clone());}
                else {children.sync_upper(i);}
                copied=i+1;offset=end;
            }
            let Some(mut links)=extra else{page.refresh();return None;};
            links.extend(children.links[copied..].iter().cloned());
            if links.len()<=cap { *children=Branch::new(links);page.refresh();return None; }
            let len=links.len();let count=len.div_ceil(cap);let mut it=links.into_iter();
            let first=len/count+usize::from(len%count>0);
            let mut out=page_vec(first);out.extend(it.by_ref().take(first));*children=Branch::new(out);
            let mut more=Vec::with_capacity_in(count-1,cfmd_allocator::MetadataAllocation);
            for i in 1..count{let n=len/count+usize::from(i<len%count);let mut out=page_vec(n);out.extend(it.by_ref().take(n));more.push(MapPage::branch(out));}
            page.refresh();Some(more)
        }
    }
}
'''
assert needle in s;s=s.replace(needle,insert+needle,1)
needle='    pub fn patch_sorted_unique_owned(&mut self, changes: &[(K, Option<V>)]) -> bool {'
insert='''    /// Consumes the candidate; invalid batches are rejected before callbacks.
    /// On unwind the unpublished root is dropped, while other snapshots are safe.
    pub fn into_upsert_sorted_mut1085<D>(mut self, changes:&[(K,D)],
        mut make:impl FnMut(&K,&D)->V,mut update:impl FnMut(&K,&mut V,&D))->Option<Self>{
        if changes.windows(2).any(|p|p[0].0>=p[1].0)||self.len.checked_add(changes.len()).is_none(){return None;}
        if changes.is_empty(){return Some(self);}
        if let Some(root)=self.root.as_mut(){
            if let Some(mut siblings)=owned_batch_page1085(root,changes,&mut make,&mut update){
                siblings.insert(0,root.clone());let mut pages=pack_upsert_branches1064(siblings);
                loop {match pages{UpsertPages1064::One(p)=>{*root=p;break},UpsertPages1064::Many(p)=>pages=pack_upsert_branches1064(p)}}
            }
            self.len=root.len;
        }else{
            self.root=build_root(changes.iter().map(|(k,d)|(k.clone(),make(k,d))),changes.len());self.len=changes.len();
        }
        Some(self)
    }

'''
assert needle in s;s=s.replace(needle,insert+needle,1);p.write_text(s)
