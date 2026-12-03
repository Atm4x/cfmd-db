//! CONT55: exact B1 occurrence effect without an eagerly constructed successor.
//! No physical identity is inferred from semantic handle coordinates.
use super::{RelQueryError, RelationBaseWitness, RelationDelta, cont45_first_brick::derive_prefix};
use kernel_types::{RevisionId, StableRowHandle};

#[derive(Debug)]
pub struct ExactOccurrenceEffect<'a> {
    source: &'a RelationBaseWitness,
    delta: &'a RelationDelta,
    target: RevisionId,
    removed: Vec<StableRowHandle>,
    removed_positions: Vec<usize>,
    inserted: Vec<StableRowHandle>,
}

impl ExactOccurrenceEffect<'_> {
    #[must_use]
    pub fn certifies(
        &self,
        source: &RelationBaseWitness,
        target: RevisionId,
        delta: &RelationDelta,
    ) -> bool {
        self.source.revision == source.revision
            && std::sync::Arc::ptr_eq(&self.source.authority, &source.authority)
            && self.target == target
            && self.delta == delta
    }
    #[must_use]
    pub fn removed_handles(&self) -> &[StableRowHandle] {
        &self.removed
    }
    #[must_use]
    pub fn removed_positions(&self) -> &[usize] {
        &self.removed_positions
    }
    #[must_use]
    pub fn inserted_handles(&self) -> &[StableRowHandle] {
        &self.inserted
    }
}

impl RelationBaseWitness {
    /// Derive only exact FIFO/Set occurrences and coordinates; no successor witness.
    pub fn derive_exact_occurrence_effect<'a>(
        &'a self,
        target: RevisionId,
        delta: &'a RelationDelta,
    ) -> Result<ExactOccurrenceEffect<'a>, RelQueryError> {
        let prefix = derive_prefix(self, delta, target)?;
        debug_assert!(prefix.certifies(self, target, delta));
        debug_assert!(prefix.next_slot >= self.next_occurrence_slot);
        debug_assert!(
            prefix
                .touched
                .values()
                .all(|v| v.inserted.len() <= prefix.inserted.len())
        );
        debug_assert_eq!(prefix.emitted_order().count(), prefix.inserted.len());
        let mut removed_positions = prefix
            .removed
            .iter()
            .map(|r| r.source_position)
            .collect::<Vec<_>>();
        removed_positions.sort_unstable();
        if removed_positions.windows(2).any(|w| w[0] == w[1]) {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        Ok(ExactOccurrenceEffect {
            source: self,
            delta,
            target,
            removed: prefix.removed.into_iter().map(|r| r.handle).collect(),
            removed_positions,
            inserted: prefix.inserted.into_iter().map(|r| r.handle).collect(),
        })
    }
}

/// CONT56 experimental B3 seam: the *one* immutable successor authority is
/// source + exact B1 transition, not a second eager Γ/ordered/history witness.
/// The source root is persistent-COW shared; branch token distinguishes sibling
/// transitions even when their revision IDs are equal.  Full freeze is explicit.
#[derive(Debug, Clone)]
pub struct DeferredOccurrenceAuthority {
    source: RelationBaseWitness,
    delta: RelationDelta,
    target: RevisionId,
    removed: Vec<StableRowHandle>,
    removed_positions: Vec<usize>,
    inserted: Vec<StableRowHandle>,
    branch: std::sync::Arc<()>,
}

impl ExactOccurrenceEffect<'_> {
    #[must_use]
    pub fn to_deferred_authority(&self) -> DeferredOccurrenceAuthority {
        DeferredOccurrenceAuthority {
            source: self.source.clone(),
            delta: self.delta.clone(),
            target: self.target,
            removed: self.removed.clone(),
            removed_positions: self.removed_positions.clone(),
            inserted: self.inserted.clone(),
            branch: std::sync::Arc::new(()),
        }
    }
}

impl DeferredOccurrenceAuthority {
    /// Exact increasing source ordinals of B1 removals. Borrowed from the
    /// certified receipt; no order index or transient sort is required.
    #[must_use]
    pub fn removed_source_positions(&self) -> &[usize] {
        &self.removed_positions
    }

