use std::collections::BTreeMap;

use kernel_types::RevisionId;

use super::DurableRevisionStore;
use super::causal_ledger::{CausalCommitOverlay, publish_prepared_revision_effects};
use super::migration_history::{MigrationCommitOverlay, publish_prepared_migration_complements};
use crate::descriptor::DurableRevisionDescriptor;
use crate::domain::{
    DurableCommittedTransaction, DurableMigrationComplement, DurableRevisionEffectRecord,
    DurableTransactionIntent, DurableTransactionKey, HistoricalEpochAnchor,
};
use crate::runtime::DurabilityError;

#[derive(Debug)]
pub(super) struct PreparedCommitAuthority {
    durable_head: RevisionId,
    migration_appends: Vec<DurableMigrationComplement>,
    historical_anchor_appends: Vec<HistoricalEpochAnchor>,
    retry_appends: Vec<(DurableTransactionKey, DurableCommittedTransaction)>,
    revision_effect_appends: Vec<std::sync::Arc<DurableRevisionEffectRecord>>,
    one_staged_effect1492: Option<std::sync::Arc<DurableRevisionEffectRecord>>,
    checkpoint_adoption_appends568: Vec<(
        kernel_change::RevisionEffectId,
        crate::metadata::DurableCheckpointAdoption568,
    )>,
}

impl PreparedCommitAuthority {
    pub(super) fn prepare(
        store: &DurableRevisionStore,
        descriptors: &[DurableRevisionDescriptor],
    ) -> Result<Self, DurabilityError> {
        Self::prepare_with_group_receipts1168(store, descriptors, &[])
    }

