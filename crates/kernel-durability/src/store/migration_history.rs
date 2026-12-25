use std::collections::{BTreeMap, BTreeSet};

use kernel_change::RevisionEffectId;
use kernel_revision::Revision;
use kernel_types::SchemaRevisionId;

use super::publication_protocol::{NoStoreFault, StoreFaultHook};
use super::{DurableGenerationReceipt, DurableRevisionStore};
use crate::domain::{
    DurableMigrationComplement, HistoricalComplementError, HistoricalEpochAnchor,
    LocalHistoricalComplementChain, MigrationPhysicalAuthority, SchemaMigrationPhysicalState,
};
use crate::runtime::DurabilityError;

type MigrationComplementKey = (SchemaRevisionId, SchemaRevisionId);
pub(super) type MigrationComplementIndex =
    kernel_persistent::PersistentOrdMap<MigrationComplementKey, usize>;
fn complement_index_source1481(
    index: &MigrationComplementIndex,
    source: SchemaRevisionId,
) -> Option<usize> {
    let lower = (source, SchemaRevisionId::new(0));
    index
        .iter_from_rank1103(index.rank_before(&lower))
        .next()
        .and_then(|((actual, _), position)| (*actual == source).then_some(*position))
}

pub(super) fn migration_step_replay_compatible(
    durable: &DurableMigrationComplement,
    incoming: &DurableMigrationComplement,
) -> bool {
    durable.source_schema == incoming.source_schema
        && durable.target_schema == incoming.target_schema
        && durable.lens_spec == incoming.lens_spec
        && durable.semantic_pins == incoming.semantic_pins
        && durable.encoding_version == incoming.encoding_version
        && durable.retention == incoming.retention
        && (durable.released
            || (durable.released == incoming.released
                && durable.local_complement == incoming.local_complement))
}

pub(super) fn migration_complement_key(
    complement: &DurableMigrationComplement,
) -> MigrationComplementKey {
    (complement.source_schema, complement.target_schema)
}

pub(super) trait ComplementAppender1318 {
    fn complement_at(&self, index: usize) -> &DurableMigrationComplement;
    fn complement_len(&self) -> usize;
    fn append_complement(&mut self, step: DurableMigrationComplement);
    fn last_complement(&self) -> Option<&DurableMigrationComplement> {
        self.complement_len()
            .checked_sub(1)
            .map(|pos| self.complement_at(pos))
    }
}
impl ComplementAppender1318 for Vec<DurableMigrationComplement> {
    fn complement_at(&self, index: usize) -> &DurableMigrationComplement {
        &self[index]
    }
    fn complement_len(&self) -> usize {
        self.len()
    }
    fn append_complement(&mut self, step: DurableMigrationComplement) {
        self.push(step);
    }
}
impl ComplementAppender1318 for super::HistoricalComplements1318 {
    fn complement_at(&self, index: usize) -> &DurableMigrationComplement {
        self.get(index).expect("live complement index")
    }
    fn complement_len(&self) -> usize {
        self.len()
    }
    fn append_complement(&mut self, step: DurableMigrationComplement) {
        self.push(step);
    }
}
pub(super) fn validate_migration_complement_append(
    complements: &impl ComplementAppender1318,
    index: &MigrationComplementIndex,
    base_schema: SchemaRevisionId,
    complement: &DurableMigrationComplement,
) -> Result<(), DurabilityError> {
    let key = migration_complement_key(complement);
    if let Some(&position) = index.get(&key) {
        if migration_step_replay_compatible(complements.complement_at(position), complement) {
            return Ok(());
        }
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: "migration complement step identity conflicts with durable history",
        });
    }
    let expected_source = complements
        .last_complement()
        .map_or(base_schema, |previous| previous.target_schema);
    if complement.source_schema != expected_source {
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: "migration complement chain is discontinuous",
        });
    }
    if complement_index_source1481(index, complement.source_schema).is_some() {
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: "migration complement chain revisits a schema revision",
        });
    }
    Ok(())
}

pub(super) fn append_migration_complement(
    complements: &mut impl ComplementAppender1318,
    index: &mut MigrationComplementIndex,
    base_schema: SchemaRevisionId,
    complement: DurableMigrationComplement,
) -> Result<(), DurabilityError> {
    validate_migration_complement_append(complements, index, base_schema, &complement)?;
    let key = migration_complement_key(&complement);
    if index.contains_key(&key) {
        return Ok(());
    }
    let position = complements.complement_len();
    complements.append_complement(complement);
    index.insert(key, position);
    Ok(())
}

pub(super) struct MigrationCommitOverlay<'a> {
    complements: &'a super::HistoricalComplements1318,
    index: &'a MigrationComplementIndex,
    base_schema: SchemaRevisionId,
    staged: Vec<DurableMigrationComplement>,
    staged_by_key: BTreeMap<MigrationComplementKey, usize>,
    staged_sources: BTreeSet<SchemaRevisionId>,
}

impl<'a> MigrationCommitOverlay<'a> {
    pub(super) fn new(
        complements: &'a super::HistoricalComplements1318,
        index: &'a MigrationComplementIndex,
        base_schema: SchemaRevisionId,
    ) -> Self {
        Self {
            complements,
            index,
            base_schema,
            staged: Vec::new(),
            staged_by_key: BTreeMap::new(),
            staged_sources: BTreeSet::new(),
        }
    }

    pub(super) fn prepare_append(
        &mut self,
        complement: &DurableMigrationComplement,
    ) -> Result<(), DurabilityError> {
        let key = migration_complement_key(complement);
        if let Some(&position) = self.index.get(&key) {
            if migration_step_replay_compatible(&self.complements[position], complement) {
                return Ok(());
            }
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "migration complement step identity conflicts with durable history",
            });
        }
        if let Some(&position) = self.staged_by_key.get(&key) {
            if migration_step_replay_compatible(&self.staged[position], complement) {
                return Ok(());
            }
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "migration complement step identity conflicts with durable history",
            });
        }
        let expected_source = self.staged.last().map_or_else(
            || {
                self.complements
                    .last_complement()
                    .map_or(self.base_schema, |previous| previous.target_schema)
            },
            |previous| previous.target_schema,
        );
        if complement.source_schema != expected_source {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "migration complement chain is discontinuous",
            });
        }
        let source_seen = complement_index_source1481(self.index, complement.source_schema)
            .is_some()
            || self.staged_sources.contains(&complement.source_schema);
        if source_seen {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "migration complement chain revisits a schema revision",
            });
        }
        let position = self.staged.len();
        self.staged.push(complement.clone());
        self.staged_by_key.insert(key, position);
        self.staged_sources.insert(complement.source_schema);
        Ok(())
    }

    pub(super) fn into_appends(self) -> Vec<DurableMigrationComplement> {
        self.staged
    }
}

pub(super) fn publish_prepared_migration_complements(
    complements: &mut impl ComplementAppender1318,
    index: &mut MigrationComplementIndex,
    prepared: Vec<DurableMigrationComplement>,
) {
    for complement in prepared {
        let key = migration_complement_key(&complement);
        debug_assert!(!index.contains_key(&key));
        let position = complements.complement_len();
        complements.append_complement(complement);
        index.insert(key, position);
    }
}

