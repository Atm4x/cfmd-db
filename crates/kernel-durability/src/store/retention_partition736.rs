use std::collections::{BTreeMap, BTreeSet};

use kernel_change::RevisionEffectId;
use kernel_lens::ComplementRetention;
use kernel_revision::Revision;
use kernel_types::RevisionId;
use sha2::{Digest, Sha256};

use super::DurableRevisionStore;
use super::portable_history::decode_generation_capsule660;
use crate::domain::{DurableTransactionIntent, DurableTransactionKey};
use crate::runtime::DurabilityError;

/// Read-only source-bound evidence for a possible mixed-retention boundary.
/// This is intentionally not an authorization to redact the original WAL,
/// causal intent, retry identity, or a retained historical source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectiveRetentionBoundary736 {
    pub expired_prefix: Vec<RevisionEffectId>,
    pub retained_suffix: Vec<RevisionEffectId>,
    pub boundary_revision: RevisionId,
    pub predecessor_effect: RevisionEffectId,
    pub first_retained_effect: RevisionEffectId,
    pub historical_source_sha256: [u8; 32],
}

impl DurableRevisionStore {
    /// Certifies an exact linear expiry/retention partition against the pinned
    /// causal, retry, complement and archived historical source authorities.
    /// It makes no mutation and never grants selective physical erasure.
    pub fn audit_selective_retention_boundary736(
        &mut self,
        revision: &Revision,
        retention_epoch: u64,
    ) -> Result<SelectiveRetentionBoundary736, DurabilityError> {
        let invalid = || DurabilityError::Protocol {
            offset: 0,
            reason: "selective retention boundary lacks an exact independently retained suffix",
        };
        let count = self.revision_effects.len();
        if self.poisoned
            || self.streaming_checkpoint.is_some()
            || revision.id() != self.durable_head
            || !self.prepared_transactions.is_empty()
            || count < 2
            || self.migration_complements.len() != count
            || self.historical_epoch_anchors.len() != count
            || self.committed_transactions.len() != count
            || !self.checkpoint_adoptions568.is_empty()
            || self.causal_checkpoint416.as_ref().is_some_and(|causal| {
                self.physical_checkpoint.as_ref().is_none_or(|physical| {
                    let source_context = self
                        .checkpoint_revision()
                        .ok()
                        .map(|source| source.semantic_context().clone());
                    source_context.is_none_or(|context| {
                        causal
                            .certify_b1_identity_checkpoint761(
                                physical,
                                &self.materialization_specs,
                                &context,
                                &self.semantic_registry,
                            )
                            .is_err()
                            && causal
                                .certify_rowfree_bag_union765(
                                    physical,
                                    &self.materialization_specs,
                                    &context,
                                    &self.semantic_registry,
                                )
                                .is_err()
                    })
                })
            })
            || self.replication.has_retention_dependents734()
            || self
                .portable_historical_epochs
                .keys()
                .any(|id| !self.revision_effects.contains_key(id))
            || self
                .checkpoint_realization
                .as_ref()
                .is_some_and(|physical| {
                    physical
                        .historical_roots()
                        .keys()
                        .any(|id| !self.revision_effects.contains_key(id))
                })
        {
            return Err(invalid());
        }

        let mut frontier = crate::store::CausalFrontiersH0007::default();
        frontier.insert(self.causal_coverage_root, BTreeSet::new());
        let mut cursor = self.causal_coverage_root;
        let mut parent = None;
        let mut seen = BTreeSet::new();
        let mut expired_prefix = Vec::new();
        let mut retained_suffix = Vec::new();
        let mut boundary_revision = None;
        for complement in &self.migration_complements {
            complement.validate().map_err(|_| invalid())?;
            let candidates = self
                .revision_effects
                .values()
                .filter(|effect| effect.source_revision == cursor)
                .collect::<Vec<_>>();
            let [effect] = candidates.as_slice() else {
                return Err(invalid());
            };
            let expected_parent = parent.into_iter().collect::<BTreeSet<_>>();
            let DurableTransactionIntent::SchemaMigration {
                migration_complement,
                ..
            } = &effect.intent
            else {
                return Err(invalid());
            };
            let key = DurableTransactionKey::new(effect.transaction_epoch, effect.transaction_id);
            let Some(anchor) = self.historical_epoch_anchors.get(&effect.id) else {
                return Err(invalid());
            };
            let Some(committed) = self.committed_transactions.get(&key) else {
                return Err(invalid());
            };
            if !seen.insert(effect.id)
                || effect.validate_identity().is_err()
                || effect.prerequisites != expected_parent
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
            let due = !matches!(
                complement.retention,
                ComplementRetention::Forever | ComplementRetention::ExternalArchive(_)
            ) && (complement.released
                || complement.release_is_due(revision.id(), retention_epoch));
            if due {
                if !retained_suffix.is_empty() {
                    return Err(invalid());
                }
                expired_prefix.push(effect.id);
                boundary_revision = Some(effect.target_revision);
            } else {
                retained_suffix.push(effect.id);
            }
            cursor = effect.target_revision;
            parent = Some(effect.id);
            frontier.insert(cursor, BTreeSet::from([effect.id]));
        }
        if cursor != self.durable_head
            || seen.len() != count
            || frontier != self.revision_effect_frontiers
            || expired_prefix.is_empty()
            || retained_suffix.is_empty()
            || self
                .migration_complements
                .last()
                .is_none_or(|last| last.target_schema != revision.semantic_revision().schema)
        {
            return Err(invalid());
        }
        let boundary_revision = boundary_revision.ok_or_else(invalid)?;
        let predecessor_effect = *expired_prefix.last().ok_or_else(invalid)?;
        let first_retained_effect = retained_suffix[0];
        let surviving = self
            .revision_effects
            .get(&first_retained_effect)
            .ok_or_else(invalid)?;
        if surviving.source_revision != boundary_revision
            || surviving.prerequisites != BTreeSet::from([predecessor_effect])
        {
            return Err(invalid());
        }

        let capsule = self.issue_historical_generation_capsule660()?;
        self.certify_historical_generation_capsule660(&capsule)?;
        let source_closures = decode_generation_capsule660(&capsule)?;
        if source_closures.len() != count || !seen.iter().all(|id| source_closures.contains_key(id))
        {
            return Err(invalid());
        }
        let historical_source_sha256 = Sha256::digest(&capsule).into();
        Ok(SelectiveRetentionBoundary736 {
            expired_prefix,
            retained_suffix,
            boundary_revision,
            predecessor_effect,
            first_retained_effect,
            historical_source_sha256,
        })
    }
}

impl DurableRevisionStore {
    /// Prepares read-only inputs for an independently replayed retained suffix.
    /// The original CPH1 material must remain transient: it still contains the
    /// expired preimage and is NOT a sanitized archive or publication token.
    pub fn issue_retained_suffix_replay_inputs737(
        &mut self,
        revision: &Revision,
        retention_epoch: u64,
    ) -> Result<
        (
            SelectiveRetentionBoundary736,
            super::recovery::HistoricalEpochMaterial,
            crate::runtime::RecoveryScan,
        ),
        DurabilityError,
    > {
        let invalid = || DurabilityError::Protocol {
            offset: 0,
            reason: "retained suffix is not independently replayable from an exact cut",
        };
        let partition = self.audit_selective_retention_boundary736(revision, retention_epoch)?;
        let material = self
            .historical_epoch_material(partition.first_retained_effect)?
            .ok_or_else(invalid)?;
        if material.checkpoint().id() > partition.boundary_revision
            || material.recovery_scan().durable_revision() != revision.id()
            || !self
                .historical_epoch_anchors
                .contains_key(&partition.first_retained_effect)
        {
            return Err(invalid());
        }
        let suffix = material
            .recovery_scan()
            .retained_suffix_from737(partition.boundary_revision, &partition.retained_suffix)
            .ok_or_else(invalid)?;
        if suffix.durable_revision() != revision.id() {
            return Err(invalid());
        }
        Ok((partition, material, suffix))
    }
}

