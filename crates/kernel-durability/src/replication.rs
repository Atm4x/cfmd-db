use std::collections::{BTreeMap, BTreeSet};

use kernel_auth::{KeyId, Sha256Digest};
use kernel_change::RevisionEffectId;
use kernel_types::RevisionId;

use crate::domain::DurableRevisionEffectRecord;
use crate::runtime::DurabilityError;

fn protocol(reason: &'static str) -> DurabilityError {
    DurabilityError::Protocol { offset: 0, reason }
}

/// Stable origin namespace for replicated causal event identities.
/// Origin zero is reserved for the local store's existing effect allocator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ReplicaId(u64);

impl ReplicaId {
    #[must_use]
    pub const fn new(raw: u64) -> Self {
        Self(raw)
    }

    #[must_use]
    pub const fn raw(self) -> u64 {
        self.0
    }
}

/// Stable logical branch identity. Branch identity is not a `RevisionId`: a
/// branch advances through revisions while retaining one durable lifecycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ReplicationBranchId(u128);

impl ReplicationBranchId {
    #[must_use]
    pub const fn new(raw: u128) -> Self {
        Self(raw)
    }

    #[must_use]
    pub const fn raw(self) -> u128 {
        self.0
    }
}

/// Durable ordering witness produced by an external sequencer/consensus path.
/// This crate validates uniqueness and replay stability of the ordered slot; it
/// deliberately does not pretend to implement membership, signatures, quorum
/// transport, leader election, or failure detection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DurableSequencerOrder {
    pub sequencer: ReplicaId,
    pub epoch: u64,
    pub position: u64,
}

/// Source-generation identity declared when the replicated effect is born.
/// Persisted with the original REIC ingest, never reconstructed from RevisionId.
/// This is an identity claim, not an issuer attestation or WAL-release proof:
/// remote bytes still need independent original-issuer and post-fsync checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReplicatedSourceBinding831 {
    pub membership_epoch: u64,
    pub material: ReplicationPublishedSourceMaterial830,
}

impl ReplicatedSourceBinding831 {
    pub(crate) fn validate(self) -> Result<(), DurabilityError> {
        if self.membership_epoch == 0 || self.material.source_generation == 0 {
            return Err(protocol(
                "replicated source binding has zero epoch or generation",
            ));
        }
        if [
            self.material.semantic_digest,
            self.material.physical_digest,
            self.material.retained_suffix_digest,
        ]
        .iter()
        .any(|digest| digest.0 == [0; 32])
        {
            return Err(protocol(
                "replicated source binding has empty material commitment",
            ));
        }
        Ok(())
    }
}

/// Branch-scoped source identity, with no false global ordering of forks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ReplicatedSourceKey831 {
    pub origin: ReplicaId,
    pub branch: ReplicationBranchId,
    pub membership_epoch: u64,
    pub source_generation: u64,
}

/// A branch-qualified identity issued from an *original, authenticated* source
/// journal record. Local effect IDs alone are not portable across sibling forks.
/// The immutable source manifest root is retained to prevent equal generation
/// numbers in different signed publications from becoming interchangeable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct AuthenticatedBranchEffect852 {
    pub source: ReplicatedSourceKey831,
    pub manifest_root: Sha256Digest,
    pub effect: RevisionEffectId,
    pub source_revision: RevisionId,
    pub target_revision: RevisionId,
}

/// Typed, authenticated original-WAL evidence that one committed Carrier
/// transition claims to reverse another source-qualified transition. This is
/// not permission to merge branches or release either source's WAL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthenticatedCarrierPreimage853 {
    pub owner: kernel_model::CarrierOwner,
    pub occurrence: kernel_types::StableRowHandle,
    pub raw_row: Vec<kernel_model::Value>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthenticatedBranchInverseOf853 {
    pub original: AuthenticatedBranchEffect852,
    pub inverse: AuthenticatedBranchEffect852,
    pub original_carrier_steps: usize,
    pub preimages: Vec<AuthenticatedCarrierPreimage853>,
}

