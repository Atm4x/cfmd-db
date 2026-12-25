use super::{RelQueryError, Row};
use kernel_persistent::{PersistentOrdMap, PersistentVec};

pub type CanonicalRowKey = kernel_model::PayloadVec<kernel_semantics::CanonicalEqKey>;

use kernel_semantics::CanonicalEqKey;

/// One reusable canonical tuple scratch. Common narrow relations need no
/// heap scratch; wider tuples use the same domain-owned buffer on every row.
pub(super) enum CanonicalKeyScratch {
    Inline {
        keys: [CanonicalEqKey; 4],
        len: usize,
    },
    Wide(kernel_model::PayloadVec<CanonicalEqKey>),
}

impl CanonicalKeyScratch {
    pub(super) fn new(arity: usize) -> Self {
        if arity <= 4 {
            Self::Inline {
                keys: std::array::from_fn(|_| CanonicalEqKey::Unit),
                len: 0,
            }
        } else {
            Self::Wide(kernel_model::PayloadVec::with_capacity(arity))
        }
    }

    pub(super) fn fill(
        &mut self,
        values: impl IntoIterator<Item = Result<CanonicalEqKey, RelQueryError>>,
    ) -> Result<(), RelQueryError> {
        match self {
            Self::Inline { keys, len } => {
                for key in &mut keys[..*len] {
                    *key = CanonicalEqKey::Unit;
                }
                *len = 0;
                for value in values {
                    let slot = keys
                        .get_mut(*len)
                        .ok_or(RelQueryError::EquivalenceArityMismatch)?;
                    *slot = value?;
                    *len += 1;
                }
            }
            Self::Wide(keys) => {
                keys.truncate(0);
                for value in values {
                    keys.push(value?);
                }
            }
        }
        Ok(())
    }

    pub(super) fn as_slice(&self) -> &[CanonicalEqKey] {
        match self {
            Self::Inline { keys, len } => &keys[..*len],
            Self::Wide(keys) => keys.as_slice(),
        }
    }

    /// Transfer a canonical tuple into an operation-local allocator-owned slab.
    pub(super) fn append_to<A: std::alloc::Allocator>(
        &mut self,
        dest: &mut Vec<CanonicalEqKey, A>,
    ) -> std::ops::Range<usize> {
        let start = dest.len();
        match self {
            Self::Inline { keys, len } => {
                let size = std::mem::take(len);
                dest.extend(
                    keys[..size]
                        .iter_mut()
                        .map(|key| std::mem::replace(key, CanonicalEqKey::Unit)),
                );
            }
            Self::Wide(keys) => {
                dest.extend(
                    keys.iter_mut()
                        .map(|key| std::mem::replace(key, CanonicalEqKey::Unit)),
                );
                keys.truncate(0);
            }
        }
        start..dest.len()
    }

    pub(super) fn take_key_observed1489(
        &mut self,
        work: &mut super::OccurrenceWork1105,
    ) -> Result<CanonicalRowKey, RelQueryError> {
        match self {
            Self::Inline { keys, len } => {
                let count = std::mem::take(len);
                work.admit_b1_tuple1489(
                    count,
                    keys[..count]
                        .iter_mut()
                        .map(|key| Ok(std::mem::replace(key, CanonicalEqKey::Unit))),
                )
            }
            Self::Wide(keys) => {
                let result = work.admit_b1_tuple1489(
                    keys.len(),
                    keys.iter_mut()
                        .map(|key| Ok(std::mem::replace(key, CanonicalEqKey::Unit))),
                );
                keys.truncate(0);
                result
            }
        }
    }

    pub(super) fn take_key(&mut self) -> CanonicalRowKey {
        match self {
            Self::Inline { keys, len } => {
                let size = std::mem::take(len);
                keys[..size]
                    .iter_mut()
                    .map(|key| std::mem::replace(key, CanonicalEqKey::Unit))
                    .collect()
            }
            Self::Wide(keys) => {
                let result = keys
                    .iter_mut()
                    .map(|key| std::mem::replace(key, CanonicalEqKey::Unit))
                    .collect();
                keys.truncate(0);
                result
            }
        }
    }
}

