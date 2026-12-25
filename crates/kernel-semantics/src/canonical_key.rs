use cfmd_allocator::NativeAllocation;
use std::alloc::Layout;

use kernel_model::{PayloadBox, PayloadText, PayloadVec, Value};
use kernel_types::SemanticId;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FiniteMeasureEntry<T> {
    pub atom: T,
    pub multiplicity: u64,
}

pub type FiniteMeasure<T> = PayloadVec<FiniteMeasureEntry<T>>;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CanonicalBagAtom {
    pub value: CanonicalEqKey,
    pub stored_count: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CanonicalMapAtom {
    pub key: CanonicalEqKey,
    pub value: CanonicalEqKey,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CanonicalEqKey {
    Unit,
    Bool(bool),
    I64(i64),
    F64Bits(u64),
    TextExact(PayloadText),
    TextAsciiCaseInsensitive(PayloadText),
    LiveEntityId {
        entity_type: SemanticId,
        id: kernel_types::EntityId,
    },
    HistoricalEntityId {
        entity_type: SemanticId,
        id: kernel_types::EntityId,
    },
    Product(PayloadVec<(SemanticId, Self)>),
    OptionNone,
    OptionSome(PayloadBox<Self>),
    Variant {
        tag: SemanticId,
        value: PayloadBox<Self>,
    },
    Seq(PayloadVec<Self>),
    Set(FiniteMeasure<Self>),
    Bag(FiniteMeasure<CanonicalBagAtom>),
    Map(FiniteMeasure<CanonicalMapAtom>),
}

type Observer1304 = std::sync::Arc<dyn cfmd_allocator::PayloadLifetimeObserver1301>;
type Admit1304<'a> = &'a mut dyn FnMut(usize, usize) -> Result<(), crate::SemanticError>;
/// Explicit native allocation authority. No global, thread-local, or shadow
/// census of key buffers: the produced payload itself holds the observer.
pub(crate) struct CanonicalPayloadAuthority1304<'a> {
    observer: Option<Observer1304>,
    admit: std::cell::RefCell<Option<Admit1304<'a>>>,
}
impl<'a> CanonicalPayloadAuthority1304<'a> {
    pub(crate) fn ordinary() -> Self {
        Self {
            observer: None,
            admit: std::cell::RefCell::new(None),
        }
    }
    pub(crate) fn observed(observer: Observer1304, admit: Admit1304<'a>) -> Self {
        Self {
            observer: Some(observer),
            admit: std::cell::RefCell::new(Some(admit)),
        }
    }
    pub(crate) fn measured(admit: Admit1304<'a>) -> Self {
        Self {
            observer: None,
            admit: std::cell::RefCell::new(Some(admit)),
        }
    }
    fn demand(&self, reads: usize, layout: usize) -> Result<(), crate::SemanticError> {
        if let Some(admit) = self.admit.borrow_mut().as_deref_mut() {
            admit(reads, layout)?;
        }
        Ok(())
    }
    fn build_error<E>(
        err: cfmd_allocator::ObservedPayloadBuildError1301<E>,
        element: impl FnOnce(E) -> crate::SemanticError,
    ) -> crate::SemanticError {
        match err {
            cfmd_allocator::ObservedPayloadBuildError1301::Element(err) => element(err),
            _ => crate::SemanticError::CanonicalWorkBudgetExceeded1261,
        }
    }
    pub(crate) fn vector<T: Clone>(
        &self,
        cap: usize,
        iter: impl IntoIterator<Item = Result<T, crate::SemanticError>>,
    ) -> Result<PayloadVec<T>, crate::SemanticError> {
        if let Some(observer) = &self.observer {
            self.demand(
                0,
                PayloadVec::<T>::observed_requested_layout1301(cap)
                    .ok_or(crate::SemanticError::CanonicalWorkBudgetExceeded1261)?,
            )?;
            PayloadVec::try_from_iter_observed1301(cap, observer.clone(), iter)
                .map_err(|e| Self::build_error(e, |e| e))
        } else {
            // The immutable finite result supplies its exact distinct count.
            let mut out = PayloadVec::with_capacity(cap);
            for item in iter {
                out.push(item?);
            }
            Ok(out)
        }
    }
    pub(crate) fn boxed<T>(&self, value: T) -> Result<PayloadBox<T>, crate::SemanticError> {
        if let Some(observer) = &self.observer {
            self.demand(
                0,
                PayloadVec::<T>::observed_requested_layout1301(1)
                    .ok_or(crate::SemanticError::CanonicalWorkBudgetExceeded1261)?,
            )?;
            PayloadBox::try_new_observed1304(value, observer.clone())
                .map_err(|e| Self::build_error(e, |never| match never {}))
        } else {
            Ok(PayloadBox::new(value))
        }
    }
    pub(crate) fn folded(&self, text: &PayloadText) -> Result<PayloadText, crate::SemanticError> {
        if self.admit.borrow().is_some() {
            text.ascii_lowercase_admitted1302(self.observer.clone(), |reads, layout| {
                self.demand(reads, layout)
            })
            .map_err(|e| Self::build_error(e, |e| e))
        } else {
            Ok(text.ascii_lowercase())
        }
    }
}

/// Requested typed canonical comparison operations. Text bytes are reserved
/// before host lexicographic comparison reads either backing buffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CanonicalCompareEvent1274 {
    Atom,
    TextReadBytes(usize),
}

pub(crate) trait MeasuredCanonicalOrd1274 {
    fn try_cmp1274<E>(
        &self,
        right: &Self,
        meter: &mut impl FnMut(CanonicalCompareEvent1274) -> Result<(), E>,
    ) -> Result<std::cmp::Ordering, E>;
}

pub(crate) fn measured_sequence_cmp1274<T, E, F>(
    left: &[T],
    right: &[T],
    meter: &mut F,
    mut compare: impl FnMut(&T, &T, &mut F) -> Result<std::cmp::Ordering, E>,
) -> Result<std::cmp::Ordering, E> {
    for (a, b) in left.iter().zip(right) {
        let order = compare(a, b, meter)?;
        if order.is_ne() {
            return Ok(order);
        }
    }
    Ok(left.len().cmp(&right.len()))
}

pub(crate) fn measure_text_cmp1293<E>(
    a: &str,
    b: &str,
    meter: &mut impl FnMut(CanonicalCompareEvent1274) -> Result<(), E>,
) -> Result<std::cmp::Ordering, E> {
    if a.as_ptr() == b.as_ptr() {
        return Ok(a.len().cmp(&b.len()));
    }
    meter(CanonicalCompareEvent1274::TextReadBytes(
        a.len().min(b.len()).saturating_mul(2),
    ))?;
    Ok(a.cmp(b))
}

