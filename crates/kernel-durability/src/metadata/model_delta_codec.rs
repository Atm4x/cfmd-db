use kernel_types::{EntityId, SemanticId};

use crate::binary_codec::{BinarySource, encode_value, push_len, push_u128};
use crate::domain::{
    DurableCarrierPatch, DurableFieldPatch, DurableKeepsAlivePatch, DurableModelDelta,
};
use crate::runtime::CodecError;

fn encode_entities(
    out: &mut impl crate::binary_codec::BinarySink,
    entities: &[EntityId],
) -> Result<(), CodecError> {
    push_len(out, entities.len())?;
    for entity in entities {
        push_u128(out, entity.raw());
    }
    Ok(())
}

fn decode_entities(cursor: &mut impl BinarySource) -> Result<Vec<EntityId>, &'static str> {
    let count = entity_roster_len1711(cursor)?;
    let mut entities = Vec::with_capacity(count);
    decode_entity_atoms1711(cursor, count, |id| entities.push(id))?;
    Ok(entities)
}

/// One reusable typed buffer per admitted delta. Each raw sequence is still
/// fully read and strictly validated; only one eventual ValueAllocation is
/// created per distinct exact roster. No retained table or probabilistic key.
/// Group by length first, then compare the complete raw EntityId sequence.
struct DecodeRosterPool1711 {
    scratch: Vec<EntityId, cfmd_allocator::MetadataAllocation>,
    owners: std::collections::BTreeMap<
        usize,
        std::collections::BTreeSet<cfmd_allocator::PayloadVec<EntityId>>,
    >,
}
impl DecodeRosterPool1711 {
    fn new() -> Self {
        Self {
            scratch: Vec::new_in(cfmd_allocator::MetadataAllocation),
            owners: Default::default(),
        }
    }
    fn decode(
        &mut self,
        cursor: &mut impl BinarySource,
    ) -> Result<cfmd_allocator::PayloadVec<EntityId>, &'static str> {
        let count = entity_roster_len1711(cursor)?;
        self.scratch.clear();
        if count == 0 {
            return Ok(cfmd_allocator::PayloadVec::new());
        }
        self.scratch
            .try_reserve_exact(count)
            .map_err(|_| "entity roster scratch allocation failed")?;
        decode_entity_atoms1711(cursor, count, |id| self.scratch.push(id))?;
        let owners = self.owners.entry(count).or_default();
        if let Some(owner) = owners.get(self.scratch.as_slice()) {
            return Ok(owner.clone());
        }
        let result = self
            .scratch
            .iter()
            .copied()
            .collect::<cfmd_allocator::PayloadVec<_>>();
        owners.insert(result.clone());
        Ok(result)
    }
}
fn entity_roster_len1711(cursor: &mut impl BinarySource) -> Result<usize, &'static str> {
    let count = cursor.len()?;
    if count as u64 > cursor.remaining() / 16 {
        return Err("truncated entity id collection");
    }
    Ok(count)
}

fn decode_entity_atoms1711(
    cursor: &mut impl BinarySource,
    count: usize,
    mut push_entity: impl FnMut(EntityId),
) -> Result<(), &'static str> {
    let mut previous = None;
    let mut push = |raw| {
        let entity = EntityId::new(raw);
        if previous.is_some_and(|prior| prior >= entity) {
            return Err("entity ids are not strictly sorted");
        }
        previous = Some(entity);
        push_entity(entity);
        Ok(())
    };
    if count <= 8 {
        for _ in 0..count {
            push(cursor.u128()?)?;
        }
    } else {
        let mut scratch = [0u8; 1024];
        let mut remaining = count;
        while remaining != 0 {
            let batch = remaining.min(scratch.len() / 16);
            let bytes = &mut scratch[..batch * 16];
            cursor.read_exact_into(bytes)?;
            for raw in bytes.as_chunks::<16>().0 {
                push(u128::from_le_bytes(*raw))?;
            }
            remaining -= batch;
        }
    }
    Ok(())
}

fn encode_bool(out: &mut impl crate::binary_codec::BinarySink, value: bool) {
    out.push(u8::from(value));
}

fn decode_bool(cursor: &mut impl BinarySource) -> Result<bool, &'static str> {
    match cursor.u8()? {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err("invalid bool encoding"),
    }
}

