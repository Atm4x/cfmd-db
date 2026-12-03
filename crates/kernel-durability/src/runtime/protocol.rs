use kernel_change::RevisionEffectId;
use kernel_types::{ClientTransactionId, RevisionId};

use crate::descriptor::DurableRevisionDescriptor;

use super::error::DurabilityError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DurableTransactionOutcome {
    Unknown,
    RetryHistoryExpired,
    Committed { target_revision: RevisionId },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DurablePrepareToken {
    transaction_id: ClientTransactionId,
    target_revision: RevisionId,
    revision_effect_id: RevisionEffectId,
    prepare_lsn: u64,
    prepare_payload_crc32c: u32,
}

impl DurablePrepareToken {
    pub(crate) const fn from_wal(
        transaction_id: ClientTransactionId,
        target_revision: RevisionId,
        revision_effect_id: RevisionEffectId,
        prepare_lsn: u64,
        prepare_payload_crc32c: u32,
    ) -> Self {
        Self {
            transaction_id,
            target_revision,
            revision_effect_id,
            prepare_lsn,
            prepare_payload_crc32c,
        }
    }

    #[must_use]
    pub const fn transaction_id(self) -> ClientTransactionId {
        self.transaction_id
    }

    #[must_use]
    pub const fn target_revision(self) -> RevisionId {
        self.target_revision
    }

    #[must_use]
    pub const fn revision_effect_id(self) -> RevisionEffectId {
        self.revision_effect_id
    }

    #[must_use]
    pub const fn prepare_lsn(self) -> u64 {
        self.prepare_lsn
    }

    pub(crate) const fn prepare_payload_crc32c(self) -> u32 {
        self.prepare_payload_crc32c
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DurableCommitReceipt {
    target_revision: RevisionId,
    prepare_lsn: u64,
    commit_lsn: u64,
}

impl DurableCommitReceipt {
    pub(crate) const fn from_wal(
        target_revision: RevisionId,
        prepare_lsn: u64,
        commit_lsn: u64,
    ) -> Self {
        Self {
            target_revision,
            prepare_lsn,
            commit_lsn,
        }
    }

    #[must_use]
    pub const fn target_revision(self) -> RevisionId {
        self.target_revision
    }

    #[must_use]
    pub const fn prepare_lsn(self) -> u64 {
        self.prepare_lsn
    }

    #[must_use]
    pub const fn commit_lsn(self) -> u64 {
        self.commit_lsn
    }
}

pub trait RevisionDurability {
    fn durably_prepare(
        &mut self,
        descriptor: &DurableRevisionDescriptor,
    ) -> Result<DurablePrepareToken, DurabilityError>;

    /// Transfers the descriptor into durable PREPARE without requiring an
    /// additional owned copy when the backend supports ownership transfer.
    fn durably_prepare_owned(
        &mut self,
        descriptor: DurableRevisionDescriptor,
    ) -> Result<DurablePrepareToken, DurabilityError> {
        self.durably_prepare(&descriptor)
    }

    /// Reserves an exact PREPARE for the internal sealed one-shot publication.
    /// Unlike `durably_prepare_owned`, this token need not be persistent until
    /// `durably_commit` returns successfully. Backends not supporting deferred
    /// PREPARE keep the original two-barrier protocol.
    fn prepare_deferred_owned(
        &mut self,
        descriptor: DurableRevisionDescriptor,
    ) -> Result<DurablePrepareToken, DurabilityError> {
        self.durably_prepare_owned(descriptor)
    }

    /// Returns the exact immutable causal receipt reserved for this PREPARE.
    /// The canonical durable store publishes this *same Arc* on successful
    /// COMMIT. Backends without a causal ledger return None.
    fn prepared_causal_receipt(
        &mut self,
        _prepared: DurablePrepareToken,
    ) -> Result<Option<std::sync::Arc<crate::domain::DurableRevisionEffectRecord>>, DurabilityError>
    {
        Ok(None)
    }

    fn durably_commit(
        &mut self,
        prepared: DurablePrepareToken,
    ) -> Result<DurableCommitReceipt, DurabilityError>;
}
