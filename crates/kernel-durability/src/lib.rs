mod binary_codec;
use binary_codec::BinarySource;
mod checkpoint;
mod descriptor;
mod domain;
mod durable_format;
mod freshness_tcp;
pub use freshness_tcp::WsfrTargetLiveChallenge1014;
pub use store::PinnedGroupRetryAuthority1275;
mod historical_ack1025;
mod wsfr982;
mod wsfr_history1010;
pub use historical_ack1025::TransportHistoricalSourcePin1025;
#[doc(hidden)]
pub use store::NativeMigrationIoScope1694;
pub use store::owner_resource1011::SourceCustody1011;
pub use store::{
    PartialProductReplay1166, PartialReplayBoundaryH0016, ReplayCutAuthorityH0001,
    ReplayCutInputH0005, ReplayCutPublicationIoH0009, ReplayCutResultH0001,
    ReplayCutScratchDebtH0012, ReplayCutWorkH0005, VerifiedReplayCutH0005,
};
mod transport_sequence1014;
#[cfg(target_os = "linux")]
pub use transport_sequence1014::{
    ManagedCutoverObservation1024, ManagedCutoverPhase1024, ManagedCutoverSpec1024,
};
pub use transport_sequence1014::{
    TcpTransportSequenceClient1014, TcpTransportSequenceServer1014, TransportLanePins1014,
    TransportSequenceAdmission1017, TransportSequenceLedger1014, TransportSequencePhase1014,
    TransportSequenceProposal1014, TransportSequenceQuery1014, TransportSequenceRecord1014,
    TransportSequenceReply1014, TransportTargetObservation1014, TransportTargetPins1019,
    TransportTargetRecovery1014,
};
mod wsfr_generation999;
pub use wsfr_generation999::{
    OwnedWsfrTargetEvidence1019, TcpWsfrGenerationAuthority999,
    TcpWsfrGenerationAuthorityClient999, VerifiedWsfrTargetEvidence1014, WsfrAdmissionJournal1005,
    WsfrGenerationFinalization1000, WsfrGenerationReservation999, WsfrTargetEvidenceBytes1014,
    WsfrTargetEvidencePins1014,
};
mod wsfr_anchor989;
mod wsfr_anchor_tcp990;
mod wsfr_state_anchor992;
pub use wsfr_anchor_tcp990::{
    TcpWsfrAnchorCohortReadServer991, TcpWsfrAnchorReadServer990, TcpWsfrAnchorReadVerifier990,
    WsfrAnchorCohortEnrollment991,
};
pub use wsfr_anchor989::{WsfrAnchorVerifier989, WsfrMonotoneAnchor989, WsfrTrustHead989};
pub use wsfr_state_anchor992::{
    TcpWsfrSourceStateAnchorServer992, TcpWsfrSourceStateAnchorVerifier992, WsfrSourceAnchorHead993,
};
pub use wsfr982::{
    SignedWsfrTransition982, WitnessReaderRegistry982, WsfrAuthenticatedMembershipSuccessor988,
    WsfrAuthenticatedSuccessor987, WsfrMembershipEvidence996, WsfrPhase982, WsfrReadPermit982,
    WsfrReadSession983, WsfrReader982, WsfrReceipt982, WsfrRetirementProof982, WsfrSource982,
    WsfrSourceExportSession985, WsfrTransitionKind982, WsfrTrustedIssuer983, WsfrWitness982,
    freeze_witness_source982, observe_witness_source1026, open_witness_source982,
    retire_witness_source982,
};
mod source_external_fence974;
mod source_witness_intersection979;
pub use source_external_fence974::{
    ReceiverExternalEnrollment976, advance_independent_source_floor974,
    verify_independent_source_floor974,
};
mod source_witness_enrollment980;
pub use source_witness_enrollment980::{ReceiverWitnessEnrollment980, SourceWitnessIdentity980};
pub use source_witness_intersection979::{
    IndependentSourceWitness979, SourceWitnessIntersection979,
    advance_source_witness_intersection979, verify_source_witness_intersection979,
};
mod history_frames1034;
mod metadata;
mod native_causal_codec;
mod native_causal_journal;
mod native_causal_segment;
mod pinned_read_h0006;
/// Shared ceilings for the native residual encoder and pre-PREPARE placement admission.
pub const MIGRATION_RESIDUAL_OBJECT_BYTES1114: usize = 64 * 1024;
pub const MIGRATION_RESIDUAL_FRAGMENT_LIMIT1114: usize = 4096;
pub const MIGRATION_RESIDUAL_INSPECTED_BYTES1114: usize = 16 * 1024 * 1024;
mod platform_assurance;
mod realization;
mod replication;
mod replication_transport;
mod runtime;
mod semantic_compiler_policy;
pub use semantic_compiler_policy::DurableSemanticCompilerPolicy;
mod single_file;
mod storage_encryption;
mod store;
mod wal;
#[cfg(any(test, feature = "legacy-testkit"))]
mod wal_frame;
mod wal_payload;

