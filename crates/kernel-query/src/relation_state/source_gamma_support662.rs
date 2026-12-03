use super::{RelQueryError, RelationSupportWitness};
use kernel_semantics::{decode_canonical_eq_key_tuple, encode_canonical_eq_key_tuple};
use kernel_types::{RevisionId, SemanticId, StableRowHandle};
use std::collections::BTreeSet;

const MAGIC: &[u8; 4] = b"GSW1";

/// Canonical source-bound image of relation Γ-support only.
/// This image is not a complete B1 row source or a durable checkpoint token.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceGammaSupportImage662 {
    pub revision: RevisionId,
    pub relation: SemanticId,
    pub schema_revision: kernel_types::SchemaRevisionId,
    pub environment_revision: kernel_types::SemanticEnvId,
    pub support: SourceGammaSupportKind662,
}

/// Current support retains live handle identity and allocation frontier;
/// historical support intentionally retains only canonical class masses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SourceGammaSupportKind662 {
    Current {
        next_occurrence_slot: u64,
        classes: Vec<(Vec<u8>, Vec<StableRowHandle>)>,
    },
    Historical {
        classes: Vec<(Vec<u8>, u64)>,
    },
}

impl SourceGammaSupportImage662 {
    pub fn issue(source: &RelationSupportWitness) -> Result<Self, RelQueryError> {
        let context = source.semantic_context().revision();
        let (revision, support) = match source {
            RelationSupportWitness::Current(base) => {
                let mut classes = base
                    .occurrences
                    .iter()
                    .map(|(key, bucket)| {
                        (
                            encode_canonical_eq_key_tuple(key),
                            bucket.iter().copied().collect(),
                        )
                    })
                    .collect::<Vec<_>>();
                classes.sort_by(|a, b| a.0.cmp(&b.0));
                (
                    base.revision,
                    SourceGammaSupportKind662::Current {
                        next_occurrence_slot: u64::try_from(base.next_occurrence_slot())
                            .map_err(|_| RelQueryError::DerivedIdentityExhausted)?,
                        classes,
                    },
                )
            }
            RelationSupportWitness::Historical(compact) => {
                let mut classes = compact
                    .source_masses662()
                    .map(|(key, mass)| {
                        Ok((
                            encode_canonical_eq_key_tuple(key),
                            u64::try_from(mass)
                                .map_err(|_| RelQueryError::DerivedIdentityExhausted)?,
                        ))
                    })
                    .collect::<Result<Vec<_>, RelQueryError>>()?;
                classes.sort_by(|a, b| a.0.cmp(&b.0));
                (
                    compact.source_revision662(),
                    SourceGammaSupportKind662::Historical { classes },
                )
            }
        };
        Ok(Self {
            revision,
            relation: source.relation(),
            schema_revision: context.schema,
            environment_revision: context.environment,
            support,
        })
    }

