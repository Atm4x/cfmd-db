use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use crate::{IndependentSourceWitness979, WsfrReadSession983, WsfrSource982};
#[cfg(not(target_os = "linux"))]
use cfmd_atomic_publish::publish_directory_noreplace;
use cfmd_atomic_publish::{NamespaceCommitState, PinnedDirectory1013};
#[cfg(target_os = "linux")]
use cfmd_atomic_publish::{
    publish_pinned_directory_noreplace1013, reconcile_pinned_directory_noreplace1013,
};
use kernel_auth::TrustRootSet;
use kernel_types::RevisionId;

use crate::replication::{
    ReplicaId, ReplicationInstalledSource835, ReplicationPeerAuthPolicy, ReplicationPeerEvidence,
    ReplicationSourceIssue834, SignedReplicationPeerEvidence,
    replication_peer_evidence_signing_message,
};
use crate::runtime::DurabilityError;

use super::DurableRevisionStore;
use super::file_io::sync_directory;
use super::generation_layout::native_causal_path;
use super::manifest::{
    immutable_files833, issued_root833, publish_manifest_with_hook, read_current_manifest,
};
use super::owner_resource1011::{
    PreparedTarget1013, SourceCustody1011, completion1011, context1011, destination1011,
    peer_contract1011, resource1011, target_completion1013,
};
use super::publication_protocol::{NoStoreFault, PublicationAttempt};

fn refuse(reason: &'static str) -> DurabilityError {
    DurabilityError::Protocol { offset: 0, reason }
}

/// A directory import must prove either original-source read authority or
/// possession of an exact receiver-private wire staging witness. The second
/// form cannot be constructed by a caller of this public API.
pub struct ForeignCheckpointRead972<'a> {
    authority: ForeignCheckpointReadAuthority972<'a>,
}

enum ForeignCheckpointReadAuthority972<'a> {
    Original {
        wsfr: Option<WsfrReadSession983>,
        grant: &'a SignedReplicationPeerEvidence,
        receiver_authority: &'a mut DurableRevisionStore,
        witnesses: Vec<IndependentSourceWitness979<'a>>,
        execution: Option<(
            SourceCustody1011,
            crate::wsfr_generation999::ExecutionBinding1011,
            [u8; 32],
            [u8; 32],
        )>,
        intent: Option<PreparedTarget1013>,
    },
    VerifiedWire(&'a super::foreign_wire910::VerifiedWireSource972<'a>),
}

impl<'a> ForeignCheckpointRead972<'a> {
    #[cfg(any(test, feature = "legacy-testkit"))]
    pub fn original(
        grant: &'a SignedReplicationPeerEvidence,
        receiver_authority: &'a mut DurableRevisionStore,
        witnesses: Vec<IndependentSourceWitness979<'a>>,
        wsfr: WsfrReadSession983,
    ) -> Self {
        Self {
            authority: ForeignCheckpointReadAuthority972::Original {
                wsfr: Some(wsfr),
                grant,
                receiver_authority,
                witnesses,
                execution: None,
                intent: None,
            },
        }
    }

    pub(super) fn verified_wire(
        proof: &'a super::foreign_wire910::VerifiedWireSource972<'a>,
    ) -> Self {
        Self {
            authority: ForeignCheckpointReadAuthority972::VerifiedWire(proof),
        }
    }

