//! Public Rust application facade for CFMD.
//!
//! Application code should depend on this crate rather than `cfmd-runtime` or any `kernel-*` crate.
//! The root surface is object-first. Low-level relation/query/value primitives remain available
//! through [`dynamic`] as an explicit escape hatch for tooling and generated bindings.
//!
//! Exact watch authority remains runtime-neutral. P345 exposes shared readiness identity and bounded
//! drains; P346/P347 add race-free Waker registration. P348 collapses executor-neutral async
//! ergonomics directly into each watch: `watch.next().await` needs no wrapper crate or runtime adapter.
//! Tokio is dev-only compatibility coverage, not a semantic dependency.

mod diagnostic;

pub use diagnostic::{Diagnostic, DiagnosticCode, ErrorDiagnosticExt, Severity};

pub use cfmd_derive::{CfmdEntity, CfmdSchema};
pub use cfmd_runtime::{cfmd_entity, cfmd_object};

/// Compile-time native owner namespace, including a directly typed builder.
pub use cfmd_runtime::native;

/// Default application authority: the Physical/B1 Carrier-native runtime.
pub use cfmd_runtime::native::{Database, DatabaseBuilder};
/// The root object-query vocabulary is pinned Carrier-native.
pub use cfmd_runtime::{
    SourceObjectQuery471 as ObjectQuery,
    SourceObjectProjectionQuery940 as ObjectProjectionQuery,
    SourceObjectGroupQuery940 as ObjectGroupQuery,
    SourceGroupedAggregateQuery940 as GroupedAggregateQuery,
    SourceObjectSet469 as ObjectSet,
    SourcePlan479 as Plan,
};

pub use cfmd_runtime::{
    AccessCapability, AccessCapabilityId, AdminDatabase, AndPredicate, BackupVerification,
    BetweenPredicate, CfmdSchema, CommitOutcome, Context,
    ContextAdmission, DetachedReadContext468, HistoricalReadContext1043,
    SourcePlan479, SourcePlanCandidate479, SourceScopedContext488, SourceScopedRead488, SourceScalarCandidate478, SourceOwnedCandidate478, SourceGraphCandidate478, SourceGraphPatch478, SourceEffectPreview478, SourceScalarPreview478, SourceNativeDatabase466, SourceObject469, SourceObjectSet469, SourceObjectQuery471, SourceObjectProjectionQuery940, SourceObjectGroupQuery940, SourceGroupedAggregateQuery940, SourceObjectPatch472, SourceScalarPatchBuilder473, SourceScalarPatchBatch473, SourceReferencePatch474, SourceReferenceValue474, SourceManyEdgeAction474, SourceManyEdgePatch474, SourceOwnedEdgePatch475, SourceOwnedClosure476, SourceNativeEpoch466,
    ExactRelationMutation, SourceHeadInverse640, SourceHeadModelInverse671, DatabaseControlCredential,
    DatabaseControlPermission, DatabaseControlPermissionSet, DatabaseControlSession,
    DatabaseControlSnapshot, DatabaseDefinition, Encryption, EncryptionKey,
    EncryptionKeyAcknowledgement, EncryptionKeyDestination, EncryptionKeyId,
    EncryptionKeyOperation, EncryptionKeyProvider, EncryptionProviderKeyMetadata, EntitySet,
    EqOperand, EqPredicate, Error, ErrorKind, ExactAggregateMeasureExpr, ExternalFreshness, Field,
    FieldRule, FiniteF64, GroupKey, 
     HistoryEffectKind, HistoryRelationChange,
    HistoryRetentionPin, HistoryRetentionReason, HistoryReversibility, Id,
    InProcessPublicationNotifier, IntentJournal, Many, ManyCount, ManyCountPredicate, ManyField, ManyPredicate,
       MigrationAccessChange,
    MigrationAccessChangeKind, MigrationAccessSubject, MigrationCoordinate, MigrationCostClass,
    MigratableQueryWatch, MigratableWatchEvent, MigrationCutover, MigrationDataDependency, MigrationDeclassificationEdge, MigrationDiagnostic,
    MigrationDiagnosticCode, MigrationDiagnosticDomain, MigrationDiagnosticReason,
    MigrationDiagnosticSeverity, MigrationIntegrityPolicyCoordinate, MigrationObservation,
    MigrationObservationFlow, MigrationObservationState, MigrationPlan, MigrationPreview,
    MigrationSecurityApproval, MigrationSecurityImpact, MigrationSecurityImpactDigest,
    MigrationValidation, MigrationWorkflowStage, ModelEntityId, ModelRuleExpr, ModelSemanticId,
    NotPredicate, Object, ObjectEquivalence, ObjectFieldRole, ObjectFieldSchema,
    ObjectManyFieldSchema, ObjectPatchField, ObjectPredicate, ObjectProxy,
    ObjectRelationshipCardinality, ObjectRuleField, ObjectValue,
    NativeQueryWatch529,   OptionalRefField, OptionalRefIsSome, OrPredicate,
    OrderPredicate, OrderedExtremumKind, OrderedObjectValue, OrderedStatisticBound,
    OrderedStatisticSelector, OrphanPolicy, OwnedMany, PathField,
    PathPredicate, Permission, PermissionCoordinate, PermissionSet, PreparedMigration, PrincipalId,
    Projection,   PublicationNotifier, QueryNodeId,
    QuerySource, RecoveryAuthority, RecoveryDiagnostic, RecoveryOperation, RecoveryReason, Ref,
    RefField, RefPath, RefPredicate, RelationColumnId, Result, RevisionId, Role, RoleId,
    RuleOrderComparison, RuleValueExpr, Schema, SchemaAccess,  SemanticRuleExpr,
    Session, SessionDatabase, SessionSnapshot, Storage, TextPattern, TransactionId, ValueCodec,
    WatchCancellation, WatchDrain,  WatchReadiness, WatchReadinessSourceId, WatchStatus,
    WatchSubscriptionId, WatchWake,
};

