use super::CanonicalRowKey;
use crate::RetainedOrder1295;
use crate::{OccurrenceWork1105, RelQueryError, ReplayBackingAllocation1257};
use kernel_persistent::{
    AllocatedOrdMap1257, AllocatedOrdMapIter1257, PersistentOrdMapStorageProbe,
};
type Funded1664<K, V> = AllocatedOrdMap1257<K, V, ReplayBackingAllocation1257>;
type FundedProbe1664<K, V> = PersistentOrdMapStorageProbe<K, V, ReplayBackingAllocation1257>;
use kernel_types::StableRowHandle;

type Entry = (StableRowHandle, CanonicalRowKey);

/// Rank is not identity. Structural query keys are immutable order labels, not
/// numerical gaps; recovered order is a dense external *order* certificate,
/// never a renumbering of a stable handle. Later ordinary births append.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum OrderKey1106 {
    Minimum,
    Recovered(usize),
    Query(RetainedOrder1295),
    Append(StableRowHandle),
}
type ClassOrder1106 = (CanonicalRowKey, OrderKey1106);

fn admitted_order1664(
    a: &OrderKey1106,
    b: &OrderKey1106,
    w: &mut OccurrenceWork1105,
) -> Result<std::cmp::Ordering, RelQueryError> {
    w.charge(1)?;
    match (a, b) {
        (OrderKey1106::Query(a), OrderKey1106::Query(b)) => {
            crate::differential_program::placement_order_compare1660(a, b, w)
        }
        _ => Ok(a.cmp(b)),
    }
}
fn admitted_class_order1664(
    a: &ClassOrder1106,
    b: &ClassOrder1106,
    w: &mut OccurrenceWork1105,
) -> Result<std::cmp::Ordering, RelQueryError> {
    let class = w.compare_placement_class1663(a.0.as_slice(), b.0.as_slice())?;
    if class.is_eq() {
        admitted_order1664(&a.1, &b.1, w)
    } else {
        Ok(class)
    }
}

/// Bulk issue exactly one index at a time: only that index's canonical
/// staging vector overlaps its native pages. The original holders already
/// own class/Order payloads; the retained maps retain the same aliases.
fn issue_explicit_index1664<K: Ord + Clone, V: Clone>(
    n: usize,
    entries: impl Iterator<Item = Result<(K, V), RelQueryError>>,
    already_ordered: bool,
    work: &mut OccurrenceWork1105,
    mut compare: impl FnMut(
        &K,
        &K,
        &mut OccurrenceWork1105,
    ) -> Result<std::cmp::Ordering, RelQueryError>,
) -> Result<Funded1664<K, V>, RelQueryError> {
    use RelQueryError::{
        InconsistentIncrementalDelta as Bad, OccurrenceWorkBudgetExceeded1105 as Budget,
    };
    let temp = std::alloc::Layout::array::<(K, V)>(n)
        .map_err(|_| Budget)?
        .size();
    let retained = Funded1664::<K, V>::compact_requested_layout1655(n).ok_or(Budget)?;
    let alloc = if retained == 0 {
        Default::default()
    } else {
        work.replay_backing_allocator1257()?
    };
    if already_ordered {
        work.reserve_plan_layout1253(retained)?;
        let mut map = Funded1664::try_from_sorted_stream1672(
            entries,
            n,
            alloc,
            |a, b| compare(a, b, work),
            |layout| {
                if layout == Some(retained) {
                    Ok(())
                } else {
                    Err(Bad)
                }
            },
        )?
        .ok_or(Bad)?;
        map.set_allocator1257(Default::default());
        return Ok(map);
    }
    work.reserve_plan_layout1253(temp.checked_add(retained).ok_or(Budget)?)?;
    let mut staged = Vec::new_in(cfmd_allocator::MetadataAllocation);
    staged.try_reserve_exact(n).map_err(|_| Budget)?;
    for item in entries {
        if staged.len() == n {
            return Err(Bad);
        }
        staged.push(item?);
    }
    if staged.len() != n {
        return Err(Bad);
    }
    kernel_semantics::checked_canonical_sort1307(&mut staged, |a, b| compare(&a.0, &b.0, work))?;
    let mut map = Funded1664::try_from_sorted_compact_in1642(
        staged,
        alloc,
        |a, b| compare(a, b, work),
        |layout| {
            if layout == Some(retained) {
                Ok(())
            } else {
                Err(Bad)
            }
        },
    )?
    .ok_or(Bad)?;
    map.set_allocator1257(Default::default());
    work.release_plan_layout1253(temp);
    Ok(map)
}

#[derive(Debug, Clone, Default)]
struct ExplicitOrder1106 {
    keys: Funded1664<StableRowHandle, OrderKey1106>,
    order: Funded1664<OrderKey1106, StableRowHandle>,
    class_order: Funded1664<ClassOrder1106, StableRowHandle>,
}
impl ExplicitOrder1106 {
    fn bind(
        &mut self,
        handle: StableRowHandle,
        order: OrderKey1106,
        class: &CanonicalRowKey,
    ) -> bool {
        self.keys.insert(handle, order.clone()).is_none()
            && self.order.insert(order.clone(), handle).is_none()
            && self
                .class_order
                .insert((class.clone(), order), handle)
                .is_none()
    }
    fn unbind(&mut self, handle: StableRowHandle, class: &CanonicalRowKey) -> Option<OrderKey1106> {
        let key = self.keys.remove(&handle)?;
        (self.order.remove(&key) == Some(handle)
            && self.class_order.remove(&(class.clone(), key.clone())) == Some(handle))
        .then_some(key)
    }
    fn bind_admitted1666(
        &mut self,
        handle: StableRowHandle,
        order: OrderKey1106,
        class: &CanonicalRowKey,
        work: &mut OccurrenceWork1105,
    ) -> Result<(), RelQueryError> {
        use RelQueryError::InconsistentIncrementalDelta as Bad;
        if work
            .edit_explicit_index1666(&mut self.keys, handle, Some(order.clone()), |a, b, w| {
                w.charge(1)?;
                Ok(a.cmp(b))
            })?
            .is_some()
        {
            return Err(Bad);
        }
        if work
            .edit_explicit_index1666(
                &mut self.order,
                order.clone(),
                Some(handle),
                admitted_order1664,
            )?
            .is_some()
        {
            return Err(Bad);
        }
        if work
            .edit_explicit_index1666(
                &mut self.class_order,
                (class.clone(), order),
                Some(handle),
                admitted_class_order1664,
            )?
            .is_some()
        {
            return Err(Bad);
        }
        Ok(())
    }
    fn unbind_admitted1666(
        &mut self,
        handle: StableRowHandle,
        class: &CanonicalRowKey,
        work: &mut OccurrenceWork1105,
    ) -> Result<OrderKey1106, RelQueryError> {
        use RelQueryError::InconsistentIncrementalDelta as Bad;
        let key = work
            .edit_explicit_index1666(&mut self.keys, handle, None, |a, b, w| {
                w.charge(1)?;
                Ok(a.cmp(b))
            })?
            .ok_or(Bad)?;
        if work.edit_explicit_index1666(&mut self.order, key.clone(), None, admitted_order1664)?
            != Some(handle)
        {
            return Err(Bad);
        }
        if work.edit_explicit_index1666(
            &mut self.class_order,
            (class.clone(), key.clone()),
            None,
            admitted_class_order1664,
        )? != Some(handle)
        {
            return Err(Bad);
        }
        Ok(key)
    }
    fn class_start(&self, class: &CanonicalRowKey) -> usize {
        self.class_order
            .rank_before(&(class.clone(), OrderKey1106::Minimum))
    }
    fn class_handle_at(&self, class: &CanonicalRowKey, rank: usize) -> Option<StableRowHandle> {
        let rank = self.class_start(class).checked_add(rank)?;
        let key = self.class_order.key_at_rank(rank)?;
        if &key.0 != class {
            return None;
        }
        self.class_order.get(key).copied()
    }
    fn class_rank_of(&self, class: &CanonicalRowKey, handle: StableRowHandle) -> Option<usize> {
        let order = self.keys.get(&handle)?;
        self.class_order
            .rank_of(&(class.clone(), order.clone()))?
            .checked_sub(self.class_start(class))
    }
    fn shares_root_with(&self, other: &Self) -> bool {
        self.keys.shares_root_with(&other.keys)
            && self.order.shares_root_with(&other.order)
            && self.class_order.shares_root_with(&other.class_order)
    }
    fn nodes(&self) -> usize {
        self.keys.structural_node_count()
            + self.order.structural_node_count()
            + self.class_order.structural_node_count()
    }
    fn shared_nodes(&self, other: &Self) -> usize {
        self.keys.shared_structural_node_count_with(&other.keys)
            + self.order.shared_structural_node_count_with(&other.order)
            + self
                .class_order
                .shared_structural_node_count_with(&other.class_order)
    }
}

