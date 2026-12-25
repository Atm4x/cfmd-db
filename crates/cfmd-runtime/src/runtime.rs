mod source_ownership476;
pub use source_ownership476::SourceOwnedClosure476;

use std::{
    collections::{BTreeMap, BTreeSet},
    net::SocketAddr,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};

#[cfg(test)]
use std::collections::HashMap;

use crate::{
    CommitOutcome, Error, ErrorKind, IntentJournal, IntentReadiness, PreparedQuery, Query,
    RelationId, RelationResult, Result, RevisionId, Row, Schema, SchemaView, SemanticRuleExpr,
    TransactionId,
    control::{ControlAuthority, DatabaseControlPermission},
    query::{query_error, query_error_at},
    schema::{
        PrimitiveEquivalence, PrimitiveOrdering, RelationSemantics, StructuralEquivalence,
        exact_aggregate_measure_to_kernel, ordered_statistic_bound_to_kernel,
        semantic_rule_to_kernel, text_pattern_to_kernel, type_to_kernel,
    },
    security::{Permission, RuntimeAuthority, Session, SessionDatabase},
};

fn point1066_audit_enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var_os("CFMD_POINT1066_AUDIT").is_some_and(|v| v == "1"))
}

fn pass652_diag_enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var_os("CFMD_PASS652_DIAG").is_some())
}

fn pass652_diag_stage(stage: &str, start: Instant) {
    if pass652_diag_enabled() {
        eprintln!(
            "CFMD_DIAG|layer=runtime|stage={stage}|us={:.3}",
            start.elapsed().as_secs_f64() * 1e6
        );
    }
}

#[derive(Debug, Clone)]
pub struct Database<R = kernel_revision::RowlessRevisionCandidate> {
    // One runtime authority per Database. R is statically selected rather
    // than routing commands between full and rowless stores at runtime.
    runtime: Arc<kernel_plan::DurableRuntime<R>>,
    identity: u64,
    local_source_owner1042: [u8; 16],
    pub(crate) client_contract1066: Arc<Mutex<crate::schema_model::ClientContractSlot1076>>,
}

/// A single-authority rowless specialization of the ordinary `Database`
/// type. No full runtime is kept alongside its source-native owner.
pub type SourceNativeDatabase466 = Database<kernel_revision::RowlessRevisionCandidate>;

/// Immutable source token for the rowless relation-only commit boundary.
/// Carries schema authority, not an old row store. The original epoch is
/// retained for retry identity after reopen and for stale-source rejection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceNativeEpoch466 {
    pub(crate) source_revision: RevisionId,
    pub(crate) source_context: kernel_schema::SemanticContext,
    pub(crate) local_source_owner1042: Option<[u8; 16]>,
}

impl SourceNativeEpoch466 {
    #[must_use]
    pub const fn revision(&self) -> RevisionId {
        self.source_revision
    }
}

pub(crate) fn canonical_source_relation_intent1042(
    semantic_revision: kernel_types::SemanticRevision,
    mutations: &[ExactRelationMutation],
    guard_digest: Option<kernel_durability::ClientIntentGuardDigest>,
) -> kernel_durability::DurableClientIntent {
    let mut canonical = mutations
        .iter()
        .map(|mutation| kernel_durability::DurableRelationMutation {
            relation: mutation.relation.into(),
            inserted: mutation
                .inserted
                .iter()
                .cloned()
                .map(|row| row.into_iter().map(Into::into).collect())
                .collect(),
            removed: mutation
                .removed
                .iter()
                .cloned()
                .map(|row| row.into_iter().map(Into::into).collect())
                .collect(),
            object_field_writes: Vec::new(),
            authorization: kernel_durability::DurableRelationAuthorization::default(),
        })
        .collect::<Vec<_>>();
    canonical.sort_by_key(|mutation| mutation.relation);
    kernel_durability::DurableClientIntent::RelationData {
        semantic_revision,
        relation_mutations: canonical.into(),
        guard_digest,
        retention805: None,
    }
}

/// A source-pinned, non-publishing rehearsal of the verified schema transport.
/// It certifies only the executed slices at one immutable Physical/B1 epoch;
/// it cannot authorize WAL publication or substitute for target-root validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceNativeMigrationPreflight616 {
    validation: crate::MigrationValidation,
    target_relation_rows: Vec<(RelationId, usize)>,
}

impl SourceNativeMigrationPreflight616 {
    #[must_use]
    pub const fn validation(&self) -> &crate::MigrationValidation {
        &self.validation
    }

    #[must_use]
    pub fn target_relation_rows(&self) -> &[(RelationId, usize)] {
        &self.target_relation_rows
    }
}

/// Transport-neutral exact base-relation effect formed at a caller-known revision.
///
/// This is an effect carrier, not another transaction abstraction. Bindings may use it to preserve
/// the exact relation mutation across transport while the runtime remains the sole owner of stale
/// effect certification, durability, authorization and idempotency.
#[doc(hidden)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactRelationMutation {
    pub relation: RelationId,
    pub inserted: Vec<Row>,
    pub removed: Vec<Row>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BackupVerification {
    revision: RevisionId,
}

impl BackupVerification {
    #[must_use]
    pub const fn revision(self) -> RevisionId {
        self.revision
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Storage {
    #[default]
    Auto,
    SingleFile,
    Directory,
}

#[derive(Debug, Clone)]
pub struct ExternalFreshness {
    store_id: [u8; 32],
    trust_root_epoch: u64,
    verifying_keys: Vec<[u8; 32]>,
    deployment_policy_epoch: u64,
    endpoint: SocketAddr,
    connect_timeout: Duration,
    io_timeout: Duration,
}

impl ExternalFreshness {
    #[must_use]
    pub fn tcp(
        store_id: [u8; 32],
        trust_root_epoch: u64,
        verifying_keys: Vec<[u8; 32]>,
        deployment_policy_epoch: u64,
        endpoint: SocketAddr,
        connect_timeout: Duration,
        io_timeout: Duration,
    ) -> Self {
        Self {
            store_id,
            trust_root_epoch,
            verifying_keys,
            deployment_policy_epoch,
            endpoint,
            connect_timeout,
            io_timeout,
        }
    }

    fn resolve_kernel(
        &self,
    ) -> Result<(
        kernel_durability::ExternalFreshnessConfig,
        Box<dyn kernel_durability::ExternalFreshnessAuthority>,
    )> {
        let config = kernel_durability::ExternalFreshnessConfig::bootstrap(
            self.store_id,
            self.trust_root_epoch,
            &self.verifying_keys,
            self.deployment_policy_epoch,
        )
        .map_err(|error| {
            Error::new(
                ErrorKind::InvalidPlan,
                format!("invalid external freshness configuration: {error:?}"),
            )
        })?;
        let authority = kernel_durability::TcpExternalFreshnessAuthority::new(
            self.endpoint,
            self.connect_timeout,
            self.io_timeout,
        );
        Ok((config, Box::new(authority)))
    }
}

#[derive(Clone)]
pub struct EncryptionKey(kernel_plan::StorageEncryptionKey);

impl EncryptionKey {
    pub fn from_bytes(bytes: [u8; 32]) -> Result<Self> {
        kernel_plan::StorageEncryptionKey::try_new(bytes)
            .map(Self)
            .map_err(|error| {
                Error::new(
                    ErrorKind::ResourceLimit,
                    format!("secure encryption-key memory unavailable: {error:?}"),
                )
            })
    }
}

impl std::fmt::Debug for EncryptionKey {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("EncryptionKey(<redacted>)")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EncryptionKeyId([u8; 16]);

impl EncryptionKeyId {
    #[must_use]
    pub const fn from_bytes(bytes: [u8; 16]) -> Self {
        Self(bytes)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncryptionKeyOperation {
    Create,
    Open,
    Rewrap,
}

pub struct EncryptionKeyDestination<'a> {
    bytes: &'a mut [u8; 32],
    initialized: bool,
}

impl EncryptionKeyDestination<'_> {
    pub fn write(&mut self, bytes: &[u8; 32]) {
        self.bytes.copy_from_slice(bytes);
        self.initialized = true;
    }

    pub fn fill_with<E>(
        &mut self,
        fill: impl FnOnce(&mut [u8; 32]) -> std::result::Result<(), E>,
    ) -> std::result::Result<(), E> {
        fill(self.bytes)?;
        self.initialized = true;
        Ok(())
    }
}

impl std::fmt::Debug for EncryptionKeyDestination<'_> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("EncryptionKeyDestination")
            .field("initialized", &self.initialized)
            .field("contents", &"<redacted>")
            .finish()
    }
}

#[derive(Debug, Clone, Copy)]
pub struct EncryptionProviderKeyMetadata {
    key_id: EncryptionKeyId,
    key_epoch: u64,
    minimum_database_key_epoch: u64,
}

impl EncryptionProviderKeyMetadata {
    #[must_use]
    pub const fn new(key_id: EncryptionKeyId, key_epoch: u64) -> Self {
        Self {
            key_id,
            key_epoch,
            minimum_database_key_epoch: 1,
        }
    }

    /// Sets the minimum database-key epoch this external key authority accepts.
    /// Opening a complete but older wrapped-key header below this floor fails closed.
    #[must_use]
    pub const fn with_minimum_database_key_epoch(
        mut self,
        minimum_database_key_epoch: u64,
    ) -> Self {
        self.minimum_database_key_epoch = minimum_database_key_epoch;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EncryptionKeyAcknowledgement {
    provider_key_id: EncryptionKeyId,
    provider_key_epoch: u64,
    database_key_epoch: u64,
}

impl EncryptionKeyAcknowledgement {
    #[must_use]
    pub const fn provider_key_id(self) -> EncryptionKeyId {
        self.provider_key_id
    }

    #[must_use]
    pub const fn provider_key_epoch(self) -> u64 {
        self.provider_key_epoch
    }

    #[must_use]
    pub const fn database_key_epoch(self) -> u64 {
        self.database_key_epoch
    }
}

pub trait EncryptionKeyProvider: std::fmt::Debug + Send + Sync {
    fn provide_key(
        &self,
        path: &Path,
        operation: EncryptionKeyOperation,
        destination: &mut EncryptionKeyDestination<'_>,
    ) -> Result<EncryptionProviderKeyMetadata>;

    fn acknowledge_database_key_epoch(
        &self,
        _path: &Path,
        _acknowledgement: EncryptionKeyAcknowledgement,
    ) -> Result<()> {
        Err(Error::new(
            ErrorKind::Recovery,
            "encryption key provider does not support durable database-key acknowledgement",
        ))
    }
}

fn resolve_provider_key(
    provider: &dyn EncryptionKeyProvider,
    path: &Path,
    operation: EncryptionKeyOperation,
) -> Result<(
    kernel_plan::StorageEncryptionKey,
    EncryptionProviderKeyMetadata,
)> {
    let initialized = kernel_plan::StorageEncryptionKey::try_initialize(|bytes| {
        let mut destination = EncryptionKeyDestination {
            bytes,
            initialized: false,
        };
        let metadata = provider.provide_key(path, operation, &mut destination)?;
        if !destination.initialized {
            return Err(Error::new(
                ErrorKind::Recovery,
                "encryption key provider returned success without initializing the secure key destination",
            ));
        }
        validate_provider_metadata(metadata)?;
        Ok(metadata)
    });

    match initialized {
        Ok(result) => Ok(result),
        Err(kernel_plan::StorageEncryptionKeyInitError::Memory(error)) => Err(Error::new(
            ErrorKind::ResourceLimit,
            format!("secure encryption-key memory unavailable: {error:?}"),
        )),
        Err(kernel_plan::StorageEncryptionKeyInitError::Initializer(error)) => Err(error),
    }
}

fn validate_provider_metadata(metadata: EncryptionProviderKeyMetadata) -> Result<()> {
    if metadata.key_id.0.iter().all(|byte| *byte == 0)
        || metadata.key_epoch == 0
        || metadata.minimum_database_key_epoch == 0
    {
        return Err(Error::new(
            ErrorKind::Recovery,
            "encryption provider key id, provider epoch, and database-key floor must be non-zero",
        ));
    }
    Ok(())
}

#[derive(Debug, Clone, Default)]
pub enum Encryption {
    #[default]
    None,
    Aes256GcmSiv {
        key: EncryptionKey,
    },
    Aes256GcmSivProvider {
        provider: Arc<dyn EncryptionKeyProvider>,
    },
}

impl Encryption {
    #[must_use]
    pub fn aes256_gcm_siv(key: EncryptionKey) -> Self {
        Self::Aes256GcmSiv { key }
    }

    #[must_use]
    pub fn aes256_gcm_siv_with_provider(provider: Arc<dyn EncryptionKeyProvider>) -> Self {
        Self::Aes256GcmSivProvider { provider }
    }

    fn resolve_kernel(
        &self,
        path: &Path,
        operation: EncryptionKeyOperation,
    ) -> Result<kernel_plan::StorageEncryption> {
        match self {
            Self::None => Ok(kernel_plan::StorageEncryption::None),
            Self::Aes256GcmSiv { key } => Ok(kernel_plan::StorageEncryption::aes256_gcm_siv(
                key.0.clone(),
            )),
            Self::Aes256GcmSivProvider { provider } => {
                let (key, metadata) = resolve_provider_key(provider.as_ref(), path, operation)?;
                Ok(
                    kernel_plan::StorageEncryption::aes256_gcm_siv_wrapped_with_minimum_database_key_epoch(
                        key,
                        metadata.key_id.0,
                        metadata.key_epoch,
                        metadata.minimum_database_key_epoch,
                    ),
                )
            }
        }
    }
}

/// Resource ceilings for source-native recovery of persisted optional derivatives.
/// The Physical/B1 checkpoint and WAL are authoritative and are never skipped
/// to satisfy an advisor budget.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SourceNativeRecoveryPolicy {
    pub max_advisor_rebuild_key_evaluations: usize,
    pub max_advisor_rebuild_semantic_work_units: usize,
    pub max_total_estimated_bytes: usize,
    pub max_advisor_estimated_bytes: usize,
}

impl Default for SourceNativeRecoveryPolicy {
    fn default() -> Self {
        let policy = kernel_plan::PhysicalRecoveryPolicy::default();
        Self {
            max_advisor_rebuild_key_evaluations: policy.max_advisor_rebuild_key_evaluations,
            max_advisor_rebuild_semantic_work_units: policy.max_advisor_rebuild_semantic_work_units,
            max_total_estimated_bytes: policy.max_total_estimated_bytes,
            max_advisor_estimated_bytes: policy.max_advisor_estimated_bytes,
        }
    }
}

impl From<SourceNativeRecoveryPolicy> for kernel_plan::PhysicalRecoveryPolicy {
    fn from(policy: SourceNativeRecoveryPolicy) -> Self {
        Self {
            max_advisor_rebuild_key_evaluations: policy.max_advisor_rebuild_key_evaluations,
            max_advisor_rebuild_semantic_work_units: policy.max_advisor_rebuild_semantic_work_units,
            max_total_estimated_bytes: policy.max_total_estimated_bytes,
            max_advisor_estimated_bytes: policy.max_advisor_estimated_bytes,
        }
    }
}

/// Source-native recovery evidence. Artifact counts refer to the checkpoint
/// epoch, whereas `head_revision` refers to the WAL-replayed committed root.
/// Head-bound deferred intents are rebuild permissions, not recovered artifacts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceNativeRecoveryReport {
    pub checkpoint_revision: RevisionId,
    pub head_revision: RevisionId,
    pub rehydrated_checkpoint_artifacts: usize,
    pub deferred_checkpoint_artifacts: usize,
    pub head_bound_deferred_intents: usize,
    pub total_estimated_bytes_after: usize,
    pub advisor_estimated_bytes: usize,
}

impl SourceNativeRecoveryReport {
    #[must_use]
    pub fn has_wal_continuation(&self) -> bool {
        self.head_revision != self.checkpoint_revision
    }
}

impl From<kernel_plan::RowlessRecoveryScope591> for SourceNativeRecoveryReport {
    fn from(scope: kernel_plan::RowlessRecoveryScope591) -> Self {
        let report = scope.checkpoint_artifacts;
        Self {
            checkpoint_revision: RevisionId::new(scope.checkpoint_revision.raw()),
            head_revision: RevisionId::new(scope.head_revision.raw()),
            rehydrated_checkpoint_artifacts: report.rehydrated.len(),
            deferred_checkpoint_artifacts: report.deferred_advisor_artifacts().len(),
            head_bound_deferred_intents: scope.head_bound_deferred_intent.len(),
            total_estimated_bytes_after: report.total_estimated_bytes_after,
            advisor_estimated_bytes: report.advisor_estimated_bytes,
        }
    }
}

#[derive(Clone)]
pub struct DatabaseBuilder<R = kernel_revision::RowlessRevisionCandidate> {
    _owner: std::marker::PhantomData<fn() -> R>,
    path: PathBuf,
    storage: Storage,
    schema: Option<Schema>,
    encryption: Encryption,
    external_freshness: Option<ExternalFreshness>,
    publication_notifier: Option<Arc<dyn crate::PublicationNotifier>>,
}

impl<R> std::fmt::Debug for DatabaseBuilder<R> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("DatabaseBuilder")
            .field("path", &self.path)
            .field("storage", &self.storage)
            .field("schema", &self.schema.as_ref().map(|_| "<schema>"))
            .field("encryption", &self.encryption)
            .field("external_freshness", &self.external_freshness)
            .field(
                "publication_notifier",
                &self.publication_notifier.as_ref().map(|_| "<notifier>"),
            )
            .finish()
    }
}

impl<R> DatabaseBuilder<R> {
    /// Construct a builder for its statically selected runtime owner.
    #[must_use]
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self {
            _owner: std::marker::PhantomData,
            path: path.into(),
            storage: Storage::Auto,
            schema: None,
            encryption: Encryption::None,
            external_freshness: None,
            publication_notifier: None,
        }
    }

    #[must_use]
    pub fn storage(mut self, storage: Storage) -> Self {
        self.storage = storage;
        self
    }

    #[must_use]
    pub fn schema(mut self, schema: Schema) -> Self {
        self.schema = Some(schema);
        self
    }

    #[must_use]
    pub fn encryption(mut self, encryption: Encryption) -> Self {
        self.encryption = encryption;
        self
    }

    #[must_use]
    pub fn external_freshness(mut self, external_freshness: ExternalFreshness) -> Self {
        self.external_freshness = Some(external_freshness);
        self
    }

    #[must_use]
    pub fn publication_notifier(mut self, notifier: Arc<dyn crate::PublicationNotifier>) -> Self {
        self.publication_notifier = Some(notifier);
        self
    }

    fn resolved_storage_for_create(&self) -> Storage {
        match self.storage {
            Storage::Auto if self.path.is_dir() => Storage::Directory,
            Storage::Auto => Storage::SingleFile,
            storage => storage,
        }
    }

    fn resolved_storage_for_open(&self) -> Result<Storage> {
        match self.storage {
            Storage::Auto if self.path.is_file() => Ok(Storage::SingleFile),
            Storage::Auto if self.path.is_dir() => Ok(Storage::Directory),
            Storage::Auto => Err(Error::new(
                ErrorKind::Recovery,
                format!("database path does not exist: {}", self.path.display()),
            )
            .with_recovery_diagnostic(crate::RecoveryDiagnostic::new(
                crate::RecoveryOperation::Open,
                crate::RecoveryAuthority::Storage,
                crate::RecoveryReason::PathUnavailable,
                None,
                None,
            ))),
            storage => Ok(storage),
        }
    }

    fn with_authoritative_definition<S: crate::DatabaseDefinition>(mut self) -> Result<Self> {
        if self.schema.is_some() {
            return Err(Error::new(
                ErrorKind::InvalidSchema,
                "authoritative typed creation cannot be combined with an explicit dynamic schema",
            ));
        }
        self.schema = Some(S::definition()?);
        Ok(self)
    }

    fn kernel_backend(storage: Storage) -> kernel_plan::RuntimeDurabilityBackend {
        match storage {
            Storage::SingleFile => kernel_plan::RuntimeDurabilityBackend::SingleFile,
            Storage::Directory => kernel_plan::RuntimeDurabilityBackend::Directory,
            Storage::Auto => unreachable!("storage must be resolved before kernel dispatch"),
        }
    }
}

/// Compile-time construction contract; the owner selects exactly one runtime.
/// The builder's public create/open surface does not overload on owner type.
pub trait DatabaseBuilderOwner: Sized {
    fn create_database(builder: DatabaseBuilder<Self>) -> Result<Database<Self>>;
    fn open_database(builder: DatabaseBuilder<Self>) -> Result<Database<Self>>;
}

impl<R: DatabaseBuilderOwner> DatabaseBuilder<R> {
    pub fn create(self) -> Result<Database<R>> {
        R::create_database(self)
    }

    pub fn open(self) -> Result<Database<R>> {
        R::open_database(self)
    }
}

impl DatabaseBuilder<kernel_revision::RowlessRevisionCandidate> {
    /// Create one source-native Physical/B1 owner from an authoritative generated schema.
    /// The schema is issued before the storage path can be mutated.
    pub fn create_authoritative<S: crate::DatabaseDefinition>(
        self,
    ) -> Result<SourceNativeDatabase466> {
        self.with_authoritative_definition::<S>()?.create()
    }

    /// Creates a database from one complete authoritative typed schema definition.
    ///
    /// The schema type is consumed only as creation authority; the returned runtime authority is
    /// the ordinary schema-neutral [`Database`]. Consumer contexts bind separately afterwards.
    /// Create one directory-backed Physical/B1 authority. Unsupported storage
    /// options fail closed before filesystem mutation; no full-root fallback.
    fn create_for_owner(self) -> Result<SourceNativeDatabase466> {
        if self.external_freshness.is_some() {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "external freshness bootstrap is not a database-creation operation",
            ));
        }
        let storage = self.resolved_storage_for_create();
        if storage == Storage::Directory && !matches!(self.encryption, Encryption::None) {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "rowless encrypted directory storage is not certified",
            ));
        }
        let definition = self.schema.ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidSchema,
                "database creation requires a schema",
            )
        })?;
        let (context, registry, relations) = compile_schema(definition)?;
        let root = build_empty_root(&context, &registry, &relations)?;
        let notifier: Arc<dyn kernel_plan::RuntimeRevisionPublicationNotifier> =
            if let Some(notifier) = self.publication_notifier {
                Arc::new(crate::notification::KernelPublicationNotifierBridge::new(
                    notifier,
                ))
            } else {
                Arc::new(kernel_plan::InProcessRevisionPublicationNotifier::default())
            };
        let runtime = match storage {
            Storage::Directory => {
                kernel_plan::DurableRuntime::create_rowless_authority_with_notifier526(
                    root, &self.path, &registry, notifier,
                )
            }
            Storage::SingleFile => {
                let encryption = self
                    .encryption
                    .resolve_kernel(&self.path, EncryptionKeyOperation::Create)?;
                kernel_plan::DurableRuntime::create_single_file_rowless_authority_with_notifier611(
                    root,
                    &self.path,
                    &registry,
                    &encryption,
                    notifier,
                )
            }
            Storage::Auto => unreachable!("storage resolved before native creation"),
        }
        .map_err(|error| {
            Error::new(
                ErrorKind::Recovery,
                format!("source-native genesis failed: {error:?}"),
            )
        })?;
        Database::from_typed_runtime466(runtime)
    }

    /// Recover the unique Physical/B1 authority. The audit result carries
    /// separate checkpoint and WAL-head epochs, never a second semantic root.
    pub fn open_with_recovery_policy(
        self,
        policy: SourceNativeRecoveryPolicy,
    ) -> Result<(SourceNativeDatabase466, SourceNativeRecoveryReport)> {
        if self.schema.is_some() {
            return Err(Error::new(
                ErrorKind::InvalidSchema,
                "schema configuration is only valid when creating a database",
            ));
        }
        let storage = self.resolved_storage_for_open()?;
        if storage == Storage::Directory && !matches!(self.encryption, Encryption::None) {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "rowless encrypted directory storage is not certified",
            ));
        }
        if self.external_freshness.is_some() {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "rowless external freshness is not yet certified",
            ));
        }
        let notifier: Arc<dyn kernel_plan::RuntimeRevisionPublicationNotifier> =
            if let Some(notifier) = self.publication_notifier {
                Arc::new(crate::notification::KernelPublicationNotifierBridge::new(
                    notifier,
                ))
            } else {
                Arc::new(kernel_plan::InProcessRevisionPublicationNotifier::default())
            };
        let (runtime, scope) = match storage {
            Storage::Directory =>
                kernel_plan::DurableRuntime::open_rowless_authority_with_recovery_scope_and_notifier591(
                    &self.path, policy.into(), notifier,
                ),
            Storage::SingleFile => {
                let encryption = self.encryption.resolve_kernel(
                    &self.path, EncryptionKeyOperation::Open,
                )?;
                kernel_plan::DurableRuntime::open_single_file_rowless_authority_with_recovery_scope_and_notifier591(
                    &self.path, &encryption, policy.into(), notifier,
                )
            }
            Storage::Auto => unreachable!("storage resolved before native recovery"),
        }.map_err(|error| Error::new(ErrorKind::Recovery,
            format!("source-native recovery failed: {error:?}")))?;
        Ok((Database::from_typed_runtime466(runtime)?, scope.into()))
    }

    fn open_for_owner(self) -> Result<SourceNativeDatabase466> {
        self.open_with_recovery_policy(SourceNativeRecoveryPolicy::default())
            .map(|(database, _)| database)
    }
}

impl DatabaseBuilderOwner for kernel_revision::RowlessRevisionCandidate {
    fn create_database(builder: DatabaseBuilder<Self>) -> Result<Database<Self>> {
        builder.create_for_owner()
    }

    fn open_database(builder: DatabaseBuilder<Self>) -> Result<Database<Self>> {
        builder.open_for_owner()
    }
}

static NEXT_DATABASE_IDENTITY: AtomicU64 = AtomicU64::new(1);

fn next_database_identity() -> u64 {
    NEXT_DATABASE_IDENTITY.fetch_add(1, Ordering::Relaxed)
}

fn equivalence_module(module: PrimitiveEquivalence) -> kernel_semantics::EquivalenceModule {
    match module {
        PrimitiveEquivalence::UnitExact => kernel_semantics::EquivalenceModule::UnitExact,
        PrimitiveEquivalence::BoolExact => kernel_semantics::EquivalenceModule::BoolExact,
        PrimitiveEquivalence::I64Exact => kernel_semantics::EquivalenceModule::I64Exact,
        PrimitiveEquivalence::F64Bitwise => kernel_semantics::EquivalenceModule::F64Bitwise,
        PrimitiveEquivalence::TextExact => kernel_semantics::EquivalenceModule::TextExact,
        PrimitiveEquivalence::TextAsciiCaseInsensitive => {
            kernel_semantics::EquivalenceModule::TextAsciiCaseInsensitive
        }
        PrimitiveEquivalence::LiveEntityIdExact(entity_type) => {
            kernel_semantics::EquivalenceModule::LiveEntityIdExact(entity_type.into())
        }
        PrimitiveEquivalence::HistoricalEntityIdExact(entity_type) => {
            kernel_semantics::EquivalenceModule::HistoricalEntityIdExact(entity_type.into())
        }
    }
}

fn ordering_module(module: PrimitiveOrdering) -> kernel_semantics::OrderingModule {
    match module {
        PrimitiveOrdering::UnitExact => kernel_semantics::OrderingModule::UnitExact,
        PrimitiveOrdering::BoolAscending => kernel_semantics::OrderingModule::BoolAscending,
        PrimitiveOrdering::I64Ascending => kernel_semantics::OrderingModule::I64Ascending,
        PrimitiveOrdering::F64Total => kernel_semantics::OrderingModule::F64Total,
        PrimitiveOrdering::TextBinary => kernel_semantics::OrderingModule::TextBinary,
        PrimitiveOrdering::TextAsciiCaseInsensitive => {
            kernel_semantics::OrderingModule::TextAsciiCaseInsensitive
        }
        PrimitiveOrdering::TextAsciiCaseInsensitiveThenBinary => {
            kernel_semantics::OrderingModule::TextAsciiCaseInsensitiveThenBinary
        }
        PrimitiveOrdering::LiveEntityIdAscending(entity_type) => {
            kernel_semantics::OrderingModule::LiveEntityIdAscending(entity_type.into())
        }
        PrimitiveOrdering::HistoricalEntityIdAscending(entity_type) => {
            kernel_semantics::OrderingModule::HistoricalEntityIdAscending(entity_type.into())
        }
    }
}

fn relation_semantics(value: &RelationSemantics) -> kernel_schema::RelationSemantics {
    match value {
        RelationSemantics::Bag {
            column_equivalences,
        } => kernel_schema::RelationSemantics::Bag {
            column_equivalences: column_equivalences
                .iter()
                .copied()
                .map(Into::into)
                .collect(),
        },
        RelationSemantics::Set {
            column_equivalences,
        } => kernel_schema::RelationSemantics::Set {
            column_equivalences: column_equivalences
                .iter()
                .copied()
                .map(Into::into)
                .collect(),
        },
    }
}

