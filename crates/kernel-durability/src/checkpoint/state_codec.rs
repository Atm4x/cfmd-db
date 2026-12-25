use std::collections::BTreeMap;

use kernel_model::{DatabaseState, ModelFields, ModelNonRelationView};
use kernel_schema::{ScalarType, TypeExpr, TypeVar};
use kernel_types::{EntityId, SemanticId};

use crate::binary_codec::{
    BinarySource, MAX_VALUE_DEPTH, encode_borrowed_rows, encode_value, push_len, push_u32,
    push_u128,
};
use crate::runtime::{CodecError, DurabilityError};

use super::semantic_codec::{ordered_entity_id, ordered_semantic_id};

fn corrupt(reason: &'static str) -> DurabilityError {
    DurabilityError::Corruption { offset: 0, reason }
}

pub(crate) fn encode_state(
    out: &mut impl crate::binary_codec::BinarySink,
    state: &DatabaseState,
) -> Result<(), CodecError> {
    encode_non_relation_view457(
        out,
        kernel_model::ModelNonRelationView {
            carriers: &state.model.carriers,
            fields: &state.model.fields,
            lifecycle: &state.lifecycle,
        },
    )?;

    push_len(out, state.model.relations.len())?;
    for (relation, rows) in &state.model.relations {
        push_u128(out, relation.raw());
        encode_borrowed_rows(out, rows.len(), rows.iter().map(Vec::as_slice))?;
    }
    Ok(())
}

/// One canonical encoder shared by full and Physical-issued checkpoints.
/// No relation payload is reachable through this projection.
pub(crate) fn encode_non_relation_view457(
    out: &mut impl crate::binary_codec::BinarySink,
    view: ModelNonRelationView<'_>,
) -> Result<(), CodecError> {
    push_len(out, view.lifecycle.entities.len())?;
    for entity in &view.lifecycle.entities {
        push_u128(out, entity.raw());
    }
    push_len(out, view.lifecycle.roots.len())?;
    for entity in &view.lifecycle.roots {
        push_u128(out, entity.raw());
    }
    push_len(out, view.lifecycle.keeps_alive.len())?;
    for (parent, children) in &view.lifecycle.keeps_alive {
        push_u128(out, parent.raw());
        push_len(out, children.len())?;
        for child in children {
            push_u128(out, child.raw());
        }
    }

    push_len(out, view.carriers.len())?;
    for (entity_type, entities) in view.carriers {
        push_u128(out, entity_type.raw());
        push_len(out, entities.len())?;
        for entity in entities {
            push_u128(out, entity.raw());
        }
    }

    push_len(out, view.fields.len())?;
    for ((field, owner), value) in view.fields {
        push_u128(out, field.raw());
        push_u128(out, owner.raw());
        encode_value(out, value, 0)?;
    }

    Ok(())
}

/// Compare canonical non-relation bytes to the already decoded unadmitted
/// model. Bounded stack scratch; the exact encoder defines every coordinate.
/// The caller must independently authenticate the entire enclosing stream.
pub(crate) fn verify_non_relation_view1072(
    cursor: &mut impl BinarySource,
    view: ModelNonRelationView<'_>,
) -> Result<(), DurabilityError> {
    let _phase = cfmd_allocator::AllocationPhase::start("checkpoint1072_compare_model");
    struct Match<'a, C> {
        source: &'a mut C,
        scratch: [u8; 1024],
        error: Option<&'static str>,
    }
    impl<C: BinarySource> crate::binary_codec::BinarySink for Match<'_, C> {
        fn push(&mut self, byte: u8) {
            self.extend_from_slice(&[byte]);
        }
        fn extend_from_slice(&mut self, bytes: &[u8]) {
            if self.error.is_some() {
                return;
            }
            if let Err(error) = self
                .source
                .validate_borrowed_bytes1072(bytes, &mut self.scratch)
            {
                self.error = Some(error);
            }
        }
    }
    let mut sink = Match {
        source: cursor,
        scratch: [0; 1024],
        error: None,
    };
    encode_non_relation_view457(&mut sink, view)?;
    sink.error.map_or(Ok(()), |error| Err(corrupt(error)))
}

pub(crate) fn decode_state(
    cursor: &mut impl BinarySource,
) -> Result<DatabaseState, DurabilityError> {
    let mut state = decode_non_relation_state(cursor)?;
    let count = cursor.len().map_err(corrupt)?;
    let mut previous_semantic = None;
    for _ in 0..count {
        let relation = ordered_semantic_id(
            cursor,
            &mut previous_semantic,
            "model relations not strictly sorted",
        )?;
        state
            .model
            .relations
            .insert(relation, cursor.rows(0).map_err(corrupt)?);
    }
    Ok(state)
}