impl MeasuredCanonicalOrd1274 for CanonicalEqKey {
    fn try_cmp1274<E>(
        &self,
        right: &Self,
        meter: &mut impl FnMut(CanonicalCompareEvent1274) -> Result<(), E>,
    ) -> Result<std::cmp::Ordering, E> {
        use CanonicalCompareEvent1274::Atom;
        use CanonicalEqKey::*;
        meter(Atom)?;
        match (self, right) {
            (TextExact(a), TextExact(b))
            | (TextAsciiCaseInsensitive(a), TextAsciiCaseInsensitive(b)) => {
                measure_text_cmp1293(a.as_str(), b.as_str(), meter)
            }
            (Product(a), Product(b)) => {
                measured_sequence_cmp1274(a, b, meter, |(a, k), (b, l), work| {
                    let tag = a.cmp(b);
                    if tag.is_eq() {
                        k.try_cmp1274(l, work)
                    } else {
                        Ok(tag)
                    }
                })
            }
            (OptionSome(a), OptionSome(b)) => a.try_cmp1274(b, meter),
            (Variant { tag: a, value: k }, Variant { tag: b, value: l }) => {
                let tag = a.cmp(b);
                if tag.is_eq() {
                    k.try_cmp1274(l, meter)
                } else {
                    Ok(tag)
                }
            }
            (Seq(a), Seq(b)) => measured_sequence_cmp1274(a, b, meter, Self::try_cmp1274),
            (Set(a), Set(b)) => {
                measured_sequence_cmp1274(a, b, meter, FiniteMeasureEntry::try_cmp1274)
            }
            (Bag(a), Bag(b)) => {
                measured_sequence_cmp1274(a, b, meter, FiniteMeasureEntry::try_cmp1274)
            }
            (Map(a), Map(b)) => {
                measured_sequence_cmp1274(a, b, meter, FiniteMeasureEntry::try_cmp1274)
            }
            // Scalars and differing discriminants never read recursive/text
            // payloads. Keep Rust's existing canonical variant ordering.
            _ => Ok(self.cmp(right)),
        }
    }
}

impl<T: MeasuredCanonicalOrd1274> MeasuredCanonicalOrd1274 for FiniteMeasureEntry<T> {
    fn try_cmp1274<E>(
        &self,
        right: &Self,
        meter: &mut impl FnMut(CanonicalCompareEvent1274) -> Result<(), E>,
    ) -> Result<std::cmp::Ordering, E> {
        meter(CanonicalCompareEvent1274::Atom)?;
        Ok(self
            .atom
            .try_cmp1274(&right.atom, meter)?
            .then_with(|| self.multiplicity.cmp(&right.multiplicity)))
    }
}
impl MeasuredCanonicalOrd1274 for CanonicalBagAtom {
    fn try_cmp1274<E>(
        &self,
        right: &Self,
        meter: &mut impl FnMut(CanonicalCompareEvent1274) -> Result<(), E>,
    ) -> Result<std::cmp::Ordering, E> {
        meter(CanonicalCompareEvent1274::Atom)?;
        Ok(self
            .value
            .try_cmp1274(&right.value, meter)?
            .then_with(|| self.stored_count.cmp(&right.stored_count)))
    }
}
impl MeasuredCanonicalOrd1274 for CanonicalMapAtom {
    fn try_cmp1274<E>(
        &self,
        right: &Self,
        meter: &mut impl FnMut(CanonicalCompareEvent1274) -> Result<(), E>,
    ) -> Result<std::cmp::Ordering, E> {
        meter(CanonicalCompareEvent1274::Atom)?;
        let order = self.key.try_cmp1274(&right.key, meter)?;
        if order.is_eq() {
            self.value.try_cmp1274(&right.value, meter)
        } else {
            Ok(order)
        }
    }
}

impl CanonicalEqKey {
    pub fn try_compare_typed1274<E>(
        &self,
        right: &Self,
        meter: &mut impl FnMut(CanonicalCompareEvent1274) -> Result<(), E>,
    ) -> Result<std::cmp::Ordering, E> {
        self.try_cmp1274(right, meter)
    }
}

/// Allocator-independent structural estimate for semantic key work.
///
/// This is intentionally not a CPU-time claim. `value_nodes` counts logical
/// constructor/scalar visits and `payload_bytes` counts stable user payload
/// bytes (currently text). The estimate is deterministic across physical
/// layouts and is suitable for admission/scheduling heuristics that must not
/// treat a deeply nested or very large text value as equivalent to one scalar.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct SemanticWorkEstimate {
    pub value_nodes: usize,
    pub payload_bytes: usize,
}

impl SemanticWorkEstimate {
    #[must_use]
    pub const fn scalar() -> Self {
        Self {
            value_nodes: 1,
            payload_bytes: 0,
        }
    }

    #[must_use]
    pub const fn saturating_add(self, other: Self) -> Self {
        Self {
            value_nodes: self.value_nodes.saturating_add(other.value_nodes),
            payload_bytes: self.payload_bytes.saturating_add(other.payload_bytes),
        }
    }

    #[must_use]
    pub const fn total_units(self) -> usize {
        self.value_nodes.saturating_add(self.payload_bytes)
    }
}

/// Estimates the structural work required to inspect a logical value while
/// producing an exact semantic key. The metric is independent of Rust heap
/// capacity and therefore stable across row/column/algebraic layouts.
#[must_use]
pub fn semantic_value_work_estimate(value: &Value) -> SemanticWorkEstimate {
    fn add_children<'a>(children: impl IntoIterator<Item = &'a Value>) -> SemanticWorkEstimate {
        children
            .into_iter()
            .fold(SemanticWorkEstimate::scalar(), |work, child| {
                work.saturating_add(semantic_value_work_estimate(child))
            })
    }

    match value {
        Value::Unit
        | Value::Bool(_)
        | Value::I64(_)
        | Value::F64Bits(_)
        | Value::LiveEntityRef { .. }
        | Value::HistoricalEntityId { .. }
        | Value::Option(None) => SemanticWorkEstimate::scalar(),
        Value::Text(text) => SemanticWorkEstimate {
            value_nodes: 1,
            payload_bytes: text.len(),
        },
        Value::Product(fields) => add_children(fields.values()),
        Value::Option(Some(value)) | Value::Variant { value, .. } => {
            SemanticWorkEstimate::scalar().saturating_add(semantic_value_work_estimate(value))
        }
        Value::Seq(values) => add_children(values),
        Value::Set { elements, .. } => add_children(elements),
        Value::Bag { entries, .. } => add_children(entries.iter().map(|(value, _)| value)),
        Value::Map { entries, .. } => {
            entries
                .iter()
                .fold(SemanticWorkEstimate::scalar(), |work, (key, value)| {
                    work.saturating_add(semantic_value_work_estimate(key))
                        .saturating_add(semantic_value_work_estimate(value))
                })
        }
    }
}