/// A source-issued, content-free causal predecessor receipt for a prospective
/// selective retention cut. It binds only identity coordinates; no expired
/// transaction intent, complement, historical source or physical bytes are
/// represented. This receipt is not a checkpoint authority or an erasure token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SelectivePredecessorReceipt739 {
    pub boundary_revision: RevisionId,
    pub head_revision: RevisionId,
    pub boundary_schema: kernel_types::SchemaRevisionId,
    pub predecessor_effect: RevisionEffectId,
    pub first_retained_effect: RevisionEffectId,
    pub first_retained_epoch: crate::domain::IdempotencyEpoch,
    pub first_retained_transaction: kernel_types::ClientTransactionId,
    pub expired_count: u32,
    pub expired_identity_commitment: [u8; 32],
}

impl SelectivePredecessorReceipt739 {
    const TAG: [u8; 4] = *b"SPC1";
    const LEN: usize = 4 + 8 * 3 + 16 * 3 + 8 + 4 + 32 + 32;

    /// A fixed-size canonical wire candidate, not published by any writer.
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(Self::LEN);
        out.extend_from_slice(&Self::TAG);
        out.extend_from_slice(&self.boundary_revision.raw().to_le_bytes());
        out.extend_from_slice(&self.head_revision.raw().to_le_bytes());
        out.extend_from_slice(&self.boundary_schema.raw().to_le_bytes());
        out.extend_from_slice(&self.predecessor_effect.0.to_le_bytes());
        out.extend_from_slice(&self.first_retained_effect.0.to_le_bytes());
        out.extend_from_slice(&self.first_retained_transaction.raw().to_le_bytes());
        out.extend_from_slice(&self.first_retained_epoch.raw().to_le_bytes());
        out.extend_from_slice(&self.expired_count.to_le_bytes());
        out.extend_from_slice(&self.expired_identity_commitment);
        let checksum: [u8; 32] = Sha256::digest(&out).into();
        out.extend_from_slice(&checksum);
        out
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, &'static str> {
        if bytes.len() != Self::LEN
            || bytes[..4] != Self::TAG
            || Sha256::digest(&bytes[..Self::LEN - 32]).as_slice() != &bytes[Self::LEN - 32..]
        {
            return Err("invalid selective predecessor receipt framing");
        }
        fn read8(bytes: &[u8], at: &mut usize) -> u64 {
            let part: [u8; 8] = bytes[*at..*at + 8].try_into().unwrap();
            *at += 8;
            u64::from_le_bytes(part)
        }
        fn read16(bytes: &[u8], at: &mut usize) -> u128 {
            let part: [u8; 16] = bytes[*at..*at + 16].try_into().unwrap();
            *at += 16;
            u128::from_le_bytes(part)
        }
        let mut at = 4;
        let boundary_revision = RevisionId::new(read8(bytes, &mut at));
        let head_revision = RevisionId::new(read8(bytes, &mut at));
        let boundary_schema = kernel_types::SchemaRevisionId::new(read8(bytes, &mut at));
        let predecessor_effect = RevisionEffectId(read16(bytes, &mut at));
        let first_retained_effect = RevisionEffectId(read16(bytes, &mut at));
        let first_retained_transaction =
            kernel_types::ClientTransactionId::new(read16(bytes, &mut at));
        let first_retained_epoch = crate::domain::IdempotencyEpoch::new(read8(bytes, &mut at));
        let expired_count = u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
        at += 4;
        let expired_identity_commitment = bytes[at..at + 32].try_into().unwrap();
        let result = Self {
            boundary_revision,
            head_revision,
            boundary_schema,
            predecessor_effect,
            first_retained_effect,
            first_retained_epoch,
            first_retained_transaction,
            expired_count,
            expired_identity_commitment,
        };
        if result.encode() != bytes
            || result.boundary_revision >= result.head_revision
            || result.expired_count == 0
            || result.predecessor_effect == result.first_retained_effect
        {
            return Err("invalid selective predecessor receipt coordinates");
        }
        Ok(result)
    }
}

impl DurableRevisionStore {
    /// Issues a read-only, raw-free identity skeleton from the *original* exact
    /// pinned causal authority. Authentication of a future persisted receipt
    /// still requires the single checkpoint publication protocol.
    pub fn issue_selective_predecessor_receipt739(
        &mut self,
        revision: &Revision,
        retention_epoch: u64,
    ) -> Result<SelectivePredecessorReceipt739, DurabilityError> {
        let invalid = || DurabilityError::Protocol {
            offset: 0,
            reason: "selective predecessor receipt lacks exact original causal lineage",
        };
        let partition = self.audit_selective_retention_boundary736(revision, retention_epoch)?;
        let successor = self
            .revision_effects
            .get(&partition.first_retained_effect)
            .ok_or_else(invalid)?;
        let parent = self
            .revision_effects
            .get(&partition.predecessor_effect)
            .ok_or_else(invalid)?;
        let DurableTransactionIntent::SchemaMigration {
            migration_complement,
            ..
        } = &successor.intent
        else {
            return Err(invalid());
        };
        if parent.target_revision != partition.boundary_revision
            || successor.source_revision != partition.boundary_revision
            || successor.prerequisites != BTreeSet::from([parent.id])
            || self
                .historical_epoch_anchors
                .get(&successor.id)
                .is_none_or(|anchor| anchor.source_schema != migration_complement.source_schema)
        {
            return Err(invalid());
        }
        let DurableTransactionIntent::SchemaMigration {
            migration_complement: predecessor_migration,
            ..
        } = &parent.intent
        else {
            return Err(invalid());
        };
        if predecessor_migration.target_schema != migration_complement.source_schema {
            return Err(invalid());
        }
        let mut digest = Sha256::new();
        digest.update(b"CFMD-EXPIRED-CAUSAL-IDENTITIES-739");
        let expired_count = u32::try_from(partition.expired_prefix.len()).map_err(|_| invalid())?;
        digest.update(expired_count.to_le_bytes());
        for id in &partition.expired_prefix {
            let effect = self.revision_effects.get(id).ok_or_else(invalid)?;
            effect.validate_identity().map_err(|_| invalid())?;
            digest.update(id.0.to_le_bytes());
            digest.update(effect.source_revision.raw().to_le_bytes());
            digest.update(effect.target_revision.raw().to_le_bytes());
            digest.update(effect.transaction_epoch.raw().to_le_bytes());
            digest.update(effect.transaction_id.raw().to_le_bytes());
        }
        let result = SelectivePredecessorReceipt739 {
            boundary_revision: partition.boundary_revision,
            head_revision: revision.id(),
            boundary_schema: migration_complement.source_schema,
            predecessor_effect: partition.predecessor_effect,
            first_retained_effect: partition.first_retained_effect,
            first_retained_epoch: successor.transaction_epoch,
            first_retained_transaction: successor.transaction_id,
            expired_count,
            expired_identity_commitment: digest.finalize().into(),
        };
        Ok(result)
    }

    /// Reissue against the pinned source rather than trusting a decoded wire
    /// candidate or any client-supplied identity claim.
    pub fn certify_selective_predecessor_receipt739(
        &mut self,
        revision: &Revision,
        retention_epoch: u64,
        candidate: &SelectivePredecessorReceipt739,
    ) -> Result<(), DurabilityError> {
        if &self.issue_selective_predecessor_receipt739(revision, retention_epoch)? != candidate {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "selective predecessor receipt conflicts with original causal authority",
            });
        }
        Ok(())
    }
}

impl DurableRevisionStore {
    /// Historical CFJP products require the exact committed source on ordinary
    /// native single-file rotations too, not just explicitly finite retention.
    pub(super) fn archive_replay_source_h0002(&self) -> bool {
        !self.revision_effects.is_empty()
            && self.portable_relation_archive1049()
            && self
                .causal_checkpoint416
                .as_ref()
                .is_some_and(|causal| causal.images.iter().any(|image| image.is_key_product1136()))
    }

