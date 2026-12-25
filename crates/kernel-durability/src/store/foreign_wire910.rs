use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::replication::{ReplicationSourceIssue834, SignedReplicationPeerEvidence};
use crate::runtime::DurabilityError;
use crate::{
    IndependentSourceWitness979, ReceiverWitnessEnrollment980, ReplicationPeerAuthPolicy,
    WsfrReadSession983, WsfrSource982, WsfrSourceExportSession985,
};
use crate::{
    ReplicationTransportIngress, ReplicationTransportPayload, SignedReplicationTransportFrame,
};
use crate::{
    TcpTransportSequenceClient1014, TransportSequenceAdmission1017, TransportSequencePhase1014,
    TransportSequenceQuery1014, TransportSequenceRecord1014, TransportTargetObservation1014,
    TransportTargetPins1019,
};
use ed25519_dalek::{Signer, SigningKey};
use kernel_auth::TrustRootSet;

use super::file_io::sync_directory;
use super::generation_layout::{
    manifest_path, native_causal_path, parse_checkpoint_chunk_generation,
};
use super::manifest::{
    immutable_files833, immutable_root_file833, immutable_root_prefix833, issued_root833,
    read_current_manifest,
};
use super::owner_resource1011::{
    PreparedTarget1013, SourceCustody1011, completion1011, context1011, destination1011,
    peer_contract1011, resource1011, target_completion1013, transport_contract1011,
};
use super::{DurableRevisionStore, SourceIssuedCheckpointLineage457};

const WIRE_MAGIC: &[u8; 8] = b"CFMDW910";
const MAX_SOURCE_FILES: usize = 8192;
const MAX_FILE_BYTES: u64 = 64 * 1024 * 1024 * 1024;
const MAX_TOTAL_BYTES: u64 = 256 * 1024 * 1024 * 1024;

fn invalid(reason: &'static str) -> DurabilityError {
    DurabilityError::Protocol { offset: 0, reason }
}

#[cfg(all(test, target_os = "linux"))]
fn strict_crash1020(point: &str) {
    if std::env::var("CFMD_CONT1020_CRASH").ok().as_deref() == Some(point) {
        let _ = std::process::Command::new("kill")
            .arg("-9")
            .arg(std::process::id().to_string())
            .status();
        std::process::abort();
    }
}

const STRICT_TARGET_MARKER1022: &str = ".cfmd-strict-target1022";

fn marker_bytes1022(
    execution: [u8; 32],
    intent: crate::wsfr_generation999::TargetIntent1013,
) -> [u8; 68] {
    let mut bytes = [0; 68];
    bytes[..4].copy_from_slice(b"STM2");
    bytes[4..36].copy_from_slice(&execution);
    bytes[36..].copy_from_slice(&intent.commitment(execution));
    bytes
}

fn write_marker1022(
    stage: &Path,
    execution: [u8; 32],
    intent: crate::wsfr_generation999::TargetIntent1013,
) -> Result<(), DurabilityError> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(stage.join(STRICT_TARGET_MARKER1022))?;
    file.write_all(&marker_bytes1022(execution, intent))?;
    file.sync_all()?;
    sync_directory(stage)?;
    Ok(())
}

fn verify_marker1022(
    stage: &Path,
    execution: [u8; 32],
    intent: crate::wsfr_generation999::TargetIntent1013,
) -> Result<(), DurabilityError> {
    let path = stage.join(STRICT_TARGET_MARKER1022);
    let meta = fs::symlink_metadata(&path)?;
    if !meta.is_file() || meta.file_type().is_symlink() || meta.len() != 68 {
        return Err(invalid("strict target marker shape differs"));
    }
    let mut file = File::open(path)?;
    let mut bytes = [0; 68];
    file.read_exact(&mut bytes)?;
    if bytes != marker_bytes1022(execution, intent) {
        return Err(invalid(
            "strict target marker differs from execution intent",
        ));
    }
    Ok(())
}

fn generation_file(name: &str, generation: u64) -> bool {
    if name == format!("manifest-{generation:020}.cfmf")
        || name == format!("causal-{generation:020}.cfna")
        || name == format!("checkpoint-{generation:020}.cfcp")
        || name == format!("metadata-{generation:020}.cfdm")
        || name == format!("prepared-{generation:020}.cfpc")
        || name == format!("realization-{generation:020}.cfpr")
    {
        return true;
    }
    parse_checkpoint_chunk_generation(name) == Some(generation)
        || super::generation_layout::parse_metadata_page_generation1031(name) == Some(generation)
}

/// Receiver-private proof of a fully parsed, digest-checked, fsynced wire
/// source. Construction is confined to the receiving wire decoder.
pub struct VerifiedWireSource972<'a> {
    session: &'a WsfrReadSession983,
    binding: &'a crate::wsfr_generation999::ExecutionBinding1011,
    destination: [u8; 32],
    intent: RefCell<Option<PreparedTarget1013>>,
    path: PathBuf,
    issue: ReplicationSourceIssue834,
    target: PathBuf,
    publication: RefCell<Option<Publication1011>>,
    strict: Option<&'a StrictTargetExecution1020<'a>>,
    #[cfg(unix)]
    identity: (u64, u64),
}

struct Publication1011 {
    #[cfg(unix)]
    directory: File,
}

impl Publication1011 {
    fn pin(target: &Path) -> Result<Self, DurabilityError> {
        let meta = fs::symlink_metadata(target)?;
        if !meta.is_dir() || meta.file_type().is_symlink() {
            return Err(invalid("wire target is not a real directory"));
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            let directory = File::open(target)?;
            let pinned = directory.metadata()?;
            if !pinned.is_dir() || (meta.dev(), meta.ino()) != (pinned.dev(), pinned.ino()) {
                return Err(invalid("wire target changed while pinning"));
            }
            Ok(Self { directory })
        }
        #[cfg(not(unix))]
        Ok(Self {})
    }

    fn verify(
        &self,
        target: &Path,
        issue: &ReplicationSourceIssue834,
    ) -> Result<(), DurabilityError> {
        let meta = fs::symlink_metadata(target)?;
        if !meta.is_dir() || meta.file_type().is_symlink() {
            return Err(invalid("wire target no longer present"));
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            let pinned = self.directory.metadata()?;
            if (meta.dev(), meta.ino()) != (pinned.dev(), pinned.ino()) {
                return Err(invalid("wire target directory was substituted"));
            }
        }
        verify_original_generation_image1024(
            target,
            issue.source_generation,
            issue.checkpoint_revision,
            issue.manifest_root,
            issue.retained_suffix_digest,
        )
    }
}

/// Shared read-only original-image check. Managed cutover runs it under the
/// sealed legacy directory's exclusive runtime lock before any admission.
pub(crate) fn verify_original_generation_image1024(
    target: &Path,
    generation: u64,
    revision: kernel_types::RevisionId,
    manifest_root: kernel_auth::Sha256Digest,
    suffix_digest: kernel_auth::Sha256Digest,
) -> Result<(), DurabilityError> {
    let manifest = read_current_manifest(target)?;
    if manifest.generation != generation
        || manifest.base_revision != revision
        || issued_root833(target, manifest.generation)? != manifest_root
    {
        return Err(invalid("wire target no longer matches exact source root"));
    }
    let mut suffix = File::open(native_causal_path(target, manifest.generation))?;
    let mut digest = Sha256::new();
    let mut limited = Read::by_ref(&mut suffix).take(MAX_FILE_BYTES + 1);
    let mut buffer = [0u8; 64 * 1024];
    let mut length = 0u64;
    loop {
        let count = limited.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        length += count as u64;
        digest.update(&buffer[..count]);
    }
    if length > MAX_FILE_BYTES || digest.finalize()[..] != suffix_digest.0 {
        return Err(invalid(
            "wire target no longer matches exact retained suffix",
        ));
    }
    Ok(())
}

impl<'a> VerifiedWireSource972<'a> {
    fn mint(
        incoming: &IncomingSource910,
        issue: &ReplicationSourceIssue834,
        target: &Path,
        session: &'a WsfrReadSession983,
        binding: &'a crate::wsfr_generation999::ExecutionBinding1011,
        destination: [u8; 32],
    ) -> Self {
        Self {
            path: incoming.path.clone(),
            issue: *issue,
            target: target.to_owned(),
            publication: RefCell::new(None),
            session,
            binding,
            destination,
            intent: RefCell::new(None),
            strict: None,
            #[cfg(unix)]
            identity: incoming.identity,
        }
    }

    pub(super) fn matches(&self, directory: &Path, issue: &ReplicationSourceIssue834) -> bool {
        if self.path != directory || self.issue != *issue {
            return false;
        }
        let Ok(metadata) = fs::symlink_metadata(directory) else {
            return false;
        };
        if !metadata.is_dir() || metadata.file_type().is_symlink() {
            return false;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if (metadata.dev(), metadata.ino()) != self.identity {
                return false;
            }
        }
        true
    }

    pub(super) fn require_target1011(&self, target: &Path) -> Result<(), DurabilityError> {
        if self.target != target || self.publication.borrow().is_some() {
            return Err(invalid("wire proof has wrong or consumed destination"));
        }
        Ok(())
    }

    pub(super) fn retain_stage_for_intent1021(&self) -> bool {
        self.strict.is_some()
    }

    pub(super) fn prepare_publication1013(
        &self,
        staging: &Path,
        target: &Path,
        issue: &ReplicationSourceIssue834,
        parent: [u8; 24],
        stage: [u8; 24],
    ) -> Result<(), DurabilityError> {
        self.require_target1011(target)?;
        if self.issue != *issue || self.intent.borrow().is_some() {
            return Err(invalid("wire target intent source or phase changed"));
        }
        if self.strict.is_some() {
            let pinned = cfmd_atomic_publish::PinnedDirectory1013::open(staging)?;
            if pinned.identity() != stage || destination1011(target)? != self.destination {
                return Err(invalid("strict marker staging identity differs"));
            }
            let intent =
                super::owner_resource1011::target_intent1013(self.destination, stage, issue);
            write_marker1022(staging, self.binding.digest1012(), intent)?;
            pinned.verify_path(staging)?;
        }
        let prepared = PreparedTarget1013::prepare(
            self.session,
            self.binding,
            staging,
            target,
            issue,
            self.destination,
            parent,
            stage,
        )?;
        if let Some(strict) = self.strict {
            #[cfg(all(test, target_os = "linux"))]
            strict_crash1020("intent");
            strict.reserve(
                self.session,
                self.binding,
                &prepared,
                staging,
                target,
                issue,
            )?;
        }
        *self.intent.borrow_mut() = Some(prepared);
        Ok(())
    }

