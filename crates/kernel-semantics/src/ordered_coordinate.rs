use kernel_schema::ModuleDigest;
use kernel_types::{SemanticId, SemanticRevision};

use crate::{CanonicalEqKey, canonical_key::canonical_eq_key_shape_is_canonical};

const DOMAIN: &[u8] = b"CFMD/ORDERED-COORD/1\0";
const MAX_DEPTH: usize = 256;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SemanticCoordinateScope {
    pub semantic_revision: SemanticRevision,
    pub relation: SemanticId,
    pub equivalence: SemanticId,
    pub contract_digest: ModuleDigest,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderedCoordinateError {
    NonCanonical,
    DepthLimitExceeded,
}

fn append_escaped(out: &mut Vec<u8>, bytes: &[u8]) {
    for &byte in bytes {
        if byte == 0 {
            out.extend_from_slice(&[0, 0xff]);
        } else {
            out.push(byte);
        }
    }
    out.extend_from_slice(&[0, 0]);
}

fn append_child(
    out: &mut Vec<u8>,
    key: &CanonicalEqKey,
    depth: usize,
) -> Result<(), OrderedCoordinateError> {
    let mut child = Vec::new();
    encode_key(&mut child, key, depth + 1)?;
    append_escaped(out, &child);
    Ok(())
}

fn encode_key(
    out: &mut Vec<u8>,
    key: &CanonicalEqKey,
    depth: usize,
) -> Result<(), OrderedCoordinateError> {
    if depth > MAX_DEPTH {
        return Err(OrderedCoordinateError::DepthLimitExceeded);
    }
    match key {
        CanonicalEqKey::Unit => out.push(0),
        CanonicalEqKey::Bool(value) => {
            out.push(1);
            out.push(u8::from(*value));
        }
        CanonicalEqKey::I64(value) => {
            out.push(2);
            out.extend_from_slice(&((*value as u64) ^ (1_u64 << 63)).to_be_bytes());
        }
        CanonicalEqKey::F64Bits(bits) => {
            out.push(3);
            out.extend_from_slice(&bits.to_be_bytes());
        }
        CanonicalEqKey::TextExact(value) | CanonicalEqKey::TextAsciiCaseInsensitive(value) => {
            out.push(if matches!(key, CanonicalEqKey::TextExact(_)) {
                4
            } else {
                5
            });
            append_escaped(out, value.as_bytes());
        }
        CanonicalEqKey::LiveEntityId { entity_type, id }
        | CanonicalEqKey::HistoricalEntityId { entity_type, id } => {
            out.push(if matches!(key, CanonicalEqKey::LiveEntityId { .. }) {
                6
            } else {
                7
            });
            out.extend_from_slice(&entity_type.raw().to_be_bytes());
            out.extend_from_slice(&id.raw().to_be_bytes());
        }
        CanonicalEqKey::Product(fields) => {
            out.push(8);
            for (field, value) in fields {
                let mut entry = field.raw().to_be_bytes().to_vec();
                encode_key(&mut entry, value, depth + 1)?;
                append_escaped(out, &entry);
            }
            out.extend_from_slice(&[0, 0]);
        }
        CanonicalEqKey::OptionNone => out.push(9),
        CanonicalEqKey::OptionSome(value) => {
            out.push(10);
            encode_key(out, value, depth + 1)?;
        }
        CanonicalEqKey::Variant { tag, value } => {
            out.push(11);
            out.extend_from_slice(&tag.raw().to_be_bytes());
            encode_key(out, value, depth + 1)?;
        }
        CanonicalEqKey::Seq(values) => {
            out.push(12);
            for value in values {
                append_child(out, value, depth)?;
            }
            out.extend_from_slice(&[0, 0]);
        }
        CanonicalEqKey::Set(entries) => {
            out.push(13);
            for entry in entries {
                let mut item = Vec::new();
                encode_key(&mut item, &entry.atom, depth + 1)?;
                item.extend_from_slice(&entry.multiplicity.to_be_bytes());
                append_escaped(out, &item);
            }
            out.extend_from_slice(&[0, 0]);
        }
        CanonicalEqKey::Bag(entries) => {
            out.push(14);
            for entry in entries {
                let mut item = Vec::new();
                encode_key(&mut item, &entry.atom.value, depth + 1)?;
                item.extend_from_slice(&entry.atom.stored_count.to_be_bytes());
                item.extend_from_slice(&entry.multiplicity.to_be_bytes());
                append_escaped(out, &item);
            }
            out.extend_from_slice(&[0, 0]);
        }
        CanonicalEqKey::Map(entries) => {
            out.push(15);
            for entry in entries {
                let mut item = Vec::new();
                append_child(&mut item, &entry.atom.key, depth)?;
                encode_key(&mut item, &entry.atom.value, depth + 1)?;
                item.extend_from_slice(&entry.multiplicity.to_be_bytes());
                append_escaped(out, &item);
            }
            out.extend_from_slice(&[0, 0]);
        }
    }
    Ok(())
}

/// Encodes one exact canonical equality class as an order-preserving, self-delimiting byte string.
/// The domain must be pinned separately by the enclosing committed root.
pub fn encode_ordered_eq_key(key: &CanonicalEqKey) -> Result<Vec<u8>, OrderedCoordinateError> {
    let mut out = Vec::new();
    encode_key(&mut out, key, 0)?;
    if !canonical_eq_key_shape_is_canonical(key) {
        return Err(OrderedCoordinateError::NonCanonical);
    }
    Ok(out)
}

/// Root-scoped key owner: the large source/Γ contract header is stored once
/// in the committed page-root directory, not copied into every leaf entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OrderedCoordinateDomain {
    scope: SemanticCoordinateScope,
}

