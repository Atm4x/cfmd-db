use crate::diagnostics;

use std::{
    collections::BTreeSet,
    sync::{Arc, OnceLock, Weak},
};

use super::BRANCH;

#[derive(Debug, Clone)]
enum Node<T> {
    Branch(Vec<Option<Arc<Node<T>>>>),
    Leaf(Vec<T>),
}

/// Persistent, page-copying vector with stable O(1) snapshots.
///
/// Mutation copies only the radix path and the touched fixed-size page. The
/// contiguous slice view is a compatibility projection materialized lazily.
#[derive(Debug)]
pub struct PersistentVecStorage<T, const PAGE_SIZE: usize> {
    root: Arc<Node<T>>,
    levels: usize,
    len: usize,
    contiguous_cache: OnceLock<Vec<T>>,
}

/// Default persistent vector tuned for scan locality.
pub type PersistentVec<T> = PersistentVecStorage<T, 256>;

/// Persistent vector with an explicit leaf-page size for workload-specific storage.
pub type PersistentVecWithPage<T, const PAGE_SIZE: usize> = PersistentVecStorage<T, PAGE_SIZE>;

/// Weak diagnostic probe for persistent-vector radix nodes unique to one
/// snapshot relative to another. The probe itself does not retain storage.
#[derive(Debug)]
pub struct PersistentVecStorageProbe<T> {
    nodes: Vec<Weak<Node<T>>>,
}

impl<T> PersistentVecStorageProbe<T> {
    #[must_use]
    pub fn total_nodes(&self) -> usize {
        self.nodes.len()
    }

    #[must_use]
    pub fn live_nodes(&self) -> usize {
        self.nodes
            .iter()
            .filter(|node| node.strong_count() != 0)
            .count()
    }

    #[must_use]
    pub fn is_fully_reclaimed(&self) -> bool {
        self.live_nodes() == 0
    }
}

impl<T, const PAGE_SIZE: usize> Clone for PersistentVecStorage<T, PAGE_SIZE> {
    fn clone(&self) -> Self {
        Self {
            root: Arc::clone(&self.root),
            levels: self.levels,
            len: self.len,
            contiguous_cache: OnceLock::new(),
        }
    }
}

impl<T, const PAGE_SIZE: usize> Default for PersistentVecStorage<T, PAGE_SIZE> {
    fn default() -> Self {
        Self {
            root: Arc::new(Node::Branch(vec![None; BRANCH])),
            levels: 1,
            len: 0,
            contiguous_cache: OnceLock::new(),
        }
    }
}

impl<T: Clone, const PAGE_SIZE: usize> From<Vec<T>> for PersistentVecStorage<T, PAGE_SIZE> {
    fn from(values: Vec<T>) -> Self {
        Self::from_vec(values)
    }
}

impl<T: Clone, const PAGE_SIZE: usize> FromIterator<T> for PersistentVecStorage<T, PAGE_SIZE> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        Self::from_vec(iter.into_iter().collect())
    }
}

impl<T: Clone, const PAGE_SIZE: usize> PersistentVecStorage<T, PAGE_SIZE> {
    #[must_use]
    pub fn from_vec(values: Vec<T>) -> Self {
        let mut out = Self::default();
        let mut page = Vec::with_capacity(PAGE_SIZE);
        for value in values {
            page.push(value);
            if page.len() == PAGE_SIZE {
                out.append_page(std::mem::take(&mut page));
                page = Vec::with_capacity(PAGE_SIZE);
            }
        }
        if !page.is_empty() {
            out.append_page(page);
        }
        out
    }

    pub fn push(&mut self, value: T) {
        self.clear_cache();
        let page_index = self.len / PAGE_SIZE;
        let offset = self.len % PAGE_SIZE;
        self.ensure_page_capacity(page_index);
        // The radix path is privately mutable whenever no pinned snapshot owns
        // it. Arc::make_mut performs COW only at actually shared nodes/pages.
        // This avoids cloning the growing final page on every single push.
        debug_assert!(offset < PAGE_SIZE);
        push_to_page::<T, PAGE_SIZE>(&mut self.root, self.levels, page_index, value);
        self.len += 1;
    }

    pub fn remove(&mut self, index: usize) -> T {
        assert!(index < self.len, "persistent vector index out of bounds");
        self.clear_cache();
        let removed = self[index].clone();
        let first_page = index / PAGE_SIZE;
        let last_page = (self.len - 1) / PAGE_SIZE;
        let last_page_is_singleton = self.len % PAGE_SIZE == 1;
        let shifted_end = if last_page_is_singleton {
            last_page.checked_sub(1)
        } else {
            Some(last_page)
        };
        if let Some(end) = shifted_end {
            for page_index in first_page..=end {
                let successor = (page_index < last_page).then(|| {
                    self.page(page_index + 1)
                        .and_then(|page| page.first())
                        .expect("successor persistent page")
                        .clone()
                });
                let page = mutable_page(&mut self.root, self.levels, page_index);
                page.remove(if page_index == first_page { index % PAGE_SIZE } else { 0 });
                if let Some(value) = successor {
                    page.push(value);
                }
            }
        }
        if last_page_is_singleton {
            prune_suffix(&mut self.root, self.levels, last_page);
        }
        self.len -= 1;
        removed
    }

