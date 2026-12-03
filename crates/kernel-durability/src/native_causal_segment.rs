use std::collections::BTreeSet;
use std::fs::{self, File, OpenOptions};
use std::io::{BufReader, Read, Write};
use std::path::Path;

use kernel_change::RevisionEffectId;
use kernel_types::RevisionId;
use sha2::{Digest, Sha256};

use crate::binary_codec::Cursor;
use crate::domain::DurableRevisionEffectRecord;
use crate::native_causal_codec::{decode_effect, encode_effect};
use crate::runtime::DurabilityError;

const MAGIC: [u8; 4] = *b"CFNC";
const VERSION: u16 = 2;
const HEADER_LEN: usize = 32;
const MAX_EFFECTS: usize = 1_000_000;
const MAX_EFFECT_BYTES: usize = 64 * 1024 * 1024;
const DOMAIN: &[u8] = b"CFMD-NATIVE-CAUSAL-GENERATION-v2\0";

fn invalid(reason: &'static str) -> DurabilityError {
    DurabilityError::Protocol { offset: 0, reason }
}

fn genesis(header: &[u8; HEADER_LEN]) -> [u8; 32] {
    let mut digest = Sha256::new();
    digest.update(DOMAIN);
    digest.update(header);
    digest.finalize().into()
}

fn next_root(previous: &[u8; 32], len: u32, payload: &[u8]) -> [u8; 32] {
    let mut digest = Sha256::new();
    digest.update(DOMAIN);
    digest.update(previous);
    digest.update(len.to_le_bytes());
    digest.update(payload);
    digest.finalize().into()
}

fn header(
    generation: u64,
    base: RevisionId,
    effects: usize,
) -> Result<[u8; HEADER_LEN], DurabilityError> {
    if generation == 0 || effects > MAX_EFFECTS {
        return Err(invalid(
            "native causal generation identity or effect count is invalid",
        ));
    }
    let mut bytes = [0u8; HEADER_LEN];
    bytes[0..4].copy_from_slice(&MAGIC);
    bytes[4..6].copy_from_slice(&VERSION.to_le_bytes());
    bytes[8..16].copy_from_slice(&generation.to_le_bytes());
    bytes[16..24].copy_from_slice(&base.raw().to_le_bytes());
    bytes[24..32].copy_from_slice(&(effects as u64).to_le_bytes());
    Ok(bytes)
}

fn validate_order(
    effect: &DurableRevisionEffectRecord,
    head: &mut RevisionId,
    seen: &mut BTreeSet<RevisionEffectId>,
) -> Result<(), DurabilityError> {
    effect.validate_identity().map_err(invalid)?;
    if effect.source_revision != *head || !seen.insert(effect.id) {
        return Err(invalid(
            "native causal segment has a noncontiguous or duplicate committed effect",
        ));
    }
    *head = effect.target_revision;
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SealedNativeCausalGeneration {
    pub(crate) generation: u64,
    pub(crate) base_revision: RevisionId,
    pub(crate) head: RevisionId,
    pub(crate) root: [u8; 32],
    pub(crate) effects: Vec<DurableRevisionEffectRecord>,
}

pub(crate) fn write_sealed(
    path: &Path,
    generation: u64,
    base: RevisionId,
    effects: &[DurableRevisionEffectRecord],
) -> Result<[u8; 32], DurabilityError> {
    let header = header(generation, base, effects.len())?;
    let mut head = base;
    let mut seen = BTreeSet::new();
    for effect in effects {
        validate_order(effect, &mut head, &mut seen)?;
    }
    let parent = path
        .parent()
        .ok_or_else(|| invalid("native causal segment path has no parent"))?;
    let parent_meta = fs::symlink_metadata(parent)?;
    if !parent_meta.is_dir() || parent_meta.file_type().is_symlink() {
        return Err(invalid(
            "native causal segment publisher requires a real directory",
        ));
    }
    let mut nonce = [0u8; 16];
    getrandom::fill(&mut nonce)
        .map_err(|_| invalid("native causal segment staging entropy is unavailable"))?;
    let staging = parent.join(format!(
        ".cfmd-native-causal-{}.pending",
        nonce
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    ));
    let result = (|| {
        let mut encoded = Vec::new();
        let mut root = genesis(&header);
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&staging)?;
        file.write_all(&header)?;
        for effect in effects {
            encoded.clear();
            encode_effect(&mut encoded, effect)
                .map_err(|_| invalid("native causal effect encoding failed"))?;
            if encoded.is_empty() || encoded.len() > MAX_EFFECT_BYTES {
                return Err(invalid(
                    "native causal effect exceeds maximum encoded length",
                ));
            }
            let len = u32::try_from(encoded.len())
                .map_err(|_| invalid("native causal effect length overflow"))?;
            root = next_root(&root, len, &encoded);
            file.write_all(&len.to_le_bytes())?;
            file.write_all(&encoded)?;
            file.write_all(&root)?;
        }
        file.write_all(&root)?;
        file.sync_all()?;
        drop(file);
        fs::hard_link(&staging, path)?;
        File::open(parent)?.sync_all()?;
        Ok::<[u8; 32], DurabilityError>(root)
    })();
    let _ = fs::remove_file(&staging);
    if result.is_ok() {
        File::open(parent)?.sync_all()?;
    }
    result
}

