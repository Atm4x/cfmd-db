use crate::diagnostics;
use cfmd_allocator::PersistentAllocation;
use std::{
    borrow::Borrow,
    cmp::Ordering,
    sync::{Arc, Weak},
};

type OwnedVec<T> = Vec<T, PersistentAllocation>;
type Link<K, V> = Arc<MapPage<K, V>>;
const FANOUT: usize = 16;
const MAX_DEPTH: usize = 32;

#[derive(Debug)]
struct Branch<K, V> {
    links: OwnedVec<Link<K, V>>,
    bounds: Arc<OwnedVec<K>>,
}
impl<K: Clone, V> Branch<K, V> {
    fn new(links: OwnedVec<Link<K, V>>) -> Self {
        let bounds = Self::bounds_for(&links);
        Self { links, bounds }
    }
    fn bounds_for(links: &[Link<K, V>]) -> Arc<OwnedVec<K>> {
        let mut bounds = page_vec(links.len());
        bounds.extend(links.iter().map(|page| page.last_key().clone()));
        Arc::new(bounds)
    }
    fn rebuild(&mut self) { self.bounds = Self::bounds_for(&self.links); }
}
impl<K: Ord + Clone, V> Branch<K, V> {
    fn sync_upper(&mut self, i: usize) {
        if &self.bounds[i] != self.links[i].last_key() {
            Arc::make_mut(&mut self.bounds)[i].clone_from(self.links[i].last_key());
        }
    }
    fn with_previous(links: OwnedVec<Link<K, V>>, previous: &Self) -> Self {
        let bounds = if links.len() == previous.bounds.len()
            && links.iter().zip(previous.bounds.iter()).all(|(p,k)| p.last_key() == k) {
            previous.bounds.clone()
        } else { Self::bounds_for(&links) };
        Self { links, bounds }
    }
}
impl<K, V> std::ops::Deref for Branch<K, V> {
    type Target = [Link<K, V>];
    fn deref(&self) -> &Self::Target { &self.links }
}
impl<K, V> Branch<K,V> {
    fn bytes(&self) -> usize {
        self.links.capacity() * std::mem::size_of::<Link<K,V>>()
            + std::alloc::Layout::new::<[usize; 2]>().extend(std::alloc::Layout::new::<OwnedVec<K>>()).expect("route header").0.pad_to_align().size()
            + self.bounds.capacity() * std::mem::size_of::<K>()
    }
}

fn leaf_capacity<K, V>() -> usize {
    (512 / std::mem::size_of::<(K, V)>().max(1)).clamp(4, 32)
}

#[derive(Debug)]
enum PageItems<K, V> {
    Leaf(OwnedVec<(K, V)>),
    Branch { children: Branch<K, V> },
}

#[derive(Debug)]
pub(super) struct MapPage<K, V> {
    items: PageItems<K, V>,
    pub(super) height: u16,
    len: usize,
    pages: usize,
    heap_bytes: usize,
}

impl<K, V> MapPage<K, V> {
    fn first(&self) -> &(K, V) {
        match &self.items {
            PageItems::Leaf(items) => &items[0],
            PageItems::Branch { children, .. } => children[0].first(),
        }
    }
    #[inline]
    fn last_key(&self) -> &K {
        match &self.items {
            PageItems::Leaf(items) => &items.last().expect("nonempty leaf").0,
            PageItems::Branch { children } => children.bounds.last().expect("nonempty branch"),
        }
    }
    fn width(&self) -> usize {
        match &self.items {
            PageItems::Leaf(v) => v.len(),
            PageItems::Branch { children: v, .. } => v.len(),
        }
    }
    fn capacity(&self) -> usize {
        if self.height == 1 {
            leaf_capacity::<K, V>()
        } else {
            FANOUT
        }
    }
    fn min_width(&self) -> usize {
        self.capacity() / 2
    }
    fn refresh(&mut self) {
        let header = Self::header_bytes();
        match &mut self.items {
            PageItems::Leaf(v) => {
                self.len = v.len();
                self.pages = 1;
                self.heap_bytes = header + v.capacity() * std::mem::size_of::<(K, V)>();
            }
            PageItems::Branch { children } => {
                let (mut len, mut pages, mut bytes) = (0, 1, header + children.bytes());
                for child in children.iter() {
                    len += child.len;
                    pages += child.pages;
                    bytes += child.heap_bytes;
                }
                self.len = len;
                self.pages = pages;
                self.heap_bytes = bytes;
            }
        }
    }
    fn header_bytes() -> usize {
        std::alloc::Layout::new::<[usize; 2]>()
            .extend(std::alloc::Layout::new::<Self>())
            .expect("page header layout")
            .0
            .pad_to_align()
            .size()
    }
    fn leaf(items: OwnedVec<(K, V)>) -> Link<K, V> {
        let len = items.len();
        diagnostics::map_page_allocated();
        let heap_bytes = Self::header_bytes() + items.capacity() * std::mem::size_of::<(K, V)>();
        Arc::new(Self {
            items: PageItems::Leaf(items),
            height: 1,
            len,
            pages: 1,
            heap_bytes,
        })
    }
    fn branch(children: OwnedVec<Link<K, V>>) -> Link<K, V> where K: Clone {
        Self::branch_owned(Branch::new(children))
    }
    fn branch_owned(children: Branch<K, V>) -> Link<K, V> {
        let height = children[0].height + 1;
        let (mut len, mut pages, mut heap_bytes) = (0, 1, Self::header_bytes() + children.bytes());
        diagnostics::map_page_allocated();
        for child in children.iter() {
            len += child.len;
            pages += child.pages;
            heap_bytes += child.heap_bytes;
        }
        Arc::new(Self {
            items: PageItems::Branch { children: children },
            height,
            len,
            pages,
            heap_bytes,
        })
    }
    fn entry_at_rank(&self, mut rank: usize) -> Option<(&K, &V)> {
        match &self.items {
            PageItems::Leaf(items) => items.get(rank).map(|(k, v)| (k, v)),
            PageItems::Branch { children, .. } => {
                for child in children.iter() {
                    if rank < child.len {
                        return child.entry_at_rank(rank);
                    }
                    rank -= child.len;
                }
                None
            }
        }
    }
}

