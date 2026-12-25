use kernel_auth::{KeyId, SignedTrustRotation, TrustRootSet};

use super::codec::{decode_peer_auth_policy, encode_peer_auth_policy};
use super::historical_trust::HistoricalTrustTransition860;
use super::{ReplicationPeerAuthPolicy, protocol};
use crate::binary_codec::Cursor;
use crate::runtime::DurabilityError;

const MAX_TRUST_KEYS: usize = 4096;

/// The roots in this frame are a journal CLAIM. Only comparison with an
/// independently supplied root set makes them a verifier's trust anchor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoricalTrustAnchor861 {
    pub roots: Vec<[u8; 32]>,
    pub policy: ReplicationPeerAuthPolicy,
}

impl HistoricalTrustAnchor861 {
    pub(crate) fn root_set(&self) -> Result<TrustRootSet, DurabilityError> {
        TrustRootSet::bootstrap(self.policy.trust_epoch, &self.roots)
            .map_err(|_| protocol("journal trust anchor contains invalid roots"))
    }
}

fn take_array<const N: usize>(cursor: &mut Cursor<'_>) -> Result<[u8; N], &'static str> {
    cursor
        .take(N)?
        .try_into()
        .map_err(|_| "trust journal array length invalid")
}

fn encode_keys(out: &mut Vec<u8>, keys: &[[u8; 32]]) -> Result<(), DurabilityError> {
    if keys.is_empty() || keys.len() > MAX_TRUST_KEYS {
        return Err(protocol("trust history key-set size invalid"));
    }
    out.extend_from_slice(
        &u32::try_from(keys.len())
            .map_err(|_| protocol("too many trust roots"))?
            .to_le_bytes(),
    );
    for key in keys {
        out.extend_from_slice(key);
    }
    Ok(())
}
fn decode_keys(cursor: &mut Cursor<'_>) -> Result<Vec<[u8; 32]>, &'static str> {
    let count = cursor.len()?;
    if count == 0 || count > MAX_TRUST_KEYS {
        return Err("trust journal key-set size invalid");
    }
    let mut keys = Vec::with_capacity(count);
    for _ in 0..count {
        keys.push(take_array::<32>(cursor)?);
    }
    Ok(keys)
}

pub(crate) fn encode_trust_anchor861(
    anchor: &HistoricalTrustAnchor861,
) -> Result<Vec<u8>, DurabilityError> {
    anchor.root_set()?;
    let policy = encode_peer_auth_policy(&anchor.policy)?;
    let mut out = Vec::new();
    encode_keys(&mut out, &anchor.roots)?;
    out.extend_from_slice(
        &u32::try_from(policy.len())
            .map_err(|_| protocol("trust policy too large"))?
            .to_le_bytes(),
    );
    out.extend_from_slice(&policy);
    Ok(out)
}

pub(crate) fn decode_trust_anchor861(
    bytes: &[u8],
) -> Result<HistoricalTrustAnchor861, &'static str> {
    let mut cursor = Cursor::new(bytes);
    let roots = decode_keys(&mut cursor)?;
    let policy_len = cursor.len()?;
    let policy = decode_peer_auth_policy(cursor.take(policy_len)?)?;
    cursor.finish()?;
    let anchor = HistoricalTrustAnchor861 { roots, policy };
    anchor
        .root_set()
        .map_err(|_| "trust journal anchor invalid")?;
    Ok(anchor)
}

pub(crate) fn encode_trust_transition861(
    t: &HistoricalTrustTransition860,
) -> Result<Vec<u8>, DurabilityError> {
    let mut out = Vec::new();
    out.extend_from_slice(&t.rotation.current_epoch.to_le_bytes());
    out.extend_from_slice(&t.rotation.next_epoch.to_le_bytes());
    encode_keys(&mut out, &t.rotation.next_verifying_keys)?;
    out.extend_from_slice(&t.rotation.signer.0);
    out.extend_from_slice(&t.rotation.signature);
    let policy = encode_peer_auth_policy(&t.policy)?;
    out.extend_from_slice(
        &u32::try_from(policy.len())
            .map_err(|_| protocol("historical policy too large"))?
            .to_le_bytes(),
    );
    out.extend_from_slice(&policy);
    out.extend_from_slice(&t.previous_signer.0);
    out.extend_from_slice(&t.previous_signature);
    out.extend_from_slice(&t.next_signer.0);
    out.extend_from_slice(&t.next_signature);
    Ok(out)
}

pub(crate) fn decode_trust_transition861(
    bytes: &[u8],
) -> Result<HistoricalTrustTransition860, &'static str> {
    let mut c = Cursor::new(bytes);
    let current_epoch = c.u64()?;
    let next_epoch = c.u64()?;
    let next_verifying_keys = decode_keys(&mut c)?;
    let signer = KeyId(take_array::<32>(&mut c)?);
    let signature = take_array::<64>(&mut c)?;
    let policy_len = c.len()?;
    let policy = decode_peer_auth_policy(c.take(policy_len)?)?;
    let previous_signer = KeyId(take_array::<32>(&mut c)?);
    let previous_signature = take_array::<64>(&mut c)?;
    let next_signer = KeyId(take_array::<32>(&mut c)?);
    let next_signature = take_array::<64>(&mut c)?;
    c.finish()?;
    Ok(HistoricalTrustTransition860 {
        rotation: SignedTrustRotation {
            current_epoch,
            next_epoch,
            next_verifying_keys,
            signer,
            signature,
        },
        policy,
        previous_signer,
        previous_signature,
        next_signer,
        next_signature,
    })
}
