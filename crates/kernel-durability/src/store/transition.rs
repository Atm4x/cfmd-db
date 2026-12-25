use std::collections::BTreeSet;

use kernel_semantics::SemanticRegistry;
use kernel_types::{RevisionId, SchemaRevisionId};

use super::DurableRevisionStore;
use super::causal_ledger::allocate_local_revision_effect_id;
use super::commit_authority::PreparedCommitAuthority;
use super::prepare_validation::{
    validate_bound_prepare_intent, validate_data_prepare_intent1237,
    validate_migration_semantics_target1366,
};
use crate::descriptor::DurableRevisionDescriptor;
use crate::domain::DurableTransactionKey;
use crate::native_causal_journal::{
    NativeGroupSealer1238, NativeMigrationCut1091, StagedNativeGroup1238,
};
use crate::runtime::{
    DurabilityError, DurableCommitReceipt, DurablePrepareToken, RevisionDurability,
};

fn rnd135_diag(stage: &'static str, start: std::time::Instant) {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *ENABLED.get_or_init(|| std::env::var_os("CFMD_RND135_DIAG").is_some()) {
        eprintln!(
            "CFMD_RND135|layer=durability|stage={stage}|us={:.3}",
            start.elapsed().as_secs_f64() * 1e6,
        );
    }
}

/// Detached read-only prepared owner. Its Arc also keeps a retired private
/// image from being destroyed at WAL authority release.
pub struct RecoveredMigrationPin1356 {
    key: DurableTransactionKey,
    token: DurablePrepareToken,
    descriptor: std::sync::Arc<DurableRevisionDescriptor>,
}

pub struct VerifiedRecoveredMigration1356(RecoveredMigrationPin1356);

fn recovered_migration_mismatch1356() -> DurabilityError {
    DurabilityError::Protocol {
        offset: 0,
        reason: "recovered PREPARE does not belong to selected native migration",
    }
}

impl RecoveredMigrationPin1356 {
    pub fn certify(
        self,
        program: &kernel_transport::SchemaMigrationProgram,
        complement: &crate::DurableMigrationComplement,
    ) -> Result<VerifiedRecoveredMigration1356, DurabilityError> {
        let d = &self.descriptor;
        let requested = crate::DurableClientIntentView::SchemaMigration {
            program,
            migration_complement: Some(complement),
        };
        if d.source_revision.raw().checked_add(1) != Some(d.target_revision.raw())
            || d.atomic_group1213.is_some()
            || d.remote_adoption566.is_some()
            || !matches!(d.change, crate::DurableRevisionChange::SchemaMigration)
            || crate::DurableClientIntentView::from(&d.intent) != requested
            || !d.physical_transition.as_ref().is_some_and(|image| {
                !image.incremental
                    && image.source_revision == d.source_revision
                    && image.target_revision == d.target_revision
                    && image.target_schema_revision == program.target().schema.revision
            })
        {
            return Err(recovered_migration_mismatch1356());
        }
        Ok(VerifiedRecoveredMigration1356(self))
    }
}

pub(super) enum DurableGroupCommitExecution {
    Rejected(DurabilityError),
    RecoveryRequired(DurabilityError),
    Committed(Vec<DurableCommitReceipt>),
    CommittedFreshnessUnconfirmed {
        receipts: Vec<DurableCommitReceipt>,
        error: DurabilityError,
    },
}

impl DurableGroupCommitExecution {
    fn into_public_result(self) -> Result<Vec<DurableCommitReceipt>, DurabilityError> {
        match self {
            Self::Committed(receipts) => Ok(receipts),
            Self::Rejected(error)
            | Self::RecoveryRequired(error)
            | Self::CommittedFreshnessUnconfirmed { error, .. } => Err(error),
        }
    }
}

/// A published branch is not sufficient by itself: this witness binds the
/// exact remote payload and its unique causal target to the linear PREPARE.
pub(super) fn verify_published_remote_adoption567(
    replication: &crate::replication::authority::ReplicationAuthorityJournal,
    descriptor: &DurableRevisionDescriptor,
    adoption: crate::DurableRemoteAdoption566,
) -> Result<(), DurabilityError> {
    let envelope = replication
        .effect_envelope1044(adoption.remote_effect)
        .ok_or(DurabilityError::Protocol {
            offset: 0,
            reason: "remote adoption PREPARE has no durable replicated effect",
        })?;
    if envelope.branch != adoption.branch
        || replication.effect_stage(adoption.remote_effect)
            != Some(crate::replication::ReplicationEffectStage::Published)
        || envelope.effect.source_revision != descriptor.source_revision
        || envelope.effect.target_revision != descriptor.target_revision
        || envelope.effect.intent != descriptor.intent
        || envelope.effect.change.canonical_causal_projection()
            != descriptor.change.canonical_causal_projection()
        || !replication
            .revision_frontier(descriptor.target_revision)
            .is_some_and(|frontier| {
                frontier.len() == 1 && frontier.contains(&adoption.remote_effect)
            })
    {
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: "remote adoption PREPARE differs from published exact replicated effect",
        });
    }
    Ok(())
}

fn validate_prepare_identity(
    store: &DurableRevisionStore,
    descriptor: &DurableRevisionDescriptor,
    expected_source: RevisionId,
) -> Result<(), DurabilityError> {
    validate_prepare_identity1152(store, descriptor, expected_source, None)
}

fn validate_prepare_identity1152(
    store: &DurableRevisionStore,
    descriptor: &DurableRevisionDescriptor,
    expected_source: RevisionId,
    recovered_retry: Option<DurableTransactionKey>,
) -> Result<(), DurabilityError> {
    if descriptor.atomic_group1213.is_some() {
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: "atomic group identity belongs to group issuer",
        });
    }
    validate_prepare_cut1237(store, descriptor, expected_source, recovered_retry)
}

fn validate_prepare_cut1237(
    store: &DurableRevisionStore,
    descriptor: &DurableRevisionDescriptor,
    expected_source: RevisionId,
    recovered_retry: Option<DurableTransactionKey>,
) -> Result<(), DurabilityError> {
    if store.poisoned {
        return Err(DurabilityError::Poisoned);
    }
    let key = DurableTransactionKey::new(descriptor.idempotency_epoch, descriptor.transaction_id);
    if descriptor.idempotency_epoch < store.minimum_retry_epoch {
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: "transaction retry epoch has expired",
        });
    }
    if descriptor.idempotency_epoch != store.current_idempotency_epoch {
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: "transaction retry epoch does not match durable store epoch",
        });
    }
    if store.retired_retry_keys744.contains(&key) {
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: "transaction retry identity has been retired",
        });
    }
    if let Some(existing_intent) = store.committed_transactions.get(&key) {
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: if existing_intent.same_client_intent(&descriptor.intent) {
                "transaction is already committed"
            } else {
                "transaction retry key already committed to another exact intent"
            },
        });
    }
    if recovered_retry != Some(key)
        && store
            .prepared_transactions
            .descriptor_by_retry_key(key)
            .is_some()
    {
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: "transaction retry key already belongs to prepared descriptor",
        });
    }
    if store
        .prepared_transactions
        .descriptor_by_target_revision(descriptor.target_revision)
        .is_some_and(|existing| {
            recovered_retry
                != Some(DurableTransactionKey::new(
                    existing.idempotency_epoch,
                    existing.transaction_id,
                ))
        })
    {
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: "target revision already belongs to prepared descriptor",
        });
    }
    if descriptor.source_revision != expected_source {
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: "prepare source revision does not match durable store head",
        });
    }
    if let Some(adoption) = descriptor.remote_adoption566 {
        verify_published_remote_adoption567(&store.replication, descriptor, adoption)?;
    }
    if store
        .revision_effect_frontiers
        .contains_key(&descriptor.target_revision)
    {
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: "local target revision already belongs to local causal authority",
        });
    }
    if let Some(remote_frontier) = store
        .replication
        .revision_frontier(descriptor.target_revision)
    {
        let certified = descriptor.remote_adoption566.is_some_and(|adoption| {
            remote_frontier.len() == 1 && remote_frontier.contains(&adoption.remote_effect)
        });
        if !certified {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "local target revision already belongs to replicated causal authority",
            });
        }
    }
    Ok(())
}

fn validate_revision_advancement(
    descriptor: &DurableRevisionDescriptor,
) -> Result<(), DurabilityError> {
    if descriptor.target_revision <= descriptor.source_revision {
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: "prepare target revision must strictly advance durable source",
        });
    }
    Ok(())
}

fn bind_prepare_descriptor_at(
    store: &DurableRevisionStore,
    descriptor: &DurableRevisionDescriptor,
    expected_source: RevisionId,
    next_effect_id: &mut u128,
) -> Result<DurableRevisionDescriptor, DurabilityError> {
    bind_owned_prepare_descriptor_at(store, descriptor.clone(), expected_source, next_effect_id)
}