/// Same deterministic metric after canonicalization. This is useful for
/// materialization/resource accounting without encoding or allocating bytes.
#[must_use]
pub fn canonical_eq_key_work_estimate(key: &CanonicalEqKey) -> SemanticWorkEstimate {
    fn add_keys<'a>(keys: impl IntoIterator<Item = &'a CanonicalEqKey>) -> SemanticWorkEstimate {
        keys.into_iter()
            .fold(SemanticWorkEstimate::scalar(), |work, key| {
                work.saturating_add(canonical_eq_key_work_estimate(key))
            })
    }

    match key {
        CanonicalEqKey::Unit
        | CanonicalEqKey::Bool(_)
        | CanonicalEqKey::I64(_)
        | CanonicalEqKey::F64Bits(_)
        | CanonicalEqKey::LiveEntityId { .. }
        | CanonicalEqKey::HistoricalEntityId { .. }
        | CanonicalEqKey::OptionNone => SemanticWorkEstimate::scalar(),
        CanonicalEqKey::TextExact(text) | CanonicalEqKey::TextAsciiCaseInsensitive(text) => {
            SemanticWorkEstimate {
                value_nodes: 1,
                payload_bytes: text.len(),
            }
        }
        CanonicalEqKey::Product(fields) => add_keys(fields.iter().map(|(_, value)| value)),
        CanonicalEqKey::OptionSome(value) | CanonicalEqKey::Variant { value, .. } => {
            SemanticWorkEstimate::scalar().saturating_add(canonical_eq_key_work_estimate(value))
        }
        CanonicalEqKey::Seq(values) => add_keys(values),
        CanonicalEqKey::Set(entries) => add_keys(entries.iter().map(|entry| &entry.atom)),
        CanonicalEqKey::Bag(entries) => add_keys(entries.iter().map(|entry| &entry.atom.value)),
        CanonicalEqKey::Map(entries) => {
            entries
                .iter()
                .fold(SemanticWorkEstimate::scalar(), |work, entry| {
                    work.saturating_add(canonical_eq_key_work_estimate(&entry.atom.key))
                        .saturating_add(canonical_eq_key_work_estimate(&entry.atom.value))
                })
        }
    }
}

/// Canonical finite counting measure over an ordered atom domain.
#[must_use]
pub fn finite_measure_from_atoms<T: Ord>(atoms: impl IntoIterator<Item = T>) -> FiniteMeasure<T> {
    try_finite_measure_from_atoms(atoms.into_iter().map(Ok::<_, std::convert::Infallible>))
        .expect("infallible atoms")
}

pub(crate) fn try_finite_measure_from_atoms<T: Ord, E>(
    atoms: impl IntoIterator<Item = Result<T, E>>,
) -> Result<FiniteMeasure<T>, E> {
    let atoms = atoms.into_iter();
    let mut ordered = Vec::with_capacity_in(atoms.size_hint().0, NativeAllocation);
    for (ordinal, atom) in atoms.enumerate() {
        ordered.push((atom?, ordinal));
    }
    // In-place sorting with original ordinal retains the first representative.
    ordered.sort_unstable_by(|(a, i), (b, j)| a.cmp(b).then_with(|| i.cmp(j)));
    let distinct = usize::from(!ordered.is_empty())
        + ordered
            .windows(2)
            .filter(|pair| pair[0].0.cmp(&pair[1].0).is_ne())
            .count();
    let mut sorted = ordered.into_iter().peekable();
    Ok((0..distinct)
        .map(|_| {
            let (atom, _) = sorted.next().expect("counted canonical class");
            let mut multiplicity = 1u64;
            while sorted
                .peek()
                .is_some_and(|(next, _)| atom.cmp(next).is_eq())
            {
                sorted.next();
                multiplicity = multiplicity
                    .checked_add(1)
                    .expect("in-memory collection multiplicity");
            }
            FiniteMeasureEntry { atom, multiplicity }
        })
        .collect())
}

/// Same finite measure, but its private normalization cannot perform a
/// comparison after the caller exhausts its operation budget. Use a
/// fallible in-place heap: standard sorting cannot propagate a comparator
/// error and must not continue with a fake order after a budget rejection.
/// The (atom, original ordinal) order and representative remain unchanged.
pub(crate) fn checked_finite_measure1261<A, T: Clone, E, M>(
    atoms: impl IntoIterator<Item = A>,
    meter: &mut M,
    key: impl FnMut(&mut M, A) -> Result<T, E>,
    compare: impl FnMut(&mut M, &T, &T) -> Result<std::cmp::Ordering, E>,
) -> Result<FiniteMeasure<T>, E> {
    checked_finite_measure_emit1304(atoms, meter, key, compare, |cap, values| {
        let mut result = PayloadVec::with_capacity(cap);
        for value in values {
            result.push(value?);
        }
        Ok(result)
    })
}
/// In-place finite sort that ends at the first refused comparison.
pub fn checked_canonical_sort1307<T, E>(
    records: &mut [T],
    mut compare: impl FnMut(&T, &T) -> Result<std::cmp::Ordering, E>,
) -> Result<(), E> {
    fn sift<T, E>(
        records: &mut [T],
        mut at: usize,
        end: usize,
        compare: &mut impl FnMut(&T, &T) -> Result<std::cmp::Ordering, E>,
    ) -> Result<(), E> {
        // at < end/2 ensures both 2*at and addition fit the allocated slice.
        while at < end / 2 {
            let left = 2 * at + 1;
            let right = left + 1;
            let max = if right < end && compare(&records[left], &records[right])?.is_lt() {
                right
            } else {
                left
            };
            if !compare(&records[at], &records[max])?.is_lt() {
                break;
            }
            records.swap(at, max);
            at = max;
        }
        Ok(())
    }
    let n = records.len();
    for root in (0..n / 2).rev() {
        sift(records, root, n, &mut compare)?;
    }
    for end in (1..n).rev() {
        records.swap(0, end);
        sift(records, 0, end, &mut compare)?;
    }
    Ok(())
}

pub(crate) fn checked_finite_measure_emit1304<A, T: Clone, E, M>(
    atoms: impl IntoIterator<Item = A>,
    meter: &mut M,
    mut key: impl FnMut(&mut M, A) -> Result<T, E>,
    mut compare: impl FnMut(&mut M, &T, &T) -> Result<std::cmp::Ordering, E>,
    emit: impl FnOnce(
        usize,
        &mut dyn Iterator<Item = Result<FiniteMeasureEntry<T>, E>>,
    ) -> Result<FiniteMeasure<T>, E>,
) -> Result<FiniteMeasure<T>, E> {
    let atoms = atoms.into_iter();
    let mut records = Vec::with_capacity_in(atoms.size_hint().0, NativeAllocation);
    for (ordinal, atom) in atoms.enumerate() {
        records.push((key(meter, atom)?, ordinal));
    }
    let n = records.len();
    checked_canonical_sort1307(&mut records, |a, b| {
        Ok(compare(meter, &a.0, &b.0)?.then_with(|| a.1.cmp(&b.1)))
    })?;
    let mut distinct = usize::from(n != 0);
    for pair in records.windows(2) {
        distinct += usize::from(compare(meter, &pair[0].0, &pair[1].0)?.is_ne());
    }
    let mut sorted = records.into_iter().peekable();
    let mut values = std::iter::from_fn(|| {
        let (atom, _) = sorted.next()?;
        Some((|| {
            let mut multiplicity = 1u64;
            while let Some((next, _)) = sorted.peek() {
                if compare(meter, &atom, next)?.is_ne() {
                    break;
                }
                sorted.next();
                multiplicity = multiplicity
                    .checked_add(1)
                    .expect("in-memory collection multiplicity");
            }
            Ok(FiniteMeasureEntry { atom, multiplicity })
        })())
    });
    emit(distinct, &mut values)
}