/// Construct the canonical intent marker before inverse publication. Unlike
/// inverse-of.851, the original is identified by its signed branch generation
/// and immutable root, not merely by an allocator-local effect number.
#[must_use]
pub fn native_branch_inverse_of_guard853(
    original: &AuthenticatedBranchEffect852,
    inverse_origin: ReplicaId,
    inverse_branch: ReplicationBranchId,
    inverse_membership_epoch: u64,
    inverse_source: RevisionId,
    inverse_target: RevisionId,
    step_count: usize,
) -> crate::ClientIntentGuardDigest {
    let mut bytes = b"cfmd.native-branch-inverse-of.853\0".to_vec();
    bytes.extend_from_slice(&original.source.origin.raw().to_le_bytes());
    bytes.extend_from_slice(&original.source.branch.raw().to_le_bytes());
    bytes.extend_from_slice(&original.source.membership_epoch.to_le_bytes());
    bytes.extend_from_slice(&original.source.source_generation.to_le_bytes());
    bytes.extend_from_slice(&original.manifest_root.0);
    bytes.extend_from_slice(&original.effect.0.to_le_bytes());
    bytes.extend_from_slice(&original.source_revision.raw().to_le_bytes());
    bytes.extend_from_slice(&original.target_revision.raw().to_le_bytes());
    bytes.extend_from_slice(&inverse_origin.raw().to_le_bytes());
    bytes.extend_from_slice(&inverse_branch.raw().to_le_bytes());
    bytes.extend_from_slice(&inverse_membership_epoch.to_le_bytes());
    bytes.extend_from_slice(&inverse_source.raw().to_le_bytes());
    bytes.extend_from_slice(&inverse_target.raw().to_le_bytes());
    bytes.extend_from_slice(&(step_count as u64).to_le_bytes());
    crate::ClientIntentGuardDigest::canonical(&bytes)
}

/// Versioned native inverse intent committed against TWO separately signed
/// original source generations. The child issue certifies the pre-inverse
/// checkpoint; the inverse's own effect is bound by the actual WAL record and
/// verified separately after publication. A signed child checkpoint is not a
/// proof that a remote receiver has installed the later inverse WAL suffix.
#[must_use]
pub fn native_dual_signed_branch_inverse_guard857(
    original: &AuthenticatedBranchEffect852,
    child: &ReplicationSourceIssue834,
    inverse_source: RevisionId,
    inverse_target: RevisionId,
    step_count: usize,
) -> crate::ClientIntentGuardDigest {
    let legacy = native_branch_inverse_of_guard853(
        original,
        child.origin,
        child.branch,
        child.membership_epoch,
        inverse_source,
        inverse_target,
        step_count,
    );
    let mut bytes = b"cfmd.native-dual-signed-branch-inverse.857\0".to_vec();
    bytes.extend_from_slice(&legacy.0);
    bytes.extend_from_slice(&child.origin.raw().to_le_bytes());
    bytes.extend_from_slice(&child.branch.raw().to_le_bytes());
    bytes.extend_from_slice(&child.membership_epoch.to_le_bytes());
    bytes.extend_from_slice(&child.source_generation.to_le_bytes());
    bytes.extend_from_slice(&child.checkpoint_revision.raw().to_le_bytes());
    bytes.extend_from_slice(&child.manifest_root.0);
    bytes.extend_from_slice(&child.semantic_digest.0);
    bytes.extend_from_slice(&child.physical_digest.0);
    bytes.extend_from_slice(&child.retained_suffix_digest.0);
    crate::ClientIntentGuardDigest::canonical(&bytes)
}

/// Exhaustive projection of source-attributed remote effects *and the original
/// causal prerequisites issued at admission*. Unknown/legacy readers remain
/// unresolved. This is never a permit to erase source history.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ReplicatedSourceFrontier831 {
    pub by_source: BTreeMap<ReplicatedSourceKey831, BTreeSet<RevisionEffectId>>,
    pub unattributed: BTreeSet<RevisionEffectId>,
    pub total_effects: usize,
    pub requires_by_source:
        BTreeMap<ReplicatedSourceKey831, BTreeSet<(RevisionEffectId, RevisionEffectId)>>,
    pub unresolved_prerequisites: BTreeSet<(RevisionEffectId, RevisionEffectId)>,
    pub total_prerequisites: usize,
}

