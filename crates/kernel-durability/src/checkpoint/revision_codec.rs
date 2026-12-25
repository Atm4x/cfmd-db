use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;
use std::sync::Arc;

use kernel_model::{Carrier, CarrierSemanticCoordinate};
use kernel_revision::Revision;
use kernel_schema::{
    AccessCapabilityDef, AccessRoleDef, CapabilityDef, ExactAggregateMeasureExpr,
    ExactAggregateRange, ExactMeasureConstraint, FieldDef, FieldRule, FiniteF64, ModelRuleExpr,
    ModuleDigest, ObjectDef, OrphanPolicyDef, OwnedRelationshipDef, PermissionCoordinate,
    RelationDef, RelationSemantics, RuleOrderComparison, RuleValueExpr, Schema, SchemaAccess,
    SemanticContext, SemanticEnvironment, SemanticRuleExpr, Symbol, TextPattern,
};
use kernel_semantics::SemanticRegistry;
use kernel_types::{RevisionId, SchemaRevisionId, SemanticEnvId, SemanticId, StableRowHandle};

use crate::binary_codec::{
    BinarySink, BinarySource, CountingBinarySink, Cursor, ReadBinarySource, StreamingBinarySink,
    push_bytes, push_len, push_u16, push_u64, push_u128,
};
use crate::runtime::{CodecError, DurabilityError};

use super::semantic_codec::{
    decode_semantic_ids, decode_structural_equivalence, decode_structural_ordering,
    decode_symbol_kind, encode_semantic_ids, encode_structural_equivalence,
    encode_structural_ordering, encode_symbol_kind, ordered_semantic_id,
};
use super::state_codec::{decode_state, decode_type_expr, encode_state, encode_type_expr};

pub(crate) const CHECKPOINT_CODEC_VERSION: u16 = 3;

pub(crate) fn encode_revision(revision: &Revision) -> Result<Vec<u8>, CodecError> {
    let mut out = Vec::new();
    encode_revision_into(&mut out, revision)?;
    Ok(out)
}

pub(crate) fn encoded_revision_len(revision: &Revision) -> Result<u64, CodecError> {
    let mut sink = CountingBinarySink::default();
    encode_revision_into(&mut sink, revision)?;
    sink.len()
}

pub(crate) fn stream_revision(
    revision: &Revision,
    emit: &mut dyn FnMut(&[u8]) -> Result<(), DurabilityError>,
) -> Result<(), DurabilityError> {
    let mut sink = StreamingBinarySink::new(emit);
    encode_revision_into(&mut sink, revision)?;
    sink.finish()
}

/// Canonical v3 checkpoint encoding without constructing a full Revision or a
/// second row payload. Rows are borrowed from a pinned Physical cursor; B1
/// handles and Carrier metadata are consumed in exactly the same rank order.
/// The independent source-native decoder validates this stream on recovery.
pub fn stream_source_native_revision457(
    id: RevisionId,
    context: &SemanticContext,
    non_relation: kernel_model::ModelNonRelationView<'_>,
    source: &dyn crate::store::SourceIssuedCheckpointLineage457,
    emit: &mut dyn FnMut(&[u8]) -> Result<(), DurabilityError>,
) -> Result<(), DurabilityError> {
    use super::state_codec::encode_non_relation_view457;
    if source.source_revision() != id || source.semantic_context() != context {
        return Err(DurabilityError::Protocol {
            offset: 0,
            reason: "Physical checkpoint source does not bind semantic head",
        });
    }
    let mut sink = StreamingBinarySink::new(emit);
    push_u16(&mut sink, CHECKPOINT_CODEC_VERSION);
    push_u64(&mut sink, id.raw());
    encode_context(&mut sink, context)?;
    encode_non_relation_view457(&mut sink, non_relation)?;
    let relations: Vec<_> = context.schema.relations().map(|r| r.id).collect();
    push_len(&mut sink, relations.len())?;
    for &relation in &relations {
        push_u128(&mut sink, relation.raw());
        let mut expected = 0usize;
        source.visit_handles(relation, &mut |_| {
            expected = expected
                .checked_add(1)
                .ok_or(DurabilityError::PayloadTooLarge)?;
            Ok(())
        })?;
        push_len(&mut sink, expected)?;
        let mut actual = 0usize;
        source.visit_occurrences(relation, &mut |handle, row| {
            actual = actual
                .checked_add(1)
                .ok_or(DurabilityError::PayloadTooLarge)?;
            if actual > expected {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "Physical checkpoint rows exceed B1 count",
                });
            }
            let _ = handle; // B1 order is independently checked below for lineage.
            push_len(&mut sink, row.len())?;
            for value in row {
                crate::binary_codec::encode_value(&mut sink, value, 0)?;
            }
            Ok(())
        })?;
        if actual != expected {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "Physical checkpoint rows differ from B1 count",
            });
        }
    }
    // Every rowless relation is Carrier-owned: an explicit empty sequence is
    // still recorded for an empty relation. Never assume a legacy v1 origin.
    push_len(&mut sink, relations.len())?;
    for &relation in &relations {
        push_u128(&mut sink, relation.raw());
        let mut expected = 0usize;
        source.visit_handles(relation, &mut |_| {
            expected = expected
                .checked_add(1)
                .ok_or(DurabilityError::PayloadTooLarge)?;
            Ok(())
        })?;
        push_len(&mut sink, expected)?;
        let mut rank = 0usize;
        source.visit_carrier_lineage457(relation, &mut |handle, birth, coordinates| {
            if birth > id || rank == expected {
                return Err(DurabilityError::Protocol {
                    offset: 0,
                    reason: "Carrier lineage beyond checkpoint epoch or count",
                });
            }
            // Ordering is part of the source-issued lineage capability. The
            // independent checkpoint decoder rechecks every encoded handle
            // against the separately pinned B1 cursor before admission.
            push_u64(&mut sink, birth.raw());
            push_u64(
                &mut sink,
                u64::try_from(handle.slot).map_err(|_| DurabilityError::PayloadTooLarge)?,
            );
            push_u64(&mut sink, handle.generation);
            push_len(&mut sink, coordinates.len())?;
            for coordinate in coordinates {
                push_u128(&mut sink, coordinate.coordinate().raw());
                push_u128(&mut sink, coordinate.equivalence().raw());
                push_bytes(&mut sink, coordinate.key())?;
            }
            rank += 1;
            Ok(())
        })?;
        if rank != expected {
            return Err(DurabilityError::Protocol {
                offset: 0,
                reason: "Carrier lineage cardinality differs from Physical",
            });
        }
    }
    sink.finish()
}

pub(crate) fn encode_revision_into(
    out: &mut impl BinarySink,
    revision: &Revision,
) -> Result<(), CodecError> {
    push_u16(out, CHECKPOINT_CODEC_VERSION);
    push_u64(out, revision.id().raw());
    encode_context(out, revision.semantic_context())?;
    encode_state(out, revision.state())?;
    encode_carrier_relation_roots(out, revision)?;
    Ok(())
}

pub(crate) fn decode_revision(
    bytes: &[u8],
    registry: &SemanticRegistry,
) -> Result<Revision, DurabilityError> {
    let mut cursor = Cursor::new(bytes);
    decode_revision_from_cursor(&mut cursor, registry, None)
}

pub(crate) fn decode_revision_from_reader(
    reader: &mut dyn Read,
    len: u64,
    registry: &SemanticRegistry,
) -> Result<Revision, DurabilityError> {
    let mut cursor = ReadBinarySource::new(reader, len);
    decode_revision_from_cursor(&mut cursor, registry, None)
}

pub(crate) fn decode_revision_from_reader1074(
    reader: &mut dyn Read,
    len: u64,
    registry: &SemanticRegistry,
    metadata: &crate::metadata::DurableStoreMetadata,
) -> Result<Revision, DurabilityError> {
    let mut cursor = ReadBinarySource::new(reader, len);
    let receipts = super::compact_native1074::ReceiptIndex1074::new(&metadata.revision_effects)?;
    decode_revision_from_cursor(&mut cursor, registry, Some(&receipts))
}