pub use binary_codec::crc32c;
pub use checkpoint::{
    CheckpointBootstrapProposal, SourceNativeAdmissionImage390, SourceNativeBirthImage390,
    SourceNativeCheckpointImage, SourceNativeOccurrence, decode_source_native_checkpoint,
    parse_unadmitted_checkpoint_bootstrap,
};

pub(crate) use checkpoint::{
    decode_source_native_checkpoint_admission390, decode_source_native_checkpoint_births390,
};

/// Canonical row payload codec reused by direct physical checkpoint images.
/// The enclosing physical image is responsible for physical slot identities,
/// generations, FIFO links and a versioned integrity frame.
pub fn encode_checkpoint_rows(rows: &[Vec<kernel_model::Value>]) -> Result<Vec<u8>, CodecError> {
    let mut bytes = Vec::new();
    binary_codec::encode_rows(&mut bytes, rows)?;
    Ok(bytes)
}

/// A borrowed value from an authoritative row or typed physical column.
/// The canonical payload codec is independent of the in-memory layout.
#[derive(Clone, Copy)]
pub enum CheckpointCellRef1030<'a> {
    Unit,
    Bool(bool),
    I64(i64),
    F64Bits(u64),
    Text(&'a str),
    Value(&'a kernel_model::Value),
}

/// Append a canonical chunk directly from a borrowed row/cell iterator. Row
/// and column counts are checked exactly; on failure the destination is unchanged.
pub fn append_checkpoint_cells1030<'a, R, A: std::alloc::Allocator>(
    bytes: &mut Vec<u8, A>,
    count: usize,
    rows: impl IntoIterator<Item = (usize, R)>,
) -> Result<(), CodecError>
where
    R: IntoIterator<Item = Option<CheckpointCellRef1030<'a>>>,
{
    let start = bytes.len();
    let result = encode_checkpoint_cells1393(bytes, count, rows);
    if result.is_err() {
        bytes.truncate(start);
    }
    result
}

/// Hash the same canonical stream into an existing physical page prefix.
/// No full encoded chunk is allocated and the actual byte count is checked.
pub fn hash_checkpoint_cells1393<'a, R>(
    prefix: &[u8],
    expected_body: usize,
    count: usize,
    rows: impl IntoIterator<Item = (usize, R)>,
) -> Result<[u8; 32], CodecError>
where
    R: IntoIterator<Item = Option<CheckpointCellRef1030<'a>>>,
{
    use sha2::{Digest, Sha256};
    struct Sink {
        hash: Sha256,
        body: usize,
        limit: usize,
        overflow: bool,
    }
    impl binary_codec::BinarySink for Sink {
        fn push(&mut self, byte: u8) {
            self.extend_from_slice(&[byte]);
        }
        fn extend_from_slice(&mut self, bytes: &[u8]) {
            if self.overflow {
                return;
            }
            let Some(n) = self
                .body
                .checked_add(bytes.len())
                .filter(|n| *n <= self.limit)
            else {
                self.overflow = true;
                return;
            };
            self.hash.update(bytes);
            self.body = n;
        }
        fn check_budget1369(&self) -> Result<(), CodecError> {
            if self.overflow {
                Err(CodecError::LengthOverflow)
            } else {
                Ok(())
            }
        }
    }
    let mut sink = Sink {
        hash: Sha256::new(),
        body: 0,
        limit: expected_body,
        overflow: false,
    };
    sink.hash.update(prefix);
    encode_checkpoint_cells1393(&mut sink, count, rows)?;
    if sink.overflow || sink.body != expected_body {
        return Err(CodecError::LengthOverflow);
    }
    Ok(sink.hash.finalize().into())
}