impl ReplicatedSourceFrontier831 {
    #[must_use]
    pub fn conserves_effects(&self) -> bool {
        let mut unique = BTreeSet::new();
        for effects in self.by_source.values() {
            for effect in effects {
                if !unique.insert(*effect) {
                    return false;
                }
            }
        }
        for effect in &self.unattributed {
            if !unique.insert(*effect) {
                return false;
            }
        }
        if unique.len() != self.total_effects {
            return false;
        }
        let mut edges = BTreeSet::new();
        for required in self.requires_by_source.values() {
            for edge in required {
                if !edges.insert(*edge) {
                    return false;
                }
                if !unique.contains(&edge.0) {
                    return false;
                }
            }
        }
        for edge in &self.unresolved_prerequisites {
            if !edges.insert(*edge) {
                return false;
            }
            if !unique.contains(&edge.0) {
                return false;
            }
        }
        edges.len() == self.total_prerequisites
    }
}

/// Remote effect envelope admitted into the durable branch journal.
/// The effect itself remains the same REIC causal record used by local commits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplicatedEffectEnvelope {
    pub origin: ReplicaId,
    pub origin_sequence: u64,
    pub branch: ReplicationBranchId,
    pub effect: DurableRevisionEffectRecord,
    pub ordered_by: DurableSequencerOrder,
    /// Immutable, origin-declared generation binding. None for legacy events.
    pub source_binding: Option<ReplicatedSourceBinding831>,
}

impl ReplicatedEffectEnvelope {
    /// Commitment to the complete canonical envelope, including ordering, causal
    /// prerequisites, executable intent, change, branch and source binding.
    pub fn vote_digest1044(&self) -> Result<Sha256Digest, DurabilityError> {
        Ok(kernel_auth::sha256(&codec::encode_ingest(self)?))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReplicationBranchHead {
    pub branch: ReplicationBranchId,
    pub head_revision: RevisionId,
    pub head_effect: RevisionEffectId,
    pub retired: bool,
}

/// Durable voting configuration for replication admission. Authentication of
/// individual acknowledgements belongs to the transport/security adapter; this
/// type is the authority-side membership and threshold contract.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplicationMembership {
    pub epoch: u64,
    pub members: BTreeSet<ReplicaId>,
    pub quorum_size: usize,
}

impl ReplicationMembership {
    fn validate(&self) -> Result<(), DurabilityError> {
        if self.epoch == 0 || self.members.is_empty() {
            return Err(protocol(
                "replication membership is empty or has zero epoch",
            ));
        }
        if self.members.iter().any(|member| member.raw() == 0) {
            return Err(protocol("replication membership contains replica zero"));
        }
        if self.quorum_size == 0
            || self.quorum_size > self.members.len()
            || self.quorum_size <= self.members.len() / 2
        {
            return Err(protocol(
                "replication membership quorum is not a strict majority",
            ));
        }
        Ok(())
    }
}

/// Proof that a membership replacement was accepted by the prior membership.
/// Bootstrap uses an empty acknowledgement set because no prior membership
/// exists; every later epoch requires the old epoch's configured quorum.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplicationMembershipChange {
    pub next: ReplicationMembership,
    pub acknowledged_by_previous: BTreeSet<ReplicaId>,
}

/// Structural quorum evidence for one already-local-durable replicated effect.
/// Signatures/MACs are intentionally outside this value; callers must only
/// construct it from authenticated peer acknowledgements.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplicationQuorumCertificate {
    pub effect: RevisionEffectId,
    pub membership_epoch: u64,
    pub acknowledged_by: BTreeSet<ReplicaId>,
}

/// One authenticated peer vote for an already-local-durable replicated
/// effect. Authentication is performed by the transport/security adapter;
/// this journal makes the vote durable and enforces vote-once for the global
/// decision position in one membership epoch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReplicationEffectVote {
    pub voter: ReplicaId,
    pub effect: RevisionEffectId,
    pub effect_digest: Sha256Digest,
    pub membership_epoch: u64,
}

/// One durable vote for the successor of a membership epoch. A voter may bind
/// itself to only one successor configuration for a given previous epoch.
/// This intentionally favours safety over liveness until a full election/
/// locking protocol is introduced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplicationMembershipVote {
    pub voter: ReplicaId,
    pub previous_membership_epoch: u64,
    pub term: u64,
    pub next: ReplicationMembership,
}

/// Durable promise that one membership voter will not vote in a lower term.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReplicationTermPromise {
    pub voter: ReplicaId,
    pub membership_epoch: u64,
    pub term: u64,
}