/// Number of dispatcher/comparison events for one validated structural key.
/// Guardedness prevents a cycle of Mu/Var without consuming a Value
/// constructor. An interval at a Value node therefore has at most one
/// dispatch per schema definition plus its terminal primitive/constructor.
/// In-place heapsort takes at most 4*n*(floor(log2(n))+1) comparisons
/// including the heap build; the two adjacent-class passes take at most
/// 2*n more. This is not a bound on bytes read inside one Ord comparison.
pub fn canonical_key_events_bound1261(value: &Value, definitions: usize) -> Option<usize> {
    fn children<'a>(values: impl IntoIterator<Item = &'a Value>, per_node: usize) -> Option<usize> {
        values.into_iter().try_fold(per_node, |total, child| {
            total.checked_add(visit(child, per_node)?)
        })
    }
    fn sort(n: usize) -> Option<usize> {
        if n < 2 {
            return Some(0);
        }
        n.checked_mul((usize::BITS - n.leading_zeros()) as usize)?
            .checked_mul(4)?
            .checked_add(n.checked_mul(2)?)
    }
    fn visit(v: &Value, per_node: usize) -> Option<usize> {
        match v {
            Value::Product(fields) => children(fields.values(), per_node),
            Value::Option(Some(v)) | Value::Variant { value: v, .. } => {
                per_node.checked_add(visit(v, per_node)?)
            }
            Value::Seq(values) => children(values, per_node),
            Value::Set { elements, .. } => {
                children(elements, per_node)?.checked_add(sort(elements.len())?)
            }
            Value::Bag { entries, .. } => children(entries.iter().map(|(v, _)| v), per_node)?
                .checked_add(sort(entries.len())?),
            Value::Map { entries, .. } => {
                children(entries.iter().flat_map(|(k, v)| [k, v]), per_node)?
                    .checked_add(sort(entries.len())?)
            }
            _ => Some(per_node),
        }
    }
    visit(value, definitions.checked_add(1)?)
}

/// Requested-layout bound for temporary finite-measure sort arrays in a
/// structural equality or ordering key. Exact-length source iterators reserve
/// the parent before visiting children; siblings execute serially. Returned
/// key backing, validation, stack and allocator overhead are separate.
#[must_use]
pub fn canonical_normalization_scratch_bound1242(value: &Value) -> Option<usize> {
    use crate::{CanonicalOrderBagAtom, CanonicalOrderKey, CanonicalOrderMapAtom};
    fn array<T, U>(n: usize) -> Option<usize> {
        Some(
            Layout::array::<(T, usize)>(n)
                .ok()?
                .size()
                .max(Layout::array::<(U, usize)>(n).ok()?.size()),
        )
    }
    fn children<'a>(values: impl IntoIterator<Item = &'a Value>) -> Option<usize> {
        values.into_iter().try_fold(0usize, |peak, value| {
            Some(peak.max(canonical_normalization_scratch_bound1242(value)?))
        })
    }
    match value {
        Value::Product(fields) => children(fields.values()),
        Value::Option(Some(value)) | Value::Variant { value, .. } => {
            canonical_normalization_scratch_bound1242(value)
        }
        Value::Seq(values) => children(values),
        Value::Set { elements, .. } => array::<CanonicalEqKey, CanonicalOrderKey>(elements.len())?
            .checked_add(children(elements)?),
        Value::Bag { entries, .. } => {
            array::<CanonicalBagAtom, CanonicalOrderBagAtom>(entries.len())?
                .checked_add(children(entries.iter().map(|(value, _)| value))?)
        }
        Value::Map { entries, .. } => {
            array::<CanonicalMapAtom, CanonicalOrderMapAtom>(entries.len())?.checked_add(children(
                entries.iter().flat_map(|(key, value)| [key, value]),
            )?)
        }
        _ => Some(0),
    }
}

/// Conservative requested bytes of newly constructed canonical payloads.
/// Shared source text is not charged unless ASCII folding would copy it;
/// for unordered collections the output has at most the source atom count.
/// This excludes the already separate normalization array and validation.
#[must_use]
pub fn canonical_key_backing_bound1243(value: &Value) -> Option<usize> {
    canonical_key_backing_bound_observed1390(value, &mut |_| Some(()))
}

/// The same allocation bound; checks the full mandatory requested Text
/// probe before inspecting any bytes to decide whether folding can share.
pub fn canonical_key_backing_bound_observed1390(
    value: &Value,
    meter: &mut impl FnMut(usize) -> Option<()>,
) -> Option<usize> {
    use crate::{CanonicalOrderBagAtom, CanonicalOrderKey, CanonicalOrderMapAtom};
    fn block<T, U>(n: usize) -> Option<usize> {
        Some(
            PayloadVec::<T>::requested_layout_bytes(n)?
                .max(PayloadVec::<U>::requested_layout_bytes(n)?),
        )
    }
    fn children<'a>(
        values: impl IntoIterator<Item = &'a Value>,
        meter: &mut impl FnMut(usize) -> Option<()>,
    ) -> Option<usize> {
        values.into_iter().try_fold(0usize, |total, value| {
            total.checked_add(canonical_key_backing_bound_observed1390(value, meter)?)
        })
    }
    match value {
        Value::Text(text) => {
            if !text.is_inline() {
                meter(text.len())?;
            }
            text.ascii_lowercase_requested_bytes()
        }
        Value::Product(fields) => {
            block::<(SemanticId, CanonicalEqKey), CanonicalOrderKey>(fields.len())?
                .checked_add(children(fields.values(), meter)?)
        }
        Value::Option(Some(value)) | Value::Variant { value, .. } => {
            block::<CanonicalEqKey, CanonicalOrderKey>(1)?
                .checked_add(canonical_key_backing_bound_observed1390(value, meter)?)
        }
        Value::Seq(values) => block::<CanonicalEqKey, CanonicalOrderKey>(values.len())?
            .checked_add(children(values, meter)?),
        Value::Set { elements, .. } => block::<
            FiniteMeasureEntry<CanonicalEqKey>,
            FiniteMeasureEntry<CanonicalOrderKey>,
        >(elements.len())?
        .checked_add(children(elements, meter)?),
        Value::Bag { entries, .. } => block::<
            FiniteMeasureEntry<CanonicalBagAtom>,
            FiniteMeasureEntry<CanonicalOrderBagAtom>,
        >(entries.len())?
        .checked_add(children(entries.iter().map(|(value, _)| value), meter)?),
        Value::Map { entries, .. } => block::<
            FiniteMeasureEntry<CanonicalMapAtom>,
            FiniteMeasureEntry<CanonicalOrderMapAtom>,
        >(entries.len())?
        .checked_add(children(
            entries.iter().flat_map(|(key, value)| [key, value]),
            meter,
        )?),
        _ => Some(0),
    }
}

/// Current pre-release durable encoding discriminator for [`CanonicalEqKey`].
///
/// This is deliberately independent from Rust enum layout and `Ord`
/// implementation details. Before the first compatibility release we keep one
/// canonical discriminator and do not retain pass-era decoder ladders.
pub const CANONICAL_EQ_KEY_ENCODING_VERSION: u32 = 1;