fn encode_checkpoint_cells1393<'a, R>(
    bytes: &mut impl binary_codec::BinarySink,
    count: usize,
    rows: impl IntoIterator<Item = (usize, R)>,
) -> Result<(), CodecError>
where
    R: IntoIterator<Item = Option<CheckpointCellRef1030<'a>>>,
{
    use binary_codec::{encode_value, push_len};
    use kernel_model::Value;
    push_len(bytes, count)?;
    let mut seen = 0usize;
    for (columns, cells) in rows {
        seen = seen.checked_add(1).ok_or(CodecError::LengthOverflow)?;
        if seen > count {
            return Err(CodecError::LengthOverflow);
        }
        push_len(bytes, columns)?;
        let mut width = 0usize;
        for cell in cells {
            width = width.checked_add(1).ok_or(CodecError::LengthOverflow)?;
            if width > columns {
                return Err(CodecError::LengthOverflow);
            }
            match cell.ok_or(CodecError::LengthOverflow)? {
                CheckpointCellRef1030::Unit => encode_value(bytes, &Value::Unit, 0)?,
                CheckpointCellRef1030::Bool(v) => encode_value(bytes, &Value::Bool(v), 0)?,
                CheckpointCellRef1030::I64(v) => encode_value(bytes, &Value::I64(v), 0)?,
                CheckpointCellRef1030::F64Bits(v) => encode_value(bytes, &Value::F64Bits(v), 0)?,
                CheckpointCellRef1030::Text(v) => binary_codec::encode_text1030(bytes, v)?,
                CheckpointCellRef1030::Value(v) => encode_value(bytes, v, 0)?,
            }
        }
        if width != columns {
            return Err(CodecError::LengthOverflow);
        }
    }
    if seen != count {
        return Err(CodecError::LengthOverflow);
    }
    Ok(())
}

/// Append borrowed row slices through the same canonical cell encoder.
pub fn append_checkpoint_rows1030<'a, A: std::alloc::Allocator>(
    bytes: &mut Vec<u8, A>,
    count: usize,
    rows: impl IntoIterator<Item = &'a [kernel_model::Value]>,
) -> Result<(), CodecError> {
    append_checkpoint_cells1030(
        bytes,
        count,
        rows.into_iter().map(|row| {
            (
                row.len(),
                row.iter()
                    .map(|value| Some(CheckpointCellRef1030::Value(value))),
            )
        }),
    )
}

/// Canonical boundary checkpoint encoder for read-only selective-cut replay.
/// The returned bytes are not published or authenticated by this operation.
pub fn encode_revision_checkpoint_candidate740(
    revision: &kernel_revision::Revision,
) -> Result<Vec<u8>, CodecError> {
    checkpoint::encode_revision(revision)
}

/// Independently decode a proposed boundary checkpoint using the ordinary
/// checkpoint admission rules. Source authority must be checked separately.
pub fn decode_revision_checkpoint_candidate740(
    bytes: &[u8],
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<kernel_revision::Revision, DurabilityError> {
    checkpoint::decode_revision(bytes, registry)
}

/// Exact byte count of one Value using the canonical durability encoder.
/// Does not allocate a serialized buffer or copy the Value.
pub fn checkpoint_value_encoded_len(value: &kernel_model::Value) -> Result<usize, CodecError> {
    let mut sink = binary_codec::CountingBinarySink::default();
    binary_codec::encode_value(&mut sink, value, 0)?;
    usize::try_from(sink.len()?).map_err(|_| CodecError::LengthOverflow)
}

/// Exact byte count of canonical Text encoding without allocating an owned String.
pub fn checkpoint_text_encoded_len(text: &str) -> Result<usize, CodecError> {
    let mut sink = binary_codec::CountingBinarySink::default();
    binary_codec::encode_text1030(&mut sink, text)?;
    usize::try_from(sink.len()?).map_err(|_| CodecError::LengthOverflow)
}

/// Decode the same canonical row values with bounded lengths and no trailing
/// data. An invalid encoding is corruption, never an empty/default image.
pub fn decode_checkpoint_rows(
    bytes: &[u8],
) -> Result<Vec<Vec<kernel_model::Value>>, DurabilityError> {
    let mut cursor = binary_codec::Cursor::new(bytes);
    let rows = cursor
        .rows(0)
        .map_err(|reason| DurabilityError::Corruption { offset: 0, reason })?;
    cursor
        .finish()
        .map_err(|reason| DurabilityError::Corruption { offset: 0, reason })?;
    Ok(rows)
}
/// Decode a bounded physical frame directly into a provisional cell sink.
/// The sink must not publish until the entire frame has passed validation.
/// Each row terminates with `None`, including zero-width rows.
pub fn visit_checkpoint_cells1073(
    bytes: &[u8],
    rows: usize,
    columns: usize,
    visit: impl FnMut(usize, Option<(usize, kernel_model::Value)>) -> Result<(), &'static str>,
) -> Result<(), DurabilityError> {
    let mut cursor = binary_codec::Cursor::new(bytes);
    visit_checkpoint_cells_inner1385(&mut cursor, rows, columns, visit)
        .and_then(|_| cursor.finish())
        .map_err(|reason| DurabilityError::Corruption { offset: 0, reason })
}

/// Same native decoder, but each requested payload allocation is admitted
/// at its actual constructor, before any Text buffer is read/copied.
pub fn visit_checkpoint_cells_accounted1385(
    bytes: &[u8],
    rows: usize,
    columns: usize,
    mut admit: impl FnMut(usize) -> Result<(), &'static str>,
    visit: impl FnMut(usize, Option<(usize, kernel_model::Value)>) -> Result<(), &'static str>,
) -> Result<(), DurabilityError> {
    struct Metered<'a, F> {
        cursor: binary_codec::Cursor<'a>,
        admit: F,
    }
    impl<F: FnMut(usize) -> Result<(), &'static str>> binary_codec::BinarySource for Metered<'_, F> {
        fn read_exact_into(&mut self, out: &mut [u8]) -> Result<(), &'static str> {
            binary_codec::BinarySource::read_exact_into(&mut self.cursor, out)
        }
        fn remaining(&self) -> u64 {
            binary_codec::BinarySource::remaining(&self.cursor)
        }
        fn meters_value_backing1385(&self) -> bool {
            true
        }
        fn admit_value_backing1385(&mut self, bytes: usize) -> Result<(), &'static str> {
            (self.admit)(bytes)
        }
    }
    let mut source = Metered {
        cursor: binary_codec::Cursor::new(bytes),
        admit: &mut admit,
    };
    visit_checkpoint_cells_inner1385(&mut source, rows, columns, visit)
        .and_then(|_| source.cursor.finish())
        .map_err(|reason| DurabilityError::Corruption { offset: 0, reason })
}

