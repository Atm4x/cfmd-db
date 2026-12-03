use crate::{FieldId, RelationId, RevisionId, TypeId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ReferenceContract {
    pub(crate) column: usize,
    pub(crate) field: FieldId,
    pub(crate) target_type: TypeId,
    pub(crate) optional: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrphanPolicy {
    Keep,
    DeleteIfUnowned,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct OwnedRelationContract {
    pub(crate) relation: RelationId,
    pub(crate) target_relation: RelationId,
    pub(crate) target_identity_column: usize,
    pub(crate) orphan_policy: OrphanPolicy,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ObjectContract {
    pub(crate) relation: RelationId,
    pub(crate) entity_type: TypeId,
    pub(crate) identity_column: usize,
    pub(crate) identity_type: TypeId,
    pub(crate) references: Vec<ReferenceContract>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum MutationAction {
    ObjectCreate,
    ObjectDelete,
    RelationshipAttach,
    RelationshipDetach,
    RelationshipMove,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommitOutcome {
    Committed { revision: RevisionId },
    AlreadySatisfied { revision: RevisionId },
    AlreadyCommitted { revision: RevisionId },
}

