//! Research authority: one authenticated root and exact, buffered coordinate page updates.
//! This is not yet wired into the public CFMD runtime.
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::time::Instant;

type Digest32 = [u8; 32];
type Key = [u8; 24];
const PAGE: usize = 4096;
const LEAF_CAPACITY: usize = (PAGE - 16) / 24;
const MAX_DEPTH: usize = 128;
const FANOUT: usize = 4;
const DIR_BYTES: usize = 256;
const MAGIC: &[u8; 8] = b"CRND101A";
fn err(s: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, s)
}
fn hash(bytes: &[u8]) -> Digest32 {
    Sha256::digest(bytes).into()
}
fn coordinate(relation: u64, value: u64, occurrence: u64) -> Key {
    let mut key = [0u8; 24];
    key[..8].copy_from_slice(&relation.to_be_bytes());
    key[8..16].copy_from_slice(&value.to_be_bytes());
    key[16..].copy_from_slice(&occurrence.to_be_bytes());
    key
}
fn partition(h: &Digest32, depth: usize) -> u8 {
    let mut result = 0;
    for n in 0..2 {
        let bit = depth * 2 + n;
        let b = if bit < 256 {
            (h[bit / 8] >> (7 - (bit % 8))) & 1
        } else {
            0
        };
        result = (result << 1) | b;
    }
    result
}
#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct Pointer {
    offset: u64,
    digest: Digest32,
}
#[derive(Clone)]
struct Change {
    key: Key,
    digest: Digest32,
    present: bool,
}
#[derive(Clone)]
enum Node {
    Leaf(Vec<Key>),
    Branch([Pointer; FANOUT]),
}
impl Node {
    fn encode(&self) -> io::Result<Vec<u8>> {
        let mut raw = [0; PAGE];
        raw[..4].copy_from_slice(b"BPG1");
        match self {
            Self::Leaf(keys) => {
                if keys.len() > LEAF_CAPACITY || keys.windows(2).any(|w| w[0] >= w[1]) {
                    return Err(err("noncanonical leaf"));
                }
                raw[4] = 0;
                raw[6..8].copy_from_slice(&(keys.len() as u16).to_le_bytes());
                for (i, key) in keys.iter().enumerate() {
                    raw[16 + i * 24..16 + (i + 1) * 24].copy_from_slice(key);
                }
            }
            Self::Branch(entries) => {
                raw[4] = 1;
                for (i, pointer) in entries.iter().enumerate() {
                    let at = 16 + i * 40;
                    raw[at..at + 8].copy_from_slice(&pointer.offset.to_le_bytes());
                    raw[at + 8..at + 40].copy_from_slice(&pointer.digest);
                }
            }
        }
        Ok(if matches!(self, Self::Branch(_)) {
            raw[..DIR_BYTES].to_vec()
        } else {
            raw.to_vec()
        })
    }
    fn decode(raw: &[u8]) -> io::Result<Self> {
        if &raw[..4] != b"BPG1" || raw[5] != 0 || raw[8..16] != [0; 8] {
            return Err(err("bad page magic/header"));
        }
        if raw.len() != if raw[4] == 0 { PAGE } else { DIR_BYTES } {
            return Err(err("incorrect page length"));
        }
        match raw[4] {
            0 => {
                let n = u16::from_le_bytes(raw[6..8].try_into().unwrap()) as usize;
                if n > LEAF_CAPACITY || raw[16 + n * 24..].iter().any(|x| *x != 0) {
                    return Err(err("bad leaf bounds"));
                }
                let mut keys = Vec::with_capacity(n);
                for i in 0..n {
                    keys.push(raw[16 + i * 24..16 + (i + 1) * 24].try_into().unwrap());
                }
                if keys.windows(2).any(|w| w[0] >= w[1]) {
                    return Err(err("duplicate leaf keys"));
                }
                Ok(Self::Leaf(keys))
            }
            1 => {
                if raw[6..8] != [0; 2] || raw[16 + FANOUT * 40..].iter().any(|x| *x != 0) {
                    return Err(err("noncanonical branch"));
                }
                let mut children = [Pointer::default(); FANOUT];
                for (i, child) in children.iter_mut().enumerate() {
                    let at = 16 + i * 40;
                    child.offset = u64::from_le_bytes(raw[at..at + 8].try_into().unwrap());
                    child.digest.copy_from_slice(&raw[at + 8..at + 40]);
                    if (child.offset == 0) != (child.digest == [0; 32])
                        || (child.offset != 0
                            && (!child.offset.is_multiple_of(DIR_BYTES as u64)
                                || child.offset < 8192))
                    {
                        return Err(err("invalid branch link"));
                    }
                }
                Ok(Self::Branch(children))
            }
            _ => Err(err("invalid node kind")),
        }
    }
}
#[derive(Clone, Copy)]
struct Root {
    sequence: u64,
    revision: u64,
    count: u64,
    page: Pointer,
    parent: Digest32,
    slot: u64,
}
impl Root {
    fn encode(&self) -> [u8; PAGE] {
        let mut raw = [0; PAGE];
        raw[..8].copy_from_slice(MAGIC);
        raw[8..16].copy_from_slice(&self.sequence.to_le_bytes());
        raw[16..24].copy_from_slice(&self.revision.to_le_bytes());
        raw[24..32].copy_from_slice(&self.count.to_le_bytes());
        raw[32..40].copy_from_slice(&self.page.offset.to_le_bytes());
        raw[40..72].copy_from_slice(&self.page.digest);
        raw[72..104].copy_from_slice(&self.parent);
        let digest = hash(&raw[..104]);
        raw[104..136].copy_from_slice(&digest);
        raw
    }
    fn decode(raw: &[u8; PAGE], slot: u64) -> io::Result<Self> {
        if &raw[..8] != MAGIC
            || raw[104..136] != hash(&raw[..104])
            || raw[136..].iter().any(|b| *b != 0)
        {
            return Err(err("invalid root checksum"));
        }
        let u = |at| u64::from_le_bytes(raw[at..at + 8].try_into().unwrap());
        let mut digest = [0; 32];
        digest.copy_from_slice(&raw[40..72]);
        let mut parent = [0; 32];
        parent.copy_from_slice(&raw[72..104]);
        let root = Self {
            sequence: u(8),
            revision: u(16),
            count: u(24),
            page: Pointer {
                offset: u(32),
                digest,
            },
            parent,
            slot,
        };
        if root.sequence == 0
            || root.revision == 0
            || root.page.offset < 8192
            || !root.page.offset.is_multiple_of(DIR_BYTES as u64)
            || root.page.digest == [0; 32]
        {
            return Err(err("invalid root identity"));
        }
        Ok(root)
    }
}
struct Tree {
    file: File,
    root: Root,
}
impl Tree {
    fn write_node(file: &mut File, node: &Node) -> io::Result<Pointer> {
        let bytes = node.encode()?;
        let offset = file.seek(SeekFrom::End(0))?;
        if !offset.is_multiple_of(DIR_BYTES as u64) {
            return Err(err("unaligned append"));
        }
        file.write_all(&bytes)?;
        Ok(Pointer {
            offset,
            digest: hash(&bytes),
        })
    }
    fn read_node(&mut self, p: Pointer) -> io::Result<Node> {
        if p.offset < 8192 || !p.offset.is_multiple_of(DIR_BYTES as u64) {
            return Err(err("invalid page offset"));
        }
        self.file.seek(SeekFrom::Start(p.offset))?;
        let mut raw = vec![0; DIR_BYTES];
        self.file.read_exact(&mut raw)?;
        if raw.get(4) == Some(&0) {
            raw.resize(PAGE, 0);
            self.file.read_exact(&mut raw[DIR_BYTES..])?;
        }
        if hash(&raw) != p.digest {
            return Err(err("page digest mismatch"));
        }
        Node::decode(&raw)
    }
    fn create(path: &Path) -> io::Result<Self> {
        let mut file = OpenOptions::new()
            .create_new(true)
            .read(true)
            .write(true)
            .open(path)?;
        file.set_len(8192)?;
        let ptr = Self::write_node(&mut file, &Node::Leaf(Vec::new()))?;
        let root = Root {
            sequence: 1,
            revision: 1,
            count: 0,
            page: ptr,
            parent: [0; 32],
            slot: 0,
        };
        file.seek(SeekFrom::Start(0))?;
        file.write_all(&root.encode())?;
        file.sync_data()?;
        Ok(Self { file, root })
    }
    fn open(path: &Path) -> io::Result<Self> {
        let mut file = OpenOptions::new().read(true).write(true).open(path)?;
        let mut roots = Vec::new();
        for slot in [0, PAGE as u64] {
            let mut raw = [0; PAGE];
            file.seek(SeekFrom::Start(slot))?;
            file.read_exact(&mut raw)?;
            if raw.iter().all(|b| *b == 0) {
                continue;
            }
            let r = Root::decode(&raw, slot)?;
            roots.push((r, hash(&raw)));
        }
        roots.sort_by_key(|(r, _)| r.sequence);
        if roots.len() == 2 {
            let (old, oldhash) = roots[0];
            let (latest, _) = roots[1];
            if latest.sequence != old.sequence + 1
                || latest.revision != old.revision + 1
                || latest.parent != oldhash
            {
                return Err(err("root chain mismatch"));
            }
        }
        let root = roots
            .last()
            .ok_or_else(|| err("missing authenticated root"))?
            .0;
        let mut tree = Self { file, root };
        tree.read_node(root.page)?;
        Ok(tree)
    }
    fn contains(&mut self, key: Key) -> io::Result<bool> {
        let h = hash(&key);
        let mut p = self.root.page;
        let mut depth = 0;
        loop {
            match self.read_node(p)? {
                Node::Leaf(keys) => return Ok(keys.binary_search(&key).is_ok()),
                Node::Branch(children) => {
                    if depth >= MAX_DEPTH {
                        return Err(err("excessive trie depth"));
                    }
                    let c = children[partition(&h, depth) as usize];
                    if c.offset == 0 {
                        return Ok(false);
                    }
                    p = c;
                    depth += 1;
                }
            }
        }
    }
    fn store_keys(&mut self, keys: &[Key], depth: usize) -> io::Result<Pointer> {
        if keys.len() <= LEAF_CAPACITY {
            return Self::write_node(&mut self.file, &Node::Leaf(keys.to_vec()));
        }
        if depth >= MAX_DEPTH {
            return Err(err(
                "hash path exhausted: exact-key collision must be stored in overflow pages",
            ));
        }
        let mut groups: [Vec<Key>; FANOUT] = std::array::from_fn(|_| Vec::new());
        for k in keys {
            groups[partition(&hash(k), depth) as usize].push(*k);
        }
        let mut children = [Pointer::default(); FANOUT];
        for (i, group) in groups.into_iter().enumerate() {
            if !group.is_empty() {
                children[i] = self.store_keys(&group, depth + 1)?;
            }
        }
        Self::write_node(&mut self.file, &Node::Branch(children))
    }
    fn change_node(
        &mut self,
        p: Pointer,
        depth: usize,
        changes: &[Change],
    ) -> io::Result<(Pointer, i64)> {
        if changes.is_empty() {
            return Ok((p, 0));
        }
        if p.offset == 0 {
            let mut sorted = BTreeMap::new();
            for c in changes {
                sorted.insert(c.key, c.present);
            }
            let keys: Vec<Key> = sorted
                .into_iter()
                .filter_map(|(k, v)| v.then_some(k))
                .collect();
            if keys.is_empty() {
                return Ok((p, 0));
            }
            return Ok((self.store_keys(&keys, depth)?, keys.len() as i64));
        }
        match self.read_node(p)? {
            Node::Leaf(keys) => {
                let previous = keys.len();
                let mut next: BTreeSet<Key> = keys.into_iter().collect();
                let mut mutated = false;
                for c in changes {
                    mutated |= if c.present {
                        next.insert(c.key)
                    } else {
                        next.remove(&c.key)
                    };
                }
                if !mutated {
                    return Ok((p, 0));
                }
                let delta = next.len() as i64 - previous as i64;
                let keys: Vec<Key> = next.into_iter().collect();
                Ok((self.store_keys(&keys, depth)?, delta))
            }
            Node::Branch(mut children) => {
                if depth >= MAX_DEPTH {
                    return Err(err("overdeep branch"));
                }
                let mut bins: [Vec<Change>; FANOUT] = std::array::from_fn(|_| Vec::new());
                for c in changes {
                    bins[partition(&c.digest, depth) as usize].push(c.clone());
                }
                let mut delta = 0;
                let mut mutated = false;
                for (i, group) in bins.iter().enumerate() {
                    if group.is_empty() {
                        continue;
                    }
                    let (new, change) = self.change_node(children[i], depth + 1, group)?;
                    if new != children[i] {
                        mutated = true;
                    }
                    children[i] = new;
                    delta += change;
                }
                if !mutated {
                    return Ok((p, 0));
                }
                Ok((
                    Self::write_node(&mut self.file, &Node::Branch(children))?,
                    delta,
                ))
            }
        }
    }
    fn transact(&mut self, ops: &[(Key, bool)]) -> io::Result<u64> {
        let mut distinct = BTreeMap::new();
        for &(key, present) in ops {
            distinct.insert(key, present);
        }
        let changes: Vec<Change> = distinct
            .into_iter()
            .map(|(key, present)| Change {
                key,
                digest: hash(&key),
                present,
            })
            .collect();
        let (page, delta) = self.change_node(self.root.page, 0, &changes)?;
        let count = self
            .root
            .count
            .checked_add_signed(delta)
            .ok_or_else(|| err("counter underflow/overflow"))?;
        let next = Root {
            sequence: self.root.sequence + 1,
            revision: self.root.revision + 1,
            count,
            page,
            parent: hash(&self.root.encode()),
            slot: if self.root.slot == 0 { PAGE as u64 } else { 0 },
        };
        self.file.seek(SeekFrom::Start(next.slot))?;
        self.file.write_all(&next.encode())?;
        self.file.sync_data()?;
        self.root = next;
        Ok(count)
    }
}
fn main() -> io::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).is_some_and(|a| a == "probe") {
        let path = args.get(2).ok_or_else(|| err("probe requires file path"))?;
        let t = Instant::now();
        let mut tree = Tree::open(Path::new(path))?;
        let open_ms = t.elapsed().as_secs_f64() * 1000.0;
        let count = tree.root.count;
        let t = Instant::now();
        let actual = tree.contains(coordinate(1, tree.root.count + 99, tree.root.count + 100))?;
        println!(
            "fresh_open_ms={open_ms:.6} first_point_ms={:.6} first_exists={} revision={} count={count}",
            t.elapsed().as_secs_f64() * 1000.0,
            actual,
            tree.root.revision
        );
        return Ok(());
    }
    let base = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "/tmp/cfmd-rnd101.bin".into());
    let n = std::env::args()
        .nth(2)
        .and_then(|x| x.parse::<u64>().ok())
        .unwrap_or(100_000);
    let _ = std::fs::remove_file(&base);
    let t = Instant::now();
    let mut tree = Tree::create(Path::new(&base))?;
    let initial: Vec<(Key, bool)> = (0..n).map(|x| (coordinate(1, x, x + 1), true)).collect();
    tree.transact(&initial)?;
    println!(
        "create_n={n} seconds={:.5} bytes={}",
        t.elapsed().as_secs_f64(),
        tree.file.metadata()?.len()
    );
    drop(tree);
    let t = Instant::now();
    let mut tree = Tree::open(Path::new(&base))?;
    let open_ms = t.elapsed().as_secs_f64() * 1000.0;
    let t = Instant::now();
    for i in 0..1000 {
        if !tree.contains(coordinate(1, i * (n / 1000), i * (n / 1000) + 1))? {
            return Err(err("missing committed coordinate"));
        }
    }
    let query_ms = t.elapsed().as_secs_f64() * 1000.0;
    let t = Instant::now();
    let updates: Vec<(Key, bool)> = (0..100)
        .flat_map(|x| {
            [
                (coordinate(1, x, x + 1), false),
                (coordinate(1, n + x, n + x + 1), true),
            ]
        })
        .collect();
    let bytes = tree.file.metadata()?.len();
    tree.transact(&updates)?;
    let update_ms = t.elapsed().as_secs_f64() * 1000.0;
    let written = tree.file.metadata()?.len() - bytes;
    drop(tree);
    let t = Instant::now();
    let mut tree = Tree::open(Path::new(&base))?;
    let reopen_ms = t.elapsed().as_secs_f64() * 1000.0;
    for x in 0..100 {
        if tree.contains(coordinate(1, x, x + 1))?
            || !tree.contains(coordinate(1, n + x, n + x + 1))?
        {
            return Err(err("update/reopen result mismatch"));
        }
    }
    println!(
        "open_ms={open_ms:.4} point_1000_ms={query_ms:.4} update_100_plus_100_ms={update_ms:.4} appended_bytes={written} reopen_ms={reopen_ms:.4} final_revision={}",
        tree.root.revision
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    fn path(tag: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("cfmd-rnd101-{}-{}.bin", std::process::id(), tag))
    }
    #[test]
    fn exact_mixed_transactions_and_reopen_match_reference() {
        let path = path("mixed");
        let _ = std::fs::remove_file(&path);
        let mut tree = Tree::create(&path).unwrap();
        let mut reference = BTreeSet::new();
        for round in 0..12u64 {
            let mut mutations = Vec::new();
            for index in 0..100u64 {
                let value = (index * 73 + round * 97) % 801;
                let key = coordinate(11, value, value * 3 + 5);
                let present = (round + index) % 3 != 0;
                mutations.push((key, present));
                if present {
                    reference.insert(key);
                } else {
                    reference.remove(&key);
                }
            }
            let count = tree.transact(&mutations).unwrap();
            assert_eq!(count as usize, reference.len());
            drop(tree);
            tree = Tree::open(&path).unwrap();
            for value in 0..801u64 {
                let key = coordinate(11, value, value * 3 + 5);
                assert_eq!(
                    tree.contains(key).unwrap(),
                    reference.contains(&key),
                    "round={round} value={value}"
                );
            }
        }
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn corrupted_latest_root_is_rejected_not_rolled_back() {
        let path = path("rollback");
        let _ = std::fs::remove_file(&path);
        let mut tree = Tree::create(&path).unwrap();
        tree.transact(&[(coordinate(1, 5, 1), true)]).unwrap();
        let slot = tree.root.slot;
        tree.file.seek(SeekFrom::Start(slot + 16)).unwrap();
        tree.file.write_all(&[0xff]).unwrap();
        tree.file.sync_data().unwrap();
        drop(tree);
        assert!(Tree::open(&path).is_err());
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn unreachable_pages_are_not_published() {
        let path = path("orphan");
        let _ = std::fs::remove_file(&path);
        let mut tree = Tree::create(&path).unwrap();
        let coord = coordinate(2, 99, 17);
        tree.transact(&[(coord, true)]).unwrap();
        let revision = tree.root.revision;
        Tree::write_node(&mut tree.file, &Node::Leaf(vec![coordinate(2, 100, 18)])).unwrap();
        tree.file.sync_data().unwrap();
        drop(tree);
        let mut recovered = Tree::open(&path).unwrap();
        assert_eq!(recovered.root.revision, revision);
        assert!(recovered.contains(coord).unwrap());
        assert!(!recovered.contains(coordinate(2, 100, 18)).unwrap());
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn corrupted_referenced_page_fails_on_read() {
        let path = path("page-corruption");
        let _ = std::fs::remove_file(&path);
        let mut tree = Tree::create(&path).unwrap();
        let coord = coordinate(3, 1000, 3);
        tree.transact(&[(coord, true)]).unwrap();
        let at = tree.root.page.offset;
        tree.file.seek(SeekFrom::Start(at + 20)).unwrap();
        tree.file.write_all(&[0x17]).unwrap();
        tree.file.sync_data().unwrap();
        drop(tree);
        assert!(Tree::open(&path).is_err());
        std::fs::remove_file(path).unwrap();
    }
}
