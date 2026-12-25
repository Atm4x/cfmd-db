use crate::runtime::ReadContext;
use crate::{
    DetachedReadContext468, Id, Object, Result, RevisionId, SemanticRuleExpr, SourceObjectPatch472,
    SourceObjectSet469, SourceOwnedClosure476, SourcePlan479, SourceScalarPatchBatch473,
    TransactionId, Value, ValueCodec,
};

/// Whether a transaction may be semantically transported to a newer live head.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum IntentBasis {
    Adaptive,
    Snapshot,
}

#[derive(Clone)]
enum JournalFormation472 {
    Source {
        reader: DetachedReadContext468,
        database_identity: u64,
    },
}

impl JournalFormation472 {
    fn revision(&self) -> RevisionId {
        match self {
            Self::Source { reader, .. } => reader.revision(),
        }
    }

    fn database_identity(&self) -> u64 {
        match self {
            Self::Source {
                database_identity, ..
            } => *database_identity,
        }
    }

    fn authority(&self) -> &crate::security::RuntimeAuthority {
        match self {
            Self::Source { reader, .. } => reader.runtime_authority472(),
        }
    }
}

/// One passive atomic set of write intentions.
///
/// `IntentJournal::new()` is intentionally not attached to a database or revision. Its first
/// object/relationship mutation binds the exact effect construction to that database's then-current
/// read world, but that revision is only provenance: [`crate::Database::commit`] may transport the
/// already-formed effect through later compatible history using the kernel change algebra.
///
/// `IntentJournal::from(snapshot)` is different: the supplied snapshot is part of the caller's
/// intent. A newer head therefore invalidates publication rather than being transported silently.
#[derive(Clone)]
pub struct IntentJournal {
    id: Option<TransactionId>,
    context: Option<JournalFormation472>,
    source_scalar_batch473: Option<SourceScalarPatchBatch473>,
    source_owned_closure477: Option<SourceOwnedClosure476>,
    source_plan484: Option<SourcePlan479>,
    requirements: Vec<IntentRequirement>,
    source_passive_rules495: Vec<crate::source_scope488::PassiveRule495>,
    scoped_relational_observations: Vec<kernel_plan::RuntimeRelationalCausalObservation>,
    basis: IntentBasis,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct IntentRequirement {
    pub(crate) relation: crate::RelationId,
    pub(crate) entity: u128,
    pub(crate) identity_column: usize,
    pub(crate) identity_value: Value,
    pub(crate) expression: SemanticRuleExpr,
}

fn push_len(out: &mut Vec<u8>, len: usize) {
    out.extend_from_slice(&u64::try_from(len).unwrap_or(u64::MAX).to_le_bytes());
}

pub(crate) fn encode_guard_rule494(
    relation: crate::RelationId,
    entity: u128,
    identity_column: usize,
    expression: &SemanticRuleExpr,
) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&relation.raw().to_le_bytes());
    out.extend_from_slice(&entity.to_le_bytes());
    out.extend_from_slice(
        &u64::try_from(identity_column)
            .unwrap_or(u64::MAX)
            .to_le_bytes(),
    );
    let rule = crate::schema::semantic_rule_to_kernel(expression.clone());
    out.extend_from_slice(&kernel_schema::canonical_semantic_rule_bytes(&rule));
    out
}

fn encode_requirement(requirement: &IntentRequirement) -> Vec<u8> {
    encode_guard_rule494(
        requirement.relation,
        requirement.entity,
        requirement.identity_column,
        &requirement.expression,
    )
}

