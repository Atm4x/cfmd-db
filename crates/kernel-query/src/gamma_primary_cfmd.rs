//! Certified carrier-facing Γ-cell transition experiment.
//!
//! This is an opt-in semantic owner, not the physical store or a production
//! replacement for the published `RuntimeRevisionBundle`.
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

use kernel_model::{Carrier, CarrierOwner, SharedRelationRows};
use kernel_persistent::{PersistentOrdMap, PersistentOrdSet};
use kernel_schema::SemanticContext;
use kernel_semantics::{CanonicalEqKey, CarrierCommitEffect, CarrierMutation, SemanticRegistry};
use kernel_types::{RevisionId, SemanticId, SemanticRevision, StableRowHandle};

use crate::{
    AggregateSpec, DeferredOccurrenceAuthority, RelExpr, RelQueryError, RelType,
    RelationBaseWitness, RelationDelta, Row,
};

#[derive(Debug, Clone, PartialEq, Eq)]
enum GammaMembers {
    Retained(PersistentOrdMap<StableRowHandle, Arc<Carrier>>),
    SourceBound(PersistentOrdSet<StableRowHandle>),
}

impl Default for GammaMembers {
    fn default() -> Self {
        Self::Retained(PersistentOrdMap::default())
    }
}

impl GammaMembers {
    fn len(&self) -> usize {
        match self {
            Self::Retained(rows) => rows.len(),
            Self::SourceBound(handles) => handles.len(),
        }
    }
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
    fn contains(&self, handle: &StableRowHandle) -> bool {
        match self {
            Self::Retained(rows) => rows.contains_key(handle),
            Self::SourceBound(handles) => handles.contains(handle),
        }
    }
    fn handles(&self) -> Box<dyn Iterator<Item = StableRowHandle> + '_> {
        match self {
            Self::Retained(rows) => Box::new(rows.keys().copied()),
            Self::SourceBound(handles) => Box::new(handles.iter().copied()),
        }
    }
    fn carrier(
        &self,
        handle: StableRowHandle,
        view: Option<&GammaAuthoritativeRowView>,
    ) -> Option<Arc<Carrier>> {
        match self {
            Self::Retained(rows) => rows.get(&handle).cloned(),
            Self::SourceBound(handles) if handles.contains(&handle) => {
                view.and_then(|view| view.carrier(handle))
            }
            Self::SourceBound(_) => None,
        }
    }
    fn insert(&mut self, handle: StableRowHandle, carrier: &Arc<Carrier>) -> bool {
        match self {
            Self::Retained(rows) => rows.insert(handle, Arc::clone(carrier)).is_none(),
            Self::SourceBound(handles) => handles.insert(handle),
        }
    }
    fn remove(&mut self, handle: &StableRowHandle) -> bool {
        match self {
            Self::Retained(rows) => rows.remove(handle).is_some(),
            Self::SourceBound(handles) => handles.remove(handle),
        }
    }
    fn compact(&mut self) {
        if let Self::Retained(rows) = self {
            let handles = PersistentOrdSet::from_sorted_unique(rows.keys().copied().collect())
                .expect("unique ordered Gamma membership");
            *self = Self::SourceBound(handles);
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct GammaCell {
    left: GammaMembers,
    right: GammaMembers,
    left_xor: u128,
}

impl GammaCell {
    fn gamma(&self) -> u128 {
        (self.left.len() as u128) * (self.right.len() as u128)
    }
    fn anti(&self) -> usize {
        if self.right.is_empty() {
            self.left.len()
        } else {
            0
        }
    }
    fn anti_xor(&self) -> u128 {
        if self.right.is_empty() {
            self.left_xor
        } else {
            0
        }
    }
}

fn semantic_word(h: StableRowHandle) -> u128 {
    ((h.slot as u128) << 64) | u128::from(h.generation)
}

/// A physical-root-backed reader. Implementations must be issued only after
/// independent source-epoch admission; this interface never authorizes a root.
/// Reconstructing one Carrier on demand does not retain a second row catalog.
pub trait GammaPhysicalCarrierReader404: std::fmt::Debug + Send + Sync {
    fn as_any(&self) -> &dyn std::any::Any;
    fn len(&self) -> usize;
    fn occurrence_birth_at(&self, rank: usize) -> Option<(StableRowHandle, RevisionId)>;
    fn carrier_at(&self, rank: usize) -> Option<Arc<Carrier>>;
    fn carrier_rank(&self, handle: StableRowHandle) -> Option<usize>;
}

#[derive(Debug, Clone)]
enum GammaRowBacking404 {
    Retained(SharedRelationRows),
    Physical(Arc<dyn GammaPhysicalCarrierReader404>),
}

impl PartialEq for GammaRowBacking404 {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Retained(a), Self::Retained(b)) => a == b,
            (Self::Physical(a), Self::Physical(b)) => Arc::ptr_eq(a, b),
            _ => false,
        }
    }
}
impl Eq for GammaRowBacking404 {}