pub(super) fn migration_complement_index(
    complements: &[DurableMigrationComplement],
    base_schema: SchemaRevisionId,
) -> Result<MigrationComplementIndex, DurabilityError> {
    let mut validated = Vec::with_capacity(complements.len());
    let mut index = MigrationComplementIndex::default();
    for complement in complements {
        append_migration_complement(&mut validated, &mut index, base_schema, complement.clone())?;
    }
    Ok(index)
}

fn allows_source_mixed_checkpoint_guard864(
    guard: Option<crate::ClientIntentGuardDigest>,
    transaction: kernel_types::ClientTransactionId,
    source: kernel_types::RevisionId,
    target: kernel_types::RevisionId,
) -> bool {
    guard.is_none_or(|actual| {
        actual == crate::native_source_issued_finite_model_guard673(transaction, source, target)
    })
}

/// Independently replay one original, retained RowLocal physical rank mapping
/// against a committed inverse Carrier. This is a bounded first-party law,
/// not a user-supplied handle mapping or a new journal/guard.
fn replays_original_row_local_inverse(
    material: &super::recovery::HistoricalEpochMaterial,
    original: &crate::domain::DurableRevisionEffectRecord,
    migration: &crate::domain::DurableRevisionEffectRecord,
    inverse: &crate::domain::DurableRevisionEffectRecord,
) -> bool {
    use kernel_model::CarrierOwner;
    use kernel_semantics::{CarrierInverseRequirement640 as Requirement, CarrierMutation};
    use kernel_transport::MigrationRelationRewrite;

    let crate::domain::DurableTransactionIntent::SchemaMigration { program, .. } =
        &migration.intent
    else {
        return false;
    };
    let [MigrationRelationRewrite::Rows(rewrite)] = program.relation_rewrites() else {
        return false;
    };
    if rewrite.source_relation != rewrite.target_relation
        || original.target_revision != migration.source_revision
        || inverse.source_revision != migration.target_revision
        || inverse.target_revision.raw() != migration.target_revision.raw().saturating_add(1)
    {
        return false;
    }
    let Some(prefix) = material
        .recovery_scan()
        .committed_prefix_through721(migration.source_revision)
    else {
        return false;
    };
    if material.checkpoint().id() < migration.source_revision
        && !prefix.committed().iter().any(|step| {
            let candidate = &step.descriptor;
            candidate.revision_effect_id == Some(original.id)
                && candidate.source_revision == original.source_revision
                && candidate.target_revision == original.target_revision
                && candidate.transaction_id == original.transaction_id
                && candidate.intent == original.intent
                && candidate.change.canonical_causal_projection() == original.change
        })
    {
        return false;
    }
    let Ok(transport) = program.verify(
        material.checkpoint().semantic_context(),
        material.semantic_registry(),
    ) else {
        return false;
    };
    let Some(committed_migration) = material.recovery_scan().committed().iter().find(|item| {
        item.descriptor.source_revision == migration.source_revision
            && item.descriptor.target_revision == migration.target_revision
            && item.descriptor.revision_effect_id == Some(migration.id)
    }) else {
        return false;
    };
    let Some(image) = committed_migration.descriptor.physical_transition.as_ref() else {
        return false;
    };
    if image.validate().is_err()
        || image.incremental
        || image
            .relations
            .binary_search_by_key(&rewrite.target_relation, |item| item.relation)
            .is_err()
    {
        return false;
    }
    let [witness] = image.row_local_preimages718.as_slice() else {
        return false;
    };
    if witness.source_relation != rewrite.source_relation
        || witness.target_relation != rewrite.target_relation
        || witness.source_revision != migration.source_revision
        || witness.target_revision != migration.target_revision
        || witness.source_next_occurrence_slot719.is_none()
    {
        return false;
    }
    let crate::domain::DurableRevisionChange::MixedRevision {
        carrier_effect: Some(original_carrier),
        ..
    } = &original.change
    else {
        return false;
    };
    let crate::domain::DurableRevisionChange::MixedRevision {
        carrier_effect: Some(inverse_carrier),
        ..
    } = &inverse.change
    else {
        return false;
    };
    let Ok(requirements) = original_carrier.inverse_requirements640() else {
        return false;
    };
    let [Requirement::Replace { current, previous }] = requirements.as_slice() else {
        return false;
    };
    let [CarrierMutation::Update { source, old, new }] = inverse_carrier.mutations() else {
        return false;
    };
    if current.owner() != CarrierOwner::Relation(rewrite.source_relation)
        || previous.owner() != current.owner()
        || old.owner() != CarrierOwner::Relation(rewrite.target_relation)
        || new.owner() != old.owner()
        || previous.occurrence() != current.occurrence()
        || source.owner != old.owner()
        || source.revision != inverse.source_revision
        || source.occurrence != old.occurrence()
        || new.occurrence() != old.occurrence()
        || new.source_revision() != inverse.target_revision
    {
        return false;
    }
    let Some(source_current) = current.relation_row() else {
        return false;
    };
    let Some(source_previous) = previous.relation_row() else {
        return false;
    };
    let Some(target_current) = old.relation_row() else {
        return false;
    };
    let Some(target_previous) = new.relation_row() else {
        return false;
    };
    let Some((rank, (_, source_row))) = witness
        .old_occurrences
        .iter()
        .enumerate()
        .find(|(_, (handle, _))| *handle == current.occurrence())
    else {
        return false;
    };
    if source_row != source_current {
        return false;
    }
    let Ok((before, after)) = transport.transport_row_local_inverse_pair868(
        rewrite.target_relation,
        source_previous,
        source_current,
    ) else {
        return false;
    };
    if &before != target_previous
        || &after != target_current
        || old.occurrence() != current.occurrence()
    {
        return false;
    }
    let Some(definition) = transport.target().schema.relation(rewrite.target_relation) else {
        return false;
    };
    let (is_set, equivalences) = match &definition.semantics {
        kernel_schema::RelationSemantics::Set {
            column_equivalences,
        } => (true, column_equivalences),
        kernel_schema::RelationSemantics::Bag {
            column_equivalences,
        } => (false, column_equivalences),
    };
    if is_set {
        let Ok(proposal) = kernel_query::canonical_row_key(
            &before,
            equivalences,
            transport.target(),
            material.semantic_registry(),
        ) else {
            return false;
        };
        let mut retained = BTreeSet::new();
        for (position, (_, row)) in witness.old_occurrences.iter().enumerate() {
            if position == rank {
                continue;
            }
            let Ok(projected) = transport.transform_row_local_slice(rewrite.target_relation, row)
            else {
                return false;
            };
            let Ok(key) = kernel_query::canonical_row_key(
                &projected,
                equivalences,
                transport.target(),
                material.semantic_registry(),
            ) else {
                return false;
            };
            if key == proposal || !retained.insert(key) {
                return false;
            }
        }
    }
    true
}

