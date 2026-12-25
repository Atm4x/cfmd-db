use kernel_model::Value;
use kernel_schema::{ModuleDigest, RelationSemantics, ScalarType, TypeExpr};
use kernel_types::SemanticId;
use sha2::{Digest, Sha256};

use crate::{
    CompiledEquivalence, CompiledEquivalenceNodeRef, EquivalenceModule, OrderedCoordinateDomain,
    OrderedCoordinateError, OrderedOccurrenceCoordinate, SchemaBinding, SemanticCoordinateScope,
    SemanticError, SemanticRegistry, domain_for_type, encode_ordered_occurrence_key,
};

const CERTIFICATE_DOMAIN: &[u8] = b"CFMD/CERTIFIED-RELATION-COORDINATE/1\0";
const MAX_TYPE_DEPTH: usize = 256;
const GAMMA_LEAF_DOMAIN: &[u8] = b"CFMD/GAMMA-CLASS-LEAF/1\0";
const GAMMA_LEAF_LIMIT: usize = 256;
const GAMMA_LEAF_HASH_DOMAIN: &[u8] = b"CFMD/GAMMA-CLASS-LEAF-DIGEST/1\0";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RelationCoordinateError {
    UnknownRelation(SemanticId),
    InvalidBinding(SemanticError),
    InvalidEquivalence(SemanticError),
    IncompleteRelationContract,
    ValueArityMismatch,
    InvalidCoordinate(OrderedCoordinateError),
    TypeDepthExceeded,
    InvalidPage,
    PageFull,
    UnsortedOrDuplicateOccurrence,
    SetClassCardinality,
    MissingFifoHead,
    StaleFifoHead,
    NonIncreasingInsertionSequence,
    ReusedLiveSlot,
}

/// An immutable, source-incarnation-bound semantic projection of one pinned relation.
/// No retained rows or postings are owned by this type.
#[derive(Debug, Clone)]
pub struct CertifiedRelationCoordinate {
    binding: SchemaBinding,
    source_incarnation: u128,
    relation: SemanticId,
    is_bag: bool,
    contract_digest: ModuleDigest,
    column_ids: Vec<SemanticId>,
    column_compilers: Vec<CompiledEquivalence>,
}

fn hash_id(hash: &mut Sha256, id: SemanticId) {
    hash.update(id.raw().to_be_bytes());
}

fn hash_type(
    hash: &mut Sha256,
    ty: &TypeExpr,
    depth: usize,
) -> Result<(), RelationCoordinateError> {
    if depth > MAX_TYPE_DEPTH {
        return Err(RelationCoordinateError::TypeDepthExceeded);
    }
    match ty {
        TypeExpr::Scalar(scalar) => {
            hash.update([0]);
            let (tag, entity) = match scalar {
                ScalarType::Unit => (0, None),
                ScalarType::Bool => (1, None),
                ScalarType::I64 => (2, None),
                ScalarType::F64 => (3, None),
                ScalarType::Text => (4, None),
                ScalarType::LiveEntityRef(entity) => (5, Some(*entity)),
                ScalarType::HistoricalEntityId(entity) => (6, Some(*entity)),
            };
            hash.update([tag]);
            if let Some(entity) = entity {
                hash_id(hash, entity);
            }
        }
        TypeExpr::Product(fields) | TypeExpr::Sum(fields) => {
            hash.update([if matches!(ty, TypeExpr::Product(_)) {
                1
            } else {
                2
            }]);
            hash.update((fields.len() as u64).to_be_bytes());
            for (id, inner) in fields {
                hash_id(hash, *id);
                hash_type(hash, inner, depth + 1)?;
            }
        }
        TypeExpr::Option(inner) | TypeExpr::Seq(inner) => {
            hash.update([if matches!(ty, TypeExpr::Option(_)) {
                3
            } else {
                6
            }]);
            hash_type(hash, inner, depth + 1)?;
        }
        TypeExpr::Set {
            element,
            equivalence,
        }
        | TypeExpr::Bag {
            element,
            equivalence,
        } => {
            hash.update([if matches!(ty, TypeExpr::Set { .. }) {
                4
            } else {
                5
            }]);
            hash_id(hash, *equivalence);
            hash_type(hash, element, depth + 1)?;
        }
        TypeExpr::Map {
            key,
            value,
            key_equivalence,
        } => {
            hash.update([7]);
            hash_id(hash, *key_equivalence);
            hash_type(hash, key, depth + 1)?;
            hash_type(hash, value, depth + 1)?;
        }
        TypeExpr::Var(var) => {
            hash.update([8]);
            hash.update(var.0.to_be_bytes());
        }
        TypeExpr::Mu { binder, body } => {
            hash.update([9]);
            hash.update(binder.0.to_be_bytes());
            hash_type(hash, body, depth + 1)?;
        }
    }
    Ok(())
}

fn hash_node_contract(hash: &mut Sha256, module: EquivalenceModule) {
    let (tag, entity) = match module {
        EquivalenceModule::UnitExact => (0, None),
        EquivalenceModule::BoolExact => (1, None),
        EquivalenceModule::I64Exact => (2, None),
        EquivalenceModule::F64Bitwise => (3, None),
        EquivalenceModule::TextExact => (4, None),
        EquivalenceModule::TextAsciiCaseInsensitive => (5, None),
        EquivalenceModule::LiveEntityIdExact(entity) => (6, Some(entity)),
        EquivalenceModule::HistoricalEntityIdExact(entity) => (7, Some(entity)),
    };
    hash.update([tag]);
    if let Some(entity) = entity {
        hash_id(hash, entity);
    }
}

