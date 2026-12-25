use cfmd_allocator::PersistentAllocation;
type PageVec<T> = Vec<T, PersistentAllocation>;

use crate::diagnostics;

use std::{
    collections::BTreeSet,
    sync::{Arc, OnceLock, Weak},
};

use super::BRANCH;

fn empty_branch<T>() -> PageVec<Option<Arc<Node<T>>>> {
    let mut children = Vec::with_capacity_in(BRANCH, PersistentAllocation);
    children.resize_with(BRANCH, || None);
    children
}

#[derive(Debug, Clone)]
enum Node<T> {
    Branch(PageVec<Option<Arc<Node<T>>>>),
    Leaf(PageVec<T>),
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
    contiguous_cache: OnceLock<PageVec<T>>,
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
            root: Arc::new(Node::Branch(empty_branch())),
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
        Self::from_owned_iter(iter)
    }
}

impl<T: Clone, const PAGE_SIZE: usize> PersistentVecStorage<T, PAGE_SIZE> {
    #[must_use]
    pub fn from_vec(values: Vec<T>) -> Self {
        Self::from_owned_iter(values)
    }

    fn from_owned_iter(values: impl IntoIterator<Item = T>) -> Self {
        let mut out = Self::default();
        let mut values = values.into_iter();
        while let Some(first) = values.next() {
            let mut page = Vec::with_capacity_in(PAGE_SIZE, PersistentAllocation);
            page.push(first);
            page.extend(values.by_ref().take(PAGE_SIZE - 1));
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
        let first_page = index / PAGE_SIZE;
        let last_page = (self.len - 1) / PAGE_SIZE;
        if (first_page..=last_page).all(|page| unique_leaf_path(&self.root, self.levels, page)) {
            let removed =
                unique_page_mut(&mut self.root, self.levels, first_page).remove(index % PAGE_SIZE);
            for page_index in first_page..last_page {
                let shifted =
                    unique_page_mut(&mut self.root, self.levels, page_index + 1).remove(0);
                unique_page_mut(&mut self.root, self.levels, page_index).push(shifted);
            }
            if self.len % PAGE_SIZE == 1 {
                prune_suffix(&mut self.root, self.levels, last_page);
            }
            self.len -= 1;
            self.clear_cache();
            return removed;
        }
        let removed = self[index].clone();
        let last_is_singleton = self.len % PAGE_SIZE == 1;
        let mut staged = Arc::clone(&self.root);
        let shift_end = if last_is_singleton {
            last_page.checked_sub(1)
        } else {
            Some(last_page)
        };
        if let Some(end) = shift_end {
            for page_index in first_page..=end {
                let successor = (page_index < last_page).then(|| {
                    self.page(page_index + 1)
                        .and_then(|page| page.first())
                        .expect("successor persistent page")
                        .clone()
                });
                let page = mutable_page(&mut staged, self.levels, page_index);
                page.remove(if page_index == first_page {
                    index % PAGE_SIZE
                } else {
                    0
                });
                if let Some(value) = successor {
                    page.push(value);
                }
            }
        }
        if last_is_singleton {
            prune_suffix(&mut staged, self.levels, last_page);
        }
        self.len -= 1;
        let previous = std::mem::replace(&mut self.root, staged);
        drop(previous);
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
        let left_page_index = left / PAGE_SIZE;
        let right_page_index = right / PAGE_SIZE;
        self.clear_cache();
        if left_page_index == right_page_index {
            mutable_page(&mut self.root, self.levels, left_page_index)
                .swap(left % PAGE_SIZE, right % PAGE_SIZE);
        } else if unique_leaf_path(&self.root, self.levels, left_page_index)
            && unique_leaf_path(&self.root, self.levels, right_page_index)
        {
            let left_value = self[left].clone();
            let right_value = std::mem::replace(
                &mut unique_page_mut(&mut self.root, self.levels, right_page_index)
                    [right % PAGE_SIZE],
                left_value,
            );
            let redundant = std::mem::replace(
                &mut unique_page_mut(&mut self.root, self.levels, left_page_index)
                    [left % PAGE_SIZE],
                right_value,
            );
            drop(redundant);
        } else {
            let mut left_page = self
                .page(left_page_index)
                .expect("existing persistent page")
                .clone();
            let mut right_page = self
                .page(right_page_index)
                .expect("existing persistent page")
                .clone();
            std::mem::swap(
                &mut left_page[left % PAGE_SIZE],
                &mut right_page[right % PAGE_SIZE],
            );
            self.root = set_two_pages(
                &self.root,
                self.levels,
                left_page_index,
                left_page,
                right_page_index,
                Some(right_page),
            );
        }
    }

    pub fn swap_remove(&mut self, index: usize) -> T {
        self.clear_cache();
        assert!(index < self.len, "persistent vector index out of bounds");
        let last_index = self.len - 1;
        let first_page_index = index / PAGE_SIZE;
        let final_page_index = last_index / PAGE_SIZE;
        if unique_leaf_path(&self.root, self.levels, first_page_index)
            && unique_leaf_path(&self.root, self.levels, final_page_index)
        {
            let last = unique_page_mut(&mut self.root, self.levels, final_page_index)
                .pop()
                .expect("non-empty persistent page");
            let removed = if index == last_index {
                last
            } else {
                std::mem::replace(
                    &mut unique_page_mut(&mut self.root, self.levels, first_page_index)
                        [index % PAGE_SIZE],
                    last,
                )
            };
            if last_index % PAGE_SIZE == 0 {
                prune_suffix(&mut self.root, self.levels, final_page_index);
            }
            self.len -= 1;
            self.clear_cache();
            return removed;
        }
        if index == last_index {
            return self.pop_last();
        }

        let removed = self[index].clone();
        let page_index = index / PAGE_SIZE;
        let last_page_index = last_index / PAGE_SIZE;
        if page_index == last_page_index {
            let mut page = self
                .page(page_index)
                .expect("existing persistent page")
                .clone();
            let last = page.pop().expect("non-empty persistent page");
            page[index % PAGE_SIZE] = last;
            self.root = set_page(&self.root, self.levels, page_index, Some(page));
            self.len -= 1;
            return removed;
        }

        let last = self[last_index].clone();
        let mut first_page = self
            .page(page_index)
            .expect("existing persistent page")
            .clone();
        first_page[index % PAGE_SIZE] = last;
        let mut final_page = self
            .page(last_page_index)
            .expect("existing persistent page")
            .clone();
        final_page.pop();
        self.root = set_two_pages(
            &self.root,
            self.levels,
            page_index,
            first_page,
            last_page_index,
            (!final_page.is_empty()).then_some(final_page),
        );
        self.len -= 1;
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
            let mut page = self
                .page(page_index)
                .expect("existing persistent page")
                .clone();
            let added = (PAGE_SIZE - page.len()).min(new_len - self.len);
            page.extend((0..added).map(|_| f()));
            self.root = set_page(&self.root, self.levels, page_index, Some(page));
            self.len += added;
        }

        while self.len < new_len {
            let added = PAGE_SIZE.min(new_len - self.len);
            let mut page = Vec::with_capacity_in(PAGE_SIZE, PersistentAllocation);
            page.extend((0..added).map(|_| f()));
            self.append_page(page);
        }
    }

