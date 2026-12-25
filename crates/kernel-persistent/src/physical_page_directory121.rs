use cfmd_allocator::PhysicalAllocation;
use sha2::{Digest, Sha256};
use std::sync::Arc;

type Hash121 = [u8; 32];
type DirectoryChildren121 = Vec<Arc<DirectoryNode121>, PhysicalAllocation>;

fn tags1082(mut mask: u16) -> impl Iterator<Item = u8> {
    std::iter::from_fn(move || {
        if mask == 0 {
            return None;
        }
        let tag = mask.trailing_zeros() as u8;
        mask &= mask - 1;
        Some(tag)
    })
}
const DOMAIN: &[u8] = b"CFMD/physical-page-directory/121";
const DEPTH: usize = 18;

#[derive(Clone, Debug)]
enum DirectoryContents1082 {
    Empty,
    Leaf(Hash121),
    Branch {
        children: DirectoryChildren121,
        mask: u16,
    },
    Spine {
        tags: [u8; DEPTH],
        len: u8,
        terminal: Arc<DirectoryNode121>,
    },
}

#[derive(Debug)]
struct DirectoryNode121 {
    contents: DirectoryContents1082,
    digest: Hash121,
    leaves: usize,
}

fn digest_node121(
    depth: usize,
    value: Option<Hash121>,
    children: impl IntoIterator<Item = (u8, Hash121)>,
) -> Hash121 {
    const HEADER: usize = DOMAIN.len() + 2;
    let mut bytes = [0u8; HEADER + 32 + 16 * 33];
    bytes[..DOMAIN.len()].copy_from_slice(DOMAIN);
    bytes[DOMAIN.len()] = depth as u8;
    bytes[DOMAIN.len() + 1] = u8::from(value.is_some());
    let mut length = HEADER;
    if let Some(value) = value {
        bytes[length..length + 32].copy_from_slice(&value);
        length += 32;
    }
    for (tag, child) in children {
        bytes[length] = tag;
        bytes[length + 1..length + 33].copy_from_slice(&child);
        length += 33;
    }
    Sha256::digest(&bytes[..length]).into()
}

fn fold_spine1082(depth: usize, tags: &[u8], mut digest: Hash121) -> Hash121 {
    for (i, &tag) in tags.iter().enumerate().rev() {
        digest = digest_node121(depth + i, None, [(tag, digest)]);
    }
    digest
}

impl DirectoryNode121 {
    fn empty() -> Arc<Self> {
        Arc::new(Self {
            contents: DirectoryContents1082::Empty,
            digest: digest_node121(0, None, []),
            leaves: 0,
        })
    }
    fn leaf(value: Hash121) -> Arc<Self> {
        Arc::new(Self {
            contents: DirectoryContents1082::Leaf(value),
            digest: digest_node121(DEPTH, Some(value), []),
            leaves: 1,
        })
    }
    fn branch(depth: usize, mask: u16, children: DirectoryChildren121) -> Arc<Self> {
        debug_assert!(children.len() >= 2 && children.len() == mask.count_ones() as usize);
        let digest = digest_node121(
            depth,
            None,
            tags1082(mask).zip(children.iter().map(|child| child.digest)),
        );
        let leaves = children.iter().map(|child| child.leaves).sum();
        Arc::new(Self {
            contents: DirectoryContents1082::Branch { children, mask },
            digest,
            leaves,
        })
    }
    fn spine(depth: usize, prefix: &[u8], child: Arc<Self>) -> Arc<Self> {
        if prefix.is_empty() {
            return child;
        }
        let digest = fold_spine1082(depth, prefix, child.digest);
        let mut tags = [0; DEPTH];
        tags[..prefix.len()].copy_from_slice(prefix);
        let (len, terminal) = match &child.contents {
            DirectoryContents1082::Spine {
                tags: tail,
                len,
                terminal,
            } => {
                let n = prefix.len() + usize::from(*len);
                tags[prefix.len()..n].copy_from_slice(&tail[..usize::from(*len)]);
                (n, Arc::clone(terminal))
            }
            _ => (prefix.len(), child),
        };
        debug_assert!(depth + len <= DEPTH);
        let leaves = terminal.leaves;
        Arc::new(Self {
            contents: DirectoryContents1082::Spine {
                tags,
                len: len as u8,
                terminal,
            },
            digest,
            leaves,
        })
    }
}

/// A virtual node of the original 18-level commitment, even when a unary
/// chain is represented by one immutable spine. No second in-memory tree.
#[derive(Clone, Copy)]
struct DirectoryView1082<'a> {
    node: &'a Arc<DirectoryNode121>,
    skip: usize,
}

impl<'a> DirectoryView1082<'a> {
    fn root(node: &'a Arc<DirectoryNode121>) -> Self {
        Self { node, skip: 0 }
    }
    fn prefix(self) -> &'a [u8] {
        match &self.node.contents {
            DirectoryContents1082::Spine { tags, len, .. } => &tags[self.skip..usize::from(*len)],
            _ => &[],
        }
    }
    fn advance(self, n: usize) -> Self {
        if n == 0 {
            return self;
        }
        let DirectoryContents1082::Spine { len, terminal, .. } = &self.node.contents else {
            unreachable!()
        };
        let skip = self.skip + n;
        if skip == usize::from(*len) {
            Self::root(terminal)
        } else {
            debug_assert!(skip < usize::from(*len));
            Self {
                node: self.node,
                skip,
            }
        }
    }
    fn value(self) -> Option<Hash121> {
        match &self.node.contents {
            DirectoryContents1082::Leaf(v) => Some(*v),
            _ => None,
        }
    }
    fn mask(self) -> u16 {
        match &self.node.contents {
            DirectoryContents1082::Spine { tags, .. } => 1 << tags[self.skip],
            DirectoryContents1082::Branch { mask, .. } => *mask,
            _ => 0,
        }
    }
    fn child(self, tag: u8) -> Option<Self> {
        match &self.node.contents {
            DirectoryContents1082::Spine { tags, .. } if tags[self.skip] == tag => {
                Some(self.advance(1))
            }
            DirectoryContents1082::Branch { children, mask } => {
                let bit = 1u16 << tag;
                if mask & bit == 0 {
                    return None;
                }
                let index = (mask & (bit - 1)).count_ones() as usize;
                Some(Self::root(&children[index]))
            }
            _ => None,
        }
    }
    fn children(self) -> impl Iterator<Item = (u8, Self)> + 'a {
        tags1082(self.mask()).map(move |tag| (tag, self.child(tag).expect("mask tag")))
    }
    fn digest(self, depth: usize) -> Hash121 {
        if self.skip == 0 {
            return self.node.digest;
        }
        let DirectoryContents1082::Spine { terminal, .. } = &self.node.contents else {
            unreachable!()
        };
        fold_spine1082(depth, self.prefix(), terminal.digest)
    }
    fn materialize(self, depth: usize) -> Arc<DirectoryNode121> {
        if self.skip == 0 {
            return Arc::clone(self.node);
        }
        let DirectoryContents1082::Spine { terminal, .. } = &self.node.contents else {
            unreachable!()
        };
        DirectoryNode121::spine(depth, self.prefix(), Arc::clone(terminal))
    }
    fn prepend(self, depth: usize, prefix: &[u8]) -> Arc<DirectoryNode121> {
        if self.skip == 0 {
            return DirectoryNode121::spine(depth, prefix, Arc::clone(self.node));
        }
        let DirectoryContents1082::Spine { terminal, .. } = &self.node.contents else {
            unreachable!()
        };
        let tail = self.prefix();
        let mut tags = [0; DEPTH];
        tags[..prefix.len()].copy_from_slice(prefix);
        tags[prefix.len()..prefix.len() + tail.len()].copy_from_slice(tail);
        DirectoryNode121::spine(
            depth,
            &tags[..prefix.len() + tail.len()],
            Arc::clone(terminal),
        )
    }
    fn same(self, other: Self) -> bool {
        if self.skip == other.skip && Arc::ptr_eq(self.node, other.node) {
            return true;
        }
        match (&self.node.contents, &other.node.contents) {
            (DirectoryContents1082::Leaf(a), DirectoryContents1082::Leaf(b)) => a == b,
            (
                DirectoryContents1082::Spine { terminal: a, .. },
                DirectoryContents1082::Spine { terminal: b, .. },
            ) => self.prefix() == other.prefix() && Arc::ptr_eq(a, b),
            (DirectoryContents1082::Empty, DirectoryContents1082::Empty) => true,
            _ => false,
        }
    }
}

fn coordinate_nibble1082(kind: u8, index: u64, depth: usize) -> u8 {
    match depth {
        0 => kind >> 4,
        1 => kind & 15,
        _ => ((index >> (60 - (depth - 2) * 4)) & 15) as u8,
    }
}
fn key_path121(kind: u8, index: u64) -> [u8; DEPTH] {
    std::array::from_fn(|depth| coordinate_nibble1082(kind, index, depth))
}

type DirectoryEdit1082 = (u8, u64, Option<Hash121>);
trait DirectoryInput1082 {
    fn nibble(&self, depth: usize) -> u8;
    fn value(&self) -> Option<Hash121>;
}
impl DirectoryInput1082 for DirectoryEdit1082 {
    fn nibble(&self, depth: usize) -> u8 {
        coordinate_nibble1082(self.0, self.1, depth)
    }
    fn value(&self) -> Option<Hash121> {
        self.2
    }
}
impl DirectoryInput1082 for (u8, u64, Hash121) {
    fn nibble(&self, depth: usize) -> u8 {
        coordinate_nibble1082(self.0, self.1, depth)
    }
    fn value(&self) -> Option<Hash121> {
        Some(self.2)
    }
}