    pub fn swap(&mut self, left: usize, right: usize) {
        assert!(
            left < self.len && right < self.len,
            "persistent vector index out of bounds"
        );
        if left == right {
            return;
        }
        self.clear_cache();
        if left / PAGE_SIZE == right / PAGE_SIZE {
            mutable_page(&mut self.root, self.levels, left / PAGE_SIZE)
                .swap(left % PAGE_SIZE, right % PAGE_SIZE);
        } else {
            let left_value = self[left].clone();
            let right_value = self[right].clone();
            self.set(left, right_value);
            self.set(right, left_value);
        }
    }

    pub fn swap_remove(&mut self, index: usize) -> T {
        assert!(index < self.len, "persistent vector index out of bounds");
        let last_index = self.len - 1;
        if index == last_index {
            return self.pop_last();
        }
        self.clear_cache();
        let removed = self[index].clone();
        if index / PAGE_SIZE == last_index / PAGE_SIZE {
            mutable_page(&mut self.root, self.levels, index / PAGE_SIZE)
                .swap_remove(index % PAGE_SIZE);
            self.len -= 1;
        } else {
            let last = self[last_index].clone();
            self.set(index, last);
            self.pop_last();
        }
        removed
    }

    pub fn set(&mut self, index: usize, value: T) {
        *self
            .get_mut(index)
            .expect("persistent vector index out of bounds") = value;
    }

    pub fn pop(&mut self) -> Option<T> {
        (!self.is_empty()).then(|| self.pop_last())
    }

    pub fn resize(&mut self, new_len: usize, value: T) {
        self.resize_with(new_len, || value.clone());
    }

    pub fn resize_with<F>(&mut self, new_len: usize, mut f: F)
    where
        F: FnMut() -> T,
    {
        if new_len <= self.len {
            self.truncate(new_len);
            return;
        }

        self.clear_cache();
        if !self.len.is_multiple_of(PAGE_SIZE) {
            let page_index = self.len / PAGE_SIZE;
            let added = (PAGE_SIZE - self.len % PAGE_SIZE).min(new_len - self.len);
            let appended: Vec<T> = (0..added).map(|_| f()).collect();
            mutable_page(&mut self.root, self.levels, page_index).extend(appended);
            self.len += added;
        }

        while self.len < new_len {
            let added = PAGE_SIZE.min(new_len - self.len);
            let mut page = Vec::with_capacity(PAGE_SIZE);
            page.extend((0..added).map(|_| f()));
            self.append_page(page);
        }
    }

    pub fn as_slice(&self) -> &[T] {
        self.contiguous_cache
            .get_or_init(|| {
                diagnostics::vec_contiguous_materialization(self.len);
                self.iter().cloned().collect()
            })
            .as_slice()
    }

    fn truncate(&mut self, new_len: usize) {
        if new_len >= self.len {
            return;
        }
        self.clear_cache();
        if new_len == 0 {
            if let Some(Node::Branch(children)) = Arc::get_mut(&mut self.root) {
                for child in children.iter_mut() {
                    *child = None;
                }
            } else {
                self.root = Arc::new(Node::Branch(vec![None; BRANCH]));
            }
            self.levels = 1;
            self.len = 0;
            return;
        }
        let retained_pages = new_len.div_ceil(PAGE_SIZE);
        if new_len % PAGE_SIZE != 0 {
            mutable_page(&mut self.root, self.levels, retained_pages - 1)
                .truncate(new_len % PAGE_SIZE);
        }
        if retained_pages < self.len.div_ceil(PAGE_SIZE) {
            prune_suffix(&mut self.root, self.levels, retained_pages);
        }
        self.len = new_len;
    }

    fn pop_last(&mut self) -> T {
        assert!(self.len > 0, "cannot pop empty persistent vector");
        self.clear_cache();
        let last_index = self.len - 1;
        let page_index = last_index / PAGE_SIZE;
        let value = if last_index % PAGE_SIZE == 0 {
            let last = self[last_index].clone();
            prune_suffix(&mut self.root, self.levels, page_index);
            last
        } else {
            mutable_page(&mut self.root, self.levels, page_index)
                .pop()
                .expect("non-empty persistent page")
        };
        self.len -= 1;
        value
    }

    fn append_page(&mut self, page: Vec<T>) {
        self.clear_cache();
        debug_assert!(!page.is_empty() && page.len() <= PAGE_SIZE);
        debug_assert_eq!(self.len % PAGE_SIZE, 0);
        let page_index = self.len / PAGE_SIZE;
        self.ensure_page_capacity(page_index);
        self.len += page.len();
        install_page(&mut self.root, self.levels, page_index, page);
    }