pub(super) const CANONICAL_EQ_KEY_MAGIC: [u8; 4] = *b"CEK\0";
const CANONICAL_EQ_KEY_TUPLE_MAGIC: [u8; 4] = *b"CKT\0";
pub(super) const MAX_CANONICAL_EQ_KEY_DEPTH: usize = 256;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CanonicalEqKeyCodecError {
    Truncated,
    InvalidMagic,
    UnsupportedVersion(u32),
    UnknownTag(u8),
    InvalidUtf8,
    LengthOverflow,
    NonCanonicalShape,
    TrailingBytes,
    DepthLimitExceeded,
}

/// Encodes one canonical equality key using the explicit durable format.
#[must_use]
pub fn encode_canonical_eq_key(key: &CanonicalEqKey) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&CANONICAL_EQ_KEY_MAGIC);
    bytes.extend_from_slice(&CANONICAL_EQ_KEY_ENCODING_VERSION.to_be_bytes());
    encode_canonical_eq_key_payload(key, &mut bytes);
    bytes
}

/// Decodes one canonical equality key and rejects unknown format revisions.
pub fn decode_canonical_eq_key(bytes: &[u8]) -> Result<CanonicalEqKey, CanonicalEqKeyCodecError> {
    let mut cursor = CanonicalKeyCursor::new(bytes);
    if cursor.take_array::<4>()? != CANONICAL_EQ_KEY_MAGIC {
        return Err(CanonicalEqKeyCodecError::InvalidMagic);
    }
    let version = u32::from_be_bytes(cursor.take_array()?);
    if version != CANONICAL_EQ_KEY_ENCODING_VERSION {
        return Err(CanonicalEqKeyCodecError::UnsupportedVersion(version));
    }
    let key = decode_canonical_eq_key_payload(&mut cursor, 0)?;
    if !cursor.is_empty() {
        return Err(CanonicalEqKeyCodecError::TrailingBytes);
    }
    if !canonical_eq_key_shape_is_canonical(&key) {
        return Err(CanonicalEqKeyCodecError::NonCanonicalShape);
    }
    Ok(key)
}

/// Encodes an ordered composite semantic-index key without relying on Rust
/// `Vec` layout. Individual tuple components use the same recursive payload
/// grammar as [`encode_canonical_eq_key`].
#[must_use]
pub fn encode_canonical_eq_key_tuple(keys: &[CanonicalEqKey]) -> Vec<u8> {
    let mut bytes = Vec::new();
    encode_canonical_eq_key_tuple_into1060(keys, &mut bytes);
    bytes
}

/// Replace a caller-owned encoding scratch with the exact durable tuple bytes.
/// Allocation and lifetime belong to the consumer; the wire grammar is shared.
pub fn encode_canonical_eq_key_tuple_into1060<A: std::alloc::Allocator>(
    keys: &[CanonicalEqKey],
    bytes: &mut Vec<u8, A>,
) {
    bytes.clear();
    bytes.extend_from_slice(&CANONICAL_EQ_KEY_TUPLE_MAGIC);
    bytes.extend_from_slice(&CANONICAL_EQ_KEY_ENCODING_VERSION.to_be_bytes());
    encode_len(keys.len(), bytes);
    for key in keys {
        encode_canonical_eq_key_payload(key, bytes);
    }
}

/// Decodes one ordered composite semantic-index key.
pub fn decode_canonical_eq_key_tuple(
    bytes: &[u8],
) -> Result<Vec<CanonicalEqKey>, CanonicalEqKeyCodecError> {
    let mut cursor = CanonicalKeyCursor::new(bytes);
    if cursor.take_array::<4>()? != CANONICAL_EQ_KEY_TUPLE_MAGIC {
        return Err(CanonicalEqKeyCodecError::InvalidMagic);
    }
    let version = u32::from_be_bytes(cursor.take_array()?);
    if version != CANONICAL_EQ_KEY_ENCODING_VERSION {
        return Err(CanonicalEqKeyCodecError::UnsupportedVersion(version));
    }
    let len = cursor.collection_len(1)?;
    let mut keys = Vec::with_capacity(len);
    for _ in 0..len {
        let key = decode_canonical_eq_key_payload(&mut cursor, 0)?;
        if !canonical_eq_key_shape_is_canonical(&key) {
            return Err(CanonicalEqKeyCodecError::NonCanonicalShape);
        }
        keys.push(key);
    }
    if !cursor.is_empty() {
        return Err(CanonicalEqKeyCodecError::TrailingBytes);
    }
    Ok(keys)
}

fn encode_canonical_eq_key_payload<A: std::alloc::Allocator>(
    key: &CanonicalEqKey,
    bytes: &mut Vec<u8, A>,
) {
    match key {
        CanonicalEqKey::Unit => bytes.push(0),
        CanonicalEqKey::Bool(value) => {
            bytes.push(1);
            bytes.push(u8::from(*value));
        }
        CanonicalEqKey::I64(value) => {
            bytes.push(2);
            bytes.extend_from_slice(&value.to_be_bytes());
        }
        CanonicalEqKey::F64Bits(value) => {
            bytes.push(3);
            bytes.extend_from_slice(&value.to_be_bytes());
        }
        CanonicalEqKey::TextExact(value) => encode_string_key(4, value, bytes),
        CanonicalEqKey::TextAsciiCaseInsensitive(value) => encode_string_key(5, value, bytes),
        CanonicalEqKey::LiveEntityId { entity_type, id } => {
            encode_entity_key(6, *entity_type, *id, bytes);
        }
        CanonicalEqKey::HistoricalEntityId { entity_type, id } => {
            encode_entity_key(7, *entity_type, *id, bytes);
        }
        CanonicalEqKey::Product(fields) => {
            bytes.push(8);
            encode_len(fields.len(), bytes);
            for (field, value) in fields {
                bytes.extend_from_slice(&field.raw().to_be_bytes());
                encode_canonical_eq_key_payload(value, bytes);
            }
        }
        CanonicalEqKey::OptionNone => bytes.push(9),
        CanonicalEqKey::OptionSome(value) => encode_boxed_key(10, value, bytes),
        CanonicalEqKey::Variant { tag, value } => {
            bytes.push(11);
            bytes.extend_from_slice(&tag.raw().to_be_bytes());
            encode_canonical_eq_key_payload(value, bytes);
        }
        CanonicalEqKey::Seq(values) => encode_key_vec(12, values, bytes),
        CanonicalEqKey::Set(entries) => {
            bytes.push(13);
            encode_len(entries.len(), bytes);
            for entry in entries {
                encode_canonical_eq_key_payload(&entry.atom, bytes);
                bytes.extend_from_slice(&entry.multiplicity.to_be_bytes());
            }
        }
        CanonicalEqKey::Bag(entries) => {
            bytes.push(14);
            encode_len(entries.len(), bytes);
            for entry in entries {
                encode_canonical_eq_key_payload(&entry.atom.value, bytes);
                bytes.extend_from_slice(&entry.atom.stored_count.to_be_bytes());
                bytes.extend_from_slice(&entry.multiplicity.to_be_bytes());
            }
        }
        CanonicalEqKey::Map(entries) => {
            bytes.push(15);
            encode_len(entries.len(), bytes);
            for entry in entries {
                encode_canonical_eq_key_payload(&entry.atom.key, bytes);
                encode_canonical_eq_key_payload(&entry.atom.value, bytes);
                bytes.extend_from_slice(&entry.multiplicity.to_be_bytes());
            }
        }
    }
}