impl<K: Clone, V: Clone> Clone for MapPage<K, V> {
    fn clone(&self) -> Self {
        let items = match &self.items {
            PageItems::Leaf(v) => {
                let mut items = page_vec(v.capacity());
                items.extend(v.iter().cloned());
                diagnostics::map_values_copied(v.len());
                PageItems::Leaf(items)
            }
            PageItems::Branch { children } => {
                let mut links = page_vec(children.links.capacity());
                links.extend(children.iter().cloned());
                PageItems::Branch { children: Branch { links, bounds: children.bounds.clone() } }
            }
        };
        Self {
            items,
            height: self.height,
            len: self.len,
            pages: self.pages,
            heap_bytes: self.heap_bytes,
        }
    }
}
fn page_vec<T>(capacity: usize) -> OwnedVec<T> {
    Vec::with_capacity_in(capacity, PersistentAllocation)
}
fn page_mut<K: Clone, V: Clone>(page: &mut Link<K, V>) -> &mut MapPage<K, V> {
    if Arc::get_mut(page).is_none() {
        diagnostics::map_page_allocated();
        diagnostics::map_page_cow();
    }
    Arc::make_mut(page)
}
fn child_index<K: Borrow<Q>, Q: Ord + ?Sized>(bounds: &[K], key: &Q) -> usize {
    bounds[..bounds.len()-1].partition_point(|upper| upper.borrow() < key)
}
fn lookup<'a, K: Borrow<Q>, V, Q: Ord + ?Sized>(
    mut page: &'a MapPage<K, V>,
    key: &Q,
) -> Option<(&'a K, &'a V)> {
    loop {
        match &page.items {
            PageItems::Leaf(v) => {
                return v
                    .binary_search_by(|(k, _)| k.borrow().cmp(key))
                    .ok()
                    .map(|i| (&v[i].0, &v[i].1));
            }
            PageItems::Branch { children: v, .. } => page = &v[child_index(&v.bounds, key)],
        }
    }
}
/// One source-relative coordinate, valid while the root and page ordering
/// remain unchanged. COW preserves coordinates on descent; structural edits
/// happen only on the return path. No second key search or heap staging.
struct SearchPath {
    children: [u8; MAX_DEPTH],
    depth: usize,
    slot: usize,
    present: bool,
    width: usize,
    capacity: usize,
}
impl SearchPath {
    fn branches(&self) -> &[u8] { &self.children[..self.depth] }
    fn insert_changes_boundary(&self) -> bool {
        !self.present && (self.width == self.capacity || (self.depth != 0 && self.slot == self.width))
    }
    fn remove_changes_boundary(&self) -> bool {
        self.depth != 0 && (self.width <= self.capacity / 2 || self.slot + 1 == self.width)
    }
}
fn search_path<K: Borrow<Q>, V, Q: Ord + ?Sized>(mut page: &MapPage<K, V>, key: &Q) -> SearchPath {
    let mut children = [0; MAX_DEPTH];
    let mut depth = 0;
    loop {
        match &page.items {
            PageItems::Leaf(entries) => {
                let result = entries.binary_search_by(|(k, _)| k.borrow().cmp(key));
                return SearchPath { children, depth, slot: match result { Ok(i) | Err(i) => i },
                    present: result.is_ok(), width: entries.len(), capacity: page.capacity() };
            }
            PageItems::Branch { children: branch } => {
                let i = child_index(&branch.bounds, key);
                children[depth] = i as u8;
                depth += 1;
                page = &branch[i];
            }
        }
    }
}
fn rank_position<K: Ord, V>(mut page: &MapPage<K, V>, key: &K) -> (usize, bool) {
    let mut rank = 0;
    loop {
        match &page.items {
            PageItems::Leaf(v) => {
                return match v.binary_search_by(|(k, _)| k.cmp(key)) {
                    Ok(i) => (rank + i, true),
                    Err(i) => (rank + i, false),
                };
            }
            PageItems::Branch { children: v, .. } => {
                let i = child_index(&v.bounds, key);
                rank += v[..i].iter().map(|p| p.len).sum::<usize>();
                page = &v[i];
            }
        }
    }
}
fn build<K: Clone, V>(
    entries: &mut impl Iterator<Item = (K, V)>,
    len: usize,
    height: u16,
    max: usize,
) -> Link<K, V> {
    if height == 1 {
        let mut v = page_vec(len);
        v.extend(entries.take(len));
        debug_assert_eq!(v.len(), len);
        return MapPage::leaf(v);
    }
    let child_max = max / FANOUT;
    let count = len.div_ceil(child_max);
    let mut children = page_vec(count);
    for i in 0..count {
        let n = len / count + usize::from(i < len % count);
        children.push(build(entries, n, height - 1, child_max));
    }
    MapPage::branch(children)
}
fn build_root<K: Clone, V>(
    mut entries: impl Iterator<Item = (K, V)>,
    len: usize,
) -> Option<Link<K, V>> {
    if len == 0 {
        return None;
    }
    let mut max = leaf_capacity::<K, V>();
    let mut height = 1;
    while max < len {
        max = max.checked_mul(FANOUT).expect("map capacity overflow");
        height += 1;
    }
    Some(build(&mut entries, len, height, max))
}
fn build_checked<K: Ord + Clone, V>(
    entries: &mut impl Iterator<Item = (K, V)>,
    len: usize, height: u16, max: usize,
) -> Option<Link<K, V>> {
    if height == 1 {
        let mut items = page_vec(len);
        for _ in 0..len {
            let item = entries.next()?;
            if items.last().is_some_and(|previous: &(K,V)| previous.0 >= item.0) { return None; }
            items.push(item);
        }
        return Some(MapPage::leaf(items));
    }
    let child_max = max / FANOUT;
    let count = len.div_ceil(child_max);
    let mut children = page_vec(count);
    for i in 0..count {
        let n = len / count + usize::from(i < len % count);
        let child = build_checked(entries, n, height - 1, child_max)?;
        if children.last().is_some_and(|previous: &Link<K,V>| previous.last_key() >= &child.first().0) { return None; }
        children.push(child);
    }
    Some(MapPage::branch(children))
}
// Split a full page before insertion; no temporary 2x-capacity backing allocation.
fn bounded_insert<T>(v: &mut OwnedVec<T>, i: usize, item: T, cap: usize) -> Option<OwnedVec<T>> {
    if v.len() < cap {
        if v.len() == v.capacity() {
            let target = (v.len().max(2) * 2).min(cap);
            v.reserve_exact(target - v.len());
        }
        v.insert(i, item);
        return None;
    }
    let at = v.len() / 2;
    let right_len = v.len() - at + usize::from(i >= at);
    let mut right = page_vec(right_len);
    while v.len() > at {
        right.push(v.pop().unwrap());
    }
    right.reverse();
    if i < at {
        v.insert(i, item);
    } else {
        right.insert(i - at, item);
    }
    Some(right)
}
fn insert_at<K: Ord + Clone, V: Clone>(
    page: &mut Link<K, V>, branches: &[u8], slot: usize, present: bool,
    structural: bool, key: K, value: V,
) -> (Option<V>, Option<Link<K, V>>) {
    let p = page_mut(page);
    let cap = p.capacity();
    let (old, split) = match &mut p.items {
        PageItems::Leaf(v) => {
            debug_assert!(branches.is_empty());
            if present { (Some(std::mem::replace(&mut v[slot], (key, value)).1), None) }
            else { (None, bounded_insert(v, slot, (key, value), cap).map(MapPage::leaf)) }
        }
        PageItems::Branch { children: v } => {
            let i = usize::from(branches[0]);
            let (old, split) = insert_at(&mut v.links[i], &branches[1..], slot, present, structural, key, value);
            let split = if let Some(split) = split {
                let right = bounded_insert(&mut v.links, i + 1, split, cap).map(MapPage::branch);
                v.rebuild();
                right
            } else {
                if structural { v.sync_upper(i); }
                None
            };
            (old, split)
        }
    };
    if !present { p.refresh(); }
    (old, split)
}
fn balance_vec<T>(left: &mut OwnedVec<T>, right: &mut OwnedVec<T>, target: usize) {
    if left.len() > target {
        let count = left.len() - target;
        right.reserve_exact(count);
        for _ in 0..count {
            right.push(left.pop().unwrap());
        }
        right.rotate_right(count);
        right[..count].reverse();
    } else if left.len() < target {
        let count = target - left.len();
        let old_len = left.len();
        left.reserve_exact(count);
        right.rotate_left(count);
        for _ in 0..count {
            left.push(right.pop().unwrap());
        }
        left[old_len..].reverse();
    }
}
// Returns true when the right page becomes empty. All entries stay in order.
fn balance_pair<K: Ord + Clone, V: Clone>(left: &mut Link<K, V>, right: &mut Link<K, V>) -> bool {
    let total = left.width() + right.width();
    let merge = total <= left.capacity();
    if !merge && left.width() >= left.min_width() && right.width() >= right.min_width() {
        return false;
    }
    let target = if merge { total } else { total / 2 };
    let left = page_mut(left);
    let right = page_mut(right);
    match (&mut left.items, &mut right.items) {
        (PageItems::Leaf(a), PageItems::Leaf(b)) => balance_vec(a, b, target),
        (PageItems::Branch { children: a, .. }, PageItems::Branch { children: b, .. }) => {
            balance_vec(&mut a.links, &mut b.links, target);
            a.rebuild();
            b.rebuild();
        }
        _ => unreachable!("same-height siblings"),
    }
    left.refresh();
    right.refresh();
    merge
}
fn repair_child<K: Ord + Clone, V: Clone>(v: &mut Branch<K, V>, i: usize) {
    if v[i].width() >= v[i].min_width() || v.len() == 1 {
        if v[i].width() != 0 { v.sync_upper(i); }
        return;
    }
    let j = if i == 0 { 0 } else { i - 1 };
    let (a, b) = v.links.split_at_mut(j + 1);
    if balance_pair(&mut a[j], &mut b[0]) {
        v.links.remove(j + 1);
        v.rebuild();
    } else {
        v.sync_upper(j);
        v.sync_upper(j + 1);
    }
}
fn remove_at<K: Ord + Clone, V: Clone>(
    page: &mut Link<K, V>, branches: &[u8], slot: usize, structural: bool,
) -> V {
    let p = page_mut(page);
    let old = match &mut p.items {
        PageItems::Leaf(v) => {
            debug_assert!(branches.is_empty());
            v.remove(slot).1
        }
        PageItems::Branch { children: v } => {
            let i = usize::from(branches[0]);
            let old = remove_at(&mut v.links[i], &branches[1..], slot, structural);
            if structural { repair_child(v, i); }
            old
        }
    };
    if structural { p.refresh(); } else { p.len -= 1; }
    old
}
fn get_mut_at<'a, K: Clone, V: Clone>(page: &'a mut Link<K, V>, branches: &[u8], slot: usize) -> &'a mut V {
    match &mut page_mut(page).items {
        PageItems::Leaf(v) => {
            debug_assert!(branches.is_empty());
            &mut v[slot].1
        }
        PageItems::Branch { children: v } => get_mut_at(&mut v.links[usize::from(branches[0])], &branches[1..], slot),
    }
}
// Join two strictly disjoint ordered roots. Only the boundary paths may change.
fn join<K: Ord + Clone, V: Clone>(
    mut left: Link<K, V>,
    mut right: Link<K, V>,
) -> (Link<K, V>, Option<Link<K, V>>) {
    match left.height.cmp(&right.height) {
        Ordering::Equal => {
            if left.width() >= left.min_width() && right.width() >= right.min_width() {
                return (left, Some(right));
            }
            if balance_pair(&mut left, &mut right) {
                (left, None)
            } else {
                (left, Some(right))
            }
        }
        Ordering::Greater => {
            let p = page_mut(&mut left);
            let PageItems::Branch { children: v, .. } = &mut p.items else {
                unreachable!()
            };
            let last = v.links.pop().expect("nonempty branch");
            let (a, b) = join(last, right);
            v.links.push(a);
            let end = v.len();
            let split = b.and_then(|b| bounded_insert(&mut v.links, end, b, FANOUT).map(MapPage::branch));
            v.rebuild();
            p.refresh();
            (left, split)
        }
        Ordering::Less => {
            let p = page_mut(&mut right);
            let PageItems::Branch { children: v, .. } = &mut p.items else {
                unreachable!()
            };
            let first = v.links.remove(0);
            let (a, b) = join(left, first);
            v.links.insert(0, a);
            let split = b.and_then(|b| bounded_insert(&mut v.links, 1, b, FANOUT).map(MapPage::branch));
            v.rebuild();
            p.refresh();
            (right, split)
        }
    }
}
fn with_split<K: Clone, V>(left: Link<K, V>, right: Option<Link<K, V>>) -> Link<K, V> {
    match right {
        None => left,
        Some(right) => {
            let mut v = page_vec(2);
            v.push(left);
            v.push(right);
            MapPage::branch(v)
        }
    }
}