pub(crate) fn encode_model_delta(
    out: &mut impl crate::binary_codec::BinarySink,
    delta: &DurableModelDelta,
) -> Result<(), CodecError> {
    push_len(out, delta.carriers.len())?;
    for patch in &delta.carriers {
        push_u128(out, patch.carrier.raw());
        encode_bool(out, patch.target_present);
        encode_entities(out, &patch.inserted)?;
        encode_entities(out, &patch.removed)?;
    }

    push_len(out, delta.fields.len())?;
    for patch in &delta.fields {
        push_u128(out, patch.field.raw());
        push_u128(out, patch.owner.raw());
        match &patch.value {
            None => out.push(0),
            Some(value) => {
                out.push(1);
                encode_value(out, value, 0)?;
            }
        }
    }

    encode_entities(out, &delta.lifecycle_entities_inserted)?;
    encode_entities(out, &delta.lifecycle_entities_removed)?;
    encode_entities(out, &delta.lifecycle_roots_inserted)?;
    encode_entities(out, &delta.lifecycle_roots_removed)?;

    push_len(out, delta.lifecycle_keeps_alive.len())?;
    for patch in &delta.lifecycle_keeps_alive {
        push_u128(out, patch.parent.raw());
        encode_bool(out, patch.target_present);
        encode_entities(out, &patch.inserted)?;
        encode_entities(out, &patch.removed)?;
    }
    Ok(())
}

pub(crate) fn decode_model_delta(
    cursor: &mut impl BinarySource,
) -> Result<DurableModelDelta, &'static str> {
    let _phase = cfmd_allocator::AllocationPhase::start("cont1075_decode_model_delta");
    let mut pool = DecodeRosterPool1711::new();
    let carrier_count = cursor.len()?;
    let mut carriers = Vec::with_capacity(cursor.bounded_capacity(carrier_count));
    let mut previous_carrier = None;
    for _ in 0..carrier_count {
        let carrier = SemanticId::new(cursor.u128()?);
        if previous_carrier.is_some_and(|prior| prior >= carrier) {
            return Err("carrier patches are not strictly sorted");
        }
        previous_carrier = Some(carrier);
        let target_present = decode_bool(cursor)?;
        let inserted = pool.decode(cursor)?;
        let removed = pool.decode(cursor)?;
        if inserted
            .iter()
            .any(|entity| removed.binary_search(entity).is_ok())
        {
            return Err("carrier patch inserts and removes the same entity");
        }
        carriers.push(DurableCarrierPatch {
            carrier,
            target_present,
            inserted: inserted.into(),
            removed: removed.into(),
        });
    }

    let field_count = cursor.len()?;
    let mut fields = Vec::with_capacity(cursor.bounded_capacity(field_count));
    let mut previous_field = None;
    for _ in 0..field_count {
        let field = SemanticId::new(cursor.u128()?);
        let owner = EntityId::new(cursor.u128()?);
        let key = (field, owner);
        if previous_field.is_some_and(|prior| prior >= key) {
            return Err("field patches are not strictly sorted");
        }
        previous_field = Some(key);
        let value = match cursor.u8()? {
            0 => None,
            1 => Some(cursor.value(0)?),
            _ => return Err("invalid field patch value tag"),
        };
        fields.push(DurableFieldPatch {
            field,
            owner,
            value,
        });
    }

    let lifecycle_entities_inserted = pool.decode(cursor)?;
    let lifecycle_entities_removed = pool.decode(cursor)?;
    let lifecycle_roots_inserted = pool.decode(cursor)?;
    let lifecycle_roots_removed = pool.decode(cursor)?;
    if lifecycle_entities_inserted
        .iter()
        .any(|entity| lifecycle_entities_removed.binary_search(entity).is_ok())
        || lifecycle_roots_inserted
            .iter()
            .any(|entity| lifecycle_roots_removed.binary_search(entity).is_ok())
    {
        return Err("lifecycle patch inserts and removes the same entity");
    }

    let keeps_count = cursor.len()?;
    let mut lifecycle_keeps_alive = Vec::with_capacity(cursor.bounded_capacity(keeps_count));
    let mut previous_parent = None;
    for _ in 0..keeps_count {
        let parent = EntityId::new(cursor.u128()?);
        if previous_parent.is_some_and(|prior| prior >= parent) {
            return Err("keeps-alive patches are not strictly sorted");
        }
        previous_parent = Some(parent);
        let target_present = decode_bool(cursor)?;
        let inserted = decode_entities(cursor)?;
        let removed = decode_entities(cursor)?;
        if inserted
            .iter()
            .any(|entity| removed.binary_search(entity).is_ok())
        {
            return Err("keeps-alive patch inserts and removes the same entity");
        }
        lifecycle_keeps_alive.push(DurableKeepsAlivePatch {
            parent,
            target_present,
            inserted,
            removed,
        });
    }

    Ok(DurableModelDelta::from_checked_roster_parts1711(
        crate::DurableModelDeltaFields {
            carriers,
            fields,
            lifecycle_entities_inserted: lifecycle_entities_inserted.into(),
            lifecycle_entities_removed: lifecycle_entities_removed.into(),
            lifecycle_roots_inserted: lifecycle_roots_inserted.into(),
            lifecycle_roots_removed: lifecycle_roots_removed.into(),
            lifecycle_keeps_alive,
        },
    ))
}

