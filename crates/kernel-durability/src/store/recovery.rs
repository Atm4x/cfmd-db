use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use kernel_change::RevisionEffectId;
use kernel_revision::Revision;
use kernel_semantics::SemanticRegistry;
use kernel_types::RevisionId;

use crate::checkpoint;
use crate::replication::authority::ReplicationAuthorityJournal;

use super::causal_ledger;
use super::checkpoint_storage::read_checkpoint_generation;
use super::freshness::{
    ExternalFreshnessAuthority, ExternalFreshnessConfig, ExternalFreshnessState,
};
use super::generation_layout::{
    lock_directory, prepared_capsule_path, remove_orphan_checkpoint_stream_spools, wal_path,
};
use super::manifest::{ManifestRecord, read_current_manifest, read_manifest_generation};
use super::metadata_storage::{
    PublishedMetadata1035, read_published_metadata, read_published_metadata_owned1035,
};
use super::migration_history::{
    MigrationComplementIndex, append_migration_complement, migration_complement_index,
};
use super::prepared_capsule::{decode_prepared_cut_capsule, read_prepared_cut_capsule_file};
use super::realization_storage::read_published_factorized_realization;
use super::semantic_deployment::{
    install_intent_semantic_modules, install_semantic_module_packages,
};
use super::{DurableRevisionStore, PreparedCutCapsule};
use crate::descriptor::{
    DurableArtifactCore, DurableMaterializationSpec, DurablePhysicalArtifactSpec,
};
use crate::domain::{
    DurableCommittedTransaction, DurableMigrationComplement, DurableRevisionEffectRecord,
    DurableTransactionIntent, DurableTransactionKey, HistoricalEpochAnchor, IdempotencyEpoch,
};
use crate::metadata;
use crate::native_causal_journal::NativeCausalAppendJournal;
use crate::platform_assurance::{
    SupportedDurabilityProfile, VerifiedDestructiveDurabilityCampaignEvidence,
    certify_supported_durability_platform,
};
use crate::runtime::{DurabilityError, RecoveryScan};
use crate::wal::RuntimeRevisionWal;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoricalEpochMaterial {
    generation: u64,
    checkpoint: Revision,
    recovery_scan: RecoveryScan,
    semantic_registry: SemanticRegistry,
    metadata: metadata::DurableStoreMetadata,
}

impl HistoricalEpochMaterial {
    #[must_use]
    pub const fn generation(&self) -> u64 {
        self.generation
    }

    #[must_use]
    pub const fn checkpoint(&self) -> &Revision {
        &self.checkpoint
    }

    #[must_use]
    pub const fn recovery_scan(&self) -> &RecoveryScan {
        &self.recovery_scan
    }

    #[must_use]
    pub const fn semantic_registry(&self) -> &SemanticRegistry {
        &self.semantic_registry
    }

    #[must_use]
    pub fn exact_physical_checkpoint721(
        &self,
    ) -> Option<&crate::descriptor::DurablePhysicalCheckpointImage> {
        self.metadata.physical_checkpoint.as_ref()
    }

    #[must_use]
    pub fn physical_artifact_specs721(&self) -> &[crate::descriptor::DurablePhysicalArtifactSpec] {
        &self.metadata.physical_artifacts
    }

    pub(crate) const fn metadata(&self) -> &metadata::DurableStoreMetadata {
        &self.metadata
    }
    #[must_use]
    pub fn causal_output_checkpoint416(&self) -> Option<&crate::DurableCausalCheckpoint416> {
        self.metadata.causal_checkpoint416.as_ref()
    }

    #[must_use]
    pub fn materializations721(&self) -> &[DurableMaterializationSpec] {
        &self.metadata.materializations
    }

    #[must_use]
    pub fn artifact_cores721(&self) -> &[DurableArtifactCore] {
        &self.metadata.artifact_cores
    }

    /// Compose two admitted archival generations without introducing another
    /// checkpoint owner. The caller verifies the exact semantic/physical seam.
    pub fn append_contiguous1109(self, successor: Self) -> Result<Self, DurabilityError> {
        if self.generation >= successor.generation {
            return Err(discontinuous_history1028());
        }
        merge_early_causal_source687(
            self,
            successor.generation,
            &successor.checkpoint,
            &successor.recovery_scan,
        )
    }

    /// Compose the exact active successor while retaining only its checkpoint
    /// seam for independent one-pass replay verification.
    pub(super) fn append_replay_seam_h0005(
        self,
        successor: Self,
    ) -> Result<
        (
            Self,
            Revision,
            Option<crate::DurablePhysicalCheckpointImage>,
            Option<crate::DurableCausalCheckpoint416>,
        ),
        DurabilityError,
    > {
        if self.generation >= successor.generation {
            return Err(discontinuous_history1028());
        }
        let HistoricalEpochMaterial {
            generation,
            checkpoint,
            recovery_scan,
            metadata,
            ..
        } = successor;
        if self.checkpoint.id() >= checkpoint.id() {
            return Err(discontinuous_history1028());
        }
        let mut chain = HistoricalCausalChain1028::start(self.checkpoint.id(), self.recovery_scan)?;
        chain.append(checkpoint.id(), recovery_scan)?;
        let archive = Self::portable(
            generation,
            self.checkpoint,
            chain.finish()?,
            self.semantic_registry,
            self.metadata,
        );
        Ok((
            archive,
            checkpoint,
            metadata.physical_checkpoint,
            metadata.causal_checkpoint416,
        ))
    }

    /// Replay-only receipts reconstructed from this *already admitted* historical
    /// generation's published causal ledger and its exact committed WAL prefix.
    /// This supplies no new initial-issuer trust or writable/publisher authority.
    pub fn certified_native_replay_evidence789(
        &self,
        target: RevisionId,
    ) -> Result<impl PublishedNativeReplayEvidence557, DurabilityError> {
        let invalid = || DurabilityError::Protocol {
            offset: 0,
            reason: "historical WAL prefix lacks independently admitted causal receipt lineage",
        };
        let prefix = self
            .recovery_scan
            .committed_prefix_through721(target)
            .ok_or_else(invalid)?;
        let root = self.metadata.causal_coverage_root.ok_or_else(invalid)?;
        if root > self.checkpoint.id() || self.recovery_scan.base_revision() != self.checkpoint.id()
        {
            return Err(invalid());
        }
        let (floor, effects, frontiers) = causal_ledger::recover_revision_effect_state(
            Some(root),
            self.metadata.revision_effects.clone(),
            self.metadata.revision_effect_frontiers.clone(),
            &prefix,
        )?;
        causal_ledger::validate_revision_effect_state(floor, &effects, &frontiers)?;
        self.replay_evidence_from_ledger_h0005(&prefix, &effects)
    }

    /// Identify an exact field permutation in the original admitted WAL.
    /// The caller still owes independent semantic and Physical replay of both endpoints.
    pub fn archived_field_permutation1225(
        &self,
        record: &DurableRevisionEffectRecord,
    ) -> Option<kernel_transport::SchemaMigrationTransport> {
        let DurableTransactionIntent::SchemaMigration {
            program,
            migration_complement,
            ..
        } = &record.intent
        else {
            return None;
        };
        if program.field_rewrites().is_empty()
            || !program.relation_rewrites().is_empty()
            || !migration_complement.retains_permanent_source_preimage718()
            || !matches!(
                record.change,
                crate::domain::DurableRevisionChange::SchemaMigration
            )
            || self.exact_physical_checkpoint721().is_none()
        {
            return None;
        }
        let mut context = self.checkpoint.semantic_context();
        let mut at = self.checkpoint.id();
        for commit in self.recovery_scan.committed() {
            let descriptor = &commit.descriptor;
            if descriptor.source_revision != at {
                return None;
            }
            if at == record.source_revision {
                if descriptor.target_revision != record.target_revision
                    || descriptor.revision_effect_id != Some(record.id)
                    || descriptor.intent != record.intent
                    || !descriptor
                        .change
                        .matches_causal_projection1069(&record.change)
                {
                    return None;
                }
                let image = descriptor.physical_transition.as_ref()?;
                if image.source_revision != at
                    || image.target_revision != record.target_revision
                    || image.target_schema_revision != program.target().schema.revision
                    || image.source_issued_query722
                    || !image.row_local_preimages718.is_empty()
                {
                    return None;
                }
                let evidence = self
                    .certified_native_replay_evidence789(record.target_revision)
                    .ok()?;
                if !evidence
                    .receipt(record.target_revision)
                    .is_some_and(|r| r.as_ref() == record)
                {
                    return None;
                }
                let transport = program.verify(context, &self.semantic_registry).ok()?;
                return transport
                    .certifies_bijective_field_rename1225()
                    .then_some(transport);
            }
            match &descriptor.intent {
                DurableTransactionIntent::SchemaMigration { program, .. } => {
                    context = program.target()
                }
                DurableTransactionIntent::RelationData { .. }
                | DurableTransactionIntent::MixedRevision { .. } => {}
                _ => return None,
            }
            at = descriptor.target_revision;
        }
        None
    }

    pub(super) fn replay_evidence_from_ledger_h0005(
        &self,
        scan: &RecoveryScan,
        effects: &crate::store::CausalEffectsH0007,
    ) -> Result<impl PublishedNativeReplayEvidence557 + use<>, DurabilityError> {
        let invalid = || DurabilityError::Protocol {
            offset: 0,
            reason: "historical WAL prefix lacks independently admitted causal receipt lineage",
        };
        let mut receipts = BTreeMap::new();
        for committed in scan.committed() {
            let descriptor = &committed.descriptor;
            let id = descriptor
                .revision_effect_id
                .unwrap_or(RevisionEffectId(descriptor.transaction_id.raw()));
            let receipt = effects.get(&id).ok_or_else(invalid)?;
            if receipt.validate_identity().is_err()
                || receipt.id != id
                || receipt.source_revision != descriptor.source_revision
                || receipt.target_revision != descriptor.target_revision
                || receipt.transaction_id != descriptor.transaction_id
                || receipt.transaction_epoch != descriptor.idempotency_epoch
                || receipt.atomic_group1213 != descriptor.atomic_group1213()
                || receipt.intent != descriptor.intent
                || !descriptor
                    .change
                    .matches_causal_projection1069(&receipt.change)
                || receipts
                    .insert(descriptor.target_revision, std::sync::Arc::clone(receipt))
                    .is_some()
            {
                return Err(invalid());
            }
        }
        Ok(HistoricalNativeReplayEvidence789 {
            receipts,
            physical_artifact_specs: self.metadata.physical_artifacts.clone(),
        })
    }

    /// Certify the complete causal prefix stored in a cold published checkpoint.
    /// The committed WAL may follow this checkpoint, but no later output events
    /// are inferred: the initial issuer's honesty also remains a separate proof.
    pub fn certify_cold_causal_checkpoint_prefix786(
        &self,
        candidate: &crate::DurableCausalCheckpoint416,
    ) -> Result<usize, &'static str> {
        let persisted = self
            .metadata
            .causal_checkpoint416
            .as_ref()
            .ok_or("historical checkpoint has no published causal chronology")?;
        let physical = self
            .metadata
            .physical_checkpoint
            .as_ref()
            .ok_or("historical checkpoint has no native physical baseline")?;
        if physical.revision != self.checkpoint.id()
            || physical.schema_revision != self.checkpoint.semantic_context().schema.revision
            || candidate != persisted
            || candidate.revision != self.checkpoint.id()
            || candidate.images.is_empty()
        {
            return Err("candidate differs from the published causal checkpoint prefix");
        }
        persisted.validate_typed1177(
            physical,
            &self.metadata.materializations,
            self.checkpoint.semantic_context(),
        )?;
        Ok(persisted.images.len())
    }

    pub(crate) fn portable(
        generation: u64,
        checkpoint: Revision,
        recovery_scan: RecoveryScan,
        semantic_registry: SemanticRegistry,
        metadata: metadata::DurableStoreMetadata,
    ) -> Self {
        Self {
            generation,
            checkpoint,
            recovery_scan,
            semantic_registry,
            metadata,
        }
    }
}

#[derive(Debug)]
pub(super) struct CanonicalDurableState {
    checkpoint: super::CheckpointAuthority,
    durable_head: RevisionId,
    semantic_registry: SemanticRegistry,
    materialization_specs: Vec<DurableMaterializationSpec>,
    semantic_compiler_policy: crate::DurableSemanticCompilerPolicy,
    physical_artifact_specs: Vec<DurablePhysicalArtifactSpec>,
    artifact_cores: Vec<DurableArtifactCore>,
    physical_checkpoint: Option<crate::descriptor::DurablePhysicalCheckpointImage>,
    causal_checkpoint416: Option<crate::descriptor::DurableCausalCheckpoint416>,
    migration_complements: super::HistoricalComplements1318,
    migration_complement_index: MigrationComplementIndex,
    historical_epoch_anchors: super::HistoricalAnchors1317,
    carrier_history_pins_h0018: crate::store::CarrierHistoryPinsH0018,
    portable_historical_epochs: super::portable_history::PortableHistoryOwners1296,
    early_source687: Option<crate::history_frames1034::HistoryFrames1034>,
    retained_portable_checkpoint817: Option<Vec<u8>>,
    fork_birth_parent845: Option<crate::replication::ForkBirthParent845>,
    replay_cut_h0001: Option<crate::ReplayCutAuthorityH0001>,
    current_idempotency_epoch: IdempotencyEpoch,
    minimum_retry_epoch: IdempotencyEpoch,
    committed_transactions: crate::store::RetryTransactionsH0008,
    retired_retry_keys744: crate::store::RetiredRetryKeysH0008,
    next_revision_effect_id: u128,
    causal_coverage_root: RevisionId,
    revision_effects: crate::store::CausalEffectsH0007,
    revision_effect_frontiers: crate::store::CausalFrontiersH0007,
    checkpoint_adoptions568: BTreeMap<RevisionEffectId, metadata::DurableCheckpointAdoption568>,
}