#[allow(
    clippy::too_many_lines,
    reason = "Keep complete schema compiler case analysis together."
)]
pub(crate) fn compile_schema(
    definition: Schema,
) -> Result<(
    kernel_schema::SemanticContext,
    kernel_semantics::SemanticRegistry,
    BTreeMap<crate::RelationId, crate::RelationSchema>,
)> {
    let Schema {
        revision,
        environment_revision,
        equivalences,
        structural_equivalences,
        orderings,
        relations,
        objects,
        owned_relationships,
        entity_fields,
        field_rules,
        relation_column_rules,
        entity_rules,
        model_rules,
        access_capabilities,
        access_roles,
    } = definition;
    let mut registry = kernel_semantics::SemanticRegistry::default();
    let mut environment = kernel_schema::SemanticEnvironment::new(
        kernel_types::SemanticEnvId::new(environment_revision),
    );
    for (id, module) in equivalences {
        environment.pin_module(
            id.into(),
            registry.install_equivalence(equivalence_module(module)),
        );
    }
    for (id, module) in orderings {
        environment.pin_module(
            id.into(),
            registry.install_ordering(ordering_module(module)),
        );
    }
    let mut schema = kernel_schema::Schema::new(kernel_types::SchemaRevisionId::new(revision));
    for (id, definition) in structural_equivalences {
        let definition = match definition {
            StructuralEquivalence::Option { inner } => {
                kernel_schema::StructuralEquivalenceDef::Option {
                    inner: inner.into(),
                }
            }
        };
        schema
            .define_structural_equivalence(id.into(), definition)
            .map_err(|error| {
                Error::new(
                    ErrorKind::InvalidSchema,
                    format!("invalid structural equivalence: {error:?}"),
                )
            })?;
    }
    for (id, (owner, ty)) in entity_fields {
        schema
            .define_field(kernel_schema::FieldDef {
                id: id.into(),
                owner: owner.into(),
                value: type_to_kernel(&ty),
            })
            .map_err(|error| {
                Error::new(
                    ErrorKind::InvalidSchema,
                    format!("invalid object field schema: {error:?}"),
                )
            })?;
    }
    for (field, rules) in field_rules {
        for rule in rules {
            let rule = match rule {
                crate::FieldRule::I64Range { min, max } => {
                    kernel_schema::FieldRule::I64Range { min, max }
                }
                crate::FieldRule::TextLength { min, max } => {
                    kernel_schema::FieldRule::TextLength { min, max }
                }
                crate::FieldRule::TextOneOf(values) => kernel_schema::FieldRule::TextOneOf(values),
                crate::FieldRule::TextMatches(pattern) => {
                    kernel_schema::FieldRule::TextMatches(text_pattern_to_kernel(pattern))
                }
                crate::FieldRule::Expr(expression) => {
                    kernel_schema::FieldRule::Expr(semantic_rule_to_kernel(expression))
                }
            };
            schema.add_field_rule(field.into(), rule).map_err(|error| {
                Error::new(
                    ErrorKind::InvalidSchema,
                    format!("invalid field rule: {error:?}"),
                )
            })?;
        }
    }
    for (owner, rules) in entity_rules {
        for rule in rules {
            schema
                .add_entity_rule(owner.into(), semantic_rule_to_kernel(rule))
                .map_err(|error| {
                    Error::new(
                        ErrorKind::InvalidSchema,
                        format!("invalid entity rule: {error:?}"),
                    )
                })?;
        }
    }
    for relation in relations.values() {
        schema
            .define_relation_with_column_ids(
                kernel_schema::RelationDef {
                    id: relation.id().into(),
                    columns: relation.columns().iter().map(type_to_kernel).collect(),
                    semantics: relation_semantics(relation.semantics()),
                },
                relation
                    .column_ids()
                    .iter()
                    .copied()
                    .map(Into::into)
                    .collect(),
            )
            .map_err(|error| {
                Error::new(
                    ErrorKind::InvalidSchema,
                    format!("invalid relation schema: {error:?}"),
                )
            })?;
    }
    for (relation, (entity_type, identity)) in objects {
        let column = relations
            .get(&relation)
            .and_then(|definition| definition.column_ids().get(identity))
            .ok_or_else(|| {
                Error::new(
                    ErrorKind::InvalidSchema,
                    "object identity column is not part of the object relation",
                )
            })?;
        schema
            .define_object(kernel_schema::ObjectDef {
                relation: relation.into(),
                entity_type: entity_type.into(),
                identity_column: (*column).into(),
            })
            .map_err(|error| {
                Error::new(
                    ErrorKind::InvalidSchema,
                    format!("invalid object identity: {error:?}"),
                )
            })?;
    }
    for (relation, (target_relation, target_column, orphan_policy)) in owned_relationships {
        schema
            .define_owned_relationship(kernel_schema::OwnedRelationshipDef {
                relation: relation.into(),
                target_relation: target_relation.into(),
                target_column: target_column.into(),
                orphan_policy: match orphan_policy {
                    crate::OrphanPolicy::Keep => kernel_schema::OrphanPolicyDef::Keep,
                    crate::OrphanPolicy::DeleteIfUnowned => {
                        kernel_schema::OrphanPolicyDef::DeleteIfUnowned
                    }
                },
            })
            .map_err(|error| {
                Error::new(
                    ErrorKind::InvalidSchema,
                    format!("invalid owned relationship schema: {error:?}"),
                )
            })?;
    }

    let mut schema_access = kernel_schema::SchemaAccess::default();
    for (id, capability) in access_capabilities {
        schema_access.capabilities.insert(
            kernel_types::SemanticId::new(id.raw()),
            kernel_schema::AccessCapabilityDef {
                id: kernel_types::SemanticId::new(id.raw()),
                permissions: capability
                    .permissions()
                    .map(crate::security::permission_coordinate_to_kernel)
                    .collect(),
            },
        );
    }
    for (id, role) in access_roles {
        schema_access.roles.insert(
            kernel_types::SemanticId::new(id.raw()),
            kernel_schema::AccessRoleDef {
                id: kernel_types::SemanticId::new(id.raw()),
                capabilities: role
                    .capabilities()
                    .map(|id| kernel_types::SemanticId::new(id.raw()))
                    .collect(),
                includes: role
                    .includes()
                    .map(|id| kernel_types::SemanticId::new(id.raw()))
                    .collect(),
            },
        );
    }
    schema.set_schema_access(schema_access).map_err(|error| {
        Error::new(
            ErrorKind::InvalidSchema,
            format!("invalid schema access: {error:?}"),
        )
    })?;

    for ((relation, column), rules) in relation_column_rules {
        for rule in rules {
            let rule = match rule {
                crate::FieldRule::I64Range { min, max } => {
                    kernel_schema::FieldRule::I64Range { min, max }
                }
                crate::FieldRule::TextLength { min, max } => {
                    kernel_schema::FieldRule::TextLength { min, max }
                }
                crate::FieldRule::TextOneOf(values) => kernel_schema::FieldRule::TextOneOf(values),
                crate::FieldRule::TextMatches(pattern) => {
                    kernel_schema::FieldRule::TextMatches(text_pattern_to_kernel(pattern))
                }
                crate::FieldRule::Expr(expression) => {
                    kernel_schema::FieldRule::Expr(semantic_rule_to_kernel(expression))
                }
            };
            let relation_id: kernel_types::SemanticId = relation.into();
            let column_id = schema
                .relation_column_id(relation_id, column)
                .ok_or_else(|| {
                    Error::new(
                        ErrorKind::InvalidSchema,
                        format!("relation column rule references unknown column {column}"),
                    )
                })?;
            schema
                .add_relation_column_rule(relation_id, column_id, rule)
                .map_err(|error| {
                    Error::new(
                        ErrorKind::InvalidSchema,
                        format!("invalid object field rule: {error:?}"),
                    )
                })?;
        }
    }
    for rule in model_rules {
        let rule = match rule {
            crate::ModelRuleExpr::RelationExactCountRange {
                relation,
                predicate,
                min,
                max,
            } => kernel_schema::ModelRuleExpr::RelationExactMeasure {
                constraint: kernel_schema::ExactMeasureConstraint::Range {
                    measure: kernel_schema::ExactAggregateMeasureExpr::Count {
                        relation: relation.into(),
                        predicate: semantic_rule_to_kernel(predicate),
                    },
                    range: kernel_schema::ExactAggregateRange::Count { min, max },
                },
            },
            crate::ModelRuleExpr::RelationExactF64SumRange {
                relation,
                column,
                predicate,
                min,
                max,
            } => kernel_schema::ModelRuleExpr::RelationExactMeasure {
                constraint: kernel_schema::ExactMeasureConstraint::Range {
                    measure: kernel_schema::ExactAggregateMeasureExpr::F64Sum {
                        relation: relation.into(),
                        column: column.into(),
                        predicate: semantic_rule_to_kernel(predicate),
                    },
                    range: kernel_schema::ExactAggregateRange::F64Sum {
                        min: min.map(|value| {
                            kernel_schema::FiniteF64::from_bits(value.bits())
                                .expect("runtime FiniteF64 is already normalized and finite")
                        }),
                        max: max.map(|value| {
                            kernel_schema::FiniteF64::from_bits(value.bits())
                                .expect("runtime FiniteF64 is already normalized and finite")
                        }),
                    },
                },
            },
            crate::ModelRuleExpr::ExactAggregateCompare {
                left,
                right,
                comparison,
            } => kernel_schema::ModelRuleExpr::RelationExactMeasure {
                constraint: kernel_schema::ExactMeasureConstraint::Compare {
                    left: exact_aggregate_measure_to_kernel(left),
                    right: exact_aggregate_measure_to_kernel(right),
                    comparison: match comparison {
                        crate::RuleOrderComparison::Less => {
                            kernel_schema::RuleOrderComparison::Less
                        }
                        crate::RuleOrderComparison::LessOrEqual => {
                            kernel_schema::RuleOrderComparison::LessOrEqual
                        }
                        crate::RuleOrderComparison::Greater => {
                            kernel_schema::RuleOrderComparison::Greater
                        }
                        crate::RuleOrderComparison::GreaterOrEqual => {
                            kernel_schema::RuleOrderComparison::GreaterOrEqual
                        }
                    },
                },
            },
            crate::ModelRuleExpr::ExactOrderedStatisticRange { measure, min, max } => {
                kernel_schema::ModelRuleExpr::RelationExactMeasure {
                    constraint: kernel_schema::ExactMeasureConstraint::Range {
                        measure: exact_aggregate_measure_to_kernel(measure),
                        range: kernel_schema::ExactAggregateRange::OrderedStatistic {
                            min: min.map(ordered_statistic_bound_to_kernel),
                            max: max.map(ordered_statistic_bound_to_kernel),
                        },
                    },
                }
            }
            crate::ModelRuleExpr::RelationGroupedExactCountRange {
                relation,
                group_columns,
                group_equivalences,
                predicate,
                min,
                max,
            } => kernel_schema::ModelRuleExpr::RelationGroupedExactMeasure {
                group_columns: group_columns.into_iter().map(Into::into).collect(),
                group_equivalences: group_equivalences.into_iter().map(Into::into).collect(),
                constraint: kernel_schema::ExactMeasureConstraint::Range {
                    measure: kernel_schema::ExactAggregateMeasureExpr::Count {
                        relation: relation.into(),
                        predicate: semantic_rule_to_kernel(predicate),
                    },
                    range: kernel_schema::ExactAggregateRange::Count { min, max },
                },
            },
            crate::ModelRuleExpr::RelationGroupedExactF64SumRange {
                relation,
                group_columns,
                group_equivalences,
                column,
                predicate,
                min,
                max,
            } => kernel_schema::ModelRuleExpr::RelationGroupedExactMeasure {
                group_columns: group_columns.into_iter().map(Into::into).collect(),
                group_equivalences: group_equivalences.into_iter().map(Into::into).collect(),
                constraint: kernel_schema::ExactMeasureConstraint::Range {
                    measure: kernel_schema::ExactAggregateMeasureExpr::F64Sum {
                        relation: relation.into(),
                        column: column.into(),
                        predicate: semantic_rule_to_kernel(predicate),
                    },
                    range: kernel_schema::ExactAggregateRange::F64Sum {
                        min: min.map(|value| {
                            kernel_schema::FiniteF64::from_bits(value.bits())
                                .expect("runtime FiniteF64 is already normalized and finite")
                        }),
                        max: max.map(|value| {
                            kernel_schema::FiniteF64::from_bits(value.bits())
                                .expect("runtime FiniteF64 is already normalized and finite")
                        }),
                    },
                },
            },
            crate::ModelRuleExpr::RelationGroupedExactOrderedStatisticRange {
                relation: _,
                group_columns,
                group_equivalences,
                measure,
                min,
                max,
            } => kernel_schema::ModelRuleExpr::RelationGroupedExactMeasure {
                group_columns: group_columns.into_iter().map(Into::into).collect(),
                group_equivalences: group_equivalences.into_iter().map(Into::into).collect(),
                constraint: kernel_schema::ExactMeasureConstraint::Range {
                    measure: exact_aggregate_measure_to_kernel(measure),
                    range: kernel_schema::ExactAggregateRange::OrderedStatistic {
                        min: min.map(ordered_statistic_bound_to_kernel),
                        max: max.map(ordered_statistic_bound_to_kernel),
                    },
                },
            },
            crate::ModelRuleExpr::RelationGroupedExactAggregateCompare {
                relation: _,
                group_columns,
                group_equivalences,
                left,
                right,
                comparison,
            } => kernel_schema::ModelRuleExpr::RelationGroupedExactMeasure {
                group_columns: group_columns.into_iter().map(Into::into).collect(),
                group_equivalences: group_equivalences.into_iter().map(Into::into).collect(),
                constraint: kernel_schema::ExactMeasureConstraint::Compare {
                    left: exact_aggregate_measure_to_kernel(left),
                    right: exact_aggregate_measure_to_kernel(right),
                    comparison: match comparison {
                        crate::RuleOrderComparison::Less => {
                            kernel_schema::RuleOrderComparison::Less
                        }
                        crate::RuleOrderComparison::LessOrEqual => {
                            kernel_schema::RuleOrderComparison::LessOrEqual
                        }
                        crate::RuleOrderComparison::Greater => {
                            kernel_schema::RuleOrderComparison::Greater
                        }
                        crate::RuleOrderComparison::GreaterOrEqual => {
                            kernel_schema::RuleOrderComparison::GreaterOrEqual
                        }
                    },
                },
            },
        };
        schema.add_model_rule(rule).map_err(|error| {
            Error::new(
                ErrorKind::InvalidSchema,
                format!("invalid model rule: {error:?}"),
            )
        })?;
    }

    let context = kernel_schema::SemanticContext {
        schema,
        environment,
    };
    context.validate().map_err(|error| {
        Error::new(
            ErrorKind::InvalidSchema,
            format!("invalid semantic context: {error:?}"),
        )
    })?;
    Ok((context, registry, relations))
}

fn compile_migration_program(
    source: &kernel_schema::SemanticContext,
    model: &crate::MigrationModel,
) -> Result<kernel_transport::SchemaMigrationProgram> {
    let (target_context, _, _) = compile_schema(model.target())?;
    let field_rewrites = model
        .field_rules()
        .iter()
        .map(|rule| {
            let mut sources = BTreeSet::new();
            rule.value.source_fields(&mut sources);
            kernel_transport::MigrationFieldRewrite {
                source_fields: sources.into_iter().map(Into::into).collect(),
                target_field: rule.target.into(),
                transform: kernel_query::ExactQuery::new(rule.value.to_kernel()),
            }
        })
        .collect::<Vec<_>>();
    let relation_rewrites = model
        .relation_rules()
        .iter()
        .map(|rule| compile_migration_relation_rewrite(source, &target_context, rule))
        .collect::<crate::Result<Vec<_>>>()?;
    let program = kernel_transport::SchemaMigrationProgram::new(
        target_context,
        field_rewrites,
        relation_rewrites,
    );
    Ok(program)
}

fn migration_forget_complement622(
    source_schema: u64,
    target_schema: u64,
    migration_id: u128,
) -> kernel_durability::DurableMigrationComplement {
    kernel_durability::DurableMigrationComplement::from_capsule(
        kernel_lens::ComplementCapsule {
            source_schema: kernel_types::SchemaRevisionId::new(source_schema),
            target_schema: kernel_types::SchemaRevisionId::new(target_schema),
            lens_spec: kernel_lens::LensSpecId(kernel_types::SemanticId::new(migration_id)),
            semantic_pins: kernel_lens::SemanticManifestId(kernel_types::SemanticId::new(
                migration_id ^ 0x4346_4d44_4d49_4752_4154_494f_4e00_0001,
            )),
            encoding_version: 1,
            complement: kernel_model::Value::Unit,
        },
        kernel_lens::ComplementRetention::Forget,
    )
}

fn verify_migration_security_approval(
    database_identity: u64,
    authority: &ControlAuthority,
    impact: &crate::MigrationSecurityImpact,
    approval: Option<&crate::MigrationSecurityApproval>,
) -> Result<()> {
    if matches!(authority, ControlAuthority::Unrestricted) {
        return Ok(());
    }
    match (impact.requires_security_approval(), approval) {
        (true, None) => Err(Error::new(
            ErrorKind::PermissionDenied,
            "migration security approval is required for this sealed impact",
        )),
        (_, Some(approval)) => approval.verify_for(database_identity, impact),
        (false, None) => Ok(()),
    }
}

fn migration_model_rule_relations(
    rule: &kernel_schema::ModelRuleExpr,
) -> BTreeSet<kernel_types::SemanticId> {
    fn measure(
        out: &mut BTreeSet<kernel_types::SemanticId>,
        value: &kernel_schema::ExactAggregateMeasureExpr,
    ) {
        let relation = match value {
            kernel_schema::ExactAggregateMeasureExpr::Count { relation, .. }
            | kernel_schema::ExactAggregateMeasureExpr::F64Sum { relation, .. }
            | kernel_schema::ExactAggregateMeasureExpr::OrderedStatistic { relation, .. } => {
                *relation
            }
        };
        out.insert(relation);
    }

    fn constraint(
        out: &mut BTreeSet<kernel_types::SemanticId>,
        value: &kernel_schema::ExactMeasureConstraint,
    ) {
        match value {
            kernel_schema::ExactMeasureConstraint::Range { measure: value, .. } => {
                measure(out, value);
            }
            kernel_schema::ExactMeasureConstraint::Compare { left, right, .. } => {
                measure(out, left);
                measure(out, right);
            }
        }
    }

    let mut out = BTreeSet::new();
    match rule {
        kernel_schema::ModelRuleExpr::RelationExactMeasure { constraint: value }
        | kernel_schema::ModelRuleExpr::RelationGroupedExactMeasure {
            constraint: value, ..
        } => constraint(&mut out, value),
    }
    out
}

fn migration_semantic_rule_fields(
    rule: &kernel_schema::SemanticRuleExpr,
) -> (BTreeSet<kernel_types::SemanticId>, bool) {
    fn value(
        value: &kernel_schema::RuleValueExpr,
        fields: &mut BTreeSet<kernel_types::SemanticId>,
        uses_input: &mut bool,
    ) {
        match value {
            kernel_schema::RuleValueExpr::Input => *uses_input = true,
            kernel_schema::RuleValueExpr::Field(field) => {
                fields.insert(*field);
            }
        }
    }
    fn visit(
        rule: &kernel_schema::SemanticRuleExpr,
        fields: &mut BTreeSet<kernel_types::SemanticId>,
        uses_input: &mut bool,
    ) {
        use kernel_schema::SemanticRuleExpr as R;
        match rule {
            R::True | R::False => {}
            R::And(rules) | R::Or(rules) => {
                for rule in rules {
                    visit(rule, fields, uses_input);
                }
            }
            R::Not(rule) => visit(rule, fields, uses_input),
            R::I64Range { value: item, .. }
            | R::TextLength { value: item, .. }
            | R::TextOneOf { value: item, .. }
            | R::TextMatches { value: item, .. } => value(item, fields, uses_input),
            R::Equivalent { left, right, .. } | R::Ordered { left, right, .. } => {
                value(left, fields, uses_input);
                value(right, fields, uses_input);
            }
        }
    }
    let mut fields = BTreeSet::new();
    let mut uses_input = false;
    visit(rule, &mut fields, &mut uses_input);
    (fields, uses_input)
}

fn migration_integrity_policy_changes(
    source: &kernel_schema::Schema,
    target: &kernel_schema::Schema,
) -> Vec<crate::MigrationIntegrityPolicyCoordinate> {
    let mut out = BTreeSet::new();
    let fields: BTreeSet<_> = source
        .fields()
        .map(|f| f.id)
        .chain(target.fields().map(|f| f.id))
        .collect();
    for field in fields {
        if source.field_rules(field) != target.field_rules(field) {
            out.insert(crate::MigrationIntegrityPolicyCoordinate::Field(
                crate::FieldId::new(field.raw()),
            ));
        }
    }
    let entities: BTreeSet<_> = source
        .all_entity_rules()
        .map(|(id, _)| id)
        .chain(target.all_entity_rules().map(|(id, _)| id))
        .collect();
    for entity in entities {
        if source.entity_rules(entity) != target.entity_rules(entity) {
            out.insert(crate::MigrationIntegrityPolicyCoordinate::Entity(
                crate::TypeId::new(entity.raw()),
            ));
        }
    }
    let columns: BTreeSet<_> = source
        .all_relation_column_rules()
        .map(|(coord, _)| coord)
        .chain(target.all_relation_column_rules().map(|(coord, _)| coord))
        .collect();
    for (relation, column) in columns {
        if source.relation_column_rules_by_id(relation, column)
            != target.relation_column_rules_by_id(relation, column)
        {
            out.insert(crate::MigrationIntegrityPolicyCoordinate::RelationColumn {
                relation: crate::RelationId::new(relation.raw()),
                column: crate::RelationColumnId::new(column.raw()),
            });
        }
    }
    if source.model_rules() != target.model_rules() {
        out.insert(crate::MigrationIntegrityPolicyCoordinate::Model);
    }
    out.into_iter().collect()
}

fn build_migration_security_impact(
    source_revision: kernel_types::RevisionId,
    source: &kernel_schema::SemanticContext,
    model: &crate::MigrationModel,
    program: &kernel_transport::SchemaMigrationProgram,
    transport: &kernel_transport::SchemaMigrationTransport,
) -> Result<crate::MigrationSecurityImpact> {
    let mut identity = b"cfmd.migration.security-impact.v1".to_vec();
    identity.extend_from_slice(&source_revision.raw().to_le_bytes());
    identity.extend_from_slice(&model.id().to_le_bytes());
    identity.extend_from_slice(
        &kernel_durability::canonical_schema_migration_program_identity(program).map_err(
            |error| {
                Error::new(
                    ErrorKind::Internal,
                    format!("migration identity encoding failed: {error:?}"),
                )
            },
        )?,
    );
    let digest = crate::MigrationSecurityImpactDigest::from_bytes(kernel_auth::sha256(&identity).0);

    let certification = transport.certify_access_noninterference();
    let mut source_dependencies = BTreeSet::new();
    source_dependencies.extend(
        transport
            .source_field_dependencies()
            .into_iter()
            .map(|id| crate::MigrationDataDependency::Field(crate::FieldId::new(id.raw()))),
    );
    source_dependencies.extend(
        transport
            .source_relation_dependencies()
            .into_iter()
            .map(|id| crate::MigrationDataDependency::Relation(crate::RelationId::new(id.raw()))),
    );

    let validation_dependencies = migration_validation_dependencies(transport);
    source_dependencies.extend(validation_dependencies.iter().copied());

    Ok(crate::MigrationSecurityImpact::from_kernel(
        RevisionId::new(source_revision.raw()),
        model.id(),
        digest,
        transport.access_policy_changes(),
        &certification,
        crate::migration::MigrationSecurityImpactParts {
            source_data_dependencies: source_dependencies.into_iter().collect(),
            data_dependent_validation_dependencies: validation_dependencies.into_iter().collect(),
            integrity_policy_changes: migration_integrity_policy_changes(
                &source.schema,
                &transport.target().schema,
            ),
        },
    ))
}

fn migration_validation_dependencies(
    transport: &kernel_transport::SchemaMigrationTransport,
) -> BTreeSet<crate::MigrationDataDependency> {
    let mut validation_dependencies = BTreeSet::new();
    let target_schema = &transport.target().schema;
    for target_field in target_schema.fields() {
        if !target_schema.field_rules(target_field.id).is_empty()
            && let Some(source_fields) = transport.target_field_source_dependencies(target_field.id)
        {
            validation_dependencies.extend(
                source_fields
                    .into_iter()
                    .map(|id| crate::MigrationDataDependency::Field(crate::FieldId::new(id.raw()))),
            );
        }
    }
    let entity_owners: BTreeSet<_> = target_schema
        .all_entity_rules()
        .map(|(owner, _)| owner)
        .collect();
    for owner in entity_owners {
        for rule in target_schema.entity_rules(owner) {
            let (mut target_fields, uses_input) = migration_semantic_rule_fields(rule);
            if uses_input {
                target_fields.extend(
                    target_schema
                        .fields()
                        .filter(|field| field.owner == owner)
                        .map(|field| field.id),
                );
            }
            for target_field in target_fields {
                if let Some(source_fields) =
                    transport.target_field_source_dependencies(target_field)
                {
                    validation_dependencies.extend(source_fields.into_iter().map(|id| {
                        crate::MigrationDataDependency::Field(crate::FieldId::new(id.raw()))
                    }));
                }
            }
        }
    }
    let target_rule_relations: BTreeSet<_> = target_schema
        .all_relation_column_rules()
        .map(|((relation, _), _)| relation)
        .collect();
    for target_relation in target_rule_relations {
        if let Some(slice) = transport.relation_slice(target_relation) {
            validation_dependencies.extend(slice.source_relations().into_iter().map(|id| {
                crate::MigrationDataDependency::Relation(crate::RelationId::new(id.raw()))
            }));
        }
    }
    for rule in target_schema.model_rules() {
        for target_relation in migration_model_rule_relations(rule) {
            if let Some(slice) = transport.relation_slice(target_relation) {
                for source_relation in slice.source_relations() {
                    validation_dependencies.insert(crate::MigrationDataDependency::Relation(
                        crate::RelationId::new(source_relation.raw()),
                    ));
                }
            }
        }
    }
    validation_dependencies
}

fn compile_migration_relation_rewrite(
    source: &kernel_schema::SemanticContext,
    target: &kernel_schema::SemanticContext,
    rule: &crate::MigrationRelationRule,
) -> Result<kernel_transport::MigrationRelationRewrite> {
    match rule {
        crate::MigrationRelationRule::Query { target, query } => Ok(
            kernel_transport::MigrationRelationRewrite::Query(kernel_transport::RelationRewrite {
                target_relation: (*target).into(),
                transform: query.inner.clone(),
            }),
        ),
        crate::MigrationRelationRule::Rows {
            source: source_relation,
            target: target_relation,
            columns,
        } => compile_migration_row_rewrite(
            source,
            target,
            *source_relation,
            *target_relation,
            columns,
        )
        .map(kernel_transport::MigrationRelationRewrite::Rows),
    }
}

fn compile_migration_row_rewrite(
    source: &kernel_schema::SemanticContext,
    target: &kernel_schema::SemanticContext,
    source_relation: RelationId,
    target_relation: RelationId,
    columns: &[crate::MigrationColumnRule],
) -> Result<kernel_transport::MigrationRowRewrite> {
    let source_relation_id: kernel_types::SemanticId = source_relation.into();
    let target_relation_id: kernel_types::SemanticId = target_relation.into();
    let source_column_ids = source
        .schema
        .relation_column_ids(source_relation_id)
        .ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidSchema,
                "migration references unknown source relation",
            )
        })?;
    let target_column_ids = target
        .schema
        .relation_column_ids(target_relation_id)
        .ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidSchema,
                "migration references unknown target relation",
            )
        })?;
    let columns = columns
        .iter()
        .map(|column| compile_migration_column(column, source_column_ids, target_column_ids))
        .collect::<Result<Vec<_>>>()?;
    Ok(kernel_transport::MigrationRowRewrite {
        source_relation: source_relation_id,
        target_relation: target_relation_id,
        columns,
    })
}

fn compile_migration_column(
    column: &crate::MigrationColumnRule,
    source_column_ids: &[kernel_types::SemanticId],
    target_column_ids: &[kernel_types::SemanticId],
) -> Result<kernel_transport::MigrationColumnRewrite> {
    let source_columns = column
        .source_columns
        .iter()
        .map(|ordinal| {
            source_column_ids.get(*ordinal).copied().ok_or_else(|| {
                Error::new(
                    ErrorKind::InvalidSchema,
                    format!("migration references unknown source column {ordinal}"),
                )
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let target_column = target_column_ids
        .get(column.target_column)
        .copied()
        .ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidSchema,
                format!(
                    "migration references unknown target column {}",
                    column.target_column
                ),
            )
        })?;
    Ok(kernel_transport::MigrationColumnRewrite {
        source_columns,
        target_column,
        transform: kernel_query::ExactQuery::new(
            column.value.to_kernel_for_relation(source_column_ids),
        ),
    })
}

fn build_empty_root(
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
    relations: &BTreeMap<crate::RelationId, crate::RelationSchema>,
) -> Result<kernel_plan::RuntimeRevisionBundle> {
    let mut model = kernel_model::FiniteModel::default();
    let mut layouts = BTreeMap::new();
    for (index, relation) in relations.values().enumerate() {
        let relation_id: kernel_types::SemanticId = relation.id().into();
        model.relations.insert(relation_id, Vec::new());
        let layout = kernel_plan::LayoutBinding {
            id: kernel_plan::LayoutId(u128::try_from(index + 1).expect("usize fits u128")),
            family: kernel_plan::LayoutFamily::Columnar,
        };
        layouts.insert(relation_id, layout);
    }
    let revision = kernel_revision::Revision::build(
        kernel_types::RevisionId::new(1),
        context,
        registry,
        kernel_model::DatabaseState {
            model,
            ..kernel_model::DatabaseState::default()
        },
    )
    .map_err(|error| {
        Error::new(
            ErrorKind::InvalidSchema,
            format!("failed to build root revision: {error:?}"),
        )
    })?;
    kernel_plan::RuntimeRevisionBundle::build_initial_direct191(revision, layouts, registry)
        .map_err(|error| {
            Error::new(
                ErrorKind::InvalidSchema,
                format!("failed to build runtime root: {error:?}"),
            )
        })
}

pub(crate) fn lifecycle_entity_id(entity_type: crate::TypeId, raw: u128) -> kernel_types::EntityId {
    kernel_types::canonical_object_lifecycle_id(
        entity_type.into(),
        kernel_types::EntityId::new(raw),
    )
}

pub(crate) fn mirrored_reference_value_for_role(
    value: &crate::Value,
    target_type: crate::TypeId,
    optional: bool,
) -> Result<kernel_model::Value> {
    let live = |value: crate::EntityRef| kernel_model::Value::LiveEntityRef {
        entity_type: target_type.into(),
        id: lifecycle_entity_id(target_type, value.id),
    };
    match (value, optional) {
        (crate::Value::HistoricalEntityRef(value), false) if value.entity_type == target_type => {
            Ok(live(*value))
        }
        (crate::Value::Option(None), true) => Ok(kernel_model::Value::Option(None)),
        (crate::Value::Option(Some(value)), true) => match value.as_ref() {
            crate::Value::HistoricalEntityRef(value) if value.entity_type == target_type => Ok(
                kernel_model::Value::Option(Some(kernel_model::PayloadBox::new(live(*value)))),
            ),
            _ => Err(Error::new(
                ErrorKind::InvariantViolation,
                "optional object reference has incompatible target identity",
            )),
        },
        _ => Err(Error::new(
            ErrorKind::InvariantViolation,
            "object reference column does not match its declared cardinality",
        )),
    }
}

#[cfg(test)]
fn physical_first_unused_positions(
    rows: &kernel_model::SharedRelationRows,
    removed: &[Row],
) -> Result<Vec<usize>> {
    let mut remaining = HashMap::<Vec<kernel_model::Value>, usize>::new();
    for removed_row in removed {
        let row = removed_row
            .iter()
            .cloned()
            .map(Into::into)
            .collect::<Vec<_>>();
        *remaining.entry(row).or_default() += 1;
    }
    let mut positions = Vec::with_capacity(removed.len());
    if !remaining.is_empty() {
        for (position, row) in rows.iter().enumerate() {
            if let Some(count) = remaining.get_mut(row)
                && *count > 0
            {
                positions.push(position);
                *count -= 1;
                if positions.len() == removed.len() {
                    break;
                }
            }
        }
        if positions.len() != removed.len() {
            return Err(Error::new(
                ErrorKind::InvariantViolation,
                "object plan removes a row that is not present in its source revision",
            ));
        }
    }
    Ok(positions)
}

/// Read the one certified kernel identity coordinate without converting the
/// complete object row into a second public Value buffer.
pub(crate) fn collect_requirement_fields(
    expression: &SemanticRuleExpr,
    fields: &mut BTreeSet<crate::FieldId>,
) {
    match expression {
        SemanticRuleExpr::True | SemanticRuleExpr::False => {}
        SemanticRuleExpr::And(parts) | SemanticRuleExpr::Or(parts) => {
            for part in parts {
                collect_requirement_fields(part, fields);
            }
        }
        SemanticRuleExpr::Not(part) => collect_requirement_fields(part, fields),
        SemanticRuleExpr::I64Range { value, .. }
        | SemanticRuleExpr::TextLength { value, .. }
        | SemanticRuleExpr::TextOneOf { value, .. }
        | SemanticRuleExpr::TextMatches { value, .. } => {
            if let crate::RuleValueExpr::Field(field) = value {
                fields.insert(*field);
            }
        }
        SemanticRuleExpr::Equivalent { left, right, .. }
        | SemanticRuleExpr::Ordered { left, right, .. } => {
            for value in [left, right] {
                if let crate::RuleValueExpr::Field(field) = value {
                    fields.insert(*field);
                }
            }
        }
    }
}

fn bind_rule_value_to_input(
    value: &crate::RuleValueExpr,
    field: crate::FieldId,
) -> Option<crate::RuleValueExpr> {
    match value {
        crate::RuleValueExpr::Input => Some(crate::RuleValueExpr::Input),
        crate::RuleValueExpr::Field(candidate) if *candidate == field => {
            Some(crate::RuleValueExpr::Input)
        }
        crate::RuleValueExpr::Field(_) => None,
    }
}

pub(crate) fn bind_single_requirement_field_to_input(
    expression: &SemanticRuleExpr,
    field: crate::FieldId,
) -> Option<SemanticRuleExpr> {
    Some(match expression {
        SemanticRuleExpr::True => SemanticRuleExpr::True,
        SemanticRuleExpr::False => SemanticRuleExpr::False,
        SemanticRuleExpr::And(parts) => SemanticRuleExpr::And(
            parts
                .iter()
                .map(|part| bind_single_requirement_field_to_input(part, field))
                .collect::<Option<Vec<_>>>()?,
        ),
        SemanticRuleExpr::Or(parts) => SemanticRuleExpr::Or(
            parts
                .iter()
                .map(|part| bind_single_requirement_field_to_input(part, field))
                .collect::<Option<Vec<_>>>()?,
        ),
        SemanticRuleExpr::Not(part) => SemanticRuleExpr::Not(Box::new(
            bind_single_requirement_field_to_input(part, field)?,
        )),
        SemanticRuleExpr::I64Range { value, min, max } => SemanticRuleExpr::I64Range {
            value: match value {
                crate::RuleValueExpr::Input => crate::RuleValueExpr::Input,
                crate::RuleValueExpr::Field(candidate) if *candidate == field => {
                    crate::RuleValueExpr::Input
                }
                crate::RuleValueExpr::Field(_) => return None,
            },
            min: *min,
            max: *max,
        },
        SemanticRuleExpr::TextLength { value, min, max } => SemanticRuleExpr::TextLength {
            value: match value {
                crate::RuleValueExpr::Input => crate::RuleValueExpr::Input,
                crate::RuleValueExpr::Field(candidate) if *candidate == field => {
                    crate::RuleValueExpr::Input
                }
                crate::RuleValueExpr::Field(_) => return None,
            },
            min: *min,
            max: *max,
        },
        SemanticRuleExpr::TextOneOf { value, allowed } => SemanticRuleExpr::TextOneOf {
            value: match value {
                crate::RuleValueExpr::Input => crate::RuleValueExpr::Input,
                crate::RuleValueExpr::Field(candidate) if *candidate == field => {
                    crate::RuleValueExpr::Input
                }
                crate::RuleValueExpr::Field(_) => return None,
            },
            allowed: allowed.clone(),
        },
        SemanticRuleExpr::TextMatches { value, pattern } => SemanticRuleExpr::TextMatches {
            value: match value {
                crate::RuleValueExpr::Input => crate::RuleValueExpr::Input,
                crate::RuleValueExpr::Field(candidate) if *candidate == field => {
                    crate::RuleValueExpr::Input
                }
                crate::RuleValueExpr::Field(_) => return None,
            },
            pattern: pattern.clone(),
        },
        SemanticRuleExpr::Equivalent {
            left,
            right,
            equivalence,
        } => SemanticRuleExpr::Equivalent {
            left: bind_rule_value_to_input(left, field)?,
            right: bind_rule_value_to_input(right, field)?,
            equivalence: *equivalence,
        },
        SemanticRuleExpr::Ordered {
            left,
            right,
            ordering,
            comparison,
        } => SemanticRuleExpr::Ordered {
            left: bind_rule_value_to_input(left, field)?,
            right: bind_rule_value_to_input(right, field)?,
            ordering: *ordering,
            comparison: *comparison,
        },
    })
}

#[allow(
    clippy::too_many_lines,
    reason = "Keep semantic requirement validation case analysis together."
)]

impl<R> Database<R> {
    fn from_typed_runtime466(runtime: kernel_plan::DurableRuntime<R>) -> Result<Self> {
        let mut local_source_owner1042 = [0; 16];
        getrandom::fill(&mut local_source_owner1042).map_err(|error| {
            Error::new(
                ErrorKind::Internal,
                format!("source owner entropy unavailable: {error}"),
            )
        })?;
        Ok(Self {
            runtime: Arc::new(runtime),
            identity: next_database_identity(),
            local_source_owner1042,
            client_contract1066: Arc::new(Mutex::new(Default::default())),
        })
    }
}

/// The default application database owns one Physical/B1 Carrier-native runtime.
/// Unsupported operations fail closed without full-owner fallback.
impl Database<kernel_revision::RowlessRevisionCandidate> {
    /// Consume the independently admitted native target inside the trusted
    /// dedicated custody process. No directory reopen or fallback is performed.
    #[cfg(target_os = "linux")]
    pub fn from_strict_custody1023(
        service: kernel_plan::StrictNativeCustodyService1022,
    ) -> Result<Self> {
        let runtime = service.into_serving_runtime1023().map_err(|error| {
            Error::new(
                ErrorKind::Recovery,
                format!("strict custody serving admission failed: {error:?}"),
            )
        })?;
        Self::from_typed_runtime466(runtime)
    }

    /// Explicit source-native constructor; equivalent to the default `builder`.
    #[must_use]
    pub fn builder_source_native(
        path: impl Into<PathBuf>,
    ) -> DatabaseBuilder<kernel_revision::RowlessRevisionCandidate> {
        DatabaseBuilder::new(path)
    }

    #[must_use]
    pub fn builder(
        path: impl Into<PathBuf>,
    ) -> DatabaseBuilder<kernel_revision::RowlessRevisionCandidate> {
        DatabaseBuilder::new(path)
    }

    pub fn create(path: impl Into<PathBuf>, definition: Schema) -> Result<Self> {
        Self::builder(path).schema(definition).create()
    }

    pub fn create_authoritative<S: crate::DatabaseDefinition>(
        path: impl Into<PathBuf>,
    ) -> Result<Self> {
        Self::builder(path).create_authoritative::<S>()
    }

    pub fn open(path: impl Into<PathBuf>) -> Result<Self> {
        Self::builder(path).open()
    }

    /// Create a single, process-local Physical/B1 owner with volatile WAL.
    /// The full semantic genesis is consumed before the database is returned.
    pub fn create_volatile(definition: Schema) -> Result<Self> {
        let (context, registry, relations) = compile_schema(definition)?;
        let root = build_empty_root(&context, &registry, &relations)?;
        let runtime =
            kernel_plan::DurableRuntime::create_volatile_rowless_authority548(root, &registry)
                .map_err(|error| {
                    Error::new(
                        ErrorKind::Recovery,
                        format!("rowless volatile genesis failed: {error:?}"),
                    )
                })?;
        Self::from_typed_runtime466(runtime)
    }

    pub fn create_volatile_authoritative<S: crate::DatabaseDefinition>() -> Result<Self> {
        Self::create_volatile(S::definition()?)
    }

    #[must_use]
    pub fn is_memory(&self) -> bool {
        self.runtime.is_volatile_rowless_persistence548()
    }
}

impl Database<kernel_revision::RowlessRevisionCandidate> {
    /// Read-only migration planning pinned to the single Physical/B1 authority.
    /// No full semantic row owner is instantiated.
    pub fn plan_migration(&self, model: &crate::MigrationModel) -> Result<crate::MigrationPlan> {
        let source = self.snapshot_source_native466()?;
        Ok(crate::MigrationPlan::from_model(
            RevisionId::new(source.source_revision_id460().raw()),
            source.source_semantic_context460().schema.revision.raw(),
            model,
        ))
    }

