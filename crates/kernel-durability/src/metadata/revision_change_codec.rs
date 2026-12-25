use std::sync::Arc;

use kernel_model::{Carrier, CarrierOwner, CarrierSemanticCoordinate};
use kernel_semantics::{
    CarrierCommitEffect, CarrierDeleteOrder1110, CarrierMutation, SourceOccurrenceHandle,
};
use kernel_types::{RevisionId, SemanticId, SemanticRevision, StableRowHandle};

use crate::binary_codec::{
    BinarySink, BinarySource, encode_rows, push_bytes, push_len, push_u64, push_u128,
};
use crate::domain::DurableRevisionChange;
use crate::runtime::CodecError;

use super::{
    decode_model_delta, decode_relation_mutations, encode_model_delta, encode_relation_mutations,
};

pub(crate) fn encode_revision_change(
    out: &mut impl BinarySink,
    change: &DurableRevisionChange,
) -> Result<(), CodecError> {
    match change {
        DurableRevisionChange::RelationData {
            semantic_revision,
            relation_mutations,
            carrier_effect,
        } => {
            if let Some(effect) = carrier_effect {
                // Current-format Single-Carrier framing: row-shaped protocol intent is
                // persisted by DurableTransactionIntent, while the realized semantic
                // transition is persisted exactly once as Carrier authority.
                out.push(8);
                push_u64(out, semantic_revision.schema.raw());
                push_u64(out, semantic_revision.environment.raw());
                encode_carrier_effect(out, effect)?;
            } else {
                out.push(1);
                push_u64(out, semantic_revision.schema.raw());
                push_u64(out, semantic_revision.environment.raw());
                encode_relation_mutations(out, relation_mutations)?;
            }
        }
        DurableRevisionChange::MixedRevision {
            semantic_revision,
            relation_mutations,
            model_delta,
            model_complement,
            carrier_effect,
        } => {
            out.push(if carrier_effect.is_some() { 9 } else { 2 });
            push_u64(out, semantic_revision.schema.raw());
            push_u64(out, semantic_revision.environment.raw());
            if carrier_effect.is_none() {
                encode_relation_mutations(out, relation_mutations)?;
            }
            encode_model_delta(out, model_delta)?;
            match model_complement {
                None => out.push(0),
                Some(complement) => {
                    out.push(1);
                    encode_model_delta(out, complement)?;
                }
            }
            if let Some(effect) = carrier_effect {
                encode_carrier_effect(out, effect)?;
            }
        }
        DurableRevisionChange::FullRevision => out.push(10),
        DurableRevisionChange::FullRevisionAndMaterializations => out.push(11),
        DurableRevisionChange::SchemaMigration => out.push(12),
    }
    Ok(())
}

fn decode_semantic_revision(
    cursor: &mut impl BinarySource,
) -> Result<SemanticRevision, &'static str> {
    Ok(SemanticRevision::new(
        kernel_types::SchemaRevisionId::new(cursor.u64()?),
        kernel_types::SemanticEnvId::new(cursor.u64()?),
    ))
}

fn decode_optional_model_complement(
    cursor: &mut impl BinarySource,
) -> Result<Option<Box<crate::domain::DurableModelDelta>>, &'static str> {
    match cursor.u8()? {
        0 => Ok(None),
        1 => Ok(Some(Box::new(decode_model_delta(cursor)?))),
        _ => Err("invalid realized model complement tag"),
    }
}

