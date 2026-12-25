//! Independently provisioned transport sequence serializer. This service does
//! not publish filesystem targets; a separately pinned custodian must attest
//! that event. Native integration must route *all* commits in a lane here.
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::replication_transport::{decode_retained_transport1017, encode_retained_transport1017};
use crate::wsfr_generation999::strict_verify;
use crate::{
    DurabilityError, SignedReplicationTransportFrame, replication_transport_signing_message,
};
use crate::{ReplicationPeerEvidence, ReplicationTransportPayload};
use ed25519_dalek::{Signer, SigningKey, VerifyingKey};
use kernel_auth::{key_id, sha256};

#[cfg(target_os = "linux")]
mod cutover1024;
#[cfg(target_os = "linux")]
use cutover1024::ManagedCutover1024;
#[cfg(target_os = "linux")]
pub use cutover1024::{
    ManagedCutoverObservation1024, ManagedCutoverPhase1024, ManagedCutoverSpec1024,
};

const FRAME_DOMAIN: &[u8] = b"CFMD-REPLICATION-TRANSPORT-v3\0";
const FRAME_LEN: usize = FRAME_DOMAIN.len() + 32 + 8 + 8 + 8 + 1 + 32;
const PROPOSAL_DOMAIN: &[u8] = b"CFMD/TRANSPORT-SEQUENCE-PROPOSAL/1019/V1\0";
const PUBLICATION_DOMAIN: &[u8] = b"CFMD/TRANSPORT-TARGET-OBSERVATION/1019/V1\0";
const RECORD_DOMAIN: &[u8] = b"CFMD/TRANSPORT-SEQUENCE-RECORD/1019/V1\0";
const QUERY_DOMAIN: &[u8] = b"CFMD/TRANSPORT-SEQUENCE-QUERY/1019/V1\0";
const REPLY_DOMAIN: &[u8] = b"CFMD/TRANSPORT-SEQUENCE-REPLY/1019/V1\0";
const PROPOSAL_LEN: usize = 4 + 32 + 32 + 1 + 32 + 32 + FRAME_LEN + 64 + 32 + 32 + 64;
const OBSERVATION_LEN: usize = 4 + 4 * 32 + 64;
pub(crate) const RECORD_LEN: usize = 4 + 8 + 32 + 1 + PROPOSAL_LEN + OBSERVATION_LEN + 64;
pub(crate) const QUERY_LEN: usize = 4 + 32 + 8 + 8 + 32 + 32 + 64;
pub(crate) const REPLY_LEN: usize = 4 + 32 + 32 + 8 + 32 + 8 + 32 + 1 + 2 * RECORD_LEN + 8 + 64;
const MAX_FRAME1017: usize = crate::binary_codec::MAX_CANONICAL_PAYLOAD_LEN + 131;
const MAX_EVIDENCE1019: usize = 16 * 1024;
pub(crate) const MAX_ACK_EVIDENCE1025: usize =
    crate::binary_codec::MAX_CANONICAL_PAYLOAD_LEN - 4096;
fn bounded_material1025(frame: usize, evidence: usize) -> bool {
    frame <= MAX_FRAME1017
        && evidence <= MAX_ACK_EVIDENCE1025
        && frame
            .checked_add(evidence)
            .is_some_and(|n| n <= MAX_FRAME1017 + MAX_EVIDENCE1019)
}
const MAX_ADMISSION1017: usize = 4 + PROPOSAL_LEN + 8 + MAX_FRAME1017 + MAX_EVIDENCE1019;
const MAX_EVENT1017: usize = 4 + RECORD_LEN + 8 + MAX_FRAME1017 + MAX_EVIDENCE1019;
const ZERO: [u8; 32] = [0; 32];
const PINS: &str = "transport-pins1019";
const LOCK: &str = "transport-lock1019";
const PENDING: &str = "transport-event.pending";

pub(crate) fn transport_contract_digest1014(message: &[u8], signature: &[u8; 64]) -> [u8; 32] {
    sha256(
        &[
            b"CFMD/OWNER-TRANSPORT-CONTRACT/1011/V1\0".as_slice(),
            message,
            signature,
        ]
        .concat(),
    )
    .0
}

fn invalid(reason: &'static str) -> DurabilityError {
    DurabilityError::Protocol { offset: 0, reason }
}
fn array<const N: usize>(b: &[u8], offset: usize) -> [u8; N] {
    b[offset..offset + N].try_into().unwrap()
}
fn number(b: &[u8], offset: usize) -> u64 {
    u64::from_le_bytes(array(b, offset))
}
fn signed_message(domain: &[u8], body: &[u8]) -> Vec<u8> {
    [domain, body].concat()
}
fn sign(domain: &[u8], body: &[u8], key: &SigningKey) -> [u8; 64] {
    key.sign(&signed_message(domain, body)).to_bytes()
}
fn verify(
    domain: &[u8],
    body: &[u8],
    signature: [u8; 64],
    key: [u8; 32],
) -> Result<(), DurabilityError> {
    strict_verify(key, &signed_message(domain, body), signature)
}

/// One immutable receiver/epoch/sender lane. All four roles must have distinct
/// strong keys; this type does not assert that processes or hosts are separate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TransportLanePins1014 {
    pub cluster: [u8; 32],
    pub epoch: u64,
    pub sender: u64,
    pub membership_epoch: u64,
    pub sender_key: [u8; 32],
    pub receiver_key: [u8; 32],
    pub custodian_key: [u8; 32],
    pub authority_key: [u8; 32],
    pub target_roster_commitment1019: [u8; 32],
}
impl TransportLanePins1014 {
    pub(crate) fn bytes(&self) -> Vec<u8> {
        let mut b = b"TSPN9".to_vec();
        b.extend_from_slice(&self.cluster);
        b.extend_from_slice(&self.epoch.to_le_bytes());
        b.extend_from_slice(&self.sender.to_le_bytes());
        for k in [
            self.sender_key,
            self.receiver_key,
            self.custodian_key,
            self.authority_key,
        ] {
            b.extend_from_slice(&k);
        }
        b.extend_from_slice(&self.membership_epoch.to_le_bytes());
        b.extend_from_slice(&self.target_roster_commitment1019);
        b
    }
    pub(crate) const ENCODED_LEN1015: usize = 221;
    pub(crate) fn decode_pins1015(b: &[u8]) -> Result<Self, DurabilityError> {
        if b.len() != Self::ENCODED_LEN1015 || &b[..5] != b"TSPN9" {
            return Err(invalid("transport local lane pins shape"));
        }
        let pins = Self {
            cluster: array(b, 5),
            epoch: number(b, 37),
            sender: number(b, 45),
            sender_key: array(b, 53),
            receiver_key: array(b, 85),
            custodian_key: array(b, 117),
            authority_key: array(b, 149),
            membership_epoch: number(b, 181),
            target_roster_commitment1019: array(b, 189),
        };
        pins.validate()?;
        Ok(pins)
    }
    pub fn commitment(&self) -> [u8; 32] {
        sha256(&self.bytes()).0
    }
    pub(crate) fn validate(&self) -> Result<(), DurabilityError> {
        if self.cluster == ZERO || self.epoch == 0 || self.sender == 0 || self.membership_epoch == 0
        {
            return Err(invalid("transport lane zero coordinate"));
        }
        let mut keys = [
            self.sender_key,
            self.receiver_key,
            self.custodian_key,
            self.authority_key,
        ];
        keys.sort_unstable();
        if keys.windows(2).any(|p| p[0] == p[1]) {
            return Err(invalid("transport lane roles share key"));
        }
        for k in keys {
            if VerifyingKey::from_bytes(&k).map_or(true, |v| v.is_weak()) {
                return Err(invalid("transport lane malformed key"));
            }
        }
        Ok(())
    }
}

/// Exact sender-signed semantic transport message, additionally authorized by
/// the pinned receiver. Target and ordinary use the *same* sequence lane.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransportSequenceProposal1014 {
    bytes: Vec<u8>,
}
impl TransportSequenceProposal1014 {
    fn new_metadata1017(
        pins: &TransportLanePins1014,
        previous: [u8; 32],
        frame: &SignedReplicationTransportFrame,
        target: Option<([u8; 32], [u8; 32])>,
        receiver: &SigningKey,
        preimage: &[u8],
        evidence: &[u8],
    ) -> Result<Self, DurabilityError> {
        let message = replication_transport_signing_message(&frame.frame)?;
        if message.len() != FRAME_LEN {
            return Err(invalid("transport message schema changed"));
        }
        let mut b = b"TSP9".to_vec();
        b.extend_from_slice(&pins.commitment());
        b.extend_from_slice(&previous);
        let (mode, execution, intent) = match target {
            Some((e, i)) => (1, e, i),
            None => (0, ZERO, ZERO),
        };
        b.push(mode);
        b.extend_from_slice(&execution);
        b.extend_from_slice(&intent);
        b.extend_from_slice(&message);
        b.extend_from_slice(&frame.signature);
        b.extend_from_slice(&sha256(preimage).0);
        b.extend_from_slice(&if evidence.is_empty() {
            ZERO
        } else {
            sha256(evidence).0
        });
        let s = sign(PROPOSAL_DOMAIN, &b, receiver);
        b.extend_from_slice(&s);
        Self::decode(&b, pins)
    }
    pub fn decode(b: &[u8], pins: &TransportLanePins1014) -> Result<Self, DurabilityError> {
        pins.validate()?;
        if b.len() != PROPOSAL_LEN || &b[..4] != b"TSP9" || array::<32>(b, 4) != pins.commitment() {
            return Err(invalid("transport proposal lane/shape"));
        }
        let mode = b[68];
        let evidence_digest = array::<32>(b, 133 + FRAME_LEN + 64 + 32);
        let fixture = {
            #[cfg(test)]
            {
                pins.target_roster_commitment1019 == test_roster1019()
            }
            #[cfg(not(test))]
            {
                false
            }
        };
        if mode == 1 && evidence_digest == ZERO && !fixture {
            return Err(invalid("transport proposal evidence mode commitment"));
        }
        let execution = array::<32>(b, 69);
        let intent = array::<32>(b, 101);
        if !((mode == 0 && execution == ZERO && intent == ZERO)
            || (mode == 1 && execution != ZERO && intent != ZERO))
        {
            return Err(invalid("transport proposal mode fields"));
        }
        let message = &b[133..133 + FRAME_LEN];
        let d = FRAME_DOMAIN.len();
        if !message.starts_with(FRAME_DOMAIN)
            || array::<32>(message, d) != pins.cluster
            || number(message, d + 32) != pins.epoch
            || number(message, d + 40) != pins.sender
            || number(message, d + 48) == 0
            || !(1..=5).contains(&message[d + 56])
            || (mode == 0 && evidence_digest != ZERO && message[d + 56] != 1)
        {
            return Err(invalid("transport proposal sender coordinates"));
        }
        strict_verify(pins.sender_key, message, array(b, 133 + FRAME_LEN))?;
        verify(
            PROPOSAL_DOMAIN,
            &b[..PROPOSAL_LEN - 64],
            array(b, PROPOSAL_LEN - 64),
            pins.receiver_key,
        )?;
        Ok(Self { bytes: b.to_vec() })
    }
    pub fn encode(&self) -> &[u8] {
        &self.bytes
    }
    pub fn commitment(&self) -> [u8; 32] {
        sha256(&self.bytes).0
    }
    pub fn sequence(&self) -> u64 {
        number(&self.bytes, 133 + FRAME_DOMAIN.len() + 48)
    }
    pub fn previous(&self) -> [u8; 32] {
        array(&self.bytes, 36)
    }
    pub fn is_target(&self) -> bool {
        self.bytes[68] == 1
    }
    pub(crate) fn is_peer_evidence1017(&self) -> bool {
        self.bytes[133 + FRAME_DOMAIN.len() + 56] == 1
    }
    pub fn execution(&self) -> [u8; 32] {
        array(&self.bytes, 69)
    }
    pub fn intent(&self) -> [u8; 32] {
        array(&self.bytes, 101)
    }
    pub(crate) fn signature_digest1015(&self) -> kernel_auth::Sha256Digest {
        sha256(&self.bytes[133 + FRAME_LEN..133 + FRAME_LEN + 64])
    }
    pub fn preimage_commitment1017(&self) -> [u8; 32] {
        array(&self.bytes, 133 + FRAME_LEN + 64)
    }
    pub fn evidence_commitment1019(&self) -> [u8; 32] {
        array(&self.bytes, 133 + FRAME_LEN + 64 + 32)
    }
    fn evidence_budget1025(&self) -> usize {
        if self.is_target() {
            MAX_EVIDENCE1019
        } else if self.evidence_commitment1019() != ZERO {
            MAX_ACK_EVIDENCE1025
        } else {
            0
        }
    }
    pub(crate) fn verify_evidence_digest1019(
        &self,
        evidence: &[u8],
        pins: &TransportLanePins1014,
    ) -> Result<(), DurabilityError> {
        if evidence.len() > self.evidence_budget1025()
            || self.evidence_commitment1019()
                != if evidence.is_empty() {
                    ZERO
                } else {
                    sha256(evidence).0
                }
        {
            return Err(invalid("transport exact target evidence commitment"));
        }
        if self.is_target() && evidence.is_empty() {
            #[cfg(test)]
            if self.is_target()
                && evidence.is_empty()
                && pins.target_roster_commitment1019 == test_roster1019()
            {
                return Ok(());
            }
            return Err(invalid(
                "transport target admission requires original evidence",
            ));
        }
        if self.is_target() && !evidence.is_empty() {
            evidence_parts1019(evidence)?;
        }
        Ok(())
    }
    pub(crate) fn verify_preimage1017(
        &self,
        bytes: &[u8],
        pins: &TransportLanePins1014,
    ) -> Result<SignedReplicationTransportFrame, DurabilityError> {
        if bytes.is_empty()
            || bytes.len() > MAX_FRAME1017
            || sha256(bytes).0 != self.preimage_commitment1017()
        {
            return Err(invalid("transport exact preimage commitment"));
        }
        let frame = decode_retained_transport1017(bytes)?;
        let message = replication_transport_signing_message(&frame.frame)?;
        if message != self.bytes[133..133 + FRAME_LEN]
            || frame.signature != array::<64>(&self.bytes, 133 + FRAME_LEN)
        {
            return Err(invalid(
                "transport semantic preimage differs from signed message",
            ));
        }
        let mut target = false;
        let mut historical = false;
        let membership = match &frame.frame.payload {
            ReplicationTransportPayload::Heartbeat(v) => Some(v.membership_epoch),
            ReplicationTransportPayload::AntiEntropySummary(v) => Some(v.membership_epoch),
            ReplicationTransportPayload::AntiEntropyRequest(v) => Some(v.membership_epoch),
            ReplicationTransportPayload::AntiEntropyChunk(v) => Some(v.membership_epoch),
            ReplicationTransportPayload::PeerEvidence(peer) => {
                if peer.trust_epoch != pins.epoch
                    || peer.signer != key_id(&pins.sender_key)
                    || crate::replication::codec::transport_evidence_voter(&peer.evidence).raw()
                        != pins.sender
                {
                    return Err(invalid("transport nested actor/epoch/key mismatch"));
                }
                let nested = crate::replication_peer_evidence_signing_message(
                    frame.frame.cluster,
                    peer.trust_epoch,
                    peer.signer,
                    &peer.evidence,
                )?;
                strict_verify(pins.sender_key, &nested, peer.signature)?;
                match &peer.evidence {
                    ReplicationPeerEvidence::TermPromise(v) => Some(v.membership_epoch),
                    ReplicationPeerEvidence::LeaderVote(v) => Some(v.membership_epoch),
                    ReplicationPeerEvidence::EffectVote(v) => Some(v.membership_epoch),
                    ReplicationPeerEvidence::MembershipVote(v) => Some(v.previous_membership_epoch),
                    ReplicationPeerEvidence::DecisionVote(v) => Some(v.membership_epoch),
                    ReplicationPeerEvidence::JointMembershipAck(v) => {
                        Some(v.previous_membership_epoch)
                    }
                    ReplicationPeerEvidence::RecoveryAck(v) => Some(v.membership_epoch),
                    ReplicationPeerEvidence::CheckpointInstallAck(v) => Some(v.membership_epoch),
                    ReplicationPeerEvidence::SourceIssue(v) => {
                        target = true;
                        if v.branch.raw() == 0
                            || v.source_generation == 0
                            || v.checkpoint_revision.raw() == 0
                            || [
                                v.manifest_root,
                                v.semantic_digest,
                                v.physical_digest,
                                v.retained_suffix_digest,
                            ]
                            .iter()
                            .any(|h| h.0 == ZERO)
                        {
                            return Err(invalid("transport invalid source issue binding"));
                        }
                        Some(v.membership_epoch)
                    }
                    ReplicationPeerEvidence::InstalledSource(v) => Some(v.source.membership_epoch),
                    ReplicationPeerEvidence::HistoricalOwnerAck923(v) => {
                        historical = true;
                        Some(v.source.membership_epoch)
                    }
                    // Source-qualified reader effects may refer to a historical source.
                    // Their exact effect semantics belong to the durable authority.
                    ReplicationPeerEvidence::ReaderCapability970(v) => {
                        if v.source.membership_epoch == 0
                            || v.source.membership_epoch > pins.membership_epoch
                        {
                            return Err(invalid("transport reader source epoch"));
                        }
                        None
                    }
                    ReplicationPeerEvidence::ReaderRelease970(v) => {
                        if v.admission.source.membership_epoch == 0
                            || v.admission.source.membership_epoch > pins.membership_epoch
                        {
                            return Err(invalid("transport reader source epoch"));
                        }
                        None
                    }
                }
            }
        };
        if membership.is_some_and(|m| m != pins.membership_epoch) {
            return Err(invalid("transport membership epoch differs from lane pin"));
        }
        if target != self.is_target()
            || (!target && historical != (self.evidence_commitment1019() != ZERO))
        {
            return Err(invalid(
                "transport operation mode differs from semantic preimage",
            ));
        }
        Ok(frame)
    }
    pub(crate) fn verify_material1025(
        &self,
        frame: &[u8],
        evidence: &[u8],
        pins: &TransportLanePins1014,
    ) -> Result<SignedReplicationTransportFrame, DurabilityError> {
        let signed = self.verify_preimage1017(frame, pins)?;
        self.verify_evidence_digest1019(evidence, pins)?;
        if !self.is_target() && !evidence.is_empty() {
            let (_, ack) = crate::historical_ack1025::historical_peer1025(&signed)?;
            crate::historical_ack1025::HistoricalAckProjection1025::verify(evidence, ack, pins)?;
        }
        Ok(signed)
    }
    pub fn frame_digest(&self) -> [u8; 32] {
        transport_contract_digest1014(
            &self.bytes[133..133 + FRAME_LEN],
            &array(&self.bytes, 133 + FRAME_LEN),
        )
    }
}