impl CanonicalDurableState {
    pub(super) fn into_store(
        self,
        backend: super::backend::DurabilityBackend,
        generation: u64,
        wal: RuntimeRevisionWal,
        replication: ReplicationAuthorityJournal,
    ) -> DurableRevisionStore {
        DurableRevisionStore {
            backend,
            generation,
            checkpoint: self.checkpoint,
            durable_head: self.durable_head,
            wal,
            semantic_registry: self.semantic_registry,
            materialization_specs: self.materialization_specs,
            semantic_compiler_policy: self.semantic_compiler_policy,
            physical_artifact_specs: self.physical_artifact_specs,
            checkpoint_realization: None,
            physical_checkpoint: self.physical_checkpoint,
            causal_checkpoint416: self.causal_checkpoint416,
            artifact_cores: self.artifact_cores,
            migration_complements: self.migration_complements,
            migration_complement_index: self.migration_complement_index,
            historical_epoch_anchors: self.historical_epoch_anchors,
            carrier_history_pins_h0018: self.carrier_history_pins_h0018,
            portable_historical_epochs: self.portable_historical_epochs,
            early_source687: self
                .early_source687
                .map(super::portable_history::EarlySourceArchive1028::from_persisted),
            retained_portable_checkpoint817: self.retained_portable_checkpoint817,
            fork_birth_parent845: self.fork_birth_parent845,
            replay_cut_h0001: self.replay_cut_h0001,
            current_idempotency_epoch: self.current_idempotency_epoch,
            minimum_retry_epoch: self.minimum_retry_epoch,
            committed_transactions: self.committed_transactions,
            retired_retry_keys744: self.retired_retry_keys744,
            next_revision_effect_id: self.next_revision_effect_id,
            causal_coverage_root: self.causal_coverage_root,
            revision_effects: self.revision_effects,
            revision_effect_frontiers: self.revision_effect_frontiers,
            replication,
            checkpoint_adoptions568: self.checkpoint_adoptions568,
            prepared_transactions: super::prepared_lifecycle::PreparedTransactionLedger::default(),
            streaming_checkpoint: None,
            external_freshness: None,
            poisoned: false,
            causal_history_reservations1089: std::sync::Arc::new(()),
        }
    }
}

fn merge_wal_migration_complements(
    mut complements: Vec<DurableMigrationComplement>,
    checkpoint_schema: kernel_types::SchemaRevisionId,
    scan: &RecoveryScan,
) -> Result<(Vec<DurableMigrationComplement>, MigrationComplementIndex), DurabilityError> {
    // The complement chain is historical lineage, not a projection of the
    // current checkpoint schema.  Once a checkpoint has crossed A -> B, the
    // durable chain still starts at A even though the checkpoint itself is B.
    let base_schema = complements
        .first()
        .map_or(checkpoint_schema, |first| first.source_schema);
    let mut index = migration_complement_index(&complements, base_schema)?;
    for committed in scan.committed() {
        if let DurableTransactionIntent::SchemaMigration {
            migration_complement,
            ..
        } = &committed.descriptor.intent
        {
            append_migration_complement(
                &mut complements,
                &mut index,
                base_schema,
                migration_complement.clone(),
            )?;
        }
    }
    Ok((complements, index))
}

pub(super) fn rebuild_semantic_registry(
    metadata: &metadata::DurableStoreMetadata,
) -> Result<SemanticRegistry, DurabilityError> {
    let mut registry = SemanticRegistry::default();
    install_semantic_module_packages(&mut registry, &metadata.semantic_modules)?;
    Ok(registry)
}

fn merge_committed_transaction_intents(
    mut committed_transactions: crate::store::RetryTransactionsH0008,
    scan: &RecoveryScan,
    registry: &mut SemanticRegistry,
) -> Result<crate::store::RetryTransactionsH0008, DurabilityError> {
    // Semantic deployment belongs to committed WAL descriptors, not the retry ledger.
    for committed_revision in scan.committed() {
        install_intent_semantic_modules(registry, &committed_revision.descriptor.intent)?;
    }
    for (&transaction_id, committed) in scan.committed_transactions() {
        if let Some(existing) = committed_transactions.insert(transaction_id, committed.clone())
            && existing != *committed
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "checkpoint transaction intent ledger conflicts with WAL tail",
            });
        }
    }
    Ok(committed_transactions)
}

pub(super) fn open_published_generation(
    directory: &Path,
    manifest: ManifestRecord,
    registry: &SemanticRegistry,
    metadata: &metadata::DurableStoreMetadata,
) -> Result<(Revision, RuntimeRevisionWal, RecoveryScan), DurabilityError> {
    let checkpoint = read_checkpoint_generation(directory, manifest, registry)?;
    if checkpoint.id() != manifest.base_revision {
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: "manifest base revision does not match checkpoint",
        });
    }
    let prepared_capsule = if manifest.prepared_capsule_crc32c == 0 {
        PreparedCutCapsule::default()
    } else {
        read_prepared_cut_capsule_file(
            &prepared_capsule_path(directory, manifest.generation),
            manifest.prepared_capsule_crc32c,
        )?
    };
    let path = super::generation_layout::native_causal_path(directory, manifest.generation);
    if !path.is_file() {
        return Err(DurabilityError::Corruption {
            offset: 0,
            reason: "published native CFNA journal is missing",
        });
    }
    let frontier = metadata
        .revision_effect_frontiers
        .get(&manifest.base_revision)
        .cloned()
        .unwrap_or_default();
    let wal = NativeCausalAppendJournal::open_with_cut_seeds(
        &path,
        &frontier,
        &prepared_capsule.scan_seeds(),
    )?;
    let scan = wal.state().recovery_scan();
    if wal.state().generation != manifest.generation
        || scan.base_revision() != checkpoint.id()
        || wal.state().next_lsn < manifest.wal_first_lsn
    {
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: "native published journal does not match manifest",
        });
    }
    if scan.next_lsn() <= manifest.published_tail_lsn {
        return Err(DurabilityError::Corruption {
            offset: scan.last_good_offset(),
            reason: "published shadow WAL tail is shorter than manifest certificate",
        });
    }
    let certified_head = scan
        .committed()
        .iter()
        .take_while(|committed| committed.commit_lsn <= manifest.published_tail_lsn)
        .last()
        .map_or(checkpoint.id(), |committed| {
            committed.descriptor.target_revision
        });
    if certified_head != manifest.published_head {
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: "published WAL certificate does not reach manifest head exactly",
        });
    }
    Ok((checkpoint, wal.into(), scan))
}

pub(super) fn scan_published_generation_read_only(
    directory: &Path,
    manifest: ManifestRecord,
    registry: &SemanticRegistry,
) -> Result<(Revision, RecoveryScan), DurabilityError> {
    let checkpoint = read_checkpoint_generation(directory, manifest, registry)?;
    let metadata = read_published_metadata(directory, manifest)?;
    let scan = scan_published_causal_tail1028(directory, manifest, &metadata, checkpoint.id())?;
    Ok((checkpoint, scan))
}

/// Shared read-only CFNA verification for both exact byte archival and
/// historical materialization. Checkpoint rows are not needed to validate
/// generation identity, manifest watermark and causal tail continuity.
pub(super) fn scan_published_causal_tail1028(
    directory: &Path,
    manifest: ManifestRecord,
    metadata: &metadata::DurableStoreMetadata,
    base_revision: RevisionId,
) -> Result<RecoveryScan, DurabilityError> {
    let frontier = metadata
        .revision_effect_frontiers
        .get(&manifest.base_revision)
        .cloned()
        .unwrap_or_default();
    scan_published_causal_tail_with_frontier1035(
        directory,
        manifest,
        &frontier,
        base_revision,
        None,
    )
}

pub(super) fn scan_published_causal_tail_with_frontier1035(
    directory: &Path,
    manifest: ManifestRecord,
    frontier: &BTreeSet<RevisionEffectId>,
    base_revision: RevisionId,
    expected_root: Option<[u8; 32]>,
) -> Result<RecoveryScan, DurabilityError> {
    if base_revision != manifest.base_revision {
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: "manifest base revision does not match checkpoint",
        });
    }
    let prepared_capsule = if manifest.prepared_capsule_crc32c == 0 {
        PreparedCutCapsule::default()
    } else {
        read_prepared_cut_capsule_file(
            &prepared_capsule_path(directory, manifest.generation),
            manifest.prepared_capsule_crc32c,
        )?
    };
    let path = super::generation_layout::native_causal_path(directory, manifest.generation);
    let state = NativeCausalAppendJournal::read_with_cut_seeds(
        &path,
        frontier,
        &prepared_capsule.scan_seeds(),
    )?;
    if expected_root.is_some_and(|root| root != state.root) {
        return Err(DurabilityError::Corruption {
            offset: 0,
            reason: "published causal tail differs from active native WAL owner",
        });
    }
    if state.generation != manifest.generation || state.base_revision != base_revision {
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: "read-only native journal identity mismatch",
        });
    }
    let scan = state.recovery_scan();
    certify_published_manifest_tail_h0006(manifest, &scan)?;
    Ok(scan)
}

fn certify_published_manifest_tail_h0006(
    manifest: ManifestRecord,
    scan: &RecoveryScan,
) -> Result<(), DurabilityError> {
    if scan.next_lsn() <= manifest.published_tail_lsn {
        return Err(DurabilityError::Corruption {
            offset: scan.last_good_offset(),
            reason: "published shadow WAL tail is shorter than manifest certificate",
        });
    }
    let certified_head = scan
        .committed()
        .iter()
        .take_while(|committed| committed.commit_lsn <= manifest.published_tail_lsn)
        .last()
        .map_or(manifest.base_revision, |committed| {
            committed.descriptor.target_revision
        });
    if certified_head != manifest.published_head {
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: "published WAL certificate does not reach manifest head exactly",
        });
    }
    Ok(())
}

fn recover_retry_ledger(
    committed_transactions: crate::store::RetryTransactionsH0008,
    current: IdempotencyEpoch,
    minimum: IdempotencyEpoch,
    scan: &RecoveryScan,
    registry: &mut SemanticRegistry,
) -> Result<(crate::store::RetryTransactionsH0008, IdempotencyEpoch), DurabilityError> {
    let committed_transactions =
        merge_committed_transaction_intents(committed_transactions, scan, registry)?;
    let current = committed_transactions
        .keys()
        .map(|key| key.epoch)
        .max()
        .map_or(current, |epoch| epoch.max(current));
    if committed_transactions.keys().any(|key| key.epoch < minimum) {
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: "WAL tail contains a transaction below the retry-history watermark",
        });
    }
    Ok((committed_transactions, current))
}

#[allow(
    clippy::too_many_lines,
    reason = "Keep the complete operator or protocol case analysis together."
)]
pub(super) fn recover_canonical_state(
    metadata: metadata::DurableStoreMetadata,
    checkpoint: Revision,
    scan: &RecoveryScan,
    generation: u64,
) -> Result<CanonicalDurableState, DurabilityError> {
    recover_canonical_state_with_authority382(
        metadata,
        super::CheckpointAuthority::Full(checkpoint),
        scan,
        generation,
    )
}

/// Apply checkpoint-relative materialization replacement exactly once from
/// canonical intents. A WAL FullRevision without a configuration change leaves
/// the previous set untouched; a full+materializations edge atomically replaces
/// it. The result belongs to durable head authority, not checkpoint authority.
fn materializations_after_tail392(
    mut specs: Vec<DurableMaterializationSpec>,
    scan: &RecoveryScan,
) -> Result<Vec<DurableMaterializationSpec>, DurabilityError> {
    for committed in scan.committed() {
        let descriptor = &committed.descriptor;
        if !descriptor
            .change
            .matches_canonical_intent(&descriptor.intent)
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "materialization replay family differs from canonical intent",
            });
        }
        if let crate::domain::DurableRevisionChange::FullRevisionAndMaterializations =
            &descriptor.change
        {
            let DurableTransactionIntent::FullRevision {
                materializations: Some(next),
                ..
            } = &descriptor.intent
            else {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "materialization replacement missing canonical configuration",
                });
            };
            specs = next.clone();
        }
    }
    Ok(specs)
}