fn bind_owned_prepare_descriptor_at(
    store: &DurableRevisionStore,
    mut descriptor: DurableRevisionDescriptor,
    expected_source: RevisionId,
    next_effect_id: &mut u128,
) -> Result<DurableRevisionDescriptor, DurabilityError> {
    descriptor.idempotency_epoch = store.current_idempotency_epoch;
    validate_prepare_identity(store, &descriptor, expected_source)?;
    descriptor.revision_effect_id = Some(allocate_local_revision_effect_id(next_effect_id)?);
    Ok(descriptor)
}

fn bind_group_prepare_descriptor(
    store: &DurableRevisionStore,
    registry: &mut SemanticRegistry,
    descriptor: &DurableRevisionDescriptor,
    expected_source: RevisionId,
    expected_migration_source_schema: SchemaRevisionId,
    next_effect_id: &mut u128,
) -> Result<DurableRevisionDescriptor, DurabilityError> {
    let descriptor =
        bind_prepare_descriptor_at(store, descriptor, expected_source, next_effect_id)?;
    validate_bound_prepare_intent(
        store,
        registry,
        &descriptor,
        Some(expected_migration_source_schema),
    )?;
    Ok(descriptor)
}

/// Exact source-bound PREPARE issuer. A stale stage cannot append to another cut or store.
#[derive(Clone)]
struct MigrationPrepareCut1091 {
    owner: std::sync::Weak<()>,
    source: RevisionId,
    generation: u64,
    epoch: crate::domain::IdempotencyEpoch,
    next: u128,
    effect: kernel_change::RevisionEffectId,
    next_after: u128,
    native: crate::native_causal_journal::NativeMigrationCut1091,
}

/// Same authoritative persistent causal roots. The candidate can validate
/// full descriptor/prerequisite equality outside the writer turn; publication
/// may not substitute a different root even at the same semantic head.
#[derive(Debug, Clone)]
pub(super) struct MigrationCausalPin1299 {
    effects: super::CausalEffectsH0007,
    frontiers: super::CausalFrontiersH0007,
    committed: super::RetryTransactionsH0008,
    anchors: super::HistoricalAnchors1317,
    complements: super::HistoricalComplements1318,
    complement_index: super::migration_history::MigrationComplementIndex,
    base_schema: kernel_types::SchemaRevisionId,
}
impl PartialEq for MigrationCausalPin1299 {
    fn eq(&self, other: &Self) -> bool {
        self.effects.shares_root_with(&other.effects)
            && self.frontiers.shares_root_with(&other.frontiers)
            && self.committed.shares_root_with(&other.committed)
            && self.anchors.shares_root_with(&other.anchors)
            && self.complements.shares_storage_with(&other.complements)
            && self
                .complement_index
                .shares_root_with(&other.complement_index)
            && self.base_schema == other.base_schema
    }
}
impl Eq for MigrationCausalPin1299 {}
impl MigrationCausalPin1299 {
    fn matches(&self, store: &DurableRevisionStore) -> bool {
        self.effects.shares_root_with(&store.revision_effects)
            && self
                .frontiers
                .shares_root_with(&store.revision_effect_frontiers)
            && self
                .committed
                .shares_root_with(&store.committed_transactions)
            && self
                .anchors
                .shares_root_with(&store.historical_epoch_anchors)
            && self
                .complements
                .shares_storage_with(&store.migration_complements)
            && self
                .complement_index
                .shares_root_with(&store.migration_complement_index)
            && self.base_schema == store.checkpoint.semantic_revision().schema
    }
}
#[derive(Debug, Clone)]
pub(super) struct MigrationStagedCausal1477 {
    predecessor: MigrationCausalPin1299,
    pub(super) effects: super::CausalEffectsH0007,
    pub(super) frontiers: super::CausalFrontiersH0007,
    pub(super) committed: super::RetryTransactionsH0008,
    pub(super) anchors: super::HistoricalAnchors1317,
    pub(super) complements: super::HistoricalComplements1318,
    pub(super) complement_index: super::migration_history::MigrationComplementIndex,
}
impl PartialEq for MigrationStagedCausal1477 {
    fn eq(&self, other: &Self) -> bool {
        self.predecessor == other.predecessor
            && self.effects.shares_root_with(&other.effects)
            && self.frontiers.shares_root_with(&other.frontiers)
            && self.committed.shares_root_with(&other.committed)
            && self.anchors.shares_root_with(&other.anchors)
            && self.complements.shares_storage_with(&other.complements)
            && self
                .complement_index
                .shares_root_with(&other.complement_index)
    }
}
impl Eq for MigrationStagedCausal1477 {}
impl MigrationStagedCausal1477 {
    fn matches(&self, store: &DurableRevisionStore) -> bool {
        self.predecessor.matches(store)
    }
}
pub struct MigrationPrepareBinding1090 {
    cut: MigrationPrepareCut1091,
    sealer: Option<crate::native_causal_journal::NativeMigrationSealer1091>,
    registry1269: SemanticRegistry,
    prerequisites: Option<
        kernel_persistent::OrdMapEntryPin1266<
            RevisionId,
            BTreeSet<kernel_change::RevisionEffectId>,
        >,
    >,
    causal1299: Option<MigrationCausalPin1299>,
}

pub struct EncodedMigrationPrepare1092 {
    binding: MigrationPrepareCut1091,
    native: crate::native_causal_journal::StagedNativeMigration1090,
    receipt: std::sync::Arc<crate::domain::DurableRevisionEffectRecord>,
    semantic_registry1269: StagedMigrationSemantics1269,
    causal1299: MigrationStagedCausal1477,
}

pub struct ReservedMigrationPrepare1092 {
    binding: MigrationPrepareCut1091,
    native: crate::native_causal_journal::ReservedNativeMigration1092,
    receipt: std::sync::Arc<crate::domain::DurableRevisionEffectRecord>,
    semantic_registry1269: StagedMigrationSemantics1269,
    causal1299: MigrationStagedCausal1477,
}

pub struct StagedMigrationPrepare1090 {
    binding: MigrationPrepareCut1091,
    native: crate::native_causal_journal::SyncedNativeMigration1092,
    receipt: std::sync::Arc<crate::domain::DurableRevisionEffectRecord>,
    semantic_registry1269: StagedMigrationSemantics1269,
    causal1299: MigrationStagedCausal1477,
}

struct StagedMigrationSemantics1269 {
    epoch: kernel_semantics::RegistryValidationEpoch,
    validated_registry: SemanticRegistry,
}
/// Only a synchronized exact stage can yield this internal reuse witness.
/// Scalar target/source/retention guards still run for every new descriptor.
pub struct PinnedMigrationTargetSemantics1366 {
    epoch: kernel_semantics::RegistryValidationEpoch,
    validated_registry: SemanticRegistry,
    program: kernel_transport::SchemaMigrationProgram,
    semantic_modules: std::sync::Arc<Vec<kernel_semantics::BuiltinSemanticModuleSpec>>,
}
impl PinnedMigrationTargetSemantics1366 {
    fn match_context(
        &self,
        registry: &SemanticRegistry,
        program: &kernel_transport::SchemaMigrationProgram,
        modules: &std::sync::Arc<Vec<kernel_semantics::BuiltinSemanticModuleSpec>>,
    ) -> Option<SemanticRegistry> {
        if !registry.shares_validation_epoch(&self.epoch) {
            return None;
        }
        (std::ptr::eq(self.program.target(), program.target())
            && std::sync::Arc::ptr_eq(&self.semantic_modules, modules))
        .then(|| self.validated_registry.clone())
    }
    fn require_closed_context1691(
        &self,
        registry: &SemanticRegistry,
        program: &kernel_transport::SchemaMigrationProgram,
        modules: &std::sync::Arc<Vec<kernel_semantics::BuiltinSemanticModuleSpec>>,
    ) -> Result<SemanticRegistry, DurabilityError> {
        self.match_context(registry, program, modules)
            .ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "closed migration must retain the exact validated target semantic owner",
            })
    }
}

impl ReservedMigrationPrepare1092 {
    pub fn finish(self) -> Result<StagedMigrationPrepare1090, DurabilityError> {
        Ok(StagedMigrationPrepare1090 {
            binding: self.binding,
            native: self.native.finish()?,
            receipt: self.receipt,
            semantic_registry1269: self.semantic_registry1269,
            causal1299: self.causal1299,
        })
    }
}

impl StagedMigrationPrepare1090 {
    #[cfg(test)]
    pub(super) fn test_pin_preformed_causal1478(&self) -> MigrationStagedCausal1477 {
        self.causal1299.clone()
    }
    /// Pin the exact immutable staged projection; it is not a PREPARE
    /// token or a committed receipt. Publication must match its owner.
    pub fn pin_staged_causal_projection1281(
        &self,
    ) -> std::sync::Arc<crate::domain::DurableRevisionEffectRecord> {
        std::sync::Arc::clone(&self.receipt)
    }

