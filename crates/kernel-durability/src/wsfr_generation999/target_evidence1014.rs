//! Offline exact target evidence validation for an independently provisioned
//! custodian. Valid signatures prove historical admission and intent, not
//! present liveness or authority to publish or Release.
use super::*;

#[derive(Clone, Copy)]
pub(super) struct AdmissionCoordinate1014 {
    source: WsfrSource982,
    enrollment: Sha256Digest,
    principal: [u8; 32],
    grant: [u8; 32],
    nonce: [u8; 32],
    generation: u64,
    predecessor: [u8; 32],
    authority: [u8; 32],
}
impl From<&WsfrAdmissionJournal1005> for AdmissionCoordinate1014 {
    fn from(journal: &WsfrAdmissionJournal1005) -> Self {
        Self {
            source: journal.source,
            enrollment: journal.enrollment,
            principal: journal.principal,
            grant: journal.grant,
            nonce: journal.nonce,
            generation: journal.generation,
            predecessor: journal.predecessor,
            authority: journal.authority,
        }
    }
}

/// These are administrator-pinned values, not caller-supplied trust on the RPC.
#[derive(Clone, Debug)]
pub struct WsfrTargetEvidencePins1014 {
    pub source: WsfrSource982,
    pub enrollment: Sha256Digest,
    pub principal: [u8; 32],
    pub generation_authority: [u8; 32],
    pub witness_keys: Vec<[u8; 32]>,
}

/// Exact canonical files from the owner journal; no filesystem trust is inferred.
pub struct WsfrTargetEvidenceBytes1014<'a> {
    pub request: &'a [u8],
    pub finalized_cohort: &'a [u8],
    pub finalized_ack: &'a [u8],
    pub execution: &'a [u8],
    pub intent: &'a [u8],
}

/// Exact immutable journal material, captured while the journal slot is locked.
/// Historical proof only: independent fresh liveness and resource custody are
/// still required before publication.
pub struct OwnedWsfrTargetEvidence1019 {
    request: Vec<u8>,
    finalized_cohort: Vec<u8>,
    finalized_ack: Vec<u8>,
    execution: Vec<u8>,
    intent: Vec<u8>,
}
impl OwnedWsfrTargetEvidence1019 {
    pub fn as_bytes(&self) -> WsfrTargetEvidenceBytes1014<'_> {
        WsfrTargetEvidenceBytes1014 {
            request: &self.request,
            finalized_cohort: &self.finalized_cohort,
            finalized_ack: &self.finalized_ack,
            execution: &self.execution,
            intent: &self.intent,
        }
    }
}
impl WsfrAdmissionJournal1005 {
    pub(crate) fn target_material1019(
        &self,
        pins: &WsfrTargetEvidencePins1014,
        execution: [u8; 32],
    ) -> Result<OwnedWsfrTargetEvidence1019, DurabilityError> {
        if self.directory.join("completion.wxc1").try_exists()?
            || self.directory.join("release.cw98").try_exists()?
        {
            return Err(invalid("WSFR target material requires incomplete owner"));
        }
        self.target_recovery_material1020(pins, execution)
    }
    pub(crate) fn original_target_material1021(
        &self,
        pins: &WsfrTargetEvidencePins1014,
    ) -> Result<OwnedWsfrTargetEvidence1019, DurabilityError> {
        let execution =
            read_bounded1005(&self.directory.join("execution.wgx1"), 4 + 5 * 32 + 1 + 64)?
                .ok_or_else(|| invalid("WSFR recovery lacks original execution"))?;
        self.target_recovery_material1020(pins, sha256(&execution).0)
    }
    pub(crate) fn target_recovery_material1020(
        &self,
        pins: &WsfrTargetEvidencePins1014,
        execution: [u8; 32],
    ) -> Result<OwnedWsfrTargetEvidence1019, DurabilityError> {
        let read = |name: &str, max: usize| {
            read_bounded1005(&self.directory.join(name), max)?
                .ok_or_else(|| invalid("WSFR target material missing original file"))
        };
        let material = OwnedWsfrTargetEvidence1019 {
            request: read("request.wgj1", JOURNAL_BYTES1005)?,
            finalized_cohort: read("finalize.wgt0", MAX_FINALIZE_FRAME1005)?,
            finalized_ack: read("finalize.wgf0", FINALIZED_BYTES)?,
            execution: read("execution.wgx1", 4 + 5 * 32 + 1 + 64)?,
            intent: read("target.wxi3", 4 + 4 * 32 + 64)?,
        };
        let verified = VerifiedWsfrTargetEvidence1014::verify(pins, &material.as_bytes())?;
        if verified.execution_digest() != execution
            || verified.reservation().source != self.source
            || verified.reservation().principal != self.principal
            || verified.reservation().enrollment != self.enrollment
            || verified.reservation().grant_id != self.grant
        {
            return Err(invalid("WSFR target material differs from locked owner"));
        }
        Ok(material)
    }
}

