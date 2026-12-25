use std::collections::{BTreeMap, BTreeSet};

use kernel_change::RevisionEffectId;
use kernel_revision::Revision;
use kernel_types::ClientTransactionId;

use super::DurableGenerationReceipt;
use super::DurableRevisionStore;
use super::publication_protocol::{NoStoreFault, StoreFaultHook};
use crate::domain::{
    DurableClientIntent, DurableCommittedTransaction, DurableTransactionKey, IdempotencyEpoch,
};
use crate::runtime::{DurabilityError, DurableTransactionOutcome};
use crate::wal_payload::IntentSealRecord;

/// A read-only native retry cut. Existing immutable COW roots survive even
/// if append/expiry publishes a new map while exact client payloads compare.
pub struct PinnedGroupRetryAuthority1275 {
    committed: crate::store::RetryTransactionsH0008,
    retired: crate::store::RetiredRetryKeysH0008,
    epoch: IdempotencyEpoch,
    floor: IdempotencyEpoch,
}

fn retry_identity1275<'a>(
    committed: &'a crate::store::RetryTransactionsH0008,
    retired: &crate::store::RetiredRetryKeysH0008,
    epoch: IdempotencyEpoch,
    floor: IdempotencyEpoch,
    transaction: ClientTransactionId,
) -> Result<Option<&'a DurableCommittedTransaction>, ()> {
    let key = DurableTransactionKey::new(epoch, transaction);
    if epoch < floor || retired.contains(&key) {
        return Err(());
    }
    Ok(committed.get(&key))
}

impl PinnedGroupRetryAuthority1275 {
    /// Err means the key expired at this exact cut, not an unknown intent.
    pub fn identity1275(
        &self,
        transaction: ClientTransactionId,
    ) -> Result<Option<&DurableCommittedTransaction>, ()> {
        retry_identity1275(
            &self.committed,
            &self.retired,
            self.epoch,
            self.floor,
            transaction,
        )
    }
}

impl DurableRevisionStore {
    /// Atomically retires a no-revision satisfied-intent retry key without
    /// advancing its idempotency epoch or invalidating other exact retries.
    /// The causal/history ownership preflight is intentionally exhaustive for
    /// this bounded case; migration effects require the separate selective cut.
    pub fn retire_satisfied_intent_retry744(
        &mut self,
        revision: &Revision,
        key: DurableTransactionKey,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        self.retire_satisfied_intent_retry_with_hook744(revision, key, &mut NoStoreFault)
    }

    fn retire_satisfied_intent_retry_with_hook744(
        &mut self,
        revision: &Revision,
        key: DurableTransactionKey,
        hook: &mut impl StoreFaultHook,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        let invalid = || DurabilityError::Protocol {
            offset: 0,
            reason: "satisfied retry key is not independently releasable",
        };
        if self.poisoned
            || self.streaming_checkpoint.is_some()
            || revision.id() != self.durable_head
            || !self.prepared_transactions.is_empty()
            || key.epoch < self.minimum_retry_epoch
            || key.epoch > self.current_idempotency_epoch
            || self.retired_retry_keys744.contains(&key)
            || self
                .committed_transactions
                .get(&key)
                .is_none_or(|committed| {
                    committed.shared_effect().is_some()
                        || committed.target_revision() != self.durable_head
                })
            || !self.revision_effects.is_empty()
            || !self.migration_complements.is_empty()
            || !self.historical_epoch_anchors.is_empty()
            || !self.portable_historical_epochs.is_empty()
            || self.early_source687.is_some()
            || self.causal_checkpoint416.is_some()
            || !self.checkpoint_adoptions568.is_empty()
            || self.replication.has_retention_dependents734()
            || self
                .checkpoint_realization
                .as_ref()
                .is_some_and(|root| !root.historical_roots().is_empty())
        {
            return Err(invalid());
        }
        let original = self
            .committed_transactions
            .remove(&key)
            .ok_or_else(invalid)?;
        self.retired_retry_keys744.insert(key);
        let result = self.rotate_checkpoint_current_specs_with_hook(revision, hook);
        if result.is_err() && !self.poisoned {
            self.retired_retry_keys744.remove(&key);
            self.committed_transactions.insert(key, original);
        }
        result
    }

