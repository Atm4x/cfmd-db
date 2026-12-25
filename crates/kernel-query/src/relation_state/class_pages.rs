//! Canonical classes use the common paged ordered COW tree directly.
//! No second directory of Vec-owned class pages is needed.
use super::{CanonicalRowKey, OccurrenceBucket};
use crate::ReplayBackingAllocation1257;
use kernel_persistent::{AllocatedOrdMap1257, PersistentOrdMapStorageProbe};

pub(super) type CanonicalClassPages =
    AllocatedOrdMap1257<CanonicalRowKey, OccurrenceBucket, ReplayBackingAllocation1257>;
pub(super) type CanonicalClassPagesProbe =
    PersistentOrdMapStorageProbe<CanonicalRowKey, OccurrenceBucket, ReplayBackingAllocation1257>;

pub(super) fn from_sorted_class_pages1681(
    entries: Vec<(CanonicalRowKey, OccurrenceBucket)>,
) -> Option<CanonicalClassPages> {
    let n = entries.len();
    CanonicalClassPages::from_sorted_compact_stream1655(entries.into_iter(), n, Default::default())
}

#[cfg(test)]
mod tests {
    use super::*;
    use kernel_semantics::CanonicalEqKey;
    use kernel_types::StableRowHandle;
    use std::collections::BTreeMap;

    fn key(value: i64) -> CanonicalRowKey {
        [CanonicalEqKey::I64(value)].into()
    }

    fn bucket(value: i64) -> OccurrenceBucket {
        OccurrenceBucket::from_vec(vec![StableRowHandle {
            slot: value as usize,
            generation: 0,
        }])
    }

    fn verify(
        actual: &CanonicalClassPages,
        expected: &BTreeMap<CanonicalRowKey, OccurrenceBucket>,
    ) {
        assert_eq!(actual.len(), expected.len());
        assert!(actual.iter().eq(expected.iter()));
        assert_eq!(
            actual.iter().rev().collect::<Vec<_>>(),
            expected.iter().rev().collect::<Vec<_>>()
        );
        for (key, value) in expected {
            assert_eq!(actual.get(key), Some(value));
        }
    }

    #[test]
    fn mixed_multi_page_mutations_preserve_exact_order_and_retained_roots() {
        let initial = (0..513).map(|n| (key(n), bucket(n))).collect::<Vec<_>>();
        let mut current = from_sorted_class_pages1681(initial.clone()).unwrap();
        let snapshot = current.clone();
        let original = initial.into_iter().collect::<BTreeMap<_, _>>();
        let mut expected = original.clone();
        for round in 0..12 {
            let changes = (0..700)
                .filter(|n| (n + round) % 7 == 0)
                .map(|n| {
                    let value = (n + 1_000 * round) as i64;
                    let change = if n % 3 == 0 {
                        None
                    } else {
                        Some(bucket(value))
                    };
                    (key(n as i64), change)
                })
                .collect::<Vec<_>>();
            assert!(current.patch_sorted_unique_owned(&changes));
            for (k, v) in changes {
                if let Some(v) = v {
                    expected.insert(k, v);
                } else {
                    expected.remove(&k);
                }
            }
            verify(&current, &expected);
            verify(&snapshot, &original);
        }
        assert!(!current.shares_root_with(&snapshot));
        let independent = from_sorted_class_pages1681(expected.into_iter().collect()).unwrap();
        assert_eq!(current, independent);
        assert!(!current.shares_root_with(&independent));
    }

    #[test]
    fn reject_out_of_order_and_failed_resolver_without_publishing_partial_state() {
        let entries = (0..130).map(|n| (key(n), bucket(n))).collect::<Vec<_>>();
        let mut current = from_sorted_class_pages1681(entries).unwrap();
        let original = current.clone();
        assert!(!current.patch_sorted_unique_owned(&[(key(90), None), (key(10), None)]));
        assert!(!current.patch_sorted_unique_owned(&[(key(90), None), (key(90), None)]));
        assert!(current.shares_root_with(&original));
        let result = current.try_patch_sorted_by(
            &[(key(5), 5), (key(80), 80), (key(120), 120)],
            |_, old, index| -> Result<Option<OccurrenceBucket>, usize> {
                if *index == 120 {
                    Err(120)
                } else {
                    Ok(old.cloned())
                }
            },
        );
        assert_eq!(result, Err(120));
        assert!(current.shares_root_with(&original));
        assert_eq!(current, original);
    }
}
