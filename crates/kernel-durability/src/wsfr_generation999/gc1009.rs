use super::*;
use crate::wsfr_state_anchor992::MAX_GC_OBSERVATION1009;
use crate::{TcpWsfrSourceStateAnchorVerifier992, WsfrWitness982};

pub(super) const GC_REQUEST1009: &[u8; 4] = b"WGZ9";
pub(super) const GC_ROSTER_SUFFIX: &[u8] = b"CFMD/WSFR/REQUIRED-GC-PINS/1009/V1\0";
const GC_REPLY: &[u8; 4] = b"WGY9";
const GC_PREPARE: &[u8; 4] = b"WGP9";
const GC_DOMAIN: &[u8] = b"CFMD/WSFR/HISTORICAL-PROOF-GC/1009/V1\0";
const PREPARE_DOMAIN: &[u8] = b"CFMD/WSFR/HISTORICAL-PROOF-GC-PREPARE/1009/V1\0";
const MAX_EVIDENCE: usize =
    FINALIZED_BYTES + MAX_FINALIZE_FRAME1005 - 4 + OP_BYTES + 32 * RECEIPT_BYTES;
const MAX_REQUEST: usize = 32 + MAX_EVIDENCE + 64;
const MAX_PREPARE: usize =
    4 + 2 * CERT_BYTES + 4 + MAX_EVIDENCE + 1 + 32 * (4 + MAX_GC_OBSERVATION1009) + 64;

pub(super) type GcAnchorPins1009 =
    BTreeMap<(WsfrSource982, [u8; 32]), Vec<TcpWsfrSourceStateAnchorVerifier992>>;

fn signed(domain: &[u8], bytes: &[u8]) -> Vec<u8> {
    let mut result = domain.to_vec();
    result.extend_from_slice(bytes);
    result
}

fn remove_if_present(path: &Path) -> Result<(), DurabilityError> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e.into()),
    }
}

fn boundary(_name: &str) {
    #[cfg(all(test, target_os = "linux"))]
    cont1002_sigkill_boundary(_name);
}

/// Canonical client evidence: WGF8, original WGT8 body, exact signed Release,
/// then the same ordered witness roster's signed Release receipts.
struct GcEvidence<'a> {
    bytes: &'a [u8],
    target: WsfrGenerationReservation999,
    finalization_end: usize,
}

impl<'a> GcEvidence<'a> {
    fn decode(
        server: &TcpWsfrGenerationAuthority999,
        bytes: &'a [u8],
    ) -> Result<Self, DurabilityError> {
        let count_at = FINALIZED_BYTES + CERT_BYTES + OP_BYTES;
        if bytes.len() <= count_at || bytes.len() > MAX_EVIDENCE {
            return Err(invalid("WSFR GC evidence length invalid"));
        }
        let target = WsfrGenerationReservation999::decode(
            &bytes[FINALIZED_BYTES..FINALIZED_BYTES + CERT_BYTES],
            server.signer.verifying_key().to_bytes(),
        )?;
        let roster = server
            .cohort_pins1000
            .get(&target.enrollment.0)
            .ok_or_else(|| invalid("WSFR GC requires exact pinned cohort"))?;
        let count = bytes[count_at] as usize;
        let finalization_end = count_at + 1 + count * RECEIPT_BYTES;
        if count != roster.len()
            || bytes.len() != finalization_end + OP_BYTES + count * RECEIPT_BYTES
        {
            return Err(invalid("WSFR GC evidence cohort length invalid"));
        }
        server.verify_finalization_bytes1007(&target, &bytes[..finalization_end])?;
        let release =
            decode_wsfr_operation982(&bytes[finalization_end..finalization_end + OP_BYTES])?;
        release.verify()?;
        let register = decode_wsfr_operation982(&bytes[FINALIZED_BYTES + CERT_BYTES..count_at])?;
        if !matches!((release.kind, register.kind), (WsfrTransitionKind982::Release(a), WsfrTransitionKind982::Register(b)) if a == b)
            || release.source != target.source
            || release.reservation1008 != Some(target)
        {
            return Err(invalid("WSFR GC Release not exact admitted certificate"));
        }
        for (receipt, key) in bytes[finalization_end + OP_BYTES..]
            .chunks_exact(RECEIPT_BYTES)
            .zip(roster)
        {
            decode_wsfr_receipt982(receipt, *key)?.verify_for_operation(*key, &release)?;
        }
        Ok(Self {
            bytes,
            target,
            finalization_end,
        })
    }