    /// Retain the old causal pages across publication so their last drop can
    /// be sequenced after the writer turn. Carries no publication ability.
    pub fn pin_retired_causal_roots1306(&self) -> impl Sized + use<> {
        self.causal1299.predecessor.clone()
    }

    /// Read-only pin of the same original prepared owner. The caller uses
    /// this solely to postpone its last destruction on publish/error paths.
    pub fn pin_native_descriptor_for_retirement1373(&self) -> impl Sized + use<> {
        self.native.descriptor().clone()
    }

    pub fn pin_target_semantics1366(&self) -> PinnedMigrationTargetSemantics1366 {
        let crate::DurableTransactionIntent::SchemaMigration {
            program,
            semantic_modules,
            ..
        } = &self.native.descriptor().intent
        else {
            unreachable!("synchronized migration intent");
        };
        PinnedMigrationTargetSemantics1366 {
            epoch: self.semantic_registry1269.epoch.clone(),
            validated_registry: self.semantic_registry1269.validated_registry.clone(),
            program: program.clone(),
            semantic_modules: std::sync::Arc::clone(semantic_modules),
        }
    }

    pub fn take_reuse1093(&mut self) -> Option<crate::MigrationExtentReuse1093> {
        self.native.take_reuse1093()
    }
}

impl MigrationPrepareBinding1090 {
    pub fn stage(
        &mut self,
        descriptor: DurableRevisionDescriptor,
    ) -> Result<EncodedMigrationPrepare1092, DurabilityError> {
        self.stage_graph1093(descriptor, None, false, false)
    }
    pub fn stage_graph1093(
        &mut self,
        descriptor: DurableRevisionDescriptor,
        prior: Option<&crate::MigrationExtentReuse1093>,
        online: bool,
        residual: bool,
    ) -> Result<EncodedMigrationPrepare1092, DurabilityError> {
        self.stage_graph_with_semantic_pin1366(descriptor, prior, online, residual, None)
    }
    pub fn stage_graph_with_semantic_pin1366(
        &mut self,
        descriptor: DurableRevisionDescriptor,
        prior: Option<&crate::MigrationExtentReuse1093>,
        online: bool,
        residual: bool,
        semantics: Option<&PinnedMigrationTargetSemantics1366>,
    ) -> Result<EncodedMigrationPrepare1092, DurabilityError> {
        self.stage_graph_pin_policy1691(descriptor, prior, online, residual, semantics, false)
    }
    /// Closed holder may never enter the unrelated structural context
    /// verifier. The immutable pin was certified on the optimistic stage.
    pub fn stage_graph_closed_with_pin1691(
        &mut self,
        descriptor: DurableRevisionDescriptor,
        prior: Option<&crate::MigrationExtentReuse1093>,
        pin: Option<&PinnedMigrationTargetSemantics1366>,
    ) -> Result<EncodedMigrationPrepare1092, DurabilityError> {
        self.stage_graph_pin_policy1691(descriptor, prior, true, true, pin, true)
    }
    fn stage_graph_pin_policy1691(
        &mut self,
        mut descriptor: DurableRevisionDescriptor,
        prior: Option<&crate::MigrationExtentReuse1093>,
        online: bool,
        residual: bool,
        semantics: Option<&PinnedMigrationTargetSemantics1366>,
        closed: bool,
    ) -> Result<EncodedMigrationPrepare1092, DurabilityError> {
        let sealer = self.sealer.take().ok_or(DurabilityError::Protocol {
            offset: 0,
            reason: "migration PREPARE sealer already consumed",
        })?;
        if descriptor.source_revision != self.cut.source
            || descriptor.remote_adoption566.is_some()
            || !matches!(
                descriptor.intent,
                crate::DurableTransactionIntent::SchemaMigration { .. }
            )
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "staged PREPARE is not a local migration of the bound source",
            });
        }
        descriptor.idempotency_epoch = self.cut.epoch;
        descriptor.revision_effect_id = Some(self.cut.effect);
        validate_revision_advancement(&descriptor)?;
        let semantic_registry1269 = {
            let _phase =
                cfmd_allocator::AllocationPhase::start("migration1269_staged_semantic_validation");
            let mut validated_registry = self.registry1269.clone();
            let closed_proof = if closed {
                let pin = semantics.ok_or(DurabilityError::Protocol {
                    offset: 0,
                    reason: "closed migration requires the synchronized target semantic pin",
                })?;
                let crate::DurableTransactionIntent::SchemaMigration {
                    program,
                    semantic_modules,
                    ..
                } = &descriptor.intent
                else {
                    unreachable!("certified migration descriptor");
                };
                Some(pin.require_closed_context1691(
                    &self.registry1269,
                    program,
                    semantic_modules,
                )?)
            } else {
                None
            };
            validate_migration_semantics_target1366(
                &mut validated_registry,
                &descriptor,
                |registry, program, modules| {
                    let reused = if closed {
                        closed_proof
                    } else {
                        semantics.and_then(|pin| pin.match_context(registry, program, modules))
                    };
                    if std::env::var_os("CFMD_MIGRATION_TIMING1112").is_some() {
                        eprintln!(
                            "CONT1366_MIGRATION_SEMANTICS residual={residual} exact_reuse={}",
                            reused.is_some()
                        );
                    }
                    reused
                },
            )?;
            StagedMigrationSemantics1269 {
                epoch: self.registry1269.validation_epoch(),
                validated_registry,
            }
        };
        let proof = self.prerequisites.take().ok_or(DurabilityError::Protocol {
            offset: 0,
            reason: "migration causal frontier pin already consumed",
        })?;
        let (source, prerequisites) = proof.key_value();
        assert_eq!(
            *source, self.cut.source,
            "sealed frontier entry belongs to bound source"
        );
        if std::env::var_os("CFMD_MIGRATION_TIMING1112").is_some() {
            eprintln!(
                "CONT1112_CAUSAL_PREPARE prerequisites={}",
                prerequisites.len()
            );
        }
        if residual && prerequisites.len() > 4096 {
            return Err(DurabilityError::PayloadTooLarge);
        }
        let receipt = {
            let _phase =
                cfmd_allocator::AllocationPhase::start("migration1091_stage_causal_receipt");
            super::causal_ledger::issue_causal_record1091(&descriptor, prerequisites.clone())?
        };
        drop(proof);
        let causal1299 = self.causal1299.take().ok_or(DurabilityError::Protocol {
            offset: 0,
            reason: "migration causal pin already consumed",
        })?;
        let receipt = {
            let _phase =
                cfmd_allocator::AllocationPhase::start("migration1299_staged_causal_admission");
            let mut overlay = super::causal_ledger::CausalCommitOverlay::new(
                &causal1299.effects,
                &causal1299.frontiers,
            );
            overlay
                .prepare_append_with_receipt(&descriptor, Some(std::sync::Arc::clone(&receipt)))?;
            let admitted = overlay
                .effect(self.cut.effect)
                .ok_or(DurabilityError::Protocol {
                    offset: 0,
                    reason: "staged migration receipt missing from causal overlay",
                })?;
            if !std::sync::Arc::ptr_eq(&admitted, &receipt) {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "staged migration reused an existing causal identity",
                });
            }
            admitted
        };
        let causal1299 = {
            let _phase = cfmd_allocator::AllocationPhase::start(
                "migration1477_preformed_causal_publication",
            );
            let mut effects = causal1299.effects.clone();
            let mut frontiers = causal1299.frontiers.clone();
            super::causal_ledger::publish_prepared_revision_effects(
                &mut effects,
                &mut frontiers,
                vec![std::sync::Arc::clone(&receipt)],
            );
            let mut committed = causal1299.committed.clone();
            let key =
                DurableTransactionKey::new(descriptor.idempotency_epoch, descriptor.transaction_id);
            if let Some(existing) = committed.get(&key) {
                if !existing.same_client_intent(&descriptor.intent) {
                    return Err(DurabilityError::Protocol {
                        offset: 0,
                        reason: "committed transaction id changed exact intent",
                    });
                }
            } else {
                committed = committed
                    .into_insert1085(
                        key,
                        crate::domain::DurableCommittedTransaction::from_effect(
                            std::sync::Arc::clone(&receipt),
                        ),
                    )
                    .0;
            }
            let crate::DurableTransactionIntent::SchemaMigration {
                migration_complement,
                ..
            } = &descriptor.intent
            else {
                unreachable!("verified native schema migration")
            };
            let anchor = crate::domain::HistoricalEpochAnchor {
                effect_id: receipt.id,
                source_revision: descriptor.source_revision,
                source_schema: migration_complement.source_schema,
                generation: self.cut.generation,
            };
            let (anchors, old) = causal1299
                .anchors
                .clone()
                .into_insert1085(anchor.effect_id, anchor);
            if old.is_some_and(|prior| prior != anchor) {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "native migration anchor conflicts with original effect",
                });
            }
            let mut complements = causal1299.complements.clone();
            let mut complement_index = causal1299.complement_index.clone();
            super::migration_history::append_migration_complement(
                &mut complements,
                &mut complement_index,
                causal1299.base_schema,
                migration_complement.clone(),
            )?;
            MigrationStagedCausal1477 {
                predecessor: causal1299,
                effects,
                frontiers,
                committed,
                anchors,
                complements,
                complement_index,
            }
        };
        let native = sealer
            .stage_graph1093(descriptor, prior, online, residual)?
            .with_commit_projection1300(std::sync::Arc::clone(&receipt))?;
        Ok(EncodedMigrationPrepare1092 {
            binding: self.cut.clone(),
            native,
            receipt,
            semantic_registry1269,
            causal1299,
        })
    }
}

