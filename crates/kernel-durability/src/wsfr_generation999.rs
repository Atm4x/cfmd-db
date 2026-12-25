use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::time::Duration;

use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use kernel_auth::{Sha256Digest, sha256};

use crate::wsfr982::{
    decode_wsfr_operation982, decode_wsfr_receipt_for_operation1013, decode_wsfr_receipt982,
    encode_wsfr_operation982, encode_wsfr_receipt982,
};
use crate::{
    DurabilityError, SignedWsfrTransition982, WsfrPhase982, WsfrReceipt982, WsfrSource982,
    WsfrTransitionKind982,
};

mod execution1011;
mod gc1009;
mod target_evidence1014;
pub(crate) use execution1011::{ExecutionBinding1011, TargetIntent1013};
pub use target_evidence1014::{
    OwnedWsfrTargetEvidence1019, VerifiedWsfrTargetEvidence1014, WsfrTargetEvidenceBytes1014,
    WsfrTargetEvidencePins1014,
};

const FINALIZE_MAGIC: &[u8; 4] = b"WGT8";
const FINALIZED_MAGIC: &[u8; 4] = b"WGF8";
const FINALIZE_DOMAIN: &[u8] = b"CFMD/WSFR/COHORT-GENERATION-FINALIZATION/1008/V1\0";
const OP_BYTES: usize = crate::wsfr982::READER_OPERATION_BYTES1008;
const RECEIPT_BYTES: usize = 4 + 72 + 1 + 4 + 4 + 32 + 32 + 32 + 64;
const FINALIZED_BYTES: usize = 4 + 32 + 32 + 32 + 64;
const REQUEST_MAGIC: &[u8; 4] = b"WGR9";
const RESPONSE_MAGIC: &[u8; 4] = b"WGA9";
const QUERY_MAGIC: &[u8; 4] = b"WGQ9";
const QUERY_RESPONSE_MAGIC: &[u8; 4] = b"WGH9";
const DOMAIN: &[u8] = b"CFMD/WSFR/GENERATION-RESERVATION/999/V1\0";
const QUERY_DOMAIN: &[u8] = b"CFMD/WSFR/GENERATION-QUERY/999/V1\0";
const REQUEST_BYTES: usize = 4 + 72 + 32 * 4 + 8 + 32 + 64;
pub(crate) const CERT_BYTES: usize = 4 + 72 + 32 * 7 + 8 + 64;
const QUERY_BYTES: usize = 4 + 72 + 32 * 3 + 64;
const ACTIVE_QUERY1008: &[u8; 4] = b"WGQ8";
const ACTIVE_REPLY1008: &[u8; 4] = b"WGH8";
const ACTIVE_DOMAIN1008: &[u8] = b"CFMD/WSFR/ACTIVE-CERTIFICATE-EVIDENCE/1008/V1\0";
#[cfg(test)]
const HISTORY_QUERY1007: &[u8; 4] = b"WGQ7";
#[cfg(test)]
const HISTORY_REPLY1007: &[u8; 4] = b"WGH7";
#[cfg(test)]
const HISTORY_DOMAIN1007: &[u8] = b"CFMD/WSFR/GENERATION-HISTORY/1007/V1\0";
#[cfg(test)]
const MAX_HISTORY_CERTS1007: usize = 64;

fn same_lane1007(a: &WsfrGenerationReservation999, b: &WsfrGenerationReservation999) -> bool {
    a.source == b.source
        && a.enrollment == b.enrollment
        && a.principal == b.principal
        && a.authority_key == b.authority_key
}

#[cfg(test)]
fn require_predecessor1007(
    next: &WsfrGenerationReservation999,
    old: &WsfrGenerationReservation999,
) -> Result<(), DurabilityError> {
    if !same_lane1007(next, old)
        || old.generation.checked_add(1) != Some(next.generation)
        || next.predecessor_head != old.head
    {
        return Err(invalid("WSFR historical generation chain discontinuity"));
    }
    Ok(())
}

fn invalid(reason: &'static str) -> DurabilityError {
    DurabilityError::Protocol { offset: 0, reason }
}

fn source_bytes(source: WsfrSource982) -> [u8; 72] {
    let mut out = [0_u8; 72];
    out[..32].copy_from_slice(&source.lineage());
    out[32..40].copy_from_slice(&source.epoch().to_le_bytes());
    out[40..72].copy_from_slice(&source.issuer_key_bytes992());
    out
}

fn source_from(bytes: &[u8]) -> Result<WsfrSource982, DurabilityError> {
    let lineage: [u8; 32] = bytes[..32].try_into().unwrap();
    let epoch = u64::from_le_bytes(bytes[32..40].try_into().unwrap());
    let issuer_key = bytes[40..72].try_into().unwrap();
    if lineage == [0; 32] || epoch == 0 || issuer_key == [0; 32] {
        return Err(invalid("WSFR reservation source identity invalid"));
    }
    Ok(WsfrSource982 {
        lineage,
        epoch,
        issuer_key,
    })
}