/// Durable vote-for-leader. One voter may vote for only one candidate in one term.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReplicationLeaderVote {
    pub voter: ReplicaId,
    pub membership_epoch: u64,
    pub term: u64,
    pub candidate: ReplicaId,
}

/// Quorum-backed leader authority for one membership epoch and term.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplicationLeaderCertificate {
    pub membership_epoch: u64,
    pub term: u64,
    pub leader: ReplicaId,
    pub acknowledged_by: BTreeSet<ReplicaId>,
}

/// Term-bound vote for one globally ordered decision position.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReplicationDecisionVote {
    pub voter: ReplicaId,
    pub membership_epoch: u64,
    pub term: u64,
    pub leader: ReplicaId,
    pub position: u64,
    pub effect: RevisionEffectId,
    pub effect_digest: Sha256Digest,
    pub carried_from_term: Option<u64>,
}

/// Durable quorum lock. Once a position is locked, later terms may only carry
/// the same value forward and must name the prior lock term explicitly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplicationDecisionLock {
    pub membership_epoch: u64,
    pub term: u64,
    pub leader: ReplicaId,
    pub position: u64,
    pub effect: RevisionEffectId,
    pub effect_digest: Sha256Digest,
    pub acknowledged_by: BTreeSet<ReplicaId>,
    pub carried_from_term: Option<u64>,
}

/// Joint-consensus evidence for a membership transition. The same successor
/// configuration is acknowledged by quorums of both the old and new sets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplicationJointMembershipCertificate {
    pub previous_membership_epoch: u64,
    pub term: u64,
    pub leader: ReplicaId,
    pub next: ReplicationMembership,
    pub acknowledged_by_previous: BTreeSet<ReplicaId>,
    pub acknowledged_by_next: BTreeSet<ReplicaId>,
}

/// Stable cluster namespace included in every peer-authentication signature.
/// Cross-cluster replay therefore cannot turn a valid peer signature into
/// authority for another CFMD deployment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ReplicationClusterId(pub [u8; 32]);

/// Durable mapping from replication identities to the currently authorized
/// trust-root keys. The verifying key bytes themselves remain owned by
/// `kernel-auth`; this journal persists only key identities and the trust epoch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplicationPeerAuthPolicy {
    pub cluster: ReplicationClusterId,
    pub trust_epoch: u64,
    pub peer_keys: BTreeMap<ReplicaId, KeyId>,
}

/// Signed acknowledgement by either side of a joint-membership transition.
/// The full successor membership is represented by its canonical digest so a
/// signature cannot be replayed onto a different configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReplicationJointMembershipAck {
    pub voter: ReplicaId,
    pub previous_membership_epoch: u64,
    pub next_membership_epoch: u64,
    pub term: u64,
    pub leader: ReplicaId,
    pub next_membership_digest: Sha256Digest,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ReplicationLockSummary {
    pub position: u64,
    pub term: u64,
    pub effect: RevisionEffectId,
    pub effect_digest: Sha256Digest,
}

/// Peer recovery statement used after a durable quorum-loss fence. Every
/// recovery voter reports the lock frontier it knows; recovery is allowed only
/// when the local journal has reconciled the union of those durable locks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplicationRecoveryAck {
    pub voter: ReplicaId,
    pub membership_epoch: u64,
    pub recovery_term: u64,
    pub leader: ReplicaId,
    pub locks: Vec<ReplicationLockSummary>,
}

/// A peer's source-authenticated statement that it durably installed one
/// checkpoint and its retained suffix. This is evidence, not by itself a
/// release authorization; the publisher must also certify local source
/// identity, all affected peers and reconfiguration/rejoin fencing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReplicationCheckpointInstallAck828 {
    pub voter: ReplicaId,
    pub membership_epoch: u64,
    pub source_generation: u64,
    pub checkpoint_revision: RevisionId,
    pub retention_floor: RevisionId,
    pub semantic_digest: Sha256Digest,
    pub physical_digest: Sha256Digest,
    pub retained_suffix_digest: Sha256Digest,
}

/// Original source-issued proof. The `origin` signs the immutable published
/// root and the exact causal branch and checkpoint/suffix identity. A signed
/// claim alone does not prove installation by any remote consumer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReplicationSourceIssue834 {
    pub origin: ReplicaId,
    pub branch: ReplicationBranchId,
    pub membership_epoch: u64,
    pub source_generation: u64,
    pub checkpoint_revision: RevisionId,
    pub manifest_root: Sha256Digest,
    pub semantic_digest: Sha256Digest,
    pub physical_digest: Sha256Digest,
    pub retained_suffix_digest: Sha256Digest,
}