pub(super) fn recover_canonical_state_with_authority382(
    metadata: metadata::DurableStoreMetadata,
    checkpoint: super::CheckpointAuthority,
    scan: &RecoveryScan,
    generation: u64,
) -> Result<CanonicalDurableState, DurabilityError> {
    if let Some(proof) = &metadata.replay_cut_h0001 {
        proof
            .verify_metadata(&metadata)
            .and_then(|_| {
                proof.verify_checkpoint(
                    checkpoint.id(),
                    checkpoint.semantic_context().revision(),
                    generation,
                )
            })
            .map_err(|reason| DurabilityError::Protocol { offset: 0, reason })?;
    }
    super::portable_history::certify_persisted_original_relation_cph1_817(
        &metadata,
        checkpoint.id(),
        scan,
    )?;
    let mut registry = rebuild_semantic_registry(&metadata)?;
    let minimum_retry_epoch = metadata.minimum_retry_epoch;
    let (mut committed_transactions, current_idempotency_epoch) = recover_retry_ledger(
        metadata.committed_transactions,
        metadata.current_idempotency_epoch,
        minimum_retry_epoch,
        scan,
        &mut registry,
    )?;
    if metadata
        .retired_retry_keys744
        .iter()
        .any(|key| committed_transactions.contains_key(key))
    {
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: "WAL retry resurrects a retired checkpoint identity",
        });
    }
    let (migration_complements, migration_complement_index) = merge_wal_migration_complements(
        metadata.migration_complements,
        checkpoint.semantic_revision().schema,
        scan,
    )?;
    let (causal_coverage_root, revision_effects, revision_effect_frontiers) =
        causal_ledger::recover_revision_effect_state(
            metadata.causal_coverage_root,
            metadata.revision_effects,
            metadata.revision_effect_frontiers,
            scan,
        )?;
    causal_ledger::validate_revision_effect_state(
        causal_coverage_root,
        &revision_effects,
        &revision_effect_frontiers,
    )?;
    // Rebind exact retry identities to the already validated causal record.
    // No-revision WAL seals deliberately remain standalone owned intents.
    let retry_phase = cfmd_allocator::AllocationPhase::start("recovery1069_retry_rebind");
    let mut effects_by_retry_target = BTreeMap::new();
    for effect in revision_effects.values() {
        let key = (
            DurableTransactionKey::new(effect.transaction_epoch, effect.transaction_id),
            effect.target_revision,
        );
        if effects_by_retry_target.insert(key, effect).is_some() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "multiple causal effects claim one exact retry target",
            });
        }
    }
    for ((key, target), effect) in effects_by_retry_target {
        if let Some(committed) = committed_transactions
            .get_mut(&key)
            .filter(|c| c.target_revision == target)
        {
            if !committed.same_client_intent(&effect.intent) {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "durable retry identity conflicts with causal effect payload",
                });
            }
            let rebound = DurableCommittedTransaction::from_effect(std::sync::Arc::clone(effect));
            if committed.atomic_group_retry1213() != rebound.atomic_group_retry1213() {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "atomic group retry identity conflicts with retained effect",
                });
            }
            if committed.native_cohort_retry_identity1162()?
                != rebound.native_cohort_retry_identity1162()?
            {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "native cohort retry identity conflicts with retained effect",
                });
            }
            if let Some(identity) = committed.retired_carrier_identity_h0002()
                && rebound
                    .retire_effect_h0002()?
                    .retired_carrier_identity_h0002()
                    != Some(identity)
            {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "retired Carrier retry identity conflicts with retained effect",
                });
            }
            *committed = rebound;
        }
    }

    drop(retry_phase);
    let persisted_historical_anchors = metadata.historical_epoch_anchors.clone();
    let mut historical_epoch_anchors = metadata.historical_epoch_anchors;
    for (effect_id, anchor) in &historical_epoch_anchors {
        let Some(event) = revision_effects
            .get(effect_id)
            .and_then(|effect| effect.semantic_change_event())
        else {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "historical epoch anchor does not reference a semantic migration effect",
            });
        };
        if anchor.effect_id != *effect_id
            || anchor.source_revision != event.source_revision
            || anchor.source_schema != event.source_schema
            || anchor.generation == 0
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "historical epoch anchor does not match its semantic migration boundary",
            });
        }
    }
    for committed in scan.committed() {
        let effect_id = committed
            .descriptor
            .revision_effect_id
            .unwrap_or(RevisionEffectId(committed.descriptor.transaction_id.raw()));
        let Some(event) = revision_effects
            .get(&effect_id)
            .and_then(|effect| effect.semantic_change_event())
        else {
            continue;
        };
        historical_epoch_anchors
            .entry(effect_id)
            .or_insert(HistoricalEpochAnchor {
                effect_id,
                source_revision: event.source_revision,
                source_schema: event.source_schema,
                generation,
            });
    }
    let portable_historical_epochs = if let Some(encoded) =
        metadata.historical_generation_capsule660.as_deref()
    {
        let decoded = super::portable_history::decode_generation_capsule660(encoded)?;
        if decoded.len() != persisted_historical_anchors.len() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "persisted historical generation capsule has incomplete effect coverage",
            });
        }
        for (effect_id, anchor) in &persisted_historical_anchors {
            let bytes = decoded.get(effect_id).ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "persisted historical generation capsule lacks a migration effect",
            })?;
            let closure = super::portable_history::PortableHistoricalEpochClosure::decode(bytes)?;
            let contains_source = closure.checkpoint.id() == anchor.source_revision
                || closure
                    .recovery_scan
                    .committed()
                    .iter()
                    .any(|event| event.descriptor.target_revision == anchor.source_revision);
            if closure.generation != anchor.generation
                || closure.effect_id != *effect_id
                || !contains_source
            {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "persisted historical generation capsule conflicts with source anchor",
                });
            }
        }
        decoded
    } else {
        BTreeMap::new()
    };
    let recovered_next_revision_effect_id = revision_effects
        .keys()
        .map(|id| id.0)
        .max()
        .unwrap_or(0)
        .checked_add(1)
        .ok_or(DurabilityError::Protocol {
            offset: 0,
            reason: "revision effect identity space is exhausted",
        })?;
    let next_revision_effect_id = metadata
        .next_revision_effect_id
        .max(recovered_next_revision_effect_id);
    if next_revision_effect_id > u128::from(u64::MAX) + 1 {
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: "revision effect identity high-watermark is outside the local namespace",
        });
    }
    Ok(CanonicalDurableState {
        checkpoint,
        durable_head: scan.durable_revision(),
        semantic_registry: registry,
        materialization_specs: materializations_after_tail392(metadata.materializations, scan)?,
        semantic_compiler_policy: metadata.semantic_compiler_policy,
        physical_artifact_specs: metadata.physical_artifacts,
        artifact_cores: metadata.artifact_cores,
        physical_checkpoint: metadata.physical_checkpoint,
        causal_checkpoint416: metadata.causal_checkpoint416,
        migration_complements: migration_complements.into(),
        migration_complement_index,
        historical_epoch_anchors: historical_epoch_anchors.into_iter().collect(),
        carrier_history_pins_h0018: metadata.carrier_history_pins_h0018,
        portable_historical_epochs: portable_historical_epochs.into(),
        early_source687: metadata.early_source687,
        retained_portable_checkpoint817: metadata.retained_portable_checkpoint817,
        fork_birth_parent845: metadata.fork_birth_parent845,
        replay_cut_h0001: metadata.replay_cut_h0001,
        current_idempotency_epoch,
        minimum_retry_epoch,
        committed_transactions,
        retired_retry_keys744: metadata.retired_retry_keys744,
        next_revision_effect_id,
        causal_coverage_root,
        revision_effects,
        revision_effect_frontiers,
        checkpoint_adoptions568: metadata.checkpoint_adoptions568,
    })
}

pub(super) fn validate_replicated_authority(
    canonical: &mut CanonicalDurableState,
    replication: &ReplicationAuthorityJournal,
    scan: &RecoveryScan,
) -> Result<(), DurabilityError> {
    let mut adopted = canonical.checkpoint_adoptions568.clone();
    let checkpoint_revision = scan.base_revision();
    for certificate in canonical.checkpoint_adoptions568.values() {
        if certificate.target_revision > checkpoint_revision {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "checkpoint adoption certificate is newer than published checkpoint",
            });
        }
    }
    for committed in scan.committed() {
        let descriptor = &committed.descriptor;
        if let Some(adoption) = descriptor.remote_adoption566 {
            super::transition::verify_published_remote_adoption567(
                replication,
                descriptor,
                adoption,
            )?;
            let certificate = metadata::DurableCheckpointAdoption568 {
                branch: adoption.branch,
                local_effect: descriptor
                    .revision_effect_id
                    .ok_or(DurabilityError::Protocol {
                        offset: 0,
                        reason: "adopted WAL commit has no local effect identity",
                    })?,
                target_revision: descriptor.target_revision,
            };
            if adopted
                .insert(adoption.remote_effect, certificate)
                .is_some()
            {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "remote effect was adopted by multiple linear WAL commits",
                });
            }
            let local_id = descriptor
                .revision_effect_id
                .ok_or(DurabilityError::Protocol {
                    offset: 0,
                    reason: "adopted WAL commit lacks local causal receipt identity",
                })?;
            if canonical
                .revision_effect_frontiers
                .get(&descriptor.target_revision)
                != Some(&BTreeSet::from([local_id]))
                || !canonical.revision_effects.contains_key(&local_id)
            {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "adopted WAL effect differs from canonical causal ledger",
                });
            }
        }
    }
    for (remote, certificate) in &adopted {
        let local = canonical
            .revision_effects
            .get(&certificate.local_effect)
            .ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "checkpoint adoption has no authoritative local causal record",
            })?;
        let envelope =
            replication
                .effect_envelope1044(*remote)
                .ok_or(DurabilityError::Protocol {
                    offset: 0,
                    reason: "checkpoint adoption lost its durable remote effect",
                })?;
        if certificate.branch != envelope.branch
            || replication.effect_stage(*remote)
                != Some(crate::replication::ReplicationEffectStage::Published)
            || certificate.target_revision != local.target_revision
            || envelope.effect.source_revision != local.source_revision
            || envelope.effect.target_revision != local.target_revision
            || envelope.effect.intent != local.intent
            || envelope.effect.change.canonical_causal_projection()
                != local.change.canonical_causal_projection()
            || canonical
                .revision_effect_frontiers
                .get(&local.target_revision)
                != Some(&BTreeSet::from([certificate.local_effect]))
            || !replication
                .revision_frontier(local.target_revision)
                .is_some_and(|frontier| frontier.len() == 1 && frontier.contains(remote))
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "checkpoint adoption certificate conflicts with canonical causal/replication cut",
            });
        }
    }
    for envelope in replication.effects_iter().map(|(_, envelope)| envelope) {
        let collision = canonical
            .revision_effect_frontiers
            .contains_key(&envelope.effect.target_revision);
        if canonical.revision_effects.contains_key(&envelope.effect.id)
            || (collision
                && !adopted.get(&envelope.effect.id).is_some_and(|certificate| {
                    certificate.target_revision == envelope.effect.target_revision
                }))
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "replicated causal authority collides with local authority",
            });
        }
        let expected = causal_ledger::causal_prerequisites_for_replicated_effect(
            &canonical.revision_effect_frontiers,
            replication,
            &envelope.effect,
        )?;
        if expected != envelope.effect.prerequisites {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "replayed replicated effect has a stale causal cut",
            });
        }
        install_intent_semantic_modules(&mut canonical.semantic_registry, &envelope.effect.intent)?;
    }
    canonical.checkpoint_adoptions568 = adopted;
    Ok(())
}

enum ReplayReadLayoutH0006 {
    Directory {
        directory: std::path::PathBuf,
        published: super::metadata_storage::PublishedRelativeMetadata1320,
    },
    SingleFile(crate::single_file::SingleFileReplayReaderH0006),
}

/// A short-lived process-local physical read lease, not a durable owner.
/// Exact committed extent and generation descriptors are captured under the
/// store lock. All checkpoint/WAL payload reads and decoding happen afterwards.
pub(super) struct ReplayReadSourceH0006 {
    layout: ReplayReadLayoutH0006,
    wal: crate::native_causal_journal::NativeReplayRangeH0006,
    generation: u64,
    base: RevisionId,
    head: RevisionId,
    next_lsn: u64,
    _pin: super::backend::ReplayGenerationPinH0006,
}

fn invalid_replay_source_h0006() -> DurabilityError {
    DurabilityError::Protocol {
        offset: 0,
        reason: "persisted replay generation differs from captured authority",
    }
}

fn checked_portable_epoch1280(
    bytes: &[u8],
    anchor: HistoricalEpochAnchor,
) -> Result<HistoricalEpochMaterial, DurabilityError> {
    let closure = super::portable_history::PortableHistoricalEpochClosure::decode(bytes)?;
    if closure.effect_id != anchor.effect_id
        || closure.checkpoint.id() != anchor.source_revision
            && !closure
                .recovery_scan
                .committed()
                .iter()
                .any(|entry| entry.descriptor.target_revision == anchor.source_revision)
    {
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: "portable historical closure does not contain anchor source revision",
        });
    }
    closure.material()
}

fn certify_historical_material1280(
    material: &mut HistoricalEpochMaterial,
    anchor: HistoricalEpochAnchor,
) -> Result<(), DurabilityError> {
    let HistoricalEpochMaterial {
        generation,
        checkpoint,
        recovery_scan,
        semantic_registry,
        metadata,
    } = material;
    if *generation != anchor.generation {
        return Err(invalid_replay_source_h0006());
    }
    let _canonical = recover_canonical_state(
        metadata.clone(),
        checkpoint.clone(),
        recovery_scan,
        *generation,
    )?;
    if checkpoint.id() == anchor.source_revision {
        return Ok(());
    }
    for committed in recovery_scan.committed() {
        install_intent_semantic_modules(semantic_registry, &committed.descriptor.intent)?;
        if committed.descriptor.target_revision == anchor.source_revision {
            return Ok(());
        }
    }
    Err(DurabilityError::Protocol {
        offset: 0,
        reason: "historical epoch anchor source revision is absent from its durable generation",
    })
}