pub struct DetachedMigrationExtentSync1583(
    crate::native_causal_journal::NativeMigrationSyncPermit1583,
);
pub struct DetachedMigrationExtentSyncResult1583(
    crate::native_causal_journal::NativeMigrationSyncReceipt1583,
);
impl DetachedMigrationExtentSync1583 {
    pub fn synchronize(self) -> DetachedMigrationExtentSyncResult1583 {
        DetachedMigrationExtentSyncResult1583(self.0.synchronize())
    }
}

impl DurableRevisionStore {
    pub fn pin_migration_prepare1090(
        &mut self,
    ) -> Result<MigrationPrepareBinding1090, DurabilityError> {
        if self.poisoned {
            return Err(DurabilityError::Poisoned);
        }
        let mut next_after = self.next_revision_effect_id;
        let effect = allocate_local_revision_effect_id(&mut next_after)?;
        // A local schema migration has one exact source frontier. The full
        // ledger stays with the original store; only that frontier is pinned.
        let prerequisites = self
            .revision_effect_frontiers
            .pin_entry1266(&self.durable_head)
            .ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "migration source has no durable causal frontier",
            })?;
        let (native, sealer) = self
            .wal
            .native_mut()
            .ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "staged migration requires native durable WAL",
            })?
            .reserve_migration_sealer1091()?;
        Ok(MigrationPrepareBinding1090 {
            cut: MigrationPrepareCut1091 {
                owner: std::sync::Arc::downgrade(&self.causal_history_reservations1089),
                source: self.durable_head,
                generation: self.generation,
                epoch: self.current_idempotency_epoch,
                next: self.next_revision_effect_id,
                effect,
                next_after,
                native,
            },
            sealer: Some(sealer),
            registry1269: self.semantic_registry.clone(),
            prerequisites: Some(prerequisites),
            causal1299: Some(MigrationCausalPin1299 {
                effects: self.revision_effects.clone(),
                frontiers: self.revision_effect_frontiers.clone(),
                committed: self.committed_transactions.clone(),
                anchors: self.historical_epoch_anchors.clone(),
                complements: self.migration_complements.clone(),
                complement_index: self.migration_complement_index.clone(),
                base_schema: self.checkpoint.semantic_revision().schema,
            }),
        })
    }

    fn migration_stage_generation1093(&self, cut: &MigrationPrepareCut1091) -> bool {
        !self.poisoned
            && self.generation == cut.generation
            && self.current_idempotency_epoch == cut.epoch
            && std::ptr::eq(
                cut.owner.as_ptr(),
                std::sync::Arc::as_ptr(&self.causal_history_reservations1089),
            )
    }

    fn migration_cut_matches1091(&self, cut: &MigrationPrepareCut1091) -> bool {
        !self.poisoned
            && std::ptr::eq(
                cut.owner.as_ptr(),
                std::sync::Arc::as_ptr(&self.causal_history_reservations1089),
            )
            && self.durable_head == cut.source
            && self.generation == cut.generation
            && self.current_idempotency_epoch == cut.epoch
            && self.next_revision_effect_id == cut.next
            && self
                .wal
                .native_ref()
                .is_some_and(|wal| wal.migration_cut_matches1091(cut.native))
    }

    pub fn migration_prepare_matches1090(&self, binding: &MigrationPrepareBinding1090) -> bool {
        self.migration_cut_matches1091(&binding.cut)
    }

    pub fn reserve_migration_extent1092(
        &mut self,
        binding: &mut MigrationPrepareBinding1090,
        stage: EncodedMigrationPrepare1092,
    ) -> Result<ReservedMigrationPrepare1092, DurabilityError> {
        let online = stage.native.online1093();
        let matches = |cut: &MigrationPrepareCut1091| {
            if online {
                self.migration_stage_generation1093(cut)
            } else {
                self.migration_cut_matches1091(cut)
            }
        };
        if !matches(&binding.cut)
            || !matches(&stage.binding)
            || binding.cut.source != stage.binding.source
            || binding.cut.effect != stage.binding.effect
            || binding.cut.native != stage.binding.native
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "migration extent source authority changed",
            });
        }
        // Online staging has no publication authority. Its source may have
        // advanced; exact current source admission is mandatory at PREPARE.
        if !online {
            validate_prepare_identity(self, stage.native.descriptor(), self.durable_head)?;
        }
        let _phase = cfmd_allocator::AllocationPhase::start("migration1092_reserve_extent");
        let wal = self
            .wal
            .native_mut()
            .expect("exact native authority checked");
        let result = wal.reserve_migration_extent1092(stage.native);
        self.poisoned |= wal.poisoned1092();
        let native = result?;
        binding.cut.native = native.cut();
        let mut cut = stage.binding;
        cut.native = native.cut();
        Ok(ReservedMigrationPrepare1092 {
            binding: cut,
            native,
            receipt: stage.receipt,
            semantic_registry1269: stage.semantic_registry1269,
            causal1299: stage.causal1299,
        })
    }

    pub fn write_migration_extent_chunk1092(
        &mut self,
        stage: &mut ReservedMigrationPrepare1092,
    ) -> Result<bool, DurabilityError> {
        let valid = if stage.native.online1093() {
            self.migration_stage_generation1093(&stage.binding)
        } else {
            self.migration_cut_matches1091(&stage.binding)
        };
        if !valid {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "migration extent source authority changed",
            });
        }
        let wal = self
            .wal
            .native_mut()
            .expect("exact native authority checked");
        let result = wal.write_migration_extent_chunk1092(&mut stage.native);
        self.poisoned |= wal.poisoned1092();
        result
    }

    pub fn write_migration_extent_detached1583(
        &mut self,
        stage: &mut ReservedMigrationPrepare1092,
    ) -> Result<Option<DetachedMigrationExtentSync1583>, DurabilityError> {
        if !stage.native.online1093() || !self.migration_stage_generation1093(&stage.binding) {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "detached extent write lost original generation",
            });
        }
        let wal = self
            .wal
            .native_mut()
            .expect("exact native authority checked");
        let result = wal.write_migration_extent_bytes1583(&mut stage.native, true);
        self.poisoned |= wal.poisoned1092();
        result.map(|permit| permit.map(DetachedMigrationExtentSync1583))
    }
    pub fn finish_migration_extent_detached1583(
        &mut self,
        stage: &mut ReservedMigrationPrepare1092,
        receipt: DetachedMigrationExtentSyncResult1583,
    ) -> Result<(), DurabilityError> {
        if !self.migration_stage_generation1093(&stage.binding) {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "detached extent sync lost original generation",
            });
        }
        let wal = self
            .wal
            .native_mut()
            .expect("exact native authority checked");
        let result = wal.finish_detached_extent_sync1583(&mut stage.native, receipt.0);
        self.poisoned |= wal.poisoned1092();
        result
    }

    pub fn prepare_staged_migration1090(
        &mut self,
        stage: StagedMigrationPrepare1090,
    ) -> Result<DurablePrepareToken, DurabilityError> {
        if !self.migration_cut_matches1091(&stage.binding) {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "staged migration PREPARE source authority changed",
            });
        }
        let descriptor = std::sync::Arc::clone(stage.native.descriptor());
        validate_prepare_identity(self, &descriptor, self.durable_head)?;
        if !self
            .semantic_registry
            .shares_validation_epoch(&stage.semantic_registry1269.epoch)
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "staged migration semantic registry authority changed",
            });
        }
        if !matches!(
            &descriptor.intent,
            crate::DurableTransactionIntent::SchemaMigration { .. }
        ) {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "staged migration descriptor lost migration intent",
            });
        }
        // The identical complement append was proved against the predecessor
        // roots below. No repeated deep payload equality in the live PREPARE.
        validate_revision_advancement(&descriptor)?;
        if !stage.causal1299.matches(self) {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "staged migration causal root changed",
            });
        }
        let receipt = stage.receipt;
        let token = self
            .wal
            .native_mut()
            .expect("exact native authority checked")
            .prepare_staged_migration1090(stage.native)
            .inspect_err(|_| self.poisoned = true)?;
        self.prepared_transactions
            .publish_prepare_arc1090(token, descriptor);
        self.prepared_transactions
            .install_staged_migration_causal1303(token.prepare_lsn(), receipt, stage.causal1299)
            .inspect_err(|_| self.poisoned = true)?;
        self.next_revision_effect_id = stage.binding.next_after;
        self.semantic_registry = stage.semantic_registry1269.validated_registry;
        Ok(token)
    }
}