fn visit_checkpoint_cells_inner1385(
    cursor: &mut impl binary_codec::BinarySource,
    rows: usize,
    columns: usize,
    mut visit: impl FnMut(usize, Option<(usize, kernel_model::Value)>) -> Result<(), &'static str>,
) -> Result<(), &'static str> {
    if cursor.len()? != rows {
        return Err("checkpoint occupied row count mismatch");
    }
    for row in 0..rows {
        if cursor.len()? != columns {
            return Err("checkpoint physical tuple width mismatch");
        }
        for column in 0..columns {
            visit(row, Some((column, cursor.value(0)?)))?;
        }
        visit(row, None)?;
    }
    Ok(())
}

pub use binary_codec::MAX_CANONICAL_PAYLOAD_LEN as MAX_PAYLOAD_LEN;
pub use descriptor::{
    DurableArtifactCore, DurableCausalCheckpoint416, DurableCausalOutputImage416,
    DurableLifecycleProof441, DurableMaterializationSpec, DurableOwnershipProof439,
    DurablePhysicalArtifactSpec, DurablePhysicalCheckpointImage, DurablePhysicalRelationImage,
    DurablePhysicalTransitionImage, DurableRelationLayoutKind, DurableRelationProof438,
    DurableRemoteAdoption566, DurableRevisionDescriptor, DurableRowLocalPreimage718,
    DurableRowLocalRoster1601, DurableSemanticKeyPart, DurableTransitionReceipt438,
    NativeMigrationDescriptorSeed1367, PHYSICAL_ARTIFACT_RECIPE_TAG, PhysicalChunkFrame1032,
    PhysicalFrameOwner1095, PhysicalFrameView1095, PhysicalFrames1095, PhysicalFreePage1097,
    PhysicalFreeSlots1097, PhysicalFreeView1097, PhysicalImageBytes1032, RowLocalPreimages1095,
};
pub use domain::{
    ClientIntentGuardDigest, DurableAtomicGroup1213, DurableCarrierPatch,
    DurableCascadeModelOrigin, DurableCascadeOrigin, DurableCascadeRelationOrigin,
    DurableCascadeSetOrigin, DurableCausalObservationCoordinate, DurableCausalObservationGroup,
    DurableClientIntent, DurableClientIntentView, DurableCommittedTransaction,
    DurableEffectCoordinationClass, DurableEffectKind, DurableExternalFreshnessBinding,
    DurableFieldPatch, DurableForestCohortReceipt732, DurableGroupObservationIdentity1219,
    DurableIntentPrefix, DurableIntentPrefixNode, DurableKeepsAlivePatch,
    DurableMigrationComplement, DurableMixedCountSumReceipt707, DurableModelDelta,
    DurableModelDeltaFields, DurableMultiRootCountReceipt703, DurableObjectFieldWrite,
    DurableObservedScalar, DurableRelationAuthorization, DurableRelationMutation,
    DurableRelationResolution, DurableRelationRewriteIntent, DurableRelationalCausalObservation,
    DurableRevisionChange, DurableRevisionEffectRecord, DurableTransactionIntent,
    DurableTransactionKey, HistoricalBoundaryAuthority, HistoricalComplementError,
    HistoricalEpochAnchor, HistoricalLensImplementation, HistoricalLensImplementationKey,
    HistoricalLensRegistry, HistoricalMixedObligation1222, HistoricalModelRoundtripScratch1056,
    HistoricalRestoreError, IdempotencyEpoch, LocalHistoricalComplementChain,
    MigrationPhysicalAuthority, RelationDataRetention805, SchemaMigrationPhysicalState,
    SemanticChangeEvent, certify_historical_mixed1222, native_epoch_mixed_inverse_guard865,
    native_finite_ordinary_guard851, native_historical_inverse_of_guard851,
    native_historical_mixed_inverse_guard676, native_hosted_epoch_guard1042,
    native_local_epoch_guard1042, native_source_issued_finite_model_guard673,
    native_unguarded_plan_formation1154, native_unguarded_plan_guard1050,
};
pub use durable_format::{
    DurableFormatCompatibility, DurableFormatSupport, FORMAT_COMPATIBILITY,
    FORMAT_DOWNGRADE_TARGETS, FORMAT_UPGRADE_SOURCES, FORMAT_VERSION, durable_format_support,
};
pub use freshness_tcp::{TcpExternalFreshnessAuthority, TcpExternalFreshnessAuthorityServer};
#[cfg(any(test, feature = "legacy-testkit"))]
pub use wal_frame::{HEADER_LEN, MAGIC};
pub use wal_payload::{MUTATION_FORMAT_TAG, physical_migration_roster_floor1580};

