use std::{
    collections::VecDeque,
    sync::{
        Arc, Mutex as StdMutex,
        atomic::{AtomicU64, Ordering},
    },
};

use cfmd::__private::TransactionId;
use cfmd::dynamic::{RowCodec, WatchEvent};
use cfmd::{
    CfmdEntity, CfmdSchema, CommitOutcome, Database, EntitySet, ErrorDiagnosticExt,
    ExactRelationMutation, Id, NativeQueryWatch529, Object, OwnedMany, Permission, PermissionSet,
    PrincipalId, Ref, Schema, Session,
    dynamic::{
        EquivalenceId, PrimitiveEquivalence, Query, RelationId, RelationSchema, Type, Value,
    },
};
use pyo3::{
    exceptions::{PyException, PyRuntimeError},
    prelude::*,
};
use tokio::sync::{Mutex, Notify, OwnedMutexGuard};

const LEFT_RELATION: RelationId = RelationId::new(99_100);
const RIGHT_RELATION: RelationId = RelationId::new(99_101);
const LEFT_EQUIVALENCE: EquivalenceId = EquivalenceId::new(99_110);
const RIGHT_EQUIVALENCE: EquivalenceId = EquivalenceId::new(99_111);
static NEXT_TRANSACTION: AtomicU64 = AtomicU64::new(100_000);
static NEXT_WATCH_TURN: AtomicU64 = AtomicU64::new(1);

#[derive(Default)]
struct WatchTurnQueue {
    pending: StdMutex<VecDeque<u64>>,
    readiness: Notify,
}

struct WatchTurn {
    id: u64,
    queue: Arc<WatchTurnQueue>,
}

impl WatchTurn {
    fn reserve(queue: Arc<WatchTurnQueue>) -> Self {
        let id = NEXT_WATCH_TURN.fetch_add(1, Ordering::Relaxed);
        queue
            .pending
            .lock()
            .expect("watch turn queue poisoned")
            .push_back(id);
        Self { id, queue }
    }

    fn is_front(&self) -> bool {
        self.queue
            .pending
            .lock()
            .expect("watch turn queue poisoned")
            .front()
            .copied()
            == Some(self.id)
    }

    async fn wait_front(&self) {
        loop {
            let notified = self.queue.readiness.notified();
            tokio::pin!(notified);
            notified.as_mut().enable();
            if self.is_front() {
                return;
            }
            notified.await;
        }
    }
}

impl Drop for WatchTurn {
    fn drop(&mut self) {
        let mut queue = self
            .queue
            .pending
            .lock()
            .expect("watch turn queue poisoned");
        if let Some(index) = queue.iter().position(|id| *id == self.id) {
            queue.remove(index);
        }
        drop(queue);
        self.queue.readiness.notify_waiters();
    }
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "probe.todo")]
struct Todo {
    #[cfmd(id)]
    id: Id<Todo>,
    title: String,
    done: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "probe.user")]
struct User {
    #[cfmd(id)]
    id: Id<User>,
    name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "probe.task")]
struct Task {
    #[cfmd(id)]
    id: Id<Task>,
    title: String,
    owner: Ref<User>,
    reviewer: Option<Ref<User>>,
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "probe.owner")]
struct Owner {
    #[cfmd(id)]
    id: Id<Owner>,
    name: String,
    #[cfmd(orphan = "delete")]
    assets: OwnedMany<Asset>,
}

#[derive(Debug, Clone, PartialEq, Eq, CfmdEntity)]
#[cfmd(key = "probe.asset")]
struct Asset {
    #[cfmd(id)]
    id: Id<Asset>,
    label: String,
}

#[pyclass(frozen, skip_from_py_object, name = "CommitOutcome")]
#[derive(Debug, Clone, PartialEq, Eq)]
struct PyCommitOutcome {
    #[pyo3(get)]
    status: &'static str,
    #[pyo3(get)]
    revision: u64,
}

impl From<CommitOutcome> for PyCommitOutcome {
    fn from(outcome: CommitOutcome) -> Self {
        match outcome {
            CommitOutcome::Committed { revision } => Self {
                status: "Committed",
                revision: revision.raw(),
            },
            CommitOutcome::AlreadySatisfied { revision } => Self {
                status: "AlreadySatisfied",
                revision: revision.raw(),
            },
            CommitOutcome::AlreadyCommitted { revision } => Self {
                status: "AlreadyCommitted",
                revision: revision.raw(),
            },
        }
    }
}