pub fn canonical_row_key(
    row: &Row,
    column_equivalences: &[kernel_types::SemanticId],
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<CanonicalRowKey, RelQueryError> {
    if row.len() != column_equivalences.len() {
        return Err(RelQueryError::EquivalenceArityMismatch);
    }
    CanonicalRowKey::try_from_iter(row.iter().zip(column_equivalences).map(
        |(value, equivalence)| {
            registry
                .canonical_equivalence_key(context, *equivalence, value)
                .map_err(RelQueryError::from)
        },
    ))
}

/// Exact small-multiset certificate for retained Carrier removals. Canonical
/// keys are computed once per row; duplicate classes consume distinct slots.
pub fn canonical_row_mass_eq1076(
    expected: &[Row],
    observed: &[&Row],
    equivalences: &[kernel_types::SemanticId],
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<bool, RelQueryError> {
    if expected.len() != observed.len() {
        return Ok(false);
    }
    if expected.is_empty() {
        return Ok(true);
    }
    if expected.len() <= 4 {
        let arity = equivalences.len();
        let mut keys: [CanonicalKeyScratch; 4] =
            std::array::from_fn(|_| CanonicalKeyScratch::new(0));
        let fill = |scratch: &mut CanonicalKeyScratch, row: &Row| {
            if row.len() != arity {
                return Err(RelQueryError::EquivalenceArityMismatch);
            }
            scratch.fill(row.iter().zip(equivalences).map(|(value, equivalence)| {
                registry
                    .canonical_equivalence_key(context, *equivalence, value)
                    .map_err(RelQueryError::from)
            }))
        };
        for (scratch, row) in keys.iter_mut().zip(expected) {
            if arity > 4 {
                *scratch = CanonicalKeyScratch::new(arity);
            }
            fill(scratch, row)?;
        }
        let mut key = CanonicalKeyScratch::new(arity);
        let mut consumed = 0_u8;
        for row in observed {
            fill(&mut key, row)?;
            let Some(index) =
                keys[..expected.len()]
                    .iter()
                    .enumerate()
                    .position(|(i, candidate)| {
                        consumed & (1 << i) == 0 && candidate.as_slice() == key.as_slice()
                    })
            else {
                return Ok(false);
            };
            consumed |= 1 << index;
        }
        return Ok(true);
    }
    let mut left = Vec::with_capacity_in(expected.len(), cfmd_allocator::HistoryScratchAllocation);
    let mut right = Vec::with_capacity_in(observed.len(), cfmd_allocator::HistoryScratchAllocation);
    for row in expected {
        left.push(canonical_row_key(row, equivalences, context, registry)?);
    }
    for row in observed {
        right.push(canonical_row_key(row, equivalences, context, registry)?);
    }
    left.sort_unstable();
    right.sort_unstable();
    Ok(left == right)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct CanonicalRowPositionIndex {
    by_key: PersistentOrdMap<CanonicalRowKey, PersistentVec<usize>>,
    by_position: PersistentVec<CanonicalRowKey>,
    bucket_slot_by_position: PersistentVec<usize>,
}

impl CanonicalRowPositionIndex {
    pub(super) fn remove_position(&mut self, position: usize) {
        let last_position = self
            .by_position
            .len()
            .checked_sub(1)
            .expect("validated canonical Scan removal requires a row");
        let key = self.by_position[position].clone();
        let bucket_slot = self.bucket_slot_by_position[position];
        let mut bucket = self
            .by_key
            .get(key.as_ref())
            .cloned()
            .expect("validated canonical Scan removal key must exist");
        let removed_position = bucket.swap_remove(bucket_slot);
        debug_assert_eq!(removed_position, position);
        if bucket_slot < bucket.len() {
            let bucket_moved_position = bucket[bucket_slot];
            self.bucket_slot_by_position[bucket_moved_position] = bucket_slot;
        }
        if bucket.is_empty() {
            self.by_key.remove(&key);
        } else {
            self.by_key.insert(key, bucket);
        }
        if position != last_position {
            let moved_key = self.by_position[last_position].clone();
            let moved_bucket_slot = self.bucket_slot_by_position[last_position];
            let mut moved_bucket = self
                .by_key
                .get(moved_key.as_ref())
                .cloned()
                .expect("moved canonical Scan key must exist");
            debug_assert_eq!(moved_bucket[moved_bucket_slot], last_position);
            moved_bucket.set(moved_bucket_slot, position);
            self.by_key.insert(moved_key.clone(), moved_bucket);
            self.by_position.set(position, moved_key);
            self.bucket_slot_by_position
                .set(position, moved_bucket_slot);
        }
        self.by_position.pop();
        self.bucket_slot_by_position.pop();
    }

    pub(super) fn replace_position(&mut self, position: usize, key: CanonicalRowKey) {
        let old_key = self.by_position[position].clone();
        if old_key == key {
            return;
        }
        let slot = self.bucket_slot_by_position[position];
        let mut old_bucket = self
            .by_key
            .get(&old_key)
            .cloned()
            .expect("certified Scan position must have an indexed key");
        debug_assert_eq!(old_bucket[slot], position);
        old_bucket.swap_remove(slot);
        if slot < old_bucket.len() {
            self.bucket_slot_by_position.set(old_bucket[slot], slot);
        }
        if old_bucket.is_empty() {
            self.by_key.remove(&old_key);
        } else {
            self.by_key.insert(old_key, old_bucket);
        }
        let (shared, mut bucket) = self.by_key.get_key_value(&key).map_or_else(
            || (key, PersistentVec::default()),
            |(existing, bucket)| (existing.clone(), bucket.clone()),
        );
        let target_slot = bucket.len();
        bucket.push(position);
        self.by_key.insert(shared.clone(), bucket);
        self.by_position.set(position, shared);
        self.bucket_slot_by_position.set(position, target_slot);
    }

    pub(super) fn push_key(&mut self, key: CanonicalRowKey) {
        let position = self.by_position.len();
        let (shared_key, mut bucket) = self.by_key.get_key_value(&key).map_or_else(
            || (key, PersistentVec::default()),
            |(shared, bucket)| (shared.clone(), bucket.clone()),
        );
        let bucket_slot = bucket.len();
        bucket.push(position);
        self.by_key.insert(shared_key.clone(), bucket);
        self.by_position.push(shared_key);
        self.bucket_slot_by_position.push(bucket_slot);
    }

    pub(super) fn positions(&self, key: &CanonicalRowKey) -> Option<&PersistentVec<usize>> {
        self.by_key.get(key)
    }
}

pub(super) fn canonical_row_position_index(
    rows: &[Row],
    column_equivalences: &[kernel_types::SemanticId],
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<CanonicalRowPositionIndex, RelQueryError> {
    canonical_row_position_index_sealed1597(rows, column_equivalences, context, registry)
}

pub(super) fn canonical_row_position_index_from_keys<'a>(
    keys: impl IntoIterator<Item = &'a CanonicalRowKey>,
) -> CanonicalRowPositionIndex {
    let mut by_key = PersistentOrdMap::<CanonicalRowKey, PersistentVec<usize>>::default();
    let mut by_position = PersistentVec::default();
    let mut bucket_slot_by_position = PersistentVec::default();
    for (index, key) in keys.into_iter().enumerate() {
        let (shared_key, mut bucket) = by_key.get_key_value(key).map_or_else(
            || (key.clone(), PersistentVec::default()),
            |(shared, bucket)| (shared.clone(), bucket.clone()),
        );
        let bucket_slot = bucket.len();
        bucket.push(index);
        by_key.insert(shared_key.clone(), bucket);
        by_position.push(shared_key);
        bucket_slot_by_position.push(bucket_slot);
    }
    CanonicalRowPositionIndex {
        by_key,
        by_position,
        bucket_slot_by_position,
    }
}

#[cfg(test)]
mod position_index_tests {
    use super::*;
    use kernel_semantics::CanonicalEqKey;

    fn key(value: i64) -> CanonicalRowKey {
        vec![CanonicalEqKey::I64(value)].into()
    }

    #[test]
    fn cont1076_canonical_mass_matches_sorted_oracle() {
        use kernel_model::Value;
        use kernel_schema::{Schema, SemanticContext, SemanticEnvironment};
        use kernel_semantics::{EquivalenceModule, SemanticRegistry};
        use kernel_types::{SchemaRevisionId, SemanticEnvId, SemanticId};
        let gamma = SemanticId::new(1076);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::TextAsciiCaseInsensitive);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1076));
        environment.pin_module(gamma, digest);
        let context = SemanticContext {
            schema: Schema::new(SchemaRevisionId::new(1076)),
            environment,
        };
        for width in [1, 4, 5, 12] {
            let eq = vec![gamma; width];
            for n in 0..=32 {
                let expected = (0..n)
                    .map(|i| vec![Value::Text(format!("class{}", i % 3).into()); width])
                    .collect::<Vec<_>>();
                let mut observed = (0..n)
                    .rev()
                    .map(|i| vec![Value::Text(format!("CLASS{}", i % 3).into()); width])
                    .collect::<Vec<_>>();
                for corruption in 0..3 {
                    let refs = observed.iter().collect::<Vec<_>>();
                    let mut l = expected
                        .iter()
                        .map(|row| canonical_row_key(row, &eq, &context, &registry).unwrap())
                        .collect::<Vec<_>>();
                    let mut r = observed
                        .iter()
                        .map(|row| canonical_row_key(row, &eq, &context, &registry).unwrap())
                        .collect::<Vec<_>>();
                    l.sort_unstable();
                    r.sort_unstable();
                    assert_eq!(
                        canonical_row_mass_eq1076(&expected, &refs, &eq, &context, &registry)
                            .unwrap(),
                        l == r
                    );
                    if let Some(row) = observed.first_mut() {
                        row[0] = Value::Text(format!("alter{corruption}").into());
                    }
                }
                if n > 0 {
                    observed[0].pop();
                    assert!(
                        canonical_row_mass_eq1076(
                            &expected,
                            &observed.iter().collect::<Vec<_>>(),
                            &eq,
                            &context,
                            &registry
                        )
                        .is_err()
                    );
                }
            }
        }
    }

    #[test]
    fn position_index_shares_one_canonical_payload_per_gamma_class() {
        let keys = [key(1), key(1), key(2), key(1), key(2)];
        let index = canonical_row_position_index_from_keys(keys.iter());

        assert_eq!(index.by_key.len(), 2);
        assert_eq!(index.by_position.len(), 5);
        for shared in &index.by_position {
            let (class_key, _) = index
                .by_key
                .get_key_value(shared.as_ref())
                .expect("position key must have canonical class");
            assert!(shared.ptr_eq(class_key));
        }
    }

    #[test]
    fn position_index_swap_remove_preserves_shared_class_payloads() {
        let keys = [key(1), key(2), key(1), key(3)];
        let mut index = canonical_row_position_index_from_keys(keys.iter());
        index.remove_position(1);
        index.push_key(key(3));

        for shared in &index.by_position {
            let (class_key, _) = index
                .by_key
                .get_key_value(shared.as_ref())
                .expect("position key must have canonical class");
            assert!(shared.ptr_eq(class_key));
        }
        assert_eq!(index.positions(&key(1)).unwrap().len(), 2);
        assert_eq!(index.positions(&key(3)).unwrap().len(), 2);
    }

    #[test]
    #[ignore = "manual release-mode shared canonical position-index hostile benchmark"]
    fn shared_key_position_index_scale_benchmark() {
        use std::time::Instant;

        for (label, keys) in [
            ("unique-100k", (0..100_000_i64).map(key).collect::<Vec<_>>()),
            (
                "repeated-100k-1024-classes",
                (0..100_000_i64)
                    .map(|value| key(value % 1024))
                    .collect::<Vec<_>>(),
            ),
        ] {
            let started = Instant::now();
            let mut index = canonical_row_position_index_from_keys(keys.iter());
            let build_ms = started.elapsed().as_secs_f64() * 1_000.0;
            let started = Instant::now();
            for turn in 0..10_000_i64 {
                index.remove_position(index.by_position.len() / 2);
                index.push_key(key(turn % 1024));
            }
            let churn_ms = started.elapsed().as_secs_f64() * 1_000.0;
            eprintln!(
                "shared position index {label}: build_ms={build_ms:.3} churn10k_ms={churn_ms:.3} classes={}",
                index.by_key.len()
            );
        }
    }
}