    pub fn as_slice(&self) -> &[T] {
        self.contiguous_cache
            .get_or_init(|| {
                diagnostics::vec_contiguous_materialization(self.len);
                let mut values = Vec::with_capacity_in(self.len, PersistentAllocation);
                values.extend(self.iter().cloned());
                values
            })
            .as_slice()
    }

    /// Removes a suffix without materializing surviving pages. Pinned snapshots
    /// retain their original root and all untouched pages remain shared.
    pub fn truncate(&mut self, new_len: usize) {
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
                self.root = Arc::new(Node::Branch(empty_branch()));
            }
            self.levels = 1;
            self.len = 0;
            self.clear_cache();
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
        self.clear_cache();
    }

    fn pop_last(&mut self) -> T {
        assert!(self.len > 0, "cannot pop empty persistent vector");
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
        self.clear_cache();
        value
    }

    /// Builds a private revision while retaining complete, position-aligned
    /// source leaf pages. Returns None for invalid indices or insufficient reuse.
    #[must_use]
    pub fn select_positions_reusing_pages(
        &self,
        positions: &[usize],
        minimum_shared_pages: usize,
    ) -> Option<Self> {
        if positions.iter().any(|&position| position >= self.len) {
            return None;
        }
        let shareable = positions
            .chunks(PAGE_SIZE)
            .filter(|chunk| self.shareable_leaf(chunk).is_some())
            .count();
        if shareable < minimum_shared_pages {
            return None;
        }
        let mut result = Self::default();
        let subtree_len = BRANCH.checked_mul(PAGE_SIZE);
        let mut offset = 0;
        while offset < positions.len() {
            if let Some(span) = subtree_len
                && result.len % span == 0
                && positions.len() - offset >= span
            {
                let first = positions[offset];
                if first % span == 0
                    && first.checked_add(span).is_some_and(|end| end <= self.len)
                    && positions[offset..offset + span]
                        .iter()
                        .copied()
                        .eq(first..first + span)
                    && let Some(branch) = branch_arc_at(&self.root, self.levels, first / PAGE_SIZE)
                {
                    if result.len == 0 {
                        result.root = Arc::clone(branch);
                        result.levels = 1;
                    } else {
                        let page_index = result.len / PAGE_SIZE;
                        result.ensure_page_capacity(page_index + BRANCH - 1);
                        insert_prepared_branch(
                            &mut result.root,
                            result.levels,
                            page_index,
                            Arc::clone(branch),
                        );
                    }
                    result.len += span;
                    offset += span;
                    continue;
                }
            }
            let chunk_end = (offset + PAGE_SIZE).min(positions.len());
            let chunk = &positions[offset..chunk_end];
            let leaf =
                match self.shareable_leaf(chunk) {
                    Some(shared) => Arc::clone(shared),
                    None => {
                        let mut page = Vec::with_capacity_in(PAGE_SIZE, PersistentAllocation);
                        page.extend(chunk.iter().map(|&position| {
                            self.get(position).expect("prevalidated index").clone()
                        }));
                        diagnostics::vec_leaf_node_allocated();
                        Arc::new(Node::Leaf(page))
                    }
                };
            let page_index = result.len / PAGE_SIZE;
            result.ensure_page_capacity(page_index);
            insert_prepared_leaf(&mut result.root, result.levels, page_index, leaf);
            result.len += chunk.len();
            offset = chunk_end;
        }
        Some(result)
    }

    fn shareable_leaf(&self, chunk: &[usize]) -> Option<&Arc<Node<T>>> {
        let &first = chunk.first()?;
        if first % PAGE_SIZE != 0 || first.checked_add(chunk.len())? > self.len {
            return None;
        }
        if !chunk.iter().copied().eq(first..first + chunk.len()) {
            return None;
        }
        let leaf = leaf_arc(&self.root, self.levels, first / PAGE_SIZE)?;
        match leaf.as_ref() {
            Node::Leaf(page) if page.len() == chunk.len() => Some(leaf),
            _ => None,
        }
    }

    fn append_page(&mut self, page: PageVec<T>) {
        self.clear_cache();
        debug_assert!(!page.is_empty() && page.len() <= PAGE_SIZE);
        debug_assert_eq!(self.len % PAGE_SIZE, 0);
        let page_index = self.len / PAGE_SIZE;
        self.ensure_page_capacity(page_index);
        let len = page.len();
        diagnostics::vec_leaf_node_allocated();
        append_owned_leaf(
            &mut self.root,
            self.levels,
            page_index,
            Arc::new(Node::Leaf(page)),
        );
        self.len += len;
    }

    fn ensure_page_capacity(&mut self, page_index: usize) {
        while page_index >= page_capacity(self.levels) {
            let mut children = empty_branch();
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

    /// Requested layout of the already existing radix path for the next
    /// mutation. A cloned parent shares its old child even if it was the
    /// child's only owner; weak-only dissociation moves the old value.
    pub fn existing_cow_path_layout1547(&self, index: usize) -> Option<usize> {
        use std::{alloc::Layout, sync::atomic::AtomicUsize};
        if index >= self.len {
            return None;
        }
        let header = Layout::new::<[AtomicUsize; 2]>()
            .extend(Layout::new::<Node<T>>())
            .ok()?
            .0
            .pad_to_align()
            .size();
        let mut node = &self.root;
        let mut page_index = index / PAGE_SIZE;
        let mut levels = self.levels;
        let mut forced = false;
        let mut total = 0usize;
        loop {
            let cloned = forced || Arc::strong_count(node) > 1;
            if cloned || Arc::weak_count(node) > 0 {
                total = total.checked_add(header)?;
            }
            match node.as_ref() {
                Node::Branch(children) => {
                    if levels == 0 {
                        return None;
                    }
                    if cloned {
                        total = total.checked_add(
                            Layout::array::<Option<Arc<Node<T>>>>(children.len())
                                .ok()?
                                .size(),
                        )?;
                    }
                    let divisor = page_capacity(levels - 1);
                    node = children.get((page_index / divisor) % BRANCH)?.as_ref()?;
                    page_index %= divisor;
                    levels -= 1;
                    forced = cloned;
                }
                Node::Leaf(values) => {
                    if levels != 0 {
                        return None;
                    }
                    if cloned {
                        total = total.checked_add(Layout::array::<T>(values.len()).ok()?.size())?;
                    }
                    return Some(total);
                }
            }
        }
    }

    /// Requested layout for the next radix append before any page is built.
    /// Existing private pages stay in place; a full frontier only builds the
    /// missing suffix, while a shared partial leaf clones fixed page capacity.
    pub fn next_push_layout1633(&self) -> Option<usize> {
        use std::{alloc::Layout, sync::atomic::AtomicUsize};
        let header = Layout::new::<[AtomicUsize; 2]>()
            .extend(Layout::new::<Node<T>>())
            .ok()?
            .0
            .pad_to_align()
            .size();
        let branch = Layout::array::<Option<Arc<Node<T>>>>(BRANCH).ok()?.size();
        let leaf = Layout::array::<T>(PAGE_SIZE).ok()?.size();
        let new_branch = header.checked_add(branch)?;
        let new_leaf = header.checked_add(leaf)?;
        let mut page_index = self.len / PAGE_SIZE;
        let mut levels = self.levels;
        if page_index >= page_capacity(levels) {
            // A new root and its one vacant chain. No old branch is cloned.
            return new_branch
                .checked_mul(levels.checked_add(1)?)?
                .checked_add(new_leaf);
        }
        let mut node = &self.root;
        let mut forced = false;
        let mut total = 0usize;
        loop {
            let cloned = forced || Arc::strong_count(node) > 1;
            if cloned || Arc::weak_count(node) > 0 {
                total = total.checked_add(header)?;
            }
            match node.as_ref() {
                Node::Branch(children) => {
                    if levels == 0 {
                        return None;
                    }
                    if cloned {
                        total = total.checked_add(branch)?;
                    }
                    let divisor = page_capacity(levels - 1);
                    let Some(child) = children.get((page_index / divisor) % BRANCH)?.as_ref()
                    else {
                        return total
                            .checked_add(new_branch.checked_mul(levels - 1)?)?
                            .checked_add(new_leaf);
                    };
                    node = child;
                    page_index %= divisor;
                    levels -= 1;
                    forced = cloned;
                }
                Node::Leaf(values) => {
                    if levels != 0 {
                        return None;
                    }
                    if cloned || values.capacity() < PAGE_SIZE {
                        total = total.checked_add(leaf)?;
                    }
                    return Some(total);
                }
            }
        }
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
    pub fn has_shared_root(&self) -> bool {
        Arc::strong_count(&self.root) > 1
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

    /// Exact requested radix owner geometry of the consuming construction,
    /// not the historical live-element estimate (partial leaves allocate
    /// a complete page; even an empty value has one branch root).
    pub fn owned_bulk_layout1396(len: usize) -> Option<usize> {
        use std::{alloc::Layout, sync::atomic::AtomicUsize};
        let arc = Layout::new::<(AtomicUsize, AtomicUsize)>()
            .extend(Layout::new::<Node<T>>())
            .ok()?
            .0
            .pad_to_align()
            .size();
        let leaf = arc.checked_add(Layout::array::<T>(PAGE_SIZE).ok()?.size())?;
        let branch = arc.checked_add(Layout::array::<Option<Arc<Node<T>>>>(BRANCH).ok()?.size())?;
        let leaves = len.div_ceil(PAGE_SIZE);
        let mut nodes = leaves.div_ceil(BRANCH).max(1);
        let mut level = nodes;
        while level > 1 {
            level = level.div_ceil(BRANCH);
            nodes = nodes.checked_add(level)?;
        }
        leaf.checked_mul(leaves)?
            .checked_add(branch.checked_mul(nodes)?)
    }

    pub fn radix_requested_layout1396(&self) -> Option<usize> {
        use std::{alloc::Layout, sync::atomic::AtomicUsize};
        let arc = Layout::new::<(AtomicUsize, AtomicUsize)>()
            .extend(Layout::new::<Node<T>>())
            .ok()?
            .0
            .pad_to_align()
            .size();
        fn measure<T>(node: &Node<T>, arc: usize) -> Option<usize> {
            match node {
                Node::Leaf(items) => arc.checked_add(
                    std::alloc::Layout::array::<T>(items.capacity())
                        .ok()?
                        .size(),
                ),
                Node::Branch(children) => {
                    let base = arc.checked_add(
                        std::alloc::Layout::array::<Option<Arc<Node<T>>>>(children.capacity())
                            .ok()?
                            .size(),
                    )?;
                    children
                        .iter()
                        .flatten()
                        .try_fold(base, |sum, child| sum.checked_add(measure(child, arc)?))
                }
            }
        }
        measure(&self.root, arc)
    }

    #[must_use]
    pub fn estimated_heap_bytes(&self) -> usize {
        let element_bytes = self.len.saturating_mul(std::mem::size_of::<T>());
        let pages = self.len.div_ceil(PAGE_SIZE);
        element_bytes.saturating_add(pages.saturating_mul(std::mem::size_of::<Arc<Node<T>>>() * 2))
    }

    fn page(&self, page_index: usize) -> Option<&PageVec<T>> {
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

fn page<T>(node: &Node<T>, levels: usize, page_index: usize) -> Option<&PageVec<T>> {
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
                    let Node::Leaf(prior) = leaf.as_ref() else {
                        unreachable!("persistent vector leaf path must terminate in a leaf")
                    };
                    // Vec::clone gives capacity equal to len. Pushing into
                    // that clone would allocate again, commonly doubling a
                    // nearly-full leaf beyond the native page geometry.
                    let mut page = Vec::with_capacity_in(PAGE_SIZE, PersistentAllocation);
                    page.extend_from_slice(prior);
                    page.push(value);
                    *leaf = Arc::new(Node::Leaf(page));
                    return;
                }
                let Node::Leaf(page) = Arc::make_mut(leaf) else {
                    unreachable!("persistent vector leaf path must terminate in a leaf")
                };
                debug_assert!(page.len() < PAGE_SIZE);
                if page.capacity() < PAGE_SIZE {
                    page.reserve_exact(PAGE_SIZE - page.len());
                }
                page.push(value);
            }
            None => {
                diagnostics::vec_leaf_node_allocated();
                let mut page = Vec::with_capacity_in(PAGE_SIZE, PersistentAllocation);
                page.push(value);
                *child = Some(Arc::new(Node::Leaf(page)));
            }
        }
    } else {
        let nested = child.get_or_insert_with(|| {
            diagnostics::vec_branch_node_allocated();
            Arc::new(Node::Branch(empty_branch()))
        });
        push_to_page::<T, PAGE_SIZE>(nested, levels - 1, page_index % divisor, value);
    }
}

#[cfg(test)]
#[test]
fn cont1503_shared_append_keeps_exact_leaf_capacity() {
    type V = PersistentVecWithPage<u64, 64>;
    let mut current = V::from_vec((0..63).collect());
    let partial = current.clone();
    let capacity = |v: &V, index: usize| {
        let leaf = leaf_arc(&v.root, v.levels, index / 64).unwrap();
        let Node::Leaf(values) = leaf.as_ref() else {
            panic!("expected leaf");
        };
        values.capacity()
    };
    assert_eq!(capacity(&partial, 0), 64);
    current.push(63);
    assert_eq!(capacity(&current, 0), 64);
    assert!(!current.shares_page_with(&partial, 0));
    let sealed = current.clone();
    current.push(64);
    assert_eq!(capacity(&current, 64), 64);
    assert!(current.shares_page_with(&sealed, 0));
    assert_eq!(
        partial.iter().copied().collect::<Vec<_>>(),
        (0..63).collect::<Vec<_>>()
    );
    assert_eq!(
        current.iter().copied().collect::<Vec<_>>(),
        (0..65).collect::<Vec<_>>()
    );
}

fn unique_leaf_path<T>(node: &Arc<Node<T>>, levels: usize, page_index: usize) -> bool {
    if Arc::strong_count(node) != 1 || Arc::weak_count(node) != 0 {
        return false;
    }
    let Node::Branch(children) = node.as_ref() else {
        return false;
    };
    let divisor = page_capacity(levels.saturating_sub(1));
    let child_index = (page_index / divisor) % BRANCH;
    let Some(child) = children[child_index].as_ref() else {
        return false;
    };
    if levels == 1 {
        Arc::strong_count(child) == 1
            && Arc::weak_count(child) == 0
            && matches!(child.as_ref(), Node::Leaf(_))
    } else {
        unique_leaf_path(child, levels - 1, page_index % divisor)
    }
}

fn unique_page_mut<T>(
    node: &mut Arc<Node<T>>,
    levels: usize,
    page_index: usize,
) -> &mut PageVec<T> {
    let Node::Branch(children) = Arc::get_mut(node).expect("prechecked unique radix branch") else {
        unreachable!("persistent vector root must be a branch")
    };
    let divisor = page_capacity(levels.saturating_sub(1));
    let child_index = (page_index / divisor) % BRANCH;
    let child = children[child_index]
        .as_mut()
        .expect("present persistent leaf path");
    if levels == 1 {
        let Node::Leaf(page) = Arc::get_mut(child).expect("prechecked unique leaf") else {
            unreachable!("persistent vector leaf must be terminal")
        };
        page
    } else {
        unique_page_mut(child, levels - 1, page_index % divisor)
    }
}

fn mutable_page<T: Clone>(
    node: &mut Arc<Node<T>>,
    levels: usize,
    page_index: usize,
) -> &mut PageVec<T> {
    let Node::Branch(children) = Arc::make_mut(node) else {
        unreachable!("persistent vector root must be a branch")
    };
    let divisor = page_capacity(levels.saturating_sub(1));
    let child_index = (page_index / divisor) % BRANCH;
    let child = children[child_index]
        .as_mut()
        .expect("existing persistent page path");
    if levels == 1 {
        let Node::Leaf(values) = Arc::make_mut(child) else {
            unreachable!("persistent vector leaf must be terminal")
        };
        values
    } else {
        mutable_page(child, levels - 1, page_index % divisor)
    }
}

fn prune_suffix<T: Clone>(node: &mut Arc<Node<T>>, levels: usize, first_removed_page: usize) {
    if first_removed_page >= page_capacity(levels) {
        return;
    }
    let Node::Branch(children) = Arc::make_mut(node) else {
        unreachable!("persistent vector radix node must be a branch")
    };
    let divisor = page_capacity(levels.saturating_sub(1));
    let boundary = first_removed_page / divisor;
    let remainder = first_removed_page % divisor;
    if remainder != 0 && levels > 1 {
        if let Some(child) = children[boundary].as_mut() {
            prune_suffix(child, levels - 1, remainder);
        }
    }
    let discard_from = boundary + usize::from(remainder != 0);
    for child in children.iter_mut().skip(discard_from) {
        *child = None;
    }
}

fn branch_arc_at<T>(
    root: &Arc<Node<T>>,
    levels: usize,
    page_index: usize,
) -> Option<&Arc<Node<T>>> {
    if levels == 1 {
        return matches!(root.as_ref(), Node::Branch(_)).then_some(root);
    }
    let Node::Branch(children) = root.as_ref() else {
        return None;
    };
    let divisor = page_capacity(levels - 1);
    let child = children.get((page_index / divisor) % BRANCH)?.as_ref()?;
    if levels == 2 {
        matches!(child.as_ref(), Node::Branch(_)).then_some(child)
    } else {
        branch_arc_at(child, levels - 1, page_index % divisor)
    }
}

fn insert_prepared_branch<T>(
    root: &mut Arc<Node<T>>,
    levels: usize,
    page_index: usize,
    shared: Arc<Node<T>>,
) {
    assert!(levels >= 2);
    let Node::Branch(children) =
        Arc::get_mut(root).expect("newly prepared radix directory is privately owned")
    else {
        unreachable!("prepared radix root is a branch")
    };
    let divisor = page_capacity(levels - 1);
    let child_index = (page_index / divisor) % BRANCH;
    if levels == 2 {
        debug_assert!(children[child_index].is_none());
        children[child_index] = Some(shared);
    } else {
        let child = children[child_index].get_or_insert_with(|| {
            diagnostics::vec_branch_node_allocated();
            Arc::new(Node::Branch(empty_branch()))
        });
        insert_prepared_branch(child, levels - 1, page_index % divisor, shared);
    }
}

/// Install a newly built page into a unique path, or copy only the shared radix
/// branches. Unlike the prepared-selection path, the caller may have snapshots.
fn append_owned_leaf<T: Clone>(
    root: &mut Arc<Node<T>>,
    levels: usize,
    page_index: usize,
    leaf: Arc<Node<T>>,
) {
    if Arc::strong_count(root) > 1 {
        diagnostics::vec_child_cow();
    }
    let Node::Branch(children) = Arc::make_mut(root) else {
        unreachable!("radix root is a branch")
    };
    let divisor = page_capacity(levels.saturating_sub(1));
    let child_index = (page_index / divisor) % BRANCH;
    if levels == 1 {
        debug_assert!(children[child_index].is_none());
        children[child_index] = Some(leaf);
    } else {
        let child = children[child_index].get_or_insert_with(|| {
            diagnostics::vec_branch_node_allocated();
            Arc::new(Node::Branch(empty_branch()))
        });
        append_owned_leaf(child, levels - 1, page_index % divisor, leaf);
    }
}

fn insert_prepared_leaf<T>(
    root: &mut Arc<Node<T>>,
    levels: usize,
    page_index: usize,
    leaf: Arc<Node<T>>,
) {
    let Node::Branch(children) =
        Arc::get_mut(root).expect("newly prepared radix directory is privately owned")
    else {
        unreachable!("prepared radix root is a branch")
    };
    let divisor = page_capacity(levels.saturating_sub(1));
    let child_index = (page_index / divisor) % BRANCH;
    if levels == 1 {
        debug_assert!(children[child_index].is_none());
        children[child_index] = Some(leaf);
    } else {
        let child = children[child_index].get_or_insert_with(|| {
            diagnostics::vec_branch_node_allocated();
            Arc::new(Node::Branch(empty_branch()))
        });
        insert_prepared_leaf(child, levels - 1, page_index % divisor, leaf);
    }
}

fn set_page<T>(
    node: &Arc<Node<T>>,
    levels: usize,
    page_index: usize,
    page: Option<PageVec<T>>,
) -> Arc<Node<T>> {
    let Node::Branch(existing) = node.as_ref() else {
        unreachable!("persistent vector root must be a branch")
    };
    let mut children = existing.clone();
    let divisor = page_capacity(levels.saturating_sub(1));
    let child_index = (page_index / divisor) % BRANCH;
    if levels == 1 {
        children[child_index] = page.map(|page| {
            diagnostics::vec_leaf_node_allocated();
            Arc::new(Node::Leaf(page))
        });
    } else {
        let child = children[child_index]
            .clone()
            .unwrap_or_else(|| Arc::new(Node::Branch(empty_branch())));
        children[child_index] = Some(set_page(&child, levels - 1, page_index % divisor, page));
    }
    diagnostics::vec_branch_node_allocated();
    Arc::new(Node::Branch(children))
}

fn set_two_pages<T>(
    node: &Arc<Node<T>>,
    levels: usize,
    first_index: usize,
    first_page: PageVec<T>,
    second_index: usize,
    second_page: Option<PageVec<T>>,
) -> Arc<Node<T>> {
    debug_assert_ne!(first_index, second_index);
    let Node::Branch(existing) = node.as_ref() else {
        unreachable!("persistent vector root must be a branch")
    };
    let mut children = existing.clone();
    let divisor = page_capacity(levels.saturating_sub(1));
    let first_child = (first_index / divisor) % BRANCH;
    let second_child = (second_index / divisor) % BRANCH;
    if levels == 1 {
        diagnostics::vec_leaf_node_allocated();
        children[first_child] = Some(Arc::new(Node::Leaf(first_page)));
        children[second_child] = second_page.map(|page| {
            diagnostics::vec_leaf_node_allocated();
            Arc::new(Node::Leaf(page))
        });
    } else if first_child == second_child {
        let child = children[first_child]
            .clone()
            .expect("both existing pages share a present radix child");
        children[first_child] = Some(set_two_pages(
            &child,
            levels - 1,
            first_index % divisor,
            first_page,
            second_index % divisor,
            second_page,
        ));
    } else {
        let first = children[first_child]
            .clone()
            .expect("first existing page has a radix child");
        let second = children[second_child]
            .clone()
            .expect("last existing page has a radix child");
        children[first_child] = Some(set_page(
            &first,
            levels - 1,
            first_index % divisor,
            Some(first_page),
        ));
        children[second_child] = Some(set_page(
            &second,
            levels - 1,
            second_index % divisor,
            second_page,
        ));
    }
    diagnostics::vec_branch_node_allocated();
    Arc::new(Node::Branch(children))
}

#[cfg(test)]
mod cont882_two_path_tests {
    use super::PersistentVecWithPage;

    #[test]
    fn two_path_swap_remove_preserves_exact_values_and_pinned_snapshots() {
        for size in [1, 2, 8, 9, 31, 32, 33, 64, 65, 1024, 1025, 32769, 65536] {
            let mut expected: Vec<String> = (0..size).map(|n| format!("λ{n:07}")).collect();
            let mut actual: PersistentVecWithPage<String, 32> = expected.clone().into();
            let pinned = actual.clone();
            let original = expected.clone();
            for operation in 0..size.min(91) {
                let index = (operation * 73 + operation * operation + 3) % expected.len();
                assert_eq!(actual.swap_remove(index), expected.swap_remove(index));
                assert_eq!(actual.len(), expected.len());
                assert!(actual.iter().eq(expected.iter()));
                assert!(pinned.iter().eq(original.iter()));
            }
        }
    }

    #[test]
    fn two_path_swap_remove_staging_rolls_back_when_value_clone_panics() {
        use std::sync::{
            Arc,
            atomic::{AtomicIsize, Ordering},
        };

        #[derive(Debug)]
        struct CloneWithFailure {
            value: usize,
            remaining: Arc<AtomicIsize>,
        }

        impl Clone for CloneWithFailure {
            fn clone(&self) -> Self {
                assert!(
                    self.remaining.fetch_sub(1, Ordering::SeqCst) > 0,
                    "injected clone failure",
                );
                Self {
                    value: self.value,
                    remaining: Arc::clone(&self.remaining),
                }
            }
        }

        for available in [0, 1, 2, 4, 8, 10] {
            let remaining = Arc::new(AtomicIsize::new(available));
            let values = (0..65)
                .map(|value| CloneWithFailure {
                    value,
                    remaining: Arc::clone(&remaining),
                })
                .collect::<Vec<_>>();
            let mut live: PersistentVecWithPage<CloneWithFailure, 8> = values.into();
            let snapshot = live.clone();
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                live.swap_remove(3);
            }));
            assert!(result.is_err());
            assert_eq!(live.len(), 65);
            assert!(
                live.iter()
                    .enumerate()
                    .all(|(index, value)| value.value == index)
            );
            assert!(
                snapshot
                    .iter()
                    .enumerate()
                    .all(|(index, value)| value.value == index)
            );
            remaining.store(1000, Ordering::SeqCst);
            assert_eq!(live.swap_remove(3).value, 3);
            assert_eq!(live[3].value, 64);
            assert_eq!(snapshot[3].value, 3);
        }
    }

    #[test]
    fn two_path_swap_remove_clears_last_page_without_shifting_ids() {
        let mut actual: PersistentVecWithPage<i64, 8> = (0..5000).collect();
        let original = actual.clone();
        let mut expected: Vec<i64> = (0..5000).collect();
        for i in 0..3000 {
            let index = (i * 1709 + 17) % expected.len();
            assert_eq!(actual.swap_remove(index), expected.swap_remove(index));
            for index in [0, expected.len() / 2, expected.len() - 1] {
                assert_eq!(actual[index], expected[index]);
            }
        }
        assert_eq!(original.len(), 5000);
        assert_eq!(original[4999], 4999);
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
mod cont883_bulk_surgery_tests {
    use super::PersistentVecWithPage;
    use std::sync::{
        Arc,
        atomic::{AtomicIsize, Ordering},
    };

    #[test]
    fn mixed_remove_swap_and_bulk_shrink_matches_dense_and_preserves_history() {
        for size in [1, 2, 7, 8, 9, 31, 32, 33, 64, 65, 257, 1025, 8193] {
            let original = (0..size).map(|i| format!("λ{i:08}")).collect::<Vec<_>>();
            let mut live: PersistentVecWithPage<String, 8> = original.clone().into();
            let old = live.clone();
            let mut oracle = original.clone();
            for step in 0..size.min(77) {
                if step % 9 == 0 && oracle.len() > 1 {
                    let target = oracle.len() - 1 - ((step * 23) % oracle.len().min(7));
                    live.resize(target, String::new());
                    oracle.truncate(target);
                } else if step % 3 == 0 && oracle.len() > 1 {
                    let left = (step * 37 + 7) % oracle.len();
                    let right = (step * 17 + 11) % oracle.len();
                    live.swap(left, right);
                    oracle.swap(left, right);
                } else if !oracle.is_empty() {
                    let pos = (step * 13 + 5) % oracle.len();
                    assert_eq!(live.remove(pos), oracle.remove(pos));
                }
                assert_eq!(
                    live.iter().cloned().collect::<Vec<_>>(),
                    oracle,
                    "size={size}, step={step}"
                );
                assert_eq!(old.iter().cloned().collect::<Vec<_>>(), original);
                assert_eq!(live.as_slice(), oracle.as_slice());
            }
            live.resize(0, String::new());
            assert!(live.is_empty());
            live.push("reinserted".to_owned());
            assert_eq!(&live[0], "reinserted");
            assert_eq!(old.len(), original.len());
        }
    }

    #[derive(Debug)]
    struct PanickingClone {
        value: usize,
        budget: Arc<AtomicIsize>,
    }

    impl Clone for PanickingClone {
        fn clone(&self) -> Self {
            assert!(
                self.budget.fetch_sub(1, Ordering::SeqCst) > 0,
                "injected clone failure"
            );
            Self {
                value: self.value,
                budget: Arc::clone(&self.budget),
            }
        }
    }

    #[test]
    fn multi_page_remove_prepares_all_cow_paths_before_publishing() {
        for budget in [0, 1, 2, 7, 15, 31, 65] {
            let remaining = Arc::new(AtomicIsize::new(budget));
            let mut live: PersistentVecWithPage<PanickingClone, 8> = (0..257)
                .map(|value| PanickingClone {
                    value,
                    budget: Arc::clone(&remaining),
                })
                .collect();
            let held = live.clone();
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| live.remove(3)));
            assert!(
                result.is_err(),
                "clone budget {budget} unexpectedly permitted remove"
            );
            assert_eq!(live.len(), 257);
            for i in 0..257 {
                assert_eq!(live[i].value, i);
                assert_eq!(held[i].value, i);
            }
            remaining.store(10_000, Ordering::SeqCst);
            assert_eq!(live.remove(3).value, 3);
            assert_eq!(live.len(), 256);
            assert_eq!(live[3].value, 4);
            assert_eq!(held[3].value, 3);
        }
    }

    #[test]
    fn pruned_radix_regrows_without_leaking_stale_values() {
        for initial in [1, 8, 9, 255, 256, 257, 8193, 32_769] {
            let mut values: PersistentVecWithPage<i64, 8> = (0..initial as i64).collect();
            let held = values.clone();
            let cuts = [0, 1, 7, 8, 9, 31, 32, 63, 64, 65, 256, 257, 8192];
            for cut in cuts {
                let current = initial.min(cut);
                values.resize(current, 0);
                for i in 0..current {
                    assert_eq!(values[i], i as i64);
                }
                values.resize(initial + 17, -13);
                for i in 0..current {
                    assert_eq!(values[i], i as i64);
                }
                for i in current..initial + 17 {
                    assert_eq!(values[i], -13);
                }
                values.resize(0, 0);
                values.resize(initial, 0);
                for i in 0..initial {
                    values.set(i, i as i64);
                }
                assert_eq!(held.len(), initial);
                assert_eq!(held[initial - 1], (initial - 1) as i64);
            }
        }
    }
}

