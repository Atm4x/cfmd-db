use kernel_query::{QueryError, QueryTypeError, RelQueryError};
use kernel_semantics::SemanticError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AccessPolicySubject {
    Capability(kernel_types::SemanticId),
    Role(kernel_types::SemanticId),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransportError {
    SourceSemantics(SemanticError),
    TargetSemantics(SemanticError),
    NotDefinitionallyEquivalent,
    UnsupportedStructuralChange,
    UnknownSourceField(kernel_types::SemanticId),
    UnknownTargetField(kernel_types::SemanticId),
    DuplicateTargetField(kernel_types::SemanticId),
    RewriteTargetsPassthroughField(kernel_types::SemanticId),
    OwnerTypeMismatch(kernel_types::SemanticId),
    TransformType(QueryTypeError),
    TransformExecution(QueryError),
    InvalidTarget(kernel_validation::ValidationError),
    SourceRevisionMismatch,
    InvalidRevision(kernel_revision::RevisionError),
    SemanticEnvironmentChangeRequiresTransport,
    SemanticContractChanged(kernel_types::SemanticId),
    NoSemanticLawChange,
    UnknownTargetRelation(kernel_types::SemanticId),
    UnknownSourceRelation(kernel_types::SemanticId),
    DuplicateTargetRelation(kernel_types::SemanticId),
    RewriteTargetsPassthroughRelation(kernel_types::SemanticId),
    DuplicateTargetMigrationColumn(kernel_types::SemanticId, kernel_types::SemanticId),
    MissingTargetMigrationColumn(kernel_types::SemanticId, kernel_types::SemanticId),
    UnknownSourceMigrationColumn(kernel_types::SemanticId, kernel_types::SemanticId),
    RelationTransformType(RelQueryError),
    RelationTransformExecution(RelQueryError),
    DuplicateMigrationSourceField(kernel_types::SemanticId),
    MigrationFieldOwnerMismatch(kernel_types::SemanticId),
    MissingMigrationSourceValue(kernel_types::SemanticId),
    UnrepresentableSourceFieldDependency(kernel_types::SemanticId),
    UnrepresentableSourceRelationEffect(kernel_types::SemanticId),
    UnrepresentableObservationRelation(kernel_types::SemanticId),
    UnrepresentableReadRelation(kernel_types::SemanticId),
    AliasedReadTarget(kernel_types::SemanticId),
    ReadResultTypeMismatch,
    AmbiguousObservationRelation(kernel_types::SemanticId),
    UnrepresentableOwnedRelationship(kernel_types::SemanticId),
    UnrepresentableObject(kernel_types::SemanticId),
    SourceRelationDeltaTypeMismatch(kernel_types::SemanticId),
    MigrationSliceNotRowLocal(kernel_types::SemanticId),
    NotConservativeSemanticExtension,
    IdentitySourceCoverageMismatch,
}

mod core;
mod semantic;
mod typed;

pub use core::*;
pub use semantic::*;
pub use typed::*;

#[cfg(test)]
mod tests;
