use std::{
    collections::BTreeSet,
    fmt,
    sync::{Arc, RwLock},
};

use crate::{
    CommitOutcome, Database, Error, ErrorKind, MigrationHistoryPolicy, MigrationModel,
    MigrationObservation, MigrationPlan, MigrationPreview, MigrationSecurityImpact,
    MigrationSecurityImpactDigest, MigrationValidation, PreparedMigration, PrincipalId, Result,
    RevisionId, TransactionId,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum DatabaseControlPermission {
    SchemaPublish,
    AccessPolicyAdmin,
    MigrationDataInspect,
    Declassify,
    Export,
    Restore,
    Fork,
    AuthorityTransfer,
    PersistenceTransition,
    ProtectionReconfigure,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DatabaseControlPermissionSet(BTreeSet<DatabaseControlPermission>);

impl DatabaseControlPermissionSet {
    #[must_use]
    pub const fn new() -> Self {
        Self(BTreeSet::new())
    }

    #[must_use]
    pub fn with(mut self, permission: DatabaseControlPermission) -> Self {
        self.0.insert(permission);
        self
    }

    #[must_use]
    pub fn contains(&self, permission: DatabaseControlPermission) -> bool {
        self.0.contains(&permission)
    }

    pub fn iter(&self) -> impl Iterator<Item = DatabaseControlPermission> + '_ {
        self.0.iter().copied()
    }
}

impl FromIterator<DatabaseControlPermission> for DatabaseControlPermissionSet {
    fn from_iter<T: IntoIterator<Item = DatabaseControlPermission>>(iter: T) -> Self {
        Self(iter.into_iter().collect())
    }
}

impl<const N: usize> From<[DatabaseControlPermission; N]> for DatabaseControlPermissionSet {
    fn from(value: [DatabaseControlPermission; N]) -> Self {
        Self(value.into_iter().collect())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatabaseControlSnapshot {
    generation: u64,
    permissions: DatabaseControlPermissionSet,
    revoked: bool,
}

impl DatabaseControlSnapshot {
    #[must_use]
    pub const fn generation(&self) -> u64 {
        self.generation
    }

    #[must_use]
    pub const fn permissions(&self) -> &DatabaseControlPermissionSet {
        &self.permissions
    }

    #[must_use]
    pub const fn is_revoked(&self) -> bool {
        self.revoked
    }
}

#[derive(Debug)]
struct DatabaseControlState {
    generation: u64,
    permissions: DatabaseControlPermissionSet,
    revoked: bool,
}

#[derive(Clone)]
pub struct DatabaseControlCredential {
    principal: PrincipalId,
    state: Arc<RwLock<DatabaseControlState>>,
}

impl fmt::Debug for DatabaseControlCredential {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("DatabaseControlCredential")
            .field("principal", &self.principal)
            .field("snapshot", &self.snapshot().ok())
            .finish_non_exhaustive()
    }
}

impl DatabaseControlCredential {
    /// Constructs the mutable control-plane root after an external authenticator has
    /// verified one administrative credential. Only this root may rotate/revoke claims;
    /// derived `DatabaseControlSession`s are use-only live views.
    #[must_use]
    pub fn authenticated(
        principal: PrincipalId,
        permissions: DatabaseControlPermissionSet,
    ) -> Self {
        Self {
            principal,
            state: Arc::new(RwLock::new(DatabaseControlState {
                generation: 0,
                permissions,
                revoked: false,
            })),
        }
    }

    #[must_use]
    pub const fn principal(&self) -> PrincipalId {
        self.principal
    }

    #[must_use]
    pub fn session(&self) -> DatabaseControlSession {
        DatabaseControlSession {
            principal: self.principal,
            state: Arc::clone(&self.state),
        }
    }

    pub fn snapshot(&self) -> Result<DatabaseControlSnapshot> {
        snapshot_control_state(&self.state)
    }

    pub fn rotate_permissions(&self, permissions: DatabaseControlPermissionSet) -> Result<u64> {
        let mut state = self.state.write().map_err(|_| control_state_poisoned())?;
        if state.revoked {
            return Err(control_revoked(self.principal));
        }
        state.generation = state.generation.checked_add(1).ok_or_else(|| {
            Error::new(
                ErrorKind::Internal,
                "database-control generation overflowed",
            )
        })?;
        state.permissions = permissions;
        Ok(state.generation)
    }

    pub fn revoke(&self) -> Result<bool> {
        let mut state = self.state.write().map_err(|_| control_state_poisoned())?;
        if state.revoked {
            return Ok(false);
        }
        state.generation = state.generation.checked_add(1).ok_or_else(|| {
            Error::new(
                ErrorKind::Internal,
                "database-control generation overflowed",
            )
        })?;
        state.revoked = true;
        Ok(true)
    }
}

#[derive(Clone)]
pub struct DatabaseControlSession {
    principal: PrincipalId,
    state: Arc<RwLock<DatabaseControlState>>,
}

impl fmt::Debug for DatabaseControlSession {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("DatabaseControlSession")
            .field("principal", &self.principal)
            .field("snapshot", &self.snapshot().ok())
            .finish_non_exhaustive()
    }
}

impl PartialEq for DatabaseControlSession {
    fn eq(&self, other: &Self) -> bool {
        self.principal == other.principal && Arc::ptr_eq(&self.state, &other.state)
    }
}

impl Eq for DatabaseControlSession {}

impl DatabaseControlSession {
    #[must_use]
    pub const fn principal(&self) -> PrincipalId {
        self.principal
    }

    pub fn snapshot(&self) -> Result<DatabaseControlSnapshot> {
        snapshot_control_state(&self.state)
    }

    fn approve_migration_for_database(
        &self,
        database_identity: u64,
        impact: &MigrationSecurityImpact,
    ) -> Result<MigrationSecurityApproval> {
        let state = self.state.read().map_err(|_| control_state_poisoned())?;
        if state.revoked {
            return Err(control_revoked(self.principal));
        }
        require_impact_approval_permissions(self.principal, &state.permissions, impact)?;
        Ok(MigrationSecurityApproval {
            database_identity,
            source_revision: impact.source_revision(),
            migration_id: impact.migration_id(),
            impact_digest: impact.digest(),
            impact: impact.clone(),
            authority_principal: self.principal,
            authority_generation: state.generation,
            authority: self.clone(),
        })
    }

    pub fn require(&self, permission: DatabaseControlPermission) -> Result<()> {
        let state = self.state.read().map_err(|_| control_state_poisoned())?;
        if state.revoked {
            return Err(control_revoked(self.principal));
        }
        if state.permissions.contains(permission) {
            Ok(())
        } else {
            Err(control_denied(self.principal, permission))
        }
    }

    fn with_permission<T>(
        &self,
        permission: DatabaseControlPermission,
        operation: impl FnOnce() -> Result<T>,
    ) -> Result<T> {
        let state = self.state.read().map_err(|_| control_state_poisoned())?;
        if state.revoked {
            return Err(control_revoked(self.principal));
        }
        if !state.permissions.contains(permission) {
            return Err(control_denied(self.principal, permission));
        }
        operation()
    }
}

fn snapshot_control_state(
    state: &Arc<RwLock<DatabaseControlState>>,
) -> Result<DatabaseControlSnapshot> {
    let state = state.read().map_err(|_| control_state_poisoned())?;
    Ok(DatabaseControlSnapshot {
        generation: state.generation,
        permissions: state.permissions.clone(),
        revoked: state.revoked,
    })
}

#[derive(Clone)]
pub struct MigrationSecurityApproval {
    database_identity: u64,
    source_revision: RevisionId,
    migration_id: u128,
    impact_digest: MigrationSecurityImpactDigest,
    impact: MigrationSecurityImpact,
    authority_principal: PrincipalId,
    authority_generation: u64,
    authority: DatabaseControlSession,
}

impl fmt::Debug for MigrationSecurityApproval {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("MigrationSecurityApproval")
            .field("database_identity", &"<runtime-bound>")
            .field("source_revision", &self.source_revision)
            .field("migration_id", &self.migration_id)
            .field("impact_digest", &self.impact_digest)
            .field("authority_principal", &self.authority_principal)
            .field("authority_generation", &self.authority_generation)
            .finish_non_exhaustive()
    }
}

