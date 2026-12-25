use kernel_model::{DatabaseState, Value};
use kernel_revision::Revision;
use kernel_schema::{
    CapabilityDef, FieldDef, FieldRule, FiniteF64, ModelRuleExpr, ObjectDef, OrphanPolicyDef,
    OwnedRelationshipDef, RelationDef, RelationSemantics, RuleValueExpr, ScalarType, Schema,
    SemanticContext, SemanticEnvironment, SemanticRuleExpr, StructuralEquivalenceDef,
    StructuralOrderingDef, Symbol, SymbolKind, TextPattern, TypeExpr, TypeVar,
};
use kernel_semantics::{EquivalenceModule, OrderingModule, SemanticRegistry};
use kernel_types::{EntityId, RevisionId, SchemaRevisionId, SemanticEnvId, SemanticId};
use std::collections::BTreeMap;
use std::io::Read;

use super::*;

fn sid(raw: u128) -> SemanticId {
    SemanticId::new(raw)
}

#[test]
fn authoritative_object_definition_survives_checkpoint_codec() {
    let object_relation = sid(99_900);
    let entity_type = sid(99_901);
    let identity_column = sid(99_902);
    let mut schema = Schema::new(SchemaRevisionId::new(1));
    schema
        .define_relation_with_column_ids(
            RelationDef {
                id: object_relation,
                columns: vec![TypeExpr::Scalar(ScalarType::HistoricalEntityId(
                    entity_type,
                ))],
                semantics: RelationSemantics::Set {
                    column_equivalences: vec![sid(99_903)],
                },
            },
            vec![identity_column],
        )
        .unwrap();
    let object = ObjectDef {
        relation: object_relation,
        entity_type,
        identity_column,
    };
    schema.define_object(object.clone()).unwrap();
    let context = SemanticContext {
        schema,
        environment: SemanticEnvironment::new(SemanticEnvId::new(1)),
    };
    let mut bytes = Vec::new();
    encode_context(&mut bytes, &context).unwrap();
    let decoded = decode_context(
        &mut crate::binary_codec::Cursor::new(&bytes),
        CHECKPOINT_CODEC_VERSION,
    )
    .unwrap();
    assert_eq!(decoded.schema.object(object_relation), Some(&object));
    assert_eq!(decoded.schema, context.schema);
}

#[test]
fn cont1151_inherited_entity_rule_validated_after_inclusion_decode() {
    let (sub, middle, cap, field, unrelated) = (
        sid(115101),
        sid(115102),
        sid(115103),
        sid(115104),
        sid(115105),
    );
    let ty = TypeExpr::Scalar(ScalarType::I64);
    let mut schema = Schema::new(SchemaRevisionId::new(1151));
    schema
        .define_capability(CapabilityDef {
            id: cap,
            required_fields: BTreeMap::from([(field, ty.clone())]),
        })
        .unwrap();
    schema
        .define_field(FieldDef {
            id: field,
            owner: cap,
            value: ty,
        })
        .unwrap();
    schema.include(sub, middle).unwrap();
    schema.include(middle, cap).unwrap();
    let rule = SemanticRuleExpr::I64Range {
        value: RuleValueExpr::Field(field),
        min: Some(1),
        max: Some(100),
    };
    schema.add_entity_rule(sub, rule.clone()).unwrap();
    let context = SemanticContext {
        schema,
        environment: SemanticEnvironment::new(SemanticEnvId::new(1151)),
    };
    let mut bytes = Vec::new();
    encode_context(&mut bytes, &context).unwrap();
    let restored = decode_context(
        &mut crate::binary_codec::Cursor::new(&bytes),
        CHECKPOINT_CODEC_VERSION,
    )
    .unwrap();
    assert_eq!(restored.schema, context.schema);
    assert_eq!(restored.schema.entity_rules(sub), &[rule]);
    let mut reencoded = Vec::new();
    encode_context(&mut reencoded, &restored).unwrap();
    assert_eq!(bytes, reencoded);
    let needle = [middle.raw().to_le_bytes(), cap.raw().to_le_bytes()].concat();
    let positions: Vec<_> = bytes
        .windows(needle.len())
        .enumerate()
        .filter_map(|(i, window)| (window == needle).then_some(i))
        .collect();
    assert_eq!(positions.len(), 1);
    let start = positions[0] + 16;
    bytes[start..start + 16].copy_from_slice(&unrelated.raw().to_le_bytes());
    let error = decode_context(
        &mut crate::binary_codec::Cursor::new(&bytes),
        CHECKPOINT_CODEC_VERSION,
    )
    .unwrap_err();
    assert!(format!("{error:?}").contains("invalid checkpoint entity rule"));
}