    pub(super) fn record_publication1011(
        &self,
        target: &Path,
        issue: &ReplicationSourceIssue834,
    ) -> Result<(), DurabilityError> {
        self.require_target1011(target)?;
        if self.issue != *issue {
            return Err(invalid("wire publication source mismatch"));
        }
        self.intent
            .borrow()
            .as_ref()
            .ok_or_else(|| invalid("wire publication lacks pre-rename intent"))?
            .verify(target, issue)?;
        if self.strict.is_some() {
            let intent = self
                .intent
                .borrow()
                .as_ref()
                .ok_or_else(|| invalid("strict marker intent missing"))?
                .intent;
            verify_marker1022(target, self.binding.digest1012(), intent)?;
        }
        let proof = Publication1011::pin(target)?;
        proof.verify(target, issue)?;
        *self.publication.borrow_mut() = Some(proof);
        Ok(())
    }

    fn require_publication1011(&self) -> Result<(), DurabilityError> {
        self.intent
            .borrow()
            .as_ref()
            .ok_or_else(|| invalid("wire publication lacks pre-rename intent"))?
            .verify(&self.target, &self.issue)?;
        if self.strict.is_some() {
            let intent = self
                .intent
                .borrow()
                .as_ref()
                .ok_or_else(|| invalid("strict marker intent missing"))?
                .intent;
            verify_marker1022(&self.target, self.binding.digest1012(), intent)?;
        }
        self.publication
            .borrow()
            .as_ref()
            .ok_or_else(|| invalid("wire installer returned without verified target publication"))?
            .verify(&self.target, &self.issue)
    }
}

/// Trusted target-side executor. The embedding service owns all signing keys and the
/// destination namespace; these keys must not be made available to an untrusted
/// caller. No RPC accepts a caller's alleged publication result. This type alone
/// is not an OS key isolation boundary or a cross-host fence.
pub struct StrictTargetCustodian1020 {
    client: TcpTransportSequenceClient1014,
    roster: Vec<TransportTargetPins1019>,
    receiver: SigningKey,
    signer: SigningKey,
    readers: BTreeMap<[u8; 32], SigningKey>,
}
impl StrictTargetCustodian1020 {
    pub fn new(
        client: TcpTransportSequenceClient1014,
        roster: Vec<TransportTargetPins1019>,
        receiver: SigningKey,
        signer: SigningKey,
        reader_keys: Vec<SigningKey>,
    ) -> Result<Self, DurabilityError> {
        client.pins.validate()?;
        crate::transport_sequence1014::validate_roster1019(&client.pins, &roster)?;
        if roster.is_empty()
            || receiver.verifying_key().to_bytes() != client.pins.receiver_key
            || signer.verifying_key().to_bytes() != client.pins.custodian_key
        {
            return Err(invalid(
                "target custodian keys or roster differ from provisioning",
            ));
        }
        let mut readers = BTreeMap::new();
        for key in reader_keys {
            if readers
                .insert(key.verifying_key().to_bytes(), key)
                .is_some()
            {
                return Err(invalid("duplicate target reader key"));
            }
        }
        let expected = roster
            .iter()
            .map(|p| p.wsfr.principal)
            .collect::<BTreeSet<_>>();
        if readers.keys().copied().collect::<BTreeSet<_>>() != expected {
            return Err(invalid("target custodian must own exact reader key roster"));
        }
        Ok(Self {
            client,
            roster,
            receiver,
            signer,
            readers,
        })
    }
    fn reader_for1021(
        &self,
        admin: &TransportTargetPins1019,
    ) -> Result<&SigningKey, DurabilityError> {
        self.readers
            .get(&admin.wsfr.principal)
            .ok_or_else(|| invalid("target custodian reader missing"))
    }
    /// Provision only an authority resource in the configured roster.
    pub fn provision_receiver1021(
        &self,
        authority: &mut DurableRevisionStore,
    ) -> Result<(), DurabilityError> {
        let resource = resource1011(
            authority
                .directory()
                .ok_or_else(|| invalid("target custody requires authority directory"))?,
        )?;
        if !self.roster.iter().any(|p| p.authority_resource == resource) {
            return Err(invalid("target custody authority is not provisioned"));
        }
        authority.durably_provision_transport_lane1015(&self.client, &self.receiver)
    }

    /// Reattach an already provisioned authority. Never provision from an
    /// absent local genesis; the exact retained checkpoint must be recognized
    /// by the independent serializer even when it has a later pending slot.
    pub fn reattach_receiver1022(
        &self,
        authority: &DurableRevisionStore,
    ) -> Result<(), DurabilityError> {
        let pins = self.client.pins;
        let resource = resource1011(
            authority
                .directory()
                .ok_or_else(|| invalid("target custody requires authority directory"))?,
        )?;
        if !self.roster.iter().any(|p| p.authority_resource == resource)
            || !authority.replication.strict_transport1015()
            || authority
                .replication
                .transport_lane_pins1015(pins.epoch, crate::ReplicaId::new(pins.sender))
                != Some(pins)
        {
            return Err(invalid(
                "strict reattach requires existing exact lane provisioning",
            ));
        }
        let query = match authority
            .replication
            .transport_checkpoint1015(pins.epoch, crate::ReplicaId::new(pins.sender))
        {
            Some(record) => TransportSequenceQuery1014::from_checkpoint(
                &pins,
                record.proposal.sequence(),
                record,
                &self.receiver,
            )?,
            None => TransportSequenceQuery1014::new(&pins, 1, &self.receiver)?,
        };
        self.client.observe(&query)?;
        Ok(())
    }

    /// Fresh independent managed-receiver activation. The service supplies its
    /// actual namespace and local checkpoint, not a caller's mode flag. After
    /// activation the exclusive native runtime ownership is the write permit.
    #[cfg(target_os = "linux")]
    pub fn require_managed_cutover1024(
        &self,
        authority_path: &Path,
        target: &Path,
        signed: &SignedReplicationTransportFrame,
        authority: Option<&DurableRevisionStore>,
        custody_uid: u32,
        active: bool,
    ) -> Result<crate::ManagedCutoverSpec1024, DurabilityError> {
        let pins = self.client.pins;
        let authority_resource = resource1011(authority_path)?;
        let destination = destination1011(target)?;
        let checkpoint = authority.and_then(|a| {
            a.replication
                .transport_checkpoint1015(pins.epoch, crate::ReplicaId::new(pins.sender))
        });
        if authority.is_some_and(|a| a.directory() != Some(authority_path)) {
            return Err(invalid("managed cutover local authority path differs"));
        }
        let frame_digest = transport_contract1011(signed)?;
        if active
            && checkpoint.is_none_or(|r| {
                r.phase != TransportSequencePhase1014::TargetCommitted
                    || r.proposal.sequence() != signed.frame.sequence
                    || r.proposal.frame_digest() != frame_digest
            })
        {
            return Err(invalid(
                "managed serving requires exact local committed target",
            ));
        }
        let query = match checkpoint {
            Some(r) => TransportSequenceQuery1014::from_checkpoint(
                &pins,
                signed.frame.sequence,
                r,
                &self.receiver,
            )?,
            None => TransportSequenceQuery1014::new(&pins, signed.frame.sequence, &self.receiver)?,
        };
        let observation = self.client.observe_managed_target1024(&query)?;
        let spec = &observation.spec;
        spec.verify_frame1024(signed)?;
        if observation.phase == crate::ManagedCutoverPhase1024::Closing
            || (active && observation.phase != crate::ManagedCutoverPhase1024::Active)
            || spec.legacy_uid() == custody_uid
            || custody_uid == 0
            || spec.authority_resource() != authority_resource
            || spec.destination() != destination
            || spec.sequence() != signed.frame.sequence
            || spec.frame_digest() != frame_digest
        {
            return Err(invalid(
                "managed cutover independent scope or activation differs",
            ));
        }
        Ok(observation.spec)
    }

