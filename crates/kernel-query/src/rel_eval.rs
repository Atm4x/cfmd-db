use super::{
    AggregateSpec, BTreeMap, BTreeSet, CanonicalRowKey, OrderComparison, OrderDirection,
    PreparedRelExpr, RelExpr, RelQueryError, RelType, RelationOccurrenceCertificate,
    RelationScanOccurrenceSeed, RelationValue, Row, Value, anti_join_relation_values,
    canonical_row_key, difference_relation_values, distinct_rows,
    distinct_rows_with_canonical_keys, group_relation_value, project_rows, query_types_compatible,
    relation_column_equivalence, relation_column_equivalences, union_relation_values,
    validate_query_equivalence, value_shape_matches_type,
};
use crate::{OccurrenceWork1105, relation_state::CanonicalRowEvidence};

#[path = "rel_eval_group1216.rs"]
mod group1216;

pub(super) fn collect_rel_source_relations(
    query: &RelExpr,
    out: &mut BTreeSet<kernel_types::SemanticId>,
) {
    match query {
        RelExpr::Scan(relation) => {
            out.insert(*relation);
        }
        RelExpr::FilterEqConst { input, .. }
        | RelExpr::FilterOrderConst { input, .. }
        | RelExpr::FilterEqColumns { input, .. }
        | RelExpr::Project { input, .. }
        | RelExpr::Distinct { input, .. }
        | RelExpr::Group { input, .. }
        | RelExpr::TopKWithTies { input, .. }
        | RelExpr::PromoteToBag(input) => collect_rel_source_relations(input, out),
        RelExpr::JoinEq { left, right, .. }
        | RelExpr::Difference { left, right }
        | RelExpr::Union { left, right }
        | RelExpr::AntiJoin { left, right, .. } => {
            collect_rel_source_relations(left, out);
            collect_rel_source_relations(right, out);
        }
    }
}

fn collect_rel_orderings(query: &RelExpr, out: &mut BTreeSet<kernel_types::SemanticId>) {
    match query {
        RelExpr::FilterOrderConst {
            input, ordering, ..
        }
        | RelExpr::TopKWithTies {
            input, ordering, ..
        } => {
            out.insert(*ordering);
            collect_rel_orderings(input, out);
        }
        RelExpr::FilterEqConst { input, .. }
        | RelExpr::FilterEqColumns { input, .. }
        | RelExpr::Project { input, .. }
        | RelExpr::Distinct { input, .. }
        | RelExpr::Group { input, .. }
        | RelExpr::PromoteToBag(input) => collect_rel_orderings(input, out),
        RelExpr::JoinEq { left, right, .. }
        | RelExpr::Difference { left, right }
        | RelExpr::Union { left, right }
        | RelExpr::AntiJoin { left, right, .. } => {
            collect_rel_orderings(left, out);
            collect_rel_orderings(right, out);
        }
        RelExpr::Scan(_) => {}
    }
}

struct RelEvalContext<'a> {
    source: &'a dyn crate::RelationReadSource,
    semantic: &'a kernel_schema::SemanticContext,
    registry: &'a kernel_semantics::SemanticRegistry,
    compiled_orderings: &'a BTreeMap<kernel_types::SemanticId, kernel_semantics::CompiledOrdering>,
    work1244: &'a std::cell::RefCell<crate::OccurrenceWork1105>,
    cold_root1277: Option<(&'a RelExpr, usize)>,
    scan_seeds: Option<&'a BTreeMap<kernel_types::SemanticId, RelationScanOccurrenceSeed>>,
}

pub(super) fn evaluate_prepared_expr(
    expr: &RelExpr,
    model: &dyn crate::RelationReadSource,
    semantic: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
    compiled_orderings: &BTreeMap<kernel_types::SemanticId, kernel_semantics::CompiledOrdering>,
) -> Result<RelationValue, RelQueryError> {
    let work = std::cell::RefCell::new(crate::OccurrenceWork1105::new(usize::MAX));
    evaluate_prepared_expr_with_work1244(expr, model, semantic, registry, compiled_orderings, &work)
}

pub(super) fn evaluate_prepared_expr_with_work1244(
    expr: &RelExpr,
    model: &dyn crate::RelationReadSource,
    semantic: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
    compiled_orderings: &BTreeMap<kernel_types::SemanticId, kernel_semantics::CompiledOrdering>,
    work: &std::cell::RefCell<crate::OccurrenceWork1105>,
) -> Result<RelationValue, RelQueryError> {
    let eval = RelEvalContext {
        work1244: work,
        cold_root1277: work
            .borrow()
            .cold_root_output1277()
            .map(|limit| (expr, limit)),
        source: model,
        semantic,
        registry,
        compiled_orderings,
        scan_seeds: None,
    };
    expr.evaluate_unchecked(&eval)
}

pub(super) fn evaluate_prepared_expr_with_occurrence_certificate(
    expr: &RelExpr,
    model: &dyn crate::RelationReadSource,
    semantic: &kernel_schema::SemanticContext,
    binding: &kernel_semantics::SchemaBinding,
    registry: &kernel_semantics::SemanticRegistry,
    compiled_orderings: &BTreeMap<kernel_types::SemanticId, kernel_semantics::CompiledOrdering>,
) -> Result<(RelationValue, RelationOccurrenceCertificate), RelQueryError> {
    let work = std::cell::RefCell::new(crate::OccurrenceWork1105::new(usize::MAX));
    let eval = RelEvalContext {
        work1244: &work,
        cold_root1277: None,
        source: model,
        semantic,
        registry,
        compiled_orderings,
        scan_seeds: None,
    };
    let (value, result_type, canonical_keys_by_row) =
        evaluate_expr_with_canonical_keys(expr, &eval)?;
    let certificate = RelationOccurrenceCertificate::from_dense_set_keys(
        result_type,
        binding,
        canonical_keys_by_row,
    )?;
    Ok((value, certificate))
}

pub(super) fn evaluate_prepared_expr_with_occurrence_certificate_seeded(
    expr: &RelExpr,
    model: &dyn crate::RelationReadSource,
    semantic: &kernel_schema::SemanticContext,
    binding: &kernel_semantics::SchemaBinding,
    registry: &kernel_semantics::SemanticRegistry,
    compiled_orderings: &BTreeMap<kernel_types::SemanticId, kernel_semantics::CompiledOrdering>,
    scan_seeds: &BTreeMap<kernel_types::SemanticId, RelationScanOccurrenceSeed>,
) -> Result<(RelationValue, RelationOccurrenceCertificate), RelQueryError> {
    let work = std::cell::RefCell::new(crate::OccurrenceWork1105::new(usize::MAX));
    let eval = RelEvalContext {
        work1244: &work,
        cold_root1277: None,
        source: model,
        semantic,
        registry,
        compiled_orderings,
        scan_seeds: Some(scan_seeds),
    };
    let (value, result_type, canonical_keys_by_row) =
        evaluate_expr_with_canonical_keys(expr, &eval)?;
    let certificate = RelationOccurrenceCertificate::from_dense_set_keys(
        result_type,
        binding,
        canonical_keys_by_row,
    )?;
    Ok((value, certificate))
}

pub(super) fn evaluate_prepared_expr_seeded(
    expr: &RelExpr,
    model: &dyn crate::RelationReadSource,
    semantic: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
    compiled_orderings: &BTreeMap<kernel_types::SemanticId, kernel_semantics::CompiledOrdering>,
    scan_seeds: &BTreeMap<kernel_types::SemanticId, RelationScanOccurrenceSeed>,
) -> Result<RelationValue, RelQueryError> {
    let work = std::cell::RefCell::new(crate::OccurrenceWork1105::new(usize::MAX));
    let eval = RelEvalContext {
        work1244: &work,
        cold_root1277: None,
        source: model,
        semantic,
        registry,
        compiled_orderings,
        scan_seeds: Some(scan_seeds),
    };
    evaluate_expr_with_canonical_keys(expr, &eval).map(|(value, _, _)| value)
}