#[allow(
    clippy::similar_names,
    reason = "Names distinguish related before and after states."
)]
#[allow(
    clippy::too_many_lines,
    reason = "Keep the complete operator or protocol case analysis together."
)]
fn complex_revision() -> (Revision, SemanticRegistry) {
    let entity_type = sid(1);
    let subtype = sid(2);
    let field = sid(3);
    let relation = sid(4);
    let sum_relation = sid(9);
    let capability = sid(5);
    let recursive_type = sid(6);
    let structural = sid(7);
    let structural_order = sid(8);
    let eq_i64 = sid(20);
    let eq_text = sid(21);
    let order_i64 = sid(22);
    let eq_f64 = sid(23);

    let mut registry = SemanticRegistry::default();
    let mut environment = SemanticEnvironment::new(SemanticEnvId::new(9));
    environment.pin_module(
        eq_i64,
        registry.install_equivalence(EquivalenceModule::I64Exact),
    );
    environment.pin_module(
        eq_text,
        registry.install_equivalence(EquivalenceModule::TextExact),
    );
    environment.pin_module(
        order_i64,
        registry.install_ordering(OrderingModule::I64Ascending),
    );
    environment.pin_module(
        eq_f64,
        registry.install_equivalence(EquivalenceModule::F64Bitwise),
    );

    let mut schema = Schema::new(SchemaRevisionId::new(8));
    for (id, kind, name) in [
        (entity_type, SymbolKind::Entity, "entity"),
        (subtype, SymbolKind::Entity, "subtype"),
        (field, SymbolKind::Field, "name"),
        (relation, SymbolKind::Relation, "events"),
        (capability, SymbolKind::Capability, "readable"),
        (recursive_type, SymbolKind::Value, "recursive"),
    ] {
        schema
            .define(Symbol {
                id,
                kind,
                presentation_name: name.into(),
            })
            .unwrap();
    }
    schema
        .define_type(
            recursive_type,
            TypeExpr::Mu {
                binder: TypeVar(1),
                body: Box::new(TypeExpr::Seq(Box::new(TypeExpr::Var(TypeVar(1))))),
            },
        )
        .unwrap();
    schema
        .define_field(FieldDef {
            id: field,
            owner: entity_type,
            value: TypeExpr::Scalar(ScalarType::Text),
        })
        .unwrap();
    schema
        .add_field_rule(
            field,
            FieldRule::TextMatches(TextPattern::concat([
                TextPattern::literal("a"),
                TextPattern::zero_or_more(TextPattern::AnyScalar),
            ])),
        )
        .unwrap();
    schema
        .add_field_rule(
            field,
            FieldRule::Expr(SemanticRuleExpr::And(vec![
                SemanticRuleExpr::TextLength {
                    value: RuleValueExpr::Input,
                    min: 1,
                    max: Some(16),
                },
                SemanticRuleExpr::Not(Box::new(SemanticRuleExpr::False)),
            ])),
        )
        .unwrap();
    schema
        .add_entity_rule(
            entity_type,
            SemanticRuleExpr::TextMatches {
                value: RuleValueExpr::Field(field),
                pattern: TextPattern::concat([
                    TextPattern::literal("a"),
                    TextPattern::zero_or_more(TextPattern::AnyScalar),
                ]),
            },
        )
        .unwrap();
    schema
        .define_capability(CapabilityDef {
            id: capability,
            required_fields: BTreeMap::from([(field, TypeExpr::Scalar(ScalarType::Text))]),
        })
        .unwrap();
    schema
        .define_relation(RelationDef {
            id: relation,
            columns: vec![
                TypeExpr::Scalar(ScalarType::I64),
                TypeExpr::Scalar(ScalarType::Text),
            ],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![eq_i64, eq_text],
            },
        })
        .unwrap();
    schema
        .add_model_rule(ModelRuleExpr::RelationExactMeasure {
            constraint: kernel_schema::ExactMeasureConstraint::Range {
                measure: kernel_schema::ExactAggregateMeasureExpr::Count {
                    relation,
                    predicate: SemanticRuleExpr::True,
                },
                range: kernel_schema::ExactAggregateRange::Count {
                    min: 0,
                    max: Some(8),
                },
            },
        })
        .unwrap();
    let text_column = schema.relation_column_id(relation, 1).unwrap();
    schema
        .add_model_rule(ModelRuleExpr::RelationExactMeasure {
            constraint: kernel_schema::ExactMeasureConstraint::Range {
                measure: kernel_schema::ExactAggregateMeasureExpr::Count {
                    relation,
                    predicate: SemanticRuleExpr::TextLength {
                        value: RuleValueExpr::Field(text_column),
                        min: 1,
                        max: None,
                    },
                },
                range: kernel_schema::ExactAggregateRange::Count { min: 1, max: None },
            },
        })
        .unwrap();
    schema
        .add_model_rule(ModelRuleExpr::RelationExactMeasure {
            constraint: kernel_schema::ExactMeasureConstraint::Range {
                measure: kernel_schema::ExactAggregateMeasureExpr::Count {
                    relation,
                    predicate: (SemanticRuleExpr::TextLength {
                        value: RuleValueExpr::Field(text_column),
                        min: 1,
                        max: Some(32),
                    })
                    .negate(),
                },
                range: kernel_schema::ExactAggregateRange::Count {
                    min: 0,
                    max: Some(0),
                },
            },
        })
        .unwrap();
    schema
        .define_relation(RelationDef {
            id: sum_relation,
            columns: vec![TypeExpr::Scalar(ScalarType::F64)],
            semantics: RelationSemantics::Bag {
                column_equivalences: vec![eq_f64],
            },
        })
        .unwrap();
    schema
        .define_owned_relationship(OwnedRelationshipDef {
            relation,
            target_relation: sum_relation,
            target_column: kernel_types::SemanticId::new(1),
            orphan_policy: OrphanPolicyDef::DeleteIfUnowned,
        })
        .unwrap();
    let sum_column = schema.relation_column_id(sum_relation, 0).unwrap();
    let zero = FiniteF64::new(0.0).unwrap();
    schema
        .add_model_rule(ModelRuleExpr::RelationExactMeasure {
            constraint: kernel_schema::ExactMeasureConstraint::Range {
                measure: kernel_schema::ExactAggregateMeasureExpr::F64Sum {
                    relation: sum_relation,
                    column: sum_column,
                    predicate: SemanticRuleExpr::True,
                },
                range: kernel_schema::ExactAggregateRange::F64Sum {
                    min: Some(zero),
                    max: Some(zero),
                },
            },
        })
        .unwrap();
    schema
        .define_structural_equivalence(
            structural,
            StructuralEquivalenceDef::Seq { element: eq_i64 },
        )
        .unwrap();
    schema
        .define_structural_ordering(
            structural_order,
            StructuralOrderingDef::Seq { element: order_i64 },
        )
        .unwrap();
    schema.include(capability, entity_type).unwrap();
    schema.include(subtype, entity_type).unwrap();

    let context = SemanticContext {
        schema,
        environment,
    };
    let mut state = complex_state(entity_type, field, relation);
    state.model.relations.insert(sum_relation, Vec::new());
    (
        Revision::build(RevisionId::new(44), &context, &registry, state).unwrap(),
        registry,
    )
}