/// One B1 order authority. The compact monotone representation uses the stable
/// identity tree as order. Explicit order owns independent cardinality and class
/// FIFO indexes; no rank cache, row copies, or scan-based recovery in an edit.
#[derive(Debug, Clone, Default)]
pub(crate) struct OrderedOccurrencePages {
    pages: Funded1664<StableRowHandle, CanonicalRowKey>,
    explicit: Option<ExplicitOrder1106>,
}
impl PartialEq for OrderedOccurrencePages {
    fn eq(&self, other: &Self) -> bool {
        self.shares_root_with(other) || (self.pages == other.pages && self.iter().eq(other.iter()))
    }
}
impl Eq for OrderedOccurrencePages {}

#[derive(Debug)]
pub(crate) struct OrderedOccurrencePagesProbe {
    pages: FundedProbe1664<StableRowHandle, CanonicalRowKey>,
    keys: FundedProbe1664<StableRowHandle, OrderKey1106>,
    order: FundedProbe1664<OrderKey1106, StableRowHandle>,
    class_order: FundedProbe1664<ClassOrder1106, StableRowHandle>,
}
impl OrderedOccurrencePagesProbe {
    pub fn total_nodes(&self) -> usize {
        self.pages.total_nodes()
            + self.keys.total_nodes()
            + self.order.total_nodes()
            + self.class_order.total_nodes()
    }
    pub fn live_nodes(&self) -> usize {
        self.pages.live_nodes()
            + self.keys.live_nodes()
            + self.order.live_nodes()
            + self.class_order.live_nodes()
    }
}

pub(crate) enum LogicalIter1106<'a> {
    Monotone(
        AllocatedOrdMapIter1257<'a, StableRowHandle, CanonicalRowKey, ReplayBackingAllocation1257>,
    ),
    Explicit(
        &'a Funded1664<StableRowHandle, CanonicalRowKey>,
        AllocatedOrdMapIter1257<'a, OrderKey1106, StableRowHandle, ReplayBackingAllocation1257>,
    ),
}
impl<'a> Iterator for LogicalIter1106<'a> {
    type Item = (&'a StableRowHandle, &'a CanonicalRowKey);
    fn next(&mut self) -> Option<Self::Item> {
        match self {
            Self::Monotone(iter) => iter.next(),
            Self::Explicit(pages, iter) => iter
                .next()
                .map(|(_, h)| (h, pages.get(h).expect("sealed order identity"))),
        }
    }
}
impl DoubleEndedIterator for LogicalIter1106<'_> {
    fn next_back(&mut self) -> Option<Self::Item> {
        match self {
            Self::Monotone(iter) => iter.next_back(),
            Self::Explicit(pages, iter) => iter
                .next_back()
                .map(|(_, h)| (h, pages.get(h).expect("sealed order identity"))),
        }
    }
}