    fn ensure_page_capacity(&mut self, page_index: usize) {
        while page_index >= page_capacity(self.levels) {
            let mut children = vec![None; BRANCH];
            children[0] = Some(Arc::clone(&self.root));
            self.root = Arc::new(Node::Branch(children));
            self.levels += 1;
        }
    }

    fn clear_cache(&mut self) {
        self.contiguous_cache = OnceLock::new();
    }
}

impl<T, const PAGE_SIZE: usize> PersistentVecStorage<T, PAGE_SIZE> {
    #[must_use]
    pub const fn len(&self) -> usize {
        self.len
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    #[must_use]
    pub fn capacity(&self) -> usize {
        self.len.div_ceil(PAGE_SIZE) * PAGE_SIZE
    }

    #[must_use]
    pub fn first(&self) -> Option<&T> {
        self.get(0)
    }

    #[must_use]
    pub fn get(&self, index: usize) -> Option<&T> {
        if index >= self.len {
            return None;
        }
        self.page(index / PAGE_SIZE)
            .and_then(|page| page.get(index % PAGE_SIZE))
    }

    pub fn get_mut(&mut self, index: usize) -> Option<&mut T>
    where
        T: Clone,
    {
        if index >= self.len {
            return None;
        }
        self.clear_cache();
        if Arc::strong_count(&self.root) > 1 {
            diagnostics::vec_root_cow();
        }
        value_mut(
            Arc::make_mut(&mut self.root),
            self.levels,
            index / PAGE_SIZE,
            index % PAGE_SIZE,
        )
    }

    /// Borrows the immutable physical leaf pages without flattening or cloning.
    #[must_use]
    pub fn chunks(&self) -> impl ExactSizeIterator<Item = &[T]> + '_ {
        (0..self.len.div_ceil(PAGE_SIZE)).map(|index| {
            self.page(index)
                .expect("a live persistent vector has a page for every logical index")
                .as_slice()
        })
    }