    /// Fail-closed proof that a Carrier mutation set is *exactly* the B1 receipt
    /// on the same source authority. This proof does not require a successor AVL.
    pub fn certifies_carrier_transition(
        &self,
        source: &RelationBaseWitness,
        relation: kernel_types::SemanticId,
        commit: &kernel_semantics::CarrierCommitEffect,
    ) -> bool {
        use kernel_semantics::{CarrierMutation, CarrierOwner};
        if self.source.revision != source.revision
            || self.source.relation != relation
            || !std::sync::Arc::ptr_eq(&self.source.authority, &source.authority)
            || commit.source_revision() != self.source.revision
            || commit.target_revision() != self.target
        {
            return false;
        }
        // CONT59: exact singleton is a complete certificate, not a heuristic.
        // The general unordered multi-effect proof remains below.
        if commit.mutations().len() == 1
            && self.removed.is_empty()
            && self.inserted.len() == 1
            && self.delta.removed.is_empty()
            && self.delta.inserted.len() == 1
        {
            return matches!(
                &commit.mutations()[0],
                CarrierMutation::Create { new }
                    if new.owner() == CarrierOwner::Relation(relation)
                        && new.occurrence() == self.inserted[0]
                        && new.relation_row() == Some(&self.delta.inserted[0])
            );
        }
        let mut removed = std::collections::BTreeMap::new();
        let mut inserted = std::collections::BTreeMap::new();
        for mutation in commit.mutations() {
            if mutation.owner() != CarrierOwner::Relation(relation) {
                continue;
            }
            match mutation {
                CarrierMutation::Create { new } => {
                    let Some(row) = new.relation_row() else {
                        return false;
                    };
                    if inserted.insert(new.occurrence(), row).is_some() {
                        return false;
                    }
                }
                CarrierMutation::Delete {
                    source: old_source,
                    old,
                } => {
                    if old_source.owner != CarrierOwner::Relation(relation)
                        || old_source.occurrence != old.occurrence()
                    {
                        return false;
                    }
                    let Some(row) = old.relation_row() else {
                        return false;
                    };
                    if removed.insert(old.occurrence(), row).is_some() {
                        return false;
                    }
                }
                CarrierMutation::Update { .. } => return false,
            }
        }
        if removed.len() != self.removed.len()
            || inserted.len() != self.inserted.len()
            || self.removed.len() != self.delta.removed.len()
            || self.inserted.len() != self.delta.inserted.len()
        {
            return false;
        }
        // Deletion is canonical-equivalence based (not necessarily byte-equal
        // to the source row); creations carry the exact typed delta payload.
        for (handle, wanted) in self.removed.iter().zip(&self.delta.removed) {
            let Some(actual) = removed.get(handle) else {
                return false;
            };
            if self.source.canonical_key(wanted).ok() != self.source.canonical_key(actual).ok() {
                return false;
            }
        }
        for (handle, wanted) in self.inserted.iter().zip(&self.delta.inserted) {
            if inserted.get(handle).is_none_or(|actual| *actual != wanted) {
                return false;
            }
        }
        true
    }

    #[must_use]
    pub fn same_branch(&self, other: &Self) -> bool {
        std::sync::Arc::ptr_eq(&self.branch, &other.branch)
    }

    #[must_use]
    pub fn source_revision(&self) -> RevisionId {
        self.source.revision
    }

    #[must_use]
    pub fn target_revision(&self) -> RevisionId {
        self.target
    }

    #[must_use]
    pub fn occurrence_count(&self) -> usize {
        self.source.occurrence_count() - self.removed.len() + self.inserted.len()
    }

    /// Rank/select under source-handle monotonic allocation without constructing
    /// the successor ordered AVL.  Positions of removed handles are sorted.
    #[must_use]
    pub fn logical_position_of_handle(&self, handle: StableRowHandle) -> Option<usize> {
        if let Some(source_rank) = self.source.logical_position_of_handle(handle) {
            return match self.removed_positions.binary_search(&source_rank) {
                Ok(_) => None,
                Err(removed_before) => Some(source_rank - removed_before),
            };
        }
        let fresh_rank = self.inserted.iter().position(|fresh| *fresh == handle)?;
        Some(self.source.occurrence_count() - self.removed.len() + fresh_rank)
    }

    /// Explicit O(n) reader: the cost must be charged to a consumer needing
    /// every occurrence, and is not part of rank/count queries.
    #[must_use]
    pub fn iter_handles_in_logical_order(&self) -> impl Iterator<Item = StableRowHandle> + '_ {
        self.source
            .ordered_occurrences
            .iter()
            .enumerate()
            .filter_map(|(index, (handle, _))| {
                self.removed_positions
                    .binary_search(&index)
                    .is_err()
                    .then_some(*handle)
            })
            .chain(self.inserted.iter().copied())
    }

    pub fn handles_in_logical_order(&self) -> Vec<StableRowHandle> {
        let mut result = self
            .source
            .occurrence_handles_in_logical_order()
            .into_iter()
            .enumerate()
            .filter_map(|(index, handle)| {
                self.removed_positions
                    .binary_search(&index)
                    .is_err()
                    .then_some(handle)
            })
            .collect::<Vec<_>>();
        result.extend(self.inserted.iter().copied());
        result
    }

    /// Explicit terminal freeze, never implicit during construction.  If the
    /// accepted B1 receipt fails to match, reject rather than silently rebuild.
    pub fn materialize(
        &self,
        registry: &kernel_semantics::SemanticRegistry,
    ) -> Result<RelationBaseWitness, RelQueryError> {
        self.source
            .advance_with_expected_handles(
                self.target,
                &self.delta,
                &self.removed,
                &self.inserted,
                registry,
            )?
            .ok_or(RelQueryError::InconsistentIncrementalDelta)
    }
}
