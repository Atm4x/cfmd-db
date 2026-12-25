use std::collections::{BTreeMap, BTreeSet};

use kernel_change::{RevisionEffect, RevisionEffectId, RevisionEffectIdeal};
use kernel_revision::{Revision, RowlessRevisionCandidate};
use kernel_types::RevisionId;

use crate::replication::authority::ReplicationAuthorityJournal;

use super::DurableRevisionStore;
use crate::descriptor::DurableRevisionDescriptor;
use crate::domain::{DurableRevisionEffectRecord, DurableTransactionIntent};
use crate::replication::ReplicationBranchId;
use crate::runtime::{DurabilityError, RecoveryScan};

pub(super) fn allocate_local_revision_effect_id(
    next: &mut u128,
) -> Result<RevisionEffectId, DurabilityError> {
    if *next > u128::from(u64::MAX) {
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: "local revision effect namespace is exhausted",
        });
    }
    let id = RevisionEffectId(*next);
    *next = next.checked_add(1).ok_or(DurabilityError::Protocol {
        offset: 0,
        reason: "revision effect identity space is exhausted",
    })?;
    Ok(id)
}

pub(super) type RecoveredRevisionEffectState = (
    RevisionId,
    crate::store::CausalEffectsH0007,
    crate::store::CausalFrontiersH0007,
);

fn validate_group_historical1217<'a>(
    record: &DurableRevisionEffectRecord,
    mut lookup: impl FnMut(RevisionEffectId) -> Option<&'a std::sync::Arc<DurableRevisionEffectRecord>>,
    mut frontier: impl FnMut(RevisionId) -> Option<&'a BTreeSet<RevisionEffectId>>,
) -> Result<(), DurabilityError> {
    let Some((id, target)) = record
        .intent
        .client_guard_digest()
        .and_then(|g| g.group_historical1217())
    else {
        return Ok(());
    };
    if record.atomic_group1213.is_none() {
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: "historical group guard outside group",
        });
    }
    let invalid = || DurabilityError::Protocol {
        offset: 0,
        reason: "historical group inverse lacks exact causal proof",
    };
    let original = lookup(RevisionEffectId(id)).ok_or_else(invalid)?;
    if !frontier(target).is_some_and(|f| f.len() == 1 && f.contains(&original.id)) {
        return Err(invalid());
    }
    let mut cursor = record.source_revision;
    let mut suffix = Vec::new_in(cfmd_allocator::HistoryScratchAllocation);
    while cursor != target {
        if cursor < target {
            return Err(invalid());
        }
        let f = frontier(cursor)
            .filter(|f| f.len() == 1)
            .ok_or_else(invalid)?;
        let edge = lookup(*f.first().unwrap()).ok_or_else(invalid)?;
        if edge.target_revision != cursor || edge.source_revision >= cursor {
            return Err(invalid());
        }
        suffix.push(edge.as_ref());
        cursor = edge.source_revision;
    }
    if !record.validate_group_historical1217(original, suffix.into_iter().rev()) {
        return Err(invalid());
    }
    Ok(())
}

fn append_revision_effect(
    effects: &mut crate::store::CausalEffectsH0007,
    frontiers: &mut crate::store::CausalFrontiersH0007,
    record: std::sync::Arc<DurableRevisionEffectRecord>,
) -> Result<(), DurabilityError> {
    record
        .validate_identity()
        .map_err(|reason| DurabilityError::Protocol { offset: 0, reason })?;
    validate_group_historical1217(&record, |id| effects.get(&id), |rev| frontiers.get(&rev))?;
    let boundary = frontiers.iter().next().map(|(_, frontier)| frontier);
    if record.prerequisites.iter().any(|prerequisite| {
        !effects.contains_key(prerequisite)
            && boundary.is_none_or(|frontier| !frontier.contains(prerequisite))
    }) {
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: "revision effect prerequisite is missing from durable causal ledger",
        });
    }
    if let Some(existing) = effects.get(&record.id) {
        if existing.as_ref() == record.as_ref() {
            return Ok(());
        }
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: "revision effect identity conflicts with durable causal ledger",
        });
    }
    if frontiers.contains_key(&record.target_revision) {
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: "target revision already has a durable causal frontier",
        });
    }
    let target_revision = record.target_revision;
    let id = record.id;
    effects.insert(id, record);
    frontiers.insert(target_revision, BTreeSet::from([id]));
    Ok(())
}

fn causal_prerequisites_with_lookup(
    descriptor: &DurableRevisionDescriptor,
    mut frontier: impl FnMut(RevisionId) -> Option<BTreeSet<RevisionEffectId>>,
) -> Result<BTreeSet<RevisionEffectId>, DurabilityError> {
    match &descriptor.intent {
        DurableTransactionIntent::RelationResolution { causal_parents, .. } => {
            if causal_parents.len() < 2
                || causal_parents.windows(2).any(|pair| pair[0] >= pair[1])
                || causal_parents
                    .binary_search(&descriptor.source_revision)
                    .is_err()
            {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "resolution causal parents are not canonical",
                });
            }
            let mut prerequisites = BTreeSet::new();
            for parent in causal_parents {
                let Some(parent_frontier) = frontier(*parent) else {
                    return Err(DurabilityError::Protocol {
                        offset: 0,
                        reason: "resolution causal parent is outside durable causal coverage",
                    });
                };
                prerequisites.extend(parent_frontier);
            }
            Ok(prerequisites)
        }
        _ => frontier(descriptor.source_revision).ok_or(DurabilityError::Protocol {
            offset: 0,
            reason: "committed revision source is outside durable causal coverage",
        }),
    }
}

pub(super) fn causal_prerequisites_for_descriptor(
    frontiers: &crate::store::CausalFrontiersH0007,
    descriptor: &DurableRevisionDescriptor,
) -> Result<BTreeSet<RevisionEffectId>, DurabilityError> {
    causal_prerequisites_with_lookup(descriptor, |revision| frontiers.get(&revision).cloned())
}

pub(super) fn issue_causal_record1091(
    descriptor: &DurableRevisionDescriptor,
    prerequisites: BTreeSet<RevisionEffectId>,
) -> Result<std::sync::Arc<DurableRevisionEffectRecord>, DurabilityError> {
    let record = DurableRevisionEffectRecord {
        atomic_group1213: descriptor.atomic_group1213,
        id: descriptor
            .revision_effect_id
            .unwrap_or(RevisionEffectId(descriptor.transaction_id.raw())),
        prerequisites,
        transaction_epoch: descriptor.idempotency_epoch,
        transaction_id: descriptor.transaction_id,
        intent: descriptor.intent.clone(),
        change: descriptor.change.canonical_causal_projection(),
        source_revision: descriptor.source_revision,
        target_revision: descriptor.target_revision,
    };
    record
        .validate_identity()
        .map_err(|reason| DurabilityError::Protocol { offset: 0, reason })?;
    Ok(std::sync::Arc::new(record))
}

