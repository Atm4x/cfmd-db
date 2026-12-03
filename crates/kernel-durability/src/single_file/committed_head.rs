use kernel_types::RevisionId;
use sha2::{Digest, Sha256};

use crate::runtime::DurabilityError;

const MAGIC: [u8; 8] = *b"CFHEAD01";
const DOMAIN: &[u8] = b"CFMD/single-file-committed-head/v1";
const HEAD_LEN: usize = 208;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SingleFileCommittedHead {
    pub checkpoint_revision: RevisionId,
    pub head_revision: RevisionId,
    pub causal_floor: RevisionId,
    pub next_wal_lsn: u64,
    pub schema_root_digest: [u8; 32],
    pub physical_root_digest: [u8; 32],
    pub history_root_digest: [u8; 32],
    pub receipt_root_digest: [u8; 32],
}

impl SingleFileCommittedHead {
    fn validate(&self) -> Result<(), DurabilityError> {
        if self.checkpoint_revision.raw() == 0
            || self.head_revision < self.checkpoint_revision
            || self.causal_floor > self.head_revision
            || self.next_wal_lsn == 0
            || [
                self.schema_root_digest,
                self.physical_root_digest,
                self.history_root_digest,
                self.receipt_root_digest,
            ]
            .iter()
            .any(|digest| digest.iter().all(|byte| *byte == 0))
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "committed-head coordinates are incomplete or inconsistent",
            });
        }
        Ok(())
    }

    pub fn encode(self) -> Result<[u8; HEAD_LEN], DurabilityError> {
        self.validate()?;
        let mut out = [0_u8; HEAD_LEN];
        out[..8].copy_from_slice(&MAGIC);
        out[8..10].copy_from_slice(&1_u16.to_le_bytes());
        out[16..24].copy_from_slice(&self.checkpoint_revision.raw().to_le_bytes());
        out[24..32].copy_from_slice(&self.head_revision.raw().to_le_bytes());
        out[32..40].copy_from_slice(&self.causal_floor.raw().to_le_bytes());
        out[40..48].copy_from_slice(&self.next_wal_lsn.to_le_bytes());
        out[48..80].copy_from_slice(&self.schema_root_digest);
        out[80..112].copy_from_slice(&self.physical_root_digest);
        out[112..144].copy_from_slice(&self.history_root_digest);
        out[144..176].copy_from_slice(&self.receipt_root_digest);
        let mut hasher = Sha256::new();
        hasher.update(DOMAIN);
        hasher.update(&out[..176]);
        out[176..208].copy_from_slice(&hasher.finalize());
        Ok(out)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, DurabilityError> {
        if bytes.len() != HEAD_LEN
            || bytes[..8] != MAGIC
            || bytes[8..10] != 1_u16.to_le_bytes()
            || bytes[10..16] != [0; 6]
        {
            return Err(DurabilityError::Corruption {
                offset: 0,
                reason: "committed-head descriptor has invalid canonical header",
            });
        }
        let mut hasher = Sha256::new();
        hasher.update(DOMAIN);
        hasher.update(&bytes[..176]);
        if hasher.finalize().as_slice() != &bytes[176..208] {
            return Err(DurabilityError::Corruption {
                offset: 0,
                reason: "committed-head descriptor digest mismatch",
            });
        }
        let u64_at = |a: usize| {
            u64::from_le_bytes(bytes[a..a + 8].try_into().expect("validated fixed length"))
        };
        let digest_at =
            |a: usize| -> [u8; 32] { bytes[a..a + 32].try_into().expect("validated fixed length") };
        let value = Self {
            checkpoint_revision: RevisionId::new(u64_at(16)),
            head_revision: RevisionId::new(u64_at(24)),
            causal_floor: RevisionId::new(u64_at(32)),
            next_wal_lsn: u64_at(40),
            schema_root_digest: digest_at(48),
            physical_root_digest: digest_at(80),
            history_root_digest: digest_at(112),
            receipt_root_digest: digest_at(144),
        };
        value.validate().map_err(|_| DurabilityError::Corruption {
            offset: 0,
            reason: "committed-head coordinates are incomplete or inconsistent",
        })?;
        Ok(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> SingleFileCommittedHead {
        SingleFileCommittedHead {
            checkpoint_revision: RevisionId::new(1),
            head_revision: RevisionId::new(21),
            causal_floor: RevisionId::new(1),
            next_wal_lsn: 41,
            schema_root_digest: [1; 32],
            physical_root_digest: [2; 32],
            history_root_digest: [3; 32],
            receipt_root_digest: [4; 32],
        }
    }

    #[test]
    fn exact_canonical_committed_head_roundtrip_and_corruption() {
        let head = example();
        let bytes = head.encode().unwrap();
        assert_eq!(SingleFileCommittedHead::decode(&bytes).unwrap(), head);
        let mut corrupt = bytes;
        corrupt[100] ^= 0x40;
        assert!(SingleFileCommittedHead::decode(&corrupt).is_err());
        assert!(SingleFileCommittedHead::decode(&bytes[..200]).is_err());
        let mut noncanonical = bytes;
        noncanonical[10] = 1;
        assert!(SingleFileCommittedHead::decode(&noncanonical).is_err());
    }

    #[test]
    fn no_incomplete_or_inverted_authority_can_be_published() {
        let mut head = example();
        head.physical_root_digest = [0; 32];
        assert!(head.encode().is_err());
        head = example();
        head.head_revision = RevisionId::new(0);
        assert!(head.encode().is_err());
        head = example();
        head.next_wal_lsn = 0;
        assert!(head.encode().is_err());
    }
}