fn encode_len<A: std::alloc::Allocator>(len: usize, bytes: &mut Vec<u8, A>) {
    let len = u64::try_from(len).unwrap_or(u64::MAX);
    bytes.extend_from_slice(&len.to_be_bytes());
}

fn encode_string_key<A: std::alloc::Allocator>(tag: u8, value: &str, bytes: &mut Vec<u8, A>) {
    bytes.push(tag);
    encode_len(value.len(), bytes);
    bytes.extend_from_slice(value.as_bytes());
}

fn encode_entity_key<A: std::alloc::Allocator>(
    tag: u8,
    entity_type: SemanticId,
    id: kernel_types::EntityId,
    bytes: &mut Vec<u8, A>,
) {
    bytes.push(tag);
    bytes.extend_from_slice(&entity_type.raw().to_be_bytes());
    bytes.extend_from_slice(&id.raw().to_be_bytes());
}

fn encode_boxed_key<A: std::alloc::Allocator>(
    tag: u8,
    value: &CanonicalEqKey,
    bytes: &mut Vec<u8, A>,
) {
    bytes.push(tag);
    encode_canonical_eq_key_payload(value, bytes);
}

fn encode_key_vec<A: std::alloc::Allocator>(
    tag: u8,
    values: &[CanonicalEqKey],
    bytes: &mut Vec<u8, A>,
) {
    bytes.push(tag);
    encode_len(values.len(), bytes);
    for value in values {
        encode_canonical_eq_key_payload(value, bytes);
    }
}

fn decode_canonical_eq_key_payload(
    cursor: &mut CanonicalKeyCursor<'_>,
    depth: usize,
) -> Result<CanonicalEqKey, CanonicalEqKeyCodecError> {
    if depth > MAX_CANONICAL_EQ_KEY_DEPTH {
        return Err(CanonicalEqKeyCodecError::DepthLimitExceeded);
    }
    let child_depth = depth.saturating_add(1);
    let tag = cursor.u8()?;
    match tag {
        0 => Ok(CanonicalEqKey::Unit),
        1 => match cursor.u8()? {
            0 => Ok(CanonicalEqKey::Bool(false)),
            1 => Ok(CanonicalEqKey::Bool(true)),
            _ => Err(CanonicalEqKeyCodecError::NonCanonicalShape),
        },
        2 => Ok(CanonicalEqKey::I64(i64::from_be_bytes(
            cursor.take_array()?,
        ))),
        3 => Ok(CanonicalEqKey::F64Bits(u64::from_be_bytes(
            cursor.take_array()?,
        ))),
        4 => cursor.string().map(CanonicalEqKey::TextExact),
        5 => cursor
            .string()
            .map(CanonicalEqKey::TextAsciiCaseInsensitive),
        6 => decode_entity_key(cursor, false),
        7 => decode_entity_key(cursor, true),
        8 => decode_product_key(cursor, child_depth),
        9 => Ok(CanonicalEqKey::OptionNone),
        10 => decode_canonical_eq_key_payload(cursor, child_depth)
            .map(PayloadBox::new)
            .map(CanonicalEqKey::OptionSome),
        11 => {
            let tag = SemanticId::new(u128::from_be_bytes(cursor.take_array()?));
            let value = PayloadBox::new(decode_canonical_eq_key_payload(cursor, child_depth)?);
            Ok(CanonicalEqKey::Variant { tag, value })
        }
        12 => decode_key_vec(cursor, child_depth).map(CanonicalEqKey::Seq),
        13 => decode_set_key(cursor, child_depth),
        14 => decode_bag_key(cursor, child_depth),
        15 => decode_map_key(cursor, child_depth),
        other => Err(CanonicalEqKeyCodecError::UnknownTag(other)),
    }
}

fn decode_entity_key(
    cursor: &mut CanonicalKeyCursor<'_>,
    historical: bool,
) -> Result<CanonicalEqKey, CanonicalEqKeyCodecError> {
    let entity_type = SemanticId::new(u128::from_be_bytes(cursor.take_array()?));
    let id = kernel_types::EntityId::new(u128::from_be_bytes(cursor.take_array()?));
    Ok(if historical {
        CanonicalEqKey::HistoricalEntityId { entity_type, id }
    } else {
        CanonicalEqKey::LiveEntityId { entity_type, id }
    })
}

fn decode_product_key(
    cursor: &mut CanonicalKeyCursor<'_>,
    depth: usize,
) -> Result<CanonicalEqKey, CanonicalEqKeyCodecError> {
    let len = cursor.collection_len(17)?;
    let mut fields = PayloadVec::with_capacity(len);
    for _ in 0..len {
        let field = SemanticId::new(u128::from_be_bytes(cursor.take_array()?));
        fields.push((field, decode_canonical_eq_key_payload(cursor, depth)?));
    }
    Ok(CanonicalEqKey::Product(fields))
}

fn decode_key_vec(
    cursor: &mut CanonicalKeyCursor<'_>,
    depth: usize,
) -> Result<PayloadVec<CanonicalEqKey>, CanonicalEqKeyCodecError> {
    let len = cursor.collection_len(1)?;
    PayloadVec::try_from_iter((0..len).map(|_| decode_canonical_eq_key_payload(cursor, depth)))
}

fn decode_set_key(
    cursor: &mut CanonicalKeyCursor<'_>,
    depth: usize,
) -> Result<CanonicalEqKey, CanonicalEqKeyCodecError> {
    let len = cursor.collection_len(9)?;
    let mut entries = PayloadVec::with_capacity(len);
    for _ in 0..len {
        let atom = decode_canonical_eq_key_payload(cursor, depth)?;
        let multiplicity = u64::from_be_bytes(cursor.take_array()?);
        entries.push(FiniteMeasureEntry { atom, multiplicity });
    }
    Ok(CanonicalEqKey::Set(entries))
}

fn decode_bag_key(
    cursor: &mut CanonicalKeyCursor<'_>,
    depth: usize,
) -> Result<CanonicalEqKey, CanonicalEqKeyCodecError> {
    let len = cursor.collection_len(9)?;
    let mut entries = PayloadVec::with_capacity(len);
    for _ in 0..len {
        let value = decode_canonical_eq_key_payload(cursor, depth)?;
        let stored_count = u64::from_be_bytes(cursor.take_array()?);
        let multiplicity = u64::from_be_bytes(cursor.take_array()?);
        entries.push(FiniteMeasureEntry {
            atom: CanonicalBagAtom {
                value,
                stored_count,
            },
            multiplicity,
        });
    }
    Ok(CanonicalEqKey::Bag(entries))
}

fn decode_map_key(
    cursor: &mut CanonicalKeyCursor<'_>,
    depth: usize,
) -> Result<CanonicalEqKey, CanonicalEqKeyCodecError> {
    let len = cursor.collection_len(2)?;
    let mut entries = PayloadVec::with_capacity(len);
    for _ in 0..len {
        let key = decode_canonical_eq_key_payload(cursor, depth)?;
        let value = decode_canonical_eq_key_payload(cursor, depth)?;
        let multiplicity = u64::from_be_bytes(cursor.take_array()?);
        entries.push(FiniteMeasureEntry {
            atom: CanonicalMapAtom { key, value },
            multiplicity,
        });
    }
    Ok(CanonicalEqKey::Map(entries))
}