fn stitch<K: Ord + Clone, V: Clone>(mut children: OwnedVec<Link<K, V>>) -> Option<Link<K, V>> {
    if children.len() <= 1 {
        return children.pop();
    }
    let height = children[0].height;
    if children.len() <= FANOUT
        && children
            .iter()
            .all(|p| p.height == height && p.width() >= p.min_width())
    {
        return Some(MapPage::branch(children));
    }
    let mut children = children.into_iter();
    let mut root = children.next()?;
    for child in children {
        let (a, b) = join(root, child);
        root = with_split(a, b);
    }
    Some(root)
}
fn replace_child<K, V>(
    source: &[Link<K, V>],
    output: &mut Option<OwnedVec<Link<K, V>>>,
    i: usize,
    next: Option<Link<K, V>>,
) {
    if output.is_none() && next.as_ref().is_some_and(|p| Arc::ptr_eq(p, &source[i])) {
        return;
    }
    let output = output.get_or_insert_with(|| {
        let mut v = page_vec(source.len());
        v.extend(source[..i].iter().cloned());
        v
    });
    if let Some(next) = next {
        output.push(next);
    }
}
fn patch_page<K: Ord + Clone, V: Clone, D, E>(
    source: Option<&Link<K, V>>,
    changes: &[D],
    key_of: &impl Fn(&D) -> &K,
    resolve: &mut impl FnMut(&K, Option<&V>, &D) -> Result<Option<V>, E>,
) -> Result<Option<Link<K, V>>, E> {
    if changes.is_empty() {
        return Ok(source.cloned());
    }
    if let Some(source) = source {
        if let PageItems::Branch { children, .. } = &source.items {
            let mut output = None;
            let mut offset = 0;
            for (i, child) in children.iter().enumerate() {
                let end = if i + 1 == children.len() {
                    changes.len()
                } else {
                    offset + changes[offset..].partition_point(|d| key_of(d) <= &children.bounds[i])
                };
                let next = patch_page(Some(child), &changes[offset..end], key_of, resolve)?;
                replace_child(children, &mut output, i, next);
                offset = end;
            }
            return Ok(match output {
                None => Some(source.clone()),
                Some(children) => stitch(children),
            });
        }
    }
    let entries = match source.map(|p| &p.items) {
        Some(PageItems::Leaf(v)) => v.as_slice(),
        None => &[],
        _ => unreachable!(),
    };
    let mut output = None;
    let mut pos = 0;
    for d in changes {
        let key = key_of(d);
        let i = pos + entries[pos..].partition_point(|(k, _)| k < key);
        let old = entries.get(i).filter(|(k, _)| k == key);
        let new = resolve(key, old.map(|(_, v)| v), d)?;
        if old.is_none() && new.is_none() {
            continue;
        }
        let output = output.get_or_insert_with(|| page_vec(entries.len().max(1)));
        diagnostics::map_values_copied(i - pos);
        output.extend(entries[pos..i].iter().cloned());
        if let Some(new) = new {
            output.push((old.map_or(key, |(k, _)| k).clone(), new));
        }
        pos = i + usize::from(old.is_some());
    }
    let Some(mut output) = output else {
        return Ok(source.cloned());
    };
    diagnostics::map_values_copied(entries.len() - pos);
    output.extend(entries[pos..].iter().cloned());
    let n = output.len();
    Ok(if n == 0 {
        None
    } else if n <= leaf_capacity::<K, V>() {
        if output.capacity() > leaf_capacity::<K, V>() {
            output.shrink_to_fit();
        }
        Some(MapPage::leaf(output))
    } else {
        build_root(output.into_iter(), n)
    })
}
// An insertion/update-only batch never reduces a page's cardinality. Pack
// each affected leaf into balanced same-height siblings, then pack each
// affected parent once. Untouched child roots remain shared. Unlike the
// general delete-capable patch, no cross-height stitching is necessary.
enum UpsertPages1064<K, V> {
    One(Link<K, V>),
    Many(Vec<Link<K, V>, cfmd_allocator::MetadataAllocation>),
}
impl<K, V> UpsertPages1064<K, V> {
    fn append_to<A: std::alloc::Allocator>(self, output: &mut Vec<Link<K, V>, A>) {
        match self {
            Self::One(page) => output.push(page),
            Self::Many(pages) => output.extend(pages),
        }
    }
}
fn pack_upsert_pages1064<K, V>(
    len: usize, capacity: usize, mut build: impl FnMut(usize) -> Link<K, V>,
) -> UpsertPages1064<K, V> {
    debug_assert!(len > 0);
    let count = len.div_ceil(capacity);
    if count == 1 { return UpsertPages1064::One(build(len)); }
    let mut pages = Vec::with_capacity_in(count, cfmd_allocator::MetadataAllocation);
    for i in 0..count {
        pages.push(build(len / count + usize::from(i < len % count)));
    }
    UpsertPages1064::Many(pages)
}
fn pack_upsert_branches1064<K: Clone, V>(
    children: Vec<Link<K, V>, cfmd_allocator::MetadataAllocation>,
) -> UpsertPages1064<K, V> {
    let len = children.len();
    let mut iter = children.into_iter();
    pack_upsert_pages1064(len, FANOUT, |n| {
        let mut out = page_vec(n);
        out.extend(iter.by_ref().take(n));
        debug_assert_eq!(out.len(), n);
        MapPage::branch(out)
    })
}
fn upsert_page1064<K: Ord + Clone, V: Clone, D>(
    source: &Link<K, V>, changes: &[(K, D)],
    resolve: &mut impl FnMut(&K, Option<&V>, &D) -> V,
) -> UpsertPages1064<K, V> {
    if changes.is_empty() { return UpsertPages1064::One(source.clone()); }
    match &source.items {
        PageItems::Leaf(entries) => {
            if let [(key, delta)] = changes {
                let found = entries.binary_search_by(|(k, _)| k.cmp(key));
                let index = match found { Ok(i) | Err(i) => i };
                let consumed = usize::from(found.is_ok());
                let len = entries.len() + 1 - consumed;
                let capacity = leaf_capacity::<K, V>();
                if len <= capacity {
                    let mut out = page_vec(len);
                    out.extend(entries[..index].iter().cloned());
                    if consumed == 1 {
                        let (k, v) = &entries[index];
                        out.push((k.clone(), resolve(k, Some(v), delta)));
                    } else {
                        out.push((key.clone(), resolve(key, None, delta)));
                    }
                    out.extend(entries[index + consumed..].iter().cloned());
                    return UpsertPages1064::One(MapPage::leaf(out));
                }
            }
            // Count exact additions before allocating the final page backing.
            // At most one old leaf is visited; changes are already sorted.
            let mut old = 0;
            let mut added = 0;
            for (key, _) in changes {
                while old < entries.len() && entries[old].0 < *key { old += 1; }
                if old == entries.len() || entries[old].0 != *key { added += 1; }
            }
            let len = entries.len() + added;
            let mut old = 0;
            let mut change = 0;
            let mut merged = std::iter::from_fn(|| {
                match (entries.get(old), changes.get(change)) {
                    (Some((k, v)), Some((next, delta))) => match k.cmp(next) {
                        Ordering::Less => { old += 1; Some((k.clone(), v.clone())) }
                        Ordering::Equal => { old += 1; change += 1; Some((k.clone(), resolve(k, Some(v), delta))) }
                        Ordering::Greater => { change += 1; Some((next.clone(), resolve(next, None, delta))) }
                    },
                    (Some((k, v)), None) => { old += 1; Some((k.clone(), v.clone())) }
                    (None, Some((key, delta))) => { change += 1; Some((key.clone(), resolve(key, None, delta))) }
                    (None, None) => None,
                }
            });
            let pages = pack_upsert_pages1064(len, leaf_capacity::<K, V>(), |n| {
                let mut out = page_vec(n);
                out.extend(merged.by_ref().take(n));
                debug_assert_eq!(out.len(), n);
                MapPage::leaf(out)
            });
            debug_assert_eq!(old, entries.len());
            debug_assert_eq!(change, changes.len());
            pages
        }
        PageItems::Branch { children } => {
            // Route only changed spans and publish the final child array
            // directly when no split is necessary.
            let mut output = page_vec(children.len());
            let mut offset = 0;
            let mut copied = 0;
            while offset < changes.len() {
                let i = copied + child_index(&children.bounds[copied..], &changes[offset].0);
                output.extend(children[copied..i].iter().cloned());
                let child = &children[i];
                let end = if i + 1 == children.len() { changes.len() } else {
                    let boundary = &children.bounds[i];
                    offset + changes[offset..].partition_point(|(key, _)| key <= boundary)
                };
                debug_assert!(end > offset);
                upsert_page1064(child, &changes[offset..end], resolve).append_to(&mut output);
                offset = end;
                copied = i + 1;
            }
            output.extend(children[copied..].iter().cloned());
            let len = output.len();
            if len <= FANOUT {
                if output.capacity() > FANOUT { output.shrink_to_fit(); }
                return UpsertPages1064::One(MapPage::branch_owned(Branch::with_previous(output, children)));
            }
            let mut iter = output.into_iter();
            pack_upsert_pages1064(len, FANOUT, |n| {
                let mut out = page_vec(n);
                out.extend(iter.by_ref().take(n));
                debug_assert_eq!(out.len(), n);
                MapPage::branch(out)
            })
        }
    }
}

