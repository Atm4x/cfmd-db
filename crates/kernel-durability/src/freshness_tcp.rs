use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

use kernel_auth::{
    AuthorityDigest, FreshnessAuthorityState, FreshnessCut, KeyId, SignedFreshnessAuthority,
    VolatileFence, freshness_authority_record_digest, sign_freshness_authority,
    volatile_fence_nonce,
};

use crate::runtime::DurabilityError;
use crate::store::ExternalFreshnessAuthority;
use crate::wsfr982::{
    SignedWsfrTransition982, WitnessReaderRegistry982, WsfrReceipt982, WsfrTrustedIssuer983,
    decode_wsfr_operation982, decode_wsfr_receipt_for_operation1013, decode_wsfr_receipt982,
    encode_wsfr_operation982, encode_wsfr_receipt982,
};

const SOURCE_STATUS_MAGIC1026: &[u8; 4] = b"WSQ6";
const SOURCE_STATUS_DOMAIN1026: &[u8] = b"CFMD/WSFR/ANCHORED-SOURCE-STATUS/1026/V1\0";
const SOURCE_STATUS_SIGNED_LEN1026: usize = 4 + 72 + 32 + 32 + 32;
const SOURCE_STATUS_LEN1026: usize = SOURCE_STATUS_SIGNED_LEN1026 + 64;
const LIVE_MAGIC1007: &[u8; 4] = b"WGL8";
const LIVE_DOMAIN1007: &[u8] = b"CFMD/WSFR/LIVE-GRANT/1008/V1\0";
const LIVE_CERT_END1008: usize = 4 + crate::wsfr_generation999::CERT_BYTES;
const LIVE_OP_END1008: usize = LIVE_CERT_END1008 + crate::wsfr982::READER_OPERATION_BYTES1008;
const LIVE_NONCE_END1008: usize = LIVE_OP_END1008 + 32;
const LIVE_REQUEST_BYTES1007: usize = LIVE_NONCE_END1008 + 64;
const LIVE_RECEIPT_BYTES1007: usize = 245;

const MAGIC: [u8; 4] = *b"CFFA";
const VERSION: u16 = 2;
const OP_READ: u8 = 1;
const OP_COMPARE_SET: u8 = 2;
const OP_COMPARE_REBIND: u8 = 3;
const STATUS_NONE: u8 = 0;
const STATUS_RECORD: u8 = 1;
const STATUS_CAS_MISMATCH: u8 = 2;
const STATUS_REJECTED: u8 = 3;
const MAX_FRAME_LEN: usize = 1024;
const MAX_REQUEST_FRAME1008: usize = 2048;
const HEX: &[u8; 16] = b"0123456789abcdef";

#[derive(Debug, Clone)]
pub struct TcpExternalFreshnessAuthority {
    endpoint: SocketAddr,
    connect_timeout: Duration,
    io_timeout: Duration,
}

impl TcpExternalFreshnessAuthority {
    #[must_use]
    pub const fn new(
        endpoint: SocketAddr,
        connect_timeout: Duration,
        io_timeout: Duration,
    ) -> Self {
        Self {
            endpoint,
            connect_timeout,
            io_timeout,
        }
    }

    #[must_use]
    pub const fn endpoint976(&self) -> SocketAddr {
        self.endpoint
    }

    pub fn wsfr982_transition(
        &self,
        op: &SignedWsfrTransition982,
        pinned_witness_key: [u8; 32],
    ) -> Result<WsfrReceipt982, DurabilityError> {
        if !cfg!(test) && matches!(op.kind, crate::WsfrTransitionKind982::Register(_)) {
            return Err(protocol(
                "WSFR naked Register API retired: use cohort reservation transport",
            ));
        }
        let response = self.transact(&encode_wsfr_operation982(op))?;
        let receipt = decode_wsfr_receipt_for_operation1013(&response, pinned_witness_key, op)?;
        if receipt.source != op.source {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "WSFR response source identity differs from request",
            });
        }
        Ok(receipt)
    }

    pub fn wsfr982_transition_reserved1001(
        &self,
        op: &SignedWsfrTransition982,
        reservation: &crate::WsfrGenerationReservation999,
        authority_key: [u8; 32],
        enrollment: kernel_auth::Sha256Digest,
        pinned_witness_key: [u8; 32],
    ) -> Result<WsfrReceipt982, DurabilityError> {
        let reader = match op.kind {
            crate::WsfrTransitionKind982::Register(reader) => reader,
            _ => return Err(protocol("WSFR reservation transport requires Register")),
        };
        reservation.verify_for_grant999(
            op.source,
            enrollment,
            reader.reader_key,
            reader.intent_id,
            authority_key,
        )?;
        if reservation.generation != reader.generation
            || op.reservation1008.as_ref() != Some(reservation)
        {
            return Err(protocol(
                "WSFR reservation generation differs from signed operation",
            ));
        }
        op.verify()?;
        let mut request = b"WGC8".to_vec();
        request.extend_from_slice(&reservation.encode());
        request.extend_from_slice(&encode_wsfr_operation982(op));
        let response = self.transact(&request)?;
        let receipt = decode_wsfr_receipt_for_operation1013(&response, pinned_witness_key, op)?;
        Ok(receipt)
    }

    pub(crate) fn wsfr_source_status1026(
        &self,
        source: crate::WsfrSource982,
        enrollment: kernel_auth::Sha256Digest,
        issuer: &ed25519_dalek::SigningKey,
        generation_authority: [u8; 32],
        pinned_witness: [u8; 32],
    ) -> Result<WsfrReceipt982, DurabilityError> {
        use ed25519_dalek::Signer as _;
        if issuer.verifying_key().to_bytes() != source.issuer_key_bytes992() {
            return Err(protocol("WSFR source status issuer mismatch"));
        }
        let mut nonce = [0; 32];
        getrandom::fill(&mut nonce)
            .map_err(|_| protocol("WSFR source status nonce unavailable"))?;
        if nonce == [0; 32] {
            return Err(protocol("WSFR source status nonce invalid"));
        }
        let mut request = SOURCE_STATUS_MAGIC1026.to_vec();
        request.extend_from_slice(&source.lineage());
        request.extend_from_slice(&source.epoch().to_le_bytes());
        request.extend_from_slice(&source.issuer_key_bytes992());
        request.extend_from_slice(&enrollment.0);
        request.extend_from_slice(&generation_authority);
        request.extend_from_slice(&nonce);
        let mut message = SOURCE_STATUS_DOMAIN1026.to_vec();
        message.extend_from_slice(&request);
        request.extend_from_slice(&issuer.sign(&message).to_bytes());
        let reply = self.transact(&request)?;
        let receipt = decode_wsfr_receipt982(&reply, pinned_witness)?;
        if receipt.source != source || receipt.request_digest != kernel_auth::sha256(&request) {
            return Err(protocol("WSFR source status challenge mismatch"));
        }
        Ok(receipt)
    }

    pub(crate) fn wsfr_live_grant1007(
        &self,
        register: &SignedWsfrTransition982,
        current: &crate::WsfrGenerationReservation999,
        reader: &SigningKey,
        pinned_witness_key: [u8; 32],
    ) -> Result<WsfrReceipt982, DurabilityError> {
        use ed25519_dalek::Signer as _;
        register.verify()?;
        let mut nonce = [0; 32];
        getrandom::fill(&mut nonce).map_err(|_| protocol("WSFR live query entropy unavailable"))?;
        let mut request = live_request_unsigned1014(register, current, nonce);
        let mut signed = LIVE_DOMAIN1007.to_vec();
        signed.extend_from_slice(&request);
        request.extend_from_slice(&reader.sign(&signed).to_bytes());
        self.observe_signed_live_request1014(&request, register, pinned_witness_key)
    }

    fn observe_signed_live_request1014(
        &self,
        request: &[u8],
        register: &SignedWsfrTransition982,
        pinned_witness_key: [u8; 32],
    ) -> Result<WsfrReceipt982, DurabilityError> {
        let response = self.transact(request)?;
        if response.len() != LIVE_RECEIPT_BYTES1007 + 64 {
            return Err(protocol("WSFR live grant response length invalid"));
        }
        let (bytes, signature) = response.split_at(LIVE_RECEIPT_BYTES1007);
        let mut signed = LIVE_DOMAIN1007.to_vec();
        signed.extend_from_slice(request);
        signed.extend_from_slice(bytes);
        crate::wsfr_generation999::strict_verify(
            pinned_witness_key,
            &signed,
            signature.try_into().unwrap(),
        )?;
        let receipt = decode_wsfr_receipt_for_operation1013(bytes, pinned_witness_key, register)?;
        if receipt.phase != crate::WsfrPhase982::Open || receipt.live_intents == 0 {
            return Err(protocol("WSFR live grant response not open and live"));
        }
        Ok(receipt)
    }

    pub(crate) fn wsfr_release_with_admission1006(
        &self,
        release: &SignedWsfrTransition982,
        register: &SignedWsfrTransition982,
        admission: &WsfrReceipt982,
        pinned_witness_key: [u8; 32],
    ) -> Result<WsfrReceipt982, DurabilityError> {
        admission.verify_for_operation(pinned_witness_key, register)?;
        let mut request = b"WGR8".to_vec();
        request.extend_from_slice(&encode_wsfr_operation982(release));
        request.extend_from_slice(&encode_wsfr_operation982(register));
        request.extend_from_slice(&encode_wsfr_receipt982(admission));
        let response = self.transact(&request)?;
        let receipt =
            decode_wsfr_receipt_for_operation1013(&response, pinned_witness_key, release)?;
        Ok(receipt)
    }

    fn transact(&self, request: &[u8]) -> Result<Vec<u8>, DurabilityError> {
        let mut stream = TcpStream::connect_timeout(&self.endpoint, self.connect_timeout)?;
        stream.set_nodelay(true)?;
        stream.set_read_timeout(Some(self.io_timeout))?;
        stream.set_write_timeout(Some(self.io_timeout))?;
        let request_len = u32::try_from(request.len()).map_err(|_| DurabilityError::Protocol {
            offset: 0,
            reason: "freshness request exceeds wire limit",
        })?;
        stream.write_all(&request_len.to_be_bytes())?;
        stream.write_all(request)?;
        stream.flush()?;

        let mut len = [0_u8; 4];
        stream.read_exact(&mut len)?;
        let response_len =
            usize::try_from(u32::from_be_bytes(len)).map_err(|_| DurabilityError::Protocol {
                offset: 0,
                reason: "freshness response length is not representable",
            })?;
        if response_len > MAX_FRAME_LEN {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "freshness response exceeds wire limit",
            });
        }
        let mut response = vec![0_u8; response_len];
        stream.read_exact(&mut response)?;
        Ok(response)
    }
}