    /// Serving admission is separate from transfer repair. The initial committed
    /// publication is authenticated again; the current target's mutable native
    /// history is verified by Plan under the target's exclusive runtime lock.
    pub fn verify_committed_serving1023(
        &self,
        authority: &DurableRevisionStore,
        witnesses: &[crate::WsfrWitness982<'_>],
        enrollment: &ReceiverWitnessEnrollment980,
        grant: [u8; 32],
        journal_directory: &Path,
        generation: &crate::TcpWsfrGenerationAuthorityClient999,
        target: &Path,
        trust: &TrustRootSet,
        policy: &ReplicationPeerAuthPolicy,
        signed: &SignedReplicationTransportFrame,
    ) -> Result<kernel_types::RevisionId, DurabilityError> {
        let pins = self.client.pins;
        if !authority.replication.strict_transport1015()
            || authority
                .replication
                .transport_lane_pins1015(signed.frame.trust_epoch, signed.frame.sender)
                != Some(pins)
        {
            return Err(invalid("serving requires exact durable strict lane"));
        }
        let ReplicationTransportPayload::PeerEvidence(original) = &signed.frame.payload else {
            return Err(invalid("serving requires original SourceIssue"));
        };
        let issue =
            *DurableRevisionStore::verify_foreign_signed_source_issue910(trust, policy, original)?;
        let authority_resource = resource1011(
            authority
                .directory()
                .ok_or_else(|| invalid("serving requires directory authority"))?,
        )?;
        let destination = destination1011(target)?;
        let source =
            WsfrSource982::from_verified_original(trust, policy, original, pins.sender_key)?;
        let admin = self
            .roster
            .iter()
            .find(|p| {
                p.authority_resource == authority_resource
                    && p.destination == destination
                    && p.wsfr.source == source
            })
            .ok_or_else(|| invalid("serving target is not in exact custody roster"))?;
        let reader = self.reader_for1021(admin)?;
        crate::wsfr982::validate_witness_set982(witnesses, enrollment)?;
        if witnesses
            .iter()
            .map(|w| w.pinned_signer)
            .collect::<BTreeSet<_>>()
            != admin.wsfr.witness_keys.iter().copied().collect()
            || enrollment.commitment() != admin.wsfr.enrollment
            || generation.pinned_authority_key() != admin.wsfr.generation_authority
        {
            return Err(invalid("serving witness or generation pins differ"));
        }
        let record = authority
            .replication
            .transport_checkpoint1015(pins.epoch, crate::ReplicaId::new(pins.sender))
            .ok_or_else(|| invalid("serving requires locally committed transport"))?;
        if record.phase != TransportSequencePhase1014::TargetCommitted
            || record.proposal.sequence() != signed.frame.sequence
        {
            return Err(invalid("serving requires exact committed target slot"));
        }
        let query = TransportSequenceQuery1014::from_checkpoint(
            &pins,
            signed.frame.sequence,
            record,
            &self.receiver,
        )?;
        let reply = self.client.observe(&query)?;
        if !reply.quiescent1015()
            || reply.highwater != signed.frame.sequence
            || reply.committed_head != record.head()
            || reply.record.as_ref() != Some(record)
            || reply.preimage1017()
                != crate::replication_transport::encode_retained_transport1017(signed)?
        {
            return Err(invalid("serving independent committed head differs"));
        }
        let verified = reply.verify_retained_target1019(&query, &pins, &self.roster)?;
        let journal = crate::WsfrAdmissionJournal1005::reopen_release1006(
            journal_directory,
            source,
            enrollment.commitment(),
            grant,
            reader,
            generation,
        )?;
        let material = journal.original_target_material1021(&admin.wsfr)?;
        let retained = material.as_bytes();
        let remote = crate::transport_sequence1014::evidence_parts1019(reply.evidence1019())?;
        if [
            retained.request,
            retained.finalized_cohort,
            retained.finalized_ack,
            retained.execution,
            retained.intent,
        ] != [
            remote.request,
            remote.finalized_cohort,
            remote.finalized_ack,
            remote.execution,
            remote.intent,
        ] {
            return Err(invalid("serving original owner evidence differs"));
        }
        let execution = verified.execution_digest();
        let intent = verified.target_intent();
        let context = context1011(
            4,
            &[
                authority_resource,
                destination,
                transport_contract1011(signed)?,
            ],
        );
        let pin = cfmd_atomic_publish::PinnedDirectory1013::open(target)?;
        if context != verified.context()
            || destination != verified.destination()
            || super::owner_resource1011::target_intent1013(destination, pin.identity(), &issue)
                != intent
        {
            return Err(invalid("serving original publication identity differs"));
        }
        verify_marker1022(target, execution, intent)?;
        let installed = resource1011(target)?;
        let result = target_completion1013(
            completion1011(4, context, &issue, Some(installed)),
            intent,
            execution,
        );
        if record
            .observation
            .as_ref()
            .is_none_or(|o| o.installed() != installed || o.result() != result)
            || !authority.replication_verified_source_issue834(trust, &issue)
            || authority
                .replication
                .transport_slot1012(execution)
                .is_none_or(|slot| {
                    slot.epoch != pins.epoch
                        || slot.sender.raw() != pins.sender
                        || slot.sequence != signed.frame.sequence
                        || slot.signature_digest != record.proposal.signature_digest1015()
                        || slot.frame_digest != record.proposal.frame_digest()
                        || slot.target != destination
                        || slot.installed != installed
                        || slot.result != result
                })
        {
            return Err(invalid("serving exact committed result differs"));
        }
        if journal.completion_phase1020(execution, result, intent)? != (true, true) {
            return Err(invalid(
                "serving requires completed publication and Release",
            ));
        }
        journal.verify_released_receipts1023(reader, witnesses)?;
        pin.verify_path(target)?;
        Ok(issue.checkpoint_revision)
    }
}

struct StrictTargetExecution1020<'a> {
    custodian: &'a StrictTargetCustodian1020,
    admin: &'a TransportTargetPins1019,
    signed: &'a SignedReplicationTransportFrame,
    checkpoint: Option<TransportSequenceRecord1014>,
    gate: &'a SourceCustody1011,
    reservation: RefCell<Option<(TransportSequenceAdmission1017, TransportSequenceRecord1014)>>,
}
impl StrictTargetExecution1020<'_> {
    fn query(&self) -> Result<TransportSequenceQuery1014, DurabilityError> {
        let c = self.custodian;
        match &self.checkpoint {
            Some(r) => TransportSequenceQuery1014::from_checkpoint(
                &c.client.pins,
                self.signed.frame.sequence,
                r,
                &c.receiver,
            ),
            None => TransportSequenceQuery1014::new(
                &c.client.pins,
                self.signed.frame.sequence,
                &c.receiver,
            ),
        }
    }
    fn previous(&self) -> (u64, [u8; 32], u64) {
        self.checkpoint.as_ref().map_or((0, [0; 32], 0), |r| {
            (r.proposal.sequence(), r.head(), r.index())
        })
    }
    fn require_fresh_empty(&self) -> Result<(), DurabilityError> {
        self.gate.verify()?;
        let (sequence, head, _) = self.previous();
        if self.signed.frame.sequence <= sequence {
            return Err(invalid("strict target transport replay"));
        }
        let reply = self.custodian.client.observe(&self.query()?)?;
        if !reply.quiescent1015()
            || reply.highwater != sequence
            || reply.committed_head != head
            || reply.record.is_some()
        {
            return Err(invalid(
                "strict target requires empty exact next slot; recovery is separate",
            ));
        }
        Ok(())
    }
    fn reserve(
        &self,
        owner: &WsfrReadSession983,
        binding: &crate::wsfr_generation999::ExecutionBinding1011,
        prepared: &PreparedTarget1013,
        staging: &Path,
        target: &Path,
        issue: &ReplicationSourceIssue834,
    ) -> Result<(), DurabilityError> {
        if self.reservation.borrow().is_some() {
            return Err(invalid("strict target reservation already prepared"));
        }
        self.require_fresh_empty()?;
        prepared.verify_staging1020(staging, target, issue)?;
        verify_marker1022(staging, binding.digest1012(), prepared.intent)?;
        let c = self.custodian;
        let material = owner.target_material1019(binding)?;
        let admission = TransportSequenceAdmission1017::new_target1019(
            &c.client.pins,
            self.previous().1,
            self.signed,
            self.admin,
            &material.as_bytes(),
            &c.receiver,
        )?;
        let record = c.client.propose(&admission)?;
        #[cfg(all(test, target_os = "linux"))]
        strict_crash1020("prepare-response");
        let (seq, head, index) = self.previous();
        if record.phase != TransportSequencePhase1014::Prepared
            || &record.proposal != admission.proposal()
            || record.previous_event() != head
            || index.checked_add(1) != Some(record.index())
        {
            return Err(invalid("strict target is not exact next prepared event"));
        }
        let query = self.query()?;
        let reply = c.client.observe(&query)?;
        if reply.quiescent1015()
            || reply.highwater != seq
            || reply.committed_head != head
            || reply.record.as_ref() != Some(&record)
            || reply.preimage1017() != admission.preimage()
            || reply.evidence1019() != admission.evidence1019()
        {
            return Err(invalid("strict target prepared reply differs"));
        }
        let verified = reply.verify_retained_target1019(&query, &c.client.pins, &c.roster)?;
        if verified.target_intent() != prepared.intent
            || verified.execution_digest() != binding.digest1012()
        {
            return Err(invalid(
                "strict target verified intent differs from pinned stage",
            ));
        }
        owner.observe_target_live1020(&verified, &material.as_bytes())?;
        self.gate.verify()?;
        prepared.verify_staging1020(staging, target, issue)?;
        verify_marker1022(staging, binding.digest1012(), prepared.intent)?;
        *self.reservation.borrow_mut() = Some((admission, record));
        #[cfg(all(test, target_os = "linux"))]
        strict_crash1020("prepared");
        Ok(())
    }
    fn commit(
        &self,
        receiver_authority: &mut DurableRevisionStore,
        proof: &VerifiedWireSource972<'_>,
        installed: &DurableRevisionStore,
        context: [u8; 32],
    ) -> Result<[u8; 32], DurabilityError> {
        self.gate.verify()?;
        proof.require_publication1011()?;
        installed.verify_foreign_installed_bytes836(&proof.issue)?;
        let installed_resource = resource1011(&proof.target)?;
        let intent = proof
            .intent
            .borrow()
            .as_ref()
            .ok_or_else(|| invalid("strict target lacks durable intent"))?
            .intent;
        let result = target_completion1013(
            completion1011(4, context, &proof.issue, Some(installed_resource)),
            intent,
            proof.binding.digest1012(),
        );
        let reservation = self.reservation.borrow();
        let (admission, prepared) = reservation
            .as_ref()
            .ok_or_else(|| invalid("strict target lacks independent reservation"))?;
        let c = self.custodian;
        // Sign only after the sole pinned publisher and exact byte readback.
        let message = TransportTargetObservation1014::signing_message(
            &c.client.pins,
            prepared.head(),
            installed_resource,
            result,
        );
        let observation = TransportTargetObservation1014::from_signature(
            &c.client.pins,
            prepared.head(),
            installed_resource,
            result,
            c.signer.sign(&message).to_bytes(),
        )?;
        let record = c.client.commit_target(&observation)?;
        #[cfg(all(test, target_os = "linux"))]
        strict_crash1020("remote");
        let query = self.query()?;
        let reply = c.client.observe(&query)?;
        if reply.record.as_ref() != Some(&record)
            || reply.prepared1016() != Some(prepared)
            || reply.preimage1017() != admission.preimage()
            || reply.evidence1019() != admission.evidence1019()
            || record.proposal != prepared.proposal
            || record.observation.as_ref() != Some(&observation)
        {
            return Err(invalid("strict target independent commit differs"));
        }
        let verified = reply.verify_retained_target1019(&query, &c.client.pins, &c.roster)?;
        if verified.target_intent() != intent
            || verified.execution_digest() != proof.binding.digest1012()
        {
            return Err(invalid("strict target committed intent differs"));
        }
        self.gate.verify()?;
        proof.require_publication1011()?;
        receiver_authority.with_durable_replication_mutation(|j| {
            j.commit_joint_target1020(
                &c.client.pins,
                prepared,
                &record,
                intent,
                admission.preimage(),
                admission.evidence1019(),
            )
        })?;
        #[cfg(all(test, target_os = "linux"))]
        strict_crash1020("local");
        self.gate.verify()?;
        proof.require_publication1011()?;
        Ok(result)
    }
}