fn build1082<T: DirectoryInput1082>(pages: &[T], depth: usize) -> Option<Arc<DirectoryNode121>> {
    let first = pages.iter().position(|p| p.value().is_some())?;
    let last = pages
        .iter()
        .rposition(|p| p.value().is_some())
        .expect("first live");
    let pages = &pages[first..=last];
    let mut tags = [0; DEPTH];
    let mut terminal = depth;
    while terminal < DEPTH && pages[0].nibble(terminal) == pages[pages.len() - 1].nibble(terminal) {
        tags[terminal - depth] = pages[0].nibble(terminal);
        terminal += 1;
    }
    let child = if terminal == DEPTH {
        debug_assert_eq!(pages.len(), 1);
        DirectoryNode121::leaf(pages[0].value().expect("live page"))
    } else {
        let groups = pages.chunk_by(|a, b| a.nibble(terminal) == b.nibble(terminal));
        let mut children =
            DirectoryChildren121::with_capacity_in(groups.clone().count(), PhysicalAllocation);
        let mut mask = 0u16;
        for group in groups {
            if let Some(node) = build1082(group, terminal + 1) {
                mask |= 1 << group[0].nibble(terminal);
                children.push(node);
            }
        }
        DirectoryNode121::branch(terminal, mask, children)
    };
    Some(DirectoryNode121::spine(
        depth,
        &tags[..terminal - depth],
        child,
    ))
}

#[derive(Default)]
enum Merge1082 {
    #[default]
    Same,
    Removed,
    Changed(Arc<DirectoryNode121>),
}

fn merge1082(
    old: Option<DirectoryView1082<'_>>,
    edits: &[DirectoryEdit1082],
    depth: usize,
) -> Merge1082 {
    let Some(old) = old else {
        return build1082(edits, depth).map_or(Merge1082::Same, Merge1082::Changed);
    };
    if edits.is_empty() {
        return Merge1082::Same;
    }
    let shared = old
        .prefix()
        .iter()
        .enumerate()
        .take_while(|&(i, tag)| {
            edits[0].nibble(depth + i) == *tag && edits[edits.len() - 1].nibble(depth + i) == *tag
        })
        .count();
    let terminal = depth + shared;
    let view = old.advance(shared);
    let result = if terminal == DEPTH {
        debug_assert_eq!(edits.len(), 1);
        if view.value() == edits[0].2 {
            Merge1082::Same
        } else {
            edits[0].2.map_or(Merge1082::Removed, |v| {
                Merge1082::Changed(DirectoryNode121::leaf(v))
            })
        }
    } else {
        merge_branch1082(view, edits, terminal)
    };
    match result {
        Merge1082::Changed(node) => Merge1082::Changed(DirectoryNode121::spine(
            depth,
            &old.prefix()[..shared],
            node,
        )),
        other => other,
    }
}

fn finish_branch1082(
    old: DirectoryView1082<'_>,
    mask: u16,
    depth: usize,
    mut replacement: impl FnMut(u8) -> Merge1082,
) -> Merge1082 {
    let count = mask.count_ones() as usize;
    if count == 0 {
        return Merge1082::Removed;
    }
    if count == 1 {
        let tag = mask.trailing_zeros() as u8;
        let child = match replacement(tag) {
            Merge1082::Changed(node) => DirectoryNode121::spine(depth, &[tag], node),
            Merge1082::Same => old.child(tag).expect("inherited").prepend(depth, &[tag]),
            Merge1082::Removed => unreachable!(),
        };
        return Merge1082::Changed(child);
    }
    let mut children = DirectoryChildren121::with_capacity_in(count, PhysicalAllocation);
    for tag in tags1082(mask) {
        let child = match replacement(tag) {
            Merge1082::Same => old.child(tag).expect("inherited").materialize(depth + 1),
            Merge1082::Changed(node) => node,
            Merge1082::Removed => unreachable!(),
        };
        children.push(child);
    }
    Merge1082::Changed(DirectoryNode121::branch(depth, mask, children))
}

fn merge_branch1082(
    old: DirectoryView1082<'_>,
    edits: &[DirectoryEdit1082],
    depth: usize,
) -> Merge1082 {
    let first = edits[0].nibble(depth);
    if first == edits[edits.len() - 1].nibble(depth) {
        let mut result = merge1082(old.child(first), edits, depth + 1);
        let mask = match &result {
            Merge1082::Same => return Merge1082::Same,
            Merge1082::Removed => old.mask() & !(1 << first),
            Merge1082::Changed(_) => old.mask() | (1 << first),
        };
        return finish_branch1082(old, mask, depth, |tag| {
            if tag == first {
                std::mem::take(&mut result)
            } else {
                Merge1082::Same
            }
        });
    }
    let mut changed = false;
    let mut mask = old.mask();
    let mut replacements: [Merge1082; 16] = std::array::from_fn(|_| Merge1082::Same);
    for group in edits.chunk_by(|a, b| a.nibble(depth) == b.nibble(depth)) {
        let tag = group[0].nibble(depth);
        let result = merge1082(old.child(tag), group, depth + 1);
        match &result {
            Merge1082::Same => continue,
            Merge1082::Removed => mask &= !(1 << tag),
            Merge1082::Changed(_) => mask |= 1 << tag,
        }
        changed = true;
        replacements[tag as usize] = result;
    }
    if !changed {
        return Merge1082::Same;
    }
    finish_branch1082(old, mask, depth, |tag| {
        std::mem::take(&mut replacements[tag as usize])
    })
}

#[derive(Clone, Debug)]
pub struct PhysicalPageDirectory121 {
    root: Arc<DirectoryNode121>,
}
impl Default for PhysicalPageDirectory121 {
    fn default() -> Self {
        Self {
            root: DirectoryNode121::empty(),
        }
    }
}

impl PhysicalPageDirectory121 {
    fn directory_node_layout1396() -> Option<usize> {
        use std::{alloc::Layout, sync::atomic::AtomicUsize};
        Some(
            Layout::new::<(AtomicUsize, AtomicUsize)>()
                .extend(Layout::new::<DirectoryNode121>())
                .ok()?
                .0
                .pad_to_align()
                .size(),
        )
    }
    /// Upper bound for the existing sorted compressed trie, including old
    /// empty root separately in the caller: L leaves, at most L-1 real
    /// branch nodes, and at most one spine allocation per build invocation.
    pub fn sorted_bulk_layout_upper1396(leaves: usize) -> Option<usize> {
        let arc = Self::directory_node_layout1396()?;
        if leaves == 0 {
            return Some(arc);
        }
        let edges = leaves.checked_mul(2)?.checked_sub(2)?;
        let nodes = leaves.checked_mul(4)?.checked_sub(2)?;
        arc.checked_mul(nodes)?.checked_add(
            std::alloc::Layout::array::<Arc<DirectoryNode121>>(edges)
                .ok()?
                .size(),
        )
    }

    pub fn requested_layout1396(&self) -> Option<usize> {
        fn measure(node: &DirectoryNode121, arc: usize) -> Option<usize> {
            match &node.contents {
                DirectoryContents1082::Empty | DirectoryContents1082::Leaf(_) => Some(arc),
                DirectoryContents1082::Spine { terminal, .. } => {
                    arc.checked_add(measure(terminal, arc)?)
                }
                DirectoryContents1082::Branch { children, .. } => {
                    let base = arc.checked_add(
                        std::alloc::Layout::array::<Arc<DirectoryNode121>>(children.capacity())
                            .ok()?
                            .size(),
                    )?;
                    children
                        .iter()
                        .try_fold(base, |sum, child| sum.checked_add(measure(child, arc)?))
                }
            }
        }
        measure(&self.root, Self::directory_node_layout1396()?)
    }

