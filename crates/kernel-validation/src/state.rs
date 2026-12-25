use std::collections::{BTreeMap, BTreeSet};

use kernel_identity::DenseEntityIds;
use kernel_model::{DatabaseState, FiniteModel, Value};
use kernel_schema::{RelationSemantics, ScalarType, SemanticContext, TypeExpr, TypeVar};
use kernel_semantics::{SchemaProjection, SemanticError, SemanticRegistry};
use kernel_types::SemanticId;

use crate::{DenseTypeExtents, ValidationError, relation_uniqueness_violation_measure};

pub fn validate_state(
    context: &SemanticContext,
    registry: &SemanticRegistry,
    state: &DatabaseState,
) -> Result<(), ValidationError> {
    let entities = state
        .model
        .carriers
        .values()
        .flat_map(|carrier| carrier.iter().copied())
        .collect::<BTreeSet<_>>();
    let ids = DenseEntityIds::compile(&entities)?;
    validate_state_with_ids(context, registry, state, &ids)
}

pub fn validate_state_with_ids(
    context: &SemanticContext,
    registry: &SemanticRegistry,
    state: &DatabaseState,
    ids: &DenseEntityIds,
) -> Result<(), ValidationError> {
    let entity_types = DenseTypeExtents::compile_with_ids(&state.model, &context.schema, ids);
    validate_state_with_extents(context, registry, state, &entity_types)
}

#[allow(
    clippy::too_many_lines,
    reason = "Keep the complete operator or protocol case analysis together."
)]
pub fn validate_state_with_extents(
    context: &SemanticContext,
    registry: &SemanticRegistry,
    state: &DatabaseState,
    entity_types: &DenseTypeExtents,
) -> Result<(), ValidationError> {
    validate_state_with_extents_certified_frame(
        context,
        registry,
        state,
        entity_types,
        &BTreeSet::new(),
    )
}

pub fn validate_state_with_extents_projected(
    projection: &SchemaProjection<'_>,
    state: &DatabaseState,
    entity_types: &DenseTypeExtents,
    unchanged_validated_relations: &BTreeSet<SemanticId>,
) -> Result<(), ValidationError> {
    validate_state_with_extents_certified_frame(
        projection.context(),
        projection.registry(),
        state,
        entity_types,
        unchanged_validated_relations,
    )
}

/// Validates every changed relation and all model-level constraints while
/// consuming an exact source-certified field delta instead of rechecking
/// unchanged field coordinates.
pub fn validate_state_with_extents_projected_mixed_fields(
    projection: &SchemaProjection<'_>,
    state: &DatabaseState,
    entity_types: &DenseTypeExtents,
    unchanged_validated_relations: &BTreeSet<SemanticId>,
) -> Result<(), ValidationError> {
    validate_state_with_extents_certified_frame_impl(
        projection.context(),
        projection.registry(),
        state,
        entity_types,
        unchanged_validated_relations,
        true,
    )
}

/// Validates only changed field coordinates, including typed live references, from a pinned,
/// previously validated source. Returns false when cross-field requirements or
/// rule dependencies require the full target-state validator.
pub fn validate_certified_source_bound_field_transition(
    projection: &SchemaProjection<'_>,
    source: &DatabaseState,
    target: &DatabaseState,
    extents: &DenseTypeExtents,
) -> Result<bool, ValidationError> {
    validate_source_bound_fields(projection, source, target, extents, false)
}

/// Validates a source-certified field delta (including live references) when relation model-rule witnesses
/// are independently advanced and checked by the revision producer.
/// This function does not itself establish witness provenance: it is reserved
/// for a producer that has already advanced and validated the exact rule
/// witnesses against the certified source relation delta. Entity rules and
/// capabilities continue to require full validation.
///
/// # Errors
/// Returns a typed or semantic validation error if a changed field is invalid.
pub fn validate_certified_source_bound_fields_with_relation_rules(
    projection: &SchemaProjection<'_>,
    source: &DatabaseState,
    target: &DatabaseState,
    extents: &DenseTypeExtents,
) -> Result<bool, ValidationError> {
    validate_source_bound_fields(projection, source, target, extents, true)
}

