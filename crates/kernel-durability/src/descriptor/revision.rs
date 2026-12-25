use kernel_change::RevisionEffectId;
use kernel_types::{ClientTransactionId, RevisionId, SemanticRevision};

use crate::checkpoint;
use crate::domain::{
    DurableCascadeOrigin, DurableMigrationComplement, DurableModelDelta, DurableRelationMutation,
    DurableRelationResolution, DurableRelationRewriteIntent, DurableRevisionChange,
    DurableTransactionIntent, IdempotencyEpoch,
};
use crate::runtime::{CodecError, DurabilityError};

use super::artifacts::DurableMaterializationSpec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DurablePhysicalRelationImage {
    pub relation: kernel_types::SemanticId,
    /// Semantic B1 high-water mark, issued by the occurrence owner (not physical slots).
    pub next_occurrence_slot: u64,
    pub bytes: super::PhysicalImageBytes1032,
}

impl DurablePhysicalRelationImage {
    pub fn update_commitment1048(&self, hash: &mut sha2::Sha256) {
        use sha2::Digest;
        hash.update(self.relation.raw().to_le_bytes());
        hash.update(self.next_occurrence_slot.to_le_bytes());
        hash.update((self.bytes.len() as u64).to_le_bytes());
        self.bytes.update_hash(hash);
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DurablePhysicalCheckpointImage {
    pub revision: RevisionId,
    pub schema_revision: kernel_types::SchemaRevisionId,
    pub relations: Vec<DurablePhysicalRelationImage>,
}

impl DurablePhysicalCheckpointImage {
    pub fn validate(&self) -> Result<(), &'static str> {
        let mut last = None;
        for relation in &self.relations {
            if relation.bytes.is_empty() || last.is_some_and(|id| id >= relation.relation) {
                return Err("invalid checkpoint physical relation order or empty bytes");
            }
            last = Some(relation.relation);
        }
        Ok(())
    }
}

/// One persisted, source-bound transition certificate carried by the canonical
/// PREPARE record, not a second WAL or a retained relation-row image.
/// The P08 digest commits to stable handles, in issuer order; physical digests
/// bind the same source/target leaves that publication admits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DurableRelationProof438 {
    pub relation: kernel_types::SemanticId,
    pub source_page_digest: [u8; 32],
    pub target_page_digest: [u8; 32],
    pub p08_handle_digest: [u8; 32],
    pub removed_count: u32,
    pub inserted_count: u32,
}