fn decode_revision_from_cursor(
    cursor: &mut impl BinarySource,
    registry: &SemanticRegistry,
    receipts: Option<&super::compact_native1074::ReceiptIndex1074<'_>>,
) -> Result<Revision, DurabilityError> {
    let version = cursor.u16().map_err(corrupt)?;
    if version != CHECKPOINT_CODEC_VERSION && version != super::compact_native1074::VERSION1074 {
        return Err(corrupt("unsupported checkpoint codec version"));
    }
    let revision_id = RevisionId::new(cursor.u64().map_err(corrupt)?);
    let context = decode_context(cursor, version.min(CHECKPOINT_CODEC_VERSION))?;
    if version == super::compact_native1074::VERSION1074 {
        return super::compact_native1074::full1074(
            cursor,
            revision_id,
            context,
            registry,
            receipts
                .ok_or_else(|| corrupt("compact checkpoint requires pinned causal metadata"))?,
        );
    }
    let mut state = decode_state(cursor)?;
    decode_carrier_relation_roots(cursor, revision_id, &mut state)?;
    cursor.finish().map_err(corrupt)?;
    Revision::build(revision_id, &context, registry, state)
        .map_err(|_| corrupt("checkpoint revision validation failed"))
}

/// Compare a canonical checkpoint frame with the already admitted immutable
/// native checkpoint. No full Revision or relation payload is constructed.
pub(crate) fn verify_pinned_rowless_frame1028(
    bytes: &[u8],
    semantic: &kernel_revision::RowlessRevisionCandidate,
    source: &dyn crate::store::SourceIssuedCheckpointRows,
) -> Result<(), DurabilityError> {
    use super::state_codec::encode_non_relation_view457;
    struct Match<'a, 'b> {
        cursor: &'a mut Cursor<'b>,
        equal: bool,
    }
    impl BinarySink for Match<'_, '_> {
        fn push(&mut self, byte: u8) {
            self.extend_from_slice(&[byte]);
        }
        fn extend_from_slice(&mut self, bytes: &[u8]) {
            self.equal &= self
                .cursor
                .take(bytes.len())
                .is_ok_and(|part| part == bytes);
        }
    }
    fn compare(
        cursor: &mut Cursor<'_>,
        encode: impl FnOnce(&mut Match<'_, '_>) -> Result<(), CodecError>,
    ) -> Result<(), DurabilityError> {
        let mut sink = Match {
            cursor,
            equal: true,
        };
        encode(&mut sink)?;
        if !sink.equal {
            return Err(corrupt(
                "native checkpoint frame differs from pinned canonical source",
            ));
        }
        Ok(())
    }
    let id = semantic.id();
    let context = semantic.semantic_context();
    if source.source_revision() != id || source.semantic_context() != context {
        return Err(corrupt(
            "native checkpoint frame has a different pinned owner",
        ));
    }
    let mut cursor = Cursor::new(bytes);
    compare(&mut cursor, |sink| {
        push_u16(sink, CHECKPOINT_CODEC_VERSION);
        push_u64(sink, id.raw());
        encode_context(sink, context)?;
        encode_non_relation_view457(sink, semantic.non_relation_view())
    })?;
    let mut counts = BTreeMap::new();
    let mut previous = None;
    for _ in 0..cursor.len().map_err(corrupt)? {
        let relation = ordered_semantic_id(
            &mut cursor,
            &mut previous,
            "native checkpoint frame relations not strictly sorted",
        )?;
        if context.schema.relation(relation).is_none() {
            return Err(corrupt("native checkpoint frame has undefined relation"));
        }
        let count = cursor.len().map_err(corrupt)?;
        let mut seen = 0;
        source.visit_occurrences(relation, &mut |_, row| {
            if seen == count {
                return Err(corrupt("native checkpoint frame omits physical row"));
            }
            compare(&mut cursor, |sink| {
                push_len(sink, row.len())?;
                for value in row {
                    crate::binary_codec::encode_value(sink, value, 0)?;
                }
                Ok(())
            })?;
            seen += 1;
            Ok(())
        })?;
        if seen != count {
            return Err(corrupt("native checkpoint frame has extra row"));
        }
        counts.insert(relation, count);
    }
    for relation in context.schema.relations() {
        if !counts.contains_key(&relation.id) {
            source.visit_occurrences(relation.id, &mut |_, _| {
                Err(corrupt(
                    "native checkpoint frame omits nonempty physical relation",
                ))
            })?;
        }
    }
    let mut previous = None;
    for _ in 0..cursor.len().map_err(corrupt)? {
        let relation = ordered_semantic_id(
            &mut cursor,
            &mut previous,
            "native checkpoint frame Carrier relations not strictly sorted",
        )?;
        let count = cursor.len().map_err(corrupt)?;
        if counts.remove(&relation) != Some(count) {
            return Err(corrupt("native checkpoint frame Carrier count mismatch"));
        }
        let mut seen = 0;
        source.visit_handles(relation, &mut |handle| {
            if seen == count {
                return Err(corrupt("native checkpoint frame omits physical handle"));
            }
            let birth = RevisionId::new(cursor.u64().map_err(corrupt)?);
            let slot = usize::try_from(cursor.u64().map_err(corrupt)?)
                .map_err(|_| corrupt("native checkpoint frame Carrier slot overflow"))?;
            let generation = cursor.u64().map_err(corrupt)?;
            if birth > id || slot != handle.slot || generation != handle.generation {
                return Err(corrupt("native checkpoint frame Carrier identity mismatch"));
            }
            for _ in 0..cursor.len().map_err(corrupt)? {
                let _ = cursor.u128().map_err(corrupt)?;
                let _ = cursor.u128().map_err(corrupt)?;
                let key_len = cursor.len().map_err(corrupt)?;
                cursor.take(key_len).map_err(corrupt)?;
            }
            seen += 1;
            Ok(())
        })?;
        if seen != count {
            return Err(corrupt("native checkpoint frame has extra handle"));
        }
    }
    // Canonical row-only relations have implicit rank handles. This is the
    // existing representation, not a reconstruction or a serving fallback.
    for (relation, count) in counts {
        let mut seen = 0;
        source.visit_handles(relation, &mut |handle| {
            if seen == count || handle.slot != seen || handle.generation != 0 {
                return Err(corrupt(
                    "native checkpoint frame lacks explicit Carrier lineage",
                ));
            }
            seen += 1;
            Ok(())
        })?;
        if seen != count {
            return Err(corrupt(
                "native checkpoint frame implicit handle count mismatch",
            ));
        }
    }
    cursor.finish().map_err(corrupt)
}

fn encode_carrier_relation_roots(
    out: &mut impl BinarySink,
    revision: &Revision,
) -> Result<(), CodecError> {
    let carrier_relations = revision
        .semantic_context()
        .schema
        .relations()
        .filter_map(|definition| {
            revision
                .state()
                .model
                .relations
                .get_shared(&definition.id)
                .filter(|rows| rows.is_carrier_owned())
                .map(|rows| (definition.id, rows))
        })
        .collect::<Vec<_>>();
    push_len(out, carrier_relations.len())?;
    for (relation, rows) in carrier_relations {
        push_u128(out, relation.raw());
        push_len(out, rows.len())?;
        for position in 0..rows.len() {
            let carrier = rows
                .carrier_at(position)
                .ok_or(CodecError::LengthOverflow)?;
            push_u64(out, carrier.source_revision().raw());
            push_u64(
                out,
                u64::try_from(carrier.occurrence().slot).map_err(|_| CodecError::LengthOverflow)?,
            );
            push_u64(out, carrier.occurrence().generation);
            push_len(out, carrier.semantic_coordinates().len())?;
            for coordinate in carrier.semantic_coordinates() {
                push_u128(out, coordinate.coordinate().raw());
                push_u128(out, coordinate.equivalence().raw());
                push_bytes(out, coordinate.key())?;
            }
        }
    }
    Ok(())
}