fn validate_source_bound_fields(
    projection: &SchemaProjection<'_>,
    source: &DatabaseState,
    target: &DatabaseState,
    extents: &DenseTypeExtents,
    relation_rules_certified: bool,
) -> Result<bool, ValidationError> {
    let context = projection.context();
    let registry = projection.registry();
    if !source.lifecycle.shares_storage_with(&target.lifecycle)
        || !source
            .model
            .carriers
            .shares_storage_with(&target.model.carriers)
        || context.schema.capabilities().next().is_some()
    {
        return Ok(false);
    }
    let rules = crate::CompiledRulePlan::compile(context);
    if (!relation_rules_certified && !rules.model_rules().is_empty())
        || rules.entity_rule_owners().next().is_some()
    {
        return Ok(false);
    }
    let mut changed = Vec::new();
    let mut compatible = true;
    target.model.fields.visit_exact_changes(
        &source.model.fields,
        |&(field, owner), next, _previous| {
            if !target.lifecycle.entities.contains(&owner) {
                compatible = false;
            }
            if next.is_some() {
                changed.push((field, owner));
            }
        },
    );
    if !compatible {
        return Ok(false);
    }
    for &(field_id, owner) in &changed {
        let value = target
            .model
            .fields
            .get(&(field_id, owner))
            .expect("changed field exists");
        let field = context
            .schema
            .field(field_id)
            .ok_or(ValidationError::UnknownField(field_id))?;
        if !extents.contains(owner, field.owner) {
            return Err(ValidationError::FieldOwnerMismatch {
                field: field_id,
                entity: owner,
            });
        }
        validate_value(
            value,
            &field.value,
            context,
            registry,
            extents,
            &BTreeMap::new(),
        )?;
        for (rule_index, rule) in rules.field_rules(field_id).iter().enumerate() {
            if !rule
                .matches(value)
                .map_err(|_| ValidationError::FieldRuleTypeMismatch { field: field_id })?
            {
                return Err(ValidationError::FieldRuleViolation {
                    field: field_id,
                    entity: owner,
                    rule_index,
                });
            }
        }
    }
    registry.validate_values(
        context,
        changed
            .iter()
            .filter_map(|key| target.model.fields.get(key)),
    )?;
    Ok(true)
}

/// A previously validated revision certifies that identical immutable relation
/// roots need no second per-row typed validation. All field, entity, model-rule
/// and semantic-registry checks are still performed on the target world.
pub fn validate_state_with_extents_certified_frame(
    context: &SemanticContext,
    registry: &SemanticRegistry,
    state: &DatabaseState,
    entity_types: &DenseTypeExtents,
    unchanged_validated_relations: &BTreeSet<SemanticId>,
) -> Result<(), ValidationError> {
    validate_state_with_extents_certified_frame_impl(
        context,
        registry,
        state,
        entity_types,
        unchanged_validated_relations,
        false,
    )
}

fn validate_state_with_extents_certified_frame_impl(
    context: &SemanticContext,
    registry: &SemanticRegistry,
    state: &DatabaseState,
    entity_types: &DenseTypeExtents,
    unchanged_validated_relations: &BTreeSet<SemanticId>,
    fields_certified: bool,
) -> Result<(), ValidationError> {
    let compiled_rules = crate::CompiledRulePlan::compile(context);
    validate_capability_required_fields(context, registry, state, entity_types)?;

    if !fields_certified {
        for (&(field_id, owner), value) in &state.model.fields {
            let field = context
                .schema
                .field(field_id)
                .ok_or(ValidationError::UnknownField(field_id))?;
            if !entity_types.contains(owner, field.owner) {
                return Err(ValidationError::FieldOwnerMismatch {
                    field: field_id,
                    entity: owner,
                });
            }
            validate_value(
                value,
                &field.value,
                context,
                registry,
                entity_types,
                &BTreeMap::new(),
            )?;
            for (rule_index, rule) in compiled_rules.field_rules(field_id).iter().enumerate() {
                if !rule
                    .matches(value)
                    .map_err(|_| ValidationError::FieldRuleTypeMismatch { field: field_id })?
                {
                    return Err(ValidationError::FieldRuleViolation {
                        field: field_id,
                        entity: owner,
                        rule_index,
                    });
                }
            }
        }
    }

    validate_entity_rules_scope_i0004(
        context,
        registry,
        state.non_relation_view(),
        entity_types,
        &compiled_rules,
        None,
    )?;

    validate_relation_rows(
        context,
        registry,
        state,
        entity_types,
        &compiled_rules,
        unchanged_validated_relations,
    )?;

    for (rule_index, rule) in compiled_rules.model_rules().iter().enumerate() {
        if !rule
            .is_satisfied_semantic(context, registry, state)
            .map_err(|_| ValidationError::ModelRuleEvaluation)?
        {
            return Err(ValidationError::ModelRuleViolation { rule_index });
        }
    }

    registry.validate_values(
        context,
        state
            .model
            .fields
            .values()
            .filter(|_| !fields_certified)
            .chain(
                state
                    .model
                    .relations
                    .iter()
                    .filter(|(relation, _)| !unchanged_validated_relations.contains(relation))
                    .flat_map(|(_, rows)| rows.iter().flat_map(|row| row.iter())),
            ),
    )?;
    Ok(())
}