/// Source-issued B1 ownership transition; independently reissued on WAL replay.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DurableOwnershipProof439 {
    pub affected_targets: u32,
    pub orphan_deletions: u32,
    pub digest: [u8; 32],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DurableLifecycleProof441 {
    pub touched_entities: u32,
    pub removed_entities: u32,
    pub digest: [u8; 32],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DurableTransitionReceipt438 {
    pub cascade_origin453: Option<DurableCascadeOrigin>,
    pub lifecycle_proof441: Option<DurableLifecycleProof441>,
    pub ownership_proof439: Option<DurableOwnershipProof439>,
    pub relations: Vec<DurableRelationProof438>,
    pub field_patches: u32,
    pub lifecycle_changes: u32,
    pub ownership_changes: u32,
    pub causal_observations: u32,
    pub relational_causal_observations: u32,
}

impl DurableTransitionReceipt438 {
    /// The receipt is not an authority independent of canonical WAL intent.
    /// Reject corrupted or forged metadata before exposing a recovered effect.
    pub fn validate_intent(&self, intent: &DurableTransactionIntent) -> Result<(), &'static str> {
        if let Some(origin) = &self.cascade_origin453 {
            origin.validate_shape()?;
            if self.lifecycle_proof441.is_none() || self.ownership_proof439.is_none() {
                return Err(
                    "cascade provenance requires the existing lifecycle and ownership proofs",
                );
            }
        }
        let (mutations, model, guards, relational) = match intent {
            DurableTransactionIntent::RelationData {
                relation_mutations,
                causal_observations,
                relational_causal_observations,
                ..
            } => (
                relation_mutations.as_slice(),
                None,
                causal_observations.len(),
                relational_causal_observations.len(),
            ),
            DurableTransactionIntent::MixedRevision {
                relation_mutations,
                model_delta,
                causal_observations,
                relational_causal_observations,
                ..
            } => (
                relation_mutations.as_slice(),
                Some(model_delta),
                causal_observations.len(),
                relational_causal_observations.len(),
            ),
            _ => return Err("transition receipt requires a relation or mixed intent"),
        };
        if (self.cascade_origin453.is_none() && self.relations.len() > mutations.len())
            || usize::try_from(self.causal_observations).ok() != Some(guards)
            || usize::try_from(self.relational_causal_observations).ok() != Some(relational)
        {
            return Err("transition receipt counts differ from canonical intent");
        }
        let (field_count, lifecycle_count, ownership_count) = model.map_or((0, 0, 0), |m| {
            (
                m.fields.len(),
                m.lifecycle_entities_inserted.len()
                    + m.lifecycle_entities_removed.len()
                    + m.lifecycle_roots_inserted.len()
                    + m.lifecycle_roots_removed.len(),
                m.lifecycle_keeps_alive.len(),
            )
        });
        if self.cascade_origin453.is_none()
            && (usize::try_from(self.field_patches).ok() != Some(field_count)
                || usize::try_from(self.lifecycle_changes).ok() != Some(lifecycle_count)
                || usize::try_from(self.ownership_changes).ok() != Some(ownership_count))
        {
            return Err("transition receipt nonrelation counts differ from intent");
        }
        if self.ownership_proof439.as_ref().is_some_and(|proof| {
            proof.orphan_deletions > proof.affected_targets || proof.digest == [0u8; 32]
        }) {
            return Err("invalid source-issued ownership certificate");
        }
        if self.lifecycle_proof441.as_ref().is_some_and(|proof| {
            proof.removed_entities > proof.touched_entities || proof.digest == [0u8; 32]
        }) || (self.lifecycle_proof441.is_some() && self.ownership_proof439.is_none())
        {
            return Err("invalid source-issued lifecycle certificate");
        }
        let mut previous = None;
        for proof in &self.relations {
            let mutation = mutations.iter().find(|m| m.relation == proof.relation);
            if previous.is_some_and(|id| id >= proof.relation)
                || (self.cascade_origin453.is_none() && mutation.is_none())
                || (self.cascade_origin453.is_none()
                    && mutation.is_some_and(|mutation| {
                        usize::try_from(proof.removed_count)
                            .ok()
                            .is_none_or(|n| n > mutation.removed.len())
                            || usize::try_from(proof.inserted_count)
                                .ok()
                                .is_none_or(|n| n > mutation.inserted.len())
                    }))
                || (proof.inserted_count == 0 && proof.removed_count == 0)
            {
                return Err("transition receipt relation counts differ from intent");
            }
            previous = Some(proof.relation);
        }
        Ok(())
    }

    /// For a source-issued cascade the receipt accounts for the normalized
    /// effect, while the canonical intent describes only the client's subset.
    /// Count directly over the single Carrier domain, never materialize rows.
    pub fn validate_realized_cascade454(
        &self,
        effect: &DurableRevisionChange,
    ) -> Result<(), &'static str> {
        if self.cascade_origin453.is_none() {
            return Ok(());
        }
        let DurableRevisionChange::MixedRevision {
            relation_mutations,
            model_delta,
            carrier_effect,
            ..
        } = effect
        else {
            return Err("cascade receipt requires a mixed realized effect");
        };
        let mut counts =
            std::collections::BTreeMap::<kernel_types::SemanticId, (usize, usize)>::new();
        if let Some(carrier) = carrier_effect {
            if !relation_mutations.is_empty() {
                return Err("cascade effect retains two relation payloads");
            }
            for mutation in carrier.mutations() {
                let kernel_model::CarrierOwner::Relation(relation) = mutation.owner() else {
                    return Err("cascade effect contains an unbound Carrier");
                };
                let entry = counts.entry(relation).or_default();
                match mutation {
                    kernel_semantics::CarrierMutation::Create { .. } => entry.1 += 1,
                    kernel_semantics::CarrierMutation::Delete { .. } => entry.0 += 1,
                    kernel_semantics::CarrierMutation::Update { .. } => {
                        entry.0 += 1;
                        entry.1 += 1;
                    }
                }
            }
        } else {
            for mutation in relation_mutations {
                if counts
                    .insert(
                        mutation.relation,
                        (mutation.removed.len(), mutation.inserted.len()),
                    )
                    .is_some()
                {
                    return Err("cascade realized effect has duplicate relations");
                }
            }
        }
        if counts.len() != self.relations.len() {
            return Err("cascade relation proofs do not cover the realized effect");
        }
        for proof in &self.relations {
            if counts.get(&proof.relation).copied()
                != Some((proof.removed_count as usize, proof.inserted_count as usize))
            {
                return Err("cascade relation proof cardinality differs from Carrier effect");
            }
        }
        let lifecycle_count = model_delta.lifecycle_entities_inserted.len()
            + model_delta.lifecycle_entities_removed.len()
            + model_delta.lifecycle_roots_inserted.len()
            + model_delta.lifecycle_roots_removed.len();
        if usize::try_from(self.field_patches).ok() != Some(model_delta.fields.len())
            || usize::try_from(self.lifecycle_changes).ok() != Some(lifecycle_count)
            || usize::try_from(self.ownership_changes).ok()
                != Some(model_delta.lifecycle_keeps_alive.len())
        {
            return Err("cascade receipt does not account for normalized model effect");
        }
        Ok(())
    }
}