    /// Preserve the original native data transcript before the first schema
    /// cut, including mixed effects that need their original B1 and model.
    pub(super) fn initial_mixed_archive1225(&self) -> bool {
        self.backend.is_single_file()
            && self
                .revision_effect_frontiers
                .get(&self.causal_coverage_root)
                .is_some_and(|ids| ids.is_empty())
            && !self.replication.has_retention_dependents734()
            && self.historical_epoch_anchors.is_empty()
            && self.portable_historical_epochs.is_empty()
            && self.retained_portable_checkpoint817.is_none()
            && self.migration_complements.is_empty()
            && self.prepared_transactions.is_empty()
            && self.checkpoint_adoptions568.is_empty()
            && self.revision_effects.values().all(|effect| {
                matches!(
                    effect.intent,
                    DurableTransactionIntent::RelationData { .. }
                        | DurableTransactionIntent::MixedRevision { .. }
                )
            })
            && self.revision_effects.values().any(|effect| {
                matches!(
                    effect.intent,
                    DurableTransactionIntent::MixedRevision { .. }
                )
            })
            && (self.early_source687.is_some() || self.checkpoint.id() == self.causal_coverage_root)
    }

    pub(super) fn certify_initial_mixed_archive1225(
        &self,
        source: &super::portable_history::PortableHistoricalEpochClosure,
        head: RevisionId,
    ) -> Result<(), DurabilityError> {
        let invalid = || DurabilityError::Protocol {
            offset: 0,
            reason: "mixed native archive differs from retained causal lineage",
        };
        let root = self.causal_coverage_root;
        let metadata = &source.metadata;
        let scan = &source.recovery_scan;
        let chain = self
            .revision_transition_records_back_to(root, head)?
            .ok_or_else(invalid)?;
        if source.effect_id.0 != 0
            || source.checkpoint.id() != root
            || head > self.durable_head
            || self
                .revision_effect_frontiers
                .get(&root)
                .is_none_or(|ids| !ids.is_empty())
            || scan.base_revision() != root
            || scan.durable_revision() != head
            || scan.tail_status() != &crate::runtime::TailStatus::Clean
            || !scan.unresolved_prepares().is_empty()
            || !scan.replication_authority_frames().is_empty()
            || metadata.causal_coverage_root != Some(root)
            || metadata.revision_effect_frontiers.len() != 1
            || metadata
                .revision_effect_frontiers
                .get(&root)
                .is_none_or(|ids| !ids.is_empty())
            || !metadata.revision_effects.is_empty()
            || metadata.early_source687.is_some()
            || metadata.retained_portable_checkpoint817.is_some()
            || metadata.historical_generation_capsule660.is_some()
            || !metadata.historical_epoch_anchors.is_empty()
            || !metadata.migration_complements.is_empty()
            || !metadata.checkpoint_adoptions568.is_empty()
            || metadata.checkpoint_realization.is_some()
            || metadata.physical_checkpoint.as_ref().is_none_or(|image| {
                image.revision != root
                    || image.schema_revision != source.checkpoint.semantic_revision().schema
                    || image.validate().is_err()
                    || metadata
                        .causal_checkpoint416
                        .as_ref()
                        .is_some_and(|causal| {
                            causal
                                .certify_required_coverage416(
                                    image,
                                    &metadata.materializations,
                                    source.checkpoint.semantic_context(),
                                )
                                .is_err()
                        })
            })
            || scan.committed().len() != chain.len()
            || scan
                .committed()
                .iter()
                .zip(chain.iter().rev())
                .any(|(commit, effect)| {
                    let descriptor = &commit.descriptor;
                    !matches!(
                        descriptor.intent,
                        DurableTransactionIntent::RelationData { .. }
                            | DurableTransactionIntent::MixedRevision { .. }
                    ) || descriptor.revision_effect_id != Some(effect.id)
                        || descriptor.source_revision != effect.source_revision
                        || descriptor.target_revision != effect.target_revision
                        || descriptor.transaction_id != effect.transaction_id
                        || descriptor.idempotency_epoch != effect.transaction_epoch
                        || descriptor.atomic_group1213() != effect.atomic_group1213
                        || descriptor.intent != effect.intent
                        || descriptor.change.canonical_causal_projection() != effect.change
                })
        {
            return Err(invalid());
        }
        if let Some(proof) = &metadata.replay_cut_h0001 {
            proof
                .verify_metadata(metadata)
                .and_then(|_| {
                    proof.verify_checkpoint(
                        root,
                        source.checkpoint.semantic_revision(),
                        source.generation,
                    )
                })
                .map_err(|_| invalid())?;
        }
        super::causal_ledger::validate_revision_effect_state(
            root,
            &metadata.revision_effects,
            &metadata.revision_effect_frontiers,
        )?;
        Ok(())
    }

    pub(super) fn certify_retained_initial_mixed_archive1225(&self) -> Result<(), DurabilityError> {
        if let Some(archive) = &self.early_source687 {
            archive.visit_closures1028(|source| {
                if source.recovery_scan.committed().iter().any(|entry| {
                    matches!(
                        entry.descriptor.intent,
                        DurableTransactionIntent::MixedRevision { .. }
                    )
                }) {
                    self.certify_initial_mixed_archive1225(
                        source,
                        source.recovery_scan.durable_revision(),
                    )?;
                }
                Ok(())
            })?;
        }
        Ok(())
    }

    pub(super) fn portable_relation_archive1049(&self) -> bool {
        !self.replication.has_retention_dependents734()
            && self.historical_epoch_anchors.is_empty()
            && self.portable_historical_epochs.is_empty()
            && self.migration_complements.is_empty()
            && self.prepared_transactions.is_empty()
            && self.checkpoint_adoptions568.is_empty()
            && self.revision_effects.values().all(|effect| {
                matches!(effect.intent, DurableTransactionIntent::RelationData { .. })
            })
    }

    pub(super) fn finite_relation_history1048(&self) -> bool {
        !self.replication.has_retention_dependents734()
            && self.historical_epoch_anchors.is_empty()
            && self.prepared_transactions.is_empty()
            && self
                .revision_effects
                .values()
                .all(|effect| effect.intent.relation_retention805().is_some())
            && self.revision_effects.values().any(|effect| {
                matches!(
                    effect.intent.relation_retention805(),
                    Some(
                        crate::domain::RelationDataRetention805::UntilEpoch(_)
                            | crate::domain::RelationDataRetention805::UntilRevision(_)
                    )
                )
            })
    }

    pub(super) fn published_relation_cut1046(&self) -> Result<bool, DurabilityError> {
        if self.backend.is_volatile()
            || (self.retained_portable_checkpoint817.is_none()
                && self.early_source687.is_none()
                && !self.certified_partial_root_h0016())
            || self.causal_coverage_root > self.checkpoint.id()
            || !self.historical_epoch_anchors.is_empty()
            || !self.portable_historical_epochs.is_empty()
            || !self.migration_complements.is_empty()
            || self.revision_effects.values().any(|effect| {
                !matches!(effect.intent, DurableTransactionIntent::RelationData { .. })
            })
            || self
                .revision_effect_frontiers
                .get(&self.causal_coverage_root)
                .is_none_or(|frontier| frontier.is_empty())
        {
            return Ok(false);
        }
        self.published_relative_root_with_archive1048(self.backend.is_single_file())
    }

    pub(super) fn published_relative_root1046(&self) -> Result<bool, DurabilityError> {
        self.published_relative_root_with_archive1048(false)
    }