/// The one canonical client-guard identity substrate, shared by full and
/// source-native declarative guards. Query receipts are separate proof data.
pub(crate) fn canonical_guard_digest494(
    requirements: &[Vec<u8>],
) -> Option<kernel_durability::ClientIntentGuardDigest> {
    if requirements.is_empty() {
        return None;
    }
    let mut encoded = requirements.to_vec();
    encoded.sort();
    encoded.dedup();
    let mut canonical = b"CFMD-TX-REQUIREMENTS-v1\0".to_vec();
    push_len(&mut canonical, encoded.len());
    for requirement in encoded {
        push_len(&mut canonical, requirement.len());
        canonical.extend_from_slice(&requirement);
    }
    Some(kernel_durability::ClientIntentGuardDigest::canonical(
        &canonical,
    ))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IntentReadiness {
    Unbound,
    Ready {
        revision: RevisionId,
    },
    Rebasable {
        base_revision: RevisionId,
        current_revision: RevisionId,
        intervening_effect_count: usize,
    },
    SnapshotChanged {
        snapshot_revision: RevisionId,
        current_revision: RevisionId,
    },
    Conflict {
        base_revision: RevisionId,
        current_revision: RevisionId,
        conflicting_effects: Vec<u128>,
        coordination_effects: Vec<u128>,
        conflicting_coordinates: usize,
        opaque_effects: Vec<u128>,
    },
}

impl std::fmt::Debug for IntentJournal {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("IntentJournal")
            .field("id", &self.id)
            .field("origin_revision", &self.origin_revision())
            .field("snapshot_bound", &self.is_snapshot_bound())
            .field("requirements", &self.requirements.len())
            .field("is_empty", &self.is_empty())
            .finish_non_exhaustive()
    }
}

impl Default for IntentJournal {
    fn default() -> Self {
        Self::new()
    }
}