pub(crate) fn strict_verify(
    key: [u8; 32],
    message: &[u8],
    sig: [u8; 64],
) -> Result<(), DurabilityError> {
    let key = VerifyingKey::from_bytes(&key)
        .map_err(|_| invalid("WSFR generation signer key malformed"))?;
    if key.is_weak() {
        return Err(invalid("WSFR generation signer key weak"));
    }
    key.verify_strict(message, &Signature::from_bytes(&sig))
        .map_err(|_| invalid("WSFR generation signature mismatch"))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WsfrGenerationReservation999 {
    pub source: WsfrSource982,
    pub enrollment: Sha256Digest,
    pub principal: [u8; 32],
    pub grant_id: [u8; 32],
    pub issue_nonce: [u8; 32],
    pub generation: u64,
    pub predecessor_head: [u8; 32],
    pub head: [u8; 32],
    pub authority_key: [u8; 32],
    pub signature: [u8; 64],
}

impl WsfrGenerationReservation999 {
    fn unsigned(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(CERT_BYTES - 64);
        bytes.extend_from_slice(RESPONSE_MAGIC);
        bytes.extend_from_slice(&source_bytes(self.source));
        bytes.extend_from_slice(&self.enrollment.0);
        bytes.extend_from_slice(&self.principal);
        bytes.extend_from_slice(&self.grant_id);
        bytes.extend_from_slice(&self.issue_nonce);
        bytes.extend_from_slice(&self.generation.to_le_bytes());
        bytes.extend_from_slice(&self.predecessor_head);
        bytes.extend_from_slice(&self.head);
        bytes.extend_from_slice(&self.authority_key);
        bytes
    }

    pub(crate) fn encode(&self) -> Vec<u8> {
        let mut bytes = self.unsigned();
        bytes.extend_from_slice(&self.signature);
        bytes
    }

    pub(crate) fn decode(bytes: &[u8], pinned: [u8; 32]) -> Result<Self, DurabilityError> {
        if bytes.len() != CERT_BYTES || &bytes[..4] != RESPONSE_MAGIC {
            return Err(invalid(
                "WSFR generation certificate canonical length invalid",
            ));
        }
        let cert = Self {
            source: source_from(&bytes[4..76])?,
            enrollment: Sha256Digest(bytes[76..108].try_into().unwrap()),
            principal: bytes[108..140].try_into().unwrap(),
            grant_id: bytes[140..172].try_into().unwrap(),
            issue_nonce: bytes[172..204].try_into().unwrap(),
            generation: u64::from_le_bytes(bytes[204..212].try_into().unwrap()),
            predecessor_head: bytes[212..244].try_into().unwrap(),
            head: bytes[244..276].try_into().unwrap(),
            authority_key: bytes[276..308].try_into().unwrap(),
            signature: bytes[308..372].try_into().unwrap(),
        };
        cert.verify(pinned)?;
        Ok(cert)
    }

    #[cfg(test)]
    pub(crate) fn signed_fork1008(
        mut self,
        nonce: [u8; 32],
        predecessor: [u8; 32],
        signer: &SigningKey,
    ) -> Self {
        self.issue_nonce = nonce;
        self.predecessor_head = predecessor;
        let mut digest = DOMAIN.to_vec();
        digest.extend_from_slice(&source_bytes(self.source));
        digest.extend_from_slice(&self.enrollment.0);
        digest.extend_from_slice(&self.principal);
        digest.extend_from_slice(&self.grant_id);
        digest.extend_from_slice(&self.issue_nonce);
        digest.extend_from_slice(&self.generation.to_le_bytes());
        digest.extend_from_slice(&self.predecessor_head);
        self.head = sha256(&digest).0;
        self.signature = signer.sign(&self.unsigned()).to_bytes();
        self.verify(signer.verifying_key().to_bytes()).unwrap();
        self
    }

    pub fn verify(&self, pinned: [u8; 32]) -> Result<(), DurabilityError> {
        if self.authority_key != pinned
            || self.enrollment.0 == [0; 32]
            || self.principal == [0; 32]
            || self.grant_id == [0; 32]
            || self.issue_nonce == [0; 32]
            || self.head == [0; 32]
            || self.generation == 0
            || (self.generation == 1) != (self.predecessor_head == [0; 32])
        {
            return Err(invalid("WSFR generation reservation identities invalid"));
        }
        let mut digest = DOMAIN.to_vec();
        digest.extend_from_slice(&source_bytes(self.source));
        digest.extend_from_slice(&self.enrollment.0);
        digest.extend_from_slice(&self.principal);
        digest.extend_from_slice(&self.grant_id);
        digest.extend_from_slice(&self.issue_nonce);
        digest.extend_from_slice(&self.generation.to_le_bytes());
        digest.extend_from_slice(&self.predecessor_head);
        if sha256(&digest).0 != self.head {
            return Err(invalid("WSFR reservation monotone head mismatch"));
        }
        strict_verify(pinned, &self.unsigned(), self.signature)
    }

    pub fn verify_for_grant999(
        &self,
        source: WsfrSource982,
        enrollment: Sha256Digest,
        principal: [u8; 32],
        grant_id: [u8; 32],
        authority: [u8; 32],
    ) -> Result<u64, DurabilityError> {
        self.verify(authority)?;
        if self.source != source
            || self.enrollment != enrollment
            || self.principal != principal
            || self.grant_id != grant_id
        {
            return Err(invalid(
                "WSFR reservation not bound to exact cohort source principal and grant",
            ));
        }
        Ok(self.generation)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WsfrGenerationFinalization1000 {
    pub reservation_head: [u8; 32],
    pub receipt_commitment: [u8; 32],
    pub authority_key: [u8; 32],
    pub signature: [u8; 64],
}

impl WsfrGenerationFinalization1000 {
    fn unsigned(&self) -> Vec<u8> {
        let mut bytes = FINALIZED_MAGIC.to_vec();
        bytes.extend_from_slice(&self.reservation_head);
        bytes.extend_from_slice(&self.receipt_commitment);
        bytes.extend_from_slice(&self.authority_key);
        bytes
    }
    pub(crate) fn encode(&self) -> Vec<u8> {
        let mut bytes = self.unsigned();
        bytes.extend_from_slice(&self.signature);
        bytes
    }
    fn decode(bytes: &[u8], pinned: [u8; 32], head: [u8; 32]) -> Result<Self, DurabilityError> {
        if bytes.len() != FINALIZED_BYTES || &bytes[..4] != FINALIZED_MAGIC {
            return Err(invalid("WSFR generation finalization frame invalid"));
        }
        let finalized = Self {
            reservation_head: bytes[4..36].try_into().unwrap(),
            receipt_commitment: bytes[36..68].try_into().unwrap(),
            authority_key: bytes[68..100].try_into().unwrap(),
            signature: bytes[100..164].try_into().unwrap(),
        };
        finalized.verify(pinned, head)?;
        Ok(finalized)
    }
    pub fn verify(&self, pinned: [u8; 32], head: [u8; 32]) -> Result<(), DurabilityError> {
        if self.reservation_head != head
            || self.authority_key != pinned
            || self.receipt_commitment == [0; 32]
        {
            return Err(invalid("WSFR generation finalization binding invalid"));
        }
        strict_verify(pinned, &self.unsigned(), self.signature)
    }
}

pub struct TcpWsfrGenerationAuthority999 {
    listener: TcpListener,
    directory: PathBuf,
    signer: SigningKey,
    _lock: File,
    serial1009: std::sync::Mutex<()>,
    cohort_pins1000: BTreeMap<[u8; 32], Vec<[u8; 32]>>,
    require_finalization1000: bool,
    gc_anchors1009: gc1009::GcAnchorPins1009,
    gc_pin_commitment1009: Option<[u8; 32]>,
}

impl TcpWsfrGenerationAuthority999 {
    #[cfg(test)]
    pub fn from_listener(
        listener: TcpListener,
        directory: impl Into<PathBuf>,
        signer: SigningKey,
    ) -> Result<Self, DurabilityError> {
        Self::from_listener_unprovisioned(listener, directory, signer)
    }

    fn from_listener_unprovisioned(
        listener: TcpListener,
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
            .open(directory.join(".cfmd-generation999.lock"))?;
        lock.lock()?;
        Ok(Self {
            listener,
            directory,
            signer,
            _lock: lock,
            cohort_pins1000: BTreeMap::new(),
            require_finalization1000: false,
            gc_anchors1009: BTreeMap::new(),
            gc_pin_commitment1009: None,
            serial1009: std::sync::Mutex::new(()),
        })
    }

    /// Provisioned strict authority. Enrollments are administrator-pinned, not supplied
    /// by the requester. Unprovisioned endpoints cannot issue strict finalizations.
    pub fn from_listener_provisioned1000(
        listener: TcpListener,
        directory: impl Into<PathBuf>,
        signer: SigningKey,
        enrollments: Vec<(Sha256Digest, Vec<[u8; 32]>)>,
    ) -> Result<Self, DurabilityError> {
        if enrollments.is_empty() {
            return Err(invalid("WSFR cohort authority requires pinned enrollments"));
        }
        let mut pins = BTreeMap::new();
        for (enrollment, mut keys) in enrollments {
            if enrollment.0 == [0; 32] || !(2..=32).contains(&keys.len()) {
                return Err(invalid(
                    "WSFR cohort authority invalid enrollment or roster",
                ));
            }
            keys.sort_unstable();
            if keys.windows(2).any(|pair| pair[0] == pair[1]) {
                return Err(invalid("WSFR cohort authority duplicate witness signer"));
            }
            for key in &keys {
                let parsed = VerifyingKey::from_bytes(key)
                    .map_err(|_| invalid("WSFR cohort authority malformed witness key"))?;
                if parsed.is_weak() {
                    return Err(invalid("WSFR cohort authority weak witness key"));
                }
            }
            if pins.insert(enrollment.0, keys).is_some() {
                return Err(invalid("WSFR cohort authority duplicate enrollment"));
            }
        }
        let mut server = Self::from_listener_unprovisioned(listener, directory, signer)?;
        let canonical = Self::roster_image1009(server.signer.verifying_key().to_bytes(), &pins);
        let pinned_path = server
            .directory
            .join(".cfmd-generation1000-immutable-roster");
        let extended_len = canonical.len() + gc1009::GC_ROSTER_SUFFIX.len() + 32;
        match read_bounded1005(&pinned_path, extended_len)? {
            Some(existing) if existing == canonical => {}
            Some(existing)
                if existing.len() == extended_len
                    && existing.starts_with(&canonical)
                    && &existing[canonical.len()..extended_len - 32]
                        == gc1009::GC_ROSTER_SUFFIX =>
            {
                let commitment = existing[extended_len - 32..].try_into().unwrap();
                if commitment == [0; 32] {
                    return Err(invalid("WSFR GC immutable pin commitment invalid"));
                }
                server.gc_pin_commitment1009 = Some(commitment);
            }
            Some(_) => {
                return Err(invalid(
                    "WSFR authority immutable cohort roster changed after bootstrap",
                ));
            }
            None => {
                for entry in fs::read_dir(&server.directory)? {
                    let entry = entry?;
                    if entry
                        .file_name()
                        .to_string_lossy()
                        .starts_with(".cfmd-generation999-")
                    {
                        return Err(invalid(
                            "WSFR authority cannot bootstrap roster above existing reservations",
                        ));
                    }
                }
                let pending = server
                    .directory
                    .join(".cfmd-generation1000-immutable-roster.pending");
                let _ = fs::remove_file(&pending);
                let mut file = OpenOptions::new()
                    .create_new(true)
                    .write(true)
                    .open(&pending)?;
                file.write_all(&canonical)?;
                file.sync_all()?;
                drop(file);
                fs::rename(pending, pinned_path)?;
                File::open(&server.directory)?.sync_all()?;
            }
        }
        server.cohort_pins1000 = pins;
        server.require_finalization1000 = true;
        Ok(server)
    }

    fn roster_image1009(authority: [u8; 32], pins: &BTreeMap<[u8; 32], Vec<[u8; 32]>>) -> Vec<u8> {
        let mut canonical = b"CFMD/WSFR/COHORT1000/ADMIN-PINS/V1\0".to_vec();
        canonical.extend_from_slice(&authority);
        canonical.extend_from_slice(&(pins.len() as u32).to_le_bytes());
        for (enrollment, keys) in pins {
            canonical.extend_from_slice(enrollment);
            canonical.push(keys.len() as u8);
            for key in keys {
                canonical.extend_from_slice(key);
            }
        }
        canonical
    }

    fn finalization_path1000(&self, cert: &WsfrGenerationReservation999) -> PathBuf {
        self.finalization_path_for_head1007(cert, cert.head)
    }

    fn finalization_path_for_head1007(
        &self,
        cert: &WsfrGenerationReservation999,
        head: [u8; 32],
    ) -> PathBuf {
        let mut tag = String::from("finalized1000-");
        for byte in head {
            use std::fmt::Write as _;
            let _ = write!(tag, "{byte:02x}");
        }
        self.path(cert.source, cert.enrollment, cert.principal)
            .with_extension(tag)
    }

    fn read_finalization1000(
        &self,
        cert: &WsfrGenerationReservation999,
    ) -> Result<Option<WsfrGenerationFinalization1000>, DurabilityError> {
        let Some(data) = read_bounded1005(
            &self.finalization_path1000(cert),
            FINALIZED_BYTES + MAX_FINALIZE_FRAME1005 - 4,
        )?
        else {
            return Ok(None);
        };
        self.verify_finalization_bytes1007(cert, &data).map(Some)
    }

    fn verify_finalization_bytes1007(
        &self,
        cert: &WsfrGenerationReservation999,
        data: &[u8],
    ) -> Result<WsfrGenerationFinalization1000, DurabilityError> {
        if data.len() < FINALIZED_BYTES + CERT_BYTES + OP_BYTES + 1 {
            return Err(invalid(
                "WSFR finalization missing retained complete signed cohort evidence",
            ));
        }
        let finalized = WsfrGenerationFinalization1000::decode(
            &data[..FINALIZED_BYTES],
            self.signer.verifying_key().to_bytes(),
            cert.head,
        )?;
        let evidence = &data[FINALIZED_BYTES..];
        if &evidence[..CERT_BYTES] != cert.encode().as_slice() {
            return Err(invalid(
                "WSFR finalized evidence reservation differs from current head",
            ));
        }
        let count = evidence[CERT_BYTES + OP_BYTES] as usize;
        if count > 32 || evidence.len() != CERT_BYTES + OP_BYTES + 1 + count * RECEIPT_BYTES {
            return Err(invalid(
                "WSFR retained finalization receipt set noncanonical",
            ));
        }
        let op = decode_wsfr_operation982(&evidence[CERT_BYTES..CERT_BYTES + OP_BYTES])?;
        self.verify_finalization_receipts1000(
            cert,
            &op,
            &evidence[CERT_BYTES + OP_BYTES + 1..],
            count,
        )?;
        let mut commitment = FINALIZE_DOMAIN.to_vec();
        commitment.extend_from_slice(evidence);
        if sha256(&commitment).0 != finalized.receipt_commitment {
            return Err(invalid(
                "WSFR retained finalization evidence does not match signed commitment",
            ));
        }
        Ok(finalized)
    }

    // This attests current authority state and exact target finalization evidence,
    // not target membership or liveness. Those are independently checked in WS08.
    fn active_evidence1008(
        &self,
        target: &WsfrGenerationReservation999,
    ) -> Result<
        (
            WsfrGenerationReservation999,
            Option<WsfrGenerationFinalization1000>,
        ),
        DurabilityError,
    > {
        if !self.require_finalization1000
            || !self.cohort_pins1000.contains_key(&target.enrollment.0)
        {
            return Err(invalid("WSFR active evidence requires provisioned cohort"));
        }
        target.verify(self.signer.verifying_key().to_bytes())?;
        let current = self
            .read_record(target.source, target.enrollment, target.principal)?
            .ok_or_else(|| invalid("WSFR active evidence has no current reservation"))?;
        if !same_lane1007(&current, target)
            || current.generation < target.generation
            || (current.generation == target.generation && current != *target)
        {
            return Err(invalid(
                "WSFR active evidence current lane or exact head mismatch",
            ));
        }
        let done = self.read_finalization1000(target)?;
        if current != *target && done.is_none() {
            return Err(invalid(
                "WSFR historical active candidate lacks exact finalized evidence",
            ));
        }
        File::open(&self.directory)?.sync_all()?;
        Ok((current, done))
    }

    #[cfg(test)]
    fn history_chain1007(
        &self,
        target: &WsfrGenerationReservation999,
    ) -> Result<
        (
            Vec<WsfrGenerationReservation999>,
            Option<WsfrGenerationFinalization1000>,
        ),
        DurabilityError,
    > {
        if !self.require_finalization1000
            || !self.cohort_pins1000.contains_key(&target.enrollment.0)
        {
            return Err(invalid(
                "WSFR history requires provisioned cohort authority",
            ));
        }
        target.verify(self.signer.verifying_key().to_bytes())?;
        let current = self
            .read_record(target.source, target.enrollment, target.principal)?
            .ok_or_else(|| invalid("WSFR history has no current reservation"))?;
        let distance = current
            .generation
            .checked_sub(target.generation)
            .ok_or_else(|| invalid("WSFR history target ahead of current head"))?;
        if distance >= MAX_HISTORY_CERTS1007 as u64 {
            return Err(invalid("WSFR history exceeds bounded proof window"));
        }
        let mut done = if distance == 0 {
            self.read_finalization1000(&current)?
        } else {
            None
        };
        let mut chain = vec![current];
        for _ in 0..distance {
            let next = chain.last().unwrap();
            let path = self.finalization_path_for_head1007(next, next.predecessor_head);
            let evidence = read_bounded1005(&path, FINALIZED_BYTES + MAX_FINALIZE_FRAME1005 - 4)?
                .ok_or_else(|| invalid("WSFR history predecessor evidence absent"))?;
            if evidence.len() < FINALIZED_BYTES + CERT_BYTES {
                return Err(invalid("WSFR history predecessor evidence truncated"));
            }
            let previous = WsfrGenerationReservation999::decode(
                &evidence[FINALIZED_BYTES..FINALIZED_BYTES + CERT_BYTES],
                self.signer.verifying_key().to_bytes(),
            )?;
            require_predecessor1007(next, &previous)?;
            done = Some(self.verify_finalization_bytes1007(&previous, &evidence)?);
            chain.push(previous);
        }
        if chain.last() != Some(target) {
            return Err(invalid(
                "WSFR history target not on current reservation chain",
            ));
        }
        if distance != 0 && done.is_none() {
            return Err(invalid("WSFR historical target not finalized"));
        }
        // Do not attest a visible rename until its directory has been synced.
        File::open(&self.directory)?.sync_all()?;
        Ok((chain, done))
    }

    fn verify_finalization_receipts1000(
        &self,
        cert: &WsfrGenerationReservation999,
        op: &SignedWsfrTransition982,
        bytes: &[u8],
        count: usize,
    ) -> Result<(), DurabilityError> {
        let roster = self
            .cohort_pins1000
            .get(&cert.enrollment.0)
            .ok_or_else(|| invalid("WSFR generation enrollment not administrator provisioned"))?;
        match op.kind {
            WsfrTransitionKind982::Register(reader)
                if op.source == cert.source
                    && reader.reader_key == cert.principal
                    && reader.intent_id == cert.grant_id
                    && reader.generation == cert.generation => {}
            _ => {
                return Err(invalid(
                    "WSFR finalization requires exact signed reserved Register",
                ));
            }
        }
        if op.reservation1008.as_ref() != Some(cert) {
            return Err(invalid(
                "WSFR finalization receipt operation must commit exact WGA9",
            ));
        }
        if count != roster.len() || bytes.len() != count * RECEIPT_BYTES {
            return Err(invalid("WSFR generation missing cohort receipt"));
        }
        for (index, key) in roster.iter().enumerate() {
            let start = index * RECEIPT_BYTES;
            let receipt = decode_wsfr_receipt982(&bytes[start..start + RECEIPT_BYTES], *key)?;
            receipt.verify_for_operation(*key, op)?;
            if receipt.phase != WsfrPhase982::Open || receipt.live_intents == 0 {
                return Err(invalid(
                    "WSFR generation witness receipt is not open and live",
                ));
            }
        }
        Ok(())
    }

    fn persist_finalization1000(
        &self,
        cert: &WsfrGenerationReservation999,
        finalized: &WsfrGenerationFinalization1000,
        evidence: &[u8],
    ) -> Result<(), DurabilityError> {
        let target = self.finalization_path1000(cert);
        let pending = target.with_extension(format!("pending-{}", std::process::id()));
        let _ = fs::remove_file(&pending);
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&pending)?;
        file.write_all(&finalized.encode())?;
        file.write_all(evidence)?;
        #[cfg(all(test, target_os = "linux"))]
        cont1002_sigkill_boundary("finalization-write");
        file.sync_all()?;
        #[cfg(all(test, target_os = "linux"))]
        cont1002_sigkill_boundary("finalization-sync");
        drop(file);
        fs::rename(pending, target)?;
        #[cfg(all(test, target_os = "linux"))]
        cont1002_sigkill_boundary("finalization-rename");
        File::open(&self.directory)?.sync_all()?;
        #[cfg(all(test, target_os = "linux"))]
        cont1002_sigkill_boundary("finalization-dirsync");
        Ok(())
    }

    pub fn local_addr(&self) -> Result<SocketAddr, DurabilityError> {
        Ok(self.listener.local_addr()?)
    }

    fn path(
        &self,
        source: WsfrSource982,
        enrollment: Sha256Digest,
        principal: [u8; 32],
    ) -> PathBuf {
        let mut identity = b"CFMD/WSFR/GENERATION999/PATH/V1\0".to_vec();
        identity.extend_from_slice(&source_bytes(source));
        identity.extend_from_slice(&enrollment.0);
        identity.extend_from_slice(&principal);
        let hash = sha256(&identity).0;
        let mut name = String::from(".cfmd-generation999-");
        for byte in hash {
            use std::fmt::Write as _;
            let _ = write!(name, "{byte:02x}");
        }
        self.directory.join(name)
    }

    fn read_record(
        &self,
        source: WsfrSource982,
        enrollment: Sha256Digest,
        principal: [u8; 32],
    ) -> Result<Option<WsfrGenerationReservation999>, DurabilityError> {
        let path = self.path(source, enrollment, principal);
        let file = match File::open(path) {
            Ok(file) => file,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e.into()),
        };
        let mut bytes = Vec::new();
        file.take((CERT_BYTES + 1) as u64).read_to_end(&mut bytes)?;
        let cert =
            WsfrGenerationReservation999::decode(&bytes, self.signer.verifying_key().to_bytes())?;
        if cert.source != source || cert.enrollment != enrollment || cert.principal != principal {
            return Err(invalid("WSFR generation authority stored identity changed"));
        }
        Ok(Some(cert))
    }

    fn persist(&self, cert: &WsfrGenerationReservation999) -> Result<(), DurabilityError> {
        let path = self.path(cert.source, cert.enrollment, cert.principal);
        let pending = path.with_extension(format!("pending-{}", std::process::id()));
        let _ = fs::remove_file(&pending);
        let mut file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&pending)?;
        file.write_all(&cert.encode())?;
        #[cfg(all(test, target_os = "linux"))]
        cont1002_sigkill_boundary("reservation-write");
        file.sync_all()?;
        #[cfg(all(test, target_os = "linux"))]
        cont1002_sigkill_boundary("reservation-sync");
        drop(file);
        fs::rename(&pending, &path)?;
        #[cfg(all(test, target_os = "linux"))]
        cont1002_sigkill_boundary("reservation-rename");
        File::open(&self.directory)?.sync_all()?;
        #[cfg(all(test, target_os = "linux"))]
        cont1002_sigkill_boundary("reservation-dirsync");
        Ok(())
    }

    pub fn serve_one(&self) -> Result<(), DurabilityError> {
        let (mut stream, _) = self.listener.accept()?;
        stream.set_nodelay(true)?;
        let _serial = self
            .serial1009
            .lock()
            .map_err(|_| invalid("WSFR serialized request lock poisoned"))?;
        if self.gc_pin_commitment1009.is_some() && self.gc_anchors1009.is_empty() {
            return Err(invalid(
                "WSFR GC-enabled authority requires its immutable independent anchor configuration",
            ));
        }
        stream.set_read_timeout(Some(Duration::from_secs(5)))?;
        stream.set_write_timeout(Some(Duration::from_secs(5)))?;
        let mut header = [0_u8; 4];
        stream.read_exact(&mut header)?;
        match &header {
            gc1009::GC_REQUEST1009 => self.serve_gc1009(&mut stream),
            REQUEST_MAGIC => {
                let mut rest = [0_u8; REQUEST_BYTES - 4];
                stream.read_exact(&mut rest)?;
                let source = source_from(&rest[0..72])?;
                let enrollment = Sha256Digest(rest[72..104].try_into().unwrap());
                let principal: [u8; 32] = rest[104..136].try_into().unwrap();
                let grant_id: [u8; 32] = rest[136..168].try_into().unwrap();
                let nonce: [u8; 32] = rest[168..200].try_into().unwrap();
                let generation = u64::from_le_bytes(rest[200..208].try_into().unwrap());
                let predecessor: [u8; 32] = rest[208..240].try_into().unwrap();
                let signature: [u8; 64] = rest[240..304].try_into().unwrap();
                let request = [header.as_slice(), &rest[..240]].concat();
                if enrollment.0 == [0; 32]
                    || principal == [0; 32]
                    || grant_id == [0; 32]
                    || nonce == [0; 32]
                    || generation == 0
                {
                    return Err(invalid(
                        "WSFR generation reservation request identity invalid",
                    ));
                }
                let mut signed = DOMAIN.to_vec();
                signed.extend_from_slice(&request);
                strict_verify(principal, &signed, signature)?;
                if self.require_finalization1000
                    && !self.cohort_pins1000.contains_key(&enrollment.0)
                {
                    return Err(invalid(
                        "WSFR generation enrollment not administrator provisioned",
                    ));
                }
                self.require_gc_source1009(source, enrollment)?;
                let existing = self.read_record(source, enrollment, principal)?;
                if let Some(current) = &existing {
                    if current.issue_nonce == nonce
                        && current.grant_id == grant_id
                        && current.generation == generation
                        && current.predecessor_head == predecessor
                    {
                        stream.write_all(&current.encode())?;
                        return Ok(());
                    }
                    if current.issue_nonce == nonce || current.grant_id == grant_id {
                        return Err(invalid("WSFR generation grant or issue nonce reused"));
                    }
                }
                if self.require_finalization1000
                    && existing.as_ref().is_some_and(|old| {
                        self.read_finalization1000(old)
                            .map(|result| result.is_none())
                            .unwrap_or(true)
                    })
                {
                    return Err(invalid(
                        "WSFR generation previous cohort reservation not finalized",
                    ));
                }
                if existing
                    .as_ref()
                    .map_or(1, |old| old.generation.checked_add(1).unwrap_or(0))
                    != generation
                    || existing.as_ref().map_or([0; 32], |old| old.head) != predecessor
                {
                    return Err(invalid("WSFR generation authority conflicting CAS or gap"));
                }
                let mut head_message = DOMAIN.to_vec();
                head_message.extend_from_slice(&source_bytes(source));
                head_message.extend_from_slice(&enrollment.0);
                head_message.extend_from_slice(&principal);
                head_message.extend_from_slice(&grant_id);
                head_message.extend_from_slice(&nonce);
                head_message.extend_from_slice(&generation.to_le_bytes());
                head_message.extend_from_slice(&predecessor);
                let head = sha256(&head_message).0;
                let mut cert = WsfrGenerationReservation999 {
                    source,
                    enrollment,
                    principal,
                    grant_id,
                    issue_nonce: nonce,
                    generation,
                    predecessor_head: predecessor,
                    head,
                    authority_key: self.signer.verifying_key().to_bytes(),
                    signature: [0; 64],
                };
                cert.signature = self.signer.sign(&cert.unsigned()).to_bytes();
                self.persist(&cert)?;
                stream.write_all(&cert.encode())?;
                Ok(())
            }
            FINALIZE_MAGIC => {
                if !self.require_finalization1000 {
                    return Err(invalid(
                        "WSFR generation finalization requires provisioned authority",
                    ));
                }
                let mut fixed = vec![0_u8; CERT_BYTES + OP_BYTES + 1];
                stream.read_exact(&mut fixed)?;
                let cert = WsfrGenerationReservation999::decode(
                    &fixed[..CERT_BYTES],
                    self.signer.verifying_key().to_bytes(),
                )?;
                self.require_gc_source1009(cert.source, cert.enrollment)?;
                let stored = self
                    .read_record(cert.source, cert.enrollment, cert.principal)?
                    .ok_or_else(|| {
                        invalid("WSFR generation reservation missing before finalization")
                    })?;
                if stored != cert {
                    return Err(invalid(
                        "WSFR generation finalization references stale reservation",
                    ));
                }
                let count = fixed[CERT_BYTES + OP_BYTES] as usize;
                let roster = self
                    .cohort_pins1000
                    .get(&cert.enrollment.0)
                    .ok_or_else(|| {
                        invalid("WSFR generation enrollment not administrator provisioned")
                    })?;
                if count != roster.len() {
                    return Err(invalid("WSFR generation missing cohort receipt"));
                }
                let mut receipts = vec![0_u8; count * RECEIPT_BYTES];
                stream.read_exact(&mut receipts)?;
                if let Some(finalized) = self.read_finalization1000(&cert)? {
                    let persisted = fs::read(self.finalization_path1000(&cert))?;
                    let mut replay = fixed;
                    replay.extend_from_slice(&receipts);
                    if persisted[FINALIZED_BYTES..] != replay {
                        return Err(invalid(
                            "WSFR generation finalized replay differs from exact signed cohort evidence",
                        ));
                    }
                    stream.write_all(&finalized.encode())?;
                    return Ok(());
                }
                let op = decode_wsfr_operation982(&fixed[CERT_BYTES..CERT_BYTES + OP_BYTES])?;
                self.verify_finalization_receipts1000(&cert, &op, &receipts, count)?;
                self.require_gc_finalization_live1009(&cert)?;
                let mut digest = FINALIZE_DOMAIN.to_vec();
                digest.extend_from_slice(&fixed);
                digest.extend_from_slice(&receipts);
                let mut finalized = WsfrGenerationFinalization1000 {
                    reservation_head: cert.head,
                    receipt_commitment: sha256(&digest).0,
                    authority_key: self.signer.verifying_key().to_bytes(),
                    signature: [0; 64],
                };
                finalized.signature = self.signer.sign(&finalized.unsigned()).to_bytes();
                let mut evidence = fixed;
                evidence.extend_from_slice(&receipts);
                self.persist_finalization1000(&cert, &finalized, &evidence)?;
                stream.write_all(&finalized.encode())?;
                Ok(())
            }
            ACTIVE_QUERY1008 => {
                let mut rest = [0_u8; CERT_BYTES + 32 + 64];
                stream.read_exact(&mut rest)?;
                let target = WsfrGenerationReservation999::decode(
                    &rest[..CERT_BYTES],
                    self.signer.verifying_key().to_bytes(),
                )?;
                let nonce = &rest[CERT_BYTES..CERT_BYTES + 32];
                if nonce == [0; 32] {
                    return Err(invalid("WSFR active evidence nonce invalid"));
                }
                let mut signed = ACTIVE_DOMAIN1008.to_vec();
                signed.extend_from_slice(&header);
                signed.extend_from_slice(&rest[..CERT_BYTES + 32]);
                strict_verify(
                    target.principal,
                    &signed,
                    rest[CERT_BYTES + 32..].try_into().unwrap(),
                )?;
                let (current, done) = self.active_evidence1008(&target)?;
                let mut reply = ACTIVE_REPLY1008.to_vec();
                reply.extend_from_slice(nonce);
                reply.push(u8::from(done.is_some()));
                reply.extend_from_slice(&current.encode());
                if let Some(done) = done {
                    reply.extend_from_slice(&done.encode());
                }
                // The response signature also covers the exact signed request.
                signed.extend_from_slice(&rest[CERT_BYTES + 32..]);
                signed.extend_from_slice(&reply);
                reply.extend_from_slice(&self.signer.sign(&signed).to_bytes());
                stream.write_all(&reply)?;
                Ok(())
            }
            #[cfg(test)]
            HISTORY_QUERY1007 => {
                let mut rest = [0_u8; CERT_BYTES + 32 + 64];
                stream.read_exact(&mut rest)?;
                let target = WsfrGenerationReservation999::decode(
                    &rest[..CERT_BYTES],
                    self.signer.verifying_key().to_bytes(),
                )?;
                let nonce = &rest[CERT_BYTES..CERT_BYTES + 32];
                if nonce == [0; 32] {
                    return Err(invalid("WSFR history query nonce invalid"));
                }
                let mut signed = HISTORY_DOMAIN1007.to_vec();
                signed.extend_from_slice(&header);
                signed.extend_from_slice(&rest[..CERT_BYTES + 32]);
                strict_verify(
                    target.principal,
                    &signed,
                    rest[CERT_BYTES + 32..].try_into().unwrap(),
                )?;
                let (chain, done) = self.history_chain1007(&target)?;
                let mut reply = HISTORY_REPLY1007.to_vec();
                reply.extend_from_slice(nonce);
                reply.push(chain.len() as u8);
                reply.push(u8::from(done.is_some()));
                for cert in chain {
                    reply.extend_from_slice(&cert.encode());
                }
                if let Some(done) = done {
                    reply.extend_from_slice(&done.encode());
                }
                let mut signed = HISTORY_DOMAIN1007.to_vec();
                signed.extend_from_slice(&reply);
                reply.extend_from_slice(&self.signer.sign(&signed).to_bytes());
                stream.write_all(&reply)?;
                Ok(())
            }
            QUERY_MAGIC => {
                let mut rest = [0_u8; QUERY_BYTES - 4];
                stream.read_exact(&mut rest)?;
                let source = source_from(&rest[..72])?;
                let enrollment = Sha256Digest(rest[72..104].try_into().unwrap());
                let principal: [u8; 32] = rest[104..136].try_into().unwrap();
                let nonce: [u8; 32] = rest[136..168].try_into().unwrap();
                if enrollment.0 == [0; 32] || nonce == [0; 32] {
                    return Err(invalid("WSFR generation query identity invalid"));
                }
                let mut signed = QUERY_DOMAIN.to_vec();
                signed.extend_from_slice(QUERY_MAGIC);
                signed.extend_from_slice(&rest[..168]);
                strict_verify(principal, &signed, rest[168..232].try_into().unwrap())?;
                let current = self.read_record(source, enrollment, principal)?;
                let bytes = current.map(|cert| cert.encode()).unwrap_or_default();
                let mut reply = QUERY_RESPONSE_MAGIC.to_vec();
                reply.extend_from_slice(&nonce);
                reply.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
                reply.extend_from_slice(&bytes);
                let signature = self.signer.sign(&reply).to_bytes();
                reply.extend_from_slice(&signature);
                stream.write_all(&reply)?;
                Ok(())
            }
            _ => Err(invalid("WSFR generation authority unknown request")),
        }
    }
}

