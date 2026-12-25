use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    future::Future,
    marker::PhantomData,
    pin::Pin,
    sync::{
        Arc, Mutex, Weak,
        atomic::{AtomicU64, Ordering},
    },
    task::{Context, Poll},
};

use crate::{Error, ErrorKind, Query, RelationResult, Result, RevisionId, Row};

static NEXT_WATCH_SUBSCRIPTION_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WatchSubscriptionId(u64);

impl WatchSubscriptionId {
    #[must_use]
    pub const fn raw(self) -> u64 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WatchReadinessSourceId(u64);

impl WatchReadinessSourceId {
    #[must_use]
    pub const fn raw(self) -> u64 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WatchWake {
    Woken { generation: u64 },
    Cancelled,
}

#[derive(Debug, Clone)]
pub struct WatchReadiness {
    source_id: WatchReadinessSourceId,
    inner: kernel_plan::RuntimeRevisionPublicationWaitHandle,
}

impl WatchReadiness {
    #[must_use]
    pub const fn source_id(&self) -> WatchReadinessSourceId {
        self.source_id
    }

    #[must_use]
    pub fn generation(&self) -> u64 {
        self.inner.generation()
    }

    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.inner.is_cancelled()
    }

    pub fn cancel(&self) {
        self.inner.cancel();
    }

    #[must_use]
    pub fn wait_after(&self, observed: u64) -> WatchWake {
        match self.inner.wait_after(observed) {
            kernel_plan::RuntimeRevisionPublicationWaitOutcome::Woken(generation) => {
                WatchWake::Woken { generation }
            }
            kernel_plan::RuntimeRevisionPublicationWaitOutcome::Cancelled => WatchWake::Cancelled,
        }
    }

    /// Removes any executor waker registered by [`Self::poll_after`].
    ///
    /// Async adapters should call this when a pending future is dropped so a
    /// quiet database cannot retain an abandoned executor task indefinitely.
    pub fn clear_waker(&self) {
        self.inner.clear_waker();
    }