fn hash_child(hash: &mut Sha256, child: usize) {
    hash.update((child as u64).to_be_bytes());
}

fn hash_compiled_contract(hash: &mut Sha256, compiled: &CompiledEquivalence) {
    hash_id(hash, compiled.equivalence());
    hash_child(hash, compiled.root_node());
    let mut index = 0;
    while let Some((id, node)) = compiled.node(index) {
        hash_id(hash, id);
        match node {
            CompiledEquivalenceNodeRef::Primitive(primitive) => {
                hash.update([0]);
                hash.update(primitive.module_digest().0);
                hash_node_contract(hash, primitive.contract());
            }
            CompiledEquivalenceNodeRef::Mu { body } => {
                hash.update([1]);
                hash_child(hash, body);
            }
            CompiledEquivalenceNodeRef::Var { binder } => {
                hash.update([2]);
                hash_child(hash, binder);
            }
            CompiledEquivalenceNodeRef::Product(fields) => {
                hash.update([3]);
                hash_child(hash, fields.len());
                for (field, child) in fields {
                    hash_id(hash, *field);
                    hash_child(hash, *child);
                }
            }
            CompiledEquivalenceNodeRef::Option { inner } => {
                hash.update([4]);
                hash_child(hash, inner);
            }
            CompiledEquivalenceNodeRef::Sum(variants) => {
                hash.update([5]);
                hash_child(hash, variants.len());
                for (variant, child) in variants {
                    hash_id(hash, *variant);
                    hash_child(hash, *child);
                }
            }
            CompiledEquivalenceNodeRef::Set { element } => {
                hash.update([6]);
                hash_child(hash, element);
            }
            CompiledEquivalenceNodeRef::Bag { element } => {
                hash.update([7]);
                hash_child(hash, element);
            }
            CompiledEquivalenceNodeRef::Seq { element } => {
                hash.update([8]);
                hash_child(hash, element);
            }
            CompiledEquivalenceNodeRef::Map { key, value } => {
                hash.update([9]);
                hash_child(hash, key);
                hash_child(hash, value);
            }
        }
        index += 1;
    }
    hash_child(hash, index);
}

/// A strictly validated view of one bounded Γ-class leaf. The storage owner
/// retains the bytes; this view neither owns rows nor authenticates a root proof.
#[derive(Debug, Clone, Copy)]
pub struct VerifiedGammaClassLeaf<'a> {
    entries: &'a [u8],
}

impl<'a> VerifiedGammaClassLeaf<'a> {
    #[must_use]
    pub const fn len(&self) -> usize {
        self.entries.len() / 24
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    #[must_use]
    pub fn first_live(&self) -> Option<OrderedOccurrenceCoordinate> {
        self.entries.get(..24).map(decode_occurrence)
    }

    pub fn occurrences(&self) -> impl Iterator<Item = OrderedOccurrenceCoordinate> + '_ {
        self.entries.chunks_exact(24).map(decode_occurrence)
    }
}

fn decode_occurrence(bytes: &[u8]) -> OrderedOccurrenceCoordinate {
    let read = |start| {
        u64::from_be_bytes(
            bytes[start..start + 8]
                .try_into()
                .expect("verified fixed-size occurrence"),
        )
    };
    OrderedOccurrenceCoordinate {
        insertion_sequence: read(0),
        stable_slot: read(8),
        slot_generation: read(16),
    }
}

fn check_occurrence_order(
    entries: &[OrderedOccurrenceCoordinate],
    is_bag: bool,
) -> Result<(), RelationCoordinateError> {
    use std::collections::BTreeSet;
    if entries.len() > GAMMA_LEAF_LIMIT {
        return Err(RelationCoordinateError::PageFull);
    }
    if !is_bag && entries.len() > 1 {
        return Err(RelationCoordinateError::SetClassCardinality);
    }
    let mut handles = BTreeSet::new();
    let mut last = None;
    for occurrence in entries {
        if last.is_some_and(|previous| previous >= occurrence.insertion_sequence)
            || !handles.insert(occurrence.stable_slot)
        {
            return Err(RelationCoordinateError::UnsortedOrDuplicateOccurrence);
        }
        last = Some(occurrence.insertion_sequence);
    }
    Ok(())
}

/// Local, single-leaf transition, not a global class/page-tree transaction.
/// The parent root must authenticate the source leaf and supply the globally
/// authoritative insertion-sequence watermark before applying these mutations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GammaClassLeafMutation {
    DeleteOldest {
        expected: OrderedOccurrenceCoordinate,
    },
    Insert(OrderedOccurrenceCoordinate),
}

/// Immutable single-leaf successor and exact local occurrence witness.
/// Digests only authenticate the *bytes*, not page reachability or WAL commit.
#[derive(Debug, Clone)]
pub struct GammaClassLeafAdvance {
    pub source_digest: ModuleDigest,
    pub target_digest: ModuleDigest,
    pub removed: Vec<OrderedOccurrenceCoordinate>,
    pub inserted: Vec<OrderedOccurrenceCoordinate>,
    pub target_bytes: Vec<u8>,
}

