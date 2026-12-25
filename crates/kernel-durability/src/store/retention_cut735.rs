use std::collections::{BTreeMap, BTreeSet};

use kernel_change::RevisionEffectId;
use kernel_lens::ComplementRetention;
use kernel_revision::Revision;
use kernel_types::RevisionId;

use super::publication_protocol::{NoStoreFault, StoreFaultHook};
use super::{DurableGenerationReceipt, DurableRevisionStore};
use crate::domain::{DurableTransactionIntent, DurableTransactionKey, IdempotencyEpoch};
use crate::runtime::DurabilityError;

impl DurableRevisionStore {
    /// Atomically expires a complete, dependency-closed causal chain of
    /// migrations. No effect or retry identity is removed selectively: if a
    /// legitimate foreign owner survives, the entire cut is refused.
    pub fn release_complete_migration_chain_retention735(
        &mut self,
        revision: &Revision,
        retention_epoch: u64,
        next_retry_epoch: IdempotencyEpoch,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        self.release_complete_migration_chain_retention_with_hook735(
            revision,
            retention_epoch,
            next_retry_epoch,
            &mut NoStoreFault,
        )
    }

    pub(super) fn release_complete_migration_chain_retention_with_hook735(
        &mut self,
        revision: &Revision,
        retention_epoch: u64,
        next_retry_epoch: IdempotencyEpoch,
        hook: &mut impl StoreFaultHook,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        self.require_unreserved_causal_cut1089()?;
        let invalid = || DurabilityError::Protocol {
            offset: 0,
            reason: "retention chain is not complete, due, or exclusively owned",
        };
        let count = self.revision_effects.len();
        if self.poisoned
            || self.streaming_checkpoint.is_some()
            || revision.id() != self.durable_head
            || next_retry_epoch <= self.current_idempotency_epoch
            || !self.prepared_transactions.is_empty()
            || count == 0
            || self.migration_complements.len() != count
            || self.historical_epoch_anchors.len() != count
            || self.committed_transactions.len() != count
            || !self.checkpoint_adoptions568.is_empty()
            || self.causal_checkpoint416.is_some()
            || self.replication.has_retention_dependents734()
            || self
                .portable_historical_epochs
                .keys()
                .any(|key| !self.revision_effects.contains_key(key))
            || self
                .checkpoint_realization
                .as_ref()
                .is_some_and(|physical| {
                    physical
                        .historical_roots()
                        .keys()
                        .any(|key| !self.revision_effects.contains_key(key))
                })
        {
            return Err(invalid());
        }

        let mut expected_frontiers = crate::store::CausalFrontiersH0007::default();
        expected_frontiers.insert(self.causal_coverage_root, BTreeSet::new());
        let mut revision_cursor = self.causal_coverage_root;
        let mut parent = None;
        let mut visited = BTreeSet::new();
        let mut seen_keys = BTreeSet::new();
        for complement in &self.migration_complements {
            complement.validate().map_err(|_| invalid())?;
            if matches!(
                complement.retention,
                ComplementRetention::Forever | ComplementRetention::ExternalArchive(_)
            ) || (!complement.released
                && !complement.release_is_due(revision.id(), retention_epoch))
            {
                return Err(invalid());
            }
            let candidates = self
                .revision_effects
                .values()
                .filter(|effect| effect.source_revision == revision_cursor)
                .collect::<Vec<_>>();
            let [effect] = candidates.as_slice() else {
                return Err(invalid());
            };
            if !visited.insert(effect.id) || effect.prerequisites != parent.into_iter().collect() {
                return Err(invalid());
            }
            let Some(anchor) = self.historical_epoch_anchors.get(&effect.id) else {
                return Err(invalid());
            };
            let DurableTransactionIntent::SchemaMigration {
                migration_complement,
                ..
            } = &effect.intent
            else {
                return Err(invalid());
            };
            let key = DurableTransactionKey::new(effect.transaction_epoch, effect.transaction_id);
            let Some(committed) = self.committed_transactions.get(&key) else {
                return Err(invalid());
            };
            if !seen_keys.insert(key)
                || effect.validate_identity().is_err()
                || anchor.effect_id != effect.id
                || anchor.source_revision != effect.source_revision
                || anchor.source_schema != complement.source_schema
                || migration_complement.source_schema != complement.source_schema
                || migration_complement.target_schema != complement.target_schema
                || migration_complement.lens_spec != complement.lens_spec
                || migration_complement.semantic_pins != complement.semantic_pins
                || migration_complement.encoding_version != complement.encoding_version
                || migration_complement.retention != complement.retention
                || (!complement.released
                    && migration_complement.local_complement != complement.local_complement)
                || committed.target_revision() != effect.target_revision
                || committed
                    .shared_effect()
                    .is_none_or(|original| original.as_ref() != effect.as_ref())
            {
                return Err(invalid());
            }
            revision_cursor = effect.target_revision;
            parent = Some(effect.id);
            expected_frontiers.insert(revision_cursor, BTreeSet::from([effect.id]));
        }
        if revision_cursor != self.durable_head
            || visited.len() != count
            || expected_frontiers != self.revision_effect_frontiers
            || self
                .migration_complements
                .last()
                .is_none_or(|last| last.target_schema != revision.semantic_revision().schema)
        {
            return Err(invalid());
        }

        let previous_complements = self.migration_complements.clone();
        let previous_anchors = self.historical_epoch_anchors.clone();
        let previous_portable = self.portable_historical_epochs.clone();
        let previous_realization = self.checkpoint_realization.clone();
        let previous_committed = self.committed_transactions.clone();
        let previous_effects = self.revision_effects.clone();
        let previous_frontiers = self.revision_effect_frontiers.clone();
        let previous_coverage = self.causal_coverage_root;
        let previous_retry_epoch = self.current_idempotency_epoch;
        let previous_retry_minimum = self.minimum_retry_epoch;

        for index in 0..self.migration_complements.len() {
            self.migration_complements
                .get_mut(index)
                .expect("live complement")
                .release_if_due(revision.id(), retention_epoch);
        }
        self.historical_epoch_anchors = Default::default();
        self.portable_historical_epochs.clear();
        if let Some(realization) = &mut self.checkpoint_realization {
            for id in &visited {
                realization.release_historical_root(*id);
            }
        }
        self.committed_transactions = Default::default();
        self.current_idempotency_epoch = next_retry_epoch;
        self.minimum_retry_epoch = next_retry_epoch;
        self.causal_coverage_root = self.durable_head;
        self.revision_effects = Default::default();
        self.revision_effect_frontiers = Default::default();
        self.revision_effect_frontiers
            .insert(self.durable_head, BTreeSet::new());

        let result = self.rotate_checkpoint_current_specs_with_hook(revision, hook);
        if result.is_err() && !self.poisoned {
            self.migration_complements = previous_complements;
            self.historical_epoch_anchors = previous_anchors;
            self.portable_historical_epochs = previous_portable;
            self.checkpoint_realization = previous_realization;
            self.committed_transactions = previous_committed;
            self.current_idempotency_epoch = previous_retry_epoch;
            self.minimum_retry_epoch = previous_retry_minimum;
            self.causal_coverage_root = previous_coverage;
            self.revision_effects = previous_effects;
            self.revision_effect_frontiers = previous_frontiers;
        }
        result
    }
}

#[cfg(test)]
impl DurableRevisionStore {
    pub(super) fn test_release_complete_migration_chain_with_hook735(
        &mut self,
        revision: &Revision,
        retention_epoch: u64,
        next_retry_epoch: IdempotencyEpoch,
        hook: &mut impl StoreFaultHook,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        self.release_complete_migration_chain_retention_with_hook735(
            revision,
            retention_epoch,
            next_retry_epoch,
            hook,
        )
    }
}