impl OrderedCoordinateDomain {
    #[must_use]
    pub const fn new(scope: SemanticCoordinateScope) -> Self {
        Self { scope }
    }

    #[must_use]
    pub const fn scope(&self) -> SemanticCoordinateScope {
        self.scope
    }

    pub fn encode_key(&self, key: &CanonicalEqKey) -> Result<Vec<u8>, OrderedCoordinateError> {
        encode_ordered_eq_key(key)
    }

    #[must_use]
    pub fn authority_header(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(DOMAIN.len() + 80);
        out.extend_from_slice(DOMAIN);
        out.extend_from_slice(&self.scope.semantic_revision.schema.raw().to_be_bytes());
        out.extend_from_slice(&self.scope.semantic_revision.environment.raw().to_be_bytes());
        out.extend_from_slice(&self.scope.relation.raw().to_be_bytes());
        out.extend_from_slice(&self.scope.equivalence.raw().to_be_bytes());
        out.extend_from_slice(&self.scope.contract_digest.0);
        out
    }
}

/// A source-bound Bag occurrence is ordered within its exact Γ class.
/// Insertion order is persistent and never inferred from a recycled physical slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OrderedOccurrenceCoordinate {
    pub insertion_sequence: u64,
    pub stable_slot: u64,
    pub slot_generation: u64,
}

/// Extends a prefix-free class key with FIFO and generation coordinates.
/// This is a leaf key, not a second independently maintained posting index.
pub fn encode_ordered_occurrence_key(
    class: &CanonicalEqKey,
    occurrence: OrderedOccurrenceCoordinate,
) -> Result<Vec<u8>, OrderedCoordinateError> {
    let mut bytes = encode_ordered_eq_key(class)?;
    bytes.extend_from_slice(&occurrence.insertion_sequence.to_be_bytes());
    bytes.extend_from_slice(&occurrence.stable_slot.to_be_bytes());
    bytes.extend_from_slice(&occurrence.slot_generation.to_be_bytes());
    Ok(bytes)
}