pub(super) struct CausalCommitOverlay<'a> {
    base_effects: &'a crate::store::CausalEffectsH0007,
    base_frontiers: &'a crate::store::CausalFrontiersH0007,
    effects: BTreeMap<RevisionEffectId, std::sync::Arc<DurableRevisionEffectRecord>>,
    frontiers: BTreeMap<RevisionId, BTreeSet<RevisionEffectId>>,
}

impl<'a> CausalCommitOverlay<'a> {
    pub(super) fn new(
        effects: &'a crate::store::CausalEffectsH0007,
        frontiers: &'a crate::store::CausalFrontiersH0007,
    ) -> Self {
        Self {
            base_effects: effects,
            base_frontiers: frontiers,
            effects: BTreeMap::new(),
            frontiers: BTreeMap::new(),
        }
    }

    pub(super) fn prepare_append(
        &mut self,
        descriptor: &DurableRevisionDescriptor,
    ) -> Result<(), DurabilityError> {
        self.prepare_append_with_receipt(descriptor, None)
    }

    pub(super) fn prepare_append_with_receipt(
        &mut self,
        descriptor: &DurableRevisionDescriptor,
        pinned: Option<std::sync::Arc<DurableRevisionEffectRecord>>,
    ) -> Result<(), DurabilityError> {
        let prerequisites = causal_prerequisites_with_lookup(descriptor, |revision| {
            self.frontiers
                .get(&revision)
                .or_else(|| self.base_frontiers.get(&revision))
                .cloned()
        })?;
        let record = if let Some(pinned) = pinned {
            if pinned.prerequisites != prerequisites
                || !pinned.matches_prepare_projection1091(descriptor)
            {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "prepared causal receipt changed between PREPARE and COMMIT",
                });
            }
            pinned
                .validate_identity()
                .map_err(|reason| DurabilityError::Protocol { offset: 0, reason })?;
            pinned
        } else {
            issue_causal_record1091(descriptor, prerequisites)?
        };
        validate_group_historical1217(
            &record,
            |id| self.effects.get(&id).or_else(|| self.base_effects.get(&id)),
            |rev| {
                self.frontiers
                    .get(&rev)
                    .or_else(|| self.base_frontiers.get(&rev))
            },
        )?;
        let boundary = self
            .base_frontiers
            .iter()
            .next()
            .map(|(_, frontier)| frontier);
        if record.prerequisites.iter().any(|prerequisite| {
            !self.effects.contains_key(prerequisite)
                && !self.base_effects.contains_key(prerequisite)
                && boundary.is_none_or(|frontier| !frontier.contains(prerequisite))
        }) {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "revision effect prerequisite is missing from durable causal ledger",
            });
        }
        if let Some(existing) = self
            .effects
            .get(&record.id)
            .or_else(|| self.base_effects.get(&record.id))
        {
            if existing.as_ref() == record.as_ref() {
                return Ok(());
            }
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "revision effect identity conflicts with durable causal ledger",
            });
        }
        if self.frontiers.contains_key(&record.target_revision)
            || self.base_frontiers.contains_key(&record.target_revision)
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "target revision already has a durable causal frontier",
            });
        }
        let target_revision = record.target_revision;
        let id = record.id;
        self.effects.insert(id, record);
        self.frontiers.insert(target_revision, BTreeSet::from([id]));
        Ok(())
    }

    pub(super) fn effect(
        &self,
        id: RevisionEffectId,
    ) -> Option<std::sync::Arc<DurableRevisionEffectRecord>> {
        self.effects
            .get(&id)
            .or_else(|| self.base_effects.get(&id))
            .cloned()
    }

    pub(super) fn into_effects(self) -> Vec<std::sync::Arc<DurableRevisionEffectRecord>> {
        self.effects.into_values().collect()
    }
}

pub(super) fn publish_prepared_revision_effects(
    effects: &mut crate::store::CausalEffectsH0007,
    frontiers: &mut crate::store::CausalFrontiersH0007,
    prepared: Vec<std::sync::Arc<DurableRevisionEffectRecord>>,
) {
    for record in prepared {
        let id = record.id;
        let target = record.target_revision;
        debug_assert!(!effects.contains_key(&id));
        debug_assert!(!frontiers.contains_key(&target));
        effects.insert(id, record);
        frontiers.insert(target, BTreeSet::from([id]));
    }
}

/// A locally adopted remote revision has two identities: the original replicated
/// frontier and its local linear commit receipt. Only the former is stable
/// across adoption and independent receivers. Purely local source revisions
/// retain their local frontier until a replicated chain exists.
fn replicated_causal_frontier_for_revision<'a>(
    local_frontiers: &'a crate::store::CausalFrontiersH0007,
    replication: &'a ReplicationAuthorityJournal,
    revision: RevisionId,
) -> Option<&'a BTreeSet<RevisionEffectId>> {
    replication
        .revision_frontier(revision)
        .or_else(|| local_frontiers.get(&revision))
}

pub(super) fn causal_prerequisites_for_replicated_effect(
    local_frontiers: &crate::store::CausalFrontiersH0007,
    replication: &ReplicationAuthorityJournal,
    record: &DurableRevisionEffectRecord,
) -> Result<BTreeSet<RevisionEffectId>, DurabilityError> {
    match &record.intent {
        DurableTransactionIntent::RelationResolution { causal_parents, .. } => {
            if causal_parents.len() < 2
                || causal_parents.windows(2).any(|pair| pair[0] >= pair[1])
                || causal_parents
                    .binary_search(&record.source_revision)
                    .is_err()
            {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "replicated resolution causal parents are not canonical",
                });
            }
            let mut prerequisites = BTreeSet::new();
            for parent in causal_parents {
                let Some(frontier) =
                    replicated_causal_frontier_for_revision(local_frontiers, replication, *parent)
                else {
                    return Err(DurabilityError::Protocol {
                        offset: 0,
                        reason: "replicated resolution parent is outside durable causal coverage",
                    });
                };
                prerequisites.extend(frontier.iter().copied());
            }
            Ok(prerequisites)
        }
        _ => replicated_causal_frontier_for_revision(
            local_frontiers,
            replication,
            record.source_revision,
        )
        .cloned()
        .ok_or(DurabilityError::Protocol {
            offset: 0,
            reason: "replicated effect source is outside durable causal coverage",
        }),
    }
}