pub(crate) fn decode_revision_change(
    cursor: &mut impl BinarySource,
) -> Result<DurableRevisionChange, &'static str> {
    match cursor.u8()? {
        1 => Ok(DurableRevisionChange::RelationData {
            semantic_revision: decode_semantic_revision(cursor)?,
            relation_mutations: decode_relation_mutations(cursor)?,
            carrier_effect: None,
        }),
        8 => Ok(DurableRevisionChange::RelationData {
            semantic_revision: decode_semantic_revision(cursor)?,
            relation_mutations: Vec::new(),
            carrier_effect: Some(decode_carrier_effect(cursor)?),
        }),
        9 => {
            let semantic_revision = decode_semantic_revision(cursor)?;
            let model_delta = decode_model_delta(cursor)?;
            let model_complement = decode_optional_model_complement(cursor)?;
            Ok(DurableRevisionChange::MixedRevision {
                semantic_revision,
                relation_mutations: Vec::new(),
                model_delta,
                model_complement,
                carrier_effect: Some(decode_carrier_effect(cursor)?),
            })
        }
        2 => {
            let semantic_revision = decode_semantic_revision(cursor)?;
            let relation_mutations = decode_relation_mutations(cursor)?;
            let model_delta = decode_model_delta(cursor)?;
            let model_complement = decode_optional_model_complement(cursor)?;
            Ok(DurableRevisionChange::MixedRevision {
                semantic_revision,
                relation_mutations,
                model_delta,
                model_complement,
                carrier_effect: None,
            })
        }
        10 => Ok(DurableRevisionChange::FullRevision),
        11 => Ok(DurableRevisionChange::FullRevisionAndMaterializations),
        12 => Ok(DurableRevisionChange::SchemaMigration),
        _ => Err("invalid durable revision change tag"),
    }
}

fn encode_carrier_owner(out: &mut impl BinarySink, owner: CarrierOwner) -> Result<(), CodecError> {
    match owner {
        CarrierOwner::Entity(entity) => {
            out.push(0);
            push_u128(out, entity.raw());
        }
        CarrierOwner::Relation(relation) => {
            out.push(1);
            push_u128(out, relation.raw());
        }
        CarrierOwner::MigrationUnboundRelation => return Err(CodecError::CollectionTooLarge),
    }
    Ok(())
}

fn decode_carrier_owner(cursor: &mut impl BinarySource) -> Result<CarrierOwner, &'static str> {
    match cursor.u8()? {
        0 => Ok(CarrierOwner::Entity(kernel_types::EntityId::new(
            cursor.u128()?,
        ))),
        1 => Ok(CarrierOwner::Relation(SemanticId::new(cursor.u128()?))),
        _ => Err("invalid durable Carrier owner tag"),
    }
}

fn encode_handle(out: &mut impl BinarySink, handle: StableRowHandle) -> Result<(), CodecError> {
    push_u64(
        out,
        u64::try_from(handle.slot).map_err(|_| CodecError::LengthOverflow)?,
    );
    push_u64(out, handle.generation);
    Ok(())
}

fn decode_handle(cursor: &mut impl BinarySource) -> Result<StableRowHandle, &'static str> {
    Ok(StableRowHandle {
        slot: usize::try_from(cursor.u64()?).map_err(|_| "Carrier slot exceeds usize")?,
        generation: cursor.u64()?,
    })
}

fn encode_source(
    out: &mut impl BinarySink,
    source: SourceOccurrenceHandle,
) -> Result<(), CodecError> {
    push_u64(out, source.revision.raw());
    encode_carrier_owner(out, source.owner)?;
    encode_handle(out, source.occurrence)
}

fn decode_source(cursor: &mut impl BinarySource) -> Result<SourceOccurrenceHandle, &'static str> {
    Ok(SourceOccurrenceHandle::new(
        RevisionId::new(cursor.u64()?),
        decode_carrier_owner(cursor)?,
        decode_handle(cursor)?,
    ))
}

pub(crate) fn encode_carrier(
    out: &mut impl BinarySink,
    carrier: &Carrier,
) -> Result<(), CodecError> {
    encode_carrier_owner(out, carrier.owner())?;
    push_u64(out, carrier.source_revision().raw());
    encode_handle(out, carrier.occurrence())?;
    push_len(out, carrier.semantic_coordinates().len())?;
    for coordinate in carrier.semantic_coordinates() {
        push_u128(out, coordinate.coordinate().raw());
        push_u128(out, coordinate.equivalence().raw());
        push_bytes(out, coordinate.key())?;
    }
    if let Some(row) = carrier.relation_row() {
        out.push(1);
        encode_rows(out, std::slice::from_ref(row))?;
    } else {
        out.push(0);
        push_bytes(out, carrier.frame())?;
    }
    Ok(())
}