fn live_request_unsigned1014(
    register: &SignedWsfrTransition982,
    current: &crate::WsfrGenerationReservation999,
    nonce: [u8; 32],
) -> Vec<u8> {
    let mut request = LIVE_MAGIC1007.to_vec();
    request.extend_from_slice(&current.encode());
    request.extend_from_slice(&encode_wsfr_operation982(register));
    request.extend_from_slice(&nonce);
    request
}

/// Custodian-owned single-use challenge. The owner signs the exact request,
/// but the custodian chooses the nonce and contacts every pinned witness
/// itself. No reader private key is transferred to the custodian. Successful
/// observation is not a durable resource fence or publication authorization.
pub struct WsfrTargetLiveChallenge1014<'a> {
    request: Vec<u8>,
    register: SignedWsfrTransition982,
    principal: [u8; 32],
    witnesses: &'a [crate::WsfrWitness982<'a>],
}
impl<'a> WsfrTargetLiveChallenge1014<'a> {
    pub fn new(
        evidence: &crate::VerifiedWsfrTargetEvidence1014,
        current: &crate::WsfrGenerationReservation999,
        enrollment: &crate::ReceiverWitnessEnrollment980,
        witnesses: &'a [crate::WsfrWitness982<'a>],
    ) -> Result<Self, DurabilityError> {
        let target = evidence.reservation();
        current.verify(target.authority_key)?;
        if current.source != target.source
            || current.enrollment != target.enrollment
            || current.principal != target.principal
            || current.generation < target.generation
            || (current.generation == target.generation && current != target)
            || enrollment.commitment() != target.enrollment
        {
            return Err(protocol("WSFR custodian live challenge lane mismatch"));
        }
        crate::wsfr982::validate_witness_set982(witnesses, enrollment)?;
        let mut keys: Vec<_> = witnesses.iter().map(|w| w.pinned_signer).collect();
        keys.sort_unstable();
        if keys != evidence.witness_keys() {
            return Err(protocol("WSFR custodian live challenge roster mismatch"));
        }
        let mut nonce = [0; 32];
        getrandom::fill(&mut nonce).map_err(|_| protocol("WSFR custodian challenge entropy"))?;
        if nonce == [0; 32] {
            return Err(protocol("WSFR custodian challenge zero nonce"));
        }
        let register = evidence.register().clone();
        let request = live_request_unsigned1014(&register, current, nonce);
        Ok(Self {
            request,
            register,
            principal: target.principal,
            witnesses,
        })
    }
    pub fn signing_message(&self) -> Vec<u8> {
        let mut message = LIVE_DOMAIN1007.to_vec();
        message.extend_from_slice(&self.request);
        message
    }
    pub fn observe(mut self, signature: [u8; 64]) -> Result<(), DurabilityError> {
        crate::wsfr_generation999::strict_verify(
            self.principal,
            &self.signing_message(),
            signature,
        )?;
        self.request.extend_from_slice(&signature);
        for batch in self.witnesses.chunks(4) {
            std::thread::scope(|scope| {
                let request = &self.request;
                let register = &self.register;
                let workers: Vec<_> = batch
                    .iter()
                    .map(|w| {
                        scope.spawn(move || {
                            w.external.observe_signed_live_request1014(
                                request,
                                register,
                                w.pinned_signer,
                            )
                        })
                    })
                    .collect();
                let mut outcome = Ok(());
                for worker in workers {
                    let result = worker
                        .join()
                        .map_err(|_| protocol("WSFR custodian live worker panicked"))?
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
}

impl ExternalFreshnessAuthority for TcpExternalFreshnessAuthority {
    fn read_signed(
        &mut self,
        lineage_id: [u8; 32],
    ) -> Result<Option<SignedFreshnessAuthority>, DurabilityError> {
        let mut request = header(OP_READ);
        request.extend_from_slice(&lineage_id);
        let response = self.transact(&request)?;
        decode_response(&response)
    }

    fn compare_and_set_signed(
        &mut self,
        expected_record: Option<AuthorityDigest>,
        next: FreshnessAuthorityState,
    ) -> Result<SignedFreshnessAuthority, DurabilityError> {
        let mut request = header(OP_COMPARE_SET);
        push_optional_digest(&mut request, expected_record);
        encode_state(&mut request, next);
        let response = self.transact(&request)?;
        decode_response(&response)?.ok_or(DurabilityError::Protocol {
            offset: 0,
            reason: "freshness authority returned no record after compare-and-set",
        })
    }

    fn compare_and_rebind_signed(
        &mut self,
        source_lineage_id: [u8; 32],
        expected_source_record: AuthorityDigest,
        next: FreshnessAuthorityState,
    ) -> Result<SignedFreshnessAuthority, DurabilityError> {
        let mut request = header(OP_COMPARE_REBIND);
        request.extend_from_slice(&source_lineage_id);
        request.extend_from_slice(&expected_source_record.0);
        encode_state(&mut request, next);
        let response = self.transact(&request)?;
        decode_response(&response)?.ok_or(DurabilityError::Protocol {
            offset: 0,
            reason: "freshness authority returned no record after compare-and-rebind",
        })
    }
}

fn header(op: u8) -> Vec<u8> {
    let mut out = Vec::with_capacity(8);
    out.extend_from_slice(&MAGIC);
    out.extend_from_slice(&VERSION.to_be_bytes());
    out.push(op);
    out
}

fn decode_response(bytes: &[u8]) -> Result<Option<SignedFreshnessAuthority>, DurabilityError> {
    let mut cursor = Cursor::new(bytes);
    if cursor.take_array::<4>()? != MAGIC || cursor.take_u16()? != VERSION {
        return Err(protocol(
            "freshness authority returned incompatible wire header",
        ));
    }
    let status = cursor.take_u8()?;
    let result = match status {
        STATUS_NONE => None,
        STATUS_RECORD => Some(*decode_signed_authority(&mut cursor)?),
        STATUS_CAS_MISMATCH => {
            return Err(protocol(
                "freshness authority compare-and-set lost CAS race",
            ));
        }
        STATUS_REJECTED => return Err(protocol("freshness authority rejected request")),
        _ => return Err(protocol("freshness authority returned unknown status")),
    };
    if cursor.remaining() != 0 {
        return Err(protocol("freshness authority response has trailing bytes"));
    }
    Ok(result)
}

fn decode_request(bytes: &[u8]) -> Result<FreshnessWireRequest, DurabilityError> {
    let mut cursor = Cursor::new(bytes);
    if cursor.take_array::<4>()? != MAGIC || cursor.take_u16()? != VERSION {
        return Err(protocol("freshness request has incompatible wire header"));
    }
    let request = match cursor.take_u8()? {
        OP_READ => FreshnessWireRequest::Read {
            store_id: cursor.take_array::<32>()?,
        },
        OP_COMPARE_SET => FreshnessWireRequest::CompareAndSet {
            expected_record: cursor.take_optional_digest()?,
            next: decode_state(&mut cursor)?,
        },
        OP_COMPARE_REBIND => FreshnessWireRequest::CompareAndRebind {
            source_store_id: cursor.take_array::<32>()?,
            expected_source_record: AuthorityDigest(cursor.take_array::<32>()?),
            next: decode_state(&mut cursor)?,
        },
        _ => return Err(protocol("freshness request has unknown operation")),
    };
    if cursor.remaining() != 0 {
        return Err(protocol("freshness request has trailing bytes"));
    }
    Ok(request)
}

fn encode_response(response: FreshnessWireResponse) -> Vec<u8> {
    let mut out = Vec::with_capacity(256);
    out.extend_from_slice(&MAGIC);
    out.extend_from_slice(&VERSION.to_be_bytes());
    match response {
        FreshnessWireResponse::None => out.push(STATUS_NONE),
        FreshnessWireResponse::Record(record) => {
            out.push(STATUS_RECORD);
            encode_signed_authority(&mut out, &record);
        }
        FreshnessWireResponse::CasMismatch => out.push(STATUS_CAS_MISMATCH),
        FreshnessWireResponse::Rejected => out.push(STATUS_REJECTED),
    }
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FreshnessWireRequest {
    Read {
        store_id: [u8; 32],
    },
    CompareAndSet {
        expected_record: Option<AuthorityDigest>,
        next: FreshnessAuthorityState,
    },
    CompareAndRebind {
        source_store_id: [u8; 32],
        expected_source_record: AuthorityDigest,
        next: FreshnessAuthorityState,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum FreshnessWireResponse {
    None,
    Record(Box<SignedFreshnessAuthority>),
    CasMismatch,
    Rejected,
}

fn read_wire_frame(stream: &mut impl Read) -> Result<Vec<u8>, DurabilityError> {
    let mut len = [0_u8; 4];
    stream.read_exact(&mut len)?;
    let len = usize::try_from(u32::from_be_bytes(len))
        .map_err(|_| protocol("freshness wire frame length is not representable"))?;
    if len > MAX_REQUEST_FRAME1008 {
        return Err(protocol("freshness wire frame exceeds limit"));
    }
    let mut bytes = vec![0_u8; len];
    stream.read_exact(&mut bytes)?;
    Ok(bytes)
}

fn write_wire_frame(stream: &mut impl Write, bytes: &[u8]) -> Result<(), DurabilityError> {
    let len = u32::try_from(bytes.len())
        .map_err(|_| protocol("freshness wire frame exceeds length encoding"))?;
    stream.write_all(&len.to_be_bytes())?;
    stream.write_all(bytes)?;
    stream.flush()?;
    Ok(())
}

fn encode_signed_authority(out: &mut Vec<u8>, record: &SignedFreshnessAuthority) {
    encode_state(out, record.state);
    out.extend_from_slice(&record.signer.0);
    out.extend_from_slice(&record.signature);
}

fn decode_signed_authority(
    cursor: &mut Cursor<'_>,
) -> Result<Box<SignedFreshnessAuthority>, DurabilityError> {
    Ok(Box::new(SignedFreshnessAuthority {
        state: decode_state(cursor)?,
        signer: KeyId(cursor.take_array::<32>()?),
        signature: cursor.take_array::<64>()?,
    }))
}

fn encode_state(out: &mut Vec<u8>, state: FreshnessAuthorityState) {
    match state {
        FreshnessAuthorityState::DurableCut(cut) => {
            out.push(0);
            encode_cut(out, cut);
        }
        FreshnessAuthorityState::VolatileFence(fence) => {
            out.push(1);
            out.extend_from_slice(&fence.lineage_id);
            out.extend_from_slice(&fence.predecessor_record_digest.0);
            out.extend_from_slice(&fence.source_generation_digest.0);
            out.extend_from_slice(&fence.trust_root_epoch.to_be_bytes());
            out.extend_from_slice(&fence.deployment_policy_epoch.to_be_bytes());
            out.extend_from_slice(&fence.transition_nonce.0);
        }
    }
}

fn decode_state(cursor: &mut Cursor<'_>) -> Result<FreshnessAuthorityState, DurabilityError> {
    match cursor.take_u8()? {
        0 => Ok(FreshnessAuthorityState::DurableCut(decode_cut(cursor)?)),
        1 => Ok(FreshnessAuthorityState::VolatileFence(VolatileFence {
            lineage_id: cursor.take_array::<32>()?,
            predecessor_record_digest: AuthorityDigest(cursor.take_array::<32>()?),
            source_generation_digest: AuthorityDigest(cursor.take_array::<32>()?),
            trust_root_epoch: cursor.take_u64()?,
            deployment_policy_epoch: cursor.take_u64()?,
            transition_nonce: AuthorityDigest(cursor.take_array::<32>()?),
        })),
        _ => Err(protocol("freshness authority state tag is invalid")),
    }
}

fn encode_cut(out: &mut Vec<u8>, cut: FreshnessCut) {
    out.extend_from_slice(&cut.store_id);
    out.extend_from_slice(&cut.generation.to_be_bytes());
    push_optional_digest(out, cut.previous_generation);
    out.extend_from_slice(&cut.generation_digest.0);
    out.extend_from_slice(&cut.wal_lsn.to_be_bytes());
    out.extend_from_slice(&cut.wal_digest.0);
    out.extend_from_slice(&cut.trust_root_epoch.to_be_bytes());
    out.extend_from_slice(&cut.deployment_policy_epoch.to_be_bytes());
}

fn decode_cut(cursor: &mut Cursor<'_>) -> Result<FreshnessCut, DurabilityError> {
    Ok(FreshnessCut {
        store_id: cursor.take_array::<32>()?,
        generation: cursor.take_u64()?,
        previous_generation: cursor.take_optional_digest()?,
        generation_digest: AuthorityDigest(cursor.take_array::<32>()?),
        wal_lsn: cursor.take_u64()?,
        wal_digest: AuthorityDigest(cursor.take_array::<32>()?),
        trust_root_epoch: cursor.take_u64()?,
        deployment_policy_epoch: cursor.take_u64()?,
    })
}

fn push_optional_digest(out: &mut Vec<u8>, digest: Option<AuthorityDigest>) {
    match digest {
        Some(digest) => {
            out.push(1);
            out.extend_from_slice(&digest.0);
        }
        None => out.push(0),
    }
}

fn protocol(reason: &'static str) -> DurabilityError {
    DurabilityError::Protocol { offset: 0, reason }
}

struct Cursor<'a> {
    bytes: &'a [u8],
    offset: usize,
}

impl<'a> Cursor<'a> {
    const fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, offset: 0 }
    }

    fn remaining(&self) -> usize {
        self.bytes.len().saturating_sub(self.offset)
    }

    fn take_u8(&mut self) -> Result<u8, DurabilityError> {
        Ok(self.take_array::<1>()?[0])
    }

    fn take_u16(&mut self) -> Result<u16, DurabilityError> {
        Ok(u16::from_be_bytes(self.take_array::<2>()?))
    }

    fn take_u64(&mut self) -> Result<u64, DurabilityError> {
        Ok(u64::from_be_bytes(self.take_array::<8>()?))
    }

    fn take_optional_digest(&mut self) -> Result<Option<AuthorityDigest>, DurabilityError> {
        match self.take_u8()? {
            0 => Ok(None),
            1 => Ok(Some(AuthorityDigest(self.take_array::<32>()?))),
            _ => Err(protocol("freshness wire optional digest tag is invalid")),
        }
    }

    fn take_array<const N: usize>(&mut self) -> Result<[u8; N], DurabilityError> {
        let end = self
            .offset
            .checked_add(N)
            .ok_or_else(|| protocol("freshness wire offset overflow"))?;
        let slice = self
            .bytes
            .get(self.offset..end)
            .ok_or_else(|| protocol("freshness wire frame is truncated"))?;
        self.offset = end;
        let mut out = [0_u8; N];
        out.copy_from_slice(slice);
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cont974_source_qualified_external_floor_rejects_old_issuer_after_server_restart() {
        use crate::{
            ReplicaId, ReplicationBranchId, ReplicationClusterId, ReplicationPeerAuthPolicy,
            ReplicationPeerEvidence, ReplicationSourceIssue834, SignedReplicationPeerEvidence,
            advance_independent_source_floor974, replication_peer_evidence_signing_message,
            verify_independent_source_floor974,
        };
        use ed25519_dalek::Signer as _;
        use kernel_auth::{Sha256Digest, TrustRootSet, key_id};
        use kernel_types::RevisionId;

        let dir = std::env::temp_dir().join(format!(
            "cfmd-external-source-fence-974-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let source_key = ed25519_dalek::SigningKey::from_bytes(&[0x43; 32]);
        let anchor_key = ed25519_dalek::SigningKey::from_bytes(&[0x74; 32]);
        let source_trust =
            TrustRootSet::bootstrap(3, &[*source_key.verifying_key().as_bytes()]).unwrap();
        let anchor_trust =
            TrustRootSet::bootstrap(7, &[*anchor_key.verifying_key().as_bytes()]).unwrap();
        let signer = key_id(source_key.verifying_key().as_bytes());
        let policy = ReplicationPeerAuthPolicy {
            cluster: ReplicationClusterId([0xa3; 32]),
            trust_epoch: 3,
            peer_keys: [(ReplicaId::new(1), signer)].into_iter().collect(),
        };
        let issue = ReplicationSourceIssue834 {
            origin: ReplicaId::new(1),
            branch: ReplicationBranchId::new(97),
            membership_epoch: 3,
            source_generation: 9,
            checkpoint_revision: RevisionId::new(22),
            manifest_root: Sha256Digest([1; 32]),
            semantic_digest: Sha256Digest([2; 32]),
            physical_digest: Sha256Digest([3; 32]),
            retained_suffix_digest: Sha256Digest([4; 32]),
        };
        let sign = |issue| {
            let evidence = ReplicationPeerEvidence::SourceIssue(issue);
            let message = replication_peer_evidence_signing_message(
                policy.cluster,
                policy.trust_epoch,
                signer,
                &evidence,
            )
            .unwrap();
            SignedReplicationPeerEvidence {
                trust_epoch: policy.trust_epoch,
                signer,
                evidence,
                signature: source_key.sign(&message).to_bytes(),
            }
        };
        let original = sign(issue);
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let server =
            TcpExternalFreshnessAuthorityServer::from_listener(listener, &dir, anchor_key.clone())
                .unwrap();
        let worker = std::thread::spawn(move || {
            for _ in 0..10 {
                server.serve_one().unwrap();
            }
        });
        let connect = || {
            TcpExternalFreshnessAuthority::new(addr, Duration::from_secs(2), Duration::from_secs(2))
        };
        let mut external = connect();
        assert!(
            verify_independent_source_floor974(
                &mut external,
                &anchor_trust,
                &source_trust,
                &policy,
                &original,
            )
            .is_err()
        );
        assert!(
            advance_independent_source_floor974(
                &mut external,
                &anchor_trust,
                &source_trust,
                &policy,
                &original,
            )
            .unwrap()
        );
        verify_independent_source_floor974(
            &mut external,
            &anchor_trust,
            &source_trust,
            &policy,
            &original,
        )
        .unwrap();
        assert!(
            !advance_independent_source_floor974(
                &mut external,
                &anchor_trust,
                &source_trust,
                &policy,
                &original,
            )
            .unwrap()
        );
        let mut forged = original.clone();
        forged.signature[0] ^= 0x80;
        assert!(
            advance_independent_source_floor974(
                &mut external,
                &anchor_trust,
                &source_trust,
                &policy,
                &forged,
            )
            .is_err()
        );
        let mut next = issue;
        next.source_generation += 1;
        next.checkpoint_revision = RevisionId::new(23);
        next.manifest_root = Sha256Digest([5; 32]);
        let later = sign(next);
        assert!(
            advance_independent_source_floor974(
                &mut external,
                &anchor_trust,
                &source_trust,
                &policy,
                &later,
            )
            .unwrap()
        );
        assert!(
            verify_independent_source_floor974(
                &mut external,
                &anchor_trust,
                &source_trust,
                &policy,
                &original,
            )
            .is_err()
        );
        verify_independent_source_floor974(
            &mut external,
            &anchor_trust,
            &source_trust,
            &policy,
            &later,
        )
        .unwrap();
        assert!(
            advance_independent_source_floor974(
                &mut external,
                &anchor_trust,
                &source_trust,
                &policy,
                &original,
            )
            .is_err()
        );
        worker.join().unwrap();
        let second_listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let second_addr = second_listener.local_addr().unwrap();
        let restarted =
            TcpExternalFreshnessAuthorityServer::from_listener(second_listener, &dir, anchor_key)
                .unwrap();
        let restarted_worker = std::thread::spawn(move || {
            for _ in 0..2 {
                restarted.serve_one().unwrap();
            }
        });
        let mut after_restart = TcpExternalFreshnessAuthority::new(
            second_addr,
            Duration::from_secs(2),
            Duration::from_secs(2),
        );
        assert!(
            verify_independent_source_floor974(
                &mut after_restart,
                &anchor_trust,
                &source_trust,
                &policy,
                &original,
            )
            .is_err()
        );
        verify_independent_source_floor974(
            &mut after_restart,
            &anchor_trust,
            &source_trust,
            &policy,
            &later,
        )
        .unwrap();
        restarted_worker.join().unwrap();
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn wire_roundtrip_preserves_signed_cut() {
        let cut = FreshnessCut {
            store_id: [1; 32],
            generation: 7,
            previous_generation: Some(AuthorityDigest([2; 32])),
            generation_digest: AuthorityDigest([3; 32]),
            wal_lsn: 11,
            wal_digest: AuthorityDigest([4; 32]),
            trust_root_epoch: 5,
            deployment_policy_epoch: 6,
        };
        let record = SignedFreshnessAuthority {
            state: FreshnessAuthorityState::DurableCut(cut),
            signer: KeyId([7; 32]),
            signature: [8; 64],
        };
        let encoded = encode_response(FreshnessWireResponse::Record(Box::new(record.clone())));
        assert_eq!(decode_response(&encoded).unwrap(), Some(record));

        let mut request = header(OP_COMPARE_SET);
        push_optional_digest(&mut request, Some(AuthorityDigest([9; 32])));
        encode_state(&mut request, FreshnessAuthorityState::DurableCut(cut));
        assert_eq!(
            decode_request(&request).unwrap(),
            FreshnessWireRequest::CompareAndSet {
                expected_record: Some(AuthorityDigest([9; 32])),
                next: FreshnessAuthorityState::DurableCut(cut),
            }
        );
    }

    #[test]
    fn pending_rebind_transaction_is_completed_before_server_accepts_requests() {
        let dir = std::env::temp_dir().join(format!(
            "cfmd-freshness-rebind-recovery-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let signing = ed25519_dalek::SigningKey::from_bytes(&[0x41; 32]);
        let source_id = [0x11; 32];
        let target_id = [0x22; 32];
        let source = kernel_auth::sign_freshness_authority(
            &signing,
            FreshnessAuthorityState::DurableCut(FreshnessCut {
                store_id: source_id,
                generation: 7,
                previous_generation: None,
                generation_digest: AuthorityDigest([0x33; 32]),
                wal_lsn: 9,
                wal_digest: AuthorityDigest([0x44; 32]),
                trust_root_epoch: 5,
                deployment_policy_epoch: 6,
            }),
        );
        persist_record_bytes(&dir, &source).unwrap();
        let target = kernel_auth::sign_freshness_authority(
            &signing,
            FreshnessAuthorityState::DurableCut(FreshnessCut {
                store_id: target_id,
                generation: 1,
                previous_generation: Some(source.durable_cut().unwrap().generation_digest),
                generation_digest: AuthorityDigest([0x55; 32]),
                wal_lsn: 0,
                wal_digest: AuthorityDigest([0x66; 32]),
                trust_root_epoch: 5,
                deployment_policy_epoch: 6,
            }),
        );
        let txn = rebind_transaction_path(&dir, source_id, target_id);
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&source_id);
        bytes.extend_from_slice(&target_id);
        bytes.extend_from_slice(&encode_response(FreshnessWireResponse::Record(Box::new(
            target.clone(),
        ))));
        std::fs::write(&txn, bytes).unwrap();
        File::open(&txn).unwrap().sync_all().unwrap();
        recover_rebind_transactions(&dir).unwrap();
        assert!(!record_path(&dir, source_id).exists());
        assert!(!txn.exists());
        let recovered = decode_response(&std::fs::read(record_path(&dir, target_id)).unwrap())
            .unwrap()
            .unwrap();
        assert_eq!(recovered, target);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn oversized_state_record_is_rejected_before_decode() {
        let dir = std::env::temp_dir().join(format!(
            "cfmd-freshness-record-bound-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let server = TcpExternalFreshnessAuthorityServer::from_listener(
            listener,
            &dir,
            ed25519_dalek::SigningKey::from_bytes(&[0x5a; 32]),
        )
        .unwrap();
        let store_id = [0x33; 32];
        std::fs::write(record_path(&dir, store_id), vec![0_u8; MAX_FRAME_LEN + 1]).unwrap();
        assert!(matches!(
            server.read_record(store_id),
            Err(DurabilityError::Protocol {
                reason: "freshness authority state record exceeds hard limit",
                ..
            })
        ));
        drop(server);
        std::fs::remove_dir_all(dir).unwrap();
    }
}

use std::fs::{self, File, OpenOptions};
use std::net::TcpListener;
use std::path::{Path, PathBuf};

use ed25519_dalek::SigningKey;

#[derive(Debug)]
pub struct TcpExternalFreshnessAuthorityServer {
    listener: TcpListener,
    state_directory: PathBuf,
    signing_key: SigningKey,
    _state_lock: File,
    wsfr_anchor: Option<crate::TcpWsfrAnchorReadVerifier990>,
    wsfr_source_anchor: Option<crate::TcpWsfrSourceStateAnchorVerifier992>,
    wsfr_generation: Option<WsfrGenerationIngress1001>,
}

#[derive(Debug)]
struct WsfrGenerationIngress1001 {
    authority_key: [u8; 32],
    enrollments: std::collections::BTreeMap<crate::WsfrSource982, kernel_auth::Sha256Digest>,
}

impl TcpExternalFreshnessAuthorityServer {
    pub fn bind(
        endpoint: SocketAddr,
        state_directory: impl Into<PathBuf>,
        signing_key: SigningKey,
    ) -> Result<Self, DurabilityError> {
        let state_directory = state_directory.into();
        fs::create_dir_all(&state_directory)?;
        sync_directory(&state_directory)?;
        let state_lock = lock_state_directory(&state_directory)?;
        recover_rebind_transactions(&state_directory)?;
        let listener = TcpListener::bind(endpoint)?;
        Ok(Self {
            listener,
            state_directory,
            signing_key,
            _state_lock: state_lock,
            wsfr_anchor: None,
            wsfr_source_anchor: None,
            wsfr_generation: None,
        })
    }

    pub fn from_listener(
        listener: TcpListener,
        state_directory: impl Into<PathBuf>,
        signing_key: SigningKey,
    ) -> Result<Self, DurabilityError> {
        let state_directory = state_directory.into();
        fs::create_dir_all(&state_directory)?;
        sync_directory(&state_directory)?;
        let state_lock = lock_state_directory(&state_directory)?;
        recover_rebind_transactions(&state_directory)?;
        Ok(Self {
            listener,
            state_directory,
            signing_key,
            _state_lock: state_lock,
            wsfr_anchor: None,
            wsfr_source_anchor: None,
            wsfr_generation: None,
        })
    }

    /// Configured only from a pre-provisioned remote endpoint and pinned keys.
    /// Without this verifier, every CW97 request fails closed.
    pub fn with_wsfr_remote_anchor990(
        mut self,
        anchor: crate::TcpWsfrAnchorReadVerifier990,
    ) -> Result<Self, DurabilityError> {
        if anchor.pinned_witness_key() != self.signing_key.verifying_key().to_bytes() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "WSFR remote anchor pinned to another witness",
            });
        }
        let registry =
            WitnessReaderRegistry982::open(&self.state_directory, self.signing_key.clone())?;
        anchor.require_committed990(registry.issuer_trust_head989()?)?;
        self.wsfr_anchor = Some(anchor);
        Ok(self)
    }

    /// The separate authoritative WS82 state machine is mandatory for every
    /// CW97 transition. WI87-only WA89 never proves monotonic reader intents.
    pub fn with_wsfr_source_anchor992(
        mut self,
        anchor: crate::TcpWsfrSourceStateAnchorVerifier992,
    ) -> Result<Self, DurabilityError> {
        if anchor.pinned_witness_key() != self.signing_key.verifying_key().to_bytes() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "WSFR source anchor pinned to a different witness",
            });
        }
        self.wsfr_source_anchor = Some(anchor);
        Ok(self)
    }

    /// Administrator pins the generation authority and source enrollment roster.
    /// Reopening with a different pin or cohort fails closed. No network request can
    /// provision or change this roster.
    pub fn with_wsfr_generation_authority1001(
        mut self,
        authority_key: [u8; 32],
        entries: Vec<(crate::WsfrSource982, kernel_auth::Sha256Digest)>,
    ) -> Result<Self, DurabilityError> {
        let key = ed25519_dalek::VerifyingKey::from_bytes(&authority_key)
            .map_err(|_| protocol("WSFR generation authority public key invalid"))?;
        if key.is_weak() || entries.is_empty() || entries.len() > 256 {
            return Err(protocol("WSFR generation authority roster invalid"));
        }
        let mut roster = std::collections::BTreeMap::new();
        for (source, enrollment) in entries {
            if enrollment.0 == [0; 32]
                || source.lineage() == [0; 32]
                || source.epoch() == 0
                || roster.insert(source, enrollment).is_some()
            {
                return Err(protocol(
                    "WSFR generation source enrollment invalid or duplicate",
                ));
            }
        }
        let mut image = b"CFMD/WSFR/WITNESS-GENERATION-ROSTER/1001/V1\0".to_vec();
        image.extend_from_slice(&self.signing_key.verifying_key().to_bytes());
        image.extend_from_slice(&authority_key);
        for (source, enrollment) in &roster {
            image.extend_from_slice(&source.lineage());
            image.extend_from_slice(&source.epoch().to_le_bytes());
            image.extend_from_slice(&source.issuer_key_bytes992());
            image.extend_from_slice(&enrollment.0);
        }
        let path = self
            .state_directory
            .join(".cfmd-wsfr-generation-roster1001");
        match fs::read(&path) {
            Ok(existing) if existing == image => {}
            Ok(_) => {
                return Err(protocol(
                    "WSFR generation authority enrollment changed on existing witness",
                ));
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                let pending = path.with_extension("generation1001-prepared");
                match fs::read(&pending) {
                    Ok(prepared) if prepared == image => {
                        File::open(&pending)?.sync_all()?;
                    }
                    Ok(_) => {
                        return Err(protocol(
                            "WSFR generation roster interrupted provisioning diverged",
                        ));
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                        let mut file = OpenOptions::new()
                            .create_new(true)
                            .write(true)
                            .open(&pending)?;
                        file.write_all(&image)?;
                        file.sync_all()?;
                    }
                    Err(error) => return Err(error.into()),
                }
                fs::rename(pending, &path)?;
                File::open(&self.state_directory)?.sync_all()?;
            }
            Err(error) => return Err(error.into()),
        }
        self.wsfr_generation = Some(WsfrGenerationIngress1001 {
            authority_key,
            enrollments: roster,
        });
        Ok(self)
    }

    #[cfg(test)]
    pub(crate) fn attach_wsfr_test_remote_anchor990(self) -> Self {
        let witness_key = self.signing_key.verifying_key().to_bytes();
        let registry =
            WitnessReaderRegistry982::open(&self.state_directory, self.signing_key.clone())
                .unwrap();
        let head = registry.issuer_trust_head989().unwrap();
        drop(registry);
        let mut seed = [0_u8; 32];
        getrandom::fill(&mut seed).unwrap();
        let admin = SigningKey::from_bytes(&seed);
        getrandom::fill(&mut seed).unwrap();
        let responder = SigningKey::from_bytes(&seed);
        let mut name = String::from("cfmd-wsfr990-fixture-");
        for byte in &seed[..12] {
            use std::fmt::Write;
            write!(&mut name, "{byte:02x}").unwrap();
        }
        let directory = std::env::temp_dir().join(name);
        let authority =
            crate::WsfrMonotoneAnchor989::bootstrap_admin989(&directory, admin.clone(), head)
                .unwrap();
        drop(authority);
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let server = crate::TcpWsfrAnchorReadServer990::from_listener(
            listener,
            &directory,
            admin.verifying_key().to_bytes(),
            witness_key,
            responder.clone(),
        )
        .unwrap();
        let endpoint = server.local_addr().unwrap();
        std::thread::spawn(move || {
            loop {
                let _ = server.serve_one();
            }
        });
        let verifier = crate::TcpWsfrAnchorReadVerifier990::new(
            endpoint,
            std::time::Duration::from_secs(2),
            admin.verifying_key().to_bytes(),
            witness_key,
            responder.verifying_key().to_bytes(),
        )
        .unwrap();
        let source_directory = directory.with_extension("ws82-source-anchor");
        let source_listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let source_server = crate::TcpWsfrSourceStateAnchorServer992::from_listener(
            source_listener,
            source_directory,
            witness_key,
            responder.clone(),
        )
        .unwrap()
        .allow_unpinned_fixture1008();
        let source_endpoint = source_server.local_addr().unwrap();
        std::thread::spawn(move || {
            loop {
                let _ = source_server.serve_one();
            }
        });
        let source_verifier = crate::TcpWsfrSourceStateAnchorVerifier992::new(
            source_endpoint,
            std::time::Duration::from_secs(2),
            witness_key,
            responder.verifying_key().to_bytes(),
        )
        .unwrap();
        self.with_wsfr_remote_anchor990(verifier)
            .unwrap()
            .with_wsfr_source_anchor992(source_verifier)
            .unwrap()
    }

    /// Bootstrap is an explicit local witness-administrator operation. The verified
    /// issuer set is signed and fsynced before the authority accepts WSFR ingress.
    pub fn bootstrap_wsfr_trusted_issuers986(
        self,
        issuers: Vec<WsfrTrustedIssuer983>,
    ) -> Result<Self, DurabilityError> {
        self.advance_wsfr_trusted_issuers986(None, 1, &issuers, &[])?;
        Ok(self)
    }

    pub fn advance_wsfr_trusted_issuers986(
        &self,
        expected_epoch: Option<u64>,
        next_epoch: u64,
        additions: &[WsfrTrustedIssuer983],
        revocations: &[crate::wsfr982::WsfrSource982],
    ) -> Result<(), DurabilityError> {
        let mut registry =
            WitnessReaderRegistry982::open(&self.state_directory, self.signing_key.clone())?;
        registry.advance_issuer_trust986(expected_epoch, next_epoch, additions, revocations)
    }

    pub fn advance_wsfr_issuer_successor987(
        &self,
        expected_epoch: u64,
        next_epoch: u64,
        proof: &crate::wsfr982::WsfrAuthenticatedSuccessor987,
    ) -> Result<(), DurabilityError> {
        let mut registry =
            WitnessReaderRegistry982::open(&self.state_directory, self.signing_key.clone())?;
        registry.advance_issuer_successor987(expected_epoch, next_epoch, proof)
    }

    #[cfg(test)]
    pub(crate) fn bootstrap_wsfr_test_source986(
        self,
        source: crate::wsfr982::WsfrSource982,
    ) -> Self {
        self.bootstrap_wsfr_trusted_issuers986(vec![WsfrTrustedIssuer983::test_only(source)])
            .expect("durable test issuer enrollment")
            .attach_wsfr_test_remote_anchor990()
    }

    /// Administrative, explicitly invoked WS82 roll-forward from the pinned
    /// remote state authority. This never admits unanchored network writes.
    pub fn recover_wsfr_source993(
        &self,
        source: crate::WsfrSource982,
    ) -> Result<bool, DurabilityError> {
        let mut registry =
            WitnessReaderRegistry982::open(&self.state_directory, self.signing_key.clone())?;
        let trust_anchor = self.wsfr_anchor.as_ref().ok_or(DurabilityError::Protocol {
            offset: 0,
            reason: "WSFR WS82 recovery requires remote WA89 trust-head authority",
        })?;
        trust_anchor.require_committed990(registry.issuer_trust_head989()?)?;
        let source_anchor = self
            .wsfr_source_anchor
            .as_ref()
            .ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "WSFR WS82 recovery requires remote WS93 source-state authority",
            })?;
        let changed = registry.recover_anchored993(source, source_anchor)?;
        trust_anchor.require_committed990(registry.issuer_trust_head989()?)?;
        Ok(changed)
    }

    pub fn local_addr(&self) -> Result<SocketAddr, DurabilityError> {
        Ok(self.listener.local_addr()?)
    }

    pub fn serve_one(&self) -> Result<(), DurabilityError> {
        let (mut stream, _) = self.listener.accept()?;
        stream.set_nodelay(true)?;
        let request = read_wire_frame(&mut stream)?;
        if request.starts_with(SOURCE_STATUS_MAGIC1026) {
            if request.len() != SOURCE_STATUS_LEN1026 || request[140..172] == [0; 32] {
                return Err(protocol("WSFR source status query shape"));
            }
            let source = crate::WsfrSource982 {
                lineage: request[4..36].try_into().unwrap(),
                epoch: u64::from_le_bytes(request[36..44].try_into().unwrap()),
                issuer_key: request[44..76].try_into().unwrap(),
            };
            let enrollment = kernel_auth::Sha256Digest(request[76..108].try_into().unwrap());
            let pins = self.wsfr_generation.as_ref().ok_or(protocol(
                "WSFR source status requires pinned generation roster",
            ))?;
            if pins.enrollments.get(&source) != Some(&enrollment)
                || request[108..140] != pins.authority_key
            {
                return Err(protocol(
                    "WSFR source status enrollment or generation authority differs",
                ));
            }
            let mut message = SOURCE_STATUS_DOMAIN1026.to_vec();
            message.extend_from_slice(&request[..SOURCE_STATUS_SIGNED_LEN1026]);
            crate::wsfr_generation999::strict_verify(
                source.issuer_key_bytes992(),
                &message,
                request[SOURCE_STATUS_SIGNED_LEN1026..].try_into().unwrap(),
            )?;
            let registry =
                WitnessReaderRegistry982::open(&self.state_directory, self.signing_key.clone())?;
            let trust_anchor = self
                .wsfr_anchor
                .as_ref()
                .ok_or(protocol("WSFR source status requires WA89 anchor"))?;
            let source_anchor = self
                .wsfr_source_anchor
                .as_ref()
                .ok_or(protocol("WSFR source status requires WS93 anchor"))?;
            trust_anchor.require_committed990(registry.issuer_trust_head989()?)?;
            let receipt = registry.observe_anchored_source1026(
                source,
                kernel_auth::sha256(&request),
                source_anchor,
            )?;
            trust_anchor.require_committed990(registry.issuer_trust_head989()?)?;
            return write_wire_frame(&mut stream, &encode_wsfr_receipt982(&receipt));
        }
        if request.starts_with(LIVE_MAGIC1007) {
            use ed25519_dalek::Signer as _;
            if request.len() != LIVE_REQUEST_BYTES1007 {
                return Err(protocol("WSFR live grant query length invalid"));
            }
            let pins = self
                .wsfr_generation
                .as_ref()
                .ok_or(protocol("WSFR live grant requires pinned authority roster"))?;
            let current = crate::WsfrGenerationReservation999::decode(
                &request[4..LIVE_CERT_END1008],
                pins.authority_key,
            )?;
            let register = decode_wsfr_operation982(&request[LIVE_CERT_END1008..LIVE_OP_END1008])?;
            let reader = match register.kind {
                crate::WsfrTransitionKind982::Register(reader) => reader,
                _ => return Err(protocol("WSFR live grant requires signed Register")),
            };
            let enrollment = pins
                .enrollments
                .get(&register.source)
                .ok_or(protocol("WSFR live grant source not enrolled"))?;
            current.verify_for_grant999(
                register.source,
                *enrollment,
                reader.reader_key,
                current.grant_id,
                pins.authority_key,
            )?;
            let original = register.reservation1008.as_ref().ok_or(protocol(
                "WSFR live query missing exact original certificate",
            ))?;
            original.verify_for_grant999(
                register.source,
                *enrollment,
                reader.reader_key,
                reader.intent_id,
                pins.authority_key,
            )?;
            if request[LIVE_OP_END1008..LIVE_NONCE_END1008] == [0; 32] {
                return Err(protocol("WSFR live grant query nonce invalid"));
            }
            let mut signed = LIVE_DOMAIN1007.to_vec();
            signed.extend_from_slice(&request[..LIVE_NONCE_END1008]);
            crate::wsfr_generation999::strict_verify(
                reader.reader_key,
                &signed,
                request[LIVE_NONCE_END1008..].try_into().unwrap(),
            )?;
            let registry =
                WitnessReaderRegistry982::open(&self.state_directory, self.signing_key.clone())?;
            let anchor = self
                .wsfr_anchor
                .as_ref()
                .ok_or(protocol("WSFR live grant requires independent WA89 anchor"))?;
            anchor.require_committed990(registry.issuer_trust_head989()?)?;
            let source_anchor = self
                .wsfr_source_anchor
                .as_ref()
                .ok_or(protocol("WSFR live grant requires independent WS93 anchor"))?;
            let receipt = registry.require_live_grant1007(register, &current, source_anchor)?;
            anchor.require_committed990(registry.issuer_trust_head989()?)?;
            let mut reply = encode_wsfr_receipt982(&receipt).to_vec();
            let mut signed = LIVE_DOMAIN1007.to_vec();
            signed.extend_from_slice(&request);
            signed.extend_from_slice(&reply);
            reply.extend_from_slice(&self.signing_key.sign(&signed).to_bytes());
            return write_wire_frame(&mut stream, &reply);
        }
        if request.starts_with(b"CW08")
            || request.starts_with(b"WGC8")
            || request.starts_with(b"WGR8")
        {
            let mut release_proof = None;
            let (transition, reservation) = if request.starts_with(b"WGR8") {
                const OP_BYTES: usize = crate::wsfr982::READER_OPERATION_BYTES1008;
                const RECEIPT_BYTES: usize = 4 + 72 + 1 + 4 + 4 + 32 + 32 + 32 + 64;
                if request.len() != 4 + 2 * OP_BYTES + RECEIPT_BYTES {
                    return Err(protocol("WSFR WGR8 release envelope size invalid"));
                }
                let release = decode_wsfr_operation982(&request[4..4 + OP_BYTES])?;
                let register = decode_wsfr_operation982(&request[4 + OP_BYTES..4 + 2 * OP_BYTES])?;
                if !matches!(release.kind, crate::WsfrTransitionKind982::Release(_))
                    || !matches!(register.kind, crate::WsfrTransitionKind982::Register(_))
                {
                    return Err(protocol(
                        "WSFR WGR8 envelope requires signed Release and original Register",
                    ));
                }
                let admission = decode_wsfr_receipt982(
                    &request[4 + 2 * OP_BYTES..],
                    self.signing_key.verifying_key().to_bytes(),
                )?;
                release_proof = Some((register, admission));
                (release, None)
            } else if request.starts_with(b"WGC8") {
                const RESERVATION_BYTES: usize = crate::wsfr_generation999::CERT_BYTES;
                let expected = 4 + RESERVATION_BYTES + crate::wsfr982::READER_OPERATION_BYTES1008;
                if request.len() != expected {
                    return Err(protocol("WSFR WGC8 registration envelope size invalid"));
                }
                let pins = self.wsfr_generation.as_ref().ok_or(protocol(
                    "WSFR generation authority has no administrator-pinned roster",
                ))?;
                let reservation = crate::WsfrGenerationReservation999::decode(
                    &request[4..4 + RESERVATION_BYTES],
                    pins.authority_key,
                )?;
                let transition = decode_wsfr_operation982(&request[4 + RESERVATION_BYTES..])?;
                let reader = match transition.kind {
                    crate::WsfrTransitionKind982::Register(reader) => reader,
                    _ => return Err(protocol("WSFR WGC8 envelope only admits signed Register")),
                };
                let enrollment = pins.enrollments.get(&transition.source).ok_or(protocol(
                    "WSFR source has no independently provisioned generation enrollment",
                ))?;
                reservation.verify_for_grant999(
                    transition.source,
                    *enrollment,
                    reader.reader_key,
                    reader.intent_id,
                    pins.authority_key,
                )?;
                if reservation.generation != reader.generation
                    || transition.reservation1008.as_ref() != Some(&reservation)
                {
                    return Err(protocol(
                        "WSFR generation request differs from signed reservation",
                    ));
                }
                (transition, Some(reservation))
            } else {
                let transition = decode_wsfr_operation982(&request)?;
                if matches!(transition.kind, crate::WsfrTransitionKind982::Register(_)) {
                    // Historical in-crate fixtures use raw registration only under cfg(test).
                    // Compiled production builds have no such ingress path.
                    if !cfg!(test) || self.wsfr_generation.is_some() {
                        return Err(protocol(
                            "WSFR raw CW08 Register forbidden: signed authority reservation required",
                        ));
                    }
                }
                (transition, None)
            };
            if let crate::WsfrTransitionKind982::Register(reader)
            | crate::WsfrTransitionKind982::Release(reader) = transition.kind
            {
                match (&self.wsfr_generation, transition.reservation1008.as_ref()) {
                    (Some(pins), Some(cert)) => {
                        let enrollment = pins
                            .enrollments
                            .get(&transition.source)
                            .ok_or(protocol("WSFR reader transition source not enrolled"))?;
                        cert.verify_for_grant999(
                            transition.source,
                            *enrollment,
                            reader.reader_key,
                            reader.intent_id,
                            pins.authority_key,
                        )?;
                    }
                    (None, None) if cfg!(test) => {}
                    _ => {
                        return Err(protocol(
                            "WSFR reader transition requires administrator-pinned exact certificate",
                        ));
                    }
                }
            }
            let mut registry =
                WitnessReaderRegistry982::open(&self.state_directory, self.signing_key.clone())?;
            let anchor = self.wsfr_anchor.as_ref().ok_or(DurabilityError::Protocol {
                offset: 0, reason: "WSFR TCP admission requires an independently pinned remote trust-head authority",
            })?;
            anchor.require_committed990(registry.issuer_trust_head989()?)?;
            if !registry.admits_issuer986(transition.source)? {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "WSFR witness has no durable independently trusted issuer enrollment",
                });
            }
            let source_anchor = self.wsfr_source_anchor.as_ref().ok_or(
                DurabilityError::Protocol {
                    offset: 0,
                    reason: "WSFR TCP admission requires a pinned independent WS82 state anchor",
                },
            )?;
            let receipt = match release_proof {
                Some((register, admission)) => registry.release_with_admission1006(
                    transition,
                    register,
                    admission,
                    source_anchor,
                )?,
                None => registry.apply_anchored992(transition, source_anchor)?,
            };
            let _committed_reservation = reservation;
            anchor.require_committed990(registry.issuer_trust_head989()?)?;
            return write_wire_frame(&mut stream, &encode_wsfr_receipt982(&receipt));
        }
        let response = match decode_request(&request)? {
            FreshnessWireRequest::Read { store_id } => self
                .read_record(store_id)?
                .map_or(FreshnessWireResponse::None, |record| {
                    FreshnessWireResponse::Record(Box::new(record))
                }),
            FreshnessWireRequest::CompareAndSet {
                expected_record,
                next,
            } => self.compare_and_set(expected_record, next)?,
            FreshnessWireRequest::CompareAndRebind {
                source_store_id,
                expected_source_record,
                next,
            } => self.compare_and_rebind(source_store_id, expected_source_record, next)?,
        };
        write_wire_frame(&mut stream, &encode_response(response))
    }

    fn compare_and_set(
        &self,
        expected_record: Option<AuthorityDigest>,
        next: FreshnessAuthorityState,
    ) -> Result<FreshnessWireResponse, DurabilityError> {
        let lineage_id = next.lineage_id();
        let current = self.read_record(lineage_id)?;
        let observed = current.as_ref().map(freshness_authority_record_digest);
        if observed != expected_record {
            return Ok(FreshnessWireResponse::CasMismatch);
        }
        if let Some(current) = &current {
            if !valid_state_extension(current, next) {
                return Ok(FreshnessWireResponse::Rejected);
            }
        } else if !matches!(next, FreshnessAuthorityState::DurableCut(cut) if cut.previous_generation.is_none())
        {
            return Ok(FreshnessWireResponse::Rejected);
        }
        let signed = sign_freshness_authority(&self.signing_key, next);
        self.persist_record(&signed)?;
        Ok(FreshnessWireResponse::Record(Box::new(signed)))
    }

    fn compare_and_rebind(
        &self,
        source_store_id: [u8; 32],
        expected_source_record: AuthorityDigest,
        next: FreshnessAuthorityState,
    ) -> Result<FreshnessWireResponse, DurabilityError> {
        let FreshnessAuthorityState::DurableCut(next_cut) = next else {
            return Ok(FreshnessWireResponse::Rejected);
        };
        if source_store_id == next_cut.store_id || self.read_record(next_cut.store_id)?.is_some() {
            return Ok(FreshnessWireResponse::Rejected);
        }
        let source = self
            .read_record(source_store_id)?
            .ok_or_else(|| protocol("freshness rebind source record is missing"))?;
        if freshness_authority_record_digest(&source) != expected_source_record {
            return Ok(FreshnessWireResponse::CasMismatch);
        }
        let Some(source_cut) = source.durable_cut() else {
            return Ok(FreshnessWireResponse::Rejected);
        };
        if next_cut.previous_generation != Some(source_cut.generation_digest)
            || next_cut.trust_root_epoch < source_cut.trust_root_epoch
            || next_cut.deployment_policy_epoch < source_cut.deployment_policy_epoch
        {
            return Ok(FreshnessWireResponse::Rejected);
        }
        let signed = sign_freshness_authority(
            &self.signing_key,
            FreshnessAuthorityState::DurableCut(next_cut),
        );
        persist_rebind_transaction(&self.state_directory, source_store_id, &signed)?;
        Ok(FreshnessWireResponse::Record(Box::new(signed)))
    }

    fn read_record(
        &self,
        lineage_id: [u8; 32],
    ) -> Result<Option<SignedFreshnessAuthority>, DurabilityError> {
        let path = record_path(&self.state_directory, lineage_id);
        let file = match File::open(path) {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error.into()),
        };
        if file.metadata()?.len()
            > u64::try_from(MAX_FRAME_LEN).expect("freshness frame limit fits u64")
        {
            return Err(protocol(
                "freshness authority state record exceeds hard limit",
            ));
        }
        let mut bytes = Vec::new();
        bytes
            .try_reserve_exact(MAX_FRAME_LEN)
            .map_err(|_| DurabilityError::PayloadTooLarge)?;
        file.take(
            u64::try_from(MAX_FRAME_LEN + 1).expect("freshness frame limit plus sentinel fits u64"),
        )
        .read_to_end(&mut bytes)?;
        if bytes.len() > MAX_FRAME_LEN {
            return Err(protocol(
                "freshness authority state record exceeds hard limit",
            ));
        }
        let record = decode_response(&bytes)?
            .ok_or_else(|| protocol("freshness authority state record is empty"))?;
        if record.state.lineage_id() != lineage_id {
            return Err(protocol("freshness authority state record is corrupt"));
        }
        Ok(Some(record))
    }

    fn persist_record(&self, record: &SignedFreshnessAuthority) -> Result<(), DurabilityError> {
        persist_record_bytes(&self.state_directory, record)
    }
}