    /// Form static meaning and security impact on exactly one pinned Physical/B1
    /// source. Callers must not combine a validation from one snapshot with
    /// data-dependent execution on a separately acquired source epoch.
    fn compile_native_migration_from_source616(
        &self,
        source: &kernel_plan::RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
        model: &crate::MigrationModel,
    ) -> Result<(
        crate::MigrationValidation,
        kernel_transport::SchemaMigrationProgram,
        kernel_transport::SchemaMigrationTransport,
    )> {
        let context = source.source_semantic_context460();
        let revision = source.source_revision_id460();
        let plan = crate::MigrationPlan::from_model(
            RevisionId::new(revision.raw()),
            context.schema.revision.raw(),
            model,
        );
        let program = compile_migration_program(context, model)?;
        let transport = program
            .verify(context, self.runtime.semantic_registry())
            .map_err(|error| {
                let diagnostic = crate::MigrationDiagnostic::transport_failure(
                    crate::MigrationWorkflowStage::Validate,
                    crate::MigrationDiagnosticDomain::DataTransport,
                    &error,
                );
                Error::new(
                    ErrorKind::InvalidSchema,
                    format!("migration model is not valid for the current schema: {error:?}"),
                )
                .with_migration_diagnostic(diagnostic)
            })?;
        let security_impact =
            build_migration_security_impact(revision, context, model, &program, &transport)?;
        Ok((
            crate::MigrationValidation::verified(plan, security_impact),
            program,
            transport,
        ))
    }

    /// Validate the static schema transport on a single pinned native source.
    /// No full semantic row owner is constructed.
    pub fn validate_migration(
        &self,
        model: &crate::MigrationModel,
    ) -> Result<crate::MigrationValidation> {
        let source = self.snapshot_source_native466()?;
        Ok(self
            .compile_native_migration_from_source616(&source, model)?
            .0)
    }

    /// Prepare the same schema and security contract as the full owner without
    /// carrying a full Revision or manufacturing a target row catalog.
    pub fn prepare_migration(
        &self,
        model: &crate::MigrationModel,
    ) -> Result<crate::PreparedSourceNativeMigration622> {
        let source = self.snapshot_source_native466()?;
        let (validation, program, _) =
            self.compile_native_migration_from_source616(&source, model)?;
        verify_migration_security_approval(
            self.identity,
            &ControlAuthority::Unrestricted,
            validation.security_impact(),
            None,
        )?;
        let target_revision = validation
            .plan()
            .source_revision()
            .raw()
            .checked_add(1)
            .map(RevisionId::new)
            .ok_or_else(|| {
                Error::new(
                    ErrorKind::ResourceLimit,
                    "migration target revision space exhausted",
                )
            })?;
        Ok(crate::PreparedSourceNativeMigration622::new(
            self.identity,
            model.id(),
            source.source_semantic_context460().clone(),
            program,
            target_revision,
            validation,
        ))
    }

    /// Commit only the source-issued prepared program through the sole native
    /// durability and Serving-root authority. The kernel checks canonical txid
    /// before source freshness, allowing a stale prepared identical retry.
    pub fn execute_migration(
        &self,
        prepared: &crate::PreparedSourceNativeMigration622,
        transaction: TransactionId,
        history: crate::MigrationHistoryPolicy,
    ) -> Result<CommitOutcome> {
        self.execute_migration_native1086(prepared, transaction, history, None)
    }

    /// Retry publication against the latest HEAD of the exact prepared schema.
    /// Ordinary optimistic attempts permit concurrent readers and writers.
    /// Supported migrations admit a finite causal suffix
    /// while preparing and staging intermediate target prefixes. When credit
    /// is exhausted before the first synchronized target prefix, the private
    /// migration is revoked and the source operation proceeds. A fresh attempt
    /// uses the remaining retry budget; another active owner is not displaced. After staging,
    /// exhaustion or the last permitted retry fences residual publication. Snapshot reads
    /// remain available; store users may wait for the residual. No time bound
    /// is promised. Unsupported classes stay optimistic or reject; suffix
    /// limits and schema/authority conflicts can cause StaleRevision.
    pub fn execute_migration_online(
        &self,
        prepared: &crate::PreparedSourceNativeMigration622,
        transaction: TransactionId,
        history: crate::MigrationHistoryPolicy,
        max_attempts: usize,
    ) -> Result<CommitOutcome> {
        if max_attempts == 0 {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "online migration requires at least one attempt",
            ));
        }
        self.execute_migration_native1086(prepared, transaction, history, Some(max_attempts))
    }

    fn execute_migration_native1086(
        &self,
        prepared: &crate::PreparedSourceNativeMigration622,
        transaction: TransactionId,
        history: crate::MigrationHistoryPolicy,
        max_attempts: Option<usize>,
    ) -> Result<CommitOutcome> {
        if prepared.database_identity != self.identity {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "prepared source-native migration belongs to a different database",
            ));
        }
        let target_revision = kernel_types::RevisionId::new(prepared.target_revision.raw());
        let complement = match history {
            crate::MigrationHistoryPolicy::Forget => migration_forget_complement622(
                prepared.plan().source_schema_revision(),
                prepared.plan().target_schema_revision(),
                prepared.migration_id,
            ),
        };
        let transaction_id = kernel_types::ClientTransactionId::new(transaction.raw());
        let result = if let Some(attempts) = max_attempts {
            self.runtime.migrate_schema_online1086(
                transaction_id,
                &prepared.source_context1086,
                &prepared.program,
                &complement,
                attempts,
            )
        } else {
            self.runtime.migrate_schema_strict_prepared1086(
                transaction_id,
                target_revision,
                &prepared.source_context1086,
                &prepared.program,
                &complement,
            )
        };
        match result {
            Ok(kernel_plan::DurableRuntimeCommitOutcome::Committed(receipt)) => {
                Ok(CommitOutcome::Committed {
                    revision: receipt.durable.target_revision().into(),
                })
            }
            Ok(kernel_plan::DurableRuntimeCommitOutcome::AlreadyCommitted { target_revision }) => {
                Ok(CommitOutcome::AlreadyCommitted {
                    revision: target_revision.into(),
                })
            }
            Ok(kernel_plan::DurableRuntimeCommitOutcome::AlreadySatisfied { target_revision }) => {
                Ok(CommitOutcome::AlreadySatisfied {
                    revision: target_revision.into(),
                })
            }
            Err(kernel_plan::DurableRuntimeCommitError::TransactionIdConflict { .. }) => {
                Err(Error::new(
                    ErrorKind::TransactionConflict,
                    "native migration transaction id conflicts with a different committed intent",
                ))
            }
            Err(kernel_plan::DurableRuntimeCommitError::SchemaAwareTransitionUnavailable {
                ..
            })
            | Err(kernel_plan::DurableRuntimeCommitError::Runtime(
                kernel_plan::PhysicalExecutionError::InvalidRevisionTransition,
            )) => Err(Error::new(
                ErrorKind::StaleRevision,
                "source-native migration was prepared at a different Physical/B1 epoch",
            )),
            Err(error) => Err(Error::new(
                ErrorKind::InvariantViolation,
                format!("native migration publication rejected: {error:?}"),
            )),
        }
    }

    /// Observe the exact migration program and identity in authoritative
    /// retained causal history, never a process-local completion flag.
    pub fn observe_migration(
        &self,
        prepared: &crate::PreparedSourceNativeMigration622,
    ) -> Result<crate::MigrationObservation> {
        if prepared.database_identity != self.identity {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "prepared source-native migration belongs to a different database",
            ));
        }
        let complement = migration_forget_complement622(
            prepared.plan().source_schema_revision(),
            prepared.plan().target_schema_revision(),
            prepared.migration_id,
        );
        let (head, schema, cutover) = self
            .runtime
            .observe_migration_native1086(
                kernel_types::RevisionId::new(prepared.plan().source_revision().raw()),
                &prepared.source_context1086,
                &prepared.program,
                &complement,
            )
            .map_err(|error| {
                Error::new(
                    ErrorKind::Recovery,
                    format!("native migration observation unavailable: {error:?}"),
                )
            })?;
        let head = RevisionId::new(head.raw());
        if let Some((effect_id, target)) = cutover {
            Ok(crate::MigrationObservation::cut_over(
                crate::MigrationCutover::new(
                    effect_id,
                    target.into(),
                    head,
                    schema,
                    prepared.plan().target_schema_revision(),
                ),
            ))
        } else if head == prepared.plan().source_revision()
            && schema == prepared.plan().source_schema_revision()
        {
            Ok(crate::MigrationObservation::prepared(head, schema))
        } else {
            Ok(crate::MigrationObservation::stale(head, schema))
        }
    }

    /// Execute each verified target relation slice and non-relation transport
    /// against one pinned source without publishing or forming a full Revision.
    /// Query rewrites may temporarily materialize one target relation result.
    /// Counts are diagnostic, not a durable occurrence-order certificate.
    pub fn preflight_migration_source_native616(
        &self,
        model: &crate::MigrationModel,
    ) -> Result<SourceNativeMigrationPreflight616> {
        let source = self.snapshot_source_native466()?;
        let (validation, _, transport) =
            self.compile_native_migration_from_source616(&source, model)?;
        let non_relation = source.source_non_relation_state462().ok_or_else(|| {
            Error::new(
                ErrorKind::InvariantViolation,
                "native migration source has no certified non-relation state",
            )
        })?;
        transport
            .transport_non_relation_state(&non_relation)
            .map_err(|error| {
                Error::new(
                    ErrorKind::InvalidSchema,
                    format!("native migration field transport failed: {error:?}"),
                )
            })?;
        let mut target_relation_rows = Vec::new();
        let cold_work = std::cell::RefCell::new(kernel_query::OccurrenceWork1105::new(usize::MAX));
        for relation in transport.target().schema.relations() {
            let rows = match transport.relation_slice(relation.id).ok_or_else(|| {
                Error::new(
                    ErrorKind::InvalidSchema,
                    "verified migration has no target relation slice",
                )
            })? {
                kernel_transport::MigrationRelationSlice::Passthrough { relation } => {
                    kernel_query::RelationReadSource::row_count(&source, relation).map_err(
                        |error| {
                            Error::new(
                                ErrorKind::InvariantViolation,
                                format!("pinned native source relation is unavailable: {error:?}"),
                            )
                        },
                    )?
                }
                kernel_transport::MigrationRelationSlice::RowLocal {
                    source_relation,
                    target_relation,
                } => {
                    let mut rows = 0usize;
                    let mut transport_error = None;
                    let visit = kernel_query::RelationReadSource::visit_rows(
                        &source,
                        source_relation,
                        &mut |row| match transport
                            .transform_row_local_slice(target_relation, &row.to_vec())
                        {
                            Ok(_) => {
                                rows = rows.checked_add(1).ok_or(
                                    kernel_query::RelQueryError::InvalidRevisionTransition,
                                )?;
                                Ok(())
                            }
                            Err(error) => {
                                transport_error = Some(error);
                                Err(kernel_query::RelQueryError::InvalidRevisionTransition)
                            }
                        },
                    );
                    if let Some(error) = transport_error {
                        return Err(Error::new(
                            ErrorKind::InvalidSchema,
                            format!("native migration row-local transport failed: {error:?}"),
                        ));
                    }
                    visit.map_err(|error| {
                        Error::new(
                            ErrorKind::InvariantViolation,
                            format!("native migration source scan failed: {error:?}"),
                        )
                    })?;
                    rows
                }
                kernel_transport::MigrationRelationSlice::Query {
                    target_relation, ..
                } => transport
                    .evaluate_query_slice_from_source(
                        target_relation,
                        &source,
                        self.runtime.semantic_registry(),
                        &cold_work,
                    )
                    .map_err(|error| {
                        Error::new(
                            ErrorKind::InvalidSchema,
                            format!("native migration relational transport failed: {error:?}"),
                        )
                    })?
                    .ok_or_else(|| {
                        Error::new(
                            ErrorKind::InvariantViolation,
                            "verified query rewrite has no executable slice",
                        )
                    })?
                    .rows()
                    .len(),
            };
            target_relation_rows.push((RelationId::new(relation.id.raw()), rows));
        }
        Ok(SourceNativeMigrationPreflight616 {
            validation,
            target_relation_rows,
        })
    }

    pub(crate) fn snapshot_source_native466(
        &self,
    ) -> Result<kernel_plan::RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>>
    {
        self.runtime.snapshot().map_err(|error| {
            Error::new(
                ErrorKind::Internal,
                format!("source-native snapshot failed: {error:?}"),
            )
        })
    }

    pub(crate) fn commit_source_native_mixed466(
        &self,
        transaction: kernel_types::ClientTransactionId,
        request: &kernel_plan::RowlessMixedRevisionTransitionRequest465<'_>,
    ) -> Result<kernel_plan::DurableRuntimeCommitOutcome> {
        self.runtime.commit_mixed_revision_source_issued465(transaction, request)
            .map_err(|error| match error {
                kernel_plan::DurableRuntimeCommitError::TransactionIdConflict { .. } =>
                    Error::new(ErrorKind::TransactionConflict,
                        "transaction id conflicts with a different committed intent"),
                kernel_plan::DurableRuntimeCommitError::SchemaAwareTransitionUnavailable { .. }
                | kernel_plan::DurableRuntimeCommitError::Runtime(
                    kernel_plan::PhysicalExecutionError::StalePreparedTransition) =>
                    Error::new(ErrorKind::StaleRevision,
                        "source-issued intent cannot be admitted at the current Physical/B1 epoch"),
                kernel_plan::DurableRuntimeCommitError::GuardDependencyConflict(_) =>
                    Error::new(ErrorKind::StaleRevision,
                        "source-issued intent conflicts with an intervening certified history coordinate"),
                other => Error::new(ErrorKind::InvariantViolation,
                    format!("source-native commit rejected: {other:?}")),
            })
    }

    /// Publish an exact source-bound Plan on the rowless committed owner.
    /// The pinned Physical/B1 source is the only row authority; neither the
    /// legacy full lease nor a speculative full Revision is consulted.
    /// The durable kernel owns stale admission, replay and WAL ordering.
    /// Plan-level publication does not claim journal guard observations.
    /// Standard source-native plan publication for both retained-formation
    /// `Plan` and Physical/B1-issued `SourcePlan479`. Implementations are
    /// compile-time sealed: no user-defined plan can bypass WAL admission.
    pub fn commit_plan(
        &self,
        plan: &crate::SourcePlan479,
        transaction: TransactionId,
    ) -> Result<CommitOutcome> {
        if plan.is_empty484() {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "cannot commit an empty source-native plan",
            ));
        }
        self.commit_source_plan_with_guard496(plan, transaction, &[], None, None)
    }

    /// Publish one ordinary source-native or sealed legacy journal through the
    /// same rowless durable authority. The formation epoch remains immutable:
    /// stale intents are rejected rather than reconstructed against HEAD.
    pub fn commit(&self, transaction: &IntentJournal) -> Result<CommitOutcome> {
        if transaction.database_identity() != Some(self.identity) {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "source-native journal belongs to a different database authority",
            ));
        }
        self.commit_source_issued_journal506(transaction)
    }

    /// Bind a session directly to the source-native Physical/B1 owner.
    pub fn session(
        &self,
        session: Session,
    ) -> SessionDatabase<kernel_revision::RowlessRevisionCandidate> {
        SessionDatabase::new(self.clone(), session)
    }

    /// Bind an independent database-control session to this same native owner.
    /// Schema.Access user capabilities do not grant administrative rights.
    #[must_use]
    pub fn admin_session(
        &self,
        session: crate::DatabaseControlSession,
    ) -> crate::AdminDatabase<kernel_revision::RowlessRevisionCandidate> {
        crate::AdminDatabase::new(self.clone(), session)
    }

    /// A public immutable read context pinned to one source-native Physical/B1
    /// root. The type contains no full Revision and never consults a mutable
    /// live head during a query issued against this context.
    #[doc(hidden)]
    pub fn snapshot(&self) -> Result<ReadContext<kernel_revision::RowlessRevisionCandidate>> {
        let pinned = self.snapshot_source_native466()?;
        Ok(ReadContext {
            runtime: Arc::clone(&self.runtime),
            database_identity: self.identity,
            revision: None,
            factorized: None,
            live_snapshot: Some(pinned),
            contract_context: None,
            schema_bridge: None,
            relational_causal_capture: None,
            authority: RuntimeAuthority::Unrestricted,
        })
    }

    pub fn at(&self, revision: RevisionId) -> Result<HistoricalReadContext1043> {
        self.snapshot()?.at(revision)
    }

    pub(crate) fn causal_history_from_detached639(
        &self,
        source: &DetachedReadContext468,
    ) -> Result<crate::SourceCausalHistory639> {
        source.authority.require(Permission::HistoryRead)?;
        if source.database_identity != self.identity {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "causal history source belongs to another database",
            ));
        }
        let receipts = self
            .runtime
            .source_causal_history639(source.source.checkpoint().ok_or_else(|| {
                Error::new(
                    ErrorKind::InvalidPlan,
                    "historical reader does not grant live causal history authority",
                )
            })?)
            .map_err(|error| {
                Error::new(
                    ErrorKind::Recovery,
                    format!("source causal history authority unavailable: {error:?}"),
                )
            })?;
        Ok(crate::SourceCausalHistory639::from_issued(
            source.revision(),
            receipts,
        ))
    }

    /// Read-only source-issued causal history of the current Physical/B1 head.
    pub fn causal_history639(&self) -> Result<crate::SourceCausalHistory639> {
        self.snapshot()?.causal_history639()
    }

    /// Read-only, current-head exact Carrier inverse obligations. This does
    /// not submit an undo and cannot grant historical write authority.
    pub fn source_head_inverse_requirements640(
        &self,
    ) -> Result<Option<crate::SourceHeadInverse640>> {
        self.snapshot()?.source_head_inverse_requirements640()
    }

    /// Issue a read-only selector for one model-only HEAD transition.
    /// No publication or mutation is performed.
    pub fn source_head_model_inverse671(&self) -> Result<Option<crate::SourceHeadModelInverse671>> {
        self.runtime
            .source_head_model_inverse671()
            .map(|source| {
                source.map(|(effect_id, target)| {
                    crate::SourceHeadModelInverse671::new(effect_id, target.into())
                })
            })
            .map_err(|error| {
                Error::new(
                    ErrorKind::Recovery,
                    format!("native HEAD model inverse source unavailable: {error:?}"),
                )
            })
    }

    /// Reverse a source-certified model-only HEAD without touching relation B1 rows.
    pub fn commit_head_model_inverse671(
        &self,
        transaction: TransactionId,
        source: &crate::SourceHeadModelInverse671,
    ) -> Result<CommitOutcome> {
        let outcome = self.runtime.commit_source_head_model_inverse671(
            kernel_types::ClientTransactionId::new(transaction.raw()),
            source.effect_id(),
            kernel_types::RevisionId::new(source.target_revision().raw()),
        );
        Self::map_head_inverse_outcome643(outcome)
    }

    /// Obtain the canonical durable selector for an atomic model+relation HEAD inverse.
    pub fn source_head_mixed_inverse672(&self) -> Result<Option<crate::SourceHeadMixedInverse672>> {
        self.runtime
            .source_head_mixed_inverse672()
            .map(|source| {
                source.map(|(id, target, count)| {
                    crate::SourceHeadMixedInverse672::new(id, target.into(), count)
                })
            })
            .map_err(|error| {
                Error::new(
                    ErrorKind::Recovery,
                    format!("native mixed HEAD inverse source unavailable: {error:?}"),
                )
            })
    }

    /// Publish model complement and exact B1 Carrier inverse in one WAL transaction.
    pub fn commit_head_mixed_inverse672(
        &self,
        transaction: TransactionId,
        source: &crate::SourceHeadMixedInverse672,
    ) -> Result<CommitOutcome> {
        Self::map_head_inverse_outcome643(self.runtime.commit_source_head_mixed_inverse672(
            kernel_types::ClientTransactionId::new(transaction.raw()),
            source.effect_id(),
            kernel_types::RevisionId::new(source.target_revision().raw()),
            source.occurrence_count(),
        ))
    }

    /// Rebase a canonical mixed inverse over an independently verified disjoint
    /// causal suffix; conflicting model/object histories remain fail-closed.
    pub fn commit_historical_mixed_inverse676(
        &self,
        transaction: TransactionId,
        source: &crate::SourceHeadMixedInverse672,
    ) -> Result<CommitOutcome> {
        Self::map_head_inverse_outcome643(self.runtime.commit_source_historical_mixed_inverse676(
            kernel_types::ClientTransactionId::new(transaction.raw()),
            source.effect_id(),
            kernel_types::RevisionId::new(source.target_revision().raw()),
            source.occurrence_count(),
        ))
    }

    /// Commit an exact HEAD create inverse through the native B1/Γ/WAL owner.
    /// The receipt is a causal selector, not write authority: the durable
    /// ledger and current source must independently certify every occurrence.
    /// Only relation creates can be inverted by this first public operation.
    pub fn commit_head_create_inverse642(
        &self,
        transaction: TransactionId,
        source: &crate::SourceHeadInverse640,
    ) -> Result<CommitOutcome> {
        if source.retire_count() == 0
            || source.reinstate_count() != 0
            || source.replace_count() != 0
        {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "only create-only HEAD inverse receipts are currently supported",
            ));
        }
        let outcome = self.runtime.commit_source_head_create_inverse642(
            kernel_types::ClientTransactionId::new(transaction.raw()),
            source.effect_id(),
            kernel_types::RevisionId::new(source.target_revision().raw()),
            source.retire_count(),
        );
        Self::map_head_inverse_outcome643(outcome)
    }

    /// Reintroduce the previous values of a relation-only HEAD Delete as fresh
    /// source-issued B1 occurrences, without reviving their retired identities.
    pub fn commit_head_delete_inverse643(
        &self,
        transaction: TransactionId,
        source: &crate::SourceHeadInverse640,
    ) -> Result<CommitOutcome> {
        if source.reinstate_count() == 0
            || source.retire_count() != 0
            || source.replace_count() != 0
        {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "only delete-only HEAD inverse receipts are supported by reinstate",
            ));
        }
        let outcome = self.runtime.commit_source_head_delete_inverse643(
            kernel_types::ClientTransactionId::new(transaction.raw()),
            source.effect_id(),
            kernel_types::RevisionId::new(source.target_revision().raw()),
            source.reinstate_count(),
        );
        Self::map_head_inverse_outcome643(outcome)
    }

    /// Reverse a relation-only HEAD finite Carrier edge (Create/Delete/Update
    /// in any mixture). Independently authenticates the original head and
    /// reissues the inverse using the single native B1/Γ/WAL publisher.
    pub fn commit_head_finite_inverse668(
        &self,
        transaction: TransactionId,
        source: &crate::SourceHeadInverse640,
    ) -> Result<CommitOutcome> {
        if source.retire_count() + source.reinstate_count() + source.replace_count() == 0 {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "finite HEAD inverse requires at least one relation occurrence",
            ));
        }
        let outcome = self.runtime.commit_source_head_finite_inverse668(
            kernel_types::ClientTransactionId::new(transaction.raw()),
            source.effect_id(),
            kernel_types::RevisionId::new(source.target_revision().raw()),
            source.retire_count() + source.reinstate_count() + source.replace_count(),
        );
        Self::map_head_inverse_outcome643(outcome)
    }

    /// Reverse an earlier relation-only finite effect after an exact disjoint
    /// causal history. Every intervening edge must be relation-only and must
    /// leave the source handles untouched; B1/Γ independently issues the undo.
    pub fn commit_historical_finite_inverse669(
        &self,
        transaction: TransactionId,
        source: &crate::SourceHeadInverse640,
    ) -> Result<CommitOutcome> {
        let count = source.retire_count() + source.reinstate_count() + source.replace_count();
        if count == 0 {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "historical finite inverse requires nonempty relation occurrences",
            ));
        }
        let outcome = self.runtime.commit_source_historical_finite_inverse669(
            kernel_types::ClientTransactionId::new(transaction.raw()),
            source.effect_id(),
            kernel_types::RevisionId::new(source.target_revision().raw()),
            count,
        );
        Self::map_head_inverse_outcome643(outcome)
    }

    /// Compensate a retained, locally committed effect selected from causal history.
    /// The returned commit is itself a normal effect and can be inverted to redo.
    /// Retired history, unsupported transitions and causal conflicts fail closed.
    pub fn commit_inverse(
        &self,
        transaction: TransactionId,
        effect_id: u128,
    ) -> Result<CommitOutcome> {
        let outcome = self.runtime.commit_retained_inverse1041(
            kernel_types::ClientTransactionId::new(transaction.raw()),
            effect_id,
        );
        if matches!(
            &outcome,
            Err(kernel_plan::DurableRuntimeCommitError::Runtime(
                kernel_plan::PhysicalExecutionError::InvalidRevisionTransition
            ))
        ) {
            return Err(Error::new(
                ErrorKind::NonReversibleHistory,
                "effect is unavailable or has no admitted native inverse",
            ));
        }
        Self::map_head_inverse_outcome643(outcome)
    }

    fn map_head_inverse_outcome643(
        outcome: std::result::Result<
            kernel_plan::DurableRuntimeCommitOutcome,
            kernel_plan::DurableRuntimeCommitError,
        >,
    ) -> Result<CommitOutcome> {
        match outcome {
            Ok(kernel_plan::DurableRuntimeCommitOutcome::Committed(receipt)) => {
                Ok(CommitOutcome::Committed {
                    revision: receipt.durable.target_revision().into(),
                })
            }
            Ok(kernel_plan::DurableRuntimeCommitOutcome::AlreadyCommitted { target_revision }) => {
                Ok(CommitOutcome::AlreadyCommitted {
                    revision: target_revision.into(),
                })
            }
            Ok(kernel_plan::DurableRuntimeCommitOutcome::AlreadySatisfied { target_revision }) => {
                Ok(CommitOutcome::AlreadySatisfied {
                    revision: target_revision.into(),
                })
            }
            Err(kernel_plan::DurableRuntimeCommitError::TransactionIdConflict { .. }) => {
                Err(Error::new(
                    ErrorKind::TransactionConflict,
                    "native inverse transaction id already identifies another durable effect",
                ))
            }
            Err(kernel_plan::DurableRuntimeCommitError::Runtime(
                kernel_plan::PhysicalExecutionError::StalePreparedTransition,
            )) => Err(Error::new(
                ErrorKind::StaleRevision,
                "native inverse requires the exact original committed head",
            )),
            Err(error) => Err(Error::new(
                ErrorKind::InvariantViolation,
                format!("source-native inverse rejected: {error:?}"),
            )),
        }
    }

    /// A snapshot-bound object-intent formation with no retained full Revision
    /// and no retained directory writer. Read-only until source-native writes
    /// gain exact object-field and lifecycle certificates.
    pub fn source_intent472(&self) -> Result<IntentJournal> {
        IntentJournal::from_source_snapshot472(self.snapshot()?)
    }

    /// Standard typed object reader for a rowless database. Its returned set
    /// owns only an immutable detached Physical/B1 snapshot, never the writer.
    pub fn objects<E: crate::Object>(&self) -> Result<SourceObjectSet469<E>> {
        self.snapshot()?.objects::<E>()
    }

    /// Bind one exact source epoch. No full Revision or relation-row snapshot
    /// is retained by the token. Schema coordinates are fixed at formation.
    pub fn source_epoch466(&self) -> Result<SourceNativeEpoch466> {
        let source = self.snapshot_source_native466()?;
        Ok(SourceNativeEpoch466 {
            source_revision: RevisionId::new(source.revision_id().raw()),
            source_context: source.source_semantic_context460().clone(),
            local_source_owner1042: Some(self.local_source_owner1042),
        })
    }

    /// Evaluate the ordinary public relational algebra over the same pinned
    /// Physical/B1 reader used by the rowless WAL issuer, with no full rows.
    pub fn query_source_native466(&self, query: &Query) -> Result<RelationResult> {
        self.snapshot()?.execute(query)
    }

    /// Commit one scalar-only typed owner patch through the single rowless WAL.
    /// No implicit relation-only authorization is granted to reference,
    /// identity, Many or ownership changes.
    pub fn commit_source_scalar_patch472(
        &self,
        transaction: TransactionId,
        patch: SourceObjectPatch472,
    ) -> Result<CommitOutcome> {
        self.commit_source_scalar_batch473(
            transaction,
            SourceScalarPatchBatch473::from_patch(patch),
        )
    }

    /// Preview an immutable scalar object batch without retaining a full Plan,
    /// full Revision, or a second relation catalog. The candidate and commit
    /// consume the same source-issued exact object effect.
    pub fn preview_source_scalar_batch478(
        &self,
        batch: &SourceScalarPatchBatch473,
    ) -> Result<crate::SourceScalarCandidate478> {
        let reader = self.snapshot()?.detach_source_native468()?;
        crate::SourceScalarCandidate478::issue(reader, batch.clone())
    }

    /// Preview a pinned ownership cascade using the same certified Physical/B1
    /// exact-effect overlay as scalar object patches, with no full target.
    pub fn preview_source_owned_closure478(
        &self,
        closure: &SourceOwnedClosure476,
    ) -> Result<crate::SourceOwnedCandidate478> {
        let reader = self.snapshot()?.detach_source_native468()?;
        crate::SourceOwnedCandidate478::issue(reader, closure.clone())
    }

    /// The graph analogue of the same pinned Physical/B1 candidate evaluator.
    pub fn preview_source_graph_patch478(
        &self,
        patch: impl Into<crate::SourceGraphPatch478>,
    ) -> Result<crate::SourceGraphCandidate478> {
        let reader = self.snapshot()?.detach_source_native468()?;
        crate::SourceGraphCandidate478::issue(reader, patch.into())
    }

    /// Publish the exact patch that was previewed. Only the existing typed
    /// reference, Many and exclusive-OwnedMany certificates are accepted.
    pub fn commit_source_graph_patch478(
        &self,
        transaction: TransactionId,
        patch: crate::SourceGraphPatch478,
    ) -> Result<CommitOutcome> {
        match patch {
            crate::SourceGraphPatch478::Reference(value) => {
                self.commit_source_reference_patch474(transaction, value)
            }
            crate::SourceGraphPatch478::Many(value) => {
                self.commit_source_many_edge474(transaction, value)
            }
            crate::SourceGraphPatch478::Owned(value) => {
                self.commit_source_owned_edge475(transaction, value)
            }
        }
    }

    /// Publish all source-certified scalar rewrites in one WAL transaction.
    /// No partial publication, current-head rebasing, or second row authority.
    pub fn commit_source_scalar_batch473(
        &self,
        transaction: TransactionId,
        batch: SourceScalarPatchBatch473,
    ) -> Result<CommitOutcome> {
        if batch.database_identity != self.identity {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "atomic scalar patch belongs to a different database owner",
            ));
        }
        let mutations = batch.mutations.into_values().collect::<Vec<_>>();
        self.commit_exact_source_native_mixed480(
            transaction,
            &batch.epoch,
            &mutations,
            &kernel_durability::DurableModelDelta::default(),
        )
    }

    fn commit_source_graph_effect474(
        &self,
        transaction: TransactionId,
        patch: SourceObjectPatch472,
    ) -> Result<CommitOutcome> {
        if patch.database_identity != self.identity {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "source graph effect belongs to another database owner",
            ));
        }
        self.commit_exact_source_native_mixed480(
            transaction,
            &patch.epoch,
            &[patch.mutation],
            &kernel_durability::DurableModelDelta::default(),
        )
    }

    /// One pinned, typed, non-owning direct reference rewrite.
    pub fn commit_source_reference_patch474(
        &self,
        transaction: TransactionId,
        reference: SourceReferencePatch474,
    ) -> Result<CommitOutcome> {
        self.commit_source_graph_effect474(transaction, reference.patch)
    }

    /// One pinned non-owning Many edge. OwnedMany closure, graph deletion and
    /// moves must go through a separate certified ownership operation.
    pub fn commit_source_many_edge474(
        &self,
        transaction: TransactionId,
        edge: SourceManyEdgePatch474,
    ) -> Result<CommitOutcome> {
        self.commit_source_graph_effect474(transaction, edge.patch)
    }

    /// Publish an exclusive, source-certified OwnedMany edge transition.
    /// Only attach, same-relation transfer, and Keep-policy detach are issued.
    /// DeleteIfUnowned detach/cascade remains explicitly unsupported.
    pub fn commit_source_owned_edge475(
        &self,
        transaction: TransactionId,
        edge: SourceOwnedEdgePatch475,
    ) -> Result<CommitOutcome> {
        self.commit_source_graph_effect474(transaction, edge.patch)
    }

    /// Publish one pinned source IntentJournal as a single durable scalar
    /// transaction. Unsupported requirements and full Plan routes fail closed.
    pub fn commit_source_intent473(&self, journal: &IntentJournal) -> Result<CommitOutcome> {
        self.commit_source_intent477(journal)
    }

    /// Publish exactly one source-issued intent through the existing rowless
    /// WAL. Every effect type preserves its formation certificate; this is
    /// deliberately not a full Plan or a generic unvalidated row mutation.
    pub fn commit_source_intent477(&self, journal: &IntentJournal) -> Result<CommitOutcome> {
        self.commit(journal)
    }

    fn commit_source_issued_journal506(&self, journal: &IntentJournal) -> Result<CommitOutcome> {
        let transaction = journal.id().ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidPlan,
                "source journal has no durable transaction identity",
            )
        })?;
        if let Some(plan) = journal.source_staged_plan484()? {
            if journal.source_passive_rules495().is_empty() {
                return self.commit_plan(plan, transaction);
            }
            return crate::SourceScopedContext488::from_source_journal495(
                plan.clone(),
                journal.source_passive_rules495().to_vec(),
            )?
            .commit(self, transaction);
        }
        if let Some(closure) = journal.source_owned_closure477()? {
            return self.commit_source_owned_closure_borrowed477(transaction, closure);
        }
        let batch = journal.source_scalar_batch473()?.clone();
        self.commit_source_scalar_batch473(transaction, batch)
    }

    /// Public relation-only commit transport with exact original-epoch retry
    /// identity. Object permissions, schema migration, and field changes are
    /// not inferred from raw rows: those require source-issued object proofs.
    /// Both first commit and retry use the same single WAL issuer.
    pub fn commit_exact_source_native466(
        &self,
        transaction: TransactionId,
        epoch: &SourceNativeEpoch466,
        mutations: &[ExactRelationMutation],
    ) -> Result<CommitOutcome> {
        let owner = epoch.local_source_owner1042.ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidPlan,
                "local relation ingress requires an issued source epoch",
            )
        })?;
        let guard = kernel_durability::native_local_epoch_guard1042(
            owner,
            kernel_types::RevisionId::new(epoch.source_revision.raw()),
        );
        if owner != self.local_source_owner1042 {
            // Detached tokens may acknowledge an existing exact receipt, but
            // never publish against a different or newly opened live owner.
            let intent = canonical_source_relation_intent1042(
                epoch.source_context.revision(),
                mutations,
                Some(guard),
            );
            return match self.runtime.source_native_committed_intent531(
                kernel_types::ClientTransactionId::new(transaction.raw()),
                &intent,
            ) {
                Ok(Some(revision)) => Ok(CommitOutcome::AlreadyCommitted {
                    revision: revision.into(),
                }),
                Ok(None) => Err(Error::new(
                    ErrorKind::InvalidPlan,
                    "source epoch belongs to a different or closed database owner",
                )),
                Err(kernel_plan::DurableRuntimeCommitError::TransactionIdConflict { .. }) => {
                    Err(Error::new(
                        ErrorKind::TransactionConflict,
                        "existing native WAL retry key belongs to a different source epoch or intent",
                    ))
                }
                Err(error) => Err(Error::new(
                    ErrorKind::Recovery,
                    format!("native WAL retry identity unavailable: {error:?}"),
                )),
            };
        }
        self.commit_exact_source_native_mixed_observed489(
            transaction,
            epoch,
            mutations,
            &kernel_durability::DurableModelDelta::default(),
            &[],
            Some(guard),
        )
    }

    /// One mixed source-certified publication. The relation delta and
    /// nonrelation field delta share the SAME pinned epoch and WAL issuer.
    /// This is the rowless counterpart of the old explicit full target branch.
    pub(crate) fn commit_exact_source_native_mixed480(
        &self,
        transaction: TransactionId,
        epoch: &SourceNativeEpoch466,
        mutations: &[ExactRelationMutation],
        model_delta: &kernel_durability::DurableModelDelta,
    ) -> Result<CommitOutcome> {
        self.commit_exact_source_native_mixed_observed489(
            transaction,
            epoch,
            mutations,
            model_delta,
            &[],
            None,
        )
    }

    pub(crate) fn commit_exact_source_native_mixed_observed489(
        &self,
        transaction: TransactionId,
        epoch: &SourceNativeEpoch466,
        mutations: &[ExactRelationMutation],
        model_delta: &kernel_durability::DurableModelDelta,
        observations: &[kernel_plan::RuntimeRelationalCausalObservation],
        client_guard_digest: Option<kernel_durability::ClientIntentGuardDigest>,
    ) -> Result<CommitOutcome> {
        self.commit_exact_source_native_mixed_guarded496(
            transaction,
            epoch,
            mutations,
            model_delta,
            observations,
            client_guard_digest,
            None,
            None,
        )
    }

    pub(crate) fn commit_exact_source_native_mixed_guarded496(
        &self,
        transaction: TransactionId,
        epoch: &SourceNativeEpoch466,
        mutations: &[ExactRelationMutation],
        model_delta: &kernel_durability::DurableModelDelta,
        observations: &[kernel_plan::RuntimeRelationalCausalObservation],
        client_guard_digest: Option<kernel_durability::ClientIntentGuardDigest>,
        footprint: Option<&kernel_plan::RuntimeGuardObservationFootprint>,
        formation: Option<
            &kernel_plan::RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
        >,
    ) -> Result<CommitOutcome> {
        let registry = self.runtime.semantic_registry();
        let mut deltas = Vec::with_capacity(mutations.len());
        for mutation in mutations {
            let relation: kernel_types::SemanticId = mutation.relation.into();
            let result_type = kernel_query::RelExpr::Scan(relation)
                .typecheck(&epoch.source_context, registry)
                .map_err(|error| {
                    Error::new(
                        ErrorKind::InvalidPlan,
                        format!("source-native relation typecheck failed: {error:?}"),
                    )
                })?;
            deltas.push(kernel_query::RelationDelta {
                inserted: mutation
                    .inserted
                    .iter()
                    .cloned()
                    .map(|row| row.into_iter().map(Into::into).collect())
                    .collect(),
                removed: mutation
                    .removed
                    .iter()
                    .cloned()
                    .map(|row| row.into_iter().map(Into::into).collect())
                    .collect(),
                result_type,
            });
        }
        let issued = mutations
            .iter()
            .zip(&deltas)
            .map(|(mutation, delta)| kernel_plan::RevisionRelationMutation {
                relation: mutation.relation.into(),
                delta,
                object_field_writes: &[],
                authorization: kernel_durability::DurableRelationAuthorization::default(),
            })
            .collect::<Vec<_>>();
        let source_revision = kernel_types::RevisionId::new(epoch.source_revision.raw());
        let target_revision = kernel_types::RevisionId::new(
            source_revision
                .raw()
                .checked_add(1)
                .ok_or_else(|| Error::new(ErrorKind::InvalidPlan, "revision space exhausted"))?,
        );
        let request = kernel_plan::RowlessMixedRevisionTransitionRequest465 {
            source_revision,
            source_semantic_revision: epoch.source_context.revision(),
            target_revision,
            mutations: &issued,
            model_delta,
            client_guard_digest,
            guard_observation: footprint,
            relational_observations: observations,
            source_handle_transport: formation.map(|formation| {
                kernel_plan::SourceHandleTransport508 {
                    formation,
                    coordinates: &[],
                }
            }),
        };
        let outcome = self.commit_source_native_mixed466(
            kernel_types::ClientTransactionId::new(transaction.raw()),
            &request,
        )?;
        Ok(match outcome {
            kernel_plan::DurableRuntimeCommitOutcome::Committed(receipt) => {
                CommitOutcome::Committed {
                    revision: RevisionId::new(receipt.durable.target_revision().raw()),
                }
            }
            kernel_plan::DurableRuntimeCommitOutcome::AlreadySatisfied { target_revision } => {
                CommitOutcome::AlreadySatisfied {
                    revision: RevisionId::new(target_revision.raw()),
                }
            }
            kernel_plan::DurableRuntimeCommitOutcome::AlreadyCommitted { target_revision } => {
                CommitOutcome::AlreadyCommitted {
                    revision: RevisionId::new(target_revision.raw()),
                }
            }
        })
    }

    /// Issues a quiescent source-native backup from the current Physical/B1
    /// without materializing a full Revision. Nonportable authority rejects.
    pub fn backup_source_native_to613(
        &self,
        path: impl Into<PathBuf>,
        encryption: &Encryption,
    ) -> Result<BackupVerification> {
        let path = path.into();
        let kernel_encryption = encryption.resolve_kernel(&path, EncryptionKeyOperation::Create)?;
        let revision = self
            .runtime
            .backup_source_native_to_single_file613(&path, &kernel_encryption)
            .map_err(|error| {
                Error::from_durability(
                    crate::RecoveryOperation::Backup,
                    format!("source-native backup failed: {error:?}"),
                    &error,
                )
            })?;
        Ok(BackupVerification {
            revision: revision.into(),
        })
    }

    /// Verify an exact-physical single-file backup without constructing a
    /// full Revision owner. Only the one durable store authenticates the cut.
    pub fn verify_source_native_backup612(
        path: impl Into<PathBuf>,
        encryption: &Encryption,
    ) -> Result<BackupVerification> {
        let path = path.into();
        let kernel_encryption = encryption.resolve_kernel(&path, EncryptionKeyOperation::Open)?;
        let runtime = kernel_plan::DurableRuntime::open_quiescent_native_backup1027(
            &path,
            &kernel_encryption,
        )
        .map_err(|error| {
            Self::native_backup_recovery_error1027(crate::RecoveryOperation::VerifyBackup, error)
        })?;
        let revision = runtime
            .snapshot()
            .map_err(|error| {
                Error::new(
                    ErrorKind::Recovery,
                    format!("native backup has no serving checkpoint: {error:?}"),
                )
            })?
            .source_revision_id460();
        Ok(BackupVerification {
            revision: revision.into(),
        })
    }

    fn native_backup_recovery_error1027(
        operation: crate::RecoveryOperation,
        error: kernel_plan::RuntimeRecoveryError,
    ) -> Error {
        match error {
            kernel_plan::RuntimeRecoveryError::Durability(error) => Error::from_durability(
                operation,
                format!("source-native backup recovery failed: {error:?}"),
                &error,
            ),
            error => Error::new(
                ErrorKind::Recovery,
                format!("source-native backup recovery failed: {error:?}"),
            ),
        }
    }

    /// Restore a verified quiescent native cut using its one pinned Physical/B1 owner.
    /// Both the source verification and destination publication stay rowless.
    pub fn restore_source_native_backup612(
        backup_path: impl Into<PathBuf>,
        backup_encryption: &Encryption,
        target_path: impl Into<PathBuf>,
        target_encryption: Encryption,
    ) -> Result<Self> {
        let backup_path = backup_path.into();
        let target_path = target_path.into();
        let source_key =
            backup_encryption.resolve_kernel(&backup_path, EncryptionKeyOperation::Open)?;
        let target_key =
            target_encryption.resolve_kernel(&target_path, EncryptionKeyOperation::Create)?;
        let source = kernel_plan::DurableRuntime::open_quiescent_native_backup1027(
            &backup_path,
            &source_key,
        )
        .map_err(|error| {
            Self::native_backup_recovery_error1027(crate::RecoveryOperation::RestoreBackup, error)
        })?;
        let restored_revision = source
            .backup_source_native_to_single_file613(&target_path, &target_key)
            .map_err(|error| {
                Error::from_durability(
                    crate::RecoveryOperation::RestoreBackup,
                    format!("source-native restore publication failed: {error:?}"),
                    &error,
                )
            })?;
        let database = Database::<kernel_revision::RowlessRevisionCandidate>::builder(&target_path)
            .storage(Storage::SingleFile)
            .encryption(target_encryption)
            .open()?;
        if database.snapshot()?.revision() != RevisionId::new(restored_revision.raw()) {
            return Err(Error::new(
                ErrorKind::Recovery,
                "native restored revision differs from verified backup",
            )
            .with_recovery_diagnostic(crate::RecoveryDiagnostic::new(
                crate::RecoveryOperation::RestoreBackup,
                crate::RecoveryAuthority::DurableHead,
                crate::RecoveryReason::RestoredRevisionMismatch,
                None,
                None,
            )));
        }
        Ok(database)
    }

    /// Retire an unresolved PREPARE after recovery without rotating a checkpoint
    /// generation. The only WAL authenticates the cancellation; committed txids
    /// and live PREPARE tokens cannot be retired through this operation.
    pub fn retire_recovered_prepare633(&self, transaction: TransactionId) -> Result<()> {
        self.runtime
            .retire_recovered_prepare633(kernel_types::ClientTransactionId::new(transaction.raw()))
            .map_err(|error| {
                Error::new(
                    ErrorKind::Recovery,
                    format!("source-native recovered PREPARE retirement rejected: {error:?}"),
                )
            })
    }

    /// Physically compact obsolete generations using the same native store.
    /// The current checkpoint and WAL remain the sole durable authority.
    pub fn compact_obsolete_source_native938(&self) -> Result<()> {
        self.runtime
            .compact_obsolete_generations_rowless456()
            .map_err(|error| {
                Error::new(
                    ErrorKind::Recovery,
                    format!("source-native generation compaction failed: {error:?}"),
                )
            })
    }

    /// Atomically advance the causal coverage root through the sole native
    /// WAL/checkpoint publisher. Existing subscriptions with an older cursor
    /// fail closed, including when a page was already prefetched.
    pub fn release_causal_history_source_native938(&self) -> Result<Option<RevisionId>> {
        self.runtime
            .release_causal_history_rowless938()
            .map(|receipt| receipt.map(|published| RevisionId::new(published.base_revision.raw())))
            .map_err(|error| {
                Error::new(
                    ErrorKind::Recovery,
                    format!("source-native causal-history release rejected: {error:?}"),
                )
            })
    }

    pub fn checkpoint_source_native466(&self) -> Result<RevisionId> {
        self.runtime
            .checkpoint_rowless458()
            .map(|receipt| RevisionId::new(receipt.base_revision.raw()))
            .map_err(|error| {
                Error::new(
                    ErrorKind::Recovery,
                    format!("source-native checkpoint failed: {error:?}"),
                )
            })
    }
}