// Consuming sorted upsert: retain unique page storage unless a split is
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
            if links.len()<=cap { if links.capacity()>cap {links.shrink_to_fit();} *children=Branch::new(links);page.refresh();return None; }
            let len=links.len();let count=len.div_ceil(cap);let mut it=links.into_iter();
            let first=len/count+usize::from(len%count>0);
            let mut out=page_vec(first);out.extend(it.by_ref().take(first));*children=Branch::new(out);
            let mut more=Vec::with_capacity_in(count-1,cfmd_allocator::MetadataAllocation);
            for i in 1..count{let n=len/count+usize::from(i<len%count);let mut out=page_vec(n);out.extend(it.by_ref().take(n));more.push(MapPage::branch(out));}
            page.refresh();Some(more)
        }
    }
}
fn retain_page<K: Ord + Clone, V: Clone>(
    source: &Link<K, V>,
    keep: &mut impl FnMut(&K, &V) -> bool,
) -> Option<Link<K, V>> {
    match &source.items {
        PageItems::Leaf(v) => {
            let mut bits = 0u32;
            for (i, (k, value)) in v.iter().enumerate() {
                if keep(k, value) {
                    bits |= 1u32 << i;
                }
            }
            let n = bits.count_ones() as usize;
            if n == v.len() {
                return Some(source.clone());
            }
            if n == 0 {
                return None;
            }
            let mut output = page_vec(n);
            diagnostics::map_values_copied(n);
            output.extend(
                v.iter()
                    .enumerate()
                    .filter(|(i, _)| bits & (1u32 << i) != 0)
                    .map(|(_, e)| e.clone()),
            );
            Some(MapPage::leaf(output))
        }
        PageItems::Branch { children, .. } => {
            let mut output = None;
            for (i, child) in children.iter().enumerate() {
                let next = retain_page(child, keep);
                replace_child(children, &mut output, i, next);
            }
            match output {
                None => Some(source.clone()),
                Some(children) => stitch(children),
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct PersistentOrdMap<K, V> {
    pub(super) root: Option<Link<K, V>>,
    len: usize,
}
#[derive(Debug)]
pub struct PersistentOrdMapStorageProbe<K, V> {
    nodes: OwnedVec<Weak<MapPage<K, V>>>,
}
impl<K, V> PersistentOrdMapStorageProbe<K, V> {
    pub fn total_nodes(&self) -> usize {
        self.nodes.len()
    }
    pub fn live_nodes(&self) -> usize {
        self.nodes.iter().filter(|n| n.strong_count() != 0).count()
    }
    pub fn is_fully_reclaimed(&self) -> bool {
        self.live_nodes() == 0
    }
}
impl<K, V> Default for PersistentOrdMap<K, V> {
    fn default() -> Self {
        Self { root: None, len: 0 }
    }
}
fn walk<K, V>(page: &Link<K, V>, f: &mut impl FnMut(&Link<K, V>)) {
    f(page);
    if let PageItems::Branch { children: v, .. } = &page.items {
        for child in v.iter() {
            walk(child, f);
        }
    }
}
impl<K: Ord + Clone, V: Clone> PersistentOrdMap<K, V> {
    pub fn from_sorted_unique(entries: Vec<(K, V)>) -> Option<Self> {
        Self::from_sorted_unique_owned(entries)
    }
    pub fn from_sorted_unique_owned(entries: Vec<(K, V)>) -> Option<Self> {
        if entries.windows(2).any(|p| p[0].0 >= p[1].0) {
            return None;
        }
        let len = entries.len();
        if len > 0
            && len <= leaf_capacity::<K, V>()
            && entries.capacity() <= leaf_capacity::<K, V>()
        {
            return Some(Self {
                root: Some(MapPage::leaf(PersistentAllocation::adopt(entries))),
                len,
            });
        }
        Some(Self {
            root: build_root(entries.into_iter(), len),
            len,
        })
    }
    /// Builds persistent pages directly from caller-owned staging.
    pub fn from_sorted_unique_in1059<A: std::alloc::Allocator>(entries: Vec<(K,V), A>) -> Option<Self> {
        if entries.windows(2).any(|p| p[0].0 >= p[1].0) { return None; }
        let len = entries.len();
        Some(Self { root: build_root(entries.into_iter(), len), len })
    }

    /// Publish an exact sorted stream without staging a second array of entries.
    /// Both declared length and global strict key order are verified.
    pub fn from_sorted_unique_stream1079(mut entries: impl Iterator<Item = (K,V)>, len: usize) -> Option<Self> {
        let root = if len == 0 { None } else {
            let mut max = leaf_capacity::<K,V>();
            let mut height = 1;
            while max < len { max = max.checked_mul(FANOUT)?; height += 1; }
            Some(build_checked(&mut entries, len, height, max)?)
        };
        if entries.next().is_some() { return None; }
        Some(Self { root, len })
    }

    /// Exact sorted unique upserts, without deletions or cross-height joins.
    /// Each touched page is produced once; unchanged roots remain shared.
    /// Reject noncanonical batches before invoking the resolver.
    pub fn upsert_sorted_by1064<D>(
        &mut self, changes: &[(K, D)],
        mut resolve: impl FnMut(&K, Option<&V>, &D) -> V,
    ) -> bool {
        if changes.windows(2).any(|p| p[0].0 >= p[1].0)
            || self.len.checked_add(changes.len()).is_none() { return false; }
        if changes.is_empty() { return true; }
        let root = match self.root.as_ref() {
            None => build_root(changes.iter().map(|(k, d)| (k.clone(), resolve(k, None, d))), changes.len()).unwrap(),
            Some(source) => {
                let mut pages = upsert_page1064(source, changes, &mut resolve);
                loop {
                    match pages {
                        UpsertPages1064::One(root) => break root,
                        UpsertPages1064::Many(children) => pages = pack_upsert_branches1064(children),
                    }
                }
            }
        };
        self.len = root.len;
        self.root = Some(root);
        true
    }

    /// Consumes the candidate; invalid batches are rejected before callbacks.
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

    pub fn patch_sorted_unique_owned(&mut self, changes: &[(K, Option<V>)]) -> bool {
        self.try_patch_sorted_by(changes, |_, _, v| {
            Ok::<_, std::convert::Infallible>(v.clone())
        })
        .unwrap()
    }
    /// Resolve against one immutable source root and publish only after every edit succeeds.
    pub fn try_patch_sorted_by<D, E>(
        &mut self,
        changes: &[(K, D)],
        mut resolve: impl FnMut(&K, Option<&V>, &D) -> Result<Option<V>, E>,
    ) -> Result<bool, E> {
        self.try_patch_by(
            changes,
            |item| &item.0,
            |k, old, item| resolve(k, old, &item.1),
        )
    }
    fn try_patch_by<D, E>(
        &mut self,
        changes: &[D],
        key_of: impl Fn(&D) -> &K,
        mut resolve: impl FnMut(&K, Option<&V>, &D) -> Result<Option<V>, E>,
    ) -> Result<bool, E> {
        if changes.windows(2).any(|p| key_of(&p[0]) >= key_of(&p[1])) {
            return Ok(false);
        }
        let root = patch_page(self.root.as_ref(), changes, &key_of, &mut resolve)?;
        self.len = root.as_ref().map_or(0, |p| p.len);
        self.root = root;
        Ok(true)
    }
    pub fn append_disjoint_sorted_suffix(&mut self, suffix: Vec<(K, V)>) -> bool {
        self.append_disjoint_sorted_suffix_in1059(suffix)
    }
    pub fn append_disjoint_sorted_suffix_in1059<A: std::alloc::Allocator>(&mut self, suffix: Vec<(K, V), A>) -> bool {
        if suffix.is_empty() {
            return true;
        }
        if suffix.windows(2).any(|p| p[0].0 >= p[1].0)
            || self
                .root
                .as_ref()
                .is_some_and(|p| p.last_key() >= &suffix[0].0)
        {
            return false;
        }
        let n = suffix.len();
        self.append_validated(suffix.into_iter(), n)
    }
    fn append_validated(&mut self, mut suffix: impl Iterator<Item = (K, V)>, n: usize) -> bool {
        let Some(len) = self.len.checked_add(n) else {
            return false;
        };
        if n == 0 {
            return true;
        }
        if n == 1 {
            let (k, v) = suffix.next().unwrap();
            self.insert(k, v);
            return true;
        }
        let right = build_root(suffix, n).unwrap();
        self.root = Some(match self.root.clone() {
            None => right,
            Some(left) => {
                let (a, b) = join(left, right);
                with_split(a, b)
            }
        });
        self.len = len;
        true
    }
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        self.insert_internal1085(key, value, true)
    }
    /// Consuming edit: no extra speculative root is required for unwind
    /// safety because the edited map cannot survive an unwinding edit.
    /// Other published clones remain isolated by the normal per-page COW.
    pub fn into_insert1085(mut self, key: K, value: V) -> (Self, Option<V>) {
        let previous = self.insert_internal1085(key, value, false);
        (self, previous)
    }
    fn insert_internal1085(&mut self, key: K, value: V, stage: bool) -> Option<V> {
        diagnostics::map_insert_call();
        let Some(root) = self.root.as_mut() else {
            let mut v = page_vec(1);
            v.push((key, value));
            self.root = Some(MapPage::leaf(v));
            self.len = 1;
            return None;
        };
        let route = search_path(root, &key);
        let structural = route.insert_changes_boundary();
        let old = if structural && stage {
            // Structural changes can clone new separators after the leaf edit.
            // Publish only once the complete staged root is coherent.
            let mut staged = root.clone();
            let (old, split) = insert_at(&mut staged, route.branches(), route.slot, route.present, true, key, value);
            *root = with_split(staged, split);
            old
        } else {
            let (old, split) = insert_at(root, route.branches(), route.slot, route.present, structural, key, value);
            if let Some(split) = split {
                *root = with_split(root.clone(), Some(split));
            }
            old
        };
        if old.is_none() {
            self.len += 1;
        }
        old
    }
    pub fn remove(&mut self, key: &K) -> Option<V> {
        self.remove_internal1085(key, true)
    }
    /// Consuming removal shares unaffected pages but does not create a
    /// second temporary root solely to restore the consumed map on panic.
    pub fn into_remove1085(mut self, key: &K) -> (Self, Option<V>) {
        let previous = self.remove_internal1085(key, false);
        (self, previous)
    }
    fn remove_internal1085(&mut self, key: &K, stage: bool) -> Option<V> {
        diagnostics::map_remove_call();
        let root = self.root.as_mut()?;
        let route = search_path(root, key);
        if !route.present { return None; }
        let structural = route.remove_changes_boundary();
        let old = if structural && stage {
            // Both separator and sibling COW clones may panic. The original
            // root remains authoritative until the staged edit succeeds.
            let mut staged = root.clone();
            let old = remove_at(&mut staged, route.branches(), route.slot, true);
            *root = staged;
            old
        } else {
            remove_at(root, route.branches(), route.slot, structural)
        };
        self.len -= 1;
        if self.len == 0 {
            self.root = None;
        } else {
            while let Some(root) = self.root.as_ref() {
                if let PageItems::Branch { children: v, .. } = &root.items {
                    if v.len() == 1 {
                        self.root = Some(v[0].clone());
                        continue;
                    }
                }
                break;
            }
        }
        Some(old)
    }
    pub fn retain(&mut self, mut keep: impl FnMut(&K, &V) -> bool) {
        diagnostics::map_retain_call();
        let Some(root) = &self.root else {
            return;
        };
        let next = retain_page(root, &mut keep);
        self.len = next.as_ref().map_or(0, |p| p.len);
        self.root = next;
    }
    pub fn get<Q: Ord + ?Sized>(&self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
    {
        self.get_key_value(key).map(|(_, v)| v)
    }
    pub fn get_key_value<Q: Ord + ?Sized>(&self, key: &Q) -> Option<(&K, &V)>
    where
        K: Borrow<Q>,
    {
        lookup(self.root.as_deref()?, key)
    }
    pub fn get_mut<Q: Ord + ?Sized>(&mut self, key: &Q) -> Option<&mut V>
    where K: Borrow<Q> {
        let root = self.root.as_mut()?;
        let route = search_path(root, key);
        if !route.present { return None; }
        Some(get_mut_at(root, route.branches(), route.slot))
    }
    pub fn contains_key<Q: Ord + ?Sized>(&self, key: &Q) -> bool
    where
        K: Borrow<Q>,
    {
        self.get(key).is_some()
    }
    pub fn rank_of(&self, key: &K) -> Option<usize> {
        let (r, present) = rank_position(self.root.as_deref()?, key);
        present.then_some(r)
    }
    pub fn rank_before(&self, key: &K) -> usize {
        self.root.as_deref().map_or(0, |p| rank_position(p, key).0)
    }
    pub fn key_at_rank(&self, rank: usize) -> Option<&K> {
        self.root.as_deref()?.entry_at_rank(rank).map(|(k, _)| k)
    }
    pub fn predecessor(&self, key: &K) -> Option<(&K, &V)> {
        self.root
            .as_deref()?
            .entry_at_rank(self.rank_before(key).checked_sub(1)?)
    }
    pub fn successor(&self, key: &K) -> Option<(&K, &V)> {
        let p = self.root.as_deref()?;
        let (r, present) = rank_position(p, key);
        p.entry_at_rank(r + usize::from(present))
    }
    pub const fn len(&self) -> usize {
        self.len
    }
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }
    /// Reachable page-header and backing-capacity estimate, excluding nested K/V heap ownership.
    pub fn estimated_heap_bytes(&self) -> usize {
        self.root.as_ref().map_or(0, |p| p.heap_bytes)
    }
    pub fn iter(&self) -> PersistentOrdMapIter<'_, K, V> {
        PersistentOrdMapIter::new(self.root.as_deref(), self.len)
    }
    pub fn keys(&self) -> impl DoubleEndedIterator<Item = &K> {
        self.iter().map(|(k, _)| k)
    }
    pub fn values(&self) -> impl DoubleEndedIterator<Item = &V> {
        self.iter().map(|(_, v)| v)
    }
    pub fn shares_root_with(&self, other: &Self) -> bool {
        match (&self.root, &other.root) {
            (None, None) => true,
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            _ => false,
        }
    }
    /// Number of reachable immutable pages (not individual entries).
    pub fn structural_node_count(&self) -> usize {
        self.root.as_ref().map_or(0, |p| p.pages)
    }
    pub fn shared_structural_node_count_with(&self, other: &Self) -> usize {
        let mut ids = page_vec(self.structural_node_count());
        if let Some(p) = &self.root {
            walk(p, &mut |p| ids.push(Arc::as_ptr(p)));
        }
        ids.sort_unstable();
        let mut n = 0;
        if let Some(p) = &other.root {
            walk(p, &mut |p| {
                n += usize::from(ids.binary_search(&Arc::as_ptr(p)).is_ok())
            });
        }
        n
    }
    pub fn unique_storage_probe_against(&self, other: &Self) -> PersistentOrdMapStorageProbe<K, V> {
        let mut ids = page_vec(other.structural_node_count());
        if let Some(p) = &other.root {
            walk(p, &mut |p| ids.push(Arc::as_ptr(p)));
        }
        ids.sort_unstable();
        let mut nodes = page_vec(0);
        if let Some(p) = &self.root {
            walk(p, &mut |p| {
                if ids.binary_search(&Arc::as_ptr(p)).is_err() {
                    nodes.push(Arc::downgrade(p));
                }
            });
        }
        PersistentOrdMapStorageProbe { nodes }
    }
}

// A bounded stack cursor exposes entire subtrees before descending. The diff
// can discard pointer-identical pages even across different branch partitions.
struct Cursor<'a, K, V, const REVERSE: bool> {
    path: [Option<(&'a MapPage<K, V>, usize)>; MAX_DEPTH],
    depth: usize,
    page: Option<&'a MapPage<K, V>>,
    index: usize,
}
impl<'a, K, V, const R: bool> Cursor<'a, K, V, R> {
    fn new(root: Option<&'a MapPage<K, V>>) -> Self {
        let mut c = Self {
            path: [None; MAX_DEPTH],
            depth: 0,
            page: None,
            index: 0,
        };
        c.set(root);
        c
    }
    fn set(&mut self, page: Option<&'a MapPage<K, V>>) {
        self.page = page;
        self.index = if R {
            page.map_or(0, |p| p.width() - 1)
        } else {
            0
        };
    }
    fn descend(&mut self) {
        let p = self.page.unwrap();
        let PageItems::Branch { children: v, .. } = &p.items else {
            return;
        };
        let i = self.index;
        self.path[self.depth] = Some((p, i));
        self.depth += 1;
        self.set(Some(&v[i]));
    }
    fn next_page(&mut self) {
        while self.depth > 0 {
            self.depth -= 1;
            let (p, i) = self.path[self.depth].take().unwrap();
            let PageItems::Branch { children: v, .. } = &p.items else {
                unreachable!()
            };
            let next = if R {
                i.checked_sub(1)
            } else {
                (i + 1 < v.len()).then_some(i + 1)
            };
            if let Some(i) = next {
                self.path[self.depth] = Some((p, i));
                self.depth += 1;
                self.set(Some(&v[i]));
                return;
            }
        }
        self.set(None);
    }
    fn entry(&mut self) -> Option<(&'a K, &'a V)> {
        loop {
            let p = self.page?;
            match &p.items {
                PageItems::Leaf(v) => {
                    let (k, v) = &v[self.index];
                    return Some((k, v));
                }
                PageItems::Branch { .. } => self.descend(),
            }
        }
    }
    fn advance(&mut self) {
        let p = self.page.unwrap();
        if R {
            if self.index > 0 {
                self.index -= 1;
                return;
            }
        } else if self.index + 1 < p.width() {
            self.index += 1;
            return;
        }
        self.next_page();
    }
}
impl<'a, K, V> Cursor<'a, K, V, false> {
    fn first_key(&self) -> Option<&'a K> {
        let p = self.page?;
        Some(match &p.items {
            PageItems::Leaf(v) => &v[self.index].0,
            PageItems::Branch { .. } => &p.first().0,
        })
    }
}
impl<K: Ord + Clone, V: Clone + PartialEq> PersistentOrdMap<K, V> {
    pub fn visit_exact_changes(
        &self,
        other: &Self,
        mut visit: impl FnMut(&K, Option<&V>, Option<&V>),
    ) {
        let _ = self.try_visit_exact_changes(other, |key, before, after| {
            visit(key, before, after);
            std::ops::ControlFlow::Continue(())
        });
    }

    fn try_visit_exact_changes(
        &self,
        other: &Self,
        mut visit: impl FnMut(&K, Option<&V>, Option<&V>) -> std::ops::ControlFlow<()>,
    ) -> std::ops::ControlFlow<()> {
        let mut a = Cursor::<K, V, false>::new(self.root.as_deref());
        let mut b = Cursor::<K, V, false>::new(other.root.as_deref());
        loop {
            match (a.page, b.page) {
                (None, None) => return std::ops::ControlFlow::Continue(()),
                (Some(x), None) => match &x.items {
                    PageItems::Leaf(items) => {
                        for (k, v) in &items[a.index..] { visit(k, Some(v), None)?; }
                        a.next_page();
                    }
                    PageItems::Branch { .. } => a.descend(),
                },
                (None, Some(y)) => match &y.items {
                    PageItems::Leaf(items) => {
                        for (k, v) in &items[b.index..] { visit(k, None, Some(v))?; }
                        b.next_page();
                    }
                    PageItems::Branch { .. } => b.descend(),
                },
                (Some(x), Some(y)) => {
                    if std::ptr::eq(x, y) && a.index == b.index {
                        a.next_page();
                        b.next_page();
                        continue;
                    }
                    if let (PageItems::Leaf(xs), PageItems::Leaf(ys)) = (&x.items, &y.items) {
                        let (mut i, mut j) = (a.index, b.index);
                        while let (Some((k, v)), Some((l, w))) = (xs.get(i), ys.get(j)) {
                            match k.cmp(l) {
                                Ordering::Less => { visit(k, Some(v), None)?; i += 1; }
                                Ordering::Greater => { visit(l, None, Some(w))?; j += 1; }
                                Ordering::Equal => {
                                    if v != w { visit(k, Some(v), Some(w))?; }
                                    i += 1;
                                    j += 1;
                                }
                            }
                        }
                        if i == xs.len() { a.next_page(); } else { a.index = i; }
                        if j == ys.len() { b.next_page(); } else { b.index = j; }
                        continue;
                    }
                    match a.first_key().unwrap().cmp(b.first_key().unwrap()) {
                        Ordering::Less => {
                            if x.height > 1 { a.descend(); }
                            else {
                                let PageItems::Leaf(xs) = &x.items else { unreachable!() };
                                let (k, v) = &xs[a.index];
                                visit(k, Some(v), None)?;
                                a.advance();
                            }
                        }
                        Ordering::Greater => {
                            if y.height > 1 { b.descend(); }
                            else {
                                let PageItems::Leaf(ys) = &y.items else { unreachable!() };
                                let (k, v) = &ys[b.index];
                                visit(k, None, Some(v))?;
                                b.advance();
                            }
                        }
                        Ordering::Equal => {
                            if x.height >= y.height && x.height > 1 { a.descend(); }
                            if y.height >= x.height && y.height > 1 { b.descend(); }
                        }
                    }
                }
            }
        }
    }
}
impl<K: Ord + Clone, V: Clone> FromIterator<(K, V)> for PersistentOrdMap<K, V> {
    fn from_iter<T: IntoIterator<Item = (K, V)>>(iter: T) -> Self {
        let mut map = Self::default();
        for (key, value) in iter {
            map.insert(key, value);
        }
        map
    }
}

impl<K: Ord + Clone + PartialEq, V: Clone + PartialEq> PartialEq for PersistentOrdMap<K, V> {
    fn eq(&self, other: &Self) -> bool {
        if self.len != other.len {
            return false;
        }
        if self.shares_root_with(other) {
            return true;
        }
        self.try_visit_exact_changes(other, |_, _, _| std::ops::ControlFlow::Break(())).is_continue()
    }
}

impl<K: Ord + Clone + Eq, V: Clone + Eq> Eq for PersistentOrdMap<K, V> {}

impl<K: Ord + Clone, V: Clone> std::ops::Index<&K> for PersistentOrdMap<K, V> {
    type Output = V;

    fn index(&self, index: &K) -> &Self::Output {
        self.get(index).expect("persistent map key not found")
    }
}

impl<'a, K: Ord + Clone, V: Clone> IntoIterator for &'a PersistentOrdMap<K, V> {
    type Item = (&'a K, &'a V);
    type IntoIter = PersistentOrdMapIter<'a, K, V>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

#[derive(Debug, Clone)]
pub struct PersistentOrdSet<T> {
    entries: PersistentOrdMap<T, ()>,
}

impl<T> Default for PersistentOrdSet<T> {
    fn default() -> Self {
        Self {
            entries: PersistentOrdMap::default(),
        }
    }
}

impl PersistentOrdSet<u64> {
    pub fn append_disjoint_range1059(&mut self, range: std::ops::Range<u64>) -> bool {
        if range.start > range.end { return false; }
        if range.start == range.end { return true; }
        if self.entries.root.as_ref().is_some_and(|p| *p.last_key() >= range.start) { return false; }
        let Ok(n) = usize::try_from(range.end-range.start) else { return false; };
        self.entries.append_validated(range.map(|v| (v, ())), n)
    }
}

impl<T: Ord + Clone> PersistentOrdSet<T> {
    #[must_use]
    pub fn from_sorted_unique(values: Vec<T>) -> Option<Self> {
        if values.windows(2).any(|p| p[0] >= p[1]) {
            return None;
        }
        let len = values.len();
        Some(Self {
            entries: PersistentOrdMap {
                root: build_root(values.into_iter().map(|v| (v, ())), len),
                len,
            },
        })
    }

    /// Build directly from a borrowed canonical coordinate stream.
    pub fn from_sorted_unique_by1065<D>(values: &[D], key: impl Fn(&D) -> &T) -> Option<Self> {
        if values.windows(2).any(|p| key(&p[0]) >= key(&p[1])) { return None; }
        Some(Self { entries: PersistentOrdMap {
            root: build_root(values.iter().map(|v| (key(v).clone(), ())), values.len()),
            len: values.len(),
        } })
    }

    /// Exact borrowed suffix; final persistent pages own the only copied keys.
    pub fn append_disjoint_sorted_by1065<D>(&mut self, values: &[D], key: impl Fn(&D) -> &T) -> bool {
        if values.is_empty() { return true; }
        if values.windows(2).any(|p| key(&p[0]) >= key(&p[1]))
            || self.entries.root.as_ref().is_some_and(|p| p.last_key() >= key(&values[0])) {
            return false;
        }
        self.entries.append_validated(values.iter().map(|v| (key(v).clone(), ())), values.len())
    }

    pub fn append_disjoint_sorted_suffix(&mut self, values: Vec<T>) -> bool {
        self.append_disjoint_sorted_suffix_in1059(values)
    }
    pub fn append_disjoint_sorted_suffix_in1059<A: std::alloc::Allocator>(&mut self, values: Vec<T,A>) -> bool {
        if values.is_empty() {
            return true;
        }
        if values.windows(2).any(|p| p[0] >= p[1])
            || self
                .entries
                .root
                .as_ref()
                .is_some_and(|p| p.last_key() >= &values[0])
        {
            return false;
        }
        let n = values.len();
        self.entries
            .append_validated(values.into_iter().map(|v| (v, ())), n)
    }

    /// Exact scalar set semantics (remove then insert), with an allocation-free
    /// borrowed bulk suffix when the existing canonical order permits it.
    /// Invalid or interleaved order is ordinary set mutation, not a different
    /// proof authority. Existing snapshots remain immutable.
    pub fn apply_member_delta1063(&mut self, inserted: &[T], removed: &[T]) {
        if !removed.is_empty() && removed.len() == self.len() && removed.iter().eq(self.iter()) {
            *self = Self::default();
        } else {
            for value in removed { self.remove(value); }
        }
        if inserted.is_empty() { return; }
        if let [value] = inserted { self.insert(value.clone()); return; }
        if inserted.windows(2).all(|p| p[0] < p[1])
            && self.entries.root.as_ref().is_none_or(|p| p.last_key() < &inserted[0])
            && self.entries.append_validated(inserted.iter().cloned().map(|v| (v, ())), inserted.len()) {
            return;
        }
        self.extend(inserted.iter().cloned());
    }

    pub fn apply_sorted_membership_by1059<D>(
        &mut self, changes: &[D], key: impl Fn(&D)->&T, present: impl Fn(&D)->bool,
    ) -> bool {
        if changes.windows(2).any(|p| key(&p[0]) >= key(&p[1]))
            || changes.iter().any(|edit| self.contains(key(edit)) == present(edit)) {
            return false;
        }
        for edit in changes {
            if present(edit) { self.insert(key(edit).clone()); }
            else { self.remove(key(edit)); }
        }
        true
    }

    pub fn insert(&mut self, value: T) -> bool {
        self.entries.insert(value, ()).is_none()
    }

    pub fn remove(&mut self, value: &T) -> bool {
        self.entries.remove(value).is_some()
    }

    pub fn remove_sorted_unique(&mut self, values: &[T]) -> bool {
        matches!(
            self.entries.try_patch_by(
                values,
                |v| v,
                |_, old, _| {
                    if old.is_some() {
                        Ok::<_, ()>(None)
                    } else {
                        Err(())
                    }
                }
            ),
            Ok(true)
        )
    }

    pub fn retain(&mut self, mut keep: impl FnMut(&T) -> bool) {
        self.entries.retain(|value, ()| keep(value));
    }

    #[must_use]
    pub fn contains(&self, value: &T) -> bool {
        self.entries.contains_key(value)
    }

    #[must_use]
    pub fn is_subset(&self, other: &Self) -> bool {
        self.len() <= other.len() && self.iter().all(|value| other.contains(value))
    }

    pub fn difference<'a>(&'a self, other: &'a Self) -> impl Iterator<Item = &'a T> {
        self.iter().filter(move |value| !other.contains(value))
    }

    #[must_use]
    pub fn rank_of(&self, value: &T) -> Option<usize> {
        self.entries.rank_of(value)
    }

    #[must_use]
    pub fn rank_before(&self, value: &T) -> usize {
        self.entries.rank_before(value)
    }

    #[must_use]
    pub fn value_at_rank(&self, rank: usize) -> Option<&T> {
        self.entries.key_at_rank(rank)
    }

    #[must_use]
    pub const fn len(&self) -> usize {
        self.entries.len()
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    #[must_use]
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = &T> {
        self.entries.keys()
    }

    #[must_use]
    pub fn estimated_heap_bytes(&self) -> usize {
        self.entries.estimated_heap_bytes()
    }

    #[must_use]
    pub fn shares_root_with(&self, other: &Self) -> bool {
        self.entries.shares_root_with(&other.entries)
    }

    #[must_use]
    pub fn structural_node_count(&self) -> usize {
        self.entries.structural_node_count()
    }

    #[must_use]
    pub fn shared_structural_node_count_with(&self, other: &Self) -> usize {
        self.entries
            .shared_structural_node_count_with(&other.entries)
    }

    /// Visits exact membership changes while preserving persistent subtree
    /// identity as the unchanged proof. `source_present`/`target_present`
    /// distinguish insertion and removal without materializing either set.
    pub fn visit_exact_changes(&self, other: &Self, mut visit: impl FnMut(&T, bool, bool)) {
        self.entries
            .visit_exact_changes(&other.entries, |value, source, target| {
                visit(value, source.is_some(), target.is_some());
            });
    }

    #[must_use]
    pub fn unique_storage_probe_against(
        &self,
        other: &Self,
    ) -> PersistentOrdMapStorageProbe<T, ()> {
        self.entries.unique_storage_probe_against(&other.entries)
    }
}

impl<T: Ord + Clone + PartialEq> PartialEq for PersistentOrdSet<T> {
    fn eq(&self, other: &Self) -> bool {
        self.entries == other.entries
    }
}

impl<T: Ord + Clone + Eq> Eq for PersistentOrdSet<T> {}

impl<T: Ord + Clone> FromIterator<T> for PersistentOrdSet<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut set = Self::default();
        for value in iter {
            set.insert(value);
        }
        set
    }
}

impl<T: Ord + Clone> Extend<T> for PersistentOrdSet<T> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        for value in iter {
            self.insert(value);
        }
    }
}