fn valid_state_extension(
    current: &SignedFreshnessAuthority,
    next: FreshnessAuthorityState,
) -> bool {
    let current_digest = freshness_authority_record_digest(current);
    match (current.state, next) {
        (
            FreshnessAuthorityState::DurableCut(current),
            FreshnessAuthorityState::DurableCut(next),
        ) => valid_cut_extension(current, next),
        (
            FreshnessAuthorityState::DurableCut(current),
            FreshnessAuthorityState::VolatileFence(next),
        ) => {
            next.lineage_id == current.store_id
                && next.predecessor_record_digest == current_digest
                && next.source_generation_digest == current.generation_digest
                && next.trust_root_epoch >= current.trust_root_epoch
                && next.deployment_policy_epoch >= current.deployment_policy_epoch
                && next.transition_nonce
                    == volatile_fence_nonce(current_digest, current.generation_digest)
        }
        (
            FreshnessAuthorityState::VolatileFence(current),
            FreshnessAuthorityState::DurableCut(next),
        ) => {
            next.store_id == current.lineage_id
                && next.previous_generation == Some(current.source_generation_digest)
                && next.trust_root_epoch >= current.trust_root_epoch
                && next.deployment_policy_epoch >= current.deployment_policy_epoch
        }
        (FreshnessAuthorityState::VolatileFence(_), FreshnessAuthorityState::VolatileFence(_)) => {
            false
        }
    }
}