    fn published_relative_root_with_archive1048(
        &self,
        check_archive: bool,
    ) -> Result<bool, DurabilityError> {
        if self.backend.is_volatile()
            || self.causal_coverage_root > self.checkpoint.id()
            || self
                .revision_effect_frontiers
                .get(&self.causal_coverage_root)
                .is_none_or(|frontier| frontier.is_empty())
        {
            return Ok(false);
        }
        if self.backend.is_single_file() {
            let mut reader = self.backend.single_file_source_reader856()?;
            let view = reader.generation_view()?;
            let metadata = reader
                .with_section_reader(
                    crate::single_file::SingleFileSectionKind::Metadata,
                    0,
                    |reader, len| {
                        crate::metadata::decode_from_reader(reader, len)
                            .map_err(|reason| DurabilityError::Corruption { offset: 0, reason })
                    },
                )?
                .ok_or(DurabilityError::Protocol {
                    offset: 0,
                    reason: "relative source lacks published metadata",
                })?;
            let published = view.generation == self.generation
                && reader.generation_view()? == view
                && metadata.causal_coverage_root == Some(self.causal_coverage_root);
            if published
                && check_archive
                && metadata.early_source687.as_ref()
                    != self
                        .early_source687
                        .as_ref()
                        .map(super::portable_history::EarlySourceArchive1028::frames)
            {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "relative Single-file historical archive differs from published owner",
                });
            }
            return Ok(published);
        }
        let directory = self.backend.directory_root()?;
        let owner = self.backend.published_metadata1035()?;
        if owner.causal_root1046() != Some(self.causal_coverage_root) {
            return Ok(false);
        }
        let manifest = super::manifest::read_current_manifest(directory)?;
        owner.validate_current(
            directory,
            manifest,
            self.early_source687
                .as_ref()
                .map(super::portable_history::EarlySourceArchive1028::frames),
        )?;
        Ok(
            manifest.generation == self.generation
                && manifest.base_revision == self.checkpoint.id(),
        )
    }

    pub(super) fn certify_relation_archive1046(
        &self,
        source: &super::portable_history::PortableHistoricalEpochClosure,
        head: RevisionId,
    ) -> Result<(), DurabilityError> {
        self.historical_causal_read1319()
            .certify_relation_archive1046(source, head)
    }

    pub(super) fn certify_published_early_source1048(
        &self,
        source: &super::portable_history::PortableHistoricalEpochClosure,
        root: RevisionId,
    ) -> Result<(), DurabilityError> {
        self.historical_causal_read1319()
            .certify_published_early_source1048(source, root)
    }

    /// The publisher checks the exact *final* archive arguments, not only
    /// in-memory sources before issue_early_source687. In a relative cut an
    /// unbound GHG1 or newly archived old-generation C687 is never published.
    pub(super) fn certify_retained_publication_sources747(
        &self,
        early: Option<&crate::history_frames1034::HistoryFrames1034>,
        capsule: Option<&[u8]>,
    ) -> Result<(), DurabilityError> {
        self.certify_retained_publication_sources_with_decoded1455(early, capsule, None)
    }

    pub(super) fn certify_retained_publication_sources_with_decoded1455(
        &self,
        early: Option<&crate::history_frames1034::HistoryFrames1034>,
        capsule: Option<&[u8]>,
        proved: Option<&std::collections::BTreeMap<RevisionEffectId, Vec<u8>>>,
    ) -> Result<(), DurabilityError> {
        let root = self.causal_coverage_root;
        if root >= self.durable_head
            || self
                .revision_effect_frontiers
                .get(&root)
                .is_none_or(|frontier| frontier.is_empty())
        {
            return Ok(());
        }
        let invalid = || DurabilityError::Protocol {
            offset: 0,
            reason: "relative checkpoint publication has unbound historical source bytes",
        };
        if self.published_relation_cut1046()? {
            if capsule.is_some() {
                return Err(invalid());
            }
            let archive = super::portable_history::EarlySourceArchive1028::from_persisted(
                early.ok_or_else(invalid)?.clone(),
            );
            return archive.visit_closures1028(|source| {
                self.certify_relation_archive1046(source, self.durable_head)
            });
        }
        let published_relative = self.published_relative_root1046()?;
        if early
            != self
                .early_source687
                .as_ref()
                .map(super::portable_history::EarlySourceArchive1028::frames)
        {
            return Err(invalid());
        }
        if let Some(archive) = &self.early_source687 {
            archive.visit_closures1028(|source| {
                if published_relative {
                    self.certify_published_early_source1048(source, root)
                } else {
                    self.certify_boundary_normalized_closure746(source, root)
                }
            })?;
        }
        if self.historical_epoch_anchors.is_empty() {
            if capsule.is_some() {
                return Err(invalid());
            }
        } else {
            let archive = capsule.ok_or_else(invalid)?;
            let decoded;
            let sources = match proved {
                Some(exact) => exact,
                None => {
                    decoded = super::portable_history::decode_generation_capsule660(archive)?;
                    &decoded
                }
            };
            if sources.len() != self.historical_epoch_anchors.len()
                || if published_relative {
                    self.portable_historical_epochs
                        .iter()
                        .any(|(id, bytes)| sources.get(id) != Some(bytes))
                        || sources.keys().any(|id| {
                            !self.portable_historical_epochs.contains_key(id)
                                && self
                                    .historical_epoch_anchors
                                    .get(id)
                                    .is_none_or(|anchor| anchor.generation != self.generation)
                        })
                } else {
                    *sources != self.portable_historical_epochs
                }
            {
                return Err(invalid());
            }
            for (&id, bytes) in sources {
                let source =
                    super::portable_history::PortableHistoricalEpochClosure::decode(bytes)?;
                if source.effect_id != id
                    || self
                        .historical_epoch_anchors
                        .get(&id)
                        .is_none_or(|anchor| anchor.generation != source.generation)
                {
                    return Err(invalid());
                }
                if published_relative {
                    self.certify_boundary_normalized_closure_prefix1046(&source, root)?;
                } else {
                    self.certify_boundary_normalized_closure746(&source, root)?;
                }
            }
        }
        Ok(())
    }

    /// Enforce that a relative causal coverage cut is closed under every
    /// historical owner before writing a replacement generation. This is a
    /// publication preflight, not a substitute for source-issued erasure proof.
    /// An unsanitized CPH1/early source is never allowed to be published behind
    /// the relative root even when the causal effect and retry maps were cut.
    pub(super) fn certify_retained_historical_source_closure745(
        &self,
    ) -> Result<(), DurabilityError> {
        self.certify_retained_historical_source_closure_at1046(false, None, None)
    }

    // Native single-file publication validates the newly issued causal image
    // separately, before installing it; at preflight the stored image still
    // belongs to the active checkpoint rather than the future head.
    pub(super) fn certify_retained_historical_source_closure_at1046(
        &self,
        native_single_file: bool,
        candidate: Option<&BTreeMap<RevisionEffectId, Vec<u8>>>,
        destination: Option<(
            &kernel_schema::SemanticContext,
            &[crate::DurableMaterializationSpec],
        )>,
    ) -> Result<(), DurabilityError> {
        self.certify_retained_historical_source_closure1341(
            native_single_file,
            candidate,
            destination,
            None,
        )
    }

    pub(super) fn certify_retained_historical_source_closure1341(
        &self,
        native_single_file: bool,
        candidate: Option<&BTreeMap<RevisionEffectId, Vec<u8>>>,
        destination: Option<(
            &kernel_schema::SemanticContext,
            &[crate::DurableMaterializationSpec],
        )>,
        cold_active: Option<&super::single_file_backend::VerifiedColdAnchors1341>,
    ) -> Result<(), DurabilityError> {
        let invalid = || DurabilityError::Protocol {
            offset: 0,
            reason: "relative causal checkpoint retains a predecessor historical source",
        };
        let root = self.causal_coverage_root;
        let boundary = self
            .revision_effect_frontiers
            .get(&root)
            .ok_or_else(invalid)?;
        if boundary.is_empty() {
            return Ok(());
        }
        let published_relation_cut = self.published_relation_cut1046()?;
        let published_relative = self.published_relative_root1046()?;
        let disk_sources = published_relative && self.backend.is_single_file();
        if cold_active.is_some_and(|proof| {
            !disk_sources
                || !native_single_file
                || candidate.is_some()
                || destination.is_some()
                || !proof.matches(self)
        }) {
            return Err(invalid());
        }
        if root >= self.durable_head
            || boundary.len() != 1
            || !self.prepared_transactions.is_empty()
            || !self.checkpoint_adoptions568.is_empty()
            || self.replication.has_retention_dependents734()
            || self.causal_checkpoint416.as_ref().is_some_and(|causal| {
                self.physical_checkpoint.as_ref().is_none_or(|physical| {
                    if self.certified_partial_root_h0016() && causal.revision == root {
                        causal
                            .certify_required_coverage416(
                                physical,
                                &self.materialization_specs,
                                self.checkpoint.semantic_context(),
                            )
                            .is_err()
                    } else if published_relative {
                        let expected = if native_single_file {
                            self.checkpoint.id()
                        } else {
                            self.durable_head
                        };
                        // Directory installs the independently certified destination image before this
                        // preflight. The active published checkpoint can be from the previous schema.
                        // Validate the full candidate with the exact destination context, never by
                        // weakening the physical schema or required materialization checks.
                        let (context, specs) = destination.unwrap_or((
                            self.checkpoint.semantic_context(),
                            &self.materialization_specs,
                        ));
                        causal.revision != expected
                            || causal
                                .certify_required_coverage416(physical, specs, context)
                                .is_err()
                    } else {
                        causal.revision != self.durable_head
                            || self.checkpoint_revision().ok().is_none_or(|checkpoint| {
                                causal
                                    .certify_rowfree_bag_union765(
                                        physical,
                                        &self.materialization_specs,
                                        checkpoint.semantic_context(),
                                        &self.semantic_registry,
                                    )
                                    .is_err()
                            })
                    }
                })
            })
        {
            return Err(invalid());
        }
        super::causal_ledger::validate_revision_effect_state(
            root,
            &self.revision_effects,
            &self.revision_effect_frontiers,
        )?;
        let new_source = |id: &RevisionEffectId| {
            if published_relative
                && self
                    .historical_epoch_anchors
                    .get(id)
                    .is_some_and(|anchor| anchor.generation == self.generation)
            {
                candidate.and_then(|sources| sources.get(id))
            } else {
                None
            }
        };
        if (!published_relative
            && self.historical_epoch_anchors.len() != self.portable_historical_epochs.len())
            || self.historical_epoch_anchors.keys().any(|id| {
                !self.revision_effects.contains_key(id)
                    || (!disk_sources
                        && !self.portable_historical_epochs.contains_key(id)
                        && new_source(id).is_none())
            })
            || self
                .portable_historical_epochs
                .keys()
                .any(|id| !self.historical_epoch_anchors.contains_key(id))
            || self
                .checkpoint_realization
                .as_ref()
                .is_some_and(|physical| {
                    physical
                        .historical_roots()
                        .keys()
                        .any(|id| !self.revision_effects.contains_key(id))
                })
            || self.committed_transactions.values().any(|entry| {
                entry.shared_effect().is_some_and(|effect| {
                    self.revision_effects
                        .get(&effect.id)
                        .is_none_or(|original| original.as_ref() != effect.as_ref())
                }) || entry.target_revision() < root
            })
        {
            return Err(invalid());
        }
        let retained_migrations = self
            .revision_effects
            .values()
            .filter(|effect| {
                matches!(
                    effect.intent,
                    DurableTransactionIntent::SchemaMigration { .. }
                )
            })
            .count();
        if self.migration_complements.len() < retained_migrations {
            return Err(invalid());
        }
        let expired_complement_count = self.migration_complements.len() - retained_migrations;
        if self
            .migration_complements
            .iter()
            .take(expired_complement_count)
            .any(|step| {
                step.validate().is_err() || !step.released || step.local_complement.is_some()
            })
        {
            return Err(invalid());
        }
        for ((effect, intent_complement), complement) in self
            .revision_effects
            .values()
            .filter_map(|effect| match &effect.intent {
                DurableTransactionIntent::SchemaMigration {
                    migration_complement,
                    ..
                } => Some((effect, migration_complement)),
                _ => None,
            })
            .zip(
                self.migration_complements
                    .iter_from(expired_complement_count),
            )
        {
            if effect.source_revision < root
                || complement.validate().is_err()
                || intent_complement.source_schema != complement.source_schema
                || intent_complement.target_schema != complement.target_schema
                || intent_complement.lens_spec != complement.lens_spec
                || intent_complement.semantic_pins != complement.semantic_pins
                || intent_complement.encoding_version != complement.encoding_version
                || intent_complement.retention != complement.retention
                || !self.historical_epoch_anchors.contains_key(&effect.id)
            {
                return Err(invalid());
            }
        }
        let mut disk = if disk_sources {
            Some(self.backend.single_file_source_reader856()?)
        } else {
            None
        };
        for (&id, anchor) in &self.historical_epoch_anchors {
            if cold_active.is_some_and(|proof| proof.contains(&id))
                && anchor.generation == self.generation
                && !self.portable_historical_epochs.contains_key(&id)
            {
                // Exact original closure was decoded, compared and then
                // destroyed before advancing to the next current anchor.
                continue;
            }
            let bytes = if let Some(reader) = &mut disk {
                if let Some(bytes) = reader.read_portable_historical_epoch(id)? {
                    if self
                        .portable_historical_epochs
                        .get(&id)
                        .is_some_and(|local| local != &bytes)
                        || candidate
                            .and_then(|sources| sources.get(&id))
                            .is_some_and(|issued| issued != &bytes)
                    {
                        return Err(invalid());
                    }
                    std::borrow::Cow::Owned(bytes)
                } else {
                    std::borrow::Cow::Borrowed(new_source(&id).ok_or_else(invalid)?)
                }
            } else {
                std::borrow::Cow::Borrowed(
                    self.portable_historical_epochs
                        .get(&id)
                        .or_else(|| new_source(&id))
                        .ok_or_else(invalid)?,
                )
            };
            self.certify_retained_history_member1341(id, anchor, &bytes, published_relative)?;
        }
        if let Some(archive) = &self.early_source687 {
            archive.visit_closures1028(|source| {
                if published_relation_cut {
                    return self.certify_relation_archive1046(source, self.checkpoint.id());
                }
                if published_relative {
                    self.certify_published_early_source1048(source, root)?;
                } else {
                    self.certify_boundary_normalized_closure746(source, root)?;
                }
                if source.checkpoint.id() < root
                    || source.recovery_scan.base_revision() < root
                    || source
                        .metadata
                        .causal_coverage_root
                        .is_some_and(|revision| revision < root)
                    || source
                        .recovery_scan
                        .committed()
                        .iter()
                        .any(|record| record.descriptor.source_revision < root)
                {
                    return Err(invalid());
                }
                Ok(())
            })?;
        }
        Ok(())
    }
    pub(super) fn certify_retained_history_member1341(
        &self,
        id: RevisionEffectId,
        anchor: &super::HistoricalEpochAnchor,
        bytes: &[u8],
        published_relative: bool,
    ) -> Result<(), DurabilityError> {
        let invalid = || DurabilityError::Protocol {
            offset: 0,
            reason: "relative causal checkpoint retains a predecessor historical source",
        };
        let root = self.causal_coverage_root;
        let source = super::portable_history::PortableHistoricalEpochClosure::decode(bytes)?;
        if source.generation != anchor.generation {
            return Err(invalid());
        }
        if published_relative {
            self.certify_boundary_normalized_closure_prefix1046(&source, root)?;
        } else {
            self.certify_boundary_normalized_closure746(&source, root)?;
        }
        if source.effect_id != id
            || source.checkpoint.id() < root
            || source.recovery_scan.base_revision() < root
            || source
                .metadata
                .causal_coverage_root
                .is_some_and(|revision| revision < root)
            || source.metadata.early_source687.is_some()
            || source.metadata.historical_generation_capsule660.is_some()
            || source
                .recovery_scan
                .committed()
                .iter()
                .any(|record| record.descriptor.source_revision < root)
        {
            return Err(invalid());
        }
        Ok(())
    }
}