fn append_committed_revision_effect(
    effects: &mut crate::store::CausalEffectsH0007,
    frontiers: &mut crate::store::CausalFrontiersH0007,
    descriptor: &DurableRevisionDescriptor,
    pinned: Option<&std::sync::Arc<DurableRevisionEffectRecord>>,
) -> Result<(), DurabilityError> {
    let prerequisites = causal_prerequisites_for_descriptor(frontiers, descriptor)?;
    let id = descriptor
        .revision_effect_id
        .unwrap_or(RevisionEffectId(descriptor.transaction_id.raw()));
    // Only reuse the original immutable receipt if it is exactly the record
    // the existing source-frontier derivation would have constructed. A scan
    // can also contain standalone seals or a non-identical causal projection.
    let record = if let Some(receipt) = pinned.filter(|receipt| {
        receipt.id == id
            && receipt.prerequisites == prerequisites
            && receipt.transaction_epoch == descriptor.idempotency_epoch
            && receipt.atomic_group1213 == descriptor.atomic_group1213
            && receipt.transaction_id == descriptor.transaction_id
            && receipt.source_revision == descriptor.source_revision
            && receipt.target_revision == descriptor.target_revision
            && receipt.intent == descriptor.intent
            && descriptor
                .change
                .matches_causal_projection1069(&receipt.change)
    }) {
        std::sync::Arc::clone(receipt)
    } else {
        std::sync::Arc::new(DurableRevisionEffectRecord {
            atomic_group1213: descriptor.atomic_group1213,
            id,
            prerequisites,
            transaction_epoch: descriptor.idempotency_epoch,
            transaction_id: descriptor.transaction_id,
            intent: descriptor.intent.clone(),
            change: descriptor.change.canonical_causal_projection(),
            source_revision: descriptor.source_revision,
            target_revision: descriptor.target_revision,
        })
    };
    append_revision_effect(effects, frontiers, record)
}

pub(super) fn recover_revision_effect_state(
    coverage_root: Option<RevisionId>,
    mut effects: crate::store::CausalEffectsH0007,
    mut frontiers: crate::store::CausalFrontiersH0007,
    scan: &RecoveryScan,
) -> Result<RecoveredRevisionEffectState, DurabilityError> {
    let _phase = cfmd_allocator::AllocationPhase::start("recovery1069_causal_ledger");
    let Some(coverage_root) = coverage_root else {
        let root = scan.durable_revision();
        effects = Default::default();
        frontiers = Default::default();
        frontiers.insert(root, BTreeSet::new());
        return Ok((root, effects, frontiers));
    };
    if !frontiers.contains_key(&coverage_root) {
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: "durable causal coverage root has no frontier",
        });
    }
    for committed in scan.committed() {
        let descriptor = &committed.descriptor;
        let key = crate::domain::DurableTransactionKey::new(
            descriptor.idempotency_epoch,
            descriptor.transaction_id,
        );
        let pinned = scan
            .committed_transactions()
            .get(&key)
            .and_then(|transaction| transaction.shared_effect());
        append_committed_revision_effect(&mut effects, &mut frontiers, descriptor, pinned)?;
    }
    Ok((coverage_root, effects, frontiers))
}

pub(super) fn validate_revision_effect_state(
    coverage_root: RevisionId,
    effects: &crate::store::CausalEffectsH0007,
    frontiers: &crate::store::CausalFrontiersH0007,
) -> Result<(), DurabilityError> {
    let _phase = cfmd_allocator::AllocationPhase::start("causal1085_full_ledger_validation");
    let boundary = frontiers
        .get(&coverage_root)
        .ok_or(DurabilityError::Protocol {
            offset: 0,
            reason: "durable causal coverage root has no frontier",
        })?;
    if boundary.iter().any(|id| effects.contains_key(id)) {
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: "durable causal boundary identity collides with retained effect",
        });
    }
    for (&id, effect) in effects {
        effect
            .validate_identity()
            .map_err(|reason| DurabilityError::Protocol { offset: 0, reason })?;
        if let Some((_, target)) = effect
            .intent
            .client_guard_digest()
            .and_then(|g| g.group_historical1217())
        {
            if target > coverage_root {
                validate_group_historical1217(
                    effect,
                    |id| effects.get(&id),
                    |rev| frontiers.get(&rev),
                )?;
            }
        }
        if id != effect.id {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "durable causal ledger map key disagrees with effect identity",
            });
        }
        let intent = &effect.intent;
        if effect.source_revision < coverage_root || effect.target_revision <= coverage_root {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "durable causal effect is outside its retained coverage root",
            });
        }
        if effect
            .prerequisites
            .iter()
            .any(|id| !boundary.contains(id) && !effects.contains_key(id))
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "durable causal prerequisite is outside the retained relative ideal",
            });
        }
        if intent.target_revision() != effect.target_revision {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "durable causal effect target disagrees with canonical effect intent",
            });
        }
        let expected_prerequisites = match intent {
            DurableTransactionIntent::RelationResolution { causal_parents, .. } => {
                let mut cut = BTreeSet::new();
                for parent in causal_parents {
                    let Some(frontier) = frontiers.get(parent) else {
                        return Err(DurabilityError::Protocol {
                            offset: 0,
                            reason: "durable resolution parent frontier is missing",
                        });
                    };
                    cut.extend(frontier.iter().copied());
                }
                cut
            }
            _ => frontiers.get(&effect.source_revision).cloned().ok_or(
                DurabilityError::Protocol {
                    offset: 0,
                    reason: "durable causal effect source frontier is missing",
                },
            )?,
        };
        if expected_prerequisites != effect.prerequisites {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "durable causal effect prerequisites disagree with exact causal cut",
            });
        }
        if frontiers.get(&effect.target_revision) != Some(&BTreeSet::from([id])) {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "durable causal effect target frontier is not canonical",
            });
        }
    }
    if frontiers.iter().any(|(revision, frontier)| {
        *revision < coverage_root
            || (*revision != coverage_root
                && (frontier.len() != 1
                    || frontier.iter().any(|id| {
                        effects
                            .get(id)
                            .is_none_or(|record| record.target_revision != *revision)
                    })))
    }) {
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: "durable causal frontier is not a retained target or coverage boundary",
        });
    }
    Ok(())
}

impl DurableRevisionStore {
    /// Irreversibly expires the locally retained causal prefix at the current
    /// durable head and publishes that new coverage root in a checkpoint.
    ///
    /// This is the causal-history analogue of retry-history expiry: semantic
    /// state is unchanged, but revisions older than the new root are no longer
    /// available for causal replay/rebase. Retained migration history and
    /// unresolved prepares are explicit blockers rather than hidden fallbacks.
    pub fn release_causal_history_before_head(
        &mut self,
        revision: &Revision,
    ) -> Result<Option<super::DurableGenerationReceipt>, DurabilityError> {
        self.release_causal_history_bound193(revision, None)
    }