    #[must_use]
    pub fn iter(&self) -> PersistentVecIter<'_, T, PAGE_SIZE> {
        self.iter_from(0)
    }

    #[must_use]
    pub fn iter_from(&self, start: usize) -> PersistentVecIter<'_, T, PAGE_SIZE> {
        PersistentVecIter {
            values: self,
            index: start.min(self.len),
        }
    }

    #[must_use]
    pub fn shares_storage_with(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.root, &other.root)
    }

    #[must_use]
    pub fn shares_page_with(&self, other: &Self, index: usize) -> bool {
        if index >= self.len || index >= other.len {
            return false;
        }
        let page_index = index / PAGE_SIZE;
        match (
            leaf_arc(&self.root, self.levels, page_index),
            leaf_arc(&other.root, other.levels, page_index),
        ) {
            (Some(left), Some(right)) => Arc::ptr_eq(left, right),
            _ => false,
        }
    }

    /// Number of radix/leaf nodes structurally reachable from this root.
    #[must_use]
    pub fn structural_node_count(&self) -> usize {
        fn count<T>(node: &Arc<Node<T>>) -> usize {
            match node.as_ref() {
                Node::Leaf(_) => 1,
                Node::Branch(children) => {
                    1 + children
                        .iter()
                        .filter_map(Option::as_ref)
                        .map(count)
                        .sum::<usize>()
                }
            }
        }
        count(&self.root)
    }

    /// Exact pointer-identity sharing count for diagnostic retention tests.
    #[must_use]
    pub fn shared_structural_node_count_with(&self, other: &Self) -> usize {
        fn collect<T>(node: &Arc<Node<T>>, ids: &mut BTreeSet<usize>) {
            ids.insert(Arc::as_ptr(node) as usize);
            if let Node::Branch(children) = node.as_ref() {
                for child in children.iter().filter_map(Option::as_ref) {
                    collect(child, ids);
                }
            }
        }
        fn count_shared<T>(node: &Arc<Node<T>>, ids: &BTreeSet<usize>) -> usize {
            let own = usize::from(ids.contains(&(Arc::as_ptr(node) as usize)));
            own + match node.as_ref() {
                Node::Leaf(_) => 0,
                Node::Branch(children) => children
                    .iter()
                    .filter_map(Option::as_ref)
                    .map(|child| count_shared(child, ids))
                    .sum(),
            }
        }

        let mut ids = BTreeSet::new();
        collect(&self.root, &mut ids);
        count_shared(&other.root, &ids)
    }

    /// Weakly probes radix/leaf nodes owned by this snapshot but not shared
    /// with `other`.
    #[must_use]
    pub fn unique_storage_probe_against(&self, other: &Self) -> PersistentVecStorageProbe<T> {
        fn collect_ids<T>(node: &Arc<Node<T>>, ids: &mut BTreeSet<usize>) {
            ids.insert(Arc::as_ptr(node) as usize);
            if let Node::Branch(children) = node.as_ref() {
                for child in children.iter().filter_map(Option::as_ref) {
                    collect_ids(child, ids);
                }
            }
        }
        fn collect_unique<T>(
            node: &Arc<Node<T>>,
            shared: &BTreeSet<usize>,
            into: &mut Vec<Weak<Node<T>>>,
        ) {
            if !shared.contains(&(Arc::as_ptr(node) as usize)) {
                into.push(Arc::downgrade(node));
            }
            if let Node::Branch(children) = node.as_ref() {
                for child in children.iter().filter_map(Option::as_ref) {
                    collect_unique(child, shared, into);
                }
            }
        }

        let mut shared = BTreeSet::new();
        collect_ids(&other.root, &mut shared);
        let mut nodes = Vec::new();
        collect_unique(&self.root, &shared, &mut nodes);
        PersistentVecStorageProbe { nodes }
    }

    /// Certifies exact equality of this logical prefix against another radix root.
    /// Shared immutable subtrees are skipped without visiting their elements;
    /// diverging leaves are compared, including a partially filled final page.
    #[must_use]
    pub fn is_exact_prefix_of(&self, other: &Self) -> bool
    where
        T: PartialEq,
    {
        if self.len > other.len {
            return false;
        }
        if self.len == 0 || self.shares_storage_with(other) {
            return true;
        }
        let aligned = match self.levels.cmp(&other.levels) {
            std::cmp::Ordering::Equal => Some((&self.root, &other.root, self.levels)),
            std::cmp::Ordering::Less => zero_subtree(&other.root, other.levels, self.levels)
                .map(|right| (&self.root, right, self.levels)),
            std::cmp::Ordering::Greater => zero_subtree(&self.root, self.levels, other.levels)
                .map(|left| (left, &other.root, other.levels)),
        };
        aligned.is_some_and(|(left, right, levels)| {
            exact_prefix_nodes::<T, PAGE_SIZE>(left, right, levels, 0, self.len)
        })
    }

    /// Returns the logical indexes whose values differ between two snapshots.
    /// Shared radix subtrees are skipped by pointer identity, so a sparse
    /// path-copy mutation only visits the changed branches/pages.
    #[must_use]
    pub fn changed_indices(&self, other: &Self) -> Vec<usize>
    where
        T: PartialEq,
    {
        let common_len = self.len.min(other.len);
        let mut changed = Vec::new();
        let aligned = match self.levels.cmp(&other.levels) {
            std::cmp::Ordering::Equal => Some((&self.root, &other.root, self.levels)),
            std::cmp::Ordering::Less => zero_subtree(&other.root, other.levels, self.levels)
                .map(|right| (&self.root, right, self.levels)),
            std::cmp::Ordering::Greater => zero_subtree(&self.root, self.levels, other.levels)
                .map(|left| (left, &other.root, other.levels)),
        };
        if let Some((left, right, levels)) = aligned {
            collect_changed_indices::<T, PAGE_SIZE>(
                left,
                right,
                levels,
                0,
                common_len,
                &mut changed,
            );
        } else {
            changed.extend((0..common_len).filter(|&index| self[index] != other[index]));
        }
        changed.extend(common_len..self.len.max(other.len));
        changed
    }

    #[must_use]
    pub fn estimated_heap_bytes(&self) -> usize {
        let element_bytes = self.len.saturating_mul(std::mem::size_of::<T>());
        let pages = self.len.div_ceil(PAGE_SIZE);
        element_bytes.saturating_add(pages.saturating_mul(std::mem::size_of::<Arc<Node<T>>>() * 2))
    }

    fn page(&self, page_index: usize) -> Option<&Vec<T>> {
        page(&self.root, self.levels, page_index)
    }
}

fn zero_subtree<T>(
    root: &Arc<Node<T>>,
    mut levels: usize,
    target_levels: usize,
) -> Option<&Arc<Node<T>>> {
    let mut current = root;
    while levels > target_levels {
        let Node::Branch(children) = current.as_ref() else {
            return None;
        };
        current = children.first()?.as_ref()?;
        levels -= 1;
    }
    Some(current)
}

fn exact_prefix_nodes<T: PartialEq, const PAGE_SIZE: usize>(
    left: &Arc<Node<T>>,
    right: &Arc<Node<T>>,
    levels: usize,
    base_page: usize,
    prefix_len: usize,
) -> bool {
    if Arc::ptr_eq(left, right) {
        return true;
    }
    let (Node::Branch(left_children), Node::Branch(right_children)) =
        (left.as_ref(), right.as_ref())
    else {
        return false;
    };
    let pages_per_child = page_capacity(levels.saturating_sub(1));
    for child_index in 0..BRANCH {
        let child_base = (base_page + child_index * pages_per_child) * PAGE_SIZE;
        if child_base >= prefix_len {
            break;
        }
        let Some(left_child) = left_children[child_index].as_ref() else {
            return false;
        };
        let Some(right_child) = right_children[child_index].as_ref() else {
            return false;
        };
        if Arc::ptr_eq(left_child, right_child) {
            continue;
        }
        if levels == 1 {
            let (Node::Leaf(old), Node::Leaf(new)) = (left_child.as_ref(), right_child.as_ref())
            else {
                return false;
            };
            let compared = (prefix_len - child_base).min(PAGE_SIZE);
            if old.len() < compared || new.len() < compared || old[..compared] != new[..compared] {
                return false;
            }
        } else if !exact_prefix_nodes::<T, PAGE_SIZE>(
            left_child,
            right_child,
            levels - 1,
            base_page + child_index * pages_per_child,
            prefix_len,
        ) {
            return false;
        }
    }
    true
}