#[derive(Clone, Debug)]
pub struct TcpWsfrGenerationAuthorityClient999 {
    endpoint: SocketAddr,
    timeout: Duration,
    authority_key: [u8; 32],
}

impl TcpWsfrGenerationAuthorityClient999 {
    pub fn new(
        endpoint: SocketAddr,
        timeout: Duration,
        authority_key: [u8; 32],
    ) -> Result<Self, DurabilityError> {
        if timeout.is_zero()
            || authority_key == [0; 32]
            || VerifyingKey::from_bytes(&authority_key)
                .map_err(|_| invalid("WSFR generation authority key invalid"))?
                .is_weak()
        {
            return Err(invalid(
                "WSFR generation requires pinned independent responder key",
            ));
        }
        Ok(Self {
            endpoint,
            timeout,
            authority_key,
        })
    }

    pub fn pinned_authority_key(&self) -> [u8; 32] {
        self.authority_key
    }

    fn connect(&self) -> Result<TcpStream, DurabilityError> {
        let stream = TcpStream::connect_timeout(&self.endpoint, self.timeout)?;
        stream.set_nodelay(true)?;
        stream.set_read_timeout(Some(self.timeout))?;
        stream.set_write_timeout(Some(self.timeout))?;
        Ok(stream)
    }

    pub fn reserve999(
        &self,
        source: WsfrSource982,
        enrollment: Sha256Digest,
        grant_id: [u8; 32],
        issue_nonce: [u8; 32],
        generation: u64,
        predecessor_head: [u8; 32],
        reader: &SigningKey,
    ) -> Result<WsfrGenerationReservation999, DurabilityError> {
        let mut request = REQUEST_MAGIC.to_vec();
        request.extend_from_slice(&source_bytes(source));
        request.extend_from_slice(&enrollment.0);
        request.extend_from_slice(&reader.verifying_key().to_bytes());
        request.extend_from_slice(&grant_id);
        request.extend_from_slice(&issue_nonce);
        request.extend_from_slice(&generation.to_le_bytes());
        request.extend_from_slice(&predecessor_head);
        let mut challenge = DOMAIN.to_vec();
        challenge.extend_from_slice(&request);
        request.extend_from_slice(&reader.sign(&challenge).to_bytes());
        let mut stream = self.connect()?;
        stream.write_all(&request)?;
        let mut bytes = [0_u8; CERT_BYTES];
        stream.read_exact(&mut bytes)?;
        let cert = WsfrGenerationReservation999::decode(&bytes, self.authority_key)?;
        if cert.issue_nonce != issue_nonce
            || cert.generation != generation
            || cert.predecessor_head != predecessor_head
        {
            return Err(invalid(
                "WSFR generation reservation replay or incorrect CAS",
            ));
        }
        cert.verify_for_grant999(
            source,
            enrollment,
            reader.verifying_key().to_bytes(),
            grant_id,
            self.authority_key,
        )?;
        Ok(cert)
    }

    /// Reconstruct an exact already-issued reservation after losing the WGA9 ACK.
    /// The caller must retain its original signed grant identity, nonce and CAS predecessor.
    /// A different pending reservation is never silently adopted or skipped.
    pub fn recover_exact_reservation1004(
        &self,
        source: WsfrSource982,
        enrollment: Sha256Digest,
        grant_id: [u8; 32],
        issue_nonce: [u8; 32],
        generation: u64,
        predecessor_head: [u8; 32],
        reader: &SigningKey,
    ) -> Result<WsfrGenerationReservation999, DurabilityError> {
        let head = self
            .read_head999(source, enrollment, reader)?
            .ok_or_else(|| invalid("WSFR pending generation reservation absent"))?;
        head.verify_for_grant999(
            source,
            enrollment,
            reader.verifying_key().to_bytes(),
            grant_id,
            self.authority_key,
        )?;
        if head.issue_nonce != issue_nonce
            || head.generation != generation
            || head.predecessor_head != predecessor_head
        {
            return Err(invalid(
                "WSFR pending generation not the original signed CAS request",
            ));
        }
        Ok(head)
    }