pub(super) struct OrderedHandleLookupCursor<'a> {
    owner: Option<&'a OrderedOccurrencePages>,
    page: Option<&'a [Entry]>,
    index: usize,
}
impl<'a> OrderedHandleLookupCursor<'a> {
    pub fn new() -> Self {
        Self {
            owner: None,
            page: None,
            index: 0,
        }
    }
}
impl OrderedOccurrencePages {
    pub fn from_sorted_unique_owned(entries: Vec<Entry>) -> Option<Self> {
        let n = entries.len();
        Some(Self {
            pages: Funded1664::from_sorted_compact_stream1655(
                entries.into_iter(),
                n,
                Default::default(),
            )?,
            explicit: None,
        })
    }
    pub(super) fn identity_observed_layout1683(
        &self,
        credit: &crate::CoveredPreviewBudget1252,
    ) -> usize {
        self.pages
            .audit_requested_owners1665(&mut std::collections::BTreeSet::new(), |a| {
                a.0.issued_by1665(credit)
            })
    }
    pub(super) fn cold_identity_page_layout1359(n: usize) -> Option<(usize, usize)> {
        Funded1664::<StableRowHandle, CanonicalRowKey>::compact_requested_layout1655(n)
            .map(|layout| (layout, layout))
    }
    pub(super) fn from_cold_identity_pages1683(
        entries: Vec<Entry>,
        work: &mut OccurrenceWork1105,
    ) -> Result<Self, RelQueryError> {
        let n = entries.len();
        let alloc = if n == 0 {
            Default::default()
        } else {
            work.replay_backing_allocator1257()?
        };
        let mut pages = Funded1664::from_sorted_compact_stream1655(entries.into_iter(), n, alloc)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        pages.set_allocator1257(Default::default());
        Ok(Self {
            pages,
            explicit: None,
        })
    }
    pub(super) fn identity_page_requested_layout1359(&self) -> usize {
        self.pages.estimated_heap_bytes()
    }
    pub fn len(&self) -> usize {
        self.pages.len()
    }
    pub fn iter(&self) -> LogicalIter1106<'_> {
        match &self.explicit {
            Some(order) => LogicalIter1106::Explicit(&self.pages, order.order.iter()),
            None => LogicalIter1106::Monotone(self.pages.iter()),
        }
    }
    pub fn values(&self) -> impl Iterator<Item = &CanonicalRowKey> + '_ {
        self.iter().map(|(_, key)| key)
    }
    pub fn get(&self, handle: &StableRowHandle) -> Option<&CanonicalRowKey> {
        self.pages.get(handle)
    }
    pub fn is_explicit1106(&self) -> bool {
        self.explicit.is_some()
    }
    pub fn identity_iter1106(
        &self,
    ) -> impl Iterator<Item = (&StableRowHandle, &CanonicalRowKey)> + '_ {
        self.pages.iter()
    }
    pub fn recovered_order1106(&mut self, handles: &[StableRowHandle]) -> bool {
        if handles.len() != self.len() {
            return false;
        }
        if handles
            .iter()
            .copied()
            .eq(self.pages.iter().map(|(h, _)| *h))
        {
            self.explicit = None;
            return true;
        }
        self.install_order1106(
            handles
                .iter()
                .copied()
                .enumerate()
                .map(|(rank, h)| (h, OrderKey1106::Recovered(rank))),
        )
    }

    /// The cold source has an already checked raw FIFO. Issue native B1
    /// order and class-order by exact bulk builders, preserving one retained
    /// owner per map and a single scratch roster at any point in time.
    pub fn recovered_order_cold1351(
        &mut self,
        handles: &[StableRowHandle],
        work: &mut crate::OccurrenceWork1105,
    ) -> Result<(), crate::RelQueryError> {
        use crate::RelQueryError::{
            InconsistentIncrementalDelta as Bad, OccurrenceWorkBudgetExceeded1105 as Budget,
        };
        use std::alloc::Layout;
        let n = handles.len();
        if n != self.len() || self.explicit.is_some() {
            return Err(Bad);
        }
        if handles
            .iter()
            .copied()
            .eq(self.pages.iter().map(|(h, _)| *h))
        {
            return Ok(());
        }
        if self
            .pages
            .iter()
            .map(|(h, _)| h.slot)
            .zip(self.pages.iter().skip(1).map(|(h, _)| h.slot))
            .any(|(a, b)| a >= b)
        {
            return Err(Bad);
        }
        let mut keys = Vec::new();
        let key_staging = Layout::array::<(StableRowHandle, OrderKey1106)>(n)
            .map_err(|_| Budget)?
            .size();
        let key_retained =
            Funded1664::<StableRowHandle, OrderKey1106>::compact_requested_layout1655(n)
                .ok_or(Budget)?;
        let key_total = key_staging.checked_add(key_retained).ok_or(Budget)?;
        work.reserve_native_cold_layout1348(key_total)?;
        keys.try_reserve_exact(n).map_err(|_| Budget)?;
        keys.extend(
            handles
                .iter()
                .copied()
                .enumerate()
                .map(|(i, h)| (h, OrderKey1106::Recovered(i))),
        );
        work.sort_native_cold_fixed_index1421(&mut keys, |e| e.0)?;
        if !keys
            .iter()
            .map(|(h, _)| *h)
            .eq(self.pages.iter().map(|(h, _)| *h))
        {
            return Err(Bad);
        }
        let keys =
            Funded1664::from_sorted_compact_stream1655(keys.into_iter(), n, Default::default())
                .ok_or(Bad)?;
        if keys.estimated_heap_bytes() != key_retained {
            return Err(Bad);
        }
        work.retain_native_cold_placement1349(key_total, key_retained)?;

        let order_retained =
            Funded1664::<OrderKey1106, StableRowHandle>::compact_requested_layout1655(n)
                .ok_or(Budget)?;
        work.reserve_native_cold_layout1348(order_retained)?;
        let order = Funded1664::from_sorted_compact_stream1655(
            handles
                .iter()
                .copied()
                .enumerate()
                .map(|(i, h)| (OrderKey1106::Recovered(i), h)),
            n,
            Default::default(),
        )
        .ok_or(Bad)?;
        if order.estimated_heap_bytes() != order_retained {
            return Err(Bad);
        }
        work.retain_native_cold_placement1349(order_retained, order_retained)?;

        let class_staging = Layout::array::<(ClassOrder1106, StableRowHandle)>(n)
            .map_err(|_| Budget)?
            .size();
        let class_retained =
            Funded1664::<ClassOrder1106, StableRowHandle>::compact_requested_layout1655(n)
                .ok_or(Budget)?;
        let class_total = class_staging.checked_add(class_retained).ok_or(Budget)?;
        work.reserve_native_cold_layout1348(class_total)?;
        let mut classes = Vec::<(ClassOrder1106, StableRowHandle)>::new();
        classes.try_reserve_exact(n).map_err(|_| Budget)?;
        for (i, &h) in handles.iter().enumerate() {
            let class = self.pages.get(&h).ok_or(Bad)?;
            classes.push(((class.clone(), OrderKey1106::Recovered(i)), h));
        }
        let height = (usize::BITS - n.leading_zeros()) as usize;
        let mut probes = n
            .checked_mul(height + 1)
            .and_then(|n| n.checked_mul(5))
            .ok_or(Budget)?;
        let mut cmp = |(a, order_a): &ClassOrder1106, (b, order_b): &ClassOrder1106| {
            probes = probes.checked_sub(1).ok_or(Budget)?;
            for (x, y) in a.iter().zip(b.iter()) {
                let order = work.cold_compare_eq1307(
                    x,
                    y,
                    kernel_semantics::canonical_eq_key_work_estimate(y),
                )?;
                if order.is_ne() {
                    return Ok(order);
                }
            }
            Ok::<_, crate::RelQueryError>(a.len().cmp(&b.len()).then_with(|| order_a.cmp(order_b)))
        };
        kernel_semantics::checked_canonical_sort1307(&mut classes, |(a, _), (b, _)| cmp(a, b))?;
        let class_order = Funded1664::try_from_sorted_compact_in1642(
            classes,
            Default::default(),
            cmp,
            |actual| {
                if actual == Some(class_retained) {
                    Ok(())
                } else {
                    Err(Bad)
                }
            },
        )?
        .ok_or(Bad)?;
        if class_order.estimated_heap_bytes() != class_retained {
            return Err(Bad);
        }
        work.retain_native_cold_placement1349(class_total, class_retained)?;
        self.explicit = Some(ExplicitOrder1106 {
            keys,
            order,
            class_order,
        });
        Ok(())
    }
    /// A unary projection is a subsequence of its source, not of its handles.
    pub fn inherit_source_order1109(&mut self, source: &Self) -> bool {
        let Some(source_order) = &source.explicit else {
            return self.explicit.is_none();
        };
        let mut order = ExplicitOrder1106::default();
        for (h, class) in self.pages.iter() {
            let Some(key) = source_order.keys.get(h) else {
                return false;
            };
            if !order.bind(*h, key.clone(), class) {
                return false;
            }
        }
        self.explicit = Some(order);
        true
    }

    /// Restore the source key of a hidden occurrence; later births append.
    pub fn restore_source_birth_order1109(
        &mut self,
        source: &Self,
        births: &[StableRowHandle],
        source_frontier: usize,
    ) -> bool {
        let Some(source_order) = &source.explicit else {
            return self.explicit.is_none();
        };
        let Some(mut order) = self.explicit.clone() else {
            return false;
        };
        for h in births {
            if h.slot >= source_frontier {
                continue;
            }
            let Some(class) = self.pages.get(h) else {
                return false;
            };
            let Some(key) = source_order.keys.get(h) else {
                return false;
            };
            if order.unbind(*h, class).is_none() || !order.bind(*h, key.clone(), class) {
                return false;
            }
        }
        self.explicit = Some(order);
        true
    }
    pub fn query_order1106(
        &mut self,
        entries: impl IntoIterator<Item = (StableRowHandle, RetainedOrder1295)>,
    ) -> bool {
        self.install_order1106(
            entries
                .into_iter()
                .map(|(h, k)| (h, OrderKey1106::Query(k))),
        )
    }
    fn install_order1106(
        &mut self,
        entries: impl IntoIterator<Item = (StableRowHandle, OrderKey1106)>,
    ) -> bool {
        if self
            .pages
            .iter()
            .map(|(h, _)| h.slot)
            .zip(self.pages.iter().skip(1).map(|(h, _)| h.slot))
            .any(|(a, b)| a >= b)
        {
            return false;
        }
        let mut next = ExplicitOrder1106::default();
        for (h, k) in entries {
            let Some(class) = self.pages.get(&h) else {
                return false;
            };
            if !next.bind(h, k, class) {
                return false;
            }
        }
        if next.keys.len() != self.len() {
            return false;
        }
        self.explicit = Some(next);
        true
    }
    pub(super) fn query_order_admitted1664<I>(
        &mut self,
        entries: impl Fn() -> I,
        work: &mut OccurrenceWork1105,
    ) -> Result<(), RelQueryError>
    where
        I: Iterator<Item = (StableRowHandle, RetainedOrder1295)>,
    {
        use RelQueryError::InconsistentIncrementalDelta as Bad;
        let n = self.pages.len();
        if self
            .pages
            .iter()
            .map(|(h, _)| h.slot)
            .zip(self.pages.iter().skip(1).map(|(h, _)| h.slot))
            .any(|(a, b)| a >= b)
        {
            return Err(Bad);
        }
        let keys = issue_explicit_index1664(
            n,
            entries().map(|(h, key)| Ok((h, OrderKey1106::Query(key)))),
            false,
            work,
            |a, b, w| {
                w.charge(1)?;
                Ok(a.cmp(b))
            },
        )?;
        if !keys.keys().eq(self.pages.keys()) {
            return Err(Bad);
        }
        let order = issue_explicit_index1664(
            n,
            entries().map(|(h, k)| Ok((OrderKey1106::Query(k), h))),
            true,
            work,
            admitted_order1664,
        )?;
        let classes = entries().map(|(h, key)| {
            self.pages
                .get(&h)
                .cloned()
                .map(|class| ((class, OrderKey1106::Query(key)), h))
                .ok_or(Bad)
        });
        let class_order =
            issue_explicit_index1664(n, classes, false, work, admitted_class_order1664)?;
        self.explicit = Some(ExplicitOrder1106 {
            keys,
            order,
            class_order,
        });
        Ok(())
    }
    /// Apply a batch of order-key changes simultaneously. Moving one identity
    /// never changes another identity's key, even across large rank shifts.
    pub(super) fn query_order_index_requested1671(
        &self,
        credit: &crate::CoveredPreviewBudget1252,
    ) -> usize {
        let Some(order) = &self.explicit else {
            return 0;
        };
        let mut seen = std::collections::BTreeSet::new();
        order
            .keys
            .audit_requested_owners1665(&mut seen, |a| a.0.issued_by1665(credit))
            + order
                .order
                .audit_requested_owners1665(&mut seen, |a| a.0.issued_by1665(credit))
            + order
                .class_order
                .audit_requested_owners1665(&mut seen, |a| a.0.issued_by1665(credit))
    }
    pub fn query_order_resident_layout1311(
        &self,
        target: &crate::CoveredPreviewBudget1252,
    ) -> usize {
        let Some(order) = &self.explicit else {
            return 0;
        };
        let (mut nodes, mut funds) = (
            std::collections::BTreeSet::new(),
            std::collections::BTreeSet::new(),
        );
        order
            .keys
            .values()
            .filter_map(|key| match key {
                OrderKey1106::Query(key) => Some(key),
                _ => None,
            })
            .map(|key| key.resident_layout1311(target, &mut nodes, &mut funds))
            .sum()
    }
    pub fn patch_query_order1106(
        &mut self,
        edits: &[(StableRowHandle, RetainedOrder1295)],
    ) -> bool {
        let Some(mut next) = self.explicit.clone() else {
            return false;
        };
        for (h, _) in edits {
            let Some(class) = self.pages.get(h) else {
                return false;
            };
            if next.unbind(*h, class).is_none() {
                return false;
            }
        }
        for (h, k) in edits {
            if !next.bind(
                *h,
                OrderKey1106::Query(k.clone()),
                self.pages.get(h).expect("checked identity"),
            ) {
                return false;
            }
        }
        self.explicit = Some(next);
        true
    }
    pub(super) fn patch_query_order_admitted1666(
        &mut self,
        edits: &[(StableRowHandle, RetainedOrder1295)],
        work: &mut OccurrenceWork1105,
    ) -> Result<(), RelQueryError> {
        use RelQueryError::InconsistentIncrementalDelta as Bad;
        let mut next = self.explicit.clone().ok_or(Bad)?;
        for (h, _) in edits {
            let Some((_, class)) = self.pages.try_get_by1276(|candidate| {
                work.charge(1)?;
                Ok::<_, RelQueryError>(candidate.cmp(h))
            })?
            else {
                return Err(Bad);
            };
            next.unbind_admitted1666(*h, class, work)?;
        }
        for (h, k) in edits {
            let Some((_, class)) = self.pages.try_get_by1276(|candidate| {
                work.charge(1)?;
                Ok::<_, RelQueryError>(candidate.cmp(h))
            })?
            else {
                return Err(Bad);
            };
            next.bind_admitted1666(*h, OrderKey1106::Query(k.clone()), class, work)?;
        }
        self.explicit = Some(next);
        Ok(())
    }
    /// Join the net class rewrite with the final Order labels by handle.
    /// Each old (handle,class,order) owner is detached once; all old labels
    /// retire before any new label is installed, so a valid swap is atomic.
    pub(super) fn patch_graph_classes_and_order1675(
        &mut self,
        changes: &[(
            StableRowHandle,
            (Option<CanonicalRowKey>, Option<CanonicalRowKey>),
        )],
        labels: &[(StableRowHandle, RetainedOrder1295)],
        work: &mut OccurrenceWork1105,
    ) -> Result<(), RelQueryError> {
        use RelQueryError::{
            InconsistentIncrementalDelta as Bad, OccurrenceWorkBudgetExceeded1105 as Budget,
        };
        type Bind = (StableRowHandle, CanonicalRowKey, OrderKey1106);
        for id_ordered in [
            changes.windows(2).all(|p| p[0].0 < p[1].0),
            labels.windows(2).all(|p| p[0].0 < p[1].0),
        ] {
            if !id_ordered {
                return Err(Bad);
            }
        }
        let mut next = self.explicit.clone().ok_or(Bad)?;
        let mut pages = self.pages.clone();
        let total = changes.len().checked_add(labels.len()).ok_or(Budget)?;
        let reserve = std::alloc::Layout::array::<Bind>(total)
            .map_err(|_| Budget)?
            .size();
        work.reserve_plan_layout1253(reserve)?;
        let mut bindings = Vec::new_in(cfmd_allocator::MetadataAllocation);
        bindings.try_reserve_exact(total).map_err(|_| Budget)?;
        let mut a = changes.iter().peekable();
        let mut b = labels.iter().peekable();
        while let Some(h) = a
            .peek()
            .map(|p| p.0)
            .into_iter()
            .chain(b.peek().map(|p| p.0))
            .min()
        {
            work.charge(1)?;
            let ch = a.next_if(|p| p.0 == h);
            let label = b.next_if(|p| p.0 == h);
            let old = self
                .pages
                .try_get_by1276(|candidate| {
                    work.charge(1)?;
                    Ok::<_, RelQueryError>(candidate.cmp(&h))
                })?
                .map(|(_, key)| key);
            let (wanted, class_changed) = if let Some((_, (expected, wanted))) = ch {
                match (old, expected) {
                    (Some(actual), Some(expected))
                        if work
                            .compare_placement_class1663(actual.as_slice(), expected.as_slice())?
                            .is_eq() => {}
                    (None, None) => {}
                    _ => return Err(Bad),
                }
                let class_changed = match (old, wanted) {
                    (Some(old), Some(wanted)) => work
                        .compare_placement_class1663(old.as_slice(), wanted.as_slice())?
                        .is_ne(),
                    (None, None) => false,
                    _ => true,
                };
                (wanted.as_ref(), class_changed)
            } else {
                (old, false)
            };
            if label.is_some() && wanted.is_none() {
                return Err(Bad);
            }
            if !class_changed && label.is_none() {
                continue;
            }
            if class_changed {
                let prior =
                    work.edit_explicit_index1666(&mut pages, h, wanted.cloned(), |a, b, w| {
                        w.charge(1)?;
                        Ok(a.cmp(b))
                    })?;
                if prior.is_some() != old.is_some() {
                    return Err(Bad);
                }
            }
            let former = old
                .map(|key| next.unbind_admitted1666(h, key, work))
                .transpose()?;
            if let Some(key) = wanted {
                let order = label
                    .map(|(_, k)| OrderKey1106::Query(k.clone()))
                    .or(former)
                    .unwrap_or(OrderKey1106::Append(h));
                bindings.push((h, key.clone(), order));
            }
        }
        for (h, key, order) in bindings {
            next.bind_admitted1666(h, order, &key, work)?;
        }
        work.release_plan_layout1253(reserve);
        self.pages = pages;
        self.explicit = Some(next);
        Ok(())
    }
    pub fn explicit_class_handle1106(
        &self,
        class: &CanonicalRowKey,
        rank: usize,
    ) -> Option<StableRowHandle> {
        self.explicit.as_ref()?.class_handle_at(class, rank)
    }
    pub fn explicit_class_rank1125(
        &self,
        class: &CanonicalRowKey,
        handle: StableRowHandle,
    ) -> Option<usize> {
        self.explicit.as_ref()?.class_rank_of(class, handle)
    }
    pub fn explicit_class_iter1106<'a>(
        &'a self,
        class: &CanonicalRowKey,
    ) -> Option<impl Iterator<Item = StableRowHandle> + 'a + use<'a>> {
        let order = self.explicit.as_ref()?;
        let start = order.class_start(class);
        let class = class.clone();
        Some(
            order
                .class_order
                .iter_from_rank1103(start)
                .take_while(move |((key, _), _)| key == &class)
                .map(|(_, h)| *h),
        )
    }
    pub(super) fn get_with_cursor<'a>(
        &'a self,
        handle: &StableRowHandle,
        cursor: &mut OrderedHandleLookupCursor<'a>,
    ) -> Option<&'a CanonicalRowKey> {
        if !cursor.owner.is_some_and(|owner| std::ptr::eq(owner, self)) {
            cursor.owner = Some(self);
            cursor.page = None;
            cursor.index = 0;
        }
        let page = match cursor.page {
            Some(page) if &page.first()?.0 <= handle && handle <= &page.last()?.0 => page,
            _ => {
                let page = self.pages.leaf_entries1101(handle)?;
                cursor.page = Some(page);
                cursor.index = 0;
                page
            }
        };
        if page
            .get(cursor.index)
            .is_some_and(|(candidate, _)| candidate == handle)
        {
            return Some(&page[cursor.index].1);
        }
        if page
            .get(cursor.index + 1)
            .is_some_and(|(candidate, _)| candidate == handle)
        {
            cursor.index += 1;
            return Some(&page[cursor.index].1);
        }
        let index = page.binary_search_by_key(handle, |(h, _)| *h).ok()?;
        cursor.index = index;
        Some(&page[index].1)
    }
    pub fn contains_key(&self, handle: &StableRowHandle) -> bool {
        self.pages.contains_key(handle)
    }
    pub fn handle_at_rank(&self, rank: usize) -> Option<StableRowHandle> {
        match &self.explicit {
            Some(order) => order
                .order
                .key_at_rank(rank)
                .and_then(|key| order.order.get(key))
                .copied(),
            None => self.pages.key_at_rank(rank).copied(),
        }
    }
    pub(super) fn rank_of_admitted1660(
        &self,
        handle: StableRowHandle,
        work: &mut crate::OccurrenceWork1105,
    ) -> Result<Option<usize>, crate::RelQueryError> {
        fn cmp(
            a: &OrderKey1106,
            b: &OrderKey1106,
            w: &mut crate::OccurrenceWork1105,
        ) -> Result<std::cmp::Ordering, crate::RelQueryError> {
            w.charge(1)?;
            match (a, b) {
                (OrderKey1106::Query(a), OrderKey1106::Query(b)) => {
                    crate::differential_program::placement_order_compare1660(a, b, w)
                }
                _ => Ok(a.cmp(b)),
            }
        }
        let step = |work: &mut crate::OccurrenceWork1105| work.charge(1);
        let handle_cmp = |work: &mut crate::OccurrenceWork1105, candidate: &StableRowHandle| {
            work.charge(1)?;
            Ok::<_, crate::RelQueryError>(candidate.cmp(&handle))
        };
        if let Some(order) = &self.explicit {
            let Some((_, key)) = order
                .keys
                .try_get_by1276(|candidate| handle_cmp(work, candidate))?
            else {
                return Ok(None);
            };
            let entry = order.order.try_rank_entry1660(
                work,
                |work, candidate| cmp(candidate, key, work),
                step,
            )?;
            Ok(entry.and_then(|(rank, _, actual)| (*actual == handle).then_some(rank)))
        } else {
            Ok(self
                .pages
                .try_rank_entry1660(work, handle_cmp, step)?
                .map(|(rank, _, _)| rank))
        }
    }
    pub(super) fn handle_at_rank_admitted1660(
        &self,
        rank: usize,
        work: &mut crate::OccurrenceWork1105,
    ) -> Result<Option<StableRowHandle>, crate::RelQueryError> {
        if let Some(order) = &self.explicit {
            Ok(order
                .order
                .try_entry_at_rank1660(rank, || work.charge(1))?
                .map(|(_, h)| *h))
        } else {
            Ok(self
                .pages
                .try_entry_at_rank1660(rank, || work.charge(1))?
                .map(|(h, _)| *h))
        }
    }
    pub fn rank_of(&self, handle: &StableRowHandle) -> Option<usize> {
        match &self.explicit {
            Some(order) => order.order.rank_of(order.keys.get(handle)?),
            None => self.pages.rank_of(handle),
        }
    }
    pub fn insert(
        &mut self,
        handle: StableRowHandle,
        key: CanonicalRowKey,
    ) -> Option<CanonicalRowKey> {
        if self.explicit.is_none() {
            return self.pages.insert(handle, key);
        }
        let before = self.pages.get(&handle).cloned();
        assert!(self.patch_sorted_unique_owned(&[(handle, Some(key))]));
        before
    }
    pub fn remove(&mut self, handle: &StableRowHandle) -> Option<CanonicalRowKey> {
        if self.explicit.is_none() {
            return self.pages.remove(handle);
        }
        let before = self.pages.get(handle).cloned()?;
        assert!(self.patch_sorted_unique_owned(&[(*handle, None)]));
        Some(before)
    }
    pub fn patch_sorted_unique_owned(
        &mut self,
        changes: &[(StableRowHandle, Option<CanonicalRowKey>)],
    ) -> bool {
        self.try_patch_sorted_by(changes, |_, _, next| Ok::<_, ()>(next.clone()))
            .unwrap_or(false)
    }
    pub fn try_patch_sorted_by<D, E>(
        &mut self,
        changes: &[(StableRowHandle, D)],
        mut resolve: impl FnMut(
            &StableRowHandle,
            Option<&CanonicalRowKey>,
            &D,
        ) -> Result<Option<CanonicalRowKey>, E>,
    ) -> Result<bool, E> {
        if self.explicit.is_none() {
            return self.pages.try_patch_sorted_by(changes, resolve);
        }
        let mut pages = self.pages.clone();
        let mut order = self.explicit.clone().expect("explicit authority");
        let mut edits = Vec::with_capacity_in(changes.len(), cfmd_allocator::MetadataAllocation);
        let admitted = pages.try_patch_sorted_by(changes, |h, old, change| {
            let new = resolve(h, old, change)?;
            if old != new.as_ref() {
                edits.push((*h, old.cloned(), new.clone()));
            }
            Ok(new)
        })?;
        if !admitted {
            return Ok(false);
        }
        for (h, old, new) in edits {
            let key = match old {
                Some(old) => match order.unbind(h, &old) {
                    Some(key) => key,
                    None => return Ok(false),
                },
                None => OrderKey1106::Append(h),
            };
            if let Some(class) = new {
                if !order.bind(h, key, &class) {
                    return Ok(false);
                }
            }
        }
        self.pages = pages;
        self.explicit = Some(order);
        Ok(true)
    }
    /// Source ranks refer to the immutable predecessor, never a partial edit.
    pub fn patch_source_bound_with_positions(
        &mut self,
        changes: &[(
            StableRowHandle,
            (Option<&CanonicalRowKey>, Option<&CanonicalRowKey>),
        )],
    ) -> Option<Vec<usize>> {
        if changes.is_empty() {
            return Some(Vec::new());
        }
        let source = self.clone();
        let mut ranks = Vec::new();
        let admitted = self
            .try_patch_sorted_by(changes, |handle, old, (expected, replacement)| {
                match (*expected, *replacement, old) {
                    (Some(expected), None, Some(old)) if expected == old => {
                        ranks.push(source.rank_of(handle).ok_or(())?);
                        Ok(None)
                    }
                    (None, Some(key), None) => Ok(Some(key.clone())),
                    _ => Err(()),
                }
            })
            .ok()?;
        ranks.sort_unstable();
        admitted.then_some(ranks)
    }
    pub fn append_disjoint_sorted_suffix(&mut self, suffix: Vec<Entry>) -> bool {
        self.append_disjoint_sorted_suffix_in1061(suffix)
    }
    pub fn append_disjoint_sorted_suffix_in1061<A: std::alloc::Allocator>(
        &mut self,
        suffix: Vec<Entry, A>,
    ) -> bool {
        let _phase = cfmd_allocator::AllocationPhase::start("b11061_ordered_suffix_pages");
        if let Some(mut order) = self.explicit.clone() {
            for (h, class) in &suffix {
                if !order.bind(*h, OrderKey1106::Append(*h), class) {
                    return false;
                }
            }
            if !self.pages.append_disjoint_sorted_suffix_in1059(suffix) {
                return false;
            }
            self.explicit = Some(order);
            true
        } else {
            self.pages.append_disjoint_sorted_suffix_in1059(suffix)
        }
    }
    pub fn shares_root_with(&self, other: &Self) -> bool {
        self.pages.shares_root_with(&other.pages)
            && match (&self.explicit, &other.explicit) {
                (None, None) => true,
                (Some(a), Some(b)) => a.shares_root_with(b),
                _ => false,
            }
    }
    pub fn structural_node_count(&self) -> usize {
        self.pages.structural_node_count()
            + self.explicit.as_ref().map_or(0, ExplicitOrder1106::nodes)
    }
    pub fn shared_structural_node_count_with(&self, other: &Self) -> usize {
        self.pages.shared_structural_node_count_with(&other.pages)
            + self
                .explicit
                .as_ref()
                .zip(other.explicit.as_ref())
                .map_or(0, |(a, b)| a.shared_nodes(b))
    }
    pub fn unique_storage_probe_against(&self, other: &Self) -> OrderedOccurrencePagesProbe {
        let empty = ExplicitOrder1106::default();
        let a = self.explicit.as_ref().unwrap_or(&empty);
        let b = other.explicit.as_ref().unwrap_or(&empty);
        OrderedOccurrencePagesProbe {
            pages: self.pages.unique_storage_probe_against(&other.pages),
            keys: a.keys.unique_storage_probe_against(&b.keys),
            order: a.order.unique_storage_probe_against(&b.order),
            class_order: a.class_order.unique_storage_probe_against(&b.class_order),
        }
    }
}
impl<'a> IntoIterator for &'a OrderedOccurrencePages {
    type Item = (&'a StableRowHandle, &'a CanonicalRowKey);
    type IntoIter = LogicalIter1106<'a>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kernel_semantics::CanonicalEqKey;
    use std::collections::BTreeMap;

