use std::collections::{BTreeMap, BTreeSet};

use kernel_revision::Revision;
use kernel_transport::MigrationRelationRewrite;

use super::publication_protocol::{NoStoreFault, StoreFaultHook};
use super::{DurableGenerationReceipt, DurableRevisionStore};
use crate::SourceIssuedCheckpointRows;
use crate::descriptor::DurablePhysicalCheckpointImage;
use crate::domain::{DurableTransactionIntent, DurableTransactionKey};
use crate::native_causal_journal::NativeCausalAppendJournal;
use crate::runtime::{DurabilityError, TailStatus};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct NativeRetainedCommitLineage963 {
    pub(super) original_prepare_lsn: u64,
    pub(super) original_commit_lsn: u64,
    pub(super) normalized_prepare_lsn: u64,
    pub(super) normalized_commit_lsn: u64,
}

fn certify_unchanged_b1_physical764(
    persisted: Option<&DurablePhysicalCheckpointImage>,
    archived: &DurablePhysicalCheckpointImage,
    head: &DurablePhysicalCheckpointImage,
    relations: &BTreeSet<kernel_types::SemanticId>,
) -> bool {
    persisted == Some(archived)
        && !relations.is_empty()
        && relations.iter().all(|relation| {
            let before = archived
                .relations
                .iter()
                .find(|image| image.relation == *relation);
            let after = head
                .relations
                .iter()
                .find(|image| image.relation == *relation);
            before.is_some() && before == after
        })
}

impl DurableRevisionStore {
    pub(super) fn stage_original_relation_native_causal963(
        &mut self,
        head: kernel_types::RevisionId,
        retention_epoch: u64,
        path: &std::path::Path,
    ) -> Result<Vec<NativeRetainedCommitLineage963>, DurabilityError> {
        if self.backend.is_single_file() || self.backend.is_volatile() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "external normalized WAL staging is restricted to directory durability",
            });
        }
        let original = self.issue_original_relation_retained_scan808(head, retention_epoch)?;
        let invalid = || DurabilityError::Protocol {
            offset: 0,
            reason: "native retained causal candidate differs from original source authority",
        };
        let boundary = original.dependencies.partition.boundary_revision;
        let scan = &original.retained_scan;
        if scan.committed().is_empty()
            || scan.tail_status() != &TailStatus::Clean
            || !scan.unresolved_prepares().is_empty()
            || !scan.replication_authority_frames().is_empty()
            || scan.committed_transactions().len() != scan.committed().len()
        {
            return Err(invalid());
        }
        let frontier = self
            .revision_effect_frontier(boundary)
            .cloned()
            .ok_or_else(invalid)?;
        let mut effects = Vec::with_capacity(scan.committed().len());
        let mut cursor = boundary;
        let mut seen = BTreeSet::new();
        for entry in scan.committed() {
            let descriptor = &entry.descriptor;
            let key =
                DurableTransactionKey::new(descriptor.idempotency_epoch, descriptor.transaction_id);
            let effect_id = descriptor.revision_effect_id.ok_or_else(invalid)?;
            let effect = self
                .revision_effect_record(effect_id)
                .cloned()
                .ok_or_else(invalid)?;
            if !seen.insert(key)
                || descriptor.source_revision != cursor
                || descriptor.target_revision <= cursor
                || entry.prepare_lsn == 0
                || entry.commit_lsn <= entry.prepare_lsn
                || scan
                    .committed_transactions()
                    .get(&key)
                    .is_none_or(|committed| {
                        committed.target_revision() != descriptor.target_revision
                            || !committed.same_client_intent(&descriptor.intent)
                    })
                || effect.source_revision != descriptor.source_revision
                || effect.target_revision != descriptor.target_revision
                || effect.transaction_id != descriptor.transaction_id
                || effect.transaction_epoch != descriptor.idempotency_epoch
                || effect.intent != descriptor.intent
                || effect.change != descriptor.change.canonical_causal_projection()
                || effect.validate_identity().is_err()
            {
                return Err(invalid());
            }
            effects.push(effect);
            cursor = descriptor.target_revision;
        }
        if cursor != head {
            return Err(invalid());
        }
        let generation = self
            .generation
            .checked_add(1)
            .ok_or(DurabilityError::PayloadTooLarge)?;
        let mut candidate = NativeCausalAppendJournal::create_with_frontier(
            path, generation, boundary, 1, &frontier,
        )?;
        let mut lineage = Vec::with_capacity(effects.len());
        for (entries, records) in scan.committed().chunks(512).zip(effects.chunks(512)) {
            let group = entries
                .iter()
                .zip(records)
                .map(|(entry, effect)| (entry.descriptor.as_ref(), effect))
                .collect::<Vec<_>>();
            let receipts = candidate.commit_group(&group)?;
            for (entry, receipt) in entries.iter().zip(receipts) {
                lineage.push(NativeRetainedCommitLineage963 {
                    original_prepare_lsn: entry.prepare_lsn,
                    original_commit_lsn: entry.commit_lsn,
                    normalized_prepare_lsn: receipt.prepare_lsn(),
                    normalized_commit_lsn: receipt.commit_lsn(),
                });
            }
        }
        let in_memory = candidate.state().recovery_scan();
        drop(candidate);
        let reopened = NativeCausalAppendJournal::read_with_frontier(path, &frontier)?;
        let durable = reopened.recovery_scan();
        if in_memory != durable
            || durable.base_revision() != boundary
            || durable.durable_revision() != head
            || durable.committed().len() != scan.committed().len()
            || durable.committed_transactions() != scan.committed_transactions()
            || durable
                .committed()
                .iter()
                .zip(scan.committed())
                .any(|(replayed, issued)| replayed.descriptor != issued.descriptor)
            || durable
                .committed()
                .iter()
                .zip(&lineage)
                .any(|(replayed, mapped)| {
                    replayed.prepare_lsn != mapped.normalized_prepare_lsn
                        || replayed.commit_lsn != mapped.normalized_commit_lsn
                })
            || !reopened
                .committed
                .iter()
                .map(std::sync::Arc::as_ref)
                .eq(effects.iter())
            || self.issue_original_relation_retained_scan808(head, retention_epoch)? != original
        {
            return Err(invalid());
        }
        Ok(lineage)
    }

    pub fn stage_original_relation_native_causal_candidate963(
        &mut self,
        head: kernel_types::RevisionId,
        retention_epoch: u64,
        path: &std::path::Path,
    ) -> Result<(), DurabilityError> {
        self.stage_original_relation_native_causal963(head, retention_epoch, path)
            .map(|_| ())
    }
}