/// Binds the class coordinate to a caller-certified complete semantic contract.
/// `contract_digest` must commit to the pinned module dependency closure AND any structural equivalence definitions.
pub fn encode_source_bound_coordinate(
    scope: SemanticCoordinateScope,
    key: &CanonicalEqKey,
) -> Result<Vec<u8>, OrderedCoordinateError> {
    let domain = OrderedCoordinateDomain::new(scope);
    let payload = domain.encode_key(key)?;
    let mut out = domain.authority_header();
    out.extend_from_slice(&payload);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CanonicalBagAtom, CanonicalMapAtom, FiniteMeasureEntry};
    use kernel_types::{SchemaRevisionId, SemanticEnvId};

    fn keys() -> Vec<CanonicalEqKey> {
        let text = |s: &str| CanonicalEqKey::TextExact(s.into());
        vec![
            CanonicalEqKey::Unit,
            CanonicalEqKey::Bool(false),
            CanonicalEqKey::Bool(true),
            CanonicalEqKey::I64(i64::MIN),
            CanonicalEqKey::I64(-10),
            CanonicalEqKey::I64(-1),
            CanonicalEqKey::I64(0),
            CanonicalEqKey::I64(1),
            CanonicalEqKey::I64(i64::MAX),
            CanonicalEqKey::F64Bits(0),
            CanonicalEqKey::F64Bits(u64::MAX),
            text(""),
            text("a"),
            text("a\0b"),
            text("ab"),
            text("а"),
            text("猫"),
            CanonicalEqKey::TextAsciiCaseInsensitive("alpha".into()),
            CanonicalEqKey::OptionNone,
            CanonicalEqKey::OptionSome(kernel_model::PayloadBox::new(text("a"))),
            CanonicalEqKey::Product(vec![(SemanticId::new(1), text("a"))].into()),
            CanonicalEqKey::Product(vec![(SemanticId::new(1), text("ab"))].into()),
            CanonicalEqKey::Product(
                vec![
                    (SemanticId::new(1), text("a")),
                    (SemanticId::new(2), CanonicalEqKey::I64(3)),
                ]
                .into(),
            ),
            CanonicalEqKey::Seq(vec![].into()),
            CanonicalEqKey::Seq(vec![text("a")].into()),
            CanonicalEqKey::Seq(vec![text("a"), text("b")].into()),
            CanonicalEqKey::Set(
                vec![FiniteMeasureEntry {
                    atom: text("a"),
                    multiplicity: 1,
                }]
                .into(),
            ),
            CanonicalEqKey::Bag(
                vec![FiniteMeasureEntry {
                    atom: CanonicalBagAtom {
                        value: text("a"),
                        stored_count: 2,
                    },
                    multiplicity: 1,
                }]
                .into(),
            ),
            CanonicalEqKey::Map(
                vec![FiniteMeasureEntry {
                    atom: CanonicalMapAtom {
                        key: text("a"),
                        value: text("b"),
                    },
                    multiplicity: 1,
                }]
                .into(),
            ),
            CanonicalEqKey::Variant {
                tag: SemanticId::new(1),
                value: kernel_model::PayloadBox::new(text("a")),
            },
        ]
    }

    #[test]
    fn exact_coordinate_injective_and_preserves_canonical_order() {
        let keys = keys();
        for left in &keys {
            for right in &keys {
                let encoded = encode_ordered_eq_key(left)
                    .unwrap()
                    .cmp(&encode_ordered_eq_key(right).unwrap());
                assert_eq!(encoded, left.cmp(right), "{left:?} vs {right:?}");
            }
        }
    }

    #[test]
    fn namespace_separates_epochs_relations_and_equivalence_contracts() {
        let scope = SemanticCoordinateScope {
            semantic_revision: SemanticRevision::new(
                SchemaRevisionId::new(1),
                SemanticEnvId::new(2),
            ),
            relation: SemanticId::new(3),
            equivalence: SemanticId::new(4),
            contract_digest: ModuleDigest([5; 32]),
        };
        let key = CanonicalEqKey::I64(123);
        let baseline = encode_source_bound_coordinate(scope, &key).unwrap();
        let mut changed = scope;
        changed.semantic_revision.schema = SchemaRevisionId::new(7);
        assert_ne!(
            baseline,
            encode_source_bound_coordinate(changed, &key).unwrap()
        );
        changed = scope;
        changed.contract_digest = ModuleDigest([9; 32]);
        assert_ne!(
            baseline,
            encode_source_bound_coordinate(changed, &key).unwrap()
        );
        changed = scope;
        changed.relation = SemanticId::new(9);
        assert_ne!(
            baseline,
            encode_source_bound_coordinate(changed, &key).unwrap()
        );
    }

    #[test]
    fn registry_equivalence_iff_same_source_bound_coordinate() {
        use crate::{EquivalenceModule, SemanticRegistry};
        use kernel_model::Value;
        use kernel_schema::{Schema, SemanticContext, SemanticEnvironment};
        let eq = SemanticId::new(32);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
        let mut env = SemanticEnvironment::new(SemanticEnvId::new(5));
        env.pin_module(eq, digest);
        let context = SemanticContext {
            schema: Schema::new(SchemaRevisionId::new(7)),
            environment: env,
        };
        let scope = SemanticCoordinateScope {
            semantic_revision: context.revision(),
            relation: SemanticId::new(90),
            equivalence: eq,
            contract_digest: digest,
        };
        let values = [
            "ALICE", "alice", "AlIcE", "Bob", "BOB", "a\0b", "A\0B", "猫", "猫猫",
        ];
        for left in values {
            for right in values {
                let equivalent = registry
                    .equivalent(
                        &context,
                        eq,
                        &Value::Text(left.into()),
                        &Value::Text(right.into()),
                    )
                    .unwrap();
                let left_key = registry
                    .canonical_equivalence_key(&context, eq, &Value::Text(left.into()))
                    .unwrap();
                let right_key = registry
                    .canonical_equivalence_key(&context, eq, &Value::Text(right.into()))
                    .unwrap();
                let lhs = encode_source_bound_coordinate(scope, &left_key).unwrap();
                let rhs = encode_source_bound_coordinate(scope, &right_key).unwrap();
                assert_eq!(equivalent, lhs == rhs);
            }
        }
    }

    #[test]
    fn deep_structures_fail_explicitly() {
        let mut key = CanonicalEqKey::Unit;
        for _ in 0..260 {
            key = CanonicalEqKey::OptionSome(kernel_model::PayloadBox::new(key));
        }
        assert_eq!(
            encode_ordered_eq_key(&key),
            Err(OrderedCoordinateError::DepthLimitExceeded)
        );
    }

    #[test]
    fn deterministic_nested_ordering_stress() {
        fn next(x: &mut u64) -> u64 {
            *x ^= *x << 13;
            *x ^= *x >> 7;
            *x ^= *x << 17;
            *x
        }
        fn generate(seed: &mut u64, depth: usize) -> CanonicalEqKey {
            let n = next(seed);
            match n % if depth == 0 { 5 } else { 13 } {
                0 => CanonicalEqKey::Unit,
                1 => CanonicalEqKey::I64(n as i64),
                2 => CanonicalEqKey::F64Bits(n),
                3 => CanonicalEqKey::TextExact(format!("{n:x}\0{:x}", n >> 24).into()),
                4 => CanonicalEqKey::Bool(n & 1 != 0),
                5 => CanonicalEqKey::OptionSome(kernel_model::PayloadBox::new(generate(
                    seed,
                    depth - 1,
                ))),
                6 => CanonicalEqKey::Seq(
                    vec![generate(seed, depth - 1), generate(seed, depth - 1)].into(),
                ),
                7 => CanonicalEqKey::Variant {
                    tag: SemanticId::new(n as u128),
                    value: kernel_model::PayloadBox::new(generate(seed, depth - 1)),
                },
                8 => CanonicalEqKey::Product(
                    vec![
                        (SemanticId::new(1), generate(seed, depth - 1)),
                        (SemanticId::new(3), generate(seed, depth - 1)),
                    ]
                    .into(),
                ),
                9 => CanonicalEqKey::Set(
                    vec![FiniteMeasureEntry {
                        atom: generate(seed, depth - 1),
                        multiplicity: n % 17 + 1,
                    }]
                    .into(),
                ),
                10 => CanonicalEqKey::Bag(
                    vec![FiniteMeasureEntry {
                        atom: CanonicalBagAtom {
                            value: generate(seed, depth - 1),
                            stored_count: n % 9 + 1,
                        },
                        multiplicity: n % 11 + 1,
                    }]
                    .into(),
                ),
                11 => CanonicalEqKey::Map(
                    vec![FiniteMeasureEntry {
                        atom: CanonicalMapAtom {
                            key: generate(seed, depth - 1),
                            value: generate(seed, depth - 1),
                        },
                        multiplicity: n % 7 + 1,
                    }]
                    .into(),
                ),
                _ => CanonicalEqKey::TextAsciiCaseInsensitive(format!("{:x}", n >> 16).into()),
            }
        }
        let mut seed = 0xfeed_fade_1234_9988_u64;
        let keys = (0..700).map(|_| generate(&mut seed, 4)).collect::<Vec<_>>();
        let mut by_semantics = keys.clone();
        by_semantics.sort();
        let mut by_coordinates = keys;
        by_coordinates.sort_by_cached_key(|key| encode_ordered_eq_key(key).unwrap());
        assert_eq!(by_semantics, by_coordinates);
        for pair in by_semantics.windows(2) {
            assert_eq!(
                pair[0] == pair[1],
                encode_ordered_eq_key(&pair[0]).unwrap()
                    == encode_ordered_eq_key(&pair[1]).unwrap()
            );
        }
    }

    #[test]
    fn domain_header_is_paid_once_per_page_root() {
        let scope = SemanticCoordinateScope {
            semantic_revision: SemanticRevision::new(
                SchemaRevisionId::new(1),
                SemanticEnvId::new(2),
            ),
            relation: SemanticId::new(3),
            equivalence: SemanticId::new(4),
            contract_digest: ModuleDigest([5; 32]),
        };
        let domain = OrderedCoordinateDomain::new(scope);
        let key = CanonicalEqKey::I64(-10);
        let payload = domain.encode_key(&key).unwrap();
        assert_eq!(payload.len(), 9);
        assert_eq!(domain.authority_header().len(), DOMAIN.len() + 80);
        assert_eq!(
            encode_source_bound_coordinate(scope, &key).unwrap(),
            [domain.authority_header(), payload].concat()
        );
    }

    #[test]
    fn bag_fifo_order_is_not_physical_slot_order() {
        let class = CanonicalEqKey::TextAsciiCaseInsensitive("a".into());
        let older = encode_ordered_occurrence_key(
            &class,
            OrderedOccurrenceCoordinate {
                insertion_sequence: 7,
                stable_slot: 100,
                slot_generation: 4,
            },
        )
        .unwrap();
        let newer = encode_ordered_occurrence_key(
            &class,
            OrderedOccurrenceCoordinate {
                insertion_sequence: 8,
                stable_slot: 1,
                slot_generation: 9,
            },
        )
        .unwrap();
        assert!(older < newer);
        let recreated = encode_ordered_occurrence_key(
            &class,
            OrderedOccurrenceCoordinate {
                insertion_sequence: 9,
                stable_slot: 100,
                slot_generation: 5,
            },
        )
        .unwrap();
        assert!(newer < recreated);
        let other_class = CanonicalEqKey::TextAsciiCaseInsensitive("b".into());
        assert!(
            recreated
                < encode_ordered_occurrence_key(
                    &other_class,
                    OrderedOccurrenceCoordinate {
                        insertion_sequence: 1,
                        stable_slot: 2,
                        slot_generation: 1,
                    }
                )
                .unwrap()
        );
    }

    #[test]
    fn noncanonical_collection_is_rejected_without_fallback() {
        let invalid = CanonicalEqKey::Set(
            vec![
                FiniteMeasureEntry {
                    atom: CanonicalEqKey::I64(3),
                    multiplicity: 1,
                },
                FiniteMeasureEntry {
                    atom: CanonicalEqKey::I64(1),
                    multiplicity: 1,
                },
            ]
            .into(),
        );
        assert_eq!(
            encode_ordered_eq_key(&invalid),
            Err(OrderedCoordinateError::NonCanonical)
        );
    }
}