impl<'a, T: Ord + Clone> IntoIterator for &'a PersistentOrdSet<T> {
    type Item = &'a T;
    type IntoIter = std::iter::Map<PersistentOrdMapIter<'a, T, ()>, fn((&'a T, &'a ())) -> &'a T>;

    fn into_iter(self) -> Self::IntoIter {
        fn key_only<'a, T>((key, ()): (&'a T, &'a ())) -> &'a T {
            key
        }
        self.entries.iter().map(key_only::<T>)
    }
}

pub struct PersistentOrdMapIter<'a, K, V> {
    front: Cursor<'a, K, V, false>,
    back: Cursor<'a, K, V, true>,
    remaining: usize,
}
impl<'a, K, V> PersistentOrdMapIter<'a, K, V> {
    fn new(root: Option<&'a MapPage<K, V>>, remaining: usize) -> Self {
        Self {
            front: Cursor::new(root),
            back: Cursor::new(root),
            remaining,
        }
    }
}
impl<'a, K, V> Iterator for PersistentOrdMapIter<'a, K, V> {
    type Item = (&'a K, &'a V);
    fn next(&mut self) -> Option<Self::Item> {
        if self.remaining == 0 {
            return None;
        }
        let item = self.front.entry()?;
        self.front.advance();
        self.remaining -= 1;
        Some(item)
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}
impl<K, V> DoubleEndedIterator for PersistentOrdMapIter<'_, K, V> {
    fn next_back(&mut self) -> Option<Self::Item> {
        if self.remaining == 0 {
            return None;
        }
        let item = self.back.entry()?;
        self.back.advance();
        self.remaining -= 1;
        Some(item)
    }
}
impl<K, V> ExactSizeIterator for PersistentOrdMapIter<'_, K, V> {}