#[pymethods]
impl PyCommitOutcome {
    fn __repr__(&self) -> String {
        format!(
            "CommitOutcome(status='{}', revision={})",
            self.status, self.revision
        )
    }
}

#[pyclass(extends=PyException, name = "CfmdError")]
#[derive(Debug)]
struct PyCfmdError {
    #[pyo3(get)]
    code: String,
    #[pyo3(get)]
    message: String,
}

#[pymethods]
impl PyCfmdError {
    #[new]
    fn new(code: String, message: String) -> Self {
        Self { code, message }
    }

    fn __str__(&self) -> &str {
        &self.message
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "Result::map_err owns the facade error; the Python translation consumes that boundary value."
)]
fn runtime_error(error: cfmd::Error) -> PyErr {
    let diagnostic = error.diagnostic();
    PyErr::new::<PyCfmdError, _>((
        diagnostic.code().as_str().to_owned(),
        diagnostic.message().to_owned(),
    ))
}

fn relation(side: &str) -> PyResult<RelationId> {
    match side {
        "left" => Ok(LEFT_RELATION),
        "right" => Ok(RIGHT_RELATION),
        other => Err(PyRuntimeError::new_err(format!(
            "unknown probe relation {other:?}; expected 'left' or 'right'"
        ))),
    }
}

type EventTuple = (u64, u64, Vec<i64>, Vec<i64>);
type TodoTuple = (u128, String, bool);
type TodoEventTuple = (u64, u64, Vec<TodoTuple>, Vec<TodoTuple>);

fn event_tuple(event: &cfmd::dynamic::WatchEvent) -> PyResult<EventTuple> {
    fn rows(rows: &[Vec<Value>]) -> PyResult<Vec<i64>> {
        rows.iter()
            .map(|row| match row.as_slice() {
                [Value::I64(value)] => Ok(*value),
                _ => Err(PyRuntimeError::new_err(
                    "probe watch received a non-I64 row",
                )),
            })
            .collect()
    }

    Ok((
        event.source_revision().raw(),
        event.target_revision().raw(),
        rows(event.inserted())?,
        rows(event.removed())?,
    ))
}

fn todo_tuple(todo: &Todo) -> TodoTuple {
    (todo.id.raw(), todo.title.clone(), todo.done)
}

fn todo_event_tuple(event: &WatchEvent, done: Option<bool>) -> PyResult<TodoEventTuple> {
    fn rows(rows: &[Vec<Value>], done: Option<bool>) -> PyResult<Vec<TodoTuple>> {
        rows.iter()
            .map(|row| Todo::from_row(row).map_err(runtime_error))
            .collect::<PyResult<Vec<_>>>()
            .map(|values| {
                values
                    .into_iter()
                    .filter(|value| done.is_none_or(|filter| value.done == filter))
                    .map(|value| todo_tuple(&value))
                    .collect()
            })
    }
    Ok((
        event.source_revision().raw(),
        event.target_revision().raw(),
        rows(event.inserted(), done)?,
        rows(event.removed(), done)?,
    ))
}

#[pyclass]
struct TaskifiedAwaitable {
    inner: Py<PyAny>,
}

#[pymethods]
impl TaskifiedAwaitable {
    fn __await__<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        self.inner.bind(py).call_method0("__await__")
    }
}

fn taskify<'py>(py: Python<'py>, future: Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
    let wrapper = Py::new(
        py,
        TaskifiedAwaitable {
            inner: future.unbind(),
        },
    )?;
    py.import("asyncio")?
        .getattr("ensure_future")?
        .call1((wrapper,))
}

struct PendingDelivery {
    event: Option<EventTuple>,
    replay: Arc<StdMutex<VecDeque<EventTuple>>>,
    guard: Option<OwnedMutexGuard<NativeQueryWatch529>>,
}

impl PendingDelivery {
    fn new(
        event: EventTuple,
        replay: Arc<StdMutex<VecDeque<EventTuple>>>,
        guard: OwnedMutexGuard<NativeQueryWatch529>,
    ) -> Self {
        Self {
            event: Some(event),
            replay,
            guard: Some(guard),
        }
    }
}

impl Drop for PendingDelivery {
    fn drop(&mut self) {
        if let Some(event) = self.event.take() {
            self.replay
                .lock()
                .expect("Python probe replay mutex poisoned")
                .push_front(event);
        }
        self.guard.take();
    }
}

impl<'py> IntoPyObject<'py> for PendingDelivery {
    type Target = PyAny;
    type Output = Bound<'py, PyAny>;
    type Error = PyErr;