type EarlyArchive1297 = super::portable_history::EarlySourceArchive1028;
enum HistoricalEpochRead1280 {
    Active(
        ReplayReadSourceH0006,
        HistoricalEpochAnchor,
        Option<HistoricalArchiveComposition1320>,
    ),
    PublishedDirectory {
        directory: std::path::PathBuf,
        anchor: HistoricalEpochAnchor,
        pin: super::backend::ReplayGenerationPinH0006,
        early: Option<HistoricalArchiveComposition1320>,
    },
    PublishedSingleFile(
        crate::single_file::SingleFileReplayReaderH0006,
        HistoricalEpochAnchor,
        super::backend::ReplayGenerationPinH0006,
        Option<HistoricalArchiveComposition1320>,
    ),
    Portable(std::sync::Arc<Vec<u8>>, HistoricalEpochAnchor),
    Retained(HistoricalEpochMaterial),
}

struct HistoricalArchiveComposition1320 {
    early: EarlyArchive1297,
    relative: Option<(
        super::portable_history::HistoricalCausalPin1319,
        PublishedRelativeCut1320,
    )>,
}
pub(super) enum PublishedRelativeCut1320 {
    NotPublished,
    Directory {
        directory: std::path::PathBuf,
        owner: super::metadata_storage::PublishedRelativeMetadata1320,
        generation: u64,
        base: kernel_types::RevisionId,
        _pin: super::backend::ReplayGenerationPinH0006,
    },
    SingleFile {
        reader: crate::single_file::SingleFileReplayReaderH0006,
        generation: u64,
        _pin: super::backend::ReplayGenerationPinH0006,
    },
}
impl PublishedRelativeCut1320 {
    pub(super) fn certify(
        self,
        root: kernel_types::RevisionId,
        early: Option<&EarlyArchive1297>,
    ) -> Result<bool, DurabilityError> {
        match self {
            Self::NotPublished => Ok(false),
            Self::Directory {
                directory,
                owner,
                generation,
                base,
                _pin,
            } => owner.certify(
                &directory,
                generation,
                base,
                early.map(EarlyArchive1297::frames),
            ),
            Self::SingleFile {
                mut reader,
                generation,
                _pin,
            } => {
                let view = reader.generation_view()?;
                let metadata = reader
                    .with_section_reader(
                        crate::single_file::SingleFileSectionKind::Metadata,
                        0,
                        |input, len| {
                            metadata::decode_from_reader(input, len)
                                .map_err(|reason| DurabilityError::Corruption { offset: 0, reason })
                        },
                    )?
                    .ok_or(DurabilityError::Protocol {
                        offset: 0,
                        reason: "relative source lacks published metadata",
                    })?;
                Ok(view.generation == generation
                    && reader.generation_view()? == view
                    && metadata.causal_coverage_root == Some(root))
            }
        }
    }
}
fn compose_archive1320(
    material: HistoricalEpochMaterial,
    composition: Option<HistoricalArchiveComposition1320>,
    effect: RevisionEffectId,
) -> Result<HistoricalEpochMaterial, DurabilityError> {
    if let Some(HistoricalArchiveComposition1320 { early, relative }) = composition {
        if let Some(composed) = early.merge_before(
            material.generation,
            &material.checkpoint,
            &material.recovery_scan,
        )? {
            if let Some((authority, published)) = relative {
                let root = authority.root();
                if composed.checkpoint().id() == root
                    && material.metadata.causal_coverage_root == Some(root)
                    && material.metadata.early_source687.as_ref() == Some(early.frames())
                    && published.certify(root, Some(&early))?
                {
                    let read = authority.read();
                    early.visit_closures1028(|source| {
                        read.certify_published_early_source1048(source, root)
                    })?;
                    return read
                        .normalize_composed_relation_migration_source1048(effect, &composed);
                }
            }
            return Ok(composed);
        }
    }
    Ok(material)
}
fn read_original_directory_parts1292(
    directory: &Path,
    manifest: ManifestRecord,
) -> Result<(metadata::DurableStoreMetadata, Revision, RecoveryScan), DurabilityError> {
    let metadata = read_published_metadata(directory, manifest)?;
    let registry = rebuild_semantic_registry(&metadata)?;
    let checkpoint = read_checkpoint_generation(directory, manifest, &registry)?;
    let scan = scan_published_causal_tail1028(directory, manifest, &metadata, checkpoint.id())?;
    Ok((metadata, checkpoint, scan))
}
fn certified_original_parts1292(
    anchor: HistoricalEpochAnchor,
    metadata: metadata::DurableStoreMetadata,
    checkpoint: Revision,
    recovery_scan: RecoveryScan,
) -> Result<HistoricalEpochMaterial, DurabilityError> {
    let semantic_registry = rebuild_semantic_registry(&metadata)?;
    let mut material = HistoricalEpochMaterial {
        generation: anchor.generation,
        metadata,
        checkpoint,
        recovery_scan,
        semantic_registry,
    };
    certify_historical_material1280(&mut material, anchor)?;
    Ok(material)
}
impl HistoricalEpochRead1280 {
    fn read(self) -> Result<HistoricalEpochMaterial, DurabilityError> {
        match self {
            Self::Active(mut source, anchor, early) => {
                if let ReplayReadLayoutH0006::SingleFile(reader) = &mut source.layout {
                    if let Some(bytes) = reader.portable_historical_epoch1280(anchor.effect_id)? {
                        return checked_portable_epoch1280(&bytes, anchor);
                    }
                }
                let (mut material, _, _, _) = source.read()?;
                certify_historical_material1280(&mut material, anchor)?;
                compose_archive1320(material, early, anchor.effect_id)
            }
            Self::PublishedDirectory {
                directory,
                anchor,
                pin,
                early,
            } => {
                let path = super::generation_layout::manifest_path(&directory, anchor.generation);
                let bytes = super::manifest::read_manifest_bytes_bounded(&path)?;
                let manifest = super::manifest::decode_manifest(&bytes)?;
                if manifest.generation != anchor.generation {
                    return Err(invalid_replay_source_h0006());
                }
                // The namespace lock and original generation pin prevent
                // relocation/retirement; verify the original immutable issuer
                // and exact manifest again after the detached archive read.
                super::manifest::issued_root833(&directory, anchor.generation)?;
                let (metadata, checkpoint, scan) =
                    read_original_directory_parts1292(&directory, manifest)?;
                let material = certified_original_parts1292(anchor, metadata, checkpoint, scan)?;
                let material = compose_archive1320(material, early, anchor.effect_id)?;
                if super::manifest::read_manifest_bytes_bounded(&path)? != bytes {
                    return Err(invalid_replay_source_h0006());
                }
                drop(pin);
                Ok(material)
            }
            Self::PublishedSingleFile(mut reader, anchor, pin, early) => {
                use crate::single_file::SingleFileSectionKind as Kind;
                if let Some(bytes) = reader.portable_historical_epoch1280(anchor.effect_id)? {
                    return checked_portable_epoch1280(&bytes, anchor);
                }
                let (metadata,checkpoint,scan)=reader.historical_epoch1292(anchor.generation,|reader,ordinal|{
                    let metadata=reader.with_section_reader(Kind::HistoricalMetadata,ordinal,|reader,len|{
                        metadata::decode_from_reader(reader,len).map_err(|reason|DurabilityError::Corruption{offset:0,reason})
                    })?.ok_or(DurabilityError::Protocol{offset:0,reason:"single-file historical epoch archive is missing metadata authority"})?;
                    let registry=rebuild_semantic_registry(&metadata)?;
                    let checkpoint=reader.with_section_reader(Kind::HistoricalCheckpoint,ordinal,|reader,len|{
                        checkpoint::decode_revision_from_reader1074(reader,len,&registry,&metadata)
                    })?.ok_or(DurabilityError::Protocol{offset:0,reason:"single-file historical epoch archive is missing checkpoint authority"})?;
                    let prepared=reader.with_section_reader(Kind::HistoricalPreparedCapsule,ordinal,|reader,len|{
                        let mut bytes=Vec::new();
                        bytes.try_reserve_exact(usize::try_from(len).map_err(|_|DurabilityError::PayloadTooLarge)?)
                            .map_err(|_|DurabilityError::PayloadTooLarge)?;
                        reader.read_to_end(&mut bytes)?;
                        decode_prepared_cut_capsule(&bytes)
                    })?.unwrap_or_default();
                    Ok((metadata,checkpoint,prepared.scan_seeds()))
                })?.ok_or(DurabilityError::Protocol{offset:0,reason:"single-file historical epoch archive is missing WAL authority"})?;
                let material = certified_original_parts1292(anchor, metadata, checkpoint, scan)?;
                let material = compose_archive1320(material, early, anchor.effect_id);
                drop(pin);
                material
            }
            Self::Portable(bytes, anchor) => checked_portable_epoch1280(bytes.as_ref(), anchor),
            Self::Retained(material) => Ok(material),
        }
    }
}

impl ReplayReadSourceH0006 {
    pub(super) fn wal_bytes(&self) -> u64 {
        self.wal.len()
    }

    pub(super) fn read(
        self,
    ) -> Result<
        (
            HistoricalEpochMaterial,
            [u8; 32],
            crate::pinned_read_h0006::PinnedReadStatsH0006,
            crate::pinned_read_h0006::PinnedReadStatsH0006,
        ),
        DurabilityError,
    > {
        let _phase = cfmd_allocator::AllocationPhase::start("h0006_replay_read_unlocked");
        let Self {
            layout,
            wal,
            generation,
            base,
            head,
            next_lsn,
            _pin,
        } = self;
        let invalid = invalid_replay_source_h0006;
        let (metadata, registry, checkpoint, scan, digest, wal_stats, section_stats) = match layout
        {
            ReplayReadLayoutH0006::Directory {
                directory,
                published,
            } => {
                let manifest_path = super::generation_layout::manifest_path(&directory, generation);
                let manifest_bytes = super::manifest::read_manifest_bytes_bounded(&manifest_path)?;
                let manifest = super::manifest::decode_manifest(&manifest_bytes)?;
                published.certify_manifest1383(&directory, manifest)?;
                super::manifest::issued_root833(&directory, generation)?;
                let metadata = read_published_metadata(&directory, manifest)?;
                let registry = rebuild_semantic_registry(&metadata)?;
                let checkpoint = read_checkpoint_generation(&directory, manifest, &registry)?;
                let prepared = if manifest.prepared_capsule_crc32c == 0 {
                    PreparedCutCapsule::default()
                } else {
                    read_prepared_cut_capsule_file(
                        &prepared_capsule_path(&directory, generation),
                        manifest.prepared_capsule_crc32c,
                    )?
                };
                let frontier = metadata
                    .revision_effect_frontiers
                    .get(&base)
                    .cloned()
                    .unwrap_or_default();
                let (scan, digest, wal_stats) = wal.read(&frontier, &prepared.scan_seeds())?;
                certify_published_manifest_tail_h0006(manifest, &scan)?;
                if super::manifest::read_manifest_bytes_bounded(&manifest_path)? != manifest_bytes {
                    return Err(invalid());
                }
                (
                    metadata,
                    registry,
                    checkpoint,
                    scan,
                    digest,
                    wal_stats,
                    Default::default(),
                )
            }
            ReplayReadLayoutH0006::SingleFile(mut reader) => {
                use crate::single_file::SingleFileSectionKind;
                let view = reader.generation_view()?;
                if view.generation != generation
                    || view.journal_end.is_some()
                    || view.journal_offset != wal.start()
                {
                    return Err(invalid());
                }
                let metadata = reader
                    .with_section_reader(SingleFileSectionKind::Metadata, 0, |r, len| {
                        metadata::decode_from_reader(r, len)
                            .map_err(|reason| DurabilityError::Corruption { offset: 0, reason })
                    })?
                    .ok_or_else(invalid)?;
                let registry = rebuild_semantic_registry(&metadata)?;
                let checkpoint = reader
                    .with_section_reader(SingleFileSectionKind::Checkpoint, 0, |r, len| {
                        checkpoint::decode_revision_from_reader1074(r, len, &registry, &metadata)
                    })?
                    .ok_or_else(invalid)?;
                let prepared = reader
                    .with_section_reader(SingleFileSectionKind::PreparedCapsule, 0, |r, len| {
                        let size =
                            usize::try_from(len).map_err(|_| DurabilityError::PayloadTooLarge)?;
                        let mut bytes = Vec::new();
                        bytes
                            .try_reserve_exact(size)
                            .map_err(|_| DurabilityError::PayloadTooLarge)?;
                        r.read_to_end(&mut bytes)?;
                        decode_prepared_cut_capsule(&bytes)
                    })?
                    .unwrap_or_default();
                let frontier = metadata
                    .revision_effect_frontiers
                    .get(&base)
                    .cloned()
                    .unwrap_or_default();
                let (scan, digest, wal_stats) = wal.read(&frontier, &prepared.scan_seeds())?;
                if reader.generation_view()? != view {
                    return Err(invalid());
                }
                (
                    metadata,
                    registry,
                    checkpoint,
                    scan,
                    digest,
                    wal_stats,
                    reader.stats(),
                )
            }
        };
        if checkpoint.id() != base
            || scan.base_revision() != base
            || scan.durable_revision() != head
            || scan.next_lsn() != next_lsn
            || scan.tail_status() != &crate::runtime::TailStatus::Clean
        {
            return Err(invalid());
        }
        drop(_pin);
        Ok((
            HistoricalEpochMaterial {
                generation,
                checkpoint,
                recovery_scan: scan,
                semantic_registry: registry,
                metadata,
            },
            digest,
            wal_stats,
            section_stats,
        ))
    }
}