impl DurableRevisionStore {
    pub(super) fn original_relation_material1048(
        &self,
    ) -> Result<(super::recovery::HistoricalEpochMaterial, [u8; 32]), DurabilityError> {
        let (current, digest) = self.read_current_persisted_material1047()?;
        if current.checkpoint().id() == self.causal_coverage_root {
            return Ok((current, digest));
        }
        let invalid = || DurabilityError::Protocol {
            offset: 0,
            reason: "retained relation source does not cover the current causal root",
        };
        let archive = self.early_source687.as_ref().ok_or_else(invalid)?;
        if current.metadata().early_source687.as_ref() != Some(archive.frames())
            || (!self.published_relation_cut1046()? && !self.finite_relation_history1048())
        {
            return Err(invalid());
        }
        archive.visit_closures1028(|source| {
            self.certify_relation_archive1046(source, current.checkpoint().id())
        })?;
        let material = archive
            .merge_before(
                current.generation(),
                current.checkpoint(),
                current.recovery_scan(),
            )?
            .ok_or_else(invalid)?;
        use sha2::Digest;
        let mut commitment = sha2::Sha256::new();
        commitment.update(b"cfmd.retained-relation-source.v1");
        commitment.update(current.generation().to_le_bytes());
        for frame in archive.frames().frames() {
            commitment.update((frame.bytes().len() as u64).to_le_bytes());
            commitment.update(frame.bytes());
        }
        commitment.update(digest);
        Ok((material, commitment.finalize().into()))
    }
}

