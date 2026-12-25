//! A scoped speculative read world backed by one source-native staged Plan.
//!
//! This is an adapter over SourcePlan479's exact Physical/B1 overlay, not a
//! second planner or a materialized Revision. Each stage is transactional:
//! failures preserve both the pending effects and the observable read world.
use std::{
    collections::BTreeSet,
    sync::{Arc, Mutex},
};

use crate::{
    CommitOutcome, DetachedReadContext468, Error, ErrorKind, Id, Object, Query, RelationResult,
    Result, RevisionId, SemanticRuleExpr, SourceNativeDatabase466, SourcePlan479,
    SourcePlanCandidate479, TransactionId,
};

/// Admit a typed, identity-selective read against the SAME speculative
/// Physical overlay used by the causal query evaluator. A full hydrated
/// ObjectSet is intentionally not claimed here: declared Many/OwnedMany have
/// separate edge relations and need a speculative edge binder.
fn object_identity_query491<E: Object>(
    formation: &DetachedReadContext468,
    id: Id<E>,
) -> Result<Query> {
    // A typed semantic guard reads the inline object row but does not pretend
    // to bind separately declared Many/OwnedMany relationships. Their edges
    // remain available through require_many_targets490.
    formation.source_objects469::<E>()?;
    let column = E::identity_column().ok_or_else(|| {
        Error::new(
            ErrorKind::InvalidSchema,
            "typed speculative object has no identity column",
        )
    })?;
    let fields = E::fields();
    let field = fields.get(column).ok_or_else(|| {
        Error::new(
            ErrorKind::InvalidSchema,
            "typed speculative identity column is outside object schema",
        )
    })?;
    let equivalence = crate::EquivalenceId::new(crate::object::__semantic_id(
        "cfmd.object.field-equivalence.v1",
        E::KEY,
        field.semantic_name(),
    ));
    Ok(Query::scan(E::relation_id()).filter_eq(
        column,
        crate::Value::HistoricalEntityRef(crate::EntityRef {
            entity_type: E::type_id(),
            id: id.raw(),
        }),
        equivalence,
    ))
}

fn flat_identity_query490<E: Object>(
    formation: &DetachedReadContext468,
    id: Id<E>,
) -> Result<Query> {
    if !E::many_fields().is_empty() {
        return Err(Error::new(
            ErrorKind::InvalidPlan,
            "typed speculative flat read cannot hydrate declared Many/OwnedMany; use relational queries",
        ));
    }
    object_identity_query491::<E>(formation, id)
}

/// One shared semantic-rule evaluator: the same kernel implementation used by
/// the original scoped guard. The resulting full-row query capsule makes the
/// checked input reproducible at admission without persisting a Rust closure.
fn evaluate_object_rule491<E: Object>(
    formation: &DetachedReadContext468,
    result: &RelationResult,
    expression: SemanticRuleExpr,
) -> Result<()> {
    let row = match result.rows() {
        [row] => row,
        [] => {
            return Err(Error::new(
                ErrorKind::TransactionConflict,
                "typed semantic-rule requirement object is absent",
            ));
        }
        _ => {
            return Err(Error::new(
                ErrorKind::Cardinality,
                "typed semantic-rule identity has multiple source occurrences",
            ));
        }
    };
    let row = row
        .iter()
        .cloned()
        .map(Into::into)
        .collect::<Vec<kernel_model::Value>>();
    let rule = crate::schema::semantic_rule_to_kernel(expression);
    let relation = kernel_types::SemanticId::new(E::relation_id().raw());
    let context = formation.source.source_semantic_context460();
    let matched = kernel_validation::relation_row_rule_matches(
        &rule,
        relation,
        &row,
        context,
        &formation.registry,
    )
    .map_err(|error| {
        Error::new(
            ErrorKind::InvalidPlan,
            format!("source-native typed semantic rule evaluation rejected: {error:?}"),
        )
    })?;
    if matched {
        Ok(())
    } else {
        Err(Error::new(
            ErrorKind::TransactionConflict,
            "typed speculative semantic-rule requirement is not satisfied",
        ))
    }
}

fn decode_flat490<E: Object>(result: &RelationResult) -> Result<Option<E>> {
    match result.rows() {
        [] => Ok(None),
        [row] => E::from_row(row).map(Some),
        _ => Err(Error::new(
            ErrorKind::Cardinality,
            "speculative typed identity resolved to multiple Physical occurrences",
        )),
    }
}

fn require_flat_predicate490<E: Object>(
    value: Option<&E>,
    predicate: impl FnOnce(Option<&E>) -> bool,
) -> Result<()> {
    if predicate(value) {
        Ok(())
    } else {
        Err(Error::new(
            ErrorKind::TransactionConflict,
            "typed speculative requirement is not satisfied",
        ))
    }
}

/// The declared edge relation is separate from the inline owner row. Resolve
/// it by the typed schema descriptor and the same source-issued speculative
/// query path; never reinterpret the owner's inline object field as storage.
fn many_query490<E: Object, T: Object>(
    formation: &DetachedReadContext468,
    owner: Id<E>,
    field: &str,
) -> Result<Query> {
    formation.source_objects469::<E>()?;
    formation.source_objects469::<T>()?;
    let descriptor = E::many_fields()
        .into_iter()
        .find(|many| many.name() == field)
        .ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidSchema,
                "typed speculative Many field is not declared",
            )
        })?;
    if descriptor.target_type() != T::type_id() || descriptor.target_relation() != T::relation_id()
    {
        return Err(Error::new(
            ErrorKind::TypeMismatch,
            "typed speculative Many target differs from the declared object type",
        ));
    }
    Ok(Query::scan(descriptor.relation()).filter_eq(
        0,
        crate::Value::HistoricalEntityRef(crate::EntityRef {
            entity_type: E::type_id(),
            id: owner.raw(),
        }),
        descriptor.source_equivalence(),
    ))
}

/// Decode one explicitly declared direct Ref/Option<Ref> column from the
/// speculative owner row; never reinterpret Many's separate edge relation.
fn reference_identity491<E: Object, T: Object>(
    rows: &RelationResult,
    field: &str,
) -> Result<Option<Id<T>>> {
    let fields = E::fields();
    let column = fields
        .iter()
        .position(|item| item.name() == field)
        .ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidSchema,
                "source-native reference field is undeclared",
            )
        })?;
    let optional = match fields[column].role() {
        crate::ObjectFieldRole::Reference {
            target_type,
            target_relation,
            ..
        } if target_type == T::type_id() && target_relation == T::relation_id() => false,
        crate::ObjectFieldRole::OptionalReference {
            target_type,
            target_relation,
            ..
        } if target_type == T::type_id() && target_relation == T::relation_id() => true,
        _ => {
            return Err(Error::new(
                ErrorKind::TypeMismatch,
                "source-native Ref target/type does not match the declared column",
            ));
        }
    };
    let row = match rows.rows() {
        [row] => row,
        [] => {
            return Err(Error::new(
                ErrorKind::NotFound,
                "source-native reference owner is absent in speculative Physical",
            ));
        }
        _ => {
            return Err(Error::new(
                ErrorKind::Cardinality,
                "source-native reference owner has duplicate occurrences",
            ));
        }
    };
    let value = row.get(column).ok_or_else(|| {
        Error::new(
            ErrorKind::InvalidSchema,
            "source-native reference column missing from Physical row",
        )
    })?;
    let reference = match (optional, value) {
        (true, crate::Value::Option(None)) => return Ok(None),
        (true, crate::Value::Option(Some(value))) => value.as_ref(),
        (false, value) => value,
        _ => {
            return Err(Error::new(
                ErrorKind::TypeMismatch,
                "source-native optional reference has invalid encoding",
            ));
        }
    };
    match reference {
        crate::Value::HistoricalEntityRef(value) if value.entity_type == T::type_id() => {
            Ok(Some(Id::new(value.id)))
        }
        _ => Err(Error::new(
            ErrorKind::TypeMismatch,
            "source-native direct Ref has invalid historical target identity",
        )),
    }
}

