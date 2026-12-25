pub use cfmd_allocator::{PayloadBox, PayloadText, PayloadVec};
use std::collections::{BTreeMap, BTreeSet};

use kernel_persistent::PersistentOrdSet;
use kernel_types::{EntityId, SemanticId};

pub trait EntitySetView {
    fn contains_entity(&self, entity: &EntityId) -> bool;
}

impl EntitySetView for BTreeSet<EntityId> {
    fn contains_entity(&self, entity: &EntityId) -> bool {
        self.contains(entity)
    }
}

impl EntitySetView for PersistentOrdSet<EntityId> {
    fn contains_entity(&self, entity: &EntityId) -> bool {
        self.contains(entity)
    }
}

/// Resources consumed by the ordinary raw Value comparator. A Text charge
/// reserves a conservative byte read bound before the exact string compare,
/// not a heap allocation or an instruction count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RawValueCompare1262 {
    Pair,
    TextBytes(usize),
}
pub fn try_raw_text_equal1262<E>(
    left: &PayloadText,
    right: &PayloadText,
    charge: &mut impl FnMut(RawValueCompare1262) -> Result<(), E>,
) -> Result<bool, E> {
    let (a, b) = (left.as_str(), right.as_str());
    if a.len() != b.len() {
        return Ok(false);
    }
    if std::ptr::eq(a, b) {
        return Ok(true);
    }
    charge(RawValueCompare1262::TextBytes(a.len().saturating_mul(2)))?;
    Ok(a == b)
}

#[derive(Debug, Clone, Hash)]
pub enum Value {
    Unit,
    Bool(bool),
    I64(i64),
    F64Bits(u64),
    Text(PayloadText),
    LiveEntityRef {
        entity_type: SemanticId,
        id: EntityId,
    },
    HistoricalEntityId {
        entity_type: SemanticId,
        id: EntityId,
    },
    Product(ValueProduct),
    Option(Option<PayloadBox<Self>>),
    Variant {
        tag: SemanticId,
        value: PayloadBox<Self>,
    },
    Seq(PayloadVec<Self>),
    Set {
        equivalence: SemanticId,
        elements: PayloadVec<Self>,
    },
    Bag {
        equivalence: SemanticId,
        entries: PayloadVec<(Self, u64)>,
    },
    Map {
        key_equivalence: SemanticId,
        entries: PayloadVec<(Self, Self)>,
    },
}

impl PartialEq for Value {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.try_raw_equal1262(other, &mut |_| Ok::<(), std::convert::Infallible>(()))
            .unwrap_or_else(|impossible| match impossible {})
    }
}
impl Eq for Value {}