    /// Durably records that an exact client intent is already satisfied by the
    /// current semantic head without creating a synthetic revision.
    ///
    /// The WAL seal is retry authority only: it does not advance `durable_head`,
    /// allocate a revision effect, or enter semantic history.
    pub fn durably_seal_satisfied_client_intent(
        &mut self,
        transaction_id: ClientTransactionId,
        intent: DurableClientIntent,
    ) -> Result<super::DurableSatisfiedIntentSealOutcome, DurabilityError> {
        if self.poisoned {
            return Err(DurabilityError::Poisoned);
        }
        let key = DurableTransactionKey::new(self.current_idempotency_epoch, transaction_id);
        if self.retired_retry_keys744.contains(&key) {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "transaction retry identity has been retired",
            });
        }
        if let Some(existing) = self.committed_transactions.get(&key) {
            if existing.same_sealed_intent(&intent) {
                return Ok(super::DurableSatisfiedIntentSealOutcome::AlreadySealed {
                    revision: existing.target_revision(),
                });
            }
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "transaction retry key already committed to another exact intent",
            });
        }
        if self
            .prepared_transactions
            .descriptor_by_retry_key(key)
            .is_some()
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "transaction retry key already belongs to prepared descriptor",
            });
        }

        let committed = DurableCommittedTransaction::from_client_intent(self.durable_head, intent);
        let record = IntentSealRecord {
            key,
            committed: committed.clone(),
        };
        self.wal
            .seal(&record)
            .inspect_err(|_| self.poisoned = true)?;
        self.wal
            .durability_barrier()
            .inspect_err(|_| self.poisoned = true)?;
        self.barrier_streaming_shadow();
        self.committed_transactions.insert(key, committed);
        self.advance_external_freshness_wal()?;
        Ok(super::DurableSatisfiedIntentSealOutcome::Sealed {
            revision: self.durable_head,
        })
    }

    /// A positive cut always yields committed, conflict or expired when
    /// resolved against these original transaction coordinates. A negative
    /// cut stays with the caller's live authority for fresh publication.
    pub fn pin_native_group_retry_if_known1275(
        &self,
        transactions: &[ClientTransactionId],
    ) -> Option<PinnedGroupRetryAuthority1275> {
        if transactions.iter().all(|&id| {
            matches!(
                retry_identity1275(
                    &self.committed_transactions,
                    &self.retired_retry_keys744,
                    self.current_idempotency_epoch,
                    self.minimum_retry_epoch,
                    id
                ),
                Ok(None)
            )
        }) {
            return None;
        }
        Some(PinnedGroupRetryAuthority1275 {
            committed: self.committed_transactions.clone(),
            retired: self.retired_retry_keys744.clone(),
            epoch: self.current_idempotency_epoch,
            floor: self.minimum_retry_epoch,
        })
    }

    #[must_use]
    pub fn transaction_outcome(
        &self,
        transaction_id: ClientTransactionId,
    ) -> DurableTransactionOutcome {
        self.transaction_outcome_at(self.current_idempotency_epoch, transaction_id)
    }

    #[must_use]
    pub fn transaction_outcome_at(
        &self,
        epoch: IdempotencyEpoch,
        transaction_id: ClientTransactionId,
    ) -> DurableTransactionOutcome {
        match retry_identity1275(
            &self.committed_transactions,
            &self.retired_retry_keys744,
            epoch,
            self.minimum_retry_epoch,
            transaction_id,
        ) {
            Ok(None) => DurableTransactionOutcome::Unknown,
            Ok(Some(intent)) => DurableTransactionOutcome::Committed {
                target_revision: intent.target_revision(),
            },
            Err(()) => DurableTransactionOutcome::RetryHistoryExpired,
        }
    }

    /// A retry of an adopted remote effect must match its single committed
    /// local causal receipt, including after checkpoint compaction.
    #[must_use]
    pub fn certify_committed_remote_adoption569(
        &self,
        transaction_id: ClientTransactionId,
        target_revision: kernel_types::RevisionId,
        adoption: crate::DurableRemoteAdoption566,
    ) -> bool {
        let Some(committed) = self.transaction_intent(transaction_id) else {
            return false;
        };
        if committed.target_revision() != target_revision {
            return false;
        }
        let Some(certificate) = self.checkpoint_adoptions568.get(&adoption.remote_effect) else {
            return false;
        };
        if certificate.branch != adoption.branch || certificate.target_revision != target_revision {
            return false;
        }
        self.revision_effect_record(certificate.local_effect)
            .is_some_and(|record| {
                record.transaction_id == transaction_id && record.target_revision == target_revision
            })
    }

    #[must_use]
    pub fn transaction_intent(
        &self,
        transaction_id: ClientTransactionId,
    ) -> Option<&DurableCommittedTransaction> {
        self.transaction_intent_at(self.current_idempotency_epoch, transaction_id)
    }

    #[must_use]
    pub fn transaction_intent_at(
        &self,
        epoch: IdempotencyEpoch,
        transaction_id: ClientTransactionId,
    ) -> Option<&DurableCommittedTransaction> {
        retry_identity1275(
            &self.committed_transactions,
            &self.retired_retry_keys744,
            epoch,
            self.minimum_retry_epoch,
            transaction_id,
        )
        .ok()
        .flatten()
    }

    #[must_use]
    pub const fn current_idempotency_epoch(&self) -> IdempotencyEpoch {
        self.current_idempotency_epoch
    }

    #[must_use]
    pub const fn minimum_retry_epoch(&self) -> IdempotencyEpoch {
        self.minimum_retry_epoch
    }

    pub fn advance_idempotency_epoch(
        &mut self,
        next: IdempotencyEpoch,
    ) -> Result<(), DurabilityError> {
        if next <= self.current_idempotency_epoch {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "idempotency epoch must advance monotonically",
            });
        }
        self.current_idempotency_epoch = next;
        Ok(())
    }

    pub fn expire_retry_history_before(
        &mut self,
        minimum: IdempotencyEpoch,
    ) -> Result<usize, DurabilityError> {
        if minimum < self.minimum_retry_epoch || minimum > self.current_idempotency_epoch {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "retry-history watermark is outside the active epoch range",
            });
        }
        let before = self.committed_transactions.len();
        self.committed_transactions
            .retain(|key, _| key.epoch >= minimum);
        self.retired_retry_keys744
            .retain(|key| key.epoch >= minimum);
        self.minimum_retry_epoch = minimum;
        Ok(before - self.committed_transactions.len())
    }
}