fn complex_state(
    entity_type: SemanticId,
    field: SemanticId,
    relation: SemanticId,
) -> DatabaseState {
    let entity = EntityId::new(100);
    let mut state = DatabaseState::default();
    state.lifecycle.entities.insert(entity);
    state.lifecycle.roots.insert(entity);
    state
        .model
        .carriers
        .insert(entity_type, [entity].into_iter().collect());
    state
        .model
        .fields
        .insert((field, entity), Value::Text("alpha".into()));
    state.model.relations.insert(
        relation,
        vec![vec![Value::I64(7), Value::Text("payload".into())]],
    );
    state
}

#[test]
fn full_revision_checkpoint_codec_roundtrips_schema_semantics_lifecycle_and_model() {
    let (revision, registry) = complex_revision();
    let bytes = encode_revision(&revision).unwrap();
    let decoded = decode_revision(&bytes, &registry).unwrap();
    assert_eq!(decoded, revision);
}

#[test]
fn cont1071_membership_decode_reuses_exact_roots_and_preserves_wire() {
    use super::state_codec::{decode_non_relation_state, encode_non_relation_view457};
    use crate::binary_codec::{BinarySource, Cursor};
    for count in [0, 1, 31, 32, 33, 129, 4096] {
        for flat in [false, true] {
            let mut source = DatabaseState::default();
            source
                .lifecycle
                .entities
                .extend((0..count).map(|i| EntityId::new(i as u128 + 1)));
            source.lifecycle.roots.extend(
                (0..count)
                    .filter(|i| flat || i % 2 == 0)
                    .map(|i| EntityId::new(i as u128 + 1)),
            );
            if !flat {
                source.lifecycle.keeps_alive.insert(
                    EntityId::new(1),
                    (1..count).map(|i| EntityId::new(i as u128 + 1)).collect(),
                );
                source
                    .lifecycle
                    .keeps_alive
                    .insert(EntityId::new(2), Default::default());
            }
            source
                .model
                .carriers
                .insert(sid(1), source.lifecycle.entities.iter().copied().collect());
            source.model.carriers.insert(
                sid(2),
                source
                    .lifecycle
                    .entities
                    .iter()
                    .copied()
                    .filter(|e| e.raw() % 2 == 1)
                    .collect(),
            );
            source.model.carriers.insert(sid(3), Default::default());
            let mut encoded = Vec::new();
            encode_non_relation_view457(&mut encoded, source.non_relation_view()).unwrap();
            let mut cursor = Cursor::new(&encoded);
            let mut restored = decode_non_relation_state(&mut cursor).unwrap();
            assert!(BinarySource::finish(&cursor).is_ok());
            assert_eq!(source, restored);
            assert!(
                restored.model.carriers[&sid(1)].shares_root_with(&restored.lifecycle.entities)
            );
            assert_eq!(
                restored
                    .lifecycle
                    .roots
                    .shares_root_with(&restored.lifecycle.entities),
                restored.lifecycle.roots == restored.lifecycle.entities
            );
            let mut roundtrip = Vec::new();
            encode_non_relation_view457(&mut roundtrip, restored.non_relation_view()).unwrap();
            assert_eq!(encoded, roundtrip);
            let snapshot = restored.clone();
            restored
                .model
                .carriers
                .get_mut(&sid(1))
                .unwrap()
                .insert(EntityId::new(99_999));
            assert_eq!(restored.lifecycle, snapshot.lifecycle);
            assert_eq!(snapshot, source);
            assert!(
                decode_non_relation_state(&mut Cursor::new(&encoded[..encoded.len() - 1])).is_err()
            );
            if count >= 2 {
                let mut duplicate = encoded.clone();
                let first = duplicate[4..20].to_vec();
                duplicate[20..36].copy_from_slice(&first);
                assert!(decode_non_relation_state(&mut Cursor::new(&duplicate)).is_err());
            }
        }
    }
}

#[test]
fn streaming_checkpoint_encoding_is_byte_exact_and_length_exact() {
    let (revision, _) = complex_revision();
    let buffered = encode_revision(&revision).unwrap();
    assert_eq!(
        encoded_revision_len(&revision).unwrap(),
        buffered.len() as u64
    );

    let mut streamed = Vec::new();
    stream_revision(&revision, &mut |chunk| {
        streamed.extend_from_slice(chunk);
        Ok(())
    })
    .unwrap();
    assert_eq!(streamed, buffered);
}

#[test]
fn checkpoint_decoder_is_pull_based_and_exact_over_fragmented_reader() {
    struct FragmentedReader<'a> {
        bytes: &'a [u8],
        position: usize,
    }

    impl Read for FragmentedReader<'_> {
        fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
            if self.position == self.bytes.len() {
                return Ok(0);
            }
            let take = out
                .len()
                .min(3)
                .min(self.bytes.len().saturating_sub(self.position));
            out[..take].copy_from_slice(&self.bytes[self.position..self.position + take]);
            self.position += take;
            Ok(take)
        }
    }

    let (revision, registry) = complex_revision();
    let bytes = encode_revision(&revision).unwrap();
    let mut reader = FragmentedReader {
        bytes: &bytes,
        position: 0,
    };
    let decoded = decode_revision_from_reader(&mut reader, bytes.len() as u64, &registry).unwrap();
    assert_eq!(decoded, revision);
    assert_eq!(reader.position, bytes.len());
}

#[test]
fn cont371_borrowed_checkpoint_rows_preserve_exact_legacy_wire_bytes() {
    let values = vec![
        vec![Value::I64(2), Value::Text("α".into())],
        vec![Value::I64(2), Value::Text("α".into())],
        vec![Value::I64(1), Value::Text("z".into())],
    ];
    let mut legacy = Vec::new();
    crate::binary_codec::encode_rows(&mut legacy, &values).unwrap();
    let mut borrowed = Vec::new();
    crate::binary_codec::encode_borrowed_rows(
        &mut borrowed,
        values.len(),
        values.iter().map(Vec::as_slice),
    )
    .unwrap();
    assert_eq!(borrowed, legacy);
    assert!(
        crate::binary_codec::encode_borrowed_rows(
            &mut Vec::new(),
            values.len() + 1,
            values.iter().map(Vec::as_slice),
        )
        .is_err()
    );
}