pub(super) fn allows_native_epoch_mixed_checkpoint865(
    material: Option<&super::recovery::HistoricalEpochMaterial>,
    record: &crate::domain::DurableRevisionEffectRecord,
    records: &[std::sync::Arc<crate::domain::DurableRevisionEffectRecord>],
    guard: crate::ClientIntentGuardDigest,
) -> bool {
    let Some(migration) = records
        .iter()
        .find(|prior| prior.target_revision == record.source_revision)
    else {
        return false;
    };
    let Some(original) = records
        .iter()
        .find(|prior| prior.target_revision == migration.source_revision)
    else {
        return false;
    };
    let crate::domain::DurableRevisionChange::MixedRevision {
        model_delta: original_forward,
        model_complement: Some(original_reverse),
        carrier_effect: Some(carrier),
        ..
    } = &original.change
    else {
        return false;
    };
    let crate::domain::DurableRevisionChange::MixedRevision {
        model_delta: inverse_forward,
        model_complement: Some(inverse_reverse),
        ..
    } = &record.change
    else {
        return false;
    };
    let crate::domain::DurableTransactionIntent::SchemaMigration { program, .. } =
        &migration.intent
    else {
        return false;
    };
    let Some((expected_forward, expected_inverse)) =
        crate::domain::replay_sparse_epoch_inverse867(original_forward, original_reverse, program)
    else {
        return false;
    };
    if inverse_forward != &expected_inverse || inverse_reverse.as_ref() != &expected_forward {
        return false;
    }
    if !program.relation_rewrites().is_empty()
        && !material.is_some_and(|material| {
            replays_original_row_local_inverse(material, original, migration, record)
        })
    {
        return false;
    }
    let Ok(requirements) = carrier.inverse_requirements640() else {
        return false;
    };
    crate::native_epoch_mixed_inverse_guard865(
        record.transaction_id,
        original,
        migration,
        record.source_revision,
        record.target_revision,
        requirements.len(),
    ) == Some(guard)
}

fn checkpoint_inverse_carrier_pair1041(
    original: Option<&kernel_semantics::CarrierCommitEffect>,
    inverse: Option<&kernel_semantics::CarrierCommitEffect>,
) -> bool {
    use kernel_semantics::{CarrierInverseRequirement640 as Requirement, CarrierMutation};
    let (Some(original), Some(inverse)) = (original, inverse) else {
        return original.is_none_or(|effect| effect.is_empty())
            && inverse.is_none_or(|effect| effect.is_empty());
    };
    let Ok(mut remaining) = original.inverse_requirements640() else {
        return false;
    };
    if inverse.inverse_requirements640().is_err() || remaining.len() != inverse.mutations().len() {
        return false;
    }
    let same = |a: &kernel_model::Carrier, b: &kernel_model::Carrier| {
        a.owner() == b.owner()
            && a.occurrence() == b.occurrence()
            && a.relation_row() == b.relation_row()
            && a.semantic_coordinates() == b.semantic_coordinates()
    };
    for mutation in inverse.mutations() {
        let Some(index) =
            remaining
                .iter()
                .position(|requirement| match (requirement, mutation) {
                    (Requirement::Retire { current }, CarrierMutation::Delete { old, .. }) => {
                        same(current, old)
                    }
                    (Requirement::Reinstate { previous }, CarrierMutation::Create { new }) => {
                        new.owner() == previous.owner()
                            && new.occurrence() != previous.occurrence()
                            && new.relation_row() == previous.relation_row()
                            && new.semantic_coordinates() == previous.semantic_coordinates()
                    }
                    (
                        Requirement::Replace { current, previous },
                        CarrierMutation::Update { old, new, .. },
                    ) => {
                        if current.owner() != old.owner()
                            || current.occurrence() != old.occurrence()
                            || previous.owner() != new.owner()
                            || previous.occurrence() != new.occurrence()
                        {
                            return false;
                        }
                        let (Some(pre), Some(post), Some(before), Some(after)) = (
                            previous.relation_row(),
                            current.relation_row(),
                            old.relation_row(),
                            new.relation_row(),
                        ) else {
                            return false;
                        };
                        pre.len() == post.len()
                            && pre.len() == before.len()
                            && pre.len() == after.len()
                            && pre.iter().zip(post).zip(before.iter().zip(after)).all(
                                |((a, b), (c, d))| if a == b { c == d } else { c == b && d == a },
                            )
                    }
                    _ => false,
                })
        else {
            return false;
        };
        remaining.swap_remove(index);
    }
    remaining.is_empty()
}

fn allows_retained_historical_inverse1041(
    record: &crate::domain::DurableRevisionEffectRecord,
    records: &[std::sync::Arc<crate::domain::DurableRevisionEffectRecord>],
    guard: crate::ClientIntentGuardDigest,
) -> bool {
    use crate::domain::DurableRevisionChange as Change;
    if let Some((id, target)) = guard.group_historical1217() {
        let Some(original) = records
            .iter()
            .find(|r| r.id.0 == id && r.target_revision == target)
        else {
            return false;
        };
        let mut cursor = record.source_revision;
        let mut suffix = Vec::new_in(cfmd_allocator::HistoryScratchAllocation);
        while cursor != target {
            let Some(edge) = records.iter().find(|r| r.target_revision == cursor) else {
                return false;
            };
            if cursor < target || edge.source_revision >= cursor {
                return false;
            }
            suffix.push(edge.as_ref());
            cursor = edge.source_revision;
        }
        return record.validate_group_historical1217(original, suffix.into_iter().rev());
    }
    records.iter().any(|original| {
        if original.target_revision > record.source_revision
            || original.validate_identity().is_err()
            || records.iter().any(|edge| {
                edge.source_revision >= original.target_revision
                    && edge.target_revision <= record.source_revision
                    && matches!(edge.change, Change::SchemaMigration)
            })
        {
            return false;
        }
        match (&original.change, &record.change) {
            (
                Change::RelationData {
                    semantic_revision: a,
                    carrier_effect: Some(old),
                    ..
                },
                Change::RelationData {
                    semantic_revision: b,
                    carrier_effect: Some(new),
                    ..
                },
            ) => {
                a == b
                    && guard
                        == crate::native_historical_inverse_of_guard851(
                            original.id.0,
                            original.target_revision,
                            record.source_revision,
                            old.mutations().len(),
                        )
                    && checkpoint_inverse_carrier_pair1041(Some(old), Some(new))
            }
            (
                Change::MixedRevision {
                    semantic_revision: a,
                    carrier_effect: old,
                    model_delta: forward,
                    model_complement: Some(reverse),
                    ..
                },
                Change::MixedRevision {
                    semantic_revision: b,
                    carrier_effect: new,
                    model_delta: inverse,
                    model_complement: Some(complement),
                    ..
                },
            ) => {
                a == b
                    && guard
                        == crate::native_historical_mixed_inverse_guard676(
                            original.id.0,
                            original.target_revision,
                            record.source_revision,
                        )
                    && forward == complement.as_ref()
                    && inverse == reverse.as_ref()
                    && checkpoint_inverse_carrier_pair1041(old.as_ref(), new.as_ref())
            }
            _ => false,
        }
    })
}

fn allows_group_identity_epoch_checkpoint1224(
    migration: &crate::domain::DurableRevisionEffectRecord,
    inverse: &crate::domain::DurableRevisionEffectRecord,
    records: &[std::sync::Arc<crate::domain::DurableRevisionEffectRecord>],
    guard: crate::ClientIntentGuardDigest,
) -> bool {
    let Some((id, target)) = guard.group_historical1217() else {
        return false;
    };
    let Some(original) = records
        .iter()
        .find(|r| r.id.0 == id && r.target_revision == target)
    else {
        return false;
    };
    let crate::domain::DurableRevisionChange::MixedRevision {
        semantic_revision, ..
    } = &inverse.change
    else {
        return false;
    };
    original.certifies_identity_epoch_inverse_origin1224(migration, *semantic_revision)
        && allows_retained_historical_inverse1041(inverse, records, guard)
}