impl DurableRevisionStore {
    /// Re-read the active persisted generation before trusting the causal
    /// source image at a mixed B1 publication boundary. This binds the
    /// admitted 415 chronology to the store-owned checkpoint, not merely to
    /// an in-memory public issuer callback or a self-rehashed candidate.
    /// It does not attest who originally issued a historical row payload.
    pub(super) fn certify_persisted_causal_source767(&mut self) -> Result<(), DurabilityError> {
        let invalid = || DurabilityError::Protocol {
            offset: 0,
            reason: "causal source differs from active persisted generation",
        };
        let persisted = if self.backend.is_single_file() {
            let container = self.backend.single_file_container()?;
            let before = container.generation_view()?;
            let metadata = container
                .with_section_reader(
                    crate::single_file::SingleFileSectionKind::Metadata,
                    0,
                    |reader, length| {
                        crate::metadata::decode_from_reader(reader, length)
                            .map_err(|reason| DurabilityError::Corruption { offset: 0, reason })
                    },
                )?
                .ok_or_else(invalid)?;
            if before.generation != self.generation || container.generation_view()? != before {
                return Err(invalid());
            }
            metadata
        } else {
            let root = self.backend.directory_root()?;
            let before = super::manifest::read_current_manifest(root)?;
            if before.generation != self.generation {
                return Err(invalid());
            }
            let metadata = super::metadata_storage::read_published_metadata(root, before)?;
            if super::manifest::read_current_manifest(root)? != before {
                return Err(invalid());
            }
            metadata
        };
        if persisted.causal_checkpoint416 != self.causal_checkpoint416
            || persisted.physical_checkpoint != self.physical_checkpoint
            || persisted.materializations != self.materialization_specs
        {
            return Err(invalid());
        }
        Ok(())
    }

    /// Atomically publishes a source-certified *bounded* mixed migration cut.
    /// The caller must independently certify the boundary Revision and native
    /// Physical/B1 from the original WAL (the kernel-plan CONT740 oracle).
    /// This lower-level writer reissues source-bound identities and retained
    /// archives before installing its state. Only narrow pinned-Γ head-owned
    /// Set plans are admitted by this overload; identity Bag scans require
    /// the separately checked native B1 issuer pair below. Expired rewrites,
    /// historical stateful output plans and foreign owners remain denied.
    /// Retained field rewrites are admitted only with
    /// unchanged carrier and lifecycle authority, original exact source values
    /// in retained CPH1, and source-to-head verified transport. Retained Query
    /// rewrites require an original
    /// source-issued CONT722 certificate in addition to native Physical/B1.
    pub fn publish_verified_mixed_retention748(
        &mut self,
        head: &Revision,
        retention_epoch: u64,
        boundary: &Revision,
        boundary_physical: &DurablePhysicalCheckpointImage,
        head_physical: &DurablePhysicalCheckpointImage,
        capsule: &[u8],
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        self.publish_verified_mixed_retention_with_hook748(
            head,
            retention_epoch,
            boundary,
            boundary_physical,
            head_physical,
            capsule,
            None,
            &mut NoStoreFault,
        )
    }

    /// The only admitted B1 identity Scan path: both immutable native readers
    /// must be independently reissued from the *original* source and retained
    /// head. The publisher itself checks their ordered handles, exact rows,
    /// original physical baseline, head physical and source-issued 415 events.
    /// The reader contract is trusted Rust code, not a sealed external credential.
    #[allow(clippy::too_many_arguments)]
    pub fn publish_verified_mixed_retention_b1_source762(
        &mut self,
        head: &Revision,
        retention_epoch: u64,
        boundary: &Revision,
        boundary_physical: &DurablePhysicalCheckpointImage,
        head_physical: &DurablePhysicalCheckpointImage,
        capsule: &[u8],
        source_b1: &dyn SourceIssuedCheckpointRows,
        head_b1: &dyn SourceIssuedCheckpointRows,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        self.publish_verified_mixed_retention_with_hook748(
            head,
            retention_epoch,
            boundary,
            boundary_physical,
            head_physical,
            capsule,
            Some((source_b1, head_b1)),
            &mut NoStoreFault,
        )
    }