#[allow(
    clippy::too_many_lines,
    reason = "Keep the complete operator or protocol case analysis together."
)]
fn evaluate_expr_with_canonical_keys(
    expr: &RelExpr,
    eval: &RelEvalContext<'_>,
) -> Result<(RelationValue, RelType, CanonicalRowEvidence), RelQueryError> {
    let result_type = expr.typecheck(eval.semantic, eval.registry)?;
    if !matches!(
        result_type.semantics,
        kernel_schema::RelationSemantics::Set { .. }
    ) {
        return Err(RelQueryError::CanonicalObservationUnavailable);
    }

    let projected_quotient = match expr {
        RelExpr::Distinct {
            input,
            column_equivalences,
        } => RelExpr::eval_tree_quotient1217(
            input,
            (0..column_equivalences.len()).collect(),
            column_equivalences,
            eval,
        )?,
        RelExpr::Project { input, columns } => RelExpr::eval_tree_quotient1217(
            input,
            columns.clone(),
            relation_column_equivalences(&result_type),
            eval,
        )?,
        _ => None,
    };
    if let Some(value) = projected_quotient {
        let eqs = relation_column_equivalences(&result_type);
        let keys = value
            .rows()
            .iter()
            .map(|row| canonical_row_key(row, eqs, eval.semantic, eval.registry))
            .collect::<Result<Vec<_>, _>>()?;
        return Ok((value, result_type, CanonicalRowEvidence::from_dense(keys)));
    }

    let (value, canonical_keys_by_row) = match expr {
        RelExpr::Scan(relation) => {
            let seed = eval
                .scan_seeds
                .and_then(|seeds| seeds.get(relation))
                .ok_or(RelQueryError::CanonicalObservationUnavailable)?;
            if seed.relation() != *relation
                || seed.result_type() != &result_type
                || seed.semantic_context() != eval.semantic
            {
                return Err(RelQueryError::StructuralRewriteBaseMismatch);
            }
            let value = RelExpr::eval_scan(*relation, eval)?;
            if value.rows().len() != seed.row_count() {
                return Err(RelQueryError::StructuralRewriteBaseMismatch);
            }
            (value, seed.canonical_keys_by_row())
        }
        RelExpr::Union { left, right } => {
            let equivalences = relation_column_equivalences(&result_type).to_vec();
            match (
                evaluate_expr_with_canonical_keys(left, eval),
                evaluate_expr_with_canonical_keys(right, eval),
            ) {
                (Ok((left_value, _, left_keys)), Ok((right_value, _, right_keys))) => {
                    union_relation_values_from_canonical_keys(
                        left_value,
                        left_keys,
                        right_value,
                        right_keys,
                        &equivalences,
                    )?
                }
                (Err(RelQueryError::CanonicalObservationUnavailable), _)
                | (_, Err(RelQueryError::CanonicalObservationUnavailable)) => {
                    let left_value = left.evaluate_unchecked(eval)?;
                    let right_value = right.evaluate_unchecked(eval)?;
                    union_relation_values_with_canonical_keys(
                        left_value,
                        right_value,
                        &equivalences,
                        eval.semantic,
                        eval.registry,
                    )?
                }
                (Err(error), _) | (_, Err(error)) => return Err(error),
            }
        }
        RelExpr::JoinEq {
            left,
            right,
            left_column,
            right_column,
            equivalence,
        } => {
            let (left_value, _left_type, left_keys) =
                evaluate_expr_with_canonical_keys(left, eval)?;
            let (right_value, _right_type, right_keys) =
                evaluate_expr_with_canonical_keys(right, eval)?;
            join_relation_values_with_canonical_keys(
                left_value,
                left_keys,
                right_value,
                right_keys,
                *left_column,
                *right_column,
                *equivalence,
                eval.semantic,
                eval.registry,
            )?
        }
        RelExpr::Difference { left, right } => {
            let equivalences = relation_column_equivalences(&result_type).to_vec();
            match (
                evaluate_expr_with_canonical_keys(left, eval),
                evaluate_expr_with_canonical_keys(right, eval),
            ) {
                (Ok((left_value, _, left_keys)), Ok((right_value, _, right_keys))) => {
                    difference_relation_values_from_canonical_keys(
                        left_value,
                        left_keys,
                        right_value,
                        right_keys,
                        &equivalences,
                    )?
                }
                (Err(RelQueryError::CanonicalObservationUnavailable), _)
                | (_, Err(RelQueryError::CanonicalObservationUnavailable)) => {
                    let left_value = left.evaluate_unchecked(eval)?;
                    let right_value = right.evaluate_unchecked(eval)?;
                    difference_relation_values_with_canonical_keys(
                        left_value,
                        right_value,
                        &equivalences,
                        eval.semantic,
                        eval.registry,
                    )?
                }
                (Err(error), _) | (_, Err(error)) => return Err(error),
            }
        }
        RelExpr::AntiJoin {
            left,
            right,
            left_column,
            right_column,
            equivalence,
        } => {
            let (left_value, left_type, left_keys) = evaluate_expr_with_canonical_keys(left, eval)?;
            if left_type != result_type {
                return Err(RelQueryError::TypeMismatch);
            }
            let (right_value, right_column) =
                RelExpr::eval_anti_support1220(right, *right_column, *equivalence, eval)?;
            anti_join_relation_values_with_canonical_keys(
                left_value,
                left_keys,
                &right_value,
                *left_column,
                right_column,
                *equivalence,
                eval.semantic,
                eval.registry,
            )?
        }
        RelExpr::Distinct {
            input,
            column_equivalences,
        } => match evaluate_expr_with_canonical_keys(input, eval) {
            Ok((
                RelationValue::Set {
                    rows,
                    column_equivalences: input_equivalences,
                },
                _,
                keys,
            )) if input_equivalences == *column_equivalences => (
                RelationValue::Set {
                    rows,
                    column_equivalences: input_equivalences,
                },
                keys,
            ),
            Ok(_) | Err(RelQueryError::CanonicalObservationUnavailable) => {
                let rows = input.evaluate_unchecked(eval)?.into_rows();
                let (rows, canonical_keys) = distinct_rows_with_canonical_keys(
                    rows,
                    column_equivalences,
                    eval.semantic,
                    eval.registry,
                )?;
                (
                    RelationValue::Set {
                        rows,
                        column_equivalences: column_equivalences.clone(),
                    },
                    CanonicalRowEvidence::from_dense(canonical_keys),
                )
            }
            Err(error) => return Err(error),
        },
        RelExpr::Project { input, columns } => {
            let equivalences = relation_column_equivalences(&result_type).to_vec();
            match evaluate_expr_with_canonical_keys(input, eval) {
                Ok((RelationValue::Set { rows, .. }, _, input_keys)) => {
                    project_relation_value_from_canonical_keys(
                        rows,
                        input_keys,
                        columns,
                        equivalences,
                    )?
                }
                Ok(_) | Err(RelQueryError::CanonicalObservationUnavailable) => {
                    let input_value = input.evaluate_unchecked(eval)?;
                    let RelationValue::Set { rows, .. } = input_value else {
                        return Err(RelQueryError::CanonicalObservationUnavailable);
                    };
                    let rows = project_rows(rows, columns)?;
                    let (rows, canonical_keys) = distinct_rows_with_canonical_keys(
                        rows,
                        &equivalences,
                        eval.semantic,
                        eval.registry,
                    )?;
                    (
                        RelationValue::Set {
                            rows,
                            column_equivalences: equivalences,
                        },
                        CanonicalRowEvidence::from_dense(canonical_keys),
                    )
                }
                Err(error) => return Err(error),
            }
        }
        _ => return Err(RelQueryError::CanonicalObservationUnavailable),
    };

    if canonical_keys_by_row.len() != value.rows().len() {
        return Err(RelQueryError::InconsistentIncrementalDelta);
    }
    Ok((value, result_type, canonical_keys_by_row))
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "Preserve the existing value-taking boundary contract."
)]
fn union_relation_values_from_canonical_keys(
    left: RelationValue,
    left_keys_by_row: CanonicalRowEvidence,
    right: RelationValue,
    right_keys_by_row: CanonicalRowEvidence,
    column_equivalences: &[kernel_types::SemanticId],
) -> Result<(RelationValue, CanonicalRowEvidence), RelQueryError> {
    let (
        RelationValue::Set {
            rows: left_rows,
            column_equivalences: left_equivalences,
        },
        RelationValue::Set {
            rows: right_rows,
            column_equivalences: right_equivalences,
        },
    ) = (left, right)
    else {
        return Err(RelQueryError::CanonicalObservationUnavailable);
    };
    if left_equivalences != column_equivalences
        || right_equivalences != column_equivalences
        || left_rows.len() != left_keys_by_row.len()
        || right_rows.len() != right_keys_by_row.len()
    {
        return Err(RelQueryError::TypeMismatch);
    }
    let mut keyed_rows = Vec::with_capacity(left_rows.len() + right_rows.len());
    keyed_rows.extend(
        left_rows
            .into_iter()
            .zip(left_keys_by_row.iter().cloned())
            .map(|(row, key)| (key, row)),
    );
    keyed_rows.extend(
        right_rows
            .into_iter()
            .zip(right_keys_by_row.iter().cloned())
            .map(|(row, key)| (key, row)),
    );
    keyed_rows.sort_unstable_by(|left, right| left.0.cmp(&right.0));
    keyed_rows.dedup_by(|left, right| left.0 == right.0);
    let mut rows = Vec::with_capacity(keyed_rows.len());
    let mut keys = Vec::with_capacity(keyed_rows.len());
    for (key, row) in keyed_rows {
        keys.push(key);
        rows.push(row);
    }
    Ok((
        RelationValue::Set {
            rows,
            column_equivalences: column_equivalences.to_vec(),
        },
        CanonicalRowEvidence::from_dense(keys),
    ))
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "Preserve the existing value-taking boundary contract."
)]
fn difference_relation_values_from_canonical_keys(
    left: RelationValue,
    left_keys_by_row: CanonicalRowEvidence,
    right: RelationValue,
    right_keys_by_row: CanonicalRowEvidence,
    column_equivalences: &[kernel_types::SemanticId],
) -> Result<(RelationValue, CanonicalRowEvidence), RelQueryError> {
    let (
        RelationValue::Set {
            rows: left_rows,
            column_equivalences: left_equivalences,
        },
        RelationValue::Set {
            rows: right_rows,
            column_equivalences: right_equivalences,
        },
    ) = (left, right)
    else {
        return Err(RelQueryError::CanonicalObservationUnavailable);
    };
    if left_equivalences != column_equivalences
        || right_equivalences != column_equivalences
        || left_rows.len() != left_keys_by_row.len()
        || right_rows.len() != right_keys_by_row.len()
    {
        return Err(RelQueryError::TypeMismatch);
    }
    let blocked = right_keys_by_row.iter().cloned().collect::<BTreeSet<_>>();
    let mut rows = Vec::with_capacity(left_rows.len());
    let mut keys = Vec::with_capacity(left_rows.len());
    for (row, key) in left_rows.into_iter().zip(left_keys_by_row.iter()) {
        if blocked.contains(key) {
            continue;
        }
        rows.push(row);
        keys.push(key.clone());
    }
    Ok((
        RelationValue::Set {
            rows,
            column_equivalences: column_equivalences.to_vec(),
        },
        CanonicalRowEvidence::from_dense(keys),
    ))
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "Preserve the existing value-taking boundary contract."
)]
fn project_relation_value_from_canonical_keys(
    rows: Vec<Row>,
    input_keys_by_row: CanonicalRowEvidence,
    columns: &[usize],
    output_equivalences: Vec<kernel_types::SemanticId>,
) -> Result<(RelationValue, CanonicalRowEvidence), RelQueryError> {
    if rows.len() != input_keys_by_row.len() || columns.len() != output_equivalences.len() {
        return Err(RelQueryError::TypeMismatch);
    }
    let projected_rows = project_rows(rows, columns)?;
    let mut keyed_rows = Vec::with_capacity(projected_rows.len());
    for (row, input_key) in projected_rows.into_iter().zip(input_keys_by_row.iter()) {
        let key = columns
            .iter()
            .map(|&column| {
                input_key
                    .get(column)
                    .cloned()
                    .ok_or(RelQueryError::ColumnOutOfBounds)
            })
            .collect::<Result<CanonicalRowKey, RelQueryError>>()?;
        keyed_rows.push((key, row));
    }
    keyed_rows.sort_unstable_by(|left, right| left.0.cmp(&right.0));
    keyed_rows.dedup_by(|left, right| left.0 == right.0);
    let mut rows = Vec::with_capacity(keyed_rows.len());
    let mut keys = Vec::with_capacity(keyed_rows.len());
    for (key, row) in keyed_rows {
        keys.push(key);
        rows.push(row);
    }
    Ok((
        RelationValue::Set {
            rows,
            column_equivalences: output_equivalences,
        },
        CanonicalRowEvidence::from_dense(keys),
    ))
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "Preserve the existing value-taking boundary contract."
)]
#[allow(
    clippy::too_many_arguments,
    reason = "Keep explicit semantic and durability inputs at this boundary."
)]
fn join_relation_values_with_canonical_keys(
    left: RelationValue,
    left_keys_by_row: CanonicalRowEvidence,
    right: RelationValue,
    right_keys_by_row: CanonicalRowEvidence,
    left_column: usize,
    right_column: usize,
    equivalence: kernel_types::SemanticId,
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<(RelationValue, CanonicalRowEvidence), RelQueryError> {
    let (
        RelationValue::Set {
            rows: left_rows,
            column_equivalences: left_equivalences,
        },
        RelationValue::Set {
            rows: right_rows,
            column_equivalences: right_equivalences,
        },
    ) = (left, right)
    else {
        return Err(RelQueryError::CanonicalObservationUnavailable);
    };
    if left_keys_by_row.len() != left_rows.len() || right_keys_by_row.len() != right_rows.len() {
        return Err(RelQueryError::InconsistentIncrementalDelta);
    }

    let mut right_buckets =
        BTreeMap::<kernel_semantics::CanonicalEqKey, Vec<(usize, &CanonicalRowKey)>>::new();
    for ((right_index, right_row), right_full_key) in
        right_rows.iter().enumerate().zip(right_keys_by_row.iter())
    {
        let right_key = right_row
            .get(right_column)
            .ok_or(RelQueryError::ColumnOutOfBounds)?;
        let canonical = registry
            .canonical_equivalence_key(context, equivalence, right_key)
            .map_err(RelQueryError::from)?;
        right_buckets
            .entry(canonical)
            .or_default()
            .push((right_index, right_full_key));
    }

    let mut rows = Vec::new();
    let mut canonical_keys = Vec::new();
    for (left_row, left_full_key) in left_rows.iter().zip(left_keys_by_row.iter()) {
        let left_key = left_row
            .get(left_column)
            .ok_or(RelQueryError::ColumnOutOfBounds)?;
        let canonical = registry
            .canonical_equivalence_key(context, equivalence, left_key)
            .map_err(RelQueryError::from)?;
        let Some(matches) = right_buckets.get(&canonical) else {
            continue;
        };
        for (right_index, right_full_key) in matches {
            let right_row = right_rows
                .get(*right_index)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            let mut joined = Vec::with_capacity(left_row.len() + right_row.len());
            joined.extend(left_row.iter().cloned());
            joined.extend(right_row.iter().cloned());
            rows.push(joined);

            let mut joined_key = Vec::with_capacity(left_full_key.len() + right_full_key.len());
            joined_key.extend(left_full_key.iter().cloned());
            joined_key.extend(right_full_key.iter().cloned());
            canonical_keys.push(joined_key.into());
        }
    }

    Ok((
        RelationValue::Set {
            rows,
            column_equivalences: left_equivalences
                .into_iter()
                .chain(right_equivalences)
                .collect(),
        },
        CanonicalRowEvidence::from_dense(canonical_keys),
    ))
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "Preserve the existing value-taking boundary contract."
)]
#[allow(
    clippy::too_many_arguments,
    reason = "Keep explicit semantic and durability inputs at this boundary."
)]
fn anti_join_relation_values_with_canonical_keys(
    left: RelationValue,
    left_keys_by_row: CanonicalRowEvidence,
    right: &RelationValue,
    left_column: usize,
    right_column: usize,
    equivalence: kernel_types::SemanticId,
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<(RelationValue, CanonicalRowEvidence), RelQueryError> {
    let RelationValue::Set {
        rows: left_rows,
        column_equivalences,
    } = left
    else {
        return Err(RelQueryError::CanonicalObservationUnavailable);
    };
    if left_keys_by_row.len() != left_rows.len() {
        return Err(RelQueryError::InconsistentIncrementalDelta);
    }

    let mut blocked = BTreeSet::new();
    for row in right.rows() {
        let value = row
            .get(right_column)
            .ok_or(RelQueryError::ColumnOutOfBounds)?;
        blocked.insert(
            registry
                .canonical_equivalence_key(context, equivalence, value)
                .map_err(RelQueryError::from)?,
        );
    }

    let mut rows = Vec::with_capacity(left_rows.len());
    let mut canonical_keys = Vec::with_capacity(left_rows.len());
    for (row, full_key) in left_rows.into_iter().zip(left_keys_by_row.iter()) {
        let value = row
            .get(left_column)
            .ok_or(RelQueryError::ColumnOutOfBounds)?;
        let blocker_key = registry
            .canonical_equivalence_key(context, equivalence, value)
            .map_err(RelQueryError::from)?;
        if blocked.contains(&blocker_key) {
            continue;
        }
        rows.push(row);
        canonical_keys.push(full_key.clone());
    }

    Ok((
        RelationValue::Set {
            rows,
            column_equivalences,
        },
        CanonicalRowEvidence::from_dense(canonical_keys),
    ))
}

fn difference_relation_values_with_canonical_keys(
    left: RelationValue,
    right: RelationValue,
    column_equivalences: &[kernel_types::SemanticId],
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<(RelationValue, CanonicalRowEvidence), RelQueryError> {
    let (
        RelationValue::Set {
            rows: left_rows,
            column_equivalences: left_equivalences,
        },
        RelationValue::Set {
            rows: right_rows,
            column_equivalences: right_equivalences,
        },
    ) = (left, right)
    else {
        return Err(RelQueryError::CanonicalObservationUnavailable);
    };
    if left_equivalences != column_equivalences || right_equivalences != column_equivalences {
        return Err(RelQueryError::TypeMismatch);
    }

    let mut blocked = BTreeSet::new();
    for row in right_rows {
        blocked.insert(canonical_row_key(
            &row,
            column_equivalences,
            context,
            registry,
        )?);
    }

    let mut rows = Vec::new();
    let mut canonical_keys = Vec::new();
    for row in left_rows {
        let key = canonical_row_key(&row, column_equivalences, context, registry)?;
        if blocked.contains(&key) {
            continue;
        }
        rows.push(row);
        canonical_keys.push(key);
    }
    Ok((
        RelationValue::Set {
            rows,
            column_equivalences: column_equivalences.to_vec(),
        },
        CanonicalRowEvidence::from_dense(canonical_keys),
    ))
}

fn union_relation_values_with_canonical_keys(
    left: RelationValue,
    right: RelationValue,
    column_equivalences: &[kernel_types::SemanticId],
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<(RelationValue, CanonicalRowEvidence), RelQueryError> {
    let (
        RelationValue::Set {
            rows: left_rows,
            column_equivalences: left_equivalences,
        },
        RelationValue::Set {
            rows: right_rows,
            column_equivalences: right_equivalences,
        },
    ) = (left, right)
    else {
        return Err(RelQueryError::CanonicalObservationUnavailable);
    };
    if left_equivalences != column_equivalences || right_equivalences != column_equivalences {
        return Err(RelQueryError::TypeMismatch);
    }

    let mut keyed_rows = Vec::with_capacity(left_rows.len() + right_rows.len());
    for row in left_rows.into_iter().chain(right_rows) {
        let key = canonical_row_key(&row, column_equivalences, context, registry)?;
        keyed_rows.push((key, row));
    }
    keyed_rows.sort_unstable_by(|left, right| left.0.cmp(&right.0));

    let mut rows = Vec::with_capacity(keyed_rows.len());
    let mut canonical_keys = Vec::with_capacity(keyed_rows.len());
    for (key, row) in keyed_rows {
        if canonical_keys.last().is_some_and(|last| *last == key) {
            continue;
        }
        rows.push(row);
        canonical_keys.push(key);
    }

    Ok((
        RelationValue::Set {
            rows,
            column_equivalences: column_equivalences.to_vec(),
        },
        CanonicalRowEvidence::from_dense(canonical_keys),
    ))
}

fn filter_rows_in_place1308(
    mut input: RelationValue,
    mut keep: impl FnMut(&Row) -> Result<bool, RelQueryError>,
) -> Result<RelationValue, RelQueryError> {
    let rows = match &mut input {
        RelationValue::Bag(rows) | RelationValue::Set { rows, .. } => rows,
    };
    let mut error = None;
    rows.retain(|row| {
        if error.is_some() {
            return true;
        }
        match keep(row) {
            Ok(keep) => keep,
            Err(failure) => {
                error = Some(failure);
                true
            }
        }
    });
    if let Some(error) = error {
        Err(error)
    } else {
        Ok(input)
    }
}

impl RelExpr {
    #[must_use]
    pub fn scan_relations(&self) -> BTreeSet<kernel_types::SemanticId> {
        let mut relations = BTreeSet::new();
        collect_rel_source_relations(self, &mut relations);
        relations
    }

    pub fn prepare(
        &self,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<PreparedRelExpr, RelQueryError> {
        let result_type = self.typecheck(context, registry)?;
        let binding = kernel_semantics::SchemaAuthority::certify(context, registry)?;
        self.compile_prepared(context, result_type, &binding, registry)
    }

    pub fn prepare_bound(
        &self,
        binding: &kernel_semantics::SchemaBinding,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<PreparedRelExpr, RelQueryError> {
        let projection = binding.project(registry)?;
        let context = projection.context();
        let result_type = self.typecheck(context, registry)?;
        self.compile_prepared(context, result_type, binding, registry)
    }

    fn compile_prepared(
        &self,
        context: &kernel_schema::SemanticContext,
        result_type: RelType,
        binding: &kernel_semantics::SchemaBinding,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<PreparedRelExpr, RelQueryError> {
        let mut ordering_ids = BTreeSet::new();
        collect_rel_orderings(self, &mut ordering_ids);
        let compiled_orderings = ordering_ids
            .into_iter()
            .map(|ordering| {
                registry
                    .compile_ordering(context, ordering)
                    .map(|compiled| (ordering, compiled))
                    .map_err(RelQueryError::from)
            })
            .collect::<Result<BTreeMap<_, _>, _>>()?;
        Ok(PreparedRelExpr::new(
            self.clone(),
            result_type,
            binding.clone(),
            compiled_orderings,
        ))
    }

    pub fn typecheck(
        &self,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RelType, RelQueryError> {
        match self {
            Self::Scan(relation) => Self::typecheck_scan(*relation, context),
            Self::FilterEqConst {
                input,
                column,
                value,
                equivalence,
            } => Self::typecheck_filter(input, *column, value, *equivalence, context, registry),
            Self::FilterOrderConst {
                input,
                column,
                value,
                ordering,
                ..
            } => Self::typecheck_filter_order_const(
                input, *column, value, *ordering, context, registry,
            ),
            Self::FilterEqColumns {
                input,
                left_column,
                right_column,
                equivalence,
            } => Self::typecheck_filter_columns(
                input,
                *left_column,
                *right_column,
                *equivalence,
                context,
                registry,
            ),
            Self::Project { input, columns } => {
                Self::typecheck_project(input, columns, context, registry)
            }
            Self::JoinEq {
                left,
                right,
                left_column,
                right_column,
                equivalence,
            } => Self::typecheck_join(
                left,
                right,
                *left_column,
                *right_column,
                *equivalence,
                context,
                registry,
            ),
            Self::Difference { left, right } => {
                Self::typecheck_difference(left, right, context, registry)
            }
            Self::Union { left, right } => Self::typecheck_union(left, right, context, registry),
            Self::AntiJoin {
                left,
                right,
                left_column,
                right_column,
                equivalence,
            } => Self::typecheck_anti_join(
                left,
                right,
                *left_column,
                *right_column,
                *equivalence,
                context,
                registry,
            ),
            Self::Distinct {
                input,
                column_equivalences,
            } => Self::typecheck_distinct(input, column_equivalences, context, registry),
            Self::Group {
                input,
                group_columns,
                group_equivalences,
                aggregate,
            } => Self::typecheck_group(
                input,
                group_columns,
                group_equivalences,
                aggregate,
                context,
                registry,
            ),
            Self::TopKWithTies {
                input,
                column,
                ordering,
                ..
            } => Self::typecheck_top_k_with_ties(input, *column, *ordering, context, registry),
            Self::PromoteToBag(input) => Self::typecheck_promote_to_bag(input, context, registry),
        }
    }

    fn typecheck_promote_to_bag(
        input: &Self,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RelType, RelQueryError> {
        let input_type = input.typecheck(context, registry)?;
        let column_equivalences = match input_type.semantics {
            kernel_schema::RelationSemantics::Set {
                column_equivalences,
            }
            | kernel_schema::RelationSemantics::Bag {
                column_equivalences,
            } => column_equivalences,
        };
        Ok(RelType {
            columns: input_type.columns,
            semantics: kernel_schema::RelationSemantics::Bag {
                column_equivalences,
            },
        })
    }

    fn typecheck_union(
        left: &Self,
        right: &Self,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RelType, RelQueryError> {
        let left_type = left.typecheck(context, registry)?;
        let right_type = right.typecheck(context, registry)?;
        if left_type != right_type {
            return Err(RelQueryError::TypeMismatch);
        }
        Ok(left_type)
    }

    fn typecheck_difference(
        left: &Self,
        right: &Self,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RelType, RelQueryError> {
        let left_type = left.typecheck(context, registry)?;
        let right_type = right.typecheck(context, registry)?;
        if left_type != right_type {
            return Err(RelQueryError::TypeMismatch);
        }
        Ok(left_type)
    }

    fn typecheck_anti_join(
        left: &Self,
        right: &Self,
        left_column: usize,
        right_column: usize,
        equivalence: kernel_types::SemanticId,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RelType, RelQueryError> {
        let left_type = left.typecheck(context, registry)?;
        let _ = Self::typecheck_join(
            left,
            right,
            left_column,
            right_column,
            equivalence,
            context,
            registry,
        )?;
        Ok(left_type)
    }

    pub(super) fn typecheck_scan(
        relation: kernel_types::SemanticId,
        context: &kernel_schema::SemanticContext,
    ) -> Result<RelType, RelQueryError> {
        let definition = context
            .schema
            .relation(relation)
            .ok_or(RelQueryError::UnknownRelation(relation))?;
        Ok(RelType {
            columns: definition.columns.clone(),
            semantics: definition.semantics.clone(),
        })
    }

    fn typecheck_filter(
        input: &Self,
        column: usize,
        value: &Value,
        equivalence: kernel_types::SemanticId,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RelType, RelQueryError> {
        let input_type = input.typecheck(context, registry)?;
        let column_type = input_type
            .columns
            .get(column)
            .ok_or(RelQueryError::ColumnOutOfBounds)?;
        validate_query_equivalence(equivalence, column_type, context, registry)?;
        let input_equivalence = relation_column_equivalence(&input_type, column)?;
        if !registry.equivalence_refines(context, input_equivalence, equivalence)? {
            return Err(RelQueryError::EquivalenceNotCongruentWithInputEquality);
        }
        if !value_shape_matches_type(value, column_type) {
            return Err(RelQueryError::TypeMismatch);
        }
        Ok(input_type)
    }

    fn typecheck_filter_order_const(
        input: &Self,
        column: usize,
        value: &Value,
        ordering: kernel_types::SemanticId,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RelType, RelQueryError> {
        let input_type = input.typecheck(context, registry)?;
        let column_type = input_type
            .columns
            .get(column)
            .ok_or(RelQueryError::ColumnOutOfBounds)?;
        let ordering_domain = registry.ordering_domain(context, ordering)?;
        let expected = kernel_semantics::domain_for_type(column_type)
            .map(kernel_semantics::OrderingDomain::from)
            .ok_or(RelQueryError::TypeMismatch)?;
        if ordering_domain != expected {
            return Err(RelQueryError::TypeMismatch);
        }
        let equivalence = relation_column_equivalence(&input_type, column)?;
        if !registry.ordering_congruent_with_equivalence(context, ordering, equivalence)? {
            return Err(RelQueryError::OrderingNotCongruentWithEquality);
        }
        if !value_shape_matches_type(value, column_type) {
            return Err(RelQueryError::TypeMismatch);
        }
        Ok(input_type)
    }

    fn typecheck_filter_columns(
        input: &Self,
        left_column: usize,
        right_column: usize,
        equivalence: kernel_types::SemanticId,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RelType, RelQueryError> {
        let input_type = input.typecheck(context, registry)?;
        let left_type = input_type
            .columns
            .get(left_column)
            .ok_or(RelQueryError::ColumnOutOfBounds)?;
        let right_type = input_type
            .columns
            .get(right_column)
            .ok_or(RelQueryError::ColumnOutOfBounds)?;
        if !query_types_compatible(left_type, right_type, &context.schema) {
            return Err(RelQueryError::TypeMismatch);
        }
        validate_query_equivalence(equivalence, left_type, context, registry)?;
        validate_query_equivalence(equivalence, right_type, context, registry)?;
        let left_input_equivalence = relation_column_equivalence(&input_type, left_column)?;
        let right_input_equivalence = relation_column_equivalence(&input_type, right_column)?;
        if !registry.equivalence_refines(context, left_input_equivalence, equivalence)?
            || !registry.equivalence_refines(context, right_input_equivalence, equivalence)?
        {
            return Err(RelQueryError::EquivalenceNotCongruentWithInputEquality);
        }
        Ok(input_type)
    }

    fn typecheck_project(
        input: &Self,
        columns: &[usize],
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RelType, RelQueryError> {
        let input_type = input.typecheck(context, registry)?;
        let projected_columns = columns
            .iter()
            .map(|column| {
                input_type
                    .columns
                    .get(*column)
                    .cloned()
                    .ok_or(RelQueryError::ColumnOutOfBounds)
            })
            .collect::<Result<Vec<_>, _>>()?;
        let semantics = match input_type.semantics {
            kernel_schema::RelationSemantics::Bag {
                column_equivalences,
            } => kernel_schema::RelationSemantics::Bag {
                column_equivalences: columns
                    .iter()
                    .map(|column| {
                        column_equivalences
                            .get(*column)
                            .copied()
                            .ok_or(RelQueryError::ColumnOutOfBounds)
                    })
                    .collect::<Result<Vec<_>, _>>()?,
            },
            kernel_schema::RelationSemantics::Set {
                column_equivalences,
            } => {
                let projected = columns
                    .iter()
                    .map(|column| {
                        column_equivalences
                            .get(*column)
                            .copied()
                            .ok_or(RelQueryError::ColumnOutOfBounds)
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                kernel_schema::RelationSemantics::Set {
                    column_equivalences: projected,
                }
            }
        };
        Ok(RelType {
            columns: projected_columns,
            semantics,
        })
    }

    fn typecheck_join(
        left: &Self,
        right: &Self,
        left_column: usize,
        right_column: usize,
        equivalence: kernel_types::SemanticId,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RelType, RelQueryError> {
        let left_type = left.typecheck(context, registry)?;
        let right_type = right.typecheck(context, registry)?;
        let left_key = left_type
            .columns
            .get(left_column)
            .ok_or(RelQueryError::ColumnOutOfBounds)?;
        let right_key = right_type
            .columns
            .get(right_column)
            .ok_or(RelQueryError::ColumnOutOfBounds)?;
        if !query_types_compatible(left_key, right_key, &context.schema) {
            return Err(RelQueryError::TypeMismatch);
        }
        validate_query_equivalence(equivalence, left_key, context, registry)?;
        validate_query_equivalence(equivalence, right_key, context, registry)?;
        let left_input_equivalence = relation_column_equivalence(&left_type, left_column)?;
        let right_input_equivalence = relation_column_equivalence(&right_type, right_column)?;
        if !registry.equivalence_refines(context, left_input_equivalence, equivalence)?
            || !registry.equivalence_refines(context, right_input_equivalence, equivalence)?
        {
            return Err(RelQueryError::EquivalenceNotCongruentWithInputEquality);
        }
        let semantics = match (&left_type.semantics, &right_type.semantics) {
            (
                kernel_schema::RelationSemantics::Set {
                    column_equivalences: left,
                },
                kernel_schema::RelationSemantics::Set {
                    column_equivalences: right,
                },
            ) => kernel_schema::RelationSemantics::Set {
                column_equivalences: left.iter().chain(right).copied().collect(),
            },
            (left_semantics, right_semantics) => {
                let left = match left_semantics {
                    kernel_schema::RelationSemantics::Set {
                        column_equivalences,
                    }
                    | kernel_schema::RelationSemantics::Bag {
                        column_equivalences,
                    } => column_equivalences,
                };
                let right = match right_semantics {
                    kernel_schema::RelationSemantics::Set {
                        column_equivalences,
                    }
                    | kernel_schema::RelationSemantics::Bag {
                        column_equivalences,
                    } => column_equivalences,
                };
                kernel_schema::RelationSemantics::Bag {
                    column_equivalences: left.iter().chain(right).copied().collect(),
                }
            }
        };
        let columns = left_type
            .columns
            .into_iter()
            .chain(right_type.columns)
            .collect();
        Ok(RelType { columns, semantics })
    }

    fn typecheck_group(
        input: &Self,
        group_columns: &[usize],
        group_equivalences: &[kernel_types::SemanticId],
        aggregate: &AggregateSpec,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RelType, RelQueryError> {
        let input_type = input.typecheck(context, registry)?;
        if group_columns.len() != group_equivalences.len() {
            return Err(RelQueryError::EquivalenceArityMismatch);
        }
        let mut columns = Vec::with_capacity(group_columns.len() + 1);
        for (column, equivalence) in group_columns.iter().zip(group_equivalences) {
            let ty = input_type
                .columns
                .get(*column)
                .ok_or(RelQueryError::ColumnOutOfBounds)?;
            validate_query_equivalence(*equivalence, ty, context, registry)?;
            let input_equivalence = relation_column_equivalence(&input_type, *column)?;
            if !registry.equivalence_refines(context, input_equivalence, *equivalence)? {
                return Err(RelQueryError::EquivalenceNotCongruentWithInputEquality);
            }
            columns.push(ty.clone());
        }
        let (result_type, result_equivalence) = match aggregate {
            AggregateSpec::Count { result_equivalence } => (
                kernel_schema::TypeExpr::Scalar(kernel_schema::ScalarType::I64),
                *result_equivalence,
            ),
            AggregateSpec::ExactF64Sum {
                value_column,
                result_equivalence,
            } => {
                let value_type = input_type
                    .columns
                    .get(*value_column)
                    .ok_or(RelQueryError::ColumnOutOfBounds)?;
                let f64_type = kernel_schema::TypeExpr::Scalar(kernel_schema::ScalarType::F64);
                if value_type != &f64_type {
                    return Err(RelQueryError::TypeMismatch);
                }
                (f64_type, *result_equivalence)
            }
        };
        validate_query_equivalence(result_equivalence, &result_type, context, registry)?;
        columns.push(result_type);
        let mut column_equivalences = group_equivalences.to_vec();
        column_equivalences.push(result_equivalence);
        Ok(RelType {
            columns,
            semantics: kernel_schema::RelationSemantics::Set {
                column_equivalences,
            },
        })
    }

    fn typecheck_distinct(
        input: &Self,
        column_equivalences: &[kernel_types::SemanticId],
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RelType, RelQueryError> {
        let input_type = input.typecheck(context, registry)?;
        if input_type.columns.len() != column_equivalences.len() {
            return Err(RelQueryError::EquivalenceArityMismatch);
        }
        for (equivalence, column) in column_equivalences.iter().zip(&input_type.columns) {
            validate_query_equivalence(*equivalence, column, context, registry)?;
        }
        for (index, equivalence) in column_equivalences.iter().enumerate() {
            let input_equivalence = relation_column_equivalence(&input_type, index)?;
            if !registry.equivalence_refines(context, input_equivalence, *equivalence)? {
                return Err(RelQueryError::EquivalenceNotCongruentWithInputEquality);
            }
        }
        Ok(RelType {
            columns: input_type.columns,
            semantics: kernel_schema::RelationSemantics::Set {
                column_equivalences: column_equivalences.to_vec(),
            },
        })
    }

    fn typecheck_top_k_with_ties(
        input: &Self,
        column: usize,
        ordering: kernel_types::SemanticId,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RelType, RelQueryError> {
        let input_type = input.typecheck(context, registry)?;
        let column_type = input_type
            .columns
            .get(column)
            .ok_or(RelQueryError::ColumnOutOfBounds)?;
        let ordering_domain = registry.ordering_domain(context, ordering)?;
        let expected = kernel_semantics::domain_for_type(column_type)
            .map(kernel_semantics::OrderingDomain::from)
            .ok_or(RelQueryError::TypeMismatch)?;
        if ordering_domain != expected {
            return Err(RelQueryError::TypeMismatch);
        }
        let column_equivalences = match &input_type.semantics {
            kernel_schema::RelationSemantics::Set {
                column_equivalences,
            }
            | kernel_schema::RelationSemantics::Bag {
                column_equivalences,
            } => column_equivalences,
        };
        let equivalence = *column_equivalences
            .get(column)
            .ok_or(RelQueryError::ColumnOutOfBounds)?;
        if !registry.ordering_congruent_with_equivalence(context, ordering, equivalence)? {
            return Err(RelQueryError::OrderingNotCongruentWithEquality);
        }
        Ok(input_type)
    }

    pub fn evaluate(
        &self,
        model: &dyn crate::RelationReadSource,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RelationValue, RelQueryError> {
        self.prepare(context, registry)?
            .evaluate(model, context, registry)
    }

    pub fn evaluate_with_occurrence_certificate(
        &self,
        model: &dyn crate::RelationReadSource,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<(RelationValue, RelationOccurrenceCertificate), RelQueryError> {
        self.prepare(context, registry)?
            .evaluate_with_occurrence_certificate(model, context, registry)
    }

    fn evaluate_unchecked(
        &self,
        eval: &RelEvalContext<'_>,
    ) -> Result<RelationValue, RelQueryError> {
        match self {
            Self::Scan(relation) => Self::eval_scan(*relation, eval),
            Self::FilterEqConst {
                input,
                column,
                value,
                equivalence,
            } => Self::eval_filter(
                input,
                *column,
                value,
                *equivalence,
                eval,
                eval.cold_root1277
                    .filter(|(root, _)| std::ptr::eq(*root, self))
                    .map(|(_, n)| n),
            ),
            Self::FilterOrderConst {
                input,
                column,
                value,
                ordering,
                comparison,
            } => Self::eval_filter_order_const(
                input,
                *column,
                value,
                *ordering,
                *comparison,
                eval,
                eval.cold_root1277
                    .filter(|(root, _)| std::ptr::eq(*root, self))
                    .map(|(_, n)| n),
            ),
            Self::FilterEqColumns {
                input,
                left_column,
                right_column,
                equivalence,
            } => Self::eval_filter_columns(input, *left_column, *right_column, *equivalence, eval),
            Self::Project { input, columns } => Self::eval_project(input, columns, eval),
            Self::JoinEq {
                left,
                right,
                left_column,
                right_column,
                equivalence,
            } => Self::eval_join(
                left,
                right,
                *left_column,
                *right_column,
                *equivalence,
                eval,
                eval.cold_root1277
                    .filter(|(root, _)| std::ptr::eq(*root, self))
                    .map(|(_, n)| n),
            ),
            Self::Difference { left, right } => Self::eval_difference(
                left,
                right,
                eval,
                eval.cold_root1277
                    .filter(|(root, _)| std::ptr::eq(*root, self))
                    .map(|(_, n)| n),
            ),
            Self::Union { left, right } => Self::eval_union(left, right, eval),
            Self::AntiJoin {
                left,
                right,
                left_column,
                right_column,
                equivalence,
            } => Self::eval_anti_join(left, right, *left_column, *right_column, *equivalence, eval),
            Self::Distinct {
                input,
                column_equivalences,
            } => Self::eval_distinct(input, column_equivalences, eval),
            Self::Group {
                input,
                group_columns,
                group_equivalences,
                aggregate,
            } => Self::eval_group(
                input,
                group_columns,
                group_equivalences,
                aggregate,
                eval,
                eval.cold_root1277
                    .filter(|(root, _)| std::ptr::eq(*root, self))
                    .map(|(_, n)| n),
            ),
            Self::TopKWithTies {
                input,
                column,
                ordering,
                direction,
                k,
            } => Self::eval_top_k_with_ties(
                input,
                *column,
                *ordering,
                *direction,
                *k,
                eval,
                eval.cold_root1277
                    .filter(|(root, _)| std::ptr::eq(*root, self))
                    .map(|(_, n)| n),
            ),
            Self::PromoteToBag(input) => Ok(RelationValue::Bag(
                input.evaluate_unchecked(eval)?.into_rows(),
            )),
        }
    }

    fn eval_scan(
        relation: kernel_types::SemanticId,
        eval: &RelEvalContext<'_>,
    ) -> Result<RelationValue, RelQueryError> {
        let definition = eval
            .semantic
            .schema
            .relation(relation)
            .ok_or(RelQueryError::UnknownRelation(relation))?;
        let mut rows = Vec::new();
        let scoped = eval.work1244.borrow().native_cold_scan1265();
        if scoped {
            let count = eval.source.row_count(relation)?;
            let width = definition.columns.len();
            eval.work1244
                .borrow_mut()
                .reserve_cold_scan1265(count, width)?;
            rows.try_reserve_exact(count)
                .map_err(|_| RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
            eval.source.visit_rows(relation, &mut |row| {
                if rows.len() == count || row.len() != width {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                }
                eval.work1244.borrow_mut().charge(1)?;
                let mut packed = Vec::new();
                packed
                    .try_reserve_exact(width)
                    .map_err(|_| RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
                packed.extend_from_slice(row);
                rows.push(packed);
                Ok(())
            })?;
            if rows.len() != count {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
        } else {
            eval.source.visit_rows(relation, &mut |row| {
                rows.push(row.to_vec());
                Ok(())
            })?;
        }
        Ok(match &definition.semantics {
            kernel_schema::RelationSemantics::Bag { .. } => RelationValue::Bag(rows),
            kernel_schema::RelationSemantics::Set {
                column_equivalences,
            } => RelationValue::Set {
                rows,
                column_equivalences: column_equivalences.clone(),
            },
        })
    }

    fn eval_top_k_with_ties(
        input: &Self,
        column: usize,
        ordering: kernel_types::SemanticId,
        direction: OrderDirection,
        k: usize,
        eval: &RelEvalContext<'_>,
        emit_cap: Option<usize>,
    ) -> Result<RelationValue, RelQueryError> {
        // A small direct-source TopK needs no full owned Scan result. A
        // dense or transformed input uses the normal relation evaluator.
        if let Self::Scan(relation) = input
            && k <= 64
            && let Some(compiled) = eval.compiled_orderings.get(&ordering)
        {
            let definition = eval
                .semantic
                .schema
                .relation(*relation)
                .ok_or(RelQueryError::UnknownRelation(*relation))?;
            let rows = if eval.work1244.borrow().native_cold_scan1265() {
                cold_small_topk1316(
                    eval,
                    *relation,
                    definition.columns.len(),
                    column,
                    compiled,
                    direction,
                    k,
                    emit_cap,
                )?
            } else {
                snapshot_top_k_scan1081(eval.source, *relation, column, compiled, direction, k)?
            };
            return Ok(match &definition.semantics {
                kernel_schema::RelationSemantics::Bag { .. } => RelationValue::Bag(rows),
                kernel_schema::RelationSemantics::Set {
                    column_equivalences,
                } => RelationValue::Set {
                    rows,
                    column_equivalences: column_equivalences.clone(),
                },
            });
        }
        let input_value = input.evaluate_unchecked(eval)?;
        let compiled = eval
            .compiled_orderings
            .get(&ordering)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        top_k_relation_value(input_value, column, compiled, direction, k, eval, emit_cap)
    }

    fn eval_filter(
        input: &Self,
        column: usize,
        value: &Value,
        equivalence: kernel_types::SemanticId,
        eval: &RelEvalContext<'_>,
        expected: Option<usize>,
    ) -> Result<RelationValue, RelQueryError> {
        if let Self::Scan(relation) = input {
            let definition = eval
                .semantic
                .schema
                .relation(*relation)
                .ok_or(RelQueryError::UnknownRelation(*relation))?;
            let filtered = if eval.work1244.borrow().native_cold_scan1265() {
                let extent = eval.source.row_count(*relation)?;
                let width = definition.columns.len();
                let mut work = eval.work1244.borrow_mut();
                // The independent source count bounds visits. The root
                // physical count is only allocation authority, never the
                // logical answer: continue evaluating after a forged short.
                let cap = expected.unwrap_or(extent).min(extent);
                work.reserve_cold_eager_rows1287(cap, width)?;
                let budget = || RelQueryError::OccurrenceWorkBudgetExceeded1105;
                let mut out = Vec::new();
                out.try_reserve_exact(cap).map_err(|_| budget())?;
                let mut seen = 0usize;
                let mut matched = 0usize;
                eval.source.visit_rows(*relation, &mut |row| {
                    if seen >= extent || row.len() != width {
                        return Err(RelQueryError::InconsistentIncrementalDelta);
                    }
                    seen += 1;
                    work.charge(1)?;
                    let candidate = row.get(column).ok_or(RelQueryError::ColumnOutOfBounds)?;
                    if cold_equal1328(&mut work, candidate, value, equivalence, eval)? {
                        matched += 1;
                        if out.len() < cap {
                            let mut owned = Vec::new();
                            owned.try_reserve_exact(width).map_err(|_| budget())?;
                            owned.extend_from_slice(row);
                            out.push(owned);
                        }
                    }
                    Ok(())
                })?;
                if seen != extent || expected.is_some_and(|n| n != matched) {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                }
                out
            } else {
                eval.source.filter_equal(
                    *relation,
                    column,
                    value,
                    equivalence,
                    eval.semantic,
                    eval.registry,
                )?
            };
            return Ok(match &definition.semantics {
                kernel_schema::RelationSemantics::Bag { .. } => RelationValue::Bag(filtered),
                kernel_schema::RelationSemantics::Set {
                    column_equivalences,
                } => RelationValue::Set {
                    rows: filtered,
                    column_equivalences: column_equivalences.clone(),
                },
            });
        }
        filter_rows_in_place1308(input.evaluate_unchecked(eval)?, |row| {
            let candidate = row.get(column).ok_or(RelQueryError::ColumnOutOfBounds)?;
            let mut work = eval.work1244.borrow_mut();
            if work.native_cold_scan1265() {
                cold_equal1328(&mut work, candidate, value, equivalence, eval)
            } else {
                Ok(eval
                    .registry
                    .equivalent(eval.semantic, equivalence, candidate, value)?)
            }
        })
    }

    fn eval_filter_order_const(
        input: &Self,
        column: usize,
        value: &Value,
        ordering: kernel_types::SemanticId,
        comparison: OrderComparison,
        eval: &RelEvalContext<'_>,
        expected: Option<usize>,
    ) -> Result<RelationValue, RelQueryError> {
        // Direct ordered scan, or two adjacent ordered filters over
        // one source/column/ordering. Source and inner-stage errors retain priority.
        let direct = match input {
            Self::Scan(relation) => Some((*relation, (value, comparison), None)),
            Self::FilterOrderConst {
                input: inner,
                column: inner_column,
                value: inner_value,
                ordering: inner_ordering,
                comparison: inner_comparison,
            } if *inner_column == column && *inner_ordering == ordering => match inner.as_ref() {
                Self::Scan(relation) => Some((
                    *relation,
                    (inner_value, *inner_comparison),
                    Some((value, comparison)),
                )),
                _ => None,
            },
            _ => None,
        };
        if let Some((relation, inner, outer)) = direct
            && let Some(compiled) = eval.compiled_orderings.get(&ordering)
        {
            let definition = eval
                .semantic
                .schema
                .relation(relation)
                .ok_or(RelQueryError::UnknownRelation(relation))?;
            let rows = if eval.work1244.borrow().native_cold_scan1265() {
                let source_count = eval.source.row_count(relation)?;
                let width = definition.columns.len();
                let cap = expected.unwrap_or(source_count).min(source_count);
                eval.work1244
                    .borrow_mut()
                    .reserve_cold_eager_rows1287(cap, width)?;
                let mut out = Vec::new();
                let budget = || RelQueryError::OccurrenceWorkBudgetExceeded1105;
                out.try_reserve_exact(cap).map_err(|_| budget())?;
                let mut matched = 0usize;
                cold_filter_range_scan1343(
                    eval,
                    relation,
                    source_count,
                    width,
                    column,
                    compiled,
                    inner,
                    outer,
                    |row| {
                        if matched == source_count || row.len() != width {
                            return Err(RelQueryError::InconsistentIncrementalDelta);
                        }
                        matched += 1;
                        if out.len() < cap {
                            let mut owned = Vec::new();
                            owned.try_reserve_exact(width).map_err(|_| budget())?;
                            owned.extend_from_slice(row);
                            out.push(owned);
                        }
                        Ok(())
                    },
                )?;
                if expected.is_some_and(|n| n != matched) {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                }
                out
            } else {
                filter_range_scan1082(eval.source, relation, column, compiled, inner, outer)?
            };
            return Ok(match &definition.semantics {
                kernel_schema::RelationSemantics::Bag { .. } => RelationValue::Bag(rows),
                kernel_schema::RelationSemantics::Set {
                    column_equivalences,
                } => RelationValue::Set {
                    rows,
                    column_equivalences: column_equivalences.clone(),
                },
            });
        }
        let input_value = input.evaluate_unchecked(eval)?;
        let compiled = eval
            .compiled_orderings
            .get(&ordering)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        if eval.work1244.borrow().native_cold_scan1265() {
            let mut work = eval.work1244.borrow_mut();
            let threshold = cold_order_atom1343(&mut work, value, compiled, eval)?;
            let result = filter_rows_in_place1308(input_value, |row| {
                let value = row.get(column).ok_or(RelQueryError::ColumnOutOfBounds)?;
                work.charge(1)?;
                let key = cold_order_atom1343(&mut work, value, compiled, eval)?;
                let order = work.cold_compare_order1310(&key.0, &threshold.0, threshold.1)?;
                let bytes = key.2;
                drop(key);
                work.release_cold_extra1307(bytes);
                Ok(order_filter_passes1082(order, comparison))
            });
            let bytes = threshold.2;
            drop(threshold);
            work.release_cold_extra1307(bytes);
            let result = result?;
            if expected.is_some_and(|n| n != result.rows().len()) {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            return Ok(result);
        }
        let threshold = compiled.canonical_key(value)?;
        filter_rows_in_place1308(input_value, |row| {
            let value = row.get(column).ok_or(RelQueryError::ColumnOutOfBounds)?;
            let order = compiled.canonical_key(value)?.cmp(&threshold);
            Ok(order_filter_passes1082(order, comparison))
        })
    }

    fn eval_filter_columns(
        input: &Self,
        left_column: usize,
        right_column: usize,
        equivalence: kernel_types::SemanticId,
        eval: &RelEvalContext<'_>,
    ) -> Result<RelationValue, RelQueryError> {
        filter_rows_in_place1308(input.evaluate_unchecked(eval)?, |row| {
            let left = row
                .get(left_column)
                .ok_or(RelQueryError::ColumnOutOfBounds)?;
            let right = row
                .get(right_column)
                .ok_or(RelQueryError::ColumnOutOfBounds)?;
            let mut work = eval.work1244.borrow_mut();
            if work.native_cold_scan1265() {
                cold_equal1328(&mut work, left, right, equivalence, eval)
            } else {
                Ok(eval
                    .registry
                    .equivalent(eval.semantic, equivalence, left, right)?)
            }
        })
    }

    fn eval_tree_quotient1217(
        input: &Self,
        columns: Vec<usize>,
        eqs: &[kernel_types::SemanticId],
        eval: &RelEvalContext<'_>,
    ) -> Result<Option<RelationValue>, RelQueryError> {
        group1216::evaluate(input, &columns, eqs, None, None, eval)
    }

    fn eval_project(
        input: &Self,
        columns: &[usize],
        eval: &RelEvalContext<'_>,
    ) -> Result<RelationValue, RelQueryError> {
        if let kernel_schema::RelationSemantics::Set {
            column_equivalences,
        } = input.typecheck(eval.semantic, eval.registry)?.semantics
        {
            let projected = columns
                .iter()
                .map(|&col| {
                    column_equivalences
                        .get(col)
                        .copied()
                        .ok_or(RelQueryError::ColumnOutOfBounds)
                })
                .collect::<Result<Vec<_>, _>>()?;
            if let Some(result) =
                Self::eval_tree_quotient1217(input, columns.to_vec(), &projected, eval)?
            {
                return Ok(result);
            }
        }
        let input_value = input.evaluate_unchecked(eval)?;
        let input_equivalences = match &input_value {
            RelationValue::Set {
                column_equivalences,
                ..
            } => Some(column_equivalences.clone()),
            RelationValue::Bag(_) => None,
        };
        let count = input_value.rows().len();
        let width = columns.len();
        eval.work1244
            .borrow_mut()
            .reserve_cold_eager_rows1287(count, width)?;
        let budget = || RelQueryError::OccurrenceWorkBudgetExceeded1105;
        let mut rows = Vec::new();
        rows.try_reserve_exact(count).map_err(|_| budget())?;
        for source in input_value.into_rows() {
            let mut row = Vec::new();
            row.try_reserve_exact(width).map_err(|_| budget())?;
            for &column in columns {
                row.push(
                    source
                        .get(column)
                        .ok_or(RelQueryError::ColumnOutOfBounds)?
                        .clone(),
                );
            }
            rows.push(row);
        }
        let Some(equivalences) = input_equivalences else {
            return Ok(RelationValue::Bag(rows));
        };
        // This temporary column roster is separate from the final Set owner.
        // Keep its actual byte admission until the canonical quotient returns.
        let column_bytes = std::alloc::Layout::array::<kernel_types::SemanticId>(columns.len())
            .map_err(|_| RelQueryError::OccurrenceWorkBudgetExceeded1105)?
            .size();
        eval.work1244
            .borrow_mut()
            .reserve_cold_extra1307(column_bytes)?;
        let projected_equivalences = columns
            .iter()
            .map(|column| {
                equivalences
                    .get(*column)
                    .copied()
                    .ok_or(RelQueryError::ColumnOutOfBounds)
            })
            .collect::<Result<Vec<_>, _>>()?;
        if eval.work1244.borrow().native_cold_scan1265() {
            let out = cold_quotient1315(
                RelationValue::Bag(rows),
                None,
                &projected_equivalences,
                ColdQuotient1315::Distinct,
                eval,
                None,
            );
            drop(projected_equivalences);
            eval.work1244
                .borrow_mut()
                .release_cold_extra1307(column_bytes);
            return out;
        }
        let rows = distinct_rows(rows, &projected_equivalences, eval.semantic, eval.registry)?;
        Ok(RelationValue::Set {
            rows,
            column_equivalences: projected_equivalences,
        })
    }

    fn eval_join(
        left: &Self,
        right: &Self,
        left_column: usize,
        right_column: usize,
        equivalence: kernel_types::SemanticId,
        eval: &RelEvalContext<'_>,
        emit_cap: Option<usize>,
    ) -> Result<RelationValue, RelQueryError> {
        let left_value = left.evaluate_unchecked(eval)?;
        let right_value = right.evaluate_unchecked(eval)?;
        join_relation_values(
            left_value,
            right_value,
            left_column,
            right_column,
            equivalence,
            eval,
            emit_cap,
        )
    }

    fn eval_difference(
        left: &Self,
        right: &Self,
        eval: &RelEvalContext<'_>,
        emit_cap: Option<usize>,
    ) -> Result<RelationValue, RelQueryError> {
        let left_type = left.typecheck(eval.semantic, eval.registry)?;
        let column_equivalences = relation_column_equivalences(&left_type);
        if matches!(
            left_type.semantics,
            kernel_schema::RelationSemantics::Bag { .. }
        ) {
            if let Some(mut debt) = group1216::evaluate_debt1220(right, column_equivalences, eval)?
            {
                if let Some(value) = group1216::evaluate_rank_difference1230(
                    left,
                    column_equivalences,
                    &debt,
                    eval,
                    emit_cap,
                )? {
                    return Ok(value);
                }
                let left_value = left.evaluate_unchecked(eval)?;
                let rows =
                    retain_rankless_debt_rows1648(left_value.into_rows(), emit_cap, |row| {
                        debt.consume_row1246(row, column_equivalences, eval)
                    })?;
                return Ok(RelationValue::Bag(rows));
            }
        }
        let left_value = left.evaluate_unchecked(eval)?;
        let right_value = right.evaluate_unchecked(eval)?;
        if eval.work1244.borrow().native_cold_scan1265() {
            return cold_quotient1315(
                left_value,
                Some(right_value),
                column_equivalences,
                ColdQuotient1315::Difference,
                eval,
                emit_cap,
            );
        }
        difference_relation_values(
            left_value,
            right_value,
            column_equivalences,
            eval.semantic,
            eval.registry,
        )
    }

    fn eval_union(
        left: &Self,
        right: &Self,
        eval: &RelEvalContext<'_>,
    ) -> Result<RelationValue, RelQueryError> {
        let left_type = left.typecheck(eval.semantic, eval.registry)?;
        let left_value = left.evaluate_unchecked(eval)?;
        let right_value = right.evaluate_unchecked(eval)?;
        if eval.work1244.borrow().native_cold_scan1265() {
            return cold_quotient1315(
                left_value,
                Some(right_value),
                relation_column_equivalences(&left_type),
                ColdQuotient1315::Union,
                eval,
                None,
            );
        }
        union_relation_values(
            left_value,
            right_value,
            relation_column_equivalences(&left_type),
            eval.semantic,
            eval.registry,
        )
    }

    /// Reconstruct Anti's demanded support from the source, independently
    /// of the incremental occurrence graph and its retained messages.
    pub(super) fn eval_anti_support1220(
        input: &Self,
        column: usize,
        eq: kernel_types::SemanticId,
        eval: &RelEvalContext<'_>,
    ) -> Result<(RelationValue, usize), RelQueryError> {
        if let Some(value) = Self::eval_tree_quotient1217(input, vec![column], &[eq], eval)? {
            return Ok((value, 0));
        }
        match input {
            Self::Union { left, right }
                if matches!(
                    input.typecheck(eval.semantic, eval.registry)?.semantics,
                    kernel_schema::RelationSemantics::Bag { .. }
                ) =>
            {
                let (a, ac) = Self::eval_anti_support1220(left, column, eq, eval)?;
                let (b, bc) = Self::eval_anti_support1220(right, column, eq, eval)?;
                if eval.work1244.borrow().native_cold_scan1265() {
                    let mut work = eval.work1244.borrow_mut();
                    let budget = || RelQueryError::OccurrenceWorkBudgetExceeded1105;
                    let count = a
                        .rows()
                        .len()
                        .checked_add(b.rows().len())
                        .ok_or_else(budget)?;
                    work.reserve_cold_eager_rows1287(count, 1)?;
                    let mut rows = Vec::new();
                    rows.try_reserve_exact(count).map_err(|_| budget())?;
                    for (value, col) in [(a, ac), (b, bc)] {
                        for row in value.into_rows() {
                            let value = row.get(col).ok_or(RelQueryError::ColumnOutOfBounds)?;
                            let mut key = Vec::new();
                            key.try_reserve_exact(1).map_err(|_| budget())?;
                            key.push(value.clone());
                            rows.push(key);
                        }
                    }
                    drop(work);
                    return Ok((
                        cold_quotient1315(
                            RelationValue::Bag(rows),
                            None,
                            &[eq],
                            ColdQuotient1315::Distinct,
                            eval,
                            None,
                        )?,
                        0,
                    ));
                }
                let mut seen = BTreeSet::new();
                let mut rows = Vec::new();
                for (value, col) in [(a, ac), (b, bc)] {
                    for row in value.into_rows() {
                        let value = row.get(col).ok_or(RelQueryError::ColumnOutOfBounds)?;
                        if seen.insert(eval.registry.canonical_equivalence_key(
                            eval.semantic,
                            eq,
                            value,
                        )?) {
                            rows.push(vec![value.clone()]);
                        }
                    }
                }
                Ok((
                    RelationValue::Set {
                        rows,
                        column_equivalences: vec![eq],
                    },
                    0,
                ))
            }
            Self::PromoteToBag(inner) => Self::eval_anti_support1220(inner, column, eq, eval),
            Self::Project {
                input: inner,
                columns,
            } if matches!(
                inner.typecheck(eval.semantic, eval.registry)?.semantics,
                kernel_schema::RelationSemantics::Bag { .. }
            ) =>
            {
                Self::eval_anti_support1220(
                    inner,
                    *columns
                        .get(column)
                        .ok_or(RelQueryError::ColumnOutOfBounds)?,
                    eq,
                    eval,
                )
            }
            _ => Ok((input.evaluate_unchecked(eval)?, column)),
        }
    }

    fn eval_anti_join(
        left: &Self,
        right: &Self,
        left_column: usize,
        right_column: usize,
        equivalence: kernel_types::SemanticId,
        eval: &RelEvalContext<'_>,
    ) -> Result<RelationValue, RelQueryError> {
        let left_value = left.evaluate_unchecked(eval)?;
        let (right_value, right_column) =
            Self::eval_anti_support1220(right, right_column, equivalence, eval)?;
        if eval.work1244.borrow().native_cold_scan1265() {
            return cold_anti1347(
                left_value,
                &right_value,
                left_column,
                right_column,
                equivalence,
                eval,
            );
        }
        anti_join_relation_values(
            left_value,
            &right_value,
            left_column,
            right_column,
            equivalence,
            eval.semantic,
            eval.registry,
        )
    }

    fn eval_group(
        input: &Self,
        group_columns: &[usize],
        group_equivalences: &[kernel_types::SemanticId],
        aggregate: &AggregateSpec,
        eval: &RelEvalContext<'_>,
        expected: Option<usize>,
    ) -> Result<RelationValue, RelQueryError> {
        let (measure, result_equivalence) = match aggregate {
            AggregateSpec::Count { result_equivalence } => (None, *result_equivalence),
            AggregateSpec::ExactF64Sum {
                value_column,
                result_equivalence,
            } => (Some(*value_column), *result_equivalence),
        };
        if let Some(result) = group1216::evaluate(
            input,
            group_columns,
            group_equivalences,
            measure,
            Some(result_equivalence),
            eval,
        )? {
            return Ok(result);
        }
        if group_columns.is_empty() {
            if let (Self::Scan(relation), AggregateSpec::Count { result_equivalence }) =
                (input, aggregate)
            {
                let _definition = eval
                    .semantic
                    .schema
                    .relation(*relation)
                    .ok_or(RelQueryError::UnknownRelation(*relation))?;
                let count = eval.source.row_count(*relation)?;
                if eval.work1244.borrow().native_cold_scan1265() {
                    if expected.is_some_and(|n| n != 1) {
                        return Err(RelQueryError::InconsistentIncrementalDelta);
                    }
                    let mut work = eval.work1244.borrow_mut();
                    work.reserve_cold_eager_rows1287(1, 1)?;
                    work.reserve_cold_extra1307(std::mem::size_of::<kernel_types::SemanticId>())?;
                }
                let value = kernel_aggregate::ExactCount::from_u128(count as u128).finish_i64()?;
                return Ok(RelationValue::Set {
                    rows: vec![vec![Value::I64(value)]],
                    column_equivalences: vec![*result_equivalence],
                });
            }
        }
        let input_value = input.evaluate_unchecked(eval)?;
        if eval.work1244.borrow().native_cold_scan1265() {
            return cold_group1346(
                input_value,
                group_columns,
                group_equivalences,
                aggregate,
                eval,
                expected,
            );
        }
        group_relation_value(
            input_value,
            group_columns,
            group_equivalences,
            aggregate,
            eval.semantic,
            eval.registry,
        )
    }

    fn eval_distinct(
        input: &Self,
        column_equivalences: &[kernel_types::SemanticId],
        eval: &RelEvalContext<'_>,
    ) -> Result<RelationValue, RelQueryError> {
        if let Some(result) = Self::eval_tree_quotient1217(
            input,
            (0..column_equivalences.len()).collect(),
            column_equivalences,
            eval,
        )? {
            return Ok(result);
        }
        let input = input.evaluate_unchecked(eval)?;
        if eval.work1244.borrow().native_cold_scan1265() {
            return cold_quotient1315(
                input,
                None,
                column_equivalences,
                ColdQuotient1315::Distinct,
                eval,
                None,
            );
        }
        let rows = input.into_rows();
        let rows = distinct_rows(rows, column_equivalences, eval.semantic, eval.registry)?;
        Ok(RelationValue::Set {
            rows,
            column_equivalences: column_equivalences.to_vec(),
        })
    }
}

/// Native cold eager Anti semi-join retains only a checked right-side key
/// roster. Left rows remain in their exact original FIFO owner.
// A source-bound outer Row roster already exists and is already paid.
// Retain in FIFO order in that same allocation; debt owns no output row.
fn retain_rankless_debt_rows1648(
    mut rows: Vec<Row>,
    cap: Option<usize>,
    mut consumes: impl FnMut(&Row) -> Result<bool, RelQueryError>,
) -> Result<Vec<Row>, RelQueryError> {
    let mut error = None;
    let mut output = 0usize;
    rows.retain(|row| {
        if error.is_some() {
            return false;
        }
        match consumes(row) {
            Ok(true) => false,
            Ok(false) if cap.is_some_and(|cap| output >= cap) => {
                error = Some(RelQueryError::InconsistentIncrementalDelta);
                false
            }
            Ok(false) => {
                output += 1;
                true
            }
            Err(problem) => {
                error = Some(problem);
                false
            }
        }
    });
    if let Some(error) = error {
        Err(error)
    } else {
        Ok(rows)
    }
}
#[cfg(test)]
#[test]
fn cont1648_rankless_debt_uses_same_owned_fifo_roster() {
    let rows = (0..128).map(|i| vec![Value::I64(i)]).collect::<Vec<_>>();
    let address = rows.as_ptr();
    let capacity = rows.capacity();
    let result = retain_rankless_debt_rows1648(rows, Some(64), |row| {
        Ok(matches!(&row[0],Value::I64(n) if n%2==0))
    })
    .unwrap();
    assert_eq!(result.as_ptr(), address);
    assert_eq!(result.capacity(), capacity);
    assert!(
        result
            .into_iter()
            .map(|r| r[0].clone())
            .eq((0..64).map(|n| Value::I64(n * 2 + 1)))
    );
    let mut opened = 0;
    let error = retain_rankless_debt_rows1648(
        (0..20).map(|i| vec![Value::I64(i)]).collect(),
        Some(4),
        |_| {
            opened += 1;
            Ok(false)
        },
    )
    .unwrap_err();
    assert_eq!(opened, 5);
    assert_eq!(error, RelQueryError::InconsistentIncrementalDelta);
    println!(
        "CONT1648_DEBT_COMPACTION same_outer_native_owner=true exact_fifo=64 one_short_no_more_reads=true PASS"
    );
}

fn cold_anti1347(
    left: RelationValue,
    right: &RelationValue,
    left_col: usize,
    right_col: usize,
    eq: kernel_types::SemanticId,
    eval: &RelEvalContext<'_>,
) -> Result<RelationValue, RelQueryError> {
    use kernel_semantics::{CanonicalEqKey, SemanticWorkEstimate, canonical_eq_key_work_estimate};
    type Key = (CanonicalEqKey, SemanticWorkEstimate);
    let budget = || RelQueryError::OccurrenceWorkBudgetExceeded1105;
    let mut work = eval.work1244.borrow_mut();
    // Preserve the original early wrong-law error even with empty input.
    eval.registry
        .resolve_primitive_equivalence(eval.semantic, eq)?;
    let mut retained = std::alloc::Layout::array::<Key>(right.rows().len())
        .map_err(|_| budget())?
        .size();
    work.reserve_cold_extra1307(retained)?;
    let build =
        |w: &mut OccurrenceWork1105, v: &Value| -> Result<(CanonicalEqKey, usize), RelQueryError> {
            w.cold_eager_eq_key1423(eval.semantic, eval.registry, eq, v)
        };
    let mut keys = Vec::<Key>::new();
    keys.try_reserve_exact(right.rows().len())
        .map_err(|_| budget())?;
    for row in right.rows() {
        let value = row.get(right_col).ok_or(RelQueryError::ColumnOutOfBounds)?;
        let (key, bytes) = build(&mut work, value)?;
        let shape = canonical_eq_key_work_estimate(&key);
        retained = retained.checked_add(bytes).ok_or_else(budget)?;
        keys.push((key, shape));
    }
    let depth = (usize::BITS - keys.len().leading_zeros()) as usize;
    let mut probes = keys
        .len()
        .checked_mul(depth + 1)
        .and_then(|n| n.checked_mul(4))
        .and_then(|n| n.checked_add(left.rows().len().checked_mul(depth)?))
        .ok_or_else(budget)?;
    kernel_semantics::checked_canonical_sort1307(&mut keys, |a, b| {
        probes = probes.checked_sub(1).ok_or_else(budget)?;
        work.cold_compare_eq1307(&a.0, &b.0, b.1)
    })?;
    let result = filter_rows_in_place1308(left, |row| {
        let value = row.get(left_col).ok_or(RelQueryError::ColumnOutOfBounds)?;
        let (key, bytes) = build(&mut work, value)?;
        let shape = canonical_eq_key_work_estimate(&key);
        let mut lo = 0;
        let mut hi = keys.len();
        let mut found = false;
        while lo < hi {
            probes = probes.checked_sub(1).ok_or_else(budget)?;
            let mid = lo + (hi - lo) / 2;
            match work.cold_compare_eq1307(&keys[mid].0, &key, shape)? {
                std::cmp::Ordering::Less => lo = mid + 1,
                std::cmp::Ordering::Greater => hi = mid,
                std::cmp::Ordering::Equal => {
                    found = true;
                    break;
                }
            }
        }
        drop(key);
        work.release_cold_extra1307(bytes);
        Ok(!found)
    });
    drop(keys);
    work.release_cold_extra1307(retained);
    result
}

/// Independent generic eager Group: one source-shaped canonical index and
/// one live exact accumulator. Output representatives are original FIFO
/// rows, not sort representatives or an allocated secondary source array.
fn cold_group1346(
    input: RelationValue,
    columns: &[usize],
    eqs: &[kernel_types::SemanticId],
    aggregate: &AggregateSpec,
    eval: &RelEvalContext<'_>,
    expected: Option<usize>,
) -> Result<RelationValue, RelQueryError> {
    use kernel_semantics::{CanonicalEqKey, SemanticWorkEstimate, canonical_eq_key_work_estimate};
    use std::{alloc::Layout, cmp::Ordering};
    type Atom = (CanonicalEqKey, SemanticWorkEstimate);
    type Entry = (Vec<Atom>, usize);
    type Slot = (usize, Value);
    let budget = || RelQueryError::OccurrenceWorkBudgetExceeded1105;
    if columns.len() != eqs.len() {
        return Err(RelQueryError::EquivalenceArityMismatch);
    }
    let rows = input.rows();
    let n = rows.len();
    let max_groups = n.max(usize::from(columns.is_empty()));
    let output_cap = expected.unwrap_or(max_groups).min(max_groups);
    let width = columns.len().checked_add(1).ok_or_else(budget)?;
    let schema_bytes = Layout::array::<kernel_types::SemanticId>(width)
        .map_err(|_| budget())?
        .size();
    let roster_bytes = Layout::array::<Entry>(n).map_err(|_| budget())?.size();
    let atoms_bytes = Layout::array::<Atom>(columns.len())
        .map_err(|_| budget())?
        .size()
        .checked_mul(n)
        .ok_or_else(budget)?;
    let slot_bytes = Layout::array::<Slot>(output_cap)
        .map_err(|_| budget())?
        .size();
    let mut temporary = roster_bytes.checked_add(atoms_bytes).ok_or_else(budget)?;
    let mut work = eval.work1244.borrow_mut();
    work.reserve_cold_extra1307(
        temporary
            .checked_add(slot_bytes)
            .and_then(|n| n.checked_add(schema_bytes))
            .ok_or_else(budget)?,
    )?;
    let mut entries = Vec::<Entry>::new();
    entries.try_reserve_exact(n).map_err(|_| budget())?;
    let (measure, result_eq) = match *aggregate {
        AggregateSpec::Count { result_equivalence } => (None, result_equivalence),
        AggregateSpec::ExactF64Sum {
            value_column,
            result_equivalence,
        } => (Some(value_column), result_equivalence),
    };
    for (ordinal, row) in rows.iter().enumerate() {
        work.charge(1)?;
        let mut key = Vec::<Atom>::new();
        key.try_reserve_exact(columns.len()).map_err(|_| budget())?;
        for (&column, &id) in columns.iter().zip(eqs) {
            let value = row.get(column).ok_or(RelQueryError::ColumnOutOfBounds)?;
            let (atom, backing) =
                work.cold_eager_eq_key1423(eval.semantic, eval.registry, id, value)?;
            temporary = temporary.checked_add(backing).ok_or_else(budget)?;
            let shape = canonical_eq_key_work_estimate(&atom);
            key.push((atom, shape));
        }
        if let Some(column) = measure {
            let value = row.get(column).ok_or(RelQueryError::ColumnOutOfBounds)?;
            let Value::F64Bits(bits) = value else {
                return Err(RelQueryError::TypeMismatch);
            };
            if !f64::from_bits(*bits).is_finite() {
                return Err(kernel_aggregate::AggregateError::NonFiniteInput.into());
            }
        }
        entries.push((key, ordinal));
    }
    let depth = (usize::BITS - n.leading_zeros()) as usize;
    let mut probes = n
        .checked_mul(depth + 1)
        .and_then(|n| n.checked_mul(5))
        .ok_or_else(budget)?;
    let mut cmp =
        |w: &mut OccurrenceWork1105, a: &Entry, b: &Entry| -> Result<Ordering, RelQueryError> {
            probes = probes.checked_sub(1).ok_or_else(budget)?;
            for ((key, _), (other, shape)) in a.0.iter().zip(&b.0) {
                let order = w.cold_compare_eq1307(key, other, *shape)?;
                if !order.is_eq() {
                    return Ok(order);
                }
            }
            Ok(Ordering::Equal)
        };
    kernel_semantics::checked_canonical_sort1307(&mut entries, |a, b| {
        cmp(&mut work, a, b).map(|key| key.then_with(|| a.1.cmp(&b.1)))
    })?;
    let mut slots = Vec::<Slot>::new();
    slots.try_reserve_exact(output_cap).map_err(|_| budget())?;
    let mut groups = 0usize;
    if n == 0 && columns.is_empty() {
        groups = 1;
        if output_cap != 0 {
            slots.push((
                0,
                if measure.is_some() {
                    Value::F64Bits(0)
                } else {
                    Value::I64(0)
                },
            ));
        }
    }
    let mut start = 0;
    while start < n {
        let mut end = start + 1;
        while end < n && cmp(&mut work, &entries[start], &entries[end])?.is_eq() {
            end += 1;
        }
        groups += 1;
        let ordinal = entries[start].1;
        let result = if let Some(column) = measure {
            // A finite f64 is < 2^2098 in units of its least subnormal.
            // At most eight word arrays overlap in the scalar accumulator,
            // scalar shift/product, carry-capacity growth and sign replacement.
            let words = 2098usize
                .checked_add(depth)
                .ok_or_else(budget)?
                .div_ceil(64)
                .checked_add(2)
                .ok_or_else(budget)?;
            let scratch = Layout::array::<u64>(words.checked_mul(8).ok_or_else(budget)?)
                .map_err(|_| budget())?
                .size();
            work.reserve_cold_extra1307(scratch)?;
            let mut sum = kernel_aggregate::ExactF64Sum::default();
            for (_, index) in &entries[start..end] {
                let Value::F64Bits(bits) = rows[*index][column] else {
                    unreachable!("previously certified measure");
                };
                sum.add(f64::from_bits(bits))?;
            }
            let value = Value::F64Bits(sum.finish().to_bits());
            drop(sum);
            work.release_cold_extra1307(scratch);
            value
        } else {
            Value::I64(
                i64::try_from(end - start)
                    .map_err(|_| kernel_aggregate::AggregateError::CountOverflow)?,
            )
        };
        if slots.len() < output_cap {
            slots.push((ordinal, result));
        }
        start = end;
    }
    drop(entries);
    work.release_cold_extra1307(temporary);
    if expected.is_some_and(|n| n != groups) {
        return Err(RelQueryError::InconsistentIncrementalDelta);
    }
    work.sort_native_cold_fixed_index1421(&mut slots, |row| row.0)?;
    work.reserve_cold_eager_rows1287(groups, width)?;
    let mut out = Vec::new();
    out.try_reserve_exact(groups).map_err(|_| budget())?;
    for (source, result) in slots {
        let mut row = Vec::new();
        row.try_reserve_exact(width).map_err(|_| budget())?;
        for &column in columns {
            row.push(rows[source][column].clone());
        }
        row.push(result);
        out.push(row);
    }
    work.release_cold_extra1307(slot_bytes);
    let mut column_equivalences = Vec::new();
    column_equivalences
        .try_reserve_exact(width)
        .map_err(|_| budget())?;
    column_equivalences.extend_from_slice(eqs);
    column_equivalences.push(result_eq);
    Ok(RelationValue::Set {
        rows: out,
        column_equivalences,
    })
}

fn cold_equal1328(
    work: &mut OccurrenceWork1105,
    left: &Value,
    right: &Value,
    id: kernel_types::SemanticId,
    eval: &RelEvalContext<'_>,
) -> Result<bool, RelQueryError> {
    let primitive = eval
        .registry
        .resolve_primitive_equivalence(eval.semantic, id)?;
    if let Some(primitive) = primitive {
        if let (Value::Text(a), Value::Text(b)) = (left, right) {
            if let Some(result) =
                primitive.compare_borrowed_text1288(a, b, |n| work.charge_predicate_text1328(n))?
            {
                return Ok(result);
            }
        }
        // Remaining recognized primitive domains use direct scalar compare.
        return Ok(primitive.equivalent(left, right)?);
    }
    let key = |work: &mut OccurrenceWork1105, value: &Value| {
        work.cold_eager_eq_key1423(eval.semantic, eval.registry, id, value)
    };
    let (a, a_bytes) = key(work, left)?;
    let (b, b_bytes) = key(work, right)?;
    let result = work
        .cold_compare_eq1307(&a, &b, kernel_semantics::canonical_eq_key_work_estimate(&b))?
        .is_eq();
    drop((a, b));
    work.release_cold_extra1307(a_bytes + b_bytes);
    Ok(result)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ColdQuotient1315 {
    Union,
    Difference,
    Distinct,
}

/// Exact cold FIFO operators without unaccounted hash/tree nodes or a second
/// copy of any input row. An admission-sized sortable roster carries ordinals
/// only; the original row arrays retain authority over representatives.
fn cold_quotient1315(
    left: RelationValue,
    right: Option<RelationValue>,
    eqs: &[kernel_types::SemanticId],
    op: ColdQuotient1315,
    eval: &RelEvalContext<'_>,
    emit_cap: Option<usize>,
) -> Result<RelationValue, RelQueryError> {
    use kernel_semantics::{CanonicalEqKey, SemanticWorkEstimate, canonical_eq_key_work_estimate};
    use std::{alloc::Layout, cmp::Ordering};
    type Atom = (CanonicalEqKey, SemanticWorkEstimate);
    type Entry = (Vec<Atom>, usize);
    let budget = || RelQueryError::OccurrenceWorkBudgetExceeded1105;
    let is_bag = matches!(left, RelationValue::Bag(_));
    if op != ColdQuotient1315::Distinct
        && !right
            .as_ref()
            .is_some_and(|v| matches!(v, RelationValue::Bag(_)) == is_bag)
    {
        return Err(RelQueryError::TypeMismatch);
    }
    for value in std::iter::once(&left).chain(right.iter()) {
        if let RelationValue::Set {
            column_equivalences,
            ..
        } = value
        {
            if op != ColdQuotient1315::Distinct && column_equivalences != eqs {
                return Err(RelQueryError::TypeMismatch);
            }
        }
    }
    let left_n = left.rows().len();
    let right_n = right.as_ref().map_or(0, |v| v.rows().len());
    let total = left_n.checked_add(right_n).ok_or_else(budget)?;
    let mut work = eval.work1244.borrow_mut();
    let make_union =
        |count: usize, work: &mut OccurrenceWork1105| -> Result<Vec<Row>, RelQueryError> {
            work.reserve_cold_extra1307(Layout::array::<Row>(count).map_err(|_| budget())?.size())?;
            let mut out = Vec::new();
            out.try_reserve_exact(count).map_err(|_| budget())?;
            Ok(out)
        };
    if is_bag && op == ColdQuotient1315::Union {
        let mut out = make_union(total, &mut work)?;
        out.extend(left.into_rows());
        out.extend(right.unwrap().into_rows());
        return Ok(RelationValue::Bag(out));
    }
    let marks_bytes = Layout::array::<u8>(total).map_err(|_| budget())?.size();
    let record_bytes = Layout::array::<Entry>(total).map_err(|_| budget())?.size();
    let atoms_bytes = Layout::array::<Atom>(eqs.len())
        .map_err(|_| budget())?
        .size();
    let metadata_bytes = Layout::array::<kernel_types::SemanticId>(eqs.len())
        .map_err(|_| budget())?
        .size();
    let mut temporary = marks_bytes
        .checked_add(record_bytes)
        .and_then(|n| n.checked_add(atoms_bytes.checked_mul(total)?))
        .ok_or_else(budget)?;
    work.reserve_cold_extra1307(temporary.checked_add(metadata_bytes).ok_or_else(budget)?)?;
    let mut marks = Vec::new();
    marks.try_reserve_exact(total).map_err(|_| budget())?;
    marks.resize(total, 0u8);
    let mut records = Vec::<Entry>::new();
    records.try_reserve_exact(total).map_err(|_| budget())?;
    // Difference normalizes the right first, retaining the old error order.
    let mut values = [(0, Some(&left)), (left_n, right.as_ref())];
    if op == ColdQuotient1315::Difference {
        values.swap(0, 1);
    }
    for (offset, value) in values {
        let Some(value) = value else { continue };
        for (i, row) in value.rows().iter().enumerate() {
            if row.len() != eqs.len() {
                return Err(RelQueryError::EquivalenceArityMismatch);
            }
            let mut key = Vec::<Atom>::new();
            key.try_reserve_exact(eqs.len()).map_err(|_| budget())?;
            for (value, &id) in row.iter().zip(eqs) {
                let (atom, backing) =
                    work.cold_eager_eq_key1423(eval.semantic, eval.registry, id, value)?;
                temporary = temporary.checked_add(backing).ok_or_else(budget)?;
                let shape = canonical_eq_key_work_estimate(&atom);
                key.push((atom, shape));
            }
            records.push((key, offset + i));
        }
    }
    let height = (usize::BITS - total.leading_zeros()) as usize;
    let mut probes = total
        .checked_mul(height + 1)
        .and_then(|n| n.checked_mul(5))
        .ok_or_else(budget)?;
    let mut cmp = |a: &Entry, b: &Entry| -> Result<Ordering, RelQueryError> {
        probes = probes.checked_sub(1).ok_or_else(budget)?;
        for ((key, _), (other, shape)) in a.0.iter().zip(&b.0) {
            let order = work.cold_compare_eq1307(key, other, *shape)?;
            if !order.is_eq() {
                return Ok(order);
            }
        }
        Ok(Ordering::Equal)
    };
    kernel_semantics::checked_canonical_sort1307(&mut records, |a, b| {
        cmp(a, b).map(|ord| ord.then_with(|| a.1.cmp(&b.1)))
    })?;
    let mut start = 0;
    while start < records.len() {
        let mut end = start + 1;
        while end < records.len() && cmp(&records[start], &records[end])?.is_eq() {
            end += 1;
        }
        if op == ColdQuotient1315::Difference {
            let range = &records[start..end];
            let left_count = range.partition_point(|entry| entry.1 < left_n);
            let block_count = range.len() - left_count;
            let skip = if is_bag {
                block_count.min(left_count)
            } else if block_count > 0 {
                left_count
            } else {
                0
            };
            for entry in &range[skip..left_count] {
                marks[entry.1] = 1;
            }
        } else {
            marks[records[start].1] = 1;
        }
        start = end;
    }
    drop(cmp);
    drop(records);
    work.release_cold_extra1307(temporary - marks_bytes);
    let count = marks.iter().map(|&bit| usize::from(bit)).sum();
    if emit_cap.is_some_and(|want| want != count) {
        return Err(RelQueryError::InconsistentIncrementalDelta);
    }
    let mut left_rows = left.into_rows();
    let rows = if op == ColdQuotient1315::Union {
        let mut out = make_union(count, &mut work)?;
        for (i, row) in left_rows
            .into_iter()
            .chain(right.unwrap().into_rows())
            .enumerate()
        {
            if marks[i] != 0 {
                out.push(row);
            }
        }
        out
    } else {
        let mut i = 0;
        left_rows.retain(|_| {
            let keep = marks[i] != 0;
            i += 1;
            keep
        });
        left_rows
    };
    drop(marks);
    work.release_cold_extra1307(marks_bytes);
    if op == ColdQuotient1315::Difference && is_bag {
        work.release_cold_extra1307(metadata_bytes);
        Ok(RelationValue::Bag(rows))
    } else {
        Ok(RelationValue::Set {
            rows,
            column_equivalences: eqs.to_vec(),
        })
    }
}

fn join_relation_values(
    left_value: RelationValue,
    right_value: RelationValue,
    left_column: usize,
    right_column: usize,
    equivalence: kernel_types::SemanticId,
    eval: &RelEvalContext<'_>,
    emit_cap: Option<usize>,
) -> Result<RelationValue, RelQueryError> {
    use kernel_semantics::{CanonicalEqKey, SemanticWorkEstimate, canonical_eq_key_work_estimate};
    use std::{alloc::Layout, ops::Range};
    let budget = || RelQueryError::OccurrenceWorkBudgetExceeded1105;
    let (left, right) = (left_value.rows(), right_value.rows());
    let mut work = eval.work1244.borrow_mut();
    let scoped = work.native_cold_scan1265();
    let scalars = match (&left_value, &right_value) {
        (
            RelationValue::Set {
                column_equivalences: left,
                ..
            },
            RelationValue::Set {
                column_equivalences: right,
                ..
            },
        ) => left.len().checked_add(right.len()).ok_or_else(budget)?,
        _ => 0,
    };
    let schema_bytes = Layout::array::<kernel_types::SemanticId>(scalars)
        .map_err(|_| budget())?
        .size();
    let index_bytes = Layout::array::<(CanonicalEqKey, usize, SemanticWorkEstimate)>(right.len())
        .map_err(|_| budget())?
        .size();
    let spans_bytes = Layout::array::<Range<usize>>(left.len())
        .map_err(|_| budget())?
        .size();
    work.reserve_cold_extra1307(
        index_bytes
            .checked_add(spans_bytes)
            .and_then(|n| n.checked_add(schema_bytes))
            .ok_or_else(budget)?,
    )?;
    eval.registry
        .resolve_primitive_equivalence(eval.semantic, equivalence)?;
    let key = |work: &mut OccurrenceWork1105, value: &Value| {
        work.cold_eager_eq_key1423(eval.semantic, eval.registry, equivalence, value)
    };
    let mut index = Vec::new();
    index.try_reserve_exact(right.len()).map_err(|_| budget())?;
    let mut retained_key_bytes = 0usize;
    for (ordinal, row) in right.iter().enumerate() {
        let (k, bytes) = key(
            &mut work,
            row.get(right_column)
                .ok_or(RelQueryError::ColumnOutOfBounds)?,
        )?;
        retained_key_bytes = retained_key_bytes.checked_add(bytes).ok_or_else(budget)?;
        let shape = if scoped {
            canonical_eq_key_work_estimate(&k)
        } else {
            SemanticWorkEstimate::default()
        };
        index.push((k, ordinal, shape));
    }
    let height = (usize::BITS - right.len().leading_zeros()) as usize;
    let mut probes = right
        .len()
        .checked_mul(height + 1)
        .and_then(|n| n.checked_mul(4))
        .and_then(|n| {
            left.len()
                .checked_mul(height)
                .and_then(|m| m.checked_mul(2))
                .and_then(|m| n.checked_add(m))
        })
        .ok_or_else(budget)?;
    kernel_semantics::checked_canonical_sort1307(&mut index, |(a, i, _), (b, j, shape)| {
        probes = probes.checked_sub(1).ok_or_else(budget)?;
        work.cold_compare_eq1307(a, b, *shape)
            .map(|order| order.then_with(|| i.cmp(j)))
    })?;
    fn bound1307(
        index: &[(CanonicalEqKey, usize, SemanticWorkEstimate)],
        key: &CanonicalEqKey,
        shape: SemanticWorkEstimate,
        upper: bool,
        work: &mut OccurrenceWork1105,
        probes: &mut usize,
    ) -> Result<usize, RelQueryError> {
        let (mut lo, mut hi) = (0, index.len());
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            *probes = probes
                .checked_sub(1)
                .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
            let order = work.cold_compare_eq1307(&index[mid].0, key, shape)?;
            if order.is_lt() || (upper && order.is_eq()) {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        Ok(lo)
    }
    let mut spans = Vec::new();
    spans.try_reserve_exact(left.len()).map_err(|_| budget())?;
    let mut count = 0usize;
    let width = left
        .first()
        .map_or(0, Vec::len)
        .checked_add(right.first().map_or(0, Vec::len))
        .ok_or_else(budget)?;
    for row in left {
        let (k, bytes) = key(
            &mut work,
            row.get(left_column)
                .ok_or(RelQueryError::ColumnOutOfBounds)?,
        )?;
        let shape = if scoped {
            canonical_eq_key_work_estimate(&k)
        } else {
            SemanticWorkEstimate::default()
        };
        let lo = bound1307(&index, &k, shape, false, &mut work, &mut probes)?;
        let hi = bound1307(&index, &k, shape, true, &mut work, &mut probes)?;
        drop(k);
        work.release_cold_extra1307(bytes);
        count = count.checked_add(hi - lo).ok_or_else(budget)?;
        if emit_cap.is_some_and(|cap| count > cap) {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        spans.push(lo..hi);
    }
    if emit_cap.is_some_and(|cap| count != cap) {
        return Err(RelQueryError::InconsistentIncrementalDelta);
    }
    work.reserve_cold_eager_rows1287(count, width)?;
    let mut out = Vec::new();
    out.try_reserve_exact(count).map_err(|_| budget())?;
    for (row, range) in left.iter().zip(spans.iter()) {
        for (_, ordinal, _) in &index[range.clone()] {
            let right = &right[*ordinal];
            if row.len().checked_add(right.len()) != Some(width) {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            let mut joined = Vec::new();
            joined.try_reserve_exact(width).map_err(|_| budget())?;
            joined.extend_from_slice(row);
            joined.extend_from_slice(right);
            out.push(joined);
        }
    }
    drop(index);
    drop(spans);
    work.release_cold_extra1307(index_bytes + spans_bytes + retained_key_bytes);
    Ok(match (left_value, right_value) {
        (
            RelationValue::Set {
                column_equivalences: left,
                ..
            },
            RelationValue::Set {
                column_equivalences: right,
                ..
            },
        ) => {
            let mut columns = Vec::new();
            columns.try_reserve_exact(scalars).map_err(|_| budget())?;
            columns.extend(left);
            columns.extend(right);
            RelationValue::Set {
                rows: out,
                column_equivalences: columns,
            }
        }
        _ => RelationValue::Bag(out),
    })
}

fn top_k_relation_value(
    input_value: RelationValue,
    column: usize,
    ordering: &kernel_semantics::CompiledOrdering,
    direction: OrderDirection,
    k: usize,
    eval: &RelEvalContext<'_>,
    emit_cap: Option<usize>,
) -> Result<RelationValue, RelQueryError> {
    let (mut rows, set_equivalences) = match input_value {
        RelationValue::Set {
            rows,
            column_equivalences,
        } => (rows, Some(column_equivalences)),
        RelationValue::Bag(rows) => (rows, None),
    };
    if k == 0 || rows.is_empty() {
        rows.clear();
    } else if k <= rows.len() / 8 {
        let scoped = eval.work1244.borrow().native_cold_scan1265();
        if scoped {
            let width = rows.first().map_or(0, Row::len);
            rows = cold_small_topk_rows1427(
                eval,
                ColdTopKInput1427::Owned(rows),
                width,
                column,
                ordering,
                direction,
                k,
                emit_cap,
            )?;
        } else {
            let mut selected = crate::snapshot_topk::SnapshotTopK::new(
                k,
                matches!(direction, OrderDirection::Descending),
            );
            for (ordinal, row) in rows.into_iter().enumerate() {
                let value = row.get(column).ok_or(RelQueryError::ColumnOutOfBounds)?;
                let key = ordering.canonical_key(value)?;
                selected.push_with(key, ordinal, |_| row);
            }
            rows = selected.finish();
        }
    } else {
        use kernel_semantics::{CanonicalOrderKey, SemanticWorkEstimate};
        use std::alloc::Layout;
        let budget = || RelQueryError::OccurrenceWorkBudgetExceeded1105;
        let mut work = eval.work1244.borrow_mut();
        let scoped = work.native_cold_scan1265();
        let n = rows.len();
        let roster = Layout::array::<(CanonicalOrderKey, SemanticWorkEstimate, usize, Row)>(n)
            .map_err(|_| budget())?
            .size();
        work.reserve_cold_extra1307(roster)?;
        let mut keyed = Vec::new();
        keyed.try_reserve_exact(n).map_err(|_| budget())?;
        let mut kept_key_bytes = 0usize;
        for (ordinal, row) in rows.into_iter().enumerate() {
            let value = row.get(column).ok_or(RelQueryError::ColumnOutOfBounds)?;
            let shape = if scoped {
                kernel_semantics::semantic_value_work_estimate(value)
            } else {
                SemanticWorkEstimate::default()
            };
            let (key, backing) = if scoped {
                work.cold_eager_order_key1429(
                    eval.semantic,
                    eval.registry,
                    ordering.ordering(),
                    value,
                )?
            } else {
                (ordering.canonical_key(value)?, 0)
            };
            kept_key_bytes = kept_key_bytes.checked_add(backing).ok_or_else(budget)?;
            keyed.push((key, shape, ordinal, row));
        }
        let height = (usize::BITS - n.leading_zeros()) as usize;
        let mut probes = n
            .checked_mul(height + 1)
            .and_then(|n| n.checked_mul(4))
            .ok_or_else(budget)?;
        kernel_semantics::checked_canonical_sort1307(
            &mut keyed,
            |(left, _, i, _), (right, shape, j, _)| {
                probes = probes.checked_sub(1).ok_or_else(budget)?;
                let order = work.cold_compare_order1310(left, right, *shape)?;
                let order = if matches!(direction, OrderDirection::Descending) {
                    order.reverse()
                } else {
                    order
                };
                Ok::<_, RelQueryError>(order.then_with(|| i.cmp(j)))
            },
        )?;
        let mut count = k.min(keyed.len());
        while count < keyed.len()
            && work
                .cold_compare_order1310(&keyed[count].0, &keyed[k - 1].0, keyed[k - 1].1)?
                .is_eq()
        {
            count += 1;
        }
        if emit_cap.is_some_and(|cap| count != cap) {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        work.reserve_cold_eager_rows1287(count, 0)?;
        rows = Vec::new();
        rows.try_reserve_exact(count).map_err(|_| budget())?;
        for (_, _, _, row) in keyed.into_iter().take(count) {
            rows.push(row);
        }
        work.release_cold_extra1307(roster + kept_key_bytes);
    }
    if emit_cap.is_some_and(|cap| rows.len() != cap) {
        return Err(RelQueryError::InconsistentIncrementalDelta);
    }
    Ok(match set_equivalences {
        Some(column_equivalences) => RelationValue::Set {
            rows,
            column_equivalences,
        },
        None => RelationValue::Bag(rows),
    })
}

enum ColdTopKInput1427<'a> {
    Pinned(&'a dyn crate::RelationReadSource, kernel_types::SemanticId),
    Owned(Vec<Row>),
}
impl ColdTopKInput1427<'_> {
    fn extent(&self) -> Result<usize, RelQueryError> {
        match self {
            Self::Pinned(source, id) => source.row_count(*id),
            Self::Owned(rows) => Ok(rows.len()),
        }
    }
    fn visit(
        &self,
        visitor: &mut dyn FnMut(&[Value]) -> Result<(), RelQueryError>,
    ) -> Result<(), RelQueryError> {
        match self {
            Self::Pinned(source, id) => source.visit_rows(*id, visitor),
            Self::Owned(rows) => rows.iter().try_for_each(|row| visitor(row)),
        }
    }
}

/// Native cold small TopK uses a checked heap of at most k canonical owners
/// and source-sized ordinal ties. It never keeps cloned loser rows.
fn cold_small_topk1316(
    eval: &RelEvalContext<'_>,
    relation: kernel_types::SemanticId,
    width: usize,
    column: usize,
    ordering: &kernel_semantics::CompiledOrdering,
    direction: OrderDirection,
    k: usize,
    expected: Option<usize>,
) -> Result<Vec<Row>, RelQueryError> {
    cold_small_topk_rows1427(
        eval,
        ColdTopKInput1427::Pinned(eval.source, relation),
        width,
        column,
        ordering,
        direction,
        k,
        expected,
    )
}

fn cold_small_topk_rows1427(
    eval: &RelEvalContext<'_>,
    input: ColdTopKInput1427<'_>,
    width: usize,
    column: usize,
    ordering: &kernel_semantics::CompiledOrdering,
    direction: OrderDirection,
    k: usize,
    expected: Option<usize>,
) -> Result<Vec<Row>, RelQueryError> {
    use kernel_semantics::{CanonicalOrderKey, SemanticWorkEstimate};
    use std::{alloc::Layout, cmp::Ordering};
    type Entry = (CanonicalOrderKey, SemanticWorkEstimate, usize, usize);
    let extent = input.extent()?;
    let borrowed = matches!(&input, ColdTopKInput1427::Pinned(..));
    let bad = || RelQueryError::InconsistentIncrementalDelta;
    let budget = || RelQueryError::OccurrenceWorkBudgetExceeded1105;
    let mut work = eval.work1244.borrow_mut();
    let mut seen = 0usize;
    let mut first_error = None;
    if k == 0 {
        input.visit(&mut |row| {
            if row.len() != width || seen >= extent {
                first_error = Some(bad());
            } else {
                seen += 1;
            }
            Ok(())
        })?;
        if seen != extent || first_error.is_some() || expected.is_some_and(|x| x != 0) {
            return Err(bad());
        }
        return Ok(Vec::new());
    }
    let heap_cap = k.min(extent);
    let size = |n: usize, elt: usize| n.checked_mul(elt).ok_or_else(budget);
    let ties_bytes = Layout::array::<usize>(extent).map_err(|_| budget())?.size();
    let heap_bytes = Layout::array::<Entry>(heap_cap)
        .map_err(|_| budget())?
        .size();
    let indices_bytes = size(extent, std::mem::size_of::<(usize, usize)>())?;
    let roster_bytes = ties_bytes
        .checked_add(heap_bytes)
        .and_then(|n| n.checked_add(indices_bytes))
        .ok_or_else(budget)?;
    work.reserve_cold_extra1307(roster_bytes)?;
    let mut heap = Vec::<Entry>::new();
    heap.try_reserve_exact(heap_cap).map_err(|_| budget())?;
    let mut ties = Vec::<usize>::new();
    ties.try_reserve_exact(extent).map_err(|_| budget())?;
    let mut backing_live = 0usize;
    let depth = (usize::BITS - heap_cap.leading_zeros()) as usize;
    let mut probes = extent
        .checked_mul(depth + 1)
        .and_then(|n| n.checked_mul(8))
        .ok_or_else(budget)?;
    let mut cmp =
        |w: &mut OccurrenceWork1105, a: &Entry, b: &Entry| -> Result<Ordering, RelQueryError> {
            probes = probes.checked_sub(1).ok_or_else(budget)?;
            let ord = w.cold_compare_order1310(&a.0, &b.0, b.1)?;
            Ok(if direction == OrderDirection::Descending {
                ord.reverse()
            } else {
                ord
            })
        };
    input.visit(&mut |row| {
        if first_error.is_some() {
            return Ok(());
        }
        let step = (|| {
            if row.len() != width || seen >= extent {
                return Err(bad());
            }
            let ordinal = seen;
            seen += 1;
            work.charge(1)?;
            let value = row.get(column).ok_or(RelQueryError::ColumnOutOfBounds)?;
            let (key, backing) = work.cold_eager_order_key1429(
                eval.semantic,
                eval.registry,
                ordering.ordering(),
                value,
            )?;
            backing_live = backing_live.checked_add(backing).ok_or_else(budget)?;
            let entry = (
                key,
                kernel_semantics::semantic_value_work_estimate(value),
                ordinal,
                backing,
            );
            if heap.len() < heap_cap {
                heap.push(entry);
                let mut i = heap.len() - 1;
                while i != 0 {
                    let parent = (i - 1) / 2;
                    if cmp(&mut work, &heap[parent], &heap[i])? != Ordering::Less {
                        break;
                    }
                    heap.swap(i, parent);
                    i = parent;
                }
            } else {
                match cmp(&mut work, &entry, &heap[0])? {
                    Ordering::Less => {
                        let evicted = std::mem::replace(&mut heap[0], entry);
                        let mut i = 0;
                        loop {
                            let child = 2 * i + 1;
                            if child >= heap.len() {
                                break;
                            }
                            let child = if child + 1 < heap.len()
                                && cmp(&mut work, &heap[child], &heap[child + 1])?.is_lt()
                            {
                                child + 1
                            } else {
                                child
                            };
                            if !cmp(&mut work, &heap[i], &heap[child])?.is_lt() {
                                break;
                            }
                            heap.swap(i, child);
                            i = child;
                        }
                        if cmp(&mut work, &evicted, &heap[0])?.is_eq() {
                            ties.push(evicted.2);
                        } else {
                            ties.clear();
                        }
                        let bytes = evicted.3;
                        drop(evicted);
                        backing_live -= bytes;
                        work.release_cold_extra1307(bytes);
                    }
                    side => {
                        if side.is_eq() {
                            ties.push(ordinal);
                        }
                        drop(entry);
                        backing_live -= backing;
                        work.release_cold_extra1307(backing);
                    }
                }
            }
            Ok(())
        })();
        if let Err(e) = step {
            first_error = Some(e);
        }
        Ok(())
    })?;
    if let Some(error) = first_error {
        return Err(error);
    }
    if seen != extent {
        return Err(bad());
    }
    let count = heap.len().checked_add(ties.len()).ok_or_else(budget)?;
    if expected.is_some_and(|n| n != count) {
        return Err(bad());
    }
    kernel_semantics::checked_canonical_sort1307(&mut heap, |a, b| {
        cmp(&mut work, a, b).map(|o| o.then_with(|| a.2.cmp(&b.2)))
    })?;
    let mut ordinals = Vec::new();
    ordinals.try_reserve_exact(extent).map_err(|_| budget())?;
    if let Some(boundary) = heap.last() {
        let mut i = 0usize;
        while i < heap.len() && !cmp(&mut work, &heap[i], boundary)?.is_eq() {
            ordinals.push((heap[i].2, i));
            i += 1;
        }
        let fixed = i;
        ties.extend(heap[i..].iter().map(|e| e.2));
        work.sort_native_cold_fixed_index1421(&mut ties, |e| *e)?;
        ordinals.extend(
            ties.into_iter()
                .enumerate()
                .map(|(i, ordinal)| (ordinal, fixed + i)),
        );
    }
    drop(heap);
    work.release_cold_extra1307(heap_bytes + ties_bytes + backing_live);
    if ordinals.len() != count {
        return Err(bad());
    }
    work.sort_native_cold_fixed_index1421(&mut ordinals, |e| e.0)?;
    // Owned eager rows already paid their existing Cell allocation, so move
    // selected backing rather than making a shallow clone of the input rows.
    work.reserve_cold_eager_rows1287(count, if borrowed { width } else { 0 })?;
    let tagged_bytes = size(count, std::mem::size_of::<(usize, Row)>())?;
    work.reserve_cold_extra1307(tagged_bytes)?;
    let mut acquired = Vec::new();
    acquired.try_reserve_exact(count).map_err(|_| budget())?;
    match input {
        ColdTopKInput1427::Owned(rows) => {
            for (ordinal, row) in rows.into_iter().enumerate() {
                if let Some(&(ord, dest)) = ordinals.get(acquired.len())
                    && ord == ordinal
                {
                    acquired.push((dest, row));
                }
            }
        }
        ColdTopKInput1427::Pinned(source, relation) => {
            let mut ordinal = 0usize;
            source.visit_rows(relation, &mut |row| {
                if row.len() != width || ordinal >= extent {
                    return Err(bad());
                }
                work.charge(1)?;
                if let Some(&(ord, dest)) = ordinals.get(acquired.len())
                    && ord == ordinal
                {
                    let mut owned = Vec::new();
                    owned.try_reserve_exact(width).map_err(|_| budget())?;
                    owned.extend_from_slice(row);
                    acquired.push((dest, owned));
                }
                ordinal += 1;
                Ok(())
            })?;
            if ordinal != extent {
                return Err(bad());
            }
        }
    }
    if acquired.len() != count {
        return Err(bad());
    }
    drop(ordinals);
    work.release_cold_extra1307(indices_bytes);
    work.sort_native_cold_fixed_index1421(&mut acquired, |e| e.0)?;
    let mut rows = Vec::new();
    rows.try_reserve_exact(count).map_err(|_| budget())?;
    rows.extend(acquired.into_iter().map(|e| e.1));
    work.release_cold_extra1307(tagged_bytes);
    Ok(rows)
}

fn snapshot_top_k_scan1081(
    source: &dyn crate::RelationReadSource,
    relation: kernel_types::SemanticId,
    column: usize,
    ordering: &kernel_semantics::CompiledOrdering,
    direction: OrderDirection,
    k: usize,
) -> Result<Vec<Row>, RelQueryError> {
    if k == 0 {
        source.visit_rows(relation, &mut |_| Ok(()))?;
        return Ok(Vec::new());
    }
    let mut selected =
        crate::snapshot_topk::SnapshotTopK::new(k, matches!(direction, OrderDirection::Descending));
    let mut ordinal = 0;
    let mut first_key_error = None;
    source.visit_rows(relation, &mut |row| {
        // The former Scan completes before evaluating any ordering key. A
        // later source failure must still take precedence over an earlier
        // invalid key, including keys outside the eventual TopK.
        if first_key_error.is_some() {
            return Ok(());
        }
        let key = match row
            .get(column)
            .ok_or(RelQueryError::ColumnOutOfBounds)
            .and_then(|value| ordering.canonical_key(value).map_err(RelQueryError::from))
        {
            Ok(key) => key,
            Err(error) => {
                first_key_error = Some(error);
                return Ok(());
            }
        };
        selected.push_with(key, ordinal, |recycled: Option<Row>| {
            if let Some(mut owned) = recycled {
                if owned.len() == row.len() {
                    owned.clone_from_slice(row);
                } else {
                    owned.clear();
                    owned.extend_from_slice(row);
                }
                owned
            } else {
                row.to_vec()
            }
        });
        ordinal += 1;
        Ok(())
    })?;
    if let Some(error) = first_key_error {
        return Err(error);
    }
    Ok(selected.finish())
}

#[cfg(test)]
mod snapshot_topk_source_tests1081 {
    use super::*;
    use kernel_schema::{
        RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext, SemanticEnvironment,
        TypeExpr,
    };
    use kernel_semantics::{EquivalenceModule, OrderingModule, SemanticRegistry};
    use kernel_types::{SchemaRevisionId, SemanticEnvId, SemanticId};
    use std::cell::Cell;

    struct Source {
        rows: Vec<Row>,
        visited: Cell<usize>,
        late_failure: bool,
    }

    impl crate::RelationReadSource for Source {
        fn visit_rows(
            &self,
            _: SemanticId,
            visitor: &mut dyn FnMut(&[Value]) -> Result<(), RelQueryError>,
        ) -> Result<(), RelQueryError> {
            for row in &self.rows {
                self.visited.set(self.visited.get() + 1);
                visitor(row)?;
            }
            if self.late_failure {
                Err(RelQueryError::InvalidRevisionTransition)
            } else {
                Ok(())
            }
        }
        fn row_count(&self, _: SemanticId) -> Result<usize, RelQueryError> {
            Ok(self.rows.len())
        }
    }

    #[test]
    fn direct_scan_validates_discarded_keys_preserves_visit_failure_and_zero_limit() {
        let relation = SemanticId::new(108101);
        let equality = SemanticId::new(108102);
        let ordering = SemanticId::new(108103);
        let mut registry = SemanticRegistry::default();
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1081));
        environment.pin_module(
            equality,
            registry.install_equivalence(EquivalenceModule::I64Exact),
        );
        environment.pin_module(
            ordering,
            registry.install_ordering(OrderingModule::I64Ascending),
        );
        let mut schema = Schema::new(SchemaRevisionId::new(1081));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![
                    TypeExpr::Scalar(ScalarType::I64),
                    TypeExpr::Scalar(ScalarType::I64),
                ],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![equality, equality],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let query = |k| RelExpr::TopKWithTies {
            input: Box::new(RelExpr::Scan(relation)),
            column: 0,
            ordering,
            direction: OrderDirection::Ascending,
            k,
        };
        let mut source = Source {
            rows: (0..128)
                .map(|i| vec![Value::I64(i % 8), Value::I64(i)])
                .collect(),
            visited: Cell::new(0),
            late_failure: false,
        };
        let expected = source
            .rows
            .iter()
            .filter(|row| row[0] == Value::I64(0))
            .cloned()
            .collect::<Vec<_>>();
        assert_eq!(
            query(3)
                .evaluate(&source, &context, &registry)
                .unwrap()
                .rows(),
            expected
        );
        assert_eq!(source.visited.get(), 128);
        source.rows[127].clear();
        assert_eq!(
            query(3).evaluate(&source, &context, &registry),
            Err(RelQueryError::ColumnOutOfBounds)
        );
        assert!(
            query(0)
                .evaluate(&source, &context, &registry)
                .unwrap()
                .rows()
                .is_empty()
        );
        source.late_failure = true;
        assert_eq!(
            query(3).evaluate(&source, &context, &registry),
            Err(RelQueryError::InvalidRevisionTransition)
        );
        assert_eq!(
            query(0).evaluate(&source, &context, &registry),
            Err(RelQueryError::InvalidRevisionTransition)
        );
    }

    #[test]
    fn fused_range_scan1082_preserves_order_multiplicity_and_source_error_priority() {
        let relation = SemanticId::new(108201);
        let equality = SemanticId::new(108202);
        let ordering = SemanticId::new(108203);
        let mut registry = SemanticRegistry::default();
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1082));
        environment.pin_module(
            equality,
            registry.install_equivalence(EquivalenceModule::I64Exact),
        );
        environment.pin_module(
            ordering,
            registry.install_ordering(OrderingModule::I64Ascending),
        );
        let mut schema = Schema::new(SchemaRevisionId::new(1082));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![
                    TypeExpr::Scalar(ScalarType::I64),
                    TypeExpr::Scalar(ScalarType::I64),
                ],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![equality, equality],
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let filter = |input, value, comparison| RelExpr::FilterOrderConst {
            input: Box::new(input),
            column: 0,
            value,
            ordering,
            comparison,
        };
        let q = filter(
            filter(
                RelExpr::Scan(relation),
                Value::I64(1),
                OrderComparison::GreaterOrEqual,
            ),
            Value::I64(4),
            OrderComparison::Less,
        );
        let mut source = Source {
            rows: [5, 3, 1, 0, 3, 4, 2, 3]
                .into_iter()
                .enumerate()
                .map(|(i, v)| vec![Value::I64(v), Value::I64(i as i64)])
                .collect(),
            visited: Cell::new(0),
            late_failure: false,
        };
        source.rows.push(source.rows[1].clone());
        let expected = source
            .rows
            .iter()
            .filter(|row| matches!(row[0], Value::I64(v) if (1..4).contains(&v)))
            .cloned()
            .collect::<Vec<_>>();
        assert_eq!(
            q.evaluate(&source, &context, &registry).unwrap(),
            RelationValue::Bag(expected.clone())
        );
        assert_eq!(source.visited.get(), source.rows.len());
        let compiled = registry.compile_ordering(&context, ordering).unwrap();
        let valid = Value::I64(1);
        let invalid = Value::Bool(false);
        let inner = (&valid, OrderComparison::GreaterOrEqual);
        let outer = Some((&invalid, OrderComparison::Less));
        assert!(matches!(
            filter_range_scan1082(&source, relation, 0, &compiled, inner, outer),
            Err(RelQueryError::Semantic(_))
        ));
        source.rows.push(Vec::new());
        assert_eq!(
            filter_range_scan1082(&source, relation, 0, &compiled, inner, outer),
            Err(RelQueryError::ColumnOutOfBounds)
        );
        assert_eq!(
            q.evaluate(&source, &context, &registry),
            Err(RelQueryError::ColumnOutOfBounds)
        );
        source.late_failure = true;
        assert_eq!(
            q.evaluate(&source, &context, &registry),
            Err(RelQueryError::InvalidRevisionTransition)
        );
        assert_eq!(
            filter_range_scan1082(&source, relation, 0, &compiled, inner, outer),
            Err(RelQueryError::InvalidRevisionTransition)
        );
    }
}

fn order_filter_passes1082(order: std::cmp::Ordering, comparison: OrderComparison) -> bool {
    match comparison {
        OrderComparison::Less => order.is_lt(),
        OrderComparison::LessOrEqual => order.is_le(),
        OrderComparison::Greater => order.is_gt(),
        OrderComparison::GreaterOrEqual => order.is_ge(),
    }
}

fn filter_range_scan1082(
    source: &dyn crate::RelationReadSource,
    relation: kernel_types::SemanticId,
    column: usize,
    ordering: &kernel_semantics::CompiledOrdering,
    inner: (&Value, OrderComparison),
    outer: Option<(&Value, OrderComparison)>,
) -> Result<Vec<Row>, RelQueryError> {
    let mut out = Vec::new();
    filter_range_scan_sink1308(source, relation, column, ordering, inner, outer, |row| {
        out.push(row.to_vec());
        Ok(())
    })?;
    Ok(out)
}

type ColdOrderAtom1343 = (
    kernel_semantics::CanonicalOrderKey,
    kernel_semantics::SemanticWorkEstimate,
    usize,
);
fn cold_order_atom1343(
    work: &mut OccurrenceWork1105,
    value: &Value,
    ordering: &kernel_semantics::CompiledOrdering,
    eval: &RelEvalContext<'_>,
) -> Result<ColdOrderAtom1343, RelQueryError> {
    let budget = || RelQueryError::OccurrenceWorkBudgetExceeded1105;
    let (key, backing) =
        work.cold_eager_order_key1429(eval.semantic, eval.registry, ordering.ordering(), value)?;
    let (value_nodes, payload_bytes) = key.comparison_shape1336().ok_or_else(budget)?;
    Ok((
        key,
        kernel_semantics::SemanticWorkEstimate {
            value_nodes,
            payload_bytes,
        },
        backing,
    ))
}
fn cold_filter_range_scan1343(
    eval: &RelEvalContext<'_>,
    relation: kernel_types::SemanticId,
    extent: usize,
    width: usize,
    column: usize,
    ordering: &kernel_semantics::CompiledOrdering,
    inner: (&Value, OrderComparison),
    outer: Option<(&Value, OrderComparison)>,
    mut emit: impl FnMut(&[Value]) -> Result<(), RelQueryError>,
) -> Result<(), RelQueryError> {
    let mut work = eval.work1244.borrow_mut();
    let (inner_key, mut failure) = match cold_order_atom1343(&mut work, inner.0, ordering, eval) {
        Ok(key) => (Some(key), None),
        Err(error) => (None, Some(error)),
    };
    let outer_key = outer
        .map(|(value, comparison)| {
            cold_order_atom1343(&mut work, value, ordering, eval).map(|key| (key, comparison))
        })
        .transpose();
    let mut seen = 0usize;
    eval.source.visit_rows(relation, &mut |row| {
        if seen >= extent || row.len() != width {
            if failure.is_none() {
                failure = Some(RelQueryError::InconsistentIncrementalDelta);
            }
            return Ok(());
        }
        seen += 1;
        if failure.is_some() {
            return Ok(());
        }
        let result = (|| {
            work.charge(1)?;
            let value = row.get(column).ok_or(RelQueryError::ColumnOutOfBounds)?;
            let key = cold_order_atom1343(&mut work, value, ordering, eval)?;
            let bound = inner_key.as_ref().expect("inner order bound");
            let mut selected = order_filter_passes1082(
                work.cold_compare_order1310(&key.0, &bound.0, bound.1)?,
                inner.1,
            );
            if selected {
                selected = match &outer_key {
                    Ok(None) => true,
                    Ok(Some((bound, comparison))) => order_filter_passes1082(
                        work.cold_compare_order1310(&key.0, &bound.0, bound.1)?,
                        *comparison,
                    ),
                    Err(_) => false,
                };
            }
            let bytes = key.2;
            drop(key);
            work.release_cold_extra1307(bytes);
            if selected {
                emit(row)?;
            }
            Ok::<_, RelQueryError>(())
        })();
        if let Err(error) = result {
            failure = Some(error);
        }
        Ok(())
    })?;
    if let Some(error) = failure {
        return Err(error);
    }
    let Some(inner_key) = inner_key else {
        unreachable!("no error implies bound")
    };
    let bytes = inner_key.2;
    drop(inner_key);
    work.release_cold_extra1307(bytes);
    if let Some((outer_key, _)) = outer_key? {
        let bytes = outer_key.2;
        drop(outer_key);
        work.release_cold_extra1307(bytes);
    }
    if seen != extent {
        return Err(RelQueryError::InconsistentIncrementalDelta);
    }
    Ok(())
}

fn filter_range_scan_sink1308(
    source: &dyn crate::RelationReadSource,
    relation: kernel_types::SemanticId,
    column: usize,
    ordering: &kernel_semantics::CompiledOrdering,
    inner: (&Value, OrderComparison),
    outer: Option<(&Value, OrderComparison)>,
    mut emit: impl FnMut(&[Value]) -> Result<(), RelQueryError>,
) -> Result<(), RelQueryError> {
    let (inner_key, mut inner_error) = match ordering.canonical_key(inner.0) {
        Ok(key) => (Some(key), None),
        Err(error) => (None, Some(RelQueryError::from(error))),
    };
    let outer_key = outer
        .map(|(value, comparison)| {
            ordering
                .canonical_key(value)
                .map(|key| (key, comparison))
                .map_err(RelQueryError::from)
        })
        .transpose();
    source.visit_rows(relation, &mut |row| {
        if inner_error.is_some() {
            return Ok(());
        }
        let key = match row
            .get(column)
            .ok_or(RelQueryError::ColumnOutOfBounds)
            .and_then(|value| ordering.canonical_key(value).map_err(RelQueryError::from))
        {
            Ok(key) => key,
            Err(error) => {
                inner_error = Some(error);
                return Ok(());
            }
        };
        if order_filter_passes1082(
            key.cmp(inner_key.as_ref().expect("valid inner key")),
            inner.1,
        ) && outer_key.as_ref().is_ok_and(|bound| {
            bound.as_ref().is_none_or(|(threshold, comparison)| {
                order_filter_passes1082(key.cmp(threshold), *comparison)
            })
        }) {
            emit(row)?;
        }
        Ok(())
    })?;
    if let Some(error) = inner_error {
        return Err(error);
    }
    outer_key?;
    Ok(())
}

#[cfg(test)]
#[test]
fn cont1265_cold_exact_source_scan_layout() {
    use crate::{OccurrenceWork1105, RelationReadSource};
    use kernel_schema::{
        RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext, SemanticEnvironment,
        TypeExpr,
    };
    use kernel_semantics::{EquivalenceModule, SemanticRegistry};
    use kernel_types::{SchemaRevisionId, SemanticEnvId, SemanticId};
    use std::{
        cell::{Cell, RefCell},
        mem::size_of,
    };
    struct Source {
        rows: Vec<Row>,
        count: usize,
        visited: Cell<usize>,
    }
    impl RelationReadSource for Source {
        fn visit_rows(
            &self,
            _: SemanticId,
            callback: &mut dyn FnMut(&[Value]) -> Result<(), RelQueryError>,
        ) -> Result<(), RelQueryError> {
            for row in &self.rows {
                self.visited.set(self.visited.get() + 1);
                callback(row)?;
            }
            Ok(())
        }
        fn row_count(&self, _: SemanticId) -> Result<usize, RelQueryError> {
            Ok(self.count)
        }
    }
    let table = SemanticId::new(1);
    let eq = SemanticId::new(2);
    let mut registry = SemanticRegistry::default();
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1));
    environment.pin_module(
        eq,
        registry.install_equivalence(EquivalenceModule::TextExact),
    );
    let mut schema = Schema::new(SchemaRevisionId::new(1));
    schema
        .define_relation(RelationDef {
            id: table,
            columns: vec![TypeExpr::Scalar(ScalarType::Text)],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![eq],
            },
        })
        .unwrap();
    let ctx = SemanticContext {
        schema,
        environment,
    };
    let expr = RelExpr::Scan(table).prepare(&ctx, &registry).unwrap();
    let rows = vec![
        vec![Value::Text("x".repeat(300 * 1024).into())],
        vec![Value::Text("last".into())],
    ];
    let requested = rows.len() * (size_of::<Row>() + size_of::<Value>());
    let budget = |limit| {
        RefCell::new(
            OccurrenceWork1105::new(16)
                .with_covered_scratch_limit1241(limit)
                .with_native_cold_scan1265(),
        )
    };
    let source = Source {
        rows: rows.clone(),
        count: 2,
        visited: Cell::new(0),
    };
    let short = budget(requested - 1);
    assert_eq!(
        expr.evaluate_with_work1244(&source, &ctx, &registry, &short),
        Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)
    );
    assert_eq!(
        source.visited.get(),
        0,
        "reserve before accessing source cells"
    );
    let exact = budget(requested);
    let ret = expr
        .evaluate_with_work1244(&source, &ctx, &registry, &exact)
        .unwrap();
    assert_eq!(ret.rows(), rows);
    assert_eq!(source.visited.get(), 2);
    assert_eq!(exact.borrow().native_cold_scan_peak1265(), requested);
    let Value::Text(orig) = &rows[0][0] else {
        panic!()
    };
    let Value::Text(copy) = &ret.rows()[0][0] else {
        panic!()
    };
    assert_eq!(orig.as_ptr(), copy.as_ptr());
    drop(ret);
    exact.borrow_mut().reset_native_cold_scan1265();
    let (over, under) = (
        Source {
            rows: rows.clone(),
            count: 1,
            visited: Cell::new(0),
        },
        Source {
            rows,
            count: 3,
            visited: Cell::new(0),
        },
    );
    for malformed in [over, under] {
        assert_eq!(
            expr.evaluate_with_work1244(&malformed, &ctx, &registry, &budget(usize::MAX)),
            Err(RelQueryError::InconsistentIncrementalDelta)
        );
    }
    let projection = RelExpr::Project {
        input: Box::new(RelExpr::Scan(table)),
        columns: vec![0, 0],
    }
    .prepare(&ctx, &registry)
    .unwrap();
    let projection_extent = 2 * (size_of::<Row>() + 2 * size_of::<Value>());
    let source = Source {
        rows: vec![
            vec![Value::Text("x".repeat(300 * 1024).into())],
            vec![Value::Text("last".into())],
        ],
        count: 2,
        visited: Cell::new(0),
    };
    let short = budget(requested + projection_extent - 1);
    assert_eq!(
        projection.evaluate_with_work1244(&source, &ctx, &registry, &short),
        Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)
    );
    assert_eq!(short.borrow().native_cold_scan_peak1265(), requested);
    let extent = budget(requested + projection_extent);
    let output = projection
        .evaluate_with_work1244(&source, &ctx, &registry, &extent)
        .unwrap();
    assert_eq!(
        extent.borrow().native_cold_scan_peak1265(),
        requested + projection_extent
    );
    assert_eq!(
        output.rows(),
        source
            .rows
            .iter()
            .map(|r| vec![r[0].clone(), r[0].clone()])
            .collect::<Vec<_>>()
    );
    let Value::Text(orig) = &source.rows[0][0] else {
        panic!()
    };
    let Value::Text(copy) = &output.rows()[0][1] else {
        panic!()
    };
    assert_eq!(orig.as_ptr(), copy.as_ptr());
    println!(
        "CONT1287_COLD_PROJECT source={requested} output={projection_extent} exact=true one_short_before_allocation=true payload_aliased=true PASS"
    );
    println!(
        "CONT1265_COLD_SCAN layout={requested} exact=true one_short_before_visit=true source_text=307200 shared=true lying_counts_rejected=true PASS"
    );
}

#[test]
fn cont1277_cold_rank_output_extent_precedes_callback_allocation() {
    use kernel_schema::{
        RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext, SemanticEnvironment,
        TypeExpr,
    };
    use kernel_semantics::EquivalenceModule;
    use kernel_types::{SchemaRevisionId, SemanticEnvId, SemanticId};
    let (a, b, c, d, eq) = (
        SemanticId::new(1),
        SemanticId::new(2),
        SemanticId::new(3),
        SemanticId::new(4),
        SemanticId::new(5),
    );
    let mut registry = kernel_semantics::SemanticRegistry::default();
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1));
    environment.pin_module(
        eq,
        registry.install_equivalence(EquivalenceModule::I64Exact),
    );
    let mut schema = Schema::new(SchemaRevisionId::new(1));
    for id in [a, b, c, d] {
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
    let ctx = SemanticContext {
        schema,
        environment,
    };
    let mut model = kernel_model::FiniteModel::default();
    for (id, size) in [(a, 2), (b, 2), (c, 1), (d, 1)] {
        model.relations.insert(id, vec![vec![Value::I64(1)]; size]);
    }
    let join = |l, r| RelExpr::JoinEq {
        left: Box::new(RelExpr::Scan(l)),
        right: Box::new(RelExpr::Scan(r)),
        left_column: 0,
        right_column: 0,
        equivalence: eq,
    };
    let left = join(a, b);
    let probe = |lhs: RelExpr, expected: usize| {
        let prepared = RelExpr::Difference {
            left: Box::new(lhs),
            right: Box::new(join(c, d)),
        }
        .prepare(&ctx, &registry)
        .unwrap();
        let cold = |count| {
            let mut work = crate::OccurrenceWork1105::new(usize::MAX).with_native_cold_scan1265();
            work.begin_native_cold_query1277(count);
            std::cell::RefCell::new(work)
        };
        let short = cold(expected - 1);
        assert!(matches!(
            prepared.evaluate_with_work1244(&model, &ctx, &registry, &short),
            Err(RelQueryError::InconsistentIncrementalDelta)
        ));
        let good = cold(expected);
        let got = prepared
            .evaluate_with_work1244(&model, &ctx, &registry, &good)
            .unwrap();
        assert_eq!(
            got.rows(),
            vec![vec![Value::I64(1), Value::I64(1)]; expected]
        );
        assert!(
            short.borrow().used() < good.borrow().used(),
            "reject before final rank callbacks"
        );
    };
    probe(left.clone(), 3);
    probe(
        RelExpr::Union {
            left: Box::new(left.clone()),
            right: Box::new(left),
        },
        7,
    );
    println!("CONT1277_COLD_OUTPUT direct=3 union=7 one_short_before_rank_callbacks=true PASS");
}

#[test]
fn cont1307_cold_eager_join_checks_exact_spans_and_output_before_allocation() {
    use kernel_schema::{
        RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext, SemanticEnvironment,
        TypeExpr,
    };
    use kernel_semantics::{
        CanonicalEqKey, EquivalenceModule, SemanticRegistry, SemanticWorkEstimate,
    };
    use kernel_types::{SchemaRevisionId, SemanticEnvId, SemanticId};
    use std::{cell::RefCell, mem::size_of, ops::Range};
    let (a, b, eq, int) = (
        SemanticId::new(1),
        SemanticId::new(2),
        SemanticId::new(3),
        SemanticId::new(4),
    );
    let mut registry = SemanticRegistry::default();
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1));
    environment.pin_module(
        eq,
        registry.install_equivalence(EquivalenceModule::TextExact),
    );
    environment.pin_module(
        int,
        registry.install_equivalence(EquivalenceModule::I64Exact),
    );
    let mut schema = Schema::new(SchemaRevisionId::new(1));
    for id in [a, b] {
        schema
            .define_relation(RelationDef {
                id,
                columns: vec![
                    TypeExpr::Scalar(ScalarType::Text),
                    TypeExpr::Scalar(ScalarType::I64),
                ],
                semantics: RelationSemantics::Bag {
                    column_equivalences: vec![eq, int],
                },
            })
            .unwrap();
    }
    let ctx = SemanticContext {
        schema,
        environment,
    };
    let long = "q".repeat(300 * 1024);
    let row = |text: &str, n| vec![Value::Text(text.into()), Value::I64(n)];
    let left = vec![row(&long, 1), row(&long, 2)];
    let right = vec![row(&long, 3), row("not matching", 4), row(&long, 5)];
    let mut model = kernel_model::FiniteModel::default();
    model.relations.insert(a, left.clone());
    model.relations.insert(b, right.clone());
    let expr = RelExpr::JoinEq {
        left: Box::new(RelExpr::Scan(a)),
        right: Box::new(RelExpr::Scan(b)),
        left_column: 0,
        right_column: 0,
        equivalence: eq,
    }
    .prepare(&ctx, &registry)
    .unwrap();
    let expected = left
        .iter()
        .flat_map(|l| {
            right
                .iter()
                .filter(move |r| l[0] == r[0])
                .map(move |r| l.iter().chain(r).cloned().collect::<Row>())
        })
        .collect::<Vec<_>>();
    assert_eq!(expected.len(), 4);
    let source = 5 * (size_of::<Row>() + 2 * size_of::<Value>());
    let roster = 3 * size_of::<(CanonicalEqKey, usize, SemanticWorkEstimate)>()
        + 2 * size_of::<Range<usize>>();
    let output = 4 * (size_of::<Row>() + 4 * size_of::<Value>());
    let make = |cap: usize, count: usize| {
        let mut work = OccurrenceWork1105::new(usize::MAX)
            .with_covered_scratch_limit1241(cap)
            .with_native_cold_scan1265();
        work.begin_native_cold_query1277(count);
        RefCell::new(work)
    };
    let small = make(source + roster + output - 1, 4);
    assert_eq!(
        expr.evaluate_with_work1244(&model, &ctx, &registry, &small),
        Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)
    );
    assert_eq!(small.borrow().native_cold_scan_peak1265(), source + roster);
    for count in [3, 5] {
        let inconsistent = make(usize::MAX, count);
        assert_eq!(
            expr.evaluate_with_work1244(&model, &ctx, &registry, &inconsistent),
            Err(RelQueryError::InconsistentIncrementalDelta)
        );
        assert_eq!(
            inconsistent.borrow().native_cold_scan_peak1265(),
            source + roster
        );
    }
    let full = make(source + roster + output, 4);
    let value = expr
        .evaluate_with_work1244(&model, &ctx, &registry, &full)
        .unwrap();
    assert_eq!(value.rows(), expected);
    assert_eq!(
        full.borrow().native_cold_scan_peak1265(),
        source + roster + output
    );
    let (Value::Text(source_text), Value::Text(result_text)) = (&left[0][0], &value.rows()[0][0])
    else {
        panic!()
    };
    assert_eq!(source_text.as_ptr(), result_text.as_ptr());
    println!(
        "CONT1307_COLD_JOIN source={source} roster={roster} output={output} exact_short=true claimed_count_3_5_rejected=true typed_fifo_differential=true payload_shared=true PASS"
    );
}

#[test]
fn cont1308_generic_filter_reuses_eager_projection_roster() {
    use kernel_schema::{
        RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext, SemanticEnvironment,
        TypeExpr,
    };
    use kernel_semantics::{EquivalenceModule, SemanticRegistry};
    use kernel_types::{SchemaRevisionId, SemanticEnvId, SemanticId};
    use std::{cell::RefCell, mem::size_of};
    let (t, eq) = (SemanticId::new(1), SemanticId::new(2));
    let mut registry = SemanticRegistry::default();
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1));
    environment.pin_module(
        eq,
        registry.install_equivalence(EquivalenceModule::TextExact),
    );
    let mut schema = Schema::new(SchemaRevisionId::new(1));
    schema
        .define_relation(RelationDef {
            id: t,
            columns: vec![TypeExpr::Scalar(ScalarType::Text)],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![eq],
            },
        })
        .unwrap();
    let ctx = SemanticContext {
        schema,
        environment,
    };
    let text = Value::Text("x".repeat(300 * 1024).into());
    let mut model = kernel_model::FiniteModel::default();
    model.relations.insert(
        t,
        vec![
            vec![text.clone()],
            vec![Value::Text("drop".into())],
            vec![text.clone()],
        ],
    );
    let project = RelExpr::Project {
        input: Box::new(RelExpr::Scan(t)),
        columns: vec![0, 0],
    };
    let filter = RelExpr::FilterEqConst {
        input: Box::new(project),
        column: 1,
        value: text.clone(),
        equivalence: eq,
    }
    .prepare(&ctx, &registry)
    .unwrap();
    let exact = 3 * (2 * size_of::<Row>() + 3 * size_of::<Value>());
    let budget = |limit| {
        RefCell::new(
            OccurrenceWork1105::new(usize::MAX)
                .with_covered_scratch_limit1241(limit)
                .with_native_cold_scan1265(),
        )
    };
    assert_eq!(
        filter.evaluate_with_work1244(&model, &ctx, &registry, &budget(exact - 1)),
        Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)
    );
    let full = budget(exact);
    let out = filter
        .evaluate_with_work1244(&model, &ctx, &registry, &full)
        .unwrap();
    assert_eq!(
        out.rows(),
        &[vec![text.clone(), text.clone()], vec![text.clone(), text]]
    );
    assert_eq!(full.borrow().native_cold_scan_peak1265(), exact);
    assert_eq!(
        out.into_rows().capacity(),
        3,
        "same projection roster retained"
    );
    println!(
        "CONT1308_COLD_FILTER peak={exact} projected_roster_same=true zero_secondary_rows=true exact_one_short=true PASS"
    );
}

#[test]
fn cont1310_cold_dense_top_k_has_exact_tied_roster_and_checked_shape() {
    use kernel_schema::{
        RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext, SemanticEnvironment,
        TypeExpr,
    };
    use kernel_semantics::{
        CanonicalOrderKey, EquivalenceModule, OrderingModule, SemanticRegistry,
        SemanticWorkEstimate,
    };
    use kernel_types::{SchemaRevisionId, SemanticEnvId, SemanticId};
    use std::{cell::RefCell, mem::size_of};
    let (t, eq, int, ord) = (
        SemanticId::new(1),
        SemanticId::new(2),
        SemanticId::new(3),
        SemanticId::new(4),
    );
    let mut registry = SemanticRegistry::default();
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1));
    environment.pin_module(
        eq,
        registry.install_equivalence(EquivalenceModule::TextExact),
    );
    environment.pin_module(
        int,
        registry.install_equivalence(EquivalenceModule::I64Exact),
    );
    environment.pin_module(ord, registry.install_ordering(OrderingModule::TextBinary));
    let mut schema = Schema::new(SchemaRevisionId::new(1));
    schema
        .define_relation(RelationDef {
            id: t,
            columns: vec![
                TypeExpr::Scalar(ScalarType::Text),
                TypeExpr::Scalar(ScalarType::I64),
            ],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![eq, int],
            },
        })
        .unwrap();
    let ctx = SemanticContext {
        schema,
        environment,
    };
    let long = "q".repeat(300 * 1024);
    let row = |text: &str, n| vec![Value::Text(text.into()), Value::I64(n)];
    let source = vec![
        row(&long, 1),
        row("a", 2),
        row(&long, 3),
        row("z", 4),
        row(&long, 5),
    ];
    let mut model = kernel_model::FiniteModel::default();
    model.relations.insert(t, source.clone());
    let inner = RelExpr::Project {
        input: Box::new(RelExpr::Scan(t)),
        columns: vec![0, 1],
    };
    let expr = RelExpr::TopKWithTies {
        input: Box::new(inner),
        column: 0,
        ordering: ord,
        direction: OrderDirection::Ascending,
        k: 2,
    }
    .prepare(&ctx, &registry)
    .unwrap();
    let scan_project = 10 * (size_of::<Row>() + 2 * size_of::<Value>());
    let sort = 5 * size_of::<(CanonicalOrderKey, SemanticWorkEstimate, usize, Row)>();
    let output = 4 * size_of::<Row>();
    let make = |cap: usize, count: usize| {
        let mut work = OccurrenceWork1105::new(usize::MAX)
            .with_covered_scratch_limit1241(cap)
            .with_native_cold_scan1265();
        work.begin_native_cold_query1277(count);
        RefCell::new(work)
    };
    let w = make(scan_project + sort + output - 1, 4);
    assert_eq!(
        expr.evaluate_with_work1244(&model, &ctx, &registry, &w),
        Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)
    );
    assert_eq!(w.borrow().native_cold_scan_peak1265(), scan_project + sort);
    let w = make(scan_project + sort + output, 4);
    let got = expr
        .evaluate_with_work1244(&model, &ctx, &registry, &w)
        .unwrap();
    assert_eq!(
        got.rows(),
        &[
            source[1].clone(),
            source[0].clone(),
            source[2].clone(),
            source[4].clone()
        ]
    );
    assert_eq!(
        w.borrow().native_cold_scan_peak1265(),
        scan_project + sort + output
    );
    assert_eq!(
        expr.evaluate_with_work1244(&model, &ctx, &registry, &make(usize::MAX, 3)),
        Err(RelQueryError::InconsistentIncrementalDelta)
    );
    println!(
        "CONT1310_COLD_DENSE_TOPK source_project={scan_project} sort={sort} output={output} exact_short=true tied_fifo=true claimed_extent_checked=true PASS"
    );
}

#[test]
fn cont1315_cold_quotient_roster_preserves_representatives_and_bag_fifo() {
    use kernel_schema::{Schema, SemanticContext, SemanticEnvironment};
    use kernel_semantics::{
        CanonicalEqKey, EquivalenceModule, SemanticRegistry, SemanticWorkEstimate,
    };
    use kernel_types::{SchemaRevisionId, SemanticEnvId, SemanticId};
    use std::{cell::RefCell, mem::size_of};
    let mut registry = SemanticRegistry::default();
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1));
    let eq = SemanticId::new(2);
    environment.pin_module(
        eq,
        registry.install_equivalence(EquivalenceModule::TextExact),
    );
    let semantic = SemanticContext {
        schema: Schema::new(SchemaRevisionId::new(1)),
        environment,
    };
    let text = "a".repeat(300 * 1024);
    let row = |s: &str| vec![Value::Text(s.into())];
    let left = vec![row(&text), row("z"), row(&text), row(&text), row("x")];
    let right = vec![row(&text), row("y"), row(&text)];
    let mk = |set: bool, rows: Vec<Row>| {
        if set {
            RelationValue::Set {
                rows,
                column_equivalences: vec![eq],
            }
        } else {
            RelationValue::Bag(rows)
        }
    };
    let model = kernel_model::FiniteModel::default();
    let ord = BTreeMap::new();
    let run = |op, set, cap, expected| {
        let mut work = OccurrenceWork1105::new(usize::MAX)
            .with_covered_scratch_limit1241(cap)
            .with_native_cold_scan1265();
        work.begin_native_cold_query1277(0);
        let work = RefCell::new(work);
        let eval = RelEvalContext {
            work1244: &work,
            cold_root1277: None,
            source: &model,
            semantic: &semantic,
            registry: &registry,
            compiled_orderings: &ord,
            scan_seeds: None,
        };
        let result = cold_quotient1315(
            mk(set, left.clone()),
            (op != ColdQuotient1315::Distinct).then(|| mk(set, right.clone())),
            &[eq],
            op,
            &eval,
            expected,
        );
        (result, work.into_inner())
    };
    let rec = size_of::<(Vec<(CanonicalEqKey, SemanticWorkEstimate)>, usize)>()
        + size_of::<(CanonicalEqKey, SemanticWorkEstimate)>()
        + 1;
    let schema = size_of::<SemanticId>();
    for (op, set, count) in [
        (ColdQuotient1315::Distinct, false, 5),
        (ColdQuotient1315::Union, true, 8),
        (ColdQuotient1315::Difference, false, 8),
        (ColdQuotient1315::Difference, true, 8),
    ] {
        let charge = rec * count + schema;
        assert_eq!(
            run(op, set, charge - 1, None).0,
            Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)
        );
        let expect = match op {
            ColdQuotient1315::Union => union_relation_values(
                mk(set, left.clone()),
                mk(set, right.clone()),
                &[eq],
                &semantic,
                &registry,
            )
            .unwrap(),
            ColdQuotient1315::Difference => difference_relation_values(
                mk(set, left.clone()),
                mk(set, right.clone()),
                &[eq],
                &semantic,
                &registry,
            )
            .unwrap(),
            ColdQuotient1315::Distinct => mk(
                true,
                distinct_rows(left.clone(), &[eq], &semantic, &registry).unwrap(),
            ),
        };
        let (got, work) = run(op, set, charge, None);
        assert_eq!(got.unwrap(), expect);
        assert_eq!(work.native_cold_scan_peak1265(), charge);
        if op == ColdQuotient1315::Difference {
            assert_eq!(
                run(op, set, charge, Some(expect.rows().len() + 1)).0,
                Err(RelQueryError::InconsistentIncrementalDelta)
            );
        }
    }
    let bytes = 8 * size_of::<Row>();
    assert_eq!(
        run(ColdQuotient1315::Union, false, bytes - 1, None).0,
        Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)
    );
    let (union, work) = run(ColdQuotient1315::Union, false, bytes, None);
    assert_eq!(
        union.unwrap().rows(),
        left.into_iter().chain(right).collect::<Vec<_>>()
    );
    assert_eq!(work.native_cold_scan_peak1265(), bytes);
}

#[test]
fn cont1316_cold_direct_topk_uses_certified_rows_without_loser_copies() {
    use kernel_schema::{
        RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext, SemanticEnvironment,
        TypeExpr,
    };
    use kernel_semantics::{
        CanonicalOrderKey, EquivalenceModule, OrderingModule, SemanticRegistry,
        SemanticWorkEstimate,
    };
    use kernel_types::{SchemaRevisionId, SemanticEnvId, SemanticId};
    use std::{cell::RefCell, mem::size_of};
    let (a, eq, ord) = (SemanticId::new(1), SemanticId::new(2), SemanticId::new(3));
    let mut registry = SemanticRegistry::default();
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1));
    environment.pin_module(
        eq,
        registry.install_equivalence(EquivalenceModule::I64Exact),
    );
    environment.pin_module(ord, registry.install_ordering(OrderingModule::I64Ascending));
    let mut schema = Schema::new(SchemaRevisionId::new(1));
    schema
        .define_relation(RelationDef {
            id: a,
            columns: vec![TypeExpr::Scalar(ScalarType::I64); 2],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![eq; 2],
            },
        })
        .unwrap();
    let ctx = SemanticContext {
        schema,
        environment,
    };
    for values in [
        vec![5, 5, 4, 4, 8, 2, 2, 5, 2, 1],
        vec![8, 8, 2, 1, 1, 1, 9, 0, 0, 9],
        vec![2; 24],
    ] {
        let rows = values
            .iter()
            .enumerate()
            .map(|(i, &n)| vec![Value::I64(n), Value::I64(i as i64)])
            .collect::<Vec<_>>();
        let mut model = kernel_model::FiniteModel::default();
        model.relations.insert(a, rows.clone());
        let n = rows.len();
        for direction in [OrderDirection::Ascending, OrderDirection::Descending] {
            for k in [0, 1, 2, 4, 32] {
                let p = RelExpr::TopKWithTies {
                    input: Box::new(RelExpr::Scan(a)),
                    column: 0,
                    ordering: ord,
                    direction,
                    k,
                }
                .prepare(&ctx, &registry)
                .unwrap();
                let mut expected = values.iter().enumerate().collect::<Vec<_>>();
                expected.sort_by_key(|&(_, &v)| {
                    if direction == OrderDirection::Ascending {
                        v
                    } else {
                        -v
                    }
                });
                let mut end = k.min(n);
                if end > 0 {
                    while end < n && expected[end].1 == expected[k - 1].1 {
                        end += 1;
                    }
                }
                let expected = expected
                    .into_iter()
                    .take(end)
                    .map(|(i, _)| rows[i].clone())
                    .collect::<Vec<_>>();
                let run = |cap, count| {
                    let mut w = OccurrenceWork1105::new(usize::MAX)
                        .with_covered_scratch_limit1241(cap)
                        .with_native_cold_scan1265();
                    w.begin_native_cold_query1277(count);
                    let w = RefCell::new(w);
                    let result = p.evaluate_with_work1244(&model, &ctx, &registry, &w);
                    (result, w.into_inner())
                };
                let (exact, w) = run(usize::MAX, end);
                assert_eq!(exact.unwrap().rows(), expected);
                if k == 0 {
                    assert_eq!(w.native_cold_scan_peak1265(), 0);
                } else {
                    let pre = n * (size_of::<usize>() + size_of::<(usize, usize)>())
                        + k.min(n)
                            * size_of::<(CanonicalOrderKey, SemanticWorkEstimate, usize, usize)>();
                    let material = n * size_of::<(usize, usize)>()
                        + end
                            * (size_of::<Row>()
                                + 2 * size_of::<Value>()
                                + size_of::<(usize, Row)>());
                    let peak = pre.max(material);
                    assert_eq!(w.native_cold_scan_peak1265(), peak);
                    assert_eq!(
                        run(peak - 1, end).0,
                        Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)
                    );
                    assert_eq!(run(peak, end).0.unwrap().rows(), expected);
                }
                assert_eq!(
                    run(usize::MAX, end + 1).0,
                    Err(RelQueryError::InconsistentIncrementalDelta)
                );
            }
        }
    }
    println!(
        "CONT1316_COLD_SMALL_TOPK 30_exact sort_differential=true checked_heap=true ordinal_ties=true asserted_shape=true PASS"
    );
}

#[test]
fn cont1346_generic_cold_group_uses_first_fifo_representative_and_one_exact_sum() {
    use kernel_schema::{Schema, SemanticContext, SemanticEnvironment};
    use kernel_semantics::{
        CanonicalEqKey, EquivalenceModule, SemanticRegistry, SemanticWorkEstimate,
    };
    use kernel_types::{SchemaRevisionId, SemanticEnvId, SemanticId};
    use std::{cell::RefCell, mem::size_of};
    let (eq, r_eq) = (SemanticId::new(1), SemanticId::new(2));
    let mut registry = SemanticRegistry::default();
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1));
    environment.pin_module(
        eq,
        registry.install_equivalence(EquivalenceModule::TextExact),
    );
    let semantic = SemanticContext {
        schema: Schema::new(SchemaRevisionId::new(1)),
        environment,
    };
    let len = 300 * 1024;
    let key = "z".repeat(len);
    let row = |s: &str, x: f64| vec![Value::Text(s.into()), Value::F64Bits(x.to_bits())];
    let input = RelationValue::Bag(vec![
        row(&key, f64::MAX),
        row("a", 1.0),
        row(&key, 0.5),
        row(&key, -f64::MAX),
        row("a", 2.0),
    ]);
    let source = kernel_model::FiniteModel::default();
    let orderings = BTreeMap::new();
    let run = |spec: &AggregateSpec, cap, expected| {
        let mut work = OccurrenceWork1105::new(usize::MAX)
            .with_covered_scratch_limit1241(cap)
            .with_native_cold_scan1265();
        work.begin_native_cold_query1277(0);
        let work = RefCell::new(work);
        let eval = RelEvalContext {
            work1244: &work,
            cold_root1277: None,
            source: &source,
            semantic: &semantic,
            registry: &registry,
            compiled_orderings: &orderings,
            scan_seeds: None,
        };
        let result = cold_group1346(input.clone(), &[0], &[eq], spec, &eval, Some(expected));
        (result, work.into_inner())
    };
    let roster = input.rows().len()
        * (size_of::<(Vec<(CanonicalEqKey, SemanticWorkEstimate)>, usize)>()
            + size_of::<(CanonicalEqKey, SemanticWorkEstimate)>());
    let slots = 2 * size_of::<(usize, Value)>();
    let schema = 2 * size_of::<SemanticId>();
    let output = 2 * (size_of::<Row>() + 2 * size_of::<Value>());
    let sum = 8 * size_of::<u64>() * ((2098usize + 3).div_ceil(64) + 2);
    for (spec, scratch) in [
        (
            AggregateSpec::Count {
                result_equivalence: r_eq,
            },
            0,
        ),
        (
            AggregateSpec::ExactF64Sum {
                value_column: 1,
                result_equivalence: r_eq,
            },
            sum,
        ),
    ] {
        let peak = (roster + scratch).max(output) + slots + schema;
        assert_eq!(
            run(&spec, peak - 1, 2).0,
            Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)
        );
        assert_eq!(
            run(&spec, usize::MAX, 1).0,
            Err(RelQueryError::InconsistentIncrementalDelta)
        );
        assert_eq!(
            run(&spec, usize::MAX, 3).0,
            Err(RelQueryError::InconsistentIncrementalDelta)
        );
        let oracle =
            group_relation_value(input.clone(), &[0], &[eq], &spec, &semantic, &registry).unwrap();
        let (actual, work) = run(&spec, peak, 2);
        let actual = actual.unwrap();
        assert_eq!(actual, oracle);
        assert_eq!(work.native_cold_scan_peak1265(), peak);
        let (Value::Text(a), Value::Text(b)) = (&input.rows()[0][0], &actual.rows()[0][0]) else {
            panic!()
        };
        assert_eq!(a.as_ptr(), b.as_ptr());
    }
    println!(
        "CONT1346_COLD_GROUP roster={roster} accumulator={sum} exact_fifo=true one_short=true forged_output_rejected=true PASS"
    );
}