fn decode_many_targets490<T: Object>(result: &RelationResult) -> Result<Vec<Id<T>>> {
    let mut ids = Vec::with_capacity(result.rows().len());
    for row in result.rows() {
        if row.len() != 4 {
            return Err(Error::new(
                ErrorKind::InvalidSchema,
                "speculative explicit Many edge is not a four-column source row",
            ));
        }
        match &row[1] {
            crate::Value::HistoricalEntityRef(reference)
                if reference.entity_type == T::type_id() =>
            {
                ids.push(Id::new(reference.id))
            }
            _ => {
                return Err(Error::new(
                    ErrorKind::TypeMismatch,
                    "speculative explicit Many edge has an invalid typed target",
                ));
            }
        }
    }
    Ok(ids)
}

/// Passive semantic requirement: unlike an active causal observation, its
/// row is selected from the *final* speculative successor at publication.
/// The typed evaluator is a monomorphized function pointer, not a retained
/// Object/Revision graph or a host closure supplied by the client.
/// Field-coordinate obligations are legitimate formation-world certificates
/// ONLY for rows proven identical in both the original pinned Physical source
/// and the stage at which the requirement was evaluated. An updated/newborn
/// row remains guarded by its existing relational capsule, never by fabricated
/// source-epoch field values. No retained relation catalog is constructed.
#[derive(Debug, Clone)]
struct SourceFieldGuard496 {
    query: Query,
    relation: crate::RelationId,
    entity: u128,
    identity_column: usize,
    expression: SemanticRuleExpr,
}

impl SourceFieldGuard496 {
    /// Source-certified predicate authority for a field or a JOINT field set.
    /// Called only after the exact formation Physical row has been shown equal
    /// to the stage row by `observe_source_stable496`.
    fn semantic_certificate497(
        &self,
        formation: &DetachedReadContext468,
        group_id: u32,
    ) -> Result<(
        Vec<(
            kernel_plan::RuntimeHistoryCoordinate,
            Option<kernel_model::Value>,
            Option<kernel_schema::SemanticRuleExpr>,
        )>,
        Option<kernel_plan::RuntimeJointCausalObservationGroup>,
    )> {
        let source = formation.execute(&self.query)?;
        let [row] = source.rows() else {
            return Err(Error::new(
                ErrorKind::InvariantViolation,
                "certified field rule lost its unique formation Physical row",
            ));
        };
        let relation = kernel_types::SemanticId::new(self.relation.raw());
        let owner = kernel_types::EntityId::new(self.entity);
        let context = formation.source.source_semantic_context460();
        let mut fields = BTreeSet::new();
        crate::runtime::collect_requirement_fields(&self.expression, &mut fields);
        if fields.len() == 1 {
            let field = *fields.iter().next().expect("one rule field");
            let id = kernel_types::SemanticId::new(field.raw());
            let ordinal = context
                .schema
                .relation_column_ordinal(relation, id)
                .ok_or_else(|| {
                    Error::new(ErrorKind::InvalidSchema, "field preservation has no column")
                })?;
            let value = row.get(ordinal).cloned().ok_or_else(|| {
                Error::new(
                    ErrorKind::InvalidSchema,
                    "field preservation has no Physical value",
                )
            })?;
            let rule =
                crate::runtime::bind_single_requirement_field_to_input(&self.expression, field)
                    .map(crate::schema::semantic_rule_to_kernel);
            let observations = [
                kernel_plan::RuntimeHistoryCoordinate::Field { field: id, owner },
                kernel_plan::RuntimeHistoryCoordinate::ObjectField {
                    relation,
                    field: id,
                    owner,
                },
            ]
            .into_iter()
            .map(|coordinate| (coordinate, Some(value.clone().into()), rule.clone()))
            .collect();
            return Ok((observations, None));
        }
        if fields.len() < 2 {
            return Ok((Vec::new(), None));
        }
        let mut observed_fields = std::collections::BTreeMap::new();
        for field in fields {
            let id = kernel_types::SemanticId::new(field.raw());
            let ordinal = context
                .schema
                .relation_column_ordinal(relation, id)
                .ok_or_else(|| {
                    Error::new(ErrorKind::InvalidSchema, "joint guard field has no column")
                })?;
            let value = row.get(ordinal).cloned().ok_or_else(|| {
                Error::new(
                    ErrorKind::InvalidSchema,
                    "joint guard missing Physical value",
                )
            })?;
            observed_fields.insert(id, value.into());
        }
        Ok((
            Vec::new(),
            Some(kernel_plan::RuntimeJointCausalObservationGroup {
                group_id,
                relation,
                owner,
                observed_fields,
                predicate: crate::schema::semantic_rule_to_kernel(self.expression.clone()),
            }),
        ))
    }

    fn observe_source_stable496(
        &self,
        formation: &DetachedReadContext468,
        observed: &RelationResult,
    ) -> Result<
        Vec<(
            kernel_plan::RuntimeHistoryCoordinate,
            Option<kernel_model::Value>,
        )>,
    > {
        let original = formation.execute(&self.query)?;
        if original.rows() != observed.rows() {
            return Ok(Vec::new());
        }
        let [row] = original.rows() else {
            return Ok(Vec::new());
        };
        let context = formation.source.source_semantic_context460();
        let relation = kernel_types::SemanticId::new(self.relation.raw());
        let owner = kernel_types::EntityId::new(self.entity);
        let mut fields = BTreeSet::new();
        crate::runtime::collect_requirement_fields(&self.expression, &mut fields);
        let identity = context
            .schema
            .relation_column_id(relation, self.identity_column)
            .ok_or_else(|| {
                Error::new(
                    ErrorKind::InvalidSchema,
                    "source-stable field guard lacks identity coordinate",
                )
            })?;
        let mut coordinates = vec![(
            kernel_plan::RuntimeHistoryCoordinate::LifecycleEntity { entity: owner },
            None,
        )];
        let mut field_ids = BTreeSet::from([identity]);
        field_ids.extend(
            fields
                .into_iter()
                .map(|field| kernel_types::SemanticId::new(field.raw())),
        );
        for field in field_ids {
            let ordinal = context
                .schema
                .relation_column_ordinal(relation, field)
                .ok_or_else(|| {
                    Error::new(
                        ErrorKind::InvalidSchema,
                        "source-stable field guard refers to undeclared field",
                    )
                })?;
            let exact = row.get(ordinal).cloned().ok_or_else(|| {
                Error::new(
                    ErrorKind::InvalidSchema,
                    "source-stable field guard is missing Physical column",
                )
            })?;
            let exact: kernel_model::Value = exact.into();
            coordinates.push((
                kernel_plan::RuntimeHistoryCoordinate::Field { field, owner },
                Some(exact.clone()),
            ));
            coordinates.push((
                kernel_plan::RuntimeHistoryCoordinate::ObjectField {
                    relation,
                    field,
                    owner,
                },
                Some(exact),
            ));
        }
        Ok(coordinates)
    }
}