#[cfg(test)]
mod cont883_unique_move_tests {
    use super::PersistentVecWithPage;

    #[derive(Debug, PartialEq, Eq)]
    struct Unclonable(usize);
    impl Clone for Unclonable {
        fn clone(&self) -> Self {
            panic!("unique swap_remove must move, never clone")
        }
    }

    #[test]
    fn unique_swap_remove_moves_payload_without_cloning() {
        for size in [1, 2, 7, 8, 9, 32, 33, 8193] {
            let mut live: PersistentVecWithPage<Unclonable, 8> =
                (0..size).map(Unclonable).collect();
            let mut oracle: Vec<usize> = (0..size).collect();
            for step in 0..size.min(75) {
                let pos = (step * 41 + 3) % oracle.len();
                assert_eq!(live.swap_remove(pos).0, oracle.swap_remove(pos));
                assert_eq!(live.iter().map(|value| value.0).collect::<Vec<_>>(), oracle);
            }
        }
    }

    #[test]
    fn weak_storage_diagnostics_do_not_break_unique_swap_remove() {
        let mut live: PersistentVecWithPage<usize, 8> = (0..257).collect();
        let unmodified = live.clone();
        let probe = live.unique_storage_probe_against(&PersistentVecWithPage::default());
        assert!(probe.live_nodes() > 0);
        assert_eq!(live.swap_remove(11), 11);
        assert_eq!(live[11], 256);
        assert_eq!(unmodified[11], 11);
    }