#[allow(
    clippy::result_large_err,
    reason = "Preserve the exact kernel diagnostic without heap allocation on readiness paths."
)]
#[derive(Debug, Clone)]
pub struct ReadContext<R = kernel_revision::RowlessRevisionCandidate> {
    runtime: Arc<kernel_plan::DurableRuntime<R>>,
    pub(crate) database_identity: u64,
    revision: Option<R>,
    factorized: Option<kernel_durability::DurableFactorizedReadSnapshot>,
    live_snapshot: Option<kernel_plan::RuntimeRevisionSnapshot<R>>,
    contract_context: Option<kernel_schema::SemanticContext>,
    schema_bridge: Option<Arc<kernel_plan::CurrentSchemaBridge>>,
    relational_causal_capture: Option<Arc<Mutex<RelationalCausalCapture>>>,
    pub(crate) authority: RuntimeAuthority,
}

// The source-native reader is pinned to one Physical/B1 root and does not
// materialize a legacy Revision read authority.
impl ReadContext<kernel_revision::RowlessRevisionCandidate> {
    pub(crate) const fn source_database_identity472(&self) -> u64 {
        self.database_identity
    }

    fn pinned_source467(
        &self,
    ) -> Result<&kernel_plan::RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>>
    {
        self.live_snapshot.as_ref().ok_or_else(|| {
            Error::new(
                ErrorKind::InvariantViolation,
                "rowless read context has no pinned Physical source",
            )
        })
    }

    #[must_use]
    pub fn revision(&self) -> RevisionId {
        // The source is pinned during construction; no query of the current
        // head can alter the identity of this immutable context.
        RevisionId::new(
            self.live_snapshot
                .as_ref()
                .expect("pinned source-native context")
                .source_revision_id460()
                .raw(),
        )
    }

    pub(crate) fn retained_typed_bridge1050(
        &self,
        source: &kernel_schema::SemanticContext,
    ) -> Result<kernel_plan::CurrentSchemaBridge> {
        let pinned = self.pinned_source467()?;
        let bridge = self
            .runtime
            .current_schema_bridge_native530(source.schema.revision)
            .map_err(|error| {
                Error::new(
                    ErrorKind::ContractNotRepresentable,
                    format!("native schema transport is not available: {error:?}"),
                )
            })?
            .ok_or_else(|| {
                Error::new(
                    ErrorKind::ContractNotRepresentable,
                    "no exact native retained schema bridge for typed contract",
                )
            })?;
        if bridge.source_context() != source
            || bridge.target_context() != pinned.source_semantic_context460()
        {
            return Err(Error::new(
                ErrorKind::ContractNotRepresentable,
                "retained schema bridge does not bind the exact source and target semantic contexts",
            ));
        }
        Ok(bridge)
    }

    /// Admit a foreign contract using only verified source-native retained schema lineage.
    pub fn bridge_to_schema_revision530(mut self, schema_revision: u64) -> Result<Self> {
        let pinned = self.pinned_source467()?;
        if pinned.source_semantic_context460().schema.revision.raw() == schema_revision {
            self.contract_context = None;
            self.schema_bridge = None;
            return Ok(self);
        }
        let bridge = self
            .runtime
            .current_schema_bridge_native530(kernel_types::SchemaRevisionId::new(schema_revision))
            .map_err(|error| {
                Error::new(
                    ErrorKind::ContractNotRepresentable,
                    format!("native schema transport is not available: {error:?}"),
                )
            })?
            .ok_or_else(|| {
                Error::new(
                    ErrorKind::ContractNotRepresentable,
                    "no exact native retained schema bridge for requested contract",
                )
            })?;
        if bridge.target_context() != pinned.source_semantic_context460() {
            return Err(Error::new(
                ErrorKind::StaleRevision,
                "native retained schema bridge has a different target epoch",
            ));
        }
        self.contract_context = Some(bridge.source_context().clone());
        self.schema_bridge = Some(Arc::new(bridge));
        Ok(self)
    }

    pub fn hosted_bridged_query530(&self, query: &Query) -> Result<Query> {
        let Some(bridge) = &self.schema_bridge else {
            return Ok(query.clone());
        };
        let expression = bridge
            .compile_read_exact(&query.inner, self.runtime.semantic_registry())
            .map_err(|error| {
                Error::new(
                    ErrorKind::ContractNotRepresentable,
                    format!("native query cannot cross retained schema bridge: {error:?}"),
                )
            })?;
        let mut lowered = query.clone();
        lowered.inner = expression;
        Ok(lowered)
    }

    /// Transport a caller's exact old-world intent into the authorized native
    /// head. The original causal chain and retained verified schema program are
    /// jointly required; this never instantiates a full Revision owner.
    pub(crate) fn transport_schema_relation_intent530(
        &self,
        formation: RevisionId,
        schema_revision: u64,
        environment_revision: u64,
        mutations: &[ExactRelationMutation],
    ) -> Result<(Vec<ExactRelationMutation>, Option<RevisionId>, bool)> {
        let bridge = self
            .runtime
            .current_schema_bridge_native530(kernel_types::SchemaRevisionId::new(schema_revision))
            .map_err(|error| {
                Error::new(
                    ErrorKind::InvalidPlan,
                    format!("native retained schema intent bridge unavailable: {error:?}"),
                )
            })?
            .ok_or_else(|| {
                Error::new(
                    ErrorKind::InvalidPlan,
                    "no retained native schema identity matches the requested intent",
                )
            })?;
        if bridge.source_context().schema.revision.raw() != schema_revision
            || bridge.source_context().environment.revision.raw() != environment_revision
            || bridge.target_context() != self.pinned_source467()?.source_semantic_context460()
        {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "native intent formation semantic identity differs from certified lineage",
            ));
        }
        let history = self.certified_native_history529()?;
        let mut cursor = formation;
        let mut schema_changes = 0;
        let mut later_data = false;
        let mut publication_blocked = false;
        let mut last_migration_revision = None;
        while cursor != self.revision() {
            let mut successors = history
                .entries()
                .iter()
                .filter(|entry| entry.source_revision() == cursor);
            let effect = successors.next().ok_or_else(|| {
                Error::new(
                    ErrorKind::StaleRevision,
                    "native intent source revision has no certified causal path to HEAD",
                )
            })?;
            if successors.next().is_some()
                || effect.target_revision().raw() <= cursor.raw()
                || effect.target_revision().raw() > self.revision().raw()
            {
                return Err(Error::new(
                    ErrorKind::TransactionConflict,
                    "ambiguous native schema intent ancestry",
                ));
            }
            match effect.kind() {
                crate::HistoryEffectKind::SchemaMigration => {
                    publication_blocked |= later_data;
                    later_data = false;
                    schema_changes += 1;
                    last_migration_revision = Some(effect.target_revision());
                }
                crate::HistoryEffectKind::RelationData if schema_changes > 0 => later_data = true,
                _ => publication_blocked = true,
            }
            cursor = effect.target_revision();
        }
        if schema_changes != bridge.step_count() || schema_changes == 0 {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "native migration intent lacks its exact retained schema transition chain",
            ));
        }
        let registry = self.runtime.semantic_registry();
        let mut transported = Vec::new();
        for mutation in mutations {
            let source_relation: kernel_types::SemanticId = mutation.relation.into();
            let result_type = kernel_query::RelExpr::Scan(source_relation)
                .typecheck(bridge.source_context(), registry)
                .map_err(|error| {
                    Error::new(
                        ErrorKind::InvalidPlan,
                        format!("old-world relation typecheck failed: {error:?}"),
                    )
                })?;
            let delta = kernel_query::RelationDelta {
                inserted: mutation
                    .inserted
                    .iter()
                    .cloned()
                    .map(|row| row.into_iter().map(Into::into).collect())
                    .collect(),
                removed: mutation
                    .removed
                    .iter()
                    .cloned()
                    .map(|row| row.into_iter().map(Into::into).collect())
                    .collect(),
                result_type,
            };
            for (relation, effect) in bridge
                .transport_relation_delta_exact(source_relation, &delta, registry)
                .map_err(|error| {
                    Error::new(
                        ErrorKind::ContractNotRepresentable,
                        format!(
                            "old-world relation mutation cannot be transported exactly: {error:?}"
                        ),
                    )
                })?
            {
                transported.push(ExactRelationMutation {
                    relation: RelationId::new(relation.raw()),
                    inserted: effect
                        .inserted
                        .into_iter()
                        .map(|row| row.into_iter().map(Into::into).collect())
                        .collect(),
                    removed: effect
                        .removed
                        .into_iter()
                        .map(|row| row.into_iter().map(Into::into).collect())
                        .collect(),
                });
            }
        }
        Ok((
            transported,
            if later_data {
                last_migration_revision
            } else {
                None
            },
            publication_blocked,
        ))
    }

    /// A deliberately narrow semantic satisfaction proof: the most recent
    /// certified original effect inserted the exact requested set class, and
    /// no causal effect has since changed that class. Other cases fail closed.
    pub(crate) fn certify_last_set_insert_satisfied530(
        &self,
        mutations: &[ExactRelationMutation],
    ) -> Result<()> {
        let [mutation] = mutations else {
            return Err(Error::new(
                ErrorKind::TransactionConflict,
                "set satisfaction certificate requires exactly one mutation",
            ));
        };
        if !mutation.removed.is_empty() || mutation.inserted.len() != 1 {
            return Err(Error::new(
                ErrorKind::TransactionConflict,
                "set satisfaction requires one insertion and no removal",
            ));
        }
        let semantic = self.native_watch_semantics529()?;
        let relation = semantic
            .schema
            .relation(mutation.relation.into())
            .ok_or_else(|| {
                Error::new(
                    ErrorKind::InvalidSchema,
                    "satisfaction target relation is absent",
                )
            })?;
        let kernel_schema::RelationSemantics::Set {
            column_equivalences,
        } = &relation.semantics
        else {
            return Err(Error::new(
                ErrorKind::TransactionConflict,
                "bag insert cannot be treated as an already-satisfied set effect",
            ));
        };
        let registry = self.native_watch_registry529();
        let equalities = column_equivalences
            .iter()
            .map(|id| {
                registry.compile_equivalence(semantic, *id).map_err(|err| {
                    Error::new(
                        ErrorKind::InvalidSchema,
                        format!("unavailable set equality witness: {err:?}"),
                    )
                })
            })
            .collect::<Result<Vec<_>>>()?;
        let history = self.certified_native_history529()?;
        let last = history
            .entries()
            .iter()
            .filter(|effect| effect.target_revision() == self.revision())
            .collect::<Vec<_>>();
        let [effect] = last.as_slice() else {
            return Err(Error::new(
                ErrorKind::TransactionConflict,
                "no unique final causal effect proving set satisfaction",
            ));
        };
        if effect.kind() != crate::HistoryEffectKind::RelationData
            || !effect.changes().iter().any(|change| {
                if change.relation() != mutation.relation || !change.removed().is_empty() {
                    return false;
                }
                change.inserted().iter().any(|existing| {
                    existing.len() == equalities.len()
                        && mutation.inserted[0].len() == equalities.len()
                        && existing
                            .iter()
                            .zip(&mutation.inserted[0])
                            .zip(&equalities)
                            .all(|((a, b), eq)| {
                                eq.equivalent(&a.clone().into(), &b.clone().into())
                                    .unwrap_or(false)
                            })
                })
            })
        {
            return Err(Error::new(
                ErrorKind::TransactionConflict,
                "original causal HEAD lacks a same-class final set insertion witness",
            ));
        }
        Ok(())
    }

    fn canonical_source_relation_intent531(
        &self,
        mutations: &[ExactRelationMutation],
        formation_guard: kernel_durability::ClientIntentGuardDigest,
    ) -> Result<kernel_durability::DurableClientIntent> {
        Ok(canonical_source_relation_intent1042(
            self.pinned_source467()?
                .source_semantic_context460()
                .revision(),
            mutations,
            Some(formation_guard),
        ))
    }

    pub(crate) fn native_committed_retry531(
        &self,
        transaction: TransactionId,
        formation_guard: kernel_durability::ClientIntentGuardDigest,
    ) -> Result<Option<CommitOutcome>> {
        self.runtime
            .source_native_hosted_retry1042(
                kernel_types::ClientTransactionId::new(transaction.raw()),
                formation_guard,
            )
            .map(|revision| {
                revision.map(|revision| CommitOutcome::AlreadyCommitted {
                    revision: revision.into(),
                })
            })
            .map_err(|error| match error {
                kernel_plan::DurableRuntimeCommitError::TransactionIdConflict { .. } => Error::new(
                    ErrorKind::TransactionConflict,
                    "existing native WAL retry key belongs to a different canonical intent",
                ),
                other => Error::new(
                    ErrorKind::Recovery,
                    format!("native WAL retry identity unavailable: {other:?}"),
                ),
            })
    }

    pub(crate) fn seal_native_set_satisfied530(
        &self,
        transaction: TransactionId,
        mutations: &[ExactRelationMutation],
        formation_guard: kernel_durability::ClientIntentGuardDigest,
    ) -> Result<CommitOutcome> {
        let intent = self.canonical_source_relation_intent531(mutations, formation_guard)?;
        match self.runtime.seal_source_native_satisfied530(
            kernel_types::ClientTransactionId::new(transaction.raw()),
            self.pinned_source467()?,
            intent,
        ) {
            Ok(kernel_plan::DurableRuntimeCommitOutcome::AlreadySatisfied { target_revision }) => {
                Ok(CommitOutcome::AlreadySatisfied {
                    revision: target_revision.into(),
                })
            }
            Ok(kernel_plan::DurableRuntimeCommitOutcome::AlreadyCommitted { target_revision }) => {
                Ok(CommitOutcome::AlreadyCommitted {
                    revision: target_revision.into(),
                })
            }
            Ok(other) => Err(Error::new(
                ErrorKind::InvariantViolation,
                format!("unexpected native satisfied seal result: {other:?}"),
            )),
            Err(error) => Err(Error::new(
                ErrorKind::Recovery,
                format!("native source satisfied seal failed: {error:?}"),
            )),
        }
    }

    pub fn schema(&self) -> Result<SchemaView> {
        self.authority.require(Permission::ModelRead)?;
        Ok(SchemaView::from_kernel(
            &self.pinned_source467()?.source_semantic_context460().schema,
        ))
    }

    /// A typed relation handle for the same pinned Physical/B1 semantic epoch.
    /// Admission checks ModelRead; prepared execution separately checks the
    /// exact relation read footprint.
    pub fn relation<R>(&self, id: crate::RelationId) -> Result<crate::Relation<R>> {
        let schema = self.schema()?;
        let relation = schema.relation(id).ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidSchema,
                format!("schema has no relation {id:?}"),
            )
        })?;
        Ok(crate::Relation::from_schema(relation))
    }

    pub(crate) fn source_epoch_for_hosted528(&self) -> Result<SourceNativeEpoch466> {
        let pinned = self.pinned_source467()?;
        Ok(SourceNativeEpoch466 {
            source_revision: self.revision(),
            source_context: pinned.source_semantic_context460().clone(),
            local_source_owner1042: None,
        })
    }

    /// Issue a read-only world under the exact retained revision and Γ.
    pub fn at(&self, target: RevisionId) -> Result<HistoricalReadContext1043> {
        let authority = self.authority.historical1043()?;
        if target.raw() > self.revision().raw() {
            return Err(Error::new(
                ErrorKind::NotFound,
                "requested historical revision is newer than the pinned source",
            ));
        }
        if self.schema_bridge.is_some() {
            return Err(Error::new(
                ErrorKind::ContractNotRepresentable,
                "historical revision and transported HEAD contract are distinct read worlds",
            ));
        }
        authority.require(Permission::HistoricalRead)?;
        let (source, registry, history) = self
            .runtime
            .historical_read1043(
                self.pinned_source467()?,
                kernel_types::RevisionId::new(target.raw()),
            )
            .map_err(|error| {
                Error::new(
                    ErrorKind::ContractNotRepresentable,
                    format!("native historical read unavailable: {error:?}"),
                )
            })?;
        authority.require(Permission::HistoricalRead)?;
        Ok(HistoricalReadContext1043 {
            reader: DetachedReadContext468 {
                source,
                registry,
                authority,
                database_identity: 0,
            },
            history,
        })
    }

    pub fn query_at(&self, target: RevisionId, query: &Query) -> Result<RelationResult> {
        if target == self.revision() && self.schema_bridge.is_some() {
            self.authority.require(Permission::HistoricalRead)?;
            return self.execute(query);
        }
        self.at(target)?.execute(query)
    }

    /// Certify a stale relation intent against every intervening original
    /// causal effect. A same-class write is a conflict even if HEAD later
    /// returned to the observed value (ABA). No historical row owner is created.
    pub(crate) fn certify_stale_relation_intent530(
        &self,
        formation: RevisionId,
        mutations: &[ExactRelationMutation],
    ) -> Result<()> {
        let history = self.certified_native_history529()?;
        if formation.raw() >= self.revision().raw() {
            return Err(Error::new(
                ErrorKind::StaleRevision,
                "stale relation intent must have an earlier committed formation",
            ));
        }
        let semantic = self.native_watch_semantics529()?;
        let registry = self.native_watch_registry529();
        let mut compiled_mutations = Vec::<Vec<kernel_semantics::CompiledEquivalence>>::new();
        for original in mutations {
            let Some(definition) = semantic.schema.relation(original.relation.into()) else {
                return Err(Error::new(
                    ErrorKind::InvalidSchema,
                    "stale relation intent references an unknown current relation",
                ));
            };
            let columns = match &definition.semantics {
                kernel_schema::RelationSemantics::Bag {
                    column_equivalences,
                }
                | kernel_schema::RelationSemantics::Set {
                    column_equivalences,
                } => column_equivalences,
            };
            compiled_mutations.push(
                columns
                    .iter()
                    .map(|id| {
                        registry
                            .compile_equivalence(semantic, *id)
                            .map_err(|error| {
                                Error::new(
                                    ErrorKind::InvalidSchema,
                                    format!("stale relation equivalence unavailable: {error:?}"),
                                )
                            })
                    })
                    .collect::<Result<Vec<_>>>()?,
            );
        }
        let mut by_source = BTreeMap::<u64, Vec<usize>>::new();
        for (index, entry) in history.entries().iter().enumerate() {
            by_source
                .entry(entry.source_revision().raw())
                .or_default()
                .push(index);
        }
        let mut cursor = formation;
        while cursor != self.revision() {
            let Some(successors) = by_source.get(&cursor.raw()) else {
                return Err(Error::new(
                    ErrorKind::StaleRevision,
                    "stale native intent lacks a continuous certified causal chain",
                ));
            };
            if successors.len() != 1 {
                return Err(Error::new(
                    ErrorKind::TransactionConflict,
                    "stale native intent crosses an ambiguous certified causal fork",
                ));
            }
            let effect = &history.entries()[successors[0]];
            if effect.target_revision().raw() <= cursor.raw()
                || effect.target_revision().raw() > self.revision().raw()
                || !matches!(
                    effect.kind(),
                    crate::HistoryEffectKind::RelationData
                        | crate::HistoryEffectKind::RelationRewrite
                        | crate::HistoryEffectKind::RelationResolution
                )
            {
                return Err(Error::new(
                    ErrorKind::TransactionConflict,
                    "stale native intent crosses an unprovable causal or schema effect",
                ));
            }
            for (original, compiled) in mutations.iter().zip(&compiled_mutations) {
                for change in effect
                    .changes()
                    .iter()
                    .filter(|change| change.relation() == original.relation)
                {
                    for proposed in original.inserted.iter().chain(original.removed.iter()) {
                        for concurrent in change.inserted().iter().chain(change.removed().iter()) {
                            if proposed.len() != compiled.len()
                                || concurrent.len() != compiled.len()
                            {
                                return Err(Error::new(
                                    ErrorKind::InvalidPlan,
                                    "stale relation write is not of the original schema width",
                                ));
                            }
                            let mut same = true;
                            for ((a, b), equivalence) in
                                proposed.iter().zip(concurrent).zip(compiled)
                            {
                                if !equivalence.equivalent(&a.clone().into(), &b.clone().into())
                                    .map_err(|error| Error::new(ErrorKind::InvalidPlan,
                                        format!("native historical coordinate check failed: {error:?}")))?
                                { same = false; break; }
                            }
                            if same {
                                return Err(Error::new(
                                    ErrorKind::TransactionConflict,
                                    "stale exact relation intent overlaps an intervening semantic coordinate",
                                ));
                            }
                        }
                    }
                }
            }
            cursor = effect.target_revision();
        }
        Ok(())
    }

    /// Reconstruct immutable history DTOs from the original source journal, without
    /// a full Revision owner or materializing an inverse plan.
    pub fn native_history528(&self) -> Result<crate::SourceNativeHistory528> {
        self.authority.require(Permission::HistoryRead)?;
        self.certified_native_history529()
    }

    pub(crate) fn native_watch_semantics529(&self) -> Result<&kernel_schema::SemanticContext> {
        Ok(self.pinned_source467()?.source_semantic_context460())
    }

    pub(crate) fn native_watch_registry529(&self) -> &kernel_semantics::SemanticRegistry {
        self.runtime.semantic_registry()
    }

    pub(crate) fn native_watch_wait529(
        &self,
        relations: impl IntoIterator<Item = crate::RelationId>,
    ) -> kernel_plan::RuntimeRevisionPublicationWaitHandle {
        self.runtime
            .native_watch_wait_handle529(relations.into_iter().map(Into::into))
    }

    pub(crate) fn native_watch_visit_relation_rows937(
        &self,
        relation: crate::RelationId,
        visitor: &mut impl FnMut(&[crate::Value]) -> Result<()>,
    ) -> Result<()> {
        let pinned = self.pinned_source467()?;
        let reader = pinned.pinned_relation_reader().map_err(|error| {
            Error::new(
                ErrorKind::Recovery,
                format!("native watch cannot pin physical relation reader: {error:?}"),
            )
        })?;
        let mut visitor_error = None;
        let result =
            kernel_query::RelationReadSource::visit_rows(&reader, relation.into(), &mut |row| {
                let converted = row
                    .iter()
                    .cloned()
                    .map(Into::into)
                    .collect::<Vec<crate::Value>>();
                if let Err(error) = visitor(&converted) {
                    visitor_error = Some(error);
                    return Err(kernel_query::RelQueryError::InvalidRevisionTransition);
                }
                Ok(())
            });
        if let Some(error) = visitor_error {
            return Err(error);
        }
        result.map_err(|error| {
            Error::new(
                ErrorKind::Recovery,
                format!("native watch source relation visitation failed: {error:?}"),
            )
        })
    }

    pub(crate) fn native_watch_begin934(
        &self,
        source: RevisionId,
    ) -> Result<kernel_plan::NativeSourceWatchCursor934> {
        self.runtime
            .begin_source_watch_cursor934(
                self.pinned_source467()?,
                kernel_types::RevisionId::new(source.raw()),
            )
            .map_err(|error| {
                Error::new(
                    ErrorKind::Recovery,
                    format!("native watch forward certification failed: {error:?}"),
                )
            })
    }

    pub(crate) fn native_watch_causal_floor935(&self) -> Result<RevisionId> {
        self.runtime
            .source_watch_causal_floor935(self.pinned_source467()?)
            .map(|floor| RevisionId::new(floor.raw()))
            .map_err(|error| {
                Error::new(
                    ErrorKind::Recovery,
                    format!("native watch causal coverage floor unavailable: {error:?}"),
                )
            })
    }

    pub(crate) fn native_watch_page934(
        &self,
        cursor: &mut kernel_plan::NativeSourceWatchCursor934,
    ) -> Result<crate::SourceNativeHistory528> {
        let effects = self
            .runtime
            .source_watch_page934(self.pinned_source467()?, cursor, 64)
            .map_err(|error| {
                Error::new(
                    ErrorKind::Recovery,
                    format!("native watch bounded source page failed: {error:?}"),
                )
            })?;
        Ok(crate::SourceNativeHistory528::from_issued(
            cursor.target().into(),
            effects,
        ))
    }

    pub(crate) fn native_migratable_watch_page1086(
        &self,
        cursor: &mut kernel_plan::NativeSourceWatchCursor934,
        original: &kernel_schema::SemanticContext,
        relations: &BTreeSet<kernel_types::SemanticId>,
    ) -> Result<crate::SourceNativeHistory528> {
        let effects = self
            .runtime
            .source_migratable_watch_page1086(
                self.pinned_source467()?,
                cursor,
                64,
                original,
                relations,
            )
            .map_err(|error| {
                Error::new(
                    ErrorKind::WatchUnavailable,
                    format!("migratable watch bounded source page failed: {error:?}"),
                )
            })?;
        Ok(crate::SourceNativeHistory528::from_issued(
            cursor.target().into(),
            effects,
        ))
    }

    pub(crate) fn certified_native_history529(&self) -> Result<crate::SourceNativeHistory528> {
        let pinned = self.pinned_source467()?;
        let receipts = self
            .runtime
            .source_causal_history639(pinned)
            .map_err(|error| {
                Error::new(
                    ErrorKind::Recovery,
                    format!("native history cannot certify pinned source root: {error:?}"),
                )
            })?;
        let effects = self
            .runtime
            .revision_history(kernel_types::RevisionId::new(self.revision().raw()))
            .map_err(|error| {
                Error::new(
                    ErrorKind::Recovery,
                    format!("native historical journal unavailable: {error:?}"),
                )
            })?
            .ok_or_else(|| {
                Error::new(
                    ErrorKind::Recovery,
                    "native historical source journal does not cover pinned revision",
                )
            })?;
        let issued = receipts
            .into_iter()
            .map(|receipt| {
                (
                    receipt.effect_id,
                    (
                        receipt.transaction_id.raw(),
                        receipt.source_revision.raw(),
                        receipt.target_revision.raw(),
                        receipt.prerequisites,
                    ),
                )
            })
            .collect::<std::collections::BTreeMap<_, _>>();
        let journal = effects
            .iter()
            .map(|effect| {
                (
                    effect.effect_id,
                    (
                        effect.transaction_id.raw(),
                        effect.source_revision.raw(),
                        effect.target_revision.raw(),
                        effect.prerequisites.clone(),
                    ),
                )
            })
            .collect::<std::collections::BTreeMap<_, _>>();
        if issued != journal || journal.len() != effects.len() {
            return Err(Error::new(
                ErrorKind::Recovery,
                "native history disagrees with source-certified causal ideal",
            ));
        }
        Ok(crate::SourceNativeHistory528::from_issued(
            self.revision(),
            effects,
        ))
    }

    /// Source-issued Γ-REIC causal receipts for this exact pinned native head.
    /// Rejects a pinned root that has ceased to be the live head; no Revision is decoded.
    pub fn causal_history639(&self) -> Result<crate::SourceCausalHistory639> {
        self.authority.require(Permission::HistoryRead)?;
        let receipts = self
            .runtime
            .source_causal_history639(self.pinned_source467()?)
            .map_err(|error| {
                Error::new(
                    ErrorKind::Recovery,
                    format!("source causal history authority unavailable: {error:?}"),
                )
            })?;
        Ok(crate::SourceCausalHistory639::from_issued(
            self.revision(),
            receipts,
        ))
    }

    /// Requires this exact pinned Physical/B1 root to remain the committed head.
    pub fn source_head_inverse_requirements640(
        &self,
    ) -> Result<Option<crate::SourceHeadInverse640>> {
        self.authority.require(Permission::HistoryRead)?;
        let issued = self
            .runtime
            .source_head_inverse_requirements640(self.pinned_source467()?)
            .map_err(|error| {
                Error::new(
                    ErrorKind::Recovery,
                    format!("source HEAD inverse requirements unavailable: {error:?}"),
                )
            })?;
        Ok(issued.map(crate::SourceHeadInverse640::from_issued))
    }

    #[must_use]
    pub fn schema_revision(&self) -> u64 {
        self.live_snapshot
            .as_ref()
            .expect("pinned source-native context")
            .source_semantic_context460()
            .schema
            .revision
            .raw()
    }

    pub fn prepare(&self, query: &Query) -> Result<PreparedQuery> {
        let lowered = self.hosted_bridged_query530(query)?;
        prepare_rowless_source468(
            self.pinned_source467()?,
            self.runtime.semantic_registry(),
            &self.authority,
            &lowered,
        )
    }

    /// Release the durable owner while retaining an immutable, source-pinned
    /// Physical/B1 read view and its already-certified semantic registry.
    /// Other references to Database/ReadContext may still retain the writer.
    pub fn detach_source_native468(self) -> Result<DetachedReadContext468> {
        if self.schema_bridge.is_some() {
            return Err(Error::new(
                ErrorKind::ContractNotRepresentable,
                "transported contract cannot be detached as a current-epoch read view",
            ));
        }
        let source = self.pinned_source467()?.clone();
        Ok(DetachedReadContext468 {
            source: kernel_plan::RuntimeReadSource1054::Checkpoint(source),
            registry: self.runtime.semantic_registry().clone(),
            authority: self.authority.clone(),
            database_identity: self.database_identity,
        })
    }

    /// Source-native object collection, detached from durable writer ownership.
    pub fn objects<E: crate::Object>(&self) -> Result<SourceObjectSet469<E>> {
        self.clone()
            .detach_source_native468()?
            .source_objects469::<E>()
    }

    pub fn execute(&self, query: &Query) -> Result<RelationResult> {
        self.execute_prepared(&self.prepare(query)?)
    }

    /// Source-bound typed historical-reference lookup over B1 postings.
    /// This admits Bag duplicates, but makes no assertion that the relation
    /// is an object owner. Object ownership is checked by the separate
    /// `object_identity_rows468` entry point below.
    pub fn typed_identity_rows468(
        &self,
        relation: RelationId,
        identity_column: usize,
        entity_type: crate::TypeId,
        identity: u128,
    ) -> Result<Vec<Row>> {
        let schema = self.schema()?;
        let relation_schema = schema.relation(relation).ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidSchema,
                "object identity relation is absent from pinned schema",
            )
        })?;
        if relation_schema.columns().get(identity_column)
            != Some(&crate::Type::Scalar(
                crate::ScalarType::HistoricalEntityRef(entity_type),
            ))
        {
            return Err(Error::new(
                ErrorKind::TypeMismatch,
                "object identity column is not the requested typed historical entity reference",
            ));
        }
        // Read authorization is identical to an ordinary relation scan: no
        // unvalidated index selector may bypass the prepared footprint.
        let scan = Query::scan(relation);
        self.prepare(&scan)?;
        let source = self.pinned_source467()?;
        let relation_id: kernel_types::SemanticId = relation.into();
        let witness = source
            .root_issued_relation_source(relation_id)
            .map_err(|error| {
                Error::new(
                    ErrorKind::InvariantViolation,
                    format!("pinned Physical root cannot issue typed object index: {error:?}"),
                )
            })?;
        let binding = source.bind_source_epoch([relation_id]).map_err(|error| {
            Error::new(
                ErrorKind::InvariantViolation,
                format!("pinned Physical object source mismatch: {error:?}"),
            )
        })?;
        if witness.revision() != source.source_revision_id460()
            || witness.occurrence_count()
                != kernel_query::RelationReadSource::row_count(binding.reader(), relation_id)
                    .map_err(|error| {
                        Error::new(
                            ErrorKind::InvariantViolation,
                            format!("object source cardinality unavailable: {error:?}"),
                        )
                    })?
        {
            return Err(Error::new(
                ErrorKind::InvariantViolation,
                "typed object B1 index does not certify the pinned Physical occurrence count",
            ));
        }
        let requested_type = kernel_types::SemanticId::new(entity_type.raw());
        let requested_id = kernel_types::EntityId::new(identity);
        let mut rows = Vec::new();
        // Postings iterate stable-handle order; public Bag results must follow
        // the pinned B1 occurrence order, which can differ after updates.
        let mut positions =
            witness.typed_entity_positions(identity_column, requested_type, requested_id);
        positions.sort_unstable();
        if positions.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err(Error::new(
                ErrorKind::InvariantViolation,
                "typed object B1 index repeats a source occurrence position",
            ));
        }
        for position in positions {
            let handle = witness
                .occurrence_handle_at_position(position)
                .ok_or_else(|| {
                    Error::new(
                        ErrorKind::InvariantViolation,
                        "typed object B1 position has no source-issued handle",
                    )
                })?;
            let row = kernel_revision::RelationMutationSource::row_at_handle(
                binding.reader(),
                relation_id,
                handle,
            )
            .ok_or_else(|| {
                Error::new(
                    ErrorKind::InvariantViolation,
                    "typed object B1 handle is missing from pinned Physical root",
                )
            })?;
            match row.get(identity_column) {
                Some(kernel_model::Value::HistoricalEntityId { entity_type, id })
                    if *entity_type == requested_type && *id == requested_id =>
                {
                    rows.push(row.iter().cloned().map(Into::into).collect());
                }
                _ => {
                    return Err(Error::new(
                        ErrorKind::InvariantViolation,
                        "typed object postings disagree with pinned Physical row",
                    ));
                }
            }
        }
        Ok(rows)
    }

    /// Object identity read admitted against the authoritative *object*
    /// definition (owner relation, entity type, semantic identity column).
    /// Returns raw, source-certified field rows; nested Many/Ref binding is
    /// not asserted by this method.
    pub fn object_identity_rows468(
        &self,
        relation: RelationId,
        identity_column: usize,
        entity_type: crate::TypeId,
        identity: u128,
    ) -> Result<Vec<Row>> {
        let source = self.pinned_source467()?;
        let authoritative = &source.source_semantic_context460().schema;
        let object = authoritative.object(relation.into()).ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidSchema,
                "relation has no authoritative object definition",
            )
        })?;
        let relation_schema = self.schema()?.relation(relation).cloned().ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidSchema,
                "object owner is absent from pinned relation schema",
            )
        })?;
        if object.entity_type != kernel_types::SemanticId::new(entity_type.raw())
            || relation_schema
                .column_ids()
                .get(identity_column)
                .map(|column| column.raw())
                != Some(object.identity_column.raw())
        {
            return Err(Error::new(
                ErrorKind::TypeMismatch,
                "requested object identity does not match source-certified object owner",
            ));
        }
        self.typed_identity_rows468(relation, identity_column, entity_type, identity)
    }

    pub fn execute_prepared(&self, prepared: &PreparedQuery) -> Result<RelationResult> {
        execute_rowless_source468(
            self.pinned_source467()?,
            self.runtime.semantic_registry(),
            &self.authority,
            prepared,
        )
    }
}