impl AdmissionCoordinate1014 {
    fn decode_request(
        bytes: &[u8],
        pins: &WsfrTargetEvidencePins1014,
    ) -> Result<Self, DurabilityError> {
        if bytes.len() != JOURNAL_BYTES1005 || &bytes[..4] != b"WGJ2" {
            return Err(invalid("WSFR target evidence request shape"));
        }
        let source = source_from(&bytes[4..76])?;
        let result = Self {
            source,
            enrollment: Sha256Digest(bytes[76..108].try_into().unwrap()),
            principal: bytes[108..140].try_into().unwrap(),
            grant: bytes[140..172].try_into().unwrap(),
            authority: bytes[172..204].try_into().unwrap(),
            nonce: bytes[204..236].try_into().unwrap(),
            generation: u64::from_le_bytes(bytes[236..244].try_into().unwrap()),
            predecessor: bytes[244..276].try_into().unwrap(),
        };
        if result.source != pins.source
            || result.enrollment != pins.enrollment
            || result.principal != pins.principal
            || result.authority != pins.generation_authority
            || result.enrollment.0 == [0; 32]
            || result.grant == [0; 32]
            || result.nonce == [0; 32]
            || result.generation == 0
            || (result.generation == 1) != (result.predecessor == [0; 32])
        {
            return Err(invalid("WSFR target evidence request pin/CAS mismatch"));
        }
        let mut message = JOURNAL_DOMAIN1005.to_vec();
        message.extend_from_slice(&bytes[..276]);
        strict_verify(result.principal, &message, bytes[276..].try_into().unwrap())?;
        Ok(result)
    }
}

/// Shared decoder for the production journal and an independently pinned
/// custodian. No fresh-state observation is cached or performed here.
pub(super) fn decode_admission_frame1014(
    coordinate: AdmissionCoordinate1014,
    frame: &[u8],
    mut keys: Vec<[u8; 32]>,
) -> Result<
    (
        WsfrGenerationReservation999,
        SignedWsfrTransition982,
        Vec<WsfrReceipt982>,
    ),
    DurabilityError,
> {
    let offset = 4 + CERT_BYTES + OP_BYTES + 1;
    if !(2..=32).contains(&keys.len())
        || frame.len() != offset + keys.len() * RECEIPT_BYTES
        || &frame[..4] != FINALIZE_MAGIC
        || frame[offset - 1] as usize != keys.len()
    {
        return Err(invalid(
            "WSFR journal retained admission frame shape changed",
        ));
    }
    let reservation =
        WsfrGenerationReservation999::decode(&frame[4..4 + CERT_BYTES], coordinate.authority)?;
    if reservation.source != coordinate.source
        || reservation.enrollment != coordinate.enrollment
        || reservation.principal != coordinate.principal
        || reservation.grant_id != coordinate.grant
        || reservation.generation != coordinate.generation
        || reservation.issue_nonce != coordinate.nonce
        || reservation.predecessor_head != coordinate.predecessor
        || reservation.encode() != frame[4..4 + CERT_BYTES]
    {
        return Err(invalid(
            "WSFR journal original reservation differs from signed journal",
        ));
    }
    let op_bytes = &frame[4 + CERT_BYTES..offset - 1];
    let register = decode_wsfr_operation982(op_bytes)?;
    if !matches!(register.kind, WsfrTransitionKind982::Register(reader)
        if register.source == reservation.source && reader.reader_key == reservation.principal
            && reader.generation == reservation.generation && reader.intent_id == reservation.grant_id)
        || register.reservation1008.as_ref() != Some(&reservation)
        || encode_wsfr_operation982(&register) != op_bytes
    {
        return Err(invalid("WSFR journal retained Register binding invalid"));
    }
    let digest = sha256(op_bytes);
    keys.sort_unstable();
    if keys.windows(2).any(|pair| pair[0] == pair[1]) {
        return Err(invalid("WSFR journal duplicate witness signer"));
    }
    let mut receipts = Vec::with_capacity(keys.len());
    for (bytes, key) in frame[offset..].chunks_exact(RECEIPT_BYTES).zip(keys) {
        let receipt = decode_wsfr_receipt982(bytes, key)?;
        if receipt.phase != WsfrPhase982::Open
            || receipt.live_intents == 0
            || receipt.source != register.source
            || receipt.request_digest != digest
            || encode_wsfr_receipt982(&receipt) != bytes
        {
            return Err(invalid(
                "WSFR journal retained admission receipt binding invalid",
            ));
        }
        receipts.push(receipt);
    }
    Ok((reservation, register, receipts))
}