impl DurableRevisionStore {
    pub(super) fn pin_replay_read_source_h0006(
        &self,
    ) -> Result<ReplayReadSourceH0006, DurabilityError> {
        self.pin_replay_read_source_with_stream1430(false)
    }

    fn pin_replay_read_source_with_stream1430(
        &self,
        history_only: bool,
    ) -> Result<ReplayReadSourceH0006, DurabilityError> {
        let invalid = invalid_replay_source_h0006;
        if self.poisoned
            || self.backend.is_volatile()
            || (!history_only && self.streaming_checkpoint.is_some())
        {
            return Err(invalid());
        }
        let wal = self.wal.native_ref().ok_or_else(invalid)?;
        let generation = self.generation;
        let base = self.checkpoint.id();
        if wal.state().generation != generation
            || wal.state().base_revision != base
            || wal.state().head != self.durable_head
        {
            return Err(invalid());
        }
        let pin = self.backend.pin_replay_generation_h0006(generation)?;
        let layout = if self.backend.is_single_file() {
            let reader = self.backend.single_file_replay_reader_h0006()?;
            if reader.generation() != generation {
                return Err(invalid());
            }
            ReplayReadLayoutH0006::SingleFile(reader)
        } else {
            let directory = self.backend.directory_root()?.to_path_buf();
            if wal.path() != super::generation_layout::native_causal_path(&directory, generation) {
                return Err(invalid());
            }
            let published = self
                .backend
                .published_metadata1035()?
                .pin_relative1320(&directory, generation, base)?;
            ReplayReadLayoutH0006::Directory {
                directory,
                published,
            }
        };
        Ok(ReplayReadSourceH0006 {
            layout,
            wal: wal.pin_replay_range_h0006()?,
            generation,
            base,
            head: self.durable_head,
            next_lsn: self.wal.next_lsn(),
            _pin: pin,
        })
    }
}

impl DurableRevisionStore {
    /// Pin the exact persisted range containing a recovered native PREPARE.
    /// The returned one-shot reader owns only an existing generation lease;
    /// checkpoint/WAL decoding occurs after the caller releases the writer lock.
    pub fn pin_recovered_native_formation1163(
        &self,
        token: crate::DurablePrepareToken,
        formation: RevisionId,
        max_records: u64,
    ) -> Result<
        impl FnOnce() -> Result<HistoricalEpochMaterial, DurabilityError> + use<>,
        DurabilityError,
    > {
        let invalid = invalid_replay_source_h0006;
        let (live, descriptor) = self
            .recovered_native_prepare1154(token.transaction_id())?
            .ok_or_else(invalid)?;
        let observations = descriptor.intent.relational_causal_observations();
        let base = self
            .rowless_checkpoint_source_revision()
            .ok_or_else(invalid)?;
        if live != token
            || formation < base
            || formation < self.causal_coverage_root()
            || formation >= descriptor.source_revision
            || descriptor.source_revision.raw().saturating_sub(base.raw()) > max_records
            || observations.is_empty()
            || observations.iter().any(|item| {
                item.observed_revision != formation
                    || item.source_transition_epoch != Some(1)
                    || !item.intent_prefix.is_empty()
                    || item
                        .forest_cohort_receipt732
                        .is_none_or(|receipt| receipt.native_source1160.is_none())
            })
        {
            return Err(invalid());
        }
        let source = self.pin_replay_read_source_h0006()?;
        Ok(move || {
            let (material, _, _, _) = source.read()?;
            let mut exact = material
                .recovery_scan()
                .unresolved_prepares()
                .iter()
                .filter(|(lsn, descriptor, crc)| {
                    *lsn == token.prepare_lsn()
                        && *crc == token.prepare_payload_crc32c()
                        && descriptor.transaction_id == token.transaction_id()
                        && descriptor.target_revision == token.target_revision()
                        && descriptor.revision_effect_id == Some(token.revision_effect_id())
                });
            if exact.next().is_none() || exact.next().is_some() {
                return Err(invalid());
            }
            Ok(material)
        })
    }
}

