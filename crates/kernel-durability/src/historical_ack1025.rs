//! Exact source-side Historical ACK admission material. The independent lane
//! pins the original resource and signed cut. Its receiver key attests that the
//! native issuer and local Carrier were checked while their locks were held.
//! The serializer verifies the canonical material, not the physical disk.
use crate::domain::{DurableRevisionChange, DurableRevisionEffectRecord};
use crate::store::owner_resource1011::{resource1011, target_source_commitment1013};
use crate::{
    DurabilityError, ReplicationHistoricalOwnerAck923, ReplicationPeerAuthPolicy,
    ReplicationPeerEvidence, ReplicationSourceIssue834, ReplicationTransportPayload,
    SignedReplicationPeerEvidence, SignedReplicationTransportFrame, TransportLanePins1014,
};
use kernel_auth::{Sha256Digest, TrustRootSet, sha256};
use kernel_change::RevisionEffectId;
use kernel_types::RevisionId;
use std::path::Path;

fn invalid(reason: &'static str) -> DurabilityError {
    DurabilityError::Protocol { offset: 0, reason }
}

/// Administrator pin for one original native source cut and physical directory.
/// Domain-separated from target rosters; not a global resource registry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TransportHistoricalSourcePin1025 {
    resource: [u8; 32],
    source: [u8; 32],
    birth: Sha256Digest,
}
impl TransportHistoricalSourcePin1025 {
    /// Trusted provisioning verifies the original signed source issue and pins
    /// its exact proof digest, not a caller-provided digest of an alleged birth.
    pub fn for_signed_source(
        path: &Path,
        policy: &ReplicationPeerAuthPolicy,
        trust: &TrustRootSet,
        signed: &SignedReplicationPeerEvidence,
    ) -> Result<Self, DurabilityError> {
        let ReplicationPeerEvidence::SourceIssue(issue) = &signed.evidence else {
            return Err(invalid("historical lane requires original signed source"));
        };
        if signed.trust_epoch != policy.trust_epoch
            || trust.epoch() != policy.trust_epoch
            || policy.peer_keys.get(&issue.origin) != Some(&signed.signer)
        {
            return Err(invalid(
                "historical lane source signer/epoch differs from pinned policy",
            ));
        }
        let message = crate::replication_peer_evidence_signing_message(
            policy.cluster,
            signed.trust_epoch,
            signed.signer,
            &signed.evidence,
        )?;
        trust
            .verify_message(signed.signer, &message, &signed.signature)
            .map_err(|_| invalid("historical lane original source signature"))?;
        let birth = crate::replication::codec::signed_peer_evidence_proof_digest(signed)?;
        Self::from_native_cut(path, issue, birth)
    }
    pub(crate) fn from_native_cut(
        path: &Path,
        issue: &ReplicationSourceIssue834,
        birth: Sha256Digest,
    ) -> Result<Self, DurabilityError> {
        if !path.is_dir() {
            return Err(invalid("historical source requires native directory"));
        }
        Ok(Self {
            resource: resource1011(path)?,
            source: target_source_commitment1013(issue),
            birth,
        })
    }
    pub fn commitment(&self) -> [u8; 32] {
        sha256(
            &[
                b"CFMD/TRANSPORT-HISTORICAL-SOURCE/1025/V1\0".as_slice(),
                &self.resource,
                &self.source,
                &self.birth.0,
            ]
            .concat(),
        )
        .0
    }
    pub(crate) fn verify_lane(&self, pins: &TransportLanePins1014) -> Result<(), DurabilityError> {
        if self.resource == [0; 32]
            || self.source == [0; 32]
            || self.birth.0 == [0; 32]
            || self.commitment() != pins.target_roster_commitment1019
        {
            return Err(invalid(
                "historical ACK source resource/cut not independently pinned",
            ));
        }
        Ok(())
    }
}

pub(crate) fn historical_peer1025(
    signed: &SignedReplicationTransportFrame,
) -> Result<
    (
        &SignedReplicationPeerEvidence,
        &ReplicationHistoricalOwnerAck923,
    ),
    DurabilityError,
> {
    match &signed.frame.payload {
        ReplicationTransportPayload::PeerEvidence(peer) => match &peer.evidence {
            ReplicationPeerEvidence::HistoricalOwnerAck923(ack) => Ok((peer, ack)),
            _ => Err(invalid("historical ACK evidence type required")),
        },
        _ => Err(invalid("historical ACK peer frame required")),
    }
}

pub(crate) fn validate_carrier1025(
    ack: &ReplicationHistoricalOwnerAck923,
    record: &DurableRevisionEffectRecord,
) -> Result<(), DurabilityError> {
    let DurableRevisionChange::RelationData {
        carrier_effect: Some(carrier),
        ..
    } = &record.change
    else {
        return Err(invalid("historical ACK names non-Carrier owner"));
    };
    record.validate_identity().map_err(invalid)?;
    if record.id != ack.effect
        || record.source_revision != ack.source_revision
        || record.target_revision != ack.target_revision
        || carrier
            .inverse_requirements640()
            .map_err(|_| invalid("historical ACK invalid original inverse"))?
            .is_empty()
    {
        return Err(invalid("historical ACK lacks exact local inverse"));
    }
    Ok(())
}