/// Immutable rowless reader detached from the directory-exclusive durable
/// writer. Retains exactly one pinned Physical/B1 root and a shared immutable
/// semantic registry; it cannot commit, change schema or access the live head.
#[derive(Debug, Clone)]
pub struct DetachedReadContext468 {
    pub(crate) source: kernel_plan::RuntimeReadSource1054,
    pub(crate) registry: kernel_semantics::SemanticRegistry,
    pub(crate) authority: RuntimeAuthority,
    pub(crate) database_identity: u64,
}

impl DetachedReadContext468 {
    pub(crate) const fn runtime_authority472(&self) -> &RuntimeAuthority {
        &self.authority
    }

    #[must_use]
    pub fn revision(&self) -> RevisionId {
        RevisionId::new(self.source.source_revision_id460().raw())
    }

    pub fn schema(&self) -> Result<SchemaView> {
        self.authority.require(Permission::ModelRead)?;
        Ok(SchemaView::from_kernel(
            &self.source.source_semantic_context460().schema,
        ))
    }

    pub fn prepare(&self, query: &Query) -> Result<PreparedQuery> {
        if let Some(snapshot) = self.source.checkpoint() {
            return prepare_rowless_source468(snapshot, &self.registry, &self.authority, query);
        }
        prepare_bound_read1054(
            self.source.source_schema_binding462(),
            &self.registry,
            &self.authority,
            query,
        )
    }

    pub fn execute(&self, query: &Query) -> Result<RelationResult> {
        self.execute_prepared(&self.prepare(query)?)
    }

    pub fn execute_prepared(&self, prepared: &PreparedQuery) -> Result<RelationResult> {
        self.with_prepared_source1709(prepared, |source, context| {
            evaluate_bound_read1054(source, context, &self.registry, prepared)
        })
    }

    pub(crate) fn count_source_scan1709(&self, query: &Query) -> Result<usize> {
        let prepared = self.prepare(query)?;
        self.with_prepared_source1709(&prepared, |source, context| {
            prepared
                .inner
                .scan_cardinality1709(source, context)
                .map_err(|error| {
                    Error::new(
                        ErrorKind::Query,
                        format!("source-native prepared read failed: {error:?}"),
                    )
                    .with_query(prepared.node, prepared.source)
                })
        })
    }

    fn with_prepared_source1709<T>(
        &self,
        prepared: &PreparedQuery,
        evaluate: impl FnOnce(
            &dyn kernel_query::RelationReadSource,
            &kernel_schema::SemanticContext,
        ) -> Result<T>,
    ) -> Result<T> {
        let footprint = prepared.footprint.as_ref().ok_or_else(|| {
            Error::new(
                ErrorKind::InvariantViolation,
                "source-native prepared query lacks read footprint",
            )
        })?;
        self.authority.require_read_footprint(footprint)?;
        if let Some(snapshot) = self.source.checkpoint() {
            let binding = bind_prepared_source1709(snapshot, prepared)?;
            evaluate(binding.reader(), snapshot.source_semantic_context460())
        } else {
            evaluate(&self.source, self.source.source_semantic_context460())
        }
    }
}

/// Detached historical world. It deliberately has no transaction or Plan
/// admission capability. Derived objects retain the same read-only authority.
#[derive(Debug, Clone)]
pub struct HistoricalReadContext1043 {
    reader: DetachedReadContext468,
    history: Option<kernel_plan::RuntimeHistoricalHistory1043>,
}

impl HistoricalReadContext1043 {
    pub fn revision(&self) -> RevisionId {
        self.reader.revision()
    }
    pub fn schema(&self) -> Result<SchemaView> {
        self.reader.schema()
    }
    pub fn prepare(&self, query: &Query) -> Result<PreparedQuery> {
        self.reader.prepare(query)
    }
    pub fn execute(&self, query: &Query) -> Result<RelationResult> {
        self.reader.execute(query)
    }
    pub fn execute_prepared(&self, prepared: &PreparedQuery) -> Result<RelationResult> {
        self.reader.execute_prepared(prepared)
    }
    pub fn objects<E: crate::Object>(&self) -> Result<SourceObjectSet469<E>> {
        self.reader.source_objects469::<E>()
    }
    pub fn history(&self) -> Result<crate::SourceNativeHistory528> {
        self.reader.authority.require(Permission::HistoryRead)?;
        let history = self.history.as_ref().ok_or_else(|| {
            Error::new(
                ErrorKind::Recovery,
                "historical causal ideal unavailable at this revision",
            )
        })?;
        Ok(crate::SourceNativeHistory528::from_issued(
            self.revision(),
            history.effects(),
        ))
    }
}

/// A typed, source-pinned object read. The decoded Rust value contains its
/// ordinary fields; `Ref<T>` fields inside it remain identity values. Explicit
/// `ref_field` / `many_field` traversals carry the *same* detached reader,
/// never an implicit full `Revision` or a second retained relation catalog.
#[derive(Debug, Clone)]
pub struct SourceObject469<E: crate::Object> {
    value: E,
    row: Row,
    reader: DetachedReadContext468,
}

impl<E: crate::Object> SourceObject469<E> {
    #[must_use]
    pub fn value(&self) -> &E {
        &self.value
    }

    #[must_use]
    pub fn into_value(self) -> E {
        self.value
    }

    pub fn identity(&self) -> Result<crate::Id<E>> {
        let column = E::identity_column().ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidSchema,
                "source object lacks typed identity column",
            )
        })?;
        match self.row.get(column) {
            Some(crate::Value::HistoricalEntityRef(r)) if r.entity_type == E::type_id() => {
                Ok(crate::Id::new(r.id))
            }
            _ => Err(Error::new(
                ErrorKind::InvariantViolation,
                "decoded source object identity differs from authoritative field",
            )),
        }
    }

    /// Resolve a declared required/optional reference by field name. A
    /// dangling non-null reference is rejected; no current-head lookup occurs.
    pub fn ref_field<T: crate::Object>(&self, name: &str) -> Result<Option<SourceObject469<T>>> {
        let fields = E::fields();
        let (column, field) = fields
            .iter()
            .enumerate()
            .find(|(_, field)| field.name() == name)
            .ok_or_else(|| {
                Error::new(
                    ErrorKind::InvalidSchema,
                    "source object has no relationship with this field name",
                )
            })?;
        let optional = match field.role() {
            crate::ObjectFieldRole::Reference {
                target_type,
                target_relation,
                target_identity_column,
            } if target_type == T::type_id()
                && target_relation == T::relation_id()
                && Some(target_identity_column) == T::identity_column() =>
            {
                false
            }
            crate::ObjectFieldRole::OptionalReference {
                target_type,
                target_relation,
                target_identity_column,
            } if target_type == T::type_id()
                && target_relation == T::relation_id()
                && Some(target_identity_column) == T::identity_column() =>
            {
                true
            }
            _ => {
                return Err(Error::new(
                    ErrorKind::TypeMismatch,
                    "source object field does not declare the requested target reference",
                ));
            }
        };
        let reference = match self.row.get(column) {
            Some(crate::Value::HistoricalEntityRef(reference)) if !optional => Some(*reference),
            Some(crate::Value::Option(Some(value))) if optional => match value.as_ref() {
                crate::Value::HistoricalEntityRef(reference) => Some(*reference),
                _ => {
                    return Err(Error::new(
                        ErrorKind::InvariantViolation,
                        "source object optional reference carries the wrong value type",
                    ));
                }
            },
            Some(crate::Value::Option(None)) if optional => None,
            _ => {
                return Err(Error::new(
                    ErrorKind::InvariantViolation,
                    "source object reference disagrees with its declared cardinality",
                ));
            }
        };
        let Some(reference) = reference else {
            return Ok(None);
        };
        if reference.entity_type != T::type_id() {
            return Err(Error::new(
                ErrorKind::TypeMismatch,
                "source object reference has a different target entity type",
            ));
        }
        self.reader
            .source_objects469::<T>()?
            .get(crate::Id::new(reference.id))?
            .map(Some)
            .ok_or_else(|| {
                Error::new(
                    ErrorKind::Cardinality,
                    "source object required reference points to an absent target",
                )
            })
    }

    /// Follow one registered Many relationship through its authoritative edge
    /// relation. The ordinary query evaluator owns Bag multiplicity and order.
    pub fn many_field<T: crate::Object>(&self, name: &str) -> Result<Vec<SourceObject469<T>>> {
        self.many_query471::<T>(name)?.all_source()
    }

    /// A pinned typed selector for the same validated virtual relationship.
    pub fn many_query471<T: crate::Object>(&self, name: &str) -> Result<SourceObjectQuery471<T>> {
        let relationship = E::many_fields()
            .into_iter()
            .find(|field| field.name() == name)
            .ok_or_else(|| {
                Error::new(
                    ErrorKind::InvalidSchema,
                    "source object has no declared Many relationship with this name",
                )
            })?;
        if relationship.target_type() != T::type_id()
            || relationship.target_relation() != T::relation_id()
        {
            return Err(Error::new(
                ErrorKind::TypeMismatch,
                "source Many relationship has a different target object type",
            ));
        }
        let schema = self.reader.schema()?;
        let edge = schema.relation(relationship.relation()).ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidSchema,
                "source Many edge is absent from pinned schema",
            )
        })?;
        if edge.columns().len() != 4
            || edge.columns()[0]
                != crate::Type::Scalar(crate::ScalarType::HistoricalEntityRef(E::type_id()))
            || edge.columns()[1]
                != crate::Type::Scalar(crate::ScalarType::HistoricalEntityRef(T::type_id()))
            || edge.columns()[2]
                != crate::Type::Scalar(crate::ScalarType::LiveEntityRef(E::type_id()))
            || edge.columns()[3]
                != crate::Type::Scalar(crate::ScalarType::LiveEntityRef(T::type_id()))
        {
            return Err(Error::new(
                ErrorKind::InvalidSchema,
                "source Many edge does not have the registered typed endpoint shape",
            ));
        }
        let equivalences = match edge.semantics() {
            crate::RelationSemantics::Bag {
                column_equivalences,
            }
            | crate::RelationSemantics::Set {
                column_equivalences,
            } => column_equivalences,
        };
        if equivalences.first() != Some(&relationship.source_equivalence())
            || equivalences.get(1) != Some(&relationship.target_equivalence())
            || equivalences.get(2) != Some(&relationship.source_live_equivalence())
            || equivalences.get(3) != Some(&relationship.target_live_equivalence())
        {
            return Err(Error::new(
                ErrorKind::InvalidSchema,
                "source Many edge equivalence certificates differ from owner schema",
            ));
        }
        self.reader.source_objects469::<T>()?;
        let identity = T::identity_column().ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidSchema,
                "source Many target has no identity column",
            )
        })?;
        let edges = Query::scan(relationship.relation()).filter_eq(
            0,
            crate::Value::HistoricalEntityRef(crate::EntityRef {
                entity_type: E::type_id(),
                id: self.identity()?.raw(),
            }),
            relationship.source_equivalence(),
        );
        let query = Query::scan(T::relation_id())
            .join_eq(edges, identity, 1, relationship.target_equivalence())
            .project((0..T::fields().len()).collect::<Vec<_>>());
        SourceObjectQuery471::new(self.reader.clone(), query)
    }
}

/// One typed source query for identity references and Many traversals. Its
/// evaluator is the existing prepared relational engine and source read footprint.
#[derive(Debug, Clone)]
pub struct SourceObjectQuery471<E: crate::Object> {
    reader: DetachedReadContext468,
    scoped942: Option<crate::SourceScopedRead488>,
    relation: crate::Relation<E>,
    inner: crate::RelationQuery<E>,
    error: Option<Error>,
}

impl<E: crate::Object> SourceObjectQuery471<E> {
    pub(crate) fn new(reader: DetachedReadContext468, query: Query) -> Result<Self> {
        reader.source_objects469::<E>()?;
        let view = reader.schema()?;
        let relation = view.relation(E::relation_id()).ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidSchema,
                "source query target absent from pinned schema",
            )
        })?;
        let relation = crate::Relation::from_schema(relation);
        Ok(Self {
            reader,
            scoped942: None,
            inner: crate::RelationQuery::__from_raw(relation.clone(), query),
            relation,
            error: None,
        })
    }

    pub(crate) fn new_scoped942(reader: crate::SourceScopedRead488, query: Query) -> Result<Self> {
        let mut result = Self::new(reader.formation_reader942().clone(), query)?;
        result.scoped942 = Some(reader);
        Ok(result)
    }

    pub(crate) fn exact_scoped942(
        reader: crate::SourceScopedRead488,
        id: crate::Id<E>,
    ) -> Result<Self> {
        let mut result = Self::exact(reader.formation_reader942().clone(), id)?;
        result.scoped942 = Some(reader);
        Ok(result)
    }

    pub(crate) fn exact(reader: DetachedReadContext468, id: crate::Id<E>) -> Result<Self> {
        let view = reader.schema()?;
        let relation = view.relation(E::relation_id()).ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidSchema,
                "source reference target absent from pinned schema",
            )
        })?;
        let column = E::identity_column().ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidSchema,
                "source reference target lacks typed identity",
            )
        })?;
        let equivalence = crate::Relation::<E>::from_schema(relation)
            .equivalence_at(column)
            .ok_or_else(|| {
                Error::new(
                    ErrorKind::InvalidSchema,
                    "source reference target lacks identity equivalence",
                )
            })?;
        let query = Query::scan(E::relation_id()).filter_eq(
            column,
            crate::Value::HistoricalEntityRef(crate::EntityRef {
                entity_type: E::type_id(),
                id: id.raw(),
            }),
            equivalence,
        );
        Self::new(reader, query)
    }

    #[must_use]
    pub fn where_<F, P>(mut self, predicate: F) -> Self
    where
        F: FnOnce(&E::Proxy) -> P,
        P: crate::ObjectPredicate<E>,
    {
        if self.error.is_none() {
            let proxy = E::proxy(self.relation.clone());
            match predicate(&proxy).apply(self.inner.clone().raw(), &self.relation) {
                Ok(query) => {
                    self.inner = crate::RelationQuery::__from_raw(self.relation.clone(), query)
                }
                Err(error) => self.error = Some(error),
            }
        }
        self
    }

    #[must_use]
    pub fn top<F, V>(mut self, k: usize, field: F) -> Self
    where
        F: FnOnce(&E::Proxy) -> crate::Field<E, V>,
        V: crate::OrderedObjectValue,
    {
        if self.error.is_none() {
            let proxy = E::proxy(self.relation.clone());
            self.inner = self.inner.top(field(&proxy), k);
        }
        self
    }

    #[must_use]
    pub fn bottom<F, V>(mut self, k: usize, field: F) -> Self
    where
        F: FnOnce(&E::Proxy) -> crate::Field<E, V>,
        V: crate::OrderedObjectValue,
    {
        if self.error.is_none() {
            let proxy = E::proxy(self.relation.clone());
            self.inner = self.inner.bottom(field(&proxy), k);
        }
        self
    }

    pub fn select<F, P>(self, projection: F) -> SourceObjectProjectionQuery940<E, P>
    where
        F: FnOnce(&E::Proxy) -> P,
        P: crate::Projection<E>,
    {
        let proxy = E::proxy(self.relation.clone());
        SourceObjectProjectionQuery940 {
            reader: self.reader,
            scoped942: self.scoped942,
            inner: self.inner.select(projection(&proxy)),
            prior_error: self.error,
        }
    }

    pub fn group_by<F, G>(self, key: F) -> SourceObjectGroupQuery940<E, G>
    where
        F: FnOnce(&E::Proxy) -> G,
        G: crate::GroupKey<E>,
    {
        let proxy = E::proxy(self.relation.clone());
        let key = key(&proxy);
        let error = self.error.or_else(|| {
            (!key.belongs_to(self.relation.id())).then(|| {
                Error::new(
                    ErrorKind::InvalidPlan,
                    "native source group key belongs to a different relation handle",
                )
            })
        });
        SourceObjectGroupQuery940 {
            reader: self.reader,
            scoped942: self.scoped942,
            relation: self.relation,
            inner: self.inner.raw(),
            key,
            error,
        }
    }

    #[must_use]
    pub const fn node_id(&self) -> crate::QueryNodeId {
        self.inner.node_id()
    }
    #[must_use]
    pub fn source(&self) -> crate::QuerySource {
        self.inner.source()
    }

    pub(crate) fn into_raw(self) -> Result<Query> {
        match self.error {
            Some(error) => Err(error),
            None => Ok(self.inner.raw()),
        }
    }

    fn all_source(&self) -> Result<Vec<SourceObject469<E>>> {
        if let Some(error) = &self.error {
            return Err(error.clone());
        }
        self.reader
            .source_objects469::<E>()?
            .query_raw(self.inner.clone().raw())
    }

    pub fn all(&self) -> Result<Vec<E>> {
        if let Some(scoped) = &self.scoped942 {
            if let Some(error) = &self.error {
                return Err(error.clone());
            }
            return scoped.read_query942(&self.inner.clone().raw(), |rows| {
                rows.rows()
                    .iter()
                    .map(|row| {
                        let mut value = E::from_row(row)?;
                        value.__bind_speculative_relations492(scoped)?;
                        Ok(value)
                    })
                    .collect()
            });
        }
        Ok(self
            .all_source()?
            .into_iter()
            .map(SourceObject469::into_value)
            .collect())
    }

    pub fn count(&self) -> Result<usize> {
        if let Some(error) = &self.error {
            return Err(error.clone());
        }
        let query = self
            .inner
            .clone()
            .raw()
            .count(crate::object::count_equivalence_id());
        if let Some(scoped) = &self.scoped942 {
            return scoped.read_query942(&query, crate::object::decode_exact_count471);
        }
        crate::object::decode_exact_count471(&self.reader.execute(&query)?)
    }

    pub fn first_or_none(&self) -> Result<Option<E>> {
        Ok(self.all()?.into_iter().next())
    }

    pub fn one_or_none(&self) -> Result<Option<E>> {
        match self.count()? {
            0 => Ok(None),
            1 => Ok(self.all()?.pop()),
            n => Err(Error::new(
                ErrorKind::Cardinality,
                format!("expected at most one source object, query returned {n}"),
            )),
        }
    }

    pub fn one(&self) -> Result<E> {
        self.one_or_none()?.ok_or_else(|| {
            Error::new(
                ErrorKind::Cardinality,
                "expected exactly one source object, query returned none",
            )
        })
    }
}

/// Native typed projection over the same pinned Physical/B1 authority as the object query.
/// Preparation and execution both validate the source read footprint.
#[derive(Debug, Clone)]
pub struct SourceObjectProjectionQuery940<E: crate::Object, P: crate::Projection<E>> {
    reader: DetachedReadContext468,
    scoped942: Option<crate::SourceScopedRead488>,
    inner: crate::TypedQuery<E, P>,
    prior_error: Option<Error>,
}

impl<E: crate::Object, P: crate::Projection<E>> SourceObjectProjectionQuery940<E, P> {
    #[must_use]
    pub fn distinct(mut self) -> Self {
        self.inner = self.inner.distinct();
        self
    }

    pub fn all(&self) -> Result<Vec<P::Output>> {
        if let Some(error) = &self.prior_error {
            return Err(error.clone());
        }
        if let Some(scoped) = &self.scoped942 {
            return scoped.read_query942(self.inner.raw(), |rows| self.inner.decode_result(rows));
        }
        self.inner.all(&self.reader)
    }

    pub fn count(&self) -> Result<usize> {
        if let Some(error) = &self.prior_error {
            return Err(error.clone());
        }
        if let Some(scoped) = &self.scoped942 {
            return scoped.read_query942(
                &self
                    .inner
                    .raw()
                    .clone()
                    .count(crate::object::count_equivalence_id()),
                crate::object::decode_exact_count471,
            );
        }
        self.inner.prepare(&self.reader)?;
        crate::object::decode_exact_count471(
            &self.reader.execute(
                &self
                    .inner
                    .raw()
                    .clone()
                    .count(crate::object::count_equivalence_id()),
            )?,
        )
    }

    pub fn first_or_none(&self) -> Result<Option<P::Output>> {
        if let Some(error) = &self.prior_error {
            return Err(error.clone());
        }
        if self.scoped942.is_some() {
            return Ok(self.all()?.into_iter().next());
        }
        self.inner.first_or_none(&self.reader)
    }

    pub fn one_or_none(&self) -> Result<Option<P::Output>> {
        if let Some(error) = &self.prior_error {
            return Err(error.clone());
        }
        if self.scoped942.is_some() {
            let mut result = self.all()?;
            return match result.len() {
                0 => Ok(None),
                1 => Ok(result.pop()),
                count => Err(Error::new(
                    ErrorKind::Cardinality,
                    format!("expected at most one speculative projection, got {count}"),
                )),
            };
        }
        self.inner.one_or_none(&self.reader)
    }

    pub fn one(&self) -> Result<P::Output> {
        if let Some(error) = &self.prior_error {
            return Err(error.clone());
        }
        if self.scoped942.is_some() {
            return self.one_or_none()?.ok_or_else(|| {
                Error::new(
                    ErrorKind::Cardinality,
                    "expected exactly one speculative projection",
                )
            });
        }
        self.inner.one(&self.reader)
    }

    #[must_use]
    pub const fn node_id(&self) -> crate::QueryNodeId {
        self.inner.node_id()
    }
    #[must_use]
    pub fn source(&self) -> crate::QuerySource {
        self.inner.source()
    }
}

/// Pinned Physical/B1 object grouping; grouping stays inside the semantic query IR.
#[derive(Debug, Clone)]
pub struct SourceObjectGroupQuery940<E: crate::Object, G: crate::GroupKey<E>> {
    reader: DetachedReadContext468,
    scoped942: Option<crate::SourceScopedRead488>,
    relation: crate::Relation<E>,
    inner: Query,
    key: G,
    error: Option<Error>,
}

impl<E: crate::Object, G: crate::GroupKey<E>> SourceObjectGroupQuery940<E, G> {
    #[must_use]
    pub fn count(self) -> SourceGroupedAggregateQuery940<G::Output, usize> {
        let width = self.key.columns().len();
        SourceGroupedAggregateQuery940 {
            reader: self.reader,
            scoped942: self.scoped942,
            inner: self.inner.group_count(
                self.key.columns(),
                self.key.equivalences(),
                crate::object::count_equivalence_id(),
            ),
            decode: crate::object::decode_group_count_row::<E, G>,
            aggregate_column: width,
            ordering: crate::object::count_ordering_id(),
            error: self.error,
        }
    }

    #[must_use]
    pub fn sum<F>(self, value: F) -> SourceGroupedAggregateQuery940<G::Output, f64>
    where
        F: FnOnce(&E::Proxy) -> crate::Field<E, f64>,
    {
        let proxy = E::proxy(self.relation.clone());
        let value = value(&proxy);
        let error = self.error.or_else(|| {
            (value.relation_id() != self.relation.id()).then(|| {
                Error::new(
                    ErrorKind::InvalidPlan,
                    "native source sum field belongs to a different relation",
                )
            })
        });
        let width = self.key.columns().len();
        SourceGroupedAggregateQuery940 {
            reader: self.reader,
            scoped942: self.scoped942,
            inner: self.inner.group_exact_f64_sum(
                self.key.columns(),
                self.key.equivalences(),
                value.column(),
                value.equivalence(),
            ),
            decode: crate::object::decode_group_sum_row::<E, G>,
            aggregate_column: width,
            ordering: crate::object::exact_f64_sum_ordering_id(),
            error,
        }
    }
}

/// An exact grouped result evaluated by the same prepared source relation engine.
#[derive(Debug, Clone)]
pub struct SourceGroupedAggregateQuery940<K, A> {
    reader: DetachedReadContext468,
    scoped942: Option<crate::SourceScopedRead488>,
    inner: Query,
    decode: fn(&Row) -> Result<(K, A)>,
    aggregate_column: usize,
    ordering: crate::OrderingId,
    error: Option<Error>,
}

impl<K, A> SourceGroupedAggregateQuery940<K, A> {
    #[must_use]
    pub fn top(mut self, k: usize) -> Self {
        self.inner = self.inner.top_k_with_ties(
            self.aggregate_column,
            self.ordering,
            crate::OrderDirection::Descending,
            k,
        );
        self
    }

    #[must_use]
    pub fn bottom(mut self, k: usize) -> Self {
        self.inner = self.inner.top_k_with_ties(
            self.aggregate_column,
            self.ordering,
            crate::OrderDirection::Ascending,
            k,
        );
        self
    }

    pub fn all(&self) -> Result<Vec<(K, A)>> {
        if let Some(error) = &self.error {
            return Err(error.clone());
        }
        if let Some(scoped) = &self.scoped942 {
            return scoped.read_query942(&self.inner, |rows| {
                rows.rows().iter().map(self.decode).collect()
            });
        }
        self.reader
            .execute(&self.inner)?
            .rows()
            .iter()
            .map(self.decode)
            .collect()
    }

    #[must_use]
    pub const fn node_id(&self) -> crate::QueryNodeId {
        self.inner.node_id()
    }
    #[must_use]
    pub fn source(&self) -> crate::QuerySource {
        self.inner.source()
    }
}

/// One typed scalar owner-field replacement, formed from a certified pinned
/// Physical/B1 owner row. The old and new row are carried only as the delta
/// itself; there is no separately retained target relation catalog.
#[derive(Debug, Clone)]
pub struct SourceObjectPatch472 {
    pub(crate) database_identity: u64,
    pub(crate) epoch: SourceNativeEpoch466,
    pub(crate) owner_id: u128,
    pub(crate) mutation: ExactRelationMutation,
}

impl SourceObjectPatch472 {
    pub(crate) fn validate_formation473(
        &self,
        database_identity: u64,
        reader: &DetachedReadContext468,
    ) -> Result<()> {
        if self.database_identity != database_identity
            || self.database_identity != reader.database_identity
            || self.epoch.source_revision != reader.revision()
            || self.epoch.source_context != *reader.source.source_semantic_context460()
        {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "source scalar patch is not issued by the pinned journal formation",
            ));
        }
        Ok(())
    }
}

/// Typed target extraction for a non-owning, direct object reference update.
/// This deliberately excludes `Many`/`OwnedMany`: they require closure and
/// lifecycle certificates, not a scalar row rewrite.
pub trait SourceReferenceValue474<T: crate::Object>: crate::ObjectValue {
    fn target_id474(&self) -> Option<crate::Id<T>>;
}

impl<T: crate::Object> SourceReferenceValue474<T> for crate::Ref<T> {
    fn target_id474(&self) -> Option<crate::Id<T>> {
        Some(self.id())
    }
}

