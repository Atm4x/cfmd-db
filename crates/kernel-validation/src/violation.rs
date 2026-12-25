use std::collections::BTreeMap;

use kernel_model::{DatabaseState, ModelFields, Value};
use kernel_schema::{RelationSemantics, SemanticContext};
use kernel_semantics::SemanticRegistry;
use kernel_types::{EntityId, SemanticId};
use kernel_violation::{ViolationMeasure, ViolationMeasureError};

use crate::{
    DenseTypeExtents, ModelRuleWitnessState, RelationRuleSource, RuleEvaluationError,
    ValidationError,
};
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct RelationUniquenessWitness {
    pub row_key: Vec<kernel_semantics::CanonicalEqKey>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum DynamicViolationLocation {
    Field {
        field: SemanticId,
        entity: EntityId,
    },
    RelationCell {
        relation: SemanticId,
        row: usize,
        column: usize,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum DynamicViolationWitness {
    RelationUniqueness {
        relation: SemanticId,
        row_key: Vec<kernel_semantics::CanonicalEqKey>,
    },
    MissingLiveReference {
        location: DynamicViolationLocation,
        target_type: SemanticId,
        target: EntityId,
    },
    MissingCapabilityRequiredField {
        capability: SemanticId,
        field: SemanticId,
        entity: EntityId,
    },
    FieldRule {
        field: SemanticId,
        entity: EntityId,
        rule_index: usize,
    },
    RelationColumnRule {
        relation: SemanticId,
        row: usize,
        column: usize,
        rule_index: usize,
    },
    EntityRule {
        owner: SemanticId,
        entity: EntityId,
        rule_index: usize,
    },
    ModelRule {
        rule_index: usize,
    },
}

fn add_missing_live_reference_violations(
    value: &Value,
    location: &DynamicViolationLocation,
    entity_types: &DenseTypeExtents,
    multiplier: u64,
    measure: &mut ViolationMeasure<DynamicViolationWitness>,
) -> Result<(), ValidationError> {
    match value {
        Value::LiveEntityRef { entity_type, id } => {
            if !entity_types.contains(*id, *entity_type) {
                measure.add(
                    DynamicViolationWitness::MissingLiveReference {
                        location: location.clone(),
                        target_type: *entity_type,
                        target: *id,
                    },
                    multiplier,
                )?;
            }
        }
        Value::Product(values) => {
            for value in values.values() {
                add_missing_live_reference_violations(
                    value,
                    location,
                    entity_types,
                    multiplier,
                    measure,
                )?;
            }
        }
        Value::Seq(values)
        | Value::Set {
            elements: values, ..
        } => {
            for value in values {
                add_missing_live_reference_violations(
                    value,
                    location,
                    entity_types,
                    multiplier,
                    measure,
                )?;
            }
        }
        Value::Variant { value, .. } => add_missing_live_reference_violations(
            value,
            location,
            entity_types,
            multiplier,
            measure,
        )?,
        Value::Option(value) => {
            if let Some(value) = value.as_deref() {
                add_missing_live_reference_violations(
                    value,
                    location,
                    entity_types,
                    multiplier,
                    measure,
                )?;
            }
        }
        Value::Bag { entries, .. } => {
            for (value, multiplicity) in entries {
                let nested = multiplier
                    .checked_mul(*multiplicity)
                    .ok_or(ViolationMeasureError::MultiplicityOverflow)?;
                add_missing_live_reference_violations(
                    value,
                    location,
                    entity_types,
                    nested,
                    measure,
                )?;
            }
        }
        Value::Map { entries, .. } => {
            for (key, value) in entries {
                add_missing_live_reference_violations(
                    key,
                    location,
                    entity_types,
                    multiplier,
                    measure,
                )?;
                add_missing_live_reference_violations(
                    value,
                    location,
                    entity_types,
                    multiplier,
                    measure,
                )?;
            }
        }
        Value::Unit
        | Value::Bool(_)
        | Value::I64(_)
        | Value::F64Bits(_)
        | Value::Text(_)
        | Value::HistoricalEntityId { .. } => {}
    }
    Ok(())
}

/// Dynamic reference component of the exact zero-measure derivative. Uses
/// the same nested multiplicity and actual-tag semantics as the full VMF.
pub fn checkpoint_value_has_zero_live_ref_measure1055(
    value: &Value,
    location: &DynamicViolationLocation,
    entity_types: &DenseTypeExtents,
) -> Result<bool, ValidationError> {
    let mut measure = ViolationMeasure::new();
    add_missing_live_reference_violations(value, location, entity_types, 1, &mut measure)?;
    Ok(measure.is_zero())
}

/// Exact finite non-negative measure for currently modeled dynamic invariants.
///
/// Structural type/schema errors remain ordinary validation errors. This
/// measure captures invariants whose failure has stable finite witnesses and
/// can therefore be maintained incrementally by Γ-DTC/VMF later without
/// changing the publication contract.
pub fn dynamic_violation_measure(
    context: &SemanticContext,
    registry: &SemanticRegistry,
    state: &DatabaseState,
    entity_types: &DenseTypeExtents,
) -> Result<ViolationMeasure<DynamicViolationWitness>, ValidationError> {
    dynamic_violation_measure_impl(
        context,
        registry,
        &state.model.fields,
        entity_types,
        Some(state),
        None,
    )
}

/// Builds exact Γ/VMF witnesses with relation observations issued by a pinned
/// physical source. ModelFields supplies the non-row value authority;
/// its relation payload is not read by this path. Callers must independently
/// bind the issuer's epoch and schema and certify its model-rule witnesses.
pub fn dynamic_violation_measure_from_source(
    context: &SemanticContext,
    registry: &SemanticRegistry,
    fields: &ModelFields,
    entity_types: &DenseTypeExtents,
    source: &dyn RelationRuleSource,
    model_rule_witnesses: &ModelRuleWitnessState,
) -> Result<ViolationMeasure<DynamicViolationWitness>, ValidationError> {
    dynamic_violation_measure_impl(
        context,
        registry,
        fields,
        entity_types,
        None,
        Some((source, model_rule_witnesses)),
    )
}

fn dynamic_violation_measure_impl(
    context: &SemanticContext,
    registry: &SemanticRegistry,
    fields: &ModelFields,
    entity_types: &DenseTypeExtents,
    legacy_state: Option<&DatabaseState>,
    source: Option<(&dyn RelationRuleSource, &ModelRuleWitnessState)>,
) -> Result<ViolationMeasure<DynamicViolationWitness>, ValidationError> {
    let compiled_rules = crate::CompiledRulePlan::compile(context);
    let mut measure = ViolationMeasure::new();

    for relation in context.schema.relations() {
        let relation_measure = if let Some((reader, witnesses)) = source {
            relation_dynamic_violation_measure_from_source_with_plan(
                context,
                registry,
                entity_types,
                relation.id,
                &compiled_rules,
                reader,
                witnesses,
            )?
        } else {
            relation_dynamic_violation_measure_with_plan(
                context,
                registry,
                legacy_state.ok_or(ValidationError::TypeMismatch)?,
                entity_types,
                relation.id,
                &compiled_rules,
                None,
                true,
            )?
        };
        for (witness, mass) in relation_measure.iter() {
            measure.add(witness.clone(), mass)?;
        }
    }

    for (&(field, entity), value) in fields {
        add_missing_live_reference_violations(
            value,
            &DynamicViolationLocation::Field { field, entity },
            entity_types,
            1,
            &mut measure,
        )?;
        for (rule_index, rule) in compiled_rules.field_rules(field).iter().enumerate() {
            if !rule.matches(value).unwrap_or(false) {
                measure.add(
                    DynamicViolationWitness::FieldRule {
                        field,
                        entity,
                        rule_index,
                    },
                    1,
                )?;
            }
        }
    }
    for owner in compiled_rules.entity_rule_owners() {
        for entity in entity_types.entities(owner) {
            for (rule_index, rule) in compiled_rules.entity_rules(owner).iter().enumerate() {
                let matches = rule
                    .matches_semantic(
                        &|coordinate| match coordinate {
                            kernel_schema::RuleValueExpr::Input => None,
                            kernel_schema::RuleValueExpr::Field(field) => {
                                fields.get(&(*field, entity))
                            }
                        },
                        context,
                        registry,
                    )
                    .unwrap_or(false);
                if !matches {
                    measure.add(
                        DynamicViolationWitness::EntityRule {
                            owner,
                            entity,
                            rule_index,
                        },
                        1,
                    )?;
                }
            }
        }
    }

    for capability in context.schema.capabilities() {
        for &field_id in capability.required_fields.keys() {
            for entity in entity_types.entities(capability.id) {
                if !fields.contains_key(&(field_id, entity)) {
                    measure.add(
                        DynamicViolationWitness::MissingCapabilityRequiredField {
                            capability: capability.id,
                            field: field_id,
                            entity,
                        },
                        1,
                    )?;
                }
            }
        }
    }

    Ok(measure)
}

/// Zero-measure derivative for an admitted relation-only transition. The caller
/// must independently prove zero source measure, unchanged nonrelation extents,
/// exact survivor identity, and Set uniqueness via the B1/Physical receipt.
/// Unlike declared-type checking, this also verifies the actual live-reference
/// type tag (including nested values and multiplicity overflow).
pub fn relation_delta_preserves_zero_dynamic_measure1051<'a>(
    context: &SemanticContext,
    entity_types: &DenseTypeExtents,
    insertions: impl IntoIterator<Item = (SemanticId, &'a [Vec<Value>])>,
    model_rule_witnesses: &ModelRuleWitnessState,
) -> Result<bool, ValidationError> {
    let rules = crate::CompiledRulePlan::compile(context);
    let mut measure = ViolationMeasure::new();
    for (relation, rows) in insertions {
        let definition = context
            .schema
            .relation(relation)
            .ok_or(ValidationError::UnknownRelation(relation))?;
        for (row_index, row) in rows.iter().enumerate() {
            if row.len() != definition.columns.len() {
                return Err(ValidationError::TypeMismatch);
            }
            for (column, value) in row.iter().enumerate() {
                add_missing_live_reference_violations(
                    value,
                    &DynamicViolationLocation::RelationCell {
                        relation,
                        row: row_index,
                        column,
                    },
                    entity_types,
                    1,
                    &mut measure,
                )?;
                for rule in rules.relation_column_rules(context, relation, column) {
                    if !rule.matches(value).unwrap_or(false) {
                        return Ok(false);
                    }
                }
            }
        }
    }
    if rules.model_rules().len() != model_rule_witnesses.len() {
        return Err(ValidationError::ModelRuleEvaluation);
    }
    for rule in 0..model_rule_witnesses.len() {
        if !model_rule_witnesses
            .is_satisfied(context, rule)
            .map_err(|_| ValidationError::ModelRuleEvaluation)?
        {
            return Ok(false);
        }
    }
    Ok(measure.is_zero())
}

/// Exact finite violation measure whose witnesses are local to one relation.
///
/// This is the Γ-VMF derivative boundary for relation-data-only transitions:
/// when carriers, fields, lifecycle and Γ are unchanged, only relation-local
/// uniqueness and relation-cell live-reference witnesses can change.
pub fn relation_dynamic_violation_measure(
    context: &SemanticContext,
    registry: &SemanticRegistry,
    state: &DatabaseState,
    entity_types: &DenseTypeExtents,
    relation_id: SemanticId,
) -> Result<ViolationMeasure<DynamicViolationWitness>, ValidationError> {
    let compiled_rules = crate::CompiledRulePlan::compile(context);
    relation_dynamic_violation_measure_with_plan(
        context,
        registry,
        state,
        entity_types,
        relation_id,
        &compiled_rules,
        None,
        true,
    )
}

pub fn relation_dynamic_violation_measure_selective(
    context: &SemanticContext,
    registry: &SemanticRegistry,
    state: &DatabaseState,
    entity_types: &DenseTypeExtents,
    relation_id: SemanticId,
    footprint: &crate::RelationMutationFootprint,
) -> Result<ViolationMeasure<DynamicViolationWitness>, ValidationError> {
    let compiled_rules = crate::CompiledRulePlan::compile(context);
    relation_dynamic_violation_measure_with_plan(
        context,
        registry,
        state,
        entity_types,
        relation_id,
        &compiled_rules,
        Some(footprint),
        true,
    )
}

pub fn relation_dynamic_violation_measure_selective_without_model_rules(
    context: &SemanticContext,
    registry: &SemanticRegistry,
    state: &DatabaseState,
    entity_types: &DenseTypeExtents,
    relation_id: SemanticId,
    footprint: &crate::RelationMutationFootprint,
) -> Result<ViolationMeasure<DynamicViolationWitness>, ValidationError> {
    let compiled_rules = crate::CompiledRulePlan::compile(context);
    relation_dynamic_violation_measure_with_plan(
        context,
        registry,
        state,
        entity_types,
        relation_id,
        &compiled_rules,
        Some(footprint),
        false,
    )
}

pub fn model_rule_violation_measure_for_relation_mutation(
    context: &SemanticContext,
    registry: &SemanticRegistry,
    state: &DatabaseState,
    relation: SemanticId,
    footprint: &crate::RelationMutationFootprint,
) -> Result<ViolationMeasure<DynamicViolationWitness>, ValidationError> {
    let compiled_rules = crate::CompiledRulePlan::compile(context);
    let mut measure = ViolationMeasure::new();
    for (rule_index, rule) in compiled_rules.model_rules_for_mutation(relation, footprint) {
        let mass = rule
            .violation_mass_semantic(context, registry, state)
            .map_err(|_| ValidationError::ModelRuleEvaluation)?;
        if mass != 0 {
            measure.add(DynamicViolationWitness::ModelRule { rule_index }, mass)?;
        }
    }
    Ok(measure)
}

/// Physical-root observation of an exact relation-local violation measure.
/// No semantic row data is reconstructed and failed issuer reads fail closed.
fn relation_dynamic_violation_measure_from_source_with_plan(
    context: &SemanticContext,
    registry: &SemanticRegistry,
    entity_types: &DenseTypeExtents,
    relation_id: SemanticId,
    compiled_rules: &crate::CompiledRulePlan,
    source: &dyn RelationRuleSource,
    model_rule_witnesses: &ModelRuleWitnessState,
) -> Result<ViolationMeasure<DynamicViolationWitness>, ValidationError> {
    let relation = context
        .schema
        .relation(relation_id)
        .ok_or(ValidationError::UnknownRelation(relation_id))?;
    let mut measure = ViolationMeasure::new();
    let mut set_counts = BTreeMap::<Vec<kernel_semantics::CanonicalEqKey>, u64>::new();
    let mut ordinal = 0usize;
    let mut source_failure = None;
    let result = source.visit_rule_rows(relation_id, &mut |row| {
        let checked = (|| -> Result<(), ValidationError> {
            if let RelationSemantics::Set {
                column_equivalences,
            } = &relation.semantics
            {
                if row.len() != column_equivalences.len() {
                    return Err(ValidationError::TypeMismatch);
                }
                let key = row
                    .iter()
                    .zip(column_equivalences)
                    .map(|(value, eq)| {
                        registry
                            .canonical_equivalence_key(context, *eq, value)
                            .map_err(ValidationError::from)
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                let count = set_counts.entry(key).or_insert(0);
                *count = count
                    .checked_add(1)
                    .ok_or(kernel_violation::ViolationMeasureError::MultiplicityOverflow)?;
            }
            for (column, value) in row.iter().enumerate() {
                add_missing_live_reference_violations(
                    value,
                    &DynamicViolationLocation::RelationCell {
                        relation: relation_id,
                        row: ordinal,
                        column,
                    },
                    entity_types,
                    1,
                    &mut measure,
                )?;
                for (rule_index, rule) in compiled_rules
                    .relation_column_rules(context, relation_id, column)
                    .iter()
                    .enumerate()
                {
                    if !rule.matches(value).unwrap_or(false) {
                        measure.add(
                            DynamicViolationWitness::RelationColumnRule {
                                relation: relation_id,
                                row: ordinal,
                                column,
                                rule_index,
                            },
                            1,
                        )?;
                    }
                }
            }
            ordinal = ordinal
                .checked_add(1)
                .ok_or(ValidationError::TypeMismatch)?;
            Ok(())
        })();
        checked.map_err(|error| {
            source_failure = Some(error);
            RuleEvaluationError::TypeMismatch
        })
    });
    if result.is_err() {
        return Err(source_failure.unwrap_or(ValidationError::ModelRuleEvaluation));
    }
    for (row_key, count) in set_counts {
        if count > 1 {
            measure.add(
                DynamicViolationWitness::RelationUniqueness {
                    relation: relation_id,
                    row_key,
                },
                count - 1,
            )?;
        }
    }
    for (rule_index, _) in compiled_rules
        .model_rules_for_mutation(relation_id, &crate::RelationMutationFootprint::full())
    {
        let mass = model_rule_witnesses
            .violation_mass(context, rule_index)
            .map_err(|_| ValidationError::ModelRuleEvaluation)?;
        if mass != 0 {
            measure.add(DynamicViolationWitness::ModelRule { rule_index }, mass)?;
        }
    }
    Ok(measure)
}

#[allow(
    clippy::too_many_arguments,
    reason = "Keep explicit semantic and durability inputs at this boundary."
)]
fn relation_dynamic_violation_measure_with_plan(
    context: &SemanticContext,
    registry: &SemanticRegistry,
    state: &DatabaseState,
    entity_types: &DenseTypeExtents,
    relation_id: SemanticId,
    compiled_rules: &crate::CompiledRulePlan,
    footprint: Option<&crate::RelationMutationFootprint>,
    include_model_rules: bool,
) -> Result<ViolationMeasure<DynamicViolationWitness>, ValidationError> {
    let relation = context
        .schema
        .relation(relation_id)
        .ok_or(ValidationError::UnknownRelation(relation_id))?;
    // Observe the immutable relation root directly. No owned row-world is
    // reconstructed merely to calculate an exact Γ-VMF certificate.
    let rows = state.model.relations.get_shared(&relation_id);
    let mut measure = ViolationMeasure::new();

    if let RelationSemantics::Set {
        column_equivalences,
    } = &relation.semantics
    {
        let uniqueness = relation_uniqueness_violation_measure_from_rows(
            rows.into_iter()
                .flat_map(|source| source.iter().map(Vec::as_slice)),
            column_equivalences,
            context,
            registry,
        )?;
        for (witness, mass) in uniqueness.iter() {
            measure.add(
                DynamicViolationWitness::RelationUniqueness {
                    relation: relation_id,
                    row_key: witness.row_key.clone(),
                },
                mass,
            )?;
        }
    }

    for (row_index, row) in rows
        .into_iter()
        .flat_map(|source| source.iter())
        .enumerate()
    {
        for (column, value) in row.iter().enumerate() {
            add_missing_live_reference_violations(
                value,
                &DynamicViolationLocation::RelationCell {
                    relation: relation_id,
                    row: row_index,
                    column,
                },
                entity_types,
                1,
                &mut measure,
            )?;
            for (rule_index, rule) in compiled_rules
                .relation_column_rules(context, relation_id, column)
                .iter()
                .enumerate()
            {
                if !rule.matches(value).unwrap_or(false) {
                    measure.add(
                        DynamicViolationWitness::RelationColumnRule {
                            relation: relation_id,
                            row: row_index,
                            column,
                            rule_index,
                        },
                        1,
                    )?;
                }
            }
        }
    }

    if include_model_rules {
        let full = crate::RelationMutationFootprint::full();
        let footprint = footprint.unwrap_or(&full);
        for (rule_index, rule) in compiled_rules.model_rules_for_mutation(relation_id, footprint) {
            let mass = rule
                .violation_mass_semantic(context, registry, state)
                .map_err(|_| ValidationError::ModelRuleEvaluation)?;
            if mass != 0 {
                measure.add(DynamicViolationWitness::ModelRule { rule_index }, mass)?;
            }
        }
    }

    Ok(measure)
}

/// Builds the exact non-negative uniqueness-violation measure for a Set relation.
///
/// Every semantic row class with mass `m > 1` contributes mass `m - 1`. Hence
/// the measure is zero iff relation rows are unique under the pinned Γ equality.
pub fn relation_uniqueness_violation_measure(
    rows: &[Vec<Value>],
    column_equivalences: &[SemanticId],
    context: &SemanticContext,
    registry: &SemanticRegistry,
) -> Result<ViolationMeasure<RelationUniquenessWitness>, ValidationError> {
    relation_uniqueness_violation_measure_from_rows(
        rows.iter().map(Vec::as_slice),
        column_equivalences,
        context,
        registry,
    )
}

fn relation_uniqueness_violation_measure_from_rows<'a>(
    rows: impl IntoIterator<Item = &'a [Value]>,
    column_equivalences: &[SemanticId],
    context: &SemanticContext,
    registry: &SemanticRegistry,
) -> Result<ViolationMeasure<RelationUniquenessWitness>, ValidationError> {
    let mut counts = BTreeMap::<Vec<kernel_semantics::CanonicalEqKey>, u64>::new();
    for row in rows {
        if row.len() != column_equivalences.len() {
            return Err(ValidationError::TypeMismatch);
        }
        let key = row
            .iter()
            .zip(column_equivalences)
            .map(|(value, equivalence)| {
                registry
                    .canonical_equivalence_key(context, *equivalence, value)
                    .map_err(ValidationError::from)
            })
            .collect::<Result<Vec<_>, _>>()?;
        let count = counts.entry(key).or_insert(0);
        *count = count
            .checked_add(1)
            .ok_or(ViolationMeasureError::MultiplicityOverflow)?;
    }

    let mut measure = ViolationMeasure::new();
    for (row_key, count) in counts {
        if count > 1 {
            measure.add(RelationUniquenessWitness { row_key }, count - 1)?;
        }
    }
    Ok(measure)
}