    fn authenticate(
        &mut self,
        source_directory: &Path,
        receiver_directory: &Path,
        source_trust: &TrustRootSet,
        policy: &ReplicationPeerAuthPolicy,
        original_issue: &SignedReplicationPeerEvidence,
        issue: &ReplicationSourceIssue834,
    ) -> Result<Option<File>, DurabilityError> {
        match &mut self.authority {
            ForeignCheckpointReadAuthority972::Original {
                wsfr,
                grant,
                receiver_authority,
                witnesses,
                execution,
                ..
            } => {
                if receiver_authority.replication.strict_transport1015() {
                    return Err(refuse(
                        "strict transport requires independent target custodian; original local install disabled",
                    ));
                }
                let source = WsfrSource982::from_verified_original(
                    source_trust,
                    policy,
                    original_issue,
                    wsfr.as_ref()
                        .ok_or_else(|| refuse("original read lacks WSFR permit"))?
                        .source_issuer_key(),
                )?;
                wsfr.as_ref()
                    .ok_or_else(|| refuse("original read requires active WSFR session"))?
                    .verify_exact_source(source)?;
                let presented =
                    crate::ReceiverWitnessEnrollment980::new(policy.cluster, witnesses)?;
                if wsfr
                    .as_ref()
                    .ok_or_else(|| refuse("WSFR read session is missing"))?
                    .enrollment_commitment()
                    != presented.commitment()
                {
                    return Err(refuse(
                        "WSFR permit and receiver immutable witness cohort disagree",
                    ));
                }

                ensure_distinct_receiver_authority977(
                    receiver_authority.replication_journal_path(),
                    source_directory,
                )?;
                receiver_authority.verify_fenced_foreign_source_issue911(
                    source_trust,
                    policy,
                    original_issue,
                )?;
                receiver_authority.durably_observe_source_witness_intersection980(
                    witnesses,
                    source_trust,
                    policy,
                    original_issue,
                )?;
                if execution.is_some() {
                    return Err(refuse("original execution already bound"));
                }
                let custody = SourceCustody1011::acquire(source_directory)?;
                let authority_resource = resource1011(
                    receiver_authority
                        .directory()
                        .ok_or_else(|| refuse("original receiver lacks resource directory"))?,
                )?;
                let target_resource = destination1011(receiver_directory)?;
                let context = context1011(
                    2,
                    &[
                        custody.identity(),
                        authority_resource,
                        target_resource,
                        peer_contract1011(grant),
                    ],
                );
                let binding = wsfr
                    .as_ref()
                    .ok_or_else(|| refuse("original execution lacks WSFR owner"))?
                    .bind_target_execution1013(context)?;
                custody.verify_path(source_directory)?;
                *execution = Some((custody, binding, context, target_resource));
                let journal_path = source_directory.join("replication.cfre");
                let mut journal_file = File::open(&journal_path)?;
                journal_file.lock_shared()?;
                let mut frames = Vec::new();
                journal_file.read_to_end(&mut frames)?;
                let source_journal = super::ReplicationAuthorityJournal::open_single_file(
                    &journal_path,
                    &frames,
                    &[],
                )?;
                source_journal.authenticate_source_read971(issue, grant)?;
                Ok(Some(journal_file))
            }
            ForeignCheckpointReadAuthority972::VerifiedWire(proof) => {
                proof.require_target1011(receiver_directory)?;
                if !proof.matches(source_directory, issue) {
                    return Err(refuse("verified wire staging identity or source mismatch"));
                }
                Ok(None)
            }
        }
    }
    fn retain_stage_for_intent1021(&self) -> bool {
        matches!(&self.authority,ForeignCheckpointReadAuthority972::VerifiedWire(proof) if proof.retain_stage_for_intent1021())
    }

    fn prepare_publication1013(
        &mut self,
        staging: &Path,
        target: &Path,
        issue: &ReplicationSourceIssue834,
        parent: [u8; 24],
        stage: [u8; 24],
    ) -> Result<(), DurabilityError> {
        match &mut self.authority {
            ForeignCheckpointReadAuthority972::Original {
                wsfr,
                execution,
                intent,
                ..
            } => {
                if intent.is_some() {
                    return Err(refuse("original target intent already prepared"));
                }
                let (_, binding, _, destination) = execution
                    .as_ref()
                    .ok_or_else(|| refuse("original target intent lacks execution"))?;
                *intent = Some(PreparedTarget1013::prepare(
                    wsfr.as_ref()
                        .ok_or_else(|| refuse("original target intent lacks owner"))?,
                    binding,
                    staging,
                    target,
                    issue,
                    *destination,
                    parent,
                    stage,
                )?);
                Ok(())
            }
            ForeignCheckpointReadAuthority972::VerifiedWire(proof) => {
                proof.prepare_publication1013(staging, target, issue, parent, stage)
            }
        }
    }

    fn record_publication1011(
        &self,
        target: &Path,
        issue: &ReplicationSourceIssue834,
    ) -> Result<(), DurabilityError> {
        match &self.authority {
            ForeignCheckpointReadAuthority972::VerifiedWire(proof) => {
                proof.record_publication1011(target, issue)
            }
            ForeignCheckpointReadAuthority972::Original { intent, .. } => intent
                .as_ref()
                .ok_or_else(|| refuse("original publication lacks pre-rename intent"))?
                .verify(target, issue),
        }
    }