impl IntentJournal {
    /// Creates an empty adaptive transaction.
    ///
    /// It has no database/revision authority until its first mutation. `IntentJournal` identity is
    /// generated lazily from the operating system CSPRNG when the first exact effect is added.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            id: None,
            context: None,
            source_scalar_batch473: None,
            source_owned_closure477: None,
            source_plan484: None,
            requirements: Vec::new(),
            source_passive_rules495: Vec::new(),
            scoped_relational_observations: Vec::new(),
            basis: IntentBasis::Adaptive,
        }
    }

    /// Bind an existing transaction to a pinned source-native formation snapshot.
    /// Only read methods are supported until source-certified object mutation
    /// planning can publish directly through the single rowless WAL owner.
    /// The returned journal does not retain any durable runtime writer.
    pub fn from_source_snapshot472(
        snapshot: ReadContext<kernel_revision::RowlessRevisionCandidate>,
    ) -> Result<Self> {
        let database_identity = snapshot.source_database_identity472();
        let reader = snapshot.detach_source_native468()?;
        Ok(Self {
            id: None,
            context: Some(JournalFormation472::Source {
                reader,
                database_identity,
            }),
            source_scalar_batch473: None,
            source_owned_closure477: None,
            source_plan484: None,
            requirements: Vec::new(),
            source_passive_rules495: Vec::new(),
            scoped_relational_observations: Vec::new(),
            basis: IntentBasis::Snapshot,
        })
    }

    pub fn source_objects472<E: Object>(&self) -> Result<SourceObjectSet469<E>> {
        match &self.context {
            Some(JournalFormation472::Source { reader, .. }) => reader.source_objects469::<E>(),
            None => Err(crate::Error::new(
                crate::ErrorKind::InvalidPlan,
                "transaction has no pinned source-native formation snapshot",
            )),
        }
    }

    /// Stage a source-certified scalar object effect in this pinned journal.
    /// No full Plan is created and no writer is retained. Multiple edits to
    /// one object must be coalesced with SourceScalarPatchBuilder473 first.
    pub fn add_source_scalar_patch473(&mut self, patch: SourceObjectPatch472) -> Result<&mut Self> {
        match &self.context {
            Some(JournalFormation472::Source {
                reader,
                database_identity,
            }) => patch.validate_formation473(*database_identity, reader)?,
            _ => {
                return Err(crate::Error::new(
                    crate::ErrorKind::InvalidPlan,
                    "source-native scalar journal requires a pinned source formation",
                ));
            }
        }
        if self.source_owned_closure477.is_some() || self.source_plan484.is_some() {
            return Err(crate::Error::new(
                crate::ErrorKind::InvalidPlan,
                "source journal must not mix scalar effects with a certified ownership closure",
            ));
        }
        if !self.requirements.is_empty() || !self.scoped_relational_observations.is_empty() {
            return Err(crate::Error::new(
                crate::ErrorKind::InvalidPlan,
                "source scalar journal cannot silently discard legacy plans or requirements",
            ));
        }
        let previous_id = self.id;
        self.ensure_identity()?;
        let result = match &mut self.source_scalar_batch473 {
            Some(batch) => batch.append(patch),
            None => {
                self.source_scalar_batch473 = Some(SourceScalarPatchBatch473::from_patch(patch));
                Ok(())
            }
        };
        if let Err(error) = result {
            self.id = previous_id;
            return Err(error);
        }
        Ok(self)
    }

    /// Form one typed scalar write using this journal's immutable source.
    pub fn set_source_scalar473<E, V, F, P>(
        &mut self,
        id: Id<E>,
        field: F,
        value: V,
    ) -> Result<&mut Self>
    where
        E: Object,
        V: crate::ObjectValue,
        F: FnOnce(&E::Proxy) -> P,
        P: crate::ObjectPatchField<E, V>,
    {
        let patch = self
            .source_objects472::<E>()?
            .stage_scalar_patch472(id, field, value)?;
        self.add_source_scalar_patch473(patch)
    }

    /// Add one source-certified least fixed-point deletion to the pinned
    /// journal. Mixing independent deltas is not yet proven safe: the closure
    /// must remain the entire exact atomic publication effect.
    pub fn add_source_owned_closure477(
        &mut self,
        closure: SourceOwnedClosure476,
    ) -> Result<&mut Self> {
        match &self.context {
            Some(JournalFormation472::Source {
                reader,
                database_identity,
            }) => closure.validate_journal_formation477(*database_identity, reader)?,
            _ => {
                return Err(crate::Error::new(
                    crate::ErrorKind::InvalidPlan,
                    "ownership closure journal requires a pinned rowless source",
                ));
            }
        }
        if self.source_scalar_batch473.is_some()
            || self.source_owned_closure477.is_some()
            || self.source_plan484.is_some()
            || !self.requirements.is_empty()
            || !self.scoped_relational_observations.is_empty()
        {
            return Err(crate::Error::new(
                crate::ErrorKind::InvalidPlan,
                "ownership closure cannot be mixed with other intent effects",
            ));
        }
        self.ensure_identity()?;
        self.source_owned_closure477 = Some(closure);
        Ok(self)
    }

    /// Stage orphan closure with the exact journal snapshot, without
    /// borrowing the live database head or retaining a durable writer.
    pub fn detach_source_owned_orphans477<E, T>(
        &mut self,
        field: &str,
        target: Id<T>,
        owner: Id<E>,
    ) -> Result<&mut Self>
    where
        E: Object,
        T: Object,
    {
        if self.source_scalar_batch473.is_some()
            || self.source_owned_closure477.is_some()
            || self.source_plan484.is_some()
        {
            return Err(crate::Error::new(
                crate::ErrorKind::InvalidPlan,
                "journal already contains source effects",
            ));
        }
        let closure = self
            .source_objects472::<E>()?
            .stage_owned_orphan_closure476::<T>(field, target, owner)?;
        self.add_source_owned_closure477(closure)
    }

    /// Source-native deletion of an explicit object with its indexed
    /// Many/OwnedMany graph. All relation and orphan effects are formed from
    /// the journal's one pinned Physical/B1 epoch, not from a full Plan.
    pub fn delete_source_object_graph484<E: Object>(&mut self, id: Id<E>) -> Result<&mut Self> {
        if self.source_scalar_batch473.is_some()
            || self.source_owned_closure477.is_some()
            || self.source_plan484.is_some()
        {
            return Err(crate::Error::new(
                crate::ErrorKind::InvalidPlan,
                "journal already contains source effects",
            ));
        }
        let closure = self
            .source_objects472::<E>()?
            .stage_delete_object_graph484(id)?;
        self.add_source_owned_closure477(closure)
    }

    /// Issue the one source-native staged plan from the journal's exact pinned
    /// Physical/B1 root. Mutually exclusive with older independent issuers.
    pub fn source_plan484(&mut self) -> Result<&mut SourcePlan479> {
        let reader = match &self.context {
            Some(JournalFormation472::Source { reader, .. }) => reader.clone(),
            _ => {
                return Err(crate::Error::new(
                    crate::ErrorKind::InvalidPlan,
                    "source staged plan requires a pinned rowless journal formation",
                ));
            }
        };
        if self.source_scalar_batch473.is_some()
            || self.source_owned_closure477.is_some()
            || !self.scoped_relational_observations.is_empty()
            || self.requirements.len() != self.source_passive_rules495.len()
        {
            return Err(crate::Error::new(
                crate::ErrorKind::InvalidPlan,
                "source staged plan cannot mix full, scalar or closure issuers",
            ));
        }
        self.ensure_identity()?;
        Ok(self
            .source_plan484
            .get_or_insert_with(|| SourcePlan479::new(reader)))
    }

    pub(crate) fn source_staged_plan484(&self) -> Result<Option<&SourcePlan479>> {
        if !matches!(self.context, Some(JournalFormation472::Source { .. }))
            || !self.scoped_relational_observations.is_empty()
            || self.requirements.len() != self.source_passive_rules495.len()
            || (self.source_plan484.is_some()
                && (self.source_scalar_batch473.is_some()
                    || self.source_owned_closure477.is_some()))
        {
            return Err(crate::Error::new(
                crate::ErrorKind::InvalidPlan,
                "source staged plan cannot publish incompatible effects",
            ));
        }
        Ok(self.source_plan484.as_ref())
    }

    pub(crate) fn source_owned_closure477(&self) -> Result<Option<&SourceOwnedClosure476>> {
        if !matches!(self.context, Some(JournalFormation472::Source { .. }))
            || self.source_plan484.is_some()
            || !self.requirements.is_empty()
            || !self.scoped_relational_observations.is_empty()
        {
            return Err(crate::Error::new(
                crate::ErrorKind::InvalidPlan,
                "source closure journal cannot publish legacy plans or requirements",
            ));
        }
        Ok(self.source_owned_closure477.as_ref())
    }

    pub(crate) fn source_scalar_batch473(&self) -> Result<&SourceScalarPatchBatch473> {
        if !matches!(self.context, Some(JournalFormation472::Source { .. }))
            || self.source_owned_closure477.is_some()
            || self.source_plan484.is_some()
            || !self.requirements.is_empty()
            || !self.scoped_relational_observations.is_empty()
        {
            return Err(crate::Error::new(
                crate::ErrorKind::InvalidPlan,
                "source scalar journal cannot publish full plans or unsupported requirements",
            ));
        }
        self.source_scalar_batch473.as_ref().ok_or_else(|| {
            crate::Error::new(
                crate::ErrorKind::InvalidPlan,
                "source journal has no exact scalar changes",
            )
        })
    }

    pub(crate) fn set_idempotency_key(&mut self, id: TransactionId) -> Result<()> {
        if self.id.is_some()
            || self.source_scalar_batch473.is_some()
            || self.source_owned_closure477.is_some()
            || self.source_plan484.is_some()
            || !self.requirements.is_empty()
        {
            return Err(crate::Error::new(
                crate::ErrorKind::InvalidPlan,
                "transaction idempotency key must be selected before effects or requirements are added",
            ));
        }
        self.id = Some(id);
        Ok(())
    }

    /// Selects a caller-stable durable idempotency key before semantic intent is formed.
    ///
    /// The key is an orthogonal namespace identity: exact effects and passive requirements remain
    /// independently compared under it. Configuring a key does not bind an adaptive transaction to
    /// a database or revision; its first mutation still establishes formation provenance. The same
    /// configurator is valid for `IntentJournal::from(snapshot)` before any effect/requirement is added.
    pub fn with_idempotency_key(mut self, id: TransactionId) -> Result<Self> {
        self.set_idempotency_key(id)?;
        Ok(self)
    }

    /// Returns the durable idempotency key once selected/generated.
    #[must_use]
    pub const fn id(&self) -> Option<TransactionId> {
        self.id
    }

    /// Revision from which the exact effect was originally formed, if the transaction is bound.
    /// For an adaptive transaction this is provenance, not a global staleness condition.
    #[must_use]
    pub fn origin_revision(&self) -> Option<RevisionId> {
        self.context.as_ref().map(JournalFormation472::revision)
    }

    #[must_use]
    pub const fn is_snapshot_bound(&self) -> bool {
        matches!(self.basis, IntentBasis::Snapshot)
    }

    /// Adds a passive semantic precondition evaluated against this transaction's proposed future world.
    ///
    /// The same expression substrate as persisted Semantic Rules is used; no host callback is stored.
    /// If an adaptive transaction is later rebased, the condition is evaluated again against the
    /// certified rebased Candidate before publication.
    pub fn require<E: Object>(
        &mut self,
        entity: Id<E>,
        expression: SemanticRuleExpr,
    ) -> Result<&mut Self> {
        self.require_on_relation(entity, E::relation_id(), expression)
    }

    pub(crate) fn require_on_relation<E: Object>(
        &mut self,
        entity: Id<E>,
        relation: crate::RelationId,
        expression: SemanticRuleExpr,
    ) -> Result<&mut Self> {
        let identity_column = E::identity_column().ok_or_else(|| {
            crate::Error::new(
                crate::ErrorKind::InvalidSchema,
                format!(
                    "object {} has no identity field for transaction requirement",
                    E::KEY
                ),
            )
        })?;
        if let Some(JournalFormation472::Source { reader, .. }) = &self.context {
            if self.source_scalar_batch473.is_some()
                || self.source_owned_closure477.is_some()
                || !self.scoped_relational_observations.is_empty()
                || relation != E::relation_id()
            {
                return Err(crate::Error::new(
                    crate::ErrorKind::InvalidPlan,
                    "source passive requirement requires a typed source staged plan",
                ));
            }
            let rule = crate::source_scope488::source_passive_rule495::<E>(
                reader,
                entity,
                expression.clone(),
            )?;
            self.source_passive_rules495.push(rule);
        }
        self.requirements.push(IntentRequirement {
            relation,
            entity: entity.raw(),
            identity_column,
            identity_value: entity.into_value(),
            expression,
        });
        Ok(self)
    }

    pub(crate) fn requirements(&self) -> &[IntentRequirement] {
        &self.requirements
    }

    pub(crate) fn source_passive_rules495(&self) -> &[crate::source_scope488::PassiveRule495] {
        &self.source_passive_rules495
    }

    pub(crate) fn client_guard_digest(&self) -> Option<kernel_durability::ClientIntentGuardDigest> {
        canonical_guard_digest494(
            &self
                .requirements
                .iter()
                .map(encode_requirement)
                .collect::<Vec<_>>(),
        )
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.source_scalar_batch473.is_none()
            && self.source_owned_closure477.is_none()
            && self
                .source_plan484
                .as_ref()
                .is_none_or(SourcePlan479::is_empty484)
    }

    pub(crate) fn append_scoped_relational_causal_observations(
        &mut self,
        observations: impl IntoIterator<Item = kernel_plan::RuntimeRelationalCausalObservation>,
    ) {
        self.scoped_relational_observations.extend(observations);
    }

    pub(crate) fn relational_causal_observations(
        &self,
    ) -> Result<Vec<kernel_plan::RuntimeRelationalCausalObservation>> {
        let mut observations = Vec::new();
        observations.extend(self.scoped_relational_observations.iter().cloned());
        for (index, observation) in observations.iter_mut().enumerate() {
            observation.observation_id = u32::try_from(index).map_err(|_| {
                crate::Error::new(
                    crate::ErrorKind::ResourceLimit,
                    "transaction relational observation id space exhausted",
                )
            })?;
        }
        Ok(observations)
    }

    pub(crate) fn transaction_id(&self) -> Result<TransactionId> {
        self.id.ok_or_else(|| {
            crate::Error::new(
                crate::ErrorKind::InvalidPlan,
                "transaction has no durable identity before its first exact change",
            )
        })
    }

    pub(crate) fn database_identity(&self) -> Option<u64> {
        self.context
            .as_ref()
            .map(JournalFormation472::database_identity)
    }

    pub(crate) fn authority(&self) -> Option<&crate::security::RuntimeAuthority> {
        self.context.as_ref().map(JournalFormation472::authority)
    }

    fn ensure_identity(&mut self) -> Result<()> {
        if self.id.is_some() {
            return Ok(());
        }
        let mut bytes = [0_u8; 16];
        getrandom::fill(&mut bytes).map_err(|error| {
            crate::Error::new(
                crate::ErrorKind::Internal,
                format!("operating-system transaction identity generation failed: {error}"),
            )
        })?;
        let mut raw = u128::from_le_bytes(bytes);
        if raw == 0 {
            raw = 1;
        }
        self.id = Some(TransactionId::new(raw));
        Ok(())
    }
}

#[cfg(test)]
impl IntentJournal {
    pub(crate) fn inject_requirement_for_test501(&mut self, requirement: IntentRequirement) {
        self.requirements.push(requirement);
    }

    pub(crate) fn set_test_transaction_id501(&mut self, id: TransactionId) {
        self.id = Some(id);
    }
}
