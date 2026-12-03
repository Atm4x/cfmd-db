use crate::{IdempotencyKey, Row};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistoryKind {
    RelationData,
    RelationRewrite,
    RelationResolution,
    MixedRevision,
    FullRevision,
    SchemaMigration,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistoryReversibilityDto {
    ExactPlanInverse,
    ComplementRequired,
    NonPlanTransition,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryRelationChangeDto {
    pub relation: u128,
    pub inserted: Vec<Row>,
    pub removed: Vec<Row>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryEntryDto {
    pub effect_id: u128,
    pub prerequisites: Vec<u128>,
    pub idempotency_key: IdempotencyKey,
    pub source_revision: u64,
    pub target_revision: u64,
    pub kind: HistoryKind,
    pub reversibility: HistoryReversibilityDto,
    pub changes: Vec<HistoryRelationChangeDto>,
}

impl From<&cfmd_runtime::SourceNativeHistoryEntry528> for HistoryEntryDto {
    fn from(entry: &cfmd_runtime::SourceNativeHistoryEntry528) -> Self {
        map_history_fields(
            entry.effect_id(),
            entry.prerequisites(),
            entry.transaction(),
            entry.source_revision(),
            entry.target_revision(),
            entry.kind(),
            entry.reversibility(),
            entry.changes(),
        )
    }
}

fn map_history_fields(
    effect_id: u128,
    prerequisites: &[u128],
    transaction: cfmd_runtime::TransactionId,
    source_revision: cfmd_runtime::RevisionId,
    target_revision: cfmd_runtime::RevisionId,
    kind: cfmd_runtime::HistoryEffectKind,
    reversibility: cfmd_runtime::HistoryReversibility,
    changes: &[cfmd_runtime::HistoryRelationChange],
) -> HistoryEntryDto {
    HistoryEntryDto {
        effect_id,
        prerequisites: prerequisites.to_vec(),
        idempotency_key: IdempotencyKey::new(transaction.raw()),
        source_revision: source_revision.raw(),
        target_revision: target_revision.raw(),
        kind: match kind {
            cfmd_runtime::HistoryEffectKind::RelationData => HistoryKind::RelationData,
            cfmd_runtime::HistoryEffectKind::RelationRewrite => HistoryKind::RelationRewrite,
            cfmd_runtime::HistoryEffectKind::RelationResolution => HistoryKind::RelationResolution,
            cfmd_runtime::HistoryEffectKind::MixedRevision => HistoryKind::MixedRevision,
            cfmd_runtime::HistoryEffectKind::FullRevision => HistoryKind::FullRevision,
            cfmd_runtime::HistoryEffectKind::SchemaMigration => HistoryKind::SchemaMigration,
        },
        reversibility: match reversibility {
            cfmd_runtime::HistoryReversibility::ExactPlanInverse => {
                HistoryReversibilityDto::ExactPlanInverse
            }
            cfmd_runtime::HistoryReversibility::ComplementRequired => {
                HistoryReversibilityDto::ComplementRequired
            }
            cfmd_runtime::HistoryReversibility::NonPlanTransition => {
                HistoryReversibilityDto::NonPlanTransition
            }
        },
        changes: changes
            .iter()
            .map(|change| HistoryRelationChangeDto {
                relation: change.relation().raw(),
                inserted: change
                    .inserted()
                    .iter()
                    .cloned()
                    .map(|row| row.into_iter().map(Into::into).collect())
                    .collect(),
                removed: change
                    .removed()
                    .iter()
                    .cloned()
                    .map(|row| row.into_iter().map(Into::into).collect())
                    .collect(),
            })
            .collect(),
    }
}
