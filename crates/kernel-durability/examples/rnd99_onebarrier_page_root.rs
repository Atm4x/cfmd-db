//! Source-bound experimental single-barrier append protocol over exact immutable coordinates.
//! Not a replacement for CFMD public recovery or semantic certification.

use sha2::{Digest, Sha256};
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::time::Instant;

type Hash = [u8; 32];
type Key = [u8; 24];
const PAGE: usize = 4096;
const MAX_ORPHAN_SCAN: u64 = 64 * 1024 * 1024;
const LEAF_MAX: usize = (PAGE - 16) / 24;
const INNER_MAX: usize = (PAGE - 16) / 64;

fn digest(bytes: &[u8]) -> Hash {
    Sha256::digest(bytes).into()
}
fn err(message: &str) -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::InvalidData, message)
}
fn key(value: u64, row: u64) -> Key {
    let mut out = [0; 24];
    out[..8].copy_from_slice(&1u64.to_be_bytes());
    out[8..16].copy_from_slice(&value.to_be_bytes());
    out[16..].copy_from_slice(&row.to_be_bytes());
    out
}
#[derive(Clone, Copy)]
struct Edge {
    max: Key,
    offset: u64,
    hash: Hash,
}
#[derive(Clone)]
struct Node {
    level: u8,
    keys: Vec<Key>,
    children: Vec<Edge>,
}
impl Node {
    fn max(&self) -> Key {
        if self.level == 0 {
            *self.keys.last().unwrap_or(&[0; 24])
        } else {
            self.children.last().map_or([0; 24], |c| c.max)
        }
    }
    fn encode(&self) -> std::io::Result<[u8; PAGE]> {
        let n = if self.level == 0 {
            self.keys.len()
        } else {
            self.children.len()
        };
        if n > if self.level == 0 { LEAF_MAX } else { INNER_MAX } {
            return Err(err("page overflow"));
        }
        let mut b = [0u8; PAGE];
        b[..4].copy_from_slice(b"CPG1");
        b[4] = self.level;
        b[6..8].copy_from_slice(&(n as u16).to_le_bytes());
        for i in 0..n {
            let at = 16 + i * if self.level == 0 { 24 } else { 64 };
            if self.level == 0 {
                b[at..at + 24].copy_from_slice(&self.keys[i]);
            } else {
                let c = self.children[i];
                b[at..at + 24].copy_from_slice(&c.max);
                b[at + 24..at + 32].copy_from_slice(&c.offset.to_le_bytes());
                b[at + 32..at + 64].copy_from_slice(&c.hash);
            }
        }
        Ok(b)
    }
    fn decode(b: &[u8; PAGE]) -> std::io::Result<Self> {
        if &b[..4] != b"CPG1" || b[5] != 0 || b[8..16] != [0; 8] {
            return Err(err("invalid page header"));
        }
        let level = b[4];
        if level > 12 {
            return Err(err("page level limit exceeded"));
        }
        let n = u16::from_le_bytes([b[6], b[7]]) as usize;
        if n > if level == 0 { LEAF_MAX } else { INNER_MAX } || (level > 0 && n == 0) {
            return Err(err("invalid page population"));
        }
        let mut node = Self {
            level,
            keys: Vec::new(),
            children: Vec::new(),
        };
        for i in 0..n {
            let at = 16 + i * if level == 0 { 24 } else { 64 };
            let k: Key = b[at..at + 24].try_into().unwrap();
            let last = if level == 0 {
                node.keys.last().copied()
            } else {
                node.children.last().map(|c: &Edge| c.max)
            };
            if last.is_some_and(|prev| prev >= k) {
                return Err(err("unsorted/duplicate coordinates"));
            }
            if level == 0 {
                node.keys.push(k);
            } else {
                node.children.push(Edge {
                    max: k,
                    offset: u64::from_le_bytes(b[at + 24..at + 32].try_into().unwrap()),
                    hash: b[at + 32..at + 64].try_into().unwrap(),
                });
            }
        }
        if b[16 + n * if level == 0 { 24 } else { 64 }..]
            .iter()
            .any(|x| *x != 0)
        {
            return Err(err("noncanonical page padding"));
        }
        Ok(node)
    }
}
#[derive(Clone, Copy)]
struct Root {
    sequence: u64,
    revision: u64,
    count: u64,
    top: Edge,
    parent: Hash,
    slot: u64,
    segment_start: u64,
    segment_digest: Hash,
}
impl Root {
    fn encode(&self) -> [u8; PAGE] {
        let mut b = [0; PAGE];
        b[..8].copy_from_slice(b"CFR99P01");
        b[8..16].copy_from_slice(&self.sequence.to_le_bytes());
        b[16..24].copy_from_slice(&self.revision.to_le_bytes());
        b[24..32].copy_from_slice(&self.count.to_le_bytes());
        b[32..40].copy_from_slice(&self.top.offset.to_le_bytes());
        b[40..72].copy_from_slice(&self.top.hash);
        b[72..104].copy_from_slice(&self.parent);
        b[104..128].copy_from_slice(&self.top.max);
        b[160..168].copy_from_slice(&self.segment_start.to_le_bytes());
        b[168..200].copy_from_slice(&self.segment_digest);
        let mut h = Sha256::new();
        h.update(&b[..128]);
        h.update(&b[160..200]);
        b[128..160].copy_from_slice(&h.finalize());
        b
    }
    fn decode(b: &[u8; PAGE], slot: u64) -> Option<Self> {
        if &b[..8] != b"CFR99P01" || b[200..].iter().any(|x| *x != 0) {
            return None;
        }
        let mut h = Sha256::new();
        h.update(&b[..128]);
        h.update(&b[160..200]);
        if h.finalize().as_slice() != &b[128..160] {
            return None;
        }
        let sequence = u64::from_le_bytes(b[8..16].try_into().ok()?);
        let revision = u64::from_le_bytes(b[16..24].try_into().ok()?);
        let count = u64::from_le_bytes(b[24..32].try_into().ok()?);
        let offset = u64::from_le_bytes(b[32..40].try_into().ok()?);
        if sequence == 0 || revision == 0 || offset < 8192 || !offset.is_multiple_of(PAGE as u64) {
            return None;
        }
        let segment_start = u64::from_le_bytes(b[160..168].try_into().ok()?);
        if (slot == 0 && segment_start != 8192)
            || (slot >= 8192
                && (segment_start < 8192
                    || segment_start > slot
                    || !segment_start.is_multiple_of(PAGE as u64)))
        {
            return None;
        }
        Some(Self {
            sequence,
            revision,
            count,
            top: Edge {
                max: b[104..128].try_into().ok()?,
                offset,
                hash: b[40..72].try_into().ok()?,
            },
            parent: b[72..104].try_into().ok()?,
            slot,
            segment_start,
            segment_digest: b[168..200].try_into().ok()?,
        })
    }
}
struct Tree {
    file: File,
    root: Root,
    pending_hasher: Sha256,
}
impl Tree {
    fn create(path: &Path) -> std::io::Result<Self> {
        let mut file = OpenOptions::new()
            .create_new(true)
            .read(true)
            .write(true)
            .open(path)?;
        file.set_len(8192)?;
        let empty = Node {
            level: 0,
            keys: Vec::new(),
            children: Vec::new(),
        };
        let mut pending_hasher = Sha256::new();
        let top = Self::append_node(&mut file, &mut pending_hasher, &empty)?;
        file.sync_data()?;
        let root = Root {
            sequence: 1,
            revision: 1,
            count: 0,
            top,
            parent: [0; 32],
            slot: 0,
            segment_start: 8192,
            segment_digest: [0; 32],
        };
        file.seek(SeekFrom::Start(0))?;
        file.write_all(&root.encode())?;
        file.sync_data()?;
        Ok(Self {
            file,
            root,
            pending_hasher,
        })
    }
    fn hash_region(file: &mut File, start: u64, end: u64) -> std::io::Result<Hash> {
        if end < start || (end - start) > MAX_ORPHAN_SCAN {
            return Err(err("transaction segment exceeds bounded recovery window"));
        }
        file.seek(SeekFrom::Start(start))?;
        let mut remaining = end - start;
        let mut h = Sha256::new();
        let mut buf = [0u8; 65536];
        while remaining > 0 {
            let take = buf.len().min(remaining as usize);
            file.read_exact(&mut buf[..take])?;
            h.update(&buf[..take]);
            remaining -= take as u64;
        }
        Ok(h.finalize().into())
    }
    fn open(path: &Path) -> std::io::Result<Self> {
        let mut file = OpenOptions::new().read(true).write(true).open(path)?;
        let len = file.metadata()?.len();
        if len < (3 * PAGE) as u64 {
            return Err(err("missing base root and page"));
        }
        let mut candidate = None;
        let mut offset = len.saturating_sub(PAGE as u64) / PAGE as u64 * PAGE as u64;
        let max_scan = offset.saturating_sub(MAX_ORPHAN_SCAN);
        while offset >= 8192 && offset >= max_scan {
            let mut bytes = [0u8; PAGE];
            file.seek(SeekFrom::Start(offset))?;
            file.read_exact(&mut bytes)?;
            if &bytes[..8] == b"CFR99P01" {
                let root = Root::decode(&bytes, offset)
                    .ok_or_else(|| err("corrupted published root receipt"))?;
                let expected = Self::hash_region(&mut file, root.segment_start, offset)?;
                if expected != root.segment_digest {
                    return Err(err("partial or corrupt committed page segment"));
                }
                candidate = Some(root);
                break;
            }
            offset -= PAGE as u64;
        }
        let root = if let Some(root) = candidate {
            let previous_offset = if root.segment_start == 8192 {
                0
            } else {
                root.segment_start - PAGE as u64
            };
            let mut bytes = [0u8; PAGE];
            file.seek(SeekFrom::Start(previous_offset))?;
            file.read_exact(&mut bytes)?;
            let previous = Root::decode(&bytes, previous_offset)
                .ok_or_else(|| err("missing parent published receipt"))?;
            if previous.sequence.checked_add(1) != Some(root.sequence)
                || previous.revision.checked_add(1) != Some(root.revision)
                || digest(&bytes) != root.parent
            {
                return Err(err("publication parent relation mismatch"));
            }
            root
        } else {
            let mut bytes = [0u8; PAGE];
            file.seek(SeekFrom::Start(0))?;
            file.read_exact(&mut bytes)?;
            Root::decode(&bytes, 0).ok_or_else(|| err("no intact committed root"))?
        };
        Self::read_node(&mut file, root.top)?;
        let authoritative_end = if root.slot == 0 {
            (3 * PAGE) as u64
        } else {
            root.slot + PAGE as u64
        };
        if len != authoritative_end {
            file.set_len(authoritative_end)?;
        }
        let mut pending_hasher = Sha256::new();
        if root.slot == 0 {
            let mut initial = [0u8; PAGE];
            file.seek(SeekFrom::Start(8192))?;
            file.read_exact(&mut initial)?;
            pending_hasher.update(initial);
        }
        Ok(Self {
            file,
            root,
            pending_hasher,
        })
    }
    fn append_node(file: &mut File, pending: &mut Sha256, node: &Node) -> std::io::Result<Edge> {
        let bytes = node.encode()?;
        let at = file.seek(SeekFrom::End(0))?;
        if !at.is_multiple_of(PAGE as u64) {
            return Err(err("unaligned page append"));
        }
        file.write_all(&bytes)?;
        pending.update(bytes);
        Ok(Edge {
            max: node.max(),
            offset: at,
            hash: digest(&bytes),
        })
    }
    fn read_node(file: &mut File, edge: Edge) -> std::io::Result<Node> {
        let mut b = [0; PAGE];
        file.seek(SeekFrom::Start(edge.offset))?;
        file.read_exact(&mut b)?;
        if digest(&b) != edge.hash {
            return Err(err("page digest mismatch"));
        }
        let node = Node::decode(&b)?;
        if node.max() != edge.max {
            return Err(err("edge maximum differs from page"));
        }
        Ok(node)
    }
    fn contains(&mut self, k: Key) -> std::io::Result<bool> {
        let mut edge = self.root.top;
        loop {
            let node = Self::read_node(&mut self.file, edge)?;
            if node.level == 0 {
                return Ok(node.keys.binary_search(&k).is_ok());
            }
            let pos = node
                .children
                .partition_point(|e| e.max < k)
                .min(node.children.len() - 1);
            edge = node.children[pos];
        }
    }
    fn build_sorted(&mut self, keys: &[Key]) -> std::io::Result<()> {
        if keys.windows(2).any(|x| x[0] >= x[1]) {
            return Err(err("duplicate/unsorted bulk keys"));
        }
        let mut edges = Vec::new();
        for chunk in keys.chunks(LEAF_MAX) {
            edges.push(Self::append_node(
                &mut self.file,
                &mut self.pending_hasher,
                &Node {
                    level: 0,
                    keys: chunk.to_vec(),
                    children: Vec::new(),
                },
            )?);
        }
        let mut level = 0u8;
        while edges.len() > 1 {
            level += 1;
            edges = edges
                .chunks(INNER_MAX)
                .map(|group| {
                    Self::append_node(
                        &mut self.file,
                        &mut self.pending_hasher,
                        &Node {
                            level,
                            keys: Vec::new(),
                            children: group.to_vec(),
                        },
                    )
                })
                .collect::<std::io::Result<Vec<_>>>()?;
        }
        let top = edges.first().copied().unwrap_or(self.root.top);
        self.publish(top, keys.len() as u64)
    }
    fn insert_recursive(&mut self, edge: Edge, k: Key) -> std::io::Result<(Vec<Edge>, bool)> {
        let mut node = Self::read_node(&mut self.file, edge)?;
        if node.level == 0 {
            let at = match node.keys.binary_search(&k) {
                Ok(_) => return Ok((vec![edge], false)),
                Err(at) => at,
            };
            node.keys.insert(at, k);
            if node.keys.len() <= LEAF_MAX {
                return Ok((
                    vec![Self::append_node(
                        &mut self.file,
                        &mut self.pending_hasher,
                        &node,
                    )?],
                    true,
                ));
            }
            let upper = node.keys.split_off(node.keys.len() / 2);
            let a = Self::append_node(&mut self.file, &mut self.pending_hasher, &node)?;
            let b = Self::append_node(
                &mut self.file,
                &mut self.pending_hasher,
                &Node {
                    level: 0,
                    keys: upper,
                    children: Vec::new(),
                },
            )?;
            return Ok((vec![a, b], true));
        }
        let at = node
            .children
            .partition_point(|e| e.max < k)
            .min(node.children.len() - 1);
        let (replacements, added) = self.insert_recursive(node.children[at], k)?;
        if !added {
            return Ok((vec![edge], false));
        }
        node.children.splice(at..at + 1, replacements);
        if node.children.len() <= INNER_MAX {
            return Ok((
                vec![Self::append_node(
                    &mut self.file,
                    &mut self.pending_hasher,
                    &node,
                )?],
                true,
            ));
        }
        let upper = node.children.split_off(node.children.len() / 2);
        let a = Self::append_node(&mut self.file, &mut self.pending_hasher, &node)?;
        let b = Self::append_node(
            &mut self.file,
            &mut self.pending_hasher,
            &Node {
                level: node.level,
                keys: Vec::new(),
                children: upper,
            },
        )?;
        Ok((vec![a, b], true))
    }
    fn insert(&mut self, k: Key) -> std::io::Result<bool> {
        let (mut next, added) = self.insert_recursive(self.root.top, k)?;
        if !added {
            return Ok(false);
        }
        let top = if next.len() == 1 {
            next[0]
        } else {
            let depth = Self::read_node(&mut self.file, next[0])?.level + 1;
            Self::append_node(
                &mut self.file,
                &mut self.pending_hasher,
                &Node {
                    level: depth,
                    keys: Vec::new(),
                    children: std::mem::take(&mut next),
                },
            )?
        };
        self.publish(top, self.root.count + 1)?;
        Ok(true)
    }
    fn update_many(&mut self, edge: Edge, keys: &[Key]) -> std::io::Result<(Vec<Edge>, u64)> {
        if keys.is_empty() {
            return Ok((vec![edge], 0));
        }
        let node = Self::read_node(&mut self.file, edge)?;
        let (level, replacements, added) = if node.level == 0 {
            let mut merged = Vec::with_capacity(node.keys.len() + keys.len());
            let mut i = 0usize;
            let mut j = 0usize;
            let mut added = 0u64;
            while i < node.keys.len() || j < keys.len() {
                match (node.keys.get(i), keys.get(j)) {
                    (Some(a), Some(b)) if a < b => {
                        merged.push(*a);
                        i += 1;
                    }
                    (Some(a), Some(b)) if a == b => {
                        merged.push(*a);
                        i += 1;
                        j += 1;
                    }
                    (_, Some(b)) if i == node.keys.len() || node.keys[i] > *b => {
                        merged.push(*b);
                        j += 1;
                        added += 1;
                    }
                    (Some(a), None) => {
                        merged.push(*a);
                        i += 1;
                    }
                    _ => return Err(err("invalid exact merge")),
                }
            }
            (
                0u8,
                merged
                    .chunks(LEAF_MAX)
                    .map(|chunk| {
                        Self::append_node(
                            &mut self.file,
                            &mut self.pending_hasher,
                            &Node {
                                level: 0,
                                keys: chunk.to_vec(),
                                children: Vec::new(),
                            },
                        )
                    })
                    .collect::<std::io::Result<Vec<_>>>()?,
                added,
            )
        } else {
            let mut edges = Vec::new();
            let mut consumed = 0usize;
            let mut added = 0u64;
            for (at, child) in node.children.iter().enumerate() {
                let end = if at + 1 == node.children.len() {
                    keys.len()
                } else {
                    consumed + keys[consumed..].partition_point(|k| *k <= child.max)
                };
                let (changed, delta) = self.update_many(*child, &keys[consumed..end])?;
                edges.extend(changed);
                added += delta;
                consumed = end;
            }
            (
                node.level,
                edges
                    .chunks(INNER_MAX)
                    .map(|chunk| {
                        Self::append_node(
                            &mut self.file,
                            &mut self.pending_hasher,
                            &Node {
                                level: node.level,
                                keys: Vec::new(),
                                children: chunk.to_vec(),
                            },
                        )
                    })
                    .collect::<std::io::Result<Vec<_>>>()?,
                added,
            )
        };
        if added == 0 {
            return Ok((vec![edge], 0));
        }
        if replacements.is_empty() {
            return Err(err("empty merge root"));
        }
        let _ = level;
        Ok((replacements, added))
    }
    fn insert_batch_atomic(&mut self, keys: &[Key]) -> std::io::Result<u64> {
        if keys.windows(2).any(|pair| pair[0] >= pair[1]) {
            return Err(err("batch keys not strictly sorted"));
        }
        let (mut parts, added) = self.update_many(self.root.top, keys)?;
        if added == 0 {
            return Ok(0);
        }
        let mut level = Self::read_node(&mut self.file, parts[0])?.level;
        while parts.len() > 1 {
            level += 1;
            parts = parts
                .chunks(INNER_MAX)
                .map(|group| {
                    Self::append_node(
                        &mut self.file,
                        &mut self.pending_hasher,
                        &Node {
                            level,
                            keys: Vec::new(),
                            children: group.to_vec(),
                        },
                    )
                })
                .collect::<std::io::Result<Vec<_>>>()?;
        }
        self.publish(parts[0], self.root.count + added)?;
        Ok(added)
    }
    fn apply_delta_subtree(
        &mut self,
        edge: Edge,
        removed: &[Key],
        inserted: &[Key],
    ) -> std::io::Result<Vec<Edge>> {
        if removed.is_empty() && inserted.is_empty() {
            return Ok(vec![edge]);
        }
        let mut node = Self::read_node(&mut self.file, edge)?;
        if node.level == 0 {
            for old in removed {
                let position = node
                    .keys
                    .binary_search(old)
                    .map_err(|_| err("deletion requires an exact live coordinate"))?;
                node.keys.remove(position);
            }
            for new in inserted {
                let position = node
                    .keys
                    .binary_search(new)
                    .err()
                    .ok_or_else(|| err("insertion collides with live coordinate"))?;
                node.keys.insert(position, *new);
            }
            return node
                .keys
                .chunks(LEAF_MAX)
                .map(|part| {
                    Self::append_node(
                        &mut self.file,
                        &mut self.pending_hasher,
                        &Node {
                            level: 0,
                            keys: part.to_vec(),
                            children: Vec::new(),
                        },
                    )
                })
                .collect();
        }
        let mut replacement = Vec::new();
        let mut ri = 0usize;
        let mut ii = 0usize;
        let child_count = node.children.len();
        for (position, child) in node.children.drain(..).enumerate() {
            let rend = if position + 1 == child_count {
                removed.len()
            } else {
                ri + removed[ri..].partition_point(|k| *k <= child.max)
            };
            let iend = if position + 1 == child_count {
                inserted.len()
            } else {
                ii + inserted[ii..].partition_point(|k| *k <= child.max)
            };
            replacement.extend(self.apply_delta_subtree(
                child,
                &removed[ri..rend],
                &inserted[ii..iend],
            )?);
            ri = rend;
            ii = iend;
        }
        replacement
            .chunks(INNER_MAX)
            .map(|part| {
                Self::append_node(
                    &mut self.file,
                    &mut self.pending_hasher,
                    &Node {
                        level: node.level,
                        keys: Vec::new(),
                        children: part.to_vec(),
                    },
                )
            })
            .collect()
    }