fn valid_cut_extension(current: FreshnessCut, next: FreshnessCut) -> bool {
    if current.store_id != next.store_id
        || next.generation < current.generation
        || next.generation > current.generation.saturating_add(1)
        || next.trust_root_epoch < current.trust_root_epoch
        || next.deployment_policy_epoch < current.deployment_policy_epoch
    {
        return false;
    }
    if next.generation == current.generation {
        return next.previous_generation == current.previous_generation
            && next.generation_digest == current.generation_digest
            && next.wal_lsn >= current.wal_lsn
            && (next.wal_lsn != current.wal_lsn || next.wal_digest == current.wal_digest);
    }
    next.previous_generation == Some(current.generation_digest)
}

const REBIND_TXN_PREFIX: &str = ".cfmd-rebind-";

fn persist_rebind_transaction(
    directory: &Path,
    source_store_id: [u8; 32],
    target: &SignedFreshnessAuthority,
) -> Result<(), DurabilityError> {
    let txn = rebind_transaction_path(directory, source_store_id, target.state.lineage_id());
    let mut bytes = Vec::with_capacity(64 + 256);
    bytes.extend_from_slice(&source_store_id);
    bytes.extend_from_slice(&target.state.lineage_id());
    bytes.extend_from_slice(&encode_response(FreshnessWireResponse::Record(Box::new(
        target.clone(),
    ))));
    let _ = fs::remove_file(&txn);
    let mut file = OpenOptions::new().create_new(true).write(true).open(&txn)?;
    file.write_all(&bytes)?;
    file.sync_all()?;
    drop(file);
    sync_directory(directory)?;
    finish_rebind_transaction(directory, &txn, &bytes)
}