struct IncomingSource910 {
    path: PathBuf,
    #[cfg(unix)]
    identity: (u64, u64),
}

impl Drop for IncomingSource910 {
    fn drop(&mut self) {
        #[cfg(target_os = "linux")]
        {
            let _ = cfmd_atomic_publish::cleanup_owned_staging_directory(
                &self.path,
                self.identity.0,
                self.identity.1,
            );
        }
        #[cfg(not(target_os = "linux"))]
        {
            // This transfer directory is randomly named and mode-restricted;
            // Windows publication and hostile namespace cleanup need NTFS QA.
            let _ = fs::remove_dir_all(&self.path);
        }
    }
}

fn allocate_source(receiver_directory: &Path) -> Result<IncomingSource910, DurabilityError> {
    let parent = receiver_directory
        .parent()
        .ok_or_else(|| invalid("wire target needs parent"))?;
    if !parent.is_dir() || parent.is_symlink() {
        return Err(invalid("wire target parent must be a real directory"));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::symlink_metadata(parent)?.permissions().mode();
        if mode & 0o022 != 0 && mode & 0o1000 == 0 {
            return Err(invalid(
                "foreign wire parent is writable without sticky protection",
            ));
        }
    }
    for _ in 0..4 {
        let mut nonce = [0u8; 16];
        getrandom::fill(&mut nonce).map_err(|_| invalid("wire transport entropy unavailable"))?;
        let token = nonce.iter().map(|b| format!("{b:02x}")).collect::<String>();
        let path = parent.join(format!(".cfmd-source-wire-{token}"));
        let mut builder = DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        match builder.create(&path) {
            Ok(()) => {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::MetadataExt;
                    let meta = fs::symlink_metadata(&path)?;
                    return Ok(IncomingSource910 {
                        path,
                        identity: (meta.dev(), meta.ino()),
                    });
                }
                #[cfg(not(unix))]
                return Ok(IncomingSource910 { path });
            }
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(err) => return Err(err.into()),
        }
    }
    Err(invalid("wire source directory allocation collided"))
}

struct SourceGenerationReadLease914 {
    generation: u64,
    root: PathBuf,
    files: Vec<(String, File, u64)>,
    page_bindings1031:
        std::collections::BTreeMap<String, super::metadata_storage::PageDescriptor1031>,
}

impl SourceGenerationReadLease914 {
    fn acquire(
        directory: &Path,
        original: &ReplicationSourceIssue834,
    ) -> Result<Self, DurabilityError> {
        let manifest = read_current_manifest(directory)?;
        if manifest.generation != original.source_generation
            || manifest.base_revision != original.checkpoint_revision
            || issued_root833(directory, manifest.generation)? != original.manifest_root
        {
            return Err(invalid(
                "source lease does not match the issued immutable generation",
            ));
        }
        let generation = manifest.generation;
        let mut paths = immutable_files833(directory, generation)?;
        paths.push((
            format!("manifest-{generation:020}.cfmf"),
            manifest_path(directory, generation),
        ));
        paths.push((
            format!("causal-{generation:020}.cfna"),
            native_causal_path(directory, generation),
        ));
        paths.sort_unstable_by(|a, b| a.0.cmp(&b.0));
        if paths.len() > MAX_SOURCE_FILES {
            return Err(invalid("wire source has too many files"));
        }
        let mut total = 0u64;
        let mut files = Vec::with_capacity(paths.len());
        let mut previous: Option<String> = None;
        for (name, path) in paths {
            if previous.as_deref() == Some(&name) {
                return Err(invalid("duplicate original source file"));
            }
            if !generation_file(&name, generation) {
                return Err(invalid("unrecognized source generation file"));
            }
            let path_metadata = fs::symlink_metadata(&path)?;
            if !path_metadata.is_file() || path_metadata.file_type().is_symlink() {
                return Err(invalid("source lease requires original regular files"));
            }
            let file = File::open(&path)?;
            let descriptor_metadata = file.metadata()?;
            if !descriptor_metadata.is_file() || descriptor_metadata.len() != path_metadata.len() {
                return Err(invalid("source file changed during lease acquisition"));
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                if path_metadata.dev() != descriptor_metadata.dev()
                    || path_metadata.ino() != descriptor_metadata.ino()
                {
                    return Err(invalid(
                        "source descriptor identity changed during lease acquisition",
                    ));
                }
            }
            let length = descriptor_metadata.len();
            total = total
                .checked_add(length)
                .ok_or_else(|| invalid("wire source total length overflow"))?;
            if length > MAX_FILE_BYTES || total > MAX_TOTAL_BYTES {
                return Err(invalid("wire source exceeds bounded transfer"));
            }
            previous = Some(name.clone());
            files.push((name, file, length));
        }
        if files.len() < 4 {
            return Err(invalid("wire source roster is incomplete"));
        }
        let page_bindings1031: std::collections::BTreeMap<_, _> =
            super::metadata_storage::metadata_page_bindings1031(directory, generation)?
                .into_iter()
                .map(|(path, page)| {
                    (
                        path.file_name()
                            .expect("metadata page filename")
                            .to_string_lossy()
                            .into_owned(),
                        page,
                    )
                })
                .collect();
        if page_bindings1031.iter().any(|(name, page)| {
            !files
                .iter()
                .any(|(n, _, len)| n == name && *len == u64::from(page.len))
        }) {
            return Err(invalid(
                "source page roster changed during lease acquisition",
            ));
        }
        Ok(Self {
            generation,
            root: directory.to_owned(),
            files,
            page_bindings1031,
        })
    }

    fn transmit<W: Write>(
        &mut self,
        writer: &mut W,
        source: &ReplicationSourceIssue834,
    ) -> Result<(), DurabilityError> {
        let manifest_name = format!("manifest-{:020}.cfmf", self.generation);
        let suffix_name = format!("causal-{:020}.cfna", self.generation);
        let (_, manifest, len) = self
            .files
            .iter_mut()
            .find(|(name, _, _)| name == &manifest_name)
            .ok_or_else(|| invalid("source lease lacks exact manifest"))?;
        if *len != 96 {
            return Err(invalid("source lease requires issued manifest"));
        }
        let mut header = [0u8; 96];
        manifest.seek(SeekFrom::Start(0))?;
        manifest.read_exact(&mut header)?;
        if header[64..] != source.manifest_root.0 {
            return Err(invalid("source lease manifest root changed"));
        }
        let immutable_count = self
            .files
            .iter()
            .filter(|(name, _, _)| {
                name != &manifest_name
                    && name != &suffix_name
                    && !self.page_bindings1031.contains_key(name)
            })
            .count();
        let mut root_digest = immutable_root_prefix833(&header[..64], immutable_count);
        writer.write_all(WIRE_MAGIC)?;
        writer.write_all(&self.generation.to_le_bytes())?;
        writer.write_all(
            &u16::try_from(self.files.len())
                .expect("bounded roster")
                .to_le_bytes(),
        )?;
        for (name, input, length) in &mut self.files {
            if input.metadata()?.len() != *length {
                return Err(invalid("source lease length changed before transmission"));
            }
            input.seek(SeekFrom::Start(0))?;
            let name_bytes = name.as_bytes();
            let name_len =
                u16::try_from(name_bytes.len()).map_err(|_| invalid("wire file name too long"))?;
            writer.write_all(&name_len.to_le_bytes())?;
            writer.write_all(name_bytes)?;
            writer.write_all(&length.to_le_bytes())?;
            let page = self.page_bindings1031.get(name);
            let immutable = name != &manifest_name && name != &suffix_name && page.is_none();
            if immutable {
                immutable_root_file833(&mut root_digest, name, *length);
            }
            let mut digest = Sha256::new();
            let mut remaining = *length;
            let mut buffer = [0_u8; 64 * 1024];
            while remaining != 0 {
                let limit =
                    usize::try_from(remaining.min(buffer.len() as u64)).expect("bounded chunk");
                let count = input.read(&mut buffer[..limit])?;
                if count == 0 {
                    return Err(invalid("wire source truncated during transmission"));
                }
                if immutable {
                    root_digest.update(&buffer[..count]);
                }
                if name == &manifest_name {
                    let offset = (*length - remaining) as usize;
                    if buffer[..count] != header[offset..offset + count] {
                        return Err(invalid("transmitted manifest changed"));
                    }
                }
                writer.write_all(&buffer[..count])?;
                digest.update(&buffer[..count]);
                remaining -= count as u64;
            }
            if input.read(&mut buffer[..1])? != 0 || input.metadata()?.len() != *length {
                return Err(invalid("source lease file changed during transmission"));
            }
            let digest = digest.finalize();
            if page.is_some_and(|expected| {
                u64::from(expected.len) != *length || digest[..] != expected.digest
            }) {
                return Err(invalid(
                    "transmitted metadata page differs from issued root",
                ));
            }
            if name == &suffix_name && digest[..] != source.retained_suffix_digest.0 {
                return Err(invalid("transmitted causal suffix changed"));
            }
            writer.write_all(&digest)?;
        }
        if root_digest.finalize()[..] != source.manifest_root.0 {
            return Err(invalid("transmitted immutable source root changed"));
        }
        Ok(())
    }

    fn verify_root(&self, source: &ReplicationSourceIssue834) -> Result<(), DurabilityError> {
        if read_current_manifest(&self.root)?.generation != self.generation
            || issued_root833(&self.root, self.generation)? != source.manifest_root
        {
            return Err(invalid("source generation changed while lease was held"));
        }
        Ok(())
    }
}

