use std::collections::BTreeSet;

use kernel_change::RevisionEffectId;
use kernel_types::{ClientTransactionId, RevisionId};

use crate::binary_codec::{Cursor, push_len, push_u64, push_u128};
use crate::domain::{DurableRevisionEffectRecord, IdempotencyEpoch};
use crate::metadata;
use crate::runtime::CodecError;

pub(crate) fn encode_atomic_group1213(
    out: &mut impl crate::binary_codec::BinarySink,
    group: Option<crate::DurableAtomicGroup1213>,
) {
    match group {
        None => out.push(0),
        Some(group) => {
            out.push(1);
            push_u128(out, group.first_transaction.raw());
            push_u64(out, group.formation.raw());
            push_u64(out, group.final_target.raw());
            crate::binary_codec::push_u16(out, group.members);
            crate::binary_codec::push_u16(out, group.ordinal);
        }
    }
}

pub(crate) fn decode_atomic_group1213(
    cursor: &mut impl crate::binary_codec::BinarySource,
) -> Result<Option<crate::DurableAtomicGroup1213>, &'static str> {
    match cursor.u8()? {
        0 => Ok(None),
        1 => Ok(Some(crate::DurableAtomicGroup1213 {
            first_transaction: ClientTransactionId::new(cursor.u128()?),
            formation: RevisionId::new(cursor.u64()?),
            final_target: RevisionId::new(cursor.u64()?),
            members: cursor.u16()?,
            ordinal: cursor.u16()?,
        })),
        _ => Err("invalid original atomic group tag"),
    }
}

pub(crate) fn encode_effect(
    out: &mut impl crate::binary_codec::BinarySink,
    effect: &DurableRevisionEffectRecord,
) -> Result<(), CodecError> {
    push_u128(out, effect.id.0);
    push_len(out, effect.prerequisites.len())?;
    for prerequisite in &effect.prerequisites {
        push_u128(out, prerequisite.0);
    }
    push_u64(out, effect.transaction_epoch.raw());
    push_u128(out, effect.transaction_id.raw());
    metadata::encode_transaction_intent(out, &effect.intent)?;
    metadata::encode_revision_change(out, &effect.change)?;
    push_u64(out, effect.source_revision.raw());
    push_u64(out, effect.target_revision.raw());
    encode_atomic_group1213(out, effect.atomic_group1213);
    Ok(())
}

pub(crate) fn decode_effect(
    cursor: &mut Cursor<'_>,
) -> Result<DurableRevisionEffectRecord, &'static str> {
    let id = RevisionEffectId(cursor.u128()?);
    let count = cursor.len()?;
    let mut prerequisites = BTreeSet::new();
    let mut previous = None;
    for _ in 0..count {
        let prerequisite = RevisionEffectId(cursor.u128()?);
        if previous.is_some_and(|prior| prior >= prerequisite) {
            return Err("causal prerequisites are not strictly sorted and unique");
        }
        previous = Some(prerequisite);
        prerequisites.insert(prerequisite);
    }
    let transaction_epoch = IdempotencyEpoch::new(cursor.u64()?);
    let transaction_id = ClientTransactionId::new(cursor.u128()?);
    let intent = metadata::decode_transaction_intent(cursor)?;
    let change = metadata::decode_revision_change(cursor)?;
    let source_revision = RevisionId::new(cursor.u64()?);
    let target_revision = RevisionId::new(cursor.u64()?);
    let atomic_group1213 = decode_atomic_group1213(cursor)?;
    let effect = DurableRevisionEffectRecord {
        atomic_group1213,
        id,
        prerequisites,
        transaction_epoch,
        transaction_id,
        intent,
        change,
        source_revision,
        target_revision,
    };
    effect.validate_identity()?;
    Ok(effect)
}