fn decode_carrier_relation_roots(
    cursor: &mut impl BinarySource,
    revision_id: RevisionId,
    state: &mut kernel_model::DatabaseState,
) -> Result<(), DurabilityError> {
    let relation_count = cursor.len().map_err(corrupt)?;
    for _ in 0..relation_count {
        let relation = SemanticId::new(cursor.u128().map_err(corrupt)?);
        let row_count = cursor.len().map_err(corrupt)?;
        let rows = state
            .model
            .relations
            .remove(&relation)
            .ok_or_else(|| corrupt("checkpoint Carrier relation missing logical rows"))?
            .into_unique_materialized_rows()
            .map_err(|_| corrupt("checkpoint Carrier rows are not uniquely owned"))?;
        if rows.len() != row_count {
            return Err(corrupt("checkpoint Carrier row count mismatch"));
        }
        let mut carriers = Vec::with_capacity(row_count);
        for row in rows {
            let source_revision = RevisionId::new(cursor.u64().map_err(corrupt)?);
            let slot = usize::try_from(cursor.u64().map_err(corrupt)?)
                .map_err(|_| corrupt("checkpoint Carrier slot overflow"))?;
            let generation = cursor.u64().map_err(corrupt)?;
            let coordinate_count = cursor.len().map_err(corrupt)?;
            let mut coordinates = Vec::with_capacity(coordinate_count);
            for _ in 0..coordinate_count {
                let coordinate = SemanticId::new(cursor.u128().map_err(corrupt)?);
                let equivalence = SemanticId::new(cursor.u128().map_err(corrupt)?);
                let key_len = cursor.len().map_err(corrupt)?;
                let key = cursor.take_owned(key_len).map_err(corrupt)?;
                coordinates.push(CarrierSemanticCoordinate::new(coordinate, equivalence, key));
            }
            carriers.push(Arc::new(Carrier::new_relation_occurrence(
                relation,
                Arc::new(row),
                source_revision,
                StableRowHandle { slot, generation },
                Arc::<[CarrierSemanticCoordinate]>::from(coordinates),
            )));
        }
        if !state.model.relations.insert_carriers(relation, carriers) {
            return Err(corrupt("checkpoint Carrier relation binding failed"));
        }
    }
    let _ = revision_id;
    Ok(())
}

fn corrupt(reason: &'static str) -> DurabilityError {
    DurabilityError::Corruption { offset: 0, reason }
}

#[allow(
    clippy::too_many_lines,
    reason = "Keep the complete operator or protocol case analysis together."
)]
/// The minimum mandatory bytes of one existing codec entry; checked before
/// walking or reserving any section. No alternate schema wire format.
fn bounded_schema_count1374<T>(
    out: &impl BinarySink,
    mut items: impl Iterator<Item = T>,
    min: usize,
) -> Result<usize, CodecError> {
    let max = out
        .remaining_bytes1374()
        .map_or(usize::MAX, |remaining| remaining.saturating_sub(4) / min);
    items.try_fold(0usize, |n, _| {
        n.checked_add(1)
            .filter(|n| *n <= max)
            .ok_or(CodecError::CollectionTooLarge)
    })
}
fn push_schema_count1374(
    out: &mut impl BinarySink,
    n: usize,
    min: usize,
) -> Result<(), CodecError> {
    if out.remaining_bytes1374().is_some_and(|remaining| {
        n.checked_mul(min)
            .and_then(|bytes| bytes.checked_add(4))
            .is_none_or(|required| required > remaining)
    }) {
        return Err(CodecError::CollectionTooLarge);
    }
    push_len(out, n)
}

pub(crate) fn encode_context(
    out: &mut impl crate::binary_codec::BinarySink,
    context: &SemanticContext,
) -> Result<(), CodecError> {
    let schema = &context.schema;
    push_u64(out, schema.revision.raw());

    let symbols = schema.symbols();
    push_schema_count1374(out, symbols.len(), 21)?;
    for symbol in symbols {
        push_u128(out, symbol.id.raw());
        out.push(encode_symbol_kind(symbol.kind));
        push_bytes(out, symbol.presentation_name.as_bytes())?;
    }

    let types = schema.type_definitions();
    push_schema_count1374(out, types.len(), 17)?;
    for (id, definition) in types {
        push_u128(out, id.raw());
        encode_type_expr(out, definition, 0)?;
    }

    let capabilities = schema.capabilities();
    push_schema_count1374(out, capabilities.len(), 20)?;
    for capability in capabilities {
        push_u128(out, capability.id.raw());
        push_len(out, capability.required_fields.len())?;
        for (field, ty) in &capability.required_fields {
            push_u128(out, field.raw());
            encode_type_expr(out, ty, 0)?;
        }
    }

    let fields = schema.fields();
    push_schema_count1374(out, fields.len(), 33)?;
    for field in fields {
        push_u128(out, field.id.raw());
        push_u128(out, field.owner.raw());
        encode_type_expr(out, &field.value, 0)?;
    }

    let field_rules = schema.all_field_rules();
    push_schema_count1374(
        out,
        bounded_schema_count1374(out, schema.all_field_rules(), 17)?,
        17,
    )?;
    for (field, rule) in field_rules {
        push_u128(out, field.raw());
        encode_field_rule(out, rule)?;
    }

    let entity_rules = schema.all_entity_rules();
    push_schema_count1374(
        out,
        bounded_schema_count1374(out, schema.all_entity_rules(), 17)?,
        17,
    )?;
    for (owner, rule) in entity_rules {
        push_u128(out, owner.raw());
        encode_semantic_rule_expr(out, rule, 0)?;
    }

    let relations = schema.relations();
    push_schema_count1374(out, relations.len(), 25)?;
    for relation in relations {
        push_u128(out, relation.id.raw());
        let column_ids = schema
            .relation_column_ids(relation.id)
            .ok_or(CodecError::LengthOverflow)?;
        push_len(out, relation.columns.len())?;
        for (column_id, column) in column_ids.iter().zip(&relation.columns) {
            push_u128(out, column_id.raw());
            encode_type_expr(out, column, 0)?;
        }
        match &relation.semantics {
            RelationSemantics::Set {
                column_equivalences,
            } => {
                out.push(0);
                encode_semantic_ids(out, column_equivalences)?;
            }
            RelationSemantics::Bag {
                column_equivalences,
            } => {
                out.push(1);
                encode_semantic_ids(out, column_equivalences)?;
            }
        }
    }

    encode_schema_access(out, schema.schema_access())?;

    let owned_relationships = schema.owned_relationships();
    push_schema_count1374(out, owned_relationships.len(), 49)?;
    for definition in owned_relationships {
        out.check_budget1369()?;
        push_u128(out, definition.relation.raw());
        push_u128(out, definition.target_relation.raw());
        push_u128(out, definition.target_column.raw());
        out.push(match definition.orphan_policy {
            OrphanPolicyDef::Keep => 0,
            OrphanPolicyDef::DeleteIfUnowned => 1,
        });
    }

    let objects = schema.objects();
    push_schema_count1374(out, objects.len(), 48)?;
    for definition in objects {
        out.check_budget1369()?;
        push_u128(out, definition.relation.raw());
        push_u128(out, definition.entity_type.raw());
        push_u128(out, definition.identity_column.raw());
    }

    push_schema_count1374(out, schema.model_rules().len(), 1)?;
    for rule in schema.model_rules() {
        match rule {
            ModelRuleExpr::RelationExactMeasure { constraint } => {
                out.push(0);
                encode_exact_measure_constraint(out, constraint)?;
            }
            ModelRuleExpr::RelationGroupedExactMeasure {
                group_columns,
                group_equivalences,
                constraint,
            } => {
                out.push(1);
                encode_semantic_ids(out, group_columns)?;
                encode_semantic_ids(out, group_equivalences)?;
                encode_exact_measure_constraint(out, constraint)?;
            }
        }
    }

    let relation_column_rules = schema.all_relation_column_rules();
    push_schema_count1374(
        out,
        bounded_schema_count1374(out, schema.all_relation_column_rules(), 33)?,
        33,
    )?;
    for ((relation, column), rule) in relation_column_rules {
        push_u128(out, relation.raw());
        push_u128(out, column.raw());
        encode_field_rule(out, rule)?;
    }

    let structural = schema.structural_equivalences();
    push_schema_count1374(out, structural.len(), 17)?;
    for (id, definition) in structural {
        push_u128(out, id.raw());
        encode_structural_equivalence(out, definition)?;
    }

    let orderings = schema.structural_orderings();
    push_schema_count1374(out, orderings.len(), 17)?;
    for (id, definition) in orderings {
        push_u128(out, id.raw());
        encode_structural_ordering(out, definition)?;
    }

    let inclusions = schema.inclusions();
    push_schema_count1374(out, inclusions.len(), 32)?;
    for (subtype, supertype) in inclusions {
        out.check_budget1369()?;
        push_u128(out, subtype.raw());
        push_u128(out, supertype.raw());
    }

    push_u64(out, context.environment.revision.raw());
    let modules = context.environment.modules();
    push_schema_count1374(out, modules.len(), 48)?;
    for (id, digest) in modules {
        out.check_budget1369()?;
        push_u128(out, id.raw());
        out.extend_from_slice(&digest.0);
    }
    out.check_budget1369()
}