/// Private, move-only construction state. No handles/borrowed views escape.
struct UnsealedPositions1597 {
    by_key: PersistentOrdMap<CanonicalRowKey, PersistentVec<usize>>,
    by_position: PersistentVec<CanonicalRowKey>,
    bucket_slot_by_position: PersistentVec<usize>,
}

impl UnsealedPositions1597 {
    fn new() -> Self {
        Self {
            by_key: PersistentOrdMap::default(),
            by_position: PersistentVec::default(),
            bucket_slot_by_position: PersistentVec::default(),
        }
    }
    fn push_checked(mut self, scratch: &mut CanonicalKeyScratch, position: usize) -> Self {
        let (first, slot) =
            if let Some((representative, _)) = self.by_key.get_key_value(scratch.as_slice()) {
                let first = representative.clone();
                let bucket = self
                    .by_key
                    .get_mut(scratch.as_slice())
                    .expect("stable owned index key");
                let slot = bucket.len();
                bucket.push(position);
                (first, slot)
            } else {
                let first = scratch.take_key();
                let mut bucket = PersistentVec::default();
                bucket.push(position);
                let (next, _) = self.by_key.into_insert1085(first.clone(), bucket);
                self.by_key = next;
                (first, 0)
            };
        self.by_position.push(first);
        self.bucket_slot_by_position.push(slot);
        self
    }
    fn seal(self) -> CanonicalRowPositionIndex {
        CanonicalRowPositionIndex {
            by_key: self.by_key,
            by_position: self.by_position,
            bucket_slot_by_position: self.bucket_slot_by_position,
        }
    }
}

#[inline(never)]
fn canonical_row_position_index_sealed1597(
    rows: &[Row],
    column_equivalences: &[kernel_types::SemanticId],
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
) -> Result<CanonicalRowPositionIndex, RelQueryError> {
    let mut open = UnsealedPositions1597::new();
    let mut scratch = CanonicalKeyScratch::new(column_equivalences.len());
    for (index, row) in rows.iter().enumerate() {
        if row.len() != column_equivalences.len() {
            return Err(RelQueryError::EquivalenceArityMismatch);
        }
        scratch.fill(row.iter().zip(column_equivalences).map(|(value, eq)| {
            registry
                .canonical_equivalence_key(context, *eq, value)
                .map_err(Into::into)
        }))?;
        open = open.push_checked(&mut scratch, index);
    }
    Ok(open.seal())
}