    fn key(value: i64) -> CanonicalRowKey {
        [CanonicalEqKey::I64(value)].into()
    }

    fn verify(
        actual: &OrderedOccurrencePages,
        expected: &BTreeMap<StableRowHandle, CanonicalRowKey>,
    ) {
        assert_eq!(actual.len(), expected.len());
        assert!(actual.iter().eq(expected.iter()));
        let mut cursor = OrderedHandleLookupCursor::new();
        for (rank, (handle, value)) in expected.iter().enumerate() {
            assert_eq!(actual.get_with_cursor(handle, &mut cursor), Some(value));
            assert_eq!(actual.get(handle), Some(value));
            assert_eq!(actual.rank_of(handle), Some(rank));
        }
    }

    #[test]
    fn cont317_root_coherent_fold_matches_source_ranks_and_immutable_oracle() {
        let source = (0..1_024)
            .map(|i| {
                (
                    StableRowHandle {
                        slot: i * 3,
                        generation: (i % 5) as u64 + 1,
                    },
                    key((i % 17) as i64),
                )
            })
            .collect::<Vec<_>>();
        let source_oracle = source.iter().cloned().collect::<BTreeMap<_, _>>();
        let original = OrderedOccurrencePages::from_sorted_unique_owned(source).unwrap();
        for warmed in [false, true] {
            let mut current = original.clone();
            if warmed {
                assert_eq!(
                    current.rank_of(&StableRowHandle {
                        slot: 0,
                        generation: 1
                    }),
                    Some(0)
                );
            }
            let mut expected = source_oracle.clone();
            let removed = [0_usize, 255, 300, 511, 995];
            let removed_edits = removed
                .iter()
                .map(|&i| {
                    let handle = StableRowHandle {
                        slot: i * 3,
                        generation: (i % 5) as u64 + 1,
                    };
                    (handle, (Some(expected.get(&handle).unwrap()), None))
                })
                .collect::<Vec<_>>();
            let fresh = (0..7)
                .map(|i| {
                    (
                        StableRowHandle {
                            slot: 3_072 + i * 3,
                            generation: 100 + i as u64,
                        },
                        key(-(i as i64) - 1),
                    )
                })
                .collect::<Vec<_>>();
            let mut edits = removed_edits;
            edits.extend(
                fresh
                    .iter()
                    .map(|(handle, value)| (*handle, (None, Some(value)))),
            );
            let positions = current.patch_source_bound_with_positions(&edits).unwrap();
            assert_eq!(positions, removed);
            for &i in &removed {
                expected.remove(&StableRowHandle {
                    slot: i * 3,
                    generation: (i % 5) as u64 + 1,
                });
            }
            for (handle, value) in &fresh {
                expected.insert(*handle, value.clone());
            }
            verify(&current, &expected);
            verify(&original, &source_oracle);
            for &i in &removed {
                let handle = StableRowHandle {
                    slot: i * 3,
                    generation: (i % 5) as u64 + 1,
                };
                let stale = [(handle, (Some(source_oracle.get(&handle).unwrap()), None))];
                let retained = current.clone();
                assert!(current.patch_source_bound_with_positions(&stale).is_none());
                assert_eq!(current, retained);
            }
        }
    }

