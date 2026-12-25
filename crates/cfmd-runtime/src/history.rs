use crate::{RelationId, RevisionId, Row, TransactionId};

/// Read-only, source-issued history of the pinned Physical/B1 head.
/// It is deliberately distinct from full-owner History: no Revision/Plan inverse
/// is manufactured and no second history ledger is retained.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceCausalHistory639 {
    revision: RevisionId,
    entries: Vec<SourceCausalEntry639>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceCausalEntry639 {
    effect_id: u128,
    prerequisites: Vec<u128>,
    transaction: TransactionId,
    source_revision: RevisionId,
    target_revision: RevisionId,
    kind: HistoryEffectKind,
}

impl SourceCausalEntry639 {
    #[must_use]
    pub const fn effect_id(&self) -> u128 {
        self.effect_id
    }
    #[must_use]
    pub fn prerequisites(&self) -> &[u128] {
        &self.prerequisites
    }
    #[must_use]
    pub const fn transaction(&self) -> TransactionId {
        self.transaction
    }
    #[must_use]
    pub const fn source_revision(&self) -> RevisionId {
        self.source_revision
    }
    #[must_use]
    pub const fn target_revision(&self) -> RevisionId {
        self.target_revision
    }
    #[must_use]
    pub const fn kind(&self) -> HistoryEffectKind {
        self.kind
    }
}

impl SourceCausalHistory639 {
    pub(crate) fn from_issued(
        revision: RevisionId,
        entries: Vec<kernel_plan::RuntimeSourceCausalReceipt639>,
    ) -> Self {
        let entries = entries
            .into_iter()
            .map(|entry| SourceCausalEntry639 {
                effect_id: entry.effect_id,
                prerequisites: entry.prerequisites,
                transaction: TransactionId::new(entry.transaction_id.raw()),
                source_revision: entry.source_revision.into(),
                target_revision: entry.target_revision.into(),
                kind: match entry.kind {
                    kernel_plan::RuntimeHistoryEffectKind::RelationData => {
                        HistoryEffectKind::RelationData
                    }
                    kernel_plan::RuntimeHistoryEffectKind::RelationRewrite => {
                        HistoryEffectKind::RelationRewrite
                    }
                    kernel_plan::RuntimeHistoryEffectKind::RelationResolution => {
                        HistoryEffectKind::RelationResolution
                    }
                    kernel_plan::RuntimeHistoryEffectKind::MixedRevision => {
                        HistoryEffectKind::MixedRevision
                    }
                    kernel_plan::RuntimeHistoryEffectKind::FullRevision => {
                        HistoryEffectKind::FullRevision
                    }
                    kernel_plan::RuntimeHistoryEffectKind::SchemaMigration => {
                        HistoryEffectKind::SchemaMigration
                    }
                },
            })
            .collect();
        Self { revision, entries }
    }
    #[must_use]
    pub const fn revision(&self) -> RevisionId {
        self.revision
    }
    #[must_use]
    pub fn entries(&self) -> &[SourceCausalEntry639] {
        &self.entries
    }
}

/// Source-owned historical DTO reconstructed from the original causal journal.
/// Unlike the full-owner History, this contains no executable inverse plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceNativeHistory528 {
    revision: RevisionId,
    entries: Vec<SourceNativeHistoryEntry528>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceNativeHistoryEntry528 {
    migration_target_schema1086: Option<u64>,
    effect_id: u128,
    prerequisites: Vec<u128>,
    transaction: TransactionId,
    source_revision: RevisionId,
    target_revision: RevisionId,
    kind: HistoryEffectKind,
    reversibility: HistoryReversibility,
    changes: Vec<HistoryRelationChange>,
}

