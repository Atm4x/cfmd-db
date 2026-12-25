use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

use kernel_types::RevisionId;

use crate::descriptor::DurableRevisionDescriptor;
use crate::domain::DurableTransactionKey;
use crate::runtime::{DurablePrepareToken, RecoveryScan};

#[derive(Debug, Clone, PartialEq, Eq)]
struct PreparedTransactionEntry {
    descriptor: Arc<DurableRevisionDescriptor>,
    payload_crc32c: u32,
    commit_capable: bool,
    causal_receipt: Option<Arc<crate::domain::DurableRevisionEffectRecord>>,
    staged_migration_causal1303: Option<super::transition::MigrationStagedCausal1477>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct PreparedTransactionLedger {
    by_lsn: BTreeMap<u64, PreparedTransactionEntry>,
    lsns_by_retry_key: BTreeMap<DurableTransactionKey, BTreeSet<u64>>,
    retry_key_by_target_revision: BTreeMap<RevisionId, DurableTransactionKey>,
}

impl PreparedTransactionLedger {
    pub(super) fn from_portable_seeds(seeds: &[(u64, DurableRevisionDescriptor, u32)]) -> Self {
        let mut ledger = Self::default();
        for (prepare_lsn, descriptor, payload_crc32c) in seeds {
            ledger.insert_portable(*prepare_lsn, descriptor.clone(), *payload_crc32c);
        }
        ledger
    }

    fn insert_portable(
        &mut self,
        prepare_lsn: u64,
        descriptor: DurableRevisionDescriptor,
        payload_crc32c: u32,
    ) {
        let key =
            DurableTransactionKey::new(descriptor.idempotency_epoch, descriptor.transaction_id);
        self.lsns_by_retry_key
            .entry(key)
            .or_default()
            .insert(prepare_lsn);
        self.retry_key_by_target_revision
            .entry(descriptor.target_revision)
            .or_insert(key);
        self.by_lsn.insert(
            prepare_lsn,
            PreparedTransactionEntry {
                descriptor: Arc::new(descriptor),
                payload_crc32c,
                commit_capable: true,
                causal_receipt: None,
                staged_migration_causal1303: None,
            },
        );
    }
    pub(super) fn is_empty(&self) -> bool {
        self.by_lsn.is_empty()
    }

    pub(super) fn from_recovery_scan(scan: &RecoveryScan) -> Self {
        let mut ledger = Self::default();
        for &(prepare_lsn, ref descriptor, payload_crc32c) in scan.unresolved_prepares() {
            ledger.insert_recovered(prepare_lsn, descriptor.clone(), payload_crc32c);
        }
        ledger
    }

    fn insert_recovered(
        &mut self,
        prepare_lsn: u64,
        descriptor: DurableRevisionDescriptor,
        payload_crc32c: u32,
    ) {
        let key =
            DurableTransactionKey::new(descriptor.idempotency_epoch, descriptor.transaction_id);
        if let Some(existing) = self.descriptor_by_retry_key(key) {
            debug_assert_eq!(existing, &descriptor);
        }
        if let Some(existing) = self.descriptor_by_target_revision(descriptor.target_revision) {
            debug_assert_eq!(existing, &descriptor);
        }
        self.lsns_by_retry_key
            .entry(key)
            .or_default()
            .insert(prepare_lsn);
        self.retry_key_by_target_revision
            .entry(descriptor.target_revision)
            .or_insert(key);
        let previous = self.by_lsn.insert(
            prepare_lsn,
            PreparedTransactionEntry {
                descriptor: Arc::new(descriptor),
                payload_crc32c,
                commit_capable: false,
                causal_receipt: None,
                staged_migration_causal1303: None,
            },
        );
        debug_assert!(previous.is_none());
    }

    fn descriptor_by_lsn(&self, prepare_lsn: u64) -> Option<&DurableRevisionDescriptor> {
        self.by_lsn
            .get(&prepare_lsn)
            .map(|entry| entry.descriptor.as_ref())
    }

    pub(super) fn install_staged_migration_causal1303(
        &mut self,
        lsn: u64,
        receipt: Arc<crate::domain::DurableRevisionEffectRecord>,
        pin: super::transition::MigrationStagedCausal1477,
    ) -> Result<(), crate::runtime::DurabilityError> {
        self.install_causal_receipt(lsn, receipt)?;
        let entry = self
            .by_lsn
            .get_mut(&lsn)
            .expect("exact live prepared receipt installed");
        debug_assert!(entry.staged_migration_causal1303.is_none());
        entry.staged_migration_causal1303 = Some(pin);
        Ok(())
    }
    pub(super) fn staged_migration_causal1303(
        &self,
        lsn: u64,
    ) -> Option<(
        &super::transition::MigrationStagedCausal1477,
        &Arc<crate::domain::DurableRevisionEffectRecord>,
    )> {
        let entry = self.by_lsn.get(&lsn)?;
        Some((
            entry.staged_migration_causal1303.as_ref()?,
            entry.causal_receipt.as_ref()?,
        ))
    }

