use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

use kernel_model::{DatabaseState, FiniteModel, Value};
use kernel_query::{ExactQuery, QueryTypeError, RelExpr, RelQueryError, RelationDelta};
use kernel_schema::SemanticContext;
use kernel_semantics::SemanticRegistry;
use kernel_types::EntityId;

use crate::TransportError;

type FieldTransportChanges = (
    Vec<(kernel_types::SemanticId, EntityId, Option<Value>)>,
    BTreeSet<(kernel_types::SemanticId, EntityId)>,
);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldRewrite {
    pub source_field: kernel_types::SemanticId,
    pub target_field: kernel_types::SemanticId,
    pub transform: ExactQuery,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelationRewrite {
    pub target_relation: kernel_types::SemanticId,
    pub transform: RelExpr,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PreparedRelationRewrite {
    target_relation: kernel_types::SemanticId,
    transform: kernel_query::PreparedRelExpr,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypedRelationTransport {
    source: SemanticContext,
    target: SemanticContext,
    rewrites: Vec<PreparedRelationRewrite>,
    passthrough: BTreeSet<kernel_types::SemanticId>,
}

impl TypedRelationTransport {
    pub fn verify(
        source: &SemanticContext,
        target: &SemanticContext,
        registry: &SemanticRegistry,
        rewrites: Vec<RelationRewrite>,
    ) -> Result<Self, TransportError> {
        registry
            .validate_context(source)
            .map_err(TransportError::SourceSemantics)?;
        registry
            .validate_context(target)
            .map_err(TransportError::TargetSemantics)?;
        if !source
            .environment
            .definitionally_equivalent(&target.environment)
        {
            return Err(TransportError::SemanticEnvironmentChangeRequiresTransport);
        }
        if !source
            .schema
            .relation_transport_base_equivalent(&target.schema)
        {
            return Err(TransportError::UnsupportedStructuralChange);
        }

        let mut by_target = BTreeMap::new();
        for rewrite in rewrites {
            let target_relation = rewrite.target_relation;
            if by_target.insert(target_relation, rewrite).is_some() {
                return Err(TransportError::DuplicateTargetRelation(target_relation));
            }
        }

        let mut passthrough = BTreeSet::new();
        let mut prepared_rewrites = Vec::new();
        for target_relation in target.schema.relations() {
            let relation_definition_unchanged =
                source.schema.relation(target_relation.id) == Some(target_relation);
            let relation_column_identity_unchanged =
                source.schema.relation_column_ids(target_relation.id)
                    == target.schema.relation_column_ids(target_relation.id);
            if relation_definition_unchanged && relation_column_identity_unchanged {
                if by_target.contains_key(&target_relation.id) {
                    return Err(TransportError::RewriteTargetsPassthroughRelation(
                        target_relation.id,
                    ));
                }
                passthrough.insert(target_relation.id);
                continue;
            }
            let rewrite = by_target
                .get(&target_relation.id)
                .ok_or(TransportError::UnknownTargetRelation(target_relation.id))?;
            let prepared = rewrite
                .transform
                .prepare(source, registry)
                .map_err(TransportError::RelationTransformType)?;
            if prepared.result_type().columns != target_relation.columns
                || prepared.result_type().semantics != target_relation.semantics
            {
                return Err(TransportError::RelationTransformType(
                    RelQueryError::TypeMismatch,
                ));
            }
            prepared_rewrites.push(PreparedRelationRewrite {
                target_relation: target_relation.id,
                transform: prepared,
            });
        }

        let known_targets: BTreeSet<_> = target
            .schema
            .relations()
            .map(|relation| relation.id)
            .collect();
        if let Some(unknown) = by_target
            .keys()
            .find(|relation| !known_targets.contains(relation))
        {
            return Err(TransportError::UnknownTargetRelation(*unknown));
        }

        Ok(Self {
            source: source.clone(),
            target: target.clone(),
            rewrites: prepared_rewrites,
            passthrough,
        })
    }

    fn transport_state(
        &self,
        source_state: &DatabaseState,
        registry: &SemanticRegistry,
    ) -> Result<DatabaseState, TransportError> {
        let mut model = FiniteModel {
            carriers: source_state.model.carriers.clone(),
            fields: source_state.model.fields.clone(),
            relations: kernel_model::RelationStore::default(),
        };
        for relation in &self.passthrough {
            if let Some(rows) = source_state.model.relations.get(relation) {
                model.relations.insert_shared(*relation, rows.clone());
            }
        }
        for rewrite in &self.rewrites {
            let result = rewrite
                .transform
                .evaluate(&source_state.model, &self.source, registry)
                .map_err(TransportError::RelationTransformExecution)?;
            model
                .relations
                .insert(rewrite.target_relation, result.rows().to_vec());
        }
        let state = DatabaseState {
            model,
            lifecycle: source_state.lifecycle.clone(),
        };
        kernel_validation::validate_state(&self.target, registry, &state)
            .map_err(TransportError::InvalidTarget)?;
        Ok(state)
    }

    pub fn transport_revision(
        &self,
        source: &kernel_revision::Revision,
        target_id: kernel_types::RevisionId,
        registry: &SemanticRegistry,
    ) -> Result<kernel_revision::Revision, TransportError> {
        if source.semantic_context() != &self.source {
            return Err(TransportError::SourceRevisionMismatch);
        }
        let state = self.transport_state(source.state(), registry)?;
        kernel_revision::Revision::build(target_id, &self.target, registry, state)
            .map_err(TransportError::InvalidRevision)
    }

    #[must_use]
    pub fn source(&self) -> &SemanticContext {
        &self.source
    }

    #[must_use]
    pub fn target(&self) -> &SemanticContext {
        &self.target
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PreparedFieldRewrite {
    target_field: kernel_types::SemanticId,
    transform: ExactQuery,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypedFieldTransport {
    source: SemanticContext,
    target: SemanticContext,
    rewrites_by_source: BTreeMap<kernel_types::SemanticId, Vec<PreparedFieldRewrite>>,
    passthrough: BTreeSet<kernel_types::SemanticId>,
}

impl TypedFieldTransport {
    pub fn verify(
        source: &SemanticContext,
        target: &SemanticContext,
        registry: &SemanticRegistry,
        rewrites: Vec<FieldRewrite>,
    ) -> Result<Self, TransportError> {
        registry
            .validate_context(source)
            .map_err(TransportError::SourceSemantics)?;
        registry
            .validate_context(target)
            .map_err(TransportError::TargetSemantics)?;
        if !source
            .environment
            .definitionally_equivalent(&target.environment)
        {
            return Err(TransportError::SemanticEnvironmentChangeRequiresTransport);
        }
        if !source
            .schema
            .field_transport_base_equivalent(&target.schema)
        {
            return Err(TransportError::UnsupportedStructuralChange);
        }

        let mut by_target = BTreeMap::new();
        for rewrite in rewrites {
            let target_field = rewrite.target_field;
            if by_target.insert(target_field, rewrite).is_some() {
                return Err(TransportError::DuplicateTargetField(target_field));
            }
        }

        let mut passthrough = BTreeSet::new();
        let mut rewrites_by_source = BTreeMap::<_, Vec<_>>::new();
        for target_field in target.schema.fields() {
            if let Some(source_field) = source.schema.field(target_field.id)
                && source_field == target_field
            {
                if by_target.contains_key(&target_field.id) {
                    return Err(TransportError::RewriteTargetsPassthroughField(
                        target_field.id,
                    ));
                }
                passthrough.insert(target_field.id);
                continue;
            }
            let rewrite = by_target
                .get(&target_field.id)
                .ok_or(TransportError::UnknownTargetField(target_field.id))?;
            let source_field = source
                .schema
                .field(rewrite.source_field)
                .ok_or(TransportError::UnknownSourceField(rewrite.source_field))?;
            if source_field.owner != target_field.owner {
                return Err(TransportError::OwnerTypeMismatch(target_field.id));
            }
            let result = rewrite
                .transform
                .typecheck(&source_field.value)
                .map_err(TransportError::TransformType)?;
            if result != target_field.value {
                return Err(TransportError::TransformType(QueryTypeError::TypeMismatch));
            }
            rewrites_by_source
                .entry(rewrite.source_field)
                .or_default()
                .push(PreparedFieldRewrite {
                    target_field: target_field.id,
                    transform: rewrite.transform.clone(),
                });
        }

        let known_targets: BTreeSet<_> = target.schema.fields().map(|field| field.id).collect();
        if let Some(unknown) = by_target
            .keys()
            .find(|field| !known_targets.contains(field))
        {
            return Err(TransportError::UnknownTargetField(*unknown));
        }

        Ok(Self {
            source: source.clone(),
            target: target.clone(),
            rewrites_by_source,
            passthrough,
        })
    }

    fn transport_state(
        &self,
        source_state: &DatabaseState,
        registry: &SemanticRegistry,
    ) -> Result<DatabaseState, TransportError> {
        let mut model = FiniteModel {
            carriers: source_state.model.carriers.clone(),
            fields: BTreeMap::new().into(),
            relations: source_state.model.relations.clone(),
        };

        for (&(field, entity), value) in &source_state.model.fields {
            if self.passthrough.contains(&field) {
                model.fields.insert((field, entity), value.clone());
            }
            if let Some(rewrites) = self.rewrites_by_source.get(&field) {
                for rewrite in rewrites {
                    let transformed = rewrite
                        .transform
                        .evaluate(value)
                        .map_err(TransportError::TransformExecution)?;
                    model
                        .fields
                        .insert((rewrite.target_field, entity), transformed);
                }
            }
        }
        let state = DatabaseState {
            model,
            lifecycle: source_state.lifecycle.clone(),
        };
        kernel_validation::validate_state(&self.target, registry, &state)
            .map_err(TransportError::InvalidTarget)?;
        Ok(state)
    }

    pub fn transport_revision(
        &self,
        source: &kernel_revision::Revision,
        target_id: kernel_types::RevisionId,
        registry: &SemanticRegistry,
    ) -> Result<kernel_revision::Revision, TransportError> {
        if source.semantic_context() != &self.source {
            return Err(TransportError::SourceRevisionMismatch);
        }
        let state = self.transport_state(source.state(), registry)?;
        kernel_revision::Revision::build(target_id, &self.target, registry, state)
            .map_err(TransportError::InvalidRevision)
    }

    #[must_use]
    pub fn source(&self) -> &SemanticContext {
        &self.source
    }

    #[must_use]
    pub fn target(&self) -> &SemanticContext {
        &self.target
    }
}

/// One target field in a schema migration.
///
/// `source_fields` are assembled into a product keyed by their semantic IDs and
/// passed to `transform`. An empty list supplies an empty product, which makes
/// constant/default field creation explicit. Multiple targets may read the same
/// source coordinates (split), and one target may read multiple source
/// coordinates (merge). Source fields not referenced by the target schema are
/// naturally dropped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MigrationFieldRewrite {
    pub source_fields: Vec<kernel_types::SemanticId>,
    pub target_field: kernel_types::SemanticId,
    pub transform: ExactQuery,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PreparedMigrationFieldRewrite {
    owner: kernel_types::SemanticId,
    source_fields: Vec<kernel_types::SemanticId>,
    target_field: kernel_types::SemanticId,
    transform: ExactQuery,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MigrationColumnRewrite {
    pub source_columns: Vec<kernel_types::SemanticId>,
    pub target_column: kernel_types::SemanticId,
    pub transform: ExactQuery,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MigrationRowRewrite {
    pub source_relation: kernel_types::SemanticId,
    pub target_relation: kernel_types::SemanticId,
    pub columns: Vec<MigrationColumnRewrite>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MigrationRelationRewrite {
    Query(RelationRewrite),
    Rows(MigrationRowRewrite),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PreparedMigrationColumnRewrite {
    target_column: kernel_types::SemanticId,
    source_columns: Vec<(kernel_types::SemanticId, usize)>,
    transform: ExactQuery,
}

/// Borrowed original verified RowLocal authority. Resolving takes one
/// catalog lookup per relation, not once for every migrated occurrence.
pub struct VerifiedRowLocalSlice1380<'a> {
    source: kernel_types::SemanticId,
    columns: &'a [PreparedMigrationColumnRewrite],
}

impl VerifiedRowLocalSlice1380<'_> {
    pub fn source_relation(&self) -> kernel_types::SemanticId {
        self.source
    }

    pub fn transform(
        &self,
        source_row: &[kernel_model::Value],
    ) -> Result<kernel_query::Row, TransportError> {
        let mut target = Vec::with_capacity(self.columns.len());
        for column in self.columns {
            // The DAG was checked against a sorted field map; repeated
            // source IDs have identical ordinals and are a single product
            // field. Keep their original preverified multiplicity in the
            // structural plan but never allocate a temporary tree per row.
            let distinct = usize::from(!column.source_columns.is_empty())
                + column
                    .source_columns
                    .windows(2)
                    .filter(|pair| pair[0].0 != pair[1].0)
                    .count();
            let mut fields = kernel_model::PayloadVec::with_capacity(distinct);
            for group in column.source_columns.chunk_by(|a, b| a.0 == b.0) {
                let (id, ordinal) = group[0];
                let value =
                    source_row
                        .get(ordinal)
                        .ok_or(TransportError::UnknownSourceMigrationColumn(
                            self.source,
                            id,
                        ))?;
                fields.push((id, value.clone()));
            }
            let product = kernel_model::ValueProduct::from_sorted_fields(fields)
                .expect("prepared source field order");
            target.push(
                column
                    .transform
                    .evaluate(&kernel_model::Value::Product(product))
                    .map_err(TransportError::TransformExecution)?,
            );
        }
        Ok(target)
    }
}

/// Exact current-schema write coordinates induced by a source relation-column
/// footprint through one verified row-local migration step.
///
/// This transports *required authority*, not grants. Callers must authorize
/// every returned target coordinate in the current world. General relational
/// rewrites remain fail-closed because a local source write can have
/// non-local output effects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MigrationRelationWriteFootprint {
    pub target_relation: kernel_types::SemanticId,
    pub target_columns: BTreeSet<kernel_types::SemanticId>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(
    clippy::large_enum_variant,
    reason = "Preserve inline state ownership without adding allocations."
)]
enum PreparedMigrationRelationRewrite {
    Query {
        rewrite: PreparedRelationRewrite,
        source_relations: BTreeSet<kernel_types::SemanticId>,
        bag_occurrence1462: Option<BagOccurrenceQuery1104>,
        initial_query_owner1510: kernel_types::SemanticId,
    },
    Rows {
        source_relation: kernel_types::SemanticId,
        target_relation: kernel_types::SemanticId,
        columns: Vec<PreparedMigrationColumnRewrite>,
    },
}

impl PreparedMigrationRelationRewrite {
    fn target1462(&self) -> kernel_types::SemanticId {
        match self {
            Self::Query { rewrite, .. } => rewrite.target_relation,
            Self::Rows {
                target_relation, ..
            } => *target_relation,
        }
    }
}

/// Source-ordered, occurrence-preserving partial or total Bag projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BagOccurrenceQuery1104 {
    source_relation: kernel_types::SemanticId,
    program: Arc<kernel_query::LinearIslandNormalForm>,
}
impl BagOccurrenceQuery1104 {
    pub fn source_relation(&self) -> kernel_types::SemanticId {
        self.source_relation
    }
    pub fn is_total(&self) -> bool {
        self.program.predicates().is_empty()
    }
    pub fn predicate_count(&self) -> usize {
        self.program.predicates().len()
    }
    pub fn accepted_projection1270(
        &self,
        row: &[Value],
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Result<Option<&[usize]>, RelQueryError> {
        self.program.accepted_projection1270(row, context, registry)
    }
    pub fn accepted_projection_cold1653(
        &self,
        row: &[Value],
        context: &SemanticContext,
        registry: &SemanticRegistry,
        work: &mut kernel_query::OccurrenceWork1105,
    ) -> Result<Option<&[usize]>, RelQueryError> {
        self.program
            .accepted_projection_cold1653(row, context, registry, work)
    }
    pub fn project(
        &self,
        row: &[Value],
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Result<Option<kernel_query::Row>, RelQueryError> {
        self.program.project_if_accepted(row, context, registry)
    }
}

/// One independently materializable target-relation slice of a verified
/// schema migration.
///
/// The coordinate is derived from the verified forward program; it is not a
/// second migration-progress journal. A storage layer can therefore retain a
/// source-epoch physical slice until this target relation is materialized,
/// then advance only that coordinate to native target representation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MigrationRelationSlice {
    /// Source and target relation definitions are identical. The same logical
    /// rows are valid under the target schema without rewriting bytes/values.
    Passthrough { relation: kernel_types::SemanticId },
    /// Every target row depends only on one source row from one relation.
    /// This is the preferred streaming/background rewrite primitive.
    RowLocal {
        source_relation: kernel_types::SemanticId,
        target_relation: kernel_types::SemanticId,
    },
    /// General deterministic relational rewrite. The exact source dependency
    /// set is explicit so a mixed-representation scheduler never needs to
    /// route through an opaque generic fallback.
    Query {
        target_relation: kernel_types::SemanticId,
        source_relations: BTreeSet<kernel_types::SemanticId>,
    },
}

/// Exact borrowed projection of the original prepared migration route.
#[derive(Debug, Clone, Copy)]
pub enum MigrationRelationSliceRef1462<'a> {
    Passthrough {
        relation: kernel_types::SemanticId,
    },
    RowLocal {
        source_relation: kernel_types::SemanticId,
        target_relation: kernel_types::SemanticId,
    },
    Query {
        target_relation: kernel_types::SemanticId,
        source_relations: &'a BTreeSet<kernel_types::SemanticId>,
    },
}
impl<'a> MigrationRelationSliceRef1462<'a> {
    pub fn dependencies(self) -> impl Iterator<Item = kernel_types::SemanticId> + 'a {
        let (one, many) = match self {
            Self::Passthrough { relation } => (Some(relation), None),
            Self::RowLocal {
                source_relation, ..
            } => (Some(source_relation), None),
            Self::Query {
                source_relations, ..
            } => (None, Some(source_relations)),
        };
        one.into_iter().chain(many.into_iter().flatten().copied())
    }
    fn into_owned1462(self) -> MigrationRelationSlice {
        match self {
            Self::Passthrough { relation } => MigrationRelationSlice::Passthrough { relation },
            Self::RowLocal {
                source_relation,
                target_relation,
            } => MigrationRelationSlice::RowLocal {
                source_relation,
                target_relation,
            },
            Self::Query {
                target_relation,
                source_relations,
            } => MigrationRelationSlice::Query {
                target_relation,
                source_relations: source_relations.clone(),
            },
        }
    }
}

/// Exact structural class of one source relation as an observation crosses a
/// verified schema migration.
///
/// `RowIdentity` is the metadata-only theorem used by maintained watches: the
/// already-maintained row payload and its Γ support remain valid verbatim.
/// `RowLocalStateTransform` is deliberately distinct.  The migration has an
/// exact pointwise row transform, but an already-materialized observation
/// state must change value domain and therefore cannot be rebound as metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObservationRelationTransport {
    RowIdentity {
        target_relation: kernel_types::SemanticId,
    },
    RowLocalStateTransform {
        target_relation: kernel_types::SemanticId,
    },
}

impl MigrationRelationSlice {
    #[must_use]
    pub const fn target_relation(&self) -> kernel_types::SemanticId {
        match self {
            Self::Passthrough { relation } => *relation,
            Self::RowLocal {
                target_relation, ..
            }
            | Self::Query {
                target_relation, ..
            } => *target_relation,
        }
    }

    #[must_use]
    pub fn source_relations(&self) -> BTreeSet<kernel_types::SemanticId> {
        match self {
            Self::Passthrough { relation } => BTreeSet::from([*relation]),
            Self::RowLocal {
                source_relation, ..
            } => BTreeSet::from([*source_relation]),
            Self::Query {
                source_relations, ..
            } => source_relations.clone(),
        }
    }
}

#[must_use]
pub const fn migration_column_input_id(
    column: kernel_types::SemanticId,
) -> kernel_types::SemanticId {
    column
}

/// Canonical serializable description of one deterministic schema migration.
///
/// The program carries only target semantics and deterministic rewrites. The
/// source world is supplied by the causal source revision when the program is
/// verified/replayed, so durable migration identity never needs a second full
/// target-state snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccessPolicyChangeKind {
    CapabilityAdded,
    CapabilityRemoved,
    CapabilityWidened,
    CapabilityNarrowed,
    CapabilityAuthorityShapeChanged,
    RoleAdded,
    RoleRemoved,
    RoleWidened,
    RoleNarrowed,
    RoleCompositionChanged,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessPolicyChange {
    subject: crate::AccessPolicySubject,
    kind: AccessPolicyChangeKind,
    affected_roles: BTreeSet<kernel_types::SemanticId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct AccessObservationFlow {
    role: kernel_types::SemanticId,
    source: kernel_schema::PermissionCoordinate,
    target: kernel_schema::PermissionCoordinate,
}

impl AccessObservationFlow {
    #[must_use]
    pub const fn role(&self) -> kernel_types::SemanticId {
        self.role
    }

    #[must_use]
    pub const fn source(&self) -> kernel_schema::PermissionCoordinate {
        self.source
    }

    #[must_use]
    pub const fn target(&self) -> kernel_schema::PermissionCoordinate {
        self.target
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct AccessDeclassificationEdge {
    role: kernel_types::SemanticId,
    target: kernel_schema::PermissionCoordinate,
}

impl AccessDeclassificationEdge {
    #[must_use]
    pub const fn role(&self) -> kernel_types::SemanticId {
        self.role
    }

    #[must_use]
    pub const fn target(&self) -> kernel_schema::PermissionCoordinate {
        self.target
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AccessNoninterferenceCertification {
    flows: Vec<AccessObservationFlow>,
    declassification_edges: Vec<AccessDeclassificationEdge>,
}

impl AccessNoninterferenceCertification {
    #[must_use]
    pub fn flows(&self) -> &[AccessObservationFlow] {
        &self.flows
    }

    #[must_use]
    pub fn declassification_edges(&self) -> &[AccessDeclassificationEdge] {
        &self.declassification_edges
    }

    #[must_use]
    pub fn is_noninterfering(&self) -> bool {
        self.declassification_edges.is_empty()
    }
}

impl AccessPolicyChange {
    #[must_use]
    pub const fn subject(&self) -> crate::AccessPolicySubject {
        self.subject
    }

    #[must_use]
    pub const fn kind(&self) -> AccessPolicyChangeKind {
        self.kind
    }

    #[must_use]
    pub const fn affected_roles(&self) -> &BTreeSet<kernel_types::SemanticId> {
        &self.affected_roles
    }
}

#[derive(Debug, Clone)]
pub struct SchemaMigrationProgram {
    target: std::sync::Arc<SemanticContext>,
    field_rewrites: Option<std::sync::Arc<Vec<MigrationFieldRewrite>>>,
    relation_rewrites: Option<std::sync::Arc<Vec<MigrationRelationRewrite>>>,
}
impl PartialEq for SchemaMigrationProgram {
    fn eq(&self, other: &Self) -> bool {
        fn same<T: PartialEq>(
            a: &Option<std::sync::Arc<Vec<T>>>,
            b: &Option<std::sync::Arc<Vec<T>>>,
        ) -> bool {
            match (a, b) {
                (None, None) => true,
                (Some(a), Some(b)) => std::sync::Arc::ptr_eq(a, b) || a.as_slice() == b.as_slice(),
                _ => false,
            }
        }
        (std::sync::Arc::ptr_eq(&self.target, &other.target)
            || self.target.as_ref() == other.target.as_ref())
            && same(&self.field_rewrites, &other.field_rewrites)
            && same(&self.relation_rewrites, &other.relation_rewrites)
    }
}
impl Eq for SchemaMigrationProgram {}

impl SchemaMigrationProgram {
    #[must_use]
    pub fn new(
        target: SemanticContext,
        field_rewrites: Vec<MigrationFieldRewrite>,
        relation_rewrites: Vec<MigrationRelationRewrite>,
    ) -> Self {
        // The user-supplied transport program is immutable. Receipt,
        // archive and epoch pins share these original allocations. Cold
        // decoders build independent owners and still compare full semantics.
        Self {
            target: std::sync::Arc::new(target),
            field_rewrites: (!field_rewrites.is_empty())
                .then(|| std::sync::Arc::new(field_rewrites)),
            relation_rewrites: (!relation_rewrites.is_empty())
                .then(|| std::sync::Arc::new(relation_rewrites)),
        }
    }

    #[must_use]
    pub fn target(&self) -> &SemanticContext {
        &self.target
    }

    #[must_use]
    pub fn field_rewrites(&self) -> &[MigrationFieldRewrite] {
        self.field_rewrites.as_deref().map_or(&[], Vec::as_slice)
    }

    #[must_use]
    pub fn relation_rewrites(&self) -> &[MigrationRelationRewrite] {
        self.relation_rewrites.as_deref().map_or(&[], Vec::as_slice)
    }

    pub fn verify(
        &self,
        source: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Result<SchemaMigrationTransport, TransportError> {
        SchemaMigrationTransport::verify(
            source,
            &self.target,
            registry,
            self.field_rewrites().to_vec(),
            self.relation_rewrites().to_vec(),
        )
    }
}

/// Verified one-step structural data migration between two schema revisions.
///
/// Unlike `TypedFieldTransport`/`TypedRelationTransport`, this transport may
/// change fields and relations in the same atomic step. The migration is still
/// deliberately conservative about entity/type/lifecycle structure: those
/// coordinates must remain definitionally equal. Frontends can therefore
/// compile rename, conversion, split, merge, create/default and drop operations
/// into one deterministic kernel object without embedding host callbacks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaMigrationTransport {
    source: SemanticContext,
    target: SemanticContext,
    field_rewrites: Vec<PreparedMigrationFieldRewrite>,
    field_passthrough: BTreeSet<kernel_types::SemanticId>,
    /// Derived only; `None` marks an ambiguous or non-unary dependency.
    sparse_inverse_field_index: BTreeMap<kernel_types::SemanticId, Option<usize>>,
    field_dependents_i0002: BTreeMap<kernel_types::SemanticId, Vec<usize>>,
    field_owner_rewrites_i0002: BTreeMap<kernel_types::SemanticId, Vec<usize>>,
    field_literal_refs_i0003: kernel_model::PayloadVec<(EntityId, kernel_types::SemanticId, usize)>,
    field_literal_entity_refs_i0008: kernel_model::PayloadVec<(EntityId, usize)>,
    relation_rewrites: Vec<PreparedMigrationRelationRewrite>,
    relation_passthrough: BTreeSet<kernel_types::SemanticId>,
    access_policy_changes: Vec<AccessPolicyChange>,
    // Formed once with the verified immutable program, never in retry/fence.
    migration_incidence1410: Option<Arc<kernel_revision::OwnedMigrationIncidence1410>>,
}

fn visit_migration_literals_i0007(
    expr: &kernel_query::Expr,
    visit: &mut impl FnMut(&kernel_model::Value),
) {
    use kernel_query::Expr;
    match expr {
        Expr::Input => {}
        Expr::Const(value) | Expr::TypedConst { value, .. } => visit(value),
        Expr::ProductField { input, .. }
        | Expr::WidenSum { input, .. }
        | Expr::SeqLength(input)
        | Expr::SeqSumI64(input)
        | Expr::I64ToF64(input) => visit_migration_literals_i0007(input, visit),
        Expr::AddI64(a, b) => {
            visit_migration_literals_i0007(a, visit);
            visit_migration_literals_i0007(b, visit);
        }
        Expr::If {
            condition,
            when_true,
            when_false,
        } => {
            visit_migration_literals_i0007(condition, visit);
            visit_migration_literals_i0007(when_true, visit);
            visit_migration_literals_i0007(when_false, visit);
        }
    }
}

/// One verified current-world bridge from a source schema language into the
/// authoritative target schema. The bridge contains no source data and never
/// revives the source schema as a live database world.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaBridge {
    transport: Arc<SchemaMigrationTransport>,
}

fn access_effective_capabilities(
    access: &kernel_schema::SchemaAccess,
    role: kernel_types::SemanticId,
) -> BTreeSet<kernel_types::SemanticId> {
    fn collect(
        access: &kernel_schema::SchemaAccess,
        role: kernel_types::SemanticId,
        visiting: &mut BTreeSet<kernel_types::SemanticId>,
        out: &mut BTreeSet<kernel_types::SemanticId>,
    ) {
        if !visiting.insert(role) {
            return;
        }
        if let Some(def) = access.roles.get(&role) {
            out.extend(def.capabilities.iter().copied());
            for included in &def.includes {
                collect(access, *included, visiting, out);
            }
        }
        visiting.remove(&role);
    }
    let mut out = BTreeSet::new();
    collect(access, role, &mut BTreeSet::new(), &mut out);
    out
}

fn access_roles_using_capability(
    access: &kernel_schema::SchemaAccess,
    capability: kernel_types::SemanticId,
) -> BTreeSet<kernel_types::SemanticId> {
    access
        .roles
        .keys()
        .copied()
        .filter(|role| access_effective_capabilities(access, *role).contains(&capability))
        .collect()
}

fn access_roles_including_role(
    access: &kernel_schema::SchemaAccess,
    changed_role: kernel_types::SemanticId,
) -> BTreeSet<kernel_types::SemanticId> {
    fn includes(
        access: &kernel_schema::SchemaAccess,
        role: kernel_types::SemanticId,
        target: kernel_types::SemanticId,
        visiting: &mut BTreeSet<kernel_types::SemanticId>,
    ) -> bool {
        if role == target {
            return true;
        }
        if !visiting.insert(role) {
            return false;
        }
        let result = access.roles.get(&role).is_some_and(|def| {
            def.includes
                .iter()
                .copied()
                .any(|included| includes(access, included, target, visiting))
        });
        visiting.remove(&role);
        result
    }
    access
        .roles
        .keys()
        .copied()
        .filter(|role| includes(access, *role, changed_role, &mut BTreeSet::new()))
        .collect()
}

fn classify_access_capability_change(
    bridge: &SchemaBridge,
    source: &kernel_schema::SchemaAccess,
    target: &kernel_schema::SchemaAccess,
    id: kernel_types::SemanticId,
) -> Option<AccessPolicyChangeKind> {
    let (Some(source_capability), Some(target_capability)) =
        (source.capabilities.get(&id), target.capabilities.get(&id))
    else {
        return if source.capabilities.contains_key(&id) {
            Some(AccessPolicyChangeKind::CapabilityRemoved)
        } else {
            Some(AccessPolicyChangeKind::CapabilityAdded)
        };
    };
    let Ok(transported) = source_capability
        .permissions
        .iter()
        .copied()
        .map(|permission| bridge.transport_access_permission_exact(permission))
        .collect::<Result<BTreeSet<_>, _>>()
    else {
        return Some(AccessPolicyChangeKind::CapabilityAuthorityShapeChanged);
    };
    if transported == target_capability.permissions {
        None
    } else if transported.is_subset(&target_capability.permissions) {
        Some(AccessPolicyChangeKind::CapabilityWidened)
    } else if target_capability.permissions.is_subset(&transported) {
        Some(AccessPolicyChangeKind::CapabilityNarrowed)
    } else {
        Some(AccessPolicyChangeKind::CapabilityAuthorityShapeChanged)
    }
}

fn classify_access_role_change(
    source: &kernel_schema::SchemaAccess,
    target: &kernel_schema::SchemaAccess,
    id: kernel_types::SemanticId,
) -> Option<AccessPolicyChangeKind> {
    let (Some(source_role), Some(target_role)) = (source.roles.get(&id), target.roles.get(&id))
    else {
        return if source.roles.contains_key(&id) {
            Some(AccessPolicyChangeKind::RoleRemoved)
        } else {
            Some(AccessPolicyChangeKind::RoleAdded)
        };
    };
    if source_role == target_role {
        return None;
    }
    let source_effective = access_effective_capabilities(source, id);
    let target_effective = access_effective_capabilities(target, id);
    if source_effective != target_effective && source_effective.is_subset(&target_effective) {
        Some(AccessPolicyChangeKind::RoleWidened)
    } else if source_effective != target_effective && target_effective.is_subset(&source_effective)
    {
        Some(AccessPolicyChangeKind::RoleNarrowed)
    } else {
        Some(AccessPolicyChangeKind::RoleCompositionChanged)
    }
}

impl SchemaBridge {
    #[must_use]
    pub fn from_verified_transport(transport: SchemaMigrationTransport) -> Self {
        Self {
            transport: Arc::new(transport),
        }
    }

    #[must_use]
    pub fn from_shared_verified_transport(transport: Arc<SchemaMigrationTransport>) -> Self {
        Self { transport }
    }

    #[must_use]
    pub fn shared_verified_transport(&self) -> Arc<SchemaMigrationTransport> {
        Arc::clone(&self.transport)
    }

    pub fn verify(
        program: &SchemaMigrationProgram,
        source: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Result<Self, TransportError> {
        Ok(Self::from_verified_transport(
            program.verify(source, registry)?,
        ))
    }

    #[must_use]
    pub fn source(&self) -> &SemanticContext {
        &self.transport.source
    }

    #[must_use]
    pub fn target(&self) -> &SemanticContext {
        &self.transport.target
    }

    /// Compiles one source-language relational read directly into the target
    /// semantic world when every scanned relation has exact row identity.
    /// Operator structure and result type are preserved; value-changing,
    /// fan-in/fan-out and global rewrites fail closed.
    pub fn compile_read_exact(
        &self,
        source_query: &RelExpr,
        registry: &SemanticRegistry,
    ) -> Result<RelExpr, TransportError> {
        let source_type = source_query
            .typecheck(&self.transport.source, registry)
            .map_err(TransportError::RelationTransformType)?;
        let mut relation_map = BTreeMap::new();
        let mut targets = BTreeSet::new();
        for source_relation in source_query.scan_relations() {
            let target_relation = match self
                .transport
                .classify_observation_relation_transport_exact(source_relation)?
            {
                ObservationRelationTransport::RowIdentity { target_relation } => target_relation,
                ObservationRelationTransport::RowLocalStateTransform { .. } => {
                    return Err(TransportError::UnrepresentableReadRelation(source_relation));
                }
            };
            if !targets.insert(target_relation) {
                return Err(TransportError::AliasedReadTarget(target_relation));
            }
            relation_map.insert(source_relation, target_relation);
        }
        let target_query = source_query
            .retarget_scan_relations_exact(&relation_map)
            .map_err(TransportError::RelationTransformType)?;
        let target_type = target_query
            .typecheck(&self.transport.target, registry)
            .map_err(TransportError::RelationTransformType)?;
        if target_type != source_type {
            return Err(TransportError::ReadResultTypeMismatch);
        }
        Ok(target_query)
    }

    pub fn transport_relation_delta_exact(
        &self,
        source_relation: kernel_types::SemanticId,
        delta: &RelationDelta,
        registry: &SemanticRegistry,
    ) -> Result<Vec<(kernel_types::SemanticId, RelationDelta)>, TransportError> {
        self.transport
            .transport_relation_delta_exact(source_relation, delta, registry)
    }

    pub fn transport_relation_write_footprint_exact(
        &self,
        source_relation: kernel_types::SemanticId,
        source_columns: &BTreeSet<kernel_types::SemanticId>,
    ) -> Result<Vec<MigrationRelationWriteFootprint>, TransportError> {
        self.transport
            .transport_relation_write_footprint_exact(source_relation, source_columns)
    }

    /// Returns the target relation coordinate only when the row representation
    /// itself survives this migration unchanged. This is the exact coordinate
    /// law used by bridged typed Context mutation lowering; row-local value
    /// transforms remain unrepresentable for direct old-language mutation.
    pub fn transport_relation_identity_exact(
        &self,
        source_relation: kernel_types::SemanticId,
    ) -> Result<kernel_types::SemanticId, TransportError> {
        self.transport
            .transport_observation_relation_identity_exact(source_relation)
    }

    /// Transports an object only when its relation remains row-identity,
    /// including the identity ordinal, and its entity kind is unchanged.
    pub fn transport_object_exact(
        &self,
        source_relation: kernel_types::SemanticId,
    ) -> Result<kernel_schema::ObjectDef, TransportError> {
        let source_schema = &self.transport.source.schema;
        let target_schema = &self.transport.target.schema;
        let source = source_schema
            .object(source_relation)
            .ok_or(TransportError::UnrepresentableObject(source_relation))?;
        let target_relation = self.transport_relation_identity_exact(source_relation)?;
        let target = target_schema
            .object(target_relation)
            .ok_or(TransportError::UnrepresentableObject(source_relation))?;
        let source_position = source_schema
            .relation_column_ids(source_relation)
            .and_then(|columns| columns.iter().position(|id| *id == source.identity_column));
        let target_position = target_schema
            .relation_column_ids(target_relation)
            .and_then(|columns| columns.iter().position(|id| *id == target.identity_column));
        if source.entity_type != target.entity_type
            || source_position.is_none()
            || source_position != target_position
        {
            return Err(TransportError::UnrepresentableObject(source_relation));
        }
        Ok(target.clone())
    }

    /// Transports one schema-owned exclusive-ownership contract only when
    /// relationship row identity, target object relation identity and orphan
    /// policy are all preserved by the verified migration.
    pub fn transport_owned_relationship_exact(
        &self,
        source_relation: kernel_types::SemanticId,
    ) -> Result<kernel_schema::OwnedRelationshipDef, TransportError> {
        let source = self
            .transport
            .source
            .schema
            .owned_relationship(source_relation)
            .ok_or(TransportError::UnrepresentableOwnedRelationship(
                source_relation,
            ))?;
        let target_relation = self.transport_relation_identity_exact(source.relation)?;
        let target_object_relation =
            self.transport_relation_identity_exact(source.target_relation)?;
        let source_schema = &self.transport.source.schema;
        if let Some(edge) = source_schema.relation(source.relation) {
            use kernel_schema::{ScalarType, TypeExpr};
            if let [
                TypeExpr::Scalar(ScalarType::HistoricalEntityId(owner_type)),
                TypeExpr::Scalar(ScalarType::HistoricalEntityId(target_type)),
                TypeExpr::Scalar(ScalarType::LiveEntityRef(owner_live)),
                TypeExpr::Scalar(ScalarType::LiveEntityRef(target_live)),
            ] = edge.columns.as_slice()
            {
                if owner_type == owner_live && target_type == target_live {
                    let owner = source_schema
                        .objects()
                        .find(|object| object.entity_type == *owner_type)
                        .ok_or(TransportError::UnrepresentableOwnedRelationship(
                            source_relation,
                        ))?;
                    let transported_owner = self.transport_object_exact(owner.relation)?;
                    if transported_owner.entity_type != *owner_type {
                        return Err(TransportError::UnrepresentableOwnedRelationship(
                            source_relation,
                        ));
                    }
                    let target = source_schema
                        .object(source.target_relation)
                        .filter(|object| object.entity_type == *target_type)
                        .ok_or(TransportError::UnrepresentableOwnedRelationship(
                            source_relation,
                        ))?;
                    self.transport_object_exact(target.relation)?;
                }
            }
        }
        if source_schema.object(source.target_relation).is_some() {
            self.transport_object_exact(source.target_relation)?;
        }
        let target = self
            .transport
            .target
            .schema
            .owned_relationship(target_relation)
            .ok_or(TransportError::UnrepresentableOwnedRelationship(
                source_relation,
            ))?;
        let source_column = source_schema
            .relation_column_ordinal(source.relation, source.target_column)
            .ok_or(TransportError::UnrepresentableOwnedRelationship(
                source_relation,
            ))?;
        let target_column = self
            .transport
            .target
            .schema
            .relation_column_ordinal(target.relation, target.target_column)
            .ok_or(TransportError::UnrepresentableOwnedRelationship(
                source_relation,
            ))?;
        if target.target_relation != target_object_relation
            || source_column != target_column
            || target.orphan_policy != source.orphan_policy
        {
            return Err(TransportError::UnrepresentableOwnedRelationship(
                source_relation,
            ));
        }
        Ok(target.clone())
    }

    /// Transports a permission coordinate together with its semantic authority.
    /// Lifecycle grants require exactly the same object/ownership witness as
    /// the corresponding mutation; a row-identity relation alone is insufficient.
    pub fn transport_access_permission_exact(
        &self,
        permission: kernel_schema::PermissionCoordinate,
    ) -> Result<kernel_schema::PermissionCoordinate, TransportError> {
        use kernel_schema::PermissionCoordinate as P;
        Ok(match permission {
            P::ReadRelation { relation } => P::ReadRelation {
                relation: self.transport_relation_identity_exact(relation)?,
            },
            P::WriteRelation { relation } => P::WriteRelation {
                relation: self.transport_relation_identity_exact(relation)?,
            },
            P::CreateObject { relation } => P::CreateObject {
                relation: self.transport_object_exact(relation)?.relation,
            },
            P::DeleteObject { relation } => P::DeleteObject {
                relation: self.transport_object_exact(relation)?.relation,
            },
            P::AttachRelationship { relation } => P::AttachRelationship {
                relation: self.transport_owned_relationship_exact(relation)?.relation,
            },
            P::DetachRelationship { relation } => P::DetachRelationship {
                relation: self.transport_owned_relationship_exact(relation)?.relation,
            },
            P::MoveRelationship { relation } => P::MoveRelationship {
                relation: self.transport_owned_relationship_exact(relation)?.relation,
            },
            P::ReadField { relation, column } => P::ReadField {
                relation: self.transport_relation_identity_exact(relation)?,
                column: self.transport_field_identity_exact(column)?,
            },
            P::WriteField { relation, column } => P::WriteField {
                relation: self.transport_relation_identity_exact(relation)?,
                column: self.transport_field_identity_exact(column)?,
            },
            other => other,
        })
    }
}

impl SchemaBridge {
    fn schema_access_changes(&self) -> Vec<AccessPolicyChange> {
        let source = self.transport.source.schema.schema_access();
        let target = self.transport.target.schema.schema_access();
        let mut changes = Vec::new();
        let capability_ids: BTreeSet<_> = source
            .capabilities
            .keys()
            .chain(target.capabilities.keys())
            .copied()
            .collect();
        for id in capability_ids {
            if let Some(kind) = classify_access_capability_change(self, source, target, id) {
                let mut affected_roles = access_roles_using_capability(source, id);
                affected_roles.extend(access_roles_using_capability(target, id));
                changes.push(AccessPolicyChange {
                    subject: crate::AccessPolicySubject::Capability(id),
                    kind,
                    affected_roles,
                });
            }
        }
        let role_ids: BTreeSet<_> = source
            .roles
            .keys()
            .chain(target.roles.keys())
            .copied()
            .collect();
        for id in role_ids {
            if let Some(kind) = classify_access_role_change(source, target, id) {
                let mut affected_roles = access_roles_including_role(source, id);
                affected_roles.extend(access_roles_including_role(target, id));
                affected_roles.insert(id);
                changes.push(AccessPolicyChange {
                    subject: crate::AccessPolicySubject::Role(id),
                    kind,
                    affected_roles,
                });
            }
        }
        changes
    }

    pub fn transport_field_identity_exact(
        &self,
        source_field: kernel_types::SemanticId,
    ) -> Result<kernel_types::SemanticId, TransportError> {
        let source_def = self
            .transport
            .source
            .schema
            .field(source_field)
            .ok_or(TransportError::UnknownSourceField(source_field))?;
        if self.transport.field_passthrough.contains(&source_field) {
            return Ok(source_field);
        }

        let mut target = None;
        for rewrite in &self.transport.field_rewrites {
            if rewrite.source_fields.as_slice() != [source_field] {
                continue;
            }
            let exact_identity = rewrite.transform.root()
                == &(kernel_query::Expr::ProductField {
                    input: Box::new(kernel_query::Expr::Input),
                    field: source_field,
                });
            let target_def = self
                .transport
                .target
                .schema
                .field(rewrite.target_field)
                .ok_or(TransportError::UnknownTargetField(rewrite.target_field))?;
            if !exact_identity
                || source_def.owner != target_def.owner
                || source_def.value != target_def.value
                || target.replace(rewrite.target_field).is_some()
            {
                return Err(TransportError::UnrepresentableSourceFieldDependency(
                    source_field,
                ));
            }
        }
        target.ok_or(TransportError::UnrepresentableSourceFieldDependency(
            source_field,
        ))
    }
}

impl SchemaMigrationTransport {
    pub fn verify(
        source: &SemanticContext,
        target: &SemanticContext,
        registry: &SemanticRegistry,
        field_rewrites: Vec<MigrationFieldRewrite>,
        relation_rewrites: Vec<MigrationRelationRewrite>,
    ) -> Result<Self, TransportError> {
        Self::verify_transport(source, target, registry, field_rewrites, relation_rewrites)
    }

    #[allow(
        clippy::too_many_lines,
        reason = "Keep the complete operator or protocol case analysis together."
    )]
    fn verify_transport(
        source: &SemanticContext,
        target: &SemanticContext,
        registry: &SemanticRegistry,
        field_rewrites: Vec<MigrationFieldRewrite>,
        relation_rewrites: Vec<MigrationRelationRewrite>,
    ) -> Result<Self, TransportError> {
        registry
            .validate_context(source)
            .map_err(TransportError::SourceSemantics)?;
        registry
            .validate_context(target)
            .map_err(TransportError::TargetSemantics)?;
        if !source
            .schema
            .migration_membership_equivalent_i0010(&target.schema)
        {
            return Err(TransportError::UnsupportedStructuralChange);
        }

        let mut fields_by_target = BTreeMap::new();
        for rewrite in field_rewrites {
            let target = rewrite.target_field;
            if fields_by_target.insert(target, rewrite).is_some() {
                return Err(TransportError::DuplicateTargetField(target));
            }
        }

        let mut field_passthrough = BTreeSet::new();
        let mut prepared_fields = Vec::new();
        for target_field in target.schema.fields() {
            if source.schema.field(target_field.id) == Some(target_field) {
                if fields_by_target.contains_key(&target_field.id) {
                    return Err(TransportError::RewriteTargetsPassthroughField(
                        target_field.id,
                    ));
                }
                field_passthrough.insert(target_field.id);
                continue;
            }

            let rewrite = fields_by_target
                .get(&target_field.id)
                .ok_or(TransportError::UnknownTargetField(target_field.id))?;
            let mut source_types = BTreeMap::new();
            for source_field_id in &rewrite.source_fields {
                let source_field = source
                    .schema
                    .field(*source_field_id)
                    .ok_or(TransportError::UnknownSourceField(*source_field_id))?;
                if source_field.owner != target_field.owner {
                    return Err(TransportError::MigrationFieldOwnerMismatch(
                        *source_field_id,
                    ));
                }
                if source_types
                    .insert(*source_field_id, source_field.value.clone())
                    .is_some()
                {
                    return Err(TransportError::DuplicateMigrationSourceField(
                        *source_field_id,
                    ));
                }
            }
            let input = kernel_schema::TypeExpr::Product(source_types);
            let result = rewrite
                .transform
                .typecheck(&input)
                .map_err(TransportError::TransformType)?;
            if result != target_field.value {
                return Err(TransportError::TransformType(QueryTypeError::TypeMismatch));
            }
            prepared_fields.push(PreparedMigrationFieldRewrite {
                owner: target_field.owner,
                source_fields: rewrite.source_fields.clone(),
                target_field: target_field.id,
                transform: rewrite.transform.clone(),
            });
        }
        let known_target_fields: BTreeSet<_> =
            target.schema.fields().map(|field| field.id).collect();
        if let Some(unknown) = fields_by_target
            .keys()
            .find(|field| !known_target_fields.contains(field))
        {
            return Err(TransportError::UnknownTargetField(*unknown));
        }

        let mut relations_by_target = BTreeMap::new();
        for rewrite in relation_rewrites {
            let target = match &rewrite {
                MigrationRelationRewrite::Query(rewrite) => rewrite.target_relation,
                MigrationRelationRewrite::Rows(rewrite) => rewrite.target_relation,
            };
            if relations_by_target.insert(target, rewrite).is_some() {
                return Err(TransportError::DuplicateTargetRelation(target));
            }
        }
        let mut relation_passthrough = BTreeSet::new();
        let mut prepared_relations = Vec::new();
        // One exact comparison index during verified program formation.
        // Never hash an expression or build a duplicate forest owner during
        // physical bootstrap/retirement. Target iteration is semantic-id order.
        let mut query_owners =
            std::collections::HashMap::<&RelExpr, kernel_types::SemanticId>::new();
        for target_relation in target.schema.relations() {
            let relation_definition_unchanged =
                source.schema.relation(target_relation.id) == Some(target_relation);
            let relation_column_identity_unchanged =
                source.schema.relation_column_ids(target_relation.id)
                    == target.schema.relation_column_ids(target_relation.id);
            if relation_definition_unchanged && relation_column_identity_unchanged {
                if relations_by_target.contains_key(&target_relation.id) {
                    return Err(TransportError::RewriteTargetsPassthroughRelation(
                        target_relation.id,
                    ));
                }
                relation_passthrough.insert(target_relation.id);
                continue;
            }
            let rewrite = relations_by_target
                .get(&target_relation.id)
                .ok_or(TransportError::UnknownTargetRelation(target_relation.id))?;
            match rewrite {
                MigrationRelationRewrite::Query(rewrite) => {
                    let initial_query_owner1510 = *query_owners
                        .entry(&rewrite.transform)
                        .or_insert(target_relation.id);
                    let source_relations = rewrite.transform.scan_relations();
                    let prepared = rewrite
                        .transform
                        .prepare(source, registry)
                        .map_err(TransportError::RelationTransformType)?;
                    if prepared.result_type().columns != target_relation.columns
                        || prepared.result_type().semantics != target_relation.semantics
                    {
                        return Err(TransportError::RelationTransformType(
                            RelQueryError::TypeMismatch,
                        ));
                    }
                    let bag_occurrence1462 =
                        if matches!(
                            prepared.result_type().semantics,
                            kernel_schema::RelationSemantics::Bag { .. }
                        ) {
                            kernel_query::LinearIslandNormalForm::compile_bag_occurrence1104(
                                prepared.expression(),
                                source,
                            )
                            .filter(|(origin, _)| {
                                source.schema.relation(*origin).is_some_and(|r| {
                                    r.columns.iter().all(|ty| ty.validate().is_ok())
                                }) && target_relation
                                    .columns
                                    .iter()
                                    .all(|ty| ty.validate().is_ok())
                            })
                            .map(|(source_relation, program)| BagOccurrenceQuery1104 {
                                source_relation,
                                program: Arc::new(program),
                            })
                        } else {
                            None
                        };
                    prepared_relations.push(PreparedMigrationRelationRewrite::Query {
                        rewrite: PreparedRelationRewrite {
                            target_relation: target_relation.id,
                            transform: prepared,
                        },
                        source_relations,
                        bag_occurrence1462,
                        initial_query_owner1510,
                    });
                }
                MigrationRelationRewrite::Rows(rewrite) => {
                    let source_relation = source.schema.relation(rewrite.source_relation).ok_or(
                        TransportError::UnknownSourceRelation(rewrite.source_relation),
                    )?;
                    let target_column_ids =
                        target
                            .schema
                            .relation_column_ids(target_relation.id)
                            .ok_or(TransportError::UnknownTargetRelation(target_relation.id))?;
                    let mut by_target_column = BTreeMap::new();
                    for column in &rewrite.columns {
                        if target
                            .schema
                            .relation_column_ordinal(target_relation.id, column.target_column)
                            .is_none()
                        {
                            return Err(TransportError::MissingTargetMigrationColumn(
                                target_relation.id,
                                column.target_column,
                            ));
                        }
                        if by_target_column
                            .insert(column.target_column, column)
                            .is_some()
                        {
                            return Err(TransportError::DuplicateTargetMigrationColumn(
                                target_relation.id,
                                column.target_column,
                            ));
                        }
                    }
                    let mut prepared_columns = Vec::with_capacity(target_relation.columns.len());
                    for (target_ordinal, target_column_id) in
                        target_column_ids.iter().copied().enumerate()
                    {
                        let column = by_target_column.get(&target_column_id).ok_or(
                            TransportError::MissingTargetMigrationColumn(
                                target_relation.id,
                                target_column_id,
                            ),
                        )?;
                        let mut input_fields = BTreeMap::new();
                        let mut source_columns = Vec::with_capacity(column.source_columns.len());
                        for source_column_id in &column.source_columns {
                            let source_ordinal = source
                                .schema
                                .relation_column_ordinal(rewrite.source_relation, *source_column_id)
                                .ok_or(TransportError::UnknownSourceMigrationColumn(
                                    rewrite.source_relation,
                                    *source_column_id,
                                ))?;
                            let source_ty = &source_relation.columns[source_ordinal];
                            input_fields.insert(*source_column_id, source_ty.clone());
                            source_columns.push((*source_column_id, source_ordinal));
                        }
                        let result = column
                            .transform
                            .typecheck(&kernel_schema::TypeExpr::Product(input_fields))
                            .map_err(TransportError::TransformType)?;
                        if result != target_relation.columns[target_ordinal] {
                            return Err(TransportError::TransformType(
                                QueryTypeError::TypeMismatch,
                            ));
                        }
                        source_columns.sort_unstable_by_key(|(id, _)| *id);
                        prepared_columns.push(PreparedMigrationColumnRewrite {
                            target_column: target_column_id,
                            source_columns,
                            transform: column.transform.clone(),
                        });
                    }
                    prepared_relations.push(PreparedMigrationRelationRewrite::Rows {
                        source_relation: rewrite.source_relation,
                        target_relation: rewrite.target_relation,
                        columns: prepared_columns,
                    });
                }
            }
        }
        let known_target_relations: BTreeSet<_> = target
            .schema
            .relations()
            .map(|relation| relation.id)
            .collect();
        if let Some(unknown) = relations_by_target
            .keys()
            .find(|relation| !known_target_relations.contains(relation))
        {
            return Err(TransportError::UnknownTargetRelation(*unknown));
        }

        let mut sparse_inverse_field_index = BTreeMap::new();
        let mut field_dependents_i0002 = BTreeMap::<_, Vec<usize>>::new();
        let mut field_owner_rewrites_i0002 = BTreeMap::<_, Vec<usize>>::new();
        let mut field_literal_refs_i0003 = Vec::new();
        let mut field_literal_entity_refs_i0008 = Vec::new();
        for (index, rewrite) in prepared_fields.iter().enumerate() {
            for actual in source.schema.subtype_closure().descendants(rewrite.owner) {
                field_owner_rewrites_i0002
                    .entry(actual)
                    .or_default()
                    .push(index);
            }
            visit_migration_literals_i0007(rewrite.transform.root(), &mut |value| {
                value.visit_typed_live_refs_i0003(&mut |kind, entity| {
                    field_literal_refs_i0003.push((entity, kind, index))
                });
                value.visit_entity_reference_ids(&mut |entity| {
                    field_literal_entity_refs_i0008.push((entity, index))
                });
            });
            for source_field in &rewrite.source_fields {
                field_dependents_i0002
                    .entry(*source_field)
                    .or_default()
                    .push(index);
                let unary = (rewrite.source_fields.len() == 1
                    && !field_passthrough.contains(source_field))
                .then_some(index);
                use std::collections::btree_map::Entry;
                match sparse_inverse_field_index.entry(*source_field) {
                    Entry::Vacant(entry) => {
                        entry.insert(unary);
                    }
                    Entry::Occupied(mut entry) => {
                        entry.insert(None);
                    }
                }
            }
        }
        field_literal_refs_i0003.sort_unstable();
        field_literal_refs_i0003.dedup();
        field_literal_entity_refs_i0008.sort_unstable();
        field_literal_entity_refs_i0008.dedup();
        debug_assert!(
            prepared_relations
                .windows(2)
                .all(|pair| pair[0].target1462() < pair[1].target1462())
        );
        let mut transport = Self {
            source: source.clone(),
            target: target.clone(),
            field_rewrites: prepared_fields,
            field_passthrough,
            sparse_inverse_field_index,
            field_dependents_i0002,
            field_owner_rewrites_i0002,
            field_literal_refs_i0003: field_literal_refs_i0003.into(),
            field_literal_entity_refs_i0008: field_literal_entity_refs_i0008.into(),
            relation_rewrites: prepared_relations,
            relation_passthrough,
            access_policy_changes: Vec::new(),
            migration_incidence1410: None,
        };
        transport.migration_incidence1410 = transport
            .form_migration_incidence1410()
            .map(|certificate| Arc::new(certificate.into_owned1410()));
        let bridge = SchemaBridge::from_verified_transport(transport.clone());
        transport.access_policy_changes = bridge.schema_access_changes();
        Ok(transport)
    }

    #[must_use]
    pub fn access_policy_changes(&self) -> &[AccessPolicyChange] {
        &self.access_policy_changes
    }

    /// Proves the client-role observation factorization
    /// `View_target(role) ∘ M = F_role ∘ View_source(role)` at the exact
    /// permission-coordinate boundary. Every target observation without an
    /// exact transported source observation is returned as a declassification
    /// edge instead of being hidden inside a coarse policy-change category.
    #[must_use]
    pub fn certify_access_noninterference(&self) -> AccessNoninterferenceCertification {
        fn is_observation(permission: kernel_schema::PermissionCoordinate) -> bool {
            use kernel_schema::PermissionCoordinate as P;
            matches!(
                permission,
                P::ModelRead
                    | P::ReadRelation { .. }
                    | P::ReadField { .. }
                    | P::HistoricalRead
                    | P::HistoryRead
                    | P::Watch
            )
        }

        let source_access = self.source.schema.schema_access();
        let target_access = self.target.schema.schema_access();
        let mut flows = BTreeSet::new();
        let mut declassification_edges = BTreeSet::new();

        for role in target_access.roles.keys().copied() {
            let target_permissions = self
                .target
                .schema
                .resolve_access_roles([role])
                .unwrap_or_default();
            let source_permissions = if source_access.roles.contains_key(&role) {
                self.source
                    .schema
                    .resolve_access_roles([role])
                    .unwrap_or_default()
            } else {
                BTreeSet::new()
            };

            let mut transported = BTreeMap::new();
            for source_permission in source_permissions
                .into_iter()
                .filter(|p| is_observation(*p))
            {
                if let Ok(target_permission) = (SchemaBridge::from_verified_transport(self.clone()))
                    .transport_access_permission_exact(source_permission)
                {
                    transported
                        .entry(target_permission)
                        .or_insert(source_permission);
                }
            }

            for target_permission in target_permissions
                .into_iter()
                .filter(|p| is_observation(*p))
            {
                if let Some(source_permission) = transported.get(&target_permission).copied() {
                    flows.insert(AccessObservationFlow {
                        role,
                        source: source_permission,
                        target: target_permission,
                    });
                } else {
                    declassification_edges.insert(AccessDeclassificationEdge {
                        role,
                        target: target_permission,
                    });
                }
            }
        }

        AccessNoninterferenceCertification {
            flows: flows.into_iter().collect(),
            declassification_edges: declassification_edges.into_iter().collect(),
        }
    }

    #[must_use]
    pub fn source_field_dependencies(&self) -> BTreeSet<kernel_types::SemanticId> {
        self.field_rewrites
            .iter()
            .flat_map(|rewrite| rewrite.source_fields.iter().copied())
            .collect()
    }

    #[must_use]
    pub fn source_relation_dependencies(&self) -> BTreeSet<kernel_types::SemanticId> {
        let mut out = BTreeSet::new();
        for rewrite in &self.relation_rewrites {
            match rewrite {
                PreparedMigrationRelationRewrite::Query {
                    source_relations, ..
                } => {
                    out.extend(source_relations.iter().copied());
                }
                PreparedMigrationRelationRewrite::Rows {
                    source_relation, ..
                } => {
                    out.insert(*source_relation);
                }
            }
        }
        out
    }

    /// Returns the exact source-field footprint used to produce one target
    /// field. Definitionally preserved fields depend on themselves; new
    /// constants have an empty footprint; split/merge rewrites return every
    /// declared source input.
    #[must_use]
    pub fn target_field_source_dependencies(
        &self,
        target_field: kernel_types::SemanticId,
    ) -> Option<BTreeSet<kernel_types::SemanticId>> {
        if self.field_passthrough.contains(&target_field) {
            return Some(BTreeSet::from([target_field]));
        }
        self.field_rewrites
            .iter()
            .find(|rewrite| rewrite.target_field == target_field)
            .map(|rewrite| rewrite.source_fields.iter().copied().collect())
    }

    /// Returns the independently materializable physical coordinate for one
    /// target relation.
    ///
    /// The result is derived entirely from the verified migration program and
    /// therefore survives recovery/replay without storing mutable progress in
    /// a second journal. `None` means the requested relation is not part of the
    /// target schema.
    #[must_use]
    pub fn relation_slice(
        &self,
        target_relation: kernel_types::SemanticId,
    ) -> Option<MigrationRelationSlice> {
        self.relation_slice_ref1462(target_relation)
            .map(MigrationRelationSliceRef1462::into_owned1462)
    }

    fn prepared_relation1462(
        &self,
        target: kernel_types::SemanticId,
    ) -> Option<&PreparedMigrationRelationRewrite> {
        // Formation traverses Schema::relations() in stable semantic-id order.
        let at = self
            .relation_rewrites
            .binary_search_by_key(&target, PreparedMigrationRelationRewrite::target1462)
            .ok()?;
        self.relation_rewrites.get(at)
    }

    pub fn rewritten_relation_targets1546(
        &self,
    ) -> impl Iterator<Item = kernel_types::SemanticId> + '_ {
        self.relation_rewrites
            .iter()
            .map(PreparedMigrationRelationRewrite::target1462)
    }

    pub fn relation_slice_ref1462(
        &self,
        target_relation: kernel_types::SemanticId,
    ) -> Option<MigrationRelationSliceRef1462<'_>> {
        if self.relation_passthrough.contains(&target_relation) {
            return Some(MigrationRelationSliceRef1462::Passthrough {
                relation: target_relation,
            });
        }
        Some(match self.prepared_relation1462(target_relation)? {
            PreparedMigrationRelationRewrite::Query {
                source_relations, ..
            } => MigrationRelationSliceRef1462::Query {
                target_relation,
                source_relations,
            },
            PreparedMigrationRelationRewrite::Rows {
                source_relation, ..
            } => MigrationRelationSliceRef1462::RowLocal {
                source_relation: *source_relation,
                target_relation,
            },
        })
    }

    pub fn query_dependencies1462(
        &self,
        target: kernel_types::SemanticId,
    ) -> Option<&BTreeSet<kernel_types::SemanticId>> {
        match self.prepared_relation1462(target)? {
            PreparedMigrationRelationRewrite::Query {
                source_relations, ..
            } => Some(source_relations),
            _ => None,
        }
    }

    /// Classifies the exact row-local observation transport for one source
    /// relation without evaluating or materializing relation rows.
    ///
    /// This separates the zero-row-touch identity theorem from pointwise
    /// value/shape rewrites.  The latter have an exact row transform and exact
    /// future delta transport, but do not by themselves prove that an existing
    /// maintained query state can change value domain without touching that
    /// state.
    pub fn classify_observation_relation_transport_exact(
        &self,
        source_relation: kernel_types::SemanticId,
    ) -> Result<ObservationRelationTransport, TransportError> {
        let source_def = self
            .source
            .schema
            .relation(source_relation)
            .ok_or(TransportError::UnknownSourceRelation(source_relation))?;
        if self.relation_passthrough.contains(&source_relation) {
            return Ok(ObservationRelationTransport::RowIdentity {
                target_relation: source_relation,
            });
        }

        let mut transport = None;
        for rewrite in &self.relation_rewrites {
            let PreparedMigrationRelationRewrite::Rows {
                source_relation: rewrite_source,
                target_relation,
                columns,
            } = rewrite
            else {
                continue;
            };
            if *rewrite_source != source_relation {
                continue;
            }
            if transport.is_some() {
                return Err(TransportError::AmbiguousObservationRelation(
                    source_relation,
                ));
            }
            let target_def = self
                .target
                .schema
                .relation(*target_relation)
                .ok_or(TransportError::UnknownTargetRelation(*target_relation))?;
            let row_identity = source_def.columns == target_def.columns
                && source_def.semantics == target_def.semantics
                && columns.len() == source_def.columns.len()
                && columns.iter().enumerate().all(|(ordinal, column)| {
                    let [(source_column, source_ordinal)] = column.source_columns.as_slice() else {
                        return false;
                    };
                    *source_ordinal == ordinal
                        && column.transform.root()
                            == &(kernel_query::Expr::ProductField {
                                input: Box::new(kernel_query::Expr::Input),
                                field: *source_column,
                            })
                });
            transport = Some(if row_identity {
                ObservationRelationTransport::RowIdentity {
                    target_relation: *target_relation,
                }
            } else {
                ObservationRelationTransport::RowLocalStateTransform {
                    target_relation: *target_relation,
                }
            });
        }
        transport.ok_or(TransportError::UnrepresentableObservationRelation(
            source_relation,
        ))
    }

    /// Derive a source/target incidence correspondence from the verified
    /// row-local ASTs. A permutation is a bijection of actual values, never
    /// a new identity, copied occurrence, or changed ownership policy.
    pub fn certify_migration_incidence_i0013(
        &self,
    ) -> Option<kernel_revision::MigrationIncidenceCorrespondenceI0013<'_>> {
        self.migration_incidence1410
            .as_deref()
            .map(kernel_revision::OwnedMigrationIncidence1410::borrow1410)
    }

    fn form_migration_incidence1410(
        &self,
    ) -> Option<kernel_revision::MigrationIncidenceCorrespondenceI0013<'_>> {
        let mut maps = BTreeMap::new();
        if [self.source(), self.target()].into_iter().any(|c| {
            c.schema.objects().next().is_some() || c.schema.owned_relationships().next().is_some()
        }) {
            for def in self.target.schema.relations().filter(|r| {
                kernel_revision::object_incidence_relation_i0004(&self.target.schema, r)
            }) {
                let map = match self.relation_slice(def.id)? {
                    MigrationRelationSlice::Passthrough { relation } if relation == def.id => {
                        (0..def.columns.len()).collect()
                    }
                    MigrationRelationSlice::RowLocal {
                        source_relation,
                        target_relation,
                    } if source_relation == def.id && target_relation == def.id => {
                        let columns =
                            self.relation_rewrites
                                .iter()
                                .find_map(|rewrite| match rewrite {
                                    PreparedMigrationRelationRewrite::Rows {
                                        source_relation,
                                        target_relation,
                                        columns,
                                    } if *source_relation == def.id
                                        && *target_relation == def.id =>
                                    {
                                        Some(columns)
                                    }
                                    _ => None,
                                })?;
                        columns
                            .iter()
                            .map(|column| {
                                let [(id, ordinal)] = column.source_columns.as_slice() else {
                                    return None;
                                };
                                (column.transform.root()
                                    == &(kernel_query::Expr::ProductField {
                                        input: Box::new(kernel_query::Expr::Input),
                                        field: *id,
                                    }))
                                    .then_some(*ordinal)
                            })
                            .collect::<Option<Vec<_>>>()?
                    }
                    _ => return None,
                };
                maps.insert(def.id, map);
            }
        }
        kernel_revision::MigrationIncidenceCorrespondenceI0013::certify(
            self.source(),
            self.target(),
            maps,
        )
    }

    /// Returns the target relation for a source observation whose exact row
    /// representation survives this migration unchanged.
    ///
    /// This is deliberately narrower than general migration transport. A
    /// row-local rewrite is observation-identity only when the target has the
    /// same relational type/semantics and every target ordinal is the exact
    /// projection of the source column at the same ordinal. Column semantic
    /// IDs may change; row values and ordinal meaning may not. General query
    /// rewrites, permutations, conversions, split/merge and fan-out remain
    /// fail-closed so maintained query state never needs a result rebuild.
    pub fn transport_observation_relation_identity_exact(
        &self,
        source_relation: kernel_types::SemanticId,
    ) -> Result<kernel_types::SemanticId, TransportError> {
        match self.classify_observation_relation_transport_exact(source_relation)? {
            ObservationRelationTransport::RowIdentity { target_relation } => Ok(target_relation),
            ObservationRelationTransport::RowLocalStateTransform { .. } => Err(
                TransportError::UnrepresentableObservationRelation(source_relation),
            ),
        }
    }

    /// Transports passive field-observation dependencies through the verified
    /// migration provenance. A source field maps to every target field whose
    /// deterministic rewrite reads it; definitionally unchanged fields map to
    /// themselves. Dropped/unobservable dependencies fail closed.
    pub fn transport_field_dependencies_exact(
        &self,
        source_fields: &BTreeSet<kernel_types::SemanticId>,
    ) -> Result<BTreeSet<kernel_types::SemanticId>, TransportError> {
        let mut target_fields = BTreeSet::new();
        for source_field in source_fields {
            if self.source.schema.field(*source_field).is_none() {
                return Err(TransportError::UnknownSourceField(*source_field));
            }
            let mut represented = false;
            if self.field_passthrough.contains(source_field) {
                target_fields.insert(*source_field);
                represented = true;
            }
            for rewrite in &self.field_rewrites {
                if rewrite.source_fields.contains(source_field) {
                    target_fields.insert(rewrite.target_field);
                    represented = true;
                }
            }
            if !represented {
                return Err(TransportError::UnrepresentableSourceFieldDependency(
                    *source_field,
                ));
            }
        }
        Ok(target_fields)
    }

    /// Coordinate-preserving form of `transport_field_dependencies_exact`.
    /// Entity identity is semantic identity, so a field dependency fan-out
    /// keeps the same owner while only the verified field coordinate changes.
    pub fn transport_field_coordinate_dependencies_exact(
        &self,
        source_coordinates: &BTreeSet<(kernel_types::SemanticId, EntityId)>,
    ) -> Result<BTreeSet<(kernel_types::SemanticId, EntityId)>, TransportError> {
        let mut target_coordinates = BTreeSet::new();
        for (source_field, owner) in source_coordinates {
            for target_field in
                self.transport_field_dependencies_exact(&BTreeSet::from([*source_field]))?
            {
                target_coordinates.insert((target_field, *owner));
            }
        }
        Ok(target_coordinates)
    }

    /// Transports one exact relation delta without materializing either source
    /// or target relation. Passthrough relations remain identical; row-local
    /// rewrites transform only inserted/removed rows. Any general relational
    /// rewrite depending on the source relation fails closed because its output
    /// delta may depend on the wider source world.
    pub fn transport_relation_delta_exact(
        &self,
        source_relation: kernel_types::SemanticId,
        delta: &RelationDelta,
        registry: &SemanticRegistry,
    ) -> Result<Vec<(kernel_types::SemanticId, RelationDelta)>, TransportError> {
        let source_type = RelExpr::Scan(source_relation)
            .typecheck(&self.source, registry)
            .map_err(TransportError::RelationTransformType)?;
        if source_type != delta.result_type {
            return Err(TransportError::SourceRelationDeltaTypeMismatch(
                source_relation,
            ));
        }
        if self.relation_passthrough.contains(&source_relation) {
            return Ok(vec![(source_relation, delta.clone())]);
        }

        for rewrite in &self.relation_rewrites {
            if let PreparedMigrationRelationRewrite::Query {
                rewrite,
                source_relations,
                ..
            } = rewrite
                && source_relations.contains(&source_relation)
            {
                return Err(TransportError::MigrationSliceNotRowLocal(
                    rewrite.target_relation,
                ));
            }
        }

        let mut out = Vec::new();
        for rewrite in &self.relation_rewrites {
            let PreparedMigrationRelationRewrite::Rows {
                source_relation: rewrite_source,
                target_relation,
                columns,
            } = rewrite
            else {
                continue;
            };
            if *rewrite_source != source_relation {
                continue;
            }
            let transform_row =
                |source_row: &kernel_query::Row| -> Result<kernel_query::Row, TransportError> {
                    let mut target_row = Vec::with_capacity(columns.len());
                    for column in columns {
                        let mut input = BTreeMap::new();
                        for (source_column_id, source_ordinal) in &column.source_columns {
                            let value = source_row.get(*source_ordinal).ok_or(
                                TransportError::UnknownSourceMigrationColumn(
                                    source_relation,
                                    *source_column_id,
                                ),
                            )?;
                            input.insert(*source_column_id, value.clone());
                        }
                        target_row.push(
                            column
                                .transform
                                .evaluate(&Value::Product(input.into()))
                                .map_err(TransportError::TransformExecution)?,
                        );
                    }
                    Ok(target_row)
                };
            let inserted = delta
                .inserted
                .iter()
                .map(transform_row)
                .collect::<Result<Vec<_>, _>>()?;
            let removed = delta
                .removed
                .iter()
                .map(transform_row)
                .collect::<Result<Vec<_>, _>>()?;
            let result_type = RelExpr::Scan(*target_relation)
                .typecheck(&self.target, registry)
                .map_err(TransportError::RelationTransformType)?;
            out.push((
                *target_relation,
                RelationDelta {
                    inserted,
                    removed,
                    result_type,
                },
            ));
        }
        if out.is_empty() {
            return Err(TransportError::UnrepresentableSourceRelationEffect(
                source_relation,
            ));
        }
        Ok(out)
    }

    /// Transports an exact source relation-column write footprint to the
    /// current target schema without transporting or widening any grants.
    ///
    /// A target column is required iff its verified row-local transform reads
    /// at least one touched source column. Passthrough is identity. Query/global
    /// rewrites fail closed because their write footprint is not row-local.
    pub fn transport_relation_write_footprint_exact(
        &self,
        source_relation: kernel_types::SemanticId,
        source_columns: &BTreeSet<kernel_types::SemanticId>,
    ) -> Result<Vec<MigrationRelationWriteFootprint>, TransportError> {
        let source_column_ids = self
            .source
            .schema
            .relation_column_ids(source_relation)
            .ok_or(TransportError::UnknownSourceRelation(source_relation))?;
        if let Some(unknown) = source_columns
            .iter()
            .find(|column| !source_column_ids.contains(column))
        {
            return Err(TransportError::UnknownSourceMigrationColumn(
                source_relation,
                *unknown,
            ));
        }
        if self.relation_passthrough.contains(&source_relation) {
            return Ok(vec![MigrationRelationWriteFootprint {
                target_relation: source_relation,
                target_columns: source_columns.clone(),
            }]);
        }

        for rewrite in &self.relation_rewrites {
            if let PreparedMigrationRelationRewrite::Query {
                rewrite,
                source_relations,
                ..
            } = rewrite
                && source_relations.contains(&source_relation)
            {
                return Err(TransportError::MigrationSliceNotRowLocal(
                    rewrite.target_relation,
                ));
            }
        }

        let mut out = Vec::new();
        for rewrite in &self.relation_rewrites {
            let PreparedMigrationRelationRewrite::Rows {
                source_relation: rewrite_source,
                target_relation,
                columns,
            } = rewrite
            else {
                continue;
            };
            if *rewrite_source != source_relation {
                continue;
            }
            let target_columns = columns
                .iter()
                .filter(|column| {
                    column
                        .source_columns
                        .iter()
                        .any(|(source_column, _)| source_columns.contains(source_column))
                })
                .map(|column| column.target_column)
                .collect::<BTreeSet<_>>();
            if !target_columns.is_empty() {
                out.push(MigrationRelationWriteFootprint {
                    target_relation: *target_relation,
                    target_columns,
                });
            }
        }
        if out.is_empty() {
            return Err(TransportError::UnrepresentableSourceRelationEffect(
                source_relation,
            ));
        }
        Ok(out)
    }

    /// Exact target relations that a row-local source relation effect may
    /// mutate. This is the relation-level counterpart of
    /// `transport_relation_write_footprint_exact`.
    pub fn transport_relation_write_targets_exact(
        &self,
        source_relation: kernel_types::SemanticId,
    ) -> Result<BTreeSet<kernel_types::SemanticId>, TransportError> {
        if self.source.schema.relation(source_relation).is_none() {
            return Err(TransportError::UnknownSourceRelation(source_relation));
        }
        if self.relation_passthrough.contains(&source_relation) {
            return Ok(BTreeSet::from([source_relation]));
        }
        let mut targets = BTreeSet::new();
        for rewrite in &self.relation_rewrites {
            match rewrite {
                PreparedMigrationRelationRewrite::Query {
                    rewrite,
                    source_relations,
                    ..
                } if source_relations.contains(&source_relation) => {
                    return Err(TransportError::MigrationSliceNotRowLocal(
                        rewrite.target_relation,
                    ));
                }
                PreparedMigrationRelationRewrite::Rows {
                    source_relation: rewrite_source,
                    target_relation,
                    ..
                } if *rewrite_source == source_relation => {
                    targets.insert(*target_relation);
                }
                _ => {}
            }
        }
        if targets.is_empty() {
            return Err(TransportError::UnrepresentableSourceRelationEffect(
                source_relation,
            ));
        }
        Ok(targets)
    }

    /// Transports exact field assignments with bounded work over only affected
    /// rewrite inputs. Returned dependencies are untouched source fields whose
    /// values were read to evaluate a merge/rewrite and therefore must remain
    /// observation-stable until the migration boundary.
    pub fn transport_field_updates_exact(
        &self,
        source_state: &DatabaseState,
        updates: &[(kernel_types::SemanticId, EntityId, Option<Value>)],
    ) -> Result<FieldTransportChanges, TransportError> {
        self.transport_field_updates_from_root_exact(&source_state.model.fields, updates)
    }

    /// Root-preserving counterpart of `transport_field_updates_exact`. The
    /// immutable COW field map is sufficient proof material for field transport;
    /// callers do not need to resurrect a full historical `DatabaseState`.
    pub fn transport_field_updates_from_root_exact(
        &self,
        source_fields: &kernel_model::ModelFields,
        updates: &[(kernel_types::SemanticId, EntityId, Option<Value>)],
    ) -> Result<FieldTransportChanges, TransportError> {
        let updates_by_key = updates
            .iter()
            .map(|(field, owner, value)| ((*field, *owner), value.clone()))
            .collect::<BTreeMap<_, _>>();
        let mut target = BTreeMap::new();
        let mut dependencies = BTreeSet::new();

        for ((field, owner), value) in &updates_by_key {
            if self.field_passthrough.contains(field) {
                target.insert((*field, *owner), value.clone());
            }
        }

        for rewrite in &self.field_rewrites {
            let owners = updates_by_key
                .keys()
                .filter_map(|(field, owner)| {
                    rewrite.source_fields.contains(field).then_some(*owner)
                })
                .collect::<BTreeSet<_>>();
            for owner in owners {
                let mut input = BTreeMap::new();
                for source_field in &rewrite.source_fields {
                    let value = if let Some(value) = updates_by_key.get(&(*source_field, owner)) {
                        value
                            .clone()
                            .ok_or(TransportError::MissingMigrationSourceValue(*source_field))?
                    } else {
                        dependencies.insert((*source_field, owner));
                        source_fields
                            .get(&(*source_field, owner))
                            .cloned()
                            .ok_or(TransportError::MissingMigrationSourceValue(*source_field))?
                    };
                    input.insert(*source_field, value);
                }
                let value = rewrite
                    .transform
                    .evaluate(&Value::Product(input.into()))
                    .map_err(TransportError::TransformExecution)?;
                target.insert((rewrite.target_field, owner), Some(value));
            }
        }

        for (field, owner, _) in updates {
            let represented = self.field_passthrough.contains(field)
                || self
                    .field_rewrites
                    .iter()
                    .any(|rewrite| rewrite.source_fields.contains(field));
            if !represented {
                return Err(TransportError::UnrepresentableSourceFieldDependency(*field));
            }
            let _ = owner;
        }

        Ok((
            target
                .into_iter()
                .map(|((field, owner), value)| (field, owner, value))
                .collect(),
            dependencies,
        ))
    }

    pub fn required_source_relations(
        &self,
        native_target_relations: &BTreeSet<kernel_types::SemanticId>,
    ) -> Result<BTreeSet<kernel_types::SemanticId>, TransportError> {
        let target_relations = self
            .target
            .schema
            .relations()
            .map(|relation| relation.id)
            .collect::<BTreeSet<_>>();
        if let Some(unknown) = native_target_relations
            .iter()
            .find(|relation| !target_relations.contains(relation))
        {
            return Err(TransportError::UnknownTargetRelation(*unknown));
        }

        let mut required = BTreeSet::new();
        for target_relation in target_relations {
            if native_target_relations.contains(&target_relation) {
                continue;
            }
            let slice = self
                .relation_slice(target_relation)
                .ok_or(TransportError::UnknownTargetRelation(target_relation))?;
            required.extend(slice.source_relations());
        }
        Ok(required)
    }

    /// Deterministically materializes exactly one target relation from the
    /// source-epoch logical state.
    ///
    /// This is deliberately narrower than `transport_revision`: it does not
    /// claim that the whole target world has been materialized or globally
    /// validated. It is the physical A→B slice primitive used by mixed-epoch
    /// storage/background rewrite. Full target validation remains at the
    /// semantic cutover boundary.
    pub fn materialize_relation_slice(
        &self,
        source_state: &DatabaseState,
        target_relation: kernel_types::SemanticId,
        registry: &SemanticRegistry,
    ) -> Result<Vec<kernel_query::Row>, TransportError> {
        if self.relation_passthrough.contains(&target_relation) {
            return Ok(source_state
                .model
                .relations
                .materialize_owned(&target_relation)
                .unwrap_or_default());
        }

        let rewrite = self
            .relation_rewrites
            .iter()
            .find(|rewrite| match rewrite {
                PreparedMigrationRelationRewrite::Query { rewrite, .. } => {
                    rewrite.target_relation == target_relation
                }
                PreparedMigrationRelationRewrite::Rows {
                    target_relation: rewrite_target,
                    ..
                } => *rewrite_target == target_relation,
            })
            .ok_or(TransportError::UnknownTargetRelation(target_relation))?;

        match rewrite {
            PreparedMigrationRelationRewrite::Query { rewrite, .. } => rewrite
                .transform
                .evaluate(&source_state.model, &self.source, registry)
                .map(|value| value.rows().to_vec())
                .map_err(TransportError::RelationTransformExecution),
            PreparedMigrationRelationRewrite::Rows {
                source_relation,
                target_relation: _,
                columns,
            } => {
                let source_rows = source_state
                    .model
                    .relations
                    .materialize_owned(source_relation)
                    .unwrap_or_default();
                let mut target_rows = Vec::with_capacity(source_rows.len());
                for source_row in source_rows {
                    let mut target_row = Vec::with_capacity(columns.len());
                    for column in columns {
                        let mut input = BTreeMap::new();
                        for (source_column_id, source_ordinal) in &column.source_columns {
                            let value = source_row.get(*source_ordinal).ok_or(
                                TransportError::UnknownSourceMigrationColumn(
                                    *source_relation,
                                    *source_column_id,
                                ),
                            )?;
                            input.insert(*source_column_id, value.clone());
                        }
                        target_row.push(
                            column
                                .transform
                                .evaluate(&kernel_model::Value::Product(input.into()))
                                .map_err(TransportError::TransformExecution)?,
                        );
                    }
                    target_rows.push(target_row);
                }
                Ok(target_rows)
            }
        }
    }

    /// Source-ordered Scan/Filter/Project over a Bag. The typed pipeline
    /// preserves occurrence identity, including reappearance in the middle.
    pub fn bag_occurrence_query1104(
        &self,
        target_relation: kernel_types::SemanticId,
    ) -> Option<BagOccurrenceQuery1104> {
        let PreparedMigrationRelationRewrite::Query {
            bag_occurrence1462, ..
        } = self.prepared_relation1462(target_relation)?
        else {
            return None;
        };
        bag_occurrence1462.clone()
    }

    pub fn query_initial_owner1510(
        &self,
        target_relation: kernel_types::SemanticId,
    ) -> Option<kernel_types::SemanticId> {
        let PreparedMigrationRelationRewrite::Query {
            initial_query_owner1510,
            ..
        } = self.prepared_relation1462(target_relation)?
        else {
            return None;
        };
        Some(*initial_query_owner1510)
    }

    /// Borrow the verified typed Query expression; no second schema authority.
    pub fn query_expression1105(
        &self,
        target_relation: kernel_types::SemanticId,
    ) -> Option<&kernel_query::RelExpr> {
        let PreparedMigrationRelationRewrite::Query { rewrite, .. } =
            self.prepared_relation1462(target_relation)?
        else {
            return None;
        };
        Some(rewrite.transform.expression())
    }

    /// Evaluate a verified relational rewrite directly against a pinned
    /// source-epoch physical reader. No source FiniteModel is reconstructed.
    /// Only the current target relation's query result is transiently owned.
    pub fn evaluate_query_slice_from_source(
        &self,
        target_relation: kernel_types::SemanticId,
        source: &dyn kernel_query::RelationReadSource,
        registry: &SemanticRegistry,
        work: &std::cell::RefCell<kernel_query::OccurrenceWork1105>,
    ) -> Result<Option<kernel_query::RelationValue>, TransportError> {
        let Some(PreparedMigrationRelationRewrite::Query { rewrite, .. }) =
            self.prepared_relation1462(target_relation)
        else {
            return Ok(None);
        };
        let value = rewrite
            .transform
            .evaluate_with_work1244(source, &self.source, registry, work)
            .map_err(TransportError::RelationTransformExecution)?;
        Ok(Some(value))
    }

    /// Transforms one physical source row for a row-local migration slice.
    ///
    /// This is the bounded-memory primitive for background physical rewrite:
    /// callers may scan/chunk source storage and publish target-native rows
    /// without ever constructing the whole relation in memory. General query
    /// slices are rejected explicitly because their semantics may depend on
    /// multiple relations or global relational operators.
    pub fn verified_row_local_slice1380(
        &self,
        target_relation: kernel_types::SemanticId,
    ) -> Result<VerifiedRowLocalSlice1380<'_>, TransportError> {
        let rewrite = self
            .prepared_relation1462(target_relation)
            .ok_or(TransportError::UnknownTargetRelation(target_relation))?;
        let PreparedMigrationRelationRewrite::Rows {
            source_relation,
            columns,
            ..
        } = rewrite
        else {
            return Err(TransportError::MigrationSliceNotRowLocal(target_relation));
        };
        Ok(VerifiedRowLocalSlice1380 {
            source: *source_relation,
            columns,
        })
    }

    pub fn transform_row_local_slice(
        &self,
        target_relation: kernel_types::SemanticId,
        source_row: &[kernel_model::Value],
    ) -> Result<kernel_query::Row, TransportError> {
        self.verified_row_local_slice1380(target_relation)?
            .transform(source_row)
    }

    /// Transports a single retained before/after row pair through a verified
    /// row-local migration, without inferring a global inverse query.
    ///
    /// Only changed source columns may contribute to exactly one target column
    /// through one input. Both target endpoints are evaluated from the original
    /// forward program, so a precision collision is rejected. This returns
    /// *row values only*: the native publisher must independently bind the
    /// original B1/Γ occurrence handle, owner, full-relation collision check,
    /// and retained source WAL preimage before publishing an inverse.
    pub fn transport_row_local_inverse_pair868(
        &self,
        target_relation: kernel_types::SemanticId,
        source_pre: &kernel_query::Row,
        source_post: &kernel_query::Row,
    ) -> Result<(kernel_query::Row, kernel_query::Row), TransportError> {
        let rewrite = self
            .relation_rewrites
            .iter()
            .find(|rewrite| match rewrite {
                PreparedMigrationRelationRewrite::Rows {
                    target_relation: target,
                    ..
                } => *target == target_relation,
                PreparedMigrationRelationRewrite::Query { rewrite, .. } => {
                    rewrite.target_relation == target_relation
                }
            })
            .ok_or(TransportError::UnknownTargetRelation(target_relation))?;
        let PreparedMigrationRelationRewrite::Rows {
            source_relation,
            columns,
            ..
        } = rewrite
        else {
            return Err(TransportError::MigrationSliceNotRowLocal(target_relation));
        };
        let source_definition = self
            .source
            .schema
            .relation(*source_relation)
            .ok_or(TransportError::UnknownSourceRelation(*source_relation))?;
        if source_pre.len() != source_definition.columns.len()
            || source_post.len() != source_pre.len()
            || source_pre == source_post
        {
            return Err(TransportError::UnsupportedStructuralChange);
        }
        if self.relation_passthrough.contains(source_relation)
            || self.relation_rewrites.iter().any(|other| match other {
                PreparedMigrationRelationRewrite::Rows {
                    source_relation: source,
                    target_relation: target,
                    ..
                } => source == source_relation && *target != target_relation,
                PreparedMigrationRelationRewrite::Query {
                    source_relations, ..
                } => source_relations.contains(source_relation),
            })
        {
            return Err(TransportError::UnrepresentableSourceRelationEffect(
                *source_relation,
            ));
        }
        let changed_source = source_pre
            .iter()
            .zip(source_post.iter())
            .enumerate()
            .filter_map(|(index, (pre, post))| (pre != post).then_some(index))
            .collect::<BTreeSet<_>>();
        let mut expected_targets = BTreeSet::new();
        for index in changed_source {
            let matching = columns
                .iter()
                .enumerate()
                .filter(|(_, column)| {
                    column
                        .source_columns
                        .iter()
                        .any(|(_, source_ordinal)| *source_ordinal == index)
                })
                .collect::<Vec<_>>();
            if matching.len() != 1 || matching[0].1.source_columns.len() != 1 {
                return Err(TransportError::UnrepresentableSourceRelationEffect(
                    *source_relation,
                ));
            }
            expected_targets.insert(matching[0].0);
        }
        let pre = self.transform_row_local_slice(target_relation, source_pre)?;
        let post = self.transform_row_local_slice(target_relation, source_post)?;
        let actual_targets = pre
            .iter()
            .zip(&post)
            .enumerate()
            .filter_map(|(index, (old, new))| (old != new).then_some(index))
            .collect::<BTreeSet<_>>();
        if actual_targets != expected_targets || actual_targets.is_empty() {
            return Err(TransportError::UnrepresentableSourceRelationEffect(
                *source_relation,
            ));
        }
        Ok((pre, post))
    }

    /// Computes the two target-epoch endpoints of an exact inverse, rather
    /// than attempting to invert the SchemaBridge expression.
    ///
    /// The retained source preimage makes it possible to evaluate the verified
    /// forward transport twice. Every changed source field must affect exactly
    /// one target field with one input, and the two resulting target values
    /// must differ. This is *local* injectivity on the witnessed transition,
    /// not a claim that the entire migration transform is bijective.
    pub fn transport_local_inverse_pair866(
        &self,
        source_post: &kernel_model::ModelNonRelationState,
        source_pre: &kernel_model::ModelNonRelationState,
        touched: &BTreeSet<(kernel_types::SemanticId, EntityId)>,
    ) -> Result<
        (
            kernel_model::ModelNonRelationState,
            kernel_model::ModelNonRelationState,
        ),
        TransportError,
    > {
        let post = source_post.view();
        let pre = source_pre.view();
        let unrepresentable = |field| TransportError::UnrepresentableSourceFieldDependency(field);
        if touched.is_empty() || post.carriers != pre.carriers || post.lifecycle != pre.lifecycle {
            return Err(TransportError::UnsupportedStructuralChange);
        }
        let mut actual_source = BTreeSet::new();
        post.fields.visit_exact_changes(&pre.fields, |key, _, _| {
            actual_source.insert(*key);
        });
        if actual_source != *touched {
            return Err(TransportError::UnsupportedStructuralChange);
        }
        let mut target_footprint = BTreeSet::new();
        for &(field, owner) in touched {
            let mut target = self.field_passthrough.contains(&field).then_some(field);
            for rewrite in &self.field_rewrites {
                if rewrite.source_fields.contains(&field) {
                    if rewrite.source_fields.len() != 1 || target.is_some() {
                        return Err(unrepresentable(field));
                    }
                    target = Some(rewrite.target_field);
                }
            }
            let target_field = target.ok_or_else(|| unrepresentable(field))?;
            if !target_footprint.insert((target_field, owner)) {
                return Err(unrepresentable(field));
            }
        }
        let target_post = self.transport_non_relation_state(source_post)?;
        let target_pre = self.transport_non_relation_state(source_pre)?;
        let mut actual_target = BTreeSet::new();
        target_post
            .view()
            .fields
            .visit_exact_changes(&target_pre.view().fields, |key, _, _| {
                actual_target.insert(*key);
            });
        if actual_target != target_footprint {
            return Err(TransportError::UnsupportedStructuralChange);
        }
        Ok((target_post, target_pre))
    }

    /// Push forward a witnessed scalar inverse through only the changed source
    /// coordinates. The original WAL complements supply both endpoints.
    /// A source coordinate must map to exactly one target coordinate; the
    /// verified one-input rewrite is evaluated independently at each endpoint.
    /// With the dependency index compiled at verification, lookup is
    /// O(log d) per changed field, where d is the number of source dependencies.
    pub fn transport_sparse_inverse_fields867(
        &self,
        source_pairs: &[(
            kernel_types::SemanticId,
            EntityId,
            Option<Value>,
            Option<Value>,
        )],
    ) -> Result<
        Vec<(
            kernel_types::SemanticId,
            EntityId,
            Option<Value>,
            Option<Value>,
        )>,
        TransportError,
    > {
        let mut target = BTreeMap::new();
        let mut seen_source = BTreeSet::new();
        for (field, owner, pre, post) in source_pairs {
            if pre == post || !seen_source.insert((*field, *owner)) {
                return Err(TransportError::UnsupportedStructuralChange);
            }
            let (target_field, target_pre, target_post) = match self
                .sparse_inverse_field_index
                .get(field)
            {
                Some(Some(index)) => {
                    let rewrite = &self.field_rewrites[*index];
                    let evaluate =
                        |value: &Option<Value>| -> Result<Option<Value>, TransportError> {
                            let input = value
                                .as_ref()
                                .ok_or(TransportError::MissingMigrationSourceValue(*field))?;
                            let mut fields = BTreeMap::new();
                            fields.insert(*field, input.clone());
                            Ok(Some(
                                rewrite
                                    .transform
                                    .evaluate(&Value::Product(fields.into()))
                                    .map_err(TransportError::TransformExecution)?,
                            ))
                        };
                    (rewrite.target_field, evaluate(pre)?, evaluate(post)?)
                }
                Some(None) => {
                    return Err(TransportError::UnrepresentableSourceFieldDependency(*field));
                }
                None if self.field_passthrough.contains(field) => {
                    (*field, pre.clone(), post.clone())
                }
                None => return Err(TransportError::UnrepresentableSourceFieldDependency(*field)),
            };
            if target_pre == target_post
                || target
                    .insert((target_field, *owner), (target_pre, target_post))
                    .is_some()
            {
                return Err(TransportError::UnrepresentableSourceFieldDependency(*field));
            }
        }
        if target.is_empty() {
            return Err(TransportError::UnsupportedStructuralChange);
        }
        Ok(target
            .into_iter()
            .map(|((field, owner), (pre, post))| (field, owner, pre, post))
            .collect())
    }

    /// The verified forward image of one touched field. Unlike historical
    /// observation transport, dropping a field is a legitimate empty image.
    pub fn visit_field_dependents_i0002(
        &self,
        field: kernel_types::SemanticId,
        mut visit: impl FnMut(kernel_types::SemanticId),
    ) {
        if self.field_passthrough.contains(&field) {
            visit(field);
        }
        if let Some(indices) = self.field_dependents_i0002.get(&field) {
            for &index in indices {
                visit(self.field_rewrites[index].target_field);
            }
        }
    }

    /// Direct membership edits affect every rewrite of this owner, even a
    /// constant/default rewrite without any source field dependency.
    pub fn visit_owner_field_rewrites_i0002(
        &self,
        owner_type: kernel_types::SemanticId,
        mut visit: impl FnMut(kernel_types::SemanticId),
    ) {
        if let Some(indices) = self.field_owner_rewrites_i0002.get(&owner_type) {
            for &index in indices {
                visit(self.field_rewrites[index].target_field);
            }
        }
    }

    /// Only literal live references can introduce a target identity absent
    /// from source values. Index their actual type tags, not expected types.
    pub fn literal_reference_rewrites_i0003(
        &self,
        entity: EntityId,
    ) -> (
        usize,
        impl Iterator<
            Item = (
                kernel_types::SemanticId,
                kernel_types::SemanticId,
                kernel_types::SemanticId,
            ),
        > + '_,
    ) {
        let mut comparisons = 0usize;
        let first = self
            .field_literal_refs_i0003
            .partition_point(|&(id, _, _)| {
                comparisons += 1;
                id < entity
            });
        let tail = &self.field_literal_refs_i0003[first..];
        let end = tail.partition_point(|&(id, _, _)| {
            comparisons += 1;
            id == entity
        });
        (
            comparisons,
            tail[..end].iter().map(|&(_, kind, index)| {
                let rewrite = &self.field_rewrites[index];
                (kind, rewrite.owner, rewrite.target_field)
            }),
        )
    }

    /// Cascade uses the untyped lifecycle identity namespace, including
    /// historical references. Ordinary extent loss uses the live index.
    pub fn literal_cascade_rewrites_i0008(
        &self,
        entity: EntityId,
    ) -> (
        usize,
        impl Iterator<Item = (kernel_types::SemanticId, kernel_types::SemanticId)> + '_,
    ) {
        let mut comparisons = 0usize;
        let first = self
            .field_literal_entity_refs_i0008
            .partition_point(|&(id, _)| {
                comparisons += 1;
                id < entity
            });
        let tail = &self.field_literal_entity_refs_i0008[first..];
        let end = tail.partition_point(|&(id, _)| {
            comparisons += 1;
            id == entity
        });
        (
            comparisons,
            tail[..end].iter().map(|&(_, index)| {
                let rewrite = &self.field_rewrites[index];
                (rewrite.owner, rewrite.target_field)
            }),
        )
    }

    /// Evaluate one target field at one immutable source endpoint. The
    /// observer accounts for every input and constant read (including other
    /// branches of an If, as a conservative bound). Missing rewrite inputs
    /// have exactly the same meaning as in the full bootstrap transport.
    pub fn evaluate_field_coordinate_i0002(
        &self,
        source: kernel_model::ModelNonRelationView<'_>,
        field: kernel_types::SemanticId,
        owner: EntityId,
        mut observe: impl FnMut(&Value),
    ) -> Result<(Option<Value>, usize), TransportError> {
        if self.field_passthrough.contains(&field) {
            let value = source.fields.get(&(field, owner));
            if let Some(value) = value {
                observe(value);
            }
            return Ok((value.cloned(), 1));
        }
        let index = self
            .field_rewrites
            .binary_search_by_key(&field, |rewrite| rewrite.target_field)
            .map_err(|_| TransportError::UnknownTargetField(field))?;
        let rewrite = &self.field_rewrites[index];
        let mut membership_work = 0usize;
        let present = self
            .source
            .schema
            .subtype_closure()
            .descendants(rewrite.owner)
            .any(|actual| {
                membership_work = membership_work.saturating_add(1);
                source
                    .carriers
                    .get(&actual)
                    .is_some_and(|members| members.contains(&owner))
            });
        if !present {
            return Ok((None, membership_work));
        }
        let mut inputs = BTreeMap::new();
        for &input in &rewrite.source_fields {
            let value = source
                .fields
                .get(&(input, owner))
                .ok_or(TransportError::MissingMigrationSourceValue(input))?;
            observe(value);
            inputs.insert(input, value.clone());
        }
        fn work(expr: &kernel_query::Expr, observe: &mut impl FnMut(&Value)) -> usize {
            use kernel_query::Expr;
            let children = match expr {
                Expr::Input => 0,
                Expr::Const(value) | Expr::TypedConst { value, .. } => {
                    observe(value);
                    0
                }
                Expr::ProductField { input, .. }
                | Expr::WidenSum { input, .. }
                | Expr::SeqLength(input)
                | Expr::SeqSumI64(input)
                | Expr::I64ToF64(input) => work(input, observe),
                Expr::AddI64(a, b) => work(a, observe).saturating_add(work(b, observe)),
                Expr::If {
                    condition,
                    when_true,
                    when_false,
                } => work(condition, observe)
                    .saturating_add(work(when_true, observe))
                    .saturating_add(work(when_false, observe)),
            };
            children.saturating_add(1)
        }
        let nodes = work(rewrite.transform.root(), &mut observe)
            .saturating_add(rewrite.source_fields.len())
            .saturating_add(membership_work);
        let value = rewrite
            .transform
            .evaluate(&Value::Product(inputs.into()))
            .map_err(TransportError::TransformExecution)?;
        Ok((Some(value), nodes))
    }

    /// ExactQuery cannot synthesize entity references except from a literal
    /// or a source value. Field transport preserves the owner coordinate, so
    /// when no rewrite literal contains an identity, every target reference
    /// is copied from a source field of the same owner. This is sufficient
    /// to transfer the source cascade's no-surviving-reference certificate.
    pub fn preserves_cascade_field_reference_origin_i0007(&self) -> bool {
        self.field_literal_entity_refs_i0008.is_empty()
    }

    /// Exact identity of every field coordinate, for an already admitted source.
    pub fn preserves_field_coordinates1119(&self) -> bool {
        // The verified constructor puts only exactly matching distinct
        // source AND target field IDs in this immutable intersection.
        self.field_rewrites.is_empty()
            && self.source().schema.fields().len() == self.field_passthrough.len()
            && self.target().schema.fields().len() == self.field_passthrough.len()
    }

    /// A total coordinate permutation, not a general field transformation.
    /// Both domains are covered exactly once; every value and owner is preserved.
    pub fn certifies_bijective_field_rename1225(&self) -> bool {
        if self.field_rewrites.is_empty()
            || !self.relation_rewrites.is_empty()
            || !self
                .source
                .environment
                .modules()
                .eq(self.target.environment.modules())
            || !self
                .source
                .schema
                .relations()
                .all(|r| self.relation_passthrough.contains(&r.id))
            || !self
                .target
                .schema
                .relations()
                .all(|r| self.relation_passthrough.contains(&r.id))
            || self.source.schema.owned_relationships().next().is_some()
            || self.target.schema.owned_relationships().next().is_some()
            || !self
                .source
                .schema
                .capabilities()
                .eq(self.target.schema.capabilities())
        {
            return false;
        }
        let mut sources = self.field_passthrough.clone();
        let mut targets = self.field_passthrough.clone();
        for rewrite in &self.field_rewrites {
            let [source] = rewrite.source_fields.as_slice() else {
                return false;
            };
            if !matches!(rewrite.transform.root(), kernel_query::Expr::ProductField { input, field }
                if **input == kernel_query::Expr::Input && field == source)
                || !sources.insert(*source)
                || !targets.insert(rewrite.target_field)
                || !self
                    .source
                    .schema
                    .field(*source)
                    .zip(self.target.schema.field(rewrite.target_field))
                    .is_some_and(|(a, b)| a.owner == b.owner && a.value == b.value)
                || self.source.schema.field_rules(*source)
                    != self.target.schema.field_rules(rewrite.target_field)
            {
                return false;
            }
        }
        self.source.schema.fields().all(|f| sources.contains(&f.id))
            && self.target.schema.fields().all(|f| targets.contains(&f.id))
    }

    /// Transport the non-relation coordinates using the same compiled field
    /// rewrites as `transport_state`, without allocating any relation payload.
    /// This operation does not certify relation transport or a target Revision.
    pub fn transport_non_relation_state(
        &self,
        source: &kernel_model::ModelNonRelationState,
    ) -> Result<kernel_model::ModelNonRelationState, TransportError> {
        if self.field_rewrites.is_empty()
            && self.field_passthrough.is_empty()
            && source.view().fields.is_empty()
        {
            return Ok(source.clone());
        }
        let fields = self.transport_fields_from_view(source.view())?;
        let mut target = source.clone();
        *target.non_relation_mut().fields = fields;
        Ok(target)
    }

    fn transport_fields_from_view(
        &self,
        source_view: kernel_model::ModelNonRelationView<'_>,
    ) -> Result<kernel_model::ModelFields, TransportError> {
        let mut fields = BTreeMap::new();
        for (&(field, entity), value) in source_view.fields.iter() {
            if self.field_passthrough.contains(&field) {
                fields.insert((field, entity), value.clone());
            }
        }
        for rewrite in &self.field_rewrites {
            for actual in self
                .source
                .schema
                .subtype_closure()
                .descendants(rewrite.owner)
            {
                let Some(entities) = source_view.carriers.get(&actual) else {
                    continue;
                };
                for entity in entities {
                    // Multiple direct memberships can reach the same inherited
                    // owner. The target coordinate is evaluated exactly once.
                    if fields.contains_key(&(rewrite.target_field, *entity)) {
                        continue;
                    }
                    let mut inputs = BTreeMap::new();
                    for source_field in &rewrite.source_fields {
                        let value = source_view
                            .fields
                            .get(&(*source_field, *entity))
                            .ok_or(TransportError::MissingMigrationSourceValue(*source_field))?;
                        inputs.insert(*source_field, value.clone());
                    }
                    let value = rewrite
                        .transform
                        .evaluate(&Value::Product(inputs.into()))
                        .map_err(TransportError::TransformExecution)?;
                    fields.insert((rewrite.target_field, *entity), value);
                }
            }
        }
        Ok(fields.into())
    }

    fn transport_state(
        &self,
        source_state: &DatabaseState,
        registry: &SemanticRegistry,
        placements: &std::collections::BTreeMap<
            kernel_types::SemanticId,
            Vec<kernel_types::StableRowHandle>,
        >,
    ) -> Result<DatabaseState, TransportError> {
        let fields = self.transport_fields_from_view(source_state.non_relation_view())?;

        let mut relations = kernel_model::RelationStore::default();
        for relation in &self.relation_passthrough {
            if let Some(rows) = source_state.model.relations.get(relation) {
                relations.insert_shared(*relation, rows.clone());
            }
        }
        for rewrite in &self.relation_rewrites {
            match rewrite {
                PreparedMigrationRelationRewrite::Query { rewrite, .. } => {
                    // Independent logical archive replay uses the same
                    // checked source-layout algebra as cold Physical replay,
                    // but visits the original semantic model, never a native
                    // image payload. A verified B1 placement constrains only
                    // cardinality, not any value, key or result membership.
                    let mut cold = kernel_query::OccurrenceWork1105::new(usize::MAX)
                        .with_native_cold_scan1265();
                    if let Some(placement) = placements.get(&rewrite.target_relation) {
                        cold.begin_native_cold_query1277(placement.len());
                    }
                    let work = std::cell::RefCell::new(cold);
                    let result = rewrite
                        .transform
                        .evaluate_with_work1244(&source_state.model, &self.source, registry, &work)
                        .map_err(TransportError::RelationTransformExecution)?;
                    if placements
                        .get(&rewrite.target_relation)
                        .is_some_and(|p| p.len() != result.rows().len())
                    {
                        return Err(TransportError::SourceRevisionMismatch);
                    }
                    relations.insert(rewrite.target_relation, result.into_rows());
                }
                PreparedMigrationRelationRewrite::Rows {
                    source_relation,
                    target_relation,
                    columns,
                } => {
                    let source_rows = source_state.model.relations.get(source_relation);
                    let count = source_rows.map_or(0, |rows| rows.len());
                    let mut target_rows = Vec::new();
                    target_rows.try_reserve_exact(count).map_err(|_| {
                        TransportError::RelationTransformExecution(
                            kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105,
                        )
                    })?;
                    for source_row in source_rows.into_iter().flat_map(|rows| rows.iter()) {
                        let mut target_row = Vec::with_capacity(columns.len());
                        for column in columns {
                            let mut input = BTreeMap::new();
                            for (source_column_id, source_ordinal) in &column.source_columns {
                                let value = source_row.get(*source_ordinal).ok_or(
                                    TransportError::UnknownSourceMigrationColumn(
                                        *source_relation,
                                        *source_column_id,
                                    ),
                                )?;
                                input.insert(*source_column_id, value.clone());
                            }
                            target_row.push(
                                column
                                    .transform
                                    .evaluate(&kernel_model::Value::Product(input.into()))
                                    .map_err(TransportError::TransformExecution)?,
                            );
                        }
                        target_rows.push(target_row);
                    }
                    relations.insert(*target_relation, target_rows);
                }
            }
        }

        let state = DatabaseState {
            model: FiniteModel {
                carriers: source_state.model.carriers.clone(),
                fields: fields.into(),
                relations,
            },
            lifecycle: source_state.lifecycle.clone(),
        };
        kernel_validation::validate_state(&self.target, registry, &state)
            .map_err(TransportError::InvalidTarget)?;
        Ok(state)
    }

    pub fn transport_revision(
        &self,
        source: &kernel_revision::Revision,
        target_id: kernel_types::RevisionId,
        registry: &SemanticRegistry,
    ) -> Result<kernel_revision::Revision, TransportError> {
        self.transport_revision_with_query_placement1106(
            source,
            target_id,
            registry,
            &std::collections::BTreeMap::new(),
        )
    }

    /// Historical replay of the same Query values with the independently
    /// authenticated native occurrence placement, rather than dense rank IDs.
    pub fn transport_revision_with_query_placement1106(
        &self,
        source: &kernel_revision::Revision,
        target_id: kernel_types::RevisionId,
        registry: &SemanticRegistry,
        placements: &std::collections::BTreeMap<
            kernel_types::SemanticId,
            Vec<kernel_types::StableRowHandle>,
        >,
    ) -> Result<kernel_revision::Revision, TransportError> {
        if source.semantic_context() != &self.source {
            return Err(TransportError::SourceRevisionMismatch);
        }
        let mut state = self.transport_state(source.state(), registry, placements)?;
        // Total occurrence rewrites preserve coordinates, not the old epoch birth.
        for rewrite in &self.relation_rewrites {
            let (source_relation, target_relation, query) = match rewrite {
                PreparedMigrationRelationRewrite::Rows {
                    source_relation,
                    target_relation,
                    ..
                } => (*source_relation, *target_relation, None),
                PreparedMigrationRelationRewrite::Query { rewrite, .. } => {
                    let Some(query) = self.bag_occurrence_query1104(rewrite.target_relation) else {
                        continue;
                    };
                    (
                        query.source_relation(),
                        rewrite.target_relation,
                        Some(query),
                    )
                }
            };
            let Some(rows) = source.state().model.relations.get(&source_relation) else {
                continue;
            };
            if !rows.is_carrier_owned() {
                continue;
            }
            let projected = state
                .model
                .relations
                .remove(&target_relation)
                .and_then(|rows| rows.into_fresh_materialized_rows1698())
                .ok_or(TransportError::SourceRevisionMismatch)?;
            let mut carriers = Vec::new();
            carriers.try_reserve_exact(projected.len()).map_err(|_| {
                TransportError::RelationTransformExecution(
                    kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105,
                )
            })?;
            let mut projected = projected.into_iter();
            for rank in 0..rows.len() {
                let old = rows
                    .carrier_at(rank)
                    .ok_or(TransportError::SourceRevisionMismatch)?;
                if let Some(plan) = &query {
                    let row = old
                        .relation_row()
                        .ok_or(TransportError::SourceRevisionMismatch)?;
                    let Some(expected) = plan
                        .project(row, &self.source, registry)
                        .map_err(TransportError::RelationTransformExecution)?
                    else {
                        continue;
                    };
                    let row = projected
                        .next()
                        .ok_or(TransportError::SourceRevisionMismatch)?;
                    if expected != row {
                        return Err(TransportError::SourceRevisionMismatch);
                    }
                    carriers.push(Arc::new(kernel_model::Carrier::new_relation_occurrence(
                        target_relation,
                        Arc::new(row),
                        target_id,
                        old.occurrence(),
                        Arc::from([]),
                    )));
                } else {
                    let row = projected
                        .next()
                        .ok_or(TransportError::SourceRevisionMismatch)?;
                    carriers.push(Arc::new(kernel_model::Carrier::new_relation_occurrence(
                        target_relation,
                        Arc::new(row),
                        target_id,
                        old.occurrence(),
                        Arc::from([]),
                    )));
                }
            }
            if projected.next().is_some()
                || !state
                    .model
                    .relations
                    .insert_carriers(target_relation, carriers)
            {
                return Err(TransportError::SourceRevisionMismatch);
            }
        }
        for (&relation, handles) in placements {
            if !matches!(
                self.relation_slice(relation),
                Some(MigrationRelationSlice::Query { .. })
            ) || self.bag_occurrence_query1104(relation).is_some()
            {
                return Err(TransportError::SourceRevisionMismatch);
            }
            let rows = state
                .model
                .relations
                .remove(&relation)
                .and_then(|rows| rows.into_fresh_materialized_rows1698())
                .ok_or(TransportError::SourceRevisionMismatch)?;
            if rows.len() != handles.len() || handles.iter().any(|h| h.generation != 0) {
                return Err(TransportError::SourceRevisionMismatch);
            }
            let mut carriers = Vec::new();
            carriers.try_reserve_exact(rows.len()).map_err(|_| {
                TransportError::RelationTransformExecution(
                    kernel_query::RelQueryError::OccurrenceWorkBudgetExceeded1105,
                )
            })?;
            carriers.extend(
                rows.into_iter()
                    .zip(handles.iter().copied())
                    .map(|(row, h)| {
                        Arc::new(kernel_model::Carrier::new_relation_occurrence(
                            relation,
                            Arc::new(row),
                            target_id,
                            h,
                            Arc::from([]),
                        ))
                    }),
            );
            if !state.model.relations.insert_carriers(relation, carriers) {
                return Err(TransportError::SourceRevisionMismatch);
            }
        }
        kernel_revision::Revision::build(target_id, &self.target, registry, state)
            .map_err(TransportError::InvalidRevision)
    }

    #[must_use]
    pub fn source(&self) -> &SemanticContext {
        &self.source
    }

    #[must_use]
    pub fn target(&self) -> &SemanticContext {
        &self.target
    }
}

#[test]
fn cont1340_immutable_schema_program_shares_rewrites_but_compares_independent_input() {
    use kernel_schema::{Schema, SemanticContext, SemanticEnvironment};
    use kernel_types::{SchemaRevisionId, SemanticEnvId, SemanticId};
    let context = SemanticContext {
        schema: Schema::new(SchemaRevisionId::new(9)),
        environment: SemanticEnvironment::new(SemanticEnvId::new(3)),
    };
    let rows = || {
        (0..4096)
            .map(|id| {
                MigrationRelationRewrite::Rows(MigrationRowRewrite {
                    source_relation: SemanticId::new(id),
                    target_relation: SemanticId::new(id + 5000),
                    columns: Vec::new(),
                })
            })
            .collect::<Vec<_>>()
    };
    let original = SchemaMigrationProgram::new(context.clone(), Vec::new(), rows());
    let clone = original.clone();
    assert!(std::ptr::eq(original.target(), clone.target()));
    assert_eq!(
        original.relation_rewrites().as_ptr(),
        clone.relation_rewrites().as_ptr()
    );
    let independent = SchemaMigrationProgram::new(context.clone(), Vec::new(), rows());
    assert_ne!(
        original.relation_rewrites().as_ptr(),
        independent.relation_rewrites().as_ptr()
    );
    assert_eq!(original, independent);
    let mut changed = rows();
    changed[4095] = MigrationRelationRewrite::Rows(MigrationRowRewrite {
        source_relation: SemanticId::new(24),
        target_relation: SemanticId::new(4095 + 5000),
        columns: Vec::new(),
    });
    let mismatch = SchemaMigrationProgram::new(context, Vec::new(), changed);
    assert_ne!(original, mismatch);
    println!(
        "CONT1340_PROGRAM_OWNER rewrites=4096 exact_clone_pointer=true independent_value_equality=true last_edit_detected=true PASS"
    );
}

#[test]
fn cont1411_original_incidence_owner_is_exact_and_shared() {
    use kernel_query::{ExactQuery, Expr};
    use kernel_schema::{
        ObjectDef, RelationDef, RelationSemantics, ScalarType, Schema, SemanticEnvironment,
        TypeExpr,
    };
    use kernel_semantics::EquivalenceModule;
    use kernel_types::{SchemaRevisionId, SemanticEnvId, SemanticId};
    let [kind, relation, old_id, new_id, other, eq_id, eq_payload] =
        [14110, 14111, 14112, 14113, 14114, 14115, 14116].map(SemanticId::new);
    let mut registry = SemanticRegistry::default();
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(14110));
    environment.pin_module(
        eq_id,
        registry.install_equivalence(EquivalenceModule::HistoricalEntityIdExact(kind)),
    );
    environment.pin_module(
        eq_payload,
        registry.install_equivalence(EquivalenceModule::I64Exact),
    );
    let mk = |permuted: bool| {
        let mut schema = Schema::new(SchemaRevisionId::new(14110 + u64::from(permuted)));
        let object_id = if permuted { new_id } else { old_id };
        let mut columns = vec![
            TypeExpr::Scalar(ScalarType::HistoricalEntityId(kind)),
            TypeExpr::Scalar(ScalarType::I64),
        ];
        let mut equivalences = vec![eq_id, eq_payload];
        let mut names = vec![object_id, other];
        if permuted {
            columns.reverse();
            equivalences.reverse();
            names.reverse();
        }
        schema
            .define_relation_with_column_ids(
                RelationDef {
                    id: relation,
                    columns,
                    semantics: RelationSemantics::Set {
                        column_equivalences: equivalences,
                    },
                },
                names,
            )
            .unwrap();
        schema
            .define_object(ObjectDef {
                relation,
                entity_type: kind,
                identity_column: object_id,
            })
            .unwrap();
        SemanticContext {
            schema,
            environment: environment.clone(),
        }
    };
    let (source, target) = (mk(false), mk(true));
    let rewrite = MigrationRelationRewrite::Rows(MigrationRowRewrite {
        source_relation: relation,
        target_relation: relation,
        columns: [(other, other), (old_id, new_id)]
            .map(|(from, to)| MigrationColumnRewrite {
                source_columns: vec![from],
                target_column: to,
                transform: ExactQuery::new(Expr::ProductField {
                    input: Box::new(Expr::Input),
                    field: from,
                }),
            })
            .to_vec(),
    });
    let transport =
        SchemaMigrationTransport::verify(&source, &target, &registry, vec![], vec![rewrite])
            .unwrap();
    let cached = transport.migration_incidence1410.as_ref().unwrap();
    let direct = transport
        .form_migration_incidence1410()
        .unwrap()
        .into_owned1410();
    assert_eq!(cached.as_ref(), &direct);
    let cloned = transport.clone();
    assert!(Arc::ptr_eq(
        cached,
        cloned.migration_incidence1410.as_ref().unwrap()
    ));
    for current in [&transport, &cloned] {
        let proof = current.certify_migration_incidence_i0013().unwrap();
        assert!(
            proof.certifies(&source, &target) && proof.covers(relation) && !proof.covers(other)
        );
        assert!(!proof.certifies(&target, &source));
        let mut wrong = target.clone();
        wrong.environment.pin_module(
            eq_payload,
            registry.install_equivalence(EquivalenceModule::TextExact),
        );
        assert!(!proof.certifies(&source, &wrong));
    }
    assert!(
        kernel_revision::MigrationIncidenceCorrespondenceI0013::certify(
            &source,
            &target,
            BTreeMap::from([(relation, vec![0, 1])])
        )
        .is_none()
    );
}

#[test]
fn cont1511_verified_query_aliases_use_canonical_exact_owners() {
    use kernel_schema::{
        RelationDef, RelationSemantics, ScalarType, Schema, SemanticEnvironment, TypeExpr,
    };
    use kernel_semantics::EquivalenceModule;
    use kernel_types::{SchemaRevisionId, SemanticEnvId, SemanticId};
    let [a, b, x, y, z, eq] = [15_110, 15_111, 15_115, 15_116, 15_117, 15_118].map(SemanticId::new);
    let mut registry = SemanticRegistry::default();
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(15_110));
    environment.pin_module(
        eq,
        registry.install_equivalence(EquivalenceModule::I64Exact),
    );
    let context = |epoch, ids: &[SemanticId]| {
        let mut schema = Schema::new(SchemaRevisionId::new(epoch));
        for &id in ids {
            schema
                .define_relation(RelationDef {
                    id,
                    columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                    semantics: RelationSemantics::Bag {
                        column_equivalences: vec![eq],
                    },
                })
                .unwrap();
        }
        SemanticContext {
            schema,
            environment: environment.clone(),
        }
    };
    let source = context(15_110, &[a, b]);
    let target = context(15_111, &[z, b, y, x]);
    let union = |l, r| RelExpr::Union {
        left: Box::new(RelExpr::Scan(l)),
        right: Box::new(RelExpr::Scan(r)),
    };
    let expressions = [(z, union(b, a)), (y, union(a, b)), (x, union(a, b))];
    for reversed in [false, true] {
        let mut rewrites = expressions
            .iter()
            .map(|(target, transform)| {
                MigrationRelationRewrite::Query(RelationRewrite {
                    target_relation: *target,
                    transform: transform.clone(),
                })
            })
            .collect::<Vec<_>>();
        if reversed {
            rewrites.reverse();
        }
        let transport = SchemaMigrationProgram::new(target.clone(), vec![], rewrites)
            .verify(&source, &registry)
            .unwrap();
        let independent = |expr: &RelExpr| {
            expressions
                .iter()
                .filter(|(_, r)| r == expr)
                .map(|(target, _)| *target)
                .min()
        };
        for (relation, expr) in &expressions {
            assert_eq!(
                transport.query_initial_owner1510(*relation),
                independent(expr)
            );
            assert_eq!(
                transport.query_dependencies1462(*relation),
                Some(&BTreeSet::from([a, b]))
            );
            assert_eq!(transport.query_expression1105(*relation), Some(expr));
        }
        assert_eq!(transport.query_initial_owner1510(b), None);
    }
    println!(
        "CONT1511_QUERY_OWNER same_ast_alias=true same_dependency_reversed_union_not_alias=true canonical_semantic_id=true PASS"
    );
}