pub(crate) fn read_sealed(path: &Path) -> Result<SealedNativeCausalGeneration, DurabilityError> {
    let mut file = BufReader::new(File::open(path)?);
    let mut header = [0u8; HEADER_LEN];
    file.read_exact(&mut header)?;
    if header[0..4] != MAGIC
        || u16::from_le_bytes([header[4], header[5]]) != VERSION
        || header[6..8] != [0, 0]
    {
        return Err(invalid("native causal segment header is invalid"));
    }
    let generation = u64::from_le_bytes(header[8..16].try_into().unwrap());
    let base_revision = RevisionId::new(u64::from_le_bytes(header[16..24].try_into().unwrap()));
    let count = usize::try_from(u64::from_le_bytes(header[24..32].try_into().unwrap()))
        .map_err(|_| invalid("native causal segment count exceeds address space"))?;
    if generation == 0 || count > MAX_EFFECTS {
        return Err(invalid(
            "native causal segment count or generation is invalid",
        ));
    }
    let mut root = genesis(&header);
    let mut head = base_revision;
    let mut seen = BTreeSet::new();
    let mut effects = Vec::new();
    for _ in 0..count {
        let mut len = [0u8; 4];
        file.read_exact(&mut len)?;
        let len = u32::from_le_bytes(len);
        if len == 0 || len as usize > MAX_EFFECT_BYTES {
            return Err(invalid("native causal effect length is invalid"));
        }
        let mut payload = vec![0u8; len as usize];
        file.read_exact(&mut payload)?;
        let mut expected = [0u8; 32];
        file.read_exact(&mut expected)?;
        root = next_root(&root, len, &payload);
        if expected != root {
            return Err(invalid(
                "native causal segment chained effect digest mismatch",
            ));
        }
        let mut cursor = Cursor::new(&payload);
        let effect = decode_effect(&mut cursor).map_err(invalid)?;
        cursor.finish().map_err(invalid)?;
        validate_order(&effect, &mut head, &mut seen)?;
        effects.push(effect);
    }
    let mut sealed = [0u8; 32];
    file.read_exact(&mut sealed)?;
    if sealed != root {
        return Err(invalid("native causal segment final digest mismatch"));
    }
    let mut extra = [0u8; 1];
    if file.read(&mut extra)? != 0 {
        return Err(invalid("native causal segment has trailing bytes"));
    }
    Ok(SealedNativeCausalGeneration {
        generation,
        base_revision,
        head,
        root,
        effects,
    })
}