#[derive(Debug, Clone)]
pub(crate) struct PassiveRule495 {
    field_guard496: SourceFieldGuard496,
    query: Query,
    expression: SemanticRuleExpr,
    evaluate: fn(&DetachedReadContext468, &RelationResult, SemanticRuleExpr) -> Result<()>,
    encoded: Vec<u8>,
}

pub(crate) fn source_passive_rule495<E: Object>(
    formation: &DetachedReadContext468,
    id: Id<E>,
    expression: SemanticRuleExpr,
) -> Result<PassiveRule495> {
    let query = object_identity_query491::<E>(formation, id)?;
    let identity_column = E::identity_column().ok_or_else(|| {
        Error::new(
            ErrorKind::InvalidSchema,
            "passive typed requirement lacks identity column",
        )
    })?;
    Ok(PassiveRule495 {
        field_guard496: SourceFieldGuard496 {
            query: query.clone(),
            relation: E::relation_id(),
            entity: id.raw(),
            identity_column,
            expression: expression.clone(),
        },
        query,
        expression: expression.clone(),
        evaluate: evaluate_object_rule491::<E>,
        encoded: crate::intent_journal::encode_guard_rule494(
            E::relation_id(),
            id.raw(),
            identity_column,
            &expression,
        ),
    })
}

#[derive(Debug, Default)]
struct StageCausalReads489 {
    sealed: bool,
    capsules: Vec<kernel_query::RelCausalCapsule>,
    declarative_guards494: Vec<Vec<u8>>,
    stable_guards496: Vec<(
        kernel_plan::RuntimeHistoryCoordinate,
        Option<kernel_model::Value>,
    )>,
    semantic_guards497: Vec<SourceFieldGuard496>,
}

/// A prefix sealed against the exact immutable formation. Stage admission is
/// eager; only its derived owned read view is materialized on first use.
#[derive(Debug)]
struct AdmittedStage1702 {
    plan: SourcePlan479,
    preview: crate::SourceEffectPreview478,
    materialized: std::sync::OnceLock<Result<SourcePlanCandidate479>>,
}
impl AdmittedStage1702 {
    fn new(plan: &SourcePlan479) -> Result<Arc<Self>> {
        let preview = plan.admit_stage1702()?;
        Ok(Arc::new(Self {
            plan: plan.clone(),
            preview,
            materialized: std::sync::OnceLock::new(),
        }))
    }
    fn candidate(&self) -> Result<&SourcePlanCandidate479> {
        self.materialized
            .get_or_init(|| self.plan.materialize_stage1702())
            .as_ref()
            .map_err(Clone::clone)
    }
}

#[derive(Debug, Clone)]
pub struct SourceScopedRead488 {
    formation: DetachedReadContext468,
    proposed: Option<Arc<AdmittedStage1702>>,
    stage_reads489: Option<Arc<Mutex<StageCausalReads489>>>,
    view_identity492: Arc<()>,
}