/// The sole admission type; compact proposal metadata alone cannot mutate a lane.
#[derive(Clone, Debug)]
pub struct TransportSequenceAdmission1017 {
    bytes: Vec<u8>,
    proposal: TransportSequenceProposal1014,
}
impl std::ops::Deref for TransportSequenceAdmission1017 {
    type Target = TransportSequenceProposal1014;
    fn deref(&self) -> &Self::Target {
        &self.proposal
    }
}
impl TransportSequenceAdmission1017 {
    pub fn new(
        pins: &TransportLanePins1014,
        previous: [u8; 32],
        frame: &SignedReplicationTransportFrame,
        target: Option<([u8; 32], [u8; 32])>,
        receiver: &SigningKey,
    ) -> Result<Self, DurabilityError> {
        Self::build1019(pins, previous, frame, target, receiver, &[])
    }
    pub(crate) fn new_historical_ack1025(
        pins: &TransportLanePins1014,
        previous: [u8; 32],
        frame: &SignedReplicationTransportFrame,
        proof: &crate::historical_ack1025::HistoricalAckProjection1025,
        receiver: &SigningKey,
    ) -> Result<Self, DurabilityError> {
        crate::historical_ack1025::historical_peer1025(frame)?;
        Self::build1019(pins, previous, frame, None, receiver, proof.bytes())
    }
    pub fn new_target1019(
        pins: &TransportLanePins1014,
        previous: [u8; 32],
        frame: &SignedReplicationTransportFrame,
        target_pins: &TransportTargetPins1019,
        evidence: &crate::WsfrTargetEvidenceBytes1014<'_>,
        receiver: &SigningKey,
    ) -> Result<Self, DurabilityError> {
        let verified = crate::VerifiedWsfrTargetEvidence1014::verify(&target_pins.wsfr, evidence)?;
        let encoded = encode_evidence1019(evidence)?;
        let admission = Self::build1019(
            pins,
            previous,
            frame,
            Some((verified.execution_digest(), verified.intent_commitment())),
            receiver,
            &encoded,
        )?;
        verify_target1019(
            admission.proposal(),
            admission.preimage(),
            admission.evidence1019(),
            pins,
            std::slice::from_ref(target_pins),
        )?;
        Ok(admission)
    }
    fn build1019(
        pins: &TransportLanePins1014,
        previous: [u8; 32],
        frame: &SignedReplicationTransportFrame,
        target: Option<([u8; 32], [u8; 32])>,
        receiver: &SigningKey,
        evidence: &[u8],
    ) -> Result<Self, DurabilityError> {
        let preimage = encode_retained_transport1017(frame)?;
        let proposal = TransportSequenceProposal1014::new_metadata1017(
            pins, previous, frame, target, receiver, &preimage, evidence,
        )?;
        let mut bytes = b"TAP9".to_vec();
        bytes.extend_from_slice(proposal.encode());
        append_material1019(&mut bytes, &preimage, evidence);
        Self::decode(&bytes, pins)
    }
    pub fn decode(bytes: &[u8], pins: &TransportLanePins1014) -> Result<Self, DurabilityError> {
        if bytes.len() < 4 + PROPOSAL_LEN + 8
            || bytes.len() > MAX_ADMISSION1017
            || &bytes[..4] != b"TAP9"
        {
            return Err(invalid("transport admission envelope shape"));
        }
        let (frame, evidence) = material1019(&bytes[4 + PROPOSAL_LEN..])?;
        let proposal = TransportSequenceProposal1014::decode(&bytes[4..4 + PROPOSAL_LEN], pins)?;
        proposal.verify_material1025(frame, evidence, pins)?;
        Ok(Self {
            bytes: bytes.to_vec(),
            proposal,
        })
    }
    pub fn encode(&self) -> &[u8] {
        &self.bytes
    }
    pub fn proposal(&self) -> &TransportSequenceProposal1014 {
        &self.proposal
    }
    pub fn preimage(&self) -> &[u8] {
        material1019(&self.bytes[4 + PROPOSAL_LEN..])
            .expect("validated material")
            .0
    }
    pub fn evidence1019(&self) -> &[u8] {
        material1019(&self.bytes[4 + PROPOSAL_LEN..])
            .expect("validated material")
            .1
    }
}

pub(crate) fn append_material1019(b: &mut Vec<u8>, frame: &[u8], evidence: &[u8]) {
    b.extend_from_slice(&(frame.len() as u32).to_le_bytes());
    b.extend_from_slice(&(evidence.len() as u32).to_le_bytes());
    b.extend_from_slice(frame);
    b.extend_from_slice(evidence);
}
pub(crate) fn material1019(b: &[u8]) -> Result<(&[u8], &[u8]), DurabilityError> {
    if b.len() < 8 {
        return Err(invalid("transport material header"));
    }
    let n = u32::from_le_bytes(array(b, 0)) as usize;
    let e = u32::from_le_bytes(array(b, 4)) as usize;
    if !bounded_material1025(n, e) || b.len() != 8 + n + e {
        return Err(invalid("transport material lengths"));
    }
    Ok((&b[8..8 + n], &b[8 + n..]))
}
fn encode_evidence1019(
    e: &crate::WsfrTargetEvidenceBytes1014<'_>,
) -> Result<Vec<u8>, DurabilityError> {
    let mut b = b"WTE9".to_vec();
    for x in [
        e.request,
        e.finalized_cohort,
        e.finalized_ack,
        e.execution,
        e.intent,
    ] {
        if x.is_empty() || x.len() > MAX_EVIDENCE1019 || b.len() + 4 + x.len() > MAX_EVIDENCE1019 {
            return Err(invalid("transport target evidence exceeds budget"));
        }
        b.extend_from_slice(&(x.len() as u32).to_le_bytes());
        b.extend_from_slice(x);
    }
    Ok(b)
}
pub(crate) fn evidence_parts1019(
    b: &[u8],
) -> Result<crate::WsfrTargetEvidenceBytes1014<'_>, DurabilityError> {
    if b.len() < 4 || b.len() > MAX_EVIDENCE1019 || &b[..4] != b"WTE9" {
        return Err(invalid("transport target evidence shape"));
    }
    let mut rest = &b[4..];
    let mut parts = [&[][..]; 5];
    for p in &mut parts {
        if rest.len() < 4 {
            return Err(invalid("transport target evidence truncated"));
        }
        let n = u32::from_le_bytes(array(rest, 0)) as usize;
        if n == 0 || n > rest.len() - 4 {
            return Err(invalid("transport target evidence component length"));
        }
        *p = &rest[4..4 + n];
        rest = &rest[4 + n..];
    }
    if !rest.is_empty() {
        return Err(invalid("transport target evidence trailing bytes"));
    }
    Ok(crate::WsfrTargetEvidenceBytes1014 {
        request: parts[0],
        finalized_cohort: parts[1],
        finalized_ack: parts[2],
        execution: parts[3],
        intent: parts[4],
    })
}

/// Immutable administrator-provisioned source and target namespace, never taken from admission.
#[derive(Clone, Debug)]
pub struct TransportTargetPins1019 {
    pub wsfr: crate::WsfrTargetEvidencePins1014,
    pub authority_resource: [u8; 32],
    pub destination: [u8; 32],
}
impl TransportTargetPins1019 {
    /// Trusted administrator-side binding of exact local authority and destination.
    pub fn for_local_target1021(
        wsfr: crate::WsfrTargetEvidencePins1014,
        authority: &Path,
        target: &Path,
    ) -> Result<Self, DurabilityError> {
        let result = Self {
            wsfr,
            authority_resource: crate::store::owner_resource1011::resource1011(authority)?,
            destination: crate::store::owner_resource1011::destination1011(target)?,
        };
        Self::roster_commitment(std::slice::from_ref(&result))?;
        Ok(result)
    }
    pub fn roster_commitment(roster: &[Self]) -> Result<[u8; 32], DurabilityError> {
        if roster.is_empty() {
            return Ok(ZERO);
        }
        if roster.len() > 32 {
            return Err(invalid("transport target roster exceeds bound"));
        }
        let mut entries = Vec::with_capacity(roster.len());
        let mut seen = std::collections::BTreeSet::new();
        for p in roster {
            let w = &p.wsfr;
            if w.source.lineage() == ZERO
                || w.source.epoch() == 0
                || w.enrollment.0 == ZERO
                || p.authority_resource == ZERO
                || p.destination == ZERO
                || !(2..=32).contains(&w.witness_keys.len())
                || !seen.insert((w.source, p.destination))
            {
                return Err(invalid("transport target roster invalid or duplicate"));
            }
            let mut witnesses = w.witness_keys.clone();
            witnesses.sort_unstable();
            let mut keys = witnesses.clone();
            keys.extend([
                w.source.issuer_key_bytes992(),
                w.principal,
                w.generation_authority,
            ]);
            keys.sort_unstable();
            if keys.windows(2).any(|x| x[0] == x[1])
                || keys
                    .iter()
                    .any(|k| VerifyingKey::from_bytes(k).map_or(true, |v| v.is_weak()))
            {
                return Err(invalid(
                    "transport target roster keys invalid or duplicated",
                ));
            }
            let mut b = Vec::new();
            b.extend_from_slice(&w.source.lineage());
            b.extend_from_slice(&w.source.epoch().to_le_bytes());
            for v in [
                w.source.issuer_key_bytes992(),
                w.enrollment.0,
                w.principal,
                w.generation_authority,
                p.authority_resource,
                p.destination,
            ] {
                b.extend_from_slice(&v);
            }
            b.push(witnesses.len() as u8);
            for k in witnesses {
                b.extend_from_slice(&k);
            }
            entries.push(b);
        }
        entries.sort_unstable();
        let mut b = b"CFMD/TRANSPORT-TARGET-ROSTER/1019/V1\0".to_vec();
        b.push(entries.len() as u8);
        for entry in entries {
            b.extend_from_slice(&entry);
        }
        Ok(sha256(&b).0)
    }
}
#[cfg(test)]
pub(crate) fn test_roster1019() -> [u8; 32] {
    sha256(b"CFMD/TEST-ONLY/SYNTHETIC-TARGET-STATE-MACHINE/1019").0
}

pub(crate) fn validate_roster1019(
    pins: &TransportLanePins1014,
    roster: &[TransportTargetPins1019],
) -> Result<(), DurabilityError> {
    #[cfg(test)]
    if roster.is_empty() && pins.target_roster_commitment1019 == test_roster1019() {
        return Ok(());
    }
    if TransportTargetPins1019::roster_commitment(roster)? != pins.target_roster_commitment1019 {
        return Err(invalid(
            "transport immutable target roster commitment differs",
        ));
    }
    for p in roster {
        if p.wsfr.source.issuer_key_bytes992() != pins.sender_key
            || p.wsfr.principal == pins.custodian_key
            || p.wsfr.principal == pins.authority_key
            || p.wsfr.principal == pins.receiver_key
            || p.wsfr.generation_authority == pins.custodian_key
            || p.wsfr.generation_authority == pins.authority_key
            || p.wsfr.generation_authority == pins.receiver_key
            || p.wsfr.witness_keys.iter().any(|k| {
                *k == pins.custodian_key || *k == pins.authority_key || *k == pins.receiver_key
            })
        {
            return Err(invalid("transport target roster roles conflict"));
        }
    }
    Ok(())
}

fn verify_target1019(
    p: &TransportSequenceProposal1014,
    frame: &[u8],
    evidence: &[u8],
    pins: &TransportLanePins1014,
    roster: &[TransportTargetPins1019],
) -> Result<Option<crate::VerifiedWsfrTargetEvidence1014>, DurabilityError> {
    let signed = p.verify_material1025(frame, evidence, pins)?;
    if !p.is_target() {
        return Ok(None);
    }
    #[cfg(test)]
    if evidence.is_empty() && pins.target_roster_commitment1019 == test_roster1019() {
        return Ok(None);
    }
    let ReplicationTransportPayload::PeerEvidence(peer) = &signed.frame.payload else {
        return Err(invalid("target frame is not peer evidence"));
    };
    let ReplicationPeerEvidence::SourceIssue(issue) = &peer.evidence else {
        return Err(invalid("target frame is not SourceIssue"));
    };
    let source = crate::WsfrSource982::from_authenticated_issue1019(
        signed.frame.cluster,
        issue,
        pins.sender_key,
    );
    let material = evidence_parts1019(evidence)?;
    // Destination is decoded only for lookup; the verifier authenticates it before acceptance.
    let destination = material
        .intent
        .get(36..68)
        .ok_or_else(|| invalid("target intent destination missing"))?;
    let admin = roster
        .iter()
        .find(|x| x.wsfr.source == source && x.destination.as_slice() == destination)
        .ok_or_else(|| invalid("transport target source/destination not provisioned"))?;
    let verified = crate::VerifiedWsfrTargetEvidence1014::verify(&admin.wsfr, &material)?;
    let context = crate::store::owner_resource1011::context1011(
        4,
        &[
            admin.authority_resource,
            admin.destination,
            p.frame_digest(),
        ],
    );
    if verified.source_commitment()
        != crate::store::owner_resource1011::target_source_commitment1013(issue)
        || verified.context() != context
        || verified.destination() != admin.destination
        || verified.execution_digest() != p.execution()
        || verified.intent_commitment() != p.intent()
    {
        return Err(invalid(
            "transport target execution/source/namespace binding mismatch",
        ));
    }
    Ok(Some(verified))
}