pub(crate) fn read_bound_to_issuer(
    path: &Path,
    expected_generation: u64,
    expected_base: RevisionId,
    expected_root: [u8; 32],
    established_prerequisites: &BTreeSet<RevisionEffectId>,
) -> Result<SealedNativeCausalGeneration, DurabilityError> {
    let segment = read_sealed(path)?;
    if segment.generation != expected_generation
        || segment.base_revision != expected_base
        || segment.root != expected_root
    {
        return Err(invalid(
            "native causal segment does not match expected external generation issuer",
        ));
    }
    let mut established = established_prerequisites.clone();
    for effect in &segment.effects {
        if !effect.prerequisites.is_subset(&established) {
            return Err(invalid("native causal effect has an unissued prerequisite"));
        }
        established.insert(effect.id);
    }
    Ok(segment)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{
        DurableRelationAuthorization, DurableRelationMutation, DurableRevisionChange,
        DurableTransactionIntent, IdempotencyEpoch,
    };
    use kernel_model::Value;
    use kernel_types::SemanticId;
    use kernel_types::{ClientTransactionId, SchemaRevisionId, SemanticEnvId, SemanticRevision};
    use std::fs;

    fn effect(source: u64, target: u64, id: u128) -> DurableRevisionEffectRecord {
        let semantic_revision =
            SemanticRevision::new(SchemaRevisionId::new(1), SemanticEnvId::new(1));
        let mutation = DurableRelationMutation {
            relation: SemanticId::new(7),
            inserted: vec![vec![Value::I64(target as i64)]],
            removed: Vec::new(),
            object_field_writes: Vec::new(),
            authorization: DurableRelationAuthorization::default(),
        };
        DurableRevisionEffectRecord {
            atomic_group1213: None,
            id: RevisionEffectId(id),
            prerequisites: BTreeSet::new(),
            transaction_epoch: IdempotencyEpoch::ZERO,
            transaction_id: ClientTransactionId::new(id),
            intent: DurableTransactionIntent::RelationData {
                source_revision: RevisionId::new(source),
                target_revision: RevisionId::new(target),
                semantic_revision,
                relation_mutations: vec![mutation.clone()].into(),
                client_guard_digest: None,
                causal_observations: Vec::new(),
                causal_observation_groups: Vec::new(),
                relational_causal_observations: Vec::new(),
                semantic_modules: Vec::new(),
                retention805: None,
            },
            change: DurableRevisionChange::RelationData {
                semantic_revision,
                relation_mutations: vec![mutation],
                carrier_effect: None,
            },
            source_revision: RevisionId::new(source),
            target_revision: RevisionId::new(target),
        }
    }

    fn scratch() -> std::path::PathBuf {
        let mut nonce = [0u8; 16];
        getrandom::fill(&mut nonce).unwrap();
        std::env::temp_dir().join(format!(
            "cfmd-native-causal-{}",
            nonce.iter().map(|b| format!("{b:02x}")).collect::<String>()
        ))
    }

    #[test]
    fn native_generation_roundtrips_causal_effects_without_wal_frames() {
        let path = scratch();
        let effects = vec![effect(10, 11, 1), effect(11, 12, 2)];
        let issued_root = write_sealed(&path, 9, RevisionId::new(10), &effects).unwrap();
        let bytes = fs::read(&path).unwrap();
        assert_eq!(&bytes[..4], b"CFNC");
        assert!(!bytes.windows(4).any(|bytes| bytes == b"CFMW"));
        let decoded = read_sealed(&path).unwrap();
        assert_eq!(decoded.effects, effects);
        assert_eq!(decoded.head, RevisionId::new(12));
        assert_eq!(decoded.root, issued_root);
        let admitted =
            read_bound_to_issuer(&path, 9, RevisionId::new(10), issued_root, &BTreeSet::new())
                .unwrap();
        assert_eq!(admitted.head, decoded.head);
        assert!(
            read_bound_to_issuer(&path, 9, RevisionId::new(10), [0u8; 32], &BTreeSet::new(),)
                .is_err()
        );
        assert!(
            read_bound_to_issuer(
                &path,
                10,
                RevisionId::new(10),
                issued_root,
                &BTreeSet::new(),
            )
            .is_err()
        );
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn native_generation_requires_external_causal_predecessor_authority() {
        let path = scratch();
        let mut first = effect(10, 11, 1);
        first.prerequisites.insert(RevisionEffectId(345));
        let root = write_sealed(&path, 9, RevisionId::new(10), &[first]).unwrap();
        assert!(
            read_bound_to_issuer(&path, 9, RevisionId::new(10), root, &BTreeSet::new(),).is_err()
        );
        assert!(
            read_bound_to_issuer(
                &path,
                9,
                RevisionId::new(10),
                root,
                &BTreeSet::from([RevisionEffectId(345)]),
            )
            .is_ok()
        );
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn native_generation_does_not_overwrite_an_issued_source() {
        let path = scratch();
        let initial = vec![effect(10, 11, 1)];
        let first = write_sealed(&path, 9, RevisionId::new(10), &initial).unwrap();
        let bytes = fs::read(&path).unwrap();
        assert!(write_sealed(&path, 10, RevisionId::new(10), &initial).is_err());
        assert_eq!(bytes, fs::read(&path).unwrap());
        assert_eq!(first, read_sealed(&path).unwrap().root);
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn native_generation_rejects_tamper_truncation_and_duplicate_effects() {
        let path = scratch();
        let effects = vec![effect(10, 11, 1), effect(11, 12, 2)];
        write_sealed(&path, 9, RevisionId::new(10), &effects).unwrap();
        let original = fs::read(&path).unwrap();
        let mut mutated = original.clone();
        mutated[HEADER_LEN + 8] ^= 0x20;
        fs::write(&path, &mutated).unwrap();
        assert!(read_sealed(&path).is_err());
        fs::write(&path, &original[..original.len() - 1]).unwrap();
        assert!(read_sealed(&path).is_err());
        fs::write(&path, [original.as_slice(), b"extra"].concat()).unwrap();
        assert!(read_sealed(&path).is_err());
        fs::remove_file(&path).unwrap();
        let duplicate = vec![effect(10, 11, 1), effect(11, 12, 1)];
        assert!(write_sealed(&path, 9, RevisionId::new(10), &duplicate).is_err());
        assert!(!path.exists());
    }
}
