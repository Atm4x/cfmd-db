use kernel_change::RevisionEffectId;
use std::collections::BTreeSet;
use std::path::Path;

use kernel_auth::AuthorityDigest;
use kernel_types::RevisionId;

use crate::descriptor::DurableRevisionDescriptor;
use crate::native_causal_journal::{
    NativeCausalAppendJournal, NativeCausalVolatileJournal, NativeGroupSealer1238,
    NativeMigrationCut1091, StagedNativeGroup1238,
};
use crate::runtime::{DurabilityError, DurableCommitReceipt, DurablePrepareToken, RecoveryScan};
use crate::wal_payload::IntentSealRecord;

/// Storage-neutral active WAL owner. Semantic store code talks only to this
/// type; filesystem WAL and process-local WAL are physical realizations of the
/// same canonical native causal protocol.
#[derive(Debug)]
pub(crate) enum RuntimeRevisionWal {
    Native(NativeCausalAppendJournal),
    Volatile(NativeCausalVolatileJournal),
}

impl From<NativeCausalAppendJournal> for RuntimeRevisionWal {
    fn from(value: NativeCausalAppendJournal) -> Self {
        Self::Native(value)
    }
}

impl RuntimeRevisionWal {
    pub(crate) fn native_ref(&self) -> Option<&NativeCausalAppendJournal> {
        match self {
            Self::Native(value) => Some(value),
            _ => None,
        }
    }

    pub(crate) fn native_mut(&mut self) -> Option<&mut NativeCausalAppendJournal> {
        match self {
            Self::Native(value) => Some(value),
            _ => None,
        }
    }

    pub(crate) fn is_native(&self) -> bool {
        matches!(self, Self::Native(_))
    }

    pub(crate) fn volatile_from(
        generation: u64,
        base: RevisionId,
        first_lsn: u64,
        established: &BTreeSet<RevisionEffectId>,
    ) -> Result<Self, DurabilityError> {
        Ok(Self::Volatile(NativeCausalVolatileJournal::new(
            generation,
            base,
            first_lsn,
            established,
        )?))
    }

    #[cfg(test)]
    pub(crate) fn volatile() -> Self {
        Self::volatile_from(1, RevisionId::new(0), 1, &BTreeSet::new()).unwrap()
    }

    pub(crate) fn path(&self) -> Option<&Path> {
        match self {
            Self::Native(wal) => Some(wal.path()),
            Self::Volatile(_) => None,
        }
    }

    pub(crate) fn next_lsn(&self) -> u64 {
        match self {
            Self::Native(wal) => wal.state().next_lsn,
            Self::Volatile(wal) => wal.state().next_lsn,
        }
    }

    pub(crate) fn last_lsn(&self) -> u64 {
        match self {
            Self::Native(wal) => wal.state().next_lsn.saturating_sub(1),
            Self::Volatile(wal) => wal.state().next_lsn.saturating_sub(1),
        }
    }

    pub(crate) fn current_end_offset(&mut self) -> Result<u64, DurabilityError> {
        match self {
            Self::Native(wal) => Ok(std::fs::metadata(wal.path())?.len()),
            Self::Volatile(wal) => Ok(wal.state().recovery_scan().last_good_offset() as u64),
        }
    }

    pub(crate) fn freshness_digest(&self) -> AuthorityDigest {
        match self {
            Self::Native(wal) => AuthorityDigest(wal.state().root),
            Self::Volatile(wal) => AuthorityDigest(wal.state().root),
        }
    }

    pub(crate) fn volatile_recovery_scan(
        &self,
        base_revision: RevisionId,
    ) -> Result<Option<RecoveryScan>, DurabilityError> {
        match self {
            Self::Native(_) => Ok(None),
            Self::Volatile(wal) => {
                let _ = base_revision;
                Ok(Some(wal.state().recovery_scan()))
            }
        }
    }

    pub(crate) fn prepare(
        &mut self,
        descriptor: &DurableRevisionDescriptor,
        durable_prepare: bool,
    ) -> Result<DurablePrepareToken, DurabilityError> {
        match self {
            Self::Native(wal) => wal.prepare_with_fence1708(descriptor, durable_prepare),
            Self::Volatile(wal) => wal.prepare(descriptor),
        }
    }

    pub(crate) fn reprepare1153(
        &mut self,
        prior: DurablePrepareToken,
        effect: RevisionEffectId,
    ) -> Result<DurablePrepareToken, DurabilityError> {
        match self {
            Self::Native(wal) => wal.reprepare1153(prior, effect),
            Self::Volatile(wal) => wal.reprepare1153(prior, effect),
        }
    }

    pub(crate) fn commit_shared1284(
        &mut self,
        token: DurablePrepareToken,
        effect: std::sync::Arc<crate::domain::DurableRevisionEffectRecord>,
    ) -> Result<u64, DurabilityError> {
        match self {
            Self::Native(wal) => wal.commit_shared1284(token, effect),
            Self::Volatile(wal) => wal.commit_shared1284(token, effect),
        }
    }

    pub(crate) fn reserve_group_sealer1238(
        &mut self,
    ) -> Result<NativeGroupSealer1238, DurabilityError> {
        match self {
            Self::Native(wal) => wal.reserve_group_sealer1238(),
            Self::Volatile(wal) => Ok(wal.reserve_group_sealer1238()),
        }
    }

    pub(crate) fn matches_group_cut1238(&self, cut: NativeMigrationCut1091) -> bool {
        cut == match self {
            Self::Native(wal) => NativeMigrationCut1091::from_state(wal.state()),
            Self::Volatile(wal) => NativeMigrationCut1091::from_state(wal.state()),
        }
    }

    pub(crate) fn commit_staged_group1238(
        &mut self,
        stage: StagedNativeGroup1238,
    ) -> Result<Vec<DurableCommitReceipt>, DurabilityError> {
        match self {
            Self::Native(wal) => wal.commit_staged_group1238(stage),
            Self::Volatile(wal) => wal.commit_staged_group1238(stage),
        }
    }

    pub(crate) fn abort(&mut self, token: DurablePrepareToken) -> Result<u64, DurabilityError> {
        match self {
            Self::Native(wal) => wal.abort(token),
            Self::Volatile(wal) => wal.abort(token),
        }
    }

    pub(crate) fn seal(&mut self, record: &IntentSealRecord) -> Result<u64, DurabilityError> {
        match self {
            Self::Native(wal) => wal.seal(record),
            Self::Volatile(wal) => wal.seal(record),
        }
    }

    pub(crate) fn append_replication_authority_frame(
        &mut self,
        frame: &[u8],
    ) -> Result<(), DurabilityError> {
        match self {
            Self::Native(wal) => wal.replication_authority(frame).map(|_| ()),
            Self::Volatile(wal) => wal.replication_authority(frame).map(|_| ()),
        }
    }

    pub(crate) fn durability_barrier(&mut self) -> Result<(), DurabilityError> {
        Ok(()) // native file appends fsync; volatile has no I/O boundary
    }
}