    fn finalization(&self) -> &[u8] {
        &self.bytes[..self.finalization_end]
    }
}

impl TcpWsfrGenerationAuthority999 {
    /// Bootstrap independent source/witness/responder bindings before any lane
    /// exists. Endpoint addresses may change at restart, key identities may not.
    pub fn with_gc_anchors1009(
        mut self,
        entries: Vec<(
            WsfrSource982,
            Sha256Digest,
            Vec<TcpWsfrSourceStateAnchorVerifier992>,
        )>,
    ) -> Result<Self, DurabilityError> {
        if !self.require_finalization1000 || entries.is_empty() || entries.len() > 256 {
            return Err(invalid(
                "WSFR GC requires strict provisioned authority and sources",
            ));
        }
        let authority = self.signer.verifying_key().to_bytes();
        let mut pins = BTreeMap::new();
        for (source, enrollment, mut anchors) in entries {
            let roster = self
                .cohort_pins1000
                .get(&enrollment.0)
                .ok_or_else(|| invalid("WSFR GC unknown enrollment"))?;
            anchors.sort_unstable_by_key(|anchor| anchor.pinned_witness_key());
            let mut responders = std::collections::BTreeSet::new();
            if source.lineage() == [0; 32]
                || source.epoch() == 0
                || source.issuer_key_bytes992() == [0; 32]
                || anchors.len() != roster.len()
                || anchors.iter().zip(roster).any(|(anchor, witness)| {
                    let responder = anchor.pinned_responder1009();
                    anchor.pinned_witness_key() != *witness
                        || *witness == authority
                        || responder == authority
                        || responder == source.issuer_key_bytes992()
                        || roster.contains(&responder)
                        || !responders.insert(responder)
                })
                || pins.insert((source, enrollment.0), anchors).is_some()
            {
                return Err(invalid("WSFR GC independent anchor roster invalid"));
            }
        }
        let mut canonical = b"CFMD/WSFR/GC-ANCHOR-PINS/1009/V1\0".to_vec();
        canonical.extend_from_slice(&authority);
        canonical.extend_from_slice(&(pins.len() as u32).to_le_bytes());
        for ((source, enrollment), anchors) in &pins {
            canonical.extend_from_slice(&source_bytes(*source));
            canonical.extend_from_slice(enrollment);
            canonical.push(anchors.len() as u8);
            for anchor in anchors {
                canonical.extend_from_slice(&anchor.pinned_witness_key());
                canonical.extend_from_slice(&anchor.pinned_responder1009());
            }
        }
        let commitment = sha256(&canonical).0;
        match self.gc_pin_commitment1009 {
            Some(existing) if existing == commitment => {}
            Some(_) => return Err(invalid("WSFR GC independent immutable pins changed")),
            None => {
                for entry in fs::read_dir(&self.directory)? {
                    if entry?
                        .file_name()
                        .to_string_lossy()
                        .starts_with(".cfmd-generation999-")
                    {
                        return Err(invalid(
                            "WSFR GC cannot bootstrap missing pins above existing lanes",
                        ));
                    }
                }
                // Commit the required mode and exact anchor mapping in the
                // existing immutable roster itself. No second pin file can be
                // lost independently to silently disable the live guard.
                let path = self.directory.join(".cfmd-generation1000-immutable-roster");
                let pending = path.with_extension("gc1009-pending");
                let mut roster = Self::roster_image1009(authority, &self.cohort_pins1000);
                roster.extend_from_slice(GC_ROSTER_SUFFIX);
                roster.extend_from_slice(&commitment);
                remove_if_present(&pending)?;
                let mut f = OpenOptions::new()
                    .create_new(true)
                    .write(true)
                    .open(&pending)?;
                f.write_all(&roster)?;
                f.sync_all()?;
                drop(f);
                fs::rename(pending, path)?;
                self.gc_pin_commitment1009 = Some(commitment);
            }
        }
        File::open(&self.directory)?.sync_all()?;
        self.gc_anchors1009 = pins;
        Ok(self)
    }

    pub(super) fn require_gc_source1009(
        &self,
        source: WsfrSource982,
        enrollment: Sha256Digest,
    ) -> Result<(), DurabilityError> {
        if self.gc_pin_commitment1009.is_some()
            && !self.gc_anchors1009.contains_key(&(source, enrollment.0))
        {
            return Err(invalid(
                "WSFR GC-enabled authority source not independently provisioned",
            ));
        }
        Ok(())
    }

