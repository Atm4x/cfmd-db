use crate::diagnostics;
use cfmd_allocator::PersistentAllocation;
use std::{
    borrow::Borrow,
    cmp::Ordering,
    sync::{Arc, Weak},
};

/// The edit tree uses the same page algorithms for ordinary and explicitly
/// funded backing. Headers and buffers can have distinct allocator domains.
pub trait MapAllocation1257: std::alloc::Allocator + Clone + std::fmt::Debug {
    type HeaderCharge: std::fmt::Debug;
    fn charge_header(&self, bytes: usize) -> Self::HeaderCharge;
    fn same_owner(&self, other: &Self) -> bool;
}
impl MapAllocation1257 for PersistentAllocation {
    type HeaderCharge = ();
    fn charge_header(&self, _: usize) -> Self::HeaderCharge {}
    fn same_owner(&self, _: &Self) -> bool {
        true
    }
}
impl<O: cfmd_allocator::AllocationObserver1257> MapAllocation1257
    for cfmd_allocator::ObservedPersistentAllocation1257<O>
{
    type HeaderCharge = cfmd_allocator::ObservedHeaderCharge1257<O>;
    fn charge_header(&self, bytes: usize) -> Self::HeaderCharge {
        self.charge_header(bytes)
    }
    fn same_owner(&self, other: &Self) -> bool {
        self.0.same_owner(&other.0)
    }
}
type OwnedVec<T, A = PersistentAllocation> = Vec<T, A>;
type Link<K, V, A = PersistentAllocation> = Arc<MapPage<K, V, A>>;
const FANOUT: usize = 16;
const MAX_DEPTH: usize = 32;

#[derive(Debug)]
struct Route<K, A: MapAllocation1257> {
    entries: OwnedVec<K, A>,
    _header: A::HeaderCharge,
}
impl<K, A: MapAllocation1257> Route<K, A> {
    fn header_bytes() -> usize {
        std::alloc::Layout::new::<[usize; 2]>()
            .extend(std::alloc::Layout::new::<Self>())
            .expect("route header")
            .0
            .pad_to_align()
            .size()
    }
    fn new(entries: OwnedVec<K, A>) -> Arc<Self> {
        let header = entries.allocator().charge_header(Self::header_bytes());
        Arc::new(Self {
            entries,
            _header: header,
        })
    }
}
impl<K, A: MapAllocation1257> std::ops::Deref for Route<K, A> {
    type Target = OwnedVec<K, A>;
    fn deref(&self) -> &Self::Target {
        &self.entries
    }
}
impl<K, A: MapAllocation1257> std::ops::DerefMut for Route<K, A> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.entries
    }
}
#[derive(Debug)]
struct Branch<K, V, A: MapAllocation1257 = PersistentAllocation> {
    links: OwnedVec<Link<K, V, A>, A>,
    bounds: Arc<Route<K, A>>,
}
impl<K: Clone, V, A: MapAllocation1257> Branch<K, V, A> {
    fn new(links: OwnedVec<Link<K, V, A>, A>) -> Self {
        let bounds = Self::bounds_for(&links, links.allocator());
        Self { links, bounds }
    }
    fn bounds_for(links: &[Link<K, V, A>], alloc: &A) -> Arc<Route<K, A>> {
        let mut bounds = page_vec_in(links.len(), alloc);
        bounds.extend(links.iter().map(|page| page.last_key().clone()));
        Route::new(bounds)
    }
    fn rebuild(&mut self) {
        self.bounds = Self::bounds_for(&self.links, self.links.allocator());
    }
}
impl<K: Ord + Clone, V, A: MapAllocation1257> Branch<K, V, A> {
    // The edit route names the exact changed extremum. Never recompare
    // potentially compound Keys after the admission callback.
    fn replace_changed_upper1670(&mut self, i: usize) {
        let alloc = self.links.allocator();
        if !alloc.same_owner(self.bounds.allocator()) || Arc::get_mut(&mut self.bounds).is_none() {
            let mut next = page_vec_in(self.bounds.capacity(), alloc);
            next.extend(self.bounds.iter().cloned());
            self.bounds = Route::new(next);
        }
        Arc::get_mut(&mut self.bounds).unwrap()[i].clone_from(self.links[i].last_key());
    }
    fn with_previous(links: OwnedVec<Link<K, V, A>, A>, previous: &Self) -> Self {
        let bounds = if links.len() == previous.bounds.len()
            && links
                .iter()
                .zip(previous.bounds.iter())
                .all(|(p, k)| p.last_key() == k)
        {
            previous.bounds.clone()
        } else {
            Self::bounds_for(&links, links.allocator())
        };
        Self { links, bounds }
    }
}
impl<K, V, A: MapAllocation1257> std::ops::Deref for Branch<K, V, A> {
    type Target = [Link<K, V, A>];
    fn deref(&self) -> &Self::Target {
        &self.links
    }
}
impl<K, V, A: MapAllocation1257> Branch<K, V, A> {
    fn bytes(&self) -> usize {
        self.links.capacity() * std::mem::size_of::<Link<K, V, A>>()
            + Route::<K, A>::header_bytes()
            + self.bounds.capacity() * std::mem::size_of::<K>()
    }
}

fn leaf_capacity<K, V>() -> usize {
    (512 / std::mem::size_of::<(K, V)>().max(1)).clamp(4, 32)
}

#[derive(Debug)]
enum PageItems<K, V, A: MapAllocation1257 = PersistentAllocation> {
    Leaf(OwnedVec<(K, V), A>),
    Branch { children: Branch<K, V, A> },
}

#[derive(Debug)]
pub(super) struct MapPage<K, V, A: MapAllocation1257 = PersistentAllocation> {
    items: PageItems<K, V, A>,
    pub(super) height: u16,
    len: usize,
    pages: usize,
    heap_bytes: usize,
    _header: A::HeaderCharge,
}