#[derive(Debug, Clone)]
struct Cont375PinnedCheckpointSource {
    revision: RevisionId,
    context: SemanticContext,
    rows: BTreeMap<SemanticId, Vec<(kernel_types::StableRowHandle, Vec<Value>)>>,
}

impl Cont375PinnedCheckpointSource {
    fn from_revision(revision: &Revision) -> Self {
        let rows = revision
            .state()
            .model
            .relations
            .iter()
            .map(|(relation, rows)| {
                let issued = rows
                    .iter()
                    .enumerate()
                    .map(|(rank, value)| {
                        let handle = rows.carrier_at(rank).map_or(
                            kernel_types::StableRowHandle {
                                slot: rank,
                                generation: 0,
                            },
                            |carrier| carrier.occurrence(),
                        );
                        (handle, value.clone())
                    })
                    .collect();
                (*relation, issued)
            })
            .collect();
        Self {
            revision: revision.id(),
            context: revision.semantic_context().clone(),
            rows,
        }
    }
}

impl crate::SourceIssuedCheckpointRows for Cont375PinnedCheckpointSource {
    fn source_revision(&self) -> RevisionId {
        self.revision
    }

    fn semantic_context(&self) -> &SemanticContext {
        &self.context
    }

    fn visit_occurrences(
        &self,
        relation: SemanticId,
        visitor: &mut dyn FnMut(
            kernel_types::StableRowHandle,
            &[Value],
        ) -> Result<(), crate::runtime::DurabilityError>,
    ) -> Result<(), crate::runtime::DurabilityError> {
        for (handle, row) in self.rows.get(&relation).into_iter().flatten() {
            visitor(*handle, row)?;
        }
        Ok(())
    }
    fn visit_handles(
        &self,
        relation: SemanticId,
        visitor: &mut dyn FnMut(
            kernel_types::StableRowHandle,
        ) -> Result<(), crate::runtime::DurabilityError>,
    ) -> Result<(), crate::runtime::DurabilityError> {
        for (handle, _) in self.rows.get(&relation).into_iter().flatten() {
            visitor(*handle)?;
        }
        Ok(())
    }
}

#[test]
fn cont375_source_native_checkpoint_scans_without_relation_payload_and_rejects_hostile_source() {
    let (revision, _) = complex_revision();
    let bytes = encode_revision(&revision).unwrap();
    let source = Cont375PinnedCheckpointSource::from_revision(&revision);
    let scan = decode_source_native_checkpoint(
        &mut std::io::Cursor::new(&bytes),
        bytes.len() as u64,
        &source,
    )
    .unwrap();
    assert_eq!(scan.revision, revision.id());
    assert_eq!(scan.semantic_context, *revision.semantic_context());
    assert_eq!(
        scan.non_relation_state,
        revision.state().clone().into_non_relation_state()
    );
    assert!(scan.provenance.is_empty());

    let mut forged = source.clone();
    let (_, tuples) = forged
        .rows
        .iter_mut()
        .find(|(_, rows)| !rows.is_empty())
        .unwrap();
    tuples[0].1[0] = Value::Unit;
    assert!(
        decode_source_native_checkpoint(
            &mut std::io::Cursor::new(&bytes),
            bytes.len() as u64,
            &forged,
        )
        .is_err()
    );

    let mut foreign_epoch = source.clone();
    foreign_epoch.revision = RevisionId::new(98_765);
    assert!(
        decode_source_native_checkpoint(
            &mut std::io::Cursor::new(&bytes),
            bytes.len() as u64,
            &foreign_epoch,
        )
        .is_err()
    );

    let mut forged_handle = source.clone();
    let (_, tuples) = forged_handle
        .rows
        .iter_mut()
        .find(|(_, rows)| !rows.is_empty())
        .unwrap();
    tuples[0].0.generation = 73;
    assert!(
        decode_source_native_checkpoint(
            &mut std::io::Cursor::new(&bytes),
            bytes.len() as u64,
            &forged_handle,
        )
        .is_err()
    );

    let mut extended = bytes.clone();
    extended.push(0);
    assert!(
        decode_source_native_checkpoint(
            &mut std::io::Cursor::new(&extended),
            extended.len() as u64,
            &source,
        )
        .is_err()
    );
}

#[test]
fn cont375_source_native_preserves_carrier_provenance_without_copying_values() {
    let (original, registry) = complex_revision();
    let mut state = original.state().clone();
    let relation = *state
        .model
        .relations
        .iter()
        .find(|(_, rows)| !rows.is_empty())
        .unwrap()
        .0;
    let values = state
        .model
        .relations
        .get_shared(&relation)
        .unwrap()
        .materialize_owned();
    let carriers = values
        .into_iter()
        .enumerate()
        .map(|(i, row)| {
            std::sync::Arc::new(kernel_model::Carrier::new_relation_occurrence(
                relation,
                std::sync::Arc::new(row),
                RevisionId::new(375),
                kernel_types::StableRowHandle {
                    slot: 100 + i,
                    generation: 6,
                },
                std::sync::Arc::from([]),
            ))
        })
        .collect();
    assert!(state.model.relations.insert_carriers(relation, carriers));
    let carried =
        Revision::build(original.id(), original.semantic_context(), &registry, state).unwrap();
    let bytes = encode_revision(&carried).unwrap();
    let source = Cont375PinnedCheckpointSource::from_revision(&carried);
    let native = decode_source_native_checkpoint(
        &mut std::io::Cursor::new(&bytes),
        bytes.len() as u64,
        &source,
    )
    .unwrap();
    let provenance = native.provenance.get(&relation).unwrap();
    assert_eq!(provenance.len(), source.rows.get(&relation).unwrap().len());
    for (i, occurrence) in provenance.iter().enumerate() {
        assert_eq!(occurrence.handle.slot, i + 100);
        assert_eq!(occurrence.handle.generation, 6);
        assert_eq!(occurrence.source_revision, RevisionId::new(375));
    }
    let mut forged = source.clone();
    forged.rows.get_mut(&relation).unwrap()[0].0.slot += 1;
    assert!(
        decode_source_native_checkpoint(
            &mut std::io::Cursor::new(&bytes),
            bytes.len() as u64,
            &forged,
        )
        .is_err()
    );
}