impl<T: crate::Object> SourceReferenceValue474<T> for Option<crate::Ref<T>> {
    fn target_id474(&self) -> Option<crate::Id<T>> {
        self.as_ref().map(crate::Ref::id)
    }
}

/// A single direct-reference row replacement certified against a pinned
/// Physical/B1 owner AND target identity. This is not an ownership mutation
/// or a model-field write certificate.
#[derive(Debug, Clone)]
pub struct SourceReferencePatch474 {
    pub(crate) patch: SourceObjectPatch472,
    column: usize,
}

impl SourceReferencePatch474 {
    #[must_use]
    pub const fn column(&self) -> usize {
        self.column
    }
}

/// Only explicitly non-owning edge additions/removals can use the
/// source-issued relation-edge path. OwnedMany closure is not inferred.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceManyEdgeAction474 {
    Attach,
    Detach,
}

#[derive(Debug, Clone)]
pub struct SourceManyEdgePatch474 {
    pub(crate) patch: SourceObjectPatch472,
}

/// A pinned exclusive-ownership edge transition. `before`/`after` refer to
/// the same declared OwnedMany field; only the issued exact edge delta is
/// retained, not a second graph authority. Orphan deletion is not implicit.
#[derive(Debug, Clone)]
pub struct SourceOwnedEdgePatch475 {
    pub(crate) patch: SourceObjectPatch472,
}

/// A single object row pinned at source formation. Updates are made only to
/// certified scalar fields and coalesce into one Remove(old) / Insert(new).
/// The builder retains the immutable source reader, not a writer or Revision.
#[derive(Debug)]
pub struct SourceScalarPatchBuilder473<E: crate::Object> {
    reader: DetachedReadContext468,
    old: Row,
    new: Row,
    modified: BTreeSet<usize>,
    owner_id: u128,
    marker: std::marker::PhantomData<fn() -> E>,
}

pub(crate) fn certify_scalar_field531<E, V, F, P>(
    reader: &DetachedReadContext468,
    field: F,
    value: V,
) -> Result<(usize, crate::Value)>
where
    E: crate::Object,
    V: crate::ObjectValue,
    F: FnOnce(&E::Proxy) -> P,
    P: crate::ObjectPatchField<E, V>,
{
    let schema = reader.schema()?;
    let relation_schema = schema.relation(E::relation_id()).ok_or_else(|| {
        Error::new(
            ErrorKind::InvalidSchema,
            "source scalar patch owner relation is absent",
        )
    })?;
    let relation = crate::Relation::<E>::from_schema(relation_schema);
    let selected = field(&E::proxy(relation)).into_patch_field()?;
    if selected.relation_id() != E::relation_id() {
        return Err(Error::new(
            ErrorKind::InvalidPlan,
            "source scalar patch field belongs to another owner relation",
        ));
    }
    let column = selected.column();
    let fields = E::fields();
    let descriptor = fields.get(column).ok_or_else(|| {
        Error::new(
            ErrorKind::InvalidSchema,
            "source scalar patch field is outside owner shape",
        )
    })?;
    if !matches!(descriptor.role(), crate::ObjectFieldRole::Value) {
        return Err(Error::new(
            ErrorKind::InvalidPlan,
            "source scalar patch cannot change identities or references",
        ));
    }
    let column_type = relation_schema.columns().get(column).ok_or_else(|| {
        Error::new(
            ErrorKind::InvalidSchema,
            "source scalar patch column is absent",
        )
    })?;
    if !V::accepts(column_type) {
        return Err(Error::new(
            ErrorKind::TypeMismatch,
            "source scalar patch value differs from pinned column type",
        ));
    }
    Ok((column, value.into_value()))
}

/// One typed direct-reference field certificate, shared by pinned-owner
/// rewrites and an in-plan Carrier birth. Target occurrence proof is separate.
pub(crate) fn certify_reference_field532<E, T, V, F, P>(
    reader: &DetachedReadContext468,
    field: F,
    value: V,
) -> Result<(usize, crate::Value, Option<crate::Id<T>>)>
where
    E: crate::Object,
    T: crate::Object,
    V: SourceReferenceValue474<T>,
    F: FnOnce(&E::Proxy) -> P,
    P: crate::ObjectPatchField<E, V>,
{
    let schema = reader.schema()?;
    let relation = schema.relation(E::relation_id()).ok_or_else(|| {
        Error::new(
            ErrorKind::InvalidSchema,
            "source reference owner relation is absent",
        )
    })?;
    let selected =
        field(&E::proxy(crate::Relation::<E>::from_schema(relation))).into_patch_field()?;
    if selected.relation_id() != E::relation_id() {
        return Err(Error::new(
            ErrorKind::InvalidPlan,
            "source reference field belongs to another owner relation",
        ));
    }
    let column = selected.column();
    let fields = E::fields();
    let descriptor = fields.get(column).ok_or_else(|| {
        Error::new(
            ErrorKind::InvalidSchema,
            "source reference field is outside owner shape",
        )
    })?;
    let expected_role = V::role();
    if descriptor.role() != expected_role
        || !matches!(
            expected_role,
            crate::ObjectFieldRole::Reference { .. }
                | crate::ObjectFieldRole::OptionalReference { .. }
        )
    {
        return Err(Error::new(
            ErrorKind::InvalidPlan,
            "source reference mutation requires the exact declared direct Ref type",
        ));
    }
    if !relation.columns().get(column).is_some_and(V::accepts) {
        return Err(Error::new(
            ErrorKind::TypeMismatch,
            "source reference value does not match pinned field type",
        ));
    }
    let target = value.target_id474();
    Ok((column, value.into_value(), target))
}

impl<E: crate::Object> SourceScalarPatchBuilder473<E> {
    pub fn set<V, F, P>(&mut self, field: F, value: V) -> Result<&mut Self>
    where
        V: crate::ObjectValue,
        F: FnOnce(&E::Proxy) -> P,
        P: crate::ObjectPatchField<E, V>,
    {
        let (column, encoded) = certify_scalar_field531::<E, V, F, P>(&self.reader, field, value)?;
        if self.modified.contains(&column) {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "source scalar patch field was already written in this atomic update",
            ));
        }
        if self.new[column] == encoded {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "source scalar patch does not change the persisted value",
            ));
        }
        self.new[column] = encoded;
        self.modified.insert(column);
        Ok(self)
    }

    pub fn finish(self) -> Result<SourceObjectPatch472> {
        if self.modified.is_empty() {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "source scalar patch has no changed fields",
            ));
        }
        Ok(SourceObjectPatch472 {
            database_identity: self.reader.database_identity,
            owner_id: self.owner_id,
            epoch: SourceNativeEpoch466 {
                source_revision: self.reader.revision(),
                source_context: self.reader.source.source_semantic_context460().clone(),
                local_source_owner1042: None,
            },
            mutation: ExactRelationMutation {
                relation: E::relation_id(),
                removed: vec![self.old],
                inserted: vec![self.new],
            },
        })
    }
}

/// Atomic one-epoch scalar patch carrier. Multiple owners in one relation are
/// combined into one kernel relation delta. A duplicate source owner is not
/// implicitly rebased or overwritten: it must be edited via one builder.
#[derive(Debug, Clone)]
pub struct SourceScalarPatchBatch473 {
    pub(crate) database_identity: u64,
    pub(crate) epoch: SourceNativeEpoch466,
    pub(crate) mutations: BTreeMap<RelationId, ExactRelationMutation>,
    owners: BTreeSet<(RelationId, u128)>,
}

impl SourceScalarPatchBatch473 {
    #[must_use]
    pub fn from_patch(patch: SourceObjectPatch472) -> Self {
        let relation = patch.mutation.relation;
        Self {
            database_identity: patch.database_identity,
            epoch: patch.epoch,
            mutations: BTreeMap::from([(relation, patch.mutation)]),
            owners: BTreeSet::from([(relation, patch.owner_id)]),
        }
    }

    pub fn append(&mut self, patch: SourceObjectPatch472) -> Result<()> {
        if self.database_identity != patch.database_identity || self.epoch != patch.epoch {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "atomic source patch mixes owners or immutable source epochs",
            ));
        }
        let relation = patch.mutation.relation;
        let owner = (relation, patch.owner_id);
        if self.owners.contains(&owner) {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "atomic source patch writes one object occurrence more than once",
            ));
        }
        match self.mutations.entry(relation) {
            std::collections::btree_map::Entry::Occupied(mut entry) => {
                entry.get_mut().removed.extend(patch.mutation.removed);
                entry.get_mut().inserted.extend(patch.mutation.inserted);
            }
            std::collections::btree_map::Entry::Vacant(entry) => {
                entry.insert(patch.mutation);
            }
        }
        self.owners.insert(owner);
        Ok(())
    }
}

#[derive(Debug, Clone, Copy)]
struct SourceObjectCoordinates1076 {
    identity_column: usize,
    identity_equivalence: crate::EquivalenceId,
    exact_identity: bool,
}

/// A successful typed binding, not a cached permission or a row/result.
/// Only an exact source schema/registry epoch and the same Rust type may use it.
#[derive(Debug, Clone)]
pub(crate) struct SourceObjectReadBinding1076 {
    coordinates: SourceObjectCoordinates1076,
    schema: kernel_semantics::SchemaBinding,
    registry_epoch: kernel_semantics::RegistryValidationEpoch,
    rust_type: std::any::TypeId,
}

/// Read-only typed object collection issued from one immutable Physical/B1
/// root. It contains no writer or full semantic Revision.
#[derive(Debug, Clone)]
pub struct SourceObjectSet469<E: crate::Object> {
    reader: DetachedReadContext468,
    identity_column: usize,
    identity_equivalence: crate::EquivalenceId,
    exact_identity: bool,
    marker: std::marker::PhantomData<fn() -> E>,
}

impl<E: crate::Object> SourceObjectSet469<E> {
    fn new(reader: DetachedReadContext468) -> Result<Self> {
        let SourceObjectCoordinates1076 {
            identity_column,
            identity_equivalence,
            exact_identity,
        } = Self::certify_coordinates1076(&reader)?;
        Ok(Self {
            reader,
            identity_column,
            identity_equivalence,
            exact_identity,
            marker: std::marker::PhantomData,
        })
    }

    fn certify_coordinates1076(
        reader: &DetachedReadContext468,
    ) -> Result<SourceObjectCoordinates1076> {
        let _phase = cfmd_allocator::AllocationPhase::start("point1066_object_binding");
        let context = reader.source.source_semantic_context460();
        let schema = &context.schema;
        let identity_column = E::identity_column().ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidSchema,
                "source object type has no identity field",
            )
        })?;
        let object = schema.object(E::relation_id().into()).ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidSchema,
                "source object is not an authoritative object owner",
            )
        })?;
        if object.entity_type != kernel_types::SemanticId::new(E::type_id().raw())
            || object.identity_column.raw()
                != schema
                    .relation_column_id(E::relation_id().into(), identity_column)
                    .map_or(0, |column| column.raw())
        {
            return Err(Error::new(
                ErrorKind::TypeMismatch,
                "source object binding does not match authoritative object identity",
            ));
        }
        reader.authority.require(Permission::ModelRead)?;
        let definition = schema.relation(E::relation_id().into()).ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidSchema,
                "source object relation is absent from pinned schema",
            )
        })?;
        let fields = E::fields();
        let mut types =
            Vec::with_capacity_in(definition.columns.len(), cfmd_allocator::MetadataAllocation);
        types.extend(
            definition
                .columns
                .iter()
                .map(crate::schema::type_from_kernel),
        );
        if definition.columns.len() != fields.len() || !E::accepts(&types) {
            return Err(Error::new(
                ErrorKind::TypeMismatch,
                "source object relation shape is incompatible with Rust object",
            ));
        }
        // Exact field semantics, as in ObjectSet<E>::new; no positional
        // reinterpretation on a drifted schema.
        let column_equivalences = match &definition.semantics {
            kernel_schema::RelationSemantics::Bag {
                column_equivalences,
            }
            | kernel_schema::RelationSemantics::Set {
                column_equivalences,
            } => column_equivalences,
        };
        for (index, field) in fields.iter().enumerate() {
            let expected = crate::EquivalenceId::new(crate::object::__semantic_id(
                "cfmd.object.field-equivalence.v1",
                E::KEY,
                field.semantic_name(),
            ));
            let expected_column =
                crate::RelationColumnId::new(E::__field_id(field.semantic_name()).raw());
            let mismatch = || {
                Error::new(
                    ErrorKind::InvalidSchema,
                    "source object semantic column or Gamma differs from registered type",
                )
            };
            if column_equivalences.get(index).map(|id| id.raw()) != Some(expected.raw())
                || schema
                    .relation_column_id(E::relation_id().into(), index)
                    .map(|id| id.raw())
                    != Some(expected_column.raw())
            {
                return Err(mismatch());
            }
            let equivalence_matches = |id: crate::EquivalenceId, module| {
                context.environment.module(id.into())
                    == Some(
                        kernel_semantics::BuiltinSemanticModuleSpec::Equivalence {
                            module: equivalence_module(module),
                            implementation_revision: 0,
                        }
                        .digest(),
                    )
            };
            let matches = match field.equivalence() {
                crate::ObjectEquivalence::Primitive(module) => {
                    equivalence_matches(expected, module)
                }
                crate::ObjectEquivalence::OptionOf(module) => {
                    let inner = crate::EquivalenceId::new(crate::object::__semantic_id(
                        "cfmd.object.field-equivalence-inner.v1",
                        E::KEY,
                        field.semantic_name(),
                    ));
                    schema.structural_equivalence(expected.into())
                        == Some(&kernel_schema::StructuralEquivalenceDef::Option {
                            inner: inner.into(),
                        })
                        && equivalence_matches(inner, module)
                }
            };
            if !matches {
                return Err(mismatch());
            }
            if let Some(ordering) = field.ordering() {
                let id = crate::OrderingId::new(crate::object::__semantic_id(
                    "cfmd.object.field-ordering.v1",
                    E::KEY,
                    field.semantic_name(),
                ));
                if context.environment.module(id.into())
                    != Some(
                        kernel_semantics::BuiltinSemanticModuleSpec::Ordering {
                            module: ordering_module(ordering),
                            implementation_revision: 0,
                        }
                        .digest(),
                    )
                {
                    return Err(mismatch());
                }
            }
        }
        let identity_equivalence = crate::EquivalenceId::new(
            column_equivalences
                .get(identity_column)
                .ok_or_else(|| {
                    Error::new(
                        ErrorKind::InvalidSchema,
                        "source object has no identity equivalence",
                    )
                })?
                .raw(),
        );
        let exact_identity = definition.columns.get(identity_column)
            == Some(&kernel_schema::TypeExpr::Scalar(
                kernel_schema::ScalarType::HistoricalEntityId(E::type_id().into()),
            ))
            && reader
                .registry
                .resolve_primitive_equivalence(context, identity_equivalence.into())
                .is_ok_and(|resolved| {
                    resolved.is_some_and(|resolved| {
                        resolved.contract()
                            == kernel_semantics::EquivalenceModule::HistoricalEntityIdExact(
                                E::type_id().into(),
                            )
                    })
                });
        Ok(SourceObjectCoordinates1076 {
            identity_column,
            identity_equivalence,
            exact_identity,
        })
    }

    pub(crate) fn certify_read_binding1076(
        reader: &DetachedReadContext468,
    ) -> Result<SourceObjectReadBinding1076> {
        Ok(SourceObjectReadBinding1076 {
            coordinates: Self::certify_coordinates1076(reader)?,
            schema: reader.source.source_schema_binding462().clone(),
            registry_epoch: reader.registry.validation_epoch(),
            rust_type: std::any::TypeId::of::<E>(),
        })
    }

    pub(crate) fn identity_row_bound1076(
        reader: &DetachedReadContext468,
        binding: &SourceObjectReadBinding1076,
        id: crate::Id<E>,
    ) -> Result<Option<Row>> {
        if binding.rust_type != std::any::TypeId::of::<E>()
            || !binding
                .schema
                .same_authority(reader.source.source_schema_binding462())
            || !reader
                .registry
                .shares_validation_epoch(&binding.registry_epoch)
        {
            return Err(Error::new(
                ErrorKind::InvariantViolation,
                "typed point binding is not issued by this schema/registry epoch",
            ));
        }
        reader.authority.require(Permission::ModelRead)?;
        Self::identity_row_coordinates1076(reader, binding.coordinates, id)
    }

    /// Full-row typed identity selector over the SAME admitted source and filter
    /// as the relational evaluator. Only the already checked exact scalar Gamma
    /// contract can omit query IR construction. All columns are authorized even
    /// on absence; general or speculative/causal queries retain their evaluator.
    pub(crate) fn identity_row1066(&self, id: crate::Id<E>) -> Result<Option<Row>> {
        Self::identity_row_coordinates1076(
            &self.reader,
            SourceObjectCoordinates1076 {
                identity_column: self.identity_column,
                identity_equivalence: self.identity_equivalence,
                exact_identity: self.exact_identity,
            },
            id,
        )
    }

    fn identity_row_coordinates1076(
        reader: &DetachedReadContext468,
        coordinates: SourceObjectCoordinates1076,
        id: crate::Id<E>,
    ) -> Result<Option<Row>> {
        let _phase = cfmd_allocator::AllocationPhase::start("point1066_identity_read");
        let query = || {
            Query::scan(E::relation_id()).filter_eq(
                coordinates.identity_column,
                crate::Value::HistoricalEntityRef(crate::EntityRef {
                    entity_type: E::type_id(),
                    id: id.raw(),
                }),
                coordinates.identity_equivalence,
            )
        };
        let row = if coordinates.exact_identity {
            use kernel_query::RelationReadSource;
            let relation: kernel_types::SemanticId = E::relation_id().into();
            let context = reader.source.source_semantic_context460();
            let columns = context
                .schema
                .relation_column_ids(relation)
                .ok_or_else(|| {
                    Error::new(ErrorKind::InvalidSchema, "source object columns are absent")
                })?;
            reader
                .authority
                .require_full_relation1066(E::relation_id(), columns)?;
            let value = kernel_model::Value::HistoricalEntityId {
                entity_type: E::type_id().into(),
                id: kernel_types::EntityId::new(id.raw()),
            };
            let rows = if let Some(snapshot) = reader.source.checkpoint() {
                let bound = snapshot.bind_source_epoch([relation]).map_err(|error| {
                    Error::new(
                        ErrorKind::InvariantViolation,
                        format!("typed point source admission rejected: {error:?}"),
                    )
                })?;
                bound.reader().filter_equal(
                    relation,
                    coordinates.identity_column,
                    &value,
                    coordinates.identity_equivalence.into(),
                    context,
                    &reader.registry,
                )
            } else {
                reader.source.filter_equal(
                    relation,
                    coordinates.identity_column,
                    &value,
                    coordinates.identity_equivalence.into(),
                    context,
                    &reader.registry,
                )
            }
            .map_err(|error| query_error_at(&query(), &error))?;
            match rows.len() {
                0 => None,
                1 => Some(
                    rows.into_iter()
                        .next()
                        .expect("one source row")
                        .into_iter()
                        .map(Into::into)
                        .collect(),
                ),
                _ => {
                    return Err(Error::new(
                        ErrorKind::Cardinality,
                        "source object identity resolved to multiple owner occurrences",
                    ));
                }
            }
        } else {
            let mut rows = match reader.execute(&query())? {
                RelationResult::Bag(rows) | RelationResult::Set { rows, .. } => rows,
            };
            match rows.len() {
                0 => None,
                1 => rows.pop(),
                _ => {
                    return Err(Error::new(
                        ErrorKind::Cardinality,
                        "source object identity resolved to multiple owner occurrences",
                    ));
                }
            }
        };
        if coordinates.exact_identity && point1066_audit_enabled() {
            let expected = reader.execute(&query())?;
            if expected.rows() != row.as_slice() {
                return Err(Error::new(
                    ErrorKind::InvariantViolation,
                    "typed point differs from prepared full-row query",
                ));
            }
        }
        Ok(row)
    }

    fn query_raw(&self, query: Query) -> Result<Vec<SourceObject469<E>>> {
        let rows = self.reader.execute(&query)?;
        rows.rows()
            .iter()
            .map(|row| {
                let mut value = E::from_row(row)?;
                value.__bind_source_relations470(&self.reader)?;
                Ok(SourceObject469 {
                    value,
                    row: row.clone(),
                    reader: self.reader.clone(),
                })
            })
            .collect()
    }

    /// Pin one authoritative owner row for a typed, atomic scalar edit.
    /// The builder may touch multiple distinct Value fields but cannot edit
    /// identity, reference, ownership or virtual Many coordinates.
    pub fn patch473(&self, id: crate::Id<E>) -> Result<SourceScalarPatchBuilder473<E>> {
        self.reader.authority.reject_historical_write1043()?;
        let object = self.get(id)?.ok_or_else(|| {
            Error::new(
                ErrorKind::NotFound,
                "source scalar patch target object is absent",
            )
        })?;
        let owner_id = object.identity()?.raw();
        let old = object.row;
        Ok(SourceScalarPatchBuilder473 {
            reader: self.reader.clone(),
            new: old.clone(),
            old,
            modified: BTreeSet::new(),
            owner_id,
            marker: std::marker::PhantomData,
        })
    }

    /// Preserve the CONT472 one-field API through the same multi-field
    /// certificate. Both APIs use one validator and one exact delta issuer.
    pub fn stage_scalar_patch472<V, F, P>(
        &self,
        id: crate::Id<E>,
        field: F,
        value: V,
    ) -> Result<SourceObjectPatch472>
    where
        V: crate::ObjectValue,
        F: FnOnce(&E::Proxy) -> P,
        P: crate::ObjectPatchField<E, V>,
    {
        let mut builder = self.patch473(id)?;
        builder.set(field, value)?;
        builder.finish()
    }

    /// Certify a change to one direct, non-owning Ref/Option<Ref> field.
    /// Both endpoints are pinned to the same epoch for this public builder.
    pub fn stage_reference_patch474<T, V, F, P>(
        &self,
        id: crate::Id<E>,
        field: F,
        value: V,
    ) -> Result<SourceReferencePatch474>
    where
        T: crate::Object,
        V: SourceReferenceValue474<T>,
        F: FnOnce(&E::Proxy) -> P,
        P: crate::ObjectPatchField<E, V>,
    {
        self.stage_reference_patch_with_target532(id, field, value, false)
    }

    /// The in-plan caller must first independently certify an exact staged
    /// target Carrier birth; this flag never escapes the crate boundary.
    pub(crate) fn stage_reference_patch_with_target532<T, V, F, P>(
        &self,
        id: crate::Id<E>,
        field: F,
        value: V,
        staged_target: bool,
    ) -> Result<SourceReferencePatch474>
    where
        T: crate::Object,
        V: SourceReferenceValue474<T>,
        F: FnOnce(&E::Proxy) -> P,
        P: crate::ObjectPatchField<E, V>,
    {
        self.reader.authority.reject_historical_write1043()?;
        let source = self.get(id)?.ok_or_else(|| {
            Error::new(
                ErrorKind::NotFound,
                "source reference patch owner is absent from pinned Physical/B1",
            )
        })?;
        let (column, encoded, target) =
            certify_reference_field532::<E, T, V, F, P>(&self.reader, field, value)?;
        if !staged_target {
            if let Some(target_id) = target
                && self
                    .reader
                    .source_objects469::<T>()?
                    .get(target_id)?
                    .is_none()
            {
                return Err(Error::new(
                    ErrorKind::NotFound,
                    "source reference target is absent from the same pinned Physical/B1",
                ));
            }
        } else if target.is_none() {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "staged target certificate requires an actual reference",
            ));
        }
        let owner_id = source.identity()?.raw();
        let old = source.row;
        let mut new = old.clone();
        if new[column] == encoded {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "source reference patch makes no change",
            ));
        }
        new[column] = encoded;
        Ok(SourceReferencePatch474 {
            patch: SourceObjectPatch472 {
                database_identity: self.reader.database_identity,
                owner_id,
                epoch: SourceNativeEpoch466 {
                    source_revision: self.reader.revision(),
                    source_context: self.reader.source.source_semantic_context460().clone(),
                    local_source_owner1042: None,
                },
                mutation: ExactRelationMutation {
                    relation: E::relation_id(),
                    removed: vec![old],
                    inserted: vec![new],
                },
            },
            column,
        })
    }

    /// Issue one non-owning Many<T> edge, validated against both endpoint
    /// identities and the registered four-column edge relation in this epoch.
    /// Duplicate attachments and ambiguous duplicate detachments fail closed;
    /// OwnedMany requires orphan/closure witnesses and is not admitted here.
    pub fn stage_many_edge474<T: crate::Object>(
        &self,
        id: crate::Id<E>,
        field: &str,
        target: crate::Id<T>,
        action: SourceManyEdgeAction474,
    ) -> Result<SourceManyEdgePatch474> {
        self.reader.authority.reject_historical_write1043()?;
        let owner = self.get(id)?.ok_or_else(|| {
            Error::new(
                ErrorKind::NotFound,
                "source Many edge owner is absent from pinned Physical/B1",
            )
        })?;
        let relation = E::many_fields()
            .into_iter()
            .find(|f| f.name() == field)
            .ok_or_else(|| {
                Error::new(
                    ErrorKind::InvalidSchema,
                    "source object has no Many relationship with this field",
                )
            })?;
        if relation.is_owned() {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "source Many edge cannot bypass OwnedMany orphan/closure policy",
            ));
        }
        if relation.target_type() != T::type_id() || relation.target_relation() != T::relation_id()
        {
            return Err(Error::new(
                ErrorKind::TypeMismatch,
                "source Many edge target object type differs from declared contract",
            ));
        }
        owner.many_query471::<T>(field)?;
        if self.reader.source_objects469::<T>()?.get(target)?.is_none() {
            return Err(Error::new(
                ErrorKind::NotFound,
                "source Many edge target is absent from pinned Physical/B1",
            ));
        }
        let owner_id = owner.identity()?.raw();
        let owner_ref = crate::Value::HistoricalEntityRef(crate::EntityRef {
            entity_type: E::type_id(),
            id: owner_id,
        });
        let target_ref = crate::Value::HistoricalEntityRef(crate::EntityRef {
            entity_type: T::type_id(),
            id: target.raw(),
        });
        let matches = self.reader.execute(
            &Query::scan(relation.relation())
                .filter_eq(0, owner_ref.clone(), relation.source_equivalence())
                .filter_eq(1, target_ref.clone(), relation.target_equivalence()),
        )?;
        let occurrences = matches.rows().len();
        match action {
            SourceManyEdgeAction474::Attach if occurrences != 0 => {
                return Err(Error::new(
                    ErrorKind::InvalidPlan,
                    "source Many edge already exists",
                ));
            }
            SourceManyEdgeAction474::Detach if occurrences != 1 => {
                return Err(Error::new(
                    ErrorKind::InvalidPlan,
                    "source Many edge is absent or has ambiguous duplicates",
                ));
            }
            _ => {}
        }
        let row = vec![
            owner_ref,
            target_ref,
            crate::Value::LiveEntityRef(crate::EntityRef {
                entity_type: E::type_id(),
                id: lifecycle_entity_id(E::type_id(), owner_id).raw(),
            }),
            crate::Value::LiveEntityRef(crate::EntityRef {
                entity_type: T::type_id(),
                id: lifecycle_entity_id(T::type_id(), target.raw()).raw(),
            }),
        ];
        let (removed, inserted) = match action {
            SourceManyEdgeAction474::Attach => (vec![], vec![row]),
            SourceManyEdgeAction474::Detach => (vec![row], vec![]),
        };
        Ok(SourceManyEdgePatch474 {
            patch: SourceObjectPatch472 {
                database_identity: self.reader.database_identity,
                owner_id,
                epoch: SourceNativeEpoch466 {
                    source_revision: self.reader.revision(),
                    source_context: self.reader.source.source_semantic_context460().clone(),
                    local_source_owner1042: None,
                },
                mutation: ExactRelationMutation {
                    relation: relation.relation(),
                    removed,
                    inserted,
                },
            },
        })
    }

    /// Form one exclusive OwnedMany edge transition against pinned Physical/B1.
    /// `before` and `after` are owner IDs in this same declared OwnedMany
    /// relation. `None -> Some` attaches, `Some -> Some` moves atomically,
    /// `Some -> None` detaches only under OrphanPolicy::Keep.
    /// A delete-orphan transition must use a future certified closure issuer.
    pub fn stage_owned_edge475<T: crate::Object>(
        &self,
        field: &str,
        target: crate::Id<T>,
        before: Option<crate::Id<E>>,
        after: Option<crate::Id<E>>,
    ) -> Result<SourceOwnedEdgePatch475> {
        self.stage_owned_edge_checked475(field, target, before, after, false)
    }

    fn stage_owned_edge_checked475<T: crate::Object>(
        &self,
        field: &str,
        target: crate::Id<T>,
        before: Option<crate::Id<E>>,
        after: Option<crate::Id<E>>,
        allow_orphan_detach: bool,
    ) -> Result<SourceOwnedEdgePatch475> {
        if before.map(|id| id.raw()) == after.map(|id| id.raw()) {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "source owned edge must change the owner",
            ));
        }
        self.reader.authority.reject_historical_write1043()?;
        let edge = E::many_fields()
            .into_iter()
            .find(|item| item.name() == field)
            .ok_or_else(|| {
                Error::new(
                    ErrorKind::InvalidSchema,
                    "source owned field is not declared",
                )
            })?;
        let policy = edge.orphan_policy().ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidPlan,
                "source owned edge requires OwnedMany",
            )
        })?;
        if edge.target_type() != T::type_id() || edge.target_relation() != T::relation_id() {
            return Err(Error::new(
                ErrorKind::TypeMismatch,
                "source owned edge target does not match the declared object type",
            ));
        }
        let schema = &self.reader.source.source_semantic_context460().schema;
        let owned = schema
            .owned_relationship(edge.relation().into())
            .ok_or_else(|| {
                Error::new(
                    ErrorKind::InvalidSchema,
                    "source owned edge is absent from authoritative semantic schema",
                )
            })?;
        let correct_policy = matches!(
            (policy, owned.orphan_policy),
            (
                crate::OrphanPolicy::Keep,
                kernel_schema::OrphanPolicyDef::Keep
            ) | (
                crate::OrphanPolicy::DeleteIfUnowned,
                kernel_schema::OrphanPolicyDef::DeleteIfUnowned
            )
        );
        if owned.target_relation != T::relation_id().into()
            || schema.owned_target_column_binding(owned) != Some((1, T::type_id().into()))
            || !correct_policy
        {
            return Err(Error::new(
                ErrorKind::InvalidSchema,
                "source owned edge semantic target/policy binding is inconsistent",
            ));
        }
        if before.is_some()
            && after.is_none()
            && policy != crate::OrphanPolicy::Keep
            && !allow_orphan_detach
        {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "source owned detach requires certified delete-orphan closure",
            ));
        }
        if self.reader.source_objects469::<T>()?.get(target)?.is_none() {
            return Err(Error::new(
                ErrorKind::NotFound,
                "source owned target does not exist in pinned Physical/B1",
            ));
        }
        let mut before_owner_id = None;
        let mut after_owner_id = None;
        for (owner_id, output) in [(before, &mut before_owner_id), (after, &mut after_owner_id)] {
            if let Some(owner_id) = owner_id {
                let owner = self.get(owner_id)?.ok_or_else(|| {
                    Error::new(ErrorKind::NotFound, "source owned endpoint is absent")
                })?;
                owner.many_query471::<T>(field)?;
                *output = Some(owner.identity()?.raw());
            }
        }
        let incoming = schema
            .owned_relationships()
            .filter(|contract| contract.target_relation == T::relation_id().into())
            .try_fold(0usize, |total, contract| {
                self.reader
                    .authority
                    .require(Permission::ReadRelation(RelationId::new(
                        contract.relation.raw(),
                    )))?;
                let (column, kind) =
                    schema
                        .owned_target_column_binding(contract)
                        .ok_or_else(|| {
                            Error::new(
                                ErrorKind::InvalidSchema,
                                "source owned incoming index lacks a typed target binding",
                            )
                        })?;
                let witness = self
                    .reader
                    .source
                    .source_relation_b1_witness475(contract.relation)
                    .ok_or_else(|| {
                        Error::new(
                            ErrorKind::InvariantViolation,
                            "source owned incoming index lacks a pinned B1 witness",
                        )
                    })?;
                total
                    .checked_add(witness.typed_entity_occurrence_count(
                        column,
                        kind,
                        kernel_types::EntityId::new(target.raw()),
                    ))
                    .ok_or_else(|| {
                        Error::new(
                            ErrorKind::InvariantViolation,
                            "source owned incoming multiplicity overflow",
                        )
                    })
            })?;
        if incoming > 1 {
            return Err(Error::new(
                ErrorKind::Cardinality,
                "source owned target already violates exclusive ownership",
            ));
        }
        let target_ref = crate::Value::HistoricalEntityRef(crate::EntityRef {
            entity_type: T::type_id(),
            id: target.raw(),
        });
        let edge_row = |owner_id: u128| {
            vec![
                crate::Value::HistoricalEntityRef(crate::EntityRef {
                    entity_type: E::type_id(),
                    id: owner_id,
                }),
                target_ref.clone(),
                crate::Value::LiveEntityRef(crate::EntityRef {
                    entity_type: E::type_id(),
                    id: lifecycle_entity_id(E::type_id(), owner_id).raw(),
                }),
                crate::Value::LiveEntityRef(crate::EntityRef {
                    entity_type: T::type_id(),
                    id: lifecycle_entity_id(T::type_id(), target.raw()).raw(),
                }),
            ]
        };
        if let Some(owner_id) = before_owner_id {
            let matches = self.reader.execute(
                &Query::scan(edge.relation())
                    .filter_eq(
                        0,
                        crate::Value::HistoricalEntityRef(crate::EntityRef {
                            entity_type: E::type_id(),
                            id: owner_id,
                        }),
                        edge.source_equivalence(),
                    )
                    .filter_eq(1, target_ref.clone(), edge.target_equivalence()),
            )?;
            if incoming != 1 || matches.rows().len() != 1 || matches.rows()[0] != edge_row(owner_id)
            {
                return Err(Error::new(
                    ErrorKind::Cardinality,
                    "source owned transfer lacks one exact certified incoming edge",
                ));
            }
        } else if incoming != 0 {
            return Err(Error::new(
                ErrorKind::Cardinality,
                "source owned attach conflicts with an existing exclusive owner",
            ));
        }
        let removed = before_owner_id.map_or_else(Vec::new, |id| vec![edge_row(id)]);
        let inserted = after_owner_id.map_or_else(Vec::new, |id| vec![edge_row(id)]);
        Ok(SourceOwnedEdgePatch475 {
            patch: SourceObjectPatch472 {
                database_identity: self.reader.database_identity,
                owner_id: before_owner_id
                    .or(after_owner_id)
                    .expect("nonempty owned transition"),
                epoch: SourceNativeEpoch466 {
                    source_revision: self.reader.revision(),
                    source_context: self.reader.source.source_semantic_context460().clone(),
                    local_source_owner1042: None,
                },
                mutation: ExactRelationMutation {
                    relation: edge.relation(),
                    removed,
                    inserted,
                },
            },
        })
    }

    /// A typed source-native query with ordinary object-first predicates.
    pub fn query(&self) -> Result<SourceObjectQuery471<E>> {
        SourceObjectQuery471::new(self.reader.clone(), Query::scan(E::relation_id()))
    }

    pub fn all(&self) -> Result<Vec<SourceObject469<E>>> {
        self.query_raw(Query::scan(E::relation_id()))
    }

    pub fn get(&self, id: crate::Id<E>) -> Result<Option<SourceObject469<E>>> {
        let Some(row) = self.identity_row1066(id)? else {
            return Ok(None);
        };
        let mut value = E::from_row(&row)?;
        value.__bind_source_relations470(&self.reader)?;
        Ok(Some(SourceObject469 {
            value,
            row,
            reader: self.reader.clone(),
        }))
    }
}