impl SourceScopedRead488 {
    pub(crate) fn same_view492(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.view_identity492, &other.view_identity492)
    }

    #[must_use]
    pub fn formation_revision(&self) -> RevisionId {
        self.formation.revision()
    }

    pub(crate) fn formation_reader942(&self) -> &DetachedReadContext468 {
        &self.formation
    }

    pub(crate) fn many_query942<S: Object, T: Object>(
        &self,
        owner: Id<S>,
        field: &str,
    ) -> Result<Query> {
        let edges = many_query490::<S, T>(&self.formation, owner, field)?;
        let relationship = S::many_fields()
            .into_iter()
            .find(|entry| entry.name() == field)
            .ok_or_else(|| {
                Error::new(
                    ErrorKind::InvalidSchema,
                    "speculative Many query has no declared relation",
                )
            })?;
        let identity = T::identity_column().ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidSchema,
                "speculative Many target has no typed identity",
            )
        })?;
        Ok(Query::scan(T::relation_id())
            .join_eq(edges, identity, 1, relationship.target_equivalence())
            .project((0..T::fields().len()).collect::<Vec<_>>()))
    }

    pub(crate) fn read_query942<V>(
        &self,
        query: &Query,
        decode: impl FnOnce(&RelationResult) -> Result<V>,
    ) -> Result<V> {
        self.read_lazy_checked493(query, decode)
    }

    /// The effect is an unpublished speculative successor, not a durable
    /// revision number. Queries use the exact FIFO overlay of SourcePlan479.
    pub fn execute(&self, query: &Query) -> Result<RelationResult> {
        if let Some(proposed) = &self.proposed {
            proposed.candidate()?.execute(query)
        } else {
            self.formation.execute(query)
        }
    }

    /// Typed inline-row read from the currently accepted speculative world.
    /// Direct Ref fields expose their typed identities, but are NOT rebound to
    /// a different source for `load()`: this decoder does not claim recursive
    /// ObjectSet hydration. Use a relational query for explicit Many edges.
    pub fn get_flat490<E: Object>(&self, id: Id<E>) -> Result<Option<E>> {
        let query = flat_identity_query490::<E>(&self.formation, id)?;
        decode_flat490(&self.execute(&query)?)
    }

    /// Capture a successful lazy traversal as a durable causal observation
    /// only while its source-issued stage is active. Ordinary detached readers
    /// retain the explicitly non-causal read contract.
    fn read_lazy_checked493<V>(
        &self,
        query: &Query,
        decode: impl FnOnce(&RelationResult) -> Result<V>,
    ) -> Result<V> {
        let Some(capture) = &self.stage_reads489 else {
            return decode(&self.execute(query)?);
        };
        {
            let reads = capture
                .lock()
                .map_err(|_| Error::new(ErrorKind::Internal, "lazy read causal lock poisoned"))?;
            if reads.sealed {
                return Err(Error::new(
                    ErrorKind::InvalidPlan,
                    "lazy read cannot use a sealed stage reader",
                ));
            }
        }
        let (rows, capsule) = self.execute_with_capsule489(query)?;
        // Bind/decode first. Failed materialization is NOT a durable read,
        // including failures handled by the callback before stage acceptance.
        let value = decode(&rows)?;
        let mut reads = capture
            .lock()
            .map_err(|_| Error::new(ErrorKind::Internal, "lazy read causal lock poisoned"))?;
        if reads.sealed {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "lazy read completed after stage sealing",
            ));
        }
        reads.capsules.push(capsule);
        Ok(value)
    }

    /// Hydrate all declared lazy fields from this exact speculative view.
    /// During a live stage, obtaining the owner records its identity-selective
    /// full-row capsule; later Ref/Many loads record their own dependencies.
    pub fn get_object492<E: Object>(&self, id: Id<E>) -> Result<Option<E>> {
        if self.proposed.is_none() && self.stage_reads489.is_none() {
            let Some(row) = self
                .formation
                .source_objects469::<E>()?
                .identity_row1066(id)?
            else {
                return Ok(None);
            };
            let mut value = E::from_row(&row)?;
            value.__bind_speculative_relations492(self)?;
            return Ok(Some(value));
        }
        let query = object_identity_query491::<E>(&self.formation, id)?;
        self.read_lazy_checked493(&query, |rows| {
            let mut value = decode_flat490::<E>(rows)?;
            if let Some(value) = value.as_mut() {
                value.__bind_speculative_relations492(self)?;
            }
            Ok(value)
        })
    }

    pub(crate) fn get_object_bound1076<E: Object>(
        &self,
        id: Id<E>,
        binding: &std::sync::OnceLock<crate::runtime::SourceObjectReadBinding1076>,
    ) -> Result<Option<E>> {
        if !E::__STATIC_READ_BINDING1076 || self.proposed.is_some() || self.stage_reads489.is_some()
        {
            return self.get_object492(id);
        }
        let binding = if let Some(binding) = binding.get() {
            binding
        } else {
            let certified =
                crate::runtime::SourceObjectSet469::<E>::certify_read_binding1076(&self.formation)?;
            let _ = binding.set(certified);
            binding
                .get()
                .expect("successful typed read binding publication")
        };
        let Some(row) = crate::runtime::SourceObjectSet469::<E>::identity_row_bound1076(
            &self.formation,
            binding,
            id,
        )?
        else {
            return Ok(None);
        };
        let mut value = E::from_row(&row)?;
        value.__bind_speculative_relations492(self)?;
        Ok(Some(value))
    }

    /// Hydrate a generated collection from the same speculative Physical/B1 view.
    /// Ref/Many remain lazily bound to this exact source snapshot, not a full Revision.
    pub fn all_objects530<E: Object>(&self) -> Result<Vec<E>> {
        self.formation.source_objects469::<E>()?;
        let rows = self.execute(&Query::scan(E::relation_id()))?;
        rows.rows()
            .iter()
            .map(|row| {
                let mut entity = E::from_row(row)?;
                entity.__bind_speculative_relations492(self)?;
                Ok(entity)
            })
            .collect()
    }

    /// Counts Physical occurrences without synthesizing a full relation catalogue.
    pub fn count_objects530<E: Object>(&self) -> Result<usize> {
        self.formation.source_objects469::<E>()?;
        let query = Query::scan(E::relation_id());
        if let Some(proposed) = &self.proposed {
            proposed
                .candidate()?
                .causal_core489()
                .count_source_scan1709(&query)
        } else {
            self.formation.count_source_scan1709(&query)
        }
    }

    /// One complete Many/OwnedMany load is one provisional causal group:
    /// read the edge membership and every target from an isolated capture,
    /// then append all receipts only after every target was decoded/bound.
    /// An absent target, corrupt edge or sealed callback leaves no partial
    /// observations, even if the caller chooses to handle the error.
    pub(crate) fn load_many_atomic493<T: Object>(
        &self,
        owner: u128,
        field: &str,
        selector: fn(&Self, u128, &str) -> Result<Vec<u128>>,
    ) -> Result<Vec<T>> {
        let Some(parent) = &self.stage_reads489 else {
            let ids = selector(self, owner, field)?;
            return ids
                .into_iter()
                .map(|id| {
                    self.get_object492::<T>(Id::new(id))?.ok_or_else(|| {
                        Error::new(
                            ErrorKind::NotFound,
                            "speculative Many edge targets an absent object",
                        )
                    })
                })
                .collect();
        };
        {
            let current = parent.lock().map_err(|_| {
                Error::new(ErrorKind::Internal, "lazy traversal causal lock poisoned")
            })?;
            if current.sealed {
                return Err(Error::new(
                    ErrorKind::InvalidPlan,
                    "lazy traversal cannot use a sealed stage reader",
                ));
            }
        }
        let provisional = Arc::new(Mutex::new(StageCausalReads489::default()));
        let mut isolated = self.clone();
        isolated.stage_reads489 = Some(Arc::clone(&provisional));
        let ids = selector(&isolated, owner, field)?;
        let mut values = Vec::with_capacity(ids.len());
        for id in ids {
            let mut value = isolated.get_object492::<T>(Id::new(id))?.ok_or_else(|| {
                Error::new(
                    ErrorKind::NotFound,
                    "speculative Many edge targets an absent object",
                )
            })?;
            // Do not leave a temporary capture as the binding of returned
            // children: subsequent lazy traversals belong to the parent stage.
            value.__bind_speculative_relations492(self)?;
            values.push(value);
        }
        let mut pending = provisional.lock().map_err(|_| {
            Error::new(
                ErrorKind::Internal,
                "provisional lazy traversal lock poisoned",
            )
        })?;
        let mut current = parent
            .lock()
            .map_err(|_| Error::new(ErrorKind::Internal, "lazy traversal causal lock poisoned"))?;
        if current.sealed {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "lazy traversal finished after stage sealing",
            ));
        }
        current.capsules.append(&mut pending.capsules);
        Ok(values)
    }

    /// Read explicit Many/OwnedMany target identities, including staged edge
    /// changes. Multiplicity is preserved; this does not falsely hydrate an
    /// inline Many collection or silently deduplicate a Bag relation.
    pub fn many_targets490<E: Object, T: Object>(
        &self,
        owner: Id<E>,
        field: &str,
    ) -> Result<Vec<Id<T>>> {
        let query = many_query490::<E, T>(&self.formation, owner, field)?;
        decode_many_targets490(&self.execute(&query)?)
    }

    /// A lazy declared Many/OwnedMany field is a distinct API contract from
    /// the explicitly non-causal `many_targets490` query. Capture its edge
    /// membership only during a live scoped stage; explicit queries preserve
    /// the CONT490 non-causal behavior and opt in through observe/require.
    pub(crate) fn many_targets_lazy493<E: Object, T: Object>(
        &self,
        owner: Id<E>,
        field: &str,
    ) -> Result<Vec<Id<T>>> {
        let query = many_query490::<E, T>(&self.formation, owner, field)?;
        self.read_lazy_checked493(&query, decode_many_targets490::<T>)
    }

    /// Resolve a direct Ref/Option<Ref> from a speculative owner to an
    /// independently decoded flat target. Unlike the detached Ref::load(),
    /// both hops are read from this precise speculative overlay, never the
    /// original formation snapshot. Targets declaring Many are intentionally
    /// excluded until a genuine speculative relationship binder exists.
    pub fn get_reference_flat491<E: Object, T: Object>(
        &self,
        owner: Id<E>,
        field: &str,
    ) -> Result<Option<T>> {
        if !T::many_fields().is_empty() {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "speculative direct Ref target requires explicit edge hydration",
            ));
        }
        self.formation.source_objects469::<T>()?;
        let rows = self.execute(&object_identity_query491::<E>(&self.formation, owner)?)?;
        let target = reference_identity491::<E, T>(&rows, field)?;
        target
            .map(|id| {
                let query = flat_identity_query490::<T>(&self.formation, id)?;
                decode_flat490::<T>(&self.execute(&query)?)?.ok_or_else(|| {
                    Error::new(
                        ErrorKind::NotFound,
                        "speculative direct Ref target is absent",
                    )
                })
            })
            .transpose()
    }

    /// Stage-local two-hop requirement: both owner and target query capsules
    /// become one provisional group, appended only after all decoding and the
    /// predicate succeed. A missing optional Ref captures only the owner row.
    pub fn require_reference_flat491<E: Object, T: Object>(
        &self,
        owner: Id<E>,
        field: &str,
        predicate: impl FnOnce(Option<&T>) -> bool,
    ) -> Result<()> {
        let capture = self.stage_reads489.as_ref().ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidPlan,
                "speculative Ref requirement needs active stage",
            )
        })?;
        let mut reads = capture.lock().map_err(|_| {
            Error::new(
                ErrorKind::Internal,
                "speculative Ref requirement lock poisoned",
            )
        })?;
        if reads.sealed {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "speculative Ref requirement reader is sealed",
            ));
        }
        let (target, capsules) = self.reference_observation491::<E, T>(owner, field)?;
        if !predicate(target.as_ref()) {
            return Err(Error::new(
                ErrorKind::TransactionConflict,
                "speculative Ref requirement is not satisfied",
            ));
        }
        reads.capsules.extend(capsules);
        Ok(())
    }

    fn reference_observation491<E: Object, T: Object>(
        &self,
        owner: Id<E>,
        field: &str,
    ) -> Result<(Option<T>, Vec<kernel_query::RelCausalCapsule>)> {
        if !T::many_fields().is_empty() {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "speculative Ref target requires explicit edge hydration",
            ));
        }
        self.formation.source_objects469::<T>()?;
        let (rows, owner_capsule) =
            self.execute_with_capsule489(&object_identity_query491::<E>(&self.formation, owner)?)?;
        let mut capsules = vec![owner_capsule];
        let target = reference_identity491::<E, T>(&rows, field)?;
        let value = if let Some(id) = target {
            let (rows, target_capsule) =
                self.execute_with_capsule489(&flat_identity_query490::<T>(&self.formation, id)?)?;
            let value = decode_flat490::<T>(&rows)?.ok_or_else(|| {
                Error::new(ErrorKind::NotFound, "speculative Ref target is absent")
            })?;
            capsules.push(target_capsule);
            Some(value)
        } else {
            None
        };
        Ok((value, capsules))
    }

    /// Observe an explicit typed edge relation inside a live stage. The same
    /// relational receipt captures the typed result and its intent prefix.
    pub fn observe_many_targets490<E: Object, T: Object>(
        &self,
        owner: Id<E>,
        field: &str,
    ) -> Result<Vec<Id<T>>> {
        let query = many_query490::<E, T>(&self.formation, owner, field)?;
        decode_many_targets490(&self.observe489(&query)?)
    }

    /// Stage-local typed edge requirement, including a guarded empty edge
    /// set. Failed predicates never enter the callback's provisional receipt
    /// sequence, even if the callback elects to handle the error itself.
    pub fn require_many_targets490<E: Object, T: Object>(
        &self,
        owner: Id<E>,
        field: &str,
        predicate: impl FnOnce(&[Id<T>]) -> bool,
    ) -> Result<()> {
        let capture = self.stage_reads489.as_ref().ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidPlan,
                "typed Many requirement needs an active scoped stage",
            )
        })?;
        let mut reads = capture.lock().map_err(|_| {
            Error::new(
                ErrorKind::Internal,
                "typed Many scoped requirement lock poisoned",
            )
        })?;
        if reads.sealed {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "typed Many scoped requirement reader is sealed",
            ));
        }
        let query = many_query490::<E, T>(&self.formation, owner, field)?;
        let (rows, capsule) = self.execute_with_capsule489(&query)?;
        let members = decode_many_targets490::<T>(&rows)?;
        if !predicate(&members) {
            return Err(Error::new(
                ErrorKind::TransactionConflict,
                "typed speculative Many requirement is not satisfied",
            ));
        }
        reads.capsules.push(capsule);
        Ok(())
    }

    /// Evaluates the existing typed SemanticRuleExpr vocabulary against one
    /// speculative object occurrence. Unlike get_flat490, this is valid for
    /// owners with separately declared Many/OwnedMany: it never decodes an
    /// incomplete domain object, and reads only the certified inline row.
    pub fn require_rule491<E: Object>(
        &self,
        id: Id<E>,
        expression: SemanticRuleExpr,
    ) -> Result<()> {
        let capture = self.stage_reads489.as_ref().ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidPlan,
                "typed semantic rule requires an active scoped stage",
            )
        })?;
        let mut reads = capture.lock().map_err(|_| {
            Error::new(
                ErrorKind::Internal,
                "typed semantic rule causal lock poisoned",
            )
        })?;
        if reads.sealed {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "typed semantic rule stage reader is sealed",
            ));
        }
        let query = object_identity_query491::<E>(&self.formation, id)?;
        let (rows, capsule) = self.execute_with_capsule489(&query)?;
        evaluate_object_rule491::<E>(&self.formation, &rows, expression.clone())?;
        let identity_column = E::identity_column().ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidSchema,
                "typed source guard lacks identity column",
            )
        })?;
        let stable = SourceFieldGuard496 {
            query: query.clone(),
            relation: E::relation_id(),
            entity: id.raw(),
            identity_column,
            expression: expression.clone(),
        }
        .observe_source_stable496(&self.formation, &rows)?;
        if !stable.is_empty() {
            reads.semantic_guards497.push(SourceFieldGuard496 {
                query: query.clone(),
                relation: E::relation_id(),
                entity: id.raw(),
                identity_column,
                expression: expression.clone(),
            });
        }
        reads.stable_guards496.extend(stable);
        reads
            .declarative_guards494
            .push(crate::intent_journal::encode_guard_rule494(
                E::relation_id(),
                id.raw(),
                identity_column,
                &expression,
            ));
        reads.capsules.push(capsule);
        Ok(())
    }

    /// A typed stage-local requirement. Its full-row query capsule is appended
    /// to the durable stage only AFTER the predicate succeeds; a failing
    /// requirement cannot contaminate an otherwise accepted stage.
    pub fn require_flat490<E: Object>(
        &self,
        id: Id<E>,
        predicate: impl FnOnce(Option<&E>) -> bool,
    ) -> Result<()> {
        let capture = self.stage_reads489.as_ref().ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidPlan,
                "typed requirement needs an active scoped stage",
            )
        })?;
        let mut reads = capture.lock().map_err(|_| {
            Error::new(
                ErrorKind::Internal,
                "typed scoped requirement lock poisoned",
            )
        })?;
        if reads.sealed {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "typed scoped requirement reader is sealed",
            ));
        }
        let query = flat_identity_query490::<E>(&self.formation, id)?;
        let (rows, capsule) = self.execute_with_capsule489(&query)?;
        let value = decode_flat490::<E>(&rows)?;
        require_flat_predicate490(value.as_ref(), predicate)?;
        reads.capsules.push(capsule);
        Ok(())
    }

    fn execute_with_capsule489(
        &self,
        query: &Query,
    ) -> Result<(RelationResult, kernel_query::RelCausalCapsule)> {
        if let Some(proposed) = &self.proposed {
            proposed
                .candidate()?
                .causal_core489()
                .execute_observed489(query)
        } else {
            crate::source_candidate478::ExactCandidateCore478::formation_observation_reader489(
                self.formation.clone(),
            )
            .execute_observed489(query)
        }
    }

    /// Record a durable causal read inside a stage callback. Reads are
    /// provisional until that stage is accepted. Retained stage readers are
    /// sealed immediately after the callback to prevent late observations.
    pub fn observe489(&self, query: &Query) -> Result<RelationResult> {
        let capture = self.stage_reads489.as_ref().ok_or_else(|| Error::new(
            ErrorKind::InvalidPlan,
            "causal read requires an active source-native stage; use scope.observe489 outside stage"))?;
        let mut reads = capture.lock().map_err(|_| {
            Error::new(
                ErrorKind::Internal,
                "scoped stage causal read lock poisoned",
            )
        })?;
        if reads.sealed {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "scoped stage causal read is sealed",
            ));
        }
        let (result, capsule) = self.execute_with_capsule489(query)?;
        reads.capsules.push(capsule);
        Ok(result)
    }
}