    fn release_after_publication(
        &mut self,
        target: &Path,
        issue: &ReplicationSourceIssue834,
    ) -> Result<(), DurabilityError> {
        if let ForeignCheckpointReadAuthority972::Original {
            wsfr,
            execution,
            intent,
            ..
        } = &mut self.authority
        {
            let (custody, binding, context, target_resource) = execution
                .take()
                .ok_or_else(|| refuse("original publication lacks exact resource execution"))?;
            custody.verify()?;
            if destination1011(target)? != target_resource {
                return Err(refuse("original destination changed"));
            }
            let prepared = intent
                .take()
                .ok_or_else(|| refuse("original release lacks target intent"))?;
            prepared.verify(target, issue)?;
            let result = target_completion1013(
                completion1011(2, context, issue, Some(resource1011(target)?)),
                prepared.intent,
                binding.digest1012(),
            );
            let session = wsfr
                .take()
                .ok_or_else(|| refuse("original WSFR session already consumed"))?;
            session.finish_target_execution1013(binding, result, prepared.intent)?;
            drop(custody);
        }
        Ok(())
    }

    fn verify_fence(
        &mut self,
        source_directory: &Path,
        source_trust: &TrustRootSet,
        policy: &ReplicationPeerAuthPolicy,
        original_issue: &SignedReplicationPeerEvidence,
    ) -> Result<(), DurabilityError> {
        if let ForeignCheckpointReadAuthority972::Original {
            receiver_authority,
            witnesses,
            execution,
            ..
        } = &mut self.authority
        {
            execution
                .as_ref()
                .ok_or_else(|| refuse("original source lacks resource custody"))?
                .0
                .verify_path(source_directory)?;
            ensure_distinct_receiver_authority977(
                receiver_authority.replication_journal_path(),
                source_directory,
            )?;
            receiver_authority.verify_fenced_foreign_source_issue911(
                source_trust,
                policy,
                original_issue,
            )?;
            receiver_authority.durably_observe_source_witness_intersection980(
                witnesses,
                source_trust,
                policy,
                original_issue,
            )?;
        }
        Ok(())
    }
}

fn ensure_distinct_receiver_authority977(
    receiver_journal: &Path,
    source_directory: &Path,
) -> Result<(), DurabilityError> {
    let source_journal = source_directory.join("replication.cfre");
    if fs::canonicalize(receiver_journal)? == fs::canonicalize(&source_journal)? {
        return Err(refuse(
            "original source cannot authorize itself as receiver",
        ));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let receiver = fs::metadata(receiver_journal)?;
        let source = fs::metadata(source_journal)?;
        if receiver.dev() == source.dev() && receiver.ino() == source.ino() {
            return Err(refuse(
                "hard-linked original source cannot act as receiver authority",
            ));
        }
    }
    Ok(())
}

fn copy_durable(from: &Path, to: &Path) -> Result<(), DurabilityError> {
    if !from.is_file() || from.is_symlink() {
        return Err(refuse("foreign installation source file missing or linked"));
    }
    let mut source = File::open(from)?;
    let mut target = OpenOptions::new().create_new(true).write(true).open(to)?;
    let mut bytes = [0_u8; 64 * 1024];
    loop {
        let len = source.read(&mut bytes)?;
        if len == 0 {
            break;
        }
        target.write_all(&bytes[..len])?;
    }
    target.sync_all()?;
    Ok(())
}

struct ForeignInstallStagingGuard836 {
    path: PathBuf,
    armed: bool,
    #[cfg(unix)]
    device: u64,
    #[cfg(unix)]
    inode: u64,
}

impl Drop for ForeignInstallStagingGuard836 {
    fn drop(&mut self) {
        if !self.armed {
            return;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            let Ok(actual) = fs::symlink_metadata(&self.path) else {
                return;
            };
            if !actual.is_dir() || actual.dev() != self.device || actual.ino() != self.inode {
                return;
            }
        }
        #[cfg(target_os = "linux")]
        {
            let _ = cfmd_atomic_publish::cleanup_owned_staging_directory(
                &self.path,
                self.device,
                self.inode,
            );
        }
        #[cfg(not(target_os = "linux"))]
        let _ = fs::remove_dir_all(&self.path);
    }
}