pub(crate) fn decode_context(
    cursor: &mut impl BinarySource,
    version: u16,
) -> Result<SemanticContext, DurabilityError> {
    if version != CHECKPOINT_CODEC_VERSION {
        return Err(corrupt("unsupported semantic-context codec version"));
    }
    let mut schema = Schema::new(SchemaRevisionId::new(cursor.u64().map_err(corrupt)?));
    decode_symbols(cursor, &mut schema)?;
    decode_types(cursor, &mut schema)?;
    decode_capabilities(cursor, &mut schema)?;
    decode_fields(cursor, &mut schema)?;
    decode_field_rules(cursor, &mut schema)?;
    let pending_entity_rules = decode_entity_rules(cursor)?;
    decode_relations(cursor, &mut schema)?;
    decode_schema_access(cursor, &mut schema)?;
    decode_owned_relationships(cursor, &mut schema)?;
    decode_objects(cursor, &mut schema)?;
    decode_model_rules(cursor, &mut schema)?;
    decode_relation_column_rules(cursor, &mut schema)?;
    decode_structural_equivalences(cursor, &mut schema)?;
    decode_structural_orderings(cursor, &mut schema)?;
    decode_inclusions(cursor, &mut schema)?;
    // The serialized rule section precedes the inclusion section. Validate
    // field ownership only after the complete subtype graph is available.
    for (owner, rule) in pending_entity_rules {
        schema
            .add_entity_rule(owner, rule)
            .map_err(|_| corrupt("invalid checkpoint entity rule"))?;
    }
    let environment = decode_environment(cursor)?;
    Ok(SemanticContext {
        schema,
        environment,
    })
}

fn encode_permission_coordinate(out: &mut impl BinarySink, permission: PermissionCoordinate) {
    match permission {
        PermissionCoordinate::ModelRead => out.push(0),
        PermissionCoordinate::ReadRelation { relation } => {
            out.push(2);
            push_u128(out, relation.raw());
        }
        PermissionCoordinate::ReadField { relation, column } => {
            out.push(3);
            push_u128(out, relation.raw());
            push_u128(out, column.raw());
        }
        PermissionCoordinate::HistoricalRead => out.push(4),
        PermissionCoordinate::HistoryRead => out.push(5),
        PermissionCoordinate::Watch => out.push(6),
        PermissionCoordinate::WriteRelation { relation } => {
            out.push(7);
            push_u128(out, relation.raw());
        }
        PermissionCoordinate::WriteField { relation, column } => {
            out.push(8);
            push_u128(out, relation.raw());
            push_u128(out, column.raw());
        }
        PermissionCoordinate::CreateObject { relation } => {
            out.push(9);
            push_u128(out, relation.raw());
        }
        PermissionCoordinate::DeleteObject { relation } => {
            out.push(10);
            push_u128(out, relation.raw());
        }
        PermissionCoordinate::AttachRelationship { relation } => {
            out.push(11);
            push_u128(out, relation.raw());
        }
        PermissionCoordinate::DetachRelationship { relation } => {
            out.push(12);
            push_u128(out, relation.raw());
        }
        PermissionCoordinate::MoveRelationship { relation } => {
            out.push(13);
            push_u128(out, relation.raw());
        }
        PermissionCoordinate::WriteCarrierPresence { carrier } => {
            out.push(14);
            push_u128(out, carrier.raw());
        }
        PermissionCoordinate::WriteCarrierMember { carrier, member } => {
            out.push(15);
            push_u128(out, carrier.raw());
            push_u128(out, member.raw());
        }
        PermissionCoordinate::WriteLifecycleEntity { entity } => {
            out.push(16);
            push_u128(out, entity.raw());
        }
        PermissionCoordinate::WriteLifecycleRoot { entity } => {
            out.push(17);
            push_u128(out, entity.raw());
        }
        PermissionCoordinate::WriteKeepsAlivePresence { parent } => {
            out.push(18);
            push_u128(out, parent.raw());
        }
        PermissionCoordinate::WriteKeepsAliveEdge { parent, child } => {
            out.push(19);
            push_u128(out, parent.raw());
            push_u128(out, child.raw());
        }
    }
}

fn decode_permission_coordinate(
    cursor: &mut impl BinarySource,
) -> Result<PermissionCoordinate, DurabilityError> {
    fn id(cursor: &mut impl BinarySource) -> Result<SemanticId, DurabilityError> {
        cursor.u128().map(SemanticId::new).map_err(corrupt)
    }
    Ok(match cursor.u8().map_err(corrupt)? {
        0 => PermissionCoordinate::ModelRead,
        1 => return Err(corrupt("retired schema-control permission tag")),
        2 => PermissionCoordinate::ReadRelation {
            relation: id(cursor)?,
        },
        3 => PermissionCoordinate::ReadField {
            relation: id(cursor)?,
            column: id(cursor)?,
        },
        4 => PermissionCoordinate::HistoricalRead,
        5 => PermissionCoordinate::HistoryRead,
        6 => PermissionCoordinate::Watch,
        7 => PermissionCoordinate::WriteRelation {
            relation: id(cursor)?,
        },
        8 => PermissionCoordinate::WriteField {
            relation: id(cursor)?,
            column: id(cursor)?,
        },
        9 => PermissionCoordinate::CreateObject {
            relation: id(cursor)?,
        },
        10 => PermissionCoordinate::DeleteObject {
            relation: id(cursor)?,
        },
        11 => PermissionCoordinate::AttachRelationship {
            relation: id(cursor)?,
        },
        12 => PermissionCoordinate::DetachRelationship {
            relation: id(cursor)?,
        },
        13 => PermissionCoordinate::MoveRelationship {
            relation: id(cursor)?,
        },
        14 => PermissionCoordinate::WriteCarrierPresence {
            carrier: id(cursor)?,
        },
        15 => PermissionCoordinate::WriteCarrierMember {
            carrier: id(cursor)?,
            member: id(cursor)?,
        },
        16 => PermissionCoordinate::WriteLifecycleEntity {
            entity: id(cursor)?,
        },
        17 => PermissionCoordinate::WriteLifecycleRoot {
            entity: id(cursor)?,
        },
        18 => PermissionCoordinate::WriteKeepsAlivePresence {
            parent: id(cursor)?,
        },
        19 => PermissionCoordinate::WriteKeepsAliveEdge {
            parent: id(cursor)?,
            child: id(cursor)?,
        },
        _ => return Err(corrupt("unknown authorization permission coordinate tag")),
    })
}

fn decode_owned_relationships(
    cursor: &mut impl BinarySource,
    schema: &mut Schema,
) -> Result<(), DurabilityError> {
    let count = cursor.len().map_err(corrupt)?;
    for _ in 0..count {
        let relation = SemanticId::new(cursor.u128().map_err(corrupt)?);
        let target_relation = SemanticId::new(cursor.u128().map_err(corrupt)?);
        let target_column = SemanticId::new(cursor.u128().map_err(corrupt)?);
        let orphan_policy = match cursor.u8().map_err(corrupt)? {
            0 => OrphanPolicyDef::Keep,
            1 => OrphanPolicyDef::DeleteIfUnowned,
            _ => return Err(corrupt("invalid owned relationship orphan policy")),
        };
        schema
            .define_owned_relationship(OwnedRelationshipDef {
                relation,
                target_relation,
                target_column,
                orphan_policy,
            })
            .map_err(|_| corrupt("invalid owned relationship schema"))?;
    }
    Ok(())
}

fn decode_objects(
    cursor: &mut impl BinarySource,
    schema: &mut Schema,
) -> Result<(), DurabilityError> {
    let count = cursor.len().map_err(corrupt)?;
    for _ in 0..count {
        schema
            .define_object(ObjectDef {
                relation: SemanticId::new(cursor.u128().map_err(corrupt)?),
                entity_type: SemanticId::new(cursor.u128().map_err(corrupt)?),
                identity_column: SemanticId::new(cursor.u128().map_err(corrupt)?),
            })
            .map_err(|_| corrupt("invalid object identity schema"))?;
    }
    Ok(())
}

fn encode_schema_access(
    out: &mut impl BinarySink,
    policy: &SchemaAccess,
) -> Result<(), CodecError> {
    push_len(out, policy.capabilities.len())?;
    for capability in policy.capabilities.values() {
        push_u128(out, capability.id.raw());
        push_len(out, capability.permissions.len())?;
        for permission in &capability.permissions {
            encode_permission_coordinate(out, *permission);
        }
    }
    push_len(out, policy.roles.len())?;
    for role in policy.roles.values() {
        push_u128(out, role.id.raw());
        for set in [&role.capabilities, &role.includes] {
            push_schema_count1374(out, set.len(), 16)?;
            for id in set {
                push_u128(out, id.raw());
                out.check_budget1369()?;
            }
        }
    }
    Ok(())
}

