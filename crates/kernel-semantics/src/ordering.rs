use std::cmp::Ordering as CmpOrdering;
use std::collections::{BTreeMap, BTreeSet};

use kernel_model::{PayloadBox, PayloadText, PayloadVec, Value};
use kernel_schema::{
    ModuleDigest, SemanticContext, StructuralEquivalenceDef, StructuralOrderingDef,
};
use kernel_types::SemanticId;

use crate::canonical_key::{
    CanonicalCompareEvent1274, FiniteMeasure, FiniteMeasureEntry, MeasuredCanonicalOrd1274,
    measure_text_cmp1293, measured_sequence_cmp1274,
};
use crate::contracts::OrderingCompatibilitySpec;
use crate::equivalence::EquivalenceDomain;
use crate::equivalence::{CanonicalEquivalenceTraversal1150, CanonicalVisit1261};
use crate::error::SemanticError;
use crate::module_digest::typed_entity_digest;
use crate::registry::SemanticRegistry;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum OrderingModule {
    UnitExact,
    BoolAscending,
    I64Ascending,
    F64Total,
    TextBinary,
    TextAsciiCaseInsensitive,
    TextAsciiCaseInsensitiveThenBinary,
    LiveEntityIdAscending(SemanticId),
    HistoricalEntityIdAscending(SemanticId),
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CanonicalOrderKey {
    Unit,
    Bool(bool),
    I64(i64),
    F64Total(i64),
    TextBinary(PayloadText),
    TextAsciiCaseInsensitive(PayloadText),
    TextAsciiCaseInsensitiveThenBinary(PayloadText, PayloadText),
    LiveEntityId {
        entity_type: SemanticId,
        id: kernel_types::EntityId,
    },
    HistoricalEntityId {
        entity_type: SemanticId,
        id: kernel_types::EntityId,
    },
    Product(PayloadVec<Self>),
    Option {
        rank: u8,
        value: Option<PayloadBox<Self>>,
    },
    Variant {
        rank: u32,
        value: PayloadBox<Self>,
    },
    Seq(PayloadVec<Self>),
    Set(FiniteMeasure<Self>),
    Bag(FiniteMeasure<CanonicalOrderBagAtom>),
    Map(FiniteMeasure<CanonicalOrderMapAtom>),
}

pub type CanonicalOrderClassKey = CanonicalOrderKey;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CanonicalOrderBagAtom {
    pub value: CanonicalOrderKey,
    pub stored_count: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CanonicalOrderMapAtom {
    pub key: CanonicalOrderKey,
    pub value: CanonicalOrderKey,
}

impl CanonicalOrderKey {
    /// Source-side extent for one typed comparison. This reads shape and
    /// lengths only; peer bytes are admitted by the comparison callback.
    pub fn comparison_shape1336(&self) -> Option<(usize, usize)> {
        use CanonicalOrderKey::*;
        let combine = |(a, b): (usize, usize), (c, d): (usize, usize)| {
            Some((a.checked_add(c)?, b.checked_add(d)?))
        };
        let base = (1, 0);
        match self {
            TextBinary(x) | TextAsciiCaseInsensitive(x) => Some((1, x.len())),
            TextAsciiCaseInsensitiveThenBinary(a, b) => Some((1, a.len().checked_add(b.len())?)),
            Product(values) | Seq(values) => values
                .iter()
                .try_fold(base, |sum, key| combine(sum, key.comparison_shape1336()?)),
            Option {
                value: Some(key), ..
            }
            | Variant { value: key, .. } => combine(base, key.comparison_shape1336()?),
            Set(values) => values.iter().try_fold(base, |sum, entry| {
                combine(combine(sum, (1, 0))?, entry.atom.comparison_shape1336()?)
            }),
            Bag(values) => values.iter().try_fold(base, |sum, entry| {
                combine(
                    combine(sum, (2, 0))?,
                    entry.atom.value.comparison_shape1336()?,
                )
            }),
            Map(values) => values.iter().try_fold(base, |sum, entry| {
                combine(
                    combine(
                        combine(sum, (2, 0))?,
                        entry.atom.key.comparison_shape1336()?,
                    )?,
                    entry.atom.value.comparison_shape1336()?,
                )
            }),
            _ => Some(base),
        }
    }
    pub fn try_compare_typed1310<E>(
        &self,
        right: &Self,
        meter: &mut impl FnMut(CanonicalCompareEvent1274) -> Result<(), E>,
    ) -> Result<CmpOrdering, E> {
        self.try_cmp1274(right, meter)
    }
}
impl MeasuredCanonicalOrd1274 for CanonicalOrderKey {
    fn try_cmp1274<E>(
        &self,
        right: &Self,
        meter: &mut impl FnMut(CanonicalCompareEvent1274) -> Result<(), E>,
    ) -> Result<CmpOrdering, E> {
        use CanonicalOrderKey::*;
        meter(CanonicalCompareEvent1274::Atom)?;
        match (self, right) {
            (TextBinary(a), TextBinary(b))
            | (TextAsciiCaseInsensitive(a), TextAsciiCaseInsensitive(b)) => {
                measure_text_cmp1293(a.as_str(), b.as_str(), meter)
            }
            (
                TextAsciiCaseInsensitiveThenBinary(a, x),
                TextAsciiCaseInsensitiveThenBinary(b, y),
            ) => {
                let class = measure_text_cmp1293(a.as_str(), b.as_str(), meter)?;
                if class.is_eq() {
                    measure_text_cmp1293(x.as_str(), y.as_str(), meter)
                } else {
                    Ok(class)
                }
            }
            (Product(a), Product(b)) | (Seq(a), Seq(b)) => {
                measured_sequence_cmp1274(a, b, meter, Self::try_cmp1274)
            }
            (Option { rank: a, value: x }, Option { rank: b, value: y }) => {
                let rank = a.cmp(b);
                if rank.is_ne() {
                    return Ok(rank);
                }
                match (x, y) {
                    (Some(x), Some(y)) => x.try_cmp1274(y, meter),
                    _ => Ok(x.is_some().cmp(&y.is_some())),
                }
            }
            (Variant { rank: a, value: x }, Variant { rank: b, value: y }) => {
                let rank = a.cmp(b);
                if rank.is_ne() {
                    Ok(rank)
                } else {
                    x.try_cmp1274(y, meter)
                }
            }
            (Set(a), Set(b)) => {
                measured_sequence_cmp1274(a, b, meter, FiniteMeasureEntry::try_cmp1274)
            }
            (Bag(a), Bag(b)) => {
                measured_sequence_cmp1274(a, b, meter, FiniteMeasureEntry::try_cmp1274)
            }
            (Map(a), Map(b)) => {
                measured_sequence_cmp1274(a, b, meter, FiniteMeasureEntry::try_cmp1274)
            }
            _ => Ok(self.cmp(right)),
        }
    }
}
impl MeasuredCanonicalOrd1274 for CanonicalOrderBagAtom {
    fn try_cmp1274<E>(
        &self,
        right: &Self,
        meter: &mut impl FnMut(CanonicalCompareEvent1274) -> Result<(), E>,
    ) -> Result<CmpOrdering, E> {
        meter(CanonicalCompareEvent1274::Atom)?;
        Ok(self
            .value
            .try_cmp1274(&right.value, meter)?
            .then_with(|| self.stored_count.cmp(&right.stored_count)))
    }
}
impl MeasuredCanonicalOrd1274 for CanonicalOrderMapAtom {
    fn try_cmp1274<E>(
        &self,
        right: &Self,
        meter: &mut impl FnMut(CanonicalCompareEvent1274) -> Result<(), E>,
    ) -> Result<CmpOrdering, E> {
        meter(CanonicalCompareEvent1274::Atom)?;
        let key = self.key.try_cmp1274(&right.key, meter)?;
        if key.is_eq() {
            self.value.try_cmp1274(&right.value, meter)
        } else {
            Ok(key)
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResolvedPrimitiveOrdering {
    ordering: SemanticId,
    module_digest: ModuleDigest,
    contract: OrderingModule,
}

fn compare_text_ordering1288<E>(
    contract: OrderingModule,
    left: &str,
    right: &str,
    mut admit: impl FnMut(usize) -> Result<(), E>,
) -> Result<Option<CmpOrdering>, E> {
    use OrderingModule::{
        TextAsciiCaseInsensitive, TextAsciiCaseInsensitiveThenBinary, TextBinary,
    };
    if !matches!(
        contract,
        TextBinary | TextAsciiCaseInsensitive | TextAsciiCaseInsensitiveThenBinary
    ) {
        return Ok(None);
    }
    if std::ptr::eq(left, right) {
        return Ok(Some(CmpOrdering::Equal));
    }
    let bytes = left.len().min(right.len()).saturating_mul(2);
    admit(bytes)?;
    if contract == TextBinary {
        return Ok(Some(left.cmp(right)));
    }
    let folded = left
        .bytes()
        .map(|b| b.to_ascii_lowercase())
        .cmp(right.bytes().map(|b| b.to_ascii_lowercase()));
    if contract == TextAsciiCaseInsensitiveThenBinary && folded.is_eq() {
        admit(bytes)?;
        Ok(Some(left.cmp(right)))
    } else {
        Ok(Some(folded))
    }
}

impl ResolvedPrimitiveOrdering {
    const fn new(
        ordering: SemanticId,
        module_digest: ModuleDigest,
        contract: OrderingModule,
    ) -> Self {
        Self {
            ordering,
            module_digest,
            contract,
        }
    }

    #[must_use]
    pub const fn ordering(&self) -> SemanticId {
        self.ordering
    }

    #[must_use]
    pub const fn module_digest(&self) -> ModuleDigest {
        self.module_digest
    }

    #[must_use]
    pub const fn contract(&self) -> OrderingModule {
        self.contract
    }

    pub fn compare_borrowed_text1288<E>(
        &self,
        left: &str,
        right: &str,
        admit: impl FnMut(usize) -> Result<(), E>,
    ) -> Result<Option<CmpOrdering>, E> {
        compare_text_ordering1288(self.contract, left, right, admit)
    }

    pub fn compare(&self, left: &Value, right: &Value) -> Result<CmpOrdering, SemanticError> {
        self.contract.compare(left, right, self.ordering)
    }

    pub fn canonical_key(&self, value: &Value) -> Result<CanonicalOrderKey, SemanticError> {
        let key = match (self.contract, value) {
            (OrderingModule::UnitExact, Value::Unit) => CanonicalOrderKey::Unit,
            (OrderingModule::BoolAscending, Value::Bool(value)) => CanonicalOrderKey::Bool(*value),
            (OrderingModule::I64Ascending, Value::I64(value)) => CanonicalOrderKey::I64(*value),
            (OrderingModule::F64Total, Value::F64Bits(bits)) => {
                let signed = bits.cast_signed();
                let sortable = signed ^ ((signed >> 63).cast_unsigned() >> 1).cast_signed();
                CanonicalOrderKey::F64Total(sortable)
            }
            (OrderingModule::TextBinary, Value::Text(value)) => {
                CanonicalOrderKey::TextBinary(value.clone())
            }
            (OrderingModule::TextAsciiCaseInsensitive, Value::Text(value)) => {
                CanonicalOrderKey::TextAsciiCaseInsensitive(value.ascii_lowercase())
            }
            (OrderingModule::TextAsciiCaseInsensitiveThenBinary, Value::Text(value)) => {
                CanonicalOrderKey::TextAsciiCaseInsensitiveThenBinary(
                    value.ascii_lowercase(),
                    value.clone(),
                )
            }
            (
                OrderingModule::LiveEntityIdAscending(expected),
                Value::LiveEntityRef { entity_type, id },
            ) if entity_type == &expected => CanonicalOrderKey::LiveEntityId {
                entity_type: expected,
                id: *id,
            },
            (
                OrderingModule::HistoricalEntityIdAscending(expected),
                Value::HistoricalEntityId { entity_type, id },
            ) if entity_type == &expected => CanonicalOrderKey::HistoricalEntityId {
                entity_type: expected,
                id: *id,
            },
            _ => return Err(SemanticError::TypeMismatch(self.ordering)),
        };
        Ok(key)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OrderingDomain {
    Unit,
    Bool,
    I64,
    F64,
    Text,
    LiveEntityRef(SemanticId),
    HistoricalEntityId(SemanticId),
    Product(BTreeMap<SemanticId, Self>),
    Option(Box<Self>),
    Sum(BTreeMap<SemanticId, Self>),
    Set(Box<Self>),
    Bag(Box<Self>),
    Seq(Box<Self>),
    Map { key: Box<Self>, value: Box<Self> },
    Mu(Box<Self>),
    Var(usize),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompiledOrdering {
    ordering: SemanticId,
    domain: OrderingDomain,
    root: usize,
    nodes: Vec<CompiledOrderingNode>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CompiledOrderingNode {
    ordering: SemanticId,
    kind: CompiledOrderingKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum CompiledOrderingKind {
    Primitive(ResolvedPrimitiveOrdering),
    Mu { body: usize },
    Var { binder: usize },
    Product(Vec<(SemanticId, usize)>),
    Option { inner: usize, none_first: bool },
    Sum(BTreeMap<SemanticId, (u32, usize)>),
    Set { element: usize },
    Bag { element: usize },
    Seq { element: usize },
    Map { key: usize, value: usize },
}

struct OrderingCompileState<'a> {
    context: &'a SemanticContext,
    nodes: &'a mut Vec<CompiledOrderingNode>,
    stack: &'a mut BTreeSet<SemanticId>,
    binders: &'a mut Vec<(SemanticId, usize, usize)>,
}

impl CompiledOrdering {
    #[must_use]
    pub const fn ordering(&self) -> SemanticId {
        self.ordering
    }

    #[must_use]
    pub const fn domain(&self) -> &OrderingDomain {
        &self.domain
    }

    pub fn compare(&self, left: &Value, right: &Value) -> Result<CmpOrdering, SemanticError> {
        Ok(self.canonical_key(left)?.cmp(&self.canonical_key(right)?))
    }

    pub fn canonical_key(&self, value: &Value) -> Result<CanonicalOrderKey, SemanticError> {
        self.canonical_key_at(self.root, value)
    }

    fn canonical_key_at(
        &self,
        node_index: usize,
        value: &Value,
    ) -> Result<CanonicalOrderKey, SemanticError> {
        let node = &self.nodes[node_index];
        match (&node.kind, value) {
            (CompiledOrderingKind::Primitive(resolved), _) => resolved.canonical_key(value),
            (CompiledOrderingKind::Mu { body }, _) => self.canonical_key_at(*body, value),
            (CompiledOrderingKind::Var { binder }, _) => self.canonical_key_at(*binder, value),
            (CompiledOrderingKind::Product(fields), Value::Product(values)) => {
                if fields.len() != values.len() {
                    return Err(SemanticError::TypeMismatch(node.ordering));
                }
                PayloadVec::try_from_iter(fields.iter().map(|(field, child)| {
                    let value = values
                        .get(field)
                        .ok_or(SemanticError::TypeMismatch(node.ordering))?;
                    self.canonical_key_at(*child, value)
                }))
                .map(CanonicalOrderKey::Product)
            }
            (CompiledOrderingKind::Option { inner, none_first }, Value::Option(value)) => {
                match value.as_deref() {
                    None => Ok(CanonicalOrderKey::Option {
                        rank: u8::from(!*none_first),
                        value: None,
                    }),
                    Some(value) => Ok(CanonicalOrderKey::Option {
                        rank: u8::from(*none_first),
                        value: Some(PayloadBox::new(self.canonical_key_at(*inner, value)?)),
                    }),
                }
            }
            (CompiledOrderingKind::Sum(variants), Value::Variant { tag, value }) => {
                let (rank, child) = variants
                    .get(tag)
                    .copied()
                    .ok_or(SemanticError::TypeMismatch(node.ordering))?;
                Ok(CanonicalOrderKey::Variant {
                    rank,
                    value: PayloadBox::new(self.canonical_key_at(child, value)?),
                })
            }
            (CompiledOrderingKind::Seq { element }, Value::Seq(values)) => {
                PayloadVec::try_from_iter(
                    values
                        .iter()
                        .map(|value| self.canonical_key_at(*element, value)),
                )
                .map(CanonicalOrderKey::Seq)
            }
            (CompiledOrderingKind::Set { element }, Value::Set { elements, .. }) => {
                let atoms = elements
                    .iter()
                    .map(|value| self.canonical_key_at(*element, value));
                crate::canonical_key::try_finite_measure_from_atoms(atoms)
                    .map(CanonicalOrderKey::Set)
            }
            (CompiledOrderingKind::Bag { element }, Value::Bag { entries, .. }) => {
                let atoms = entries.iter().map(|(value, stored_count)| {
                    Ok(CanonicalOrderBagAtom {
                        value: self.canonical_key_at(*element, value)?,
                        stored_count: *stored_count,
                    })
                });
                crate::canonical_key::try_finite_measure_from_atoms(atoms)
                    .map(CanonicalOrderKey::Bag)
            }
            (CompiledOrderingKind::Map { key, value }, Value::Map { entries, .. }) => {
                let atoms = entries.iter().map(|(entry_key, entry_value)| {
                    Ok(CanonicalOrderMapAtom {
                        key: self.canonical_key_at(*key, entry_key)?,
                        value: self.canonical_key_at(*value, entry_value)?,
                    })
                });
                crate::canonical_key::try_finite_measure_from_atoms(atoms)
                    .map(CanonicalOrderKey::Map)
            }
            _ => Err(SemanticError::TypeMismatch(node.ordering)),
        }
    }
}

impl From<EquivalenceDomain> for OrderingDomain {
    fn from(domain: EquivalenceDomain) -> Self {
        match domain {
            EquivalenceDomain::Unit => Self::Unit,
            EquivalenceDomain::Bool => Self::Bool,
            EquivalenceDomain::I64 => Self::I64,
            EquivalenceDomain::F64 => Self::F64,
            EquivalenceDomain::Text => Self::Text,
            EquivalenceDomain::LiveEntityRef(entity_type) => Self::LiveEntityRef(entity_type),
            EquivalenceDomain::HistoricalEntityId(entity_type) => {
                Self::HistoricalEntityId(entity_type)
            }
            EquivalenceDomain::Product(fields) => Self::Product(
                fields
                    .into_iter()
                    .map(|(field, child)| (field, Self::from(child)))
                    .collect(),
            ),
            EquivalenceDomain::Option(inner) => Self::Option(Box::new(Self::from(*inner))),
            EquivalenceDomain::Sum(variants) => Self::Sum(
                variants
                    .into_iter()
                    .map(|(tag, child)| (tag, Self::from(child)))
                    .collect(),
            ),
            EquivalenceDomain::Set(element) => Self::Set(Box::new(Self::from(*element))),
            EquivalenceDomain::Bag(element) => Self::Bag(Box::new(Self::from(*element))),
            EquivalenceDomain::Seq(element) => Self::Seq(Box::new(Self::from(*element))),
            EquivalenceDomain::Map { key, value } => Self::Map {
                key: Box::new(Self::from(*key)),
                value: Box::new(Self::from(*value)),
            },
            EquivalenceDomain::Mu(body) => Self::Mu(Box::new(Self::from(*body))),
            EquivalenceDomain::Var(distance) => Self::Var(distance),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct OrderingImplementation {
    pub(super) contract: OrderingModule,
    pub(super) implementation_revision: u64,
}

impl OrderingModule {
    #[must_use]
    pub(super) fn implementation_digest(self, implementation_revision: u64) -> ModuleDigest {
        OrderingImplementation {
            contract: self,
            implementation_revision,
        }
        .digest()
    }

    #[must_use]
    pub fn domain(self) -> OrderingDomain {
        match self {
            Self::UnitExact => OrderingDomain::Unit,
            Self::BoolAscending => OrderingDomain::Bool,
            Self::I64Ascending => OrderingDomain::I64,
            Self::F64Total => OrderingDomain::F64,
            Self::TextBinary
            | Self::TextAsciiCaseInsensitive
            | Self::TextAsciiCaseInsensitiveThenBinary => OrderingDomain::Text,
            Self::LiveEntityIdAscending(entity_type) => OrderingDomain::LiveEntityRef(entity_type),
            Self::HistoricalEntityIdAscending(entity_type) => {
                OrderingDomain::HistoricalEntityId(entity_type)
            }
        }
    }

    #[must_use]
    pub fn digest(self) -> ModuleDigest {
        match self {
            Self::UnitExact => ModuleDigest([36; 32]),
            Self::BoolAscending => ModuleDigest([37; 32]),
            Self::I64Ascending => ModuleDigest([31; 32]),
            Self::F64Total => ModuleDigest([35; 32]),
            Self::TextBinary => ModuleDigest([32; 32]),
            Self::TextAsciiCaseInsensitiveThenBinary => ModuleDigest([33; 32]),
            Self::TextAsciiCaseInsensitive => ModuleDigest([34; 32]),
            Self::LiveEntityIdAscending(entity_type) => typed_entity_digest(38, entity_type),
            Self::HistoricalEntityIdAscending(entity_type) => typed_entity_digest(39, entity_type),
        }
    }

    pub(super) fn compare(
        self,
        left: &Value,
        right: &Value,
        ordering: SemanticId,
    ) -> Result<CmpOrdering, SemanticError> {
        match (self, left, right) {
            (Self::UnitExact, Value::Unit, Value::Unit) => Ok(CmpOrdering::Equal),
            (Self::BoolAscending, Value::Bool(left), Value::Bool(right)) => Ok(left.cmp(right)),
            (Self::I64Ascending, Value::I64(left), Value::I64(right)) => Ok(left.cmp(right)),
            (Self::F64Total, Value::F64Bits(left), Value::F64Bits(right)) => {
                Ok(f64::from_bits(*left).total_cmp(&f64::from_bits(*right)))
            }
            (
                Self::TextBinary
                | Self::TextAsciiCaseInsensitive
                | Self::TextAsciiCaseInsensitiveThenBinary,
                Value::Text(left),
                Value::Text(right),
            ) => Ok(compare_text_ordering1288(self, left, right, |_| {
                Ok::<(), std::convert::Infallible>(())
            })
            .unwrap()
            .unwrap()),
            (
                Self::LiveEntityIdAscending(expected),
                Value::LiveEntityRef {
                    entity_type: left_type,
                    id: left,
                },
                Value::LiveEntityRef {
                    entity_type: right_type,
                    id: right,
                },
            ) if left_type == &expected && right_type == &expected => Ok(left.cmp(right)),
            (
                Self::HistoricalEntityIdAscending(expected),
                Value::HistoricalEntityId {
                    entity_type: left_type,
                    id: left,
                },
                Value::HistoricalEntityId {
                    entity_type: right_type,
                    id: right,
                },
            ) if left_type == &expected && right_type == &expected => Ok(left.cmp(right)),
            _ => Err(SemanticError::TypeMismatch(ordering)),
        }
    }
}

impl OrderingImplementation {
    #[must_use]
    pub(super) fn digest(self) -> ModuleDigest {
        let mut digest = self.contract.digest().0;
        let revision = self.implementation_revision.to_le_bytes();
        for (index, byte) in revision.into_iter().enumerate() {
            digest[24 + index] ^= byte;
        }
        ModuleDigest(digest)
    }
}

fn structural_ordering_children(definition: &StructuralOrderingDef) -> Vec<SemanticId> {
    match definition {
        StructuralOrderingDef::Mu { body } => vec![*body],
        StructuralOrderingDef::Var { .. } => Vec::new(),
        StructuralOrderingDef::Product { fields }
        | StructuralOrderingDef::Sum { variants: fields } => {
            fields.iter().map(|(_, child)| *child).collect()
        }
        StructuralOrderingDef::Option { inner, .. } => vec![*inner],
        StructuralOrderingDef::Set { element }
        | StructuralOrderingDef::Bag { element }
        | StructuralOrderingDef::Seq { element } => vec![*element],
        StructuralOrderingDef::Map { key, value } => vec![*key, *value],
    }
}

impl SemanticRegistry {
    pub(super) fn validate_structural_ordering_graph(
        &self,
        context: &SemanticContext,
    ) -> Result<(), SemanticError> {
        let definitions: BTreeMap<_, _> = context.schema.structural_orderings().collect();
        let mut referenced = BTreeSet::new();
        for definition in definitions.values() {
            referenced.extend(structural_ordering_children(definition));
        }
        let roots: Vec<_> = definitions
            .keys()
            .copied()
            .filter(|id| !referenced.contains(id))
            .collect();
        let mut reachable = BTreeSet::new();
        let mut pending = roots.clone();
        while let Some(id) = pending.pop() {
            if !reachable.insert(id) {
                continue;
            }
            if let Some(definition) = definitions.get(&id) {
                match definition {
                    StructuralOrderingDef::Var { binder } => pending.push(*binder),
                    _ => pending.extend(structural_ordering_children(definition)),
                }
            }
        }
        if let Some(unrooted) = definitions.keys().find(|id| !reachable.contains(id)) {
            return Err(SemanticError::CyclicStructuralOrdering(*unrooted));
        }
        for root in roots {
            self.ordering_domain(context, root)?;
        }
        Ok(())
    }

    pub fn compile_ordering(
        &self,
        context: &SemanticContext,
        ordering: SemanticId,
    ) -> Result<CompiledOrdering, SemanticError> {
        let domain = self.ordering_domain(context, ordering)?;
        let mut nodes = Vec::new();
        let mut stack = BTreeSet::new();
        let mut binders = Vec::new();
        let root = self.compile_ordering_node(
            ordering,
            &mut OrderingCompileState {
                context,
                nodes: &mut nodes,
                stack: &mut stack,
                binders: &mut binders,
            },
            0,
        )?;
        Ok(CompiledOrdering {
            ordering,
            domain,
            root,
            nodes,
        })
    }

    fn compile_ordering_node(
        &self,
        ordering: SemanticId,
        state: &mut OrderingCompileState<'_>,
        constructor_depth: usize,
    ) -> Result<usize, SemanticError> {
        let Some(definition) = state.context.schema.structural_ordering(ordering) else {
            let resolved = self.resolve_primitive_ordering(state.context, ordering)?;
            let index = state.nodes.len();
            state.nodes.push(CompiledOrderingNode {
                ordering,
                kind: CompiledOrderingKind::Primitive(resolved),
            });
            return Ok(index);
        };
        if let StructuralOrderingDef::Var { binder } = definition {
            let Some((_, binder_node, binder_depth)) = state
                .binders
                .iter()
                .rev()
                .find(|(candidate, _, _)| candidate == binder)
            else {
                return Err(SemanticError::FreeStructuralRecursion(*binder));
            };
            if constructor_depth <= *binder_depth {
                return Err(SemanticError::UnguardedStructuralRecursion(*binder));
            }
            let index = state.nodes.len();
            state.nodes.push(CompiledOrderingNode {
                ordering,
                kind: CompiledOrderingKind::Var {
                    binder: *binder_node,
                },
            });
            return Ok(index);
        }
        if !state.stack.insert(ordering) {
            return Err(SemanticError::CyclicStructuralOrdering(ordering));
        }
        let index = state.nodes.len();
        state.nodes.push(CompiledOrderingNode {
            ordering,
            kind: CompiledOrderingKind::Mu { body: usize::MAX },
        });
        let kind = match definition {
            StructuralOrderingDef::Mu { body } => {
                state.binders.push((ordering, index, constructor_depth));
                let body = self.compile_ordering_node(*body, state, constructor_depth)?;
                state.binders.pop();
                CompiledOrderingKind::Mu { body }
            }
            StructuralOrderingDef::Var { .. } => unreachable!(),
            StructuralOrderingDef::Product { fields } => {
                let mut compiled = Vec::with_capacity(fields.len());
                for (field, child) in fields {
                    compiled.push((
                        *field,
                        self.compile_ordering_node(*child, state, constructor_depth + 1)?,
                    ));
                }
                CompiledOrderingKind::Product(compiled)
            }
            StructuralOrderingDef::Option { inner, none_first } => CompiledOrderingKind::Option {
                inner: self.compile_ordering_node(*inner, state, constructor_depth + 1)?,
                none_first: *none_first,
            },
            StructuralOrderingDef::Sum { variants } => {
                let mut compiled = BTreeMap::new();
                for (rank, (tag, child)) in variants.iter().enumerate() {
                    let rank =
                        u32::try_from(rank).map_err(|_| SemanticError::TypeMismatch(ordering))?;
                    let child = self.compile_ordering_node(*child, state, constructor_depth + 1)?;
                    if compiled.insert(*tag, (rank, child)).is_some() {
                        return Err(SemanticError::TypeMismatch(*tag));
                    }
                }
                CompiledOrderingKind::Sum(compiled)
            }
            StructuralOrderingDef::Set { element } => CompiledOrderingKind::Set {
                element: self.compile_ordering_node(*element, state, constructor_depth + 1)?,
            },
            StructuralOrderingDef::Bag { element } => CompiledOrderingKind::Bag {
                element: self.compile_ordering_node(*element, state, constructor_depth + 1)?,
            },
            StructuralOrderingDef::Seq { element } => CompiledOrderingKind::Seq {
                element: self.compile_ordering_node(*element, state, constructor_depth + 1)?,
            },
            StructuralOrderingDef::Map { key, value } => CompiledOrderingKind::Map {
                key: self.compile_ordering_node(*key, state, constructor_depth + 1)?,
                value: self.compile_ordering_node(*value, state, constructor_depth + 1)?,
            },
        };
        state.nodes[index].kind = kind;
        state.stack.remove(&ordering);
        Ok(index)
    }

    pub fn compare(
        &self,
        context: &SemanticContext,
        ordering: SemanticId,
        left: &Value,
        right: &Value,
    ) -> Result<CmpOrdering, SemanticError> {
        if context.schema.structural_ordering(ordering).is_some() {
            return Ok(self
                .canonical_order_key(context, ordering, left)?
                .cmp(&self.canonical_order_key(context, ordering, right)?));
        }
        let digest = context
            .environment
            .module(ordering)
            .ok_or(SemanticError::WrongModuleKind(ordering))?;
        let implementation = self
            .ordering_implementation(digest)
            .ok_or(SemanticError::WrongModuleKind(ordering))?;
        implementation.contract.compare(left, right, ordering)
    }

    pub fn ordering_domain(
        &self,
        context: &SemanticContext,
        ordering: SemanticId,
    ) -> Result<OrderingDomain, SemanticError> {
        if context.schema.structural_ordering(ordering).is_some() {
            return self.ordering_domain_inner(
                context,
                ordering,
                &mut BTreeSet::new(),
                &mut Vec::new(),
                0,
            );
        }
        let digest = context
            .environment
            .module(ordering)
            .ok_or(SemanticError::WrongModuleKind(ordering))?;
        let implementation = self
            .ordering_implementation(digest)
            .ok_or(SemanticError::WrongModuleKind(ordering))?;
        Ok(implementation.contract.domain())
    }

    pub fn ordering_congruent_with_equivalence(
        &self,
        context: &SemanticContext,
        ordering: SemanticId,
        equivalence: SemanticId,
    ) -> Result<bool, SemanticError> {
        if context.schema.structural_ordering(ordering).is_some() {
            return self.structural_ordering_congruent_with_equivalence(
                context,
                ordering,
                equivalence,
                &mut BTreeSet::new(),
            );
        }
        let ordering = self.ordering_contract(context, ordering)?;
        let equivalence = self.equivalence_contract(context, equivalence)?;
        Ok(
            self.ordering_compatibility_installed(&OrderingCompatibilitySpec {
                ordering,
                equivalence,
            }),
        )
    }

    pub fn canonical_order_key(
        &self,
        context: &SemanticContext,
        ordering: SemanticId,
        value: &Value,
    ) -> Result<CanonicalOrderClassKey, SemanticError> {
        self.canonical_order_key_inner1293::<false>(
            context,
            ordering,
            value,
            &mut CanonicalEquivalenceTraversal1150::default(),
            &crate::canonical_key::CanonicalPayloadAuthority1304::ordinary(),
        )
    }

    /// Same constructor and canonical representation, with a source-shaped
    /// dispatch and finite-measure comparator envelope before each visit.
    pub fn canonical_order_key_typed1293(
        &self,
        context: &SemanticContext,
        ordering: SemanticId,
        value: &Value,
        limit: usize,
    ) -> Result<(CanonicalOrderKey, CanonicalEquivalenceTraversal1150), SemanticError> {
        self.canonical_order_key_typed_authority1305(
            context,
            ordering,
            value,
            limit,
            &crate::canonical_key::CanonicalPayloadAuthority1304::ordinary(),
        )
    }
    pub fn canonical_order_key_typed_observed1305(
        &self,
        context: &SemanticContext,
        ordering: SemanticId,
        value: &Value,
        limit: usize,
        observer: std::sync::Arc<dyn cfmd_allocator::PayloadLifetimeObserver1301>,
        mut admit: impl FnMut(usize, usize) -> Result<(), SemanticError>,
    ) -> Result<(CanonicalOrderKey, CanonicalEquivalenceTraversal1150), SemanticError> {
        let payload =
            crate::canonical_key::CanonicalPayloadAuthority1304::observed(observer, &mut admit);
        self.canonical_order_key_typed_authority1305(context, ordering, value, limit, &payload)
    }
    pub fn canonical_order_key_cold_metered1429(
        &self,
        context: &SemanticContext,
        ordering: SemanticId,
        value: &Value,
        limit: usize,
        atoms: usize,
        bytes: usize,
        mut admit: impl FnMut(usize, usize) -> Result<(), SemanticError>,
    ) -> Result<(CanonicalOrderKey, CanonicalEquivalenceTraversal1150), SemanticError> {
        let payload = crate::canonical_key::CanonicalPayloadAuthority1304::measured(&mut admit);
        let mut work = CanonicalEquivalenceTraversal1150::bounded_typed1293(limit, atoms, bytes);
        let key = self
            .canonical_order_key_inner1293::<true>(context, ordering, value, &mut work, &payload)?;
        Ok((key, work))
    }

    fn canonical_order_key_typed_authority1305(
        &self,
        context: &SemanticContext,
        ordering: SemanticId,
        value: &Value,
        limit: usize,
        payload: &crate::canonical_key::CanonicalPayloadAuthority1304<'_>,
    ) -> Result<(CanonicalOrderKey, CanonicalEquivalenceTraversal1150), SemanticError> {
        let shape = crate::semantic_value_work_estimate(value);
        let budget = || SemanticError::CanonicalWorkBudgetExceeded1261;
        let atoms = shape
            .value_nodes
            .checked_mul(3)
            .and_then(|n| n.checked_mul(limit))
            .ok_or_else(budget)?;
        let bytes = shape
            .payload_bytes
            .checked_mul(4)
            .and_then(|n| n.checked_mul(limit))
            .ok_or_else(budget)?;
        let mut work = CanonicalEquivalenceTraversal1150::bounded_typed1293(limit, atoms, bytes);
        let key = self
            .canonical_order_key_inner1293::<true>(context, ordering, value, &mut work, payload)?;
        Ok((key, work))
    }

    fn canonical_order_key_inner1293<const METERED: bool>(
        &self,
        context: &SemanticContext,
        ordering: SemanticId,
        value: &Value,
        work: &mut CanonicalEquivalenceTraversal1150,
        payload: &crate::canonical_key::CanonicalPayloadAuthority1304<'_>,
    ) -> Result<CanonicalOrderClassKey, SemanticError> {
        if METERED {
            work.visit1261(CanonicalVisit1261::Key)?;
        }
        let Some(definition) = context.schema.structural_ordering(ordering) else {
            let primitive = self.resolve_primitive_ordering(context, ordering)?;
            if let Value::Text(text) = value {
                match primitive.contract() {
                    OrderingModule::TextAsciiCaseInsensitive => {
                        return Ok(CanonicalOrderKey::TextAsciiCaseInsensitive(
                            payload.folded(text)?,
                        ));
                    }
                    OrderingModule::TextAsciiCaseInsensitiveThenBinary => {
                        return Ok(CanonicalOrderKey::TextAsciiCaseInsensitiveThenBinary(
                            payload.folded(text)?,
                            text.clone(),
                        ));
                    }
                    _ => (),
                }
            }
            return primitive.canonical_key(value);
        };
        self.canonical_structural_order_key::<METERED>(
            context, ordering, definition, value, work, payload,
        )
    }

    fn canonical_structural_order_key<const METERED: bool>(
        &self,
        context: &SemanticContext,
        ordering: SemanticId,
        definition: &StructuralOrderingDef,
        value: &Value,
        work: &mut CanonicalEquivalenceTraversal1150,
        payload: &crate::canonical_key::CanonicalPayloadAuthority1304<'_>,
    ) -> Result<CanonicalOrderClassKey, SemanticError> {
        match (definition, value) {
            (StructuralOrderingDef::Mu { body }, _) => {
                self.canonical_order_key_inner1293::<METERED>(context, *body, value, work, payload)
            }
            (StructuralOrderingDef::Var { binder }, _) => self
                .canonical_order_key_inner1293::<METERED>(context, *binder, value, work, payload),
            (StructuralOrderingDef::Product { fields }, Value::Product(values)) => {
                if values.len() != fields.len() {
                    return Err(SemanticError::TypeMismatch(ordering));
                }
                payload
                    .vector(
                        fields.len(),
                        fields.iter().map(|(field, child)| {
                            let value = values
                                .get(field)
                                .ok_or(SemanticError::TypeMismatch(ordering))?;
                            self.canonical_order_key_inner1293::<METERED>(
                                context, *child, value, work, payload,
                            )
                        }),
                    )
                    .map(CanonicalOrderKey::Product)
            }
            (StructuralOrderingDef::Option { inner, none_first }, Value::Option(value)) => {
                match value.as_deref() {
                    None => Ok(CanonicalOrderKey::Option {
                        rank: u8::from(!*none_first),
                        value: None,
                    }),
                    Some(value) => Ok(CanonicalOrderKey::Option {
                        rank: u8::from(*none_first),
                        value: Some(payload.boxed(
                            self.canonical_order_key_inner1293::<METERED>(
                                context, *inner, value, work, payload,
                            )?,
                        )?),
                    }),
                }
            }
            (StructuralOrderingDef::Sum { variants }, Value::Variant { tag, value }) => {
                let (rank, (_, child)) = variants
                    .iter()
                    .enumerate()
                    .find(|(_, (candidate, _))| candidate == tag)
                    .ok_or(SemanticError::TypeMismatch(ordering))?;
                let rank =
                    u32::try_from(rank).map_err(|_| SemanticError::TypeMismatch(ordering))?;
                Ok(CanonicalOrderKey::Variant {
                    rank,
                    value: payload.boxed(self.canonical_order_key_inner1293::<METERED>(
                        context, *child, value, work, payload,
                    )?)?,
                })
            }
            (StructuralOrderingDef::Seq { element }, Value::Seq(values)) => payload
                .vector(
                    values.len(),
                    values.iter().map(|value| {
                        self.canonical_order_key_inner1293::<METERED>(
                            context, *element, value, work, payload,
                        )
                    }),
                )
                .map(CanonicalOrderKey::Seq),
            (StructuralOrderingDef::Set { element }, Value::Set { elements, .. }) => {
                let key = |work: &mut CanonicalEquivalenceTraversal1150, value: &Value| {
                    self.canonical_order_key_inner1293::<METERED>(
                        context, *element, value, work, payload,
                    )
                };
                if METERED {
                    crate::canonical_key::checked_finite_measure_emit1304(
                        elements.iter(),
                        work,
                        key,
                        CanonicalEquivalenceTraversal1150::compare1261,
                        |size, iter| payload.vector(size, iter),
                    )
                } else {
                    crate::canonical_key::try_finite_measure_from_atoms(
                        elements.iter().map(|value| key(work, value)),
                    )
                }
                .map(CanonicalOrderKey::Set)
            }
            (StructuralOrderingDef::Bag { element }, Value::Bag { entries, .. }) => {
                let key = |work: &mut CanonicalEquivalenceTraversal1150,
                           (value, count): &(Value, u64)| {
                    Ok(CanonicalOrderBagAtom {
                        value: self.canonical_order_key_inner1293::<METERED>(
                            context, *element, value, work, payload,
                        )?,
                        stored_count: *count,
                    })
                };
                if METERED {
                    crate::canonical_key::checked_finite_measure_emit1304(
                        entries.iter(),
                        work,
                        key,
                        CanonicalEquivalenceTraversal1150::compare1261,
                        |size, iter| payload.vector(size, iter),
                    )
                } else {
                    crate::canonical_key::try_finite_measure_from_atoms(
                        entries.iter().map(|entry| key(work, entry)),
                    )
                }
                .map(CanonicalOrderKey::Bag)
            }
            (StructuralOrderingDef::Map { key, value }, Value::Map { entries, .. }) => {
                let key = |work: &mut CanonicalEquivalenceTraversal1150,
                           (k, v): &(Value, Value)| {
                    Ok(CanonicalOrderMapAtom {
                        key: self.canonical_order_key_inner1293::<METERED>(
                            context, *key, k, work, payload,
                        )?,
                        value: self.canonical_order_key_inner1293::<METERED>(
                            context, *value, v, work, payload,
                        )?,
                    })
                };
                if METERED {
                    crate::canonical_key::checked_finite_measure_emit1304(
                        entries.iter(),
                        work,
                        key,
                        CanonicalEquivalenceTraversal1150::compare1261,
                        |size, iter| payload.vector(size, iter),
                    )
                } else {
                    crate::canonical_key::try_finite_measure_from_atoms(
                        entries.iter().map(|entry| key(work, entry)),
                    )
                }
                .map(CanonicalOrderKey::Map)
            }
            _ => Err(SemanticError::TypeMismatch(ordering)),
        }
    }

    fn ordering_domain_inner(
        &self,
        context: &SemanticContext,
        ordering: SemanticId,
        stack: &mut BTreeSet<SemanticId>,
        binders: &mut Vec<(SemanticId, usize)>,
        constructor_depth: usize,
    ) -> Result<OrderingDomain, SemanticError> {
        if let Some(definition) = context.schema.structural_ordering(ordering) {
            return self.structural_ordering_domain(
                context,
                ordering,
                definition,
                stack,
                binders,
                constructor_depth,
            );
        }
        self.primitive_ordering_domain(context, ordering)
    }

    fn primitive_ordering_domain(
        &self,
        context: &SemanticContext,
        ordering: SemanticId,
    ) -> Result<OrderingDomain, SemanticError> {
        let digest = context
            .environment
            .module(ordering)
            .ok_or(SemanticError::WrongModuleKind(ordering))?;
        match self.ordering_implementation(digest) {
            Some(implementation) => Ok(implementation.contract.domain()),
            None if self.module_available(digest) => Err(SemanticError::WrongModuleKind(ordering)),
            None => Err(SemanticError::ModuleUnavailable(digest)),
        }
    }

    fn structural_ordering_domain(
        &self,
        context: &SemanticContext,
        ordering: SemanticId,
        definition: &StructuralOrderingDef,
        stack: &mut BTreeSet<SemanticId>,
        binders: &mut Vec<(SemanticId, usize)>,
        constructor_depth: usize,
    ) -> Result<OrderingDomain, SemanticError> {
        if let StructuralOrderingDef::Var { binder } = definition {
            let Some((distance, (_, binder_depth))) = binders
                .iter()
                .rev()
                .enumerate()
                .find(|(_, (candidate, _))| candidate == binder)
            else {
                return Err(SemanticError::FreeStructuralRecursion(*binder));
            };
            if constructor_depth <= *binder_depth {
                return Err(SemanticError::UnguardedStructuralRecursion(*binder));
            }
            return Ok(OrderingDomain::Var(distance));
        }
        if !stack.insert(ordering) {
            return Err(SemanticError::CyclicStructuralOrdering(ordering));
        }
        let child_depth = constructor_depth + 1;
        let result = match definition {
            StructuralOrderingDef::Mu { body } => {
                binders.push((ordering, constructor_depth));
                let body =
                    self.ordering_domain_inner(context, *body, stack, binders, constructor_depth)?;
                binders.pop();
                Ok(OrderingDomain::Mu(Box::new(body)))
            }
            StructuralOrderingDef::Var { .. } => unreachable!(),
            StructuralOrderingDef::Product { fields } => self
                .ordering_domain_named_children(context, fields, stack, binders, child_depth)
                .map(OrderingDomain::Product),
            StructuralOrderingDef::Option { inner, .. } => self
                .ordering_domain_inner(context, *inner, stack, binders, child_depth)
                .map(Box::new)
                .map(OrderingDomain::Option),
            StructuralOrderingDef::Sum { variants } => self
                .ordering_domain_named_children(context, variants, stack, binders, child_depth)
                .map(OrderingDomain::Sum),
            StructuralOrderingDef::Set { element } => self
                .ordering_domain_inner(context, *element, stack, binders, child_depth)
                .map(Box::new)
                .map(OrderingDomain::Set),
            StructuralOrderingDef::Bag { element } => self
                .ordering_domain_inner(context, *element, stack, binders, child_depth)
                .map(Box::new)
                .map(OrderingDomain::Bag),
            StructuralOrderingDef::Seq { element } => self
                .ordering_domain_inner(context, *element, stack, binders, child_depth)
                .map(Box::new)
                .map(OrderingDomain::Seq),
            StructuralOrderingDef::Map { key, value } => Ok(OrderingDomain::Map {
                key: Box::new(self.ordering_domain_inner(
                    context,
                    *key,
                    stack,
                    binders,
                    child_depth,
                )?),
                value: Box::new(self.ordering_domain_inner(
                    context,
                    *value,
                    stack,
                    binders,
                    child_depth,
                )?),
            }),
        };
        stack.remove(&ordering);
        result
    }

    fn ordering_domain_named_children(
        &self,
        context: &SemanticContext,
        children: &[(SemanticId, SemanticId)],
        stack: &mut BTreeSet<SemanticId>,
        binders: &mut Vec<(SemanticId, usize)>,
        child_depth: usize,
    ) -> Result<BTreeMap<SemanticId, OrderingDomain>, SemanticError> {
        let mut result = BTreeMap::new();
        for (name, child) in children {
            if result.contains_key(name) {
                return Err(SemanticError::TypeMismatch(*name));
            }
            result.insert(
                *name,
                self.ordering_domain_inner(context, *child, stack, binders, child_depth)?,
            );
        }
        Ok(result)
    }

    fn structural_ordering_congruent_with_equivalence(
        &self,
        context: &SemanticContext,
        ordering: SemanticId,
        equivalence: SemanticId,
        visited: &mut BTreeSet<(SemanticId, SemanticId)>,
    ) -> Result<bool, SemanticError> {
        if !visited.insert((ordering, equivalence)) {
            return Ok(true);
        }
        let Some(ordering_def) = context.schema.structural_ordering(ordering) else {
            if context.schema.structural_equivalence(equivalence).is_some() {
                return Ok(false);
            }
            let ordering = self.ordering_contract(context, ordering)?;
            let equivalence = self.equivalence_contract(context, equivalence)?;
            return Ok(
                self.ordering_compatibility_installed(&OrderingCompatibilitySpec {
                    ordering,
                    equivalence,
                }),
            );
        };
        let Some(equivalence_def) = context.schema.structural_equivalence(equivalence) else {
            return Ok(false);
        };
        self.structural_ordering_defs_congruent(context, ordering_def, equivalence_def, visited)
    }

    fn structural_ordering_defs_congruent(
        &self,
        context: &SemanticContext,
        ordering_def: &StructuralOrderingDef,
        equivalence_def: &StructuralEquivalenceDef,
        visited: &mut BTreeSet<(SemanticId, SemanticId)>,
    ) -> Result<bool, SemanticError> {
        match (ordering_def, equivalence_def) {
            (
                StructuralOrderingDef::Mu { body: order_body },
                StructuralEquivalenceDef::Mu { body: eq_body },
            )
            | (
                StructuralOrderingDef::Var { binder: order_body },
                StructuralEquivalenceDef::Var { binder: eq_body },
            ) => self.structural_ordering_congruent_with_equivalence(
                context,
                *order_body,
                *eq_body,
                visited,
            ),
            (
                StructuralOrderingDef::Product { fields },
                StructuralEquivalenceDef::Product { fields: eq_fields },
            ) => self.ordered_children_congruent(context, fields, eq_fields, visited),
            (
                StructuralOrderingDef::Option { inner, .. },
                StructuralEquivalenceDef::Option { inner: eq_inner },
            ) => self.structural_ordering_congruent_with_equivalence(
                context, *inner, *eq_inner, visited,
            ),
            (
                StructuralOrderingDef::Sum { variants },
                StructuralEquivalenceDef::Sum {
                    variants: eq_variants,
                },
            ) => self.ordered_children_congruent(context, variants, eq_variants, visited),
            (
                StructuralOrderingDef::Set { element },
                StructuralEquivalenceDef::Set {
                    element: eq_element,
                },
            )
            | (
                StructuralOrderingDef::Bag { element },
                StructuralEquivalenceDef::Bag {
                    element: eq_element,
                },
            )
            | (
                StructuralOrderingDef::Seq { element },
                StructuralEquivalenceDef::Seq {
                    element: eq_element,
                },
            ) => self.structural_ordering_congruent_with_equivalence(
                context,
                *element,
                *eq_element,
                visited,
            ),
            (
                StructuralOrderingDef::Map { key, value },
                StructuralEquivalenceDef::Map {
                    key: eq_key,
                    value: eq_value,
                },
            ) => Ok(self
                .structural_ordering_congruent_with_equivalence(context, *key, *eq_key, visited)?
                && self.structural_ordering_congruent_with_equivalence(
                    context, *value, *eq_value, visited,
                )?),
            _ => Ok(false),
        }
    }

    fn ordered_children_congruent(
        &self,
        context: &SemanticContext,
        ordered_children: &[(SemanticId, SemanticId)],
        equivalence_children: &BTreeMap<SemanticId, SemanticId>,
        visited: &mut BTreeSet<(SemanticId, SemanticId)>,
    ) -> Result<bool, SemanticError> {
        if ordered_children.len() != equivalence_children.len() {
            return Ok(false);
        }
        let mut seen = BTreeSet::new();
        for (name, child_ordering) in ordered_children {
            if !seen.insert(*name) {
                return Ok(false);
            }
            let Some(child_equivalence) = equivalence_children.get(name) else {
                return Ok(false);
            };
            if !self.structural_ordering_congruent_with_equivalence(
                context,
                *child_ordering,
                *child_equivalence,
                visited,
            )? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn ordering_contract(
        &self,
        context: &SemanticContext,
        ordering: SemanticId,
    ) -> Result<OrderingModule, SemanticError> {
        let digest = context
            .environment
            .module(ordering)
            .ok_or(SemanticError::WrongModuleKind(ordering))?;
        match self.ordering_implementation(digest) {
            Some(implementation) => Ok(implementation.contract),
            None if self.module_available(digest) => Err(SemanticError::WrongModuleKind(ordering)),
            None => Err(SemanticError::ModuleUnavailable(digest)),
        }
    }

    pub fn resolve_primitive_ordering(
        &self,
        context: &SemanticContext,
        ordering: SemanticId,
    ) -> Result<ResolvedPrimitiveOrdering, SemanticError> {
        let digest = context
            .environment
            .module(ordering)
            .ok_or(SemanticError::WrongModuleKind(ordering))?;
        let implementation = match self.ordering_implementation(digest) {
            Some(implementation) => implementation,
            None if self.module_available(digest) => {
                return Err(SemanticError::WrongModuleKind(ordering));
            }
            None => return Err(SemanticError::ModuleUnavailable(digest)),
        };
        Ok(ResolvedPrimitiveOrdering::new(
            ordering,
            digest,
            implementation.contract,
        ))
    }
}