pub fn validate_appended_object_fields_with_extents(
    context: &SemanticContext,
    registry: &SemanticRegistry,
    source: &DatabaseState,
    target: &DatabaseState,
    entity_types: &DenseTypeExtents,
) -> Result<bool, ValidationError> {
    let rules = crate::CompiledRulePlan::compile(context);
    if rules.entity_rule_owners().next().is_some() || !rules.model_rules().is_empty() {
        return Ok(false);
    }
    let mut valid = true;
    let mut appended = Vec::new();
    target.model.fields.visit_exact_changes(
        &source.model.fields,
        |&(field, owner), next, previous| {
            if previous.is_some()
                || next.is_none()
                || source.lifecycle.entities.contains(&owner)
                || !target.lifecycle.entities.contains(&owner)
            {
                valid = false;
            } else if next.is_some() {
                appended.push((field, owner));
            }
        },
    );
    if !valid {
        return Ok(false);
    }
    for &(field_id, owner) in &appended {
        let value = target
            .model
            .fields
            .get(&(field_id, owner))
            .expect("certified field exists");
        let field = context
            .schema
            .field(field_id)
            .ok_or(ValidationError::UnknownField(field_id))?;
        if !entity_types.contains(owner, field.owner) {
            return Err(ValidationError::FieldOwnerMismatch {
                field: field_id,
                entity: owner,
            });
        }
        validate_value(
            value,
            &field.value,
            context,
            registry,
            entity_types,
            &BTreeMap::new(),
        )?;
        for (rule_index, rule) in rules.field_rules(field_id).iter().enumerate() {
            if !rule
                .matches(value)
                .map_err(|_| ValidationError::FieldRuleTypeMismatch { field: field_id })?
            {
                return Err(ValidationError::FieldRuleViolation {
                    field: field_id,
                    entity: owner,
                    rule_index,
                });
            }
        }
    }
    let mut new_entities = Vec::new();
    target.lifecycle.entities.visit_exact_changes(
        &source.lifecycle.entities,
        |entity, now, before| {
            if before && !now {
                valid = false;
            } else if now && !before {
                new_entities.push(*entity);
            }
        },
    );
    if !valid {
        return Ok(false);
    }
    for capability in context.schema.capabilities() {
        for (&field_id, required_type) in &capability.required_fields {
            let field = context.schema.field(field_id).ok_or(
                ValidationError::CapabilityRequiredFieldUndefined {
                    capability: capability.id,
                    field: field_id,
                },
            )?;
            if &field.value != required_type
                || !context.schema.is_subtype(capability.id, field.owner)
            {
                return Err(ValidationError::CapabilityRequiredFieldContractMismatch {
                    capability: capability.id,
                    field: field_id,
                });
            }
            for &entity in &new_entities {
                if !entity_types.contains(entity, capability.id) {
                    continue;
                }
                let value = target.model.fields.get(&(field_id, entity)).ok_or(
                    ValidationError::MissingCapabilityRequiredField {
                        capability: capability.id,
                        field: field_id,
                        entity,
                    },
                )?;
                validate_value(
                    value,
                    required_type,
                    context,
                    registry,
                    entity_types,
                    &BTreeMap::new(),
                )?;
            }
        }
    }
    registry
        .validate_values(
            context,
            appended
                .into_iter()
                .filter_map(|key| target.model.fields.get(&key)),
        )
        .map_err(ValidationError::Semantic)?;
    Ok(true)
}

fn validate_relation_rows(
    context: &SemanticContext,
    registry: &SemanticRegistry,
    state: &DatabaseState,
    entity_types: &DenseTypeExtents,
    compiled_rules: &crate::CompiledRulePlan,
    unchanged_validated_relations: &BTreeSet<SemanticId>,
) -> Result<(), ValidationError> {
    for (&relation_id, tuples) in &state.model.relations {
        if unchanged_validated_relations.contains(&relation_id) {
            continue;
        }
        let relation = context
            .schema
            .relation(relation_id)
            .ok_or(ValidationError::UnknownRelation(relation_id))?;
        for (row_index, tuple) in tuples.iter().enumerate() {
            if tuple.len() != relation.columns.len() {
                return Err(ValidationError::RelationArityMismatch {
                    relation: relation_id,
                    expected: relation.columns.len(),
                    actual: tuple.len(),
                });
            }
            for (column, (value, expected)) in tuple.iter().zip(&relation.columns).enumerate() {
                validate_value(
                    value,
                    expected,
                    context,
                    registry,
                    entity_types,
                    &BTreeMap::new(),
                )?;
                for (rule_index, rule) in compiled_rules
                    .relation_column_rules(context, relation_id, column)
                    .iter()
                    .enumerate()
                {
                    if !rule
                        .matches(value)
                        .map_err(|_| ValidationError::FieldRuleTypeMismatch {
                            field: relation_id,
                        })?
                    {
                        return Err(ValidationError::RelationColumnRuleViolation {
                            relation: relation_id,
                            row: row_index,
                            column,
                            rule_index,
                        });
                    }
                }
            }
        }
        if let RelationSemantics::Set {
            column_equivalences,
        } = &relation.semantics
        {
            for (column, equivalence) in relation.columns.iter().zip(column_equivalences) {
                validate_equivalence_type(*equivalence, column, context, registry)?;
            }
            ensure_relation_rows_unique(
                &tuples.materialize_owned(),
                column_equivalences,
                context,
                registry,
            )?;
        }
    }
    Ok(())
}