fn receive_file_from_wire<R: Read>(
    reader: &mut R,
    directory: &Path,
    generation: u64,
    seen: &mut BTreeSet<String>,
    total: &mut u64,
) -> Result<(), DurabilityError> {
    let mut length = [0u8; 2];
    reader.read_exact(&mut length)?;
    let length = usize::from(u16::from_le_bytes(length));
    if length == 0 || length > 128 {
        return Err(invalid("wire filename length invalid"));
    }
    let mut bytes = vec![0u8; length];
    reader.read_exact(&mut bytes)?;
    let name = std::str::from_utf8(&bytes).map_err(|_| invalid("wire filename utf8 invalid"))?;
    if !generation_file(name, generation) || !seen.insert(name.to_owned()) {
        return Err(invalid("wire source name invalid or repeated"));
    }
    let mut length = [0u8; 8];
    reader.read_exact(&mut length)?;
    let length = u64::from_le_bytes(length);
    *total = total
        .checked_add(length)
        .ok_or_else(|| invalid("wire total length overflow"))?;
    if length > MAX_FILE_BYTES || *total > MAX_TOTAL_BYTES {
        return Err(invalid("wire source exceeds bounded transfer"));
    }
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(directory.join(name))?;
    let mut digest = Sha256::new();
    let mut remaining = length;
    let mut buffer = [0u8; 64 * 1024];
    while remaining != 0 {
        let limit = usize::try_from(remaining.min(buffer.len() as u64)).expect("bounded chunk");
        let count = reader.read(&mut buffer[..limit])?;
        if count == 0 {
            return Err(invalid("wire source truncated during receive"));
        }
        file.write_all(&buffer[..count])?;
        digest.update(&buffer[..count]);
        remaining -= count as u64;
    }
    let mut reported = [0u8; 32];
    reader.read_exact(&mut reported)?;
    let computed: [u8; 32] = digest.finalize().into();
    if reported != computed {
        return Err(invalid("wire source file digest mismatch"));
    }
    file.sync_all()?;
    Ok(())
}