#[derive(Debug, Clone)]
pub struct SourceScopedContext488 {
    formation: DetachedReadContext468,
    plan: SourcePlan479,
    proposed: Option<Arc<AdmittedStage1702>>,
    observations489: Vec<kernel_plan::RuntimeRelationalCausalObservation>,
    declarative_guards494: Vec<Vec<u8>>,
    passive_rules495: Vec<PassiveRule495>,
    stable_guards496: Vec<(
        kernel_plan::RuntimeHistoryCoordinate,
        Option<kernel_model::Value>,
    )>,
    semantic_guards497: Vec<SourceFieldGuard496>,
    view_identity492: Arc<()>,
}

impl SourceScopedContext488 {
    pub(crate) fn from_formation(formation: DetachedReadContext468) -> Self {
        Self {
            plan: SourcePlan479::new(formation.clone()),
            formation,
            proposed: None,
            observations489: Vec::new(),
            declarative_guards494: Vec::new(),
            passive_rules495: Vec::new(),
            stable_guards496: Vec::new(),
            semantic_guards497: Vec::new(),
            view_identity492: Arc::new(()),
        }
    }

    /// Import an already source-certified IntentJournal plan and passive
    /// requirements into this SAME scoped issuer, not a separate planner.
    pub(crate) fn from_source_journal495(
        plan: SourcePlan479,
        passive: Vec<PassiveRule495>,
    ) -> Result<Self> {
        let mut context = Self::from_formation(plan.source_formation495().clone());
        context.proposed = if plan.is_empty484() {
            None
        } else {
            Some(AdmittedStage1702::new(&plan)?)
        };
        context.plan = plan;
        context.passive_rules495 = passive;
        Ok(context)
    }