fn decode_schema_access(
    cursor: &mut impl BinarySource,
    schema: &mut Schema,
) -> Result<(), DurabilityError> {
    let capability_count = cursor.len().map_err(corrupt)?;
    let mut capabilities = BTreeMap::new();
    let mut previous = None;
    for _ in 0..capability_count {
        let id = ordered_semantic_id(
            cursor,
            &mut previous,
            "authorization capabilities not strictly sorted",
        )?;
        let permission_count = cursor.len().map_err(corrupt)?;
        let mut permissions = BTreeSet::new();
        for _ in 0..permission_count {
            permissions.insert(decode_permission_coordinate(cursor)?);
        }
        capabilities.insert(id, AccessCapabilityDef { id, permissions });
    }
    let role_count = cursor.len().map_err(corrupt)?;
    let mut roles = BTreeMap::new();
    previous = None;
    for _ in 0..role_count {
        let id = ordered_semantic_id(
            cursor,
            &mut previous,
            "authorization roles not strictly sorted",
        )?;
        roles.insert(
            id,
            AccessRoleDef {
                id,
                capabilities: decode_semantic_ids(cursor)?.into_iter().collect(),
                includes: decode_semantic_ids(cursor)?.into_iter().collect(),
            },
        );
    }
    schema
        .set_schema_access(SchemaAccess {
            capabilities,
            roles,
        })
        .map_err(|_| corrupt("invalid checkpoint schema access"))
}

fn decode_model_rules(
    cursor: &mut impl BinarySource,
    schema: &mut Schema,
) -> Result<(), DurabilityError> {
    let count = cursor.len().map_err(corrupt)?;
    for _ in 0..count {
        let rule = match cursor.u8().map_err(corrupt)? {
            0 => ModelRuleExpr::RelationExactMeasure {
                constraint: decode_exact_measure_constraint(cursor)?,
            },
            1 => ModelRuleExpr::RelationGroupedExactMeasure {
                group_columns: decode_semantic_ids(cursor)?,
                group_equivalences: decode_semantic_ids(cursor)?,
                constraint: decode_exact_measure_constraint(cursor)?,
            },
            _ => return Err(corrupt("unknown model rule tag")),
        };
        schema
            .add_model_rule(rule)
            .map_err(|_| corrupt("invalid checkpoint model rule"))?;
    }
    Ok(())
}

fn encode_exact_measure_constraint(
    out: &mut impl BinarySink,
    constraint: &ExactMeasureConstraint,
) -> Result<(), CodecError> {
    match constraint {
        ExactMeasureConstraint::Range { measure, range } => {
            out.push(0);
            encode_exact_aggregate_measure(out, measure)?;
            match range {
                ExactAggregateRange::Count { min, max } => {
                    out.push(0);
                    push_u64(out, *min);
                    match max {
                        Some(max) => {
                            out.push(1);
                            push_u64(out, *max);
                        }
                        None => out.push(0),
                    }
                }
                ExactAggregateRange::F64Sum { min, max } => {
                    out.push(1);
                    encode_optional_finite_f64(out, *min);
                    encode_optional_finite_f64(out, *max);
                }
                ExactAggregateRange::OrderedStatistic { min, max } => {
                    out.push(2);
                    encode_optional_ordered_statistic_bound(out, min.as_ref())?;
                    encode_optional_ordered_statistic_bound(out, max.as_ref())?;
                }
            }
        }
        ExactMeasureConstraint::Compare {
            left,
            right,
            comparison,
        } => {
            out.push(1);
            encode_exact_aggregate_measure(out, left)?;
            encode_exact_aggregate_measure(out, right)?;
            out.push(match comparison {
                RuleOrderComparison::Less => 0,
                RuleOrderComparison::LessOrEqual => 1,
                RuleOrderComparison::Greater => 2,
                RuleOrderComparison::GreaterOrEqual => 3,
            });
        }
    }
    Ok(())
}

fn decode_exact_measure_constraint(
    cursor: &mut impl BinarySource,
) -> Result<ExactMeasureConstraint, DurabilityError> {
    match cursor.u8().map_err(corrupt)? {
        0 => {
            let measure = decode_exact_aggregate_measure(cursor)?;
            let range = match cursor.u8().map_err(corrupt)? {
                0 => {
                    let min = cursor.u64().map_err(corrupt)?;
                    let max = match cursor.u8().map_err(corrupt)? {
                        0 => None,
                        1 => Some(cursor.u64().map_err(corrupt)?),
                        _ => return Err(corrupt("invalid grouped exact-count max tag")),
                    };
                    ExactAggregateRange::Count { min, max }
                }
                1 => ExactAggregateRange::F64Sum {
                    min: decode_optional_finite_f64(cursor)?,
                    max: decode_optional_finite_f64(cursor)?,
                },
                2 => ExactAggregateRange::OrderedStatistic {
                    min: decode_optional_ordered_statistic_bound(cursor)?,
                    max: decode_optional_ordered_statistic_bound(cursor)?,
                },
                _ => return Err(corrupt("invalid exact aggregate range tag")),
            };
            Ok(ExactMeasureConstraint::Range { measure, range })
        }
        1 => Ok(ExactMeasureConstraint::Compare {
            left: decode_exact_aggregate_measure(cursor)?,
            right: decode_exact_aggregate_measure(cursor)?,
            comparison: match cursor.u8().map_err(corrupt)? {
                0 => RuleOrderComparison::Less,
                1 => RuleOrderComparison::LessOrEqual,
                2 => RuleOrderComparison::Greater,
                3 => RuleOrderComparison::GreaterOrEqual,
                _ => return Err(corrupt("invalid grouped aggregate comparison tag")),
            },
        }),
        _ => Err(corrupt("invalid grouped aggregate constraint tag")),
    }
}

fn encode_optional_ordered_statistic_bound(
    out: &mut impl BinarySink,
    value: Option<&kernel_schema::OrderedStatisticBound>,
) -> Result<(), CodecError> {
    let Some(value) = value else {
        out.push(0);
        return Ok(());
    };
    out.push(1);
    match value {
        kernel_schema::OrderedStatisticBound::Unit => out.push(0),
        kernel_schema::OrderedStatisticBound::Bool(value) => {
            out.push(1);
            out.push(u8::from(*value));
        }
        kernel_schema::OrderedStatisticBound::I64(value) => {
            out.push(2);
            push_u64(out, (*value).cast_unsigned());
        }
        kernel_schema::OrderedStatisticBound::F64Bits(value) => {
            out.push(3);
            push_u64(out, *value);
        }
        kernel_schema::OrderedStatisticBound::Text(value) => {
            out.push(4);
            push_bytes(out, value.as_bytes())?;
        }
        kernel_schema::OrderedStatisticBound::LiveEntityId { entity_type, id } => {
            out.push(5);
            push_u128(out, entity_type.raw());
            push_u128(out, id.raw());
        }
        kernel_schema::OrderedStatisticBound::HistoricalEntityId { entity_type, id } => {
            out.push(6);
            push_u128(out, entity_type.raw());
            push_u128(out, id.raw());
        }
    }
    Ok(())
}

fn decode_optional_ordered_statistic_bound(
    cursor: &mut impl BinarySource,
) -> Result<Option<kernel_schema::OrderedStatisticBound>, DurabilityError> {
    match cursor.u8().map_err(corrupt)? {
        0 => Ok(None),
        1 => Ok(Some(match cursor.u8().map_err(corrupt)? {
            0 => kernel_schema::OrderedStatisticBound::Unit,
            1 => {
                kernel_schema::OrderedStatisticBound::Bool(match cursor.u8().map_err(corrupt)? {
                    0 => false,
                    1 => true,
                    _ => return Err(corrupt("invalid ordered statistic bool bound")),
                })
            }
            2 => kernel_schema::OrderedStatisticBound::I64(
                cursor.u64().map_err(corrupt)?.cast_signed(),
            ),
            3 => kernel_schema::OrderedStatisticBound::F64Bits(cursor.u64().map_err(corrupt)?),
            4 => kernel_schema::OrderedStatisticBound::Text(cursor.string().map_err(corrupt)?),
            5 => kernel_schema::OrderedStatisticBound::LiveEntityId {
                entity_type: SemanticId::new(cursor.u128().map_err(corrupt)?),
                id: kernel_types::EntityId::new(cursor.u128().map_err(corrupt)?),
            },
            6 => kernel_schema::OrderedStatisticBound::HistoricalEntityId {
                entity_type: SemanticId::new(cursor.u128().map_err(corrupt)?),
                id: kernel_types::EntityId::new(cursor.u128().map_err(corrupt)?),
            },
            _ => return Err(corrupt("invalid ordered statistic bound tag")),
        })),
        _ => Err(corrupt("invalid optional ordered statistic bound tag")),
    }
}