impl MigrationSecurityApproval {
    #[must_use]
    pub const fn source_revision(&self) -> RevisionId {
        self.source_revision
    }

    #[must_use]
    pub const fn migration_id(&self) -> u128 {
        self.migration_id
    }

    #[must_use]
    pub const fn impact_digest(&self) -> MigrationSecurityImpactDigest {
        self.impact_digest
    }

    #[must_use]
    pub const fn authority_principal(&self) -> PrincipalId {
        self.authority_principal
    }

    #[must_use]
    pub const fn authority_generation(&self) -> u64 {
        self.authority_generation
    }

    pub(crate) fn verify_for(
        &self,
        database_identity: u64,
        impact: &MigrationSecurityImpact,
    ) -> Result<()> {
        if self.database_identity != database_identity
            || self.source_revision != impact.source_revision()
            || self.migration_id != impact.migration_id()
            || self.impact_digest != impact.digest()
            || self.impact != *impact
        {
            return Err(Error::new(
                ErrorKind::InvalidPlan,
                "migration security approval does not match the exact sealed migration impact",
            ));
        }

        let state = self
            .authority
            .state
            .read()
            .map_err(|_| control_state_poisoned())?;
        if state.revoked {
            return Err(control_revoked(self.authority_principal));
        }
        if state.generation != self.authority_generation {
            return Err(Error::new(
                ErrorKind::PermissionDenied,
                format!(
                    "migration security approval from principal {} was issued at control generation {}, current generation is {}",
                    self.authority_principal.raw(),
                    self.authority_generation,
                    state.generation
                ),
            ));
        }
        require_impact_approval_permissions(self.authority_principal, &state.permissions, impact)
    }
}