fn certifies_exact_model_graph_complement695(
    forward: &crate::domain::DurableModelDelta,
    reverse: &crate::domain::DurableModelDelta,
) -> bool {
    let strictly_ordered =
        |items: &[kernel_types::EntityId]| items.windows(2).all(|pair| pair[0] < pair[1]);
    let no_overlap = |inserted: &[kernel_types::EntityId], removed: &[kernel_types::EntityId]| {
        inserted.iter().all(|id| removed.binary_search(id).is_err())
    };
    let container_pair = |before: bool,
                          after: bool,
                          inserted: &[kernel_types::EntityId],
                          removed: &[kernel_types::EntityId]| {
        (after || inserted.is_empty())
            && (before || removed.is_empty())
            && (before != after || !inserted.is_empty() || !removed.is_empty())
    };
    !forward.is_empty()
        && forward.lifecycle_entities_inserted == reverse.lifecycle_entities_removed
        && forward.lifecycle_entities_removed == reverse.lifecycle_entities_inserted
        && forward.lifecycle_roots_inserted == reverse.lifecycle_roots_removed
        && forward.lifecycle_roots_removed == reverse.lifecycle_roots_inserted
        && [
            &forward.lifecycle_entities_inserted,
            &forward.lifecycle_entities_removed,
            &forward.lifecycle_roots_inserted,
            &forward.lifecycle_roots_removed,
        ]
        .into_iter()
        .all(|entries| strictly_ordered(entries))
        && no_overlap(
            &forward.lifecycle_entities_inserted,
            &forward.lifecycle_entities_removed,
        )
        && no_overlap(
            &forward.lifecycle_roots_inserted,
            &forward.lifecycle_roots_removed,
        )
        && forward.fields.len() == reverse.fields.len()
        && forward
            .fields
            .iter()
            .zip(&reverse.fields)
            .all(|(a, b)| a.field == b.field && a.owner == b.owner && a.value != b.value)
        && forward
            .fields
            .windows(2)
            .all(|items| (items[0].field, items[0].owner) < (items[1].field, items[1].owner))
        && forward.carriers.len() == reverse.carriers.len()
        && forward
            .carriers
            .iter()
            .zip(&reverse.carriers)
            .all(|(a, b)| {
                a.carrier == b.carrier
                    && container_pair(b.target_present, a.target_present, &a.inserted, &a.removed)
                    && a.inserted == b.removed
                    && a.removed == b.inserted
                    && strictly_ordered(&a.inserted)
                    && strictly_ordered(&a.removed)
                    && no_overlap(&a.inserted, &a.removed)
            })
        && forward
            .carriers
            .windows(2)
            .all(|items| items[0].carrier < items[1].carrier)
        && forward.lifecycle_keeps_alive.len() == reverse.lifecycle_keeps_alive.len()
        && forward
            .lifecycle_keeps_alive
            .iter()
            .zip(&reverse.lifecycle_keeps_alive)
            .all(|(a, b)| {
                a.parent == b.parent
                    && container_pair(b.target_present, a.target_present, &a.inserted, &a.removed)
                    && a.inserted == b.removed
                    && a.removed == b.inserted
                    && strictly_ordered(&a.inserted)
                    && strictly_ordered(&a.removed)
                    && no_overlap(&a.inserted, &a.removed)
            })
        && forward
            .lifecycle_keeps_alive
            .windows(2)
            .all(|items| items[0].parent < items[1].parent)
}

impl DurableRevisionStore {
    #[must_use]
    pub fn migration_complements(&self) -> &[DurableMigrationComplement] {
        &self.migration_complements
    }

    #[must_use]
    pub fn historical_epoch_anchors(
        &self,
    ) -> &kernel_persistent::PersistentOrdMap<RevisionEffectId, HistoricalEpochAnchor> {
        &self.historical_epoch_anchors
    }