fn encode_exact_aggregate_measure(
    out: &mut impl BinarySink,
    measure: &ExactAggregateMeasureExpr,
) -> Result<(), CodecError> {
    match measure {
        ExactAggregateMeasureExpr::Count {
            relation,
            predicate,
        } => {
            out.push(0);
            push_u128(out, relation.raw());
            encode_semantic_rule_expr(out, predicate, 0)?;
        }
        ExactAggregateMeasureExpr::F64Sum {
            relation,
            column,
            predicate,
        } => {
            out.push(1);
            push_u128(out, relation.raw());
            push_u128(out, column.raw());
            encode_semantic_rule_expr(out, predicate, 0)?;
        }
        ExactAggregateMeasureExpr::OrderedStatistic {
            relation,
            column,
            predicate,
            ordering,
            selector,
        } => {
            out.push(2);
            push_u128(out, relation.raw());
            push_u128(out, column.raw());
            encode_semantic_rule_expr(out, predicate, 0)?;
            push_u128(out, ordering.raw());
            match selector {
                kernel_schema::OrderedStatisticSelector::FromStart(rank) => {
                    out.push(0);
                    push_u64(out, *rank);
                }
                kernel_schema::OrderedStatisticSelector::FromEnd(rank) => {
                    out.push(1);
                    push_u64(out, *rank);
                }
                kernel_schema::OrderedStatisticSelector::LowerQuantile {
                    numerator,
                    denominator,
                } => {
                    out.push(2);
                    push_u64(out, *numerator);
                    push_u64(out, *denominator);
                }
            }
        }
    }
    Ok(())
}

fn decode_exact_aggregate_measure(
    cursor: &mut impl BinarySource,
) -> Result<ExactAggregateMeasureExpr, DurabilityError> {
    match cursor.u8().map_err(corrupt)? {
        0 => Ok(ExactAggregateMeasureExpr::Count {
            relation: SemanticId::new(cursor.u128().map_err(corrupt)?),
            predicate: decode_semantic_rule_expr(cursor, 0)?,
        }),
        1 => Ok(ExactAggregateMeasureExpr::F64Sum {
            relation: SemanticId::new(cursor.u128().map_err(corrupt)?),
            column: SemanticId::new(cursor.u128().map_err(corrupt)?),
            predicate: decode_semantic_rule_expr(cursor, 0)?,
        }),
        2 => Ok(ExactAggregateMeasureExpr::OrderedStatistic {
            relation: SemanticId::new(cursor.u128().map_err(corrupt)?),
            column: SemanticId::new(cursor.u128().map_err(corrupt)?),
            predicate: decode_semantic_rule_expr(cursor, 0)?,
            ordering: SemanticId::new(cursor.u128().map_err(corrupt)?),
            selector: match cursor.u8().map_err(corrupt)? {
                0 => kernel_schema::OrderedStatisticSelector::FromStart(
                    cursor.u64().map_err(corrupt)?,
                ),
                1 => {
                    kernel_schema::OrderedStatisticSelector::FromEnd(cursor.u64().map_err(corrupt)?)
                }
                2 => kernel_schema::OrderedStatisticSelector::LowerQuantile {
                    numerator: cursor.u64().map_err(corrupt)?,
                    denominator: cursor.u64().map_err(corrupt)?,
                },
                _ => return Err(corrupt("invalid ordered statistic selector")),
            },
        }),
        _ => Err(corrupt("invalid exact aggregate measure tag")),
    }
}

fn decode_symbols(
    cursor: &mut impl BinarySource,
    schema: &mut Schema,
) -> Result<(), DurabilityError> {
    let count = cursor.len().map_err(corrupt)?;
    let mut previous = None;
    for _ in 0..count {
        let id = ordered_semantic_id(cursor, &mut previous, "symbols not strictly sorted")?;
        let kind = decode_symbol_kind(cursor.u8().map_err(corrupt)?)?;
        let presentation_name = cursor.string().map_err(corrupt)?;
        schema
            .define(Symbol {
                id,
                kind,
                presentation_name,
            })
            .map_err(|_| corrupt("invalid checkpoint symbol table"))?;
    }
    Ok(())
}

fn decode_types(
    cursor: &mut impl BinarySource,
    schema: &mut Schema,
) -> Result<(), DurabilityError> {
    let count = cursor.len().map_err(corrupt)?;
    let mut previous = None;
    for _ in 0..count {
        let id = ordered_semantic_id(cursor, &mut previous, "types not strictly sorted")?;
        schema
            .define_type(id, decode_type_expr(cursor, 0)?)
            .map_err(|_| corrupt("invalid checkpoint type definition"))?;
    }
    Ok(())
}

fn decode_capabilities(
    cursor: &mut impl BinarySource,
    schema: &mut Schema,
) -> Result<(), DurabilityError> {
    let count = cursor.len().map_err(corrupt)?;
    let mut previous = None;
    for _ in 0..count {
        let id = ordered_semantic_id(cursor, &mut previous, "capabilities not strictly sorted")?;
        let field_count = cursor.len().map_err(corrupt)?;
        let mut required_fields = BTreeMap::new();
        let mut previous_field = None;
        for _ in 0..field_count {
            let field = ordered_semantic_id(
                cursor,
                &mut previous_field,
                "capability fields not strictly sorted",
            )?;
            required_fields.insert(field, decode_type_expr(cursor, 0)?);
        }
        schema
            .define_capability(CapabilityDef {
                id,
                required_fields,
            })
            .map_err(|_| corrupt("invalid checkpoint capability"))?;
    }
    Ok(())
}

fn encode_field_rule(out: &mut impl BinarySink, rule: &FieldRule) -> Result<(), CodecError> {
    match rule {
        FieldRule::I64Range { min, max } => {
            out.push(0);
            encode_optional_i64(out, *min);
            encode_optional_i64(out, *max);
        }
        FieldRule::TextLength { min, max } => {
            out.push(1);
            push_u64(
                out,
                u64::try_from(*min).map_err(|_| CodecError::LengthOverflow)?,
            );
            match max {
                Some(max) => {
                    out.push(1);
                    push_u64(
                        out,
                        u64::try_from(*max).map_err(|_| CodecError::LengthOverflow)?,
                    );
                }
                None => out.push(0),
            }
        }
        FieldRule::TextOneOf(values) => {
            out.push(2);
            push_len(out, values.len())?;
            for value in values {
                push_bytes(out, value.as_bytes())?;
            }
        }
        FieldRule::TextMatches(pattern) => {
            out.push(3);
            encode_text_pattern(out, pattern)?;
        }
        FieldRule::Expr(expression) => {
            out.push(4);
            encode_semantic_rule_expr(out, expression, 0)?;
        }
    }
    Ok(())
}

const MAX_TEXT_PATTERN_DEPTH: usize = 128;

fn encode_text_pattern(out: &mut impl BinarySink, pattern: &TextPattern) -> Result<(), CodecError> {
    match pattern {
        TextPattern::Never => out.push(0),
        TextPattern::Empty => out.push(1),
        TextPattern::Literal(value) => {
            out.push(2);
            push_bytes(out, value.as_bytes())?;
        }
        TextPattern::AnyScalar => out.push(3),
        TextPattern::Concat(parts) => {
            out.push(4);
            push_len(out, parts.len())?;
            for part in parts {
                encode_text_pattern(out, part)?;
            }
        }
        TextPattern::Alternate(parts) => {
            out.push(5);
            push_len(out, parts.len())?;
            for part in parts {
                encode_text_pattern(out, part)?;
            }
        }
        TextPattern::ZeroOrMore(inner) => {
            out.push(6);
            encode_text_pattern(out, inner)?;
        }
    }
    Ok(())
}