    pub fn poll_after(
        &self,
        observed: u64,
        context: &mut std::task::Context<'_>,
    ) -> std::task::Poll<WatchWake> {
        match self.inner.poll_after(observed, context) {
            std::task::Poll::Ready(kernel_plan::RuntimeRevisionPublicationWaitOutcome::Woken(
                generation,
            )) => std::task::Poll::Ready(WatchWake::Woken { generation }),
            std::task::Poll::Ready(
                kernel_plan::RuntimeRevisionPublicationWaitOutcome::Cancelled,
            ) => std::task::Poll::Ready(WatchWake::Cancelled),
            std::task::Poll::Pending => std::task::Poll::Pending,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WatchDrain<T> {
    events: Vec<T>,
    status: WatchStatus,
}

impl<T> WatchDrain<T> {
    #[must_use]
    pub fn events(&self) -> &[T] {
        &self.events
    }

    #[must_use]
    pub const fn status(&self) -> WatchStatus {
        self.status
    }

    #[must_use]
    pub fn into_events(self) -> Vec<T> {
        self.events
    }

    #[must_use]
    pub fn has_more(&self) -> bool {
        matches!(
            self.status,
            WatchStatus::Lagging {
                pending_transitions: 1..,
                ..
            }
        )
    }

    fn try_map<U>(self, mut map: impl FnMut(T) -> Result<U>) -> Result<WatchDrain<U>> {
        Ok(WatchDrain {
            events: self
                .events
                .into_iter()
                .map(&mut map)
                .collect::<Result<Vec<_>>>()?,
            status: self.status,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WatchEvent {
    schema_revision: u64,
    source_revision: RevisionId,
    target_revision: RevisionId,
    inserted: Vec<Row>,
    removed: Vec<Row>,
}

impl WatchEvent {
    #[must_use]
    pub const fn schema_revision(&self) -> u64 {
        self.schema_revision
    }

    pub fn materialize_schema<T>(
        &self,
        schema_revision: u64,
        materialize: impl FnOnce(&[Row], &[Row]) -> Result<T>,
    ) -> Result<T> {
        if schema_revision != self.schema_revision {
            return Err(Error::new(
                ErrorKind::InvalidSchema,
                "watch event schema revision differs from requested materialization",
            ));
        }
        materialize(&self.inserted, &self.removed)
    }

    #[must_use]
    pub const fn source_revision(&self) -> RevisionId {
        self.source_revision
    }

    #[must_use]
    pub const fn target_revision(&self) -> RevisionId {
        self.target_revision
    }

    #[must_use]
    pub fn inserted(&self) -> &[Row] {
        &self.inserted
    }

    #[must_use]
    pub fn removed(&self) -> &[Row] {
        &self.removed
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.inserted.is_empty() && self.removed.is_empty()
    }
}

#[derive(Debug, Clone)]
pub struct WatchCancellation {
    inner: kernel_plan::RuntimeRevisionPublicationWaitHandle,
}

impl WatchCancellation {
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.inner.is_cancelled()
    }

    pub fn cancel(&self) {
        self.inner.cancel();
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WatchStatus {
    Current {
        revision: RevisionId,
    },
    Lagging {
        anchor_revision: RevisionId,
        head_revision: RevisionId,
        pending_transitions: usize,
    },
    Cancelled {
        revision: RevisionId,
    },
    RuntimeClosed {
        revision: RevisionId,
    },
    Unavailable {
        anchor_revision: RevisionId,
        head_revision: RevisionId,
    },
}

#[derive(Debug, Clone)]
#[doc(hidden)]
pub struct WatchAuthorization {
    authority: crate::security::RuntimeAuthority,
    footprint: kernel_query::RelReadFootprint,
}

impl WatchAuthorization {
    pub fn reauthorize(&self) -> Result<()> {
        self.authority.require(crate::Permission::Watch)?;
        self.authority.require_read_footprint(&self.footprint)
    }

    fn replace_footprint(&mut self, footprint: kernel_query::RelReadFootprint) -> Result<()> {
        self.authority.require(crate::Permission::Watch)?;
        self.authority.require_read_footprint(&footprint)?;
        self.footprint = footprint;
        Ok(())
    }
}

fn watch_closed(message: &str) -> Error {
    Error::new(ErrorKind::WatchClosed, message)
}

#[derive(Debug, Clone, Copy)]
struct NativeWatchStatusCount935 {
    anchor: RevisionId,
    head: RevisionId,
    pending: usize,
    #[cfg(test)]
    inspected: usize,
}

#[derive(Debug)]
enum NativeWatchDatabase1086 {
    Admin(crate::Database),
    Session(crate::SessionDatabase<kernel_revision::RowlessRevisionCandidate>),
}

impl NativeWatchDatabase1086 {
    fn snapshot(&self) -> Result<crate::ReadContext<kernel_revision::RowlessRevisionCandidate>> {
        match self {
            Self::Admin(database) => database.snapshot(),
            Self::Session(database) => database.snapshot(),
        }
    }

    fn current_revision(&self) -> Result<RevisionId> {
        Ok(self.snapshot()?.revision())
    }

    fn require_watch(&self) -> Result<()> {
        match self {
            Self::Admin(_) => Ok(()),
            Self::Session(database) => database.session().require(crate::Permission::Watch),
        }
    }
}

impl crate::Database<kernel_revision::RowlessRevisionCandidate> {
    /// Schema-neutral Watch over the sole native runtime. Incompatible or
    /// value-changing migration steps fail closed rather than silently rebuild.
    pub fn migratable_watch(&self, query: &Query) -> Result<NativeQueryWatch529> {
        NativeQueryWatch529::new1086(
            NativeWatchDatabase1086::Admin(self.clone()),
            query.clone(),
            true,
        )
    }
}

impl crate::SessionDatabase<kernel_revision::RowlessRevisionCandidate> {
    pub fn migratable_watch(&self, query: &Query) -> Result<NativeQueryWatch529> {
        NativeQueryWatch529::new_migratable(self.clone(), query.clone())
    }
}

/// Source-native observation over admitted indexed relational operators.
/// Physical/B1 is the sole data authority, and one certified causal source
/// supplies all incremental changes, including those from both join sides.
#[derive(Debug)]
pub struct NativeQueryWatch529 {
    database: NativeWatchDatabase1086,
    query: Query,
    relation: crate::RelationId,
    operations: Vec<NativeWatchOperation529>,
    branch944: NativeWatchBranch944,
    cursor_revision: RevisionId,
    schema_revision: u64,
    initial_schema_revision1086: u64,
    migration_context1086: Option<kernel_schema::SemanticContext>,
    initial: RelationResult,
    cancellation: WatchCancellation,
    generation: u64,
    subscription_id: WatchSubscriptionId,
    authorization: WatchAuthorization,
    set_equalities947: Option<Vec<kernel_semantics::CompiledEquivalence>>,
    set_supports947:
        Option<BTreeMap<NativeWatchCanonicalKey946, (SetWatchRepresentative1081, usize)>>,
    binary_state947: Option<NativeBinaryState947>,
    group_count945: Option<NativeGroupCountState945>,
    join_state948: Option<NativeJoinState948>,
    join_output949: Option<NativeJoinOutput949>,
    pending_transitions933: VecDeque<crate::SourceNativeHistoryEntry528>,
    certified_cursor934: Option<kernel_plan::NativeSourceWatchCursor934>,
    status_count_cache935: Mutex<Option<NativeWatchStatusCount935>>,
    #[cfg(test)]
    coalesced_fault_after935: Option<usize>,
}

#[derive(Debug)]
enum NativeWatchOperation529 {
    FilterEq {
        column: usize,
        value: kernel_model::Value,
        equivalence: kernel_semantics::CompiledEquivalence,
    },
    FilterEqColumns {
        left_column: usize,
        right_column: usize,
        equivalence: kernel_semantics::CompiledEquivalence,
    },
    FilterOrderConst {
        column: usize,
        value: kernel_model::Value,
        ordering: kernel_semantics::CompiledOrdering,
        comparison: kernel_query::OrderComparison,
    },
    Project {
        columns: Vec<usize>,
    },
}

#[derive(Debug)]
struct NativeJoinOutput949 {
    transforms: Vec<NativeWatchOperation529>,
    equalities: Vec<kernel_semantics::CompiledEquivalence>,
}

#[derive(Debug)]
enum NativeWatchBranch944 {
    Single,
    Union {
        right_relation: crate::RelationId,
        operations: Vec<NativeWatchOperation529>,
    },
    DifferenceSubset {
        right_filters: Vec<NativeWatchOperation529>,
    },
    DifferenceIndexed947 {
        right_relation: crate::RelationId,
        operations: Vec<NativeWatchOperation529>,
    },
    GroupAggregate945,
    Join948 {
        right_relation: crate::RelationId,
        operations: Vec<NativeWatchOperation529>,
        left_column: usize,
        right_column: usize,
        equivalence: kernel_types::SemanticId,
        law: NativeJoinLaw948,
    },
}

type NativeWatchCanonicalKey946 = Vec<kernel_semantics::CanonicalEqKey>;

#[derive(Debug, Clone)]
enum SetWatchRepresentative1081 {
    Initial(usize),
    Owned(Row),
}

impl SetWatchRepresentative1081 {
    fn row<'a>(&'a self, initial: &'a RelationResult) -> Result<&'a Row> {
        match self {
            Self::Initial(index) => initial.rows().get(*index).ok_or_else(|| {
                Error::new(
                    ErrorKind::InvariantViolation,
                    "Set Watch representative is outside immutable initial result",
                )
            }),
            Self::Owned(row) => Ok(row),
        }
    }
}

#[derive(Debug, Clone)]
struct NativePhysicalSupports946 {
    /// Durable codec is exact structural identity, not a semantic quotient:
    /// the latter may identify distinct original rows (e.g. case folding).
    rows: BTreeMap<Vec<u8>, (Row, usize)>,
}

impl NativePhysicalSupports946 {
    fn exact_key(row: &Row) -> Result<Vec<u8>> {
        let encoded = row
            .iter()
            .cloned()
            .map(Into::into)
            .collect::<Vec<kernel_model::Value>>();
        kernel_durability::encode_checkpoint_rows(&[encoded]).map_err(|error| {
            Error::new(
                ErrorKind::WatchUnavailable,
                format!("indexed physical source row cannot be encoded exactly: {error:?}"),
            )
        })
    }

    fn bootstrap(&mut self, row: Row) -> Result<()> {
        let key = Self::exact_key(&row)?;
        let entry = self.rows.entry(key).or_insert_with(|| (row.clone(), 0));
        if entry.0 != row {
            return Err(Error::new(
                ErrorKind::WatchUnavailable,
                "physical source identity key collision",
            ));
        }
        entry.1 = entry.1.checked_add(1).ok_or_else(|| {
            Error::new(
                ErrorKind::WatchUnavailable,
                "physical source multiplicity overflow",
            )
        })?;
        Ok(())
    }

    fn stage_change(
        &self,
        overlay: &mut NativeWatchOverlay946<Vec<u8>, (Row, usize)>,
        row: &Row,
        inserted: bool,
    ) -> Result<()> {
        let key = Self::exact_key(row)?;
        overlay.edit(&self.rows, key, |existing| {
            if inserted {
                let pair = existing.get_or_insert_with(|| (row.clone(), 0));
                if pair.0 != *row {
                    return Err(Error::new(
                        ErrorKind::WatchUnavailable,
                        "physical source insertion key collision",
                    ));
                }
                pair.1 = pair.1.checked_add(1).ok_or_else(|| {
                    Error::new(
                        ErrorKind::WatchUnavailable,
                        "physical source multiplicity overflow",
                    )
                })?;
            } else {
                let pair = existing.as_mut().ok_or_else(|| {
                    Error::new(
                        ErrorKind::WatchUnavailable,
                        "physical source removal has no exact support",
                    )
                })?;
                if pair.0 != *row || pair.1 == 0 {
                    return Err(Error::new(
                        ErrorKind::WatchUnavailable,
                        "physical source removal has mismatched support",
                    ));
                }
                pair.1 -= 1;
                if pair.1 == 0 {
                    *existing = None;
                }
            }
            Ok(())
        })
    }
}

#[derive(Debug, Clone)]
struct NativeBinaryClass947 {
    left_count: usize,
    right_count: usize,
    representative: Row,
}

impl NativeBinaryClass947 {
    fn visible(&self, law: NativeBinaryLaw947) -> usize {
        match law {
            NativeBinaryLaw947::BagDifference => self.left_count.saturating_sub(self.right_count),
            NativeBinaryLaw947::SetDifference => {
                usize::from(self.left_count > 0 && self.right_count == 0)
            }
            NativeBinaryLaw947::SetUnion => {
                usize::from(self.left_count > 0 || self.right_count > 0)
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NativeBinaryLaw947 {
    BagDifference,
    SetDifference,
    SetUnion,
}

#[derive(Debug, Clone)]
struct NativeBinaryState947 {
    left: NativePhysicalSupports946,
    right: NativePhysicalSupports946,
    equalities: Vec<kernel_semantics::CompiledEquivalence>,
    law: NativeBinaryLaw947,
    classes: BTreeMap<NativeWatchCanonicalKey946, NativeBinaryClass947>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NativeJoinLaw948 {
    MatchedPairs,
    UnmatchedLeft,
}

/// Exact physical supports are grouped by the certified Γ join key. The
/// index represents source occurrences rather than query-result snapshots.
type NativeJoinBucket948 = BTreeMap<Vec<u8>, (Row, usize)>;
type NativeJoinIndex948 = BTreeMap<NativeWatchCanonicalKey946, NativeJoinBucket948>;

#[derive(Debug)]
struct NativeJoinState948 {
    left: NativeJoinIndex948,
    right: NativeJoinIndex948,
    left_column: usize,
    right_column: usize,
    equivalence: kernel_semantics::CompiledEquivalence,
    result_equalities: Vec<kernel_semantics::CompiledEquivalence>,
    law: NativeJoinLaw948,
}

#[derive(Debug, Default)]
struct NativeJoinOverlay948 {
    left: NativeWatchOverlay946<NativeWatchCanonicalKey946, NativeJoinBucket948>,
    right: NativeWatchOverlay946<NativeWatchCanonicalKey946, NativeJoinBucket948>,
}

impl NativeJoinOverlay948 {
    fn commit(self, state: &mut NativeJoinState948) {
        self.left.commit(&mut state.left);
        self.right.commit(&mut state.right);
    }
}

#[derive(Debug, Clone)]
struct NativeGroupBucket946 {
    key: Row,
    count: usize,
    sum: kernel_aggregate::ExactF64Sum,
}

#[derive(Debug, Clone)]
struct NativeGroupCountState945 {
    source: NativePhysicalSupports946,
    group_columns: Vec<usize>,
    group_equalities: Vec<kernel_semantics::CompiledEquivalence>,
    result_equalities: Vec<kernel_semantics::CompiledEquivalence>,
    aggregate: NativeGroupAggregateKind945,
    groups: BTreeMap<NativeWatchCanonicalKey946, NativeGroupBucket946>,
}

#[derive(Debug, Clone, Copy)]
enum NativeGroupAggregateKind945 {
    Count,
    ExactF64Sum { value_column: usize },
}

/// Only touched canonical classes are copied during a coalesced observation.
/// Dropping the overlay on failure leaves every materialized support unchanged.
#[derive(Debug)]
struct NativeWatchOverlay946<K, T> {
    changes: BTreeMap<K, Option<T>>,
}

impl<K, T> Default for NativeWatchOverlay946<K, T> {
    fn default() -> Self {
        Self {
            changes: BTreeMap::new(),
        }
    }
}

impl<K: Ord + Clone, T: Clone> NativeWatchOverlay946<K, T> {
    fn get<'a>(&'a self, base: &'a BTreeMap<K, T>, key: &K) -> Option<&'a T> {
        match self.changes.get(key) {
            Some(value) => value.as_ref(),
            None => base.get(key),
        }
    }

    fn edit(
        &mut self,
        base: &BTreeMap<K, T>,
        key: K,
        action: impl FnOnce(&mut Option<T>) -> Result<()>,
    ) -> Result<()> {
        let slot = self
            .changes
            .entry(key.clone())
            .or_insert_with(|| base.get(&key).cloned());
        action(slot)
    }

    fn commit(self, base: &mut BTreeMap<K, T>) {
        for (key, value) in self.changes {
            if let Some(value) = value {
                base.insert(key, value);
            } else {
                base.remove(&key);
            }
        }
    }
}

#[derive(Debug, Default)]
struct NativeBinaryOverlay947 {
    left: NativeWatchOverlay946<Vec<u8>, (Row, usize)>,
    right: NativeWatchOverlay946<Vec<u8>, (Row, usize)>,
    classes: NativeWatchOverlay946<NativeWatchCanonicalKey946, NativeBinaryClass947>,
}

impl NativeBinaryOverlay947 {
    fn commit(self, base: &mut NativeBinaryState947) {
        self.left.commit(&mut base.left.rows);
        self.right.commit(&mut base.right.rows);
        self.classes.commit(&mut base.classes);
    }
}

#[derive(Debug, Default)]
struct NativeGroupOverlay946 {
    source: NativeWatchOverlay946<Vec<u8>, (Row, usize)>,
    groups: NativeWatchOverlay946<NativeWatchCanonicalKey946, NativeGroupBucket946>,
}

impl NativeGroupOverlay946 {
    fn commit(self, base: &mut NativeGroupCountState945) {
        self.source.commit(&mut base.source.rows);
        self.groups.commit(&mut base.groups);
    }
}

/// Indexed cancellation of coalesced bag deltas. `sequence` preserves the
/// original observation order when the final sparse keys are flattened.
#[derive(Debug, Default)]
struct NativePendingIndexed946 {
    inserted: BTreeMap<NativeWatchCanonicalKey946, VecDeque<(usize, Row)>>,
    removed: BTreeMap<NativeWatchCanonicalKey946, VecDeque<(usize, Row)>>,
    sequence: usize,
}

impl NativePendingIndexed946 {
    fn apply(
        &mut self,
        equalities: &[kernel_semantics::CompiledEquivalence],
        row: Row,
        inserting: bool,
    ) -> Result<()> {
        let key = NativeQueryWatch529::canonical_row_key945(equalities, &row)?;
        let (opposite, own) = if inserting {
            (&mut self.removed, &mut self.inserted)
        } else {
            (&mut self.inserted, &mut self.removed)
        };
        if let Some(rows) = opposite.get_mut(&key) {
            if rows.pop_front().is_some() {
                if rows.is_empty() {
                    opposite.remove(&key);
                }
                return Ok(());
            }
        }
        self.sequence = self.sequence.checked_add(1).ok_or_else(|| {
            Error::new(
                ErrorKind::WatchUnavailable,
                "indexed Watch event sequence overflow",
            )
        })?;
        own.entry(key).or_default().push_back((self.sequence, row));
        Ok(())
    }

    fn finish(self) -> (Vec<Row>, Vec<Row>) {
        fn rows(keyed: BTreeMap<NativeWatchCanonicalKey946, VecDeque<(usize, Row)>>) -> Vec<Row> {
            let mut ordered = keyed.into_values().flatten().collect::<Vec<_>>();
            ordered.sort_unstable_by_key(|(sequence, _)| *sequence);
            ordered.into_iter().map(|(_, row)| row).collect()
        }
        (rows(self.removed), rows(self.inserted))
    }
}

impl NativeQueryWatch529 {
    pub fn new(
        database: crate::SessionDatabase<kernel_revision::RowlessRevisionCandidate>,
        query: Query,
    ) -> Result<Self> {
        Self::new1086(NativeWatchDatabase1086::Session(database), query, false)
    }

    pub fn new_migratable(
        database: crate::SessionDatabase<kernel_revision::RowlessRevisionCandidate>,
        query: Query,
    ) -> Result<Self> {
        Self::new1086(NativeWatchDatabase1086::Session(database), query, true)
    }

    fn new1086(database: NativeWatchDatabase1086, query: Query, migratable: bool) -> Result<Self> {
        database.require_watch()?;
        let context = database.snapshot()?;
        let prepared = context.prepare(&query)?;
        let authorization = WatchAuthorization {
            authority: context.authority.clone(),
            footprint: prepared.inner.read_footprint().map_err(|error| {
                Error::new(
                    ErrorKind::WatchUnavailable,
                    format!("native watch read footprint unavailable: {error:?}"),
                )
            })?,
        };
        authorization.reauthorize()?;
        let distinct_operator947 = matches!(&query.inner, kernel_query::RelExpr::Distinct { .. });
        let semantic_context = context.native_watch_semantics529()?;
        let registry = context.native_watch_registry529();
        let mut post_join_operations949 = Vec::new();
        let root_expression = match Self::compile_chain949(
            &query.inner,
            semantic_context,
            registry,
            &mut post_join_operations949,
            true,
        ) {
            Ok(
                base @ (kernel_query::RelExpr::JoinEq { .. }
                | kernel_query::RelExpr::AntiJoin { .. }),
            ) => base,
            _ => {
                post_join_operations949.clear();
                &query.inner
            }
        };
        let mut operations = Vec::new();
        let (relation, branch944) = match root_expression {
            kernel_query::RelExpr::JoinEq {
                left,
                right,
                left_column,
                right_column,
                equivalence,
            } => {
                let left_relation =
                    Self::compile(left, semantic_context, registry, &mut operations)?;
                let mut right_ops = Vec::new();
                let right_relation =
                    Self::compile(right, semantic_context, registry, &mut right_ops)?;
                (
                    left_relation,
                    NativeWatchBranch944::Join948 {
                        right_relation,
                        operations: right_ops,
                        left_column: *left_column,
                        right_column: *right_column,
                        equivalence: *equivalence,
                        law: NativeJoinLaw948::MatchedPairs,
                    },
                )
            }
            kernel_query::RelExpr::AntiJoin {
                left,
                right,
                left_column,
                right_column,
                equivalence,
            } => {
                let left_relation =
                    Self::compile(left, semantic_context, registry, &mut operations)?;
                let mut right_ops = Vec::new();
                let right_relation =
                    Self::compile(right, semantic_context, registry, &mut right_ops)?;
                (
                    left_relation,
                    NativeWatchBranch944::Join948 {
                        right_relation,
                        operations: right_ops,
                        left_column: *left_column,
                        right_column: *right_column,
                        equivalence: *equivalence,
                        law: NativeJoinLaw948::UnmatchedLeft,
                    },
                )
            }
            kernel_query::RelExpr::Union { left, right } => {
                let left_relation =
                    Self::compile(left, semantic_context, registry, &mut operations)?;
                let mut right_ops = Vec::new();
                let right_relation =
                    Self::compile(right, semantic_context, registry, &mut right_ops)?;
                (
                    left_relation,
                    NativeWatchBranch944::Union {
                        right_relation,
                        operations: right_ops,
                    },
                )
            }
            kernel_query::RelExpr::Difference { left, right } => {
                let left_relation =
                    Self::compile(left, semantic_context, registry, &mut operations)?;
                let mut right_ops = Vec::new();
                let right_relation =
                    Self::compile(right, semantic_context, registry, &mut right_ops)?;
                let certified_subset = matches!(left.as_ref(), kernel_query::RelExpr::Scan(_))
                    && left_relation == right_relation
                    && matches!(
                        semantic_context
                            .schema
                            .relation(left_relation.into())
                            .map(|r| &r.semantics),
                        Some(kernel_schema::RelationSemantics::Bag { .. })
                    )
                    && right_ops
                        .iter()
                        .all(|op| !matches!(op, NativeWatchOperation529::Project { .. }));
                if certified_subset {
                    (
                        left_relation,
                        NativeWatchBranch944::DifferenceSubset {
                            right_filters: right_ops,
                        },
                    )
                } else {
                    (
                        left_relation,
                        NativeWatchBranch944::DifferenceIndexed947 {
                            right_relation,
                            operations: right_ops,
                        },
                    )
                }
            }
            kernel_query::RelExpr::Group {
                input,
                group_columns,
                group_equivalences,
                ..
            } => {
                if group_columns.len() != group_equivalences.len() {
                    return Err(Error::new(
                        ErrorKind::WatchUnavailable,
                        "native grouped Watch requires complete group equivalences",
                    ));
                }
                let relation = Self::compile(input, semantic_context, registry, &mut operations)?;
                (relation, NativeWatchBranch944::GroupAggregate945)
            }
            kernel_query::RelExpr::Distinct { input, .. } if distinct_operator947 => (
                Self::compile(input, semantic_context, registry, &mut operations)?,
                NativeWatchBranch944::Single,
            ),
            other => (
                Self::compile(other, semantic_context, registry, &mut operations)?,
                NativeWatchBranch944::Single,
            ),
        };
        let source_definition = context
            .native_watch_semantics529()?
            .schema
            .relation(relation.into())
            .ok_or_else(|| {
                Error::new(
                    ErrorKind::WatchUnavailable,
                    "source-native watch relation is not in the pinned schema",
                )
            })?;
        if let NativeWatchBranch944::Union { right_relation, .. }
        | NativeWatchBranch944::DifferenceIndexed947 { right_relation, .. }
        | NativeWatchBranch944::Join948 { right_relation, .. } = &branch944
        {
            let right_schema = semantic_context.schema.relation((*right_relation).into()).ok_or_else(|| {
                Error::new(ErrorKind::WatchUnavailable,
                    "native union watch right source relation is missing from the pinned schema")
            })?;
            let both_bag = matches!(
                source_definition.semantics,
                kernel_schema::RelationSemantics::Bag { .. }
            ) && matches!(
                right_schema.semantics,
                kernel_schema::RelationSemantics::Bag { .. }
            );
            let both_set = matches!(
                source_definition.semantics,
                kernel_schema::RelationSemantics::Set { .. }
            ) && matches!(
                right_schema.semantics,
                kernel_schema::RelationSemantics::Set { .. }
            );
            if !matches!(branch944, NativeWatchBranch944::Join948 { .. }) && !both_bag && !both_set
            {
                return Err(Error::new(
                    ErrorKind::WatchUnavailable,
                    "native binary set/difference watch requires matching bag or set sources",
                ));
            }
        }
        if let NativeWatchBranch944::Join948 {
            right_relation,
            operations: right_ops,
            ..
        } = &branch944
        {
            let right = semantic_context
                .schema
                .relation((*right_relation).into())
                .ok_or_else(|| {
                    Error::new(
                        ErrorKind::WatchUnavailable,
                        "missing native join right relation",
                    )
                })?;
            // Filters preserve the uniqueness of a Set source Γ-class. Projection
            // can merge different classes, so it needs a separate canonical
            // support index and remains unsupported for Set-side joins.
            if (matches!(
                source_definition.semantics,
                kernel_schema::RelationSemantics::Set { .. }
            ) && operations
                .iter()
                .any(|op| matches!(op, NativeWatchOperation529::Project { .. })))
                || (matches!(
                    right.semantics,
                    kernel_schema::RelationSemantics::Set { .. }
                ) && right_ops
                    .iter()
                    .any(|op| matches!(op, NativeWatchOperation529::Project { .. })))
            {
                return Err(Error::new(
                    ErrorKind::WatchUnavailable,
                    "native Set-side join requires an injective source transform",
                ));
            }
        }
        let initial = context.execute_prepared(&prepared)?;
        let indexed_set_source947 = matches!(branch944, NativeWatchBranch944::Single)
            && (distinct_operator947
                || matches!(
                    source_definition.semantics,
                    kernel_schema::RelationSemantics::Set { .. }
                ));
        let set_equalities947 =
            match &initial {
                RelationResult::Bag(_)
                    if matches!(branch944, NativeWatchBranch944::Join948 { .. })
                        || matches!(
                            source_definition.semantics,
                            kernel_schema::RelationSemantics::Bag { .. }
                        ) =>
                {
                    None
                }
                RelationResult::Set { .. }
                    if matches!(
                        branch944,
                        NativeWatchBranch944::GroupAggregate945
                            | NativeWatchBranch944::DifferenceIndexed947 { .. }
                            | NativeWatchBranch944::Union { .. }
                            | NativeWatchBranch944::Join948 { .. }
                    ) =>
                {
                    None
                }
                RelationResult::Set {
                    column_equivalences,
                    ..
                } if indexed_set_source947 => {
                    let bound =
                        column_equivalences
                            .iter()
                            .map(|id| {
                                context.native_watch_registry529().compile_equivalence(
                        context.native_watch_semantics529()?, (*id).into(),
                    ).map_err(|error| Error::new(ErrorKind::WatchUnavailable,
                        format!("native set watch equivalence unavailable: {error:?}")))
                            })
                            .collect::<Result<Vec<_>>>()?;
                    Some(bound)
                }
                _ => {
                    return Err(Error::new(
                        ErrorKind::WatchUnavailable,
                        "native exact-delta watch supports bags and untransformed set scans only",
                    ));
                }
            };
        let binary_state947 = match &branch944 {
            NativeWatchBranch944::DifferenceIndexed947 {
                right_relation,
                operations: right_operations,
            }
            | NativeWatchBranch944::Union {
                right_relation,
                operations: right_operations,
            } if !matches!(&branch944, NativeWatchBranch944::Union { .. })
                || matches!(&initial, RelationResult::Set { .. }) =>
            {
                let result_semantics = query
                    .inner
                    .typecheck(semantic_context, registry)
                    .map_err(|error| {
                        Error::new(
                            ErrorKind::WatchUnavailable,
                            format!("native binary operator typecheck failed: {error:?}"),
                        )
                    })?
                    .semantics;
                let (column_equivalences, law) = match (&branch944, &result_semantics) {
                    (
                        NativeWatchBranch944::DifferenceIndexed947 { .. },
                        kernel_schema::RelationSemantics::Bag {
                            column_equivalences,
                        },
                    ) => (column_equivalences, NativeBinaryLaw947::BagDifference),
                    (
                        NativeWatchBranch944::DifferenceIndexed947 { .. },
                        kernel_schema::RelationSemantics::Set {
                            column_equivalences,
                        },
                    ) => (column_equivalences, NativeBinaryLaw947::SetDifference),
                    (
                        NativeWatchBranch944::Union { .. },
                        kernel_schema::RelationSemantics::Set {
                            column_equivalences,
                        },
                    ) => (column_equivalences, NativeBinaryLaw947::SetUnion),
                    _ => {
                        return Err(Error::new(
                            ErrorKind::WatchUnavailable,
                            "binary watch has unsupported source/result semantics",
                        ));
                    }
                };
                let equalities = column_equivalences
                    .iter()
                    .map(|id| {
                        registry
                            .compile_equivalence(semantic_context, *id)
                            .map_err(|error| {
                                Error::new(
                                    ErrorKind::WatchUnavailable,
                                    format!("binary watch output equality unavailable: {error:?}"),
                                )
                            })
                    })
                    .collect::<Result<Vec<_>>>()?;
                let mut state = NativeBinaryState947 {
                    left: Self::source_physical946(semantic_context, registry, relation)?,
                    right: Self::source_physical946(semantic_context, registry, *right_relation)?,
                    equalities,
                    law,
                    classes: BTreeMap::new(),
                };
                context.native_watch_visit_relation_rows937(relation, &mut |row| {
                    Self::bootstrap_binary947(&mut state, &operations, row.to_vec(), true)
                })?;
                context.native_watch_visit_relation_rows937(*right_relation, &mut |row| {
                    Self::bootstrap_binary947(&mut state, right_operations, row.to_vec(), false)
                })?;
                let expected = Self::binary_visible947(&state, &operations, right_operations)?;
                if !Self::bag_rows_equivalent945(&state.equalities, &expected, initial.rows())? {
                    return Err(Error::new(
                        ErrorKind::WatchUnavailable,
                        "native binary operator initial indexed supports disagree with source query",
                    ));
                }
                Some(state)
            }
            _ => None,
        };
        let join_state948 = if let NativeWatchBranch944::Join948 {
            right_relation,
            operations: right_operations,
            left_column,
            right_column,
            equivalence,
            law,
        } = &branch944
        {
            let result_type = root_expression
                .typecheck(semantic_context, registry)
                .map_err(|error| {
                    Error::new(
                        ErrorKind::WatchUnavailable,
                        format!("native join output typecheck failed: {error:?}"),
                    )
                })?;
            let column_equivalences = match result_type.semantics {
                kernel_schema::RelationSemantics::Bag {
                    column_equivalences,
                }
                | kernel_schema::RelationSemantics::Set {
                    column_equivalences,
                } => column_equivalences,
            };
            let equalities = column_equivalences
                .iter()
                .map(|id| {
                    registry
                        .compile_equivalence(semantic_context, *id)
                        .map_err(|error| {
                            Error::new(
                                ErrorKind::WatchUnavailable,
                                format!("native join output equivalence unavailable: {error:?}"),
                            )
                        })
                })
                .collect::<Result<Vec<_>>>()?;
            let mut state = NativeJoinState948 {
                left: BTreeMap::new(),
                right: BTreeMap::new(),
                left_column: *left_column,
                right_column: *right_column,
                equivalence: registry
                    .compile_equivalence(semantic_context, *equivalence)
                    .map_err(|error| {
                        Error::new(
                            ErrorKind::WatchUnavailable,
                            format!("native join equality unavailable: {error:?}"),
                        )
                    })?,
                result_equalities: equalities,
                law: *law,
            };
            context.native_watch_visit_relation_rows937(relation, &mut |row| {
                if let Some(projected) = Self::project_row(row.to_vec(), &operations)? {
                    Self::bootstrap_join948(&mut state, projected, true)?;
                }
                Ok(())
            })?;
            context.native_watch_visit_relation_rows937(*right_relation, &mut |row| {
                if let Some(projected) = Self::project_row(row.to_vec(), right_operations)? {
                    Self::bootstrap_join948(&mut state, projected, false)?;
                }
                Ok(())
            })?;
            let expected = Self::join_visible948(&state)?;
            let expected = expected
                .into_iter()
                .map(|row| Self::project_row(row, &post_join_operations949))
                .collect::<Result<Vec<_>>>()?
                .into_iter()
                .flatten()
                .collect::<Vec<_>>();
            let output_type =
                query
                    .inner
                    .typecheck(semantic_context, registry)
                    .map_err(|error| {
                        Error::new(
                            ErrorKind::WatchUnavailable,
                            format!("native transformed join output typecheck failed: {error:?}"),
                        )
                    })?;
            let output_columns = match output_type.semantics {
                kernel_schema::RelationSemantics::Bag {
                    column_equivalences,
                } => column_equivalences,
                kernel_schema::RelationSemantics::Set {
                    column_equivalences,
                } => {
                    if post_join_operations949
                        .iter()
                        .any(|op| matches!(op, NativeWatchOperation529::Project { .. }))
                    {
                        return Err(Error::new(
                            ErrorKind::WatchUnavailable,
                            "outer Set join projection requires a canonical result support index",
                        ));
                    }
                    column_equivalences
                }
            };
            let output_equalities = output_columns
                .iter()
                .map(|id| {
                    registry
                        .compile_equivalence(semantic_context, *id)
                        .map_err(|error| {
                            Error::new(
                                ErrorKind::WatchUnavailable,
                                format!("transformed join output equality unavailable: {error:?}"),
                            )
                        })
                })
                .collect::<Result<Vec<_>>>()?;
            if !Self::bag_rows_equivalent945(&output_equalities, &expected, initial.rows())? {
                return Err(Error::new(
                    ErrorKind::WatchUnavailable,
                    "native join initial indexed supports disagree with source query",
                ));
            }
            Some(state)
        } else {
            None
        };
        let join_output949 =
            if join_state948.is_some() && !post_join_operations949.is_empty() {
                let output_type =
                    query
                        .inner
                        .typecheck(semantic_context, registry)
                        .map_err(|error| {
                            Error::new(
                                ErrorKind::WatchUnavailable,
                                format!("transformed join output schema unavailable: {error:?}"),
                            )
                        })?;
                let column_equivalences = match output_type.semantics {
                    kernel_schema::RelationSemantics::Bag {
                        column_equivalences,
                    }
                    | kernel_schema::RelationSemantics::Set {
                        column_equivalences,
                    } => column_equivalences,
                };
                let equalities =
                    column_equivalences
                        .iter()
                        .map(|id| {
                            registry
                .compile_equivalence(semantic_context, *id)
                .map_err(|error| Error::new(ErrorKind::WatchUnavailable,
                    format!("transformed join output equality unavailable: {error:?}")))
                        })
                        .collect::<Result<Vec<_>>>()?;
                Some(NativeJoinOutput949 {
                    transforms: post_join_operations949,
                    equalities,
                })
            } else {
                None
            };
        let group_count945 = if matches!(branch944, NativeWatchBranch944::GroupAggregate945) {
            let kernel_query::RelExpr::Group {
                group_columns,
                group_equivalences,
                aggregate,
                ..
            } = &query.inner
            else {
                unreachable!();
            };
            let group_equalities = group_equivalences
                .iter()
                .map(|id| {
                    registry
                        .compile_equivalence(semantic_context, *id)
                        .map_err(|error| {
                            Error::new(
                                ErrorKind::WatchUnavailable,
                                format!("group watch equivalence unavailable: {error:?}"),
                            )
                        })
                })
                .collect::<Result<Vec<_>>>()?;
            let RelationResult::Set {
                column_equivalences,
                ..
            } = &initial
            else {
                unreachable!()
            };
            let result_equalities = column_equivalences
                .iter()
                .map(|id| {
                    registry
                        .compile_equivalence(semantic_context, (*id).into())
                        .map_err(|error| {
                            Error::new(
                                ErrorKind::WatchUnavailable,
                                format!("group result equivalence unavailable: {error:?}"),
                            )
                        })
                })
                .collect::<Result<Vec<_>>>()?;
            let mut state = NativeGroupCountState945 {
                source: Self::source_physical946(semantic_context, registry, relation)?,
                group_columns: group_columns.clone(),
                group_equalities,
                result_equalities,
                aggregate: match aggregate {
                    kernel_query::AggregateSpec::Count { .. } => NativeGroupAggregateKind945::Count,
                    kernel_query::AggregateSpec::ExactF64Sum { value_column, .. } => {
                        NativeGroupAggregateKind945::ExactF64Sum {
                            value_column: *value_column,
                        }
                    }
                },
                groups: BTreeMap::new(),
            };
            context.native_watch_visit_relation_rows937(relation, &mut |row| {
                Self::bootstrap_group946(&mut state, &operations, row.to_vec())
            })?;
            let expected = Self::group_visible945(&state, &operations)?;
            if !Self::bag_rows_equivalent945(&state.result_equalities, &expected, initial.rows())? {
                return Err(Error::new(
                    ErrorKind::WatchUnavailable,
                    "native group initial indexed supports disagree with source query",
                ));
            }
            Some(state)
        } else {
            None
        };
        let set_supports947 = if indexed_set_source947 {
            let equivalences = set_equalities947.as_ref().ok_or_else(|| {
                Error::new(
                    ErrorKind::InvariantViolation,
                    "distinct watch lacks certified column semantics",
                )
            })?;
            // An untransformed Scan uses eval_scan: one returned row per
            // source physical occurrence, in FIFO order. The same pinned epoch
            // cannot acquire extra supports between the query and bootstrap.
            // Reject duplicate canonical classes exactly as before; projected
            // and Distinct outputs must still audit original source support.
            let direct_scan1080 = matches!(&query.inner, kernel_query::RelExpr::Scan(id) if *id == relation.into())
                && operations.is_empty();
            let mut supports = BTreeMap::new();
            for (ordinal, row) in initial.rows().iter().enumerate() {
                let key = Self::canonical_row_key945(equivalences, row)?;
                if supports
                    .insert(
                        key,
                        (
                            SetWatchRepresentative1081::Initial(ordinal),
                            usize::from(direct_scan1080),
                        ),
                    )
                    .is_some()
                {
                    return Err(Error::new(
                        ErrorKind::WatchUnavailable,
                        "distinct initial result has duplicate canonical representatives",
                    ));
                }
            }
            if !direct_scan1080 {
                context.native_watch_visit_relation_rows937(relation, &mut |row| {
                    let Some(projected) = Self::project_row(row.to_vec(), &operations)? else {
                        return Ok(());
                    };
                    let key = Self::canonical_row_key945(equivalences, &projected)?;
                    let support = supports.get_mut(&key).ok_or_else(|| {
                        Error::new(
                            ErrorKind::WatchUnavailable,
                            "indexed Set initial source class absent from query result",
                        )
                    })?;
                    support.1 = support.1.checked_add(1).ok_or_else(|| {
                        Error::new(
                            ErrorKind::WatchUnavailable,
                            "indexed Set initial multiplicity overflow",
                        )
                    })?;
                    Ok(())
                })?;
            }
            if supports.values().any(|(_, count)| *count == 0) {
                return Err(Error::new(
                    ErrorKind::WatchUnavailable,
                    "distinct initial result includes an absent physical class",
                ));
            }
            Some(supports)
        } else {
            None
        };
        let right_relation = match &branch944 {
            NativeWatchBranch944::Union { right_relation, .. }
            | NativeWatchBranch944::DifferenceIndexed947 { right_relation, .. }
            | NativeWatchBranch944::Join948 { right_relation, .. } => Some(*right_relation),
            _ => None,
        };
        let handle = context.native_watch_wait529(std::iter::once(relation).chain(right_relation));
        let generation = handle.generation();
        Ok(Self {
            database,
            query,
            authorization,
            relation,
            operations,
            branch944,
            cursor_revision: context.revision(),
            schema_revision: context.schema_revision(),
            initial_schema_revision1086: context.schema_revision(),
            migration_context1086: migratable.then(|| semantic_context.clone()),
            initial,
            set_equalities947,
            set_supports947,
            binary_state947,
            group_count945,
            join_state948,
            join_output949,
            pending_transitions933: VecDeque::new(),
            certified_cursor934: None,
            status_count_cache935: Mutex::new(None),
            #[cfg(test)]
            coalesced_fault_after935: None,
            cancellation: WatchCancellation { inner: handle },
            generation,
            subscription_id: WatchSubscriptionId(
                NEXT_WATCH_SUBSCRIPTION_ID.fetch_add(1, Ordering::Relaxed),
            ),
        })
    }

    fn compile(
        expression: &kernel_query::RelExpr,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        operations: &mut Vec<NativeWatchOperation529>,
    ) -> Result<crate::RelationId> {
        match Self::compile_chain949(expression, context, registry, operations, false)? {
            kernel_query::RelExpr::Scan(relation) => Ok(crate::RelationId::new(relation.raw())),
            _ => Err(Error::new(
                ErrorKind::WatchUnavailable,
                "native source branch must terminate at a source scan",
            )),
        }
    }

    fn compile_chain949<'a>(
        expression: &'a kernel_query::RelExpr,
        context: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        operations: &mut Vec<NativeWatchOperation529>,
        allow_join: bool,
    ) -> Result<&'a kernel_query::RelExpr> {
        match expression {
            kernel_query::RelExpr::Scan(_) => Ok(expression),
            kernel_query::RelExpr::JoinEq { .. } | kernel_query::RelExpr::AntiJoin { .. }
                if allow_join =>
            {
                Ok(expression)
            }
            kernel_query::RelExpr::FilterEqConst {
                input,
                column,
                value,
                equivalence,
            } => {
                let relation =
                    Self::compile_chain949(input, context, registry, operations, allow_join)?;
                let bound = registry
                    .compile_equivalence(context, *equivalence)
                    .map_err(|err| {
                        Error::new(
                            ErrorKind::WatchUnavailable,
                            format!("native watch equivalence cannot be compiled: {err:?}"),
                        )
                    })?;
                operations.push(NativeWatchOperation529::FilterEq {
                    column: *column,
                    value: value.clone(),
                    equivalence: bound,
                });
                Ok(relation)
            }
            kernel_query::RelExpr::FilterEqColumns {
                input,
                left_column,
                right_column,
                equivalence,
            } => {
                let relation =
                    Self::compile_chain949(input, context, registry, operations, allow_join)?;
                let bound = registry
                    .compile_equivalence(context, *equivalence)
                    .map_err(|err| {
                        Error::new(
                            ErrorKind::WatchUnavailable,
                            format!("native column-watch equivalence cannot be compiled: {err:?}"),
                        )
                    })?;
                operations.push(NativeWatchOperation529::FilterEqColumns {
                    left_column: *left_column,
                    right_column: *right_column,
                    equivalence: bound,
                });
                Ok(relation)
            }
            kernel_query::RelExpr::FilterOrderConst {
                input,
                column,
                value,
                ordering,
                comparison,
            } => {
                let relation =
                    Self::compile_chain949(input, context, registry, operations, allow_join)?;
                let bound = registry
                    .compile_ordering(context, *ordering)
                    .map_err(|err| {
                        Error::new(
                            ErrorKind::WatchUnavailable,
                            format!("native watch ordering cannot be compiled: {err:?}"),
                        )
                    })?;
                operations.push(NativeWatchOperation529::FilterOrderConst {
                    column: *column,
                    value: value.clone(),
                    ordering: bound,
                    comparison: *comparison,
                });
                Ok(relation)
            }
            kernel_query::RelExpr::Project { input, columns } => {
                let relation =
                    Self::compile_chain949(input, context, registry, operations, allow_join)?;
                operations.push(NativeWatchOperation529::Project {
                    columns: columns.clone(),
                });
                Ok(relation)
            }
            _ => Err(Error::new(
                ErrorKind::WatchUnavailable,
                "native incremental watch supports scan/filter/project only; no full-owner fallback",
            )),
        }
    }

    fn project_row(mut row: Row, operations: &[NativeWatchOperation529]) -> Result<Option<Row>> {
        for operation in operations {
            match operation {
                NativeWatchOperation529::FilterEq {
                    column,
                    value,
                    equivalence,
                } => {
                    let item = row.get(*column).ok_or_else(|| {
                        Error::new(
                            ErrorKind::WatchUnavailable,
                            "source-certified watch row has an invalid filter column",
                        )
                    })?;
                    let matches = equivalence
                        .equivalent(&item.clone().into(), value)
                        .map_err(|err| {
                            Error::new(
                                ErrorKind::WatchUnavailable,
                                format!("source-native watch equivalence failed: {err:?}"),
                            )
                        })?;
                    if !matches {
                        return Ok(None);
                    }
                }
                NativeWatchOperation529::FilterEqColumns {
                    left_column,
                    right_column,
                    equivalence,
                } => {
                    let left = row.get(*left_column).ok_or_else(|| {
                        Error::new(
                            ErrorKind::WatchUnavailable,
                            "source-certified watch row has an invalid left filter column",
                        )
                    })?;
                    let right = row.get(*right_column).ok_or_else(|| {
                        Error::new(
                            ErrorKind::WatchUnavailable,
                            "source-certified watch row has an invalid right filter column",
                        )
                    })?;
                    let matches = equivalence
                        .equivalent(&left.clone().into(), &right.clone().into())
                        .map_err(|err| {
                            Error::new(
                                ErrorKind::WatchUnavailable,
                                format!("source-native column-watch equivalence failed: {err:?}"),
                            )
                        })?;
                    if !matches {
                        return Ok(None);
                    }
                }
                NativeWatchOperation529::FilterOrderConst {
                    column,
                    value,
                    ordering,
                    comparison,
                } => {
                    let item = row.get(*column).ok_or_else(|| {
                        Error::new(
                            ErrorKind::WatchUnavailable,
                            "source-certified watch row has an invalid order-filter column",
                        )
                    })?;
                    let order = ordering
                        .compare(&item.clone().into(), value)
                        .map_err(|err| {
                            Error::new(
                                ErrorKind::WatchUnavailable,
                                format!("source-native watch ordering comparison failed: {err:?}"),
                            )
                        })?;
                    let matches = match comparison {
                        kernel_query::OrderComparison::Less => order.is_lt(),
                        kernel_query::OrderComparison::LessOrEqual => order.is_le(),
                        kernel_query::OrderComparison::Greater => order.is_gt(),
                        kernel_query::OrderComparison::GreaterOrEqual => order.is_ge(),
                    };
                    if !matches {
                        return Ok(None);
                    }
                }
                NativeWatchOperation529::Project { columns } => {
                    row = columns
                        .iter()
                        .map(|column| {
                            row.get(*column).cloned().ok_or_else(|| {
                                Error::new(
                                    ErrorKind::WatchUnavailable,
                                    "source-certified watch row has an invalid project column",
                                )
                            })
                        })
                        .collect::<Result<Vec<_>>>()?;
                }
            }
        }
        Ok(Some(row))
    }

    fn project_rows944(&self, source_relation: crate::RelationId, row: Row) -> Result<Vec<Row>> {
        let mut rows = Vec::with_capacity(2);
        if source_relation == self.relation {
            let include = match &self.branch944 {
                NativeWatchBranch944::DifferenceSubset { right_filters } => {
                    Self::project_row(row.clone(), right_filters)?.is_none()
                }
                _ => true,
            };
            if include {
                if let Some(projected) = Self::project_row(row.clone(), &self.operations)? {
                    rows.push(projected);
                }
            }
        }
        if let NativeWatchBranch944::Union {
            right_relation,
            operations,
        } = &self.branch944
        {
            if source_relation == *right_relation {
                if let Some(projected) = Self::project_row(row, operations)? {
                    rows.push(projected);
                }
            }
        }
        Ok(rows)
    }

    fn canonical_row_key945(
        equivalences: &[kernel_semantics::CompiledEquivalence],
        row: &Row,
    ) -> Result<Vec<kernel_semantics::CanonicalEqKey>> {
        if row.len() != equivalences.len() {
            return Err(Error::new(
                ErrorKind::WatchUnavailable,
                "native watched row width differs from its certified equivalences",
            ));
        }
        equivalences
            .iter()
            .zip(row)
            .map(|(equivalence, value)| {
                equivalence
                    .canonical_key(&value.clone().into())
                    .map_err(|error| {
                        Error::new(
                            ErrorKind::WatchUnavailable,
                            format!("native watch canonical key failed: {error:?}"),
                        )
                    })
            })
            .collect()
    }

    fn source_physical946(
        semantics: &kernel_schema::SemanticContext,
        registry: &kernel_semantics::SemanticRegistry,
        relation: crate::RelationId,
    ) -> Result<NativePhysicalSupports946> {
        let definition = semantics.schema.relation(relation.into()).ok_or_else(|| {
            Error::new(
                ErrorKind::WatchUnavailable,
                "missing indexed Watch source relation",
            )
        })?;
        let column_equivalences = match &definition.semantics {
            kernel_schema::RelationSemantics::Bag {
                column_equivalences,
            }
            | kernel_schema::RelationSemantics::Set {
                column_equivalences,
            } => column_equivalences,
        };
        let _ = (registry, column_equivalences);
        Ok(NativePhysicalSupports946 {
            rows: BTreeMap::new(),
        })
    }

    fn bootstrap_binary947(
        state: &mut NativeBinaryState947,
        operations: &[NativeWatchOperation529],
        row: Row,
        left: bool,
    ) -> Result<()> {
        if left {
            state.left.bootstrap(row.clone())?;
        } else {
            state.right.bootstrap(row.clone())?;
        }
        let Some(projected) = Self::project_row(row, operations)? else {
            return Ok(());
        };
        let key = Self::canonical_row_key945(&state.equalities, &projected)?;
        let class = state
            .classes
            .entry(key)
            .or_insert_with(|| NativeBinaryClass947 {
                left_count: 0,
                right_count: 0,
                representative: projected.clone(),
            });
        if left {
            if class.left_count == 0 {
                class.representative = projected;
            }
            class.left_count = class.left_count.checked_add(1).ok_or_else(|| {
                Error::new(ErrorKind::WatchUnavailable, "indexed left count overflow")
            })?;
        } else {
            class.right_count = class.right_count.checked_add(1).ok_or_else(|| {
                Error::new(ErrorKind::WatchUnavailable, "indexed right count overflow")
            })?;
        }
        Ok(())
    }

    fn group_key946(
        state: &NativeGroupCountState945,
        row: &Row,
    ) -> Result<(NativeWatchCanonicalKey946, Row)> {
        let key = state
            .group_columns
            .iter()
            .map(|index| {
                row.get(*index).cloned().ok_or_else(|| {
                    Error::new(
                        ErrorKind::WatchUnavailable,
                        "indexed Watch group column is missing",
                    )
                })
            })
            .collect::<Result<Row>>()?;
        Ok((
            Self::canonical_row_key945(&state.group_equalities, &key)?,
            key,
        ))
    }

    fn group_value946(aggregate: NativeGroupAggregateKind945, row: &Row) -> Result<Option<f64>> {
        match aggregate {
            NativeGroupAggregateKind945::Count => Ok(None),
            NativeGroupAggregateKind945::ExactF64Sum { value_column } => {
                let Some(crate::Value::F64Bits(bits)) = row.get(value_column) else {
                    return Err(Error::new(
                        ErrorKind::WatchUnavailable,
                        "indexed exact group expects an f64 input",
                    ));
                };
                Ok(Some(f64::from_bits(*bits)))
            }
        }
    }

    fn group_row946(
        state: &NativeGroupCountState945,
        bucket: Option<&NativeGroupBucket946>,
    ) -> Result<Option<Row>> {
        let empty_global = state.group_columns.is_empty();
        let Some(bucket) = bucket else {
            if !empty_global {
                return Ok(None);
            }
            return Ok(Some(vec![match state.aggregate {
                NativeGroupAggregateKind945::Count => crate::Value::I64(0),
                NativeGroupAggregateKind945::ExactF64Sum { .. } => {
                    crate::Value::F64Bits(0f64.to_bits())
                }
            }]));
        };
        let mut result = bucket.key.clone();
        result.push(match state.aggregate {
            NativeGroupAggregateKind945::Count => {
                crate::Value::I64(i64::try_from(bucket.count).map_err(|_| {
                    Error::new(
                        ErrorKind::WatchUnavailable,
                        "indexed group count exceeds i64",
                    )
                })?)
            }
            NativeGroupAggregateKind945::ExactF64Sum { .. } => {
                crate::Value::F64Bits(bucket.sum.finish().to_bits())
            }
        });
        Ok(Some(result))
    }

    fn bootstrap_group946(
        state: &mut NativeGroupCountState945,
        operations: &[NativeWatchOperation529],
        row: Row,
    ) -> Result<()> {
        state.source.bootstrap(row.clone())?;
        let Some(projected) = Self::project_row(row, operations)? else {
            return Ok(());
        };
        let (canonical, group_key) = Self::group_key946(state, &projected)?;
        let value = Self::group_value946(state.aggregate, &projected)?;
        let bucket = state
            .groups
            .entry(canonical)
            .or_insert_with(|| NativeGroupBucket946 {
                key: group_key,
                count: 0,
                sum: kernel_aggregate::ExactF64Sum::default(),
            });
        bucket.count = bucket.count.checked_add(1).ok_or_else(|| {
            Error::new(
                ErrorKind::WatchUnavailable,
                "indexed group bootstrap count overflow",
            )
        })?;
        if let Some(value) = value {
            bucket.sum.add(value).map_err(|error| {
                Error::new(
                    ErrorKind::WatchUnavailable,
                    format!("indexed group bootstrap sum failed: {error:?}"),
                )
            })?;
        }
        Ok(())
    }

    fn group_visible945(
        state: &NativeGroupCountState945,
        _operations: &[NativeWatchOperation529],
    ) -> Result<Vec<Row>> {
        let mut rows = state
            .groups
            .values()
            .map(|bucket| {
                Self::group_row946(state, Some(bucket)).map(|row| row.expect("present group"))
            })
            .collect::<Result<Vec<_>>>()?;
        if rows.is_empty() {
            if let Some(global) = Self::group_row946(state, None)? {
                rows.push(global);
            }
        }
        Ok(rows)
    }

    fn binary_visible947(
        state: &NativeBinaryState947,
        _left_ops: &[NativeWatchOperation529],
        _right_ops: &[NativeWatchOperation529],
    ) -> Result<Vec<Row>> {
        Ok(state
            .classes
            .values()
            .flat_map(|class| {
                std::iter::repeat_n(class.representative.clone(), class.visible(state.law))
            })
            .collect())
    }

    fn join_key948(
        state: &NativeJoinState948,
        row: &Row,
        left: bool,
    ) -> Result<NativeWatchCanonicalKey946> {
        let column = if left {
            state.left_column
        } else {
            state.right_column
        };
        let value = row.get(column).ok_or_else(|| {
            Error::new(
                ErrorKind::WatchUnavailable,
                "native indexed join key column is missing",
            )
        })?;
        Self::canonical_row_key945(
            std::slice::from_ref(&state.equivalence),
            &vec![value.clone()],
        )
    }

    fn join_pair948(left: &Row, right: &Row) -> Row {
        left.iter().chain(right.iter()).cloned().collect()
    }

    fn bootstrap_join948(state: &mut NativeJoinState948, row: Row, left: bool) -> Result<()> {
        let join_key = Self::join_key948(state, &row, left)?;
        let physical = NativePhysicalSupports946::exact_key(&row)?;
        let buckets = if left {
            &mut state.left
        } else {
            &mut state.right
        };
        let bucket = buckets.entry(join_key).or_default();
        let slot = bucket.entry(physical).or_insert_with(|| (row.clone(), 0));
        if slot.0 != row {
            return Err(Error::new(
                ErrorKind::WatchUnavailable,
                "native join physical key collision",
            ));
        }
        slot.1 = slot.1.checked_add(1).ok_or_else(|| {
            Error::new(
                ErrorKind::WatchUnavailable,
                "native join support multiplicity overflow",
            )
        })?;
        Ok(())
    }

    fn join_visible948(state: &NativeJoinState948) -> Result<Vec<Row>> {
        let mut rows = Vec::new();
        for (key, lefts) in &state.left {
            let rights = state.right.get(key);
            if matches!(state.law, NativeJoinLaw948::UnmatchedLeft) {
                if rights.is_none_or(|bucket| bucket.is_empty()) {
                    for (left, count) in lefts.values() {
                        rows.extend(std::iter::repeat_n(left.clone(), *count));
                    }
                }
            } else if let Some(rights) = rights {
                for (left, left_count) in lefts.values() {
                    for (right, right_count) in rights.values() {
                        let count = left_count.checked_mul(*right_count).ok_or_else(|| {
                            Error::new(
                                ErrorKind::WatchUnavailable,
                                "native join pair multiplicity overflow",
                            )
                        })?;
                        rows.extend(std::iter::repeat_n(Self::join_pair948(left, right), count));
                    }
                }
            }
        }
        Ok(rows)
    }

    fn join_apply_entry948(
        state: &NativeJoinState948,
        overlay: &mut NativeJoinOverlay948,
        entry: &crate::SourceNativeHistoryEntry528,
        left_relation: crate::RelationId,
        right_relation: crate::RelationId,
        left_ops: &[NativeWatchOperation529],
        right_ops: &[NativeWatchOperation529],
    ) -> Result<(Vec<Row>, Vec<Row>)> {
        let mut removed = Vec::new();
        let mut inserted = Vec::new();
        for change in entry.changes() {
            for (relation, left, operations) in [
                (left_relation, true, left_ops),
                (right_relation, false, right_ops),
            ] {
                if change.relation() != relation {
                    continue;
                }
                for (adding, rows) in [(false, change.removed()), (true, change.inserted())] {
                    for row in rows {
                        let Some(projected) = Self::project_row(row.clone(), operations)? else {
                            continue;
                        };
                        let key = Self::join_key948(state, &projected, left)?;
                        let (opposite_overlay, opposite_base) = if left {
                            (&overlay.right, &state.right)
                        } else {
                            (&overlay.left, &state.left)
                        };
                        if matches!(state.law, NativeJoinLaw948::UnmatchedLeft) {
                            if left
                                && opposite_overlay
                                    .get(opposite_base, &key)
                                    .is_none_or(|bucket| bucket.is_empty())
                            {
                                let output = if adding { &mut inserted } else { &mut removed };
                                output.push(projected.clone());
                            }
                        } else if let Some(opposite) = opposite_overlay.get(opposite_base, &key) {
                            for (other, count) in opposite.values() {
                                let joined = if left {
                                    Self::join_pair948(&projected, other)
                                } else {
                                    Self::join_pair948(other, &projected)
                                };
                                let output = if adding { &mut inserted } else { &mut removed };
                                output.extend(std::iter::repeat_n(joined, *count));
                            }
                        }
                        let right_was_empty = matches!(state.law, NativeJoinLaw948::UnmatchedLeft)
                            && !left
                            && overlay
                                .right
                                .get(&state.right, &key)
                                .is_none_or(|bucket| bucket.is_empty());
                        let (own_overlay, own_base) = if left {
                            (&mut overlay.left, &state.left)
                        } else {
                            (&mut overlay.right, &state.right)
                        };
                        own_overlay.edit(own_base, key.clone(), |slot| {
                            let bucket = slot.get_or_insert_with(BTreeMap::new);
                            let exact = NativePhysicalSupports946::exact_key(&projected)?;
                            if adding {
                                let item = bucket
                                    .entry(exact)
                                    .or_insert_with(|| (projected.clone(), 0));
                                if item.0 != projected {
                                    return Err(Error::new(
                                        ErrorKind::WatchUnavailable,
                                        "native join physical key collision",
                                    ));
                                }
                                item.1 = item.1.checked_add(1).ok_or_else(|| {
                                    Error::new(
                                        ErrorKind::WatchUnavailable,
                                        "native join support overflow",
                                    )
                                })?;
                            } else {
                                let item = bucket.get_mut(&exact).ok_or_else(|| {
                                    Error::new(
                                        ErrorKind::WatchUnavailable,
                                        "native join removal lacks exact support",
                                    )
                                })?;
                                if item.0 != projected {
                                    return Err(Error::new(
                                        ErrorKind::WatchUnavailable,
                                        "native join removal physical key collision",
                                    ));
                                }
                                item.1 = item.1.checked_sub(1).ok_or_else(|| {
                                    Error::new(
                                        ErrorKind::WatchUnavailable,
                                        "native join support underflow",
                                    )
                                })?;
                                if item.1 == 0 {
                                    bucket.remove(&exact);
                                }
                            }
                            if bucket.is_empty() {
                                *slot = None;
                            }
                            Ok(())
                        })?;
                        if matches!(state.law, NativeJoinLaw948::UnmatchedLeft) && !left {
                            let right_is_empty = overlay
                                .right
                                .get(&state.right, &key)
                                .is_none_or(|bucket| bucket.is_empty());
                            if right_was_empty != right_is_empty {
                                if let Some(left_bucket) = overlay.left.get(&state.left, &key) {
                                    let output = if right_is_empty {
                                        &mut inserted
                                    } else {
                                        &mut removed
                                    };
                                    for (left_row, count) in left_bucket.values() {
                                        output
                                            .extend(std::iter::repeat_n(left_row.clone(), *count));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        Ok((removed, inserted))
    }

    fn binary_apply_entry947(
        state: &NativeBinaryState947,
        overlay: &mut NativeBinaryOverlay947,
        entry: &crate::SourceNativeHistoryEntry528,
        left_relation: crate::RelationId,
        right_relation: crate::RelationId,
        left_ops: &[NativeWatchOperation529],
        right_ops: &[NativeWatchOperation529],
    ) -> Result<(Vec<Row>, Vec<Row>)> {
        let mut before = BTreeMap::<NativeWatchCanonicalKey946, (usize, Row)>::new();
        for change in entry.changes() {
            for (side_relation, left, operations) in [
                (left_relation, true, left_ops),
                (right_relation, false, right_ops),
            ] {
                if change.relation() != side_relation {
                    continue;
                }
                for (inserted, rows) in [(false, change.removed()), (true, change.inserted())] {
                    for row in rows {
                        let (physical, physical_overlay) = if left {
                            (&state.left, &mut overlay.left)
                        } else {
                            (&state.right, &mut overlay.right)
                        };
                        physical.stage_change(physical_overlay, row, inserted)?;
                        let Some(projected) = Self::project_row(row.clone(), operations)? else {
                            continue;
                        };
                        let key = Self::canonical_row_key945(&state.equalities, &projected)?;
                        before.entry(key.clone()).or_insert_with(|| {
                            overlay.classes.get(&state.classes, &key).map_or_else(
                                || (0, projected.clone()),
                                |class| (class.visible(state.law), class.representative.clone()),
                            )
                        });
                        overlay.classes.edit(&state.classes, key, |slot| {
                            let class = slot.get_or_insert_with(|| NativeBinaryClass947 {
                                left_count: 0,
                                right_count: 0,
                                representative: projected.clone(),
                            });
                            let count = if left {
                                &mut class.left_count
                            } else {
                                &mut class.right_count
                            };
                            if inserted {
                                if left && *count == 0 {
                                    class.representative = projected;
                                }
                                *count = count.checked_add(1).ok_or_else(|| {
                                    Error::new(
                                        ErrorKind::WatchUnavailable,
                                        "indexed difference count overflow",
                                    )
                                })?;
                            } else {
                                *count = count.checked_sub(1).ok_or_else(|| {
                                    Error::new(
                                        ErrorKind::WatchUnavailable,
                                        "indexed difference count underflow",
                                    )
                                })?;
                            }
                            if class.left_count == 0 && class.right_count == 0 {
                                *slot = None;
                            }
                            Ok(())
                        })?;
                    }
                }
            }
        }
        let mut removed = Vec::new();
        let mut inserted = Vec::new();
        for (key, (old, old_rep)) in before {
            let current = overlay.classes.get(&state.classes, &key);
            let new = current.map_or(0, |class| class.visible(state.law));
            if old > new {
                removed.extend(std::iter::repeat_n(old_rep, old - new));
            }
            if new > old {
                let representative = &current
                    .expect("positive count has a support")
                    .representative;
                inserted.extend(std::iter::repeat_n(representative.clone(), new - old));
            }
        }
        Ok((removed, inserted))
    }

    fn group_apply_entry946(
        state: &NativeGroupCountState945,
        overlay: &mut NativeGroupOverlay946,
        entry: &crate::SourceNativeHistoryEntry528,
        relation: crate::RelationId,
        operations: &[NativeWatchOperation529],
    ) -> Result<(Vec<Row>, Vec<Row>)> {
        let mut before = BTreeMap::<NativeWatchCanonicalKey946, Option<Row>>::new();
        for change in entry.changes() {
            if change.relation() != relation {
                continue;
            }
            for (inserted, rows) in [(false, change.removed()), (true, change.inserted())] {
                for row in rows {
                    state
                        .source
                        .stage_change(&mut overlay.source, row, inserted)?;
                    let Some(projected) = Self::project_row(row.clone(), operations)? else {
                        continue;
                    };
                    let (canonical, group_key) = Self::group_key946(state, &projected)?;
                    let value = Self::group_value946(state.aggregate, &projected)?;
                    if !before.contains_key(&canonical) {
                        let prior = Self::group_row946(
                            state,
                            overlay.groups.get(&state.groups, &canonical),
                        )?;
                        before.insert(canonical.clone(), prior);
                    }
                    overlay.groups.edit(&state.groups, canonical, |slot| {
                        let bucket = slot.get_or_insert_with(|| NativeGroupBucket946 {
                            key: group_key,
                            count: 0,
                            sum: kernel_aggregate::ExactF64Sum::default(),
                        });
                        if inserted {
                            bucket.count = bucket.count.checked_add(1).ok_or_else(|| {
                                Error::new(
                                    ErrorKind::WatchUnavailable,
                                    "indexed group count overflow",
                                )
                            })?;
                        } else {
                            bucket.count = bucket.count.checked_sub(1).ok_or_else(|| {
                                Error::new(
                                    ErrorKind::WatchUnavailable,
                                    "indexed group count underflow",
                                )
                            })?;
                        }
                        if let Some(value) = value {
                            let update = if inserted {
                                bucket.sum.add(value)
                            } else {
                                bucket.sum.remove(value)
                            };
                            update.map_err(|error| {
                                Error::new(
                                    ErrorKind::WatchUnavailable,
                                    format!("indexed group exact accumulation failed: {error:?}"),
                                )
                            })?;
                        }
                        if bucket.count == 0 {
                            *slot = None;
                        }
                        Ok(())
                    })?;
                }
            }
        }
        let mut removed = Vec::new();
        let mut inserted = Vec::new();
        for (key, old) in before {
            let current = Self::group_row946(state, overlay.groups.get(&state.groups, &key))?;
            let same = match (&old, &current) {
                (Some(old), Some(current)) => {
                    Self::canonical_row_key945(&state.result_equalities, old)?
                        == Self::canonical_row_key945(&state.result_equalities, current)?
                }
                (None, None) => true,
                _ => false,
            };
            if !same {
                if let Some(old) = old {
                    removed.push(old);
                }
                if let Some(current) = current {
                    inserted.push(current);
                }
            }
        }
        Ok((removed, inserted))
    }

    fn bag_rows_delta945(
        equalities: &[kernel_semantics::CompiledEquivalence],
        before: &[Row],
        after: &[Row],
    ) -> Result<(Vec<Row>, Vec<Row>)> {
        let mut before_support = BTreeMap::<Vec<kernel_semantics::CanonicalEqKey>, Vec<Row>>::new();
        for row in before {
            let key = Self::canonical_row_key945(equalities, row)?;
            before_support.entry(key).or_default().push(row.clone());
        }
        let mut inserted = Vec::new();
        for row in after {
            let key = Self::canonical_row_key945(equalities, row)?;
            if let Some(rows) = before_support.get_mut(&key)
                && rows.pop().is_some()
            {
                continue;
            }
            inserted.push(row.clone());
        }
        Ok((before_support.into_values().flatten().collect(), inserted))
    }

    fn bag_rows_equivalent945(
        equalities: &[kernel_semantics::CompiledEquivalence],
        left: &[Row],
        right: &[Row],
    ) -> Result<bool> {
        let (removed, inserted) = Self::bag_rows_delta945(equalities, left, right)?;
        Ok(removed.is_empty() && inserted.is_empty())
    }

    fn semantic_row_equal937(
        columns: &[kernel_semantics::CompiledEquivalence],
        left: &[crate::Value],
        right: &[crate::Value],
    ) -> Result<bool> {
        if left.len() != columns.len() || right.len() != columns.len() {
            return Err(Error::new(
                ErrorKind::WatchUnavailable,
                "source-native distinct row width differs from certified schema",
            ));
        }
        for ((left, right), equivalence) in left.iter().zip(right).zip(columns) {
            if !equivalence
                .equivalent(&left.clone().into(), &right.clone().into())
                .map_err(|error| {
                    Error::new(
                        ErrorKind::WatchUnavailable,
                        format!("distinct semantic equivalence failed: {error:?}"),
                    )
                })?
            {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn set_supports_apply947(
        &mut self,
        removed: &[Row],
        inserted: &[Row],
    ) -> Result<(Vec<Row>, Vec<Row>)> {
        let columns = self.set_equalities947.as_ref().ok_or_else(|| {
            Error::new(
                ErrorKind::InvariantViolation,
                "distinct watch lacks certified column semantics",
            )
        })?;
        let base = self.set_supports947.as_mut().ok_or_else(|| {
            Error::new(
                ErrorKind::InvariantViolation,
                "distinct watch lacks indexed source supports",
            )
        })?;
        let initial = &self.initial;
        let mut changes = NativeWatchOverlay946::default();
        let mut deleted = Vec::new();
        let mut created = Vec::new();
        for row in removed {
            let key = Self::canonical_row_key945(columns, row)?;
            changes.edit(base, key, |slot| {
                let pair = slot.as_mut().ok_or_else(|| {
                    Error::new(
                        ErrorKind::WatchUnavailable,
                        "distinct removal has no canonical support",
                    )
                })?;
                pair.1 = pair.1.checked_sub(1).ok_or_else(|| {
                    Error::new(ErrorKind::WatchUnavailable, "distinct support underflow")
                })?;
                if pair.1 == 0 {
                    deleted.push(pair.0.row(initial)?.clone());
                    *slot = None;
                }
                Ok(())
            })?;
        }
        for row in inserted {
            let key = Self::canonical_row_key945(columns, row)?;
            changes.edit(base, key, |slot| {
                if let Some((_, count)) = slot {
                    *count = count.checked_add(1).ok_or_else(|| {
                        Error::new(
                            ErrorKind::WatchUnavailable,
                            "distinct source support overflow",
                        )
                    })?;
                } else {
                    created.push(row.clone());
                    *slot = Some((SetWatchRepresentative1081::Owned(row.clone()), 1));
                }
                Ok(())
            })?;
        }
        changes.commit(base);
        Ok((deleted, created))
    }

    fn pending_index531(&self, pending: &[Row], row: &Row) -> Result<Option<usize>> {
        for (index, existing) in pending.iter().enumerate() {
            let equal = if self.set_supports947.is_some() {
                Self::semantic_row_equal937(
                    self.set_equalities947.as_ref().expect("Set equivalences"),
                    existing,
                    row,
                )?
            } else if let Some(state) = &self.binary_state947 {
                Self::semantic_row_equal937(&state.equalities, existing, row)?
            } else if let Some(state) = &self.group_count945 {
                Self::semantic_row_equal937(&state.result_equalities, existing, row)?
            } else {
                existing == row
            };
            if equal {
                return Ok(Some(index));
            }
        }
        Ok(None)
    }

    fn certify_context1086(
        &self,
        context: &crate::ReadContext<kernel_revision::RowlessRevisionCandidate>,
    ) -> Result<()> {
        let compatible = if let Some(original) = &self.migration_context1086 {
            context
                .native_watch_semantics529()?
                .definitionally_equivalent(original)
        } else {
            context.schema_revision() == self.schema_revision
        };
        if compatible {
            Ok(())
        } else {
            Err(Error::new(
                ErrorKind::WatchUnavailable,
                "native watch cannot cross schema migration without proven rebind",
            ))
        }
    }

    fn pinned_live_context936(
        &self,
    ) -> Result<crate::ReadContext<kernel_revision::RowlessRevisionCandidate>> {
        self.authorization.reauthorize()?;
        for attempt in 0..8 {
            let context = self.database.snapshot()?;
            context.prepare(&self.query)?;
            self.certify_context1086(&context)?;
            match context.native_watch_causal_floor935() {
                Ok(floor) => {
                    if floor > self.cursor_revision {
                        return Err(Error::new(
                            ErrorKind::WatchUnavailable,
                            "native watch cursor precedes retained causal coverage",
                        ));
                    }
                    return Ok(context);
                }
                Err(error) => {
                    if attempt < 7 && self.database.current_revision()? != context.revision() {
                        continue;
                    }
                    return Err(error);
                }
            }
        }
        unreachable!("bounded native watch source re-pin retry must return")
    }

    fn pinned_head(&self) -> Result<RevisionId> {
        Ok(self.pinned_live_context936()?.revision())
    }

    fn watch_count_cached935(&self) -> Result<(RevisionId, usize)> {
        let context = self.pinned_live_context936()?;
        let head = context.revision();
        let mut guard = self.status_count_cache935.lock().map_err(|_| {
            Error::new(
                ErrorKind::InvariantViolation,
                "native watch status cache mutex poisoned",
            )
        })?;
        if let Some(cached) = guard
            .as_mut()
            .filter(|cached| cached.anchor == self.cursor_revision)
        {
            if cached.head == head {
                return Ok((head, cached.pending));
            }
            if head < cached.head {
                return Err(Error::new(
                    ErrorKind::WatchUnavailable,
                    "native watch status observed a regressive certified head",
                ));
            }
            let delta = context.native_watch_begin934(cached.head)?;
            cached.pending = cached
                .pending
                .checked_add(delta.remaining())
                .ok_or_else(|| {
                    Error::new(ErrorKind::Recovery, "native watch pending count overflow")
                })?;
            #[cfg(test)]
            {
                cached.inspected += delta.remaining();
            }
            cached.head = head;
            return Ok((head, cached.pending));
        }
        let cursor = context.native_watch_begin934(self.cursor_revision)?;
        *guard = Some(NativeWatchStatusCount935 {
            anchor: self.cursor_revision,
            head,
            pending: cursor.remaining(),
            #[cfg(test)]
            inspected: cursor.remaining(),
        });
        Ok((head, cursor.remaining()))
    }

    fn advance_status_cursor935(&mut self, target: RevisionId, consumed: usize) {
        if let Ok(cache) = self.status_count_cache935.get_mut() {
            if let Some(cached) = cache.as_mut() {
                if cached.anchor == self.cursor_revision && cached.pending >= consumed {
                    cached.pending -= consumed;
                    cached.anchor = target;
                } else {
                    *cache = None;
                }
            }
        }
        self.cursor_revision = target;
    }

    fn refill_page934(&mut self) -> Result<bool> {
        for attempt in 0..4 {
            let context = self.database.snapshot()?;
            context.prepare(&self.query)?;
            self.certify_context1086(&context)?;
            let mut cursor = if let Some(existing) = &self.certified_cursor934 {
                existing.clone()
            } else {
                if context.revision() == self.cursor_revision {
                    return Ok(false);
                }
                context.native_watch_begin934(self.cursor_revision)?
            };
            let page = if let Some(original) = &self.migration_context1086 {
                context.native_migratable_watch_page1086(
                    &mut cursor,
                    original,
                    self.authorization.footprint.relations(),
                )
            } else {
                context.native_watch_page934(&mut cursor)
            };
            match page {
                Ok(page) => {
                    self.certified_cursor934 = Some(cursor);
                    self.pending_transitions933 = page.into_entries933().into();
                    if self.pending_transitions933.is_empty() {
                        return Err(Error::new(
                            ErrorKind::Recovery,
                            "incomplete certified native watch cursor yielded empty page",
                        ));
                    }
                    return Ok(true);
                }
                Err(error) => {
                    let latest = self.database.current_revision()?;
                    if latest != context.revision() && attempt < 3 {
                        continue;
                    }
                    return Err(error);
                }
            }
        }
        unreachable!("bounded native watch page retry must return")
    }

    #[must_use]
    pub const fn subscription_id(&self) -> WatchSubscriptionId {
        self.subscription_id
    }
    #[must_use]
    pub fn initial(&self) -> &RelationResult {
        &self.initial
    }
    #[must_use]
    pub const fn status_revision(&self) -> RevisionId {
        self.cursor_revision
    }
    #[must_use]
    pub const fn initial_schema_revision(&self) -> u64 {
        self.initial_schema_revision1086
    }
    #[must_use]
    pub const fn schema_revision(&self) -> u64 {
        self.schema_revision
    }

    #[must_use]
    pub fn cancellation(&self) -> WatchCancellation {
        self.cancellation.clone()
    }
    #[must_use]
    pub fn authorization(&self) -> WatchAuthorization {
        self.authorization.clone()
    }
    pub fn close(&self) {
        self.cancellation.cancel();
    }

    /// Number of transition DTOs currently buffered for this subscription.
    /// The retained causal ledger is the only durable history authority.
    #[must_use]
    pub fn buffered_transition_count934(&self) -> usize {
        self.pending_transitions933.len()
    }

    pub fn status(&self) -> Result<WatchStatus> {
        self.authorization.reauthorize()?;
        if self.cancellation.is_cancelled() {
            return Ok(WatchStatus::Cancelled {
                revision: self.cursor_revision,
            });
        }
        let (head, count) = self.watch_count_cached935()?;
        if count == 0 {
            Ok(WatchStatus::Current {
                revision: self.cursor_revision,
            })
        } else {
            Ok(WatchStatus::Lagging {
                anchor_revision: self.cursor_revision,
                head_revision: head,
                pending_transitions: count,
            })
        }
    }

    pub fn try_recv(&mut self) -> Result<Option<WatchEvent>> {
        self.try_recv_mode532(false)
    }

    pub fn try_recv_exact_transition532(&mut self) -> Result<Option<WatchEvent>> {
        self.try_recv_mode532(true)
    }

    /// Await exactly one certified transition without polling the causal journal.
    /// Cancellation drops the registered waker without consuming an event.
    pub fn next_exact_transition933(&mut self) -> NativeWatchNextExact933<'_> {
        let readiness = self.readiness933();
        NativeWatchNextExact933 {
            watch: self,
            readiness,
        }
    }

    pub fn readiness933(&self) -> WatchReadiness {
        WatchReadiness {
            source_id: WatchReadinessSourceId(self.subscription_id.raw()),
            inner: self.cancellation.inner.clone(),
        }
    }

    fn try_recv_mode532(&mut self, per_transition: bool) -> Result<Option<WatchEvent>> {
        let result = self.try_recv_mode_inner934(per_transition);
        if result.is_err() && !per_transition {
            self.pending_transitions933.clear();
            self.certified_cursor934 = None;
        }
        result
    }

    fn try_recv_mode_inner934(&mut self, per_transition: bool) -> Result<Option<WatchEvent>> {
        self.authorization.reauthorize()?;
        if self.cancellation.is_cancelled() {
            return Err(watch_closed("native watch was cancelled"));
        }
        if !per_transition {
            self.pending_transitions933.clear();
            self.certified_cursor934 = None;
        }
        let current_head = self.pinned_head()?;
        if self
            .pending_transitions933
            .back()
            .is_some_and(|entry| entry.target_revision().raw() > current_head.raw())
        {
            return Err(Error::new(
                ErrorKind::WatchUnavailable,
                "pending native watch page exceeds committed HEAD",
            ));
        }
        let mut end_revision = self.cursor_revision;
        let mut end_schema1086 = self.schema_revision;
        let mut original = self.cursor_revision;
        let mut inserted = Vec::<Row>::new();
        let mut removed = Vec::<Row>::new();
        let mut consumed = 0_usize;
        let mut binary_overlay947 = NativeBinaryOverlay947::default();
        let mut group_overlay946 = NativeGroupOverlay946::default();
        let mut join_overlay948 = NativeJoinOverlay948::default();
        let mut indexed_pending946 = if self.binary_state947.is_some()
            || self.group_count945.is_some()
            || self.set_supports947.is_some()
            || self.join_state948.is_some()
        {
            Some(NativePendingIndexed946::default())
        } else {
            None
        };
        loop {
            if self.pending_transitions933.is_empty() {
                if self
                    .certified_cursor934
                    .as_ref()
                    .is_some_and(|cursor| cursor.complete())
                {
                    self.certified_cursor934 = None;
                    if !per_transition {
                        break;
                    }
                }
                if !self.refill_page934()? {
                    break;
                }
            }
            #[cfg(test)]
            if !per_transition {
                if let Some(remaining) = &mut self.coalesced_fault_after935 {
                    if *remaining == 0 {
                        return Err(Error::new(
                            ErrorKind::WatchUnavailable,
                            "injected failure after a certified watch page boundary",
                        ));
                    }
                    *remaining -= 1;
                }
            }
            let entry = self
                .pending_transitions933
                .front()
                .cloned()
                .expect("bounded page refill yielded a nonempty page");
            let neutral_migration = entry.kind() == crate::HistoryEffectKind::SchemaMigration
                && self.migration_context1086.is_some();
            if neutral_migration {
                if !entry.changes().is_empty() {
                    return Err(Error::new(
                        ErrorKind::WatchUnavailable,
                        "schema-neutral Watch migration unexpectedly carries row changes",
                    ));
                }
                end_schema1086 = entry.migration_target_schema1086().ok_or_else(|| {
                    Error::new(
                        ErrorKind::WatchUnavailable,
                        "schema-neutral Watch event lacks exact schema revision",
                    )
                })?;
                consumed += 1;
                if per_transition {
                    self.pinned_head()?;
                    self.schema_revision = end_schema1086;
                    self.advance_status_cursor935(entry.target_revision(), consumed);
                    consumed = 0;
                    self.pending_transitions933.pop_front();
                    original = self.cursor_revision;
                } else {
                    end_revision = entry.target_revision();
                    self.pending_transitions933.pop_front();
                }
                continue;
            }
            if !matches!(
                entry.kind(),
                crate::HistoryEffectKind::RelationData
                    | crate::HistoryEffectKind::RelationRewrite
                    | crate::HistoryEffectKind::RelationResolution
                    | crate::HistoryEffectKind::MixedRevision
            ) {
                return Err(Error::new(
                    ErrorKind::WatchUnavailable,
                    "native watch cannot cross nonrelation or schema-changing effect",
                ));
            }
            let binary_delta947 = match (&self.binary_state947, &self.branch944) {
                (
                    Some(state),
                    NativeWatchBranch944::DifferenceIndexed947 {
                        right_relation,
                        operations,
                    },
                )
                | (
                    Some(state),
                    NativeWatchBranch944::Union {
                        right_relation,
                        operations,
                    },
                ) => Some(Self::binary_apply_entry947(
                    state,
                    &mut binary_overlay947,
                    &entry,
                    self.relation,
                    *right_relation,
                    &self.operations,
                    operations,
                )?),
                _ => None,
            };
            let join_delta948 = match (&self.join_state948, &self.branch944) {
                (
                    Some(state),
                    NativeWatchBranch944::Join948 {
                        right_relation,
                        operations,
                        ..
                    },
                ) => {
                    let (removed, inserted) = Self::join_apply_entry948(
                        state,
                        &mut join_overlay948,
                        &entry,
                        self.relation,
                        *right_relation,
                        &self.operations,
                        operations,
                    )?;
                    let transform = |rows: Vec<Row>| -> Result<Vec<Row>> {
                        let Some(output) = &self.join_output949 else {
                            return Ok(rows);
                        };
                        Ok(rows
                            .into_iter()
                            .map(|row| Self::project_row(row, &output.transforms))
                            .collect::<Result<Vec<_>>>()?
                            .into_iter()
                            .flatten()
                            .collect())
                    };
                    Some((transform(removed)?, transform(inserted)?))
                }
                _ => None,
            };
            let group_delta946 = if let Some(state) = &self.group_count945 {
                Some(Self::group_apply_entry946(
                    state,
                    &mut group_overlay946,
                    &entry,
                    self.relation,
                    &self.operations,
                )?)
            } else {
                None
            };
            for change in entry.changes() {
                let matches_right = matches!(&self.branch944,
                    NativeWatchBranch944::Union { right_relation, .. }
                    | NativeWatchBranch944::DifferenceIndexed947 { right_relation, .. }
                    | NativeWatchBranch944::Join948 { right_relation, .. }
                        if *right_relation == change.relation());
                if change.relation() != self.relation && !matches_right {
                    continue;
                }
                if binary_delta947.is_some() || group_delta946.is_some() || join_delta948.is_some()
                {
                    continue;
                }
                for row in change.removed() {
                    for row in self.project_rows944(change.relation(), row.clone())? {
                        if let Some(pending) = &mut indexed_pending946 {
                            pending.apply(
                                self.set_equalities947.as_ref().expect("set equivalences"),
                                row,
                                false,
                            )?;
                        } else if let Some(index) = self.pending_index531(&inserted, &row)? {
                            inserted.remove(index);
                        } else {
                            removed.push(row);
                        }
                    }
                }
                for row in change.inserted() {
                    for row in self.project_rows944(change.relation(), row.clone())? {
                        if let Some(pending) = &mut indexed_pending946 {
                            pending.apply(
                                self.set_equalities947.as_ref().expect("set equivalences"),
                                row,
                                true,
                            )?;
                        } else if let Some(index) = self.pending_index531(&removed, &row)? {
                            removed.remove(index);
                        } else {
                            inserted.push(row);
                        }
                    }
                }
            }
            for (delta_removed, delta_inserted) in [binary_delta947, group_delta946, join_delta948]
                .into_iter()
                .flatten()
            {
                if let Some(pending) = &mut indexed_pending946 {
                    let equalities = if let Some(state) = &self.binary_state947 {
                        &state.equalities
                    } else if let Some(state) = &self.group_count945 {
                        &state.result_equalities
                    } else if let Some(output) = &self.join_output949 {
                        &output.equalities
                    } else {
                        &self
                            .join_state948
                            .as_ref()
                            .expect("indexed join")
                            .result_equalities
                    };
                    for row in delta_removed {
                        pending.apply(equalities, row, false)?;
                    }
                    for row in delta_inserted {
                        pending.apply(equalities, row, true)?;
                    }
                } else {
                    for row in delta_removed {
                        if let Some(index) = self.pending_index531(&inserted, &row)? {
                            inserted.remove(index);
                        } else {
                            removed.push(row);
                        }
                    }
                    for row in delta_inserted {
                        if let Some(index) = self.pending_index531(&removed, &row)? {
                            removed.remove(index);
                        } else {
                            inserted.push(row);
                        }
                    }
                }
            }
            consumed += 1;
            if per_transition && let Some(pending) = &mut indexed_pending946 {
                (removed, inserted) = std::mem::take(pending).finish();
            }
            if per_transition {
                self.pinned_head()?;
                if self.set_supports947.is_some() {
                    let (deleted, created) = self.set_supports_apply947(&removed, &inserted)?;
                    removed = deleted;
                    inserted = created;
                }
                if let Some(state) = &mut self.binary_state947 {
                    std::mem::take(&mut binary_overlay947).commit(state);
                }
                if let Some(state) = &mut self.group_count945 {
                    std::mem::take(&mut group_overlay946).commit(state);
                }
                if let Some(state) = &mut self.join_state948 {
                    std::mem::take(&mut join_overlay948).commit(state);
                }
                self.advance_status_cursor935(entry.target_revision(), consumed);
                consumed = 0;
                self.pending_transitions933.pop_front();
                if !inserted.is_empty() || !removed.is_empty() {
                    return Ok(Some(WatchEvent {
                        schema_revision: self.schema_revision,
                        source_revision: original,
                        target_revision: self.cursor_revision,
                        inserted,
                        removed,
                    }));
                }
                original = self.cursor_revision;
            } else {
                end_revision = entry.target_revision();
                self.pending_transitions933.pop_front();
            }
        }
        if per_transition {
            return Ok(None);
        }
        if let Some(pending) = indexed_pending946 {
            (removed, inserted) = pending.finish();
        }
        self.pinned_head()?;
        if self.set_supports947.is_some() {
            let (deleted, created) = self.set_supports_apply947(&removed, &inserted)?;
            removed = deleted;
            inserted = created;
        }
        if let Some(state) = &mut self.binary_state947 {
            binary_overlay947.commit(state);
        }
        if let Some(state) = &mut self.group_count945 {
            group_overlay946.commit(state);
        }
        if let Some(state) = &mut self.join_state948 {
            join_overlay948.commit(state);
        }
        self.schema_revision = end_schema1086;
        self.advance_status_cursor935(end_revision, consumed);
        if inserted.is_empty() && removed.is_empty() {
            return Ok(None);
        }
        Ok(Some(WatchEvent {
            schema_revision: self.schema_revision,
            source_revision: original,
            target_revision: self.cursor_revision,
            inserted,
            removed,
        }))
    }

    pub fn recv(&mut self) -> Result<WatchEvent> {
        loop {
            if let Some(event) = self.try_recv()? {
                return Ok(event);
            }
            match self.cancellation.inner.wait_after(self.generation) {
                kernel_plan::RuntimeRevisionPublicationWaitOutcome::Woken(generation) => {
                    self.generation = generation;
                }
                kernel_plan::RuntimeRevisionPublicationWaitOutcome::Cancelled => {
                    self.authorization.reauthorize()?;
                    return Err(watch_closed("native watch was cancelled"));
                }
            }
        }
    }
}

/// Schema-neutral subscription over the same native Watch owner.
pub type MigratableQueryWatch = NativeQueryWatch529;
/// A native delta tagged with its certified target schema revision.
pub type MigratableWatchEvent = WatchEvent;

/// A cancellation-safe future over the source-native publication notifier.
/// The notifier only signals changes; durable transitions remain authoritative.
pub struct NativeWatchNextExact933<'a> {
    watch: &'a mut NativeQueryWatch529,
    readiness: WatchReadiness,
}

impl Drop for NativeWatchNextExact933<'_> {
    fn drop(&mut self) {
        self.readiness.clear_waker();
    }
}

impl Future for NativeWatchNextExact933<'_> {
    type Output = Result<WatchEvent>;

    fn poll(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.get_mut();
        loop {
            let observed = this.readiness.generation();
            match this.watch.try_recv_exact_transition532() {
                Ok(Some(event)) => return Poll::Ready(Ok(event)),
                Ok(None) => {}
                Err(error) => return Poll::Ready(Err(error)),
            }
            match this.readiness.poll_after(observed, context) {
                Poll::Ready(WatchWake::Woken { .. }) => {}
                Poll::Ready(WatchWake::Cancelled) => {
                    return Poll::Ready(
                        this.watch
                            .authorization
                            .reauthorize()
                            .and(Err(watch_closed("native watch was cancelled"))),
                    );
                }
                Poll::Pending => return Poll::Pending,
            }
        }
    }
}

#[cfg(test)]
mod cont935_native_watch_proofs {
    use super::*;
    use crate::{
        Database, EquivalenceId, ExactRelationMutation, Permission, PermissionSet,
        PrimitiveEquivalence, PrincipalId, RelationId, RelationSchema, Schema, Session, Storage,
        TransactionId, Type, Value,
    };
    use std::sync::atomic::{AtomicU64, Ordering};

    fn temp_path() -> std::path::PathBuf {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        std::env::temp_dir().join(format!(
            "cfmd-cont935-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ))
    }

    fn create(storage: Storage, set: bool) -> (std::path::PathBuf, Database) {
        let path = temp_path();
        let id = RelationId::new(935_01);
        let eq = EquivalenceId::new(935_02);
        let relation = if set {
            RelationSchema::set(id, [Type::i64()], [eq])
        } else {
            RelationSchema::bag(id, [Type::i64()], [eq])
        };
        let schema = Schema::builder()
            .equivalence(eq, PrimitiveEquivalence::I64Exact)
            .relation(relation)
            .build()
            .unwrap();
        let db = Database::<kernel_revision::RowlessRevisionCandidate>::builder(&path)
            .storage(storage)
            .schema(schema)
            .create()
            .unwrap();
        (path, db)
    }

    fn observer(db: &Database) -> NativeQueryWatch529 {
        let relation = RelationId::new(935_01);
        let session = Session::new(
            PrincipalId::new(935),
            PermissionSet::new()
                .with(Permission::Read)
                .with(Permission::ModelRead)
                .with(Permission::ReadRelation(relation))
                .with(Permission::Watch),
        );
        NativeQueryWatch529::new(db.session(session), Query::scan(relation)).unwrap()
    }

    fn append(db: &Database, value: u64) {
        let epoch = db.source_epoch466().unwrap();
        db.commit_exact_source_native466(
            TransactionId::new(935_1000 + value as u128),
            &epoch,
            &[ExactRelationMutation {
                relation: RelationId::new(935_01),
                inserted: vec![vec![Value::I64(value as i64)]],
                removed: Vec::new(),
            }],
        )
        .unwrap();
    }

    fn cleanup(path: &std::path::Path, storage: Storage) {
        match storage {
            Storage::Directory => std::fs::remove_dir_all(path).unwrap(),
            Storage::SingleFile => std::fs::remove_file(path).unwrap(),
            _ => unreachable!(),
        }
    }

    #[test]
    fn cont938_live_native_retention_invalidates_prefetched_pages_after_cold_open() {
        for storage in [Storage::Directory, Storage::SingleFile] {
            let (path, db) = create(storage, false);
            let mut watch = observer(&db);
            let original = watch.cursor_revision;
            for value in 0..70 {
                append(&db, value);
            }
            let head = db.snapshot().unwrap().revision();
            assert!(head > original);
            assert!(watch.refill_page934().unwrap());
            assert_eq!(watch.pending_transitions933.len(), 64);
            assert_eq!(watch.cursor_revision, original);
            assert_eq!(
                db.release_causal_history_source_native938().unwrap(),
                Some(head)
            );
            assert!(watch.try_recv_exact_transition532().is_err());
            assert!(watch.status().is_err());
            assert!(
                db.release_causal_history_source_native938()
                    .unwrap()
                    .is_none()
            );
            db.compact_obsolete_source_native938().unwrap();
            if storage == Storage::Directory {
                let names = std::fs::read_dir(&path)
                    .unwrap()
                    .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
                    .collect::<Vec<_>>();
                assert_eq!(
                    names
                        .iter()
                        .filter(|name| name.starts_with("manifest-"))
                        .count(),
                    1
                );
                assert_eq!(
                    names
                        .iter()
                        .filter(|name| name.starts_with("causal-") && name.ends_with(".cfna"))
                        .count(),
                    1
                );
            }
            assert!(watch.status().is_err());
            append(&db, 70);
            let resumed_head = db.snapshot().unwrap().revision();
            assert!(resumed_head > head);
            assert!(watch.try_recv_exact_transition532().is_err());
            drop(watch);
            drop(db);
            let reopened = Database::<kernel_revision::RowlessRevisionCandidate>::builder(&path)
                .storage(storage)
                .open()
                .unwrap();
            assert_eq!(reopened.snapshot().unwrap().revision(), resumed_head);
            let mut fresh = observer(&reopened);
            assert_eq!(fresh.cursor_revision, resumed_head);
            assert!(matches!(
                fresh.status().unwrap(),
                WatchStatus::Current { .. }
            ));
            assert!(fresh.try_recv_exact_transition532().unwrap().is_none());
            append(&reopened, 71);
            let event = fresh.try_recv_exact_transition532().unwrap().unwrap();
            assert_eq!(event.inserted(), &[vec![Value::I64(71)]]);
            assert!(event.removed().is_empty());
            drop(fresh);
            drop(reopened);
            cleanup(&path, storage);
        }
    }

    #[test]
    fn cont936_native_order_filter_tracks_insert_remove_and_cold_open() {
        use crate::{OrderComparison, OrderingId, PrimitiveOrdering};
        for storage in [Storage::Directory, Storage::SingleFile] {
            let path = temp_path();
            let relation = RelationId::new(936_21);
            let equivalence = EquivalenceId::new(936_22);
            let ordering = OrderingId::new(936_23);
            let schema = Schema::builder()
                .equivalence(equivalence, PrimitiveEquivalence::I64Exact)
                .ordering(ordering, PrimitiveOrdering::I64Ascending)
                .relation(RelationSchema::bag(relation, [Type::i64()], [equivalence]))
                .build()
                .unwrap();
            let db = Database::<kernel_revision::RowlessRevisionCandidate>::builder(&path)
                .storage(storage)
                .schema(schema)
                .create()
                .unwrap();
            let permission = || {
                Session::new(
                    PrincipalId::new(936),
                    PermissionSet::new()
                        .with(Permission::Read)
                        .with(Permission::ReadRelation(relation))
                        .with(Permission::Watch),
                )
            };
            let query = || {
                Query::scan(relation).filter_order(
                    0,
                    Value::I64(4),
                    ordering,
                    OrderComparison::GreaterOrEqual,
                )
            };
            let mut watch = NativeQueryWatch529::new(db.session(permission()), query()).unwrap();
            for (tx, value) in [(936_201, 3), (936_202, 4), (936_203, 9)] {
                let epoch = db.source_epoch466().unwrap();
                db.commit_exact_source_native466(
                    TransactionId::new(tx),
                    &epoch,
                    &[ExactRelationMutation {
                        relation,
                        inserted: vec![vec![Value::I64(value)]],
                        removed: Vec::new(),
                    }],
                )
                .unwrap();
            }
            let event = watch.try_recv().unwrap().unwrap();
            assert_eq!(
                event.inserted(),
                &[vec![Value::I64(4)], vec![Value::I64(9)]]
            );
            assert!(event.removed().is_empty());
            let epoch = db.source_epoch466().unwrap();
            db.commit_exact_source_native466(
                TransactionId::new(936_204),
                &epoch,
                &[ExactRelationMutation {
                    relation,
                    inserted: Vec::new(),
                    removed: vec![vec![Value::I64(9)]],
                }],
            )
            .unwrap();
            let event = watch.try_recv().unwrap().unwrap();
            assert_eq!(event.removed(), &[vec![Value::I64(9)]]);
            assert!(matches!(
                watch.status().unwrap(),
                WatchStatus::Current { .. }
            ));
            drop(watch);
            drop(db);
            let reopened = Database::<kernel_revision::RowlessRevisionCandidate>::builder(&path)
                .storage(storage)
                .open()
                .unwrap();
            let watch = NativeQueryWatch529::new(reopened.session(permission()), query()).unwrap();
            assert!(matches!(
                watch.status().unwrap(),
                WatchStatus::Current { .. }
            ));
            drop(watch);
            drop(reopened);
            cleanup(&path, storage);
        }
    }

    #[test]
    fn cont936_native_column_equality_filter_project_tracks_exact_carrier_deltas() {
        for storage in [Storage::Directory, Storage::SingleFile] {
            let path = temp_path();
            let relation = RelationId::new(936_01);
            let equivalence = EquivalenceId::new(936_02);
            let schema = Schema::builder()
                .equivalence(equivalence, PrimitiveEquivalence::I64Exact)
                .relation(RelationSchema::bag(
                    relation,
                    [Type::i64(), Type::i64()],
                    [equivalence, equivalence],
                ))
                .build()
                .unwrap();
            let db = Database::<kernel_revision::RowlessRevisionCandidate>::builder(&path)
                .storage(storage)
                .schema(schema)
                .create()
                .unwrap();
            let session = Session::new(
                PrincipalId::new(936),
                PermissionSet::new()
                    .with(Permission::Read)
                    .with(Permission::ReadRelation(relation))
                    .with(Permission::Watch),
            );
            let query = Query::scan(relation)
                .filter_eq_columns(0, 1, equivalence)
                .project(vec![1]);
            let mut watch = NativeQueryWatch529::new(db.session(session), query).unwrap();
            let original = watch.status_revision();
            let publish = |tx: u128, inserted: Vec<Row>, removed: Vec<Row>| {
                let epoch = db.source_epoch466().unwrap();
                db.commit_exact_source_native466(
                    TransactionId::new(tx),
                    &epoch,
                    &[ExactRelationMutation {
                        relation,
                        inserted,
                        removed,
                    }],
                )
                .unwrap();
            };
            publish(936_101, vec![vec![Value::I64(1), Value::I64(2)]], vec![]);
            assert!(watch.try_recv_exact_transition532().unwrap().is_none());
            assert_ne!(watch.status_revision(), original);
            publish(936_102, vec![vec![Value::I64(3), Value::I64(3)]], vec![]);
            let inserted = watch.try_recv_exact_transition532().unwrap().unwrap();
            assert_eq!(inserted.inserted(), &[vec![Value::I64(3)]]);
            assert!(inserted.removed().is_empty());
            publish(936_103, vec![], vec![vec![Value::I64(3), Value::I64(3)]]);
            let removed = watch.try_recv().unwrap().unwrap();
            assert_eq!(removed.removed(), &[vec![Value::I64(3)]]);
            assert!(removed.inserted().is_empty());
            assert!(matches!(
                watch.status().unwrap(),
                WatchStatus::Current { .. }
            ));
            drop(watch);
            drop(db);
            let reopened = Database::<kernel_revision::RowlessRevisionCandidate>::builder(&path)
                .storage(storage)
                .open()
                .unwrap();
            let session = Session::new(
                PrincipalId::new(936),
                PermissionSet::new()
                    .with(Permission::Read)
                    .with(Permission::ReadRelation(relation))
                    .with(Permission::Watch),
            );
            let watch = NativeQueryWatch529::new(
                reopened.session(session),
                Query::scan(relation)
                    .filter_eq_columns(0, 1, equivalence)
                    .project(vec![1]),
            )
            .unwrap();
            assert!(matches!(
                watch.status().unwrap(),
                WatchStatus::Current { .. }
            ));
            drop(watch);
            drop(reopened);
            cleanup(&path, storage);
        }
    }

    #[test]
    fn cont1080_plain_set_watch_bootstrap_matches_independent_source_support() {
        for storage in [Storage::Directory, Storage::SingleFile] {
            let (path, db) = create(storage, true);
            for value in 0..17 {
                append(&db, value);
            }
            let mut watch = observer(&db);
            let context = watch.database.snapshot().unwrap();
            let equalities = watch.set_equalities947.as_ref().unwrap();
            let mut expected = BTreeMap::new();
            context
                .native_watch_visit_relation_rows937(watch.relation, &mut |row| {
                    let row = row.to_vec();
                    let key = NativeQueryWatch529::canonical_row_key945(equalities, &row)?;
                    let entry = expected.entry(key).or_insert((row, 0usize));
                    entry.1 += 1;
                    Ok(())
                })
                .unwrap();
            let actual = watch
                .set_supports947
                .as_ref()
                .unwrap()
                .iter()
                .map(|(key, (row, count))| {
                    assert!(matches!(row, SetWatchRepresentative1081::Initial(_)));
                    (
                        key.clone(),
                        (row.row(&watch.initial).unwrap().clone(), *count),
                    )
                })
                .collect::<BTreeMap<_, _>>();
            assert_eq!(actual, expected);
            append(&db, 17);
            let delta = watch.try_recv_exact_transition532().unwrap().unwrap();
            assert_eq!(delta.inserted(), &[vec![Value::I64(17)]]);
            assert!(
                watch
                    .set_supports947
                    .as_ref()
                    .unwrap()
                    .values()
                    .any(|(row, _)| matches!(row, SetWatchRepresentative1081::Owned(_)))
            );
            let deleted = watch
                .set_supports_apply947(&[vec![Value::I64(0)], vec![Value::I64(17)]], &[])
                .unwrap();
            assert_eq!(deleted.0, vec![vec![Value::I64(0)], vec![Value::I64(17)]]);
            assert!(deleted.1.is_empty());
            assert_eq!(watch.initial().rows().len(), 17);
            drop(watch);
            drop(context);
            drop(db);
            cleanup(&path, storage);
        }
    }

    #[test]
    fn coalesced_mid_page_injected_failure_preserves_cursor_and_replays_all_effects() {
        for storage in [Storage::Directory, Storage::SingleFile] {
            for is_set in [false, true] {
                let (path, db) = create(storage, is_set);
                let mut watch = observer(&db);
                let anchor = watch.cursor_revision;
                for value in 0..145 {
                    append(&db, value);
                }
                watch.coalesced_fault_after935 = Some(70);
                assert!(watch.try_recv().is_err());
                assert_eq!(watch.cursor_revision, anchor);
                assert!(watch.certified_cursor934.is_none());
                assert!(watch.pending_transitions933.is_empty());
                if is_set {
                    assert!(watch.set_supports947.as_ref().unwrap().is_empty());
                }
                watch.coalesced_fault_after935 = None;
                append(&db, 145);
                assert!(matches!(
                    watch.status().unwrap(),
                    WatchStatus::Lagging {
                        pending_transitions: 146,
                        ..
                    }
                ));
                let event = watch.try_recv().unwrap().unwrap();
                assert_eq!(event.inserted.len(), 146);
                for (index, row) in event.inserted.iter().enumerate() {
                    assert_eq!(row, &vec![Value::I64(index as i64)]);
                }
                assert!(event.removed.is_empty());
                assert_eq!(event.source_revision, anchor);
                assert_eq!(event.target_revision, watch.cursor_revision);
                assert!(watch.try_recv().unwrap().is_none());
                assert!(matches!(
                    watch.status().unwrap(),
                    WatchStatus::Current { .. }
                ));
                drop(watch);
                drop(db);
                cleanup(&path, storage);
            }
        }
    }

    #[test]
    fn status_cache_only_certifies_new_head_delta_and_decrements_consumed_transitions() {
        let storage = Storage::Directory;
        let (path, db) = create(storage, false);
        let mut watch = observer(&db);
        for i in 0..128 {
            append(&db, i);
        }
        assert!(matches!(
            watch.status().unwrap(),
            WatchStatus::Lagging {
                pending_transitions: 128,
                ..
            }
        ));
        for i in 128..224 {
            append(&db, i);
            assert!(matches!(watch.status().unwrap(), WatchStatus::Lagging {
                pending_transitions: n, ..
            } if n == (i + 1) as usize));
        }
        {
            let cache = watch.status_count_cache935.lock().unwrap();
            let cache = cache.as_ref().unwrap();
            assert_eq!(cache.inspected, 224);
            assert_eq!(cache.pending, 224);
        }
        for i in 0..224 {
            let event = watch.try_recv_exact_transition532().unwrap().unwrap();
            assert_eq!(event.inserted, vec![vec![Value::I64(i as i64)]]);
            assert!(
                matches!(watch.status().unwrap(), WatchStatus::Lagging {
                pending_transitions: pending, ..
            } if pending == 223 - i as usize)
                    || i == 223
            );
        }
        assert!(matches!(
            watch.status().unwrap(),
            WatchStatus::Current { .. }
        ));
        for i in 224..256 {
            append(&db, i);
            assert!(matches!(watch.status().unwrap(), WatchStatus::Lagging {
                pending_transitions: pending, ..
            } if pending == (i - 223) as usize));
        }
        let cache = watch.status_count_cache935.lock().unwrap();
        assert_eq!(cache.as_ref().unwrap().inspected, 256);
        drop(cache);
        drop(watch);
        drop(db);
        cleanup(&path, storage);
    }
}

#[cfg(test)]
mod cont945_native_state_atomicity {
    use super::*;
    use crate::{
        Database, EquivalenceId, ExactRelationMutation, Permission, PermissionSet,
        PrimitiveEquivalence, PrincipalId, RelationId, RelationSchema, Schema, Session, Storage,
        TransactionId, Type, Value,
    };

    #[test]
    fn exact_monus_and_group_supports_survive_coalesced_page_failure_without_double_apply() {
        for storage in [Storage::Directory, Storage::SingleFile] {
            let path = std::env::temp_dir().join(format!(
                "cfmd-cont945-atomic-{}-{storage:?}",
                std::process::id()
            ));
            let left = RelationId::new(945_300);
            let right = RelationId::new(945_301);
            let eq = EquivalenceId::new(945_302);
            let schema = Schema::builder()
                .equivalence(eq, PrimitiveEquivalence::I64Exact)
                .relation(RelationSchema::bag(left, [Type::i64()], [eq]))
                .relation(RelationSchema::bag(right, [Type::i64()], [eq]))
                .build()
                .unwrap();
            let db = Database::<kernel_revision::RowlessRevisionCandidate>::builder(&path)
                .storage(storage)
                .schema(schema)
                .create()
                .unwrap();
            let observe = |query| {
                let session = Session::new(
                    PrincipalId::new(945),
                    PermissionSet::new()
                        .with(Permission::Read)
                        .with(Permission::ModelRead)
                        .with(Permission::ReadRelation(left))
                        .with(Permission::ReadRelation(right))
                        .with(Permission::Watch),
                );
                NativeQueryWatch529::new(db.session(session), query).unwrap()
            };
            let difference = Query::scan(left).difference(Query::scan(right));
            let group = Query::scan(left).group_count([0], [eq], eq);
            let mut difference_watch = observe(difference.clone());
            let mut group_watch = observe(group.clone());
            let original_difference = difference_watch.cursor_revision;
            let original_group = group_watch.cursor_revision;
            for i in 0..145u128 {
                let source = if i % 2 == 0 { left } else { right };
                let epoch = db.source_epoch466().unwrap();
                db.commit_exact_source_native466(
                    TransactionId::new(945_10_000 + i),
                    &epoch,
                    &[ExactRelationMutation {
                        relation: source,
                        inserted: vec![vec![Value::I64((i % 11) as i64)]],
                        removed: Vec::new(),
                    }],
                )
                .unwrap();
            }
            difference_watch.coalesced_fault_after935 = Some(70);
            group_watch.coalesced_fault_after935 = Some(70);
            assert!(difference_watch.try_recv().is_err());
            assert!(group_watch.try_recv().is_err());
            assert_eq!(difference_watch.cursor_revision, original_difference);
            assert_eq!(group_watch.cursor_revision, original_group);
            assert!(
                difference_watch
                    .binary_state947
                    .as_ref()
                    .unwrap()
                    .left
                    .rows
                    .is_empty()
            );
            assert!(
                difference_watch
                    .binary_state947
                    .as_ref()
                    .unwrap()
                    .right
                    .rows
                    .is_empty()
            );
            assert!(
                group_watch
                    .group_count945
                    .as_ref()
                    .unwrap()
                    .source
                    .rows
                    .is_empty()
            );
            difference_watch.coalesced_fault_after935 = None;
            group_watch.coalesced_fault_after935 = None;
            let expected_difference = db.snapshot().unwrap().execute(&difference).unwrap();
            let expected_group = db.snapshot().unwrap().execute(&group).unwrap();
            let diff_event = difference_watch.try_recv().unwrap().unwrap();
            let group_event = group_watch.try_recv().unwrap().unwrap();
            assert!(
                NativeQueryWatch529::bag_rows_equivalent945(
                    &difference_watch
                        .binary_state947
                        .as_ref()
                        .unwrap()
                        .equalities,
                    diff_event.inserted(),
                    expected_difference.rows()
                )
                .unwrap()
            );
            assert!(
                NativeQueryWatch529::bag_rows_equivalent945(
                    &group_watch
                        .group_count945
                        .as_ref()
                        .unwrap()
                        .result_equalities,
                    group_event.inserted(),
                    expected_group.rows()
                )
                .unwrap()
            );
            assert!(diff_event.removed().is_empty());
            assert!(group_event.removed().is_empty());
            assert!(difference_watch.try_recv().unwrap().is_none());
            assert!(group_watch.try_recv().unwrap().is_none());
            drop(group_watch);
            drop(difference_watch);
            drop(db);
            match storage {
                Storage::Directory => std::fs::remove_dir_all(path).unwrap(),
                Storage::SingleFile => std::fs::remove_file(path).unwrap(),
                _ => unreachable!(),
            }
        }
    }
}

#[cfg(test)]
mod cont946_sparse_support_properties {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[derive(Debug)]
    struct CloneProbe(Arc<AtomicUsize>);

    impl Clone for CloneProbe {
        fn clone(&self) -> Self {
            self.0.fetch_add(1, Ordering::Relaxed);
            Self(Arc::clone(&self.0))
        }
    }

    #[test]
    fn untouched_classes_are_not_cloned_by_atomic_sparse_observation() {
        let clones = Arc::new(AtomicUsize::new(0));
        let mut base = BTreeMap::new();
        for id in 0..8192i64 {
            base.insert(
                vec![kernel_semantics::CanonicalEqKey::I64(id)],
                CloneProbe(Arc::clone(&clones)),
            );
        }
        let key = vec![kernel_semantics::CanonicalEqKey::I64(4096)];
        let other = vec![kernel_semantics::CanonicalEqKey::I64(4095)];
        let mut staged = NativeWatchOverlay946::default();
        staged.edit(&base, key.clone(), |_| Ok(())).unwrap();
        assert_eq!(clones.load(Ordering::Relaxed), 1);
        assert_eq!(staged.changes.len(), 1);
        drop(staged);
        assert!(base.contains_key(&key));
        assert_eq!(clones.load(Ordering::Relaxed), 1);
        let mut staged = NativeWatchOverlay946::default();
        staged
            .edit(&base, key.clone(), |slot| {
                *slot = None;
                Ok(())
            })
            .unwrap();
        staged.commit(&mut base);
        assert_eq!(clones.load(Ordering::Relaxed), 2);
        assert!(!base.contains_key(&key));
        assert!(base.contains_key(&other));
        assert_eq!(base.len(), 8191);
    }

    #[test]
    fn exact_physical_index_keeps_constant_size_support_for_duplicate_rows() {
        let mut support = NativePhysicalSupports946 {
            rows: BTreeMap::new(),
        };
        let row = vec![crate::Value::Text("Same".to_string()), crate::Value::I64(1)];
        for _ in 0..10_000 {
            support.bootstrap(row.clone()).unwrap();
        }
        assert_eq!(support.rows.len(), 1);
        let mut staged = NativeWatchOverlay946::default();
        support.stage_change(&mut staged, &row, false).unwrap();
        assert_eq!(staged.changes.len(), 1);
        assert_eq!(
            staged.changes.values().next().unwrap().as_ref().unwrap().1,
            9999
        );
        assert_eq!(support.rows.values().next().unwrap().1, 10_000);
        staged.commit(&mut support.rows);
        assert_eq!(support.rows.values().next().unwrap().1, 9999);
        let distinct = vec![crate::Value::Text("same".to_string()), crate::Value::I64(1)];
        assert!(
            support
                .stage_change(&mut NativeWatchOverlay946::default(), &distinct, false)
                .is_err()
        );
        assert_eq!(support.rows.len(), 1);
    }
}

#[cfg(test)]
mod cont949_join_atomicity {
    use super::*;
    use crate::{
        Database, EquivalenceId, ExactRelationMutation, Permission, PermissionSet,
        PrimitiveEquivalence, PrincipalId, RelationId, RelationSchema, Schema, Session, Storage,
        TransactionId, Type, Value,
    };

    #[test]
    fn transformed_join_overlay_remains_atomic_across_failed_causal_page() {
        for storage in [Storage::Directory, Storage::SingleFile] {
            let path = std::env::temp_dir().join(format!(
                "cfmd-cont949-join-atomicity-{}-{storage:?}",
                std::process::id()
            ));
            let left = RelationId::new(949_201);
            let right = RelationId::new(949_202);
            let equality = EquivalenceId::new(949_203);
            let schema = Schema::builder()
                .equivalence(equality, PrimitiveEquivalence::I64Exact)
                .relation(RelationSchema::bag(
                    left,
                    [Type::i64(), Type::i64()],
                    [equality, equality],
                ))
                .relation(RelationSchema::bag(
                    right,
                    [Type::i64(), Type::i64()],
                    [equality, equality],
                ))
                .build()
                .unwrap();
            let db = Database::<kernel_revision::RowlessRevisionCandidate>::builder(&path)
                .storage(storage)
                .schema(schema)
                .create()
                .unwrap();
            let session = Session::new(
                PrincipalId::new(949),
                PermissionSet::new()
                    .with(Permission::ModelRead)
                    .with(Permission::ReadRelation(left))
                    .with(Permission::ReadRelation(right))
                    .with(Permission::Watch),
            );
            let query = Query::scan(left)
                .join_eq(Query::scan(right), 0, 0, equality)
                .filter_eq(3, Value::I64(9), equality)
                .project(vec![0]);
            let mut watch = NativeQueryWatch529::new(db.session(session), query.clone()).unwrap();
            assert!(watch.join_output949.is_some());
            let anchor = watch.cursor_revision;
            for i in 0..145_u128 {
                let relation = if i % 2 == 0 { left } else { right };
                let row = vec![
                    Value::I64((i % 5) as i64),
                    Value::I64(if relation == left { i as i64 } else { 9 }),
                ];
                let epoch = db.source_epoch466().unwrap();
                db.commit_exact_source_native466(
                    TransactionId::new(949_200_000 + i),
                    &epoch,
                    &[ExactRelationMutation {
                        relation,
                        inserted: vec![row],
                        removed: Vec::new(),
                    }],
                )
                .unwrap();
            }
            watch.coalesced_fault_after935 = Some(70);
            assert!(watch.try_recv().is_err());
            assert_eq!(watch.cursor_revision, anchor);
            assert!(watch.pending_transitions933.is_empty());
            let state = watch.join_state948.as_ref().unwrap();
            assert!(state.left.is_empty() && state.right.is_empty());
            watch.coalesced_fault_after935 = None;
            let expected = db.snapshot().unwrap().execute(&query).unwrap();
            let event = watch.try_recv().unwrap().unwrap();
            assert!(
                NativeQueryWatch529::bag_rows_equivalent945(
                    &watch.join_output949.as_ref().unwrap().equalities,
                    event.inserted(),
                    expected.rows()
                )
                .unwrap()
            );
            assert!(event.removed().is_empty());
            assert!(watch.try_recv().unwrap().is_none());
            drop(watch);
            drop(db);
            match storage {
                Storage::Directory => std::fs::remove_dir_all(&path).unwrap(),
                Storage::SingleFile => std::fs::remove_file(&path).unwrap(),
                _ => unreachable!(),
            }
        }
    }
}