    pub(super) fn require_gc_finalization_live1009(
        &self,
        cert: &WsfrGenerationReservation999,
    ) -> Result<(), DurabilityError> {
        self.require_gc_source1009(cert.source, cert.enrollment)?;
        if let Some(anchors) = self.gc_anchors1009.get(&(cert.source, cert.enrollment.0)) {
            for anchor in anchors {
                anchor.observe_authority_live1009(cert, &self.signer)?;
            }
        }
        Ok(())
    }

    fn gc_current(
        &self,
        evidence: &GcEvidence<'_>,
    ) -> Result<WsfrGenerationReservation999, DurabilityError> {
        let target = &evidence.target;
        let current = self
            .read_record(target.source, target.enrollment, target.principal)?
            .ok_or_else(|| invalid("WSFR GC current authority lane missing"))?;
        if !same_lane1007(target, &current)
            || target.generation >= current.generation
            || self.read_finalization1000(&current)?.is_none()
        {
            return Err(invalid(
                "WSFR GC retains current and pending authority evidence",
            ));
        }
        if let Some(old) = read_bounded1005(
            &self.finalization_path1000(target),
            FINALIZED_BYTES + MAX_FINALIZE_FRAME1005 - 4,
        )? {
            if old != evidence.finalization() {
                return Err(invalid("WSFR GC exact retained finalization differs"));
            }
        }
        Ok(current)
    }

    fn verify_prepare(
        &self,
        prepare: &[u8],
        evidence: &GcEvidence<'_>,
        anchors: &[TcpWsfrSourceStateAnchorVerifier992],
    ) -> Result<WsfrGenerationReservation999, DurabilityError> {
        let offset = 4 + 2 * CERT_BYTES;
        if prepare.len() < offset + 4 + 1 + 64
            || prepare.len() > MAX_PREPARE
            || &prepare[..4] != GC_PREPARE
        {
            return Err(invalid("WSFR GC prepare format invalid"));
        }
        let (body, signature) = prepare.split_at(prepare.len() - 64);
        let authority = self.signer.verifying_key().to_bytes();
        strict_verify(
            authority,
            &signed(PREPARE_DOMAIN, body),
            signature.try_into().unwrap(),
        )?;
        if body[4..4 + CERT_BYTES] != evidence.target.encode() {
            return Err(invalid("WSFR GC another target has outstanding prepare"));
        }
        let current =
            WsfrGenerationReservation999::decode(&body[4 + CERT_BYTES..offset], authority)?;
        let len = u32::from_le_bytes(body[offset..offset + 4].try_into().unwrap()) as usize;
        let mut rest = body
            .get(offset + 4..)
            .ok_or_else(|| invalid("WSFR GC prepare evidence truncated"))?;
        if len != evidence.bytes.len() || rest.len() <= len || &rest[..len] != evidence.bytes {
            return Err(invalid("WSFR GC prepared evidence differs"));
        }
        rest = &rest[len..];
        if rest[0] as usize != anchors.len() {
            return Err(invalid("WSFR GC prepared cohort differs"));
        }
        rest = &rest[1..];
        for anchor in anchors {
            if rest.len() < 4 {
                return Err(invalid("WSFR GC prepared observation truncated"));
            }
            let n = u32::from_le_bytes(rest[..4].try_into().unwrap()) as usize;
            rest = &rest[4..];
            if !(36..=MAX_GC_OBSERVATION1009).contains(&n) || rest.len() < n {
                return Err(invalid("WSFR GC prepared observation length invalid"));
            }
            let proof = &rest[..n];
            rest = &rest[n..];
            anchor.verify_gc_observation1009(
                proof,
                &evidence.target,
                &current,
                authority,
                proof[4..36].try_into().unwrap(),
            )?;
        }
        if !rest.is_empty() {
            return Err(invalid("WSFR GC prepare trailing bytes"));
        }
        Ok(current)
    }