fn decode_text_pattern(
    cursor: &mut impl BinarySource,
    depth: usize,
) -> Result<TextPattern, DurabilityError> {
    if depth > MAX_TEXT_PATTERN_DEPTH {
        return Err(corrupt("text pattern nesting exceeds codec limit"));
    }
    match cursor.u8().map_err(corrupt)? {
        0 => Ok(TextPattern::Never),
        1 => Ok(TextPattern::Empty),
        2 => Ok(TextPattern::Literal(cursor.string().map_err(corrupt)?)),
        3 => Ok(TextPattern::AnyScalar),
        tag @ (4 | 5) => {
            let count = cursor.len().map_err(corrupt)?;
            let mut parts = Vec::with_capacity(count);
            for _ in 0..count {
                parts.push(decode_text_pattern(cursor, depth + 1)?);
            }
            if tag == 4 {
                Ok(TextPattern::Concat(parts))
            } else {
                Ok(TextPattern::Alternate(parts))
            }
        }
        6 => Ok(TextPattern::ZeroOrMore(Box::new(decode_text_pattern(
            cursor,
            depth + 1,
        )?))),
        _ => Err(corrupt("unknown text pattern tag")),
    }
}

fn encode_optional_i64(out: &mut impl BinarySink, value: Option<i64>) {
    match value {
        Some(value) => {
            out.push(1);
            push_u64(out, value.cast_unsigned());
        }
        None => out.push(0),
    }
}

fn decode_optional_i64(cursor: &mut impl BinarySource) -> Result<Option<i64>, DurabilityError> {
    match cursor.u8().map_err(corrupt)? {
        0 => Ok(None),
        1 => Ok(Some((cursor.u64().map_err(corrupt)?).cast_signed())),
        _ => Err(corrupt("invalid optional i64 rule tag")),
    }
}

fn encode_optional_finite_f64(out: &mut impl BinarySink, value: Option<FiniteF64>) {
    match value {
        Some(value) => {
            out.push(1);
            push_u64(out, value.bits());
        }
        None => out.push(0),
    }
}

fn decode_optional_finite_f64(
    cursor: &mut impl BinarySource,
) -> Result<Option<FiniteF64>, DurabilityError> {
    match cursor.u8().map_err(corrupt)? {
        0 => Ok(None),
        1 => Ok(Some(
            FiniteF64::from_bits(cursor.u64().map_err(corrupt)?)
                .ok_or_else(|| corrupt("non-finite grouped model sum bound"))?,
        )),
        _ => Err(corrupt("invalid optional finite-f64 rule tag")),
    }
}

fn decode_field_rule(cursor: &mut impl BinarySource) -> Result<FieldRule, DurabilityError> {
    match cursor.u8().map_err(corrupt)? {
        0 => Ok(FieldRule::I64Range {
            min: decode_optional_i64(cursor)?,
            max: decode_optional_i64(cursor)?,
        }),
        1 => {
            let min = usize::try_from(cursor.u64().map_err(corrupt)?)
                .map_err(|_| corrupt("field rule length overflow"))?;
            let max = match cursor.u8().map_err(corrupt)? {
                0 => None,
                1 => Some(
                    usize::try_from(cursor.u64().map_err(corrupt)?)
                        .map_err(|_| corrupt("field rule length overflow"))?,
                ),
                _ => return Err(corrupt("invalid optional length rule tag")),
            };
            Ok(FieldRule::TextLength { min, max })
        }
        2 => {
            let count = cursor.len().map_err(corrupt)?;
            let mut values = BTreeSet::new();
            for _ in 0..count {
                if !values.insert(cursor.string().map_err(corrupt)?) {
                    return Err(corrupt("duplicate text membership rule value"));
                }
            }
            Ok(FieldRule::TextOneOf(values))
        }
        3 => Ok(FieldRule::TextMatches(decode_text_pattern(cursor, 0)?)),
        4 => Ok(FieldRule::Expr(decode_semantic_rule_expr(cursor, 0)?)),
        _ => Err(corrupt("unknown field rule tag")),
    }
}

const MAX_SEMANTIC_RULE_DEPTH: usize = 128;

fn encode_rule_value_expr(out: &mut impl BinarySink, value: &RuleValueExpr) {
    match value {
        RuleValueExpr::Input => out.push(0),
        RuleValueExpr::Field(field) => {
            out.push(1);
            push_u128(out, field.raw());
        }
    }
}

fn decode_rule_value_expr(
    cursor: &mut impl BinarySource,
) -> Result<RuleValueExpr, DurabilityError> {
    match cursor.u8().map_err(corrupt)? {
        0 => Ok(RuleValueExpr::Input),
        1 => Ok(RuleValueExpr::Field(SemanticId::new(
            cursor.u128().map_err(corrupt)?,
        ))),
        _ => Err(corrupt("unknown semantic rule value tag")),
    }
}

pub(crate) fn encode_semantic_rule_expr(
    out: &mut impl BinarySink,
    rule: &SemanticRuleExpr,
    depth: usize,
) -> Result<(), CodecError> {
    if depth > MAX_SEMANTIC_RULE_DEPTH {
        return Err(CodecError::LengthOverflow);
    }
    match rule {
        SemanticRuleExpr::True => out.push(0),
        SemanticRuleExpr::False => out.push(1),
        SemanticRuleExpr::And(rules) | SemanticRuleExpr::Or(rules) => {
            out.push(if matches!(rule, SemanticRuleExpr::And(_)) {
                2
            } else {
                3
            });
            push_len(out, rules.len())?;
            for rule in rules {
                encode_semantic_rule_expr(out, rule, depth + 1)?;
            }
        }
        SemanticRuleExpr::Not(rule) => {
            out.push(4);
            encode_semantic_rule_expr(out, rule, depth + 1)?;
        }
        SemanticRuleExpr::I64Range { value, min, max } => {
            out.push(5);
            encode_rule_value_expr(out, value);
            encode_optional_i64(out, *min);
            encode_optional_i64(out, *max);
        }
        SemanticRuleExpr::TextLength { value, min, max } => {
            out.push(6);
            encode_rule_value_expr(out, value);
            push_u64(
                out,
                u64::try_from(*min).map_err(|_| CodecError::LengthOverflow)?,
            );
            match max {
                Some(max) => {
                    out.push(1);
                    push_u64(
                        out,
                        u64::try_from(*max).map_err(|_| CodecError::LengthOverflow)?,
                    );
                }
                None => out.push(0),
            }
        }
        SemanticRuleExpr::TextOneOf { value, allowed } => {
            out.push(7);
            encode_rule_value_expr(out, value);
            push_len(out, allowed.len())?;
            for item in allowed {
                push_bytes(out, item.as_bytes())?;
            }
        }
        SemanticRuleExpr::TextMatches { value, pattern } => {
            out.push(8);
            encode_rule_value_expr(out, value);
            encode_text_pattern(out, pattern)?;
        }
        SemanticRuleExpr::Equivalent {
            left,
            right,
            equivalence,
        } => {
            out.push(9);
            encode_rule_value_expr(out, left);
            encode_rule_value_expr(out, right);
            push_u128(out, equivalence.raw());
        }
        SemanticRuleExpr::Ordered {
            left,
            right,
            ordering,
            comparison,
        } => {
            out.push(10);
            encode_rule_value_expr(out, left);
            encode_rule_value_expr(out, right);
            push_u128(out, ordering.raw());
            out.push(match comparison {
                RuleOrderComparison::Less => 0,
                RuleOrderComparison::LessOrEqual => 1,
                RuleOrderComparison::Greater => 2,
                RuleOrderComparison::GreaterOrEqual => 3,
            });
        }
    }
    Ok(())
}