    pub fn from_sorted_pages1073(pages: &[(u8, u64, Hash121)]) -> Option<Self> {
        if !pages
            .windows(2)
            .all(|p| (p[0].0, p[0].1) < (p[1].0, p[1].1))
        {
            return None;
        }
        Some(Self {
            root: build1082(pages, 0).unwrap_or_else(DirectoryNode121::empty),
        })
    }
    pub fn shares_issued_root1565(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.root, &other.root)
    }
    pub fn root_digest(&self) -> Hash121 {
        self.root.digest
    }
    pub fn page_count1095(&self) -> usize {
        self.root.leaves
    }
    pub fn update(&mut self, kind: u8, index: u64, value: Option<Hash121>) {
        self.update_sorted1074(&[(kind, index, value)]);
    }
    pub fn update_sorted1074(&mut self, edits: &[DirectoryEdit1082]) -> bool {
        if !edits
            .windows(2)
            .all(|p| (p[0].0, p[0].1) < (p[1].0, p[1].1))
        {
            return false;
        }
        if edits.is_empty() {
            return true;
        }
        let _phase = cfmd_allocator::AllocationPhase::start("physical1074_directory_batch");
        let old = (!matches!(self.root.contents, DirectoryContents1082::Empty))
            .then(|| DirectoryView1082::root(&self.root));
        match merge1082(old, edits, 0) {
            Merge1082::Same => {}
            Merge1082::Removed => self.root = DirectoryNode121::empty(),
            Merge1082::Changed(root) => self.root = root,
        }
        true
    }
    pub fn digest_at(&self, kind: u8, index: u64) -> Option<Hash121> {
        let path = key_path121(kind, index);
        let mut node = DirectoryView1082::root(&self.root);
        let mut depth = 0;
        while depth < DEPTH {
            let prefix = node.prefix();
            if !prefix.is_empty() {
                if path[depth..depth + prefix.len()] != *prefix {
                    return None;
                }
                depth += prefix.len();
                node = node.advance(prefix.len());
            } else {
                node = node.child(path[depth])?;
                depth += 1;
            }
        }
        node.value()
    }
    /// Exact changed leaves between two immutable roots. Skip identical
    /// subtrees, including virtual compressed-spine prefixes, without a
    /// flattened page roster or materialization of unchanged leaves.
    pub fn try_visit_changed_leaves1096<E>(
        &self,
        next: &Self,
        mut visit: impl FnMut(u8, u64, Option<Hash121>, Option<Hash121>) -> Result<(), E>,
    ) -> Result<(), E> {
        fn walk<E>(
            old: Option<DirectoryView1082<'_>>,
            new: Option<DirectoryView1082<'_>>,
            depth: usize,
            path: &mut [u8; DEPTH],
            visit: &mut impl FnMut(u8, u64, Option<Hash121>, Option<Hash121>) -> Result<(), E>,
        ) -> Result<(), E> {
            if let (Some(a), Some(b)) = (old, new) {
                if a.same(b) || a.digest(depth) == b.digest(depth) {
                    return Ok(());
                }
            }
            if depth == DEPTH {
                let a = old.and_then(|v| v.value());
                let b = new.and_then(|v| v.value());
                if a != b {
                    let kind = path[0] << 4 | path[1];
                    let index = path[2..]
                        .iter()
                        .fold(0u64, |acc, n| (acc << 4) | u64::from(*n));
                    visit(kind, index, a, b)?;
                }
                return Ok(());
            }
            let mask = old.map_or(0, |v| v.mask()) | new.map_or(0, |v| v.mask());
            for tag in tags1082(mask) {
                path[depth] = tag;
                walk(
                    old.and_then(|v| v.child(tag)),
                    new.and_then(|v| v.child(tag)),
                    depth + 1,
                    path,
                    visit,
                )?;
            }
            Ok(())
        }
        walk(
            Some(DirectoryView1082::root(&self.root)),
            Some(DirectoryView1082::root(&next.root)),
            0,
            &mut [0; DEPTH],
            &mut visit,
        )
    }
    pub fn prove(&self, kind: u8, index: u64) -> PhysicalPageProof121 {
        let path = key_path121(kind, index);
        let mut steps = Vec::with_capacity(DEPTH);
        let mut node = DirectoryView1082::root(&self.root);
        for (depth, tag) in path.iter().copied().enumerate() {
            steps.push(PhysicalPageProofStep121 {
                depth: depth as u8,
                siblings: node
                    .children()
                    .filter(|(t, _)| *t != tag)
                    .map(|(t, child)| (t, child.digest(depth + 1)))
                    .collect(),
            });
            let Some(child) = node.child(tag) else {
                return PhysicalPageProof121 {
                    kind,
                    index,
                    target: None,
                    steps,
                    absent_at: Some(depth),
                };
            };
            node = child;
        }
        PhysicalPageProof121 {
            kind,
            index,
            target: node.value(),
            steps,
            absent_at: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhysicalPageProofStep121 {
    depth: u8,
    siblings: Vec<(u8, [u8; 32])>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhysicalPageProof121 {
    pub kind: u8,
    pub index: u64,
    pub target: Option<[u8; 32]>,
    steps: Vec<PhysicalPageProofStep121>,
    absent_at: Option<usize>,
}

impl PhysicalPageProof121 {
    pub fn verify(&self, expected_root: [u8; 32]) -> bool {
        let path = key_path121(self.kind, self.index);
        let start = self.absent_at.unwrap_or(DEPTH);
        if self.steps.len() != start.min(DEPTH) + usize::from(self.absent_at.is_some())
            || self.absent_at.is_some_and(|depth| depth >= DEPTH)
            || (self.absent_at.is_some() && self.target.is_some())
        {
            return false;
        }
        if self
            .steps
            .iter()
            .enumerate()
            .any(|(index, step)| usize::from(step.depth) != index)
            || self
                .steps
                .iter()
                .any(|step| step.siblings.windows(2).any(|pair| pair[0].0 >= pair[1].0))
        {
            return false;
        }
        let mut current = if self.absent_at.is_some() {
            None
        } else {
            let Some(value) = self.target else {
                return false;
            };
            Some(digest_node121(DEPTH, Some(value), []))
        };
        for step in self.steps.iter().rev() {
            let depth = usize::from(step.depth);
            if depth >= DEPTH || depth >= path.len() {
                return false;
            }
            let tag = path[depth];
            if step
                .siblings
                .iter()
                .any(|(key, _)| *key > 15 || *key == tag)
            {
                return false;
            }
            let position = step.siblings.partition_point(|(key, _)| *key < tag);
            current = Some(digest_node121(
                depth,
                None,
                step.siblings[..position]
                    .iter()
                    .copied()
                    .chain(current.map(|digest| (tag, digest)))
                    .chain(step.siblings[position..].iter().copied()),
            ));
        }
        current == Some(expected_root)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn updated_page_and_inherited_page_have_distinct_authenticated_proofs() {
        let mut root = PhysicalPageDirectory121::default();
        root.update(2, 0, Some([1; 32]));
        root.update(2, 10_000, Some([2; 32]));
        let previous = root.clone();
        root.update(2, 0, Some([3; 32]));
        assert_ne!(root.root_digest(), previous.root_digest());
        assert!(root.prove(2, 0).verify(root.root_digest()));
        assert!(root.prove(2, 10_000).verify(root.root_digest()));
        assert!(previous.prove(2, 0).verify(previous.root_digest()));
        assert!(!previous.prove(2, 0).verify(root.root_digest()));
        let mut forged = root.prove(2, 10_000);
        forged.target = Some([77; 32]);
        assert!(!forged.verify(root.root_digest()));
        let mut sibling_forged = root.prove(2, 0);
        let step = sibling_forged
            .steps
            .iter_mut()
            .find(|step| !step.siblings.is_empty())
            .unwrap();
        step.siblings[0].1[0] ^= 1;
        assert!(!sibling_forged.verify(root.root_digest()));
        let mut invalid_path = root.prove(2, 0);
        invalid_path.steps[0].depth = 1;
        assert!(!invalid_path.verify(root.root_digest()));
    }

    #[test]
    fn insertion_deletion_and_missing_path_do_not_change_old_snapshot() {
        let mut root = PhysicalPageDirectory121::default();
        let initial = root.root_digest();
        root.update(1, 7, Some([9; 32]));
        assert!(root.prove(1, 7).verify(root.root_digest()));
        let previous = root.clone();
        root.update(1, 7, None);
        assert_eq!(root.root_digest(), initial);
        assert!(root.prove(1, 7).verify(root.root_digest()));
        assert!(previous.prove(1, 7).verify(previous.root_digest()));
        assert_eq!(root.digest_at(1, 7), None);
    }
}

const DISK_MAGIC122: [u8; 8] = *b"CFMDPD12";
const DISK_HEADER122: usize = 8 + 4 + 1 + 1 + 1;
const DISK_CHILD122: usize = 1 + 8 + 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PhysicalDirectoryAnchor122 {
    pub offset: u64,
    pub digest: [u8; 32],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PhysicalPayloadRootAnchor124 {
    pub directory: PhysicalDirectoryAnchor122,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct PagePayloadLocator124 {
    offset: u64,
    length: u32,
}

const PAYLOAD_MAGIC124: &[u8; 16] = b"CFMD/PAYLOAD/124";
const PAYLOAD_HEADER124: u64 = 16 + 1 + 8 + 4;
const MAX_PAGE_BYTES124: usize = 16 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhysicalDirectoryDiskError122 {
    InvalidNode,
    InvalidAnchor,
    CapacityExceeded,
}

const MAX_RECORD1082: usize = DISK_HEADER122 + 44 + 16 * DISK_CHILD122;

#[derive(Debug)]
struct ChildAnchors1082 {
    entries: [(u8, PhysicalDirectoryAnchor122); 16],
    len: usize,
}
impl ChildAnchors1082 {
    fn new() -> Self {
        Self {
            entries: [(
                0,
                PhysicalDirectoryAnchor122 {
                    offset: 0,
                    digest: [0; 32],
                },
            ); 16],
            len: 0,
        }
    }
    fn push(&mut self, entry: (u8, PhysicalDirectoryAnchor122)) {
        self.entries[self.len] = entry;
        self.len += 1;
    }
}
impl std::ops::Deref for ChildAnchors1082 {
    type Target = [(u8, PhysicalDirectoryAnchor122)];
    fn deref(&self) -> &Self::Target {
        &self.entries[..self.len]
    }
}

#[derive(Debug)]
struct DecodedNode122 {
    depth: usize,
    value: Option<[u8; 32]>,
    payload124: Option<PagePayloadLocator124>,
    children: ChildAnchors1082,
}

fn read_node122(
    bytes: &[u8],
    anchor: PhysicalDirectoryAnchor122,
    expected_depth: usize,
) -> Result<DecodedNode122, PhysicalDirectoryDiskError122> {
    use PhysicalDirectoryDiskError122::{InvalidAnchor, InvalidNode};
    let start = usize::try_from(anchor.offset).map_err(|_| InvalidAnchor)?;
    decode_node_record122(
        bytes.get(start..).ok_or(InvalidAnchor)?,
        anchor,
        expected_depth,
    )
}

fn decode_node_record122(
    record: &[u8],
    anchor: PhysicalDirectoryAnchor122,
    expected_depth: usize,
) -> Result<DecodedNode122, PhysicalDirectoryDiskError122> {
    use PhysicalDirectoryDiskError122::{InvalidAnchor, InvalidNode};
    let header = record.get(..DISK_HEADER122).ok_or(InvalidAnchor)?;
    if header[..8] != DISK_MAGIC122 {
        return Err(InvalidNode);
    }
    let encoded_len =
        u32::from_le_bytes(header[8..12].try_into().map_err(|_| InvalidNode)?) as usize;
    let count = usize::from(header[14]);
    if count > 16 || usize::from(header[12]) != expected_depth || expected_depth > DEPTH {
        return Err(InvalidNode);
    }
    let value_len = match header[13] {
        0 => 0,
        1 => 32,
        2 if expected_depth == DEPTH => 32 + 8 + 4,
        _ => return Err(InvalidNode),
    };
    if encoded_len != DISK_HEADER122 + value_len + count * DISK_CHILD122 {
        return Err(InvalidNode);
    }
    let record = record.get(..encoded_len).ok_or(InvalidAnchor)?;
    let value = if value_len >= 32 {
        Some(
            record[DISK_HEADER122..DISK_HEADER122 + 32]
                .try_into()
                .map_err(|_| InvalidNode)?,
        )
    } else {
        None
    };
    let payload124 = if header[13] == 2 {
        let offset = u64::from_le_bytes(
            record[DISK_HEADER122 + 32..DISK_HEADER122 + 40]
                .try_into()
                .map_err(|_| InvalidNode)?,
        );
        let length = u32::from_le_bytes(
            record[DISK_HEADER122 + 40..DISK_HEADER122 + 44]
                .try_into()
                .map_err(|_| InvalidNode)?,
        );
        let end = offset
            .checked_add(PAYLOAD_HEADER124)
            .and_then(|end| end.checked_add(u64::from(length)))
            .ok_or(InvalidNode)?;
        if length as usize > MAX_PAGE_BYTES124 || end > anchor.offset {
            return Err(InvalidNode);
        }
        Some(PagePayloadLocator124 { offset, length })
    } else {
        None
    };
    if (expected_depth == DEPTH && (value.is_none() || count != 0))
        || (expected_depth < DEPTH && value.is_some())
        || (expected_depth != 0 && expected_depth < DEPTH && count == 0)
    {
        return Err(InvalidNode);
    }
    let mut children = ChildAnchors1082::new();
    let mut cursor = DISK_HEADER122 + value_len;
    let mut previous = None;
    for _ in 0..count {
        let key = record[cursor];
        let offset = u64::from_le_bytes(
            record[cursor + 1..cursor + 9]
                .try_into()
                .map_err(|_| InvalidNode)?,
        );
        let digest = record[cursor + 9..cursor + 41]
            .try_into()
            .map_err(|_| InvalidNode)?;
        if key > 15 || previous.is_some_and(|prev| key <= prev) || offset >= anchor.offset {
            return Err(InvalidNode);
        }
        children.push((key, PhysicalDirectoryAnchor122 { offset, digest }));
        previous = Some(key);
        cursor += DISK_CHILD122;
    }
    let calculated = digest_node121(
        expected_depth,
        value,
        children.iter().map(|(key, child)| (*key, child.digest)),
    );
    if calculated != anchor.digest {
        return Err(InvalidNode);
    }
    Ok(DecodedNode122 {
        depth: expected_depth,
        value,
        payload124,
        children,
    })
}

fn encode_node1082(
    bytes: &mut [u8; MAX_RECORD1082],
    node: DirectoryView1082<'_>,
    depth: usize,
    children: &[(u8, PhysicalDirectoryAnchor122)],
    locator: Option<PagePayloadLocator124>,
) -> Result<(usize, Hash121), PhysicalDirectoryDiskError122> {
    use PhysicalDirectoryDiskError122::{CapacityExceeded, InvalidNode};
    let value = node.value();
    if children.len() > 16 {
        return Err(CapacityExceeded);
    }
    if locator.is_some() && (depth != DEPTH || value.is_none() || !children.is_empty()) {
        return Err(InvalidNode);
    }
    let length = DISK_HEADER122
        + usize::from(value.is_some()) * 32
        + usize::from(locator.is_some()) * 12
        + children.len() * DISK_CHILD122;
    bytes[..8].copy_from_slice(&DISK_MAGIC122);
    bytes[8..12].copy_from_slice(&(length as u32).to_le_bytes());
    bytes[12] = u8::try_from(depth).map_err(|_| CapacityExceeded)?;
    bytes[13] = if locator.is_some() {
        2
    } else {
        u8::from(value.is_some())
    };
    bytes[14] = children.len() as u8;
    let mut cursor = DISK_HEADER122;
    if let Some(value) = value {
        bytes[cursor..cursor + 32].copy_from_slice(&value);
        cursor += 32;
    }
    if let Some(locator) = locator {
        bytes[cursor..cursor + 8].copy_from_slice(&locator.offset.to_le_bytes());
        bytes[cursor + 8..cursor + 12].copy_from_slice(&locator.length.to_le_bytes());
        cursor += 12;
    }
    for (key, child) in children {
        bytes[cursor] = *key;
        bytes[cursor + 1..cursor + 9].copy_from_slice(&child.offset.to_le_bytes());
        bytes[cursor + 9..cursor + 41].copy_from_slice(&child.digest);
        cursor += DISK_CHILD122;
    }
    debug_assert_eq!(cursor, length);
    let digest = if node.skip == 0 {
        node.node.digest
    } else {
        digest_node121(
            depth,
            value,
            children.iter().map(|(key, child)| (*key, child.digest)),
        )
    };
    Ok((length, digest))
}

fn append_node122(
    bytes: &mut Vec<u8>,
    node: DirectoryView1082<'_>,
    depth: usize,
    children: &[(u8, PhysicalDirectoryAnchor122)],
) -> Result<PhysicalDirectoryAnchor122, PhysicalDirectoryDiskError122> {
    let offset =
        u64::try_from(bytes.len()).map_err(|_| PhysicalDirectoryDiskError122::CapacityExceeded)?;
    let mut record = [0; MAX_RECORD1082];
    let (length, digest) = encode_node1082(&mut record, node, depth, children, None)?;
    bytes.extend_from_slice(&record[..length]);
    Ok(PhysicalDirectoryAnchor122 { offset, digest })
}

fn inherited_view1082<'a>(
    ancestor: Option<(DirectoryView1082<'a>, PhysicalDirectoryAnchor122)>,
    persisted: Option<&DecodedNode122>,
    tag: u8,
) -> Option<(DirectoryView1082<'a>, PhysicalDirectoryAnchor122)> {
    let (old, _) = ancestor?;
    let child = old.child(tag)?;
    let disk = persisted?;
    let i = disk.children.binary_search_by_key(&tag, |(t, _)| *t).ok()?;
    Some((child, disk.children[i].1))
}

fn write_node122(
    bytes: &mut Vec<u8>,
    successor: DirectoryView1082<'_>,
    ancestor: Option<(DirectoryView1082<'_>, PhysicalDirectoryAnchor122)>,
    depth: usize,
) -> Result<PhysicalDirectoryAnchor122, PhysicalDirectoryDiskError122> {
    if let Some((old, anchor)) = ancestor
        && old.same(successor)
    {
        return Ok(anchor);
    }
    let persisted_ancestor = ancestor
        .map(|(_, anchor)| read_node122(bytes, anchor, depth))
        .transpose()?;
    let mut children = ChildAnchors1082::new();
    for (tag, child) in successor.children() {
        let inherited = inherited_view1082(ancestor, persisted_ancestor.as_ref(), tag);
        children.push((tag, write_node122(bytes, child, inherited, depth + 1)?));
    }
    append_node122(bytes, successor, depth, &children)
}

impl PhysicalPageDirectory121 {
    /// Append-only physical proof directory. The bytes carry *only* hashes and
    /// child locators, not a second copy of row values. The returned anchor
    /// must be authenticated by the authoritative COMMIT receipt before use.
    pub fn persist_full122(
        &self,
        bytes: &mut Vec<u8>,
    ) -> Result<PhysicalDirectoryAnchor122, PhysicalDirectoryDiskError122> {
        write_node122(bytes, DirectoryView1082::root(&self.root), None, 0)
    }

    pub fn persist_successor122(
        &self,
        source: &Self,
        source_anchor: PhysicalDirectoryAnchor122,
        bytes: &mut Vec<u8>,
    ) -> Result<PhysicalDirectoryAnchor122, PhysicalDirectoryDiskError122> {
        if source_anchor.digest != source.root.digest {
            return Err(PhysicalDirectoryDiskError122::InvalidAnchor);
        }
        read_node122(bytes, source_anchor, 0)?;
        write_node122(
            bytes,
            DirectoryView1082::root(&self.root),
            Some((DirectoryView1082::root(&source.root), source_anchor)),
            0,
        )
    }
}

/// Stream-oriented COW publication. The stream is the append-only authority
/// arena; inherited offsets are verified against the source digest without
/// loading its contents into a Vec. A returned anchor is NOT a durable COMMIT.
fn append_node_to_stream123(
    stream: &mut (impl std::io::Read + std::io::Write + std::io::Seek),
    node: DirectoryView1082<'_>,
    depth: usize,
    children: &[(u8, PhysicalDirectoryAnchor122)],
) -> Result<PhysicalDirectoryAnchor122, PhysicalDirectoryDiskError122> {
    use std::io::{Seek, SeekFrom, Write};
    let offset = stream
        .seek(SeekFrom::End(0))
        .map_err(|_| PhysicalDirectoryDiskError122::InvalidAnchor)?;
    let mut record = [0; MAX_RECORD1082];
    let (length, digest) = encode_node1082(&mut record, node, depth, children, None)?;
    stream
        .write_all(&record[..length])
        .map_err(|_| PhysicalDirectoryDiskError122::InvalidAnchor)?;
    Ok(PhysicalDirectoryAnchor122 { offset, digest })
}

fn write_node_to_stream123(
    stream: &mut (impl std::io::Read + std::io::Write + std::io::Seek),
    successor: DirectoryView1082<'_>,
    ancestor: Option<(DirectoryView1082<'_>, PhysicalDirectoryAnchor122)>,
    depth: usize,
) -> Result<PhysicalDirectoryAnchor122, PhysicalDirectoryDiskError122> {
    if let Some((old, anchor)) = ancestor
        && old.same(successor)
    {
        return Ok(anchor);
    }
    let persisted_ancestor = ancestor
        .map(|(_, anchor)| read_node_stream122(stream, anchor, depth))
        .transpose()?;
    let mut children = ChildAnchors1082::new();
    for (tag, child) in successor.children() {
        let inherited = inherited_view1082(ancestor, persisted_ancestor.as_ref(), tag);
        children.push((
            tag,
            write_node_to_stream123(stream, child, inherited, depth + 1)?,
        ));
    }
    append_node_to_stream123(stream, successor, depth, &children)
}

impl PhysicalPageDirectory121 {
    pub fn persist_full_to_stream123(
        &self,
        stream: &mut (impl std::io::Read + std::io::Write + std::io::Seek),
    ) -> Result<PhysicalDirectoryAnchor122, PhysicalDirectoryDiskError122> {
        write_node_to_stream123(stream, DirectoryView1082::root(&self.root), None, 0)
    }

    pub fn persist_successor_to_stream123(
        &self,
        source: &Self,
        source_anchor: PhysicalDirectoryAnchor122,
        stream: &mut (impl std::io::Read + std::io::Write + std::io::Seek),
    ) -> Result<PhysicalDirectoryAnchor122, PhysicalDirectoryDiskError122> {
        if source_anchor.digest != source.root.digest {
            return Err(PhysicalDirectoryDiskError122::InvalidAnchor);
        }
        read_node_stream122(stream, source_anchor, 0)?;
        write_node_to_stream123(
            stream,
            DirectoryView1082::root(&self.root),
            Some((DirectoryView1082::root(&source.root), source_anchor)),
            0,
        )
    }
}

fn append_payload124(
    stream: &mut (impl std::io::Read + std::io::Write + std::io::Seek),
    kind: u8,
    index: u64,
    bytes: &[u8],
    expected_digest: [u8; 32],
) -> Result<PagePayloadLocator124, PhysicalDirectoryDiskError122> {
    use std::io::{Seek, SeekFrom, Write};
    if bytes.len() > MAX_PAGE_BYTES124 || Sha256::digest(bytes).as_slice() != expected_digest {
        return Err(PhysicalDirectoryDiskError122::InvalidNode);
    }
    let length =
        u32::try_from(bytes.len()).map_err(|_| PhysicalDirectoryDiskError122::CapacityExceeded)?;
    let offset = stream
        .seek(SeekFrom::End(0))
        .map_err(|_| PhysicalDirectoryDiskError122::InvalidAnchor)?;
    stream
        .write_all(PAYLOAD_MAGIC124)
        .and_then(|_| stream.write_all(&[kind]))
        .and_then(|_| stream.write_all(&index.to_le_bytes()))
        .and_then(|_| stream.write_all(&length.to_le_bytes()))
        .and_then(|_| stream.write_all(bytes))
        .map_err(|_| PhysicalDirectoryDiskError122::InvalidAnchor)?;
    Ok(PagePayloadLocator124 { offset, length })
}

pub trait PhysicalDirectoryWriteStream1094: std::io::Read + std::io::Write + std::io::Seek {
    fn remember_directory_node1094(
        &mut self,
        _offset: u64,
        _record: &[u8],
    ) -> Result<(), PhysicalDirectoryDiskError122> {
        Ok(())
    }
}

struct PlainDirectoryStream1094<'a, S>(&'a mut S);
impl<S: std::io::Read> std::io::Read for PlainDirectoryStream1094<'_, S> {
    fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
        self.0.read(out)
    }
}
impl<S: std::io::Write> std::io::Write for PlainDirectoryStream1094<'_, S> {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.write(bytes)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.0.flush()
    }
}
impl<S: std::io::Seek> std::io::Seek for PlainDirectoryStream1094<'_, S> {
    fn seek(&mut self, pos: std::io::SeekFrom) -> std::io::Result<u64> {
        self.0.seek(pos)
    }
}
impl<S: std::io::Read + std::io::Write + std::io::Seek> PhysicalDirectoryWriteStream1094
    for PlainDirectoryStream1094<'_, S>
{
}

fn append_payload_leaf124(
    stream: &mut impl PhysicalDirectoryWriteStream1094,
    node: DirectoryView1082<'_>,
    depth: usize,
    children: &[(u8, PhysicalDirectoryAnchor122)],
    locator: Option<PagePayloadLocator124>,
) -> Result<PhysicalDirectoryAnchor122, PhysicalDirectoryDiskError122> {
    use std::io::{Seek, SeekFrom, Write};
    let offset = stream
        .seek(SeekFrom::End(0))
        .map_err(|_| PhysicalDirectoryDiskError122::InvalidAnchor)?;
    let mut record = [0; MAX_RECORD1082];
    let (length, digest) = encode_node1082(&mut record, node, depth, children, locator)?;
    stream
        .write_all(&record[..length])
        .map_err(|_| PhysicalDirectoryDiskError122::InvalidAnchor)?;
    stream.remember_directory_node1094(offset, &record[..length])?;
    Ok(PhysicalDirectoryAnchor122 { offset, digest })
}

fn write_payload_tree124<F, B>(
    stream: &mut impl PhysicalDirectoryWriteStream1094,
    successor: DirectoryView1082<'_>,
    ancestor: Option<(DirectoryView1082<'_>, PhysicalDirectoryAnchor122)>,
    depth: usize,
    path: &mut [u8; DEPTH],
    provide_page: &mut F,
) -> Result<PhysicalDirectoryAnchor122, PhysicalDirectoryDiskError122>
where
    F: FnMut(u8, u64) -> Result<Option<B>, PhysicalDirectoryDiskError122>,
    B: AsRef<[u8]>,
{
    if let Some((old, anchor)) = ancestor
        && old.same(successor)
    {
        return Ok(anchor);
    }
    let persisted_ancestor = ancestor
        .map(|(_, anchor)| read_node_stream122(stream, anchor, depth))
        .transpose()?;
    if depth == DEPTH {
        let kind = path[0] << 4 | path[1];
        let index = path[2..]
            .iter()
            .fold(0u64, |acc, nibble| (acc << 4) | u64::from(*nibble));
        let value = successor
            .value()
            .ok_or(PhysicalDirectoryDiskError122::InvalidNode)?;
        let bytes = provide_page(kind, index)?.ok_or(PhysicalDirectoryDiskError122::InvalidNode)?;
        let locator = append_payload124(stream, kind, index, bytes.as_ref(), value)?;
        return append_payload_leaf124(stream, successor, depth, &[], Some(locator));
    }
    let mut children = ChildAnchors1082::new();
    for (tag, child) in successor.children() {
        path[depth] = tag;
        let inherited = inherited_view1082(ancestor, persisted_ancestor.as_ref(), tag);
        children.push((
            tag,
            write_payload_tree124(stream, child, inherited, depth + 1, path, provide_page)?,
        ));
    }
    append_payload_leaf124(stream, successor, depth, &children, None)
}

impl PhysicalPageDirectory121 {
    pub fn persist_payloads_to_stream124<F>(
        &self,
        source: Option<(&Self, PhysicalPayloadRootAnchor124)>,
        stream: &mut (impl std::io::Read + std::io::Write + std::io::Seek),
        provide_page: F,
    ) -> Result<PhysicalPayloadRootAnchor124, PhysicalDirectoryDiskError122>
    where
        F: FnMut(u8, u64) -> Result<Option<Vec<u8>>, PhysicalDirectoryDiskError122>,
    {
        self.persist_payloads_to_arena1094(
            source,
            &mut PlainDirectoryStream1094(stream),
            provide_page,
        )
    }

    pub fn persist_payloads_to_arena1094<F, B>(
        &self,
        source: Option<(&Self, PhysicalPayloadRootAnchor124)>,
        stream: &mut impl PhysicalDirectoryWriteStream1094,
        mut provide_page: F,
    ) -> Result<PhysicalPayloadRootAnchor124, PhysicalDirectoryDiskError122>
    where
        F: FnMut(u8, u64) -> Result<Option<B>, PhysicalDirectoryDiskError122>,
        B: AsRef<[u8]>,
    {
        let ancestor = if let Some((old, anchor)) = source {
            if anchor.directory.digest != old.root.digest {
                return Err(PhysicalDirectoryDiskError122::InvalidAnchor);
            }
            read_node_stream122(stream, anchor.directory, 0)?;
            Some((DirectoryView1082::root(&old.root), anchor.directory))
        } else {
            None
        };
        let mut path = [0u8; DEPTH];
        let directory = write_payload_tree124(
            stream,
            DirectoryView1082::root(&self.root),
            ancestor,
            0,
            &mut path,
            &mut provide_page,
        )?;
        Ok(PhysicalPayloadRootAnchor124 { directory })
    }
}

pub fn read_authenticated_physical_page124(
    reader: &mut (impl std::io::Read + std::io::Seek),
    root: PhysicalPayloadRootAnchor124,
    kind: u8,
    index: u64,
) -> Result<Option<Vec<u8>>, PhysicalDirectoryDiskError122> {
    let path = key_path121(kind, index);
    let mut anchor = root.directory;
    for (depth, key) in path.iter().copied().enumerate() {
        let node = read_node_stream122(reader, anchor, depth)?;
        let Ok(position) = node.children.binary_search_by_key(&key, |(tag, _)| *tag) else {
            return Ok(None);
        };
        anchor = node.children[position].1;
    }
    let node = read_node_stream122(reader, anchor, DEPTH)?;
    let mut payload = Vec::new();
    read_payload_into1094(reader, &node, kind, index, MAX_PAGE_BYTES124, &mut payload)?;
    Ok(Some(payload))
}

fn read_payload_into1094<A: std::alloc::Allocator>(
    reader: &mut (impl std::io::Read + std::io::Seek),
    node: &DecodedNode122,
    kind: u8,
    index: u64,
    max_payload_len: usize,
    payload: &mut Vec<u8, A>,
) -> Result<(), PhysicalDirectoryDiskError122> {
    use std::io::{Read, Seek, SeekFrom};
    let locator = node
        .payload124
        .ok_or(PhysicalDirectoryDiskError122::InvalidNode)?;
    let expected_digest = node
        .value
        .ok_or(PhysicalDirectoryDiskError122::InvalidNode)?;
    if locator.length as usize > max_payload_len {
        return Err(PhysicalDirectoryDiskError122::InvalidNode);
    }
    reader
        .seek(SeekFrom::Start(locator.offset))
        .map_err(|_| PhysicalDirectoryDiskError122::InvalidAnchor)?;
    let mut header = [0u8; PAYLOAD_HEADER124 as usize];
    reader
        .read_exact(&mut header)
        .map_err(|_| PhysicalDirectoryDiskError122::InvalidAnchor)?;
    let actual_index = u64::from_le_bytes(
        header[17..25]
            .try_into()
            .map_err(|_| PhysicalDirectoryDiskError122::InvalidNode)?,
    );
    let actual_len = u32::from_le_bytes(
        header[25..29]
            .try_into()
            .map_err(|_| PhysicalDirectoryDiskError122::InvalidNode)?,
    );
    if &header[..16] != PAYLOAD_MAGIC124
        || header[16] != kind
        || actual_index != index
        || actual_len != locator.length
    {
        return Err(PhysicalDirectoryDiskError122::InvalidNode);
    }
    payload.clear();
    payload
        .try_reserve_exact(actual_len as usize)
        .map_err(|_| PhysicalDirectoryDiskError122::CapacityExceeded)?;
    payload.resize(actual_len as usize, 0);
    reader
        .read_exact(payload)
        .map_err(|_| PhysicalDirectoryDiskError122::InvalidAnchor)?;
    if Sha256::digest(payload.as_slice()).as_slice() != expected_digest {
        return Err(PhysicalDirectoryDiskError122::InvalidNode);
    }
    Ok(())
}

pub fn visit_authenticated_physical_pages1094<F, A: std::alloc::Allocator>(
    reader: &mut (impl std::io::Read + std::io::Seek),
    root: PhysicalPayloadRootAnchor124,
    max_payload_len: usize,
    scratch: &mut Vec<u8, A>,
    mut visit: F,
) -> Result<(), PhysicalDirectoryDiskError122>
where
    F: FnMut(u8, u64, &[u8]) -> Result<(), PhysicalDirectoryDiskError122>,
{
    fn walk<F, A: std::alloc::Allocator>(
        reader: &mut (impl std::io::Read + std::io::Seek),
        anchor: PhysicalDirectoryAnchor122,
        depth: usize,
        path: &mut [u8; DEPTH],
        max_payload_len: usize,
        scratch: &mut Vec<u8, A>,
        visit: &mut F,
    ) -> Result<(), PhysicalDirectoryDiskError122>
    where
        F: FnMut(u8, u64, &[u8]) -> Result<(), PhysicalDirectoryDiskError122>,
    {
        let node = read_node_stream122(reader, anchor, depth)?;
        if depth == DEPTH {
            let kind = path[0] << 4 | path[1];
            let index = path[2..]
                .iter()
                .fold(0u64, |acc, nibble| (acc << 4) | u64::from(*nibble));
            read_payload_into1094(reader, &node, kind, index, max_payload_len, scratch)?;
            return visit(kind, index, scratch);
        }
        for (tag, child) in node.children.iter().copied() {
            path[depth] = tag;
            walk(
                reader,
                child,
                depth + 1,
                path,
                max_payload_len,
                scratch,
                visit,
            )?;
        }
        Ok(())
    }
    walk(
        reader,
        root.directory,
        0,
        &mut [0u8; DEPTH],
        max_payload_len,
        scratch,
        &mut visit,
    )
}

/// On-demand directory lookup: one verified node per level, not one node per
/// relation page. The anchor is assumed to have come from a verified COMMIT.
/// Verify only the requested Merkle path via bounded read/seek operations.
/// No full-directory read or in-memory rebuilding occurs here.
fn read_node_stream122(
    reader: &mut (impl std::io::Read + std::io::Seek),
    anchor: PhysicalDirectoryAnchor122,
    depth: usize,
) -> Result<DecodedNode122, PhysicalDirectoryDiskError122> {
    use std::io::{Read, Seek, SeekFrom};
    reader
        .seek(SeekFrom::Start(anchor.offset))
        .map_err(|_| PhysicalDirectoryDiskError122::InvalidAnchor)?;
    let mut header = [0u8; DISK_HEADER122];
    reader
        .read_exact(&mut header)
        .map_err(|_| PhysicalDirectoryDiskError122::InvalidAnchor)?;
    let length = u32::from_le_bytes(
        header[8..12]
            .try_into()
            .map_err(|_| PhysicalDirectoryDiskError122::InvalidNode)?,
    ) as usize;
    if !(DISK_HEADER122..=DISK_HEADER122 + 44 + 16 * DISK_CHILD122).contains(&length) {
        return Err(PhysicalDirectoryDiskError122::InvalidNode);
    }
    let mut node = [0u8; MAX_RECORD1082];
    node[..DISK_HEADER122].copy_from_slice(&header);
    reader
        .read_exact(&mut node[DISK_HEADER122..length])
        .map_err(|_| PhysicalDirectoryDiskError122::InvalidAnchor)?;
    decode_node_record122(&node[..length], anchor, depth)
}

pub fn persisted_page_digest_from_reader122(
    reader: &mut (impl std::io::Read + std::io::Seek),
    root: PhysicalDirectoryAnchor122,
    kind: u8,
    index: u64,
) -> Result<Option<[u8; 32]>, PhysicalDirectoryDiskError122> {
    let path = key_path121(kind, index);
    let mut anchor = root;
    for (depth, key) in path.iter().copied().enumerate() {
        let node = read_node_stream122(reader, anchor, depth)?;
        let Ok(position) = node.children.binary_search_by_key(&key, |(tag, _)| *tag) else {
            return Ok(None);
        };
        anchor = node.children[position].1;
    }
    Ok(read_node_stream122(reader, anchor, DEPTH)?.value)
}

pub fn persisted_page_digest122(
    bytes: &[u8],
    root: PhysicalDirectoryAnchor122,
    kind: u8,
    index: u64,
) -> Result<Option<[u8; 32]>, PhysicalDirectoryDiskError122> {
    let path = key_path121(kind, index);
    let mut anchor = root;
    for (depth, key) in path.iter().copied().enumerate() {
        let node = read_node122(bytes, anchor, depth)?;
        debug_assert_eq!(node.depth, depth);
        let Ok(position) = node.children.binary_search_by_key(&key, |(tag, _)| *tag) else {
            return Ok(None);
        };
        anchor = node.children[position].1;
    }
    Ok(read_node122(bytes, anchor, DEPTH)?.value)
}

#[cfg(test)]
mod persisted_tests122 {
    use super::*;

    #[test]
    fn only_changed_cow_paths_are_appended_and_inherited_proofs_remain_readable() {
        let mut initial = PhysicalPageDirectory121::default();
        for index in 0..1024 {
            initial.update(2, index, Some([u8::try_from(index % 251).unwrap(); 32]));
        }
        let mut disk = Vec::new();
        let source = initial.persist_full122(&mut disk).unwrap();
        let full_bytes = disk.len();
        let mut next = initial.clone();
        next.update(2, 4, Some([249; 32]));
        next.update(1, 0, Some([4; 32]));
        let target = next
            .persist_successor122(&initial, source, &mut disk)
            .unwrap();
        let delta_bytes = disk.len() - full_bytes;
        assert!(
            delta_bytes < full_bytes / 10,
            "delta {delta_bytes}, full {full_bytes}"
        );
        assert_eq!(target.digest, next.root_digest());
        assert_eq!(
            persisted_page_digest122(&disk, target, 2, 4).unwrap(),
            Some([249; 32])
        );
        assert_eq!(
            persisted_page_digest122(&disk, source, 2, 4).unwrap(),
            Some([4; 32])
        );
        assert_eq!(
            persisted_page_digest122(&disk, target, 2, 300).unwrap(),
            initial.digest_at(2, 300)
        );
        assert_eq!(
            persisted_page_digest122(&disk, target, 1, 0).unwrap(),
            Some([4; 32])
        );
        assert_eq!(persisted_page_digest122(&disk, target, 1, 1).unwrap(), None);
        assert_eq!(
            next.persist_successor122(&next, target, &mut disk).unwrap(),
            target
        );
    }

    #[test]
    fn bounded_seek_reader_verifies_inherited_pages_without_hydration() {
        let mut source = PhysicalPageDirectory121::default();
        for index in 0..2048 {
            source.update(2, index, Some([(index % 251) as u8; 32]));
        }
        let mut disk = Vec::new();
        let old = source.persist_full122(&mut disk).unwrap();
        let mut next = source.clone();
        next.update(2, 4, Some([255; 32]));
        let head = next.persist_successor122(&source, old, &mut disk).unwrap();
        let mut cursor = std::io::Cursor::new(disk.as_slice());
        assert_eq!(
            persisted_page_digest_from_reader122(&mut cursor, head, 2, 1400).unwrap(),
            source.digest_at(2, 1400)
        );
        assert_eq!(
            persisted_page_digest_from_reader122(&mut cursor, head, 2, 4).unwrap(),
            Some([255; 32])
        );
        assert_eq!(
            persisted_page_digest_from_reader122(&mut cursor, old, 2, 4).unwrap(),
            Some([4; 32])
        );
        let mut forged = head;
        forged.digest[1] ^= 1;
        assert!(persisted_page_digest_from_reader122(&mut cursor, forged, 2, 4).is_err());
        let mut torn = disk.clone();
        torn.truncate(usize::try_from(head.offset).unwrap() + 4);
        assert!(
            persisted_page_digest_from_reader122(&mut std::io::Cursor::new(torn), head, 2, 4)
                .is_err()
        );
    }

    #[test]
    fn corruption_torn_nodes_and_unacknowledged_anchors_fail_closed() {
        let mut initial = PhysicalPageDirectory121::default();
        initial.update(2, 0, Some([7; 32]));
        let mut bytes = Vec::new();
        let old = initial.persist_full122(&mut bytes).unwrap();
        let mut next = initial.clone();
        next.update(2, 0, Some([8; 32]));
        let anchor = next
            .persist_successor122(&initial, old, &mut bytes)
            .unwrap();
        let mut forged = anchor;
        forged.digest[0] ^= 1;
        assert!(persisted_page_digest122(&bytes, forged, 2, 0).is_err());
        assert!(
            next.persist_successor122(&initial, forged, &mut bytes)
                .is_err()
        );
        let mut corrupt = bytes.clone();
        let position = usize::try_from(anchor.offset).unwrap() + 12;
        corrupt[position] = 99;
        assert!(persisted_page_digest122(&corrupt, anchor, 2, 0).is_err());
        let mut torn = bytes.clone();
        torn.truncate(usize::try_from(anchor.offset).unwrap() + 6);
        assert!(persisted_page_digest122(&torn, anchor, 2, 0).is_err());
        assert_eq!(
            persisted_page_digest122(&bytes, old, 2, 0).unwrap(),
            Some([7; 32])
        );
    }
}

#[cfg(test)]
mod streamed_tests123 {
    use super::*;

    struct FailAfter123 {
        disk: std::io::Cursor<Vec<u8>>,
        remaining: usize,
    }

    impl std::io::Read for FailAfter123 {
        fn read(&mut self, output: &mut [u8]) -> std::io::Result<usize> {
            std::io::Read::read(&mut self.disk, output)
        }
    }

    impl std::io::Seek for FailAfter123 {
        fn seek(&mut self, position: std::io::SeekFrom) -> std::io::Result<u64> {
            std::io::Seek::seek(&mut self.disk, position)
        }
    }

    impl std::io::Write for FailAfter123 {
        fn write(&mut self, input: &[u8]) -> std::io::Result<usize> {
            if self.remaining == 0 {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::BrokenPipe,
                    "injected torn node",
                ));
            }
            let len = input.len().min(self.remaining);
            let written = std::io::Write::write(&mut self.disk, &input[..len])?;
            self.remaining -= written;
            Ok(written)
        }
        fn flush(&mut self) -> std::io::Result<()> {
            std::io::Write::flush(&mut self.disk)
        }
    }

    #[test]
    fn file_reopen_uses_latest_anchor_and_rejects_torn_acknowledged_head() {
        use std::io::{Seek, SeekFrom};
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let file_path =
            std::env::temp_dir().join(format!("cfmd-rnd123-{}-{stamp}.bin", std::process::id(),));
        let mut source = PhysicalPageDirectory121::default();
        for index in 0..2048 {
            source.update(2, index, Some([(index % 251) as u8; 32]));
        }
        let mut file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(&file_path)
            .unwrap();
        let old = source.persist_full_to_stream123(&mut file).unwrap();
        file.sync_all().unwrap();
        let mut successor = source.clone();
        successor.update(2, 40, Some([254; 32]));
        let head = successor
            .persist_successor_to_stream123(&source, old, &mut file)
            .unwrap();
        file.sync_all().unwrap();
        let len = file.seek(SeekFrom::End(0)).unwrap();
        drop(file);
        let mut reopened = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(&file_path)
            .unwrap();
        assert_eq!(
            persisted_page_digest_from_reader122(&mut reopened, old, 2, 40).unwrap(),
            Some([40; 32])
        );
        assert_eq!(
            persisted_page_digest_from_reader122(&mut reopened, head, 2, 40).unwrap(),
            Some([254; 32])
        );
        reopened.set_len(head.offset + 5).unwrap();
        assert!(persisted_page_digest_from_reader122(&mut reopened, head, 2, 40).is_err());
        assert!(persisted_page_digest_from_reader122(&mut reopened, old, 2, 40).is_ok());
        assert!(len > head.offset + 5);
        drop(reopened);
        std::fs::remove_file(file_path).unwrap();
    }

    #[test]
    fn torn_successor_append_cannot_change_prior_root_and_can_be_retried() {
        let mut source = PhysicalPageDirectory121::default();
        for i in 0..1024 {
            source.update(2, i, Some([(i % 251) as u8; 32]));
        }
        let mut first = std::io::Cursor::new(Vec::new());
        let source_anchor = source.persist_full_to_stream123(&mut first).unwrap();
        let mut disk = FailAfter123 {
            disk: first,
            remaining: 21,
        };
        let mut successor = source.clone();
        successor.update(2, 12, Some([252; 32]));
        let interrupted =
            successor.persist_successor_to_stream123(&source, source_anchor, &mut disk);
        assert_eq!(
            interrupted,
            Err(PhysicalDirectoryDiskError122::InvalidAnchor)
        );
        assert_eq!(
            persisted_page_digest_from_reader122(&mut disk, source_anchor, 2, 12).unwrap(),
            Some([12; 32])
        );
        disk.remaining = usize::MAX;
        let new_anchor = successor
            .persist_successor_to_stream123(&source, source_anchor, &mut disk)
            .unwrap();
        assert_eq!(
            persisted_page_digest_from_reader122(&mut disk, source_anchor, 2, 12).unwrap(),
            Some([12; 32])
        );
        assert_eq!(
            persisted_page_digest_from_reader122(&mut disk, new_anchor, 2, 12).unwrap(),
            Some([252; 32])
        );
        assert_eq!(
            persisted_page_digest_from_reader122(&mut disk, new_anchor, 2, 400).unwrap(),
            Some([(400 % 251) as u8; 32])
        );
    }

    #[test]
    fn streamed_append_preserves_inherited_paths_without_loading_prior_directory() {
        let mut initial = PhysicalPageDirectory121::default();
        for index in 0..4096 {
            initial.update(2, index, Some([(index % 251) as u8; 32]));
        }
        let mut file = std::io::Cursor::new(Vec::new());
        let source = initial.persist_full_to_stream123(&mut file).unwrap();
        let full_len = file.get_ref().len();
        let mut successor = initial.clone();
        successor.update(2, 4, Some([253; 32]));
        successor.update(1, 0, Some([2; 32]));
        let target = successor
            .persist_successor_to_stream123(&initial, source, &mut file)
            .unwrap();
        assert!(file.get_ref().len() - full_len < full_len / 20);
        assert_eq!(target.digest, successor.root_digest());
        assert_eq!(
            persisted_page_digest_from_reader122(&mut file, source, 2, 4).unwrap(),
            Some([4; 32])
        );
        assert_eq!(
            persisted_page_digest_from_reader122(&mut file, target, 2, 4).unwrap(),
            Some([253; 32])
        );
        assert_eq!(
            persisted_page_digest_from_reader122(&mut file, target, 2, 2300).unwrap(),
            initial.digest_at(2, 2300)
        );
        let before = file.get_ref().len();
        assert_eq!(
            successor
                .persist_successor_to_stream123(&successor, target, &mut file)
                .unwrap(),
            target
        );
        assert_eq!(file.get_ref().len(), before);
        let mut invalid = source;
        invalid.digest[0] ^= 1;
        assert!(
            successor
                .persist_successor_to_stream123(&initial, invalid, &mut file)
                .is_err()
        );
        assert_eq!(file.get_ref().len(), before);
    }
}

#[cfg(test)]
mod authenticated_payload_tests124 {
    use super::*;

    struct BrokenWriter124 {
        inner: std::io::Cursor<Vec<u8>>,
        writable: usize,
    }
    impl std::io::Read for BrokenWriter124 {
        fn read(&mut self, bytes: &mut [u8]) -> std::io::Result<usize> {
            std::io::Read::read(&mut self.inner, bytes)
        }
    }
    impl std::io::Seek for BrokenWriter124 {
        fn seek(&mut self, pos: std::io::SeekFrom) -> std::io::Result<u64> {
            std::io::Seek::seek(&mut self.inner, pos)
        }
    }
    impl std::io::Write for BrokenWriter124 {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            if self.writable == 0 {
                return Err(std::io::Error::from(std::io::ErrorKind::BrokenPipe));
            }
            let count =
                std::io::Write::write(&mut self.inner, &bytes[..bytes.len().min(self.writable)])?;
            self.writable -= count;
            Ok(count)
        }
        fn flush(&mut self) -> std::io::Result<()> {
            std::io::Write::flush(&mut self.inner)
        }
    }

    fn page124(kind: u8, index: u64) -> Vec<u8> {
        format!("physical-page:{kind}:{index}").into_bytes()
    }

    fn initial124() -> PhysicalPageDirectory121 {
        let mut directory = PhysicalPageDirectory121::default();
        for index in 0..256 {
            directory.update(2, index, Some(Sha256::digest(page124(2, index)).into()));
        }
        directory
    }

    #[test]
    fn inherited_and_changed_payloads_are_verified_from_one_immutable_root() {
        let source = initial124();
        let mut arena = std::io::Cursor::new(Vec::new());
        let old = source
            .persist_payloads_to_stream124(None, &mut arena, |kind, index| {
                Ok(Some(page124(kind, index)))
            })
            .unwrap();
        let first_len = arena.get_ref().len();
        let mut successor = source.clone();
        successor.update(2, 7, Some(Sha256::digest(b"successor-7").into()));
        successor.update(2, 20, None);
        let new = successor
            .persist_payloads_to_stream124(Some((&source, old)), &mut arena, |kind, index| {
                Ok(Some(if (kind, index) == (2, 7) {
                    b"successor-7".to_vec()
                } else {
                    page124(kind, index)
                }))
            })
            .unwrap();
        assert_eq!(old.directory.digest, source.root_digest());
        assert_eq!(new.directory.digest, successor.root_digest());
        assert!(arena.get_ref().len() - first_len < first_len / 3);
        assert_eq!(
            read_authenticated_physical_page124(&mut arena, old, 2, 7).unwrap(),
            Some(page124(2, 7))
        );
        assert_eq!(
            read_authenticated_physical_page124(&mut arena, new, 2, 7).unwrap(),
            Some(b"successor-7".to_vec())
        );
        assert_eq!(
            read_authenticated_physical_page124(&mut arena, new, 2, 111).unwrap(),
            Some(page124(2, 111))
        );
        assert_eq!(
            read_authenticated_physical_page124(&mut arena, new, 2, 20).unwrap(),
            None
        );
        let before = arena.get_ref().len();
        let same = successor
            .persist_payloads_to_stream124(Some((&successor, new)), &mut arena, |_, _| {
                panic!("no-op must not ask to rewrite inherited rows")
            })
            .unwrap();
        assert_eq!(same, new);
        assert_eq!(arena.get_ref().len(), before);
    }

    #[test]
    fn payload_corruption_and_locator_corruption_fail_closed() {
        let source = initial124();
        let mut arena = std::io::Cursor::new(Vec::new());
        let anchor = source
            .persist_payloads_to_stream124(None, &mut arena, |kind, index| {
                Ok(Some(page124(kind, index)))
            })
            .unwrap();
        let path = key_path121(2, 7);
        let mut leaf = anchor.directory;
        for (depth, key) in path.iter().copied().enumerate() {
            let node = read_node_stream122(&mut arena, leaf, depth).unwrap();
            leaf = node.children.iter().find(|(tag, _)| *tag == key).unwrap().1;
        }
        let decoded = read_node_stream122(&mut arena, leaf, DEPTH).unwrap();
        let locator = decoded.payload124.unwrap();
        let original = arena.get_ref().clone();
        assert_eq!(
            read_authenticated_physical_page124(&mut arena, anchor, 2, 7).unwrap(),
            Some(page124(2, 7))
        );

        let mut changed = original.clone();
        let offset = usize::try_from(locator.offset + PAYLOAD_HEADER124).unwrap();
        changed[offset] ^= 1;
        assert!(
            read_authenticated_physical_page124(&mut std::io::Cursor::new(changed), anchor, 2, 7)
                .is_err()
        );

        let mut wrong_locator = original.clone();
        let position = usize::try_from(leaf.offset).unwrap() + DISK_HEADER122 + 32;
        wrong_locator[position..position + 8].copy_from_slice(&0u64.to_le_bytes());
        assert!(
            read_authenticated_physical_page124(
                &mut std::io::Cursor::new(wrong_locator),
                anchor,
                2,
                7
            )
            .is_err()
        );

        let mut torn = original;
        torn.truncate(usize::try_from(leaf.offset).unwrap() + 8);
        assert!(
            read_authenticated_physical_page124(&mut std::io::Cursor::new(torn), anchor, 2, 7)
                .is_err()
        );
    }

    #[test]
    fn mismatched_physical_page_bytes_are_rejected_before_anchor_publication() {
        let source = initial124();
        let mut arena = std::io::Cursor::new(Vec::new());
        let error = source.persist_payloads_to_stream124(None, &mut arena, |_kind, _index| {
            Ok(Some(b"not-the-authoritative-row".to_vec()))
        });
        assert_eq!(error, Err(PhysicalDirectoryDiskError122::InvalidNode));
    }

    #[test]
    fn interrupted_page_append_does_not_invalidate_previous_authenticated_snapshot() {
        let source = initial124();
        let mut initial = std::io::Cursor::new(Vec::new());
        let old = source
            .persist_payloads_to_stream124(None, &mut initial, |kind, index| {
                Ok(Some(page124(kind, index)))
            })
            .unwrap();
        let mut failed = BrokenWriter124 {
            inner: initial,
            writable: 7,
        };
        let mut successor = source.clone();
        successor.update(2, 7, Some(Sha256::digest(b"changed").into()));
        assert!(
            successor
                .persist_payloads_to_stream124(
                    Some((&source, old)),
                    &mut failed,
                    |_kind, _index| Ok(Some(b"changed".to_vec()))
                )
                .is_err()
        );
        assert_eq!(
            read_authenticated_physical_page124(&mut failed, old, 2, 7).unwrap(),
            Some(page124(2, 7))
        );
        failed.writable = usize::MAX;
        let new = successor
            .persist_payloads_to_stream124(Some((&source, old)), &mut failed, |_kind, _index| {
                Ok(Some(b"changed".to_vec()))
            })
            .unwrap();
        assert_eq!(
            read_authenticated_physical_page124(&mut failed, new, 2, 7).unwrap(),
            Some(b"changed".to_vec())
        );
        assert_eq!(
            read_authenticated_physical_page124(&mut failed, old, 2, 7).unwrap(),
            Some(page124(2, 7))
        );
    }

    #[test]
    fn physical_payloads_survive_actual_file_reopen_without_checkpoint_hydration() {
        let source = initial124();
        let name = std::env::temp_dir().join(format!(
            "cfmd124-pages-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mut file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(&name)
            .unwrap();
        let anchor = source
            .persist_payloads_to_stream124(None, &mut file, |kind, index| {
                Ok(Some(page124(kind, index)))
            })
            .unwrap();
        file.sync_all().unwrap();
        drop(file);
        let mut reopened = std::fs::File::open(&name).unwrap();
        assert_eq!(
            read_authenticated_physical_page124(&mut reopened, anchor, 2, 250).unwrap(),
            Some(page124(2, 250))
        );
        assert_eq!(
            read_authenticated_physical_page124(&mut reopened, anchor, 2, 257).unwrap(),
            None
        );
        drop(reopened);
        std::fs::remove_file(name).unwrap();
    }
}

#[cfg(test)]
#[test]
fn cont1073_bulk_directory_matches_incremental_root_proofs_and_updates() {
    for count in [0, 1, 15, 16, 17, 31, 32, 33, 128, 4096] {
        let mut pages = Vec::new_in(PhysicalAllocation);
        for kind in [0, 1, 2, 255] {
            for i in 0..count {
                let index = (i as u64) * 257 + u64::from(kind);
                let value =
                    Sha256::digest([index.to_le_bytes().as_slice(), &[kind]].concat()).into();
                pages.push((kind, index, value));
            }
        }
        let mut incremental = PhysicalPageDirectory121::default();
        for &(kind, index, value) in &pages {
            incremental.update(kind, index, Some(value));
        }
        let mut bulk = PhysicalPageDirectory121::from_sorted_pages1073(&pages).unwrap();
        assert_eq!(bulk.root_digest(), incremental.root_digest());
        let pinned = bulk.clone();
        for &(kind, index, value) in pages.iter().step_by((pages.len() / 100).max(1)) {
            assert_eq!(bulk.digest_at(kind, index), Some(value));
            assert_eq!(bulk.prove(kind, index), incremental.prove(kind, index));
            assert!(bulk.prove(kind, index).verify(bulk.root_digest()));
        }
        assert_eq!(bulk.prove(7, 7), incremental.prove(7, 7));
        bulk.update(7, 7, Some([77; 32]));
        incremental.update(7, 7, Some([77; 32]));
        assert_eq!(bulk.root_digest(), incremental.root_digest());
        if let Some(&(kind, index, _)) = pages.first() {
            bulk.update(kind, index, None);
            incremental.update(kind, index, None);
            assert_eq!(bulk.root_digest(), incremental.root_digest());
            assert!(pinned.prove(kind, index).verify(pinned.root_digest()));
            pages.push(pages[0]);
            assert!(PhysicalPageDirectory121::from_sorted_pages1073(&pages).is_none());
        }
    }
}

#[cfg(test)]
#[test]
fn cont1074_batch_dirty_directory_matches_sequential_and_shares_inherited_prefixes() {
    for count in [0, 1, 17, 128, 4096] {
        let mut initial = PhysicalPageDirectory121::default();
        for index in 0..count {
            initial.update(2, index, Some([index as u8; 32]));
        }
        initial.update(240, 1, Some([8; 32]));
        let pinned = initial.clone();
        let mut edits = Vec::new_in(PhysicalAllocation);
        edits.push((0, 0, Some([9; 32])));
        for index in 0..count {
            edits.push((
                2,
                index,
                if index % 3 == 0 {
                    None
                } else {
                    Some([(index as u8).wrapping_add(1); 32])
                },
            ));
        }
        edits.push((2, count + 7, Some([4; 32])));
        let mut serial = initial.clone();
        for &(kind, index, digest) in &edits {
            serial.update(kind, index, digest);
        }
        assert!(initial.update_sorted1074(&edits));
        assert_eq!(serial.root_digest(), initial.root_digest());
        for &(kind, index, _) in edits.iter().step_by((edits.len() / 128).max(1)) {
            assert_eq!(serial.prove(kind, index), initial.prove(kind, index));
            assert!(initial.prove(kind, index).verify(initial.root_digest()));
        }
        assert!(pinned.prove(240, 1).verify(pinned.root_digest()));
        let prior = DirectoryView1082::root(&pinned.root).child(15).unwrap();
        let after = DirectoryView1082::root(&initial.root).child(15).unwrap();
        assert!(prior.same(after));
        let stable = initial.root.clone();
        assert!(initial.update_sorted1074(&edits));
        assert!(Arc::ptr_eq(&stable, &initial.root));
        assert!(!initial.update_sorted1074(&[edits[0], edits[0]]));
        assert!(Arc::ptr_eq(&stable, &initial.root));
        let mut remove_all = Vec::new_in(PhysicalAllocation);
        remove_all.push((0, 0, None));
        for index in 0..count {
            remove_all.push((2, index, None));
        }
        remove_all.push((2, count + 7, None));
        remove_all.push((240, 1, None));
        assert!(initial.update_sorted1074(&remove_all));
        assert_eq!(
            initial.root_digest(),
            PhysicalPageDirectory121::default().root_digest()
        );
    }
}

#[cfg(test)]
#[test]
fn cont1096_merkle_delta_matches_independent_sparse_union() {
    use std::collections::BTreeMap;
    let mut old = PhysicalPageDirectory121::default();
    let mut expected = BTreeMap::new();
    for i in 0..4096u64 {
        let key = ((i % 4) as u8, i.wrapping_mul(0x1000_0101));
        let digest: [u8; 32] = Sha256::digest(i.to_le_bytes()).into();
        expected.insert(key, digest);
        old.update(key.0, key.1, Some(digest));
    }
    let mut next = old.clone();
    let mut after = expected.clone();
    for (&key, &value) in expected
        .iter()
        .enumerate()
        .filter(|(i, _)| i % 127 == 0)
        .map(|(_, e)| e)
    {
        let replacement = if key.1 % 3 == 0 {
            None
        } else {
            Some([value[0].wrapping_add(1); 32])
        };
        next.update(key.0, key.1, replacement);
        match replacement {
            Some(v) => {
                after.insert(key, v);
            }
            None => {
                after.remove(&key);
            }
        }
    }
    next.update(255, u64::MAX, Some([11; 32]));
    after.insert((255, u64::MAX), [11; 32]);
    let union: std::collections::BTreeSet<_> =
        expected.keys().chain(after.keys()).copied().collect();
    let oracle: Vec<_> = union
        .iter()
        .filter_map(|&(kind, index)| {
            let a = expected.get(&(kind, index)).copied();
            let b = after.get(&(kind, index)).copied();
            (a != b).then_some((kind, index, a, b))
        })
        .collect();
    let mut changes = Vec::new();
    old.try_visit_changed_leaves1096(&next, |k, i, a, b| {
        changes.push((k, i, a, b));
        Ok::<(), ()>(())
    })
    .unwrap();
    assert_eq!(changes, oracle);
    let mut reversed = Vec::new();
    next.try_visit_changed_leaves1096(&old, |k, i, a, b| {
        reversed.push((k, i, b, a));
        Ok::<(), ()>(())
    })
    .unwrap();
    assert_eq!(reversed, oracle);
    old.try_visit_changed_leaves1096(&old, |_, _, _, _| Err::<(), _>(()))
        .unwrap();
    assert_eq!(
        old.try_visit_changed_leaves1096(&next, |_, _, _, _| Err::<(), _>(42)),
        Err(42)
    );
    let empty = PhysicalPageDirectory121::default();
    let mut count = 0;
    old.try_visit_changed_leaves1096(&empty, |_, _, a, b| {
        assert!(a.is_some() && b.is_none());
        count += 1;
        Ok::<(), ()>(())
    })
    .unwrap();
    assert_eq!(count, expected.len());
}

#[test]
fn cont1397_physical_directory_bulk_bound_covers_different_prefixes() {
    for dense in [false, true] {
        for n in [0, 1, 15, 16, 17, 255, 257, 4096] {
            let pages = (0..n as u64)
                .map(|i| {
                    let key = if dense { i } else { i * 1023 };
                    ((i % 3) as u8, key, Sha256::digest(i.to_le_bytes()).into())
                })
                .collect::<Vec<_>>();
            let mut sorted = pages.clone();
            sorted.sort_unstable_by_key(|e| (e.0, e.1));
            let directory = PhysicalPageDirectory121::from_sorted_pages1073(&sorted).unwrap();
            let mut oracle = PhysicalPageDirectory121::default();
            for &(kind, key, digest) in &pages {
                oracle.update(kind, key, Some(digest));
            }
            assert_eq!(directory.root_digest(), oracle.root_digest());
            assert!(
                directory.requested_layout1396().unwrap()
                    <= PhysicalPageDirectory121::sorted_bulk_layout_upper1396(n).unwrap()
            );
            assert_eq!(directory.page_count1095(), n);
        }
    }
    assert!(PhysicalPageDirectory121::sorted_bulk_layout_upper1396(usize::MAX).is_none());
    println!("CONT1397_PHYSICAL_DIRECTORY geometry=16 independent_root=true bounded=true PASS");
}