/// Canonical structural identity bytes for a relational expression.
/// This is reconstructible metadata, not a persisted capsule identifier.
/// Canonical ordered root manifest for one issued Forest cohort.
/// The digest is the WAL grouping identity, not a substitute for source-root
/// certification of its exact typed continuation.
pub fn canonical_forest_cohort_commitment732(
    revision: kernel_types::RevisionId,
    semantic_revision: kernel_types::SemanticRevision,
    epoch: u64,
    node_count: u32,
    roots: &[(u32, u32, kernel_query::RelExpr)],
) -> Result<[u8; 32], runtime::CodecError> {
    use sha2::{Digest, Sha256};
    if epoch == 0
        || node_count == 0
        || roots.is_empty()
        || roots.len() > u32::MAX as usize
        || roots.iter().any(|(_, node, _)| *node >= node_count)
    {
        return Err(runtime::CodecError::CollectionTooLarge);
    }
    let mut h = Sha256::new();
    h.update(b"CFMD-forest-cohort-732-ordered-roots-v1");
    h.update(revision.raw().to_le_bytes());
    h.update(semantic_revision.schema.raw().to_le_bytes());
    h.update(semantic_revision.environment.raw().to_le_bytes());
    h.update(epoch.to_le_bytes());
    h.update(node_count.to_le_bytes());
    h.update((roots.len() as u32).to_le_bytes());
    for (observation_id, root_node, query) in roots {
        let identity = canonical_rel_expr_identity(query)?;
        h.update(observation_id.to_le_bytes());
        h.update(root_node.to_le_bytes());
        h.update((identity.len() as u64).to_le_bytes());
        h.update(identity);
    }
    Ok(h.finalize().into())
}

/// A native cohort binds the ordered root manifest to the original B1 source.
pub fn native_forest_cohort_commitment1160(manifest: [u8; 32], source: [u8; 32]) -> [u8; 32] {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    h.update(b"CFMD-native-forest-cohort-1160-v1");
    h.update(manifest);
    h.update(source);
    h.finalize().into()
}

pub fn canonical_rel_expr_identity(
    expr: &kernel_query::RelExpr,
) -> Result<Vec<u8>, runtime::CodecError> {
    let mut out = Vec::new();
    metadata::query_codec::encode_rel_expr(&mut out, expr, 0)?;
    Ok(out)
}