    #[cfg(feature = "test-crash697")]
    #[allow(clippy::too_many_arguments)]
    pub fn test_publish_verified_mixed_b1_source_crash762(
        &mut self,
        head: &Revision,
        retention_epoch: u64,
        boundary: &Revision,
        boundary_physical: &DurablePhysicalCheckpointImage,
        head_physical: &DurablePhysicalCheckpointImage,
        capsule: &[u8],
        source_b1: &dyn SourceIssuedCheckpointRows,
        head_b1: &dyn SourceIssuedCheckpointRows,
        point: u8,
        marker: &std::path::Path,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        if point > 6 {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "B1 selective checkpoint crash point is out of range",
            });
        }
        self.publish_verified_mixed_retention_with_hook748(
            head,
            retention_epoch,
            boundary,
            boundary_physical,
            head_physical,
            capsule,
            Some((source_b1, head_b1)),
            &mut super::publication_protocol::TestCrashBarrier697 {
                target: point,
                marker,
            },
        )
    }

    /// Exercises the existing seven manifest barriers with a real subprocess
    /// SIGKILL. The production publisher and its admission checks are unchanged.
    #[cfg(feature = "test-crash697")]
    #[allow(clippy::too_many_arguments)]
    pub fn test_publish_verified_mixed_retention_crash749(
        &mut self,
        head: &Revision,
        retention_epoch: u64,
        boundary: &Revision,
        boundary_physical: &DurablePhysicalCheckpointImage,
        head_physical: &DurablePhysicalCheckpointImage,
        capsule: &[u8],
        point: u8,
        marker: &std::path::Path,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        if point > 6 {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "selective checkpoint crash point is out of range",
            });
        }
        self.publish_verified_mixed_retention_with_hook748(
            head,
            retention_epoch,
            boundary,
            boundary_physical,
            head_physical,
            capsule,
            None,
            &mut super::publication_protocol::TestCrashBarrier697 {
                target: point,
                marker,
            },
        )
    }

    fn publish_verified_mixed_retention_with_hook748(
        &mut self,
        head: &Revision,
        retention_epoch: u64,
        boundary: &Revision,
        boundary_physical: &DurablePhysicalCheckpointImage,
        head_physical: &DurablePhysicalCheckpointImage,
        capsule: &[u8],
        b1_native: Option<(
            &dyn SourceIssuedCheckpointRows,
            &dyn SourceIssuedCheckpointRows,
        )>,
        hook: &mut impl StoreFaultHook,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        self.require_unreserved_causal_cut1089()?;
        let invalid = || DurabilityError::Protocol {
            offset: 0,
            reason: "mixed retention requires an exact independent source-native and owner-closed cut",
        };
        if self.poisoned
            || self.streaming_checkpoint.is_some()
            || self.backend.is_volatile()
            || head.id() != self.durable_head
            || !self.artifact_cores.is_empty()
            || self.checkpoint_realization.is_some()
            || self.early_source687.is_some()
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
            || !self.checkpoint_adoptions568.is_empty()
            || !self.prepared_transactions.is_empty()
            || self.replication.has_retention_dependents734()
            || boundary_physical.validate().is_err()
            || head_physical.validate().is_err()
            || boundary_physical.revision != boundary.id()
            || boundary_physical.schema_revision != boundary.semantic_revision().schema
            || head_physical.revision != head.id()
            || head_physical.schema_revision != head.semantic_revision().schema
        {
            return Err(invalid());
        }

        let partition = self.audit_selective_retention_boundary736(head, retention_epoch)?;
        let predecessor = self.issue_selective_predecessor_receipt739(head, retention_epoch)?;
        self.certify_selective_predecessor_receipt739(head, retention_epoch, &predecessor)?;
        if boundary.id() != partition.boundary_revision
            || predecessor.boundary_schema != boundary.semantic_revision().schema
            || self.migration_complements.len() != self.revision_effects.len()
        {
            return Err(invalid());
        }
        let (_, original, suffix) =
            self.issue_retained_suffix_replay_inputs737(head, retention_epoch)?;
        // A pure selection chain over an unchanged Set is extensional under
        // pinned Γ. Typecheck once at its source, then verify the same Γ and
        // relation definition at every causal step. Nonunary/stateful plans
        // require a separately source-issued historical output image.
        let mut scan_set_definitions = BTreeMap::new();
        let mut b1_identity_scans = BTreeSet::new();
        let mut union_materializations = 0usize;
        for spec in &self.materialization_specs {
            let source_context = original.checkpoint().semantic_context();
            let set = crate::DurableCausalCheckpoint416::head_owned_set_source416(
                &spec.query,
                source_context,
            );
            let b1 = crate::DurableCausalCheckpoint416::b1_identity_scan_source761(
                &spec.query,
                source_context,
            );
            let union = crate::DurableCausalCheckpoint416::rowfree_bag_union_sources765(
                &spec.query,
                source_context,
            );
            let relation = set
                .or(b1)
                .or_else(|| union.map(|[a, _]| a))
                .ok_or_else(invalid)?;
            let result_type = spec
                .query
                .typecheck(source_context, &self.semantic_registry)
                .map_err(|_| invalid())?;
            if (set.is_some()
                && !matches!(
                    result_type.semantics,
                    kernel_schema::RelationSemantics::Set { .. }
                ))
                || ((b1.is_some() || union.is_some())
                    && !matches!(
                        result_type.semantics,
                        kernel_schema::RelationSemantics::Bag { .. }
                    ))
            {
                return Err(invalid());
            }
            if b1.is_some() {
                b1_identity_scans.insert(relation);
            }
            if let Some([left, right]) = union {
                b1_identity_scans.extend([left, right]);
                union_materializations += 1;
            }
            for watched in union.map_or_else(|| vec![relation], |pair| pair.to_vec()) {
                let definition = source_context
                    .schema
                    .relation(watched)
                    .ok_or_else(invalid)?;
                scan_set_definitions
                    .entry(watched)
                    .or_insert_with(|| definition.clone());
            }
        }
        let mut union_rebound765 = None;
        if !b1_identity_scans.is_empty() {
            self.certify_persisted_causal_source767()?;
            let (source, target) = b1_native.ok_or_else(invalid)?;
            let archived = original
                .exact_physical_checkpoint721()
                .ok_or_else(invalid)?;
            // The source Physical image belongs to the retained generation and
            // the head image to the last canonical WAL transition. For this
            // identity-only Bag class, each scanned native relation must have
            // precisely the same Physical bytes in both independently retained
            // images. An external reader's certificate cannot substitute for
            // this comparison, even if both readers collude.
            if !certify_unchanged_b1_physical764(
                self.physical_checkpoint.as_ref(),
                archived,
                head_physical,
                &b1_identity_scans,
            ) {
                return Err(invalid());
            }
            if source.source_revision() != original.checkpoint().id()
                || target.source_revision() != head.id()
                || source.semantic_context() != original.checkpoint().semantic_context()
                || target.semantic_context() != head.semantic_context()
                || source.certify_physical_image762(archived).is_err()
                || target.certify_physical_image762(head_physical).is_err()
            {
                return Err(invalid());
            }
            let causal = self.causal_checkpoint416.as_ref().ok_or_else(invalid)?;
            if union_materializations != 0 {
                if union_materializations != self.materialization_specs.len() {
                    return Err(invalid());
                }
                union_rebound765 = Some(
                    causal
                        .certify_native_rowfree_bag_union765(
                            archived,
                            head_physical,
                            &self.materialization_specs,
                            original.checkpoint(),
                            head,
                            &self.semantic_registry,
                            source,
                            target,
                        )
                        .map_err(|_| invalid())?,
                );
            } else {
                for spec in &self.materialization_specs {
                    let relation = crate::DurableCausalCheckpoint416::b1_identity_scan_source761(
                        &spec.query,
                        original.checkpoint().semantic_context(),
                    )
                    .ok_or_else(invalid)?;
                    let image = causal
                        .images
                        .iter()
                        .find(|image| image.materialization == spec.id)
                        .ok_or_else(invalid)?;
                    if image.bytes.len() < 112 {
                        return Err(invalid());
                    }
                    let events = &image.bytes[80..image.bytes.len() - 32];
                    let source_rows = original
                        .checkpoint()
                        .state()
                        .model
                        .relations
                        .get_shared(&relation)
                        .ok_or_else(invalid)?;
                    let head_rows = head
                        .state()
                        .model
                        .relations
                        .get_shared(&relation)
                        .ok_or_else(invalid)?;
                    if source_rows.len() != head_rows.len() {
                        return Err(invalid());
                    }
                    let certify_event = |rank: usize, handle: kernel_types::StableRowHandle| {
                        let start = rank.checked_mul(49).ok_or_else(invalid)?;
                        let end = rank
                            .checked_add(1)
                            .and_then(|n| n.checked_mul(49))
                            .ok_or_else(invalid)?;
                        let event = events.get(start..end).ok_or_else(invalid)?;
                        let slot = u64::try_from(handle.slot).map_err(|_| invalid())?;
                        let generation = u64::try_from(handle.generation).map_err(|_| invalid())?;
                        if event[32..40] != slot.to_le_bytes()
                            || event[40..48] != generation.to_le_bytes()
                        {
                            return Err(invalid());
                        }
                        Ok(())
                    };
                    let mut source_count = 0usize;
                    source.visit_occurrences(relation, &mut |handle, row| {
                        if source_rows
                            .get(source_count)
                            .is_none_or(|expected| expected.as_slice() != row)
                        {
                            return Err(invalid());
                        }
                        certify_event(source_count, handle)?;
                        source_count += 1;
                        Ok(())
                    })?;
                    let mut target_count = 0usize;
                    target.visit_occurrences(relation, &mut |handle, row| {
                        if head_rows
                            .get(target_count)
                            .is_none_or(|expected| expected.as_slice() != row)
                            || source_rows
                                .get(target_count)
                                .is_none_or(|expected| expected.as_slice() != row)
                        {
                            return Err(invalid());
                        }
                        certify_event(target_count, handle)?;
                        target_count += 1;
                        Ok(())
                    })?;
                    if source_count != source_rows.len()
                        || target_count != source_count
                        || events.len() != source_count.checked_mul(49).ok_or_else(invalid)?
                    {
                        return Err(invalid());
                    }
                    for reader in [source, target] {
                        let mut count = 0usize;
                        reader.visit_handles(relation, &mut |handle| {
                            certify_event(count, handle)?;
                            count += 1;
                            Ok(())
                        })?;
                        if count != source_count {
                            return Err(invalid());
                        }
                    }
                }
            }
        } else if b1_native.is_some() {
            return Err(invalid());
        }
        let source_environment = &original.checkpoint().semantic_context().environment;
        let verify_scans = |revision: &Revision| {
            if &revision.semantic_context().environment != source_environment
                || scan_set_definitions.iter().any(|(relation, definition)| {
                    revision.semantic_context().schema.relation(*relation) != Some(definition)
                })
            {
                return Err(invalid());
            }
            Ok(())
        };
        verify_scans(original.checkpoint())?;
        let boundary_commit = original
            .recovery_scan()
            .committed()
            .iter()
            .find(|commit| {
                commit.descriptor.revision_effect_id == Some(partition.predecessor_effect)
            })
            .ok_or_else(invalid)?;
        let boundary_transition = boundary_commit
            .descriptor
            .physical_transition
            .as_ref()
            .ok_or_else(invalid)?;
        if boundary_transition.incremental
            || boundary_transition.source_issued_query722
            || !boundary_transition.row_local_preimages718.is_empty()
            || boundary_transition.target_revision != boundary.id()
            || boundary_transition.target_schema_revision != boundary.semantic_revision().schema
            || boundary_transition.relations.as_slice() != boundary_physical.relations.as_slice()
        {
            return Err(invalid());
        }
        let last = suffix.committed().last().ok_or_else(invalid)?;
        let last_physical = last
            .descriptor
            .physical_transition
            .as_ref()
            .ok_or_else(invalid)?;
        if last_physical.incremental
            || last_physical.relations.as_slice() != head_physical.relations.as_slice()
            || last_physical.target_revision != head.id()
            || last_physical.target_schema_revision != head.semantic_revision().schema
        {
            return Err(invalid());
        }
        // Re-execute the one canonical migration calculus from the pinned
        // original source, rather than reconstructing the boundary from the
        // *head* model (which is wrong after a lawful retained row rewrite).
        // Expired effects remain metadata-only. A retained row-local or
        // source-issued Query rewrite may change values, with the exact
        // boundary preimage still live in the newly issued CPH1. Exact field
        // transport is admitted only with unchanged ownership/carriers;
        // foreign owners, plans and other raw dependencies remain closed.
        let expired = partition
            .expired_prefix
            .iter()
            .copied()
            .collect::<BTreeSet<_>>();
        let retained = partition
            .retained_suffix
            .iter()
            .copied()
            .collect::<BTreeSet<_>>();
        let mut replayed = original.checkpoint().clone();
        let source_lifecycle = replayed.state().lifecycle.clone();
        let source_carriers = replayed.state().model.carriers.clone();
        let mut replayed_boundary = (replayed.id() == boundary.id()).then(|| replayed.clone());
        let mut replayed_ids = BTreeSet::new();
        let mut retained_source_query = false;
        let mut retained_field_rewrite = false;
        for entry in original.recovery_scan().committed() {
            let descriptor = &entry.descriptor;
            let id = descriptor.revision_effect_id.ok_or_else(invalid)?;
            let record = self.revision_effects.get(&id).ok_or_else(invalid)?;
            let DurableTransactionIntent::SchemaMigration { program, .. } = &record.intent else {
                return Err(invalid());
            };
            if !replayed_ids.insert(id)
                || descriptor.source_revision != replayed.id()
                || descriptor.target_revision != record.target_revision
                || !matches!(&descriptor.intent,
                    DurableTransactionIntent::SchemaMigration { program: committed, .. }
                        if committed == program)
                || (expired.contains(&id)
                    && (!program.field_rewrites().is_empty()
                        || !program.relation_rewrites().is_empty()))
                || (!b1_identity_scans.is_empty()
                    && (!program.field_rewrites().is_empty()
                        || !program.relation_rewrites().is_empty()))
                || (retained.contains(&id)
                    && program.relation_rewrites().iter().any(|rewrite| {
                        matches!(rewrite, MigrationRelationRewrite::Query(_))
                            && !descriptor
                                .physical_transition
                                .as_ref()
                                .is_some_and(|image| {
                                    image.source_issued_query722
                                        && !image.incremental
                                        && program.field_rewrites().is_empty()
                                })
                    }))
            {
                return Err(invalid());
            }
            retained_field_rewrite |=
                retained.contains(&id) && !program.field_rewrites().is_empty();
            retained_source_query |= retained.contains(&id)
                && program
                    .relation_rewrites()
                    .iter()
                    .any(|rewrite| matches!(rewrite, MigrationRelationRewrite::Query(_)));
            let transport = program
                .verify(replayed.semantic_context(), &self.semantic_registry)
                .map_err(|_| invalid())?;
            replayed = descriptor
                .replay_schema_migration1106(&replayed, &transport, &self.semantic_registry)
                .map_err(|_| invalid())?;
            verify_scans(&replayed)?;
            if replayed.state().lifecycle != source_lifecycle
                || replayed.state().model.carriers != source_carriers
            {
                return Err(invalid());
            }
            if replayed.id() == boundary.id() {
                replayed_boundary = Some(replayed.clone());
            }
        }
        if replayed_ids.len() != self.revision_effects.len()
            || replayed_boundary.as_ref() != Some(boundary)
            || replayed != *head
        {
            return Err(invalid());
        }
        // Field transport is admitted only when the identity-bearing carrier and
        // ownership world is unchanged. The source field values remain in the
        // independently certified retained CPH1; they cannot be inferred from
        // the (possibly non-injective) target field values.
        if retained_field_rewrite
            && (boundary.state().lifecycle != head.state().lifecycle
                || boundary.state().model.carriers != head.state().model.carriers)
        {
            return Err(invalid());
        }
        if retained_source_query {
            let original_capsule = self.issue_historical_generation_capsule660()?;
            self.certify_query_source_archive722(&original_capsule)?;
        }
        let retry = self.issue_selective_retry_projection744(head, retention_epoch)?;
        if retry.expired_effects != partition.expired_prefix
            || retry.retained_effects != partition.retained_suffix
        {
            return Err(invalid());
        }
        self.certify_boundary_normalized_generation_capsule747(
            head,
            retention_epoch,
            boundary,
            boundary_physical,
            capsule,
        )?;
        let retained = partition
            .retained_suffix
            .into_iter()
            .collect::<BTreeSet<_>>();
        let source_portable = super::portable_history::decode_generation_capsule660(capsule)?;
        if source_portable.len() != retained.len()
            || source_portable.keys().any(|id| !retained.contains(id))
        {
            return Err(invalid());
        }

        let saved_complements = self.migration_complements.clone();
        let saved_anchors = self.historical_epoch_anchors.clone();
        let saved_portable = self.portable_historical_epochs.clone();
        let saved_committed = self.committed_transactions.clone();
        let saved_retired = self.retired_retry_keys744.clone();
        let saved_effects = self.revision_effects.clone();
        let saved_frontiers = self.revision_effect_frontiers.clone();
        let saved_root = self.causal_coverage_root;
        let saved_physical = self.physical_checkpoint.clone();
        let saved_causal = self.causal_checkpoint416.clone();
        if !b1_identity_scans.is_empty() {
            // Identity scans are independently rebuilt; for source-issued
            // Union we retain the exact old chronological event sequence,
            // rebound only after source/head native B1 verification.
            self.causal_checkpoint416 = union_rebound765;
        }

        for index in 0..partition.expired_prefix.len() {
            let complement = self
                .migration_complements
                .get_mut(index)
                .expect("certified expiring complement");
            complement.release_if_due(head.id(), retention_epoch);
            if !complement.released || complement.local_complement.is_some() {
                self.migration_complements = saved_complements;
                self.causal_checkpoint416 = saved_causal;
                return Err(invalid());
            }
        }
        self.historical_epoch_anchors
            .retain(|id, _| retained.contains(id));
        self.portable_historical_epochs = source_portable.into();
        self.committed_transactions = retry.committed;
        self.retired_retry_keys744 = retry.retired;
        self.revision_effects.retain(|id, _| retained.contains(id));
        self.revision_effect_frontiers
            .retain(|id, _| *id >= boundary.id());
        self.causal_coverage_root = boundary.id();
        self.physical_checkpoint = Some(head_physical.clone());

        let restore = |store: &mut Self| {
            store.migration_complements = saved_complements;
            store.historical_epoch_anchors = saved_anchors;
            store.portable_historical_epochs = saved_portable;
            store.committed_transactions = saved_committed;
            store.retired_retry_keys744 = saved_retired;
            store.revision_effects = saved_effects;
            store.revision_effect_frontiers = saved_frontiers;
            store.causal_coverage_root = saved_root;
            store.physical_checkpoint = saved_physical;
            store.causal_checkpoint416 = saved_causal;
        };
        if let Err(error) = self
            .certify_retained_historical_source_closure745()
            .and_then(|()| self.certify_retained_publication_sources747(None, Some(capsule)))
        {
            restore(self);
            return Err(error);
        }

        // No earlier generation may remain a physical owner of retained history:
        // every surviving anchor is represented by a newly source-certified CPH1.
        if self.backend.is_single_file() && !self.pinned_historical_generations_for(None).is_empty()
        {
            restore(self);
            return Err(invalid());
        }
        let result = self.rotate_checkpoint_with_selective_capsule748(head, capsule.to_vec(), hook);
        if result.is_err() && !self.poisoned {
            restore(self);
        }
        result
    }
}