#[test]
fn cont1360_eager_cold_anti_preserves_left_fifo_and_exact_requested_comparisons() {
    use kernel_schema::{Schema, SemanticContext, SemanticEnvironment};
    use kernel_semantics::{
        CanonicalEqKey, EquivalenceModule, SemanticRegistry, SemanticWorkEstimate,
    };
    use kernel_types::{SchemaRevisionId, SemanticEnvId, SemanticId};
    use std::{cell::RefCell, mem::size_of};
    let mut registry = SemanticRegistry::default();
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1));
    let eq = SemanticId::new(2);
    environment.pin_module(
        eq,
        registry.install_equivalence(EquivalenceModule::TextExact),
    );
    let semantic = SemanticContext {
        schema: Schema::new(SchemaRevisionId::new(1)),
        environment,
    };
    let source = kernel_model::FiniteModel::default();
    let ord = BTreeMap::new();
    let a = "a".repeat(300 * 1024);
    let z = "z".repeat(300 * 1024);
    let rows = |ss: &[&str]| {
        RelationValue::Bag(
            ss.iter()
                .enumerate()
                .map(|(i, s)| vec![Value::Text((*s).into()), Value::I64(i as i64)])
                .collect(),
        )
    };
    let left = rows(&[&a, &z, "k", &a, &z, "c"]);
    let right = rows(&["k", &a, "f", &a]);
    let run = |cap| {
        let mut work = OccurrenceWork1105::new(usize::MAX)
            .with_native_cold_scan1265()
            .with_covered_scratch_limit1241(cap);
        work.begin_native_cold_query1277(3);
        let work = RefCell::new(work);
        let eval = RelEvalContext {
            work1244: &work,
            cold_root1277: None,
            source: &source,
            semantic: &semantic,
            registry: &registry,
            compiled_orderings: &ord,
            scan_seeds: None,
        };
        let result = cold_anti1347(left.clone(), &right, 0, 0, eq, &eval);
        (result, work.into_inner())
    };
    let roster = right.rows().len() * size_of::<(CanonicalEqKey, SemanticWorkEstimate)>();
    let oracle =
        anti_join_relation_values(left.clone(), &right, 0, 0, eq, &semantic, &registry).unwrap();
    let (fresh, work) = run(roster);
    assert_eq!(fresh.unwrap(), oracle);
    assert_eq!(work.native_cold_scan_peak1265(), roster);
    assert_eq!(
        oracle
            .rows()
            .iter()
            .map(|row| row[1].clone())
            .collect::<Vec<_>>(),
        [Value::I64(1), Value::I64(4), Value::I64(5)]
    );
    assert_eq!(
        run(roster - 1).0,
        Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)
    );
    let raw = work.test_cold_canonical_text_requested1361();
    assert!(raw > 300 * 1024);
    println!(
        "CONT1360_COLD_ANTI roster={roster} text_requested={raw} same_left_fifo=true one_short=true PASS"
    );
}