#[cfg(test)]
mod sparse_batch_proofs {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn cont1064_sorted_upsert_preserves_exact_order_and_balanced_pages() {
        for n in [0, 1, 15, 31, 32, 63, 513, 4096] {
            let initial: Vec<_> = (0..n).map(|k| (k * 4, k)).collect();
            let mut tree = PersistentOrdMap::from_sorted_unique_owned(initial.clone()).unwrap();
            let mut oracle = initial.into_iter().collect::<BTreeMap<_, _>>();
            for width in [1, 3, 32, 127, 512, 4096] {
                for mode in 0..3 {
                    let before = tree.clone();
                    let old_oracle = oracle.clone();
                    let changes: Vec<_> = (0..width).map(|i| {
                        let key = match mode { 0 => i * 3 - 31, 1 => i * 4, _ => n * 4 + i };
                        (key, i + width)
                    }).collect();
                    for &(k, d) in &changes { *oracle.entry(k).or_default() += d; }
                    assert!(tree.upsert_sorted_by1064(&changes, |_, old, delta| old.copied().unwrap_or(0) + delta));
                    assert_eq!(tree.iter().map(|(&k,&v)| (k,v)).collect::<BTreeMap<_,_>>(), oracle);
                    assert_eq!(before.iter().map(|(&k,&v)| (k,v)).collect::<BTreeMap<_,_>>(), old_oracle);
                    assert_page_tree(tree.root.as_ref());
                    for (rank, (&key, value)) in oracle.iter().enumerate() {
                        assert_eq!(tree.rank_of(&key), Some(rank));
                        assert_eq!(tree.key_at_rank(rank), Some(&key));
                        assert_eq!(tree.get(&key), Some(value));
                    }
                }
            }
            let before = tree.clone();
            assert!(!tree.upsert_sorted_by1064(&[(1,1),(1,2)], |_,_,_| panic!("duplicate resolved")));
            assert!(!tree.upsert_sorted_by1064(&[(2,1),(1,2)], |_,_,_| panic!("unordered resolved")));
            assert_eq!(tree, before);
        }
    }

    #[test]
    fn cont1076_sparse_upsert_routes_only_changed_ranges_and_preserves_old_root() {
        for n in [33, 513, 4096, 16384] {
            let original = (0..n).map(|i| (i * 4_i32, i)).collect::<Vec<_>>();
            let before = PersistentOrdMap::from_sorted_unique_owned(original.clone()).unwrap();
            for changes in [vec![(-1, -1)], vec![(0, 5)], vec![(n * 4, 5)],
                vec![(-1, 1), (n * 2, 2), (n * 4 + 1, 3)],
                (0..n / 2).map(|i| (i * 5, i + 1)).collect()] {
                let mut tree = before.clone();
                let mut expected = original.iter().copied().collect::<BTreeMap<_, _>>();
                let mut resolved = Vec::new();
                assert!(tree.upsert_sorted_by1064(&changes, |key, old, delta| {
                    assert_eq!(old, expected.get(key));
                    let v = old.copied().unwrap_or(0) + delta;
                    expected.insert(*key, v);
                    resolved.push(*key);
                    v
                }));
                assert_eq!(resolved, changes.iter().map(|(key, _)| *key).collect::<Vec<_>>());
                assert_eq!(tree.iter().map(|(&k,&v)| (k,v)).collect::<BTreeMap<_, _>>(), expected);
                assert_eq!(before.iter().map(|(&k,&v)| (k,v)).collect::<Vec<_>>(), original);
                assert_page_tree(tree.root.as_ref());
            }
        }
    }

    #[test]
    fn cont50_monotone_suffix_join_preserves_rank_page_tree_and_snapshots() {
        for n in [0, 1, 2, 31, 32, 255, 1024, 8192] {
            for k in [0, 1, 2, 3, 17, 64, 257] {
                let old: Vec<_> = (0..n).map(|x| (x as i32, x as i32 * 2)).collect();
                let mut actual = PersistentOrdMap::from_sorted_unique_owned(old.clone()).unwrap();
                let snapshot = actual.clone();
                let suffix = (n..n + k).map(|x| (x as i32, x as i32 * 2)).collect();
                assert!(actual.append_disjoint_sorted_suffix(suffix));
                assert_eq!(actual.len(), n + k);
                assert_eq!(
                    actual.iter().map(|(&k, &v)| (k, v)).collect::<Vec<_>>(),
                    (0..n + k)
                        .map(|x| (x as i32, x as i32 * 2))
                        .collect::<Vec<_>>()
                );
                assert_eq!(
                    snapshot.iter().map(|(&k, &v)| (k, v)).collect::<Vec<_>>(),
                    old
                );
                for i in [0, n / 2, n.saturating_sub(1), n, n + k.saturating_sub(1)] {
                    if i < n + k {
                        assert_eq!(actual.rank_of(&(i as i32)), Some(i));
                    }
                }
                assert_page_tree(actual.root.as_ref());
                if n + k > 0 {
                    assert!(!actual.append_disjoint_sorted_suffix(vec![((n + k - 1) as i32, 1)]));
                }
                assert!(!actual.append_disjoint_sorted_suffix(vec![
                    ((n + k + 1) as i32, 1),
                    ((n + k) as i32, 1)
                ]));
                assert_page_tree(actual.root.as_ref());
            }
        }
    }

    fn assert_page_tree(node: Option<&Link<i32, i32>>) -> (usize, u16) {
        fn check(node: &MapPage<i32, i32>, root: bool) -> (usize, u16) {
            assert!(node.width() > 0 && node.width() <= node.capacity());
            if !root {
                assert!(node.width() >= node.min_width(), "underfilled {:?}", node);
            }
            match &node.items {
                PageItems::Leaf(v) => {
                    assert_eq!(node.height, 1);
                    assert!(v.windows(2).all(|p| p[0].0 < p[1].0));
                    assert_eq!(node.len, v.len());
                    assert_eq!(node.pages, 1);
                    assert!(v.capacity() <= 2 * node.capacity());
                    assert_eq!(node.heap_bytes, MapPage::<i32,i32>::header_bytes() + v.capacity() * std::mem::size_of::<(i32,i32)>());
                }
                PageItems::Branch { children: v, .. } => {
                    assert!(!root || v.len() >= 2);
                    let mut len = 0;
                    assert_eq!(v.bounds.len(), v.len());
                    for (i, child) in v.iter().enumerate() {
                        let (n, h) = check(child, false);
                        let mut last = child.as_ref();
                        loop {
                            match &last.items {
                                PageItems::Leaf(entries) => { assert_eq!(&v.bounds[i], &entries.last().unwrap().0); break; }
                                PageItems::Branch { children } => last = children.last().unwrap(),
                            }
                        }
                        len += n;
                        assert_eq!(h + 1, node.height);
                    }
                    assert_eq!(len, node.len);
                    assert_eq!(node.pages, 1 + v.iter().map(|p| p.pages).sum::<usize>());
                    assert_eq!(node.heap_bytes, MapPage::<i32,i32>::header_bytes() + v.bytes() + v.iter().map(|p| p.heap_bytes).sum::<usize>());
                    assert!(v.links.capacity() <= node.capacity());
                    assert!(v.windows(2).all(|p| p[0].last_key() < &p[1].first().0));
                }
            }
            (node.len, node.height)
        }
        node.map_or((0, 0), |p| check(p, true))
    }