    /// Release the causal prefix with the exact current direct physical
    /// baseline, atomically bound to the new checkpoint generation.
    pub fn release_causal_history_with_exact_physical193(
        &mut self,
        revision: &Revision,
        image: &crate::descriptor::DurablePhysicalCheckpointImage,
    ) -> Result<Option<super::DurableGenerationReceipt>, DurabilityError> {
        image
            .validate()
            .map_err(|reason| DurabilityError::Protocol { offset: 0, reason })?;
        if image.revision != revision.id()
            || image.schema_revision != revision.semantic_context().schema.revision
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "causal-history release physical checkpoint revision/schema mismatch",
            });
        }
        self.release_causal_history_bound193(revision, Some(image))
    }

    fn release_causal_history_bound193(
        &mut self,
        revision: &Revision,
        exact: Option<&crate::descriptor::DurablePhysicalCheckpointImage>,
    ) -> Result<Option<super::DurableGenerationReceipt>, DurabilityError> {
        if revision.id() != self.durable_head {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "causal-history release revision does not match durable head",
            });
        }
        if self.causal_checkpoint416.as_ref().is_some_and(|candidate| {
            candidate
                .images
                .iter()
                .any(|image| image.is_key_product1136())
        }) && (self.causal_coverage_root != self.durable_head
            || !self.revision_effects.is_empty())
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "full release cannot discard historical product replay authority",
            });
        }
        self.release_causal_history_with_publisher938(None, |store| {
            if let Some(image) = exact {
                store.physical_checkpoint = Some(image.clone());
            }
            store.rotate_checkpoint_current_specs_with_hook(
                revision,
                &mut super::publication_protocol::NoStoreFault,
            )
        })
    }

    /// Retire causal history through the *original source-native publisher*.
    /// The pinned Carrier lineage, Physical/B1 and optional causal output are
    /// independently checked by the existing source-native checkpoint path.
    pub fn release_causal_history_source_native938(
        &mut self,
        head: &RowlessRevisionCandidate,
        source: std::sync::Arc<dyn super::SourceIssuedCheckpointLineage457>,
        physical: &crate::DurablePhysicalCheckpointImage,
        causal: Option<&crate::DurableCausalCheckpoint416>,
    ) -> Result<Option<super::DurableGenerationReceipt>, DurabilityError> {
        self.release_causal_history_source_native_with_hook_h0002(
            head,
            source,
            physical,
            causal,
            None,
            None,
            &mut super::publication_protocol::NoStoreFault,
        )
    }

    pub(super) fn release_causal_history_source_native_with_hook_h0002(
        &mut self,
        head: &RowlessRevisionCandidate,
        source: std::sync::Arc<dyn super::SourceIssuedCheckpointLineage457>,
        physical: &crate::DurablePhysicalCheckpointImage,
        causal: Option<&crate::DurableCausalCheckpoint416>,
        prepared_retry: Option<crate::store::RetryTransactionsH0008>,
        prepared_metadata: Option<&mut super::prepared_metadata_h0009::PreparedMetadataH0009>,
        hook: &mut impl super::publication_protocol::StoreFaultHook,
    ) -> Result<Option<super::DurableGenerationReceipt>, DurabilityError> {
        if self.durable_head != head.id() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "native causal-history release requires the exact durable head",
            });
        }
        if [causal, self.causal_checkpoint416.as_ref()]
            .into_iter()
            .flatten()
            .any(|candidate| {
                candidate
                    .images
                    .iter()
                    .any(|image| image.is_key_product1136())
            })
            && (self.causal_coverage_root != self.durable_head || !self.revision_effects.is_empty())
            && self
                .replay_cut_h0001
                .is_none_or(|proof| proof.target_revision() != head.id())
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "historical product release requires independently replayed cut authority",
            });
        }
        self.release_causal_history_with_publisher938(prepared_retry, |store| {
            if store.is_single_file() {
                store.rotate_single_file_source_native_inner572(
                    head,
                    source,
                    physical,
                    causal,
                    None,
                    prepared_metadata,
                    hook,
                )
            } else {
                store.rotate_checkpoint_source_native_inner460(
                    head,
                    source,
                    physical,
                    causal,
                    true,
                    None,
                    prepared_metadata,
                    hook,
                )
            }
        })
    }

    fn release_causal_history_with_publisher938(
        &mut self,
        prepared_retry: Option<crate::store::RetryTransactionsH0008>,
        publish: impl FnOnce(&mut Self) -> Result<super::DurableGenerationReceipt, DurabilityError>,
    ) -> Result<Option<super::DurableGenerationReceipt>, DurabilityError> {
        self.require_unreserved_causal_cut1089()?;
        if self.poisoned || self.streaming_checkpoint.is_some() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "causal-history release requires a healthy quiescent publisher",
            });
        }
        if !self.prepared_transactions.is_empty() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "causal-history release is blocked by unresolved prepared transactions",
            });
        }
        if !self.historical_epoch_anchors.is_empty() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "causal-history release is blocked by retained historical epoch authority",
            });
        }
        if self.causal_coverage_root == self.durable_head && self.revision_effects.is_empty() {
            return Ok(None);
        }
        // A release erases all local effect receipts; a retained remote adoption
        // still needs its exact local receipt for recovery and idempotent retry.
        if !self.checkpoint_adoptions568.is_empty() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "causal-history release is blocked by committed remote adoptions",
            });
        }
        let released_frontiers: crate::store::CausalFrontiersH0007 =
            [(self.durable_head, BTreeSet::new())].into_iter().collect();
        // Validate the proposed cut, not just intersection with removed effect
        // IDs: an empty source frontier is also a required revision boundary.
        for (_, envelope) in self.replication.effects_iter() {
            if !causal_prerequisites_for_replicated_effect(
                &released_frontiers,
                &self.replication,
                &envelope.effect,
            )
            .is_ok_and(|expected| expected == envelope.effect.prerequisites)
            {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "causal-history release would change a retained replicated causal cut",
                });
            }
        }
        // Verified native cuts supply the prepared persistent root. Other
        // release APIs retain their original synchronous preparation contract.
        let replacements = match prepared_retry {
            Some(root) => root,
            None => super::retry_history::prepare_retry_retirement_h0008(
                &self.committed_transactions,
                &self.revision_effects,
                self.causal_coverage_root,
            )?
            .into_root(),
        };
        // A genesis-root mixed source is retained only for live causal history.
        // Explicit retirement drops that same archive atomically with the ledger;
        // replay authority and pinned historical sources remain protected.
        let retired_mixed_archive = if self.early_source687.is_some()
            && self.initial_mixed_archive1225()
            && self.carrier_history_pins_h0018.is_empty()
            && self.retained_replay_origin_h0003()?.is_none()
        {
            self.certify_retained_initial_mixed_archive1225()?;
            self.early_source687.take()
        } else {
            None
        };
        let previous_retry = std::mem::replace(&mut self.committed_transactions, replacements);
        let previous_root = self.causal_coverage_root;
        let previous_effects = std::mem::take(&mut self.revision_effects);
        let previous_frontiers =
            std::mem::replace(&mut self.revision_effect_frontiers, released_frontiers);
        let previous_physical = self.physical_checkpoint.clone();
        self.causal_coverage_root = self.durable_head;
        let result = publish(self);
        if result.is_err() && !self.poisoned {
            self.physical_checkpoint = previous_physical;
            self.causal_coverage_root = previous_root;
            self.revision_effects = previous_effects;
            self.revision_effect_frontiers = previous_frontiers;
            if retired_mixed_archive.is_some() {
                self.early_source687 = retired_mixed_archive;
            }
            self.committed_transactions = previous_retry;
        }
        result.map(Some)
    }

    #[cfg(test)]
    pub(super) fn test_release_prepared_retry_h0008(
        &mut self,
        revision: &Revision,
        ledger: &super::replay_cut_h0001::PinnedCausalLedgerH0007,
        retry: &super::retry_history::PinnedRetryH0008,
        prepared: &super::retry_history::PreparedRetryRetirementH0008,
        hook: &mut impl super::publication_protocol::StoreFaultHook,
    ) -> Result<Option<super::DurableGenerationReceipt>, DurabilityError> {
        ledger.certify_current(self)?;
        retry.certify_current(self)?;
        self.release_causal_history_with_publisher938(Some(prepared.root().clone()), |store| {
            store.rotate_checkpoint_current_specs_with_hook(revision, hook)
        })
    }

    /// Certifies a primary predecessor chain without retaining the effects.
    /// Each durable target has at most one admitted primary predecessor. Floyd's
    /// two-pointer traversal detects a malformed cycle in constant extra space;
    /// the source is a terminal boundary and no evidence beyond it is used.
    pub fn has_complete_primary_lineage(
        &self,
        source: RevisionId,
        target: RevisionId,
    ) -> Result<bool, DurabilityError> {
        if source == target {
            return Ok(true);
        }
        let parent = |revision: RevisionId| -> Result<Option<RevisionId>, DurabilityError> {
            let Some(frontier) = self.revision_effect_frontiers.get(&revision) else {
                return Ok(None);
            };
            if frontier.len() != 1 {
                return Ok(None);
            }
            if revision == self.causal_coverage_root {
                return Ok(None);
            }
            let id = *frontier.first().expect("singleton frontier");
            let record = self
                .revision_effects
                .get(&id)
                .ok_or(DurabilityError::Protocol {
                    offset: 0,
                    reason: "durable revision frontier references a missing effect",
                })?;
            if record.target_revision != revision {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "durable revision frontier targets the wrong revision",
                });
            }
            Ok(Some(record.source_revision))
        };
        let mut slow = target;
        let mut fast = target;
        loop {
            slow = match parent(slow)? {
                Some(previous) => previous,
                None => return Ok(false),
            };
            if slow == source {
                return Ok(true);
            }
            for _ in 0..2 {
                if fast == source {
                    break;
                }
                fast = match parent(fast)? {
                    Some(previous) => previous,
                    None => return Ok(false),
                };
            }
            if slow == fast {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "durable revision transition lineage is cyclic",
                });
            }
        }
    }

    /// Returns the exact primary revision-transition chain from `target` back
    /// to `source`, newest transition first.
    ///
    /// This is a projection of the authoritative causal ledger, not a second
    /// history index. Every committed target revision owns exactly one local
    /// transition effect; following that effect's `source_revision` therefore
    /// recovers the same state-transition lineage without materializing or
    /// topologically validating the complete causal ideal at each endpoint.
    pub fn revision_transition_records_back_to(
        &self,
        source: RevisionId,
        target: RevisionId,
    ) -> Result<Option<Vec<std::sync::Arc<DurableRevisionEffectRecord>>>, DurabilityError> {
        self.revision_transition_records_back_to_in1053(source, target, std::alloc::Global)
    }

    pub fn revision_transition_records_back_to_in1053<A: std::alloc::Allocator>(
        &self,
        source: RevisionId,
        target: RevisionId,
        allocator: A,
    ) -> Result<Option<Vec<std::sync::Arc<DurableRevisionEffectRecord>, A>>, DurabilityError> {
        self.revision_transition_records_back_to_bounded1154(source, target, allocator, usize::MAX)
    }

    /// Capture at most the permitted number of shared causal records under the
    /// writer lock. Returning None grants no authority for an incomplete suffix.
    pub fn revision_transition_records_back_to_bounded1154<A: std::alloc::Allocator>(
        &self,
        source: RevisionId,
        target: RevisionId,
        allocator: A,
        max_records: usize,
    ) -> Result<Option<Vec<std::sync::Arc<DurableRevisionEffectRecord>, A>>, DurabilityError> {
        self.causal_history_read1237()
            .revision_transition_records_back_to_bounded1154(source, target, allocator, max_records)
    }

    pub fn certify_watch_forward_lineage934(
        &self,
        source: RevisionId,
        target: RevisionId,
    ) -> Result<Option<usize>, DurabilityError> {
        self.causal_history_read1237()
            .certify_watch_forward_lineage934(source, target)
    }

    pub fn watch_forward_page934(
        &self,
        source: RevisionId,
        target: RevisionId,
        limit: usize,
    ) -> Result<Option<Vec<std::sync::Arc<DurableRevisionEffectRecord>>>, DurabilityError> {
        self.causal_history_read1237()
            .watch_forward_page934(source, target, limit)
    }

    #[must_use]
    pub fn revision_effect_record(
        &self,
        id: RevisionEffectId,
    ) -> Option<&DurableRevisionEffectRecord> {
        self.revision_effects.get(&id).map(std::sync::Arc::as_ref)
    }

    #[must_use]
    pub fn revision_effect_frontier(
        &self,
        revision: RevisionId,
    ) -> Option<&BTreeSet<RevisionEffectId>> {
        self.revision_effect_frontiers.get(&revision)
    }

    pub fn revision_effect_ideal(
        &self,
        revision: RevisionId,
    ) -> Result<Option<RevisionEffectIdeal<DurableTransactionIntent>>, DurabilityError> {
        self.causal_history_read1237()
            .revision_effect_ideal(revision)
    }

    pub fn project_revision_effect_ideal639<T>(
        &self,
        revision: RevisionId,
        project: impl Fn(&DurableRevisionEffectRecord) -> T,
    ) -> Result<Option<Vec<T>>, DurabilityError> {
        self.causal_history_read1237()
            .project_revision_effect_ideal639(revision, project)
    }

    fn project_revision_effect_ideal_in1053<T, A: std::alloc::Allocator>(
        &self,
        revision: RevisionId,
        allocator: A,
        project: impl Fn(&std::sync::Arc<DurableRevisionEffectRecord>) -> T,
    ) -> Result<Option<Vec<T, A>>, DurabilityError> {
        self.causal_history_read1237()
            .project_revision_effect_ideal_in1053(revision, allocator, project)
    }

    /// Pin exactly the already validated causal ideal for a detached reader.
    /// A clone of the Arc does not duplicate or reissue the durable payload.
    pub fn pin_revision_effect_ideal1043(
        &self,
        revision: RevisionId,
    ) -> Result<
        Option<Vec<std::sync::Arc<DurableRevisionEffectRecord>, cfmd_allocator::HistoryAllocation>>,
        DurabilityError,
    > {
        let Some(records) = self.project_revision_effect_ideal_in1053(
            revision,
            cfmd_allocator::HistoryAllocation,
            std::sync::Arc::clone,
        )?
        else {
            return Ok(None);
        };
        if records
            .iter()
            .any(|record| record.target_revision > revision)
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "historical causal ideal contains a future effect",
            });
        }
        Ok(Some(records))
    }

    pub fn revision_effect_records_for_revision(
        &self,
        revision: RevisionId,
    ) -> Result<Option<Vec<std::sync::Arc<DurableRevisionEffectRecord>>>, DurabilityError> {
        self.causal_history_read1237()
            .revision_effect_records_for_revision(revision)
    }

    pub fn replicated_branch_effect_ideal(
        &self,
        branch: ReplicationBranchId,
    ) -> Result<Option<RevisionEffectIdeal<DurableTransactionIntent>>, DurabilityError> {
        let Some(head) = self.replication.branch_head(branch) else {
            return Ok(None);
        };
        let mut pending = vec![head.head_effect];
        let mut seen = BTreeSet::new();
        let mut events = Vec::new();
        while let Some(id) = pending.pop() {
            if !seen.insert(id) {
                continue;
            }
            let record = self
                .revision_effects
                .get(&id)
                .map(std::sync::Arc::as_ref)
                .or_else(|| self.replication.effect(id))
                .ok_or(DurabilityError::Protocol {
                    offset: 0,
                    reason: "replicated branch ideal references a missing causal effect",
                })?;
            pending.extend(record.prerequisites.iter().copied());
            events.push(RevisionEffect {
                id,
                prerequisites: record.prerequisites.clone(),
                payload: record.intent.clone(),
            });
        }
        RevisionEffectIdeal::new(events)
            .map(Some)
            .map_err(|_| DurabilityError::Protocol {
                offset: 0,
                reason: "replicated branch effect ledger is not a valid causal ideal",
            })
    }
}

