use kernel_change::RevisionEffectId;
use kernel_revision::Revision;

use super::publication_protocol::{NoStoreFault, StoreFaultHook};
use super::{DurableGenerationReceipt, DurableRevisionStore};
use crate::domain::IdempotencyEpoch;
use crate::runtime::DurabilityError;

impl DurableRevisionStore {
    /// Preserves the original single-effect admission while sharing the same
    /// writer, rollback and owner-closure proof as a complete causal chain.
    pub fn release_isolated_migration_retention734(
        &mut self,
        revision: &Revision,
        effect_id: RevisionEffectId,
        retention_epoch: u64,
        next_retry_epoch: IdempotencyEpoch,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        self.release_isolated_migration_retention_with_hook734(
            revision,
            effect_id,
            retention_epoch,
            next_retry_epoch,
            &mut NoStoreFault,
        )
    }

    fn release_isolated_migration_retention_with_hook734(
        &mut self,
        revision: &Revision,
        effect_id: RevisionEffectId,
        retention_epoch: u64,
        next_retry_epoch: IdempotencyEpoch,
        hook: &mut impl StoreFaultHook,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        if self.revision_effects.len() != 1 || !self.revision_effects.contains_key(&effect_id) {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "isolated retention cut lacks complete, exclusively owned migration authority",
            });
        }
        self.release_complete_migration_chain_retention_with_hook735(
            revision,
            retention_epoch,
            next_retry_epoch,
            hook,
        )
    }
}

#[cfg(test)]
impl DurableRevisionStore {
    pub(super) fn test_release_isolated_migration_retention_with_hook734(
        &mut self,
        revision: &Revision,
        effect_id: RevisionEffectId,
        retention_epoch: u64,
        next_retry_epoch: IdempotencyEpoch,
        hook: &mut impl StoreFaultHook,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        self.release_isolated_migration_retention_with_hook734(
            revision,
            effect_id,
            retention_epoch,
            next_retry_epoch,
            hook,
        )
    }
}