    #[test]
    fn unique_remove_moves_values_without_clone_or_new_pages() {
        for initial in [1, 2, 8, 9, 32, 33, 256, 1025] {
            let mut live: PersistentVecWithPage<Unclonable, 8> =
                (0..initial).map(Unclonable).collect();
            let mut oracle: Vec<usize> = (0..initial).collect();
            for step in 0..initial.min(72) {
                let pos = (step * 53 + 7) % oracle.len();
                assert_eq!(live.remove(pos).0, oracle.remove(pos));
                assert_eq!(live.iter().map(|value| value.0).collect::<Vec<_>>(), oracle);
            }
        }
    }

    #[test]
    fn retention_after_unique_fast_path_remains_cow_correct() {
        let mut live: PersistentVecWithPage<usize, 8> = (0..8193).collect();
        let old_index = 1;
        live.swap_remove(6);
        let pinned = live.clone();
        let saved = pinned.iter().copied().collect::<Vec<_>>();
        for step in 0..32 {
            let pos = (step * 79 + 1) % live.len();
            live.swap_remove(pos);
        }
        assert_eq!(pinned.iter().copied().collect::<Vec<_>>(), saved);
        assert_eq!(pinned[old_index], saved[old_index]);
    }
}

#[cfg(test)]
mod cont887_shared_page_selection_tests {
    use super::PersistentVecWithPage;
    use std::{
        panic::{AssertUnwindSafe, catch_unwind},
        sync::Arc,
    };

