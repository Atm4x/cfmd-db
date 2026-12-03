use crate::diagnostics;

use std::{
    borrow::Borrow,
    cmp::Ordering,
    collections::BTreeSet,
    sync::{Arc, Weak},
};

#[derive(Debug, Clone)]
pub(super) struct MapNode<K, V> {
    key: K,
    value: Arc<V>,
    pub(super) height: u16,
    subtree_len: usize,
    left: Option<Arc<MapNode<K, V>>>,
    right: Option<Arc<MapNode<K, V>>>,
}

type MapTakeMin<K, V> = (K, Arc<V>, Option<Arc<MapNode<K, V>>>);

#[derive(Debug, Clone)]
pub struct PersistentOrdMap<K, V> {
    pub(super) root: Option<Arc<MapNode<K, V>>>,
    len: usize,
}

/// Weak diagnostic probe for structural nodes that belong exclusively to one
/// persistent-map snapshot relative to another snapshot.
///
/// The probe never keeps storage alive. It exists so kernel-level retention
/// tests can prove that pinned immutable roots retain only path-copied nodes
/// and that those nodes are reclaimed after the last owning root is dropped.
#[derive(Debug)]
pub struct PersistentOrdMapStorageProbe<K, V> {
    nodes: Vec<Weak<MapNode<K, V>>>,
}

impl<K, V> PersistentOrdMapStorageProbe<K, V> {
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

impl<K, V> Default for PersistentOrdMap<K, V> {
    fn default() -> Self {
        Self { root: None, len: 0 }
    }
}

impl<K: Ord + Clone, V: Clone> PersistentOrdMap<K, V> {
    #[must_use]
    pub fn from_sorted_unique(entries: Vec<(K, V)>) -> Option<Self> {
        Self::from_sorted_unique_owned(entries)
    }

    #[must_use]
    pub fn from_sorted_unique_owned(entries: Vec<(K, V)>) -> Option<Self> {
        fn build<K, V>(
            entries: &mut std::vec::IntoIter<(K, V)>,
            len: usize,
        ) -> Option<Arc<MapNode<K, V>>> {
            if len == 0 {
                return None;
            }
            let left_len = len / 2;
            let left = build(entries, left_len);
            let (key, value) = entries.next().expect("validated owned bulk map length");
            let right = build(entries, len - left_len - 1);
            Some(map_node(key, Arc::new(value), left, right))
        }

        if entries.windows(2).any(|pair| pair[0].0 >= pair[1].0) {
            return None;
        }
        let len = entries.len();
        let mut entries = entries.into_iter();
        Some(Self {
            root: build(&mut entries, len),
            len,
        })
    }

    /// Apply a strictly sorted, unique batch of replacements and deletions to one
    /// immutable AVL root. An absent key with `None` is a no-op; `Some` is an
    /// upsert. Unchanged subtrees are Arc-shared, and overlapping search paths
    /// are visited once instead of independently for each updated key.
    ///
    /// Runs in O(k log(n + 1)) worst case for k changes and n live keys, with
    /// only O(k log(n/k + 1)) shared search-frontier visits before balancing.
    /// Returns false without changing the map if keys are not strictly sorted.
    pub fn patch_sorted_unique_owned(&mut self, changes: &[(K, Option<V>)]) -> bool {
        if changes.windows(2).any(|pair| pair[0].0 >= pair[1].0) {
            return false;
        }
        if changes.is_empty() {
            return true;
        }
        let (root, removed, inserted) = map_patch_sorted(self.root.as_ref(), changes);
        self.root = root;
        self.len = self.len - removed + inserted;
        true
    }

    /// Fuse source-value resolution with one sorted persistent edit traversal.
    /// The resolver observes exact immutable source values (never partially
    /// updated values), and any resolver error leaves this map unchanged.
    /// Sorted inputs are checked before visiting any source key.
    pub fn try_patch_sorted_by<D, E>(
        &mut self,
        changes: &[(K, D)],
        mut resolve: impl FnMut(&K, Option<&V>, &D) -> Result<Option<V>, E>,
    ) -> Result<bool, E> {
        if changes.windows(2).any(|pair| pair[0].0 >= pair[1].0) {
            return Ok(false);
        }
        if changes.is_empty() {
            return Ok(true);
        }
        let (new_root, removed, inserted) =
            map_try_patch_sorted(self.root.as_ref(), changes, &mut resolve)?;
        self.root = new_root;
        self.len = self.len - removed + inserted;
        Ok(true)
    }