fn require_impact_approval_permissions(
    principal: PrincipalId,
    permissions: &DatabaseControlPermissionSet,
    impact: &MigrationSecurityImpact,
) -> Result<()> {
    if !impact.access_policy_changes().is_empty()
        && !permissions.contains(DatabaseControlPermission::AccessPolicyAdmin)
    {
        return Err(control_denied(
            principal,
            DatabaseControlPermission::AccessPolicyAdmin,
        ));
    }
    if !impact.declassification_edges().is_empty()
        && !permissions.contains(DatabaseControlPermission::Declassify)
    {
        return Err(control_denied(
            principal,
            DatabaseControlPermission::Declassify,
        ));
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ControlAuthority {
    Unrestricted,
    Session(DatabaseControlSession),
}

impl ControlAuthority {
    pub(crate) fn require(&self, permission: DatabaseControlPermission) -> Result<()> {
        match self {
            Self::Unrestricted => Ok(()),
            Self::Session(session) => session.require(permission),
        }
    }

    pub(crate) fn with_permission<T>(
        &self,
        permission: DatabaseControlPermission,
        operation: impl FnOnce() -> Result<T>,
    ) -> Result<T> {
        match self {
            Self::Unrestricted => operation(),
            Self::Session(session) => session.with_permission(permission, operation),
        }
    }
}

#[derive(Debug, Clone)]
pub struct AdminDatabase<R = kernel_revision::RowlessRevisionCandidate> {
    database: Database<R>,
    authority: ControlAuthority,
}

impl<R> AdminDatabase<R> {
    pub(crate) fn new(database: Database<R>, session: DatabaseControlSession) -> Self {
        Self {
            database,
            authority: ControlAuthority::Session(session),
        }
    }

    #[must_use]
    pub fn control_session(&self) -> &DatabaseControlSession {
        match &self.authority {
            ControlAuthority::Session(session) => session,
            ControlAuthority::Unrestricted => unreachable!("AdminDatabase is always restricted"),
        }
    }
}

/// Native administration keeps the same control-plane credential authority but
/// invokes only the rowless durable checkpoint issuer.
impl AdminDatabase<kernel_revision::RowlessRevisionCandidate> {
    pub fn checkpoint(&self) -> Result<RevisionId> {
        self.authority
            .with_permission(DatabaseControlPermission::PersistenceTransition, || {
                self.database.checkpoint_source_native466()
            })
    }
}

fn control_denied(principal: PrincipalId, permission: DatabaseControlPermission) -> Error {
    Error::new(
        ErrorKind::PermissionDenied,
        format!(
            "database-control principal {} lacks {permission:?}",
            principal.raw()
        ),
    )
}

fn control_revoked(principal: PrincipalId) -> Error {
    Error::new(
        ErrorKind::PermissionDenied,
        format!("database-control principal {} is revoked", principal.raw()),
    )
}

fn control_state_poisoned() -> Error {
    Error::new(ErrorKind::Internal, "database-control state lock poisoned")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        AccessCapability, FieldId, MigrationFieldRule, MigrationHistoryPolicy, MigrationValueExpr,
        Role, Schema, SchemaAccess, Type, TypeId,
    };
    use std::fs;

    fn temp_path(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("cfmd-pass582-{name}-{}", std::process::id()))
    }
}