    #[test]
    fn nonprefix_permutations_reuse_full_pages_in_other_output_positions() {
        let original: PersistentVecWithPage<String, 8> = (0..257)
            .map(|i| format!("row-{i:05}-{}", "Q".repeat(192)))
            .collect();
        let pinned = original.clone();
        let mut positions = (0..32).collect::<Vec<_>>();
        positions.extend(48..64);
        positions.extend(32..48);
        positions.extend(64..69);
        let mut selected = original
            .select_positions_reusing_pages(&positions, 4)
            .unwrap();
        assert_eq!(selected.len(), positions.len());
        assert!(original.shared_structural_node_count_with(&selected) >= 6);
        for (i, &source) in positions.iter().enumerate() {
            assert_eq!(&selected[i], &original[source]);
        }
        selected.set(48, "changed".to_owned());
        assert_eq!(&pinned[32], &original[32]);
        assert_eq!(&selected[48], "changed");
        assert_eq!(pinned.len(), 257);
        assert!(original.select_positions_reusing_pages(&[257], 0).is_none());
        assert!(
            original
                .select_positions_reusing_pages(&[1, 3, 5], 1)
                .is_none()
        );
    }

    #[test]
    fn page_reuse_exact_oracle_for_nonprefix_and_cross_generation_pins() {
        for size in [1, 7, 8, 9, 31, 32, 33, 255, 257, 4097] {
            let initial: PersistentVecWithPage<Arc<String>, 8> = (0..size)
                .map(|n| Arc::new(format!("{n}-{}", "payload".repeat(8))))
                .collect();
            let before = initial.clone();
            let mut selected_positions = (0..size).collect::<Vec<_>>();
            if size > 32 {
                selected_positions.swap(8, 24);
                selected_positions.truncate(size - 3);
            }
            let mut selected = initial
                .select_positions_reusing_pages(&selected_positions, 0)
                .unwrap();
            assert_eq!(
                selected.iter().cloned().collect::<Vec<_>>(),
                selected_positions
                    .iter()
                    .map(|&idx| initial[idx].clone())
                    .collect::<Vec<_>>()
            );
            if !selected.is_empty() {
                selected.set(0, Arc::new("replacement".into()));
            }
            assert_eq!(before, initial);
        }
    }