impl DurableRevisionStore {
    fn prepare_owned_descriptor(
        &mut self,
        descriptor: DurableRevisionDescriptor,
        durable_prepare: bool,
    ) -> Result<DurablePrepareToken, DurabilityError> {
        self.prepare_owned_descriptor_with_admission1098(descriptor, durable_prepare, None, false)
    }

    pub fn prepare_owned_admitted1098(
        &mut self,
        descriptor: DurableRevisionDescriptor,
        durable_prepare: bool,
        mut admit: impl FnMut(
            &crate::domain::DurableRevisionEffectRecord,
        ) -> Result<(), DurabilityError>,
    ) -> Result<DurablePrepareToken, DurabilityError> {
        self.prepare_owned_descriptor_with_admission1098(
            descriptor,
            durable_prepare,
            Some(&mut admit),
            true,
        )
    }

    /// Only the native publisher invokes this with a freshly source-certified
    /// descriptor. A recovered PREPARE is a tombstone, never a commit token.
    pub fn prepare_native_retry1152(
        &mut self,
        descriptor: DurableRevisionDescriptor,
        durable_prepare: bool,
    ) -> Result<DurablePrepareToken, DurabilityError> {
        self.prepare_owned_descriptor_with_admission1098(descriptor, durable_prepare, None, true)
    }

    /// Borrow the unique recovered native PREPARE, without issuing a live token.
    /// The caller must still regenerate and admit the complete descriptor.
    pub fn recovered_native_prepare1154(
        &self,
        transaction_id: kernel_types::ClientTransactionId,
    ) -> Result<Option<(DurablePrepareToken, &DurableRevisionDescriptor)>, DurabilityError> {
        let key = DurableTransactionKey::new(self.current_idempotency_epoch, transaction_id);
        let Some(descriptor) = self.prepared_transactions.descriptor_by_retry_key(key) else {
            return Ok(None);
        };
        if descriptor.source_revision != self.durable_head || !descriptor.is_native_reprepare1153()
        {
            return Ok(None);
        }
        let token = self.prepared_transactions.recovered_abort_token(key)?;
        Ok(Some((token, descriptor)))
    }

    fn exact_recovered_native_retry1152(
        &self,
        descriptor: &DurableRevisionDescriptor,
    ) -> Result<Option<DurableTransactionKey>, DurabilityError> {
        let key =
            DurableTransactionKey::new(self.current_idempotency_epoch, descriptor.transaction_id);
        let Some(old) = self.prepared_transactions.descriptor_by_retry_key(key) else {
            return Ok(None);
        };
        if descriptor.source_revision != self.durable_head
            || !descriptor.same_native_reprepare1153(old)
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "transaction retry key already belongs to prepared descriptor",
            });
        }
        self.prepared_transactions.recovered_abort_token(key)?;
        Ok(Some(key))
    }

    fn prepare_owned_descriptor_with_admission1098(
        &mut self,
        mut descriptor: DurableRevisionDescriptor,
        durable_prepare: bool,
        admit: Option<
            &mut dyn FnMut(
                &crate::domain::DurableRevisionEffectRecord,
            ) -> Result<(), DurabilityError>,
        >,
        native_retry1152: bool,
    ) -> Result<DurablePrepareToken, DurabilityError> {
        let stage = std::time::Instant::now();
        let mut next_effect_id = self.next_revision_effect_id;
        descriptor.idempotency_epoch = self.current_idempotency_epoch;
        let recovered_retry = if native_retry1152 {
            self.exact_recovered_native_retry1152(&descriptor)?
        } else {
            None
        };
        validate_prepare_identity1152(self, &descriptor, self.durable_head, recovered_retry)?;
        descriptor.revision_effect_id =
            Some(allocate_local_revision_effect_id(&mut next_effect_id)?);
        rnd135_diag("prepare.bind_source_identity", stage);
        let stage = std::time::Instant::now();
        let mut semantic_registry = self.semantic_registry.clone();
        validate_bound_prepare_intent(self, &mut semantic_registry, &descriptor, None)?;
        rnd135_diag("prepare.gamma_and_intent_validation", stage);
        let stage = std::time::Instant::now();
        validate_revision_advancement(&descriptor)?;
        let admitted_receipt = if let Some(admit) = admit {
            let mut overlay = super::causal_ledger::CausalCommitOverlay::new(
                &self.revision_effects,
                &self.revision_effect_frontiers,
            );
            overlay.prepare_append(&descriptor)?;
            let record = overlay
                .effect(
                    descriptor
                        .revision_effect_id
                        .ok_or(DurabilityError::Protocol {
                            offset: 0,
                            reason: "admission requires bound causal effect identity",
                        })?,
                )
                .ok_or(DurabilityError::Protocol {
                    offset: 0,
                    reason: "admission requires exact causal record",
                })?;
            admit(&record)?;
            Some(record)
        } else {
            None
        };

        // A single authenticated native record replaces the old LSN only
        // after semantic and credit admission. An incomplete frame retains
        // the original intent and cannot expose an unreserved retry key.
        let token = if let Some(key) = recovered_retry {
            let prior = self.prepared_transactions.recovered_abort_token(key)?;
            let effect = descriptor.revision_effect_id.expect("bound local effect");
            let token = self
                .wal
                .reprepare1153(prior, effect)
                .inspect_err(|_| self.poisoned = true)?;
            self.prepared_transactions.retire_aborted(prior);
            token
        } else {
            self.wal
                .prepare(&descriptor, durable_prepare)
                .inspect_err(|_| self.poisoned = true)?
        };
        let durable_prepare = durable_prepare || recovered_retry.is_some();
        rnd135_diag("prepare.append_wal", stage);
        let stage = std::time::Instant::now();
        rnd135_diag("prepare.mirror_frame", stage);
        let stage = std::time::Instant::now();
        if durable_prepare {
            self.wal
                .durability_barrier()
                .inspect_err(|_| self.poisoned = true)?;
            self.barrier_streaming_shadow();
        }
        rnd135_diag("prepare.optional_fsync", stage);
        let stage = std::time::Instant::now();
        self.prepared_transactions
            .publish_prepare(token, descriptor);
        if let Some(receipt) = admitted_receipt {
            self.prepared_transactions
                .install_causal_receipt(token.prepare_lsn(), receipt)
                .inspect_err(|_| self.poisoned = true)?;
        }
        self.next_revision_effect_id = next_effect_id;
        self.semantic_registry = semantic_registry;
        if durable_prepare {
            self.advance_external_freshness_wal()?;
        }
        rnd135_diag("prepare.publish_and_freshness", stage);
        Ok(token)
    }
}

