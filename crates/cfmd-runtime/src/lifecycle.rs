use crate::plan::{
    ObjectContract, ReferenceContract,
};
use crate::{Error, ErrorKind, RelationId, Result, TypeId};

fn invalid(message: &'static str) -> Error {
    Error::new(ErrorKind::InvalidPlan, message)
}

pub(crate) fn schema_object_contract(
    schema: &kernel_schema::Schema,
    relation: RelationId,
) -> Result<ObjectContract> {
    let definition = schema
        .relation(relation.into())
        .ok_or_else(|| invalid("object relation does not exist in the source schema"))?;
    let object = schema
        .object(relation.into())
        .ok_or_else(|| invalid("relation has no authoritative object definition"))?;
    if !matches!(
        definition.semantics,
        kernel_schema::RelationSemantics::Set { .. }
    ) {
        return Err(invalid("object identity requires a Set relation"));
    }
    let columns = schema
        .relation_column_ids(relation.into())
        .ok_or_else(|| invalid("object relation has no stable column identities"))?;
    if columns.len() != definition.columns.len() {
        return Err(invalid("object relation column identity is incomplete"));
    }
    let identity_column = columns
        .iter()
        .position(|column| *column == object.identity_column)
        .ok_or_else(|| invalid("authoritative object identity column is missing"))?;
    let kind = object.entity_type;
    if definition.columns.get(identity_column)
        != Some(&kernel_schema::TypeExpr::Scalar(
            kernel_schema::ScalarType::HistoricalEntityId(kind),
        ))
    {
        return Err(invalid(
            "authoritative object identity has an incompatible type",
        ));
    }
    let mut references = Vec::new();
    for (column, (value, column_id)) in definition.columns.iter().zip(columns).enumerate() {
        if column == identity_column {
            continue;
        }
        let (target, optional) = match value {
            kernel_schema::TypeExpr::Scalar(kernel_schema::ScalarType::HistoricalEntityId(
                target,
            )) => (*target, false),
            kernel_schema::TypeExpr::Option(inner) => match inner.as_ref() {
                kernel_schema::TypeExpr::Scalar(kernel_schema::ScalarType::HistoricalEntityId(
                    target,
                )) => (*target, true),
                _ => continue,
            },
            _ => continue,
        };
        let field = schema.field(*column_id).ok_or_else(|| {
            invalid("historical object reference has no authoritative semantic field")
        })?;
        if field.owner != kind {
            return Err(invalid(
                "reference field owner differs from the source object type",
            ));
        }
        let valid = match (&field.value, optional) {
            (
                kernel_schema::TypeExpr::Scalar(kernel_schema::ScalarType::LiveEntityRef(live)),
                false,
            ) => *live == target,
            (kernel_schema::TypeExpr::Option(inner), true) => {
                matches!(inner.as_ref(), kernel_schema::TypeExpr::Scalar(kernel_schema::ScalarType::LiveEntityRef(live)) if *live == target)
            }
            _ => false,
        };
        if !valid {
            return Err(invalid(
                "historical object reference disagrees with the live field type",
            ));
        }
        references.push(ReferenceContract {
            column,
            field: crate::FieldId::new(column_id.raw()),
            target_type: TypeId::new(target.raw()),
            optional,
        });
    }
    Ok(ObjectContract {
        relation,
        entity_type: TypeId::new(kind.raw()),
        identity_column,
        identity_type: TypeId::new(kind.raw()),
        references,
    })
}

pub(crate) fn object_edge_columns(
    definition: &kernel_schema::RelationDef,
) -> Option<[(usize, kernel_types::SemanticId); 2]> {
    let [
        kernel_schema::TypeExpr::Scalar(kernel_schema::ScalarType::HistoricalEntityId(source)),
        kernel_schema::TypeExpr::Scalar(kernel_schema::ScalarType::HistoricalEntityId(target)),
        kernel_schema::TypeExpr::Scalar(kernel_schema::ScalarType::LiveEntityRef(source_live)),
        kernel_schema::TypeExpr::Scalar(kernel_schema::ScalarType::LiveEntityRef(target_live)),
    ] = definition.columns.as_slice()
    else {
        return None;
    };
    (source == source_live && target == target_live).then_some([(0, *source), (1, *target)])
}