fn collect_changed_indices<T: PartialEq, const PAGE_SIZE: usize>(
    left: &Arc<Node<T>>,
    right: &Arc<Node<T>>,
    levels: usize,
    base_page: usize,
    common_len: usize,
    changed: &mut Vec<usize>,
) {
    if Arc::ptr_eq(left, right) {
        return;
    }
    let (Node::Branch(left_children), Node::Branch(right_children)) =
        (left.as_ref(), right.as_ref())
    else {
        return;
    };
    let pages_per_child = page_capacity(levels.saturating_sub(1));
    for child_index in 0..BRANCH {
        let child_base_page = base_page + child_index * pages_per_child;
        let child_base_index = child_base_page * PAGE_SIZE;
        if child_base_index >= common_len {
            break;
        }
        match (
            left_children[child_index].as_ref(),
            right_children[child_index].as_ref(),
        ) {
            (Some(left_child), Some(right_child)) if Arc::ptr_eq(left_child, right_child) => {}
            (Some(left_child), Some(right_child)) if levels == 1 => {
                let (Node::Leaf(left_page), Node::Leaf(right_page)) =
                    (left_child.as_ref(), right_child.as_ref())
                else {
                    continue;
                };
                let page_len = left_page
                    .len()
                    .min(right_page.len())
                    .min(common_len - child_base_index);
                changed.extend(
                    (0..page_len)
                        .filter(|&offset| left_page[offset] != right_page[offset])
                        .map(|offset| child_base_index + offset),
                );
            }
            (Some(left_child), Some(right_child)) => collect_changed_indices::<T, PAGE_SIZE>(
                left_child,
                right_child,
                levels - 1,
                child_base_page,
                common_len,
                changed,
            ),
            _ => {
                let end = common_len.min(child_base_index + pages_per_child * PAGE_SIZE);
                changed.extend(child_base_index..end);
            }
        }
    }
}

impl<T: Clone, const PAGE_SIZE: usize> std::ops::Deref for PersistentVecStorage<T, PAGE_SIZE> {
    type Target = [T];

    fn deref(&self) -> &Self::Target {
        self.as_slice()
    }
}

pub struct PersistentVecIter<'a, T, const PAGE_SIZE: usize = 256> {
    values: &'a PersistentVecStorage<T, PAGE_SIZE>,
    index: usize,
}

impl<'a, T, const PAGE_SIZE: usize> Iterator for PersistentVecIter<'a, T, PAGE_SIZE> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        let value = self.values.get(self.index)?;
        self.index += 1;
        Some(value)
    }
}

impl<'a, T, const PAGE_SIZE: usize> IntoIterator for &'a PersistentVecStorage<T, PAGE_SIZE> {
    type Item = &'a T;
    type IntoIter = PersistentVecIter<'a, T, PAGE_SIZE>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<T: PartialEq, const PAGE_SIZE: usize> PartialEq for PersistentVecStorage<T, PAGE_SIZE> {
    fn eq(&self, other: &Self) -> bool {
        self.len == other.len && self.is_exact_prefix_of(other)
    }
}

impl<T: Eq, const PAGE_SIZE: usize> Eq for PersistentVecStorage<T, PAGE_SIZE> {}

impl<T, const PAGE_SIZE: usize> std::ops::Index<usize> for PersistentVecStorage<T, PAGE_SIZE> {
    type Output = T;

    fn index(&self, index: usize) -> &Self::Output {
        self.get(index)
            .expect("persistent vector index out of bounds")
    }
}

impl<T: Clone, const PAGE_SIZE: usize> std::ops::IndexMut<usize>
    for PersistentVecStorage<T, PAGE_SIZE>
{
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        self.get_mut(index)
            .expect("persistent vector index out of bounds")
    }
}

fn page_capacity(levels: usize) -> usize {
    (0..levels).fold(1_usize, |capacity, _| capacity.saturating_mul(BRANCH))
}

fn page<T>(node: &Node<T>, levels: usize, page_index: usize) -> Option<&Vec<T>> {
    let Node::Branch(children) = node else {
        return None;
    };
    let divisor = page_capacity(levels.saturating_sub(1));
    let child_index = (page_index / divisor) % BRANCH;
    let child = children.get(child_index)?.as_deref()?;
    if levels == 1 {
        let Node::Leaf(page) = child else { return None };
        Some(page)
    } else {
        page(child, levels - 1, page_index % divisor)
    }
}