impl SourceNativeHistoryEntry528 {
    pub(crate) const fn migration_target_schema1086(&self) -> Option<u64> {
        self.migration_target_schema1086
    }
    #[must_use]
    pub const fn effect_id(&self) -> u128 {
        self.effect_id
    }
    #[must_use]
    pub fn prerequisites(&self) -> &[u128] {
        &self.prerequisites
    }
    #[must_use]
    pub const fn transaction(&self) -> TransactionId {
        self.transaction
    }
    #[must_use]
    pub const fn source_revision(&self) -> RevisionId {
        self.source_revision
    }
    #[must_use]
    pub const fn target_revision(&self) -> RevisionId {
        self.target_revision
    }
    #[must_use]
    pub const fn kind(&self) -> HistoryEffectKind {
        self.kind
    }
    #[must_use]
    pub const fn reversibility(&self) -> HistoryReversibility {
        self.reversibility
    }
    #[must_use]
    pub fn changes(&self) -> &[HistoryRelationChange] {
        &self.changes
    }
}

impl SourceNativeHistory528 {
    pub(crate) fn from_issued(
        revision: RevisionId,
        effects: Vec<kernel_plan::RuntimeHistoryEffect>,
    ) -> Self {
        let entries = effects
            .into_iter()
            .map(|effect| {
                let changes = public_history_changes(&effect);
                SourceNativeHistoryEntry528 {
                    migration_target_schema1086: effect
                        .semantic_change
                        .as_ref()
                        .map(|change| change.target_schema.raw()),
                    effect_id: effect.effect_id,
                    prerequisites: effect.prerequisites,
                    transaction: TransactionId::new(effect.transaction_id.raw()),
                    source_revision: effect.source_revision.into(),
                    target_revision: effect.target_revision.into(),
                    kind: match effect.kind {
                        kernel_plan::RuntimeHistoryEffectKind::RelationData => {
                            HistoryEffectKind::RelationData
                        }
                        kernel_plan::RuntimeHistoryEffectKind::RelationRewrite => {
                            HistoryEffectKind::RelationRewrite
                        }
                        kernel_plan::RuntimeHistoryEffectKind::RelationResolution => {
                            HistoryEffectKind::RelationResolution
                        }
                        kernel_plan::RuntimeHistoryEffectKind::MixedRevision => {
                            HistoryEffectKind::MixedRevision
                        }
                        kernel_plan::RuntimeHistoryEffectKind::FullRevision => {
                            HistoryEffectKind::FullRevision
                        }
                        kernel_plan::RuntimeHistoryEffectKind::SchemaMigration => {
                            HistoryEffectKind::SchemaMigration
                        }
                    },
                    reversibility: match effect.reversibility {
                        kernel_plan::RuntimeHistoryReversibility::ExactPlanInverse => {
                            HistoryReversibility::ExactPlanInverse
                        }
                        kernel_plan::RuntimeHistoryReversibility::ComplementRequired => {
                            HistoryReversibility::ComplementRequired
                        }
                        kernel_plan::RuntimeHistoryReversibility::NonPlanTransition => {
                            HistoryReversibility::NonPlanTransition
                        }
                    },
                    changes,
                }
            })
            .collect();
        Self { revision, entries }
    }
    #[must_use]
    pub const fn revision(&self) -> RevisionId {
        self.revision
    }
    #[must_use]
    pub fn entries(&self) -> &[SourceNativeHistoryEntry528] {
        &self.entries
    }

    pub(crate) fn into_entries933(self) -> Vec<SourceNativeHistoryEntry528> {
        self.entries
    }
}

/// Immutable selector of an exact source-certified nonrelation HEAD effect.
/// The durable publisher independently authenticates the original effect.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SourceHeadModelInverse671 {
    effect_id: u128,
    target_revision: RevisionId,
}

impl SourceHeadModelInverse671 {
    pub(crate) const fn new(effect_id: u128, target_revision: RevisionId) -> Self {
        Self {
            effect_id,
            target_revision,
        }
    }

    #[must_use]
    pub const fn effect_id(self) -> u128 {
        self.effect_id
    }

    #[must_use]
    pub const fn target_revision(self) -> RevisionId {
        self.target_revision
    }
}

/// Read-only selector for an atomic relation+model HEAD inverse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SourceHeadMixedInverse672 {
    effect_id: u128,
    target_revision: RevisionId,
    occurrence_count: usize,
}