/// Canonical durable identity bytes for one schema migration program.
///
/// This is the same codec used by durable revision metadata. Callers may hash
/// these bytes together with the source revision when they need a sealed
/// approval/certification identity; no separate migration serialization is
/// permitted to define security meaning.
pub fn canonical_schema_migration_program_identity(
    program: &kernel_transport::SchemaMigrationProgram,
) -> Result<Vec<u8>, runtime::CodecError> {
    let mut out = Vec::new();
    metadata::encode_schema_migration_program(&mut out, program)?;
    Ok(out)
}

/// Canonical durable identity bytes for one exact relation-effect prefix.
/// Used only for reconstructible in-memory interning; this is not a public semantic id.
pub fn canonical_relation_mutations_identity(
    mutations: &[DurableRelationMutation],
) -> Result<Vec<u8>, runtime::CodecError> {
    metadata::canonical_relation_mutations_identity(mutations)
}

#[cfg(target_os = "linux")]
pub use platform_assurance::current_mount_durability_evidence;
pub use platform_assurance::{
    DestructiveDurabilityCampaignEvidence, DestructiveDurabilityCut, DurabilityPlatformEvidence,
    SignedDestructiveDurabilityCampaignEvidence, SupportedDurabilityProfile,
    VerifiedDestructiveDurabilityCampaignEvidence, certify_supported_durability_platform,
    durability_platform_fingerprint, prepare_destructive_durability_case,
    probe_durability_primitives, verify_destructive_durability_case,
    verify_signed_destructive_durability_campaign, verify_supported_durability_platform,
};

pub use replication::{
    AuthenticatedBranchEffect852, AuthenticatedBranchInverseOf853, AuthenticatedCarrierPreimage853,
    DurableSequencerOrder, ForkBirthParent845, HistoricalTrustAnchor861,
    HistoricalTrustTransition860, ReplicaId, ReplicatedEffectEnvelope, ReplicatedSourceBinding831,
    ReplicatedSourceFrontier831, ReplicatedSourceKey831, ReplicationAuthenticationReceipt,
    ReplicationBranchHead, ReplicationBranchId, ReplicationCausalOwnerFrontier915,
    ReplicationCheckpointInstallAck828, ReplicationClusterId, ReplicationCompositeReader838,
    ReplicationCompositeSources838, ReplicationDecisionLock, ReplicationDecisionVote,
    ReplicationDependencyFrontier830, ReplicationEffectStage, ReplicationEffectVote,
    ReplicationIngestOutcome, ReplicationInstalledSource835, ReplicationJointMembershipAck,
    ReplicationJointMembershipCertificate, ReplicationLeaderCertificate, ReplicationLeaderVote,
    ReplicationLockSummary, ReplicationMembership, ReplicationMembershipChange,
    ReplicationMembershipVote, ReplicationOriginalGenerationIssue833, ReplicationPeerAuthPolicy,
    ReplicationPeerEvidence, ReplicationPublishedSourceMaterial830, ReplicationQuorumAvailability,
    ReplicationQuorumCertificate, ReplicationQuorumLoss, ReplicationRecoveryAck,
    ReplicationRecoveryCertificate, ReplicationRetentionPins827, ReplicationSourceIssue834,
    ReplicationSourceOwner837, ReplicationTermPromise, SignedReplicationPeerEvidence,
    VerifiedHistoricalSourceIssue860, VerifiedHistoricalTrustChain861,
    historical_policy_transition_message860, native_branch_inverse_of_guard853,
    native_dual_signed_branch_inverse_guard857, replicated_effect_id, replicated_origin,
    replication_membership_digest, replication_peer_evidence_signing_message,
    verify_historical_signed_source_issue860, verify_historical_source_at_pinned_head860,
    verify_historical_trust_chain861,
};
pub use replication::{
    OriginalSourceOwnerRoster969, ReplicationReaderCapability970, ReplicationReaderRelease970,
};

pub use realization::{
    DurableFactorizedReadSnapshot, DurableFactorizedRealization, DurableHistoricalRealizationRoot,
    decode_factorized_realization, encode_factorized_realization,
};
pub use replication_transport::{
    MAX_ANTI_ENTROPY_LOCKS, ReplicationAntiEntropyChunk, ReplicationAntiEntropyRelation,
    ReplicationAntiEntropyRequest, ReplicationAntiEntropySummary, ReplicationFailureDetector,
    ReplicationHeartbeat, ReplicationTransportEgress, ReplicationTransportFrame,
    ReplicationTransportIngress, ReplicationTransportPayload, SignedReplicationTransportFrame,
    compare_replication_anti_entropy, decode_signed_replication_transport_frame,
    encode_signed_replication_transport_frame, replication_anti_entropy_summary,
    replication_lock_frontier_digest, replication_transport_signing_message,
    validate_replication_anti_entropy_chunk,
};