#[cfg(test)]
mod cont764_physical_tests {
    use super::*;
    use crate::DurablePhysicalRelationImage;
    use kernel_types::{RevisionId, SchemaRevisionId, SemanticId};

    #[test]
    fn identity_b1_physical_is_independently_anchored_and_rejects_drift() {
        let bag = SemanticId::new(909);
        let other = SemanticId::new(910);
        let source = DurablePhysicalCheckpointImage {
            revision: RevisionId::new(1),
            schema_revision: SchemaRevisionId::new(1),
            relations: vec![
                DurablePhysicalRelationImage {
                    next_occurrence_slot: 0,
                    relation: bag,
                    bytes: vec![0x35, 0x36].into(),
                },
                DurablePhysicalRelationImage {
                    next_occurrence_slot: 0,
                    relation: other,
                    bytes: vec![0x70].into(),
                },
            ],
        };
        let head = DurablePhysicalCheckpointImage {
            revision: RevisionId::new(2),
            schema_revision: SchemaRevisionId::new(2),
            relations: source.relations.clone(),
        };
        let watched = BTreeSet::from([bag]);
        assert!(certify_unchanged_b1_physical764(
            Some(&source),
            &source,
            &head,
            &watched
        ));
        let mut changed = head.clone();
        {
            let mut bytes = changed.relations[0].bytes.to_vec().unwrap();
            bytes[1] ^= 1;
            changed.relations[0].bytes = bytes.into();
        }
        assert!(!certify_unchanged_b1_physical764(
            Some(&source),
            &source,
            &changed,
            &watched
        ));
        let mut wrong_archive = source.clone();
        {
            let mut bytes = wrong_archive.relations[0].bytes.to_vec().unwrap();
            bytes[0] ^= 1;
            wrong_archive.relations[0].bytes = bytes.into();
        }
        assert!(!certify_unchanged_b1_physical764(
            Some(&source),
            &wrong_archive,
            &head,
            &watched
        ));
        let mut missing = head.clone();
        missing.relations.remove(0);
        assert!(!certify_unchanged_b1_physical764(
            Some(&source),
            &source,
            &missing,
            &watched
        ));
        assert!(!certify_unchanged_b1_physical764(
            Some(&source),
            &source,
            &head,
            &BTreeSet::new()
        ));
        let mut unrelated = head.clone();
        {
            let mut bytes = unrelated.relations[1].bytes.to_vec().unwrap();
            bytes[0] ^= 1;
            unrelated.relations[1].bytes = bytes.into();
        }
        assert!(certify_unchanged_b1_physical764(
            Some(&source),
            &source,
            &unrelated,
            &watched
        ));
    }
}