    #[test]
    fn cont317_root_coherent_fold_fails_atomically_on_bad_key_generation_or_duplicates() {
        let input = (0..520)
            .map(|i| {
                (
                    StableRowHandle {
                        slot: i,
                        generation: 7,
                    },
                    key(i as i64),
                )
            })
            .collect::<Vec<_>>();
        let original = OrderedOccurrencePages::from_sorted_unique_owned(input).unwrap();
        let wrong = key(-100);
        let new_key = key(1000);
        let old = key(2);
        let key_300 = key(300);
        let valid_first = (
            StableRowHandle {
                slot: 2,
                generation: 7,
            },
            (Some(&old), None),
        );
        let bad_edits = vec![
            vec![
                valid_first,
                (
                    StableRowHandle {
                        slot: 300,
                        generation: 7,
                    },
                    (Some(&wrong), None),
                ),
            ],
            vec![
                valid_first,
                (
                    StableRowHandle {
                        slot: 300,
                        generation: 8,
                    },
                    (Some(&key_300), None),
                ),
            ],
            vec![
                valid_first,
                (
                    StableRowHandle {
                        slot: 300,
                        generation: 7,
                    },
                    (None, Some(&new_key)),
                ),
            ],
            vec![valid_first, valid_first],
        ];
        for bad in bad_edits {
            let mut current = original.clone();
            assert!(current.patch_source_bound_with_positions(&bad).is_none());
            assert_eq!(current, original);
            assert!(current.shares_root_with(&original));
        }
        let mut current = original.clone();
        let overlapping_append = [
            valid_first,
            (
                StableRowHandle {
                    slot: 400,
                    generation: 7,
                },
                (None, Some(&new_key)),
            ),
        ];
        assert!(
            current
                .patch_source_bound_with_positions(&overlapping_append)
                .is_none()
        );
        assert_eq!(current, original);
    }