/// Exact source-ordered old raw occurrences reissued by a verified RowLocal migration.
/// The target retains the admitted numerical handle; the original
/// handle is retained even when old slots are sparse or a transform loses bits.
/// This witness is carried by the existing atomic WAL PREPARE, not a catalog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DurableRowLocalPreimage718 {
    pub source_revision: RevisionId,
    pub target_revision: RevisionId,
    pub source_relation: kernel_types::SemanticId,
    pub target_relation: kernel_types::SemanticId,
    /// None decodes the original CONT718 WAL mode. A source-native CONT719
    /// issuer authenticates the full semantic B1 allocation frontier.
    pub source_next_occurrence_slot719: Option<u64>,
    pub old_occurrences: super::RowLocalPreimages1095,
}

/// Native RowLocal archive roster: no second per-owner vector in live
/// PREPARE verification, and empty migrations pay no allocation.
#[derive(Debug, Clone, Default)]
pub struct DurableRowLocalRoster1601(Option<std::sync::Arc<Vec<DurableRowLocalPreimage718>>>);
impl PartialEq for DurableRowLocalRoster1601 {
    fn eq(&self, other: &Self) -> bool {
        self.0
            .as_ref()
            .zip(other.0.as_ref())
            .is_some_and(|(a, b)| std::sync::Arc::ptr_eq(a, b))
            || self.as_slice() == other.as_slice()
    }
}
impl Eq for DurableRowLocalRoster1601 {}
impl From<Vec<DurableRowLocalPreimage718>> for DurableRowLocalRoster1601 {
    fn from(value: Vec<DurableRowLocalPreimage718>) -> Self {
        Self((!value.is_empty()).then(|| std::sync::Arc::new(value)))
    }
}
impl DurableRowLocalRoster1601 {
    pub fn as_slice(&self) -> &[DurableRowLocalPreimage718] {
        self.0.as_ref().map_or(&[], |items| items.as_slice())
    }
    #[cfg(test)]
    pub(crate) fn edit1601(&mut self) -> &mut Vec<DurableRowLocalPreimage718> {
        std::sync::Arc::make_mut(self.0.get_or_insert_with(Default::default))
    }
    #[cfg(test)]
    pub(crate) fn shares_nonempty1601(&self, other: &Self) -> bool {
        self.0
            .as_ref()
            .zip(other.0.as_ref())
            .is_some_and(|(a, b)| std::sync::Arc::ptr_eq(a, b))
    }
}
impl std::ops::Deref for DurableRowLocalRoster1601 {
    type Target = [DurableRowLocalPreimage718];
    fn deref(&self) -> &Self::Target {
        self.as_slice()
    }
}
impl<'a> IntoIterator for &'a DurableRowLocalRoster1601 {
    type IntoIter = std::slice::Iter<'a, DurableRowLocalPreimage718>;
    type Item = &'a DurableRowLocalPreimage718;
    fn into_iter(self) -> Self::IntoIter {
        self.as_slice().iter()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DurablePhysicalTransitionImage {
    pub incremental: bool,
    pub source_revision: RevisionId,
    pub target_revision: RevisionId,
    pub target_schema_revision: kernel_types::SchemaRevisionId,
    pub relations: std::sync::Arc<Vec<DurablePhysicalRelationImage>>,
    pub transition_receipt438: Option<DurableTransitionReceipt438>,
    /// Positive source-issued finite Carrier issuer certificate in PREPARE.
    /// Old on-disk modes remain historically interpreted, not auto-upgraded.
    pub source_issued_finite656: bool,
    /// Source-native Query issuer marker. Also marks a joint Query/RowLocal
    /// issuer when a complete RowLocal W/H accompanies the Query target image.
    /// It binds both to the same pinned Physical/B1 and atomic PREPARE.
    pub source_issued_query722: bool,
    pub original_target_physical_digest819: Option<[u8; 32]>,
    pub row_local_preimages718: DurableRowLocalRoster1601,
}

impl DurablePhysicalTransitionImage {
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.original_target_physical_digest819.is_some()
            && (!self.incremental
                || !self.relations.is_empty()
                || self.transition_receipt438.is_some()
                || self.source_issued_finite656
                || self.source_issued_query722
                || !self.row_local_preimages718.is_empty())
        {
            return Err("original Physical-root commitment requires a plain incremental image");
        }
        if self.source_revision == self.target_revision {
            return Err("physical transition cannot have identical source and target");
        }
        let mut last = None;
        for relation in self.relations.iter() {
            if relation.bytes.is_empty() || last.is_some_and(|id| id >= relation.relation) {
                return Err("invalid physical relation image order or empty bytes");
            }
            last = Some(relation.relation);
        }
        if self.source_issued_query722
            && (self.incremental
                || self.source_issued_finite656
                || self.transition_receipt438.is_some()
                || self
                    .row_local_preimages718
                    .iter()
                    .any(|w| w.source_next_occurrence_slot719.is_none()))
        {
            return Err("Query source issuer requires a standalone full migration image");
        }
        let mut last_target = None;
        let first_frontier_mode = self
            .row_local_preimages718
            .first()
            .map(|witness| witness.source_next_occurrence_slot719.is_some());
        for witness in &self.row_local_preimages718 {
            if self.incremental
                || self.source_issued_finite656
                || witness.source_revision != self.source_revision
                || witness.target_revision != self.target_revision
                || last_target.is_some_and(|id| id >= witness.target_relation)
                || first_frontier_mode != Some(witness.source_next_occurrence_slot719.is_some())
            {
                return Err("invalid RowLocal preimage revision, transition or target order");
            }
            if witness.old_occurrences.max_slot1096().is_some_and(|slot| {
                witness
                    .source_next_occurrence_slot719
                    .is_some_and(|frontier| {
                        u64::try_from(slot).map_or(true, |slot| slot >= frontier)
                    })
            }) {
                return Err("RowLocal old handle lies beyond source allocation frontier");
            }
            last_target = Some(witness.target_relation);
        }
        Ok(())
    }
}

/// Identity of a quorum-published remote effect attached to the **same**
/// canonical linear PREPARE/COMMIT. This is provenance, not a second relation
/// payload or an independently committed `applied` flag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DurableRemoteAdoption566 {
    pub remote_effect: RevisionEffectId,
    pub branch: crate::replication::ReplicationBranchId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DurableRevisionDescriptor {
    pub(crate) atomic_group1213: Option<crate::DurableAtomicGroup1213>,
    pub idempotency_epoch: IdempotencyEpoch,
    pub revision_effect_id: Option<RevisionEffectId>,
    pub transaction_id: ClientTransactionId,
    pub source_revision: RevisionId,
    pub target_revision: RevisionId,
    pub intent: DurableTransactionIntent,
    pub change: DurableRevisionChange,
    pub physical_transition: Option<DurablePhysicalTransitionImage>,
    /// Bound inside the WAL PREPARE, so COMMIT and recovery have one decision.
    pub remote_adoption566: Option<DurableRemoteAdoption566>,
}

impl DurableRevisionDescriptor {
    pub fn atomic_group1213(&self) -> Option<crate::DurableAtomicGroup1213> {
        self.atomic_group1213
    }

