//! Managed Linux receiver replacement. The trusted administrator controls the
//! legacy namespace and independent serializer. Old applications run under a
//! distinct unprivileged UID and use the exclusive directory runtime lock.
//! Raw escaped descriptors, same-UID/root adversaries, physical rollback and
//! unrelated copies are outside this receiver cutover contract.
use super::*;
use std::os::unix::fs::{MetadataExt, PermissionsExt};

pub(super) const DRAINED: &str = "managed-cutover-drained1024";
const CLOSE_DOMAIN: &[u8] = b"CFMD/MANAGED-CUTOVER-CLOSE/1024/V1\0";
const DRAIN_DOMAIN: &[u8] = b"CFMD/MANAGED-CUTOVER-DRAIN/1024/V1\0";
const REPLY_DOMAIN1024: &[u8] = b"CFMD/MANAGED-CUTOVER-LIVE/1024/V1\0";
const SPEC_LEN: usize = 4 + 7 * 32 + 8 + 4 + 2 * 8 + 2 * 32;
const DRAIN_LEN: usize = 4 + 32 + 64;
const ACTIVATION_REPLY_LEN: usize = 4 + 32 + SPEC_LEN + 1 + 32 + 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ManagedCutoverPhase1024 {
    Closing,
    Drained,
    Active,
}