impl DurableRevisionStore {
    /// Reads the manifest-owned retained CPH1 witness, never a new authority.
    pub fn published_retained_portable_checkpoint817(&self) -> Option<&[u8]> {
        self.retained_portable_checkpoint817.as_deref()
    }

    /// Publishes a narrow native RelationData cut using the existing generation
    /// writer. The caller is responsible for independently issuing the exact
    /// Physical boundary from the original native replay; the original WAL
    /// reissues the complete causal, retry and retained descriptor contract.
    pub fn publish_original_relation_retained_generation816(
        &mut self,
        head: kernel_types::RevisionId,
        retention_epoch: u64,
        boundary: &Revision,
        boundary_physical: &DurablePhysicalCheckpointImage,
        cph1: &[u8],
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        self.publish_original_relation_retained_generation_with_hook821(
            head,
            retention_epoch,
            boundary,
            boundary_physical,
            cph1,
            &mut NoStoreFault,
        )
    }

    #[cfg(feature = "test-crash697")]
    pub fn test_publish_original_relation_retained_generation_crash821(
        &mut self,
        head: kernel_types::RevisionId,
        retention_epoch: u64,
        boundary: &Revision,
        boundary_physical: &DurablePhysicalCheckpointImage,
        cph1: &[u8],
        point: u8,
        marker: &std::path::Path,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        if point > 6 {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "native RelationData checkpoint crash point out of range",
            });
        }
        self.publish_original_relation_retained_generation_with_hook821(
            head,
            retention_epoch,
            boundary,
            boundary_physical,
            cph1,
            &mut super::publication_protocol::TestCrashBarrier697 {
                target: point,
                marker,
            },
        )
    }

    // The old normalized CPH1 issuer deliberately removes causal images and
    // replay proof. Never route proof-bearing or historical FIFO sources through
    // that destructive projection. The future selective replay publisher must
    // independently certify a boundary image before replacing this guard.
    fn require_legacy_relation_cut_without_history_h0015(
        &self,
        causal: Option<&crate::DurableCausalCheckpoint416>,
    ) -> Result<(), DurabilityError> {
        if self.retained_replay_origin_h0003()?.is_some()
            || causal.is_some_and(|checkpoint| {
                checkpoint.images.iter().any(|image| {
                    image.is_key_product1136()
                        || image.bytes.starts_with(b"CFCO1123")
                        || image.bytes.starts_with(b"CFBL1125")
                })
            })
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "selective RelationData cut requires independent historical boundary authority",
            });
        }
        Ok(())
    }

    fn validate_original_relation_cut1048(
        &mut self,
        head: kernel_types::RevisionId,
        retention_epoch: u64,
        boundary: &Revision,
        boundary_physical: &DurablePhysicalCheckpointImage,
        cph1: &[u8],
    ) -> Result<
        (
            super::retention_partition736::OriginalRelationBoundarySource813,
            super::portable_history::PortableHistoricalEpochClosure,
        ),
        DurabilityError,
    > {
        self.require_unreserved_causal_cut1089()?;
        self.require_legacy_relation_cut_without_history_h0015(self.causal_checkpoint416.as_ref())?;
        let invalid = || DurabilityError::Protocol {
            offset: 0,
            reason: "selective RelationData generation lacks original source-issued boundary",
        };
        if self.poisoned
            || self.streaming_checkpoint.is_some()
            || self.backend.is_volatile()
            || self.external_freshness.is_some()
            || self.durable_head != head
            || self.causal_coverage_root >= boundary.id()
            || !self.prepared_transactions.is_empty()
            || !self.migration_complements.is_empty()
            || !self.historical_epoch_anchors.is_empty()
            || !self.portable_historical_epochs.is_empty()
            || ((self.early_source687.is_some() || self.retained_portable_checkpoint817.is_some())
                && !self.published_relation_cut1046()?
                && !self.finite_relation_history1048())
            || !self.checkpoint_adoptions568.is_empty()
            || self.checkpoint_realization.is_some()
            || !self.artifact_cores.is_empty()
            || self.replication.has_retention_dependents734()
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "816 source preflight",
            });
        }
        let original = self.issue_original_relation_boundary_source813(head, retention_epoch)?;
        self.require_legacy_relation_cut_without_history_h0015(
            original
                .material1048()
                .metadata()
                .causal_checkpoint416
                .as_ref(),
        )?;
        let suffix = original.retained().retained_scan.clone();
        if boundary_physical.revision != boundary.id() {
            return Err(invalid());
        }
        original.certify_boundary_physical_h0015(boundary_physical)?;
        if suffix.base_revision() != boundary.id()
            || suffix.durable_revision() != head
            || self
                .stage_original_relation_cph1_candidate815(
                    head,
                    retention_epoch,
                    boundary,
                    boundary_physical,
                )?
                .as_slice()
                != cph1
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "816 suffix reissue",
            });
        }
        let closure = super::portable_history::PortableHistoricalEpochClosure::decode(cph1)?;
        if closure.checkpoint != *boundary
            || closure.recovery_scan != suffix
            || closure.metadata.physical_checkpoint.as_ref() != Some(boundary_physical)
            || closure.metadata.early_source687.is_some()
            || closure.metadata.historical_generation_capsule660.is_some()
            || !closure.metadata.historical_epoch_anchors.is_empty()
            || !closure.metadata.migration_complements.is_empty()
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "816 candidate closure",
            });
        }
        Ok((original, closure))
    }

    fn publish_original_relation_retained_generation_with_hook821(
        &mut self,
        head: kernel_types::RevisionId,
        retention_epoch: u64,
        boundary: &Revision,
        boundary_physical: &DurablePhysicalCheckpointImage,
        cph1: &[u8],
        hook: &mut impl StoreFaultHook,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        if self.backend.is_single_file() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "directory cut requires directory generation writer",
            });
        }
        let (original, closure) = self.validate_original_relation_cut1048(
            head,
            retention_epoch,
            boundary,
            boundary_physical,
            cph1,
        )?;
        let suffix = closure.recovery_scan.clone();
        let directory = self.backend.directory_root()?.to_path_buf();
        let original_manifest = super::manifest::read_current_manifest(&directory)?;
        if original_manifest.generation != self.generation
            || original_manifest.base_revision != self.checkpoint.id()
            || self.issue_original_relation_boundary_source813(head, retention_epoch)? != original
            || super::manifest::read_current_manifest(&directory)? != original_manifest
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "816 manifest reissue",
            });
        }
        let saved = (
            self.committed_transactions.clone(),
            self.retired_retry_keys744.clone(),
            self.revision_effects.clone(),
            self.revision_effect_frontiers.clone(),
            self.causal_coverage_root,
            self.physical_checkpoint.clone(),
            self.causal_checkpoint416.clone(),
            self.retained_portable_checkpoint817.clone(),
            self.early_source687.take(),
        );
        self.committed_transactions = closure.metadata.committed_transactions;
        self.retired_retry_keys744 = closure.metadata.retired_retry_keys744;
        self.revision_effects = closure.metadata.revision_effects;
        self.revision_effect_frontiers = closure.metadata.revision_effect_frontiers;
        self.causal_coverage_root = boundary.id();
        self.physical_checkpoint = Some(boundary_physical.clone());
        self.causal_checkpoint416 = None;
        self.retained_portable_checkpoint817 = Some(cph1.to_vec());
        let materializations = self.materialization_specs.clone();
        let artifacts = self.physical_artifact_specs.clone();
        let cores = self.artifact_cores.clone();
        let mut publication = super::publication_protocol::PublicationAttempt::default();
        let result = self.publish_checkpoint_generation457(
            boundary.id(),
            &materializations,
            &artifacts,
            &cores,
            None,
            hook,
            &mut publication,
            super::CheckpointAuthority::Full(boundary.clone()),
            None,
            Some(&suffix),
            true,
            None,
            None,
            |directory, generation| {
                super::checkpoint_storage::write_checkpoint_generation(
                    directory, generation, boundary,
                )
            },
        );
        if result.is_err() {
            if publication.requires_recovery_after_error() {
                self.poisoned = true;
            } else {
                (
                    self.committed_transactions,
                    self.retired_retry_keys744,
                    self.revision_effects,
                    self.revision_effect_frontiers,
                    self.causal_coverage_root,
                    self.physical_checkpoint,
                    self.causal_checkpoint416,
                    self.retained_portable_checkpoint817,
                    self.early_source687,
                ) = saved;
            }
        }
        result
    }
    pub fn publish_original_relation_retained_head1048(
        &mut self,
        head: &kernel_revision::RowlessRevisionCandidate,
        source: std::sync::Arc<dyn crate::SourceIssuedCheckpointLineage457>,
        head_physical: &DurablePhysicalCheckpointImage,
        head_causal: Option<&crate::DurableCausalCheckpoint416>,
        retention_epoch: u64,
        boundary: &Revision,
        boundary_physical: &DurablePhysicalCheckpointImage,
        cph1: &[u8],
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        self.publish_original_relation_retained_head_with_hook1048(
            head,
            source,
            head_physical,
            head_causal,
            retention_epoch,
            boundary,
            boundary_physical,
            cph1,
            &mut NoStoreFault,
        )
    }

    #[cfg(feature = "test-crash697")]
    pub fn test_publish_original_relation_retained_head_crash1048(
        &mut self,
        head: &kernel_revision::RowlessRevisionCandidate,
        source: std::sync::Arc<dyn crate::SourceIssuedCheckpointLineage457>,
        head_physical: &DurablePhysicalCheckpointImage,
        head_causal: Option<&crate::DurableCausalCheckpoint416>,
        retention_epoch: u64,
        boundary: &Revision,
        boundary_physical: &DurablePhysicalCheckpointImage,
        cph1: &[u8],
        point: u8,
        marker: &std::path::Path,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        if point > 6 {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "native RelationData checkpoint crash point out of range",
            });
        }
        self.publish_original_relation_retained_head_with_hook1048(
            head,
            source,
            head_physical,
            head_causal,
            retention_epoch,
            boundary,
            boundary_physical,
            cph1,
            &mut super::publication_protocol::TestCrashBarrier697 {
                target: point,
                marker,
            },
        )
    }

    fn publish_original_relation_retained_head_with_hook1048(
        &mut self,
        head: &kernel_revision::RowlessRevisionCandidate,
        source: std::sync::Arc<dyn crate::SourceIssuedCheckpointLineage457>,
        head_physical: &DurablePhysicalCheckpointImage,
        head_causal: Option<&crate::DurableCausalCheckpoint416>,
        retention_epoch: u64,
        boundary: &Revision,
        boundary_physical: &DurablePhysicalCheckpointImage,
        cph1: &[u8],
        hook: &mut impl StoreFaultHook,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        let invalid = || DurabilityError::Protocol {
            offset: 0,
            reason: "selective Single-file head differs from original native source",
        };
        if !self.backend.is_single_file()
            || head_physical.revision != head.id()
            || head_physical.schema_revision != head.semantic_context().schema.revision
            || !self.pinned_historical_generations_for(None).is_empty()
        {
            return Err(invalid());
        }
        self.require_legacy_relation_cut_without_history_h0015(head_causal)?;
        let (original, closure) = self.validate_original_relation_cut1048(
            head.id(),
            retention_epoch,
            boundary,
            boundary_physical,
            cph1,
        )?;
        let committed_digest = original
            .original_scan()
            .committed()
            .last()
            .filter(|entry| entry.descriptor.target_revision == head.id())
            .and_then(|entry| entry.descriptor.physical_transition.as_ref())
            .and_then(|image| image.original_target_physical_digest819)
            .ok_or_else(invalid)?;
        if committed_digest != crate::DurableCausalCheckpoint416::physical_digest416(head_physical)
            || self.issue_original_relation_boundary_source813(head.id(), retention_epoch)?
                != original
        {
            return Err(invalid());
        }
        let archive =
            super::portable_history::EarlySourceArchive1028::from_normalized_relation_cut1047(
                cph1,
            )?;
        let saved = (
            std::mem::replace(
                &mut self.committed_transactions,
                closure.metadata.committed_transactions,
            ),
            std::mem::replace(
                &mut self.retired_retry_keys744,
                closure.metadata.retired_retry_keys744,
            ),
            std::mem::replace(
                &mut self.revision_effects,
                closure.metadata.revision_effects,
            ),
            std::mem::replace(
                &mut self.revision_effect_frontiers,
                closure.metadata.revision_effect_frontiers,
            ),
            std::mem::replace(&mut self.causal_coverage_root, boundary.id()),
            self.early_source687.take(),
        );
        let result = self.rotate_single_file_source_native_inner572(
            head,
            source,
            head_physical,
            head_causal,
            Some(archive),
            None,
            hook,
        );
        if result.is_err() && !self.poisoned {
            (
                self.committed_transactions,
                self.retired_retry_keys744,
                self.revision_effects,
                self.revision_effect_frontiers,
                self.causal_coverage_root,
                self.early_source687,
            ) = saved;
        }
        result
    }
}