pub use runtime::{
    CodecError, CommittedRevision, DurabilityError, DurableCommitReceipt, DurableFormatComponent,
    DurablePrepareToken, DurableTransactionOutcome, RecoveryScan, RevisionDurability, TailStatus,
};
pub use single_file::{
    SingleFileCommittedHead, SingleFileContainer, SingleFileGenerationView,
    SingleFileSectionDescriptor, SingleFileSectionInput, SingleFileSectionKind,
};
pub use storage_encryption::{
    PersistentSecretStateProtection, SecretStateInitializationProtection, StorageAeadAlgorithm,
    StorageAeadBackendCapabilities, StorageAeadCodec, StorageEncryption, StorageEncryptionDomain,
    StorageEncryptionKey, StorageEncryptionKeyInitError,
};
pub use store::{
    CanonicalPersistenceImage, CausalHistoryReservation1089,
    CertifiedSingleFileNativeAdmission1072, DurableBatchEnqueueOutcome, DurableCommitBatchPolicy,
    DurableCommitBatcher, DurableGenerationReceipt, DurableRevisionStore,
    DurableSatisfiedIntentSealOutcome, ExternalFreshnessAuthority, ExternalFreshnessConfig,
    ExternalFreshnessHandoff, ForeignCheckpointRead972, ForkPersistenceImage,
    HistoricalCarrierPinH0018, HistoricalCarrierPinRequestH0018, HistoricalEpochMaterial,
    HistoricalSegment1034, NativeBoundaryPinRequest1156, NativeCarrierPinEdit1156,
    NativeCheckpointCertificationError1072, OriginalRelationBoundarySource813,
    OriginalRelationCarrierDependencies806, OriginalRelationRawSuffix809,
    OriginalRelationRetainedScan808, PortableCheckpointCandidate796, PreparedCutCapsule,
    PublishedCheckpointBootstrap378, PublishedNativeReplayEvidence557, PublishedNativeTail381,
    PublishedSingleFileCheckpointBootstrap555, PublishedSingleFileNativeTail557,
    SelectivePredecessorReceipt739, SelectiveRetentionBoundary736, SingleFileNativeAdmission1029,
    SourceIssuedCheckpointLineage457, SourceIssuedCheckpointRows, StreamingCheckpointProgress,
    StrictTargetCustodian1020, decode_portable_checkpoint_candidate796,
    encode_portable_checkpoint_candidate796,
};
#[cfg(any(test, feature = "legacy-testkit"))]
pub use wal::{SimulatedRevisionWal, scan_wal};

#[cfg(test)]
mod tests;

impl DurableCascadeOrigin {
    /// Encodes the origin partition, never the normalized row/model payload.
    pub fn encode_canonical(&self) -> Result<Vec<u8>, CodecError> {
        let mut encoded = Vec::new();
        metadata::cascade_origin_codec::encode_origin(&mut encoded, self)?;
        Ok(encoded)
    }

    /// Rejects malformed, noncanonical, or trailing bytes.
    pub fn decode_canonical(bytes: &[u8]) -> Result<Self, &'static str> {
        metadata::cascade_origin_codec::decode_exact(bytes)
    }
}

pub use replication::ReplicationHistoricalOwnerAck923;
pub use store::{
    HistoricalCarrierReplacement918, OriginalHistoricalInverseReplacement918,
    OriginalSourceOwner916, OriginalSourceOwnerClosure916, OriginalSourceQualifiedIdentity917,
};

pub use store::{
    FreshRejoinProbe924, SignedFreshRejoinReadback924, SignedPinnedRejoinReadback925,
    VerifiedFreshRejoinQuorum924, VerifiedPinnedRejoinQuorum925,
};

pub use store::{
    DetachedMigrationExtentSync1583, DetachedMigrationExtentSyncResult1583,
    EncodedMigrationPrepare1092, MigrationPrepareBinding1090, NativeRevisionGroupPin1237,
    PinnedMigrationTargetSemantics1366, PreparedNativeRevisionGroup1237, RecoveredMigrationPin1356,
    ReservedMigrationPrepare1092, StagedMigrationPrepare1090, VerifiedRecoveredMigration1356,
};

pub use native_causal_journal::MigrationExtentReuse1093;