/// Durable candidate roster from the ORIGINAL authority, not a global
/// membership-closure proof or erasure permission. All historical epochs and
/// observed actor namespaces are retained; unknown offline/fork aliases remain
/// unresolved until an independently anchored rejoin fence exists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OriginalSourceOwnerRoster969 {
    pub source: ReplicationSourceIssue834,
    pub birth_commitment: Sha256Digest,
    pub historical_epoch_members: BTreeMap<u64, BTreeSet<ReplicaId>>,
    pub observed_actors: BTreeSet<ReplicaId>,
    pub observed_source_namespaces: BTreeSet<ReplicatedSourceKey831>,
}

/// A reader-scoped, signed admission bound to one exact original native birth.
/// This is an observable capability, not evidence that all offline readers enrolled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReplicationReaderCapability970 {
    pub reader: ReplicaId,
    pub source: ReplicationSourceIssue834,
    pub birth_commitment: Sha256Digest,
    pub capability_id: Sha256Digest,
}

/// Signed relinquishment of a previously admitted reader capability.
/// It does NOT attest transferred inverse/Physical obligations or authorize erasure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReplicationReaderRelease970 {
    pub admission: ReplicationReaderCapability970,
    pub handoff_digest: Sha256Digest,
}

/// An installation transition asserted by the installer after its own published
/// checkpoint was read back. It must reference the exact first-issued source.
/// Journal admission authenticates the peer and source linkage, not the foreign
/// disk: only the installer's native store may construct the candidate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReplicationInstalledSource835 {
    pub installer: ReplicaId,
    pub source: ReplicationSourceIssue834,
    pub retention_floor: RevisionId,
}

/// The authenticated parent relation retained by the *child's original metadata publisher*.
/// Only the parent's already-committed, signed SourceIssue may issue this binding.
/// It never authorizes retention release on its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForkBirthParent845 {
    pub cluster: ReplicationClusterId,
    pub signed_source: SignedReplicationPeerEvidence,
    pub fork_revision: RevisionId,
    pub causal_coverage_root: RevisionId,
}

impl ForkBirthParent845 {
    pub fn source(&self) -> Option<ReplicationSourceIssue834> {
        match &self.signed_source.evidence {
            ReplicationPeerEvidence::SourceIssue(issue) => Some(*issue),
            _ => None,
        }
    }

    pub fn structurally_valid(&self) -> bool {
        let Some(issue) = self.source() else {
            return false;
        };
        self.cluster.0 != [0; 32]
            && self.signed_source.trust_epoch != 0
            && issue.membership_epoch != 0
            && issue.source_generation != 0
            && issue.origin.raw() != 0
            && issue.branch.raw() != 0
            && issue.checkpoint_revision == self.fork_revision
            && self.causal_coverage_root <= self.fork_revision
            && issue.manifest_root.0 != [0; 32]
            && issue.semantic_digest.0 != [0; 32]
            && issue.physical_digest.0 != [0; 32]
    }

    /// Verification requires the parent's externally supplied trust roots;
    /// child metadata is not permitted to introduce its own trust anchor.
    pub fn verify_origin(&self, trust: &kernel_auth::TrustRootSet) -> bool {
        if !self.structurally_valid() || trust.epoch() != self.signed_source.trust_epoch {
            return false;
        }
        let Ok(message) = replication_peer_evidence_signing_message(
            self.cluster,
            self.signed_source.trust_epoch,
            self.signed_source.signer,
            &self.signed_source.evidence,
        ) else {
            return false;
        };
        trust
            .verify_message(
                self.signed_source.signer,
                &message,
                &self.signed_source.signature,
            )
            .is_ok()
    }
}