impl DurableRevisionStore {
    #[allow(
        clippy::too_many_lines,
        reason = "Keep the complete operator or protocol case analysis together."
    )]
    /// Scan the pinned Single-file native tail without decoding the semantic checkpoint.
    pub(super) fn read_pinned_single_file_tail1047(
        &self,
        reader: &mut crate::single_file::SingleFileContainer,
        view: &crate::SingleFileGenerationView,
        metadata: &metadata::DurableStoreMetadata,
    ) -> Result<RecoveryScan, DurabilityError> {
        let invalid = || DurabilityError::Protocol {
            offset: 0,
            reason: "current persisted generation differs from pinned native authority",
        };
        let wal = self.wal.native_ref().ok_or_else(invalid)?;
        let base = self.checkpoint.id();
        if view.generation != self.generation
            || view.journal_end.is_some()
            || wal.path() != reader.path()
            || wal.region_start() != view.journal_offset
            || wal.state().generation != self.generation
            || wal.state().base_revision != base
            || wal.state().head != self.durable_head
        {
            return Err(invalid());
        }
        let prepared = reader
            .read_section(
                crate::single_file::SingleFileSectionKind::PreparedCapsule,
                0,
            )?
            .map_or_else(
                || Ok(PreparedCutCapsule::default()),
                |bytes| decode_prepared_cut_capsule(&bytes),
            )?;
        let frontier = metadata
            .revision_effect_frontiers
            .get(&base)
            .cloned()
            .unwrap_or_default();
        let scan = reader.scan_active_journal_bound1047(
            base,
            &frontier,
            &prepared.scan_seeds(),
            Some(wal.state().root),
        )?;
        if reader.generation_view()? != *view
            || scan.base_revision() != base
            || scan.durable_revision() != self.durable_head
            || scan.next_lsn() != self.wal.next_lsn()
            || scan.tail_status() != &crate::runtime::TailStatus::Clean
        {
            return Err(invalid());
        }
        Ok(scan)
    }

    /// Reads the actual current published generation and its active CFNA extent.
    /// Both layouts use the same validated checkpoint/WAL material, without opening
    /// a second store or writing a decrypted Single-file journal to disk.
    pub(super) fn read_current_persisted_material1047(
        &self,
    ) -> Result<(HistoricalEpochMaterial, [u8; 32]), DurabilityError> {
        let invalid = || DurabilityError::Protocol {
            offset: 0,
            reason: "current persisted generation differs from pinned native authority",
        };
        if self.poisoned || self.backend.is_volatile() || self.streaming_checkpoint.is_some() {
            return Err(invalid());
        }
        let wal = self.wal.native_ref().ok_or_else(invalid)?;
        if wal.state().generation != self.generation
            || wal.state().base_revision != self.checkpoint.id()
            || wal.state().head != self.durable_head
        {
            return Err(invalid());
        }
        let root = wal.state().root;
        let digest = wal.active_region_sha2561047()?;
        let (generation, metadata, registry, checkpoint, scan) = if self.backend.is_single_file() {
            use crate::single_file::SingleFileSectionKind;
            let mut reader = self.backend.single_file_source_reader856()?;
            let view = reader.generation_view()?;
            if view.generation != self.generation
                || view.journal_end.is_some()
                || wal.path() != reader.path()
                || wal.region_start() != view.journal_offset
            {
                return Err(invalid());
            }
            let metadata = reader
                .with_section_reader(SingleFileSectionKind::Metadata, 0, |r, len| {
                    metadata::decode_from_reader(r, len)
                        .map_err(|reason| DurabilityError::Corruption { offset: 0, reason })
                })?
                .ok_or_else(invalid)?;
            let registry = rebuild_semantic_registry(&metadata)?;
            let checkpoint = reader
                .with_section_reader(SingleFileSectionKind::Checkpoint, 0, |r, len| {
                    checkpoint::decode_revision_from_reader1074(r, len, &registry, &metadata)
                })?
                .ok_or_else(invalid)?;
            let scan = self.read_pinned_single_file_tail1047(&mut reader, &view, &metadata)?;
            (view.generation, metadata, registry, checkpoint, scan)
        } else {
            let directory = self.backend.directory_root()?;
            let manifest = read_current_manifest(directory)?;
            if manifest.generation != self.generation
                || manifest.base_revision != self.checkpoint.id()
                || wal.path()
                    != super::generation_layout::native_causal_path(directory, manifest.generation)
            {
                return Err(invalid());
            }
            let metadata = read_published_metadata(directory, manifest)?;
            let registry = rebuild_semantic_registry(&metadata)?;
            let checkpoint = read_checkpoint_generation(directory, manifest, &registry)?;
            let frontier = metadata
                .revision_effect_frontiers
                .get(&checkpoint.id())
                .cloned()
                .unwrap_or_default();
            let scan = scan_published_causal_tail_with_frontier1035(
                directory,
                manifest,
                &frontier,
                checkpoint.id(),
                Some(root),
            )?;
            if read_current_manifest(directory)? != manifest {
                return Err(invalid());
            }
            (manifest.generation, metadata, registry, checkpoint, scan)
        };
        if checkpoint.id() != self.checkpoint.id()
            || scan.base_revision() != checkpoint.id()
            || scan.durable_revision() != self.durable_head
            || scan.next_lsn() != self.wal.next_lsn()
            || scan.tail_status() != &crate::runtime::TailStatus::Clean
            || wal.active_region_sha2561047()? != digest
        {
            return Err(invalid());
        }
        Ok((
            HistoricalEpochMaterial {
                generation,
                checkpoint,
                recovery_scan: scan,
                semantic_registry: registry,
                metadata,
            },
            digest,
        ))
    }

    /// Independently admits the current committed native Physical generation.
    pub fn current_persisted_material1047(
        &self,
    ) -> Result<HistoricalEpochMaterial, DurabilityError> {
        let (material, _) = self.read_current_persisted_material1047()?;
        let _ = recover_canonical_state(
            material.metadata.clone(),
            material.checkpoint.clone(),
            &material.recovery_scan,
            material.generation,
        )?;
        if material
            .metadata
            .physical_checkpoint
            .as_ref()
            .is_none_or(|image| {
                image.revision != material.checkpoint.id() || image.validate().is_err()
            })
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "current committed epoch is not a matching native physical generation",
            });
        }
        Ok(material)
    }

    /// Shared original physical generation reader, without a portable substitute.
    pub(super) fn read_historical_generation_parts_h0018(
        &mut self,
        requested_generation: u64,
    ) -> Result<(u64, metadata::DurableStoreMetadata, Revision, RecoveryScan), DurabilityError>
    {
        let (generation, metadata, checkpoint, scan) = if self.backend.is_single_file() {
            let active_generation = self.generation;
            let container = self.backend.single_file_container()?;
            if requested_generation == active_generation {
                let view = container.generation_view()?;
                if view.generation != requested_generation {
                    return Err(DurabilityError::Protocol {
                        offset: 0,
                        reason: "single-file historical epoch anchor generation is not active",
                    });
                }
                let metadata = container
                    .with_section_reader(
                        crate::single_file::SingleFileSectionKind::Metadata,
                        0,
                        |reader, len| {
                            metadata::decode_from_reader(reader, len)
                                .map_err(|reason| DurabilityError::Corruption { offset: 0, reason })
                        },
                    )?
                    .ok_or(DurabilityError::Corruption {
                        offset: 0,
                        reason: "single-file historical metadata section is missing",
                    })?;
                let initial_registry = rebuild_semantic_registry(&metadata)?;
                let checkpoint = container
                    .with_section_reader(
                        crate::single_file::SingleFileSectionKind::Checkpoint,
                        0,
                        |reader, len| {
                            checkpoint::decode_revision_from_reader1074(
                                reader,
                                len,
                                &initial_registry,
                                &metadata,
                            )
                        },
                    )?
                    .ok_or(DurabilityError::Corruption {
                        offset: 0,
                        reason: "single-file historical checkpoint section is missing",
                    })?;
                let prepared = container
                    .read_section(
                        crate::single_file::SingleFileSectionKind::PreparedCapsule,
                        0,
                    )?
                    .map_or_else(
                        || Ok(PreparedCutCapsule::default()),
                        |bytes| decode_prepared_cut_capsule(&bytes),
                    )?;
                let frontier = metadata
                    .revision_effect_frontiers
                    .get(&checkpoint.id())
                    .cloned()
                    .unwrap_or_default();
                let scan = container.scan_active_journal_read_only(
                    checkpoint.id(),
                    &frontier,
                    &prepared.scan_seeds(),
                )?;
                (view.generation, metadata, checkpoint, scan)
            } else {
                let metadata = container
                    .with_historical_epoch_section_reader(
                        requested_generation,
                        crate::single_file::SingleFileSectionKind::HistoricalMetadata,
                        |reader, len| {
                            metadata::decode_from_reader(reader, len)
                                .map_err(|reason| DurabilityError::Corruption { offset: 0, reason })
                        },
                    )?
                    .ok_or(DurabilityError::Protocol {
                        offset: 0,
                        reason: "single-file historical epoch archive is missing metadata authority",
                    })?;
                let initial_registry = rebuild_semantic_registry(&metadata)?;
                let checkpoint = container
                    .with_historical_epoch_section_reader(
                        requested_generation,
                        crate::single_file::SingleFileSectionKind::HistoricalCheckpoint,
                        |reader, len| {
                            checkpoint::decode_revision_from_reader1074(reader, len, &initial_registry, &metadata)
                        },
                    )?
                    .ok_or(DurabilityError::Protocol {
                        offset: 0,
                        reason: "single-file historical epoch archive is missing checkpoint authority",
                    })?;
                let prepared = container
                    .read_historical_epoch_section(
                        requested_generation,
                        crate::single_file::SingleFileSectionKind::HistoricalPreparedCapsule,
                    )?
                    .map_or_else(
                        || Ok(PreparedCutCapsule::default()),
                        |bytes| decode_prepared_cut_capsule(&bytes),
                    )?;
                let scan = container
                    .scan_historical_epoch_journal(requested_generation, &prepared.scan_seeds())?
                    .ok_or(DurabilityError::Protocol {
                        offset: 0,
                        reason: "single-file historical epoch archive is missing WAL authority",
                    })?;
                (requested_generation, metadata, checkpoint, scan)
            }
        } else {
            let directory = self.backend.historical_directory_root()?;
            let manifest = read_manifest_generation(directory, requested_generation)?;
            let (metadata, checkpoint, scan) =
                read_original_directory_parts1292(directory, manifest)?;
            (manifest.generation, metadata, checkpoint, scan)
        };

        Ok((generation, metadata, checkpoint, scan))
    }

    pub(super) fn read_historical_generation_h0018(
        &mut self,
        generation: u64,
    ) -> Result<HistoricalEpochMaterial, DurabilityError> {
        let (generation, metadata, checkpoint, recovery_scan) =
            self.read_historical_generation_parts_h0018(generation)?;
        let semantic_registry = rebuild_semantic_registry(&metadata)?;
        let _ = recover_canonical_state(
            metadata.clone(),
            checkpoint.clone(),
            &recovery_scan,
            generation,
        )?;
        Ok(HistoricalEpochMaterial {
            generation,
            metadata,
            checkpoint,
            recovery_scan,
            semantic_registry,
        })
    }

    pub(super) fn pin_published_relative_cut1448(
        &self,
    ) -> Result<PublishedRelativeCut1320, DurabilityError> {
        let root = self.causal_coverage_root;
        if self.backend.is_volatile()
            || root > self.checkpoint.id()
            || self
                .revision_effect_frontiers
                .get(&root)
                .is_none_or(|ids| ids.is_empty())
        {
            return Ok(PublishedRelativeCut1320::NotPublished);
        }
        if self.backend.is_single_file() {
            Ok(PublishedRelativeCut1320::SingleFile {
                reader: self.backend.single_file_replay_reader_h0006()?,
                generation: self.generation,
                _pin: self.backend.pin_replay_generation_h0006(self.generation)?,
            })
        } else {
            let directory = self.backend.directory_root()?;
            let owner = self.backend.published_metadata1035()?;
            if owner.causal_root1046() != Some(root) {
                return Ok(PublishedRelativeCut1320::NotPublished);
            }
            Ok(PublishedRelativeCut1320::Directory {
                directory: directory.to_path_buf(),
                owner: owner.pin_relative1320(directory, self.generation, self.checkpoint.id())?,
                generation: self.generation,
                base: self.checkpoint.id(),
                _pin: self.backend.pin_replay_generation_h0006(self.generation)?,
            })
        }
    }

    /// Pin the original published generation or active WAL range. Decoding
    /// runs outside the store guard for persisted originals and shared
    /// in-memory portable capsules. A published-relative source also pins
    /// the original current publication and persistent canonical roots.
    /// The caller must drop its store guard before invoking the one-shot read.
    pub fn pin_historical_epoch_material1280(
        &mut self,
        effect: RevisionEffectId,
    ) -> Result<
        Option<impl FnOnce() -> Result<HistoricalEpochMaterial, DurabilityError> + use<>>,
        DurabilityError,
    > {
        let Some(anchor) = self.historical_epoch_anchors.get(&effect).copied() else {
            return Ok(None);
        };
        let portable = self.portable_historical_epochs.pin1296(&effect);
        // Same necessary predicate as published_relative_root1046, before
        // physical metadata verification. Negating it cannot admit a
        // formerly normalized relative archive through plain merge.
        let relative_possible = self.early_source687.is_some()
            && self.causal_coverage_root <= self.checkpoint.id()
            && self
                .revision_effect_frontiers
                .get(&self.causal_coverage_root)
                .is_some_and(|ids| !ids.is_empty());
        // An unpublished job mirrors into a new generation. It cannot alter
        // the pinned published generation or sealed original native WAL end.
        // This is read-only history authority, not a second checkpoint job.
        let detachable =
            !self.poisoned && !self.backend.is_volatile() && self.wal.native_ref().is_some();
        let composition =
            || -> Result<Option<HistoricalArchiveComposition1320>, DurabilityError> {
                let Some(early) = self.early_source687.clone() else {
                    return Ok(None);
                };
                let relative = if relative_possible {
                    let root = self.causal_coverage_root;
                    let cut = if self.backend.is_single_file() {
                        PublishedRelativeCut1320::SingleFile {
                            reader: self.backend.single_file_replay_reader_h0006()?,
                            generation: self.generation,
                            _pin: self.backend.pin_replay_generation_h0006(self.generation)?,
                        }
                    } else {
                        let directory = self.backend.directory_root()?;
                        let owner = self.backend.published_metadata1035()?;
                        if owner.causal_root1046() != Some(root) {
                            PublishedRelativeCut1320::NotPublished
                        } else {
                            PublishedRelativeCut1320::Directory {
                                directory: directory.to_path_buf(),
                                owner: owner.pin_relative1320(
                                    directory,
                                    self.generation,
                                    self.checkpoint.id(),
                                )?,
                                generation: self.generation,
                                base: self.checkpoint.id(),
                                _pin: self.backend.pin_replay_generation_h0006(self.generation)?,
                            }
                        }
                    };
                    Some((self.pin_historical_causal1319(), cut))
                } else {
                    None
                };
                Ok(Some(HistoricalArchiveComposition1320 { early, relative }))
            };
        let read = if let Some(bytes) = portable {
            HistoricalEpochRead1280::Portable(bytes, anchor)
        } else if detachable && anchor.generation == self.generation {
            HistoricalEpochRead1280::Active(
                self.pin_replay_read_source_with_stream1430(true)?,
                anchor,
                composition()?,
            )
        } else if detachable && anchor.generation < self.generation {
            let pin = self
                .backend
                .pin_replay_generation_h0006(anchor.generation)?;
            if self.backend.is_single_file() {
                HistoricalEpochRead1280::PublishedSingleFile(
                    self.backend.single_file_replay_reader_h0006()?,
                    anchor,
                    pin,
                    composition()?,
                )
            } else {
                let directory = self.backend.historical_directory_root()?.to_path_buf();
                HistoricalEpochRead1280::PublishedDirectory {
                    directory,
                    anchor,
                    pin,
                    early: composition()?,
                }
            }
        } else {
            let Some(material) = self.historical_epoch_material(effect)? else {
                return Ok(None);
            };
            HistoricalEpochRead1280::Retained(material)
        };
        Ok(Some(move || read.read()))
    }

    pub fn historical_epoch_material(
        &mut self,
        effect_id: RevisionEffectId,
    ) -> Result<Option<HistoricalEpochMaterial>, DurabilityError> {
        let Some(anchor) = self.historical_epoch_anchors.get(&effect_id).copied() else {
            return Ok(None);
        };

        if let Some(bytes) = self.portable_historical_epochs.get(&effect_id) {
            return checked_portable_epoch1280(bytes, anchor).map(Some);
        }
        if self.backend.is_single_file() {
            let container = self.backend.single_file_container()?;
            if let Some(bytes) = container.read_portable_historical_epoch(effect_id)? {
                return checked_portable_epoch1280(&bytes, anchor).map(Some);
            }
        }
        let (generation, metadata, checkpoint, recovery_scan) =
            self.read_historical_generation_parts_h0018(anchor.generation)?;
        let semantic_registry = rebuild_semantic_registry(&metadata)?;
        let mut material = HistoricalEpochMaterial {
            generation,
            metadata,
            checkpoint,
            recovery_scan,
            semantic_registry,
        };
        certify_historical_material1280(&mut material, anchor)?;
        let HistoricalEpochMaterial {
            metadata,
            checkpoint,
            recovery_scan: scan,
            ..
        } = &material;
        if let Some(archive) = &self.early_source687 {
            if let Some(material) = archive.merge_before(generation, &checkpoint, &scan)? {
                let root = self.causal_coverage_root;
                if material.checkpoint().id() == root
                    && metadata.causal_coverage_root == Some(root)
                    && metadata.early_source687.as_ref() == Some(archive.frames())
                    && self.published_relative_root1046()?
                {
                    archive.visit_closures1028(|source| {
                        self.certify_published_early_source1048(source, root)
                    })?;
                    return self
                        .normalize_composed_relation_migration_source1048(effect_id, &material)
                        .map(Some);
                }
                return Ok(Some(material));
            }
        }
        Ok(Some(material))
    }

    /// Opens a store only after the target directory has passed the named
    /// supported-platform durability profile and live fsync/rename probe.
    pub fn open_on_supported_platform(
        directory: impl AsRef<Path>,
        profile: SupportedDurabilityProfile,
        campaign: &VerifiedDestructiveDurabilityCampaignEvidence,
    ) -> Result<(Self, RecoveryScan), DurabilityError> {
        certify_supported_durability_platform(directory.as_ref(), profile, campaign)?;
        Self::open(directory)
    }

    pub fn open(directory: impl AsRef<Path>) -> Result<(Self, RecoveryScan), DurabilityError> {
        Self::open_inner(directory.as_ref(), false)
    }

    /// Independently verifies this store's published checkpoint bytes against
    /// an immutable, source-issued physical checkpoint epoch. No full revision
    /// is decoded, and a source belonging to the durable WAL head rather than
    /// the older checkpoint cannot be substituted.
    ///
    /// A single-file store has a different framing authority and is rejected;
    /// this is not a fallback to full semantic rows.
    pub fn verify_checkpoint_source_native(
        &self,
        source: &dyn super::SourceIssuedCheckpointRows,
    ) -> Result<crate::SourceNativeCheckpointImage, DurabilityError> {
        let directory = self.backend.directory_root()?;
        let manifest = read_current_manifest(directory)?;
        if manifest.generation != self.generation
            || manifest.base_revision != self.checkpoint.id()
            || manifest.base_revision != source.source_revision()
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "source-native checkpoint must match the durable base epoch",
            });
        }
        super::checkpoint_storage::read_checkpoint_generation_source_native(
            directory, manifest, source,
        )
    }

    pub fn open_with_external_freshness_on_supported_platform(
        directory: impl AsRef<Path>,
        profile: SupportedDurabilityProfile,
        campaign: &VerifiedDestructiveDurabilityCampaignEvidence,
        config: ExternalFreshnessConfig,
        authority: Box<dyn ExternalFreshnessAuthority>,
    ) -> Result<(Self, RecoveryScan), DurabilityError> {
        certify_supported_durability_platform(directory.as_ref(), profile, campaign)?;
        Self::open_with_external_freshness(directory, config, authority)
    }

    pub fn open_with_external_freshness(
        directory: impl AsRef<Path>,
        config: ExternalFreshnessConfig,
        authority: Box<dyn ExternalFreshnessAuthority>,
    ) -> Result<(Self, RecoveryScan), DurabilityError> {
        let directory = directory.as_ref();
        let material = super::backend::DurabilityBackend::probe_directory_freshness(directory)?;
        let (mut freshness, pending_advance) =
            ExternalFreshnessState::recover_preflight(&material, config, authority)?;
        let (mut store, scan) = Self::open_inner(directory, true)?;
        freshness.complete_recovery_advance(pending_advance)?;
        store.external_freshness = Some(freshness);
        Ok((store, scan))
    }

    fn open_inner(
        directory: &Path,
        allow_external_freshness: bool,
    ) -> Result<(Self, RecoveryScan), DurabilityError> {
        let directory = directory.to_path_buf();
        let directory_lock = lock_directory(&directory)?;
        remove_orphan_checkpoint_stream_spools(&directory)?;
        let manifest = read_current_manifest(&directory)?;
        let (metadata, published_metadata) =
            read_published_metadata_owned1035(&directory, manifest)?;
        let checkpoint_realization_binding = metadata.checkpoint_realization;
        if metadata.external_freshness.is_some() && !allow_external_freshness {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "externally anchored store requires freshness-aware open",
            });
        }
        let registry = rebuild_semantic_registry(&metadata)?;
        let (checkpoint, wal, scan) =
            open_published_generation(&directory, manifest, &registry, &metadata)?;
        let mut canonical =
            recover_canonical_state(metadata, checkpoint, &scan, manifest.generation)?;
        let replication =
            ReplicationAuthorityJournal::open_or_create(directory.join("replication.cfre"))?;
        validate_replicated_authority(&mut canonical, &replication, &scan)?;
        let prepared_transactions =
            super::prepared_lifecycle::PreparedTransactionLedger::from_recovery_scan(&scan);
        let mut store = canonical.into_store(
            super::backend::DurabilityBackend::directory(
                directory,
                directory_lock,
                published_metadata,
            ),
            manifest.generation,
            wal.into(),
            replication,
        );
        store.checkpoint_realization = checkpoint_realization_binding
            .map(|binding| {
                if binding.revision != store.checkpoint.id() {
                    return Err(DurabilityError::Corruption {
                        offset: 0,
                        reason: "published durable realization is bound to a different checkpoint revision",
                    });
                }
                read_published_factorized_realization(
                    store.backend.directory_root()?,
                    manifest.generation,
                    binding,
                )
            })
            .transpose()?;
        store.prepared_transactions = prepared_transactions;
        store.verify_carrier_history_pins_h0018()?;
        Ok((store, scan))
    }
}