#[doc(hidden)]
pub mod __private {
    pub use cfmd_runtime::{
        __row_shape_error as row_shape_error, AuthoritativeObject, ContextSource, IntentJournal,
        IntentReadiness, ReadContext, DetachedReadContext468, Relation, Row, RowCodec, SchemaAuthorityEmpty,
        SchemaAuthorityLeaf, SchemaAuthorityPair, TransactionId, Type, ValueCodec,
    };
}

/// Explicit low-level relation/value/query escape hatch.
///
/// This is the stable binding/tooling vocabulary. Normal Rust application code should prefer the
/// object-first root surface and symbolic object proxies.
pub mod dynamic {
    pub use cfmd_runtime::{
        BetweenPredicate, CompiledI64Pair, CompiledI64PairCommit, CompiledI64PairDelta,
        CompiledI64PairSnapshot, EntityRef, EqPredicate, EquivalenceId, Field, FieldId, FieldRule,
        FiniteF64, MigrationAccessSubject, MigrationColumnRule, MigrationFieldRule,
        MigrationHistoryPolicy, MigrationModel, MigrationRelationRule, MigrationValueExpr,
        ModelRuleExpr, OrderComparison, OrderDirection, OrderPredicate, OrderingId,
        PreparedQuery, PreparedTypedQuery, PrimitiveEquivalence, PrimitiveOrdering, Query,
        QueryNode, QueryNodeKind,  Relation, RelationId, RelationQuery, RelationResult,
        RelationSchema, RelationSemantics, Row, RowCodec, ScalarType, SchemaBuilder, SchemaView,
        StructuralEquivalence, Type, TypeId, TypedQuery, Value, VariantTagId, WatchEvent,
    };
}

/// Common object-first imports for Rust applications.
pub mod prelude {
    pub use crate::{
        CfmdEntity, CfmdSchema, Database, EntitySet, ErrorDiagnosticExt, Id, Many, Object,
        ObjectPredicate, OrphanPolicy, OwnedMany, PrincipalId, Ref, Result, RevisionId, Schema,
        Storage, cfmd_entity, cfmd_object,
    };
}
