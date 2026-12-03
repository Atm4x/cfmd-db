//! Research-only page-segmented hierarchical buffered immutable exact-coordinate tree. This is NOT CFMD's public Database::open.
//! It exercises one crash-atomic root, copy-on-write pages and lazy exact key proofs.

use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::time::Instant;

type Hash = [u8; 32];
type Key = [u8; 24];
const PAGE: usize = 4096;
const LEAF_MAX: usize = (PAGE - 16) / 24;
const INNER_MAX: usize = (PAGE - 16) / 64;
const BUFFER_MAX: usize = 2048;
const FLUSH_BATCH: usize = 256;
const NODE_BUFFER_MAX: usize = 2048;
const ACTIONS_PER_PAGE: usize = (PAGE - 16) / 25;
fn action_layout(count: usize) -> (usize, usize) {
    for blocks in 1..=16 {
        let first = (PAGE - 16 - 64 * blocks) / 25;
        if count <= first + (blocks - 1) * ACTIONS_PER_PAGE {
            return (blocks, count.min(first));
        }
    }
    unreachable!("bounded action buffer capacity")
}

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
#[derive(Clone, Copy)]
struct BufferRef {
    offset: u64,
    byte_len: u32,
    count: u32,
    hash: Hash,
}
impl BufferRef {
    const EMPTY: Self = Self {
        offset: 0,
        byte_len: 0,
        count: 0,
        hash: [0; 32],
    };
}
#[derive(Clone)]
struct Node {
    level: u8,
    keys: Vec<Key>,
    children: Vec<Edge>,
    buffer: BufferRef,
}
impl Node {
    fn buffer_ref_canonical(reference: BufferRef) -> bool {
        if reference.count == 0 {
            return reference.offset == 0 && reference.byte_len == 0 && reference.hash == [0; 32];
        }
        reference.count as usize <= NODE_BUFFER_MAX
            && reference.offset >= 8192
            && reference.offset.is_multiple_of(PAGE as u64)
            && reference.byte_len > 0
            && reference.byte_len.is_multiple_of(PAGE as u32)
            && reference.byte_len as usize <= 16 * PAGE
            && reference.byte_len as usize == action_layout(reference.count as usize).0 * PAGE
    }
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
        if self.level > 0 {
            b[16..24].copy_from_slice(&self.buffer.offset.to_le_bytes());
            b[24..28].copy_from_slice(&self.buffer.byte_len.to_le_bytes());
            b[28..32].copy_from_slice(&self.buffer.count.to_le_bytes());
            b[32..64].copy_from_slice(&self.buffer.hash);
        } else if self.buffer.count != 0 {
            return Err(err("leaf cannot carry node buffer"));
        }
        for i in 0..n {
            let at = if self.level == 0 {
                16 + i * 24
            } else {
                64 + i * 64
            };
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
            buffer: if level == 0 {
                BufferRef::EMPTY
            } else {
                BufferRef {
                    offset: u64::from_le_bytes(b[16..24].try_into().unwrap()),
                    byte_len: u32::from_le_bytes(b[24..28].try_into().unwrap()),
                    count: u32::from_le_bytes(b[28..32].try_into().unwrap()),
                    hash: b[32..64].try_into().unwrap(),
                }
            },
        };
        if level > 0 && !Self::buffer_ref_canonical(node.buffer) {
            return Err(err("invalid node action reference"));
        }
        for i in 0..n {
            let at = if level == 0 { 16 + i * 24 } else { 64 + i * 64 };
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
        if b[if level == 0 { 16 + n * 24 } else { 64 + n * 64 }..]
            .iter()
            .any(|x| *x != 0)
        {
            return Err(err("noncanonical page padding"));
        }
        Ok(node)
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
struct Action {
    key: Key,
    present: bool,
}
#[derive(Clone, Copy)]
struct Root {
    sequence: u64,
    revision: u64,
    count: u64,
    top: Edge,
    parent: Hash,
    slot: u64,
    buffer: BufferRef,
}
impl Root {
    fn encode(&self) -> [u8; PAGE] {
        let mut b = [0; PAGE];
        b[..8].copy_from_slice(b"CFR105P1");
        b[8..16].copy_from_slice(&self.sequence.to_le_bytes());
        b[16..24].copy_from_slice(&self.revision.to_le_bytes());
        b[24..32].copy_from_slice(&self.count.to_le_bytes());
        b[32..40].copy_from_slice(&self.top.offset.to_le_bytes());
        b[40..72].copy_from_slice(&self.top.hash);
        b[72..104].copy_from_slice(&self.parent);
        b[104..128].copy_from_slice(&self.top.max);
        b[128..136].copy_from_slice(&self.buffer.offset.to_le_bytes());
        b[136..140].copy_from_slice(&self.buffer.byte_len.to_le_bytes());
        b[140..144].copy_from_slice(&self.buffer.count.to_le_bytes());
        b[144..176].copy_from_slice(&self.buffer.hash);
        let checksum = digest(&b[..176]);
        b[176..208].copy_from_slice(&checksum);
        b
    }
    fn decode(b: &[u8; PAGE], slot: u64) -> Option<Self> {
        if &b[..8] != b"CFR105P1"
            || b[208..].iter().any(|x| *x != 0)
            || digest(&b[..176]) != b[176..208]
        {
            return None;
        }
        let sequence = u64::from_le_bytes(b[8..16].try_into().ok()?);
        let revision = u64::from_le_bytes(b[16..24].try_into().ok()?);
        let count = u64::from_le_bytes(b[24..32].try_into().ok()?);
        let offset = u64::from_le_bytes(b[32..40].try_into().ok()?);
        if sequence == 0 || revision == 0 || offset < 8192 || !offset.is_multiple_of(PAGE as u64) {
            return None;
        }
        let buffer = BufferRef {
            offset: u64::from_le_bytes(b[128..136].try_into().ok()?),
            byte_len: u32::from_le_bytes(b[136..140].try_into().ok()?),
            count: u32::from_le_bytes(b[140..144].try_into().ok()?),
            hash: b[144..176].try_into().ok()?,
        };
        if buffer.count == 0 {
            if buffer.offset != 0 || buffer.byte_len != 0 || buffer.hash != [0; 32] {
                return None;
            }
        } else if buffer.count as usize > BUFFER_MAX
            || buffer.offset < 8192
            || !buffer.offset.is_multiple_of(PAGE as u64)
            || buffer.byte_len as usize > 16 * PAGE
            || !buffer.byte_len.is_multiple_of(PAGE as u32)
            || buffer.byte_len == 0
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
            buffer,
        })
    }
}
struct Tree {
    file: File,
    root: Root,
    buffer_cache: Option<Vec<Action>>,
    directory_cache: HashMap<u64, Vec<(Key, u32, Hash)>>,
    segment_cache: HashMap<(u64, usize), Vec<Action>>,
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
            buffer: BufferRef::EMPTY,
            level: 0,
            keys: Vec::new(),
            children: Vec::new(),
        };
        let top = Self::append_node(&mut file, &empty)?;
        file.sync_data()?;
        let root = Root {
            sequence: 1,
            revision: 1,
            count: 0,
            top,
            parent: [0; 32],
            slot: 0,
            buffer: BufferRef::EMPTY,
        };
        file.seek(SeekFrom::Start(0))?;
        file.write_all(&root.encode())?;
        file.sync_data()?;
        Ok(Self {
            file,
            root,
            buffer_cache: None,
            directory_cache: HashMap::new(),
            segment_cache: HashMap::new(),
        })
    }
    fn open(path: &Path) -> std::io::Result<Self> {
        let mut file = OpenOptions::new().read(true).write(true).open(path)?;
        let mut roots = Vec::new();
        for slot in [0, PAGE as u64] {
            let mut b = [0; PAGE];
            file.seek(SeekFrom::Start(slot))?;
            file.read_exact(&mut b)?;
            if let Some(root) = Root::decode(&b, slot) {
                roots.push((root, digest(&b)));
            } else if b.iter().any(|byte| *byte != 0) {
                return Err(err(
                    "nonempty invalid root slot: refuse possible committed-head rollback",
                ));
            }
        }
        roots.sort_by_key(|r| r.0.sequence);
        let (root, _) = *roots.last().ok_or_else(|| err("no valid published root"))?;
        if roots.len() == 2 {
            let (old, hash) = roots[0];
            if old.sequence.checked_add(1) != Some(root.sequence) || root.parent != hash {
                return Err(err("forked publication roots"));
            }
        }
        Self::read_node(&mut file, root.top)?;
        Ok(Self {
            file,
            root,
            buffer_cache: None,
            directory_cache: HashMap::new(),
            segment_cache: HashMap::new(),
        })
    }
    fn append_node(file: &mut File, node: &Node) -> std::io::Result<Edge> {
        let bytes = node.encode()?;
        let at = file.seek(SeekFrom::End(0))?;
        if !at.is_multiple_of(PAGE as u64) {
            return Err(err("unaligned page append"));
        }
        file.write_all(&bytes)?;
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
        if let Some(actions) = &self.buffer_cache {
            if let Ok(at) = actions.binary_search_by_key(&k, |a| a.key) {
                return Ok(actions[at].present);
            }
        } else if let Some(present) = self.probe_actions(self.root.buffer, k)? {
            return Ok(present);
        }
        self.contains_base(k)
    }
    fn contains_base(&mut self, k: Key) -> std::io::Result<bool> {
        let mut edge = self.root.top;
        loop {
            let node = Self::read_node(&mut self.file, edge)?;
            if node.level == 0 {
                return Ok(node.keys.binary_search(&k).is_ok());
            }
            if let Some(present) = self.probe_actions(node.buffer, k)? {
                return Ok(present);
            }
            let pos = node
                .children
                .partition_point(|e| e.max < k)
                .min(node.children.len() - 1);
            edge = node.children[pos];
        }
    }
    fn resolve_batch_at(
        &mut self,
        reference: BufferRef,
        keys: &[Key],
        found: &mut [bool],
        resolved: &mut [bool],
    ) -> std::io::Result<()> {
        if reference.count == 0 {
            return Ok(());
        }
        for i in 0..keys.len() {
            if !resolved[i] {
                if let Some(value) = self.probe_actions(reference, keys[i])? {
                    found[i] = value;
                    resolved[i] = true;
                }
            }
        }
        Ok(())
    }
    fn lookup_many_topdown(
        &mut self,
        edge: Edge,
        keys: &[Key],
        found: &mut [bool],
        resolved: &mut [bool],
    ) -> std::io::Result<()> {
        if keys.is_empty() || resolved.iter().all(|v| *v) {
            return Ok(());
        }
        let node = Self::read_node(&mut self.file, edge)?;
        if node.level == 0 {
            for (i, k) in keys.iter().enumerate() {
                if !resolved[i] {
                    found[i] = node.keys.binary_search(k).is_ok();
                    resolved[i] = true;
                }
            }
        } else {
            self.resolve_batch_at(node.buffer, keys, found, resolved)?;
            if resolved.iter().all(|v| *v) {
                return Ok(());
            }
            let mut at = 0usize;
            for (i, child) in node.children.iter().enumerate() {
                let end = if i + 1 == node.children.len() {
                    keys.len()
                } else {
                    at + keys[at..].partition_point(|k| *k <= child.max)
                };
                self.lookup_many_topdown(
                    *child,
                    &keys[at..end],
                    &mut found[at..end],
                    &mut resolved[at..end],
                )?;
                at = end;
            }
        }
        Ok(())
    }
    fn exact_batch_presence(&mut self, keys: &[Key]) -> std::io::Result<Vec<bool>> {
        let mut found = vec![false; keys.len()];
        let mut resolved = vec![false; keys.len()];
        self.resolve_batch_at(self.root.buffer, keys, &mut found, &mut resolved)?;
        self.lookup_many_topdown(self.root.top, keys, &mut found, &mut resolved)?;
        if resolved.iter().any(|value| !value) {
            return Err(err("batch membership unresolved"));
        }
        Ok(found)
    }
    fn read_directory(
        file: &mut File,
        reference: BufferRef,
    ) -> std::io::Result<Vec<(Key, u32, Hash)>> {
        if !Node::buffer_ref_canonical(reference) {
            return Err(err("invalid action slab reference"));
        }
        if reference.count == 0 {
            return Ok(Vec::new());
        }
        let mut bytes = [0u8; PAGE];
        file.seek(SeekFrom::Start(reference.offset))?;
        file.read_exact(&mut bytes)?;
        let (blocks, inline) = action_layout(reference.count as usize);
        if digest(&bytes) != reference.hash
            || &bytes[..8] != b"CDBSG002"
            || u32::from_le_bytes(bytes[8..12].try_into().unwrap()) != reference.count
            || u32::from_le_bytes(bytes[12..16].try_into().unwrap()) != blocks as u32
            || bytes[16 + blocks * 64 + inline * 25..]
                .iter()
                .any(|v| *v != 0)
        {
            return Err(err("action directory proof mismatch"));
        }
        let mut out = Vec::with_capacity(blocks);
        let mut remaining = reference.count as usize;
        for i in 0..blocks {
            let at = 16 + i * 64;
            let max: Key = bytes[at..at + 24].try_into().unwrap();
            let count = u32::from_le_bytes(bytes[at + 24..at + 28].try_into().unwrap());
            let hash: Hash = bytes[at + 32..at + 64].try_into().unwrap();
            let expected = if i == 0 {
                inline
            } else {
                remaining.min(ACTIONS_PER_PAGE)
            };
            if bytes[at + 28..at + 32] != [0; 4]
                || count as usize != expected
                || (i == 0 && hash != [0; 32])
                || out
                    .last()
                    .is_some_and(|(last, _, _): &(Key, u32, Hash)| *last >= max)
            {
                return Err(err("invalid action segment fences"));
            }
            out.push((max, count, hash));
            remaining -= count as usize;
        }
        if remaining != 0 {
            return Err(err("incomplete action directory"));
        }
        Ok(out)
    }
    fn read_action_page(
        file: &mut File,
        reference: BufferRef,
        index: usize,
        directory: &[(Key, u32, Hash)],
    ) -> std::io::Result<Vec<Action>> {
        let (max, count, hash) = directory
            .get(index)
            .ok_or_else(|| err("action segment out of range"))?;
        let offset = reference.offset + (index as u64) * PAGE as u64;
        let mut bytes = [0u8; PAGE];
        file.seek(SeekFrom::Start(offset))?;
        file.read_exact(&mut bytes)?;
        let at_start = if index == 0 {
            16 + directory.len() * 64
        } else {
            16
        };
        if index == 0 {
            if digest(&bytes) != reference.hash {
                return Err(err("directory proof mismatch"));
            }
        } else if digest(&bytes) != *hash
            || &bytes[..8] != b"CDBLK002"
            || u32::from_le_bytes(bytes[8..12].try_into().unwrap()) != *count
            || bytes[12..16] != [0; 4]
        {
            return Err(err("action segment proof mismatch"));
        }
        let mut actions = Vec::with_capacity(*count as usize);
        for i in 0..*count as usize {
            let at = at_start + i * 25;
            let key: Key = bytes[at..at + 24].try_into().unwrap();
            let present = match bytes[at + 24] {
                0 => false,
                1 => true,
                _ => return Err(err("invalid action")),
            };
            if actions
                .last()
                .is_some_and(|prior: &Action| prior.key >= key)
                || (index > 0 && i == 0 && directory[index - 1].0 >= key)
            {
                return Err(err("invalid action order"));
            }
            actions.push(Action { key, present });
        }
        if actions.last().map(|a| a.key) != Some(*max)
            || bytes[at_start + *count as usize * 25..]
                .iter()
                .any(|v| *v != 0)
        {
            return Err(err("noncanonical action segment"));
        }
        Ok(actions)
    }
    fn probe_actions(&mut self, reference: BufferRef, k: Key) -> std::io::Result<Option<bool>> {
        if reference.count == 0 {
            return Ok(None);
        }
        if !self.directory_cache.contains_key(&reference.offset) {
            let directory = Self::read_directory(&mut self.file, reference)?;
            self.directory_cache.insert(reference.offset, directory);
        }
        let directory = self.directory_cache.get(&reference.offset).unwrap();
        let i = directory.partition_point(|(max, _, _)| *max < k);
        if i == directory.len() {
            return Ok(None);
        }
        if !self.segment_cache.contains_key(&(reference.offset, i)) {
            let actions = Self::read_action_page(&mut self.file, reference, i, directory)?;
            self.segment_cache.insert((reference.offset, i), actions);
        }
        let actions = self.segment_cache.get(&(reference.offset, i)).unwrap();
        Ok(actions
            .binary_search_by_key(&k, |a| a.key)
            .ok()
            .map(|j| actions[j].present))
    }
    fn read_actions(file: &mut File, reference: BufferRef) -> std::io::Result<Vec<Action>> {
        let directory = Self::read_directory(file, reference)?;
        let mut actions = Vec::with_capacity(reference.count as usize);
        for i in 0..directory.len() {
            actions.extend(Self::read_action_page(file, reference, i, &directory)?);
        }
        Ok(actions)
    }
    fn load_buffer(&mut self) -> std::io::Result<&[Action]> {
        if self.buffer_cache.is_none() {
            self.buffer_cache = Some(Self::read_actions(&mut self.file, self.root.buffer)?);
        }
        Ok(self.buffer_cache.as_ref().unwrap())
    }
    fn append_buffer(&mut self, actions: &[Action]) -> std::io::Result<BufferRef> {
        if actions.is_empty() {
            return Ok(BufferRef::EMPTY);
        }
        if actions.len() > BUFFER_MAX || actions.windows(2).any(|w| w[0].key >= w[1].key) {
            return Err(err("noncanonical action batch"));
        }
        let (blocks, inline) = action_layout(actions.len());
        let mut directory = [0u8; PAGE];
        directory[..8].copy_from_slice(b"CDBSG002");
        directory[8..12].copy_from_slice(&(actions.len() as u32).to_le_bytes());
        directory[12..16].copy_from_slice(&(blocks as u32).to_le_bytes());
        let mut pages = Vec::with_capacity(blocks - 1);
        let mut cursor = 0usize;
        for i in 0..blocks {
            let count = if i == 0 {
                inline
            } else {
                (actions.len() - cursor).min(ACTIONS_PER_PAGE)
            };
            let chunk = &actions[cursor..cursor + count];
            let at = 16 + i * 64;
            directory[at..at + 24].copy_from_slice(&chunk.last().unwrap().key);
            directory[at + 24..at + 28].copy_from_slice(&(count as u32).to_le_bytes());
            if i == 0 {
                for (j, action) in chunk.iter().enumerate() {
                    let at = 16 + blocks * 64 + 25 * j;
                    directory[at..at + 24].copy_from_slice(&action.key);
                    directory[at + 24] = u8::from(action.present);
                }
            } else {
                let mut page = [0u8; PAGE];
                page[..8].copy_from_slice(b"CDBLK002");
                page[8..12].copy_from_slice(&(count as u32).to_le_bytes());
                for (j, action) in chunk.iter().enumerate() {
                    let at = 16 + 25 * j;
                    page[at..at + 24].copy_from_slice(&action.key);
                    page[at + 24] = u8::from(action.present);
                }
                directory[at + 32..at + 64].copy_from_slice(&digest(&page));
                pages.push(page);
            }
            cursor += count;
        }
        if cursor != actions.len() {
            return Err(err("action encoding count mismatch"));
        }
        let offset = self.file.seek(SeekFrom::End(0))?;
        if !offset.is_multiple_of(PAGE as u64) {
            return Err(err("unaligned buffer append"));
        }
        self.file.write_all(&directory)?;
        for page in pages {
            self.file.write_all(&page)?;
        }
        Ok(BufferRef {
            offset,
            byte_len: (blocks * PAGE) as u32,
            count: actions.len() as u32,
            hash: digest(&directory),
        })
    }
    fn overlay(existing: &[Action], incoming: &[Action]) -> Vec<Action> {
        let mut out = Vec::with_capacity(existing.len() + incoming.len());
        let (mut i, mut j) = (0usize, 0usize);
        while i < existing.len() || j < incoming.len() {
            if j == incoming.len() || (i < existing.len() && existing[i].key < incoming[j].key) {
                out.push(existing[i]);
                i += 1;
            } else if i == existing.len() || incoming[j].key < existing[i].key {
                out.push(incoming[j]);
                j += 1;
            } else {
                out.push(incoming[j]);
                i += 1;
                j += 1;
            }
        }
        out
    }
    fn apply_leaf_actions(
        &mut self,
        mut node: Node,
        actions: &[Action],
    ) -> std::io::Result<Vec<Edge>> {
        let mut keys = Vec::with_capacity(node.keys.len() + actions.len());
        let (mut i, mut j) = (0usize, 0usize);
        while i < node.keys.len() || j < actions.len() {
            if j == actions.len() || (i < node.keys.len() && node.keys[i] < actions[j].key) {
                keys.push(node.keys[i]);
                i += 1;
            } else if i == node.keys.len() || actions[j].key < node.keys[i] {
                if actions[j].present {
                    keys.push(actions[j].key);
                }
                j += 1;
            } else {
                if actions[j].present {
                    keys.push(actions[j].key);
                }
                i += 1;
                j += 1;
            }
        }
        node.keys = keys;
        node.keys
            .chunks(LEAF_MAX)
            .map(|keys| {
                Self::append_node(
                    &mut self.file,
                    &Node {
                        buffer: BufferRef::EMPTY,
                        level: 0,
                        keys: keys.to_vec(),
                        children: Vec::new(),
                    },
                )
            })
            .collect()
    }
    fn push_actions(&mut self, edge: Edge, actions: &[Action]) -> std::io::Result<Vec<Edge>> {
        if actions.is_empty() {
            return Ok(vec![edge]);
        }
        let mut node = Self::read_node(&mut self.file, edge)?;
        if node.level == 0 {
            return self.apply_leaf_actions(node, actions);
        }
        let existing = Self::read_actions(&mut self.file, node.buffer)?;
        let mut pending = Self::overlay(&existing, actions);
        while pending.len() > NODE_BUFFER_MAX {
            let amount = (pending.len() - NODE_BUFFER_MAX).max(FLUSH_BATCH);
            let flushed: Vec<Action> = pending.drain(..amount).collect();
            let mut rebuilt = Vec::with_capacity(node.children.len());
            let mut at = 0usize;
            let n = node.children.len();
            for (i, child) in node.children.into_iter().enumerate() {
                let end = if i + 1 == n {
                    flushed.len()
                } else {
                    at + flushed[at..].partition_point(|a| a.key <= child.max)
                };
                if end == at {
                    rebuilt.push(child);
                } else {
                    rebuilt.extend(self.push_actions(child, &flushed[at..end])?);
                }
                at = end;
            }
            node.children = rebuilt;
            if node.children.len() > INNER_MAX {
                // Structural splits cannot retain an unsplit buffer: flush it into children first.
                let remaining = std::mem::take(&mut pending);
                let children = std::mem::take(&mut node.children);
                let mut next = Vec::with_capacity(children.len());
                let mut cursor = 0usize;
                for (i, child) in children.iter().enumerate() {
                    let end = if i + 1 == children.len() {
                        remaining.len()
                    } else {
                        cursor + remaining[cursor..].partition_point(|a| a.key <= child.max)
                    };
                    if cursor == end {
                        next.push(*child);
                    } else {
                        next.extend(self.push_actions(*child, &remaining[cursor..end])?);
                    }
                    cursor = end;
                }
                node.children = next;
                if node.children.len() > INNER_MAX {
                    return node
                        .children
                        .chunks(INNER_MAX)
                        .map(|part| {
                            Self::append_node(
                                &mut self.file,
                                &Node {
                                    buffer: BufferRef::EMPTY,
                                    level: node.level,
                                    keys: Vec::new(),
                                    children: part.to_vec(),
                                },
                            )
                        })
                        .collect();
                }
            }
        }
        node.buffer = self.append_buffer(&pending)?;
        Ok(vec![Self::append_node(&mut self.file, &node)?])
    }
    fn buffered_delta(&mut self, removed: &[Key], inserted: &[Key]) -> std::io::Result<()> {
        if removed.windows(2).any(|w| w[0] >= w[1])
            || inserted.windows(2).any(|w| w[0] >= w[1])
            || removed.iter().any(|k| inserted.binary_search(k).is_ok())
        {
            return Err(err("invalid sorted delta"));
        }
        let next_count = self
            .root
            .count
            .checked_sub(removed.len() as u64)
            .and_then(|v| v.checked_add(inserted.len() as u64))
            .ok_or_else(|| err("count overflow"))?;
        if removed.is_empty() && inserted.is_empty() {
            return Ok(());
        }
        let mut actions = removed
            .iter()
            .map(|k| Action {
                key: *k,
                present: false,
            })
            .chain(inserted.iter().map(|k| Action {
                key: *k,
                present: true,
            }))
            .collect::<Vec<_>>();
        actions.sort_unstable_by_key(|a| a.key);
        let keys = actions.iter().map(|a| a.key).collect::<Vec<_>>();
        let actual = self.exact_batch_presence(&keys)?;
        if actions
            .iter()
            .zip(&actual)
            .any(|(a, old)| a.present == *old)
        {
            return Err(err("exact live-coordinate transition violated"));
        }
        let previous = self.load_buffer()?;
        let mut pending = Vec::with_capacity(previous.len() + actions.len());
        let (mut i, mut j) = (0usize, 0usize);
        while i < previous.len() || j < actions.len() {
            if j == actions.len() || (i < previous.len() && previous[i].key < actions[j].key) {
                pending.push(previous[i]);
                i += 1;
            } else if i == previous.len() || actions[j].key < previous[i].key {
                pending.push(actions[j]);
                j += 1;
            } else {
                if previous[i].present == actions[j].present {
                    return Err(err("duplicate effective action"));
                }
                i += 1;
                j += 1;
            }
        }
        let mut top = self.root.top;
        while pending.len() > BUFFER_MAX {
            let amount = (pending.len() - BUFFER_MAX)
                .max(FLUSH_BATCH)
                .min(pending.len());
            let flushed = pending.drain(..amount).collect::<Vec<_>>();
            let before = Instant::now();
            let mut nodes = self.push_actions(top, &flushed)?;
            if nodes.is_empty() {
                return Err(err("all nodes removed during hierarchical flush"));
            }
            let mut level = Self::read_node(&mut self.file, nodes[0])?.level;
            while nodes.len() > 1 {
                level += 1;
                nodes = nodes
                    .chunks(INNER_MAX)
                    .map(|children| {
                        Self::append_node(
                            &mut self.file,
                            &Node {
                                buffer: BufferRef::EMPTY,
                                level,
                                keys: Vec::new(),
                                children: children.to_vec(),
                            },
                        )
                    })
                    .collect::<std::io::Result<Vec<_>>>()?;
            }
            top = nodes[0];
            if std::env::var_os("CFMD_RND104_STAGE").is_some() {
                eprintln!(
                    "rnd103_bounded_flush actions={} ms={:.6}",
                    amount,
                    before.elapsed().as_secs_f64() * 1000.0
                );
            }
        }
        let reference = self.append_buffer(&pending)?;
        self.publish_with_buffer(top, next_count, reference, pending)
    }
    fn build_sorted(&mut self, keys: &[Key]) -> std::io::Result<()> {
        if keys.windows(2).any(|x| x[0] >= x[1]) {
            return Err(err("duplicate/unsorted bulk keys"));
        }
        let mut edges = Vec::new();
        for chunk in keys.chunks(LEAF_MAX) {
            edges.push(Self::append_node(
                &mut self.file,
                &Node {
                    buffer: BufferRef::EMPTY,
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
                        &Node {
                            buffer: BufferRef::EMPTY,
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
                return Ok((vec![Self::append_node(&mut self.file, &node)?], true));
            }
            let upper = node.keys.split_off(node.keys.len() / 2);
            let a = Self::append_node(&mut self.file, &node)?;
            let b = Self::append_node(
                &mut self.file,
                &Node {
                    buffer: BufferRef::EMPTY,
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
            return Ok((vec![Self::append_node(&mut self.file, &node)?], true));
        }
        let upper = node.children.split_off(node.children.len() / 2);
        let a = Self::append_node(&mut self.file, &node)?;
        let b = Self::append_node(
            &mut self.file,
            &Node {
                buffer: BufferRef::EMPTY,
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
                &Node {
                    buffer: BufferRef::EMPTY,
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
                            &Node {
                                buffer: BufferRef::EMPTY,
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
                            &Node {
                                buffer: BufferRef::EMPTY,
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
                        &Node {
                            buffer: BufferRef::EMPTY,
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
                        &Node {
                            buffer: BufferRef::EMPTY,
                            level: 0,
                            keys: part.to_vec(),
                            children: Vec::new(),
                        },
                    )
                })
                .collect();
        }
        let mut replacement = Vec::with_capacity(node.children.len());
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
            if ri == rend && ii == iend {
                replacement.push(child);
            } else {
                replacement.extend(self.apply_delta_subtree(
                    child,
                    &removed[ri..rend],
                    &inserted[ii..iend],
                )?);
            }
            ri = rend;
            ii = iend;
        }
        if replacement.is_empty() {
            return Ok(Vec::new());
        }
        replacement
            .chunks(INNER_MAX)
            .map(|part| {
                Self::append_node(
                    &mut self.file,
                    &Node {
                        buffer: BufferRef::EMPTY,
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
        let delta_start = Instant::now();
        let mut nodes = self.apply_delta_subtree(self.root.top, removed, inserted)?;
        if std::env::var_os("CFMD_RND102_STAGE").is_some() {
            eprintln!(
                "rnd102_delta changed_page_build_ms={:.6}",
                delta_start.elapsed().as_secs_f64() * 1000.0
            );
        }
        if nodes.is_empty() {
            nodes.push(Self::append_node(
                &mut self.file,
                &Node {
                    buffer: BufferRef::EMPTY,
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
                        &Node {
                            buffer: BufferRef::EMPTY,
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
        self.publish_with_buffer(top, count, BufferRef::EMPTY, Vec::new())
    }
    fn publish_with_buffer(
        &mut self,
        top: Edge,
        count: u64,
        buffer: BufferRef,
        actions: Vec<Action>,
    ) -> std::io::Result<()> {
        let start = Instant::now();
        self.file.sync_data()?;
        let page_sync_ms = start.elapsed().as_secs_f64() * 1000.0;
        let next_slot = PAGE as u64 - self.root.slot;
        let next = Root {
            sequence: self.root.sequence + 1,
            revision: self.root.revision + 1,
            count,
            top,
            parent: digest(&self.root.encode()),
            slot: next_slot,
            buffer,
        };
        self.file.seek(SeekFrom::Start(next_slot))?;
        self.file.write_all(&next.encode())?;
        let root_write_ms = start.elapsed().as_secs_f64() * 1000.0 - page_sync_ms;
        self.file.sync_data()?;
        if std::env::var_os("CFMD_RND102_STAGE").is_some() {
            eprintln!(
                "rnd102_publication page_sync_ms={:.6} root_write_ms={:.6} root_sync_ms={:.6}",
                page_sync_ms,
                root_write_ms,
                start.elapsed().as_secs_f64() * 1000.0 - page_sync_ms - root_write_ms
            );
        }
        self.root = next;
        self.buffer_cache = Some(actions);
        Ok(())
    }
}
fn run() -> std::io::Result<()> {
    let args: Vec<_> = std::env::args().collect();
    if args.len() < 3 {
        return Err(err(
            "usage: rnd95_cow_page_root <build|probe|insert|orphan> PATH [N|row]",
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
        "buffer_first" => {
            let row: u64 = args
                .get(3)
                .ok_or_else(|| err("missing row"))?
                .parse()
                .map_err(|_| err("invalid row"))?;
            let start = Instant::now();
            let mut tree = Tree::open(path)?;
            let open_ms = start.elapsed().as_secs_f64() * 1000.0;
            let start = Instant::now();
            let found = tree.contains(key(row % 4096, row))?;
            let first_ms = start.elapsed().as_secs_f64() * 1000.0;
            let start = Instant::now();
            let found2 = tree.contains(key(row % 4096, row))?;
            let warm_ms = start.elapsed().as_secs_f64() * 1000.0;
            assert_eq!(found, found2);
            println!(
                "open_ms={open_ms:.6} first_ms={first_ms:.6} warm_ms={warm_ms:.6} found={found} pending={} revision={}",
                tree.root.buffer.count, tree.root.revision
            );
        }
        "buffer_orphan" => {
            let mut tree = Tree::open(path)?;
            let previous = tree.root;
            let key_new = key(99999999, 99999999);
            let _ = tree.append_buffer(&[Action {
                key: key_new,
                present: true,
            }])?;
            tree.file.sync_data()?;
            drop(tree);
            let mut fresh = Tree::open(path)?;
            if fresh.contains(key_new)? || fresh.root.revision != previous.revision {
                return Err(err("unpublished buffer became visible"));
            }
            println!("orphan_ignored=true head={}", fresh.root.revision);
        }
        "buffer_corrupt" => {
            let mut tree = Tree::open(path)?;
            if tree.root.buffer.count == 0 {
                return Err(err("must have pending buffer"));
            }
            let at = tree.root.buffer.offset + 19;
            tree.file.seek(SeekFrom::Start(at))?;
            tree.file.write_all(&[0xa6])?;
            tree.file.sync_data()?;
            drop(tree);
            let mut fresh = Tree::open(path)?;
            if fresh.contains(key(0, 0)).is_ok() {
                return Err(err("corrupted published buffer accepted"));
            }
            println!("corrupted_buffer_rejected_on_first_access=true");
        }
        "hierarchy_stats" => {
            fn walk(
                file: &mut File,
                edge: Edge,
                stats: &mut [(u64, u64); 13],
            ) -> std::io::Result<()> {
                let node = Tree::read_node(file, edge)?;
                if node.level > 0 {
                    let _ = Tree::read_actions(file, node.buffer)?;
                    stats[node.level as usize].0 += u64::from(node.buffer.count != 0);
                    stats[node.level as usize].1 += node.buffer.count as u64;
                    for child in node.children {
                        walk(file, child, stats)?;
                    }
                }
                Ok(())
            }
            let mut tree = Tree::open(path)?;
            let mut stats = [(0u64, 0u64); 13];
            walk(&mut tree.file, tree.root.top, &mut stats)?;
            println!(
                "root_buffer={} root_level={} root_revision={} node_action_stats={stats:?}",
                tree.root.buffer.count,
                Tree::read_node(&mut tree.file, tree.root.top)?.level,
                tree.root.revision
            );
        }
        "segmented_page_corrupt" => {
            let mut tree = Tree::open(path)?;
            let node = Tree::read_node(&mut tree.file, tree.root.top)?;
            if node.level == 0 || node.buffer.count < 400 {
                return Err(err("test requires buffered top internal node"));
            }
            let directory = Tree::read_directory(&mut tree.file, node.buffer)?;
            if directory.len() < 2 {
                return Err(err("test requires two action segments"));
            }
            let first = Tree::read_action_page(&mut tree.file, node.buffer, 0, &directory)?;
            let last_index = directory.len() - 1;
            let last = Tree::read_action_page(&mut tree.file, node.buffer, last_index, &directory)?;
            let root_pending = tree.load_buffer()?.to_vec();
            let independent = first
                .iter()
                .find(|a| {
                    root_pending
                        .binary_search_by_key(&a.key, |v| v.key)
                        .is_err()
                })
                .ok_or_else(|| err("no independent control coordinate"))?
                .key;
            let victim = last
                .iter()
                .find(|a| {
                    root_pending
                        .binary_search_by_key(&a.key, |v| v.key)
                        .is_err()
                })
                .ok_or_else(|| err("no unshadowed victim coordinate"))?
                .key;
            let expected = tree.contains(independent)?;
            let expected_victim = tree.contains(victim)?;
            if independent == victim {
                return Err(err("same proof segment for control and victim"));
            }
            let at = node.buffer.offset + last_index as u64 * PAGE as u64 + 16 + 24;
            tree.file.seek(SeekFrom::Start(at))?;
            tree.file.write_all(&[0x7f])?;
            tree.file.sync_data()?;
            drop(tree);
            let mut reopened = Tree::open(path)?;
            if reopened.contains(independent)? != expected {
                return Err(err("unrelated authenticated segment changed"));
            }
            if reopened.contains(victim).is_ok() {
                return Err(err("corrupt dependent action segment accepted"));
            }
            println!(
                "page_local_proof=true independent_ok=true victim_detected=true prior_victim={expected_victim} segments={}",
                directory.len()
            );
        }
        "audit_segments" => {
            fn check(file: &mut File, edge: Edge, stats: &mut (u64, u64)) -> std::io::Result<()> {
                let node = Tree::read_node(file, edge)?;
                stats.0 += 1;
                if node.level > 0 {
                    let actions = Tree::read_actions(file, node.buffer)?;
                    stats.1 += actions.len() as u64;
                    for child in node.children {
                        check(file, child, stats)?;
                    }
                }
                Ok(())
            }
            let mut tree = Tree::open(path)?;
            let root_actions = tree.load_buffer()?.len();
            let mut stats = (0u64, 0u64);
            check(&mut tree.file, tree.root.top, &mut stats)?;
            println!(
                "full_action_audit=true nodes={} node_actions={} root_actions={root_actions}",
                stats.0, stats.1
            );
        }
        "node_buffer_corrupt" => {
            let mut tree = Tree::open(path)?;
            let top = Tree::read_node(&mut tree.file, tree.root.top)?;
            if top.level == 0 || top.buffer.count == 0 {
                return Err(err(
                    "test requires an internal node buffer after range flush",
                ));
            }
            let pending = Tree::read_actions(&mut tree.file, top.buffer)?;
            let victim = pending[0].key;
            if tree.root.buffer.count > 0
                && tree
                    .load_buffer()?
                    .binary_search_by_key(&victim, |a| a.key)
                    .is_ok()
            {
                return Err(err("victim shadowed by root pending actions"));
            }
            let before = tree.contains(victim)?;
            tree.file.seek(SeekFrom::Start(top.buffer.offset + 16))?;
            tree.file.write_all(&[victim[0] ^ 0x80])?;
            tree.file.sync_data()?;
            drop(tree);
            let mut reopened = Tree::open(path)?;
            if reopened.contains(victim).is_ok() {
                return Err(err(
                    "corrupted internal buffered coordinate silently served",
                ));
            }
            println!("node_buffer_digest_rejected=true old_presence={before}");
        }
        "hierarchical_toggle" => {
            let mut tree = Tree::open(path)?;
            let top = Tree::read_node(&mut tree.file, tree.root.top)?;
            if top.level == 0 || top.buffer.count == 0 {
                return Err(err("requires flushed node buffer"));
            }
            let pending = Tree::read_actions(&mut tree.file, top.buffer)?;
            let k = pending[0].key;
            let existed = tree.contains(k)?;
            let count = tree.root.count;
            if existed {
                tree.buffered_delta(&[k], &[])?;
            } else {
                tree.buffered_delta(&[], &[k])?;
            }
            if tree.contains(k)? == existed {
                return Err(err("nested action toggle ineffective"));
            }
            if existed {
                tree.buffered_delta(&[], &[k])?;
            } else {
                tree.buffered_delta(&[k], &[])?;
            }
            drop(tree);
            let mut fresh = Tree::open(path)?;
            if fresh.contains(k)? != existed || fresh.root.count != count {
                return Err(err("hierarchical inverse after reopen failed"));
            }
            println!(
                "hierarchical_inverse_exact=true count={count} revision={}",
                fresh.root.revision
            );
        }
        "buffer_snapshot" => {
            let mut previous = Tree::open(path)?;
            let old = previous.root.revision;
            let target = key(0, 0);
            if !previous.contains(target)? {
                return Err(err("snapshot base precondition"));
            }
            let mut writer = Tree::open(path)?;
            writer.buffered_delta(&[target], &[])?;
            if writer.contains(target)? {
                return Err(err("writer still sees deleted key"));
            }
            if !previous.contains(target)? || previous.root.revision != old {
                return Err(err("pinned old root changed"));
            }
            drop(writer);
            let mut fresh = Tree::open(path)?;
            if fresh.contains(target)? {
                return Err(err("reopened newer root missing deletion"));
            }
            println!(
                "pinned_snapshot_preserved=true old={} new={}",
                old, fresh.root.revision
            );
        }
        "buffer_toggle" => {
            let mut tree = Tree::open(path)?;
            let before = tree.root.count;
            let target = key(0, 0);
            tree.buffered_delta(&[target], &[])?;
            if tree.contains(target)? {
                return Err(err("toggle deletion failed"));
            }
            tree.buffered_delta(&[], &[target])?;
            if !tree.contains(target)? || tree.root.count != before || tree.root.buffer.count != 0 {
                return Err(err("inverse composition failed"));
            }
            drop(tree);
            let mut fresh = Tree::open(path)?;
            if !fresh.contains(target)? || fresh.root.buffer.count != 0 {
                return Err(err("inverse proof failed after reopen"));
            }
            println!("inverse_composition_exact=true pending=0");
        }
        "buffer_scatter" | "buffer_local" => {
            let count: u64 = args
                .get(3)
                .ok_or_else(|| err("missing count"))?
                .parse()
                .map_err(|_| err("invalid count"))?;
            let n: u64 = args
                .get(4)
                .ok_or_else(|| err("missing N"))?
                .parse()
                .map_err(|_| err("invalid N"))?;
            if count == 0 || count > n || (args[1] == "buffer_local" && count > (n + 4095) / 4096) {
                return Err(err("invalid count"));
            }
            let local = args[1] == "buffer_local";
            let mut removed = (0..count)
                .map(|i| {
                    if local {
                        key(0, 4096 * i)
                    } else {
                        key(i % 4096, i)
                    }
                })
                .collect::<Vec<_>>();
            removed.sort_unstable();
            let mut inserted = (0..count)
                .map(|i| {
                    if local {
                        key(0, 4096 * (n + 4096 + i))
                    } else {
                        key((n + i) % 4096, n + i)
                    }
                })
                .collect::<Vec<_>>();
            inserted.sort_unstable();
            let mut tree = Tree::open(path)?;
            let old_size = tree.file.metadata()?.len();
            let now = Instant::now();
            tree.buffered_delta(&removed, &inserted)?;
            let ms = now.elapsed().as_secs_f64() * 1000.0;
            drop(tree);
            let now = Instant::now();
            let mut tree = Tree::open(path)?;
            let open_ms = now.elapsed().as_secs_f64() * 1000.0;
            let now = Instant::now();
            for k in &removed {
                if tree.contains(*k)? {
                    return Err(err("buffered delete not published"));
                }
            }
            for k in &inserted {
                if !tree.contains(*k)? {
                    return Err(err("buffered insert not published"));
                }
            }
            println!(
                "pattern={} buffered_ms={ms:.5} open_ms={open_ms:.5} verified_ms={:.5} n={n} changes={count} appended_bytes={} pending={} revision={}",
                if local { "local" } else { "scatter" },
                now.elapsed().as_secs_f64() * 1000.0,
                tree.file.metadata()?.len() - old_size,
                tree.root.buffer.count,
                tree.root.revision
            );
        }
        "buffer_stress" | "cow_stress" => {
            let steps: u64 = args
                .get(3)
                .ok_or_else(|| err("missing steps"))?
                .parse()
                .map_err(|_| err("invalid steps"))?;
            let n: u64 = args
                .get(4)
                .ok_or_else(|| err("missing N"))?
                .parse()
                .map_err(|_| err("invalid N"))?;
            let batch: u64 = args
                .get(5)
                .ok_or_else(|| err("missing batch"))?
                .parse()
                .map_err(|_| err("invalid batch"))?;
            if steps.checked_mul(batch).is_none_or(|v| v > n) || batch == 0 {
                return Err(err("invalid stress range"));
            }
            let mut tree = Tree::open(path)?;
            let begin = Instant::now();
            let old_size = tree.file.metadata()?.len();
            let mut spike = 0.0f64;
            for step in 0..steps {
                let mut removed = (step * batch..(step + 1) * batch)
                    .map(|i| key(i % 4096, i))
                    .collect::<Vec<_>>();
                removed.sort_unstable();
                let mut inserted = (step * batch..(step + 1) * batch)
                    .map(|i| key((n + i) % 4096, n + i))
                    .collect::<Vec<_>>();
                inserted.sort_unstable();
                let t = Instant::now();
                if args[1] == "cow_stress" {
                    tree.apply_delta_atomic(&removed, &inserted)?
                } else {
                    tree.buffered_delta(&removed, &inserted)?
                };
                spike = spike.max(t.elapsed().as_secs_f64() * 1000.0);
            }
            let total_ms = begin.elapsed().as_secs_f64() * 1000.0;
            let added = tree.file.metadata()?.len() - old_size;
            drop(tree);
            let mut tree = Tree::open(path)?;
            for i in 0..steps * batch {
                if tree.contains(key(i % 4096, i))? || !tree.contains(key((n + i) % 4096, n + i))? {
                    return Err(err("stress exact reopen mismatch"));
                }
            }
            println!(
                "variant={} stress_steps={steps} batch={batch} total_ms={total_ms:.5} max_commit_ms={spike:.5} appended_bytes={added} pending={} revision={}",
                args[1], tree.root.buffer.count, tree.root.revision
            );
        }
        "delta_local" => {
            let count: u64 = args
                .get(3)
                .ok_or_else(|| err("missing count"))?
                .parse()
                .map_err(|_| err("invalid count"))?;
            let n: u64 = args
                .get(4)
                .ok_or_else(|| err("missing N"))?
                .parse()
                .map_err(|_| err("invalid N"))?;
            if count == 0 || count > (n + 4095) / 4096 {
                return Err(err("out of range local count"));
            }
            let mut removed = (0..count).map(|i| key(0, 4096 * i)).collect::<Vec<_>>();
            removed.sort_unstable();
            let mut inserted = (0..count)
                .map(|i| key(0, 4096 * (n + 4096 + i)))
                .collect::<Vec<_>>();
            inserted.sort_unstable();
            let mut tree = Tree::open(path)?;
            let old_size = tree.file.metadata()?.len();
            let now = Instant::now();
            tree.apply_delta_atomic(&removed, &inserted)?;
            let ms = now.elapsed().as_secs_f64() * 1000.0;
            drop(tree);
            let mut tree = Tree::open(path)?;
            for k in &removed {
                if tree.contains(*k)? {
                    return Err(err("local delete not published"));
                }
            }
            for k in &inserted {
                if !tree.contains(*k)? {
                    return Err(err("local insert not published"));
                }
            }
            println!(
                "pattern=local ms={ms:.5} n={n} changes={count} appended_bytes={} revision={}",
                tree.file.metadata()?.len() - old_size,
                tree.root.revision
            );
        }
        "delta_scatter" => {
            let count: u64 = args
                .get(3)
                .ok_or_else(|| err("missing count"))?
                .parse()
                .map_err(|_| err("invalid count"))?;
            let n: u64 = args
                .get(4)
                .ok_or_else(|| err("missing N"))?
                .parse()
                .map_err(|_| err("invalid N"))?;
            if count == 0 || count > n {
                return Err(err("invalid count"));
            }
            let mut removed = (0..count).map(|i| key(i % 4096, i)).collect::<Vec<_>>();
            removed.sort_unstable();
            let mut inserted = (n..n + count).map(|i| key(i % 4096, i)).collect::<Vec<_>>();
            inserted.sort_unstable();
            let mut tree = Tree::open(path)?;
            let old_size = tree.file.metadata()?.len();
            let now = Instant::now();
            tree.apply_delta_atomic(&removed, &inserted)?;
            let ms = now.elapsed().as_secs_f64() * 1000.0;
            drop(tree);
            let mut tree = Tree::open(path)?;
            for k in &removed {
                if tree.contains(*k)? {
                    return Err(err("scatter delete not published"));
                }
            }
            for k in &inserted {
                if !tree.contains(*k)? {
                    return Err(err("scatter insert not published"));
                }
            }
            println!(
                "pattern=scatter ms={ms:.5} n={n} changes={count} appended_bytes={} revision={}",
                tree.file.metadata()?.len() - old_size,
                tree.root.revision
            );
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
        eprintln!("rnd95 ERROR: {e}");
        std::process::exit(1);
    }
}