    fn into_pyobject(mut self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
        let event = self
            .event
            .take()
            .expect("pending Python watch delivery already consumed");
        let output = event.into_pyobject(py)?.into_any();
        self.guard.take();
        Ok(output)
    }
}

struct PendingTodoDelivery {
    event: Option<TodoEventTuple>,
    replay: Arc<StdMutex<VecDeque<TodoEventTuple>>>,
    guard: Option<OwnedMutexGuard<NativeQueryWatch529>>,
}

impl PendingTodoDelivery {
    fn new(
        event: TodoEventTuple,
        replay: Arc<StdMutex<VecDeque<TodoEventTuple>>>,
        guard: OwnedMutexGuard<NativeQueryWatch529>,
    ) -> Self {
        Self {
            event: Some(event),
            replay,
            guard: Some(guard),
        }
    }
}

impl Drop for PendingTodoDelivery {
    fn drop(&mut self) {
        if let Some(event) = self.event.take() {
            self.replay
                .lock()
                .expect("Python probe todo replay mutex poisoned")
                .push_front(event);
        }
        self.guard.take();
    }
}

impl<'py> IntoPyObject<'py> for PendingTodoDelivery {
    type Target = PyAny;
    type Output = Bound<'py, PyAny>;
    type Error = PyErr;

    fn into_pyobject(mut self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
        let event = self
            .event
            .take()
            .expect("pending Python todo delivery already consumed");
        let output = event.into_pyobject(py)?.into_any();
        self.guard.take();
        Ok(output)
    }
}

#[derive(CfmdSchema)]
struct ProbeModel {
    todos: EntitySet<Todo>,
    users: EntitySet<User>,
    tasks: EntitySet<Task>,
    owners: EntitySet<Owner>,
    assets: EntitySet<Asset>,
}

fn next_transaction() -> TransactionId {
    TransactionId::new(u128::from(NEXT_TRANSACTION.fetch_add(1, Ordering::Relaxed)))
}

#[pyclass(name = "Database")]
struct ProbeDatabase {
    database: Database,
}

impl ProbeDatabase {
    fn context(&self) -> PyResult<cfmd::Context<ProbeModel>> {
        self.database.context::<ProbeModel>().map_err(runtime_error)
    }

    fn writable_context(&self) -> PyResult<cfmd::Context<ProbeModel>> {
        self.context()?
            .with_idempotency_key(next_transaction())
            .map_err(runtime_error)
    }

    fn native_watch(&self, query: Query, relation: RelationId) -> PyResult<NativeQueryWatch529> {
        let session = Session::new(
            PrincipalId::new(99_100),
            PermissionSet::new()
                .with(Permission::ReadRelation(relation))
                .with(Permission::Read)
                .with(Permission::ModelRead)
                .with(Permission::Watch),
        );
        NativeQueryWatch529::new(self.database.session(session), query).map_err(runtime_error)
    }
}

#[pymethods]
impl ProbeDatabase {
    #[new]
    fn new(path: &str) -> PyResult<Self> {
        let schema = Schema::builder()
            .equivalence(LEFT_EQUIVALENCE, PrimitiveEquivalence::I64Exact)
            .equivalence(RIGHT_EQUIVALENCE, PrimitiveEquivalence::I64Exact)
            .relation(RelationSchema::bag(
                LEFT_RELATION,
                [Type::i64()],
                [LEFT_EQUIVALENCE],
            ))
            .relation(RelationSchema::bag(
                RIGHT_RELATION,
                [Type::i64()],
                [RIGHT_EQUIVALENCE],
            ))
            .object::<Todo>()
            .object::<User>()
            .object::<Task>()
            .object::<Owner>()
            .object::<Asset>()
            .build()
            .map_err(runtime_error)?;
        let database = Database::builder(path)
            .schema(schema)
            .create()
            .map_err(runtime_error)?;
        Ok(Self { database })
    }

    fn insert(&self, side: &str, value: i64) -> PyResult<PyCommitOutcome> {
        let relation = relation(side)?;
        let epoch = self.database.source_epoch466().map_err(runtime_error)?;
        self.database
            .commit_exact_source_native466(
                next_transaction(),
                &epoch,
                &[ExactRelationMutation {
                    relation,
                    inserted: vec![vec![Value::I64(value)]],
                    removed: Vec::new(),
                }],
            )
            .map(Into::into)
            .map_err(runtime_error)
    }