    /// Append an already ordered, strictly disjoint suffix to one immutable AVL root.
    /// All new keys must be greater than every old key. Validation is performed
    /// before mutating the root; old nodes remain Arc-shared with old snapshots.
    ///
    /// Cost: O(k) balanced suffix freeze + O(log(n+1) + log(k+1)) AVL join,
    /// versus O(k log(n+k)) independent append mutations. A single append
    /// deliberately uses the existing optimized insertion path.
    pub fn append_disjoint_sorted_suffix(&mut self, suffix: Vec<(K, V)>) -> bool {
        if suffix.is_empty() {
            return true;
        }
        if suffix.windows(2).any(|w| w[0].0 >= w[1].0) {
            return false;
        }
        let Some(next_len) = self.len.checked_add(suffix.len()) else {
            return false;
        };
        let mut far_right = self.root.as_deref();
        while let Some(node) = far_right {
            if node.right.is_none() {
                if node.key >= suffix[0].0 {
                    return false;
                }
                break;
            }
            far_right = node.right.as_deref();
        }
        if suffix.len() == 1 {
            let (key, value) = suffix.into_iter().next().expect("one suffix item");
            // Strict right-bound above proves this cannot replace an old key.
            let old = self.insert(key, value);
            debug_assert!(old.is_none());
            return true;
        }
        let suffix_map = Self::from_sorted_unique_owned(suffix)
            .expect("previously certified strictly increasing suffix");
        let next_root = map_join(self.root.clone(), suffix_map.root);
        self.root = next_root;
        self.len = next_len;
        true
    }

    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        diagnostics::map_insert_call();
        let (root, replaced) = map_insert(self.root.as_ref(), key, value);
        self.root = Some(root);
        if replaced.is_none() {
            self.len = self.len.saturating_add(1);
        }
        replaced
    }

    pub fn remove(&mut self, key: &K) -> Option<V> {
        diagnostics::map_remove_call();
        let (root, removed) = map_remove(self.root.as_ref(), key);
        if removed.is_some() {
            self.root = root;
            self.len = self.len.saturating_sub(1);
        }
        removed
    }

    pub fn retain(&mut self, mut keep: impl FnMut(&K, &V) -> bool) {
        diagnostics::map_retain_call();
        let (root, removed) = map_retain(self.root.as_ref(), &mut keep);
        if removed == 0 {
            return;
        }
        self.root = root;
        self.len = self.len.saturating_sub(removed);
    }

    #[must_use]
    pub fn get<Q>(&self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        let mut current = self.root.as_deref();
        while let Some(node) = current {
            match key.cmp(node.key.borrow()) {
                Ordering::Less => current = node.left.as_deref(),
                Ordering::Greater => current = node.right.as_deref(),
                Ordering::Equal => return Some(node.value.as_ref()),
            }
        }
        None
    }