pub(crate) fn canonical_eq_key_shape_is_canonical(key: &CanonicalEqKey) -> bool {
    match key {
        CanonicalEqKey::Product(fields) => {
            fields.windows(2).all(|pair| pair[0].0 < pair[1].0)
                && fields
                    .iter()
                    .all(|(_, child)| canonical_eq_key_shape_is_canonical(child))
        }
        CanonicalEqKey::OptionSome(value) | CanonicalEqKey::Variant { value, .. } => {
            canonical_eq_key_shape_is_canonical(value)
        }
        CanonicalEqKey::Seq(values) => values.iter().all(canonical_eq_key_shape_is_canonical),
        CanonicalEqKey::Set(entries) => {
            entries.windows(2).all(|pair| pair[0].atom < pair[1].atom)
                && entries.iter().all(|entry| {
                    entry.multiplicity > 0 && canonical_eq_key_shape_is_canonical(&entry.atom)
                })
        }
        CanonicalEqKey::Bag(entries) => {
            entries.windows(2).all(|pair| pair[0].atom < pair[1].atom)
                && entries.iter().all(|entry| {
                    entry.multiplicity > 0
                        && entry.atom.stored_count > 0
                        && canonical_eq_key_shape_is_canonical(&entry.atom.value)
                })
        }
        CanonicalEqKey::Map(entries) => {
            entries.windows(2).all(|pair| pair[0].atom < pair[1].atom)
                && entries.iter().all(|entry| {
                    entry.multiplicity > 0
                        && canonical_eq_key_shape_is_canonical(&entry.atom.key)
                        && canonical_eq_key_shape_is_canonical(&entry.atom.value)
                })
        }
        CanonicalEqKey::Unit
        | CanonicalEqKey::Bool(_)
        | CanonicalEqKey::I64(_)
        | CanonicalEqKey::F64Bits(_)
        | CanonicalEqKey::TextExact(_)
        | CanonicalEqKey::LiveEntityId { .. }
        | CanonicalEqKey::HistoricalEntityId { .. }
        | CanonicalEqKey::OptionNone => true,
        CanonicalEqKey::TextAsciiCaseInsensitive(value) => value == &value.ascii_lowercase(),
    }
}

struct CanonicalKeyCursor<'a> {
    bytes: &'a [u8],
    offset: usize,
}

impl<'a> CanonicalKeyCursor<'a> {
    const fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, offset: 0 }
    }

    fn is_empty(&self) -> bool {
        self.offset == self.bytes.len()
    }

    fn take(&mut self, len: usize) -> Result<&'a [u8], CanonicalEqKeyCodecError> {
        let end = self
            .offset
            .checked_add(len)
            .ok_or(CanonicalEqKeyCodecError::LengthOverflow)?;
        let slice = self
            .bytes
            .get(self.offset..end)
            .ok_or(CanonicalEqKeyCodecError::Truncated)?;
        self.offset = end;
        Ok(slice)
    }

    fn take_array<const N: usize>(&mut self) -> Result<[u8; N], CanonicalEqKeyCodecError> {
        self.take(N)?
            .try_into()
            .map_err(|_| CanonicalEqKeyCodecError::Truncated)
    }

    fn u8(&mut self) -> Result<u8, CanonicalEqKeyCodecError> {
        self.take(1).map(|slice| slice[0])
    }

    fn len(&mut self) -> Result<usize, CanonicalEqKeyCodecError> {
        usize::try_from(u64::from_be_bytes(self.take_array()?))
            .map_err(|_| CanonicalEqKeyCodecError::LengthOverflow)
    }

    fn remaining(&self) -> usize {
        self.bytes.len().saturating_sub(self.offset)
    }

    fn collection_len(
        &mut self,
        minimum_entry_bytes: usize,
    ) -> Result<usize, CanonicalEqKeyCodecError> {
        let len = self.len()?;
        if len > self.remaining() / minimum_entry_bytes {
            return Err(CanonicalEqKeyCodecError::Truncated);
        }
        Ok(len)
    }

    fn string(&mut self) -> Result<PayloadText, CanonicalEqKeyCodecError> {
        let len = self.len()?;
        let bytes = self.take(len)?;
        std::str::from_utf8(bytes)
            .map(PayloadText::from)
            .map_err(|_| CanonicalEqKeyCodecError::InvalidUtf8)
    }
}

#[cfg(test)]
mod normalization1242_tests {
    use super::*;
    use std::cmp::Ordering;
    use std::collections::BTreeMap;

    #[derive(Debug)]
    struct Atom {
        class: i32,
        representative: usize,
    }
    impl PartialEq for Atom {
        fn eq(&self, other: &Self) -> bool {
            self.class == other.class
        }
    }
    impl Eq for Atom {}
    impl PartialOrd for Atom {
        fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
            Some(self.cmp(other))
        }
    }
    impl Ord for Atom {
        fn cmp(&self, other: &Self) -> Ordering {
            self.class.cmp(&other.class)
        }
    }

    #[test]
    fn cont1242_finite_measure_sort_oracle() {
        let mut cases = 0;
        for n in [0, 1, 2, 9, 64, 257, 4096] {
            for classes in [1, 2, 7, 37, 4096] {
                for seed in 0..8usize {
                    let source = (0..n)
                        .map(|i| (((i * 193 + seed * 127 + i / 3) % classes) as i32, i))
                        .collect::<Vec<_>>();
                    let mut expected = BTreeMap::<i32, (usize, u64)>::new();
                    for &(class, ordinal) in &source {
                        expected.entry(class).or_insert((ordinal, 0)).1 += 1;
                    }
                    let actual =
                        finite_measure_from_atoms(source.iter().map(|&(class, representative)| {
                            Atom {
                                class,
                                representative,
                            }
                        }));
                    assert_eq!(actual.capacity(), expected.len());
                    assert!(
                        actual
                            .iter()
                            .map(|e| (e.atom.class, (e.atom.representative, e.multiplicity)))
                            .eq(expected)
                    );
                    cases += 1;
                }
            }
        }
        assert_eq!(
            try_finite_measure_from_atoms([Ok(3), Err("invalid"), Ok(1)]),
            Err("invalid")
        );
        println!(
            "CONT1242_FINITE_MEASURE cases={cases} first_representative=true exact_output_capacity=true PASS"
        );
    }
}