fn decode_carrier(
    cursor: &mut impl BinarySource,
    empty_coordinates: &mut Option<Arc<[CarrierSemanticCoordinate]>>,
) -> Result<Arc<Carrier>, &'static str> {
    let owner = decode_carrier_owner(cursor)?;
    let source_revision = RevisionId::new(cursor.u64()?);
    let occurrence = decode_handle(cursor)?;
    let count = cursor.len()?;
    let coordinates: Arc<[CarrierSemanticCoordinate]> = if count == 0 {
        Arc::clone(empty_coordinates.get_or_insert_with(|| Arc::from([])))
    } else {
        let mut coordinates = Vec::with_capacity(cursor.bounded_capacity(count));
        for _ in 0..count {
            coordinates.push(CarrierSemanticCoordinate::new(
                SemanticId::new(cursor.u128()?),
                SemanticId::new(cursor.u128()?),
                {
                    let len = cursor.len()?;
                    cursor.take_owned(len)?
                },
            ));
        }
        coordinates.into()
    };
    let carrier = match cursor.u8()? {
        0 => {
            let CarrierOwner::Entity(entity) = owner else {
                return Err("opaque durable Carrier must be entity-owned");
            };
            Carrier::new(
                {
                    let len = cursor.len()?;
                    cursor.take_owned(len)?
                },
                entity,
                source_revision,
                occurrence,
                coordinates,
            )
        }
        1 => {
            if cursor.len()? != 1 {
                return Err("durable relation Carrier must contain exactly one row");
            }
            let columns = cursor.len()?;
            let mut row = Vec::with_capacity(cursor.bounded_capacity(columns));
            for _ in 0..columns {
                row.push(cursor.value(0)?);
            }
            match owner {
                CarrierOwner::Relation(relation) => Carrier::new_relation_occurrence(
                    relation,
                    Arc::new(row),
                    source_revision,
                    occurrence,
                    coordinates,
                ),
                CarrierOwner::Entity(entity) => Carrier::new_relation_row(
                    Arc::new(row),
                    entity,
                    source_revision,
                    occurrence,
                    coordinates,
                ),
                CarrierOwner::MigrationUnboundRelation => {
                    return Err("migration-unbound Carrier is not durable authority");
                }
            }
        }
        _ => return Err("invalid durable Carrier payload tag"),
    };
    Ok(Arc::new(carrier))
}

fn encode_carrier_effect(
    out: &mut impl BinarySink,
    effect: &CarrierCommitEffect,
) -> Result<(), CodecError> {
    encode_carrier_effect_retry_h0002(out, effect, true)
}

fn encode_carrier_effect_retry_h0002(
    out: &mut impl BinarySink,
    effect: &CarrierCommitEffect,
    include_order: bool,
) -> Result<(), CodecError> {
    push_u64(out, effect.source_revision().raw());
    push_u64(out, effect.target_revision().raw());
    push_len(out, effect.mutations().len())?;
    for mutation in effect.mutations() {
        match mutation {
            CarrierMutation::Create { new } => {
                out.push(0);
                encode_carrier(out, new)?;
            }
            CarrierMutation::Update { source, old, new } => {
                out.push(1);
                encode_source(out, *source)?;
                encode_carrier(out, old)?;
                encode_carrier(out, new)?;
            }
            CarrierMutation::Delete { source, old } => {
                let order = if include_order {
                    effect.delete_order_for1110(*source)
                } else {
                    None
                };
                out.push(if order.is_some() { 3 } else { 2 });
                encode_source(out, *source)?;
                encode_carrier(out, old)?;
                if let Some(proof) = order {
                    out.push(u8::from(proof.explicit));
                    out.push(u8::from(proof.predecessor.is_some()));
                    if let Some(handle) = proof.predecessor {
                        encode_handle(out, handle)?;
                    }
                }
            }
        }
    }
    Ok(())
}

/// Commit the same canonical mutation sequence used by the native WAL codec.
/// The two domains preserve the existing optional submitted delete-order rule.
pub(crate) fn carrier_retry_digest_h0002(
    effect: &CarrierCommitEffect,
    include_order: bool,
) -> Result<[u8; 32], CodecError> {
    use sha2::{Digest, Sha256};
    struct Sink(Sha256);
    impl BinarySink for Sink {
        fn push(&mut self, byte: u8) {
            self.0.update([byte]);
        }
        fn extend_from_slice(&mut self, bytes: &[u8]) {
            self.0.update(bytes);
        }
    }
    let mut sink = Sink(Sha256::new());
    sink.extend_from_slice(b"CFMD-H0002-CARRIER-RETRY-v1\0");
    sink.push(u8::from(include_order));
    encode_carrier_effect_retry_h0002(&mut sink, effect, include_order)?;
    Ok(sink.0.finalize().into())
}