fn validate_capability_required_fields(
    context: &SemanticContext,
    registry: &SemanticRegistry,
    state: &DatabaseState,
    entity_types: &DenseTypeExtents,
) -> Result<(), ValidationError> {
    validate_capability_required_fields_from_view(
        context,
        registry,
        state.non_relation_view(),
        entity_types,
    )
}

fn validate_capability_required_fields_from_view(
    context: &SemanticContext,
    registry: &SemanticRegistry,
    view: kernel_model::ModelNonRelationView<'_>,
    entity_types: &DenseTypeExtents,
) -> Result<(), ValidationError> {
    validate_capability_required_fields_scope_i0004(context, registry, view, entity_types, None)
}

fn visit_contract_owners_i0004(
    entity_types: &DenseTypeExtents,
    owner: SemanticId,
    changed: Option<&[kernel_types::EntityId]>,
    mut visit: impl FnMut(kernel_types::EntityId) -> Result<(), ValidationError>,
) -> Result<(), ValidationError> {
    if let Some(changed) = changed {
        for &entity in changed {
            if entity_types.contains(entity, owner) {
                visit(entity)?;
            }
        }
    } else {
        for entity in entity_types.entities(owner) {
            visit(entity)?;
        }
    }
    Ok(())
}

fn validate_capability_required_fields_scope_i0004(
    context: &SemanticContext,
    registry: &SemanticRegistry,
    view: kernel_model::ModelNonRelationView<'_>,
    entity_types: &DenseTypeExtents,
    changed: Option<&[kernel_types::EntityId]>,
) -> Result<(), ValidationError> {
    for capability in context.schema.capabilities() {
        for (&field_id, required_type) in &capability.required_fields {
            let field = context.schema.field(field_id).ok_or(
                ValidationError::CapabilityRequiredFieldUndefined {
                    capability: capability.id,
                    field: field_id,
                },
            )?;
            if &field.value != required_type
                || !context.schema.is_subtype(capability.id, field.owner)
            {
                return Err(ValidationError::CapabilityRequiredFieldContractMismatch {
                    capability: capability.id,
                    field: field_id,
                });
            }

            visit_contract_owners_i0004(entity_types, capability.id, changed, |entity| {
                let value = view.fields.get(&(field_id, entity)).ok_or(
                    ValidationError::MissingCapabilityRequiredField {
                        capability: capability.id,
                        field: field_id,
                        entity,
                    },
                )?;
                validate_value(
                    value,
                    required_type,
                    context,
                    registry,
                    entity_types,
                    &BTreeMap::new(),
                )?;
                Ok(())
            })?;
        }
    }
    Ok(())
}

/// Validate one exact field coordinate with the same structural and rule
/// authority as checkpoint admission. Registry and dynamic checks remain
/// separate so callers can compose the existing complete validator.
pub fn validate_checkpoint_field_with_extents1062(
    context: &SemanticContext,
    registry: &SemanticRegistry,
    entity_types: &DenseTypeExtents,
    rules: &crate::CompiledRulePlan,
    field_id: SemanticId,
    owner: kernel_types::EntityId,
    value: &Value,
) -> Result<(), ValidationError> {
    let field = context
        .schema
        .field(field_id)
        .ok_or(ValidationError::UnknownField(field_id))?;
    if !entity_types.contains(owner, field.owner) {
        return Err(ValidationError::FieldOwnerMismatch {
            field: field_id,
            entity: owner,
        });
    }
    validate_value(
        value,
        &field.value,
        context,
        registry,
        entity_types,
        &BTreeMap::new(),
    )?;
    for (index, rule) in rules.field_rules(field_id).iter().enumerate() {
        if !rule
            .matches(value)
            .map_err(|_| ValidationError::FieldRuleTypeMismatch { field: field_id })?
        {
            return Err(ValidationError::FieldRuleViolation {
                field: field_id,
                entity: owner,
                rule_index: index,
            });
        }
    }
    Ok(())
}

/// Incremental nonrelation constraint admission under the same schema and
/// registry as a certified predecessor. Callers supply every entity whose
/// direct membership or field coordinate changed, including deletions.
pub fn validate_changed_entity_contracts_i0004(
    context: &SemanticContext,
    registry: &SemanticRegistry,
    view: kernel_model::ModelNonRelationView<'_>,
    entity_types: &DenseTypeExtents,
    rules: &crate::CompiledRulePlan,
    entities: &[kernel_types::EntityId],
) -> Result<(), ValidationError> {
    validate_capability_required_fields_scope_i0004(
        context,
        registry,
        view,
        entity_types,
        Some(entities),
    )?;
    validate_entity_rules_scope_i0004(context, registry, view, entity_types, rules, Some(entities))
}