fn leaf_arc<T>(node: &Arc<Node<T>>, levels: usize, page_index: usize) -> Option<&Arc<Node<T>>> {
    let Node::Branch(children) = node.as_ref() else {
        return None;
    };
    let divisor = page_capacity(levels.saturating_sub(1));
    let child_index = (page_index / divisor) % BRANCH;
    let child = children.get(child_index)?.as_ref()?;
    if levels == 1 {
        matches!(child.as_ref(), Node::Leaf(_)).then_some(child)
    } else {
        leaf_arc(child, levels - 1, page_index % divisor)
    }
}

fn value_mut<T: Clone>(
    node: &mut Node<T>,
    levels: usize,
    page_index: usize,
    offset: usize,
) -> Option<&mut T> {
    let Node::Branch(children) = node else {
        return None;
    };
    let divisor = page_capacity(levels.saturating_sub(1));
    let child_index = (page_index / divisor) % BRANCH;
    let child_arc = children.get_mut(child_index)?.as_mut()?;
    if Arc::strong_count(child_arc) > 1 {
        diagnostics::vec_child_cow();
    }
    let child = Arc::make_mut(child_arc);
    if levels == 1 {
        let Node::Leaf(page) = child else { return None };
        page.get_mut(offset)
    } else {
        value_mut(child, levels - 1, page_index % divisor, offset)
    }
}

/// Append to a radix leaf with exact Arc path-copy semantics: unique paths
/// mutate in place; snapshot-shared paths are copied once at the branch/leaf
/// boundary, never eagerly on every append.
fn push_to_page<T: Clone, const PAGE_SIZE: usize>(
    root: &mut Arc<Node<T>>,
    levels: usize,
    page_index: usize,
    value: T,
) {
    if Arc::strong_count(root) > 1 {
        diagnostics::vec_child_cow();
    }
    let Node::Branch(children) = Arc::make_mut(root) else {
        unreachable!("persistent vector root must be a branch")
    };
    let divisor = page_capacity(levels.saturating_sub(1));
    let child_index = (page_index / divisor) % BRANCH;
    let child = &mut children[child_index];
    if levels == 1 {
        match child {
            Some(leaf) => {
                if Arc::strong_count(leaf) > 1 {
                    diagnostics::vec_child_cow();
                }
                let Node::Leaf(page) = Arc::make_mut(leaf) else {
                    unreachable!("persistent vector leaf path must terminate in a leaf")
                };
                debug_assert!(page.len() < PAGE_SIZE);
                page.push(value);
            }
            None => {
                diagnostics::vec_leaf_node_allocated();
                let mut page = Vec::with_capacity(PAGE_SIZE);
                page.push(value);
                *child = Some(Arc::new(Node::Leaf(page)));
            }
        }
    } else {
        let nested = child.get_or_insert_with(|| {
            diagnostics::vec_branch_node_allocated();
            Arc::new(Node::Branch(vec![None; BRANCH]))
        });
        push_to_page::<T, PAGE_SIZE>(nested, levels - 1, page_index % divisor, value);
    }
}

/// Installs an append-only leaf with path COW: private branches are reused,
/// and shared branches are copied only when a retained snapshot owns them.
fn install_page<T: Clone>(
    root: &mut Arc<Node<T>>,
    levels: usize,
    page_index: usize,
    page: Vec<T>,
) {
    if Arc::strong_count(root) > 1 {
        diagnostics::vec_child_cow();
    }
    let Node::Branch(children) = Arc::make_mut(root) else {
        unreachable!("persistent vector root must be a branch")
    };
    let divisor = page_capacity(levels.saturating_sub(1));
    let child_index = (page_index / divisor) % BRANCH;
    let child = &mut children[child_index];
    if levels == 1 {
        debug_assert!(child.is_none(), "append must target a new leaf");
        diagnostics::vec_leaf_node_allocated();
        *child = Some(Arc::new(Node::Leaf(page)));
    } else {
        let nested = child.get_or_insert_with(|| {
            diagnostics::vec_branch_node_allocated();
            Arc::new(Node::Branch(vec![None; BRANCH]))
        });
        install_page(nested, levels - 1, page_index % divisor, page);
    }
}

/// Provides an exclusive leaf with the same COW rules as indexed mutation.
fn mutable_page<T: Clone>(
    node: &mut Arc<Node<T>>,
    levels: usize,
    page_index: usize,
) -> &mut Vec<T> {
    mutable_page_path(node, levels, page_index, true)
}