impl DurableRevisionStore {
    /// Reissue a selected inverse only after retiring its own recovered,
    /// uncommitted PREPARE. A different intent or live prepare is not cancelled.
    pub fn retire_matching_recovered_inverse1041(
        &mut self,
        transaction: kernel_types::ClientTransactionId,
        source: RevisionId,
        guard: crate::ClientIntentGuardDigest,
    ) -> Result<(), DurabilityError> {
        let key = DurableTransactionKey::new(self.current_idempotency_epoch(), transaction);
        let Some(prepared) = self.prepared_transactions.descriptor_by_retry_key(key) else {
            return Ok(());
        };
        if source != self.durable_head
            || prepared.source_revision != source
            || source.raw().checked_add(1) != Some(prepared.target_revision.raw())
            || prepared.intent.client_guard_digest() != Some(guard)
            || !matches!(
                prepared.intent,
                crate::DurableTransactionIntent::RelationData { .. }
                    | crate::DurableTransactionIntent::MixedRevision { .. }
            )
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "recovered PREPARE does not belong to selected native inverse",
            });
        }
        self.retire_recovered_prepare633(key)
    }

    pub fn pin_recovered_migration1356(
        &self,
        transaction: kernel_types::ClientTransactionId,
    ) -> Result<Option<RecoveredMigrationPin1356>, DurabilityError> {
        let key = DurableTransactionKey::new(self.current_idempotency_epoch(), transaction);
        if self.committed_transactions.contains_key(&key)
            || self
                .prepared_transactions
                .descriptor_by_retry_key(key)
                .is_none()
        {
            return Ok(None);
        }
        let token = self.prepared_transactions.recovered_abort_token(key)?;
        let descriptor = self
            .prepared_transactions
            .pin_descriptor_by_lsn1356(token.prepare_lsn())
            .ok_or_else(recovered_migration_mismatch1356)?
            .clone();
        Ok(Some(RecoveredMigrationPin1356 {
            key,
            token,
            descriptor,
        }))
    }

    /// The detached exact comparison is necessary but does not confer WAL
    /// mutation rights. Recheck the epoch, raw token, source and exact owner.
    pub fn retire_certified_recovered_migration1356(
        &mut self,
        transaction: kernel_types::ClientTransactionId,
        source: RevisionId,
        target: RevisionId,
        proof: Option<&VerifiedRecoveredMigration1356>,
    ) -> Result<(), DurabilityError> {
        let key = DurableTransactionKey::new(self.current_idempotency_epoch(), transaction);
        let Some(proof) = proof else {
            if self
                .prepared_transactions
                .descriptor_by_retry_key(key)
                .is_none()
            {
                return Ok(());
            }
            return Err(recovered_migration_mismatch1356());
        };
        let pin = &proof.0;
        if key != pin.key
            || self.durable_head != source
            || source != pin.descriptor.source_revision
            || target != pin.descriptor.target_revision
            || self.prepared_transactions.recovered_abort_token(key)? != pin.token
            || !self
                .prepared_transactions
                .pin_descriptor_by_lsn1356(pin.token.prepare_lsn())
                .is_some_and(|descriptor| std::sync::Arc::ptr_eq(descriptor, &pin.descriptor))
        {
            return Err(recovered_migration_mismatch1356());
        }
        self.retire_recovered_prepare633(key)
    }

    /// Durably abandons one exact recovered, uncommitted PREPARE in the same WAL.
    /// Neither a committed transaction nor a live commit-capable PREPARE can be retired.
    pub fn retire_recovered_prepare633(
        &mut self,
        key: DurableTransactionKey,
    ) -> Result<(), DurabilityError> {
        if self.poisoned {
            return Err(DurabilityError::Poisoned);
        }
        if self.committed_transactions.contains_key(&key) {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "committed transaction cannot be aborted",
            });
        }
        let token = self.prepared_transactions.recovered_abort_token(key)?;
        self.wal
            .abort(token)
            .inspect_err(|_| self.poisoned = true)?;
        self.wal
            .durability_barrier()
            .inspect_err(|_| self.poisoned = true)?;
        self.barrier_streaming_shadow();
        self.prepared_transactions.retire_aborted(token);
        self.advance_external_freshness_wal()?;
        Ok(())
    }
}

impl RevisionDurability for DurableRevisionStore {
    fn durably_prepare(
        &mut self,
        descriptor: &DurableRevisionDescriptor,
    ) -> Result<DurablePrepareToken, DurabilityError> {
        self.prepare_owned_descriptor(descriptor.clone(), true)
    }

    fn durably_prepare_owned(
        &mut self,
        descriptor: DurableRevisionDescriptor,
    ) -> Result<DurablePrepareToken, DurabilityError> {
        self.prepare_owned_descriptor(descriptor, true)
    }

    fn prepare_deferred_owned(
        &mut self,
        descriptor: DurableRevisionDescriptor,
    ) -> Result<DurablePrepareToken, DurabilityError> {
        self.prepare_owned_descriptor(descriptor, false)
    }

    fn prepared_causal_receipt(
        &mut self,
        prepared: DurablePrepareToken,
    ) -> Result<Option<std::sync::Arc<crate::domain::DurableRevisionEffectRecord>>, DurabilityError>
    {
        let lsn = prepared.prepare_lsn();
        if !self.prepared_transactions.matches_commit_token(prepared) {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "causal receipt token does not match exact active PREPARE identity",
            });
        }
        if let Some(existing) = self.prepared_transactions.causal_receipt_by_lsn(lsn) {
            return Ok(Some(std::sync::Arc::clone(existing)));
        }
        let descriptor = self
            .prepared_transactions
            .commit_descriptor_by_lsn(lsn)
            .ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "causal receipt request has no commit-capable prepare",
            })?;
        if descriptor.transaction_id != prepared.transaction_id()
            || descriptor.target_revision != prepared.target_revision()
            || descriptor.revision_effect_id != Some(prepared.revision_effect_id())
            || descriptor.source_revision != self.durable_head
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "prepared causal receipt has a foreign source or token",
            });
        }
        let mut overlay = super::causal_ledger::CausalCommitOverlay::new(
            &self.revision_effects,
            &self.revision_effect_frontiers,
        );
        overlay.prepare_append(descriptor)?;
        let receipt =
            overlay
                .effect(prepared.revision_effect_id())
                .ok_or(DurabilityError::Protocol {
                    offset: 0,
                    reason: "validated prepare has no causal receipt",
                })?;
        self.prepared_transactions
            .install_causal_receipt(lsn, std::sync::Arc::clone(&receipt))?;
        Ok(Some(receipt))
    }

    fn durably_commit(
        &mut self,
        prepared: DurablePrepareToken,
    ) -> Result<DurableCommitReceipt, DurabilityError> {
        if self.poisoned {
            return Err(DurabilityError::Poisoned);
        }
        let transaction_id = prepared.transaction_id();
        let descriptor = self
            .prepared_transactions
            .commit_descriptor_by_lsn(prepared.prepare_lsn())
            .cloned()
            .ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "commit token has no prepared descriptor in this store",
            })?;
        if !self.prepared_transactions.matches_commit_token(prepared) {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "commit token does not match exact active PREPARE identity",
            });
        }
        if descriptor.transaction_id != transaction_id
            || descriptor.target_revision != prepared.target_revision()
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "commit token identity does not match prepared descriptor",
            });
        }
        if descriptor.source_revision != self.durable_head {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "commit prepared source no longer matches durable store head",
            });
        }
        let stage = std::time::Instant::now();
        let staged_causal = self
            .prepared_transactions
            .staged_migration_causal1303(prepared.prepare_lsn());
        let staged_publication1484 = staged_causal.is_some();
        let authority = if let Some((pin, effect)) = staged_causal {
            if !pin.matches(self) {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "native migration COMMIT causal root changed after PREPARE",
                });
            }
            PreparedCommitAuthority::from_certified_staged_migration1303(
                self,
                &descriptor,
                std::sync::Arc::clone(effect),
            )?
        } else {
            PreparedCommitAuthority::prepare(self, std::slice::from_ref(descriptor.as_ref()))?
        };
        rnd135_diag("commit.validate_and_authority", stage);
        let stage = std::time::Instant::now();
        let certified = authority.sole_native_effect1284()?;
        let lsn = self
            .wal
            .commit_shared1284(prepared, certified)
            .inspect_err(|_| self.poisoned = true)?;
        let receipt =
            DurableCommitReceipt::from_wal(descriptor.target_revision, prepared.prepare_lsn(), lsn);
        rnd135_diag("commit.append_wal", stage);
        let stage = std::time::Instant::now();
        rnd135_diag("commit.mirror_frame", stage);
        let stage = std::time::Instant::now();
        self.wal
            .durability_barrier()
            .inspect_err(|_| self.poisoned = true)?;
        rnd135_diag("commit.fsync_wal", stage);
        let stage = std::time::Instant::now();
        self.barrier_streaming_shadow();
        self.capture_volatile_historical_epochs(std::slice::from_ref(descriptor.as_ref()))
            .inspect_err(|_| self.poisoned = true)?;
        rnd135_diag("commit.history_and_shadow", stage);
        let stage = std::time::Instant::now();
        if staged_publication1484 {
            let Some(preformed) = self
                .prepared_transactions
                .take_staged_migration_causal1477(prepared.prepare_lsn())
            else {
                self.poisoned = true;
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "acknowledged migration lost its exact staged runtime roots",
                });
            };
            authority.publish_with_causal1477(self, preformed);
        } else {
            authority.publish(self);
        }
        rnd135_diag("commit.publish_authority", stage);
        let stage = std::time::Instant::now();
        self.prepared_transactions
            .retire_committed(prepared.prepare_lsn());
        self.advance_external_freshness_wal()?;
        rnd135_diag("commit.retire_and_freshness", stage);
        Ok(receipt)
    }
}