    fn collect_gc(&self, evidence: &GcEvidence<'_>) -> Result<(), DurabilityError> {
        let target = &evidence.target;
        let anchors = self
            .gc_anchors1009
            .get(&(target.source, target.enrollment.0))
            .ok_or_else(|| invalid("WSFR GC requires immutable independent source anchors"))?;
        let current = self.gc_current(evidence)?;
        let prepare_path = self
            .path(target.source, target.enrollment, target.principal)
            .with_extension("gc1009");
        let pending_path = prepare_path.with_extension("gc1009-pending");
        if let Some(old) = read_bounded1005(&prepare_path, MAX_PREPARE)? {
            let prepared_current = self.verify_prepare(&old, evidence, anchors)?;
            if prepared_current.generation > current.generation
                || (prepared_current.generation == current.generation
                    && prepared_current != current)
            {
                return Err(invalid("WSFR GC authority rollback behind durable prepare"));
            }
        }
        // Always obtain a fresh challenge from every anchor, even on lost-ACK retry.
        let mut prepare = GC_PREPARE.to_vec();
        prepare.extend_from_slice(&target.encode());
        prepare.extend_from_slice(&current.encode());
        prepare.extend_from_slice(&(evidence.bytes.len() as u32).to_le_bytes());
        prepare.extend_from_slice(evidence.bytes);
        prepare.push(anchors.len() as u8);
        for anchor in anchors {
            let proof = anchor.observe_gc_absence1009(target, &current, &self.signer)?;
            prepare.extend_from_slice(&(proof.len() as u32).to_le_bytes());
            prepare.extend_from_slice(&proof);
        }
        prepare.extend_from_slice(
            &self
                .signer
                .sign(&signed(PREPARE_DOMAIN, &prepare))
                .to_bytes(),
        );
        remove_if_present(&pending_path)?;
        let mut pending = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&pending_path)?;
        pending.write_all(&prepare)?;
        boundary("gc-prepare-write");
        pending.sync_all()?;
        boundary("gc-prepare-sync");
        drop(pending);
        fs::rename(&pending_path, &prepare_path)?;
        boundary("gc-prepare-rename");
        File::open(&self.directory)?.sync_all()?;
        boundary("gc-prepare-dirsync");
        // Re-verify durable exact bytes; signed absence is monotone on the
        // independently anchored chain. The locked, serial authority cannot
        // issue another generation between observation and unlink.
        let persisted = read_bounded1005(&prepare_path, MAX_PREPARE)?
            .ok_or_else(|| invalid("WSFR GC prepare disappeared"))?;
        if persisted != prepare
            || self.verify_prepare(&persisted, evidence, anchors)? != current
            || self.gc_current(evidence)? != current
        {
            return Err(invalid("WSFR GC prepare or authority head changed"));
        }
        remove_if_present(&self.finalization_path1000(target))?;
        boundary("gc-unlink");
        File::open(&self.directory)?.sync_all()?;
        boundary("gc-unlink-dirsync");
        fs::remove_file(&prepare_path)?;
        boundary("gc-cleanup");
        File::open(&self.directory)?.sync_all()?;
        boundary("gc-cleanup-dirsync");
        Ok(())
    }

    pub(super) fn serve_gc1009(&self, stream: &mut TcpStream) -> Result<(), DurabilityError> {
        let mut len = [0; 4];
        stream.read_exact(&mut len)?;
        let len = u32::from_le_bytes(len) as usize;
        if !(32 + 64..=MAX_REQUEST).contains(&len) {
            return Err(invalid("WSFR GC request length invalid"));
        }
        let mut body = vec![0; len];
        stream.read_exact(&mut body)?;
        if body[..32] == [0; 32] {
            return Err(invalid("WSFR GC request nonce invalid"));
        }
        let evidence = GcEvidence::decode(self, &body[32..len - 64])?;
        let mut request = GC_REQUEST1009.to_vec();
        request.extend_from_slice(&body[..len - 64]);
        strict_verify(
            evidence.target.principal,
            &signed(GC_DOMAIN, &request),
            body[len - 64..].try_into().unwrap(),
        )?;
        request.extend_from_slice(&body[len - 64..]);
        self.collect_gc(&evidence)?;
        let mut reply = GC_REPLY.to_vec();
        reply.extend_from_slice(&sha256(&request).0);
        reply.extend_from_slice(&self.signer.sign(&signed(GC_DOMAIN, &reply)).to_bytes());
        stream.write_all(&reply)?;
        stream.flush()?;
        Ok(())
    }
}