    /// A Physical checkpoint is not an authority for the historical Γ
    /// proof carried by WAL migration effects. Until that exact proof has a
    /// source-issued checkpoint representation, do not compact those effects.
    pub fn certify_native_historical_checkpoint_cut624(&self) -> Result<(), DurabilityError> {
        if !self.historical_epoch_anchors.is_empty() {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "native checkpoint would compact retained historical Γ without a source-issued proof",
            });
        }
        Ok(())
    }

    /// A retained migration cut admits certified source-issued Carrier transitions,
    /// observational epochs with original witnesses and exact scalar-field-only
    /// mixed transitions. The rowless publisher independently checks cold Γ
    /// and pinned model fields before PREPARE. Lifecycle, ownership, guards,
    /// missing complements and legacy non-Carrier changes remain fail-closed.
    pub fn certify_native_migration_only_checkpoint661(&self) -> Result<(), DurabilityError> {
        self.historical_causal_read1319()
            .certify_historical_operator_classes721(false, &BTreeMap::new(), &BTreeSet::new())
    }

    /// Admit RowLocal only under the existing canonical historical capsule.
    /// The upper Physical/B1 publisher must additionally run the cold source
    /// reconstruction before entering the checkpoint publication protocol.
    pub fn certify_native_historical_checkpoint721(
        &mut self,
        capsule: &[u8],
    ) -> Result<(), DurabilityError> {
        let checked = self.check_historical_generation_capsule1438(capsule)?;
        self.historical_causal_read1319()
            .certify_native_historical_operators1452(checked.original1452())
    }

    /// Returns physical progress for every committed schema migration without
    /// consulting a second progress journal.  A migration is pending physical
    /// materialization exactly while its target lives above the active
    /// checkpoint frontier.
    pub fn schema_migration_physical_states(
        &self,
    ) -> Result<Vec<SchemaMigrationPhysicalState>, DurabilityError> {
        let checkpoint_revision = self.checkpoint.id();
        let checkpoint_effects = self
            .revision_effect_ideal(checkpoint_revision)?
            .map(|ideal| ideal.events().keys().copied().collect::<BTreeSet<_>>())
            .unwrap_or_default();
        let mut states = Vec::new();
        for record in self.revision_effects.values() {
            let Some(event) = record.semantic_change_event() else {
                continue;
            };
            let authority = if checkpoint_effects.contains(&event.effect_id) {
                MigrationPhysicalAuthority::NativeCheckpoint {
                    generation: self.generation,
                    checkpoint_revision,
                }
            } else {
                let anchor = self.historical_epoch_anchors.get(&event.effect_id).ok_or(
                    DurabilityError::Protocol {
                        offset: 0,
                        reason: "pending schema migration is missing source epoch authority",
                    },
                )?;
                MigrationPhysicalAuthority::WalForwardCutover {
                    source_generation: anchor.generation,
                    checkpoint_revision,
                }
            };
            states.push(SchemaMigrationPhysicalState {
                effect_id: event.effect_id,
                source_revision: event.source_revision,
                target_revision: event.target_revision,
                source_schema: event.source_schema,
                target_schema: event.target_schema,
                authority,
            });
        }
        Ok(states)
    }

    /// Materializes all currently pending semantic cutovers into one native
    /// checkpoint.  This is storage maintenance only: no revision/effect is
    /// appended.  Multiple pending migrations collapse into one checkpoint
    /// publication rather than forcing one rewrite per semantic boundary.
    pub fn materialize_pending_schema_migrations(
        &mut self,
        revision: &Revision,
    ) -> Result<Option<DurableGenerationReceipt>, DurabilityError> {
        let pending = self
            .schema_migration_physical_states()?
            .into_iter()
            .any(|state| state.authority.is_pending());
        if !pending {
            return Ok(None);
        }
        self.rotate_checkpoint(revision).map(Some)
    }

    pub(super) fn pinned_historical_generations(&self) -> BTreeSet<u64> {
        self.pinned_historical_generations_for(self.checkpoint_realization.as_ref())
    }

    pub(super) fn pinned_historical_generations_for(
        &self,
        realization: Option<&crate::realization::DurableFactorizedRealization>,
    ) -> BTreeSet<u64> {
        self.historical_epoch_anchors
            .values()
            .filter(|anchor| {
                if self
                    .portable_historical_epochs
                    .contains_key(&anchor.effect_id)
                {
                    return false;
                }
                let Some(physical) = realization else {
                    return true;
                };
                let Some(root) = physical.historical_root(anchor.effect_id) else {
                    return true;
                };
                root.revision() != anchor.source_revision
                    || root.semantic_context().is_none_or(|context| {
                        context.revision().schema != anchor.source_schema
                            || self.semantic_registry.validate_context(context).is_err()
                    })
            })
            .map(|anchor| anchor.generation)
            .chain(
                self.carrier_history_pins_h0018
                    .values()
                    .filter_map(|reference| reference.retained_generation1164()),
            )
            .collect()
    }

    /// Resolves the exact locally-restorable complement chain between schema
    /// revisions. Retention policy is enforced here: released local payload,
    /// explicit Forget, and external-archive authority are never silently
    /// treated as locally reversible history.
    pub fn local_historical_complement_chain(
        &self,
        source: SchemaRevisionId,
        target: SchemaRevisionId,
    ) -> Result<LocalHistoricalComplementChain, HistoricalComplementError> {
        if source == target {
            return Ok(LocalHistoricalComplementChain::default());
        }
        let Some(start_position) =
            complement_index_source1481(&self.migration_complement_index, source)
        else {
            return Err(HistoricalComplementError::PathNotFound { source, target });
        };
        let mut cursor = source;
        let mut chain = LocalHistoricalComplementChain::default();
        for durable in self.migration_complements.iter_from(start_position) {
            if durable.source_schema != cursor {
                return Err(HistoricalComplementError::PathNotFound { source, target });
            }
            let Some(capsule) = durable.local_capsule() else {
                match durable.retention {
                    kernel_lens::ComplementRetention::ExternalArchive(proof) => {
                        return Err(HistoricalComplementError::ExternalArchiveRequired(proof));
                    }
                    kernel_lens::ComplementRetention::Forget => {
                        return Err(HistoricalComplementError::ExplicitlyForgotten {
                            source: durable.source_schema,
                            target: durable.target_schema,
                        });
                    }
                    kernel_lens::ComplementRetention::Forever
                    | kernel_lens::ComplementRetention::UntilRevision(_)
                    | kernel_lens::ComplementRetention::UntilEpoch(_) => {
                        return Err(HistoricalComplementError::LocalPayloadReleased {
                            source: durable.source_schema,
                            target: durable.target_schema,
                        });
                    }
                }
            };
            debug_assert_eq!(capsule.source_schema, durable.source_schema);
            debug_assert_eq!(capsule.target_schema, durable.target_schema);
            chain.push(durable.clone());
            cursor = durable.target_schema;
            if cursor == target {
                return Ok(chain);
            }
        }
        Err(HistoricalComplementError::PathNotFound { source, target })
    }
}

impl DurableRevisionStore {
    /// Irreversibly releases the local physical authority retained for one
    /// semantic migration boundary. The causal migration event and any
    /// migration-complement record remain intact; only `db.at(...)` style
    /// materialization through this anchor is retired.
    ///
    /// The release itself is published as a fresh checkpoint generation so
    /// single-file historical closures stop being carried only after the new
    /// root is authoritative. Unknown/already-released effects are a no-op.
    pub fn release_historical_epoch_authority(
        &mut self,
        revision: &Revision,
        effect_id: RevisionEffectId,
    ) -> Result<Option<DurableGenerationReceipt>, DurabilityError> {
        self.release_historical_epoch_authority_with_hook(revision, effect_id, &mut NoStoreFault)
    }

    /// Publishes retention release and the direct physical baseline in one generation.
    pub fn release_historical_epoch_authority_with_exact_physical189(
        &mut self,
        revision: &Revision,
        effect_id: RevisionEffectId,
        image: &crate::descriptor::DurablePhysicalCheckpointImage,
    ) -> Result<Option<DurableGenerationReceipt>, DurabilityError> {
        if !self.historical_epoch_anchors.contains_key(&effect_id) {
            return Ok(None);
        }
        image
            .validate()
            .map_err(|reason| DurabilityError::Protocol { offset: 0, reason })?;
        if image.revision != revision.id()
            || image.schema_revision != revision.semantic_context().schema.revision
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "retention release physical checkpoint revision/schema mismatch",
            });
        }
        let previous = self.physical_checkpoint.replace(image.clone());
        let result = self.release_historical_epoch_authority(revision, effect_id);
        if result.is_err() && !self.poisoned {
            self.physical_checkpoint = previous;
        }
        result
    }

    fn release_historical_epoch_authority_with_hook(
        &mut self,
        revision: &Revision,
        effect_id: RevisionEffectId,
        hook: &mut impl StoreFaultHook,
    ) -> Result<Option<DurableGenerationReceipt>, DurabilityError> {
        if revision.id() != self.durable_head {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "historical epoch release revision does not match durable WAL head",
            });
        }
        let Some(anchor) = self.historical_epoch_anchors.remove(&effect_id) else {
            return Ok(None);
        };
        let portable_history = self.portable_historical_epochs.remove(&effect_id);
        if self.backend.is_volatile() {
            return Ok(None);
        }
        let previous_realization = self.checkpoint_realization.clone();
        if let Some(realization) = self.checkpoint_realization.as_mut() {
            realization.release_historical_root(effect_id);
        }
        let result = self.rotate_checkpoint_current_specs_with_hook(revision, hook);
        if result.is_err() && !self.poisoned {
            self.historical_epoch_anchors.insert(effect_id, anchor);
            if let Some(portable_history) = portable_history {
                self.portable_historical_epochs
                    .insert(effect_id, portable_history);
            }
            self.checkpoint_realization = previous_realization;
        }
        result.map(Some)
    }

    /// Publishes one logical migration-complement step in a fresh checkpoint
    /// generation before the corresponding schema transition is committed.
    /// An interrupted later transition may leave an orphan step, but can never
    /// leave a committed migration without its required complement authority.
    pub fn stage_migration_complement(
        &mut self,
        revision: &Revision,
        complement: DurableMigrationComplement,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        self.stage_migration_complement_with_hook(revision, complement, &mut NoStoreFault)
    }

    fn stage_migration_complement_with_hook(
        &mut self,
        revision: &Revision,
        complement: DurableMigrationComplement,
        hook: &mut impl StoreFaultHook,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        complement
            .validate()
            .map_err(|reason| DurabilityError::Protocol { offset: 0, reason })?;
        if complement.source_schema != revision.semantic_revision().schema {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "migration complement source schema does not match durable head schema",
            });
        }
        let key = migration_complement_key(&complement);
        let previous_len = self.migration_complements.len();
        append_migration_complement(
            &mut self.migration_complements,
            &mut self.migration_complement_index,
            self.checkpoint.semantic_revision().schema,
            complement,
        )?;
        let appended = self.migration_complements.len() != previous_len;
        let result = self.rotate_checkpoint_current_specs_with_hook(revision, hook);
        if result.is_err() && !self.poisoned && appended {
            let removed = self.migration_complements.pop();
            debug_assert!(removed.is_some());
            self.migration_complement_index.remove(&key);
        }
        result
    }

    /// Irreversibly releases local complement payloads whose declared boundary
    /// is explicitly satisfied, then persists the tombstone-only chain in a
    /// new checkpoint generation. No-op releases do not rotate the generation.
    pub fn release_due_migration_complements(
        &mut self,
        revision: &Revision,
        epoch: u64,
    ) -> Result<Option<DurableGenerationReceipt>, DurabilityError> {
        self.release_due_migration_complements_with_hook(revision, epoch, &mut NoStoreFault)
    }

    fn release_due_migration_complements_with_hook(
        &mut self,
        revision: &Revision,
        epoch: u64,
        hook: &mut impl StoreFaultHook,
    ) -> Result<Option<DurableGenerationReceipt>, DurabilityError> {
        if revision.id() != self.durable_head {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "complement release revision does not match durable WAL head",
            });
        }
        let mut rollback = Vec::new();
        for index in 0..self.migration_complements.len() {
            let complement = &self.migration_complements[index];
            if complement.release_is_due(revision.id(), epoch) {
                rollback.push((index, complement.clone()));
                let released = self
                    .migration_complements
                    .get_mut(index)
                    .expect("live complement")
                    .release_if_due(revision.id(), epoch);
                debug_assert!(released);
            }
        }
        if rollback.is_empty() {
            return Ok(None);
        }
        let result = self.rotate_checkpoint_current_specs_with_hook(revision, hook);
        if result.is_err() && !self.poisoned {
            for (index, previous) in rollback {
                self.migration_complements.set(index, previous);
            }
        }
        result.map(Some)
    }
}

