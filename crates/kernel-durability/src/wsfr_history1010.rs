//! Ordered binary Merkle frontier over prior canonical witness images. The
//! current image is not its own leaf; its successor commits it, avoiding a
//! circular image/root digest. Every full subtree is content-addressed.
use crate::DurabilityError;
use kernel_auth::sha256;

pub(crate) type HistoryHash = [u8; 32];
pub(crate) const MAX_HISTORY_BYTES: usize = 8 + 64 * 32;
pub(crate) const MAX_PROOF_HASHES: usize = 128;

fn invalid(reason: &'static str) -> DurabilityError {
    DurabilityError::Protocol { offset: 0, reason }
}

pub(crate) fn image_leaf(image: &[u8]) -> HistoryHash {
    let mut input = b"CFMD/WSFR/HISTORY/1010/IMAGE\0".to_vec();
    input.extend_from_slice(&sha256(image).0);
    sha256(&input).0
}

pub(crate) fn parent(left: HistoryHash, right: HistoryHash) -> HistoryHash {
    let mut input = b"CFMD/WSFR/HISTORY/1010/NODE\0".to_vec();
    input.extend_from_slice(&left);
    input.extend_from_slice(&right);
    sha256(&input).0
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct History1010 {
    count: u64,
    peaks: [HistoryHash; 64],
}

impl Default for History1010 {
    fn default() -> Self {
        Self {
            count: 0,
            peaks: [[0; 32]; 64],
        }
    }
}

pub(crate) struct HistoryNode1010 {
    pub(crate) hash: HistoryHash,
    pub(crate) left: HistoryHash,
    pub(crate) right: HistoryHash,
}

impl History1010 {
    pub(crate) fn count(&self) -> u64 {
        self.count
    }

    pub(crate) fn encode(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.count.to_le_bytes());
        for height in 0..64 {
            if self.count & (1_u64 << height) != 0 {
                out.extend_from_slice(&self.peaks[height]);
            }
        }
    }

    pub(crate) fn decode(bytes: &[u8]) -> Result<Self, DurabilityError> {
        if bytes.len() < 8 {
            return Err(invalid("WSFR history frontier truncated"));
        }
        let count = u64::from_le_bytes(bytes[..8].try_into().unwrap());
        if bytes.len() != 8 + count.count_ones() as usize * 32 {
            return Err(invalid("WSFR history frontier noncanonical length"));
        }
        let mut frontier = Self {
            count,
            ..Self::default()
        };
        let mut offset = 8;
        for height in 0..64 {
            if count & (1_u64 << height) != 0 {
                let hash = bytes[offset..offset + 32].try_into().unwrap();
                if hash == [0; 32] {
                    return Err(invalid("WSFR history empty occupied peak"));
                }
                frontier.peaks[height] = hash;
                offset += 32;
            }
        }
        Ok(frontier)
    }

    /// Append a complete aligned subtree, returning exactly the new internal
    /// nodes. Reject overflow before changing any peak.
    fn append_block(
        &mut self,
        height: usize,
        hash: HistoryHash,
    ) -> Result<Vec<HistoryNode1010>, DurabilityError> {
        let size = 1_u64
            .checked_shl(height as u32)
            .ok_or_else(|| invalid("WSFR history subtree height invalid"))?;
        let next = self
            .count
            .checked_add(size)
            .ok_or_else(|| invalid("WSFR history exhausted"))?;
        if self.count & (size - 1) != 0 || hash == [0; 32] {
            return Err(invalid("WSFR history unaligned or empty subtree"));
        }
        let mut nodes = Vec::new();
        let mut h = height;
        let mut right = hash;
        while self.count & (1_u64 << h) != 0 {
            let left = self.peaks[h];
            let hash = parent(left, right);
            nodes.push(HistoryNode1010 { hash, left, right });
            self.peaks[h] = [0; 32];
            right = hash;
            h += 1;
        }
        self.peaks[h] = right;
        self.count = next;
        Ok(nodes)
    }

    pub(crate) fn append_image(
        &mut self,
        image: &[u8],
    ) -> Result<Vec<HistoryNode1010>, DurabilityError> {
        self.append_block(0, image_leaf(image))
    }

    /// Canonical aligned cover of [start, self.count). Only one peak can
    /// straddle start; recursively split that peak, not the complete history.
    pub(crate) fn prove_suffix(
        &self,
        start: u64,
        mut read: impl FnMut(HistoryHash) -> Result<(HistoryHash, HistoryHash), DurabilityError>,
    ) -> Result<Vec<HistoryHash>, DurabilityError> {
        if start > self.count {
            return Err(invalid("WSFR history proof starts ahead of head"));
        }
        fn visit(
            hash: HistoryHash,
            height: usize,
            base: u64,
            start: u64,
            proof: &mut Vec<HistoryHash>,
            read: &mut impl FnMut(HistoryHash) -> Result<(HistoryHash, HistoryHash), DurabilityError>,
        ) -> Result<(), DurabilityError> {
            if base >= start {
                proof.push(hash);
                return Ok(());
            }
            if base + (1_u64 << height) <= start {
                return Ok(());
            }
            if height == 0 {
                return Err(invalid("WSFR history invalid leaf range"));
            }
            let (left, right) = read(hash)?;
            if left == [0; 32] || right == [0; 32] || parent(left, right) != hash {
                return Err(invalid("WSFR history node content mismatch"));
            }
            visit(left, height - 1, base, start, proof, read)?;
            visit(
                right,
                height - 1,
                base + (1_u64 << (height - 1)),
                start,
                proof,
                read,
            )
        }
        let mut base = 0_u64;
        let mut proof = Vec::new();
        for height in (0..64).rev() {
            if self.count & (1_u64 << height) != 0 {
                visit(
                    self.peaks[height],
                    height,
                    base,
                    start,
                    &mut proof,
                    &mut read,
                )?;
                base += 1_u64 << height;
            }
        }
        if proof.len() > MAX_PROOF_HASHES {
            return Err(invalid("WSFR history proof exceeds hard bound"));
        }
        Ok(proof)
    }

    /// The first missing leaf is the exact local image, not a server-chosen
    /// hash. Append the rest using the unique aligned suffix decomposition.
    pub(crate) fn verify_extension(
        &self,
        local_image: &[u8],
        remote: &Self,
        proof: &[HistoryHash],
    ) -> Result<(), DurabilityError> {
        if self.count >= remote.count || proof.len() > MAX_PROOF_HASHES {
            return Err(invalid(
                "WSFR history extension requires a strictly newer checkpoint",
            ));
        }
        let mut candidate = self.clone();
        candidate.append_image(local_image)?;
        let mut index = 0;
        while candidate.count < remote.count {
            let remaining = remote.count - candidate.count;
            let max_height = 63 - remaining.leading_zeros() as usize;
            let height = max_height.min(candidate.count.trailing_zeros() as usize);
            let hash = *proof
                .get(index)
                .ok_or_else(|| invalid("WSFR history proof truncated"))?;
            candidate.append_block(height, hash)?;
            index += 1;
        }
        if index != proof.len() || candidate != *remote {
            return Err(invalid(
                "WSFR exact checkpoint is not an ancestor of current history",
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn cont1010_frontier_suffix_every_prefix_and_fork() {
        let mut history = History1010::default();
        let mut prefixes = vec![history.clone()];
        let mut nodes = BTreeMap::new();
        for i in 0..257_u64 {
            for node in history.append_image(&i.to_le_bytes()).unwrap() {
                nodes.insert(node.hash, (node.left, node.right));
            }
            prefixes.push(history.clone());
            let mut encoded = Vec::new();
            history.encode(&mut encoded);
            assert_eq!(History1010::decode(&encoded).unwrap(), history);
        }
        let mut checked = 0;
        for end in 1..=257 {
            for start in 0..end {
                let mut reads = 0;
                let proof = prefixes[end]
                    .prove_suffix((start + 1) as u64, |hash| {
                        reads += 1;
                        nodes
                            .get(&hash)
                            .copied()
                            .ok_or_else(|| invalid("missing node"))
                    })
                    .unwrap();
                assert!(reads <= 64 && proof.len() <= MAX_PROOF_HASHES);
                let old = (start as u64).to_le_bytes();
                prefixes[start]
                    .verify_extension(&old, &prefixes[end], &proof)
                    .unwrap();
                assert!(
                    prefixes[start]
                        .verify_extension(b"same-projection fork", &prefixes[end], &proof)
                        .is_err()
                );
                let mut extra = proof.clone();
                extra.push([1; 32]);
                assert!(
                    prefixes[start]
                        .verify_extension(&old, &prefixes[end], &extra)
                        .is_err()
                );
                if !proof.is_empty() {
                    let mut bad = proof.clone();
                    bad[0][0] ^= 1;
                    assert!(
                        prefixes[start]
                            .verify_extension(&old, &prefixes[end], &bad)
                            .is_err()
                    );
                    assert!(
                        prefixes[start]
                            .verify_extension(&old, &prefixes[end], &proof[..proof.len() - 1])
                            .is_err()
                    );
                }
                checked += 1;
            }
        }
        assert_eq!(checked, 33153);
        eprintln!(
            "CONT1010 {checked} exact prefix proofs plus fork, trailing, truncation and corrupted node checks"
        );
    }

    #[test]
    fn cont1010_frontier_overflow_noncanonical_and_missing_nodes() {
        let mut bytes = u64::MAX.to_le_bytes().to_vec();
        bytes.extend_from_slice(&[1; 64 * 32]);
        let mut full = History1010::decode(&bytes).unwrap();
        let old = full.clone();
        assert!(full.append_image(b"overflow").is_err());
        assert_eq!(full, old);
        bytes[8] = 0;
        bytes[8..40].fill(0);
        assert!(History1010::decode(&bytes).is_err());
        assert!(History1010::decode(&[0; 9]).is_err());
        let mut history = History1010::default();
        for i in 0..8_u64 {
            history.append_image(&i.to_le_bytes()).unwrap();
        }
        assert!(
            history
                .prove_suffix(3, |_| Err(invalid("missing node")))
                .is_err()
        );
        assert!(history.prove_suffix(3, |_| Ok(([1; 32], [2; 32]))).is_err());
        assert!(history.prove_suffix(9, |_| unreachable!()).is_err());
    }
}
