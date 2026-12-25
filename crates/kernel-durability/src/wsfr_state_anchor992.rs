use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::time::Duration;

use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use kernel_auth::sha256;

use crate::DurabilityError;
use crate::wsfr_generation999::{CERT_BYTES, WsfrGenerationReservation999, strict_verify};
use crate::wsfr_history1010::{HistoryHash, HistoryNode1010, MAX_PROOF_HASHES, parent};
use crate::wsfr982::RegistryState982;
use crate::wsfr982::{
    SignedWsfrTransition982, WsfrSource982, decode_wsfr_operation982, encode_wsfr_operation982,
    verify_wsfr_state_extension992,
};
const GC_QUERY1009: &[u8; 4] = b"WSP9";
const LIVE_QUERY1009: &[u8; 4] = b"WSL9";
const GC_REPLY1009: &[u8; 4] = b"WSB9";
const GC_DOMAIN1009: &[u8] = b"CFMD/WSFR/INDEPENDENT-AUTHORITY-STATE/1009/V1\0";
const GC_QUERY_BYTES1009: usize = 4 + 32 + 32 + 32 + 2 * CERT_BYTES + 64;
pub(crate) const MAX_GC_OBSERVATION1009: usize = GC_QUERY_BYTES1009 + 8 + MAX_RECORD + 64;

const REQUEST_MAGIC: &[u8; 4] = b"WST0";
const RESPONSE_MAGIC: &[u8; 4] = b"WSA0";
const STATE_MAGIC: &[u8; 4] = b"WR10";
const QUERY_MAGIC: &[u8; 4] = b"WSQ0";
const QUERY_RESPONSE_MAGIC: &[u8; 4] = b"WSH0";
const RECOVERY_QUERY1010: &[u8; 4] = b"WSR0";
const RECOVERY_REPLY1010: &[u8; 4] = b"WSV0";
const RECOVERY_DOMAIN1010: &[u8] = b"CFMD/WSFR/HISTORY/1010/RECOVERY\0";
const RECOVERY_REQUEST_BYTES1010: usize = 68 + 72 + 8 + 32 + 64;
const MAX_SNAPSHOT: usize = crate::wsfr982::MAX_SIGNED_IMAGE998;
const MAX_OPERATION: usize = crate::wsfr982::READER_OPERATION_BYTES1008;
const MAX_RECORD: usize = 4 + 72 + 8 + 32 + 32 + 32 + 4 + MAX_OPERATION + 4 + MAX_SNAPSHOT + 64;
const ACK_LENGTH: usize = 4 + 32 + 8 + 32 + 32 + 64;

fn invalid(reason: &'static str) -> DurabilityError {
    DurabilityError::Protocol { offset: 0, reason }
}

fn source_bytes(source: WsfrSource982) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(72);
    bytes.extend_from_slice(&source.lineage());
    bytes.extend_from_slice(&source.epoch().to_le_bytes());
    bytes.extend_from_slice(&source.issuer_key_bytes992());
    bytes
}

fn read_payload(stream: &mut TcpStream, bound: usize) -> Result<Vec<u8>, DurabilityError> {
    let mut length = [0_u8; 4];
    stream.read_exact(&mut length)?;
    let len = u32::from_le_bytes(length) as usize;
    if len == 0 || len > bound {
        return Err(invalid("WSFR source anchor payload exceeds bound"));
    }
    let mut bytes = vec![0; len];
    stream.read_exact(&mut bytes)?;
    Ok(bytes)
}

fn write_payload(stream: &mut TcpStream, bytes: &[u8]) -> Result<(), DurabilityError> {
    stream.write_all(&(bytes.len() as u32).to_le_bytes())?;
    stream.write_all(bytes)?;
    Ok(())
}

fn verify_authority_observation_state1009(
    magic: &[u8],
    state: &crate::wsfr982::RegistryState982,
    target: &WsfrGenerationReservation999,
    current: &WsfrGenerationReservation999,
) -> Result<(), DurabilityError> {
    if magic == GC_QUERY1009 {
        state.verify_gc_absence1009(target, current)
    } else if magic == LIVE_QUERY1009 && target == current {
        state.verify_authority_live1009(current)
    } else {
        Err(invalid(
            "WSFR independent authority observation mode or binding invalid",
        ))
    }
}

struct SourceRecord992 {
    source: WsfrSource982,
    sequence: u64,
    operation_digest: [u8; 32],
    predecessor_digest: [u8; 32],
    operation_bytes: Vec<u8>,
    signed_image: Vec<u8>,
}

impl SourceRecord992 {
    fn encode(&self, signer: &SigningKey) -> Vec<u8> {
        let mut bytes = STATE_MAGIC.to_vec();
        bytes.extend_from_slice(&source_bytes(self.source));
        bytes.extend_from_slice(&self.sequence.to_le_bytes());
        bytes.extend_from_slice(&self.operation_digest);
        bytes.extend_from_slice(&self.predecessor_digest);
        bytes.extend_from_slice(&sha256(&self.signed_image).0);
        bytes.extend_from_slice(&(self.operation_bytes.len() as u32).to_le_bytes());
        bytes.extend_from_slice(&self.operation_bytes);
        bytes.extend_from_slice(&(self.signed_image.len() as u32).to_le_bytes());
        bytes.extend_from_slice(&self.signed_image);
        bytes.extend_from_slice(&signer.sign(&bytes).to_bytes());
        bytes
    }