impl DurableRevisionStore {
    pub(super) fn bind_group_descriptors(
        &self,
        descriptors: &[DurableRevisionDescriptor],
    ) -> Result<(Vec<DurableRevisionDescriptor>, SemanticRegistry, u128), DurabilityError> {
        let mut expected_source = self.durable_head;
        let mut expected_migration_source_schema = self
            .migration_complements
            .last()
            .map_or(self.checkpoint.semantic_revision().schema, |previous| {
                previous.target_schema
            });
        let mut transaction_ids = BTreeSet::new();
        let mut provisional_local_targets = self
            .revision_effect_frontiers
            .keys()
            .copied()
            .collect::<BTreeSet<_>>();
        let mut next_effect_id = self.next_revision_effect_id;
        let mut semantic_registry = self.semantic_registry.clone();
        let mut bound = Vec::with_capacity(descriptors.len());
        for descriptor in descriptors {
            if descriptor.source_revision != expected_source {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "group commit descriptors are not a contiguous revision chain",
                });
            }
            if !transaction_ids.insert(descriptor.transaction_id) {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "group commit repeats a transaction id",
                });
            }
            let descriptor = bind_group_prepare_descriptor(
                self,
                &mut semantic_registry,
                descriptor,
                expected_source,
                expected_migration_source_schema,
                &mut next_effect_id,
            )?;
            if !provisional_local_targets.insert(descriptor.target_revision) {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "local target revision already belongs to local causal authority",
                });
            }
            validate_revision_advancement(&descriptor)?;
            if let super::DurableTransactionIntent::SchemaMigration {
                migration_complement,
                ..
            } = &descriptor.intent
            {
                expected_migration_source_schema = migration_complement.target_schema;
            }
            expected_source = descriptor.target_revision;
            bound.push(descriptor);
        }
        Ok((bound, semantic_registry, next_effect_id))
    }

    /// Commits an ordered contiguous descriptor chain with one PREPARE
    /// durability barrier and one COMMIT durability barrier for the group.
    /// No receipt escapes before the final barrier succeeds.
    pub fn durably_commit_group(
        &mut self,
        descriptors: &[DurableRevisionDescriptor],
    ) -> Result<Vec<DurableCommitReceipt>, DurabilityError> {
        self.execute_durable_commit_group(descriptors)
            .into_public_result()
    }
}

/// Immutable data-only group preparation cut. The persistent causal roots and
/// registry epoch bind the private prefix without retaining a writer ticket.
pub struct NativeRevisionGroupPin1237 {
    cut: NativeRevisionGroupCut1238,
    sealer: Option<NativeGroupSealer1238>,
}

#[derive(Clone)]
struct NativeRevisionGroupCut1238 {
    wal: NativeMigrationCut1091,
    owner: std::sync::Weak<()>,
    generation: u64,
    formation: RevisionId,
    epoch: crate::domain::IdempotencyEpoch,
    next_effect_id: u128,
    effects: super::CausalEffectsH0007,
    frontiers: super::CausalFrontiersH0007,
    coverage_root: RevisionId,
    checkpoint_floor: Option<RevisionId>,
    registry: SemanticRegistry,
}

pub struct PreparedNativeRevisionGroup1237 {
    pin: NativeRevisionGroupCut1238,
    record: StagedNativeGroup1238,
    descriptors: Vec<DurableRevisionDescriptor>,
    registry: SemanticRegistry,
    next_effect_id: u128,
    authority: PreparedCommitAuthority,
}

impl NativeRevisionGroupPin1237 {
    pub fn causal_history_read1237(&self) -> super::CausalHistoryRead1237<'_> {
        super::CausalHistoryRead1237 {
            effects: &self.cut.effects,
            frontiers: &self.cut.frontiers,
            coverage_root: self.cut.coverage_root,
        }
    }
    pub fn rowless_checkpoint_source_revision(&self) -> Option<RevisionId> {
        self.cut.checkpoint_floor
    }
    /// Form and certify each exact private predecessor without touching the live WAL.
    pub fn prepare(
        &mut self,
        count: usize,
        final_target: RevisionId,
        mut produce: impl FnMut(
            usize,
            Option<std::sync::Arc<crate::DurableRevisionEffectRecord>>,
        ) -> Result<Option<DurableRevisionDescriptor>, DurabilityError>,
    ) -> Result<PreparedNativeRevisionGroup1237, DurabilityError> {
        use super::causal_ledger::CausalCommitOverlay;
        let invalid = |reason| DurabilityError::Protocol { offset: 0, reason };
        let sealer = self
            .sealer
            .take()
            .ok_or_else(|| invalid("native group physical sealer already consumed"))?;
        let cut = &self.cut;
        if count == 0 || count > 256 || final_target <= cut.formation {
            return Err(invalid(
                "native relation group count outside admission envelope",
            ));
        }
        let formation = cut.formation;
        let mut source = formation;
        let mut first_transaction = None;
        let mut next_effect_id = cut.next_effect_id;
        let mut registry = cut.registry.clone();
        let mut causal = CausalCommitOverlay::new(&cut.effects, &cut.frontiers);
        let mut descriptors = Vec::with_capacity(count);
        let mut transactions = BTreeSet::new();
        let mut previous = None;
        for index in 0..count {
            let mut descriptor = produce(index, previous.take())?
                .ok_or_else(|| invalid("native relation group producer ended early"))?;
            if !transactions.insert(descriptor.transaction_id) {
                return Err(invalid("native relation group repeats transaction id"));
            }
            let historical = descriptor
                .intent
                .client_guard_digest()
                .and_then(|g| g.group_historical1217())
                .is_some();
            let finite_historical = historical
                && !matches!(&descriptor.change,
                crate::DurableRevisionChange::MixedRevision { carrier_effect: Some(carrier), relation_mutations, .. }
                    if carrier.is_empty() && relation_mutations.is_empty());
            if descriptor.remote_adoption566.is_some()
                || !crate::DurableRevisionEffectRecord::supports_atomic_group1214(&descriptor.intent, &descriptor.change)
                || !descriptor.physical_transition.as_ref().is_some_and(|image| image.incremental && image.relations.is_empty()
                    && !image.source_issued_query722 && if finite_historical { image.source_issued_finite656 && image.transition_receipt438.is_none() } else { !image.source_issued_finite656 && image.transition_receipt438.as_ref().is_some_and(|receipt| {
                        receipt.cascade_origin453.is_some() == (descriptor.intent.client_guard_digest().is_some_and(crate::ClientIntentGuardDigest::is_atomic_group_cascade1215))
                            && receipt.validate_realized_cascade454(&descriptor.change).is_ok() && receipt.lifecycle_proof441.is_some()
                            && receipt.ownership_proof439.is_some() && receipt.validate_intent(&descriptor.intent).is_ok()
                    }) })
            { return Err(invalid("native relation group member is outside certified incremental grammar")); }
            if descriptor.source_revision != source || descriptor.atomic_group1213.is_some() {
                return Err(invalid(
                    "native group producer is not an unbound contiguous data chain",
                ));
            }
            descriptor.idempotency_epoch = cut.epoch;
            descriptor.revision_effect_id =
                Some(allocate_local_revision_effect_id(&mut next_effect_id)?);
            validate_data_prepare_intent1237(&mut registry, &descriptor)?;
            let group = crate::DurableAtomicGroup1213 {
                first_transaction: *first_transaction.get_or_insert(descriptor.transaction_id),
                formation,
                final_target,
                members: count as u16,
                ordinal: index as u16,
            };
            group
                .validate(
                    descriptor.transaction_id,
                    source,
                    descriptor.target_revision,
                )
                .map_err(invalid)?;
            descriptor.atomic_group1213 = Some(group);
            validate_revision_advancement(&descriptor)?;
            causal.prepare_append(&descriptor)?;
            previous = Some(
                causal
                    .effect(descriptor.revision_effect_id.expect("bound effect"))
                    .ok_or_else(|| invalid("missing group prefix receipt"))?,
            );
            source = descriptor.target_revision;
            descriptors.push(descriptor);
        }
        if produce(count, previous)?.is_some() || source != final_target {
            return Err(invalid(
                "native relation group producer exceeded count or final target",
            ));
        }
        let authority = PreparedCommitAuthority::from_certified_native_group1237(
            source,
            causal.into_effects(),
            cut.epoch,
        );
        let record = sealer.seal(&authority.native_group_effects(&descriptors)?)?;
        Ok(PreparedNativeRevisionGroup1237 {
            pin: cut.clone(),
            record,
            descriptors,
            registry,
            next_effect_id,
            authority,
        })
    }
}

impl DurableRevisionStore {
    pub fn pin_native_revision_group1237(
        &mut self,
    ) -> Result<NativeRevisionGroupPin1237, DurabilityError> {
        if self.poisoned {
            return Err(DurabilityError::Poisoned);
        }
        let sealer = self.wal.reserve_group_sealer1238()?;
        let cut = NativeRevisionGroupCut1238 {
            wal: sealer.cut(),
            owner: std::sync::Arc::downgrade(&self.causal_history_reservations1089),
            generation: self.generation,
            formation: self.durable_head,
            epoch: self.current_idempotency_epoch,
            next_effect_id: self.next_revision_effect_id,
            effects: self.revision_effects.clone(),
            frontiers: self.revision_effect_frontiers.clone(),
            coverage_root: self.causal_coverage_root,
            checkpoint_floor: self.rowless_checkpoint_source_revision(),
            registry: self.semantic_registry.clone(),
        };
        Ok(NativeRevisionGroupPin1237 {
            cut,
            sealer: Some(sealer),
        })
    }