fn recover_rebind_transactions(directory: &Path) -> Result<(), DurabilityError> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if !name.starts_with(REBIND_TXN_PREFIX)
            || !Path::new(&name)
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("txn"))
        {
            continue;
        }
        let bytes = fs::read(entry.path())?;
        finish_rebind_transaction(directory, &entry.path(), &bytes)?;
    }
    Ok(())
}

fn finish_rebind_transaction(
    directory: &Path,
    txn: &Path,
    bytes: &[u8],
) -> Result<(), DurabilityError> {
    if bytes.len() < 64 {
        return Err(protocol("freshness rebind transaction is truncated"));
    }
    let mut source_store_id = [0_u8; 32];
    source_store_id.copy_from_slice(&bytes[..32]);
    let mut target_store_id = [0_u8; 32];
    target_store_id.copy_from_slice(&bytes[32..64]);
    let target = decode_response(&bytes[64..])?
        .ok_or_else(|| protocol("freshness rebind transaction has no target record"))?;
    if target.state.lineage_id() != target_store_id || source_store_id == target_store_id {
        return Err(protocol("freshness rebind transaction identity is corrupt"));
    }
    persist_record_bytes(directory, &target)?;
    match fs::remove_file(record_path(directory, source_store_id)) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error.into()),
    }
    sync_directory(directory)?;
    fs::remove_file(txn)?;
    sync_directory(directory)
}