#[test]
fn cont390_checkpoint_stream_validates_lineage_without_second_catalog() {
    let (original, registry) = complex_revision();
    let mut state = original.state().clone();
    let relation = *state
        .model
        .relations
        .iter()
        .find(|(_, rows)| !rows.is_empty())
        .unwrap()
        .0;
    let rows = state
        .model
        .relations
        .get_shared(&relation)
        .unwrap()
        .materialize_owned();
    let carriers = rows
        .into_iter()
        .enumerate()
        .map(|(index, row)| {
            std::sync::Arc::new(kernel_model::Carrier::new_relation_occurrence(
                relation,
                std::sync::Arc::new(row),
                RevisionId::new(43),
                kernel_types::StableRowHandle {
                    slot: 390 + index,
                    generation: 7,
                },
                std::sync::Arc::from([kernel_model::CarrierSemanticCoordinate::new(
                    sid(390_001),
                    sid(390_002),
                    b"unique-coordinate-390".to_vec(),
                )]),
            ))
        })
        .collect();
    assert!(state.model.relations.insert_carriers(relation, carriers));
    let revision =
        Revision::build(original.id(), original.semantic_context(), &registry, state).unwrap();
    let bytes = encode_revision(&revision).unwrap();
    let issued = Cont375PinnedCheckpointSource::from_revision(&revision);
    let proposal = parse_unadmitted_checkpoint_bootstrap(
        &mut std::io::Cursor::new(&bytes),
        bytes.len() as u64,
    )
    .unwrap();
    let (admitted_revision, admitted_context) = decode_source_native_checkpoint_admission390(
        &mut std::io::Cursor::new(&bytes),
        bytes.len() as u64,
        &issued,
        &proposal,
    )
    .unwrap()
    .into_binding();
    assert_eq!(admitted_revision, revision.id());
    assert_eq!(admitted_context, *revision.semantic_context());
    let full = decode_source_native_checkpoint(
        &mut std::io::Cursor::new(&bytes),
        bytes.len() as u64,
        &issued,
    )
    .unwrap();
    let (id, context, state, births, _coordinates) = decode_source_native_checkpoint_births390(
        &mut std::io::Cursor::new(&bytes),
        bytes.len() as u64,
        &issued,
        &proposal,
    )
    .unwrap()
    .into_parts();
    assert_eq!(id, revision.id());
    assert_eq!(context, *revision.semantic_context());
    assert_eq!(state, revision.state().clone().into_non_relation_state());
    assert_eq!(
        births[&relation],
        full.provenance[&relation]
            .iter()
            .map(|entry| entry.source_revision)
            .collect::<Vec<_>>()
    );

    let mut corrupted = bytes.clone();
    let key = b"unique-coordinate-390";
    let offset = corrupted
        .windows(key.len())
        .position(|window| window == key)
        .unwrap();
    corrupted[offset] ^= 1;
    assert!(
        decode_source_native_checkpoint_births390(
            &mut std::io::Cursor::new(&corrupted),
            corrupted.len() as u64,
            &issued,
            &proposal,
        )
        .is_err()
    );

    assert!(
        decode_source_native_checkpoint_admission390(
            &mut std::io::Cursor::new(&corrupted),
            corrupted.len() as u64,
            &issued,
            &proposal,
        )
        .is_err()
    );

    let mut forged = issued.clone();
    forged.rows.get_mut(&relation).unwrap()[0].0.generation += 1;
    assert!(
        decode_source_native_checkpoint_births390(
            &mut std::io::Cursor::new(&bytes),
            bytes.len() as u64,
            &forged,
            &proposal,
        )
        .is_err()
    );
}

#[derive(Debug)]
struct Cont377SplitEpochHandleSource<'a> {
    original: &'a Cont375PinnedCheckpointSource,
    changed_relation: SemanticId,
}

impl crate::SourceIssuedCheckpointRows for Cont377SplitEpochHandleSource<'_> {
    fn source_revision(&self) -> RevisionId {
        self.original.revision
    }

    fn semantic_context(&self) -> &SemanticContext {
        &self.original.context
    }

    fn visit_occurrences(
        &self,
        relation: SemanticId,
        visitor: &mut dyn FnMut(
            kernel_types::StableRowHandle,
            &[Value],
        ) -> Result<(), crate::runtime::DurabilityError>,
    ) -> Result<(), crate::runtime::DurabilityError> {
        crate::SourceIssuedCheckpointRows::visit_occurrences(self.original, relation, visitor)
    }

    fn visit_handles(
        &self,
        relation: SemanticId,
        visitor: &mut dyn FnMut(
            kernel_types::StableRowHandle,
        ) -> Result<(), crate::runtime::DurabilityError>,
    ) -> Result<(), crate::runtime::DurabilityError> {
        let mut index = 0usize;
        crate::SourceIssuedCheckpointRows::visit_handles(
            self.original,
            relation,
            &mut |mut handle| {
                if relation == self.changed_relation && index == 0 {
                    handle.generation = handle.generation.wrapping_add(1);
                }
                index += 1;
                visitor(handle)
            },
        )
    }
}