impl Value {
    /// The same raw equality used by PartialEq, with fallible admission at
    /// each recursively visited pair and before the string comparison.
    pub fn try_raw_equal1262<E>(
        &self,
        other: &Self,
        charge: &mut impl FnMut(RawValueCompare1262) -> Result<(), E>,
    ) -> Result<bool, E> {
        if std::ptr::eq(self, other) {
            return Ok(true);
        }
        charge(RawValueCompare1262::Pair)?;
        fn paired<E>(
            left: &PayloadVec<Value>,
            right: &PayloadVec<Value>,
            charge: &mut impl FnMut(RawValueCompare1262) -> Result<(), E>,
        ) -> Result<bool, E> {
            if left.ptr_eq(right) {
                return Ok(true);
            }
            if left.len() != right.len() {
                return Ok(false);
            }
            for (a, b) in left.iter().zip(right.iter()) {
                if !a.try_raw_equal1262(b, charge)? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        Ok(match (self, other) {
            (Self::Unit, Self::Unit) => true,
            (Self::Bool(a), Self::Bool(b)) => a == b,
            (Self::I64(a), Self::I64(b)) => a == b,
            (Self::F64Bits(a), Self::F64Bits(b)) => a == b,
            (Self::Text(a), Self::Text(b)) => try_raw_text_equal1262(a, b, charge)?,
            (
                Self::LiveEntityRef {
                    entity_type: a,
                    id: i,
                },
                Self::LiveEntityRef {
                    entity_type: b,
                    id: j,
                },
            )
            | (
                Self::HistoricalEntityId {
                    entity_type: a,
                    id: i,
                },
                Self::HistoricalEntityId {
                    entity_type: b,
                    id: j,
                },
            ) => a == b && i == j,
            (Self::Product(a), Self::Product(b)) => {
                if a.0.ptr_eq(&b.0) {
                    true
                } else if a.len() != b.len() {
                    false
                } else {
                    for ((af, av), (bf, bv)) in a.iter().zip(b.iter()) {
                        if af != bf || !av.try_raw_equal1262(bv, charge)? {
                            return Ok(false);
                        }
                    }
                    true
                }
            }
            (Self::Option(None), Self::Option(None)) => true,
            (Self::Option(Some(a)), Self::Option(Some(b))) => {
                a.ptr_eq(b) || a.try_raw_equal1262(b, charge)?
            }
            (Self::Variant { tag: a, value: av }, Self::Variant { tag: b, value: bv }) => {
                a == b && (av.ptr_eq(bv) || av.try_raw_equal1262(bv, charge)?)
            }
            (Self::Seq(a), Self::Seq(b)) => paired(a, b, charge)?,
            (
                Self::Set {
                    equivalence: a,
                    elements: av,
                },
                Self::Set {
                    equivalence: b,
                    elements: bv,
                },
            ) => a == b && paired(av, bv, charge)?,
            (
                Self::Bag {
                    equivalence: a,
                    entries: av,
                },
                Self::Bag {
                    equivalence: b,
                    entries: bv,
                },
            ) => {
                if a != b || av.len() != bv.len() {
                    false
                } else if av.ptr_eq(bv) {
                    true
                } else {
                    for ((x, n), (y, m)) in av.iter().zip(bv.iter()) {
                        if n != m || !x.try_raw_equal1262(y, charge)? {
                            return Ok(false);
                        }
                    }
                    true
                }
            }
            (
                Self::Map {
                    key_equivalence: a,
                    entries: av,
                },
                Self::Map {
                    key_equivalence: b,
                    entries: bv,
                },
            ) => {
                if a != b || av.len() != bv.len() {
                    false
                } else if av.ptr_eq(bv) {
                    true
                } else {
                    for ((k, v), (l, u)) in av.iter().zip(bv.iter()) {
                        if !k.try_raw_equal1262(l, charge)? || !v.try_raw_equal1262(u, charge)? {
                            return Ok(false);
                        }
                    }
                    true
                }
            }
            _ => false,
        })
    }

    /// Visits the *typed* identity of every historical/live reference in the
    /// value tree. A numeric EntityId is not globally unique across entity
    /// types. Callers performing an indexed update must deduplicate tuples,
    /// not bare numeric IDs.
    pub fn visit_typed_entity_references(&self, visit: &mut impl FnMut(SemanticId, EntityId)) {
        match self {
            Self::LiveEntityRef { entity_type, id }
            | Self::HistoricalEntityId { entity_type, id } => visit(*entity_type, *id),
            Self::Option(Some(value)) | Self::Variant { value, .. } => {
                value.visit_typed_entity_references(visit)
            }
            Self::Product(values) => {
                for value in values.values() {
                    value.visit_typed_entity_references(visit);
                }
            }
            Self::Seq(values)
            | Self::Set {
                elements: values, ..
            } => {
                for value in values {
                    value.visit_typed_entity_references(visit);
                }
            }
            Self::Bag { entries, .. } => {
                for (value, _) in entries {
                    value.visit_typed_entity_references(visit);
                }
            }
            Self::Map { entries, .. } => {
                for (key, value) in entries {
                    key.visit_typed_entity_references(visit);
                    value.visit_typed_entity_references(visit);
                }
            }
            Self::Unit
            | Self::Bool(_)
            | Self::I64(_)
            | Self::F64Bits(_)
            | Self::Text(_)
            | Self::Option(None) => {}
        }
    }

    /// Visit each concrete value node, emitting the typed identity at a
    /// reference node. Admission failure prunes all later descendants.
    pub fn try_visit_indexed_entity_nodes1688<E>(
        &self,
        visit: &mut impl FnMut(Option<(SemanticId, EntityId)>) -> Result<(), E>,
    ) -> Result<(), E> {
        let identity = match self {
            Self::LiveEntityRef { entity_type, id }
            | Self::HistoricalEntityId { entity_type, id } => Some((*entity_type, *id)),
            _ => None,
        };
        visit(identity)?;
        match self {
            Self::Option(Some(value)) | Self::Variant { value, .. } => {
                value.try_visit_indexed_entity_nodes1688(visit)?
            }
            Self::Product(values) => {
                for value in values.values() {
                    value.try_visit_indexed_entity_nodes1688(visit)?;
                }
            }
            Self::Seq(values)
            | Self::Set {
                elements: values, ..
            } => {
                for value in values {
                    value.try_visit_indexed_entity_nodes1688(visit)?;
                }
            }
            Self::Bag { entries, .. } => {
                for (value, _) in entries {
                    value.try_visit_indexed_entity_nodes1688(visit)?;
                }
            }
            Self::Map { entries, .. } => {
                for (key, value) in entries {
                    key.try_visit_indexed_entity_nodes1688(visit)?;
                    value.try_visit_indexed_entity_nodes1688(visit)?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Compatibility projection for consumers whose entity namespace is
    /// deliberately untyped (for example the current lifecycle membership).
    /// Do not use this projection to certify typed object identity.
    pub fn visit_entity_reference_ids(&self, visit: &mut impl FnMut(EntityId)) {
        self.visit_typed_entity_references(&mut |_, id| visit(id));
    }
    #[must_use]
    pub fn contains_live_ref(&self) -> bool {
        match self {
            Self::LiveEntityRef { .. } => true,
            Self::HistoricalEntityId { .. }
            | Self::Unit
            | Self::Bool(_)
            | Self::I64(_)
            | Self::F64Bits(_)
            | Self::Text(_) => false,
            Self::Product(values) => values.values().any(Self::contains_live_ref),
            Self::Seq(values)
            | Self::Set {
                elements: values, ..
            } => values.iter().any(Self::contains_live_ref),
            Self::Variant { value, .. } => value.contains_live_ref(),
            Self::Option(value) => value.as_deref().is_some_and(Self::contains_live_ref),
            Self::Bag { entries, .. } => entries.iter().any(|(value, _)| value.contains_live_ref()),
            Self::Map { entries, .. } => entries
                .iter()
                .any(|(key, value)| key.contains_live_ref() || value.contains_live_ref()),
        }
    }

    #[must_use]
    pub fn first_dangling_live_ref(&self, live: &impl EntitySetView) -> Option<EntityId> {
        match self {
            Self::LiveEntityRef { id, .. } => (!live.contains_entity(id)).then_some(*id),
            Self::HistoricalEntityId { .. }
            | Self::Unit
            | Self::Bool(_)
            | Self::I64(_)
            | Self::F64Bits(_)
            | Self::Text(_) => None,
            Self::Product(values) => values
                .values()
                .find_map(|value| value.first_dangling_live_ref(live)),
            Self::Seq(values) => values
                .iter()
                .find_map(|value| value.first_dangling_live_ref(live)),
            Self::Variant { value, .. } => value.first_dangling_live_ref(live),
            Self::Option(value) => value
                .as_deref()
                .and_then(|value| value.first_dangling_live_ref(live)),
            Self::Set { elements, .. } => elements
                .iter()
                .find_map(|value| value.first_dangling_live_ref(live)),
            Self::Bag { entries, .. } => entries
                .iter()
                .find_map(|(value, _)| value.first_dangling_live_ref(live)),
            Self::Map { entries, .. } => entries.iter().find_map(|(key, value)| {
                key.first_dangling_live_ref(live)
                    .or_else(|| value.first_dangling_live_ref(live))
            }),
        }
    }

    pub(super) fn collect_live_refs<A: std::alloc::Allocator>(
        &self,
        output: &mut Vec<EntityId, A>,
    ) {
        self.visit_live_refs(&mut |id| output.push(id));
    }

    pub(super) fn visit_live_refs(&self, visit: &mut impl FnMut(EntityId)) {
        self.visit_typed_live_refs_i0003(&mut |_, id| visit(id));
    }

    pub fn visit_typed_live_refs_i0003(&self, visit: &mut impl FnMut(SemanticId, EntityId)) {
        match self {
            Self::LiveEntityRef { entity_type, id } => visit(*entity_type, *id),
            Self::HistoricalEntityId { .. }
            | Self::Unit
            | Self::Bool(_)
            | Self::I64(_)
            | Self::F64Bits(_)
            | Self::Text(_) => {}
            Self::Product(values) => {
                for value in values.values() {
                    value.visit_typed_live_refs_i0003(visit);
                }
            }
            Self::Seq(values)
            | Self::Set {
                elements: values, ..
            } => {
                for value in values {
                    value.visit_typed_live_refs_i0003(visit);
                }
            }
            Self::Variant { value, .. } => value.visit_typed_live_refs_i0003(visit),
            Self::Option(value) => {
                if let Some(value) = value.as_deref() {
                    value.visit_typed_live_refs_i0003(visit);
                }
            }
            Self::Bag { entries, .. } => {
                for (value, _) in entries {
                    value.visit_typed_live_refs_i0003(visit);
                }
            }
            Self::Map { entries, .. } => {
                for (key, value) in entries {
                    key.visit_typed_live_refs_i0003(visit);
                    value.visit_typed_live_refs_i0003(visit);
                }
            }
        }
    }
}

/// Sorted immutable product payload, shared across value snapshots.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct ValueProduct(PayloadVec<(SemanticId, Value)>);
impl ValueProduct {
    pub fn from_sorted_fields(fields: PayloadVec<(SemanticId, Value)>) -> Option<Self> {
        fields
            .windows(2)
            .all(|pair| pair[0].0 < pair[1].0)
            .then(|| Self(fields))
    }
    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub fn get(&self, key: &SemanticId) -> Option<&Value> {
        self.0
            .binary_search_by_key(key, |(k, _)| *k)
            .ok()
            .map(|i| &self.0[i].1)
    }
    pub fn contains_key(&self, key: &SemanticId) -> bool {
        self.get(key).is_some()
    }
    pub fn iter(
        &self,
    ) -> impl ExactSizeIterator<Item = (&SemanticId, &Value)> + DoubleEndedIterator {
        self.0.iter().map(|(k, v)| (k, v))
    }
    pub fn values(&self) -> impl ExactSizeIterator<Item = &Value> + DoubleEndedIterator {
        self.0.iter().map(|(_, v)| v)
    }
    pub fn keys(&self) -> impl ExactSizeIterator<Item = &SemanticId> + DoubleEndedIterator {
        self.0.iter().map(|(k, _)| k)
    }
    pub fn remove(&mut self, key: &SemanticId) -> Option<Value> {
        let i = self.0.binary_search_by_key(key, |(k, _)| *k).ok()?;
        Some(self.0.remove(i).1)
    }
    pub fn insert(&mut self, key: SemanticId, value: Value) -> Option<Value> {
        match self.0.binary_search_by_key(&key, |(k, _)| *k) {
            Ok(i) => Some(std::mem::replace(&mut self.0.make_mut()[i].1, value)),
            Err(i) => {
                self.0.insert(i, (key, value));
                None
            }
        }
    }
}
impl From<BTreeMap<SemanticId, Value>> for ValueProduct {
    fn from(map: BTreeMap<SemanticId, Value>) -> Self {
        Self(map.into_iter().collect::<PayloadVec<_>>())
    }
}
impl FromIterator<(SemanticId, Value)> for ValueProduct {
    fn from_iter<I: IntoIterator<Item = (SemanticId, Value)>>(iter: I) -> Self {
        let mut fields: PayloadVec<_> = iter.into_iter().collect();
        let mut write = 0;
        {
            let values = fields.make_mut();
            values.sort_by_key(|(k, _)| *k);
            for read in 0..values.len() {
                if write > 0 && values[write - 1].0 == values[read].0 {
                    values.swap(write - 1, read);
                } else {
                    values.swap(write, read);
                    write += 1;
                }
            }
        }
        fields.truncate(write);
        Self(fields)
    }
}
impl std::ops::Index<&SemanticId> for ValueProduct {
    type Output = Value;
    fn index(&self, key: &SemanticId) -> &Value {
        self.get(key).expect("missing product field")
    }
}
impl IntoIterator for ValueProduct {
    type Item = (SemanticId, Value);
    type IntoIter = <PayloadVec<(SemanticId, Value)> as IntoIterator>::IntoIter;
    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}
impl<'a> IntoIterator for &'a ValueProduct {
    type Item = (&'a SemanticId, &'a Value);
    type IntoIter = std::iter::Map<
        std::slice::Iter<'a, (SemanticId, Value)>,
        fn(&(SemanticId, Value)) -> (&SemanticId, &Value),
    >;
    fn into_iter(self) -> Self::IntoIter {
        fn pair((k, v): &(SemanticId, Value)) -> (&SemanticId, &Value) {
            (k, v)
        }
        self.0.iter().map(pair)
    }
}

#[cfg(test)]
mod ownership_tests {
    use super::*;
    #[test]
    fn compound_values_share_payload_but_explicit_mutation_isolated() {
        let key = SemanticId::new(1);
        let long = PayloadText::from("длинный текст🚀".repeat(64));
        let scalar = Value::Text(long.clone());
        let child = PayloadBox::new(Value::Seq([Value::I64(5), scalar.clone()].into()));
        let product: ValueProduct = [
            (key, Value::Option(Some(child.clone()))),
            (SemanticId::new(2), scalar.clone()),
        ]
        .into_iter()
        .collect();
        let mut changed = product.clone();
        assert!(product.0.ptr_eq(&changed.0));
        changed.insert(key, Value::Unit);
        assert!(!product.0.ptr_eq(&changed.0));
        assert_eq!(changed.get(&key), Some(&Value::Unit));
        let Value::Option(Some(other)) = product.get(&key).unwrap() else {
            panic!("option")
        };
        assert!(other.ptr_eq(&child));
        let Value::Seq(seq) = other.as_ref() else {
            panic!("seq")
        };
        let Value::Text(text) = &seq[1] else {
            panic!("text")
        };
        assert_eq!(text.as_ptr(), long.as_ptr());
        let duplicate: ValueProduct = [(key, Value::I64(1)), (key, Value::I64(2))]
            .into_iter()
            .collect();
        assert_eq!(duplicate.len(), 1);
        assert_eq!(duplicate.get(&key), Some(&Value::I64(2)));
        assert_eq!(product.clone(), product);
    }
}