fn decode_carrier_effect(
    cursor: &mut impl BinarySource,
) -> Result<CarrierCommitEffect, &'static str> {
    let _phase = cfmd_allocator::AllocationPhase::start("cont1075_decode_carrier_effect");
    let source_revision = RevisionId::new(cursor.u64()?);
    let target_revision = RevisionId::new(cursor.u64()?);
    let count = cursor.len()?;
    let mut mutations = Vec::with_capacity(cursor.bounded_capacity(count));
    let mut empty_coordinates = None;
    let mut order = Vec::new_in(cfmd_allocator::MetadataAllocation);
    for _ in 0..count {
        mutations.push(match cursor.u8()? {
            0 => CarrierMutation::Create {
                new: decode_carrier(cursor, &mut empty_coordinates)?,
            },
            1 => CarrierMutation::Update {
                source: decode_source(cursor)?,
                old: decode_carrier(cursor, &mut empty_coordinates)?,
                new: decode_carrier(cursor, &mut empty_coordinates)?,
            },
            2 => CarrierMutation::Delete {
                source: decode_source(cursor)?,
                old: decode_carrier(cursor, &mut empty_coordinates)?,
            },
            3 => {
                let source = decode_source(cursor)?;
                let old = decode_carrier(cursor, &mut empty_coordinates)?;
                let explicit = match cursor.u8()? {
                    0 => false,
                    1 => true,
                    _ => return Err("invalid Carrier order marker"),
                };
                let predecessor = match cursor.u8()? {
                    0 => None,
                    1 => Some(decode_handle(cursor)?),
                    _ => return Err("invalid Carrier predecessor tag"),
                };
                order.push(CarrierDeleteOrder1110 {
                    source,
                    predecessor,
                    explicit,
                });
                CarrierMutation::Delete { source, old }
            }
            _ => return Err("invalid durable Carrier mutation tag"),
        });
    }
    CarrierCommitEffect::new(source_revision, target_revision, mutations)
        .with_delete_order1110(order)
        .ok_or("invalid Carrier deletion order certificate")
}

#[cfg(test)]
mod carrier_framing_tests {
    use super::*;
    use crate::binary_codec::Cursor;
    use crate::domain::{DurableModelDelta, DurableRevisionChange};
    use kernel_model::Value;
    use kernel_types::{EntityId, SchemaRevisionId, SemanticEnvId};

    #[test]
    fn mixed_revision_carrier_effect_roundtrips_exact_source_authority() {
        let relation = SemanticId::new(0x15_0001);
        let source_revision = RevisionId::new(41);
        let target_revision = RevisionId::new(42);
        let source_handle = StableRowHandle {
            slot: 17,
            generation: 3,
        };
        let coordinate = CarrierSemanticCoordinate::new(
            SemanticId::new(0x15_0002),
            SemanticId::new(0x15_0003),
            Arc::<[u8]>::from(&b"gamma"[..]),
        );
        let old = Arc::new(Carrier::new_relation_occurrence(
            relation,
            Arc::new(vec![Value::HistoricalEntityId {
                entity_type: SemanticId::new(0x15_0004),
                id: EntityId::new(9),
            }]),
            source_revision,
            source_handle,
            Arc::<[CarrierSemanticCoordinate]>::from([coordinate]),
        ));
        let effect = CarrierCommitEffect::new(
            source_revision,
            target_revision,
            vec![CarrierMutation::Delete {
                source: SourceOccurrenceHandle::new(
                    source_revision,
                    CarrierOwner::Relation(relation),
                    source_handle,
                ),
                old,
            }],
        );
        let mut proof = Vec::new_in(cfmd_allocator::MetadataAllocation);
        proof.push(kernel_semantics::CarrierDeleteOrder1110 {
            source: SourceOccurrenceHandle::new(
                source_revision,
                CarrierOwner::Relation(relation),
                source_handle,
            ),
            predecessor: Some(StableRowHandle {
                slot: 99,
                generation: 7,
            }),
            explicit: true,
        });
        let enriched = effect.clone().with_delete_order1110(proof).unwrap();
        assert!(enriched.matches_submitted_intent1110(&effect));
        for effect in [effect, enriched] {
            let change = DurableRevisionChange::MixedRevision {
                semantic_revision: SemanticRevision::new(
                    SchemaRevisionId::new(1),
                    SemanticEnvId::new(2),
                ),
                relation_mutations: Vec::new(),
                model_delta: DurableModelDelta::default(),
                model_complement: Some(Box::default()),
                carrier_effect: Some(effect.clone()),
            };

            let mut encoded = Vec::new();
            encode_revision_change(&mut encoded, &change).unwrap();
            let mut cursor = Cursor::new(&encoded);
            let decoded = decode_revision_change(&mut cursor).unwrap();
            cursor.finish().unwrap();
            assert_eq!(decoded, change);
            let DurableRevisionChange::MixedRevision {
                carrier_effect: Some(decoded_effect),
                ..
            } = decoded
            else {
                panic!("expected recovered Carrier framing");
            };
            assert_eq!(decoded_effect, effect);
        }
    }
}