    pub fn finalize_cohort1000(
        &self,
        reservation: &WsfrGenerationReservation999,
        op: &SignedWsfrTransition982,
        receipts: &[WsfrReceipt982],
    ) -> Result<WsfrGenerationFinalization1000, DurabilityError> {
        let frame = finalization_frame1005(self.authority_key, reservation, op, receipts)?;
        self.finalize_frame1005(reservation, &frame)
    }

    fn finalize_frame1005(
        &self,
        reservation: &WsfrGenerationReservation999,
        frame: &[u8],
    ) -> Result<WsfrGenerationFinalization1000, DurabilityError> {
        reservation.verify(self.authority_key)?;
        let mut stream = self.connect()?;
        stream.write_all(frame)?;
        let mut reply = [0_u8; FINALIZED_BYTES];
        stream.read_exact(&mut reply)?;
        let done =
            WsfrGenerationFinalization1000::decode(&reply, self.authority_key, reservation.head)?;
        let mut commitment = FINALIZE_DOMAIN.to_vec();
        commitment.extend_from_slice(&frame[4..]);
        if done.receipt_commitment != sha256(&commitment).0 {
            return Err(invalid(
                "WSFR finalization ACK not bound to submitted evidence",
            ));
        }
        Ok(done)
    }

    pub(crate) fn active_evidence1008(
        &self,
        target: &WsfrGenerationReservation999,
        reader: &SigningKey,
    ) -> Result<
        (
            WsfrGenerationReservation999,
            Option<WsfrGenerationFinalization1000>,
        ),
        DurabilityError,
    > {
        target.verify(self.authority_key)?;
        if target.principal != reader.verifying_key().to_bytes() {
            return Err(invalid("WSFR active evidence requires original reader"));
        }
        let mut nonce = [0; 32];
        getrandom::fill(&mut nonce)
            .map_err(|_| invalid("WSFR active evidence entropy unavailable"))?;
        let mut request = ACTIVE_QUERY1008.to_vec();
        request.extend_from_slice(&target.encode());
        request.extend_from_slice(&nonce);
        let mut signed = ACTIVE_DOMAIN1008.to_vec();
        signed.extend_from_slice(&request);
        request.extend_from_slice(&reader.sign(&signed).to_bytes());
        let mut stream = self.connect()?;
        stream.write_all(&request)?;
        let mut header = [0; 37];
        stream.read_exact(&mut header)?;
        let present = header[36];
        if &header[..4] != ACTIVE_REPLY1008 || header[4..36] != nonce || present > 1 {
            return Err(invalid(
                "WSFR active evidence response challenge or shape invalid",
            ));
        }
        let mut payload = vec![0; CERT_BYTES + present as usize * FINALIZED_BYTES];
        stream.read_exact(&mut payload)?;
        let mut signature = [0; 64];
        stream.read_exact(&mut signature)?;
        let mut signed = ACTIVE_DOMAIN1008.to_vec();
        signed.extend_from_slice(&request);
        signed.extend_from_slice(&header);
        signed.extend_from_slice(&payload);
        strict_verify(self.authority_key, &signed, signature)?;
        let current =
            WsfrGenerationReservation999::decode(&payload[..CERT_BYTES], self.authority_key)?;
        if !same_lane1007(&current, target)
            || current.generation < target.generation
            || (current.generation == target.generation && current != *target)
            || (current != *target && present != 1)
        {
            return Err(invalid(
                "WSFR active evidence lane, exact current head or finalization invalid",
            ));
        }
        let done = if present == 1 {
            Some(WsfrGenerationFinalization1000::decode(
                &payload[CERT_BYTES..],
                self.authority_key,
                target.head,
            )?)
        } else {
            None
        };
        Ok((current, done))
    }

    #[cfg(test)]
    fn historical_head1007(
        &self,
        target: &WsfrGenerationReservation999,
        reader: &SigningKey,
    ) -> Result<
        (
            WsfrGenerationReservation999,
            Option<WsfrGenerationFinalization1000>,
        ),
        DurabilityError,
    > {
        target.verify(self.authority_key)?;
        if target.principal != reader.verifying_key().to_bytes() {
            return Err(invalid("WSFR history requires original reader signer"));
        }
        let mut nonce = [0; 32];
        getrandom::fill(&mut nonce)
            .map_err(|_| invalid("WSFR history challenge entropy unavailable"))?;
        let mut request = HISTORY_QUERY1007.to_vec();
        request.extend_from_slice(&target.encode());
        request.extend_from_slice(&nonce);
        let mut signed = HISTORY_DOMAIN1007.to_vec();
        signed.extend_from_slice(&request);
        request.extend_from_slice(&reader.sign(&signed).to_bytes());
        let mut stream = self.connect()?;
        stream.write_all(&request)?;
        let mut header = [0; 38];
        stream.read_exact(&mut header)?;
        let count = header[36] as usize;
        let done = header[37];
        if &header[..4] != HISTORY_REPLY1007
            || header[4..36] != nonce
            || !(1..=MAX_HISTORY_CERTS1007).contains(&count)
            || done > 1
            || (count > 1 && done != 1)
        {
            return Err(invalid("WSFR history response shape or challenge mismatch"));
        }
        let mut payload = vec![0; count * CERT_BYTES + done as usize * FINALIZED_BYTES];
        stream.read_exact(&mut payload)?;
        let mut sig = [0; 64];
        stream.read_exact(&mut sig)?;
        let mut signed = HISTORY_DOMAIN1007.to_vec();
        signed.extend_from_slice(&header);
        signed.extend_from_slice(&payload);
        strict_verify(self.authority_key, &signed, sig)?;
        let mut chain = Vec::with_capacity(count);
        for bytes in payload[..count * CERT_BYTES].chunks_exact(CERT_BYTES) {
            let cert = WsfrGenerationReservation999::decode(bytes, self.authority_key)?;
            if let Some(next) = chain.last() {
                require_predecessor1007(next, &cert)?;
            }
            chain.push(cert);
        }
        if chain.last() != Some(target) {
            return Err(invalid(
                "WSFR history response target differs from exact journal",
            ));
        }
        let finalized = if done == 1 {
            Some(WsfrGenerationFinalization1000::decode(
                &payload[count * CERT_BYTES..],
                self.authority_key,
                target.head,
            )?)
        } else {
            None
        };
        Ok((chain.remove(0), finalized))
    }

    pub fn read_head999(
        &self,
        source: WsfrSource982,
        enrollment: Sha256Digest,
        reader: &SigningKey,
    ) -> Result<Option<WsfrGenerationReservation999>, DurabilityError> {
        let mut nonce = [0_u8; 32];
        getrandom::fill(&mut nonce)
            .map_err(|_| invalid("WSFR generation query entropy unavailable"))?;
        let mut request = QUERY_MAGIC.to_vec();
        request.extend_from_slice(&source_bytes(source));
        request.extend_from_slice(&enrollment.0);
        request.extend_from_slice(&reader.verifying_key().to_bytes());
        request.extend_from_slice(&nonce);
        let mut signed = QUERY_DOMAIN.to_vec();
        signed.extend_from_slice(&request);
        request.extend_from_slice(&reader.sign(&signed).to_bytes());
        let mut stream = self.connect()?;
        stream.write_all(&request)?;
        let mut header = [0_u8; 40];
        stream.read_exact(&mut header)?;
        if &header[..4] != QUERY_RESPONSE_MAGIC || header[4..36] != nonce {
            return Err(invalid("WSFR generation head query challenge mismatch"));
        }
        let length = u32::from_le_bytes(header[36..40].try_into().unwrap()) as usize;
        if length != 0 && length != CERT_BYTES {
            return Err(invalid("WSFR generation query record length invalid"));
        }
        let mut bytes = vec![0_u8; length];
        stream.read_exact(&mut bytes)?;
        let mut signature = [0_u8; 64];
        stream.read_exact(&mut signature)?;
        let mut message = header.to_vec();
        message.extend_from_slice(&bytes);
        strict_verify(self.authority_key, &message, signature)?;
        if length == 0 {
            return Ok(None);
        }
        let cert = WsfrGenerationReservation999::decode(&bytes, self.authority_key)?;
        cert.verify_for_grant999(
            source,
            enrollment,
            reader.verifying_key().to_bytes(),
            cert.grant_id,
            self.authority_key,
        )?;
        Ok(Some(cert))
    }
}

fn finalization_frame1005(
    authority_key: [u8; 32],
    reservation: &WsfrGenerationReservation999,
    op: &SignedWsfrTransition982,
    receipts: &[WsfrReceipt982],
) -> Result<Vec<u8>, DurabilityError> {
    reservation.verify(authority_key)?;
    match op.kind {
        WsfrTransitionKind982::Register(reader)
            if op.source == reservation.source
                && reader.reader_key == reservation.principal
                && reader.generation == reservation.generation
                && reader.intent_id == reservation.grant_id => {}
        _ => return Err(invalid("WSFR generation finalization operation mismatch")),
    }
    op.verify()?;
    if op.reservation1008.as_ref() != Some(reservation) {
        return Err(invalid(
            "WSFR finalization requires exact WGA9 in signed Register",
        ));
    }
    if !(2..=32).contains(&receipts.len()) {
        return Err(invalid(
            "WSFR finalization requires complete witness cohort",
        ));
    }
    let mut signed = receipts.to_vec();
    signed.sort_unstable_by_key(|receipt| receipt.witness_key);
    if signed
        .windows(2)
        .any(|pair| pair[0].witness_key == pair[1].witness_key)
    {
        return Err(invalid("WSFR finalization duplicate witness signer"));
    }
    let mut frame = FINALIZE_MAGIC.to_vec();
    frame.extend_from_slice(&reservation.encode());
    frame.extend_from_slice(&encode_wsfr_operation982(op));
    frame.push(signed.len() as u8);
    for receipt in &signed {
        receipt.verify_for_operation(receipt.witness_key, op)?;
        frame.extend_from_slice(&encode_wsfr_receipt982(receipt));
    }
    Ok(frame)
}

const JOURNAL_DOMAIN1005: &[u8] = b"CFMD/WSFR/OWNER-ADMISSION-JOURNAL/1011/V2\0";
const JOURNAL_BYTES1005: usize = 4 + 72 + 32 * 5 + 8 + 32 + 64;
const MAX_FINALIZE_FRAME1005: usize = 4 + CERT_BYTES + OP_BYTES + 1 + 32 * RECEIPT_BYTES;

/// One explicit logical admission operation. The caller owns a stable, dedicated,
/// already-created directory (and its durable parent entry) across process restarts.
/// A Release intent is separate from admission and cannot recreate a read owner.
/// This journal does not substitute for remote anti-rollback.
/// Keep the directory until the owner lifecycle is durably resolved.
pub struct WsfrAdmissionJournal1005 {
    directory: PathBuf,
    _lock: File,
    source: WsfrSource982,
    enrollment: Sha256Digest,
    principal: [u8; 32],
    grant: [u8; 32],
    nonce: [u8; 32],
    generation: u64,
    predecessor: [u8; 32],
    authority: [u8; 32],
}

/// Constructed only by the exact authenticated journal decoder. Reused within
/// one operation while its slot lock is held; never a remote liveness cache.
struct VerifiedFinalizedAdmission1012 {
    reservation: WsfrGenerationReservation999,
    register: SignedWsfrTransition982,
    receipts: Vec<WsfrReceipt982>,
    frame: Vec<u8>,
    ack: Vec<u8>,
    done: WsfrGenerationFinalization1000,
}

fn read_bounded1005(path: &Path, max: usize) -> Result<Option<Vec<u8>>, DurabilityError> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    let mut bytes = Vec::new();
    file.take(max as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > max {
        return Err(invalid("WSFR admission journal exceeds canonical bound"));
    }
    Ok(Some(bytes))
}

fn publish_journal1005(directory: &Path, name: &str, bytes: &[u8]) -> Result<(), DurabilityError> {
    let pending = directory.join(format!("{name}.pending"));
    let target = directory.join(name);
    if target.exists() {
        return Err(invalid("WSFR admission journal record already exists"));
    }
    match fs::remove_file(&pending) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error.into()),
    }
    let mut file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&pending)?;
    file.write_all(bytes)?;
    #[cfg(all(test, target_os = "linux"))]
    journal_sigkill1005(name, "write");
    file.sync_all()?;
    #[cfg(all(test, target_os = "linux"))]
    journal_sigkill1005(name, "sync");
    drop(file);
    fs::rename(&pending, target)?;
    #[cfg(all(test, target_os = "linux"))]
    journal_sigkill1005(name, "rename");
    File::open(directory)?.sync_all()?;
    #[cfg(all(test, target_os = "linux"))]
    journal_sigkill1005(name, "dirsync");
    Ok(())
}