fn persist_record_bytes(
    directory: &Path,
    record: &SignedFreshnessAuthority,
) -> Result<(), DurabilityError> {
    let path = record_path(directory, record.state.lineage_id());
    let pending = path.with_extension(format!("pending-{}", std::process::id()));
    let bytes = encode_response(FreshnessWireResponse::Record(Box::new(record.clone())));
    let _ = fs::remove_file(&pending);
    let mut file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&pending)?;
    file.write_all(&bytes)?;
    file.sync_all()?;
    drop(file);
    fs::rename(&pending, &path)?;
    sync_directory(directory)
}

fn rebind_transaction_path(
    directory: &Path,
    source_store_id: [u8; 32],
    target_store_id: [u8; 32],
) -> PathBuf {
    let mut name = String::from(REBIND_TXN_PREFIX);
    for byte in source_store_id.into_iter().chain(target_store_id) {
        name.push(char::from(HEX[usize::from(byte >> 4)]));
        name.push(char::from(HEX[usize::from(byte & 0x0f)]));
    }
    name.push_str(".txn");
    directory.join(name)
}

fn record_path(directory: &Path, store_id: [u8; 32]) -> PathBuf {
    let mut name = String::with_capacity(64 + ".freshness".len());
    for byte in store_id {
        name.push(char::from(HEX[usize::from(byte >> 4)]));
        name.push(char::from(HEX[usize::from(byte & 0x0f)]));
    }
    name.push_str(".freshness");
    directory.join(name)
}