#[test]
fn cont1470_indexed_borrowed_transport_matches_original_route_and_plan() {
    use kernel_schema::{
        RelationDef, RelationSemantics, ScalarType, Schema, SemanticEnvironment, TypeExpr,
    };
    use kernel_semantics::EquivalenceModule;
    use kernel_types::{SchemaRevisionId, SemanticEnvId, SemanticId};
    let [left, right, linear, compound, other, eq] =
        [14_701, 14_702, 14_705, 14_703, 14_706, 14_707].map(SemanticId::new);
    let mut registry = SemanticRegistry::default();
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(14_701));
    environment.pin_module(
        eq,
        registry.install_equivalence(EquivalenceModule::I64Exact),
    );
    let context = |epoch, ids: &[SemanticId]| {
        let mut schema = Schema::new(SchemaRevisionId::new(epoch));
        for &id in ids {
            schema
                .define_relation(RelationDef {
                    id,
                    columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                    semantics: RelationSemantics::Bag {
                        column_equivalences: vec![eq],
                    },
                })
                .unwrap();
        }
        SemanticContext {
            schema,
            environment: environment.clone(),
        }
    };
    let source = context(14_701, &[left, right]);
    let target = context(14_702, &[linear, right, compound]);
    let expressions = [
        (linear, RelExpr::Scan(left)),
        (
            compound,
            RelExpr::Union {
                left: Box::new(RelExpr::Scan(left)),
                right: Box::new(RelExpr::Scan(right)),
            },
        ),
    ];
    let rewrites = expressions
        .iter()
        .map(|(target, transform)| {
            MigrationRelationRewrite::Query(RelationRewrite {
                target_relation: *target,
                transform: transform.clone(),
            })
        })
        .collect();
    let transport = SchemaMigrationProgram::new(target, vec![], rewrites)
        .verify(&source, &registry)
        .unwrap();
    for (id, expr) in expressions {
        let borrowed = transport.relation_slice_ref1462(id).unwrap();
        let wanted = expr.scan_relations();
        assert_eq!(borrowed.dependencies().collect::<BTreeSet<_>>(), wanted);
        assert!(std::ptr::eq(
            transport.query_dependencies1462(id).unwrap(),
            match borrowed {
                MigrationRelationSliceRef1462::Query {
                    source_relations, ..
                } => source_relations,
                _ => panic!("query"),
            }
        ));
        assert_eq!(transport.query_expression1105(id), Some(&expr));
        let old = kernel_query::LinearIslandNormalForm::compile_bag_occurrence1104(&expr, &source);
        let got = transport.bag_occurrence_query1104(id);
        assert_eq!(
            got.as_ref()
                .map(|p| (p.source_relation, p.program.as_ref())),
            old.as_ref().map(|(id, plan)| (*id, plan))
        );
        if let Some(got) = got {
            assert!(Arc::ptr_eq(
                &got.program,
                &transport.bag_occurrence_query1104(id).unwrap().program
            ));
        }
    }
    assert_eq!(
        transport
            .relation_slice_ref1462(right)
            .unwrap()
            .dependencies()
            .collect::<Vec<_>>(),
        vec![right]
    );
    assert!(transport.relation_slice_ref1462(other).is_none());
    println!(
        "CONT1470_INDEXED_TRANSPORT borrowed_original_dependencies=true exact_linear_plan=true same_compiled_owner=true missing_refused=true PASS"
    );
}