/// The independently published checkpoint epoch, without a reconstructed
/// semantic `Revision`. It is an admission input, not a published root.
/// Both physical bytes and relation layout recipes originate in the
/// checksum-verified generation metadata; the checkpoint proposal comes
/// from the separately checksum-verified logical stream.
#[derive(Debug)]
pub struct PublishedCheckpointBootstrap378 {
    causal_checkpoint416: Option<crate::DurableCausalCheckpoint416>,
    manifest: ManifestRecord,
    proposal: crate::CheckpointBootstrapProposal,
    physical: crate::descriptor::DurablePhysicalCheckpointImage,
    recipes: Vec<DurablePhysicalArtifactSpec>,
    registry: SemanticRegistry,
    materializations: Vec<DurableMaterializationSpec>,
}

impl PublishedCheckpointBootstrap378 {
    /// Recheck a row-bearing candidate against the causal image independently
    /// decoded from the published generation, never against its own checksum.
    /// This certifies membership in the persisted generation, not the honesty
    /// of the historical issuer that originally published that generation.
    pub fn certify_persisted_rowbearing_union767(
        &self,
        candidate: &crate::DurableCausalCheckpoint416,
    ) -> Result<usize, &'static str> {
        let persisted = self
            .causal_checkpoint416
            .as_ref()
            .ok_or("published generation does not own a causal checkpoint")?;
        if persisted != candidate || self.materializations.is_empty() {
            return Err("candidate differs from the published causal image");
        }
        persisted.audit_rowbearing_bag_union766(
            &self.physical,
            &self.materializations,
            self.proposal.semantic_context(),
            &self.registry,
        )
    }

    pub fn causal_output_checkpoint416(&self) -> Option<&crate::DurableCausalCheckpoint416> {
        self.causal_checkpoint416.as_ref()
    }
    pub fn proposal(&self) -> &crate::CheckpointBootstrapProposal {
        &self.proposal
    }
    /// Transfer the independently framed bootstrap lineage without cloning
    /// its per-occurrence handles or semantic coordinates.
    pub fn into_provenance389(
        self,
    ) -> BTreeMap<kernel_types::SemanticId, Vec<crate::SourceNativeOccurrence>> {
        self.proposal.into_provenance389()
    }
    pub fn physical(&self) -> &crate::descriptor::DurablePhysicalCheckpointImage {
        &self.physical
    }
    pub fn recipes(&self) -> &[DurablePhysicalArtifactSpec] {
        &self.recipes
    }
    pub fn registry(&self) -> &SemanticRegistry {
        &self.registry
    }

    /// Physical-only independently framed admission, without transient
    /// per-occurrence provenance or birth-rank storage.
    pub fn verify_source_native_admission390(
        &self,
        path: impl AsRef<Path>,
        source: &dyn super::SourceIssuedCheckpointRows,
    ) -> Result<crate::SourceNativeAdmissionImage390, DurabilityError> {
        let directory = path.as_ref();
        if read_current_manifest(directory)? != self.manifest
            || source.source_revision() != self.manifest.base_revision
            || source.semantic_context() != self.proposal.semantic_context()
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "source-native bootstrap manifest or epoch changed",
            });
        }
        let verified =
            super::checkpoint_storage::read_checkpoint_generation_source_native_admission390(
                directory,
                self.manifest,
                source,
                &self.proposal,
            )?;
        if read_current_manifest(directory)? != self.manifest {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "source-native bootstrap manifest switched during verification",
            });
        }
        Ok(verified)
    }

    /// The verified scan compares full bootstrap Carrier metadata in place,
    /// retaining only birth ranks instead of another O(N) provenance catalog.
    pub fn verify_source_native_births390(
        &self,
        path: impl AsRef<Path>,
        source: &dyn super::SourceIssuedCheckpointRows,
    ) -> Result<crate::SourceNativeBirthImage390, DurabilityError> {
        let directory = path.as_ref();
        if read_current_manifest(directory)? != self.manifest
            || source.source_revision() != self.manifest.base_revision
            || source.semantic_context() != self.proposal.semantic_context()
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "source-native bootstrap manifest or epoch changed",
            });
        }
        let verified =
            super::checkpoint_storage::read_checkpoint_generation_source_native_births390(
                directory,
                self.manifest,
                source,
                &self.proposal,
            )?;
        if read_current_manifest(directory)? != self.manifest {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "source-native bootstrap manifest switched during verification",
            });
        }
        Ok(verified)
    }

    /// Independently rescans the same published checkpoint against the exact
    /// provisional physical root. The manifest identity is checked before and
    /// after IO to reject a concurrent generation switch. This API never
    /// attempts a full-Revision fallback or creates a row catalog.
    pub fn verify_source_native(
        &self,
        path: impl AsRef<Path>,
        source: &dyn super::SourceIssuedCheckpointRows,
    ) -> Result<crate::SourceNativeCheckpointImage, DurabilityError> {
        let directory = path.as_ref();
        if read_current_manifest(directory)? != self.manifest
            || source.source_revision() != self.manifest.base_revision
            || source.semantic_context() != self.proposal.semantic_context()
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "source-native bootstrap manifest or epoch changed",
            });
        }
        let observed = super::checkpoint_storage::read_checkpoint_generation_source_native(
            directory,
            self.manifest,
            source,
        )?;
        if read_current_manifest(directory)? != self.manifest {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "source-native bootstrap manifest switched during verification",
            });
        }
        Ok(observed)
    }
}

/// A read-only, manifest-certified WAL/causal tail for rowless bootstrap.
/// This is NOT a writable durability owner or a COMMIT acknowledgement.
/// Receipts are issued by the same persisted causal ledger verifier as full
/// recovery, rather than inferred from replayed physical rows.
#[derive(Debug)]
pub struct PublishedNativeTail381 {
    // Own the same per-directory exclusion lock used by full recovery for
    // the entire checkpoint + WAL + causal admission sequence.
    _directory_lock: std::fs::File,
    directory: std::path::PathBuf,
    manifest: ManifestRecord,
    metadata: metadata::DurableStoreMetadata,
    published_metadata: PublishedMetadata1035,
    local_torn_tail1041: Option<(u64, [u8; 32])>,
    scan: RecoveryScan,
    registry: SemanticRegistry,
    materializations: Vec<DurableMaterializationSpec>,
    receipts: BTreeMap<RevisionId, std::sync::Arc<DurableRevisionEffectRecord>>,
}

/// Common authenticated receipt interface for native replay. Directory and
/// single-file each independently admit their physical WAL generation.
pub trait PublishedNativeReplayEvidence557 {
    fn receipt(&self, target: RevisionId) -> Option<&std::sync::Arc<DurableRevisionEffectRecord>>;
    fn physical_artifact_specs(&self) -> &[DurablePhysicalArtifactSpec];
}

/// Owned, read-only receipt witness; its provenance is the verified historical
/// material, not a caller-provided effect map or reconstructed runtime root.
struct HistoricalNativeReplayEvidence789 {
    receipts: BTreeMap<RevisionId, std::sync::Arc<DurableRevisionEffectRecord>>,
    physical_artifact_specs: Vec<DurablePhysicalArtifactSpec>,
}

impl PublishedNativeReplayEvidence557 for HistoricalNativeReplayEvidence789 {
    fn receipt(&self, target: RevisionId) -> Option<&std::sync::Arc<DurableRevisionEffectRecord>> {
        self.receipts.get(&target)
    }

    fn physical_artifact_specs(&self) -> &[DurablePhysicalArtifactSpec] {
        &self.physical_artifact_specs
    }
}

impl PublishedNativeReplayEvidence557 for PublishedNativeTail381 {
    fn receipt(&self, target: RevisionId) -> Option<&std::sync::Arc<DurableRevisionEffectRecord>> {
        self.receipts.get(&target)
    }
    fn physical_artifact_specs(&self) -> &[DurablePhysicalArtifactSpec] {
        &self.metadata.physical_artifacts
    }
}

impl PublishedNativeTail381 {
    /// Reads the actual manifest-bound checkpoint bytes while holding the
    /// published generation lock. This is not a CPH1 issuer or a signature.
    pub fn original_checkpoint_frame797(&self) -> Result<Vec<u8>, DurabilityError> {
        let original = super::checkpoint_storage::read_original_checkpoint_frame797(
            &self.directory,
            self.manifest,
            &self.registry,
        )?;
        if read_current_manifest(&self.directory)? != self.manifest {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "publisher checkpoint generation changed during original frame audit",
            });
        }
        Ok(original)
    }
    pub fn causal_output_checkpoint416(&self) -> Option<&crate::DurableCausalCheckpoint416> {
        self.metadata.causal_checkpoint416.as_ref()
    }
    pub fn scan(&self) -> &RecoveryScan {
        &self.scan
    }
    pub fn registry(&self) -> &SemanticRegistry {
        &self.registry
    }
    pub fn materializations(&self) -> &[DurableMaterializationSpec] {
        &self.materializations
    }
    /// Persisted relation layout contract independently decoded from metadata.
    /// Native full replacement uses it to verify the physical WAL image.
    pub fn physical_artifact_specs(&self) -> &[DurablePhysicalArtifactSpec] {
        &self.metadata.physical_artifacts
    }
    /// Immutable checkpoint-epoch observable cores, independently decoded
    /// from the same published metadata admitted with this WAL generation.
    pub fn artifact_cores(&self) -> &[DurableArtifactCore] {
        &self.metadata.artifact_cores
    }
    pub fn receipt(
        &self,
        target: RevisionId,
    ) -> Option<&std::sync::Arc<DurableRevisionEffectRecord>> {
        self.receipts.get(&target)
    }

    /// Consume the same certified manifest/directory lock that admitted the
    /// native causal WAL. No full Revision is decoded or synthesized. The
    /// checkpoint physical source is independently checked against logical
    /// checkpoint bytes before it may own a writable WAL handle.
    pub fn into_writable_store382(
        self,
        semantic: kernel_revision::RowlessRevisionCandidate,
        source: std::sync::Arc<dyn super::SourceIssuedCheckpointRows>,
    ) -> Result<DurableRevisionStore, DurabilityError> {
        if semantic.id() != self.manifest.base_revision {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "native writable semantic base mismatch",
            });
        }
        if semantic.semantic_context() != source.semantic_context() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "native writable context mismatch",
            });
        }
        if source.source_revision() != self.manifest.base_revision {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "native writable physical base mismatch",
            });
        }
        // The scan may include a committed, fsynced tail past the published
        // manifest watermark; canonical open admits that tail independently.
        if self.scan.base_revision() != self.manifest.base_revision {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "native writable WAL base mismatch",
            });
        }
        if read_current_manifest(&self.directory)? != self.manifest {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "native writable checkpoint/head admission mismatch",
            });
        }
        let issued = super::checkpoint_storage::read_checkpoint_generation_source_native(
            &self.directory,
            self.manifest,
            source.as_ref(),
        )?;
        if issued.revision != semantic.id()
            || issued.semantic_context != *semantic.semantic_context()
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "native writable semantic checkpoint mismatch",
            });
        }
        // The source-native scanner verified every checkpoint Carrier handle,
        // birth epoch and Γ coordinate. Do not retain a second O(N) origin
        // catalog in DurableRevisionStore: the runtime owns the sparse birth
        // calculus and the immutable B1 owns the occurrence handles.
        drop(issued);
        let binding = self.metadata.checkpoint_realization;
        let frontier = self
            .metadata
            .revision_effect_frontiers
            .get(&self.manifest.base_revision)
            .cloned()
            .unwrap_or_default();
        let mut canonical = recover_canonical_state_with_authority382(
            self.metadata,
            super::CheckpointAuthority::Rowless {
                semantic,
                physical: source,
            },
            &self.scan,
            self.manifest.generation,
        )?;
        let replication =
            ReplicationAuthorityJournal::open_or_create(self.directory.join("replication.cfre"))?;
        validate_replicated_authority(&mut canonical, &replication, &self.scan)?;
        let prepared =
            super::prepared_lifecycle::PreparedTransactionLedger::from_recovery_scan(&self.scan);
        let seeds = if self.manifest.prepared_capsule_crc32c == 0 {
            PreparedCutCapsule::default()
        } else {
            read_prepared_cut_capsule_file(
                &prepared_capsule_path(&self.directory, self.manifest.generation),
                self.manifest.prepared_capsule_crc32c,
            )?
        };
        if !seeds.scan_seeds().is_empty() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "native writable checkpoint cannot rebase legacy PREPARE capsule",
            });
        }
        let path =
            super::generation_layout::native_causal_path(&self.directory, self.manifest.generation);
        let wal = match self.local_torn_tail1041 {
            Some((next_lsn, root)) => NativeCausalAppendJournal::open_local_verified_tail1041(
                &path, &frontier, next_lsn, root,
            )?,
            None => NativeCausalAppendJournal::open_with_frontier(&path, &frontier)?,
        };
        let writable_scan = wal.state().recovery_scan();
        if writable_scan.durable_revision() != self.scan.durable_revision()
            || writable_scan.committed() != self.scan.committed()
            || read_current_manifest(&self.directory)? != self.manifest
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "native writable WAL differs from certified read-only causal tail",
            });
        }
        let mut store = canonical.into_store(
            super::backend::DurabilityBackend::directory(
                self.directory,
                self._directory_lock,
                self.published_metadata,
            ),
            self.manifest.generation,
            wal.into(),
            replication,
        );
        store.checkpoint_realization = binding
            .map(|binding| {
                if binding.revision != store.checkpoint.id() {
                    return Err(DurabilityError::Protocol {
                        offset: 0,
                        reason: "native writable factorized realization epoch mismatch",
                    });
                }
                read_published_factorized_realization(
                    store.backend.directory_root()?,
                    self.manifest.generation,
                    binding,
                )
            })
            .transpose()?;
        store.prepared_transactions = prepared;
        store.verify_carrier_history_pins_h0018()?;
        Ok(store)
    }
}