    #[test]
    fn cont1085_consumed_batch_randomized_splits_and_pins() {
        let mut m=PersistentOrdMap::<i32,i32>::default();let mut truth=BTreeMap::new();let mut pinned=Vec::new();let mut seed=1085u64;
        for r in 0..1000i32 {
            let count=match r%9{0=>4096,1=>1,2=>64,3=>512,_=>17};
            let mut edits=BTreeMap::new();
            for _ in 0..count{seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);edits.insert(((seed>>32)%65536) as i32,r);}
            if r%79==0{pinned.push((m.clone(),truth.clone()));}
            let edits:Vec<_>=edits.into_iter().collect();
            for (k,d) in &edits{*truth.entry(*k).or_insert(0)+=*d;}
            m=m.into_upsert_sorted_mut1085(&edits,|_,d|*d,|_,v,d|*v+=*d).unwrap();
            assert_eq!(assert_page_tree(m.root.as_ref()).0,truth.len());assert!(m.iter().eq(truth.iter()));
            for (k,_) in edits.iter().take(3){assert_eq!(m.rank_of(k),Some(truth.range(..k).count()));}
        }
        for (m,t) in pinned{assert_eq!(assert_page_tree(m.root.as_ref()).0,t.len());assert!(m.iter().eq(t.iter()));}
        assert!(m.clone().into_upsert_sorted_mut1085(&[(1,1),(1,2)],|_,_|panic!("invalid batch"),|_,_,_|panic!("invalid batch")).is_none());
        let snapshot=m.clone();let panic=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||{
            let _=m.into_upsert_sorted_mut1085(&[(1,1),(100000,2)],|_,_|panic!("new"),|_,v,_|*v=0);
        }));assert!(panic.is_err());assert!(snapshot.iter().eq(truth.iter()));assert_page_tree(snapshot.root.as_ref());
    }

    #[test]
    fn sorted_sparse_patch_differential_order_rank_snapshots_and_page_tree() {
        let mut truth = BTreeMap::<i32, i32>::new();
        for i in 0..2048 {
            truth.insert(i, i * 3);
        }
        let mut actual = PersistentOrdMap::from_sorted_unique_owned(
            truth.iter().map(|(&k, &v)| (k, v)).collect(),
        )
        .unwrap();
        let source_snapshot = actual.clone();
        let before = actual.iter().map(|(&k, &v)| (k, v)).collect::<Vec<_>>();
        assert!(!actual.patch_sorted_unique_owned(&vec![(1, Some(3)), (1, None)]));
        assert_eq!(
            before,
            actual.iter().map(|(&k, &v)| (k, v)).collect::<Vec<_>>()
        );

        let mut seed = 0x9e3779b97f4a7c15_u64;
        for step in 0..400 {
            let mut edits = BTreeMap::<i32, Option<i32>>::new();
            let count = match step % 7 {
                0 => 1,
                1 => 2,
                2 => 9,
                3 => 33,
                4 => 99,
                5 => 512,
                _ => 1536,
            };
            for _ in 0..count {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                let key = (seed % 4096) as i32;
                let value = if (seed >> 22) % 3 == 0 {
                    None
                } else {
                    Some(step * 10_000 + key)
                };
                edits.insert(key, value);
            }
            let edits = edits.into_iter().collect::<Vec<_>>();
            for &(k, v) in &edits {
                if let Some(v) = v {
                    truth.insert(k, v);
                } else {
                    truth.remove(&k);
                }
            }
            assert!(actual.patch_sorted_unique_owned(&edits));
            assert_eq!(actual.len(), truth.len(), "step {step}");
            assert_eq!(
                actual.iter().map(|(&k, &v)| (k, v)).collect::<Vec<_>>(),
                truth.iter().map(|(&k, &v)| (k, v)).collect::<Vec<_>>(),
                "step {step}"
            );
            assert_eq!(assert_page_tree(actual.root.as_ref()).0, truth.len());
            for rank in [0, truth.len() / 2, truth.len().saturating_sub(1)] {
                if let Some(&key) = actual.key_at_rank(rank) {
                    assert_eq!(actual.rank_of(&key), Some(rank));
                }
            }
            if step % 17 == 0 {
                assert_eq!(
                    source_snapshot
                        .iter()
                        .map(|(&k, &v)| (k, v))
                        .collect::<Vec<_>>(),
                    before
                );
            }
        }
    }

    #[test]
    fn fused_sorted_patch_reads_source_once_and_rolls_back_atomically() {
        let original =
            PersistentOrdMap::from_sorted_unique_owned((0..4096).map(|key| (key, key)).collect())
                .unwrap();
        let mut candidate = original.clone();
        let edits = vec![(3_i32, Some(300)), (1000, None), (9000, Some(9))];
        let err = candidate.try_patch_sorted_by(&edits, |key, old, edit| {
            if *key == 9000 {
                return Err("reject later coordinate");
            }
            assert_eq!(old, Some(key));
            Ok(*edit)
        });
        assert_eq!(err, Err("reject later coordinate"));
        assert!(
            candidate.shares_root_with(&original),
            "failed validation cannot publish intermediate patch"
        );
        let mut source_reads = Vec::new();
        assert_eq!(
            candidate.try_patch_sorted_by(&edits, |key, old, edit| {
                source_reads.push((*key, old.copied()));
                Ok::<_, &str>(*edit)
            }),
            Ok(true)
        );
        assert_eq!(
            source_reads,
            [(3, Some(3)), (1000, Some(1000)), (9000, None)]
        );
        assert_eq!(candidate.len(), 4096);
        assert_eq!(candidate.get(&3), Some(&300));
        assert_eq!(candidate.get(&1000), None);
        assert_eq!(candidate.get(&9000), Some(&9));
        assert_page_tree(candidate.root.as_ref());
    }

    #[test]
    fn cont1037_mixed_edits_rank_differential_and_complete_reclaim() {
        let mut map = PersistentOrdMap::<i32, i32>::default();
        let mut truth = BTreeMap::new();
        let mut pinned = map.clone();
        let mut pinned_truth = truth.clone();
        let mut seed = 0x5e21_bac7_9f30_12da_u64;
        let next = |seed: &mut u64| {
            *seed ^= *seed << 13;
            *seed ^= *seed >> 7;
            *seed ^= *seed << 17;
            *seed
        };
        for step in 0..12_000i32 {
            let key = (next(&mut seed) % 4096) as i32;
            match next(&mut seed) % 13 {
                0..=5 => assert_eq!(map.insert(key, step), truth.insert(key, step)),
                6..=8 => assert_eq!(map.remove(&key), truth.remove(&key)),
                9 => {
                    let a = map.get_mut(&key);
                    let b = truth.get_mut(&key);
                    match (a, b) {
                        (Some(a), Some(b)) => {
                            *a = step;
                            *b = step;
                        }
                        (None, None) => {}
                        _ => panic!("presence mismatch"),
                    }
                }
                10 => {
                    let changes = (0..23)
                        .map(|i| (key + i, if i % 3 == 0 { None } else { Some(step + i) }))
                        .collect::<Vec<_>>();
                    assert!(map.patch_sorted_unique_owned(&changes));
                    for (k, v) in changes {
                        if let Some(v) = v {
                            truth.insert(k, v);
                        } else {
                            truth.remove(&k);
                        }
                    }
                }
                11 if step % 31 == 0 => {
                    map.retain(|k, _| k % 17 != 0);
                    truth.retain(|k, _| k % 17 != 0);
                }
                12 if step % 53 == 0 => {
                    pinned = map.clone();
                    pinned_truth = truth.clone();
                }
                _ => {}
            }
            if step % 41 == 0 {
                assert_eq!(assert_page_tree(map.root.as_ref()).0, truth.len());
                assert!(map.iter().eq(truth.iter()));
                assert!(map.iter().rev().eq(truth.iter().rev()));
                assert!(pinned.iter().eq(pinned_truth.iter()));
                for probe in [0, key, 4095, 4200] {
                    let rank = truth.keys().filter(|k| **k < probe).count();
                    assert_eq!(map.rank_before(&probe), rank);
                    assert_eq!(
                        map.rank_of(&probe),
                        truth.contains_key(&probe).then_some(rank)
                    );
                }
                let mut actual = Vec::new();
                pinned
                    .visit_exact_changes(&map, |k, a, b| actual.push((*k, a.copied(), b.copied())));
                let keys = pinned_truth
                    .keys()
                    .chain(truth.keys())
                    .copied()
                    .collect::<std::collections::BTreeSet<_>>();
                let expected = keys
                    .into_iter()
                    .filter_map(|k| {
                        let a = pinned_truth.get(&k).copied();
                        let b = truth.get(&k).copied();
                        (a != b).then_some((k, a, b))
                    })
                    .collect::<Vec<_>>();
                assert_eq!(actual, expected);
            }
        }
        let probe = map.unique_storage_probe_against(&PersistentOrdMap::default());
        assert_eq!(probe.total_nodes(), map.structural_node_count());
        let current = map.clone();
        let keys = truth.keys().copied().collect::<Vec<_>>();
        for key in keys {
            assert_eq!(map.remove(&key), truth.remove(&key));
            assert_eq!(assert_page_tree(map.root.as_ref()).0, truth.len());
        }
        assert!(map.is_empty());
        assert_eq!(probe.live_nodes(), probe.total_nodes());
        drop(current);
        drop(pinned);
        assert!(probe.is_fully_reclaimed());
    }

    #[test]
    fn cont1037_exact_diff_skips_shared_pages_across_root_growth() {
        use std::sync::atomic::{AtomicUsize, Ordering as AtomicOrdering};
        #[derive(Clone, Debug)]
        struct Counted(i32, Arc<AtomicUsize>);
        impl PartialEq for Counted {
            fn eq(&self, other: &Self) -> bool {
                self.1.fetch_add(1, AtomicOrdering::Relaxed);
                self.0 == other.0
            }
        }
        let comparisons = Arc::new(AtomicUsize::new(0));
        let n = leaf_capacity::<i32, Counted>() * FANOUT * FANOUT;
        let original = PersistentOrdMap::from_sorted_unique_owned(
            (0..n as i32)
                .map(|k| (k, Counted(k, comparisons.clone())))
                .collect(),
        )
        .unwrap();
        let mut successor = original.clone();
        successor.get_mut(&31).unwrap().0 = -7;
        assert!(
            successor.append_disjoint_sorted_suffix(
                (n as i32..n as i32 + 17)
                    .map(|k| (k, Counted(k, comparisons.clone())))
                    .collect()
            )
        );
        let mut changes = Vec::new();
        original.visit_exact_changes(&successor, |k, a, b| {
            changes.push((*k, a.map(|v| v.0), b.map(|v| v.0)))
        });
        let mut expected = vec![(31, Some(31), Some(-7))];
        expected.extend((n as i32..n as i32 + 17).map(|k| (k, None, Some(k))));
        assert_eq!(changes, expected);
        assert!(
            comparisons.load(AtomicOrdering::Relaxed) <= 2 * leaf_capacity::<i32, Counted>(),
            "shared pages visited: {}",
            comparisons.load(AtomicOrdering::Relaxed)
        );
    }

    #[test]
    fn cont1077_bulk_exact_diff_and_early_equality_exit() {
        use std::sync::atomic::{AtomicUsize, Ordering as AtomicOrdering};
        #[derive(Debug, Clone)]
        struct Counted(i32, Arc<AtomicUsize>);
        impl PartialEq for Counted {
            fn eq(&self, other: &Self) -> bool {
                self.1.fetch_add(1, AtomicOrdering::Relaxed);
                self.0 == other.0
            }
        }
        let calls = Arc::new(AtomicUsize::new(0));
        let n = 8192;
        let left = PersistentOrdMap::from_sorted_unique_owned((0..n).map(|i| (i, Counted(i, calls.clone()))).collect()).unwrap();
        let mut right = PersistentOrdMap::default();
        for i in (0..n).rev() { right.insert(i, Counted(i, calls.clone())); }
        assert!(left == right);
        calls.store(0, AtomicOrdering::Relaxed);
        right.get_mut(&0).unwrap().0 = -1;
        assert!(left != right);
        assert_eq!(calls.load(AtomicOrdering::Relaxed), 1);
        right.remove(&3);
        right.insert(n, Counted(n, calls.clone()));
        let mut actual = Vec::new();
        left.visit_exact_changes(&right, |k, a, b| actual.push((*k, a.map(|v|v.0), b.map(|v|v.0))));
        assert_eq!(actual, [(0, Some(0), Some(-1)), (3, Some(3), None), (n, None, Some(n))]);
        let empty = PersistentOrdMap::default();
        let mut all = Vec::new();
        empty.visit_exact_changes(&right, |k,a,b| { assert!(a.is_none()); all.push((*k,b.unwrap().0)); });
        assert!(all.into_iter().eq(right.iter().map(|(k,v)| (*k,v.0))));
    }

    #[test]
    fn cont1077_borrowed_key_mutation_reuses_exact_boundaries() {
        let mut map = PersistentOrdMap::from_sorted_unique_owned((0..4096).map(|i| (format!("{i:08}"), i)).collect()).unwrap();
        let pinned = map.clone();
        for i in (0..4096).step_by(7) {
            let key = format!("{i:08}");
            *map.get_mut(key.as_str()).unwrap() = i + 1;
            assert_eq!(map.get(key.as_str()), Some(&(i+1)));
            assert_eq!(pinned.get(key.as_str()), Some(&i));
        }
        assert!(map.get_mut("not present").is_none());
        assert_eq!(map.len(), pinned.len());
        for i in (0..4096).step_by(9) {
            let key = format!("{i:08}");
            assert_eq!(map.remove(&key), Some(i + i32::from(i % 7 == 0)));
            assert_eq!(pinned.get(key.as_str()), Some(&i));
            assert_eq!(map.get(key.as_str()), None);
        }
        assert!(map.iter().map(|(k,v)| (k.parse::<i32>().unwrap(),*v)).eq((0..4096).filter(|i| i%9!=0).map(|i| (i,i+i32::from(i%7==0)))));
    }

    #[test]
    fn cont1085_consumed_map_mixed_edits_preserve_exact_pinned_roots() {
        let mut map = PersistentOrdMap::<i32,i32>::default();
        let mut expected = std::collections::BTreeMap::new();
        let mut random = 1085_u64;
        let mut pinned = Vec::new();
        for i in 0..16384 {
            random = random.wrapping_mul(6364136223846793005).wrapping_add(1);
            let key = ((random >> 24) % 2048) as i32;
            if i % 127 == 0 { pinned.push((map.clone(), expected.clone())); }
            let (next, old) = if i % 3 == 0 { map.into_remove1085(&key) }
                else { map.into_insert1085(key, i) };
            let before = if i % 3 == 0 { expected.remove(&key) } else { expected.insert(key, i) };
            assert_eq!(old, before);
            map = next;
            if i % 127 == 0 {
                assert!(map.iter().eq(expected.iter()));
                assert_eq!(map.len(), expected.len());
                assert_page_tree(map.root.as_ref());
                for (rank, (k,v)) in expected.iter().enumerate() {
                    assert_eq!(map.get(k), Some(v));
                    assert_eq!(map.rank_of(k), Some(rank));
                }
            }
        }
        assert!(map.iter().eq(expected.iter()));
        assert_page_tree(map.root.as_ref());
        for (snapshot, model) in pinned {
            assert!(snapshot.iter().eq(model.iter()));
            assert_page_tree(snapshot.root.as_ref());
        }
    }

    #[test]
    fn cont1085_consumed_edit_panic_cannot_damage_published_root() {
        use std::sync::atomic::{AtomicI32, Ordering as AtomicOrdering};
        #[derive(Debug)]
        struct Key(i32, Arc<AtomicI32>);
        impl Clone for Key {
            fn clone(&self) -> Self {
                assert_ne!(self.0, self.1.load(AtomicOrdering::Relaxed));
                Self(self.0, self.1.clone())
            }
        }
        impl PartialEq for Key { fn eq(&self, other: &Self) -> bool { self.0 == other.0 } }
        impl Eq for Key {}
        impl PartialOrd for Key { fn partial_cmp(&self, other: &Self) -> Option<Ordering> { Some(self.cmp(other)) } }
        impl Ord for Key { fn cmp(&self, other: &Self) -> Ordering { self.0.cmp(&other.0) } }
        let bomb = Arc::new(AtomicI32::new(-1));
        let key = |k| Key(k, bomb.clone());
        let n = 128;
        let published = PersistentOrdMap::from_sorted_unique_owned((0..n).map(|k| (key(k), k)).collect()).unwrap();
        let candidate = published.clone();
        bomb.store(n, AtomicOrdering::Relaxed);
        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| candidate.into_insert1085(key(n), n))).is_err());
        bomb.store(-1, AtomicOrdering::Relaxed);
        let candidate = published.clone();
        bomb.store(n-2, AtomicOrdering::Relaxed);
        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| candidate.into_remove1085(&key(n-1)))).is_err());
        bomb.store(-1, AtomicOrdering::Relaxed);
        assert!(published.iter().map(|(k,v)| (k.0,*v)).eq((0..n).map(|k| (k,k))));
        assert_eq!(published.rank_of(&key(n-1)), Some(n as usize-1));
        assert_eq!(published.get(&key(n)), None);
    }

    #[test]
    fn cont1077_separator_key_clone_panic_never_publishes_stale_boundaries() {
        use std::sync::atomic::{AtomicI32, Ordering as AtomicOrdering};
        #[derive(Debug)]
        struct Key(i32, Arc<AtomicI32>);
        impl Clone for Key {
            fn clone(&self) -> Self {
                assert_ne!(self.0, self.1.load(AtomicOrdering::Relaxed), "separator clone panic");
                Self(self.0, self.1.clone())
            }
        }
        impl PartialEq for Key { fn eq(&self, other: &Self) -> bool { self.0 == other.0 } }
        impl Eq for Key {}
        impl PartialOrd for Key { fn partial_cmp(&self, other: &Self) -> Option<Ordering> { Some(self.cmp(other)) } }
        impl Ord for Key { fn cmp(&self, other: &Self) -> Ordering { self.0.cmp(&other.0) } }
        let bomb = Arc::new(AtomicI32::new(-1));
        let key = |k| Key(k, bomb.clone());
        let n = 128;
        let mut map = PersistentOrdMap::from_sorted_unique_owned((0..n).map(|k| (key(k), k)).collect()).unwrap();
        bomb.store(n-2, AtomicOrdering::Relaxed);
        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| map.remove(&key(n-1)))).is_err());
        bomb.store(-1, AtomicOrdering::Relaxed);
        assert!(map.iter().map(|(k,v)| (k.0,*v)).eq((0..n).map(|k| (k,k))));
        assert_eq!(map.len(), n as usize);
        assert_eq!(map.get(&key(n-1)), Some(&(n-1)));
        assert_eq!(map.rank_of(&key(n-1)), Some(n as usize-1));
        bomb.store(n, AtomicOrdering::Relaxed);
        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| map.insert(key(n), n))).is_err());
        bomb.store(-1, AtomicOrdering::Relaxed);
        assert!(map.iter().map(|(k,v)| (k.0,*v)).eq((0..n).map(|k| (k,k))));
        assert_eq!(map.len(), n as usize);
        assert_eq!(map.get(&key(n)), None);
    }

    #[test]
    fn cont1037_removal_preflights_shared_sibling_before_mutation() {
        use std::sync::atomic::{AtomicI32, Ordering as AtomicOrdering};
        #[derive(Debug)]
        struct Bomb(i32, Arc<AtomicI32>);
        impl Clone for Bomb {
            fn clone(&self) -> Self {
                assert_ne!(
                    self.0,
                    self.1.load(AtomicOrdering::Relaxed),
                    "injected clone panic"
                );
                Self(self.0, self.1.clone())
            }
        }
        let fail = Arc::new(AtomicI32::new(-1));
        let n = leaf_capacity::<i32, Bomb>() + 1;
        let mut map = PersistentOrdMap::from_sorted_unique_owned(
            (0..n as i32).map(|k| (k, Bomb(k, fail.clone()))).collect(),
        )
        .unwrap();
        let mut n = n;
        if n / 2 > leaf_capacity::<i32, Bomb>() / 2 {
            assert_eq!(map.remove(&(n as i32 - 1)).map(|v| v.0), Some(n as i32 - 1));
            n -= 1;
        }
        let pinned = map.clone();
        let key = n as i32 - 1;
        fail.store(0, AtomicOrdering::Relaxed);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| map.remove(&key)));
        assert!(result.is_err());
        assert_eq!(map.len(), n);
        assert!(
            map.iter()
                .map(|(k, v)| (*k, v.0))
                .eq((0..n as i32).map(|k| (k, k)))
        );
        assert!(
            pinned
                .iter()
                .map(|(k, v)| (*k, v.0))
                .eq((0..n as i32).map(|k| (k, k)))
        );
        fail.store(-1, AtomicOrdering::Relaxed);
        assert_eq!(map.remove(&key).map(|v| v.0), Some(key));
        assert_eq!(map.len(), n - 1);
        assert_eq!(pinned.len(), n);
    }

    #[test]
    fn sparse_patch_respects_immutable_root_locality() {
        let mut source =
            PersistentOrdMap::from_sorted_unique_owned((0..20000).map(|n| (n, n)).collect())
                .unwrap();
        let snapshot = source.clone();
        assert!(source.patch_sorted_unique_owned(&vec![
            (10, None),
            (11, Some(-11)),
            (20000, Some(20000))
        ]));
        assert!(source.structural_node_count() < source.len());
        assert!(
            source.shared_structural_node_count_with(&snapshot)
                > source.structural_node_count() - 12
        );
        assert_eq!(snapshot.len(), 20000);
        assert_eq!(snapshot.get(&10), Some(&10));
        assert_eq!(source.get(&10), None);
        assert_eq!(source.get(&11), Some(&-11));
        assert_eq!(source.get(&20000), Some(&20000));
        assert_page_tree(source.root.as_ref());
    }
}