fn validate_entity_rules_scope_i0004(
    context: &SemanticContext,
    registry: &SemanticRegistry,
    view: kernel_model::ModelNonRelationView<'_>,
    entity_types: &DenseTypeExtents,
    rules: &crate::CompiledRulePlan,
    changed: Option<&[kernel_types::EntityId]>,
) -> Result<(), ValidationError> {
    for owner in rules.entity_rule_owners() {
        visit_contract_owners_i0004(entity_types, owner, changed, |entity| {
            for (rule_index, rule) in rules.entity_rules(owner).iter().enumerate() {
                if !rule
                    .matches_semantic(
                        &|coordinate| match coordinate {
                            kernel_schema::RuleValueExpr::Input => None,
                            kernel_schema::RuleValueExpr::Field(field) => {
                                view.fields.get(&(*field, entity))
                            }
                        },
                        context,
                        registry,
                    )
                    .unwrap_or(false)
                {
                    return Err(ValidationError::EntityRuleViolation {
                        owner,
                        entity,
                        rule_index,
                    });
                }
            }
            Ok(())
        })?;
    }
    Ok(())
}

/// Typed field/entity admission for a source-native checkpoint.  This is the
/// non-relation half of full state validation, issued independently of base rows.
/// Relation values, uniqueness, and Γ model rules require a separate pinned
/// physical source and must not be inferred from this result alone.
pub fn validate_checkpoint_non_relation_with_extents(
    context: &SemanticContext,
    registry: &SemanticRegistry,
    view: kernel_model::ModelNonRelationView<'_>,
    entity_types: &DenseTypeExtents,
) -> Result<(), ValidationError> {
    let rules = crate::CompiledRulePlan::compile(context);
    validate_capability_required_fields_from_view(context, registry, view, entity_types)?;
    for (&(field_id, owner), value) in view.fields {
        validate_checkpoint_field_with_extents1062(
            context,
            registry,
            entity_types,
            &rules,
            field_id,
            owner,
            value,
        )?;
    }
    validate_entity_rules_scope_i0004(context, registry, view, entity_types, &rules, None)?;
    registry
        .validate_values(context, view.fields.values())
        .map_err(ValidationError::Semantic)?;
    Ok(())
}

pub fn validate_relations_with_extents(
    context: &SemanticContext,
    registry: &SemanticRegistry,
    state: &DatabaseState,
    entity_types: &DenseTypeExtents,
    relation_ids: &BTreeSet<SemanticId>,
) -> Result<(), ValidationError> {
    validate_relations_with_extents_selective(
        context,
        registry,
        state,
        entity_types,
        relation_ids,
        &BTreeMap::new(),
    )
}

pub fn validate_relations_with_extents_selective(
    context: &SemanticContext,
    registry: &SemanticRegistry,
    state: &DatabaseState,
    entity_types: &DenseTypeExtents,
    relation_ids: &BTreeSet<SemanticId>,
    footprints: &BTreeMap<SemanticId, crate::RelationMutationFootprint>,
) -> Result<(), ValidationError> {
    validate_relations_structural_with_extents_selective(
        context,
        registry,
        state,
        entity_types,
        relation_ids,
    )?;
    let effective_footprints = relation_ids
        .iter()
        .copied()
        .map(|relation| {
            (
                relation,
                footprints
                    .get(&relation)
                    .cloned()
                    .unwrap_or_else(crate::RelationMutationFootprint::full),
            )
        })
        .collect::<BTreeMap<_, _>>();
    validate_model_rules_for_relation_mutations(context, registry, state, &effective_footprints)
}

/// Validates only newly inserted rows for an exact relation delta.
///
/// This function deliberately does not re-check unchanged survivors or relation
/// uniqueness. Callers must pair it with an exact relation-support witness that
/// proves the removals exist and Set insertions do not collide with surviving
/// equivalence classes. A previously validated source revision then pays only
/// for the changed rows.
pub fn validate_relation_delta_insertions_with_extents(
    context: &SemanticContext,
    registry: &SemanticRegistry,
    _state: &DatabaseState,
    entity_types: &DenseTypeExtents,
    relation_id: SemanticId,
    inserted: &[Vec<Value>],
) -> Result<(), ValidationError> {
    validate_relation_delta_insertions_rowless_with_extents(
        context,
        registry,
        entity_types,
        relation_id,
        inserted,
    )
}