impl DurableRevisionStore {
    /// Opens the checkpoint-only physical/bootstrap authority without ever
    /// decoding `Revision.state.model.relations`. WAL and history still require
    /// their own admission before this candidate can become a Serving root.
    /// A directory without a persisted physical checkpoint is unsupported,
    /// rather than silently routed through the legacy full decoder.
    /// Read the published WAL and certify its causal effects *without* decoding
    /// Revision.state.model.relations. This shares WAL framing and causal-ledger
    /// validation with the canonical full recovery; the returned scan cannot
    /// itself publish a Serving root or assume ownership of the directory.
    pub fn read_published_native_tail381(
        path: impl AsRef<Path>,
    ) -> Result<PublishedNativeTail381, DurabilityError> {
        Self::read_published_native_tail_inner1041(path.as_ref(), false)
    }

    /// Local writable bootstrap under the directory exclusion lock. A torn
    /// final record beyond the manifest floor is never a committed effect.
    /// Strict inspection/export and custodian admission use the original reader.
    pub fn read_published_native_tail_for_local_open1041(
        path: impl AsRef<Path>,
    ) -> Result<PublishedNativeTail381, DurabilityError> {
        Self::read_published_native_tail_inner1041(path.as_ref(), true)
    }

    fn read_published_native_tail_inner1041(
        path: &Path,
        allow_local_torn_tail: bool,
    ) -> Result<PublishedNativeTail381, DurabilityError> {
        let directory = path;
        let directory_lock = lock_directory(directory)?;
        if allow_local_torn_tail {
            Self::require_unmanaged_plan_open1022(directory)?;
        }
        let manifest = read_current_manifest(directory)?;
        let (metadata, published_metadata) =
            read_published_metadata_owned1035(directory, manifest)?;
        if metadata.external_freshness.is_some() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "native WAL requires freshness-aware authority",
            });
        }
        let registry = rebuild_semantic_registry(&metadata)?;
        let prepared = if manifest.prepared_capsule_crc32c == 0 {
            PreparedCutCapsule::default()
        } else {
            read_prepared_cut_capsule_file(
                &prepared_capsule_path(directory, manifest.generation),
                manifest.prepared_capsule_crc32c,
            )?
        };
        let frontier = metadata
            .revision_effect_frontiers
            .get(&manifest.base_revision)
            .cloned()
            .unwrap_or_default();
        let journal_path =
            super::generation_layout::native_causal_path(directory, manifest.generation);
        let seeds = prepared.scan_seeds();
        let (native, torn) = if allow_local_torn_tail {
            NativeCausalAppendJournal::read_local_active_tail1041(&journal_path, &frontier, &seeds)?
        } else {
            (
                NativeCausalAppendJournal::read_with_cut_seeds(&journal_path, &frontier, &seeds)?,
                false,
            )
        };
        let local_torn_tail1041 = torn.then_some((native.next_lsn, native.root));
        if native.generation != manifest.generation
            || native.base_revision != manifest.base_revision
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "native published tail generation identity disagrees with manifest",
            });
        }
        let scan = native.recovery_scan();
        if scan.next_lsn() <= manifest.published_tail_lsn {
            return Err(DurabilityError::Corruption {
                offset: scan.last_good_offset(),
                reason: "native WAL shorter than published manifest certificate",
            });
        }
        let certified = scan
            .committed()
            .iter()
            .take_while(|committed| committed.commit_lsn <= manifest.published_tail_lsn)
            .last()
            .map_or(manifest.base_revision, |committed| {
                committed.descriptor.target_revision
            });
        if certified != manifest.published_head || scan.base_revision() != manifest.base_revision {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "native WAL head does not match published generation",
            });
        }
        // A ledger without causal coverage cannot provide independent receipt
        // authority for nonempty WAL tails. Reject rather than synthesizing IDs.
        if !scan.committed().is_empty() && metadata.causal_coverage_root.is_none() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "native WAL lacks an independent causal coverage root",
            });
        }
        let retained_metadata = metadata.clone();
        let (floor, effects, frontiers) = causal_ledger::recover_revision_effect_state(
            metadata.causal_coverage_root,
            metadata.revision_effects,
            metadata.revision_effect_frontiers,
            &scan,
        )?;
        causal_ledger::validate_revision_effect_state(floor, &effects, &frontiers)?;
        let mut receipts = BTreeMap::new();
        for committed in scan.committed() {
            let descriptor = &committed.descriptor;
            let id = descriptor
                .revision_effect_id
                .unwrap_or(RevisionEffectId(descriptor.transaction_id.raw()));
            let receipt = effects.get(&id).ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "native WAL causal receipt is absent",
            })?;
            if receipt.source_revision != descriptor.source_revision
                || receipt.target_revision != descriptor.target_revision
                || receipt.transaction_id != descriptor.transaction_id
                || receipt.transaction_epoch != descriptor.idempotency_epoch
                || receipt.intent != descriptor.intent
                || !descriptor
                    .change
                    .matches_causal_projection1069(&receipt.change)
                || receipts
                    .insert(descriptor.target_revision, std::sync::Arc::clone(receipt))
                    .is_some()
            {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "native WAL causal receipt does not bind the descriptor",
                });
            }
        }
        if read_current_manifest(directory)? != manifest {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "native WAL manifest changed during verification",
            });
        }
        Ok(PublishedNativeTail381 {
            _directory_lock: directory_lock,
            directory: directory.to_path_buf(),
            manifest,
            materializations: retained_metadata.materializations.clone(),
            metadata: retained_metadata,
            published_metadata,
            local_torn_tail1041,
            scan,
            registry,
            receipts,
        })
    }

    pub fn read_published_checkpoint_bootstrap378(
        path: impl AsRef<Path>,
    ) -> Result<PublishedCheckpointBootstrap378, DurabilityError> {
        let directory = path.as_ref();
        let manifest = read_current_manifest(directory)?;
        let metadata = read_published_metadata(directory, manifest)?;
        if metadata.external_freshness.is_some() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "externally anchored checkpoint requires freshness-aware bootstrap",
            });
        }
        let registry = rebuild_semantic_registry(&metadata)?;
        let physical = metadata
            .physical_checkpoint
            .ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "native bootstrap requires committed physical checkpoint bytes",
            })?;
        if physical.revision != manifest.base_revision || physical.validate().is_err() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "physical checkpoint is not bound to published base epoch",
            });
        }
        let proposal = super::checkpoint_storage::read_checkpoint_generation_bootstrap378(
            directory, manifest,
        )?;
        if proposal.revision() != manifest.base_revision
            || physical.schema_revision != proposal.semantic_context().schema.revision
            || read_current_manifest(directory)? != manifest
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "native checkpoint proposal or generation binding mismatch",
            });
        }
        if let Some(proof) = &metadata.replay_cut_h0001 {
            proof
                .verify_checkpoint(
                    proposal.revision(),
                    proposal.semantic_context().revision(),
                    manifest.generation,
                )
                .map_err(|reason| DurabilityError::Protocol { offset: 0, reason })?;
        }
        Ok(PublishedCheckpointBootstrap378 {
            causal_checkpoint416: metadata.causal_checkpoint416,
            manifest,
            proposal,
            physical,
            recipes: metadata.physical_artifacts,
            registry,
            materializations: metadata.materializations,
        })
    }
}

fn discontinuous_history1028() -> DurabilityError {
    DurabilityError::Protocol {
        offset: 0,
        reason: "pre-migration source archive cannot form one exact causal chain",
    }
}

/// The same ordered causal composition is used for archive coalescing and
/// historical inverse. It owns only the descriptors/retry ledger, not the
/// intermediate model states, and assigns virtual LSNs once at the boundary.
pub(super) struct HistoricalCausalChain1028 {
    base: RevisionId,
    head: RevisionId,
    committed: Vec<crate::runtime::CommittedRevision>,
    transactions: BTreeMap<DurableTransactionKey, DurableCommittedTransaction>,
}

impl HistoricalCausalChain1028 {
    pub(super) fn start(base: RevisionId, first: RecoveryScan) -> Result<Self, DurabilityError> {
        let mut result = Self {
            base,
            head: base,
            committed: Vec::new(),
            transactions: BTreeMap::new(),
        };
        result.append(base, first)?;
        Ok(result)
    }

    pub(super) fn append(
        &mut self,
        base: RevisionId,
        scan: RecoveryScan,
    ) -> Result<(), DurabilityError> {
        if base != self.head
            || scan.base_revision() != self.head
            || !scan.unresolved_prepares().is_empty()
            || !scan.replication_authority_frames().is_empty()
        {
            return Err(discontinuous_history1028());
        }
        let mut last = self.head;
        for entry in scan.committed() {
            if entry.descriptor.source_revision != last || entry.descriptor.target_revision <= last
            {
                return Err(discontinuous_history1028());
            }
            last = entry.descriptor.target_revision;
        }
        if last != scan.durable_revision() {
            return Err(discontinuous_history1028());
        }
        for (key, value) in scan.committed_transactions() {
            if self
                .transactions
                .get(key)
                .is_some_and(|prior| prior != value)
            {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "pre-migration CPH1 retry authority conflicts",
                });
            }
        }
        let (mut committed, transactions) = scan.into_causal_records1028();
        self.committed.append(&mut committed);
        self.transactions.extend(transactions);
        self.head = last;
        Ok(())
    }

    pub(super) fn finish(mut self) -> Result<RecoveryScan, DurabilityError> {
        let overflow = || DurabilityError::Protocol {
            offset: 0,
            reason: "virtual WAL LSN overflow",
        };
        let next_lsn = u64::try_from(self.committed.len())
            .ok()
            .and_then(|n| n.checked_mul(2))
            .and_then(|n| n.checked_add(1))
            .ok_or_else(overflow)?;
        for (index, entry) in self.committed.iter_mut().enumerate() {
            let ordinal = u64::try_from(index).map_err(|_| overflow())?;
            entry.prepare_lsn = ordinal
                .checked_mul(2)
                .and_then(|n| n.checked_add(1))
                .ok_or_else(overflow)?;
            entry.commit_lsn = entry.prepare_lsn.checked_add(1).ok_or_else(overflow)?;
        }
        Ok(RecoveryScan::recovered(
            self.base,
            self.committed,
            0,
            next_lsn,
            crate::runtime::TailStatus::Clean,
            crate::runtime::RecoveredAuthorityState {
                committed_transactions: self.transactions,
                unresolved_prepares: Vec::new(),
                replication_authority_frames: Vec::new(),
            },
        ))
    }
}

pub(super) fn merge_causal_source_chain688(
    early: HistoricalEpochMaterial,
    tail: impl Iterator<Item = Result<(u64, RevisionId, RecoveryScan), DurabilityError>>,
    generation: u64,
    checkpoint: &Revision,
    scan: &RecoveryScan,
) -> Result<HistoricalEpochMaterial, DurabilityError> {
    if early.checkpoint.id() >= checkpoint.id() {
        return Err(discontinuous_history1028());
    }
    let mut chain = HistoricalCausalChain1028::start(early.checkpoint.id(), early.recovery_scan)?;
    let mut last_generation = early.generation;
    for part in tail {
        let (part_generation, base, part_scan) = part?;
        if part_generation <= last_generation {
            return Err(discontinuous_history1028());
        }
        chain.append(base, part_scan)?;
        last_generation = part_generation;
    }
    chain.append(checkpoint.id(), scan.clone())?;
    Ok(HistoricalEpochMaterial::portable(
        generation,
        early.checkpoint,
        chain.finish()?,
        early.semantic_registry,
        early.metadata,
    ))
}

pub(super) fn merge_early_causal_source687(
    early: HistoricalEpochMaterial,
    generation: u64,
    checkpoint: &Revision,
    scan: &RecoveryScan,
) -> Result<HistoricalEpochMaterial, DurabilityError> {
    merge_causal_source_chain688(early, std::iter::empty(), generation, checkpoint, scan)
}