fn leaf_digest(bytes: &[u8]) -> ModuleDigest {
    let mut hasher = Sha256::new();
    hasher.update(GAMMA_LEAF_HASH_DOMAIN);
    hasher.update((bytes.len() as u64).to_be_bytes());
    hasher.update(bytes);
    ModuleDigest(hasher.finalize().into())
}

impl CertifiedRelationCoordinate {
    pub fn certify(
        binding: &SchemaBinding,
        registry: &SemanticRegistry,
        source_incarnation: u128,
        relation: SemanticId,
    ) -> Result<Self, RelationCoordinateError> {
        let projected = binding
            .project(registry)
            .map_err(RelationCoordinateError::InvalidBinding)?;
        let context = projected.context();
        let definition = context
            .schema
            .relation(relation)
            .ok_or(RelationCoordinateError::UnknownRelation(relation))?;
        let column_ids = context
            .schema
            .relation_column_ids(relation)
            .ok_or(RelationCoordinateError::IncompleteRelationContract)?;
        let (tag, equivalences) = match &definition.semantics {
            RelationSemantics::Set {
                column_equivalences,
            } => (0_u8, column_equivalences),
            RelationSemantics::Bag {
                column_equivalences,
            } => (1_u8, column_equivalences),
        };
        if definition.columns.len() != column_ids.len() || column_ids.len() != equivalences.len() {
            return Err(RelationCoordinateError::IncompleteRelationContract);
        }
        let mut hash = Sha256::new();
        hash.update(CERTIFICATE_DOMAIN);
        hash.update(source_incarnation.to_be_bytes());
        hash.update(context.revision().schema.raw().to_be_bytes());
        hash.update(context.revision().environment.raw().to_be_bytes());
        hash_id(&mut hash, relation);
        hash.update([tag]);
        hash.update((definition.columns.len() as u64).to_be_bytes());
        let mut column_compilers = Vec::with_capacity(equivalences.len());
        for ((id, ty), equivalence) in column_ids.iter().zip(&definition.columns).zip(equivalences)
        {
            hash_id(&mut hash, *id);
            hash_id(&mut hash, *equivalence);
            hash_type(&mut hash, ty, 0)?;
            let compiled = registry
                .compile_equivalence(context, *equivalence)
                .map_err(RelationCoordinateError::InvalidEquivalence)?;
            if Some(compiled.domain().clone()) != domain_for_type(ty) {
                return Err(RelationCoordinateError::IncompleteRelationContract);
            }
            hash_compiled_contract(&mut hash, &compiled);
            column_compilers.push(compiled);
        }
        Ok(Self {
            binding: binding.clone(),
            source_incarnation,
            relation,
            is_bag: tag == 1,
            contract_digest: ModuleDigest(hash.finalize().into()),
            column_ids: column_ids.to_vec(),
            column_compilers,
        })
    }

    #[must_use]
    pub const fn contract_digest(&self) -> ModuleDigest {
        self.contract_digest
    }

    #[must_use]
    pub const fn source_incarnation(&self) -> u128 {
        self.source_incarnation
    }

    #[must_use]
    pub fn scope(&self) -> SemanticCoordinateScope {
        SemanticCoordinateScope {
            semantic_revision: self.binding.semantic_revision(),
            relation: self.relation,
            equivalence: self.relation,
            contract_digest: self.contract_digest,
        }
    }

    pub fn encode_class(&self, values: &[Value]) -> Result<Vec<u8>, RelationCoordinateError> {
        if values.len() != self.column_compilers.len() {
            return Err(RelationCoordinateError::ValueArityMismatch);
        }
        let mut fields = kernel_model::PayloadVec::try_from_iter(
            self.column_ids
                .iter()
                .copied()
                .zip(values.iter())
                .zip(&self.column_compilers)
                .map(|((column, value), compiler)| {
                    compiler
                        .canonical_key(value)
                        .map(|key| (column, key))
                        .map_err(RelationCoordinateError::InvalidEquivalence)
                }),
        )?;
        fields.sort_unstable_by_key(|(id, _)| *id);
        self.header_and_payload(&crate::CanonicalEqKey::Product(fields))
    }

    fn header_and_payload(
        &self,
        key: &crate::CanonicalEqKey,
    ) -> Result<Vec<u8>, RelationCoordinateError> {
        let domain = OrderedCoordinateDomain::new(self.scope());
        let mut out = CERTIFICATE_DOMAIN.to_vec();
        out.extend_from_slice(&self.source_incarnation.to_be_bytes());
        out.extend_from_slice(&domain.authority_header());
        out.extend_from_slice(
            &domain
                .encode_key(key)
                .map_err(RelationCoordinateError::InvalidCoordinate)?,
        );
        Ok(out)
    }