pub(crate) fn decode_semantic_rule_expr(
    cursor: &mut impl BinarySource,
    depth: usize,
) -> Result<SemanticRuleExpr, DurabilityError> {
    if depth > MAX_SEMANTIC_RULE_DEPTH {
        return Err(corrupt("semantic rule nesting exceeds codec limit"));
    }
    match cursor.u8().map_err(corrupt)? {
        0 => Ok(SemanticRuleExpr::True),
        1 => Ok(SemanticRuleExpr::False),
        tag @ (2 | 3) => {
            let count = cursor.len().map_err(corrupt)?;
            let mut rules = Vec::with_capacity(count);
            for _ in 0..count {
                rules.push(decode_semantic_rule_expr(cursor, depth + 1)?);
            }
            if tag == 2 {
                Ok(SemanticRuleExpr::And(rules))
            } else {
                Ok(SemanticRuleExpr::Or(rules))
            }
        }
        4 => Ok(SemanticRuleExpr::Not(Box::new(decode_semantic_rule_expr(
            cursor,
            depth + 1,
        )?))),
        5 => Ok(SemanticRuleExpr::I64Range {
            value: decode_rule_value_expr(cursor)?,
            min: decode_optional_i64(cursor)?,
            max: decode_optional_i64(cursor)?,
        }),
        6 => {
            let value = decode_rule_value_expr(cursor)?;
            let min = usize::try_from(cursor.u64().map_err(corrupt)?)
                .map_err(|_| corrupt("semantic rule length overflow"))?;
            let max = match cursor.u8().map_err(corrupt)? {
                0 => None,
                1 => Some(
                    usize::try_from(cursor.u64().map_err(corrupt)?)
                        .map_err(|_| corrupt("semantic rule length overflow"))?,
                ),
                _ => return Err(corrupt("invalid semantic rule optional length")),
            };
            Ok(SemanticRuleExpr::TextLength { value, min, max })
        }
        7 => {
            let value = decode_rule_value_expr(cursor)?;
            let count = cursor.len().map_err(corrupt)?;
            let mut allowed = BTreeSet::new();
            for _ in 0..count {
                if !allowed.insert(cursor.string().map_err(corrupt)?) {
                    return Err(corrupt("duplicate semantic membership value"));
                }
            }
            Ok(SemanticRuleExpr::TextOneOf { value, allowed })
        }
        8 => Ok(SemanticRuleExpr::TextMatches {
            value: decode_rule_value_expr(cursor)?,
            pattern: decode_text_pattern(cursor, 0)?,
        }),
        9 => Ok(SemanticRuleExpr::Equivalent {
            left: decode_rule_value_expr(cursor)?,
            right: decode_rule_value_expr(cursor)?,
            equivalence: SemanticId::new(cursor.u128().map_err(corrupt)?),
        }),
        10 => {
            let left = decode_rule_value_expr(cursor)?;
            let right = decode_rule_value_expr(cursor)?;
            let ordering = SemanticId::new(cursor.u128().map_err(corrupt)?);
            let comparison = match cursor.u8().map_err(corrupt)? {
                0 => RuleOrderComparison::Less,
                1 => RuleOrderComparison::LessOrEqual,
                2 => RuleOrderComparison::Greater,
                3 => RuleOrderComparison::GreaterOrEqual,
                _ => return Err(corrupt("invalid semantic rule order comparison tag")),
            };
            Ok(SemanticRuleExpr::Ordered {
                left,
                right,
                ordering,
                comparison,
            })
        }
        _ => Err(corrupt("unknown semantic rule expression tag")),
    }
}

fn decode_entity_rules(
    cursor: &mut impl BinarySource,
) -> Result<Vec<(SemanticId, SemanticRuleExpr), cfmd_allocator::MetadataAllocation>, DurabilityError>
{
    let count = cursor.len().map_err(corrupt)?;
    let mut rules = Vec::new_in(cfmd_allocator::MetadataAllocation);
    for _ in 0..count {
        let owner = SemanticId::new(cursor.u128().map_err(corrupt)?);
        let rule = decode_semantic_rule_expr(cursor, 0)?;
        rules.push((owner, rule));
    }
    Ok(rules)
}

fn decode_field_rules(
    cursor: &mut impl BinarySource,
    schema: &mut Schema,
) -> Result<(), DurabilityError> {
    let count = cursor.len().map_err(corrupt)?;
    for _ in 0..count {
        let field = SemanticId::new(cursor.u128().map_err(corrupt)?);
        let rule = decode_field_rule(cursor)?;
        schema
            .add_field_rule(field, rule)
            .map_err(|_| corrupt("invalid checkpoint field rule"))?;
    }
    Ok(())
}

fn decode_relation_column_rules(
    cursor: &mut impl BinarySource,
    schema: &mut Schema,
) -> Result<(), DurabilityError> {
    let count = cursor.len().map_err(corrupt)?;
    for _ in 0..count {
        let relation = SemanticId::new(cursor.u128().map_err(corrupt)?);
        let column = SemanticId::new(cursor.u128().map_err(corrupt)?);
        let rule = decode_field_rule(cursor)?;
        schema
            .add_relation_column_rule(relation, column, rule)
            .map_err(|_| corrupt("invalid checkpoint relation column rule"))?;
    }
    Ok(())
}

fn decode_fields(
    cursor: &mut impl BinarySource,
    schema: &mut Schema,
) -> Result<(), DurabilityError> {
    let count = cursor.len().map_err(corrupt)?;
    let mut previous = None;
    for _ in 0..count {
        let id = ordered_semantic_id(cursor, &mut previous, "fields not strictly sorted")?;
        let owner = SemanticId::new(cursor.u128().map_err(corrupt)?);
        let value = decode_type_expr(cursor, 0)?;
        schema
            .define_field(FieldDef { id, owner, value })
            .map_err(|_| corrupt("invalid checkpoint field"))?;
    }
    Ok(())
}

fn decode_relations(
    cursor: &mut impl BinarySource,
    schema: &mut Schema,
) -> Result<(), DurabilityError> {
    let count = cursor.len().map_err(corrupt)?;
    let mut previous = None;
    for _ in 0..count {
        let id = ordered_semantic_id(cursor, &mut previous, "relations not strictly sorted")?;
        let column_count = cursor.len().map_err(corrupt)?;
        let mut columns = Vec::with_capacity(cursor.bounded_capacity(column_count));
        let mut column_ids = Vec::with_capacity(cursor.bounded_capacity(column_count));
        for _ in 0..column_count {
            column_ids.push(SemanticId::new(cursor.u128().map_err(corrupt)?));
            columns.push(decode_type_expr(cursor, 0)?);
        }
        let semantics_tag = cursor.u8().map_err(corrupt)?;
        let equivalences = decode_semantic_ids(cursor)?;
        let semantics = match semantics_tag {
            0 => RelationSemantics::Set {
                column_equivalences: equivalences,
            },
            1 => RelationSemantics::Bag {
                column_equivalences: equivalences,
            },
            _ => return Err(corrupt("unknown relation semantics tag")),
        };
        schema
            .define_relation_with_column_ids(
                RelationDef {
                    id,
                    columns,
                    semantics,
                },
                column_ids,
            )
            .map_err(|_| corrupt("invalid checkpoint relation"))?;
    }
    Ok(())
}

fn decode_structural_equivalences(
    cursor: &mut impl BinarySource,
    schema: &mut Schema,
) -> Result<(), DurabilityError> {
    let count = cursor.len().map_err(corrupt)?;
    let mut previous = None;
    for _ in 0..count {
        let id = ordered_semantic_id(
            cursor,
            &mut previous,
            "structural equivalences not strictly sorted",
        )?;
        schema
            .define_structural_equivalence(id, decode_structural_equivalence(cursor)?)
            .map_err(|_| corrupt("invalid checkpoint structural equivalence"))?;
    }
    Ok(())
}

fn decode_structural_orderings(
    cursor: &mut impl BinarySource,
    schema: &mut Schema,
) -> Result<(), DurabilityError> {
    let count = cursor.len().map_err(corrupt)?;
    let mut previous = None;
    for _ in 0..count {
        let id = ordered_semantic_id(
            cursor,
            &mut previous,
            "structural orderings not strictly sorted",
        )?;
        schema
            .define_structural_ordering(id, decode_structural_ordering(cursor)?)
            .map_err(|_| corrupt("invalid checkpoint structural ordering"))?;
    }
    Ok(())
}

fn decode_inclusions(
    cursor: &mut impl BinarySource,
    schema: &mut Schema,
) -> Result<(), DurabilityError> {
    let count = cursor.len().map_err(corrupt)?;
    let mut previous = None;
    for _ in 0..count {
        let inclusion = (
            SemanticId::new(cursor.u128().map_err(corrupt)?),
            SemanticId::new(cursor.u128().map_err(corrupt)?),
        );
        if previous.is_some_and(|previous| previous >= inclusion) {
            return Err(corrupt("schema inclusions not strictly sorted"));
        }
        previous = Some(inclusion);
        schema
            .include(inclusion.0, inclusion.1)
            .map_err(|_| corrupt("invalid checkpoint schema inclusion"))?;
    }
    Ok(())
}

fn decode_environment(
    cursor: &mut impl BinarySource,
) -> Result<SemanticEnvironment, DurabilityError> {
    let mut environment =
        SemanticEnvironment::new(SemanticEnvId::new(cursor.u64().map_err(corrupt)?));
    let count = cursor.len().map_err(corrupt)?;
    let mut previous = None;
    for _ in 0..count {
        let id = ordered_semantic_id(cursor, &mut previous, "modules not strictly sorted")?;
        let digest: [u8; 32] = cursor
            .take_owned(32)
            .map_err(corrupt)?
            .try_into()
            .map_err(|_| corrupt("module digest length"))?;
        environment.pin_module(id, ModuleDigest(digest));
    }
    Ok(environment)
}
