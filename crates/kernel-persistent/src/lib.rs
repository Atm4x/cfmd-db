pub mod physical_page_directory121;
#[cfg(test)]
const PAGE: usize = 256;
const BRANCH: usize = 32;

mod diagnostics;
pub use diagnostics::{
    PersistentDiagnostics, persistent_diagnostics_snapshot, reset_persistent_diagnostics,
    take_persistent_diagnostics,
};

mod ordered;
pub use ordered::{
    AllocatedOrdMap1257, AllocatedOrdMapIter1257, MapAllocation1257, OrdMapEntryPin1266,
    PersistentOrdMap, PersistentOrdMapIter, PersistentOrdMapStorageProbe, PersistentOrdSet,
};

mod vector;
pub use vector::{
    PersistentVec, PersistentVecIter, PersistentVecStorageProbe, PersistentVecWithPage,
};

#[cfg(test)]
mod tests {
    use super::{PAGE, PersistentOrdMap, PersistentVec};
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };

    #[derive(Debug)]
    struct CloneCounted {
        value: u32,
        clones: Arc<AtomicUsize>,
    }

    impl Clone for CloneCounted {
        fn clone(&self) -> Self {
            self.clones.fetch_add(1, Ordering::Relaxed);
            Self {
                value: self.value,
                clones: Arc::clone(&self.clones),
            }
        }
    }

    #[test]
    fn cont1063_borrowed_membership_delta_preserves_scalar_set_semantics() {
        use super::PersistentOrdSet;
        use std::collections::BTreeSet;
        let source: PersistentOrdSet<_> = (0..4096).map(|i| i * 2).collect();
        let original: BTreeSet<_> = source.iter().copied().collect();
        let mut actual = source.clone();
        let mut oracle = original.clone();
        let suffix = (8192..16384).collect::<Vec<_>>();
        actual.apply_member_delta1063(&suffix, &[0, 2, 4]);
        for i in [0, 2, 4] {
            oracle.remove(&i);
        }
        oracle.extend(suffix);
        assert!(actual.iter().eq(oracle.iter()));
        let mut rng = 1063u64;
        for _ in 0..256 {
            let mut next = || {
                rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
                (rng % 20000) as i32
            };
            let inserted = (0..32).map(|_| next()).collect::<Vec<_>>();
            let removed = (0..16).map(|_| next()).collect::<Vec<_>>();
            let pinned = actual.clone();
            let previous = oracle.clone();
            actual.apply_member_delta1063(&inserted, &removed);
            for i in removed {
                oracle.remove(&i);
            }
            oracle.extend(inserted);
            assert!(actual.iter().eq(oracle.iter()));
            assert!(pinned.iter().eq(previous.iter()));
        }
        assert!(source.iter().eq(original.iter()));
    }

    #[test]
    fn cont201_radix_prefix_and_equality_match_dense_oracle() {
        for length in [0, 1, 7, 255, 256, 257, 511, 512, 8191, 8192, 8193, 16385] {
            let original = PersistentVec::from_vec(
                (0..length).map(|value| value as i32).collect::<Vec<i32>>(),
            );
            let mut appended = original.clone();
            appended.push(123_456);
            assert!(original.is_exact_prefix_of(&appended), "length {length}");
            assert!(!appended.is_exact_prefix_of(&original));
            assert_eq!(original, original.clone());
            let mut changed = appended.clone();
            if length > 0 {
                changed.set(length - 1, -12);
                assert!(!original.is_exact_prefix_of(&changed));
            }
            let mut equal = original.clone();
            if length > 0 {
                equal.set(length - 1, (length - 1) as i32);
            }
            assert!(original.is_exact_prefix_of(&equal));
            assert_eq!(original, equal);
        }
        let empty = PersistentVec::<i32>::default();
        assert!(empty.is_exact_prefix_of(&empty));
    }

    #[test]
    fn cont201_radix_prefix_skips_unmodified_pages() {
        #[derive(Clone, Debug)]
        struct Counted {
            value: usize,
            comparisons: Arc<AtomicUsize>,
        }
        impl PartialEq for Counted {
            fn eq(&self, other: &Self) -> bool {
                self.comparisons.fetch_add(1, Ordering::Relaxed);
                self.value == other.value
            }
        }
        let comparisons = Arc::new(AtomicUsize::new(0));
        let mut original = PersistentVec::from_vec(
            (0..65537)
                .map(|value| Counted {
                    value,
                    comparisons: Arc::clone(&comparisons),
                })
                .collect(),
        );
        let source = original.clone();
        original.push(Counted {
            value: 65537,
            comparisons: Arc::clone(&comparisons),
        });
        comparisons.store(0, Ordering::Relaxed);
        assert!(source.is_exact_prefix_of(&original));
        assert!(comparisons.load(Ordering::Relaxed) <= 256);
        comparisons.store(0, Ordering::Relaxed);
        assert_eq!(source, source.clone());
        assert_eq!(comparisons.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn ordered_map_novel_insert_clones_only_search_path() {
        let clones = Arc::new(AtomicUsize::new(0));
        let mut map = PersistentOrdMap::default();
        for key in 0_u32..65_536 {
            map.insert(
                key,
                CloneCounted {
                    value: key,
                    clones: Arc::clone(&clones),
                },
            );
        }
        let snapshot = map.clone();
        clones.store(0, Ordering::Relaxed);
        map.insert(
            65_536,
            CloneCounted {
                value: 65_536,
                clones: Arc::clone(&clones),
            },
        );
        assert!(clones.load(Ordering::Relaxed) <= 32);
        assert_eq!(snapshot.get(&65_536).map(|value| value.value), None);
        assert_eq!(map.get(&65_536).map(|value| value.value), Some(65_536));
    }

    #[test]
    fn ordered_map_get_mut_clones_only_search_path() {
        let clones = Arc::new(AtomicUsize::new(0));
        let mut map = PersistentOrdMap::default();
        for key in 0_u32..65_536 {
            map.insert(
                key,
                CloneCounted {
                    value: key,
                    clones: Arc::clone(&clones),
                },
            );
        }
        let snapshot = map.clone();
        clones.store(0, Ordering::Relaxed);
        map.get_mut(&32_768).unwrap().value = 7;
        assert!(clones.load(Ordering::Relaxed) <= 32);
        assert_eq!(snapshot.get(&32_768).map(|value| value.value), Some(32_768));
        assert_eq!(map.get(&32_768).map(|value| value.value), Some(7));
    }

    #[test]
    fn ordered_map_path_copy_preserves_snapshot_and_order() {
        let mut original = PersistentOrdMap::default();
        for key in 0_u32..10_000 {
            original.insert(key, key * 2);
        }
        let snapshot = original.clone();
        assert!(original.shares_root_with(&snapshot));

        original.insert(10_000, 20_000);
        original.insert(5_000, 7);

        assert_eq!(snapshot.get(&10_000), None);
        assert_eq!(snapshot.get(&5_000), Some(&10_000));
        assert_eq!(original.get(&5_000), Some(&7));
        assert_eq!(snapshot.len(), 10_000);
        assert_eq!(original.len(), 10_001);
        assert!(!original.shares_root_with(&snapshot));
        assert!(snapshot.keys().copied().eq(0_u32..10_000));
    }

    #[test]
    fn ordered_map_remove_path_copies_and_preserves_snapshot() {
        let mut map = PersistentOrdMap::default();
        for key in 0_u32..65_536 {
            map.insert(key, key * 3);
        }
        let snapshot = map.clone();
        assert_eq!(map.remove(&32_768), Some(98_304));
        assert_eq!(map.remove(&0), Some(0));
        assert_eq!(map.remove(&65_535), Some(196_605));
        assert_eq!(map.remove(&99_999), None);
        assert_eq!(snapshot.get(&32_768), Some(&98_304));
        assert_eq!(map.get(&32_768), None);
        assert_eq!(snapshot.len(), 65_536);
        assert_eq!(map.len(), 65_533);
        assert!(map.keys().copied().is_sorted());
        let height = map.root.as_ref().map_or(0, |root| root.height);
        assert!(
            height <= 24,
            "Page-tree height grew unexpectedly after removals: {height}"
        );
    }

    #[test]
    fn ordered_map_bidirectional_iteration_preserves_exact_order() {
        let mut map = PersistentOrdMap::default();
        for key in 0_u32..10_000 {
            map.insert(key, key * 2);
        }
        assert!(map.keys().copied().eq(0_u32..10_000));
        assert!(map.keys().rev().copied().eq((0_u32..10_000).rev()));
        let mut iter = map.iter();
        assert_eq!(iter.next().map(|(key, _)| *key), Some(0));
        assert_eq!(iter.next_back().map(|(key, _)| *key), Some(9_999));
        assert_eq!(iter.len(), 9_998);
    }

    #[test]
    fn ordered_map_predecessor_and_successor_are_strict_and_logical() {
        let mut map = PersistentOrdMap::default();
        for key in [10_u32, 20, 40, 80] {
            map.insert(key, key * 10);
        }
        assert_eq!(map.predecessor(&10).map(|(key, _)| *key), None);
        assert_eq!(map.predecessor(&20).map(|(key, _)| *key), Some(10));
        assert_eq!(map.predecessor(&39).map(|(key, _)| *key), Some(20));
        assert_eq!(map.predecessor(&100).map(|(key, _)| *key), Some(80));
        assert_eq!(map.successor(&80).map(|(key, _)| *key), None);
        assert_eq!(map.successor(&40).map(|(key, _)| *key), Some(80));
        assert_eq!(map.successor(&21).map(|(key, _)| *key), Some(40));
        assert_eq!(map.successor(&0).map(|(key, _)| *key), Some(10));
    }

    #[test]
    fn ordered_map_balances_monotone_insertions() {
        let mut map = PersistentOrdMap::default();
        for key in 0_u32..65_536 {
            map.insert(key, key);
        }
        let height = map.root.as_ref().map_or(0, |root| root.height);
        assert!(height <= 24, "Page-tree height grew unexpectedly: {height}");
    }

    #[test]
    fn remove_shifts_once_per_page_and_preserves_snapshot() {
        let original = PersistentVec::from_vec((0_u64..1_025).collect());
        let mut next = original.clone();

        assert_eq!(next.remove(300), 300);
        assert_eq!(next.len(), 1_024);
        assert_eq!(next[299], 299);
        assert_eq!(next[300], 301);
        assert_eq!(next[511], 512);
        assert_eq!(next[1_023], 1_024);

        assert_eq!(original.len(), 1_025);
        assert_eq!(original[255], 255);
        assert_eq!(original[1_024], 1_024);
        assert!(original.shares_page_with(&next, 0));
    }

    #[test]
    fn remove_handles_single_page_and_last_singleton_page() {
        let mut single_page = PersistentVec::from_vec((0_u64..16).collect());
        assert_eq!(single_page.remove(7), 7);
        assert!(single_page.iter().copied().eq((0_u64..7).chain(8..16)));

        let mut boundary = PersistentVec::from_vec((0_u64..=PAGE as u64).collect());
        assert_eq!(boundary.remove(PAGE - 1), (PAGE - 1) as u64);
        assert_eq!(boundary.len(), PAGE);
        assert_eq!(boundary[PAGE - 1], PAGE as u64);
    }

    #[test]
    fn iter_from_borrows_exact_suffix_across_radix_boundaries() {
        let mut initial = PersistentVec::from_vec((0_u64..65_537).collect());
        let retained = initial.clone();
        initial.push(65_537);
        for start in [0, 255, 256, 65_535, 65_536, 65_537, 65_538, 70_000] {
            assert!(
                initial
                    .iter_from(start)
                    .copied()
                    .eq((start.min(initial.len()) as u64)..(initial.len() as u64))
            );
        }
        assert_eq!(
            retained.iter_from(65_536).copied().collect::<Vec<_>>(),
            vec![65_536]
        );
    }

    #[test]
    fn bulk_resize_preserves_prefix_sharing_and_exact_contents() {
        let original = PersistentVec::from_vec((0_u64..1_024).collect());
        let mut shrunk = original.clone();
        shrunk.resize(300, 99);
        assert_eq!(shrunk.len(), 300);
        assert_eq!(shrunk[299], 299);
        assert!(original.shares_page_with(&shrunk, 0));

        shrunk.resize_with(900, || 7);
        assert_eq!(shrunk.len(), 900);
        assert_eq!(shrunk[299], 299);
        assert!(shrunk.iter().skip(300).all(|value| *value == 7));

        shrunk.resize(0, 0);
        assert!(shrunk.is_empty());
        shrunk.push(42);
        assert_eq!(shrunk.as_slice(), &[42]);
    }

    #[test]
    fn same_page_swap_and_swap_remove_preserve_semantics() {
        let original = PersistentVec::from_vec((0_u64..64).collect());
        let mut next = original.clone();
        next.swap(7, 31);
        assert_eq!(next[7], 31);
        assert_eq!(next[31], 7);
        assert_eq!(original[7], 7);

        assert_eq!(next.swap_remove(12), 12);
        assert_eq!(next.len(), 63);
        assert_eq!(next[12], 63);
        assert_eq!(original.len(), 64);
    }

    #[test]
    fn snapshot_mutation_preserves_old_root_contents() {
        let original = PersistentVec::from_vec((0_u64..10_000).collect());
        let mut next = original.clone();
        next.set(9_999, 77);
        assert_eq!(original[9_999], 9_999);
        assert_eq!(next[9_999], 77);
        assert_eq!(original[42], next[42]);
    }

    #[test]
    fn changed_indices_skips_shared_pages_and_reports_appends() {
        let original = PersistentVec::from_vec((0_u64..20_000).collect());
        let mut next = original.clone();
        next.set(17, 99);
        next.set(19_001, 101);
        next.push(20_000);
        assert_eq!(original.changed_indices(&next), vec![17, 19_001, 20_000]);
    }

    #[test]
    fn changed_indices_preserves_locality_across_radix_height_growth() {
        let original = PersistentVec::from_vec((0_u64..8_192).collect());
        let mut next = original.clone();
        next.push(8_192);
        assert_eq!(original.changed_indices(&next), vec![8_192]);
    }

    #[test]
    fn ordered_map_retain_all_preserves_root_without_cloning_values() {
        let clones = Arc::new(AtomicUsize::new(0));
        let mut map = PersistentOrdMap::default();
        for key in 0_u32..4096 {
            map.insert(
                key,
                CloneCounted {
                    value: key,
                    clones: Arc::clone(&clones),
                },
            );
        }
        let snapshot = map.clone();
        clones.store(0, Ordering::Relaxed);
        map.retain(|_, _| true);
        assert!(map.shares_root_with(&snapshot));
        assert_eq!(clones.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn ordered_map_bulk_retain_filters_in_one_tree_pass() {
        let clones = Arc::new(AtomicUsize::new(0));
        let mut map = PersistentOrdMap::default();
        for key in 0_u32..4096 {
            map.insert(
                key,
                CloneCounted {
                    value: key,
                    clones: Arc::clone(&clones),
                },
            );
        }
        let snapshot = map.clone();
        clones.store(0, Ordering::Relaxed);
        map.retain(|key, _| key % 2 == 0);
        let clone_count = clones.load(Ordering::Relaxed);

        assert_eq!(map.len(), 2048);
        assert_eq!(snapshot.len(), 4096);
        assert!(
            map.iter()
                .all(|(key, value)| *key % 2 == 0 && value.value == *key)
        );
        assert!(snapshot.iter().all(|(key, value)| value.value == *key));
        let height = map.root.as_ref().map_or(0, |root| root.height);
        assert!(
            height <= 24,
            "Page-tree height grew unexpectedly after retain: {height}"
        );
        assert!(
            clone_count < 12_000,
            "bulk retain cloned {clone_count} values"
        );
    }
}

#[cfg(test)]
#[test]
fn cont1266_entry_pin_never_copies_payload_and_survives_divergent_leaf() {
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };
    struct Witness {
        contents: Vec<u64>,
        clones: Arc<AtomicUsize>,
    }
    impl Clone for Witness {
        fn clone(&self) -> Self {
            self.clones.fetch_add(1, Ordering::Relaxed);
            Self {
                contents: self.contents.clone(),
                clones: self.clones.clone(),
            }
        }
    }
    let clones = Arc::new(AtomicUsize::new(0));
    let payload = (0..4096u64).collect::<Vec<_>>();
    let mut m = (0..600)
        .map(|key| {
            (
                key,
                Witness {
                    contents: payload.clone(),
                    clones: clones.clone(),
                },
            )
        })
        .collect::<PersistentOrdMap<_, _>>();
    let count = clones.load(Ordering::Relaxed);
    let at = m.get(&319).unwrap().contents.as_ptr();
    let pin = m.pin_entry1266(&319).unwrap();
    assert_eq!(*pin.key_value().0, 319);
    assert_eq!(pin.key_value().1.contents.as_ptr(), at);
    assert_eq!(clones.load(Ordering::Relaxed), count);
    assert!(m.pin_entry1266(&600).is_none());
    m.get_mut(&319).unwrap().contents[0] = 42;
    assert_eq!(m[&319].contents[0], 42);
    drop(m);
    assert_eq!(pin.key_value().1.contents, payload);
    assert_eq!(pin.key_value().1.contents.as_ptr(), at);
    println!(
        "CONT1266_FRONTIER_PIN cloned_values_at_pin=0 payload=4096 exact_leaf_retained=true PASS"
    );
}