fn mutable_page_path<T: Clone>(
    node: &mut Arc<Node<T>>,
    levels: usize,
    page_index: usize,
    at_root: bool,
) -> &mut Vec<T> {
    if Arc::strong_count(node) > 1 {
        if at_root {
            diagnostics::vec_root_cow();
        } else {
            diagnostics::vec_child_cow();
        }
    }
    let Node::Branch(children) = Arc::make_mut(node) else {
        unreachable!("persistent vector root must be a branch")
    };
    let divisor = page_capacity(levels.saturating_sub(1));
    let child_index = (page_index / divisor) % BRANCH;
    let child = children[child_index]
        .as_mut()
        .expect("existing persistent page path");
    if levels == 1 {
        if Arc::strong_count(child) > 1 {
            diagnostics::vec_child_cow();
        }
        let Node::Leaf(values) = Arc::make_mut(child) else {
            unreachable!("persistent vector leaf must be terminal")
        };
        values
    } else {
        mutable_page_path(child, levels - 1, page_index % divisor, false)
    }
}

/// Drops an entire suffix of radix leaves in one depth-bounded traversal.
/// Whole subtrees are detached, while a shared boundary path is COW-copied.
fn prune_suffix<T: Clone>(
    node: &mut Arc<Node<T>>,
    levels: usize,
    first_removed_page: usize,
) {
    prune_suffix_path(node, levels, first_removed_page, true);
}

fn prune_suffix_path<T: Clone>(
    node: &mut Arc<Node<T>>,
    levels: usize,
    first_removed_page: usize,
    at_root: bool,
) {
    if first_removed_page >= page_capacity(levels) {
        return;
    }
    if Arc::strong_count(node) > 1 {
        if at_root {
            diagnostics::vec_root_cow();
        } else {
            diagnostics::vec_child_cow();
        }
    }
    let Node::Branch(children) = Arc::make_mut(node) else {
        unreachable!("persistent vector radix node must be a branch")
    };
    let divisor = page_capacity(levels.saturating_sub(1));
    let boundary = first_removed_page / divisor;
    let remainder = first_removed_page % divisor;
    if remainder != 0 && levels > 1 {
        if let Some(child) = children[boundary].as_mut() {
            prune_suffix_path(child, levels - 1, remainder, false);
        }
    }
    let discard_from = boundary + usize::from(remainder != 0);
    for child in children.iter_mut().skip(discard_from) {
        *child = None;
    }
}

#[cfg(test)]
mod source_bound_push_tests {
    use super::{PersistentVecStorage, leaf_arc};
    use std::sync::Arc;

    #[test]
    fn unique_append_preserves_leaf_identity_and_shared_append_copies_only_touched_leaf() {
        let mut values = PersistentVecStorage::<Arc<usize>, 8>::default();
        for i in 0..21 {
            values.push(Arc::new(i));
        }
        let before = leaf_arc(&values.root, values.levels, 2).unwrap().clone();
        values.push(Arc::new(21));
        let after = leaf_arc(&values.root, values.levels, 2).unwrap();
        // The diagnostic Arc held in `before` itself pins the leaf, so this
        // push must COW while preserving `before` untouched.
        assert!(!Arc::ptr_eq(&before, after));
        assert!(matches!(before.as_ref(), super::Node::Leaf(page) if page.len() == 5));
        drop(before);
        let root_before = Arc::as_ptr(&values.root);
        let leaf_before = Arc::as_ptr(leaf_arc(&values.root, values.levels, 2).unwrap());
        values.push(Arc::new(22));
        assert_eq!(root_before, Arc::as_ptr(&values.root));
        assert_eq!(
            leaf_before,
            Arc::as_ptr(leaf_arc(&values.root, values.levels, 2).unwrap())
        );

        let snapshot = values.clone();
        values.push(Arc::new(23));
        assert_eq!(snapshot.len(), 23);
        assert_eq!(*snapshot[22].as_ref(), 22);
        assert!(!values.shares_page_with(&snapshot, 22));
        assert!(values.shares_page_with(&snapshot, 0));
    }

    #[test]
    fn append_across_radix_growth_does_not_mutate_pinned_prefix() {
        let mut values = PersistentVecStorage::<usize, 8>::default();
        for n in 0..250 {
            values.push(n);
        }
        let original = values.clone();
        for n in 250..900 {
            values.push(n);
        }
        assert_eq!(original.len(), 250);
        assert_eq!(values.len(), 900);
        assert!(original.is_exact_prefix_of(&values));
        assert_eq!(original[249], 249);
        assert_eq!(values[899], 899);
        assert!(values.shares_page_with(&original, 16));
        let mut fork = original.clone();
        fork.push(7777);
        assert_eq!(fork[250], 7777);
        assert_eq!(values[250], 250);
        assert_eq!(original.len(), 250);
    }
}

#[cfg(test)]
mod stage20_radix_cow_tests {
    use super::PersistentVecStorage;