/// The exact one-shot replacement of one managed receiver, not replica
/// consensus. The signed frame is the authoritative image; the retired
/// receiver is retained, never merged or destructively unlinked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManagedCutoverSpec1024 {
    bytes: Vec<u8>,
}
impl ManagedCutoverSpec1024 {
    pub fn for_receiver(
        pins: &TransportLanePins1014,
        target: &TransportTargetPins1019,
        legacy: &Path,
        frame: &SignedReplicationTransportFrame,
    ) -> Result<Self, DurabilityError> {
        pins.validate()?;
        let (legacy_uid, gate, lock) = legacy_paths(legacy)?;
        let message = replication_transport_signing_message(&frame.frame)?;
        strict_verify(pins.sender_key, &message, frame.signature)?;
        if frame.frame.cluster.0 != pins.cluster
            || frame.frame.trust_epoch != pins.epoch
            || frame.frame.sender.raw() != pins.sender
            || frame.frame.sequence == 0
            || !matches!(&frame.frame.payload, ReplicationTransportPayload::PeerEvidence(peer)
                if matches!(&peer.evidence, ReplicationPeerEvidence::SourceIssue(_)))
        {
            return Err(invalid(
                "managed cutover requires the exact source transfer frame",
            ));
        }
        let ReplicationTransportPayload::PeerEvidence(peer) = &frame.frame.payload else {
            unreachable!()
        };
        let ReplicationPeerEvidence::SourceIssue(issue) = &peer.evidence else {
            unreachable!()
        };
        if issue.origin.raw() != pins.sender || issue.membership_epoch != pins.membership_epoch {
            return Err(invalid("managed cutover source membership differs"));
        }
        let resource = crate::store::owner_resource1011::resource1011;
        let mut bytes = b"MCS4".to_vec();
        for digest in [
            pins.commitment(),
            resource(legacy)?,
            resource(&gate)?,
            resource(&lock)?,
            target.authority_resource,
            target.destination,
            transport_contract_digest1014(&message, &frame.signature),
        ] {
            bytes.extend_from_slice(&digest);
        }
        bytes.extend_from_slice(&frame.frame.sequence.to_le_bytes());
        bytes.extend_from_slice(&legacy_uid.to_le_bytes());
        bytes.extend_from_slice(&issue.source_generation.to_le_bytes());
        bytes.extend_from_slice(&issue.checkpoint_revision.raw().to_le_bytes());
        bytes.extend_from_slice(&issue.manifest_root.0);
        bytes.extend_from_slice(&issue.retained_suffix_digest.0);
        Self::decode(&bytes, pins)
    }
    fn decode(bytes: &[u8], pins: &TransportLanePins1014) -> Result<Self, DurabilityError> {
        if bytes.len() != SPEC_LEN
            || &bytes[..4] != b"MCS4"
            || array::<32>(bytes, 4) != pins.commitment()
            || (0..7).any(|i| array::<32>(bytes, 4 + 32 * i) == ZERO)
            || number(bytes, 4 + 7 * 32) == 0
            || u32::from_le_bytes(array(bytes, 236)) == 0
            || number(bytes, 240) == 0
            || number(bytes, 248) == 0
            || array::<32>(bytes, 256) == ZERO
            || array::<32>(bytes, 288) == ZERO
        {
            return Err(invalid("managed cutover scope shape or lane differs"));
        }
        Ok(Self {
            bytes: bytes.to_vec(),
        })
    }
    pub fn legacy_resource(&self) -> [u8; 32] {
        array(&self.bytes, 36)
    }
    fn gate_resource(&self) -> [u8; 32] {
        array(&self.bytes, 68)
    }
    fn lock_resource(&self) -> [u8; 32] {
        array(&self.bytes, 100)
    }
    pub fn authority_resource(&self) -> [u8; 32] {
        array(&self.bytes, 132)
    }
    pub fn destination(&self) -> [u8; 32] {
        array(&self.bytes, 164)
    }
    pub fn frame_digest(&self) -> [u8; 32] {
        array(&self.bytes, 196)
    }
    pub fn sequence(&self) -> u64 {
        number(&self.bytes, 228)
    }
    pub fn legacy_uid(&self) -> u32 {
        u32::from_le_bytes(array(&self.bytes, 236))
    }
    pub(crate) fn verify_frame1024(
        &self,
        frame: &SignedReplicationTransportFrame,
    ) -> Result<(), DurabilityError> {
        let ReplicationTransportPayload::PeerEvidence(peer) = &frame.frame.payload else {
            return Err(invalid("managed cutover source frame required"));
        };
        let ReplicationPeerEvidence::SourceIssue(issue) = &peer.evidence else {
            return Err(invalid("managed cutover original issue required"));
        };
        if self.sequence() != frame.frame.sequence
            || self.frame_digest()
                != transport_contract_digest1014(
                    &replication_transport_signing_message(&frame.frame)?,
                    &frame.signature,
                )
            || number(&self.bytes, 240) != issue.source_generation
            || number(&self.bytes, 248) != issue.checkpoint_revision.raw()
            || array::<32>(&self.bytes, 256) != issue.manifest_root.0
            || array::<32>(&self.bytes, 288) != issue.retained_suffix_digest.0
        {
            return Err(invalid("managed cutover original generation differs"));
        }
        Ok(())
    }
    fn verify_legacy_image(&self, legacy: &Path) -> Result<(), DurabilityError> {
        // No root-side traversal of legacy-controlled symlink or special files.
        for entry in fs::read_dir(legacy)? {
            let kind = entry?.file_type()?;
            if !kind.is_file() && !kind.is_dir() {
                return Err(invalid("managed legacy image contains nonregular member"));
            }
        }
        crate::store::verify_original_generation_image1024(
            legacy,
            number(&self.bytes, 240),
            kernel_types::RevisionId::new(number(&self.bytes, 248)),
            kernel_auth::Sha256Digest(array(&self.bytes, 256)),
            kernel_auth::Sha256Digest(array(&self.bytes, 288)),
        )
    }
    fn verify_roster(&self, roster: &[TransportTargetPins1019]) -> Result<(), DurabilityError> {
        if roster.len() != 1
            || roster[0].authority_resource != self.authority_resource()
            || roster[0].destination != self.destination()
        {
            return Err(invalid(
                "managed cutover requires one exact pinned destination",
            ));
        }
        Ok(())
    }
    fn verify_proposal(
        &self,
        proposal: &TransportSequenceProposal1014,
    ) -> Result<(), DurabilityError> {
        if !proposal.is_target()
            || proposal.sequence() != self.sequence()
            || proposal.previous() != ZERO
            || proposal.frame_digest() != self.frame_digest()
        {
            return Err(invalid("managed cutover rejects all other lane operations"));
        }
        Ok(())
    }
}

/// A root-owned, non-writable ancestor is the actual pathname admission
/// boundary. Retain the exact old runtime lock for the serializer lifetime.
fn legacy_paths(legacy: &Path) -> Result<(u32, PathBuf, PathBuf), DurabilityError> {
    if !legacy.is_absolute() || fs::canonicalize(legacy)? != legacy {
        return Err(invalid("managed legacy receiver must be canonical"));
    }
    let gate = legacy
        .parent()
        .ok_or_else(|| invalid("managed legacy receiver needs private gate"))?
        .to_owned();
    let m = fs::symlink_metadata(legacy)?;
    if !m.is_dir() || m.uid() == 0 {
        return Err(invalid(
            "managed legacy receiver needs dedicated nonroot owner",
        ));
    }
    let uid = m.uid();
    for (i, p) in gate.ancestors().enumerate() {
        let m = fs::symlink_metadata(p)?;
        if !m.is_dir()
            || m.uid() != 0
            || (m.mode() & 0o022 != 0 && !(i > 0 && m.mode() & 0o1000 != 0))
        {
            return Err(invalid("managed legacy gate has untrusted namespace"));
        }
    }
    // Sealing a shared administrator directory is never a valid cutover.
    let name = legacy
        .file_name()
        .ok_or_else(|| invalid("managed legacy receiver needs name"))?;
    for entry in fs::read_dir(&gate)? {
        if entry?.file_name() != name {
            return Err(invalid(
                "managed legacy gate must contain only the pinned receiver",
            ));
        }
    }
    let lock = legacy.join(".cfmd-durability.lock");
    let m = fs::symlink_metadata(&lock)?;
    if !m.is_file()
        || m.file_type().is_symlink()
        || m.uid() != uid
        || m.nlink() != 1
        || m.len() != 0
    {
        return Err(invalid(
            "managed legacy receiver lock is not original dedicated lock",
        ));
    }
    Ok((uid, gate, lock))
}