    #[test]
    fn sparse_slots_generations_and_persistent_roots() {
        let original = (0..1_024)
            .map(|i| {
                (
                    StableRowHandle {
                        slot: i * 1_024,
                        generation: (i % 3) as u64,
                    },
                    key(i as i64),
                )
            })
            .collect::<Vec<_>>();
        let mut expected = original.iter().cloned().collect::<BTreeMap<_, _>>();
        let mut actual = OrderedOccurrencePages::from_sorted_unique_owned(original).unwrap();
        let retained = actual.clone();
        let retained_expected = expected.clone();
        for i in 0..192 {
            let slot = (i % 192) * 1_024;
            let old = StableRowHandle {
                slot,
                generation: (i % 3) as u64,
            };
            let new = StableRowHandle {
                slot,
                generation: 100 + i as u64,
            };
            let old_value = expected.remove(&old);
            assert_eq!(actual.remove(&old), old_value);
            let new_value = key(-(i as i64) - 1);
            assert_eq!(actual.insert(new, new_value.clone()), None);
            expected.insert(new, new_value);
            assert!(actual.get(&old).is_none());
            if i % 24 == 0 {
                verify(&actual, &expected);
                verify(&retained, &retained_expected);
            }
        }
        verify(&actual, &expected);
        verify(&retained, &retained_expected);
    }