#[cfg(test)]
impl DurableRevisionStore {
    pub(super) fn test_release_historical_epoch_authority_with_hook(
        &mut self,
        revision: &Revision,
        effect_id: RevisionEffectId,
        hook: &mut impl StoreFaultHook,
    ) -> Result<Option<DurableGenerationReceipt>, DurabilityError> {
        self.release_historical_epoch_authority_with_hook(revision, effect_id, hook)
    }

    pub(super) fn test_stage_migration_complement_with_hook(
        &mut self,
        revision: &Revision,
        complement: DurableMigrationComplement,
        hook: &mut impl StoreFaultHook,
    ) -> Result<DurableGenerationReceipt, DurabilityError> {
        self.stage_migration_complement_with_hook(revision, complement, hook)
    }

    pub(super) fn test_release_due_migration_complements_with_hook(
        &mut self,
        revision: &Revision,
        epoch: u64,
        hook: &mut impl StoreFaultHook,
    ) -> Result<Option<DurableGenerationReceipt>, DurabilityError> {
        self.release_due_migration_complements_with_hook(revision, epoch, hook)
    }
}

#[cfg(test)]
mod cont695_mixed_checkpoint_model_graph_contract_tests {
    use super::*;
    use crate::domain::DurableFieldPatch;
    use kernel_model::Value;
    use kernel_types::{EntityId, SemanticId};

    #[test]
    fn cont1151_checkpoint_container_presence_pair_oracle() {
        use crate::domain::{DurableCarrierPatch, DurableKeepsAlivePatch, DurableModelDelta};
        let carrier = SemanticId::new(1151);
        let parent = EntityId::new(1151);
        let members = [
            EntityId::new(1152),
            EntityId::new(1153),
            EntityId::new(1154),
        ];
        let mut states = vec![None];
        for mask in 0..8 {
            states.push(Some(
                members
                    .iter()
                    .enumerate()
                    .filter_map(|(i, member)| ((mask & (1 << i)) != 0).then_some(*member))
                    .collect::<Vec<_>>(),
            ));
        }
        let mut checked = 0;
        for before_present in [false, true] {
            for after_present in [false, true] {
                for inserted_mask in 0..8 {
                    for removed_mask in 0..8 {
                        let selected = |mask| {
                            members
                                .iter()
                                .enumerate()
                                .filter_map(|(i, member)| {
                                    ((mask & (1 << i)) != 0).then_some(*member)
                                })
                                .collect::<Vec<_>>()
                        };
                        let inserted = selected(inserted_mask);
                        let removed = selected(removed_mask);
                        let expected = states.iter().any(|before| {
                            states.iter().any(|after| {
                                if before.is_some() != before_present
                                    || after.is_some() != after_present
                                    || before == after
                                {
                                    return false;
                                }
                                let b = before.as_deref().unwrap_or(&[]);
                                let a = after.as_deref().unwrap_or(&[]);
                                a.iter()
                                    .filter(|m| !b.contains(m))
                                    .copied()
                                    .eq(inserted.iter().copied())
                                    && b.iter()
                                        .filter(|m| !a.contains(m))
                                        .copied()
                                        .eq(removed.iter().copied())
                            })
                        });
                        let forward =
                            DurableModelDelta::from_parts(crate::DurableModelDeltaFields {
                                carriers: vec![DurableCarrierPatch {
                                    carrier,
                                    target_present: after_present,
                                    inserted: (inserted.clone()).into(),
                                    removed: (removed.clone()).into(),
                                }],
                                ..Default::default()
                            });
                        let reverse =
                            DurableModelDelta::from_parts(crate::DurableModelDeltaFields {
                                carriers: vec![DurableCarrierPatch {
                                    carrier,
                                    target_present: before_present,
                                    inserted: (removed.clone()).into(),
                                    removed: (inserted.clone()).into(),
                                }],
                                ..Default::default()
                            });
                        assert_eq!(
                            certifies_exact_model_graph_complement695(&forward, &reverse),
                            expected
                        );
                        let forward =
                            DurableModelDelta::from_parts(crate::DurableModelDeltaFields {
                                lifecycle_keeps_alive: vec![DurableKeepsAlivePatch {
                                    parent,
                                    target_present: after_present,
                                    inserted: inserted.clone(),
                                    removed: removed.clone(),
                                }],
                                ..Default::default()
                            });
                        let reverse =
                            DurableModelDelta::from_parts(crate::DurableModelDeltaFields {
                                lifecycle_keeps_alive: vec![DurableKeepsAlivePatch {
                                    parent,
                                    target_present: before_present,
                                    inserted: removed,
                                    removed: inserted,
                                }],
                                ..Default::default()
                            });
                        assert_eq!(
                            certifies_exact_model_graph_complement695(&forward, &reverse),
                            expected
                        );
                        checked += 2;
                    }
                }
            }
        }
        assert_eq!(checked, 512);
        println!("CONT1151_CONTAINER_PAIR_ORACLE {checked} PASS");
    }