fn lock_state_directory(directory: &Path) -> Result<File, DurabilityError> {
    let lock = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(directory.join(".cfmd-freshness.lock"))?;
    lock.lock()?;
    Ok(lock)
}

fn sync_directory(path: &Path) -> Result<(), DurabilityError> {
    File::open(path)?.sync_all()?;
    Ok(())
}
#[cfg(test)]
mod cont994_admin_recovery_tests {
    use super::*;
    use crate::{SignedWsfrTransition982, WsfrReader982, WsfrSource982, WsfrTransitionKind982};
    use std::net::TcpListener;
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    #[test]
    fn cont994_administrative_ws93_recovery_restores_reader_and_preserves_terminal_order() {
        let issuer = SigningKey::from_bytes(&[0xA1; 32]);
        let reader_key = SigningKey::from_bytes(&[0xA2; 32]);
        let witness = SigningKey::from_bytes(&[0xA3; 32]);
        let source = WsfrSource982 {
            lineage: [0xA4; 32],
            epoch: 7,
            issuer_key: issuer.verifying_key().to_bytes(),
        };
        let directory = std::env::temp_dir().join(format!(
            "cfmd-cont994-admin-recover-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
        ));
        let server = TcpExternalFreshnessAuthorityServer::from_listener(
            TcpListener::bind("127.0.0.1:0").unwrap(),
            &directory,
            witness.clone(),
        )
        .unwrap()
        .bootstrap_wsfr_test_source986(source);
        let address = server.local_addr().unwrap();
        let pinned = witness.verifying_key().to_bytes();
        let send = |operation: SignedWsfrTransition982, expected_ok: bool| {
            let client = TcpExternalFreshnessAuthority::new(
                address,
                Duration::from_secs(3),
                Duration::from_secs(3),
            );
            let worker = std::thread::spawn(move || client.wsfr982_transition(&operation, pinned));
            let server_result = server.serve_one();
            let client_result = worker.join().unwrap();
            assert_eq!(server_result.is_ok(), expected_ok);
            assert_eq!(client_result.is_ok(), expected_ok);
            client_result.ok()
        };
        let open =
            SignedWsfrTransition982::sign(source, WsfrTransitionKind982::Open, &issuer).unwrap();
        assert_eq!(send(open, true).unwrap().live_intents, 0);
        let mut state_name = String::new();
        for byte in source.lineage() {
            use std::fmt::Write as _;
            write!(state_name, "{byte:02x}").unwrap();
        }
        state_name.push_str(&format!("-{:016x}.wsfr982", source.epoch()));
        let local_path = directory.join(&state_name);
        let prior_open = fs::read(&local_path).unwrap();
        let reader = WsfrReader982 {
            intent_id: [0xA5; 32],
            reader_key: reader_key.verifying_key().to_bytes(),
            generation: 1,
        };
        assert_eq!(
            send(
                SignedWsfrTransition982::sign(
                    source,
                    WsfrTransitionKind982::Register(reader),
                    &reader_key,
                )
                .unwrap(),
                true
            )
            .unwrap()
            .live_intents,
            1
        );
        fs::write(&local_path, &prior_open).unwrap();
        File::open(&local_path).unwrap().sync_all().unwrap();
        File::open(&directory).unwrap().sync_all().unwrap();
        let before = WitnessReaderRegistry982::open(&directory, witness.clone()).unwrap();
        assert_eq!(before.observe(source).unwrap().unwrap().live_intents, 0);
        drop(before);
        assert!(server.recover_wsfr_source993(source).unwrap());
        assert!(!server.recover_wsfr_source993(source).unwrap());
        let after = WitnessReaderRegistry982::open(&directory, witness.clone()).unwrap();
        assert_eq!(after.observe(source).unwrap().unwrap().live_intents, 1);
        drop(after);
        assert!(
            server
                .recover_wsfr_source993(WsfrSource982 {
                    lineage: [0xA6; 32],
                    epoch: source.epoch(),
                    issuer_key: source.issuer_key_bytes992(),
                })
                .is_err()
        );
        send(
            SignedWsfrTransition982::sign(source, WsfrTransitionKind982::Freeze, &issuer).unwrap(),
            true,
        );
        send(
            SignedWsfrTransition982::sign(source, WsfrTransitionKind982::Retire, &issuer).unwrap(),
            false,
        );
        assert_eq!(
            send(
                SignedWsfrTransition982::sign(
                    source,
                    WsfrTransitionKind982::Release(reader),
                    &reader_key,
                )
                .unwrap(),
                true
            )
            .unwrap()
            .live_intents,
            0
        );
        send(
            SignedWsfrTransition982::sign(source, WsfrTransitionKind982::Freeze, &issuer).unwrap(),
            true,
        );
        send(
            SignedWsfrTransition982::sign(source, WsfrTransitionKind982::Retire, &issuer).unwrap(),
            true,
        );
        drop(server);
        fs::remove_dir_all(directory).unwrap();
    }
}