    pub(crate) fn is_native_reprepare1153(&self) -> bool {
        self.atomic_group1213.is_none()
            && self.remote_adoption566.is_none()
            && matches!(
                &self.change,
                DurableRevisionChange::RelationData {
                    carrier_effect: Some(_),
                    ..
                } | DurableRevisionChange::MixedRevision {
                    carrier_effect: Some(_),
                    ..
                }
            )
            && matches!(
                &self.intent,
                DurableTransactionIntent::RelationData { .. }
                    | DurableTransactionIntent::MixedRevision { .. }
            )
            && self.physical_transition.as_ref().is_some_and(|image| {
                image.incremental
                    && image.relations.is_empty()
                    && !image.source_issued_query722
                    && image.row_local_preimages718.is_empty()
            })
    }

    pub(crate) fn same_native_reprepare1153(&self, original: &Self) -> bool {
        self.is_native_reprepare1153()
            && self.idempotency_epoch == original.idempotency_epoch
            && self.transaction_id == original.transaction_id
            && self.source_revision == original.source_revision
            && self.target_revision == original.target_revision
            && self.intent == original.intent
            && self.change == original.change
            && self.physical_transition == original.physical_transition
            && self.remote_adoption566 == original.remote_adoption566
    }

    /// One cold logical replay contract for source-native nonlinear Query.
    /// Raw Query values are evaluated independently by transport. The native
    /// image contributes authenticated order/identity only, never row values.
    pub fn replay_schema_migration1106(
        &self,
        source: &kernel_revision::Revision,
        transport: &kernel_transport::SchemaMigrationTransport,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<kernel_revision::Revision, kernel_transport::TransportError> {
        let invalid = kernel_transport::TransportError::SourceRevisionMismatch;
        if self.source_revision != source.id() {
            return Err(invalid);
        }
        let mut placements = std::collections::BTreeMap::new();
        if let Some(image) = self
            .physical_transition
            .as_ref()
            .filter(|image| !image.incremental)
        {
            for def in transport.target().schema.relations() {
                if !matches!(
                    transport.relation_slice(def.id),
                    Some(kernel_transport::MigrationRelationSlice::Query { .. })
                ) || transport.bag_occurrence_query1104(def.id).is_some()
                {
                    continue;
                }
                let Some(relation) = image.relations.iter().find(|r| r.relation == def.id) else {
                    continue;
                };
                if relation.bytes.native_frames().is_none() {
                    continue;
                }
                let frontier =
                    usize::try_from(relation.next_occurrence_slot).map_err(|_| invalid.clone())?;
                let handles = relation
                    .bytes
                    .private_query_placement1106(frontier)
                    .map_err(|_| invalid.clone())?;
                placements.insert(def.id, handles);
            }
        }
        transport.transport_revision_with_query_placement1106(
            source,
            self.target_revision,
            registry,
            &placements,
        )
    }

    /// Sets the original PREPARE/commit retention identity before WAL issuance.
    /// No detached checkpoint can subsequently override this original intent.
    #[must_use]
    pub fn with_relation_retention805(
        mut self,
        retention: crate::RelationDataRetention805,
    ) -> Self {
        self.intent = self.intent.with_relation_retention805(retention);
        self
    }

    pub fn relation_data(
        transaction_id: ClientTransactionId,
        source_revision: RevisionId,
        target: &impl kernel_revision::RevisionSemanticAuthority,
        semantic_revision: SemanticRevision,
        relation_mutations: Vec<DurableRelationMutation>,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, CodecError> {
        Self::relation_data_with_carrier_authority(
            transaction_id,
            source_revision,
            target,
            semantic_revision,
            relation_mutations,
            None,
            registry,
        )
    }

    /// Encodes the unique row intent once and retains the exact realized Carrier
    /// authority separately. A Carrier-backed change has no second owned row
    /// representation: its current WAL format already encodes only that authority.
    pub fn relation_data_with_carrier_authority(
        transaction_id: ClientTransactionId,
        source_revision: RevisionId,
        target: &impl kernel_revision::RevisionSemanticAuthority,
        semantic_revision: SemanticRevision,
        relation_mutations: Vec<DurableRelationMutation>,
        carrier_effect: Option<kernel_semantics::CarrierCommitEffect>,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, CodecError> {
        let change_mutations = if carrier_effect.is_some() {
            Vec::new()
        } else {
            relation_mutations.clone()
        };
        Ok(Self {
            idempotency_epoch: IdempotencyEpoch::ZERO,
            revision_effect_id: None,
            transaction_id,
            source_revision,
            target_revision: target.id(),
            intent: DurableTransactionIntent::relation_data(
                source_revision,
                target,
                semantic_revision,
                relation_mutations,
                registry,
            )?,
            physical_transition: None,
            remote_adoption566: None,
            atomic_group1213: None,
            change: DurableRevisionChange::RelationData {
                semantic_revision,
                relation_mutations: change_mutations,
                carrier_effect,
            },
        })
    }

    pub fn relation_rewrites(
        transaction_id: ClientTransactionId,
        source_revision: RevisionId,
        target: &impl kernel_revision::RevisionSemanticAuthority,
        semantic_revision: SemanticRevision,
        relation_mutations: Vec<DurableRelationMutation>,
        rewrite_intents: Vec<DurableRelationRewriteIntent>,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, CodecError> {
        Ok(Self {
            idempotency_epoch: IdempotencyEpoch::ZERO,
            revision_effect_id: None,
            transaction_id,
            source_revision,
            target_revision: target.id(),
            intent: DurableTransactionIntent::relation_rewrites(
                source_revision,
                target,
                semantic_revision,
                relation_mutations.clone(),
                rewrite_intents,
                registry,
            )?,
            physical_transition: None,
            remote_adoption566: None,
            atomic_group1213: None,
            change: DurableRevisionChange::RelationData {
                semantic_revision,
                relation_mutations,
                carrier_effect: None,
            },
        })
    }

    pub fn relation_resolution(
        transaction_id: ClientTransactionId,
        source_revision: RevisionId,
        target: &impl kernel_revision::RevisionSemanticAuthority,
        semantic_revision: SemanticRevision,
        resolution: DurableRelationResolution,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, CodecError> {
        let relation_mutations = resolution.relation_mutations.clone();
        Ok(Self {
            idempotency_epoch: IdempotencyEpoch::ZERO,
            revision_effect_id: None,
            transaction_id,
            source_revision,
            target_revision: target.id(),
            intent: DurableTransactionIntent::relation_resolution(
                source_revision,
                target,
                semantic_revision,
                resolution,
                registry,
            )?,
            physical_transition: None,
            remote_adoption566: None,
            atomic_group1213: None,
            change: DurableRevisionChange::RelationData {
                semantic_revision,
                relation_mutations,
                carrier_effect: None,
            },
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn mixed_revision(
        transaction_id: ClientTransactionId,
        source_revision: RevisionId,
        target: &impl kernel_revision::RevisionSemanticAuthority,
        semantic_revision: SemanticRevision,
        relation_mutations: Vec<DurableRelationMutation>,
        model_delta: DurableModelDelta,
        model_complement: DurableModelDelta,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, CodecError> {
        Self::mixed_revision_with_carrier_authority(
            transaction_id,
            source_revision,
            target,
            semantic_revision,
            relation_mutations,
            model_delta,
            model_complement,
            None,
            registry,
        )
    }

    /// Mixed transitions keep exact model intent and complement; when the
    /// realized row authority is Carrier-based its row payload is not owned twice.
    #[allow(clippy::too_many_arguments)]
    pub fn mixed_revision_with_carrier_authority(
        transaction_id: ClientTransactionId,
        source_revision: RevisionId,
        target: &impl kernel_revision::RevisionSemanticAuthority,
        semantic_revision: SemanticRevision,
        relation_mutations: Vec<DurableRelationMutation>,
        model_delta: DurableModelDelta,
        model_complement: DurableModelDelta,
        carrier_effect: Option<kernel_semantics::CarrierCommitEffect>,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, CodecError> {
        let change_mutations = if carrier_effect.is_some() {
            Vec::new()
        } else {
            relation_mutations.clone()
        };
        Ok(Self {
            idempotency_epoch: IdempotencyEpoch::ZERO,
            revision_effect_id: None,
            transaction_id,
            source_revision,
            target_revision: target.id(),
            intent: DurableTransactionIntent::mixed_revision(
                source_revision,
                target,
                semantic_revision,
                relation_mutations,
                model_delta.clone(),
                registry,
            )?,
            physical_transition: None,
            remote_adoption566: None,
            atomic_group1213: None,
            change: DurableRevisionChange::MixedRevision {
                semantic_revision,
                relation_mutations: change_mutations,
                model_delta,
                model_complement: Some(Box::new(model_complement)),
                carrier_effect,
            },
        })
    }

    #[must_use]
    pub fn with_carrier_effect(
        mut self,
        effect: Option<kernel_semantics::CarrierCommitEffect>,
    ) -> Self {
        match &mut self.change {
            DurableRevisionChange::RelationData { carrier_effect, .. }
            | DurableRevisionChange::MixedRevision { carrier_effect, .. } => {
                *carrier_effect = effect;
            }
            _ => {}
        }
        self
    }

    pub fn full_revision(
        transaction_id: ClientTransactionId,
        source_revision: RevisionId,
        target: &kernel_revision::Revision,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, CodecError> {
        Ok(Self {
            idempotency_epoch: IdempotencyEpoch::ZERO,
            revision_effect_id: None,
            transaction_id,
            source_revision,
            target_revision: target.id(),
            intent: DurableTransactionIntent::revision(target, registry)?,
            physical_transition: None,
            remote_adoption566: None,
            atomic_group1213: None,
            change: DurableRevisionChange::FullRevision,
        })
    }

    pub fn schema_migration_program(
        transaction_id: ClientTransactionId,
        source_revision: RevisionId,
        target_revision: RevisionId,
        program: kernel_transport::SchemaMigrationProgram,
        migration_complement: DurableMigrationComplement,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, CodecError> {
        NativeMigrationDescriptorSeed1367::new(program, migration_complement, registry)
            .map(|seed| seed.bind(transaction_id, source_revision, target_revision))
    }

    #[cfg(test)]
    pub fn schema_migration(
        transaction_id: ClientTransactionId,
        source_revision: RevisionId,
        target: &kernel_revision::Revision,
        migration_complement: DurableMigrationComplement,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, CodecError> {
        let program = kernel_transport::SchemaMigrationProgram::new(
            target.semantic_context().clone(),
            Vec::new(),
            Vec::new(),
        );
        Self::schema_migration_program(
            transaction_id,
            source_revision,
            target.id(),
            program,
            migration_complement,
            registry,
        )
    }

    pub fn full_revision_and_materializations(
        transaction_id: ClientTransactionId,
        source_revision: RevisionId,
        target: &kernel_revision::Revision,
        materializations: &[DurableMaterializationSpec],
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, CodecError> {
        let intent = DurableTransactionIntent::revision_and_materializations(
            target,
            materializations,
            registry,
        )?;
        assert!(matches!(
            &intent,
            DurableTransactionIntent::FullRevision {
                materializations: Some(_),
                ..
            }
        ));
        Ok(Self {
            idempotency_epoch: IdempotencyEpoch::ZERO,
            revision_effect_id: None,
            transaction_id,
            source_revision,
            target_revision: target.id(),
            intent,
            physical_transition: None,
            remote_adoption566: None,
            atomic_group1213: None,
            change: DurableRevisionChange::FullRevisionAndMaterializations,
        })
    }

    pub fn decode_full_revision(
        &self,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Option<kernel_revision::Revision>, DurabilityError> {
        match &self.change {
            DurableRevisionChange::RelationData { .. }
            | DurableRevisionChange::MixedRevision { .. }
            | DurableRevisionChange::SchemaMigration => Ok(None),
            DurableRevisionChange::FullRevision
            | DurableRevisionChange::FullRevisionAndMaterializations => {
                let DurableTransactionIntent::FullRevision {
                    encoded_target_revision,
                    materializations,
                    ..
                } = &self.intent
                else {
                    return Err(DurabilityError::Protocol {
                        offset: 0,
                        reason: "full revision change has no canonical full-revision intent",
                    });
                };
                let matching_shape = match &self.change {
                    DurableRevisionChange::FullRevision => materializations.is_none(),
                    DurableRevisionChange::FullRevisionAndMaterializations => {
                        materializations.is_some()
                    }
                    _ => false,
                };
                if !matching_shape {
                    return Err(DurabilityError::Protocol {
                        offset: 0,
                        reason: "full revision change and intent materialization shape differ",
                    });
                }
                let revision = checkpoint::decode_revision(encoded_target_revision, registry)?;
                if revision.id() != self.target_revision {
                    return Err(DurabilityError::Protocol {
                        offset: 0,
                        reason: "full revision payload target id mismatch",
                    });
                }
                Ok(Some(revision))
            }
        }
    }
}

/// The immutable semantic part of a migration intent is formed once, not
/// derived again from the entire catalog in the residual writer fence.
pub struct NativeMigrationDescriptorSeed1367(DurableTransactionIntent);

impl NativeMigrationDescriptorSeed1367 {
    pub fn new(
        program: kernel_transport::SchemaMigrationProgram,
        complement: DurableMigrationComplement,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<Self, CodecError> {
        DurableTransactionIntent::schema_migration(
            RevisionId::new(0),
            RevisionId::new(0),
            program,
            complement,
            registry,
        )
        .map(Self)
    }
    pub fn bind(
        &self,
        transaction_id: ClientTransactionId,
        source_revision: RevisionId,
        target_revision: RevisionId,
    ) -> DurableRevisionDescriptor {
        let DurableTransactionIntent::SchemaMigration {
            program,
            migration_complement,
            semantic_modules,
            ..
        } = &self.0
        else {
            unreachable!()
        };
        DurableRevisionDescriptor {
            idempotency_epoch: IdempotencyEpoch::ZERO,
            revision_effect_id: None,
            transaction_id,
            source_revision,
            target_revision,
            intent: DurableTransactionIntent::SchemaMigration {
                source_revision,
                target_revision,
                program: program.clone(),
                migration_complement: migration_complement.clone(),
                semantic_modules: std::sync::Arc::clone(semantic_modules),
            },
            physical_transition: None,
            remote_adoption566: None,
            atomic_group1213: None,
            change: DurableRevisionChange::SchemaMigration,
        }
    }
}
