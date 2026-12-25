use crate::binary_codec::{
    BinarySink, BinarySource, Cursor, push_len, push_u32, push_u64, push_u128,
};
use crate::domain::{
    DurableCascadeModelOrigin, DurableCascadeOrigin, DurableCascadeRelationOrigin,
    DurableCascadeSetOrigin,
};
use crate::runtime::CodecError;
use kernel_types::{RevisionId, SchemaRevisionId, SemanticEnvId, SemanticId, SemanticRevision};

fn encode_indices(out: &mut impl BinarySink, values: &[u32]) -> Result<(), CodecError> {
    push_len(out, values.len())?;
    for &index in values {
        push_u32(out, index);
    }
    Ok(())
}

fn decode_indices(cursor: &mut impl BinarySource) -> Result<Vec<u32>, &'static str> {
    let count = cursor.len()?;
    let mut result = Vec::with_capacity(cursor.bounded_capacity(count));
    let mut previous = None;
    for _ in 0..count {
        let index = cursor.u32()?;
        if previous.is_some_and(|old| index <= old) {
            return Err("cascade selector indices are not strictly sorted");
        }
        previous = Some(index);
        result.push(index);
    }
    Ok(result)
}

fn encode_sets(
    out: &mut impl BinarySink,
    origins: &[DurableCascadeSetOrigin],
) -> Result<(), CodecError> {
    push_len(out, origins.len())?;
    for origin in origins {
        push_u32(out, origin.index);
        out.push(u8::from(origin.original_target_present));
        encode_indices(out, &origin.inserted)?;
        encode_indices(out, &origin.removed)?;
    }
    Ok(())
}

fn decode_sets(
    cursor: &mut impl BinarySource,
) -> Result<Vec<DurableCascadeSetOrigin>, &'static str> {
    let count = cursor.len()?;
    let mut origins = Vec::with_capacity(cursor.bounded_capacity(count));
    let mut previous = None;
    for _ in 0..count {
        let index = cursor.u32()?;
        if previous.is_some_and(|old| index <= old) {
            return Err("cascade set origins are not strictly sorted");
        }
        previous = Some(index);
        let original_target_present = match cursor.u8()? {
            0 => false,
            1 => true,
            _ => return Err("invalid cascade target presence bit"),
        };
        origins.push(DurableCascadeSetOrigin {
            index,
            original_target_present,
            inserted: decode_indices(cursor)?,
            removed: decode_indices(cursor)?,
        });
    }
    Ok(origins)
}

pub(crate) fn encode_origin(
    out: &mut impl BinarySink,
    origin: &DurableCascadeOrigin,
) -> Result<(), CodecError> {
    origin
        .validate_shape()
        .map_err(|_| CodecError::LengthOverflow)?;
    out.push(1);
    push_u64(out, origin.source_revision.raw());
    push_u64(out, origin.semantic_revision.schema.raw());
    push_u64(out, origin.semantic_revision.environment.raw());
    push_len(out, origin.relations.len())?;
    for relation in &origin.relations {
        push_u128(out, relation.relation.raw());
        push_u32(out, relation.removed_prefix);
        push_u32(out, relation.inserted_prefix);
    }
    let model = &origin.model;
    encode_sets(out, &model.carriers)?;
    encode_indices(out, &model.fields)?;
    encode_indices(out, &model.lifecycle_entities_inserted)?;
    encode_indices(out, &model.lifecycle_entities_removed)?;
    encode_indices(out, &model.lifecycle_roots_inserted)?;
    encode_indices(out, &model.lifecycle_roots_removed)?;
    encode_sets(out, &model.lifecycle_keeps_alive)?;
    Ok(())
}

pub(crate) fn decode_origin(
    cursor: &mut impl BinarySource,
) -> Result<DurableCascadeOrigin, &'static str> {
    if cursor.u8()? != 1 {
        return Err("invalid cascade origin format version");
    }
    let source_revision = RevisionId::new(cursor.u64()?);
    let semantic_revision = SemanticRevision::new(
        SchemaRevisionId::new(cursor.u64()?),
        SemanticEnvId::new(cursor.u64()?),
    );
    let count = cursor.len()?;
    let mut relations = Vec::with_capacity(cursor.bounded_capacity(count));
    let mut previous = None;
    for _ in 0..count {
        let relation = SemanticId::new(cursor.u128()?);
        if previous.is_some_and(|id| relation <= id) {
            return Err("cascade relation origins are not strictly sorted");
        }
        previous = Some(relation);
        relations.push(DurableCascadeRelationOrigin {
            relation,
            removed_prefix: cursor.u32()?,
            inserted_prefix: cursor.u32()?,
        });
    }
    let model = DurableCascadeModelOrigin {
        carriers: decode_sets(cursor)?,
        fields: decode_indices(cursor)?,
        lifecycle_entities_inserted: decode_indices(cursor)?,
        lifecycle_entities_removed: decode_indices(cursor)?,
        lifecycle_roots_inserted: decode_indices(cursor)?,
        lifecycle_roots_removed: decode_indices(cursor)?,
        lifecycle_keeps_alive: decode_sets(cursor)?,
    };
    let origin = DurableCascadeOrigin {
        source_revision,
        semantic_revision,
        relations,
        model,
    };
    origin.validate_shape()?;
    Ok(origin)
}

pub(crate) fn decode_exact(bytes: &[u8]) -> Result<DurableCascadeOrigin, &'static str> {
    let mut cursor = Cursor::new(bytes);
    let origin = decode_origin(&mut cursor)?;
    cursor.finish()?;
    Ok(origin)
}