    pub fn encode(&self) -> Result<Vec<u8>, &'static str> {
        self.validate()?;
        let mut out = Vec::new();
        out.extend_from_slice(MAGIC);
        out.extend_from_slice(&self.revision.raw().to_le_bytes());
        out.extend_from_slice(&self.relation.raw().to_le_bytes());
        out.extend_from_slice(&self.schema_revision.raw().to_le_bytes());
        out.extend_from_slice(&self.environment_revision.raw().to_le_bytes());
        match &self.support {
            SourceGammaSupportKind662::Current {
                next_occurrence_slot,
                classes,
            } => {
                out.push(1);
                out.extend_from_slice(&next_occurrence_slot.to_le_bytes());
                push_len(&mut out, classes.len())?;
                for (key, handles) in classes {
                    push_bytes(&mut out, key)?;
                    push_len(&mut out, handles.len())?;
                    for handle in handles {
                        let slot =
                            u64::try_from(handle.slot).map_err(|_| "handle slot overflow")?;
                        out.extend_from_slice(&slot.to_le_bytes());
                        out.extend_from_slice(&handle.generation.to_le_bytes());
                    }
                }
            }
            SourceGammaSupportKind662::Historical { classes } => {
                out.push(2);
                push_len(&mut out, classes.len())?;
                for (key, mass) in classes {
                    push_bytes(&mut out, key)?;
                    out.extend_from_slice(&mass.to_le_bytes());
                }
            }
        }
        Ok(out)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, &'static str> {
        let mut cursor = SupportCursor { bytes, offset: 0 };
        if cursor.take(4)? != MAGIC {
            return Err("unsupported Gamma support format");
        }
        let revision = RevisionId::new(cursor.u64()?);
        let relation = SemanticId::new(cursor.u128()?);
        let schema_revision = kernel_types::SchemaRevisionId::new(cursor.u64()?);
        let environment_revision = kernel_types::SemanticEnvId::new(cursor.u64()?);
        let kind = cursor.take(1)?[0];
        let support = match kind {
            1 => {
                let next_occurrence_slot = cursor.u64()?;
                let count = cursor.count()?;
                let mut classes = Vec::new();
                for _ in 0..count {
                    let key = cursor.bytes()?.to_vec();
                    let n = cursor.count()?;
                    if n > cursor.remaining() / 16 {
                        return Err("truncated Gamma handles");
                    }
                    let mut handles = Vec::with_capacity(n);
                    for _ in 0..n {
                        let slot =
                            usize::try_from(cursor.u64()?).map_err(|_| "invalid handle slot")?;
                        let generation = cursor.u64()?;
                        handles.push(StableRowHandle { slot, generation });
                    }
                    classes.push((key, handles));
                }
                SourceGammaSupportKind662::Current {
                    next_occurrence_slot,
                    classes,
                }
            }
            2 => {
                let count = cursor.count()?;
                let mut classes = Vec::new();
                for _ in 0..count {
                    let key = cursor.bytes()?.to_vec();
                    let mass = cursor.u64()?;
                    classes.push((key, mass));
                }
                SourceGammaSupportKind662::Historical { classes }
            }
            _ => return Err("unknown Gamma support representation"),
        };
        if cursor.remaining() != 0 {
            return Err("trailing Gamma support bytes");
        }
        let image = Self {
            revision,
            relation,
            schema_revision,
            environment_revision,
            support,
        };
        image.validate()?;
        if image.encode()? != bytes {
            return Err("noncanonical Gamma support encoding");
        }
        Ok(image)
    }

    /// Reissues the complete source-relative projection; decoded bytes alone
    /// never confer relation mutation or checkpoint publication authority.
    pub fn certify_source(&self, source: &RelationSupportWitness) -> Result<bool, RelQueryError> {
        Ok(self == &Self::issue(source)?)
    }

    fn validate(&self) -> Result<(), &'static str> {
        let mut previous = None::<&[u8]>;
        let mut seen = BTreeSet::new();
        let mut seen_slots = BTreeSet::new();
        let entries = match &self.support {
            SourceGammaSupportKind662::Current { classes, .. } => classes
                .iter()
                .map(|(k, h)| (k.as_slice(), h.len()))
                .collect::<Vec<_>>(),
            SourceGammaSupportKind662::Historical { classes } => classes
                .iter()
                .map(|(k, _)| (k.as_slice(), 1))
                .collect::<Vec<_>>(),
        };
        for (key, count) in entries {
            if count == 0 || previous.is_some_and(|old| old >= key) {
                return Err("noncanonical Gamma class");
            }
            let decoded =
                decode_canonical_eq_key_tuple(key).map_err(|_| "invalid Gamma class encoding")?;
            if encode_canonical_eq_key_tuple(&decoded) != key {
                return Err("noncanonical Gamma class encoding");
            }
            previous = Some(key);
        }
        match &self.support {
            SourceGammaSupportKind662::Current {
                next_occurrence_slot,
                classes,
            } => {
                for (_, handles) in classes {
                    let mut previous_handle = None;
                    for handle in handles {
                        let slot =
                            u64::try_from(handle.slot).map_err(|_| "handle slot overflow")?;
                        if slot >= *next_occurrence_slot
                            || previous_handle.is_some_and(|old| old >= handle)
                            || !seen.insert(*handle)
                            || !seen_slots.insert(handle.slot)
                        {
                            return Err("noncanonical Gamma handle authority");
                        }
                        previous_handle = Some(handle);
                    }
                }
            }
            SourceGammaSupportKind662::Historical { classes } => {
                if classes.iter().any(|(_, mass)| *mass == 0) {
                    return Err("zero-mass Gamma class");
                }
            }
        }
        Ok(())
    }
}