fn read_members1071(
    cursor: &mut impl BinarySource,
    members: &mut Vec<EntityId, cfmd_allocator::CodecAllocation>,
    reason: &'static str,
) -> Result<(), DurabilityError> {
    let count = cursor.len().map_err(corrupt)?;
    if count as u64 > cursor.remaining() / 16 {
        return Err(corrupt("truncated checkpoint membership"));
    }
    members.clear();
    members
        .try_reserve_exact(count)
        .map_err(|_| corrupt("checkpoint membership allocation failed"))?;
    let mut previous = None;
    for _ in 0..count {
        members.push(ordered_entity_id(cursor, &mut previous, reason)?);
    }
    Ok(())
}

pub(crate) fn decode_non_relation_state(
    cursor: &mut impl BinarySource,
) -> Result<DatabaseState, DurabilityError> {
    let _phase = cfmd_allocator::AllocationPhase::start("checkpoint1071_decode_model");
    let mut state = DatabaseState::default();
    let mut members = Vec::new_in(cfmd_allocator::CodecAllocation);
    read_members1071(cursor, &mut members, "entities not strictly sorted")?;
    if !state
        .lifecycle
        .entities
        .append_disjoint_sorted_by1065(&members, |id| id)
    {
        return Err(corrupt("entities not strictly sorted"));
    }
    read_members1071(cursor, &mut members, "roots not strictly sorted")?;
    if members.iter().eq(state.lifecycle.entities.iter()) {
        state.lifecycle.roots = state.lifecycle.entities.clone();
    } else if !state
        .lifecycle
        .roots
        .append_disjoint_sorted_by1065(&members, |id| id)
    {
        return Err(corrupt("roots not strictly sorted"));
    }
    let count = cursor.len().map_err(corrupt)?;
    let mut previous_entity = None;
    for _ in 0..count {
        let parent = ordered_entity_id(
            cursor,
            &mut previous_entity,
            "keeps-alive parents not strictly sorted",
        )?;
        read_members1071(
            cursor,
            &mut members,
            "keeps-alive children not strictly sorted",
        )?;
        state
            .lifecycle
            .keeps_alive
            .insert(parent, Default::default());
        if !state
            .lifecycle
            .keeps_alive
            .get_mut(&parent)
            .expect("inserted parent")
            .append_disjoint_sorted_by1065(&members, |id| id)
        {
            return Err(corrupt("keeps-alive children not strictly sorted"));
        }
    }
    let count = cursor.len().map_err(corrupt)?;
    let mut previous_semantic = None;
    for _ in 0..count {
        let entity_type = ordered_semantic_id(
            cursor,
            &mut previous_semantic,
            "carriers not strictly sorted",
        )?;
        read_members1071(cursor, &mut members, "carrier entities not strictly sorted")?;
        if members.iter().eq(state.lifecycle.entities.iter()) {
            state
                .model
                .carriers
                .insert(entity_type, state.lifecycle.entities.clone());
        } else {
            let target = state.model.carriers.entry(entity_type).or_default();
            if !target.append_disjoint_sorted_by1065(&members, |id| id) {
                return Err(corrupt("carrier entities not strictly sorted"));
            }
        }
    }
    drop(members);

    let count = cursor.len().map_err(corrupt)?;
    let mut previous_field = None;
    let mut fields = Vec::new();
    for _ in 0..count {
        let key = (
            SemanticId::new(cursor.u128().map_err(corrupt)?),
            EntityId::new(cursor.u128().map_err(corrupt)?),
        );
        if previous_field.is_some_and(|previous| previous >= key) {
            return Err(corrupt("model fields not strictly sorted"));
        }
        previous_field = Some(key);
        fields.push((key, cursor.value(0).map_err(corrupt)?));
    }
    state.model.fields = ModelFields::from_sorted_unique(fields)
        .ok_or_else(|| corrupt("model fields not strictly sorted"))?;

    Ok(state)
}

pub(crate) fn encode_type_expr(
    out: &mut impl crate::binary_codec::BinarySink,
    ty: &TypeExpr,
    depth: usize,
) -> Result<(), CodecError> {
    out.check_budget1369()?;
    if depth > MAX_VALUE_DEPTH {
        return Err(CodecError::ValueNestingTooDeep);
    }
    match ty {
        TypeExpr::Scalar(scalar) => {
            out.push(0);
            encode_scalar(out, scalar);
        }
        TypeExpr::Product(fields) => {
            out.push(1);
            encode_type_map(out, fields, depth + 1)?;
        }
        TypeExpr::Sum(variants) => {
            out.push(2);
            encode_type_map(out, variants, depth + 1)?;
        }
        TypeExpr::Option(inner) => {
            out.push(3);
            encode_type_expr(out, inner, depth + 1)?;
        }
        TypeExpr::Set {
            element,
            equivalence,
        } => {
            out.push(4);
            push_u128(out, equivalence.raw());
            encode_type_expr(out, element, depth + 1)?;
        }
        TypeExpr::Bag {
            element,
            equivalence,
        } => {
            out.push(5);
            push_u128(out, equivalence.raw());
            encode_type_expr(out, element, depth + 1)?;
        }
        TypeExpr::Seq(inner) => {
            out.push(6);
            encode_type_expr(out, inner, depth + 1)?;
        }
        TypeExpr::Map {
            key,
            value,
            key_equivalence,
        } => {
            out.push(7);
            push_u128(out, key_equivalence.raw());
            encode_type_expr(out, key, depth + 1)?;
            encode_type_expr(out, value, depth + 1)?;
        }
        TypeExpr::Var(var) => {
            out.push(8);
            push_u32(out, var.0);
        }
        TypeExpr::Mu { binder, body } => {
            out.push(9);
            push_u32(out, binder.0);
            encode_type_expr(out, body, depth + 1)?;
        }
    }
    Ok(())
}