impl DurableRevisionStore {
    /// Authenticate original signed issuance before any network data is read.
    pub fn verify_foreign_signed_source_issue910<'a>(
        trust: &TrustRootSet,
        policy: &ReplicationPeerAuthPolicy,
        original_issue: &'a SignedReplicationPeerEvidence,
    ) -> Result<&'a ReplicationSourceIssue834, DurabilityError> {
        let ReplicationPeerEvidence::SourceIssue(source) = &original_issue.evidence else {
            return Err(refuse(
                "foreign install requires original signed source issuance",
            ));
        };
        if source.origin.raw() == 0
            || source.branch.raw() == 0
            || source.membership_epoch == 0
            || source.source_generation == 0
            || source.checkpoint_revision.raw() == 0
            || policy.trust_epoch != trust.epoch()
            || original_issue.trust_epoch != policy.trust_epoch
            || policy.peer_keys.get(&source.origin) != Some(&original_issue.signer)
            || [
                source.manifest_root,
                source.semantic_digest,
                source.physical_digest,
                source.retained_suffix_digest,
            ]
            .iter()
            .any(|digest| digest.0 == [0; 32])
        {
            return Err(refuse(
                "foreign install origin identity or policy does not match",
            ));
        }
        let message = replication_peer_evidence_signing_message(
            policy.cluster,
            original_issue.trust_epoch,
            original_issue.signer,
            &original_issue.evidence,
        )?;
        trust
            .verify_message(original_issue.signer, &message, &original_issue.signature)
            .map_err(|_| refuse("foreign install origin signature invalid"))?;
        Ok(source)
    }

    /// Admits an original signed source only against the current, replayed
    /// membership and authenticated peer policy of this canonical store.
    /// A valid old signature alone cannot bypass the durable rejoin epoch.
    pub fn verify_fenced_foreign_source_issue911(
        &self,
        trust: &TrustRootSet,
        policy: &ReplicationPeerAuthPolicy,
        original_issue: &SignedReplicationPeerEvidence,
    ) -> Result<(), DurabilityError> {
        if self.requires_recovery() {
            return Err(refuse(
                "foreign wire rejoin authority requires recovered durable state",
            ));
        }
        let source = Self::verify_foreign_signed_source_issue910(trust, policy, original_issue)?;
        let current = self
            .current_replication_membership()
            .ok_or_else(|| refuse("foreign wire rejoin requires a durable membership epoch"))?;
        if current.epoch != source.membership_epoch
            || !current.members.contains(&source.origin)
            || self.replication_peer_auth_policy() != Some(policy)
            || self
                .replication
                .source_issue_fenced_by_remote_floor966(source)
            || self
                .replication
                .source_issue_fenced_by_authenticated_issuance967(source)
        {
            return Err(refuse(
                "foreign wire source is fenced by canonical membership or peer policy",
            ));
        }
        Ok(())
    }

    /// Receiver-owned, directory-only transfer of one original published native
    /// source generation. The target must not exist: staging is never reused,
    /// and only the original manifest publisher issues its generation root.
    /// The receiver reopens and verifies *its own* synced bytes before return.
    /// No installer signature, WAL-release permit or remote acknowledgement is
    /// generated here; the receiver must independently sign after this returns.
    #[cfg(any(test, feature = "legacy-testkit"))]
    pub fn receive_foreign_checkpoint836(
        source_directory: &Path,
        receiver_directory: &Path,
        trust: &TrustRootSet,
        policy: &ReplicationPeerAuthPolicy,
        original_issue: &SignedReplicationPeerEvidence,
        read_authority: ForeignCheckpointRead972<'_>,
    ) -> Result<(Self, crate::runtime::RecoveryScan), DurabilityError> {
        Self::receive_foreign_checkpoint_with_staged_validator902(
            source_directory,
            receiver_directory,
            trust,
            policy,
            original_issue,
            read_authority,
            |_, _| Ok(()),
        )
    }

    /// Apply a caller's native admission to the fsynced, signed staging
    /// generation before it is ever published under the receiver's name.
    /// The original publisher remains the sole installation authority.
    pub fn receive_foreign_checkpoint_with_staged_validator902<F>(
        source_directory: &Path,
        receiver_directory: &Path,
        trust: &TrustRootSet,
        policy: &ReplicationPeerAuthPolicy,
        original_issue: &SignedReplicationPeerEvidence,
        mut read_authority: ForeignCheckpointRead972<'_>,
        validate_native: F,
    ) -> Result<(Self, crate::runtime::RecoveryScan), DurabilityError>
    where
        F: FnOnce(&Path, &crate::runtime::RecoveryScan) -> Result<(), DurabilityError>,
    {
        let source = Self::verify_foreign_signed_source_issue910(trust, policy, original_issue)?;
        let original_source_read_lease = read_authority.authenticate(
            source_directory,
            receiver_directory,
            trust,
            policy,
            original_issue,
            source,
        )?;
        if source_directory == receiver_directory
            || receiver_directory.exists()
            || source_directory.is_symlink()
            || !source_directory.is_dir()
        {
            return Err(refuse(
                "foreign install requires distinct source and absent target",
            ));
        }
        let parent = receiver_directory
            .parent()
            .ok_or_else(|| refuse("foreign install target has no parent"))?;
        if !parent.is_dir() || parent.is_symlink() {
            return Err(refuse(
                "foreign install parent must exist and be a real directory",
            ));
        }
        let publication_parent = PinnedDirectory1013::open(parent)?;
        let manifest = read_current_manifest(source_directory)?;
        if manifest.generation != source.source_generation
            || manifest.base_revision != source.checkpoint_revision
            || issued_root833(source_directory, manifest.generation)? != source.manifest_root
        {
            return Err(refuse(
                "foreign install source manifest is not origin-issued material",
            ));
        }
        let mut native_validation = Some(validate_native);
        #[cfg(target_os = "linux")]
        {
            // After a process crash, a claimed staging inode can remain in a
            // destination-bound private lease. Reuse it only after repeating
            // the original signed durability and native Plan admission.
            let reconciled = reconcile_pinned_directory_noreplace1013(
                receiver_directory,
                publication_parent.identity(),
                |pending, stage| {
                    let (staged, scan) = Self::open(pending)
                        .map_err(|error| std::io::Error::other(format!("{error:?}")))?;
                    staged
                        .verify_foreign_installed_bytes836(source)
                        .map_err(|error| std::io::Error::other(format!("{error:?}")))?;
                    drop(staged);
                    native_validation
                        .take()
                        .expect("native validator used only once")(
                        pending, &scan
                    )
                    .map_err(|error| std::io::Error::other(format!("{error:?}")))?;
                    let (reopened, _) = Self::open(pending)
                        .map_err(|error| std::io::Error::other(format!("{error:?}")))?;
                    reopened
                        .verify_foreign_installed_bytes836(source)
                        .map_err(|error| std::io::Error::other(format!("{error:?}")))?;
                    drop(reopened);
                    read_authority
                        .verify_fence(source_directory, trust, policy, original_issue)
                        .map_err(|error| std::io::Error::other(format!("{error:?}")))?;
                    read_authority
                        .prepare_publication1013(
                            pending,
                            receiver_directory,
                            source,
                            publication_parent.identity(),
                            stage,
                        )
                        .map_err(|error| std::io::Error::other(format!("{error:?}")))?;
                    Ok(())
                },
            );
            match reconciled {
                Ok(true) => {
                    read_authority.verify_fence(source_directory, trust, policy, original_issue)?;
                    let (receiver, scan) = Self::open(receiver_directory)?;
                    receiver.verify_foreign_installed_bytes836(source)?;
                    read_authority.record_publication1011(receiver_directory, source)?;
                    drop(original_source_read_lease);
                    read_authority.release_after_publication(receiver_directory, source)?;
                    return Ok((receiver, scan));
                }
                Ok(false) => {}
                Err(error) => return Err(error.into_io_error().into()),
            }
        }
        let staging =
            receiver_directory.with_extension(format!("cfmd-installing-{}", std::process::id()));
        fs::create_dir(&staging)?;
        // This scope owns the fresh, unpublished directory. Every early error,
        // including partial copy and manifest publication, must withdraw it.
        #[cfg(unix)]
        use std::os::unix::fs::MetadataExt;
        #[cfg(unix)]
        let staging_identity = fs::symlink_metadata(&staging)?;
        let mut staging_guard = ForeignInstallStagingGuard836 {
            path: staging.clone(),
            armed: true,
            #[cfg(unix)]
            device: staging_identity.dev(),
            #[cfg(unix)]
            inode: staging_identity.ino(),
        };
        let publication_stage = PinnedDirectory1013::open(&staging)?;
        for (_, path) in immutable_files833(source_directory, manifest.generation)? {
            let name = path
                .file_name()
                .ok_or_else(|| refuse("foreign install file has no name"))?;
            copy_durable(&path, &staging.join(name))?;
        }
        copy_durable(
            &native_causal_path(source_directory, manifest.generation),
            &native_causal_path(&staging, manifest.generation),
        )?;
        sync_directory(&staging)?;
        let mut hook = NoStoreFault;
        let mut publication = PublicationAttempt::default();
        publish_manifest_with_hook(&staging, manifest, &mut hook, &mut publication)?;
        if issued_root833(&staging, manifest.generation)? != source.manifest_root {
            return Err(refuse("foreign install received immutable root mismatch"));
        }
        sync_directory(&staging)?;
        // An authentic Ed25519 signature is insufficient if its claimed
        // WAL suffix digest does not match the actually installed bytes.
        // Never publish an unverified staging directory under the receiver name.
        let (staged_store, staged_scan) = Self::open(&staging)?;
        staged_store.verify_foreign_installed_bytes836(source)?;
        drop(staged_store);
        native_validation
            .take()
            .expect("native validator used only once")(&staging, &staged_scan)?;
        // Native admission must not silently change the signed bytes in staging.
        let (staged_after, _) = Self::open(&staging)?;
        staged_after.verify_foreign_installed_bytes836(source)?;
        drop(staged_after);
        let current_staging = fs::symlink_metadata(&staging)?;
        if !current_staging.is_dir() || current_staging.file_type().is_symlink() {
            return Err(refuse(
                "foreign staging directory replaced before publication",
            ));
        }
        #[cfg(unix)]
        if current_staging.dev() != staging_identity.dev()
            || current_staging.ino() != staging_identity.ino()
        {
            return Err(refuse("foreign staging directory ownership changed"));
        }
        read_authority.verify_fence(source_directory, trust, policy, original_issue)?;
        if fs::symlink_metadata(receiver_directory).is_ok() {
            return Err(refuse(
                "foreign install receiver appeared during staged admission",
            ));
        }
        // Once intent publication may have started, its exact staging inode is
        // recovery material. A failed remote reply is not proof that Prepared
        // was never committed. Retain it even when the RPC returns an error.
        if read_authority.retain_stage_for_intent1021() {
            publication_stage.sync_all1020()?;
            publication_parent.sync_all1020()?;
            staging_guard.armed = false;
        }
        read_authority.prepare_publication1013(
            &staging,
            receiver_directory,
            source,
            publication_parent.identity(),
            publication_stage.identity(),
        )?;
        // Linux claims the exact verified inode into a pinned private lease
        // before publication, so a concurrent namespace substitution cannot
        // redirect the source of the final atomic no-replace rename.
        #[cfg(target_os = "linux")]
        let publication = publish_pinned_directory_noreplace1013(
            &staging,
            receiver_directory,
            publication_parent.identity(),
            publication_stage.identity(),
        );
        #[cfg(not(target_os = "linux"))]
        let publication = publish_directory_noreplace(&staging, receiver_directory);
        match publication {
            Ok(()) => staging_guard.armed = false,
            Err(failure) => {
                if failure.namespace_commit_state() != NamespaceCommitState::NotCommitted {
                    staging_guard.armed = false;
                }
                return Err(failure.into_io_error().into());
            }
        }
        // The platform publisher has already performed its own parent-directory
        // durability barrier on the pinned directory descriptor (Linux), or
        // requested a write-through move (Windows). No path-based second sync.

        let (receiver, scan) = Self::open(receiver_directory)?;
        receiver.verify_foreign_installed_bytes836(source)?;
        read_authority.record_publication1011(receiver_directory, source)?;
        drop(original_source_read_lease);
        read_authority.release_after_publication(receiver_directory, source)?;
        Ok((receiver, scan))
    }

    pub(super) fn verify_foreign_installed_bytes836(
        &self,
        source: &ReplicationSourceIssue834,
    ) -> Result<(), DurabilityError> {
        if self
            .replication_original_generation_issue833()?
            .is_none_or(|root| {
                root.generation != source.source_generation
                    || root.checkpoint_revision != source.checkpoint_revision
                    || root.immutable_root != source.manifest_root
            })
            || self
                .replication_published_source_material830()?
                .is_none_or(|material| {
                    material.source_generation != source.source_generation
                        || material.checkpoint_revision != source.checkpoint_revision
                        || material.semantic_digest != source.semantic_digest
                        || material.physical_digest != source.physical_digest
                        || material.retained_suffix_digest != source.retained_suffix_digest
                })
        {
            return Err(refuse(
                "foreign install readback does not reproduce signed source",
            ));
        }
        Ok(())
    }

    /// Receive a signed source only after auditing its complete original
    /// RelationData Carrier lineage on unpublished, authenticated staging.
    /// The retention audit precedes any replication-owner pinning and the sole
    /// atomic publication; an invalid Carrier never receives a public name.
    #[cfg(any(test, feature = "legacy-testkit"))]
    pub fn receive_foreign_checkpoint_with_original_carrier_audit900(
        source_directory: &Path,
        receiver_directory: &Path,
        trust: &TrustRootSet,
        policy: &ReplicationPeerAuthPolicy,
        original_issue: &SignedReplicationPeerEvidence,
        read_authority: ForeignCheckpointRead972<'_>,
        head: RevisionId,
        retention_epoch: u64,
    ) -> Result<
        (
            Self,
            crate::runtime::RecoveryScan,
            super::OriginalRelationCarrierDependencies806,
        ),
        DurabilityError,
    > {
        let mut admitted_dependencies = None;
        let (receiver, scan) = Self::receive_foreign_checkpoint_with_staged_validator902(
            source_directory,
            receiver_directory,
            trust,
            policy,
            original_issue,
            read_authority,
            |staging, _| {
                let (mut store, _) = Self::open(staging)?;
                admitted_dependencies =
                    Some(store.audit_original_relation_carrier_dependencies_by_id807(
                        head,
                        retention_epoch,
                    )?);
                Ok(())
            },
        )?;
        let dependencies = admitted_dependencies
            .ok_or_else(|| refuse("foreign Carrier admission did not produce dependencies"))?;
        Ok((receiver, scan, dependencies))
    }

    /// Installer-side observation after cold-replay or receive. The first
    /// origin issue must already be authenticated in this receiver's own
    /// original journal; all immutable and retained-WAL bytes are rechecked.
    /// Returns an unsigned transition only, never a fabricated peer signature.
    pub fn replication_received_installed_source836(
        &self,
        trust: &TrustRootSet,
        source: &ReplicationSourceIssue834,
        installer: ReplicaId,
        retention_floor: RevisionId,
    ) -> Result<Option<ReplicationInstalledSource835>, DurabilityError> {
        if installer.raw() == 0
            || retention_floor.raw() == 0
            || retention_floor > source.checkpoint_revision
            || !self.replication_verified_source_issue834(trust, source)
            || !self
                .replication
                .current_membership()
                .is_some_and(|membership| {
                    membership.epoch == source.membership_epoch
                        && membership.members.contains(&installer)
                        && membership.members.contains(&source.origin)
                })
            || self.poisoned
            || self.streaming_checkpoint.is_some()
        {
            return Ok(None);
        }
        let Some(root) = self.replication_original_generation_issue833()? else {
            return Ok(None);
        };
        let Some(material) = self.replication_published_source_material830()? else {
            return Ok(None);
        };
        if root.generation != source.source_generation
            || root.checkpoint_revision != source.checkpoint_revision
            || root.immutable_root != source.manifest_root
            || material.source_generation != source.source_generation
            || material.checkpoint_revision != source.checkpoint_revision
            || material.semantic_digest != source.semantic_digest
            || material.physical_digest != source.physical_digest
            || material.retained_suffix_digest != source.retained_suffix_digest
        {
            return Ok(None);
        }
        Ok(Some(ReplicationInstalledSource835 {
            installer,
            source: *source,
            retention_floor,
        }))
    }
}