    #[test]
    fn multi_page_patch_rolls_back_on_resolution_failure() {
        let source = (0..512)
            .map(|i| {
                (
                    StableRowHandle {
                        slot: i,
                        generation: 1,
                    },
                    key(i as i64),
                )
            })
            .collect::<Vec<_>>();
        let mut actual = OrderedOccurrencePages::from_sorted_unique_owned(source).unwrap();
        let original = actual.clone();
        let changes = [
            (
                StableRowHandle {
                    slot: 2,
                    generation: 1,
                },
                0,
            ),
            (
                StableRowHandle {
                    slot: 300,
                    generation: 1,
                },
                1,
            ),
        ];
        let result = actual.try_patch_sorted_by(&changes, |_, _, change| {
            if *change == 1 {
                Err(())
            } else {
                Ok(Some(key(-1)))
            }
        });
        assert_eq!(result, Err(()));
        assert_eq!(actual, original);
        assert!(actual.shares_root_with(&original));
        assert!(!actual.patch_sorted_unique_owned(&[
            (
                StableRowHandle {
                    slot: 300,
                    generation: 1
                },
                None
            ),
            (
                StableRowHandle {
                    slot: 2,
                    generation: 1
                },
                None
            ),
        ]));
        assert_eq!(actual, original);
    }
    #[test]
    fn bulk_monotone_append_preserves_pinned_source_sparse_generations_and_rejection() {
        let first = (0..253)
            .map(|i| {
                (
                    StableRowHandle {
                        slot: i,
                        generation: 1,
                    },
                    key(i as i64),
                )
            })
            .collect::<Vec<_>>();
        let mut index = OrderedOccurrencePages::from_sorted_unique_owned(first.clone()).unwrap();
        let old = index.clone();
        let suffix = (253..100_000)
            .map(|i| {
                (
                    StableRowHandle {
                        slot: i,
                        generation: 2,
                    },
                    key(i as i64),
                )
            })
            .collect::<Vec<_>>();
        assert!(index.append_disjoint_sorted_suffix(suffix));
        let expected = (0..100_000)
            .map(|i| {
                (
                    StableRowHandle {
                        slot: i,
                        generation: if i < 253 { 1 } else { 2 },
                    },
                    key(i as i64),
                )
            })
            .collect::<BTreeMap<_, _>>();
        verify(&index, &expected);
        verify(&old, &first.into_iter().collect());
        assert!(!index.shares_root_with(&old));
        let frozen = index.clone();
        assert!(!index.append_disjoint_sorted_suffix(vec![
            (
                StableRowHandle {
                    slot: 100_001,
                    generation: 0
                },
                key(1)
            ),
            (
                StableRowHandle {
                    slot: 100_001,
                    generation: 0
                },
                key(2)
            ),
        ]));
        assert_eq!(index, frozen);
        assert!(!index.append_disjoint_sorted_suffix(vec![(
            StableRowHandle {
                slot: 10,
                generation: 99
            },
            key(10)
        ),]));
        assert_eq!(index, frozen);
        // Sparse page IDs, and same rightmost page during subsequent append.
        assert!(index.append_disjoint_sorted_suffix(vec![
            (
                StableRowHandle {
                    slot: 1_000_001,
                    generation: 7
                },
                key(6)
            ),
            (
                StableRowHandle {
                    slot: 1_000_002,
                    generation: 9
                },
                key(7)
            ),
        ]));
        assert!(index.append_disjoint_sorted_suffix(vec![(
            StableRowHandle {
                slot: 1_000_003,
                generation: 9
            },
            key(8)
        ),]));
        assert_eq!(
            index.get(&StableRowHandle {
                slot: 1_000_003,
                generation: 9
            }),
            Some(&key(8))
        );
        assert_eq!(frozen.len(), 100_000);
    }
}

#[cfg(test)]
#[test]
fn cont1676_fused_class_and_label_swap_only_publishes_final_exact_indexes() {
    use kernel_semantics::CanonicalEqKey;
    let h = |slot| StableRowHandle {
        slot,
        generation: 0,
    };
    let class = |n| [CanonicalEqKey::I64(n)].into();
    let mut work = OccurrenceWork1105::new(1_048_576);
    let labels = (0..257)
        .map(|i| crate::differential_program::test_source_order1676(i, &mut work))
        .collect::<Vec<_>>();
    let mut pages = OrderedOccurrencePages::from_sorted_unique_owned(
        (0..257).map(|i| (h(i), class((i % 3) as i64))).collect(),
    )
    .unwrap();
    pages
        .query_order_admitted1664(
            || labels.iter().cloned().enumerate().map(|(i, k)| (h(i), k)),
            &mut work,
        )
        .unwrap();
    let initial = pages.clone();
    let changes = [
        (h(2), (Some(class(2)), Some(class(17)))),
        (h(104), (Some(class(2)), None)),
    ];
    let swap = [(h(2), labels[191].clone()), (h(191), labels[2].clone())];
    let mut failed = initial.clone();
    let mut short = OccurrenceWork1105::new(1);
    assert!(matches!(
        failed.patch_graph_classes_and_order1675(&changes, &swap, &mut short),
        Err(RelQueryError::OccurrenceWorkBudgetExceeded1105)
    ));
    assert!(failed.shares_root_with(&initial));
    let mut invalid = initial.clone();
    let mut private = OccurrenceWork1105::new(1_048_576);
    assert!(matches!(
        invalid.patch_graph_classes_and_order1675(
            &changes,
            &[(h(2), labels[191].clone())],
            &mut private
        ),
        Err(RelQueryError::InconsistentIncrementalDelta)
    ));
    assert!(invalid.shares_root_with(&initial));
    pages
        .patch_graph_classes_and_order1675(&changes, &swap, &mut work)
        .unwrap();
    let mut expected = (0..257).filter(|i| *i != 104).collect::<Vec<_>>();
    let a = expected.iter().position(|i| *i == 2).unwrap();
    let b = expected.iter().position(|i| *i == 191).unwrap();
    expected.swap(a, b);
    assert!(pages.iter().map(|(h, _)| h.slot).eq(expected));
    assert_eq!(pages.get(&h(2)), Some(&class(17)));
    assert_eq!(pages.explicit_class_rank1125(&class(17), h(2)), Some(0));
    assert_eq!(pages.explicit_class_handle1106(&class(17), 0), Some(h(2)));
    assert_eq!(pages.get(&h(104)), None);
    assert_eq!(initial.get(&h(2)), Some(&class(2)));
    assert_eq!(initial.rank_of(&h(191)), Some(191));
    assert!(pages.shared_structural_node_count_with(&initial) > 0);
    println!(
        "CONT1676_FUSED_CLASS_ORDER label_swap=true exact_signed_fifo=true duplicates_unchanged=true retains_old_pages=true PASS"
    );
}

#[cfg(test)]
#[test]
fn cont1661_rank_and_select_exact_actual_native_probes() {
    use kernel_semantics::CanonicalEqKey;
    let make = |slot| StableRowHandle {
        slot,
        generation: 0,
    };
    let mut pages = OrderedOccurrencePages::from_sorted_unique_owned(
        (0..4096)
            .map(|k| (make(2 * k), [CanonicalEqKey::I64(k as i64)].into()))
            .collect(),
    )
    .unwrap();
    let identity = pages.clone();
    let mut handles = (0..4096)
        .map(|k| make(2 * ((k * 73) % 4096)))
        .collect::<Vec<_>>();
    assert!(pages.recovered_order1106(&handles));
    for page in [&pages, &identity] {
        if !page.is_explicit1106() {
            handles.sort_unstable();
        }
        for i in [0, 1, 16, 63, 512, 631, 2048, 4095] {
            let h = handles[i];
            let mut work = crate::OccurrenceWork1105::new(1024);
            assert_eq!(page.rank_of_admitted1660(h, &mut work).unwrap(), Some(i));
            let exact = work.used();
            assert!(exact > 0 && exact < 128);
            let mut short = crate::OccurrenceWork1105::new(exact - 1);
            assert!(matches!(
                page.rank_of_admitted1660(h, &mut short),
                Err(crate::RelQueryError::OccurrenceWorkBudgetExceeded1105)
            ));
            let mut work = crate::OccurrenceWork1105::new(1024);
            assert_eq!(
                page.handle_at_rank_admitted1660(i, &mut work).unwrap(),
                Some(h)
            );
            let exact = work.used();
            assert!(exact > 0 && exact < 128);
            let mut short = crate::OccurrenceWork1105::new(exact - 1);
            assert!(matches!(
                page.handle_at_rank_admitted1660(i, &mut short),
                Err(crate::RelQueryError::OccurrenceWorkBudgetExceeded1105)
            ));
        }
        let mut work = crate::OccurrenceWork1105::new(1024);
        assert!(
            page.rank_of_admitted1660(make(1), &mut work)
                .unwrap()
                .is_none()
        );
        assert!(
            page.handle_at_rank_admitted1660(4096, &mut work)
                .unwrap()
                .is_none()
        );
    }
    assert!(pages.is_explicit1106());
    assert!(!identity.is_explicit1106());
    println!(
        "CONT1661_RANK_SELECT counts=16 exact_independent_permutation=true one_short=true PASS"
    );
}

#[cfg(test)]
#[test]
fn cont1061_exact_page_backing_and_shared_suffix() {
    use kernel_semantics::CanonicalEqKey;
    let handle = |slot| StableRowHandle {
        slot,
        generation: 0,
    };
    let entry = |slot| (handle(slot), [CanonicalEqKey::I64(slot as i64)].into());
    let mut source =
        OrderedOccurrencePages::from_sorted_unique_owned((0..384).map(entry).collect()).unwrap();
    let pinned = source.clone();
    assert!(source.append_disjoint_sorted_suffix((384..700).map(entry).collect()));
    assert!(std::ptr::eq(
        source.pages.leaf_entries1101(&handle(0)).unwrap(),
        pinned.pages.leaf_entries1101(&handle(0)).unwrap()
    ));
    assert!(source.shared_structural_node_count_with(&pinned) > 0);
    assert_eq!(pinned.len(), 384);
    let old = source.get(&handle(20)).unwrap().clone();
    let fresh: CanonicalRowKey = [CanonicalEqKey::I64(701)].into();
    let edits = [
        (handle(20), (Some(&old), None)),
        (handle(701), (None, Some(&fresh))),
    ];
    assert_eq!(
        source.patch_source_bound_with_positions(&edits),
        Some(vec![20])
    );
    assert!(source.get(&handle(20)).is_none());
    assert_eq!(source.rank_of(&handle(701)), Some(699));
    assert_eq!(pinned.rank_of(&handle(20)), Some(20));
}