#[test]
fn cont1428_cold_small_eager_topk_uses_same_owned_rows_and_stable_ties() {
    use kernel_schema::{Schema, SemanticContext, SemanticEnvironment};
    use kernel_semantics::{OrderingModule, SemanticRegistry};
    use kernel_types::{SchemaRevisionId, SemanticEnvId, SemanticId};
    use std::{cell::RefCell, collections::BTreeMap};
    let order = SemanticId::new(14281);
    let mut registry = SemanticRegistry::default();
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(14280));
    environment.pin_module(
        order,
        registry.install_ordering(OrderingModule::I64Ascending),
    );
    let context = SemanticContext {
        schema: Schema::new(SchemaRevisionId::new(14280)),
        environment,
    };
    let ordering = registry.compile_ordering(&context, order).unwrap();
    let orderings = BTreeMap::new();
    let source = kernel_model::FiniteModel::default();
    let actual = |cap: usize, expected, direction| {
        let mut rows = (0..257usize)
            .map(|i| {
                vec![
                    Value::I64(((i + 11) * 31 % 17) as i64),
                    Value::I64(i as i64),
                ]
            })
            .collect::<Vec<_>>();
        let mut exact: Vec<_> = rows
            .iter()
            .enumerate()
            .map(|(i, r)| match r[0] {
                Value::I64(n) => (
                    if direction == OrderDirection::Ascending {
                        n
                    } else {
                        -n
                    },
                    i,
                ),
                _ => unreachable!(),
            })
            .collect();
        exact.sort_unstable();
        let boundary = exact[7].0;
        exact.retain(|pair| pair.0 <= boundary);
        let pointers = rows.iter().map(|r| r.as_ptr()).collect::<Vec<_>>();
        let work1244 = RefCell::new(
            OccurrenceWork1105::new(usize::MAX)
                .with_native_cold_scan1265()
                .with_covered_scratch_limit1241(cap),
        );
        let eval = RelEvalContext {
            source: &source,
            semantic: &context,
            registry: &registry,
            compiled_orderings: &orderings,
            work1244: &work1244,
            cold_root1277: None,
            scan_seeds: None,
        };
        let got = top_k_relation_value(
            RelationValue::Bag(std::mem::take(&mut rows)),
            0,
            &ordering,
            direction,
            8,
            &eval,
            expected,
        );
        if let Ok(value) = &got {
            assert_eq!(value.rows().len(), exact.len());
            for (row, &(_, i)) in value.rows().iter().zip(&exact) {
                assert_eq!(row[1], Value::I64(i as i64));
                assert_eq!(
                    row.as_ptr(),
                    pointers[i],
                    "owned row must move without clone"
                );
            }
        }
        let work = work1244.into_inner();
        (
            got,
            work.covered_scratch_peak1241(),
            work.native_cold_fixed_index_probes1421(),
            exact.len(),
        )
    };
    for direction in [OrderDirection::Ascending, OrderDirection::Descending] {
        let (got, peak, probes, count) = actual(usize::MAX, None, direction);
        assert!(got.is_ok() && probes > 0 && count > 8);
        assert!(actual(peak, Some(count), direction).0.is_ok());
        assert_eq!(
            actual(peak - 1, Some(count), direction).0,
            Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)
        );
        assert_eq!(
            actual(usize::MAX, Some(count + 1), direction).0,
            Err(RelQueryError::InconsistentIncrementalDelta)
        );
        println!(
            "CONT1428_COLD_EAGER_TOPK direction={direction:?} tied_output={count} peak={peak} scalar_sort_probes={probes} PASS"
        );
    }
}