/// Assertion from a separately pinned target custodian. Signing is deliberately
/// not exposed as a production convenience API; a custodian implementation must
/// authenticate the actual inode and content before producing these bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransportTargetObservation1014 {
    bytes: Vec<u8>,
}
impl TransportTargetObservation1014 {
    pub fn decode(b: &[u8], pins: &TransportLanePins1014) -> Result<Self, DurabilityError> {
        if b.len() != OBSERVATION_LEN
            || &b[..4] != b"TSO9"
            || array::<32>(b, 4) != pins.commitment()
            || [array::<32>(b, 36), array(b, 68), array(b, 100)].contains(&ZERO)
        {
            return Err(invalid("transport target observation shape"));
        }
        verify(
            PUBLICATION_DOMAIN,
            &b[..OBSERVATION_LEN - 64],
            array(b, OBSERVATION_LEN - 64),
            pins.custodian_key,
        )?;
        Ok(Self { bytes: b.to_vec() })
    }
    pub fn signing_message(
        pins: &TransportLanePins1014,
        reservation: [u8; 32],
        installed: [u8; 32],
        result: [u8; 32],
    ) -> Vec<u8> {
        let mut b = b"TSO9".to_vec();
        for x in [pins.commitment(), reservation, installed, result] {
            b.extend_from_slice(&x);
        }
        signed_message(PUBLICATION_DOMAIN, &b)
    }
    pub fn from_signature(
        pins: &TransportLanePins1014,
        reservation: [u8; 32],
        installed: [u8; 32],
        result: [u8; 32],
        signature: [u8; 64],
    ) -> Result<Self, DurabilityError> {
        let mut b = b"TSO9".to_vec();
        for x in [pins.commitment(), reservation, installed, result] {
            b.extend_from_slice(&x);
        }
        b.extend_from_slice(&signature);
        Self::decode(&b, pins)
    }
    pub fn encode(&self) -> &[u8] {
        &self.bytes
    }
    pub fn reservation(&self) -> [u8; 32] {
        array(&self.bytes, 36)
    }
    pub fn installed(&self) -> [u8; 32] {
        array(&self.bytes, 68)
    }
    pub fn result(&self) -> [u8; 32] {
        array(&self.bytes, 100)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransportSequencePhase1014 {
    Ordinary = 1,
    Prepared = 2,
    TargetCommitted = 3,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransportSequenceRecord1014 {
    bytes: Vec<u8>,
    pub phase: TransportSequencePhase1014,
    pub proposal: TransportSequenceProposal1014,
    pub observation: Option<TransportTargetObservation1014>,
}
impl TransportSequenceRecord1014 {
    fn create(
        index: u64,
        previous: [u8; 32],
        phase: TransportSequencePhase1014,
        proposal: TransportSequenceProposal1014,
        observation: Option<TransportTargetObservation1014>,
        pins: &TransportLanePins1014,
        signer: &SigningKey,
    ) -> Result<Self, DurabilityError> {
        let mut b = b"TSR9".to_vec();
        b.extend_from_slice(&index.to_le_bytes());
        b.extend_from_slice(&previous);
        b.push(phase as u8);
        b.extend_from_slice(proposal.encode());
        match observation {
            Some(o) => b.extend_from_slice(o.encode()),
            None => b.resize(b.len() + OBSERVATION_LEN, 0),
        }
        let s = sign(RECORD_DOMAIN, &b, signer);
        b.extend_from_slice(&s);
        Self::decode(&b, pins)
    }
    pub fn decode(b: &[u8], pins: &TransportLanePins1014) -> Result<Self, DurabilityError> {
        if b.len() != RECORD_LEN
            || &b[..4] != b"TSR9"
            || number(b, 4) == 0
            || (number(b, 4) == 1) != (array::<32>(b, 12) == ZERO)
        {
            return Err(invalid("transport record shape"));
        }
        verify(
            RECORD_DOMAIN,
            &b[..RECORD_LEN - 64],
            array(b, RECORD_LEN - 64),
            pins.authority_key,
        )?;
        let proposal = TransportSequenceProposal1014::decode(&b[45..45 + PROPOSAL_LEN], pins)?;
        let o = &b[45 + PROPOSAL_LEN..RECORD_LEN - 64];
        let (phase, observation) = match b[44] {
            1 if !proposal.is_target() && o.iter().all(|x| *x == 0) => {
                (TransportSequencePhase1014::Ordinary, None)
            }
            2 if proposal.is_target() && o.iter().all(|x| *x == 0) => {
                (TransportSequencePhase1014::Prepared, None)
            }
            3 if proposal.is_target() => {
                let observation = TransportTargetObservation1014::decode(o, pins)?;
                if observation.reservation() != array::<32>(b, 12) {
                    return Err(invalid(
                        "transport committed observation predecessor mismatch",
                    ));
                }
                (
                    TransportSequencePhase1014::TargetCommitted,
                    Some(observation),
                )
            }
            _ => return Err(invalid("transport record phase/observation mismatch")),
        };
        Ok(Self {
            bytes: b.to_vec(),
            phase,
            proposal,
            observation,
        })
    }
    pub fn encode(&self) -> &[u8] {
        &self.bytes
    }
    pub fn head(&self) -> [u8; 32] {
        sha256(&self.bytes).0
    }
    pub(crate) fn index(&self) -> u64 {
        number(&self.bytes, 4)
    }
    pub(crate) fn previous_event(&self) -> [u8; 32] {
        array(&self.bytes, 12)
    }
}

#[derive(Default)]
struct LaneState {
    index: u64,
    event_head: [u8; 32],
    committed_head: [u8; 32],
    highwater: u64,
    pending: Option<TransportSequenceRecord1014>,
    committed: BTreeMap<u64, TransportSequenceRecord1014>,
    prepared: BTreeMap<u64, TransportSequenceRecord1014>,
    executions: BTreeMap<[u8; 32], u64>,
    observations: BTreeMap<[u8; 32], u64>,
}
impl LaneState {
    fn validate(&self, r: &TransportSequenceRecord1014) -> Result<(), DurabilityError> {
        if self.index.checked_add(1) != Some(r.index())
            || self.event_head != r.previous_event()
            || r.proposal.previous() != self.committed_head
            || r.proposal.sequence() <= self.highwater
        {
            return Err(invalid("transport record is not exact monotone successor"));
        }
        match r.phase {
            TransportSequencePhase1014::Ordinary if self.pending.is_none() => Ok(()),
            TransportSequencePhase1014::Prepared
                if self.pending.is_none()
                    && !self.executions.contains_key(&r.proposal.execution()) =>
            {
                Ok(())
            }
            TransportSequencePhase1014::TargetCommitted
                if self.pending.as_ref().is_some_and(|p| {
                    p.proposal == r.proposal
                        && r.observation
                            .as_ref()
                            .is_some_and(|o| o.reservation() == p.head())
                }) =>
            {
                Ok(())
            }
            _ => Err(invalid("transport pending reservation conflict")),
        }
    }
    fn apply(&mut self, r: TransportSequenceRecord1014) {
        self.index = r.index();
        self.event_head = r.head();
        if r.phase == TransportSequencePhase1014::Prepared {
            self.executions
                .insert(r.proposal.execution(), r.proposal.sequence());
            self.prepared.insert(r.proposal.sequence(), r.clone());
            self.pending = Some(r);
        } else {
            self.highwater = r.proposal.sequence();
            self.committed_head = r.head();
            self.pending = None;
            if let Some(o) = &r.observation {
                self.observations.insert(o.reservation(), self.highwater);
            }
            self.committed.insert(self.highwater, r);
        }
    }
}

fn read_exact_file(path: &Path, len: usize) -> Result<Vec<u8>, DurabilityError> {
    let m = fs::symlink_metadata(path)?;
    if !m.is_file() || m.file_type().is_symlink() || m.len() != len as u64 {
        return Err(invalid("transport ledger record file shape"));
    }
    let mut b = Vec::new();
    File::open(path)?.take(len as u64 + 1).read_to_end(&mut b)?;
    if b.len() != len {
        return Err(invalid("transport ledger record changed"));
    }
    Ok(b)
}
fn read_event1017(
    path: &Path,
    pins: &TransportLanePins1014,
    roster: &[TransportTargetPins1019],
) -> Result<(TransportSequenceRecord1014, Vec<u8>, Vec<u8>), DurabilityError> {
    let m = fs::symlink_metadata(path)?;
    if !m.is_file()
        || m.file_type().is_symlink()
        || m.len() > MAX_EVENT1017 as u64
        || m.len() < (12 + RECORD_LEN) as u64
    {
        return Err(invalid("transport event file shape"));
    }
    let bytes = read_exact_file(path, m.len() as usize)?;
    if &bytes[..4] != b"TEV9" {
        return Err(invalid("transport event envelope shape"));
    }
    let record = TransportSequenceRecord1014::decode(&bytes[4..4 + RECORD_LEN], pins)?;
    let (preimage, evidence) = material1019(&bytes[4 + RECORD_LEN..])?;
    if record.phase == TransportSequencePhase1014::TargetCommitted {
        if !preimage.is_empty() || !evidence.is_empty() {
            return Err(invalid("target commit contains duplicate material"));
        }
    } else {
        verify_target1019(&record.proposal, preimage, evidence, pins, roster)?;
    }
    Ok((record, preimage.to_vec(), evidence.to_vec()))
}

fn durable_new(dir: &Path, name: &str, bytes: &[u8]) -> Result<(), DurabilityError> {
    let tmp = dir.join(PENDING);
    let path = dir.join(name);
    if path.exists() {
        return Err(invalid("transport ledger immutable event exists"));
    }
    match fs::remove_file(&tmp) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(e.into()),
    }
    let mut f = OpenOptions::new().create_new(true).write(true).open(&tmp)?;
    f.write_all(bytes)?;
    #[cfg(all(test, target_os = "linux"))]
    crash(name, "write");
    f.sync_all()?;
    #[cfg(all(test, target_os = "linux"))]
    crash(name, "sync");
    drop(f);
    fs::rename(&tmp, &path)?;
    #[cfg(all(test, target_os = "linux"))]
    crash(name, "rename");
    File::open(dir)?.sync_all()?;
    #[cfg(all(test, target_os = "linux"))]
    crash(name, "dirsync");
    Ok(())
}
fn event_name(index: u64) -> String {
    format!("event-{index:020}.bin")
}

/// Exclusive serializer on a separately controlled filesystem. A complete
/// signed event is the linearization record; no second mutable head file.
/// Reopening requires explicit provisioned pins and never bootstraps lost state.
pub struct TransportSequenceLedger1014 {
    dir: PathBuf,
    pins: TransportLanePins1014,
    signer: SigningKey,
    roster: Vec<TransportTargetPins1019>,
    _lock: File,
    state: LaneState,
    poisoned: bool,
    #[cfg(target_os = "linux")]
    cutover1024: Option<ManagedCutover1024>,
}
impl TransportSequenceLedger1014 {
    pub fn provision(
        dir: &Path,
        pins: TransportLanePins1014,
        signer: SigningKey,
    ) -> Result<Self, DurabilityError> {
        Self::provision_with_targets1019(dir, pins, signer, Vec::new())
    }
    pub fn provision_with_targets1019(
        dir: &Path,
        pins: TransportLanePins1014,
        signer: SigningKey,
        roster: Vec<TransportTargetPins1019>,
    ) -> Result<Self, DurabilityError> {
        Self::provision_with_targets_inner1024(dir, pins, signer, roster, None)
    }
    fn provision_with_targets_inner1024(
        dir: &Path,
        pins: TransportLanePins1014,
        signer: SigningKey,
        roster: Vec<TransportTargetPins1019>,
        managed_closing: Option<&[u8]>,
    ) -> Result<Self, DurabilityError> {
        Self::provision_inner1025(dir, pins, signer, roster, managed_closing, None)
    }
    pub fn provision_historical_source1025(
        dir: &Path,
        pins: TransportLanePins1014,
        signer: SigningKey,
        source: crate::TransportHistoricalSourcePin1025,
    ) -> Result<Self, DurabilityError> {
        Self::provision_inner1025(dir, pins, signer, Vec::new(), None, Some(source))
    }
    fn provision_inner1025(
        dir: &Path,
        pins: TransportLanePins1014,
        signer: SigningKey,
        roster: Vec<TransportTargetPins1019>,
        managed_closing: Option<&[u8]>,
        source: Option<crate::TransportHistoricalSourcePin1025>,
    ) -> Result<Self, DurabilityError> {
        pins.validate()?;
        if let Some(source) = source {
            source.verify_lane(&pins)?;
        } else {
            validate_roster1019(&pins, &roster)?;
        }
        if signer.verifying_key().to_bytes() != pins.authority_key {
            return Err(invalid("transport ledger wrong authority key"));
        }
        fs::create_dir(dir)?;
        File::open(
            dir.parent()
                .ok_or_else(|| invalid("transport ledger missing parent"))?,
        )?
        .sync_all()?;
        let lock = OpenOptions::new()
            .create_new(true)
            .read(true)
            .write(true)
            .open(dir.join(LOCK))?;
        lock.try_lock()
            .map_err(|_| invalid("transport ledger already locked"))?;
        lock.sync_all()?;
        let mut immutable = pins.bytes();
        if let Some(closing) = managed_closing {
            immutable.extend_from_slice(closing);
        }
        durable_new(dir, PINS, &immutable)?;
        Ok(Self {
            dir: dir.to_owned(),
            pins,
            signer,
            roster,
            _lock: lock,
            state: LaneState::default(),
            poisoned: false,
            #[cfg(target_os = "linux")]
            cutover1024: None,
        })
    }
    pub fn open(
        dir: &Path,
        pins: TransportLanePins1014,
        signer: SigningKey,
    ) -> Result<Self, DurabilityError> {
        Self::open_with_targets1019(dir, pins, signer, Vec::new())
    }
    pub fn open_with_targets1019(
        dir: &Path,
        pins: TransportLanePins1014,
        signer: SigningKey,
        roster: Vec<TransportTargetPins1019>,
    ) -> Result<Self, DurabilityError> {
        Self::open_with_targets_inner1024(dir, pins, signer, roster, None)
    }
    fn open_with_targets_inner1024(
        dir: &Path,
        pins: TransportLanePins1014,
        signer: SigningKey,
        roster: Vec<TransportTargetPins1019>,
        managed_closing: Option<&[u8]>,
    ) -> Result<Self, DurabilityError> {
        Self::open_inner1025(dir, pins, signer, roster, managed_closing, None)
    }
    pub fn open_historical_source1025(
        dir: &Path,
        pins: TransportLanePins1014,
        signer: SigningKey,
        source: crate::TransportHistoricalSourcePin1025,
    ) -> Result<Self, DurabilityError> {
        Self::open_inner1025(dir, pins, signer, Vec::new(), None, Some(source))
    }
    fn open_inner1025(
        dir: &Path,
        pins: TransportLanePins1014,
        signer: SigningKey,
        roster: Vec<TransportTargetPins1019>,
        managed_closing: Option<&[u8]>,
        source: Option<crate::TransportHistoricalSourcePin1025>,
    ) -> Result<Self, DurabilityError> {
        pins.validate()?;
        if let Some(source) = source {
            source.verify_lane(&pins)?;
        } else {
            validate_roster1019(&pins, &roster)?;
        }
        if signer.verifying_key().to_bytes() != pins.authority_key {
            return Err(invalid("transport ledger wrong authority key"));
        }
        let m = fs::symlink_metadata(dir)?;
        if !m.is_dir() || m.file_type().is_symlink() {
            return Err(invalid("transport ledger path is not a real directory"));
        }
        let lm = fs::symlink_metadata(dir.join(LOCK))?;
        if !lm.is_file() || lm.file_type().is_symlink() || lm.len() != 0 {
            return Err(invalid("transport ledger lock missing or invalid"));
        }
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .open(dir.join(LOCK))?;
        lock.try_lock()
            .map_err(|_| invalid("transport ledger already locked"))?;
        let mut immutable = pins.bytes();
        if let Some(closing) = managed_closing {
            immutable.extend_from_slice(closing);
        }
        if read_exact_file(&dir.join(PINS), immutable.len())? != immutable {
            return Err(invalid("transport ledger immutable pins differ"));
        }
        let mut events = BTreeMap::new();
        for e in fs::read_dir(dir)? {
            let e = e?;
            let name = e.file_name();
            let n = name
                .to_str()
                .ok_or_else(|| invalid("transport ledger noncanonical file name"))?;
            #[cfg(target_os = "linux")]
            if managed_closing.is_some() && n == cutover1024::DRAINED {
                continue;
            }
            if [LOCK, PINS, PENDING].contains(&n) {
                continue;
            }
            let i = n
                .strip_prefix("event-")
                .and_then(|x| x.strip_suffix(".bin"))
                .and_then(|x| x.parse::<u64>().ok())
                .ok_or_else(|| invalid("transport ledger unexpected member"))?;
            if n != event_name(i) || events.insert(i, e.path()).is_some() {
                return Err(invalid("transport ledger noncanonical event name"));
            }
        }
        let mut state = LaneState::default();
        for (i, path) in events {
            let (r, _, _) = read_event1017(&path, &pins, &roster)?;
            if i != r.index() {
                return Err(invalid("transport ledger event name mismatch"));
            }
            state.validate(&r)?;
            state.apply(r);
        }
        File::open(dir)?.sync_all()?;
        Ok(Self {
            dir: dir.to_owned(),
            pins,
            signer,
            roster,
            _lock: lock,
            state,
            poisoned: false,
            #[cfg(target_os = "linux")]
            cutover1024: None,
        })
    }
    fn check(&self) -> Result<(), DurabilityError> {
        if self.poisoned {
            Err(DurabilityError::Poisoned)
        } else {
            Ok(())
        }
    }
    fn append(
        &mut self,
        phase: TransportSequencePhase1014,
        proposal: TransportSequenceProposal1014,
        observation: Option<TransportTargetObservation1014>,
        preimage: &[u8],
        evidence: &[u8],
    ) -> Result<TransportSequenceRecord1014, DurabilityError> {
        self.check()?;
        let index = self
            .state
            .index
            .checked_add(1)
            .ok_or_else(|| invalid("transport ledger event overflow"))?;
        let r = TransportSequenceRecord1014::create(
            index,
            self.state.event_head,
            phase,
            proposal,
            observation,
            &self.pins,
            &self.signer,
        )?;
        self.state.validate(&r)?;
        if phase == TransportSequencePhase1014::TargetCommitted {
            if !preimage.is_empty() || !evidence.is_empty() {
                return Err(invalid("target commit duplicate material"));
            }
        } else {
            verify_target1019(&r.proposal, preimage, evidence, &self.pins, &self.roster)?;
        }
        let mut event = b"TEV9".to_vec();
        event.extend_from_slice(r.encode());
        append_material1019(&mut event, preimage, evidence);
        if let Err(e) = durable_new(&self.dir, &event_name(index), &event) {
            self.poisoned = true;
            return Err(e);
        }
        self.state.apply(r.clone());
        Ok(r)
    }
    pub fn propose(
        &mut self,
        proposal: &TransportSequenceAdmission1017,
    ) -> Result<TransportSequenceRecord1014, DurabilityError> {
        self.check()?;
        let admission = TransportSequenceAdmission1017::decode(proposal.encode(), &self.pins)?;
        let p = admission.proposal().clone();
        #[cfg(target_os = "linux")]
        self.check_managed_proposal1024(&p)?;
        if let Some(r) = self.state.committed.get(&p.sequence()) {
            return if r.proposal == p {
                if self.retained_material1019(r)?
                    != (
                        admission.preimage().to_vec(),
                        admission.evidence1019().to_vec(),
                    )
                {
                    return Err(invalid("transport historical preimage differs"));
                }
                Ok(r.clone())
            } else {
                Err(invalid("transport historical sequence already bound"))
            };
        }
        if let Some(r) = &self.state.pending {
            return if r.proposal == p {
                if self.retained_material1019(r)?
                    != (
                        admission.preimage().to_vec(),
                        admission.evidence1019().to_vec(),
                    )
                {
                    return Err(invalid("transport pending preimage differs"));
                }
                Ok(r.clone())
            } else {
                Err(invalid("transport lane has unresolved target"))
            };
        }
        let phase = if p.is_target() {
            TransportSequencePhase1014::Prepared
        } else {
            TransportSequencePhase1014::Ordinary
        };
        self.append(
            phase,
            p,
            None,
            admission.preimage(),
            admission.evidence1019(),
        )
    }
    pub fn commit_target(
        &mut self,
        observation: &TransportTargetObservation1014,
    ) -> Result<TransportSequenceRecord1014, DurabilityError> {
        self.check()?;
        #[cfg(target_os = "linux")]
        self.check_managed_commit1024()?;
        let o = TransportTargetObservation1014::decode(observation.encode(), &self.pins)?;
        if let Some(r) = self
            .state
            .observations
            .get(&o.reservation())
            .and_then(|s| self.state.committed.get(s))
        {
            return if r.observation.as_ref() == Some(&o) {
                self.retained_preimage1017(r)?;
                Ok(r.clone())
            } else {
                Err(invalid("transport historical observation changed"))
            };
        }
        let p = self
            .state
            .pending
            .as_ref()
            .ok_or_else(|| invalid("transport target has no reservation"))?;
        if p.head() != o.reservation() {
            return Err(invalid("transport observation wrong reservation"));
        }
        self.retained_preimage1017(p)?;
        self.append(
            TransportSequencePhase1014::TargetCommitted,
            p.proposal.clone(),
            Some(o),
            &[],
            &[],
        )
    }
    fn retained_preimage1017(
        &self,
        record: &TransportSequenceRecord1014,
    ) -> Result<Vec<u8>, DurabilityError> {
        Ok(self.retained_material1019(record)?.0)
    }
    fn retained_material1019(
        &self,
        record: &TransportSequenceRecord1014,
    ) -> Result<(Vec<u8>, Vec<u8>), DurabilityError> {
        let (disk, preimage, evidence) = read_event1017(
            &self.dir.join(event_name(record.index())),
            &self.pins,
            &self.roster,
        )?;
        if &disk != record {
            return Err(invalid("transport retained event differs"));
        }
        if record.phase != TransportSequencePhase1014::TargetCommitted {
            return Ok((preimage, evidence));
        }
        let original = self
            .state
            .prepared
            .get(&record.proposal.sequence())
            .ok_or_else(|| invalid("missing transport prepare preimage"))?;
        let (disk, preimage, evidence) = read_event1017(
            &self.dir.join(event_name(original.index())),
            &self.pins,
            &self.roster,
        )?;
        if &disk != original {
            return Err(invalid("transport retained prepare differs"));
        }
        Ok((preimage, evidence))
    }
    pub fn observe(
        &self,
        query: &TransportSequenceQuery1014,
    ) -> Result<TransportSequenceReply1014, DurabilityError> {
        self.check()?;
        let q = TransportSequenceQuery1014::decode(query.encode(), &self.pins)?;
        let (local_sequence, local_head) = q.checkpoint();
        if local_sequence != 0 {
            let local = self
                .state
                .committed
                .get(&local_sequence)
                .filter(|r| r.head() == local_head)
                .ok_or_else(|| {
                    invalid("transport query checkpoint not in independent committed history")
                })?;
            self.retained_preimage1017(local)?;
        }
        let r = self.state.committed.get(&q.sequence()).or_else(|| {
            self.state
                .pending
                .as_ref()
                .filter(|p| p.proposal.sequence() == q.sequence())
        });
        let mut b = b"TSA9".to_vec();
        b.extend_from_slice(&self.pins.commitment());
        b.extend_from_slice(&sha256(q.encode()).0);
        b.extend_from_slice(&self.state.highwater.to_le_bytes());
        b.extend_from_slice(&self.state.committed_head);
        b.extend_from_slice(&self.state.index.to_le_bytes());
        b.extend_from_slice(&self.state.event_head);
        b.push(u8::from(r.is_some()));
        match r {
            Some(r) => b.extend_from_slice(r.encode()),
            None => b.resize(b.len() + RECORD_LEN, 0),
        }
        if let Some(r) = r.filter(|r| r.phase == TransportSequencePhase1014::TargetCommitted) {
            let prepared = self
                .state
                .prepared
                .get(&r.proposal.sequence())
                .ok_or_else(|| invalid("transport committed target lost original prepare"))?;
            b.extend_from_slice(prepared.encode());
        } else {
            b.resize(b.len() + RECORD_LEN, 0);
        }
        let (preimage, evidence) = match r {
            Some(r) => self.retained_material1019(r)?,
            None => (Vec::new(), Vec::new()),
        };
        append_material1019(&mut b, &preimage, &evidence);
        let s = sign(REPLY_DOMAIN, &b, &self.signer);
        b.extend_from_slice(&s);
        TransportSequenceReply1014::decode(&b, &q, &self.pins)
    }
}

#[derive(Clone, Debug)]
pub struct TransportSequenceQuery1014 {
    bytes: Vec<u8>,
}
impl TransportSequenceQuery1014 {
    /// Genesis observation. Never use this to assert that a nonempty local
    /// transport journal belongs to this independently committed history.
    pub fn new(
        pins: &TransportLanePins1014,
        sequence: u64,
        reader: &SigningKey,
    ) -> Result<Self, DurabilityError> {
        Self::make(pins, sequence, (0, ZERO), reader)
    }
    /// The checkpoint must be the exact externally signed commit retained by
    /// the local journal, not a caller-inferred high-water or a remote substitute.
    pub fn from_checkpoint(
        pins: &TransportLanePins1014,
        sequence: u64,
        checkpoint: &TransportSequenceRecord1014,
        reader: &SigningKey,
    ) -> Result<Self, DurabilityError> {
        let checkpoint = TransportSequenceRecord1014::decode(checkpoint.encode(), pins)?;
        if checkpoint.phase == TransportSequencePhase1014::Prepared {
            return Err(invalid("transport checkpoint is not committed"));
        }
        Self::make(
            pins,
            sequence,
            (checkpoint.proposal.sequence(), checkpoint.head()),
            reader,
        )
    }
    fn make(
        pins: &TransportLanePins1014,
        sequence: u64,
        checkpoint: (u64, [u8; 32]),
        reader: &SigningKey,
    ) -> Result<Self, DurabilityError> {
        let mut nonce = ZERO;
        getrandom::fill(&mut nonce).map_err(|_| invalid("transport sequence query entropy"))?;
        let mut b = b"TSQ9".to_vec();
        b.extend_from_slice(&pins.commitment());
        b.extend_from_slice(&sequence.to_le_bytes());
        b.extend_from_slice(&checkpoint.0.to_le_bytes());
        b.extend_from_slice(&checkpoint.1);
        b.extend_from_slice(&nonce);
        let s = sign(QUERY_DOMAIN, &b, reader);
        b.extend_from_slice(&s);
        Self::decode(&b, pins)
    }
    pub(crate) fn decode(b: &[u8], pins: &TransportLanePins1014) -> Result<Self, DurabilityError> {
        if b.len() != QUERY_LEN
            || &b[..4] != b"TSQ9"
            || array::<32>(b, 4) != pins.commitment()
            || array::<32>(b, 84) == ZERO
            || number(b, 36) == 0
            || (number(b, 44) == 0) != (array::<32>(b, 52) == ZERO)
        {
            return Err(invalid("transport sequence query shape"));
        }
        let body = &b[..QUERY_LEN - 64];
        let signature = array(b, QUERY_LEN - 64);
        if verify(QUERY_DOMAIN, body, signature, pins.receiver_key).is_err() {
            verify(QUERY_DOMAIN, body, signature, pins.custodian_key)?;
        }
        Ok(Self { bytes: b.to_vec() })
    }
    pub(crate) fn verify_receiver1015(
        &self,
        pins: &TransportLanePins1014,
    ) -> Result<(), DurabilityError> {
        verify(
            QUERY_DOMAIN,
            &self.bytes[..QUERY_LEN - 64],
            array(&self.bytes, QUERY_LEN - 64),
            pins.receiver_key,
        )
    }
    pub fn encode(&self) -> &[u8] {
        &self.bytes
    }
    pub fn sequence(&self) -> u64 {
        number(&self.bytes, 36)
    }
    pub fn checkpoint(&self) -> (u64, [u8; 32]) {
        (number(&self.bytes, 44), array(&self.bytes, 52))
    }
}

/// A pure validation result. It does not modify a local journal or grant
/// permission to publish/release. The local durable checkpoint is still required.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransportTargetRecovery1014 {
    HistoricalSlot,
    ExactNextCommit,
}

#[derive(Clone, Debug)]
pub struct TransportSequenceReply1014 {
    bytes: Vec<u8>,
    pub highwater: u64,
    pub committed_head: [u8; 32],
    pub record: Option<TransportSequenceRecord1014>,
    prepared: Option<TransportSequenceRecord1014>,
}
impl TransportSequenceReply1014 {
    pub fn decode(
        b: &[u8],
        q: &TransportSequenceQuery1014,
        pins: &TransportLanePins1014,
    ) -> Result<Self, DurabilityError> {
        TransportSequenceQuery1014::decode(q.encode(), pins)?;
        if b.len() < REPLY_LEN
            || b.len() > REPLY_LEN + MAX_FRAME1017 + MAX_EVIDENCE1019
            || &b[..4] != b"TSA9"
            || array::<32>(b, 4) != pins.commitment()
            || array::<32>(b, 36) != sha256(q.encode()).0
        {
            return Err(invalid("transport sequence reply challenge mismatch"));
        }
        let (preimage, evidence) = material1019(&b[149 + 2 * RECORD_LEN..b.len() - 64])?;
        verify(
            REPLY_DOMAIN,
            &b[..b.len() - 64],
            array(b, b.len() - 64),
            pins.authority_key,
        )?;
        let highwater = number(b, 68);
        let committed_head = array::<32>(b, 76);
        let index = number(b, 108);
        let event_head = array::<32>(b, 116);
        let (local_sequence, local_head) = q.checkpoint();
        if (highwater == 0) != (committed_head == ZERO)
            || (index == 0) != (event_head == ZERO)
            || highwater < local_sequence
            || (highwater == local_sequence && committed_head != local_head)
        {
            return Err(invalid("transport reply invalid head"));
        }
        let raw = &b[149..149 + RECORD_LEN];
        let record = match b[148] {
            0 if raw.iter().all(|x| *x == 0) => None,
            1 => Some(TransportSequenceRecord1014::decode(raw, pins)?),
            _ => return Err(invalid("transport reply invalid record flag")),
        };
        if let Some(r) = &record {
            if r.proposal.sequence() != q.sequence()
                || (q.sequence() == local_sequence && r.head() != local_head)
                || r.index() > index
                || (r.index() == index && r.head() != event_head)
                || if r.phase == TransportSequencePhase1014::Prepared {
                    r.proposal.sequence() <= highwater
                        || r.head() != event_head
                        || r.proposal.previous() != committed_head
                } else {
                    r.proposal.sequence() > highwater
                        || (r.proposal.sequence() == highwater && r.head() != committed_head)
                }
            {
                return Err(invalid("transport reply inconsistent record"));
            }
        }
        if q.sequence() == local_sequence && record.is_none() {
            return Err(invalid("transport reply omitted exact checkpoint"));
        }
        let raw_prepare = &b[149 + RECORD_LEN..149 + 2 * RECORD_LEN];
        let prepared = if let Some(committed) = record
            .as_ref()
            .filter(|r| r.phase == TransportSequencePhase1014::TargetCommitted)
        {
            let p = TransportSequenceRecord1014::decode(raw_prepare, pins)?;
            if p.phase != TransportSequencePhase1014::Prepared
                || p.proposal != committed.proposal
                || p.previous_event() != p.proposal.previous()
                || p.index().checked_add(1) != Some(committed.index())
                || p.head() != committed.previous_event()
                || committed
                    .observation
                    .as_ref()
                    .is_none_or(|o| o.reservation() != p.head())
            {
                return Err(invalid("transport reply exact prepared pair mismatch"));
            }
            Some(p)
        } else {
            if raw_prepare.iter().any(|x| *x != 0) {
                return Err(invalid("transport reply unexpected auxiliary prepare"));
            }
            None
        };
        if let Some(r) = &record {
            r.proposal.verify_material1025(preimage, evidence, pins)?;
        } else if !preimage.is_empty() || !evidence.is_empty() {
            return Err(invalid("transport absent reply includes material"));
        }
        Ok(Self {
            bytes: b.to_vec(),
            highwater,
            committed_head,
            record,
            prepared,
        })
    }
    pub fn encode(&self) -> &[u8] {
        &self.bytes
    }
    pub fn preimage1017(&self) -> &[u8] {
        material1019(&self.bytes[149 + 2 * RECORD_LEN..self.bytes.len() - 64])
            .expect("validated reply")
            .0
    }
    pub fn evidence1019(&self) -> &[u8] {
        material1019(&self.bytes[149 + 2 * RECORD_LEN..self.bytes.len() - 64])
            .expect("validated reply")
            .1
    }
    pub fn verify_retained_target1019(
        &self,
        query: &TransportSequenceQuery1014,
        pins: &TransportLanePins1014,
        roster: &[TransportTargetPins1019],
    ) -> Result<crate::VerifiedWsfrTargetEvidence1014, DurabilityError> {
        validate_roster1019(pins, roster)?;
        let exact = Self::decode(self.encode(), query, pins)?;
        let record = exact
            .record
            .as_ref()
            .ok_or_else(|| invalid("transport reply lacks target record"))?;
        verify_target1019(
            &record.proposal,
            exact.preimage1017(),
            exact.evidence1019(),
            pins,
            roster,
        )?
        .ok_or_else(|| invalid("transport reply is not verified real target evidence"))
    }
    pub fn signed_frame1017(&self) -> Result<SignedReplicationTransportFrame, DurabilityError> {
        decode_retained_transport1017(self.preimage1017())
    }
    /// Original authority-signed Prepared event, retained across subsequent commits.
    /// This is historical evidence, not a publication permit.
    pub fn prepared1016(&self) -> Option<&TransportSequenceRecord1014> {
        self.prepared.as_ref()
    }
    pub(crate) fn quiescent1015(&self) -> bool {
        array::<32>(&self.bytes, 116) == self.committed_head
    }
    /// Verify exact independent commit evidence for one target. Historical
    /// backfill is allowed by this *validator* only when the remote proves the
    /// exact retained local committed head. Forward repair is exactly one commit,
    /// never a jump over intervening ordinary or target effects.
    pub fn classify_target_recovery(
        &self,
        q: &TransportSequenceQuery1014,
        pins: &TransportLanePins1014,
        proposal: &TransportSequenceProposal1014,
        installed: [u8; 32],
        result: [u8; 32],
    ) -> Result<TransportTargetRecovery1014, DurabilityError> {
        let verified = Self::decode(self.encode(), q, pins)?;
        let record = verified
            .record
            .ok_or_else(|| invalid("transport target recovery lacks independent record"))?;
        if record.phase != TransportSequencePhase1014::TargetCommitted
            || &record.proposal != proposal
            || record
                .observation
                .as_ref()
                .is_none_or(|o| o.installed() != installed || o.result() != result)
        {
            return Err(invalid("transport target recovery exact evidence differs"));
        }
        let (local_sequence, local_head) = q.checkpoint();
        if proposal.sequence() <= local_sequence {
            Ok(TransportTargetRecovery1014::HistoricalSlot)
        } else if proposal.previous() == local_head {
            Ok(TransportTargetRecovery1014::ExactNextCommit)
        } else {
            Err(invalid(
                "transport target recovery would jump committed prefix",
            ))
        }
    }
}

/// Fixed bounded one-request TCP service. All mutating requests are exact
/// replayable signed objects; observations require fresh receiver challenge.
pub struct TcpTransportSequenceServer1014 {
    listener: TcpListener,
    ledger: TransportSequenceLedger1014,
}
impl TcpTransportSequenceServer1014 {
    pub fn new(listener: TcpListener, ledger: TransportSequenceLedger1014) -> Self {
        Self { listener, ledger }
    }
    pub fn serve_one(&mut self) -> Result<(), DurabilityError> {
        let (mut stream, _) = self.listener.accept()?;
        stream.set_read_timeout(Some(Duration::from_secs(5)))?;
        stream.set_write_timeout(Some(Duration::from_secs(5)))?;
        stream.set_nodelay(true)?;
        let outcome = (|| {
            let mut magic = [0; 4];
            stream.read_exact(&mut magic)?;
            let len = match &magic {
                b"TAP9" => 0,
                b"TSO9" => OBSERVATION_LEN,
                b"TSQ9" => QUERY_LEN,
                #[cfg(target_os = "linux")]
                b"TAQ4" => 4 + QUERY_LEN,
                _ => return Err(invalid("transport sequence RPC magic")),
            };
            let mut b = magic.to_vec();
            if len == 0 {
                b.resize(12 + PROPOSAL_LEN, 0);
                stream.read_exact(&mut b[4..])?;
                let frame_len = u32::from_le_bytes(array(&b, 4 + PROPOSAL_LEN)) as usize;
                let evidence_len = u32::from_le_bytes(array(&b, 8 + PROPOSAL_LEN)) as usize;
                let proposal = TransportSequenceProposal1014::decode(
                    &b[4..4 + PROPOSAL_LEN],
                    &self.ledger.pins,
                )?;
                if frame_len == 0
                    || !bounded_material1025(frame_len, evidence_len)
                    || evidence_len > proposal.evidence_budget1025()
                {
                    return Err(invalid("transport admission exceeds bound"));
                }
                (&mut stream)
                    .take((frame_len + evidence_len) as u64)
                    .read_to_end(&mut b)?;
                if b.len() != 12 + PROPOSAL_LEN + frame_len + evidence_len {
                    return Err(invalid("transport admission truncated"));
                }
            } else {
                b.resize(len, 0);
                stream.read_exact(&mut b[4..])?;
            }
            let mut extra = [0; 1];
            if stream.read(&mut extra)? != 0 {
                return Err(invalid("transport sequence RPC trailing bytes"));
            }
            match &magic {
                b"TAP9" => {
                    let p = TransportSequenceAdmission1017::decode(&b, &self.ledger.pins)?;
                    Ok(self.ledger.propose(&p)?.encode().to_vec())
                }
                b"TSO9" => {
                    let o = TransportTargetObservation1014::decode(&b, &self.ledger.pins)?;
                    Ok(self.ledger.commit_target(&o)?.encode().to_vec())
                }
                #[cfg(target_os = "linux")]
                b"TAQ4" => {
                    let q = TransportSequenceQuery1014::decode(&b[4..], &self.ledger.pins)?;
                    self.ledger.observe_managed_target1024(&q)
                }
                _ => {
                    let q = TransportSequenceQuery1014::decode(&b, &self.ledger.pins)?;
                    Ok(self.ledger.observe(&q)?.encode().to_vec())
                }
            }
        })();
        match outcome {
            Ok(b) => {
                #[cfg(test)]
                if std::env::var_os("CFMD_CONT1021_DROP_PREPARE_RESPONSE").is_some()
                    && TransportSequenceRecord1014::decode(&b, &self.ledger.pins)
                        .is_ok_and(|r| r.phase == TransportSequencePhase1014::Prepared)
                {
                    return Ok(());
                }
                stream.write_all(&[1])?;
                stream.write_all(&b)?;
            }
            Err(_) => stream.write_all(&[0])?,
        }
        Ok(())
    }
}
#[derive(Clone, Copy)]
pub struct TcpTransportSequenceClient1014 {
    pub address: SocketAddr,
    pub pins: TransportLanePins1014,
}
impl TcpTransportSequenceClient1014 {
    fn exchange(&self, request: &[u8], len: usize) -> Result<Vec<u8>, DurabilityError> {
        self.exchange_bounded1017(request, len, len)
    }
    fn exchange_bounded1017(
        &self,
        request: &[u8],
        min: usize,
        max: usize,
    ) -> Result<Vec<u8>, DurabilityError> {
        let mut s = TcpStream::connect_timeout(&self.address, Duration::from_secs(5))?;
        s.set_read_timeout(Some(Duration::from_secs(5)))?;
        s.set_write_timeout(Some(Duration::from_secs(5)))?;
        s.set_nodelay(true)?;
        s.write_all(request)?;
        s.shutdown(std::net::Shutdown::Write)?;
        let mut flag = [0; 1];
        s.read_exact(&mut flag)?;
        if flag != [1] {
            return Err(invalid("transport sequence RPC denied"));
        }
        let mut b = Vec::new();
        s.take(max as u64 + 1).read_to_end(&mut b)?;
        if !(min..=max).contains(&b.len()) {
            return Err(invalid("transport sequence RPC reply shape"));
        }
        Ok(b)
    }
    /// A signed transition receipt is historical evidence, not a fresh permission
    /// to publish. Before side effects, obtain a fresh observation and the
    /// separate custodian gate; a replayed Prepared receipt cannot authorize I/O.
    pub fn propose(
        &self,
        p: &TransportSequenceAdmission1017,
    ) -> Result<TransportSequenceRecord1014, DurabilityError> {
        let r = TransportSequenceRecord1014::decode(
            &self.exchange(p.encode(), RECORD_LEN)?,
            &self.pins,
        )?;
        if &r.proposal != p.proposal() {
            return Err(invalid("transport proposal response mismatch"));
        }
        Ok(r)
    }
    pub fn commit_target(
        &self,
        o: &TransportTargetObservation1014,
    ) -> Result<TransportSequenceRecord1014, DurabilityError> {
        let r = TransportSequenceRecord1014::decode(
            &self.exchange(o.encode(), RECORD_LEN)?,
            &self.pins,
        )?;
        if r.phase != TransportSequencePhase1014::TargetCommitted
            || r.observation.as_ref() != Some(o)
        {
            return Err(invalid("transport target commit response mismatch"));
        }
        Ok(r)
    }
    pub fn observe(
        &self,
        q: &TransportSequenceQuery1014,
    ) -> Result<TransportSequenceReply1014, DurabilityError> {
        TransportSequenceReply1014::decode(
            &self.exchange_bounded1017(
                q.encode(),
                REPLY_LEN,
                REPLY_LEN + MAX_FRAME1017 + MAX_EVIDENCE1019,
            )?,
            q,
            &self.pins,
        )
    }
}

#[cfg(all(test, target_os = "linux"))]
fn crash(name: &str, boundary: &str) {
    if std::env::var("CFMD_CONT1014_KILL").ok().as_deref() == Some(&format!("{name}:{boundary}")) {
        let status = std::process::Command::new("kill")
            .arg("-9")
            .arg(std::process::id().to_string())
            .status()
            .unwrap();
        assert!(status.success());
        std::process::abort();
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::{
        ReplicaId, ReplicationBranchId, ReplicationClusterId, ReplicationHeartbeat,
        ReplicationPeerEvidence, ReplicationSourceIssue834, ReplicationTransportFrame,
        ReplicationTransportPayload, SignedReplicationPeerEvidence,
        replication_peer_evidence_signing_message,
    };
    use kernel_auth::{Sha256Digest, key_id};
    use kernel_types::RevisionId;
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    struct Fixture {
        root: PathBuf,
        pins: TransportLanePins1014,
        sender: SigningKey,
        receiver: SigningKey,
        custodian: SigningKey,
        authority: SigningKey,
    }
    impl Fixture {
        fn keys(root: PathBuf) -> Self {
            let sender = SigningKey::from_bytes(&[41; 32]);
            let receiver = SigningKey::from_bytes(&[42; 32]);
            let custodian = SigningKey::from_bytes(&[43; 32]);
            let authority = SigningKey::from_bytes(&[44; 32]);
            let pins = TransportLanePins1014 {
                cluster: [45; 32],
                epoch: 3,
                sender: 2,
                membership_epoch: 4,
                sender_key: sender.verifying_key().to_bytes(),
                receiver_key: receiver.verifying_key().to_bytes(),
                custodian_key: custodian.verifying_key().to_bytes(),
                authority_key: authority.verifying_key().to_bytes(),
                target_roster_commitment1019: test_roster1019(),
            };
            Self {
                root,
                pins,
                sender,
                receiver,
                custodian,
                authority,
            }
        }
        fn new() -> Self {
            let root = std::env::temp_dir().join(format!(
                "cfmd-transport1014-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&root).unwrap();
            Self::keys(root)
        }
        fn path(&self) -> PathBuf {
            self.root.join("authority")
        }
        fn provision(&self) -> TransportSequenceLedger1014 {
            TransportSequenceLedger1014::provision(&self.path(), self.pins, self.authority.clone())
                .unwrap()
        }
        fn open(&self) -> TransportSequenceLedger1014 {
            TransportSequenceLedger1014::open(&self.path(), self.pins, self.authority.clone())
                .unwrap()
        }
        fn frame(&self, seq: u64, tick: u64, target: bool) -> SignedReplicationTransportFrame {
            let cluster = ReplicationClusterId(self.pins.cluster);
            let sender = ReplicaId::new(self.pins.sender);
            let payload = if target {
                let evidence = ReplicationPeerEvidence::SourceIssue(ReplicationSourceIssue834 {
                    origin: sender,
                    branch: ReplicationBranchId::new(19),
                    membership_epoch: 4,
                    source_generation: tick,
                    checkpoint_revision: RevisionId::new(1),
                    manifest_root: Sha256Digest([21; 32]),
                    semantic_digest: Sha256Digest([22; 32]),
                    physical_digest: Sha256Digest([23; 32]),
                    retained_suffix_digest: Sha256Digest([24; 32]),
                });
                let signer = key_id(&self.pins.sender_key);
                let signature = self
                    .sender
                    .sign(
                        &replication_peer_evidence_signing_message(
                            cluster,
                            self.pins.epoch,
                            signer,
                            &evidence,
                        )
                        .unwrap(),
                    )
                    .to_bytes();
                ReplicationTransportPayload::PeerEvidence(SignedReplicationPeerEvidence {
                    trust_epoch: self.pins.epoch,
                    signer,
                    evidence,
                    signature,
                })
            } else {
                ReplicationTransportPayload::Heartbeat(ReplicationHeartbeat {
                    membership_epoch: 4,
                    term: 1,
                    logical_tick: tick,
                })
            };
            let frame = ReplicationTransportFrame {
                cluster,
                trust_epoch: self.pins.epoch,
                sender,
                sequence: seq,
                payload,
            };
            let signature = self
                .sender
                .sign(&replication_transport_signing_message(&frame).unwrap())
                .to_bytes();
            SignedReplicationTransportFrame { frame, signature }
        }
        fn proposal(
            &self,
            prev: [u8; 32],
            seq: u64,
            tick: u64,
            target: Option<([u8; 32], [u8; 32])>,
        ) -> TransportSequenceAdmission1017 {
            TransportSequenceAdmission1017::new(
                &self.pins,
                prev,
                &self.frame(seq, tick, target.is_some()),
                target,
                &self.receiver,
            )
            .unwrap()
        }
        fn observation(
            &self,
            reservation: [u8; 32],
            installed: [u8; 32],
            result: [u8; 32],
            signer: &SigningKey,
        ) -> Result<TransportTargetObservation1014, DurabilityError> {
            let mut b = b"TSO9".to_vec();
            for x in [self.pins.commitment(), reservation, installed, result] {
                b.extend_from_slice(&x);
            }
            let message = TransportTargetObservation1014::signing_message(
                &self.pins,
                reservation,
                installed,
                result,
            );
            b.extend_from_slice(&signer.sign(&message).to_bytes());
            TransportTargetObservation1014::decode(&b, &self.pins)
        }
        fn query(&self, seq: u64) -> TransportSequenceQuery1014 {
            TransportSequenceQuery1014::new(&self.pins, seq, &self.receiver).unwrap()
        }
    }
    #[test]
    fn cont1014_exact_sequence_history_and_no_backfill() {
        let f = Fixture::new();
        let mut ledger = f.provision();
        assert!(
            TransportSequenceLedger1014::provision(&f.path(), f.pins, f.authority.clone()).is_err()
        );
        assert!(TransportSequenceLedger1014::open(&f.path(), f.pins, f.authority.clone()).is_err());
        let p1 = f.proposal(ZERO, 1, 1, None);
        let r1 = ledger.propose(&p1).unwrap();
        assert_eq!(r1.phase, TransportSequencePhase1014::Ordinary);
        let backfill = f.proposal(ZERO, 1, 1, Some(([50; 32], [51; 32])));
        assert!(ledger.propose(&backfill).is_err());
        assert!(
            ledger
                .commit_target(
                    &f.observation(r1.head(), [52; 32], [53; 32], &f.custodian)
                        .unwrap()
                )
                .is_err()
        );
        let p2 = f.proposal(r1.head(), 2, 2, Some(([50; 32], [51; 32])));
        let signed = f.frame(2, 2, true);
        let mut canonical = b"CFMD/OWNER-TRANSPORT-CONTRACT/1011/V1\0".to_vec();
        canonical.extend_from_slice(&replication_transport_signing_message(&signed.frame).unwrap());
        canonical.extend_from_slice(&signed.signature);
        assert_eq!(p2.frame_digest(), sha256(&canonical).0);
        let prepared = ledger.propose(&p2).unwrap();
        assert_eq!(prepared.phase, TransportSequencePhase1014::Prepared);
        assert_eq!(ledger.propose(&p2).unwrap(), prepared);
        assert!(ledger.propose(&f.proposal(r1.head(), 3, 3, None)).is_err());
        assert!(
            ledger
                .propose(&f.proposal(r1.head(), 2, 3, Some(([50; 32], [51; 32]))))
                .is_err()
        );
        assert!(
            f.observation(prepared.head(), [52; 32], [53; 32], &f.receiver)
                .is_err()
        );
        assert!(
            ledger
                .commit_target(
                    &f.observation([99; 32], [52; 32], [53; 32], &f.custodian)
                        .unwrap()
                )
                .is_err()
        );
        let q2 = f.query(2);
        let pending = ledger.observe(&q2).unwrap();
        assert_eq!(pending.highwater, 1);
        assert_eq!(pending.record, Some(prepared.clone()));
        let q3 = f.query(2);
        assert!(TransportSequenceReply1014::decode(pending.encode(), &q3, &f.pins).is_err());
        drop(ledger);
        let mut ledger = f.open();
        assert_eq!(ledger.propose(&p2).unwrap(), prepared);
        let o = f
            .observation(prepared.head(), [52; 32], [53; 32], &f.custodian)
            .unwrap();
        let r2 = ledger.commit_target(&o).unwrap();
        assert_eq!(r2.phase, TransportSequencePhase1014::TargetCommitted);
        assert_eq!(ledger.commit_target(&o).unwrap(), r2);
        assert!(
            ledger
                .commit_target(
                    &f.observation(prepared.head(), [52; 32], [54; 32], &f.custodian)
                        .unwrap()
                )
                .is_err()
        );
        assert!(
            ledger
                .propose(&f.proposal(r2.head(), 3, 3, Some(([50; 32], [55; 32]))))
                .is_err()
        );
        assert!(ledger.propose(&f.proposal(r1.head(), 4, 3, None)).is_err());
        let p3 = f.proposal(r2.head(), 4, 4, None);
        let r3 = ledger.propose(&p3).unwrap();
        assert!(ledger.propose(&f.proposal(r2.head(), 3, 3, None)).is_err());
        assert_eq!(ledger.propose(&p2).unwrap(), r2);
        assert_eq!(ledger.commit_target(&o).unwrap(), r2);
        drop(ledger);
        let ledger = f.open();
        let historical = ledger.observe(&f.query(2)).unwrap();
        assert_eq!(historical.highwater, 4);
        assert_eq!(historical.committed_head, r3.head());
        assert_eq!(historical.record, Some(r2));
        assert_eq!(ledger.observe(&f.query(1)).unwrap().record, Some(r1));
        assert!(ledger.observe(&f.query(3)).unwrap().record.is_none());
        assert!(ledger.observe(&f.query(5)).unwrap().record.is_none());
        drop(ledger);
        let path = f.path().join(event_name(2));
        let bytes = fs::read(&path).unwrap();
        fs::remove_file(&path).unwrap();
        assert!(TransportSequenceLedger1014::open(&f.path(), f.pins, f.authority.clone()).is_err());
        let mut corrupt = bytes.clone();
        corrupt[45] ^= 1;
        fs::write(&path, corrupt).unwrap();
        assert!(TransportSequenceLedger1014::open(&f.path(), f.pins, f.authority.clone()).is_err());
        fs::write(&path, bytes).unwrap();
        drop(f.open());
        let mut other = f.pins;
        other.custodian_key = SigningKey::from_bytes(&[99; 32]).verifying_key().to_bytes();
        assert!(TransportSequenceLedger1014::open(&f.path(), other, f.authority.clone()).is_err());
        fs::remove_file(f.path().join(PINS)).unwrap();
        assert!(TransportSequenceLedger1014::open(&f.path(), f.pins, f.authority.clone()).is_err());
        assert!(
            TransportSequenceLedger1014::provision(&f.path(), f.pins, f.authority.clone()).is_err()
        );
        fs::remove_dir_all(f.root).unwrap();
    }

    #[test]
    fn cont1014_exact_prefix_recovery_denies_same_highwater_fork_and_skips() {
        let f = Fixture::new();
        let mut ledger = f.provision();
        let r1 = ledger.propose(&f.proposal(ZERO, 1, 1, None)).unwrap();
        let p2 = f.proposal(r1.head(), 2, 2, Some(([50; 32], [51; 32])));
        let prep = ledger.propose(&p2).unwrap();
        let obs = f
            .observation(prep.head(), [52; 32], [53; 32], &f.custodian)
            .unwrap();
        let r2 = ledger.commit_target(&obs).unwrap();
        let r3 = ledger.propose(&f.proposal(r2.head(), 3, 3, None)).unwrap();
        let q = TransportSequenceQuery1014::from_checkpoint(&f.pins, 2, &r3, &f.receiver).unwrap();
        let reply = ledger.observe(&q).unwrap();
        assert_eq!(
            reply
                .classify_target_recovery(&q, &f.pins, &p2, [52; 32], [53; 32])
                .unwrap(),
            TransportTargetRecovery1014::HistoricalSlot
        );
        assert!(
            reply
                .classify_target_recovery(&q, &f.pins, &p2, [52; 32], [54; 32])
                .is_err()
        );
        let q = TransportSequenceQuery1014::from_checkpoint(&f.pins, 2, &r1, &f.custodian).unwrap();
        assert_eq!(
            ledger
                .observe(&q)
                .unwrap()
                .classify_target_recovery(&q, &f.pins, &p2, [52; 32], [53; 32])
                .unwrap(),
            TransportTargetRecovery1014::ExactNextCommit
        );
        let genesis = f.query(2);
        assert!(
            ledger
                .observe(&genesis)
                .unwrap()
                .classify_target_recovery(&genesis, &f.pins, &p2, [52; 32], [53; 32])
                .is_err()
        );
        assert!(
            TransportSequenceQuery1014::from_checkpoint(&f.pins, 2, &prep, &f.receiver).is_err()
        );
        let fork_dir = f.root.join("fork");
        let mut fork =
            TransportSequenceLedger1014::provision(&fork_dir, f.pins, f.authority.clone()).unwrap();
        let fr1 = fork.propose(&f.proposal(ZERO, 1, 99, None)).unwrap();
        let fr2 = fork.propose(&f.proposal(fr1.head(), 2, 98, None)).unwrap();
        let fr3 = fork.propose(&f.proposal(fr2.head(), 3, 97, None)).unwrap();
        assert_ne!(fr3.head(), r3.head());
        let q = TransportSequenceQuery1014::from_checkpoint(&f.pins, 2, &r3, &f.receiver).unwrap();
        assert!(fork.observe(&q).is_err());
        let q = TransportSequenceQuery1014::from_checkpoint(&f.pins, 2, &fr3, &f.receiver).unwrap();
        assert!(ledger.observe(&q).is_err());
        assert!(
            fork.observe(&q)
                .unwrap()
                .classify_target_recovery(&q, &f.pins, &p2, [52; 32], [53; 32])
                .is_err()
        );
        drop(fork);
        drop(ledger);
        fs::remove_dir_all(f.root).unwrap();
    }

    #[test]
    fn cont1014_transport_sequence_tcp_signatures_and_replay() {
        let f = Fixture::new();
        let ledger = f.provision();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let client = TcpTransportSequenceClient1014 {
            address: listener.local_addr().unwrap(),
            pins: f.pins,
        };
        let worker = std::thread::spawn(move || {
            let mut server = TcpTransportSequenceServer1014::new(listener, ledger);
            for _ in 0..9 {
                server.serve_one().unwrap();
            }
        });
        let a = f.proposal(ZERO, 1, 1, None);
        let r1 = client.propose(&a).unwrap();
        assert!(
            client
                .propose(&f.proposal(ZERO, 1, 2, Some(([50; 32], [51; 32]))))
                .is_err()
        );
        let p = f.proposal(r1.head(), 2, 2, Some(([50; 32], [51; 32])));
        let r = client.propose(&p).unwrap();
        let mut forged = r.encode().to_vec();
        forged[RECORD_LEN - 1] ^= 1;
        assert!(TransportSequenceRecord1014::decode(&forged, &f.pins).is_err());
        assert!(client.propose(&f.proposal(r1.head(), 3, 3, None)).is_err());
        let q = f.query(2);
        let reply = client.observe(&q).unwrap();
        assert_eq!(reply.record, Some(r.clone()));
        let mut trailing = q.encode().to_vec();
        trailing.push(0);
        assert!(client.exchange(&trailing, REPLY_LEN).is_err());
        assert!(TransportSequenceReply1014::decode(reply.encode(), &f.query(2), &f.pins).is_err());
        let o = f
            .observation(r.head(), [52; 32], [53; 32], &f.custodian)
            .unwrap();
        let committed = client.commit_target(&o).unwrap();
        let r3 = client
            .propose(&f.proposal(committed.head(), 3, 3, None))
            .unwrap();
        let reply = client.observe(&f.query(2)).unwrap();
        assert_eq!(reply.highwater, 3);
        assert_eq!(reply.committed_head, r3.head());
        assert_eq!(reply.record, Some(committed));
        worker.join().unwrap();
        fs::remove_dir_all(f.root).unwrap();
    }

    #[test]
    fn cont1016_reply_requires_original_signed_prepare_and_canonical_absence() {
        let f = Fixture::new();
        let mut ledger = f.provision();
        let first = ledger.propose(&f.proposal(ZERO, 1, 1, None)).unwrap();
        let p = f.proposal(first.head(), 2, 2, Some(([50; 32], [51; 32])));
        let prepared = ledger.propose(&p).unwrap();
        let pending_q = f.query(2);
        let pending = ledger.observe(&pending_q).unwrap();
        assert_eq!(pending.record.as_ref(), Some(&prepared));
        assert!(pending.prepared1016().is_none());
        let o = f
            .observation(prepared.head(), [52; 32], [53; 32], &f.custodian)
            .unwrap();
        let committed = ledger.commit_target(&o).unwrap();
        let later = ledger
            .propose(&f.proposal(committed.head(), 3, 3, None))
            .unwrap();
        drop(ledger);
        let ledger = f.open();
        let q =
            TransportSequenceQuery1014::from_checkpoint(&f.pins, 2, &later, &f.receiver).unwrap();
        let reply = ledger.observe(&q).unwrap();
        assert_eq!(reply.record.as_ref(), Some(&committed));
        assert_eq!(reply.prepared1016(), Some(&prepared));
        let mut invalid_pairs = 0;
        let verify_bad =
            |base: &TransportSequenceReply1014, q: &TransportSequenceQuery1014, aux: &[u8]| {
                let mut b = base.encode().to_vec();
                b[149 + RECORD_LEN..149 + 2 * RECORD_LEN].copy_from_slice(aux);
                let end = b.len() - 64;
                let signature = sign(REPLY_DOMAIN, &b[..end], &f.authority);
                b[end..].copy_from_slice(&signature);
                assert!(TransportSequenceReply1014::decode(&b, q, &f.pins).is_err());
            };
        let wrong_index = TransportSequenceRecord1014::create(
            7,
            first.head(),
            TransportSequencePhase1014::Prepared,
            p.proposal().clone(),
            None,
            &f.pins,
            &f.authority,
        )
        .unwrap();
        let wrong_previous = TransportSequenceRecord1014::create(
            2,
            [99; 32],
            TransportSequencePhase1014::Prepared,
            p.proposal().clone(),
            None,
            &f.pins,
            &f.authority,
        )
        .unwrap();
        let crossed = TransportSequenceRecord1014::create(
            2,
            first.head(),
            TransportSequencePhase1014::Prepared,
            f.proposal(first.head(), 2, 99, Some(([50; 32], [51; 32])))
                .proposal()
                .clone(),
            None,
            &f.pins,
            &f.authority,
        )
        .unwrap();
        let mut damaged = prepared.encode().to_vec();
        damaged[RECORD_LEN - 1] ^= 1;
        for aux in [
            &vec![0; RECORD_LEN][..],
            first.encode(),
            committed.encode(),
            wrong_index.encode(),
            wrong_previous.encode(),
            crossed.encode(),
            &damaged,
        ] {
            verify_bad(&reply, &q, aux);
            invalid_pairs += 1;
        }
        for seq in [1, 3, 4] {
            let query = f.query(seq);
            let ordinary_or_absent = ledger.observe(&query).unwrap();
            assert!(ordinary_or_absent.prepared1016().is_none());
            verify_bad(&ordinary_or_absent, &query, prepared.encode());
            invalid_pairs += 1;
        }
        verify_bad(&pending, &pending_q, prepared.encode());
        invalid_pairs += 1;
        let replay =
            TransportSequenceQuery1014::from_checkpoint(&f.pins, 2, &later, &f.receiver).unwrap();
        assert!(TransportSequenceReply1014::decode(reply.encode(), &replay, &f.pins).is_err());
        let mut old = q.encode().to_vec();
        old[..4].copy_from_slice(b"TSQ4");
        let sig = sign(QUERY_DOMAIN, &old[..QUERY_LEN - 64], &f.receiver);
        old[QUERY_LEN - 64..].copy_from_slice(&sig);
        assert!(TransportSequenceQuery1014::decode(&old, &f.pins).is_err());
        let mut old_reply = reply.encode().to_vec();
        old_reply[..4].copy_from_slice(b"TSA4");
        let end = old_reply.len() - 64;
        let sig = sign(REPLY_DOMAIN, &old_reply[..end], &f.authority);
        old_reply[end..].copy_from_slice(&sig);
        assert!(TransportSequenceReply1014::decode(&old_reply, &q, &f.pins).is_err());
        println!(
            "CONT1016 authority-resigned invalid auxiliary prepares={invalid_pairs}, replay and old magic denied"
        );
        drop(ledger);
        fs::remove_dir_all(f.root).unwrap();
    }

    fn unchecked_admission1017(
        f: &Fixture,
        frame: &SignedReplicationTransportFrame,
        target: bool,
        preimage: &[u8],
    ) -> Vec<u8> {
        let metadata = TransportSequenceProposal1014::new_metadata1017(
            &f.pins,
            ZERO,
            frame,
            target.then_some(([50; 32], [51; 32])),
            &f.receiver,
            preimage,
            &[],
        )
        .unwrap();
        let mut b = b"TAP9".to_vec();
        b.extend_from_slice(metadata.encode());
        append_material1019(&mut b, preimage, &[]);
        b
    }

    #[test]
    fn cont1017_raw_tcp_mode_and_nested_preimage_denials() {
        let f = Fixture::new();
        let ordinary = f.frame(1, 1, false);
        let source = f.frame(1, 1, true);
        let ordinary_bytes = encode_retained_transport1017(&ordinary).unwrap();
        let source_bytes = encode_retained_transport1017(&source).unwrap();
        let mut bad = vec![
            unchecked_admission1017(&f, &source, false, &source_bytes),
            unchecked_admission1017(&f, &ordinary, true, &ordinary_bytes),
            unchecked_admission1017(&f, &source, true, &ordinary_bytes),
        ];
        let mut raw = unchecked_admission1017(&f, &ordinary, false, &ordinary_bytes);
        bad.push(raw[4..4 + PROPOSAL_LEN].to_vec()); // metadata alone, even correctly signed, is not admission
        let mut old = raw[4..4 + PROPOSAL_LEN].to_vec();
        old[..4].copy_from_slice(b"TSP4");
        bad.push(old);
        raw.pop();
        bad.push(raw);
        let mut raw = unchecked_admission1017(&f, &ordinary, false, &ordinary_bytes);
        raw.push(0);
        bad.push(raw);
        let mut raw = unchecked_admission1017(&f, &ordinary, false, &ordinary_bytes);
        raw[4 + PROPOSAL_LEN..8 + PROPOSAL_LEN].copy_from_slice(&u32::MAX.to_le_bytes());
        raw.truncate(8 + PROPOSAL_LEN);
        bad.push(raw);
        let mut stale = ordinary.clone();
        if let ReplicationTransportPayload::Heartbeat(v) = &mut stale.frame.payload {
            v.membership_epoch += 1;
        }
        stale.signature = f
            .sender
            .sign(&replication_transport_signing_message(&stale.frame).unwrap())
            .to_bytes();
        bad.push(unchecked_admission1017(
            &f,
            &stale,
            false,
            &encode_retained_transport1017(&stale).unwrap(),
        ));
        for fault in 0..3 {
            let mut wrong = source.clone();
            let ReplicationTransportPayload::PeerEvidence(peer) = &mut wrong.frame.payload else {
                unreachable!()
            };
            if fault == 0 {
                let ReplicationPeerEvidence::SourceIssue(v) = &mut peer.evidence else {
                    unreachable!()
                };
                v.origin = ReplicaId::new(f.pins.sender + 1);
            } else if fault == 1 {
                peer.trust_epoch += 1;
            }
            peer.signature = f
                .sender
                .sign(
                    &replication_peer_evidence_signing_message(
                        wrong.frame.cluster,
                        peer.trust_epoch,
                        peer.signer,
                        &peer.evidence,
                    )
                    .unwrap(),
                )
                .to_bytes();
            if fault == 2 {
                peer.signature[0] ^= 1;
            }
            wrong.signature = f
                .sender
                .sign(&replication_transport_signing_message(&wrong.frame).unwrap())
                .to_bytes();
            bad.push(unchecked_admission1017(
                &f,
                &wrong,
                true,
                &encode_retained_transport1017(&wrong).unwrap(),
            ));
        }
        let ledger = f.provision();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let client = TcpTransportSequenceClient1014 {
            address: listener.local_addr().unwrap(),
            pins: f.pins,
        };
        let count = bad.len();
        let worker = std::thread::spawn(move || {
            let mut server = TcpTransportSequenceServer1014::new(listener, ledger);
            for _ in 0..count + 3 {
                server.serve_one().unwrap();
            }
        });
        for (i, raw) in bad.iter().enumerate() {
            assert!(
                client.exchange(raw, RECORD_LEN).is_err(),
                "raw negative admission {i} accepted"
            );
            assert!(
                !f.path().join(event_name(1)).exists(),
                "denied admission persisted {i}"
            );
        }
        let ordinary = f.proposal(ZERO, 1, 1, None);
        let r = client.propose(&ordinary).unwrap();
        let target = f.proposal(r.head(), 2, 2, Some(([50; 32], [51; 32])));
        let t = client.propose(&target).unwrap();
        assert_eq!(t.phase, TransportSequencePhase1014::Prepared);
        assert_eq!(
            client.observe(&f.query(2)).unwrap().preimage1017(),
            target.preimage()
        );
        worker.join().unwrap();
        let ledger = f.open();
        assert_eq!(
            ledger.observe(&f.query(1)).unwrap().preimage1017(),
            ordinary.preimage()
        );
        assert_eq!(
            ledger.observe(&f.query(2)).unwrap().preimage1017(),
            target.preimage()
        );
        println!(
            "CONT1017 raw TCP wrong-mode controls, nested signatures, bounds, old metadata: {count} denials, two cold positive controls"
        );
        drop(ledger);
        fs::remove_dir_all(f.root).unwrap();
    }

    #[test]
    fn cont1017_full_stateful_preimages_and_corrupt_event_replay() {
        let f = Fixture::new();
        let mut ledger = f.provision();
        let voter = ReplicaId::new(f.pins.sender);
        let recovery = ReplicationPeerEvidence::RecoveryAck(crate::ReplicationRecoveryAck {
            voter,
            membership_epoch: f.pins.membership_epoch,
            recovery_term: 2,
            leader: voter,
            locks: (1..=1024)
                .map(|n| crate::ReplicationLockSummary {
                    position: n,
                    term: 1,
                    effect: kernel_change::RevisionEffectId(n as u128),
                    effect_digest: Sha256Digest([0xA1; 32]),
                })
                .collect(),
        });
        let membership =
            ReplicationPeerEvidence::MembershipVote(crate::ReplicationMembershipVote {
                voter,
                previous_membership_epoch: f.pins.membership_epoch,
                term: 2,
                next: crate::ReplicationMembership {
                    epoch: f.pins.membership_epoch + 1,
                    members: (1..=1024).map(ReplicaId::new).collect(),
                    quorum_size: 513,
                },
            });
        let mut head = ZERO;
        let mut expected = Vec::new();
        for (i, evidence) in [recovery, membership].into_iter().enumerate() {
            let mut frame = f.frame(i as u64 + 1, 1, false);
            let signer = key_id(&f.pins.sender_key);
            let signature = f
                .sender
                .sign(
                    &replication_peer_evidence_signing_message(
                        frame.frame.cluster,
                        f.pins.epoch,
                        signer,
                        &evidence,
                    )
                    .unwrap(),
                )
                .to_bytes();
            frame.frame.payload =
                ReplicationTransportPayload::PeerEvidence(SignedReplicationPeerEvidence {
                    trust_epoch: f.pins.epoch,
                    signer,
                    evidence,
                    signature,
                });
            frame.signature = f
                .sender
                .sign(&replication_transport_signing_message(&frame.frame).unwrap())
                .to_bytes();
            assert!(crate::encode_signed_replication_transport_frame(&frame).is_err());
            let p = TransportSequenceAdmission1017::new(&f.pins, head, &frame, None, &f.receiver)
                .unwrap();
            assert!(p.preimage().len() > 8192);
            let r = ledger.propose(&p).unwrap();
            head = r.head();
            expected.push((frame, p.preimage().to_vec()));
        }
        drop(ledger);
        let ledger = f.open();
        for (i, (frame, bytes)) in expected.iter().enumerate() {
            let q = f.query(i as u64 + 1);
            let reply = ledger.observe(&q).unwrap();
            assert_eq!(reply.signed_frame1017().unwrap(), *frame);
            assert_eq!(reply.preimage1017(), bytes);
            let mut wrong = reply.encode().to_vec();
            wrong[REPLY_LEN - 64] ^= 1;
            let end = wrong.len() - 64;
            let sig = sign(REPLY_DOMAIN, &wrong[..end], &f.authority);
            wrong[end..].copy_from_slice(&sig);
            assert!(TransportSequenceReply1014::decode(&wrong, &q, &f.pins).is_err());
        }
        let path = f.path().join(event_name(1));
        let original = fs::read(&path).unwrap();
        let mut stripped = original[..12 + RECORD_LEN].to_vec();
        stripped[4 + RECORD_LEN..].fill(0);
        fs::write(&path, &stripped).unwrap();
        assert!(ledger.observe(&f.query(1)).is_err());
        drop(ledger);
        let mut substituted = original[..12 + RECORD_LEN].to_vec();
        substituted[4 + RECORD_LEN..8 + RECORD_LEN]
            .copy_from_slice(&(expected[1].1.len() as u32).to_le_bytes());
        substituted.extend_from_slice(&expected[1].1);
        let mut tampered = original.clone();
        *tampered.last_mut().unwrap() ^= 1;
        let mut trailing = original.clone();
        trailing.push(0);
        for bytes in [
            stripped,
            substituted,
            tampered,
            trailing,
            original[..original.len() - 1].to_vec(),
        ] {
            fs::write(&path, bytes).unwrap();
            assert!(
                TransportSequenceLedger1014::open(&f.path(), f.pins, f.authority.clone()).is_err()
            );
        }
        fs::write(&path, original).unwrap();
        drop(f.open());
        fs::remove_dir_all(f.root).unwrap();
        println!(
            "CONT1017 stateful semantic frames 2/2, cold corruption 5/5, re-signed reply corruptions 2/2"
        );
    }

    #[cfg(target_os = "linux")]
    pub(crate) fn real_target_admin1019(
        root: &Path,
    ) -> (TransportLanePins1014, TransportTargetPins1019) {
        let b = fs::read(root.join("admin-target-config")).unwrap();
        let n = TransportLanePins1014::ENCODED_LEN1015;
        let pins = TransportLanePins1014::decode_pins1015(&b[..n]).unwrap();
        let b = &b[n..];
        let source = crate::WsfrSource982 {
            lineage: array(b, 0),
            epoch: number(b, 32),
            issuer_key: array(b, 40),
        };
        let w = crate::WsfrTargetEvidencePins1014 {
            source,
            enrollment: Sha256Digest(array(b, 72)),
            principal: array(b, 104),
            generation_authority: array(b, 136),
            witness_keys: b[232..]
                .chunks_exact(32)
                .map(|k| k.try_into().unwrap())
                .collect(),
        };
        let admin = TransportTargetPins1019 {
            wsfr: w,
            authority_resource: array(b, 168),
            destination: array(b, 200),
        };
        assert_eq!(
            TransportTargetPins1019::roster_commitment(std::slice::from_ref(&admin)).unwrap(),
            pins.target_roster_commitment1019
        );
        (pins, admin)
    }
    #[cfg(target_os = "linux")]
    #[test]
    fn cont1019_real_target_transport_child() {
        let Some(root) = std::env::var_os("CFMD_CONT1019_REAL_CHILD") else {
            return;
        };
        let root = PathBuf::from(root);
        let (pins, admin) = real_target_admin1019(&root);
        let ledger = TransportSequenceLedger1014::open_with_targets1019(
            &root.join("ledger"),
            pins,
            SigningKey::from_bytes(&[204; 32]),
            vec![admin],
        )
        .unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        fs::write(
            root.join("ready"),
            listener.local_addr().unwrap().to_string(),
        )
        .unwrap();
        TcpTransportSequenceServer1014::new(listener, ledger)
            .serve_one()
            .unwrap();
    }
    #[cfg(target_os = "linux")]
    fn real_target_rpc1019(
        root: &Path,
        pins: TransportLanePins1014,
        kill: Option<&str>,
        request: &[u8],
        reply: bool,
    ) -> (Result<Vec<u8>, DurabilityError>, std::process::ExitStatus) {
        let ready = root.join("ready");
        let _ = fs::remove_file(&ready);
        let mut command = std::process::Command::new(std::env::current_exe().unwrap());
        command
            .args([
                "--exact",
                "transport_sequence1014::tests::cont1019_real_target_transport_child",
                "--nocapture",
            ])
            .env("CFMD_CONT1019_REAL_CHILD", root);
        if let Some(k) = kill {
            command.env("CFMD_CONT1014_KILL", k);
        }
        let mut child = command.spawn().unwrap();
        let end = std::time::Instant::now() + Duration::from_secs(10);
        let address = loop {
            if let Ok(s) = fs::read_to_string(&ready) {
                if let Ok(a) = s.parse::<SocketAddr>() {
                    break a;
                }
            }
            if std::time::Instant::now() >= end || child.try_wait().unwrap().is_some() {
                let _ = child.kill();
                let _ = child.wait();
                panic!("real target serializer child not ready");
            }
            std::thread::sleep(Duration::from_millis(10));
        };
        let client = TcpTransportSequenceClient1014 { address, pins };
        let result = if reply {
            client.exchange_bounded1017(
                request,
                REPLY_LEN,
                REPLY_LEN + MAX_FRAME1017 + MAX_EVIDENCE1019,
            )
        } else {
            client.exchange(request, RECORD_LEN)
        };
        (result, child.wait().unwrap())
    }
    /// Real WSFR owner files come from the separate witness/authority process harness,
    /// not a synthetic target tuple. Custodian observation below tests retention only.
    #[cfg(target_os = "linux")]
    pub(crate) fn exercise_real_target_admission1019(
        root: &Path,
        frame: &SignedReplicationTransportFrame,
        sender: &SigningKey,
        receiver: &SigningKey,
        owner: &SigningKey,
        admin: TransportTargetPins1019,
        material: &crate::WsfrTargetEvidenceBytes1014<'_>,
    ) {
        use std::os::unix::process::ExitStatusExt;
        let authority = SigningKey::from_bytes(&[204; 32]);
        let custodian = SigningKey::from_bytes(&[205; 32]);
        let pins = TransportLanePins1014 {
            cluster: frame.frame.cluster.0,
            epoch: frame.frame.trust_epoch,
            sender: frame.frame.sender.raw(),
            membership_epoch: 1,
            sender_key: sender.verifying_key().to_bytes(),
            receiver_key: receiver.verifying_key().to_bytes(),
            custodian_key: custodian.verifying_key().to_bytes(),
            authority_key: authority.verifying_key().to_bytes(),
            target_roster_commitment1019: TransportTargetPins1019::roster_commitment(
                std::slice::from_ref(&admin),
            )
            .unwrap(),
        };
        let verified =
            crate::VerifiedWsfrTargetEvidence1014::verify(&admin.wsfr, material).unwrap();
        let tuple = (verified.execution_digest(), verified.intent_commitment());
        let original = encode_evidence1019(material).unwrap();
        let good = TransportSequenceAdmission1017::new_target1019(
            &pins, ZERO, frame, &admin, material, receiver,
        )
        .unwrap();
        assert_eq!(good.evidence1019(), original);
        assert!(
            TransportSequenceAdmission1017::new(&pins, ZERO, frame, Some(tuple), receiver).is_err()
        );
        let raw = |frame: &SignedReplicationTransportFrame,
                   tuple: Option<([u8; 32], [u8; 32])>,
                   evidence: &[u8]| {
            // Build raw signed metadata even when local decoder would deny it.
            let preimage = encode_retained_transport1017(frame).unwrap();
            let mut metadata = good.proposal().encode().to_vec();
            metadata[68] = u8::from(tuple.is_some());
            let (e, i) = tuple.unwrap_or((ZERO, ZERO));
            metadata[69..101].copy_from_slice(&e);
            metadata[101..133].copy_from_slice(&i);
            metadata[133..133 + FRAME_LEN]
                .copy_from_slice(&replication_transport_signing_message(&frame.frame).unwrap());
            metadata[133 + FRAME_LEN..133 + FRAME_LEN + 64].copy_from_slice(&frame.signature);
            metadata[133 + FRAME_LEN + 64..133 + FRAME_LEN + 96]
                .copy_from_slice(&sha256(&preimage).0);
            metadata[133 + FRAME_LEN + 96..133 + FRAME_LEN + 128].copy_from_slice(&if evidence
                .is_empty()
            {
                ZERO
            } else {
                sha256(evidence).0
            });
            let sig = sign(PROPOSAL_DOMAIN, &metadata[..PROPOSAL_LEN - 64], receiver);
            metadata[PROPOSAL_LEN - 64..].copy_from_slice(&sig);
            let mut b = b"TAP9".to_vec();
            b.extend_from_slice(&metadata);
            append_material1019(&mut b, &preimage, evidence);
            b
        };
        let mut b = pins.bytes();
        let w = &admin.wsfr;
        b.extend_from_slice(&w.source.lineage());
        b.extend_from_slice(&w.source.epoch().to_le_bytes());
        for v in [
            w.source.issuer_key_bytes992(),
            w.enrollment.0,
            w.principal,
            w.generation_authority,
            admin.authority_resource,
            admin.destination,
        ] {
            b.extend_from_slice(&v);
        }
        for k in &w.witness_keys {
            b.extend_from_slice(k);
        }
        let mut negatives = Vec::new();
        negatives.push(raw(frame, Some(tuple), &[]));
        negatives.push(raw(frame, None, &original));
        negatives.push(raw(frame, Some(([99; 32], tuple.1)), &original));
        negatives.push(raw(frame, Some((tuple.0, [99; 32])), &original));
        let mut old = good.encode().to_vec();
        old[..4].copy_from_slice(b"TAP7");
        negatives.push(old);
        let parts = [
            material.request,
            material.finalized_cohort,
            material.finalized_ack,
            material.execution,
            material.intent,
        ];
        let encode_parts = |x: &[Vec<u8>]| {
            encode_evidence1019(&crate::WsfrTargetEvidenceBytes1014 {
                request: &x[0],
                finalized_cohort: &x[1],
                finalized_ack: &x[2],
                execution: &x[3],
                intent: &x[4],
            })
            .unwrap()
        };
        for i in 0..5 {
            let mut x: Vec<_> = parts.iter().map(|x| x.to_vec()).collect();
            let n = x[i].len() - 1;
            x[i][n] ^= 1;
            negatives.push(raw(frame, Some(tuple), &encode_parts(&x)));
        }
        // Authentically re-sign WGX2 and WXI3, changing context; independently pinned namespace must reject.
        for i in 0..3 {
            let mut x: Vec<_> = parts.iter().map(|x| x.to_vec()).collect();
            if i == 0 {
                x[3][132] ^= 1;
                let n = x[3].len() - 64;
                let sig = sign(b"CFMD/WSFR/RESOURCE-EXECUTION/1013/V2\0", &x[3][..n], owner);
                x[3][n..].copy_from_slice(&sig);
                let digest = sha256(&x[3]).0;
                x[4][4..36].copy_from_slice(&digest);
            } else if i == 1 {
                x[4][36] ^= 1;
            } else {
                x[4][100] ^= 1;
            }
            let n = x[4].len() - 64;
            let sig = sign(
                b"CFMD/WSFR/TARGET-PUBLICATION-INTENT/1013/V1\0",
                &x[4][..n],
                owner,
            );
            x[4][n..].copy_from_slice(&sig);
            let altered = crate::WsfrTargetEvidenceBytes1014 {
                request: &x[0],
                finalized_cohort: &x[1],
                finalized_ack: &x[2],
                execution: &x[3],
                intent: &x[4],
            };
            let v = crate::VerifiedWsfrTargetEvidence1014::verify(&admin.wsfr, &altered).unwrap();
            negatives.push(raw(
                frame,
                Some((v.execution_digest(), v.intent_commitment())),
                &encode_parts(&x),
            ));
        }
        // Fully sender-signed different SourceIssue cannot reuse real journal.
        let mut other = frame.clone();
        let ReplicationTransportPayload::PeerEvidence(peer) = &mut other.frame.payload else {
            unreachable!()
        };
        let ReplicationPeerEvidence::SourceIssue(issue) = &mut peer.evidence else {
            unreachable!()
        };
        issue.source_generation += 1;
        peer.signature = sender
            .sign(
                &replication_peer_evidence_signing_message(
                    other.frame.cluster,
                    peer.trust_epoch,
                    peer.signer,
                    &peer.evidence,
                )
                .unwrap(),
            )
            .to_bytes();
        other.signature = sender
            .sign(&replication_transport_signing_message(&other.frame).unwrap())
            .to_bytes();
        negatives.push(raw(&other, Some(tuple), &original));
        let mut heartbeat = frame.clone();
        heartbeat.frame.payload = ReplicationTransportPayload::Heartbeat(ReplicationHeartbeat {
            membership_epoch: 1,
            term: 1,
            logical_tick: 1,
        });
        heartbeat.signature = sender
            .sign(&replication_transport_signing_message(&heartbeat.frame).unwrap())
            .to_bytes();
        negatives.push(raw(&heartbeat, Some(tuple), &original));
        let mut oversized = good.encode()[..12 + PROPOSAL_LEN].to_vec();
        oversized[8 + PROPOSAL_LEN..12 + PROPOSAL_LEN]
            .copy_from_slice(&((MAX_EVIDENCE1019 + 1) as u32).to_le_bytes());
        negatives.push(oversized);
        for (i, boundary) in ["write", "sync", "rename", "dirsync"]
            .into_iter()
            .enumerate()
        {
            let dir = root.join(format!("real-transport-{i}"));
            fs::create_dir(&dir).unwrap();
            fs::write(dir.join("admin-target-config"), &b).unwrap();
            assert!(
                TransportSequenceLedger1014::provision(
                    &dir.join("ledger"),
                    pins,
                    authority.clone()
                )
                .is_err()
            );
            drop(
                TransportSequenceLedger1014::provision_with_targets1019(
                    &dir.join("ledger"),
                    pins,
                    authority.clone(),
                    vec![admin.clone()],
                )
                .unwrap(),
            );
            if i == 0 {
                for (j, n) in negatives.iter().enumerate() {
                    let (r, status) = real_target_rpc1019(&dir, pins, None, n, false);
                    assert!(status.success());
                    assert!(r.is_err(), "real target negative {j} accepted");
                    assert!(!dir.join("ledger").join(event_name(1)).exists());
                }
                let mut wrong = admin.clone();
                wrong.wsfr.witness_keys.pop();
                assert!(
                    TransportSequenceLedger1014::open_with_targets1019(
                        &dir.join("ledger"),
                        pins,
                        authority.clone(),
                        vec![wrong]
                    )
                    .is_err()
                );
                assert!(
                    TransportSequenceLedger1014::open(&dir.join("ledger"), pins, authority.clone())
                        .is_err()
                );
            }
            let cut = format!("{}:{boundary}", event_name(1));
            let (r, status) = real_target_rpc1019(&dir, pins, Some(&cut), good.encode(), false);
            assert!(r.is_err());
            assert_eq!(status.signal(), Some(9));
            let published = i >= 2;
            assert_eq!(dir.join("ledger").join(event_name(1)).exists(), published);
            let query =
                TransportSequenceQuery1014::new(&pins, frame.frame.sequence, receiver).unwrap();
            let (r, status) = real_target_rpc1019(&dir, pins, None, query.encode(), true);
            assert!(status.success());
            let observed = TransportSequenceReply1014::decode(&r.unwrap(), &query, &pins).unwrap();
            assert_eq!(observed.record.is_some(), published);
            if published {
                assert_eq!(observed.evidence1019(), original);
            }
            let (r, status) = real_target_rpc1019(&dir, pins, None, good.encode(), false);
            assert!(status.success());
            let prepared = TransportSequenceRecord1014::decode(&r.unwrap(), &pins).unwrap();
            assert_eq!(prepared.phase, TransportSequencePhase1014::Prepared);
            let msg = TransportTargetObservation1014::signing_message(
                &pins,
                prepared.head(),
                [71; 32],
                [72; 32],
            );
            let o = TransportTargetObservation1014::from_signature(
                &pins,
                prepared.head(),
                [71; 32],
                [72; 32],
                custodian.sign(&msg).to_bytes(),
            )
            .unwrap();
            let (r, status) = real_target_rpc1019(&dir, pins, None, o.encode(), false);
            assert!(status.success());
            let committed = TransportSequenceRecord1014::decode(&r.unwrap(), &pins).unwrap();
            heartbeat.frame.sequence = frame.frame.sequence + 1;
            heartbeat.signature = sender
                .sign(&replication_transport_signing_message(&heartbeat.frame).unwrap())
                .to_bytes();
            let later = TransportSequenceAdmission1017::new(
                &pins,
                committed.head(),
                &heartbeat,
                None,
                receiver,
            )
            .unwrap();
            let (r, status) = real_target_rpc1019(&dir, pins, None, later.encode(), false);
            assert!(status.success());
            let next = TransportSequenceRecord1014::decode(&r.unwrap(), &pins).unwrap();
            let query = TransportSequenceQuery1014::from_checkpoint(
                &pins,
                frame.frame.sequence,
                &next,
                receiver,
            )
            .unwrap();
            let (r, status) = real_target_rpc1019(&dir, pins, None, query.encode(), true);
            assert!(status.success());
            let observed = TransportSequenceReply1014::decode(&r.unwrap(), &query, &pins).unwrap();
            assert_eq!(observed.record.as_ref(), Some(&committed));
            assert_eq!(observed.prepared1016(), Some(&prepared));
            assert_eq!(observed.evidence1019(), original);
            assert_eq!(observed.preimage1017(), good.preimage());
            let exact = observed
                .verify_retained_target1019(&query, &pins, std::slice::from_ref(&admin))
                .unwrap();
            assert_eq!(exact.execution_digest(), tuple.0);
            assert_eq!(exact.intent_commitment(), tuple.1);
            let mut wrong = admin.clone();
            wrong.authority_resource[0] ^= 1;
            assert!(
                observed
                    .verify_retained_target1019(&query, &pins, &[wrong])
                    .is_err()
            );
            if i == 0 {
                let event = dir.join("ledger").join(event_name(1));
                let original_event = fs::read(&event).unwrap();
                let mut bad = original_event.clone();
                *bad.last_mut().unwrap() ^= 1;
                fs::write(&event, &bad).unwrap();
                assert!(
                    TransportSequenceLedger1014::open_with_targets1019(
                        &dir.join("ledger"),
                        pins,
                        authority.clone(),
                        vec![admin.clone()]
                    )
                    .is_err()
                );
                fs::write(&event, original_event).unwrap();
            }
            println!(
                "CONT1019 real WSFR target admission SIGKILL {boundary} and cold exact evidence PASS"
            );
        }
        println!(
            "CONT1019 actual WSFR files, {} raw TCP denials, 4 SIGKILL, exact historical evidence; observation is test-only, not custody",
            negatives.len()
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn cont1014_transport_sequence_child() {
        let Some(root) = std::env::var_os("CFMD_CONT1014_CHILD") else {
            return;
        };
        let f = Fixture::keys(PathBuf::from(root));
        let ledger = f.open();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        fs::write(
            f.root.join("ready"),
            listener.local_addr().unwrap().to_string(),
        )
        .unwrap();
        TcpTransportSequenceServer1014::new(listener, ledger)
            .serve_one()
            .unwrap();
    }

    #[cfg(target_os = "linux")]
    fn rpc_child(
        f: &Fixture,
        kill: Option<&str>,
        request: &[u8],
        len: usize,
    ) -> (Result<Vec<u8>, DurabilityError>, std::process::ExitStatus) {
        let ready = f.root.join("ready");
        if ready.exists() {
            fs::remove_file(&ready).unwrap();
        }
        let mut command = std::process::Command::new(std::env::current_exe().unwrap());
        command
            .args([
                "--exact",
                "transport_sequence1014::tests::cont1014_transport_sequence_child",
                "--nocapture",
            ])
            .env("CFMD_CONT1014_CHILD", &f.root);
        if let Some(kill) = kill {
            command.env("CFMD_CONT1014_KILL", kill);
        }
        let mut child = command.spawn().unwrap();
        let end = std::time::Instant::now() + Duration::from_secs(10);
        let address = loop {
            if let Ok(text) = fs::read_to_string(&ready) {
                if let Ok(address) = text.parse::<SocketAddr>() {
                    break address;
                }
            }
            if std::time::Instant::now() >= end || child.try_wait().unwrap().is_some() {
                let _ = child.kill();
                let _ = child.wait();
                panic!("transport sequence child did not start");
            }
            std::thread::sleep(Duration::from_millis(10));
        };
        let response = TcpTransportSequenceClient1014 {
            address,
            pins: f.pins,
        }
        .exchange_bounded1017(
            request,
            if request.starts_with(b"TSQ9") {
                REPLY_LEN
            } else {
                len
            },
            len,
        );
        let status = child.wait().unwrap();
        (response, status)
    }
    #[cfg(target_os = "linux")]
    #[test]
    fn cont1014_transport_sequence_twelve_sigkill_boundaries() {
        use std::os::unix::process::ExitStatusExt;
        for phase in 1..=3 {
            for boundary in ["write", "sync", "rename", "dirsync"] {
                let f = Fixture::new();
                let mut ledger = f.provision();
                let p1 = f.proposal(ZERO, 1, 1, None);
                let (proposal, observation) = if phase == 1 {
                    (p1.clone(), None)
                } else {
                    let r1 = ledger.propose(&p1).unwrap();
                    let p2 = f.proposal(r1.head(), 2, 2, Some(([50; 32], [51; 32])));
                    if phase == 2 {
                        (p2, None)
                    } else {
                        let r = ledger.propose(&p2).unwrap();
                        let o = f
                            .observation(r.head(), [52; 32], [53; 32], &f.custodian)
                            .unwrap();
                        (p2, Some(o))
                    }
                };
                let seq = proposal.sequence();
                let request = observation
                    .as_ref()
                    .map_or(proposal.encode(), TransportTargetObservation1014::encode);
                let index = phase;
                let cut = format!("{}:{boundary}", event_name(index));
                drop(ledger);
                let (result, status) = rpc_child(&f, Some(&cut), request, RECORD_LEN);
                assert!(result.is_err());
                assert_eq!(status.signal(), Some(9));
                let published = matches!(boundary, "rename" | "dirsync");
                assert_eq!(f.path().join(event_name(index)).exists(), published);
                let ledger = f.open();
                let before = ledger.observe(&f.query(seq)).unwrap();
                match (phase, published) {
                    (1, false) | (2, false) => assert!(before.record.is_none()),
                    (1, true) => assert_eq!(
                        before.record.unwrap().phase,
                        TransportSequencePhase1014::Ordinary
                    ),
                    (2, true) | (3, false) => assert_eq!(
                        before.record.unwrap().phase,
                        TransportSequencePhase1014::Prepared
                    ),
                    (3, true) => assert_eq!(
                        before.record.unwrap().phase,
                        TransportSequencePhase1014::TargetCommitted
                    ),
                    _ => unreachable!(),
                }
                drop(ledger);
                let (reply, status) = rpc_child(&f, None, request, RECORD_LEN);
                assert!(status.success());
                let r = TransportSequenceRecord1014::decode(&reply.unwrap(), &f.pins).unwrap();
                assert_eq!(&r.proposal, proposal.proposal());
                assert_eq!(r.index(), index);
                let mut ledger = f.open();
                let exact = ledger.observe(&f.query(seq)).unwrap().record.unwrap();
                assert_eq!(exact, r);
                if phase == 2 {
                    let o = f
                        .observation(r.head(), [52; 32], [53; 32], &f.custodian)
                        .unwrap();
                    ledger.commit_target(&o).unwrap();
                }
                let current = ledger.observe(&f.query(seq)).unwrap();
                assert_eq!(current.highwater, seq);
                let next = ledger
                    .propose(&f.proposal(current.committed_head, seq + 1, 9, None))
                    .unwrap();
                let past = ledger.observe(&f.query(seq)).unwrap();
                assert_eq!(past.highwater, seq + 1);
                assert_eq!(past.committed_head, next.head());
                assert!(past.record.is_some());
                if phase != 1 {
                    let committed = past.record.as_ref().unwrap();
                    let original =
                        fs::read(f.path().join(event_name(committed.index() - 1))).unwrap();
                    assert_eq!(
                        past.prepared1016().unwrap().encode(),
                        &original[4..4 + RECORD_LEN]
                    );
                    assert_eq!(past.preimage1017(), proposal.preimage());
                } else {
                    assert!(past.prepared1016().is_none());
                }
                assert!(
                    ledger
                        .propose(&f.proposal(ZERO, seq, 99, Some(([99; 32], [98; 32]))))
                        .is_err()
                );
                drop(ledger);
                let q =
                    TransportSequenceQuery1014::from_checkpoint(&f.pins, seq, &next, &f.receiver)
                        .unwrap();
                let (reply, status) = rpc_child(
                    &f,
                    None,
                    q.encode(),
                    REPLY_LEN + MAX_FRAME1017 + MAX_EVIDENCE1019,
                );
                assert!(status.success());
                let recovered =
                    TransportSequenceReply1014::decode(&reply.unwrap(), &q, &f.pins).unwrap();
                assert_eq!(recovered.record, past.record);
                assert_eq!(recovered.prepared1016(), past.prepared1016());
                fs::remove_dir_all(&f.root).unwrap();
                println!("CONT1016 SIGKILL phase={phase} boundary={boundary} exact pair PASS");
            }
        }
    }
}