/// Shared exact digest of the already authenticated source/install receipts.
pub(crate) fn transfer_digest1025(
    source: Sha256Digest,
    installer: Sha256Digest,
    effect: RevisionEffectId,
    from: RevisionId,
    to: RevisionId,
) -> Sha256Digest {
    let mut message = Vec::with_capacity(96);
    message.extend_from_slice(&source.0);
    message.extend_from_slice(&installer.0);
    message.extend_from_slice(&effect.0.to_le_bytes());
    message.extend_from_slice(&from.raw().to_le_bytes());
    message.extend_from_slice(&to.raw().to_le_bytes());
    sha256(&message)
}

/// Constructed only inside durability after a successful native preflight.
/// Wire bytes are retained in both independent TEV9 and local joint records.
pub(crate) struct HistoricalAckProjection1025(Vec<u8>);
impl HistoricalAckProjection1025 {
    pub(crate) fn new(
        pin: TransportHistoricalSourcePin1025,
        ack: &ReplicationHistoricalOwnerAck923,
        installed: &SignedReplicationPeerEvidence,
        record: &DurableRevisionEffectRecord,
        pins: &TransportLanePins1014,
    ) -> Result<Self, DurabilityError> {
        pin.verify_lane(pins)?;
        validate_carrier1025(ack, record)?;
        let mut bytes = b"HAP5".to_vec();
        bytes.extend_from_slice(&pin.resource);
        bytes.extend_from_slice(&pin.source);
        bytes.extend_from_slice(&pin.birth.0);
        let installed = crate::replication::codec::encode_signed_peer_evidence(installed)?;
        let len = u32::try_from(installed.len()).map_err(|_| DurabilityError::PayloadTooLarge)?;
        bytes.extend_from_slice(&len.to_le_bytes());
        bytes.extend_from_slice(&installed);
        crate::native_causal_codec::encode_effect(&mut bytes, record)?;
        Self::verify(&bytes, ack, pins)?;
        Ok(Self(bytes))
    }
    pub(crate) fn bytes(&self) -> &[u8] {
        &self.0
    }
    pub(crate) fn verify(
        bytes: &[u8],
        ack: &ReplicationHistoricalOwnerAck923,
        pins: &TransportLanePins1014,
    ) -> Result<Sha256Digest, DurabilityError> {
        if bytes.len() <= 104
            || bytes.len() > crate::transport_sequence1014::MAX_ACK_EVIDENCE1025
            || &bytes[..4] != b"HAP5"
        {
            return Err(invalid(
                "historical ACK retained projection shape or budget",
            ));
        }
        let birth = Sha256Digest(bytes[68..100].try_into().unwrap());
        let pin = TransportHistoricalSourcePin1025 {
            resource: bytes[4..36].try_into().unwrap(),
            source: bytes[36..68].try_into().unwrap(),
            birth,
        };
        pin.verify_lane(pins)?;
        if pin.source != target_source_commitment1013(&ack.source) || birth.0 == [0; 32] {
            return Err(invalid("historical ACK projection source/birth mismatch"));
        }
        let install_len = u32::from_le_bytes(bytes[100..104].try_into().unwrap()) as usize;
        // InstalledSource is fixed-size. Bound before parsing arbitrary evidence.
        if install_len == 0 || install_len > 1024 || bytes.len() <= 104 + install_len {
            return Err(invalid("historical ACK installed-source projection shape"));
        }
        let install_bytes = &bytes[104..104 + install_len];
        let signed = crate::replication::codec::decode_signed_peer_evidence(install_bytes)
            .map_err(invalid)?;
        let ReplicationPeerEvidence::InstalledSource(installed) = &signed.evidence else {
            return Err(invalid(
                "historical ACK requires exact installed-source receipt",
            ));
        };
        if installed.source != ack.source
            || installed.installer != ack.installer
            || installed.retention_floor.raw() == 0
            || installed.retention_floor > ack.source.checkpoint_revision
            || signed.trust_epoch != pins.epoch
            || signed.signer != kernel_auth::key_id(&pins.sender_key)
            || crate::replication::codec::encode_signed_peer_evidence(&signed)? != install_bytes
        {
            return Err(invalid("historical ACK installed-source receipt binding"));
        }
        let trust = TrustRootSet::bootstrap(pins.epoch, &[pins.sender_key])
            .map_err(|_| invalid("historical ACK installer trust"))?;
        let message = crate::replication_peer_evidence_signing_message(
            crate::ReplicationClusterId(pins.cluster),
            signed.trust_epoch,
            signed.signer,
            &signed.evidence,
        )?;
        trust
            .verify_message(signed.signer, &message, &signed.signature)
            .map_err(|_| invalid("historical ACK installer signature"))?;
        let installer = crate::replication::codec::signed_peer_evidence_proof_digest(&signed)?;
        if transfer_digest1025(
            birth,
            installer,
            ack.effect,
            ack.source_revision,
            ack.target_revision,
        ) != ack.transfer_digest
        {
            return Err(invalid("historical ACK exact replacement digest"));
        }
        let mut cursor = crate::binary_codec::Cursor::new(&bytes[104 + install_len..]);
        let record = crate::native_causal_codec::decode_effect(&mut cursor).map_err(invalid)?;
        cursor.finish().map_err(invalid)?;
        validate_carrier1025(ack, &record)?;
        let mut canonical = Vec::new();
        crate::native_causal_codec::encode_effect(&mut canonical, &record)?;
        if canonical != bytes[104 + install_len..] {
            return Err(invalid("historical ACK noncanonical Carrier preimage"));
        }
        Ok(birth)
    }
}