impl DetachedReadContext468 {
    pub fn source_objects469<E: crate::Object>(&self) -> Result<SourceObjectSet469<E>> {
        SourceObjectSet469::new(self.clone())
    }
}

impl PreparedReadAuthority468 for DetachedReadContext468 {
    fn execute_source_prepared468(&self, prepared: &PreparedQuery) -> Result<RelationResult> {
        self.execute_prepared(prepared)
    }
}

fn source_binding_error472(
    query: &Query,
    expression: &kernel_query::RelExpr,
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
    binding_error: &kernel_plan::PhysicalExecutionError,
) -> Error {
    if let Err(query_error) = expression.prepare(context, registry) {
        return query_error_at(query, &query_error);
    }
    Error::new(
        ErrorKind::InvariantViolation,
        format!("prepared query source epoch was not admitted: {binding_error:?}"),
    )
    .with_query(query.node_id(), query.source())
}

fn prepare_rowless_source468(
    source: &kernel_plan::RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
    registry: &kernel_semantics::SemanticRegistry,
    authority: &RuntimeAuthority,
    query: &Query,
) -> Result<PreparedQuery> {
    let binding = source
        .bind_source_epoch(query.inner.scan_relations())
        .map_err(|error| {
            source_binding_error472(
                query,
                &query.inner,
                source.source_semantic_context460(),
                registry,
                &error,
            )
        })?;
    prepare_bound_read1054(binding.schema_binding(), registry, authority, query)
}

fn prepare_bound_read1054(
    binding: &kernel_semantics::SchemaBinding,
    registry: &kernel_semantics::SemanticRegistry,
    authority: &RuntimeAuthority,
    query: &Query,
) -> Result<PreparedQuery> {
    let inner = query
        .inner
        .prepare_bound(binding, registry)
        .map_err(|error| query_error_at(query, &error))?;
    let footprint = inner
        .read_footprint()
        .map_err(|error| query_error_at(query, &error))?;
    authority.require_read_footprint(&footprint)?;
    Ok(PreparedQuery {
        inner,
        node: query.node_id(),
        source: query.source(),
        footprint: Some(Arc::new(footprint)),
    })
}

fn execute_rowless_source468(
    source: &kernel_plan::RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
    registry: &kernel_semantics::SemanticRegistry,
    authority: &RuntimeAuthority,
    prepared: &PreparedQuery,
) -> Result<RelationResult> {
    let footprint = prepared.footprint.as_ref().ok_or_else(|| {
        Error::new(
            ErrorKind::InvariantViolation,
            "source-native prepared query lacks read footprint",
        )
    })?;
    authority.require_read_footprint(footprint)?;
    let binding = bind_prepared_source1709(source, prepared)?;
    evaluate_bound_read1054(
        binding.reader(),
        source.source_semantic_context460(),
        registry,
        prepared,
    )
}

fn bind_prepared_source1709<'a>(
    source: &'a kernel_plan::RuntimeRevisionSnapshot<kernel_revision::RowlessRevisionCandidate>,
    prepared: &PreparedQuery,
) -> Result<kernel_plan::SourceEpochBinding<'a>> {
    source
        .bind_source_epoch(prepared.inner.expression().scan_relations())
        .map_err(|error| {
            Error::new(
                ErrorKind::InvariantViolation,
                format!("source-native pinned read admission rejected: {error:?}"),
            )
            .with_query(prepared.node, prepared.source)
        })
}

fn evaluate_bound_read1054(
    source: &dyn kernel_query::RelationReadSource,
    context: &kernel_schema::SemanticContext,
    registry: &kernel_semantics::SemanticRegistry,
    prepared: &PreparedQuery,
) -> Result<RelationResult> {
    prepared
        .inner
        .evaluate(source, context, registry)
        .map(Into::into)
        .map_err(|error| {
            Error::new(
                ErrorKind::Query,
                format!("source-native prepared read failed: {error:?}"),
            )
            .with_query(prepared.node, prepared.source)
        })
}

#[derive(Debug, Default)]
struct RelationalCausalCapture {
    next_observation_id: u32,
    observations: BTreeMap<
        (kernel_types::RevisionId, Vec<u8>),
        kernel_plan::RuntimeRelationalCausalObservation,
    >,
}

impl RelationalCausalCapture {
    fn record(&mut self, capsule: kernel_query::RelCausalCapsule) -> Result<()> {
        let revision = capsule.revision();
        let identity =
            kernel_durability::canonical_rel_expr_identity(capsule.query()).map_err(|error| {
                Error::new(
                    ErrorKind::Internal,
                    format!("relational causal observation identity failed: {error:?}"),
                )
            })?;
        let key = (revision, identity);
        if self.observations.contains_key(&key) {
            return Ok(());
        }
        let observation_id = self.next_observation_id;
        self.next_observation_id = self.next_observation_id.checked_add(1).ok_or_else(|| {
            Error::new(
                ErrorKind::ResourceLimit,
                "transaction relational observation id space exhausted",
            )
        })?;
        self.observations.insert(
            key,
            kernel_plan::RuntimeRelationalCausalObservation {
                observation_id,
                observed_revision: revision,
                intent_prefix: kernel_durability::DurableIntentPrefix::empty(),
                capsule,
                plan_factor_count_proof700: None,
                multi_root_count_proof703: None,
                mixed_count_sum_proof707: None,
                forest_cohort_receipt732: None,
            },
        );
        Ok(())
    }

    fn values(&self) -> Vec<kernel_plan::RuntimeRelationalCausalObservation> {
        let mut observations = self.observations.values().cloned().collect::<Vec<_>>();
        observations.sort_by_key(|observation| observation.observation_id);
        observations
    }
}

mod prepared_read_sealed468 {
    pub trait Sealed {}
}

pub trait PreparedReadAuthority468: prepared_read_sealed468::Sealed {
    fn execute_source_prepared468(&self, prepared: &PreparedQuery) -> Result<RelationResult>;
}

impl prepared_read_sealed468::Sealed for ReadContext<kernel_revision::RowlessRevisionCandidate> {}
impl prepared_read_sealed468::Sealed for DetachedReadContext468 {}

impl PreparedReadAuthority468 for ReadContext<kernel_revision::RowlessRevisionCandidate> {
    fn execute_source_prepared468(&self, prepared: &PreparedQuery) -> Result<RelationResult> {
        self.execute_prepared(prepared)
    }
}

impl PreparedQuery {
    pub fn execute<C: PreparedReadAuthority468>(&self, context: &C) -> Result<RelationResult> {
        context.execute_source_prepared468(self)
    }
}

#[cfg(test)]
mod pass590_persistence_transition_tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_PASS590_PATH: AtomicU64 = AtomicU64::new(1);

    fn pass590_path(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!(
            "cfmd-pass590-{name}-{}-{}",
            std::process::id(),
            NEXT_PASS590_PATH.fetch_add(1, Ordering::Relaxed),
        ))
    }
}

#[cfg(test)]
mod pass638_physical_removal_laws {
    use super::*;

    fn words(len: usize) -> Vec<Vec<i64>> {
        let count = 3_usize.pow(u32::try_from(len).expect("bounded length"));
        (0..count)
            .map(|mut code| {
                (0..len)
                    .map(|_| {
                        let digit = i64::try_from(code % 3).expect("bounded digit");
                        code /= 3;
                        digit
                    })
                    .collect()
            })
            .collect()
    }

    #[test]
    #[ignore = "release-only R&D benchmark, not a correctness gate"]
    fn physical_bulk_delete_release_ab() {
        use std::hint::black_box;
        use std::time::Instant;
        for (n, r) in [(10_000_usize, 256_usize), (100_000, 1_024)] {
            let source = (0..n)
                .map(|index| vec![kernel_model::Value::I64(i64::try_from(index).unwrap())])
                .collect::<Vec<_>>();
            let remove = (0..r)
                .map(|index| {
                    let coordinate = index * n / r;
                    vec![crate::Value::I64(i64::try_from(coordinate).unwrap())]
                })
                .collect::<Vec<_>>();
            let shared = kernel_model::SharedRelationRows::from(source.clone());
            let mut old_samples = Vec::new();
            let mut new_samples = Vec::new();
            for _ in 0..5 {
                let now = Instant::now();
                let mut old = source.clone();
                for row in &remove {
                    let target = row.iter().cloned().map(Into::into).collect::<Vec<_>>();
                    let position = old.iter().position(|existing| existing == &target).unwrap();
                    old.remove(position);
                }
                old_samples.push(now.elapsed().as_secs_f64() * 1e6);
                let now = Instant::now();
                let positions = physical_first_unused_positions(&shared, &remove).unwrap();
                let successor = shared.patch_persistent(&positions, Vec::new()).unwrap();
                let next = successor.materialize_owned();
                new_samples.push(now.elapsed().as_secs_f64() * 1e6);
                assert_eq!(black_box(old), black_box(next));
            }
            old_samples.sort_by(f64::total_cmp);
            new_samples.sort_by(f64::total_cmp);
            println!(
                "PASS638_BULK_DELETE n={n} removed={r} old_us={:.3} new_us={:.3}",
                old_samples[2], new_samples[2]
            );
        }
    }