pub use store::CausalHistoryRead1237;
pub use store::PinnedCausalLedgerH0007;
pub use store::PreparedNativeHistoricalCheckpoint1453;
pub use store::{
    HistoricalDirectoryCheckpointReservation1466, HistoricalDirectoryCheckpointStage1466,
};

#[test]
fn cont1386_native_cell_payload_admits_real_nested_blocks_before_read() {
    use kernel_model::{PayloadBox, PayloadVec, Value};
    let text_len = 300 * 1024;
    let text = Value::Text("T".repeat(text_len).into());
    let row = vec![
        Value::Option(Some(PayloadBox::new(Value::Seq(
            vec![text, Value::I64(4)].into(),
        )))),
        Value::Map {
            key_equivalence: kernel_types::SemanticId::new(1),
            entries: vec![(Value::I64(5), Value::Text("inline".into()))].into(),
        },
    ];
    let mut wire = Vec::new();
    append_checkpoint_rows1030(&mut wire, 1, std::iter::once(row.as_slice())).unwrap();
    let seq = PayloadVec::<Value>::requested_layout_bytes(2).unwrap();
    let text = PayloadVec::<u8>::requested_layout_bytes(text_len).unwrap();
    let boxed = PayloadVec::<Value>::requested_layout_bytes(1).unwrap();
    let map = PayloadVec::<(Value, Value)>::requested_layout_bytes(1).unwrap();
    let expected = seq + text + boxed + map;
    let run = |cap: usize| {
        let mut admitted = 0;
        let mut requests = Vec::new();
        let mut decoded = Vec::new();
        let status = visit_checkpoint_cells_accounted1385(
            &wire,
            1,
            2,
            |bytes| {
                if bytes > 0 {
                    requests.push(bytes);
                }
                let next = usize::checked_add(admitted, bytes).ok_or("test capacity overflow")?;
                if next > cap {
                    return Err("requested layout over independent cap");
                }
                admitted = next;
                Ok(())
            },
            |_, cell| {
                if let Some((_, cell)) = cell {
                    decoded.push(cell);
                }
                Ok(())
            },
        );
        (status, admitted, requests, decoded)
    };
    let (result, charged, requests, decoded) = run(expected);
    result.unwrap();
    assert_eq!(charged, expected);
    assert_eq!(requests, [seq, text, boxed, map]);
    assert_eq!(decoded, row);
    let (result, charged, requests, decoded) = run(seq + text - 1);
    assert!(matches!(
        result,
        Err(DurabilityError::Corruption {
            reason: "requested layout over independent cap",
            ..
        })
    ));
    assert_eq!(charged, seq);
    assert_eq!(requests, [seq, text]);
    assert!(decoded.is_empty());
    assert!(run(expected - 1).0.is_err());
    println!(
        "CONT1386_COLD_PHYSICAL_PAYLOAD len={text_len} exact_layout={expected} four_real_blocks=true one_short_before_first_cell=true PASS"
    );
}

#[test]
fn cont1394_checkpoint_cell_hash_stream_equals_independent_owned_wire() {
    use kernel_model::Value;
    use sha2::{Digest, Sha256};
    let values = [
        Value::Text("p".repeat(300 * 1024).into()),
        Value::Seq(vec![Value::I64(9), Value::Text("inline".into())].into()),
    ];
    let prefix = b"independent leaf prefix";
    let rows = || {
        [(
            values.len(),
            values
                .iter()
                .map(|value| Some(CheckpointCellRef1030::Value(value))),
        )]
    };
    let mut old = prefix.to_vec();
    append_checkpoint_cells1030(&mut old, 1, rows()).unwrap();
    let hash: [u8; 32] = Sha256::digest(&old).into();
    let body = old.len() - prefix.len();
    assert_eq!(
        hash_checkpoint_cells1393(prefix, body, 1, rows()).unwrap(),
        hash
    );
    assert_eq!(
        hash_checkpoint_cells1393(prefix, body - 1, 1, rows()),
        Err(CodecError::LengthOverflow)
    );
    assert_eq!(
        hash_checkpoint_cells1393(prefix, body + 1, 1, rows()),
        Err(CodecError::LengthOverflow)
    );
    assert_eq!(
        hash_checkpoint_cells1393(prefix, body, 2, rows()),
        Err(CodecError::LengthOverflow)
    );
    println!(
        "CONT1394_PHYSICAL_STREAM_HASH bytes={body} independent_materialized_digest=true one_short=true forged_over=true PASS"
    );
}