    #[must_use]
    pub fn get_key_value<Q>(&self, key: &Q) -> Option<(&K, &V)>
    where
        K: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        let mut current = self.root.as_deref();
        while let Some(node) = current {
            match key.cmp(node.key.borrow()) {
                Ordering::Less => current = node.left.as_deref(),
                Ordering::Greater => current = node.right.as_deref(),
                Ordering::Equal => return Some((&node.key, node.value.as_ref())),
            }
        }
        None
    }

    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        map_get_mut(&mut self.root, key)
    }

    #[must_use]
    pub fn contains_key<Q>(&self, key: &Q) -> bool
    where
        K: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        self.get(key).is_some()
    }

    /// Zero-based in-order rank of `key` in O(log N).
    ///
    /// The rank is structural metadata maintained by the persistent AVL nodes;
    /// callers can therefore translate a stable ordered key into a logical
    /// position without scanning the immutable map.
    #[must_use]
    pub fn rank_of(&self, key: &K) -> Option<usize> {
        let mut current = self.root.as_deref();
        let mut rank = 0usize;
        while let Some(node) = current {
            match key.cmp(&node.key) {
                Ordering::Less => current = node.left.as_deref(),
                Ordering::Greater => {
                    rank = rank
                        .saturating_add(map_len(node.left.as_ref()))
                        .saturating_add(1);
                    current = node.right.as_deref();
                }
                Ordering::Equal => {
                    return Some(rank.saturating_add(map_len(node.left.as_ref())));
                }
            }
        }
        None
    }

    /// Number of keys strictly smaller than `key` in O(log N), regardless of
    /// whether `key` itself exists in the map.
    #[must_use]
    pub fn rank_before(&self, key: &K) -> usize {
        let mut current = self.root.as_deref();
        let mut rank = 0usize;
        while let Some(node) = current {
            match key.cmp(&node.key) {
                Ordering::Less | Ordering::Equal => current = node.left.as_deref(),
                Ordering::Greater => {
                    rank = rank
                        .saturating_add(map_len(node.left.as_ref()))
                        .saturating_add(1);
                    current = node.right.as_deref();
                }
            }
        }
        rank
    }

    /// In-order key at zero-based `rank` in O(log N).
    #[must_use]
    pub fn key_at_rank(&self, mut rank: usize) -> Option<&K> {
        let mut current = self.root.as_deref();
        while let Some(node) = current {
            let left_len = map_len(node.left.as_ref());
            match rank.cmp(&left_len) {
                Ordering::Less => current = node.left.as_deref(),
                Ordering::Equal => return Some(&node.key),
                Ordering::Greater => {
                    rank = rank.saturating_sub(left_len.saturating_add(1));
                    current = node.right.as_deref();
                }
            }
        }
        None
    }

    #[must_use]
    pub fn predecessor(&self, key: &K) -> Option<(&K, &V)> {
        let mut current = self.root.as_deref();
        let mut candidate = None;
        while let Some(node) = current {
            match key.cmp(&node.key) {
                Ordering::Less | Ordering::Equal => current = node.left.as_deref(),
                Ordering::Greater => {
                    candidate = Some((&node.key, node.value.as_ref()));
                    current = node.right.as_deref();
                }
            }
        }
        candidate
    }

    #[must_use]
    pub fn successor(&self, key: &K) -> Option<(&K, &V)> {
        let mut current = self.root.as_deref();
        let mut candidate = None;
        while let Some(node) = current {
            match key.cmp(&node.key) {
                Ordering::Less => {
                    candidate = Some((&node.key, node.value.as_ref()));
                    current = node.left.as_deref();
                }
                Ordering::Equal | Ordering::Greater => current = node.right.as_deref(),
            }
        }
        candidate
    }

    #[must_use]
    pub const fn len(&self) -> usize {
        self.len
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    #[must_use]
    pub fn estimated_heap_bytes(&self) -> usize {
        self.len
            .saturating_mul(std::mem::size_of::<MapNode<K, V>>())
    }

    #[must_use]
    pub fn iter(&self) -> PersistentOrdMapIter<'_, K, V> {
        PersistentOrdMapIter::new(self.root.as_deref(), self.len)
    }

    #[must_use]
    pub fn keys(&self) -> impl DoubleEndedIterator<Item = &K> {
        self.iter().map(|(key, _)| key)
    }

    #[must_use]
    pub fn values(&self) -> impl DoubleEndedIterator<Item = &V> {
        self.iter().map(|(_, value)| value)
    }

    #[must_use]
    pub fn shares_root_with(&self, other: &Self) -> bool {
        match (&self.root, &other.root) {
            (None, None) => true,
            (Some(left), Some(right)) => Arc::ptr_eq(left, right),
            _ => false,
        }
    }

    /// Number of structural AVL nodes reachable from this immutable root.
    /// This intentionally excludes heap owned by `K`/`V`; it is a path-copy
    /// retention metric rather than a general allocator estimate.
    #[must_use]
    pub fn structural_node_count(&self) -> usize {
        fn count<K, V>(node: Option<&Arc<MapNode<K, V>>>) -> usize {
            let Some(node) = node else { return 0 };
            1 + count(node.left.as_ref()) + count(node.right.as_ref())
        }
        count(self.root.as_ref())
    }

    /// Exact count of structural nodes shared by pointer identity with
    /// `other`. The traversal is diagnostic-only and therefore deliberately
    /// O(N); hot-path code must use ordinary persistent operations instead.
    #[must_use]
    pub fn shared_structural_node_count_with(&self, other: &Self) -> usize {
        fn collect<K, V>(node: Option<&Arc<MapNode<K, V>>>, ids: &mut BTreeSet<usize>) {
            let Some(node) = node else { return };
            ids.insert(Arc::as_ptr(node) as usize);
            collect(node.left.as_ref(), ids);
            collect(node.right.as_ref(), ids);
        }
        fn count_shared<K, V>(node: Option<&Arc<MapNode<K, V>>>, ids: &BTreeSet<usize>) -> usize {
            let Some(node) = node else { return 0 };
            usize::from(ids.contains(&(Arc::as_ptr(node) as usize)))
                + count_shared(node.left.as_ref(), ids)
                + count_shared(node.right.as_ref(), ids)
        }

        let mut ids = BTreeSet::new();
        collect(self.root.as_ref(), &mut ids);
        count_shared(other.root.as_ref(), &ids)
    }

    /// Weakly probes nodes reachable from this map but not shared with
    /// `other`. Dropping this snapshot must reclaim every probed node unless a
    /// third immutable root also owns it.
    #[must_use]
    pub fn unique_storage_probe_against(&self, other: &Self) -> PersistentOrdMapStorageProbe<K, V> {
        fn collect_ids<K, V>(node: Option<&Arc<MapNode<K, V>>>, ids: &mut BTreeSet<usize>) {
            let Some(node) = node else { return };
            ids.insert(Arc::as_ptr(node) as usize);
            collect_ids(node.left.as_ref(), ids);
            collect_ids(node.right.as_ref(), ids);
        }
        fn collect_unique<K, V>(
            node: Option<&Arc<MapNode<K, V>>>,
            shared: &BTreeSet<usize>,
            into: &mut Vec<Weak<MapNode<K, V>>>,
        ) {
            let Some(node) = node else { return };
            if !shared.contains(&(Arc::as_ptr(node) as usize)) {
                into.push(Arc::downgrade(node));
            }
            collect_unique(node.left.as_ref(), shared, into);
            collect_unique(node.right.as_ref(), shared, into);
        }

        let mut shared = BTreeSet::new();
        collect_ids(other.root.as_ref(), &mut shared);
        let mut nodes = Vec::new();
        collect_unique(self.root.as_ref(), &shared, &mut nodes);
        PersistentOrdMapStorageProbe { nodes }
    }
}