impl SourceHeadMixedInverse672 {
    pub(crate) const fn new(
        effect_id: u128,
        target_revision: RevisionId,
        occurrence_count: usize,
    ) -> Self {
        Self {
            effect_id,
            target_revision,
            occurrence_count,
        }
    }
    #[must_use]
    pub const fn effect_id(self) -> u128 {
        self.effect_id
    }
    #[must_use]
    pub const fn target_revision(self) -> RevisionId {
        self.target_revision
    }
    #[must_use]
    pub const fn occurrence_count(self) -> usize {
        self.occurrence_count
    }
}

/// Summary of exact HEAD Carrier reverse obligations. A read-only certificate,
/// not a transition, undo plan, permission or B1 occurrence issuer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceHeadInverse640 {
    effect_id: u128,
    source_revision: RevisionId,
    target_revision: RevisionId,
    retire: usize,
    reinstate: usize,
    replace: usize,
}

impl SourceHeadInverse640 {
    pub(crate) fn from_issued(issued: kernel_plan::RuntimeSourceHeadInverse640) -> Self {
        let (mut retire, mut reinstate, mut replace) = (0, 0, 0);
        for step in issued.requirements {
            match step {
                kernel_semantics::CarrierInverseRequirement640::Retire { .. } => retire += 1,
                kernel_semantics::CarrierInverseRequirement640::Reinstate { .. } => reinstate += 1,
                kernel_semantics::CarrierInverseRequirement640::Replace { .. } => replace += 1,
            }
        }
        Self {
            effect_id: issued.effect_id,
            source_revision: issued.source_revision.into(),
            target_revision: issued.target_revision.into(),
            retire,
            reinstate,
            replace,
        }
    }
    #[must_use]
    pub const fn effect_id(&self) -> u128 {
        self.effect_id
    }
    #[must_use]
    pub const fn source_revision(&self) -> RevisionId {
        self.source_revision
    }
    #[must_use]
    pub const fn target_revision(&self) -> RevisionId {
        self.target_revision
    }
    #[must_use]
    pub const fn retire_count(&self) -> usize {
        self.retire
    }
    #[must_use]
    pub const fn reinstate_count(&self) -> usize {
        self.reinstate
    }
    #[must_use]
    pub const fn replace_count(&self) -> usize {
        self.replace
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistoryEffectKind {
    RelationData,
    RelationRewrite,
    RelationResolution,
    MixedRevision,
    FullRevision,
    SchemaMigration,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistoryReversibility {
    ExactPlanInverse,
    ComplementRequired,
    NonPlanTransition,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistoryBoundaryAuthority {
    LocalComplement,
    ExternalArchive { proof: u128 },
    ExplicitlyForgotten,
    LocalPayloadReleased,
}

impl HistoryBoundaryAuthority {
    #[must_use]
    pub const fn retains_history_authority(self) -> bool {
        matches!(self, Self::LocalComplement | Self::ExternalArchive { .. })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryRelationChange {
    relation: RelationId,
    inserted: Vec<Row>,
    removed: Vec<Row>,
    object_field_writes: Vec<kernel_durability::DurableObjectFieldWrite>,
    authorization: kernel_durability::DurableRelationAuthorization,
}

impl HistoryRelationChange {
    #[must_use]
    pub const fn relation(&self) -> RelationId {
        self.relation
    }

    #[must_use]
    pub fn inserted(&self) -> &[Row] {
        &self.inserted
    }

    #[must_use]
    pub fn removed(&self) -> &[Row] {
        &self.removed
    }
}

fn public_history_changes(
    effect: &kernel_plan::RuntimeHistoryEffect,
) -> Vec<HistoryRelationChange> {
    effect
        .relation_mutations_view()
        .iter()
        .map(|mutation| HistoryRelationChange {
            relation: RelationId::new(mutation.relation.raw()),
            inserted: mutation
                .inserted
                .iter()
                .map(|row| row.iter().cloned().map(Into::into).collect())
                .collect(),
            removed: mutation
                .removed
                .iter()
                .map(|row| row.iter().cloned().map(Into::into).collect())
                .collect(),
            object_field_writes: mutation.object_field_writes.clone(),
            authorization: mutation.authorization,
        })
        .collect()
}