#[test]
fn cont377_native_scanner_rejects_split_epoch_handle_cursor_after_value_parity() {
    let (original, registry) = complex_revision();
    let mut state = original.state().clone();
    let relation = *state
        .model
        .relations
        .iter()
        .find(|(_, rows)| !rows.is_empty())
        .unwrap()
        .0;
    let carriers = state
        .model
        .relations
        .get_shared(&relation)
        .unwrap()
        .materialize_owned()
        .into_iter()
        .enumerate()
        .map(|(position, row)| {
            std::sync::Arc::new(kernel_model::Carrier::new_relation_occurrence(
                relation,
                std::sync::Arc::new(row),
                RevisionId::new(377),
                kernel_types::StableRowHandle {
                    slot: 71 + position,
                    generation: 4,
                },
                std::sync::Arc::from([]),
            ))
        })
        .collect();
    assert!(state.model.relations.insert_carriers(relation, carriers));
    let revision =
        Revision::build(original.id(), original.semantic_context(), &registry, state).unwrap();
    let encoded = encode_revision(&revision).unwrap();
    let issued = Cont375PinnedCheckpointSource::from_revision(&revision);
    let accepted = decode_source_native_checkpoint(
        &mut std::io::Cursor::new(&encoded),
        encoded.len() as u64,
        &issued,
    )
    .unwrap();
    assert_eq!(
        accepted.provenance[&relation].len(),
        issued.rows[&relation].len()
    );
    let split = Cont377SplitEpochHandleSource {
        original: &issued,
        changed_relation: relation,
    };
    assert!(
        decode_source_native_checkpoint(
            &mut std::io::Cursor::new(&encoded),
            encoded.len() as u64,
            &split,
        )
        .is_err()
    );
}

impl crate::SourceIssuedCheckpointLineage457 for Cont375PinnedCheckpointSource {
    fn certify_physical_image457(
        &self,
        image: &crate::DurablePhysicalCheckpointImage,
    ) -> Result<(), crate::runtime::DurabilityError> {
        if image.revision != self.revision || image.schema_revision != self.context.schema.revision
        {
            return Err(crate::runtime::DurabilityError::Protocol {
                offset: 0,
                reason: "foreign test physical image",
            });
        }
        Ok(())
    }
    fn certify_lineage457(&self) -> Result<(), crate::runtime::DurabilityError> {
        Ok(())
    }
    fn certify_artifact_cut458(
        &self,
        recipes: &[crate::DurablePhysicalArtifactSpec],
        cores: &[crate::DurableArtifactCore],
    ) -> Result<(), crate::runtime::DurabilityError> {
        if !recipes.is_empty() || !cores.is_empty() {
            return Err(crate::runtime::DurabilityError::Protocol {
                offset: 0,
                reason: "synthetic source cannot certify derived artifacts",
            });
        }
        Ok(())
    }
    fn visit_carrier_lineage457(
        &self,
        relation: SemanticId,
        visitor: &mut dyn FnMut(
            kernel_types::StableRowHandle,
            RevisionId,
            &[kernel_model::CarrierSemanticCoordinate],
        ) -> Result<(), crate::runtime::DurabilityError>,
    ) -> Result<(), crate::runtime::DurabilityError> {
        for (handle, _) in self.rows.get(&relation).into_iter().flatten() {
            visitor(*handle, self.revision, &[])?;
        }
        Ok(())
    }
}

#[test]
fn cont457_source_native_checkpoint_stream_uses_one_physical_owner_and_certifies_exact_rows() {
    let (revision, _) = complex_revision();
    let source = Cont375PinnedCheckpointSource::from_revision(&revision);
    let mut bytes = Vec::new();
    super::stream_source_native_revision457(
        revision.id(),
        revision.semantic_context(),
        kernel_model::ModelNonRelationView {
            carriers: &revision.state().model.carriers,
            fields: &revision.state().model.fields,
            lifecycle: &revision.state().lifecycle,
        },
        &source,
        &mut |chunk| {
            bytes.extend_from_slice(chunk);
            Ok(())
        },
    )
    .unwrap();
    let scan = super::decode_source_native_checkpoint(
        &mut std::io::Cursor::new(&bytes),
        bytes.len() as u64,
        &source,
    )
    .unwrap();
    assert_eq!(scan.revision, revision.id());
    assert_eq!(scan.semantic_context, *revision.semantic_context());
    assert_eq!(
        scan.non_relation_state,
        revision.state().clone().into_non_relation_state()
    );
    for (relation, issued) in &source.rows {
        let ranks = &scan.provenance[relation];
        assert_eq!(ranks.len(), issued.len());
        assert!(ranks.iter().zip(issued).all(|(record, (handle, _))| {
            record.handle == *handle && record.source_revision == revision.id()
        }));
    }
    let foreign = Cont375PinnedCheckpointSource {
        revision: RevisionId::new(revision.id().raw() + 1),
        ..source.clone()
    };
    assert!(
        super::stream_source_native_revision457(
            revision.id(),
            revision.semantic_context(),
            kernel_model::ModelNonRelationView {
                carriers: &revision.state().model.carriers,
                fields: &revision.state().model.fields,
                lifecycle: &revision.state().lifecycle,
            },
            &foreign,
            &mut |_| Ok(()),
        )
        .is_err()
    );
}