    fn watch(&self, side: &str) -> PyResult<ProbeWatch> {
        let relation = relation(side)?;
        let watch = self.native_watch(Query::scan(relation), relation)?;
        Ok(ProbeWatch {
            watch: Arc::new(Mutex::new(watch)),
            replay: Arc::new(StdMutex::new(VecDeque::new())),
            turns: Arc::new(WatchTurnQueue::default()),
            keepalive: self.database.clone(),
        })
    }

    fn todo_insert(&self, id: u128, title: String, done: bool) -> PyResult<PyCommitOutcome> {
        let context = self.writable_context()?;
        context
            .add(Todo {
                id: Id::new(id),
                title,
                done,
            })
            .map_err(runtime_error)?;
        context.commit().map(Into::into).map_err(runtime_error)
    }

    fn todo_get(&self, id: u128) -> PyResult<Option<TodoTuple>> {
        let snapshot = self.database.snapshot().map_err(runtime_error)?;
        Ok(snapshot
            .objects::<Todo>()
            .map_err(runtime_error)?
            .get(Id::new(id))
            .map_err(runtime_error)?
            .map(|value| todo_tuple(value.value())))
    }

    fn todo_query_done(&self, done: bool) -> PyResult<Vec<TodoTuple>> {
        let snapshot = self.database.snapshot().map_err(runtime_error)?;
        let objects = snapshot.objects::<Todo>().map_err(runtime_error)?;
        Ok(objects
            .query()
            .map_err(runtime_error)?
            .where_(|todo| todo.done().eq(done))
            .all()
            .map_err(runtime_error)?
            .iter()
            .map(todo_tuple)
            .collect())
    }

    fn todo_update_title(&self, id: u128, title: &str) -> PyResult<PyCommitOutcome> {
        let context = self.writable_context()?;
        context
            .set(Id::<Todo>::new(id), |todo| todo.title(), title.to_owned())
            .map_err(runtime_error)?;
        context.commit().map(Into::into).map_err(runtime_error)
    }

    fn todo_set_done(&self, id: u128, done: bool) -> PyResult<PyCommitOutcome> {
        let context = self.writable_context()?;
        context
            .set(Id::<Todo>::new(id), |todo| todo.done(), done)
            .map_err(runtime_error)?;
        context.commit().map(Into::into).map_err(runtime_error)
    }

    fn todo_delete(&self, id: u128) -> PyResult<PyCommitOutcome> {
        let context = self.writable_context()?;
        context
            .remove_id::<Todo>(Id::new(id))
            .map_err(runtime_error)?;
        context.commit().map(Into::into).map_err(runtime_error)
    }

    fn todo_watch(&self, done: Option<bool>) -> PyResult<ProbeTodoWatch> {
        let watch = self.native_watch(Query::scan(Todo::relation_id()), Todo::relation_id())?;
        let initial = watch
            .initial()
            .rows()
            .iter()
            .map(|row| Todo::from_row(row).map_err(runtime_error))
            .collect::<PyResult<Vec<_>>>()?
            .into_iter()
            .filter(|todo| done.is_none_or(|d| todo.done == d))
            .map(|todo| todo_tuple(&todo))
            .collect();
        Ok(ProbeTodoWatch {
            watch: Arc::new(Mutex::new(watch)),
            replay: Arc::new(StdMutex::new(VecDeque::new())),
            initial,
            done,
            turns: Arc::new(WatchTurnQueue::default()),
            keepalive: self.database.clone(),
        })
    }

    fn user_insert(&self, id: u128, name: String) -> PyResult<PyCommitOutcome> {
        let context = self.writable_context()?;
        context
            .add(User {
                id: Id::new(id),
                name,
            })
            .map_err(runtime_error)?;
        context.commit().map(Into::into).map_err(runtime_error)
    }

    fn task_insert(&self, id: u128, title: String, owner_id: u128) -> PyResult<PyCommitOutcome> {
        let context = self.writable_context()?;
        context
            .add(Task {
                id: Id::new(id),
                title,
                owner: Ref::new(Id::new(owner_id)),
                reviewer: None,
            })
            .map_err(runtime_error)?;
        context.commit().map(Into::into).map_err(runtime_error)
    }

    fn task_titles_for_owner(&self, owner_name: &str) -> PyResult<Vec<String>> {
        let snapshot = self.database.snapshot().map_err(runtime_error)?;
        let tasks = snapshot
            .objects::<Task>()
            .map_err(runtime_error)?
            .query()
            .map_err(runtime_error)?
            .where_(|task| {
                task.owner()
                    .matches(|user| user.name().eq(owner_name.to_owned()))
            })
            .all()
            .map_err(runtime_error)?;
        Ok(tasks.into_iter().map(|task| task.title).collect())
    }

