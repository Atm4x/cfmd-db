//! Stable product/runtime boundary for CFMD Rust applications and language bindings.
//!
//! This crate deliberately owns its public identifiers, values, query IR and lifecycle types.
//! Internal `kernel-*` types are implementation details and never appear in public signatures.

mod compiled_i64_pair;
mod control;
mod entity;
mod error;
mod history;
mod ids;
mod intent_journal;
mod lifecycle;
mod migration;
mod notification;
mod object;
mod plan;
mod query;
mod retention;
mod runtime;
mod schema;
mod schema_model;
mod security;
mod source_candidate478;
mod source_plan479;
mod source_scope488;
mod typed;
mod value;
mod watch;

pub use compiled_i64_pair::{
    CompiledI64Pair, CompiledI64PairCommit, CompiledI64PairDelta, CompiledI64PairSnapshot,
};
pub use control::{
    AdminDatabase, DatabaseControlCredential, DatabaseControlPermission,
    DatabaseControlPermissionSet, DatabaseControlSession, DatabaseControlSnapshot,
    MigrationSecurityApproval,
};
pub use entity::{
    Id, ManyCount, ManyCountPredicate, ManyField, ManyPredicate, OptionalRefField,
    OptionalRefIsSome, PathField, PathPredicate, Ref, RefField, RefPath, RefPredicate,
};
pub use error::{
    Error, ErrorKind, RecoveryAuthority, RecoveryDiagnostic, RecoveryOperation, RecoveryReason,
    Result,
};
pub use history::{
    HistoryBoundaryAuthority, HistoryEffectKind, HistoryRelationChange, HistoryReversibility,
    SourceCausalEntry639, SourceCausalHistory639, SourceHeadInverse640, SourceHeadMixedInverse672,
    SourceHeadModelInverse671, SourceNativeHistory528, SourceNativeHistoryEntry528,
};
pub use ids::{
    AccessCapabilityId, EquivalenceId, FieldId, ModelEntityId, ModelSemanticId, OrderingId,
    RelationColumnId, RelationId, RevisionId, RoleId, TransactionId, TypeId, VariantTagId,
};
#[doc(hidden)]
pub use intent_journal::{IntentJournal, IntentReadiness};
pub use migration::{
    MigrationAccessChange, MigrationAccessChangeKind, MigrationAccessSubject, MigrationColumnRule,
    MigrationCoordinate, MigrationCostClass, MigrationCutover, MigrationDataDependency,
    MigrationDeclassificationEdge, MigrationDiagnostic, MigrationDiagnosticCode,
    MigrationDiagnosticDomain, MigrationDiagnosticReason, MigrationDiagnosticSeverity,
    MigrationFieldRule, MigrationHistoryPolicy, MigrationIntegrityPolicyCoordinate, MigrationModel,
    MigrationObservation, MigrationObservationFlow, MigrationObservationState, MigrationPlan,
    MigrationPreview, MigrationRelationRule, MigrationSecurityImpact,
    MigrationSecurityImpactDigest, MigrationValidation, MigrationValueExpr, MigrationWorkflowStage,
    PreparedMigration, PreparedSourceNativeMigration622,
};
pub use notification::{InProcessPublicationNotifier, PublicationNotifier};
pub use object::{
    __row_shape_error, Many, Object, ObjectEquivalence, ObjectFieldRole, ObjectFieldSchema,
    ObjectManyFieldSchema, ObjectPatchField, ObjectProxy, ObjectRelationshipCardinality,
    ObjectRuleField, ObjectValue, OrderedObjectValue, OwnedMany,
};
pub use plan::{CommitOutcome, OrphanPolicy};
pub use query::{
    OrderComparison, OrderDirection, PreparedQuery, Query, QueryNode, QueryNodeId, QueryNodeKind,
    QuerySource, RelationResult,
};
pub use retention::{HistoryRetentionPin, HistoryRetentionReason};
#[doc(hidden)]
pub use runtime::ExactRelationMutation;
#[doc(hidden)]
pub use runtime::{
    BackupVerification, Database, DatabaseBuilder, DatabaseBuilderOwner, DetachedReadContext468,
    Encryption, EncryptionKey, EncryptionKeyAcknowledgement, EncryptionKeyDestination,
    EncryptionKeyId, EncryptionKeyOperation, EncryptionKeyProvider, EncryptionProviderKeyMetadata,
    ExternalFreshness, HistoricalReadContext1043, PreparedReadAuthority468, ReadContext,
    SourceGroupedAggregateQuery940, SourceManyEdgeAction474, SourceManyEdgePatch474,
    SourceNativeDatabase466, SourceNativeEpoch466, SourceNativeRecoveryPolicy,
    SourceNativeRecoveryReport, SourceObject469, SourceObjectGroupQuery940, SourceObjectPatch472,
    SourceObjectProjectionQuery940, SourceObjectQuery471, SourceObjectSet469,
    SourceOwnedClosure476, SourceOwnedEdgePatch475, SourceReferencePatch474,
    SourceReferenceValue474, SourceScalarPatchBatch473, SourceScalarPatchBuilder473, Storage,
};
pub use schema::{
    ExactAggregateMeasureExpr, FieldRule, FiniteF64, ModelRuleExpr, OrderedExtremumKind,
    OrderedStatisticBound, OrderedStatisticSelector, PrimitiveEquivalence, PrimitiveOrdering,
    RelationSchema, RelationSemantics, RuleOrderComparison, RuleValueExpr, ScalarType, Schema,
    SchemaBuilder, SchemaView, SemanticRuleExpr, StructuralEquivalence, TextPattern, Type,
};
#[doc(hidden)]
pub use schema_model::{
    AuthoritativeObject, CompleteSchemaAuthority, SchemaAuthorityEmpty, SchemaAuthorityLeaf,
    SchemaAuthorityPair,
};
pub use schema_model::{
    CfmdSchema, Context, ContextAdmission, ContextSource, DatabaseDefinition, EntitySet,
};
pub use security::{
    AccessCapability, Permission, PermissionCoordinate, PermissionSet, PrincipalId, Role,
    SchemaAccess, Session, SessionDatabase, SessionSnapshot,
};
pub use source_candidate478::{
    SourceEffectPreview478, SourceGraphCandidate478, SourceGraphPatch478, SourceOwnedCandidate478,
    SourceScalarCandidate478, SourceScalarPreview478,
};
pub use source_plan479::{SourcePlan479, SourcePlanCandidate479};
pub use source_scope488::{SourceScopedContext488, SourceScopedRead488};
pub use value::{EntityRef, Row, Value};
pub use watch::{
    MigratableQueryWatch, MigratableWatchEvent, NativeQueryWatch529, WatchAuthorization,
    WatchCancellation, WatchDrain, WatchEvent, WatchReadiness, WatchReadinessSourceId, WatchStatus,
    WatchSubscriptionId, WatchWake,
};

/// Source-native ownership entry point. No implicit Revision conversion is used.
///
/// `native::builder(path)` constructs `DatabaseBuilder<RowlessRevisionCandidate>`
/// directly; no `.rowless()` transition is required.
pub mod native {
    use std::path::PathBuf;

    #[cfg(target_os = "linux")]
    pub use kernel_plan::{StrictCustodyWitness1022, StrictNativeCustodyService1022};

    pub type Database = super::SourceNativeDatabase466;
    pub type DatabaseBuilder = super::DatabaseBuilder<kernel_revision::RowlessRevisionCandidate>;

    #[must_use]
    pub fn builder(path: impl Into<PathBuf>) -> DatabaseBuilder {
        DatabaseBuilder::new(path)
    }
}

pub use typed::{
    AndPredicate, BetweenPredicate, EqOperand, EqPredicate, Field, GroupKey, NotPredicate,
    ObjectPredicate, OrPredicate, OrderPredicate, PreparedTypedQuery, Projection, Relation,
    RelationQuery, RowCodec, TypedQuery, TypedQueryReadAuthority, ValueCodec,
};