/// Published-generation-bound original WAL classification; no publication rights.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OriginalRelationRetentionBoundary805 {
    pub expired_prefix: Vec<RevisionEffectId>,
    pub retained_suffix: Vec<RevisionEffectId>,
    pub boundary_revision: RevisionId,
    pub predecessor_effect: RevisionEffectId,
    pub first_retained_effect: RevisionEffectId,
    pub original_wal_sha256: [u8; 32],
}

impl DurableRevisionStore {
    /// Reissues an exact policy-derived boundary from the original published
    /// WAL and retry ledger. A source must cover the complete retained causal range.
    pub fn audit_original_relation_retention_partition805(
        &mut self,
        head: &Revision,
        retention_epoch: u64,
    ) -> Result<OriginalRelationRetentionBoundary805, DurabilityError> {
        self.audit_original_relation_retention_partition_by_id807(head.id(), retention_epoch)
    }

    /// Same original WAL identity check for a rowless head; no synthetic Revision.
    pub fn audit_original_relation_retention_partition_by_id807(
        &mut self,
        head: RevisionId,
        retention_epoch: u64,
    ) -> Result<OriginalRelationRetentionBoundary805, DurabilityError> {
        let (source, digest) = self.original_relation_material1048()?;
        self.original_relation_partition1047(head, retention_epoch, &source, digest)
    }

    fn original_relation_partition1047(
        &self,
        head: RevisionId,
        retention_epoch: u64,
        source: &super::recovery::HistoricalEpochMaterial,
        original_wal_sha256: [u8; 32],
    ) -> Result<OriginalRelationRetentionBoundary805, DurabilityError> {
        let invalid = || DurabilityError::Protocol {
            offset: 0,
            reason: "RelationData retention lacks exact original WAL and retry-bound policy",
        };
        let count = self.revision_effects.len();
        let scan = source.recovery_scan();
        if self.poisoned
            || self.streaming_checkpoint.is_some()
            || head != self.durable_head
            || !self.prepared_transactions.is_empty()
            || count < 2
            || self.committed_transactions.len() != count
            || self.replication.has_retention_dependents734()
            || self.backend.is_volatile()
            || source.generation() != self.generation
            || source.checkpoint().id() != self.causal_coverage_root
            || scan.base_revision() != self.causal_coverage_root
            || scan.durable_revision() != head
            || scan.committed().len() != count
            || (self.checkpoint.id() == self.causal_coverage_root
                && scan.next_lsn() != self.wal.next_lsn())
            || scan.tail_status() != &crate::runtime::TailStatus::Clean
            || !scan.unresolved_prepares().is_empty()
            || !scan.replication_authority_frames().is_empty()
            || !scan
                .committed_transactions()
                .iter()
                .eq(self.committed_transactions.iter())
            || scan
                .committed()
                .last()
                .is_none_or(|last| last.descriptor.target_revision != head)
        {
            return Err(invalid());
        }
        let mut cursor = self.causal_coverage_root;
        let seed = self
            .revision_effect_frontiers
            .get(&cursor)
            .ok_or_else(invalid)?;
        if seed.len() > 1 {
            return Err(invalid());
        }
        let mut predecessor = seed.iter().next().copied();
        let mut seen = BTreeSet::new();
        let mut frontier = crate::store::CausalFrontiersH0007::default();
        frontier.insert(cursor, seed.clone());
        let mut expired = Vec::new();
        let mut retained = Vec::new();
        let mut boundary = None;
        for original in scan.committed() {
            let descriptor = &original.descriptor;
            let id = descriptor.revision_effect_id.ok_or_else(invalid)?;
            let effect = self.revision_effects.get(&id).ok_or_else(invalid)?;
            let Some(policy) = descriptor.intent.relation_retention805() else {
                return Err(invalid());
            };
            let key = DurableTransactionKey::new(effect.transaction_epoch, effect.transaction_id);
            let Some(committed) = self.committed_transactions.get(&key) else {
                return Err(invalid());
            };
            if !seen.insert(id)
                || effect.validate_identity().is_err()
                || descriptor.source_revision != cursor
                || descriptor.intent != effect.intent
                || descriptor.change.canonical_causal_projection() != effect.change
                || descriptor.transaction_id != effect.transaction_id
                || descriptor.idempotency_epoch != effect.transaction_epoch
                || descriptor.target_revision != effect.target_revision
                || effect.prerequisites != predecessor.into_iter().collect::<BTreeSet<_>>()
                || committed.target_revision() != effect.target_revision
                || !committed.same_client_intent(&effect.intent)
            {
                return Err(invalid());
            }
            if policy.release_is_due(head, retention_epoch) {
                if !retained.is_empty() {
                    return Err(invalid());
                }
                expired.push(id);
                boundary = Some(effect.target_revision);
            } else {
                retained.push(id);
            }
            cursor = effect.target_revision;
            predecessor = Some(id);
            frontier.insert(cursor, BTreeSet::from([id]));
        }
        if cursor != head
            || seen.len() != count
            || frontier != self.revision_effect_frontiers
            || expired.is_empty()
            || retained.is_empty()
        {
            return Err(invalid());
        }
        let boundary_revision = boundary.ok_or_else(invalid)?;
        if scan.committed().iter().any(|record| {
            record.descriptor.target_revision > boundary_revision
                && record
                    .descriptor
                    .intent
                    .relational_causal_observations()
                    .iter()
                    .any(|observation| {
                        observation.observed_revision < boundary_revision
                            && (observation
                                .forest_cohort_receipt732
                                .is_some_and(|receipt| receipt.native_source1160.is_some())
                                || record.descriptor.intent.client_guard_digest().is_some_and(
                                    crate::ClientIntentGuardDigest::is_atomic_group_guarded1219,
                                ))
                    })
        }) {
            return Err(invalid());
        }
        let predecessor_effect = *expired.last().ok_or_else(invalid)?;
        let first_retained_effect = retained[0];
        let surviving = self
            .revision_effects
            .get(&first_retained_effect)
            .ok_or_else(invalid)?;
        if surviving.source_revision != boundary_revision
            || surviving.prerequisites != BTreeSet::from([predecessor_effect])
        {
            return Err(invalid());
        }
        Ok(OriginalRelationRetentionBoundary805 {
            expired_prefix: expired,
            retained_suffix: retained,
            boundary_revision,
            predecessor_effect,
            first_retained_effect,
            original_wal_sha256,
        })
    }
}

/// The original published checkpoint and complete committed WAL are carried
/// together with the canonical retention projection. The fields are private:
/// an external caller cannot manufacture a boundary source from terminal data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OriginalRelationBoundarySource813 {
    material: super::recovery::HistoricalEpochMaterial,
    retained: OriginalRelationRetainedScan808,
}

impl OriginalRelationBoundarySource813 {
    pub fn checkpoint(&self) -> &Revision {
        self.material.checkpoint()
    }
    pub fn original_scan(&self) -> &crate::runtime::RecoveryScan {
        self.material.recovery_scan()
    }
    pub fn material1048(&self) -> &super::recovery::HistoricalEpochMaterial {
        &self.material
    }
    pub fn retained(&self) -> &OriginalRelationRetainedScan808 {
        &self.retained
    }

    /// Whether an exact live boundary owner is also an inverse preimage of
    /// the retained suffix. False means it remains live at HEAD. This uses
    /// the immutable original source, not a caller-mutated audit projection.
    /// Neither result grants permission to release a query FIFO pin.
    pub fn boundary_carrier_required_by_inverse_h0015(
        &self,
        claim: &kernel_model::Carrier,
    ) -> Result<bool, DurabilityError> {
        let dependencies = &self.retained.dependencies;
        dependencies.certify_boundary_carrier_h0015(claim)?;
        let key = (claim.owner(), claim.occurrence());
        Ok(dependencies
            .crossing_inverse_preimages
            .binary_search_by_key(&key, |owner| (owner.owner(), owner.occurrence()))
            .is_ok())
    }