#[cfg(test)]
mod cont198_exact_structural_equality_tests {
    use super::PersistentOrdMap;
    use std::collections::BTreeMap;

    #[test]
    fn independently_rooted_and_path_copied_maps_agree_with_btree_equality() {
        let mut left = PersistentOrdMap::default();
        let mut expected = BTreeMap::new();
        for i in 0..4096_i32 {
            left.insert(i, i + 10);
            expected.insert(i, i + 10);
        }
        let mut right = left.clone();
        assert_eq!(left, right);
        right.insert(2048, -1);
        assert_ne!(left, right);
        expected.insert(2048, -1);
        assert_eq!(
            right
                .iter()
                .map(|(k, v)| (*k, *v))
                .collect::<BTreeMap<_, _>>(),
            expected
        );
        left.insert(2048, -1);
        assert_eq!(left, right);
        let rebuilt =
            PersistentOrdMap::from_sorted_unique_owned(expected.into_iter().collect()).unwrap();
        assert_eq!(right, rebuilt);
        right.remove(&1);
        assert_ne!(right, rebuilt);
        right.insert(1, 11);
        assert_eq!(right, rebuilt);
    }
}

#[cfg(test)]
mod cont890_sorted_set_batch_tests {
    use super::PersistentOrdSet;

    #[test]
    fn sorted_batch_removal_is_atomic_for_invalid_and_duplicate_keys() {
        let mut set = PersistentOrdSet::from_sorted_unique((0..4096).collect()).unwrap();
        let pinned = set.clone();
        assert!(!set.remove_sorted_unique(&[30, 30]));
        assert_eq!(set, pinned);
        assert!(!set.remove_sorted_unique(&[21, 20]));
        assert_eq!(set, pinned);
        assert!(!set.remove_sorted_unique(&[30, 6000]));
        assert_eq!(set, pinned);
        let removed = (512..3072).collect::<Vec<_>>();
        assert!(set.remove_sorted_unique(&removed));
        assert_eq!(set.len(), 1536);
        assert_eq!(pinned.len(), 4096);
        assert!(pinned.contains(&512));
        assert!(!set.contains(&512));
        assert!(set.contains(&3072));
    }
}

#[cfg(test)]
mod sorted_stream1079_tests {
    use super::*;
    #[test]
    fn sorted_stream_checks_lengths_order_and_cross_page_boundaries() {
        for n in [0,1,31,32,33,513,8193] {
            let expected = PersistentOrdMap::from_sorted_unique((0..n).map(|i| (i,i*2)).collect()).unwrap();
            let actual = PersistentOrdMap::from_sorted_unique_stream1079((0..n).map(|i| (i,i*2)),n).unwrap();
            assert_eq!(actual,expected);
            assert!(PersistentOrdMap::from_sorted_unique_stream1079((0..n).map(|i| (i,i)),n+1).is_none());
            if n>0 { assert!(PersistentOrdMap::from_sorted_unique_stream1079((0..n).map(|i| (i,i)),n-1).is_none()); }
            for boundary in [1,32,512,8192] {
                if boundary<n {
                    assert!(PersistentOrdMap::from_sorted_unique_stream1079((0..n).map(|i| (if i==boundary {i-1} else {i},i)),n).is_none());
                }
            }
        }
    }
}