/// The two disjoint views of one canonical retry authority for a mixed
/// migration-retention cut. Retired keys carry no client intent or complement.
/// Their membership is necessary to distinguish expired retries from unused
/// keys in a retained idempotency epoch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct SelectiveRetryProjection744 {
    pub committed: crate::store::RetryTransactionsH0008,
    pub retired: crate::store::RetiredRetryKeysH0008,
    pub expired_effects: Vec<RevisionEffectId>,
    pub retained_effects: Vec<RevisionEffectId>,
}

impl DurableRevisionStore {
    /// Issues the exact retry transformation for the source-audited partition.
    /// It is consumed only by a future atomic sanitized checkpoint publisher;
    /// no retry or causal authority is mutated by this call.
    pub(super) fn issue_selective_retry_projection744(
        &mut self,
        revision: &Revision,
        retention_epoch: u64,
    ) -> Result<SelectiveRetryProjection744, DurabilityError> {
        let invalid = || DurabilityError::Protocol {
            offset: 0,
            reason: "retained retry authority is not an exact selective partition",
        };
        let partition = self.audit_selective_retention_boundary736(revision, retention_epoch)?;
        let mut committed = self.committed_transactions.clone();
        let mut retired = self.retired_retry_keys744.clone();
        for id in &partition.expired_prefix {
            let effect = self.revision_effects.get(id).ok_or_else(invalid)?;
            let key = DurableTransactionKey::new(effect.transaction_epoch, effect.transaction_id);
            let original = committed.remove(&key).ok_or_else(invalid)?;
            if original
                .shared_effect()
                .is_none_or(|bound| bound.as_ref() != effect.as_ref())
                || !retired.insert(key)
            {
                return Err(invalid());
            }
        }
        if committed.len() != partition.retained_suffix.len() {
            return Err(invalid());
        }
        for id in &partition.retained_suffix {
            let effect = self.revision_effects.get(id).ok_or_else(invalid)?;
            let key = DurableTransactionKey::new(effect.transaction_epoch, effect.transaction_id);
            if retired.contains(&key)
                || committed.get(&key).is_none_or(|entry| {
                    entry
                        .shared_effect()
                        .is_none_or(|bound| bound.as_ref() != effect.as_ref())
                })
            {
                return Err(invalid());
            }
        }
        Ok(SelectiveRetryProjection744 {
            committed,
            retired,
            expired_effects: partition.expired_prefix,
            retained_effects: partition.retained_suffix,
        })
    }
}