    pub(crate) fn formation_source639(&self) -> &DetachedReadContext468 {
        &self.formation
    }

    #[must_use]
    pub fn formation_revision(&self) -> RevisionId {
        self.formation.revision()
    }

    #[must_use]
    pub fn has_staged_effects(&self) -> bool {
        !self.plan.is_empty484()
    }

    #[must_use]
    pub fn read(&self) -> SourceScopedRead488 {
        SourceScopedRead488 {
            formation: self.formation.clone(),
            proposed: self.proposed.clone(),
            stage_reads489: None,
            view_identity492: Arc::clone(&self.view_identity492),
        }
    }

    pub fn execute(&self, query: &Query) -> Result<RelationResult> {
        self.read().execute(query)
    }

    /// Full object view with explicit, lazily bound relationships.
    pub fn get_object492<E: Object>(&self, id: Id<E>) -> Result<Option<E>> {
        self.read().get_object492(id)
    }

    pub(crate) fn get_object_bound1076<E: Object>(
        &self,
        id: Id<E>,
        binding: &std::sync::OnceLock<crate::runtime::SourceObjectReadBinding1076>,
    ) -> Result<Option<E>> {
        self.read().get_object_bound1076(id, binding)
    }

    /// Read typed inline fields from the latest accepted speculative stage.
    /// This is deliberately non-causal, like `execute`; for a durable typed
    /// requirement use `require_flat490`.
    pub fn get_flat490<E: Object>(&self, id: Id<E>) -> Result<Option<E>> {
        self.read().get_flat490(id)
    }

    pub fn get_reference_flat491<E: Object, T: Object>(
        &self,
        owner: Id<E>,
        field: &str,
    ) -> Result<Option<T>> {
        self.read().get_reference_flat491::<E, T>(owner, field)
    }

    /// Durable two-hop owner/target requirement in the same rowless causal
    /// protocol. Both capsules have one exact source-issued intent prefix.
    pub fn require_reference_flat491<E: Object, T: Object>(
        &mut self,
        owner: Id<E>,
        field: &str,
        predicate: impl FnOnce(Option<&T>) -> bool,
    ) -> Result<()> {
        let prefix = self.plan.causal_prefix489()?;
        let (target, capsules) = self.read().reference_observation491::<E, T>(owner, field)?;
        if !predicate(target.as_ref()) {
            return Err(Error::new(
                ErrorKind::TransactionConflict,
                "speculative Ref requirement is not satisfied",
            ));
        }
        self.record_capsules_atomic491(prefix, capsules)
    }

    pub fn many_targets490<E: Object, T: Object>(
        &self,
        owner: Id<E>,
        field: &str,
    ) -> Result<Vec<Id<T>>> {
        self.read().many_targets490::<E, T>(owner, field)
    }

    /// Explicit typed edge requirement outside a callback. This publishes a
    /// causal obligation only when the caller accepts the decoded identities.
    pub fn require_many_targets490<E: Object, T: Object>(
        &mut self,
        owner: Id<E>,
        field: &str,
        predicate: impl FnOnce(&[Id<T>]) -> bool,
    ) -> Result<()> {
        let prefix = self.plan.causal_prefix489()?;
        let query = many_query490::<E, T>(&self.formation, owner, field)?;
        let (rows, capsule) = self.read().execute_with_capsule489(&query)?;
        let members = decode_many_targets490::<T>(&rows)?;
        if !predicate(&members) {
            return Err(Error::new(
                ErrorKind::TransactionConflict,
                "typed speculative Many requirement is not satisfied",
            ));
        }
        self.record_observation489(prefix, capsule)
    }