#[test]
fn cont1028_pinned_rowless_frame_rejects_foreign_rows_handles_and_trailing_bytes() {
    let (revision, _) = complex_revision();
    let source = Cont375PinnedCheckpointSource::from_revision(&revision);
    let candidate = revision.clone_rowless_candidate_without_rows();
    let mut bytes = Vec::new();
    super::stream_source_native_revision457(
        revision.id(),
        revision.semantic_context(),
        candidate.non_relation_view(),
        &source,
        &mut |chunk| {
            bytes.extend_from_slice(chunk);
            Ok(())
        },
    )
    .unwrap();
    super::verify_pinned_rowless_frame1028(&bytes, &candidate, &source).unwrap();
    let mut trailing = bytes.clone();
    trailing.push(0);
    assert!(super::verify_pinned_rowless_frame1028(&trailing, &candidate, &source).is_err());
    assert!(
        super::verify_pinned_rowless_frame1028(&bytes[..bytes.len() - 1], &candidate, &source)
            .is_err()
    );
    let relation = *source
        .rows
        .iter()
        .find(|(_, rows)| !rows.is_empty())
        .unwrap()
        .0;
    let mut wrong = source.clone();
    wrong.rows.get_mut(&relation).unwrap()[0].0.generation += 1;
    assert!(super::verify_pinned_rowless_frame1028(&bytes, &candidate, &wrong).is_err());
    let mut wrong = source.clone();
    wrong.rows.get_mut(&relation).unwrap()[0]
        .1
        .push(kernel_model::Value::I64(123));
    assert!(super::verify_pinned_rowless_frame1028(&bytes, &candidate, &wrong).is_err());
    let mut wrong = source.clone();
    wrong.rows.remove(&relation);
    assert!(super::verify_pinned_rowless_frame1028(&bytes, &candidate, &wrong).is_err());
}

#[test]
fn cont1072_retained_bootstrap_model_compares_every_byte_without_rebuilding() {
    use crate::binary_codec::{BinarySource, Cursor};
    let (revision, _) = complex_revision();
    let mut state = revision.state().clone();
    state.model.carriers.entry(sid(1_073_001)).or_default();
    state.model.fields.insert(
        (sid(1_073_002), EntityId::new(1)),
        Value::Text("x".repeat(3000).into()),
    );
    let state = state.into_non_relation_state();
    let mut model = Vec::new();
    super::state_codec::encode_non_relation_view457(&mut model, state.view()).unwrap();
    let mut framed = model.clone();
    framed.push(77);
    let mut cursor = Cursor::new(&framed);
    super::state_codec::verify_non_relation_view1072(&mut cursor, state.view()).unwrap();
    assert_eq!(cursor.u8().unwrap(), 77);
    for offset in 0..model.len() {
        let mut forged = model.clone();
        forged[offset] ^= 1;
        assert!(
            super::state_codec::verify_non_relation_view1072(
                &mut Cursor::new(&forged),
                state.view()
            )
            .is_err(),
            "offset {offset}"
        );
    }
    assert!(
        super::state_codec::verify_non_relation_view1072(
            &mut Cursor::new(&model[..model.len() - 1]),
            state.view()
        )
        .is_err()
    );

    let bytes = encode_revision(&revision).unwrap();
    let source = Cont375PinnedCheckpointSource::from_revision(&revision);
    let proposal =
        parse_checkpoint_bootstrap1072(&mut std::io::Cursor::new(&bytes), bytes.len() as u64, true)
            .unwrap();
    let (_, _, decoded, _, _) = decode_source_native_checkpoint_births390(
        &mut std::io::Cursor::new(&bytes),
        bytes.len() as u64,
        &source,
        &proposal,
    )
    .unwrap()
    .into_parts();
    assert_eq!(decoded, revision.state().clone().into_non_relation_state());
    let mut foreign = bytes.clone();
    let mut head = Cursor::new(&bytes);
    let version = head.u16().unwrap();
    head.u64().unwrap();
    decode_context(&mut head, version).unwrap();
    foreign[head.position()] ^= 1;
    assert!(
        decode_source_native_checkpoint_births390(
            &mut std::io::Cursor::new(&foreign),
            foreign.len() as u64,
            &source,
            &proposal,
        )
        .is_err()
    );
}

#[test]
fn cont1072_borrowed_canonical_bytes_compare_exact_chunks_and_length() {
    use crate::binary_codec::{BinarySource, Cursor};
    let mut scratch = [0; 1024];
    let expected: Vec<u8> = (0..4097).map(|i| (i % 251) as u8).collect();
    let mut framed = expected.clone();
    framed.push(42);
    let mut cursor = Cursor::new(&framed);
    cursor
        .validate_borrowed_bytes1072(&expected, &mut scratch)
        .unwrap();
    assert_eq!(cursor.u8().unwrap(), 42);
    for offset in [0, 1023, 1024, 2048, 4096] {
        let mut wrong = expected.clone();
        wrong[offset] ^= 1;
        assert!(
            Cursor::new(&wrong)
                .validate_borrowed_bytes1072(&expected, &mut scratch)
                .is_err()
        );
    }
    assert!(
        Cursor::new(&expected[..4096])
            .validate_borrowed_bytes1072(&expected, &mut scratch)
            .is_err()
    );
}

