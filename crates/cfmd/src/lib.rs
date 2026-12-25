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
    SourceGroupedAggregateQuery940 as GroupedAggregateQuery,
    SourceObjectGroupQuery940 as ObjectGroupQuery,
    SourceObjectProjectionQuery940 as ObjectProjectionQuery, SourceObjectQuery471 as ObjectQuery,
    SourceObjectSet469 as ObjectSet, SourcePlan479 as Plan,
};

pub use cfmd_runtime::{
    AccessCapability, AccessCapabilityId, AdminDatabase, AndPredicate, BackupVerification,
    BetweenPredicate, CfmdSchema, CommitOutcome, Context, ContextAdmission,
    DatabaseControlCredential, DatabaseControlPermission, DatabaseControlPermissionSet,
    DatabaseControlSession, DatabaseControlSnapshot, DatabaseDefinition, DetachedReadContext468,
    Encryption, EncryptionKey, EncryptionKeyAcknowledgement, EncryptionKeyDestination,
    EncryptionKeyId, EncryptionKeyOperation, EncryptionKeyProvider, EncryptionProviderKeyMetadata,
    EntitySet, EqOperand, EqPredicate, Error, ErrorKind, ExactAggregateMeasureExpr,
    ExactRelationMutation, ExternalFreshness, Field, FieldRule, FiniteF64, GroupKey,
    HistoricalReadContext1043, HistoryEffectKind, HistoryRelationChange, HistoryRetentionPin,
    HistoryRetentionReason, HistoryReversibility, Id, InProcessPublicationNotifier, IntentJournal,
    Many, ManyCount, ManyCountPredicate, ManyField, ManyPredicate, MigratableQueryWatch,
    MigratableWatchEvent, MigrationAccessChange, MigrationAccessChangeKind, MigrationAccessSubject,
    MigrationCoordinate, MigrationCostClass, MigrationCutover, MigrationDataDependency,
    MigrationDeclassificationEdge, MigrationDiagnostic, MigrationDiagnosticCode,
    MigrationDiagnosticDomain, MigrationDiagnosticReason, MigrationDiagnosticSeverity,
    MigrationIntegrityPolicyCoordinate, MigrationObservation, MigrationObservationFlow,
    MigrationObservationState, MigrationPlan, MigrationPreview, MigrationSecurityApproval,
    MigrationSecurityImpact, MigrationSecurityImpactDigest, MigrationValidation,
    MigrationWorkflowStage, ModelEntityId, ModelRuleExpr, ModelSemanticId, NativeQueryWatch529,
    NotPredicate, Object, ObjectEquivalence, ObjectFieldRole, ObjectFieldSchema,
    ObjectManyFieldSchema, ObjectPatchField, ObjectPredicate, ObjectProxy,
    ObjectRelationshipCardinality, ObjectRuleField, ObjectValue, OptionalRefField,
    OptionalRefIsSome, OrPredicate, OrderPredicate, OrderedExtremumKind, OrderedObjectValue,
    OrderedStatisticBound, OrderedStatisticSelector, OrphanPolicy, OwnedMany, PathField,
    PathPredicate, Permission, PermissionCoordinate, PermissionSet, PreparedMigration, PrincipalId,
    Projection, PublicationNotifier, QueryNodeId, QuerySource, RecoveryAuthority,
    RecoveryDiagnostic, RecoveryOperation, RecoveryReason, Ref, RefField, RefPath, RefPredicate,
    RelationColumnId, Result, RevisionId, Role, RoleId, RuleOrderComparison, RuleValueExpr, Schema,
    SchemaAccess, SemanticRuleExpr, Session, SessionDatabase, SessionSnapshot,
    SourceEffectPreview478, SourceGraphCandidate478, SourceGraphPatch478,
    SourceGroupedAggregateQuery940, SourceHeadInverse640, SourceHeadModelInverse671,
    SourceManyEdgeAction474, SourceManyEdgePatch474, SourceNativeDatabase466, SourceNativeEpoch466,
    SourceObject469, SourceObjectGroupQuery940, SourceObjectPatch472,
    SourceObjectProjectionQuery940, SourceObjectQuery471, SourceObjectSet469,
    SourceOwnedCandidate478, SourceOwnedClosure476, SourceOwnedEdgePatch475, SourcePlan479,
    SourcePlanCandidate479, SourceReferencePatch474, SourceReferenceValue474,
    SourceScalarCandidate478, SourceScalarPatchBatch473, SourceScalarPatchBuilder473,
    SourceScalarPreview478, SourceScopedContext488, SourceScopedRead488, Storage, TextPattern,
    TransactionId, ValueCodec, WatchCancellation, WatchDrain, WatchReadiness,
    WatchReadinessSourceId, WatchStatus, WatchSubscriptionId, WatchWake,
};

#[doc(hidden)]
pub mod __private {
    pub use cfmd_runtime::{
        __row_shape_error as row_shape_error, AuthoritativeObject, ContextSource,
        DetachedReadContext468, IntentJournal, IntentReadiness, ReadContext, Relation, Row,
        RowCodec, SchemaAuthorityEmpty, SchemaAuthorityLeaf, SchemaAuthorityPair, TransactionId,
        Type, ValueCodec,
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
        ModelRuleExpr, OrderComparison, OrderDirection, OrderPredicate, OrderingId, PreparedQuery,
        PreparedTypedQuery, PrimitiveEquivalence, PrimitiveOrdering, Query, QueryNode,
        QueryNodeKind, Relation, RelationId, RelationQuery, RelationResult, RelationSchema,
        RelationSemantics, Row, RowCodec, ScalarType, SchemaBuilder, SchemaView,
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