/// Validates new relation tuples against the independently certified schema,
/// dense type extents and compiled Γ-column rules without requiring any
/// FiniteModel or relation catalog. Bag/Set membership and FIFO are separately
/// certified by a source-issued B1 relation advance.
/// Validates one borrowed checkpoint occurrence against a single compiled
/// schema rule plan shared by the entire physical stream. No tuple cloning or
/// per-row rule recompilation. Exact Set uniqueness remains B1's obligation.
pub fn validate_checkpoint_relation_row_with_extents(
    context: &SemanticContext,
    registry: &SemanticRegistry,
    entity_types: &DenseTypeExtents,
    relation_id: SemanticId,
    row_index: usize,
    tuple: &[Value],
    compiled_rules: &crate::CompiledRulePlan,
) -> Result<(), ValidationError> {
    let relation = context
        .schema
        .relation(relation_id)
        .ok_or(ValidationError::UnknownRelation(relation_id))?;
    if tuple.len() != relation.columns.len() {
        return Err(ValidationError::RelationArityMismatch {
            relation: relation_id,
            expected: relation.columns.len(),
            actual: tuple.len(),
        });
    }
    for (column, (value, expected)) in tuple.iter().zip(&relation.columns).enumerate() {
        validate_value(
            value,
            expected,
            context,
            registry,
            entity_types,
            &BTreeMap::new(),
        )?;
        for (rule_index, rule) in compiled_rules
            .relation_column_rules(context, relation_id, column)
            .iter()
            .enumerate()
        {
            if !rule
                .matches(value)
                .map_err(|_| ValidationError::FieldRuleTypeMismatch { field: relation_id })?
            {
                return Err(ValidationError::RelationColumnRuleViolation {
                    relation: relation_id,
                    row: row_index,
                    column,
                    rule_index,
                });
            }
        }
    }
    if let RelationSemantics::Set {
        column_equivalences,
    } = &relation.semantics
    {
        for (ty, equivalence) in relation.columns.iter().zip(column_equivalences) {
            validate_equivalence_type(*equivalence, ty, context, registry)?;
        }
    }
    registry
        .validate_values(context, tuple.iter())
        .map_err(ValidationError::Semantic)?;
    Ok(())
}

pub fn validate_relation_delta_insertions_rowless_with_extents(
    context: &SemanticContext,
    registry: &SemanticRegistry,
    entity_types: &DenseTypeExtents,
    relation_id: SemanticId,
    inserted: &[Vec<Value>],
) -> Result<(), ValidationError> {
    let relation = context
        .schema
        .relation(relation_id)
        .ok_or(ValidationError::UnknownRelation(relation_id))?;
    let compiled_rules = crate::CompiledRulePlan::compile(context);
    for (row_index, tuple) in inserted.iter().enumerate() {
        if tuple.len() != relation.columns.len() {
            return Err(ValidationError::RelationArityMismatch {
                relation: relation_id,
                expected: relation.columns.len(),
                actual: tuple.len(),
            });
        }
        for (column, (value, expected)) in tuple.iter().zip(&relation.columns).enumerate() {
            validate_value(
                value,
                expected,
                context,
                registry,
                entity_types,
                &BTreeMap::new(),
            )?;
            for (rule_index, rule) in compiled_rules
                .relation_column_rules(context, relation_id, column)
                .iter()
                .enumerate()
            {
                if !rule
                    .matches(value)
                    .map_err(|_| ValidationError::FieldRuleTypeMismatch { field: relation_id })?
                {
                    return Err(ValidationError::RelationColumnRuleViolation {
                        relation: relation_id,
                        row: row_index,
                        column,
                        rule_index,
                    });
                }
            }
        }
    }
    if let RelationSemantics::Set {
        column_equivalences,
    } = &relation.semantics
    {
        for (column, equivalence) in relation.columns.iter().zip(column_equivalences) {
            validate_equivalence_type(*equivalence, column, context, registry)?;
        }
    }
    Ok(())
}

pub fn validate_relations_structural_with_extents_selective(
    context: &SemanticContext,
    registry: &SemanticRegistry,
    state: &DatabaseState,
    entity_types: &DenseTypeExtents,
    relation_ids: &BTreeSet<SemanticId>,
) -> Result<(), ValidationError> {
    let compiled_rules = crate::CompiledRulePlan::compile(context);
    let mut semantic_subset = FiniteModel::default();
    for &relation_id in relation_ids {
        let relation = context
            .schema
            .relation(relation_id)
            .ok_or(ValidationError::UnknownRelation(relation_id))?;
        let tuples_owned = state
            .model
            .relations
            .materialize_owned(&relation_id)
            .unwrap_or_default();
        let tuples = tuples_owned.as_slice();
        for (row_index, tuple) in tuples.iter().enumerate() {
            if tuple.len() != relation.columns.len() {
                return Err(ValidationError::RelationArityMismatch {
                    relation: relation_id,
                    expected: relation.columns.len(),
                    actual: tuple.len(),
                });
            }
            for (column, (value, expected)) in tuple.iter().zip(&relation.columns).enumerate() {
                validate_value(
                    value,
                    expected,
                    context,
                    registry,
                    entity_types,
                    &BTreeMap::new(),
                )?;
                for (rule_index, rule) in compiled_rules
                    .relation_column_rules(context, relation_id, column)
                    .iter()
                    .enumerate()
                {
                    if !rule
                        .matches(value)
                        .map_err(|_| ValidationError::FieldRuleTypeMismatch {
                            field: relation_id,
                        })?
                    {
                        return Err(ValidationError::RelationColumnRuleViolation {
                            relation: relation_id,
                            row: row_index,
                            column,
                            rule_index,
                        });
                    }
                }
            }
        }
        if let RelationSemantics::Set {
            column_equivalences,
        } = &relation.semantics
        {
            for (column, equivalence) in relation.columns.iter().zip(column_equivalences) {
                validate_equivalence_type(*equivalence, column, context, registry)?;
            }
            ensure_relation_rows_unique(tuples, column_equivalences, context, registry)?;
        }
        if state.model.relations.get_shared(&relation_id).is_some() {
            semantic_subset.relations.insert(relation_id, tuples_owned);
        }
    }
    registry.validate_model(context, &semantic_subset)?;
    Ok(())
}