#[cfg(test)]
mod cont1069_tests {
    use super::*;
    use kernel_model::{DatabaseState, Value};
    use kernel_schema::{Schema, SemanticContext, SemanticEnvironment};
    use kernel_types::{ClientTransactionId, SchemaRevisionId, SemanticEnvId, SemanticId};
    use std::sync::Arc;

    #[test]
    fn cont1069_receipt_reuse_requires_exact_canonical_record() {
        let registry = kernel_semantics::SemanticRegistry::default();
        let context = SemanticContext {
            schema: Schema::new(SchemaRevisionId::new(7)),
            environment: SemanticEnvironment::new(SemanticEnvId::new(9)),
        };
        let source = RevisionId::new(1);
        let target = RevisionId::new(2);
        let revision =
            Revision::build(target, &context, &registry, DatabaseState::default()).unwrap();
        let descriptor = DurableRevisionDescriptor::relation_data(
            ClientTransactionId::new(2),
            source,
            &revision,
            revision.semantic_revision(),
            vec![crate::DurableRelationMutation {
                relation: SemanticId::new(11),
                inserted: vec![vec![Value::I64(2)]],
                removed: Vec::new(),
                object_field_writes: Vec::new(),
                authorization: crate::DurableRelationAuthorization::default(),
            }],
            &registry,
        )
        .unwrap();
        let id = descriptor
            .revision_effect_id
            .unwrap_or(RevisionEffectId(descriptor.transaction_id.raw()));
        let mut baseline = crate::store::CausalEffectsH0007::default();
        let mut frontier = [(source, BTreeSet::new())].into_iter().collect();
        append_committed_revision_effect(&mut baseline, &mut frontier, &descriptor, None).unwrap();
        let expected = Arc::clone(&baseline[&id]);
        for variant in 0..4 {
            let mut wrong = expected.as_ref().clone();
            match variant {
                1 => {
                    wrong.prerequisites.insert(RevisionEffectId(99));
                }
                2 => {
                    wrong.id = RevisionEffectId(99);
                }
                3 => {
                    wrong.target_revision = RevisionId::new(3);
                }
                _ => {}
            }
            let pinned = Arc::new(wrong);
            let mut effects = crate::store::CausalEffectsH0007::default();
            let mut frontier = [(source, BTreeSet::new())].into_iter().collect();
            append_committed_revision_effect(
                &mut effects,
                &mut frontier,
                &descriptor,
                Some(&pinned),
            )
            .unwrap();
            assert_eq!(effects[&id], expected);
            assert_eq!(Arc::ptr_eq(&effects[&id], &pinned), variant == 0);
        }
    }
}