pub(super) fn decode_finalized_ack1014(
    reservation: &WsfrGenerationReservation999,
    frame: &[u8],
    ack: &[u8],
    authority: [u8; 32],
) -> Result<WsfrGenerationFinalization1000, DurabilityError> {
    let done = WsfrGenerationFinalization1000::decode(ack, authority, reservation.head)?;
    let mut commitment = FINALIZE_DOMAIN.to_vec();
    commitment.extend_from_slice(&frame[4..]);
    if done.receipt_commitment != sha256(&commitment).0 || done.encode() != ack {
        return Err(invalid(
            "WSFR finalization ACK does not bind retained cohort",
        ));
    }
    Ok(done)
}

/// Historical, offline validation result. It contains no read permit and cannot
/// mint a custodian observation. Independent live/namespace checks are separate.
pub struct VerifiedWsfrTargetEvidence1014 {
    reservation: WsfrGenerationReservation999,
    register: SignedWsfrTransition982,
    execution_digest: [u8; 32],
    context: [u8; 32],
    intent: TargetIntent1013,
    witness_keys: Vec<[u8; 32]>,
}
impl VerifiedWsfrTargetEvidence1014 {
    pub fn verify(
        pins: &WsfrTargetEvidencePins1014,
        bytes: &WsfrTargetEvidenceBytes1014<'_>,
    ) -> Result<Self, DurabilityError> {
        let coordinate = AdmissionCoordinate1014::decode_request(bytes.request, pins)?;
        let (reservation, register, _) = decode_admission_frame1014(
            coordinate,
            bytes.finalized_cohort,
            pins.witness_keys.clone(),
        )?;
        decode_finalized_ack1014(
            &reservation,
            bytes.finalized_cohort,
            bytes.finalized_ack,
            pins.generation_authority,
        )?;
        let (execution_digest, context, intent) =
            execution1011::verify_target_execution_evidence1014(
                bytes,
                &reservation,
                pins.principal,
            )?;
        Ok(Self {
            reservation,
            register,
            execution_digest,
            context,
            intent,
            witness_keys: {
                let mut keys = pins.witness_keys.clone();
                keys.sort_unstable();
                keys
            },
        })
    }
    pub fn reservation(&self) -> &WsfrGenerationReservation999 {
        &self.reservation
    }
    pub fn register(&self) -> &SignedWsfrTransition982 {
        &self.register
    }
    pub fn execution_digest(&self) -> [u8; 32] {
        self.execution_digest
    }
    pub fn context(&self) -> [u8; 32] {
        self.context
    }
    pub fn destination(&self) -> [u8; 32] {
        self.intent.destination
    }
    pub fn staging(&self) -> [u8; 32] {
        self.intent.staging
    }
    pub fn source_commitment(&self) -> [u8; 32] {
        self.intent.source
    }
    pub fn intent_commitment(&self) -> [u8; 32] {
        self.intent.commitment(self.execution_digest)
    }
    pub(crate) fn witness_keys(&self) -> &[[u8; 32]] {
        &self.witness_keys
    }
    pub(crate) fn target_intent(&self) -> TargetIntent1013 {
        self.intent
    }
}