    fn decode(
        bytes: &[u8],
        source: WsfrSource982,
        signer: [u8; 32],
        witness: [u8; 32],
    ) -> Result<Self, DurabilityError> {
        let minimum = 4 + 72 + 8 + 32 + 32 + 32 + 4 + 4 + 64;
        if bytes.len() < minimum || bytes.len() > MAX_RECORD || &bytes[..4] != STATE_MAGIC {
            return Err(invalid("WSFR source anchor record format invalid"));
        }
        let key = VerifyingKey::from_bytes(&signer)
            .map_err(|_| invalid("WSFR source anchor responder key malformed"))?;
        key.verify_strict(
            &bytes[..bytes.len() - 64],
            &Signature::from_bytes(bytes[bytes.len() - 64..].try_into().unwrap()),
        )
        .map_err(|_| invalid("WSFR source anchor record signature invalid"))?;
        if bytes[4..76] != source_bytes(source) {
            return Err(invalid("WSFR source anchor exact source changed"));
        }
        let sequence = u64::from_le_bytes(bytes[76..84].try_into().unwrap());
        let operation_digest: [u8; 32] = bytes[84..116].try_into().unwrap();
        let predecessor_digest: [u8; 32] = bytes[116..148].try_into().unwrap();
        let image_digest: [u8; 32] = bytes[148..180].try_into().unwrap();
        let op_length = u32::from_le_bytes(bytes[180..184].try_into().unwrap()) as usize;
        if sequence == 0
            || operation_digest == [0; 32]
            || op_length == 0
            || op_length > MAX_OPERATION
            || (sequence == 1) != (predecessor_digest == [0; 32])
        {
            return Err(invalid(
                "WSFR source anchor sequence or predecessor invalid",
            ));
        }
        let op_end = 184_usize
            .checked_add(op_length)
            .ok_or_else(|| invalid("WSFR source anchor operation overflow"))?;
        if op_end + 4 + 64 > bytes.len() {
            return Err(invalid("WSFR source anchor operation truncated"));
        }
        let operation_bytes = bytes[184..op_end].to_vec();
        if sha256(&operation_bytes).0 != operation_digest {
            return Err(invalid("WSFR source anchor operation digest mismatch"));
        }
        let operation = decode_wsfr_operation982(&operation_bytes)?;
        operation.verify()?;
        if operation.source != source {
            return Err(invalid("WSFR source anchor operation source mismatch"));
        }
        if sequence == 1 && !matches!(operation.kind, crate::WsfrTransitionKind982::Open) {
            return Err(invalid(
                "WSFR source anchor first operation must open source",
            ));
        }
        let image_length =
            u32::from_le_bytes(bytes[op_end..op_end + 4].try_into().unwrap()) as usize;
        if image_length > MAX_SNAPSHOT || bytes.len() != op_end + 4 + image_length + 64 {
            return Err(invalid("WSFR source anchor image length invalid"));
        }
        let signed_image = bytes[op_end + 4..op_end + 4 + image_length].to_vec();
        if sha256(&signed_image).0 != image_digest {
            return Err(invalid("WSFR source anchor image digest invalid"));
        }
        let state = crate::wsfr982::verify_wsfr_signed_image992(&signed_image, witness, source)?;
        if state.history1010.count().checked_add(1) != Some(sequence)
            || state.last_operation1010 != operation_digest
        {
            return Err(invalid(
                "WSFR independent record history sequence or operation mismatch",
            ));
        }
        Ok(Self {
            source,
            sequence,
            operation_digest,
            predecessor_digest,
            operation_bytes,
            signed_image,
        })
    }
}

/// Physically deploy on a machine independent of the witness and its WI87 files.
/// This responder is the authoritative WS82 serialisation point. It never holds
/// the witness's private key, and verifies each exact transition independently.
pub struct TcpWsfrSourceStateAnchorServer992 {
    listener: TcpListener,
    directory: PathBuf,
    witness_key: [u8; 32],
    responder: SigningKey,
    generation_pins1008: Option<(
        [u8; 32],
        std::collections::BTreeMap<WsfrSource982, kernel_auth::Sha256Digest>,
    )>,
    #[cfg(test)]
    fixture_unpinned_certificates1008: bool,
    _lock: File,
    serial1009: std::sync::Mutex<()>,
}

impl TcpWsfrSourceStateAnchorServer992 {
    pub fn from_listener(
        listener: TcpListener,
        directory: impl Into<PathBuf>,
        witness_key: [u8; 32],
        responder: SigningKey,
    ) -> Result<Self, DurabilityError> {
        if witness_key == responder.verifying_key().to_bytes()
            || witness_key == [0; 32]
            || VerifyingKey::from_bytes(&witness_key)
                .map_err(|_| invalid("WSFR source anchor witness key malformed"))?
                .is_weak()
        {
            return Err(invalid(
                "WSFR source anchor requires independent witness and responder keys",
            ));
        }
        let directory = directory.into();
        fs::create_dir_all(&directory)?;
        File::open(&directory)?.sync_all()?;
        let lock = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(directory.join(".cfmd-wsfr992.lock"))?;
        lock.lock()?;
        Ok(Self {
            listener,
            directory,
            witness_key,
            responder,
            generation_pins1008: None,
            #[cfg(test)]
            fixture_unpinned_certificates1008: false,
            _lock: lock,
            serial1009: std::sync::Mutex::new(()),
        })
    }