    #[test]
    fn physical_first_unused_quota_is_exact_for_all_short_bag_traces() {
        for source_len in 0..=5 {
            for source in words(source_len) {
                let rows = source
                    .iter()
                    .copied()
                    .map(|value| vec![kernel_model::Value::I64(value)])
                    .collect::<Vec<_>>();
                let materialized = kernel_model::SharedRelationRows::from(rows.clone());
                let persistent =
                    kernel_model::SharedRelationRows::default().append_persistent(rows);
                for removed_len in 0..=4 {
                    for removed in words(removed_len) {
                        let removals = removed
                            .iter()
                            .copied()
                            .map(|value| vec![crate::Value::I64(value)])
                            .collect::<Vec<_>>();
                        let mut expected = source.clone();
                        let mut valid = true;
                        for &value in &removed {
                            if let Some(index) = expected.iter().position(|row| row == &value) {
                                expected.remove(index);
                            } else {
                                valid = false;
                                break;
                            }
                        }
                        for root in [&materialized, &persistent] {
                            let got = physical_first_unused_positions(root, &removals);
                            assert_eq!(got.is_ok(), valid, "source={source:?} removed={removed:?}");
                            if let Ok(positions) = got {
                                let chosen = positions.into_iter().collect::<BTreeSet<_>>();
                                let survivors = root
                                    .iter()
                                    .enumerate()
                                    .filter(|(index, _)| !chosen.contains(index))
                                    .map(|(_, row)| match row.as_slice() {
                                        [kernel_model::Value::I64(value)] => *value,
                                        _ => panic!("test row shape"),
                                    })
                                    .collect::<Vec<_>>();
                                assert_eq!(survivors, expected);
                                let patched = root
                                    .patch_persistent(
                                        &chosen.iter().copied().collect::<Vec<_>>(),
                                        vec![vec![kernel_model::Value::I64(9)]],
                                    )
                                    .expect("valid physical patch");
                                let result = patched
                                    .iter()
                                    .map(|row| match row.as_slice() {
                                        [kernel_model::Value::I64(value)] => *value,
                                        _ => panic!("test row shape"),
                                    })
                                    .collect::<Vec<_>>();
                                let mut expected_patched = expected.clone();
                                expected_patched.push(9);
                                assert_eq!(result, expected_patched);
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod pass643_real_gamma_append_tests {
    use super::*;
    use kernel_model::{DatabaseState, SharedRelationRows, Value};
    use kernel_schema::{
        RelationDef, RelationSemantics, ScalarType, Schema, SemanticContext, SemanticEnvironment,
        TypeExpr,
    };
    use kernel_semantics::{EquivalenceModule, SemanticRegistry};
    use kernel_types::{RevisionId, SchemaRevisionId, SemanticEnvId, SemanticId};

    #[test]
    fn physical_delete_and_gamma_equivalent_replacement_never_claim_append_authority() {
        let before = SharedRelationRows::from(vec![
            vec![Value::Text("a".into())],
            vec![Value::Text("A".into())],
        ]);
        let deleted = before.patch_persistent(&[0], Vec::new()).unwrap();
        assert!(deleted.certified_appended_suffix_from(&before).is_none());
        let rewritten = SharedRelationRows::from(vec![
            vec![Value::Text("A".into())],
            vec![Value::Text("a".into())],
        ]);
        assert!(rewritten.certified_appended_suffix_from(&before).is_none());
    }
}

#[cfg(test)]
mod prepared_read_footprint_regression {
    use super::*;
}

#[cfg(test)]
mod rnd107_rooted_read_source_tests {
    use super::*;
    use crate::Value;
}

#[cfg(test)]
mod cont466_typed_rowless_public_owner_tests {
    use super::*;

    fn directory(name: &str) -> PathBuf {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let path = std::env::temp_dir().join(format!(
            "cfmd-cont466-{name}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed),
        ));
        let _ = std::fs::remove_dir_all(&path);
        path
    }

    #[test]
    fn cont613_native_issued_backup_retains_canonical_retry_and_fifo() {
        for encrypted in [false, true] {
            let source_path = directory(if encrypted {
                "native-backup-aes"
            } else {
                "native-backup-plain"
            });
            let backup_path = source_path.with_extension("source-native.cfmd");
            let target_path = source_path.with_extension("source-native-restored.cfmd");
            let relation = RelationId::new(613_101);
            let equivalence = crate::EquivalenceId::new(613_102);
            let schema = Schema::builder()
                .equivalence(equivalence, PrimitiveEquivalence::I64Exact)
                .relation(crate::RelationSchema::bag(
                    relation,
                    [crate::Type::i64()],
                    [equivalence],
                ))
                .build()
                .unwrap();
            let source =
                Database::<kernel_revision::RowlessRevisionCandidate>::builder(&source_path)
                    .storage(Storage::Directory)
                    .schema(schema)
                    .create()
                    .unwrap();
            let formation = source.source_epoch466().unwrap();
            let delta = [ExactRelationMutation {
                relation,
                inserted: vec![
                    vec![crate::Value::I64(2)],
                    vec![crate::Value::I64(2)],
                    vec![crate::Value::I64(5)],
                ],
                removed: vec![],
            }];
            let CommitOutcome::Committed { revision } = source
                .commit_exact_source_native466(TransactionId::new(613_101), &formation, &delta)
                .unwrap()
            else {
                panic!("native source commit required");
            };
            let backup_encryption = if encrypted {
                Encryption::aes256_gcm_siv(EncryptionKey::from_bytes([0x61; 32]).unwrap())
            } else {
                Encryption::None
            };
            let verified = source
                .backup_source_native_to613(&backup_path, &backup_encryption)
                .unwrap();
            assert_eq!(verified.revision(), revision);
            let backup_kernel_key = backup_encryption
                .resolve_kernel(&backup_path, EncryptionKeyOperation::Open)
                .unwrap();
            {
                let mut container = kernel_durability::SingleFileContainer::open_with_encryption(
                    &backup_path,
                    &backup_kernel_key,
                )
                .unwrap();
                assert_eq!(container.generation_view().unwrap().generation, 1);
            }
            let original_backup = std::fs::read(&backup_path).unwrap();
            assert!(
                source
                    .backup_source_native_to613(&backup_path, &backup_encryption,)
                    .is_err(),
                "source-native backup must never overwrite target"
            );
            assert_eq!(
                source
                    .query_source_native466(&Query::scan(relation))
                    .unwrap()
                    .rows(),
                &[
                    vec![crate::Value::I64(2)],
                    vec![crate::Value::I64(2)],
                    vec![crate::Value::I64(5)]
                ]
            );
            drop(source);
            let verified = Database::<kernel_revision::RowlessRevisionCandidate>::verify_source_native_backup612(
                &backup_path, &backup_encryption,
            ).unwrap();
            assert_eq!(verified.revision(), revision);
            assert_eq!(std::fs::read(&backup_path).unwrap(), original_backup);
            if encrypted {
                assert!(Database::<kernel_revision::RowlessRevisionCandidate>::restore_source_native_backup612(
                    &backup_path, &backup_encryption, &target_path, Encryption::None,
                ).is_err());
                assert!(!target_path.exists());
            }
            let restored = Database::<kernel_revision::RowlessRevisionCandidate>::restore_source_native_backup612(
                &backup_path, &backup_encryption, &target_path, backup_encryption.clone(),
            ).unwrap();
            assert_eq!(std::fs::read(&backup_path).unwrap(), original_backup);
            assert_eq!(
                restored
                    .query_source_native466(&Query::scan(relation))
                    .unwrap()
                    .rows(),
                &[
                    vec![crate::Value::I64(2)],
                    vec![crate::Value::I64(2)],
                    vec![crate::Value::I64(5)]
                ]
            );
            assert!(matches!(restored.commit_exact_source_native466(
                TransactionId::new(613_101), &formation, &delta,
            ).unwrap(), CommitOutcome::AlreadyCommitted { revision: r } if r == revision));
            let current = restored.source_epoch466().unwrap();
            let next = [ExactRelationMutation {
                relation,
                inserted: vec![vec![crate::Value::I64(8)]],
                removed: vec![vec![crate::Value::I64(2)]],
            }];
            let CommitOutcome::Committed { revision: advanced } = restored
                .commit_exact_source_native466(TransactionId::new(613_102), &current, &next)
                .unwrap()
            else {
                panic!("restored native WAL must accept write");
            };
            drop(restored);
            let reopened =
                Database::<kernel_revision::RowlessRevisionCandidate>::builder(&target_path)
                    .encryption(backup_encryption.clone())
                    .open()
                    .unwrap();
            assert_eq!(reopened.snapshot().unwrap().revision(), advanced);
            assert_eq!(
                reopened
                    .query_source_native466(&Query::scan(relation))
                    .unwrap()
                    .rows(),
                &[
                    vec![crate::Value::I64(2)],
                    vec![crate::Value::I64(5)],
                    vec![crate::Value::I64(8)]
                ]
            );
            assert!(matches!(reopened.commit_exact_source_native466(
                TransactionId::new(613_102), &current, &next,
            ).unwrap(), CommitOutcome::AlreadyCommitted { revision: r } if r == advanced));
            drop(reopened);
            let live_before = std::fs::read(&target_path).unwrap();
            assert!(Database::<kernel_revision::RowlessRevisionCandidate>::verify_source_native_backup612(
                &target_path, &backup_encryption,
            ).is_err(), "committed live WAL must not be accepted as a quiescent backup");
            assert_eq!(std::fs::read(&target_path).unwrap(), live_before);
            assert!(Database::<kernel_revision::RowlessRevisionCandidate>::restore_source_native_backup612(
                &backup_path, &backup_encryption, &target_path, backup_encryption.clone(),
            ).is_err());
            assert_eq!(std::fs::read(&target_path).unwrap(), live_before);
            assert_eq!(std::fs::read(&backup_path).unwrap(), original_backup);
            if encrypted {
                let wrong_key =
                    Encryption::aes256_gcm_siv(EncryptionKey::from_bytes([0x62; 32]).unwrap());
                assert!(
                    Database::<kernel_revision::RowlessRevisionCandidate>::builder(&backup_path)
                        .encryption(wrong_key)
                        .open()
                        .is_err()
                );
            }
            std::fs::remove_dir_all(source_path).unwrap();
            std::fs::remove_file(backup_path).unwrap();
            std::fs::remove_file(target_path).unwrap();
        }
    }

    #[test]
    fn cont1027_volatile_native_genesis_commits_and_restores_exact_cut() {
        let backup = directory("volatile-native-cut").with_extension("cfmd");
        let target = backup.with_extension("restored.cfmd");
        let relation = RelationId::new(1027_101);
        let eq = crate::EquivalenceId::new(1027_102);
        let schema = Schema::builder()
            .equivalence(eq, PrimitiveEquivalence::I64Exact)
            .relation(crate::RelationSchema::bag(
                relation,
                [crate::Type::i64()],
                [eq],
            ))
            .build()
            .unwrap();
        let database =
            Database::<kernel_revision::RowlessRevisionCandidate>::create_volatile(schema).unwrap();
        assert!(database.is_memory());
        let epoch = database.source_epoch466().unwrap();
        let retained = database.snapshot().unwrap();
        let delta = [ExactRelationMutation {
            relation,
            inserted: vec![
                vec![crate::Value::I64(4)],
                vec![crate::Value::I64(4)],
                vec![crate::Value::I64(9)],
            ],
            removed: vec![],
        }];
        let committed = database
            .commit_exact_source_native466(TransactionId::new(1027_103), &epoch, &delta)
            .unwrap();
        let CommitOutcome::Committed { revision } = committed else {
            panic!("expected native commit")
        };
        assert!(
            retained
                .execute(&Query::scan(relation))
                .unwrap()
                .rows()
                .is_empty()
        );
        assert_eq!(
            database
                .backup_source_native_to613(&backup, &Encryption::None)
                .unwrap()
                .revision(),
            revision
        );
        let restored =
            Database::<kernel_revision::RowlessRevisionCandidate>::restore_source_native_backup612(
                &backup,
                &Encryption::None,
                &target,
                Encryption::None,
            )
            .unwrap();
        assert_eq!(
            restored
                .snapshot()
                .unwrap()
                .execute(&Query::scan(relation))
                .unwrap()
                .rows(),
            delta[0].inserted.as_slice()
        );
        assert!(
            matches!(restored.commit_exact_source_native466(TransactionId::new(1027_103), &epoch, &delta).unwrap(),
            CommitOutcome::AlreadyCommitted { revision: r } if r == revision)
        );
        assert!(database.is_memory());
        drop(restored);
        std::fs::remove_file(backup).unwrap();
        std::fs::remove_file(target).unwrap();
    }

    #[test]
    fn cont611_public_native_recovery_audit_preserves_wal_epoch_and_retry() {
        let path = directory("public-native-recovery-audit");
        let relation = RelationId::new(611_001);
        let equivalence = crate::EquivalenceId::new(611_002);
        let schema = Schema::builder()
            .equivalence(equivalence, PrimitiveEquivalence::I64Exact)
            .relation(crate::RelationSchema::bag(
                relation,
                [crate::Type::i64()],
                [equivalence],
            ))
            .build()
            .unwrap();
        let db = Database::<kernel_revision::RowlessRevisionCandidate>::builder(&path)
            .storage(Storage::Directory)
            .schema(schema)
            .create()
            .unwrap();
        let checkpoint_revision = db.snapshot().unwrap().revision();
        let source = db.source_epoch466().unwrap();
        let mutation = [ExactRelationMutation {
            relation,
            inserted: vec![vec![crate::Value::I64(7)], vec![crate::Value::I64(7)]],
            removed: vec![],
        }];
        let committed = db
            .commit_exact_source_native466(TransactionId::new(611_001), &source, &mutation)
            .unwrap();
        let CommitOutcome::Committed {
            revision: head_revision,
        } = committed
        else {
            panic!("expected source-native WAL commit");
        };
        drop(db);

        let policy = SourceNativeRecoveryPolicy {
            max_advisor_estimated_bytes: 0,
            ..SourceNativeRecoveryPolicy::default()
        };
        let (reopened, report) =
            Database::<kernel_revision::RowlessRevisionCandidate>::builder(&path)
                .storage(Storage::Directory)
                .open_with_recovery_policy(policy)
                .unwrap();
        assert_eq!(report.checkpoint_revision, checkpoint_revision);
        assert_eq!(report.head_revision, head_revision);
        assert!(report.has_wal_continuation());
        assert_eq!(report.rehydrated_checkpoint_artifacts, 0);
        assert_eq!(report.deferred_checkpoint_artifacts, 0);
        assert_eq!(report.head_bound_deferred_intents, 0);
        assert_eq!(
            reopened
                .query_source_native466(&Query::scan(relation))
                .unwrap()
                .rows(),
            &[vec![crate::Value::I64(7)], vec![crate::Value::I64(7)]]
        );
        assert!(matches!(reopened.commit_exact_source_native466(
            TransactionId::new(611_001), &source, &mutation,
        ).unwrap(), CommitOutcome::AlreadyCommitted { revision } if revision == head_revision));
        reopened.checkpoint_source_native466().unwrap();
        drop(reopened);
        let (checkpointed, report) =
            Database::<kernel_revision::RowlessRevisionCandidate>::builder(&path)
                .open_with_recovery_policy(policy)
                .unwrap();
        assert_eq!(report.checkpoint_revision, head_revision);
        assert_eq!(report.head_revision, head_revision);
        assert!(!report.has_wal_continuation());
        assert_eq!(checkpointed.snapshot().unwrap().revision(), head_revision);
        drop(checkpointed);
        std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn cont611_native_single_file_genesis_plain_and_aes_preserve_wal_retry() {
        for encrypted in [false, true] {
            let path = directory(if encrypted {
                "native-aes-genesis"
            } else {
                "native-plain-genesis"
            })
            .with_extension("cfmd");
            let relation = RelationId::new(611_101);
            let equivalence = crate::EquivalenceId::new(611_102);
            let schema = Schema::builder()
                .equivalence(equivalence, PrimitiveEquivalence::I64Exact)
                .relation(crate::RelationSchema::bag(
                    relation,
                    [crate::Type::i64()],
                    [equivalence],
                ))
                .build()
                .unwrap();
            let encryption = if encrypted {
                Encryption::aes256_gcm_siv(EncryptionKey::from_bytes([0x61; 32]).unwrap())
            } else {
                Encryption::None
            };
            let db = Database::<kernel_revision::RowlessRevisionCandidate>::builder(&path)
                .storage(Storage::SingleFile)
                .encryption(encryption.clone())
                .schema(schema)
                .create()
                .unwrap();
            let checkpoint_revision = db.snapshot().unwrap().revision();
            let source = db.source_epoch466().unwrap();
            let mutations = [ExactRelationMutation {
                relation,
                inserted: vec![vec![crate::Value::I64(7)], vec![crate::Value::I64(7)]],
                removed: vec![],
            }];
            let CommitOutcome::Committed {
                revision: head_revision,
            } = db
                .commit_exact_source_native466(TransactionId::new(611_101), &source, &mutations)
                .unwrap()
            else {
                panic!("expected native single-file WAL commit");
            };
            drop(db);
            if encrypted {
                assert!(
                    Database::<kernel_revision::RowlessRevisionCandidate>::builder(&path)
                        .storage(Storage::SingleFile)
                        .encryption(Encryption::aes256_gcm_siv(
                            EncryptionKey::from_bytes([0x62; 32]).unwrap(),
                        ))
                        .open()
                        .is_err()
                );
            }
            let (reopened, scope) =
                Database::<kernel_revision::RowlessRevisionCandidate>::builder(&path)
                    .encryption(encryption.clone())
                    .open_with_recovery_policy(SourceNativeRecoveryPolicy::default())
                    .unwrap();
            assert_eq!(scope.checkpoint_revision, checkpoint_revision);
            assert_eq!(scope.head_revision, head_revision);
            assert!(scope.has_wal_continuation());
            assert_eq!(
                reopened
                    .query_source_native466(&Query::scan(relation))
                    .unwrap()
                    .rows(),
                &[vec![crate::Value::I64(7)], vec![crate::Value::I64(7)]]
            );
            assert!(matches!(reopened.commit_exact_source_native466(
                TransactionId::new(611_101), &source, &mutations,
            ).unwrap(), CommitOutcome::AlreadyCommitted { revision } if revision == head_revision));
            drop(reopened);
            std::fs::remove_file(path).unwrap();
        }
    }

    #[test]
    fn source_native_public_query_and_exact_retry_preserve_bag_fifo() {
        let path = directory("public-intent");
        let equivalence = crate::EquivalenceId::new(92_466);
        let relation = crate::RelationId::new(93_466);
        let schema = Schema::builder()
            .equivalence(equivalence, PrimitiveEquivalence::I64Exact)
            .relation(crate::RelationSchema::bag(
                relation,
                [crate::Type::i64()],
                [equivalence],
            ))
            .build()
            .unwrap();
        let db = Database::<kernel_revision::RowlessRevisionCandidate>::builder(&path)
            .storage(Storage::Directory)
            .schema(schema)
            .create()
            .unwrap();
        let source = db.source_epoch466().unwrap();
        let mutation = [ExactRelationMutation {
            relation,
            inserted: vec![vec![crate::Value::I64(7)], vec![crate::Value::I64(7)]],
            removed: vec![],
        }];
        let first = db
            .commit_exact_source_native466(TransactionId::new(92_467), &source, &mutation)
            .unwrap();
        assert!(matches!(first, CommitOutcome::Committed { .. }));
        assert_eq!(
            db.query_source_native466(&Query::scan(relation))
                .unwrap()
                .rows(),
            &[vec![crate::Value::I64(7)], vec![crate::Value::I64(7)]]
        );
        let rel: kernel_types::SemanticId = relation.into();
        let prior = db.snapshot_source_native466().unwrap();
        let occurrences = prior
            .physical_direct_root()
            .relation(rel)
            .unwrap()
            .occurrence();
        let first_handle = occurrences.occurrence_handle_at_position(0).unwrap();
        let second_handle = occurrences.occurrence_handle_at_position(1).unwrap();
        drop(prior);
        let removal_epoch = db.source_epoch466().unwrap();
        let removal = [ExactRelationMutation {
            relation,
            inserted: vec![vec![crate::Value::I64(8)]],
            removed: vec![vec![crate::Value::I64(7)]],
        }];
        assert!(matches!(
            db.commit_exact_source_native466(TransactionId::new(92_469), &removal_epoch, &removal,)
                .unwrap(),
            CommitOutcome::Committed { .. }
        ));
        let after = db.snapshot_source_native466().unwrap();
        let surviving = after
            .physical_direct_root()
            .relation(rel)
            .unwrap()
            .occurrence();
        assert_eq!(
            surviving.occurrence_handle_at_position(0),
            Some(second_handle)
        );
        assert_ne!(
            surviving.occurrence_handle_at_position(0),
            Some(first_handle)
        );
        drop(after);
        assert_eq!(
            db.query_source_native466(&Query::scan(relation))
                .unwrap()
                .rows(),
            &[vec![crate::Value::I64(7)], vec![crate::Value::I64(8)]]
        );
        db.checkpoint_source_native466().unwrap();
        drop(db);
        let reopened = Database::<kernel_revision::RowlessRevisionCandidate>::builder(&path)
            .storage(Storage::Directory)
            .open()
            .unwrap();
        assert!(matches!(
            reopened
                .commit_exact_source_native466(TransactionId::new(92_467), &source, &mutation,)
                .unwrap(),
            CommitOutcome::AlreadyCommitted { .. }
        ));
        let changed = [ExactRelationMutation {
            relation,
            inserted: vec![vec![crate::Value::I64(8)]],
            removed: vec![],
        }];
        assert!(
            reopened
                .commit_exact_source_native466(TransactionId::new(92_467), &source, &changed,)
                .is_err()
        );
        // The epoch token is stale for a different txid; it cannot become a
        // live mutation capability after the head advances.
        assert!(
            reopened
                .commit_exact_source_native466(TransactionId::new(92_468), &source, &mutation,)
                .is_err()
        );
        assert_eq!(
            reopened
                .query_source_native466(&Query::scan(relation))
                .unwrap()
                .rows(),
            &[vec![crate::Value::I64(7)], vec![crate::Value::I64(8)]]
        );
        drop(reopened);
        std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn source_native_database_owns_rowless_runtime_through_reopen_and_replay() {
        let path = directory("public-owner");
        let equivalence = crate::EquivalenceId::new(90_466);
        let relation = crate::RelationId::new(91_466);
        let schema = Schema::builder()
            .equivalence(equivalence, PrimitiveEquivalence::I64Exact)
            .relation(crate::RelationSchema::bag(
                relation,
                [crate::Type::i64()],
                [equivalence],
            ))
            .build()
            .unwrap();
        let db = Database::<kernel_revision::RowlessRevisionCandidate>::builder(&path)
            .storage(Storage::Directory)
            .schema(schema)
            .create()
            .unwrap();
        let source = db.snapshot_source_native466().unwrap();
        let source_id = source.revision_id();
        let semantic_revision = source.source_semantic_context460().revision();
        let rel = kernel_types::SemanticId::new(relation.raw());
        let registry = db.runtime.semantic_registry();
        let delta = kernel_query::RelationDelta {
            inserted: vec![
                vec![kernel_model::Value::I64(11)],
                vec![kernel_model::Value::I64(11)],
            ],
            removed: vec![],
            result_type: kernel_query::RelExpr::Scan(rel)
                .typecheck(source.source_semantic_context460(), registry)
                .unwrap(),
        };
        let mutations = [kernel_plan::RevisionRelationMutation {
            relation: rel,
            delta: &delta,
            object_field_writes: &[],
            authorization: kernel_durability::DurableRelationAuthorization::default(),
        }];
        let model_delta = kernel_durability::DurableModelDelta::default();
        let request = kernel_plan::RowlessMixedRevisionTransitionRequest465 {
            source_revision: source_id,
            source_semantic_revision: semantic_revision,
            target_revision: kernel_types::RevisionId::new(source_id.raw() + 1),
            mutations: &mutations,
            model_delta: &model_delta,
            client_guard_digest: None,
            guard_observation: None,
            relational_observations: &[],
            source_handle_transport: None,
        };
        // Old pinned source stays readable and immutable after publication.
        let source_reader = source.bind_source_epoch([rel]).unwrap();
        assert_eq!(
            kernel_query::RelationReadSource::row_count(source_reader.reader(), rel).unwrap(),
            0
        );
        assert!(matches!(
            db.commit_source_native_mixed466(
                kernel_types::ClientTransactionId::new(90_467),
                &request
            )
            .unwrap(),
            kernel_plan::DurableRuntimeCommitOutcome::Committed(_)
        ));
        assert_eq!(
            kernel_query::RelationReadSource::row_count(source_reader.reader(), rel).unwrap(),
            0
        );
        let latest = db.snapshot_source_native466().unwrap();
        assert_eq!(latest.revision_id(), request.target_revision);
        assert_eq!(
            kernel_query::RelationReadSource::row_count(
                latest.bind_source_epoch([rel]).unwrap().reader(),
                rel,
            )
            .unwrap(),
            2
        );
        drop(latest);
        let _ = source_reader;
        drop(source);
        db.checkpoint_source_native466().unwrap();
        drop(db);
        let reopened = Database::<kernel_revision::RowlessRevisionCandidate>::builder(&path)
            .storage(Storage::Directory)
            .open()
            .unwrap();
        assert_eq!(
            reopened.snapshot_source_native466().unwrap().revision_id(),
            request.target_revision
        );
        assert!(matches!(
            reopened.commit_source_native_mixed466(kernel_types::ClientTransactionId::new(90_467), &request).unwrap(),
            kernel_plan::DurableRuntimeCommitOutcome::AlreadyCommitted { target_revision }
                if target_revision == request.target_revision
        ));
        drop(reopened);
        std::fs::remove_dir_all(path).unwrap();
    }
}

#[cfg(test)]
mod cont603_hosted_retry_semantic_tests {
    use super::*;
}

#[cfg(test)]
mod cont467_typed_pinned_read_context_tests {
    use super::*;

    #[test]
    fn pinned_rowless_read_context_survives_fifo_commit_checkpoint_and_reopen() {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let path = std::env::temp_dir().join(format!(
            "cfmd-cont467-pinned-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed),
        ));
        let _ = std::fs::remove_dir_all(&path);
        let equivalence = crate::EquivalenceId::new(96_467);
        let relation = crate::RelationId::new(97_467);
        let schema = Schema::builder()
            .equivalence(equivalence, PrimitiveEquivalence::I64Exact)
            .relation(crate::RelationSchema::bag(
                relation,
                [crate::Type::i64()],
                [equivalence],
            ))
            .build()
            .unwrap();
        let db = Database::<kernel_revision::RowlessRevisionCandidate>::builder(&path)
            .storage(Storage::Directory)
            .schema(schema)
            .create()
            .unwrap();
        let source = db.source_epoch466().unwrap();
        let seed = [ExactRelationMutation {
            relation,
            inserted: vec![
                vec![crate::Value::I64(4)],
                vec![crate::Value::I64(4)],
                vec![crate::Value::I64(5)],
            ],
            removed: vec![],
        }];
        assert!(matches!(
            db.commit_exact_source_native466(TransactionId::new(96_468), &source, &seed,)
                .unwrap(),
            CommitOutcome::Committed { .. }
        ));
        let pinned: ReadContext<kernel_revision::RowlessRevisionCandidate> = db.snapshot().unwrap();
        assert!(
            pinned.revision.is_none(),
            "no full Revision retained in rowless context"
        );
        assert!(pinned.factorized.is_none());
        assert_eq!(pinned.revision(), RevisionId::new(2));
        assert_eq!(
            pinned.schema_revision(),
            db.snapshot().unwrap().schema_revision()
        );
        assert!(pinned.schema().unwrap().relation(relation).is_some());
        let query = Query::scan(relation);
        let prepared = pinned.prepare(&query).unwrap();
        let original = vec![
            vec![crate::Value::I64(4)],
            vec![crate::Value::I64(4)],
            vec![crate::Value::I64(5)],
        ];
        assert_eq!(pinned.execute(&query).unwrap().rows(), original);
        assert_eq!(pinned.execute_prepared(&prepared).unwrap().rows(), original);
        let pinned_clone = pinned.clone();
        let removal_source = db.source_epoch466().unwrap();
        let removal = [ExactRelationMutation {
            relation,
            inserted: vec![vec![crate::Value::I64(6)]],
            removed: vec![vec![crate::Value::I64(4)]],
        }];
        db.commit_exact_source_native466(TransactionId::new(96_469), &removal_source, &removal)
            .unwrap();
        let updated = vec![
            vec![crate::Value::I64(4)],
            vec![crate::Value::I64(5)],
            vec![crate::Value::I64(6)],
        ];
        assert_eq!(
            db.snapshot().unwrap().execute(&query).unwrap().rows(),
            updated
        );
        assert_eq!(pinned.execute_prepared(&prepared).unwrap().rows(), original);
        assert_eq!(pinned_clone.execute(&query).unwrap().rows(), original);
        db.checkpoint_source_native466().unwrap();
        // The read context retains the *single* runtime Arc and its
        // exclusive directory lock; release the pinned readers before a
        // second process/runtime can open this store.
        assert_eq!(pinned.execute_prepared(&prepared).unwrap().rows(), original);
        drop(pinned_clone);
        drop(pinned);
        drop(db);
        let reopened = Database::<kernel_revision::RowlessRevisionCandidate>::builder(&path)
            .storage(Storage::Directory)
            .open()
            .unwrap();
        assert_eq!(
            reopened.snapshot().unwrap().execute(&query).unwrap().rows(),
            updated
        );
        assert!(matches!(
            reopened
                .commit_exact_source_native466(
                    TransactionId::new(96_469),
                    &removal_source,
                    &removal,
                )
                .unwrap(),
            CommitOutcome::AlreadyCommitted { .. }
        ));
        drop(reopened);
        std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn rowless_prepared_read_rejects_unauthorized_relation_and_preserves_source_schema() {
        static NEXT: AtomicU64 = AtomicU64::new(100);
        let path = std::env::temp_dir().join(format!(
            "cfmd-cont467-bound-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed),
        ));
        let _ = std::fs::remove_dir_all(&path);
        let equivalence = crate::EquivalenceId::new(98_467);
        let relation = crate::RelationId::new(99_467);
        let db = Database::<kernel_revision::RowlessRevisionCandidate>::builder(&path)
            .storage(Storage::Directory)
            .schema(
                Schema::builder()
                    .equivalence(equivalence, PrimitiveEquivalence::I64Exact)
                    .relation(crate::RelationSchema::bag(
                        relation,
                        [crate::Type::i64()],
                        [equivalence],
                    ))
                    .build()
                    .unwrap(),
            )
            .create()
            .unwrap();
        let source = db.snapshot().unwrap();
        let valid = Query::scan(relation);
        let prepared = source.prepare(&valid).unwrap();
        assert!(
            source
                .execute_prepared(&prepared)
                .unwrap()
                .rows()
                .is_empty()
        );
        let missing = Query::scan(crate::RelationId::new(100_467));
        assert!(source.prepare(&missing).is_err());
        assert!(source.execute(&missing).is_err());
        drop(source);
        drop(db);
        std::fs::remove_dir_all(path).unwrap();
    }
}

#[cfg(test)]
mod cont468_pinned_object_index_tests {
    use super::*;

    #[test]
    fn typed_object_identity_postings_preserve_pinned_bag_fifo_across_checkpoint() {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let path = std::env::temp_dir().join(format!(
            "cfmd-cont468-object-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed),
        ));
        let _ = std::fs::remove_dir_all(&path);
        let kind = crate::TypeId::new(468_001);
        let relation = crate::RelationId::new(468_002);
        let identity_eq = crate::EquivalenceId::new(468_003);
        let payload_eq = crate::EquivalenceId::new(468_004);
        let schema = Schema::builder()
            .__entity_type(kind)
            .equivalence(
                identity_eq,
                PrimitiveEquivalence::HistoricalEntityIdExact(kind),
            )
            .equivalence(payload_eq, PrimitiveEquivalence::I64Exact)
            .relation(crate::RelationSchema::bag(
                relation,
                [
                    crate::Type::Scalar(crate::ScalarType::HistoricalEntityRef(kind)),
                    crate::Type::i64(),
                ],
                [identity_eq, payload_eq],
            ))
            .build()
            .unwrap();
        let db = Database::<kernel_revision::RowlessRevisionCandidate>::builder(&path)
            .storage(Storage::Directory)
            .schema(schema)
            .create()
            .unwrap();
        let id11 = crate::Value::HistoricalEntityRef(crate::EntityRef {
            entity_type: kind,
            id: 11,
        });
        let id22 = crate::Value::HistoricalEntityRef(crate::EntityRef {
            entity_type: kind,
            id: 22,
        });
        let original_rows = vec![
            vec![id11.clone(), crate::Value::I64(7)],
            vec![id22, crate::Value::I64(9)],
            vec![id11.clone(), crate::Value::I64(8)],
            vec![id11.clone(), crate::Value::I64(7)],
        ];
        let initial_epoch = db.source_epoch466().unwrap();
        db.commit_exact_source_native466(
            TransactionId::new(468_010),
            &initial_epoch,
            &[ExactRelationMutation {
                relation,
                inserted: original_rows.clone(),
                removed: vec![],
            }],
        )
        .unwrap();
        let pinned = db.snapshot().unwrap();
        let prepared = pinned.prepare(&Query::scan(relation)).unwrap();
        let matching = vec![
            original_rows[0].clone(),
            original_rows[2].clone(),
            original_rows[3].clone(),
        ];
        let identity_query = Query::scan(relation).filter_eq(0, id11.clone(), identity_eq);
        assert_eq!(pinned.execute(&identity_query).unwrap().rows(), matching);
        assert!(
            pinned
                .execute(&Query::scan(relation).filter_eq(
                    0,
                    crate::Value::HistoricalEntityRef(crate::EntityRef {
                        entity_type: kind,
                        id: 999
                    }),
                    identity_eq
                ))
                .unwrap()
                .rows()
                .is_empty()
        );
        assert!(
            pinned
                .execute(&Query::scan(relation).filter_eq(0, id11.clone(), payload_eq))
                .is_err()
        );
        assert_eq!(
            pinned
                .typed_identity_rows468(relation, 0, kind, 11)
                .unwrap(),
            matching
        );
        assert_eq!(prepared.execute(&pinned).unwrap().rows(), original_rows);
        assert!(
            pinned
                .typed_identity_rows468(relation, 0, kind, 999)
                .unwrap()
                .is_empty()
        );
        assert!(
            pinned
                .typed_identity_rows468(relation, 1, kind, 11)
                .is_err()
        );
        assert!(
            pinned
                .typed_identity_rows468(relation, 0, crate::TypeId::new(468_999), 11)
                .is_err()
        );
        let epoch = db.source_epoch466().unwrap();
        let removal = [ExactRelationMutation {
            relation,
            inserted: vec![],
            removed: vec![original_rows[0].clone()],
        }];
        db.commit_exact_source_native466(TransactionId::new(468_011), &epoch, &removal)
            .unwrap();
        let new_reader = db.snapshot().unwrap();
        assert_eq!(
            new_reader
                .typed_identity_rows468(relation, 0, kind, 11)
                .unwrap(),
            vec![original_rows[2].clone(), original_rows[3].clone()]
        );
        assert_eq!(
            pinned
                .typed_identity_rows468(relation, 0, kind, 11)
                .unwrap(),
            matching
        );
        assert_eq!(prepared.execute(&pinned).unwrap().rows(), original_rows);
        assert_eq!(
            new_reader.execute(&identity_query).unwrap().rows(),
            vec![original_rows[2].clone(), original_rows[3].clone()]
        );
        assert_eq!(pinned.execute(&identity_query).unwrap().rows(), matching);
        db.checkpoint_source_native466().unwrap();
        drop(new_reader);
        drop(pinned);
        drop(db);
        let reopened = Database::<kernel_revision::RowlessRevisionCandidate>::builder(&path)
            .storage(Storage::Directory)
            .open()
            .unwrap();
        assert_eq!(
            reopened
                .snapshot()
                .unwrap()
                .typed_identity_rows468(relation, 0, kind, 11)
                .unwrap(),
            vec![original_rows[2].clone(), original_rows[3].clone()]
        );
        assert_eq!(
            reopened
                .snapshot()
                .unwrap()
                .execute(&identity_query)
                .unwrap()
                .rows(),
            vec![original_rows[2].clone(), original_rows[3].clone()]
        );
        assert!(matches!(
            reopened
                .commit_exact_source_native466(TransactionId::new(468_011), &epoch, &removal,)
                .unwrap(),
            CommitOutcome::AlreadyCommitted { .. }
        ));
        drop(reopened);
        std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn common_prepared_execute_admits_full_and_rowless_without_routing() {
        static NEXT: AtomicU64 = AtomicU64::new(100);
        let path = std::env::temp_dir().join(format!(
            "cfmd-cont468-prepared-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed),
        ));
        let _ = std::fs::remove_dir_all(&path);
        let relation = crate::RelationId::new(468_020);
        let equivalence = crate::EquivalenceId::new(468_021);
        let schema = Schema::builder()
            .equivalence(equivalence, PrimitiveEquivalence::I64Exact)
            .relation(crate::RelationSchema::bag(
                relation,
                [crate::Type::i64()],
                [equivalence],
            ))
            .build()
            .unwrap();
        let db = Database::<kernel_revision::RowlessRevisionCandidate>::builder(&path)
            .storage(Storage::Directory)
            .schema(schema)
            .create()
            .unwrap();
        let pinned = db.snapshot().unwrap();
        let prepared = pinned.prepare(&Query::scan(relation)).unwrap();
        assert!(prepared.execute(&pinned).unwrap().rows().is_empty());
        let unsupported = pinned.prepare(&Query::scan(crate::RelationId::new(468_022)));
        assert!(unsupported.is_err());
        drop(pinned);
        drop(db);
        std::fs::remove_dir_all(path).unwrap();
    }
    #[test]
    fn object_lookup_requires_actual_authoritative_object_owner() {
        static NEXT: AtomicU64 = AtomicU64::new(200);
        let path = std::env::temp_dir().join(format!(
            "cfmd-cont468-object-owner-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed),
        ));
        let _ = std::fs::remove_dir_all(&path);
        let kind = crate::TypeId::new(468_201);
        let relation = RelationId::new(468_202);
        let equivalence = crate::EquivalenceId::new(468_203);
        let schema = Schema::builder()
            .__entity_type(kind)
            .equivalence(
                equivalence,
                PrimitiveEquivalence::HistoricalEntityIdExact(kind),
            )
            .relation(crate::RelationSchema::set(
                relation,
                [crate::Type::Scalar(crate::ScalarType::HistoricalEntityRef(
                    kind,
                ))],
                [equivalence],
            ))
            .__object(relation, kind, 0)
            .build()
            .unwrap();
        let db = Database::<kernel_revision::RowlessRevisionCandidate>::builder(&path)
            .storage(Storage::Directory)
            .schema(schema)
            .create()
            .unwrap();
        let pinned = db.snapshot().unwrap();
        assert!(
            pinned
                .object_identity_rows468(relation, 0, kind, 23)
                .unwrap()
                .is_empty()
        );
        assert!(
            pinned
                .object_identity_rows468(relation, 0, crate::TypeId::new(468_204), 23)
                .is_err()
        );
        assert!(
            pinned
                .object_identity_rows468(relation, 1, kind, 23)
                .is_err()
        );
        drop(pinned);
        drop(db);
        std::fs::remove_dir_all(path).unwrap();
    }
}

#[cfg(test)]
mod cont468_detached_reader_tests {
    use super::*;

    #[test]
    fn detached_immutable_reader_does_not_retain_exclusive_durable_writer_lock() {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let path = std::env::temp_dir().join(format!(
            "cfmd-cont468-detach-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed),
        ));
        let _ = std::fs::remove_dir_all(&path);
        let relation = RelationId::new(468_100);
        let equivalence = crate::EquivalenceId::new(468_101);
        let schema = Schema::builder()
            .equivalence(equivalence, PrimitiveEquivalence::I64Exact)
            .relation(crate::RelationSchema::bag(
                relation,
                [crate::Type::i64()],
                [equivalence],
            ))
            .build()
            .unwrap();
        let db = Database::<kernel_revision::RowlessRevisionCandidate>::builder(&path)
            .storage(Storage::Directory)
            .schema(schema)
            .create()
            .unwrap();
        let source = db.source_epoch466().unwrap();
        let initial_rows = vec![vec![crate::Value::I64(2)], vec![crate::Value::I64(2)]];
        db.commit_exact_source_native466(
            TransactionId::new(468_102),
            &source,
            &[ExactRelationMutation {
                relation,
                inserted: initial_rows.clone(),
                removed: vec![],
            }],
        )
        .unwrap();
        let detached = db.snapshot().unwrap().detach_source_native468().unwrap();
        let prepared = detached.prepare(&Query::scan(relation)).unwrap();
        assert_eq!(detached.revision(), RevisionId::new(2));
        assert_eq!(prepared.execute(&detached).unwrap().rows(), initial_rows);
        db.checkpoint_source_native466().unwrap();
        drop(db);
        // Retaining the old immutable view MUST NOT retain the directory lock.
        let reopened = Database::<kernel_revision::RowlessRevisionCandidate>::builder(&path)
            .storage(Storage::Directory)
            .open()
            .unwrap();
        let mutation_epoch = reopened.source_epoch466().unwrap();
        reopened
            .commit_exact_source_native466(
                TransactionId::new(468_103),
                &mutation_epoch,
                &[ExactRelationMutation {
                    relation,
                    inserted: vec![vec![crate::Value::I64(3)]],
                    removed: vec![vec![crate::Value::I64(2)]],
                }],
            )
            .unwrap();
        assert_eq!(prepared.execute(&detached).unwrap().rows(), initial_rows);
        assert_eq!(
            reopened
                .snapshot()
                .unwrap()
                .execute(&Query::scan(relation))
                .unwrap()
                .rows(),
            vec![vec![crate::Value::I64(2)], vec![crate::Value::I64(3)]]
        );
        assert!(detached.schema().unwrap().relation(relation).is_some());
        drop(reopened);
        assert_eq!(
            detached.execute(&Query::scan(relation)).unwrap().rows(),
            initial_rows
        );
        drop(detached);
        std::fs::remove_dir_all(path).unwrap();
    }
}

#[cfg(test)]
mod cont469_source_objects_tests {
    use super::*;
    use crate::{Object, RowCodec};

    crate::cfmd_entity! {
        #[derive(Debug, Clone)]
        pub struct Child469 => ChildProxy469 ("cont469.Child") {
            id pub id;
            fields { pub rank: i64 }
            refs { }
            optional_refs { }
            many { }
        }
    }
    crate::cfmd_entity! {
        #[derive(Debug, Clone)]
        pub struct Owner469 => OwnerProxy469 ("cont469.Owner") {
            id pub id;
            fields { pub label: i64 }
            refs { pub favorite: Child469 }
            optional_refs { }
            many { pub children: Child469 }
        }
    }
}

#[cfg(test)]
mod cont500_legacy_plan_rowless_handoff_tests {
    use super::*;
    use crate::Value;
}

#[cfg(test)]
mod cont501_sealed_guarded_journal_tests {
    use super::*;
    use crate::{EquivalenceId, PrimitiveEquivalence, RelationSchema, RuleValueExpr, Type, Value};
}

#[cfg(test)]
mod cont518_source_issued_object_effect_tests {
    use super::*;
    use crate::{Object, RowCodec};

    crate::cfmd_entity! {
        #[derive(Debug, Clone)]
        pub struct Item518 => ItemProxy518 ("cont518.Item") {
            id pub id;
            fields { pub rank: i64 }
            refs { }
            optional_refs { }
            many { }
        }
    }
}

#[cfg(test)]
mod cont541_native_object_carrier_tests {
    use super::*;
    use crate::{Object, RowCodec};
}

#[cfg(test)]
mod cont540_exact_object_carrier_tests {
    use super::*;
    use crate::{Object, RowCodec};
}

#[cfg(test)]
mod cont519_standard_rowless_plan_tests {
    use super::*;
    use crate::{
        EntityRef, EquivalenceId, PrimitiveEquivalence, RelationSchema, ScalarType, Type, TypeId,
        Value,
    };
    use kernel_durability::{DurableCarrierPatch, DurableModelDelta};

    fn path(test: &str) -> PathBuf {
        std::env::temp_dir().join(format!("cfmd-cont519-{test}-{}", std::process::id()))
    }
}

#[cfg(test)]
mod cont523_direct_full_owner_cutover_tests {
    use super::*;
    use crate::{EquivalenceId, PrimitiveEquivalence, RelationSchema, Type, Value};
    use std::sync::atomic::{AtomicU64, Ordering};
}

#[cfg(test)]
mod cont615_native_migration_control_tests {
    use super::*;

    #[test]
    fn cont616_query_transport_preflight_executes_on_pinned_bag_source() {
        use crate::MigrationRelationRule;
        let path = std::env::temp_dir().join(format!(
            "cfmd-cont616-migration-preflight-{}",
            std::process::id(),
        ));
        let _ = std::fs::remove_dir_all(&path);
        let source_relation = RelationId::new(616_011);
        let target_relation = RelationId::new(616_012);
        let equivalence = crate::EquivalenceId::new(616_013);
        let make_schema = |epoch, relation| {
            Schema::builder()
                .revisions(epoch, 1)
                .equivalence(equivalence, PrimitiveEquivalence::I64Exact)
                .relation(crate::RelationSchema::bag(
                    relation,
                    [crate::Type::i64()],
                    [equivalence],
                ))
                .build()
                .unwrap()
        };
        let source_schema = make_schema(616, source_relation);
        let native = Database::<kernel_revision::RowlessRevisionCandidate>::builder(&path)
            .storage(Storage::Directory)
            .schema(source_schema)
            .create()
            .unwrap();
        let model = crate::MigrationModel::new(616_015, make_schema(617, target_relation))
            .relation(MigrationRelationRule::Query {
                target: target_relation,
                query: Query::scan(source_relation),
            });
        let before = native.preflight_migration_source_native616(&model).unwrap();
        assert_eq!(before.target_relation_rows(), &[(target_relation, 0)]);
        let source = native.source_epoch466().unwrap();
        native
            .commit_exact_source_native466(
                TransactionId::new(616_017),
                &source,
                &[ExactRelationMutation {
                    relation: source_relation,
                    inserted: vec![
                        vec![crate::Value::I64(7)],
                        vec![crate::Value::I64(7)],
                        vec![crate::Value::I64(9)],
                    ],
                    removed: vec![],
                }],
            )
            .unwrap();
        let after = native.preflight_migration_source_native616(&model).unwrap();
        assert_eq!(after.target_relation_rows(), &[(target_relation, 3)]);
        assert_eq!(
            after.validation(),
            &native.validate_migration(&model).unwrap()
        );
        assert_ne!(
            before.validation().plan().source_revision(),
            after.validation().plan().source_revision()
        );
        drop(native);
        let reopened = Database::<kernel_revision::RowlessRevisionCandidate>::builder(&path)
            .storage(Storage::Directory)
            .open()
            .unwrap();
        assert_eq!(
            reopened
                .preflight_migration_source_native616(&model)
                .unwrap()
                .target_relation_rows(),
            &[(target_relation, 3)]
        );
        drop(reopened);
        std::fs::remove_dir_all(path).unwrap();
    }
}

#[cfg(test)]
mod cont622_native_public_migration_tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT: AtomicU64 = AtomicU64::new(1);

    #[test]
    fn cont622_public_native_prepared_migration_commits_and_retries_after_bag_wal() {
        let path = std::env::temp_dir().join(format!(
            "cfmd-cont622-native-migration-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed),
        ));
        let other_path = path.with_extension("other");
        let _ = std::fs::remove_dir_all(&path);
        let _ = std::fs::remove_dir_all(&other_path);
        let source_relation = RelationId::new(622_011);
        let target_relation = RelationId::new(622_012);
        let equivalence = crate::EquivalenceId::new(622_013);
        let schema = |epoch, relation| {
            Schema::builder()
                .revisions(epoch, 1)
                .equivalence(equivalence, PrimitiveEquivalence::I64Exact)
                .relation(crate::RelationSchema::bag(
                    relation,
                    [crate::Type::i64()],
                    [equivalence],
                ))
                .build()
                .unwrap()
        };
        let native = Database::<kernel_revision::RowlessRevisionCandidate>::builder(&path)
            .storage(Storage::Directory)
            .schema(schema(622, source_relation))
            .create()
            .unwrap();
        let other = Database::<kernel_revision::RowlessRevisionCandidate>::builder(&other_path)
            .storage(Storage::Directory)
            .schema(schema(622, source_relation))
            .create()
            .unwrap();
        let epoch = native.source_epoch466().unwrap();
        native
            .commit_exact_source_native466(
                TransactionId::new(622_020),
                &epoch,
                &[ExactRelationMutation {
                    relation: source_relation,
                    inserted: vec![
                        vec![crate::Value::I64(7)],
                        vec![crate::Value::I64(7)],
                        vec![crate::Value::I64(9)],
                    ],
                    removed: vec![],
                }],
            )
            .unwrap();
        let model = crate::MigrationModel::new(622_021, schema(623, target_relation)).relation(
            crate::MigrationRelationRule::Query {
                target: target_relation,
                query: Query::scan(source_relation),
            },
        );
        let other_prepared = other.prepare_migration(&model).unwrap();
        assert_eq!(
            native
                .execute_migration(
                    &other_prepared,
                    TransactionId::new(622_023),
                    crate::MigrationHistoryPolicy::Forget,
                )
                .unwrap_err()
                .kind(),
            ErrorKind::InvalidPlan
        );
        let prepared = native.prepare_migration(&model).unwrap();
        let twin_model = crate::MigrationModel::new(622_099, schema(623, target_relation))
            .relation(crate::MigrationRelationRule::Query {
                target: target_relation,
                query: Query::scan(source_relation),
            });
        let twin_prepared = native.prepare_migration(&twin_model).unwrap();
        assert_eq!(prepared.program, twin_prepared.program);
        assert_eq!(
            prepared.validation(),
            &native.validate_migration(&model).unwrap()
        );
        assert_eq!(
            prepared.preview().target_revision().raw(),
            prepared.plan().source_revision().raw() + 1
        );
        let conflict_model = crate::MigrationModel::new(622_022, schema(624, target_relation))
            .relation(crate::MigrationRelationRule::Query {
                target: target_relation,
                query: Query::scan(source_relation),
            });
        let conflicting = native.prepare_migration(&conflict_model).unwrap();
        let wrong_complement = migration_forget_complement622(1, 2, prepared.migration_id);
        assert!(
            native
                .runtime
                .migrate_schema_source_native621(
                    kernel_types::ClientTransactionId::new(622_023),
                    kernel_types::RevisionId::new(prepared.target_revision.raw()),
                    &prepared.program,
                    &wrong_complement,
                )
                .is_err()
        );
        assert!(matches!(
            native
                .execute_migration(
                    &prepared,
                    TransactionId::new(622_023),
                    crate::MigrationHistoryPolicy::Forget,
                )
                .unwrap(),
            CommitOutcome::Committed { .. }
        ));
        assert!(matches!(
            native
                .execute_migration(
                    &prepared,
                    TransactionId::new(622_023),
                    crate::MigrationHistoryPolicy::Forget,
                )
                .unwrap(),
            CommitOutcome::AlreadyCommitted { .. }
        ));
        assert_eq!(
            native
                .execute_migration(
                    &twin_prepared,
                    TransactionId::new(622_023),
                    crate::MigrationHistoryPolicy::Forget,
                )
                .unwrap_err()
                .kind(),
            ErrorKind::TransactionConflict
        );
        assert_eq!(
            native
                .execute_migration(
                    &conflicting,
                    TransactionId::new(622_023),
                    crate::MigrationHistoryPolicy::Forget,
                )
                .unwrap_err()
                .kind(),
            ErrorKind::TransactionConflict
        );
        assert_eq!(
            native
                .snapshot()
                .unwrap()
                .execute(&Query::scan(target_relation))
                .unwrap()
                .rows(),
            &[
                vec![crate::Value::I64(7)],
                vec![crate::Value::I64(7)],
                vec![crate::Value::I64(9)],
            ]
        );
        drop(native);
        let reopened = Database::<kernel_revision::RowlessRevisionCandidate>::builder(&path)
            .storage(Storage::Directory)
            .open()
            .unwrap();
        assert_eq!(
            reopened
                .snapshot()
                .unwrap()
                .execute(&Query::scan(target_relation))
                .unwrap()
                .rows(),
            &[
                vec![crate::Value::I64(7)],
                vec![crate::Value::I64(7)],
                vec![crate::Value::I64(9)],
            ]
        );
        let twin_complement = migration_forget_complement622(622, 623, 622_099);
        assert!(matches!(
            reopened.runtime.migrate_schema_source_native621(
                kernel_types::ClientTransactionId::new(622_023),
                kernel_types::RevisionId::new(prepared.target_revision.raw()),
                &prepared.program,
                &twin_complement,
            ),
            Err(kernel_plan::DurableRuntimeCommitError::TransactionIdConflict { .. })
        ));
        drop(reopened);
        drop(other);
        std::fs::remove_dir_all(path).unwrap();
        std::fs::remove_dir_all(other_path).unwrap();
    }
}

#[cfg(test)]
mod cont635_typed_native_builder_tests {
    use super::*;

    #[test]
    fn native_builder_is_source_native_from_construction_through_reopen() {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let path = std::env::temp_dir().join(format!(
            "cfmd-cont635-native-builder-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed),
        ));
        let _ = std::fs::remove_dir_all(&path);
        let relation = RelationId::new(635_001);
        let eq = crate::EquivalenceId::new(635_002);
        let schema = Schema::builder()
            .revisions(635, 1)
            .equivalence(eq, PrimitiveEquivalence::I64Exact)
            .relation(crate::RelationSchema::bag(
                relation,
                [crate::Type::i64()],
                [eq],
            ))
            .build()
            .unwrap();
        let database: SourceNativeDatabase466 =
            Database::<kernel_revision::RowlessRevisionCandidate>::builder_source_native(&path)
                .storage(Storage::Directory)
                .schema(schema)
                .create()
                .unwrap();
        let epoch = database.source_epoch466().unwrap();
        assert!(matches!(
            database
                .commit_exact_source_native466(
                    TransactionId::new(635_003),
                    &epoch,
                    &[ExactRelationMutation {
                        relation,
                        inserted: vec![vec![crate::Value::I64(5)], vec![crate::Value::I64(5)]],
                        removed: Vec::new(),
                    }],
                )
                .unwrap(),
            CommitOutcome::Committed { .. }
        ));
        drop(database);
        let reopened: SourceNativeDatabase466 =
            DatabaseBuilder::<kernel_revision::RowlessRevisionCandidate>::new(&path)
                .storage(Storage::Directory)
                .open()
                .unwrap();
        assert_eq!(
            reopened
                .snapshot()
                .unwrap()
                .execute(&Query::scan(relation))
                .unwrap()
                .rows(),
            &[vec![crate::Value::I64(5)], vec![crate::Value::I64(5)],]
        );
        drop(reopened);
        std::fs::remove_dir_all(path).unwrap();
    }
}

#[cfg(test)]
mod cont636_public_recovered_prepare_tests {
    use super::*;
    use kernel_durability::{DurableRevisionDescriptor, DurableRevisionStore, RevisionDurability};

    #[test]
    fn public_native_abort_retirement_preserves_reopen_and_reuses_txid() {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let path = std::env::temp_dir().join(format!(
            "cfmd-cont636-public-abort-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed),
        ));
        let _ = std::fs::remove_dir_all(&path);
        let relation = RelationId::new(636_001);
        let equivalence = crate::EquivalenceId::new(636_002);
        let schema = Schema::builder()
            .revisions(636, 1)
            .equivalence(equivalence, PrimitiveEquivalence::I64Exact)
            .relation(crate::RelationSchema::bag(
                relation,
                [crate::Type::i64()],
                [equivalence],
            ))
            .build()
            .unwrap();
        let native = SourceNativeDatabase466::builder_source_native(&path)
            .storage(Storage::Directory)
            .schema(schema)
            .create()
            .unwrap();
        let pinned = native.source_epoch466().unwrap();
        let source_revision = kernel_types::RevisionId::new(pinned.revision().raw());
        let target_revision = kernel_types::RevisionId::new(source_revision.raw() + 1);
        let source_schema = pinned.source_context.schema.revision;
        let target_schema = kernel_types::SchemaRevisionId::new(source_schema.raw() + 1);
        let mut target_context = pinned.source_context.clone();
        target_context.schema.revision = target_schema;
        let program =
            kernel_transport::SchemaMigrationProgram::new(target_context, Vec::new(), Vec::new());
        let txid = TransactionId::new(636_003);
        let descriptor = DurableRevisionDescriptor::schema_migration_program(
            kernel_types::ClientTransactionId::new(txid.raw()),
            source_revision,
            target_revision,
            program,
            migration_forget_complement622(source_schema.raw(), target_schema.raw(), 636_004),
            native.runtime.semantic_registry(),
        )
        .unwrap();
        drop(native);

        let (mut writer, scan) = DurableRevisionStore::open(&path).unwrap();
        assert_eq!(scan.durable_revision(), source_revision);
        writer.durably_prepare(&descriptor).unwrap();
        drop(writer);

        let native = SourceNativeDatabase466::builder_source_native(&path)
            .storage(Storage::Directory)
            .open()
            .unwrap();
        assert_eq!(
            native.snapshot().unwrap().revision().raw(),
            source_revision.raw()
        );
        native.retire_recovered_prepare633(txid).unwrap();
        assert!(native.retire_recovered_prepare633(txid).is_err());
        drop(native);

        let native = SourceNativeDatabase466::builder_source_native(&path)
            .storage(Storage::Directory)
            .open()
            .unwrap();
        let epoch = native.source_epoch466().unwrap();
        assert_eq!(epoch.revision().raw(), source_revision.raw());
        let inserted = [ExactRelationMutation {
            relation,
            inserted: vec![vec![crate::Value::I64(3)], vec![crate::Value::I64(3)]],
            removed: Vec::new(),
        }];
        assert!(matches!(
            native
                .commit_exact_source_native466(txid, &epoch, &inserted)
                .unwrap(),
            CommitOutcome::Committed { .. }
        ));
        assert!(matches!(
            native
                .commit_exact_source_native466(txid, &epoch, &inserted)
                .unwrap(),
            CommitOutcome::AlreadyCommitted { .. }
        ));
        drop(native);
        let reopened = SourceNativeDatabase466::builder_source_native(&path)
            .storage(Storage::Directory)
            .open()
            .unwrap();
        assert_eq!(
            reopened
                .snapshot()
                .unwrap()
                .execute(&Query::scan(relation))
                .unwrap()
                .rows(),
            &[vec![crate::Value::I64(3)], vec![crate::Value::I64(3)]]
        );
        assert!(reopened.retire_recovered_prepare633(txid).is_err());
        drop(reopened);
        std::fs::remove_dir_all(path).unwrap();
    }
}

#[cfg(test)]
mod cont1050_typed_object_gamma_tests {
    use super::*;
    use crate::{Object, RowCodec};

    crate::cfmd_entity! {
        #[derive(Debug, Clone)]
        pub struct Text1050 => TextProxy1050 ("cont1050.Text") {
            id pub id;
            fields { pub label: String }
            refs { }
            optional_refs { pub nickname: Text1050 }
            many { }
        }
    }

    #[test]
    fn direct_object_and_plan_require_exact_gamma_and_columns() {
        let original = Schema::builder().object::<Text1050>().build().unwrap();
        let db = Database::create_volatile(original.clone()).unwrap();
        assert!(db.objects::<Text1050>().is_ok());
        assert!(db.plan().unwrap().objects::<Text1050>().is_ok());
        for variant in 0..3 {
            let mut schema = original.clone();
            match variant {
                0 => {
                    schema.equivalences.insert(
                        crate::EquivalenceId::new(crate::object::__semantic_id(
                            "cfmd.object.field-equivalence.v1",
                            Text1050::KEY,
                            "label",
                        )),
                        PrimitiveEquivalence::TextAsciiCaseInsensitive,
                    );
                }
                1 => {
                    schema.orderings.insert(
                        crate::OrderingId::new(crate::object::__semantic_id(
                            "cfmd.object.field-ordering.v1",
                            Text1050::KEY,
                            "label",
                        )),
                        PrimitiveOrdering::TextAsciiCaseInsensitiveThenBinary,
                    );
                }
                2 => {
                    let original_relation = schema
                        .relations()
                        .find(|r| r.id() == Text1050::relation_id())
                        .unwrap();
                    let mut columns = original_relation
                        .column_ids()
                        .iter()
                        .copied()
                        .zip(original_relation.columns().iter().cloned())
                        .collect::<Vec<_>>();
                    columns[1].0 = crate::RelationColumnId::new(1050_333);
                    let crate::RelationSemantics::Set {
                        column_equivalences,
                    } = original_relation.semantics()
                    else {
                        panic!("authoritative object must be Set");
                    };
                    schema.relations.insert(
                        Text1050::relation_id(),
                        crate::RelationSchema::set_with_column_ids(
                            Text1050::relation_id(),
                            columns,
                            column_equivalences.clone(),
                        ),
                    );
                }
                _ => unreachable!(),
            }
            let db = Database::create_volatile(schema).unwrap();
            assert_eq!(
                db.objects::<Text1050>().unwrap_err().kind(),
                ErrorKind::InvalidSchema,
                "variant {variant}"
            );
            assert_eq!(
                db.plan().unwrap().objects::<Text1050>().unwrap_err().kind(),
                ErrorKind::InvalidSchema
            );
        }
    }
}