pub fn validate_model_rules_for_relation_mutations(
    context: &SemanticContext,
    registry: &SemanticRegistry,
    state: &DatabaseState,
    footprints: &BTreeMap<SemanticId, crate::RelationMutationFootprint>,
) -> Result<(), ValidationError> {
    let compiled_rules = crate::CompiledRulePlan::compile(context);
    for (relation, footprint) in footprints {
        for (rule_index, rule) in compiled_rules.model_rules_for_mutation(*relation, footprint) {
            if !rule
                .is_satisfied_semantic(context, registry, state)
                .map_err(|_| ValidationError::ModelRuleEvaluation)?
            {
                return Err(ValidationError::ModelRuleViolation { rule_index });
            }
        }
    }
    Ok(())
}

pub fn validate_model_rule_witnesses_for_relation_mutations(
    context: &SemanticContext,
    witnesses: &crate::ModelRuleWitnessState,
    footprints: &BTreeMap<SemanticId, crate::RelationMutationFootprint>,
) -> Result<(), ValidationError> {
    let compiled_rules = crate::CompiledRulePlan::compile(context);
    for (relation, footprint) in footprints {
        for (rule_index, _) in compiled_rules.model_rules_for_mutation(*relation, footprint) {
            if !witnesses
                .is_satisfied(context, rule_index)
                .map_err(|_| ValidationError::ModelRuleEvaluation)?
            {
                return Err(ValidationError::ModelRuleViolation { rule_index });
            }
        }
    }
    Ok(())
}

pub fn validate_model_rules_for_relation_mutation(
    context: &SemanticContext,
    registry: &SemanticRegistry,
    state: &DatabaseState,
    relation: SemanticId,
    footprint: &crate::RelationMutationFootprint,
) -> Result<(), ValidationError> {
    let compiled_rules = crate::CompiledRulePlan::compile(context);
    for (rule_index, rule) in compiled_rules.model_rules_for_mutation(relation, footprint) {
        if !rule
            .is_satisfied_semantic(context, registry, state)
            .map_err(|_| ValidationError::ModelRuleEvaluation)?
        {
            return Err(ValidationError::ModelRuleViolation { rule_index });
        }
    }
    Ok(())
}

fn ensure_relation_rows_unique(
    rows: &[Vec<Value>],
    column_equivalences: &[SemanticId],
    context: &SemanticContext,
    registry: &SemanticRegistry,
) -> Result<(), ValidationError> {
    if !relation_uniqueness_violation_measure(rows, column_equivalences, context, registry)?
        .is_zero()
    {
        return Err(ValidationError::Semantic(
            SemanticError::DuplicateRelationRow,
        ));
    }
    Ok(())
}

pub(crate) fn validate_value(
    value: &Value,
    expected: &TypeExpr,
    context: &SemanticContext,
    registry: &SemanticRegistry,
    entity_types: &DenseTypeExtents,
    recursive: &BTreeMap<TypeVar, TypeExpr>,
) -> Result<(), ValidationError> {
    match expected {
        TypeExpr::Scalar(scalar) => validate_scalar(value, scalar, &context.schema, entity_types),
        TypeExpr::Product(fields) => {
            validate_product(value, fields, context, registry, entity_types, recursive)
        }
        TypeExpr::Sum(variants) => {
            let Value::Variant { tag, value } = value else {
                return Err(ValidationError::TypeMismatch);
            };
            let variant = variants
                .get(tag)
                .ok_or(ValidationError::UnknownVariant(*tag))?;
            validate_value(value, variant, context, registry, entity_types, recursive)
        }
        TypeExpr::Option(inner) => {
            let Value::Option(value) = value else {
                return Err(ValidationError::TypeMismatch);
            };
            if let Some(value) = value.as_deref() {
                validate_value(value, inner, context, registry, entity_types, recursive)?;
            }
            Ok(())
        }
        TypeExpr::Set { .. } | TypeExpr::Bag { .. } => {
            validate_unary_collection(value, expected, context, registry, entity_types, recursive)
        }
        TypeExpr::Seq(element) => {
            let Value::Seq(values) = value else {
                return Err(ValidationError::TypeMismatch);
            };
            for value in values {
                validate_value(value, element, context, registry, entity_types, recursive)?;
            }
            Ok(())
        }
        TypeExpr::Map { .. } => {
            validate_map(value, expected, context, registry, entity_types, recursive)
        }
        TypeExpr::Var(var) => {
            let ty = recursive
                .get(var)
                .ok_or(ValidationError::UnboundRecursiveVariable(*var))?;
            validate_value(value, ty, context, registry, entity_types, recursive)
        }
        TypeExpr::Mu { binder, body } => {
            let mut next = recursive.clone();
            next.insert(*binder, expected.clone());
            validate_value(value, body, context, registry, entity_types, &next)
        }
    }
}