/// Borrowed read view of the existing causal authority. The backing roots can
/// belong to the live store or an immutable native group formation pin.
#[derive(Clone, Copy)]
pub struct CausalHistoryRead1237<'a> {
    pub(super) effects: &'a super::CausalEffectsH0007,
    pub(super) frontiers: &'a super::CausalFrontiersH0007,
    pub(super) coverage_root: RevisionId,
}
impl<'a> CausalHistoryRead1237<'a> {
    pub fn coverage_root(&self) -> RevisionId {
        self.coverage_root
    }

    /// A zero-copy, forward-order lineage check over the original durable frontier
    /// index. This deliberately rejects non-monotone revisions and interleaved
    /// forks: neither can be advertised as an ordered native Watch stream.
    /// Only the count is returned; no history DTOs or second authority are built.
    pub fn certify_watch_forward_lineage934(
        &self,
        source: RevisionId,
        target: RevisionId,
    ) -> Result<Option<usize>, DurabilityError> {
        if source < self.coverage_root || target < self.coverage_root {
            return Ok(None);
        }
        if source == target {
            return Ok(Some(0));
        }
        if source > target {
            return Ok(None);
        }
        let mut cursor = source;
        let mut count = 0_usize;
        for (&revision, frontier) in self
            .frontiers
            .iter_from_rank1103(
                self.frontiers.rank_before(&source)
                    + usize::from(self.frontiers.contains_key(&source)),
            )
            .take_while(|(revision, _)| **revision <= target)
        {
            if frontier.len() != 1 || revision == self.coverage_root {
                return Ok(None);
            }
            let id = *frontier.first().expect("singleton frontier");
            let record = self.effects.get(&id).ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "watch frontier references a missing original effect",
            })?;
            if record.source_revision != cursor
                || record.target_revision != revision
                || record.validate_identity().is_err()
            {
                return Ok(None);
            }
            cursor = revision;
            count = count.checked_add(1).ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "watch transition count exceeds addressable range",
            })?;
        }
        Ok((cursor == target).then_some(count))
    }

    /// Continue a previously certified forward lineage using no more than
    /// `limit` existing authoritative effects; the persistent rank cursor seeks from
    /// the exact cursor, so later pages never rewalk an earlier prefix.
    pub fn watch_forward_page934(
        &self,
        source: RevisionId,
        target: RevisionId,
        limit: usize,
    ) -> Result<Option<Vec<std::sync::Arc<DurableRevisionEffectRecord>>>, DurabilityError> {
        if source < self.coverage_root || target < self.coverage_root {
            return Ok(None);
        }
        if source == target {
            return Ok(Some(Vec::new()));
        }
        if source > target || limit == 0 {
            return Ok(None);
        }
        let mut cursor = source;
        let mut records = Vec::with_capacity(limit.min(128));
        for (&revision, frontier) in self
            .frontiers
            .iter_from_rank1103(
                self.frontiers.rank_before(&source)
                    + usize::from(self.frontiers.contains_key(&source)),
            )
            .take_while(|(revision, _)| **revision <= target)
        {
            if records.len() == limit {
                break;
            }
            if frontier.len() != 1 || revision == self.coverage_root {
                return Ok(None);
            }
            let id = *frontier.first().expect("singleton frontier");
            let record = self.effects.get(&id).ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "watch page references a missing original effect",
            })?;
            if record.source_revision != cursor
                || record.target_revision != revision
                || record.validate_identity().is_err()
            {
                return Ok(None);
            }
            records.push(std::sync::Arc::clone(record));
            cursor = revision;
        }
        Ok((!records.is_empty()).then_some(records))
    }

    /// Read the exact previously admitted finite migration suffix in
    /// one bounded cursor. Extra intervening frontiers still reject;
    /// this is not a trusted scan through the lease's effect IDs alone.
    pub fn watch_exact_migration_suffix1403(
        &self,
        source: RevisionId,
        target: RevisionId,
        max_records: usize,
        admitted: impl ExactSizeIterator<Item = (RevisionId, RevisionId, RevisionEffectId)>,
    ) -> Result<Option<Vec<std::sync::Arc<DurableRevisionEffectRecord>>>, DurabilityError> {
        let len = admitted.len();
        if source < self.coverage_root || target < source || len > max_records {
            return Ok(None);
        }
        if source == target {
            return Ok((len == 0).then(Vec::new));
        }
        if len == 0 {
            return Ok(None);
        }
        let start = self
            .frontiers
            .rank_before(&source)
            .checked_add(usize::from(self.frontiers.contains_key(&source)))
            .ok_or(DurabilityError::PayloadTooLarge)?;
        let mut frontiers = self.frontiers.iter_from_rank1103(start);
        let mut records = Vec::new();
        records
            .try_reserve_exact(len)
            .map_err(|_| DurabilityError::PayloadTooLarge)?;
        let mut cursor = source;
        for (src, tgt, id) in admitted {
            let Some((&revision, frontier)) = frontiers.next() else {
                return Ok(None);
            };
            if src != cursor
                || tgt != revision
                || tgt <= src
                || tgt > target
                || frontier.len() != 1
                || frontier.first() != Some(&id)
            {
                return Ok(None);
            }
            let record = self.effects.get(&id).ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "watch page references a missing original effect",
            })?;
            if record.id != id
                || record.source_revision != src
                || record.target_revision != tgt
                || record.validate_identity().is_err()
            {
                return Ok(None);
            }
            records.push(std::sync::Arc::clone(record));
            cursor = tgt;
        }
        if cursor != target
            || records.len() != len
            || frontiers
                .next()
                .is_some_and(|(revision, _)| *revision <= target)
        {
            return Ok(None);
        }
        Ok(Some(records))
    }

    pub fn revision_effect_ideal(
        &self,
        revision: RevisionId,
    ) -> Result<Option<RevisionEffectIdeal<DurableTransactionIntent>>, DurabilityError> {
        let Some(frontier) = self.frontiers.get(&revision) else {
            return Ok(None);
        };
        let boundary =
            self.frontiers
                .get(&self.coverage_root)
                .ok_or(DurabilityError::Protocol {
                    offset: 0,
                    reason: "relative causal ideal is missing its coverage root",
                })?;
        let mut pending = frontier.iter().copied().collect::<Vec<_>>();
        let mut seen = BTreeSet::new();
        let mut events = Vec::new();
        while let Some(id) = pending.pop() {
            if boundary.contains(&id) {
                continue;
            }
            if !seen.insert(id) {
                continue;
            }
            let record = self.effects.get(&id).ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "durable revision frontier references a missing effect",
            })?;
            let payload = record.intent.clone();
            pending.extend(record.prerequisites.iter().copied());
            events.push(RevisionEffect {
                id,
                prerequisites: record.prerequisites.difference(boundary).copied().collect(),
                payload,
            });
        }
        RevisionEffectIdeal::new(events)
            .map(Some)
            .map_err(|_| DurabilityError::Protocol {
                offset: 0,
                reason: "durable revision effect ledger is not a valid causal ideal",
            })
    }

    /// Traverse a canonical causal ideal using borrowed immutable ledger records.
    /// Only IDs and dependency edges are allocated for validation; durable
    /// client intents, change payloads and WAL frames are never cloned.
    /// The projection executes after exact closure and DAG validation.
    pub fn project_revision_effect_ideal639<T>(
        &self,
        revision: RevisionId,
        project: impl Fn(&DurableRevisionEffectRecord) -> T,
    ) -> Result<Option<Vec<T>>, DurabilityError> {
        self.project_revision_effect_ideal_in1053(revision, std::alloc::Global, |record| {
            project(record)
        })
    }

    fn project_revision_effect_ideal_in1053<T, A: std::alloc::Allocator>(
        &self,
        revision: RevisionId,
        allocator: A,
        project: impl Fn(&std::sync::Arc<DurableRevisionEffectRecord>) -> T,
    ) -> Result<Option<Vec<T, A>>, DurabilityError> {
        let Some(frontier) = self.frontiers.get(&revision) else {
            return Ok(None);
        };
        let boundary =
            self.frontiers
                .get(&self.coverage_root)
                .ok_or(DurabilityError::Protocol {
                    offset: 0,
                    reason: "relative borrowed causal ideal has no coverage boundary",
                })?;
        if frontier.len() <= 1 {
            let mut chain = Vec::new_in(cfmd_allocator::HistoryScratchAllocation);
            let mut current = frontier.first().copied();
            let mut child_revision = None;
            let mut linear = true;
            while let Some(id) = current {
                if boundary.contains(&id) {
                    break;
                }
                let record = self.effects.get(&id).ok_or(DurabilityError::Protocol {
                    offset: 0,
                    reason: "borrowed causal ideal references a missing effect",
                })?;
                record
                    .validate_identity()
                    .map_err(|_| DurabilityError::Protocol {
                        offset: 0,
                        reason: "borrowed causal ideal has invalid canonical effect identity",
                    })?;
                // Strictly descending revisions establish acyclicity without a visited map.
                if child_revision.is_some_and(|child| record.target_revision >= child) {
                    linear = false;
                    break;
                }
                let mut parents = record.prerequisites.difference(boundary);
                current = parents.next().copied();
                if parents.next().is_some() {
                    linear = false;
                    break;
                }
                chain.push(record);
                child_revision = Some(record.target_revision);
            }
            if linear {
                let mut ordered = Vec::with_capacity_in(chain.len(), allocator);
                ordered.extend(chain.into_iter().rev().map(project));
                return Ok(Some(ordered));
            }
        }
        let mut pending =
            Vec::with_capacity_in(frontier.len(), cfmd_allocator::HistoryScratchAllocation);
        pending.extend(frontier.iter().copied());
        let mut records =
            BTreeMap::<RevisionEffectId, &std::sync::Arc<DurableRevisionEffectRecord>>::new();
        while let Some(id) = pending.pop() {
            if boundary.contains(&id) || records.contains_key(&id) {
                continue;
            }
            let record = self.effects.get(&id).ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "borrowed causal ideal references a missing effect",
            })?;
            record
                .validate_identity()
                .map_err(|_| DurabilityError::Protocol {
                    offset: 0,
                    reason: "borrowed causal ideal has invalid canonical effect identity",
                })?;
            pending.extend(record.prerequisites.iter().copied());
            records.insert(id, record);
        }
        let mut prerequisites = BTreeMap::new();
        let mut successors = Vec::new_in(cfmd_allocator::HistoryScratchAllocation);
        for (&id, record) in &records {
            prerequisites.insert(id, record.prerequisites.difference(boundary).count());
            for prerequisite in record.prerequisites.difference(boundary) {
                if !records.contains_key(prerequisite) {
                    return Err(DurabilityError::Protocol {
                        offset: 0,
                        reason: "borrowed causal ideal has incomplete dependency closure",
                    });
                }
                successors.push((*prerequisite, id));
            }
        }
        successors.sort_unstable();
        let mut ready = prerequisites
            .iter()
            .filter_map(|(&id, &count)| (count == 0).then_some(id))
            .collect::<BTreeSet<_>>();
        let mut ordered = Vec::with_capacity_in(records.len(), allocator);
        while let Some(id) = ready.pop_first() {
            prerequisites.remove(&id);
            ordered.push(project(records[&id]));
            let first = successors.partition_point(|(parent, _)| *parent < id);
            for (_, dependent) in successors[first..]
                .iter()
                .take_while(|(parent, _)| *parent == id)
            {
                let count = prerequisites
                    .get_mut(dependent)
                    .expect("causal successor waits for its recorded predecessor");
                *count -= 1;
                if *count == 0 {
                    ready.insert(*dependent);
                }
            }
        }
        if !prerequisites.is_empty() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "borrowed causal ideal contains a dependency cycle",
            });
        }
        Ok(Some(ordered))
    }

    /// Returns the exact durable effect records in one revision's causal ideal.
    ///
    /// This is a projection over the existing causal ledger, not a second history
    /// authority. Every returned record has already passed the same ideal closure
    /// validation used by `revision_effect_ideal`.
    pub fn revision_effect_records_for_revision(
        &self,
        revision: RevisionId,
    ) -> Result<Option<Vec<std::sync::Arc<DurableRevisionEffectRecord>>>, DurabilityError> {
        let Some(ideal) = self.revision_effect_ideal(revision)? else {
            return Ok(None);
        };
        let mut records = Vec::with_capacity(ideal.events().len());
        for id in ideal.events().keys() {
            let record = self.effects.get(id).ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "durable revision ideal references a missing effect record",
            })?;
            records.push(std::sync::Arc::clone(record));
        }
        Ok(Some(records))
    }

    pub fn revision_effect_record(
        &self,
        id: RevisionEffectId,
    ) -> Option<&'a DurableRevisionEffectRecord> {
        self.effects.get(&id).map(std::sync::Arc::as_ref)
    }
    pub fn revision_effect_frontier(
        &self,
        revision: RevisionId,
    ) -> Option<&'a BTreeSet<RevisionEffectId>> {
        self.frontiers.get(&revision)
    }
    pub fn revision_transition_records_back_to_in1053<A: std::alloc::Allocator>(
        &self,
        source: RevisionId,
        target: RevisionId,
        allocator: A,
    ) -> Result<Option<Vec<std::sync::Arc<DurableRevisionEffectRecord>, A>>, DurabilityError> {
        self.revision_transition_records_back_to_bounded1154(source, target, allocator, usize::MAX)
    }
    fn revision_transition_records_back_to_bounded1154<A: std::alloc::Allocator>(
        &self,
        source: RevisionId,
        target: RevisionId,
        allocator: A,
        max_records: usize,
    ) -> Result<Option<Vec<std::sync::Arc<DurableRevisionEffectRecord>, A>>, DurabilityError> {
        if source == target {
            return Ok(Some(Vec::new_in(allocator)));
        }
        let mut cursor = target;
        let mut seen = BTreeSet::new();
        let mut records = Vec::new_in(allocator);
        while cursor != source {
            if records.len() == max_records {
                return Ok(None);
            }
            if !seen.insert(cursor) {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "durable revision transition lineage is cyclic",
                });
            }
            let Some(frontier) = self.frontiers.get(&cursor) else {
                return Ok(None);
            };
            if frontier.len() != 1 || cursor == self.coverage_root {
                return Ok(None);
            }
            let id = *frontier.first().expect("singleton frontier");
            let record = self.effects.get(&id).ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "durable revision frontier references a missing effect",
            })?;
            if record.target_revision != cursor {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "durable revision frontier targets the wrong revision",
                });
            }
            records.push(std::sync::Arc::clone(record));
            cursor = record.source_revision;
        }
        Ok(Some(records))
    }
}
impl DurableRevisionStore {
    pub fn causal_history_read1237(&self) -> CausalHistoryRead1237<'_> {
        CausalHistoryRead1237 {
            effects: &self.revision_effects,
            frontiers: &self.revision_effect_frontiers,
            coverage_root: self.causal_coverage_root,
        }
    }
}