#[cfg(test)]
impl DurableRevisionStore {
    pub(super) fn test_retire_satisfied_intent_retry_with_hook744(
        &mut self,
        revision: &Revision,
        key: DurableTransactionKey,
        hook: &mut impl StoreFaultHook,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        self.retire_satisfied_intent_retry_with_hook744(revision, key, hook)
    }
}

/// The one replacement root and exact retirement work, with unchanged pages
/// shared with the captured ledger. Never persists a second retry authority.
pub(super) struct PreparedRetryRetirementH0008 {
    root: crate::store::RetryTransactionsH0008,
    pub(super) examined: u64,
    pub(super) sealed: u64,
}

impl PreparedRetryRetirementH0008 {
    pub(super) fn root(&self) -> &crate::store::RetryTransactionsH0008 {
        &self.root
    }
    pub(super) fn into_root(self) -> crate::store::RetryTransactionsH0008 {
        self.root
    }
}

/// Build the replacement root from an admitted immutable ledger. The caller
/// must check the captured retry/causal roots before installing this result.
pub(super) fn prepare_retry_retirement_h0008(
    committed: &crate::store::RetryTransactionsH0008,
    effects: &crate::store::CausalEffectsH0007,
    floor: kernel_types::RevisionId,
) -> Result<PreparedRetryRetirementH0008, DurabilityError> {
    let _phase = cfmd_allocator::AllocationPhase::start("h0008_prepare_retry_retirement");
    let mut updates = Vec::new_in(cfmd_allocator::MetadataAllocation);
    for (key, entry) in committed {
        if let Some(effect) = entry.shared_effect() {
            if effect.transaction_epoch != key.epoch
                || effect.transaction_id != key.transaction_id
                || effect.target_revision != entry.target_revision()
                || effect.validate_identity().is_err()
                || effects
                    .get(&effect.id)
                    .is_some_and(|current| current.as_ref() != effect.as_ref())
                || (effect.target_revision > floor && !effects.contains_key(&effect.id))
            {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "retry owner differs from committed causal authority at release",
                });
            }
            updates.push((*key, entry.retire_effect_h0002()?));
        }
    }
    let mut root = committed.clone();
    if !root.upsert_sorted_by1064(&updates, |_, _, value| value.clone()) {
        return Err(DurabilityError::PayloadTooLarge);
    }
    Ok(PreparedRetryRetirementH0008 {
        root,
        examined: u64::try_from(committed.len()).map_err(|_| DurabilityError::PayloadTooLarge)?,
        sealed: u64::try_from(updates.len()).map_err(|_| DurabilityError::PayloadTooLarge)?,
    })
}

#[derive(Clone)]
pub(super) struct PinnedRetryH0008 {
    committed: crate::store::RetryTransactionsH0008,
    retired: crate::store::RetiredRetryKeysH0008,
    epoch: IdempotencyEpoch,
    floor: IdempotencyEpoch,
}

impl PinnedRetryH0008 {
    pub(super) fn capture(store: &DurableRevisionStore) -> Self {
        Self {
            committed: store.committed_transactions.clone(),
            retired: store.retired_retry_keys744.clone(),
            epoch: store.current_idempotency_epoch,
            floor: store.minimum_retry_epoch,
        }
    }

    pub(super) fn certify_current(
        &self,
        store: &DurableRevisionStore,
    ) -> Result<(), DurabilityError> {
        if !self
            .committed
            .shares_root_with(&store.committed_transactions)
            || !self.retired.shares_root_with(&store.retired_retry_keys744)
            || self.epoch != store.current_idempotency_epoch
            || self.floor != store.minimum_retry_epoch
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "verified replay cut differs from current retry authority",
            });
        }
        Ok(())
    }

    pub(super) fn metadata_epoch_h0009(
        &self,
    ) -> (
        IdempotencyEpoch,
        IdempotencyEpoch,
        crate::store::RetiredRetryKeysH0008,
    ) {
        (self.epoch, self.floor, self.retired.clone())
    }

    pub(super) fn prepare_retirement(
        &self,
        effects: &crate::store::CausalEffectsH0007,
        floor: kernel_types::RevisionId,
    ) -> Result<PreparedRetryRetirementH0008, DurabilityError> {
        prepare_retry_retirement_h0008(&self.committed, effects, floor)
    }
}
