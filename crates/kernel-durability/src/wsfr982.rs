use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use kernel_auth::{Sha256Digest, key_id, sha256};

use crate::DurabilityError;

const OP_MAGIC: [u8; 4] = *b"CW08";
const STATE_MAGIC: [u8; 4] = *b"WS10";
use crate::wsfr_history1010::{History1010, MAX_HISTORY_BYTES};
const ISSUER_TRUST_MAGIC986: [u8; 4] = *b"WI87";
const SUCCESSION_DOMAIN987: &[u8] = b"CFMD/WSFR/MEMBERSHIP-SUCCESSOR/987/V1\0";
const ISSUER_PIN_BYTES987: usize = 185;
const MAX_TRUSTED_ISSUERS986: usize = 4096;
const ISSUER_TRUST_FILE986: &str = ".cfmd-wsfr986-issuer-trust";
const OP_DOMAIN: &[u8] = b"CFMD/WSFR/PRINCIPAL-GENERATION/1008/V1\0";
const RECEIPT_DOMAIN: &[u8] = b"CFMD/WSFR/RECEIPT/1008/REQUEST-BOUND/V1\0";
const MAX_PRINCIPALS: usize = 4096;
const MAX_ACTIVE_GRANTS998: usize = 4096;
const LANE_BYTES1008: usize = 109;
const EARLIER_GRANT_BYTES1008: usize = 72;
pub(crate) const MAX_SIGNED_IMAGE998: usize = 4
    + 72
    + 1
    + 4
    + MAX_PRINCIPALS * LANE_BYTES1008
    + MAX_ACTIVE_GRANTS998 * EARLIER_GRANT_BYTES1008
    + 32
    + MAX_HISTORY_BYTES
    + 64;
pub(crate) const READER_OPERATION_BYTES1008: usize =
    4 + 72 + 1 + 32 + 32 + 8 + crate::wsfr_generation999::CERT_BYTES + 64;

fn invalid(reason: &'static str) -> DurabilityError {
    DurabilityError::Protocol { offset: 0, reason }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct WsfrSource982 {
    pub(crate) lineage: [u8; 32],
    pub(crate) epoch: u64,
    pub(crate) issuer_key: [u8; 32],
}

impl WsfrSource982 {
    pub fn from_verified_original(
        source_trust: &kernel_auth::TrustRootSet,
        policy: &crate::ReplicationPeerAuthPolicy,
        original: &crate::SignedReplicationPeerEvidence,
        issuer_key: [u8; 32],
    ) -> Result<Self, DurabilityError> {
        let issue = crate::DurableRevisionStore::verify_foreign_signed_source_issue910(
            source_trust,
            policy,
            original,
        )?;
        if key_id(&issuer_key) != original.signer {
            return Err(invalid(
                "WSFR issuer must be the exact original signed source owner",
            ));
        }
        Ok(Self::from_authenticated_issue1019(
            policy.cluster,
            &issue,
            issuer_key,
        ))
    }

    pub(crate) fn from_authenticated_issue1019(
        cluster: crate::ReplicationClusterId,
        issue: &crate::ReplicationSourceIssue834,
        issuer_key: [u8; 32],
    ) -> Self {
        let mut identity = b"CFMD/WSFR/EXACT-SIGNED-SOURCE/982/V1\0".to_vec();
        identity.extend_from_slice(&cluster.0);
        identity.extend_from_slice(&issue.origin.raw().to_le_bytes());
        identity.extend_from_slice(&issue.branch.raw().to_le_bytes());
        identity.extend_from_slice(&issue.membership_epoch.to_le_bytes());
        identity.extend_from_slice(&issue.source_generation.to_le_bytes());
        identity.extend_from_slice(&issue.checkpoint_revision.raw().to_le_bytes());
        identity.extend_from_slice(&issue.manifest_root.0);
        identity.extend_from_slice(&issue.semantic_digest.0);
        identity.extend_from_slice(&issue.physical_digest.0);
        identity.extend_from_slice(&issue.retained_suffix_digest.0);
        Self {
            lineage: sha256(&identity).0,
            epoch: issue.source_generation,
            issuer_key,
        }
    }

    #[must_use]
    pub const fn lineage(&self) -> [u8; 32] {
        self.lineage
    }
    #[must_use]
    pub const fn epoch(&self) -> u64 {
        self.epoch
    }
    pub(crate) const fn issuer_key_bytes992(&self) -> [u8; 32] {
        self.issuer_key
    }
}

/// An immutable authority-side issuer pin. Trust roots and original-source
/// signature are verified by the witness administrator, not by the requester.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WsfrTrustedIssuer983 {
    source: WsfrSource982,
    branch: [u8; 32],
    membership_epoch: u64,
    issue_digest: Sha256Digest,
}

impl WsfrTrustedIssuer983 {
    pub fn from_verified_original(
        source_trust: &kernel_auth::TrustRootSet,
        policy: &crate::ReplicationPeerAuthPolicy,
        original: &crate::SignedReplicationPeerEvidence,
        issuer_key: [u8; 32],
    ) -> Result<Self, DurabilityError> {
        let source =
            WsfrSource982::from_verified_original(source_trust, policy, original, issuer_key)?;
        let crate::ReplicationPeerEvidence::SourceIssue(issue) = original.evidence else {
            return Err(invalid(
                "WSFR trust pin must contain an exact signed SourceIssue",
            ));
        };
        let mut branch = b"CFMD/WSFR/CLUSTER-ORIGIN-BRANCH/987/V1\0".to_vec();
        branch.extend_from_slice(&policy.cluster.0);
        branch.extend_from_slice(&issue.origin.raw().to_le_bytes());
        branch.extend_from_slice(&issue.branch.raw().to_le_bytes());
        let mut evidence = crate::replication_peer_evidence_signing_message(
            policy.cluster,
            original.trust_epoch,
            original.signer,
            &original.evidence,
        )?;
        evidence.extend_from_slice(&original.signature);
        Ok(Self {
            source,
            branch: sha256(&branch).0,
            membership_epoch: issue.membership_epoch,
            issue_digest: sha256(&evidence),
        })
    }

    #[must_use]
    pub const fn source(&self) -> WsfrSource982 {
        self.source
    }

    #[cfg(test)]
    pub(crate) fn test_only(source: WsfrSource982) -> Self {
        let mut source_encoding = Vec::new();
        source_bytes(&mut source_encoding, source);
        Self {
            source,
            branch: source.lineage,
            membership_epoch: 1,
            issue_digest: sha256(&source_encoding),
        }
    }
}

/// A branch-local successor endorsed by both exact historical issuer keys.
/// The witness verifies its own retired predecessor under the same lock.
/// Cross-membership rotation is intentionally rejected pending a historical
/// cross-signed policy-chain proof tied to the witness enrollment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WsfrAuthenticatedSuccessor987 {
    predecessor: WsfrTrustedIssuer983,
    successor: WsfrTrustedIssuer983,
    predecessor_signature: [u8; 64],
    successor_signature: [u8; 64],
}

impl WsfrAuthenticatedSuccessor987 {
    pub fn sign(
        predecessor: WsfrTrustedIssuer983,
        successor: WsfrTrustedIssuer983,
        old_issuer: &SigningKey,
        next_issuer: &SigningKey,
    ) -> Result<Self, DurabilityError> {
        let mut proof = Self {
            predecessor,
            successor,
            predecessor_signature: [0; 64],
            successor_signature: [0; 64],
        };
        proof.validate_lineage()?;
        if old_issuer.verifying_key().to_bytes() != predecessor.source.issuer_key
            || next_issuer.verifying_key().to_bytes() != successor.source.issuer_key
        {
            return Err(invalid(
                "WSFR successor signers do not own exact SourceIssues",
            ));
        }
        let message = proof.message();
        proof.predecessor_signature = old_issuer.sign(&message).to_bytes();
        proof.successor_signature = next_issuer.sign(&message).to_bytes();
        Ok(proof)
    }

    fn validate_lineage(&self) -> Result<(), DurabilityError> {
        let old = self.predecessor;
        let next = self.successor;
        if old.branch == [0; 32]
            || old.branch != next.branch
            || old.membership_epoch == 0
            || old.membership_epoch != next.membership_epoch
            || old.source.epoch.checked_add(1) != Some(next.source.epoch)
            || old.issue_digest.0 == [0; 32]
            || next.issue_digest.0 == [0; 32]
            || old.source == next.source
        {
            return Err(invalid(
                "WSFR successor must follow the exact branch, generation and membership",
            ));
        }
        Ok(())
    }

    fn message(&self) -> Vec<u8> {
        let mut data = SUCCESSION_DOMAIN987.to_vec();
        data.extend_from_slice(&self.predecessor.branch);
        data.extend_from_slice(&self.predecessor.membership_epoch.to_le_bytes());
        for trusted in [self.predecessor, self.successor] {
            source_bytes(&mut data, trusted.source);
            data.extend_from_slice(&trusted.issue_digest.0);
        }
        data
    }

    pub fn verify(&self) -> Result<(), DurabilityError> {
        self.validate_lineage()?;
        let message = self.message();
        for (source, signature) in [
            (self.predecessor.source, self.predecessor_signature),
            (self.successor.source, self.successor_signature),
        ] {
            let key = VerifyingKey::from_bytes(&source.issuer_key)
                .map_err(|_| invalid("WSFR successor has malformed issuer key"))?;
            if key.is_weak() {
                return Err(invalid("WSFR successor has weak issuer key"));
            }
            key.verify_strict(&message, &Signature::from_bytes(&signature))
                .map_err(|_| invalid("WSFR successor requires both issuer endorsements"))?;
        }
        Ok(())
    }
}

/// A one-epoch membership change, endorsed by both original-source issuers.
/// The history commitments are checked again at the witness admission boundary
/// against an independently provisioned root/policy anchor and chain heads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WsfrAuthenticatedMembershipSuccessor988 {
    predecessor: WsfrTrustedIssuer983,
    successor: WsfrTrustedIssuer983,
    predecessor_head: Sha256Digest,
    successor_head: Sha256Digest,
    predecessor_signature: [u8; 64],
    successor_signature: [u8; 64],
}

impl WsfrAuthenticatedMembershipSuccessor988 {
    pub fn sign(
        predecessor: WsfrTrustedIssuer983,
        successor: WsfrTrustedIssuer983,
        predecessor_head: Sha256Digest,
        successor_head: Sha256Digest,
        previous_issuer: &SigningKey,
        next_issuer: &SigningKey,
    ) -> Result<Self, DurabilityError> {
        let mut proof = Self {
            predecessor,
            successor,
            predecessor_head,
            successor_head,
            predecessor_signature: [0; 64],
            successor_signature: [0; 64],
        };
        proof.validate_lineage()?;
        if previous_issuer.verifying_key().to_bytes() != predecessor.source.issuer_key
            || next_issuer.verifying_key().to_bytes() != successor.source.issuer_key
        {
            return Err(invalid(
                "WSFR membership successor must be endorsed by both exact issuers",
            ));
        }
        let bytes = proof.message();
        proof.predecessor_signature = previous_issuer.sign(&bytes).to_bytes();
        proof.successor_signature = next_issuer.sign(&bytes).to_bytes();
        Ok(proof)
    }

    fn validate_lineage(&self) -> Result<(), DurabilityError> {
        if self.predecessor.branch == [0; 32]
            || self.predecessor.branch != self.successor.branch
            || self.predecessor.source.epoch.checked_add(1) != Some(self.successor.source.epoch)
            || self.predecessor.membership_epoch.checked_add(1)
                != Some(self.successor.membership_epoch)
            || self.predecessor.issue_digest.0 == [0; 32]
            || self.successor.issue_digest.0 == [0; 32]
            || self.predecessor_head.0 == [0; 32]
            || self.successor_head.0 == [0; 32]
            || self.predecessor_head == self.successor_head
        {
            return Err(invalid(
                "WSFR membership successor requires adjacent branch, generation and membership epochs",
            ));
        }
        Ok(())
    }

    fn message(&self) -> Vec<u8> {
        let mut bytes = b"CFMD/WSFR/ANCHORED-MEMBERSHIP-SUCCESSOR/988/V1\0".to_vec();
        bytes.extend_from_slice(&self.predecessor_head.0);
        bytes.extend_from_slice(&self.successor_head.0);
        bytes.extend_from_slice(&self.predecessor.branch);
        for pin in [self.predecessor, self.successor] {
            source_bytes(&mut bytes, pin.source);
            bytes.extend_from_slice(&pin.membership_epoch.to_le_bytes());
            bytes.extend_from_slice(&pin.issue_digest.0);
        }
        bytes
    }

    pub fn verify(&self) -> Result<(), DurabilityError> {
        self.validate_lineage()?;
        let message = self.message();
        for (source, signature) in [
            (self.predecessor.source, self.predecessor_signature),
            (self.successor.source, self.successor_signature),
        ] {
            let key = VerifyingKey::from_bytes(&source.issuer_key)
                .map_err(|_| invalid("WSFR membership successor issuer key malformed"))?;
            if key.is_weak() {
                return Err(invalid("WSFR membership successor issuer key weak"));
            }
            key.verify_strict(&message, &Signature::from_bytes(&signature))
                .map_err(|_| {
                    invalid("WSFR membership successor has an invalid issuer endorsement")
                })?;
        }
        Ok(())
    }

    /// Recomputes both historical source and policy heads from the same pinned
    /// historical root. The second chain must extend the first by exactly one
    /// cross-signed rotation; a newly supplied unrelated anchor is rejected.
    pub fn verify_pinned_history988(
        &self,
        independently_anchored_roots: &kernel_auth::TrustRootSet,
        independently_anchored_policy: &crate::ReplicationPeerAuthPolicy,
        predecessor_transitions: &[crate::HistoricalTrustTransition860],
        successor_transitions: &[crate::HistoricalTrustTransition860],
        predecessor_issue: &crate::SignedReplicationPeerEvidence,
        successor_issue: &crate::SignedReplicationPeerEvidence,
        pinned_predecessor_head: Sha256Digest,
        pinned_successor_head: Sha256Digest,
    ) -> Result<(), DurabilityError> {
        self.verify()?;
        if predecessor_transitions.len().checked_add(1) != Some(successor_transitions.len())
            || !successor_transitions.starts_with(predecessor_transitions)
            || self.predecessor_head != pinned_predecessor_head
            || self.successor_head != pinned_successor_head
        {
            return Err(invalid(
                "WSFR membership change has missing, forked or unpinned historical transition",
            ));
        }
        let old = crate::verify_historical_source_at_pinned_head860(
            independently_anchored_roots,
            independently_anchored_policy,
            predecessor_transitions,
            predecessor_issue,
            pinned_predecessor_head,
        )?;
        let next = crate::verify_historical_source_at_pinned_head860(
            independently_anchored_roots,
            independently_anchored_policy,
            successor_transitions,
            successor_issue,
            pinned_successor_head,
        )?;
        if old.issue.membership_epoch != self.predecessor.membership_epoch
            || next.issue.membership_epoch != self.successor.membership_epoch
        {
            return Err(invalid(
                "WSFR historical SourceIssue membership does not match issuer pin",
            ));
        }
        let old_chain = crate::verify_historical_trust_chain861(
            independently_anchored_roots,
            independently_anchored_policy,
            predecessor_transitions,
        )?;
        let next_chain = crate::verify_historical_trust_chain861(
            independently_anchored_roots,
            independently_anchored_policy,
            successor_transitions,
        )?;
        let old_pin = WsfrTrustedIssuer983::from_verified_original(
            &old_chain.roots,
            &old_chain.policy,
            predecessor_issue,
            self.predecessor.source.issuer_key,
        )?;
        let next_pin = WsfrTrustedIssuer983::from_verified_original(
            &next_chain.roots,
            &next_chain.policy,
            successor_issue,
            self.successor.source.issuer_key,
        )?;
        if old_pin != self.predecessor || next_pin != self.successor {
            return Err(invalid(
                "WSFR historical chain must authenticate exact original signed SourceIssues",
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WsfrReader982 {
    pub intent_id: [u8; 32],
    pub reader_key: [u8; 32],
    pub generation: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WsfrTransitionKind982 {
    Open,
    Register(WsfrReader982),
    Release(WsfrReader982),
    Freeze,
    Retire,
}

impl WsfrTransitionKind982 {
    const fn tag(self) -> u8 {
        match self {
            Self::Open => 1,
            Self::Register(_) => 2,
            Self::Release(_) => 3,
            Self::Freeze => 4,
            Self::Retire => 5,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SignedWsfrTransition982 {
    pub source: WsfrSource982,
    pub kind: WsfrTransitionKind982,
    pub signature: [u8; 64],
    pub(crate) reservation1008: Option<crate::WsfrGenerationReservation999>,
}

impl SignedWsfrTransition982 {
    pub fn sign(
        source: WsfrSource982,
        kind: WsfrTransitionKind982,
        signing_key: &SigningKey,
    ) -> Result<Self, DurabilityError> {
        Self::sign_inner1008(source, kind, signing_key, None)
    }

    pub fn sign_with_reservation1008(
        source: WsfrSource982,
        kind: WsfrTransitionKind982,
        signing_key: &SigningKey,
        reservation: crate::WsfrGenerationReservation999,
    ) -> Result<Self, DurabilityError> {
        Self::sign_inner1008(source, kind, signing_key, Some(reservation))
    }

    fn sign_inner1008(
        source: WsfrSource982,
        kind: WsfrTransitionKind982,
        signing_key: &SigningKey,
        reservation1008: Option<crate::WsfrGenerationReservation999>,
    ) -> Result<Self, DurabilityError> {
        let expected = match kind {
            WsfrTransitionKind982::Register(reader) | WsfrTransitionKind982::Release(reader) => {
                reader.reader_key
            }
            _ => source.issuer_key,
        };
        if signing_key.verifying_key().to_bytes() != expected {
            return Err(invalid("WSFR transition signed by a different owner"));
        }
        let signature = signing_key
            .sign(&operation_message(source, kind, reservation1008.as_ref()))
            .to_bytes();
        let op = Self {
            source,
            kind,
            signature,
            reservation1008,
        };
        op.verify()?;
        Ok(op)
    }

    pub fn verify(&self) -> Result<(), DurabilityError> {
        if let Some(cert) = &self.reservation1008 {
            cert.verify(cert.authority_key)?;
        }
        self.verify_after_certificate1013()
    }

    // Private: callers either strictly verified the certificate immediately above
    // or decoded and verified its exact immutable bytes in the canonical decoder.
    fn verify_after_certificate1013(&self) -> Result<(), DurabilityError> {
        match (self.kind, self.reservation1008.as_ref()) {
            (
                WsfrTransitionKind982::Register(reader) | WsfrTransitionKind982::Release(reader),
                Some(cert),
            ) => {
                if cert.source != self.source
                    || cert.principal != reader.reader_key
                    || cert.grant_id != reader.intent_id
                    || cert.generation != reader.generation
                {
                    return Err(invalid("WSFR exact reservation generation mismatch"));
                }
            }
            (WsfrTransitionKind982::Register(_) | WsfrTransitionKind982::Release(_), None)
                if cfg!(test) => {}
            (
                WsfrTransitionKind982::Open
                | WsfrTransitionKind982::Freeze
                | WsfrTransitionKind982::Retire,
                None,
            ) => {}
            _ => {
                return Err(invalid(
                    "WSFR reader transition requires exact signed reservation",
                ));
            }
        }
        let key = match self.kind {
            WsfrTransitionKind982::Register(reader) | WsfrTransitionKind982::Release(reader) => {
                reader.reader_key
            }
            _ => self.source.issuer_key,
        };
        if self.source.lineage == [0; 32] || self.source.epoch == 0 || key == [0; 32] {
            return Err(invalid("WSFR source or signer identity is invalid"));
        }
        let verifying_key = VerifyingKey::from_bytes(&key)
            .map_err(|_| invalid("WSFR transition verifying key is malformed"))?;
        if verifying_key.is_weak() {
            return Err(invalid("WSFR transition verifying key is weak"));
        }
        verifying_key
            .verify_strict(
                &operation_message(self.source, self.kind, self.reservation1008.as_ref()),
                &Signature::from_bytes(&self.signature),
            )
            .map_err(|_| invalid("WSFR transition signature is invalid"))
    }
}

fn source_bytes(out: &mut Vec<u8>, source: WsfrSource982) {
    out.extend_from_slice(&source.lineage);
    out.extend_from_slice(&source.epoch.to_le_bytes());
    out.extend_from_slice(&source.issuer_key);
}

fn operation_message(
    source: WsfrSource982,
    kind: WsfrTransitionKind982,
    reservation: Option<&crate::WsfrGenerationReservation999>,
) -> Vec<u8> {
    let mut out = OP_DOMAIN.to_vec();
    source_bytes(&mut out, source);
    out.push(kind.tag());
    if let WsfrTransitionKind982::Register(reader) | WsfrTransitionKind982::Release(reader) = kind {
        out.extend_from_slice(&reader.intent_id);
        out.extend_from_slice(&reader.reader_key);
        out.extend_from_slice(&reader.generation.to_le_bytes());
        append_reservation1008(&mut out, reservation);
    }
    out
}

fn append_reservation1008(
    out: &mut Vec<u8>,
    reservation: Option<&crate::WsfrGenerationReservation999>,
) {
    match reservation {
        Some(cert) => out.extend_from_slice(&cert.encode()),
        None => out.extend_from_slice(&[0; crate::wsfr_generation999::CERT_BYTES]),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WsfrPhase982 {
    Open,
    Frozen,
    Retired,
}

impl WsfrPhase982 {
    const fn tag(self) -> u8 {
        match self {
            Self::Open => 1,
            Self::Frozen => 2,
            Self::Retired => 3,
        }
    }
    fn from_tag(tag: u8) -> Result<Self, DurabilityError> {
        match tag {
            1 => Ok(Self::Open),
            2 => Ok(Self::Frozen),
            3 => Ok(Self::Retired),
            _ => Err(invalid("WSFR phase is invalid")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WsfrReceipt982 {
    pub source: WsfrSource982,
    pub phase: WsfrPhase982,
    pub total_intents: u32,
    pub live_intents: u32,
    pub state_digest: Sha256Digest,
    pub request_digest: Sha256Digest,
    pub witness_key: [u8; 32],
    pub signature: [u8; 64],
}

impl WsfrReceipt982 {
    pub fn verify_for_operation(
        &self,
        pinned_witness_key: [u8; 32],
        op: &SignedWsfrTransition982,
    ) -> Result<(), DurabilityError> {
        self.verify(pinned_witness_key)?;
        self.require_request_binding1013(op)
    }

    fn require_request_binding1013(
        &self,
        op: &SignedWsfrTransition982,
    ) -> Result<(), DurabilityError> {
        if self.source != op.source || self.request_digest != sha256(&encode_wsfr_operation982(op))
        {
            return Err(invalid(
                "WSFR signed receipt is not bound to the exact transition request",
            ));
        }
        Ok(())
    }

    pub fn verify(&self, pinned_witness_key: [u8; 32]) -> Result<(), DurabilityError> {
        if self.witness_key != pinned_witness_key
            || self.live_intents > self.total_intents
            || (self.phase == WsfrPhase982::Retired && self.live_intents != 0)
        {
            return Err(invalid(
                "WSFR receipt conflicts with pinned witness identity or phase",
            ));
        }
        let key = VerifyingKey::from_bytes(&pinned_witness_key)
            .map_err(|_| invalid("WSFR witness verifying key is invalid"))?;
        key.verify_strict(
            &receipt_message(self),
            &Signature::from_bytes(&self.signature),
        )
        .map_err(|_| invalid("WSFR receipt signature is invalid"))
    }
}

fn receipt_message(receipt: &WsfrReceipt982) -> Vec<u8> {
    let mut out = RECEIPT_DOMAIN.to_vec();
    source_bytes(&mut out, receipt.source);
    out.push(receipt.phase.tag());
    out.extend_from_slice(&receipt.total_intents.to_le_bytes());
    out.extend_from_slice(&receipt.live_intents.to_le_bytes());
    out.extend_from_slice(&receipt.state_digest.0);
    out.extend_from_slice(&receipt.request_digest.0);
    out.extend_from_slice(&receipt.witness_key);
    out
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RegistryState982 {
    source: WsfrSource982,
    phase: WsfrPhase982,
    intents: BTreeMap<[u8; 32], PrincipalLane997>,
    pub(crate) history1010: History1010,
    pub(crate) last_operation1010: [u8; 32],
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PrincipalLane997 {
    generation: u64,
    grant_id: [u8; 32],
    head1008: [u8; 32],
    active: bool,
    earlier_active: BTreeMap<u64, ActiveGrant1008>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ActiveGrant1008 {
    grant_id: [u8; 32],
    head: [u8; 32],
}

impl PrincipalLane997 {
    fn live_count(&self) -> usize {
        self.earlier_active.len() + usize::from(self.active)
    }

    fn matches_live1008(&self, reader: WsfrReader982, head: [u8; 32]) -> bool {
        (reader.generation == self.generation
            && self.active
            && reader.intent_id == self.grant_id
            && head == self.head1008)
            || self.earlier_active.get(&reader.generation)
                == Some(&ActiveGrant1008 {
                    grant_id: reader.intent_id,
                    head,
                })
    }

    #[cfg(test)]
    fn matches_live(&self, reader: WsfrReader982) -> bool {
        self.matches_live1008(reader, [0; 32])
    }
}

impl RegistryState982 {
    pub(crate) fn has_certified_lanes1008(&self) -> bool {
        self.intents.values().any(|lane| lane.head1008 != [0; 32])
    }

    /// Exact historical absence, not merely absence of the supplied hash.
    /// A different active certificate at the same generation also denies GC.
    pub(crate) fn verify_gc_absence1009(
        &self,
        target: &crate::WsfrGenerationReservation999,
        current: &crate::WsfrGenerationReservation999,
    ) -> Result<(), DurabilityError> {
        if self.source != target.source
            || target.source != current.source
            || target.enrollment != current.enrollment
            || target.principal != current.principal
            || target.authority_key != current.authority_key
            || target.generation >= current.generation
        {
            return Err(invalid("WSFR GC requires strictly historical exact lane"));
        }
        let lane = self
            .intents
            .get(&target.principal)
            .ok_or_else(|| invalid("WSFR GC independent lane absent"))?;
        if lane.generation != current.generation
            || lane.grant_id != current.grant_id
            || lane.head1008 != current.head
            || lane.earlier_active.contains_key(&target.generation)
        {
            return Err(invalid(
                "WSFR GC independent current head differs or target generation still active",
            ));
        }
        Ok(())
    }

    pub(crate) fn verify_authority_live1009(
        &self,
        cert: &crate::WsfrGenerationReservation999,
    ) -> Result<(), DurabilityError> {
        let lane = self
            .intents
            .get(&cert.principal)
            .ok_or_else(|| invalid("WSFR authority live independent lane absent"))?;
        if self.source != cert.source
            || self.phase != WsfrPhase982::Open
            || lane.generation != cert.generation
            || lane.grant_id != cert.grant_id
            || lane.head1008 != cert.head
            || !lane.active
        {
            return Err(invalid(
                "WSFR authority finalization requires exact independently live current head",
            ));
        }
        Ok(())
    }

    fn has_live_intents(&self) -> bool {
        self.intents.values().any(|lane| lane.live_count() > 0)
    }

    fn live_count(&self) -> usize {
        self.intents
            .values()
            .map(PrincipalLane997::live_count)
            .sum()
    }

    fn slot_count(&self) -> usize {
        self.intents
            .values()
            .map(|lane| lane.live_count().max(1))
            .sum()
    }

    pub(crate) fn encode(&self) -> Vec<u8> {
        let mut out = STATE_MAGIC.to_vec();
        source_bytes(&mut out, self.source);
        out.push(self.phase.tag());
        out.extend_from_slice(&(self.intents.len() as u32).to_le_bytes());
        for (reader_key, lane) in &self.intents {
            out.extend_from_slice(reader_key);
            out.extend_from_slice(&lane.generation.to_le_bytes());
            out.extend_from_slice(&lane.grant_id);
            out.extend_from_slice(&lane.head1008);
            out.push(u8::from(lane.active));
            out.extend_from_slice(&(lane.earlier_active.len() as u32).to_le_bytes());
            for (generation, grant) in &lane.earlier_active {
                out.extend_from_slice(&generation.to_le_bytes());
                out.extend_from_slice(&grant.grant_id);
                out.extend_from_slice(&grant.head);
            }
        }
        out.extend_from_slice(&self.last_operation1010);
        self.history1010.encode(&mut out);
        out
    }

    fn receipt(&self, key: &SigningKey, request_digest: Sha256Digest) -> WsfrReceipt982 {
        let state_digest = sha256(&self.encode());
        let mut receipt = WsfrReceipt982 {
            source: self.source,
            phase: self.phase,
            total_intents: self.slot_count() as u32,
            live_intents: self.live_count() as u32,
            state_digest,
            request_digest,
            witness_key: key.verifying_key().to_bytes(),
            signature: [0; 64],
        };
        receipt.signature = key.sign(&receipt_message(&receipt)).to_bytes();
        receipt
    }

    #[cfg(test)]
    pub(crate) fn apply(&mut self, kind: WsfrTransitionKind982) -> Result<bool, DurabilityError> {
        self.apply_cert1008(kind, None)
    }

    fn apply_operation1008(
        &mut self,
        op: &SignedWsfrTransition982,
    ) -> Result<bool, DurabilityError> {
        op.verify()?;
        self.apply_verified_operation1013(op)
    }

    fn apply_verified_operation1013(
        &mut self,
        op: &SignedWsfrTransition982,
    ) -> Result<bool, DurabilityError> {
        if op.source != self.source {
            return Err(invalid("WSFR operation source mismatch"));
        }
        // An exact idempotent operation leaves the checkpoint unchanged.
        // A mutating successor commits the complete prior canonical image.
        if self.last_operation1010 == [0; 32] {
            if op.kind != WsfrTransitionKind982::Open
                || !self.intents.is_empty()
                || self.phase != WsfrPhase982::Open
                || self.history1010.count() != 0
            {
                return Err(invalid("WSFR history genesis requires exact Open"));
            }
            self.last_operation1010 = sha256(&encode_wsfr_operation982(op)).0;
            return Ok(true);
        }
        if self.history1010.count() >= u64::MAX - 1 {
            return Err(invalid("WSFR history sequence exhausted"));
        }
        let previous = self.encode();
        let changed = self.apply_cert1008(op.kind, op.reservation1008.as_ref())?;
        if changed {
            self.history1010.append_image(&previous)?;
            self.last_operation1010 = sha256(&encode_wsfr_operation982(op)).0;
        }
        Ok(changed)
    }

    fn apply_cert1008(
        &mut self,
        kind: WsfrTransitionKind982,
        cert: Option<&crate::WsfrGenerationReservation999>,
    ) -> Result<bool, DurabilityError> {
        let head = cert.map_or([0; 32], |c| c.head);
        let predecessor = cert.map_or([0; 32], |c| c.predecessor_head);
        match kind {
            WsfrTransitionKind982::Open if self.phase == WsfrPhase982::Open => Ok(false),
            WsfrTransitionKind982::Open => {
                Err(invalid("WSFR cannot reopen a frozen or retired source"))
            }
            WsfrTransitionKind982::Register(reader) => {
                if self.phase != WsfrPhase982::Open
                    || reader.intent_id == [0; 32]
                    || reader.reader_key == [0; 32]
                    || reader.generation == 0
                {
                    return Err(invalid(
                        "WSFR generation registration requires open source and valid signed lane",
                    ));
                }
                if self.intents.iter().any(|(principal, lane)| {
                    *principal != reader.reader_key
                        && ((lane.active && lane.grant_id == reader.intent_id)
                            || lane
                                .earlier_active
                                .values()
                                .any(|grant| grant.grant_id == reader.intent_id))
                }) {
                    return Err(invalid(
                        "WSFR grant ID collides with another enrolled principal",
                    ));
                }
                let live_full = self.live_count() >= MAX_ACTIVE_GRANTS998;
                let principal_full = self.intents.len() >= MAX_PRINCIPALS;
                match self.intents.get_mut(&reader.reader_key) {
                    Some(lane) if lane.matches_live1008(reader, head) => Ok(false),
                    Some(lane)
                        if lane.generation.checked_add(1) == Some(reader.generation)
                            && lane.head1008 == predecessor
                            && (head == [0; 32]) == (lane.head1008 == [0; 32])
                            && lane.grant_id != reader.intent_id
                            && !lane
                                .earlier_active
                                .values()
                                .any(|grant| grant.grant_id == reader.intent_id)
                            && !live_full =>
                    {
                        if lane.active {
                            lane.earlier_active.insert(
                                lane.generation,
                                ActiveGrant1008 {
                                    grant_id: lane.grant_id,
                                    head: lane.head1008,
                                },
                            );
                        }
                        lane.generation = reader.generation;
                        lane.grant_id = reader.intent_id;
                        lane.head1008 = head;
                        lane.active = true;
                        Ok(true)
                    }
                    Some(_) => Err(invalid(
                        "WSFR principal generation replay, gap or active capacity exceeded",
                    )),
                    None if reader.generation != 1 => {
                        Err(invalid("WSFR first principal generation must be one"))
                    }
                    None if principal_full || live_full => {
                        Err(invalid("WSFR principal or active grant budget exhausted"))
                    }
                    None => {
                        self.intents.insert(
                            reader.reader_key,
                            PrincipalLane997 {
                                generation: 1,
                                grant_id: reader.intent_id,
                                head1008: head,
                                active: true,
                                earlier_active: BTreeMap::new(),
                            },
                        );
                        Ok(true)
                    }
                }
            }
            WsfrTransitionKind982::Release(reader) => {
                let Some(lane) = self.intents.get_mut(&reader.reader_key) else {
                    return Err(invalid("WSFR release requires enrolled principal"));
                };
                if reader.generation == lane.generation
                    && reader.intent_id == lane.grant_id
                    && head == lane.head1008
                {
                    if !lane.active {
                        return Ok(false);
                    }
                    lane.active = false;
                    return Ok(true);
                }
                if lane.earlier_active.get(&reader.generation)
                    != Some(&ActiveGrant1008 {
                        grant_id: reader.intent_id,
                        head,
                    })
                {
                    return Err(invalid(
                        "WSFR release must identify an exact active principal generation and grant",
                    ));
                }
                lane.earlier_active.remove(&reader.generation);
                Ok(true)
            }
            WsfrTransitionKind982::Freeze if self.phase == WsfrPhase982::Open => {
                self.phase = WsfrPhase982::Frozen;
                Ok(true)
            }
            WsfrTransitionKind982::Freeze if self.phase == WsfrPhase982::Frozen => Ok(false),
            WsfrTransitionKind982::Freeze => {
                Err(invalid("WSFR cannot freeze an already retired source"))
            }
            WsfrTransitionKind982::Retire if self.phase == WsfrPhase982::Retired => Ok(false),
            WsfrTransitionKind982::Retire
                if self.phase == WsfrPhase982::Frozen && !self.has_live_intents() =>
            {
                self.phase = WsfrPhase982::Retired;
                Ok(true)
            }
            WsfrTransitionKind982::Retire => Err(invalid(
                "WSFR retirement requires frozen source and zero active intents",
            )),
        }
    }
}

pub(crate) fn verify_wsfr_signed_image992(
    bytes: &[u8],
    witness: [u8; 32],
    source: WsfrSource982,
) -> Result<RegistryState982, DurabilityError> {
    let max = MAX_SIGNED_IMAGE998;
    if bytes.len() < 4 + 72 + 1 + 4 + 64 || bytes.len() > max {
        return Err(invalid("WSFR remote anchored image length invalid"));
    }
    let key = VerifyingKey::from_bytes(&witness)
        .map_err(|_| invalid("WSFR remote anchored witness key malformed"))?;
    if key.is_weak() {
        return Err(invalid("WSFR remote anchored witness key weak"));
    }
    let payload = &bytes[..bytes.len() - 64];
    key.verify_strict(
        payload,
        &Signature::from_bytes(bytes[bytes.len() - 64..].try_into().unwrap()),
    )
    .map_err(|_| invalid("WSFR remote anchored image witness signature invalid"))?;
    let mut cursor = Cursor982::new(payload);
    if cursor.take::<4>()? != STATE_MAGIC {
        return Err(invalid("WSFR remote anchored image magic invalid"));
    }
    if cursor.source()? != source {
        return Err(invalid("WSFR remote anchored image exact source mismatch"));
    }
    let phase = WsfrPhase982::from_tag(cursor.take::<1>()?[0])?;
    let count = u32::from_le_bytes(cursor.take::<4>()?) as usize;
    if count > MAX_PRINCIPALS || cursor.remaining() < count * LANE_BYTES1008 {
        return Err(invalid("WSFR remote anchored image noncanonical length"));
    }
    let mut intents = BTreeMap::new();
    let mut previous = None;
    let mut live_total = 0_usize;
    let mut live_ids = BTreeSet::new();
    let mut certificate_heads = BTreeSet::new();
    for _ in 0..count {
        let reader_key = cursor.take::<32>()?;
        let generation = u64::from_le_bytes(cursor.take::<8>()?);
        let grant_id = cursor.take::<32>()?;
        let head1008 = cursor.take::<32>()?;
        let active = cursor.take::<1>()?[0];
        let earlier_count = u32::from_le_bytes(cursor.take::<4>()?) as usize;
        if active > 1
            || reader_key == [0; 32]
            || grant_id == [0; 32]
            || (!cfg!(test) && head1008 == [0; 32])
            || generation == 0
            || previous.is_some_and(|prev| prev >= reader_key)
            || earlier_count > MAX_ACTIVE_GRANTS998
            || cursor.remaining() < earlier_count * EARLIER_GRANT_BYTES1008
        {
            return Err(invalid("WSFR principal lane image noncanonical"));
        }
        if (active == 1 && !live_ids.insert(grant_id))
            || (head1008 != [0; 32] && !certificate_heads.insert(head1008))
        {
            return Err(invalid("WSFR duplicate live identity or certificate head"));
        }
        let mut earlier_active = BTreeMap::new();
        let mut prior_generation = 0_u64;
        for _ in 0..earlier_count {
            let earlier_generation = u64::from_le_bytes(cursor.take::<8>()?);
            let earlier_id = cursor.take::<32>()?;
            let earlier_head = cursor.take::<32>()?;
            if (earlier_head == [0; 32]) != (head1008 == [0; 32])
                || earlier_generation <= prior_generation
                || earlier_generation >= generation
                || earlier_id == [0; 32]
                || earlier_id == grant_id
                || earlier_active
                    .values()
                    .any(|grant: &ActiveGrant1008| grant.grant_id == earlier_id)
            {
                return Err(invalid("WSFR earlier live grants are not canonical"));
            }
            if !live_ids.insert(earlier_id)
                || (earlier_head != [0; 32] && !certificate_heads.insert(earlier_head))
            {
                return Err(invalid(
                    "WSFR duplicate earlier active identity or certificate head",
                ));
            }
            earlier_active.insert(
                earlier_generation,
                ActiveGrant1008 {
                    grant_id: earlier_id,
                    head: earlier_head,
                },
            );
            prior_generation = earlier_generation;
        }
        live_total += earlier_count + usize::from(active == 1);
        if live_total > MAX_ACTIVE_GRANTS998 {
            return Err(invalid("WSFR live grant budget exceeded"));
        }
        previous = Some(reader_key);
        intents.insert(
            reader_key,
            PrincipalLane997 {
                generation,
                grant_id,
                head1008,
                active: active == 1,
                earlier_active,
            },
        );
    }
    let last_operation1010 = cursor.take::<32>()?;
    let history1010 = History1010::decode(&payload[cursor.pos..])?;
    if history1010.count() == u64::MAX
        || (last_operation1010 == [0; 32] && (!cfg!(test) || history1010.count() != 0))
    {
        return Err(invalid(
            "WSFR history checkpoint sequence or operation invalid",
        ));
    }
    if phase == WsfrPhase982::Retired && live_total != 0 {
        return Err(invalid(
            "WSFR remotely anchored retirement has live principals",
        ));
    }
    Ok(RegistryState982 {
        source,
        phase,
        intents,
        history1010,
        last_operation1010,
    })
}

pub(crate) fn verify_wsfr_state_extension992(
    witness: [u8; 32],
    previous: Option<&[u8]>,
    op: &SignedWsfrTransition982,
    next: &[u8],
) -> Result<(), DurabilityError> {
    op.verify()?;
    let mut expected = match previous {
        Some(bytes) => verify_wsfr_signed_image992(bytes, witness, op.source)?,
        None if op.kind == WsfrTransitionKind982::Open => RegistryState982 {
            source: op.source,
            phase: WsfrPhase982::Open,
            intents: BTreeMap::new(),
            history1010: History1010::default(),
            last_operation1010: [0; 32],
        },
        None => {
            return Err(invalid(
                "WSFR remotely anchored source must be opened first",
            ));
        }
    };
    expected.apply_operation1008(op)?;
    let actual = verify_wsfr_signed_image992(next, witness, op.source)?;
    if actual != expected || actual.encode() != next[..next.len() - 64] {
        return Err(invalid(
            "WSFR remote source anchor rejects stale or divergent WS82 transition",
        ));
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct IssuerPin987 {
    source: WsfrSource982,
    enabled: bool,
    branch: [u8; 32],
    membership_epoch: u64,
    issue_digest: Sha256Digest,
    predecessor: Option<([u8; 32], u64)>,
}

impl IssuerPin987 {
    fn from_trusted(trusted: WsfrTrustedIssuer983, predecessor: Option<([u8; 32], u64)>) -> Self {
        Self {
            source: trusted.source,
            enabled: true,
            branch: trusted.branch,
            membership_epoch: trusted.membership_epoch,
            issue_digest: trusted.issue_digest,
            predecessor,
        }
    }

    fn matches(&self, trusted: WsfrTrustedIssuer983) -> bool {
        self.source == trusted.source
            && self.branch == trusted.branch
            && self.membership_epoch == trusted.membership_epoch
            && self.issue_digest == trusted.issue_digest
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct IssuerTrustState986 {
    trust_epoch: u64,
    pins: BTreeMap<([u8; 32], u64), IssuerPin987>,
}

impl IssuerTrustState986 {
    fn encode(&self) -> Vec<u8> {
        let mut bytes = ISSUER_TRUST_MAGIC986.to_vec();
        bytes.extend_from_slice(&self.trust_epoch.to_le_bytes());
        bytes.extend_from_slice(&(self.pins.len() as u32).to_le_bytes());
        for pin in self.pins.values() {
            source_bytes(&mut bytes, pin.source);
            bytes.push(u8::from(pin.enabled));
            bytes.extend_from_slice(&pin.branch);
            bytes.extend_from_slice(&pin.membership_epoch.to_le_bytes());
            bytes.extend_from_slice(&pin.issue_digest.0);
            let predecessor = pin.predecessor.unwrap_or(([0; 32], 0));
            bytes.extend_from_slice(&predecessor.0);
            bytes.extend_from_slice(&predecessor.1.to_le_bytes());
        }
        bytes
    }

    fn admits(&self, source: WsfrSource982) -> bool {
        self.pins
            .get(&(source.lineage, source.epoch))
            .is_some_and(|pin| pin.enabled && pin.source == source)
    }
}

pub struct WitnessReaderRegistry982 {
    directory: PathBuf,
    signer: SigningKey,
    _lock: File,
}

impl WitnessReaderRegistry982 {
    pub fn open(
        directory: impl Into<PathBuf>,
        signer: SigningKey,
    ) -> Result<Self, DurabilityError> {
        let directory = directory.into();
        fs::create_dir_all(&directory)?;
        File::open(&directory)?.sync_all()?;
        let lock = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(directory.join(".cfmd-wsfr982.lock"))?;
        lock.lock()?;
        Ok(Self {
            directory,
            signer,
            _lock: lock,
        })
    }

    pub fn issuer_trust_epoch986(&self) -> Result<Option<u64>, DurabilityError> {
        Ok(self.read_issuer_trust986()?.map(|state| state.trust_epoch))
    }

    pub fn admits_issuer986(&self, source: WsfrSource982) -> Result<bool, DurabilityError> {
        Ok(self
            .read_issuer_trust986()?
            .is_some_and(|state| state.admits(source)))
    }

    pub fn advance_issuer_trust986(
        &mut self,
        expected_epoch: Option<u64>,
        next_epoch: u64,
        additions: &[WsfrTrustedIssuer983],
        revocations: &[WsfrSource982],
    ) -> Result<(), DurabilityError> {
        let old = self.read_issuer_trust986()?;
        if old.is_none() {
            for entry in fs::read_dir(&self.directory)? {
                let entry = entry?;
                if entry.file_name().to_string_lossy().ends_with(".wsfr982") {
                    return Err(invalid(
                        "WSFR issuer trust missing while durable source states already exist",
                    ));
                }
            }
        }
        let expected_next = match &old {
            None if expected_epoch.is_none() => 1,
            Some(state) if expected_epoch == Some(state.trust_epoch) => state
                .trust_epoch
                .checked_add(1)
                .ok_or_else(|| invalid("WSFR issuer trust epoch overflow"))?,
            _ => {
                return Err(invalid(
                    "WSFR issuer trust epoch does not match durable witness state",
                ));
            }
        };
        if next_epoch != expected_next {
            return Err(invalid("WSFR issuer trust epoch must advance exactly once"));
        }
        if old.is_some() && !additions.is_empty() {
            return Err(invalid(
                "WSFR later source additions require signed predecessor succession",
            ));
        }
        let mut next = old.unwrap_or_else(|| IssuerTrustState986 {
            trust_epoch: 0,
            pins: BTreeMap::new(),
        });
        for addition in additions {
            let source = addition.source();
            if source.lineage == [0; 32] || source.epoch == 0 || source.issuer_key == [0; 32] {
                return Err(invalid("WSFR issuer pin contains invalid source identity"));
            }
            let identity = (source.lineage, source.epoch);
            match next.pins.get(&identity) {
                Some(pin) if pin.enabled && pin.matches(*addition) => {}
                Some(_) => {
                    return Err(invalid(
                        "WSFR historical issuer pin cannot be rebound or reenabled",
                    ));
                }
                None => {
                    if next.pins.values().any(|pin| pin.branch == addition.branch) {
                        return Err(invalid(
                            "WSFR bootstrap cannot include ambiguous branch successors",
                        ));
                    }
                    next.pins
                        .insert(identity, IssuerPin987::from_trusted(*addition, None));
                }
            }
        }
        for source in revocations {
            let identity = (source.lineage, source.epoch);
            let Some(pin) = next.pins.get(&identity) else {
                return Err(invalid("WSFR issuer revocation requires a pinned source"));
            };
            if pin.source != *source || !pin.enabled {
                return Err(invalid(
                    "WSFR issuer revocation cannot modify historical identity",
                ));
            }
            let state = self
                .read(*source)?
                .ok_or_else(|| invalid("WSFR source must be retired before issuer revocation"))?;
            if state.phase != WsfrPhase982::Retired || state.has_live_intents() {
                return Err(invalid(
                    "WSFR issuer revocation requires durable zero-reader retirement",
                ));
            }
            next.pins
                .get_mut(&identity)
                .expect("validated issuer identity")
                .enabled = false;
        }
        if next.pins.is_empty() || next.pins.len() > MAX_TRUSTED_ISSUERS986 {
            return Err(invalid(
                "WSFR issuer trust set empty or exceeds canonical limit",
            ));
        }
        next.trust_epoch = next_epoch;
        self.persist_issuer_trust986(&next)
    }

    pub fn advance_issuer_successor987(
        &mut self,
        expected_epoch: u64,
        next_epoch: u64,
        proof: &WsfrAuthenticatedSuccessor987,
    ) -> Result<(), DurabilityError> {
        proof.verify()?;
        let mut state = self
            .read_issuer_trust986()?
            .ok_or_else(|| invalid("WSFR successor requires established witness trust"))?;
        if state.trust_epoch != expected_epoch || expected_epoch.checked_add(1) != Some(next_epoch)
        {
            return Err(invalid(
                "WSFR successor trust epoch does not match durable CAS",
            ));
        }
        let old = proof.predecessor;
        let next = proof.successor;
        let old_id = (old.source.lineage, old.source.epoch);
        let next_id = (next.source.lineage, next.source.epoch);
        if !state.pins.get(&old_id).is_some_and(|pin| pin.matches(old)) {
            return Err(invalid(
                "WSFR successor predecessor is not an exact trusted SourceIssue",
            ));
        }
        if state.pins.contains_key(&next_id)
            || state
                .pins
                .values()
                .any(|pin| pin.branch == old.branch && pin.predecessor == Some(old_id))
        {
            return Err(invalid(
                "WSFR predecessor has already been succeeded or rebound",
            ));
        }
        let old_state = self
            .read(old.source)?
            .ok_or_else(|| invalid("WSFR successor predecessor source state is missing"))?;
        if old_state.phase != WsfrPhase982::Retired || old_state.has_live_intents() {
            return Err(invalid(
                "WSFR successor requires retired predecessor and zero live intents",
            ));
        }
        if state.pins.len() == MAX_TRUSTED_ISSUERS986 {
            return Err(invalid("WSFR successor exceeds finite issuer pin capacity"));
        }
        state
            .pins
            .insert(next_id, IssuerPin987::from_trusted(next, Some(old_id)));
        state.trust_epoch = next_epoch;
        self.persist_issuer_trust986(&state)
    }

    /// Trusted witness-administration cutover, never exposed as a remote
    /// self-enrollment RPC. It requires the prior durable issuer pin, a complete
    /// signed all-witness retirement certificate and independently pinned
    /// historical root/policy/chain heads. Local acceptance is fail-closed;
    /// physical distributed consensus and rollback resistance remain separate.
    fn membership_candidate988(
        &self,
        expected_epoch: u64,
        next_epoch: u64,
        proof: &WsfrAuthenticatedMembershipSuccessor988,
        retirement: &WsfrRetirementProof982,
        witnesses: &[WsfrWitness982<'_>],
        enrollment: &ReceiverWitnessEnrollment980,
        independently_anchored_roots: &kernel_auth::TrustRootSet,
        independently_anchored_policy: &crate::ReplicationPeerAuthPolicy,
        predecessor_transitions: &[crate::HistoricalTrustTransition860],
        successor_transitions: &[crate::HistoricalTrustTransition860],
        predecessor_issue: &crate::SignedReplicationPeerEvidence,
        successor_issue: &crate::SignedReplicationPeerEvidence,
        pinned_predecessor_head: Sha256Digest,
        pinned_successor_head: Sha256Digest,
    ) -> Result<IssuerTrustState986, DurabilityError> {
        proof.verify_pinned_history988(
            independently_anchored_roots,
            independently_anchored_policy,
            predecessor_transitions,
            successor_transitions,
            predecessor_issue,
            successor_issue,
            pinned_predecessor_head,
            pinned_successor_head,
        )?;
        retirement.verify_against_cohort988(witnesses, enrollment)?;
        if retirement.source() != proof.predecessor.source {
            return Err(invalid(
                "WSFR membership successor retirement certificate has wrong predecessor",
            ));
        }
        let mut state = self.read_issuer_trust986()?.ok_or_else(|| {
            invalid("WSFR membership successor requires established witness trust")
        })?;
        if state.trust_epoch != expected_epoch || expected_epoch.checked_add(1) != Some(next_epoch)
        {
            return Err(invalid(
                "WSFR membership successor requires exact durable trust CAS",
            ));
        }
        let old_id = (
            proof.predecessor.source.lineage,
            proof.predecessor.source.epoch,
        );
        let next_id = (proof.successor.source.lineage, proof.successor.source.epoch);
        if !state
            .pins
            .get(&old_id)
            .is_some_and(|pin| pin.matches(proof.predecessor))
            || state.pins.contains_key(&next_id)
            || state.pins.values().any(|pin| {
                pin.branch == proof.predecessor.branch && pin.predecessor == Some(old_id)
            })
        {
            return Err(invalid(
                "WSFR membership successor has missing predecessor or conflicting branch",
            ));
        }
        let old_state = self
            .read(proof.predecessor.source)?
            .ok_or_else(|| invalid("WSFR membership successor requires local predecessor state"))?;
        if old_state.phase != WsfrPhase982::Retired || old_state.has_live_intents() {
            return Err(invalid(
                "WSFR membership successor requires local durable zero-reader retirement",
            ));
        }
        if state.pins.len() >= MAX_TRUSTED_ISSUERS986 {
            return Err(invalid(
                "WSFR membership successor exceeds finite pin capacity",
            ));
        }
        state.pins.insert(
            next_id,
            IssuerPin987::from_trusted(proof.successor, Some(old_id)),
        );
        state.trust_epoch = next_epoch;
        Ok(state)
    }

    #[cfg(test)]
    fn advance_issuer_membership988(
        &mut self,
        expected_epoch: u64,
        next_epoch: u64,
        proof: &WsfrAuthenticatedMembershipSuccessor988,
        retirement: &WsfrRetirementProof982,
        witnesses: &[WsfrWitness982<'_>],
        enrollment: &ReceiverWitnessEnrollment980,
        independently_anchored_roots: &kernel_auth::TrustRootSet,
        independently_anchored_policy: &crate::ReplicationPeerAuthPolicy,
        predecessor_transitions: &[crate::HistoricalTrustTransition860],
        successor_transitions: &[crate::HistoricalTrustTransition860],
        predecessor_issue: &crate::SignedReplicationPeerEvidence,
        successor_issue: &crate::SignedReplicationPeerEvidence,
        pinned_predecessor_head: Sha256Digest,
        pinned_successor_head: Sha256Digest,
    ) -> Result<(), DurabilityError> {
        let state = self.membership_candidate988(
            expected_epoch,
            next_epoch,
            proof,
            retirement,
            witnesses,
            enrollment,
            independently_anchored_roots,
            independently_anchored_policy,
            predecessor_transitions,
            successor_transitions,
            predecessor_issue,
            successor_issue,
            pinned_predecessor_head,
            pinned_successor_head,
        )?;
        self.persist_issuer_trust986(&state)
    }

    /// A terminal WS93 head is an immutable cross-domain fencing certificate.
    /// The local signed WS82 image must be byte-for-byte identical to the
    /// independent remote image, not merely have the same Retired phase.
    pub fn require_remote_retirement994(
        &self,
        source: WsfrSource982,
        source_anchor: &crate::TcpWsfrSourceStateAnchorVerifier992,
    ) -> Result<(), DurabilityError> {
        if source_anchor.pinned_witness_key() != self.signer.verifying_key().to_bytes()
            || !self.admits_issuer986(source)?
        {
            return Err(invalid(
                "WSFR cross-anchor retirement requires exact witness and trusted source",
            ));
        }
        let remote = source_anchor.read_committed_head993(source, &self.signer)?;
        let last_operation = decode_wsfr_operation982(&remote.operation_bytes)?;
        if last_operation.source != source
            || last_operation.kind != WsfrTransitionKind982::Retire
            || remote.operation_digest != sha256(&remote.operation_bytes).0
            || remote.sequence < 3
            || remote.predecessor_digest == [0; 32]
        {
            return Err(invalid(
                "WSFR cross-anchor retirement requires terminal signed WS93 transition",
            ));
        }
        let remote_state = verify_wsfr_signed_image992(
            &remote.signed_image,
            self.signer.verifying_key().to_bytes(),
            source,
        )?;
        if remote_state.phase != WsfrPhase982::Retired || remote_state.has_live_intents() {
            return Err(invalid(
                "WSFR cross-anchor predecessor remains live or unretired",
            ));
        }
        let local_bytes = fs::read(self.path(source))?;
        if local_bytes != remote.signed_image || self.read(source)? != Some(remote_state) {
            return Err(invalid(
                "WSFR cross-anchor local WS82 differs from independently committed WS93",
            ));
        }
        Ok(())
    }

    pub fn issuer_trust_head989(&self) -> Result<crate::WsfrTrustHead989, DurabilityError> {
        let state = self
            .read_issuer_trust986()?
            .ok_or_else(|| invalid("WSFR anchor requires an existing signed trust state"))?;
        let bytes = fs::read(self.directory.join(ISSUER_TRUST_FILE986))?;
        let mut reconstructed = state.encode();
        reconstructed.extend_from_slice(&self.signer.sign(&reconstructed).to_bytes());
        if bytes != reconstructed {
            return Err(invalid(
                "WSFR trust snapshot differs from verified canonical encoding",
            ));
        }
        crate::WsfrTrustHead989::from_signed_snapshot(
            self.signer.verifying_key().to_bytes(),
            state.trust_epoch,
            &bytes,
        )
    }

    pub fn admits_issuer_anchored989(
        &self,
        source: WsfrSource982,
        anchor: &crate::WsfrMonotoneAnchor989,
    ) -> Result<bool, DurabilityError> {
        anchor.require_committed989(self.issuer_trust_head989()?)?;
        self.admits_issuer986(source)
    }

    pub fn admits_issuer_at_independent_anchor989(
        &self,
        source: WsfrSource982,
        anchor: &crate::WsfrAnchorVerifier989,
    ) -> Result<bool, DurabilityError> {
        anchor.require_committed989(self.issuer_trust_head989()?)?;
        self.admits_issuer986(source)
    }

    #[cfg(test)]
    pub fn recover_prepared_membership989(
        &self,
        anchor: &mut crate::WsfrMonotoneAnchor989,
    ) -> Result<(), DurabilityError> {
        let observed = self.issuer_trust_head989()?;
        if anchor.pending_recovery989()? != Some(observed) {
            return Err(invalid(
                "WSFR membership recovery cannot confirm a nonmatching witness head",
            ));
        }
        anchor.confirm989(observed)
    }

    /// Resolves a lost WA89 confirmation only when the witness has durably
    /// published the exact successor head and the independently serialized
    /// predecessor WS93 is still terminal. A prepared future head with an old
    /// local WI87 is deliberately left pending: no implicit abort or rebind.
    pub fn recover_cross_anchored_membership995(
        &self,
        predecessor: WsfrSource982,
        anchor: &mut crate::WsfrMonotoneAnchor989,
        source_anchor: &crate::TcpWsfrSourceStateAnchorVerifier992,
    ) -> Result<bool, DurabilityError> {
        self.require_remote_retirement994(predecessor, source_anchor)?;
        let state = self
            .read_issuer_trust986()?
            .ok_or_else(|| invalid("WSFR membership repair requires durable WI87"))?;
        let predecessor_id = (predecessor.lineage, predecessor.epoch);
        let old = state
            .pins
            .get(&predecessor_id)
            .ok_or_else(|| invalid("WSFR membership repair predecessor is not pinned"))?;
        if old.source != predecessor {
            return Err(invalid(
                "WSFR membership repair predecessor identity differs",
            ));
        }
        let successors = state
            .pins
            .values()
            .filter(|pin| {
                pin.predecessor == Some(predecessor_id) && pin.branch == old.branch && pin.enabled
            })
            .count();
        if successors != 1 {
            return Err(invalid(
                "WSFR membership repair requires exactly one published successor",
            ));
        }
        let observed = self.issuer_trust_head989()?;
        if observed.epoch() != state.trust_epoch {
            return Err(invalid(
                "WSFR membership repair local trust epoch inconsistent",
            ));
        }
        match anchor.pending_recovery989()? {
            Some(pending) if pending == observed => {
                anchor.confirm989(observed)?;
                anchor.require_committed989(observed)?;
                Ok(true)
            }
            Some(_) => Err(invalid(
                "WSFR membership repair cannot confirm a missing or rolled-back WI87",
            )),
            None => {
                anchor.require_committed989(observed)?;
                Ok(false)
            }
        }
    }

    /// Rebuild an externally retainable WI87 successor image using the same
    /// independently authenticated proofs as the normal membership cutover.
    /// The administrator must durably retain this image and every proof outside
    /// the witness fault domain before preparing WA89; this method does not
    /// prepare, publish or confirm any trust state.
    pub fn signed_membership_candidate996(
        &self,
        evidence: &WsfrMembershipEvidence996<'_, '_>,
    ) -> Result<Vec<u8>, DurabilityError> {
        self.require_remote_retirement994(
            evidence.proof.predecessor.source,
            evidence.source_anchor,
        )?;
        let candidate = self.membership_candidate988(
            evidence.expected_epoch,
            evidence.next_epoch,
            evidence.proof,
            evidence.retirement,
            evidence.witnesses,
            evidence.enrollment,
            evidence.independently_anchored_roots,
            evidence.independently_anchored_policy,
            evidence.predecessor_transitions,
            evidence.successor_transitions,
            evidence.predecessor_issue,
            evidence.successor_issue,
            evidence.pinned_predecessor_head,
            evidence.pinned_successor_head,
        )?;
        let mut bytes = candidate.encode();
        bytes.extend_from_slice(&self.signer.sign(&bytes).to_bytes());
        Ok(bytes)
    }

    /// Recover a prepared WA89 transition while the local WI87 is still old.
    /// No cancellation, automatic bootstrap, fallback or inferred successor:
    /// the caller supplies a separately retained signed image plus complete
    /// original membership/retirement evidence for a fresh verification.
    /// Independent WA89 must already be prepared for precisely this image.
    pub fn roll_forward_prepared_membership996(
        &mut self,
        evidence: &WsfrMembershipEvidence996<'_, '_>,
        externally_retained_signed_candidate: &[u8],
        anchor: &mut crate::WsfrMonotoneAnchor989,
    ) -> Result<(), DurabilityError> {
        let candidate_head = crate::WsfrTrustHead989::from_signed_snapshot(
            self.signer.verifying_key().to_bytes(),
            evidence.next_epoch,
            externally_retained_signed_candidate,
        )?;
        let local_old_head = self.issuer_trust_head989()?;
        if local_old_head.epoch() != evidence.expected_epoch {
            return Err(invalid(
                "WSFR roll-forward requires the exact preceding local trust epoch",
            ));
        }
        anchor.require_prepared996(local_old_head, candidate_head)?;
        let derived = self.signed_membership_candidate996(evidence)?;
        if derived != externally_retained_signed_candidate {
            return Err(invalid(
                "WSFR roll-forward requires retained WI87 to equal independently reverified successor",
            ));
        }
        anchor.require_prepared996(local_old_head, candidate_head)?;
        let candidate = self.membership_candidate988(
            evidence.expected_epoch,
            evidence.next_epoch,
            evidence.proof,
            evidence.retirement,
            evidence.witnesses,
            evidence.enrollment,
            evidence.independently_anchored_roots,
            evidence.independently_anchored_policy,
            evidence.predecessor_transitions,
            evidence.successor_transitions,
            evidence.predecessor_issue,
            evidence.successor_issue,
            evidence.pinned_predecessor_head,
            evidence.pinned_successor_head,
        )?;
        self.persist_issuer_trust986(&candidate)?;
        let observed = self.issuer_trust_head989()?;
        if observed != candidate_head {
            return Err(invalid(
                "WSFR roll-forward published head differs from independent WA89 pending",
            ));
        }
        anchor.confirm989(observed)?;
        anchor.require_committed989(observed)
    }

    /// Cross-anchor cutover: the old source must be terminal on the separately
    /// pinned WS93 serialization authority before the WA89 trust-head CAS.
    /// A signed all-witness retirement receipt alone is not a WS93 proof.
    pub fn advance_issuer_membership_cross_anchored994(
        &mut self,
        expected_epoch: u64,
        next_epoch: u64,
        proof: &WsfrAuthenticatedMembershipSuccessor988,
        retirement: &WsfrRetirementProof982,
        witnesses: &[WsfrWitness982<'_>],
        enrollment: &ReceiverWitnessEnrollment980,
        independently_anchored_roots: &kernel_auth::TrustRootSet,
        independently_anchored_policy: &crate::ReplicationPeerAuthPolicy,
        predecessor_transitions: &[crate::HistoricalTrustTransition860],
        successor_transitions: &[crate::HistoricalTrustTransition860],
        predecessor_issue: &crate::SignedReplicationPeerEvidence,
        successor_issue: &crate::SignedReplicationPeerEvidence,
        pinned_predecessor_head: Sha256Digest,
        pinned_successor_head: Sha256Digest,
        anchor: &mut crate::WsfrMonotoneAnchor989,
        source_anchor: &crate::TcpWsfrSourceStateAnchorVerifier992,
    ) -> Result<(), DurabilityError> {
        self.require_remote_retirement994(proof.predecessor.source, source_anchor)?;
        let candidate = self.membership_candidate988(
            expected_epoch,
            next_epoch,
            proof,
            retirement,
            witnesses,
            enrollment,
            independently_anchored_roots,
            independently_anchored_policy,
            predecessor_transitions,
            successor_transitions,
            predecessor_issue,
            successor_issue,
            pinned_predecessor_head,
            pinned_successor_head,
        )?;
        let old = self.issuer_trust_head989()?;
        let mut encoded = candidate.encode();
        encoded.extend_from_slice(&self.signer.sign(&encoded).to_bytes());
        let next = crate::WsfrTrustHead989::from_signed_snapshot(
            self.signer.verifying_key().to_bytes(),
            candidate.trust_epoch,
            &encoded,
        )?;
        anchor.prepare989(old, next)?;
        self.persist_issuer_trust986(&candidate)?;
        let observed = self.issuer_trust_head989()?;
        if observed != next {
            return Err(invalid(
                "WSFR membership witness head differs from prepared remote anchor",
            ));
        }
        anchor.confirm989(observed)
    }

    fn read_issuer_trust986(&self) -> Result<Option<IssuerTrustState986>, DurabilityError> {
        let path = self.directory.join(ISSUER_TRUST_FILE986);
        let file = match File::open(path) {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error.into()),
        };
        let max = 4 + 8 + 4 + MAX_TRUSTED_ISSUERS986 * ISSUER_PIN_BYTES987 + 64;
        if file.metadata()?.len() > max as u64 {
            return Err(invalid("WSFR issuer trust state too large"));
        }
        let mut bytes = Vec::new();
        file.take(max as u64 + 1).read_to_end(&mut bytes)?;
        if bytes.len() < 4 + 8 + 4 + ISSUER_PIN_BYTES987 + 64 || bytes.len() > max {
            return Err(invalid("WSFR issuer trust state has invalid length"));
        }
        let signed_len = bytes.len() - 64;
        self.signer
            .verifying_key()
            .verify_strict(
                &bytes[..signed_len],
                &Signature::from_bytes(
                    bytes[signed_len..]
                        .try_into()
                        .map_err(|_| invalid("WSFR issuer trust signature length"))?,
                ),
            )
            .map_err(|_| invalid("WSFR issuer trust witness signature is invalid"))?;
        let mut cursor = Cursor982::new(&bytes[..signed_len]);
        if cursor.take::<4>()? != ISSUER_TRUST_MAGIC986 {
            return Err(invalid("WSFR issuer trust magic is invalid"));
        }
        let trust_epoch = u64::from_le_bytes(cursor.take::<8>()?);
        let count = u32::from_le_bytes(cursor.take::<4>()?) as usize;
        if trust_epoch == 0
            || count == 0
            || count > MAX_TRUSTED_ISSUERS986
            || cursor.remaining() != count * ISSUER_PIN_BYTES987
        {
            return Err(invalid("WSFR issuer trust record is noncanonical"));
        }
        let mut pins = BTreeMap::new();
        let mut previous = None;
        for _ in 0..count {
            let source = cursor.source()?;
            let flag = cursor.take::<1>()?[0];
            let branch = cursor.take::<32>()?;
            let membership_epoch = u64::from_le_bytes(cursor.take::<8>()?);
            let issue_digest = Sha256Digest(cursor.take::<32>()?);
            let predecessor_lineage = cursor.take::<32>()?;
            let predecessor_epoch = u64::from_le_bytes(cursor.take::<8>()?);
            let predecessor = if predecessor_lineage == [0; 32] && predecessor_epoch == 0 {
                None
            } else if predecessor_lineage == [0; 32] || predecessor_epoch == 0 {
                return Err(invalid("WSFR predecessor encoding is noncanonical"));
            } else {
                Some((predecessor_lineage, predecessor_epoch))
            };
            let identity = (source.lineage, source.epoch);
            if source.lineage == [0; 32]
                || source.epoch == 0
                || source.issuer_key == [0; 32]
                || branch == [0; 32]
                || membership_epoch == 0
                || issue_digest.0 == [0; 32]
                || flag > 1
                || previous.is_some_and(|prev| prev >= identity)
            {
                return Err(invalid("WSFR issuer trust order or identity is invalid"));
            }
            previous = Some(identity);
            pins.insert(
                identity,
                IssuerPin987 {
                    source,
                    enabled: flag == 1,
                    branch,
                    membership_epoch,
                    issue_digest,
                    predecessor,
                },
            );
        }
        let mut roots = BTreeSet::new();
        let mut successors = BTreeSet::new();
        for pin in pins.values() {
            if let Some(predecessor) = pin.predecessor {
                let prior = pins
                    .get(&predecessor)
                    .ok_or_else(|| invalid("WSFR successor refers to missing predecessor"))?;
                if prior.branch != pin.branch
                    || (prior.membership_epoch != pin.membership_epoch
                        && prior.membership_epoch.checked_add(1) != Some(pin.membership_epoch))
                    || prior.source.epoch.checked_add(1) != Some(pin.source.epoch)
                    || !successors.insert(predecessor)
                {
                    return Err(invalid(
                        "WSFR successor branch forks or epoch chain invalid",
                    ));
                }
            } else if !roots.insert(pin.branch) {
                return Err(invalid(
                    "WSFR issuer trust has multiple roots in one branch",
                ));
            }
        }
        Ok(Some(IssuerTrustState986 { trust_epoch, pins }))
    }

    #[cfg(test)]
    fn test_issuer_trust_crash_boundary986(&self, step: &str) {
        if std::env::var("CFMD_WSFR986_CRASH_STEP").ok().as_deref() == Some(step) {
            fs::write(self.directory.join("trust-boundary-reached"), step).unwrap();
            loop {
                std::thread::sleep(std::time::Duration::from_secs(60));
            }
        }
    }

    fn persist_issuer_trust986(&self, state: &IssuerTrustState986) -> Result<(), DurabilityError> {
        let path = self.directory.join(ISSUER_TRUST_FILE986);
        let pending = self.directory.join(format!(
            ".cfmd-wsfr986-issuer-trust.pending-{}",
            std::process::id()
        ));
        let mut bytes = state.encode();
        bytes.extend_from_slice(&self.signer.sign(&bytes).to_bytes());
        let _ = fs::remove_file(&pending);
        let mut file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&pending)?;
        file.write_all(&bytes)?;
        #[cfg(test)]
        self.test_issuer_trust_crash_boundary986("write");
        file.sync_all()?;
        #[cfg(test)]
        self.test_issuer_trust_crash_boundary986("sync");
        drop(file);
        fs::rename(&pending, &path)?;
        #[cfg(test)]
        self.test_issuer_trust_crash_boundary986("rename");
        File::open(&self.directory)?.sync_all()?;
        #[cfg(test)]
        self.test_issuer_trust_crash_boundary986("dirsync");
        Ok(())
    }

    /// Explicit roll-forward of the local WS82 materialization from the signed
    /// authoritative remote WS93 head. Never rolls local state backwards.
    pub fn recover_anchored993(
        &mut self,
        source: WsfrSource982,
        anchor: &crate::TcpWsfrSourceStateAnchorVerifier992,
    ) -> Result<bool, DurabilityError> {
        if anchor.pinned_witness_key() != self.signer.verifying_key().to_bytes()
            || !self.admits_issuer986(source)?
        {
            return Err(invalid(
                "WSFR recovery requires exact enrolled witness and source",
            ));
        }
        let current = self.read(source)?;
        let head = anchor.read_recovery_head1010(source, &self.signer, current.as_ref())?;
        let remote = verify_wsfr_signed_image992(
            &head.signed_image,
            self.signer.verifying_key().to_bytes(),
            source,
        )?;
        if current.as_ref() == Some(&remote) {
            return Ok(false);
        }
        self.persist(&remote)?;
        Ok(true)
    }

    /// One-step roll-forward of an independently signed Release after a lost
    /// local acknowledgement. Exact predecessor image CAS and reader signature
    /// are mandatory; releases missing multiple history links remain blocked.
    pub fn recover_signed_release999(
        &mut self,
        source: WsfrSource982,
        anchor: &crate::TcpWsfrSourceStateAnchorVerifier992,
    ) -> Result<bool, DurabilityError> {
        if anchor.pinned_witness_key() != self.signer.verifying_key().to_bytes()
            || !self.admits_issuer986(source)?
        {
            return Err(invalid(
                "WSFR signed release recovery requires enrolled witness and source",
            ));
        }
        let local = self
            .read(source)?
            .ok_or_else(|| invalid("WSFR signed release requires existing local source state"))?;
        let remote_head = anchor.read_committed_head993(source, &self.signer)?;
        let remote = verify_wsfr_signed_image992(
            &remote_head.signed_image,
            self.signer.verifying_key().to_bytes(),
            source,
        )?;
        if local == remote {
            return Ok(false);
        }
        let operation = decode_wsfr_operation982(&remote_head.operation_bytes)?;
        operation.verify()?;
        if operation.source != source
            || remote_head.sequence < 2
            || !matches!(operation.kind, WsfrTransitionKind982::Release(_))
            || remote_head.operation_digest != sha256(&encode_wsfr_operation982(&operation)).0
        {
            return Err(invalid(
                "WSFR remote release recovery requires an exact signed Release head",
            ));
        }
        let mut signed_local = local.encode();
        signed_local.extend_from_slice(&self.signer.sign(&signed_local).to_bytes());
        if remote_head.predecessor_digest != sha256(&signed_local).0 {
            return Err(invalid(
                "WSFR release predecessor differs from exact witness-signed state",
            ));
        }
        let mut expected = local;
        if !expected.apply_operation1008(&operation)? || expected != remote {
            return Err(invalid(
                "WSFR remote release is not the exact next state transition",
            ));
        }
        self.persist(&remote)?;
        Ok(true)
    }

    /// The historical Register receipt proves that this exact generation once
    /// entered the independently serialized state. On a non-rollbackable WS93
    /// history, disappearance from the active set proves its unique Release.
    pub(crate) fn release_with_admission1006(
        &mut self,
        release: SignedWsfrTransition982,
        register: SignedWsfrTransition982,
        admission: WsfrReceipt982,
        anchor: &crate::TcpWsfrSourceStateAnchorVerifier992,
    ) -> Result<WsfrReceipt982, DurabilityError> {
        release.verify()?;
        register.verify()?;
        let reader = match (release.kind, register.kind) {
            (WsfrTransitionKind982::Release(reader), WsfrTransitionKind982::Register(original))
                if reader == original
                    && release.source == register.source
                    && release.reservation1008 == register.reservation1008 =>
            {
                reader
            }
            _ => {
                return Err(invalid(
                    "WSFR Release proof does not identify exact admitted grant",
                ));
            }
        };
        let pinned = self.signer.verifying_key().to_bytes();
        admission.verify_for_operation(pinned, &register)?;
        if admission.phase != WsfrPhase982::Open
            || admission.live_intents == 0
            || anchor.pinned_witness_key() != pinned
            || !self.admits_issuer986(release.source)?
        {
            return Err(invalid(
                "WSFR Release proof requires original live anchored admission",
            ));
        }
        let state = self
            .read(release.source)?
            .ok_or_else(|| invalid("WSFR Release proof requires original local source"))?;
        let lane = state
            .intents
            .get(&reader.reader_key)
            .ok_or_else(|| invalid("WSFR Release proof principal missing from local state"))?;
        let grant_head = register
            .reservation1008
            .as_ref()
            .map_or([0; 32], |cert| cert.head);
        if lane.matches_live1008(reader, grant_head) {
            return self.apply_anchored_verified1013(release, anchor);
        }
        let absent = if reader.generation == lane.generation {
            lane.grant_id == reader.intent_id && lane.head1008 == grant_head && !lane.active
        } else {
            reader.generation > 0
                && reader.generation < lane.generation
                && !lane.earlier_active.contains_key(&reader.generation)
        };
        if !absent {
            return Err(invalid(
                "WSFR Release proof generation is not known released",
            ));
        }
        let head = anchor.read_committed_head993(release.source, &self.signer)?;
        let mut local_image = state.encode();
        local_image.extend_from_slice(&self.signer.sign(&local_image).to_bytes());
        if head.signed_image != local_image {
            return Err(invalid(
                "WSFR Release proof requires exact local and remote current image",
            ));
        }
        File::open(&self.directory)?.sync_all()?;
        Ok(state.receipt(&self.signer, sha256(&encode_wsfr_operation982(&release))))
    }

    /// Observe an already admitted grant without performing a Register or
    /// publishing a state. The authority's current lane must agree with the
    /// independently anchored witness high-water and grant identity.
    pub(crate) fn require_live_grant1007(
        &self,
        register: SignedWsfrTransition982,
        current: &crate::WsfrGenerationReservation999,
        anchor: &crate::TcpWsfrSourceStateAnchorVerifier992,
    ) -> Result<WsfrReceipt982, DurabilityError> {
        register.verify()?;
        let reader = match register.kind {
            WsfrTransitionKind982::Register(reader) => reader,
            _ => return Err(invalid("WSFR live proof requires original Register")),
        };
        let pinned = self.signer.verifying_key().to_bytes();
        if anchor.pinned_witness_key() != pinned
            || !self.admits_issuer986(register.source)?
            || current.source != register.source
            || current.principal != reader.reader_key
            || current.generation < reader.generation
        {
            return Err(invalid("WSFR live proof source or authority lane mismatch"));
        }
        let state = self
            .read(register.source)?
            .ok_or_else(|| invalid("WSFR live proof requires local materialization"))?;
        let lane = state
            .intents
            .get(&reader.reader_key)
            .ok_or_else(|| invalid("WSFR live proof principal absent"))?;
        let original = register
            .reservation1008
            .as_ref()
            .ok_or_else(|| invalid("WSFR live proof requires exact certified Register"))?;
        if state.phase != WsfrPhase982::Open
            || !lane.matches_live1008(reader, original.head)
            || lane.generation != current.generation
            || lane.grant_id != current.grant_id
            || lane.head1008 != current.head
        {
            return Err(invalid(
                "WSFR live proof grant absent, frozen, or authority high-water differs",
            ));
        }
        let head = anchor.read_committed_head993(register.source, &self.signer)?;
        let mut local_image = state.encode();
        local_image.extend_from_slice(&self.signer.sign(&local_image).to_bytes());
        if head.signed_image != local_image {
            return Err(invalid(
                "WSFR live proof requires exact local and remote current image",
            ));
        }
        File::open(&self.directory)?.sync_all()?;
        Ok(state.receipt(&self.signer, sha256(&encode_wsfr_operation982(&register))))
    }

    pub(crate) fn observe_anchored_source1026(
        &self,
        source: WsfrSource982,
        request: Sha256Digest,
        anchor: &crate::TcpWsfrSourceStateAnchorVerifier992,
    ) -> Result<WsfrReceipt982, DurabilityError> {
        if anchor.pinned_witness_key() != self.signer.verifying_key().to_bytes()
            || !self.admits_issuer986(source)?
        {
            return Err(invalid(
                "WSFR source observation requires exact enrolled issuer and anchor",
            ));
        }
        let state = self
            .read(source)?
            .ok_or_else(|| invalid("WSFR source observation requires existing source"))?;
        let head = anchor.read_committed_head993(source, &self.signer)?;
        let mut local = state.encode();
        local.extend_from_slice(&self.signer.sign(&local).to_bytes());
        if head.signed_image != local {
            return Err(invalid(
                "WSFR source observation local and remote state differ",
            ));
        }
        File::open(&self.directory)?.sync_all()?;
        Ok(state.receipt(&self.signer, request))
    }

    pub(crate) fn apply_anchored992(
        &mut self,
        op: SignedWsfrTransition982,
        anchor: &crate::TcpWsfrSourceStateAnchorVerifier992,
    ) -> Result<WsfrReceipt982, DurabilityError> {
        op.verify()?;
        self.apply_anchored_verified1013(op, anchor)
    }

    // Only the two paths above and release_with_admission1006 (which verifies
    // both exact signed operations) can enter this same-process transition.
    fn apply_anchored_verified1013(
        &mut self,
        op: SignedWsfrTransition982,
        anchor: &crate::TcpWsfrSourceStateAnchorVerifier992,
    ) -> Result<WsfrReceipt982, DurabilityError> {
        let existing = self.read(op.source)?;
        let mut state = match existing {
            Some(state) => state,
            None if op.kind == WsfrTransitionKind982::Open => RegistryState982 {
                source: op.source,
                phase: WsfrPhase982::Open,
                intents: BTreeMap::new(),
                history1010: History1010::default(),
                last_operation1010: [0; 32],
            },
            None => return Err(invalid("WSFR anchored source must be opened first")),
        };
        state.apply_verified_operation1013(&op)?;
        let mut signed_image = state.encode();
        signed_image.extend_from_slice(&self.signer.sign(&signed_image).to_bytes());
        anchor.commit_before_publish992(&op, &signed_image)?;
        #[cfg(all(test, target_os = "linux"))]
        {
            let boundary = match op.kind {
                WsfrTransitionKind982::Register(_) => "register",
                WsfrTransitionKind982::Release(_) => "release",
                _ => "other",
            };
            if std::env::var("CFMD_CONT1006_WITNESS_SIGKILL")
                .ok()
                .as_deref()
                == Some(boundary)
            {
                let status = std::process::Command::new("kill")
                    .arg("-9")
                    .arg(std::process::id().to_string())
                    .status()
                    .unwrap();
                assert!(status.success());
                std::process::abort();
            }
        }
        self.persist(&state)?;
        Ok(state.receipt(&self.signer, sha256(&encode_wsfr_operation982(&op))))
    }

    #[cfg(test)]
    pub(crate) fn apply(
        &mut self,
        op: SignedWsfrTransition982,
    ) -> Result<WsfrReceipt982, DurabilityError> {
        op.verify()?;
        let current = self.read(op.source)?;
        let mut state = match current {
            Some(current) => current,
            None if op.kind == WsfrTransitionKind982::Open => RegistryState982 {
                source: op.source,
                phase: WsfrPhase982::Open,
                intents: BTreeMap::new(),
                history1010: History1010::default(),
                last_operation1010: [0; 32],
            },
            None => {
                return Err(invalid(
                    "WSFR source must be explicitly issuer-opened before transitions",
                ));
            }
        };
        let changed = state.apply_operation1008(&op)?;
        if changed || self.read(op.source)?.is_none() {
            self.persist(&state)?;
        }
        Ok(state.receipt(&self.signer, sha256(&encode_wsfr_operation982(&op))))
    }

    pub fn observe(
        &self,
        source: WsfrSource982,
    ) -> Result<Option<WsfrReceipt982>, DurabilityError> {
        self.read(source)
            .map(|state| state.map(|s| s.receipt(&self.signer, Sha256Digest([0; 32]))))
    }

    fn path(&self, source: WsfrSource982) -> PathBuf {
        let mut name = String::with_capacity(96);
        for b in source.lineage {
            use std::fmt::Write as _;
            let _ = write!(name, "{b:02x}");
        }
        name.push('-');
        name.push_str(&format!("{:016x}", source.epoch));
        name.push_str(".wsfr982");
        self.directory.join(name)
    }

    fn read(&self, source: WsfrSource982) -> Result<Option<RegistryState982>, DurabilityError> {
        let file = match File::open(self.path(source)) {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error.into()),
        };
        let max = MAX_SIGNED_IMAGE998;
        if file.metadata()?.len() > max as u64 {
            return Err(invalid("WSFR state exceeds hard limit"));
        }
        let mut bytes = Vec::new();
        file.take(max as u64 + 1).read_to_end(&mut bytes)?;
        if bytes.len() < 4 + 72 + 1 + 4 + 64 || bytes.len() > max {
            return Err(invalid("WSFR state record has invalid length"));
        }
        Ok(Some(verify_wsfr_signed_image992(
            &bytes,
            self.signer.verifying_key().to_bytes(),
            source,
        )?))
    }

    #[cfg(test)]
    fn history_crash_boundary1010(&self, step: &str) {
        if std::env::var("CFMD_CONT1010_LOCAL_CRASH").as_deref() == Ok(step) {
            fs::write(self.directory.join("history-boundary-reached"), step).unwrap();
            loop {
                std::thread::sleep(std::time::Duration::from_secs(60));
            }
        }
    }

    fn persist(&self, state: &RegistryState982) -> Result<(), DurabilityError> {
        let path = self.path(state.source);
        let pending = path.with_extension(format!("wsfr982-pending-{}", std::process::id()));
        let mut bytes = state.encode();
        bytes.extend_from_slice(&self.signer.sign(&bytes).to_bytes());
        let _ = fs::remove_file(&pending);
        let mut file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&pending)?;
        file.write_all(&bytes)?;
        #[cfg(test)]
        self.history_crash_boundary1010("write");
        file.sync_all()?;
        #[cfg(test)]
        self.history_crash_boundary1010("sync");
        drop(file);
        fs::rename(&pending, &path)?;
        #[cfg(test)]
        self.history_crash_boundary1010("rename");
        File::open(&self.directory)?.sync_all()?;
        #[cfg(test)]
        self.history_crash_boundary1010("dirsync");
        Ok(())
    }
}

struct Cursor982<'a> {
    bytes: &'a [u8],
    pos: usize,
}
impl<'a> Cursor982<'a> {
    const fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }
    fn remaining(&self) -> usize {
        self.bytes.len() - self.pos
    }
    fn take<const N: usize>(&mut self) -> Result<[u8; N], DurabilityError> {
        let end = self
            .pos
            .checked_add(N)
            .ok_or_else(|| invalid("WSFR cursor overflow"))?;
        let bytes = self
            .bytes
            .get(self.pos..end)
            .ok_or_else(|| invalid("WSFR truncated payload"))?;
        let out = bytes
            .try_into()
            .map_err(|_| invalid("WSFR invalid array length"))?;
        self.pos = end;
        Ok(out)
    }
    fn source(&mut self) -> Result<WsfrSource982, DurabilityError> {
        Ok(WsfrSource982 {
            lineage: self.take::<32>()?,
            epoch: u64::from_le_bytes(self.take::<8>()?),
            issuer_key: self.take::<32>()?,
        })
    }
}

pub(crate) fn encode_wsfr_operation982(op: &SignedWsfrTransition982) -> Vec<u8> {
    let mut bytes = OP_MAGIC.to_vec();
    source_bytes(&mut bytes, op.source);
    bytes.push(op.kind.tag());
    if let WsfrTransitionKind982::Register(reader) | WsfrTransitionKind982::Release(reader) =
        op.kind
    {
        bytes.extend_from_slice(&reader.intent_id);
        bytes.extend_from_slice(&reader.reader_key);
        bytes.extend_from_slice(&reader.generation.to_le_bytes());
        append_reservation1008(&mut bytes, op.reservation1008.as_ref());
    }
    bytes.extend_from_slice(&op.signature);
    bytes
}

pub(crate) fn decode_wsfr_operation982(
    bytes: &[u8],
) -> Result<SignedWsfrTransition982, DurabilityError> {
    let mut c = Cursor982::new(bytes);
    if c.take::<4>()? != OP_MAGIC {
        return Err(invalid("WSFR request magic invalid"));
    }
    let source = c.source()?;
    let kind = match c.take::<1>()?[0] {
        1 => WsfrTransitionKind982::Open,
        2 => WsfrTransitionKind982::Register(WsfrReader982 {
            intent_id: c.take()?,
            reader_key: c.take()?,
            generation: u64::from_le_bytes(c.take()?),
        }),
        3 => WsfrTransitionKind982::Release(WsfrReader982 {
            intent_id: c.take()?,
            reader_key: c.take()?,
            generation: u64::from_le_bytes(c.take()?),
        }),
        4 => WsfrTransitionKind982::Freeze,
        5 => WsfrTransitionKind982::Retire,
        _ => return Err(invalid("WSFR transition kind invalid")),
    };
    let reservation1008 = if matches!(
        kind,
        WsfrTransitionKind982::Register(_) | WsfrTransitionKind982::Release(_)
    ) {
        let bytes = c.take::<{ crate::wsfr_generation999::CERT_BYTES }>()?;
        if cfg!(test) && bytes == [0; crate::wsfr_generation999::CERT_BYTES] {
            None
        } else {
            Some(crate::WsfrGenerationReservation999::decode(
                &bytes,
                bytes[276..308].try_into().unwrap(),
            )?)
        }
    } else {
        None
    };
    let signature = c.take::<64>()?;
    if c.remaining() != 0 {
        return Err(invalid("WSFR request trailing bytes"));
    }
    let op = SignedWsfrTransition982 {
        source,
        kind,
        signature,
        reservation1008,
    };
    op.verify_after_certificate1013()?;
    Ok(op)
}

pub(crate) fn encode_wsfr_receipt982(receipt: &WsfrReceipt982) -> Vec<u8> {
    let mut out = OP_MAGIC.to_vec();
    source_bytes(&mut out, receipt.source);
    out.push(receipt.phase.tag());
    out.extend_from_slice(&receipt.total_intents.to_le_bytes());
    out.extend_from_slice(&receipt.live_intents.to_le_bytes());
    out.extend_from_slice(&receipt.state_digest.0);
    out.extend_from_slice(&receipt.request_digest.0);
    out.extend_from_slice(&receipt.witness_key);
    out.extend_from_slice(&receipt.signature);
    out
}

pub(crate) fn decode_wsfr_receipt982(
    bytes: &[u8],
    pinned_key: [u8; 32],
) -> Result<WsfrReceipt982, DurabilityError> {
    let mut c = Cursor982::new(bytes);
    if c.take::<4>()? != OP_MAGIC {
        return Err(invalid("WSFR response magic invalid"));
    }
    let receipt = WsfrReceipt982 {
        source: c.source()?,
        phase: WsfrPhase982::from_tag(c.take::<1>()?[0])?,
        total_intents: u32::from_le_bytes(c.take()?),
        live_intents: u32::from_le_bytes(c.take()?),
        state_digest: Sha256Digest(c.take()?),
        request_digest: Sha256Digest(c.take()?),
        witness_key: c.take()?,
        signature: c.take()?,
    };
    if c.remaining() != 0 {
        return Err(invalid("WSFR response trailing bytes"));
    }
    receipt.verify(pinned_key)?;
    Ok(receipt)
}

pub(crate) fn decode_wsfr_receipt_for_operation1013(
    bytes: &[u8],
    pinned_key: [u8; 32],
    op: &SignedWsfrTransition982,
) -> Result<WsfrReceipt982, DurabilityError> {
    let receipt = decode_wsfr_receipt982(bytes, pinned_key)?;
    receipt.require_request_binding1013(op)?;
    Ok(receipt)
}

use crate::{
    ReceiverWitnessEnrollment980, SourceWitnessIdentity980, TcpExternalFreshnessAuthority,
};
use kernel_auth::TrustRootSet;

/// Immutable original inputs for a one-generation membership cutover.
/// All root, issue and transition signatures are rechecked on recovery.
pub struct WsfrMembershipEvidence996<'a, 'w> {
    pub expected_epoch: u64,
    pub next_epoch: u64,
    pub proof: &'a WsfrAuthenticatedMembershipSuccessor988,
    pub retirement: &'a WsfrRetirementProof982,
    pub witnesses: &'a [WsfrWitness982<'w>],
    pub enrollment: &'a ReceiverWitnessEnrollment980,
    pub independently_anchored_roots: &'a kernel_auth::TrustRootSet,
    pub independently_anchored_policy: &'a crate::ReplicationPeerAuthPolicy,
    pub predecessor_transitions: &'a [crate::HistoricalTrustTransition860],
    pub successor_transitions: &'a [crate::HistoricalTrustTransition860],
    pub predecessor_issue: &'a crate::SignedReplicationPeerEvidence,
    pub successor_issue: &'a crate::SignedReplicationPeerEvidence,
    pub pinned_predecessor_head: Sha256Digest,
    pub pinned_successor_head: Sha256Digest,
    pub source_anchor: &'a crate::TcpWsfrSourceStateAnchorVerifier992,
}

pub struct WsfrWitness982<'a> {
    pub external: &'a TcpExternalFreshnessAuthority,
    pub trust: &'a TrustRootSet,
    pub pinned_signer: [u8; 32],
}

#[derive(Debug, PartialEq, Eq)]
pub struct WsfrReadPermit982 {
    source: WsfrSource982,
    reader: WsfrReader982,
    enrollment: Sha256Digest,
    reservation1008: Option<crate::WsfrGenerationReservation999>,
}

impl WsfrReadPermit982 {
    #[must_use]
    pub const fn source(&self) -> WsfrSource982 {
        self.source
    }
    #[must_use]
    pub const fn enrollment_commitment(&self) -> Sha256Digest {
        self.enrollment
    }
    pub fn validate_source(&self, source: WsfrSource982) -> Result<(), DurabilityError> {
        if self.source != source {
            return Err(invalid(
                "WSFR read permit is not bound to exact original source",
            ));
        }
        Ok(())
    }

    #[must_use]
    pub const fn permits_source_unlink(&self) -> bool {
        false
    }

    #[cfg(test)]
    pub fn release(
        self,
        witnesses: &[WsfrWitness982<'_>],
        enrollment: &ReceiverWitnessEnrollment980,
        reader_signing_key: &SigningKey,
    ) -> Result<(), DurabilityError> {
        validate_witness_set982(witnesses, enrollment)?;
        let release = SignedWsfrTransition982::sign_inner1008(
            self.source,
            WsfrTransitionKind982::Release(self.reader),
            reader_signing_key,
            self.reservation1008,
        )?;
        if enrollment.commitment() != self.enrollment {
            return Err(invalid(
                "WSFR read permit does not match enrolled witness set",
            ));
        }
        for witness in witnesses {
            let receipt = witness
                .external
                .wsfr982_transition(&release, witness.pinned_signer)?;
            if receipt.source != self.source || receipt.phase == WsfrPhase982::Retired {
                return Err(invalid("WSFR release observed invalid source or phase"));
            }
        }
        Ok(())
    }
}

pub(crate) fn validate_witness_set982(
    witnesses: &[WsfrWitness982<'_>],
    enrollment: &ReceiverWitnessEnrollment980,
) -> Result<(), DurabilityError> {
    if !(2..=32).contains(&witnesses.len()) {
        return Err(invalid("WSFR requires all 2..32 enrolled witnesses"));
    }
    let mut signers = BTreeSet::new();
    let mut identities = Vec::with_capacity(witnesses.len());
    for witness in witnesses {
        if !witness.trust.contains(key_id(&witness.pinned_signer))
            || !signers.insert(witness.pinned_signer)
        {
            return Err(invalid(
                "WSFR witness key is not pinned in its enrolled trust root",
            ));
        }
        identities.push(SourceWitnessIdentity980 {
            endpoint: witness.external.endpoint976(),
            epoch: witness.trust.epoch(),
            trust_root: witness.trust.identity_digest(),
        });
    }
    if !enrollment.matches_wsfr_identities982(identities) {
        return Err(invalid(
            "WSFR presented witness set differs from immutable enrollment",
        ));
    }
    Ok(())
}

#[cfg(test)]
pub fn register_witness_reader982(
    witnesses: &[WsfrWitness982<'_>],
    enrollment: &ReceiverWitnessEnrollment980,
    source: WsfrSource982,
    intent_id: [u8; 32],
    reader_key: &SigningKey,
) -> Result<WsfrReadPermit982, DurabilityError> {
    register_witness_reader_generation997(witnesses, enrollment, source, intent_id, 1, reader_key)
}

#[cfg(test)]
pub fn register_witness_reader_generation997(
    witnesses: &[WsfrWitness982<'_>],
    enrollment: &ReceiverWitnessEnrollment980,
    source: WsfrSource982,
    intent_id: [u8; 32],
    generation: u64,
    reader_key: &SigningKey,
) -> Result<WsfrReadPermit982, DurabilityError> {
    validate_witness_set982(witnesses, enrollment)?;
    let reader = WsfrReader982 {
        intent_id,
        reader_key: reader_key.verifying_key().to_bytes(),
        generation,
    };
    let register =
        SignedWsfrTransition982::sign(source, WsfrTransitionKind982::Register(reader), reader_key)?;
    for witness in witnesses {
        let receipt = witness
            .external
            .wsfr982_transition(&register, witness.pinned_signer)?;
        if receipt.source != source
            || receipt.phase != WsfrPhase982::Open
            || receipt.live_intents == 0
        {
            return Err(invalid(
                "WSFR reader intent was not confirmed open on every witness",
            ));
        }
    }
    Ok(WsfrReadPermit982 {
        source,
        reader,
        enrollment: enrollment.commitment(),
        reservation1008: None,
    })
}

/// A signed generation allocation is consumed by the *entire* pinned witness
/// cohort. A partial network result requires retrying this exact certificate,
/// not allocating a new generation and skipping the failed witness.
#[cfg(test)]
pub fn register_witness_reader_reserved999(
    witnesses: &[WsfrWitness982<'_>],
    enrollment: &ReceiverWitnessEnrollment980,
    source: WsfrSource982,
    intent_id: [u8; 32],
    reader_key: &SigningKey,
    reservation: &crate::WsfrGenerationReservation999,
    allocator: &crate::TcpWsfrGenerationAuthorityClient999,
) -> Result<WsfrReadPermit982, DurabilityError> {
    let generation = reservation.verify_for_grant999(
        source,
        enrollment.commitment(),
        reader_key.verifying_key().to_bytes(),
        intent_id,
        allocator.pinned_authority_key(),
    )?;
    register_witness_reader_generation997(
        witnesses, enrollment, source, intent_id, generation, reader_key,
    )
}

/// Provisioned generation allocation is not complete until the authority has
/// independently verified all enrolled witness-signed request-bound receipts.
/// A partial delivery remains Pending and blocks the next generation.
#[cfg(test)]
pub fn register_witness_reader_finalized1000(
    witnesses: &[WsfrWitness982<'_>],
    enrollment: &ReceiverWitnessEnrollment980,
    source: WsfrSource982,
    intent_id: [u8; 32],
    reader_key: &SigningKey,
    reservation: &crate::WsfrGenerationReservation999,
    authority: &crate::TcpWsfrGenerationAuthorityClient999,
) -> Result<(WsfrReadPermit982, crate::WsfrGenerationFinalization1000), DurabilityError> {
    let (permit, register, receipts) = register_witness_cohort1005(
        witnesses,
        enrollment,
        source,
        intent_id,
        reader_key,
        reservation,
        authority,
    )?;
    let finalization = authority.finalize_cohort1000(reservation, &register, &receipts)?;
    Ok((permit, finalization))
}

fn register_witness_cohort1005(
    witnesses: &[WsfrWitness982<'_>],
    enrollment: &ReceiverWitnessEnrollment980,
    source: WsfrSource982,
    intent_id: [u8; 32],
    reader_key: &SigningKey,
    reservation: &crate::WsfrGenerationReservation999,
    authority: &crate::TcpWsfrGenerationAuthorityClient999,
) -> Result<
    (
        WsfrReadPermit982,
        SignedWsfrTransition982,
        Vec<WsfrReceipt982>,
    ),
    DurabilityError,
> {
    validate_witness_set982(witnesses, enrollment)?;
    let generation = reservation.verify_for_grant999(
        source,
        enrollment.commitment(),
        reader_key.verifying_key().to_bytes(),
        intent_id,
        authority.pinned_authority_key(),
    )?;
    let reader = WsfrReader982 {
        intent_id,
        reader_key: reader_key.verifying_key().to_bytes(),
        generation,
    };
    let register = SignedWsfrTransition982::sign_with_reservation1008(
        source,
        WsfrTransitionKind982::Register(reader),
        reader_key,
        *reservation,
    )?;
    let mut receipts = Vec::with_capacity(witnesses.len());
    for witness in witnesses {
        let receipt = witness.external.wsfr982_transition_reserved1001(
            &register,
            reservation,
            authority.pinned_authority_key(),
            enrollment.commitment(),
            witness.pinned_signer,
        )?;
        if receipt.source != source
            || receipt.phase != WsfrPhase982::Open
            || receipt.live_intents == 0
        {
            return Err(invalid(
                "WSFR reservation has no complete live witness admission",
            ));
        }
        receipts.push(receipt);
    }
    Ok((
        WsfrReadPermit982 {
            source,
            reader,
            enrollment: enrollment.commitment(),
            reservation1008: Some(*reservation),
        },
        register,
        receipts,
    ))
}

/// Resume only the exact pending generation after lost WGA9 or WGC1 ACK.
/// Querying the independent signed head never allocates a new generation.
/// The original grant, nonce, generation and predecessor must match byte-for-byte.
#[cfg(test)]
pub fn resume_witness_reader_pending1004(
    witnesses: &[WsfrWitness982<'_>],
    enrollment: &ReceiverWitnessEnrollment980,
    source: WsfrSource982,
    intent_id: [u8; 32],
    reader_key: &SigningKey,
    issue_nonce: [u8; 32],
    generation: u64,
    predecessor_head: [u8; 32],
    authority: &crate::TcpWsfrGenerationAuthorityClient999,
) -> Result<(WsfrReadPermit982, crate::WsfrGenerationFinalization1000), DurabilityError> {
    let reservation = authority.recover_exact_reservation1004(
        source,
        enrollment.commitment(),
        intent_id,
        issue_nonce,
        generation,
        predecessor_head,
        reader_key,
    )?;
    register_witness_reader_finalized1000(
        witnesses,
        enrollment,
        source,
        intent_id,
        reader_key,
        &reservation,
        authority,
    )
}

/// A non-cloneable admitted read owner. It retains the full witness cohort and
/// the reader's signing identity until a verified target publication can release
/// the durable intents. Dropping it does not release anything.
pub struct WsfrReadSession983 {
    permit: Option<WsfrReadPermit982>,
    witnesses: Vec<(TcpExternalFreshnessAuthority, TrustRootSet, [u8; 32])>,
    enrollment: ReceiverWitnessEnrollment980,
    reader_signer: SigningKey,
    _admission_journal: Option<crate::WsfrAdmissionJournal1005>,
    execution_authority1011: Option<crate::TcpWsfrGenerationAuthorityClient999>,
}

impl WsfrReadSession983 {
    #[cfg(test)]
    pub fn register(
        witnesses: &[WsfrWitness982<'_>],
        enrollment: &ReceiverWitnessEnrollment980,
        source: WsfrSource982,
        intent_id: [u8; 32],
        reader_signer: SigningKey,
    ) -> Result<Self, DurabilityError> {
        Self::register_generation997(witnesses, enrollment, source, intent_id, 1, reader_signer)
    }

    #[cfg(test)]
    pub fn register_generation997(
        witnesses: &[WsfrWitness982<'_>],
        enrollment: &ReceiverWitnessEnrollment980,
        source: WsfrSource982,
        intent_id: [u8; 32],
        generation: u64,
        reader_signer: SigningKey,
    ) -> Result<Self, DurabilityError> {
        let permit = register_witness_reader_generation997(
            witnesses,
            enrollment,
            source,
            intent_id,
            generation,
            &reader_signer,
        )?;
        Ok(Self {
            permit: Some(permit),
            witnesses: witnesses
                .iter()
                .map(|w| (w.external.clone(), w.trust.clone(), w.pinned_signer))
                .collect(),
            enrollment: enrollment.clone(),
            reader_signer,
            _admission_journal: None,
            execution_authority1011: None,
        })
    }

    #[cfg(test)]
    pub fn register_finalized1001(
        witnesses: &[WsfrWitness982<'_>],
        enrollment: &ReceiverWitnessEnrollment980,
        source: WsfrSource982,
        intent_id: [u8; 32],
        reader_signer: SigningKey,
        reservation: &crate::WsfrGenerationReservation999,
        authority: &crate::TcpWsfrGenerationAuthorityClient999,
    ) -> Result<(Self, crate::WsfrGenerationFinalization1000), DurabilityError> {
        let (permit, finalization) = register_witness_reader_finalized1000(
            witnesses,
            enrollment,
            source,
            intent_id,
            &reader_signer,
            reservation,
            authority,
        )?;
        let session = Self {
            permit: Some(permit),
            witnesses: witnesses
                .iter()
                .map(|w| (w.external.clone(), w.trust.clone(), w.pinned_signer))
                .collect(),
            enrollment: enrollment.clone(),
            reader_signer,
            _admission_journal: None,
            execution_authority1011: None,
        };
        Ok((session, finalization))
    }

    /// Start or resume the same durable logical owner admission. No new CAS is
    /// constructed after a failed network request. Caller must retain the slot.
    pub fn register_journaled1005(
        witnesses: &[WsfrWitness982<'_>],
        enrollment: &ReceiverWitnessEnrollment980,
        source: WsfrSource982,
        intent_id: [u8; 32],
        reader_signer: SigningKey,
        journal_directory: &Path,
        authority: &crate::TcpWsfrGenerationAuthorityClient999,
    ) -> Result<(Self, crate::WsfrGenerationFinalization1000), DurabilityError> {
        validate_witness_set982(witnesses, enrollment)?;
        let journal = crate::WsfrAdmissionJournal1005::prepare_or_reopen(
            journal_directory,
            source,
            enrollment.commitment(),
            intent_id,
            &reader_signer,
            authority,
        )?;
        let (permit, finalization) =
            match journal.recover_retained1007(witnesses, &reader_signer, authority)? {
                Some((reservation, finalization)) => {
                    let reader = WsfrReader982 {
                        intent_id,
                        reader_key: reader_signer.verifying_key().to_bytes(),
                        generation: reservation.generation,
                    };
                    (
                        WsfrReadPermit982 {
                            source,
                            reader,
                            enrollment: enrollment.commitment(),
                            reservation1008: Some(reservation),
                        },
                        finalization,
                    )
                }
                None => {
                    let reservation = journal.reserve_exact1005(&reader_signer, authority)?;
                    let (permit, register, receipts) = register_witness_cohort1005(
                        witnesses,
                        enrollment,
                        source,
                        intent_id,
                        &reader_signer,
                        &reservation,
                        authority,
                    )?;
                    let finalization = journal.finalize_exact1005(
                        authority,
                        &reservation,
                        &register,
                        &receipts,
                    )?;
                    (permit, finalization)
                }
            };
        Ok((
            Self {
                permit: Some(permit),
                witnesses: witnesses
                    .iter()
                    .map(|w| (w.external.clone(), w.trust.clone(), w.pinned_signer))
                    .collect(),
                enrollment: enrollment.clone(),
                reader_signer,
                _admission_journal: Some(journal),
                execution_authority1011: Some(authority.clone()),
            },
            finalization,
        ))
    }

    #[cfg(test)]
    pub fn resume_pending1004(
        witnesses: &[WsfrWitness982<'_>],
        enrollment: &ReceiverWitnessEnrollment980,
        source: WsfrSource982,
        intent_id: [u8; 32],
        reader_signer: SigningKey,
        issue_nonce: [u8; 32],
        generation: u64,
        predecessor_head: [u8; 32],
        authority: &crate::TcpWsfrGenerationAuthorityClient999,
    ) -> Result<(Self, crate::WsfrGenerationFinalization1000), DurabilityError> {
        let (permit, finalization) = resume_witness_reader_pending1004(
            witnesses,
            enrollment,
            source,
            intent_id,
            &reader_signer,
            issue_nonce,
            generation,
            predecessor_head,
            authority,
        )?;
        Ok((
            Self {
                permit: Some(permit),
                witnesses: witnesses
                    .iter()
                    .map(|w| (w.external.clone(), w.trust.clone(), w.pinned_signer))
                    .collect(),
                enrollment: enrollment.clone(),
                reader_signer,
                _admission_journal: None,
                execution_authority1011: None,
            },
            finalization,
        ))
    }

    #[cfg(test)]
    pub fn register_reserved999(
        witnesses: &[WsfrWitness982<'_>],
        enrollment: &ReceiverWitnessEnrollment980,
        source: WsfrSource982,
        intent_id: [u8; 32],
        reader_signer: SigningKey,
        reservation: &crate::WsfrGenerationReservation999,
        allocator: &crate::TcpWsfrGenerationAuthorityClient999,
    ) -> Result<Self, DurabilityError> {
        let permit = register_witness_reader_reserved999(
            witnesses,
            enrollment,
            source,
            intent_id,
            &reader_signer,
            reservation,
            allocator,
        )?;
        Ok(Self {
            permit: Some(permit),
            witnesses: witnesses
                .iter()
                .map(|w| (w.external.clone(), w.trust.clone(), w.pinned_signer))
                .collect(),
            enrollment: enrollment.clone(),
            reader_signer,
            _admission_journal: None,
            execution_authority1011: None,
        })
    }

    #[must_use]
    pub fn source_issuer_key(&self) -> [u8; 32] {
        self.permit
            .as_ref()
            .expect("WSFR session must exist before source verification")
            .source
            .issuer_key
    }

    pub fn verify_exact_source(&self, source: WsfrSource982) -> Result<(), DurabilityError> {
        self.permit
            .as_ref()
            .ok_or_else(|| invalid("WSFR read session was already released"))?
            .validate_source(source)
    }

    #[cfg(test)]
    pub(crate) fn release_after_publication(self) -> Result<(), DurabilityError> {
        self.release()
    }

    pub(crate) fn bind_execution1011(
        &self,
        context: [u8; 32],
    ) -> Result<crate::wsfr_generation999::ExecutionBinding1011, DurabilityError> {
        self.bind_resource_execution1013(context, false)
    }

    pub(crate) fn bind_target_execution1013(
        &self,
        context: [u8; 32],
    ) -> Result<crate::wsfr_generation999::ExecutionBinding1011, DurabilityError> {
        self.bind_resource_execution1013(context, true)
    }

    fn bind_resource_execution1013(
        &self,
        context: [u8; 32],
        target: bool,
    ) -> Result<crate::wsfr_generation999::ExecutionBinding1011, DurabilityError> {
        let witnesses = self
            .witnesses
            .iter()
            .map(|(external, trust, pinned_signer)| WsfrWitness982 {
                external,
                trust,
                pinned_signer: *pinned_signer,
            })
            .collect::<Vec<_>>();
        validate_witness_set982(&witnesses, &self.enrollment)?;
        let permit = self
            .permit
            .as_ref()
            .ok_or_else(|| invalid("WSFR execution requires read permit"))?;
        if let (Some(journal), Some(authority), Some(cert)) = (
            &self._admission_journal,
            &self.execution_authority1011,
            &permit.reservation1008,
        ) {
            return journal.bind_execution1011(
                &witnesses,
                &self.reader_signer,
                authority,
                cert,
                context,
                target,
            );
        }
        #[cfg(test)]
        if self._admission_journal.is_none() {
            return Ok(if target {
                crate::wsfr_generation999::ExecutionBinding1011::target_fixture(context)
            } else {
                crate::wsfr_generation999::ExecutionBinding1011::fixture(context)
            });
        }
        Err(invalid(
            "WSFR resource execution lacks durable certified admission",
        ))
    }

    pub(crate) fn prepare_target_intent1013(
        &self,
        binding: &crate::wsfr_generation999::ExecutionBinding1011,
        intent: crate::wsfr_generation999::TargetIntent1013,
    ) -> Result<(), DurabilityError> {
        if let Some(journal) = &self._admission_journal {
            return journal.prepare_target_intent1013(&self.reader_signer, binding, intent);
        }
        #[cfg(test)]
        {
            let _ = (binding, intent);
            Ok(())
        }
        #[cfg(not(test))]
        Err(invalid("WSFR target intention requires journal"))
    }

    /// Extract the original target admission records from the locked owner, not
    /// from caller-chosen paths. The resulting evidence does not authorize rename.
    pub(crate) fn observe_target_live1020(
        &self,
        evidence: &crate::VerifiedWsfrTargetEvidence1014,
        material: &crate::WsfrTargetEvidenceBytes1014<'_>,
    ) -> Result<(), DurabilityError> {
        let permit = self
            .permit
            .as_ref()
            .ok_or_else(|| invalid("target custody requires live owner"))?;
        let authority = self
            .execution_authority1011
            .as_ref()
            .ok_or_else(|| invalid("target custody requires generation authority"))?;
        if permit.reservation1008.as_ref() != Some(evidence.reservation()) {
            return Err(invalid("target custody reservation differs from owner"));
        }
        let (current, done) =
            authority.active_evidence1008(evidence.reservation(), &self.reader_signer)?;
        if done
            .as_ref()
            .is_none_or(|v| v.encode() != material.finalized_ack)
        {
            return Err(invalid("target custody finalization changed"));
        }
        let witnesses = self
            .witnesses
            .iter()
            .map(|(external, trust, pinned_signer)| WsfrWitness982 {
                external,
                trust,
                pinned_signer: *pinned_signer,
            })
            .collect::<Vec<_>>();
        let challenge = crate::WsfrTargetLiveChallenge1014::new(
            evidence,
            &current,
            &self.enrollment,
            &witnesses,
        )?;
        let signature = self
            .reader_signer
            .sign(&challenge.signing_message())
            .to_bytes();
        challenge.observe(signature)
    }

    pub(crate) fn target_material1019(
        &self,
        binding: &crate::wsfr_generation999::ExecutionBinding1011,
    ) -> Result<crate::OwnedWsfrTargetEvidence1019, DurabilityError> {
        let permit = self
            .permit
            .as_ref()
            .ok_or_else(|| invalid("WSFR target material requires permit"))?;
        let authority = self
            .execution_authority1011
            .as_ref()
            .ok_or_else(|| invalid("WSFR target material requires generation authority"))?;
        let journal = self
            ._admission_journal
            .as_ref()
            .ok_or_else(|| invalid("WSFR target material requires durable journal"))?;
        let pins = crate::WsfrTargetEvidencePins1014 {
            source: permit.source,
            enrollment: self.enrollment.commitment(),
            principal: self.reader_signer.verifying_key().to_bytes(),
            generation_authority: authority.pinned_authority_key(),
            witness_keys: self.witnesses.iter().map(|(_, _, key)| *key).collect(),
        };
        journal.target_material1019(&pins, binding.digest1012())
    }

    pub(crate) fn finish_execution1011(
        self,
        binding: crate::wsfr_generation999::ExecutionBinding1011,
        result: [u8; 32],
    ) -> Result<(), DurabilityError> {
        self.finish_resource_execution1013(binding, result, None)
    }

    pub(crate) fn finish_target_execution1013(
        self,
        binding: crate::wsfr_generation999::ExecutionBinding1011,
        result: [u8; 32],
        intent: crate::wsfr_generation999::TargetIntent1013,
    ) -> Result<(), DurabilityError> {
        self.finish_resource_execution1013(binding, result, Some(intent))
    }

    fn finish_resource_execution1013(
        self,
        binding: crate::wsfr_generation999::ExecutionBinding1011,
        result: [u8; 32],
        intent: Option<crate::wsfr_generation999::TargetIntent1013>,
    ) -> Result<(), DurabilityError> {
        if let Some(journal) = &self._admission_journal {
            let witnesses = self
                .witnesses
                .iter()
                .map(|(external, trust, pinned_signer)| WsfrWitness982 {
                    external,
                    trust,
                    pinned_signer: *pinned_signer,
                })
                .collect::<Vec<_>>();
            journal.complete_execution1011(
                &witnesses,
                &self.reader_signer,
                binding,
                result,
                intent,
            )?;
        } else {
            #[cfg(not(test))]
            return Err(invalid("WSFR execution completion requires journal"));
            #[cfg(test)]
            let _ = (binding, result, intent);
        }
        self.release()
    }

    /// Resume a previously durable release intent without admitting a read
    /// owner or consulting the current generation head. Missing intent denies.
    pub fn resume_release1006(
        witnesses: &[WsfrWitness982<'_>],
        enrollment: &ReceiverWitnessEnrollment980,
        source: WsfrSource982,
        intent_id: [u8; 32],
        reader_signer: &SigningKey,
        journal_directory: &Path,
        authority: &crate::TcpWsfrGenerationAuthorityClient999,
    ) -> Result<(), DurabilityError> {
        validate_witness_set982(witnesses, enrollment)?;
        let journal = crate::WsfrAdmissionJournal1005::reopen_release1006(
            journal_directory,
            source,
            enrollment.commitment(),
            intent_id,
            reader_signer,
            authority,
        )?;
        Self::release_journal1006(&journal, witnesses, reader_signer, false)
    }

    /// Collect only historical authority evidence for a previously released owner.
    /// Does not issue Release, discard the journal, or admit a new owner.
    pub fn collect_released_evidence1009(
        witnesses: &[WsfrWitness982<'_>],
        enrollment: &ReceiverWitnessEnrollment980,
        source: WsfrSource982,
        intent_id: [u8; 32],
        reader_signer: &SigningKey,
        journal_directory: &Path,
        authority: &crate::TcpWsfrGenerationAuthorityClient999,
    ) -> Result<(), DurabilityError> {
        validate_witness_set982(witnesses, enrollment)?;
        let journal = crate::WsfrAdmissionJournal1005::reopen_release1006(
            journal_directory,
            source,
            enrollment.commitment(),
            intent_id,
            reader_signer,
            authority,
        )?;
        journal.collect_released_evidence1009(witnesses, reader_signer, authority)
    }

    pub(crate) fn release_journal1006(
        journal: &crate::WsfrAdmissionJournal1005,
        witnesses: &[WsfrWitness982<'_>],
        reader: &SigningKey,
        begin: bool,
    ) -> Result<(), DurabilityError> {
        let (operation, register, admissions) =
            journal.release_operation1006(reader, witnesses, begin)?;
        for witness in witnesses {
            let admission = admissions
                .iter()
                .find(|receipt| receipt.witness_key == witness.pinned_signer)
                .ok_or_else(|| invalid("WSFR Release missing exact witness admission receipt"))?;
            journal.release_receipt1006(&operation, &register, admission, witness)?;
        }
        Ok(())
    }

    fn release(mut self) -> Result<(), DurabilityError> {
        let witnesses = self
            .witnesses
            .iter()
            .map(|(external, trust, pinned_signer)| WsfrWitness982 {
                external,
                trust,
                pinned_signer: *pinned_signer,
            })
            .collect::<Vec<_>>();
        let permit = self
            .permit
            .take()
            .ok_or_else(|| invalid("WSFR read session was already released"))?;
        validate_witness_set982(&witnesses, &self.enrollment)?;
        if let Some(journal) = self._admission_journal.as_ref() {
            return Self::release_journal1006(journal, &witnesses, &self.reader_signer, true);
        }
        #[cfg(test)]
        return permit.release(&witnesses, &self.enrollment, &self.reader_signer);
        #[cfg(not(test))]
        {
            let _ = permit;
            Err(invalid(
                "WSFR production owner lacks durable Release journal",
            ))
        }
    }

    #[must_use]
    pub fn enrollment_commitment(&self) -> Sha256Digest {
        self.enrollment.commitment()
    }
}

/// Source-owned wire export authority. It is independently registered at all
/// immutable witnesses and holds its exact signed original-source identity until
/// the original generation is fully transmitted and verified. Drop never releases.
pub struct WsfrSourceExportSession985 {
    session: WsfrReadSession983,
    original: crate::ReplicationSourceIssue834,
}

impl WsfrSourceExportSession985 {
    #[cfg(test)]
    pub fn register(
        witnesses: &[WsfrWitness982<'_>],
        enrollment: &ReceiverWitnessEnrollment980,
        source_trust: &kernel_auth::TrustRootSet,
        policy: &crate::ReplicationPeerAuthPolicy,
        signed_original: &crate::SignedReplicationPeerEvidence,
        issuer_signer: SigningKey,
        intent_id: [u8; 32],
    ) -> Result<Self, DurabilityError> {
        Self::register_generation997(
            witnesses,
            enrollment,
            source_trust,
            policy,
            signed_original,
            issuer_signer,
            intent_id,
            1,
        )
    }

    #[cfg(test)]
    pub fn register_generation997(
        witnesses: &[WsfrWitness982<'_>],
        enrollment: &ReceiverWitnessEnrollment980,
        source_trust: &kernel_auth::TrustRootSet,
        policy: &crate::ReplicationPeerAuthPolicy,
        signed_original: &crate::SignedReplicationPeerEvidence,
        issuer_signer: SigningKey,
        intent_id: [u8; 32],
        generation: u64,
    ) -> Result<Self, DurabilityError> {
        let issuer_key = issuer_signer.verifying_key().to_bytes();
        let original = *crate::DurableRevisionStore::verify_foreign_signed_source_issue910(
            source_trust,
            policy,
            signed_original,
        )?;
        let source = WsfrSource982::from_verified_original(
            source_trust,
            policy,
            signed_original,
            issuer_key,
        )?;
        let session = WsfrReadSession983::register_generation997(
            witnesses,
            enrollment,
            source,
            intent_id,
            generation,
            issuer_signer,
        )?;
        session.verify_exact_source(source)?;
        Ok(Self { session, original })
    }

    #[cfg(test)]
    pub fn register_finalized1001(
        witnesses: &[WsfrWitness982<'_>],
        enrollment: &ReceiverWitnessEnrollment980,
        source_trust: &kernel_auth::TrustRootSet,
        policy: &crate::ReplicationPeerAuthPolicy,
        signed_original: &crate::SignedReplicationPeerEvidence,
        issuer_signer: SigningKey,
        intent_id: [u8; 32],
        reservation: &crate::WsfrGenerationReservation999,
        authority: &crate::TcpWsfrGenerationAuthorityClient999,
    ) -> Result<(Self, crate::WsfrGenerationFinalization1000), DurabilityError> {
        let issuer_key = issuer_signer.verifying_key().to_bytes();
        let original = *crate::DurableRevisionStore::verify_foreign_signed_source_issue910(
            source_trust,
            policy,
            signed_original,
        )?;
        let source = WsfrSource982::from_verified_original(
            source_trust,
            policy,
            signed_original,
            issuer_key,
        )?;
        let (session, finalization) = WsfrReadSession983::register_finalized1001(
            witnesses,
            enrollment,
            source,
            intent_id,
            issuer_signer,
            reservation,
            authority,
        )?;
        session.verify_exact_source(source)?;
        Ok((Self { session, original }, finalization))
    }

    pub fn register_journaled1005(
        witnesses: &[WsfrWitness982<'_>],
        enrollment: &ReceiverWitnessEnrollment980,
        source_trust: &kernel_auth::TrustRootSet,
        policy: &crate::ReplicationPeerAuthPolicy,
        signed_original: &crate::SignedReplicationPeerEvidence,
        issuer_signer: SigningKey,
        intent_id: [u8; 32],
        journal_directory: &Path,
        authority: &crate::TcpWsfrGenerationAuthorityClient999,
    ) -> Result<(Self, crate::WsfrGenerationFinalization1000), DurabilityError> {
        let original = *crate::DurableRevisionStore::verify_foreign_signed_source_issue910(
            source_trust,
            policy,
            signed_original,
        )?;
        let source = WsfrSource982::from_verified_original(
            source_trust,
            policy,
            signed_original,
            issuer_signer.verifying_key().to_bytes(),
        )?;
        let (session, finalization) = WsfrReadSession983::register_journaled1005(
            witnesses,
            enrollment,
            source,
            intent_id,
            issuer_signer,
            journal_directory,
            authority,
        )?;
        session.verify_exact_source(source)?;
        Ok((Self { session, original }, finalization))
    }

    /// Resume a durable export Release without reopening the export owner.
    pub fn resume_release1006(
        witnesses: &[WsfrWitness982<'_>],
        enrollment: &ReceiverWitnessEnrollment980,
        source_trust: &kernel_auth::TrustRootSet,
        policy: &crate::ReplicationPeerAuthPolicy,
        signed_original: &crate::SignedReplicationPeerEvidence,
        issuer_signer: &SigningKey,
        intent_id: [u8; 32],
        journal_directory: &Path,
        authority: &crate::TcpWsfrGenerationAuthorityClient999,
    ) -> Result<(), DurabilityError> {
        let source = WsfrSource982::from_verified_original(
            source_trust,
            policy,
            signed_original,
            issuer_signer.verifying_key().to_bytes(),
        )?;
        WsfrReadSession983::resume_release1006(
            witnesses,
            enrollment,
            source,
            intent_id,
            issuer_signer,
            journal_directory,
            authority,
        )
    }

    pub fn verify_original_issue(
        &self,
        original: &crate::ReplicationSourceIssue834,
    ) -> Result<(), DurabilityError> {
        if &self.original != original {
            return Err(invalid(
                "WSFR source exporter must use its exact signed original issue",
            ));
        }
        Ok(())
    }

    /// May be called only after all source descriptors have been read,
    /// verified against the source root and the transport writer flushed.
    /// A failed transmission never invokes this operation.
    pub(crate) fn bind_execution1011(
        &self,
        context: [u8; 32],
    ) -> Result<crate::wsfr_generation999::ExecutionBinding1011, DurabilityError> {
        self.session.bind_execution1011(context)
    }

    pub(crate) fn release_after_transmission(
        self,
        binding: crate::wsfr_generation999::ExecutionBinding1011,
        result: [u8; 32],
    ) -> Result<(), DurabilityError> {
        self.session.finish_execution1011(binding, result)
    }
}

pub fn open_witness_source982(
    witnesses: &[WsfrWitness982<'_>],
    enrollment: &ReceiverWitnessEnrollment980,
    source: WsfrSource982,
    issuer: &SigningKey,
) -> Result<(), DurabilityError> {
    validate_witness_set982(witnesses, enrollment)?;
    let open = SignedWsfrTransition982::sign(source, WsfrTransitionKind982::Open, issuer)?;
    for witness in witnesses {
        let receipt = witness
            .external
            .wsfr982_transition(&open, witness.pinned_signer)?;
        if receipt.source != source || receipt.phase != WsfrPhase982::Open {
            return Err(invalid("WSFR issuer open not confirmed by all witnesses"));
        }
    }
    Ok(())
}

/// Fresh cohort observation, with no Open/Register or other transition.
pub fn observe_witness_source1026(
    witnesses: &[WsfrWitness982<'_>],
    enrollment: &ReceiverWitnessEnrollment980,
    source: WsfrSource982,
    issuer: &SigningKey,
    generation_authority: [u8; 32],
) -> Result<Vec<WsfrReceipt982>, DurabilityError> {
    validate_witness_set982(witnesses, enrollment)?;
    witnesses
        .iter()
        .map(|witness| {
            witness.external.wsfr_source_status1026(
                source,
                enrollment.commitment(),
                issuer,
                generation_authority,
                witness.pinned_signer,
            )
        })
        .collect()
}

pub fn freeze_witness_source982(
    witnesses: &[WsfrWitness982<'_>],
    enrollment: &ReceiverWitnessEnrollment980,
    source: WsfrSource982,
    issuer: &SigningKey,
) -> Result<(), DurabilityError> {
    validate_witness_set982(witnesses, enrollment)?;
    let freeze = SignedWsfrTransition982::sign(source, WsfrTransitionKind982::Freeze, issuer)?;
    for (_index, witness) in witnesses.iter().enumerate() {
        let receipt = witness
            .external
            .wsfr982_transition(&freeze, witness.pinned_signer)?;
        if receipt.source != source || receipt.phase != WsfrPhase982::Frozen {
            return Err(invalid("WSFR source freeze did not reach all witnesses"));
        }
        #[cfg(all(feature = "test-crash697", target_os = "linux"))]
        if _index == 0 && std::env::var_os("CFMD_CONT1026_KILL_AFTER_FIRST_FREEZE").is_some() {
            let _ = std::process::Command::new("/bin/kill")
                .arg("-9")
                .arg(std::process::id().to_string())
                .status();
            std::process::abort();
        }
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WsfrRetirementProof982 {
    source: WsfrSource982,
    witness_set: Sha256Digest,
    signed_retire: SignedWsfrTransition982,
    receipts: Vec<WsfrReceipt982>,
}

impl WsfrRetirementProof982 {
    #[must_use]
    pub const fn permits_source_unlink(&self) -> bool {
        false
    }
    #[must_use]
    pub const fn source(&self) -> WsfrSource982 {
        self.source
    }
    #[must_use]
    pub const fn witness_set(&self) -> Sha256Digest {
        self.witness_set
    }
    #[must_use]
    pub fn signed_receipts(&self) -> &[WsfrReceipt982] {
        &self.receipts
    }

    /// Canonical portable WR88 encoding of an exact signed Retire request and
    /// each witness-signed reply, in immutable enrollment order.
    #[must_use]
    pub fn encode988(&self) -> Vec<u8> {
        let mut bytes = b"WR88".to_vec();
        bytes.extend_from_slice(&self.witness_set.0);
        bytes.push(self.receipts.len() as u8);
        bytes.extend_from_slice(&encode_wsfr_operation982(&self.signed_retire));
        for receipt in &self.receipts {
            bytes.extend_from_slice(&encode_wsfr_receipt982(receipt));
        }
        bytes
    }

    /// No network call or unsigned witness fallback is permitted on replay.
    pub fn decode988(
        bytes: &[u8],
        witnesses: &[WsfrWitness982<'_>],
        enrollment: &ReceiverWitnessEnrollment980,
    ) -> Result<Self, DurabilityError> {
        validate_witness_set982(witnesses, enrollment)?;
        let mut cursor = Cursor982::new(bytes);
        if cursor.take::<4>()? != *b"WR88" {
            return Err(invalid("WSFR retirement certificate version invalid"));
        }
        let witness_set = Sha256Digest(cursor.take::<32>()?);
        let count = cursor.take::<1>()?[0] as usize;
        if count != witnesses.len() || count > 32 || cursor.remaining() != 141 + count * 245 {
            return Err(invalid(
                "WSFR retirement certificate length or witness count invalid",
            ));
        }
        let signed_retire = decode_wsfr_operation982(&cursor.take::<141>()?)?;
        if signed_retire.kind != WsfrTransitionKind982::Retire {
            return Err(invalid(
                "WSFR retirement certificate operation is not Retire",
            ));
        }
        let mut receipts = Vec::with_capacity(count);
        for witness in witnesses {
            receipts.push(decode_wsfr_receipt982(
                &cursor.take::<245>()?,
                witness.pinned_signer,
            )?);
        }
        if cursor.remaining() != 0 {
            return Err(invalid("WSFR retirement certificate trailing bytes"));
        }
        let proof = Self {
            source: signed_retire.source,
            witness_set,
            signed_retire,
            receipts,
        };
        proof.verify_against_cohort988(witnesses, enrollment)?;
        Ok(proof)
    }

    /// Verifies every durable Retire acknowledgement offline against the
    /// immutable independently pinned receiver cohort, without contacting
    /// witness servers or trusting the original retirement caller.
    pub fn verify_against_cohort988(
        &self,
        witnesses: &[WsfrWitness982<'_>],
        enrollment: &ReceiverWitnessEnrollment980,
    ) -> Result<(), DurabilityError> {
        validate_witness_set982(witnesses, enrollment)?;
        if self.witness_set != enrollment.commitment()
            || self.signed_retire.source != self.source
            || self.signed_retire.kind != WsfrTransitionKind982::Retire
            || self.receipts.len() != witnesses.len()
        {
            return Err(invalid(
                "WSFR retirement certificate cohort or source differs",
            ));
        }
        self.signed_retire.verify()?;
        for (receipt, witness) in self.receipts.iter().zip(witnesses) {
            receipt.verify_for_operation(witness.pinned_signer, &self.signed_retire)?;
            if receipt.source != self.source
                || receipt.phase != WsfrPhase982::Retired
                || receipt.live_intents != 0
            {
                return Err(invalid(
                    "WSFR retirement certificate lacks an exact zero-reader witness",
                ));
            }
        }
        Ok(())
    }
}

pub fn retire_witness_source982(
    witnesses: &[WsfrWitness982<'_>],
    enrollment: &ReceiverWitnessEnrollment980,
    source: WsfrSource982,
    issuer: &SigningKey,
) -> Result<WsfrRetirementProof982, DurabilityError> {
    validate_witness_set982(witnesses, enrollment)?;
    let retire = SignedWsfrTransition982::sign(source, WsfrTransitionKind982::Retire, issuer)?;
    let mut receipts = Vec::with_capacity(witnesses.len());
    for witness in witnesses {
        let receipt = witness
            .external
            .wsfr982_transition(&retire, witness.pinned_signer)?;
        if receipt.source != source
            || receipt.phase != WsfrPhase982::Retired
            || receipt.live_intents != 0
        {
            return Err(invalid(
                "WSFR retirement lacks signed zero-intent proof from every witness",
            ));
        }
        receipts.push(receipt);
    }
    let proof = WsfrRetirementProof982 {
        source,
        witness_set: enrollment.commitment(),
        signed_retire: retire,
        receipts,
    };
    proof.verify_against_cohort988(witnesses, enrollment)?;
    Ok(proof)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    static SEQ: AtomicU64 = AtomicU64::new(1);
    fn temp(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "cfmd-wsfr982-{name}-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).unwrap();
        path
    }
    fn key(n: u8) -> SigningKey {
        SigningKey::from_bytes(&[n; 32])
    }
    fn source(issuer: &SigningKey) -> WsfrSource982 {
        WsfrSource982 {
            lineage: [17; 32],
            epoch: 5,
            issuer_key: issuer.verifying_key().to_bytes(),
        }
    }
    fn signed(
        source: WsfrSource982,
        kind: WsfrTransitionKind982,
        key: &SigningKey,
    ) -> SignedWsfrTransition982 {
        SignedWsfrTransition982::sign(source, kind, key).unwrap()
    }

    fn verified_branch_issue987(
        issuer: &SigningKey,
        branch: u64,
        generation: u64,
        membership: u64,
    ) -> WsfrTrustedIssuer983 {
        use crate::{
            ReplicaId, ReplicationBranchId, ReplicationClusterId, ReplicationPeerAuthPolicy,
            ReplicationPeerEvidence, ReplicationSourceIssue834, SignedReplicationPeerEvidence,
            replication_peer_evidence_signing_message,
        };
        use kernel_types::RevisionId;
        let public = issuer.verifying_key().to_bytes();
        let trust = kernel_auth::TrustRootSet::bootstrap(1, &[public]).unwrap();
        let cluster = ReplicationClusterId([187; 32]);
        let policy = ReplicationPeerAuthPolicy {
            cluster,
            trust_epoch: 1,
            peer_keys: [(ReplicaId::new(4), key_id(&public))].into(),
        };
        let issue = ReplicationSourceIssue834 {
            origin: ReplicaId::new(4),
            branch: ReplicationBranchId::new(branch as u128),
            membership_epoch: membership,
            source_generation: generation,
            checkpoint_revision: RevisionId::new(987_000 + generation),
            manifest_root: Sha256Digest([190; 32]),
            semantic_digest: Sha256Digest([191; 32]),
            physical_digest: Sha256Digest([192; 32]),
            retained_suffix_digest: Sha256Digest([193; 32]),
        };
        let evidence = ReplicationPeerEvidence::SourceIssue(issue);
        let signed = SignedReplicationPeerEvidence {
            trust_epoch: 1,
            signer: key_id(&public),
            evidence: evidence.clone(),
            signature: issuer
                .sign(
                    &replication_peer_evidence_signing_message(
                        cluster,
                        1,
                        key_id(&public),
                        &evidence,
                    )
                    .unwrap(),
                )
                .to_bytes(),
        };
        WsfrTrustedIssuer983::from_verified_original(&trust, &policy, &signed, public).unwrap()
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn cont1006_process_child() {
        use std::net::TcpListener;
        use std::time::Duration;
        let Ok(role) = std::env::var("CFMD_CONT1006_ROLE") else {
            return;
        };
        let root = PathBuf::from(std::env::var_os("CFMD_CONT1006_ROOT").unwrap());
        let ready = PathBuf::from(std::env::var_os("CFMD_CONT1006_READY").unwrap());
        let endpoint = |name: &str| {
            std::env::var(name)
                .unwrap()
                .parse::<std::net::SocketAddr>()
                .unwrap()
        };
        let listener = TcpListener::bind(endpoint("CFMD_CONT1006_ADDR")).unwrap();
        let enrollment_hex = std::env::var("CFMD_CONT1006_ENROLLMENT").unwrap();
        let mut enrollment = [0_u8; 32];
        for (i, b) in enrollment.iter_mut().enumerate() {
            *b = u8::from_str_radix(&enrollment_hex[2 * i..2 * i + 2], 16).unwrap();
        }
        let enrollment = Sha256Digest(enrollment);
        let generation_key = key(210);
        if role == "generation" || role == "generation-gc" {
            let server = crate::TcpWsfrGenerationAuthority999::from_listener_provisioned1000(
                listener,
                root.join("generation"),
                generation_key,
                vec![(
                    enrollment,
                    vec![
                        key(211).verifying_key().to_bytes(),
                        key(212).verifying_key().to_bytes(),
                    ],
                )],
            )
            .unwrap();
            let server = if role == "generation-gc" {
                let pin = verified_branch_issue987(&key(213), 1006, 1, 1);
                let anchors = (0..2_u8)
                    .map(|i| {
                        crate::TcpWsfrSourceStateAnchorVerifier992::new(
                            endpoint(if i == 0 {
                                "CFMD_CONT1009_WS0"
                            } else {
                                "CFMD_CONT1009_WS1"
                            }),
                            Duration::from_secs(3),
                            key(211 + i).verifying_key().to_bytes(),
                            key(219 + i).verifying_key().to_bytes(),
                        )
                        .unwrap()
                    })
                    .collect();
                server
                    .with_gc_anchors1009(vec![(pin.source(), enrollment, anchors)])
                    .unwrap()
            } else {
                server
            };
            fs::write(&ready, b"ready").unwrap();
            loop {
                let _ = server.serve_one();
            }
        }
        let i = role.parse::<u8>().unwrap();
        assert!(i < 2);
        let witness = key(211 + i);
        let witness_key = witness.verifying_key().to_bytes();
        let pin = if root.join("actual-frame.cfs7").exists() {
            cont1020_fixture_pin(&root)
        } else {
            verified_branch_issue987(&key(213), 1006, 1, 1)
        };
        let wa = crate::TcpWsfrAnchorReadVerifier990::new(
            endpoint("CFMD_CONT1006_WA"),
            Duration::from_secs(3),
            key(215 + i).verifying_key().to_bytes(),
            witness_key,
            key(217 + i).verifying_key().to_bytes(),
        )
        .unwrap();
        let ws = crate::TcpWsfrSourceStateAnchorVerifier992::new(
            endpoint("CFMD_CONT1006_WS"),
            Duration::from_secs(3),
            witness_key,
            key(219 + i).verifying_key().to_bytes(),
        )
        .unwrap();
        let server = crate::TcpExternalFreshnessAuthorityServer::from_listener(
            listener,
            root.join(format!("witness-{i}")),
            witness,
        )
        .unwrap()
        .with_wsfr_remote_anchor990(wa)
        .unwrap()
        .with_wsfr_source_anchor992(ws)
        .unwrap()
        .with_wsfr_generation_authority1001(
            generation_key.verifying_key().to_bytes(),
            vec![(pin.source(), enrollment)],
        )
        .unwrap();
        fs::write(&ready, b"ready").unwrap();
        loop {
            let _ = server.serve_one();
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn cont1007_owner_process_child() {
        let Some(slot) = std::env::var_os("CFMD_CONT1007_OWNER_SLOT") else {
            return;
        };
        let addrs: Vec<std::net::SocketAddr> = std::env::var("CFMD_CONT1007_OWNER_ADDRS")
            .unwrap()
            .split(',')
            .map(|addr| addr.parse().unwrap())
            .collect();
        let grant: u8 = std::env::var("CFMD_CONT1007_OWNER_GRANT")
            .unwrap()
            .parse()
            .unwrap();
        let source = verified_branch_issue987(&key(213), 1006, 1, 1).source();
        let timeout = std::time::Duration::from_secs(3);
        let keys = [key(211), key(212)];
        let trust = keys
            .each_ref()
            .map(|k| TrustRootSet::bootstrap(1, &[k.verifying_key().to_bytes()]).unwrap());
        let clients = [
            crate::TcpExternalFreshnessAuthority::new(addrs[0], timeout, timeout),
            crate::TcpExternalFreshnessAuthority::new(addrs[1], timeout, timeout),
        ];
        let mut ca = clients[0].clone();
        let mut cb = clients[1].clone();
        let enrollment = ReceiverWitnessEnrollment980::new(
            crate::ReplicationClusterId([187; 32]),
            &[
                crate::IndependentSourceWitness979 {
                    external: &mut ca,
                    trust: &trust[0],
                },
                crate::IndependentSourceWitness979 {
                    external: &mut cb,
                    trust: &trust[1],
                },
            ],
        )
        .unwrap();
        let witnesses = [
            WsfrWitness982 {
                external: &clients[0],
                trust: &trust[0],
                pinned_signer: keys[0].verifying_key().to_bytes(),
            },
            WsfrWitness982 {
                external: &clients[1],
                trust: &trust[1],
                pinned_signer: keys[1].verifying_key().to_bytes(),
            },
        ];
        let authority = crate::TcpWsfrGenerationAuthorityClient999::new(
            addrs[2],
            timeout,
            key(210).verifying_key().to_bytes(),
        )
        .unwrap();
        let (owner, _) = WsfrReadSession983::register_journaled1005(
            &witnesses,
            &enrollment,
            source,
            [grant; 32],
            key(214),
            &PathBuf::from(slot),
            &authority,
        )
        .unwrap();
        if std::env::var("CFMD_CONT1013_TARGET").as_deref() == Ok("yes") {
            let binding = owner.bind_target_execution1013([0x51; 32]).unwrap();
            let intent = crate::wsfr_generation999::TargetIntent1013 {
                destination: [0x61; 32],
                staging: [0x62; 32],
                source: [0x63; 32],
            };
            owner.prepare_target_intent1013(&binding, intent).unwrap();
            panic!("CONT1013 expected target intent SIGKILL boundary not reached");
        }
        if std::env::var("CFMD_CONT1011_EXECUTION").as_deref() == Ok("yes") {
            let binding = owner.bind_execution1011([0x51; 32]).unwrap();
            owner.finish_execution1011(binding, [0x52; 32]).unwrap();
            panic!("CONT1011 expected execution SIGKILL boundary not reached");
        }
        if std::env::var("CFMD_CONT1007_OWNER_RELEASE").as_deref() == Ok("yes") {
            owner.release_after_publication().unwrap();
        }
        panic!("CONT1007 expected owner SIGKILL boundary not reached");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn cont1006_combined_process_sigkill_and_durable_release() {
        cont1007_strict_process_harness(false, false, false, false, false, false, false, None);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn cont1007_client_finalization_release_receipt_sigkill_matrix() {
        cont1007_strict_process_harness(true, false, false, false, false, false, false, None);
    }

    #[cfg(target_os = "linux")]
    #[cfg(target_os = "linux")]
    #[test]
    fn cont1008_active_reopen_across_65_generations() {
        cont1007_strict_process_harness(false, true, false, false, false, false, false, None);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn cont1009_historical_proof_gc_eight_sigkill_boundaries() {
        cont1007_strict_process_harness(false, false, true, false, false, false, false, None);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn cont1010_gc_active_reopen_and_multihop_across_65_generations() {
        cont1007_strict_process_harness(false, true, true, false, false, false, false, None);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn cont1011_execution_completion_eight_sigkill_boundaries() {
        cont1007_strict_process_harness(false, false, false, true, false, false, false, None);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn cont1013_target_intent_four_sigkill_boundaries() {
        cont1007_strict_process_harness(false, false, false, false, true, false, false, None);
    }

    #[cfg(target_os = "linux")]
    fn cont1020_fixture_pin(root: &Path) -> WsfrTrustedIssuer983 {
        let frame = crate::replication_transport::decode_retained_transport1017(
            &fs::read(root.join("actual-frame.cfs7")).unwrap(),
        )
        .unwrap();
        let crate::ReplicationTransportPayload::PeerEvidence(peer) = frame.frame.payload else {
            unreachable!()
        };
        let (trust, policy) = crate::store::tests::cont1020_policy(&key(213));
        WsfrTrustedIssuer983::from_verified_original(
            &trust,
            &policy,
            &peer,
            key(213).verifying_key().to_bytes(),
        )
        .unwrap()
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn cont1020_real_strict_native_wire() {
        cont1007_strict_process_harness(false, false, false, false, false, false, true, None);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn cont1021_recover_after_intent() {
        cont1007_strict_process_harness(
            false,
            false,
            false,
            false,
            false,
            false,
            true,
            Some("intent"),
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn cont1021_recover_after_prepare_response() {
        cont1007_strict_process_harness(
            false,
            false,
            false,
            false,
            false,
            false,
            true,
            Some("prepare-response"),
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn cont1021_recover_after_lost_prepare_reply() {
        cont1007_strict_process_harness(
            false,
            false,
            false,
            false,
            false,
            false,
            true,
            Some("lost-reply"),
        );
    }

    #[cfg(all(target_os = "linux", feature = "crash-injection-test"))]
    #[test]
    fn cont1021_recover_after_claim() {
        cont1007_strict_process_harness(
            false,
            false,
            false,
            false,
            false,
            false,
            true,
            Some("claim"),
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn cont1021_recover_after_local_before() {
        cont1007_strict_process_harness(
            false,
            false,
            false,
            false,
            false,
            false,
            true,
            Some("directory-before"),
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn cont1021_recover_after_local_write() {
        cont1007_strict_process_harness(
            false,
            false,
            false,
            false,
            false,
            false,
            true,
            Some("directory-write"),
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn cont1021_recover_after_local_sync() {
        cont1007_strict_process_harness(
            false,
            false,
            false,
            false,
            false,
            false,
            true,
            Some("directory-sync"),
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn cont1020_recover_after_prepared() {
        cont1007_strict_process_harness(
            false,
            false,
            false,
            false,
            false,
            false,
            true,
            Some("prepared"),
        );
    }
    #[cfg(target_os = "linux")]
    #[test]
    fn cont1020_recover_after_publication() {
        cont1007_strict_process_harness(
            false,
            false,
            false,
            false,
            false,
            false,
            true,
            Some("published"),
        );
    }
    #[cfg(target_os = "linux")]
    #[test]
    fn cont1020_recover_after_remote() {
        cont1007_strict_process_harness(
            false,
            false,
            false,
            false,
            false,
            false,
            true,
            Some("remote"),
        );
    }
    #[cfg(target_os = "linux")]
    #[test]
    fn cont1020_recover_after_local() {
        cont1007_strict_process_harness(
            false,
            false,
            false,
            false,
            false,
            false,
            true,
            Some("local"),
        );
    }
    #[cfg(target_os = "linux")]
    #[test]
    fn cont1020_recover_after_completion() {
        cont1007_strict_process_harness(
            false,
            false,
            false,
            false,
            false,
            false,
            true,
            Some("completion"),
        );
    }
    #[cfg(target_os = "linux")]
    #[test]
    fn cont1020_recover_after_release() {
        cont1007_strict_process_harness(
            false,
            false,
            false,
            false,
            false,
            false,
            true,
            Some("release"),
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn cont1020_serializer_child() {
        let Some(root) = std::env::var_os("CFMD_CONT1020_SERIALIZER") else {
            return;
        };
        let root = PathBuf::from(root);
        let (pins, admin) = crate::transport_sequence1014::tests::real_target_admin1019(&root);
        let ledger = crate::TransportSequenceLedger1014::open_with_targets1019(
            &root.join("ledger"),
            pins,
            key(204),
            vec![admin],
        )
        .unwrap();
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        fs::write(
            root.join("transport-ready"),
            listener.local_addr().unwrap().to_string(),
        )
        .unwrap();
        let mut server = crate::TcpTransportSequenceServer1014::new(listener, ledger);
        loop {
            let _ = server.serve_one();
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn cont1020_custodian_child() {
        use std::time::Duration;
        let Some(root) = std::env::var_os("CFMD_CONT1020_CUSTODIAN") else {
            return;
        };
        let root = PathBuf::from(root);
        let (pins, admin) = crate::transport_sequence1014::tests::real_target_admin1019(&root);
        let address = fs::read_to_string(root.join("transport-ready"))
            .unwrap()
            .parse()
            .unwrap();
        let addrs: Vec<std::net::SocketAddr> = std::env::var("CFMD_CONT1020_ADDRS")
            .unwrap()
            .split(',')
            .map(|a| a.parse().unwrap())
            .collect();
        let clients = [
            crate::TcpExternalFreshnessAuthority::new(
                addrs[0],
                Duration::from_secs(3),
                Duration::from_secs(3),
            ),
            crate::TcpExternalFreshnessAuthority::new(
                addrs[1],
                Duration::from_secs(3),
                Duration::from_secs(3),
            ),
        ];
        let keys = [key(211), key(212)];
        let trusts = keys
            .each_ref()
            .map(|k| TrustRootSet::bootstrap(1, &[k.verifying_key().to_bytes()]).unwrap());
        let mut ca = clients[0].clone();
        let mut cb = clients[1].clone();
        let mut pair = [
            crate::IndependentSourceWitness979 {
                external: &mut ca,
                trust: &trusts[0],
            },
            crate::IndependentSourceWitness979 {
                external: &mut cb,
                trust: &trusts[1],
            },
        ];
        let (source_trust, policy) = crate::store::tests::cont1020_policy(&key(213));
        let enrollment = ReceiverWitnessEnrollment980::new(policy.cluster, &pair).unwrap();
        let witnesses = [
            WsfrWitness982 {
                external: &clients[0],
                trust: &trusts[0],
                pinned_signer: keys[0].verifying_key().to_bytes(),
            },
            WsfrWitness982 {
                external: &clients[1],
                trust: &trusts[1],
                pinned_signer: keys[1].verifying_key().to_bytes(),
            },
        ];
        let generation = crate::TcpWsfrGenerationAuthorityClient999::new(
            addrs[2],
            Duration::from_secs(3),
            key(210).verifying_key().to_bytes(),
        )
        .unwrap();
        let frame = crate::replication_transport::decode_retained_transport1017(
            &fs::read(root.join("actual-frame.cfs7")).unwrap(),
        )
        .unwrap();
        let custodian = crate::StrictTargetCustodian1020::new(
            crate::TcpTransportSequenceClient1014 { pins, address },
            vec![admin.clone()],
            key(206),
            key(205),
            vec![key(214)],
        )
        .unwrap();
        let (mut authority, _) =
            crate::DurableRevisionStore::open(&root.join("actual-receiver-authority")).unwrap();
        if let Ok(mode) = std::env::var("CFMD_CONT1020_RECOVER") {
            let candidate = std::env::var_os("CFMD_CONT1020_STAGE").map(PathBuf::from);
            let outcome = crate::DurableRevisionStore::recover_strict_target_checkpoint1020(
                &mut authority,
                &witnesses,
                &enrollment,
                &custodian,
                [222; 32],
                &root.join("owner-2"),
                &generation,
                &root.join("actual-target"),
                &source_trust,
                &policy,
                &frame,
                candidate.as_deref(),
                |_, _| {
                    if mode == "deny-native" {
                        Err(invalid("fixture native rejection"))
                    } else {
                        Ok(())
                    }
                },
            );
            if mode.starts_with("deny") {
                assert!(outcome.is_err(), "substituted or absent target accepted");
            } else {
                outcome.unwrap();
            }
            println!("CONT1020 recovery child {mode} PASS");
            return;
        }
        let mut ingress = crate::ReplicationTransportIngress::new();
        let mut wire = File::open(root.join("actual-wire")).unwrap();
        let outcome = crate::DurableRevisionStore::receive_strict_foreign_checkpoint_wire1020(
            &mut authority,
            &mut pair,
            &custodian,
            [222; 32],
            &root.join("owner-2"),
            &generation,
            &mut wire,
            &root.join("actual-target"),
            &source_trust,
            &policy,
            &frame,
            &mut ingress,
            |_, _| Ok(()),
        );
        if std::env::var_os("CFMD_CONT1021_EXPECT_LOST_REPLY").is_some() {
            assert!(outcome.is_err(), "lost reply unexpectedly returned success");
            println!(
                "CONT1021 durable prepare reply lost: original stage retained on ordinary error return"
            );
            return;
        }
        let (installed, _) = outcome.unwrap();
        drop(installed);
        drop(authority);
        println!("CONT1020 custodian child actual strict wire committed, verified and released");
    }

    #[cfg(target_os = "linux")]
    fn cont1020_run_strict_wire(
        root: &Path,
        frame: &crate::SignedReplicationTransportFrame,
        grant: &crate::SignedReplicationPeerEvidence,
        issuer: &SigningKey,
        reader: &SigningKey,
        witness_keys: &[SigningKey; 2],
        clients: &[crate::TcpExternalFreshnessAuthority; 2],
        trusts: &[TrustRootSet; 2],
        enrollment: &ReceiverWitnessEnrollment980,
        witnesses: &[WsfrWitness982<'_>; 2],
        generation: &crate::TcpWsfrGenerationAuthorityClient999,
        addrs: [std::net::SocketAddr; 3],
        cut: Option<&str>,
    ) {
        use std::process::{Command, Stdio};
        use std::time::{Duration, Instant};
        let (source_trust, policy) = crate::store::tests::cont1020_policy(issuer);
        let crate::ReplicationTransportPayload::PeerEvidence(original) = &frame.frame.payload
        else {
            unreachable!()
        };
        let crate::ReplicationPeerEvidence::SourceIssue(issue) = original.evidence else {
            unreachable!()
        };
        let mut ca = clients[0].clone();
        let mut cb = clients[1].clone();
        let mut pair = [
            crate::IndependentSourceWitness979 {
                external: &mut ca,
                trust: &trusts[0],
            },
            crate::IndependentSourceWitness979 {
                external: &mut cb,
                trust: &trusts[1],
            },
        ];
        crate::advance_source_witness_intersection979(&mut pair, &source_trust, &policy, original)
            .unwrap();
        let (export, _) = WsfrSourceExportSession985::register_journaled1005(
            witnesses,
            enrollment,
            &source_trust,
            &policy,
            original,
            issuer.clone(),
            [221; 32],
            &root.join("owner-1"),
            generation,
        )
        .unwrap();
        let mut wire = File::create(root.join("actual-wire")).unwrap();
        crate::DurableRevisionStore::write_foreign_checkpoint_wire910(
            &root.join("actual-origin"),
            &issue,
            grant,
            export,
            &mut wire,
        )
        .unwrap();
        wire.sync_all().unwrap();
        drop(wire);
        let authority_resource =
            crate::store::owner_resource1011::resource1011(&root.join("actual-receiver-authority"))
                .unwrap();
        let destination =
            crate::store::owner_resource1011::destination1011(&root.join("actual-target")).unwrap();
        let source = cont1020_fixture_pin(root).source();
        let admin = crate::TransportTargetPins1019 {
            wsfr: crate::WsfrTargetEvidencePins1014 {
                source,
                enrollment: enrollment.commitment(),
                principal: reader.verifying_key().to_bytes(),
                generation_authority: generation.pinned_authority_key(),
                witness_keys: witness_keys
                    .iter()
                    .map(|k| k.verifying_key().to_bytes())
                    .collect(),
            },
            authority_resource,
            destination,
        };
        let pins = crate::TransportLanePins1014 {
            cluster: policy.cluster.0,
            epoch: 1,
            sender: 4,
            membership_epoch: 1,
            sender_key: issuer.verifying_key().to_bytes(),
            receiver_key: key(206).verifying_key().to_bytes(),
            custodian_key: key(205).verifying_key().to_bytes(),
            authority_key: key(204).verifying_key().to_bytes(),
            target_roster_commitment1019: crate::TransportTargetPins1019::roster_commitment(
                std::slice::from_ref(&admin),
            )
            .unwrap(),
        };
        let mut config = pins.bytes();
        let w = &admin.wsfr;
        config.extend_from_slice(&source.lineage());
        config.extend_from_slice(&source.epoch().to_le_bytes());
        for v in [
            source.issuer_key_bytes992(),
            w.enrollment.0,
            w.principal,
            w.generation_authority,
            authority_resource,
            destination,
        ] {
            config.extend_from_slice(&v);
        }
        for k in &w.witness_keys {
            config.extend_from_slice(k);
        }
        fs::write(root.join("admin-target-config"), config).unwrap();
        drop(
            crate::TransportSequenceLedger1014::provision_with_targets1019(
                &root.join("ledger"),
                pins,
                key(204),
                vec![admin.clone()],
            )
            .unwrap(),
        );
        struct Worker(std::process::Child);
        impl Drop for Worker {
            fn drop(&mut self) {
                let _ = self.0.kill();
                let _ = self.0.wait();
            }
        }
        let log = File::create(root.join("serializer.log")).unwrap();
        let mut serializer_cmd = Command::new(std::env::current_exe().unwrap());
        serializer_cmd
            .args([
                "--exact",
                "wsfr982::tests::cont1020_serializer_child",
                "--nocapture",
            ])
            .env("CFMD_CONT1020_SERIALIZER", root)
            .stdout(Stdio::from(log.try_clone().unwrap()))
            .stderr(Stdio::from(log));
        if cut == Some("lost-reply") {
            serializer_cmd.env("CFMD_CONT1021_DROP_PREPARE_RESPONSE", "1");
        }
        let mut serializer = Worker(serializer_cmd.spawn().unwrap());
        let until = Instant::now() + Duration::from_secs(10);
        let address = loop {
            if let Ok(v) = fs::read_to_string(root.join("transport-ready")) {
                if let Ok(a) = v.parse() {
                    break a;
                }
            }
            assert!(serializer.0.try_wait().unwrap().is_none() && Instant::now() < until);
            std::thread::sleep(Duration::from_millis(10));
        };
        let client = crate::TcpTransportSequenceClient1014 { pins, address };
        let (mut authority, _) =
            crate::DurableRevisionStore::open(&root.join("actual-receiver-authority")).unwrap();
        authority
            .durably_pin_receiver_witness_enrollment980(&pair, policy.cluster)
            .unwrap();
        authority
            .durably_provision_transport_lane1015(&client, &key(206))
            .unwrap();
        drop(authority);
        let q = crate::TransportSequenceQuery1014::new(&pins, 1, &key(206)).unwrap();
        assert!(client.observe(&q).unwrap().record.is_none());
        let child = |mode: Option<&str>, crash: Option<&str>| {
            let mut cmd = Command::new(std::env::current_exe().unwrap());
            cmd.args([
                "--exact",
                "wsfr982::tests::cont1020_custodian_child",
                "--nocapture",
            ])
            .env("CFMD_CONT1020_CUSTODIAN", root)
            .env(
                "CFMD_CONT1020_ADDRS",
                addrs
                    .iter()
                    .map(|a| a.to_string())
                    .collect::<Vec<_>>()
                    .join(","),
            );
            if let Some(v) = mode {
                cmd.env("CFMD_CONT1020_RECOVER", v);
                if matches!(v, "recover" | "deny-stage" | "deny-native")
                    && matches!(
                        cut,
                        Some("prepared" | "intent" | "prepare-response" | "lost-reply")
                    )
                {
                    let candidate = fs::read_dir(root)
                        .unwrap()
                        .filter_map(|e| e.ok())
                        .map(|e| e.path())
                        .find(|p| {
                            p.file_name()
                                .unwrap()
                                .to_string_lossy()
                                .starts_with("actual-target.cfmd-installing-")
                        });
                    if let Some(p) = candidate {
                        cmd.env("CFMD_CONT1020_STAGE", p);
                    }
                }
            }
            if let Some(v) = crash {
                match v {
                    "lost-reply" => {
                        cmd.env("CFMD_CONT1021_EXPECT_LOST_REPLY", "1");
                    }
                    "claim" => {
                        cmd.env("CFMD_CONT908_KILL_AFTER_CLAIM", "1");
                    }
                    "directory-before" | "directory-write" | "directory-sync" => {
                        cmd.env("CFMD_CONT1018_KILL", v);
                    }
                    "completion" => {
                        cmd.env("CFMD_CONT1005_JOURNAL_SIGKILL", "completion.wxc1-dirsync");
                    }
                    "release" => {
                        let name = format!(
                            "release-{}.receipt-dirsync",
                            witness_keys[0]
                                .verifying_key()
                                .to_bytes()
                                .iter()
                                .map(|b| format!("{b:02x}"))
                                .collect::<String>()
                        );
                        cmd.env("CFMD_CONT1005_JOURNAL_SIGKILL", name);
                    }
                    _ => {
                        cmd.env("CFMD_CONT1020_CRASH", v);
                    }
                }
            }
            cmd.status().unwrap()
        };
        let status = child(None, cut);
        if let Some(cut) = cut {
            use std::os::unix::process::ExitStatusExt;
            if cut == "lost-reply" {
                assert!(
                    status.success(),
                    "lost-reply custodian must return error without SIGKILL"
                );
            } else {
                assert_eq!(status.signal(), Some(9), "custodian must SIGKILL at {cut}");
            }
            let before = client.observe(&q).unwrap();
            let execution = if cut == "intent" {
                assert!(before.record.is_none());
                assert!(before.quiescent1015());
                kernel_auth::sha256(&fs::read(root.join("owner-2/execution.wgx1")).unwrap()).0
            } else {
                let evidence = before
                    .verify_retained_target1019(&q, &pins, &[admin.clone()])
                    .unwrap();
                assert_eq!(
                    before.record.as_ref().unwrap().phase,
                    if matches!(
                        cut,
                        "published" | "prepared" | "prepare-response" | "claim" | "lost-reply"
                    ) {
                        crate::TransportSequencePhase1014::Prepared
                    } else {
                        crate::TransportSequencePhase1014::TargetCommitted
                    }
                );
                evidence.execution_digest()
            };
            let local = if cut.starts_with("directory-") {
                let (cold, _) =
                    crate::DurableRevisionStore::open(&root.join("actual-receiver-authority"))
                        .unwrap();
                let committed = cold
                    .replication_transport_committed_sequence913(1, crate::ReplicaId::new(4))
                    == Some(frame.frame.sequence);
                if cut == "directory-before" {
                    assert!(!committed);
                }
                if cut == "directory-sync" {
                    assert!(committed);
                }
                println!("CONT1021 target KIND40 {cut}: initial committed={committed}");
                committed
            } else {
                matches!(cut, "local" | "completion" | "release")
            };
            crate::store::tests::cont1020_verify_authority(root, frame, execution, local);
            assert_eq!(
                root.join("owner-2/completion.wxc1").exists(),
                matches!(cut, "completion" | "release")
            );
            assert_eq!(root.join("owner-2/release.cw98").exists(), cut == "release");
            if matches!(
                cut,
                "prepared" | "intent" | "prepare-response" | "lost-reply"
            ) {
                assert!(!root.join("actual-target").exists());
                assert!(child(Some("deny"), None).success());
                assert_eq!(client.observe(&q).unwrap().record, before.record);
            }
            if cut == "intent" {
                let stage = fs::read_dir(root)
                    .unwrap()
                    .filter_map(|e| e.ok())
                    .map(|e| e.path())
                    .find(|p| {
                        p.file_name()
                            .unwrap()
                            .to_string_lossy()
                            .starts_with("actual-target.cfmd-installing-")
                    })
                    .unwrap();
                let held = root.join("held-original-stage");
                fs::rename(&stage, &held).unwrap();
                fs::create_dir(&stage).unwrap();
                assert!(child(Some("deny-stage"), None).success());
                fs::remove_dir(&stage).unwrap();
                fs::rename(&held, &stage).unwrap();
                let file = fs::read_dir(&stage)
                    .unwrap()
                    .filter_map(|e| e.ok())
                    .map(|e| e.path())
                    .find(|p| p.extension().is_some_and(|x| x == "cfmf"))
                    .unwrap();
                let bytes = fs::read(&file).unwrap();
                let mut corrupt = bytes.clone();
                corrupt[0] ^= 1;
                fs::write(&file, &corrupt).unwrap();
                assert!(child(Some("deny-stage"), None).success());
                fs::write(&file, &bytes).unwrap();
                File::open(&file).unwrap().sync_all().unwrap();
                assert!(child(Some("deny-native"), None).success());
                let target = root.join("actual-target");
                fs::create_dir(&target).unwrap();
                assert!(child(Some("deny-stage"), None).success());
                fs::remove_dir(&target).unwrap();
                assert_eq!(client.observe(&q).unwrap().record, before.record);
                assert!(!root.join("owner-2/release.cw98").exists());
                println!(
                    "CONT1021 unprepared recovery missing/wrong/corrupt stage, native denial, target appeared: PASS"
                );
            }
            if cut == "published" {
                let target = root.join("actual-target");
                let moved = root.join("held-exact-target");
                fs::rename(&target, &moved).unwrap();
                assert!(child(Some("deny"), None).success());
                fs::create_dir(&target).unwrap();
                assert!(child(Some("deny"), None).success());
                fs::remove_dir(&target).unwrap();
                fs::rename(&moved, &target).unwrap();
                assert_eq!(client.observe(&q).unwrap().record, before.record);
                assert!(!root.join("owner-2/release.cw98").exists());
            }
            assert!(
                child(Some("recover"), None).success(),
                "exact recovery failed at {cut}"
            );
            assert!(
                child(Some("recover"), None).success(),
                "idempotent recovery failed at {cut}"
            );
            println!("CONT1021 exact recovery + idempotent retry PASS {cut}");
        } else {
            assert!(
                status.success(),
                "actual target custodian child failed at {root:?}"
            );
        }
        let reply = client.observe(&q).unwrap();
        let verified = reply
            .verify_retained_target1019(&q, &pins, &[admin.clone()])
            .unwrap();
        let record = reply.record.as_ref().unwrap();
        assert_eq!(
            record.phase,
            crate::TransportSequencePhase1014::TargetCommitted
        );
        assert!(reply.prepared1016().is_some());
        assert_eq!(
            record.observation.as_ref().unwrap().installed(),
            crate::store::owner_resource1011::resource1011(&root.join("actual-target")).unwrap()
        );
        crate::store::tests::cont1020_verify_authority(
            root,
            frame,
            verified.execution_digest(),
            true,
        );
        for k in witness_keys {
            let name = format!(
                "release-{}.receipt",
                k.verifying_key()
                    .to_bytes()
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect::<String>()
            );
            assert!(root.join("owner-2").join(name).exists());
        }
        assert!(root.join("owner-2/completion.wxc1").exists());
        let (target, _) = crate::DurableRevisionStore::open(&root.join("actual-target")).unwrap();
        assert_eq!(
            target
                .replication_original_generation_issue833()
                .unwrap()
                .unwrap()
                .immutable_root,
            issue.manifest_root
        );
        drop(target);
        drop(serializer);
        let cold = crate::TransportSequenceLedger1014::open_with_targets1019(
            &root.join("ledger"),
            pins,
            key(204),
            vec![admin],
        )
        .unwrap();
        assert_eq!(cold.observe(&q).unwrap().record, reply.record);
        println!(
            "CONT1020 actual source export + independent custodian process + transport serializer + joint SourceIssue/slot + two Release receipts + cold reopen PASS"
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn cont1019_real_wsfr_transport_target_admission() {
        cont1007_strict_process_harness(false, false, false, false, false, true, false, None);
    }

    #[cfg(target_os = "linux")]
    fn cont1007_strict_process_harness(
        client_matrix: bool,
        long_active: bool,
        gc_mode: bool,
        execution_matrix: bool,
        target_matrix: bool,
        target_admission_matrix: bool,
        strict_wire_matrix: bool,
        strict_crash: Option<&str>,
    ) {
        use crate::{IndependentSourceWitness979, ReplicationClusterId};
        use std::net::{SocketAddr, TcpListener, TcpStream};
        use std::os::unix::process::ExitStatusExt;
        use std::process::{Child, Command, Stdio};
        use std::sync::{Arc, atomic::AtomicBool};
        use std::thread;
        use std::time::{Duration, Instant};
        struct Process(Child);
        impl Process {
            fn signal9(&mut self) {
                let until = Instant::now() + Duration::from_secs(15);
                loop {
                    if let Some(status) = self.0.try_wait().unwrap() {
                        assert_eq!(status.signal(), Some(9), "child status {status}");
                        return;
                    }
                    assert!(
                        Instant::now() < until,
                        "child failed to reach SIGKILL boundary"
                    );
                    thread::sleep(Duration::from_millis(20));
                }
            }
            fn kill9(&mut self) {
                self.0.kill().unwrap();
                self.signal9();
            }
        }
        impl Drop for Process {
            fn drop(&mut self) {
                let _ = self.0.kill();
                let _ = self.0.wait();
            }
        }
        let root = temp("cont1006-process-cohort");
        let issuer = key(213);
        let reader = key(214);
        let strict_fixture = if strict_wire_matrix {
            Some(crate::store::tests::cont1020_source_fixture(&root, &issuer))
        } else {
            None
        };
        let pin = if strict_wire_matrix {
            cont1020_fixture_pin(&root)
        } else {
            verified_branch_issue987(&issuer, 1006, 1, 1)
        };
        let source = pin.source();
        let witness_keys = [key(211), key(212)];
        let generation_key = key(210).verifying_key().to_bytes();
        let timeout = Duration::from_secs(3);
        let address = || TcpListener::bind("127.0.0.1:0").unwrap();
        let held = [address(), address(), address()];
        let addrs = held.each_ref().map(|l| l.local_addr().unwrap());
        let trust = witness_keys
            .each_ref()
            .map(|k| TrustRootSet::bootstrap(1, &[k.verifying_key().to_bytes()]).unwrap());
        let clients = [
            crate::TcpExternalFreshnessAuthority::new(addrs[0], timeout, timeout),
            crate::TcpExternalFreshnessAuthority::new(addrs[1], timeout, timeout),
        ];
        let mut ca = clients[0].clone();
        let mut cb = clients[1].clone();
        let enrollment = ReceiverWitnessEnrollment980::new(
            ReplicationClusterId([187; 32]),
            &[
                IndependentSourceWitness979 {
                    external: &mut ca,
                    trust: &trust[0],
                },
                IndependentSourceWitness979 {
                    external: &mut cb,
                    trust: &trust[1],
                },
            ],
        )
        .unwrap();
        let mut wa_addrs = Vec::new();
        let mut ws_addrs = Vec::new();
        let mut remote = Vec::new();
        let mut anchor_threads = Vec::new();
        let stop = Arc::new(AtomicBool::new(false));
        for i in 0..2_u8 {
            let directory = root.join(format!("witness-{i}"));
            let witness = &witness_keys[i as usize];
            let mut registry = WitnessReaderRegistry982::open(&directory, witness.clone()).unwrap();
            registry
                .advance_issuer_trust986(None, 1, &[pin], &[])
                .unwrap();
            let head = registry.issuer_trust_head989().unwrap();
            drop(registry);
            let admin = key(215 + i);
            let wa_responder = key(217 + i);
            let ws_responder = key(219 + i);
            let wa_dir = root.join(format!("wa-{i}"));
            drop(
                crate::WsfrMonotoneAnchor989::bootstrap_admin989(&wa_dir, admin.clone(), head)
                    .unwrap(),
            );
            let wa = crate::TcpWsfrAnchorReadServer990::from_listener(
                TcpListener::bind("127.0.0.1:0").unwrap(),
                &wa_dir,
                admin.verifying_key().to_bytes(),
                witness.verifying_key().to_bytes(),
                wa_responder,
            )
            .unwrap();
            let ws = crate::TcpWsfrSourceStateAnchorServer992::from_listener(
                TcpListener::bind("127.0.0.1:0").unwrap(),
                root.join(format!("ws-{i}")),
                witness.verifying_key().to_bytes(),
                ws_responder.clone(),
            )
            .unwrap()
            .with_generation_pins1008(generation_key, vec![(source, enrollment.commitment())])
            .unwrap();
            let wa_addr = wa.local_addr().unwrap();
            let ws_addr = ws.local_addr().unwrap();
            wa_addrs.push(wa_addr);
            ws_addrs.push(ws_addr);
            remote.push(
                crate::TcpWsfrSourceStateAnchorVerifier992::new(
                    ws_addr,
                    timeout,
                    witness.verifying_key().to_bytes(),
                    ws_responder.verifying_key().to_bytes(),
                )
                .unwrap(),
            );
            let stopped = stop.clone();
            anchor_threads.push(thread::spawn(move || {
                while !stopped.load(Ordering::Acquire) {
                    let _ = wa.serve_one();
                }
            }));
            let stopped = stop.clone();
            anchor_threads.push(thread::spawn(move || {
                while !stopped.load(Ordering::Acquire) {
                    let _ = ws.serve_one();
                }
            }));
        }
        let enrollment_hex: String = enrollment
            .commitment()
            .0
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let witnesses = [
            WsfrWitness982 {
                external: &clients[0],
                trust: &trust[0],
                pinned_signer: witness_keys[0].verifying_key().to_bytes(),
            },
            WsfrWitness982 {
                external: &clients[1],
                trust: &trust[1],
                pinned_signer: witness_keys[1].verifying_key().to_bytes(),
            },
        ];
        let generation = crate::TcpWsfrGenerationAuthorityClient999::new(
            addrs[2],
            if gc_mode {
                Duration::from_secs(12)
            } else {
                timeout
            },
            generation_key,
        )
        .unwrap();
        drop(held);
        let spawn = |role: &str, addr: SocketAddr, index: usize, hook: &str, seq: usize| {
            let ready = root.join(format!("ready-{role}-{seq}"));
            let log = File::create(root.join(format!("child-{role}-{seq}.log"))).unwrap();
            let child = Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "wsfr982::tests::cont1006_process_child",
                    "--nocapture",
                ])
                .env("CFMD_CONT1006_ROLE", role)
                .env("CFMD_CONT1006_ROOT", &root)
                .env("CFMD_CONT1006_READY", &ready)
                .env("CFMD_CONT1006_ADDR", addr.to_string())
                .env("CFMD_CONT1006_ENROLLMENT", &enrollment_hex)
                .env("CFMD_CONT1006_WA", wa_addrs[index].to_string())
                .env("CFMD_CONT1006_WS", ws_addrs[index].to_string())
                .env("CFMD_CONT1006_WITNESS_SIGKILL", hook)
                .env("CFMD_CONT1009_WS0", ws_addrs[0].to_string())
                .env("CFMD_CONT1009_WS1", ws_addrs[1].to_string())
                .env(
                    "CFMD_CONT1002_SIGKILL_BOUNDARY",
                    if role == "generation-gc" {
                        hook
                    } else {
                        "none"
                    },
                )
                .stdout(Stdio::from(log.try_clone().unwrap()))
                .stderr(Stdio::from(log))
                .spawn()
                .unwrap();
            let mut proc = Process(child);
            let until = Instant::now() + Duration::from_secs(15);
            while !ready.exists() {
                assert!(
                    proc.0.try_wait().unwrap().is_none(),
                    "child {role} exited before ready; logs at {root:?}"
                );
                assert!(
                    Instant::now() < until,
                    "child {role} timed out before ready"
                );
                thread::sleep(Duration::from_millis(10));
            }
            proc
        };
        let generation_role = if gc_mode {
            "generation-gc"
        } else {
            "generation"
        };
        let mut ga = spawn(generation_role, addrs[2], 0, "none", 0);
        let mut a = spawn(
            "0",
            addrs[0],
            0,
            if client_matrix
                || long_active
                || gc_mode
                || execution_matrix
                || target_matrix
                || target_admission_matrix
                || strict_wire_matrix
            {
                "none"
            } else {
                "register"
            },
            0,
        );
        let mut b = spawn("1", addrs[1], 1, "none", 0);
        open_witness_source982(&witnesses, &enrollment, source, &issuer).unwrap();
        let slot1 = root.join("owner-1");
        let slot2 = root.join("owner-2");
        fs::create_dir(&slot1).unwrap();
        fs::create_dir(&slot2).unwrap();
        File::open(&root).unwrap().sync_all().unwrap();
        let grant1 = [221; 32];
        let grant2 = [222; 32];
        let snapshot = |i: usize| {
            let registry = WitnessReaderRegistry982::open(
                root.join(format!("witness-{i}")),
                witness_keys[i].clone(),
            )
            .unwrap();
            let local = registry.read(source).unwrap().unwrap();
            let head = remote[i]
                .read_committed_head993(source, &witness_keys[i])
                .unwrap();
            let anchored = verify_wsfr_signed_image992(
                &head.signed_image,
                witness_keys[i].verifying_key().to_bytes(),
                source,
            )
            .unwrap();
            (local, anchored, head)
        };
        if let Some((frame, grant)) = strict_fixture {
            cont1020_run_strict_wire(
                &root,
                &frame,
                &grant,
                &issuer,
                &reader,
                &witness_keys,
                &clients,
                &trust,
                &enrollment,
                &witnesses,
                &generation,
                addrs,
                strict_crash,
            );
            a.kill9();
            b.kill9();
            ga.kill9();
            stop.store(true, Ordering::Release);
            for addr in wa_addrs.into_iter().chain(ws_addrs) {
                let _ = TcpStream::connect(addr);
            }
            for worker in anchor_threads {
                worker.join().unwrap();
            }
            fs::remove_dir_all(root).unwrap();
            return;
        }
        if target_admission_matrix {
            use crate::{
                ReplicaId, ReplicationBranchId, ReplicationPeerEvidence, ReplicationSourceIssue834,
                ReplicationTransportFrame, ReplicationTransportPayload,
                SignedReplicationPeerEvidence, SignedReplicationTransportFrame,
            };
            use ed25519_dalek::Signer as _;
            let issue = ReplicationSourceIssue834 {
                origin: ReplicaId::new(4),
                branch: ReplicationBranchId::new(1006),
                membership_epoch: 1,
                source_generation: 1,
                checkpoint_revision: kernel_types::RevisionId::new(987001),
                manifest_root: Sha256Digest([190; 32]),
                semantic_digest: Sha256Digest([191; 32]),
                physical_digest: Sha256Digest([192; 32]),
                retained_suffix_digest: Sha256Digest([193; 32]),
            };
            let cluster = ReplicationClusterId([187; 32]);
            let signer = key_id(&issuer.verifying_key().to_bytes());
            let evidence = ReplicationPeerEvidence::SourceIssue(issue.clone());
            let signature = issuer
                .sign(
                    &crate::replication_peer_evidence_signing_message(
                        cluster, 1, signer, &evidence,
                    )
                    .unwrap(),
                )
                .to_bytes();
            let frame = ReplicationTransportFrame {
                cluster,
                trust_epoch: 1,
                sender: ReplicaId::new(4),
                sequence: 1,
                payload: ReplicationTransportPayload::PeerEvidence(SignedReplicationPeerEvidence {
                    trust_epoch: 1,
                    signer,
                    evidence,
                    signature,
                }),
            };
            let signature = issuer
                .sign(&crate::replication_transport_signing_message(&frame).unwrap())
                .to_bytes();
            let frame = SignedReplicationTransportFrame { frame, signature };
            assert_eq!(
                WsfrSource982::from_authenticated_issue1019(
                    cluster,
                    &issue,
                    issuer.verifying_key().to_bytes()
                ),
                source
            );
            let authority_dir = root.join("actual-authority-resource");
            let stage = root.join("actual-stage");
            let target = root.join("actual-target");
            fs::create_dir(&authority_dir).unwrap();
            fs::create_dir(&stage).unwrap();
            let authority_resource =
                crate::store::owner_resource1011::resource1011(&authority_dir).unwrap();
            let destination = crate::store::owner_resource1011::destination1011(&target).unwrap();
            let transport_contract = crate::transport_sequence1014::transport_contract_digest1014(
                &crate::replication_transport_signing_message(&frame.frame).unwrap(),
                &frame.signature,
            );
            let context = crate::store::owner_resource1011::context1011(
                4,
                &[authority_resource, destination, transport_contract],
            );
            let (owner, _) = WsfrReadSession983::register_journaled1005(
                &witnesses,
                &enrollment,
                source,
                grant1,
                reader.clone(),
                &slot1,
                &generation,
            )
            .unwrap();
            let binding = owner.bind_target_execution1013(context).unwrap();
            let stage_id = cfmd_atomic_publish::PinnedDirectory1013::open(&stage)
                .unwrap()
                .identity();
            let intent =
                crate::store::owner_resource1011::target_intent1013(destination, stage_id, &issue);
            owner.prepare_target_intent1013(&binding, intent).unwrap();
            let files = [
                "request.wgj1",
                "finalize.wgt0",
                "finalize.wgf0",
                "execution.wgx1",
                "target.wxi3",
            ];
            let material: Vec<_> = files
                .iter()
                .map(|name| fs::read(slot1.join(name)).unwrap())
                .collect();
            let admin = crate::TransportTargetPins1019 {
                wsfr: crate::WsfrTargetEvidencePins1014 {
                    source,
                    enrollment: enrollment.commitment(),
                    principal: reader.verifying_key().to_bytes(),
                    generation_authority: generation_key,
                    witness_keys: witness_keys
                        .iter()
                        .map(|k| k.verifying_key().to_bytes())
                        .collect(),
                },
                authority_resource,
                destination,
            };
            let owned = owner.target_material1019(&binding).unwrap();
            let exact = owned.as_bytes();
            for (a, b) in [
                exact.request,
                exact.finalized_cohort,
                exact.finalized_ack,
                exact.execution,
                exact.intent,
            ]
            .into_iter()
            .zip(&material)
            {
                assert_eq!(a, b);
            }
            crate::transport_sequence1014::tests::exercise_real_target_admission1019(
                &root,
                &frame,
                &issuer,
                &key(206),
                &reader,
                admin,
                &exact,
            );
            assert!(!target.exists());
            assert!(!slot1.join("release.cw98").exists());
            drop(owner);
            a.kill9();
            b.kill9();
            ga.kill9();
            stop.store(true, Ordering::Release);
            for addr in wa_addrs.into_iter().chain(ws_addrs) {
                let _ = TcpStream::connect(addr);
            }
            for worker in anchor_threads {
                worker.join().unwrap();
            }
            fs::remove_dir_all(root).unwrap();
            return;
        }
        if target_matrix {
            let addr_string = addrs
                .iter()
                .map(|addr| addr.to_string())
                .collect::<Vec<_>>()
                .join(",");
            let intent = crate::wsfr_generation999::TargetIntent1013 {
                destination: [0x61; 32],
                staging: [0x62; 32],
                source: [0x63; 32],
            };
            for (index, step) in ["write", "sync", "rename", "dirsync"]
                .into_iter()
                .enumerate()
            {
                let grant_byte = 230 + index as u8;
                let grant = [grant_byte; 32];
                let slot = root.join(format!("target-intent-crash-{index}"));
                fs::create_dir(&slot).unwrap();
                File::open(&root).unwrap().sync_all().unwrap();
                let before = [snapshot(0).2.sequence, snapshot(1).2.sequence];
                let output = Command::new(std::env::current_exe().unwrap())
                    .args([
                        "--exact",
                        "wsfr982::tests::cont1007_owner_process_child",
                        "--nocapture",
                    ])
                    .env("CFMD_CONT1007_OWNER_SLOT", &slot)
                    .env("CFMD_CONT1007_OWNER_ADDRS", &addr_string)
                    .env("CFMD_CONT1007_OWNER_GRANT", grant_byte.to_string())
                    .env("CFMD_CONT1013_TARGET", "yes")
                    .env(
                        "CFMD_CONT1005_JOURNAL_SIGKILL",
                        format!("target.wxi3-{step}"),
                    )
                    .output()
                    .unwrap();
                assert_eq!(
                    output.status.signal(),
                    Some(9),
                    "target intent {step}: {} {}",
                    String::from_utf8_lossy(&output.stdout),
                    String::from_utf8_lossy(&output.stderr)
                );
                let path = slot.join("target.wxi3");
                assert_eq!(path.exists(), index >= 2);
                assert!(!slot.join("completion.wxc1").exists());
                assert!(!slot.join("release.cw98").exists());
                for i in 0..2 {
                    let (local, remote, head) = snapshot(i);
                    assert_eq!(local, remote);
                    assert_eq!(head.sequence, before[i] + 1);
                }
                let reopen = || {
                    WsfrReadSession983::register_journaled1005(
                        &witnesses,
                        &enrollment,
                        source,
                        grant,
                        reader.clone(),
                        &slot,
                        &generation,
                    )
                    .unwrap()
                    .0
                };
                let owner = reopen();
                assert!(owner.bind_execution1011([0x51; 32]).is_err());
                let binding = owner.bind_target_execution1013([0x51; 32]).unwrap();
                if index >= 2 {
                    let changed = crate::wsfr_generation999::TargetIntent1013 {
                        staging: [0x64; 32],
                        ..intent
                    };
                    assert!(owner.prepare_target_intent1013(&binding, changed).is_err());
                    drop(owner);
                } else {
                    // A target cannot finish on a missing intent, even with a valid owner token.
                    assert!(
                        owner
                            .finish_target_execution1013(binding, [0x52; 32], intent)
                            .is_err()
                    );
                }
                // Test-only completion exercises the journal protocol. Actual inode checks
                // are in the native installer, not in this synthetic publication fixture.
                let owner = reopen();
                let binding = owner.bind_target_execution1013([0x51; 32]).unwrap();
                owner.prepare_target_intent1013(&binding, intent).unwrap();
                let pins = crate::WsfrTargetEvidencePins1014 {
                    source,
                    enrollment: enrollment.commitment(),
                    principal: reader.verifying_key().to_bytes(),
                    generation_authority: generation_key,
                    witness_keys: witness_keys
                        .iter()
                        .map(|k| k.verifying_key().to_bytes())
                        .collect(),
                };
                let files = [
                    "request.wgj1",
                    "finalize.wgt0",
                    "finalize.wgf0",
                    "execution.wgx1",
                    "target.wxi3",
                ];
                let material: Vec<Vec<u8>> = files
                    .iter()
                    .map(|name| fs::read(slot.join(name)).unwrap())
                    .collect();
                let decode = |m: &[Vec<u8>], p: &crate::WsfrTargetEvidencePins1014| {
                    crate::VerifiedWsfrTargetEvidence1014::verify(
                        p,
                        &crate::WsfrTargetEvidenceBytes1014 {
                            request: &m[0],
                            finalized_cohort: &m[1],
                            finalized_ack: &m[2],
                            execution: &m[3],
                            intent: &m[4],
                        },
                    )
                };
                let evidence = decode(&material, &pins).unwrap();
                assert_eq!(evidence.execution_digest(), binding.digest1012());
                assert_eq!(evidence.context(), [0x51; 32]);
                assert_eq!(evidence.destination(), intent.destination);
                assert_eq!(
                    evidence.intent_commitment(),
                    intent.commitment(binding.digest1012())
                );
                for n in 0..5 {
                    let mut bad = material.clone();
                    let last = bad[n].len() - 1;
                    bad[n][last] ^= 1;
                    assert!(
                        decode(&bad, &pins).is_err(),
                        "corrupt evidence accepted {n}"
                    );
                    bad = material.clone();
                    bad[n].pop();
                    assert!(
                        decode(&bad, &pins).is_err(),
                        "truncated evidence accepted {n}"
                    );
                }
                let mut wrong_pins = pins.clone();
                wrong_pins.witness_keys.pop();
                assert!(decode(&material, &wrong_pins).is_err());
                let challenge = crate::WsfrTargetLiveChallenge1014::new(
                    &evidence,
                    evidence.reservation(),
                    &enrollment,
                    &witnesses,
                )
                .unwrap();
                use ed25519_dalek::Signer as _;
                let valid = reader.sign(&challenge.signing_message()).to_bytes();
                challenge.observe(valid).unwrap();
                let challenge = crate::WsfrTargetLiveChallenge1014::new(
                    &evidence,
                    evidence.reservation(),
                    &enrollment,
                    &witnesses,
                )
                .unwrap();
                assert!(
                    challenge.observe(valid).is_err(),
                    "old reader signature accepted at new custodian nonce"
                );
                owner
                    .finish_target_execution1013(binding, [0x52; 32], intent)
                    .unwrap();
                let challenge = crate::WsfrTargetLiveChallenge1014::new(
                    &evidence,
                    evidence.reservation(),
                    &enrollment,
                    &witnesses,
                )
                .unwrap();
                let signature = reader.sign(&challenge.signing_message()).to_bytes();
                assert!(
                    challenge.observe(signature).is_err(),
                    "released target evidence produced live observation"
                );
                eprintln!(
                    "CONT1014 offline target evidence and custodian-owned fresh live query: {step} PASS"
                );
                for i in 0..2 {
                    assert_eq!(snapshot(i).2.sequence, before[i] + 2);
                }
                let original = fs::read(&path).unwrap();
                fs::remove_file(&path).unwrap();
                assert!(
                    WsfrReadSession983::resume_release1006(
                        &witnesses,
                        &enrollment,
                        source,
                        grant,
                        &reader,
                        &slot,
                        &generation
                    )
                    .is_err()
                );
                let mut bad = original.clone();
                bad[70] ^= 1;
                fs::write(&path, &bad).unwrap();
                assert!(
                    WsfrReadSession983::resume_release1006(
                        &witnesses,
                        &enrollment,
                        source,
                        grant,
                        &reader,
                        &slot,
                        &generation
                    )
                    .is_err()
                );
                fs::write(&path, &original).unwrap();
                WsfrReadSession983::resume_release1006(
                    &witnesses,
                    &enrollment,
                    source,
                    grant,
                    &reader,
                    &slot,
                    &generation,
                )
                .unwrap();
                eprintln!(
                    "CONT1013 target.wxi3-{step}: real signal 9, exact intent retained, no invented Release"
                );
            }
            a.kill9();
            b.kill9();
            ga.kill9();
            stop.store(true, Ordering::Release);
            for addr in wa_addrs.into_iter().chain(ws_addrs) {
                let _ = TcpStream::connect(addr);
            }
            for worker in anchor_threads {
                worker.join().unwrap();
            }
            fs::remove_dir_all(root).unwrap();
            return;
        }
        if execution_matrix {
            let addr_string = addrs
                .iter()
                .map(|addr| addr.to_string())
                .collect::<Vec<_>>()
                .join(",");
            for (record_index, name) in ["execution.wgx1", "completion.wxc1"]
                .into_iter()
                .enumerate()
            {
                for (step_index, step) in ["write", "sync", "rename", "dirsync"]
                    .into_iter()
                    .enumerate()
                {
                    let index = record_index * 4 + step_index;
                    let grant_byte = 230 + index as u8;
                    let grant = [grant_byte; 32];
                    let slot = root.join(format!("execution-crash-{index}"));
                    fs::create_dir(&slot).unwrap();
                    File::open(&root).unwrap().sync_all().unwrap();
                    let before = [snapshot(0).2.sequence, snapshot(1).2.sequence];
                    let output = Command::new(std::env::current_exe().unwrap())
                        .args([
                            "--exact",
                            "wsfr982::tests::cont1007_owner_process_child",
                            "--nocapture",
                        ])
                        .env("CFMD_CONT1007_OWNER_SLOT", &slot)
                        .env("CFMD_CONT1007_OWNER_ADDRS", &addr_string)
                        .env("CFMD_CONT1007_OWNER_GRANT", grant_byte.to_string())
                        .env("CFMD_CONT1011_EXECUTION", "yes")
                        .env("CFMD_CONT1005_JOURNAL_SIGKILL", format!("{name}-{step}"))
                        .output()
                        .unwrap();
                    assert_eq!(
                        output.status.signal(),
                        Some(9),
                        "{name}-{step}: {} {}",
                        String::from_utf8_lossy(&output.stdout),
                        String::from_utf8_lossy(&output.stderr)
                    );
                    let published = step_index >= 2;
                    assert_eq!(slot.join(name).exists(), published);
                    assert!(!slot.join("release.cw98").exists());
                    for i in 0..2 {
                        let (local, anchored, head) = snapshot(i);
                        assert_eq!(local, anchored);
                        assert_eq!(head.sequence, before[i] + 1);
                    }
                    assert!(
                        WsfrReadSession983::resume_release1006(
                            &witnesses,
                            &enrollment,
                            source,
                            grant,
                            &reader,
                            &slot,
                            &generation
                        )
                        .is_err()
                    );
                    let reopened = WsfrReadSession983::register_journaled1005(
                        &witnesses,
                        &enrollment,
                        source,
                        grant,
                        reader.clone(),
                        &slot,
                        &generation,
                    );
                    if record_index == 1 && published {
                        assert!(
                            reopened.is_err(),
                            "published completion without Release must fail closed"
                        );
                    } else {
                        let (owner, _) = reopened.unwrap();
                        if slot.join("execution.wgx1").exists() {
                            assert!(owner.bind_execution1011([0x61; 32]).is_err());
                        }
                        let binding = owner.bind_execution1011([0x51; 32]).unwrap();
                        owner.finish_execution1011(binding, [0x52; 32]).unwrap();
                        for i in 0..2 {
                            assert_eq!(snapshot(i).2.sequence, before[i] + 2);
                        }
                        let path = slot.join("completion.wxc1");
                        let original = fs::read(&path).unwrap();
                        let mut bad = original.clone();
                        bad[50] ^= 1;
                        fs::write(&path, &bad).unwrap();
                        assert!(
                            WsfrReadSession983::resume_release1006(
                                &witnesses,
                                &enrollment,
                                source,
                                grant,
                                &reader,
                                &slot,
                                &generation
                            )
                            .is_err()
                        );
                        fs::write(&path, &original).unwrap();
                        WsfrReadSession983::resume_release1006(
                            &witnesses,
                            &enrollment,
                            source,
                            grant,
                            &reader,
                            &slot,
                            &generation,
                        )
                        .unwrap();
                    }
                    eprintln!(
                        "CONT1011 {name}-{step}: real signal 9, published={published}, no invented Release"
                    );
                }
            }
            let (owner, _) = WsfrReadSession983::register_journaled1005(
                &witnesses,
                &enrollment,
                source,
                grant1,
                reader.clone(),
                &slot1,
                &generation,
            )
            .unwrap();
            for entry in fs::read_dir(&slot1).unwrap() {
                let entry = entry.unwrap();
                if entry.file_type().unwrap().is_file() && entry.file_name() != "admission.lock" {
                    fs::copy(entry.path(), slot2.join(entry.file_name())).unwrap();
                }
            }
            let (stale, _) = WsfrReadSession983::register_journaled1005(
                &witnesses,
                &enrollment,
                source,
                grant1,
                reader.clone(),
                &slot2,
                &generation,
            )
            .unwrap();
            let binding = owner.bind_execution1011([0x51; 32]).unwrap();
            owner.finish_execution1011(binding, [0x52; 32]).unwrap();
            assert!(stale.bind_execution1011([0x51; 32]).is_err());
            eprintln!(
                "CONT1011 copied previously admitted owner denied resource bind after exact Release"
            );
            a.kill9();
            b.kill9();
            ga.kill9();
            stop.store(true, Ordering::Release);
            for addr in wa_addrs.into_iter().chain(ws_addrs) {
                let _ = TcpStream::connect(addr);
            }
            for worker in anchor_threads {
                worker.join().unwrap();
            }
            fs::remove_dir_all(root).unwrap();
            return;
        }
        if gc_mode && !long_active {
            let authority_signer = key(210);
            let (first, first_done) = WsfrReadSession983::register_journaled1005(
                &witnesses,
                &enrollment,
                source,
                grant1,
                reader.clone(),
                &slot1,
                &generation,
            )
            .unwrap();
            let first_cert = first.permit.as_ref().unwrap().reservation1008.unwrap();
            let original_ack = fs::read(slot1.join("finalize.wgf0")).unwrap();
            drop(first);
            let history = root.join("generation");
            let head_path = fs::read_dir(&history)
                .unwrap()
                .map(|e| e.unwrap().path())
                .find(|p| {
                    p.file_name()
                        .unwrap()
                        .to_string_lossy()
                        .starts_with(".cfmd-generation999-")
                        && p.extension().is_none()
                })
                .unwrap();
            let proof_path = |cert: &crate::WsfrGenerationReservation999| {
                head_path.with_extension(format!(
                    "finalized1000-{}",
                    cert.head
                        .iter()
                        .map(|b| format!("{b:02x}"))
                        .collect::<String>()
                ))
            };
            let receipt_path = |slot: &Path, i: usize| {
                slot.join(format!(
                    "release-{}.receipt",
                    witnesses[i]
                        .pinned_signer
                        .iter()
                        .map(|b| format!("{b:02x}"))
                        .collect::<String>()
                ))
            };
            let collect = |slot: &Path, grant: [u8; 32]| {
                WsfrReadSession983::collect_released_evidence1009(
                    &witnesses,
                    &enrollment,
                    source,
                    grant,
                    &reader,
                    slot,
                    &generation,
                )
            };
            let count_evidence =
                || {
                    fs::read_dir(&history)
                        .unwrap()
                        .filter(|e| {
                            e.as_ref().unwrap().path().extension().is_some_and(|ext| {
                                ext.to_string_lossy().starts_with("finalized1000-")
                            })
                        })
                        .count()
                };
            let make_grant = |g: u64| {
                let mut grant = [0x5c; 32];
                grant[..8].copy_from_slice(&g.to_le_bytes());
                grant
            };
            let make_slot = |g: u64| {
                let slot = root.join(format!("gc-owner-{g}"));
                fs::create_dir(&slot).unwrap();
                File::open(&root).unwrap().sync_all().unwrap();
                slot
            };
            let register = |slot: &Path, grant: [u8; 32]| {
                WsfrReadSession983::register_journaled1005(
                    &witnesses,
                    &enrollment,
                    source,
                    grant,
                    reader.clone(),
                    slot,
                    &generation,
                )
                .unwrap()
                .0
            };
            let mut target_slot = make_slot(2);
            let mut target_grant = make_grant(2);
            let owner = register(&target_slot, target_grant);
            let mut target = owner.permit.as_ref().unwrap().reservation1008.unwrap();
            // First target: real partial Release on A, deliberately false but
            // genuinely signed receipt on B, whose independently anchored grant
            // remains live. This models compromised witness receipt signing.
            let journal = owner._admission_journal.as_ref().unwrap();
            let (release, register_op, admissions) = journal
                .release_operation1006(&reader, &witnesses, true)
                .unwrap();
            let admission = admissions
                .iter()
                .find(|r| r.witness_key == witnesses[0].pinned_signer)
                .unwrap();
            journal
                .release_receipt1006(&release, &register_op, admission, &witnesses[0])
                .unwrap();
            let false_receipt = snapshot(1).0.receipt(
                &witness_keys[1],
                sha256(&encode_wsfr_operation982(&release)),
            );
            fs::write(
                receipt_path(&target_slot, 1),
                encode_wsfr_receipt982(&false_receipt),
            )
            .unwrap();
            drop(owner);
            assert!(
                collect(&target_slot, target_grant).is_err(),
                "must retain released current evidence"
            );
            assert!(proof_path(&target).exists());
            for (i, hook) in [
                "gc-prepare-write",
                "gc-prepare-sync",
                "gc-prepare-rename",
                "gc-prepare-dirsync",
                "gc-unlink",
                "gc-unlink-dirsync",
                "gc-cleanup",
                "gc-cleanup-dirsync",
            ]
            .into_iter()
            .enumerate()
            {
                let g = i as u64 + 3;
                let next_slot = make_slot(g);
                let next_grant = make_grant(g);
                if i == 0 {
                    let journal = crate::WsfrAdmissionJournal1005::prepare_or_reopen(
                        &next_slot,
                        source,
                        enrollment.commitment(),
                        next_grant,
                        &reader,
                        &generation,
                    )
                    .unwrap();
                    journal.reserve_exact1005(&reader, &generation).unwrap();
                    drop(journal);
                    assert!(
                        collect(&target_slot, target_grant).is_err(),
                        "pending current must retain historical evidence"
                    );
                    assert!(proof_path(&target).exists());
                }
                let next = register(&next_slot, next_grant);
                let current = next.permit.as_ref().unwrap().reservation1008.unwrap();
                assert_eq!(current.generation, g);
                if i == 0 {
                    assert!(
                        remote[0]
                            .observe_gc_absence1009(&target, &current, &authority_signer)
                            .is_ok()
                    );
                    assert!(
                        remote[1]
                            .observe_gc_absence1009(&target, &current, &authority_signer)
                            .is_err()
                    );
                    assert!(
                        collect(&target_slot, target_grant).is_err(),
                        "partial cohort with fully signed receipts must deny GC"
                    );
                    assert!(proof_path(&target).exists());
                    fs::remove_file(receipt_path(&target_slot, 1)).unwrap();
                    WsfrReadSession983::resume_release1006(
                        &witnesses,
                        &enrollment,
                        source,
                        target_grant,
                        &reader,
                        &target_slot,
                        &generation,
                    )
                    .unwrap();
                    // Missing and corrupt actual Release receipts must deny before deletion.
                    let path = receipt_path(&target_slot, 1);
                    let old = fs::read(&path).unwrap();
                    fs::remove_file(&path).unwrap();
                    assert!(collect(&target_slot, target_grant).is_err());
                    let mut corrupt = old.clone();
                    *corrupt.last_mut().unwrap() ^= 1;
                    fs::write(&path, corrupt).unwrap();
                    assert!(collect(&target_slot, target_grant).is_err());
                    fs::write(&path, &old).unwrap();
                    // Even signed forged Release receipts for a still-active grant
                    // cannot bypass an independently committed absence proof.
                    let forged = SignedWsfrTransition982::sign_with_reservation1008(
                        source,
                        WsfrTransitionKind982::Release(WsfrReader982 {
                            reader_key: first_cert.principal,
                            generation: 1,
                            intent_id: grant1,
                        }),
                        &reader,
                        first_cert,
                    )
                    .unwrap();
                    fs::write(
                        slot1.join("release.cw98"),
                        encode_wsfr_operation982(&forged),
                    )
                    .unwrap();
                    for j in 0..2 {
                        let state = snapshot(j).0;
                        let receipt = state
                            .receipt(&witness_keys[j], sha256(&encode_wsfr_operation982(&forged)));
                        fs::write(receipt_path(&slot1, j), encode_wsfr_receipt982(&receipt))
                            .unwrap();
                    }
                    assert!(collect(&slot1, grant1).is_err());
                    assert!(proof_path(&first_cert).exists());
                    fs::remove_file(slot1.join("release.cw98")).unwrap();
                    for j in 0..2 {
                        fs::remove_file(receipt_path(&slot1, j)).unwrap();
                    }
                    let fork = current.signed_fork1008(
                        [0x91; 32],
                        current.predecessor_head,
                        &authority_signer,
                    );
                    assert!(
                        remote[0]
                            .observe_gc_absence1009(&target, &fork, &authority_signer)
                            .is_err()
                    );
                    assert!(
                        remote[0]
                            .observe_gc_absence1009(&target, &current, &key(99))
                            .is_err()
                    );
                    let proof = remote[0]
                        .observe_gc_absence1009(&target, &current, &authority_signer)
                        .unwrap();
                    let nonce: [u8; 32] = proof[4..36].try_into().unwrap();
                    let mut other_nonce = nonce;
                    other_nonce[0] ^= 1;
                    assert!(
                        remote[0]
                            .verify_gc_observation1009(
                                &proof,
                                &target,
                                &current,
                                generation_key,
                                other_nonce
                            )
                            .is_err()
                    );
                    assert!(
                        remote[1]
                            .verify_gc_observation1009(
                                &proof,
                                &target,
                                &current,
                                generation_key,
                                nonce
                            )
                            .is_err()
                    );
                    let mut corrupt = proof.clone();
                    *corrupt.last_mut().unwrap() ^= 1;
                    assert!(
                        remote[0]
                            .verify_gc_observation1009(
                                &corrupt,
                                &target,
                                &current,
                                generation_key,
                                nonce
                            )
                            .is_err()
                    );
                    // Old exact authority image with current g2 must not authorize GC.
                    ga.kill9();
                    fs::write(&head_path, target.encode()).unwrap();
                    ga = spawn(generation_role, addrs[2], 0, "none", 101);
                    assert!(collect(&target_slot, target_grant).is_err());
                    ga.kill9();
                    fs::write(&head_path, current.encode()).unwrap();
                    ga = spawn(generation_role, addrs[2], 0, "none", 102);
                    assert!(proof_path(&target).exists());
                }
                let before = [snapshot(0).2.sequence, snapshot(1).2.sequence];
                assert_eq!(count_evidence(), 3);
                ga.kill9();
                ga = spawn(generation_role, addrs[2], 0, hook, 200 + i);
                assert!(
                    collect(&target_slot, target_grant).is_err(),
                    "SIGKILL must lose response"
                );
                ga.signal9();
                assert_eq!(proof_path(&target).exists(), i < 4);
                assert_eq!(
                    head_path.with_extension("gc1009").exists(),
                    (2..6).contains(&i)
                );
                assert_eq!(head_path.with_extension("gc1009-pending").exists(), i < 2);
                assert!(proof_path(&first_cert).exists() && proof_path(&current).exists());
                ga = spawn(generation_role, addrs[2], 0, "none", 300 + i);
                if i == 2 {
                    let path = head_path.with_extension("gc1009");
                    let old = fs::read(&path).unwrap();
                    let mut corrupt = old.clone();
                    *corrupt.last_mut().unwrap() ^= 1;
                    fs::write(&path, corrupt).unwrap();
                    assert!(collect(&target_slot, target_grant).is_err());
                    assert!(proof_path(&target).exists());
                    fs::write(&path, old).unwrap();
                }
                collect(&target_slot, target_grant).unwrap();
                collect(&target_slot, target_grant).unwrap(); // fresh idempotent lost-response retry
                assert!(!proof_path(&target).exists());
                assert!(!head_path.with_extension("gc1009").exists());
                assert!(!head_path.with_extension("gc1009-pending").exists());
                assert_eq!(count_evidence(), 2);
                if i == 0 {
                    // A rolled-back authority whose old current proof has been
                    // collected must not recreate it from authentic old WGT8.
                    ga.kill9();
                    fs::write(&head_path, target.encode()).unwrap();
                    ga = spawn(generation_role, addrs[2], 0, "none", 401);
                    let mut wire = TcpStream::connect(addrs[2]).unwrap();
                    wire.set_read_timeout(Some(Duration::from_secs(12)))
                        .unwrap();
                    wire.write_all(&fs::read(target_slot.join("finalize.wgt0")).unwrap())
                        .unwrap();
                    wire.shutdown(std::net::Shutdown::Write).unwrap();
                    let mut reply = Vec::new();
                    let _ = wire.read_to_end(&mut reply);
                    assert!(reply.is_empty());
                    assert!(!proof_path(&target).exists());
                    assert!(
                        generation
                            .reserve999(
                                source,
                                enrollment.commitment(),
                                [0x99; 32],
                                [0x98; 32],
                                target.generation + 1,
                                target.head,
                                &reader
                            )
                            .is_err()
                    );
                    ga.kill9();
                    fs::write(&head_path, current.encode()).unwrap();
                    // Immutable roster makes omission of GC anchor config fail
                    // closed rather than falling back to unguarded finalization.
                    ga = spawn("generation", addrs[2], 0, "none", 402);
                    assert!(
                        generation
                            .read_head999(source, enrollment.commitment(), &reader)
                            .is_err()
                    );
                    ga.kill9();
                    ga = spawn(generation_role, addrs[2], 0, "none", 403);
                    assert_eq!(
                        generation
                            .read_head999(source, enrollment.commitment(), &reader)
                            .unwrap(),
                        Some(current)
                    );
                    eprintln!(
                        "CONT1009 partial cohort, signed fake receipt, stale fork, replay, rollback refinalization and omitted GC config denied"
                    );
                }
                assert_eq!([snapshot(0).2.sequence, snapshot(1).2.sequence], before);
                next.release_after_publication().unwrap();
                target_slot = next_slot;
                target_grant = next_grant;
                target = current;
                assert!(
                    collect(&target_slot, target_grant).is_err(),
                    "current finalization retained after Release"
                );
                eprintln!(
                    "CONT1009 authority GC SIGKILL {}/8 {hook}: exact retry, 2 retained proofs, g1 live",
                    i + 1
                );
            }
            // Lost-response retry is still valid after multiple later generations.
            collect(&root.join("gc-owner-2"), make_grant(2)).unwrap();
            assert_eq!(count_evidence(), 2);
            // Active older grant still reopens after real removal of all intermediate files.
            fs::remove_file(slot1.join("finalize.wgf0")).unwrap();
            let (first, done) = WsfrReadSession983::register_journaled1005(
                &witnesses,
                &enrollment,
                source,
                grant1,
                reader.clone(),
                &slot1,
                &generation,
            )
            .unwrap();
            assert_eq!(done, first_done);
            assert_eq!(fs::read(slot1.join("finalize.wgf0")).unwrap(), original_ack);
            first.release_after_publication().unwrap();
            collect(&slot1, grant1).unwrap();
            assert_eq!(count_evidence(), 1);
            assert!(proof_path(&target).exists());
            // Current evidence retained after release remains usable for successor CAS.
            let new_slot = make_slot(11);
            let new_grant = make_grant(11);
            let successor = register(&new_slot, new_grant);
            assert_eq!(
                successor
                    .permit
                    .as_ref()
                    .unwrap()
                    .reservation1008
                    .unwrap()
                    .generation,
                11
            );
            collect(&target_slot, target_grant).unwrap();
            assert_eq!(count_evidence(), 1);
            successor.release_after_publication().unwrap();
            for j in 0..2 {
                let (local, anchored, _) = snapshot(j);
                assert_eq!(local, anchored);
                assert_eq!(local.live_count(), 0);
            }
            eprintln!(
                "CONT1009 GC actual authority process: eight boundaries, 11 generations, lost active ACK, exact current retention, no prepare tombstones"
            );
            a.kill9();
            b.kill9();
            ga.kill9();
            stop.store(true, Ordering::Release);
            for addr in wa_addrs.into_iter().chain(ws_addrs) {
                let _ = TcpStream::connect(addr);
            }
            for worker in anchor_threads {
                worker.join().unwrap();
            }
            fs::remove_dir_all(root).unwrap();
            return;
        }
        if long_active {
            let (first, first_done) = WsfrReadSession983::register_journaled1005(
                &witnesses,
                &enrollment,
                source,
                grant1,
                reader.clone(),
                &slot1,
                &generation,
            )
            .unwrap();
            let first_cert = first.permit.as_ref().unwrap().reservation1008.unwrap();
            let original_ack = fs::read(slot1.join("finalize.wgf0")).unwrap();
            drop(first);
            let (first_state, _, first_head) = snapshot(0);
            let old_witness_image = first_head.signed_image.clone();
            let gc_history = root.join("generation");
            let count_evidence =
                || {
                    fs::read_dir(&gc_history)
                        .unwrap()
                        .filter(|e| {
                            e.as_ref().unwrap().path().extension().is_some_and(|ext| {
                                ext.to_string_lossy().starts_with("finalized1000-")
                            })
                        })
                        .count()
                };
            let collect = |slot: &Path, grant: [u8; 32]| {
                WsfrReadSession983::collect_released_evidence1009(
                    &witnesses,
                    &enrollment,
                    source,
                    grant,
                    &reader,
                    slot,
                    &generation,
                )
            };
            let mut prior_released: Option<(PathBuf, [u8; 32])> = None;
            let first_size = first_head.signed_image.len()
                - 32 * first_state.history1010.count().count_ones() as usize;
            let mut previous = first_cert;
            let mut intermediate = None;
            for g in 2..=65_u64 {
                let mut grant = [0x5a; 32];
                grant[..8].copy_from_slice(&g.to_le_bytes());
                let slot = root.join(format!("long-owner-{g}"));
                fs::create_dir(&slot).unwrap();
                let (owner, _) = WsfrReadSession983::register_journaled1005(
                    &witnesses,
                    &enrollment,
                    source,
                    grant,
                    reader.clone(),
                    &slot,
                    &generation,
                )
                .unwrap();
                let cert = owner.permit.as_ref().unwrap().reservation1008.unwrap();
                assert_eq!((cert.generation, cert.predecessor_head), (g, previous.head));
                if g == 2 {
                    intermediate = Some(cert);
                }
                previous = cert;
                if gc_mode {
                    if let Some((prior_slot, prior_grant)) = prior_released.take() {
                        collect(&prior_slot, prior_grant).unwrap();
                        if g == 3 || g == 65 {
                            collect(&prior_slot, prior_grant).unwrap();
                        }
                    }
                    assert_eq!(count_evidence(), 2);
                }
                owner.release_after_publication().unwrap();
                if gc_mode {
                    prior_released = Some((slot, grant));
                }
                for i in 0..2 {
                    let (local, anchored, head) = snapshot(i);
                    assert_eq!(local, anchored);
                    assert_eq!(local.live_count(), 1);
                    assert!(
                        local.intents[&reader.verifying_key().to_bytes()].matches_live1008(
                            WsfrReader982 {
                                generation: 1,
                                reader_key: reader.verifying_key().to_bytes(),
                                intent_id: grant1,
                            },
                            first_cert.head
                        )
                    );
                    assert_eq!(
                        head.signed_image.len(),
                        first_size + 72 + 32 * local.history1010.count().count_ones() as usize
                    );
                }
                if g % 16 == 0 || g == 65 {
                    eprintln!("CONT1010 owner generations {g}/65, g1 live, GC={gc_mode}");
                }
            }
            // Active owner recovery must not traverse old finalization files.
            let intermediate = intermediate.unwrap();
            let history_dir = root.join("generation");
            let extension = format!(
                "finalized1000-{}",
                intermediate
                    .head
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect::<String>()
            );
            let path = fs::read_dir(&history_dir)
                .unwrap()
                .map(|entry| entry.unwrap().path())
                .find(|path| {
                    path.extension()
                        .is_some_and(|ext| ext == extension.as_str())
                });
            let hidden = if gc_mode {
                assert!(path.is_none(), "released intermediate proof not collected");
                assert_eq!(count_evidence(), 2);
                // Independent serializer retained its checkpoint history even
                // though generation authority's intermediate WGF8 is gone.
                a.kill9();
                let mut registry =
                    WitnessReaderRegistry982::open(root.join("witness-0"), witness_keys[0].clone())
                        .unwrap();
                let current = remote[0]
                    .read_committed_head993(source, &witness_keys[0])
                    .unwrap();
                let local_path = registry.path(source);
                fs::write(&local_path, &old_witness_image).unwrap();
                File::open(&local_path).unwrap().sync_all().unwrap();
                assert!(registry.recover_anchored993(source, &remote[0]).unwrap());
                assert_eq!(fs::read(&local_path).unwrap(), current.signed_image);
                assert!(!registry.recover_anchored993(source, &remote[0]).unwrap());
                drop(registry);
                a = spawn("0", addrs[0], 0, "none", 65);
                eprintln!(
                    "CONT1010 g1 checkpoint recovered across 128 independently committed transitions after authority GC"
                );
                None
            } else {
                let path = path.unwrap();
                let hidden = path.with_extension("test-hidden-evidence");
                fs::rename(&path, &hidden).unwrap();
                Some((path, hidden))
            };
            fs::remove_file(slot1.join("finalize.wgf0")).unwrap();
            let before = [snapshot(0).2.sequence, snapshot(1).2.sequence];
            let (reopened, done) = WsfrReadSession983::register_journaled1005(
                &witnesses,
                &enrollment,
                source,
                grant1,
                reader.clone(),
                &slot1,
                &generation,
            )
            .unwrap();
            assert_eq!(done, first_done);
            assert_eq!(fs::read(slot1.join("finalize.wgf0")).unwrap(), original_ack);
            assert_eq!(
                generation
                    .read_head999(source, enrollment.commitment(), &reader)
                    .unwrap(),
                Some(previous)
            );
            assert_eq!([snapshot(0).2.sequence, snapshot(1).2.sequence], before);
            if let Some((path, hidden)) = hidden {
                fs::rename(&hidden, &path).unwrap();
            }
            reopened.release_after_publication().unwrap();
            if gc_mode {
                collect(&slot1, grant1).unwrap();
                collect(&slot1, grant1).unwrap();
                assert_eq!(count_evidence(), 1);
                assert!(!fs::read_dir(&gc_history).unwrap().any(|entry| {
                    entry
                        .unwrap()
                        .path()
                        .extension()
                        .is_some_and(|ext| ext == "gc1009" || ext == "gc1009-pending")
                }));
            }
            for i in 0..2 {
                let (local, anchored, head) = snapshot(i);
                assert_eq!(local, anchored);
                assert_eq!((local.live_count(), head.sequence), (0, before[i] + 1));
            }
            eprintln!(
                "CONT1008 65 actual finalized owner generations: g1 reopened with lost ACK, missing intermediate evidence, no sequence changes; exact Release, bounded active state"
            );
            a.kill9();
            b.kill9();
            ga.kill9();
            stop.store(true, Ordering::Release);
            for addr in wa_addrs.into_iter().chain(ws_addrs) {
                let _ = TcpStream::connect(addr);
            }
            for worker in anchor_threads {
                worker.join().unwrap();
            }
            fs::remove_dir_all(root).unwrap();
            return;
        }
        if client_matrix {
            let (survivor, _) = WsfrReadSession983::register_journaled1005(
                &witnesses,
                &enrollment,
                source,
                grant1,
                reader.clone(),
                &slot1,
                &generation,
            )
            .unwrap();
            let survivor_head = survivor
                .permit
                .as_ref()
                .unwrap()
                .reservation1008
                .unwrap()
                .head;
            let receipt_name = format!(
                "release-{}.receipt",
                witnesses[0]
                    .pinned_signer
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect::<String>()
            );
            let addr_string = addrs
                .iter()
                .map(|addr| addr.to_string())
                .collect::<Vec<_>>()
                .join(",");
            for (record_index, name) in [
                "finalize.wgt0",
                "finalize.wgf0",
                "release.cw98",
                receipt_name.as_str(),
            ]
            .into_iter()
            .enumerate()
            {
                for (step_index, step) in ["write", "sync", "rename", "dirsync"]
                    .into_iter()
                    .enumerate()
                {
                    let index = record_index * 4 + step_index;
                    let grant_byte = 230 + index as u8;
                    let grant = [grant_byte; 32];
                    let slot = root.join(format!("owner-crash-{index}"));
                    fs::create_dir(&slot).unwrap();
                    File::open(&root).unwrap().sync_all().unwrap();
                    let before = [snapshot(0).2.sequence, snapshot(1).2.sequence];
                    let output = Command::new(std::env::current_exe().unwrap())
                        .args([
                            "--exact",
                            "wsfr982::tests::cont1007_owner_process_child",
                            "--nocapture",
                        ])
                        .env("CFMD_CONT1007_OWNER_SLOT", &slot)
                        .env("CFMD_CONT1007_OWNER_ADDRS", &addr_string)
                        .env("CFMD_CONT1007_OWNER_GRANT", grant_byte.to_string())
                        .env(
                            "CFMD_CONT1007_OWNER_RELEASE",
                            if record_index < 2 { "no" } else { "yes" },
                        )
                        .env("CFMD_CONT1005_JOURNAL_SIGKILL", format!("{name}-{step}"))
                        .output()
                        .unwrap();
                    assert_eq!(
                        output.status.signal(),
                        Some(9),
                        "{name}-{step}: {} {}",
                        String::from_utf8_lossy(&output.stdout),
                        String::from_utf8_lossy(&output.stderr)
                    );
                    let published = step_index >= 2;
                    assert_eq!(slot.join(name).exists(), published);
                    let state_a = snapshot(0);
                    let state_b = snapshot(1);
                    assert_eq!(state_a.0, state_a.1);
                    assert_eq!(state_b.0, state_b.1);
                    assert_eq!(
                        (state_a.2.sequence, state_b.2.sequence),
                        (before[0] + 1 + u64::from(record_index == 3), before[1] + 1)
                    );
                    assert_eq!(
                        (state_a.0.live_count(), state_b.0.live_count()),
                        (if record_index == 3 { 1 } else { 2 }, 2)
                    );
                    let reopen = || {
                        WsfrReadSession983::register_journaled1005(
                            &witnesses,
                            &enrollment,
                            source,
                            grant,
                            reader.clone(),
                            &slot,
                            &generation,
                        )
                    };
                    let resume = || {
                        WsfrReadSession983::resume_release1006(
                            &witnesses,
                            &enrollment,
                            source,
                            grant,
                            &reader,
                            &slot,
                            &generation,
                        )
                    };
                    if record_index < 2 || (record_index == 2 && !published) {
                        assert!(
                            resume().is_err(),
                            "unpublished Release intent must not be invented"
                        );
                        let (owner, _) = reopen().unwrap();
                        assert!(!slot.join("release.cw98").exists());
                        // Explicit test-side publication authorization, not an
                        // inference made by crash recovery.
                        owner.release_after_publication().unwrap();
                    } else {
                        assert!(
                            reopen().is_err(),
                            "durable Release slot must not admit owner"
                        );
                        ga.kill9();
                        if record_index == 3 && published {
                            a.kill9();
                        }
                        resume().unwrap();
                        if record_index == 3 && published {
                            a = spawn("0", addrs[0], 0, "none", 100 + index);
                        }
                        ga = spawn("generation", addrs[2], 0, "none", 100 + index);
                    }
                    for i in 0..2 {
                        let (local, anchored, head) = snapshot(i);
                        assert_eq!(local, anchored);
                        assert_eq!((local.live_count(), head.sequence), (1, before[i] + 2));
                        assert!(
                            local.intents[&reader.verifying_key().to_bytes()].matches_live1008(
                                WsfrReader982 {
                                    intent_id: grant1,
                                    reader_key: reader.verifying_key().to_bytes(),
                                    generation: 1,
                                },
                                survivor_head
                            )
                        );
                    }
                    eprintln!(
                        "CONT1007 owner SIGKILL {name}-{step}: signal=9, published={published}, exact recovery, survivor g1 live"
                    );
                }
            }
            survivor.release_after_publication().unwrap();
            for i in 0..2 {
                assert_eq!(snapshot(i).0.live_count(), 0);
            }
            a.kill9();
            b.kill9();
            ga.kill9();
            stop.store(true, Ordering::Release);
            for addr in wa_addrs.into_iter().chain(ws_addrs) {
                let _ = TcpStream::connect(addr);
            }
            for worker in anchor_threads {
                worker.join().unwrap();
            }
            fs::remove_dir_all(root).unwrap();
            return;
        }
        assert!(
            WsfrReadSession983::register_journaled1005(
                &witnesses,
                &enrollment,
                source,
                grant1,
                reader.clone(),
                &slot1,
                &generation
            )
            .is_err()
        );
        a.signal9();
        ga.kill9();
        let request = fs::read(slot1.join("request.wgj1")).unwrap();
        assert!(!slot1.join("finalize.wgt0").exists());
        let (local, anchored, head) = snapshot(0);
        assert_eq!(
            (local.live_count(), anchored.live_count(), head.sequence),
            (0, 1, 2)
        );
        assert_eq!(snapshot(1).1.live_count(), 0);
        eprintln!(
            "CONT1006 WGC1: witness=SIGKILL(9), generation=SIGKILL(9), local=0 remote=1 seq=2; other witness=0"
        );
        ga = spawn("generation", addrs[2], 0, "none", 1);
        let reserved = generation
            .read_head999(source, enrollment.commitment(), &reader)
            .unwrap()
            .unwrap();
        assert_eq!(reserved.grant_id, grant1);
        assert!(
            generation
                .reserve999(
                    source,
                    enrollment.commitment(),
                    grant2,
                    [223; 32],
                    2,
                    reserved.head,
                    &reader
                )
                .is_err()
        );
        a = spawn("0", addrs[0], 0, "none", 1);
        let (first, done) = WsfrReadSession983::register_journaled1005(
            &witnesses,
            &enrollment,
            source,
            grant1,
            reader.clone(),
            &slot1,
            &generation,
        )
        .unwrap();
        assert_eq!(done.reservation_head, reserved.head);
        assert_eq!(fs::read(slot1.join("request.wgj1")).unwrap(), request);
        assert!(slot1.join("finalize.wgf0").exists());
        for i in 0..2 {
            let (local, anchored, head) = snapshot(i);
            assert_eq!(local, anchored);
            assert_eq!((local.live_count(), head.sequence), (1, 2));
        }
        eprintln!("CONT1006 cold replay: exact WGA9/WGF0; both WS93 seq=2, local and remote equal");
        drop(first);
        let pending_journal = crate::WsfrAdmissionJournal1005::prepare_or_reopen(
            &slot2,
            source,
            enrollment.commitment(),
            grant2,
            &reader,
            &generation,
        )
        .unwrap();
        let pending_successor = pending_journal
            .reserve_exact1005(&reader, &generation)
            .unwrap();
        assert_eq!(pending_successor.generation, 2);
        drop(pending_journal);
        assert!(
            WsfrReadSession983::register_journaled1005(
                &witnesses,
                &enrollment,
                source,
                grant1,
                reader.clone(),
                &slot1,
                &generation
            )
            .is_err(),
            "successor pending above witness high-water denies historical recovery"
        );
        let (second, _) = WsfrReadSession983::register_journaled1005(
            &witnesses,
            &enrollment,
            source,
            grant2,
            reader.clone(),
            &slot2,
            &generation,
        )
        .unwrap();
        let old_frame = fs::read(slot1.join("finalize.wgt0")).unwrap();
        let old_ack = fs::read(slot1.join("finalize.wgf0")).unwrap();
        let successor = generation
            .read_head999(source, enrollment.commitment(), &reader)
            .unwrap()
            .unwrap();
        assert_eq!(successor.generation, 2);
        let history_dir = root.join("generation");
        let current_path = fs::read_dir(&history_dir)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .find(|path| {
                path.file_name()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with(".cfmd-generation999-")
                    && path.extension().is_none()
            })
            .unwrap();
        let old_path = fs::read_dir(&history_dir)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .find(|path| {
                path.extension().is_some_and(|ext| {
                    ext == format!(
                        "finalized1000-{}",
                        reserved
                            .head
                            .iter()
                            .map(|b| format!("{b:02x}"))
                            .collect::<String>()
                    )
                    .as_str()
                })
            })
            .unwrap();
        let retained_history = fs::read(&old_path).unwrap();
        // Both certificates carry valid signatures from the real provisioned key.
        // Identical logical grant/generation, different WGA9 nonce and head.
        let fork = successor.signed_fork1008([0xac; 32], successor.predecessor_head, &key(210));
        let fork_target = reserved.signed_fork1008([0xad; 32], [0; 32], &key(210));
        let operation_for = |cert: crate::WsfrGenerationReservation999| {
            SignedWsfrTransition982::sign_with_reservation1008(
                source,
                WsfrTransitionKind982::Register(WsfrReader982 {
                    intent_id: cert.grant_id,
                    reader_key: cert.principal,
                    generation: cert.generation,
                }),
                &reader,
                cert,
            )
            .unwrap()
        };
        let genuine_register = operation_for(reserved);
        let fork_register = operation_for(fork);
        let fork_target_register = operation_for(fork_target);
        for i in 0..2 {
            let before = snapshot(i);
            assert!(
                clients[i]
                    .wsfr982_transition_reserved1001(
                        &fork_register,
                        &fork,
                        generation_key,
                        enrollment.commitment(),
                        witnesses[i].pinned_signer
                    )
                    .is_err()
            );
            assert!(
                clients[i]
                    .wsfr_live_grant1007(
                        &genuine_register,
                        &fork,
                        &reader,
                        witnesses[i].pinned_signer
                    )
                    .is_err()
            );
            assert!(
                clients[i]
                    .wsfr_live_grant1007(
                        &fork_target_register,
                        &successor,
                        &reader,
                        witnesses[i].pinned_signer
                    )
                    .is_err()
            );
            let fork_release = SignedWsfrTransition982::sign_with_reservation1008(
                source,
                WsfrTransitionKind982::Release(WsfrReader982 {
                    intent_id: fork_target.grant_id,
                    reader_key: fork_target.principal,
                    generation: fork_target.generation,
                }),
                &reader,
                fork_target,
            )
            .unwrap();
            assert!(
                clients[i]
                    .wsfr982_transition(&fork_release, witnesses[i].pinned_signer)
                    .is_err()
            );
            // Bypass witness ingress with a genuinely witness-signed forged image.
            // The independent serializer must reject the same-generation fork.
            let mut forged_state = before.0.clone();
            forged_state
                .intents
                .get_mut(&fork.principal)
                .unwrap()
                .head1008 = fork.head;
            let mut forged_image = forged_state.encode();
            forged_image.extend_from_slice(&witness_keys[i].sign(&forged_image).to_bytes());
            assert!(
                remote[i]
                    .commit_before_publish992(&fork_register, &forged_image)
                    .is_err()
            );
            // A newly signed next generation on the wrong predecessor also fails
            // even if the witness and reader deliberately submit it together.
            let mut next = successor;
            next.generation += 1;
            next.grant_id = [0xae; 32];
            let wrong_next = next.signed_fork1008([0xaf; 32], fork.head, &key(210));
            let wrong_op = operation_for(wrong_next);
            assert!(
                clients[i]
                    .wsfr982_transition_reserved1001(
                        &wrong_op,
                        &wrong_next,
                        generation_key,
                        enrollment.commitment(),
                        witnesses[i].pinned_signer
                    )
                    .is_err()
            );
            assert!(
                remote[i]
                    .commit_before_publish992(&wrong_op, &forged_image)
                    .is_err()
            );
            assert_eq!(snapshot(i).2.sequence, before.2.sequence);
        }
        // The authority is cold restarted at a same-generation/grant fork.
        // WGQ8 can honestly attest that current cert, but WS08 must deny it.
        ga.kill9();
        let saved_current = fs::read(&current_path).unwrap();
        fs::write(&current_path, fork.encode()).unwrap();
        ga = spawn("generation", addrs[2], 0, "none", 20);
        assert!(
            WsfrReadSession983::register_journaled1005(
                &witnesses,
                &enrollment,
                source,
                grant1,
                reader.clone(),
                &slot1,
                &generation
            )
            .is_err()
        );
        ga.kill9();
        fs::write(&current_path, &saved_current).unwrap();
        ga = spawn("generation", addrs[2], 0, "none", 21);
        eprintln!(
            "CONT1008 signed same-grant current/target nonce forks, predecessor fork, direct WS08 forged image and cold same-generation authority rollback denied"
        );
        let reopened = || {
            WsfrReadSession983::register_journaled1005(
                &witnesses,
                &enrollment,
                source,
                grant1,
                reader.clone(),
                &slot1,
                &generation,
            )
        };
        // A valid signature is insufficient if the chain's evidence is absent or corrupt.
        fs::remove_file(&old_path).unwrap();
        assert!(reopened().is_err());
        let mut corrupt = retained_history.clone();
        *corrupt.last_mut().unwrap() ^= 1;
        fs::write(&old_path, corrupt).unwrap();
        assert!(reopened().is_err());
        fs::write(&old_path, retained_history).unwrap();
        // Simulated rollback of the generation authority alone: WGQ7 is fresh,
        // but WGL7 must reject the older high-water at the independent witness.
        ga.kill9();
        let saved_current = fs::read(&current_path).unwrap();
        fs::write(&current_path, reserved.encode()).unwrap();
        ga = spawn("generation", addrs[2], 0, "none", 10);
        assert!(reopened().is_err());
        ga.kill9();
        fs::write(&current_path, &saved_current).unwrap();
        ga = spawn("generation", addrs[2], 0, "none", 11);
        // A lost local WGF0 after g2 was issued does not require another WGR9.
        fs::remove_file(slot1.join("finalize.wgf0")).unwrap();
        let (first, historical) = reopened().unwrap();
        assert_eq!(historical, done);
        assert_eq!(fs::read(slot1.join("finalize.wgt0")).unwrap(), old_frame);
        assert_eq!(fs::read(slot1.join("finalize.wgf0")).unwrap(), old_ack);
        assert_eq!(
            generation
                .read_head999(source, enrollment.commitment(), &reader)
                .unwrap()
                .unwrap(),
            successor
        );
        for i in 0..2 {
            let (local, anchored, head) = snapshot(i);
            assert_eq!(local, anchored);
            assert_eq!((local.live_count(), head.sequence), (2, 3));
        }
        let original_register = decode_wsfr_operation982(&old_frame[376..961]).unwrap();
        let image_path = {
            let registry =
                WitnessReaderRegistry982::open(root.join("witness-1"), witness_keys[1].clone())
                    .unwrap();
            registry.path(source)
        };
        let old_image = fs::read(&image_path).unwrap();
        let proxy = TcpListener::bind("127.0.0.1:0").unwrap();
        let proxy_client = crate::TcpExternalFreshnessAuthority::new(
            proxy.local_addr().unwrap(),
            timeout,
            timeout,
        );
        let real = addrs[1];
        let proxy_worker = thread::spawn(move || {
            let (mut first, _) = proxy.accept().unwrap();
            first.set_read_timeout(Some(timeout)).unwrap();
            let mut request = vec![0; 4 + 1057];
            first.read_exact(&mut request).unwrap();
            let mut upstream = TcpStream::connect(real).unwrap();
            upstream.set_read_timeout(Some(timeout)).unwrap();
            upstream.write_all(&request).unwrap();
            let mut reply = vec![0; 4 + 245 + 64];
            upstream.read_exact(&mut reply).unwrap();
            first.write_all(&reply).unwrap();
            drop(first);
            let (mut second, _) = proxy.accept().unwrap();
            second.set_read_timeout(Some(timeout)).unwrap();
            second.read_exact(&mut request).unwrap();
            second.write_all(&reply).unwrap();
        });
        proxy_client
            .wsfr_live_grant1007(
                &original_register,
                &successor,
                &reader,
                witnesses[1].pinned_signer,
            )
            .unwrap();
        assert!(
            proxy_client
                .wsfr_live_grant1007(
                    &original_register,
                    &successor,
                    &reader,
                    witnesses[1].pinned_signer
                )
                .is_err()
        );
        proxy_worker.join().unwrap();
        eprintln!(
            "CONT1008 active: g1 reopened after g2 and authority cold restart; pending successor, missing/corrupt target evidence, rolled-back authority, replayed WGL8 denied; exact WGF8 restored; WS08 sequences unchanged"
        );
        assert!(
            WsfrReadSession983::resume_release1006(
                &witnesses,
                &enrollment,
                source,
                grant2,
                &reader,
                &slot2,
                &generation
            )
            .is_err()
        );
        b.kill9();
        b = spawn("1", addrs[1], 1, "release", 1);
        assert!(first.release_after_publication().is_err());
        b.signal9();
        ga.kill9();
        a.kill9();
        let operation =
            decode_wsfr_operation982(&fs::read(slot1.join("release.cw98")).unwrap()).unwrap();
        let receipt_path = |i: usize| {
            slot1.join(format!(
                "release-{}.receipt",
                witnesses[i]
                    .pinned_signer
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect::<String>()
            ))
        };
        assert!(receipt_path(0).exists());
        assert!(!receipt_path(1).exists());
        let (local, anchored, head) = snapshot(1);
        assert_eq!(
            (local.live_count(), anchored.live_count(), head.sequence),
            (2, 1, 4)
        );
        assert_eq!(head.operation_bytes, encode_wsfr_operation982(&operation));
        assert_eq!(snapshot(0).0.live_count(), 1);
        eprintln!(
            "CONT1006 Release: A receipt durable; B=SIGKILL(9) after WS93 seq=4, local=2 remote=1; generation and A offline"
        );
        b = spawn("1", addrs[1], 1, "none", 2);
        WsfrReadSession983::resume_release1006(
            &witnesses,
            &enrollment,
            source,
            grant1,
            &reader,
            &slot1,
            &generation,
        )
        .unwrap();
        assert!(receipt_path(1).exists());
        let (local, anchored, head) = snapshot(1);
        assert_eq!(local, anchored);
        assert_eq!(head.sequence, 4);
        assert_eq!(local.live_count(), 1);
        assert_eq!(
            local.intents[&reader.verifying_key().to_bytes()].generation,
            2
        );
        assert!(local.intents[&reader.verifying_key().to_bytes()].active);
        let admission_frame = fs::read(slot1.join("finalize.wgt0")).unwrap();
        let register = decode_wsfr_operation982(&admission_frame[376..961]).unwrap();
        let admission = admission_frame[962..]
            .chunks_exact(245)
            .find_map(|bytes| decode_wsfr_receipt982(bytes, witnesses[1].pinned_signer).ok())
            .unwrap();
        assert!(
            clients[1]
                .wsfr_live_grant1007(&register, &successor, &reader, witnesses[1].pinned_signer)
                .is_err()
        );
        let current_image = fs::read(&image_path).unwrap();
        b.kill9();
        fs::write(&image_path, &old_image).unwrap();
        b = spawn("1", addrs[1], 1, "none", 10);
        let stale = snapshot(1);
        assert_eq!((stale.0.live_count(), stale.1.live_count()), (2, 1));
        assert!(
            clients[1]
                .wsfr_live_grant1007(&register, &successor, &reader, witnesses[1].pinned_signer)
                .is_err(),
            "same generation and active local grant cannot bypass divergent WS93"
        );
        b.kill9();
        fs::write(&image_path, current_image).unwrap();
        b = spawn("1", addrs[1], 1, "none", 11);
        assert_eq!(snapshot(1).2.sequence, 4);
        eprintln!(
            "CONT1007 WGL7: released grant and stale local live image with same high-water denied against independent WS93"
        );
        assert!(
            clients[1]
                .wsfr982_transition(&operation, witnesses[1].pinned_signer)
                .is_err()
        );
        let replay = clients[1]
            .wsfr_release_with_admission1006(
                &operation,
                &register,
                &admission,
                witnesses[1].pinned_signer,
            )
            .unwrap();
        assert_eq!(replay.live_intents, 1);
        assert_eq!(snapshot(1).2.sequence, 4);
        let wrong = signed(
            source,
            WsfrTransitionKind982::Release(WsfrReader982 {
                reader_key: reader.verifying_key().to_bytes(),
                generation: 1,
                intent_id: [224; 32],
            }),
            &reader,
        );
        assert!(
            clients[1]
                .wsfr982_transition(&wrong, witnesses[1].pinned_signer)
                .is_err()
        );
        // Simulate loss of the acknowledged local receipt, then advance the
        // witness with an independent issuer Freeze. The prior registration
        // proof and current exact anchored absence suffice without history.
        fs::remove_file(receipt_path(1)).unwrap();
        File::open(&slot1).unwrap().sync_all().unwrap();
        clients[1]
            .wsfr982_transition(
                &signed(source, WsfrTransitionKind982::Freeze, &issuer),
                witnesses[1].pinned_signer,
            )
            .unwrap();
        assert!(
            clients[1]
                .wsfr982_transition(&operation, witnesses[1].pinned_signer)
                .is_err()
        );
        WsfrReadSession983::resume_release1006(
            &witnesses,
            &enrollment,
            source,
            grant1,
            &reader,
            &slot1,
            &generation,
        )
        .unwrap();
        assert!(receipt_path(1).exists());
        assert_eq!((snapshot(1).1.live_count(), snapshot(1).2.sequence), (1, 5));
        assert!(
            clients[1]
                .wsfr_release_with_admission1006(
                    &wrong,
                    &register,
                    &admission,
                    witnesses[1].pinned_signer
                )
                .is_err()
        );
        let mut forged = admission;
        forged.signature[0] ^= 1;
        let mut raw = b"WGR8".to_vec();
        raw.extend_from_slice(&encode_wsfr_operation982(&operation));
        raw.extend_from_slice(&encode_wsfr_operation982(&register));
        raw.extend_from_slice(&encode_wsfr_receipt982(&forged));
        let mut wire = TcpStream::connect(addrs[1]).unwrap();
        wire.set_read_timeout(Some(timeout)).unwrap();
        wire.write_all(&(raw.len() as u32).to_be_bytes()).unwrap();
        wire.write_all(&raw).unwrap();
        let mut reply = [0_u8; 4];
        assert!(wire.read_exact(&mut reply).is_err());
        eprintln!(
            "CONT1006 WGR6 multi-hop: original admission receipt + current anchored absent grant proves Release after Freeze; malformed proof denied"
        );
        assert!(
            WsfrReadSession983::register_journaled1005(
                &witnesses,
                &enrollment,
                source,
                grant1,
                reader.clone(),
                &slot1,
                &generation
            )
            .is_err()
        );
        let bytes = fs::read(receipt_path(0)).unwrap();
        let mut corrupt = bytes.clone();
        *corrupt.last_mut().unwrap() ^= 1;
        fs::write(receipt_path(0), corrupt).unwrap();
        assert!(
            WsfrReadSession983::resume_release1006(
                &witnesses,
                &enrollment,
                source,
                grant1,
                &reader,
                &slot1,
                &generation
            )
            .is_err()
        );
        fs::write(receipt_path(0), bytes).unwrap();
        let ack_path = slot1.join("finalize.wgf0");
        let bytes = fs::read(&ack_path).unwrap();
        let mut corrupt = bytes.clone();
        *corrupt.last_mut().unwrap() ^= 1;
        fs::write(&ack_path, corrupt).unwrap();
        assert!(
            WsfrReadSession983::resume_release1006(
                &witnesses,
                &enrollment,
                source,
                grant1,
                &reader,
                &slot1,
                &generation
            )
            .is_err()
        );
        fs::write(ack_path, bytes).unwrap();
        a = spawn("0", addrs[0], 0, "none", 2);
        second.release_after_publication().unwrap();
        assert!(
            clients[1]
                .wsfr982_transition(&operation, witnesses[1].pinned_signer)
                .is_err()
        );
        for i in 0..2 {
            let (local, anchored, head) = snapshot(i);
            assert_eq!(local, anchored);
            assert_eq!((local.live_count(), head.sequence), (0, 5 + i as u64));
        }
        a.kill9();
        b.kill9();
        WsfrReadSession983::resume_release1006(
            &witnesses,
            &enrollment,
            source,
            grant1,
            &reader,
            &slot1,
            &generation,
        )
        .unwrap();
        eprintln!(
            "CONT1006 exact Release recovery: no allocation; g2 preserved then released; wrong grant/tampered receipt/tampered WGF0/stale remote replay denied; complete receipt journal works offline"
        );
        stop.store(true, Ordering::Release);
        for addr in wa_addrs.into_iter().chain(ws_addrs) {
            let _ = TcpStream::connect(addr);
        }
        for worker in anchor_threads {
            worker.join().unwrap();
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn cont1010_certified_multihop_exact_ancestry_and_fork_rejection() {
        use std::net::{TcpListener, TcpStream};
        use std::sync::{Arc, atomic::AtomicBool};
        use std::time::Duration;
        let issuer = key(151);
        let witness = key(152);
        let responder = key(153);
        let authority = key(154);
        let p = key(155);
        let q = key(156);
        let pin = verified_branch_issue987(&issuer, 1010, 1, 1);
        let source = pin.source();
        let enrollment = Sha256Digest([157; 32]);
        let authority_key = authority.verifying_key().to_bytes();
        let certificate = |reader: &SigningKey, id: u8| {
            crate::WsfrGenerationReservation999 {
                source,
                enrollment,
                principal: reader.verifying_key().to_bytes(),
                grant_id: [id; 32],
                issue_nonce: [0; 32],
                generation: 1,
                predecessor_head: [0; 32],
                head: [0; 32],
                authority_key,
                signature: [0; 64],
            }
            .signed_fork1008([id + 1; 32], [0; 32], &authority)
        };
        let cp = certificate(&p, 161);
        let cq = certificate(&q, 163);
        let reader = |c: crate::WsfrGenerationReservation999| WsfrReader982 {
            reader_key: c.principal,
            generation: c.generation,
            intent_id: c.grant_id,
        };
        let register = |c, k: &SigningKey| {
            SignedWsfrTransition982::sign_with_reservation1008(
                source,
                WsfrTransitionKind982::Register(reader(c)),
                k,
                c,
            )
            .unwrap()
        };
        let release = |c, k: &SigningKey| {
            SignedWsfrTransition982::sign_with_reservation1008(
                source,
                WsfrTransitionKind982::Release(reader(c)),
                k,
                c,
            )
            .unwrap()
        };
        let open = signed(source, WsfrTransitionKind982::Open, &issuer);
        let freeze = signed(source, WsfrTransitionKind982::Freeze, &issuer);
        let retire = signed(source, WsfrTransitionKind982::Retire, &issuer);
        let rp = register(cp, &p);
        let rq = register(cq, &q);
        let lp = release(cp, &p);
        let lq = release(cq, &q);
        let root = temp("cont1010-exact-ancestry");
        let start = |name: &str| {
            let remote_dir = root.join(format!("remote-{name}"));
            let local_dir = root.join(format!("local-{name}"));
            let mut registry = WitnessReaderRegistry982::open(&local_dir, witness.clone()).unwrap();
            registry
                .advance_issuer_trust986(None, 1, &[pin], &[])
                .unwrap();
            let server = crate::TcpWsfrSourceStateAnchorServer992::from_listener(
                TcpListener::bind("127.0.0.1:0").unwrap(),
                &remote_dir,
                witness.verifying_key().to_bytes(),
                responder.clone(),
            )
            .unwrap()
            .with_generation_pins1008(authority_key, vec![(source, enrollment)])
            .unwrap();
            let addr = server.local_addr().unwrap();
            let verifier = crate::TcpWsfrSourceStateAnchorVerifier992::new(
                addr,
                Duration::from_secs(3),
                witness.verifying_key().to_bytes(),
                responder.verifying_key().to_bytes(),
            )
            .unwrap();
            let stop = Arc::new(AtomicBool::new(false));
            let running = stop.clone();
            let worker = std::thread::spawn(move || {
                while !running.load(Ordering::Acquire) {
                    let _ = server.serve_one();
                }
            });
            (registry, verifier, remote_dir, addr, stop, worker)
        };
        let (mut a, va, dir_a, addr_a, stop_a, worker_a) = start("a");
        let (mut b, vb, _, addr_b, stop_b, worker_b) = start("b");
        let image = |r: &WitnessReaderRegistry982| fs::read(r.path(source)).unwrap();
        let restore = |r: &WitnessReaderRegistry982, bytes: &[u8]| {
            fs::write(r.path(source), bytes).unwrap();
            File::open(r.path(source)).unwrap().sync_all().unwrap();
        };
        a.apply_anchored992(open, &va).unwrap();
        b.apply_anchored992(open, &vb).unwrap();
        let genesis = image(&a);
        a.apply_anchored992(rp, &va).unwrap();
        let a2 = image(&a);
        b.apply_anchored992(rq, &vb).unwrap();
        let b2 = image(&b);
        a.apply_anchored992(rq, &va).unwrap();
        b.apply_anchored992(rp, &vb).unwrap();
        let a3 = image(&a);
        let b3 = image(&b);
        for op in [lp, lq, freeze, retire] {
            a.apply_anchored992(op, &va).unwrap();
            b.apply_anchored992(op, &vb).unwrap();
        }
        let final_a = image(&a);
        let final_b = image(&b);
        let a_state = a.read(source).unwrap().unwrap();
        let b_state = b.read(source).unwrap().unwrap();
        assert_eq!(a_state.intents, b_state.intents);
        assert_eq!(a_state.phase, b_state.phase);
        assert_ne!(a_state.history1010, b_state.history1010);
        assert_ne!(final_a, final_b);
        for stale in [&a2, &a3, &genesis] {
            restore(&a, stale);
            assert!(a.recover_anchored993(source, &va).unwrap());
            assert_eq!(image(&a), final_a);
            assert!(!a.recover_anchored993(source, &va).unwrap());
        }
        for fork in [&b2, &b3, &final_b] {
            restore(&a, fork);
            assert!(a.recover_anchored993(source, &va).is_err());
            assert_eq!(image(&a), *fork);
        }
        // Valid witness signature and genuine prefix frontier, but a modified
        // projected image is not that ancestor; first missing leaf binds it.
        let mut forged =
            verify_wsfr_signed_image992(&a3, witness.verifying_key().to_bytes(), source).unwrap();
        forged.intents.get_mut(&cp.principal).unwrap().active = false;
        let mut forged_image = forged.encode();
        forged_image.extend_from_slice(&witness.sign(&forged_image).to_bytes());
        restore(&a, &forged_image);
        assert!(a.recover_anchored993(source, &va).is_err());
        assert_eq!(image(&a), forged_image);
        // Missing/corrupt retained proof data denies multi-hop, but ordinary
        // fresh head read still works. Restore nodes before exact recovery.
        let nodes_dir = dir_a.join(".cfmd-wsfr1010-nodes");
        let nodes: Vec<_> = fs::read_dir(&nodes_dir)
            .unwrap()
            .map(|e| e.unwrap().path())
            .collect();
        assert!(!nodes.is_empty());
        let saved: Vec<_> = nodes
            .iter()
            .map(|path| (path.clone(), fs::read(path).unwrap()))
            .collect();
        for (path, _) in &saved {
            fs::write(path, [0; 64]).unwrap();
        }
        restore(&a, &a2);
        assert!(a.recover_anchored993(source, &va).is_err());
        assert_eq!(image(&a), a2);
        assert_eq!(
            va.read_committed_head993(source, &witness)
                .unwrap()
                .signed_image,
            final_a
        );
        for (path, _) in &saved {
            fs::remove_file(path).unwrap();
        }
        assert!(a.recover_anchored993(source, &va).is_err());
        assert_eq!(image(&a), a2);
        for (path, bytes) in &saved {
            fs::write(path, bytes).unwrap();
        }
        assert!(a.recover_anchored993(source, &va).unwrap());
        assert_eq!(image(&a), final_a);
        // A wrong responder pin cannot authenticate the recovery query.
        let wrong = crate::TcpWsfrSourceStateAnchorVerifier992::new(
            addr_a,
            Duration::from_secs(3),
            witness.verifying_key().to_bytes(),
            key(159).verifying_key().to_bytes(),
        )
        .unwrap();
        restore(&a, &a2);
        assert!(a.recover_anchored993(source, &wrong).is_err());
        assert_eq!(image(&a), a2);
        // Exercise proof parser with authentically signed malicious responses,
        // then a byte-for-byte replay at a different fresh challenge.
        use std::io::{Read as _, Write as _};
        for mode in ["reverse", "truncate", "extra", "corrupt", "replay"] {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let proxy_addr = listener.local_addr().unwrap();
            let signer = responder.clone();
            let proxy = std::thread::spawn(move || {
                let (mut client, _) = listener.accept().unwrap();
                let mut req = [0; 244];
                client.read_exact(&mut req).unwrap();
                let mut upstream = TcpStream::connect(addr_a).unwrap();
                upstream.write_all(&req).unwrap();
                let mut reply = Vec::new();
                upstream.read_to_end(&mut reply).unwrap();
                assert_eq!(&reply[..4], b"WSV0");
                let record_len = u32::from_le_bytes(reply[36..40].try_into().unwrap()) as usize;
                let proof_len = u32::from_le_bytes(reply[40..44].try_into().unwrap()) as usize;
                assert!(proof_len >= 2);
                if mode == "replay" {
                    client.write_all(&reply).unwrap();
                    drop(client);
                    let (mut second, _) = listener.accept().unwrap();
                    let mut new_req = [0; 244];
                    second.read_exact(&mut new_req).unwrap();
                    assert_ne!(&req[4..36], &new_req[4..36]);
                    second.write_all(&reply).unwrap();
                    return;
                }
                let at = 44 + record_len;
                let mut proof: Vec<[u8; 32]> = reply[at..reply.len() - 64]
                    .chunks_exact(32)
                    .map(|b| b.try_into().unwrap())
                    .collect();
                match mode {
                    "reverse" => proof.reverse(),
                    "truncate" => {
                        proof.pop();
                    }
                    "extra" => proof.push([1; 32]),
                    "corrupt" => proof[0][0] ^= 1,
                    _ => unreachable!(),
                }
                reply.truncate(at);
                reply[40..44].copy_from_slice(&(proof.len() as u32).to_le_bytes());
                for hash in proof {
                    reply.extend_from_slice(&hash);
                }
                let mut message = b"CFMD/WSFR/HISTORY/1010/RECOVERY\0".to_vec();
                message.extend_from_slice(&req);
                message.extend_from_slice(&reply);
                reply.extend_from_slice(&signer.sign(&message).to_bytes());
                client.write_all(&reply).unwrap();
            });
            let proxied = crate::TcpWsfrSourceStateAnchorVerifier992::new(
                proxy_addr,
                Duration::from_secs(3),
                witness.verifying_key().to_bytes(),
                responder.verifying_key().to_bytes(),
            )
            .unwrap();
            restore(&a, &a2);
            if mode == "replay" {
                assert!(a.recover_anchored993(source, &proxied).unwrap());
                restore(&a, &a2);
            }
            assert!(
                a.recover_anchored993(source, &proxied).is_err(),
                "accepted {mode} proof"
            );
            assert_eq!(image(&a), a2);
            proxy.join().unwrap();
        }
        // Missing local materialization cannot be treated as an arbitrary old checkpoint.
        fs::remove_file(a.path(source)).unwrap();
        assert!(a.recover_anchored993(source, &va).is_err());
        assert!(!a.path(source).exists());
        restore(&a, &a2);
        // Strict format cutover: old image signature remains genuine but magic denies.
        let mut old = a2[..a2.len() - 64].to_vec();
        old[..4].copy_from_slice(b"WS08");
        old.extend_from_slice(&witness.sign(&old).to_bytes());
        restore(&a, &old);
        assert!(a.recover_anchored993(source, &va).is_err());
        assert_eq!(image(&a), old);
        restore(&a, &a2);
        assert!(a.recover_anchored993(source, &va).unwrap());
        stop_a.store(true, Ordering::Release);
        stop_b.store(true, Ordering::Release);
        let _ = TcpStream::connect(addr_a);
        let _ = TcpStream::connect(addr_b);
        worker_a.join().unwrap();
        worker_b.join().unwrap();
        drop(a);
        drop(b);
        fs::remove_dir_all(root).unwrap();
        eprintln!(
            "CONT1010 certified two-anchor fork, exact multi-hop, equal-sequence fork, signed forged projection, corrupt/missing nodes, wrong pin, missing local, old format: PASS"
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn cont1010_checkpoint_and_nodes_sigkill_twelve_boundaries() {
        use std::net::{SocketAddr, TcpListener, TcpStream};
        use std::os::unix::process::ExitStatusExt;
        use std::process::{Command, Stdio};
        use std::sync::{Arc, atomic::AtomicBool};
        use std::time::{Duration, Instant};
        let issuer = key(171);
        let witness = key(172);
        let responder = key(173);
        let authority = key(174);
        let reader = key(175);
        let pin = verified_branch_issue987(&issuer, 1010, 1, 1);
        let source = pin.source();
        let enrollment = Sha256Digest([176; 32]);
        let authority_key = authority.verifying_key().to_bytes();
        let cert = crate::WsfrGenerationReservation999 {
            source,
            enrollment,
            principal: reader.verifying_key().to_bytes(),
            grant_id: [177; 32],
            issue_nonce: [0; 32],
            generation: 1,
            predecessor_head: [0; 32],
            head: [0; 32],
            authority_key,
            signature: [0; 64],
        }
        .signed_fork1008([178; 32], [0; 32], &authority);
        let grant = WsfrReader982 {
            reader_key: cert.principal,
            generation: 1,
            intent_id: cert.grant_id,
        };
        let open = signed(source, WsfrTransitionKind982::Open, &issuer);
        let register = SignedWsfrTransition982::sign_with_reservation1008(
            source,
            WsfrTransitionKind982::Register(grant),
            &reader,
            cert,
        )
        .unwrap();
        let release = SignedWsfrTransition982::sign_with_reservation1008(
            source,
            WsfrTransitionKind982::Release(grant),
            &reader,
            cert,
        )
        .unwrap();
        let verifier = |addr| {
            crate::TcpWsfrSourceStateAnchorVerifier992::new(
                addr,
                Duration::from_secs(4),
                witness.verifying_key().to_bytes(),
                responder.verifying_key().to_bytes(),
            )
            .unwrap()
        };
        let server = |dir: &Path| {
            crate::TcpWsfrSourceStateAnchorServer992::from_listener(
                TcpListener::bind("127.0.0.1:0").unwrap(),
                dir,
                witness.verifying_key().to_bytes(),
                responder.clone(),
            )
            .unwrap()
            .with_generation_pins1008(authority_key, vec![(source, enrollment)])
            .unwrap()
        };
        if let Some(root) = std::env::var_os("CFMD_CONT1010_CHILD_ROOT") {
            let root = PathBuf::from(root);
            if std::env::var("CFMD_CONT1010_CHILD_ROLE").as_deref() == Ok("remote") {
                let s = server(&root.join("remote"));
                fs::write(
                    root.join("child-ready"),
                    s.local_addr().unwrap().to_string(),
                )
                .unwrap();
                s.serve_one().unwrap();
            } else {
                let addr: SocketAddr = std::env::var("CFMD_CONT1010_REMOTE_ADDR")
                    .unwrap()
                    .parse()
                    .unwrap();
                let mut r =
                    WitnessReaderRegistry982::open(root.join("local"), witness.clone()).unwrap();
                r.recover_anchored993(source, &verifier(addr)).unwrap();
            }
            panic!("CONT1010 crash hook was not reached");
        }
        let start = |dir: &Path| {
            let s = server(dir);
            let addr = s.local_addr().unwrap();
            let stop = Arc::new(AtomicBool::new(false));
            let running = stop.clone();
            let worker = std::thread::spawn(move || {
                while !running.load(Ordering::Acquire) {
                    let _ = s.serve_one();
                }
            });
            (addr, stop, worker)
        };
        let stop = |addr, stop: Arc<AtomicBool>, worker: std::thread::JoinHandle<()>| {
            stop.store(true, Ordering::Release);
            let _ = TcpStream::connect(addr);
            worker.join().unwrap();
        };
        let wait_for = |path: &Path, child: &mut std::process::Child| {
            let until = Instant::now() + Duration::from_secs(12);
            while !path.exists() {
                assert!(
                    child.try_wait().unwrap().is_none(),
                    "child exited before {:?}",
                    path
                );
                assert!(Instant::now() < until, "child timed out at {:?}", path);
                std::thread::sleep(Duration::from_millis(10));
            }
        };
        for (index, step) in [
            "node-write",
            "node-sync",
            "node-rename",
            "node-dirsync",
            "write",
            "sync",
            "rename",
            "dirsync",
            "local-write",
            "local-sync",
            "local-rename",
            "local-dirsync",
        ]
        .into_iter()
        .enumerate()
        {
            let root = temp("cont1010-crash");
            let local = root.join("local");
            let remote = root.join("remote");
            let mut r = WitnessReaderRegistry982::open(&local, witness.clone()).unwrap();
            r.advance_issuer_trust986(None, 1, &[pin], &[]).unwrap();
            let (addr, flag, worker) = start(&remote);
            let v = verifier(addr);
            r.apply_anchored992(open, &v).unwrap();
            let genesis = fs::read(r.path(source)).unwrap();
            r.apply_anchored992(register, &v).unwrap();
            let previous = fs::read(r.path(source)).unwrap();
            r.apply(release).unwrap();
            let next = fs::read(r.path(source)).unwrap();
            fs::write(r.path(source), &previous).unwrap();
            File::open(r.path(source)).unwrap().sync_all().unwrap();
            let path = r.path(source);
            if index < 8 {
                stop(addr, flag, worker);
                drop(r);
                let mut child = Command::new(std::env::current_exe().unwrap())
                    .args([
                        "--exact",
                        "wsfr982::tests::cont1010_checkpoint_and_nodes_sigkill_twelve_boundaries",
                        "--nocapture",
                    ])
                    .env("CFMD_CONT1010_CHILD_ROOT", &root)
                    .env("CFMD_CONT1010_CHILD_ROLE", "remote")
                    .env("CFMD_WSFR992_ANCHOR_CRASH_STEP", step)
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
                    .unwrap();
                wait_for(&root.join("child-ready"), &mut child);
                let child_addr: SocketAddr = fs::read_to_string(root.join("child-ready"))
                    .unwrap()
                    .parse()
                    .unwrap();
                let cv = verifier(child_addr);
                let next_for_child = next.clone();
                let pending = std::thread::spawn(move || {
                    cv.commit_before_publish992(&release, &next_for_child)
                });
                wait_for(&remote.join("source-anchor-boundary-reached"), &mut child);
                child.kill().unwrap();
                assert_eq!(child.wait().unwrap().signal(), Some(9));
                assert!(pending.join().unwrap().is_err());
                let (addr, flag, worker) = start(&remote);
                let v = verifier(addr);
                let head = v.read_committed_head993(source, &witness).unwrap();
                let published = index >= 6;
                assert_eq!(head.sequence, if published { 3 } else { 2 });
                assert_eq!(
                    head.signed_image,
                    if published {
                        next.clone()
                    } else {
                        previous.clone()
                    }
                );
                v.commit_before_publish992(&release, &next).unwrap();
                let mut r = WitnessReaderRegistry982::open(&local, witness.clone()).unwrap();
                fs::write(&path, &genesis).unwrap();
                assert!(r.recover_anchored993(source, &v).unwrap());
                assert_eq!(fs::read(&path).unwrap(), next);
                assert!(!r.recover_anchored993(source, &v).unwrap());
                drop(r);
                stop(addr, flag, worker);
            } else {
                v.commit_before_publish992(&release, &next).unwrap();
                fs::write(&path, &genesis).unwrap();
                File::open(&path).unwrap().sync_all().unwrap();
                drop(r);
                let mut child = Command::new(std::env::current_exe().unwrap())
                    .args([
                        "--exact",
                        "wsfr982::tests::cont1010_checkpoint_and_nodes_sigkill_twelve_boundaries",
                        "--nocapture",
                    ])
                    .env("CFMD_CONT1010_CHILD_ROOT", &root)
                    .env("CFMD_CONT1010_CHILD_ROLE", "local")
                    .env("CFMD_CONT1010_REMOTE_ADDR", addr.to_string())
                    .env(
                        "CFMD_CONT1010_LOCAL_CRASH",
                        step.strip_prefix("local-").unwrap(),
                    )
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
                    .unwrap();
                wait_for(&local.join("history-boundary-reached"), &mut child);
                child.kill().unwrap();
                assert_eq!(child.wait().unwrap().signal(), Some(9));
                assert_eq!(
                    fs::read(&path).unwrap(),
                    if index >= 10 {
                        next.clone()
                    } else {
                        genesis.clone()
                    }
                );
                let mut r = WitnessReaderRegistry982::open(&local, witness.clone()).unwrap();
                assert_eq!(r.recover_anchored993(source, &v).unwrap(), index < 10);
                assert_eq!(fs::read(&path).unwrap(), next);
                drop(r);
                stop(addr, flag, worker);
            }
            eprintln!(
                "CONT1010 SIGKILL {}/12 {step}: committed checkpoint atomic, exact ancestry after retry",
                index + 1
            );
            fs::remove_dir_all(root).unwrap();
        }
    }

    #[test]
    fn cont1008_independent_serializer_pins_and_restart_fail_closed() {
        use std::net::TcpListener;
        use std::time::Duration;
        let issuer = key(51);
        let reader = key(52);
        let witness = key(53);
        let responder = key(54);
        let authority = key(55);
        let other = key(56);
        let source = source(&issuer);
        let enrollment = Sha256Digest([57; 32]);
        let reader_id = WsfrReader982 {
            intent_id: [58; 32],
            reader_key: reader.verifying_key().to_bytes(),
            generation: 1,
        };
        let cert = crate::WsfrGenerationReservation999 {
            source,
            enrollment,
            principal: reader_id.reader_key,
            grant_id: reader_id.intent_id,
            issue_nonce: [0; 32],
            generation: 1,
            predecessor_head: [0; 32],
            head: [0; 32],
            authority_key: authority.verifying_key().to_bytes(),
            signature: [0; 64],
        }
        .signed_fork1008([59; 32], [0; 32], &authority);
        let mut wrong_authority = cert;
        wrong_authority.authority_key = other.verifying_key().to_bytes();
        wrong_authority = wrong_authority.signed_fork1008([60; 32], [0; 32], &other);
        let mut wrong_enrollment = cert;
        wrong_enrollment.enrollment = Sha256Digest([61; 32]);
        wrong_enrollment = wrong_enrollment.signed_fork1008([62; 32], [0; 32], &authority);
        let root = temp("cont1008-independent-pins");
        let open_server = || {
            crate::TcpWsfrSourceStateAnchorServer992::from_listener(
                TcpListener::bind("127.0.0.1:0").unwrap(),
                &root,
                witness.verifying_key().to_bytes(),
                responder.clone(),
            )
            .unwrap()
        };
        let pin = authority.verifying_key().to_bytes();
        let roster = vec![(source, enrollment)];
        let server = open_server()
            .with_generation_pins1008(pin, roster.clone())
            .unwrap();
        let verifier = |address| {
            crate::TcpWsfrSourceStateAnchorVerifier992::new(
                address,
                Duration::from_secs(3),
                witness.verifying_key().to_bytes(),
                responder.verifying_key().to_bytes(),
            )
            .unwrap()
        };
        let remote = verifier(server.local_addr().unwrap());
        let worker = std::thread::spawn(move || {
            for expected in [true, false, false, false, true, true] {
                assert_eq!(server.serve_one().is_ok(), expected);
            }
            server
        });
        let mut state = RegistryState982 {
            source,
            phase: WsfrPhase982::Open,
            intents: BTreeMap::new(),
            history1010: History1010::default(),
            last_operation1010: [0; 32],
        };
        let sign_image = |state: &RegistryState982| {
            let mut bytes = state.encode();
            bytes.extend_from_slice(&witness.sign(&bytes).to_bytes());
            bytes
        };
        let open = signed(source, WsfrTransitionKind982::Open, &issuer);
        state.apply_operation1008(&open).unwrap();
        remote
            .commit_before_publish992(&open, &sign_image(&state))
            .unwrap();
        let register = |reservation| {
            SignedWsfrTransition982::sign_with_reservation1008(
                source,
                WsfrTransitionKind982::Register(reader_id),
                &reader,
                reservation,
            )
            .unwrap()
        };
        for op in [
            signed(source, WsfrTransitionKind982::Register(reader_id), &reader),
            register(wrong_authority),
            register(wrong_enrollment),
        ] {
            let mut next = state.clone();
            next.apply_operation1008(&op).unwrap();
            assert!(
                remote
                    .commit_before_publish992(&op, &sign_image(&next))
                    .is_err()
            );
        }
        let genuine = register(cert);
        let mut next = state.clone();
        next.apply_operation1008(&genuine).unwrap();
        remote
            .commit_before_publish992(&genuine, &sign_image(&next))
            .unwrap();
        assert_eq!(
            remote
                .read_committed_head993(source, &witness)
                .unwrap()
                .sequence,
            2
        );
        drop(worker.join().unwrap());
        assert!(
            open_server()
                .with_generation_pins1008(other.verifying_key().to_bytes(), roster.clone())
                .is_err()
        );
        let unconfigured = open_server();
        let remote = verifier(unconfigured.local_addr().unwrap());
        let worker = std::thread::spawn(move || unconfigured.serve_one());
        assert!(remote.read_committed_head993(source, &witness).is_err());
        assert!(worker.join().unwrap().is_err());
        let restarted = open_server()
            .with_generation_pins1008(pin, roster.clone())
            .unwrap();
        let remote = verifier(restarted.local_addr().unwrap());
        let worker = std::thread::spawn(move || restarted.serve_one());
        let head = remote.read_committed_head993(source, &witness).unwrap();
        assert_eq!(head.sequence, 2);
        assert_eq!(
            verify_wsfr_signed_image992(
                &head.signed_image,
                witness.verifying_key().to_bytes(),
                source
            )
            .unwrap(),
            next
        );
        worker.join().unwrap().unwrap();
        // An existing serializer state cannot be silently re-enrolled after pin loss.
        fs::remove_file(root.join(".cfmd-wsfr1008-generation-pins")).unwrap();
        assert!(open_server().with_generation_pins1008(pin, roster).is_err());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn cont997_remote_principal_cas_after_64_generations() {
        remote_principal_generation_run997(64);
    }

    #[test]
    #[ignore = "Extended 4100-generation durable fsync stress; run as a separate long-running soak"]
    fn cont997_remote_principal_cas_survives_4100_register_release_generations() {
        remote_principal_generation_run997(4100);
    }

    fn remote_principal_generation_run997(generations: u64) {
        use std::{net::TcpListener, thread, time::Duration};
        let issuer = key(101);
        let principal = key(102);
        let witness = key(103);
        let responder = key(104);
        let source = source(&issuer);
        let witness_dir = temp("cont997-principal-witness");
        let authority_dir = temp("cont997-principal-authority");
        let mut registry = WitnessReaderRegistry982::open(&witness_dir, witness.clone()).unwrap();
        registry
            .advance_issuer_trust986(None, 1, &[WsfrTrustedIssuer983::test_only(source)], &[])
            .unwrap();
        let server = crate::TcpWsfrSourceStateAnchorServer992::from_listener(
            TcpListener::bind("127.0.0.1:0").unwrap(),
            &authority_dir,
            witness.verifying_key().to_bytes(),
            responder.clone(),
        )
        .unwrap();
        let verifier = crate::TcpWsfrSourceStateAnchorVerifier992::new(
            server.local_addr().unwrap(),
            Duration::from_secs(6),
            witness.verifying_key().to_bytes(),
            responder.verifying_key().to_bytes(),
        )
        .unwrap();
        let worker = thread::spawn(move || {
            let mut rejected = 0_usize;
            for _ in 0..(2 * generations + 5) {
                if server.serve_one().is_err() {
                    rejected += 1;
                }
            }
            rejected
        });
        registry
            .apply_anchored992(
                signed(source, WsfrTransitionKind982::Open, &issuer),
                &verifier,
            )
            .unwrap();
        let grant = |generation: u64| {
            let mut intent_id = [19_u8; 32];
            intent_id[..8].copy_from_slice(&generation.to_le_bytes());
            WsfrReader982 {
                intent_id,
                reader_key: principal.verifying_key().to_bytes(),
                generation,
            }
        };
        let old_register = signed(
            source,
            WsfrTransitionKind982::Register(grant(1)),
            &principal,
        );
        let stale_release = signed(source, WsfrTransitionKind982::Release(grant(1)), &principal);
        let mut older_signed_snapshot = Vec::new();
        for generation in 1..=generations {
            let reader = grant(generation);
            let active = registry
                .apply_anchored992(
                    signed(source, WsfrTransitionKind982::Register(reader), &principal),
                    &verifier,
                )
                .unwrap();
            assert_eq!(active.total_intents, 1);
            assert_eq!(active.live_intents, 1);
            let released = registry
                .apply_anchored992(
                    signed(source, WsfrTransitionKind982::Release(reader), &principal),
                    &verifier,
                )
                .unwrap();
            assert_eq!(released.total_intents, 1);
            assert_eq!(released.live_intents, 0);
            if generation == generations / 2 {
                older_signed_snapshot = fs::read(registry.path(source)).unwrap();
            }
        }
        assert!(registry.apply_anchored992(old_register, &verifier).is_err());
        assert!(
            registry
                .apply_anchored992(stale_release, &verifier)
                .is_err()
        );
        assert!(
            SignedWsfrTransition982::sign(
                source,
                WsfrTransitionKind982::Register(grant(generations + 1)),
                &key(105),
            )
            .is_err()
        );
        fs::write(registry.path(source), &older_signed_snapshot).unwrap();
        File::open(registry.path(source))
            .unwrap()
            .sync_all()
            .unwrap();
        assert!(
            registry
                .apply_anchored992(
                    signed(
                        source,
                        WsfrTransitionKind982::Register(grant(generations / 2 + 1)),
                        &principal
                    ),
                    &verifier,
                )
                .is_err()
        );
        assert!(registry.recover_anchored993(source, &verifier).unwrap());
        assert_eq!(
            registry.read(source).unwrap().unwrap().intents[&principal.verifying_key().to_bytes()]
                .generation,
            generations
        );
        registry
            .apply_anchored992(
                signed(source, WsfrTransitionKind982::Freeze, &issuer),
                &verifier,
            )
            .unwrap();
        registry
            .apply_anchored992(
                signed(source, WsfrTransitionKind982::Retire, &issuer),
                &verifier,
            )
            .unwrap();
        assert_eq!(worker.join().unwrap(), 1);
        drop(registry);
        fs::remove_dir_all(witness_dir).unwrap();
        fs::remove_dir_all(authority_dir).unwrap();
    }

    #[test]
    fn cont998_remote_cas_preserves_two_live_generations_across_local_rollback() {
        use std::{net::TcpListener, thread, time::Duration};
        let issuer = key(131);
        let principal = key(132);
        let witness = key(133);
        let responder = key(134);
        let source = source(&issuer);
        let local_dir = temp("cont998-multigrant-witness");
        let remote_dir = temp("cont998-multigrant-authority");
        let mut registry = WitnessReaderRegistry982::open(&local_dir, witness.clone()).unwrap();
        registry
            .advance_issuer_trust986(None, 1, &[WsfrTrustedIssuer983::test_only(source)], &[])
            .unwrap();
        let server = crate::TcpWsfrSourceStateAnchorServer992::from_listener(
            TcpListener::bind("127.0.0.1:0").unwrap(),
            &remote_dir,
            witness.verifying_key().to_bytes(),
            responder.clone(),
        )
        .unwrap();
        let verifier = crate::TcpWsfrSourceStateAnchorVerifier992::new(
            server.local_addr().unwrap(),
            Duration::from_secs(6),
            witness.verifying_key().to_bytes(),
            responder.verifying_key().to_bytes(),
        )
        .unwrap();
        let worker = thread::spawn(move || {
            let mut rejected = 0;
            for _ in 0..9 {
                if server.serve_one().is_err() {
                    rejected += 1;
                }
            }
            rejected
        });
        let grant = |generation: u64| WsfrReader982 {
            reader_key: principal.verifying_key().to_bytes(),
            generation,
            intent_id: [generation as u8; 32],
        };
        registry
            .apply_anchored992(
                signed(source, WsfrTransitionKind982::Open, &issuer),
                &verifier,
            )
            .unwrap();
        registry
            .apply_anchored992(
                signed(
                    source,
                    WsfrTransitionKind982::Register(grant(1)),
                    &principal,
                ),
                &verifier,
            )
            .unwrap();
        let older = fs::read(registry.path(source)).unwrap();
        let second = registry
            .apply_anchored992(
                signed(
                    source,
                    WsfrTransitionKind982::Register(grant(2)),
                    &principal,
                ),
                &verifier,
            )
            .unwrap();
        assert_eq!(second.total_intents, 2);
        assert_eq!(second.live_intents, 2);
        fs::write(registry.path(source), &older).unwrap();
        File::open(registry.path(source))
            .unwrap()
            .sync_all()
            .unwrap();
        assert!(
            registry
                .apply_anchored992(
                    signed(source, WsfrTransitionKind982::Release(grant(1)), &principal),
                    &verifier,
                )
                .is_err()
        );
        assert!(registry.recover_anchored993(source, &verifier).unwrap());
        assert_eq!(registry.read(source).unwrap().unwrap().live_count(), 2);
        let release_old = registry
            .apply_anchored992(
                signed(source, WsfrTransitionKind982::Release(grant(1)), &principal),
                &verifier,
            )
            .unwrap();
        assert_eq!(release_old.live_intents, 1);
        registry
            .apply_anchored992(
                signed(source, WsfrTransitionKind982::Freeze, &issuer),
                &verifier,
            )
            .unwrap();
        assert!(
            registry
                .apply_anchored992(
                    signed(source, WsfrTransitionKind982::Retire, &issuer),
                    &verifier
                )
                .is_err()
        );
        let release_new = registry
            .apply_anchored992(
                signed(source, WsfrTransitionKind982::Release(grant(2)), &principal),
                &verifier,
            )
            .unwrap();
        assert_eq!(release_new.live_intents, 0);
        registry
            .apply_anchored992(
                signed(source, WsfrTransitionKind982::Retire, &issuer),
                &verifier,
            )
            .unwrap();
        assert_eq!(worker.join().unwrap(), 1);
        drop(registry);
        fs::remove_dir_all(local_dir).unwrap();
        fs::remove_dir_all(remote_dir).unwrap();
    }

    #[test]
    fn cont999_remote_signed_release_one_hop_recovers_older_live_generation() {
        use std::{net::TcpListener, thread, time::Duration};
        let issuer = key(181);
        let principal = key(182);
        let witness = key(183);
        let responder = key(184);
        let source = source(&issuer);
        let local_dir = temp("cont999-release-local");
        let remote_dir = temp("cont999-release-remote");
        let mut registry = WitnessReaderRegistry982::open(&local_dir, witness.clone()).unwrap();
        registry
            .advance_issuer_trust986(None, 1, &[WsfrTrustedIssuer983::test_only(source)], &[])
            .unwrap();
        let server = crate::TcpWsfrSourceStateAnchorServer992::from_listener(
            TcpListener::bind("127.0.0.1:0").unwrap(),
            &remote_dir,
            witness.verifying_key().to_bytes(),
            responder.clone(),
        )
        .unwrap();
        let verifier = crate::TcpWsfrSourceStateAnchorVerifier992::new(
            server.local_addr().unwrap(),
            Duration::from_secs(6),
            witness.verifying_key().to_bytes(),
            responder.verifying_key().to_bytes(),
        )
        .unwrap();
        let worker = thread::spawn(move || {
            for _ in 0..10 {
                server.serve_one().unwrap();
            }
        });
        let grant = |generation: u64| WsfrReader982 {
            reader_key: principal.verifying_key().to_bytes(),
            generation,
            intent_id: [generation as u8; 32],
        };
        registry
            .apply_anchored992(
                signed(source, WsfrTransitionKind982::Open, &issuer),
                &verifier,
            )
            .unwrap();
        registry
            .apply_anchored992(
                signed(
                    source,
                    WsfrTransitionKind982::Register(grant(1)),
                    &principal,
                ),
                &verifier,
            )
            .unwrap();
        registry
            .apply_anchored992(
                signed(
                    source,
                    WsfrTransitionKind982::Register(grant(2)),
                    &principal,
                ),
                &verifier,
            )
            .unwrap();
        let signed_predecessor = fs::read(registry.path(source)).unwrap();
        registry
            .apply_anchored992(
                signed(source, WsfrTransitionKind982::Release(grant(1)), &principal),
                &verifier,
            )
            .unwrap();
        fs::write(registry.path(source), &signed_predecessor).unwrap();
        File::open(registry.path(source))
            .unwrap()
            .sync_all()
            .unwrap();
        assert!(registry.recover_anchored993(source, &verifier).unwrap());
        fs::write(registry.path(source), &signed_predecessor).unwrap();
        assert!(
            registry
                .recover_signed_release999(source, &verifier)
                .unwrap()
        );
        assert!(
            !registry
                .recover_signed_release999(source, &verifier)
                .unwrap()
        );
        assert_eq!(registry.read(source).unwrap().unwrap().live_count(), 1);
        registry
            .apply_anchored992(
                signed(source, WsfrTransitionKind982::Release(grant(2)), &principal),
                &verifier,
            )
            .unwrap();
        registry
            .apply_anchored992(
                signed(source, WsfrTransitionKind982::Freeze, &issuer),
                &verifier,
            )
            .unwrap();
        registry
            .apply_anchored992(
                signed(source, WsfrTransitionKind982::Retire, &issuer),
                &verifier,
            )
            .unwrap();
        worker.join().unwrap();
        drop(registry);
        fs::remove_dir_all(local_dir).unwrap();
        fs::remove_dir_all(remote_dir).unwrap();
    }

    #[test]
    fn cont997_5000_generations_keep_one_canonical_principal_high_water() {
        let issuer = key(115);
        let reader = key(116);
        let witness = key(117);
        let source = source(&issuer);
        let mut state = RegistryState982 {
            source,
            phase: WsfrPhase982::Open,
            intents: BTreeMap::new(),
            history1010: History1010::default(),
            last_operation1010: [0; 32],
        };
        for generation in 1..=5000_u64 {
            let mut intent_id = [118_u8; 32];
            intent_id[..8].copy_from_slice(&generation.to_le_bytes());
            let grant = WsfrReader982 {
                intent_id,
                reader_key: reader.verifying_key().to_bytes(),
                generation,
            };
            assert!(state.apply(WsfrTransitionKind982::Register(grant)).unwrap());
            assert!(state.apply(WsfrTransitionKind982::Release(grant)).unwrap());
        }
        assert_eq!(state.intents.len(), 1);
        assert_eq!(
            state.intents[&reader.verifying_key().to_bytes()].generation,
            5000
        );
        let mut bytes = state.encode();
        bytes.extend_from_slice(&witness.sign(&bytes).to_bytes());
        assert_eq!(bytes.len(), 4 + 72 + 1 + 4 + 109 + 32 + 8 + 64);
        assert_eq!(
            verify_wsfr_signed_image992(&bytes, witness.verifying_key().to_bytes(), source)
                .unwrap(),
            state
        );
        assert!(
            state
                .apply(WsfrTransitionKind982::Register(WsfrReader982 {
                    intent_id: [118; 32],
                    reader_key: reader.verifying_key().to_bytes(),
                    generation: 1,
                }))
                .is_err()
        );
    }

    #[test]
    fn cont998_overlapping_generations_preserve_live_grants_and_bounded_tombstones() {
        let issuer = key(121);
        let principal = key(122);
        let witness = key(123);
        let source = source(&issuer);
        let mut state = RegistryState982 {
            source,
            phase: WsfrPhase982::Open,
            intents: BTreeMap::new(),
            history1010: History1010::default(),
            last_operation1010: [0; 32],
        };
        let grant = |generation: u64| {
            let mut id = [124; 32];
            id[..8].copy_from_slice(&generation.to_le_bytes());
            WsfrReader982 {
                reader_key: principal.verifying_key().to_bytes(),
                generation,
                intent_id: id,
            }
        };
        assert!(
            state
                .apply(WsfrTransitionKind982::Register(grant(1)))
                .unwrap()
        );
        assert!(
            state
                .apply(WsfrTransitionKind982::Register(grant(2)))
                .unwrap()
        );
        assert!(
            state
                .apply(WsfrTransitionKind982::Register(grant(3)))
                .unwrap()
        );
        assert_eq!(state.live_count(), 3);
        assert_eq!(state.slot_count(), 3);
        assert!(
            !state
                .apply(WsfrTransitionKind982::Register(grant(1)))
                .unwrap()
        );
        assert!(
            state
                .apply(WsfrTransitionKind982::Release(grant(2)))
                .unwrap()
        );
        assert_eq!(state.live_count(), 2);
        assert!(
            state
                .apply(WsfrTransitionKind982::Release(grant(2)))
                .is_err()
        );
        assert!(
            state
                .apply(WsfrTransitionKind982::Register(grant(2)))
                .is_err()
        );
        assert!(
            state
                .apply(WsfrTransitionKind982::Release(grant(1)))
                .unwrap()
        );
        assert!(
            state
                .apply(WsfrTransitionKind982::Release(grant(3)))
                .unwrap()
        );
        assert_eq!(state.live_count(), 0);
        assert!(
            !state
                .apply(WsfrTransitionKind982::Release(grant(3)))
                .unwrap()
        );
        assert!(
            state
                .apply(WsfrTransitionKind982::Register(grant(4)))
                .unwrap()
        );
        let baseline_len = state.encode().len();
        assert!(
            state
                .apply(WsfrTransitionKind982::Release(grant(4)))
                .unwrap()
        );
        for generation in 5..=5000_u64 {
            assert!(
                state
                    .apply(WsfrTransitionKind982::Register(grant(generation)))
                    .unwrap()
            );
            assert!(
                state
                    .apply(WsfrTransitionKind982::Release(grant(generation)))
                    .unwrap()
            );
        }
        assert_eq!(state.intents.len(), 1);
        assert_eq!(
            state.intents[&principal.verifying_key().to_bytes()].generation,
            5000
        );
        assert_eq!(state.live_count(), 0);
        assert_eq!(state.encode().len(), baseline_len);
        let mut signed = state.encode();
        signed.extend_from_slice(&witness.sign(&signed).to_bytes());
        assert_eq!(
            verify_wsfr_signed_image992(&signed, witness.verifying_key().to_bytes(), source)
                .unwrap(),
            state
        );
        assert!(
            state
                .apply(WsfrTransitionKind982::Register(grant(1)))
                .is_err()
        );
        state.apply(WsfrTransitionKind982::Freeze).unwrap();
        state.apply(WsfrTransitionKind982::Retire).unwrap();
    }

    #[test]
    fn cont998_canonical_snapshot_rejects_duplicate_and_out_of_order_live_grants() {
        let issuer = key(125);
        let principal = key(126);
        let witness = key(127);
        let source = source(&issuer);
        let mut state = RegistryState982 {
            source,
            phase: WsfrPhase982::Open,
            intents: BTreeMap::new(),
            history1010: History1010::default(),
            last_operation1010: [0; 32],
        };
        for generation in 1..=3_u64 {
            let mut id = [128; 32];
            id[0] = generation as u8;
            state
                .apply(WsfrTransitionKind982::Register(WsfrReader982 {
                    intent_id: id,
                    reader_key: principal.verifying_key().to_bytes(),
                    generation,
                }))
                .unwrap();
        }
        let baseline = state.encode();
        let sign = |bytes: &[u8]| {
            let mut signed = bytes.to_vec();
            signed.extend_from_slice(&witness.sign(bytes).to_bytes());
            signed
        };
        assert!(
            verify_wsfr_signed_image992(
                &sign(&baseline),
                witness.verifying_key().to_bytes(),
                source
            )
            .is_ok()
        );
        let mut corrupt = baseline.clone();
        let earlier_start = 4 + 72 + 1 + 4 + 32 + 8 + 32 + 32 + 1 + 4;
        corrupt[earlier_start..earlier_start + 8].copy_from_slice(&2_u64.to_le_bytes());
        assert!(
            verify_wsfr_signed_image992(
                &sign(&corrupt),
                witness.verifying_key().to_bytes(),
                source
            )
            .is_err()
        );
        let mut old = baseline.clone();
        old[0..4].copy_from_slice(b"WS98");
        assert!(
            verify_wsfr_signed_image992(&sign(&old), witness.verifying_key().to_bytes(), source)
                .is_err()
        );
    }

    #[test]
    fn cont997_new_format_rejects_old_ws82_and_cws2_bytes() {
        let issuer = key(110);
        let principal = key(111);
        let witness = key(112);
        let source = source(&issuer);
        let mut state = RegistryState982 {
            source,
            phase: WsfrPhase982::Open,
            intents: BTreeMap::new(),
            history1010: History1010::default(),
            last_operation1010: [0; 32],
        };
        let one = WsfrReader982 {
            intent_id: [113; 32],
            reader_key: principal.verifying_key().to_bytes(),
            generation: 1,
        };
        state.apply(WsfrTransitionKind982::Register(one)).unwrap();
        let mut bytes = state.encode();
        bytes.extend_from_slice(&witness.sign(&bytes).to_bytes());
        assert!(
            verify_wsfr_signed_image992(&bytes, witness.verifying_key().to_bytes(), source).is_ok()
        );
        bytes[0..4].copy_from_slice(b"WS82");
        assert!(
            verify_wsfr_signed_image992(&bytes, witness.verifying_key().to_bytes(), source)
                .is_err()
        );
        let mut old_op = encode_wsfr_operation982(&signed(
            source,
            WsfrTransitionKind982::Register(one),
            &principal,
        ));
        old_op[0..4].copy_from_slice(b"CW98");
        assert!(decode_wsfr_operation982(&old_op).is_err());
        let two = WsfrReader982 {
            generation: 2,
            intent_id: [114; 32],
            ..one
        };
        state.apply(WsfrTransitionKind982::Register(two)).unwrap();
        state.apply(WsfrTransitionKind982::Release(one)).unwrap();
        assert!(state.apply(WsfrTransitionKind982::Release(one)).is_err());
        assert!(state.apply(WsfrTransitionKind982::Register(one)).is_err());
        state.apply(WsfrTransitionKind982::Release(two)).unwrap();
        assert!(!state.has_live_intents());
    }

    /// CONT991 counterexample now exercises mandatory remote WS82 admission.
    /// Both copies of an earlier signed WS82 must be rejected by surviving anchors.
    #[test]
    fn cont991_counterexample_signed_ws82_rollback_escapes_wi87_only_anchor() {
        use std::{net::TcpListener, thread, time::Duration};
        let issuer = key(182);
        let reader_key = key(183);
        let original = source(&issuer);
        let mut workers = Vec::new();
        for i in 0..2_u8 {
            let witness = key(184 + i);
            let responder = key(186 + i);
            let directory = temp("cont992-remote-rejects-old-ws82");
            let anchor_dir = temp("cont992-surviving-remote-ws82-anchor");
            let mut registry = WitnessReaderRegistry982::open(&directory, witness.clone()).unwrap();
            registry
                .advance_issuer_trust986(None, 1, &[WsfrTrustedIssuer983::test_only(original)], &[])
                .unwrap();
            let server = crate::TcpWsfrSourceStateAnchorServer992::from_listener(
                TcpListener::bind("127.0.0.1:0").unwrap(),
                &anchor_dir,
                witness.verifying_key().to_bytes(),
                responder.clone(),
            )
            .unwrap();
            let verifier = crate::TcpWsfrSourceStateAnchorVerifier992::new(
                server.local_addr().unwrap(),
                Duration::from_secs(3),
                witness.verifying_key().to_bytes(),
                responder.verifying_key().to_bytes(),
            )
            .unwrap();
            workers.push(thread::spawn(move || {
                let a = server.serve_one();
                let b = server.serve_one();
                let rejected = server.serve_one();
                (a, b, rejected)
            }));
            registry
                .apply_anchored992(
                    signed(original, WsfrTransitionKind982::Open, &issuer),
                    &verifier,
                )
                .unwrap();
            let signed_old = fs::read(registry.path(original)).unwrap();
            let reader = WsfrReader982 {
                intent_id: [185 + i; 32],
                reader_key: reader_key.verifying_key().to_bytes(),
                generation: 1,
            };
            assert_eq!(
                registry
                    .apply_anchored992(
                        signed(
                            original,
                            WsfrTransitionKind982::Register(reader),
                            &reader_key,
                        ),
                        &verifier
                    )
                    .unwrap()
                    .live_intents,
                1
            );
            fs::write(registry.path(original), &signed_old).unwrap();
            assert_eq!(registry.observe(original).unwrap().unwrap().live_intents, 0);
            assert!(
                registry
                    .apply_anchored992(
                        signed(original, WsfrTransitionKind982::Freeze, &issuer,),
                        &verifier
                    )
                    .is_err()
            );
            assert_eq!(fs::read(registry.path(original)).unwrap(), signed_old);
            assert!(
                registry
                    .apply_anchored992(
                        signed(original, WsfrTransitionKind982::Retire, &issuer,),
                        &verifier
                    )
                    .is_err()
            );
            drop(registry);
            fs::remove_dir_all(directory).unwrap();
            fs::remove_dir_all(anchor_dir).unwrap();
        }
        for worker in workers {
            let (opened, registered, rejected) = worker.join().unwrap();
            assert!(opened.is_ok());
            assert!(registered.is_ok());
            assert!(rejected.is_err());
        }
    }

    #[test]
    fn cont992_two_tcp_witnesses_reject_signed_ws82_rollback_before_receipt() {
        use crate::{TcpExternalFreshnessAuthority, TcpExternalFreshnessAuthorityServer};
        use std::{net::TcpListener, thread, time::Duration};
        let issuer = key(175);
        let reader_key = key(176);
        let source = source(&issuer);
        for i in 0..2_u8 {
            let witness = key(177 + i);
            let directory = temp("cont992-tcp-ws82-rollback");
            let server = TcpExternalFreshnessAuthorityServer::from_listener(
                TcpListener::bind("127.0.0.1:0").unwrap(),
                &directory,
                witness.clone(),
            )
            .unwrap()
            .bootstrap_wsfr_test_source986(source);
            let client = TcpExternalFreshnessAuthority::new(
                server.local_addr().unwrap(),
                Duration::from_secs(3),
                Duration::from_secs(3),
            );
            let worker = thread::spawn(move || {
                let open = server.serve_one();
                let register = server.serve_one();
                let freeze = server.serve_one();
                (open, register, freeze)
            });
            let open = signed(source, WsfrTransitionKind982::Open, &issuer);
            client
                .wsfr982_transition(&open, witness.verifying_key().to_bytes())
                .unwrap();
            let registry = WitnessReaderRegistry982::open(&directory, witness.clone()).unwrap();
            let old = fs::read(registry.path(source)).unwrap();
            drop(registry);
            let reader = WsfrReader982 {
                intent_id: [180 + i; 32],
                reader_key: reader_key.verifying_key().to_bytes(),
                generation: 1,
            };
            let register = signed(source, WsfrTransitionKind982::Register(reader), &reader_key);
            assert_eq!(
                client
                    .wsfr982_transition(&register, witness.verifying_key().to_bytes())
                    .unwrap()
                    .live_intents,
                1
            );
            let registry = WitnessReaderRegistry982::open(&directory, witness.clone()).unwrap();
            fs::write(registry.path(source), old).unwrap();
            drop(registry);
            let freeze = signed(source, WsfrTransitionKind982::Freeze, &issuer);
            assert!(
                client
                    .wsfr982_transition(&freeze, witness.verifying_key().to_bytes())
                    .is_err()
            );
            let (a, b, c) = worker.join().unwrap();
            assert!(a.is_ok() && b.is_ok() && c.is_err());
            fs::remove_dir_all(directory).unwrap();
        }
    }

    #[test]
    fn cont992_lost_ack_rolls_forward_same_exact_remote_ws82_operation() {
        use std::{net::TcpListener, thread, time::Duration};
        let issuer = key(192);
        let reader_key = key(193);
        let witness = key(194);
        let responder = key(195);
        let source = source(&issuer);
        let directory = temp("cont992-lost-ack-witness");
        let anchor_dir = temp("cont992-lost-ack-source-anchor");
        let mut registry = WitnessReaderRegistry982::open(&directory, witness.clone()).unwrap();
        registry
            .advance_issuer_trust986(None, 1, &[WsfrTrustedIssuer983::test_only(source)], &[])
            .unwrap();
        let server = crate::TcpWsfrSourceStateAnchorServer992::from_listener(
            TcpListener::bind("127.0.0.1:0").unwrap(),
            &anchor_dir,
            witness.verifying_key().to_bytes(),
            responder.clone(),
        )
        .unwrap();
        let verifier = crate::TcpWsfrSourceStateAnchorVerifier992::new(
            server.local_addr().unwrap(),
            Duration::from_secs(3),
            witness.verifying_key().to_bytes(),
            responder.verifying_key().to_bytes(),
        )
        .unwrap();
        let worker = thread::spawn(move || {
            for _ in 0..3 {
                server.serve_one().unwrap();
            }
        });
        registry
            .apply_anchored992(
                signed(source, WsfrTransitionKind982::Open, &issuer),
                &verifier,
            )
            .unwrap();
        let old = fs::read(registry.path(source)).unwrap();
        let reader = WsfrReader982 {
            intent_id: [196; 32],
            reader_key: reader_key.verifying_key().to_bytes(),
            generation: 1,
        };
        let op = signed(source, WsfrTransitionKind982::Register(reader), &reader_key);
        registry.apply(op).unwrap();
        let signed_next = fs::read(registry.path(source)).unwrap();
        fs::write(registry.path(source), &old).unwrap();
        verifier
            .commit_before_publish992(&op, &signed_next)
            .unwrap();
        assert_eq!(fs::read(registry.path(source)).unwrap(), old);
        assert_eq!(
            registry
                .apply_anchored992(op, &verifier)
                .unwrap()
                .live_intents,
            1
        );
        assert_eq!(fs::read(registry.path(source)).unwrap(), signed_next);
        worker.join().unwrap();
        drop(registry);
        fs::remove_dir_all(directory).unwrap();
        fs::remove_dir_all(anchor_dir).unwrap();
    }

    #[test]
    fn cont993_authenticated_head_recovers_lost_ack_before_different_transition() {
        use std::{net::TcpListener, thread, time::Duration};
        let issuer = key(41);
        let reader = key(42);
        let witness = key(43);
        let responder = key(44);
        let source = source(&issuer);
        let directory = temp("cont993-recovery-witness");
        let remote_dir = temp("cont993-recovery-remote");
        let mut registry = WitnessReaderRegistry982::open(&directory, witness.clone()).unwrap();
        registry
            .advance_issuer_trust986(None, 1, &[WsfrTrustedIssuer983::test_only(source)], &[])
            .unwrap();
        let server = crate::TcpWsfrSourceStateAnchorServer992::from_listener(
            TcpListener::bind("127.0.0.1:0").unwrap(),
            &remote_dir,
            witness.verifying_key().to_bytes(),
            responder.clone(),
        )
        .unwrap();
        let verifier = crate::TcpWsfrSourceStateAnchorVerifier992::new(
            server.local_addr().unwrap(),
            Duration::from_secs(3),
            witness.verifying_key().to_bytes(),
            responder.verifying_key().to_bytes(),
        )
        .unwrap();
        let worker = thread::spawn(move || {
            for _ in 0..7 {
                server.serve_one().unwrap();
            }
        });
        registry
            .apply_anchored992(
                signed(source, WsfrTransitionKind982::Open, &issuer),
                &verifier,
            )
            .unwrap();
        let previous = fs::read(registry.path(source)).unwrap();
        let intent = WsfrReader982 {
            intent_id: [45; 32],
            reader_key: reader.verifying_key().to_bytes(),
            generation: 1,
        };
        let registration = signed(source, WsfrTransitionKind982::Register(intent), &reader);
        registry.apply(registration).unwrap();
        let committed = fs::read(registry.path(source)).unwrap();
        fs::write(registry.path(source), &previous).unwrap();
        verifier
            .commit_before_publish992(&registration, &committed)
            .unwrap();
        let head = verifier.read_committed_head993(source, &witness).unwrap();
        assert_eq!(head.sequence, 2);
        assert_eq!(
            head.operation_digest,
            sha256(&encode_wsfr_operation982(&registration)).0
        );
        assert_eq!(head.predecessor_digest, sha256(&previous).0);
        assert_eq!(
            head.operation_bytes,
            encode_wsfr_operation982(&registration)
        );
        assert_eq!(head.signed_image, committed);
        assert!(registry.recover_anchored993(source, &verifier).unwrap());
        assert_eq!(fs::read(registry.path(source)).unwrap(), committed);
        assert_eq!(
            registry
                .apply_anchored992(
                    signed(source, WsfrTransitionKind982::Release(intent), &reader),
                    &verifier
                )
                .unwrap()
                .live_intents,
            0
        );
        registry
            .apply_anchored992(
                signed(source, WsfrTransitionKind982::Freeze, &issuer),
                &verifier,
            )
            .unwrap();
        assert_eq!(
            registry
                .apply_anchored992(
                    signed(source, WsfrTransitionKind982::Retire, &issuer),
                    &verifier
                )
                .unwrap()
                .phase,
            WsfrPhase982::Retired
        );
        worker.join().unwrap();
        drop(registry);
        fs::remove_dir_all(directory).unwrap();
        fs::remove_dir_all(remote_dir).unwrap();
    }

    #[test]
    fn cont993_recovery_refuses_to_replace_locally_newer_signed_intents() {
        use std::{net::TcpListener, thread, time::Duration};
        let issuer = key(51);
        let reader = key(52);
        let witness = key(53);
        let responder = key(54);
        let source = source(&issuer);
        let directory = temp("cont993-no-regression-witness");
        let remote_dir = temp("cont993-no-regression-remote");
        let mut registry = WitnessReaderRegistry982::open(&directory, witness.clone()).unwrap();
        registry
            .advance_issuer_trust986(None, 1, &[WsfrTrustedIssuer983::test_only(source)], &[])
            .unwrap();
        let server = crate::TcpWsfrSourceStateAnchorServer992::from_listener(
            TcpListener::bind("127.0.0.1:0").unwrap(),
            &remote_dir,
            witness.verifying_key().to_bytes(),
            responder.clone(),
        )
        .unwrap();
        let verifier = crate::TcpWsfrSourceStateAnchorVerifier992::new(
            server.local_addr().unwrap(),
            Duration::from_secs(3),
            witness.verifying_key().to_bytes(),
            responder.verifying_key().to_bytes(),
        )
        .unwrap();
        let worker = thread::spawn(move || {
            for _ in 0..2 {
                server.serve_one().unwrap();
            }
        });
        registry
            .apply_anchored992(
                signed(source, WsfrTransitionKind982::Open, &issuer),
                &verifier,
            )
            .unwrap();
        registry
            .apply(signed(
                source,
                WsfrTransitionKind982::Register(WsfrReader982 {
                    intent_id: [55; 32],
                    reader_key: reader.verifying_key().to_bytes(),
                    generation: 1,
                }),
                &reader,
            ))
            .unwrap();
        let image = fs::read(registry.path(source)).unwrap();
        assert!(registry.recover_anchored993(source, &verifier).is_err());
        assert_eq!(fs::read(registry.path(source)).unwrap(), image);
        worker.join().unwrap();
        drop(registry);
        fs::remove_dir_all(directory).unwrap();
        fs::remove_dir_all(remote_dir).unwrap();
    }

    #[test]
    fn cont989_independent_anchor_rejects_signed_witness_rollback_and_recovers_lost_ack() {
        let witness = key(232);
        let anchor_signer = key(233);
        let issuer = key(234);
        let original = source(&issuer);
        let witness_dir = temp("cont989-witness");
        let anchor_dir = temp("cont989-remote-anchor");
        let mut registry = WitnessReaderRegistry982::open(&witness_dir, witness.clone()).unwrap();
        registry
            .advance_issuer_trust986(None, 1, &[WsfrTrustedIssuer983::test_only(original)], &[])
            .unwrap();
        let original_bytes = fs::read(witness_dir.join(ISSUER_TRUST_FILE986)).unwrap();
        let old = registry.issuer_trust_head989().unwrap();
        let mut next_state = registry.read_issuer_trust986().unwrap().unwrap();
        next_state.trust_epoch = 2;
        let mut next_bytes = next_state.encode();
        next_bytes.extend_from_slice(&witness.sign(&next_bytes).to_bytes());
        let next = crate::WsfrTrustHead989::from_signed_snapshot(
            witness.verifying_key().to_bytes(),
            2,
            &next_bytes,
        )
        .unwrap();
        let anchor = crate::WsfrMonotoneAnchor989::bootstrap_admin989(
            &anchor_dir,
            anchor_signer.clone(),
            old,
        )
        .unwrap();
        drop(anchor);
        assert!(
            crate::WsfrMonotoneAnchor989::bootstrap_admin989(
                &anchor_dir,
                anchor_signer.clone(),
                old,
            )
            .is_err()
        );
        assert!(
            crate::WsfrMonotoneAnchor989::open_existing989(
                &anchor_dir,
                anchor_signer.clone(),
                witness.verifying_key().to_bytes(),
                witness.verifying_key().to_bytes(),
            )
            .is_err()
        );
        let mut anchor = crate::WsfrMonotoneAnchor989::open_existing989(
            &anchor_dir,
            anchor_signer.clone(),
            anchor_signer.verifying_key().to_bytes(),
            witness.verifying_key().to_bytes(),
        )
        .unwrap();
        let reader = crate::WsfrAnchorVerifier989::open_existing989(
            &anchor_dir,
            anchor_signer.verifying_key().to_bytes(),
            witness.verifying_key().to_bytes(),
        )
        .unwrap();
        assert!(
            registry
                .admits_issuer_at_independent_anchor989(original, &reader)
                .unwrap()
        );
        assert!(anchor.prepare989(old, old).is_err());
        anchor.prepare989(old, next).unwrap();
        anchor.prepare989(old, next).unwrap();
        assert!(reader.require_committed989(old).is_err());
        assert!(
            registry
                .recover_prepared_membership989(&mut anchor)
                .is_err()
        );
        registry
            .advance_issuer_trust986(Some(1), 2, &[], &[])
            .unwrap();
        assert_eq!(registry.issuer_trust_head989().unwrap(), next);
        assert!(
            registry
                .admits_issuer_at_independent_anchor989(original, &reader)
                .is_err()
        );
        drop(anchor);
        let mut anchor = crate::WsfrMonotoneAnchor989::open_existing989(
            &anchor_dir,
            anchor_signer.clone(),
            anchor_signer.verifying_key().to_bytes(),
            witness.verifying_key().to_bytes(),
        )
        .unwrap();
        assert_eq!(anchor.pending_recovery989().unwrap(), Some(next));
        registry
            .recover_prepared_membership989(&mut anchor)
            .unwrap();
        anchor.confirm989(next).unwrap();
        assert!(
            registry
                .admits_issuer_at_independent_anchor989(original, &reader)
                .unwrap()
        );
        let committed_bytes = fs::read(witness_dir.join(ISSUER_TRUST_FILE986)).unwrap();
        fs::write(witness_dir.join(ISSUER_TRUST_FILE986), &original_bytes).unwrap();
        assert_eq!(registry.issuer_trust_epoch986().unwrap(), Some(1));
        assert!(
            registry
                .admits_issuer_at_independent_anchor989(original, &reader)
                .is_err()
        );
        fs::write(witness_dir.join(ISSUER_TRUST_FILE986), &committed_bytes).unwrap();
        assert!(
            registry
                .admits_issuer_at_independent_anchor989(original, &reader)
                .unwrap()
        );
        assert!(
            crate::WsfrAnchorVerifier989::open_existing989(
                &anchor_dir,
                key(235).verifying_key().to_bytes(),
                witness.verifying_key().to_bytes(),
            )
            .is_err()
        );
        drop(reader);
        drop(anchor);
        drop(registry);
        fs::remove_dir_all(witness_dir).unwrap();
        fs::remove_dir_all(anchor_dir).unwrap();
    }

    #[test]
    fn cont988_anchored_membership_rotation_requires_full_signed_retirement_cohort() {
        use crate::{
            HistoricalTrustTransition860, IndependentSourceWitness979, ReplicaId,
            ReplicationBranchId, ReplicationClusterId, ReplicationPeerAuthPolicy,
            ReplicationPeerEvidence, ReplicationSourceIssue834, SignedReplicationPeerEvidence,
            TcpExternalFreshnessAuthority, historical_policy_transition_message860,
            replication_peer_evidence_signing_message,
        };
        use kernel_auth::{key_id, sign_trust_rotation};
        use kernel_types::RevisionId;
        use std::net::SocketAddr;
        use std::time::Duration;
        let old_key = key(220);
        let new_key = key(221);
        let witness_a_key = key(222);
        let witness_b_key = key(223);
        let cluster = ReplicationClusterId([220; 32]);
        let old_roots =
            kernel_auth::TrustRootSet::bootstrap(5, &[old_key.verifying_key().to_bytes()]).unwrap();
        let old_policy = ReplicationPeerAuthPolicy {
            cluster,
            trust_epoch: 5,
            peer_keys: [(
                ReplicaId::new(3),
                key_id(old_key.verifying_key().as_bytes()),
            )]
            .into(),
        };
        let next_policy = ReplicationPeerAuthPolicy {
            cluster,
            trust_epoch: 6,
            peer_keys: [(
                ReplicaId::new(3),
                key_id(new_key.verifying_key().as_bytes()),
            )]
            .into(),
        };
        let rotation =
            sign_trust_rotation(&old_key, 5, 6, vec![new_key.verifying_key().to_bytes()]).unwrap();
        let message =
            historical_policy_transition_message860(&old_policy, &next_policy, &rotation).unwrap();
        let transition = HistoricalTrustTransition860 {
            rotation,
            policy: next_policy.clone(),
            previous_signer: key_id(old_key.verifying_key().as_bytes()),
            previous_signature: old_key.sign(&message).to_bytes(),
            next_signer: key_id(new_key.verifying_key().as_bytes()),
            next_signature: new_key.sign(&message).to_bytes(),
        };
        let history = [transition.clone()];
        let signed_issue = |key: &SigningKey, epoch: u64, generation: u64| {
            let issue = ReplicationSourceIssue834 {
                origin: ReplicaId::new(3),
                branch: ReplicationBranchId::new(988),
                membership_epoch: epoch,
                source_generation: generation,
                checkpoint_revision: RevisionId::new(988_000 + generation),
                manifest_root: Sha256Digest([1; 32]),
                semantic_digest: Sha256Digest([2; 32]),
                physical_digest: Sha256Digest([3; 32]),
                retained_suffix_digest: Sha256Digest([4; 32]),
            };
            let evidence = ReplicationPeerEvidence::SourceIssue(issue);
            let signer = key_id(key.verifying_key().as_bytes());
            SignedReplicationPeerEvidence {
                trust_epoch: epoch,
                signer,
                evidence: evidence.clone(),
                signature: key
                    .sign(
                        &replication_peer_evidence_signing_message(
                            cluster, epoch, signer, &evidence,
                        )
                        .unwrap(),
                    )
                    .to_bytes(),
            }
        };
        let old_signed = signed_issue(&old_key, 5, 20);
        let next_signed = signed_issue(&new_key, 6, 21);
        let old_trust = WsfrTrustedIssuer983::from_verified_original(
            &old_roots,
            &old_policy,
            &old_signed,
            old_key.verifying_key().to_bytes(),
        )
        .unwrap();
        let next_roots = crate::verify_historical_trust_chain861(&old_roots, &old_policy, &history)
            .unwrap()
            .roots;
        let next_trust = WsfrTrustedIssuer983::from_verified_original(
            &next_roots,
            &next_policy,
            &next_signed,
            new_key.verifying_key().to_bytes(),
        )
        .unwrap();
        let prior_head = crate::verify_historical_trust_chain861(&old_roots, &old_policy, &[])
            .unwrap()
            .chain_digest;
        let next_head = crate::verify_historical_trust_chain861(&old_roots, &old_policy, &history)
            .unwrap()
            .chain_digest;
        let proof = WsfrAuthenticatedMembershipSuccessor988::sign(
            old_trust, next_trust, prior_head, next_head, &old_key, &new_key,
        )
        .unwrap();
        let verify = |proof: &WsfrAuthenticatedMembershipSuccessor988, next_head: Sha256Digest| {
            proof.verify_pinned_history988(
                &old_roots,
                &old_policy,
                &[],
                &history,
                &old_signed,
                &next_signed,
                prior_head,
                next_head,
            )
        };
        verify(&proof, next_head).unwrap();
        assert!(verify(&proof, Sha256Digest([0xAB; 32])).is_err());
        let mut forged = proof;
        forged.successor_signature[0] ^= 1;
        assert!(verify(&forged, next_head).is_err());
        assert!(
            proof
                .verify_pinned_history988(
                    &old_roots,
                    &old_policy,
                    &[],
                    &[],
                    &old_signed,
                    &next_signed,
                    prior_head,
                    next_head,
                )
                .is_err()
        );
        let old_source = old_trust.source();
        let dir_a = temp("cont988-witness-a");
        let dir_b = temp("cont988-witness-b");
        let mut a = WitnessReaderRegistry982::open(&dir_a, witness_a_key.clone()).unwrap();
        let mut b = WitnessReaderRegistry982::open(&dir_b, witness_b_key.clone()).unwrap();
        let open = signed(old_source, WsfrTransitionKind982::Open, &old_key);
        let freeze = signed(old_source, WsfrTransitionKind982::Freeze, &old_key);
        let retire = signed(old_source, WsfrTransitionKind982::Retire, &old_key);
        for reg in [&mut a, &mut b] {
            reg.advance_issuer_trust986(None, 1, &[old_trust], &[])
                .unwrap();
            reg.apply(open).unwrap();
            reg.apply(freeze).unwrap();
        }
        let retirement = WsfrRetirementProof982 {
            source: old_source,
            witness_set: Sha256Digest([0; 32]),
            signed_retire: retire,
            receipts: vec![a.apply(retire).unwrap(), b.apply(retire).unwrap()],
        };
        let wa =
            kernel_auth::TrustRootSet::bootstrap(1, &[witness_a_key.verifying_key().to_bytes()])
                .unwrap();
        let wb =
            kernel_auth::TrustRootSet::bootstrap(1, &[witness_b_key.verifying_key().to_bytes()])
                .unwrap();
        let peer_a = TcpExternalFreshnessAuthority::new(
            "127.0.0.1:23001".parse::<SocketAddr>().unwrap(),
            Duration::from_secs(1),
            Duration::from_secs(1),
        );
        let peer_b = TcpExternalFreshnessAuthority::new(
            "127.0.0.1:23002".parse::<SocketAddr>().unwrap(),
            Duration::from_secs(1),
            Duration::from_secs(1),
        );
        let mut mutable_a = peer_a.clone();
        let mut mutable_b = peer_b.clone();
        let enrollment = ReceiverWitnessEnrollment980::new(
            cluster,
            &[
                IndependentSourceWitness979 {
                    external: &mut mutable_a,
                    trust: &wa,
                },
                IndependentSourceWitness979 {
                    external: &mut mutable_b,
                    trust: &wb,
                },
            ],
        )
        .unwrap();
        let witnesses = [
            WsfrWitness982 {
                external: &peer_a,
                trust: &wa,
                pinned_signer: witness_a_key.verifying_key().to_bytes(),
            },
            WsfrWitness982 {
                external: &peer_b,
                trust: &wb,
                pinned_signer: witness_b_key.verifying_key().to_bytes(),
            },
        ];
        let mut retirement = retirement;
        retirement.witness_set = enrollment.commitment();
        retirement
            .verify_against_cohort988(&witnesses, &enrollment)
            .unwrap();
        let portable = retirement.encode988();
        assert_eq!(
            WsfrRetirementProof982::decode988(&portable, &witnesses, &enrollment).unwrap(),
            retirement
        );
        assert!(
            WsfrRetirementProof982::decode988(
                &portable[..portable.len() - 1],
                &witnesses,
                &enrollment
            )
            .is_err()
        );
        let mut corrupted = portable.clone();
        corrupted[55] ^= 1;
        assert!(WsfrRetirementProof982::decode988(&corrupted, &witnesses, &enrollment).is_err());
        let anchor_a_path = temp("cont989-anchor-a");
        let anchor_b_path = temp("cont989-anchor-b");
        let anchor_a_signer = key(224);
        let anchor_b_signer = key(225);
        let a_old_bytes = fs::read(dir_a.join(ISSUER_TRUST_FILE986)).unwrap();
        let mut anchor_a = crate::WsfrMonotoneAnchor989::bootstrap_admin989(
            &anchor_a_path,
            anchor_a_signer.clone(),
            a.issuer_trust_head989().unwrap(),
        )
        .unwrap();
        let mut anchor_b = crate::WsfrMonotoneAnchor989::bootstrap_admin989(
            &anchor_b_path,
            anchor_b_signer.clone(),
            b.issuer_trust_head989().unwrap(),
        )
        .unwrap();
        // A cross-anchor membership cutover cannot rely on WI87 + WR88 only.
        // Materialize the original Open/Freeze/Retire sequence on an independent
        // WS93 responder, with its own key and durable state directory.
        let start_remote = |witness: SigningKey, responder: SigningKey, requests: usize| {
            let directory = temp("cont994-cross-source-anchor");
            let server = crate::TcpWsfrSourceStateAnchorServer992::from_listener(
                std::net::TcpListener::bind("127.0.0.1:0").unwrap(),
                &directory,
                witness.verifying_key().to_bytes(),
                responder.clone(),
            )
            .unwrap();
            let verifier = crate::TcpWsfrSourceStateAnchorVerifier992::new(
                server.local_addr().unwrap(),
                Duration::from_secs(3),
                witness.verifying_key().to_bytes(),
                responder.verifying_key().to_bytes(),
            )
            .unwrap();
            let worker = std::thread::spawn(move || {
                for _ in 0..requests {
                    server.serve_one().unwrap();
                }
            });
            let mut state = RegistryState982 {
                source: old_source,
                phase: WsfrPhase982::Open,
                intents: BTreeMap::new(),
                history1010: History1010::default(),
                last_operation1010: [0; 32],
            };
            for op in [open, freeze, retire] {
                state.apply_operation1008(&op).unwrap();
                let mut signed_image = state.encode();
                signed_image.extend_from_slice(&witness.sign(&signed_image).to_bytes());
                verifier
                    .commit_before_publish992(&op, &signed_image)
                    .unwrap();
            }
            (verifier, worker, directory)
        };
        let (source_a, worker_a, source_dir_a) = start_remote(witness_a_key.clone(), key(226), 8);
        let (source_b, worker_b, source_dir_b) = start_remote(witness_b_key.clone(), key(227), 7);
        assert!(
            a.require_remote_retirement994(old_source, &source_b)
                .is_err()
        );
        a.require_remote_retirement994(old_source, &source_a)
            .unwrap();
        b.require_remote_retirement994(old_source, &source_b)
            .unwrap();
        let retired_a = fs::read(a.path(old_source)).unwrap();
        let mut stale = RegistryState982 {
            source: old_source,
            phase: WsfrPhase982::Open,
            intents: BTreeMap::new(),
            history1010: History1010::default(),
            last_operation1010: [0; 32],
        }
        .encode();
        stale.extend_from_slice(&witness_a_key.sign(&stale).to_bytes());
        fs::write(a.path(old_source), &stale).unwrap();
        assert!(
            a.require_remote_retirement994(old_source, &source_a)
                .is_err()
        );
        fs::write(a.path(old_source), &retired_a).unwrap();
        let mut incomplete = retirement.clone();
        incomplete.receipts.pop();
        assert!(
            a.advance_issuer_membership988(
                1,
                2,
                &proof,
                &incomplete,
                &witnesses,
                &enrollment,
                &old_roots,
                &old_policy,
                &[],
                &history,
                &old_signed,
                &next_signed,
                prior_head,
                next_head,
            )
            .is_err()
        );
        let staged = a
            .membership_candidate988(
                1,
                2,
                &proof,
                &retirement,
                &witnesses,
                &enrollment,
                &old_roots,
                &old_policy,
                &[],
                &history,
                &old_signed,
                &next_signed,
                prior_head,
                next_head,
            )
            .unwrap();
        let old_a_head = a.issuer_trust_head989().unwrap();
        let mut staged_image = staged.encode();
        staged_image.extend_from_slice(&a.signer.sign(&staged_image).to_bytes());
        let staged_head = crate::WsfrTrustHead989::from_signed_snapshot(
            a.signer.verifying_key().to_bytes(),
            2,
            &staged_image,
        )
        .unwrap();
        anchor_a.prepare989(old_a_head, staged_head).unwrap();
        assert!(
            a.recover_cross_anchored_membership995(old_source, &mut anchor_a, &source_a)
                .is_err()
        );
        a.persist_issuer_trust986(&staged).unwrap();
        assert!(
            a.admits_issuer_anchored989(next_trust.source(), &anchor_a)
                .is_err()
        );
        let witness_a_signer = a.signer.clone();
        drop(a);
        let mut a = WitnessReaderRegistry982::open(&dir_a, witness_a_signer).unwrap();
        assert!(
            a.recover_cross_anchored_membership995(old_source, &mut anchor_a, &source_b)
                .is_err()
        );
        assert!(
            a.recover_cross_anchored_membership995(old_source, &mut anchor_a, &source_a)
                .unwrap()
        );
        assert!(
            !a.recover_cross_anchored_membership995(old_source, &mut anchor_a, &source_a)
                .unwrap()
        );
        assert!(
            a.admits_issuer_anchored989(next_trust.source(), &anchor_a)
                .unwrap()
        );
        assert!(!b.admits_issuer986(next_trust.source()).unwrap());
        assert!(
            a.advance_issuer_membership988(
                2,
                3,
                &proof,
                &retirement,
                &witnesses,
                &enrollment,
                &old_roots,
                &old_policy,
                &[],
                &history,
                &old_signed,
                &next_signed,
                prior_head,
                next_head,
            )
            .is_err()
        );
        let evidence_b = WsfrMembershipEvidence996 {
            expected_epoch: 1,
            next_epoch: 2,
            proof: &proof,
            retirement: &retirement,
            witnesses: &witnesses,
            enrollment: &enrollment,
            independently_anchored_roots: &old_roots,
            independently_anchored_policy: &old_policy,
            predecessor_transitions: &[],
            successor_transitions: &history,
            predecessor_issue: &old_signed,
            successor_issue: &next_signed,
            pinned_predecessor_head: prior_head,
            pinned_successor_head: next_head,
            source_anchor: &source_b,
        };
        let retained_b_image = b.signed_membership_candidate996(&evidence_b).unwrap();
        let retained_b_directory = temp("cont996-independent-retained-image");
        let retained_b_path = retained_b_directory.join("signed-successor.wi87");
        let mut saved = File::create(&retained_b_path).unwrap();
        saved.write_all(&retained_b_image).unwrap();
        saved.sync_all().unwrap();
        drop(saved);
        File::open(&retained_b_directory)
            .unwrap()
            .sync_all()
            .unwrap();
        let b_old_trust_bytes = fs::read(dir_b.join(ISSUER_TRUST_FILE986)).unwrap();
        let retained_b_head = crate::WsfrTrustHead989::from_signed_snapshot(
            b.signer.verifying_key().to_bytes(),
            2,
            &retained_b_image,
        )
        .unwrap();
        anchor_b
            .prepare989(b.issuer_trust_head989().unwrap(), retained_b_head)
            .unwrap();
        let b_signer = b.signer.clone();
        drop(b);
        let mut b = WitnessReaderRegistry982::open(&dir_b, b_signer).unwrap();
        let retained_b_image = fs::read(&retained_b_path).unwrap();
        assert!(
            b.admits_issuer_anchored989(next_trust.source(), &anchor_b)
                .is_err()
        );
        assert!(
            b.recover_cross_anchored_membership995(old_source, &mut anchor_b, &source_b)
                .is_err()
        );
        let mut forged_b_image = retained_b_image.clone();
        forged_b_image[30] ^= 1;
        assert!(
            b.roll_forward_prepared_membership996(&evidence_b, &forged_b_image, &mut anchor_b,)
                .is_err()
        );
        assert_eq!(
            anchor_b.pending_recovery989().unwrap(),
            Some(retained_b_head)
        );
        assert!(
            b.roll_forward_prepared_membership996(&evidence_b, &retained_b_image, &mut anchor_b,)
                .is_ok()
        );
        assert!(anchor_b.pending_recovery989().unwrap().is_none());
        assert!(
            b.admits_issuer_anchored989(next_trust.source(), &anchor_b)
                .unwrap()
        );
        let advanced_b_bytes = fs::read(dir_b.join(ISSUER_TRUST_FILE986)).unwrap();
        fs::write(dir_b.join(ISSUER_TRUST_FILE986), &b_old_trust_bytes).unwrap();
        assert!(
            b.roll_forward_prepared_membership996(&evidence_b, &retained_b_image, &mut anchor_b,)
                .is_err()
        );
        fs::write(dir_b.join(ISSUER_TRUST_FILE986), &advanced_b_bytes).unwrap();
        assert!(
            b.roll_forward_prepared_membership996(&evidence_b, &retained_b_image, &mut anchor_b,)
                .is_err()
        );
        worker_a.join().unwrap();
        worker_b.join().unwrap();
        fs::remove_dir_all(source_dir_a).unwrap();
        fs::remove_dir_all(source_dir_b).unwrap();
        drop(anchor_a);
        drop(anchor_b);
        drop(a);
        drop(b);
        let reopened_a = WitnessReaderRegistry982::open(&dir_a, witness_a_key).unwrap();
        let reopened_b = WitnessReaderRegistry982::open(&dir_b, witness_b_key).unwrap();
        assert!(reopened_a.admits_issuer986(next_trust.source()).unwrap());
        assert!(reopened_b.admits_issuer986(next_trust.source()).unwrap());
        let anchor_a = crate::WsfrMonotoneAnchor989::open_existing989(
            &anchor_a_path,
            anchor_a_signer.clone(),
            anchor_a_signer.verifying_key().to_bytes(),
            reopened_a.signer.verifying_key().to_bytes(),
        )
        .unwrap();
        let anchor_b = crate::WsfrMonotoneAnchor989::open_existing989(
            &anchor_b_path,
            anchor_b_signer.clone(),
            anchor_b_signer.verifying_key().to_bytes(),
            reopened_b.signer.verifying_key().to_bytes(),
        )
        .unwrap();
        assert!(
            reopened_a
                .admits_issuer_anchored989(next_trust.source(), &anchor_a)
                .unwrap()
        );
        assert!(
            reopened_b
                .admits_issuer_anchored989(next_trust.source(), &anchor_b)
                .unwrap()
        );
        fs::write(dir_a.join(ISSUER_TRUST_FILE986), &a_old_bytes).unwrap();
        assert!(
            reopened_a
                .admits_issuer_anchored989(old_source, &anchor_a)
                .is_err()
        );
        assert!(
            reopened_a
                .admits_issuer_anchored989(next_trust.source(), &anchor_a)
                .is_err()
        );
        drop(anchor_a);
        drop(anchor_b);
        drop(reopened_a);
        drop(reopened_b);
        fs::remove_dir_all(anchor_a_path).unwrap();
        fs::remove_dir_all(anchor_b_path).unwrap();
        fs::remove_dir_all(retained_b_directory).unwrap();
        fs::remove_dir_all(dir_a).unwrap();
        fs::remove_dir_all(dir_b).unwrap();
    }

    #[test]
    fn cont987_authenticated_branch_successor_requires_retirement_and_prevents_fork() {
        let old_issuer = key(201);
        let next_issuer = key(202);
        let witness = key(203);
        let old = verified_branch_issue987(&old_issuer, 40, 9, 7);
        let next = verified_branch_issue987(&next_issuer, 40, 10, 7);
        let fork = verified_branch_issue987(&key(204), 40, 10, 7);
        let wrong_branch = verified_branch_issue987(&next_issuer, 41, 10, 7);
        let gap = verified_branch_issue987(&next_issuer, 40, 11, 7);
        let wrong_membership = verified_branch_issue987(&next_issuer, 40, 10, 8);
        assert!(
            WsfrAuthenticatedSuccessor987::sign(old, wrong_branch, &old_issuer, &next_issuer)
                .is_err()
        );
        assert!(WsfrAuthenticatedSuccessor987::sign(old, gap, &old_issuer, &next_issuer).is_err());
        assert!(
            WsfrAuthenticatedSuccessor987::sign(old, wrong_membership, &old_issuer, &next_issuer)
                .is_err()
        );
        assert!(
            WsfrAuthenticatedSuccessor987::sign(old, next, &next_issuer, &next_issuer).is_err()
        );
        let proof =
            WsfrAuthenticatedSuccessor987::sign(old, next, &old_issuer, &next_issuer).unwrap();
        proof.verify().unwrap();
        let mut tampered = proof;
        tampered.successor_signature[0] ^= 1;
        assert!(tampered.verify().is_err());
        let fork_proof =
            WsfrAuthenticatedSuccessor987::sign(old, fork, &old_issuer, &key(204)).unwrap();
        let dir = temp("successor");
        let mut registry = WitnessReaderRegistry982::open(&dir, witness.clone()).unwrap();
        registry
            .advance_issuer_trust986(None, 1, &[old], &[])
            .unwrap();
        assert!(
            registry
                .advance_issuer_trust986(Some(1), 2, &[next], &[])
                .is_err()
        );
        assert!(registry.advance_issuer_successor987(1, 2, &proof).is_err());
        registry
            .apply(signed(
                old.source(),
                WsfrTransitionKind982::Open,
                &old_issuer,
            ))
            .unwrap();
        assert!(registry.advance_issuer_successor987(1, 2, &proof).is_err());
        registry
            .apply(signed(
                old.source(),
                WsfrTransitionKind982::Freeze,
                &old_issuer,
            ))
            .unwrap();
        assert!(registry.advance_issuer_successor987(1, 2, &proof).is_err());
        registry
            .apply(signed(
                old.source(),
                WsfrTransitionKind982::Retire,
                &old_issuer,
            ))
            .unwrap();
        registry.advance_issuer_successor987(1, 2, &proof).unwrap();
        assert!(registry.admits_issuer986(next.source()).unwrap());
        assert!(registry.advance_issuer_successor987(2, 3, &proof).is_err());
        assert!(
            registry
                .advance_issuer_successor987(2, 3, &fork_proof)
                .is_err()
        );
        drop(registry);
        let reopened = WitnessReaderRegistry982::open(&dir, witness).unwrap();
        assert_eq!(reopened.issuer_trust_epoch986().unwrap(), Some(2));
        assert!(reopened.admits_issuer986(next.source()).unwrap());
        assert!(!reopened.admits_issuer986(fork.source()).unwrap());
        drop(reopened);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn cont987_partial_two_witness_successor_denies_unenrolled_witness_until_confirmed() {
        let old_issuer = key(205);
        let next_issuer = key(206);
        let old = verified_branch_issue987(&old_issuer, 42, 13, 8);
        let next = verified_branch_issue987(&next_issuer, 42, 14, 8);
        let proof =
            WsfrAuthenticatedSuccessor987::sign(old, next, &old_issuer, &next_issuer).unwrap();
        let a_dir = temp("successor-a");
        let b_dir = temp("successor-b");
        for (dir, signer) in [(&a_dir, key(207)), (&b_dir, key(208))] {
            let mut witness = WitnessReaderRegistry982::open(dir, signer).unwrap();
            witness
                .advance_issuer_trust986(None, 1, &[old], &[])
                .unwrap();
            witness
                .apply(signed(
                    old.source(),
                    WsfrTransitionKind982::Open,
                    &old_issuer,
                ))
                .unwrap();
            witness
                .apply(signed(
                    old.source(),
                    WsfrTransitionKind982::Freeze,
                    &old_issuer,
                ))
                .unwrap();
            witness
                .apply(signed(
                    old.source(),
                    WsfrTransitionKind982::Retire,
                    &old_issuer,
                ))
                .unwrap();
        }
        let mut a = WitnessReaderRegistry982::open(&a_dir, key(207)).unwrap();
        a.advance_issuer_successor987(1, 2, &proof).unwrap();
        let b = WitnessReaderRegistry982::open(&b_dir, key(208)).unwrap();
        assert!(a.admits_issuer986(next.source()).unwrap());
        assert!(!b.admits_issuer986(next.source()).unwrap());
        drop(b);
        drop(a);
        let mut b = WitnessReaderRegistry982::open(&b_dir, key(208)).unwrap();
        b.advance_issuer_successor987(1, 2, &proof).unwrap();
        assert!(b.admits_issuer986(next.source()).unwrap());
        drop(b);
        fs::remove_dir_all(a_dir).unwrap();
        fs::remove_dir_all(b_dir).unwrap();
    }

    #[test]
    fn cont987_sigkill_during_signed_branch_successor_preserves_canonical_chain() {
        use std::process::Command;
        use std::time::{Duration, Instant};
        let previous_key = key(215);
        let successor_key = key(216);
        let witness_key = key(217);
        let old = verified_branch_issue987(&previous_key, 987, 21, 3);
        let next = verified_branch_issue987(&successor_key, 987, 22, 3);
        let proof =
            WsfrAuthenticatedSuccessor987::sign(old, next, &previous_key, &successor_key).unwrap();
        if let Some(path) = std::env::var_os("CFMD_WSFR987_SUCCESSOR_CHILD") {
            let mut witness =
                WitnessReaderRegistry982::open(PathBuf::from(path), witness_key).unwrap();
            witness.advance_issuer_successor987(1, 2, &proof).unwrap();
            panic!("fault injection did not halt successor before return");
        }
        for step in ["write", "sync", "rename", "dirsync"] {
            let dir = temp(&format!("successor-crash-{step}"));
            let mut witness = WitnessReaderRegistry982::open(&dir, witness_key.clone()).unwrap();
            witness
                .advance_issuer_trust986(None, 1, &[old], &[])
                .unwrap();
            witness
                .apply(signed(
                    old.source(),
                    WsfrTransitionKind982::Open,
                    &previous_key,
                ))
                .unwrap();
            witness
                .apply(signed(
                    old.source(),
                    WsfrTransitionKind982::Freeze,
                    &previous_key,
                ))
                .unwrap();
            witness
                .apply(signed(
                    old.source(),
                    WsfrTransitionKind982::Retire,
                    &previous_key,
                ))
                .unwrap();
            drop(witness);
            let mut child = Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "wsfr982::tests::cont987_sigkill_during_signed_branch_successor_preserves_canonical_chain", "--nocapture"])
                .env("CFMD_WSFR987_SUCCESSOR_CHILD", &dir)
                .env("CFMD_WSFR986_CRASH_STEP", step)
                .spawn().unwrap();
            let start = Instant::now();
            while !dir.join("trust-boundary-reached").exists()
                && start.elapsed() < Duration::from_secs(10)
            {
                if child.try_wait().unwrap().is_some() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            let reached = dir.join("trust-boundary-reached").exists();
            let _ = child.kill();
            child.wait().unwrap();
            assert!(reached, "successor did not reach crash step {step}");
            let mut reopened = WitnessReaderRegistry982::open(&dir, witness_key.clone()).unwrap();
            let advanced = matches!(step, "rename" | "dirsync");
            assert_eq!(
                reopened.issuer_trust_epoch986().unwrap(),
                Some(if advanced { 2 } else { 1 })
            );
            assert_eq!(reopened.admits_issuer986(next.source()).unwrap(), advanced);
            if !advanced {
                reopened.advance_issuer_successor987(1, 2, &proof).unwrap();
            } else {
                assert!(reopened.advance_issuer_successor987(2, 3, &proof).is_err());
            }
            assert!(reopened.admits_issuer986(next.source()).unwrap());
            drop(reopened);
            fs::remove_dir_all(dir).unwrap();
        }
    }

    #[test]
    fn cont985_source_export_owner_survives_drop_and_blocks_retirement() {
        use crate::{
            IndependentSourceWitness979, ReceiverWitnessEnrollment980, ReplicaId,
            ReplicationBranchId, ReplicationClusterId, ReplicationPeerAuthPolicy,
            ReplicationPeerEvidence, ReplicationSourceIssue834, SignedReplicationPeerEvidence,
            TcpExternalFreshnessAuthority, TcpExternalFreshnessAuthorityServer,
            replication_peer_evidence_signing_message,
        };
        use kernel_types::RevisionId;
        use std::{net::TcpListener, thread, time::Duration};
        let issuer = key(91);
        let first_key = key(93);
        let second_key = key(94);
        let issuer_public = issuer.verifying_key().to_bytes();
        let trust = kernel_auth::TrustRootSet::bootstrap(1, &[issuer_public]).unwrap();
        let cluster = ReplicationClusterId([91; 32]);
        let policy = ReplicationPeerAuthPolicy {
            cluster,
            trust_epoch: 1,
            peer_keys: [(ReplicaId::new(1), key_id(&issuer_public))].into(),
        };
        let original = ReplicationSourceIssue834 {
            origin: ReplicaId::new(1),
            branch: ReplicationBranchId::new(985),
            membership_epoch: 1,
            source_generation: 2,
            checkpoint_revision: RevisionId::new(985_001),
            manifest_root: Sha256Digest([91; 32]),
            semantic_digest: Sha256Digest([92; 32]),
            physical_digest: Sha256Digest([93; 32]),
            retained_suffix_digest: Sha256Digest([94; 32]),
        };
        let evidence = ReplicationPeerEvidence::SourceIssue(original);
        let signed = SignedReplicationPeerEvidence {
            trust_epoch: 1,
            signer: key_id(&issuer_public),
            evidence: evidence.clone(),
            signature: issuer
                .sign(
                    &replication_peer_evidence_signing_message(
                        cluster,
                        1,
                        key_id(&issuer_public),
                        &evidence,
                    )
                    .unwrap(),
                )
                .to_bytes(),
        };
        let source =
            WsfrSource982::from_verified_original(&trust, &policy, &signed, issuer_public).unwrap();
        let anchor =
            WsfrTrustedIssuer983::from_verified_original(&trust, &policy, &signed, issuer_public)
                .unwrap();
        let path_a = temp("cont985-export-a");
        let path_b = temp("cont985-export-b");
        let server_a = TcpExternalFreshnessAuthorityServer::from_listener(
            TcpListener::bind("127.0.0.1:0").unwrap(),
            &path_a,
            first_key.clone(),
        )
        .unwrap()
        .bootstrap_wsfr_trusted_issuers986(vec![anchor])
        .unwrap()
        .attach_wsfr_test_remote_anchor990();
        let server_b = TcpExternalFreshnessAuthorityServer::from_listener(
            TcpListener::bind("127.0.0.1:0").unwrap(),
            &path_b,
            second_key.clone(),
        )
        .unwrap()
        .bootstrap_wsfr_trusted_issuers986(vec![anchor])
        .unwrap()
        .attach_wsfr_test_remote_anchor990();
        let first = TcpExternalFreshnessAuthority::new(
            server_a.local_addr().unwrap(),
            Duration::from_secs(2),
            Duration::from_secs(2),
        );
        let second = TcpExternalFreshnessAuthority::new(
            server_b.local_addr().unwrap(),
            Duration::from_secs(2),
            Duration::from_secs(2),
        );
        let first_worker = thread::spawn(move || {
            for _ in 0..4 {
                let _ = server_a.serve_one();
            }
        });
        let second_worker = thread::spawn(move || {
            for _ in 0..3 {
                let _ = server_b.serve_one();
            }
        });
        let first_trust =
            kernel_auth::TrustRootSet::bootstrap(7, &[first_key.verifying_key().to_bytes()])
                .unwrap();
        let second_trust =
            kernel_auth::TrustRootSet::bootstrap(7, &[second_key.verifying_key().to_bytes()])
                .unwrap();
        let mut first_client = first.clone();
        let mut second_client = second.clone();
        let enrollment = ReceiverWitnessEnrollment980::new(
            cluster,
            &[
                IndependentSourceWitness979 {
                    external: &mut first_client,
                    trust: &first_trust,
                },
                IndependentSourceWitness979 {
                    external: &mut second_client,
                    trust: &second_trust,
                },
            ],
        )
        .unwrap();
        let witnesses = [
            WsfrWitness982 {
                external: &first,
                trust: &first_trust,
                pinned_signer: first_key.verifying_key().to_bytes(),
            },
            WsfrWitness982 {
                external: &second,
                trust: &second_trust,
                pinned_signer: second_key.verifying_key().to_bytes(),
            },
        ];
        open_witness_source982(&witnesses, &enrollment, source, &issuer).unwrap();
        assert!(
            WsfrSourceExportSession985::register(
                &witnesses,
                &enrollment,
                &trust,
                &policy,
                &signed,
                key(96),
                [96; 32],
            )
            .is_err()
        );
        let owner = WsfrSourceExportSession985::register(
            &witnesses,
            &enrollment,
            &trust,
            &policy,
            &signed,
            issuer.clone(),
            [95; 32],
        )
        .unwrap();
        owner.verify_original_issue(&original).unwrap();
        let mut counterfeit = original;
        counterfeit.physical_digest.0[0] ^= 1;
        assert!(owner.verify_original_issue(&counterfeit).is_err());
        drop(owner);
        freeze_witness_source982(&witnesses, &enrollment, source, &issuer).unwrap();
        assert!(retire_witness_source982(&witnesses, &enrollment, source, &issuer).is_err());
        first_worker.join().unwrap();
        second_worker.join().unwrap();
        let registry_a = WitnessReaderRegistry982::open(&path_a, first_key).unwrap();
        let registry_b = WitnessReaderRegistry982::open(&path_b, second_key).unwrap();
        assert_eq!(registry_a.observe(source).unwrap().unwrap().live_intents, 1);
        assert_eq!(registry_b.observe(source).unwrap().unwrap().live_intents, 1);
        drop(registry_a);
        drop(registry_b);
        fs::remove_dir_all(path_a).unwrap();
        fs::remove_dir_all(path_b).unwrap();
    }

    #[test]
    fn cont983_signed_old_register_receipt_cannot_admit_different_reader() {
        let issuer = key(70);
        let reader = key(71);
        let witness = key(72);
        let source = source(&issuer);
        let dir = temp("request-bound-replay");
        let mut registry = WitnessReaderRegistry982::open(&dir, witness.clone()).unwrap();
        let open = signed(source, WsfrTransitionKind982::Open, &issuer);
        let open_receipt = registry.apply(open).unwrap();
        open_receipt
            .verify_for_operation(witness.verifying_key().to_bytes(), &open)
            .unwrap();
        let one = signed(
            source,
            WsfrTransitionKind982::Register(WsfrReader982 {
                intent_id: [73; 32],
                reader_key: reader.verifying_key().to_bytes(),
                generation: 1,
            }),
            &reader,
        );
        let other = signed(
            source,
            WsfrTransitionKind982::Register(WsfrReader982 {
                intent_id: [74; 32],
                reader_key: reader.verifying_key().to_bytes(),
                generation: 1,
            }),
            &reader,
        );
        let valid = registry.apply(one).unwrap();
        valid
            .verify_for_operation(witness.verifying_key().to_bytes(), &one)
            .unwrap();
        assert_eq!(valid.phase, WsfrPhase982::Open);
        assert_eq!(valid.live_intents, 1);
        assert!(
            valid
                .verify_for_operation(witness.verifying_key().to_bytes(), &other)
                .is_err()
        );
        assert!(
            open_receipt
                .verify_for_operation(witness.verifying_key().to_bytes(), &one)
                .is_err()
        );
        let mut altered = valid;
        altered.request_digest.0[0] ^= 1;
        assert!(altered.verify(witness.verifying_key().to_bytes()).is_err());
        drop(registry);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn cont983_untrusted_issuer_cannot_self_open_and_signed_authority_pin_is_exact() {
        use crate::{
            ReplicaId, ReplicationBranchId, ReplicationClusterId, ReplicationPeerAuthPolicy,
            ReplicationPeerEvidence, ReplicationSourceIssue834, SignedReplicationPeerEvidence,
            TcpExternalFreshnessAuthority, TcpExternalFreshnessAuthorityServer,
            replication_peer_evidence_signing_message,
        };
        use kernel_types::RevisionId;
        use std::{net::TcpListener, thread, time::Duration};
        let issuer = key(61);
        let witness = key(62);
        let issuer_public = issuer.verifying_key().to_bytes();
        let trust = kernel_auth::TrustRootSet::bootstrap(1, &[issuer_public]).unwrap();
        let cluster = ReplicationClusterId([17; 32]);
        let policy = ReplicationPeerAuthPolicy {
            cluster,
            trust_epoch: 1,
            peer_keys: [(ReplicaId::new(1), key_id(&issuer_public))].into(),
        };
        let issue = ReplicationSourceIssue834 {
            origin: ReplicaId::new(1),
            branch: ReplicationBranchId::new(983),
            membership_epoch: 1,
            source_generation: 3,
            checkpoint_revision: RevisionId::new(983_001),
            manifest_root: Sha256Digest([1; 32]),
            semantic_digest: Sha256Digest([2; 32]),
            physical_digest: Sha256Digest([3; 32]),
            retained_suffix_digest: Sha256Digest([4; 32]),
        };
        let evidence = ReplicationPeerEvidence::SourceIssue(issue);
        let message = replication_peer_evidence_signing_message(
            cluster,
            1,
            key_id(&issuer_public),
            &evidence,
        )
        .unwrap();
        let original = SignedReplicationPeerEvidence {
            trust_epoch: 1,
            signer: key_id(&issuer_public),
            evidence,
            signature: issuer.sign(&message).to_bytes(),
        };
        let anchor =
            WsfrTrustedIssuer983::from_verified_original(&trust, &policy, &original, issuer_public)
                .unwrap();
        let mut tampered = original.clone();
        tampered.signature[0] ^= 1;
        assert!(WsfrTrustedIssuer983::from_verified_original(
            &trust, &policy, &tampered, issuer_public,
        ).is_err());
        assert!(
            WsfrTrustedIssuer983::from_verified_original(
                &trust,
                &policy,
                &original,
                key(63).verifying_key().to_bytes(),
            )
            .is_err()
        );
        let dir = temp("untrusted-wsfr");
        let untrusted = TcpExternalFreshnessAuthorityServer::from_listener(
            TcpListener::bind("127.0.0.1:0").unwrap(),
            &dir,
            witness.clone(),
        )
        .unwrap();
        let endpoint = untrusted.local_addr().unwrap();
        let client = TcpExternalFreshnessAuthority::new(
            endpoint,
            Duration::from_secs(2),
            Duration::from_secs(2),
        );
        let worker = thread::spawn(move || untrusted.serve_one());
        let open = signed(anchor.source(), WsfrTransitionKind982::Open, &issuer);
        assert!(
            client
                .wsfr982_transition(&open, witness.verifying_key().to_bytes())
                .is_err()
        );
        assert!(worker.join().unwrap().is_err());
        let registry = WitnessReaderRegistry982::open(&dir, witness.clone()).unwrap();
        assert!(registry.observe(anchor.source()).unwrap().is_none());
        drop(registry);
        let trusted = TcpExternalFreshnessAuthorityServer::from_listener(
            TcpListener::bind("127.0.0.1:0").unwrap(),
            &dir,
            witness.clone(),
        )
        .unwrap()
        .bootstrap_wsfr_trusted_issuers986(vec![anchor])
        .unwrap()
        .attach_wsfr_test_remote_anchor990();
        let client = TcpExternalFreshnessAuthority::new(
            trusted.local_addr().unwrap(),
            Duration::from_secs(2),
            Duration::from_secs(2),
        );
        let worker = thread::spawn(move || trusted.serve_one());
        let receipt = client
            .wsfr982_transition(&open, witness.verifying_key().to_bytes())
            .unwrap();
        assert_eq!(receipt.phase, WsfrPhase982::Open);
        worker.join().unwrap().unwrap();
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn cont990_tcp_witness_requires_pinned_remote_anchor_and_rejects_pending_head() {
        use crate::{TcpExternalFreshnessAuthorityServer, WsfrTrustHead989};
        use std::{net::TcpListener, thread, time::Duration};
        let issuer = key(208);
        let witness = key(209);
        let anchor_signer = key(210);
        let responder = key(211);
        let original = source(&issuer);
        let witness_dir = temp("cont990-admission-witness");
        let anchor_dir = temp("cont990-independent-anchor");
        let mut registry = WitnessReaderRegistry982::open(&witness_dir, witness.clone()).unwrap();
        registry
            .advance_issuer_trust986(None, 1, &[WsfrTrustedIssuer983::test_only(original)], &[])
            .unwrap();
        let head = registry.issuer_trust_head989().unwrap();
        drop(registry);
        let mut authority = crate::WsfrMonotoneAnchor989::bootstrap_admin989(
            &anchor_dir,
            anchor_signer.clone(),
            head,
        )
        .unwrap();
        let anchor_server = crate::TcpWsfrAnchorReadServer990::from_listener(
            TcpListener::bind("127.0.0.1:0").unwrap(),
            &anchor_dir,
            anchor_signer.verifying_key().to_bytes(),
            witness.verifying_key().to_bytes(),
            responder.clone(),
        )
        .unwrap();
        let remote_endpoint = anchor_server.local_addr().unwrap();
        let anchor_worker = thread::spawn(move || {
            for _ in 0..4 {
                anchor_server.serve_one().unwrap();
            }
        });
        let unsafe_server = TcpExternalFreshnessAuthorityServer::from_listener(
            TcpListener::bind("127.0.0.1:0").unwrap(),
            &witness_dir,
            witness.clone(),
        )
        .unwrap();
        let unsafe_client = TcpExternalFreshnessAuthority::new(
            unsafe_server.local_addr().unwrap(),
            Duration::from_secs(2),
            Duration::from_secs(2),
        );
        let open = signed(original, WsfrTransitionKind982::Open, &issuer);
        let worker = thread::spawn(move || unsafe_server.serve_one());
        assert!(
            unsafe_client
                .wsfr982_transition(&open, witness.verifying_key().to_bytes())
                .is_err()
        );
        assert!(worker.join().unwrap().is_err());
        let verifier = crate::TcpWsfrAnchorReadVerifier990::new(
            remote_endpoint,
            Duration::from_secs(2),
            anchor_signer.verifying_key().to_bytes(),
            witness.verifying_key().to_bytes(),
            responder.verifying_key().to_bytes(),
        )
        .unwrap();
        let source_server = crate::TcpWsfrSourceStateAnchorServer992::from_listener(
            TcpListener::bind("127.0.0.1:0").unwrap(),
            anchor_dir.with_extension("ws82-source"),
            witness.verifying_key().to_bytes(),
            responder.clone(),
        )
        .unwrap();
        let source_endpoint = source_server.local_addr().unwrap();
        let source_worker = thread::spawn(move || source_server.serve_one());
        let source_verifier = crate::TcpWsfrSourceStateAnchorVerifier992::new(
            source_endpoint,
            Duration::from_secs(2),
            witness.verifying_key().to_bytes(),
            responder.verifying_key().to_bytes(),
        )
        .unwrap();
        let server = TcpExternalFreshnessAuthorityServer::from_listener(
            TcpListener::bind("127.0.0.1:0").unwrap(),
            &witness_dir,
            witness.clone(),
        )
        .unwrap()
        .with_wsfr_remote_anchor990(verifier)
        .unwrap()
        .with_wsfr_source_anchor992(source_verifier)
        .unwrap();
        let client = TcpExternalFreshnessAuthority::new(
            server.local_addr().unwrap(),
            Duration::from_secs(2),
            Duration::from_secs(2),
        );
        let worker = thread::spawn(move || {
            server.serve_one().unwrap();
            assert!(server.serve_one().is_err());
        });
        client
            .wsfr982_transition(&open, witness.verifying_key().to_bytes())
            .unwrap();
        let next =
            WsfrTrustHead989::from_signed_snapshot(witness.verifying_key().to_bytes(), 2, &{
                let mut bytes = b"WSFR-CONT990-PENDING".to_vec();
                bytes.extend_from_slice(&2_u64.to_le_bytes());
                let signature = witness.sign(&bytes).to_bytes();
                bytes.extend_from_slice(&signature);
                bytes
            })
            .unwrap();
        authority.prepare989(head, next).unwrap();
        assert!(
            client
                .wsfr982_transition(&open, witness.verifying_key().to_bytes())
                .is_err()
        );
        worker.join().unwrap();
        source_worker.join().unwrap().unwrap();
        anchor_worker.join().unwrap();
        drop(authority);
        fs::remove_dir_all(witness_dir).unwrap();
        fs::remove_dir_all(anchor_dir).unwrap();
    }

    #[test]
    fn cont982_witness_registry_freeze_blocks_partially_registered_reader_and_recovers() {
        let issuer = key(11);
        let reader_key = key(12);
        let witness_a = key(13);
        let witness_b = key(14);
        let source = source(&issuer);
        let reader = WsfrReader982 {
            intent_id: [77; 32],
            reader_key: reader_key.verifying_key().to_bytes(),
            generation: 1,
        };
        let path_a = temp("a");
        let path_b = temp("b");
        let mut a = WitnessReaderRegistry982::open(&path_a, witness_a.clone()).unwrap();
        let mut b = WitnessReaderRegistry982::open(&path_b, witness_b.clone()).unwrap();
        for reg in [&mut a, &mut b] {
            reg.apply(signed(source, WsfrTransitionKind982::Open, &issuer))
                .unwrap();
        }
        let register = signed(source, WsfrTransitionKind982::Register(reader), &reader_key);
        a.apply(register).unwrap();
        a.apply(register).unwrap();
        let frozen = a
            .apply(signed(source, WsfrTransitionKind982::Freeze, &issuer))
            .unwrap();
        assert_eq!(frozen.live_intents, 1);
        assert!(
            a.apply(signed(source, WsfrTransitionKind982::Retire, &issuer))
                .is_err()
        );
        b.apply(signed(source, WsfrTransitionKind982::Freeze, &issuer))
            .unwrap();
        assert!(b.apply(register).is_err());
        let spoof = SignedWsfrTransition982 {
            signature: [0; 64],
            ..signed(source, WsfrTransitionKind982::Release(reader), &reader_key)
        };
        assert!(a.apply(spoof).is_err());
        a.apply(signed(
            source,
            WsfrTransitionKind982::Release(reader),
            &reader_key,
        ))
        .unwrap();
        a.apply(signed(source, WsfrTransitionKind982::Retire, &issuer))
            .unwrap();
        assert!(a.apply(register).is_err());
        drop(a);
        drop(b);
        let reopened = WitnessReaderRegistry982::open(&path_a, witness_a.clone()).unwrap();
        let receipt = reopened.observe(source).unwrap().unwrap();
        assert_eq!(receipt.phase, WsfrPhase982::Retired);
        assert_eq!(receipt.live_intents, 0);
        receipt
            .verify(witness_a.verifying_key().to_bytes())
            .unwrap();
        assert!(
            receipt
                .verify(witness_b.verifying_key().to_bytes())
                .is_err()
        );
        drop(reopened);
        fs::remove_dir_all(&path_a).unwrap();
        fs::remove_dir_all(&path_b).unwrap();
    }

    #[test]
    fn cont982_witness_registry_cannot_accept_corrupt_tail_or_rebind_same_intent() {
        let issuer = key(21);
        let reader_a = key(22);
        let reader_b = key(23);
        let witness = key(24);
        let source = source(&issuer);
        let path = temp("corrupt");
        let mut registry = WitnessReaderRegistry982::open(&path, witness.clone()).unwrap();
        registry
            .apply(signed(source, WsfrTransitionKind982::Open, &issuer))
            .unwrap();
        let intent_id = [45; 32];
        let a = WsfrReader982 {
            intent_id,
            reader_key: reader_a.verifying_key().to_bytes(),
            generation: 1,
        };
        let b = WsfrReader982 {
            intent_id,
            reader_key: reader_b.verifying_key().to_bytes(),
            generation: 1,
        };
        registry
            .apply(signed(
                source,
                WsfrTransitionKind982::Register(a),
                &reader_a,
            ))
            .unwrap();
        assert!(
            registry
                .apply(signed(
                    source,
                    WsfrTransitionKind982::Register(b),
                    &reader_b
                ))
                .is_err()
        );
        registry
            .apply(signed(source, WsfrTransitionKind982::Release(a), &reader_a))
            .unwrap();
        assert!(
            registry
                .apply(signed(
                    source,
                    WsfrTransitionKind982::Register(a),
                    &reader_a
                ))
                .is_err()
        );
        let state_path = registry.path(source);
        drop(registry);
        let mut bytes = fs::read(&state_path).unwrap();
        bytes.push(0);
        fs::write(&state_path, bytes).unwrap();
        let registry = WitnessReaderRegistry982::open(&path, witness).unwrap();
        assert!(registry.observe(source).is_err());
        drop(registry);
        fs::remove_dir_all(path).unwrap();
    }
    #[test]
    fn cont986_durable_issuer_trust_cold_restart_rejects_stale_and_unauthorized() {
        let issuer = key(130);
        let witness = key(131);
        let trusted = source(&issuer);
        let mut untrusted = trusted;
        untrusted.lineage[0] ^= 1;
        let dir = temp("issuer-cold-restart");
        let mut registry = WitnessReaderRegistry982::open(&dir, witness.clone()).unwrap();
        assert_eq!(registry.issuer_trust_epoch986().unwrap(), None);
        assert!(!registry.admits_issuer986(trusted).unwrap());
        assert!(
            registry
                .advance_issuer_trust986(
                    Some(1),
                    2,
                    &[WsfrTrustedIssuer983::test_only(trusted)],
                    &[]
                )
                .is_err()
        );
        registry
            .advance_issuer_trust986(None, 1, &[WsfrTrustedIssuer983::test_only(trusted)], &[])
            .unwrap();
        assert!(registry.admits_issuer986(trusted).unwrap());
        assert!(!registry.admits_issuer986(untrusted).unwrap());
        assert!(
            registry
                .advance_issuer_trust986(
                    None,
                    1,
                    &[WsfrTrustedIssuer983::test_only(untrusted)],
                    &[]
                )
                .is_err()
        );
        drop(registry);
        let mut reopened = WitnessReaderRegistry982::open(&dir, witness.clone()).unwrap();
        assert_eq!(reopened.issuer_trust_epoch986().unwrap(), Some(1));
        assert!(reopened.admits_issuer986(trusted).unwrap());
        assert!(!reopened.admits_issuer986(untrusted).unwrap());
        assert!(
            reopened
                .advance_issuer_trust986(
                    Some(0),
                    2,
                    &[WsfrTrustedIssuer983::test_only(untrusted)],
                    &[]
                )
                .is_err()
        );
        assert!(
            reopened
                .advance_issuer_trust986(
                    Some(1),
                    2,
                    &[WsfrTrustedIssuer983::test_only(untrusted)],
                    &[]
                )
                .is_err()
        );
        reopened
            .advance_issuer_trust986(Some(1), 2, &[], &[])
            .unwrap();
        assert!(reopened.admits_issuer986(trusted).unwrap());
        assert!(!reopened.admits_issuer986(untrusted).unwrap());
        drop(reopened);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn cont986_revocation_requires_retired_source_and_never_reenables_old_pin() {
        let issuer = key(132);
        let reader_signer = key(133);
        let witness = key(134);
        let source = source(&issuer);
        let reader = WsfrReader982 {
            intent_id: [135; 32],
            reader_key: reader_signer.verifying_key().to_bytes(),
            generation: 1,
        };
        let dir = temp("issuer-revocation");
        let mut registry = WitnessReaderRegistry982::open(&dir, witness.clone()).unwrap();
        registry
            .advance_issuer_trust986(None, 1, &[WsfrTrustedIssuer983::test_only(source)], &[])
            .unwrap();
        assert!(
            registry
                .advance_issuer_trust986(Some(1), 2, &[], &[source])
                .is_err()
        );
        registry
            .apply(signed(source, WsfrTransitionKind982::Open, &issuer))
            .unwrap();
        registry
            .apply(signed(
                source,
                WsfrTransitionKind982::Register(reader),
                &reader_signer,
            ))
            .unwrap();
        registry
            .apply(signed(source, WsfrTransitionKind982::Freeze, &issuer))
            .unwrap();
        assert!(
            registry
                .advance_issuer_trust986(Some(1), 2, &[], &[source])
                .is_err()
        );
        registry
            .apply(signed(
                source,
                WsfrTransitionKind982::Release(reader),
                &reader_signer,
            ))
            .unwrap();
        registry
            .apply(signed(source, WsfrTransitionKind982::Retire, &issuer))
            .unwrap();
        registry
            .advance_issuer_trust986(Some(1), 2, &[], &[source])
            .unwrap();
        assert!(!registry.admits_issuer986(source).unwrap());
        assert!(
            registry
                .advance_issuer_trust986(
                    Some(2),
                    3,
                    &[WsfrTrustedIssuer983::test_only(source)],
                    &[]
                )
                .is_err()
        );
        assert!(
            registry
                .advance_issuer_trust986(Some(1), 3, &[], &[])
                .is_err()
        );
        drop(registry);
        let reopened = WitnessReaderRegistry982::open(&dir, witness).unwrap();
        assert_eq!(reopened.issuer_trust_epoch986().unwrap(), Some(2));
        assert!(!reopened.admits_issuer986(source).unwrap());
        drop(reopened);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn cont986_corrupted_issuer_trust_is_fail_closed_after_restart() {
        let issuer = key(136);
        let witness = key(137);
        let source = source(&issuer);
        let dir = temp("issuer-corruption");
        let mut registry = WitnessReaderRegistry982::open(&dir, witness.clone()).unwrap();
        registry
            .advance_issuer_trust986(None, 1, &[WsfrTrustedIssuer983::test_only(source)], &[])
            .unwrap();
        drop(registry);
        let path = dir.join(ISSUER_TRUST_FILE986);
        let mut bytes = fs::read(&path).unwrap();
        bytes[14] ^= 1;
        fs::write(&path, bytes).unwrap();
        let mut reopened = WitnessReaderRegistry982::open(&dir, witness).unwrap();
        assert!(reopened.admits_issuer986(source).is_err());
        assert!(
            reopened
                .advance_issuer_trust986(Some(1), 2, &[], &[])
                .is_err()
        );
        drop(reopened);
        fs::remove_dir_all(dir).unwrap();
    }
}

#[cfg(test)]
mod tcp_tests {
    use super::*;
    use crate::{TcpExternalFreshnessAuthority, TcpExternalFreshnessAuthorityServer};
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::{net::TcpListener, thread, time::Duration};
    static SEQ: AtomicU64 = AtomicU64::new(1);
    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "cfmd-wsfr982-tcp-{name}-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }
    fn key(n: u8) -> SigningKey {
        SigningKey::from_bytes(&[n; 32])
    }
    fn signed(
        s: WsfrSource982,
        k: WsfrTransitionKind982,
        signer: &SigningKey,
    ) -> SignedWsfrTransition982 {
        SignedWsfrTransition982::sign(s, k, signer).unwrap()
    }
    #[test]
    fn cont982_two_tcp_witnesses_partial_intent_freeze_release_and_cold_reopen() {
        let issuer = key(31);
        let reader_key = key(32);
        let witness_a = key(33);
        let witness_b = key(34);
        let s = WsfrSource982 {
            lineage: [66; 32],
            epoch: 3,
            issuer_key: issuer.verifying_key().to_bytes(),
        };
        let r = WsfrReader982 {
            intent_id: [88; 32],
            reader_key: reader_key.verifying_key().to_bytes(),
            generation: 1,
        };
        let d_a = temp("a");
        let d_b = temp("b");
        let server_a = TcpExternalFreshnessAuthorityServer::from_listener(
            TcpListener::bind("127.0.0.1:0").unwrap(),
            &d_a,
            witness_a.clone(),
        )
        .unwrap()
        .bootstrap_wsfr_test_source986(s);
        let server_b = TcpExternalFreshnessAuthorityServer::from_listener(
            TcpListener::bind("127.0.0.1:0").unwrap(),
            &d_b,
            witness_b.clone(),
        )
        .unwrap()
        .bootstrap_wsfr_test_source986(s);
        let connect_a = TcpExternalFreshnessAuthority::new(
            server_a.local_addr().unwrap(),
            Duration::from_secs(2),
            Duration::from_secs(2),
        );
        let connect_b = TcpExternalFreshnessAuthority::new(
            server_b.local_addr().unwrap(),
            Duration::from_secs(2),
            Duration::from_secs(2),
        );
        let handle_a = thread::spawn(move || {
            for _ in 0..6 {
                let _ = server_a.serve_one();
            }
        });
        let handle_b = thread::spawn(move || {
            for _ in 0..4 {
                let _ = server_b.serve_one();
            }
        });
        let a = witness_a.verifying_key().to_bytes();
        let b = witness_b.verifying_key().to_bytes();
        let open = signed(s, WsfrTransitionKind982::Open, &issuer);
        connect_a.wsfr982_transition(&open, a).unwrap();
        connect_b.wsfr982_transition(&open, b).unwrap();
        connect_a
            .wsfr982_transition(
                &signed(s, WsfrTransitionKind982::Register(r), &reader_key),
                a,
            )
            .unwrap();
        let frozen_a = connect_a
            .wsfr982_transition(&signed(s, WsfrTransitionKind982::Freeze, &issuer), a)
            .unwrap();
        assert_eq!(frozen_a.live_intents, 1);
        assert!(
            connect_a
                .wsfr982_transition(&signed(s, WsfrTransitionKind982::Retire, &issuer), a)
                .is_err()
        );
        connect_b
            .wsfr982_transition(&signed(s, WsfrTransitionKind982::Freeze, &issuer), b)
            .unwrap();
        assert!(
            connect_b
                .wsfr982_transition(
                    &signed(s, WsfrTransitionKind982::Register(r), &reader_key),
                    b
                )
                .is_err()
        );
        connect_a
            .wsfr982_transition(
                &signed(s, WsfrTransitionKind982::Release(r), &reader_key),
                a,
            )
            .unwrap();
        let retired = connect_a
            .wsfr982_transition(&signed(s, WsfrTransitionKind982::Retire, &issuer), a)
            .unwrap();
        assert_eq!(retired.phase, WsfrPhase982::Retired);
        assert!(
            connect_b
                .wsfr982_transition(&signed(s, WsfrTransitionKind982::Retire, &issuer), b)
                .is_ok()
        );
        handle_a.join().unwrap();
        handle_b.join().unwrap();
        let reopened = WitnessReaderRegistry982::open(&d_a, witness_a).unwrap();
        assert_eq!(
            reopened.observe(s).unwrap().unwrap().phase,
            WsfrPhase982::Retired
        );
        drop(reopened);
        fs::remove_dir_all(d_a).unwrap();
        fs::remove_dir_all(d_b).unwrap();
    }
}

#[cfg(test)]
mod cohort_tests {
    use super::*;
    use crate::{IndependentSourceWitness979, ReplicationClusterId};
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::{net::TcpListener, thread, time::Duration};
    static SEQ: AtomicU64 = AtomicU64::new(1);
    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "cfmd-wsfr982-cohort-{name}-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }
    fn key(n: u8) -> SigningKey {
        SigningKey::from_bytes(&[n; 32])
    }
    #[test]
    fn cont1000_real_tcp_cohort_finalizes_before_next_generation() {
        let issuer = key(161);
        let reader = key(162);
        let signer_a = key(163);
        let signer_b = key(164);
        let authority_signer = key(165);
        let source = WsfrSource982 {
            lineage: [166; 32],
            epoch: 16,
            issuer_key: issuer.verifying_key().to_bytes(),
        };
        let trust_a = TrustRootSet::bootstrap(1, &[signer_a.verifying_key().to_bytes()]).unwrap();
        let trust_b = TrustRootSet::bootstrap(1, &[signer_b.verifying_key().to_bytes()]).unwrap();
        let path_a = temp("cont1000-a");
        let path_b = temp("cont1000-b");
        let directory = temp("cont1000-authority");
        let server_a = crate::TcpExternalFreshnessAuthorityServer::from_listener(
            TcpListener::bind("127.0.0.1:0").unwrap(),
            &path_a,
            signer_a.clone(),
        )
        .unwrap()
        .bootstrap_wsfr_test_source986(source);
        let server_b = crate::TcpExternalFreshnessAuthorityServer::from_listener(
            TcpListener::bind("127.0.0.1:0").unwrap(),
            &path_b,
            signer_b.clone(),
        )
        .unwrap()
        .bootstrap_wsfr_test_source986(source);
        let a = crate::TcpExternalFreshnessAuthority::new(
            server_a.local_addr().unwrap(),
            Duration::from_secs(2),
            Duration::from_secs(2),
        );
        let b = crate::TcpExternalFreshnessAuthority::new(
            server_b.local_addr().unwrap(),
            Duration::from_secs(2),
            Duration::from_secs(2),
        );
        let mut authority_a = a.clone();
        let mut authority_b = b.clone();
        let enrollment = ReceiverWitnessEnrollment980::new(
            ReplicationClusterId([167; 32]),
            &[
                IndependentSourceWitness979 {
                    external: &mut authority_a,
                    trust: &trust_a,
                },
                IndependentSourceWitness979 {
                    external: &mut authority_b,
                    trust: &trust_b,
                },
            ],
        )
        .unwrap();
        let roster = vec![
            signer_a.verifying_key().to_bytes(),
            signer_b.verifying_key().to_bytes(),
        ];
        let server = crate::TcpWsfrGenerationAuthority999::from_listener_provisioned1000(
            TcpListener::bind("127.0.0.1:0").unwrap(),
            &directory,
            authority_signer.clone(),
            vec![(enrollment.commitment(), roster)],
        )
        .unwrap();
        let client = crate::TcpWsfrGenerationAuthorityClient999::new(
            server.local_addr().unwrap(),
            Duration::from_secs(2),
            authority_signer.verifying_key().to_bytes(),
        )
        .unwrap();
        let authority_pin = authority_signer.verifying_key().to_bytes();
        let server_a = server_a
            .with_wsfr_generation_authority1001(
                authority_pin,
                vec![(source, enrollment.commitment())],
            )
            .unwrap();
        let server_b = server_b
            .with_wsfr_generation_authority1001(
                authority_pin,
                vec![(source, enrollment.commitment())],
            )
            .unwrap();
        let h_a = thread::spawn(move || {
            assert!(server_a.serve_one().is_ok());
            assert!(server_a.serve_one().is_err());
            assert!(server_a.serve_one().is_ok());
        });
        let h_b = thread::spawn(move || {
            for _ in 0..2 {
                server_b.serve_one().unwrap();
            }
        });
        let h_auth = thread::spawn(move || {
            assert!(server.serve_one().is_ok());
            assert!(server.serve_one().is_err());
            assert!(server.serve_one().is_ok());
            assert!(server.serve_one().is_ok());
        });
        let witnesses = [
            WsfrWitness982 {
                external: &a,
                trust: &trust_a,
                pinned_signer: signer_a.verifying_key().to_bytes(),
            },
            WsfrWitness982 {
                external: &b,
                trust: &trust_b,
                pinned_signer: signer_b.verifying_key().to_bytes(),
            },
        ];
        let open =
            SignedWsfrTransition982::sign(source, WsfrTransitionKind982::Open, &issuer).unwrap();
        a.wsfr982_transition(&open, signer_a.verifying_key().to_bytes())
            .unwrap();
        b.wsfr982_transition(&open, signer_b.verifying_key().to_bytes())
            .unwrap();
        let raw = SignedWsfrTransition982::sign(
            source,
            WsfrTransitionKind982::Register(WsfrReader982 {
                intent_id: [168; 32],
                reader_key: reader.verifying_key().to_bytes(),
                generation: 1,
            }),
            &reader,
        )
        .unwrap();
        assert!(
            a.wsfr982_transition(&raw, signer_a.verifying_key().to_bytes())
                .is_err(),
            "raw CW98 Register must fail even when signed by enrolled reader"
        );
        let first = client
            .reserve999(
                source,
                enrollment.commitment(),
                [168; 32],
                [169; 32],
                1,
                [0; 32],
                &reader,
            )
            .unwrap();
        assert!(
            client
                .reserve999(
                    source,
                    enrollment.commitment(),
                    [170; 32],
                    [171; 32],
                    2,
                    first.head,
                    &reader
                )
                .is_err()
        );
        let (permit, finalized) = register_witness_reader_finalized1000(
            &witnesses,
            &enrollment,
            source,
            [168; 32],
            &reader,
            &first,
            &client,
        )
        .unwrap();
        assert_eq!(permit.enrollment_commitment(), enrollment.commitment());
        finalized
            .verify(authority_signer.verifying_key().to_bytes(), first.head)
            .unwrap();
        assert_eq!(
            client
                .reserve999(
                    source,
                    enrollment.commitment(),
                    [170; 32],
                    [171; 32],
                    2,
                    first.head,
                    &reader
                )
                .unwrap()
                .generation,
            2
        );
        h_a.join().unwrap();
        h_b.join().unwrap();
        h_auth.join().unwrap();
        fs::remove_dir_all(path_a).unwrap();
        fs::remove_dir_all(path_b).unwrap();
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn cont1004_partial_cohort_replays_exact_wga9_after_wgc1_partition() {
        let issuer = key(181);
        let reader = key(182);
        let signer_a = key(183);
        let signer_b = key(184);
        let generation_signer = key(185);
        let source = WsfrSource982 {
            lineage: [186; 32],
            epoch: 19,
            issuer_key: issuer.verifying_key().to_bytes(),
        };
        let trust_a = TrustRootSet::bootstrap(1, &[signer_a.verifying_key().to_bytes()]).unwrap();
        let trust_b = TrustRootSet::bootstrap(1, &[signer_b.verifying_key().to_bytes()]).unwrap();
        let path_a = temp("cont1004-partial-a");
        let path_b = temp("cont1004-partial-b");
        let authority_dir = temp("cont1004-partial-authority");
        let server_a = crate::TcpExternalFreshnessAuthorityServer::from_listener(
            TcpListener::bind("127.0.0.1:0").unwrap(),
            &path_a,
            signer_a.clone(),
        )
        .unwrap()
        .bootstrap_wsfr_test_source986(source);
        let server_b = crate::TcpExternalFreshnessAuthorityServer::from_listener(
            TcpListener::bind("127.0.0.1:0").unwrap(),
            &path_b,
            signer_b.clone(),
        )
        .unwrap()
        .bootstrap_wsfr_test_source986(source);
        let a = crate::TcpExternalFreshnessAuthority::new(
            server_a.local_addr().unwrap(),
            Duration::from_secs(2),
            Duration::from_secs(2),
        );
        let b = crate::TcpExternalFreshnessAuthority::new(
            server_b.local_addr().unwrap(),
            Duration::from_secs(2),
            Duration::from_secs(2),
        );
        let mut verify_a = a.clone();
        let mut verify_b = b.clone();
        let enrollment = ReceiverWitnessEnrollment980::new(
            ReplicationClusterId([187; 32]),
            &[
                IndependentSourceWitness979 {
                    external: &mut verify_a,
                    trust: &trust_a,
                },
                IndependentSourceWitness979 {
                    external: &mut verify_b,
                    trust: &trust_b,
                },
            ],
        )
        .unwrap();
        let authority = crate::TcpWsfrGenerationAuthority999::from_listener_provisioned1000(
            TcpListener::bind("127.0.0.1:0").unwrap(),
            &authority_dir,
            generation_signer.clone(),
            vec![(
                enrollment.commitment(),
                vec![
                    signer_a.verifying_key().to_bytes(),
                    signer_b.verifying_key().to_bytes(),
                ],
            )],
        )
        .unwrap();
        let generation = crate::TcpWsfrGenerationAuthorityClient999::new(
            authority.local_addr().unwrap(),
            Duration::from_secs(2),
            generation_signer.verifying_key().to_bytes(),
        )
        .unwrap();
        let server_a = server_a
            .with_wsfr_generation_authority1001(
                generation_signer.verifying_key().to_bytes(),
                vec![(source, enrollment.commitment())],
            )
            .unwrap();
        let server_b = server_b
            .with_wsfr_generation_authority1001(
                generation_signer.verifying_key().to_bytes(),
                vec![(source, enrollment.commitment())],
            )
            .unwrap();
        let h_a = thread::spawn(move || {
            for _ in 0..3 {
                server_a.serve_one().unwrap();
            }
        });
        let (resume_tx, resume_rx) = std::sync::mpsc::channel::<()>();
        let h_b = thread::spawn(move || {
            server_b.serve_one().unwrap();
            resume_rx.recv().unwrap();
            let _ = server_b.serve_one();
            server_b.serve_one().unwrap();
        });
        let h_authority = thread::spawn(move || {
            assert!(authority.serve_one().is_ok());
            assert!(authority.serve_one().is_err());
            assert!(authority.serve_one().is_ok());
            assert!(authority.serve_one().is_ok());
            assert!(authority.serve_one().is_ok());
            assert!(authority.serve_one().is_ok());
            assert!(authority.serve_one().is_ok());
        });
        let witness_a = WsfrWitness982 {
            external: &a,
            trust: &trust_a,
            pinned_signer: signer_a.verifying_key().to_bytes(),
        };
        let witness_b = WsfrWitness982 {
            external: &b,
            trust: &trust_b,
            pinned_signer: signer_b.verifying_key().to_bytes(),
        };
        let opened =
            SignedWsfrTransition982::sign(source, WsfrTransitionKind982::Open, &issuer).unwrap();
        a.wsfr982_transition(&opened, witness_a.pinned_signer)
            .unwrap();
        b.wsfr982_transition(&opened, witness_b.pinned_signer)
            .unwrap();
        let grant = [188; 32];
        let nonce = [189; 32];
        let reserved = generation
            .reserve999(
                source,
                enrollment.commitment(),
                grant,
                nonce,
                1,
                [0; 32],
                &reader,
            )
            .unwrap();
        let witnesses = [witness_a, witness_b];
        assert!(
            register_witness_reader_finalized1000(
                &witnesses,
                &enrollment,
                source,
                grant,
                &reader,
                &reserved,
                &generation,
            )
            .is_err(),
            "one witness WGC1 committed while second witness ACK is unavailable"
        );
        assert!(
            generation
                .reserve999(
                    source,
                    enrollment.commitment(),
                    [190; 32],
                    [191; 32],
                    2,
                    reserved.head,
                    &reader
                )
                .is_err(),
            "pending must block next generation"
        );
        assert!(
            generation
                .recover_exact_reservation1004(
                    source,
                    enrollment.commitment(),
                    grant,
                    [192; 32],
                    1,
                    [0; 32],
                    &reader
                )
                .is_err(),
            "changed nonce is not a recovery"
        );
        assert_eq!(
            generation
                .recover_exact_reservation1004(
                    source,
                    enrollment.commitment(),
                    grant,
                    nonce,
                    1,
                    [0; 32],
                    &reader
                )
                .unwrap(),
            reserved
        );
        resume_tx.send(()).unwrap();
        let (session, finalized) = WsfrReadSession983::resume_pending1004(
            &witnesses,
            &enrollment,
            source,
            grant,
            reader.clone(),
            nonce,
            1,
            [0; 32],
            &generation,
        )
        .unwrap();
        session.verify_exact_source(source).unwrap();
        finalized
            .verify(generation_signer.verifying_key().to_bytes(), reserved.head)
            .unwrap();
        let next = generation
            .reserve999(
                source,
                enrollment.commitment(),
                [190; 32],
                [191; 32],
                2,
                reserved.head,
                &reader,
            )
            .unwrap();
        assert_eq!(next.generation, 2);
        std::thread::sleep(Duration::from_millis(400));
        assert!(
            h_a.is_finished() && h_b.is_finished() && h_authority.is_finished(),
            "cohort worker request counts incomplete: witness_a={} witness_b={} authority={}",
            h_a.is_finished(),
            h_b.is_finished(),
            h_authority.is_finished()
        );
        h_a.join().unwrap();
        h_b.join().unwrap();
        h_authority.join().unwrap();
        fs::remove_dir_all(path_a).unwrap();
        fs::remove_dir_all(path_b).unwrap();
        fs::remove_dir_all(authority_dir).unwrap();
    }

    #[test]
    fn cont1005_journal_recovers_partial_and_lost_finalization_ack_with_changed_receipts() {
        let issuer = key(181);
        let reader = key(182);
        let signer_a = key(183);
        let signer_b = key(184);
        let generation_signer = key(185);
        let source = WsfrSource982 {
            lineage: [186; 32],
            epoch: 19,
            issuer_key: issuer.verifying_key().to_bytes(),
        };
        let trust_a = TrustRootSet::bootstrap(1, &[signer_a.verifying_key().to_bytes()]).unwrap();
        let trust_b = TrustRootSet::bootstrap(1, &[signer_b.verifying_key().to_bytes()]).unwrap();
        let path_a = temp("cont1005-journal-a");
        let path_b = temp("cont1005-journal-b");
        let authority_dir = temp("cont1005-journal-authority");
        let server_a = crate::TcpExternalFreshnessAuthorityServer::from_listener(
            TcpListener::bind("127.0.0.1:0").unwrap(),
            &path_a,
            signer_a.clone(),
        )
        .unwrap()
        .bootstrap_wsfr_test_source986(source);
        let server_b = crate::TcpExternalFreshnessAuthorityServer::from_listener(
            TcpListener::bind("127.0.0.1:0").unwrap(),
            &path_b,
            signer_b.clone(),
        )
        .unwrap()
        .bootstrap_wsfr_test_source986(source);
        let a = crate::TcpExternalFreshnessAuthority::new(
            server_a.local_addr().unwrap(),
            Duration::from_secs(2),
            Duration::from_secs(2),
        );
        let b = crate::TcpExternalFreshnessAuthority::new(
            server_b.local_addr().unwrap(),
            Duration::from_secs(2),
            Duration::from_secs(2),
        );
        let mut verify_a = a.clone();
        let mut verify_b = b.clone();
        let enrollment = ReceiverWitnessEnrollment980::new(
            ReplicationClusterId([187; 32]),
            &[
                IndependentSourceWitness979 {
                    external: &mut verify_a,
                    trust: &trust_a,
                },
                IndependentSourceWitness979 {
                    external: &mut verify_b,
                    trust: &trust_b,
                },
            ],
        )
        .unwrap();
        let authority = crate::TcpWsfrGenerationAuthority999::from_listener_provisioned1000(
            TcpListener::bind("127.0.0.1:0").unwrap(),
            &authority_dir,
            generation_signer.clone(),
            vec![(
                enrollment.commitment(),
                vec![
                    signer_a.verifying_key().to_bytes(),
                    signer_b.verifying_key().to_bytes(),
                ],
            )],
        )
        .unwrap();
        let generation = crate::TcpWsfrGenerationAuthorityClient999::new(
            authority.local_addr().unwrap(),
            Duration::from_secs(2),
            generation_signer.verifying_key().to_bytes(),
        )
        .unwrap();
        let server_a = server_a
            .with_wsfr_generation_authority1001(
                generation_signer.verifying_key().to_bytes(),
                vec![(source, enrollment.commitment())],
            )
            .unwrap();
        let server_b = server_b
            .with_wsfr_generation_authority1001(
                generation_signer.verifying_key().to_bytes(),
                vec![(source, enrollment.commitment())],
            )
            .unwrap();
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let stopped = stop.clone();
        let h_a = thread::spawn(move || {
            while !stopped.load(std::sync::atomic::Ordering::Acquire) {
                let _ = server_a.serve_one();
            }
        });
        let (resume_tx, resume_rx) = std::sync::mpsc::channel::<()>();
        let stopped = stop.clone();
        let h_b = thread::spawn(move || {
            server_b.serve_one().unwrap();
            resume_rx.recv().unwrap();
            while !stopped.load(std::sync::atomic::Ordering::Acquire) {
                let _ = server_b.serve_one();
            }
        });
        let authority_addr = authority.local_addr().unwrap();
        let stopped = stop.clone();
        let h_authority = thread::spawn(move || {
            while !stopped.load(std::sync::atomic::Ordering::Acquire) {
                let _ = authority.serve_one();
            }
        });
        let witness_a = WsfrWitness982 {
            external: &a,
            trust: &trust_a,
            pinned_signer: signer_a.verifying_key().to_bytes(),
        };
        let witness_b = WsfrWitness982 {
            external: &b,
            trust: &trust_b,
            pinned_signer: signer_b.verifying_key().to_bytes(),
        };
        let address_a = a.endpoint976();
        let address_b = b.endpoint976();
        let opened =
            SignedWsfrTransition982::sign(source, WsfrTransitionKind982::Open, &issuer).unwrap();
        a.wsfr982_transition(&opened, witness_a.pinned_signer)
            .unwrap();
        b.wsfr982_transition(&opened, witness_b.pinned_signer)
            .unwrap();
        let witnesses = [witness_a, witness_b];
        let journal = temp("cont1005-owner-slot");
        fs::create_dir_all(&journal).unwrap();
        let other_journal = temp("cont1005-other-slot");
        fs::create_dir_all(&other_journal).unwrap();
        let grant = [188; 32];
        assert!(
            WsfrReadSession983::register_journaled1005(
                &witnesses,
                &enrollment,
                source,
                grant,
                reader.clone(),
                &journal,
                &generation,
            )
            .is_err()
        );
        let request = fs::read(journal.join("request.wgj1")).unwrap();
        assert!(!journal.join("finalize.wgt0").exists());
        let reserved = generation
            .read_head999(source, enrollment.commitment(), &reader)
            .unwrap()
            .unwrap();
        assert_eq!(reserved.grant_id, grant);
        assert!(
            generation
                .reserve999(
                    source,
                    enrollment.commitment(),
                    [190; 32],
                    [191; 32],
                    2,
                    reserved.head,
                    &reader
                )
                .is_err()
        );
        resume_tx.send(()).unwrap();
        // Proxy forwards the exact reservation and finalization to the real authority,
        // but drops the durable WGF0 response instead of delivering it to the client.
        let proxy = TcpListener::bind("127.0.0.1:0").unwrap();
        let proxy_client = crate::TcpWsfrGenerationAuthorityClient999::new(
            proxy.local_addr().unwrap(),
            Duration::from_secs(5),
            generation.pinned_authority_key(),
        )
        .unwrap();
        let proxy_worker = thread::spawn(move || {
            for (request_len, reply_len, forward_reply) in [(308, 372, true), (1452, 164, false)] {
                let (mut downstream, _) = proxy.accept().unwrap();
                downstream
                    .set_read_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                let mut upstream = std::net::TcpStream::connect(authority_addr).unwrap();
                upstream
                    .set_read_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                let mut input = vec![0; request_len];
                downstream.read_exact(&mut input).unwrap();
                upstream.write_all(&input).unwrap();
                let mut output = vec![0; reply_len];
                upstream.read_exact(&mut output).unwrap();
                if forward_reply {
                    downstream.write_all(&output).unwrap();
                } else {
                    assert_eq!(&output[..4], b"WGF8");
                    return output;
                }
            }
            unreachable!()
        });
        assert!(
            WsfrReadSession983::register_journaled1005(
                &witnesses,
                &enrollment,
                source,
                grant,
                reader.clone(),
                &journal,
                &proxy_client,
            )
            .is_err()
        );
        let lost_ack = proxy_worker.join().unwrap();
        assert_eq!(fs::read(journal.join("request.wgj1")).unwrap(), request);
        let retained = fs::read(journal.join("finalize.wgt0")).unwrap();
        // Another principal changes both signed state digests. Rebuilding WGT0
        // from fresh receipts now cannot satisfy the exact finalized replay rule.
        let (other, _) = WsfrReadSession983::register_journaled1005(
            &witnesses,
            &enrollment,
            source,
            [192; 32],
            key(193),
            &other_journal,
            &generation,
        )
        .unwrap();
        let (session, finalized) = WsfrReadSession983::register_journaled1005(
            &witnesses,
            &enrollment,
            source,
            grant,
            reader.clone(),
            &journal,
            &generation,
        )
        .unwrap();
        assert_eq!(finalized.reservation_head, reserved.head);
        assert_eq!(finalized.receipt_commitment, lost_ack[36..68]);
        assert_eq!(fs::read(journal.join("finalize.wgt0")).unwrap(), retained);
        assert!(
            WsfrReadSession983::register_journaled1005(
                &witnesses,
                &enrollment,
                source,
                grant,
                reader.clone(),
                &journal,
                &generation,
            )
            .is_err(),
            "one slot cannot have simultaneous local owners"
        );
        session.release_after_publication().unwrap();
        assert!(
            WsfrReadSession983::register_journaled1005(
                &witnesses,
                &enrollment,
                source,
                grant,
                reader.clone(),
                &journal,
                &generation,
            )
            .is_err(),
            "released grant cannot be restored from journal"
        );
        assert!(
            WsfrReadSession983::register_journaled1005(
                &witnesses,
                &enrollment,
                source,
                [199; 32],
                reader.clone(),
                &journal,
                &generation,
            )
            .is_err(),
            "changed grant must not reuse a journal"
        );
        let mut corrupted = request;
        *corrupted.last_mut().unwrap() ^= 1;
        fs::write(journal.join("request.wgj1"), corrupted).unwrap();
        assert!(
            WsfrReadSession983::register_journaled1005(
                &witnesses,
                &enrollment,
                source,
                grant,
                reader,
                &journal,
                &generation,
            )
            .is_err(),
            "damaged signed request must fail before network admission"
        );
        other.release_after_publication().unwrap();
        stop.store(true, std::sync::atomic::Ordering::Release);
        for endpoint in [address_a, address_b, authority_addr] {
            let _ = std::net::TcpStream::connect(endpoint);
        }
        h_a.join().unwrap();
        h_b.join().unwrap();
        h_authority.join().unwrap();
        for path in [path_a, path_b, authority_dir, journal, other_journal] {
            fs::remove_dir_all(path).unwrap();
        }
    }

    #[test]
    fn cont982_enrolled_two_witness_read_permit_freeze_and_signed_retirement_proof() {
        let issuer = key(51);
        let reader = key(52);
        let signer_a = key(53);
        let signer_b = key(54);
        let source = WsfrSource982 {
            lineage: [31; 32],
            epoch: 9,
            issuer_key: issuer.verifying_key().to_bytes(),
        };
        let trust_a = TrustRootSet::bootstrap(1, &[signer_a.verifying_key().to_bytes()]).unwrap();
        let trust_b = TrustRootSet::bootstrap(1, &[signer_b.verifying_key().to_bytes()]).unwrap();
        let path_a = temp("a");
        let path_b = temp("b");
        let server_a = crate::TcpExternalFreshnessAuthorityServer::from_listener(
            TcpListener::bind("127.0.0.1:0").unwrap(),
            &path_a,
            signer_a.clone(),
        )
        .unwrap()
        .bootstrap_wsfr_test_source986(source);
        let server_b = crate::TcpExternalFreshnessAuthorityServer::from_listener(
            TcpListener::bind("127.0.0.1:0").unwrap(),
            &path_b,
            signer_b.clone(),
        )
        .unwrap()
        .bootstrap_wsfr_test_source986(source);
        let a = crate::TcpExternalFreshnessAuthority::new(
            server_a.local_addr().unwrap(),
            Duration::from_secs(2),
            Duration::from_secs(2),
        );
        let b = crate::TcpExternalFreshnessAuthority::new(
            server_b.local_addr().unwrap(),
            Duration::from_secs(2),
            Duration::from_secs(2),
        );
        let handle_a = thread::spawn(move || {
            for _ in 0..6 {
                let _ = server_a.serve_one();
            }
        });
        let handle_b = thread::spawn(move || {
            for _ in 0..5 {
                let _ = server_b.serve_one();
            }
        });
        let mut authority_a = a.clone();
        let mut authority_b = b.clone();
        let enrollment = ReceiverWitnessEnrollment980::new(
            ReplicationClusterId([19; 32]),
            &[
                IndependentSourceWitness979 {
                    external: &mut authority_a,
                    trust: &trust_a,
                },
                IndependentSourceWitness979 {
                    external: &mut authority_b,
                    trust: &trust_b,
                },
            ],
        )
        .unwrap();
        let witnesses = [
            WsfrWitness982 {
                external: &a,
                trust: &trust_a,
                pinned_signer: signer_a.verifying_key().to_bytes(),
            },
            WsfrWitness982 {
                external: &b,
                trust: &trust_b,
                pinned_signer: signer_b.verifying_key().to_bytes(),
            },
        ];
        let open =
            SignedWsfrTransition982::sign(source, WsfrTransitionKind982::Open, &issuer).unwrap();
        a.wsfr982_transition(&open, signer_a.verifying_key().to_bytes())
            .unwrap();
        b.wsfr982_transition(&open, signer_b.verifying_key().to_bytes())
            .unwrap();
        let permit =
            WsfrReadSession983::register(&witnesses, &enrollment, source, [33; 32], reader.clone())
                .unwrap();
        assert_eq!(permit.enrollment_commitment(), enrollment.commitment());
        permit.verify_exact_source(source).unwrap();
        let mut wrong = source;
        wrong.lineage[0] ^= 1;
        assert!(permit.verify_exact_source(wrong).is_err());
        freeze_witness_source982(&witnesses, &enrollment, source, &issuer).unwrap();
        let no_erase = retire_witness_source982(&witnesses, &enrollment, source, &issuer);
        assert!(no_erase.is_err());
        permit.release_after_publication().unwrap();
        let proof = retire_witness_source982(&witnesses, &enrollment, source, &issuer).unwrap();
        assert_eq!(proof.source(), source);
        assert_eq!(proof.witness_set(), enrollment.commitment());
        proof
            .verify_against_cohort988(&witnesses, &enrollment)
            .unwrap();
        assert_eq!(proof.signed_receipts().len(), 2);
        let mut counterfeit = proof.clone();
        counterfeit.receipts[1].request_digest.0[0] ^= 1;
        assert!(
            counterfeit
                .verify_against_cohort988(&witnesses, &enrollment)
                .is_err()
        );
        let mut counterfeit = proof.clone();
        counterfeit.receipts.swap(0, 1);
        assert!(
            counterfeit
                .verify_against_cohort988(&witnesses, &enrollment)
                .is_err()
        );
        assert!(!proof.permits_source_unlink());
        handle_a.join().unwrap();
        handle_b.join().unwrap();
        fs::remove_dir_all(path_a).unwrap();
        fs::remove_dir_all(path_b).unwrap();
    }
}

#[cfg(test)]
mod crash_tests {
    use super::*;
    use std::process::Command;
    use std::time::{Duration, Instant};

    #[test]
    fn cont995_sigkill_wi87_publication_under_prepared_wa89_cannot_admit_rollback() {
        let witness = SigningKey::from_bytes(&[151; 32]);
        let issuer = SigningKey::from_bytes(&[152; 32]);
        let anchor_signer = SigningKey::from_bytes(&[153; 32]);
        let source = WsfrSource982 {
            lineage: [154; 32],
            epoch: 14,
            issuer_key: issuer.verifying_key().to_bytes(),
        };
        if let Some(directory) = std::env::var_os("CFMD_WSFR995_CRASH_CHILD") {
            let mut registry =
                WitnessReaderRegistry982::open(PathBuf::from(directory), witness).unwrap();
            registry
                .advance_issuer_trust986(Some(1), 2, &[], &[])
                .unwrap();
            panic!("WSFR WI87 crash injection must interrupt the local replacement");
        }
        for step in ["write", "sync", "rename", "dirsync"] {
            let directory = std::env::temp_dir().join(format!(
                "cfmd-wsfr995-{step}-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos(),
            ));
            let witness_dir = directory.join("witness");
            let anchor_dir = directory.join("remote-wa89");
            let mut registry =
                WitnessReaderRegistry982::open(&witness_dir, witness.clone()).unwrap();
            registry
                .advance_issuer_trust986(None, 1, &[WsfrTrustedIssuer983::test_only(source)], &[])
                .unwrap();
            let old = registry.issuer_trust_head989().unwrap();
            let mut staged = registry.read_issuer_trust986().unwrap().unwrap();
            staged.trust_epoch = 2;
            let mut candidate = staged.encode();
            candidate.extend_from_slice(&witness.sign(&candidate).to_bytes());
            let next = crate::WsfrTrustHead989::from_signed_snapshot(
                witness.verifying_key().to_bytes(),
                2,
                &candidate,
            )
            .unwrap();
            let mut anchor = crate::WsfrMonotoneAnchor989::bootstrap_admin989(
                &anchor_dir,
                anchor_signer.clone(),
                old,
            )
            .unwrap();
            anchor.prepare989(old, next).unwrap();
            drop(anchor);
            drop(registry);
            let mut child = Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "wsfr982::crash_tests::cont995_sigkill_wi87_publication_under_prepared_wa89_cannot_admit_rollback", "--nocapture"])
                .env("CFMD_WSFR995_CRASH_CHILD", &witness_dir)
                .env("CFMD_WSFR986_CRASH_STEP", step)
                .spawn().unwrap();
            let start = Instant::now();
            while !witness_dir.join("trust-boundary-reached").exists()
                && start.elapsed() < Duration::from_secs(12)
            {
                if child.try_wait().unwrap().is_some() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            let reached = witness_dir.join("trust-boundary-reached").exists();
            let _ = child.kill();
            child.wait().unwrap();
            assert!(reached, "WI87 update did not reach {step} SIGKILL boundary");
            let registry = WitnessReaderRegistry982::open(&witness_dir, witness.clone()).unwrap();
            let anchor = crate::WsfrMonotoneAnchor989::open_existing989(
                &anchor_dir,
                anchor_signer.clone(),
                anchor_signer.verifying_key().to_bytes(),
                witness.verifying_key().to_bytes(),
            )
            .unwrap();
            let verifier = crate::WsfrAnchorVerifier989::open_existing989(
                &anchor_dir,
                anchor_signer.verifying_key().to_bytes(),
                witness.verifying_key().to_bytes(),
            )
            .unwrap();
            assert_eq!(anchor.pending_recovery989().unwrap(), Some(next));
            let observed = registry.issuer_trust_head989().unwrap();
            if matches!(step, "write" | "sync") {
                assert_eq!(observed, old);
            } else {
                assert_eq!(observed, next);
            }
            assert!(
                registry
                    .admits_issuer_at_independent_anchor989(source, &verifier)
                    .is_err()
            );
            assert!(anchor.require_committed989(observed).is_err());
            drop(verifier);
            drop(anchor);
            drop(registry);
            fs::remove_dir_all(directory).unwrap();
        }
    }

    #[test]
    fn cont986_sigkill_at_every_issuer_trust_replace_boundary_is_fail_closed() {
        let witness = SigningKey::from_bytes(&[141; 32]);
        let issuer = SigningKey::from_bytes(&[142; 32]);
        let old = WsfrSource982 {
            lineage: [143; 32],
            epoch: 10,
            issuer_key: issuer.verifying_key().to_bytes(),
        };
        let added = WsfrSource982 {
            lineage: [144; 32],
            epoch: 11,
            issuer_key: issuer.verifying_key().to_bytes(),
        };
        if let Some(path) = std::env::var_os("CFMD_WSFR986_CRASH_CHILD") {
            let mut registry =
                WitnessReaderRegistry982::open(PathBuf::from(path), witness).unwrap();
            registry
                .advance_issuer_trust986(Some(1), 2, &[], &[])
                .unwrap();
            panic!("fault injection must stop the process at the configured boundary");
        }
        for step in ["write", "sync", "rename", "dirsync"] {
            let directory = std::env::temp_dir().join(format!(
                "cfmd-wsfr986-{step}-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos(),
            ));
            let mut registry = WitnessReaderRegistry982::open(&directory, witness.clone()).unwrap();
            registry
                .advance_issuer_trust986(None, 1, &[WsfrTrustedIssuer983::test_only(old)], &[])
                .unwrap();
            drop(registry);
            let mut child = Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "wsfr982::crash_tests::cont986_sigkill_at_every_issuer_trust_replace_boundary_is_fail_closed", "--nocapture"])
                .env("CFMD_WSFR986_CRASH_CHILD", &directory)
                .env("CFMD_WSFR986_CRASH_STEP", step)
                .spawn().unwrap();
            let start = Instant::now();
            while !directory.join("trust-boundary-reached").exists()
                && start.elapsed() < Duration::from_secs(10)
            {
                if child.try_wait().unwrap().is_some() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            let marked = directory.join("trust-boundary-reached").exists();
            let _ = child.kill();
            child.wait().unwrap();
            assert!(marked, "trust update did not reach boundary {step}");
            let reopened = WitnessReaderRegistry982::open(&directory, witness.clone()).unwrap();
            let expected_epoch = if matches!(step, "write" | "sync") {
                1
            } else {
                2
            };
            assert_eq!(
                reopened.issuer_trust_epoch986().unwrap(),
                Some(expected_epoch)
            );
            assert!(reopened.admits_issuer986(old).unwrap());
            assert!(!reopened.admits_issuer986(added).unwrap());
            drop(reopened);
            fs::remove_dir_all(&directory).unwrap();
        }
    }

    #[test]
    fn cont982_sigkill_after_reader_intent_fsync_is_durably_frozen_until_signed_release() {
        let issuer = SigningKey::from_bytes(&[81; 32]);
        let reader_key = SigningKey::from_bytes(&[82; 32]);
        let witness = SigningKey::from_bytes(&[83; 32]);
        let source = WsfrSource982 {
            lineage: [84; 32],
            epoch: 2,
            issuer_key: issuer.verifying_key().to_bytes(),
        };
        let reader = WsfrReader982 {
            intent_id: [85; 32],
            reader_key: reader_key.verifying_key().to_bytes(),
            generation: 1,
        };
        if let Some(directory) = std::env::var_os("CFMD_WSFR982_CRASH_CHILD") {
            let directory = PathBuf::from(directory);
            let mut registry = WitnessReaderRegistry982::open(&directory, witness).unwrap();
            registry
                .apply(
                    SignedWsfrTransition982::sign(
                        source,
                        WsfrTransitionKind982::Register(reader),
                        &reader_key,
                    )
                    .unwrap(),
                )
                .unwrap();
            fs::write(directory.join("child-committed"), b"durable-fsync-complete").unwrap();
            loop {
                std::thread::sleep(Duration::from_secs(60));
            }
        }
        let directory = std::env::temp_dir().join(format!(
            "cfmd-wsfr982-sigkill-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
        ));
        let mut registry = WitnessReaderRegistry982::open(&directory, witness.clone()).unwrap();
        registry
            .apply(
                SignedWsfrTransition982::sign(source, WsfrTransitionKind982::Open, &issuer)
                    .unwrap(),
            )
            .unwrap();
        drop(registry);
        let executable = std::env::current_exe().unwrap();
        let mut child = Command::new(executable)
            .args(["--exact", "wsfr982::crash_tests::cont982_sigkill_after_reader_intent_fsync_is_durably_frozen_until_signed_release", "--nocapture"])
            .env("CFMD_WSFR982_CRASH_CHILD", &directory)
            .spawn().unwrap();
        let start = Instant::now();
        while !directory.join("child-committed").exists()
            && start.elapsed() < Duration::from_secs(12)
        {
            std::thread::sleep(Duration::from_millis(20));
        }
        let marked = directory.join("child-committed").exists();
        child.kill().unwrap();
        child.wait().unwrap();
        assert!(marked, "child must reach durable fsync before SIGKILL");
        let mut recovered = WitnessReaderRegistry982::open(&directory, witness).unwrap();
        let observed = recovered.observe(source).unwrap().unwrap();
        assert_eq!(observed.live_intents, 1);
        recovered
            .apply(
                SignedWsfrTransition982::sign(source, WsfrTransitionKind982::Freeze, &issuer)
                    .unwrap(),
            )
            .unwrap();
        assert!(
            recovered
                .apply(
                    SignedWsfrTransition982::sign(source, WsfrTransitionKind982::Retire, &issuer,)
                        .unwrap()
                )
                .is_err()
        );
        recovered
            .apply(
                SignedWsfrTransition982::sign(
                    source,
                    WsfrTransitionKind982::Release(reader),
                    &reader_key,
                )
                .unwrap(),
            )
            .unwrap();
        recovered
            .apply(
                SignedWsfrTransition982::sign(source, WsfrTransitionKind982::Retire, &issuer)
                    .unwrap(),
            )
            .unwrap();
        drop(recovered);
        fs::remove_dir_all(directory).unwrap();
    }
}

#[cfg(test)]
mod race_tests {
    use super::*;
    use std::sync::{Arc, Barrier};
    use std::thread;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn cont982_concurrent_freeze_and_register_have_one_durable_linearization_order() {
        let issuer = SigningKey::from_bytes(&[101; 32]);
        let reader_key = SigningKey::from_bytes(&[102; 32]);
        let witness = SigningKey::from_bytes(&[103; 32]);
        let base = std::env::temp_dir().join(format!(
            "cfmd-wsfr982-linearization-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
        ));
        fs::create_dir_all(&base).unwrap();
        for epoch in 1..=12_u64 {
            let source = WsfrSource982 {
                lineage: [104; 32],
                epoch,
                issuer_key: issuer.verifying_key().to_bytes(),
            };
            let reader = WsfrReader982 {
                intent_id: [105; 32],
                reader_key: reader_key.verifying_key().to_bytes(),
                generation: 1,
            };
            let mut registry = WitnessReaderRegistry982::open(&base, witness.clone()).unwrap();
            registry
                .apply(
                    SignedWsfrTransition982::sign(source, WsfrTransitionKind982::Open, &issuer)
                        .unwrap(),
                )
                .unwrap();
            drop(registry);
            let gate = Arc::new(Barrier::new(3));
            let frozen_gate = gate.clone();
            let registered_gate = gate.clone();
            let freeze_directory = base.clone();
            let register_directory = base.clone();
            let freeze_witness = witness.clone();
            let register_witness = witness.clone();
            let freeze_key = issuer.clone();
            let register_key = reader_key.clone();
            let freezer = thread::spawn(move || {
                frozen_gate.wait();
                WitnessReaderRegistry982::open(freeze_directory, freeze_witness)
                    .unwrap()
                    .apply(
                        SignedWsfrTransition982::sign(
                            source,
                            WsfrTransitionKind982::Freeze,
                            &freeze_key,
                        )
                        .unwrap(),
                    )
            });
            let registrar = thread::spawn(move || {
                registered_gate.wait();
                WitnessReaderRegistry982::open(register_directory, register_witness)
                    .unwrap()
                    .apply(
                        SignedWsfrTransition982::sign(
                            source,
                            WsfrTransitionKind982::Register(reader),
                            &register_key,
                        )
                        .unwrap(),
                    )
            });
            gate.wait();
            assert_eq!(freezer.join().unwrap().unwrap().phase, WsfrPhase982::Frozen);
            let admission = registrar.join().unwrap();
            let mut recovered = WitnessReaderRegistry982::open(&base, witness.clone()).unwrap();
            let state = recovered.observe(source).unwrap().unwrap();
            let retire =
                SignedWsfrTransition982::sign(source, WsfrTransitionKind982::Retire, &issuer)
                    .unwrap();
            if admission.is_ok() {
                assert_eq!(state.live_intents, 1);
                assert!(recovered.apply(retire).is_err());
                recovered
                    .apply(
                        SignedWsfrTransition982::sign(
                            source,
                            WsfrTransitionKind982::Release(reader),
                            &reader_key,
                        )
                        .unwrap(),
                    )
                    .unwrap();
            } else {
                assert_eq!(state.live_intents, 0);
            }
            assert_eq!(
                recovered.apply(retire).unwrap().phase,
                WsfrPhase982::Retired
            );
        }
        fs::remove_dir_all(base).unwrap();
    }
}