#[test]
fn cont1074_compact_checkpoint_exact_receipt_and_literal() {
    use crate::{
        DurableRevisionChange, DurableRevisionEffectRecord, DurableTransactionIntent,
        IdempotencyEpoch,
    };
    use kernel_change::RevisionEffectId;
    use kernel_semantics::{CarrierCommitEffect, CarrierMutation};
    use kernel_types::ClientTransactionId;
    use std::{collections::BTreeSet, sync::Arc};
    let (revision, registry) = complex_revision();
    let source = Cont375PinnedCheckpointSource::from_revision(&revision);
    let previous = RevisionId::new(revision.id().raw() - 1);
    let (relation, rows) = source
        .rows
        .iter()
        .find(|(_, rows)| !rows.is_empty())
        .unwrap();
    let (handle, row) = &rows[0];
    let carrier = Arc::new(kernel_model::Carrier::new_relation_occurrence(
        *relation,
        Arc::new(row.clone()),
        revision.id(),
        *handle,
        Arc::from([]),
    ));
    let id = RevisionEffectId(1);
    let mut record = DurableRevisionEffectRecord {
        atomic_group1213: None,
        id,
        prerequisites: BTreeSet::new(),
        transaction_epoch: IdempotencyEpoch::ZERO,
        transaction_id: ClientTransactionId::new(1),
        source_revision: previous,
        target_revision: revision.id(),
        intent: DurableTransactionIntent::RelationData {
            source_revision: previous,
            target_revision: revision.id(),
            semantic_revision: revision.semantic_revision(),
            relation_mutations: vec![].into(),
            client_guard_digest: None,
            causal_observations: vec![],
            causal_observation_groups: vec![],
            relational_causal_observations: vec![],
            semantic_modules: vec![],
            retention805: None,
        },
        change: DurableRevisionChange::RelationData {
            semantic_revision: revision.semantic_revision(),
            relation_mutations: vec![],
            carrier_effect: Some(CarrierCommitEffect::new(
                previous,
                revision.id(),
                vec![CarrierMutation::Create {
                    new: carrier.clone(),
                }],
            )),
        },
    };
    let map: crate::store::CausalEffectsH0007 =
        [(id, Arc::new(record.clone()))].into_iter().collect();
    let receipts = super::ReceiptIndex1074::new(&map).unwrap();
    let empty_map = crate::store::CausalEffectsH0007::default();
    let empty = super::ReceiptIndex1074::new(&empty_map).unwrap();
    let mut compact = vec![];
    let mut literal = vec![];
    let view = revision.clone_rowless_candidate_without_rows();
    for (index, bytes) in [(&receipts, &mut compact), (&empty, &mut literal)] {
        super::stream_compact_native1074(
            revision.id(),
            revision.semantic_context(),
            view.non_relation_view(),
            &source,
            index,
            &mut |chunk| {
                bytes.extend_from_slice(chunk);
                Ok(())
            },
        )
        .unwrap();
    }
    assert_ne!(compact, literal);
    let scan =
        |bytes: &[u8], index: &super::ReceiptIndex1074<'_>, src: &Cont375PinnedCheckpointSource| {
            super::decode_source_native_checkpoint1074(
                &mut std::io::Cursor::new(bytes),
                bytes.len() as u64,
                src,
                Some(index),
            )
        };
    scan(&compact, &receipts, &source).unwrap();
    assert!(scan(&literal, &empty, &source).is_ok());
    assert!(scan(&compact, &empty, &source).is_err());
    for len in [0, compact.len() / 2, compact.len() - 1] {
        assert!(scan(&compact[..len], &receipts, &source).is_err());
    }
    let mut wrong = source.clone();
    wrong.rows.get_mut(relation).unwrap()[0]
        .1
        .push(Value::I64(987));
    assert!(scan(&compact, &receipts, &wrong).is_err());
    wrong = source.clone();
    wrong.rows.get_mut(relation).unwrap()[0].0.generation += 1;
    assert!(scan(&compact, &receipts, &wrong).is_err());
    let proposal = super::parse_checkpoint_bootstrap1074(
        &mut std::io::Cursor::new(&compact),
        compact.len() as u64,
        true,
        Some(&receipts),
    )
    .unwrap();
    assert!(
        super::decode_source_native_checkpoint_births1074(
            &mut std::io::Cursor::new(&compact),
            compact.len() as u64,
            &source,
            &proposal,
            Some(&receipts)
        )
        .is_ok()
    );
    let metadata = crate::metadata::DurableStoreMetadata {
        revision_effects: map.clone(),
        ..Default::default()
    };
    let full = super::decode_revision_from_reader1074(
        &mut std::io::Cursor::new(&compact),
        compact.len() as u64,
        &registry,
        &metadata,
    )
    .unwrap();
    for (rel, rows) in &source.rows {
        assert_eq!(
            full.state()
                .model
                .relations
                .get(rel)
                .unwrap()
                .iter()
                .collect::<Vec<_>>(),
            rows.iter().map(|(_, row)| row).collect::<Vec<_>>()
        );
    }
    record.id = RevisionEffectId(2);
    let mut ambiguous = map.clone();
    ambiguous.insert(record.id, Arc::new(record));
    assert!(
        scan(
            &compact,
            &super::ReceiptIndex1074::new(&ambiguous).unwrap(),
            &source
        )
        .is_err()
    );
}

#[test]
fn cont1169_pre_release_checkpoint_and_context_versions_are_rejected() {
    use crate::binary_codec::Cursor;
    let (revision, registry) = complex_revision();
    let source = Cont375PinnedCheckpointSource::from_revision(&revision);
    let canonical = encode_revision(&revision).unwrap();
    let length = canonical.len() as u64;
    let proposal =
        parse_checkpoint_bootstrap1072(&mut std::io::Cursor::new(&canonical), length, true)
            .unwrap();
    let mut context = Vec::new();
    encode_context(&mut context, revision.semantic_context()).unwrap();
    for obsolete in [0u16, 1, 2, 5, u16::MAX] {
        let mut bytes = canonical.clone();
        bytes[..2].copy_from_slice(&obsolete.to_le_bytes());
        assert!(matches!(
            decode_revision(&bytes, &registry),
            Err(crate::DurabilityError::Corruption {
                reason: "unsupported checkpoint codec version",
                ..
            })
        ));
        assert!(
            decode_revision_from_reader(&mut std::io::Cursor::new(&bytes), length, &registry)
                .is_err()
        );
        assert!(
            decode_source_native_checkpoint(&mut std::io::Cursor::new(&bytes), length, &source)
                .is_err()
        );
        assert!(
            decode_source_native_checkpoint_births390(
                &mut std::io::Cursor::new(&bytes),
                length,
                &source,
                &proposal
            )
            .is_err()
        );
        assert!(
            parse_unadmitted_checkpoint_bootstrap(&mut std::io::Cursor::new(&bytes), length)
                .is_err()
        );
        assert!(matches!(
            decode_context(&mut Cursor::new(&context), obsolete),
            Err(crate::DurabilityError::Corruption {
                reason: "unsupported semantic-context codec version",
                ..
            })
        ));
    }
    assert_eq!(
        decode_revision(&canonical, &registry).unwrap().id(),
        revision.id()
    );
    assert!(
        decode_source_native_checkpoint(&mut std::io::Cursor::new(&canonical), length, &source)
            .is_ok()
    );
}