    pub(super) fn prepare_with_group_receipts1168(
        store: &DurableRevisionStore,
        descriptors: &[DurableRevisionDescriptor],
        receipts: &[std::sync::Arc<DurableRevisionEffectRecord>],
    ) -> Result<Self, DurabilityError> {
        if !receipts.is_empty() && receipts.len() != descriptors.len() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "group receipt count differs from descriptors",
            });
        }
        let mut migrations = MigrationCommitOverlay::new(
            &store.migration_complements,
            &store.migration_complement_index,
            store.checkpoint.semantic_revision().schema,
        );
        let mut causal =
            CausalCommitOverlay::new(&store.revision_effects, &store.revision_effect_frontiers);
        let mut retry_overlay = BTreeMap::new();
        let mut durable_head = store.durable_head;
        let mut historical_anchor_appends = Vec::new();
        let mut checkpoint_adoption_appends568 = Vec::new();

        for (index, descriptor) in descriptors.iter().enumerate() {
            if let DurableTransactionIntent::SchemaMigration {
                migration_complement,
                ..
            } = &descriptor.intent
            {
                migrations.prepare_append(migration_complement)?;
                let effect_id =
                    descriptor
                        .revision_effect_id
                        .unwrap_or(kernel_change::RevisionEffectId(
                            descriptor.transaction_id.raw(),
                        ));
                historical_anchor_appends.push(HistoricalEpochAnchor {
                    effect_id,
                    source_revision: descriptor.source_revision,
                    source_schema: migration_complement.source_schema,
                    generation: store.generation,
                });
            }

            let pinned = receipts.get(index).cloned().or_else(|| {
                store
                    .prepared_transactions
                    .descriptor_by_target_revision(descriptor.target_revision)
                    .filter(|bound| *bound == descriptor)
                    .and_then(|_| {
                        store
                            .prepared_transactions
                            .causal_receipt_for_target(descriptor.target_revision)
                    })
            });
            causal.prepare_append_with_receipt(descriptor, pinned)?;
            let effect_id =
                descriptor
                    .revision_effect_id
                    .unwrap_or(kernel_change::RevisionEffectId(
                        descriptor.transaction_id.raw(),
                    ));
            let effect = causal.effect(effect_id).ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "prepared causal effect is missing for retry authority",
            })?;
            let key =
                DurableTransactionKey::new(descriptor.idempotency_epoch, descriptor.transaction_id);
            if let Some(existing) = store
                .committed_transactions
                .get(&key)
                .or_else(|| retry_overlay.get(&key))
            {
                if !existing.same_client_intent(&descriptor.intent) {
                    return Err(DurabilityError::Protocol {
                        offset: 0,
                        reason: "committed transaction id changed exact intent",
                    });
                }
            } else {
                retry_overlay.insert(key, DurableCommittedTransaction::from_effect(effect));
            }

            if let Some(adoption) = descriptor.remote_adoption566 {
                if store
                    .checkpoint_adoptions568
                    .contains_key(&adoption.remote_effect)
                    || checkpoint_adoption_appends568
                        .iter()
                        .any(|(id, _)| *id == adoption.remote_effect)
                {
                    return Err(DurabilityError::Protocol {
                        offset: 0,
                        reason: "remote effect already has a linear adoption certificate",
                    });
                }
                checkpoint_adoption_appends568.push((
                    adoption.remote_effect,
                    crate::metadata::DurableCheckpointAdoption568 {
                        branch: adoption.branch,
                        local_effect: effect_id,
                        target_revision: descriptor.target_revision,
                    },
                ));
            }
            durable_head = descriptor.target_revision;
        }

        Ok(Self {
            durable_head,
            migration_appends: migrations.into_appends(),
            historical_anchor_appends,
            retry_appends: retry_overlay.into_iter().collect(),
            revision_effect_appends: causal.into_effects(),
            one_staged_effect1492: None,
            checkpoint_adoption_appends568,
        })
    }

    /// The staged receipt has already passed the identical causal overlay on
    /// the exact COW roots; the caller checks their unchanged identity under
    /// the live commit token. Carry the independent live migration-complement
    /// and retry obligations through the same publishers as an ordinary commit.
    pub(super) fn from_certified_staged_migration1303(
        store: &DurableRevisionStore,
        descriptor: &DurableRevisionDescriptor,
        effect: std::sync::Arc<DurableRevisionEffectRecord>,
    ) -> Result<Self, DurabilityError> {
        let invalid = || DurabilityError::Protocol {
            offset: 0,
            reason: "certified native migration COMMIT identity changed",
        };
        let DurableTransactionIntent::SchemaMigration { .. } = &descriptor.intent else {
            return Err(invalid());
        };
        if descriptor.remote_adoption566.is_some()
            || descriptor.atomic_group1213.is_some()
            || descriptor.revision_effect_id != Some(effect.id)
            || descriptor.source_revision != effect.source_revision
            || descriptor.target_revision != effect.target_revision
            || descriptor.transaction_id != effect.transaction_id
            || descriptor.idempotency_epoch != effect.transaction_epoch
            || descriptor.source_revision != store.durable_head
        {
            return Err(invalid());
        }
        let migration_appends = Vec::new();
        let historical_anchor_appends = Vec::new();
        let retry_appends = Vec::new();
        Ok(Self {
            durable_head: descriptor.target_revision,
            migration_appends,
            historical_anchor_appends,
            retry_appends,
            revision_effect_appends: Vec::new(),
            one_staged_effect1492: Some(effect),
            checkpoint_adoption_appends568: Vec::new(),
        })
    }

    /// Consumes the exact native group records already checked by the pinned causal overlay.
    pub(super) fn from_certified_native_group1237(
        durable_head: RevisionId,
        revision_effect_appends: Vec<std::sync::Arc<DurableRevisionEffectRecord>>,
        epoch: crate::domain::IdempotencyEpoch,
    ) -> Self {
        let retry_appends = revision_effect_appends
            .iter()
            .map(|record| {
                (
                    DurableTransactionKey::new(epoch, record.transaction_id),
                    DurableCommittedTransaction::from_effect(std::sync::Arc::clone(record)),
                )
            })
            .collect();
        Self {
            durable_head,
            migration_appends: Vec::new(),
            historical_anchor_appends: Vec::new(),
            retry_appends,
            revision_effect_appends,
            one_staged_effect1492: None,
            checkpoint_adoption_appends568: Vec::new(),
        }
    }

    pub(super) fn sole_native_effect1284(
        &self,
    ) -> Result<std::sync::Arc<DurableRevisionEffectRecord>, DurabilityError> {
        if let Some(record) = &self.one_staged_effect1492 {
            return Ok(std::sync::Arc::clone(record));
        }
        match self.revision_effect_appends.as_slice() {
            [record] => Ok(std::sync::Arc::clone(record)),
            _ => Err(DurabilityError::Protocol {
                offset: 0,
                reason: "native single COMMIT requires one exact certified effect",
            }),
        }
    }

    /// Exact canonical effects already validated for publication. The native
    /// append owner must consume these records, never independently recompute
    /// a competing causal order from the physical PREPARE descriptors.
    pub(super) fn native_group_effects<'a>(
        &'a self,
        descriptors: &'a [DurableRevisionDescriptor],
    ) -> Result<
        Vec<(
            &'a DurableRevisionDescriptor,
            &'a DurableRevisionEffectRecord,
        )>,
        DurabilityError,
    > {
        if descriptors.len() != self.revision_effect_appends.len() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "native group does not cover all prepared causal effects",
            });
        }
        descriptors
            .iter()
            .map(|descriptor| {
                let id = descriptor
                    .revision_effect_id
                    .unwrap_or(kernel_change::RevisionEffectId(
                        descriptor.transaction_id.raw(),
                    ));
                let mut matches = self
                    .revision_effect_appends
                    .iter()
                    .filter(|effect| effect.id == id);
                let effect = matches.next().ok_or(DurabilityError::Protocol {
                    offset: 0,
                    reason: "native group has no exact certified causal effect",
                })?;
                if matches.next().is_some() || !effect.matches_prepare_projection1091(descriptor) {
                    return Err(DurabilityError::Protocol {
                        offset: 0,
                        reason: "native group effect diverges from certified descriptor",
                    });
                }
                Ok((descriptor, effect.as_ref()))
            })
            .collect()
    }

    pub(super) fn publish(self, store: &mut DurableRevisionStore) {
        self.publish_inner1477(store, None);
    }

    pub(super) fn publish_with_causal1477(
        self,
        store: &mut DurableRevisionStore,
        preformed: super::transition::MigrationStagedCausal1477,
    ) {
        debug_assert!(self.revision_effect_appends.is_empty());
        debug_assert!(self.one_staged_effect1492.as_ref().is_some_and(|original| {
            preformed
                .effects
                .get(&original.id)
                .is_some_and(|effect| std::sync::Arc::ptr_eq(effect, original))
        }));
        self.publish_inner1477(store, Some(preformed));
    }

    fn publish_inner1477(
        self,
        store: &mut DurableRevisionStore,
        preformed: Option<super::transition::MigrationStagedCausal1477>,
    ) {
        publish_prepared_migration_complements(
            &mut store.migration_complements,
            &mut store.migration_complement_index,
            self.migration_appends,
        );
        for anchor in self.historical_anchor_appends {
            if let Some(existing) = store
                .historical_epoch_anchors
                .insert(anchor.effect_id, anchor)
            {
                debug_assert_eq!(existing, anchor);
            }
        }
        for (key, intent) in self.retry_appends {
            debug_assert!(!store.committed_transactions.contains_key(&key));
            store.committed_transactions.insert(key, intent);
        }
        if let Some(issued) = preformed {
            store.revision_effects = issued.effects;
            store.revision_effect_frontiers = issued.frontiers;
            store.committed_transactions = issued.committed;
            store.historical_epoch_anchors = issued.anchors;
            store.migration_complements = issued.complements;
            store.migration_complement_index = issued.complement_index;
        } else {
            assert!(
                self.one_staged_effect1492.is_none(),
                "staged COMMIT cannot use generic causal publication"
            );
            publish_prepared_revision_effects(
                &mut store.revision_effects,
                &mut store.revision_effect_frontiers,
                self.revision_effect_appends,
            );
        }
        for (remote, certificate) in self.checkpoint_adoption_appends568 {
            debug_assert!(!store.checkpoint_adoptions568.contains_key(&remote));
            store.checkpoint_adoptions568.insert(remote, certificate);
        }
        store.durable_head = self.durable_head;
    }
}