impl<K, V, A: MapAllocation1257> MapPage<K, V, A> {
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
    fn leaf(items: OwnedVec<(K, V), A>) -> Link<K, V, A> {
        let len = items.len();
        diagnostics::map_page_allocated();
        let heap_bytes = Self::header_bytes() + items.capacity() * std::mem::size_of::<(K, V)>();
        let header = items.allocator().charge_header(Self::header_bytes());
        Arc::new(Self {
            items: PageItems::Leaf(items),
            height: 1,
            len,
            pages: 1,
            heap_bytes,
            _header: header,
        })
    }
    fn branch(children: OwnedVec<Link<K, V, A>, A>) -> Link<K, V, A>
    where
        K: Clone,
    {
        Self::branch_owned(Branch::new(children))
    }
    fn branch_owned(children: Branch<K, V, A>) -> Link<K, V, A> {
        let height = children[0].height + 1;
        let (mut len, mut pages, mut heap_bytes) = (0, 1, Self::header_bytes() + children.bytes());
        diagnostics::map_page_allocated();
        for child in children.iter() {
            len += child.len;
            pages += child.pages;
            heap_bytes += child.heap_bytes;
        }
        let header = children
            .links
            .allocator()
            .charge_header(Self::header_bytes());
        Arc::new(Self {
            items: PageItems::Branch { children: children },
            height,
            len,
            pages,
            heap_bytes,
            _header: header,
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

impl<K: Clone, V: Clone, A: MapAllocation1257> MapPage<K, V, A> {
    fn allocator(&self) -> &A {
        match &self.items {
            PageItems::Leaf(v) => v.allocator(),
            PageItems::Branch { children } => children.links.allocator(),
        }
    }
    fn clone_in(&self, alloc: &A) -> Self {
        let items = match &self.items {
            PageItems::Leaf(v) => {
                let mut items = page_vec_in(v.capacity(), alloc);
                items.extend(v.iter().cloned());
                diagnostics::map_values_copied(v.len());
                PageItems::Leaf(items)
            }
            PageItems::Branch { children } => {
                let mut links = page_vec_in(children.links.capacity(), alloc);
                links.extend(children.iter().cloned());
                PageItems::Branch {
                    children: Branch {
                        links,
                        bounds: children.bounds.clone(),
                    },
                }
            }
        };
        Self {
            items,
            height: self.height,
            len: self.len,
            pages: self.pages,
            heap_bytes: self.heap_bytes,
            _header: alloc.charge_header(Self::header_bytes()),
        }
    }
}
impl<K: Clone, V: Clone, A: MapAllocation1257> Clone for MapPage<K, V, A> {
    fn clone(&self) -> Self {
        self.clone_in(self.allocator())
    }
}
fn page_vec<T>(capacity: usize) -> OwnedVec<T> {
    Vec::with_capacity_in(capacity, PersistentAllocation)
}
fn page_vec_in<T, A: MapAllocation1257>(capacity: usize, alloc: &A) -> OwnedVec<T, A> {
    Vec::with_capacity_in(capacity, alloc.clone())
}
fn page_mut<'a, K: Clone, V: Clone, A: MapAllocation1257>(
    page: &'a mut Link<K, V, A>,
    alloc: &A,
) -> &'a mut MapPage<K, V, A> {
    if !alloc.same_owner(page.allocator()) {
        diagnostics::map_page_allocated();
        diagnostics::map_page_cow();
        *page = Arc::new(page.clone_in(alloc));
        return Arc::get_mut(page).unwrap();
    }
    if Arc::get_mut(page).is_none() {
        diagnostics::map_page_allocated();
        diagnostics::map_page_cow();
    }
    Arc::make_mut(page)
}
fn child_index<K: Borrow<Q>, Q: Ord + ?Sized>(bounds: &[K], key: &Q) -> usize {
    bounds[..bounds.len() - 1].partition_point(|upper| upper.borrow() < key)
}
/// A zero-allocation pin of a single immutable leaf value. The pin owns
/// the actual page, not a second map/root or a clone of the value. COW
/// editors see the pin through the page's Arc count.
pub struct OrdMapEntryPin1266<K, V, A: MapAllocation1257 = PersistentAllocation> {
    page: Link<K, V, A>,
    slot: usize,
}
impl<K, V, A: MapAllocation1257> OrdMapEntryPin1266<K, V, A> {
    pub fn key_value(&self) -> (&K, &V) {
        let PageItems::Leaf(entries) = &self.page.items else {
            unreachable!("entry pin is a leaf")
        };
        let (key, value) = &entries[self.slot];
        (key, value)
    }
}

fn lookup<'a, K: Borrow<Q>, V, Q: Ord + ?Sized, A: MapAllocation1257>(
    page: &'a MapPage<K, V, A>,
    key: &Q,
) -> Option<(&'a K, &'a V)> {
    try_lookup1276(page, &mut |candidate| {
        Ok::<_, std::convert::Infallible>(candidate.borrow().cmp(key))
    })
    .unwrap()
}

/// The same branch and leaf searches as ordinary lookup, but a rejected
/// comparison stops byte access. The remaining stdlib search callbacks
/// immediately return a fixed comparison without touching any key.
fn try_lookup1276<'a, K, V, A: MapAllocation1257, E>(
    mut page: &'a MapPage<K, V, A>,
    compare: &mut impl FnMut(&K) -> Result<std::cmp::Ordering, E>,
) -> Result<Option<(&'a K, &'a V)>, E> {
    loop {
        let mut failure = None;
        let mut compare = |key: &K| {
            if failure.is_some() {
                return std::cmp::Ordering::Equal;
            }
            match compare(key) {
                Ok(order) => order,
                Err(error) => {
                    failure = Some(error);
                    std::cmp::Ordering::Equal
                }
            }
        };
        match &page.items {
            PageItems::Leaf(items) => {
                let slot = items.binary_search_by(|(key, _)| compare(key)).ok();
                if let Some(error) = failure {
                    return Err(error);
                }
                return Ok(slot.map(|slot| (&items[slot].0, &items[slot].1)));
            }
            PageItems::Branch { children } => {
                let bounds = &children.bounds[..children.bounds.len() - 1];
                let child = bounds.partition_point(|upper| compare(upper).is_lt());
                if let Some(error) = failure {
                    return Err(error);
                }
                page = &children[child];
            }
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
    fn branches(&self) -> &[u8] {
        &self.children[..self.depth]
    }
    fn insert_changes_boundary(&self) -> bool {
        !self.present
            && (self.width == self.capacity || (self.depth != 0 && self.slot == self.width))
    }
    fn remove_changes_boundary(&self) -> bool {
        self.depth != 0 && (self.width <= self.capacity / 2 || self.slot + 1 == self.width)
    }
}
fn search_path<K: Borrow<Q>, V, Q: Ord + ?Sized, A: MapAllocation1257>(
    page: &MapPage<K, V, A>,
    key: &Q,
) -> SearchPath {
    try_search_path1298(page, &mut |candidate| {
        Ok::<_, std::convert::Infallible>(candidate.borrow().cmp(key))
    })
    .unwrap()
}
fn try_search_path1298<K, V, A: MapAllocation1257, E>(
    mut page: &MapPage<K, V, A>,
    compare: &mut impl FnMut(&K) -> Result<std::cmp::Ordering, E>,
) -> Result<SearchPath, E> {
    let mut children = [0; MAX_DEPTH];
    let mut depth = 0;
    loop {
        let mut failure = None;
        let mut compare = |key: &K| {
            if failure.is_some() {
                return std::cmp::Ordering::Equal;
            }
            match compare(key) {
                Ok(order) => order,
                Err(error) => {
                    failure = Some(error);
                    std::cmp::Ordering::Equal
                }
            }
        };
        match &page.items {
            PageItems::Leaf(entries) => {
                let result = entries.binary_search_by(|(key, _)| compare(key));
                if let Some(error) = failure {
                    return Err(error);
                }
                return Ok(SearchPath {
                    children,
                    depth,
                    slot: match result {
                        Ok(i) | Err(i) => i,
                    },
                    present: result.is_ok(),
                    width: entries.len(),
                    capacity: page.capacity(),
                });
            }
            PageItems::Branch { children: branch } => {
                let i = branch.bounds[..branch.bounds.len() - 1]
                    .partition_point(|upper| compare(upper).is_lt());
                if let Some(error) = failure {
                    return Err(error);
                }
                children[depth] = i as u8;
                depth += 1;
                page = &branch[i];
            }
        }
    }
}
fn rank_position<K: Ord, V, A: MapAllocation1257>(
    mut page: &MapPage<K, V, A>,
    key: &K,
) -> (usize, bool) {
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
fn build_compact_in1642<K: Clone, V, A: MapAllocation1257>(
    entries: &mut impl Iterator<Item = (K, V)>,
    len: usize,
    levels: usize,
    max: usize,
    alloc: &A,
) -> Link<K, V, A> {
    if levels == 1 {
        let mut items = page_vec_in(len, alloc);
        items.extend(entries.take(len));
        debug_assert_eq!(items.len(), len);
        return MapPage::leaf(items);
    }
    let child_max = max / FANOUT;
    let count = len.div_ceil(child_max);
    let mut children = page_vec_in(count, alloc);
    for i in 0..count {
        let n = len / count + usize::from(i < len % count);
        children.push(build_compact_in1642(
            entries,
            n,
            levels - 1,
            child_max,
            alloc,
        ));
    }
    MapPage::branch(children)
}
fn build_checked_in1655<K: Ord + Clone, V, A: MapAllocation1257>(
    entries: &mut impl Iterator<Item = (K, V)>,
    len: usize,
    levels: usize,
    max: usize,
    alloc: &A,
) -> Option<Link<K, V, A>> {
    if levels == 1 {
        let mut items = page_vec_in(len, alloc);
        for _ in 0..len {
            let item = entries.next()?;
            if items.last().is_some_and(|prior: &(K, V)| prior.0 >= item.0) {
                return None;
            }
            items.push(item);
        }
        return Some(MapPage::leaf(items));
    }
    let child_max = max / FANOUT;
    let count = len.div_ceil(child_max);
    let mut children = page_vec_in(count, alloc);
    for i in 0..count {
        let n = len / count + usize::from(i < len % count);
        let child = build_checked_in1655(entries, n, levels - 1, child_max, alloc)?;
        if children
            .last()
            .is_some_and(|prior: &Link<K, V, A>| prior.last_key() >= &child.first().0)
        {
            return None;
        }
        children.push(child);
    }
    Some(MapPage::branch(children))
}
/// One exact sorted stream into the native page tree. Adjacent pairs
/// partition into leaf interiors and sibling boundaries; each is certified
/// exactly once, without an intermediate N-element roster.
fn build_fallible_stream1672<K: Clone, V, A: MapAllocation1257, E>(
    entries: &mut impl Iterator<Item = Result<(K, V), E>>,
    len: usize,
    levels: usize,
    max: usize,
    alloc: &A,
    compare: &mut impl FnMut(&K, &K) -> Result<std::cmp::Ordering, E>,
) -> Result<Option<Link<K, V, A>>, E> {
    if levels == 1 {
        let mut items = page_vec_in(len, alloc);
        for _ in 0..len {
            let Some(item) = entries.next().transpose()? else {
                return Ok(None);
            };
            if let Some((previous, _)) = items.last() {
                if !compare(previous, &item.0)?.is_lt() {
                    return Ok(None);
                }
            }
            items.push(item);
        }
        return Ok(Some(MapPage::leaf(items)));
    }
    let child_max = max / FANOUT;
    let count = len.div_ceil(child_max);
    let mut children: OwnedVec<Link<K, V, A>, A> = page_vec_in(count, alloc);
    for i in 0..count {
        let n = len / count + usize::from(i < len % count);
        let Some(child) =
            build_fallible_stream1672(entries, n, levels - 1, child_max, alloc, compare)?
        else {
            return Ok(None);
        };
        if let Some(previous) = children.last() {
            if !compare(MapPage::last_key(previous), &child.first().0)?.is_lt() {
                return Ok(None);
            }
        }
        children.push(child);
    }
    Ok(Some(MapPage::branch(children)))
}
fn compact_geometry1642<K, V>(len: usize) -> Option<(usize, usize)> {
    let mut max = leaf_capacity::<K, V>();
    let mut levels = 1;
    while max < len {
        max = max.checked_mul(FANOUT)?;
        levels += 1;
    }
    Some((max, levels))
}
fn compact_layout1642<K, V, A: MapAllocation1257>(
    len: usize,
    max: usize,
    levels: usize,
) -> Option<usize> {
    let header = MapPage::<K, V, A>::header_bytes();
    if levels == 1 {
        return header.checked_add(std::mem::size_of::<(K, V)>().checked_mul(len)?);
    }
    let next = max / FANOUT;
    let fanout = len.div_ceil(next);
    let per = len / fanout;
    let larger = len % fanout;
    let branches = std::mem::size_of::<Link<K, V, A>>()
        .checked_add(std::mem::size_of::<K>())?
        .checked_mul(fanout)?
        .checked_add(Route::<K, A>::header_bytes())?;
    let smaller =
        compact_layout1642::<K, V, A>(per, next, levels - 1)?.checked_mul(fanout - larger)?;
    let larger = if larger == 0 {
        0
    } else {
        compact_layout1642::<K, V, A>(per + 1, next, levels - 1)?.checked_mul(larger)?
    };
    header
        .checked_add(branches)?
        .checked_add(smaller)?
        .checked_add(larger)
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
    len: usize,
    height: u16,
    max: usize,
) -> Option<Link<K, V>> {
    if height == 1 {
        let mut items = page_vec(len);
        for _ in 0..len {
            let item = entries.next()?;
            if items
                .last()
                .is_some_and(|previous: &(K, V)| previous.0 >= item.0)
            {
                return None;
            }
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
        if children
            .last()
            .is_some_and(|previous: &Link<K, V>| previous.last_key() >= &child.first().0)
        {
            return None;
        }
        children.push(child);
    }
    Some(MapPage::branch(children))
}
// Split a full page before insertion; no temporary 2x-capacity backing allocation.
fn bounded_insert<T, A: MapAllocation1257>(
    v: &mut OwnedVec<T, A>,
    i: usize,
    item: T,
    cap: usize,
) -> Option<OwnedVec<T, A>> {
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
    let mut right = page_vec_in(right_len, v.allocator());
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
// The additional bit is whether the entire (possibly split) interval
// acquired a new maximum. It follows exclusively from the admitted slot.
fn insert_at<K: Ord + Clone, V: Clone, A: MapAllocation1257>(
    page: &mut Link<K, V, A>,
    branches: &[u8],
    slot: usize,
    present: bool,
    key: K,
    value: V,
    alloc: &A,
) -> (Option<V>, Option<Link<K, V, A>>, bool) {
    let p = page_mut(page, alloc);
    let cap = p.capacity();
    let (old, split, upper) = match &mut p.items {
        PageItems::Leaf(v) => {
            debug_assert!(branches.is_empty());
            if present {
                (
                    Some(std::mem::replace(&mut v[slot], (key, value)).1),
                    None,
                    false,
                )
            } else {
                let upper = slot == v.len();
                (
                    None,
                    bounded_insert(v, slot, (key, value), cap).map(MapPage::leaf),
                    upper,
                )
            }
        }
        PageItems::Branch { children: v } => {
            let i = usize::from(branches[0]);
            let (old, split, child_upper) = insert_at(
                &mut v.links[i],
                &branches[1..],
                slot,
                present,
                key,
                value,
                alloc,
            );
            let upper = child_upper && i + 1 == v.len();
            let split = if let Some(split) = split {
                let right = bounded_insert(&mut v.links, i + 1, split, cap).map(MapPage::branch);
                v.rebuild();
                right
            } else {
                if child_upper {
                    v.replace_changed_upper1670(i);
                }
                None
            };
            (old, split, upper)
        }
    };
    if !present {
        p.refresh();
    }
    (old, split, upper)
}
fn balance_vec<T, A: MapAllocation1257>(
    left: &mut OwnedVec<T, A>,
    right: &mut OwnedVec<T, A>,
    target: usize,
) {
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
fn balance_pair<K: Ord + Clone, V: Clone, A: MapAllocation1257>(
    left: &mut Link<K, V, A>,
    right: &mut Link<K, V, A>,
    alloc: &A,
) -> bool {
    let total = left.width() + right.width();
    let merge = total <= left.capacity();
    if !merge && left.width() >= left.min_width() && right.width() >= right.min_width() {
        return false;
    }
    let target = if merge { total } else { total / 2 };
    let left = page_mut(left, alloc);
    let right = page_mut(right, alloc);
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
fn repair_child<K: Ord + Clone, V: Clone, A: MapAllocation1257>(
    v: &mut Branch<K, V, A>,
    i: usize,
    child_upper: bool,
    alloc: &A,
) {
    if v[i].width() >= v[i].min_width() || v.len() == 1 {
        if child_upper && v[i].width() != 0 {
            v.replace_changed_upper1670(i);
        }
        return;
    }
    let j = if i == 0 { 0 } else { i - 1 };
    let old_left = v[j].width();
    let total = old_left + v[j + 1].width();
    let (a, b) = v.links.split_at_mut(j + 1);
    if balance_pair(&mut a[j], &mut b[0], alloc) {
        v.links.remove(j + 1);
        v.rebuild();
    } else {
        // Repartitioning does not affect the pair max. It changes the
        // left max iff the partition coordinate moved, or that max died.
        if old_left != total / 2 || (i == j && child_upper) {
            v.replace_changed_upper1670(j);
        }
        if i == j + 1 && child_upper {
            v.replace_changed_upper1670(j + 1);
        }
    }
}
fn remove_at<K: Ord + Clone, V: Clone, A: MapAllocation1257>(
    page: &mut Link<K, V, A>,
    branches: &[u8],
    slot: usize,
    structural: bool,
    alloc: &A,
) -> (V, bool) {
    let p = page_mut(page, alloc);
    let (old, upper) = match &mut p.items {
        PageItems::Leaf(v) => {
            debug_assert!(branches.is_empty());
            let upper = slot + 1 == v.len();
            (v.remove(slot).1, upper)
        }
        PageItems::Branch { children: v } => {
            let i = usize::from(branches[0]);
            let (old, child_upper) =
                remove_at(&mut v.links[i], &branches[1..], slot, structural, alloc);
            let upper = child_upper && i + 1 == v.len();
            if structural {
                repair_child(v, i, child_upper, alloc);
            }
            (old, upper)
        }
    };
    if structural {
        p.refresh();
    } else {
        p.len -= 1;
    }
    (old, upper)
}
fn get_mut_at<'a, K: Clone, V: Clone, A: MapAllocation1257>(
    page: &'a mut Link<K, V, A>,
    branches: &[u8],
    slot: usize,
    alloc: &A,
) -> &'a mut V {
    match &mut page_mut(page, alloc).items {
        PageItems::Leaf(v) => {
            debug_assert!(branches.is_empty());
            &mut v[slot].1
        }
        PageItems::Branch { children: v } => get_mut_at(
            &mut v.links[usize::from(branches[0])],
            &branches[1..],
            slot,
            alloc,
        ),
    }
}
// Join two strictly disjoint ordered roots. Only the boundary paths may change.
fn join<K: Ord + Clone, V: Clone, A: MapAllocation1257>(
    mut left: Link<K, V, A>,
    mut right: Link<K, V, A>,
    alloc: &A,
) -> (Link<K, V, A>, Option<Link<K, V, A>>) {
    match left.height.cmp(&right.height) {
        Ordering::Equal => {
            if left.width() >= left.min_width() && right.width() >= right.min_width() {
                return (left, Some(right));
            }
            if balance_pair(&mut left, &mut right, alloc) {
                (left, None)
            } else {
                (left, Some(right))
            }
        }
        Ordering::Greater => {
            let p = page_mut(&mut left, alloc);
            let PageItems::Branch { children: v, .. } = &mut p.items else {
                unreachable!()
            };
            let last = v.links.pop().expect("nonempty branch");
            let (a, b) = join(last, right, alloc);
            v.links.push(a);
            let end = v.len();
            let split =
                b.and_then(|b| bounded_insert(&mut v.links, end, b, FANOUT).map(MapPage::branch));
            v.rebuild();
            p.refresh();
            (left, split)
        }
        Ordering::Less => {
            let p = page_mut(&mut right, alloc);
            let PageItems::Branch { children: v, .. } = &mut p.items else {
                unreachable!()
            };
            let first = v.links.remove(0);
            let (a, b) = join(left, first, alloc);
            v.links.insert(0, a);
            let split =
                b.and_then(|b| bounded_insert(&mut v.links, 1, b, FANOUT).map(MapPage::branch));
            v.rebuild();
            p.refresh();
            (right, split)
        }
    }
}
fn with_split<K: Clone, V, A: MapAllocation1257>(
    left: Link<K, V, A>,
    right: Option<Link<K, V, A>>,
    alloc: &A,
) -> Link<K, V, A> {
    match right {
        None => left,
        Some(right) => {
            let mut v = page_vec_in(2, alloc);
            v.push(left);
            v.push(right);
            MapPage::branch(v)
        }
    }
}

fn stitch<K: Ord + Clone, V: Clone, A: MapAllocation1257>(
    mut children: OwnedVec<Link<K, V, A>, A>,
    alloc: &A,
) -> Option<Link<K, V, A>> {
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
        let (a, b) = join(root, child, alloc);
        root = with_split(a, b, alloc);
    }
    Some(root)
}
fn replace_child<K, V, A: MapAllocation1257>(
    source: &[Link<K, V, A>],
    output: &mut Option<OwnedVec<Link<K, V, A>, A>>,
    i: usize,
    next: Option<Link<K, V, A>>,
    alloc: &A,
) {
    if output.is_none() && next.as_ref().is_some_and(|p| Arc::ptr_eq(p, &source[i])) {
        return;
    }
    let output = output.get_or_insert_with(|| {
        let mut v = page_vec_in(source.len(), alloc);
        v.extend(source[..i].iter().cloned());
        v
    });
    if let Some(next) = next {
        output.push(next);
    }
}
fn patch_page<K: Ord + Clone, V: Clone, A: MapAllocation1257, D, E>(
    source: Option<&Link<K, V, A>>,
    changes: &[D],
    key_of: &impl Fn(&D) -> &K,
    resolve: &mut impl FnMut(&K, Option<&V>, &D) -> Result<Option<V>, E>,
    alloc: &A,
) -> Result<Option<Link<K, V, A>>, E> {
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
                let next = patch_page(Some(child), &changes[offset..end], key_of, resolve, alloc)?;
                replace_child(children, &mut output, i, next, alloc);
                offset = end;
            }
            return Ok(match output {
                None => Some(source.clone()),
                Some(children) => stitch(children, alloc),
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
        let output = output.get_or_insert_with(|| page_vec_in(entries.len().max(1), alloc));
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
        {
            let (max, levels) = compact_geometry1642::<K, V>(n)
                .expect("length of allocated native page stream fits");
            Some(build_compact_in1642(
                &mut output.into_iter(),
                n,
                levels,
                max,
                alloc,
            ))
        }
    })
}
// An insertion/update-only batch never reduces a page's cardinality. Pack
// each affected leaf into balanced same-height siblings, then pack each
// affected parent once. Untouched child roots remain shared. Unlike the
// general delete-capable patch, no cross-height stitching is necessary.
enum UpsertPages1064<K, V, A: MapAllocation1257> {
    One(Link<K, V, A>),
    Many(Vec<Link<K, V, A>, cfmd_allocator::MetadataAllocation>),
}
impl<K, V, A: MapAllocation1257> UpsertPages1064<K, V, A> {
    fn append_to<B: std::alloc::Allocator>(self, output: &mut Vec<Link<K, V, A>, B>) {
        match self {
            Self::One(page) => output.push(page),
            Self::Many(pages) => output.extend(pages),
        }
    }
}
fn pack_upsert_pages1064<K, V, A: MapAllocation1257>(
    len: usize,
    capacity: usize,
    mut build: impl FnMut(usize) -> Link<K, V, A>,
) -> UpsertPages1064<K, V, A> {
    debug_assert!(len > 0);
    let count = len.div_ceil(capacity);
    if count == 1 {
        return UpsertPages1064::One(build(len));
    }
    let mut pages = Vec::with_capacity_in(count, cfmd_allocator::MetadataAllocation);
    for i in 0..count {
        pages.push(build(len / count + usize::from(i < len % count)));
    }
    UpsertPages1064::Many(pages)
}
fn pack_upsert_branches1064<K: Clone, V, A: MapAllocation1257>(
    children: Vec<Link<K, V, A>, cfmd_allocator::MetadataAllocation>,
    alloc: &A,
) -> UpsertPages1064<K, V, A> {
    let len = children.len();
    let mut iter = children.into_iter();
    pack_upsert_pages1064(len, FANOUT, |n| {
        let mut out = page_vec_in(n, alloc);
        out.extend(iter.by_ref().take(n));
        debug_assert_eq!(out.len(), n);
        MapPage::branch(out)
    })
}
fn upsert_page1064<K: Ord + Clone, V: Clone, A: MapAllocation1257, D>(
    source: &Link<K, V, A>,
    changes: &[(K, D)],
    resolve: &mut impl FnMut(&K, Option<&V>, &D) -> V,
    alloc: &A,
) -> UpsertPages1064<K, V, A> {
    if changes.is_empty() {
        return UpsertPages1064::One(source.clone());
    }
    match &source.items {
        PageItems::Leaf(entries) => {
            if let [(key, delta)] = changes {
                let found = entries.binary_search_by(|(k, _)| k.cmp(key));
                let index = match found {
                    Ok(i) | Err(i) => i,
                };
                let consumed = usize::from(found.is_ok());
                let len = entries.len() + 1 - consumed;
                let capacity = leaf_capacity::<K, V>();
                if len <= capacity {
                    let mut out = page_vec_in(len, alloc);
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
                while old < entries.len() && entries[old].0 < *key {
                    old += 1;
                }
                if old == entries.len() || entries[old].0 != *key {
                    added += 1;
                }
            }
            let len = entries.len() + added;
            let mut old = 0;
            let mut change = 0;
            let mut merged = std::iter::from_fn(|| match (entries.get(old), changes.get(change)) {
                (Some((k, v)), Some((next, delta))) => match k.cmp(next) {
                    Ordering::Less => {
                        old += 1;
                        Some((k.clone(), v.clone()))
                    }
                    Ordering::Equal => {
                        old += 1;
                        change += 1;
                        Some((k.clone(), resolve(k, Some(v), delta)))
                    }
                    Ordering::Greater => {
                        change += 1;
                        Some((next.clone(), resolve(next, None, delta)))
                    }
                },
                (Some((k, v)), None) => {
                    old += 1;
                    Some((k.clone(), v.clone()))
                }
                (None, Some((key, delta))) => {
                    change += 1;
                    Some((key.clone(), resolve(key, None, delta)))
                }
                (None, None) => None,
            });
            let pages = pack_upsert_pages1064(len, leaf_capacity::<K, V>(), |n| {
                let mut out = page_vec_in(n, alloc);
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
            let mut output = page_vec_in(children.len(), alloc);
            let mut offset = 0;
            let mut copied = 0;
            while offset < changes.len() {
                let i = copied + child_index(&children.bounds[copied..], &changes[offset].0);
                output.extend(children[copied..i].iter().cloned());
                let child = &children[i];
                let end = if i + 1 == children.len() {
                    changes.len()
                } else {
                    let boundary = &children.bounds[i];
                    offset + changes[offset..].partition_point(|(key, _)| key <= boundary)
                };
                debug_assert!(end > offset);
                upsert_page1064(child, &changes[offset..end], resolve, alloc)
                    .append_to(&mut output);
                offset = end;
                copied = i + 1;
            }
            output.extend(children[copied..].iter().cloned());
            let len = output.len();
            if len <= FANOUT {
                if output.capacity() > FANOUT {
                    output.shrink_to_fit();
                }
                return UpsertPages1064::One(MapPage::branch_owned(Branch::with_previous(
                    output, children,
                )));
            }
            let mut iter = output.into_iter();
            pack_upsert_pages1064(len, FANOUT, |n| {
                let mut out = page_vec_in(n, alloc);
                out.extend(iter.by_ref().take(n));
                debug_assert_eq!(out.len(), n);
                MapPage::branch(out)
            })
        }
    }
}

/// Same ordered leaf/branch union as upsert_page1064. A uniquely owned
/// source page with its original allocator may consume its local arrays;
/// every shared page keeps the existing immutable COW semantics.
fn upsert_owned_page1706<K: Ord + Clone, V: Clone, A: MapAllocation1257, D>(
    mut source: Link<K, V, A>,
    changes: &[(K, D)],
    resolve: &mut impl FnMut(&K, Option<&V>, &D) -> V,
    alloc: &A,
) -> UpsertPages1064<K, V, A> {
    if changes.is_empty() {
        return UpsertPages1064::One(source);
    }
    let compatible = match &source.items {
        PageItems::Leaf(v) => v.allocator().same_owner(alloc),
        PageItems::Branch { children } => children.links.allocator().same_owner(alloc),
    };
    if !compatible {
        return upsert_page1064(&source, changes, resolve, alloc);
    }
    let Some(page) = Arc::get_mut(&mut source) else {
        return upsert_page1064(&source, changes, resolve, alloc);
    };
    match &mut page.items {
        PageItems::Leaf(entries) => {
            let mut cursor = 0;
            let mut added = 0;
            for (key, _) in changes {
                while cursor < entries.len() && entries[cursor].0 < *key {
                    cursor += 1;
                }
                if cursor == entries.len() || entries[cursor].0 != *key {
                    added += 1;
                }
            }
            let len = entries.len() + added;
            let max = leaf_capacity::<K, V>();
            if len <= max {
                if len > entries.capacity() {
                    entries.reserve_exact(added);
                }
                let mut start = 0;
                for (key, delta) in changes {
                    match entries[start..].binary_search_by(|(prior, _)| prior.cmp(key)) {
                        Ok(at) => {
                            let at = start + at;
                            let (k, v) = &entries[at];
                            entries[at].1 = resolve(k, Some(v), delta);
                            start = at + 1;
                        }
                        Err(at) => {
                            let at = start + at;
                            entries.insert(at, (key.clone(), resolve(key, None, delta)));
                            start = at + 1;
                        }
                    }
                }
                page.refresh();
                return UpsertPages1064::One(source);
            }
            // Owned split: move the old elements once in canonical order.
            // The edit callback observes the same present/absent value as
            // the immutable builder but no surviving old value is cloned.
            let mut old = std::mem::replace(entries, page_vec_in(0, alloc))
                .into_iter()
                .peekable();
            let mut edits = changes.iter().peekable();
            let mut merged = std::iter::from_fn(|| match (old.peek(), edits.peek()) {
                (Some((a, _)), Some((b, _))) => match a.cmp(b) {
                    Ordering::Less => old.next(),
                    Ordering::Equal => {
                        let (key, value) = old.next().unwrap();
                        let (_, delta) = edits.next().unwrap();
                        let next = resolve(&key, Some(&value), delta);
                        Some((key, next))
                    }
                    Ordering::Greater => {
                        let (key, delta) = edits.next().unwrap();
                        Some((key.clone(), resolve(key, None, delta)))
                    }
                },
                (Some(_), None) => old.next(),
                (None, Some(_)) => {
                    let (key, delta) = edits.next().unwrap();
                    Some((key.clone(), resolve(key, None, delta)))
                }
                (None, None) => None,
            });
            pack_upsert_pages1064(len, max, |n| {
                let mut out = page_vec_in(n, alloc);
                out.extend(merged.by_ref().take(n));
                debug_assert_eq!(out.len(), n);
                MapPage::leaf(out)
            })
        }
        PageItems::Branch { children } => {
            // Record spans against the unchanged source separators. Earlier
            // splits cannot reassign any edit from a later original child.
            let width = children.len();
            debug_assert!(width <= FANOUT);
            let mut spans = [(0usize, 0usize); FANOUT];
            let mut start = 0usize;
            for (i, key) in children.bounds.iter().enumerate() {
                if start == changes.len() {
                    break;
                }
                let end = if i + 1 == width {
                    changes.len()
                } else {
                    start + changes[start..].partition_point(|(k, _)| k <= key)
                };
                spans[i] = (start, end);
                start = end;
            }
            debug_assert_eq!(start, changes.len());
            let mut shift = 0usize;
            for (i, &(lo, hi)) in spans[..width].iter().enumerate() {
                if lo == hi {
                    continue;
                }
                let at = i + shift;
                let child = children.links.remove(at);
                match upsert_owned_page1706(child, &changes[lo..hi], resolve, alloc) {
                    UpsertPages1064::One(page) => children.links.insert(at, page),
                    UpsertPages1064::Many(pages) => {
                        let n = pages.len();
                        children.links.reserve_exact(n);
                        for (offset, child) in pages.into_iter().enumerate() {
                            children.links.insert(at + offset, child);
                        }
                        shift += n - 1;
                    }
                }
            }
            let len = children.len();
            if len <= FANOUT {
                if len != children.bounds.len()
                    || children
                        .links
                        .iter()
                        .zip(children.bounds.iter())
                        .any(|(page, key)| page.last_key() != key)
                {
                    children.rebuild();
                }
                if children.links.capacity() > FANOUT {
                    children.links.shrink_to_fit();
                }
                page.refresh();
                UpsertPages1064::One(source)
            } else {
                let mut output =
                    std::mem::replace(&mut children.links, page_vec_in(0, alloc)).into_iter();
                pack_upsert_pages1064(len, FANOUT, |n| {
                    let mut part = page_vec_in(n, alloc);
                    part.extend(output.by_ref().take(n));
                    debug_assert_eq!(part.len(), n);
                    MapPage::branch(part)
                })
            }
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
                replace_child(children, &mut output, i, next, &PersistentAllocation);
            }
            match output {
                None => Some(source.clone()),
                Some(children) => stitch(children, &PersistentAllocation),
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct AllocatedOrdMap1257<K, V, A: MapAllocation1257> {
    pub(super) root: Option<Link<K, V, A>>,
    len: usize,
    alloc: A,
}
pub type PersistentOrdMap<K, V> = AllocatedOrdMap1257<K, V, PersistentAllocation>;
#[derive(Debug)]
pub struct PersistentOrdMapStorageProbe<K, V, A: MapAllocation1257 = PersistentAllocation> {
    nodes: OwnedVec<Weak<MapPage<K, V, A>>>,
}
impl<K, V, A: MapAllocation1257> PersistentOrdMapStorageProbe<K, V, A> {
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
impl<K, V, A: MapAllocation1257 + Default> Default for AllocatedOrdMap1257<K, V, A> {
    fn default() -> Self {
        Self {
            root: None,
            len: 0,
            alloc: A::default(),
        }
    }
}
fn walk<K, V, A: MapAllocation1257>(page: &Link<K, V, A>, f: &mut impl FnMut(&Link<K, V, A>)) {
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
    /// Requested allocation geometry of the existing sorted placement
    /// builder: (overlapping new allocation, retained full page layout).
    /// The caller already owns and accounts the staging vector separately.
    pub fn sorted_owned_layout1349(len: usize, capacity: usize) -> Option<(usize, usize)> {
        if len > capacity {
            return None;
        }
        if len == 0 {
            return Some((0, 0));
        }
        let leaf = leaf_capacity::<K, V>();
        let header = MapPage::<K, V>::header_bytes();
        let tuple_bytes = std::mem::size_of::<(K, V)>();
        if len <= leaf && capacity <= leaf {
            return Some((
                header,
                header.checked_add(tuple_bytes.checked_mul(capacity)?)?,
            ));
        }
        fn node<K: Clone, V>(len: usize, max: usize, depth: usize) -> Option<usize> {
            let header = MapPage::<K, V>::header_bytes();
            if depth == 1 {
                return header.checked_add(std::mem::size_of::<(K, V)>().checked_mul(len)?);
            }
            let next = max / FANOUT;
            let fanout = len.div_ceil(next);
            let per = len / fanout;
            let larger = len % fanout;
            let branches = std::mem::size_of::<Link<K, V>>()
                .checked_add(std::mem::size_of::<K>())?
                .checked_mul(fanout)?
                .checked_add(Route::<K, PersistentAllocation>::header_bytes())?;
            let smaller = node::<K, V>(per, next, depth - 1)?.checked_mul(fanout - larger)?;
            let larger = if larger == 0 {
                0
            } else {
                node::<K, V>(per + 1, next, depth - 1)?.checked_mul(larger)?
            };
            header
                .checked_add(branches)?
                .checked_add(smaller)?
                .checked_add(larger)
        }
        let mut max = leaf;
        let mut depth = 1;
        while max < len {
            max = max.checked_mul(FANOUT)?;
            depth += 1;
        }
        let retained = node::<K, V>(len, max, depth)?;
        Some((retained, retained))
    }
    pub fn from_sorted_unique_owned(entries: Vec<(K, V)>) -> Option<Self> {
        Self::try_from_sorted_unique_owned1352(entries, |a, b| {
            Ok::<_, std::convert::Infallible>(a.cmp(b))
        })
        .unwrap()
    }
    /// Admit each adjacency with the same K ordering used to sort this
    /// private roster. An error cannot allocate a partial retained tree.
    pub fn try_from_sorted_unique_owned1352<E>(
        entries: Vec<(K, V)>,
        mut compare: impl FnMut(&K, &K) -> Result<std::cmp::Ordering, E>,
    ) -> Result<Option<Self>, E> {
        for pair in entries.windows(2) {
            if !compare(&pair[0].0, &pair[1].0)?.is_lt() {
                return Ok(None);
            }
        }
        let len = entries.len();
        if len > 0
            && len <= leaf_capacity::<K, V>()
            && entries.capacity() <= leaf_capacity::<K, V>()
        {
            return Ok(Some(Self {
                root: Some(MapPage::leaf(PersistentAllocation::adopt(entries))),
                len,
                alloc: PersistentAllocation,
            }));
        }
        Ok(Some(Self {
            root: build_root(entries.into_iter(), len),
            len,
            alloc: PersistentAllocation,
        }))
    }
    /// Builds persistent pages directly from caller-owned staging.
    pub fn from_sorted_unique_in1059<A: std::alloc::Allocator>(
        entries: Vec<(K, V), A>,
    ) -> Option<Self> {
        if entries.windows(2).any(|p| p[0].0 >= p[1].0) {
            return None;
        }
        let len = entries.len();
        Some(Self {
            root: build_root(entries.into_iter(), len),
            len,
            alloc: PersistentAllocation,
        })
    }

    /// Publish an exact sorted stream without staging a second array of entries.
    /// Both declared length and global strict key order are verified.
    pub fn from_sorted_unique_stream1079(
        mut entries: impl Iterator<Item = (K, V)>,
        len: usize,
    ) -> Option<Self> {
        let root = if len == 0 {
            None
        } else {
            let mut max = leaf_capacity::<K, V>();
            let mut height = 1;
            while max < len {
                max = max.checked_mul(FANOUT)?;
                height += 1;
            }
            Some(build_checked(&mut entries, len, height, max)?)
        };
        if entries.next().is_some() {
            return None;
        }
        Some(Self {
            root,
            len,
            alloc: PersistentAllocation,
        })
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
}
impl<K: Ord + Clone, V: Clone, A: MapAllocation1257> AllocatedOrdMap1257<K, V, A> {
    /// Exact sorted unique upserts, without deletions or cross-height joins.
    /// Each touched page is produced once; unchanged roots remain shared.
    /// Reject noncanonical batches before invoking the resolver.
    pub fn upsert_sorted_by1064<D>(
        &mut self,
        changes: &[(K, D)],
        mut resolve: impl FnMut(&K, Option<&V>, &D) -> V,
    ) -> bool {
        if changes.windows(2).any(|p| p[0].0 >= p[1].0)
            || self.len.checked_add(changes.len()).is_none()
        {
            return false;
        }
        if changes.is_empty() {
            return true;
        }
        let root = match self.root.as_ref() {
            None => {
                let (max, levels) = compact_geometry1642::<K, V>(changes.len())
                    .expect("allocated source roster fits");
                build_compact_in1642(
                    &mut changes
                        .iter()
                        .map(|(k, d)| (k.clone(), resolve(k, None, d))),
                    changes.len(),
                    levels,
                    max,
                    &self.alloc,
                )
            }
            Some(source) => {
                let mut pages = upsert_page1064(source, changes, &mut resolve, &self.alloc);
                loop {
                    match pages {
                        UpsertPages1064::One(root) => break root,
                        UpsertPages1064::Many(children) => {
                            pages = pack_upsert_branches1064(children, &self.alloc)
                        }
                    }
                }
            }
        };
        self.len = root.len;
        self.root = Some(root);
        true
    }

    /// Consuming insertion/update-only patch. The resolver is called once
    /// per supplied key in the original strict order; pinned old roots remain
    /// unchanged. An unwind drops only this unpublished owner.
    #[must_use]
    pub fn into_upsert_sorted_by1706<D>(
        mut self,
        changes: &[(K, D)],
        mut resolve: impl FnMut(&K, Option<&V>, &D) -> V,
    ) -> (Self, bool) {
        if changes.windows(2).any(|p| p[0].0 >= p[1].0)
            || self.len.checked_add(changes.len()).is_none()
        {
            return (self, false);
        }
        if changes.is_empty() {
            return (self, true);
        }
        let root = match self.root.take() {
            None => {
                let (max, levels) = compact_geometry1642::<K, V>(changes.len())
                    .expect("allocated source roster fits");
                build_compact_in1642(
                    &mut changes
                        .iter()
                        .map(|(k, d)| (k.clone(), resolve(k, None, d))),
                    changes.len(),
                    levels,
                    max,
                    &self.alloc,
                )
            }
            Some(source) => {
                let mut pages = upsert_owned_page1706(source, changes, &mut resolve, &self.alloc);
                loop {
                    match pages {
                        UpsertPages1064::One(root) => break root,
                        UpsertPages1064::Many(children) => {
                            pages = pack_upsert_branches1064(children, &self.alloc)
                        }
                    }
                }
            }
        };
        self.len = root.len;
        self.root = Some(root);
        (self, true)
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
        let root = patch_page(
            self.root.as_ref(),
            changes,
            &key_of,
            &mut resolve,
            &self.alloc,
        )?;
        self.len = root.as_ref().map_or(0, |p| p.len);
        self.root = root;
        Ok(true)
    }
    pub fn new_in(alloc: A) -> Self {
        Self {
            root: None,
            len: 0,
            alloc,
        }
    }
    /// Choose the fund for future COW edits; shared pages retain their own allocation owner.
    /// One exact compact map over an already staged canonical stream. The
    /// originating allocator owns every new leaf, route and page header; no
    /// page is allocated before the whole-sized request and strict order pass.
    pub fn try_from_sorted_compact_in1642<B: std::alloc::Allocator, E>(
        entries: Vec<(K, V), B>,
        alloc: A,
        mut compare: impl FnMut(&K, &K) -> Result<std::cmp::Ordering, E>,
        admit: impl FnOnce(Option<usize>) -> Result<(), E>,
    ) -> Result<Option<Self>, E> {
        for pair in entries.windows(2) {
            if !compare(&pair[0].0, &pair[1].0)?.is_lt() {
                return Ok(None);
            }
        }
        let len = entries.len();
        if len == 0 {
            admit(Some(0))?;
            return Ok(Some(Self::new_in(alloc)));
        }
        let geometry = compact_geometry1642::<K, V>(len);
        let layout =
            geometry.and_then(|(max, levels)| compact_layout1642::<K, V, A>(len, max, levels));
        admit(layout)?;
        let Some((max, levels)) = geometry.filter(|_| layout.is_some()) else {
            return Ok(None);
        };
        let root = Some(build_compact_in1642(
            &mut entries.into_iter(),
            len,
            levels,
            max,
            &alloc,
        ));
        Ok(Some(Self { root, len, alloc }))
    }
    pub fn append_disjoint_sorted_suffix(&mut self, suffix: Vec<(K, V)>) -> bool {
        self.append_disjoint_sorted_suffix_in1059(suffix)
    }
    pub fn append_disjoint_sorted_suffix_in1059<B: std::alloc::Allocator>(
        &mut self,
        suffix: Vec<(K, V), B>,
    ) -> bool {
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
    pub fn append_disjoint_sorted_keys1682<D>(
        &mut self,
        suffix: &[D],
        key: impl Fn(&D) -> &K,
        mut value: impl FnMut(&D) -> V,
    ) -> bool {
        if suffix.is_empty() {
            return true;
        }
        if suffix.windows(2).any(|p| key(&p[0]) >= key(&p[1]))
            || self
                .root
                .as_ref()
                .is_some_and(|p| p.last_key() >= key(&suffix[0]))
        {
            return false;
        }
        self.append_validated(
            suffix.iter().map(|d| (key(d).clone(), value(d))),
            suffix.len(),
        )
    }
    pub fn remove_sorted_map_keys1682(&mut self, keys: &[K]) -> bool {
        self.try_patch_by(
            keys,
            |key| key,
            |_, prior, _| if prior.is_some() { Ok(None) } else { Err(()) },
        )
        .unwrap_or(false)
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
        let Some((max, levels)) = compact_geometry1642::<K, V>(n) else {
            return false;
        };
        let right = build_compact_in1642(&mut suffix, n, levels, max, &self.alloc);
        self.root = Some(match self.root.clone() {
            None => right,
            Some(left) => {
                let (a, b) = join(left, right, &self.alloc);
                with_split(a, b, &self.alloc)
            }
        });
        self.len = len;
        true
    }
    pub fn compact_requested_layout1655(len: usize) -> Option<usize> {
        if len == 0 {
            return Some(0);
        }
        let (max, levels) = compact_geometry1642::<K, V>(len)?;
        compact_layout1642::<K, V, A>(len, max, levels)
    }
    /// Exact-length sorted stream into the same admitted native page builder.
    /// No locator roster is needed when source handles are already monotone.
    pub fn from_sorted_compact_stream1655(
        mut stream: impl Iterator<Item = (K, V)>,
        len: usize,
        alloc: A,
    ) -> Option<Self>
    where
        K: Ord,
    {
        let root = if len == 0 {
            None
        } else {
            let (max, levels) = compact_geometry1642::<K, V>(len)?;
            Some(build_checked_in1655(&mut stream, len, levels, max, &alloc)?)
        };
        if stream.next().is_some() {
            return None;
        }
        Some(Self { root, len, alloc })
    }
    pub fn try_from_sorted_stream1672<E>(
        mut entries: impl Iterator<Item = Result<(K, V), E>>,
        len: usize,
        alloc: A,
        mut compare: impl FnMut(&K, &K) -> Result<std::cmp::Ordering, E>,
        admit: impl FnOnce(Option<usize>) -> Result<(), E>,
    ) -> Result<Option<Self>, E> {
        if len == 0 {
            admit(Some(0))?;
            return Ok(entries
                .next()
                .transpose()?
                .is_none()
                .then(|| Self::new_in(alloc)));
        }
        let geometry = compact_geometry1642::<K, V>(len);
        let layout =
            geometry.and_then(|(max, levels)| compact_layout1642::<K, V, A>(len, max, levels));
        admit(layout)?;
        let Some((max, levels)) = geometry.filter(|_| layout.is_some()) else {
            return Ok(None);
        };
        let Some(root) =
            build_fallible_stream1672(&mut entries, len, levels, max, &alloc, &mut compare)?
        else {
            return Ok(None);
        };
        if entries.next().transpose()?.is_some() {
            return Ok(None);
        }
        Ok(Some(Self {
            root: Some(root),
            len,
            alloc,
        }))
    }
    pub fn set_allocator1257(&mut self, alloc: A) {
        self.alloc = alloc;
    }
    pub fn allocator1257(&self) -> &A {
        &self.alloc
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
        let Some(root) = self.root.as_ref() else {
            return self.insert_known1298(key, value, None, stage);
        };
        let route = search_path(root, &key);
        self.insert_known1298(key, value, Some(route), stage)
    }
    fn insert_known1298(
        &mut self,
        key: K,
        value: V,
        route: Option<SearchPath>,
        stage: bool,
    ) -> Option<V> {
        diagnostics::map_insert_call();
        let Some(root) = self.root.as_mut() else {
            debug_assert!(route.is_none());
            let mut v = page_vec_in(1, &self.alloc);
            v.push((key, value));
            self.root = Some(MapPage::leaf(v));
            self.len = 1;
            return None;
        };
        let route = route.expect("route of existing original root");
        let structural = route.insert_changes_boundary();
        let old = if structural && stage {
            // Structural changes can clone new separators after the leaf edit.
            // Publish only once the complete staged root is coherent.
            let mut staged = root.clone();
            let (old, split, _) = insert_at(
                &mut staged,
                route.branches(),
                route.slot,
                route.present,
                key,
                value,
                &self.alloc,
            );
            *root = with_split(staged, split, &self.alloc);
            old
        } else {
            let (old, split, _) = insert_at(
                root,
                route.branches(),
                route.slot,
                route.present,
                key,
                value,
                &self.alloc,
            );
            if let Some(split) = split {
                *root = with_split(root.clone(), Some(split), &self.alloc);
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
        let route = self.root.as_deref().map(|root| search_path(root, key));
        self.remove_known1298(route, stage)
    }
    fn remove_known1298(&mut self, route: Option<SearchPath>, stage: bool) -> Option<V> {
        diagnostics::map_remove_call();
        let route = route?;
        let root = self.root.as_mut().expect("route of existing original root");
        if !route.present {
            return None;
        }
        let structural = route.remove_changes_boundary();
        let old = if structural && stage {
            // Both separator and sibling COW clones may panic. The original
            // root remains authoritative until the staged edit succeeds.
            let mut staged = root.clone();
            let (old, _) = remove_at(&mut staged, route.branches(), route.slot, true, &self.alloc);
            *root = staged;
            old
        } else {
            remove_at(root, route.branches(), route.slot, structural, &self.alloc).0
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
    /// One fallible comparator descent, exact layout derived from that same
    /// immutable path, then no key inspection while editing copied pages.
    /// Compare must implement K order; admission can reject before any edit.
    /// As with the existing consuming path, an unwind discards the private map.
    pub fn try_insert_admitted1298<E>(
        &mut self,
        key: K,
        value: V,
        mut compare: impl FnMut(&K, &K) -> Result<std::cmp::Ordering, E>,
        admit: impl FnOnce(Option<usize>) -> Result<(), E>,
    ) -> Result<Option<V>, E> {
        let route = self
            .root
            .as_deref()
            .map(|root| try_search_path1298(root, &mut |candidate| compare(candidate, &key)))
            .transpose()?;
        let copies = if let Some(route) = &route {
            self.edit_route_layout1298(route, true, false)
        } else {
            Some(0)
        };
        admit(copies)?;
        let mut private = Self::new_in(self.alloc.clone());
        std::mem::swap(self, &mut private);
        let old = private.insert_known1298(key, value, route, false);
        *self = private;
        Ok(old)
    }
    /// As above, with a single mutable state shared by comparing and reserving.
    pub fn try_insert_state1666<S, E>(
        &mut self,
        key: K,
        value: V,
        state: &mut S,
        mut compare: impl FnMut(&mut S, &K, &K) -> Result<std::cmp::Ordering, E>,
        admit: impl FnOnce(&mut S, Option<usize>) -> Result<(), E>,
    ) -> Result<Option<V>, E> {
        let route = self
            .root
            .as_deref()
            .map(|root| try_search_path1298(root, &mut |candidate| compare(state, candidate, &key)))
            .transpose()?;
        let copies = if let Some(route) = &route {
            self.edit_route_layout1298(route, true, false)
        } else {
            Some(0)
        };
        admit(state, copies)?;
        let mut private = Self::new_in(self.alloc.clone());
        std::mem::swap(self, &mut private);
        let old = private.insert_known1298(key, value, route, false);
        *self = private;
        Ok(old)
    }
    pub fn try_remove_state1666<S, E>(
        &mut self,
        key: &K,
        state: &mut S,
        mut compare: impl FnMut(&mut S, &K, &K) -> Result<std::cmp::Ordering, E>,
        admit: impl FnOnce(&mut S, Option<usize>) -> Result<(), E>,
    ) -> Result<Option<V>, E> {
        let route = self
            .root
            .as_deref()
            .map(|root| try_search_path1298(root, &mut |candidate| compare(state, candidate, key)))
            .transpose()?;
        let Some(route) = route.filter(|route| route.present) else {
            return Ok(None);
        };
        let boundary = route.remove_changes_boundary();
        admit(
            state,
            self.edit_route_layout1298(&route, boundary, boundary),
        )?;
        let mut private = Self::new_in(self.alloc.clone());
        std::mem::swap(self, &mut private);
        let old = private.remove_known1298(Some(route), false);
        *self = private;
        Ok(old)
    }
    pub fn try_remove_admitted1298<E>(
        &mut self,
        key: &K,
        mut compare: impl FnMut(&K, &K) -> Result<std::cmp::Ordering, E>,
        admit: impl FnOnce(Option<usize>) -> Result<(), E>,
    ) -> Result<Option<V>, E> {
        let route = self
            .root
            .as_deref()
            .map(|root| try_search_path1298(root, &mut |candidate| compare(candidate, key)))
            .transpose()?;
        let Some(route) = route.filter(|route| route.present) else {
            return Ok(None);
        };
        let boundary = route.remove_changes_boundary();
        admit(self.edit_route_layout1298(&route, boundary, boundary))?;
        let mut private = Self::new_in(self.alloc.clone());
        std::mem::swap(self, &mut private);
        let old = private.remove_known1298(Some(route), false);
        *self = private;
        Ok(old)
    }
    pub fn try_get_mut_admitted1298<Q: ?Sized, E>(
        &mut self,
        key: &Q,
        mut compare: impl FnMut(&K, &Q) -> Result<std::cmp::Ordering, E>,
        admit: impl FnOnce(Option<usize>) -> Result<(), E>,
    ) -> Result<Option<&mut V>, E> {
        let Some(root) = self.root.as_deref() else {
            return Ok(None);
        };
        let route = try_search_path1298(root, &mut |candidate| compare(candidate, key))?;
        if !route.present {
            return Ok(None);
        }
        admit(self.edit_route_layout1298(&route, false, false))?;
        let root = self.root.as_mut().expect("same original root");
        Ok(Some(get_mut_at(
            root,
            route.branches(),
            route.slot,
            &self.alloc,
        )))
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
    pub fn try_get_by1276<E>(
        &self,
        mut compare: impl FnMut(&K) -> Result<std::cmp::Ordering, E>,
    ) -> Result<Option<(&K, &V)>, E> {
        match self.root.as_deref() {
            Some(page) => try_lookup1276(page, &mut compare),
            None => Ok(None),
        }
    }

    /// Maximum callback count for one binary-search descent. The extra call
    /// above the base-2 bit width covers the final equality probe.
    pub fn lookup_comparison_bound1276(&self) -> usize {
        let Some(root) = self.root.as_ref() else {
            return 0;
        };
        let probes = |maximum: usize| 1 + usize::BITS as usize - maximum.leading_zeros() as usize;
        (usize::from(root.height) - 1) * probes(FANOUT) + probes(leaf_capacity::<K, V>())
    }
    /// Borrow a leaf of the immutable root for sequential verification.
    pub fn leaf_entries1101(&self, key: &K) -> Option<&[(K, V)]> {
        let mut page = self.root.as_deref()?;
        loop {
            match &page.items {
                PageItems::Leaf(entries) => return Some(entries),
                PageItems::Branch { children } => {
                    page = &children[child_index(&children.bounds, key)];
                }
            }
        }
    }
    pub fn get_mut<Q: Ord + ?Sized>(&mut self, key: &Q) -> Option<&mut V>
    where
        K: Borrow<Q>,
    {
        let root = self.root.as_mut()?;
        let route = search_path(root, key);
        if !route.present {
            return None;
        }
        Some(get_mut_at(root, route.branches(), route.slot, &self.alloc))
    }
    pub fn pin_entry1266<Q: Ord + ?Sized>(&self, key: &Q) -> Option<OrdMapEntryPin1266<K, V, A>>
    where
        K: Borrow<Q>,
    {
        let mut page = self.root.as_ref()?;
        loop {
            match &page.items {
                PageItems::Leaf(entries) => {
                    let slot = entries
                        .binary_search_by(|(candidate, _)| candidate.borrow().cmp(key))
                        .ok()?;
                    return Some(OrdMapEntryPin1266 {
                        page: Arc::clone(page),
                        slot,
                    });
                }
                PageItems::Branch { children } => {
                    page = &children[child_index(&children.bounds, key)]
                }
            }
        }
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
    /// One fallible comparator route followed by ordinal arithmetic over
    /// that exact private path; no second search or post-refusal key read.
    pub fn try_rank_before1336<E>(
        &self,
        mut compare: impl FnMut(&K) -> Result<std::cmp::Ordering, E>,
    ) -> Result<usize, E> {
        let Some(mut page) = self.root.as_deref() else {
            return Ok(0);
        };
        let path = try_search_path1298(page, &mut compare)?;
        let mut rank = path.slot;
        for &slot in path.branches() {
            let PageItems::Branch { children } = &page.items else {
                unreachable!("certified branch path")
            };
            let slot = usize::from(slot);
            rank += children[..slot].iter().map(|p| p.len).sum::<usize>();
            page = &children[slot];
        }
        Ok(rank)
    }
    /// Certify rank and return its exact native member in one comparator route.
    /// Each prefix-child length is inspected only after its scalar charge.
    pub fn try_rank_entry1660<S, E>(
        &self,
        state: &mut S,
        mut compare: impl FnMut(&mut S, &K) -> Result<std::cmp::Ordering, E>,
        mut inspect: impl FnMut(&mut S) -> Result<(), E>,
    ) -> Result<Option<(usize, &K, &V)>, E> {
        let Some(mut page) = self.root.as_deref() else {
            return Ok(None);
        };
        let path = try_search_path1298(page, &mut |candidate| compare(state, candidate))?;
        if !path.present {
            return Ok(None);
        }
        let mut rank = path.slot;
        for &slot in path.branches() {
            let PageItems::Branch { children } = &page.items else {
                unreachable!("rank path")
            };
            let slot = usize::from(slot);
            for child in &children[..slot] {
                inspect(state)?;
                rank += child.len;
            }
            page = &children[slot];
        }
        let PageItems::Leaf(entries) = &page.items else {
            unreachable!("rank leaf")
        };
        let (key, value) = &entries[path.slot];
        Ok(Some((rank, key, value)))
    }
    /// Rank-select without a second key lookup, with actual directory probes.
    pub fn try_entry_at_rank1660<E>(
        &self,
        mut rank: usize,
        mut inspect: impl FnMut() -> Result<(), E>,
    ) -> Result<Option<(&K, &V)>, E> {
        let Some(mut page) = self.root.as_deref() else {
            return Ok(None);
        };
        if rank >= page.len {
            return Ok(None);
        }
        loop {
            match &page.items {
                PageItems::Leaf(entries) => {
                    inspect()?;
                    return Ok(entries.get(rank).map(|(k, v)| (k, v)));
                }
                PageItems::Branch { children } => {
                    let mut next = None;
                    for child in children.iter() {
                        inspect()?;
                        if rank < child.len {
                            next = Some(child.as_ref());
                            break;
                        }
                        rank -= child.len;
                    }
                    page = next.expect("rank inside directory entropy");
                }
            }
        }
    }
    /// Rank of the first key for which a monotone predicate is false.
    /// Descends the existing upper-bound directory without constructing a key.
    pub fn partition_point_keys1210(&self, mut before: impl FnMut(&K) -> bool) -> usize {
        let Some(mut page) = self.root.as_deref() else {
            return 0;
        };
        let mut rank = 0;
        loop {
            match &page.items {
                PageItems::Leaf(entries) => {
                    return rank + entries.partition_point(|(k, _)| before(k));
                }
                PageItems::Branch { children } => {
                    let i = children.bounds.partition_point(&mut before);
                    if i == children.len() {
                        return rank + page.len;
                    }
                    rank += children[..i].iter().map(|p| p.len).sum::<usize>();
                    page = &children[i];
                }
            }
        }
    }
    /// Consume sorted membership labels without restarting a root search for
    /// adjacent entries. Gaps seek by the canonical key and compute rank in
    /// that same descent. Nonmonotone calls are also exact.
    pub fn rank_cursor1190(&self) -> impl FnMut(&K) -> Option<usize> + '_ {
        let root = self.root.as_deref();
        let mut cursor = Cursor::<K, V, false, A>::new(root);
        let mut next = 0usize;
        move |key| {
            let rank = if cursor.entry().is_some_and(|(k, _)| k == key) {
                next
            } else {
                cursor.seek_key1190(root, key)?
            };
            cursor.advance();
            next = rank + 1;
            Some(rank)
        }
    }
    pub fn entry_at_rank1189(&self, rank: usize) -> Option<(&K, &V)> {
        self.root.as_deref()?.entry_at_rank(rank)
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
    /// Requested structural layout upper bound for one consuming insertion into
    /// a privately owned map. Nested allocations of K/V are not included.
    /// A unique insertion can grow one backing array or split one page per
    /// level, rebuild both bounds arrays, and create one new root. Four full
    /// page layouts per level cover these requests, including old/new overlap.
    pub fn private_insert_layout_bound1240(&self) -> Option<usize> {
        Self::private_insert_layout_at_height1240(
            self.root.as_ref().map_or(0, |p| usize::from(p.height)),
        )
    }
    /// A balanced nonempty tree of height h has at least 2^(h-1)
    /// entries. Used to pre-admit a private map with a known insertion count.
    pub fn private_insert_layout_for_entries1240(max_entries: usize) -> Option<usize> {
        Self::private_insert_layout_at_height1240(
            (usize::BITS - max_entries.leading_zeros()) as usize,
        )
    }
    fn maximum_page_layout1256() -> Option<usize> {
        use std::alloc::Layout;
        let leaf = MapPage::<K, V, A>::header_bytes().checked_add(
            Layout::array::<(K, V)>(leaf_capacity::<K, V>())
                .ok()?
                .size(),
        )?;
        let bounds_header = Route::<K, A>::header_bytes();
        let branch = MapPage::<K, V, A>::header_bytes()
            .checked_add(Layout::array::<Link<K, V, A>>(FANOUT).ok()?.size())?
            .checked_add(bounds_header)?
            .checked_add(Layout::array::<K>(FANOUT).ok()?.size())?;
        Some(leaf.max(branch))
    }
    fn private_insert_layout_at_height1240(height: usize) -> Option<usize> {
        Self::maximum_page_layout1256()?
            .checked_mul(4)?
            .checked_mul(height.checked_add(1)?)
    }
    // Insertion/removal-built trees have at least two root children and
    // half-full nonroot pages. This is not a bound for arbitrary tree builders.
    fn edit_height_for_entries1256(entries: usize) -> Option<usize> {
        if entries == 0 {
            return Some(0);
        }
        let mut height = 1usize;
        let mut minimum = (leaf_capacity::<K, V>() / 2).checked_mul(2)?;
        while minimum <= entries {
            height += 1;
            let Some(next) = minimum.checked_mul(FANOUT / 2) else {
                break;
            };
            minimum = next;
        }
        Some(height)
    }
    /// Cumulative requested layout for one consuming removal: at each level
    /// at most the path and one adjacent sibling are copied, one backing array
    /// grows, and the two sibling routes plus the parent route can be rebuilt.
    /// Six maximum page layouts per level cover these requests conservatively.
    pub fn private_remove_layout_for_entries1256(entries: usize) -> Option<usize> {
        Self::maximum_page_layout1256()?
            .checked_mul(6)?
            .checked_mul(Self::edit_height_for_entries1256(entries)?)
    }
    pub fn private_mut_layout_for_entries1256(entries: usize) -> Option<usize> {
        Self::maximum_page_layout1256()?.checked_mul(Self::edit_height_for_entries1256(entries)?)
    }
    pub fn private_remove_layout1256(&self) -> Option<usize> {
        Self::maximum_page_layout1256()?
            .checked_mul(6)?
            .checked_mul(self.root.as_ref().map_or(0, |p| usize::from(p.height)))
    }
    /// Existing path layouts that may have to be duplicated by a consuming
    /// edit. Shared ancestors make their descendants shared on COW descent.
    /// A boundary edit may also copy an independently shared route array.
    /// Nested K/V allocations are the caller's responsibility.
    pub fn cow_path_layout1245(&self, key: &K, boundary: bool) -> Option<usize> {
        self.edit_path_layout1245(key, boundary, false)
    }
    /// A removal may rebalance with one adjacent sibling at each level.
    pub fn cow_remove_path_layout1245(&self, key: &K) -> Option<usize> {
        let structural = self
            .root
            .as_deref()
            .is_some_and(|p| search_path(p, key).remove_changes_boundary());
        self.edit_path_layout1245(key, structural, structural)
    }
    fn edit_path_layout1245(&self, key: &K, boundary: bool, siblings: bool) -> Option<usize> {
        self.edit_position_layout1298(boundary, siblings, |bounds, _| child_index(bounds, key))
    }
    fn edit_route_layout1298(
        &self,
        route: &SearchPath,
        boundary: bool,
        siblings: bool,
    ) -> Option<usize> {
        self.edit_position_layout1298(boundary, siblings, |_, depth| {
            usize::from(route.children[depth])
        })
    }
    fn edit_position_layout1298(
        &self,
        boundary: bool,
        siblings: bool,
        mut position: impl FnMut(&[K], usize) -> usize,
    ) -> Option<usize> {
        use std::alloc::Layout;
        fn shared<K: Clone, V: Clone, A: MapAllocation1257>(
            page: &Link<K, V, A>,
            alloc: &A,
        ) -> bool {
            !alloc.same_owner(page.allocator())
                || Arc::strong_count(page) != 1
                || Arc::weak_count(page) != 0
        }
        fn own<K, V, A: MapAllocation1257>(
            page: &MapPage<K, V, A>,
            copied: bool,
            boundary: bool,
            alloc: &A,
        ) -> Option<usize> {
            let mut bytes = if copied {
                MapPage::<K, V, A>::header_bytes()
            } else {
                0
            };
            match &page.items {
                PageItems::Leaf(entries) => {
                    if copied {
                        bytes = bytes.checked_add(
                            Layout::array::<(K, V)>(entries.capacity()).ok()?.size(),
                        )?;
                    }
                }
                PageItems::Branch { children } => {
                    if copied {
                        bytes = bytes.checked_add(
                            Layout::array::<Link<K, V, A>>(children.links.capacity())
                                .ok()?
                                .size(),
                        )?;
                    }
                    if copied
                        || boundary
                            && (Arc::strong_count(&children.bounds) != 1
                                || Arc::weak_count(&children.bounds) != 0
                                || !alloc.same_owner(children.bounds.allocator()))
                    {
                        let header = Route::<K, A>::header_bytes();
                        bytes = bytes.checked_add(header)?.checked_add(
                            Layout::array::<K>(children.bounds.capacity()).ok()?.size(),
                        )?;
                    }
                }
            }
            Some(bytes)
        }
        let Some(mut page) = self.root.as_ref() else {
            return Some(0);
        };
        let mut copied = false;
        let mut bytes = 0usize;
        let mut depth = 0;
        loop {
            copied |= shared(page, &self.alloc);
            bytes = bytes.checked_add(own(page, copied, boundary, &self.alloc)?)?;
            match &page.items {
                PageItems::Leaf(_) => return Some(bytes),
                PageItems::Branch { children } => {
                    let i = position(&children.bounds, depth);
                    depth += 1;
                    if siblings && children.len() > 1 {
                        let sibling = &children[if i == 0 { 1 } else { i - 1 }];
                        bytes = bytes.checked_add(own(
                            sibling,
                            copied || shared(sibling, &self.alloc),
                            true,
                            &self.alloc,
                        )?)?;
                    }
                    page = &children[i];
                }
            }
        }
    }
    /// Reachable page-header and backing-capacity estimate, excluding nested K/V heap ownership.
    pub fn estimated_heap_bytes(&self) -> usize {
        self.root.as_ref().map_or(0, |p| p.heap_bytes)
    }
    pub fn iter(&self) -> AllocatedOrdMapIter1257<'_, K, V, A> {
        AllocatedOrdMapIter1257::new(self.root.as_deref(), self.len)
    }
    /// Seek directly to a logical rank using subtree cardinalities.
    pub fn iter_from_rank1103(&self, rank: usize) -> AllocatedOrdMapIter1257<'_, K, V, A> {
        let remaining = self.len.saturating_sub(rank);
        let mut iter = AllocatedOrdMapIter1257::new(self.root.as_deref(), remaining);
        if remaining != 0 {
            iter.front.seek_rank1103(rank);
        }
        iter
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
    /// Identity of the currently pinned immutable page root, for grouping
    /// simultaneous private updates. Only compare within the lifetime of
    /// the roots that were observed; never serialize or use as authority.
    /// Two empty trees share the same identity.
    #[doc(hidden)]
    pub fn rooted_group_key1707(&self) -> usize {
        self.root
            .as_ref()
            .map_or(0, |root| Arc::as_ptr(root).addr())
    }
    /// Independent test/diagnostic inventory of actual native allocations.
    /// A shared separator route is counted once, even across pinned maps.
    /// Does not read the allocator observer's requested/live counters.
    #[doc(hidden)]
    pub fn audit_requested_owners1665(
        &self,
        seen: &mut std::collections::BTreeSet<usize>,
        mut include: impl FnMut(&A) -> bool,
    ) -> usize {
        fn visit<K, V, A: MapAllocation1257>(
            page: &Link<K, V, A>,
            seen: &mut std::collections::BTreeSet<usize>,
            include: &mut impl FnMut(&A) -> bool,
        ) -> usize {
            if !seen.insert(Arc::as_ptr(page) as usize) {
                return 0;
            }
            match &page.items {
                PageItems::Leaf(items) => {
                    if include(items.allocator()) {
                        MapPage::<K, V, A>::header_bytes()
                            + items.capacity() * std::mem::size_of::<(K, V)>()
                    } else {
                        0
                    }
                }
                PageItems::Branch { children } => {
                    let own = if include(children.links.allocator()) {
                        MapPage::<K, V, A>::header_bytes()
                            + children.links.capacity() * std::mem::size_of::<Link<K, V, A>>()
                    } else {
                        0
                    };
                    let route = if seen.insert(Arc::as_ptr(&children.bounds) as usize)
                        && include(children.bounds.allocator())
                    {
                        Route::<K, A>::header_bytes()
                            + children.bounds.capacity() * std::mem::size_of::<K>()
                    } else {
                        0
                    };
                    own + route
                        + children
                            .iter()
                            .map(|p| visit(p, seen, include))
                            .sum::<usize>()
                }
            }
        }
        self.root
            .as_ref()
            .map_or(0, |page| visit(page, seen, &mut include))
    }
    /// Number of reachable immutable pages (not individual entries).
    pub fn structural_node_count(&self) -> usize {
        self.root.as_ref().map_or(0, |p| p.pages)
    }
}
impl<K: Ord + Clone, V: Clone, A: MapAllocation1257> AllocatedOrdMap1257<K, V, A> {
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
    pub fn unique_storage_probe_against(
        &self,
        other: &Self,
    ) -> PersistentOrdMapStorageProbe<K, V, A> {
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
struct Cursor<'a, K, V, const REVERSE: bool, A: MapAllocation1257 = PersistentAllocation> {
    path: [Option<(&'a MapPage<K, V, A>, usize)>; MAX_DEPTH],
    depth: usize,
    page: Option<&'a MapPage<K, V, A>>,
    index: usize,
}
impl<'a, K, V, const R: bool, A: MapAllocation1257> Cursor<'a, K, V, R, A> {
    fn new(root: Option<&'a MapPage<K, V, A>>) -> Self {
        let mut c = Self {
            path: [None; MAX_DEPTH],
            depth: 0,
            page: None,
            index: 0,
        };
        c.set(root);
        c
    }
    fn set(&mut self, page: Option<&'a MapPage<K, V, A>>) {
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
impl<'a, K, V, A: MapAllocation1257> Cursor<'a, K, V, false, A> {
    fn seek_rank1103(&mut self, mut rank: usize) {
        loop {
            let page = self.page.expect("rank inside tree");
            match &page.items {
                PageItems::Leaf(entries) => {
                    debug_assert!(rank < entries.len());
                    self.index = rank;
                    return;
                }
                PageItems::Branch { children } => {
                    let mut index = 0;
                    while rank >= children[index].len {
                        rank -= children[index].len;
                        index += 1;
                    }
                    self.index = index;
                    self.descend();
                }
            }
        }
    }
    fn seek_key1190(&mut self, root: Option<&'a MapPage<K, V, A>>, key: &K) -> Option<usize>
    where
        K: Ord,
    {
        self.depth = 0;
        self.set(root);
        let mut rank = 0;
        loop {
            let page = self.page?;
            match &page.items {
                PageItems::Leaf(entries) => {
                    let i = match entries.binary_search_by(|(k, _)| k.cmp(key)) {
                        Ok(i) => i,
                        Err(_) => {
                            self.set(None);
                            return None;
                        }
                    };
                    self.index = i;
                    return Some(rank + i);
                }
                PageItems::Branch { children } => {
                    let i = child_index(&children.bounds, key);
                    rank += children[..i].iter().map(|p| p.len).sum::<usize>();
                    self.index = i;
                    self.descend();
                }
            }
        }
    }
    fn first_key(&self) -> Option<&'a K> {
        let p = self.page?;
        Some(match &p.items {
            PageItems::Leaf(v) => &v[self.index].0,
            PageItems::Branch { .. } => &p.first().0,
        })
    }
}
impl<K: Ord + Clone, V: Clone + PartialEq, A: MapAllocation1257> AllocatedOrdMap1257<K, V, A> {
    pub fn visit_exact_changes(
        &self,
        other: &Self,
        mut visit: impl FnMut(&K, Option<&V>, Option<&V>),
    ) {
        let _ = self.try_visit_exact_changes(other, |key, before, after| {
            visit(key, before, after);
            std::ops::ControlFlow::<()>::Continue(())
        });
    }

    /// The caller can stop the physical cursor at the first rejected edit;
    /// neither later value equality nor callbacks can run after Break.
    pub fn try_visit_exact_changes<B>(
        &self,
        other: &Self,
        visit: impl FnMut(&K, Option<&V>, Option<&V>) -> std::ops::ControlFlow<B>,
    ) -> std::ops::ControlFlow<B> {
        self.try_compare_storage_changes1546(other, |a, b| a == b, visit)
    }
}
impl<K: Ord + Clone, V: Clone, A: MapAllocation1257> AllocatedOrdMap1257<K, V, A> {
    /// Enumerate discrepancies only in pages whose immutable owners differ.
    /// Pointer identity is a valid, stricter caller-supplied equivalence.
    pub fn try_compare_storage_changes1546<B>(
        &self,
        other: &Self,
        mut equivalent: impl FnMut(&V, &V) -> bool,
        mut visit: impl FnMut(&K, Option<&V>, Option<&V>) -> std::ops::ControlFlow<B>,
    ) -> std::ops::ControlFlow<B> {
        let mut a = Cursor::<K, V, false, A>::new(self.root.as_deref());
        let mut b = Cursor::<K, V, false, A>::new(other.root.as_deref());
        loop {
            match (a.page, b.page) {
                (None, None) => return std::ops::ControlFlow::Continue(()),
                (Some(x), None) => match &x.items {
                    PageItems::Leaf(items) => {
                        for (k, v) in &items[a.index..] {
                            visit(k, Some(v), None)?;
                        }
                        a.next_page();
                    }
                    PageItems::Branch { .. } => a.descend(),
                },
                (None, Some(y)) => match &y.items {
                    PageItems::Leaf(items) => {
                        for (k, v) in &items[b.index..] {
                            visit(k, None, Some(v))?;
                        }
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
                                Ordering::Less => {
                                    visit(k, Some(v), None)?;
                                    i += 1;
                                }
                                Ordering::Greater => {
                                    visit(l, None, Some(w))?;
                                    j += 1;
                                }
                                Ordering::Equal => {
                                    if !equivalent(v, w) {
                                        visit(k, Some(v), Some(w))?;
                                    }
                                    i += 1;
                                    j += 1;
                                }
                            }
                        }
                        if i == xs.len() {
                            a.next_page();
                        } else {
                            a.index = i;
                        }
                        if j == ys.len() {
                            b.next_page();
                        } else {
                            b.index = j;
                        }
                        continue;
                    }
                    match a.first_key().unwrap().cmp(b.first_key().unwrap()) {
                        Ordering::Less => {
                            if x.height > 1 {
                                a.descend();
                            } else {
                                let PageItems::Leaf(xs) = &x.items else {
                                    unreachable!()
                                };
                                let (k, v) = &xs[a.index];
                                visit(k, Some(v), None)?;
                                a.advance();
                            }
                        }
                        Ordering::Greater => {
                            if y.height > 1 {
                                b.descend();
                            } else {
                                let PageItems::Leaf(ys) = &y.items else {
                                    unreachable!()
                                };
                                let (k, v) = &ys[b.index];
                                visit(k, None, Some(v))?;
                                b.advance();
                            }
                        }
                        Ordering::Equal => {
                            if x.height >= y.height && x.height > 1 {
                                a.descend();
                            }
                            if y.height >= x.height && y.height > 1 {
                                b.descend();
                            }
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

impl<K: Ord + Clone + PartialEq, V: Clone + PartialEq, A: MapAllocation1257> PartialEq
    for AllocatedOrdMap1257<K, V, A>
{
    fn eq(&self, other: &Self) -> bool {
        if self.len != other.len {
            return false;
        }
        if self.shares_root_with(other) {
            return true;
        }
        self.try_visit_exact_changes(other, |_, _, _| std::ops::ControlFlow::Break(()))
            .is_continue()
    }
}

impl<K: Ord + Clone + Eq, V: Clone + Eq, A: MapAllocation1257> Eq for AllocatedOrdMap1257<K, V, A> {}

impl<K: Ord + Clone, V: Clone, A: MapAllocation1257> std::ops::Index<&K>
    for AllocatedOrdMap1257<K, V, A>
{
    type Output = V;

    fn index(&self, index: &K) -> &Self::Output {
        self.get(index).expect("persistent map key not found")
    }
}

impl<'a, K: Ord + Clone, V: Clone, A: MapAllocation1257> IntoIterator
    for &'a AllocatedOrdMap1257<K, V, A>
{
    type Item = (&'a K, &'a V);
    type IntoIter = AllocatedOrdMapIter1257<'a, K, V, A>;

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
        if range.start > range.end {
            return false;
        }
        if range.start == range.end {
            return true;
        }
        if self
            .entries
            .root
            .as_ref()
            .is_some_and(|p| *p.last_key() >= range.start)
        {
            return false;
        }
        let Ok(n) = usize::try_from(range.end - range.start) else {
            return false;
        };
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
                alloc: PersistentAllocation,
                root: build_root(values.into_iter().map(|v| (v, ())), len),
                len,
            },
        })
    }

    /// Build directly from a borrowed canonical coordinate stream.
    pub fn from_sorted_unique_by1065<D>(values: &[D], key: impl Fn(&D) -> &T) -> Option<Self> {
        if values.windows(2).any(|p| key(&p[0]) >= key(&p[1])) {
            return None;
        }
        Some(Self {
            entries: PersistentOrdMap {
                alloc: PersistentAllocation,
                root: build_root(values.iter().map(|v| (key(v).clone(), ())), values.len()),
                len: values.len(),
            },
        })
    }

    /// Exact borrowed suffix; final persistent pages own the only copied keys.
    pub fn append_disjoint_sorted_by1065<D>(
        &mut self,
        values: &[D],
        key: impl Fn(&D) -> &T,
    ) -> bool {
        if values.is_empty() {
            return true;
        }
        if values.windows(2).any(|p| key(&p[0]) >= key(&p[1]))
            || self
                .entries
                .root
                .as_ref()
                .is_some_and(|p| p.last_key() >= key(&values[0]))
        {
            return false;
        }
        self.entries
            .append_validated(values.iter().map(|v| (key(v).clone(), ())), values.len())
    }

    pub fn append_disjoint_sorted_suffix(&mut self, values: Vec<T>) -> bool {
        self.append_disjoint_sorted_suffix_in1059(values)
    }
    pub fn append_disjoint_sorted_suffix_in1059<A: std::alloc::Allocator>(
        &mut self,
        values: Vec<T, A>,
    ) -> bool {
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
            for value in removed {
                self.remove(value);
            }
        }
        if inserted.is_empty() {
            return;
        }
        if let [value] = inserted {
            self.insert(value.clone());
            return;
        }
        if inserted.windows(2).all(|p| p[0] < p[1])
            && self
                .entries
                .root
                .as_ref()
                .is_none_or(|p| p.last_key() < &inserted[0])
            && self
                .entries
                .append_validated(inserted.iter().cloned().map(|v| (v, ())), inserted.len())
        {
            return;
        }
        self.extend(inserted.iter().cloned());
    }

    pub fn apply_sorted_membership_by1059<D>(
        &mut self,
        changes: &[D],
        key: impl Fn(&D) -> &T,
        present: impl Fn(&D) -> bool,
    ) -> bool {
        if changes.windows(2).any(|p| key(&p[0]) >= key(&p[1]))
            || changes
                .iter()
                .any(|edit| self.contains(key(edit)) == present(edit))
        {
            return false;
        }
        for edit in changes {
            if present(edit) {
                self.insert(key(edit).clone());
            } else {
                self.remove(key(edit));
            }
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

    pub fn iter_from_rank1103(&self, rank: usize) -> <&Self as IntoIterator>::IntoIter {
        fn key_only<'a, T>((key, ()): (&'a T, &'a ())) -> &'a T {
            key
        }
        self.entries.iter_from_rank1103(rank).map(key_only::<T>)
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

pub type PersistentOrdMapIter<'a, K, V> = AllocatedOrdMapIter1257<'a, K, V, PersistentAllocation>;
pub struct AllocatedOrdMapIter1257<'a, K, V, A: MapAllocation1257> {
    front: Cursor<'a, K, V, false, A>,
    back: Cursor<'a, K, V, true, A>,
    remaining: usize,
}
impl<'a, K, V, A: MapAllocation1257> AllocatedOrdMapIter1257<'a, K, V, A> {
    fn new(root: Option<&'a MapPage<K, V, A>>, remaining: usize) -> Self {
        Self {
            front: Cursor::new(root),
            back: Cursor::new(root),
            remaining,
        }
    }
}
impl<'a, K, V, A: MapAllocation1257> Iterator for AllocatedOrdMapIter1257<'a, K, V, A> {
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
impl<K, V, A: MapAllocation1257> DoubleEndedIterator for AllocatedOrdMapIter1257<'_, K, V, A> {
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
impl<K, V, A: MapAllocation1257> ExactSizeIterator for AllocatedOrdMapIter1257<'_, K, V, A> {}

#[cfg(test)]
mod sparse_batch_proofs {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn cont1245_cow_path_reservations_cover_reachable_union() {
        use std::{alloc::Layout, collections::BTreeSet};
        fn union(maps: &[&PersistentOrdMap<i32, i32>]) -> usize {
            fn visit(
                page: &Link<i32, i32>,
                pages: &mut BTreeSet<usize>,
                bounds: &mut BTreeSet<usize>,
            ) -> usize {
                if !pages.insert(Arc::as_ptr(page) as usize) {
                    return 0;
                }
                let mut n = MapPage::<i32, i32>::header_bytes();
                match &page.items {
                    PageItems::Leaf(v) => n += v.capacity() * std::mem::size_of::<(i32, i32)>(),
                    PageItems::Branch { children } => {
                        n += children.links.capacity() * std::mem::size_of::<Link<i32, i32>>();
                        if bounds.insert(Arc::as_ptr(&children.bounds) as usize) {
                            n += Layout::new::<[usize; 2]>()
                                .extend(Layout::new::<OwnedVec<i32>>())
                                .unwrap()
                                .0
                                .pad_to_align()
                                .size()
                                + children.bounds.capacity() * std::mem::size_of::<i32>();
                        }
                        for child in children.iter() {
                            n += visit(child, pages, bounds);
                        }
                    }
                }
                n
            }
            let mut pages = BTreeSet::new();
            let mut bounds = BTreeSet::new();
            maps.iter()
                .filter_map(|m| m.root.as_ref())
                .map(|p| visit(p, &mut pages, &mut bounds))
                .sum()
        }
        let mut map = PersistentOrdMap::default();
        let mut expected = BTreeMap::new();
        let mut rng = 1245u64;
        let mut checked = 0;
        let mut max_growth = 0;
        let mut max_reserved = 0;
        for epoch in 0..32 {
            let pinned = map.clone();
            let truth = expected.clone();
            for i in 0..256 {
                rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
                let key = ((rng >> 32) % 2048) as i32;
                let prior = map.estimated_heap_bytes();
                let before = union(&[&map, &pinned]);
                let copies = if i % 3 == 0 && expected.contains_key(&key) {
                    let n = map.cow_remove_path_layout1245(&key).unwrap();
                    let (next, old) = map.into_remove1085(&key);
                    map = next;
                    assert_eq!(old, expected.remove(&key));
                    n
                } else if i % 3 == 1 && expected.contains_key(&key) {
                    let n = map.cow_path_layout1245(&key, false).unwrap();
                    *map.get_mut(&key).unwrap() = epoch;
                    expected.insert(key, epoch);
                    n
                } else {
                    let n = map.cow_path_layout1245(&key, true).unwrap();
                    let (next, old) = map.into_insert1085(key, epoch);
                    map = next;
                    assert_eq!(old, expected.insert(key, epoch));
                    n
                };
                let reserved = copies + map.estimated_heap_bytes().saturating_sub(prior);
                let actual = union(&[&map, &pinned]);
                let growth = actual.saturating_sub(before);
                assert!(
                    growth <= reserved,
                    "epoch={epoch} i={i} growth={growth} reservation={reserved}"
                );
                let signed = actual as i128 - before as i128;
                let layout = copies as i128 + map.estimated_heap_bytes() as i128 - prior as i128;
                assert!(
                    signed <= layout,
                    "epoch={epoch} i={i} signed={signed} layout={layout}"
                );
                max_growth = max_growth.max(growth);
                max_reserved = max_reserved.max(reserved);
                checked += 1;
            }
            assert_eq!(
                map.iter()
                    .map(|(k, v)| (*k, *v))
                    .collect::<BTreeMap<_, _>>(),
                expected
            );
            assert_eq!(
                pinned
                    .iter()
                    .map(|(k, v)| (*k, *v))
                    .collect::<BTreeMap<_, _>>(),
                truth
            );
            assert_page_tree(map.root.as_ref());
            // Delete an entire private successor under a retained predecessor.
            // Structural shrink must not refund bytes still reachable by pins.
            let mut successor = map.clone();
            let mut charged = 0i128;
            for key in expected.keys() {
                let before = union(&[&successor, &map, &pinned]);
                let prior = successor.estimated_heap_bytes();
                let copies = successor.cow_remove_path_layout1245(key).unwrap();
                successor = successor.into_remove1085(key).0;
                let layout =
                    copies as i128 + successor.estimated_heap_bytes() as i128 - prior as i128;
                assert!(union(&[&successor, &map, &pinned]) as i128 - before as i128 <= layout);
                charged += layout;
                assert!(charged >= 0);
            }
            assert!(successor.is_empty());
        }
        println!(
            "CONT1245_COW_UNION edits={checked} max_growth={max_growth} max_reserved={max_reserved} PASS"
        );
    }

    #[test]
    fn cont1240_private_insert_layout_bound() {
        let mut map = PersistentOrdMap::<i32, i32>::default();
        let mut expected = BTreeMap::new();
        for i in 0..8192i32 {
            let key = (i * 4093) % 8192;
            let bound = map.private_insert_layout_bound1240().unwrap();
            assert!(
                bound
                    <= PersistentOrdMap::<i32, i32>::private_insert_layout_for_entries1240(8192)
                        .unwrap()
            );
            let before = map.estimated_heap_bytes();
            map = map.into_insert1085(key, i).0;
            assert!(map.estimated_heap_bytes().saturating_sub(before) <= bound);
            expected.insert(key, i);
        }
        assert_eq!(
            map.iter()
                .map(|(k, v)| (*k, *v))
                .collect::<BTreeMap<_, _>>(),
            expected
        );
        assert_page_tree(map.root.as_ref());
    }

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
                    let changes: Vec<_> = (0..width)
                        .map(|i| {
                            let key = match mode {
                                0 => i * 3 - 31,
                                1 => i * 4,
                                _ => n * 4 + i,
                            };
                            (key, i + width)
                        })
                        .collect();
                    for &(k, d) in &changes {
                        *oracle.entry(k).or_default() += d;
                    }
                    assert!(
                        tree.upsert_sorted_by1064(&changes, |_, old, delta| old
                            .copied()
                            .unwrap_or(0)
                            + delta)
                    );
                    assert_eq!(
                        tree.iter()
                            .map(|(&k, &v)| (k, v))
                            .collect::<BTreeMap<_, _>>(),
                        oracle
                    );
                    assert_eq!(
                        before
                            .iter()
                            .map(|(&k, &v)| (k, v))
                            .collect::<BTreeMap<_, _>>(),
                        old_oracle
                    );
                    assert_page_tree(tree.root.as_ref());
                    for (rank, (&key, value)) in oracle.iter().enumerate() {
                        assert_eq!(tree.rank_of(&key), Some(rank));
                        assert_eq!(tree.key_at_rank(rank), Some(&key));
                        assert_eq!(tree.get(&key), Some(value));
                    }
                }
            }
            let before = tree.clone();
            assert!(
                !tree.upsert_sorted_by1064(&[(1, 1), (1, 2)], |_, _, _| panic!(
                    "duplicate resolved"
                ))
            );
            assert!(
                !tree.upsert_sorted_by1064(&[(2, 1), (1, 2)], |_, _, _| panic!(
                    "unordered resolved"
                ))
            );
            assert_eq!(tree, before);
        }
    }

    #[test]
    fn cont1076_sparse_upsert_routes_only_changed_ranges_and_preserves_old_root() {
        for n in [33, 513, 4096, 16384] {
            let original = (0..n).map(|i| (i * 4_i32, i)).collect::<Vec<_>>();
            let before = PersistentOrdMap::from_sorted_unique_owned(original.clone()).unwrap();
            for changes in [
                vec![(-1, -1)],
                vec![(0, 5)],
                vec![(n * 4, 5)],
                vec![(-1, 1), (n * 2, 2), (n * 4 + 1, 3)],
                (0..n / 2).map(|i| (i * 5, i + 1)).collect(),
            ] {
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
                assert_eq!(
                    resolved,
                    changes.iter().map(|(key, _)| *key).collect::<Vec<_>>()
                );
                assert_eq!(
                    tree.iter()
                        .map(|(&k, &v)| (k, v))
                        .collect::<BTreeMap<_, _>>(),
                    expected
                );
                assert_eq!(
                    before.iter().map(|(&k, &v)| (k, v)).collect::<Vec<_>>(),
                    original
                );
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
                    assert_eq!(
                        node.heap_bytes,
                        MapPage::<i32, i32>::header_bytes()
                            + v.capacity() * std::mem::size_of::<(i32, i32)>()
                    );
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
                                PageItems::Leaf(entries) => {
                                    assert_eq!(&v.bounds[i], &entries.last().unwrap().0);
                                    break;
                                }
                                PageItems::Branch { children } => last = children.last().unwrap(),
                            }
                        }
                        len += n;
                        assert_eq!(h + 1, node.height);
                    }
                    assert_eq!(len, node.len);
                    assert_eq!(node.pages, 1 + v.iter().map(|p| p.pages).sum::<usize>());
                    assert_eq!(
                        node.heap_bytes,
                        MapPage::<i32, i32>::header_bytes()
                            + v.bytes()
                            + v.iter().map(|p| p.heap_bytes).sum::<usize>()
                    );
                    assert!(v.links.capacity() <= node.capacity());
                    assert!(v.windows(2).all(|p| p[0].last_key() < &p[1].first().0));
                }
            }
            (node.len, node.height)
        }
        node.map_or((0, 0), |p| check(p, true))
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
        let left = PersistentOrdMap::from_sorted_unique_owned(
            (0..n).map(|i| (i, Counted(i, calls.clone()))).collect(),
        )
        .unwrap();
        let mut right = PersistentOrdMap::default();
        for i in (0..n).rev() {
            right.insert(i, Counted(i, calls.clone()));
        }
        assert!(left == right);
        calls.store(0, AtomicOrdering::Relaxed);
        right.get_mut(&0).unwrap().0 = -1;
        assert!(left != right);
        assert_eq!(calls.load(AtomicOrdering::Relaxed), 1);
        right.remove(&3);
        right.insert(n, Counted(n, calls.clone()));
        let mut actual = Vec::new();
        left.visit_exact_changes(&right, |k, a, b| {
            actual.push((*k, a.map(|v| v.0), b.map(|v| v.0)))
        });
        assert_eq!(
            actual,
            [
                (0, Some(0), Some(-1)),
                (3, Some(3), None),
                (n, None, Some(n))
            ]
        );
        let empty = PersistentOrdMap::default();
        let mut all = Vec::new();
        empty.visit_exact_changes(&right, |k, a, b| {
            assert!(a.is_none());
            all.push((*k, b.unwrap().0));
        });
        assert!(all.into_iter().eq(right.iter().map(|(k, v)| (*k, v.0))));
    }

    #[test]
    fn cont1077_borrowed_key_mutation_reuses_exact_boundaries() {
        let mut map = PersistentOrdMap::from_sorted_unique_owned(
            (0..4096).map(|i| (format!("{i:08}"), i)).collect(),
        )
        .unwrap();
        let pinned = map.clone();
        for i in (0..4096).step_by(7) {
            let key = format!("{i:08}");
            *map.get_mut(key.as_str()).unwrap() = i + 1;
            assert_eq!(map.get(key.as_str()), Some(&(i + 1)));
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
        assert!(
            map.iter()
                .map(|(k, v)| (k.parse::<i32>().unwrap(), *v))
                .eq((0..4096)
                    .filter(|i| i % 9 != 0)
                    .map(|i| (i, i + i32::from(i % 7 == 0))))
        );
    }

    #[test]
    fn cont1085_consumed_map_mixed_edits_preserve_exact_pinned_roots() {
        let mut map = PersistentOrdMap::<i32, i32>::default();
        let mut expected = std::collections::BTreeMap::new();
        let mut random = 1085_u64;
        let mut pinned = Vec::new();
        for i in 0..16384 {
            random = random.wrapping_mul(6364136223846793005).wrapping_add(1);
            let key = ((random >> 24) % 2048) as i32;
            if i % 127 == 0 {
                pinned.push((map.clone(), expected.clone()));
            }
            let (next, old) = if i % 3 == 0 {
                map.into_remove1085(&key)
            } else {
                map.into_insert1085(key, i)
            };
            let before = if i % 3 == 0 {
                expected.remove(&key)
            } else {
                expected.insert(key, i)
            };
            assert_eq!(old, before);
            map = next;
            if i % 127 == 0 {
                assert!(map.iter().eq(expected.iter()));
                assert_eq!(map.len(), expected.len());
                assert_page_tree(map.root.as_ref());
                for (rank, (k, v)) in expected.iter().enumerate() {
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
        impl PartialEq for Key {
            fn eq(&self, other: &Self) -> bool {
                self.0 == other.0
            }
        }
        impl Eq for Key {}
        impl PartialOrd for Key {
            fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
                Some(self.cmp(other))
            }
        }
        impl Ord for Key {
            fn cmp(&self, other: &Self) -> Ordering {
                self.0.cmp(&other.0)
            }
        }
        let bomb = Arc::new(AtomicI32::new(-1));
        let key = |k| Key(k, bomb.clone());
        let n = 128;
        let published =
            PersistentOrdMap::from_sorted_unique_owned((0..n).map(|k| (key(k), k)).collect())
                .unwrap();
        let candidate = published.clone();
        bomb.store(n, AtomicOrdering::Relaxed);
        assert!(
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(
                || candidate.into_insert1085(key(n), n)
            ))
            .is_err()
        );
        bomb.store(-1, AtomicOrdering::Relaxed);
        let candidate = published.clone();
        bomb.store(n - 2, AtomicOrdering::Relaxed);
        assert!(
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(
                || candidate.into_remove1085(&key(n - 1))
            ))
            .is_err()
        );
        bomb.store(-1, AtomicOrdering::Relaxed);
        assert!(
            published
                .iter()
                .map(|(k, v)| (k.0, *v))
                .eq((0..n).map(|k| (k, k)))
        );
        assert_eq!(published.rank_of(&key(n - 1)), Some(n as usize - 1));
        assert_eq!(published.get(&key(n)), None);
    }

    #[test]
    fn cont1077_separator_key_clone_panic_never_publishes_stale_boundaries() {
        use std::sync::atomic::{AtomicI32, Ordering as AtomicOrdering};
        #[derive(Debug)]
        struct Key(i32, Arc<AtomicI32>);
        impl Clone for Key {
            fn clone(&self) -> Self {
                assert_ne!(
                    self.0,
                    self.1.load(AtomicOrdering::Relaxed),
                    "separator clone panic"
                );
                Self(self.0, self.1.clone())
            }
        }
        impl PartialEq for Key {
            fn eq(&self, other: &Self) -> bool {
                self.0 == other.0
            }
        }
        impl Eq for Key {}
        impl PartialOrd for Key {
            fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
                Some(self.cmp(other))
            }
        }
        impl Ord for Key {
            fn cmp(&self, other: &Self) -> Ordering {
                self.0.cmp(&other.0)
            }
        }
        let bomb = Arc::new(AtomicI32::new(-1));
        let key = |k| Key(k, bomb.clone());
        let n = 128;
        let mut map =
            PersistentOrdMap::from_sorted_unique_owned((0..n).map(|k| (key(k), k)).collect())
                .unwrap();
        bomb.store(n - 2, AtomicOrdering::Relaxed);
        assert!(
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| map.remove(&key(n - 1))))
                .is_err()
        );
        bomb.store(-1, AtomicOrdering::Relaxed);
        assert!(
            map.iter()
                .map(|(k, v)| (k.0, *v))
                .eq((0..n).map(|k| (k, k)))
        );
        assert_eq!(map.len(), n as usize);
        assert_eq!(map.get(&key(n - 1)), Some(&(n - 1)));
        assert_eq!(map.rank_of(&key(n - 1)), Some(n as usize - 1));
        bomb.store(n, AtomicOrdering::Relaxed);
        assert!(
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| map.insert(key(n), n)))
                .is_err()
        );
        bomb.store(-1, AtomicOrdering::Relaxed);
        assert!(
            map.iter()
                .map(|(k, v)| (k.0, *v))
                .eq((0..n).map(|k| (k, k)))
        );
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
        for n in [0, 1, 31, 32, 33, 513, 8193] {
            let expected =
                PersistentOrdMap::from_sorted_unique((0..n).map(|i| (i, i * 2)).collect()).unwrap();
            let actual =
                PersistentOrdMap::from_sorted_unique_stream1079((0..n).map(|i| (i, i * 2)), n)
                    .unwrap();
            assert_eq!(actual, expected);
            assert!(
                PersistentOrdMap::from_sorted_unique_stream1079((0..n).map(|i| (i, i)), n + 1)
                    .is_none()
            );
            if n > 0 {
                assert!(
                    PersistentOrdMap::from_sorted_unique_stream1079((0..n).map(|i| (i, i)), n - 1)
                        .is_none()
                );
            }
            for boundary in [1, 32, 512, 8192] {
                if boundary < n {
                    assert!(
                        PersistentOrdMap::from_sorted_unique_stream1079(
                            (0..n).map(|i| (if i == boundary { i - 1 } else { i }, i)),
                            n
                        )
                        .is_none()
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod rank_seek1103_tests {
    use super::*;
    #[test]
    fn direct_rank_seek_respects_forward_backward_and_sparse_pages() {
        for n in [0usize, 1, 31, 32, 513, 4096, 32768] {
            let data = (0..n).map(|i| (3 * i, i)).collect::<Vec<_>>();
            let source = PersistentOrdMap::from_sorted_unique_owned(data.clone()).unwrap();
            let mut next = source.clone();
            for i in (0..n).step_by(13) {
                next.remove(&(3 * i));
            }
            let expected = data.iter().filter(|(_, i)| i % 13 != 0).collect::<Vec<_>>();
            for rank in [0, 1, 31, 32, n / 2, n.saturating_sub(1), n, n + 1] {
                let suffix = &expected[rank.min(expected.len())..];
                let mut iter = next.iter_from_rank1103(rank);
                assert_eq!(iter.len(), suffix.len());
                let mut oracle = suffix.iter();
                let mut forward = true;
                loop {
                    let actual = if forward {
                        iter.next()
                    } else {
                        iter.next_back()
                    };
                    let wanted = if forward {
                        oracle.next()
                    } else {
                        oracle.next_back()
                    };
                    assert_eq!(actual.map(|(k, v)| (*k, *v)), wanted.map(|&&pair| pair));
                    if actual.is_none() {
                        break;
                    }
                    forward = !forward;
                }
                assert_eq!(iter.len(), 0);
            }
        }
    }
}

#[cfg(test)]
#[test]
fn cont1190_rank_cursor_exact() {
    let mut map =
        PersistentOrdMap::from_sorted_unique_stream1079((0..4096u64).map(|i| (i * 3, i)), 4096)
            .unwrap();
    let old = map.clone();
    for i in 0..200 {
        map.remove(&(i * 9));
        map.insert(i * 9 + 1, i);
    }
    let mut cursor = map.rank_cursor1190();
    let mut checks = 0;
    for (rank, (key, _)) in map.iter().enumerate() {
        assert_eq!(cursor(key), Some(rank));
        checks += 1;
    }
    for (rank, (key, _)) in map.iter().enumerate().rev().step_by(7) {
        assert_eq!(cursor(key), Some(rank));
        checks += 1;
    }
    for key in [0, 2, 3, 11, u64::MAX, 1, 1, 0, 4] {
        assert_eq!(cursor(&key), map.rank_of(&key));
        checks += 1;
    }
    let mut old_cursor = old.rank_cursor1190();
    for (rank, (key, _)) in old.iter().enumerate().step_by(11) {
        assert_eq!(old_cursor(key), Some(rank));
        checks += 1;
    }
    println!("CONT1190_RANK_CURSOR checks={checks} PASS");
}

#[test]
fn cont1276_fallible_probe_single_route_and_abort() {
    let map = PersistentOrdMap::from_iter((0..8192i32).map(|key| (key, key ^ 0x55)));
    for key in [-1, 0, 234, 4057, 8191, 8192] {
        let mut probes = 0;
        let got = map
            .try_get_by1276(|candidate| {
                probes += 1;
                Ok::<_, ()>(candidate.cmp(&key))
            })
            .unwrap();
        assert_eq!(got, map.get_key_value(&key));
        assert!(probes <= map.lookup_comparison_bound1276());
    }
    let mut hits = 0;
    assert_eq!(
        map.try_get_by1276(|_| {
            hits += 1;
            Err("refuse before inspecting key content")
        }),
        Err("refuse before inspecting key content")
    );
    assert_eq!(hits, 1);
}

#[test]
fn cont1298_actual_mutation_uses_exact_single_path_and_preflight_rejects() {
    use std::{cell::Cell, collections::BTreeMap};
    let mut m = (0..4000u32)
        .map(|k| (2 * k, k))
        .collect::<PersistentOrdMap<_, _>>();
    let pin = m.clone();
    let mut oracle = (0..4000u32).map(|k| (2 * k, k)).collect::<BTreeMap<_, _>>();
    let stop = Cell::new(0);
    let rejected = m.try_insert_admitted1298(
        777,
        1,
        |_, _| {
            stop.set(stop.get() + 1);
            Err("no key inspection after rejection")
        },
        |_| panic!("must not admit after rejection"),
    );
    assert_eq!(rejected, Err("no key inspection after rejection"));
    assert_eq!(stop.get(), 1);
    assert!(m.shares_root_with(&pin));
    let compare = |a: &u32, b: &u32| Ok::<_, &str>(a.cmp(b));
    let rejected = m.try_remove_admitted1298(&4000, compare, |_| Err("no layout credit"));
    assert_eq!(rejected, Err("no layout credit"));
    assert!(m.shares_root_with(&pin));
    let mut calls = 0usize;
    for key in [777, 3, 3999, 4000, 7999, 8000, 9000] {
        let bound = m.lookup_comparison_bound1276();
        let copies = m.cow_path_layout1245(&key, true);
        let mut inspected = 0;
        assert_eq!(
            m.try_insert_admitted1298(
                key,
                7,
                |a, b| {
                    inspected += 1;
                    compare(a, b)
                },
                |layout| {
                    assert_eq!(layout, copies);
                    Ok(())
                }
            )
            .unwrap(),
            oracle.insert(key, 7)
        );
        assert!(inspected <= bound);
        calls += inspected;
        let copies = m.cow_path_layout1245(&key, false);
        *m.try_get_mut_admitted1298(&key, compare, |layout| {
            assert_eq!(layout, copies);
            Ok(())
        })
        .unwrap()
        .unwrap() = 8;
        oracle.insert(key, 8);
    }
    for key in [777, 3, 3999, 4000, 7999, 8000, 9000] {
        let bound = m.lookup_comparison_bound1276();
        let copies = m.cow_remove_path_layout1245(&key);
        let mut inspected = 0;
        assert_eq!(
            m.try_remove_admitted1298(
                &key,
                |a, b| {
                    inspected += 1;
                    compare(a, b)
                },
                |layout| {
                    assert_eq!(layout, copies);
                    Ok(())
                }
            )
            .unwrap(),
            oracle.remove(&key)
        );
        assert!(inspected <= bound);
        calls += inspected;
    }
    assert!(m.iter().eq(oracle.iter()));
    assert_eq!(pin.len(), 4000);
    assert_eq!(pin.get(&4000), Some(&2000));
    println!(
        "CONT1298_EDIT_ROUTE calls={calls} independent_btree=true exact_cow_layout=true refusal_unchanged=true PASS"
    );
}

#[test]
fn cont1672_exact_sorted_stream_certifies_every_adjacent_pair_once() {
    type Map = PersistentOrdMap<usize, usize>;
    for n in [0, 1, 7, 32, 33, 255, 257, 4096] {
        let mut opened = 0;
        let mut compared = 0;
        let bounded = Map::compact_requested_layout1655(n).unwrap();
        let generate = || (0..n).map(|k| Ok::<_, &str>((k, k ^ 17)));
        let refused = Map::try_from_sorted_stream1672(
            generate().inspect(|_| opened += 1),
            n,
            Default::default(),
            |_, _| panic!("probe before admission"),
            |actual| {
                assert_eq!(actual, Some(bounded));
                Err("one-short")
            },
        );
        assert!(matches!(refused, Err("one-short")));
        assert_eq!(opened, 0);
        let live = Map::try_from_sorted_stream1672(
            generate().inspect(|_| opened += 1),
            n,
            Default::default(),
            |a, b| {
                assert_eq!(*b, *a + 1);
                compared += 1;
                Ok(a.cmp(b))
            },
            |actual| {
                assert_eq!(actual, Some(bounded));
                Ok(())
            },
        )
        .unwrap()
        .unwrap();
        assert_eq!(opened, n);
        assert_eq!(compared, n.saturating_sub(1));
        assert_eq!(live.estimated_heap_bytes(), bounded);
        assert!(
            live.iter()
                .map(|(k, v)| (*k, *v))
                .eq(generate().map(Result::unwrap))
        );
    }
    println!("CONT1672_STREAM ordered_pairs=n-1 preadmit_before_any_open=true no_roster=true PASS");
}
#[test]
fn cont1670_structural_separator_edits_never_recompare_admitted_keys() {
    #[derive(Debug, Clone)]
    struct Key(usize);
    impl PartialEq for Key {
        fn eq(&self, _: &Self) -> bool {
            panic!("unadmitted payload equality")
        }
    }
    impl Eq for Key {}
    impl PartialOrd for Key {
        fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
            Some(self.cmp(other))
        }
    }
    impl Ord for Key {
        fn cmp(&self, _: &Self) -> std::cmp::Ordering {
            panic!("unadmitted payload Ord")
        }
    }
    let mut m = PersistentOrdMap::default();
    let mut truth = std::collections::BTreeMap::new();
    let mut state = 0usize;
    for i in 0..8192 {
        let k = (i * 1009) % 8192;
        let old = m
            .try_insert_state1666(
                Key(k),
                k ^ 7,
                &mut state,
                |n, a, b| {
                    *n += 1;
                    Ok::<_, ()>(a.0.cmp(&b.0))
                },
                |_, layout| {
                    assert!(layout.is_some());
                    Ok(())
                },
            )
            .unwrap();
        assert_eq!(old, truth.insert(k, k ^ 7));
    }
    let pin = m.clone();
    for i in 0..8192 {
        let k = (i * 2017) % 8192;
        let old = m
            .try_remove_state1666(
                &Key(k),
                &mut state,
                |n, a, b| {
                    *n += 1;
                    Ok::<_, ()>(a.0.cmp(&b.0))
                },
                |_, layout| {
                    assert!(layout.is_some());
                    Ok(())
                },
            )
            .unwrap();
        assert_eq!(old, truth.remove(&k));
        if i % 127 == 0 {
            assert!(
                m.iter()
                    .map(|(k, v)| (k.0, *v))
                    .eq(truth.iter().map(|(k, v)| (*k, *v)))
            );
        }
    }
    assert!(m.is_empty());
    assert_eq!(pin.len(), 8192);
    assert!(state > 16_384);
    println!(
        "CONT1670_POSITIONAL_SEPARATOR routes={state} after_admission_payload_equality=0 pinned=true PASS"
    );
}

#[test]
fn cont1642_compact_observed_bulk_pages_bill_exact_issuing_layout() {
    use cfmd_allocator::{AllocationObserver1257, ObservedPersistentAllocation1257};
    use std::sync::atomic::{AtomicUsize, Ordering as O};
    #[derive(Debug, Clone)]
    struct Observed(Arc<AtomicUsize>);
    impl AllocationObserver1257 for Observed {
        fn allocated(&self, n: usize) {
            self.0.fetch_add(n, O::Relaxed);
        }
        fn released(&self, n: usize) {
            let old = self.0.fetch_sub(n, O::Relaxed);
            assert!(old >= n);
        }
        fn same_owner(&self, b: &Self) -> bool {
            Arc::ptr_eq(&self.0, &b.0)
        }
    }
    let counter = Arc::new(AtomicUsize::new(0));
    let alloc = ObservedPersistentAllocation1257(Observed(counter.clone()));
    let compare = |a: &usize, b: &usize| Ok::<_, &'static str>(a.cmp(b));
    let mut bound = 0;
    for len in [
        0, 1, 7, 31, 32, 33, 63, 64, 65, 123, 128, 255, 256, 257, 4096, 65536,
    ] {
        let entries = || (0..len).map(|key| (key, key ^ 17)).collect::<Vec<_>>();
        let formed = AllocatedOrdMap1257::try_from_sorted_compact_in1642(
            entries(),
            alloc.clone(),
            compare,
            |next| {
                assert_eq!(counter.load(O::Relaxed), 0);
                bound = next.ok_or("size")?;
                Ok(())
            },
        )
        .unwrap()
        .unwrap();
        assert_eq!(counter.load(O::Relaxed), bound);
        assert_eq!(formed.estimated_heap_bytes(), bound);
        assert!(formed.iter().map(|(k, v)| (*k, *v)).eq(entries()));
        let older = formed.clone();
        drop(formed);
        assert_eq!(counter.load(O::Relaxed), bound);
        drop(older);
        assert_eq!(counter.load(O::Relaxed), 0);
        let refused = AllocatedOrdMap1257::try_from_sorted_compact_in1642(
            entries(),
            alloc.clone(),
            compare,
            |b| {
                assert_eq!(b, Some(bound));
                Err("one-short")
            },
        );
        assert!(matches!(refused, Err("one-short")));
        assert_eq!(counter.load(O::Relaxed), 0);
    }
    let invalid = AllocatedOrdMap1257::try_from_sorted_compact_in1642(
        vec![(0, 1), (0, 2)],
        alloc,
        compare,
        |_| panic!("duplicate must fail first"),
    )
    .unwrap();
    assert!(invalid.is_none());
    assert_eq!(counter.load(O::Relaxed), 0);
    println!(
        "CONT1642_OBSERVED_BULK_MAP cases=16 checked_before_pages=true exact_issuing_layout=true last_drop=0 PASS"
    );
}

#[test]
fn cont1658_compact_stream_cow_keeps_two_independent_native_page_owners() {
    use cfmd_allocator::{AllocationObserver1257, ObservedPersistentAllocation1257};
    use std::sync::atomic::{AtomicUsize, Ordering as O};
    #[derive(Debug, Clone)]
    struct Observed(Arc<AtomicUsize>);
    impl AllocationObserver1257 for Observed {
        fn allocated(&self, n: usize) {
            self.0.fetch_add(n, O::Relaxed);
        }
        fn released(&self, n: usize) {
            assert!(self.0.fetch_sub(n, O::Relaxed) >= n);
        }
        fn same_owner(&self, b: &Self) -> bool {
            Arc::ptr_eq(&self.0, &b.0)
        }
    }
    type Map = AllocatedOrdMap1257<usize, usize, ObservedPersistentAllocation1257<Observed>>;
    let a = Arc::new(AtomicUsize::new(0));
    let b = Arc::new(AtomicUsize::new(0));
    let allocator = |x: &Arc<AtomicUsize>| ObservedPersistentAllocation1257(Observed(x.clone()));
    let old = Map::from_sorted_compact_stream1655(
        (0..4096).map(|k| (2 * k, k ^ 17)),
        4096,
        allocator(&a),
    )
    .unwrap();
    let exact = old.estimated_heap_bytes();
    assert_eq!(Map::compact_requested_layout1655(4096), Some(exact));
    assert_eq!(a.load(O::Relaxed), exact);
    let mut new = old.clone();
    new.set_allocator1257(allocator(&b));
    assert_eq!(new.insert(6, 123), Some(18));
    assert!(new.append_disjoint_sorted_suffix(vec![(8192, 67), (8194, 81)]));
    assert_eq!(old.get(&6), Some(&18));
    assert_eq!(new.get(&6), Some(&123));
    let mut diffs = Vec::new();
    old.visit_exact_changes(&new, |k, x, y| diffs.push((*k, x.copied(), y.copied())));
    assert_eq!(
        diffs,
        vec![
            (6, Some(18), Some(123)),
            (8192, None, Some(67)),
            (8194, None, Some(81))
        ]
    );
    assert_eq!(a.load(O::Relaxed), exact);
    let copied = b.load(O::Relaxed);
    assert!(copied > 0 && copied < exact / 4);
    let new_exact = new.estimated_heap_bytes();
    drop(old);
    assert_eq!(a.load(O::Relaxed) + b.load(O::Relaxed), new_exact);
    assert_eq!(b.load(O::Relaxed), copied);
    drop(new);
    assert_eq!(a.load(O::Relaxed) + b.load(O::Relaxed), 0);
    for stream in [
        vec![(2, 7), (2, 9)],
        vec![(4, 9), (2, 8)],
        vec![(2, 7)],
        vec![(2, 7), (4, 9), (6, 2)],
    ] {
        assert!(
            Map::from_sorted_compact_stream1655(stream.into_iter(), 2, allocator(&a)).is_none()
        );
        assert_eq!(a.load(O::Relaxed), 0);
    }
    println!(
        "CONT1658_LOCATOR_PAGES old={exact} new={new_exact} successor_owner={copied} exact_diff=true last_drop=0 PASS"
    );
}

#[test]
fn cont1349_sorted_bulk_layout_agrees_with_actual_pages_and_adopted_vector() {
    for n in [
        0, 1, 7, 16, 31, 32, 33, 63, 64, 65, 123, 128, 255, 256, 257, 4096, 65536,
    ] {
        let mut data = Vec::with_capacity(n + 3);
        data.extend((0..n).map(|key| (key, key ^ 17)));
        let cap = data.capacity();
        let (overlap, resident) =
            PersistentOrdMap::<usize, usize>::sorted_owned_layout1349(n, cap).unwrap();
        let actual = PersistentOrdMap::from_sorted_unique_owned(data).unwrap();
        assert_eq!(resident, actual.estimated_heap_bytes(), "n={n} cap={cap}");
        assert_eq!(
            overlap,
            resident
                - if n > 0
                    && n <= leaf_capacity::<usize, usize>()
                    && cap <= leaf_capacity::<usize, usize>()
                {
                    cap * std::mem::size_of::<(usize, usize)>()
                } else {
                    0
                }
        );
    }
    assert!(PersistentOrdMap::<usize, usize>::sorted_owned_layout1349(2, 1).is_none());
    assert!(
        PersistentOrdMap::<usize, usize>::sorted_owned_layout1349(usize::MAX, usize::MAX).is_none()
    );
    println!(
        "CONT1349_BULK_MAP exact_page_layout=true adopted_no_double_charge=true checked_before_allocation=true PASS"
    );
}

#[test]
fn cont1372_exact_traversal_does_not_compare_after_budget_break() {
    use std::{
        ops::ControlFlow,
        sync::{
            Arc,
            atomic::{AtomicUsize, Ordering as AtomicOrdering},
        },
    };
    #[derive(Clone)]
    struct Observed {
        value: u64,
        comparisons: Arc<AtomicUsize>,
    }
    impl PartialEq for Observed {
        fn eq(&self, other: &Self) -> bool {
            self.comparisons.fetch_add(1, AtomicOrdering::Relaxed);
            self.value == other.value
        }
    }
    let comparisons = Arc::new(AtomicUsize::new(0));
    let make = |different| {
        PersistentOrdMap::from_sorted_unique(
            (0u64..4096)
                .map(|key| {
                    (
                        key,
                        Observed {
                            value: key + different,
                            comparisons: comparisons.clone(),
                        },
                    )
                })
                .collect(),
        )
        .unwrap()
    };
    let before = make(0);
    let after = make(1);
    let mut visited = Vec::new();
    let cut = before.try_visit_exact_changes(&after, |key, old, new| {
        visited.push(*key);
        assert_eq!(old.unwrap().value + 1, new.unwrap().value);
        if *key == 7 {
            ControlFlow::Break("budget")
        } else {
            ControlFlow::Continue(())
        }
    });
    assert_eq!(cut, ControlFlow::Break("budget"));
    assert_eq!(visited, (0..8).collect::<Vec<_>>());
    assert_eq!(comparisons.load(AtomicOrdering::Relaxed), 8);
    println!("CONT1372_EXACT_DIFF 4096 entries compared=8 callback_break=true PASS");
}

#[cfg(test)]
mod cont1706_owned_span_oracle {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn cont1706_exact_owned_spans_preserve_order_and_pinned_history() {
        let initial: Vec<_> = (0..1792u128)
            .map(|k| (3 * k, i64::try_from(k).unwrap()))
            .collect();
        let mut oracle: BTreeMap<_, _> = initial.iter().copied().collect();
        let mut map = PersistentOrdMap::from_sorted_unique(initial).unwrap();
        let mut rng = 73u64;
        for generation in 0..15u64 {
            let retained = (generation % 3 == 0).then(|| (map.clone(), oracle.clone()));
            let mut edits = BTreeMap::new();
            for i in 0..351 {
                rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
                let key = if i % 3 == 0 {
                    u128::from(rng >> 32) % 10_000
                } else {
                    u128::from(rng >> 32) % 5358
                };
                edits.insert(key, i64::from(i) + i64::try_from(generation).unwrap());
            }
            let edits: Vec<_> = edits.into_iter().collect();
            let mut visits = Vec::new();
            let (next, accepted) = map.into_upsert_sorted_by1706(&edits, |k, old, d| {
                visits.push(*k);
                assert_eq!(old, oracle.get(k));
                old.copied().unwrap_or(-1) + d
            });
            assert!(accepted);
            assert!(visits.into_iter().eq(edits.iter().map(|(k, _)| *k)));
            for (key, n) in &edits {
                oracle.entry(*key).and_modify(|v| *v += n).or_insert(n - 1);
            }
            assert_eq!(next.len(), oracle.len());
            assert!(next.iter().eq(oracle.iter()));
            for (rank, (key, value)) in oracle.iter().enumerate() {
                assert_eq!(next.rank_before(key), rank);
                assert_eq!(next.key_at_rank(rank), Some(key));
                assert_eq!(next.get(key), Some(value));
            }
            if let Some((old, old_oracle)) = retained {
                assert!(old.iter().eq(old_oracle.iter()));
            }
            map = next;
        }
        let (unchanged, accepted) = map.into_upsert_sorted_by1706(&[(9, 3), (9, 2)], |_, _, _| {
            panic!("invalid changes must not invoke resolver")
        });
        assert!(!accepted);
        assert!(unchanged.iter().eq(oracle.iter()));
        let pinned = unchanged.clone();
        let failed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            unchanged.into_upsert_sorted_by1706(&[(0, 1), (3, 2)], |k, _, v| {
                if *k == 3 {
                    panic!("independent injected abort");
                }
                *v
            })
        }));
        assert!(failed.is_err());
        assert!(pinned.iter().eq(oracle.iter()));
    }

    #[test]
    fn cont1706_unique_dense_replacements_reuse_actual_page_layout() {
        let build = || {
            PersistentOrdMap::from_sorted_unique((0..4096u128).map(|i| (i, i + 1)).collect())
                .unwrap()
        };
        let edits: Vec<_> = (0..4096u128).step_by(2).map(|i| (i, i + 7)).collect();
        let mut immutable = build();
        let unique = build();
        let a = cfmd_allocator::PersistentAllocation::snapshot();
        assert!(immutable.upsert_sorted_by1064(&edits, |_, _, d| *d));
        let b = cfmd_allocator::PersistentAllocation::snapshot();
        let (consumed, valid) = unique.into_upsert_sorted_by1706(&edits, |_, _, d| *d);
        let c = cfmd_allocator::PersistentAllocation::snapshot();
        assert!(valid);
        assert_eq!(consumed, immutable);
        assert!(b.requested_bytes - a.requested_bytes > 0);
        assert_eq!(c.requested_bytes - b.requested_bytes, 0);
        println!(
            "CONT1706_OWNED_SPAN entries=4096 exact_updates=2048 immutable_requested={} owned_requested={} PASS",
            b.requested_bytes - a.requested_bytes,
            c.requested_bytes - b.requested_bytes
        );
    }
}