#[cfg(test)]
mod cont1075_carrier_tests {
    use super::*;
    use crate::binary_codec::Cursor;
    use kernel_model::Value;

    #[test]
    fn cont1075_carrier_direct_row_and_shared_empty_coordinates() {
        let relation = SemanticId::new(7);
        let source = RevisionId::new(1);
        let target = RevisionId::new(2);
        let mutations: Vec<_> = (0..129)
            .map(|slot| CarrierMutation::Create {
                new: Arc::new(Carrier::new_relation_occurrence(
                    relation,
                    Arc::new(vec![Value::I64(slot as i64)]),
                    target,
                    StableRowHandle {
                        slot,
                        generation: 0,
                    },
                    Arc::<[CarrierSemanticCoordinate]>::from([]),
                )),
            })
            .collect();
        let effect = CarrierCommitEffect::new(source, target, mutations);
        let mut wire = Vec::new();
        encode_carrier_effect(&mut wire, &effect).unwrap();
        let mut cursor = Cursor::new(&wire);
        let decoded = decode_carrier_effect(&mut cursor).unwrap();
        assert_eq!(decoded, effect);
        assert!(cursor.finish().is_ok());
        let first = decoded.mutations()[0]
            .replacement()
            .unwrap()
            .semantic_coordinates();
        for mutation in decoded.mutations() {
            let coords = mutation.replacement().unwrap().semantic_coordinates();
            assert!(std::ptr::eq(first, coords));
        }
        let mut reencoded = Vec::new();
        encode_carrier_effect(&mut reencoded, &decoded).unwrap();
        assert_eq!(wire, reencoded);
    }
}

#[cfg(test)]
#[test]
fn cont1169_rejects_obsolete_duplicate_carrier_change_tags() {
    use crate::binary_codec::Cursor;
    use crate::domain::DurableModelDelta;
    let source = RevisionId::new(1);
    let target = RevisionId::new(2);
    let semantic_revision = SemanticRevision::new(
        kernel_types::SchemaRevisionId::new(1),
        kernel_types::SemanticEnvId::new(1),
    );
    let effect = CarrierCommitEffect::new(source, target, vec![]);
    for change in [
        DurableRevisionChange::RelationData {
            semantic_revision,
            relation_mutations: vec![],
            carrier_effect: Some(effect.clone()),
        },
        DurableRevisionChange::MixedRevision {
            semantic_revision,
            relation_mutations: vec![],
            model_delta: DurableModelDelta::default(),
            model_complement: None,
            carrier_effect: Some(effect),
        },
    ] {
        let mut current = Vec::new();
        encode_revision_change(&mut current, &change).unwrap();
        let mut cursor = Cursor::new(&current);
        assert_eq!(decode_revision_change(&mut cursor).unwrap(), change);
        cursor.finish().unwrap();
        // Reproduce the retired layout exactly: old tag followed by schema,
        // environment and the duplicate (empty) row mutation section.
        let old_tag = match current[0] {
            8 => 7,
            9 => 6,
            _ => panic!("Carrier encoding"),
        };
        let mut old = current[..17].to_vec();
        old[0] = old_tag;
        encode_relation_mutations(&mut old, &[]).unwrap();
        old.extend_from_slice(&current[17..]);
        assert_eq!(
            decode_revision_change(&mut Cursor::new(&old)),
            Err("invalid durable revision change tag")
        );
    }
}