impl TcpWsfrGenerationAuthorityClient999 {
    fn collect_gc1009(&self, evidence: &[u8], reader: &SigningKey) -> Result<(), DurabilityError> {
        if evidence.len() > MAX_EVIDENCE {
            return Err(invalid("WSFR GC request evidence exceeds bound"));
        }
        let mut nonce = [0; 32];
        getrandom::fill(&mut nonce).map_err(|_| invalid("WSFR GC nonce unavailable"))?;
        if nonce == [0; 32] {
            return Err(invalid("WSFR GC zero nonce"));
        }
        let mut request = GC_REQUEST1009.to_vec();
        request.extend_from_slice(&nonce);
        request.extend_from_slice(evidence);
        request.extend_from_slice(&reader.sign(&signed(GC_DOMAIN, &request)).to_bytes());
        let mut stream = self.connect()?;
        stream.write_all(GC_REQUEST1009)?;
        stream.write_all(&((request.len() - 4) as u32).to_le_bytes())?;
        stream.write_all(&request[4..])?;
        stream.flush()?;
        let mut reply = [0_u8; 4 + 32 + 64];
        stream.read_exact(&mut reply)?;
        if &reply[..4] != GC_REPLY || reply[4..36] != sha256(&request).0 {
            return Err(invalid("WSFR GC response not bound to exact request"));
        }
        strict_verify(
            self.authority_key,
            &signed(GC_DOMAIN, &reply[..36]),
            reply[36..].try_into().unwrap(),
        )
    }
}