    #[test]
    fn cont695_mixed_checkpoint_requires_exact_graph_and_field_complement() {
        let key = (SemanticId::new(6941), EntityId::new(6942));
        let forward =
            crate::domain::DurableModelDelta::from_parts(crate::DurableModelDeltaFields {
                fields: vec![DurableFieldPatch {
                    field: key.0,
                    owner: key.1,
                    value: Some(Value::I64(2)),
                }],
                ..Default::default()
            });
        let reverse =
            crate::domain::DurableModelDelta::from_parts(crate::DurableModelDeltaFields {
                fields: vec![DurableFieldPatch {
                    field: key.0,
                    owner: key.1,
                    value: Some(Value::I64(1)),
                }],
                ..Default::default()
            });
        assert!(certifies_exact_model_graph_complement695(
            &forward, &reverse
        ));
        let mut missing = reverse.clone();
        missing.fields.clear();
        assert!(!certifies_exact_model_graph_complement695(
            &forward, &missing
        ));
        let mut identical = reverse.clone();
        identical.fields[0].value = Some(Value::I64(2));
        assert!(!certifies_exact_model_graph_complement695(
            &forward, &identical
        ));
        let mut wrong_owner = reverse.clone();
        wrong_owner.fields[0].owner = EntityId::new(6943);
        assert!(!certifies_exact_model_graph_complement695(
            &forward,
            &wrong_owner
        ));
        let mut lifecycle = forward.clone();
        lifecycle
            .lifecycle_entities_inserted
            .push(EntityId::new(6943));
        assert!(!certifies_exact_model_graph_complement695(
            &lifecycle, &reverse
        ));
        let mut ownership = forward.clone();
        ownership
            .lifecycle_keeps_alive
            .push(crate::domain::DurableKeepsAlivePatch {
                parent: key.1,
                target_present: true,
                inserted: vec![EntityId::new(6943)],
                removed: Vec::new(),
            });
        assert!(!certifies_exact_model_graph_complement695(
            &ownership, &reverse
        ));
        let child = EntityId::new(6944);
        let mut graph_forward = forward.clone();
        graph_forward.lifecycle_entities_inserted.push(child);
        graph_forward
            .lifecycle_keeps_alive
            .push(crate::domain::DurableKeepsAlivePatch {
                parent: key.1,
                target_present: true,
                inserted: vec![child],
                removed: Vec::new(),
            });
        let mut graph_reverse = reverse.clone();
        graph_reverse.lifecycle_entities_removed.push(child);
        graph_reverse
            .lifecycle_keeps_alive
            .push(crate::domain::DurableKeepsAlivePatch {
                parent: key.1,
                target_present: false,
                inserted: Vec::new(),
                removed: vec![child],
            });
        assert!(certifies_exact_model_graph_complement695(
            &graph_forward,
            &graph_reverse
        ));
        let mut missing_edge = graph_reverse.clone();
        missing_edge.lifecycle_keeps_alive.clear();
        assert!(!certifies_exact_model_graph_complement695(
            &graph_forward,
            &missing_edge
        ));
        let mut cross_parent = graph_reverse.clone();
        cross_parent.lifecycle_keeps_alive[0].parent = child;
        assert!(!certifies_exact_model_graph_complement695(
            &graph_forward,
            &cross_parent
        ));
        let mut duplicate = forward.clone();
        let prior = duplicate.fields[0].clone();
        duplicate.fields.push(prior);
        assert!(!certifies_exact_model_graph_complement695(
            &duplicate, &reverse
        ));
    }
}

#[cfg(test)]
mod native_mixed_checkpoint_guard864_tests {
    use super::allows_source_mixed_checkpoint_guard864;
    use crate::{native_finite_ordinary_guard851, native_source_issued_finite_model_guard673};
    use kernel_types::{ClientTransactionId, RevisionId};

    #[test]
    fn cont864_exact_mixed_publisher_guard_is_required_and_legacy_unguarded_remains_accepted() {
        let transaction = ClientTransactionId::new(864_001);
        let source = RevisionId::new(864_010);
        let target = RevisionId::new(864_011);
        let exact = native_source_issued_finite_model_guard673(transaction, source, target);
        assert!(allows_source_mixed_checkpoint_guard864(
            None,
            transaction,
            source,
            target
        ));
        assert!(allows_source_mixed_checkpoint_guard864(
            Some(exact),
            transaction,
            source,
            target
        ));
        assert!(!allows_source_mixed_checkpoint_guard864(
            Some(exact),
            ClientTransactionId::new(864_002),
            source,
            target,
        ));
        assert!(!allows_source_mixed_checkpoint_guard864(
            Some(exact),
            transaction,
            target,
            source,
        ));
        assert!(!allows_source_mixed_checkpoint_guard864(
            Some(native_finite_ordinary_guard851(source, target)),
            transaction,
            source,
            target,
        ));
    }
}