    /// Verify the exact physical cut against its original committed PREPARE,
    /// not a caller-generated digest or the terminal physical image.
    pub fn certify_boundary_physical_h0015(
        &self,
        boundary: &crate::DurablePhysicalCheckpointImage,
    ) -> Result<(), DurabilityError> {
        let invalid = || DurabilityError::Protocol {
            offset: 0,
            reason: "retention boundary physical image differs from original committed source",
        };
        let partition = &self.retained.dependencies.partition;
        let committed = self
            .material
            .recovery_scan()
            .committed()
            .iter()
            .find(|entry| {
                entry.descriptor.revision_effect_id == Some(partition.predecessor_effect)
                    && entry.descriptor.target_revision == partition.boundary_revision
            })
            .ok_or_else(invalid)?;
        let digest = committed
            .descriptor
            .physical_transition
            .as_ref()
            .and_then(|image| image.original_target_physical_digest819)
            .ok_or_else(invalid)?;
        if boundary.revision != partition.boundary_revision
            || digest != crate::DurableCausalCheckpoint416::physical_digest416(boundary)
        {
            return Err(invalid());
        }
        Ok(())
    }
}

impl DurableRevisionStore {
    /// Reissue boundary and retained suffix from one checked immutable source.
    /// No publication right is granted and the original boundary is never guessed from HEAD.
    pub fn issue_original_relation_boundary_source813(
        &mut self,
        head: RevisionId,
        retention_epoch: u64,
    ) -> Result<OriginalRelationBoundarySource813, DurabilityError> {
        let (source, digest) = self.original_relation_material1048()?;
        let retained =
            self.original_relation_retained_scan1047(head, retention_epoch, &source, digest)?;
        Ok(OriginalRelationBoundarySource813 {
            material: source,
            retained,
        })
    }
}

/// Original WAL-only Carrier closure for a policy-derived RelationData cut.
/// The original retained descriptors contain the exact inverse preimages.
/// This is transient evidence, not a redacted CPH1 or publication credential.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OriginalRelationCarrierDependencies806 {
    pub partition: OriginalRelationRetentionBoundary805,
    pub retained_descriptors: Vec<crate::DurableRevisionDescriptor>,
    pub crossing_inverse_preimages: Vec<std::sync::Arc<kernel_model::Carrier>>,
    // Source-issued live owners at the policy boundary, sorted by (owner, handle).
    // An unowned legacy seed is not reconstructed from its logical row values.
    boundary_carriers_h0015:
        Vec<std::sync::Arc<kernel_model::Carrier>, cfmd_allocator::HistoryScratchAllocation>,
}

impl OriginalRelationCarrierDependencies806 {
    /// Exact owners issued by the checkpoint and original WAL and still live
    /// at the boundary. This transient roster is NOT a query FIFO pin set.
    pub fn boundary_carriers_h0015(&self) -> &[std::sync::Arc<kernel_model::Carrier>] {
        &self.boundary_carriers_h0015
    }

    /// Match a claimed B1 owner, including birth revision, generation, payload
    /// and semantic coordinates, against the independently issued roster.
    /// Missing owners (including unowned legacy seed rows) fail closed.
    pub fn certify_boundary_carrier_h0015(
        &self,
        claim: &kernel_model::Carrier,
    ) -> Result<(), DurabilityError> {
        let key = (claim.owner(), claim.occurrence());
        let matches = self
            .boundary_carriers_h0015
            .binary_search_by_key(&key, |owner| (owner.owner(), owner.occurrence()))
            .ok()
            .is_some_and(|index| self.boundary_carriers_h0015[index].as_ref() == claim);
        if !matches {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "retention boundary Carrier claim lacks original live owner",
            });
        }
        Ok(())
    }
}

impl DurableRevisionStore {
    /// Reissues the policy cut and its owner dependencies from the current
    /// original published WAL, rejecting any missing or foreign expired owner.
    /// It never authorizes 748 to retire a generation.
    pub fn audit_original_relation_carrier_dependencies806(
        &mut self,
        head: &Revision,
        retention_epoch: u64,
    ) -> Result<OriginalRelationCarrierDependencies806, DurabilityError> {
        self.audit_original_relation_carrier_dependencies_by_id807(head.id(), retention_epoch)
    }

    pub fn audit_original_relation_carrier_dependencies_by_id807(
        &mut self,
        head: RevisionId,
        retention_epoch: u64,
    ) -> Result<OriginalRelationCarrierDependencies806, DurabilityError> {
        let (source, digest) = self.original_relation_material1048()?;
        self.original_relation_carrier_dependencies1047(head, retention_epoch, &source, digest)
    }

    fn original_relation_carrier_dependencies1047(
        &self,
        head: RevisionId,
        retention_epoch: u64,
        source: &super::recovery::HistoricalEpochMaterial,
        digest: [u8; 32],
    ) -> Result<OriginalRelationCarrierDependencies806, DurabilityError> {
        let invalid = || DurabilityError::Protocol {
            offset: 0,
            reason: "retained RelationData inverse lacks original expired Carrier ownership",
        };
        let partition =
            self.original_relation_partition1047(head, retention_epoch, source, digest)?;
        let checkpoint = source.checkpoint();
        let scan = source.recovery_scan();
        if checkpoint.id() != scan.base_revision() || checkpoint.id() != self.causal_coverage_root {
            return Err(invalid());
        }
        let expired_count = partition.expired_prefix.len();
        let expected_count = expired_count + partition.retained_suffix.len();
        if scan.committed().len() != expected_count || scan.durable_revision() != head {
            return Err(invalid());
        }
        // The original checkpoint is the authority for its surviving B1
        // owners; the same original WAL issues every later physical mutation.
        // The derived ledger spans both epochs and the retention boundary.
        let mut issued_owners = BTreeMap::new();
        let mut live_owners = BTreeMap::new();
        // Checkpoint-born physical owners are already issued before the first
        // WAL frame. Read their original Carrier bytes and source handles from
        // the authenticated checkpoint in this same published generation;
        // never infer an owner's identity from equal logical row values.
        for definition in checkpoint.semantic_context().schema.relations() {
            let relation = definition.id;
            let Some(rows) = checkpoint.state().model.relations.get_shared(&relation) else {
                continue;
            };
            if !rows.is_carrier_owned() {
                continue;
            }
            for rank in 0..rows.len() {
                let owner = rows.carrier_at(rank).ok_or_else(invalid)?;
                let key = (owner.owner(), owner.occurrence());
                if owner.owner() != kernel_model::CarrierOwner::Relation(relation)
                    || owner.source_revision() > checkpoint.id()
                    || issued_owners.insert(key, owner.clone()).is_some()
                    || live_owners.insert(key, owner.clone()).is_some()
                {
                    return Err(invalid());
                }
            }
        }
        let mut retained_descriptors = Vec::with_capacity(partition.retained_suffix.len());
        let mut crossing = BTreeMap::new();
        let mut boundary_carriers_h0015 = Vec::new_in(cfmd_allocator::HistoryScratchAllocation);
        for (index, committed) in scan.committed().iter().enumerate() {
            let descriptor = &committed.descriptor;
            let expected_id = if index < expired_count {
                partition.expired_prefix[index]
            } else {
                partition.retained_suffix[index - expired_count]
            };
            let crate::DurableRevisionChange::RelationData {
                carrier_effect: Some(carrier),
                ..
            } = &descriptor.change
            else {
                return Err(invalid());
            };
            if descriptor.revision_effect_id != Some(expected_id)
                || carrier.source_revision() != descriptor.source_revision
                || carrier.target_revision() != descriptor.target_revision
                || carrier.is_empty()
                || carrier.inverse_requirements640().is_err()
            {
                return Err(invalid());
            }
            for mutation in carrier.mutations() {
                if let Some(source) = mutation.source() {
                    let key = (source.owner, source.occurrence);
                    if let Some(issued) = issued_owners.get(&key) {
                        if mutation.previous() != Some(issued)
                            || live_owners.remove(&key).as_ref() != Some(issued)
                        {
                            return Err(invalid());
                        }
                        if index >= expired_count
                            && issued.source_revision() <= partition.boundary_revision
                            && crossing.insert(key, issued.clone()).is_some()
                        {
                            return Err(invalid());
                        }
                    } else if mutation.previous().is_some() {
                        // Neither the exact checkpoint nor the original WAL
                        // issued this physical owner; a claimed source epoch
                        // is not evidence of a pre-checkpoint Carrier birth.
                        return Err(invalid());
                    }
                }
                if let Some(owner) = mutation.replacement() {
                    let key = (owner.owner(), owner.occurrence());
                    if owner.source_revision() != descriptor.target_revision
                        || issued_owners.insert(key, owner.clone()).is_some()
                        || live_owners.insert(key, owner.clone()).is_some()
                    {
                        return Err(invalid());
                    }
                }
            }
            if index + 1 == expired_count {
                boundary_carriers_h0015
                    .try_reserve_exact(live_owners.len())
                    .map_err(|_| invalid())?;
                boundary_carriers_h0015.extend(live_owners.values().cloned());
            }
            if index >= expired_count {
                retained_descriptors.push(descriptor.as_ref().clone());
            }
        }
        // Every known boundary owner is either retained in HEAD or consumed by
        // an original inverse in the surviving suffix, never inferred from rows.
        for owner in &boundary_carriers_h0015 {
            let key = (owner.owner(), owner.occurrence());
            match (live_owners.get(&key), crossing.get(&key)) {
                (Some(live), None) | (None, Some(live)) if live == owner => {}
                _ => return Err(invalid()),
            }
        }
        Ok(OriginalRelationCarrierDependencies806 {
            partition,
            retained_descriptors,
            crossing_inverse_preimages: crossing.into_values().collect(),
            boundary_carriers_h0015,
        })
    }
}