impl WsfrAdmissionJournal1005 {
    pub(crate) fn collect_released_evidence1009(
        &self,
        witnesses: &[WsfrWitness982<'_>],
        reader: &SigningKey,
        authority: &TcpWsfrGenerationAuthorityClient999,
    ) -> Result<(), DurabilityError> {
        let (target, _, _, frame) = self.read_admission_evidence1007(witnesses)?;
        let (release, _, _) = self.release_operation1006(reader, witnesses, false)?;
        let ack = read_bounded1005(&self.directory.join("finalize.wgf0"), FINALIZED_BYTES)?
            .ok_or_else(|| invalid("WSFR GC requires original finalization ACK"))?;
        self.verify_finalization1007(
            &target,
            &frame,
            &WsfrGenerationFinalization1000::decode(&ack, self.authority, target.head)?,
        )?;
        let mut evidence = ack;
        evidence.extend_from_slice(&frame[4..]);
        evidence.extend_from_slice(&encode_wsfr_operation982(&release));
        let mut keys = witnesses
            .iter()
            .map(|w| w.pinned_signer)
            .collect::<Vec<_>>();
        keys.sort_unstable();
        for key in keys {
            let name = format!(
                "release-{}.receipt",
                key.iter().map(|b| format!("{b:02x}")).collect::<String>()
            );
            let bytes = read_bounded1005(&self.directory.join(name), RECEIPT_BYTES)?
                .ok_or_else(|| invalid("WSFR GC requires every durable Release receipt"))?;
            decode_wsfr_receipt982(&bytes, key)?.verify_for_operation(key, &release)?;
            evidence.extend_from_slice(&bytes);
        }
        File::open(&self.directory)?.sync_all()?;
        authority.collect_gc1009(&evidence, reader)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{WitnessReaderRegistry982, WsfrReader982};
    use std::sync::{Arc, Barrier};
    use std::thread;

    fn key(seed: u8) -> SigningKey {
        SigningKey::from_bytes(&[seed; 32])
    }
    fn fixture(tag: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "cfmd-cont1009-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ))
    }
    fn source() -> WsfrSource982 {
        WsfrSource982 {
            lineage: [91; 32],
            epoch: 9,
            issuer_key: key(90).verifying_key().to_bytes(),
        }
    }
    fn provision(directory: &Path) -> TcpWsfrGenerationAuthority999 {
        TcpWsfrGenerationAuthority999::from_listener_provisioned1000(
            TcpListener::bind("127.0.0.1:0").unwrap(),
            directory,
            key(92),
            vec![(
                Sha256Digest([93; 32]),
                vec![
                    key(94).verifying_key().to_bytes(),
                    key(95).verifying_key().to_bytes(),
                ],
            )],
        )
        .unwrap()
    }
    fn anchors(responder_b: u8) -> Vec<TcpWsfrSourceStateAnchorVerifier992> {
        [94u8, 95]
            .into_iter()
            .zip([96u8, responder_b])
            .map(|(w, r)| {
                TcpWsfrSourceStateAnchorVerifier992::new(
                    "127.0.0.1:1".parse().unwrap(),
                    Duration::from_secs(1),
                    key(w).verifying_key().to_bytes(),
                    key(r).verifying_key().to_bytes(),
                )
                .unwrap()
            })
            .collect()
    }

    #[test]
    fn cont1009_gc_evidence_decoder_rejects_noncanonical_cohort_and_wrong_release() {
        let directory = fixture("evidence");
        let authority = key(92);
        let reader = key(98);
        let source = source();
        let server = provision(&directory);
        let cert = WsfrGenerationReservation999 {
            source,
            enrollment: Sha256Digest([93; 32]),
            principal: reader.verifying_key().to_bytes(),
            grant_id: [99; 32],
            issue_nonce: [0; 32],
            generation: 1,
            predecessor_head: [0; 32],
            head: [0; 32],
            authority_key: authority.verifying_key().to_bytes(),
            signature: [0; 64],
        }
        .signed_fork1008([100; 32], [0; 32], &authority);
        let identity = WsfrReader982 {
            reader_key: cert.principal,
            intent_id: cert.grant_id,
            generation: cert.generation,
        };
        let register = SignedWsfrTransition982::sign_with_reservation1008(
            source,
            WsfrTransitionKind982::Register(identity),
            &reader,
            cert,
        )
        .unwrap();
        let release = SignedWsfrTransition982::sign_with_reservation1008(
            source,
            WsfrTransitionKind982::Release(identity),
            &reader,
            cert,
        )
        .unwrap();
        let mut admitted = Vec::new();
        let mut released = Vec::new();
        for seed in [94u8, 95] {
            let mut reg = WitnessReaderRegistry982::open(
                directory.join(format!("witness-{seed}")),
                key(seed),
            )
            .unwrap();
            reg.apply(
                SignedWsfrTransition982::sign(source, WsfrTransitionKind982::Open, &key(90))
                    .unwrap(),
            )
            .unwrap();
            admitted.push(reg.apply(register).unwrap());
            released.push(reg.apply(release).unwrap());
        }
        released.sort_unstable_by_key(|r| r.witness_key);
        let frame =
            finalization_frame1005(cert.authority_key, &cert, &register, &admitted).unwrap();
        let mut commitment = FINALIZE_DOMAIN.to_vec();
        commitment.extend_from_slice(&frame[4..]);
        let mut finalization = WsfrGenerationFinalization1000 {
            reservation_head: cert.head,
            receipt_commitment: sha256(&commitment).0,
            authority_key: cert.authority_key,
            signature: [0; 64],
        };
        finalization.signature = authority.sign(&finalization.unsigned()).to_bytes();
        let mut evidence = finalization.encode();
        evidence.extend_from_slice(&frame[4..]);
        let end = evidence.len();
        evidence.extend_from_slice(&encode_wsfr_operation982(&release));
        for receipt in &released {
            evidence.extend_from_slice(&encode_wsfr_receipt982(receipt));
        }
        let parsed = GcEvidence::decode(&server, &evidence).unwrap();
        assert_eq!(parsed.target, cert);
        assert_eq!(parsed.finalization(), &evidence[..end]);
        assert!(
            server.collect_gc(&parsed).is_err(),
            "never collect without provisioned independent anchors"
        );
        let mut duplicate = evidence.clone();
        let offset = end + OP_BYTES;
        duplicate[offset + RECEIPT_BYTES..]
            .copy_from_slice(&evidence[offset..offset + RECEIPT_BYTES]);
        let mut reordered = evidence.clone();
        reordered[offset..offset + RECEIPT_BYTES]
            .copy_from_slice(&evidence[offset + RECEIPT_BYTES..]);
        reordered[offset + RECEIPT_BYTES..]
            .copy_from_slice(&evidence[offset..offset + RECEIPT_BYTES]);
        let mut wrong_op = evidence.clone();
        wrong_op[end..offset].copy_from_slice(&encode_wsfr_operation982(&register));
        let fork = cert.signed_fork1008([101; 32], [0; 32], &authority);
        let fork_release = SignedWsfrTransition982::sign_with_reservation1008(
            source,
            WsfrTransitionKind982::Release(identity),
            &reader,
            fork,
        )
        .unwrap();
        let mut wrong_cert = evidence.clone();
        wrong_cert[end..offset].copy_from_slice(&encode_wsfr_operation982(&fork_release));
        let mut tampered = evidence.clone();
        *tampered.last_mut().unwrap() ^= 1;
        for bad in [
            duplicate,
            reordered,
            wrong_op,
            wrong_cert,
            tampered,
            evidence[..evidence.len() - 1].to_vec(),
            evidence[..offset + RECEIPT_BYTES].to_vec(),
        ] {
            assert!(GcEvidence::decode(&server, &bad).is_err());
        }
        drop(server);
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn cont1009_gc_immutable_mode_rejects_omission_rebinding_and_concurrent_cas() {
        let directory = fixture("pins");
        let enrollment = Sha256Digest([93; 32]);
        let source = source();
        let reader = key(98);
        let authority = key(92).verifying_key().to_bytes();
        assert!(
            provision(&directory)
                .with_gc_anchors1009(vec![(source, enrollment, anchors(96))])
                .is_err()
        );
        let server = provision(&directory)
            .with_gc_anchors1009(vec![(source, enrollment, anchors(97))])
            .unwrap();
        let roster_path = directory.join(".cfmd-generation1000-immutable-roster");
        let original = fs::read(&roster_path).unwrap();
        assert!(server.gc_pin_commitment1009.is_some());
        drop(server);
        assert!(
            provision(&directory)
                .with_gc_anchors1009(vec![(source, enrollment, anchors(102))])
                .is_err()
        );
        let omitted = provision(&directory);
        assert!(omitted.gc_pin_commitment1009.is_some());
        let client = TcpWsfrGenerationAuthorityClient999::new(
            omitted.local_addr().unwrap(),
            Duration::from_secs(3),
            authority,
        )
        .unwrap();
        let worker = thread::spawn(move || omitted.serve_one());
        assert!(client.read_head999(source, enrollment, &reader).is_err());
        assert!(worker.join().unwrap().is_err());
        let server = Arc::new(
            provision(&directory)
                .with_gc_anchors1009(vec![(source, enrollment, anchors(97))])
                .unwrap(),
        );
        let client = TcpWsfrGenerationAuthorityClient999::new(
            server.local_addr().unwrap(),
            Duration::from_secs(3),
            authority,
        )
        .unwrap();
        let workers = (0..2)
            .map(|_| {
                let server = Arc::clone(&server);
                thread::spawn(move || server.serve_one())
            })
            .collect::<Vec<_>>();
        let barrier = Arc::new(Barrier::new(2));
        let requests = (0..2_u8)
            .map(|i| {
                let barrier = Arc::clone(&barrier);
                let reader = reader.clone();
                let client = client.clone();
                thread::spawn(move || {
                    barrier.wait();
                    client.reserve999(
                        source,
                        enrollment,
                        [110 + i; 32],
                        [120 + i; 32],
                        1,
                        [0; 32],
                        &reader,
                    )
                })
            })
            .collect::<Vec<_>>();
        let accepted = requests
            .into_iter()
            .map(|r| r.join().unwrap())
            .filter_map(Result::ok)
            .collect::<Vec<_>>();
        assert_eq!(accepted.len(), 1);
        assert_eq!(
            workers
                .into_iter()
                .map(|w| w.join().unwrap())
                .filter(Result::is_ok)
                .count(),
            1
        );
        assert_eq!(
            server
                .read_record(source, enrollment, reader.verifying_key().to_bytes())
                .unwrap(),
            Some(accepted[0])
        );
        drop(server);
        assert_eq!(fs::read(&roster_path).unwrap(), original);
        fs::remove_file(&roster_path).unwrap();
        assert!(
            TcpWsfrGenerationAuthority999::from_listener_provisioned1000(
                TcpListener::bind("127.0.0.1:0").unwrap(),
                &directory,
                key(92),
                vec![(
                    enrollment,
                    vec![
                        key(94).verifying_key().to_bytes(),
                        key(95).verifying_key().to_bytes()
                    ]
                )]
            )
            .is_err()
        );
        fs::write(&roster_path, original).unwrap();
        let reopened = provision(&directory)
            .with_gc_anchors1009(vec![(source, enrollment, anchors(97))])
            .unwrap();
        assert_eq!(
            reopened
                .read_record(source, enrollment, reader.verifying_key().to_bytes())
                .unwrap(),
            Some(accepted[0])
        );
        drop(reopened);
        fs::remove_dir_all(directory).unwrap();
    }
}