    #[test]
    fn overwrites_reuse_unique_page_and_keep_snapshots_immutable() {
        let mut values = PersistentVecStorage::<usize, 16>::from_vec((0..600).collect());
        let original = values.clone();
        let untouched = values.clone();
        assert!(values.shares_page_with(&original, 31));
        values.set(31, 123_456);
        assert!(!values.shares_page_with(&original, 31));
        assert!(values.shares_page_with(&original, 48));
        for index in 0..128 {
            values.set(31, index);
        }
        assert_eq!(values[31], 127);
        assert_eq!(original[31], 31);
        assert_eq!(original, untouched);
        assert_eq!(values.changed_indices(&original), vec![31]);
        assert_eq!(values.as_slice()[31], 127);
        values.set(31, 31);
        assert_eq!(values, original);
        assert!(values.changed_indices(&original).is_empty());
    }

    #[test]
    fn append_complete_pages_copies_only_shared_path_across_radix_levels() {
        let mut values = PersistentVecStorage::<usize, 8>::from_vec((0..255).collect());
        let original = values.clone();
        values.resize_with(515, || 77);
        assert_eq!(values.len(), 515);
        assert_eq!(original.len(), 255);
        assert_eq!(original[254], 254);
        assert_eq!(values[254], 254);
        assert_eq!(values[255], 77);
        assert_eq!(values[514], 77);
        assert_eq!(values.changed_indices(&original), (255..515).collect::<Vec<_>>());
        values.truncate(257);
        values.resize_with(521, || 19);
        assert_eq!(values[256], 77);
        assert_eq!(values[257], 19);
        assert_eq!(values[520], 19);
        assert_eq!(original.as_slice().len(), 255);
    }
}

#[cfg(test)]
mod stage21_suffix_prune_tests {
    use super::{PersistentVecStorage, leaf_arc};
    use std::sync::Arc;

    #[test]
    fn exclusive_leaf_updates_preserve_addresses_and_snapshots() {
        let mut values = PersistentVecStorage::<usize, 8>::from_vec((0..90).collect());
        let root_ptr = Arc::as_ptr(&values.root);
        let leaf_ptr = Arc::as_ptr(leaf_arc(&values.root, values.levels, 0).unwrap());
        values.swap(1, 2);
        values.swap_remove(7);
        assert_eq!(root_ptr, Arc::as_ptr(&values.root));
        assert_eq!(leaf_ptr, Arc::as_ptr(leaf_arc(&values.root, values.levels, 0).unwrap()));
        let snapshot = values.clone();
        values.swap(1, 33);
        assert_eq!(snapshot[1], 2);
        assert_eq!(snapshot[33], 33);
        assert!(values.shares_page_with(&snapshot, 72));
        assert!(!values.shares_page_with(&snapshot, 1));
        assert!(!values.shares_page_with(&snapshot, 33));
    }

    #[test]
    fn bulk_suffix_prune_preserves_shared_roots_across_radix_levels() {
        let mut values = PersistentVecStorage::<usize, 8>::from_vec((0..9_000).collect());
        let original = values.clone();
        let root_ptr = Arc::as_ptr(&values.root);
        values.resize(255, 9_999);
        assert_eq!(values.len(), 255);
        assert_eq!(original.len(), 9_000);
        assert_eq!(original[8_999], 8_999);
        assert_eq!(values[254], 254);
        assert!(values.is_exact_prefix_of(&original));
        assert!(values.shares_page_with(&original, 0));
        values.resize(8_400, 7_777);
        assert_eq!(values[8_399], 7_777);
        assert_eq!(original[8_399], 8_399);
        let lone_root = Arc::as_ptr(&values.root);
        values.resize(8_193, 0);
        assert_eq!(lone_root, Arc::as_ptr(&values.root));
        assert_ne!(root_ptr, Arc::as_ptr(&values.root));
        assert_eq!(values[8_192], 7_777);
    }

    #[test]
    fn mixed_removals_crossing_pages_agree_with_dense_oracle() {
        for initial in [1, 7, 8, 9, 31, 64, 65, 255, 256, 257, 513, 8193] {
            let mut actual = PersistentVecStorage::<usize, 8>::from_vec((0..initial).collect());
            let initial_snapshot = actual.clone();
            let mut oracle: Vec<usize> = (0..initial).collect();
            for step in 0..initial.min(72) {
                let index = (step * 73 + 5) % oracle.len();
                match step % 4 {
                    0 => assert_eq!(actual.remove(index), oracle.remove(index)),
                    1 => assert_eq!(actual.swap_remove(index), oracle.swap_remove(index)),
                    2 => {
                        let other = (step * 17 + 7) % oracle.len();
                        actual.swap(index, other);
                        oracle.swap(index, other);
                        assert_eq!(actual.pop(), oracle.pop());
                    }
                    _ => {
                        actual.resize(oracle.len() - 1, 0);
                        oracle.pop();
                    }
                }
                assert_eq!(actual.iter().copied().collect::<Vec<_>>(), oracle);
                assert_eq!(initial_snapshot.len(), initial);
                assert_eq!(initial_snapshot[initial - 1], initial - 1);
            }
        }
    }
}