impl<K: Ord + Clone, V: Clone + PartialEq> PersistentOrdMap<K, V> {
    /// Visits exactly the coordinates whose extensional value differs between
    /// two immutable map roots. Pointer-identical persistent subtrees are
    /// certified unchanged and skipped without visiting their entries.
    ///
    /// Successor roots created by ordinary path-copy insert/remove therefore
    /// cost O(changed search paths + changed coordinates). If an AVL rotation
    /// changes the local pivot, only that structurally divergent subtree falls
    /// back to an ordered extensional merge; shared ancestors/subtrees remain
    /// skippable by identity.
    pub fn visit_exact_changes(
        &self,
        other: &Self,
        mut visit: impl FnMut(&K, Option<&V>, Option<&V>),
    ) {
        fn emit_all<'a, K: Ord + Clone, V: Clone + PartialEq>(
            node: Option<&'a Arc<MapNode<K, V>>>,
            source: bool,
            visit: &mut impl FnMut(&'a K, Option<&'a V>, Option<&'a V>),
        ) {
            let Some(node) = node else { return };
            emit_all(node.left.as_ref(), source, visit);
            if source {
                visit(&node.key, Some(node.value.as_ref()), None);
            } else {
                visit(&node.key, None, Some(node.value.as_ref()));
            }
            emit_all(node.right.as_ref(), source, visit);
        }

        fn merge_subtrees<'a, K: Ord + Clone, V: Clone + PartialEq>(
            source: &'a Arc<MapNode<K, V>>,
            target: &'a Arc<MapNode<K, V>>,
            visit: &mut impl FnMut(&'a K, Option<&'a V>, Option<&'a V>),
        ) {
            let mut source_iter =
                PersistentOrdMapIter::new(Some(source.as_ref()), source.subtree_len).peekable();
            let mut target_iter =
                PersistentOrdMapIter::new(Some(target.as_ref()), target.subtree_len).peekable();
            loop {
                match (source_iter.peek(), target_iter.peek()) {
                    (Some((source_key, _)), Some((target_key, _))) => match source_key
                        .cmp(target_key)
                    {
                        Ordering::Less => {
                            let (key, value) = source_iter.next().expect("peeked source subtree");
                            visit(key, Some(value), None);
                        }
                        Ordering::Greater => {
                            let (key, value) = target_iter.next().expect("peeked target subtree");
                            visit(key, None, Some(value));
                        }
                        Ordering::Equal => {
                            let (key, old) = source_iter.next().expect("peeked source subtree");
                            let (_, new) = target_iter.next().expect("peeked target subtree");
                            if old != new {
                                visit(key, Some(old), Some(new));
                            }
                        }
                    },
                    (Some(_), None) => {
                        let (key, value) = source_iter.next().expect("peeked source subtree");
                        visit(key, Some(value), None);
                    }
                    (None, Some(_)) => {
                        let (key, value) = target_iter.next().expect("peeked target subtree");
                        visit(key, None, Some(value));
                    }
                    (None, None) => break,
                }
            }
        }

        fn visit_nodes<'a, K: Ord + Clone, V: Clone + PartialEq>(
            source: Option<&'a Arc<MapNode<K, V>>>,
            target: Option<&'a Arc<MapNode<K, V>>>,
            visit: &mut impl FnMut(&'a K, Option<&'a V>, Option<&'a V>),
        ) {
            match (source, target) {
                (None, None) => {}
                (Some(source), Some(target)) if Arc::ptr_eq(source, target) => {}
                (Some(source), Some(target)) if source.key == target.key => {
                    visit_nodes(source.left.as_ref(), target.left.as_ref(), visit);
                    if source.value != target.value {
                        visit(
                            &source.key,
                            Some(source.value.as_ref()),
                            Some(target.value.as_ref()),
                        );
                    }
                    visit_nodes(source.right.as_ref(), target.right.as_ref(), visit);
                }
                (Some(source), Some(target)) => merge_subtrees(source, target, visit),
                (Some(source), None) => emit_all(Some(source), true, visit),
                (None, Some(target)) => emit_all(Some(target), false, visit),
            }
        }

        visit_nodes(self.root.as_ref(), other.root.as_ref(), &mut visit);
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
        let mut differs = false;
        self.visit_exact_changes(other, |_, _, _| differs = true);
        !differs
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

impl<T: Ord + Clone> PersistentOrdSet<T> {
    #[must_use]
    pub fn from_sorted_unique(values: Vec<T>) -> Option<Self> {
        let entries = values.into_iter().map(|value| (value, ())).collect();
        PersistentOrdMap::from_sorted_unique_owned(entries).map(|entries| Self { entries })
    }

    pub fn append_disjoint_sorted_suffix(&mut self, values: Vec<T>) -> bool {
        self.entries
            .append_disjoint_sorted_suffix(values.into_iter().map(|value| (value, ())).collect())
    }

    pub fn insert(&mut self, value: T) -> bool {
        self.entries.insert(value, ()).is_none()
    }

    pub fn remove(&mut self, value: &T) -> bool {
        self.entries.remove(value).is_some()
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
    front: Vec<&'a MapNode<K, V>>,
    back: Vec<&'a MapNode<K, V>>,
    remaining: usize,
}

impl<'a, K, V> PersistentOrdMapIter<'a, K, V> {
    fn new(root: Option<&'a MapNode<K, V>>, remaining: usize) -> Self {
        let mut out = Self {
            front: Vec::new(),
            back: Vec::new(),
            remaining,
        };
        out.push_left(root);
        out.push_right(root);
        out
    }

    fn push_left(&mut self, mut node: Option<&'a MapNode<K, V>>) {
        while let Some(current) = node {
            self.front.push(current);
            node = current.left.as_deref();
        }
    }

    fn push_right(&mut self, mut node: Option<&'a MapNode<K, V>>) {
        while let Some(current) = node {
            self.back.push(current);
            node = current.right.as_deref();
        }
    }
}

impl<'a, K, V> Iterator for PersistentOrdMapIter<'a, K, V> {
    type Item = (&'a K, &'a V);

    fn next(&mut self) -> Option<Self::Item> {
        if self.remaining == 0 {
            return None;
        }
        let node = self.front.pop()?;
        self.push_left(node.right.as_deref());
        self.remaining -= 1;
        Some((&node.key, node.value.as_ref()))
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
        let node = self.back.pop()?;
        self.push_right(node.left.as_deref());
        self.remaining -= 1;
        Some((&node.key, node.value.as_ref()))
    }
}

impl<K, V> ExactSizeIterator for PersistentOrdMapIter<'_, K, V> {}

fn map_height<K, V>(node: Option<&Arc<MapNode<K, V>>>) -> u16 {
    node.map_or(0, |node| node.height)
}

fn map_len<K, V>(node: Option<&Arc<MapNode<K, V>>>) -> usize {
    node.map_or(0, |node| node.subtree_len)
}

fn map_node<K, V>(
    key: K,
    value: Arc<V>,
    left: Option<Arc<MapNode<K, V>>>,
    right: Option<Arc<MapNode<K, V>>>,
) -> Arc<MapNode<K, V>> {
    diagnostics::map_node_allocated();
    Arc::new(MapNode {
        key,
        value,
        height: 1 + map_height(left.as_ref()).max(map_height(right.as_ref())),
        subtree_len: 1 + map_len(left.as_ref()) + map_len(right.as_ref()),
        left,
        right,
    })
}

// Height-aware AVL glue. Batch edits may remove an entire child; unlike a
// single-key AVL mutation, a parent may see arbitrarily different heights.
// Descend the heavier spine before balancing, maintaining rank metadata.
fn map_link<K: Clone, V: Clone>(
    key: K,
    value: Arc<V>,
    left: Option<Arc<MapNode<K, V>>>,
    right: Option<Arc<MapNode<K, V>>>,
) -> Arc<MapNode<K, V>> {
    let lh = map_height(left.as_ref());
    let rh = map_height(right.as_ref());
    if lh > rh.saturating_add(1) {
        let left = left.expect("height implies left child");
        let right_spine = map_link(key, value, left.right.clone(), right);
        return map_balance(map_node(
            left.key.clone(),
            left.value.clone(),
            left.left.clone(),
            Some(right_spine),
        ));
    }
    if rh > lh.saturating_add(1) {
        let right = right.expect("height implies right child");
        let left_spine = map_link(key, value, left, right.left.clone());
        return map_balance(map_node(
            right.key.clone(),
            right.value.clone(),
            Some(left_spine),
            right.right.clone(),
        ));
    }
    map_node(key, value, left, right)
}

// The edits are strictly sorted. Binary partition around each persistent pivot
// ensures a shared ancestor is reconstructed at most once, and untouched
// subtrees are shared by Arc (not traversed). No whole-root materialization.
fn map_patch_sorted<K: Ord + Clone, V: Clone>(
    source: Option<&Arc<MapNode<K, V>>>,
    changes: &[(K, Option<V>)],
) -> (Option<Arc<MapNode<K, V>>>, usize, usize) {
    fn build<K, V>(items: &mut std::vec::IntoIter<(K, V)>, n: usize) -> Option<Arc<MapNode<K, V>>> {
        if n == 0 {
            return None;
        }
        let left = build(items, n / 2);
        let (key, value) = items.next().expect("exact sorted batch cardinality");
        let right = build(items, n - n / 2 - 1);
        Some(map_node(key, Arc::new(value), left, right))
    }
    if changes.is_empty() {
        return (source.cloned(), 0, 0);
    }
    let Some(node) = source else {
        // All non-deletions here are strictly sorted and can be frozen as a
        // balanced subtree in a single linear pass.
        let items = changes
            .iter()
            .filter_map(|(key, value)| value.as_ref().map(|value| (key.clone(), value.clone())))
            .collect::<Vec<_>>();
        let inserted = items.len();
        let mut items = items.into_iter();

        return (build(&mut items, inserted), 0, inserted);
    };
    let pivot = changes.partition_point(|(key, _)| key < &node.key);
    let equal = changes.get(pivot).is_some_and(|(key, _)| key == &node.key);
    let right_offset = pivot + usize::from(equal);
    let (left, removed_left, inserted_left) =
        map_patch_sorted(node.left.as_ref(), &changes[..pivot]);
    let (right, removed_right, inserted_right) =
        map_patch_sorted(node.right.as_ref(), &changes[right_offset..]);
    let removed = removed_left + removed_right;
    let inserted = inserted_left + inserted_right;
    if equal {
        if let Some(value) = changes[pivot].1.as_ref() {
            return (
                Some(map_link(
                    node.key.clone(),
                    Arc::new(value.clone()),
                    left,
                    right,
                )),
                removed,
                inserted,
            );
        }
        return (map_join(left, right), removed + 1, inserted);
    }
    (
        Some(map_link(node.key.clone(), node.value.clone(), left, right)),
        removed,
        inserted,
    )
}

// A fused transaction over one immutable map root. The resolution callback
// observes the exact original source value at each touched coordinate.
// A failing resolution cannot mutate the source or publish a partial successor.
type MapPatchResult<K, V> = (Option<Arc<MapNode<K, V>>>, usize, usize);

fn map_try_patch_sorted<K: Ord + Clone, V: Clone, D, E>(
    source: Option<&Arc<MapNode<K, V>>>,
    changes: &[(K, D)],
    resolve: &mut impl FnMut(&K, Option<&V>, &D) -> Result<Option<V>, E>,
) -> Result<MapPatchResult<K, V>, E> {
    fn freeze<K, V>(
        items: &mut std::vec::IntoIter<(K, V)>,
        len: usize,
    ) -> Option<Arc<MapNode<K, V>>> {
        if len == 0 {
            return None;
        }
        let left = freeze(items, len / 2);
        let (key, value) = items.next().expect("fixed sorted count");
        let right = freeze(items, len - len / 2 - 1);
        Some(map_node(key, Arc::new(value), left, right))
    }
    if changes.is_empty() {
        return Ok((source.cloned(), 0, 0));
    }
    let Some(node) = source else {
        let mut items = Vec::new();
        for (key, edit) in changes {
            if let Some(value) = resolve(key, None, edit)? {
                items.push((key.clone(), value));
            }
        }
        let inserted = items.len();
        let mut iter = items.into_iter();

        return Ok((freeze(&mut iter, inserted), 0, inserted));
    };
    let middle = changes.partition_point(|(key, _)| key < &node.key);
    let equal = changes.get(middle).is_some_and(|(key, _)| key == &node.key);
    let right_start = middle + usize::from(equal);
    let (left, l_removed, l_inserted) =
        map_try_patch_sorted(node.left.as_ref(), &changes[..middle], resolve)?;
    let (right, r_removed, r_inserted) =
        map_try_patch_sorted(node.right.as_ref(), &changes[right_start..], resolve)?;
    let removed = l_removed + r_removed;
    let inserted = l_inserted + r_inserted;
    if equal {
        let (key, edit) = &changes[middle];
        match resolve(key, Some(node.value.as_ref()), edit)? {
            Some(value) => Ok((
                Some(map_link(node.key.clone(), Arc::new(value), left, right)),
                removed,
                inserted,
            )),
            None => Ok((map_join(left, right), removed + 1, inserted)),
        }
    } else {
        Ok((
            Some(map_link(node.key.clone(), node.value.clone(), left, right)),
            removed,
            inserted,
        ))
    }
}

fn map_balance<K: Clone, V: Clone>(node: Arc<MapNode<K, V>>) -> Arc<MapNode<K, V>> {
    let balance =
        i32::from(map_height(node.left.as_ref())) - i32::from(map_height(node.right.as_ref()));
    if balance > 1 {
        let left = node.left.as_ref().expect("left-heavy map node");
        if map_height(left.right.as_ref()) > map_height(left.left.as_ref()) {
            let rotated = map_rotate_left(left);
            let rebuilt = map_node(
                node.key.clone(),
                node.value.clone(),
                Some(rotated),
                node.right.clone(),
            );
            return map_rotate_right(&rebuilt);
        }
        return map_rotate_right(&node);
    }
    if balance < -1 {
        let right = node.right.as_ref().expect("right-heavy map node");
        if map_height(right.left.as_ref()) > map_height(right.right.as_ref()) {
            let rotated = map_rotate_right(right);
            let rebuilt = map_node(
                node.key.clone(),
                node.value.clone(),
                node.left.clone(),
                Some(rotated),
            );
            return map_rotate_left(&rebuilt);
        }
        return map_rotate_left(&node);
    }
    node
}

fn map_rotate_left<K: Clone, V: Clone>(node: &Arc<MapNode<K, V>>) -> Arc<MapNode<K, V>> {
    let pivot = node
        .right
        .as_ref()
        .expect("left rotation requires right child");
    let new_left = map_node(
        node.key.clone(),
        node.value.clone(),
        node.left.clone(),
        pivot.left.clone(),
    );
    map_node(
        pivot.key.clone(),
        pivot.value.clone(),
        Some(new_left),
        pivot.right.clone(),
    )
}

fn map_rotate_right<K: Clone, V: Clone>(node: &Arc<MapNode<K, V>>) -> Arc<MapNode<K, V>> {
    let pivot = node
        .left
        .as_ref()
        .expect("right rotation requires left child");
    let new_right = map_node(
        node.key.clone(),
        node.value.clone(),
        pivot.right.clone(),
        node.right.clone(),
    );
    map_node(
        pivot.key.clone(),
        pivot.value.clone(),
        pivot.left.clone(),
        Some(new_right),
    )
}

fn map_get_mut<'a, K: Ord + Clone, V: Clone>(
    node: &'a mut Option<Arc<MapNode<K, V>>>,
    key: &K,
) -> Option<&'a mut V> {
    let node_arc = node.as_mut()?;
    if Arc::strong_count(node_arc) > 1 {
        diagnostics::map_get_mut_node_cow();
    }
    let node = Arc::make_mut(node_arc);
    match key.cmp(&node.key) {
        Ordering::Less => map_get_mut(&mut node.left, key),
        Ordering::Greater => map_get_mut(&mut node.right, key),
        Ordering::Equal => {
            if Arc::strong_count(&node.value) > 1 {
                diagnostics::map_value_cow();
            }
            Some(Arc::make_mut(&mut node.value))
        }
    }
}

fn map_retain<K: Clone, V: Clone>(
    node: Option<&Arc<MapNode<K, V>>>,
    keep: &mut impl FnMut(&K, &V) -> bool,
) -> (Option<Arc<MapNode<K, V>>>, usize) {
    let Some(node) = node else {
        return (None, 0);
    };

    let (left, removed_left) = map_retain(node.left.as_ref(), keep);
    let keep_node = keep(&node.key, node.value.as_ref());
    let (right, removed_right) = map_retain(node.right.as_ref(), keep);
    let removed_children = removed_left.saturating_add(removed_right);

    if keep_node {
        if removed_children == 0 {
            return (Some(Arc::clone(node)), 0);
        }
        return (
            Some(map_balance(map_node(
                node.key.clone(),
                node.value.clone(),
                left,
                right,
            ))),
            removed_children,
        );
    }

    (map_join(left, right), removed_children.saturating_add(1))
}

fn map_join<K: Clone, V: Clone>(
    left: Option<Arc<MapNode<K, V>>>,
    right: Option<Arc<MapNode<K, V>>>,
) -> Option<Arc<MapNode<K, V>>> {
    let (left, right) = match (left, right) {
        (None, right) => return right,
        (left, None) => return left,
        (Some(left), Some(right)) => (left, right),
    };

    let left_height = left.height;
    let right_height = right.height;
    if left_height > right_height.saturating_add(1) {
        let joined = map_join(left.right.clone(), Some(right));
        return Some(map_balance(map_node(
            left.key.clone(),
            left.value.clone(),
            left.left.clone(),
            joined,
        )));
    }
    if right_height > left_height.saturating_add(1) {
        let joined = map_join(Some(left), right.left.clone());
        return Some(map_balance(map_node(
            right.key.clone(),
            right.value.clone(),
            joined,
            right.right.clone(),
        )));
    }

    let (key, value, next_right) = map_take_min(&right);
    Some(map_balance(map_node(key, value, Some(left), next_right)))
}

fn map_remove<K: Ord + Clone, V: Clone>(
    node: Option<&Arc<MapNode<K, V>>>,
    key: &K,
) -> (Option<Arc<MapNode<K, V>>>, Option<V>) {
    let Some(node) = node else {
        return (None, None);
    };
    match key.cmp(&node.key) {
        Ordering::Less => {
            let (left, removed) = map_remove(node.left.as_ref(), key);
            if removed.is_none() {
                return (Some(Arc::clone(node)), None);
            }
            (
                Some(map_balance(map_node(
                    node.key.clone(),
                    node.value.clone(),
                    left,
                    node.right.clone(),
                ))),
                removed,
            )
        }
        Ordering::Greater => {
            let (right, removed) = map_remove(node.right.as_ref(), key);
            if removed.is_none() {
                return (Some(Arc::clone(node)), None);
            }
            (
                Some(map_balance(map_node(
                    node.key.clone(),
                    node.value.clone(),
                    node.left.clone(),
                    right,
                ))),
                removed,
            )
        }
        Ordering::Equal => {
            let removed = node.value.as_ref().clone();
            match (&node.left, &node.right) {
                (None, None) => (None, Some(removed)),
                (Some(left), None) => (Some(Arc::clone(left)), Some(removed)),
                (None, Some(right)) => (Some(Arc::clone(right)), Some(removed)),
                (Some(left), Some(right)) => {
                    let (successor_key, successor_value, next_right) = map_take_min(right);
                    (
                        Some(map_balance(map_node(
                            successor_key,
                            successor_value,
                            Some(Arc::clone(left)),
                            next_right,
                        ))),
                        Some(removed),
                    )
                }
            }
        }
    }
}

fn map_take_min<K: Clone, V: Clone>(node: &Arc<MapNode<K, V>>) -> MapTakeMin<K, V> {
    let Some(left) = node.left.as_ref() else {
        return (node.key.clone(), node.value.clone(), node.right.clone());
    };
    let (key, value, next_left) = map_take_min(left);
    (
        key,
        value,
        Some(map_balance(map_node(
            node.key.clone(),
            node.value.clone(),
            next_left,
            node.right.clone(),
        ))),
    )
}

fn map_insert<K: Ord + Clone, V: Clone>(
    node: Option<&Arc<MapNode<K, V>>>,
    key: K,
    value: V,
) -> (Arc<MapNode<K, V>>, Option<V>) {
    let Some(node) = node else {
        return (map_node(key, Arc::new(value), None, None), None);
    };
    match key.cmp(&node.key) {
        Ordering::Less => {
            let (left, replaced) = map_insert(node.left.as_ref(), key, value);
            (
                map_balance(map_node(
                    node.key.clone(),
                    node.value.clone(),
                    Some(left),
                    node.right.clone(),
                )),
                replaced,
            )
        }
        Ordering::Greater => {
            let (right, replaced) = map_insert(node.right.as_ref(), key, value);
            (
                map_balance(map_node(
                    node.key.clone(),
                    node.value.clone(),
                    node.left.clone(),
                    Some(right),
                )),
                replaced,
            )
        }
        Ordering::Equal => (
            map_node(key, Arc::new(value), node.left.clone(), node.right.clone()),
            Some(node.value.as_ref().clone()),
        ),
    }
}

#[cfg(test)]
mod sparse_batch_proofs {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn cont50_monotone_suffix_join_preserves_rank_avl_and_snapshots() {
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
                assert_avl(actual.root.as_ref());
                if n + k > 0 {
                    assert!(!actual.append_disjoint_sorted_suffix(vec![((n + k - 1) as i32, 1)]));
                }
                assert!(!actual.append_disjoint_sorted_suffix(vec![
                    ((n + k + 1) as i32, 1),
                    ((n + k) as i32, 1)
                ]));
                assert_avl(actual.root.as_ref());
            }
        }
    }

    fn assert_avl(node: Option<&Arc<MapNode<i32, i32>>>) -> (usize, u16) {
        let Some(node) = node else {
            return (0, 0);
        };
        let (l_len, l_height) = assert_avl(node.left.as_ref());
        let (r_len, r_height) = assert_avl(node.right.as_ref());
        assert!(
            (i32::from(l_height) - i32::from(r_height)).abs() <= 1,
            "AVL height invariant at {} left {} right {}",
            node.key,
            l_height,
            r_height
        );
        assert_eq!(node.subtree_len, l_len + 1 + r_len);
        assert_eq!(node.height, l_height.max(r_height) + 1);
        if let Some(left) = &node.left {
            assert!(left.key < node.key);
        }
        if let Some(right) = &node.right {
            assert!(right.key > node.key);
        }
        (l_len + 1 + r_len, node.height)
    }

    #[test]
    fn sorted_sparse_patch_differential_order_rank_snapshots_and_avl() {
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
            assert_eq!(assert_avl(actual.root.as_ref()).0, truth.len());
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
        assert_avl(candidate.root.as_ref());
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
        assert!(source.structural_node_count() == source.len());
        assert_eq!(snapshot.len(), 20000);
        assert_eq!(snapshot.get(&10), Some(&10));
        assert_eq!(source.get(&10), None);
        assert_eq!(source.get(&11), Some(&-11));
        assert_eq!(source.get(&20000), Some(&20000));
        assert_avl(source.root.as_ref());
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