    #[derive(Debug, PartialEq, Eq)]
    struct PanicOnClone(usize);
    impl Clone for PanicOnClone {
        fn clone(&self) -> Self {
            if self.0 == 7 {
                panic!("injected clone panic")
            }
            Self(self.0)
        }
    }

    #[test]
    fn failed_selection_cannot_publish_a_partial_root() {
        let source: PersistentVecWithPage<PanicOnClone, 8> = (0..48).map(PanicOnClone).collect();
        let pinned = source.clone();
        let positions = [0, 1, 7, 4, 5, 6, 3, 2, 8, 9, 10, 11];
        assert!(
            catch_unwind(AssertUnwindSafe(|| {
                let _ = source.select_positions_reusing_pages(&positions, 0);
            }))
            .is_err()
        );
        assert_eq!(source[7], PanicOnClone(7));
        assert_eq!(pinned[7], PanicOnClone(7));
        assert!(source.shares_storage_with(&pinned));
    }
}

#[cfg(test)]
mod cont888_shared_subtree_tests {
    use super::PersistentVecWithPage;

    #[test]
    fn aligned_nonprefix_deletes_share_whole_radix_branches_without_mutating_pins() {
        let expected: Vec<String> = (0..8192).map(|i| format!("λ-{i:06}")).collect();
        let source: PersistentVecWithPage<String, 8> = expected.clone().into();
        let pins = source.clone();
        let positions = (0..4096).chain(5120..8192).collect::<Vec<_>>();
        let mut selected = source
            .select_positions_reusing_pages(&positions, 4)
            .unwrap();
        assert_eq!(selected.len(), positions.len());
        assert!(selected.iter().eq(positions.iter().map(|&i| &expected[i])));
        assert_eq!(
            selected.structural_node_count(),
            selected.len().div_ceil(8) + 1 + selected.len().div_ceil(8 * 32)
        );
        assert!(selected.shared_structural_node_count_with(&source) >= selected.len() / 8 + 25);
        selected[37].push('!');
        assert_eq!(pins[37], expected[37]);
        assert_eq!(selected[37], format!("{}!", expected[37]));
        assert_eq!(source[37], expected[37]);
        drop(source);
        assert!(pins.iter().eq(expected.iter()));
        assert_eq!(selected[4096], expected[5120]);
    }