    /// Serializes one bounded class leaf, including exact source/Γ binding.
    /// The committed page-root must additionally authenticate these bytes.
    pub fn encode_class_leaf(
        &self,
        values: &[Value],
        entries: &[OrderedOccurrenceCoordinate],
    ) -> Result<Vec<u8>, RelationCoordinateError> {
        check_occurrence_order(entries, self.is_bag)?;
        let class = self.encode_class(values)?;
        let len = u32::try_from(class.len()).map_err(|_| RelationCoordinateError::InvalidPage)?;
        let mut page =
            Vec::with_capacity(GAMMA_LEAF_DOMAIN.len() + 6 + class.len() + 24 * entries.len());
        page.extend_from_slice(GAMMA_LEAF_DOMAIN);
        page.extend_from_slice(&len.to_be_bytes());
        page.extend_from_slice(&class);
        page.extend_from_slice(&(entries.len() as u16).to_be_bytes());
        for entry in entries {
            page.extend_from_slice(&entry.insertion_sequence.to_be_bytes());
            page.extend_from_slice(&entry.stable_slot.to_be_bytes());
            page.extend_from_slice(&entry.slot_generation.to_be_bytes());
        }
        Ok(page)
    }

    /// Validates the entire bounded leaf before exposing any occurrence.
    /// This is a structural proof only, not a substitute for authenticated page references.
    pub fn verify_class_leaf<'a>(
        &self,
        values: &[Value],
        bytes: &'a [u8],
    ) -> Result<VerifiedGammaClassLeaf<'a>, RelationCoordinateError> {
        let class = self.encode_class(values)?;
        let prefix = GAMMA_LEAF_DOMAIN.len();
        let Some(class_size) = bytes.get(prefix..prefix + 4) else {
            return Err(RelationCoordinateError::InvalidPage);
        };
        if bytes.get(..prefix) != Some(GAMMA_LEAF_DOMAIN)
            || u32::from_be_bytes(
                class_size
                    .try_into()
                    .map_err(|_| RelationCoordinateError::InvalidPage)?,
            ) as usize
                != class.len()
        {
            return Err(RelationCoordinateError::InvalidPage);
        }
        let end_class = prefix + 4 + class.len();
        if bytes.get(prefix + 4..end_class) != Some(class.as_slice()) {
            return Err(RelationCoordinateError::InvalidPage);
        }
        let count_bytes = bytes
            .get(end_class..end_class + 2)
            .ok_or(RelationCoordinateError::InvalidPage)?;
        let count = usize::from(u16::from_be_bytes(
            count_bytes
                .try_into()
                .map_err(|_| RelationCoordinateError::InvalidPage)?,
        ));
        if count > GAMMA_LEAF_LIMIT || bytes.len() != end_class + 2 + count * 24 {
            return Err(RelationCoordinateError::InvalidPage);
        }
        let entries = &bytes[end_class + 2..];
        let decoded = entries
            .chunks_exact(24)
            .map(decode_occurrence)
            .collect::<Vec<_>>();
        check_occurrence_order(&decoded, self.is_bag)?;
        Ok(VerifiedGammaClassLeaf { entries })
    }

    /// Apply a local source-relative delta as one all-or-nothing leaf rewrite.
    /// Only a complete class fitting in one leaf is supported. Multi-page
    /// classes, authenticated root checks and global slot reuse are NOT inferred.
    /// `source_sequence_floor` is an external root authority's monotonic lower
    /// bound; the caller must bind it to the source commit, not choose it freely.
    pub fn apply_class_leaf(
        &self,
        values: &[Value],
        source_bytes: &[u8],
        source_sequence_floor: u64,
        operations: &[GammaClassLeafMutation],
    ) -> Result<GammaClassLeafAdvance, RelationCoordinateError> {
        let source = self.verify_class_leaf(values, source_bytes)?;
        let mut entries = source.occurrences().collect::<Vec<_>>();
        let mut floor = source_sequence_floor;
        let mut newest_source_sequence = entries.last().map(|entry| entry.insertion_sequence);
        let mut retired_slots = std::collections::BTreeMap::<u64, u64>::new();
        let mut removed = Vec::new();
        let mut inserted = Vec::new();
        for operation in operations {
            match *operation {
                GammaClassLeafMutation::DeleteOldest { expected } => {
                    let first = entries
                        .first()
                        .copied()
                        .ok_or(RelationCoordinateError::MissingFifoHead)?;
                    if first != expected {
                        return Err(RelationCoordinateError::StaleFifoHead);
                    }
                    entries.remove(0);
                    retired_slots
                        .entry(first.stable_slot)
                        .and_modify(|generation| {
                            *generation = (*generation).max(first.slot_generation)
                        })
                        .or_insert(first.slot_generation);
                    removed.push(first);
                }
                GammaClassLeafMutation::Insert(next) => {
                    if (!self.is_bag && !entries.is_empty()) || entries.len() == GAMMA_LEAF_LIMIT {
                        return Err(if self.is_bag {
                            RelationCoordinateError::PageFull
                        } else {
                            RelationCoordinateError::SetClassCardinality
                        });
                    }
                    if next.insertion_sequence < floor
                        || newest_source_sequence
                            .is_some_and(|prev| next.insertion_sequence <= prev)
                    {
                        return Err(RelationCoordinateError::NonIncreasingInsertionSequence);
                    }
                    if entries
                        .iter()
                        .any(|existing| existing.stable_slot == next.stable_slot)
                        || retired_slots
                            .get(&next.stable_slot)
                            .is_some_and(|retired_generation| {
                                next.slot_generation <= *retired_generation
                            })
                    {
                        return Err(RelationCoordinateError::ReusedLiveSlot);
                    }
                    newest_source_sequence = Some(next.insertion_sequence);
                    floor = next
                        .insertion_sequence
                        .checked_add(1)
                        .ok_or(RelationCoordinateError::NonIncreasingInsertionSequence)?;
                    entries.push(next);
                    inserted.push(next);
                }
            }
        }
        let target_bytes = self.encode_class_leaf(values, &entries)?;
        Ok(GammaClassLeafAdvance {
            source_digest: leaf_digest(source_bytes),
            target_digest: leaf_digest(&target_bytes),
            removed,
            inserted,
            target_bytes,
        })
    }

    pub fn encode_occurrence(
        &self,
        values: &[Value],
        occurrence: OrderedOccurrenceCoordinate,
    ) -> Result<Vec<u8>, RelationCoordinateError> {
        let mut class = self.encode_class(values)?;
        class.extend_from_slice(&occurrence.insertion_sequence.to_be_bytes());
        class.extend_from_slice(&occurrence.stable_slot.to_be_bytes());
        class.extend_from_slice(&occurrence.slot_generation.to_be_bytes());
        Ok(class)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{EquivalenceModule, SchemaAuthority};
    use kernel_schema::{
        RelationDef, Schema, SemanticContext, SemanticEnvironment, StructuralEquivalenceDef,
    };
    use kernel_types::{SchemaRevisionId, SemanticEnvId};
    use std::collections::BTreeMap;

    const RELATION: SemanticId = SemanticId::new(100);
    const INT_EQ: SemanticId = SemanticId::new(21);
    const TEXT_EQ: SemanticId = SemanticId::new(22);

    fn fixture(
        bag: bool,
        column_ids: Vec<SemanticId>,
        text_equivalence: EquivalenceModule,
    ) -> (SchemaBinding, SemanticRegistry) {
        let mut registry = SemanticRegistry::default();
        let int_digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let text_digest = registry.install_equivalence(text_equivalence);
        let mut env = SemanticEnvironment::new(SemanticEnvId::new(11));
        env.pin_module(INT_EQ, int_digest);
        env.pin_module(TEXT_EQ, text_digest);
        let mut schema = Schema::new(SchemaRevisionId::new(7));
        let column_equivalences = vec![INT_EQ, TEXT_EQ];
        schema
            .define_relation_with_column_ids(
                RelationDef {
                    id: RELATION,
                    columns: vec![
                        TypeExpr::Scalar(ScalarType::I64),
                        TypeExpr::Scalar(ScalarType::Text),
                    ],
                    semantics: if bag {
                        RelationSemantics::Bag {
                            column_equivalences,
                        }
                    } else {
                        RelationSemantics::Set {
                            column_equivalences,
                        }
                    },
                },
                column_ids,
            )
            .unwrap();
        let binding = SchemaAuthority::certify(
            &SemanticContext {
                schema,
                environment: env,
            },
            &registry,
        )
        .unwrap();
        (binding, registry)
    }

    #[test]
    fn exact_custom_gamma_fifo_and_generation_under_same_source() {
        let (binding, registry) = fixture(
            true,
            vec![SemanticId::new(90), SemanticId::new(2)],
            EquivalenceModule::TextAsciiCaseInsensitive,
        );
        let certified =
            CertifiedRelationCoordinate::certify(&binding, &registry, 500, RELATION).unwrap();
        let alice = [Value::I64(-9), Value::Text("ALICE".into())];
        let equivalent = [Value::I64(-9), Value::Text("alice".into())];
        let other = [Value::I64(-8), Value::Text("alice".into())];
        assert_eq!(
            certified.encode_class(&alice).unwrap(),
            certified.encode_class(&equivalent).unwrap()
        );
        assert_ne!(
            certified.encode_class(&alice).unwrap(),
            certified.encode_class(&other).unwrap()
        );
        let a = OrderedOccurrenceCoordinate {
            insertion_sequence: 2,
            stable_slot: 99,
            slot_generation: 1,
        };
        let b = OrderedOccurrenceCoordinate {
            insertion_sequence: 3,
            stable_slot: 1,
            slot_generation: 1,
        };
        let reused = OrderedOccurrenceCoordinate {
            insertion_sequence: 4,
            stable_slot: 99,
            slot_generation: 2,
        };
        assert!(
            certified.encode_occurrence(&alice, a).unwrap()
                < certified.encode_occurrence(&equivalent, b).unwrap()
        );
        assert!(
            certified.encode_occurrence(&equivalent, b).unwrap()
                < certified.encode_occurrence(&alice, reused).unwrap()
        );
        assert_ne!(
            certified.encode_occurrence(&alice, a).unwrap(),
            certified.encode_occurrence(&alice, reused).unwrap()
        );
    }

    #[test]
    fn digest_is_pinned_to_schema_gamma_and_source_without_caller_hashes() {
        let ids = vec![SemanticId::new(90), SemanticId::new(2)];
        let (binding, registry) = fixture(
            true,
            ids.clone(),
            EquivalenceModule::TextAsciiCaseInsensitive,
        );
        let base =
            CertifiedRelationCoordinate::certify(&binding, &registry, 500, RELATION).unwrap();
        let identical =
            CertifiedRelationCoordinate::certify(&binding, &registry, 500, RELATION).unwrap();
        assert_eq!(base.contract_digest(), identical.contract_digest());
        let different_source =
            CertifiedRelationCoordinate::certify(&binding, &registry, 501, RELATION).unwrap();
        assert_ne!(base.contract_digest(), different_source.contract_digest());
        let (binding, registry) = fixture(
            false,
            ids.clone(),
            EquivalenceModule::TextAsciiCaseInsensitive,
        );
        let set = CertifiedRelationCoordinate::certify(&binding, &registry, 500, RELATION).unwrap();
        assert_ne!(base.contract_digest(), set.contract_digest());
        let (binding, registry) = fixture(
            true,
            vec![ids[1], ids[0]],
            EquivalenceModule::TextAsciiCaseInsensitive,
        );
        let reordered =
            CertifiedRelationCoordinate::certify(&binding, &registry, 500, RELATION).unwrap();
        assert_ne!(base.contract_digest(), reordered.contract_digest());
        let (binding, registry) = fixture(true, ids, EquivalenceModule::TextExact);
        let different_gamma =
            CertifiedRelationCoordinate::certify(&binding, &registry, 500, RELATION).unwrap();
        assert_ne!(base.contract_digest(), different_gamma.contract_digest());
    }

    #[test]
    fn full_structural_dependency_closure_changes_certificate() {
        let struct_eq = SemanticId::new(41);
        let leaf = SemanticId::new(42);
        let field = SemanticId::new(43);
        let mut certificates = Vec::new();
        for module in [
            EquivalenceModule::TextExact,
            EquivalenceModule::TextAsciiCaseInsensitive,
        ] {
            let mut registry = SemanticRegistry::default();
            let digest = registry.install_equivalence(module);
            let mut env = SemanticEnvironment::new(SemanticEnvId::new(11));
            env.pin_module(leaf, digest);
            let mut schema = Schema::new(SchemaRevisionId::new(7));
            schema
                .define_structural_equivalence(
                    struct_eq,
                    StructuralEquivalenceDef::Product {
                        fields: BTreeMap::from([(field, leaf)]),
                    },
                )
                .unwrap();
            schema
                .define_relation_with_column_ids(
                    RelationDef {
                        id: RELATION,
                        columns: vec![TypeExpr::Product(BTreeMap::from([(
                            field,
                            TypeExpr::Scalar(ScalarType::Text),
                        )]))],
                        semantics: RelationSemantics::Bag {
                            column_equivalences: vec![struct_eq],
                        },
                    },
                    vec![SemanticId::new(77)],
                )
                .unwrap();
            let binding = SchemaAuthority::certify(
                &SemanticContext {
                    schema,
                    environment: env,
                },
                &registry,
            )
            .unwrap();
            certificates.push(
                CertifiedRelationCoordinate::certify(&binding, &registry, 100, RELATION).unwrap(),
            );
        }
        assert_ne!(
            certificates[0].contract_digest(),
            certificates[1].contract_digest()
        );
        let value = Value::Product(BTreeMap::from([(field, Value::Text("Hi".into()))]).into());
        assert_ne!(
            certificates[0].encode_class(&[value.clone()]).unwrap(),
            certificates[1].encode_class(&[value]).unwrap()
        );
    }

    #[test]
    fn fail_closed_on_unknown_relation_and_wrong_value_shape() {
        let (binding, registry) = fixture(
            true,
            vec![SemanticId::new(1), SemanticId::new(2)],
            EquivalenceModule::TextExact,
        );
        assert_eq!(
            CertifiedRelationCoordinate::certify(&binding, &registry, 1, SemanticId::new(999))
                .unwrap_err(),
            RelationCoordinateError::UnknownRelation(SemanticId::new(999))
        );
        let certified =
            CertifiedRelationCoordinate::certify(&binding, &registry, 1, RELATION).unwrap();
        assert_eq!(
            certified.encode_class(&[Value::I64(1)]),
            Err(RelationCoordinateError::ValueArityMismatch)
        );
        assert!(matches!(
            certified.encode_class(&[Value::Text("invalid".into()), Value::Text("x".into())]),
            Err(RelationCoordinateError::InvalidEquivalence(_))
        ));
    }
    #[test]
    fn borrowed_page_leaf_enforces_fifo_source_and_slot_generation() {
        let (binding, registry) = fixture(
            true,
            vec![SemanticId::new(1), SemanticId::new(2)],
            EquivalenceModule::TextAsciiCaseInsensitive,
        );
        let owner =
            CertifiedRelationCoordinate::certify(&binding, &registry, 100, RELATION).unwrap();
        let alien =
            CertifiedRelationCoordinate::certify(&binding, &registry, 101, RELATION).unwrap();
        let row = [Value::I64(1), Value::Text("Alpha".into())];
        let equivalent = [Value::I64(1), Value::Text("ALPHA".into())];
        let early = OrderedOccurrenceCoordinate {
            insertion_sequence: 8,
            stable_slot: 100,
            slot_generation: 1,
        };
        let late = OrderedOccurrenceCoordinate {
            insertion_sequence: 9,
            stable_slot: 2,
            slot_generation: 7,
        };
        let page = owner.encode_class_leaf(&row, &[early, late]).unwrap();
        let view = owner.verify_class_leaf(&equivalent, &page).unwrap();
        assert_eq!(view.first_live(), Some(early));
        assert_eq!(view.occurrences().collect::<Vec<_>>(), vec![early, late]);
        assert_eq!(view.len(), 2);
        assert!(matches!(
            alien.verify_class_leaf(&row, &page),
            Err(RelationCoordinateError::InvalidPage)
        ));
        let mut torn = page.clone();
        torn.pop();
        assert!(matches!(
            owner.verify_class_leaf(&row, &torn),
            Err(RelationCoordinateError::InvalidPage)
        ));
        let mut corrupt = page;
        let entry_start = corrupt.len() - 48;
        corrupt[entry_start + 7] = 10;
        assert!(matches!(
            owner.verify_class_leaf(&row, &corrupt),
            Err(RelationCoordinateError::UnsortedOrDuplicateOccurrence)
        ));
        assert!(matches!(
            owner.encode_class_leaf(&row, &[late, early]),
            Err(RelationCoordinateError::UnsortedOrDuplicateOccurrence)
        ));
        assert!(matches!(
            owner.encode_class_leaf(&row, &[early, early]),
            Err(RelationCoordinateError::UnsortedOrDuplicateOccurrence)
        ));
    }

    #[test]
    fn leaf_size_is_bounded_and_empty_page_is_explicit() {
        let (binding, registry) = fixture(
            false,
            vec![SemanticId::new(1), SemanticId::new(2)],
            EquivalenceModule::TextExact,
        );
        let owner = CertifiedRelationCoordinate::certify(&binding, &registry, 1, RELATION).unwrap();
        let row = [Value::I64(1), Value::Text("empty".into())];
        let empty = owner.encode_class_leaf(&row, &[]).unwrap();
        assert!(owner.verify_class_leaf(&row, &empty).unwrap().is_empty());
        let overfull: Vec<_> = (0..257)
            .map(|n| OrderedOccurrenceCoordinate {
                insertion_sequence: n,
                stable_slot: n,
                slot_generation: 1,
            })
            .collect();
        assert!(matches!(
            owner.encode_class_leaf(&row, &overfull),
            Err(RelationCoordinateError::PageFull)
        ));
    }

    fn occurrence(sequence: u64, slot: u64, generation: u64) -> OrderedOccurrenceCoordinate {
        OrderedOccurrenceCoordinate {
            insertion_sequence: sequence,
            stable_slot: slot,
            slot_generation: generation,
        }
    }

    #[test]
    fn local_apply_is_atomic_and_exact_for_custom_gamma_bag_fifo() {
        let (binding, registry) = fixture(
            true,
            vec![SemanticId::new(1), SemanticId::new(2)],
            EquivalenceModule::TextAsciiCaseInsensitive,
        );
        let scope =
            CertifiedRelationCoordinate::certify(&binding, &registry, 89, RELATION).unwrap();
        let row = [Value::I64(4), Value::Text("Alpha".into())];
        let equivalent = [Value::I64(4), Value::Text("aLPHA".into())];
        let earliest = occurrence(14, 100, 3);
        let next = occurrence(19, 2, 8);
        let created = occurrence(22, 100, 4);
        let source = scope.encode_class_leaf(&row, &[earliest, next]).unwrap();
        let advance = scope
            .apply_class_leaf(
                &equivalent,
                &source,
                20,
                &[
                    GammaClassLeafMutation::DeleteOldest { expected: earliest },
                    GammaClassLeafMutation::Insert(created),
                ],
            )
            .unwrap();
        assert_eq!(advance.removed, vec![earliest]);
        assert_eq!(advance.inserted, vec![created]);
        assert_eq!(advance.source_digest, leaf_digest(&source));
        assert_eq!(advance.target_digest, leaf_digest(&advance.target_bytes));
        assert_ne!(advance.source_digest, advance.target_digest);
        assert_eq!(
            scope
                .verify_class_leaf(&row, &advance.target_bytes)
                .unwrap()
                .occurrences()
                .collect::<Vec<_>>(),
            vec![next, created],
        );
        assert_eq!(
            scope.verify_class_leaf(&row, &source).unwrap().first_live(),
            Some(earliest)
        );
        assert_eq!(
            scope
                .apply_class_leaf(
                    &row,
                    &advance.target_bytes,
                    23,
                    &[GammaClassLeafMutation::DeleteOldest { expected: earliest }]
                )
                .unwrap_err(),
            RelationCoordinateError::StaleFifoHead,
        );
        assert_eq!(
            scope
                .apply_class_leaf(
                    &row,
                    &source,
                    20,
                    &[GammaClassLeafMutation::DeleteOldest { expected: next }]
                )
                .unwrap_err(),
            RelationCoordinateError::StaleFifoHead,
        );
        assert_eq!(
            scope
                .apply_class_leaf(
                    &row,
                    &source,
                    20,
                    &[GammaClassLeafMutation::Insert(occurrence(20, 100, 4))]
                )
                .unwrap_err(),
            RelationCoordinateError::ReusedLiveSlot,
        );
        assert_eq!(
            scope
                .apply_class_leaf(
                    &row,
                    &source,
                    23,
                    &[GammaClassLeafMutation::Insert(created)]
                )
                .unwrap_err(),
            RelationCoordinateError::NonIncreasingInsertionSequence,
        );
        assert_eq!(
            scope
                .apply_class_leaf(
                    &row,
                    &source,
                    20,
                    &[
                        GammaClassLeafMutation::DeleteOldest { expected: earliest },
                        GammaClassLeafMutation::Insert(occurrence(22, 100, 3)),
                    ]
                )
                .unwrap_err(),
            RelationCoordinateError::ReusedLiveSlot,
        );
        let wrong = [Value::I64(4), Value::Text("Beta".into())];
        assert!(matches!(
            scope.apply_class_leaf(&wrong, &source, 20, &[]),
            Err(RelationCoordinateError::InvalidPage),
        ));
    }

    #[test]
    fn set_leaf_rejects_duplicate_members_and_malformed_source() {
        let (binding, registry) = fixture(
            false,
            vec![SemanticId::new(1), SemanticId::new(2)],
            EquivalenceModule::TextAsciiCaseInsensitive,
        );
        let scope = CertifiedRelationCoordinate::certify(&binding, &registry, 2, RELATION).unwrap();
        let row = [Value::I64(1), Value::Text("set".into())];
        let old = occurrence(7, 3, 0);
        let new = occurrence(8, 4, 0);
        assert_eq!(
            scope.encode_class_leaf(&row, &[old, new]).unwrap_err(),
            RelationCoordinateError::SetClassCardinality,
        );
        let original = scope.encode_class_leaf(&row, &[old]).unwrap();
        assert_eq!(
            scope
                .apply_class_leaf(&row, &original, 8, &[GammaClassLeafMutation::Insert(new)])
                .unwrap_err(),
            RelationCoordinateError::SetClassCardinality,
        );
        let mut corrupted = original.clone();
        let count_offset = corrupted.len() - 26;
        corrupted[count_offset..count_offset + 2].copy_from_slice(&2u16.to_be_bytes());
        corrupted.extend_from_slice(&new.insertion_sequence.to_be_bytes());
        corrupted.extend_from_slice(&new.stable_slot.to_be_bytes());
        corrupted.extend_from_slice(&new.slot_generation.to_be_bytes());
        assert_eq!(
            scope.verify_class_leaf(&row, &corrupted).unwrap_err(),
            RelationCoordinateError::SetClassCardinality
        );
        let next = scope
            .apply_class_leaf(
                &row,
                &original,
                8,
                &[
                    GammaClassLeafMutation::DeleteOldest { expected: old },
                    GammaClassLeafMutation::Insert(new),
                ],
            )
            .unwrap();
        assert_eq!(
            scope
                .verify_class_leaf(&row, &next.target_bytes)
                .unwrap()
                .first_live(),
            Some(new)
        );
        assert_eq!(
            scope
                .apply_class_leaf(
                    &row,
                    &original,
                    8,
                    &[
                        GammaClassLeafMutation::DeleteOldest { expected: old },
                        GammaClassLeafMutation::Insert(occurrence(7, 4, 0))
                    ]
                )
                .unwrap_err(),
            RelationCoordinateError::NonIncreasingInsertionSequence,
        );
    }

    #[test]
    fn bounded_leaf_apply_refuses_flush_and_aliases_across_generations() {
        let (binding, registry) = fixture(
            true,
            vec![SemanticId::new(1), SemanticId::new(2)],
            EquivalenceModule::TextExact,
        );
        let scope =
            CertifiedRelationCoordinate::certify(&binding, &registry, 10, RELATION).unwrap();
        let row = [Value::I64(1), Value::Text("bulk".into())];
        let entries = (0..256).map(|i| occurrence(i, i, 0)).collect::<Vec<_>>();
        let source = scope.encode_class_leaf(&row, &entries).unwrap();
        let last = occurrence(256, 256, 0);
        assert_eq!(
            scope
                .apply_class_leaf(&row, &source, 256, &[GammaClassLeafMutation::Insert(last)])
                .unwrap_err(),
            RelationCoordinateError::PageFull
        );
        let successful = scope
            .apply_class_leaf(
                &row,
                &source,
                256,
                &[
                    GammaClassLeafMutation::DeleteOldest {
                        expected: entries[0],
                    },
                    GammaClassLeafMutation::Insert(last),
                ],
            )
            .unwrap();
        assert_eq!(
            scope
                .verify_class_leaf(&row, &successful.target_bytes)
                .unwrap()
                .len(),
            256
        );
        let aliased = [occurrence(0, 3, 0), occurrence(1, 3, 1)];
        assert_eq!(
            scope.encode_class_leaf(&row, &aliased).unwrap_err(),
            RelationCoordinateError::UnsortedOrDuplicateOccurrence
        );
        let empty = scope.encode_class_leaf(&row, &[]).unwrap();
        assert_eq!(
            scope
                .apply_class_leaf(
                    &row,
                    &empty,
                    1,
                    &[GammaClassLeafMutation::DeleteOldest { expected: last }]
                )
                .unwrap_err(),
            RelationCoordinateError::MissingFifoHead
        );
        assert_eq!(
            scope
                .apply_class_leaf(
                    &row,
                    &empty,
                    u64::MAX,
                    &[GammaClassLeafMutation::Insert(occurrence(u64::MAX, 0, 0))]
                )
                .unwrap_err(),
            RelationCoordinateError::NonIncreasingInsertionSequence
        );
    }
}