#[cfg(test)]
mod cont1001_generation_roster_tests {
    use super::*;
    use ed25519_dalek::SigningKey;

    #[test]
    fn cont1001_witness_generation_roster_cold_reopen_and_torn_prepare_fail_closed() {
        let root = std::env::temp_dir().join(format!(
            "cfmd-cont1001-roster-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
        ));
        let witness = SigningKey::from_bytes(&[31; 32]);
        let authority = SigningKey::from_bytes(&[32; 32]);
        let other = SigningKey::from_bytes(&[33; 32]);
        let source = crate::WsfrSource982 {
            lineage: [34; 32],
            epoch: 1,
            issuer_key: SigningKey::from_bytes(&[35; 32]).verifying_key().to_bytes(),
        };
        let enrollment = kernel_auth::Sha256Digest([36; 32]);
        let init = || {
            TcpExternalFreshnessAuthorityServer::from_listener(
                TcpListener::bind("127.0.0.1:0").unwrap(),
                &root,
                witness.clone(),
            )
            .unwrap()
        };
        let server = init()
            .with_wsfr_generation_authority1001(
                authority.verifying_key().to_bytes(),
                vec![(source, enrollment)],
            )
            .unwrap();
        drop(server);
        assert!(
            init()
                .with_wsfr_generation_authority1001(
                    authority.verifying_key().to_bytes(),
                    vec![(source, enrollment)],
                )
                .is_ok()
        );
        let committed = root.join(".cfmd-wsfr-generation-roster1001");
        let interrupted = committed.with_extension("generation1001-prepared");
        fs::rename(&committed, &interrupted).unwrap();
        assert!(
            init()
                .with_wsfr_generation_authority1001(
                    authority.verifying_key().to_bytes(),
                    vec![(source, enrollment)],
                )
                .is_ok(),
            "exact prepared roster must safely roll forward after power boundary"
        );
        assert!(committed.exists());
        assert!(
            init()
                .with_wsfr_generation_authority1001(
                    other.verifying_key().to_bytes(),
                    vec![(source, enrollment)],
                )
                .is_err()
        );
        assert!(
            init()
                .with_wsfr_generation_authority1001(
                    authority.verifying_key().to_bytes(),
                    vec![(source, kernel_auth::Sha256Digest([37; 32]))],
                )
                .is_err()
        );
        fs::write(
            root.join(".cfmd-wsfr-generation-roster1001"),
            b"torn-commit",
        )
        .unwrap();
        assert!(
            init()
                .with_wsfr_generation_authority1001(
                    authority.verifying_key().to_bytes(),
                    vec![(source, enrollment)],
                )
                .is_err()
        );
        fs::remove_dir_all(root).unwrap();
    }
}