    fn apply_delta_atomic(&mut self, removed: &[Key], inserted: &[Key]) -> std::io::Result<()> {
        if removed.windows(2).any(|x| x[0] >= x[1]) || inserted.windows(2).any(|x| x[0] >= x[1]) {
            return Err(err("delta coordinates must be strictly sorted"));
        }
        if removed.iter().any(|k| inserted.binary_search(k).is_ok()) {
            return Err(err(
                "same occurrence cannot be removed and inserted in one delta",
            ));
        }
        let (r, i) = (removed.len() as u64, inserted.len() as u64);
        let next_count = self
            .root
            .count
            .checked_sub(r)
            .and_then(|v| v.checked_add(i))
            .ok_or_else(|| err("delta count overflow"))?;
        if r == 0 && i == 0 {
            return Ok(());
        }
        let mut nodes = self.apply_delta_subtree(self.root.top, removed, inserted)?;
        if nodes.is_empty() {
            nodes.push(Self::append_node(
                &mut self.file,
                &mut self.pending_hasher,
                &Node {
                    level: 0,
                    keys: Vec::new(),
                    children: Vec::new(),
                },
            )?);
        }
        let mut level = Self::read_node(&mut self.file, nodes[0])?.level;
        while nodes.len() > 1 {
            level += 1;
            nodes = nodes
                .chunks(INNER_MAX)
                .map(|children| {
                    Self::append_node(
                        &mut self.file,
                        &mut self.pending_hasher,
                        &Node {
                            level,
                            keys: Vec::new(),
                            children: children.to_vec(),
                        },
                    )
                })
                .collect::<std::io::Result<Vec<_>>>()?;
        }
        self.publish(nodes[0], next_count)
    }
    fn publish(&mut self, top: Edge, count: u64) -> std::io::Result<()> {
        let segment_start = if self.root.slot == 0 {
            8192
        } else {
            self.root.slot + PAGE as u64
        };
        let footer_offset = self.file.seek(SeekFrom::End(0))?;
        if !footer_offset.is_multiple_of(PAGE as u64) {
            return Err(err("unaligned page footer"));
        }
        let segment_digest: Hash = self.pending_hasher.clone().finalize().into();
        let next = Root {
            sequence: self.root.sequence + 1,
            revision: self.root.revision + 1,
            count,
            top,
            parent: digest(&self.root.encode()),
            slot: footer_offset,
            segment_start,
            segment_digest,
        };
        self.file.seek(SeekFrom::End(0))?;
        self.file.write_all(&next.encode())?;
        self.file.sync_data()?;
        self.root = next;
        self.pending_hasher = Sha256::new();
        Ok(())
    }
}
fn run() -> std::io::Result<()> {
    let args: Vec<_> = std::env::args().collect();
    if args.len() < 3 {
        return Err(err(
            "usage: rnd99_onebarrier_page_root <build|probe|insert|orphan> PATH [N|row]",
        ));
    }
    let path = Path::new(&args[2]);
    match args[1].as_str() {
        "build" => {
            let n: u64 = args
                .get(3)
                .ok_or_else(|| err("missing row count"))?
                .parse()
                .map_err(|_| err("invalid N"))?;
            let begin = Instant::now();
            let mut data = (0..n).map(|i| key(i % 4096, i)).collect::<Vec<_>>();
            data.sort_unstable();
            let mut tree = Tree::create(path)?;
            tree.build_sorted(&data)?;
            println!(
                "build_ms={:.3} rows={} bytes={} revision={}",
                begin.elapsed().as_secs_f64() * 1000.0,
                n,
                tree.file.metadata()?.len(),
                tree.root.revision
            );
        }
        "probe" => {
            let n: u64 = args
                .get(3)
                .ok_or_else(|| err("missing row count"))?
                .parse()
                .map_err(|_| err("invalid N"))?;
            let begin = Instant::now();
            let mut tree = Tree::open(path)?;
            let open_ms = begin.elapsed().as_secs_f64() * 1000.0;
            let begin = Instant::now();
            let mut positives = 0;
            for i in 0..1000u64 {
                let row = (i * 1217) % n;
                if tree.contains(key(row % 4096, row))? {
                    positives += 1;
                }
            }
            let positives_ms = begin.elapsed().as_secs_f64() * 1000.0;
            let begin = Instant::now();
            let mut negatives = 0;
            for i in 0..1000u64 {
                let row = n + 1_000_000 + i;
                if tree.contains(key(row % 4096, row))? {
                    negatives += 1;
                }
            }
            println!(
                "open_ms={:.6} positive1000_ms={:.3} true={} negative1000_ms={:.3} false_positives={} count={} revision={}",
                open_ms,
                positives_ms,
                positives,
                begin.elapsed().as_secs_f64() * 1000.0,
                negatives,
                tree.root.count,
                tree.root.revision
            );
            if positives != 1000 || negatives != 0 {
                return Err(err("coordinate membership oracle mismatch"));
            }
        }
        "insert" => {
            let row: u64 = args
                .get(3)
                .ok_or_else(|| err("missing row"))?
                .parse()
                .map_err(|_| err("invalid row"))?;
            let mut tree = Tree::open(path)?;
            let begin = Instant::now();
            let changed = tree.insert(key(row % 4096, row))?;
            println!(
                "insert_ms={:.3} changed={} count={} revision={}",
                begin.elapsed().as_secs_f64() * 1000.0,
                changed,
                tree.root.count,
                tree.root.revision
            );
        }
        "inspect" => {
            let tree = Tree::open(path)?;
            println!(
                "sequence={} revision={} count={} top_offset={} root_slot={}",
                tree.root.sequence,
                tree.root.revision,
                tree.root.count,
                tree.root.top.offset,
                tree.root.slot
            );
        }
        "check" => {
            let row: u64 = args
                .get(3)
                .ok_or_else(|| err("missing row"))?
                .parse()
                .map_err(|_| err("invalid row"))?;
            let mut tree = Tree::open(path)?;
            println!(
                "row={} exists={} revision={} count={}",
                row,
                tree.contains(key(row % 4096, row))?,
                tree.root.revision,
                tree.root.count
            );
        }
        "batch_atomic" => {
            let start: u64 = args
                .get(3)
                .ok_or_else(|| err("missing start row"))?
                .parse()
                .map_err(|_| err("invalid row"))?;
            let count: u64 = args
                .get(4)
                .ok_or_else(|| err("missing count"))?
                .parse()
                .map_err(|_| err("invalid count"))?;
            let mut keys = (start..start + count)
                .map(|row| key(row % 4096, row))
                .collect::<Vec<_>>();
            keys.sort_unstable();
            let mut tree = Tree::open(path)?;
            let begin = Instant::now();
            let added = tree.insert_batch_atomic(&keys)?;
            println!(
                "batch_atomic_ms={:.3} requested={} added={} revision={} file_bytes={}",
                begin.elapsed().as_secs_f64() * 1000.0,
                count,
                added,
                tree.root.revision,
                tree.file.metadata()?.len()
            );
        }
        "batch" => {
            let start: u64 = args
                .get(3)
                .ok_or_else(|| err("missing start row"))?
                .parse()
                .map_err(|_| err("invalid row"))?;
            let count: u64 = args
                .get(4)
                .ok_or_else(|| err("missing count"))?
                .parse()
                .map_err(|_| err("invalid count"))?;
            let mut tree = Tree::open(path)?;
            let begin = Instant::now();
            for row in start..start + count {
                if !tree.insert(key(row % 4096, row))? {
                    return Err(err("duplicate in batch insert"));
                }
            }
            println!(
                "commits={} total_ms={:.3} mean_commit_ms={:.3} revision={} size={}",
                count,
                begin.elapsed().as_secs_f64() * 1000.0,
                begin.elapsed().as_secs_f64() * 1000.0 / count as f64,
                tree.root.revision,
                tree.file.metadata()?.len()
            );
        }
        "delta_atomic" => {
            let del: u64 = args
                .get(3)
                .ok_or_else(|| err("missing delete count"))?
                .parse()
                .map_err(|_| err("invalid delete count"))?;
            let begin_insert: u64 = args
                .get(4)
                .ok_or_else(|| err("missing insert start"))?
                .parse()
                .map_err(|_| err("invalid insert start"))?;
            let add: u64 = args
                .get(5)
                .ok_or_else(|| err("missing insert count"))?
                .parse()
                .map_err(|_| err("invalid insert count"))?;
            let mut removed = (0..del).map(|r| key(r % 4096, r)).collect::<Vec<_>>();
            removed.sort_unstable();
            let mut inserted = (begin_insert..begin_insert + add)
                .map(|r| key(r % 4096, r))
                .collect::<Vec<_>>();
            inserted.sort_unstable();
            let mut tree = Tree::open(path)?;
            let old_count = tree.root.count;
            let old_size = tree.file.metadata()?.len();
            let t = Instant::now();
            tree.apply_delta_atomic(&removed, &inserted)?;
            let ms = t.elapsed().as_secs_f64() * 1000.0;
            if tree.root.count != old_count - del + add {
                return Err(err("published count incorrect"));
            }
            drop(tree);
            let mut recovered = Tree::open(path)?;
            for k in &removed {
                if recovered.contains(*k)? {
                    return Err(err("deleted coordinate found after restart"));
                }
            }
            for k in &inserted {
                if !recovered.contains(*k)? {
                    return Err(err("inserted coordinate lost after restart"));
                }
            }
            println!(
                "delta_atomic_ms={:.4} removed={} inserted={} count={} page_write_bytes={} revision={}",
                ms,
                del,
                add,
                recovered.root.count,
                recovered.file.metadata()?.len() - old_size,
                recovered.root.revision
            );
        }
        "selfcheck" => {
            use std::collections::BTreeSet;
            let mut tree = Tree::create(path)?;
            let mut live = (0..3000u64)
                .map(|r| key(r % 4096, r))
                .collect::<BTreeSet<_>>();
            tree.build_sorted(&live.iter().copied().collect::<Vec<_>>())?;
            let mut seed = 0x1337_4AF1_u64;
            for round in 0..120_u64 {
                let mut removed = Vec::new();
                for _ in 0..((round % 5) + 1) {
                    seed ^= seed << 13;
                    seed ^= seed >> 7;
                    seed ^= seed << 17;
                    if live.is_empty() {
                        break;
                    }
                    let at = (seed as usize) % live.len();
                    let candidate = *live.iter().nth(at).unwrap();
                    if !removed.contains(&candidate) {
                        removed.push(candidate);
                    }
                }
                removed.sort_unstable();
                let mut inserted = Vec::new();
                for k in 0..(round % 7 + 1) {
                    let id = 500000 + round * 10 + k;
                    inserted.push(key(id % 4096, id));
                }
                inserted.sort_unstable();
                tree.apply_delta_atomic(&removed, &inserted)?;
                for key in &removed {
                    if !live.remove(key) {
                        return Err(err("oracle removed missing key"));
                    }
                }
                for key in &inserted {
                    if !live.insert(*key) {
                        return Err(err("oracle inserted duplicate key"));
                    }
                }
                drop(tree);
                tree = Tree::open(path)?;
                if tree.root.count != live.len() as u64 {
                    return Err(err("oracle cardinality diverged"));
                }
                for item in &removed {
                    if tree.contains(*item)? {
                        return Err(err("deleted key still present"));
                    }
                }
                for item in &inserted {
                    if !tree.contains(*item)? {
                        return Err(err("inserted key lost"));
                    }
                }
            }
            println!(
                "selfcheck_120_mixed_restarts=true count={} revision={}",
                live.len(),
                tree.root.revision
            );
        }
        "torn" => {
            let mut tree = Tree::open(path)?;
            let original_revision = tree.root.revision;
            let old_count = tree.root.count;
            let authoritative_end = if tree.root.slot == 0 {
                (3 * PAGE) as u64
            } else {
                tree.root.slot + PAGE as u64
            };
            let _ = tree.insert_recursive(tree.root.top, key(99999999, 99999999))?;
            let _next = tree.file.seek(SeekFrom::End(0))?;
            tree.file.write_all(&b"CFR99"[..])?;
            tree.file.sync_data()?;
            drop(tree);
            let mut recovered = Tree::open(path)?;
            if recovered.root.revision != original_revision
                || recovered.root.count != old_count
                || recovered.contains(key(99999999, 99999999))?
            {
                return Err(err("torn append made uncommitted key visible"));
            }
            if recovered.file.metadata()?.len() != authoritative_end {
                return Err(err("unexpected torn recovery truncation"));
            }
            println!("torn_tail_recovery=true revision={original_revision}");
        }
        "corrupt_receipt" => {
            let tree = Tree::open(path)?;
            if tree.root.slot < 8192 {
                return Err(err("requires a published append root"));
            }
            let offset = tree.root.slot + 24;
            let mut f = tree.file;
            f.seek(SeekFrom::Start(offset))?;
            f.write_all(&[255])?;
            f.sync_data()?;
            drop(f);
            if Tree::open(path).is_ok() {
                return Err(err("corrupt receipt silently rolled back"));
            }
            println!("corrupt_current_receipt_rejected=true");
        }
        "corrupt_segment" => {
            let tree = Tree::open(path)?;
            if tree.root.segment_start >= tree.root.slot {
                return Err(err("no newly published segment"));
            }
            let offset = tree.root.segment_start + 60;
            let mut f = tree.file;
            f.seek(SeekFrom::Start(offset))?;
            f.write_all(&[255])?;
            f.sync_data()?;
            drop(f);
            if Tree::open(path).is_ok() {
                return Err(err("corrupt last commit segment silently accepted"));
            }
            println!("corrupt_current_segment_rejected=true");
        }
        "orphan" => {
            let mut tree = Tree::open(path)?;
            let expected = tree.root.count;
            let _ = tree.insert_recursive(tree.root.top, key(1000000, 1000000))?;
            tree.file.sync_data()?;
            drop(tree);
            let mut reopened = Tree::open(path)?;
            if reopened.root.count != expected || reopened.contains(key(1000000, 1000000))? {
                return Err(err("orphan page became visible without publication"));
            }
            println!("orphan_pages_ignored=true published_count={expected}");
        }
        _ => return Err(err("unknown mode")),
    }
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("rnd99 ERROR: {e}");
        std::process::exit(1);
    }
}