pub(super) struct ManagedCutover1024 {
    spec: ManagedCutoverSpec1024,
    legacy: PathBuf,
    closing: Vec<u8>,
    drain: Option<File>,
}
impl ManagedCutover1024 {
    fn verify_paths(&self, sealed: bool) -> Result<(PathBuf, PathBuf), DurabilityError> {
        let (uid, gate, lock) = legacy_paths(&self.legacy)?;
        let resource = crate::store::owner_resource1011::resource1011;
        if uid != self.spec.legacy_uid()
            || resource(&self.legacy)? != self.spec.legacy_resource()
            || resource(&gate)? != self.spec.gate_resource()
            || resource(&lock)? != self.spec.lock_resource()
            || (sealed && fs::symlink_metadata(&gate)?.mode() & 0o777 != 0o700)
        {
            return Err(invalid("managed legacy receiver namespace or seal changed"));
        }
        Ok((gate, lock))
    }
    fn acquire_drain(&self, seal: bool) -> Result<File, DurabilityError> {
        let (gate, lock) = self.verify_paths(!seal)?;
        if seal {
            let handle = File::open(&gate)?;
            let before = fs::symlink_metadata(&gate)?;
            let pinned = handle.metadata()?;
            if (before.dev(), before.ino()) != (pinned.dev(), pinned.ino()) {
                return Err(invalid("managed legacy gate replaced"));
            }
            handle.set_permissions(fs::Permissions::from_mode(0o700))?;
            handle.sync_all()?;
            File::open(
                gate.parent()
                    .ok_or_else(|| invalid("managed gate parent missing"))?,
            )?
            .sync_all()?;
        }
        self.verify_paths(true)?;
        let handle = OpenOptions::new().read(true).write(true).open(&lock)?;
        let named = fs::symlink_metadata(&lock)?;
        let pinned = handle.metadata()?;
        if (named.dev(), named.ino()) != (pinned.dev(), pinned.ino()) {
            return Err(invalid("managed legacy writer lock replaced"));
        }
        handle
            .try_lock()
            .map_err(|_| invalid("managed legacy writers not drained"))?;
        self.verify_paths(true)?;
        self.spec.verify_legacy_image(&self.legacy)?;
        self.verify_paths(true)?;
        Ok(handle)
    }
    fn verify_drained(
        &self,
        dir: &Path,
        pins: &TransportLanePins1014,
    ) -> Result<(), DurabilityError> {
        let handle = self
            .drain
            .as_ref()
            .ok_or_else(|| invalid("managed legacy writers not drained"))?;
        let (_, lock) = self.verify_paths(true)?;
        let held = handle.metadata()?;
        let named = fs::symlink_metadata(lock)?;
        if (held.dev(), held.ino()) != (named.dev(), named.ino()) {
            return Err(invalid("managed legacy writer lock changed"));
        }
        self.verify_closing(dir, pins)?;
        self.verify_drain_record(dir, pins)
    }
    fn verify_closing(
        &self,
        dir: &Path,
        pins: &TransportLanePins1014,
    ) -> Result<(), DurabilityError> {
        let mut expected = pins.bytes();
        expected.extend_from_slice(&self.closing);
        if read_exact_file(&dir.join(PINS), expected.len())? != expected {
            return Err(invalid("managed cutover immutable closing record changed"));
        }
        Ok(())
    }
    fn verify_drain_record(
        &self,
        dir: &Path,
        pins: &TransportLanePins1014,
    ) -> Result<(), DurabilityError> {
        let bytes = read_exact_file(&dir.join(DRAINED), DRAIN_LEN)?;
        if &bytes[..4] != b"MCD4" || array::<32>(&bytes, 4) != sha256(&self.closing).0 {
            return Err(invalid("managed cutover drain predecessor differs"));
        }
        verify(
            DRAIN_DOMAIN,
            &bytes[..36],
            array(&bytes, 36),
            pins.authority_key,
        )
    }
    fn verify_state(&self, state: &LaneState) -> Result<(), DurabilityError> {
        if self.drain.is_none() && state.index != 0 {
            return Err(invalid("managed transport advanced before drain"));
        }
        if state.index > 2 || state.committed.len() > 1 || state.prepared.len() > 1 {
            return Err(invalid("managed cutover lane contains other transitions"));
        }
        for record in state.committed.values().chain(state.prepared.values()) {
            self.spec.verify_proposal(&record.proposal)?;
        }
        Ok(())
    }
    fn phase(&self, state: &LaneState) -> ManagedCutoverPhase1024 {
        if self.drain.is_none() {
            ManagedCutoverPhase1024::Closing
        } else if state.committed_head != ZERO {
            ManagedCutoverPhase1024::Active
        } else {
            ManagedCutoverPhase1024::Drained
        }
    }
}