    pub fn with_generation_pins1008(
        mut self,
        authority: [u8; 32],
        entries: Vec<(WsfrSource982, kernel_auth::Sha256Digest)>,
    ) -> Result<Self, DurabilityError> {
        let key = VerifyingKey::from_bytes(&authority)
            .map_err(|_| invalid("WSFR independent authority key invalid"))?;
        if key.is_weak()
            || authority == self.witness_key
            || authority == self.responder.verifying_key().to_bytes()
            || entries.is_empty()
            || entries.len() > 256
        {
            return Err(invalid("WSFR independent authority pin invalid"));
        }
        let mut roster = std::collections::BTreeMap::new();
        for (source, enrollment) in entries {
            if source.lineage() == [0; 32]
                || source.epoch() == 0
                || enrollment.0 == [0; 32]
                || roster.insert(source, enrollment).is_some()
            {
                return Err(invalid("WSFR independent authority enrollment invalid"));
            }
        }
        let mut image = b"CFMD/WSFR/INDEPENDENT-GENERATION-PINS/1008/V1\0".to_vec();
        image.extend_from_slice(&self.witness_key);
        image.extend_from_slice(&self.responder.verifying_key().to_bytes());
        image.extend_from_slice(&authority);
        for (source, enrollment) in &roster {
            image.extend_from_slice(&source_bytes(*source));
            image.extend_from_slice(&enrollment.0);
        }
        let path = self.directory.join(".cfmd-wsfr1008-generation-pins");
        let pending = path.with_extension("prepared");
        match fs::read(&path) {
            Ok(existing) if existing == image => {}
            Ok(_) => return Err(invalid("WSFR independent authority pin changed")),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                for entry in fs::read_dir(&self.directory)? {
                    if entry?
                        .file_name()
                        .to_string_lossy()
                        .starts_with(".cfmd-wsfr992-")
                    {
                        return Err(invalid(
                            "WSFR independent pins missing while serializer records exist",
                        ));
                    }
                }
                match fs::read(&pending) {
                    Ok(existing) if existing == image => File::open(&pending)?.sync_all()?,
                    Ok(_) => {
                        return Err(invalid("WSFR independent authority prepared pin changed"));
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                        let mut f = OpenOptions::new()
                            .create_new(true)
                            .write(true)
                            .open(&pending)?;
                        f.write_all(&image)?;
                        f.sync_all()?;
                    }
                    Err(e) => return Err(e.into()),
                }
                fs::rename(&pending, &path)?;
                File::open(&self.directory)?.sync_all()?;
            }
            Err(e) => return Err(e.into()),
        }
        File::open(&path)?.sync_all()?;
        File::open(&self.directory)?.sync_all()?;
        self.generation_pins1008 = Some((authority, roster));
        Ok(self)
    }

    #[cfg(test)]
    pub(crate) fn allow_unpinned_fixture1008(mut self) -> Self {
        self.fixture_unpinned_certificates1008 = true;
        self
    }

    fn verify_generation_pin1008(
        &self,
        operation: &SignedWsfrTransition982,
    ) -> Result<(), DurabilityError> {
        use crate::WsfrTransitionKind982::*;
        match (
            operation.kind,
            operation.reservation1008.as_ref(),
            &self.generation_pins1008,
        ) {
            (Register(reader) | Release(reader), Some(cert), Some((key, roster))) => {
                let enrollment = roster
                    .get(&operation.source)
                    .ok_or(invalid("WSFR independent source enrollment absent"))?;
                cert.verify_for_grant999(
                    operation.source,
                    *enrollment,
                    reader.reader_key,
                    reader.intent_id,
                    *key,
                )?;
                Ok(())
            }
            (Register(_) | Release(_), None, None) if cfg!(test) => Ok(()),
            #[cfg(test)]
            (Register(_) | Release(_), Some(_), None) if self.fixture_unpinned_certificates1008 => {
                Ok(())
            }
            (Open | Freeze | Retire, None, _) => Ok(()),
            _ => Err(invalid(
                "WSFR independent serializer requires exact pinned reservation",
            )),
        }
    }

    pub fn local_addr(&self) -> Result<SocketAddr, DurabilityError> {
        Ok(self.listener.local_addr()?)
    }

    fn path(&self, source: WsfrSource982) -> PathBuf {
        let mut bytes = self.witness_key.to_vec();
        bytes.extend_from_slice(&source_bytes(source));
        let digest = sha256(&bytes).0;
        let mut name = String::from(".cfmd-wsfr992-");
        for byte in digest {
            use std::fmt::Write as _;
            let _ = write!(name, "{byte:02x}");
        }
        self.directory.join(name)
    }

    fn read_record(
        &self,
        source: WsfrSource982,
    ) -> Result<Option<SourceRecord992>, DurabilityError> {
        let file = match File::open(self.path(source)) {
            Ok(file) => file,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e.into()),
        };
        let mut bytes = Vec::new();
        file.take((MAX_RECORD + 1) as u64).read_to_end(&mut bytes)?;
        let record = SourceRecord992::decode(
            &bytes,
            source,
            self.responder.verifying_key().to_bytes(),
            self.witness_key,
        )?;
        self.verify_generation_pin1008(&decode_wsfr_operation982(&record.operation_bytes)?)?;
        let state = crate::wsfr982::verify_wsfr_signed_image992(
            &record.signed_image,
            self.witness_key,
            source,
        )?;
        if state.has_certified_lanes1008()
            && self
                .generation_pins1008
                .as_ref()
                .is_none_or(|(_, roster)| !roster.contains_key(&source))
        {
            #[cfg(test)]
            if self.fixture_unpinned_certificates1008 {
                return Ok(Some(record));
            }
            return Err(invalid(
                "WSFR independently anchored certified state requires provisioned pins",
            ));
        }
        Ok(Some(record))
    }

    #[cfg(test)]
    fn crash_boundary992(&self, step: &str) {
        if std::env::var("CFMD_WSFR992_ANCHOR_CRASH_STEP")
            .ok()
            .as_deref()
            == Some(step)
        {
            fs::write(self.directory.join("source-anchor-boundary-reached"), step).unwrap();
            loop {
                std::thread::sleep(Duration::from_secs(60));
            }
        }
    }

    fn history_node_directory1010(&self) -> PathBuf {
        self.directory.join(".cfmd-wsfr1010-nodes")
    }

    fn history_node_path1010(&self, hash: HistoryHash) -> PathBuf {
        let mut name = String::with_capacity(64);
        for byte in hash {
            use std::fmt::Write as _;
            let _ = write!(name, "{byte:02x}");
        }
        self.history_node_directory1010().join(name)
    }

    fn read_history_node1010(
        &self,
        hash: HistoryHash,
    ) -> Result<(HistoryHash, HistoryHash), DurabilityError> {
        let mut bytes = Vec::new();
        File::open(self.history_node_path1010(hash))?
            .take(65)
            .read_to_end(&mut bytes)?;
        if bytes.len() != 64 {
            return Err(invalid("WSFR history node length invalid"));
        }
        let left = bytes[..32].try_into().unwrap();
        let right = bytes[32..].try_into().unwrap();
        if parent(left, right) != hash {
            return Err(invalid("WSFR history stored node digest invalid"));
        }
        Ok((left, right))
    }

    /// Commit proof nodes before publishing a head that references them.
    /// Unpublished nodes are harmless content-addressed objects. Repeating
    /// an append from the same head uses the same nodes, including after kill.
    fn persist_history_nodes1010(&self, nodes: &[HistoryNode1010]) -> Result<(), DurabilityError> {
        if nodes.is_empty() {
            return Ok(());
        }
        let directory = self.history_node_directory1010();
        fs::create_dir_all(&directory)?;
        File::open(&self.directory)?.sync_all()?;
        for node in nodes {
            let path = self.history_node_path1010(node.hash);
            if path.try_exists()? {
                if self.read_history_node1010(node.hash)? != (node.left, node.right) {
                    return Err(invalid("WSFR history content-addressed node conflict"));
                }
                File::open(&path)?.sync_all()?;
                continue;
            }
            let pending = path.with_extension("pending");
            match fs::remove_file(&pending) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(e.into()),
            }
            let mut file = OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(&pending)?;
            file.write_all(&node.left)?;
            file.write_all(&node.right)?;
            #[cfg(test)]
            self.crash_boundary992("node-write");
            file.sync_all()?;
            #[cfg(test)]
            self.crash_boundary992("node-sync");
            drop(file);
            fs::rename(&pending, &path)?;
            #[cfg(test)]
            self.crash_boundary992("node-rename");
        }
        File::open(&directory)?.sync_all()?;
        #[cfg(test)]
        self.crash_boundary992("node-dirsync");
        Ok(())
    }

    fn serve_recovery1010(
        &self,
        stream: &mut TcpStream,
        request: &[u8; 68],
    ) -> Result<(), DurabilityError> {
        let mut tail = [0_u8; RECOVERY_REQUEST_BYTES1010 - 68];
        stream.read_exact(&mut tail)?;
        let mut exact = request.to_vec();
        exact.extend_from_slice(&tail);
        let source = WsfrSource982 {
            lineage: exact[68..100].try_into().unwrap(),
            epoch: u64::from_le_bytes(exact[100..108].try_into().unwrap()),
            issuer_key: exact[108..140].try_into().unwrap(),
        };
        let local_sequence = u64::from_le_bytes(exact[140..148].try_into().unwrap());
        let local_digest: [u8; 32] = exact[148..180].try_into().unwrap();
        if request[4..36] == [0; 32] || (local_sequence == 0) != (local_digest == [0; 32]) {
            return Err(invalid("WSFR recovery query sequence or challenge invalid"));
        }
        let mut challenge = RECOVERY_DOMAIN1010.to_vec();
        challenge.extend_from_slice(&self.responder.verifying_key().to_bytes());
        challenge.extend_from_slice(&exact[..exact.len() - 64]);
        strict_verify(
            self.witness_key,
            &challenge,
            exact[exact.len() - 64..].try_into().unwrap(),
        )?;
        let record = self
            .read_record(source)?
            .ok_or_else(|| invalid("WSFR recovery requires committed source"))?;
        let remote = crate::wsfr982::verify_wsfr_signed_image992(
            &record.signed_image,
            self.witness_key,
            source,
        )?;
        let proof = if local_sequence == 0 || local_sequence >= record.sequence {
            Vec::new()
        } else {
            remote
                .history1010
                .prove_suffix(local_sequence, |hash| self.read_history_node1010(hash))?
        };
        let encoded = record.encode(&self.responder);
        let mut reply = RECOVERY_REPLY1010.to_vec();
        reply.extend_from_slice(&request[4..36]);
        reply.extend_from_slice(&(encoded.len() as u32).to_le_bytes());
        reply.extend_from_slice(&(proof.len() as u32).to_le_bytes());
        reply.extend_from_slice(&encoded);
        for hash in proof {
            reply.extend_from_slice(&hash);
        }
        let mut signed = RECOVERY_DOMAIN1010.to_vec();
        signed.extend_from_slice(&exact);
        signed.extend_from_slice(&reply);
        reply.extend_from_slice(&self.responder.sign(&signed).to_bytes());
        File::open(&self.directory)?.sync_all()?;
        stream.write_all(&reply)?;
        stream.flush()?;
        Ok(())
    }

    fn persist(&self, record: &SourceRecord992) -> Result<(), DurabilityError> {
        let path = self.path(record.source);
        let temporary = path.with_extension(format!("pending-{}", std::process::id()));
        let _ = fs::remove_file(&temporary);
        let mut file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&temporary)?;
        file.write_all(&record.encode(&self.responder))?;
        #[cfg(test)]
        self.crash_boundary992("write");
        file.sync_all()?;
        #[cfg(test)]
        self.crash_boundary992("sync");
        drop(file);
        fs::rename(&temporary, &path)?;
        #[cfg(test)]
        self.crash_boundary992("rename");
        File::open(&self.directory)?.sync_all()?;
        #[cfg(test)]
        self.crash_boundary992("dirsync");
        Ok(())
    }

    pub fn serve_one(&self) -> Result<(), DurabilityError> {
        let (mut stream, _) = self.listener.accept()?;
        stream.set_nodelay(true)?;
        let _serial = self
            .serial1009
            .lock()
            .map_err(|_| invalid("WSFR serialized request lock poisoned"))?;
        if self.generation_pins1008.is_none()
            && self
                .directory
                .join(".cfmd-wsfr1008-generation-pins")
                .try_exists()?
        {
            return Err(invalid(
                "WSFR independent serializer configured pin must be supplied after restart",
            ));
        }
        stream.set_read_timeout(Some(Duration::from_secs(5)))?;
        stream.set_write_timeout(Some(Duration::from_secs(5)))?;
        let mut request = [0_u8; 4 + 32 + 32];
        stream.read_exact(&mut request)?;
        if request[36..68] != self.witness_key {
            return Err(invalid("WSFR source anchor request identity invalid"));
        }
        if &request[..4] == GC_QUERY1009 || &request[..4] == LIVE_QUERY1009 {
            let (authority, pins) = self
                .generation_pins1008
                .as_ref()
                .ok_or_else(|| invalid("WSFR GC query requires independent authority pins"))?;
            let mut tail = [0_u8; GC_QUERY_BYTES1009 - 68];
            stream.read_exact(&mut tail)?;
            let mut exact = request.to_vec();
            exact.extend_from_slice(&tail);
            let responder = self.responder.verifying_key().to_bytes();
            if exact[4..36] == [0; 32] || exact[68..100] != responder {
                return Err(invalid("WSFR GC independent challenge identity invalid"));
            }
            let target =
                WsfrGenerationReservation999::decode(&exact[100..100 + CERT_BYTES], *authority)?;
            let current = WsfrGenerationReservation999::decode(
                &exact[100 + CERT_BYTES..100 + 2 * CERT_BYTES],
                *authority,
            )?;
            if pins.get(&target.source) != Some(&target.enrollment) {
                return Err(invalid("WSFR GC independent source enrollment not pinned"));
            }
            let mut signed = GC_DOMAIN1009.to_vec();
            signed.extend_from_slice(&exact[..exact.len() - 64]);
            strict_verify(
                *authority,
                &signed,
                exact[exact.len() - 64..].try_into().unwrap(),
            )?;
            let record = self
                .read_record(target.source)?
                .ok_or_else(|| invalid("WSFR GC independent source not committed"))?;
            let state = crate::wsfr982::verify_wsfr_signed_image992(
                &record.signed_image,
                self.witness_key,
                target.source,
            )?;
            verify_authority_observation_state1009(&request[..4], &state, &target, &current)?;
            File::open(&self.directory)?.sync_all()?;
            let encoded = record.encode(&self.responder);
            let mut reply = GC_REPLY1009.to_vec();
            reply.extend_from_slice(&(encoded.len() as u32).to_le_bytes());
            reply.extend_from_slice(&encoded);
            let mut signed = GC_DOMAIN1009.to_vec();
            signed.extend_from_slice(&exact);
            signed.extend_from_slice(&reply);
            reply.extend_from_slice(&self.responder.sign(&signed).to_bytes());
            stream.write_all(&reply)?;
            stream.flush()?;
            return Ok(());
        }
        if &request[..4] == RECOVERY_QUERY1010 {
            return self.serve_recovery1010(&mut stream, &request);
        }
        if &request[..4] == QUERY_MAGIC {
            let mut exact_source = [0_u8; 72];
            stream.read_exact(&mut exact_source)?;
            let mut proof_bytes = [0_u8; 64];
            stream.read_exact(&mut proof_bytes)?;
            let mut challenge = b"CFMD/WSFR/WS10/QUERY/V1\0".to_vec();
            challenge.extend_from_slice(&request);
            challenge.extend_from_slice(&exact_source);
            VerifyingKey::from_bytes(&self.witness_key)
                .map_err(|_| invalid("WSFR source anchor witness public key invalid"))?
                .verify_strict(&challenge, &Signature::from_bytes(&proof_bytes))
                .map_err(|_| {
                    invalid("WSFR source anchor query requires signed witness challenge")
                })?;
            let source = WsfrSource982 {
                lineage: exact_source[..32].try_into().unwrap(),
                epoch: u64::from_le_bytes(exact_source[32..40].try_into().unwrap()),
                issuer_key: exact_source[40..72].try_into().unwrap(),
            };
            if source.epoch() == 0
                || source.lineage() == [0; 32]
                || source.issuer_key_bytes992() == [0; 32]
            {
                return Err(invalid("WSFR source anchor query source invalid"));
            }
            let record = self
                .read_record(source)?
                .ok_or_else(|| invalid("WSFR source anchor query requires committed source"))?;
            let encoded = record.encode(&self.responder);
            let mut reply = QUERY_RESPONSE_MAGIC.to_vec();
            reply.extend_from_slice(&request[4..36]);
            reply.extend_from_slice(&(encoded.len() as u32).to_le_bytes());
            reply.extend_from_slice(&encoded);
            reply.extend_from_slice(&self.responder.sign(&reply).to_bytes());
            stream.write_all(&reply)?;
            stream.flush()?;
            return Ok(());
        }
        if &request[..4] != REQUEST_MAGIC {
            return Err(invalid("WSFR source anchor request magic invalid"));
        }
        let operation_bytes = read_payload(&mut stream, MAX_OPERATION)?;
        let next_image = read_payload(&mut stream, MAX_SNAPSHOT)?;
        let operation = decode_wsfr_operation982(&operation_bytes)?;
        operation.verify()?;
        self.verify_generation_pin1008(&operation)?;
        let source = operation.source;
        let current = self.read_record(source)?;
        let exact_release_replay =
            matches!(operation.kind, crate::WsfrTransitionKind982::Release(_))
                && current.as_ref().is_some_and(|record| {
                    record.operation_bytes == operation_bytes && record.signed_image == next_image
                });
        if !exact_release_replay {
            verify_wsfr_state_extension992(
                self.witness_key,
                current
                    .as_ref()
                    .map(|record| record.signed_image.as_slice()),
                &operation,
                &next_image,
            )?;
        }
        let op_digest = sha256(&operation_bytes).0;
        let next_digest = sha256(&next_image).0;
        let sequence = match current.as_ref() {
            Some(record) if record.signed_image == next_image => record.sequence,
            Some(record) => record
                .sequence
                .checked_add(1)
                .ok_or_else(|| invalid("WSFR source anchor sequence exhausted"))?,
            None => 1,
        };
        if current
            .as_ref()
            .is_none_or(|record| record.signed_image != next_image)
        {
            if let Some(previous) = current.as_ref() {
                let old = crate::wsfr982::verify_wsfr_signed_image992(
                    &previous.signed_image,
                    self.witness_key,
                    source,
                )?;
                let mut history = old.history1010.clone();
                let nodes = history.append_image(&old.encode())?;
                let new = crate::wsfr982::verify_wsfr_signed_image992(
                    &next_image,
                    self.witness_key,
                    source,
                )?;
                if history != new.history1010 {
                    return Err(invalid("WSFR independently derived history mismatch"));
                }
                self.persist_history_nodes1010(&nodes)?;
            }
            self.persist(&SourceRecord992 {
                source,
                sequence,
                operation_digest: op_digest,
                predecessor_digest: current
                    .as_ref()
                    .map_or([0; 32], |record| sha256(&record.signed_image).0),
                operation_bytes,
                signed_image: next_image,
            })?;
        } else {
            File::open(&self.directory)?.sync_all()?;
        }
        let mut ack = RESPONSE_MAGIC.to_vec();
        ack.extend_from_slice(&request[4..36]);
        ack.extend_from_slice(&sequence.to_le_bytes());
        ack.extend_from_slice(&next_digest);
        ack.extend_from_slice(&op_digest);
        ack.extend_from_slice(&self.responder.sign(&ack).to_bytes());
        stream.write_all(&ack)?;
        stream.flush()?;
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct WsfrSourceAnchorHead993 {
    pub sequence: u64,
    pub predecessor_digest: [u8; 32],
    pub operation_digest: [u8; 32],
    pub operation_bytes: Vec<u8>,
    pub signed_image: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct TcpWsfrSourceStateAnchorVerifier992 {
    endpoint: SocketAddr,
    timeout: Duration,
    witness_key: [u8; 32],
    responder_key: [u8; 32],
}

impl TcpWsfrSourceStateAnchorVerifier992 {
    pub fn new(
        endpoint: SocketAddr,
        timeout: Duration,
        witness_key: [u8; 32],
        responder_key: [u8; 32],
    ) -> Result<Self, DurabilityError> {
        if timeout.is_zero()
            || witness_key == responder_key
            || witness_key == [0; 32]
            || responder_key == [0; 32]
            || VerifyingKey::from_bytes(&witness_key)
                .map_err(|_| invalid("WSFR source anchor witness key invalid"))?
                .is_weak()
            || VerifyingKey::from_bytes(&responder_key)
                .map_err(|_| invalid("WSFR source anchor responder key invalid"))?
                .is_weak()
        {
            return Err(invalid(
                "WSFR source anchor requires independent pinned public keys",
            ));
        }
        Ok(Self {
            endpoint,
            timeout,
            witness_key,
            responder_key,
        })
    }

    pub fn pinned_witness_key(&self) -> [u8; 32] {
        self.witness_key
    }

    pub(crate) fn pinned_responder1009(&self) -> [u8; 32] {
        self.responder_key
    }

    /// Authority-owned challenge: the owner cannot supply or select the observation.
    pub(crate) fn observe_gc_absence1009(
        &self,
        target: &WsfrGenerationReservation999,
        current: &WsfrGenerationReservation999,
        authority: &SigningKey,
    ) -> Result<Vec<u8>, DurabilityError> {
        self.observe_authority_state1009(GC_QUERY1009, target, current, authority)
    }

    pub(crate) fn observe_authority_live1009(
        &self,
        cert: &WsfrGenerationReservation999,
        authority: &SigningKey,
    ) -> Result<(), DurabilityError> {
        self.observe_authority_state1009(LIVE_QUERY1009, cert, cert, authority)
            .map(|_| ())
    }

    fn observe_authority_state1009(
        &self,
        magic: &[u8; 4],
        target: &WsfrGenerationReservation999,
        current: &WsfrGenerationReservation999,
        authority: &SigningKey,
    ) -> Result<Vec<u8>, DurabilityError> {
        let mut nonce = [0; 32];
        getrandom::fill(&mut nonce)
            .map_err(|_| invalid("WSFR GC challenge entropy unavailable"))?;
        if nonce == [0; 32] {
            return Err(invalid("WSFR GC zero challenge"));
        }
        let mut request = magic.to_vec();
        request.extend_from_slice(&nonce);
        request.extend_from_slice(&self.witness_key);
        request.extend_from_slice(&self.responder_key);
        request.extend_from_slice(&target.encode());
        request.extend_from_slice(&current.encode());
        let mut signed = GC_DOMAIN1009.to_vec();
        signed.extend_from_slice(&request);
        request.extend_from_slice(&authority.sign(&signed).to_bytes());
        let mut stream = TcpStream::connect_timeout(&self.endpoint, self.timeout)?;
        stream.set_nodelay(true)?;
        stream.set_read_timeout(Some(self.timeout))?;
        stream.set_write_timeout(Some(self.timeout))?;
        stream.write_all(&request)?;
        stream.flush()?;
        let mut header = [0_u8; 8];
        stream.read_exact(&mut header)?;
        if &header[..4] != GC_REPLY1009 {
            return Err(invalid("WSFR GC observation magic invalid"));
        }
        let len = u32::from_le_bytes(header[4..8].try_into().unwrap()) as usize;
        if len == 0 || len > MAX_RECORD {
            return Err(invalid("WSFR GC observation bound invalid"));
        }
        let mut response = vec![0; len + 64];
        stream.read_exact(&mut response)?;
        let mut observation = request;
        observation.extend_from_slice(&header);
        observation.extend_from_slice(&response);
        self.verify_authority_observation1009(
            magic,
            &observation,
            target,
            current,
            authority.verifying_key().to_bytes(),
            nonce,
        )?;
        Ok(observation)
    }

    pub(crate) fn verify_gc_observation1009(
        &self,
        observation: &[u8],
        target: &WsfrGenerationReservation999,
        current: &WsfrGenerationReservation999,
        authority: [u8; 32],
        nonce: [u8; 32],
    ) -> Result<(), DurabilityError> {
        self.verify_authority_observation1009(
            GC_QUERY1009,
            observation,
            target,
            current,
            authority,
            nonce,
        )
    }

    fn verify_authority_observation1009(
        &self,
        magic: &[u8; 4],
        observation: &[u8],
        target: &WsfrGenerationReservation999,
        current: &WsfrGenerationReservation999,
        authority: [u8; 32],
        nonce: [u8; 32],
    ) -> Result<(), DurabilityError> {
        if observation.len() < GC_QUERY_BYTES1009 + 8 + 64
            || observation.len() > MAX_GC_OBSERVATION1009
        {
            return Err(invalid("WSFR GC observation length invalid"));
        }
        let (request, reply) = observation.split_at(GC_QUERY_BYTES1009);
        if &request[..4] != magic
            || nonce == [0; 32]
            || request[4..36] != nonce
            || request[36..68] != self.witness_key
            || request[68..100] != self.responder_key
            || request[100..100 + CERT_BYTES] != target.encode()
            || request[100 + CERT_BYTES..100 + 2 * CERT_BYTES] != current.encode()
            || &reply[..4] != GC_REPLY1009
        {
            return Err(invalid("WSFR GC observation binding invalid"));
        }
        target.verify(authority)?;
        current.verify(authority)?;
        let mut signed = GC_DOMAIN1009.to_vec();
        signed.extend_from_slice(&request[..request.len() - 64]);
        strict_verify(
            authority,
            &signed,
            request[request.len() - 64..].try_into().unwrap(),
        )?;
        let len = u32::from_le_bytes(reply[4..8].try_into().unwrap()) as usize;
        if len == 0 || len > MAX_RECORD || reply.len() != 8 + len + 64 {
            return Err(invalid("WSFR GC observation record length invalid"));
        }
        let mut signed = GC_DOMAIN1009.to_vec();
        signed.extend_from_slice(request);
        signed.extend_from_slice(&reply[..reply.len() - 64]);
        strict_verify(
            self.responder_key,
            &signed,
            reply[reply.len() - 64..].try_into().unwrap(),
        )?;
        let record = SourceRecord992::decode(
            &reply[8..8 + len],
            target.source,
            self.responder_key,
            self.witness_key,
        )?;
        let state = crate::wsfr982::verify_wsfr_signed_image992(
            &record.signed_image,
            self.witness_key,
            target.source,
        )?;
        verify_authority_observation_state1009(magic, &state, target, current)
    }

    /// An authenticated, nonce-bound read of the remote serialization head.
    /// A missing or reverted remote record always fails closed.
    pub fn read_committed_head993(
        &self,
        source: WsfrSource982,
        witness_signer: &SigningKey,
    ) -> Result<WsfrSourceAnchorHead993, DurabilityError> {
        if witness_signer.verifying_key().to_bytes() != self.witness_key {
            return Err(invalid(
                "WSFR source anchor query signer is not pinned witness",
            ));
        }
        let mut nonce = [0_u8; 32];
        getrandom::fill(&mut nonce)
            .map_err(|_| invalid("WSFR source anchor query entropy unavailable"))?;
        let mut stream = TcpStream::connect_timeout(&self.endpoint, self.timeout)?;
        stream.set_nodelay(true)?;
        stream.set_read_timeout(Some(self.timeout))?;
        stream.set_write_timeout(Some(self.timeout))?;
        stream.write_all(QUERY_MAGIC)?;
        stream.write_all(&nonce)?;
        stream.write_all(&self.witness_key)?;
        let exact_source = source_bytes(source);
        stream.write_all(&exact_source)?;
        let mut challenge = b"CFMD/WSFR/WS10/QUERY/V1\0".to_vec();
        challenge.extend_from_slice(QUERY_MAGIC);
        challenge.extend_from_slice(&nonce);
        challenge.extend_from_slice(&self.witness_key);
        challenge.extend_from_slice(&exact_source);
        stream.write_all(&witness_signer.sign(&challenge).to_bytes())?;
        stream.flush()?;
        let mut header = [0_u8; 4 + 32 + 4];
        stream.read_exact(&mut header)?;
        if &header[..4] != QUERY_RESPONSE_MAGIC || header[4..36] != nonce {
            return Err(invalid("WSFR source anchor query challenge invalid"));
        }
        let length = u32::from_le_bytes(header[36..40].try_into().unwrap()) as usize;
        if length == 0 || length > MAX_RECORD {
            return Err(invalid("WSFR source anchor query length invalid"));
        }
        let mut encoded = vec![0_u8; length];
        stream.read_exact(&mut encoded)?;
        let mut signature = [0_u8; 64];
        stream.read_exact(&mut signature)?;
        let mut signed = header.to_vec();
        signed.extend_from_slice(&encoded);
        let key = VerifyingKey::from_bytes(&self.responder_key)
            .map_err(|_| invalid("WSFR source anchor query responder key malformed"))?;
        key.verify_strict(&signed, &Signature::from_bytes(&signature))
            .map_err(|_| invalid("WSFR source anchor query response signature invalid"))?;
        let record =
            SourceRecord992::decode(&encoded, source, self.responder_key, self.witness_key)?;
        Ok(WsfrSourceAnchorHead993 {
            sequence: record.sequence,
            predecessor_digest: record.predecessor_digest,
            operation_digest: record.operation_digest,
            operation_bytes: record.operation_bytes,
            signed_image: record.signed_image,
        })
    }

    pub(crate) fn read_recovery_head1010(
        &self,
        source: WsfrSource982,
        witness_signer: &SigningKey,
        local: Option<&RegistryState982>,
    ) -> Result<WsfrSourceAnchorHead993, DurabilityError> {
        if witness_signer.verifying_key().to_bytes() != self.witness_key {
            return Err(invalid("WSFR recovery query signer is not pinned witness"));
        }
        let mut nonce = [0; 32];
        getrandom::fill(&mut nonce)
            .map_err(|_| invalid("WSFR recovery query entropy unavailable"))?;
        if nonce == [0; 32] {
            return Err(invalid("WSFR recovery query zero challenge"));
        }
        let local_sequence = match local {
            Some(state) if state.last_operation1010 != [0; 32] => state
                .history1010
                .count()
                .checked_add(1)
                .ok_or_else(|| invalid("WSFR local history exhausted"))?,
            Some(_) => return Err(invalid("WSFR local checkpoint missing exact operation")),
            None => 0,
        };
        let local_image = local.map(RegistryState982::encode);
        let local_digest = local_image
            .as_ref()
            .map_or([0; 32], |image| sha256(image).0);
        let mut request = RECOVERY_QUERY1010.to_vec();
        request.extend_from_slice(&nonce);
        request.extend_from_slice(&self.witness_key);
        request.extend_from_slice(&source_bytes(source));
        request.extend_from_slice(&local_sequence.to_le_bytes());
        request.extend_from_slice(&local_digest);
        let mut signed = RECOVERY_DOMAIN1010.to_vec();
        signed.extend_from_slice(&self.responder_key);
        signed.extend_from_slice(&request);
        request.extend_from_slice(&witness_signer.sign(&signed).to_bytes());
        let mut stream = TcpStream::connect_timeout(&self.endpoint, self.timeout)?;
        stream.set_nodelay(true)?;
        stream.set_read_timeout(Some(self.timeout))?;
        stream.set_write_timeout(Some(self.timeout))?;
        stream.write_all(&request)?;
        stream.flush()?;
        let mut header = [0; 44];
        stream.read_exact(&mut header)?;
        if &header[..4] != RECOVERY_REPLY1010 || header[4..36] != nonce {
            return Err(invalid("WSFR recovery reply nonce or magic invalid"));
        }
        let length = u32::from_le_bytes(header[36..40].try_into().unwrap()) as usize;
        let count = u32::from_le_bytes(header[40..44].try_into().unwrap()) as usize;
        if length == 0 || length > MAX_RECORD || count > MAX_PROOF_HASHES {
            return Err(invalid("WSFR recovery reply bound invalid"));
        }
        let mut body = vec![0; length + count * 32];
        stream.read_exact(&mut body)?;
        let mut signature = [0; 64];
        stream.read_exact(&mut signature)?;
        let mut signed = RECOVERY_DOMAIN1010.to_vec();
        signed.extend_from_slice(&request);
        signed.extend_from_slice(&header);
        signed.extend_from_slice(&body);
        strict_verify(self.responder_key, &signed, signature)?;
        let record = SourceRecord992::decode(
            &body[..length],
            source,
            self.responder_key,
            self.witness_key,
        )?;
        let remote = crate::wsfr982::verify_wsfr_signed_image992(
            &record.signed_image,
            self.witness_key,
            source,
        )?;
        let proof: Vec<HistoryHash> = body[length..]
            .chunks_exact(32)
            .map(|chunk| chunk.try_into().unwrap())
            .collect();
        match (local, local_image) {
            (None, None) if record.sequence == 1 && proof.is_empty() => {
                let operation = decode_wsfr_operation982(&record.operation_bytes)?;
                verify_wsfr_state_extension992(
                    self.witness_key,
                    None,
                    &operation,
                    &record.signed_image,
                )?;
            }
            (Some(old), Some(_image))
                if local_sequence == record.sequence && proof.is_empty() && *old == remote => {}
            (Some(old), Some(image)) if local_sequence < record.sequence => {
                old.history1010
                    .verify_extension(&image, &remote.history1010, &proof)?;
                if local_sequence + 1 == record.sequence {
                    let mut exact = image;
                    exact.extend_from_slice(&witness_signer.sign(&exact).to_bytes());
                    if sha256(&exact).0 != record.predecessor_digest {
                        return Err(invalid("WSFR recovery one-hop predecessor mismatch"));
                    }
                    let operation = decode_wsfr_operation982(&record.operation_bytes)?;
                    verify_wsfr_state_extension992(
                        self.witness_key,
                        Some(&exact),
                        &operation,
                        &record.signed_image,
                    )?;
                }
            }
            _ => {
                return Err(invalid(
                    "WSFR recovery missing checkpoint, rollback or equal-sequence fork",
                ));
            }
        }
        Ok(WsfrSourceAnchorHead993 {
            sequence: record.sequence,
            predecessor_digest: record.predecessor_digest,
            operation_digest: record.operation_digest,
            operation_bytes: record.operation_bytes,
            signed_image: record.signed_image,
        })
    }

    pub fn commit_before_publish992(
        &self,
        operation: &SignedWsfrTransition982,
        next_signed_image: &[u8],
    ) -> Result<(), DurabilityError> {
        let operation_bytes = encode_wsfr_operation982(operation);
        if operation_bytes.len() > MAX_OPERATION || next_signed_image.len() > MAX_SNAPSHOT {
            return Err(invalid("WSFR source anchor request bound exceeded"));
        }
        let mut nonce = [0_u8; 32];
        getrandom::fill(&mut nonce)
            .map_err(|_| invalid("WSFR source anchor challenge entropy unavailable"))?;
        let mut stream = TcpStream::connect_timeout(&self.endpoint, self.timeout)?;
        stream.set_nodelay(true)?;
        stream.set_read_timeout(Some(self.timeout))?;
        stream.set_write_timeout(Some(self.timeout))?;
        stream.write_all(REQUEST_MAGIC)?;
        stream.write_all(&nonce)?;
        stream.write_all(&self.witness_key)?;
        write_payload(&mut stream, &operation_bytes)?;
        write_payload(&mut stream, next_signed_image)?;
        stream.flush()?;
        let mut ack = [0_u8; ACK_LENGTH];
        stream.read_exact(&mut ack)?;
        if &ack[..4] != RESPONSE_MAGIC
            || ack[4..36] != nonce
            || ack[44..76] != sha256(next_signed_image).0
            || ack[76..108] != sha256(&operation_bytes).0
        {
            return Err(invalid(
                "WSFR source anchor signed acknowledgement mismatch",
            ));
        }
        let key = VerifyingKey::from_bytes(&self.responder_key)
            .map_err(|_| invalid("WSFR source anchor responder key malformed"))?;
        key.verify_strict(
            &ack[..ACK_LENGTH - 64],
            &Signature::from_bytes(ack[ACK_LENGTH - 64..].try_into().unwrap()),
        )
        .map_err(|_| invalid("WSFR source anchor acknowledgement signature invalid"))?;
        if u64::from_le_bytes(ack[36..44].try_into().unwrap()) == 0 {
            return Err(invalid("WSFR source anchor zero sequence"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod cont993_crash_tests {
    use super::*;
    use crate::{WitnessReaderRegistry982, WsfrTransitionKind982};
    use std::process::{Command, Stdio};
    use std::time::Instant;

    #[test]
    fn cont993_remote_head_rejects_unsigned_witness_query() {
        let witness = SigningKey::from_bytes(&[71; 32]);
        let responder = SigningKey::from_bytes(&[72; 32]);
        let issuer = SigningKey::from_bytes(&[73; 32]);
        let source = WsfrSource982 {
            lineage: [74; 32],
            epoch: 3,
            issuer_key: issuer.verifying_key().to_bytes(),
        };
        let directory = std::env::temp_dir().join(format!(
            "cfmd-wsfr993-unauthorized-query-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
        ));
        let server = TcpWsfrSourceStateAnchorServer992::from_listener(
            TcpListener::bind("127.0.0.1:0").unwrap(),
            &directory,
            witness.verifying_key().to_bytes(),
            responder,
        )
        .unwrap();
        let mut stream = TcpStream::connect(server.local_addr().unwrap()).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        let worker = std::thread::spawn(move || server.serve_one());
        stream.write_all(QUERY_MAGIC).unwrap();
        stream.write_all(&[75; 32]).unwrap();
        stream
            .write_all(&witness.verifying_key().to_bytes())
            .unwrap();
        stream.write_all(&source_bytes(source)).unwrap();
        stream.write_all(&[0; 64]).unwrap();
        stream.flush().unwrap();
        let mut reply = [0_u8; 4];
        assert!(stream.read_exact(&mut reply).is_err());
        assert!(worker.join().unwrap().is_err());
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn cont993_sigkill_remote_ws93_before_and_after_atomic_publication() {
        let witness = SigningKey::from_bytes(&[61; 32]);
        let responder = SigningKey::from_bytes(&[62; 32]);
        let issuer = SigningKey::from_bytes(&[63; 32]);
        let source = WsfrSource982 {
            lineage: [64; 32],
            epoch: 7,
            issuer_key: issuer.verifying_key().to_bytes(),
        };
        if let Some(directory) = std::env::var_os("CFMD_WSFR993_CRASH_CHILD") {
            let directory = PathBuf::from(directory);
            let server = TcpWsfrSourceStateAnchorServer992::from_listener(
                TcpListener::bind("127.0.0.1:0").unwrap(),
                &directory,
                witness.verifying_key().to_bytes(),
                responder,
            )
            .unwrap();
            fs::write(
                directory.join("child-addr"),
                server.local_addr().unwrap().to_string(),
            )
            .unwrap();
            server.serve_one().unwrap();
            panic!("injected SIGKILL must stop responder before its acknowledgement");
        }
        for step in ["write", "sync", "rename", "dirsync"] {
            let root = std::env::temp_dir().join(format!(
                "cfmd-wsfr993-remote-crash-{step}-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos(),
            ));
            let local = root.join("witness");
            let remote = root.join("remote");
            fs::create_dir_all(&remote).unwrap();
            let mut registry = WitnessReaderRegistry982::open(&local, witness.clone()).unwrap();
            let operation =
                crate::SignedWsfrTransition982::sign(source, WsfrTransitionKind982::Open, &issuer)
                    .unwrap();
            registry.apply(operation).unwrap();
            let signed_image = fs::read(
                fs::read_dir(&local)
                    .unwrap()
                    .filter_map(Result::ok)
                    .map(|entry| entry.path())
                    .find(|path| path.extension().is_some_and(|ext| ext == "wsfr982"))
                    .unwrap(),
            )
            .unwrap();
            drop(registry);
            let mut child = Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "wsfr_state_anchor992::cont993_crash_tests::cont993_sigkill_remote_ws93_before_and_after_atomic_publication", "--nocapture"])
                .env("CFMD_WSFR993_CRASH_CHILD", &remote)
                .env("CFMD_WSFR992_ANCHOR_CRASH_STEP", step)
                .stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
            let start = Instant::now();
            while !remote.join("child-addr").exists() && start.elapsed() < Duration::from_secs(10) {
                assert!(
                    child.try_wait().unwrap().is_none(),
                    "remote process failed before TCP startup"
                );
                std::thread::sleep(Duration::from_millis(10));
            }
            let address: SocketAddr = fs::read_to_string(remote.join("child-addr"))
                .unwrap()
                .parse()
                .unwrap();
            let verifier = TcpWsfrSourceStateAnchorVerifier992::new(
                address,
                Duration::from_secs(2),
                witness.verifying_key().to_bytes(),
                responder.verifying_key().to_bytes(),
            )
            .unwrap();
            let queued = std::thread::spawn({
                let verifier = verifier.clone();
                let image = signed_image.clone();
                move || verifier.commit_before_publish992(&operation, &image)
            });
            let start = Instant::now();
            while !remote.join("source-anchor-boundary-reached").exists()
                && start.elapsed() < Duration::from_secs(10)
            {
                if child.try_wait().unwrap().is_some() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            let reached = remote.join("source-anchor-boundary-reached").exists();
            let _ = child.kill();
            child.wait().unwrap();
            assert!(reached, "remote anchor never reached {step}");
            assert!(
                queued.join().unwrap().is_err(),
                "SIGKILL must not return successful ACK"
            );
            let reopened = TcpWsfrSourceStateAnchorServer992::from_listener(
                TcpListener::bind("127.0.0.1:0").unwrap(),
                &remote,
                witness.verifying_key().to_bytes(),
                responder.clone(),
            )
            .unwrap();
            let cold_verifier = TcpWsfrSourceStateAnchorVerifier992::new(
                reopened.local_addr().unwrap(),
                Duration::from_secs(2),
                witness.verifying_key().to_bytes(),
                responder.verifying_key().to_bytes(),
            )
            .unwrap();
            let worker = std::thread::spawn(move || {
                for _ in 0..3 {
                    let _ = reopened.serve_one();
                }
            });
            let observed = cold_verifier.read_committed_head993(source, &witness);
            if matches!(step, "write" | "sync") {
                assert!(
                    observed.is_err(),
                    "unpublished remote record must be absent"
                );
            } else {
                assert_eq!(observed.unwrap().signed_image, signed_image);
            }
            cold_verifier
                .commit_before_publish992(&operation, &signed_image)
                .unwrap();
            let head = cold_verifier
                .read_committed_head993(source, &witness)
                .unwrap();
            assert_eq!(head.sequence, 1);
            assert_eq!(head.signed_image, signed_image);
            assert_eq!(head.operation_bytes, encode_wsfr_operation982(&operation));
            worker.join().unwrap();
            fs::remove_dir_all(root).unwrap();
        }
    }
}