    fn owner_insert_with_asset(
        &self,
        owner_id: u128,
        owner_name: String,
        asset_id: u128,
        asset_label: String,
    ) -> PyResult<PyCommitOutcome> {
        let context = self.writable_context()?;
        context
            .add(Asset {
                id: Id::new(asset_id),
                label: asset_label,
            })
            .map_err(runtime_error)?;
        context
            .add(Owner::cfmd_new(
                Id::new(owner_id),
                owner_name,
                OwnedMany::empty(),
            ))
            .map_err(runtime_error)?;
        context
            .attach_newborn_owned(
                Id::<Owner>::new(owner_id),
                "assets",
                Id::<Asset>::new(asset_id),
            )
            .map_err(runtime_error)?;
        context.commit().map(Into::into).map_err(runtime_error)
    }

    fn owner_insert_empty(&self, owner_id: u128, owner_name: String) -> PyResult<PyCommitOutcome> {
        let context = self.writable_context()?;
        context
            .add(Owner::cfmd_new(
                Id::new(owner_id),
                owner_name,
                OwnedMany::empty(),
            ))
            .map_err(runtime_error)?;
        context.commit().map(Into::into).map_err(runtime_error)
    }

    fn owner_move_asset(
        &self,
        source: u128,
        target: u128,
        asset: u128,
    ) -> PyResult<PyCommitOutcome> {
        let patch = self
            .database
            .objects::<Owner>()
            .map_err(runtime_error)?
            .stage_owned_edge475::<Asset>(
                "assets",
                Id::new(asset),
                Some(Id::new(source)),
                Some(Id::new(target)),
            )
            .map_err(runtime_error)?;
        self.database
            .commit_source_owned_edge475(next_transaction(), patch)
            .map(Into::into)
            .map_err(runtime_error)
    }

    fn owner_asset_ids(&self, owner: u128) -> PyResult<Vec<u128>> {
        let owner = self
            .database
            .objects::<Owner>()
            .map_err(runtime_error)?
            .get(Id::new(owner))
            .map_err(runtime_error)?
            .ok_or_else(|| PyRuntimeError::new_err("owner not found"))?;
        Ok(owner
            .value()
            .assets
            .load()
            .map_err(runtime_error)?
            .iter()
            .map(|asset| asset.id.raw())
            .collect())
    }

    fn owner_detach_label_preview(
        &self,
        owner: u128,
        label: &str,
    ) -> PyResult<(usize, usize, u64)> {
        let owner = self
            .database
            .objects::<Owner>()
            .map_err(runtime_error)?
            .get(Id::new(owner))
            .map_err(runtime_error)?
            .ok_or_else(|| PyRuntimeError::new_err("owner not found"))?;
        let asset = owner
            .value()
            .assets
            .load()
            .map_err(runtime_error)?
            .into_iter()
            .find(|asset| asset.label == label)
            .ok_or_else(|| PyRuntimeError::new_err("owned asset not found"))?;
        let closure = self
            .database
            .objects::<Owner>()
            .map_err(runtime_error)?
            .stage_owned_orphan_closure476::<Asset>(
                "assets",
                asset.id,
                Id::new(owner.value().id.raw()),
            )
            .map_err(runtime_error)?;
        let preview = self
            .database
            .preview_source_owned_closure478(&closure)
            .map_err(runtime_error)?;
        let removed = preview.preview().removed_occurrences;
        let deleted = closure.deleted_objects();
        let result = self
            .database
            .commit_source_owned_closure476(next_transaction(), closure)
            .map_err(runtime_error)?;
        Ok((deleted, removed, PyCommitOutcome::from(result).revision))
    }

    fn asset_exists(&self, asset: u128) -> PyResult<bool> {
        Ok(self
            .database
            .objects::<Asset>()
            .map_err(runtime_error)?
            .get(Id::new(asset))
            .map_err(runtime_error)?
            .is_some())
    }

    fn history_len(&self) -> PyResult<usize> {
        Ok(self
            .database
            .snapshot()
            .map_err(runtime_error)?
            .native_history528()
            .map_err(runtime_error)?
            .entries()
            .len())
    }