impl TransportSequenceLedger1014 {
    /// Administrator-only provisioning: no caller-supplied drain flag, no
    /// remote mutation RPC, no local target journal can provision this state.
    pub fn provision_managed_target1024(
        dir: &Path,
        pins: TransportLanePins1014,
        signer: SigningKey,
        roster: Vec<TransportTargetPins1019>,
        spec: ManagedCutoverSpec1024,
        legacy: &Path,
    ) -> Result<Self, DurabilityError> {
        spec.verify_roster(&roster)?;
        ManagedCutoverSpec1024::decode(&spec.bytes, &pins)?;
        let mut closing = spec.bytes.clone();
        closing.extend_from_slice(&sign(CLOSE_DOMAIN, &spec.bytes, &signer));
        let cutover = ManagedCutover1024 {
            spec,
            legacy: legacy.to_owned(),
            closing,
            drain: None,
        };
        cutover.verify_paths(false)?;
        // Mode and signed Closing are one immutable genesis publication. A
        // missing drain record never turns this into an ordinary lane, even
        // before any transport event exists.
        let mut ledger = Self::provision_with_targets_inner1024(
            dir,
            pins,
            signer,
            roster,
            Some(&cutover.closing),
        )?;
        ledger.cutover1024 = Some(cutover);
        Ok(ledger)
    }
    /// Explicit reattachment requires original signed closing state. Neither
    /// missing records nor missing namespace is re-provisioned on restart.
    pub fn open_managed_target1024(
        dir: &Path,
        pins: TransportLanePins1014,
        signer: SigningKey,
        roster: Vec<TransportTargetPins1019>,
        spec: ManagedCutoverSpec1024,
        legacy: &Path,
    ) -> Result<Self, DurabilityError> {
        spec.verify_roster(&roster)?;
        ManagedCutoverSpec1024::decode(&spec.bytes, &pins)?;
        let mut closing = spec.bytes.clone();
        closing.extend_from_slice(&sign(CLOSE_DOMAIN, &spec.bytes, &signer));
        let mut ledger =
            Self::open_with_targets_inner1024(dir, pins, signer, roster, Some(&closing))?;
        let mut cutover = ManagedCutover1024 {
            spec,
            legacy: legacy.to_owned(),
            closing,
            drain: None,
        };
        cutover.verify_paths(false)?;
        match fs::symlink_metadata(dir.join(DRAINED)) {
            Ok(_) => {
                cutover.verify_drain_record(dir, &pins)?;
                cutover.drain = Some(cutover.acquire_drain(false)?);
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
        }
        cutover.verify_state(&ledger.state)?;
        ledger.cutover1024 = Some(cutover);
        Ok(ledger)
    }
    /// A busy old runtime leaves the namespace sealed and Closing state intact.
    pub fn try_drain_managed_target1024(&mut self) -> Result<(), DurabilityError> {
        self.check()?;
        let c = self
            .cutover1024
            .as_mut()
            .ok_or_else(|| invalid("managed cutover not provisioned"))?;
        if c.drain.is_some() {
            return c.verify_drained(&self.dir, &self.pins);
        }
        if self.state.index != 0 {
            return Err(invalid("managed cutover drain after transport advancement"));
        }
        c.verify_closing(&self.dir, &self.pins)?;
        let handle = c.acquire_drain(true)?;
        let mut bytes = b"MCD4".to_vec();
        bytes.extend_from_slice(&sha256(&c.closing).0);
        let signature = sign(DRAIN_DOMAIN, &bytes, &self.signer);
        bytes.extend_from_slice(&signature);
        if let Err(e) = durable_new(&self.dir, DRAINED, &bytes) {
            self.poisoned = true;
            return Err(e);
        }
        c.drain = Some(handle);
        c.verify_drained(&self.dir, &self.pins)
    }
    pub(super) fn check_managed_proposal1024(
        &self,
        p: &TransportSequenceProposal1014,
    ) -> Result<(), DurabilityError> {
        if let Some(c) = &self.cutover1024 {
            c.verify_drained(&self.dir, &self.pins)?;
            c.spec.verify_proposal(p)?;
        }
        Ok(())
    }
    pub(super) fn check_managed_commit1024(&self) -> Result<(), DurabilityError> {
        if let Some(c) = &self.cutover1024 {
            c.verify_drained(&self.dir, &self.pins)?;
            c.verify_state(&self.state)?;
        }
        Ok(())
    }
    pub(super) fn observe_managed_target1024(
        &self,
        q: &TransportSequenceQuery1014,
    ) -> Result<Vec<u8>, DurabilityError> {
        self.check()?;
        let c = self
            .cutover1024
            .as_ref()
            .ok_or_else(|| invalid("managed cutover not provisioned"))?;
        let q = TransportSequenceQuery1014::decode(q.encode(), &self.pins)?;
        q.verify_receiver1015(&self.pins)?;
        if q.sequence() != c.spec.sequence() {
            return Err(invalid("managed cutover query slot differs"));
        }
        c.verify_closing(&self.dir, &self.pins)?;
        if c.drain.is_some() {
            c.verify_drained(&self.dir, &self.pins)?;
        }
        c.verify_state(&self.state)?;
        self.observe(&q)?;
        let phase = c.phase(&self.state);
        let mut b = b"MCA4".to_vec();
        b.extend_from_slice(&sha256(q.encode()).0);
        b.extend_from_slice(&c.spec.bytes);
        b.push(match phase {
            ManagedCutoverPhase1024::Closing => 1,
            ManagedCutoverPhase1024::Drained => 2,
            ManagedCutoverPhase1024::Active => 3,
        });
        b.extend_from_slice(&self.state.committed_head);
        let signature = sign(REPLY_DOMAIN1024, &b, &self.signer);
        b.extend_from_slice(&signature);
        Ok(b)
    }
}

#[derive(Debug)]
pub struct ManagedCutoverObservation1024 {
    pub spec: ManagedCutoverSpec1024,
    pub phase: ManagedCutoverPhase1024,
    pub committed_head: [u8; 32],
}
impl ManagedCutoverObservation1024 {
    fn decode(
        b: &[u8],
        q: &TransportSequenceQuery1014,
        pins: &TransportLanePins1014,
    ) -> Result<Self, DurabilityError> {
        if b.len() != ACTIVATION_REPLY_LEN
            || &b[..4] != b"MCA4"
            || array::<32>(b, 4) != sha256(q.encode()).0
        {
            return Err(invalid("managed cutover fresh query reply shape"));
        }
        verify(
            REPLY_DOMAIN1024,
            &b[..b.len() - 64],
            array(b, b.len() - 64),
            pins.authority_key,
        )?;
        let spec = ManagedCutoverSpec1024::decode(&b[36..36 + SPEC_LEN], pins)?;
        let phase = match b[36 + SPEC_LEN] {
            1 => ManagedCutoverPhase1024::Closing,
            2 => ManagedCutoverPhase1024::Drained,
            3 => ManagedCutoverPhase1024::Active,
            _ => return Err(invalid("managed cutover phase")),
        };
        let committed_head = array(b, 37 + SPEC_LEN);
        if spec.sequence() != q.sequence()
            || (phase == ManagedCutoverPhase1024::Active) != (committed_head != ZERO)
        {
            return Err(invalid("managed cutover phase or committed slot differs"));
        }
        if q.checkpoint().0 != 0
            && (phase != ManagedCutoverPhase1024::Active
                || q.checkpoint() != (spec.sequence(), committed_head))
        {
            return Err(invalid(
                "managed cutover does not recognize local committed head",
            ));
        }
        Ok(Self {
            spec,
            phase,
            committed_head,
        })
    }
}
impl TcpTransportSequenceClient1014 {
    pub fn observe_managed_target1024(
        &self,
        q: &TransportSequenceQuery1014,
    ) -> Result<ManagedCutoverObservation1024, DurabilityError> {
        let mut request = b"TAQ4".to_vec();
        request.extend_from_slice(q.encode());
        ManagedCutoverObservation1024::decode(
            &self.exchange(&request, ACTIVATION_REPLY_LEN)?,
            q,
            &self.pins,
        )
    }
}