    pub(super) fn take_staged_migration_causal1477(
        &mut self,
        lsn: u64,
    ) -> Option<super::transition::MigrationStagedCausal1477> {
        self.by_lsn
            .get_mut(&lsn)?
            .staged_migration_causal1303
            .take()
    }

    pub(super) fn causal_receipt_for_target(
        &self,
        target: RevisionId,
    ) -> Option<Arc<crate::domain::DurableRevisionEffectRecord>> {
        let key = self.retry_key_by_target_revision.get(&target)?;
        let lsn = *self.lsns_by_retry_key.get(key)?.first()?;
        self.causal_receipt_by_lsn(lsn).cloned()
    }

    pub(super) fn causal_receipt_by_lsn(
        &self,
        prepare_lsn: u64,
    ) -> Option<&Arc<crate::domain::DurableRevisionEffectRecord>> {
        self.by_lsn.get(&prepare_lsn)?.causal_receipt.as_ref()
    }

    pub(super) fn install_causal_receipt(
        &mut self,
        prepare_lsn: u64,
        receipt: Arc<crate::domain::DurableRevisionEffectRecord>,
    ) -> Result<(), crate::runtime::DurabilityError> {
        let entry =
            self.by_lsn
                .get_mut(&prepare_lsn)
                .ok_or(crate::runtime::DurabilityError::Protocol {
                    offset: 0,
                    reason: "causal receipt has no active prepare",
                })?;
        if !entry.commit_capable
            || entry.descriptor.source_revision != receipt.source_revision
            || entry.descriptor.target_revision != receipt.target_revision
            || entry.descriptor.revision_effect_id != Some(receipt.id)
            || entry
                .causal_receipt
                .as_ref()
                .is_some_and(|existing| !Arc::ptr_eq(existing, &receipt))
        {
            return Err(crate::runtime::DurabilityError::Protocol {
                offset: 0,
                reason: "prepared causal receipt conflicts with exact prepare identity",
            });
        }
        entry.causal_receipt = Some(receipt);
        Ok(())
    }

    pub(super) fn matches_commit_token(&self, token: DurablePrepareToken) -> bool {
        self.by_lsn.get(&token.prepare_lsn()).is_some_and(|entry| {
            entry.commit_capable
                && entry.descriptor.transaction_id == token.transaction_id()
                && entry.descriptor.target_revision == token.target_revision()
                && entry.descriptor.revision_effect_id == Some(token.revision_effect_id())
                && entry.payload_crc32c == token.prepare_payload_crc32c()
        })
    }

    pub(super) fn commit_descriptor_by_lsn(
        &self,
        prepare_lsn: u64,
    ) -> Option<&Arc<DurableRevisionDescriptor>> {
        self.by_lsn
            .get(&prepare_lsn)
            .filter(|entry| entry.commit_capable)
            .map(|entry| &entry.descriptor)
    }

    pub(super) fn descriptor_by_retry_key(
        &self,
        key: DurableTransactionKey,
    ) -> Option<&DurableRevisionDescriptor> {
        self.lsns_by_retry_key
            .get(&key)
            .and_then(|lsns| lsns.first())
            .and_then(|lsn| self.descriptor_by_lsn(*lsn))
    }

    pub(super) fn descriptor_by_target_revision(
        &self,
        target_revision: RevisionId,
    ) -> Option<&DurableRevisionDescriptor> {
        self.retry_key_by_target_revision
            .get(&target_revision)
            .and_then(|key| self.descriptor_by_retry_key(*key))
    }

    pub(super) fn recovered_abort_token(
        &self,
        key: DurableTransactionKey,
    ) -> Result<DurablePrepareToken, crate::runtime::DurabilityError> {
        let Some(lsns) = self.lsns_by_retry_key.get(&key) else {
            return Err(crate::runtime::DurabilityError::Protocol {
                offset: 0,
                reason: "no recovered PREPARE for exact ABORT",
            });
        };
        if lsns.len() != 1 {
            return Err(crate::runtime::DurabilityError::Protocol {
                offset: 0,
                reason: "ambiguous recovered PREPARE aliases cannot be aborted",
            });
        }
        let lsn = *lsns.first().expect("single PREPARE alias");
        let entry = self.by_lsn.get(&lsn).expect("indexed PREPARE must exist");
        if entry.commit_capable {
            return Err(crate::runtime::DurabilityError::Protocol {
                offset: 0,
                reason: "live PREPARE cannot be retired as recovered",
            });
        }
        let effect = entry.descriptor.revision_effect_id.ok_or(
            crate::runtime::DurabilityError::Protocol {
                offset: 0,
                reason: "recovered PREPARE has no causal effect identity",
            },
        )?;
        Ok(DurablePrepareToken::from_wal(
            key.transaction_id,
            entry.descriptor.target_revision,
            effect,
            lsn,
            entry.payload_crc32c,
        ))
    }