    fn undo_latest(&self) -> PyResult<PyCommitOutcome> {
        let history = self.database.causal_history639().map_err(runtime_error)?;
        let mut head = history
            .entries()
            .iter()
            .filter(|entry| entry.target_revision() == history.revision());
        let selected = head
            .next()
            .filter(|_| head.next().is_none())
            .ok_or_else(|| PyRuntimeError::new_err("current HEAD has no unique native inverse"))?;
        self.database
            .commit_inverse(next_transaction(), selected.effect_id())
            .map(Into::into)
            .map_err(runtime_error)
    }

    #[staticmethod]
    fn persisted_todo(path: &str, id: u128) -> PyResult<Option<TodoTuple>> {
        let database = Database::open(path).map_err(runtime_error)?;
        Ok(database
            .objects::<Todo>()
            .map_err(runtime_error)?
            .get(Id::new(id))
            .map_err(runtime_error)?
            .map(|value| todo_tuple(value.value())))
    }
}

#[pyclass(name = "Watch")]
struct ProbeWatch {
    turns: Arc<WatchTurnQueue>,
    watch: Arc<Mutex<NativeQueryWatch529>>,
    replay: Arc<StdMutex<VecDeque<EventTuple>>>,
    keepalive: Database,
}

impl ProbeWatch {
    fn next_awaitable<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let watch = Arc::clone(&self.watch);
        let replay = Arc::clone(&self.replay);
        let keepalive = self.keepalive.clone();
        let turn = WatchTurn::reserve(Arc::clone(&self.turns));
        let future = pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let _keepalive = keepalive;
            turn.wait_front().await;
            let mut guard = watch.lock_owned().await;
            loop {
                if let Some(event) = replay
                    .lock()
                    .expect("Python probe replay mutex poisoned")
                    .pop_front()
                {
                    return Ok(PendingDelivery::new(event, replay.clone(), guard));
                }
                let event = guard
                    .next_exact_transition933()
                    .await
                    .map_err(runtime_error)?;
                return Ok(PendingDelivery::new(
                    event_tuple(&event)?,
                    replay.clone(),
                    guard,
                ));
            }
        })?;
        taskify(py, future)
    }
}

#[pymethods]
impl ProbeWatch {
    fn next<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        self.next_awaitable(py)
    }

    fn __aiter__(slf: PyRef<'_, Self>) -> PyRef<'_, Self> {
        slf
    }

    fn __anext__<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        self.next_awaitable(py)
    }
}

#[pyclass(name = "TodoWatch")]
struct ProbeTodoWatch {
    turns: Arc<WatchTurnQueue>,
    done: Option<bool>,
    watch: Arc<Mutex<NativeQueryWatch529>>,
    replay: Arc<StdMutex<VecDeque<TodoEventTuple>>>,
    initial: Vec<TodoTuple>,
    keepalive: Database,
}

impl ProbeTodoWatch {
    fn next_awaitable<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let watch = Arc::clone(&self.watch);
        let replay = Arc::clone(&self.replay);
        let keepalive = self.keepalive.clone();
        let done = self.done;
        let turn = WatchTurn::reserve(Arc::clone(&self.turns));
        let future = pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let _keepalive = keepalive;
            turn.wait_front().await;
            let mut guard = watch.lock_owned().await;
            loop {
                if let Some(event) = replay
                    .lock()
                    .expect("Python probe todo replay mutex poisoned")
                    .pop_front()
                {
                    return Ok(PendingTodoDelivery::new(event, replay.clone(), guard));
                }
                let event = guard
                    .next_exact_transition933()
                    .await
                    .map_err(runtime_error)?;
                let projected = todo_event_tuple(&event, done)?;
                if !projected.2.is_empty() || !projected.3.is_empty() {
                    return Ok(PendingTodoDelivery::new(projected, replay.clone(), guard));
                }
            }
        })?;
        taskify(py, future)
    }
}

#[pymethods]
impl ProbeTodoWatch {
    fn initial(&self) -> Vec<TodoTuple> {
        self.initial.clone()
    }

    fn next<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        self.next_awaitable(py)
    }

    fn __aiter__(slf: PyRef<'_, Self>) -> PyRef<'_, Self> {
        slf
    }

    fn __anext__<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        self.next_awaitable(py)
    }
}

#[pymodule]
fn cfmd_async_probe(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_class::<PyCommitOutcome>()?;
    module.add_class::<PyCfmdError>()?;
    module.add_class::<ProbeDatabase>()?;
    module.add_class::<ProbeWatch>()?;
    module.add_class::<ProbeTodoWatch>()?;
    Ok(())
}