/// Only nonce-bound read-only observations run concurrently. Every worker is
/// joined, and any unavailable or invalid witness denies the entire cohort.
fn observe_live_cohort1013(
    witnesses: &[crate::WsfrWitness982<'_>],
    register: &SignedWsfrTransition982,
    current: &WsfrGenerationReservation999,
    reader: &SigningKey,
) -> Result<(), DurabilityError> {
    for batch in witnesses.chunks(4) {
        std::thread::scope(|scope| {
            let workers: Vec<_> = batch
                .iter()
                .map(|witness| {
                    scope.spawn(move || {
                        witness.external.wsfr_live_grant1007(
                            register,
                            current,
                            reader,
                            witness.pinned_signer,
                        )
                    })
                })
                .collect();
            let mut outcome = Ok(());
            for worker in workers {
                let result = worker
                    .join()
                    .map_err(|_| invalid("WSFR live observation worker panicked"))
                    .and_then(|result| result)
                    .map(|_| ());
                if outcome.is_ok() {
                    outcome = result;
                }
            }
            outcome
        })?;
    }
    Ok(())
}

impl WsfrAdmissionJournal1005 {
    pub fn prepare_or_reopen(
        directory: &Path,
        source: WsfrSource982,
        enrollment: Sha256Digest,
        grant: [u8; 32],
        reader: &SigningKey,
        authority: &TcpWsfrGenerationAuthorityClient999,
    ) -> Result<Self, DurabilityError> {
        Self::open_slot1006(
            directory, source, enrollment, grant, reader, authority, false, false,
        )
    }

    pub(crate) fn reopen_release1006(
        directory: &Path,
        source: WsfrSource982,
        enrollment: Sha256Digest,
        grant: [u8; 32],
        reader: &SigningKey,
        authority: &TcpWsfrGenerationAuthorityClient999,
    ) -> Result<Self, DurabilityError> {
        Self::open_slot1006(
            directory, source, enrollment, grant, reader, authority, true, false,
        )
    }

    pub(crate) fn reopen_target_recovery1020(
        directory: &Path,
        source: WsfrSource982,
        enrollment: Sha256Digest,
        grant: [u8; 32],
        reader: &SigningKey,
        authority: &TcpWsfrGenerationAuthorityClient999,
    ) -> Result<Self, DurabilityError> {
        Self::open_slot1006(
            directory, source, enrollment, grant, reader, authority, false, true,
        )
    }

    fn open_slot1006(
        directory: &Path,
        source: WsfrSource982,
        enrollment: Sha256Digest,
        grant: [u8; 32],
        reader: &SigningKey,
        authority: &TcpWsfrGenerationAuthorityClient999,
        releasing: bool,
        recovering_target: bool,
    ) -> Result<Self, DurabilityError> {
        let lock = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(directory.join("admission.lock"))?;
        lock.try_lock().map_err(|_| {
            invalid("WSFR admission journal already has a local owner or cannot lock")
        })?;
        let principal = reader.verifying_key().to_bytes();
        let authority_key = authority.pinned_authority_key();
        if enrollment.0 == [0; 32] || grant == [0; 32] {
            return Err(invalid(
                "WSFR admission journal requires exact enrollment and grant",
            ));
        }
        let release_present =
            read_bounded1005(&directory.join("release.cw98"), OP_BYTES)?.is_some();
        if !recovering_target && release_present != releasing {
            return Err(invalid(
                "WSFR journal release intent must be resumed separately from admission",
            ));
        }
        if !recovering_target && !releasing && directory.join("completion.wxc1").try_exists()? {
            return Err(invalid("WSFR completed execution cannot be admitted again"));
        }
        let path = directory.join("request.wgj1");
        let mut binding = b"WGJ2".to_vec();
        binding.extend_from_slice(&source_bytes(source));
        binding.extend_from_slice(&enrollment.0);
        binding.extend_from_slice(&principal);
        binding.extend_from_slice(&grant);
        binding.extend_from_slice(&authority_key);
        let (nonce, generation, predecessor) = match read_bounded1005(&path, JOURNAL_BYTES1005)? {
            Some(bytes) => {
                if bytes.len() != JOURNAL_BYTES1005 || !bytes.starts_with(&binding) {
                    return Err(invalid(
                        "WSFR admission journal source, principal, grant or authority changed",
                    ));
                }
                let (payload, sig) = bytes.split_at(bytes.len() - 64);
                let mut signed = JOURNAL_DOMAIN1005.to_vec();
                signed.extend_from_slice(payload);
                strict_verify(principal, &signed, sig.try_into().unwrap())?;
                let offset = binding.len();
                (
                    bytes[offset..offset + 32].try_into().unwrap(),
                    u64::from_le_bytes(bytes[offset + 32..offset + 40].try_into().unwrap()),
                    bytes[offset + 40..offset + 72].try_into().unwrap(),
                )
            }
            None => {
                if releasing
                    || recovering_target
                    || directory.join("finalize.wgt0").try_exists()?
                    || directory.join("finalize.wgf0").try_exists()?
                    || directory.join("execution.wgx1").try_exists()?
                    || directory.join("completion.wxc1").try_exists()?
                    || directory.join("target.wxi3").try_exists()?
                {
                    return Err(invalid(
                        "WSFR admission journal lost its original signed request",
                    ));
                }
                let current = authority.read_head999(source, enrollment, reader)?;
                if current.as_ref().is_some_and(|head| head.grant_id == grant) {
                    return Err(invalid(
                        "WSFR existing grant requires its original admission journal",
                    ));
                }
                let generation = match &current {
                    Some(head) => head
                        .generation
                        .checked_add(1)
                        .ok_or_else(|| invalid("WSFR generation exhausted"))?,
                    None => 1,
                };
                let predecessor = current.map_or([0; 32], |head| head.head);
                let mut nonce = [0; 32];
                getrandom::fill(&mut nonce)
                    .map_err(|_| invalid("WSFR admission journal entropy unavailable"))?;
                if nonce == [0; 32] {
                    return Err(invalid("WSFR admission nonce invalid"));
                }
                let mut bytes = binding;
                bytes.extend_from_slice(&nonce);
                bytes.extend_from_slice(&generation.to_le_bytes());
                bytes.extend_from_slice(&predecessor);
                let mut signed = JOURNAL_DOMAIN1005.to_vec();
                signed.extend_from_slice(&bytes);
                bytes.extend_from_slice(&reader.sign(&signed).to_bytes());
                publish_journal1005(directory, "request.wgj1", &bytes)?;
                (nonce, generation, predecessor)
            }
        };
        if nonce == [0; 32] || generation == 0 || (generation == 1) != (predecessor == [0; 32]) {
            return Err(invalid("WSFR admission journal invalid CAS tuple"));
        }
        File::open(directory)?.sync_all()?;
        Ok(Self {
            directory: directory.to_path_buf(),
            _lock: lock,
            source,
            enrollment,
            principal,
            grant,
            nonce,
            generation,
            predecessor,
            authority: authority_key,
        })
    }

    fn read_admission_evidence1007(
        &self,
        witnesses: &[crate::WsfrWitness982<'_>],
    ) -> Result<
        (
            WsfrGenerationReservation999,
            SignedWsfrTransition982,
            Vec<WsfrReceipt982>,
            Vec<u8>,
        ),
        DurabilityError,
    > {
        let frame = read_bounded1005(
            &self.directory.join("finalize.wgt0"),
            MAX_FINALIZE_FRAME1005,
        )?
        .ok_or_else(|| invalid("WSFR journal requires retained admission evidence"))?;
        let keys = witnesses
            .iter()
            .map(|witness| witness.pinned_signer)
            .collect();
        let (reservation, register, receipts) =
            target_evidence1014::decode_admission_frame1014(self.into(), &frame, keys)?;
        Ok((reservation, register, receipts, frame))
    }

    fn verify_finalization1007(
        &self,
        reservation: &WsfrGenerationReservation999,
        frame: &[u8],
        done: &WsfrGenerationFinalization1000,
    ) -> Result<(), DurabilityError> {
        done.verify(self.authority, reservation.head)?;
        let mut commitment = FINALIZE_DOMAIN.to_vec();
        commitment.extend_from_slice(&frame[4..]);
        if done.receipt_commitment != sha256(&commitment).0 {
            return Err(invalid(
                "WSFR finalization ACK does not bind retained cohort",
            ));
        }
        Ok(())
    }

    fn read_verified_finalized_admission1012(
        &self,
        witnesses: &[crate::WsfrWitness982<'_>],
    ) -> Result<VerifiedFinalizedAdmission1012, DurabilityError> {
        let (reservation, register, receipts, frame) =
            self.read_admission_evidence1007(witnesses)?;
        let ack = read_bounded1005(&self.directory.join("finalize.wgf0"), FINALIZED_BYTES)?
            .ok_or_else(|| {
                invalid("WSFR execution or Release requires durable signed finalization ACK")
            })?;
        let done = target_evidence1014::decode_finalized_ack1014(
            &reservation,
            &frame,
            &ack,
            self.authority,
        )?;
        Ok(VerifiedFinalizedAdmission1012 {
            reservation,
            register,
            receipts,
            frame,
            ack,
            done,
        })
    }

    fn observe_finalized_execution1012(
        &self,
        admission: &VerifiedFinalizedAdmission1012,
        witnesses: &[crate::WsfrWitness982<'_>],
        reader: &SigningKey,
        authority: &TcpWsfrGenerationAuthorityClient999,
    ) -> Result<(), DurabilityError> {
        if authority.pinned_authority_key() != self.authority {
            return Err(invalid("WSFR execution authority pin changed"));
        }
        let (current, done) = authority.active_evidence1008(&admission.reservation, reader)?;
        if done.as_ref() != Some(&admission.done) {
            return Err(invalid(
                "WSFR execution exact finalization no longer current evidence",
            ));
        }
        observe_live_cohort1013(witnesses, &admission.register, &current, reader)?;
        File::open(&self.directory)?.sync_all()?;
        Ok(())
    }

    /// Existing evidence selects a read-only recovery protocol, never a new CAS.
    /// Pending evidence may still need exact finalization; every retained WGT0
    /// requires live, fresh, independently anchored cohort observations.
    pub(crate) fn recover_retained1007(
        &self,
        witnesses: &[crate::WsfrWitness982<'_>],
        reader: &SigningKey,
        authority: &TcpWsfrGenerationAuthorityClient999,
    ) -> Result<
        Option<(WsfrGenerationReservation999, WsfrGenerationFinalization1000)>,
        DurabilityError,
    > {
        if !self.directory.join("finalize.wgt0").try_exists()? {
            if self.directory.join("finalize.wgf0").try_exists()? {
                return Err(invalid("WSFR finalization ACK without original evidence"));
            }
            return Ok(None);
        }
        let (reservation, register, _, frame) = self.read_admission_evidence1007(witnesses)?;
        let retained = read_bounded1005(&self.directory.join("finalize.wgf0"), FINALIZED_BYTES)?;
        if let Some(bytes) = &retained {
            let done =
                WsfrGenerationFinalization1000::decode(bytes, self.authority, reservation.head)?;
            self.verify_finalization1007(&reservation, &frame, &done)?;
        }
        let (current, done) = authority.active_evidence1008(&reservation, reader)?;
        if let Some(done) = &done {
            self.verify_finalization1007(&reservation, &frame, done)?;
            if retained
                .as_ref()
                .is_some_and(|bytes| *bytes != done.encode())
            {
                return Err(invalid(
                    "WSFR historical finalization differs from retained ACK",
                ));
            }
        } else if retained.is_some() || current != reservation {
            return Err(invalid(
                "WSFR finalized journal cannot return to pending reservation",
            ));
        }
        // WGT0 was published only after all witnesses had admitted this grant.
        // Even for a pending finalization, never re-register from this slot.
        observe_live_cohort1013(witnesses, &register, &current, reader)?;
        let done = match done {
            Some(done) => done,
            None => authority.finalize_frame1005(&reservation, &frame)?,
        };
        self.verify_finalization1007(&reservation, &frame, &done)?;
        if retained.is_none() {
            publish_journal1005(&self.directory, "finalize.wgf0", &done.encode())?;
        }
        File::open(&self.directory)?.sync_all()?;
        Ok(Some((reservation, done)))
    }

    pub(crate) fn release_operation1006(
        &self,
        reader: &SigningKey,
        witnesses: &[crate::WsfrWitness982<'_>],
        begin: bool,
    ) -> Result<
        (
            SignedWsfrTransition982,
            SignedWsfrTransition982,
            Vec<WsfrReceipt982>,
        ),
        DurabilityError,
    > {
        if reader.verifying_key().to_bytes() != self.principal {
            return Err(invalid("WSFR release journal signer mismatch"));
        }
        let admission = self.read_verified_finalized_admission1012(witnesses)?;
        self.require_execution_completion1011(&admission)?;
        let register = admission.register;
        let admissions = admission.receipts;
        let operation = SignedWsfrTransition982::sign_with_reservation1008(
            self.source,
            WsfrTransitionKind982::Release(crate::WsfrReader982 {
                reader_key: self.principal,
                intent_id: self.grant,
                generation: self.generation,
            }),
            reader,
            register
                .reservation1008
                .ok_or_else(|| invalid("WSFR Release journal requires exact reservation"))?,
        )?;
        let bytes = encode_wsfr_operation982(&operation);
        match read_bounded1005(&self.directory.join("release.cw98"), OP_BYTES)? {
            Some(retained) if retained == bytes => {}
            Some(_) => {
                return Err(invalid(
                    "WSFR retained signed Release differs from journal binding",
                ));
            }
            None if begin => publish_journal1005(&self.directory, "release.cw98", &bytes)?,
            None => return Err(invalid("WSFR no previously authorized Release to recover")),
        }
        File::open(&self.directory)?.sync_all()?;
        Ok((operation, register, admissions))
    }

    /// Verify the complete, previously durable Release without contacting a witness
    /// to perform Release or manufacturing missing receipts during serving admission.
    pub(crate) fn verify_released_receipts1023(
        &self,
        reader: &SigningKey,
        witnesses: &[crate::WsfrWitness982<'_>],
    ) -> Result<(), DurabilityError> {
        let (operation, _, _) = self.release_operation1006(reader, witnesses, false)?;
        for witness in witnesses {
            let name = format!(
                "release-{}.receipt",
                witness
                    .pinned_signer
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect::<String>()
            );
            let bytes = read_bounded1005(&self.directory.join(name), RECEIPT_BYTES)?
                .ok_or_else(|| invalid("serving requires every original Release receipt"))?;
            let receipt =
                decode_wsfr_receipt_for_operation1013(&bytes, witness.pinned_signer, &operation)?;
            if encode_wsfr_receipt982(&receipt) != bytes {
                return Err(invalid("serving Release receipt is noncanonical"));
            }
        }
        Ok(())
    }

    pub(crate) fn release_receipt1006(
        &self,
        operation: &SignedWsfrTransition982,
        register: &SignedWsfrTransition982,
        admission: &WsfrReceipt982,
        witness: &crate::WsfrWitness982<'_>,
    ) -> Result<(), DurabilityError> {
        let name = format!(
            "release-{}.receipt",
            witness
                .pinned_signer
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>()
        );
        if let Some(bytes) = read_bounded1005(&self.directory.join(&name), RECEIPT_BYTES)? {
            let receipt =
                decode_wsfr_receipt_for_operation1013(&bytes, witness.pinned_signer, operation)?;
            if encode_wsfr_receipt982(&receipt) != bytes {
                return Err(invalid("WSFR retained Release receipt is noncanonical"));
            }
            File::open(&self.directory)?.sync_all()?;
            return Ok(());
        }
        let receipt = witness.external.wsfr_release_with_admission1006(
            operation,
            register,
            admission,
            witness.pinned_signer,
        )?;
        // The immediately preceding RPC strictly decoded the receipt and bound
        // it to this exact signed operation. No mutation or second trust boundary.
        publish_journal1005(&self.directory, &name, &encode_wsfr_receipt982(&receipt))
    }

    pub(crate) fn reserve_exact1005(
        &self,
        reader: &SigningKey,
        authority: &TcpWsfrGenerationAuthorityClient999,
    ) -> Result<WsfrGenerationReservation999, DurabilityError> {
        if self.principal != reader.verifying_key().to_bytes()
            || self.authority != authority.pinned_authority_key()
        {
            return Err(invalid("WSFR admission journal signer changed"));
        }
        // A replay of the original CAS is safe both before and after its durable
        // commit. A newer head or a competing grant fails rather than re-allocates.
        authority.reserve999(
            self.source,
            self.enrollment,
            self.grant,
            self.nonce,
            self.generation,
            self.predecessor,
            reader,
        )
    }

    pub(crate) fn finalize_exact1005(
        &self,
        authority: &TcpWsfrGenerationAuthorityClient999,
        reservation: &WsfrGenerationReservation999,
        op: &SignedWsfrTransition982,
        fresh: &[WsfrReceipt982],
    ) -> Result<WsfrGenerationFinalization1000, DurabilityError> {
        reservation.verify_for_grant999(
            self.source,
            self.enrollment,
            self.principal,
            self.grant,
            self.authority,
        )?;
        if reservation.generation != self.generation
            || reservation.issue_nonce != self.nonce
            || reservation.predecessor_head != self.predecessor
            || authority.pinned_authority_key() != self.authority
        {
            return Err(invalid(
                "WSFR admission journal finalization reservation mismatch",
            ));
        }
        // Fresh receipts confirm live grants. The authority may already have
        // committed different (earlier) state digests for this exact Register.
        let candidate = finalization_frame1005(self.authority, reservation, op, fresh)?;
        let frame = match read_bounded1005(
            &self.directory.join("finalize.wgt0"),
            MAX_FINALIZE_FRAME1005,
        )? {
            None => {
                publish_journal1005(&self.directory, "finalize.wgt0", &candidate)?;
                candidate
            }
            Some(retained) => {
                let offset = 4 + CERT_BYTES + OP_BYTES + 1;
                if retained.len() != candidate.len() || retained[..offset] != candidate[..offset] {
                    return Err(invalid(
                        "WSFR admission journal retained finalization binding changed",
                    ));
                }
                let mut keys: Vec<_> = fresh.iter().map(|receipt| receipt.witness_key).collect();
                keys.sort_unstable();
                let mut old = Vec::with_capacity(keys.len());
                for (bytes, key) in retained[offset..].chunks_exact(RECEIPT_BYTES).zip(keys) {
                    let receipt = decode_wsfr_receipt982(bytes, key)?;
                    receipt.verify_for_operation(key, op)?;
                    if receipt.phase != WsfrPhase982::Open || receipt.live_intents == 0 {
                        return Err(invalid(
                            "WSFR admission journal retained receipt not open and live",
                        ));
                    }
                    old.push(receipt);
                }
                if finalization_frame1005(self.authority, reservation, op, &old)? != retained {
                    return Err(invalid(
                        "WSFR admission journal retained receipt bytes noncanonical",
                    ));
                }
                File::open(&self.directory)?.sync_all()?;
                retained
            }
        };
        let done = authority.finalize_frame1005(reservation, &frame)?;
        let ack = done.encode();
        match read_bounded1005(&self.directory.join("finalize.wgf0"), FINALIZED_BYTES)? {
            Some(retained) if retained == ack => {}
            Some(_) => return Err(invalid("WSFR retained signed finalization ACK changed")),
            None => publish_journal1005(&self.directory, "finalize.wgf0", &ack)?,
        }
        File::open(&self.directory)?.sync_all()?;
        Ok(done)
    }
}

#[cfg(all(test, target_os = "linux"))]
fn journal_sigkill1005(name: &str, step: &str) {
    if std::env::var("CFMD_CONT1005_JOURNAL_SIGKILL")
        .ok()
        .as_deref()
        != Some(&format!("{name}-{step}"))
    {
        return;
    }
    let status = std::process::Command::new("kill")
        .arg("-9")
        .arg(std::process::id().to_string())
        .status()
        .unwrap();
    assert!(status.success());
    std::process::abort();
}

#[cfg(all(test, target_os = "linux"))]
fn cont1002_sigkill_boundary(boundary: &str) {
    if std::env::var("CFMD_CONT1002_SIGKILL_BOUNDARY")
        .ok()
        .as_deref()
        != Some(boundary)
    {
        return;
    }
    let pid = std::process::id().to_string();
    let result = std::process::Command::new("kill")
        .arg("-9")
        .arg(pid)
        .status()
        .expect("CONT1002 SIGKILL executable");
    assert!(result.success(), "CONT1002 SIGKILL command failed");
    std::thread::sleep(Duration::from_secs(3));
    panic!("CONT1002 SIGKILL did not terminate worker");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::thread;

    static SEQ: AtomicUsize = AtomicUsize::new(1);

    fn fixture(name: &str, responder: SigningKey) -> (TcpWsfrGenerationAuthority999, PathBuf) {
        let directory = std::env::temp_dir().join(format!(
            "cfmd-wsfr-generation999-{}-{}-{}",
            name,
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed),
        ));
        let server = TcpWsfrGenerationAuthority999::from_listener(
            TcpListener::bind("127.0.0.1:0").unwrap(),
            &directory,
            responder,
        )
        .unwrap();
        (server, directory)
    }

    fn source() -> WsfrSource982 {
        WsfrSource982 {
            lineage: [61; 32],
            epoch: 8,
            issuer_key: SigningKey::from_bytes(&[63; 32]).verifying_key().to_bytes(),
        }
    }

    #[test]
    fn cont1000_cohort_receipts_gate_successor_and_recover_after_cold_reopen() {
        use crate::{WitnessReaderRegistry982, WsfrReader982};
        let authority = SigningKey::from_bytes(&[131; 32]);
        let pinned_authority = authority.verifying_key().to_bytes();
        let issuer = SigningKey::from_bytes(&[132; 32]);
        let source = WsfrSource982 {
            lineage: [133; 32],
            epoch: 5,
            issuer_key: issuer.verifying_key().to_bytes(),
        };
        let reader = SigningKey::from_bytes(&[134; 32]);
        let witnesses = [
            SigningKey::from_bytes(&[135; 32]),
            SigningKey::from_bytes(&[136; 32]),
        ];
        let enrollment = Sha256Digest([137; 32]);
        let grant_a = [138; 32];
        let (stub, directory) = fixture("finalize", SigningKey::from_bytes(&[131; 32]));
        drop(stub);
        let roster = vec![
            witnesses[0].verifying_key().to_bytes(),
            witnesses[1].verifying_key().to_bytes(),
        ];
        let server = TcpWsfrGenerationAuthority999::from_listener_provisioned1000(
            TcpListener::bind("127.0.0.1:0").unwrap(),
            &directory,
            authority,
            vec![(enrollment, roster.clone())],
        )
        .unwrap();
        let client = TcpWsfrGenerationAuthorityClient999::new(
            server.local_addr().unwrap(),
            Duration::from_secs(3),
            pinned_authority,
        )
        .unwrap();
        let worker = thread::spawn(move || {
            let mut statuses = Vec::new();
            for _ in 0..12 {
                statuses.push(server.serve_one().is_ok());
            }
            statuses
        });
        let first = client
            .reserve999(source, enrollment, grant_a, [139; 32], 1, [0; 32], &reader)
            .unwrap();
        assert!(
            client
                .reserve999(
                    source, enrollment, [140; 32], [141; 32], 2, first.head, &reader
                )
                .is_err()
        );
        let registration = SignedWsfrTransition982::sign_with_reservation1008(
            source,
            WsfrTransitionKind982::Register(WsfrReader982 {
                intent_id: grant_a,
                reader_key: reader.verifying_key().to_bytes(),
                generation: 1,
            }),
            &reader,
            first,
        )
        .unwrap();
        let mut receipts = Vec::new();
        for (i, signer) in witnesses.iter().enumerate() {
            let state_dir = directory.join(format!("witness-{i}"));
            let mut registry = WitnessReaderRegistry982::open(state_dir, signer.clone()).unwrap();
            let opened =
                SignedWsfrTransition982::sign(source, WsfrTransitionKind982::Open, &issuer)
                    .unwrap();
            registry.apply(opened).unwrap();
            receipts.push(registry.apply(registration).unwrap());
        }
        let mut forged = receipts.clone();
        let other = SigningKey::from_bytes(&[142; 32]);
        let mut third =
            WitnessReaderRegistry982::open(directory.join("other"), other.clone()).unwrap();
        third
            .apply(
                SignedWsfrTransition982::sign(source, WsfrTransitionKind982::Open, &issuer)
                    .unwrap(),
            )
            .unwrap();
        forged[1] = third.apply(registration).unwrap();
        assert!(
            client
                .finalize_cohort1000(&first, &registration, &forged)
                .is_err()
        );
        let done = client
            .finalize_cohort1000(&first, &registration, &receipts)
            .unwrap();
        done.verify(pinned_authority, first.head).unwrap();
        assert_eq!(
            client
                .finalize_cohort1000(&first, &registration, &receipts)
                .unwrap(),
            done
        );
        let frame =
            finalization_frame1005(pinned_authority, &first, &registration, &receipts).unwrap();
        let offset = 4 + CERT_BYTES + OP_BYTES + 1;
        let mut changed = frame.clone();
        *changed.last_mut().unwrap() ^= 1;
        let mut swapped = frame.clone();
        swapped[offset..offset + RECEIPT_BYTES].copy_from_slice(&frame[offset + RECEIPT_BYTES..]);
        swapped[offset + RECEIPT_BYTES..].copy_from_slice(&frame[offset..offset + RECEIPT_BYTES]);
        let truncated = frame[..frame.len() - 1].to_vec();
        let mut incomplete = frame[..offset + RECEIPT_BYTES].to_vec();
        incomplete[offset - 1] = 1;
        for malicious in [changed, swapped, truncated, incomplete] {
            let mut wire = client.connect().unwrap();
            wire.write_all(&malicious).unwrap();
            wire.shutdown(std::net::Shutdown::Write).unwrap();
            let mut received = Vec::new();
            let _ = wire.read_to_end(&mut received);
            assert!(
                received.is_empty(),
                "malformed finalized replay received a signed ACK"
            );
        }
        assert_eq!(client.finalize_frame1005(&first, &frame).unwrap(), done);
        let second = client
            .reserve999(
                source, enrollment, [140; 32], [141; 32], 2, first.head, &reader,
            )
            .unwrap();
        assert_eq!(second.generation, 2);
        assert_eq!(
            client.read_head999(source, enrollment, &reader).unwrap(),
            Some(second)
        );
        assert_eq!(
            worker.join().unwrap(),
            vec![
                true, false, false, true, true, false, false, false, false, true, true, true
            ]
        );
        let reopened = TcpWsfrGenerationAuthority999::from_listener_provisioned1000(
            TcpListener::bind("127.0.0.1:0").unwrap(),
            &directory,
            SigningKey::from_bytes(&[131; 32]),
            vec![(enrollment, roster)],
        )
        .unwrap();
        assert_eq!(reopened.read_finalization1000(&first).unwrap(), Some(done));
        let path = reopened.finalization_path1000(&first);
        let mut bytes = fs::read(&path).unwrap();
        assert!(bytes.len() > FINALIZED_BYTES + 2 * RECEIPT_BYTES);
        let last = bytes.len() - 1;
        bytes[last] ^= 1;
        fs::write(&path, bytes).unwrap();
        assert!(
            reopened.read_finalization1000(&first).is_err(),
            "tampered retained witness receipt must fail closed"
        );
        drop(reopened);
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn cont1000_pending_blocks_second_generation_after_authority_cold_reopen() {
        let signer = SigningKey::from_bytes(&[151; 32]);
        let key = signer.verifying_key().to_bytes();
        let reader = SigningKey::from_bytes(&[152; 32]);
        let pins = [
            SigningKey::from_bytes(&[153; 32])
                .verifying_key()
                .to_bytes(),
            SigningKey::from_bytes(&[154; 32])
                .verifying_key()
                .to_bytes(),
        ];
        let enrollment = Sha256Digest([155; 32]);
        let (stub, directory) = fixture("pending-reopen", SigningKey::from_bytes(&[151; 32]));
        drop(stub);
        let server = TcpWsfrGenerationAuthority999::from_listener_provisioned1000(
            TcpListener::bind("127.0.0.1:0").unwrap(),
            &directory,
            signer,
            vec![(enrollment, pins.to_vec())],
        )
        .unwrap();
        let client = TcpWsfrGenerationAuthorityClient999::new(
            server.local_addr().unwrap(),
            Duration::from_secs(3),
            key,
        )
        .unwrap();
        let worker = thread::spawn(move || {
            server.serve_one().unwrap();
        });
        let first = client
            .reserve999(
                source(),
                enrollment,
                [156; 32],
                [157; 32],
                1,
                [0; 32],
                &reader,
            )
            .unwrap();
        worker.join().unwrap();
        let reopened = TcpWsfrGenerationAuthority999::from_listener_provisioned1000(
            TcpListener::bind("127.0.0.1:0").unwrap(),
            &directory,
            SigningKey::from_bytes(&[151; 32]),
            vec![(enrollment, pins.to_vec())],
        )
        .unwrap();
        let client = TcpWsfrGenerationAuthorityClient999::new(
            reopened.local_addr().unwrap(),
            Duration::from_secs(3),
            key,
        )
        .unwrap();
        let worker = thread::spawn(move || {
            assert!(reopened.serve_one().is_err());
            assert!(reopened.serve_one().is_ok());
        });
        assert!(
            client
                .reserve999(
                    source(),
                    enrollment,
                    [158; 32],
                    [159; 32],
                    2,
                    first.head,
                    &reader
                )
                .is_err()
        );
        assert_eq!(
            client
                .reserve999(
                    source(),
                    enrollment,
                    [156; 32],
                    [157; 32],
                    1,
                    [0; 32],
                    &reader
                )
                .unwrap(),
            first
        );
        worker.join().unwrap();
        let altered = vec![
            pins[0],
            SigningKey::from_bytes(&[160; 32])
                .verifying_key()
                .to_bytes(),
        ];
        assert!(
            TcpWsfrGenerationAuthority999::from_listener_provisioned1000(
                TcpListener::bind("127.0.0.1:0").unwrap(),
                &directory,
                SigningKey::from_bytes(&[151; 32]),
                vec![(enrollment, altered)],
            )
            .is_err()
        );
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn cont999_signed_reservation_cas_lost_ack_cold_reopen_and_divergent_witnesses() {
        let signer = SigningKey::from_bytes(&[67; 32]);
        let key = signer.verifying_key().to_bytes();
        let reader = SigningKey::from_bytes(&[68; 32]);
        let enrollment = Sha256Digest([69; 32]);
        let (server, directory) = fixture("cas", signer);
        let endpoint = server.local_addr().unwrap();
        let client_a =
            TcpWsfrGenerationAuthorityClient999::new(endpoint, Duration::from_secs(3), key)
                .unwrap();
        let client_b = client_a.clone();
        let original = [70; 32];
        let nonce = [71; 32];
        let worker = thread::spawn(move || {
            for _ in 0..5 {
                server.serve_one().unwrap();
            }
        });
        assert!(
            client_a
                .read_head999(source(), enrollment, &reader)
                .unwrap()
                .is_none()
        );
        let first = client_a
            .reserve999(source(), enrollment, original, nonce, 1, [0; 32], &reader)
            .unwrap();
        assert_eq!(first.generation, 1);
        first.verify(key).unwrap();
        let replay = client_b
            .reserve999(source(), enrollment, original, nonce, 1, [0; 32], &reader)
            .unwrap();
        assert_eq!(replay, first);
        assert_eq!(
            client_a
                .read_head999(source(), enrollment, &reader)
                .unwrap(),
            Some(first.clone())
        );
        let second = client_b
            .reserve999(
                source(),
                enrollment,
                [72; 32],
                [73; 32],
                2,
                first.head,
                &reader,
            )
            .unwrap();
        assert_eq!(second.predecessor_head, first.head);
        worker.join().unwrap();
        let (reopened, _) = (
            TcpWsfrGenerationAuthority999::from_listener(
                TcpListener::bind("127.0.0.1:0").unwrap(),
                &directory,
                SigningKey::from_bytes(&[67; 32]),
            )
            .unwrap(),
            (),
        );
        let endpoint = reopened.local_addr().unwrap();
        let next = TcpWsfrGenerationAuthorityClient999::new(endpoint, Duration::from_secs(3), key)
            .unwrap();
        let worker = thread::spawn(move || {
            reopened.serve_one().unwrap();
            reopened.serve_one().unwrap();
        });
        assert_eq!(
            next.read_head999(source(), enrollment, &reader).unwrap(),
            Some(second.clone())
        );
        let third = next
            .reserve999(
                source(),
                enrollment,
                [74; 32],
                [75; 32],
                3,
                second.head,
                &reader,
            )
            .unwrap();
        assert_eq!(third.generation, 3);
        worker.join().unwrap();
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn cont999_conflicting_multihost_cas_never_issues_duplicate_generation() {
        let signer = SigningKey::from_bytes(&[91; 32]);
        let key = signer.verifying_key().to_bytes();
        let reader = SigningKey::from_bytes(&[92; 32]);
        let (server, directory) = fixture("multihost", signer);
        let client = TcpWsfrGenerationAuthorityClient999::new(
            server.local_addr().unwrap(),
            Duration::from_secs(3),
            key,
        )
        .unwrap();
        let worker = thread::spawn(move || {
            assert!(server.serve_one().is_ok());
            assert!(server.serve_one().is_err());
            assert!(server.serve_one().is_err());
            assert!(server.serve_one().is_ok());
        });
        let first = client
            .reserve999(
                source(),
                Sha256Digest([93; 32]),
                [94; 32],
                [95; 32],
                1,
                [0; 32],
                &reader,
            )
            .unwrap();
        assert!(
            client
                .reserve999(
                    source(),
                    Sha256Digest([93; 32]),
                    [96; 32],
                    [97; 32],
                    1,
                    [0; 32],
                    &reader
                )
                .is_err()
        );
        assert!(
            client
                .reserve999(
                    source(),
                    Sha256Digest([93; 32]),
                    [96; 32],
                    [98; 32],
                    3,
                    first.head,
                    &reader
                )
                .is_err()
        );
        let second = client
            .reserve999(
                source(),
                Sha256Digest([93; 32]),
                [96; 32],
                [99; 32],
                2,
                first.head,
                &reader,
            )
            .unwrap();
        assert_eq!(second.generation, 2);
        worker.join().unwrap();
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn cont999_reservation_rejects_forged_cohort_reader_grant_and_unsigned_requests() {
        let signer = SigningKey::from_bytes(&[77; 32]);
        let key = signer.verifying_key().to_bytes();
        let reader = SigningKey::from_bytes(&[78; 32]);
        let (server, directory) = fixture("forgery", signer);
        let endpoint = server.local_addr().unwrap();
        let client =
            TcpWsfrGenerationAuthorityClient999::new(endpoint, Duration::from_secs(3), key)
                .unwrap();
        let worker = thread::spawn(move || {
            server.serve_one().unwrap();
        });
        let cert = client
            .reserve999(
                source(),
                Sha256Digest([79; 32]),
                [80; 32],
                [81; 32],
                1,
                [0; 32],
                &reader,
            )
            .unwrap();
        worker.join().unwrap();
        assert!(
            cert.verify_for_grant999(
                source(),
                Sha256Digest([79; 32]),
                reader.verifying_key().to_bytes(),
                [82; 32],
                key
            )
            .is_err()
        );
        assert!(
            cert.verify_for_grant999(
                source(),
                Sha256Digest([83; 32]),
                reader.verifying_key().to_bytes(),
                [80; 32],
                key
            )
            .is_err()
        );
        assert!(cert.verify([88; 32]).is_err());
        let mut forged = cert.clone();
        forged.generation = 100;
        assert!(forged.verify(key).is_err());
        let mut forged = cert.clone();
        forged.head = [99; 32];
        assert!(forged.verify(key).is_err());
        fs::remove_dir_all(directory).unwrap();
    }

    #[cfg(target_os = "linux")]
    fn cont1002_crash_fixture(
        directory: &Path,
    ) -> (TcpWsfrGenerationAuthority999, WsfrGenerationReservation999) {
        let signer = SigningKey::from_bytes(&[131; 32]);
        let reader = SigningKey::from_bytes(&[134; 32]);
        let witnesses = [
            SigningKey::from_bytes(&[135; 32]),
            SigningKey::from_bytes(&[136; 32]),
        ];
        let enrollment = Sha256Digest([137; 32]);
        let server = TcpWsfrGenerationAuthority999::from_listener_provisioned1000(
            TcpListener::bind("127.0.0.1:0").unwrap(),
            directory,
            signer.clone(),
            vec![(
                enrollment,
                witnesses
                    .iter()
                    .map(|key| key.verifying_key().to_bytes())
                    .collect(),
            )],
        )
        .unwrap();
        let grant_id = [138; 32];
        let nonce = [139; 32];
        let mut head_message = DOMAIN.to_vec();
        head_message.extend_from_slice(&source_bytes(source()));
        head_message.extend_from_slice(&enrollment.0);
        head_message.extend_from_slice(&reader.verifying_key().to_bytes());
        head_message.extend_from_slice(&grant_id);
        head_message.extend_from_slice(&nonce);
        head_message.extend_from_slice(&1u64.to_le_bytes());
        head_message.extend_from_slice(&[0; 32]);
        let mut cert = WsfrGenerationReservation999 {
            source: source(),
            enrollment,
            principal: reader.verifying_key().to_bytes(),
            grant_id,
            issue_nonce: nonce,
            generation: 1,
            predecessor_head: [0; 32],
            head: sha256(&head_message).0,
            authority_key: signer.verifying_key().to_bytes(),
            signature: [0; 64],
        };
        cert.signature = signer.sign(&cert.unsigned()).to_bytes();
        (server, cert)
    }

    #[cfg(target_os = "linux")]
    fn cont1002_complete_evidence(
        server: &TcpWsfrGenerationAuthority999,
        cert: &WsfrGenerationReservation999,
    ) -> (WsfrGenerationFinalization1000, Vec<u8>) {
        let issuer = SigningKey::from_bytes(&[63; 32]);
        let reader = SigningKey::from_bytes(&[134; 32]);
        let op = SignedWsfrTransition982::sign_with_reservation1008(
            source(),
            WsfrTransitionKind982::Register(crate::WsfrReader982 {
                intent_id: cert.grant_id,
                reader_key: cert.principal,
                generation: 1,
            }),
            &reader,
            *cert,
        )
        .unwrap();
        let mut receipts = Vec::new();
        for (i, seed) in [135u8, 136u8].into_iter().enumerate() {
            let key = SigningKey::from_bytes(&[seed; 32]);
            let mut registry = crate::WitnessReaderRegistry982::open(
                server.directory.join(format!("cont1002-witness-{i}")),
                key,
            )
            .unwrap();
            registry
                .apply(
                    SignedWsfrTransition982::sign(source(), WsfrTransitionKind982::Open, &issuer)
                        .unwrap(),
                )
                .unwrap();
            receipts.push(registry.apply(op).unwrap());
        }
        receipts.sort_unstable_by_key(|receipt| receipt.witness_key);
        let mut evidence = cert.encode();
        evidence.extend_from_slice(&encode_wsfr_operation982(&op));
        evidence.push(receipts.len() as u8);
        for receipt in &receipts {
            evidence.extend_from_slice(&encode_wsfr_receipt982(receipt));
        }
        let mut digest = FINALIZE_DOMAIN.to_vec();
        digest.extend_from_slice(&evidence);
        let mut finalization = WsfrGenerationFinalization1000 {
            reservation_head: cert.head,
            receipt_commitment: sha256(&digest).0,
            authority_key: server.signer.verifying_key().to_bytes(),
            signature: [0; 64],
        };
        finalization.signature = server.signer.sign(&finalization.unsigned()).to_bytes();
        (finalization, evidence)
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn cont1002_sigkill_generation_persistence_child() {
        let Some(dir) = std::env::var_os("CFMD_CONT1002_SIGKILL_DIRECTORY") else {
            return;
        };
        let stage = std::env::var("CFMD_CONT1002_SIGKILL_BOUNDARY").unwrap();
        let (server, cert) = cont1002_crash_fixture(Path::new(&dir));
        if stage.starts_with("reservation-") {
            server.persist(&cert).unwrap();
        } else {
            server.persist(&cert).unwrap();
            let (finalization, evidence) = cont1002_complete_evidence(&server, &cert);
            server
                .persist_finalization1000(&cert, &finalization, &evidence)
                .unwrap();
        }
        panic!("CONT1002 crash injection never fired at {stage}");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn cont1002_sigkill_reservation_and_cohort_evidence_four_boundaries_each() {
        use std::os::unix::process::ExitStatusExt as _;
        for prefix in ["reservation", "finalization"] {
            for step in ["write", "sync", "rename", "dirsync"] {
                let stage = format!("{prefix}-{step}");
                let dir = std::env::temp_dir().join(format!(
                    "cfmd-cont1002-kill-{}-{}-{}",
                    std::process::id(),
                    prefix,
                    step,
                ));
                if dir.exists() {
                    fs::remove_dir_all(&dir).unwrap();
                }
                let child = std::process::Command::new(std::env::current_exe().unwrap())
                    .arg("--exact")
                    .arg("wsfr_generation999::tests::cont1002_sigkill_generation_persistence_child")
                    .arg("--nocapture")
                    .env("CFMD_CONT1002_SIGKILL_DIRECTORY", &dir)
                    .env("CFMD_CONT1002_SIGKILL_BOUNDARY", &stage)
                    .output()
                    .unwrap();
                assert_eq!(
                    child.status.signal(),
                    Some(9),
                    "stage {stage}: {}",
                    String::from_utf8_lossy(&child.stderr)
                );
                let (server, cert) = cont1002_crash_fixture(&dir);
                if prefix == "reservation" {
                    let recovered = server
                        .read_record(cert.source, cert.enrollment, cert.principal)
                        .unwrap();
                    assert_eq!(
                        recovered.is_some(),
                        step == "rename" || step == "dirsync",
                        "{stage}"
                    );
                    if recovered.is_none() {
                        server.persist(&cert).unwrap();
                        assert_eq!(
                            server
                                .read_record(cert.source, cert.enrollment, cert.principal)
                                .unwrap(),
                            Some(cert)
                        );
                    }
                } else {
                    assert_eq!(
                        server
                            .read_record(cert.source, cert.enrollment, cert.principal)
                            .unwrap(),
                        Some(cert.clone())
                    );
                    let recovered = server.read_finalization1000(&cert).unwrap();
                    assert_eq!(
                        recovered.is_some(),
                        step == "rename" || step == "dirsync",
                        "{stage}"
                    );
                    if recovered.is_none() {
                        let (finalization, evidence) = cont1002_complete_evidence(&server, &cert);
                        server
                            .persist_finalization1000(&cert, &finalization, &evidence)
                            .unwrap();
                        assert_eq!(
                            server.read_finalization1000(&cert).unwrap(),
                            Some(finalization)
                        );
                    }
                }
                drop(server);
                fs::remove_dir_all(&dir).unwrap();
            }
        }
    }
    #[test]
    fn cont1005_exact_request_replays_after_lost_wga9_ack() {
        let signer = SigningKey::from_bytes(&[201; 32]);
        let reader = SigningKey::from_bytes(&[202; 32]);
        let enrollment = Sha256Digest([203; 32]);
        let (stub, directory) = fixture("cont1005-wga9", signer.clone());
        drop(stub);
        let slot = directory.join("client");
        fs::create_dir(&slot).unwrap();
        let server = TcpWsfrGenerationAuthority999::from_listener_provisioned1000(
            TcpListener::bind("127.0.0.1:0").unwrap(),
            &directory,
            signer.clone(),
            vec![(
                enrollment,
                vec![
                    SigningKey::from_bytes(&[204; 32])
                        .verifying_key()
                        .to_bytes(),
                    SigningKey::from_bytes(&[205; 32])
                        .verifying_key()
                        .to_bytes(),
                ],
            )],
        )
        .unwrap();
        let address = server.local_addr().unwrap();
        let client = TcpWsfrGenerationAuthorityClient999::new(
            address,
            Duration::from_secs(3),
            signer.verifying_key().to_bytes(),
        )
        .unwrap();
        let worker = thread::spawn(move || {
            for _ in 0..4 {
                server.serve_one().unwrap();
            }
        });
        let grant = [206; 32];
        let journal = WsfrAdmissionJournal1005::prepare_or_reopen(
            &slot,
            source(),
            enrollment,
            grant,
            &reader,
            &client,
        )
        .unwrap();
        let original = fs::read(slot.join("request.wgj1")).unwrap();
        let proxy = TcpListener::bind("127.0.0.1:0").unwrap();
        let through_proxy = TcpWsfrGenerationAuthorityClient999::new(
            proxy.local_addr().unwrap(),
            Duration::from_secs(3),
            signer.verifying_key().to_bytes(),
        )
        .unwrap();
        let forward = thread::spawn(move || {
            let (mut downstream, _) = proxy.accept().unwrap();
            let mut request = [0; REQUEST_BYTES];
            downstream.read_exact(&mut request).unwrap();
            let mut upstream = TcpStream::connect(address).unwrap();
            upstream.write_all(&request).unwrap();
            let mut reply = [0; CERT_BYTES];
            upstream.read_exact(&mut reply).unwrap();
            reply
        });
        assert!(journal.reserve_exact1005(&reader, &through_proxy).is_err());
        let lost = forward.join().unwrap();
        drop(journal);
        let wrong = TcpWsfrGenerationAuthorityClient999::new(
            address,
            Duration::from_secs(3),
            SigningKey::from_bytes(&[207; 32])
                .verifying_key()
                .to_bytes(),
        )
        .unwrap();
        assert!(
            WsfrAdmissionJournal1005::prepare_or_reopen(
                &slot,
                source(),
                enrollment,
                grant,
                &reader,
                &wrong
            )
            .is_err()
        );
        assert!(
            WsfrAdmissionJournal1005::prepare_or_reopen(
                &slot,
                WsfrSource982 {
                    epoch: source().epoch + 1,
                    ..source()
                },
                enrollment,
                grant,
                &reader,
                &client
            )
            .is_err()
        );
        let reopened = WsfrAdmissionJournal1005::prepare_or_reopen(
            &slot,
            source(),
            enrollment,
            grant,
            &reader,
            &client,
        )
        .unwrap();
        let cert = reopened.reserve_exact1005(&reader, &client).unwrap();
        assert_eq!(cert.encode(), lost);
        assert_eq!(fs::read(slot.join("request.wgj1")).unwrap(), original);
        assert_eq!(
            client.read_head999(source(), enrollment, &reader).unwrap(),
            Some(cert)
        );
        drop(reopened);
        worker.join().unwrap();
        fs::remove_dir_all(directory).unwrap();
    }

    fn cont1005_journal_fixture_receipts(
        directory: &Path,
        cert: &WsfrGenerationReservation999,
    ) -> (SignedWsfrTransition982, Vec<WsfrReceipt982>) {
        let issuer = SigningKey::from_bytes(&[63; 32]);
        let reader = SigningKey::from_bytes(&[134; 32]);
        let register = SignedWsfrTransition982::sign_with_reservation1008(
            source(),
            WsfrTransitionKind982::Register(crate::WsfrReader982 {
                intent_id: cert.grant_id,
                reader_key: cert.principal,
                generation: cert.generation,
            }),
            &reader,
            *cert,
        )
        .unwrap();
        let mut receipts = Vec::new();
        for (i, seed) in [135u8, 136u8].into_iter().enumerate() {
            let mut registry = crate::WitnessReaderRegistry982::open(
                directory.join(format!("witness-{i}")),
                SigningKey::from_bytes(&[seed; 32]),
            )
            .unwrap();
            registry
                .apply(
                    SignedWsfrTransition982::sign(source(), WsfrTransitionKind982::Open, &issuer)
                        .unwrap(),
                )
                .unwrap();
            receipts.push(registry.apply(register).unwrap());
        }
        (register, receipts)
    }

    #[test]
    fn cont1007_bounded_history_rejects_forks_gaps_and_replayed_challenge() {
        let signer = SigningKey::from_bytes(&[131; 32]);
        let reader = SigningKey::from_bytes(&[134; 32]);
        let enrollment = Sha256Digest([137; 32]);
        let roster = vec![
            SigningKey::from_bytes(&[135; 32])
                .verifying_key()
                .to_bytes(),
            SigningKey::from_bytes(&[136; 32])
                .verifying_key()
                .to_bytes(),
        ];
        let (stub, directory) = fixture("cont1007-history", signer.clone());
        drop(stub);
        let server = TcpWsfrGenerationAuthority999::from_listener_provisioned1000(
            TcpListener::bind("127.0.0.1:0").unwrap(),
            &directory,
            signer.clone(),
            vec![(enrollment, roster.clone())],
        )
        .unwrap();
        let client = TcpWsfrGenerationAuthorityClient999::new(
            server.local_addr().unwrap(),
            Duration::from_secs(10),
            signer.verifying_key().to_bytes(),
        )
        .unwrap();
        let worker = thread::spawn(move || {
            for _ in 0..(2 * 65 + 5) {
                let _ = server.serve_one();
            }
            server
        });
        let mut chain = Vec::new();
        let mut acks = Vec::new();
        let mut predecessor = [0; 32];
        for g in 1..=65_u64 {
            let cert = client
                .reserve999(
                    source(),
                    enrollment,
                    [g as u8; 32],
                    [(g + 70) as u8; 32],
                    g,
                    predecessor,
                    &reader,
                )
                .unwrap();
            let (register, receipts) = cont1005_journal_fixture_receipts(&directory, &cert);
            let done = client
                .finalize_cohort1000(&cert, &register, &receipts)
                .unwrap();
            predecessor = cert.head;
            chain.push(cert);
            acks.push(done);
        }
        assert!(
            client.historical_head1007(&chain[0], &reader).is_err(),
            "65-cert proof exceeds bound"
        );
        assert_eq!(
            client.active_evidence1008(&chain[0], &reader).unwrap(),
            (chain[64], Some(acks[0].clone()))
        );
        let active_proxy = TcpListener::bind("127.0.0.1:0").unwrap();
        let active_client = TcpWsfrGenerationAuthorityClient999::new(
            active_proxy.local_addr().unwrap(),
            Duration::from_secs(10),
            signer.verifying_key().to_bytes(),
        )
        .unwrap();
        let endpoint = client.endpoint;
        let active_worker = thread::spawn(move || {
            let (mut first, _) = active_proxy.accept().unwrap();
            let mut request = [0; 4 + CERT_BYTES + 32 + 64];
            first.read_exact(&mut request).unwrap();
            let mut upstream = TcpStream::connect(endpoint).unwrap();
            upstream.write_all(&request).unwrap();
            let mut reply = vec![0; 37 + CERT_BYTES + FINALIZED_BYTES + 64];
            upstream.read_exact(&mut reply).unwrap();
            first.write_all(&reply).unwrap();
            drop(first);
            let (mut second, _) = active_proxy.accept().unwrap();
            second.read_exact(&mut request).unwrap();
            second.write_all(&reply).unwrap();
        });
        assert_eq!(
            active_client
                .active_evidence1008(&chain[0], &reader)
                .unwrap()
                .0,
            chain[64]
        );
        assert!(
            active_client
                .active_evidence1008(&chain[0], &reader)
                .is_err()
        );
        active_worker.join().unwrap();
        let (head, done) = client.historical_head1007(&chain[1], &reader).unwrap();
        assert_eq!(head, chain[64]);
        assert_eq!(done, Some(acks[1].clone()));
        // Capture a genuine signed reply for one challenge; a second request
        // cannot consume it even when all chain signatures are valid.
        let proxy = TcpListener::bind("127.0.0.1:0").unwrap();
        let proxy_client = TcpWsfrGenerationAuthorityClient999::new(
            proxy.local_addr().unwrap(),
            Duration::from_secs(10),
            signer.verifying_key().to_bytes(),
        )
        .unwrap();
        let target = chain[63].clone();
        let endpoint = client.endpoint;
        let proxy_worker = thread::spawn(move || {
            let (mut first, _) = proxy.accept().unwrap();
            let mut request = [0; 4 + CERT_BYTES + 32 + 64];
            first.read_exact(&mut request).unwrap();
            let mut upstream = TcpStream::connect(endpoint).unwrap();
            upstream.write_all(&request).unwrap();
            let mut reply = vec![0; 38 + 2 * CERT_BYTES + FINALIZED_BYTES + 64];
            upstream.read_exact(&mut reply).unwrap();
            first.write_all(&reply).unwrap();
            drop(first);
            let (mut second, _) = proxy.accept().unwrap();
            second.read_exact(&mut request).unwrap();
            second.write_all(&reply).unwrap();
        });
        assert_eq!(
            proxy_client
                .historical_head1007(&target, &reader)
                .unwrap()
                .0,
            chain[64]
        );
        assert!(proxy_client.historical_head1007(&target, &reader).is_err());
        proxy_worker.join().unwrap();
        let server = worker.join().unwrap();
        // A separately signed alternative g64 with the same lane and grant ID
        // but different nonce is not a member of the current chain.
        let mut fork = chain[63].clone();
        fork.issue_nonce = [246; 32];
        let mut digest = DOMAIN.to_vec();
        digest.extend_from_slice(&source_bytes(fork.source));
        digest.extend_from_slice(&fork.enrollment.0);
        digest.extend_from_slice(&fork.principal);
        digest.extend_from_slice(&fork.grant_id);
        digest.extend_from_slice(&fork.issue_nonce);
        digest.extend_from_slice(&fork.generation.to_le_bytes());
        digest.extend_from_slice(&fork.predecessor_head);
        fork.head = sha256(&digest).0;
        fork.signature = signer.sign(&fork.unsigned()).to_bytes();
        fork.verify(signer.verifying_key().to_bytes()).unwrap();
        assert!(server.history_chain1007(&fork).is_err());
        let path = server.finalization_path1000(&chain[63]);
        let bytes = fs::read(&path).unwrap();
        fs::remove_file(&path).unwrap();
        assert!(server.history_chain1007(&chain[62]).is_err());
        assert_eq!(server.active_evidence1008(&chain[0]).unwrap().0, chain[64]);
        fs::write(&path, &bytes).unwrap();
        let mut corrupt = bytes;
        *corrupt.last_mut().unwrap() ^= 1;
        fs::write(&path, corrupt).unwrap();
        assert!(server.history_chain1007(&chain[62]).is_err());
        drop(server);
        fs::remove_dir_all(directory).unwrap();
        eprintln!(
            "CONT1007 history: 64-cert proof accepted, 65 denied; signed fork, missing/corrupt predecessor and replayed challenge denied"
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn cont1005_journal_sigkill_child() {
        let Some(dir) = std::env::var_os("CFMD_CONT1005_JOURNAL_DIRECTORY") else {
            return;
        };
        let dir = PathBuf::from(dir);
        let client = TcpWsfrGenerationAuthorityClient999::new(
            std::env::var("CFMD_CONT1005_JOURNAL_ADDRESS")
                .unwrap()
                .parse()
                .unwrap(),
            Duration::from_secs(3),
            SigningKey::from_bytes(&[131; 32])
                .verifying_key()
                .to_bytes(),
        )
        .unwrap();
        let reader = SigningKey::from_bytes(&[134; 32]);
        let journal = WsfrAdmissionJournal1005::prepare_or_reopen(
            &dir,
            source(),
            Sha256Digest([137; 32]),
            [138; 32],
            &reader,
            &client,
        )
        .unwrap();
        let cert = journal.reserve_exact1005(&reader, &client).unwrap();
        let (register, receipts) = cont1005_journal_fixture_receipts(&dir, &cert);
        journal
            .finalize_exact1005(&client, &cert, &register, &receipts)
            .unwrap();
        panic!("CONT1005 expected process SIGKILL not reached");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn cont1005_journal_sigkill_eight_publication_boundaries() {
        use std::os::unix::process::ExitStatusExt as _;
        let signer = SigningKey::from_bytes(&[131; 32]);
        let reader = SigningKey::from_bytes(&[134; 32]);
        let enrollment = Sha256Digest([137; 32]);
        let grant = [138; 32];
        let roster = vec![
            SigningKey::from_bytes(&[135; 32])
                .verifying_key()
                .to_bytes(),
            SigningKey::from_bytes(&[136; 32])
                .verifying_key()
                .to_bytes(),
        ];
        for name in ["request.wgj1", "finalize.wgt0"] {
            for step in ["write", "sync", "rename", "dirsync"] {
                let (stub, directory) = fixture(&format!("cont1005-{name}-{step}"), signer.clone());
                drop(stub);
                let slot = directory.join("client");
                fs::create_dir(&slot).unwrap();
                File::open(&directory).unwrap().sync_all().unwrap();
                let server = TcpWsfrGenerationAuthority999::from_listener_provisioned1000(
                    TcpListener::bind("127.0.0.1:0").unwrap(),
                    &directory,
                    signer.clone(),
                    vec![(enrollment, roster.clone())],
                )
                .unwrap();
                let address = server.local_addr().unwrap();
                let worker = thread::spawn(move || {
                    let count = if name == "request.wgj1" { 1 } else { 2 };
                    for _ in 0..count {
                        server.serve_one().unwrap();
                    }
                    server
                });
                let child = std::process::Command::new(std::env::current_exe().unwrap())
                    .args([
                        "--exact",
                        "wsfr_generation999::tests::cont1005_journal_sigkill_child",
                        "--nocapture",
                    ])
                    .env("CFMD_CONT1005_JOURNAL_DIRECTORY", &slot)
                    .env("CFMD_CONT1005_JOURNAL_ADDRESS", address.to_string())
                    .env("CFMD_CONT1005_JOURNAL_SIGKILL", format!("{name}-{step}"))
                    .output()
                    .unwrap();
                assert_eq!(
                    child.status.signal(),
                    Some(9),
                    "{name}-{step}: {}",
                    String::from_utf8_lossy(&child.stderr)
                );
                let server = worker.join().unwrap();
                let retained = read_bounded1005(&slot.join(name), MAX_FINALIZE_FRAME1005).unwrap();
                assert_eq!(retained.is_some(), step == "rename" || step == "dirsync");
                let committed = server
                    .read_record(source(), enrollment, reader.verifying_key().to_bytes())
                    .unwrap();
                assert_eq!(committed.is_some(), name == "finalize.wgt0");
                if let Some(cert) = &committed {
                    assert!(server.read_finalization1000(cert).unwrap().is_none());
                }
                let old_request =
                    read_bounded1005(&slot.join("request.wgj1"), JOURNAL_BYTES1005).unwrap();
                drop(server);
                let reopened = TcpWsfrGenerationAuthority999::from_listener_provisioned1000(
                    TcpListener::bind("127.0.0.1:0").unwrap(),
                    &directory,
                    signer.clone(),
                    vec![(enrollment, roster.clone())],
                )
                .unwrap();
                let client = TcpWsfrGenerationAuthorityClient999::new(
                    reopened.local_addr().unwrap(),
                    Duration::from_secs(3),
                    signer.verifying_key().to_bytes(),
                )
                .unwrap();
                let need_query = old_request.is_none();
                let worker = thread::spawn(move || {
                    for _ in 0..(2 + usize::from(need_query)) {
                        reopened.serve_one().unwrap();
                    }
                });
                let journal = WsfrAdmissionJournal1005::prepare_or_reopen(
                    &slot,
                    source(),
                    enrollment,
                    grant,
                    &reader,
                    &client,
                )
                .unwrap();
                let cert = journal.reserve_exact1005(&reader, &client).unwrap();
                assert_eq!(cert.generation, 1);
                if let Some(previous) = committed {
                    assert_eq!(cert, previous);
                }
                if let Some(old) = old_request {
                    assert_eq!(fs::read(slot.join("request.wgj1")).unwrap(), old);
                }
                let (register, receipts) = cont1005_journal_fixture_receipts(&slot, &cert);
                let finalized = journal
                    .finalize_exact1005(&client, &cert, &register, &receipts)
                    .unwrap();
                finalized
                    .verify(signer.verifying_key().to_bytes(), cert.head)
                    .unwrap();
                if let Some(old) = retained {
                    assert_eq!(fs::read(slot.join(name)).unwrap(), old);
                }
                worker.join().unwrap();
                drop(journal);
                fs::remove_dir_all(directory).unwrap();
            }
        }
    }
}