impl DurableRevisionStore {
    /// Strict target directories can only become a Plan runtime through the
    /// custodian's checked transfer/recovery entrypoint. Mere publication is
    /// not authorization. Any marker shape (including corrupt) is denied.
    pub fn require_unmanaged_plan_open1022(path: &Path) -> Result<(), DurabilityError> {
        match fs::symlink_metadata(path.join(STRICT_TARGET_MARKER1022)) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e.into()),
            Ok(_) => Err(invalid(
                "strict target requires custodian serving admission",
            )),
        }
    }

    /// Verify the same descriptor-pinned immutable source generation used by
    /// the original live export, without opening a second durability owner.
    /// Caller still must provide verified native issuer and signed birth.
    pub(super) fn verify_original_source_descriptor_lease917(
        &self,
        source: &ReplicationSourceIssue834,
    ) -> Result<(), DurabilityError> {
        let directory = self.backend.directory_root()?;
        let lease = SourceGenerationReadLease914::acquire(directory, source)?;
        lease.verify_root(source)
    }

    /// Export authority is the original authenticated replication journal.
    /// Caller-supplied fields alone cannot authorize an immutable source read.
    pub fn require_source_reader971(
        &self,
        source: &ReplicationSourceIssue834,
        reader: &SignedReplicationPeerEvidence,
    ) -> Result<(), DurabilityError> {
        self.replication.authenticate_source_read971(source, reader)
    }

    /// Reopen-only Full source export. Uses the same descriptor-pinned byte
    /// roster and stream format as a live native Rowless source lease.
    #[cfg(any(test, feature = "legacy-testkit"))]
    pub fn write_foreign_checkpoint_wire910<W: Write>(
        source_directory: &Path,
        original_source: &ReplicationSourceIssue834,
        reader: &SignedReplicationPeerEvidence,
        wsfr: WsfrSourceExportSession985,
        writer: &mut W,
    ) -> Result<(), DurabilityError> {
        wsfr.verify_original_issue(original_source)?;
        let custody = SourceCustody1011::acquire(source_directory)?;
        let context = context1011(1, &[custody.identity(), peer_contract1011(reader)]);
        let binding = wsfr.bind_execution1011(context)?;
        let (origin, _) = Self::open(source_directory)?;
        origin.require_source_reader971(original_source, reader)?;
        origin.verify_foreign_installed_bytes836(original_source)?;
        custody.verify_path(source_directory)?;
        let mut lease = SourceGenerationReadLease914::acquire(source_directory, original_source)?;
        lease.transmit(writer, original_source)?;
        lease.verify_root(original_source)?;
        origin.verify_foreign_installed_bytes836(original_source)?;
        drop(lease);
        writer.flush()?;
        custody.verify_path(source_directory)?;
        wsfr.release_after_transmission(
            binding,
            completion1011(1, context, original_source, None),
        )?;
        drop(custody);
        Ok(())
    }

    /// Live native Rowless source: no second store open and no substituted Full
    /// readback. The caller holds its original pinned issuer and durability lock
    /// throughout this bounded exact-generation transfer.
    pub fn write_foreign_checkpoint_wire_native_lease914<W: Write>(
        &mut self,
        issuer: &dyn SourceIssuedCheckpointLineage457,
        original_source: &ReplicationSourceIssue834,
        reader: &SignedReplicationPeerEvidence,
        wsfr: WsfrSourceExportSession985,
        writer: &mut W,
    ) -> Result<(), DurabilityError> {
        let custody = SourceCustody1011::acquire(self.backend.directory_root()?)?;
        self.write_foreign_checkpoint_wire_held1026(
            issuer,
            original_source,
            reader,
            wsfr,
            &custody,
            writer,
        )
    }

    /// Same native exporter with the already-held source lifetime guard.
    pub fn write_foreign_checkpoint_wire_held1026<W: Write>(
        &mut self,
        issuer: &dyn SourceIssuedCheckpointLineage457,
        original_source: &ReplicationSourceIssue834,
        reader: &SignedReplicationPeerEvidence,
        wsfr: WsfrSourceExportSession985,
        custody: &SourceCustody1011,
        writer: &mut W,
    ) -> Result<(), DurabilityError> {
        wsfr.verify_original_issue(original_source)?;
        let root = self.backend.directory_root()?;
        custody.verify_path(root)?;
        let context = context1011(1, &[custody.identity(), peer_contract1011(reader)]);
        let binding = wsfr.bind_execution1011(context)?;
        self.require_source_reader971(original_source, reader)?;
        if self.replication_native_source_issue834(
            issuer,
            original_source.origin,
            original_source.branch,
        )? != Some(*original_source)
        {
            return Err(invalid(
                "live native issuer does not reproduce original SourceIssue",
            ));
        }
        custody.verify_path(root)?;
        let mut lease = SourceGenerationReadLease914::acquire(root, original_source)?;
        lease.transmit(writer, original_source)?;
        lease.verify_root(original_source)?;
        if self.replication_native_source_issue834(
            issuer,
            original_source.origin,
            original_source.branch,
        )? != Some(*original_source)
        {
            return Err(invalid(
                "native source provenance changed during lease transmission",
            ));
        }
        drop(lease);
        writer.flush()?;
        custody.verify_path(root)?;
        wsfr.release_after_transmission(
            binding,
            completion1011(1, context, original_source, None),
        )?;
        Ok(())
    }

    /// Receives a one-shot network/source stream into private, receiver-local
    /// material and invokes the caller's EXISTING signed native installer.
    /// The source bytes never become an independent publication authority.
    fn read_received_foreign_checkpoint_wire910<R: Read>(
        reader: &mut R,
        receiver_directory: &Path,
        original_source: &ReplicationSourceIssue834,
    ) -> Result<IncomingSource910, DurabilityError> {
        let incoming = allocate_source(receiver_directory)?;
        let mut magic = [0u8; 8];
        reader.read_exact(&mut magic)?;
        if &magic != WIRE_MAGIC {
            return Err(invalid("foreign source wire magic mismatch"));
        }
        let mut generation = [0u8; 8];
        reader.read_exact(&mut generation)?;
        let generation = u64::from_le_bytes(generation);
        if generation != original_source.source_generation {
            return Err(invalid("wire source generation differs from signed issue"));
        }
        let mut count = [0u8; 2];
        reader.read_exact(&mut count)?;
        let count = usize::from(u16::from_le_bytes(count));
        if count < 4 || count > MAX_SOURCE_FILES {
            return Err(invalid("wire source file count outside bounds"));
        }
        let mut seen = BTreeSet::new();
        let mut total = 0u64;
        for _ in 0..count {
            receive_file_from_wire(reader, &incoming.path, generation, &mut seen, &mut total)?;
        }
        let mut trailing = [0u8; 1];
        if reader.read(&mut trailing)? != 0 {
            return Err(invalid("foreign source wire has trailing bytes"));
        }
        let manifest = read_current_manifest(&incoming.path)?;
        if manifest.generation != generation
            || issued_root833(&incoming.path, generation)? != original_source.manifest_root
        {
            return Err(invalid("foreign wire immutable manifest root mismatch"));
        }
        let mut expected = immutable_files833(&incoming.path, generation)?
            .into_iter()
            .map(|(name, _)| name)
            .collect::<BTreeSet<_>>();
        expected.insert(format!("manifest-{generation:020}.cfmf"));
        expected.insert(format!("causal-{generation:020}.cfna"));
        if expected != seen {
            return Err(invalid("foreign source wire file roster mismatch"));
        }
        sync_directory(&incoming.path)?;
        Ok(incoming)
    }

    /// Trusted strict target receiver. Unlike the old callback-based entrypoint,
    /// the executor itself invokes the existing sole verified publisher. The
    /// external native admission callback cannot fabricate a publication receipt.
    /// Failure leaves the reservation/owner fail-closed; this initial path does
    /// not attempt a crash takeover or repair an already visible target.
    #[cfg(target_os = "linux")]
    pub fn receive_strict_foreign_checkpoint_wire1020<R: Read, F>(
        receiver_authority: &mut DurableRevisionStore,
        witnesses: &mut [IndependentSourceWitness979<'_>],
        custodian: &StrictTargetCustodian1020,
        grant: [u8; 32],
        journal_directory: &Path,
        generation: &crate::TcpWsfrGenerationAuthorityClient999,
        reader: &mut R,
        receiver_directory: &Path,
        source_trust: &TrustRootSet,
        policy: &ReplicationPeerAuthPolicy,
        signed: &SignedReplicationTransportFrame,
        ingress: &mut ReplicationTransportIngress,
        validate_native: F,
    ) -> Result<(Self, crate::runtime::RecoveryScan), DurabilityError>
    where
        F: FnOnce(&Path, &crate::runtime::RecoveryScan) -> Result<(), DurabilityError>,
    {
        let pins = custodian.client.pins;
        if !receiver_authority.replication.strict_transport1015()
            || receiver_authority
                .replication
                .transport_lane_pins1015(signed.frame.trust_epoch, signed.frame.sender)
                != Some(pins)
        {
            return Err(invalid("strict target requires exact durable lane"));
        }
        let ReplicationTransportPayload::PeerEvidence(original) = &signed.frame.payload else {
            return Err(invalid("strict target requires original SourceIssue"));
        };
        let issue = *Self::verify_foreign_signed_source_issue910(source_trust, policy, original)?;
        let source =
            WsfrSource982::from_verified_original(source_trust, policy, original, pins.sender_key)?;
        let cohort = ReceiverWitnessEnrollment980::new(policy.cluster, witnesses)?;
        receiver_authority.verify_receiver_witness_enrollment980(witnesses, policy.cluster)?;
        let authority_resource = resource1011(
            receiver_authority
                .directory()
                .ok_or_else(|| invalid("strict target requires directory authority"))?,
        )?;
        let destination = destination1011(receiver_directory)?;
        let admin = custodian
            .roster
            .iter()
            .find(|p| {
                p.wsfr.source == source
                    && p.authority_resource == authority_resource
                    && p.destination == destination
            })
            .ok_or_else(|| invalid("strict target namespace not provisioned"))?;
        if cohort.commitment() != admin.wsfr.enrollment
            || generation.pinned_authority_key() != admin.wsfr.generation_authority
        {
            return Err(invalid(
                "strict target enrollment or generation authority differs",
            ));
        }
        let parent = receiver_directory
            .parent()
            .ok_or_else(|| invalid("strict target needs parent"))?;
        // Non-preemptive parent-wide gate: deliberately conservative, with the
        // stable lock held until all owner Release receipts have been persisted.
        let gate = SourceCustody1011::acquire(parent)?;
        if destination1011(receiver_directory)? != destination || receiver_directory.try_exists()? {
            return Err(invalid("strict target must be absent and pinned"));
        }
        let mut staged_ingress = ingress.clone();
        staged_ingress.accept(policy, source_trust, signed)?;
        receiver_authority.durably_observe_source_witness_intersection980(
            witnesses,
            source_trust,
            policy,
            original,
        )?;
        receiver_authority
            .replication
            .preflight_joint_target1020(&pins, signed)?;
        let checkpoint = receiver_authority
            .replication
            .transport_checkpoint1015(pins.epoch, crate::ReplicaId::new(pins.sender))
            .cloned();
        let strict = StrictTargetExecution1020 {
            custodian,
            admin,
            signed,
            checkpoint,
            gate: &gate,
            reservation: RefCell::new(None),
        };
        strict.require_fresh_empty()?;
        // Once the owner has a WXI3, only the exact original stage recovery may proceed.
        match fs::symlink_metadata(journal_directory.join("target.wxi3")) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
            Ok(_) => {
                return Err(invalid(
                    "strict target already has durable intent; use exact recovery",
                ));
            }
        }
        let read_witnesses = witnesses
            .iter()
            .map(|w| {
                let mut keys = admin
                    .wsfr
                    .witness_keys
                    .iter()
                    .filter(|k| w.trust.contains(kernel_auth::key_id(k)));
                let key = *keys
                    .next()
                    .ok_or_else(|| invalid("strict target witness signer missing"))?;
                if keys.next().is_some() {
                    return Err(invalid("strict target witness signer ambiguous"));
                }
                Ok(crate::WsfrWitness982 {
                    external: &*w.external,
                    trust: w.trust,
                    pinned_signer: key,
                })
            })
            .collect::<Result<Vec<_>, DurabilityError>>()?;
        crate::wsfr982::validate_witness_set982(&read_witnesses, &cohort)?;
        if read_witnesses
            .iter()
            .map(|w| w.pinned_signer)
            .collect::<BTreeSet<_>>()
            != admin.wsfr.witness_keys.iter().copied().collect()
        {
            return Err(invalid("strict target witness signer roster differs"));
        }
        let (wsfr, _) = WsfrReadSession983::register_journaled1005(
            &read_witnesses,
            &cohort,
            source,
            grant,
            custodian.reader_for1021(admin)?.clone(),
            journal_directory,
            generation,
        )?;
        drop(read_witnesses);
        let context = context1011(
            4,
            &[
                authority_resource,
                destination,
                transport_contract1011(signed)?,
            ],
        );
        let binding = wsfr.bind_target_execution1013(context)?;
        let incoming =
            Self::read_received_foreign_checkpoint_wire910(reader, receiver_directory, &issue)?;
        receiver_authority.durably_observe_source_witness_intersection980(
            witnesses,
            source_trust,
            policy,
            original,
        )?;
        let mut verified = VerifiedWireSource972::mint(
            &incoming,
            &issue,
            receiver_directory,
            &wsfr,
            &binding,
            destination,
        );
        verified.strict = Some(&strict);
        let installed = Self::receive_foreign_checkpoint_with_staged_validator902(
            &incoming.path,
            receiver_directory,
            source_trust,
            policy,
            original,
            super::foreign_install836::ForeignCheckpointRead972::verified_wire(&verified),
            validate_native,
        )?;
        #[cfg(all(test, target_os = "linux"))]
        strict_crash1020("published");
        let result = strict.commit(receiver_authority, &verified, &installed.0, context)?;
        let prepared = verified
            .intent
            .borrow_mut()
            .take()
            .ok_or_else(|| invalid("strict target intent disappeared"))?;
        let publication = verified
            .publication
            .borrow_mut()
            .take()
            .ok_or_else(|| invalid("strict target publication disappeared"))?;
        drop(incoming);
        drop(verified);
        drop(strict);
        gate.verify()?;
        wsfr.finish_target_execution1013(binding, result, prepared.intent)?;
        *ingress = staged_ingress;
        drop(publication);
        drop(prepared);
        drop(gate);
        Ok(installed)
    }

    /// Resume one exact independently prepared target, with the original
    /// pinned stage or an existing exact publication. No re-admission,
    /// reconstructed stage, or historical backfill. The native validator is
    /// repeated before any resumed rename; missing evidence fails closed.
    #[cfg(target_os = "linux")]
    pub fn recover_strict_target_checkpoint1020<F>(
        receiver_authority: &mut DurableRevisionStore,
        witnesses: &[crate::WsfrWitness982<'_>],
        enrollment: &ReceiverWitnessEnrollment980,
        custodian: &StrictTargetCustodian1020,
        grant: [u8; 32],
        journal_directory: &Path,
        generation: &crate::TcpWsfrGenerationAuthorityClient999,
        target: &Path,
        trust: &TrustRootSet,
        policy: &ReplicationPeerAuthPolicy,
        signed: &SignedReplicationTransportFrame,
        staging_candidate: Option<&Path>,
        validate_native: F,
    ) -> Result<(), DurabilityError>
    where
        F: FnOnce(&Path, &crate::runtime::RecoveryScan) -> Result<(), DurabilityError>,
    {
        let c = custodian;
        let pins = c.client.pins;
        if !receiver_authority.replication.strict_transport1015()
            || receiver_authority
                .replication
                .transport_lane_pins1015(signed.frame.trust_epoch, signed.frame.sender)
                != Some(pins)
        {
            return Err(invalid("target recovery requires exact durable lane"));
        }
        let ReplicationTransportPayload::PeerEvidence(original) = &signed.frame.payload else {
            return Err(invalid("target recovery requires SourceIssue"));
        };
        let issue = *Self::verify_foreign_signed_source_issue910(trust, policy, original)?;
        let authority_resource = resource1011(
            receiver_authority
                .directory()
                .ok_or_else(|| invalid("target recovery requires directory authority"))?,
        )?;
        let destination = destination1011(target)?;
        let source =
            WsfrSource982::from_verified_original(trust, policy, original, pins.sender_key)?;
        let admin = c
            .roster
            .iter()
            .find(|p| {
                p.authority_resource == authority_resource
                    && p.destination == destination
                    && p.wsfr.source == source
            })
            .ok_or_else(|| invalid("target recovery namespace or principal not provisioned"))?;
        let reader = c.reader_for1021(admin)?;
        crate::wsfr982::validate_witness_set982(witnesses, enrollment)?;
        if witnesses
            .iter()
            .map(|w| w.pinned_signer)
            .collect::<BTreeSet<_>>()
            != admin.wsfr.witness_keys.iter().copied().collect()
        {
            return Err(invalid("target recovery witness signer roster differs"));
        }
        if source != admin.wsfr.source
            || enrollment.commitment() != admin.wsfr.enrollment
            || generation.pinned_authority_key() != admin.wsfr.generation_authority
        {
            return Err(invalid("target recovery pins differ"));
        }
        let parent = target
            .parent()
            .ok_or_else(|| invalid("target recovery needs parent"))?;
        let gate = SourceCustody1011::acquire(parent)?;
        let journal = crate::WsfrAdmissionJournal1005::reopen_target_recovery1020(
            journal_directory,
            source,
            enrollment.commitment(),
            grant,
            reader,
            generation,
        )?;
        let checkpoint = receiver_authority
            .replication
            .transport_checkpoint1015(pins.epoch, crate::ReplicaId::new(pins.sender))
            .cloned();
        let strict = StrictTargetExecution1020 {
            custodian: c,
            admin,
            signed,
            checkpoint,
            gate: &gate,
            reservation: RefCell::new(None),
        };
        let mut query = strict.query()?;
        let mut reply = c.client.observe(&query)?;
        let material = journal.original_target_material1021(&admin.wsfr)?;
        let retained = material.as_bytes();
        let verified = crate::VerifiedWsfrTargetEvidence1014::verify(&admin.wsfr, &retained)?;
        let execution = verified.execution_digest();
        let intent = verified.target_intent();
        let context = context1011(
            4,
            &[
                authority_resource,
                destination,
                transport_contract1011(signed)?,
            ],
        );
        if context != verified.context()
            || verified.destination() != destination
            || verified.source_commitment()
                != super::owner_resource1011::target_source_commitment1013(&issue)
        {
            return Err(invalid("target recovery local evidence context differs"));
        }
        let check_remote = |reply: &crate::TransportSequenceReply1014,
                            query: &TransportSequenceQuery1014|
         -> Result<(), DurabilityError> {
            let remote_verified = reply.verify_retained_target1019(query, &pins, &c.roster)?;
            let remote = crate::transport_sequence1014::evidence_parts1019(reply.evidence1019())?;
            if remote_verified.execution_digest() != execution
                || remote_verified.target_intent() != intent
                || [
                    retained.request,
                    retained.finalized_cohort,
                    retained.finalized_ack,
                    retained.execution,
                    retained.intent,
                ] != [
                    remote.request,
                    remote.finalized_cohort,
                    remote.finalized_ack,
                    remote.execution,
                    remote.intent,
                ]
                || reply.preimage1017()
                    != crate::replication_transport::encode_retained_transport1017(signed)?
            {
                return Err(invalid("target recovery original evidence differs"));
            }
            Ok(())
        };
        let parent_pin = cfmd_atomic_publish::PinnedDirectory1013::open(parent)?;
        let mut validate_native = Some(validate_native);
        if reply.record.is_none() {
            let (seq, head, index) = strict.previous();
            if !reply.quiescent1015()
                || reply.highwater != seq
                || reply.committed_head != head
                || signed.frame.sequence <= seq
                || journal_directory.join("completion.wxc1").try_exists()?
                || journal_directory.join("release.cw98").try_exists()?
            {
                return Err(invalid(
                    "unprepared target recovery requires empty exact next slot",
                ));
            }
            match fs::symlink_metadata(target) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(e.into()),
                Ok(_) => return Err(invalid("unprepared target already exists")),
            }
            let stage = staging_candidate
                .ok_or_else(|| invalid("unprepared target lacks original staging"))?;
            if stage.parent() != Some(parent) || stage == target {
                return Err(invalid("unprepared target requires private sibling"));
            }
            let pin = cfmd_atomic_publish::PinnedDirectory1013::open(stage)?;
            if super::owner_resource1011::target_intent1013(destination, pin.identity(), &issue)
                != intent
            {
                return Err(invalid("unprepared target staging identity differs"));
            }
            verify_marker1022(stage, execution, intent)?;
            let (staged, scan) = Self::open(stage)?;
            staged.verify_foreign_installed_bytes836(&issue)?;
            drop(staged);
            validate_native
                .take()
                .ok_or_else(|| invalid("native recovery validation reused"))?(
                stage, &scan
            )?;
            let (staged, _) = Self::open(stage)?;
            staged.verify_foreign_installed_bytes836(&issue)?;
            drop(staged);
            receiver_authority
                .replication
                .preflight_joint_target1020(&pins, signed)?;
            let (current, done) = generation.active_evidence1008(verified.reservation(), reader)?;
            if done
                .as_ref()
                .is_none_or(|v| v.encode() != retained.finalized_ack)
            {
                return Err(invalid("unprepared target finalization differs"));
            }
            let challenge = crate::WsfrTargetLiveChallenge1014::new(
                &verified, &current, enrollment, witnesses,
            )?;
            let signature = reader.sign(&challenge.signing_message()).to_bytes();
            challenge.observe(signature)?;
            gate.verify_path(parent)?;
            parent_pin.verify_path(parent)?;
            pin.verify_path(stage)?;
            if destination1011(target)? != destination {
                return Err(invalid("unprepared destination changed"));
            }
            match fs::symlink_metadata(target) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(e.into()),
                Ok(_) => return Err(invalid("unprepared target appeared")),
            }
            strict.require_fresh_empty()?;
            let admission = TransportSequenceAdmission1017::new_target1019(
                &pins,
                head,
                signed,
                admin,
                &retained,
                &c.receiver,
            )?;
            let record = c.client.propose(&admission)?;
            if record.phase != TransportSequencePhase1014::Prepared
                || &record.proposal != admission.proposal()
                || record.previous_event() != head
                || index.checked_add(1) != Some(record.index())
            {
                return Err(invalid("unprepared recovery received different Prepared"));
            }
            query = strict.query()?;
            reply = c.client.observe(&query)?;
            if reply.record.as_ref() != Some(&record) {
                return Err(invalid("unprepared recovery Prepared differs"));
            }
        }
        check_remote(&reply, &query)?;
        match fs::symlink_metadata(target) {
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                let (seq, head, index) = strict.previous();
                let prepared = reply
                    .record
                    .as_ref()
                    .ok_or_else(|| invalid("target recovery requires exact Prepared"))?;
                if prepared.phase != TransportSequencePhase1014::Prepared
                    || reply.quiescent1015()
                    || reply.highwater != seq
                    || reply.committed_head != head
                    || prepared.previous_event() != head
                    || index.checked_add(1) != Some(prepared.index())
                    || signed.frame.sequence <= seq
                    || journal_directory.join("completion.wxc1").try_exists()?
                    || journal_directory.join("release.cw98").try_exists()?
                {
                    return Err(invalid(
                        "absent target recovery requires incomplete exact next Prepared",
                    ));
                }
                receiver_authority
                    .replication
                    .preflight_joint_target1020(&pins, signed)?;
                let mut validate =
                    |stage: &Path, identity: [u8; 24]| -> Result<(), DurabilityError> {
                        let pin = cfmd_atomic_publish::PinnedDirectory1013::open(stage)?;
                        if pin.identity() != identity
                            || super::owner_resource1011::target_intent1013(
                                destination,
                                identity,
                                &issue,
                            ) != intent
                        {
                            return Err(invalid("target recovery original staging inode differs"));
                        }
                        verify_marker1022(stage, execution, intent)?;
                        let (staged, scan) = Self::open(stage)?;
                        staged.verify_foreign_installed_bytes836(&issue)?;
                        drop(staged);
                        if let Some(validate) = validate_native.take() {
                            validate(stage, &scan)?;
                        }
                        let (staged, _) = Self::open(stage)?;
                        staged.verify_foreign_installed_bytes836(&issue)?;
                        drop(staged);
                        let fresh_query = strict.query()?;
                        let fresh = c.client.observe(&fresh_query)?;
                        if fresh.record.as_ref() != Some(prepared)
                            || fresh.highwater != seq
                            || fresh.committed_head != head
                            || fresh.quiescent1015()
                        {
                            return Err(invalid("target recovery Prepared changed before rename"));
                        }
                        let (current, done) =
                            generation.active_evidence1008(verified.reservation(), reader)?;
                        if done
                            .as_ref()
                            .is_none_or(|v| v.encode() != retained.finalized_ack)
                        {
                            return Err(invalid(
                                "target recovery finalization differs before rename",
                            ));
                        }
                        let challenge = crate::WsfrTargetLiveChallenge1014::new(
                            &verified, &current, enrollment, witnesses,
                        )?;
                        let signature = reader.sign(&challenge.signing_message()).to_bytes();
                        challenge.observe(signature)?;
                        pin.verify_path(stage)?;
                        parent_pin.verify_path(parent)?;
                        gate.verify()?;
                        if destination1011(target)? != destination {
                            return Err(invalid("target recovery destination changed"));
                        }
                        match fs::symlink_metadata(target) {
                            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                            Err(e) => return Err(e.into()),
                            Ok(_) => return Err(invalid("target recovery destination appeared")),
                        }
                        Ok(())
                    };
                let reconciled = cfmd_atomic_publish::reconcile_pinned_directory_noreplace1013(
                    target,
                    parent_pin.identity(),
                    |stage, id| {
                        validate(stage, id).map_err(|e| std::io::Error::other(format!("{e:?}")))
                    },
                )
                .map_err(|e| e.into_io_error())?;
                if !reconciled {
                    let stage = staging_candidate.ok_or_else(|| {
                        invalid("target recovery lacks exact original staging candidate")
                    })?;
                    if stage.parent() != Some(parent) || stage == target {
                        return Err(invalid("target recovery candidate must be private sibling"));
                    }
                    let pin = cfmd_atomic_publish::PinnedDirectory1013::open(stage)?;
                    validate(stage, pin.identity())?;
                    cfmd_atomic_publish::publish_pinned_directory_noreplace1013(
                        stage,
                        target,
                        parent_pin.identity(),
                        pin.identity(),
                    )
                    .map_err(|e| e.into_io_error())?;
                }
            }
            Err(e) => return Err(e.into()),
        }
        let target_pin = cfmd_atomic_publish::PinnedDirectory1013::open(target)?;
        let verify_publication = || -> Result<[u8; 32], DurabilityError> {
            gate.verify()?;
            parent_pin.verify_path(parent)?;
            target_pin.verify_path(target)?;
            if destination1011(target)? != destination
                || super::owner_resource1011::target_intent1013(
                    destination,
                    target_pin.identity(),
                    &issue,
                ) != intent
            {
                return Err(invalid("target recovery inode or intent differs"));
            }
            verify_marker1022(target, execution, intent)?;
            let (installed, _) = Self::open(target)?;
            installed.verify_foreign_installed_bytes836(&issue)?;
            target_pin.verify_path(target)?;
            parent_pin.verify_path(parent)?;
            gate.verify()?;
            resource1011(target)
        };
        let installed = verify_publication()?;
        if let Some(validate) = validate_native.take() {
            let (published, scan) = Self::open(target)?;
            published.verify_foreign_installed_bytes836(&issue)?;
            drop(published);
            validate(target, &scan)?;
            if verify_publication()? != installed {
                return Err(invalid("target recovery native readback changed"));
            }
        }
        target_pin.sync_all1020()?;
        parent_pin.sync_all1020()?;
        let result = target_completion1013(
            completion1011(4, context, &issue, Some(installed)),
            intent,
            execution,
        );
        let (completed, releasing) = journal.completion_phase1020(execution, result, intent)?;
        let (seq, head, index) = strict.previous();
        let local = seq == signed.frame.sequence;
        if seq > signed.frame.sequence || (!local && (completed || releasing)) {
            return Err(invalid(
                "target recovery local prefix or owner phase differs",
            ));
        }
        if !releasing {
            let (current, done) = generation.active_evidence1008(verified.reservation(), reader)?;
            if done
                .as_ref()
                .is_none_or(|v| v.encode() != retained.finalized_ack)
            {
                return Err(invalid("target recovery finalization differs"));
            }
            let challenge = crate::WsfrTargetLiveChallenge1014::new(
                &verified, &current, enrollment, witnesses,
            )?;
            let signature = reader.sign(&challenge.signing_message()).to_bytes();
            challenge.observe(signature)?;
        }
        let first = reply
            .record
            .as_ref()
            .ok_or_else(|| invalid("target recovery record missing"))?
            .clone();
        if first.phase == TransportSequencePhase1014::Prepared {
            if local
                || completed
                || releasing
                || reply.quiescent1015()
                || reply.highwater != seq
                || first.previous_event() != head
                || index.checked_add(1) != Some(first.index())
            {
                return Err(invalid("target recovery pending is not exact next"));
            }
            receiver_authority
                .replication
                .preflight_joint_target1020(&pins, signed)?;
            if verify_publication()? != installed {
                return Err(invalid("target recovery publication changed"));
            }
            let msg = TransportTargetObservation1014::signing_message(
                &pins,
                first.head(),
                installed,
                result,
            );
            let obs = TransportTargetObservation1014::from_signature(
                &pins,
                first.head(),
                installed,
                result,
                c.signer.sign(&msg).to_bytes(),
            )?;
            let record = c.client.commit_target(&obs)?;
            query = strict.query()?;
            reply = c.client.observe(&query)?;
            if reply.record.as_ref() != Some(&record) || reply.prepared1016() != Some(&first) {
                return Err(invalid("target recovery commit changed"));
            }
        }
        let verified_after = reply.verify_retained_target1019(&query, &pins, &c.roster)?;
        let record = reply
            .record
            .as_ref()
            .ok_or_else(|| invalid("target recovery committed record missing"))?;
        let prepared = reply
            .prepared1016()
            .ok_or_else(|| invalid("target recovery prepared missing"))?;
        if verified_after.execution_digest() != execution
            || verified_after.target_intent() != intent
            || record.phase != TransportSequencePhase1014::TargetCommitted
            || record
                .observation
                .as_ref()
                .is_none_or(|o| o.installed() != installed || o.result() != result)
        {
            return Err(invalid("target recovery exact result differs"));
        }
        if verify_publication()? != installed {
            return Err(invalid("target recovery publication changed"));
        }
        if local {
            if strict.checkpoint.as_ref() != Some(record)
                || !receiver_authority.replication_verified_source_issue834(trust, &issue)
                || receiver_authority
                    .replication
                    .transport_slot1012(execution)
                    .is_none_or(|slot| {
                        slot.epoch != pins.epoch
                            || slot.sender.raw() != pins.sender
                            || slot.sequence != seq
                            || slot.signature_digest != record.proposal.signature_digest1015()
                            || slot.frame_digest != record.proposal.frame_digest()
                            || slot.target != destination
                            || slot.installed != installed
                            || slot.result != result
                    })
            {
                return Err(invalid("target recovery local commit differs"));
            }
        } else {
            if prepared.previous_event() != head
                || index.checked_add(1) != Some(prepared.index())
                || prepared.index().checked_add(1) != Some(record.index())
                || receiver_authority
                    .replication
                    .transport_slot1012(execution)
                    .is_some()
            {
                return Err(invalid("target recovery would jump prefix"));
            }
            receiver_authority.with_durable_replication_mutation(|j| {
                j.commit_joint_target1020(
                    &pins,
                    prepared,
                    record,
                    intent,
                    reply.preimage1017(),
                    reply.evidence1019(),
                )
            })?;
        }
        if verify_publication()? != installed {
            return Err(invalid(
                "target recovery publication changed before release",
            ));
        }
        journal.complete_recovered_target1020(witnesses, reader, execution, result, intent)?;
        WsfrReadSession983::release_journal1006(&journal, witnesses, reader, true)?;
        gate.verify()?;
        target_pin.verify_path(target)?;
        Ok(())
    }

    /// An admitted WSFR owner is mandatory before the first wire read. The owner
    /// remains live until the actual installer records exact target publication
    /// and this owner durably commits the signed transport session, if present.
    /// Callback success alone is never Release authority.
    #[cfg(any(test, feature = "legacy-testkit"))]
    pub fn with_received_foreign_checkpoint_wire910<R: Read, F, T, E>(
        receiver_authority: &mut DurableRevisionStore,
        witnesses: &mut [IndependentSourceWitness979<'_>],
        wsfr: WsfrReadSession983,
        reader: &mut R,
        receiver_directory: &Path,
        source_trust: &TrustRootSet,
        policy: &ReplicationPeerAuthPolicy,
        original_issue: &SignedReplicationPeerEvidence,
        install: F,
        transport: Option<(
            &mut ReplicationTransportIngress,
            &SignedReplicationTransportFrame,
        )>,
    ) -> Result<T, E>
    where
        F: for<'a> FnOnce(
            &Path,
            super::foreign_install836::ForeignCheckpointRead972<'a>,
        ) -> Result<T, E>,
        E: From<DurabilityError>,
    {
        if receiver_authority.replication.strict_transport1015() {
            return Err(invalid(
                "strict transport requires independent target custodian; local wire disabled",
            )
            .into());
        }
        let original_source =
            *Self::verify_foreign_signed_source_issue910(source_trust, policy, original_issue)?;
        let admitted_source = WsfrSource982::from_verified_original(
            source_trust,
            policy,
            original_issue,
            wsfr.source_issuer_key(),
        )?;
        wsfr.verify_exact_source(admitted_source)?;
        let cohort = ReceiverWitnessEnrollment980::new(policy.cluster, witnesses)?;
        if wsfr.enrollment_commitment() != cohort.commitment() {
            return Err(
                invalid("wire WSFR permit and immutable receiver witness cohort disagree").into(),
            );
        }
        receiver_authority.verify_receiver_witness_enrollment980(witnesses, policy.cluster)?;
        receiver_authority.durably_observe_source_witness_intersection980(
            witnesses,
            source_trust,
            policy,
            original_issue,
        )?;
        let authority_resource = resource1011(
            receiver_authority
                .directory()
                .ok_or_else(|| invalid("wire receiver lacks resource directory"))?,
        )?;
        let target_resource = destination1011(receiver_directory)?;
        let (role, context) = match transport.as_ref() {
            Some((_, signed)) => (
                4,
                context1011(
                    4,
                    &[
                        authority_resource,
                        target_resource,
                        transport_contract1011(signed)?,
                    ],
                ),
            ),
            None => (3, context1011(3, &[authority_resource, target_resource])),
        };
        let staged_transport = if let Some((ingress, signed)) = transport {
            if signed.frame.sender != original_source.origin
                || !matches!(&signed.frame.payload,
                    ReplicationTransportPayload::PeerEvidence(peer) if peer == original_issue)
            {
                return Err(
                    invalid("source transfer session does not bind exact source issue").into(),
                );
            }
            if receiver_authority
                .replication_transport_committed_sequence913(
                    signed.frame.trust_epoch,
                    signed.frame.sender,
                )
                .is_some_and(|seen| signed.frame.sequence <= seen)
            {
                return Err(invalid("durable replication transport replay").into());
            }
            let mut staged = ingress.clone();
            staged.accept(policy, source_trust, signed)?;
            Some((ingress, signed, staged))
        } else {
            None
        };
        match fs::symlink_metadata(receiver_directory) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(DurabilityError::from(error).into()),
            Ok(_) => return Err(invalid("wire receiver requires absent target").into()),
        }
        let binding = wsfr.bind_target_execution1013(context)?;
        let incoming = Self::read_received_foreign_checkpoint_wire910(
            reader,
            receiver_directory,
            &original_source,
        )?;
        receiver_authority.durably_observe_source_witness_intersection980(
            witnesses,
            source_trust,
            policy,
            original_issue,
        )?;
        let verified = VerifiedWireSource972::mint(
            &incoming,
            &original_source,
            receiver_directory,
            &wsfr,
            &binding,
            target_resource,
        );
        let installed = install(
            &incoming.path,
            super::foreign_install836::ForeignCheckpointRead972::verified_wire(&verified),
        )?;
        verified.require_publication1011()?;
        if destination1011(receiver_directory)? != target_resource {
            return Err(
                invalid("wire destination resource changed before transport commit").into(),
            );
        }
        let installed_resource = resource1011(receiver_directory)?;
        let intent = verified
            .intent
            .borrow()
            .as_ref()
            .ok_or_else(|| invalid("wire publication lacks target intent"))?
            .intent;
        let result = target_completion1013(
            completion1011(role, context, &original_source, Some(installed_resource)),
            intent,
            binding.digest1012(),
        );
        if let Some((ingress, signed, staged)) = staged_transport {
            receiver_authority.durably_commit_transport_slot1012(
                source_trust,
                signed,
                &binding,
                target_resource,
                installed_resource,
                result,
            )?;
            *ingress = staged;
        }
        verified.require_publication1011()?;
        if destination1011(receiver_directory)? != target_resource
            || resource1011(receiver_directory)? != installed_resource
        {
            return Err(invalid("wire destination resource changed before Release").into());
        }
        // Keep both actual publication pins alive through WXC2 and Release;
        // only the borrowed session wrapper must be destroyed before consuming it.
        let prepared = verified
            .intent
            .borrow_mut()
            .take()
            .ok_or_else(|| invalid("wire target intent disappeared"))?;
        let publication = verified
            .publication
            .borrow_mut()
            .take()
            .ok_or_else(|| invalid("wire publication disappeared"))?;
        drop(incoming);
        drop(verified);
        wsfr.finish_target_execution1013(binding, result, intent)?;
        drop(publication);
        drop(prepared);
        Ok(installed)
    }
}