    #[test]
    fn branch_alignment_mismatch_remains_exact_and_pinned() {
        let expected = (0..7000).map(|i| format!("t{i:05}")).collect::<Vec<_>>();
        let source: PersistentVecWithPage<String, 8> = expected.clone().into();
        let pin = source.clone();
        for positions in [
            (1..4001).chain(5000..7000).collect::<Vec<_>>(),
            (0..2000).chain(3001..7000).collect::<Vec<_>>(),
            (0..7000).step_by(3).collect::<Vec<_>>(),
        ] {
            let result = source
                .select_positions_reusing_pages(&positions, 0)
                .unwrap();
            assert!(result.iter().eq(positions.iter().map(|&i| &expected[i])));
            assert!(pin.iter().eq(expected.iter()));
        }
    }
}

#[cfg(test)]
mod cont1058_set_tests {
    use super::*;

    #[test]
    fn set_cow_preserves_pinned_pages_and_contiguous_views() {
        let mut target: PersistentVecWithPage<usize, 8> = (0..8193).collect();
        let source = target.clone();
        assert_eq!(target.as_slice()[8], 8);
        let probe = source.unique_storage_probe_against(&PersistentVecWithPage::default());
        target.set(8, 100);
        assert!(!target.shares_page_with(&source, 8));
        assert!(target.shares_page_with(&source, 16));
        assert_eq!(source.as_slice()[8], 8);
        assert_eq!(target.as_slice()[8], 100);
        let first_private = target.unique_storage_probe_against(&source);
        assert!(first_private.live_nodes() > 0);
        target.set(9, 101);
        assert_eq!(target[9], 101);
        assert_eq!(source[9], 9);
        assert!(target.shares_page_with(&source, 8192));
        assert!(probe.live_nodes() > 0);
        drop(source);
        target.set(8192, 0);
        assert_eq!(target[8192], 0);
    }