impl super::portable_history::HistoricalCausalRead1319<'_> {
    fn certify_historical_operator_classes721(
        &self,
        allow_archived_relation_rewrites: bool,
        row_local_materials: &BTreeMap<RevisionEffectId, super::recovery::HistoricalEpochMaterial>,
        field_permutations: &BTreeSet<RevisionEffectId>,
    ) -> Result<(), DurabilityError> {
        let records = self
            .revision_transition_records_back_to(self.causal_coverage_root, self.durable_head)?
            .ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "historical checkpoint lacks a complete primary causal chain",
            })?;
        // A guarded group effect may cross a checkpoint only when its
        // original receipt is present in the certified native archive before
        // a migration cut. The runtime independently replays the original
        // private predecessor, guards, exact B1 and model/lifecycle receipts.
        // Never infer source authority from the marker or retry ledger alone.
        let mut archived_guarded = BTreeSet::new();
        for (migration_id, material) in row_local_materials {
            let Some(migration) = records.iter().find(|r| r.id == *migration_id) else {
                continue;
            };
            let candidates = records
                .iter()
                .filter(|r| {
                    r.source_revision >= material.checkpoint().id()
                        && r.target_revision <= migration.source_revision
                        && r.atomic_group1213.is_some()
                        && r.validate_identity().is_ok()
                        && matches!(
                            &r.intent,
                            crate::domain::DurableTransactionIntent::RelationData { .. }
                                | crate::domain::DurableTransactionIntent::MixedRevision { .. }
                        )
                        && r.intent.client_guard_digest().is_some_and(
                            crate::ClientIntentGuardDigest::is_atomic_group_guarded1219,
                        )
                        && r.intent.relational_causal_observations().iter().all(|o| {
                            o.observed_revision >= material.checkpoint().id()
                                && o.observed_revision <= r.source_revision
                                && o.source_transition_epoch.is_some()
                        })
                })
                .collect::<Vec<_>>();
            if candidates.is_empty() {
                continue;
            }
            let evidence =
                material.certified_native_replay_evidence789(migration.source_revision)?;
            for record in candidates {
                if crate::PublishedNativeReplayEvidence557::receipt(
                    &evidence,
                    record.target_revision,
                )
                .is_some_and(|receipt| receipt.as_ref() == record.as_ref())
                {
                    archived_guarded.insert(record.id);
                }
            }
        }
        let migration_count = records
            .iter()
            .filter(|record| {
                matches!(
                    record.intent,
                    crate::domain::DurableTransactionIntent::SchemaMigration { .. }
                )
            })
            .count();
        if migration_count != self.historical_epoch_anchors.len()
            || records.iter().any(|record| {
                if record.validate_identity().is_err() {
                    return true;
                }
                match &record.intent {
                    crate::domain::DurableTransactionIntent::SchemaMigration { program, .. } => {
                        (!program.field_rewrites().is_empty()
                            && !field_permutations.contains(&record.id)
                            && !records.iter().any(|inverse| {
                                let crate::domain::DurableTransactionIntent::MixedRevision {
                                    client_guard_digest: Some(guard), ..
                                } = &inverse.intent else { return false; };
                                (inverse.source_revision == record.target_revision
                                    && allows_native_epoch_mixed_checkpoint865(
                                        row_local_materials.get(&record.id),
                                        inverse, &records, *guard,
                                    )) || allows_group_identity_epoch_checkpoint1224(record, inverse, &records, *guard)
                            }))
                            || program.relation_rewrites().iter().any(|rewrite|
                                !allow_archived_relation_rewrites || !matches!(rewrite,
                                    kernel_transport::MigrationRelationRewrite::Rows(_)
                                        | kernel_transport::MigrationRelationRewrite::Query(_)))
                            || !self.historical_epoch_anchors.contains_key(&record.id)
                    }
                    crate::domain::DurableTransactionIntent::RelationData {
                        causal_observations,
                        causal_observation_groups,
                        relational_causal_observations,
                        client_guard_digest,
                        ..
                    } => {
                        client_guard_digest.is_some_and(|guard| guard !=
                            crate::native_finite_ordinary_guard851(
                                record.source_revision, record.target_revision,
                            ) && !crate::domain::is_native_local_epoch_guard1042(guard, record.source_revision)
                                && !crate::domain::is_native_hosted_epoch_guard1042(guard)
                                && !crate::domain::is_native_unguarded_plan_guard1050(guard, record.source_revision)
                                && !allows_retained_historical_inverse1041(record, &records, guard)
                                && !archived_guarded.contains(&record.id))
                            || ((!causal_observations.is_empty() || !causal_observation_groups.is_empty())
                                && !archived_guarded.contains(&record.id))
                            || relational_causal_observations.iter().any(|observation| {
                                observation.source_transition_epoch.is_none()
                            })
                            || !matches!(&record.change,
                                crate::domain::DurableRevisionChange::RelationData {
                                    carrier_effect: Some(effect), ..
                                } if effect.source_revision() == record.source_revision
                                    && effect.target_revision() == record.target_revision
)
                    }
                    crate::domain::DurableTransactionIntent::MixedRevision {
                        model_delta: intent_model_delta,
                        client_guard_digest,
                        causal_observations,
                        causal_observation_groups,
                        relational_causal_observations,
                        ..
                    } => {
                        !(allows_source_mixed_checkpoint_guard864(
                            *client_guard_digest, record.transaction_id,
                            record.source_revision, record.target_revision,
                        ) || client_guard_digest.is_some_and(|guard|
                            allows_native_epoch_mixed_checkpoint865(
                                records.iter().find(|prior| prior.target_revision
                                    == record.source_revision).and_then(|migration|
                                    row_local_materials.get(&migration.id)),
                                record, &records, guard)
                            || allows_retained_historical_inverse1041(record, &records, guard)
                        ) || archived_guarded.contains(&record.id))
                            || ((!causal_observations.is_empty() || !causal_observation_groups.is_empty())
                                && !archived_guarded.contains(&record.id))
                            || relational_causal_observations.iter().any(|observation| {
                                observation.source_transition_epoch.is_none()
                            })
                            || !matches!(&record.change,
                                crate::domain::DurableRevisionChange::MixedRevision {
                                    model_delta,
                                    model_complement: Some(complement),
                                    carrier_effect, relation_mutations, ..
                                } if model_delta == intent_model_delta
                                    && certifies_exact_model_graph_complement695(model_delta, complement)
                                    && carrier_effect.as_ref().map_or_else(|| relation_mutations.is_empty(), |effect|
                                        effect.source_revision() == record.source_revision
                                            && effect.target_revision() == record.target_revision)
                            )
                    }
                    _ => true,
                }
            })
        {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "historical checkpoint requires exact occurrence Γ beyond migration-only history",
            });
        }
        Ok(())
    }

    pub(super) fn certify_native_historical_operators1452(
        &self,
        original: &BTreeMap<RevisionEffectId, Vec<u8>>,
    ) -> Result<(), DurabilityError> {
        let records = self
            .revision_transition_records_back_to(self.causal_coverage_root, self.durable_head)?
            .ok_or(DurabilityError::Protocol {
                offset: 0,
                reason: "historical RowLocal cut has no complete causal ledger",
            })?;
        let rows = records
            .iter()
            .filter(|record| match &record.intent {
                crate::domain::DurableTransactionIntent::SchemaMigration { program, .. } => {
                    program.relation_rewrites().iter().any(|rewrite| {
                        matches!(rewrite, kernel_transport::MigrationRelationRewrite::Rows(_))
                    })
                }
                _ => false,
            })
            .collect::<Vec<_>>();
        let queries = records
            .iter()
            .filter(|record| match &record.intent {
                crate::domain::DurableTransactionIntent::SchemaMigration { program, .. } => {
                    program.relation_rewrites().iter().any(|rewrite| {
                        matches!(
                            rewrite,
                            kernel_transport::MigrationRelationRewrite::Query(_)
                        )
                    })
                }
                _ => false,
            })
            .collect::<Vec<_>>();
        if !queries.is_empty() {
            let certified = self.certify_query_checked_archive1452(original)?;
            if certified != queries.len() {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "historical Query source count differs from archive",
                });
            }
        }
        if !rows.is_empty() {
            let certified = self.certify_row_local_checked_archive1452(original)?;
            if certified != rows.len() {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "historical RowLocal source count differs from archive",
                });
            }
        }
        let mut row_local_materials = BTreeMap::new();
        if !rows.is_empty() || !queries.is_empty() {
            for record in rows.iter().chain(queries.iter()) {
                if row_local_materials.contains_key(&record.id) {
                    continue;
                }
                let material = self.certified_checked_epoch_material1452(original, record.id)?;
                let baseline =
                    material
                        .exact_physical_checkpoint721()
                        .ok_or(DurabilityError::Protocol {
                            offset: 0,
                            reason: "RowLocal checkpoint lacks archived native Physical baseline",
                        })?;
                if baseline.revision != material.checkpoint().id()
                    || baseline.schema_revision
                        != material.checkpoint().semantic_context().schema.revision
                    || material
                        .recovery_scan()
                        .committed_prefix_through721(record.source_revision)
                        .is_none()
                {
                    return Err(DurabilityError::Protocol {
                        offset: 0,
                        reason: "RowLocal historical source has no exact physical WAL prefix",
                    });
                }
                row_local_materials.insert(record.id, material);
            }
        }
        let mut field_permutations = BTreeSet::new();
        for record in &records {
            if matches!(&record.intent, crate::domain::DurableTransactionIntent::SchemaMigration { program, .. }
                if !program.field_rewrites().is_empty() && program.relation_rewrites().is_empty())
            {
                let material = self.certified_checked_epoch_material1452(original, record.id)?;
                if material.archived_field_permutation1225(record).is_some() {
                    field_permutations.insert(record.id);
                }
            }
        }
        self.certify_historical_operator_classes721(
            !rows.is_empty() || !queries.is_empty(),
            &row_local_materials,
            &field_permutations,
        )
    }
}