fn validate_unary_collection(
    value: &Value,
    expected: &TypeExpr,
    context: &SemanticContext,
    registry: &SemanticRegistry,
    entity_types: &DenseTypeExtents,
    recursive: &BTreeMap<TypeVar, TypeExpr>,
) -> Result<(), ValidationError> {
    let (element, equivalence, values): (&TypeExpr, SemanticId, Vec<&Value>) =
        match (value, expected) {
            (
                Value::Set {
                    equivalence: actual,
                    elements,
                },
                TypeExpr::Set {
                    element,
                    equivalence,
                },
            ) => {
                ensure_equivalence(*equivalence, *actual)?;
                (element, *equivalence, elements.iter().collect())
            }
            (
                Value::Bag {
                    equivalence: actual,
                    entries,
                },
                TypeExpr::Bag {
                    element,
                    equivalence,
                },
            ) => {
                ensure_equivalence(*equivalence, *actual)?;
                (
                    element,
                    *equivalence,
                    entries.iter().map(|(value, _)| value).collect(),
                )
            }
            _ => return Err(ValidationError::TypeMismatch),
        };
    validate_equivalence_type(equivalence, element, context, registry)?;
    for value in values {
        validate_value(value, element, context, registry, entity_types, recursive)?;
    }
    Ok(())
}

fn validate_map(
    value: &Value,
    expected: &TypeExpr,
    context: &SemanticContext,
    registry: &SemanticRegistry,
    entity_types: &DenseTypeExtents,
    recursive: &BTreeMap<TypeVar, TypeExpr>,
) -> Result<(), ValidationError> {
    let (
        Value::Map {
            key_equivalence: actual,
            entries,
        },
        TypeExpr::Map {
            key,
            value: mapped,
            key_equivalence,
        },
    ) = (value, expected)
    else {
        return Err(ValidationError::TypeMismatch);
    };
    ensure_equivalence(*key_equivalence, *actual)?;
    validate_equivalence_type(*key_equivalence, key, context, registry)?;
    for (entry_key, entry_value) in entries {
        validate_value(entry_key, key, context, registry, entity_types, recursive)?;
        validate_value(
            entry_value,
            mapped,
            context,
            registry,
            entity_types,
            recursive,
        )?;
    }
    Ok(())
}

fn validate_product(
    value: &Value,
    fields: &BTreeMap<SemanticId, TypeExpr>,
    context: &SemanticContext,
    registry: &SemanticRegistry,
    entity_types: &DenseTypeExtents,
    recursive: &BTreeMap<TypeVar, TypeExpr>,
) -> Result<(), ValidationError> {
    let Value::Product(values) = value else {
        return Err(ValidationError::TypeMismatch);
    };
    if values.keys().copied().collect::<BTreeSet<_>>()
        != fields.keys().copied().collect::<BTreeSet<_>>()
    {
        return Err(ValidationError::ProductShapeMismatch);
    }
    for (field, ty) in fields {
        validate_value(
            &values[field],
            ty,
            context,
            registry,
            entity_types,
            recursive,
        )?;
    }
    Ok(())
}

fn validate_scalar(
    value: &Value,
    expected: &ScalarType,
    schema: &kernel_schema::Schema,
    entity_types: &DenseTypeExtents,
) -> Result<(), ValidationError> {
    let valid = match (value, expected) {
        (Value::Unit, ScalarType::Unit)
        | (Value::Bool(_), ScalarType::Bool)
        | (Value::I64(_), ScalarType::I64)
        | (Value::F64Bits(_), ScalarType::F64)
        | (Value::Text(_), ScalarType::Text) => true,
        (Value::HistoricalEntityId { entity_type, .. }, ScalarType::HistoricalEntityId(target)) => {
            entity_type == target || schema.is_subtype(*entity_type, *target)
        }
        (Value::LiveEntityRef { entity_type, id }, ScalarType::LiveEntityRef(target)) => {
            (entity_type == target || schema.is_subtype(*entity_type, *target))
                && entity_types.contains(*id, *target)
        }
        _ => false,
    };
    if valid {
        Ok(())
    } else {
        Err(ValidationError::TypeMismatch)
    }
}

fn validate_equivalence_type(
    equivalence: SemanticId,
    ty: &TypeExpr,
    context: &SemanticContext,
    registry: &SemanticRegistry,
) -> Result<(), ValidationError> {
    let expected = kernel_semantics::domain_for_type(ty).ok_or(ValidationError::TypeMismatch)?;
    let actual = registry.equivalence_domain(context, equivalence)?;
    if actual == expected {
        Ok(())
    } else {
        Err(ValidationError::Semantic(
            SemanticError::EquivalenceDomainMismatch {
                equivalence,
                expected,
                actual,
            },
        ))
    }
}

fn ensure_equivalence(expected: SemanticId, actual: SemanticId) -> Result<(), ValidationError> {
    if expected == actual {
        Ok(())
    } else {
        Err(ValidationError::EquivalenceMismatch { expected, actual })
    }
}