impl GammaRowBacking404 {
    fn len(&self) -> usize {
        match self {
            Self::Retained(rows) => rows.len(),
            Self::Physical(reader) => reader.len(),
        }
    }
    fn carrier_at(&self, rank: usize) -> Option<Arc<Carrier>> {
        match self {
            Self::Retained(rows) => rows.carrier_at(rank).cloned(),
            Self::Physical(reader) => reader.carrier_at(rank),
        }
    }
    fn carrier_rank_in_order(&self, handle: StableRowHandle) -> Option<usize> {
        match self {
            Self::Retained(rows) => rows.carrier_rank_in_order(handle),
            Self::Physical(reader) => reader.carrier_rank(handle),
        }
    }
    fn shares_storage_with(&self, other: &SharedRelationRows) -> bool {
        match self {
            Self::Retained(rows) => rows.shares_storage_with(other),
            Self::Physical(_) => false,
        }
    }
    fn patch_carriers_persistent(
        &self,
        relation: SemanticId,
        removed: &[usize],
        inserted: Vec<Arc<Carrier>>,
    ) -> Option<SharedRelationRows> {
        match self {
            Self::Retained(rows) => rows.patch_carriers_persistent(relation, removed, inserted),
            // A physical-backed Γ reader must never silently materialize a
            // second retained Carrier-row world. Its successor must come
            // from the independently certified physical B1 transition.
            Self::Physical(_) => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GammaAuthoritativeRowView {
    rows: GammaRowBacking404,
    source_revision: RevisionId,
    certified_transition: Option<(RevisionId, RevisionId)>,
}

impl GammaAuthoritativeRowView {
    pub fn bind(
        witness: &RelationBaseWitness,
        rows: &SharedRelationRows,
    ) -> Result<Self, RelQueryError> {
        if !rows.is_carrier_owned() || witness.occurrence_count() != rows.len() {
            eprintln!(
                "RND_DIAG|bind count|owned={}|witness={}|rows={}",
                rows.is_carrier_owned(),
                witness.occurrence_count(),
                rows.len()
            );
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        for (position, handle) in witness
            .iter_occurrence_handles_in_logical_order()
            .enumerate()
        {
            if rows
                .carrier_at(position)
                .is_none_or(|c| c.occurrence() != handle)
            {
                eprintln!(
                    "RND_DIAG|bind order|position={position}|wanted={handle:?}|actual={:?}",
                    rows.carrier_at(position).map(|c| c.occurrence())
                );
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
        }
        Ok(Self {
            rows: GammaRowBacking404::Retained(rows.clone()),
            source_revision: witness.revision(),
            certified_transition: None,
        })
    }

    /// Bound to the same independently admitted B1 authority as the runtime.
    /// The reader is never a second owner of relation-row values.
    pub fn bind_physical404(
        witness: &RelationBaseWitness,
        reader: Arc<dyn GammaPhysicalCarrierReader404>,
    ) -> Result<Self, RelQueryError> {
        if reader.len() != witness.occurrence_count() {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        for (rank, handle) in witness
            .iter_occurrence_handles_in_logical_order()
            .enumerate()
        {
            let (issued_handle, birth) = reader
                .occurrence_birth_at(rank)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            if issued_handle != handle
                || reader.carrier_rank(handle) != Some(rank)
                || birth > witness.revision()
            {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
        }
        Ok(Self {
            rows: GammaRowBacking404::Physical(reader),
            source_revision: witness.revision(),
            certified_transition: None,
        })
    }

    /// Exact, source-relative Γ transition to a physical-root-backed target.
    /// Unlike the retained-row successor, this never installs SharedRelationRows
    /// into the authoritative Γ-frame. Proves the entire surviving B1 mapping,
    /// plus every removed/created/updated Carrier identity and birth epoch.
    pub fn successor_from_physical404(
        &self,
        relation: SemanticId,
        source: &RelationBaseWitness,
        target: &RelationBaseWitness,
        target_reader: Arc<dyn GammaPhysicalCarrierReader404>,
        commit: &CarrierCommitEffect,
    ) -> Result<Self, RelQueryError> {
        use std::collections::BTreeMap;
        if source.occurrence_count() != self.rows.len() {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        let target_view = Self::bind_physical404(target, target_reader)?;
        let mut mutations =
            BTreeMap::<StableRowHandle, (Option<Arc<Carrier>>, Option<Arc<Carrier>>)>::new();
        for mutation in commit.mutations() {
            if mutation.owner() != CarrierOwner::Relation(relation) {
                continue;
            }
            let (old, new) = match mutation {
                CarrierMutation::Create { new } => (None, Some(Arc::clone(new))),
                CarrierMutation::Delete { old, .. } => (Some(Arc::clone(old)), None),
                CarrierMutation::Update { old, new, .. } => {
                    if old.occurrence() != new.occurrence() {
                        return Err(RelQueryError::InconsistentIncrementalDelta);
                    }
                    (Some(Arc::clone(old)), Some(Arc::clone(new)))
                }
            };
            let handle = old
                .as_ref()
                .or(new.as_ref())
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?
                .occurrence();
            if mutations.insert(handle, (old, new)).is_some() {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
        }
        let same = |actual: &Carrier, expected: &Carrier| {
            actual.owner() == expected.owner()
                && actual.occurrence() == expected.occurrence()
                && actual.source_revision() == expected.source_revision()
                && actual.relation_row() == expected.relation_row()
        };
        for (rank, handle) in source
            .iter_occurrence_handles_in_logical_order()
            .enumerate()
        {
            let old = self
                .rows
                .carrier_at(rank)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            if old.occurrence() != handle || old.owner() != CarrierOwner::Relation(relation) {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            let mutation = mutations.get(&handle);
            if let Some((Some(expected), _)) = mutation {
                if !same(&old, expected) {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                }
            } else if mutation.is_some() {
                // A Create cannot reuse a source occurrence.
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            let expected_new = match mutation {
                Some((_, Some(new))) => Some(new.as_ref()),
                Some((_, None)) => None,
                None => Some(old.as_ref()),
            };
            match (target_view.carrier(handle), expected_new) {
                (Some(actual), Some(expected)) => {
                    let expected_birth = match mutation {
                        Some((Some(old), Some(_))) => old.source_revision(),
                        _ => expected.source_revision(),
                    };
                    if actual.owner() != expected.owner()
                        || actual.occurrence() != expected.occurrence()
                        || actual.source_revision() != expected_birth
                        || actual.relation_row() != expected.relation_row()
                    {
                        return Err(RelQueryError::InconsistentIncrementalDelta);
                    }
                }
                (None, None) => {}
                _ => return Err(RelQueryError::InconsistentIncrementalDelta),
            }
        }
        for handle in target.iter_occurrence_handles_in_logical_order() {
            if source.logical_position_of_handle(handle).is_some() {
                continue;
            }
            let Some((None, Some(expected))) = mutations.get(&handle) else {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            };
            let actual = target_view
                .carrier(handle)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            if !same(&actual, expected) {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
        }
        Ok(Self {
            certified_transition: Some((commit.source_revision(), commit.target_revision())),
            ..target_view
        })
    }

    /// CONT405: consumes the *same* source-bound P08/B1 advance which the
    /// physical P09 producer already admitted. No full source/target rank
    /// scan is repeated here. Unchanged survivors are authorized by the
    /// immutable B1 receipt, not by equality of independent row catalogs.
    pub fn successor_from_certified_physical405(
        &self,
        relation: SemanticId,
        source: &RelationBaseWitness,
        target: &RelationBaseWitness,
        target_reader: Arc<dyn GammaPhysicalCarrierReader404>,
        advance: &crate::RelationBaseDeltaAdvance,
        delta: &RelationDelta,
        commit: &CarrierCommitEffect,
    ) -> Result<Self, RelQueryError> {
        let invalid = || RelQueryError::InconsistentIncrementalDelta;
        if source.occurrence_count() != self.rows.len()
            || target_reader.len() != target.occurrence_count()
            || source.relation() != relation
            || target.relation() != relation
            || commit.source_revision() != source.revision()
            || commit.target_revision() != target.revision()
            || !advance.certifies_transition(source, target.revision(), delta)
            || !advance.successor().certifies_same_base(target)
        {
            return Err(invalid());
        }
        let mut deletions = BTreeSet::new();
        let mut insertions = BTreeSet::new();
        for mutation in commit.mutations() {
            if mutation.owner() != CarrierOwner::Relation(relation) {
                continue;
            }
            let same = |actual: &Carrier, expected: &Carrier| {
                actual.owner() == expected.owner()
                    && actual.occurrence() == expected.occurrence()
                    && actual.source_revision() == expected.source_revision()
                    && actual.relation_row() == expected.relation_row()
            };
            match mutation {
                CarrierMutation::Delete { source: bound, old } => {
                    let handle = old.occurrence();
                    if bound.revision != commit.source_revision()
                        || bound.owner != CarrierOwner::Relation(relation)
                        || bound.occurrence != handle
                        || !deletions.insert(handle)
                        || target.logical_position_of_handle(handle).is_some()
                    {
                        return Err(invalid());
                    }
                    let actual = self.carrier(handle).ok_or_else(invalid)?;
                    if !same(&actual, old) {
                        return Err(invalid());
                    }
                }
                CarrierMutation::Create { new } => {
                    let handle = new.occurrence();
                    if !insertions.insert(handle)
                        || source.logical_position_of_handle(handle).is_some()
                    {
                        return Err(invalid());
                    }
                    let rank = target
                        .logical_position_of_handle(handle)
                        .ok_or_else(invalid)?;
                    let actual = target_reader.carrier_at(rank).ok_or_else(invalid)?;
                    if target_reader.carrier_rank(handle) != Some(rank) || !same(&actual, new) {
                        return Err(invalid());
                    }
                }
                // P08 canonical relation changes are deletion/creation effects.
                // The full-row mutation family has no matching source-issued
                // P08 receipt and must never be silently accepted here.
                CarrierMutation::Update { .. } => return Err(invalid()),
            }
        }
        if deletions.len() != advance.removed_handles().len()
            || insertions.len() != advance.inserted_handles().len()
            || !advance
                .removed_handles()
                .iter()
                .all(|h| deletions.contains(h))
            || !advance
                .inserted_handles()
                .iter()
                .all(|h| insertions.contains(h))
        {
            return Err(invalid());
        }
        Ok(Self {
            rows: GammaRowBacking404::Physical(target_reader),
            source_revision: target.revision(),
            certified_transition: Some((commit.source_revision(), commit.target_revision())),
        })
    }

    /// CONT405: unchanged dependency of a Gamma/AntiJoin pair. Its immutable
    /// physical leaf was independently admitted as an identity lift by P09;
    /// neither a second B1 successor nor a full-row scan is warranted.
    pub fn successor_from_certified_identity405(
        &self,
        target_revision: RevisionId,
        target_reader: Arc<dyn GammaPhysicalCarrierReader404>,
    ) -> Result<Self, RelQueryError> {
        if !self.physical_backed404() || self.rows.len() != target_reader.len() {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        Ok(Self {
            rows: GammaRowBacking404::Physical(target_reader),
            source_revision: target_revision,
            certified_transition: None,
        })
    }

    pub fn successor_from_carrier_effect(
        &self,
        relation: SemanticId,
        target: &RelationBaseWitness,
        commit: &CarrierCommitEffect,
    ) -> Result<Self, RelQueryError> {
        let mut removed_positions = Vec::new();
        let mut inserted = Vec::new();
        for mutation in commit.mutations() {
            if mutation.owner() != CarrierOwner::Relation(relation) {
                continue;
            }
            match mutation {
                CarrierMutation::Create { new } => {
                    if self.carrier(new.occurrence()).is_some() {
                        return Err(RelQueryError::InconsistentIncrementalDelta);
                    }
                    inserted.push(Arc::clone(new));
                }
                CarrierMutation::Delete { old, .. } => {
                    let observed = self
                        .carrier(old.occurrence())
                        .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                    if observed.relation_row() != old.relation_row() {
                        return Err(RelQueryError::InconsistentIncrementalDelta);
                    }
                    removed_positions.push(
                        self.carrier_position(old.occurrence())
                            .ok_or(RelQueryError::InconsistentIncrementalDelta)?,
                    );
                }
                CarrierMutation::Update { .. } => {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                }
            }
        }
        removed_positions.sort_unstable();
        if removed_positions.windows(2).any(|p| p[0] == p[1]) {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        let rows = self
            .rows
            .patch_carriers_persistent(relation, &removed_positions, inserted.clone())
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        if target.occurrence_count() != rows.len() {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        for carrier in inserted {
            let handle = carrier.occurrence();
            if target
                .logical_position_of_handle(handle)
                .and_then(|position| rows.carrier_at(position))
                .is_none_or(|actual| {
                    actual.occurrence() != handle || actual.relation_row() != carrier.relation_row()
                })
            {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
        }
        Ok(Self {
            rows: GammaRowBacking404::Retained(rows),
            source_revision: target.revision(),
            certified_transition: None,
        })
    }

    /// Binds directly to the already-built target Revision row root.
    ///
    /// The target root is the sole ordered occurrence authority: this method does
    /// not patch or clone another row world. Source/target consistency is checked
    /// only for occurrences named by the exact Carrier transition.
    pub fn successor_from_revision_rows(
        &self,
        relation: SemanticId,
        source_witness: &RelationBaseWitness,
        target: &RelationBaseWitness,
        target_rows: &SharedRelationRows,
        commit: &CarrierCommitEffect,
    ) -> Result<Self, RelQueryError> {
        self.successor_from_revision_rows_impl(
            relation,
            source_witness,
            target.occurrence_count(),
            |handle| target.logical_position_of_handle(handle),
            target_rows,
            commit,
        )
    }

    /// CONT57 B3-candidate: consume the *exact* B1 receipt and target Revision
    /// Carrier rows without forcing an intermediate Γ/ordered/history witness.
    /// Source + exact delta + Carrier must be mutually bound, fail-closed.
    pub fn successor_from_deferred_revision_rows(
        &self,
        relation: SemanticId,
        source_witness: &RelationBaseWitness,
        target: &DeferredOccurrenceAuthority,
        target_rows: &SharedRelationRows,
        commit: &CarrierCommitEffect,
    ) -> Result<Self, RelQueryError> {
        if !target.certifies_carrier_transition(source_witness, relation, commit) {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        self.successor_from_revision_rows_impl(
            relation,
            source_witness,
            target.occurrence_count(),
            |handle| target.logical_position_of_handle(handle),
            target_rows,
            commit,
        )
    }

    fn successor_from_revision_rows_impl(
        &self,
        relation: SemanticId,
        source_witness: &RelationBaseWitness,
        target_count: usize,
        mut target_position: impl FnMut(StableRowHandle) -> Option<usize>,
        target_rows: &SharedRelationRows,
        commit: &CarrierCommitEffect,
    ) -> Result<Self, RelQueryError> {
        if !target_rows.is_carrier_owned() || target_count != target_rows.len() {
            eprintln!(
                "RND_AUTH_FAIL|shape|owned={}|witness={}|rows={}",
                target_rows.is_carrier_owned(),
                target_count,
                target_rows.len()
            );
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        if source_witness.occurrence_count() != self.rows.len() {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        let mut touched = false;
        for mutation in commit.mutations() {
            if mutation.owner() != CarrierOwner::Relation(relation) {
                continue;
            }
            touched = true;
            match mutation {
                CarrierMutation::Create { new } => {
                    if source_witness
                        .logical_position_of_handle(new.occurrence())
                        .is_some()
                    {
                        eprintln!("RND_AUTH_FAIL|create_exists|h={:?}", new.occurrence());
                        return Err(RelQueryError::InconsistentIncrementalDelta);
                    }
                    let position = target_position(new.occurrence()).ok_or_else(|| {
                        eprintln!(
                            "RND_AUTH_FAIL|create_target_no_pos|h={:?}",
                            new.occurrence()
                        );
                        RelQueryError::InconsistentIncrementalDelta
                    })?;
                    let actual = target_rows
                        .carrier_at(position)
                        .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                    if actual.occurrence() != new.occurrence()
                        || actual.relation_row() != new.relation_row()
                    {
                        eprintln!(
                            "RND_AUTH_FAIL|create_mismatch|wanted={:?}|actual={:?}|wantedrow={:?}|actualrow={:?}",
                            new.occurrence(),
                            actual.occurrence(),
                            new.relation_row(),
                            actual.relation_row()
                        );
                        return Err(RelQueryError::InconsistentIncrementalDelta);
                    }
                }
                CarrierMutation::Delete { old, .. } => {
                    let actual = source_witness
                        .logical_position_of_handle(old.occurrence())
                        .and_then(|position| self.rows.carrier_at(position))
                        .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                    if actual.occurrence() != old.occurrence()
                        || actual.relation_row() != old.relation_row()
                        || target_position(old.occurrence()).is_some()
                    {
                        return Err(RelQueryError::InconsistentIncrementalDelta);
                    }
                }
                CarrierMutation::Update { old, new, .. } => {
                    let source = source_witness
                        .logical_position_of_handle(old.occurrence())
                        .and_then(|position| self.rows.carrier_at(position))
                        .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                    if source.occurrence() != old.occurrence()
                        || source.relation_row() != old.relation_row()
                        || old.occurrence() != new.occurrence()
                    {
                        return Err(RelQueryError::InconsistentIncrementalDelta);
                    }
                    let position = target_position(new.occurrence())
                        .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                    let actual = target_rows
                        .carrier_at(position)
                        .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                    if actual.occurrence() != new.occurrence()
                        || actual.relation_row() != new.relation_row()
                    {
                        return Err(RelQueryError::InconsistentIncrementalDelta);
                    }
                }
            }
        }
        if !touched && !self.rows.shares_storage_with(target_rows) {
            // A physical-backed source can legitimately have a separate
            // target Carrier root. Its payload and lineage must be identical.
            if source_witness.occurrence_count() != target_count {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            for (rank, handle) in source_witness
                .iter_occurrence_handles_in_logical_order()
                .enumerate()
            {
                let old = self
                    .rows
                    .carrier_at(rank)
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                let next_rank =
                    target_position(handle).ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                let next = target_rows
                    .carrier_at(next_rank)
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                if old.owner() != next.owner()
                    || old.occurrence() != next.occurrence()
                    || old.source_revision() != next.source_revision()
                    || old.relation_row() != next.relation_row()
                {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                }
            }
        }
        Ok(Self {
            rows: GammaRowBacking404::Retained(target_rows.clone()),
            source_revision: commit.target_revision(),
            certified_transition: Some((commit.source_revision(), commit.target_revision())),
        })
    }

    #[must_use]
    pub fn physical_backed404(&self) -> bool {
        matches!(self.rows, GammaRowBacking404::Physical(_))
    }

    /// The already admitted physical source; never copies or exposes a row
    /// catalog. Used to path-copy only the source-issued birth frontier.
    pub fn physical_reader404(&self) -> Option<&Arc<dyn GammaPhysicalCarrierReader404>> {
        match &self.rows {
            GammaRowBacking404::Physical(reader) => Some(reader),
            GammaRowBacking404::Retained(_) => None,
        }
    }

    /// Source-bound Carrier identity, resolved lazily from the admitted reader.
    pub fn source_carrier404(&self, handle: StableRowHandle) -> Option<Arc<Carrier>> {
        self.carrier(handle)
    }

    fn carrier_position(&self, handle: StableRowHandle) -> Option<usize> {
        self.rows.carrier_rank_in_order(handle).or_else(|| {
            (0..self.rows.len()).find(|&position| {
                self.rows
                    .carrier_at(position)
                    .is_some_and(|carrier| carrier.occurrence() == handle)
            })
        })
    }

    fn carrier(&self, handle: StableRowHandle) -> Option<Arc<Carrier>> {
        let index = self.carrier_position(handle)?;
        self.rows
            .carrier_at(index)
            .filter(|c| c.occurrence() == handle)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GammaPrimaryCarrierFrame {
    revision: RevisionId,
    left: SemanticId,
    right: SemanticId,
    columns: [usize; 2],
    equivalence: SemanticId,
    semantic_revision: Option<SemanticRevision>,
    cells: PersistentOrdMap<CanonicalEqKey, Arc<GammaCell>>,
    sparse_cells: Option<PersistentOrdMap<CanonicalEqKey, Arc<GammaCell>>>,
    handles: Option<[PersistentOrdMap<StableRowHandle, CanonicalEqKey>; 2]>,
    authoritative: Option<[GammaAuthoritativeRowView; 2]>,
    anti_count: usize,
    anti_xor: u128,
    gamma_count: u128,
}

#[derive(Debug, Clone)]
pub struct GammaPrimaryClassEffect {
    pub key: CanonicalEqKey,
    before: Arc<GammaCell>,
    after: Arc<GammaCell>,
}

#[derive(Debug, Clone)]
pub struct GammaPrimaryCarrierEffect {
    pub source_revision: RevisionId,
    pub target_revision: RevisionId,
    pub gamma_before: u128,
    pub gamma_after: u128,
    pub anti_before: usize,
    pub anti_after: usize,
    pub changed: Vec<GammaPrimaryClassEffect>,
    source_views: Option<[GammaAuthoritativeRowView; 2]>,
    target_views: Option<[GammaAuthoritativeRowView; 2]>,
    source_native_left_touched:
        Option<cfmd_allocator::PayloadVec<(CanonicalEqKey, StableRowHandle)>>,
}

/// Transient, source-relative observation of a changed Γ class. It contains
/// multiplicities and not an independently retained relation or row payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GammaPrimaryCertifiedClassCounts {
    pub key: CanonicalEqKey,
    pub left_before: usize,
    pub right_before: usize,
    pub left_after: usize,
    pub right_after: usize,
    pub gamma_before: u128,
    pub gamma_after: u128,
    pub anti_before: usize,
    pub anti_after: usize,
    pub mixed_cross_term: i128,
}

/// A validated, borrowed observation of the existing transition effect.
/// The proof carries no additional retained row or class-index authority.
#[derive(Debug)]
#[must_use]
pub struct GammaPrimaryCrossRelationCertificate<'a> {
    effect: &'a GammaPrimaryCarrierEffect,
}

impl GammaPrimaryCrossRelationCertificate<'_> {
    pub fn classes(&self) -> impl ExactSizeIterator<Item = GammaPrimaryCertifiedClassCounts> + '_ {
        self.effect.changed.iter().map(|change| {
            let l = change.before.left.len();
            let r = change.before.right.len();
            let nl = change.after.left.len();
            let nr = change.after.right.len();
            GammaPrimaryCertifiedClassCounts {
                key: change.key.clone(),
                left_before: l,
                right_before: r,
                left_after: nl,
                right_after: nr,
                gamma_before: (l as u128) * (r as u128),
                gamma_after: (nl as u128) * (nr as u128),
                anti_before: if r == 0 { l } else { 0 },
                anti_after: if nr == 0 { nl } else { 0 },
                mixed_cross_term: (nl as i128 - l as i128) * (nr as i128 - r as i128),
            }
        })
    }

    #[must_use]
    pub fn gamma_totals(&self) -> (u128, u128) {
        (self.effect.gamma_before, self.effect.gamma_after)
    }

    #[must_use]
    pub fn anti_totals(&self) -> (usize, usize) {
        (self.effect.anti_before, self.effect.anti_after)
    }

    #[must_use]
    pub fn revisions(&self) -> (RevisionId, RevisionId) {
        (self.effect.source_revision, self.effect.target_revision)
    }
}

impl GammaPrimaryCarrierEffect {
    /// Certifies joint left/right effects against both already-admitted frames.
    /// Checking only independent side deltas misses ΔL·ΔR and AntiJoin's
    /// right-side zero crossing. This only certifies frame-relative algebra:
    /// the issuer of the source/target frames remains the runtime's duty.
    pub fn certify_cross_relation_counts(
        &self,
        source: &GammaPrimaryCarrierFrame,
        target: &GammaPrimaryCarrierFrame,
    ) -> Result<GammaPrimaryCrossRelationCertificate<'_>, RelQueryError> {
        let invalid = || RelQueryError::InconsistentIncrementalDelta;
        if self.source_revision != source.revision
            || self.target_revision != target.revision
            || self.source_revision == self.target_revision
            || source.left != target.left
            || source.right != target.right
            || source.columns != target.columns
            || source.equivalence != target.equivalence
            || source.semantic_revision != target.semantic_revision
            || self.gamma_before != source.gamma_count
            || self.gamma_after != target.gamma_count
            || self.anti_before != source.anti_count
            || self.anti_after != target.anti_count
        {
            return Err(invalid());
        }
        let mut previous_key: Option<&CanonicalEqKey> = None;
        let mut gamma_acc = self.gamma_before;
        let mut anti_acc = self.anti_before;
        for change in &self.changed {
            if previous_key.is_some_and(|previous| previous >= &change.key)
                || source
                    .resolved_cell(&change.key)
                    .cloned()
                    .unwrap_or_default()
                    != change.before
                || target
                    .resolved_cell(&change.key)
                    .cloned()
                    .unwrap_or_default()
                    != change.after
            {
                return Err(invalid());
            }
            previous_key = Some(&change.key);
            let l = change.before.left.len();
            let r = change.before.right.len();
            let nl = change.after.left.len();
            let nr = change.after.right.len();
            let old_gamma = (l as u128).checked_mul(r as u128).ok_or_else(invalid)?;
            let new_gamma = (nl as u128).checked_mul(nr as u128).ok_or_else(invalid)?;
            let old_anti = if r == 0 { l } else { 0 };
            let new_anti = if nr == 0 { nl } else { 0 };
            let dl = (nl as i128) - (l as i128);
            let dr = (nr as i128) - (r as i128);
            let mixed_cross_term = dl.checked_mul(dr).ok_or_else(invalid)?;
            let linear_left = dl.checked_mul(r as i128).ok_or_else(invalid)?;
            let linear_right = dr.checked_mul(l as i128).ok_or_else(invalid)?;
            let new_signed = i128::try_from(new_gamma).map_err(|_| invalid())?;
            let old_signed = i128::try_from(old_gamma).map_err(|_| invalid())?;
            let joint_delta = new_signed.checked_sub(old_signed).ok_or_else(invalid)?;
            if linear_left
                .checked_add(linear_right)
                .and_then(|v| v.checked_add(mixed_cross_term))
                != Some(joint_delta)
            {
                return Err(invalid());
            }
            gamma_acc = gamma_acc
                .checked_sub(old_gamma)
                .and_then(|v| v.checked_add(new_gamma))
                .ok_or_else(invalid)?;
            anti_acc = anti_acc
                .checked_sub(old_anti)
                .and_then(|v| v.checked_add(new_anti))
                .ok_or_else(invalid)?;
        }
        if gamma_acc != self.gamma_after || anti_acc != self.anti_after {
            return Err(invalid());
        }
        Ok(GammaPrimaryCrossRelationCertificate { effect: self })
    }

    /// Exact deferred AntiJoin output membership, with no retained row payloads.
    /// Cost is proportional to the changed left occurrences, except when a
    /// right class changes empty/nonempty: then every affected output must be
    /// enumerated. Source and target rows must be read from their own roots.
    #[must_use]
    pub fn source_native_anti_handle_deltas(
        &self,
    ) -> Option<(Vec<StableRowHandle>, Vec<StableRowHandle>)> {
        let touched = self.source_native_left_touched.as_ref()?;
        let mut by_key: BTreeMap<&CanonicalEqKey, BTreeSet<StableRowHandle>> = BTreeMap::new();
        for (key, handle) in touched {
            by_key.entry(key).or_default().insert(*handle);
        }
        let mut inserted = Vec::new();
        let mut removed = Vec::new();
        for class in &self.changed {
            let before_visible = class.before.right.is_empty();
            let after_visible = class.after.right.is_empty();
            match (before_visible, after_visible) {
                (true, false) => removed.extend(class.before.left.handles()),
                (false, true) => inserted.extend(class.after.left.handles()),
                (true, true) => {
                    if let Some(handles) = by_key.get(&class.key) {
                        for handle in handles {
                            match (
                                class.before.left.contains(handle),
                                class.after.left.contains(handle),
                            ) {
                                (true, false) => removed.push(*handle),
                                (false, true) => inserted.push(*handle),
                                _ => {}
                            }
                        }
                    }
                }
                (false, false) => {}
            }
        }
        Some((inserted, removed))
    }

    /// Membership-stable visible occurrences whose payload may have changed.
    /// The source-native consumer must compare both physical endpoint rows.
    pub fn source_native_anti_payload_candidates(&self) -> Option<Vec<StableRowHandle>> {
        let touched = self.source_native_left_touched.as_ref()?;
        let mut out = Vec::new();
        for class in &self.changed {
            if !class.before.right.is_empty() || !class.after.right.is_empty() {
                continue;
            }
            let start = touched.partition_point(|(key, _)| key < &class.key);
            let end = touched.partition_point(|(key, _)| key <= &class.key);
            out.extend(touched[start..end].iter().filter_map(|(_, handle)| {
                (class.before.left.contains(handle) && class.after.left.contains(handle))
                    .then_some(*handle)
            }));
        }
        Some(out)
    }

    /// Exact legacy delivery projection. Never required by the symbolic commit path.
    pub fn project_relation_deltas(
        &self,
        anti_type: RelType,
        gamma_type: RelType,
    ) -> Result<(RelationDelta, RelationDelta), RelQueryError> {
        let gamma = self.project_gamma_count_delta(gamma_type)?;
        Ok((self.project_anti_delta(anti_type), gamma))
    }

    pub fn project_anti_delta(&self, anti_type: RelType) -> RelationDelta {
        let (inserted, removed) = self.expand_anti_rows();
        RelationDelta {
            inserted,
            removed,
            result_type: anti_type,
        }
    }

    pub fn project_gamma_count_delta(
        &self,
        gamma_type: RelType,
    ) -> Result<RelationDelta, RelQueryError> {
        let old_gamma = i64::try_from(self.gamma_before)
            .map_err(|_| RelQueryError::InconsistentIncrementalDelta)?;
        let new_gamma = i64::try_from(self.gamma_after)
            .map_err(|_| RelQueryError::InconsistentIncrementalDelta)?;
        Ok(RelationDelta {
            inserted: vec![vec![kernel_model::Value::I64(new_gamma)]],
            removed: vec![vec![kernel_model::Value::I64(old_gamma)]],
            result_type: gamma_type,
        })
    }

    /// Pay for row enumeration only at the consumer's explicit delta boundary.
    #[must_use]
    pub fn expand_anti_rows(&self) -> (Vec<Row>, Vec<Row>) {
        let mut inserted = Vec::new();
        let mut removed = Vec::new();
        self.visit_anti_rows(
            |row| inserted.push(row.clone()),
            |row| removed.push(row.clone()),
        );
        (inserted, removed)
    }

    pub fn visit_anti_rows(&self, mut inserted: impl FnMut(&Row), mut removed: impl FnMut(&Row)) {
        for class in &self.changed {
            let was_visible = class.before.right.is_empty();
            let now_visible = class.after.right.is_empty();
            if was_visible
                && now_visible
                && self.source_views.is_some()
                && self.target_views.is_some()
                && let Some(touched) = &self.source_native_left_touched
            {
                let start = touched.partition_point(|(key, _)| key < &class.key);
                let end = touched.partition_point(|(key, _)| key <= &class.key);
                for &(_, handle) in &touched[start..end] {
                    let old = class.before.left.contains(&handle).then(|| {
                        class
                            .before
                            .left
                            .carrier(handle, self.source_views.as_ref().map(|v| &v[0]))
                            .expect("source-bound Gamma membership resolves source occurrence")
                    });
                    let new = class.after.left.contains(&handle).then(|| {
                        class
                            .after
                            .left
                            .carrier(handle, self.target_views.as_ref().map(|v| &v[0]))
                            .expect("source-bound Gamma membership resolves target occurrence")
                    });
                    if old.as_ref().and_then(|c| c.relation_row())
                        != new.as_ref().and_then(|c| c.relation_row())
                    {
                        if let Some(old) = old {
                            removed(old.relation_row().expect("certified row"));
                        }
                        if let Some(new) = new {
                            inserted(new.relation_row().expect("certified row"));
                        }
                    }
                }
                continue;
            }
            if was_visible {
                for handle in class.before.left.handles() {
                    let old = class
                        .before
                        .left
                        .carrier(handle, self.source_views.as_ref().map(|views| &views[0]))
                        .expect("source-bound Gamma membership resolves source occurrence");
                    let changed = !now_visible
                        || class
                            .after
                            .left
                            .carrier(handle, self.target_views.as_ref().map(|views| &views[0]))
                            .is_none_or(|new| new.relation_row() != old.relation_row());
                    if changed {
                        removed(old.relation_row().expect("certified row"));
                    }
                }
            }
            if now_visible {
                for handle in class.after.left.handles() {
                    let new = class
                        .after
                        .left
                        .carrier(handle, self.target_views.as_ref().map(|views| &views[0]))
                        .expect("source-bound Gamma membership resolves target occurrence");
                    let changed = !was_visible
                        || class
                            .before
                            .left
                            .carrier(handle, self.source_views.as_ref().map(|views| &views[0]))
                            .is_none_or(|old| old.relation_row() != new.relation_row());
                    if changed {
                        inserted(new.relation_row().expect("certified row"));
                    }
                }
            }
        }
    }
}

/// Temporary source-bound admission state; finish yields the sole Γ owner.
/// This builder never persists a second class-count index.
pub struct GammaPrimaryI64Bootstrap {
    next: GammaPrimaryCarrierFrame,
}

impl GammaPrimaryI64Bootstrap {
    pub fn push(
        &mut self,
        side: usize,
        carrier: &Arc<Carrier>,
        borrowed_key: i64,
    ) -> Result<(), RelQueryError> {
        if side >= 2
            || self.next.side(carrier.owner()) != Some(side)
            || carrier
                .relation_row()
                .and_then(|row| row.get(self.next.columns[side]))
                != Some(&kernel_model::Value::I64(borrowed_key))
        {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        self.next
            .apply_one_with_key(side, carrier, true, CanonicalEqKey::I64(borrowed_key), None)
    }

    pub fn finish(self) -> Arc<GammaPrimaryCarrierFrame> {
        Arc::new(self.next)
    }
}

/// A single-pass initial Γ owner, bound to immutable source rows before admission.
/// A physical borrowed column supplies keys, while the source view certifies
/// occurrence order and payload without materializing a second member map.
pub struct GammaPrimaryDirectI64Bootstrap {
    inner: GammaPrimaryI64Bootstrap,
    ordinals: [usize; 2],
}

impl GammaPrimaryDirectI64Bootstrap {
    pub fn push(
        &mut self,
        side: usize,
        carrier: &Arc<Carrier>,
        borrowed_key: i64,
    ) -> Result<(), RelQueryError> {
        let position = *self
            .ordinals
            .get(side)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        let actual = self
            .inner
            .next
            .authoritative
            .as_ref()
            .and_then(|views| views[side].rows.carrier_at(position))
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        if actual.owner() != carrier.owner()
            || actual.occurrence() != carrier.occurrence()
            || actual.relation_row() != carrier.relation_row()
        {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        self.inner.push(side, carrier, borrowed_key)?;
        self.ordinals[side] += 1;
        Ok(())
    }

    pub fn finish(self) -> Result<Arc<GammaPrimaryCarrierFrame>, RelQueryError> {
        let views = self
            .inner
            .next
            .authoritative
            .as_ref()
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        if self.ordinals[0] != views[0].rows.len() || self.ordinals[1] != views[1].rows.len() {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        Ok(self.inner.finish())
    }
}

/// A source-issued physical/B1 bootstrap, retaining only handle-indexed class
/// membership. The caller independently admits the physical roots and their
/// birth readers before supplying the borrowed I64 projection.
pub struct GammaPrimaryPhysicalI64Bootstrap407 {
    next: GammaPrimaryCarrierFrame,
    views: [GammaAuthoritativeRowView; 2],
    ordinals: [usize; 2],
}

impl GammaPrimaryPhysicalI64Bootstrap407 {
    pub fn push(
        &mut self,
        side: usize,
        handle: StableRowHandle,
        key: i64,
    ) -> Result<(), RelQueryError> {
        let ordinal = *self
            .ordinals
            .get(side)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        if self.views[side].rows.carrier_rank_in_order(handle) != Some(ordinal) {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        self.next
            .source_native_apply_one(side, handle, key, true, None)?;
        self.ordinals[side] = ordinal
            .checked_add(1)
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        Ok(())
    }

    pub fn finish(mut self) -> Result<Arc<GammaPrimaryCarrierFrame>, RelQueryError> {
        if self.ordinals[0] != self.views[0].rows.len()
            || self.ordinals[1] != self.views[1].rows.len()
        {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        self.next.authoritative = Some(self.views);
        Ok(Arc::new(self.next))
    }
}

impl GammaPrimaryCarrierFrame {
    pub fn empty(
        revision: RevisionId,
        left: SemanticId,
        right: SemanticId,
        columns: [usize; 2],
        equivalence: SemanticId,
    ) -> Result<Arc<Self>, RelQueryError> {
        if left == right {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        Ok(Arc::new(Self {
            revision,
            left,
            right,
            columns,
            equivalence,
            semantic_revision: None,
            cells: PersistentOrdMap::default(),
            sparse_cells: None,
            handles: Some([PersistentOrdMap::default(), PersistentOrdMap::default()]),
            authoritative: None,
            anti_count: 0,
            anti_xor: 0,
            gamma_count: 0,
        }))
    }

    /// Compiles a pair only when both queries describe the same certified Γ-equivalence.
    /// This is a single owner for *two* observational projections, not two caches.
    pub fn compile_pair(
        revision: RevisionId,
        anti: &RelExpr,
        gamma: &RelExpr,
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Result<Option<Arc<Self>>, RelQueryError> {
        let RelExpr::AntiJoin {
            left,
            right,
            left_column,
            right_column,
            equivalence,
        } = anti
        else {
            return Ok(None);
        };
        let (RelExpr::Scan(left_relation), RelExpr::Scan(right_relation)) =
            (left.as_ref(), right.as_ref())
        else {
            return Ok(None);
        };
        let RelExpr::Group {
            input,
            group_columns,
            group_equivalences,
            aggregate: AggregateSpec::Count { .. },
        } = gamma
        else {
            return Ok(None);
        };
        if !group_columns.is_empty() || !group_equivalences.is_empty() {
            return Ok(None);
        }
        let RelExpr::JoinEq {
            left: jl,
            right: jr,
            left_column: lc,
            right_column: rc,
            equivalence: je,
        } = input.as_ref()
        else {
            return Ok(None);
        };
        if jl.as_ref() != left.as_ref()
            || jr.as_ref() != right.as_ref()
            || lc != left_column
            || rc != right_column
            || je != equivalence
            || left_relation == right_relation
        {
            return Ok(None);
        }
        anti.typecheck(context, registry)?;
        gamma.typecheck(context, registry)?;
        let mut frame = Self::empty(
            revision,
            *left_relation,
            *right_relation,
            [*left_column, *right_column],
            *equivalence,
        )?;
        Arc::get_mut(&mut frame)
            .expect("fresh root")
            .semantic_revision = Some(context.revision());
        Ok(Some(frame))
    }

    #[must_use]
    pub fn relations(&self) -> [SemanticId; 2] {
        [self.left, self.right]
    }

    #[must_use]
    pub fn revision(&self) -> RevisionId {
        self.revision
    }
    #[must_use]
    pub fn source_native_columns(&self) -> [usize; 2] {
        self.columns
    }
    #[must_use]
    pub fn anti_count(&self) -> usize {
        self.anti_count
    }
    #[must_use]
    pub fn gamma_count(&self) -> u128 {
        self.gamma_count
    }

    /// Number of extra strong Carrier references held inside Gamma member cells.
    #[must_use]
    pub fn gamma_carrier_reference_count(&self) -> usize {
        let mut total = 0;
        self.for_each_resolved_cell(|cell| {
            for side in [&cell.left, &cell.right] {
                if let GammaMembers::Retained(map) = side {
                    total += map.len();
                }
            }
        });
        total
    }

    /// Sum of Gamma membership AVL structural estimates, excluding the shared
    /// authoritative Carrier storage and class-map roots. Not process RSS.
    #[must_use]
    pub fn gamma_membership_estimated_bytes(&self) -> usize {
        let mut total = 0;
        self.for_each_resolved_cell(|cell| {
            for side in [&cell.left, &cell.right] {
                total += match side {
                    GammaMembers::Retained(map) => map.estimated_heap_bytes(),
                    GammaMembers::SourceBound(handles) => handles.estimated_heap_bytes(),
                };
            }
        });
        total
    }

    /// An exact singleton row certificate; no scans and no probabilistic hash.
    #[must_use]
    pub fn singleton_row(&self) -> Option<Arc<Carrier>> {
        if self.anti_count != 1 {
            return None;
        }
        let h = StableRowHandle {
            slot: usize::try_from(self.anti_xor >> 64).ok()?,
            generation: u64::try_from(self.anti_xor & u128::from(u64::MAX)).ok()?,
        };
        if let Some(authoritative) = &self.authoritative {
            return authoritative[0].carrier(h);
        }
        let key = self.handles.as_ref()?[0].get(&h)?;
        let cell = self.resolved_cell(key)?;
        if !cell.right.is_empty() {
            return None;
        }
        cell.left.carrier(h, None)
    }

    fn resolved_cell(&self, key: &CanonicalEqKey) -> Option<&Arc<GammaCell>> {
        self.sparse_cells
            .as_ref()
            .and_then(|sparse| sparse.get(key))
            .or_else(|| self.cells.get(key))
    }

    fn write_cell(&mut self, key: CanonicalEqKey, cell: Arc<GammaCell>) {
        if let Some(sparse) = self.sparse_cells.as_mut() {
            if cell.left.is_empty() && cell.right.is_empty() && !self.cells.contains_key(&key) {
                sparse.remove(&key);
            } else {
                sparse.insert(key, cell);
            }
        } else {
            self.cells.insert(key, cell);
        }
    }

    fn for_each_resolved_cell(&self, mut consume: impl FnMut(&GammaCell)) {
        for (key, original) in &self.cells {
            consume(self.resolved_cell(key).unwrap_or(original));
        }
        if let Some(sparse) = &self.sparse_cells {
            for (key, cell) in sparse {
                if !self.cells.contains_key(key) {
                    consume(cell);
                }
            }
        }
    }

    fn side(&self, owner: CarrierOwner) -> Option<usize> {
        match owner {
            CarrierOwner::Relation(relation) if relation == self.left => Some(0),
            CarrierOwner::Relation(relation) if relation == self.right => Some(1),
            _ => None,
        }
    }

    fn key(
        &self,
        side: usize,
        carrier: &Carrier,
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Result<CanonicalEqKey, RelQueryError> {
        let row = carrier.relation_row().ok_or(RelQueryError::TypeMismatch)?;
        let value = row
            .get(self.columns[side])
            .ok_or(RelQueryError::ColumnOutOfBounds)?;
        registry
            .canonical_equivalence_key(context, self.equivalence, value)
            .map_err(Into::into)
    }

    fn apply_one(
        &mut self,
        side: usize,
        carrier: &Arc<Carrier>,
        insert: bool,
        context: &SemanticContext,
        registry: &SemanticRegistry,
        originals: &mut BTreeMap<CanonicalEqKey, Arc<GammaCell>>,
    ) -> Result<(), RelQueryError> {
        let key = self.key(side, carrier, context, registry)?;
        self.apply_one_with_key(side, carrier, insert, key, Some(originals))
    }

    fn apply_one_with_key(
        &mut self,
        side: usize,
        carrier: &Arc<Carrier>,
        insert: bool,
        key: CanonicalEqKey,
        originals: Option<&mut BTreeMap<CanonicalEqKey, Arc<GammaCell>>>,
    ) -> Result<(), RelQueryError> {
        let h = carrier.occurrence();
        if let Some(handles) = &self.handles {
            if insert && handles[side].contains_key(&h) {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            if !insert && handles[side].get(&h) != Some(&key) {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
        }
        let before = self.resolved_cell(&key).cloned().unwrap_or_default();
        if let Some(originals) = originals {
            originals
                .entry(key.clone())
                .or_insert_with(|| Arc::clone(&before));
        }
        let mut after = (*before).clone();
        if self.authoritative.is_some() {
            after.right.compact();
        }
        let side_map = if side == 0 {
            &mut after.left
        } else {
            &mut after.right
        };
        if insert {
            if !side_map.insert(h, carrier) {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            if let Some(handles) = &mut self.handles {
                handles[side].insert(h, key.clone());
            }
        } else {
            let old = side_map
                .carrier(h, self.authoritative.as_ref().map(|views| &views[side]))
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            if old.relation_row() != carrier.relation_row() || !side_map.remove(&h) {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            if let Some(handles) = &mut self.handles {
                handles[side].remove(&h);
            }
        }
        if side == 0 {
            after.left_xor ^= semantic_word(h);
        }
        self.anti_count = self
            .anti_count
            .checked_sub(before.anti())
            .and_then(|n| n.checked_add(after.anti()))
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        self.anti_xor ^= before.anti_xor() ^ after.anti_xor();
        self.gamma_count = self
            .gamma_count
            .checked_sub(before.gamma())
            .and_then(|n| n.checked_add(after.gamma()))
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        self.write_cell(key, Arc::new(after));
        Ok(())
    }

    /// Initialize a source-native Γ projection without retaining a second row world.
    /// Exact I64 capability and semantic context are admitted once at registration.
    pub fn bootstrap_source_native_i64(
        self: &Arc<Self>,
        left: impl IntoIterator<Item = (StableRowHandle, i64)>,
        right: impl IntoIterator<Item = (StableRowHandle, i64)>,
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Result<Arc<Self>, RelQueryError> {
        let _ = self.begin_exact_i64_bootstrap(context, registry)?;
        let mut next = (**self).clone();
        next.handles = None;
        next.semantic_revision = Some(context.revision());
        for (side, rows) in [
            left.into_iter().collect::<Vec<_>>(),
            right.into_iter().collect(),
        ]
        .into_iter()
        .enumerate()
        {
            for (handle, key) in rows {
                next.source_native_apply_one(side, handle, key, true, None)?;
            }
        }
        Ok(Arc::new(next))
    }

    fn source_native_apply_one(
        &mut self,
        side: usize,
        handle: StableRowHandle,
        value: i64,
        insert: bool,
        originals: Option<&mut BTreeMap<CanonicalEqKey, Arc<GammaCell>>>,
    ) -> Result<(), RelQueryError> {
        if side >= 2 || self.handles.is_some() || self.authoritative.is_some() {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        let key = CanonicalEqKey::I64(value);
        let before = self.resolved_cell(&key).cloned().unwrap_or_default();
        if let Some(originals) = originals {
            originals
                .entry(key.clone())
                .or_insert_with(|| Arc::clone(&before));
        }
        let mut after = (*before).clone();
        after.left.compact();
        after.right.compact();
        let members = if side == 0 {
            &mut after.left
        } else {
            &mut after.right
        };
        let changed = if insert {
            match members {
                GammaMembers::SourceBound(handles) => handles.insert(handle),
                GammaMembers::Retained(_) => unreachable!(),
            }
        } else {
            members.remove(&handle)
        };
        if !changed {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        if side == 0 {
            after.left_xor ^= semantic_word(handle);
        }
        self.anti_count = self
            .anti_count
            .checked_sub(before.anti())
            .and_then(|count| count.checked_add(after.anti()))
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        self.anti_xor ^= before.anti_xor() ^ after.anti_xor();
        self.gamma_count = self
            .gamma_count
            .checked_sub(before.gamma())
            .and_then(|count| count.checked_add(after.gamma()))
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        if after.left.is_empty() && after.right.is_empty() {
            self.cells.remove(&key);
        } else {
            self.cells.insert(key, Arc::new(after));
        }
        Ok(())
    }

    /// Source-native class transition supplied by the single certified
    /// physical/B2 successor. This is not an independent occurrence owner.
    /// Callers must certify handle, side and I64 value against the same pair root.
    pub fn advance_source_native_keys(
        self: &Arc<Self>,
        source_revision: RevisionId,
        target_revision: RevisionId,
        changes: impl IntoIterator<Item = (usize, StableRowHandle, i64, bool)>,
        context: &SemanticContext,
    ) -> Result<(Arc<Self>, GammaPrimaryCarrierEffect), RelQueryError> {
        if self.handles.is_some()
            || self.authoritative.is_some()
            || self.revision != source_revision
            || source_revision == target_revision
            || self.semantic_revision != Some(context.revision())
        {
            return Err(RelQueryError::RevisionBindingMismatch);
        }
        let mut next = (**self).clone();
        let mut originals = BTreeMap::new();
        let mut source_native_left_touched = Vec::new();
        for (side, handle, value, insert) in changes {
            if side >= 2 {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            if side == 0 {
                source_native_left_touched.push((CanonicalEqKey::I64(value), handle));
            }
            next.source_native_apply_one(side, handle, value, insert, Some(&mut originals))?;
        }
        next.revision = target_revision;
        let changed = originals
            .into_iter()
            .map(|(key, before)| GammaPrimaryClassEffect {
                after: next.resolved_cell(&key).cloned().unwrap_or_default(),
                key,
                before,
            })
            .collect();
        source_native_left_touched.sort_unstable();
        source_native_left_touched.dedup();
        let effect = GammaPrimaryCarrierEffect {
            source_revision: self.revision,
            target_revision: next.revision,
            gamma_before: self.gamma_count,
            gamma_after: next.gamma_count,
            anti_before: self.anti_count,
            anti_after: next.anti_count,
            changed,
            source_views: None,
            target_views: None,
            source_native_left_touched: Some(source_native_left_touched.into_iter().collect()),
        };
        let _certified = effect.certify_cross_relation_counts(self, &next)?;
        Ok((Arc::new(next), effect))
    }

    /// Transport the existing support owner over a certified migration retry.
    /// The caller must have independently admitted the exact old/new B1 roots
    /// and complete stable-handle suffix. No ordinary Carrier effect is issued:
    /// RowLocal changes even the birth epoch of surviving, untouched handles.
    pub fn advance_migration_support1099(
        self: &Arc<Self>,
        target_revision: RevisionId,
        target: [Arc<dyn GammaPhysicalCarrierReader404>; 2],
        touched: [&[StableRowHandle]; 2],
        context: &SemanticContext,
    ) -> Result<Arc<Self>, RelQueryError> {
        let invalid = || RelQueryError::InconsistentIncrementalDelta;
        if self.revision >= target_revision
            || self.semantic_revision != Some(context.revision())
            || self.handles.is_some()
            || self.sparse_cells.is_some()
            || context.environment.module(self.equivalence)
                != Some(kernel_semantics::EquivalenceModule::I64Exact.digest())
        {
            return Err(invalid());
        }
        let source = self.authoritative.as_ref().ok_or_else(invalid)?;
        let mut next = (**self).clone();
        next.authoritative = None;
        for side in 0..2 {
            let old = source[side].physical_reader404().ok_or_else(invalid)?;
            let new = &target[side];
            if touched[side].windows(2).any(|w| w[0] >= w[1]) {
                return Err(invalid());
            }
            let read = |reader: &dyn GammaPhysicalCarrierReader404,
                        handle,
                        epoch|
             -> Result<Option<i64>, RelQueryError> {
                let Some(rank) = reader.carrier_rank(handle) else {
                    return Ok(None);
                };
                let (actual, birth) = reader.occurrence_birth_at(rank).ok_or_else(invalid)?;
                let carrier = reader.carrier_at(rank).ok_or_else(invalid)?;
                if actual != handle
                    || birth > epoch
                    || carrier.occurrence() != handle
                    || self.side(carrier.owner()) != Some(side)
                {
                    return Err(invalid());
                }
                match carrier
                    .relation_row()
                    .and_then(|row| row.get(self.columns[side]))
                {
                    Some(kernel_model::Value::I64(value)) => Ok(Some(*value)),
                    _ => Err(invalid()),
                }
            };
            let mut old_count = 0usize;
            let mut new_count = 0usize;
            for &handle in touched[side] {
                let a = read(old.as_ref(), handle, source[side].source_revision)?;
                let b = read(new.as_ref(), handle, target_revision)?;
                if a.is_none() && b.is_none() {
                    return Err(invalid());
                }
                old_count += usize::from(a.is_some());
                new_count += usize::from(b.is_some());
                if let Some(key) = a {
                    let cell = self
                        .resolved_cell(&CanonicalEqKey::I64(key))
                        .ok_or_else(invalid)?;
                    if !(if side == 0 { &cell.left } else { &cell.right }).contains(&handle) {
                        return Err(invalid());
                    }
                    if a != b {
                        next.source_native_apply_one(side, handle, key, false, None)?;
                    }
                }
                if let Some(key) = b {
                    if a != b {
                        next.source_native_apply_one(side, handle, key, true, None)?;
                    }
                }
            }
            if old
                .len()
                .checked_sub(old_count)
                .and_then(|n| n.checked_add(new_count))
                != Some(new.len())
            {
                return Err(invalid());
            }
        }
        next.revision = target_revision;
        next.authoritative = Some(target.map(|reader| GammaAuthoritativeRowView {
            rows: GammaRowBacking404::Physical(reader),
            source_revision: target_revision,
            certified_transition: None,
        }));
        Ok(Arc::new(next))
    }

    /// One certified B1/Physical Carrier edge changes only the touched Γ classes.
    /// The caller must bind `commit` to the exact source/target physical roots;
    /// Gamma never retains payload or creates an independent row authority.
    pub fn advance_source_native_i64(
        self: &Arc<Self>,
        commit: &CarrierCommitEffect,
        context: &SemanticContext,
    ) -> Result<(Arc<Self>, GammaPrimaryCarrierEffect), RelQueryError> {
        let mut changes = Vec::with_capacity(commit.mutations().len().saturating_mul(2));
        let mut touched_handles = BTreeSet::new();
        for mutation in commit.mutations() {
            let Some(side) = self.side(mutation.owner()) else {
                continue;
            };
            let handle = match mutation {
                CarrierMutation::Create { new } => new.occurrence(),
                CarrierMutation::Delete { old, .. } | CarrierMutation::Update { old, .. } => {
                    old.occurrence()
                }
            };
            if !touched_handles.insert((side, handle)) {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            let key = |carrier: &Carrier| match carrier
                .relation_row()
                .and_then(|row| row.get(self.columns[side]))
            {
                Some(kernel_model::Value::I64(value)) => Ok(*value),
                _ => Err(RelQueryError::TypeMismatch),
            };
            match mutation {
                CarrierMutation::Create { new } => {
                    changes.push((side, new.occurrence(), key(new)?, true));
                }
                CarrierMutation::Delete { source, old } => {
                    if source.owner != old.owner() || source.occurrence != old.occurrence() {
                        return Err(RelQueryError::InconsistentIncrementalDelta);
                    }
                    changes.push((side, old.occurrence(), key(old)?, false));
                }
                CarrierMutation::Update { source, old, new } => {
                    if source.revision != commit.source_revision()
                        || source.owner != old.owner()
                        || source.owner != new.owner()
                        || source.occurrence != old.occurrence()
                        || source.occurrence != new.occurrence()
                    {
                        return Err(RelQueryError::InconsistentIncrementalDelta);
                    }
                    changes.push((side, source.occurrence, key(old)?, false));
                    changes.push((side, source.occurrence, key(new)?, true));
                }
            }
        }
        self.advance_source_native_keys(
            commit.source_revision(),
            commit.target_revision(),
            changes,
            context,
        )
    }

    /// Lazily enumerate exact AntiJoin membership, not row payloads.
    /// Caller resolves handles via the one physical source root.
    pub fn source_native_anti_handles(&self) -> Option<Vec<StableRowHandle>> {
        if self.handles.is_some() || self.authoritative.is_some() {
            return None;
        }
        let mut handles = Vec::with_capacity(self.anti_count);
        self.for_each_resolved_cell(|cell| {
            if cell.right.is_empty() {
                handles.extend(cell.left.handles());
            }
        });
        Some(handles)
    }

    /// Begins an I64Exact bootstrap into the *existing* GammaPrimary owner.
    /// Physical storage supplies borrowed keys; the semantic Carrier retains
    /// authoritative occurrence identity and payload for AntiJoin delivery.
    pub fn begin_exact_i64_bootstrap(
        self: &Arc<Self>,
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Result<GammaPrimaryI64Bootstrap, RelQueryError> {
        use kernel_semantics::EquivalenceModule;
        if self.handles.is_none()
            || self.authoritative.is_some()
            || !self.cells.is_empty()
            || self.sparse_cells.is_some()
            || self.anti_count != 0
            || self.gamma_count != 0
            || context.environment.module(self.equivalence)
                != Some(EquivalenceModule::I64Exact.digest())
            || self
                .semantic_revision
                .is_some_and(|revision| revision != context.revision())
        {
            return Err(RelQueryError::SemanticRevisionMismatch);
        }
        registry.validate_context(context)?;
        Ok(GammaPrimaryI64Bootstrap {
            next: (**self).clone(),
        })
    }

    /// Creates the final source-bound owner directly from an ordered borrowed
    /// physical stream. Right cells store only handles from the first insertion;
    /// no full retained Γ cells or second occurrence/class map are ever built.
    pub fn begin_source_bound_exact_i64_bootstrap(
        self: &Arc<Self>,
        source_revision: RevisionId,
        views: [GammaAuthoritativeRowView; 2],
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Result<GammaPrimaryDirectI64Bootstrap, RelQueryError> {
        if source_revision != self.revision
            || views
                .iter()
                .any(|view| view.source_revision != source_revision)
        {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        let mut inner = self.begin_exact_i64_bootstrap(context, registry)?;
        inner.next.handles = None;
        inner.next.authoritative = Some(views);
        Ok(GammaPrimaryDirectI64Bootstrap {
            inner,
            ordinals: [0, 0],
        })
    }

    /// Bootstrap Γ solely from a borrowed physical I64/handle stream and
    /// independently admitted physical Carrier readers. Neither the builder
    /// nor its retained frame owns a second relation-value catalog.
    pub fn begin_physical_source_bound_i64_bootstrap407(
        self: &Arc<Self>,
        source_revision: RevisionId,
        views: [GammaAuthoritativeRowView; 2],
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Result<GammaPrimaryPhysicalI64Bootstrap407, RelQueryError> {
        if self.revision != source_revision
            || views.iter().any(|view| {
                view.source_revision != source_revision
                    || !matches!(view.rows, GammaRowBacking404::Physical(_))
            })
        {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        let mut next = self.begin_exact_i64_bootstrap(context, registry)?.next;
        next.handles = None;
        Ok(GammaPrimaryPhysicalI64Bootstrap407 {
            next,
            views,
            ordinals: [0, 0],
        })
    }

    /// Admission-only seed from authoritative, already-bound Carrier occurrences.
    pub fn bootstrap(
        self: &Arc<Self>,
        left: &[Arc<Carrier>],
        right: &[Arc<Carrier>],
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Result<Arc<Self>, RelQueryError> {
        let mut next = (**self).clone();
        for carrier in left {
            if next.side(carrier.owner()) != Some(0) {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            let key = next.key(0, carrier, context, registry)?;
            next.apply_one_with_key(0, carrier, true, key, None)?;
        }
        for carrier in right {
            if next.side(carrier.owner()) != Some(1) {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            let key = next.key(1, carrier, context, registry)?;
            next.apply_one_with_key(1, carrier, true, key, None)?;
        }
        Ok(Arc::new(next))
    }

    /// Drop the independent occurrence->class authority. Source row identity and
    /// order are subsequently resolved from the exact runtime relation witnesses.
    pub fn bind_authoritative_rows(
        self: &Arc<Self>,
        views: [GammaAuthoritativeRowView; 2],
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Result<Arc<Self>, RelQueryError> {
        self.bind_authoritative_rows_impl(views, context, registry, true)
    }

    /// Comparison-only representation; no second owner is installed.
    #[doc(hidden)]
    pub fn bind_authoritative_rows_retained_for_rnd(
        self: &Arc<Self>,
        views: [GammaAuthoritativeRowView; 2],
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Result<Arc<Self>, RelQueryError> {
        self.bind_authoritative_rows_impl(views, context, registry, false)
    }

    fn bind_authoritative_rows_impl(
        self: &Arc<Self>,
        views: [GammaAuthoritativeRowView; 2],
        context: &SemanticContext,
        registry: &SemanticRegistry,
        compact: bool,
    ) -> Result<Arc<Self>, RelQueryError> {
        let handles = self
            .handles
            .as_ref()
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        for (side, view) in views.iter().enumerate() {
            if handles[side].len() != view.rows.len() {
                return Err(RelQueryError::InconsistentIncrementalDelta);
            }
            for (h, key) in &handles[side] {
                let carrier = view
                    .carrier(*h)
                    .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                if self.key(side, &carrier, context, registry)? != *key {
                    return Err(RelQueryError::InconsistentIncrementalDelta);
                }
            }
        }
        let mut next = (**self).clone();
        next.handles = None;
        if compact {
            let mut entries = Vec::with_capacity(self.cells.len());
            for (key, original) in &self.cells {
                let mut cell = (**original).clone();
                cell.right.compact();
                entries.push((key.clone(), Arc::new(cell)));
            }
            next.cells = PersistentOrdMap::from_sorted_unique_owned(entries)
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        }
        next.authoritative = Some(views);
        Ok(Arc::new(next))
    }

    /// Preflight a source-bound transition using the authoritative row worlds.
    pub fn authoritative_views(&self) -> Option<&[GammaAuthoritativeRowView; 2]> {
        self.authoritative.as_ref()
    }

    /// RND-STAGE: target certificate checking + one Gamma algebra transition + frame bind.
    /// Inclusive per-step time is emitted by enclosing RND_GAMMA_STAGE.advance_us.
    pub fn advance_on_authoritative_rows(
        self: &Arc<Self>,
        commit: &CarrierCommitEffect,
        target: [GammaAuthoritativeRowView; 2],
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Result<(Arc<Self>, GammaPrimaryCarrierEffect), RelQueryError> {
        self.advance_on_authoritative_rows_impl(commit, target, context, registry, false)
    }

    pub fn advance_on_authoritative_rows_sparse(
        self: &Arc<Self>,
        commit: &CarrierCommitEffect,
        target: [GammaAuthoritativeRowView; 2],
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Result<(Arc<Self>, GammaPrimaryCarrierEffect), RelQueryError> {
        self.advance_on_authoritative_rows_impl(commit, target, context, registry, true)
    }

    fn advance_on_authoritative_rows_impl(
        self: &Arc<Self>,
        commit: &CarrierCommitEffect,
        target: [GammaAuthoritativeRowView; 2],
        context: &SemanticContext,
        registry: &SemanticRegistry,
        sparse: bool,
    ) -> Result<(Arc<Self>, GammaPrimaryCarrierEffect), RelQueryError> {
        let source = self
            .authoritative
            .as_ref()
            .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
        let certified = target.iter().all(|view| {
            view.certified_transition == Some((commit.source_revision(), commit.target_revision()))
        });
        if !certified {
            for mutation in commit.mutations() {
                let Some(side) = self.side(mutation.owner()) else {
                    continue;
                };
                let (old, new) = match mutation {
                    CarrierMutation::Create { new } => (None, Some(new)),
                    CarrierMutation::Delete { old, .. } => (Some(old), None),
                    CarrierMutation::Update { old, new, .. } => (Some(old), Some(new)),
                };
                if let Some(old) = old {
                    let actual = source[side]
                        .carrier(old.occurrence())
                        .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                    if actual.relation_row() != old.relation_row() {
                        return Err(RelQueryError::InconsistentIncrementalDelta);
                    }
                } else if let Some(new) = new {
                    if source[side].carrier(new.occurrence()).is_some() {
                        return Err(RelQueryError::InconsistentIncrementalDelta);
                    }
                }
                if let Some(new) = new {
                    let actual = target[side]
                        .carrier(new.occurrence())
                        .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                    if actual.relation_row() != new.relation_row() {
                        return Err(RelQueryError::InconsistentIncrementalDelta);
                    }
                } else if let Some(old) = old {
                    if target[side].carrier(old.occurrence()).is_some() {
                        return Err(RelQueryError::InconsistentIncrementalDelta);
                    }
                }
            }
        }
        let (next, mut effect) =
            self.advance_authoritative_batched(commit, context, registry, sparse)?;
        effect.source_views = Some(source.clone());
        effect.target_views = Some(target.clone());
        let mut next =
            Arc::try_unwrap(next).map_err(|_| RelQueryError::InconsistentIncrementalDelta)?;
        next.authoritative = Some(target);
        let _certified = effect.certify_cross_relation_counts(self, &next)?;
        Ok((Arc::new(next), effect))
    }

    fn advance_authoritative_batched(
        self: &Arc<Self>,
        commit: &CarrierCommitEffect,
        context: &SemanticContext,
        registry: &SemanticRegistry,
        sparse: bool,
    ) -> Result<(Arc<Self>, GammaPrimaryCarrierEffect), RelQueryError> {
        if self
            .semantic_revision
            .is_some_and(|revision| revision != context.revision())
        {
            return Err(RelQueryError::SemanticRevisionMismatch);
        }
        if self.revision != commit.source_revision()
            || commit.source_revision() == commit.target_revision()
            || self.authoritative.is_none()
            || self.handles.is_some()
        {
            return Err(RelQueryError::RevisionBindingMismatch);
        }
        let mut edits: BTreeMap<CanonicalEqKey, Vec<(usize, Arc<Carrier>, bool)>> = BTreeMap::new();
        for mutation in commit.mutations() {
            match mutation {
                CarrierMutation::Create { new } => {
                    if let Some(side) = self.side(new.owner()) {
                        let key = self.key(side, new, context, registry)?;
                        edits
                            .entry(key)
                            .or_default()
                            .push((side, Arc::clone(new), true));
                    }
                }
                CarrierMutation::Delete { source, old } => {
                    if let Some(side) = self.side(source.owner) {
                        if source.owner != old.owner() || source.occurrence != old.occurrence() {
                            return Err(RelQueryError::InconsistentIncrementalDelta);
                        }
                        let key = self.key(side, old, context, registry)?;
                        edits
                            .entry(key)
                            .or_default()
                            .push((side, Arc::clone(old), false));
                    }
                }
                CarrierMutation::Update { source, old, new } => {
                    if let Some(side) = self.side(source.owner) {
                        if old.owner() != source.owner
                            || old.occurrence() != source.occurrence
                            || new.owner() != source.owner
                        {
                            return Err(RelQueryError::InconsistentIncrementalDelta);
                        }
                        let old_key = self.key(side, old, context, registry)?;
                        let new_key = self.key(side, new, context, registry)?;
                        edits
                            .entry(old_key)
                            .or_default()
                            .push((side, Arc::clone(old), false));
                        edits
                            .entry(new_key)
                            .or_default()
                            .push((side, Arc::clone(new), true));
                    }
                }
            }
        }
        let mut next = (**self).clone();
        if sparse && next.sparse_cells.is_none() {
            next.sparse_cells = Some(PersistentOrdMap::default());
        }
        let mut changed = Vec::with_capacity(edits.len());
        let mut source_native_left_touched = Vec::new();
        for (key, changes) in edits {
            source_native_left_touched.extend(
                changes
                    .iter()
                    .filter(|(side, _, _)| *side == 0)
                    .map(|(_, carrier, _)| (key.clone(), carrier.occurrence())),
            );
            let before = next.resolved_cell(&key).cloned().unwrap_or_default();
            let mut after = (*before).clone();
            after.left.compact();
            after.right.compact();
            for (side, carrier, insert) in changes {
                let handle = carrier.occurrence();
                let members = if side == 0 {
                    &mut after.left
                } else {
                    &mut after.right
                };
                if insert {
                    if !members.insert(handle, &carrier) {
                        return Err(RelQueryError::InconsistentIncrementalDelta);
                    }
                } else {
                    let old = members
                        .carrier(
                            handle,
                            next.authoritative.as_ref().map(|views| &views[side]),
                        )
                        .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
                    if old.relation_row() != carrier.relation_row() || !members.remove(&handle) {
                        return Err(RelQueryError::InconsistentIncrementalDelta);
                    }
                }
                if side == 0 {
                    after.left_xor ^= semantic_word(handle);
                }
            }
            next.anti_count = next
                .anti_count
                .checked_sub(before.anti())
                .and_then(|count| count.checked_add(after.anti()))
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            next.anti_xor ^= before.anti_xor() ^ after.anti_xor();
            next.gamma_count = next
                .gamma_count
                .checked_sub(before.gamma())
                .and_then(|count| count.checked_add(after.gamma()))
                .ok_or(RelQueryError::InconsistentIncrementalDelta)?;
            let after = Arc::new(after);
            next.write_cell(key.clone(), Arc::clone(&after));
            changed.push(GammaPrimaryClassEffect { key, before, after });
        }
        next.revision = commit.target_revision();
        source_native_left_touched.sort_unstable();
        source_native_left_touched.dedup();
        let effect = GammaPrimaryCarrierEffect {
            source_revision: self.revision,
            target_revision: next.revision,
            gamma_before: self.gamma_count,
            gamma_after: next.gamma_count,
            anti_before: self.anti_count,
            anti_after: next.anti_count,
            changed,
            source_views: None,
            target_views: None,
            source_native_left_touched: Some(source_native_left_touched.into_iter().collect()),
        };
        let _certified = effect.certify_cross_relation_counts(self, &next)?;
        Ok((Arc::new(next), effect))
    }

    /// Rebinds a dependency-retained frame after an unrelated published revision.
    #[must_use]
    pub fn rebind_revision(self: &Arc<Self>, revision: RevisionId) -> Arc<Self> {
        let mut next = (**self).clone();
        next.revision = revision;
        Arc::new(next)
    }

    /// Complete output on explicit read, never as part of a one-class commit.
    #[must_use]
    pub fn anti_rows(&self) -> Vec<Row> {
        if let Some(authoritative) = &self.authoritative {
            let mut visible = BTreeSet::new();
            self.for_each_resolved_cell(|cell| {
                if cell.right.is_empty() {
                    visible.extend(cell.left.handles());
                }
            });
            let mut rows = Vec::with_capacity(visible.len());
            for position in 0..authoritative[0].rows.len() {
                if let Some(carrier) = authoritative[0].rows.carrier_at(position)
                    && visible.contains(&carrier.occurrence())
                    && let Some(row) = carrier.relation_row()
                {
                    rows.push(row.clone());
                }
            }
            return rows;
        }
        let mut result = Vec::with_capacity(self.anti_count);
        for (handle, key) in &self.handles.as_ref().expect("standalone handles")[0] {
            if let Some(cell) = self.resolved_cell(key)
                && cell.right.is_empty()
                && let Some(carrier) = cell.left.carrier(*handle, None)
                && let Some(row) = carrier.relation_row()
            {
                result.push(row.clone());
            }
        }
        result
    }

    /// Atomic source-bound carrier transition. Error leaves the source root unchanged.
    pub fn advance(
        self: &Arc<Self>,
        commit: &CarrierCommitEffect,
        context: &SemanticContext,
        registry: &SemanticRegistry,
    ) -> Result<(Arc<Self>, GammaPrimaryCarrierEffect), RelQueryError> {
        if self.authoritative.is_some() {
            return Err(RelQueryError::InconsistentIncrementalDelta);
        }
        self.advance_impl(commit, context, registry, false)
    }

    fn advance_impl(
        self: &Arc<Self>,
        commit: &CarrierCommitEffect,
        context: &SemanticContext,
        registry: &SemanticRegistry,
        sparse: bool,
    ) -> Result<(Arc<Self>, GammaPrimaryCarrierEffect), RelQueryError> {
        if self
            .semantic_revision
            .is_some_and(|revision| revision != context.revision())
        {
            return Err(RelQueryError::SemanticRevisionMismatch);
        }
        if self.revision != commit.source_revision() {
            return Err(RelQueryError::RevisionBindingMismatch);
        }
        if commit.source_revision() == commit.target_revision() {
            return Err(RelQueryError::RevisionBindingMismatch);
        }
        let mut next = (**self).clone();
        if sparse && next.sparse_cells.is_none() {
            next.sparse_cells = Some(PersistentOrdMap::default());
        }
        let mut originals = BTreeMap::new();
        for mutation in commit.mutations() {
            match mutation {
                CarrierMutation::Create { new } => {
                    if let Some(side) = next.side(new.owner()) {
                        next.apply_one(side, new, true, context, registry, &mut originals)?;
                    }
                }
                CarrierMutation::Delete { source, old } => {
                    if let Some(side) = next.side(source.owner) {
                        if old.owner() != source.owner || old.occurrence() != source.occurrence {
                            return Err(RelQueryError::InconsistentIncrementalDelta);
                        }
                        next.apply_one(side, old, false, context, registry, &mut originals)?;
                    }
                }
                CarrierMutation::Update { source, old, new } => {
                    if let Some(side) = next.side(source.owner) {
                        if old.owner() != source.owner
                            || old.occurrence() != source.occurrence
                            || new.owner() != source.owner
                        {
                            return Err(RelQueryError::InconsistentIncrementalDelta);
                        }
                        next.apply_one(side, old, false, context, registry, &mut originals)?;
                        next.apply_one(side, new, true, context, registry, &mut originals)?;
                    }
                }
            }
        }
        next.revision = commit.target_revision();
        let changed = originals
            .into_iter()
            .map(|(key, before)| GammaPrimaryClassEffect {
                after: next.resolved_cell(&key).cloned().unwrap_or_default(),
                key,
                before,
            })
            .collect();
        let effect = GammaPrimaryCarrierEffect {
            source_revision: self.revision,
            target_revision: next.revision,
            gamma_before: self.gamma_count,
            gamma_after: next.gamma_count,
            anti_before: self.anti_count,
            anti_after: next.anti_count,
            changed,
            source_views: None,
            target_views: None,
            source_native_left_touched: None,
        };
        let _certified = effect.certify_cross_relation_counts(self, &next)?;
        Ok((Arc::new(next), effect))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kernel_model::Value;
    use kernel_schema::{
        RelationDef, RelationSemantics, ScalarType, Schema, SemanticEnvironment, TypeExpr,
    };
    use kernel_semantics::{CarrierMutation, EquivalenceModule, SourceOccurrenceHandle};
    use kernel_types::{SchemaRevisionId, SemanticEnvId};

    fn fixture() -> (
        SemanticContext,
        SemanticRegistry,
        SemanticId,
        [SemanticId; 2],
    ) {
        let eq = SemanticId::new(900);
        let relations = [SemanticId::new(901), SemanticId::new(902)];
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(1));
        environment.pin_module(eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(1));
        for id in relations {
            schema
                .define_relation(RelationDef {
                    id,
                    columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                    semantics: RelationSemantics::Bag {
                        column_equivalences: vec![eq],
                    },
                })
                .unwrap();
        }
        (
            SemanticContext {
                schema,
                environment,
            },
            registry,
            eq,
            relations,
        )
    }
    fn row(
        relation: SemanticId,
        revision: u64,
        slot: usize,
        generation: u64,
        key: i64,
    ) -> Arc<Carrier> {
        Arc::new(Carrier::new_relation_occurrence(
            relation,
            Arc::new(vec![Value::I64(key)]),
            RevisionId::new(revision),
            StableRowHandle { slot, generation },
            Arc::from([]),
        ))
    }
    fn creation(carrier: Arc<Carrier>) -> CarrierMutation {
        CarrierMutation::Create { new: carrier }
    }
    fn removal(carrier: Arc<Carrier>, source: u64) -> CarrierMutation {
        CarrierMutation::Delete {
            source: SourceOccurrenceHandle::new(
                RevisionId::new(source),
                carrier.owner(),
                carrier.occurrence(),
            ),
            old: carrier,
        }
    }
    fn commit(source: u64, target: u64, mutations: Vec<CarrierMutation>) -> CarrierCommitEffect {
        CarrierCommitEffect::new(RevisionId::new(source), RevisionId::new(target), mutations)
    }

    #[test]
    fn cont644_source_native_update_retains_handle_and_exact_gamma_classes() {
        let (context, registry, equivalence, relations) = fixture();
        let h0 = StableRowHandle {
            slot: 0,
            generation: 0,
        };
        let h1 = StableRowHandle {
            slot: 1,
            generation: 0,
        };
        let r0 = StableRowHandle {
            slot: 0,
            generation: 1,
        };
        let source = GammaPrimaryCarrierFrame::empty(
            RevisionId::new(5),
            relations[0],
            relations[1],
            [0, 0],
            equivalence,
        )
        .unwrap()
        .bootstrap_source_native_i64([(h0, 2), (h1, 2)], [(r0, 2)], &context, &registry)
        .unwrap();
        assert_eq!((source.gamma_count(), source.anti_count()), (2, 0));
        let update =
            |source_revision: u64, old: Arc<Carrier>, new: Arc<Carrier>| CarrierMutation::Update {
                source: SourceOccurrenceHandle::new(
                    RevisionId::new(source_revision),
                    old.owner(),
                    old.occurrence(),
                ),
                old,
                new,
            };
        let move_one = commit(
            5,
            6,
            vec![update(
                5,
                row(relations[0], 5, 1, 0, 2),
                row(relations[0], 6, 1, 0, 4),
            )],
        );
        let (moved, effect) = source
            .advance_source_native_i64(&move_one, &context)
            .unwrap();
        assert_eq!((moved.gamma_count(), moved.anti_count()), (1, 1));
        assert_eq!((effect.gamma_before, effect.gamma_after), (2, 1));
        assert_eq!(moved.source_native_anti_handles(), Some(vec![h1]));
        assert_eq!((source.gamma_count(), source.anti_count()), (2, 0));
        let (restored, _) = moved
            .advance_source_native_i64(
                &commit(
                    6,
                    7,
                    vec![update(
                        6,
                        row(relations[0], 6, 1, 0, 4),
                        row(relations[0], 7, 1, 0, 2),
                    )],
                ),
                &context,
            )
            .unwrap();
        assert_eq!((restored.gamma_count(), restored.anti_count()), (2, 0));
        assert_eq!(restored.source_native_anti_handles(), Some(vec![]));
        let (same_key, _) = source
            .advance_source_native_i64(
                &commit(
                    5,
                    6,
                    vec![update(
                        5,
                        row(relations[0], 5, 1, 0, 2),
                        row(relations[0], 6, 1, 0, 2),
                    )],
                ),
                &context,
            )
            .unwrap();
        assert_eq!((same_key.gamma_count(), same_key.anti_count()), (2, 0));
        assert_eq!(same_key.source_native_anti_handles(), Some(vec![]));
        for bad in [
            update(
                4,
                row(relations[0], 5, 1, 0, 2),
                row(relations[0], 6, 1, 0, 4),
            ),
            update(
                5,
                row(relations[0], 5, 1, 0, 3),
                row(relations[0], 6, 1, 0, 4),
            ),
            update(
                5,
                row(relations[0], 5, 1, 0, 2),
                row(relations[0], 6, 2, 0, 4),
            ),
            update(
                5,
                row(relations[0], 5, 1, 0, 2),
                row(relations[1], 6, 1, 0, 4),
            ),
        ] {
            assert!(
                source
                    .advance_source_native_i64(&commit(5, 6, vec![bad]), &context)
                    .is_err()
            );
        }
        assert!(
            source
                .advance_source_native_i64(
                    &commit(
                        5,
                        6,
                        vec![
                            update(
                                5,
                                row(relations[0], 5, 1, 0, 2),
                                row(relations[0], 6, 1, 0, 4)
                            ),
                            update(
                                5,
                                row(relations[0], 5, 1, 0, 2),
                                row(relations[0], 6, 1, 0, 8)
                            ),
                        ]
                    ),
                    &context
                )
                .is_err()
        );
        assert!(
            moved
                .advance_source_native_i64(&move_one, &context)
                .is_err()
        );
    }

    #[derive(Debug)]
    struct SyntheticPhysicalReader407 {
        rows: Vec<Arc<Carrier>>,
    }

    impl GammaPhysicalCarrierReader404 for SyntheticPhysicalReader407 {
        fn as_any(&self) -> &dyn std::any::Any {
            self
        }
        fn len(&self) -> usize {
            self.rows.len()
        }
        fn occurrence_birth_at(&self, rank: usize) -> Option<(StableRowHandle, RevisionId)> {
            self.rows
                .get(rank)
                .map(|row| (row.occurrence(), row.source_revision()))
        }
        fn carrier_at(&self, rank: usize) -> Option<Arc<Carrier>> {
            self.rows.get(rank).cloned()
        }
        fn carrier_rank(&self, handle: StableRowHandle) -> Option<usize> {
            self.rows.iter().position(|row| row.occurrence() == handle)
        }
    }

    #[test]
    fn cont407_physical_source_bootstrap_matches_bag_oracle_without_row_retention() {
        let (context, registry, equivalence, relations) = fixture();
        let revisions = [3_u64, 5, 3, 7];
        let values = [[0, 1, 1, 2].as_slice(), [1, 2, 2].as_slice()];
        let views = relations.map(|relation| {
            let side = usize::from(relation == relations[1]);
            let rows = values[side]
                .iter()
                .enumerate()
                .map(|(i, &key)| row(relation, revisions[i], 20 + i, side as u64, key))
                .collect();
            GammaAuthoritativeRowView {
                rows: GammaRowBacking404::Physical(Arc::new(SyntheticPhysicalReader407 { rows })),
                source_revision: RevisionId::new(7),
                certified_transition: None,
            }
        });
        let genesis = GammaPrimaryCarrierFrame::empty(
            RevisionId::new(7),
            relations[0],
            relations[1],
            [0, 0],
            equivalence,
        )
        .unwrap();
        let mut builder = genesis
            .begin_physical_source_bound_i64_bootstrap407(
                RevisionId::new(7),
                views.clone(),
                &context,
                &registry,
            )
            .unwrap();
        for (side, values) in values.into_iter().enumerate() {
            for (rank, &key) in values.iter().enumerate() {
                let carrier = views[side].rows.carrier_at(rank).unwrap();
                builder.push(side, carrier.occurrence(), key).unwrap();
            }
        }
        let frame = builder.finish().unwrap();
        assert_eq!(frame.gamma_count(), 4);
        assert_eq!(frame.anti_count(), 1);
        assert_eq!(frame.gamma_carrier_reference_count(), 0);
        assert_eq!(
            frame.singleton_row().unwrap().relation_row(),
            Some(&vec![Value::I64(0)])
        );
        let mut wrong = genesis
            .begin_physical_source_bound_i64_bootstrap407(
                RevisionId::new(7),
                views.clone(),
                &context,
                &registry,
            )
            .unwrap();
        let second = views[0].rows.carrier_at(1).unwrap();
        assert!(wrong.push(0, second.occurrence(), 1).is_err());
        assert!(wrong.finish().is_err());
        let mut duplicate = genesis
            .begin_physical_source_bound_i64_bootstrap407(
                RevisionId::new(7),
                views.clone(),
                &context,
                &registry,
            )
            .unwrap();
        let first = views[0].rows.carrier_at(0).unwrap();
        duplicate.push(0, first.occurrence(), 0).unwrap();
        assert!(duplicate.push(0, first.occurrence(), 0).is_err());
        assert!(
            genesis
                .begin_physical_source_bound_i64_bootstrap407(
                    RevisionId::new(6),
                    views,
                    &context,
                    &registry,
                )
                .is_err()
        );
    }

    /// CONT57: exact B1 receipt drives Gamma authority directly, no successor
    /// witness is touched by the candidate reader. Eager oracle is independent.
    #[test]
    fn cont57_deferred_gamma_reader_matches_eager_and_fails_closed() {
        for set in [false, true] {
            for n in [1_000usize, 10_000, 20_000] {
                for operation in 0..3 {
                    let (mut context, registry, eq, relations) = fixture();
                    let relation = relations[0];
                    if set {
                        let mut schema = Schema::new(SchemaRevisionId::new(1));
                        for id in relations {
                            schema
                                .define_relation(RelationDef {
                                    id,
                                    columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                                    semantics: RelationSemantics::Set {
                                        column_equivalences: vec![eq],
                                    },
                                })
                                .unwrap();
                        }
                        context.schema = schema;
                    }
                    let values = (0..n)
                        .map(|i| vec![Value::I64(if set { i as i64 } else { (i % 64) as i64 })])
                        .collect::<Vec<_>>();
                    let ty = RelExpr::Scan(relation)
                        .typecheck(&context, &registry)
                        .unwrap();
                    let source = RelationBaseWitness::build(
                        RevisionId::new(0),
                        relation,
                        &values,
                        ty.clone(),
                        &context,
                        &registry,
                    )
                    .unwrap();
                    let source_carriers = source
                        .occurrence_handles_in_logical_order()
                        .into_iter()
                        .enumerate()
                        .map(|(i, h)| {
                            row(
                                relation,
                                0,
                                h.slot,
                                h.generation,
                                match values[i][0] {
                                    Value::I64(x) => x,
                                    _ => unreachable!(),
                                },
                            )
                        })
                        .collect::<Vec<_>>();
                    let source_rows =
                        SharedRelationRows::from_relation_carriers(relation, source_carriers)
                            .unwrap();
                    let old_view = GammaAuthoritativeRowView::bind(&source, &source_rows).unwrap();
                    let removed = if operation != 0 {
                        vec![values[0].clone()]
                    } else {
                        vec![]
                    };
                    let inserted = if operation != 1 {
                        vec![vec![Value::I64(30_000 + operation)]]
                    } else {
                        vec![]
                    };
                    let delta = RelationDelta {
                        removed,
                        inserted,
                        result_type: ty,
                    };
                    let effect = source
                        .derive_exact_occurrence_effect(RevisionId::new(1), &delta)
                        .unwrap();
                    let deferred = effect.to_deferred_authority();
                    let eager = source
                        .advance(RevisionId::new(1), &delta, &registry)
                        .unwrap();
                    let mut mutations = Vec::new();
                    for &handle in effect.removed_handles() {
                        let pos = source.logical_position_of_handle(handle).unwrap();
                        mutations.push(removal(source_rows.carrier_at(pos).unwrap().clone(), 0));
                    }
                    let mut insert_carriers = Vec::new();
                    for (&handle, entry) in effect.inserted_handles().iter().zip(&delta.inserted) {
                        let Value::I64(v) = entry[0] else {
                            unreachable!()
                        };
                        let new = row(relation, 1, handle.slot, handle.generation, v);
                        mutations.push(creation(new.clone()));
                        insert_carriers.push(new);
                    }
                    let carrier_effect = commit(0, 1, mutations);
                    assert!(deferred.certifies_carrier_transition(
                        &source,
                        relation,
                        &carrier_effect,
                    ));
                    let next_rows = source_rows
                        .patch_carriers_persistent(
                            relation,
                            effect.removed_positions(),
                            insert_carriers,
                        )
                        .unwrap();
                    let old = old_view
                        .successor_from_revision_rows(
                            relation,
                            &source,
                            &eager,
                            &next_rows,
                            &carrier_effect,
                        )
                        .unwrap();
                    let new = old_view
                        .successor_from_deferred_revision_rows(
                            relation,
                            &source,
                            &deferred,
                            &next_rows,
                            &carrier_effect,
                        )
                        .unwrap();
                    assert_eq!(old, new, "set={set} n={n} operation={operation}");
                    if std::env::var_os("CFMD_CONT57_BENCH").is_some() {
                        use std::{hint::black_box, time::Instant};
                        const REPS: usize = 100;
                        for round in 0..44 {
                            let run_eager = || {
                                let start = Instant::now();
                                for _ in 0..REPS {
                                    let witness = source
                                        .advance(RevisionId::new(1), black_box(&delta), &registry)
                                        .unwrap();
                                    black_box(
                                        old_view
                                            .successor_from_revision_rows(
                                                relation,
                                                &source,
                                                &witness,
                                                &next_rows,
                                                &carrier_effect,
                                            )
                                            .unwrap(),
                                    );
                                }
                                start.elapsed().as_nanos() / REPS as u128
                            };
                            let run_deferred = || {
                                let start = Instant::now();
                                for _ in 0..REPS {
                                    let receipt = source
                                        .derive_exact_occurrence_effect(
                                            RevisionId::new(1),
                                            black_box(&delta),
                                        )
                                        .unwrap();
                                    let view = receipt.to_deferred_authority();
                                    black_box(
                                        old_view
                                            .successor_from_deferred_revision_rows(
                                                relation,
                                                &source,
                                                &view,
                                                &next_rows,
                                                &carrier_effect,
                                            )
                                            .unwrap(),
                                    );
                                }
                                start.elapsed().as_nanos() / REPS as u128
                            };
                            let (old_ns, new_ns) = if round % 2 == 0 {
                                (run_eager(), run_deferred())
                            } else {
                                let newer = run_deferred();
                                (run_eager(), newer)
                            };
                            println!(
                                "CONT57_AB|set={set}|n={n}|op={operation}|round={round}|old_ns={old_ns}|new_ns={new_ns}"
                            );
                        }
                    }

                    // Same handles, wrong value: never authorize a Carrier payload
                    // not corresponding to the exact typed B1 delta.
                    if !effect.inserted_handles().is_empty() {
                        let mut tampered = Vec::new();
                        for mutation in carrier_effect.mutations() {
                            match mutation {
                                CarrierMutation::Create { new } => tampered.push(creation(row(
                                    relation,
                                    1,
                                    new.occurrence().slot,
                                    new.occurrence().generation,
                                    -9999,
                                ))),
                                other => tampered.push(other.clone()),
                            }
                        }
                        assert!(!deferred.certifies_carrier_transition(
                            &source,
                            relation,
                            &commit(0, 1, tampered),
                        ));
                    }
                    assert!(!deferred.certifies_carrier_transition(
                        &source,
                        relation,
                        &commit(0, 2, carrier_effect.mutations().to_vec()),
                    ));
                }
            }
        }
    }

    #[test]
    fn cont346_joint_gamma_anti_effects_reconcile_all_small_mixed_batches() {
        let (context, registry, eq, ids) = fixture();
        for l in 0..=4usize {
            for r in 0..=4usize {
                for nl in 0..=4usize {
                    for nr in 0..=4usize {
                        let root = GammaPrimaryCarrierFrame::empty(
                            RevisionId::new(0),
                            ids[0],
                            ids[1],
                            [0, 0],
                            eq,
                        )
                        .unwrap();
                        let left = (0..l).map(|i| row(ids[0], 1, i, 0, 7)).collect::<Vec<_>>();
                        let right = (0..r)
                            .map(|i| row(ids[1], 1, 10_000 + i, 0, 7))
                            .collect::<Vec<_>>();
                        let mut start = vec![
                            creation(row(ids[0], 1, 90_000, 0, 8)),
                            creation(row(ids[1], 1, 90_001, 0, 8)),
                        ];
                        start.extend(left.iter().cloned().map(creation));
                        start.extend(right.iter().cloned().map(creation));
                        let (source, _) = root
                            .advance(&commit(0, 1, start), &context, &registry)
                            .unwrap();
                        let mut changes = Vec::new();
                        for carrier in left.iter().skip(nl) {
                            changes.push(removal(Arc::clone(carrier), 1));
                        }
                        for carrier in right.iter().skip(nr) {
                            changes.push(removal(Arc::clone(carrier), 1));
                        }
                        for i in l..nl {
                            changes.push(creation(row(ids[0], 2, 20_000 + i, 1, 7)));
                        }
                        for i in r..nr {
                            changes.push(creation(row(ids[1], 2, 30_000 + i, 1, 7)));
                        }
                        let (target, effect) = source
                            .advance(&commit(1, 2, changes), &context, &registry)
                            .unwrap();
                        let cert = effect
                            .certify_cross_relation_counts(&source, &target)
                            .unwrap();
                        assert_eq!(
                            cert.gamma_totals(),
                            ((l * r + 1) as u128, (nl * nr + 1) as u128)
                        );
                        assert_eq!(
                            cert.anti_totals(),
                            (if r == 0 { l } else { 0 }, if nr == 0 { nl } else { 0 })
                        );
                        if l != nl || r != nr {
                            assert_eq!(cert.classes().len(), 1);
                            let class = cert.classes().next().unwrap();
                            assert_eq!(
                                (
                                    class.left_before,
                                    class.right_before,
                                    class.left_after,
                                    class.right_after
                                ),
                                (l, r, nl, nr)
                            );
                            assert_eq!(
                                class.mixed_cross_term,
                                (nl as i128 - l as i128) * (nr as i128 - r as i128)
                            );
                        } else {
                            assert_eq!(cert.classes().len(), 0);
                        }
                        if l == 1 && r == 0 && nl == 3 && nr == 2 {
                            let mut forged = effect.clone();
                            forged.gamma_after += 1;
                            assert!(
                                forged
                                    .certify_cross_relation_counts(&source, &target)
                                    .is_err()
                            );
                            let mut forged = effect.clone();
                            forged.changed[0].after = Arc::clone(&forged.changed[0].before);
                            assert!(
                                forged
                                    .certify_cross_relation_counts(&source, &target)
                                    .is_err()
                            );
                            let mut forged = effect.clone();
                            forged.changed.push(forged.changed[0].clone());
                            assert!(
                                forged
                                    .certify_cross_relation_counts(&source, &target)
                                    .is_err()
                            );
                            assert!(
                                effect
                                    .certify_cross_relation_counts(&root, &target)
                                    .is_err()
                            );
                            let (foreign_source, _) = root
                                .advance(
                                    &commit(
                                        0,
                                        1,
                                        vec![
                                            creation(row(ids[0], 1, 90_000, 0, 8)),
                                            creation(row(ids[1], 1, 90_001, 0, 8)),
                                            creation(row(ids[0], 1, 88_888, 0, 7)),
                                        ],
                                    ),
                                    &context,
                                    &registry,
                                )
                                .unwrap();
                            assert_eq!(source.gamma_count(), foreign_source.gamma_count());
                            assert_eq!(source.anti_count(), foreign_source.anti_count());
                            assert_eq!(source.revision, foreign_source.revision);
                            assert!(
                                effect
                                    .certify_cross_relation_counts(&foreign_source, &target)
                                    .is_err()
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn singleton_carrier_gamma_and_bag_zero_crossings_are_exact() {
        let (ctx, reg, eq, ids) = fixture();
        let initial =
            GammaPrimaryCarrierFrame::empty(RevisionId::new(0), ids[0], ids[1], [0, 0], eq)
                .unwrap();
        let left0 = row(ids[0], 1, 4, 0, 0);
        let left1 = row(ids[0], 1, 5, 0, 1);
        let right1 = row(ids[1], 1, 9, 0, 1);
        let (frame, effect) = initial
            .advance(
                &commit(
                    0,
                    1,
                    vec![
                        creation(Arc::clone(&left0)),
                        creation(Arc::clone(&left1)),
                        creation(Arc::clone(&right1)),
                    ],
                ),
                &ctx,
                &reg,
            )
            .unwrap();
        assert_eq!((frame.anti_count(), frame.gamma_count()), (1, 1));
        assert_eq!(
            frame.singleton_row().unwrap().relation_row(),
            left0.relation_row()
        );
        assert_eq!(
            effect.expand_anti_rows(),
            (vec![vec![Value::I64(0)]], vec![])
        );
        let right0 = row(ids[1], 2, 10, 0, 0);
        let (blocked, delta) = frame
            .advance(
                &commit(1, 2, vec![creation(Arc::clone(&right0))]),
                &ctx,
                &reg,
            )
            .unwrap();
        assert_eq!((blocked.anti_count(), blocked.gamma_count()), (0, 2));
        assert_eq!(
            delta.expand_anti_rows(),
            (vec![], vec![vec![Value::I64(0)]])
        );
        assert_eq!(frame.anti_count(), 1);
        let (restored, delta) = blocked
            .advance(&commit(2, 3, vec![removal(right0, 2)]), &ctx, &reg)
            .unwrap();
        assert_eq!((restored.anti_count(), restored.gamma_count()), (1, 1));
        assert_eq!(
            delta.expand_anti_rows(),
            (vec![vec![Value::I64(0)]], vec![])
        );
        let d = row(ids[0], 4, 14, 1, 0);
        let (dup, delta) = restored
            .advance(&commit(3, 4, vec![creation(Arc::clone(&d))]), &ctx, &reg)
            .unwrap();
        assert_eq!((dup.anti_count(), dup.gamma_count()), (2, 1));
        assert!(dup.singleton_row().is_none());
        assert_eq!(
            delta.expand_anti_rows(),
            (vec![vec![Value::I64(0)]], vec![])
        );
        let (last, delta) = dup
            .advance(&commit(4, 5, vec![removal(d, 4)]), &ctx, &reg)
            .unwrap();
        assert_eq!((last.anti_count(), last.gamma_count()), (1, 1));
        assert_eq!(
            delta.expand_anti_rows(),
            (vec![], vec![vec![Value::I64(0)]])
        );
    }

    #[test]
    fn mismatch_and_wrong_source_fail_closed_without_mutating_pinned_root() {
        let (ctx, reg, eq, ids) = fixture();
        let root = GammaPrimaryCarrierFrame::empty(RevisionId::new(0), ids[0], ids[1], [0, 0], eq)
            .unwrap();
        let x = row(ids[0], 1, 1, 0, 5);
        let (frame, _) = root
            .advance(&commit(0, 1, vec![creation(Arc::clone(&x))]), &ctx, &reg)
            .unwrap();
        let wrong = commit(0, 2, vec![removal(x.clone(), 0)]);
        assert!(matches!(
            frame.advance(&wrong, &ctx, &reg),
            Err(RelQueryError::RevisionBindingMismatch)
        ));
        let fraud = row(ids[0], 2, 1, 0, 99);
        assert!(matches!(
            frame.advance(&commit(1, 2, vec![removal(fraud, 1)]), &ctx, &reg),
            Err(RelQueryError::InconsistentIncrementalDelta)
        ));
        assert_eq!(frame.anti_count(), 1);
        assert_eq!(root.anti_count(), 0);
        let duplicate = row(ids[0], 2, 1, 0, 99);
        assert!(matches!(
            frame.advance(&commit(1, 2, vec![creation(duplicate)]), &ctx, &reg),
            Err(RelQueryError::InconsistentIncrementalDelta)
        ));
    }

    #[test]
    fn randomized_3000_mutations_match_exact_bag_oracle_and_gamma() {
        let (ctx, reg, eq, ids) = fixture();
        let mut frame =
            GammaPrimaryCarrierFrame::empty(RevisionId::new(0), ids[0], ids[1], [0, 0], eq)
                .unwrap();
        let mut rows: [Vec<Arc<Carrier>>; 2] = [Vec::new(), Vec::new()];
        let mut seed = 0x6df56ea4b124u64;
        let mut serial = 0usize;
        for i in 1..=3000u64 {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let side = ((seed >> 5) & 1) as usize;
            let insert = rows[side].is_empty() || seed & 3 != 0;
            let op = if insert {
                serial += 1;
                let c = row(ids[side], i, serial, 0, ((seed >> 13) % 13) as i64);
                rows[side].push(Arc::clone(&c));
                creation(c)
            } else {
                let index = ((seed >> 7) as usize) % rows[side].len();
                removal(rows[side].swap_remove(index), i - 1)
            };
            let (successor, effect) = frame
                .advance(&commit(i - 1, i, vec![op]), &ctx, &reg)
                .unwrap();
            let mut counts = [[0u128; 13]; 2];
            for s in 0..2 {
                for carrier in &rows[s] {
                    let Value::I64(k) = carrier.relation_row().unwrap()[0] else {
                        panic!("wrong data")
                    };
                    counts[s][k as usize] += 1;
                }
            }
            let oracle_anti: usize = (0..13)
                .filter(|&k| counts[1][k] == 0)
                .map(|k| counts[0][k] as usize)
                .sum();
            let oracle_gamma: u128 = (0..13).map(|k| counts[0][k] * counts[1][k]).sum();
            assert_eq!(
                (successor.anti_count(), successor.gamma_count()),
                (oracle_anti, oracle_gamma),
                "revision {i}"
            );
            let (inserted, removed) = effect.expand_anti_rows();
            let (old_anti, _) = frame_oracle(&frame);
            let (new_anti, _) = frame_oracle(&successor);
            let mut actual = old_anti;
            for r in removed {
                let p = actual
                    .iter()
                    .position(|x| x == &r)
                    .expect("exact removed row");
                actual.swap_remove(p);
            }
            actual.extend(inserted);
            actual.sort_by_key(|r| match r[0] {
                Value::I64(n) => n,
                _ => 0,
            });
            assert_eq!(actual, new_anti, "row delta revision {i}");
            frame = successor;
        }
    }
    #[test]
    fn cont60_sparse_gamma_class_overlay_preserves_128_transitions_and_sources() {
        let (context, registry, eq, relations) = fixture();
        let left = (0..32)
            .map(|i| row(relations[0], 0, i, 0, i as i64))
            .collect::<Vec<_>>();
        let root = GammaPrimaryCarrierFrame::empty(
            RevisionId::new(0),
            relations[0],
            relations[1],
            [0, 0],
            eq,
        )
        .unwrap()
        .bootstrap(&left, &[], &context, &registry)
        .unwrap();
        let mut eager = Arc::clone(&root);
        let mut sparse = Arc::clone(&root);
        let mut active = None;
        for step in 0..128_u64 {
            let mutation = if step % 2 == 0 {
                let c = row(
                    relations[1],
                    step + 1,
                    (step / 2) as usize,
                    0,
                    ((step / 2) % 32) as i64,
                );
                active = Some(Arc::clone(&c));
                creation(c)
            } else {
                removal(active.take().unwrap(), step)
            };
            let effect = commit(step, step + 1, vec![mutation]);
            let before = eager.anti_rows();
            let (next_eager, reference) = eager.advance(&effect, &context, &registry).unwrap();
            let (next_sparse, actual) = sparse
                .advance_impl(&effect, &context, &registry, true)
                .unwrap();
            assert_eq!(
                (
                    reference.gamma_before,
                    reference.gamma_after,
                    reference.anti_before,
                    reference.anti_after
                ),
                (
                    actual.gamma_before,
                    actual.gamma_after,
                    actual.anti_before,
                    actual.anti_after
                )
            );
            assert_eq!(reference.expand_anti_rows(), actual.expand_anti_rows());
            assert_eq!(next_eager.anti_rows(), next_sparse.anti_rows());
            assert_eq!(next_eager.gamma_count(), next_sparse.gamma_count());
            if step == 0 {
                assert_eq!(root.anti_rows(), before);
            }
            eager = next_eager;
            sparse = next_sparse;
        }
        assert!(
            sparse
                .sparse_cells
                .as_ref()
                .is_some_and(|cells| cells.len() == 32)
        );
        assert!(root.sparse_cells.is_none());
    }

    #[test]
    fn cont60_sparse_gamma_prunes_ephemeral_class_without_losing_empty_base_shadow() {
        let (context, registry, eq, relations) = fixture();
        let root = GammaPrimaryCarrierFrame::empty(
            RevisionId::new(0),
            relations[0],
            relations[1],
            [0, 0],
            eq,
        )
        .unwrap();
        let base = row(relations[0], 0, 0, 0, 1);
        let mut current = root.bootstrap(&[base], &[], &context, &registry).unwrap();
        let mut expected = current.clone();
        for i in 0..128_u64 {
            let inserted = row(relations[1], 2 * i + 1, i as usize, 0, 1000 + i as i64);
            let add = commit(2 * i, 2 * i + 1, vec![creation(Arc::clone(&inserted))]);
            current = current
                .advance_impl(&add, &context, &registry, true)
                .unwrap()
                .0;
            expected = expected.advance(&add, &context, &registry).unwrap().0;
            assert_eq!(current.anti_rows(), expected.anti_rows());
            let remove = commit(2 * i + 1, 2 * i + 2, vec![removal(inserted, 2 * i + 1)]);
            current = current
                .advance_impl(&remove, &context, &registry, true)
                .unwrap()
                .0;
            expected = expected.advance(&remove, &context, &registry).unwrap().0;
            assert_eq!(current.gamma_count(), expected.gamma_count());
            assert_eq!(current.anti_rows(), expected.anti_rows());
            assert_eq!(current.sparse_cells.as_ref().unwrap().len(), 0);
        }
    }

    fn frame_oracle(frame: &Arc<GammaPrimaryCarrierFrame>) -> (Vec<Row>, u128) {
        let mut result = Vec::new();
        for (_, cell) in &frame.cells {
            if cell.right.is_empty() {
                for handle in cell.left.handles() {
                    let carrier = cell
                        .left
                        .carrier(handle, frame.authoritative.as_ref().map(|views| &views[0]))
                        .unwrap();
                    result.push(carrier.relation_row().unwrap().clone());
                }
            }
        }
        result.sort_by_key(|r| match r[0] {
            Value::I64(n) => n,
            _ => 0,
        });
        (result, frame.gamma_count())
    }
}

#[cfg(test)]
mod matched_bench {
    use super::*;
    use crate::{AggregateSpec, RelExpr, WorkloadSelectedObservationPlan};
    use kernel_model::{FiniteModel, Value};
    use kernel_schema::{
        RelationDef, RelationSemantics, ScalarType, Schema, SemanticEnvironment, TypeExpr,
    };
    use kernel_semantics::{CarrierMutation, EquivalenceModule};
    use kernel_types::{SchemaRevisionId, SemanticEnvId};
    use std::{hint::black_box, time::Instant};

    fn context() -> (
        SemanticContext,
        SemanticRegistry,
        SemanticId,
        [SemanticId; 2],
    ) {
        let eq = SemanticId::new(9100);
        let ids = [SemanticId::new(9101), SemanticId::new(9102)];
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut env = SemanticEnvironment::new(SemanticEnvId::new(1));
        env.pin_module(eq, digest);
        let mut schema = Schema::new(SchemaRevisionId::new(1));
        for id in ids {
            schema
                .define_relation(RelationDef {
                    id,
                    columns: vec![TypeExpr::Scalar(ScalarType::I64)],
                    semantics: RelationSemantics::Bag {
                        column_equivalences: vec![eq],
                    },
                })
                .unwrap();
        }
        (
            SemanticContext {
                schema,
                environment: env,
            },
            registry,
            eq,
            ids,
        )
    }

    #[test]
    #[ignore = "matched release R&D: cargo test --release -p kernel-query benchmark_real_carrier_gamma_primary_vs_selected -- --ignored --nocapture"]
    fn benchmark_real_carrier_gamma_primary_vs_selected() {
        for n in [1000_usize, 10000, 20000] {
            let (ctx, registry, eq, ids) = context();
            let mut model = FiniteModel::default();
            model
                .relations
                .insert(ids[0], (0..n).map(|i| vec![Value::I64(i as i64)]).collect());
            model.relations.insert(
                ids[1],
                (1..=n).map(|i| vec![Value::I64(i as i64)]).collect(),
            );
            let scan_l = RelExpr::Scan(ids[0]);
            let scan_r = RelExpr::Scan(ids[1]);
            let antijoin = RelExpr::AntiJoin {
                left: Box::new(scan_l.clone()),
                right: Box::new(scan_r.clone()),
                left_column: 0,
                right_column: 0,
                equivalence: eq,
            };
            let gamma = RelExpr::Group {
                input: Box::new(RelExpr::JoinEq {
                    left: Box::new(scan_l),
                    right: Box::new(scan_r),
                    left_column: 0,
                    right_column: 0,
                    equivalence: eq,
                }),
                group_columns: vec![],
                group_equivalences: vec![],
                aggregate: AggregateSpec::Count {
                    result_equivalence: eq,
                },
            };
            let anti_plan = WorkloadSelectedObservationPlan::compile_workload_selected(
                &antijoin, &model, &ctx, &registry,
            )
            .unwrap()
            .unwrap();
            let gamma_plan = WorkloadSelectedObservationPlan::compile_workload_selected(
                &gamma, &model, &ctx, &registry,
            )
            .unwrap()
            .unwrap();
            let root = GammaPrimaryCarrierFrame::compile_pair(
                RevisionId::new(0),
                &antijoin,
                &gamma,
                &ctx,
                &registry,
            )
            .unwrap()
            .expect("certified paired observation route");
            let mut seed_rows = Vec::with_capacity(2 * n);
            for i in 0..n {
                seed_rows.push(CarrierMutation::Create {
                    new: Arc::new(Carrier::new_relation_occurrence(
                        ids[0],
                        Arc::new(vec![Value::I64(i as i64)]),
                        RevisionId::new(1),
                        StableRowHandle {
                            slot: i,
                            generation: 0,
                        },
                        Arc::from([]),
                    )),
                });
                seed_rows.push(CarrierMutation::Create {
                    new: Arc::new(Carrier::new_relation_occurrence(
                        ids[1],
                        Arc::new(vec![Value::I64(i as i64 + 1)]),
                        RevisionId::new(1),
                        StableRowHandle {
                            slot: i,
                            generation: 0,
                        },
                        Arc::from([]),
                    )),
                });
            }
            let (root, _) = root
                .advance(
                    &CarrierCommitEffect::new(RevisionId::new(0), RevisionId::new(1), seed_rows),
                    &ctx,
                    &registry,
                )
                .unwrap();
            assert_eq!(root.anti_count(), 1);
            assert_eq!(root.gamma_count(), (n - 1) as u128);
            let event = CarrierCommitEffect::new(
                RevisionId::new(1),
                RevisionId::new(2),
                vec![CarrierMutation::Create {
                    new: Arc::new(Carrier::new_relation_occurrence(
                        ids[1],
                        Arc::new(vec![Value::I64(0)]),
                        RevisionId::new(2),
                        StableRowHandle {
                            slot: n + 1,
                            generation: 0,
                        },
                        Arc::from([]),
                    )),
                }],
            );
            let (after, diff) = root.advance(&event, &ctx, &registry).unwrap();
            let (added, removed) = diff.expand_anti_rows();
            assert!(added.is_empty());
            assert_eq!(removed, vec![vec![Value::I64(0)]]);
            assert_eq!((after.anti_count(), after.gamma_count()), (0, n as u128));
            let (anti_delta, gamma_delta) = diff
                .project_relation_deltas(
                    antijoin.typecheck(&ctx, &registry).unwrap(),
                    gamma.typecheck(&ctx, &registry).unwrap(),
                )
                .unwrap();
            assert_eq!(anti_delta.removed, vec![vec![Value::I64(0)]]);
            assert_eq!(gamma_delta.inserted, vec![vec![Value::I64(n as i64)]]);
            let mut baseline_anti = anti_plan.clone();
            let mut baseline_gamma = gamma_plan.clone();
            let anti_effect = baseline_anti.observe(&event, &ctx, &registry).unwrap();
            let gamma_effect = baseline_gamma.observe(&event, &ctx, &registry).unwrap();
            assert_eq!(anti_effect.removed.len(), 1);
            assert_eq!(anti_effect.removed[0].row().unwrap(), &vec![Value::I64(0)]);
            assert_eq!(
                gamma_effect.inserted[0].row().unwrap(),
                &vec![Value::I64(n as i64)]
            );
            let mut selected = Vec::new();
            let mut primary = Vec::new();
            for pass in 0..11 {
                let mut time_selected = 0u128;
                let mut time_primary = 0u128;
                for _ in 0..400 {
                    if pass % 2 == 0 {
                        let start = Instant::now();
                        let (next, e) = black_box(&root)
                            .advance(black_box(&event), &ctx, &registry)
                            .unwrap();
                        black_box(next.singleton_row());
                        black_box(e.gamma_after);
                        time_primary += start.elapsed().as_nanos();
                        let start = Instant::now();
                        let mut ap = black_box(anti_plan.clone());
                        let mut gp = black_box(gamma_plan.clone());
                        black_box(ap.observe(black_box(&event), &ctx, &registry).unwrap());
                        black_box(gp.observe(black_box(&event), &ctx, &registry).unwrap());
                        time_selected += start.elapsed().as_nanos();
                    } else {
                        let start = Instant::now();
                        let mut ap = black_box(anti_plan.clone());
                        let mut gp = black_box(gamma_plan.clone());
                        black_box(ap.observe(black_box(&event), &ctx, &registry).unwrap());
                        black_box(gp.observe(black_box(&event), &ctx, &registry).unwrap());
                        time_selected += start.elapsed().as_nanos();
                        let start = Instant::now();
                        let (next, e) = black_box(&root)
                            .advance(black_box(&event), &ctx, &registry)
                            .unwrap();
                        black_box(next.singleton_row());
                        black_box(e.gamma_after);
                        time_primary += start.elapsed().as_nanos();
                    }
                }
                selected.push(time_selected as f64 / 400.0 / 1000.0);
                primary.push(time_primary as f64 / 400.0 / 1000.0);
                println!(
                    "GAMMA_CARRIER_MATCHED|{n}|{pass}|{:.5}|{:.5}",
                    selected[pass], primary[pass]
                );
            }
            selected.sort_by(f64::total_cmp);
            primary.sort_by(f64::total_cmp);
            println!(
                "GAMMA_CARRIER_MEDIAN|{n}|{:.5}|{:.5}",
                selected[5], primary[5]
            );

            // Alternating source-bound published roots: no cloning the legacy plans.
            // Both sides consume identical commits; new path explicitly expands row effects.
            let mut legacy_anti = anti_plan.clone();
            let mut legacy_gamma = gamma_plan.clone();
            let mut current = Arc::clone(&root);
            let mut legacy_ns = 0u128;
            let mut primary_ns = 0u128;
            let iterations = 600u64;
            for iteration in 0..iterations {
                let source = iteration + 1;
                let target = source + 1;
                let right_zero = Arc::new(Carrier::new_relation_occurrence(
                    ids[1],
                    Arc::new(vec![Value::I64(0)]),
                    RevisionId::new(target),
                    StableRowHandle {
                        slot: n + 1 + (iteration / 2) as usize,
                        generation: 0,
                    },
                    Arc::from([]),
                ));
                let mutation = if iteration % 2 == 0 {
                    CarrierMutation::Create { new: right_zero }
                } else {
                    let old = Arc::new(Carrier::new_relation_occurrence(
                        ids[1],
                        Arc::new(vec![Value::I64(0)]),
                        RevisionId::new(source),
                        StableRowHandle {
                            slot: n + 1 + (iteration / 2) as usize,
                            generation: 0,
                        },
                        Arc::from([]),
                    ));
                    CarrierMutation::Delete {
                        source: kernel_semantics::SourceOccurrenceHandle::new(
                            RevisionId::new(source),
                            CarrierOwner::Relation(ids[1]),
                            old.occurrence(),
                        ),
                        old,
                    }
                };
                let commit = CarrierCommitEffect::new(
                    RevisionId::new(source),
                    RevisionId::new(target),
                    vec![mutation],
                );
                let legacy_start = Instant::now();
                black_box(legacy_anti.observe(&commit, &ctx, &registry).unwrap());
                black_box(legacy_gamma.observe(&commit, &ctx, &registry).unwrap());
                legacy_ns += legacy_start.elapsed().as_nanos();
                let primary_start = Instant::now();
                let (successor, effect) = current.advance(&commit, &ctx, &registry).unwrap();
                black_box(effect.expand_anti_rows());
                black_box(successor.singleton_row());
                black_box(effect.gamma_after);
                current = successor;
                primary_ns += primary_start.elapsed().as_nanos();
            }
            assert_eq!(current.anti_count(), 1);
            assert_eq!(current.gamma_count(), (n - 1) as u128);
            println!(
                "GAMMA_CARRIER_ALTERNATING|{n}|{:.5}|{:.5}",
                legacy_ns as f64 / iterations as f64 / 1000.0,
                primary_ns as f64 / iterations as f64 / 1000.0
            );
        }
    }
}
