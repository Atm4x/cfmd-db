use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
};

use cfmd_runtime::{
    ExactRelationMutation, NativeQueryWatch529, RevisionId, SessionDatabase, TransactionId,
    WatchAuthorization, WatchCancellation,
};

use crate::{
    HistoryEntryDto, OpenWatchRequest, OpenWatchResponse, ProtocolError, ProtocolErrorCode,
    QueryRequest, QueryResponse, Result, Row, SnapshotTarget, SubscriptionId, WatchEventDto,
    WatchStatusDto,
};

pub const PROTOCOL_VERSION: u16 = 2;

/// Transport-neutral durable idempotency namespace selected by the caller.
///
/// This is not a protocol-local transaction identity: hosted/binding requests lower it into the
/// same runtime `TransactionId` authority used by local Rust transactions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct IdempotencyKey(u128);

impl IdempotencyKey {
    #[must_use]
    pub const fn new(raw: u128) -> Self {
        Self(raw)
    }

    #[must_use]
    pub const fn raw(self) -> u128 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SemanticRevision {
    pub schema: u64,
    pub environment: u64,
}

impl SemanticRevision {
    #[must_use]
    pub const fn new(schema: u64, environment: u64) -> Self {
        Self {
            schema,
            environment,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProtocolLimits {
    pub max_query_nodes: usize,
    pub max_query_depth: usize,
    pub max_mutations: usize,
    pub max_rows_per_commit: usize,
    pub max_row_width: usize,
    pub max_value_nodes: usize,
    pub max_watch_subscriptions: usize,
}

impl Default for ProtocolLimits {
    fn default() -> Self {
        Self {
            max_query_nodes: 4_096,
            max_query_depth: 128,
            max_mutations: 1_024,
            max_rows_per_commit: 100_000,
            max_row_width: 1_024,
            max_value_nodes: 1_000_000,
            max_watch_subscriptions: 1_024,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelationMutation {
    pub relation: u128,
    pub inserted: Vec<Row>,
    pub removed: Vec<Row>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitRequest {
    pub base_revision: u64,
    pub formation_semantic_revision: SemanticRevision,
    pub idempotency_key: IdempotencyKey,
    pub mutations: Vec<RelationMutation>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommitResponse {
    Committed { revision: u64 },
    AlreadySatisfied { revision: u64 },
    AlreadyCommitted { revision: u64 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HostedRequest {
    CurrentRevision,
    Query(QueryRequest),
    History { target: SnapshotTarget },
    Commit(CommitRequest),
    OpenWatch(OpenWatchRequest),
    NextWatch { subscription: SubscriptionId },
    WatchStatus { subscription: SubscriptionId },
    CancelWatch { subscription: SubscriptionId },
    CloseWatch { subscription: SubscriptionId },
    CloseSession,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HostedResponse {
    CurrentRevision {
        revision: u64,
    },
    Query(QueryResponse),
    History {
        anchor_revision: u64,
        entries: Vec<HistoryEntryDto>,
    },
    Commit(CommitResponse),
    WatchOpened(OpenWatchResponse),
    WatchEvent(WatchEventDto),
    WatchStatus {
        subscription: SubscriptionId,
        status: WatchStatusDto,
    },
    WatchCancelled {
        subscription: SubscriptionId,
    },
    WatchClosed {
        subscription: SubscriptionId,
    },
    SessionClosed,
}

#[derive(Debug)]
struct NativeSubscription {
    watch: Mutex<NativeQueryWatch529>,
    cancellation: WatchCancellation,
    authorization: WatchAuthorization,
}

#[derive(Debug, Default)]
struct SubscriptionRegistryState {
    closed: bool,
    watches: BTreeMap<SubscriptionId, Arc<NativeSubscription>>,
}

#[derive(Debug, Default)]
struct SubscriptionRegistry {
    inner: Mutex<SubscriptionRegistryState>,
}

impl SubscriptionRegistry {
    fn new() -> Self {
        Self::default()
    }

    fn cancel_all(&self) -> Result<()> {
        let state = self.inner.lock().map_err(|_| protocol_internal())?;
        if state.closed {
            return Err(session_closed());
        }
        for subscription in state.watches.values() {
            subscription.cancellation.cancel();
        }
        Ok(())
    }

    fn reauthorize_all(&self) -> Result<()> {
        let state = self.inner.lock().map_err(|_| protocol_internal())?;
        if state.closed {
            return Err(session_closed());
        }
        for subscription in state.watches.values() {
            if subscription.authorization.reauthorize().is_err() {
                subscription.cancellation.cancel();
            }
        }
        Ok(())
    }

    fn register(&self, watch: NativeQueryWatch529, limit: usize) -> Result<SubscriptionId> {
        let mut state = self.inner.lock().map_err(|_| protocol_internal())?;
        if state.closed {
            return Err(session_closed());
        }
        if state.watches.len() >= limit {
            return Err(ProtocolError::new(
                ProtocolErrorCode::ResourceLimit,
                "native hosted watch subscription limit exceeded",
            ));
        }
        let id = SubscriptionId::new(watch.subscription_id().raw());
        state.watches.insert(
            id,
            Arc::new(NativeSubscription {
                cancellation: watch.cancellation(),
                authorization: watch.authorization(),
                watch: Mutex::new(watch),
            }),
        );
        Ok(id)
    }

    fn subscription(&self, id: SubscriptionId) -> Result<Arc<NativeSubscription>> {
        let state = self.inner.lock().map_err(|_| protocol_internal())?;
        if state.closed {
            return Err(session_closed());
        }
        state
            .watches
            .get(&id)
            .cloned()
            .ok_or_else(|| unknown_subscription(id))
    }

    fn remove(&self, id: SubscriptionId) -> Result<()> {
        let mut state = self.inner.lock().map_err(|_| protocol_internal())?;
        let subscription = state
            .watches
            .remove(&id)
            .ok_or_else(|| unknown_subscription(id))?;
        subscription.cancellation.cancel();
        Ok(())
    }

    fn close(&self) -> Result<()> {
        let mut state = self.inner.lock().map_err(|_| protocol_internal())?;
        state.closed = true;
        for subscription in state.watches.values() {
            subscription.cancellation.cancel();
        }
        state.watches.clear();
        Ok(())
    }

    fn is_closed(&self) -> Result<bool> {
        Ok(self.inner.lock().map_err(|_| protocol_internal())?.closed)
    }
}

#[derive(Debug, Clone)]
pub struct HostedSession {
    database: SessionDatabase<kernel_revision::RowlessRevisionCandidate>,
    limits: ProtocolLimits,
    subscriptions: Arc<SubscriptionRegistry>,
}

impl HostedSession {
    #[must_use]
    pub const fn protocol_version() -> u16 {
        PROTOCOL_VERSION
    }

    #[must_use]
    pub fn principal(&self) -> cfmd_runtime::PrincipalId {
        self.database.session().principal()
    }

    pub fn permissions(&self) -> cfmd_runtime::Result<cfmd_runtime::PermissionSet> {
        self.database
            .session()
            .snapshot()
            .map(|snapshot| snapshot.permissions().clone())
    }

    #[must_use]
    pub fn new(database: SessionDatabase<kernel_revision::RowlessRevisionCandidate>) -> Self {
        Self {
            database,
            limits: ProtocolLimits::default(),
            subscriptions: Arc::new(SubscriptionRegistry::new()),
        }
    }

    #[must_use]
    pub fn with_limits(
        database: SessionDatabase<kernel_revision::RowlessRevisionCandidate>,
        limits: ProtocolLimits,
    ) -> Self {
        Self {
            database,
            limits,
            subscriptions: Arc::new(SubscriptionRegistry::new()),
        }
    }

    #[must_use]
    pub const fn limits(&self) -> ProtocolLimits {
        self.limits
    }

    pub fn cancel_all_watches(&self) -> Result<()> {
        self.subscriptions.cancel_all()
    }

    pub fn reauthorize_watches(&self) -> Result<()> {
        self.subscriptions.reauthorize_all()
    }

    pub fn close(&self) -> Result<()> {
        self.subscriptions.close()
    }

    pub fn is_closed(&self) -> Result<bool> {
        self.subscriptions.is_closed()
    }

    pub fn execute(&self, request: HostedRequest) -> Result<HostedResponse> {
        if matches!(request, HostedRequest::CloseSession) {
            self.close()?;
            return Ok(HostedResponse::SessionClosed);
        }
        if self.is_closed()? {
            return Err(session_closed());
        }
        match request {
            HostedRequest::CurrentRevision => self.current_revision(),
            HostedRequest::Query(request) => self.query(request).map(HostedResponse::Query),
            HostedRequest::History { target } => self.history(target),
            HostedRequest::Commit(request) => self.commit(request).map(HostedResponse::Commit),
            HostedRequest::OpenWatch(request) => {
                self.open_watch(request).map(HostedResponse::WatchOpened)
            }
            HostedRequest::NextWatch { subscription } => self
                .next_watch(subscription)
                .map(HostedResponse::WatchEvent),
            HostedRequest::WatchStatus { subscription } => {
                self.watch_status(subscription)
                    .map(|status| HostedResponse::WatchStatus {
                        subscription,
                        status,
                    })
            }
            HostedRequest::CancelWatch { subscription } => {
                self.cancel_watch(subscription)?;
                Ok(HostedResponse::WatchCancelled { subscription })
            }
            HostedRequest::CloseWatch { subscription } => {
                self.close_watch(subscription)?;
                Ok(HostedResponse::WatchClosed { subscription })
            }
            HostedRequest::CloseSession => unreachable!("handled before session-open check"),
        }
    }

    fn current_revision(&self) -> Result<HostedResponse> {
        Ok(HostedResponse::CurrentRevision {
            revision: self.database.current_revision()?.raw(),
        })
    }

    fn context(
        &self,
        target: SnapshotTarget,
    ) -> Result<cfmd_runtime::ReadContext<kernel_revision::RowlessRevisionCandidate>> {
        let current = self.database.snapshot()?;
        match target {
            SnapshotTarget::Head => Ok(current),
            SnapshotTarget::ContractHead { schema_revision }
                if schema_revision == current.schema_revision() =>
            {
                Ok(current)
            }
            SnapshotTarget::ContractHead { schema_revision } => {
                Ok(current.bridge_to_schema_revision530(schema_revision)?)
            }
            SnapshotTarget::Revision(_) => Err(ProtocolError::new(
                ProtocolErrorCode::ContractNotRepresentable,
                "historical worlds use the detached read-only context",
            )),
        }
    }

    fn query(&self, request: QueryRequest) -> Result<QueryResponse> {
        validate_query(&request.query, self.limits)?;
        let query = request.query.into_runtime();
        if let SnapshotTarget::Revision(revision) = request.target {
            let context = self.database.snapshot()?;
            let target = RevisionId::new(revision);
            let result = context.query_at(target, &query)?;
            return Ok(QueryResponse::from_runtime(target, result));
        }
        let context = self.context(request.target)?;
        let revision = context.revision();
        let result = context.execute(&query)?;
        Ok(QueryResponse::from_runtime(revision, result))
    }

    fn history(&self, target: SnapshotTarget) -> Result<HostedResponse> {
        self.database
            .session()
            .require(cfmd_runtime::Permission::HistoryRead)?;
        let history = match target {
            SnapshotTarget::Revision(revision) => {
                self.database.at(RevisionId::new(revision))?.history()?
            }
            _ => self.context(target)?.native_history528()?,
        };
        Ok(HostedResponse::History {
            anchor_revision: history.revision().raw(),
            entries: history
                .entries()
                .iter()
                .map(HistoryEntryDto::from)
                .collect(),
        })
    }

    fn open_watch(&self, request: OpenWatchRequest) -> Result<OpenWatchResponse> {
        validate_query(&request.query, self.limits)?;
        self.database
            .session()
            .require(cfmd_runtime::Permission::Watch)?;
        let context = self.context(request.target)?;
        let query = context.hosted_bridged_query530(&request.query.into_runtime())?;
        let watch = NativeQueryWatch529::new(self.database.clone(), query)?;
        let initial = QueryResponse::from_runtime(watch.status_revision(), watch.initial().clone());
        let subscription = self
            .subscriptions
            .register(watch, self.limits.max_watch_subscriptions)?;
        Ok(OpenWatchResponse {
            subscription,
            initial,
        })
    }

    fn next_watch(&self, subscription: SubscriptionId) -> Result<WatchEventDto> {
        let subscription_state = self.subscriptions.subscription(subscription)?;
        let mut watch = subscription_state
            .watch
            .lock()
            .map_err(|_| protocol_internal())?;
        let event = watch.recv()?;
        Ok(WatchEventDto::from_runtime(subscription, &event))
    }

    fn watch_status(&self, subscription: SubscriptionId) -> Result<WatchStatusDto> {
        let subscription_state = self.subscriptions.subscription(subscription)?;
        let watch = subscription_state.watch.try_lock().map_err(|_| {
            ProtocolError::new(
                ProtocolErrorCode::InvalidRequest,
                "native watch already has an active consumer",
            )
        })?;
        Ok(watch.status()?.into())
    }

    fn cancel_watch(&self, subscription: SubscriptionId) -> Result<()> {
        let state = self.subscriptions.subscription(subscription)?;
        state.cancellation.cancel();
        Ok(())
    }

    fn close_watch(&self, subscription: SubscriptionId) -> Result<()> {
        self.subscriptions.remove(subscription)
    }

    fn commit(&self, request: CommitRequest) -> Result<CommitResponse> {
        validate_commit(&request, self.limits)?;
        if request.mutations.is_empty() {
            return Err(ProtocolError::new(
                ProtocolErrorCode::InvalidRequest,
                "commit requires at least one relation mutation",
            ));
        }
        let transaction_id = TransactionId::new(request.idempotency_key.raw());
        let mutations = request
            .mutations
            .into_iter()
            .map(|mutation| ExactRelationMutation {
                relation: cfmd_runtime::RelationId::new(mutation.relation),
                inserted: mutation
                    .inserted
                    .into_iter()
                    .map(|row| row.into_iter().map(Into::into).collect())
                    .collect(),
                removed: mutation
                    .removed
                    .into_iter()
                    .map(|row| row.into_iter().map(Into::into).collect())
                    .collect(),
            })
            .collect::<Vec<_>>();
        let outcome = self.database.commit_exact_relation_intent(
            RevisionId::new(request.base_revision),
            request.formation_semantic_revision.schema,
            request.formation_semantic_revision.environment,
            transaction_id,
            &mutations,
        )?;
        Ok(match outcome {
            cfmd_runtime::CommitOutcome::Committed { revision } => CommitResponse::Committed {
                revision: revision.raw(),
            },
            cfmd_runtime::CommitOutcome::AlreadySatisfied { revision } => {
                CommitResponse::AlreadySatisfied {
                    revision: revision.raw(),
                }
            }
            cfmd_runtime::CommitOutcome::AlreadyCommitted { revision } => {
                CommitResponse::AlreadyCommitted {
                    revision: revision.raw(),
                }
            }
        })
    }
}

fn unknown_subscription(id: SubscriptionId) -> ProtocolError {
    ProtocolError::new(
        ProtocolErrorCode::NotFound,
        format!("watch subscription {} does not exist", id.raw()),
    )
}

fn session_closed() -> ProtocolError {
    ProtocolError::new(ProtocolErrorCode::SessionClosed, "hosted session is closed")
}

fn protocol_internal() -> ProtocolError {
    ProtocolError::new(ProtocolErrorCode::Internal, "internal protocol state error")
}

fn validate_query(query: &crate::ProtocolQuery, limits: ProtocolLimits) -> Result<()> {
    let mut stack = vec![(query, 1_usize)];
    let mut nodes = 0_usize;
    let mut value_nodes = 0_usize;
    while let Some((node, depth)) = stack.pop() {
        nodes = nodes.saturating_add(1);
        if nodes > limits.max_query_nodes || depth > limits.max_query_depth {
            return Err(ProtocolError::new(
                ProtocolErrorCode::ResourceLimit,
                "query exceeds protocol complexity limit",
            ));
        }
        match node {
            crate::ProtocolQuery::Scan { .. } => {}
            crate::ProtocolQuery::FilterEq { input, value, .. } => {
                value_nodes = value_nodes.saturating_add(count_value_nodes(
                    value,
                    limits.max_value_nodes.saturating_sub(value_nodes),
                )?);
                stack.push((input, depth + 1));
            }
            crate::ProtocolQuery::Project { input, .. }
            | crate::ProtocolQuery::GroupCount { input, .. }
            | crate::ProtocolQuery::Distinct { input, .. }
            | crate::ProtocolQuery::TopKWithTies { input, .. } => stack.push((input, depth + 1)),
            crate::ProtocolQuery::JoinEq { left, right, .. }
            | crate::ProtocolQuery::Difference { left, right }
            | crate::ProtocolQuery::AntiJoin { left, right, .. } => {
                stack.push((left, depth + 1));
                stack.push((right, depth + 1));
            }
        }
    }
    Ok(())
}

fn validate_commit(request: &CommitRequest, limits: ProtocolLimits) -> Result<()> {
    if request.mutations.is_empty() {
        return Err(ProtocolError::new(
            ProtocolErrorCode::InvalidRequest,
            "commit requires at least one relation mutation",
        ));
    }
    if request.mutations.len() > limits.max_mutations {
        return Err(ProtocolError::new(
            ProtocolErrorCode::ResourceLimit,
            "commit exceeds mutation limit",
        ));
    }
    let mut rows = 0_usize;
    let mut value_nodes = 0_usize;
    for mutation in &request.mutations {
        rows = rows
            .saturating_add(mutation.inserted.len())
            .saturating_add(mutation.removed.len());
        if rows > limits.max_rows_per_commit {
            return Err(ProtocolError::new(
                ProtocolErrorCode::ResourceLimit,
                "commit exceeds row limit",
            ));
        }
        for row in mutation.inserted.iter().chain(&mutation.removed) {
            if row.len() > limits.max_row_width {
                return Err(ProtocolError::new(
                    ProtocolErrorCode::ResourceLimit,
                    "row exceeds protocol width limit",
                ));
            }
            for value in row {
                value_nodes = value_nodes.saturating_add(count_value_nodes(
                    value,
                    limits.max_value_nodes.saturating_sub(value_nodes),
                )?);
                if value_nodes > limits.max_value_nodes {
                    return Err(ProtocolError::new(
                        ProtocolErrorCode::ResourceLimit,
                        "commit exceeds value complexity limit",
                    ));
                }
            }
        }
    }
    Ok(())
}

fn count_value_nodes(value: &crate::ProtocolValue, remaining: usize) -> Result<usize> {
    let mut stack = vec![value];
    let mut count = 0_usize;
    while let Some(value) = stack.pop() {
        count = count.saturating_add(1);
        if count > remaining {
            return Err(ProtocolError::new(
                ProtocolErrorCode::ResourceLimit,
                "value exceeds protocol complexity limit",
            ));
        }
        match value {
            crate::ProtocolValue::Product(values) => stack.extend(values.values()),
            crate::ProtocolValue::Option(Some(value))
            | crate::ProtocolValue::Variant { value, .. } => stack.push(value),
            crate::ProtocolValue::Seq(values)
            | crate::ProtocolValue::Set {
                elements: values, ..
            } => stack.extend(values),
            crate::ProtocolValue::Bag { entries, .. } => {
                stack.extend(entries.iter().map(|(value, _)| value));
            }
            crate::ProtocolValue::Map { entries, .. } => {
                for (key, value) in entries {
                    stack.push(key);
                    stack.push(value);
                }
            }
            crate::ProtocolValue::Unit
            | crate::ProtocolValue::Bool(_)
            | crate::ProtocolValue::I64(_)
            | crate::ProtocolValue::F64Bits(_)
            | crate::ProtocolValue::Text(_)
            | crate::ProtocolValue::LiveEntityRef(_)
            | crate::ProtocolValue::HistoricalEntityRef(_)
            | crate::ProtocolValue::Option(None) => {}
        }
    }
    Ok(count)
}