#[cfg(test)]
mod cont1075_tests {
    use super::*;
    use crate::binary_codec::{Cursor, ReadBinarySource};
    use std::io::{Read, Result as IoResult};

    struct Fragmented<'a>(&'a [u8]);
    impl Read for Fragmented<'_> {
        fn read(&mut self, dst: &mut [u8]) -> IoResult<usize> {
            let n = dst.len().min(self.0.len()).min(7);
            dst[..n].copy_from_slice(&self.0[..n]);
            self.0 = &self.0[n..];
            Ok(n)
        }
    }

    #[test]
    fn cont1705_model_payload_matches_independent_existing_wire_and_borrowed_decode() {
        // Construct the legacy exact bytes by geometry rather than calling
        // the production encoder to generate its own expectation.
        fn put_list(out: &mut Vec<u8>, ids: &[u128]) {
            out.extend_from_slice(&(ids.len() as u32).to_le_bytes());
            for id in ids {
                out.extend_from_slice(&id.to_le_bytes());
            }
        }
        let mut wire = Vec::new();
        wire.extend_from_slice(&1u32.to_le_bytes()); // carrier count
        wire.extend_from_slice(&53u128.to_le_bytes());
        wire.push(1);
        put_list(&mut wire, &[2, 9]);
        put_list(&mut wire, &[19]);
        wire.extend_from_slice(&1u32.to_le_bytes()); // field count
        wire.extend_from_slice(&54u128.to_le_bytes());
        wire.extend_from_slice(&2u128.to_le_bytes());
        wire.push(0); // absent field
        for ids in [&[2, 9][..], &[19], &[2], &[19]] {
            put_list(&mut wire, ids);
        }
        wire.extend_from_slice(&1u32.to_le_bytes()); // keepsalive count
        wire.extend_from_slice(&2u128.to_le_bytes());
        wire.push(1);
        put_list(&mut wire, &[9]);
        put_list(&mut wire, &[]);
        let owned = DurableModelDelta::from_parts(crate::DurableModelDeltaFields {
            carriers: vec![DurableCarrierPatch {
                carrier: SemanticId::new(53),
                target_present: true,
                inserted: (vec![EntityId::new(2), EntityId::new(9)]).into(),
                removed: (vec![EntityId::new(19)]).into(),
            }],
            fields: vec![DurableFieldPatch {
                field: SemanticId::new(54),
                owner: EntityId::new(2),
                value: None,
            }],
            lifecycle_entities_inserted: (vec![EntityId::new(2), EntityId::new(9)]).into(),
            lifecycle_entities_removed: (vec![EntityId::new(19)]).into(),
            lifecycle_roots_inserted: (vec![EntityId::new(2)]).into(),
            lifecycle_roots_removed: (vec![EntityId::new(19)]).into(),
            lifecycle_keeps_alive: vec![DurableKeepsAlivePatch {
                parent: EntityId::new(2),
                target_present: true,
                inserted: vec![EntityId::new(9)],
                removed: vec![],
            }],
        });
        let mut written = Vec::new();
        encode_model_delta(&mut written, &owned).unwrap();
        assert_eq!(written, wire);
        let mut stream = Fragmented(&wire);
        let mut input = ReadBinarySource::new(&mut stream, wire.len() as u64);
        let independent = decode_model_delta(&mut input).unwrap();
        assert_eq!(input.remaining(), 0);
        assert_eq!(independent, owned);
        assert!(!independent.shares_owner1705(&owned));
        let shared = independent.clone();
        assert!(independent.shares_owner1705(&shared));
        let mut roundtrip = Vec::new();
        encode_model_delta(&mut roundtrip, &shared).unwrap();
        assert_eq!(roundtrip, wire);
    }

    #[test]
    fn cont1711_same_roster_bytes_share_one_owner_not_the_semantic_roles() {
        use cfmd_allocator::PayloadVec;
        use std::collections::BTreeSet;
        let primary: Vec<_> = (0..4096u128).map(|i| EntityId::new(i * 3 + 9)).collect();
        let mut independent = primary.clone();
        independent[200] = EntityId::new(independent[200].raw() + 1);
        assert!(independent.windows(2).all(|p| p[0] < p[1]));
        let make = |values: &[EntityId]| values.iter().copied().collect::<PayloadVec<_>>();
        let patch = |scope, values: &[EntityId]| DurableCarrierPatch {
            carrier: SemanticId::new(scope),
            target_present: true,
            inserted: make(values),
            removed: PayloadVec::new(),
        };
        let single = DurableModelDelta::from_parts(crate::DurableModelDeltaFields {
            carriers: vec![patch(100, &primary), patch(101, &independent)],
            lifecycle_entities_inserted: make(&primary),
            lifecycle_roots_inserted: make(&primary),
            ..Default::default()
        });
        let owners = |d: &DurableModelDelta| {
            let lists = [
                &d.carriers[0].inserted,
                &d.carriers[1].inserted,
                &d.lifecycle_entities_inserted,
                &d.lifecycle_roots_inserted,
            ];
            lists
                .into_iter()
                .map(|p| p.as_ptr())
                .collect::<BTreeSet<_>>()
        };
        assert_eq!(owners(&single).len(), 2);
        let one = PayloadVec::<EntityId>::requested_layout_bytes(4096).unwrap();
        println!(
            "CONT1711 verified roster owner geometry {} -> {} B (4 independently built lists, two distinct raws)",
            4 * one,
            2 * one
        );
        let mut encoded = Vec::new();
        encode_model_delta(&mut encoded, &single).unwrap();
        let mut input = Cursor::new(&encoded);
        let decoded = decode_model_delta(&mut input).unwrap();
        assert_eq!(decoded, single);
        assert_eq!(owners(&decoded).len(), 2);
        let original = decoded.clone();
        let mut fork = decoded;
        fork.lifecycle_roots_inserted[200] = independent[200];
        assert_eq!(fork.carriers[0].inserted.as_slice(), primary);
        assert_eq!(fork.lifecycle_entities_inserted.as_slice(), primary);
        assert_eq!(original.lifecycle_roots_inserted.as_slice(), primary);
        assert_eq!(fork.lifecycle_roots_inserted.as_slice(), independent);
        assert_ne!(fork, original);
        let mut retained = Vec::new();
        encode_model_delta(&mut retained, &original).unwrap();
        assert_eq!(retained, encoded);
    }

    #[test]
    fn cont1075_fixed_width_entities_preserve_order_and_bounds() {
        for n in [0usize, 1, 8, 9, 63, 64, 65, 128, 4096] {
            let ids: Vec<_> = (0..n)
                .map(|i| EntityId::new((i as u128) << 65 | 17))
                .collect();
            let mut wire = Vec::new();
            encode_entities(&mut wire, &ids).unwrap();
            let mut source = Cursor::new(&wire);
            assert_eq!(decode_entities(&mut source).unwrap(), ids);
            let mut fragmented = Fragmented(&wire);
            let mut source = ReadBinarySource::new(&mut fragmented, wire.len() as u64);
            assert_eq!(decode_entities(&mut source).unwrap(), ids);
            assert_eq!(source.remaining(), 0);
            for cut in [0, 1, wire.len() - 1] {
                let mut source = Cursor::new(&wire[..cut]);
                assert!(decode_entities(&mut source).is_err());
            }
            if n > 64 {
                let original: [u8; 16] = wire[4 + 63 * 16..4 + 64 * 16].try_into().unwrap();
                wire[4 + 64 * 16..4 + 65 * 16].copy_from_slice(&original);
                let mut fragmented = Fragmented(&wire);
                let mut source = ReadBinarySource::new(&mut fragmented, wire.len() as u64);
                assert!(decode_entities(&mut source).is_err());
            }
        }
    }
}
