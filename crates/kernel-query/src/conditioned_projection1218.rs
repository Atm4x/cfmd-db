use crate::RelQueryError;
use cfmd_allocator::NativeAllocation;
use kernel_semantics::CanonicalEqKey;

pub(crate) type ConditionedKey1218 = Vec<(usize, CanonicalEqKey), NativeAllocation>;

/// Coordinates below `conditions` are exact equality constraints with two
/// endpoints. Their common coordinate is eliminated only after the two
/// canonical values agree. Output coordinates never overlap.
pub(crate) fn merge_admitted1636(
    a: &ConditionedKey1218,
    b: &ConditionedKey1218,
    conditions: usize,
    mut equal: impl FnMut(usize, &CanonicalEqKey, &CanonicalEqKey) -> Result<bool, RelQueryError>,
) -> Result<Option<ConditionedKey1218>, RelQueryError> {
    let capacity = a
        .len()
        .checked_add(b.len())
        .ok_or(RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
    let mut result = Vec::new_in(NativeAllocation);
    result
        .try_reserve_exact(capacity)
        .map_err(|_| RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        match a[i].0.cmp(&b[j].0) {
            std::cmp::Ordering::Less => {
                result.push(a[i].clone());
                i += 1;
            }
            std::cmp::Ordering::Greater => {
                result.push(b[j].clone());
                j += 1;
            }
            std::cmp::Ordering::Equal => {
                if a[i].0 >= conditions {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                }
                if !equal(a[i].0, &a[i].1, &b[j].1)? {
                    return Ok(None);
                }
                i += 1;
                j += 1;
            }
        }
    }
    result.extend_from_slice(&a[i..]);
    result.extend_from_slice(&b[j..]);
    Ok(Some(result))
}

/// A role has a fixed open-coordinate schema across all of its message keys.
/// The already bound leading condition coordinates form a monotone interval
/// in its exact ordered message map; no digest or row expansion is required.
pub(crate) fn prefix1218(
    bound: &ConditionedKey1218,
    sample: &ConditionedKey1218,
    conditions: usize,
) -> ConditionedKey1218 {
    let mut prefix = Vec::with_capacity_in(bound.len().min(conditions), NativeAllocation);
    for (id, _) in sample {
        if *id >= conditions {
            break;
        }
        let Ok(at) = bound.binary_search_by_key(id, |p| p.0) else {
            break;
        };
        prefix.push(bound[at].clone());
    }
    prefix
}

/// All keys beginning with a fixed ordered prefix form an interval:
/// lexicographic order first differentiates at or before that prefix, or
/// agrees on the whole prefix and differs only in the unconstrained suffix.
/// Charge two actual boundary descents, not a payload reread per matched row.
pub(crate) fn prefix_interval1639<
    K: Ord + Clone,
    V: Clone,
    A: kernel_persistent::MapAllocation1257,
>(
    map: &kernel_persistent::AllocatedOrdMap1257<K, V, A>,
    prefix: &ConditionedKey1218,
    cells: impl Fn(&K) -> &ConditionedKey1218,
    mut cmp: impl FnMut(
        &[(usize, CanonicalEqKey)],
        &[(usize, CanonicalEqKey)],
    ) -> Result<std::cmp::Ordering, RelQueryError>,
) -> Result<std::ops::Range<usize>, RelQueryError> {
    if prefix.is_empty() {
        return Ok(0..map.len());
    }
    let mut bound = |upper| {
        map.try_rank_before1336(|entry| {
            let key = cells(entry);
            let n = key.len().min(prefix.len());
            let order = cmp(&key[..n], prefix)?;
            Ok::<_, RelQueryError>(if order.is_eq() {
                if upper {
                    std::cmp::Ordering::Less
                } else {
                    std::cmp::Ordering::Greater
                }
            } else {
                order
            })
        })
    };
    let lo = bound(false)?;
    let hi = bound(true)?;
    if hi < lo {
        return Err(RelQueryError::InconsistentIncrementalDelta);
    }
    Ok(lo..hi)
}
pub(crate) fn prefix_discharged1639(prefix: &ConditionedKey1218, id: usize) -> bool {
    prefix.binary_search_by_key(&id, |x| x.0).is_ok()
}

/// Select a lexicographic occurrence by exact prefix census. `census` fixes
/// the already chosen axes and includes the current axis up through `upper`.
/// The residual rank is never narrowed to a machine integer.
pub(crate) fn select_rank1230(
    sizes: &[usize],
    mut rank: kernel_exact::ExactNatural,
    mut census: impl FnMut(&[usize], usize) -> Result<kernel_exact::ExactNatural, RelQueryError>,
) -> Result<Vec<usize, cfmd_allocator::MetadataAllocation>, RelQueryError> {
    let mut prefix = Vec::with_capacity_in(sizes.len(), cfmd_allocator::MetadataAllocation);
    for &size in sizes {
        let (mut lo, mut hi) = (0, size);
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if census(&prefix, mid)? > rank {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }
        if lo == size || lo != 0 && !rank.checked_sub_assign(&census(&prefix, lo - 1)?) {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        prefix.push(lo);
    }
    if !rank.is_zero() {
        return Err(RelQueryError::InconsistentIncrementalDelta);
    }
    Ok(prefix)
}

/// Requested storage for the reusable exact merge workspace, excluding the
/// caller's input descriptors and the recursively evaluated rank probe.
/// If every stream mass is < 2^b and there are k streams, their sum fits
/// b + ceil(log2(k)) bits. Every local endpoint, cut, count and midpoint
/// is at most that sum. Therefore none of the reserved limbs need to grow.
#[derive(Debug, Clone, Copy)]
pub(crate) struct RankMergeLayout1235 {
    limbs: usize,
    pub(crate) bytes: usize,
}
struct RankRange1235 {
    lo: kernel_exact::ExactNatural,
    hi: kernel_exact::ExactNatural,
    cut: kernel_exact::ExactNatural,
}
impl RankMergeLayout1235 {
    pub(crate) fn new<M: std::borrow::Borrow<kernel_exact::ExactNatural>>(
        masses: &[M],
    ) -> Result<Self, RelQueryError> {
        let error = || RelQueryError::OccurrenceWorkBudgetExceeded1105;
        let bits = masses
            .iter()
            .map(|n| n.borrow().bit_len())
            .max()
            .unwrap_or(0);
        let carry = if masses.len() <= 1 {
            0
        } else {
            (usize::BITS - (masses.len() - 1).leading_zeros()) as usize
        };
        let limbs = bits
            .checked_add(carry)
            .ok_or_else(error)?
            .div_ceil(64)
            .max(1);
        let array = std::alloc::Layout::array::<RankRange1235>(masses.len())
            .map_err(|_| error())?
            .size();
        // 3 numbers per stream, plus total, one, local/width, largest,
        // pivot index, before, binary-search endpoints/midpoint and count.
        let slots = masses
            .len()
            .checked_mul(3)
            .and_then(|n| n.checked_add(10))
            .ok_or_else(error)?;
        let bytes = slots
            .checked_mul(limbs)
            .and_then(|n| n.checked_mul(std::mem::size_of::<u64>()))
            .and_then(|n| n.checked_add(array))
            .ok_or_else(error)?;
        Ok(Self { limbs, bytes })
    }
    fn natural(self) -> Result<kernel_exact::ExactNatural, RelQueryError> {
        kernel_exact::ExactNatural::try_with_limb_capacity(self.limbs)
            .map_err(|_| RelQueryError::OccurrenceWorkBudgetExceeded1105)
    }
}

/// Select within a disjoint union of strictly ordered occurrence streams.
/// Each stream exposes an exact mass and a rank probe; no prefix is expanded.
/// The order tokens are unique across streams (one occurrence belongs to one
/// canonical preimage). On each pivot at least half the largest active range
/// is discarded, or the exact requested occurrence is found.
pub(crate) fn select_merged_rank1233<
    K: Ord,
    T,
    M: std::borrow::Borrow<kernel_exact::ExactNatural>,
>(
    masses: &[M],
    rank: kernel_exact::ExactNatural,
    at: impl FnMut(usize, &kernel_exact::ExactNatural) -> Result<(K, T), RelQueryError>,
) -> Result<(K, T), RelQueryError> {
    select_merged_rank_with_layout1235(masses, rank, RankMergeLayout1235::new(masses)?, at)
}
pub(crate) fn select_merged_rank_with_layout1235<
    K: Ord,
    T,
    M: std::borrow::Borrow<kernel_exact::ExactNatural>,
>(
    masses: &[M],
    mut rank: kernel_exact::ExactNatural,
    layout: RankMergeLayout1235,
    mut at: impl FnMut(usize, &kernel_exact::ExactNatural) -> Result<(K, T), RelQueryError>,
) -> Result<(K, T), RelQueryError> {
    use kernel_exact::ExactNatural as N;
    use std::cmp::Ordering;
    let invalid = || RelQueryError::InconsistentIncrementalDelta;
    let one = N::one();
    let mut total = layout.natural()?;
    for mass in masses {
        total.add_assign(mass.borrow());
    }
    if rank >= total {
        return Err(invalid());
    }
    if !total.checked_sub_assign(&one) {
        return Err(invalid());
    }
    // Endpoint selection does not allocate the per-stream search ranges.
    if rank.is_zero() || rank == total {
        let first = rank.is_zero();
        let mut best: Option<(K, T)> = None;
        let mut local = layout.natural()?;
        for (i, mass) in masses.iter().enumerate() {
            let mass = mass.borrow();
            if mass.is_zero() {
                continue;
            }
            if first {
                local.clear();
            } else {
                local.clone_from(mass);
                if !local.checked_sub_assign(&one) {
                    return Err(invalid());
                }
            }
            let candidate = at(i, &local)?;
            if best.as_ref().is_none_or(|b| {
                if first {
                    candidate.0 < b.0
                } else {
                    candidate.0 > b.0
                }
            }) {
                best = Some(candidate);
            }
        }
        return best.ok_or_else(invalid);
    }
    let mut ranges = Vec::new_in(NativeAllocation);
    ranges
        .try_reserve_exact(masses.len())
        .map_err(|_| RelQueryError::OccurrenceWorkBudgetExceeded1105)?;
    for mass in masses {
        let mut hi = layout.natural()?;
        hi.clone_from(mass.borrow());
        ranges.push(RankRange1235 {
            lo: layout.natural()?,
            hi,
            cut: layout.natural()?,
        });
    }
    let mut largest = layout.natural()?;
    let mut width = layout.natural()?;
    let mut pivot_index = layout.natural()?;
    let mut before = layout.natural()?;
    let mut l = layout.natural()?;
    let mut h = layout.natural()?;
    let mut mid = layout.natural()?;
    let mut count = layout.natural()?;
    let midpoint = |out: &mut N, lo: &N, hi: &N| -> Result<(), RelQueryError> {
        out.clone_from(hi);
        if !out.checked_sub_assign(lo) {
            return Err(invalid());
        }
        out.div_rem_u64_assign(2).ok_or_else(invalid)?;
        out.add_assign(lo);
        Ok(())
    };
    loop {
        largest.clear();
        let mut pivot_stream = None;
        for (i, range) in ranges.iter().enumerate() {
            width.clone_from(&range.hi);
            if !width.checked_sub_assign(&range.lo) {
                return Err(invalid());
            }
            if width > largest {
                std::mem::swap(&mut width, &mut largest);
                pivot_stream = Some(i);
            }
        }
        let i = pivot_stream.ok_or_else(invalid)?;
        midpoint(&mut pivot_index, &ranges[i].lo, &ranges[i].hi)?;
        let pivot = at(i, &pivot_index)?;
        before.clear();
        for (j, range) in ranges.iter_mut().enumerate() {
            if i == j {
                range.cut.clone_from(&pivot_index);
            } else {
                l.clone_from(&range.lo);
                h.clone_from(&range.hi);
                while l < h {
                    midpoint(&mut mid, &l, &h)?;
                    if at(j, &mid)?.0 < pivot.0 {
                        std::mem::swap(&mut l, &mut mid);
                        l.add_assign(&one);
                    } else {
                        std::mem::swap(&mut h, &mut mid);
                    }
                }
                range.cut.clone_from(&l);
            }
            count.clone_from(&range.cut);
            if !count.checked_sub_assign(&range.lo) {
                return Err(invalid());
            }
            before.add_assign(&count);
        }
        match rank.cmp(&before) {
            Ordering::Equal => return Ok(pivot),
            Ordering::Less => {
                for range in &mut ranges {
                    std::mem::swap(&mut range.hi, &mut range.cut);
                }
            }
            Ordering::Greater => {
                before.add_assign(&one);
                if !rank.checked_sub_assign(&before) {
                    return Err(invalid());
                }
                for range in &mut ranges {
                    std::mem::swap(&mut range.lo, &mut range.cut);
                }
                ranges[i].lo.add_assign(&one);
            }
        }
        debug_assert!(ranges.iter().all(|r| r.lo.limb_capacity() == layout.limbs
            && r.hi.limb_capacity() == layout.limbs
            && r.cut.limb_capacity() == layout.limbs));
    }
}