/// A transient, original-WAL-issued retained-only scan. Its committed PREPARE
/// descriptors, LSNs, CRCs and retry identities are unchanged, but the expired
/// committed chronology and retry identities are absent. Crossing Carrier
/// preimages remain owned by the original retained descriptor, not by a
/// synthetic inverse or a replacement WAL authority. No publication rights.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OriginalRelationRetainedScan808 {
    pub dependencies: OriginalRelationCarrierDependencies806,
    pub retained_scan: crate::runtime::RecoveryScan,
}

impl DurableRevisionStore {
    /// Reissue the precise retained scan from the active, original persisted
    /// WAL, including all retained retry identities. Reject missing original
    /// inverse owners, concurrent generation drift and unmarked transactions.
    /// This is a source projection for the future existing 748 publisher;
    /// it does not erase bytes or manufacture a normalized CPH1 issuer.
    pub fn issue_original_relation_retained_scan808(
        &mut self,
        head: RevisionId,
        retention_epoch: u64,
    ) -> Result<OriginalRelationRetainedScan808, DurabilityError> {
        let (source, digest) = self.original_relation_material1048()?;
        self.original_relation_retained_scan1047(head, retention_epoch, &source, digest)
    }

    fn original_relation_retained_scan1047(
        &self,
        head: RevisionId,
        retention_epoch: u64,
        source: &super::recovery::HistoricalEpochMaterial,
        digest: [u8; 32],
    ) -> Result<OriginalRelationRetainedScan808, DurabilityError> {
        let invalid = || DurabilityError::Protocol {
            offset: 0,
            reason: "retained RelationData scan is not an exact original WAL and inverse projection",
        };
        let dependencies =
            self.original_relation_carrier_dependencies1047(head, retention_epoch, source, digest)?;
        let partition = &dependencies.partition;
        let checkpoint = source.checkpoint();
        let original = source.recovery_scan();
        let expired = partition.expired_prefix.len();
        if checkpoint.id() != self.causal_coverage_root
            || original.committed().len() != expired + partition.retained_suffix.len()
            || original.durable_revision() != head
            || original.tail_status() != &crate::runtime::TailStatus::Clean
        {
            return Err(invalid());
        }
        let retained_scan = original
            .retained_suffix_from737(partition.boundary_revision, &partition.retained_suffix)
            .ok_or_else(invalid)?;
        if retained_scan.base_revision() != partition.boundary_revision
            || retained_scan.durable_revision() != head
            || retained_scan.committed().len() != dependencies.retained_descriptors.len()
            || retained_scan.committed_transactions().len() != retained_scan.committed().len()
            || retained_scan
                .committed()
                .iter()
                .zip(&dependencies.retained_descriptors)
                .any(|(entry, descriptor)| {
                    entry.descriptor.as_ref() != descriptor
                        || descriptor
                            .intent
                            .relation_retention805()
                            .is_none_or(|retention| retention.release_is_due(head, retention_epoch))
                })
            || original.committed()[..expired].iter().any(|entry| {
                retained_scan
                    .committed_transactions()
                    .contains_key(&DurableTransactionKey::new(
                        entry.descriptor.idempotency_epoch,
                        entry.descriptor.transaction_id,
                    ))
            })
        {
            return Err(invalid());
        }
        Ok(OriginalRelationRetainedScan808 {
            dependencies,
            retained_scan,
        })
    }
}

/// Read-only, original-generation byte-range proof. The suffix is scanned
/// without seeded PREPAREs; the first byte is the original retained PREPARE,
/// not a newly encoded or reconstructed WAL. The payload is not an erasure
/// authorization and cannot substitute for a publisher-issued boundary CPH1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OriginalRelationRawSuffix809 {
    pub original: OriginalRelationRetainedScan808,
    pub first_frame_offset: u64,
    pub original_wal_length: u64,
    pub first_lsn: u64,
    pub suffix_sha256: [u8; 32],
}

impl DurableRevisionStore {
    pub fn audit_original_relation_raw_suffix809(
        &mut self,
        head: RevisionId,
        retention_epoch: u64,
    ) -> Result<OriginalRelationRawSuffix809, DurabilityError> {
        let invalid = || DurabilityError::Protocol {
            offset: 0,
            reason: "original retained WAL has unbound raw or retry dependencies",
        };
        let original = self.issue_original_relation_retained_scan808(head, retention_epoch)?;
        let first_lsn = original
            .retained_scan
            .committed()
            .first()
            .ok_or_else(invalid)?
            .prepare_lsn;
        let root = self.backend.directory_root()?;
        let before = super::manifest::read_current_manifest(root)?;
        let (_, original_scan) = super::recovery::scan_published_generation_read_only(
            root,
            before,
            &self.semantic_registry,
        )?;
        let expired = original.dependencies.partition.expired_prefix.len();
        if original_scan.committed().len()
            != expired + original.dependencies.partition.retained_suffix.len()
        {
            return Err(invalid());
        }
        if original_scan.committed()[..expired]
            .iter()
            .any(|entry| entry.commit_lsn >= first_lsn)
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "retained PREPARE interleaves an expired COMMIT; raw prefix cannot be sliced",
            });
        }
        let boundary = original.dependencies.partition.boundary_revision;
        let frontier = self
            .revision_effect_frontiers
            .get(&boundary)
            .cloned()
            .ok_or_else(invalid)?;
        let (first_frame_offset, original_wal_length, scan, suffix_sha256) = self
            .wal
            .native_mut()
            .ok_or_else(invalid)?
            .certify_original_causal_suffix(boundary, first_lsn, &frontier)?;
        if scan.base_revision() != original.retained_scan.base_revision()
            || scan.durable_revision() != original.retained_scan.durable_revision()
            || scan.next_lsn() != original.retained_scan.next_lsn()
            || scan.committed() != original.retained_scan.committed()
            || scan.committed_transactions() != original.retained_scan.committed_transactions()
            || scan.unresolved_prepares() != original.retained_scan.unresolved_prepares()
            || scan.replication_authority_frames()
                != original.retained_scan.replication_authority_frames()
            || super::manifest::read_current_manifest(root)? != before
            || self.issue_original_relation_retained_scan808(head, retention_epoch)? != original
        {
            return Err(invalid());
        }
        Ok(OriginalRelationRawSuffix809 {
            original,
            first_frame_offset,
            original_wal_length,
            first_lsn,
            suffix_sha256,
        })
    }
}