    pub(super) fn pin_descriptor_by_lsn1356(
        &self,
        lsn: u64,
    ) -> Option<&Arc<DurableRevisionDescriptor>> {
        self.by_lsn.get(&lsn).map(|entry| &entry.descriptor)
    }

    pub(super) fn retire_aborted(&mut self, token: DurablePrepareToken) {
        let entry = self
            .by_lsn
            .remove(&token.prepare_lsn())
            .expect("verified ABORT must reference active PREPARE");
        let key = DurableTransactionKey::new(
            entry.descriptor.idempotency_epoch,
            entry.descriptor.transaction_id,
        );
        self.lsns_by_retry_key.remove(&key);
        if self
            .retry_key_by_target_revision
            .get(&entry.descriptor.target_revision)
            == Some(&key)
        {
            self.retry_key_by_target_revision
                .remove(&entry.descriptor.target_revision);
        }
    }

    pub(super) fn publish_prepare(
        &mut self,
        token: DurablePrepareToken,
        descriptor: DurableRevisionDescriptor,
    ) {
        self.publish_prepare_arc1090(token, Arc::new(descriptor));
    }

    pub(super) fn publish_prepare_arc1090(
        &mut self,
        token: DurablePrepareToken,
        descriptor: Arc<DurableRevisionDescriptor>,
    ) {
        let prepare_lsn = token.prepare_lsn();
        let key =
            DurableTransactionKey::new(descriptor.idempotency_epoch, descriptor.transaction_id);
        debug_assert!(!self.by_lsn.contains_key(&prepare_lsn));
        debug_assert!(!self.lsns_by_retry_key.contains_key(&key));
        debug_assert!(
            !self
                .retry_key_by_target_revision
                .contains_key(&descriptor.target_revision)
        );
        self.lsns_by_retry_key
            .entry(key)
            .or_default()
            .insert(prepare_lsn);
        self.retry_key_by_target_revision
            .insert(descriptor.target_revision, key);
        self.by_lsn.insert(
            prepare_lsn,
            PreparedTransactionEntry {
                descriptor,
                payload_crc32c: token.prepare_payload_crc32c(),
                commit_capable: true,
                causal_receipt: None,
                staged_migration_causal1303: None,
            },
        );
    }

    pub(super) fn retire_committed(&mut self, prepare_lsn: u64) {
        let Some(entry) = self.by_lsn.get(&prepare_lsn) else {
            debug_assert!(false, "committed prepare must exist in lifecycle ledger");
            return;
        };
        let key = DurableTransactionKey::new(
            entry.descriptor.idempotency_epoch,
            entry.descriptor.transaction_id,
        );
        let target_revision = entry.descriptor.target_revision;
        let Some(alias_lsns) = self.lsns_by_retry_key.remove(&key) else {
            debug_assert!(false, "prepared retry owner must exist");
            return;
        };
        for alias_lsn in alias_lsns {
            self.by_lsn.remove(&alias_lsn);
        }
        if self.retry_key_by_target_revision.get(&target_revision) == Some(&key) {
            self.retry_key_by_target_revision.remove(&target_revision);
        }
    }

    pub(super) fn checkpoint_entries(
        &self,
        durable_head: RevisionId,
    ) -> impl Iterator<Item = (u64, &DurableRevisionDescriptor, u32)> {
        self.by_lsn.iter().filter_map(move |(&prepare_lsn, entry)| {
            (entry.commit_capable && entry.descriptor.source_revision == durable_head).then_some((
                prepare_lsn,
                entry.descriptor.as_ref(),
                entry.payload_crc32c,
            ))
        })
    }

    pub(super) fn retain_published_generation(
        &mut self,
        wal_first_lsn: u64,
        seeded_prepare_lsns: impl IntoIterator<Item = u64>,
    ) {
        let seeded = seeded_prepare_lsns.into_iter().collect::<BTreeSet<_>>();
        self.by_lsn
            .retain(|lsn, _| *lsn >= wal_first_lsn || seeded.contains(lsn));
        self.rebuild_indices();
    }

    fn rebuild_indices(&mut self) {
        self.lsns_by_retry_key.clear();
        self.retry_key_by_target_revision.clear();
        for (&lsn, entry) in &self.by_lsn {
            let key = DurableTransactionKey::new(
                entry.descriptor.idempotency_epoch,
                entry.descriptor.transaction_id,
            );
            self.lsns_by_retry_key.entry(key).or_default().insert(lsn);
            self.retry_key_by_target_revision
                .entry(entry.descriptor.target_revision)
                .or_insert(key);
        }
    }

    pub(super) fn clear(&mut self) {
        self.by_lsn.clear();
        self.lsns_by_retry_key.clear();
        self.retry_key_by_target_revision.clear();
    }

    #[cfg(test)]
    pub(super) fn len(&self) -> usize {
        self.by_lsn.len()
    }
}