    /// Admit an identity-selective typed requirement against the same query
    /// state as its durable relational causal capsule. An absent row can be
    /// explicitly required using `|row| row.is_none()`; neither a failed
    /// predicate nor a decoding error appends a receipt.
    /// Durable typed semantic-rule requirement over one speculative inline
    /// row, including objects declaring explicit Many/OwnedMany edge fields.
    /// The original kernel SemanticRuleExpr evaluator is reused unchanged;
    /// the complete relation-row causal capsule guards its observed input.
    pub fn require_rule491<E: Object>(
        &mut self,
        id: Id<E>,
        expression: SemanticRuleExpr,
    ) -> Result<()> {
        let prefix = self.plan.causal_prefix489()?;
        let query = object_identity_query491::<E>(&self.formation, id)?;
        let (rows, capsule) = self.read().execute_with_capsule489(&query)?;
        evaluate_object_rule491::<E>(&self.formation, &rows, expression.clone())?;
        let identity_column = E::identity_column().ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidSchema,
                "typed source guard lacks identity column",
            )
        })?;
        let encoded = crate::intent_journal::encode_guard_rule494(
            E::relation_id(),
            id.raw(),
            identity_column,
            &expression,
        );
        let stable = SourceFieldGuard496 {
            query: query.clone(),
            relation: E::relation_id(),
            entity: id.raw(),
            identity_column,
            expression: expression.clone(),
        }
        .observe_source_stable496(&self.formation, &rows)?;
        self.record_observation489(prefix, capsule)?;
        if !stable.is_empty() {
            self.semantic_guards497.push(SourceFieldGuard496 {
                query,
                relation: E::relation_id(),
                entity: id.raw(),
                identity_column,
                expression,
            });
        }
        self.stable_guards496.extend(stable);
        self.declarative_guards494.push(encoded);
        Ok(())
    }

    /// Declare an IntentJournal-compatible *passive* semantic precondition.
    /// The object need not exist, and the predicate need not hold, at the
    /// point of declaration. It is evaluated against the COMPLETE staged
    /// Physical/B1 successor at commit, after all mutations. The durable
    /// causal capsule is issued against that same exact final intent prefix.
    /// No live database/root is retained by the declaration.
    pub fn passive_require_rule495<E: Object>(
        &mut self,
        id: Id<E>,
        expression: SemanticRuleExpr,
    ) -> Result<()> {
        self.passive_rules495.push(source_passive_rule495::<E>(
            &self.formation,
            id,
            expression,
        )?);
        Ok(())
    }

    /// Verify all passive requirements on the final proposed candidate and
    /// construct their source-issued observations atomically. Failed guards
    /// leave the scope, its old receipts and its exact staged plan unchanged.
    fn passive_observations495(
        &self,
    ) -> Result<Vec<kernel_plan::RuntimeRelationalCausalObservation>> {
        if self.passive_rules495.is_empty() {
            return Ok(Vec::new());
        }
        let prefix = self.plan.causal_prefix489()?;
        let read = self.read();
        let start = self.observations489.len();
        let mut receipts = Vec::with_capacity(self.passive_rules495.len());
        for rule in &self.passive_rules495 {
            let (rows, capsule) = read.execute_with_capsule489(&rule.query)?;
            (rule.evaluate)(&self.formation, &rows, rule.expression.clone())?;
            let next = start.checked_add(receipts.len()).ok_or_else(|| {
                Error::new(
                    ErrorKind::ResourceLimit,
                    "passive requirement observation count overflow",
                )
            })?;
            let observation_id = u32::try_from(next).map_err(|_| {
                Error::new(
                    ErrorKind::ResourceLimit,
                    "passive requirement observation ids exhausted",
                )
            })?;
            receipts.push(kernel_plan::RuntimeRelationalCausalObservation {
                observation_id,
                observed_revision: kernel_types::RevisionId::new(self.formation.revision().raw()),
                intent_prefix: prefix.clone(),
                capsule,
                plan_factor_count_proof700: None,
                multi_root_count_proof703: None,
                mixed_count_sum_proof707: None,
                forest_cohort_receipt732: None,
            });
        }
        Ok(receipts)
    }

    /// Source-epoch field coordinates complement, but never replace, exact
    /// speculative query capsules. Only source-stable typed requirements can
    /// contribute. Newborn and locally changed rows contribute no coordinates.
    fn field_footprint496(&self) -> Result<Option<kernel_plan::RuntimeGuardObservationFootprint>> {
        let mut source_exact = self.stable_guards496.clone();
        let mut certified_rules = self.semantic_guards497.clone();
        let read = self.read();
        for requirement in &self.passive_rules495 {
            let rows = read.execute(&requirement.query)?;
            // The calling commit has already evaluated every passive predicate.
            let coordinates = requirement
                .field_guard496
                .observe_source_stable496(&self.formation, &rows)?;
            if !coordinates.is_empty() {
                certified_rules.push(requirement.field_guard496.clone());
                source_exact.extend(coordinates);
            }
        }
        let mut predicates = source_exact
            .into_iter()
            .map(|(coordinate, value)| (coordinate, value, None))
            .collect::<Vec<_>>();
        let mut groups = Vec::new();
        for rule in &certified_rules {
            let id = u32::try_from(groups.len()).map_err(|_| {
                Error::new(
                    ErrorKind::ResourceLimit,
                    "joint guard group id space exhausted",
                )
            })?;
            let (values, group) = rule.semantic_certificate497(&self.formation, id)?;
            predicates.extend(values);
            if let Some(group) = group {
                groups.push(group);
            }
        }
        Ok(
            kernel_plan::RuntimeGuardObservationFootprint::with_exact_values_rules_and_groups(
                kernel_types::RevisionId::new(self.formation.revision().raw()),
                predicates,
                groups,
            ),
        )
    }

    /// Diagnostics for the additional formation-world coordinate certificate.
    /// Zero means rowless causal capsules alone protect future-world guards;
    /// this is expected for newborn and locally rewritten rows.
    pub fn source_stable_guard_coordinate_count496(&self) -> Result<usize> {
        Ok(self
            .field_footprint496()?
            .map_or(0, |footprint| footprint.coordinates().len()))
    }

    /// Count complete multi-field predicates certified against the pinned
    /// formation Physical world (diagnostic; not a stale-rebase admission claim).
    pub fn source_stable_joint_guard_count497(&self) -> Result<usize> {
        Ok(self
            .field_footprint496()?
            .map_or(0, |footprint| footprint.joint_groups().len()))
    }

    #[must_use]
    pub fn passive_requirement_count495(&self) -> usize {
        self.passive_rules495.len()
    }

    pub fn require_flat490<E: Object>(
        &mut self,
        id: Id<E>,
        predicate: impl FnOnce(Option<&E>) -> bool,
    ) -> Result<()> {
        let prefix = self.plan.causal_prefix489()?;
        let query = flat_identity_query490::<E>(&self.formation, id)?;
        let (rows, capsule) = self.read().execute_with_capsule489(&query)?;
        let value = decode_flat490::<E>(&rows)?;
        require_flat_predicate490(value.as_ref(), predicate)?;
        self.record_observation489(prefix, capsule)
    }

    /// Stage a *source-certified* typed effect. The closure observes the
    /// previously accepted speculative read world. A rejected stage must not
    /// poison the plan or change any previously visible query result.
    ///
    /// Deliberately does not promise the old Context's causal-read footprint;
    /// that is a separate durable kernel contract still to be migrated.
    pub fn stage(
        &mut self,
        mutation: impl FnOnce(&mut SourcePlan479, &SourceScopedRead488) -> Result<()>,
    ) -> Result<()> {
        if self.plan.has_certified_owned_closure951() {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "source graph closure is an exclusive scoped mutation",
            ));
        }
        let capture = Arc::new(Mutex::new(StageCausalReads489::default()));
        let mut read = self.read();
        read.stage_reads489 = Some(Arc::clone(&capture));
        let mut draft = self.plan.clone();
        let mutation_result = mutation(&mut draft, &read);
        // A stage callback is the only authority to produce its observations.
        // Seal immediately even when mutation failed, or candidate admission
        // subsequently fails; leaked reader clones cannot append late reads.
        let (pending, provisional_guards, provisional_stable, provisional_semantic) = {
            let mut reads = capture.lock().map_err(|_| {
                Error::new(
                    ErrorKind::Internal,
                    "scoped stage causal read lock poisoned",
                )
            })?;
            reads.sealed = true;
            (
                std::mem::take(&mut reads.capsules),
                std::mem::take(&mut reads.declarative_guards494),
                std::mem::take(&mut reads.stable_guards496),
                std::mem::take(&mut reads.semantic_guards497),
            )
        };
        mutation_result?;
        let candidate = if draft.is_empty484() {
            None
        } else {
            Some(AdmittedStage1702::new(&draft)?)
        };
        // The accepted pre-stage plan is untouched and the observation
        // collector is sealed. Serialize that exact prefix at most once and
        // only if an actual causal capsule needs a durable replay prefix.
        // Typed writes without a causal read never need a second row world.
        let mut next_observations = Vec::with_capacity(pending.len());
        let prefix = if pending.is_empty() {
            None
        } else {
            Some(self.plan.causal_prefix489()?)
        };
        for capsule in pending {
            let observation_id = u32::try_from(
                self.observations489.len() + next_observations.len(),
            )
            .map_err(|_| {
                Error::new(
                    ErrorKind::ResourceLimit,
                    "scoped stage causal observation id space exhausted",
                )
            })?;
            next_observations.push(kernel_plan::RuntimeRelationalCausalObservation {
                observation_id,
                observed_revision: kernel_types::RevisionId::new(self.formation.revision().raw()),
                intent_prefix: prefix
                    .as_ref()
                    .expect("capsule requires the exact pre-stage prefix")
                    .clone(),
                capsule,
                plan_factor_count_proof700: None,
                multi_root_count_proof703: None,
                mixed_count_sum_proof707: None,
                forest_cohort_receipt732: None,
            });
        }
        self.observations489.extend(next_observations);
        self.declarative_guards494.extend(provisional_guards);
        self.stable_guards496.extend(provisional_stable);
        self.semantic_guards497.extend(provisional_semantic);
        self.plan = draft;
        self.proposed = candidate;
        self.view_identity492 = Arc::new(());
        Ok(())
    }

    /// Execute and retain one source-certified relational causal observation.
    /// Reads made with `read().execute()` remain non-causal: callers must
    /// explicitly request the durable obligation until the old scoped typed
    /// Context read-capture API has been migrated.
    pub fn observe489(&mut self, query: &Query) -> Result<RelationResult> {
        let prefix = self.plan.causal_prefix489()?;
        let (result, capsule) = self.read().execute_with_capsule489(query)?;
        self.record_observation489(prefix, capsule)?;
        Ok(result)
    }

    /// Prepare every receipt ID before modifying the journal. A two-hop
    /// Ref requirement is all-or-nothing even at the u32 id-space boundary;
    /// no partially retained causal group can escape a resource error.
    fn record_capsules_atomic491(
        &mut self,
        prefix: kernel_durability::DurableIntentPrefix,
        capsules: Vec<kernel_query::RelCausalCapsule>,
    ) -> Result<()> {
        let start = self.observations489.len();
        let end = start.checked_add(capsules.len()).ok_or_else(|| {
            Error::new(
                ErrorKind::ResourceLimit,
                "scoped reference causal observation count overflow",
            )
        })?;
        if end > 0 {
            u32::try_from(end - 1).map_err(|_| {
                Error::new(
                    ErrorKind::ResourceLimit,
                    "scoped reference causal observation id space exhausted",
                )
            })?;
        }
        let pending = capsules
            .into_iter()
            .enumerate()
            .map(
                |(offset, capsule)| kernel_plan::RuntimeRelationalCausalObservation {
                    observation_id: u32::try_from(start + offset).expect("receipt range checked"),
                    observed_revision: kernel_types::RevisionId::new(
                        self.formation.revision().raw(),
                    ),
                    intent_prefix: prefix.clone(),
                    capsule,
                    plan_factor_count_proof700: None,
                    multi_root_count_proof703: None,
                    mixed_count_sum_proof707: None,
                    forest_cohort_receipt732: None,
                },
            )
            .collect::<Vec<_>>();
        self.observations489.extend(pending);
        Ok(())
    }

    fn record_observation489(
        &mut self,
        prefix: kernel_durability::DurableIntentPrefix,
        capsule: kernel_query::RelCausalCapsule,
    ) -> Result<()> {
        let observation_id = u32::try_from(self.observations489.len()).map_err(|_| {
            Error::new(
                ErrorKind::ResourceLimit,
                "scoped causal observation id space exhausted",
            )
        })?;
        self.observations489
            .push(kernel_plan::RuntimeRelationalCausalObservation {
                observation_id,
                observed_revision: kernel_types::RevisionId::new(self.formation.revision().raw()),
                intent_prefix: prefix,
                capsule,
                plan_factor_count_proof700: None,
                multi_root_count_proof703: None,
                mixed_count_sum_proof707: None,
                forest_cohort_receipt732: None,
            });
        Ok(())
    }

    #[must_use]
    pub fn observation_count489(&self) -> usize {
        self.observations489.len()
    }

    /// Canonical declarative guards are part of the durable client-intent
    /// identity; observation capsules separately certify their truth in the
    /// exact stage world. Opaque closure predicates have capsules only.
    #[must_use]
    pub fn guard_digest494(&self) -> Option<kernel_durability::ClientIntentGuardDigest> {
        crate::intent_journal::canonical_guard_digest494(
            &self
                .declarative_guards494
                .iter()
                .cloned()
                .chain(
                    self.passive_rules495
                        .iter()
                        .map(|rule| rule.encoded.clone()),
                )
                .collect::<Vec<_>>(),
        )
    }

    pub fn preview(&self) -> Result<crate::SourceEffectPreview478> {
        self.proposed.as_deref().map(|x| x.preview).ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidPlan,
                "scoped source-native context has no staged effects",
            )
        })
    }

    /// One WAL issuer, shared with ordinary SourcePlan479 publication.
    /// Retrying with the same transaction id is delegated to its durable
    /// idempotency protocol. A foreign owner/stale formation fails closed.
    pub fn commit(
        &self,
        database: &SourceNativeDatabase466,
        transaction: TransactionId,
    ) -> Result<CommitOutcome> {
        if self.plan.is_empty484() {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "cannot commit an empty source-native scope",
            ));
        }
        let passive = self.passive_observations495()?;
        let mut observations = self.observations489.clone();
        observations.extend(passive);
        let footprint = self.field_footprint496()?;
        database.commit_source_plan_with_guard496(
            &self.plan,
            transaction,
            &observations,
            self.guard_digest494(),
            footprint.as_ref(),
        )
    }
}

impl SourceNativeDatabase466 {
    /// A rowless speculative scope over a single immutable Physical/B1 source.
    /// It stages through SourcePlan479 and reads via ExactPhysicalOverlay478.
    /// No weak/full Revision lease or duplicate relation snapshot is retained.
    pub fn scope488(&self) -> Result<SourceScopedContext488> {
        Ok(SourceScopedContext488::from_formation(
            self.snapshot()?.detach_source_native468()?,
        ))
    }
}