#[cfg(test)]
#[test]
fn cont1101_cold_rank_select_after_every_mutation() {
    use cfmd_allocator::KernelAllocationCensus;
    use kernel_semantics::CanonicalEqKey;
    let key = |x| -> CanonicalRowKey { [CanonicalEqKey::I64(x)].into() };
    for stride in [1usize, 1024] {
        for n in [4096usize, 32768] {
            let handle = |i| StableRowHandle {
                slot: i * stride,
                generation: 1,
            };
            let entries = (0..n).map(|i| (handle(i), key(i as i64))).collect();
            let build_before = KernelAllocationCensus::snapshot();
            let build_start = std::time::Instant::now();
            let original = OrderedOccurrencePages::from_sorted_unique_owned(entries).unwrap();
            let build_ns = build_start.elapsed().as_nanos();
            let build_after = KernelAllocationCensus::snapshot();
            println!(
                "CONT1101_BUILD n={n} stride={stride} ns={build_ns} nodes={} persistent_live={} persistent_requested={} metadata_requested={}",
                original.structural_node_count(),
                build_after.persistent.live_bytes - build_before.persistent.live_bytes,
                build_after.persistent.requested_bytes - build_before.persistent.requested_bytes,
                build_after.metadata.requested_bytes - build_before.metadata.requested_bytes
            );
            let mut current = original.clone();
            let mut observations = Vec::with_capacity(64);
            let mut patches = Vec::with_capacity(64);
            for i in 0..64 {
                let deleted = handle(i * 2);
                let replacement = StableRowHandle {
                    slot: deleted.slot,
                    generation: 2,
                };
                let old = current.get(&deleted).unwrap().clone();
                let new = key(-(i as i64) - 1);
                let before = KernelAllocationCensus::snapshot();
                let now = std::time::Instant::now();
                assert_eq!(
                    current.patch_source_bound_with_positions(&[
                        (deleted, (Some(&old), None)),
                        (replacement, (None, Some(&new)))
                    ]),
                    Some(vec![i * 2])
                );
                let patch_ns = now.elapsed().as_nanos();
                let after = KernelAllocationCensus::snapshot();
                patches.push((
                    patch_ns,
                    after.metadata.requested_bytes - before.metadata.requested_bytes,
                    after.persistent.requested_bytes - before.persistent.requested_bytes,
                ));
                let before = KernelAllocationCensus::snapshot();
                let now = std::time::Instant::now();
                for (rank, h) in [
                    (i * 2, replacement),
                    (n - 1, handle(n - 1)),
                    (n / 2, handle(n / 2)),
                ] {
                    assert_eq!(current.rank_of(&h), Some(rank));
                    assert_eq!(current.handle_at_rank(rank), Some(h));
                }
                assert_eq!(current.rank_of(&deleted), None);
                let elapsed = now.elapsed().as_nanos();
                let after = KernelAllocationCensus::snapshot();
                observations.push((
                    elapsed,
                    after.metadata.requested_bytes - before.metadata.requested_bytes,
                    after.persistent.requested_bytes - before.persistent.requested_bytes,
                ));
                assert_eq!(original.rank_of(&deleted), Some(i * 2));
            }
            assert_eq!(current.len(), n);
            assert_eq!(current.handle_at_rank(n), None);
            assert!(current.shared_structural_node_count_with(&original) > 0);
            if std::env::var_os("CFMD_EXPECT_NATIVE_RANK1101").is_some() {
                assert!(observations.iter().all(|o| o.1 == 0 && o.2 == 0));
            }
            let median = |mut v: Vec<u128>| {
                v.sort_unstable();
                (v[31] + v[32]) / 2
            };
            println!(
                "CONT1101_RANK n={n} stride={stride} median_ns={} max_metadata={} max_persistent={} patch_median_ns={} patch_max_metadata={} patch_max_persistent={} shared_nodes={}",
                median(observations.iter().map(|x| x.0).collect()),
                observations.iter().map(|x| x.1).max().unwrap(),
                observations.iter().map(|x| x.2).max().unwrap(),
                median(patches.iter().map(|x| x.0).collect()),
                patches.iter().map(|x| x.1).max().unwrap(),
                patches.iter().map(|x| x.2).max().unwrap(),
                current.shared_structural_node_count_with(&original)
            );
        }
    }
}

#[cfg(test)]
#[test]
fn cont1101_borrowed_cursor_cannot_cross_root() {
    use kernel_semantics::CanonicalEqKey;
    let h = StableRowHandle {
        slot: 4,
        generation: 1,
    };
    let v = |x| -> CanonicalRowKey { [CanonicalEqKey::I64(x)].into() };
    let source = OrderedOccurrencePages::from_sorted_unique_owned(vec![(h, v(1))]).unwrap();
    let mut successor = source.clone();
    assert_eq!(successor.insert(h, v(2)), Some(v(1)));
    let mut cursor = OrderedHandleLookupCursor::new();
    assert_eq!(source.get_with_cursor(&h, &mut cursor), Some(&v(1)));
    assert_eq!(successor.get_with_cursor(&h, &mut cursor), Some(&v(2)));
    assert_eq!(source.get_with_cursor(&h, &mut cursor), Some(&v(1)));
}

#[test]
fn cont1352_cold_b1_bulk_order_matches_live_class_ranks_and_retains_all_pages() {
    use kernel_semantics::CanonicalEqKey;
    let n = 128;
    let shared: CanonicalRowKey =
        std::iter::once(CanonicalEqKey::TextExact("x".repeat(300 * 1024).into())).collect();
    let mut entries = Vec::new();
    for i in 0..n {
        let key = if i % 3 == 0 {
            shared.clone()
        } else {
            std::iter::once(CanonicalEqKey::I64((i % 5) as i64)).collect()
        };
        entries.push((
            StableRowHandle {
                slot: i,
                generation: 0,
            },
            key,
        ));
    }
    let handles = entries.iter().rev().map(|(h, _)| *h).collect::<Vec<_>>();
    let original = OrderedOccurrencePages::from_sorted_unique_owned(entries).unwrap();
    let mut oracle = original.clone();
    assert!(oracle.recovered_order1106(&handles));
    let mut work = crate::OccurrenceWork1105::new(0).with_native_cold_scan1265();
    let mut result = original.clone();
    result
        .recovered_order_cold1351(&handles, &mut work)
        .unwrap();
    assert_eq!(result, oracle);
    let observed = result.explicit.as_ref().unwrap();
    assert_eq!(observed.keys, oracle.explicit.as_ref().unwrap().keys);
    assert_eq!(observed.order, oracle.explicit.as_ref().unwrap().order);
    assert_eq!(
        observed.class_order,
        oracle.explicit.as_ref().unwrap().class_order
    );
    let resident = observed.keys.estimated_heap_bytes()
        + observed.order.estimated_heap_bytes()
        + observed.class_order.estimated_heap_bytes();
    assert_eq!(work.native_cold_placement_resident1349(), resident);
    let peak = work.covered_scratch_peak1241();
    let mut one_short = crate::OccurrenceWork1105::new(0)
        .with_covered_scratch_limit1241(peak - 1)
        .with_native_cold_scan1265();
    assert_eq!(
        original
            .clone()
            .recovered_order_cold1351(&handles, &mut one_short),
        Err(crate::RelQueryError::OccurrenceWorkBudgetExceeded1105)
    );
    assert!(!original.is_explicit1106());
    work.begin_native_cold_query1277(0);
    assert_eq!(work.native_cold_placement_resident1349(), resident);
    println!(
        "CONT1352_COLD_B1_BULK_ORDER rows={n} resident={resident} peak={peak} exact_classes=true one_short=true next_relation_keeps_resident=true PASS"
    );
}