#[cfg(test)]
#[test]
fn cont1261_actual_finite_measure_comparisons_and_representatives() {
    #[derive(Debug, Clone, PartialEq, Eq)]
    struct Witness {
        class: i16,
        first: usize,
    }
    // An independent BTreeMap decides classes without sorting witnesses.
    for n in 0..192usize {
        let keys = (0..n)
            .map(|p| (((p * 577 + 31 * (p / 11)) % 23) as i16) - 11)
            .collect::<Vec<_>>();
        let mut expected = std::collections::BTreeMap::new();
        for (i, &class) in keys.iter().enumerate() {
            expected
                .entry(class)
                .and_modify(|pair: &mut (usize, u64)| pair.1 += 1)
                .or_insert((i, 1));
        }
        let mut prep = (usize::MAX, 0usize);
        let run = |budget: &mut (usize, usize)| {
            checked_finite_measure1261(
                keys.iter().copied().enumerate(),
                budget,
                |_, (first, class)| Ok::<_, ()>(Witness { class, first }),
                |(left, comparisons), a, b| {
                    *left = left.checked_sub(1).ok_or(())?;
                    *comparisons += 1;
                    Ok(a.class.cmp(&b.class))
                },
            )
        };
        let measure = run(&mut prep).unwrap();
        assert_eq!(
            measure
                .iter()
                .map(|m| (m.atom.class, (m.atom.first, m.multiplicity)))
                .collect::<std::collections::BTreeMap<_, _>>(),
            expected
        );
        assert!(
            measure
                .windows(2)
                .all(|p| p[0].atom.class < p[1].atom.class)
        );
        if prep.1 != 0 {
            assert!(run(&mut (prep.1 - 1, 0)).is_err());
            assert_eq!(run(&mut (prep.1, 0)).unwrap(), measure);
        }
    }
    let mut count = 0usize;
    let measure = checked_finite_measure1261(
        [3i64, 3],
        &mut count,
        |_, val| Ok::<_, ()>(val),
        |calls, a, b| {
            *calls += 1;
            Ok(a.cmp(b))
        },
    )
    .unwrap();
    // Exactly one heapsort comparison, one boundary census and one fold.
    assert_eq!(count, 3);
    assert_eq!(
        measure[0],
        FiniteMeasureEntry {
            atom: 3,
            multiplicity: 2
        }
    );
    println!(
        "CONT1261_FINITE_MEASURE cases=192 two_equal_calls=3 exact=true one_short=true earliest_witness=true PASS"
    );
}

#[test]
fn cont1274_typed_canonical_comparator_matches_derived_order() {
    use CanonicalCompareEvent1274::{Atom, TextReadBytes};
    use CanonicalEqKey::*;
    let text_len = 300 * 1024usize;
    let left = "a".repeat(text_len);
    let mut right = left.clone();
    right.replace_range(text_len - 1.., "b");
    let (a, b) = (
        TextExact(left.as_str().into()),
        TextExact(right.as_str().into()),
    );
    let typed = |x: CanonicalEqKey| {
        Map(PayloadVec::from(vec![FiniteMeasureEntry {
            atom: CanonicalMapAtom {
                key: Product(PayloadVec::from(vec![(
                    SemanticId::new(1),
                    OptionSome(PayloadBox::new(x)),
                )])),
                value: Unit,
            },
            multiplicity: 3,
        }]))
    };
    let aa = typed(a.clone());
    let bb = typed(b.clone());
    let keys = vec![
        Unit,
        Bool(true),
        I64(5),
        F64Bits(111),
        a.clone(),
        b.clone(),
        TextAsciiCaseInsensitive("test".into()),
        LiveEntityId {
            entity_type: SemanticId::new(11),
            id: kernel_types::EntityId::new(9),
        },
        HistoricalEntityId {
            entity_type: SemanticId::new(11),
            id: kernel_types::EntityId::new(9),
        },
        Product(PayloadVec::from(vec![(SemanticId::new(1), Unit)])),
        OptionNone,
        OptionSome(PayloadBox::new(Unit)),
        Variant {
            tag: SemanticId::new(3),
            value: PayloadBox::new(a.clone()),
        },
        Seq(PayloadVec::from(vec![b.clone()])),
        Set(PayloadVec::from(vec![FiniteMeasureEntry {
            atom: a.clone(),
            multiplicity: 2,
        }])),
        Bag(PayloadVec::from(vec![FiniteMeasureEntry {
            atom: CanonicalBagAtom {
                value: b.clone(),
                stored_count: 2,
            },
            multiplicity: 3,
        }])),
        aa.clone(),
        bb.clone(),
    ];
    for x in &keys {
        for y in &keys {
            assert_eq!(
                x.try_compare_typed1274(y, &mut |_| Ok::<_, ()>(()))
                    .unwrap(),
                x.cmp(y)
            );
        }
    }
    let mut atoms = 0;
    let mut read = 0;
    let run = |cap: usize, atoms: &mut usize, read: &mut usize| {
        aa.try_compare_typed1274(&bb, &mut |event| {
            match event {
                Atom => *atoms += 1,
                TextReadBytes(n) => {
                    if n > cap - *read {
                        return Err(());
                    }
                    *read += n;
                }
            }
            Ok(())
        })
    };
    assert_eq!(run(2 * text_len - 1, &mut atoms, &mut read), Err(()));
    assert_eq!(read, 0);
    atoms = 0;
    assert_eq!(
        run(2 * text_len, &mut atoms, &mut read),
        Ok(std::cmp::Ordering::Less)
    );
    assert_eq!(read, 2 * text_len);
    assert_eq!(atoms, 6);
    let mut shared_bytes = 0usize;
    assert_eq!(
        aa.try_compare_typed1274(&aa.clone(), &mut |event| {
            if let TextReadBytes(n) = event {
                shared_bytes += n;
            }
            Ok::<_, ()>(())
        }),
        Ok(std::cmp::Ordering::Equal)
    );
    assert_eq!(shared_bytes, 0);
    println!(
        "CONT1274_TYPED_COMPARE cases={} nested_atoms={atoms} independent_text={read} shared=0 rejects_before_text=true PASS",
        keys.len() * keys.len()
    );
}

#[test]
fn cont1392_backing_estimator_has_no_hidden_ascii_probe() {
    let n = 300 * 1024;
    let input = Value::Seq(
        vec![
            Value::Text("a".repeat(n).into()),
            Value::Text("A".repeat(n).into()),
        ]
        .into(),
    );
    let bound = canonical_key_backing_bound1243(&input).unwrap();
    let expected = PayloadVec::<CanonicalEqKey>::requested_layout_bytes(2)
        .unwrap()
        .max(PayloadVec::<crate::CanonicalOrderKey>::requested_layout_bytes(2).unwrap())
        + PayloadVec::<u8>::requested_layout_bytes(n).unwrap();
    assert_eq!(bound, expected);
    let mut asked = Vec::new();
    let actual = canonical_key_backing_bound_observed1390(&input, &mut |bytes| {
        asked.push(bytes);
        Some(())
    });
    assert_eq!(asked, [n, n]);
    assert_eq!(actual, Some(expected));
    let mut left = n - 1;
    let mut attempted = Vec::new();
    let denied = canonical_key_backing_bound_observed1390(&input, &mut |bytes| {
        attempted.push(bytes);
        left = left.checked_sub(bytes)?;
        Some(())
    });
    assert_eq!(denied, None);
    assert_eq!(attempted, [n]);
    assert_eq!(left, n - 1);
    println!(
        "CONT1392_CANONICAL_ESTIMATE probe_bytes={} actual_new_bound={bound} exact_old_extent=true one_short_before_full_first_read=true PASS",
        2 * n
    );
}
