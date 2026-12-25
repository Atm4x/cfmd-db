use std::collections::{BTreeMap, BTreeSet};

use kernel_change::RevisionEffectId;

use kernel_types::{ClientTransactionId, RevisionId};

use crate::descriptor::DurableRevisionDescriptor;
use crate::domain::{DurableCommittedTransaction, DurableTransactionKey, IdempotencyEpoch};

use super::protocol::DurableTransactionOutcome;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommittedRevision {
    pub descriptor: std::sync::Arc<DurableRevisionDescriptor>,
    pub prepare_lsn: u64,
    pub prepare_payload_crc32c: u32,
    pub commit_lsn: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TailStatus {
    Clean,
    Truncated { offset: usize },
    Garbage { offset: usize },
}

#[derive(Debug)]
pub(crate) struct RecoveredAuthorityState {
    pub committed_transactions: BTreeMap<DurableTransactionKey, DurableCommittedTransaction>,
    pub unresolved_prepares: Vec<(u64, DurableRevisionDescriptor, u32)>,
    pub replication_authority_frames: Vec<Vec<u8>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecoveryScan {
    base_revision: RevisionId,
    committed: Vec<CommittedRevision>,
    last_good_offset: usize,
    next_lsn: u64,
    tail_status: TailStatus,
    committed_transactions: BTreeMap<DurableTransactionKey, DurableCommittedTransaction>,
    unresolved_prepares: Vec<(u64, DurableRevisionDescriptor, u32)>,
    replication_authority_frames: Vec<Vec<u8>>,
}

impl RecoveryScan {
    pub(crate) fn recovered(
        base_revision: RevisionId,
        committed: Vec<CommittedRevision>,
        last_good_offset: usize,
        next_lsn: u64,
        tail_status: TailStatus,
        authority: RecoveredAuthorityState,
    ) -> Self {
        Self {
            base_revision,
            committed,
            last_good_offset,
            next_lsn,
            tail_status,
            committed_transactions: authority.committed_transactions,
            unresolved_prepares: authority.unresolved_prepares,
            replication_authority_frames: authority.replication_authority_frames,
        }
    }

    pub(crate) fn into_causal_records1028(
        self,
    ) -> (
        Vec<CommittedRevision>,
        BTreeMap<DurableTransactionKey, DurableCommittedTransaction>,
    ) {
        (self.committed, self.committed_transactions)
    }

    pub(crate) fn into_committed_streaming_cut1035(
        mut self,
        seeds: &[(u64, DurableRevisionDescriptor, u32)],
    ) -> Option<Self> {
        let head = self.durable_revision();
        if self.tail_status != TailStatus::Clean
            || !self.replication_authority_frames.is_empty()
            || !self
                .unresolved_prepares
                .iter()
                .filter(|(_, descriptor, _)| descriptor.source_revision == head)
                .eq(seeds.iter())
        {
            return None;
        }
        self.unresolved_prepares.clear();
        Some(self)
    }

    /// A read-only prefix of the exact committed WAL chronology, never a new ledger.
    pub fn committed_prefix_through721(&self, target: RevisionId) -> Option<Self> {
        if self.tail_status != TailStatus::Clean || target < self.base_revision {
            return None;
        }
        let mut current = self.base_revision;
        let mut count = 0;
        for entry in &self.committed {
            if current == target {
                break;
            }
            if entry.descriptor.source_revision != current
                || entry.descriptor.target_revision <= current
                || entry.descriptor.target_revision > target
            {
                return None;
            }
            current = entry.descriptor.target_revision;
            count += 1;
        }
        if current != target {
            return None;
        }
        let mut prefix = self.clone();
        prefix.committed.truncate(count);
        Some(prefix)
    }

    /// Read-only projection of an already authenticated, complete source WAL.
    /// The resulting scan contains only the retained suffix, including only its
    /// committed retry identities. It is not a published WAL or a new authority.
    pub fn retained_suffix_from737(
        &self,
        boundary: RevisionId,
        retained_effects: &[RevisionEffectId],
    ) -> Option<Self> {
        if self.tail_status != TailStatus::Clean
            || !self.unresolved_prepares.is_empty()
            || !self.replication_authority_frames.is_empty()
            || retained_effects.is_empty()
            || boundary < self.base_revision
        {
            return None;
        }
        let mut cursor = self.base_revision;
        let mut start = None;
        for (index, entry) in self.committed.iter().enumerate() {
            if cursor == boundary && start.is_none() {
                start = Some(index);
            }
            if entry.descriptor.source_revision != cursor
                || entry.descriptor.target_revision <= cursor
            {
                return None;
            }
            cursor = entry.descriptor.target_revision;
        }
        if cursor == boundary && start.is_none() {
            start = Some(self.committed.len());
        }
        let start = start?;
        let tail = &self.committed[start..];
        if tail.len() != retained_effects.len() {
            return None;
        }
        let mut keys = BTreeSet::new();
        for (entry, effect_id) in tail.iter().zip(retained_effects) {
            if entry.descriptor.revision_effect_id != Some(*effect_id) {
                return None;
            }
            let key = DurableTransactionKey::new(
                entry.descriptor.idempotency_epoch,
                entry.descriptor.transaction_id,
            );
            let committed = self.committed_transactions.get(&key)?;
            if !keys.insert(key)
                || committed.target_revision() != entry.descriptor.target_revision
                || !committed.same_client_intent(&entry.descriptor.intent)
                || committed
                    .shared_effect()
                    .is_some_and(|effect| effect.id != *effect_id)
            {
                return None;
            }
        }
        let kept = self
            .committed_transactions
            .iter()
            .filter(|(key, _)| keys.contains(key))
            .map(|(key, value)| (*key, value.clone()))
            .collect::<BTreeMap<_, _>>();
        Some(Self {
            base_revision: boundary,
            committed: tail.to_vec(),
            last_good_offset: 0,
            next_lsn: self.next_lsn,
            tail_status: TailStatus::Clean,
            committed_transactions: kept,
            unresolved_prepares: Vec::new(),
            replication_authority_frames: Vec::new(),
        })
    }

    /// Audits the exact surviving causal and retry identities at a proposed
    /// selective-retention cut. The source-issued SPC1 receipt names the
    /// expired predecessor but never carries its old intent. Every surviving
    /// retry entry must resolve to the same canonical committed effect and
    /// depend on precisely the preceding effect (or the SPC1 predecessor).
    ///
    /// This is an independent *read-only* consistency check of a projected
    /// WAL suffix, not authorization to replace persisted WAL or metadata.
    pub fn audit_selective_retained_lineage741(
        &self,
        receipt: &crate::store::SelectivePredecessorReceipt739,
        retained_effects: &[crate::domain::DurableRevisionEffectRecord],
    ) -> Result<(), &'static str> {
        let invalid = "selective retained suffix lacks exact causal/retry identity";
        if self.base_revision != receipt.boundary_revision
            || self.tail_status != TailStatus::Clean
            || !self.unresolved_prepares.is_empty()
            || !self.replication_authority_frames.is_empty()
            || self.committed.is_empty()
            || self.committed.len() != self.committed_transactions.len()
            || self.committed.len() != retained_effects.len()
            || self.durable_revision() != receipt.head_revision
            || receipt.expired_count == 0
            || receipt.predecessor_effect == receipt.first_retained_effect
        {
            return Err(invalid);
        }
        let mut revision = receipt.boundary_revision;
        let mut schema = receipt.boundary_schema;
        let mut predecessor = receipt.predecessor_effect;
        let mut ids = BTreeSet::new();
        let mut keys = BTreeSet::new();
        let mut previous_prepare_lsn = None;
        let mut previous_commit_lsn = None;
        for (index, entry) in self.committed.iter().enumerate() {
            let descriptor = &entry.descriptor;
            let id = descriptor.revision_effect_id.ok_or(invalid)?;
            let key =
                DurableTransactionKey::new(descriptor.idempotency_epoch, descriptor.transaction_id);
            let committed = self.committed_transactions.get(&key).ok_or(invalid)?;
            let effect = &retained_effects[index];
            let crate::domain::DurableTransactionIntent::SchemaMigration {
                migration_complement,
                ..
            } = &descriptor.intent
            else {
                return Err(invalid);
            };
            if !ids.insert(id)
                || !keys.insert(key)
                || id == receipt.predecessor_effect
                || descriptor.source_revision != revision
                || descriptor.target_revision <= revision
                || entry.prepare_lsn == 0
                || entry.prepare_lsn >= entry.commit_lsn
                || previous_prepare_lsn.is_some_and(|last| entry.prepare_lsn <= last)
                || previous_commit_lsn.is_some_and(|last| entry.commit_lsn <= last)
                || migration_complement.validate().is_err()
                || migration_complement.source_schema != schema
                || (index == 0
                    && (id != receipt.first_retained_effect
                        || key.epoch != receipt.first_retained_epoch
                        || key.transaction_id != receipt.first_retained_transaction))
                || committed
                    .shared_effect()
                    .is_some_and(|shared| shared.as_ref() != effect)
                || effect.validate_identity().is_err()
                || effect.id != id
                || effect.prerequisites != BTreeSet::from([predecessor])
                || effect.transaction_epoch != descriptor.idempotency_epoch
                || effect.transaction_id != descriptor.transaction_id
                || effect.source_revision != descriptor.source_revision
                || effect.target_revision != descriptor.target_revision
                || effect.intent != descriptor.intent
                || effect.change != descriptor.change
                || committed.target_revision() != descriptor.target_revision
                || !committed.same_client_intent(&descriptor.intent)
            {
                return Err(invalid);
            }
            revision = descriptor.target_revision;
            schema = migration_complement.target_schema;
            predecessor = id;
            previous_prepare_lsn = Some(entry.prepare_lsn);
            previous_commit_lsn = Some(entry.commit_lsn);
        }
        if revision != receipt.head_revision {
            return Err(invalid);
        }
        Ok(())
    }

    #[must_use]
    pub fn durable_revision(&self) -> RevisionId {
        self.committed
            .last()
            .map_or(self.base_revision, |revision| {
                revision.descriptor.target_revision
            })
    }

    #[must_use]
    pub const fn base_revision(&self) -> RevisionId {
        self.base_revision
    }

    #[must_use]
    pub fn committed(&self) -> &[CommittedRevision] {
        &self.committed
    }

    #[must_use]
    pub const fn last_good_offset(&self) -> usize {
        self.last_good_offset
    }

    #[must_use]
    pub const fn next_lsn(&self) -> u64 {
        self.next_lsn
    }

    #[must_use]
    pub const fn tail_status(&self) -> &TailStatus {
        &self.tail_status
    }

    #[must_use]
    pub fn transaction_outcome(
        &self,
        transaction_id: ClientTransactionId,
    ) -> DurableTransactionOutcome {
        self.transaction_outcome_at(IdempotencyEpoch::ZERO, transaction_id)
    }

    #[must_use]
    pub fn transaction_intent(
        &self,
        transaction_id: ClientTransactionId,
    ) -> Option<&DurableCommittedTransaction> {
        self.transaction_intent_at(IdempotencyEpoch::ZERO, transaction_id)
    }

    #[must_use]
    pub fn transaction_outcome_at(
        &self,
        epoch: IdempotencyEpoch,
        transaction_id: ClientTransactionId,
    ) -> DurableTransactionOutcome {
        self.committed_transactions
            .get(&DurableTransactionKey::new(epoch, transaction_id))
            .map_or(DurableTransactionOutcome::Unknown, |intent| {
                DurableTransactionOutcome::Committed {
                    target_revision: intent.target_revision(),
                }
            })
    }

    #[must_use]
    pub const fn committed_transactions(
        &self,
    ) -> &BTreeMap<DurableTransactionKey, DurableCommittedTransaction> {
        &self.committed_transactions
    }

    pub(crate) fn unresolved_prepares(&self) -> &[(u64, DurableRevisionDescriptor, u32)] {
        &self.unresolved_prepares
    }

    pub(crate) fn replication_authority_frames(&self) -> &[Vec<u8>] {
        &self.replication_authority_frames
    }

    #[must_use]
    pub fn transaction_intent_at(
        &self,
        epoch: IdempotencyEpoch,
        transaction_id: ClientTransactionId,
    ) -> Option<&DurableCommittedTransaction> {
        self.committed_transactions
            .get(&DurableTransactionKey::new(epoch, transaction_id))
    }
}