pub(crate) fn decode_type_expr(
    cursor: &mut impl BinarySource,
    depth: usize,
) -> Result<TypeExpr, DurabilityError> {
    if depth > MAX_VALUE_DEPTH {
        return Err(corrupt("type nesting exceeds hard limit"));
    }
    match cursor.u8().map_err(corrupt)? {
        0 => Ok(TypeExpr::Scalar(decode_scalar(cursor)?)),
        1 => Ok(TypeExpr::Product(decode_type_map(cursor, depth + 1)?)),
        2 => Ok(TypeExpr::Sum(decode_type_map(cursor, depth + 1)?)),
        3 => Ok(TypeExpr::Option(Box::new(decode_type_expr(
            cursor,
            depth + 1,
        )?))),
        4 => Ok(TypeExpr::Set {
            equivalence: SemanticId::new(cursor.u128().map_err(corrupt)?),
            element: Box::new(decode_type_expr(cursor, depth + 1)?),
        }),
        5 => Ok(TypeExpr::Bag {
            equivalence: SemanticId::new(cursor.u128().map_err(corrupt)?),
            element: Box::new(decode_type_expr(cursor, depth + 1)?),
        }),
        6 => Ok(TypeExpr::Seq(Box::new(decode_type_expr(
            cursor,
            depth + 1,
        )?))),
        7 => Ok(TypeExpr::Map {
            key_equivalence: SemanticId::new(cursor.u128().map_err(corrupt)?),
            key: Box::new(decode_type_expr(cursor, depth + 1)?),
            value: Box::new(decode_type_expr(cursor, depth + 1)?),
        }),
        8 => Ok(TypeExpr::Var(TypeVar(cursor.u32().map_err(corrupt)?))),
        9 => Ok(TypeExpr::Mu {
            binder: TypeVar(cursor.u32().map_err(corrupt)?),
            body: Box::new(decode_type_expr(cursor, depth + 1)?),
        }),
        _ => Err(corrupt("unknown type expression tag")),
    }
}

fn encode_type_map(
    out: &mut impl crate::binary_codec::BinarySink,
    fields: &BTreeMap<SemanticId, TypeExpr>,
    depth: usize,
) -> Result<(), CodecError> {
    push_len(out, fields.len())?;
    for (id, ty) in fields {
        push_u128(out, id.raw());
        encode_type_expr(out, ty, depth)?;
    }
    Ok(())
}

fn decode_type_map(
    cursor: &mut impl BinarySource,
    depth: usize,
) -> Result<BTreeMap<SemanticId, TypeExpr>, DurabilityError> {
    let count = cursor.len().map_err(corrupt)?;
    let mut fields = BTreeMap::new();
    let mut previous = None;
    for _ in 0..count {
        let id = ordered_semantic_id(cursor, &mut previous, "type map not strictly sorted")?;
        fields.insert(id, decode_type_expr(cursor, depth)?);
    }
    Ok(fields)
}

fn encode_scalar(out: &mut impl crate::binary_codec::BinarySink, scalar: &ScalarType) {
    match scalar {
        ScalarType::Unit => out.push(0),
        ScalarType::Bool => out.push(1),
        ScalarType::I64 => out.push(2),
        ScalarType::F64 => out.push(3),
        ScalarType::Text => out.push(4),
        ScalarType::LiveEntityRef(entity_type) => {
            out.push(5);
            push_u128(out, entity_type.raw());
        }
        ScalarType::HistoricalEntityId(entity_type) => {
            out.push(6);
            push_u128(out, entity_type.raw());
        }
    }
}

fn decode_scalar(cursor: &mut impl BinarySource) -> Result<ScalarType, DurabilityError> {
    match cursor.u8().map_err(corrupt)? {
        0 => Ok(ScalarType::Unit),
        1 => Ok(ScalarType::Bool),
        2 => Ok(ScalarType::I64),
        3 => Ok(ScalarType::F64),
        4 => Ok(ScalarType::Text),
        5 => Ok(ScalarType::LiveEntityRef(SemanticId::new(
            cursor.u128().map_err(corrupt)?,
        ))),
        6 => Ok(ScalarType::HistoricalEntityId(SemanticId::new(
            cursor.u128().map_err(corrupt)?,
        ))),
        _ => Err(corrupt("unknown scalar type tag")),
    }
}