fn push_len(out: &mut Vec<u8>, len: usize) -> Result<(), &'static str> {
    out.extend_from_slice(
        &u64::try_from(len)
            .map_err(|_| "length overflow")?
            .to_le_bytes(),
    );
    Ok(())
}

fn push_bytes(out: &mut Vec<u8>, bytes: &[u8]) -> Result<(), &'static str> {
    push_len(out, bytes.len())?;
    out.extend_from_slice(bytes);
    Ok(())
}

struct SupportCursor<'a> {
    bytes: &'a [u8],
    offset: usize,
}

impl<'a> SupportCursor<'a> {
    fn remaining(&self) -> usize {
        self.bytes.len() - self.offset
    }
    fn take(&mut self, n: usize) -> Result<&'a [u8], &'static str> {
        let end = self
            .offset
            .checked_add(n)
            .ok_or("Gamma support length overflow")?;
        if end > self.bytes.len() {
            return Err("truncated Gamma support");
        }
        let result = &self.bytes[self.offset..end];
        self.offset = end;
        Ok(result)
    }
    fn u64(&mut self) -> Result<u64, &'static str> {
        Ok(u64::from_le_bytes(
            self.take(8)?.try_into().map_err(|_| "invalid u64")?,
        ))
    }
    fn u128(&mut self) -> Result<u128, &'static str> {
        Ok(u128::from_le_bytes(
            self.take(16)?.try_into().map_err(|_| "invalid u128")?,
        ))
    }
    fn count(&mut self) -> Result<usize, &'static str> {
        let count = usize::try_from(self.u64()?).map_err(|_| "Gamma count overflow")?;
        if count > self.remaining() {
            return Err("Gamma count exceeds remaining bytes");
        }
        Ok(count)
    }
    fn bytes(&mut self) -> Result<&'a [u8], &'static str> {
        let n = self.count()?;
        self.take(n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{RelExpr, RelationBaseWitness, Value};
    use kernel_schema::{
        RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext, SemanticEnvironment,
        TypeExpr,
    };
    use kernel_semantics::{EquivalenceModule, SemanticRegistry};
    use kernel_types::{SchemaRevisionId, SemanticEnvId};

    fn fixture(
        set: bool,
        handles: &[StableRowHandle],
    ) -> (RelationSupportWitness, SemanticRegistry) {
        let relation = SemanticId::new(6621);
        let eq = SemanticId::new(6622);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(6621));
        environment.pin_module(eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(6621));
        schema
            .define_relation(RelationDef {
                id: relation,
                columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                semantics: if set {
                    RelationSemantics::Set {
                        column_equivalences: vec![eq],
                    }
                } else {
                    RelationSemantics::Bag {
                        column_equivalences: vec![eq],
                    }
                },
            })
            .unwrap();
        let context = SemanticContext {
            schema,
            environment,
        };
        let rows = if set {
            vec![vec![Value::I64(42)]]
        } else {
            vec![vec![Value::I64(42)]; handles.len()]
        };
        let result_type = RelExpr::Scan(relation)
            .typecheck(&context, &registry)
            .unwrap();
        let base = RelationBaseWitness::build_with_occurrence_handles(
            RevisionId::new(662),
            relation,
            &rows,
            handles,
            result_type,
            &context,
            &registry,
        )
        .unwrap();
        (base.support_witness(), registry)
    }

    fn handle(slot: usize) -> StableRowHandle {
        StableRowHandle {
            slot,
            generation: 0,
        }
    }

    #[test]
    fn cont662_bag_aba_and_set_rebirth_are_not_mass_equivalent() {
        for set in [false, true] {
            let first_handles = if set {
                vec![handle(0)]
            } else {
                vec![handle(0), handle(1)]
            };
            let reborn_handles = if set {
                vec![handle(11)]
            } else {
                vec![handle(11), handle(12)]
            };
            let (first, _) = fixture(set, &first_handles);
            let (reborn, _) = fixture(set, &reborn_handles);
            let first_image = SourceGammaSupportImage662::issue(&first).unwrap();
            let reborn_image = SourceGammaSupportImage662::issue(&reborn).unwrap();
            assert_ne!(first_image, reborn_image);
            assert_ne!(
                first_image.encode().unwrap(),
                reborn_image.encode().unwrap()
            );
            let first_bytes = first_image.encode().unwrap();
            assert_eq!(
                SourceGammaSupportImage662::decode(&first_bytes).unwrap(),
                first_image
            );
            assert!(first_image.certify_source(&first).unwrap());
            assert!(!first_image.certify_source(&reborn).unwrap());
            assert!(
                SourceGammaSupportImage662::decode(&first_bytes[..first_bytes.len() - 1]).is_err()
            );
            let mut changed = first_bytes.clone();
            changed[44] = 2;
            assert!(SourceGammaSupportImage662::decode(&changed).is_err());
        }
    }

    #[test]
    fn cont662_slot_reuse_generation_aba_changes_exact_certificate() {
        let previous = StableRowHandle {
            slot: 7,
            generation: 2,
        };
        let reissued = StableRowHandle {
            slot: 7,
            generation: 3,
        };
        let (old, _) = fixture(true, &[previous]);
        let (new, _) = fixture(true, &[reissued]);
        let old_image = SourceGammaSupportImage662::issue(&old).unwrap();
        let new_image = SourceGammaSupportImage662::issue(&new).unwrap();
        assert_ne!(old_image.encode().unwrap(), new_image.encode().unwrap());
        assert!(!old_image.certify_source(&new).unwrap());
        let mut duplicate_slot = SourceGammaSupportImage662::issue(&new).unwrap();
        if let SourceGammaSupportKind662::Current { classes, .. } = &mut duplicate_slot.support {
            classes[0].1.push(StableRowHandle {
                slot: 7,
                generation: 4,
            });
        }
        assert!(duplicate_slot.encode().is_err());
    }

    #[test]
    fn cont662_compact_support_is_typed_and_never_claims_handle_authority() {
        let (current, registry) = fixture(false, &[handle(0), handle(1)]);
        let result_type = current.result_type().clone();
        let historical = current
            .rewind_exact_rows(RevisionId::new(661), &[], &[], &result_type, &registry)
            .unwrap();
        assert!(matches!(historical, RelationSupportWitness::Historical(_)));
        let current_image = SourceGammaSupportImage662::issue(&current).unwrap();
        let historical_image = SourceGammaSupportImage662::issue(&historical).unwrap();
        assert_ne!(
            current_image.encode().unwrap(),
            historical_image.encode().unwrap()
        );
        let roundtrip =
            SourceGammaSupportImage662::decode(&historical_image.encode().unwrap()).unwrap();
        assert!(roundtrip.certify_source(&historical).unwrap());
        assert!(!roundtrip.certify_source(&current).unwrap());
        if let SourceGammaSupportKind662::Historical { classes } = roundtrip.support {
            assert_eq!(classes.len(), 1);
            assert_eq!(classes[0].1, 2);
        } else {
            panic!("historical type was lost")
        }
    }

    #[test]
    fn cont662_rejects_cross_class_handle_aliases_noncanonical_order_and_old_frontier() {
        let (current, _) = fixture(false, &[handle(0), handle(2)]);
        let mut image = SourceGammaSupportImage662::issue(&current).unwrap();
        if let SourceGammaSupportKind662::Current {
            next_occurrence_slot,
            ..
        } = &mut image.support
        {
            *next_occurrence_slot = 2;
        }
        assert!(image.encode().is_err());
        if let SourceGammaSupportKind662::Current {
            next_occurrence_slot,
            classes,
        } = &mut image.support
        {
            *next_occurrence_slot = 3;
            classes[0].1.push(handle(0));
        }
        assert!(image.encode().is_err());
        if let SourceGammaSupportKind662::Current { classes, .. } = &mut image.support {
            classes[0].1.pop();
        }
        assert!(image.encode().is_ok());
    }
}