    #[test]
    fn private_set_never_clones_payload() {
        struct NoClone(usize);
        impl Clone for NoClone {
            fn clone(&self) -> Self {
                panic!("unexpected clone")
            }
        }
        let mut values: PersistentVecWithPage<NoClone, 8> = (0..100).map(NoClone).collect();
        values.set(9, NoClone(42));
        let weak = values.unique_storage_probe_against(&PersistentVecWithPage::default());
        values.set(9, NoClone(43));
        assert_eq!(values[9].0, 43);
        assert!(weak.live_nodes() < weak.total_nodes());
    }
}

#[test]
fn cont1397_bulk_physical_vector_layout_exact_across_level_cuts() {
    type Vec32 = PersistentVecStorage<u64, 32>;
    for n in [0, 1, 31, 32, 33, 1023, 1024, 1025, 32767, 32768, 32769] {
        let vector: Vec32 = (0..n as u64).collect();
        assert_eq!(
            vector.radix_requested_layout1396(),
            Vec32::owned_bulk_layout1396(n)
        );
        assert_eq!(vector.len(), n);
        if n > 0 {
            assert_eq!(vector.last(), Some(&((n - 1) as u64)));
        }
    }
    assert!(Vec32::owned_bulk_layout1396(usize::MAX).is_none());
    println!(
        "CONT1397_PHYSICAL_RADIX boundaries=11 resident_exact=true overflow_rejected=true PASS"
    );
}