/// Signed receiver attestation that the original journal contains an exact
/// historic Carrier material-transfer edge. Not a release/retirement permit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReplicationHistoricalOwnerAck923 {
    pub source: ReplicationSourceIssue834,
    pub installer: ReplicaId,
    pub effect: RevisionEffectId,
    pub source_revision: RevisionId,
    pub target_revision: RevisionId,
    pub transfer_digest: Sha256Digest,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReplicationPeerEvidence {
    TermPromise(ReplicationTermPromise),
    LeaderVote(ReplicationLeaderVote),
    EffectVote(ReplicationEffectVote),
    MembershipVote(ReplicationMembershipVote),
    DecisionVote(ReplicationDecisionVote),
    JointMembershipAck(ReplicationJointMembershipAck),
    RecoveryAck(ReplicationRecoveryAck),
    CheckpointInstallAck(ReplicationCheckpointInstallAck828),
    SourceIssue(ReplicationSourceIssue834),
    InstalledSource(ReplicationInstalledSource835),
    HistoricalOwnerAck923(ReplicationHistoricalOwnerAck923),
    ReaderCapability970(ReplicationReaderCapability970),
    ReaderRelease970(ReplicationReaderRelease970),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignedReplicationPeerEvidence {
    pub trust_epoch: u64,
    pub signer: KeyId,
    pub evidence: ReplicationPeerEvidence,
    pub signature: [u8; 64],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReplicationAuthenticationReceipt {
    pub proof_digest: Sha256Digest,
    pub payload_digest: Sha256Digest,
    pub trust_epoch: u64,
    pub voter: ReplicaId,
    pub signer: KeyId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReplicationQuorumLoss {
    pub membership_epoch: u64,
    pub observed_term: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplicationRecoveryCertificate {
    pub membership_epoch: u64,
    pub recovery_term: u64,
    pub leader: ReplicaId,
    pub acknowledged_by: BTreeSet<ReplicaId>,
    pub reconciled_locks: Vec<ReplicationLockSummary>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReplicationQuorumAvailability {
    Available { membership_epoch: u64, term: u64 },
    Lost(ReplicationQuorumLoss),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ReplicationEffectStage {
    Received,
    LocalDurable,
    QuorumDurable,
    Published,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReplicationIngestOutcome {
    Inserted,
    AlreadyPresent,
}

/// Read-only accounting of every live replication-authority dependency on history.
/// These counts are not a release certificate: membership and protocol evidence
/// remain pinned until a distinct, source-authenticated retention-floor protocol
/// can prove that all affected peers possess the replacement checkpoint.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ReplicationRetentionPins827 {
    pub causal: usize,
    pub membership: usize,
    pub consensus: usize,
    pub authentication: usize,
    pub recovery: usize,
    pub publication: usize,
    pub storage: usize,
}

impl ReplicationRetentionPins827 {
    #[must_use]
    pub fn is_pinned(self) -> bool {
        [
            self.causal,
            self.membership,
            self.consensus,
            self.authentication,
            self.recovery,
            self.publication,
            self.storage,
        ]
        .into_iter()
        .any(|count| count != 0)
    }
}

/// Immutable local publisher-issued generation root stored by the original
/// directory manifest's atomic rename. This is neither a remote signature nor
/// an attestation that an arbitrary caller authored a native Physical source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReplicationOriginalGenerationIssue833 {
    pub generation: u64,
    pub checkpoint_revision: RevisionId,
    pub published_head: RevisionId,
    pub immutable_root: Sha256Digest,
}

/// Canonical material of one *original published directory* checkpoint.
/// This proves equality to durable local bytes, not original native issuance,
/// remote post-fsync installation, old-epoch fencing or retention release.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReplicationPublishedSourceMaterial830 {
    pub source_generation: u64,
    pub checkpoint_revision: RevisionId,
    pub semantic_digest: Sha256Digest,
    pub physical_digest: Sha256Digest,
    pub retained_suffix_digest: Sha256Digest,
}

impl ReplicationPublishedSourceMaterial830 {
    #[must_use]
    pub fn matches_ack(self, ack: &ReplicationCheckpointInstallAck828) -> bool {
        self.source_generation == ack.source_generation
            && self.checkpoint_revision == ack.checkpoint_revision
            && ack.retention_floor <= self.checkpoint_revision
            && self.semantic_digest == ack.semantic_digest
            && self.physical_digest == ack.physical_digest
            && self.retained_suffix_digest == ack.retained_suffix_digest
    }
}

/// A canonical authority owner whose first durable record contains an exact
/// effect identity, rather than an inferred revision or current branch head.
/// Attribution means "depends on this generation", not "safe to release it".
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ReplicationSourceOwner837 {
    CausalEffect(RevisionEffectId),
    SequencerSlot(DurableSequencerOrder),
    QuorumCertificate(RevisionEffectId),
    EffectVote(u64, u64, ReplicaId),
    DecisionVote(u64, u64, u64, ReplicaId),
    DecisionLock(u64),
    PublishedEffect(RevisionEffectId),
}

/// Composite readers preserve the identities of all original causal inputs.
/// Their retained source sets describe observed dependencies, not substitutes
/// for historical preimages or a permission to erase any WAL generation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ReplicationCompositeReader838 {
    BranchHead(ReplicationBranchId),
    RevisionFrontier(RevisionId),
    PublishedBranch(ReplicationBranchId),
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ReplicationCompositeSources838 {
    pub sources: BTreeSet<ReplicatedSourceKey831>,
    /// Original causal edges with no birth-time generation, or absent history.
    pub unresolved_effects: BTreeSet<RevisionEffectId>,
    /// The original REIC journal cannot by itself establish inverse preimage
    /// equivalence, even if every currently visible effect has a SourceKey.
    pub historical_preimage_unproven: bool,
}

impl ReplicationCompositeSources838 {
    #[must_use]
    pub fn is_pinned(&self) -> bool {
        self.historical_preimage_unproven || !self.unresolved_effects.is_empty()
    }
}

/// Causal owner antichain projected from the original replication journal.
/// Each terminal is a real causal successor of a source-bound effect. Terminal
/// domination does not imply physical or inverse equivalence: no retirement
/// authority is granted by this read-only projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplicationCausalOwnerFrontier915 {
    pub source: ReplicatedSourceKey831,
    pub direct_owners: BTreeSet<RevisionEffectId>,
    pub maximal_causal_owners: BTreeSet<RevisionEffectId>,
    pub unattributed_consumers: BTreeSet<RevisionEffectId>,
    pub missing_prerequisites: BTreeSet<(RevisionEffectId, RevisionEffectId)>,
    pub causal_cycle: bool,
    pub composite_readers: BTreeSet<ReplicationCompositeReader838>,
    pub installer_claimants: BTreeSet<ReplicaId>,
    pub original_source_issued: bool,
}

impl ReplicationCausalOwnerFrontier915 {
    pub(crate) fn new(source: ReplicatedSourceKey831) -> Self {
        Self {
            source,
            direct_owners: BTreeSet::new(),
            maximal_causal_owners: BTreeSet::new(),
            unattributed_consumers: BTreeSet::new(),
            missing_prerequisites: BTreeSet::new(),
            causal_cycle: false,
            composite_readers: BTreeSet::new(),
            installer_claimants: BTreeSet::new(),
            original_source_issued: false,
        }
    }

    /// An inverse-aware, remote-fenced replacement is not derivable from causal
    /// edges or installation claims alone. Existing source owners stay pinned.
    #[must_use]
    pub fn has_unreplaced_owners(&self) -> bool {
        !self.direct_owners.is_empty()
            || !self.maximal_causal_owners.is_empty()
            || !self.composite_readers.is_empty()
            || !self.missing_prerequisites.is_empty()
            || !self.unattributed_consumers.is_empty()
            || !self.installer_claimants.is_empty()
            || self.original_source_issued
            || self.causal_cycle
    }
}

/// Source-generation projection of persisted evidence. All non-generation-addressed
/// authority remains unresolved; the structure is never a retention permit.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ReplicationDependencyFrontier830 {
    pub checkpoint_install_claims: BTreeMap<u64, BTreeMap<u64, BTreeSet<ReplicaId>>>,
    pub retained_signature_claims: BTreeMap<u64, BTreeMap<u64, BTreeSet<ReplicaId>>>,
    pub source_issues: BTreeSet<(u64, ReplicaId, ReplicationBranchId, u64)>,
    pub source_installation_claims:
        BTreeMap<(u64, ReplicaId, ReplicationBranchId, u64), BTreeSet<ReplicaId>>,
    /// Original-effect-keyed first-created reader owners. Multi-generation
    /// branch heads, membership and source-free legacy records remain pinned.
    pub source_owners: BTreeMap<ReplicatedSourceKey831, BTreeSet<ReplicationSourceOwner837>>,
    /// Read-only multi-source ownership of branch, frontier and publication
    /// readers. These owners remain counted in unresolved retention pins.
    pub composite_readers: BTreeMap<ReplicationCompositeReader838, ReplicationCompositeSources838>,
    pub expected_composite_readers: usize,
    pub unresolved: ReplicationRetentionPins827,
    pub total: ReplicationRetentionPins827,
}

impl ReplicationDependencyFrontier830 {
    /// The projection must neither lose nor invent a canonical journal owner.
    #[must_use]
    pub fn conserves_authority(&self) -> bool {
        let witnessed = self
            .checkpoint_install_claims
            .values()
            .flat_map(BTreeMap::values)
            .map(BTreeSet::len)
            .sum::<usize>();
        let installs = self
            .source_installation_claims
            .values()
            .map(BTreeSet::len)
            .sum::<usize>();
        let Some(attributed) = witnessed
            .checked_add(self.source_issues.len())
            .and_then(|count| count.checked_add(installs))
        else {
            return false;
        };
        let mut unique_owners = BTreeSet::new();
        let mut causal = 0usize;
        let mut consensus = 0usize;
        let mut publication = 0usize;
        for owners in self.source_owners.values() {
            for owner in owners {
                if !unique_owners.insert(*owner) {
                    return false;
                }
                match owner {
                    ReplicationSourceOwner837::CausalEffect(_)
                    | ReplicationSourceOwner837::SequencerSlot(_) => causal += 1,
                    ReplicationSourceOwner837::PublishedEffect(_) => publication += 1,
                    ReplicationSourceOwner837::QuorumCertificate(_)
                    | ReplicationSourceOwner837::EffectVote(..)
                    | ReplicationSourceOwner837::DecisionVote(..)
                    | ReplicationSourceOwner837::DecisionLock(_) => consensus += 1,
                }
            }
        }
        if self.composite_readers.len() != self.expected_composite_readers
            || self.composite_readers.iter().any(|(reader, dependency)| {
                (dependency.sources.is_empty()
                    && dependency.unresolved_effects.is_empty()
                    && !dependency.historical_preimage_unproven)
                    || (matches!(
                        reader,
                        ReplicationCompositeReader838::BranchHead(_)
                            | ReplicationCompositeReader838::RevisionFrontier(_)
                            | ReplicationCompositeReader838::PublishedBranch(_)
                    ) && !dependency.historical_preimage_unproven)
                    || dependency.sources.iter().any(|key| {
                        !self.source_owners.get(key).is_some_and(|owners| {
                            owners.iter().any(|owner| {
                                matches!(owner, ReplicationSourceOwner837::CausalEffect(_))
                            })
                        })
                    })
            })
        {
            return false;
        }
        self.source_installation_claims
            .keys()
            .all(|key| self.source_issues.contains(key))
            && self.unresolved.causal.checked_add(causal) == Some(self.total.causal)
            && self.unresolved.membership == self.total.membership
            && self.unresolved.consensus.checked_add(consensus) == Some(self.total.consensus)
            && self.unresolved.authentication == self.total.authentication
            && self.unresolved.publication.checked_add(publication) == Some(self.total.publication)
            && self.unresolved.storage == self.total.storage
            && self.unresolved.recovery.checked_add(attributed) == Some(self.total.recovery)
            && self
                .retained_signature_claims
                .iter()
                .all(|(generation, epochs)| {
                    epochs.iter().all(|(epoch, signers)| {
                        self.checkpoint_install_claims
                            .get(generation)
                            .and_then(|owners| owners.get(epoch))
                            .is_some_and(|all| signers.is_subset(all))
                    })
                })
    }
}

pub(crate) mod authority;
mod historical_trust;
mod historical_trust_journal;
pub use historical_trust::{
    HistoricalTrustTransition860, VerifiedHistoricalSourceIssue860,
    historical_policy_transition_message860, verify_historical_signed_source_issue860,
    verify_historical_source_at_pinned_head860,
};
pub use historical_trust::{VerifiedHistoricalTrustChain861, verify_historical_trust_chain861};
pub use historical_trust_journal::HistoricalTrustAnchor861;
pub(crate) mod codec;

pub use codec::{
    replicated_effect_id, replicated_origin, replication_membership_digest,
    replication_peer_evidence_signing_message,
};

#[cfg(test)]
mod tests;