    pub fn matches_native_group_pin1237(&self, pin: &NativeRevisionGroupPin1237) -> bool {
        self.matches_native_group_cut1238(&pin.cut)
    }

    fn matches_native_group_cut1238(&self, pin: &NativeRevisionGroupCut1238) -> bool {
        !self.poisoned
            && self.wal.matches_group_cut1238(pin.wal)
            && pin.owner.as_ptr() == std::sync::Arc::as_ptr(&self.causal_history_reservations1089)
            && self.generation == pin.generation
            && self.durable_head == pin.formation
            && self.current_idempotency_epoch == pin.epoch
            && self.next_revision_effect_id == pin.next_effect_id
            && self.causal_coverage_root == pin.coverage_root
            && self.rowless_checkpoint_source_revision() == pin.checkpoint_floor
            && self.revision_effects.shares_root_with(&pin.effects)
            && self
                .revision_effect_frontiers
                .shares_root_with(&pin.frontiers)
            && self
                .semantic_registry
                .shares_validation_epoch(&pin.registry.validation_epoch())
    }

    /// The one native group publisher. Only live retry/PREPARE/remote target
    /// authority checks and durable append remain after private certification.
    pub fn durably_commit_native_revision_group1237(
        &mut self,
        prepared: PreparedNativeRevisionGroup1237,
    ) -> Result<Vec<DurableCommitReceipt>, DurabilityError> {
        let PreparedNativeRevisionGroup1237 {
            pin,
            record,
            descriptors,
            registry,
            next_effect_id,
            authority,
        } = prepared;
        if !self.matches_native_group_cut1238(&pin) {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "native group preparation cut changed",
            });
        }
        let mut source = pin.formation;
        for descriptor in &descriptors {
            validate_prepare_cut1237(self, descriptor, source, None)?;
            source = descriptor.target_revision;
        }
        match self.publish_bound_group1168(
            &descriptors,
            registry,
            next_effect_id,
            authority,
            record,
        ) {
            DurableGroupCommitExecution::CommittedFreshnessUnconfirmed { error, .. } => {
                self.poisoned = true;
                Err(error)
            }
            result => result.into_public_result(),
        }
    }

    pub(super) fn execute_durable_commit_group(
        &mut self,
        descriptors: &[DurableRevisionDescriptor],
    ) -> DurableGroupCommitExecution {
        if self.poisoned {
            return DurableGroupCommitExecution::Rejected(DurabilityError::Poisoned);
        }
        if descriptors.is_empty() {
            return DurableGroupCommitExecution::Committed(Vec::new());
        }
        let (bound, semantic_registry, next_effect_id) =
            match self.bind_group_descriptors(descriptors) {
                Ok(bound) => bound,
                Err(error) => return DurableGroupCommitExecution::Rejected(error),
            };
        let authority = match PreparedCommitAuthority::prepare(self, &bound) {
            Ok(authority) => authority,
            Err(error) => return DurableGroupCommitExecution::Rejected(error),
        };
        if self.streaming_checkpoint.is_some() {
            return DurableGroupCommitExecution::Rejected(DurabilityError::Protocol {
                offset: 0,
                reason: "native causal group requires streaming cutover",
            });
        }
        let record = match self
            .wal
            .reserve_group_sealer1238()
            .and_then(|sealer| sealer.seal(&authority.native_group_effects(&bound)?))
        {
            Ok(record) => record,
            Err(error) => return DurableGroupCommitExecution::Rejected(error),
        };
        self.publish_bound_group1168(&bound, semantic_registry, next_effect_id, authority, record)
    }

    fn publish_bound_group1168(
        &mut self,
        bound: &[DurableRevisionDescriptor],
        semantic_registry: SemanticRegistry,
        next_effect_id: u128,
        authority: PreparedCommitAuthority,
        record: StagedNativeGroup1238,
    ) -> DurableGroupCommitExecution {
        let receipts = match self.wal.commit_staged_group1238(record) {
            Ok(receipts) => receipts,
            Err(error) => {
                // Encoding and native journal preflight cannot write a prefix.
                // Only a failed append/endpoint check leaves durability uncertain.
                if self.wal.native_ref().is_some_and(|wal| wal.poisoned1092()) {
                    self.poisoned = true;
                    return DurableGroupCommitExecution::RecoveryRequired(error);
                }
                return DurableGroupCommitExecution::Rejected(error);
            }
        };
        if let Err(error) = self.wal.durability_barrier() {
            self.poisoned = true;
            return DurableGroupCommitExecution::RecoveryRequired(error);
        }
        self.barrier_streaming_shadow();

        if let Err(error) = self.capture_volatile_historical_epochs(bound) {
            self.poisoned = true;
            return DurableGroupCommitExecution::RecoveryRequired(error);
        }
        authority.publish(self);
        self.next_revision_effect_id = next_effect_id;
        self.semantic_registry = semantic_registry;
        match self.advance_external_freshness_wal() {
            Ok(()) => DurableGroupCommitExecution::Committed(receipts),
            Err(error) => {
                DurableGroupCommitExecution::CommittedFreshnessUnconfirmed { receipts, error }
            }
        }
    }
}

#[test]
fn cont1370_migration_target_pin_accepts_same_owner_not_independent_equal_program() {
    use kernel_types::{ClientTransactionId, SchemaRevisionId, SemanticEnvId, SemanticId};
    let mut registry = SemanticRegistry::default();
    let mut environment = kernel_schema::SemanticEnvironment::new(SemanticEnvId::new(1));
    environment.pin_module(
        SemanticId::new(5),
        registry.install_equivalence(kernel_semantics::EquivalenceModule::TextExact),
    );
    let context = kernel_schema::SemanticContext {
        schema: kernel_schema::Schema::new(SchemaRevisionId::new(2)),
        environment,
    };
    let program = kernel_transport::SchemaMigrationProgram::new(context.clone(), vec![], vec![]);
    let complement = crate::DurableMigrationComplement::from_capsule(
        kernel_lens::ComplementCapsule {
            source_schema: SchemaRevisionId::new(1),
            target_schema: SchemaRevisionId::new(2),
            lens_spec: kernel_lens::LensSpecId(SemanticId::new(6)),
            semantic_pins: kernel_lens::SemanticManifestId(SemanticId::new(7)),
            encoding_version: 1,
            complement: kernel_model::Value::Unit,
        },
        kernel_lens::ComplementRetention::Forever,
    );
    let bind =
        crate::NativeMigrationDescriptorSeed1367::new(program, complement, &registry).unwrap();
    let d0 = bind.bind(
        ClientTransactionId::new(1),
        RevisionId::new(1),
        RevisionId::new(2),
    );
    let d1 = bind.bind(
        ClientTransactionId::new(1),
        RevisionId::new(2),
        RevisionId::new(3),
    );
    let crate::DurableTransactionIntent::SchemaMigration {
        program: previous,
        semantic_modules: m0,
        ..
    } = &d0.intent
    else {
        panic!()
    };
    let crate::DurableTransactionIntent::SchemaMigration {
        program: new,
        semantic_modules: m1,
        ..
    } = &d1.intent
    else {
        panic!()
    };
    let mut before = registry.clone();
    super::prepare_validation::validate_migration_semantics1269(&mut before, &d0).unwrap();
    let pin = PinnedMigrationTargetSemantics1366 {
        epoch: registry.validation_epoch(),
        validated_registry: before.clone(),
        program: previous.clone(),
        semantic_modules: m0.clone(),
    };
    assert!(std::sync::Arc::ptr_eq(m0, m1) && !m0.is_empty());
    assert_eq!(pin.match_context(&registry, new, m1), Some(before));
    let independent = kernel_transport::SchemaMigrationProgram::new(context, vec![], vec![]);
    assert_eq!(&independent, new);
    assert!(pin.match_context(&registry, &independent, m1).is_none());
    assert!(
        pin.match_context(&registry, new, &std::sync::Arc::new(m1.as_ref().clone()))
            .is_none()
    );
    assert!(
        pin.match_context(&SemanticRegistry::default(), new, m1)
            .is_none()
    );
    assert!(pin.require_closed_context1691(&registry, new, m1).is_ok());
    assert!(
        pin.require_closed_context1691(&registry, &independent, m1)
            .is_err()
    );
    assert!(
        pin.require_closed_context1691(&SemanticRegistry::default(), new, m1)
            .is_err()
    );
    assert!(
        pin.require_closed_context1691(&registry, new, &std::sync::Arc::new(m1.as_ref().clone()))
            .is_err()
    );
    println!(
        "CONT1691_CLOSED_PIN independently_equal_refused=true registry_change_refused=true exact_owner=true PASS"
    );
    println!(
        "CONT1370_PINNED_MIGRATION_SEMANTICS packages={} exact_owner=true unrelated_equal_context_revalidated=true new_registry_revalidated=true PASS",
        m1.len()
    );
}
